//! **The disks the staged tiers power on with, written by the runner before QEMU starts** (RFC-0.54-001 D9, R13, R14;
//! RFC-0.55-001 R10).
//!
//! A profile names a **case**; the runner writes that case's sectors into the blank image it has just created. The machine then powers on
//! with a store, or a boot-control region, already in that state, and nothing in the guest holds any authority to put it there.
//!
//! **The staging is proved before the boot** (R14): the sectors are read back *from the image file* through the policy that owns them --
//! the store's recovery, or the boot-control selection -- and the run is refused unless the reading is the one the case declares. A
//! staging bug is then a failure with a name, not a missing marker. What this check cannot settle is what the **boot** does with such a
//! disk: that is the profile's markers' to say.

use crate::disk_explain::{Image, boot_control_selection};
use fjell_store_format::recovery::{SectorSource, Verdict, recover};
use fjell_store_format::{
    LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START, LBA_LOG_START, LBA_SUPERBLOCK_A, LBA_SUPERBLOCK_B,
    RecordHeader, RecordKind, SECTOR_BYTES, StoreSuperblock,
};
use fjell_upgrade_format::{BOOT_CONTROL_VERSION, BcbDiskSelection, BootControlBlock, SlotState};
use sha2::{Digest, Sha256};
#[cfg(test)]
use std::fs::File;
use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

type Sector = [u8; SECTOR_BYTES];

/// A byte of a superblock that its checksum covers: flipping it makes a mirror that is rejected, not blank.
const DAMAGED_SUPERBLOCK_BYTE: usize = 20;

/// A byte of a boot-control block's `generation`: flipping it makes a mirror whose checksum fails.
const DAMAGED_BCB_BYTE: usize = 11;

/// What the policy that owns the staged sectors must make of the image, or the run does not start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Declared {
    /// The store's recovery verdict.
    Store(Verdict),
    /// The boot-control selection, as [`reading`] words it. **It names each mirror's reason**, so a case of two damaged blocks is told
    /// apart from a region nothing was written into, which also permits a new block.
    BootControl(&'static str),
}

impl Declared {
    fn text(self) -> &'static str {
        match self {
            Declared::Store(v) => v.name(),
            Declared::BootControl(reading) => reading,
        }
    }
}

/// One disk state a profile can ask for.
pub(crate) struct Case {
    pub name: &'static str,
    pub declared: Declared,
    sectors: fn() -> Vec<(u64, Sector)>,
}

/// The cases. Between them the store ones earn all five `NEG:STORE:*` markers; no single disk can (one selection, one end of one log).
/// The boot-control ones each reach one thing the boot can say about that region.
pub(crate) const CASES: &[Case] = &[
    // Mirror B rejected; two records committed, the second corrupt.
    Case {
        name: "rejected-mirror-corrupt-record",
        declared: Declared::Store(Verdict::Degraded),
        sectors: || {
            let mut log = record(1, b"first");
            log.extend(record(2, b"second"));
            if let Some(last) = log.last_mut() {
                *last ^= 0xFF;
            }
            vec![
                (LBA_SUPERBLOCK_A, superblock(2)),
                (LBA_SUPERBLOCK_B, damaged(superblock(2))),
                (LBA_LOG_START, sector(&log)),
            ]
        },
    },
    // One record committed; a second whose append was cut short after the commit point.
    Case {
        name: "uncommitted-tail",
        declared: Declared::Store(Verdict::Recovered),
        sectors: || {
            let mut log = record(1, b"first");
            let second = record(2, b"second");
            log.extend_from_slice(&second[..second.len() - 3]);
            vec![
                (LBA_SUPERBLOCK_A, superblock(1)),
                (LBA_SUPERBLOCK_B, superblock(1)),
                (LBA_LOG_START, sector(&log)),
            ]
        },
    },
    // Both mirrors rejected, over a log that holds a record: something to lose.
    Case {
        name: "both-mirrors-rejected",
        declared: Declared::Store(Verdict::Unrecoverable),
        sectors: || {
            vec![
                (LBA_SUPERBLOCK_A, damaged(superblock(1))),
                (LBA_SUPERBLOCK_B, damaged(superblock(1))),
                (LBA_LOG_START, sector(&record(1, b"first"))),
            ]
        },
    },
    // Boot control. The blocks are of generation 7, which no first boot writes, so a line naming it can only have been read.
    // Mirror A usable, mirror B of a version this reader does not implement.
    Case {
        name: "bcb-only-a",
        declared: Declared::BootControl("only A decodes, generation 7; B: version 4"),
        sectors: || bcb_mirrors(block(7), another_version(block(7))),
    },
    // One bit of mirror A flipped.
    Case {
        name: "bcb-only-b",
        declared: Declared::BootControl("only B decodes, generation 7; A: BadCrc"),
        sectors: || bcb_mirrors(flipped(block(7)), block(7)),
    },
    // Both usable, mirror A of an earlier generation.
    Case {
        name: "bcb-stale-a",
        declared: Declared::BootControl("selected B of two, generation 7"),
        sectors: || bcb_mirrors(block(6), block(7)),
    },
    // RFC-0.55-003 R4, RFC-0.57-005 D1: the places a write-back can be interrupted. A write-back writes the mirror that is **not** the newest
    // first, and the newest second, each at the next generation, so the interruption leaves one of these three disks and the next boot must
    // resolve it with no operator action.
    //
    // **Between the mirrors:** with B the newest, A was written (the new block, 8) and the machine stopped before B (the one before, 7), both whole.
    // Selection takes the higher.
    Case {
        name: "bcb-interrupted-between",
        declared: Declared::BootControl("selected A of two, generation 8"),
        sectors: || bcb_mirrors(block(8), block(7)),
    },
    // **During the first write:** with B the newest, A holds the new block's first half over the old block's second -- a torn write, which fails
    // its checksum -- and B the previous block, whole. The previous block survives intact and is the one selected. (Generation 9, not 7: a disk of
    // the *same* reading as `bcb-only-b` would be told apart from it by nothing the pre-check can see.)
    Case {
        name: "bcb-interrupted-during-a",
        declared: Declared::BootControl("only B decodes, generation 9; A: BadCrc"),
        sectors: || bcb_mirrors(torn(block(10), block(9)), block(9)),
    },
    // **During the second write** (RFC-0.57-005, E-175's first interruption): with B the newest, A was written whole (9) and the write of B that
    // followed was torn: the generation-9 block's first half over generation 8's second. (Before RFC-0.57-005, with A always first, every
    // interruption during B left this disk.) A is the only good copy, so the next write-back must write B first, and A only after that.
    Case {
        name: "bcb-interrupted-second-b",
        declared: Declared::BootControl("only A decodes, generation 9; B: BadCrc"),
        sectors: || bcb_mirrors(block(9), torn(block(9), block(8))),
    },
    // RFC-0.57-007 D3, criterion 2: a node that **runs slot B**, which has been staged and booted but not yet confirmed, with slot A the last
    // confirmed. It exists so that a display saying "A" from a constant fails: every other disk here runs A. Both mirrors whole, A the newer.
    Case {
        name: "bcb-running-b",
        declared: Declared::BootControl("selected A of two, generation 12"),
        sectors: || bcb_mirrors(running_b(12), running_b(11)),
    },
    // One bit of each mirror flipped.
    Case {
        name: "bcb-both-damaged",
        declared: Declared::BootControl("none valid; A: BadCrc; B: BadCrc"),
        sectors: || bcb_mirrors(flipped(block(7)), flipped(block(7))),
    },
    // Both of a version this reader does not implement.
    Case {
        name: "bcb-another-version",
        declared: Declared::BootControl("unusable; A: version 4; B: version 4"),
        sectors: || bcb_mirrors(another_version(block(7)), another_version(block(7))),
    },
];

pub(crate) fn case(name: &str) -> Option<&'static Case> {
    CASES.iter().find(|c| c.name == name)
}

/// The names, for the message that refuses an unknown one.
pub(crate) fn case_names() -> String {
    CASES.iter().map(|c| c.name).collect::<Vec<_>>().join(", ")
}

fn sector(bytes: &[u8]) -> Sector {
    let mut s = [0u8; SECTOR_BYTES];
    s[..bytes.len()].copy_from_slice(bytes);
    s
}

fn superblock(log_tail_seq: u64) -> Sector {
    let mut sb = StoreSuperblock::new(2);
    sb.log_tail_seq = log_tail_seq;
    sb.active_checkpoint_seq = log_tail_seq;
    sb.seal();
    sector(&sb.encode())
}

fn damaged(mut s: Sector) -> Sector {
    s[DAMAGED_SUPERBLOCK_BYTE] ^= 0xFF;
    s
}

fn record(seq: u64, payload: &[u8]) -> Vec<u8> {
    let mut h = RecordHeader::new(RecordKind::ServiceState, seq, payload.len());
    h.seal(payload);
    let mut v = h.encode().to_vec();
    v.extend_from_slice(payload);
    v
}

fn bcb_mirrors(a: Sector, b: Sector) -> Vec<(u64, Sector)> {
    vec![(LBA_BOOT_CTL_A_START, a), (LBA_BOOT_CTL_B_START, b)]
}

/// A whole block a node has lived with: confirmed, and a try down.
fn block(generation: u64) -> Sector {
    let mut b = BootControlBlock::new(generation);
    b.slot_a.state = SlotState::Confirmed;
    b.slot_a.remaining_tries = 2;
    b.seal();
    sector(&b.encode())
}

/// A block that runs slot B: staged into B as a candidate and switched to, so B is booted and **not** confirmed, and A is still the last
/// confirmed slot (the rollback target).
fn running_b(generation: u64) -> Sector {
    use fjell_upgrade_format::SlotId;
    let mut b = BootControlBlock::new(generation);
    b.slot_a.state = SlotState::Confirmed;
    b.slot_a.remaining_tries = 2;
    b.set_candidate(SlotId::B, 2).expect("stage B");
    b.reboot().expect("switch to B");
    b.seal();
    sector(&b.encode())
}

/// `s` as a writer of the next format version would leave it: that version, sealed.
fn another_version(s: Sector) -> Sector {
    let mut b = BootControlBlock::decode(&s).expect("a staged block");
    b.version = BOOT_CONTROL_VERSION + 1;
    b.seal();
    sector(&b.encode())
}

/// A write of `new` over `old` that stopped half way: the new block's first half and the old block's second. The checksum covers both.
fn torn(new: Sector, old: Sector) -> Sector {
    let mut s = old;
    let half = fjell_upgrade_format::BCB_BYTES / 2;
    s[..half].copy_from_slice(&new[..half]);
    s
}

fn flipped(mut s: Sector) -> Sector {
    s[DAMAGED_BCB_BYTE] ^= 0x01;
    s
}

/// The boot-control selection in the words a case declares.
fn reading(s: &BcbDiskSelection) -> String {
    use fjell_upgrade_format::{BcbFault, BcbForeign, BcbSectorFault};
    let why = |f: BcbSectorFault| match f {
        BcbSectorFault::Undecodable(BcbFault::Damaged(d)) => format!("{d:?}"),
        BcbSectorFault::Undecodable(BcbFault::Foreign(BcbForeign::Version { found })) => {
            format!("version {found}")
        }
        other => format!("{other:?}"),
    };
    match *s {
        BcbDiskSelection::BothDecoded { mirror, block } => format!(
            "selected {mirror:?} of two, generation {}",
            block.generation
        ),
        BcbDiskSelection::OnlyDecoded {
            mirror,
            block,
            other,
        } => {
            let passed_over = match mirror {
                fjell_upgrade_format::BcbMirror::A => 'B',
                fjell_upgrade_format::BcbMirror::B => 'A',
            };
            format!(
                "only {mirror:?} decodes, generation {}; {passed_over}: {}",
                block.generation,
                why(other)
            )
        }
        BcbDiskSelection::NoneValid { a, b } => format!("none valid; A: {a:?}; B: {b:?}"),
        BcbDiskSelection::Unusable { a, b } => format!("unusable; A: {}; B: {}", why(a), why(b)),
    }
}

fn offset(lba: u64) -> SeekFrom {
    SeekFrom::Start(lba * SECTOR_BYTES as u64)
}

/// Write `case`'s sectors into an existing image.
fn write(image: &Path, case: &Case) -> std::io::Result<()> {
    let mut f = OpenOptions::new().write(true).open(image)?;
    for (lba, bytes) in (case.sectors)() {
        f.seek(offset(lba))?;
        f.write_all(&bytes)?;
    }
    f.sync_all()
}

/// Read the image back through the policy that owns the case's sectors. `Ok`: the record of what is on it, for the run's artefacts.
/// `Err`: why the run must not start.
fn prove(image: &Path, case: &Case) -> Result<String, String> {
    let mut img =
        Image::open(image).map_err(|why| format!("cannot read back: {} {why}", image.display()))?;
    let (found, report) = match case.declared {
        Declared::Store(_) => {
            let found = recover(&mut img);
            let mut report = String::new();
            let _ = found.report(&mut report);
            (found.verdict().name().to_string(), report)
        }
        Declared::BootControl(_) => {
            let found = reading(&boot_control_selection(&mut img));
            let report = format!("boot-control selection: {found}\n");
            (found, report)
        }
    };
    let declared = case.declared.text();
    if found != declared {
        return Err(format!(
            "the staged image is not what case `{}` declares: it should read {declared} and reads {found}:\n{report}",
            case.name
        ));
    }
    let mut record = format!(
        "case = {}\nverdict declared by the case = {declared}\nverdict read back from the image = {found}\n",
        case.name
    );
    for (lba, _) in (case.sectors)() {
        let mut s = [0u8; SECTOR_BYTES];
        img.read_sector(lba, &mut s)
            .map_err(|_| format!("cannot read back sector {lba}"))?;
        let digest: String = Sha256::digest(s)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        record.push_str(&format!("sha256 of sector {lba} = {digest}\n"));
    }
    record.push_str("what the pre-check read:\n");
    for line in report.lines() {
        record.push_str(&format!("  {line}\n"));
    }
    Ok(record)
}

/// Stage the named case into `image`, and prove it.
pub(crate) fn stage(image: &Path, name: &str) -> Result<String, String> {
    let case = case(name).ok_or_else(|| {
        format!(
            "no staged-disk case `{name}`; the cases are: {}",
            case_names()
        )
    })?;
    write(image, case)
        .map_err(|e| format!("cannot stage `{name}` into {}: {e}", image.display()))?;
    prove(image, case)
}

#[cfg(test)]
pub(crate) mod tests;
