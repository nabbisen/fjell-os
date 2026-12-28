//! RFC-0.57-005 (E-175): **no sequence of interrupted write-backs leaves the node without a usable boot-control copy, or with an older one.**
//!
//! Every write-back is two writes, and each of the two can complete, be stopped before it, or be torn while it is made. A write-back is
//! therefore one of five things -- it completes; it stops before its first write; it is torn during its first; it stops before its second;
//! it is torn during its second -- and a run of six of them is one of 5^6 = 15,625 sequences. Each is driven through **the real
//! `write_back`, the real `storaged` and its policy, and the disk the other tests use**, and after every step the disk is read the way the
//! next boot reads it: there must be a usable copy, and its generation must not be lower than the last usable one.
//!
//! A boot between two write-backs is `init`'s selection from the sectors, handed over (the mapping `init` makes, which a test in this crate
//! cannot call, is [`told_from_the_disk`]). Three families: a boot before **every** write-back (the way the node runs, a write-back per
//! boot), **no** boot between them (the second write-back of one boot, after the first failed: criterion 2), and every pattern of boots
//! between them for shorter runs.

use super::*;
use crate::tests_write_back::{Disk, Service};
use crate::write_back::Persisted;
use fjell_upgrade_format::{BcbDiskSelection, OtherCopy};
use std::format;
use std::string::String;
use std::vec::Vec;

/// What happened to one write-back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    /// Both writes completed.
    Completes,
    /// The machine stopped before the n-th write (0-based): nothing of it reached the disk.
    StopsBefore(usize),
    /// The n-th write was torn: half its sector is new, half old, and the checksum no longer holds.
    TearsDuring(usize),
}

const FATES: [Fate; 5] = [
    Fate::Completes,
    Fate::StopsBefore(0),
    Fate::TearsDuring(0),
    Fate::StopsBefore(1),
    Fate::TearsDuring(1),
];

/// What `init` hands over for a disk it can select from. The usable cases only: a disk with no usable copy is what the test exists to
/// refuse, and it is refused before this is asked.
fn told_from_the_disk(disk: &Disk) -> BootHandover {
    match disk.selection() {
        BcbDiskSelection::BothDecoded { mirror, block } => BootHandover::Selected {
            mirror,
            block,
            other: OtherCopy::MayBeWritten,
        },
        BcbDiskSelection::OnlyDecoded {
            mirror,
            block,
            other,
        } => BootHandover::Selected {
            mirror,
            block,
            other: other.other_copy(),
        },
        other => panic!("a usable copy was expected, not {other:?}"),
    }
}

/// The generation of the copy a boot would select, or `None` when there is none.
fn usable_generation(disk: &Disk) -> Option<u64> {
    match disk.selection() {
        BcbDiskSelection::BothDecoded { block, .. }
        | BcbDiskSelection::OnlyDecoded { block, .. } => Some(number(block.generation)),
        _ => None,
    }
}

/// A generation as a number **for this test's comparison only**. The type has no ordering and no accessor, on purpose
/// (`BcbGeneration`'s own page); what it can do is be shown, and the test reads what it shows.
pub(crate) fn number(generation: fjell_upgrade_format::BcbGeneration) -> u64 {
    format!("{generation}")
        .parse()
        .expect("a generation is a number")
}

/// One boot's owner of the block, over a disk.
struct Node {
    disk: Disk,
    svc: Service,
    owner: Owner,
}

impl Node {
    /// A pair at `generation`, both copies the same, as `init` leaves one.
    fn at(generation: u64) -> Self {
        let mut block = BootControlBlock::new(generation);
        block.seal();
        let disk = Disk::seeded(&block);
        let mut node = Node {
            disk,
            svc: Service::new(),
            owner: Owner::new(),
        };
        node.boot();
        node
    }

    /// A new boot: `init` selects from the disk and tells a new `bootctl`.
    fn boot(&mut self) {
        let (bytes, n) = told_from_the_disk(&self.disk).encode();
        self.owner = Owner::new();
        let (reply, out) = crate::tests::send_bytes(&mut self.owner, ImageId::INIT.0, &bytes[..n]);
        assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
    }

    /// One write-back of what the owner holds, ending as `fate` says.
    fn write_back(&mut self, fate: Fate) {
        self.write_back_by(fate, write_back_of);
    }

    /// The same, by `writer`: the real write-back, or -- in the control -- the one that was shipped.
    fn write_back_by(&mut self, fate: Fate, writer: Writer) {
        let at = self.disk.writes.len();
        self.disk.fail = None;
        self.disk.tear = None;
        match fate {
            Fate::Completes => {}
            Fate::StopsBefore(n) => self.disk.fail = Some(at + n),
            Fate::TearsDuring(n) => self.disk.tear = Some(at + n),
        }
        let mut out = String::new();
        let completed = writer(&mut self.owner, &mut self.svc, &mut self.disk, &mut out);
        assert_eq!(completed, fate == Fate::Completes, "{fate:?}: {out}");
        self.disk.fail = None;
        self.disk.tear = None;
    }
}

/// A way to write back what an owner holds, through the real `storaged`; whether both mirrors now hold it.
type Writer = fn(&mut Owner, &mut Service, &mut Disk, &mut String) -> bool;

/// The write-back of what `owner` holds, through the real `storaged`. Whether both mirrors now hold it.
fn write_back_of(owner: &mut Owner, svc: &mut Service, disk: &mut Disk, out: &mut String) -> bool {
    owner
        .persist(&mut svc.call(disk, ImageId::BOOTCTL), out)
        .is_some_and(Persisted::both)
}

/// What one family of sequences found.
#[derive(Debug, Default)]
struct Tally {
    sequences: usize,
    /// Sequences whose **first** violation was a step after which no copy could be used.
    no_usable_copy: usize,
    /// ...or after which the usable copy was an earlier generation than before.
    went_back: usize,
    /// The first violation, by the sequence that made it.
    first: Option<String>,
}

impl Tally {
    fn violations(&self) -> usize {
        self.no_usable_copy + self.went_back
    }
}

/// Run every sequence of `len` write-backs from a pair at generation 4. `boot_before(i)` says whether a new boot precedes write-back `i`.
fn explore(len: usize, boot_before: impl Fn(usize) -> bool, writer: Writer) -> Tally {
    let mut tally = Tally::default();
    let mut digits = std::vec![0usize; len];
    loop {
        tally.sequences += 1;
        let fates: Vec<Fate> = digits.iter().map(|&d| FATES[d]).collect();
        let mut node = Node::at(4);
        let mut last = usable_generation(&node.disk).expect("seeded");
        for (i, &fate) in fates.iter().enumerate() {
            if i > 0 && boot_before(i) {
                node.boot();
            }
            node.write_back_by(fate, writer);
            let then = usable_generation(&node.disk);
            let what = match then {
                None => {
                    tally.no_usable_copy += 1;
                    Some("no usable copy")
                }
                Some(g) if g < last => {
                    tally.went_back += 1;
                    Some("an earlier generation")
                }
                Some(g) => {
                    last = g;
                    None
                }
            };
            if let Some(what) = what {
                tally.first.get_or_insert_with(|| {
                    format!("{what} after step {i} of {:?} (boots: {:?}); was generation {last}, disk selects {then:?}", &fates[..=i], (0..=i).map(|k| k > 0 && boot_before(k)).collect::<Vec<_>>())
                });
                break;
            }
        }
        // The next sequence: an odometer over the five fates.
        let mut at = 0;
        loop {
            if at == len {
                return tally;
            }
            digits[at] += 1;
            if digits[at] < FATES.len() {
                break;
            }
            digits[at] = 0;
            at += 1;
        }
    }
}

fn assert_none(what: &str, tally: Tally) {
    assert!(
        tally.violations() == 0,
        "{what}: of {} sequences, {} ended with no usable copy and {} went back a generation (counted at each sequence's first violation); the first: {}",
        tally.sequences,
        tally.no_usable_copy,
        tally.went_back,
        tally.first.as_deref().unwrap_or("-"),
    );
}

/// **Criterion 1.** Every sequence of six write-backs, one boot to each -- the way a node runs.
#[test]
fn no_sequence_of_six_interrupted_write_backs_loses_the_copy_or_goes_back_a_generation() {
    let tally = explore(6, |_| true, write_back_of);
    assert_eq!(tally.sequences, 15_625);
    assert_none("a boot before every write-back", tally);
}

/// **Criterion 2.** The same, with no boot between them: a write-back after one that failed, in the same boot, from the block in memory.
#[test]
fn no_sequence_of_six_write_backs_within_one_boot_loses_the_copy_or_goes_back_a_generation() {
    let tally = explore(6, |_| false, write_back_of);
    assert_eq!(tally.sequences, 15_625);
    assert_none("six write-backs in one boot", tally);
}

/// **Criterion 2, as written:** two write-backs in one boot, the first of which failed, in every way it can.
#[test]
fn a_second_write_back_in_the_boot_after_a_failed_first_never_loses_the_copy() {
    let tally = explore(2, |_| false, write_back_of);
    assert_eq!(tally.sequences, 25);
    assert_none("two write-backs in one boot", tally);
}

/// Every pattern of boots between five write-backs: the two families above are the ends of this, and a node can be anywhere in it (a
/// verdict held, a restart, a boot that wrote nothing).
#[test]
fn no_pattern_of_boots_between_five_write_backs_loses_the_copy_or_goes_back_a_generation() {
    let mut sequences = 0;
    for mask in 0..16usize {
        let tally = explore(5, |i| mask >> (i - 1) & 1 == 1, write_back_of);
        sequences += tally.sequences;
        assert_none(
            &format!("boots between write-backs, pattern {mask:04b}"),
            tally,
        );
    }
    assert_eq!(sequences, 16 * 3_125);
}

/// **The writer that was shipped**, kept here as a control and nowhere else: the generation raised, the block sealed, **mirror A written, then
/// mirror B, whichever mirror is the newest**. The write-back this replaced did exactly this.
fn the_constant_order_that_was_shipped(
    owner: &mut Owner,
    svc: &mut Service,
    disk: &mut Disk,
    _out: &mut String,
) -> bool {
    use fjell_service_api::storaged::write_sector;
    let block = owner.block().expect("told");
    block
        .raise_generation()
        .expect("not at the top of the range");
    block.seal();
    let mut sector = [0u8; fjell_storaged::SECTOR_BYTES];
    sector[..fjell_upgrade_format::BCB_BYTES].copy_from_slice(&block.encode());
    let mut call = svc.call(disk, ImageId::BOOTCTL);
    [
        fjell_store_format::LBA_BOOT_CTL_A_START,
        fjell_store_format::LBA_BOOT_CTL_B_START,
    ]
    .into_iter()
    .all(|lba| write_sector(&mut call, lba, &sector).is_ok())
}

/// **The explorer finds what it is for.** Driven by the writer that was shipped, the same enumeration counts the figures that were measured
/// when E-175 was found -- 4,121 sequences ending with no usable copy and 2,577 that go back a generation -- with a boot before every
/// write-back and with none. A test that finds nothing proves nothing until it is shown to find something, and this is the something: its
/// counting, its two kinds of violation and its first-violation report, run on a writer known to be wrong.
#[test]
fn the_explorer_counts_what_the_constant_order_did() {
    for (what, boot) in [
        ("a boot before every write-back", true),
        ("one boot", false),
    ] {
        let tally = explore(6, |_| boot, the_constant_order_that_was_shipped);
        assert_eq!(tally.sequences, 15_625, "{what}");
        assert_eq!(tally.no_usable_copy, 4_121, "{what}");
        assert_eq!(tally.went_back, 2_577, "{what}");
        let first = tally.first.as_deref().expect("a violation was reported");
        assert!(
            first.contains("after step") && first.contains("was generation"),
            "{what}: {first}"
        );
    }
}

/// And it sees a step back, and a disk with nothing on it, when handed a disk that is already so: the three states it has words for.
#[test]
fn the_explorer_tells_a_whole_disk_from_a_step_back_from_a_ruined_one() {
    let flip = |node: &mut Node, lba: u64| node.disk.sectors[lba as usize][11] ^= 0xFF;
    let (a, b) = (
        fjell_store_format::LBA_BOOT_CTL_A_START,
        fjell_store_format::LBA_BOOT_CTL_B_START,
    );
    // Whole: both copies at 4, then one write-back, and the usable generation is one more.
    let mut node = Node::at(4);
    assert_eq!(usable_generation(&node.disk), Some(4));
    node.write_back(Fate::Completes);
    assert_eq!(usable_generation(&node.disk), Some(5));
    // A step back: the newer copy damaged leaves the older, and the explorer's measure reads the lower generation.
    flip(&mut node, a);
    node.disk.sectors[b as usize] = {
        let mut old = BootControlBlock::new(4);
        old.seal();
        let mut s = [0u8; fjell_storaged::SECTOR_BYTES];
        s[..fjell_upgrade_format::BCB_BYTES].copy_from_slice(&old.encode());
        s
    };
    assert_eq!(usable_generation(&node.disk), Some(4));
    // Ruined: both damaged.
    flip(&mut node, b);
    assert_eq!(usable_generation(&node.disk), None);
}
