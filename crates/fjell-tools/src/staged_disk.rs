//! **The store tiers' disks, staged by the runner before QEMU starts** (RFC-0.54-001 D9, R13, R14).
//!
//! A profile names a **case**; the runner writes that case's sectors into the blank image it has just created. The machine then powers on
//! with a store already in that state, and nothing in the guest holds any authority to put it there.
//!
//! **The staging is proved before the boot** (R14): the sectors are read back *from the image file* through the recovery policy, and the
//! run is refused unless the verdict is the one the case declares. A staging bug is then a failure with a name, not a missing marker.
//! What this check cannot settle is what the **boot** does with such a disk: that is the profile's markers' to say.

use fjell_store_format::recovery::{ReadFailed, SectorSource, Verdict, recover};
use fjell_store_format::{
    LBA_LOG_START, LBA_SUPERBLOCK_A, LBA_SUPERBLOCK_B, RecordHeader, RecordKind, SECTOR_BYTES,
    StoreSuperblock,
};
use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

type Sector = [u8; SECTOR_BYTES];

/// A byte of a superblock that its checksum covers: flipping it makes a mirror that is rejected, not blank.
const DAMAGED_SUPERBLOCK_BYTE: usize = 20;

/// One disk state a profile can ask for.
pub(crate) struct Case {
    pub name: &'static str,
    /// What the recovery policy must make of the staged image, or the run does not start.
    pub verdict: Verdict,
    sectors: fn() -> [(u64, Sector); 3],
}

/// The cases. Between them a boot earns all five `NEG:STORE:*` markers; no single disk can (one selection, one end of one log).
pub(crate) const CASES: &[Case] = &[
    // Mirror B rejected; two records committed, the second corrupt.
    Case {
        name: "rejected-mirror-corrupt-record",
        verdict: Verdict::Degraded,
        sectors: || {
            let mut log = record(1, b"first");
            log.extend(record(2, b"second"));
            if let Some(last) = log.last_mut() {
                *last ^= 0xFF;
            }
            [
                (LBA_SUPERBLOCK_A, superblock(2)),
                (LBA_SUPERBLOCK_B, damaged(superblock(2))),
                (LBA_LOG_START, sector(&log)),
            ]
        },
    },
    // One record committed; a second whose append was cut short after the commit point.
    Case {
        name: "uncommitted-tail",
        verdict: Verdict::Recovered,
        sectors: || {
            let mut log = record(1, b"first");
            let second = record(2, b"second");
            log.extend_from_slice(&second[..second.len() - 3]);
            [
                (LBA_SUPERBLOCK_A, superblock(1)),
                (LBA_SUPERBLOCK_B, superblock(1)),
                (LBA_LOG_START, sector(&log)),
            ]
        },
    },
    // Both mirrors rejected, over a log that holds a record: something to lose.
    Case {
        name: "both-mirrors-rejected",
        verdict: Verdict::Unrecoverable,
        sectors: || {
            [
                (LBA_SUPERBLOCK_A, damaged(superblock(1))),
                (LBA_SUPERBLOCK_B, damaged(superblock(1))),
                (LBA_LOG_START, sector(&record(1, b"first"))),
            ]
        },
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

fn offset(lba: u64) -> SeekFrom {
    SeekFrom::Start(lba * SECTOR_BYTES as u64)
}

/// The image file as the policy's source of sectors.
struct Image(File);

impl SectorSource for Image {
    fn read_sector(&mut self, lba: u64, out: &mut Sector) -> Result<(), ReadFailed> {
        self.0.seek(offset(lba)).map_err(|_| ReadFailed)?;
        self.0.read_exact(out).map_err(|_| ReadFailed)
    }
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

/// Read the image back through the recovery policy. `Ok`: the record of what is on it, for the run's artefacts. `Err`: why the run
/// must not start.
fn prove(image: &Path, case: &Case) -> Result<String, String> {
    let mut img =
        Image(File::open(image).map_err(|e| format!("cannot read back {}: {e}", image.display()))?);
    let found = recover(&mut img);
    let mut report = String::new();
    let _ = found.report(&mut report);
    if found.verdict() != case.verdict {
        return Err(format!(
            "the staged image is not what case `{}` declares: it should read {} and reads {}:\n{report}",
            case.name,
            case.verdict.name(),
            found.verdict().name()
        ));
    }
    let mut record = format!(
        "case = {}\nverdict declared by the case = {}\nverdict read back from the image = {}\n",
        case.name,
        case.verdict.name(),
        found.verdict().name()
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
mod tests;
