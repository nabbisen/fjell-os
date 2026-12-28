//! RFC-0.55-003 R3, R4 (the host half), and negative cases 1 and 4; **RFC-0.57-005 D1, D2, D4**: what `bootctl` writes, in what order, and what the next
//! boot makes of what an interruption leaves. Every write goes through **the real `storaged` service and its real policy**, as `bootctl`, over a
//! disk that can be made to fail, to tear a write, or to report failure of one that lands.

use super::*;
use crate::write_back::{
    Copies, NotWritten, Persisted, Unwritable, WriteBackFault, Written, lba, persist, write_back,
};
use fjell_service_api::storaged::{WriteFault, write_sector};
use fjell_storaged::{BlockDevice, SECTOR_BYTES, Storaged, sender_identity};
use fjell_store_format::{LBA_BOOT_CTL_A_START as LBA_A, LBA_BOOT_CTL_B_START as LBA_B};
use fjell_upgrade_format::{
    BcbDiskSelection, BcbFault, BcbMirror, BcbSectorFault, OtherCopy, select_bcb_sectors,
};
use std::string::String;
use std::vec::Vec;

type Sector = [u8; SECTOR_BYTES];

/// A disk that records the order of writes and can fail or **tear** one (half the new bytes, half the old: a checksum that no longer holds).
pub(crate) struct Disk {
    pub(crate) sectors: Vec<Sector>,
    pub(crate) writes: Vec<u64>,
    /// The n-th write (0-based): fail, writing nothing.
    pub(crate) fail: Option<usize>,
    /// The n-th write (0-based): tear, and report failure.
    pub(crate) tear: Option<usize>,
    /// The n-th write (0-based): **land**, and report failure -- a request that timed out and reached the disk late.
    pub(crate) late: Option<usize>,
    /// Every write: refused, writing nothing -- a disk that will not take a write.
    pub(crate) refuse_all: bool,
}

impl Disk {
    fn blank() -> Self {
        Disk {
            sectors: std::vec![[0u8; SECTOR_BYTES]; 200],
            writes: Vec::new(),
            fail: None,
            tear: None,
            late: None,
            refuse_all: false,
        }
    }

    /// What `init` leaves: both mirrors holding `block`.
    pub(crate) fn seeded(block: &BootControlBlock) -> Self {
        let mut d = Disk::blank();
        let mut sector = [0u8; SECTOR_BYTES];
        sector[..BCB_BYTES_].copy_from_slice(&block.encode());
        d.sectors[LBA_A as usize] = sector;
        d.sectors[LBA_B as usize] = sector;
        d
    }

    pub(crate) fn selection(&self) -> BcbDiskSelection {
        select_bcb_sectors(
            Some(&self.sectors[LBA_A as usize]),
            Some(&self.sectors[LBA_B as usize]),
        )
    }
}

const BCB_BYTES_: usize = fjell_upgrade_format::BCB_BYTES;

impl BlockDevice for Disk {
    fn write_sector(&mut self, lba: u64, data: &Sector) -> bool {
        let n = self.writes.len();
        self.writes.push(lba);
        if self.refuse_all || self.fail == Some(n) {
            return false;
        }
        if self.late == Some(n) {
            self.sectors[lba as usize] = *data;
            return false;
        }
        if self.tear == Some(n) {
            let old = self.sectors[lba as usize];
            let mut torn = old;
            torn[..BCB_BYTES_ / 2].copy_from_slice(&data[..BCB_BYTES_ / 2]);
            self.sectors[lba as usize] = torn;
            return false;
        }
        self.sectors[lba as usize] = *data;
        true
    }
    fn read_sector(&mut self, lba: u64, out: &mut Sector) -> bool {
        *out = self.sectors[lba as usize];
        true
    }
}

/// `storaged`, called as `image` (a task id that is not the image id, as the kernel attests it).
pub(crate) struct Service(Storaged);

impl Service {
    pub(crate) fn new() -> Self {
        Service(Storaged::new())
    }

    pub(crate) fn call<'a>(
        &'a mut self,
        disk: &'a mut Disk,
        image: ImageId,
    ) -> impl FnMut(usize, [usize; 4]) -> Option<(usize, [usize; 4])> + 'a {
        move |label, w| {
            let r = self.0.handle(
                sender_identity(image, 5),
                (label | (4 << 16), w[0], w[1], w[2], w[3]),
                disk,
            );
            Some((r.tag, r.words))
        }
    }
}

fn block(generation: u64) -> BootControlBlock {
    let mut b = BootControlBlock::new(generation);
    b.seal();
    b
}

fn decoded(sel: &BcbDiskSelection) -> (&'static str, u64) {
    let (m, b) = match sel {
        BcbDiskSelection::BothDecoded { mirror, block }
        | BcbDiskSelection::OnlyDecoded { mirror, block, .. } => (*mirror, block),
        other => panic!("a block was expected, not {other:?}"),
    };
    let g = (1..1000u64).find(|g| b.generation == *g).expect("small");
    (if m == BcbMirror::A { "A" } else { "B" }, g)
}

/// **R3, and the order RFC-0.57-005 D1 makes the safety argument.** The mirror that is **not** the newest is written first, then the newest, each
/// once, and both then hold the block at **one more than it had**. Said for each of the two ways a boot can have found the pair.
#[test]
fn a_write_back_writes_the_other_mirror_first_and_then_the_newest_at_the_next_generation() {
    for (newest, order) in [
        (BcbMirror::A, [LBA_B, LBA_A]),
        (BcbMirror::B, [LBA_A, LBA_B]),
    ] {
        let mut disk = Disk::seeded(&block(4));
        let mut svc = Service::new();
        let mut held = block(4);
        let mut copies = Copies::read_from(newest, OtherCopy::MayBeWritten);
        let written = write_back(
            &mut held,
            &mut copies,
            &mut svc.call(&mut disk, ImageId::BOOTCTL),
        );
        assert_eq!(
            written,
            Ok(Written::Both {
                first: if newest == BcbMirror::A {
                    BcbMirror::B
                } else {
                    BcbMirror::A
                }
            })
        );
        assert_eq!(
            disk.writes, order,
            "newest {newest:?}: the other first, and nothing else"
        );
        assert!(
            held.generation == 5,
            "the block in memory is the one written"
        );
        // Both mirrors hold it, and selection resolves to it.
        assert_eq!(disk.sectors[LBA_A as usize], disk.sectors[LBA_B as usize]);
        assert_eq!(decoded(&disk.selection()).1, 5);
    }
}

/// **Negative case 4.** Every write-back raises the generation: after *n* of them it is *n* above where it began, never equal to the
/// last. (A write-back that left it equal would make a torn pair look like a healthy one.)
#[test]
fn every_write_back_raises_the_generation_and_never_leaves_it_equal() {
    let mut disk = Disk::seeded(&block(1));
    let mut svc = Service::new();
    let mut held = block(1);
    let mut copies = Copies::made();
    let mut last = 1;
    for n in 1..=5u64 {
        write_back(
            &mut held,
            &mut copies,
            &mut svc.call(&mut disk, ImageId::BOOTCTL),
        )
        .unwrap();
        let (_, g) = decoded(&disk.selection());
        assert_eq!(g, 1 + n, "after write-back {n}");
        assert_ne!(g, last, "the generation did not move");
        last = g;
    }
}

/// **R4, the first interruption: between the mirrors.** With A the newest, B is written first and A is the one that does not land: B holds the
/// new block, A the old, and the next boot selects B, the completed one, with no operator action. **The newest is now the one just written.**
#[test]
fn an_interruption_between_the_mirrors_is_resolved_to_the_completed_one() {
    let mut disk = Disk::seeded(&block(4));
    disk.fail = Some(1); // the second write, A, never lands
    let mut svc = Service::new();
    let mut held = block(4);
    let mut copies = Copies::read_from(BcbMirror::A, OtherCopy::MayBeWritten);
    assert_eq!(
        write_back(
            &mut held,
            &mut copies,
            &mut svc.call(&mut disk, ImageId::BOOTCTL)
        ),
        Err(WriteBackFault::Mirror(BcbMirror::A, WriteFault::Device))
    );
    assert_eq!(disk.writes, [LBA_B, LBA_A], "B was written first");
    assert_eq!(
        decoded(&disk.selection()),
        ("B", 5),
        "B is at the new generation, A at the old: selection takes the higher"
    );
    assert_eq!(copies.newest(), BcbMirror::B, "the one just written");
}

/// **R4, the second: during the first.** B is torn -- it fails its checksum, *damaged* -- and A still holds the previous block, intact: the
/// next boot selects A, at the old generation, and the node boots as it would have. **The newest is unchanged**, and nothing is written after
/// the torn write.
#[test]
fn an_interruption_during_the_first_write_leaves_the_previous_block_intact() {
    let mut disk = Disk::seeded(&block(4));
    disk.tear = Some(0);
    let mut svc = Service::new();
    let mut held = block(4);
    let mut copies = Copies::read_from(BcbMirror::A, OtherCopy::MayBeWritten);
    assert_eq!(
        write_back(
            &mut held,
            &mut copies,
            &mut svc.call(&mut disk, ImageId::BOOTCTL)
        ),
        Err(WriteBackFault::Mirror(BcbMirror::B, WriteFault::Device))
    );
    assert_eq!(
        disk.writes,
        [LBA_B],
        "nothing was written after the torn write"
    );
    match disk.selection() {
        BcbDiskSelection::OnlyDecoded {
            mirror: BcbMirror::A,
            block,
            other: BcbSectorFault::Undecodable(BcbFault::Damaged(_)),
        } => assert!(block.generation == 4, "the previous block, untouched"),
        other => panic!("expected A alone, B damaged: {other:?}"),
    }
    assert_eq!(copies.newest(), BcbMirror::A, "unchanged");
}

/// **D2's table, row by row, for either newest.** What the held state says after a write-back that: failed at the first write; completed the
/// first and failed the second; completed both. A failed write -- stopped, torn, or **landed late** (a timed-out request that reached the
/// disk) -- never moves the newest: the next write-back goes to the same mirror first again, which is what tolerates the late arrival.
#[test]
fn the_newest_changes_only_when_a_write_completes() {
    for newest in [BcbMirror::A, BcbMirror::B] {
        let first = if newest == BcbMirror::A {
            BcbMirror::B
        } else {
            BcbMirror::A
        };
        type Arrange = fn(&mut Disk);
        let rows: [(&str, Arrange, BcbMirror); 7] = [
            ("the first write stopped", |d| d.fail = Some(0), newest),
            ("the first write was torn", |d| d.tear = Some(0), newest),
            ("the first write landed late", |d| d.late = Some(0), newest),
            ("the second write stopped", |d| d.fail = Some(1), first),
            ("the second write was torn", |d| d.tear = Some(1), first),
            ("the second write landed late", |d| d.late = Some(1), first),
            ("both completed", |_| {}, newest),
        ];
        for (what, arrange, expected) in rows {
            let mut disk = Disk::seeded(&block(4));
            arrange(&mut disk);
            let mut svc = Service::new();
            let mut held = block(4);
            let mut copies = Copies::read_from(newest, OtherCopy::MayBeWritten);
            let _ = write_back(
                &mut held,
                &mut copies,
                &mut svc.call(&mut disk, ImageId::BOOTCTL),
            );
            // After both completed, both hold the same block: either may be named, and it is the one written last, which is where it began.
            assert_eq!(copies.newest(), expected, "newest {newest:?}, {what}");
        }
    }
}

/// **The first write is the other mirror, whichever the newest is** -- the order is a function of what the disk holds, not a constant. (This is
/// the test that goes red when the order is fixed at A then B, and when it is fixed at B then A.)
#[test]
fn the_first_write_is_the_mirror_that_is_not_the_newest() {
    for (newest, first, second) in [
        (BcbMirror::A, BcbMirror::B, BcbMirror::A),
        (BcbMirror::B, BcbMirror::A, BcbMirror::B),
    ] {
        let mut disk = Disk::seeded(&block(4));
        let mut svc = Service::new();
        let mut held = block(4);
        let mut copies = Copies::read_from(newest, OtherCopy::MayBeWritten);
        write_back(
            &mut held,
            &mut copies,
            &mut svc.call(&mut disk, ImageId::BOOTCTL),
        )
        .unwrap();
        assert_eq!(disk.writes, [lba(first), lba(second)], "newest {newest:?}");
    }
}

/// A write-back after an interrupted one overtakes the mirror it left behind: the pair is healthy again, at a generation above both. With
/// the first write-back's second write stopped, **the same mirror is written first again**.
#[test]
fn the_next_write_back_overtakes_what_an_interruption_left() {
    let mut disk = Disk::seeded(&block(4));
    disk.fail = Some(1);
    let mut svc = Service::new();
    let mut held = block(4);
    let mut copies = Copies::read_from(BcbMirror::A, OtherCopy::MayBeWritten);
    let _ = write_back(
        &mut held,
        &mut copies,
        &mut svc.call(&mut disk, ImageId::BOOTCTL),
    );
    disk.fail = None;
    disk.writes.clear();
    write_back(
        &mut held,
        &mut copies,
        &mut svc.call(&mut disk, ImageId::BOOTCTL),
    )
    .unwrap();
    assert_eq!(
        disk.writes,
        [LBA_A, LBA_B],
        "B holds the new block, so A is the other: written first"
    );
    assert_eq!(decoded(&disk.selection()).1, 6);
    assert_eq!(disk.sectors[LBA_A as usize], disk.sectors[LBA_B as usize]);
}

/// **A failed write that landed late is overtaken, and loses nothing.** A is the newest; the write to B reports failure and arrives anyway.
/// The next write-back goes to B again -- not to A, over the copy that is the newest -- and ends with both mirrors equal.
#[test]
fn a_failed_first_write_that_lands_late_is_overtaken_by_the_next_write_back() {
    let mut disk = Disk::seeded(&block(4));
    disk.late = Some(0);
    let mut svc = Service::new();
    let mut held = block(4);
    let mut copies = Copies::read_from(BcbMirror::A, OtherCopy::MayBeWritten);
    assert!(
        write_back(
            &mut held,
            &mut copies,
            &mut svc.call(&mut disk, ImageId::BOOTCTL)
        )
        .is_err()
    );
    assert_eq!(copies.newest(), BcbMirror::A, "a failure is not a change");
    disk.late = None;
    disk.writes.clear();
    write_back(
        &mut held,
        &mut copies,
        &mut svc.call(&mut disk, ImageId::BOOTCTL),
    )
    .unwrap();
    assert_eq!(disk.writes, [LBA_B, LBA_A], "B again");
    assert_eq!(decoded(&disk.selection()).1, 6);
    assert_eq!(disk.sectors[LBA_A as usize], disk.sectors[LBA_B as usize]);
}

/// **D4: when the other copy is not to be written, neither is.** Nothing reaches the device, the block is unchanged -- its generation is not
/// raised -- and the console says which mirror and **which reason** (D7). Said for either mirror being the one kept, and for each reason.
#[test]
fn nothing_is_written_when_the_other_copy_must_not_be() {
    for (newest, kept) in [(BcbMirror::A, BcbMirror::B), (BcbMirror::B, BcbMirror::A)] {
        for (other, why, said, not_said) in [
            (
                OtherCopy::NotUnderstood,
                Unwritable::NotUnderstood,
                "was not understood",
                "could not be read",
            ),
            (
                OtherCopy::NotRead,
                Unwritable::NotRead,
                "could not be read",
                "was not understood",
            ),
        ] {
            let mut disk = Disk::seeded(&block(4));
            let before = disk.sectors.clone();
            let mut svc = Service::new();
            let mut held = block(4);
            let mut copies = Copies::read_from(newest, other);
            let mut out = String::new();
            assert_eq!(
                persist(
                    &mut held,
                    &mut copies,
                    &mut svc.call(&mut disk, ImageId::BOOTCTL),
                    &mut out
                ),
                Persisted::Not(NotWritten::Withheld { kept, why })
            );
            assert!(
                disk.writes.is_empty(),
                "newest {newest:?}: {:?}",
                disk.writes
            );
            assert_eq!(disk.sectors, before);
            assert_eq!(
                held,
                block(4),
                "decided in memory, not changed by the refusal"
            );
            assert!(
                out.contains(&std::format!(
                    "boot-control NOT written back: mirror {kept:?} {said}, so neither mirror is written"
                )),
                "{out}"
            );
            assert!(!out.contains(not_said), "{out}");
            assert_eq!(copies.newest(), newest);
        }
    }
}

/// At the top of the range nothing is written and the block is unchanged.
#[test]
fn an_exhausted_generation_writes_nothing() {
    let mut disk = Disk::blank();
    let mut svc = Service::new();
    let mut held = block(u64::MAX);
    assert_eq!(
        write_back(
            &mut held,
            &mut Copies::made(),
            &mut svc.call(&mut disk, ImageId::BOOTCTL)
        ),
        Err(WriteBackFault::Exhausted)
    );
    assert!(disk.writes.is_empty());
    assert_eq!(held, block(u64::MAX));
}

/// **Negative case 1, from `bootctl`'s side.** The one capability it holds reaches two sectors: a write to any other is refused by `storaged`,
/// by name, and reaches the device not at all. (The control is the write-back above, which uses the same call.)
#[test]
fn bootctl_cannot_write_any_other_sector_through_the_capability_it_holds() {
    let mut disk = Disk::blank();
    let mut svc = Service::new();
    let sector = [0xEE; SECTOR_BYTES];
    for lba in [0u64, 2, 32, 34, 65, 129, 193] {
        assert_eq!(
            write_sector(&mut svc.call(&mut disk, ImageId::BOOTCTL), lba, &sector),
            Err(WriteFault::Refused),
            "lba {lba}"
        );
    }
    assert!(
        disk.writes.is_empty(),
        "no refused write reached the device"
    );
    // The two it may write are served.
    for lba in [LBA_A, LBA_B] {
        write_sector(&mut svc.call(&mut disk, ImageId::BOOTCTL), lba, &sector).unwrap();
    }
}

/// R3 and R7's other half, in the owner: the block `init` hands over has this boot's try consumed **and that reaches the disk**, at the
/// next generation -- the thing that was only in memory until this line.
#[test]
fn the_try_consumed_at_the_handover_is_what_the_disk_then_holds() {
    let mut disk = Disk::seeded(&block(1));
    let mut svc = Service::new();
    let mut owner = Owner::new();
    let (bytes, n) = BootHandover::Created(block(1)).encode();
    let mut out = String::new();
    let _ = crate::tests::send_bytes(&mut owner, ImageId::INIT.0, &bytes[..n]);
    let persisted = owner.persist(&mut svc.call(&mut disk, ImageId::BOOTCTL), &mut out);
    assert_eq!(persisted, Some(Persisted::Both));
    assert!(
        out.contains("written back: generation 2, mirror B then mirror A"),
        "a block `init` made names A the newest, so B is written first: {out}"
    );
    match disk.selection() {
        BcbDiskSelection::BothDecoded { block, .. } => {
            assert!(block.generation == 2);
            assert_eq!(block.slot_a.remaining_tries, block.slot_a.tries_allowed - 1);
        }
        other => panic!("{other:?}"),
    }
}

/// A failed write-back says so, naming the mirror, and says what the next boot will do.
#[test]
fn a_failed_write_back_is_said_and_names_the_mirror() {
    let mut disk = Disk::seeded(&block(1));
    disk.fail = Some(0);
    let mut svc = Service::new();
    let mut held = block(1);
    let mut out = String::new();
    assert_eq!(
        persist(
            &mut held,
            &mut Copies::made(),
            &mut svc.call(&mut disk, ImageId::BOOTCTL),
            &mut out
        ),
        Persisted::Not(NotWritten::Failed(BcbMirror::B, WriteFault::Device))
    );
    assert!(
        out.contains("write-back FAILED at mirror B"),
        "the first write: {out}"
    );
}
