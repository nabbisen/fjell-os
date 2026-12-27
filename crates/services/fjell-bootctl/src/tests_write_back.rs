//! RFC-0.55-003 R3, R4 (the host half), and negative cases 1, 4 and 5: what `bootctl` writes, in what order, and what the next boot makes of
//! what an interruption leaves. Every write goes through **the real `storaged` service and its real policy**, as `bootctl`, over a disk
//! that can be made to fail or tear a write.

use super::*;
use crate::write_back::{WRITE_ORDER, WriteBackFault, persist, write_back};
use fjell_service_api::storaged::{WriteFault, write_sector};
use fjell_storaged::{BlockDevice, SECTOR_BYTES, Storaged, sender_identity};
use fjell_store_format::{LBA_BOOT_CTL_A_START as LBA_A, LBA_BOOT_CTL_B_START as LBA_B};
use fjell_upgrade_format::{
    BcbDiskSelection, BcbFault, BcbMirror, BcbSectorFault, select_bcb_sectors,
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
}

impl Disk {
    fn blank() -> Self {
        Disk {
            sectors: std::vec![[0u8; SECTOR_BYTES]; 200],
            writes: Vec::new(),
            fail: None,
            tear: None,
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
        if self.fail == Some(n) {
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

/// **R3, and the order D7 makes the safety argument.** Mirror A is written first, then mirror B, each once, and both then hold the block at
/// **one more than it had**.
#[test]
fn a_write_back_writes_mirror_a_then_mirror_b_at_the_next_generation() {
    let mut disk = Disk::seeded(&block(4));
    let mut svc = Service::new();
    let mut held = block(4);
    write_back(&mut held, &mut svc.call(&mut disk, ImageId::BOOTCTL)).unwrap();
    assert_eq!(disk.writes, [LBA_A, LBA_B], "A, then B, and nothing else");
    assert_eq!(WRITE_ORDER.map(|(_, lba)| lba), [LBA_A, LBA_B]);
    assert!(
        held.generation == 5,
        "the block in memory is the one written"
    );
    // Both mirrors hold it, and selection resolves to it.
    assert_eq!(disk.sectors[LBA_A as usize], disk.sectors[LBA_B as usize]);
    assert_eq!(decoded(&disk.selection()), ("A", 5));
}

/// **Negative case 4.** Every write-back raises the generation: after *n* of them it is *n* above where it began, never equal to the
/// last. (A write-back that left it equal would make a torn pair look like a healthy one.)
#[test]
fn every_write_back_raises_the_generation_and_never_leaves_it_equal() {
    let mut disk = Disk::seeded(&block(1));
    let mut svc = Service::new();
    let mut held = block(1);
    let mut last = 1;
    for n in 1..=5u64 {
        write_back(&mut held, &mut svc.call(&mut disk, ImageId::BOOTCTL)).unwrap();
        let (_, g) = decoded(&disk.selection());
        assert_eq!(g, 1 + n, "after write-back {n}");
        assert_ne!(g, last, "the generation did not move");
        last = g;
    }
}

/// **R4, the first interruption: between the mirrors.** A holds the new block, B the old: the next boot selects A, the completed one, with
/// no operator action.
#[test]
fn an_interruption_between_the_mirrors_is_resolved_to_the_completed_one() {
    let mut disk = Disk::seeded(&block(4));
    disk.fail = Some(1); // the second write, B, never lands
    let mut svc = Service::new();
    let mut held = block(4);
    assert_eq!(
        write_back(&mut held, &mut svc.call(&mut disk, ImageId::BOOTCTL)),
        Err(WriteBackFault::Mirror(BcbMirror::B, WriteFault::Device))
    );
    assert_eq!(disk.writes, [LBA_A, LBA_B], "A was written first");
    assert_eq!(
        decoded(&disk.selection()),
        ("A", 5),
        "A is at the new generation, B at the old: selection takes the higher"
    );
}

/// **R4, the second: during the first.** A is torn -- it fails its checksum, *damaged* -- and B still holds the previous block, intact: the
/// next boot selects B, at the old generation, and the node boots as it would have.
#[test]
fn an_interruption_during_the_first_write_leaves_the_previous_block_intact() {
    let mut disk = Disk::seeded(&block(4));
    disk.tear = Some(0);
    let mut svc = Service::new();
    let mut held = block(4);
    assert_eq!(
        write_back(&mut held, &mut svc.call(&mut disk, ImageId::BOOTCTL)),
        Err(WriteBackFault::Mirror(BcbMirror::A, WriteFault::Device))
    );
    assert_eq!(
        disk.writes,
        [LBA_A],
        "nothing was written after the torn write"
    );
    match disk.selection() {
        BcbDiskSelection::OnlyDecoded {
            mirror: BcbMirror::B,
            block,
            other: BcbSectorFault::Undecodable(BcbFault::Damaged(_)),
        } => assert!(block.generation == 4, "the previous block, untouched"),
        other => panic!("expected B alone, A damaged: {other:?}"),
    }
}

/// **Negative case 5, by its consequence.** With the order reversed the first write is B's, so an interruption during it damages B and
/// leaves A: this test, which says *A* is the torn one, is the one that goes red.
#[test]
fn the_first_write_is_mirror_a_and_the_second_is_mirror_b() {
    assert_eq!(WRITE_ORDER[0], (BcbMirror::A, LBA_A));
    assert_eq!(WRITE_ORDER[1], (BcbMirror::B, LBA_B));
}

/// A write-back after an interrupted one overtakes the mirror it left behind: the pair is healthy again, at a generation above both.
#[test]
fn the_next_write_back_overtakes_what_an_interruption_left() {
    let mut disk = Disk::seeded(&block(4));
    disk.fail = Some(1);
    let mut svc = Service::new();
    let mut held = block(4);
    let _ = write_back(&mut held, &mut svc.call(&mut disk, ImageId::BOOTCTL));
    disk.fail = None;
    write_back(&mut held, &mut svc.call(&mut disk, ImageId::BOOTCTL)).unwrap();
    assert_eq!(decoded(&disk.selection()), ("A", 6));
    assert_eq!(disk.sectors[LBA_A as usize], disk.sectors[LBA_B as usize]);
}

/// At the top of the range nothing is written and the block is unchanged.
#[test]
fn an_exhausted_generation_writes_nothing() {
    let mut disk = Disk::blank();
    let mut svc = Service::new();
    let mut held = block(u64::MAX);
    assert_eq!(
        write_back(&mut held, &mut svc.call(&mut disk, ImageId::BOOTCTL)),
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
    let held = owner.block().expect("told");
    assert!(persist(
        held,
        &mut svc.call(&mut disk, ImageId::BOOTCTL),
        &mut out
    ));
    assert!(
        out.contains("written back: generation 2, mirror A then mirror B"),
        "{out}"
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
    assert!(!persist(
        &mut held,
        &mut svc.call(&mut disk, ImageId::BOOTCTL),
        &mut out
    ));
    assert!(out.contains("write-back FAILED at mirror A"), "{out}");
}
