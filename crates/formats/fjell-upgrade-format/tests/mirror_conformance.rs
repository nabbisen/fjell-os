//! Verus conformance: the decision the boot makes over the two boot-control copies.
//! RFC-v0.17-004 §6, rewritten by RFC-0.57-006 D3. Bridges the Verus proof
//! (`verification/verus/boot-control/boot_decision.rs`) to the shipped `decide_bcb`, and, through it, to `select_bcb_sectors`.
//!
//! **Every combination:** four kinds of copy on each side (a block, damaged, foreign, unreadable), three orders of the two generations
//! where both are blocks (A lower, equal, A higher), each at both ends of the `u64` range as well as the middle. The expected answers are
//! the table [`SPECIFICATION`], written out from the proof's specification and the rules of RFC-0.57-006 D2 -- **not computed by code
//! that resembles the function**. The write permission of a copy that gave no block is tested the same way, for every fault.
//!
//! Marker on success: CONFORMANCE:BOOT-CONTROL-MIRROR:PASS

use fjell_upgrade_format::{
    BcbCopy, BcbDamage, BcbDiskSelection, BcbFault, BcbForeign, BcbMirror, BcbSectorFault,
    BootControlBlock, OtherCopy, decide_bcb, select_bcb_sectors,
};

/// One kind of copy: what a mirror gave.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Block,
    Damaged,
    Foreign,
    Unreadable,
}
use Kind::{Block, Damaged, Foreign, Unreadable};

/// The answer, in the proof's own words.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    UseA,
    UseB,
    /// A new block may be created.
    Create,
    /// No block to use, and none may be written.
    WriteNothing,
}
use Answer::{Create, UseA, UseB, WriteNothing};

/// How the two generations stand, when both copies are blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Order {
    ALower,
    Equal,
    AHigher,
}
use Order::{AHigher, ALower, Equal};

/// **The specification, as a table** (`proof: select`, RFC-0.57-006 D2). A row is `(A, B, answer when the generations are ALower,
/// Equal, AHigher)`. Where one side is not a block the generations do not matter, so the three answers are the same.
///
/// * Create only when both are damaged: the 4th row is the only one with `Create`.
/// * A lone block is used, whatever the other copy is: rows 2, 3, 5, 9, 13 and 14.
/// * Between two blocks the higher generation wins and A wins a tie: row 1.
/// * Every other pair is `WriteNothing`: a foreign or unreadable copy is not nothing.
const SPECIFICATION: [(Kind, Kind, [Answer; 3]); 16] = [
    (Block, Block, [UseB, UseA, UseA]),
    (Block, Damaged, [UseA, UseA, UseA]),
    (Block, Foreign, [UseA, UseA, UseA]),
    (Block, Unreadable, [UseA, UseA, UseA]),
    (Damaged, Block, [UseB, UseB, UseB]),
    (Damaged, Damaged, [Create, Create, Create]),
    (Damaged, Foreign, [WriteNothing, WriteNothing, WriteNothing]),
    (
        Damaged,
        Unreadable,
        [WriteNothing, WriteNothing, WriteNothing],
    ),
    (Foreign, Block, [UseB, UseB, UseB]),
    (Foreign, Damaged, [WriteNothing, WriteNothing, WriteNothing]),
    (Foreign, Foreign, [WriteNothing, WriteNothing, WriteNothing]),
    (
        Foreign,
        Unreadable,
        [WriteNothing, WriteNothing, WriteNothing],
    ),
    (Unreadable, Block, [UseB, UseB, UseB]),
    (
        Unreadable,
        Damaged,
        [WriteNothing, WriteNothing, WriteNothing],
    ),
    (
        Unreadable,
        Foreign,
        [WriteNothing, WriteNothing, WriteNothing],
    ),
    (
        Unreadable,
        Unreadable,
        [WriteNothing, WriteNothing, WriteNothing],
    ),
];

/// Pairs of generations in each order, at both ends of the range and in the middle.
const ALOWER: [(u64, u64); 4] = [(0, 1), (7, 9), (u64::MAX - 1, u64::MAX), (0, u64::MAX)];
const EQUAL: [(u64, u64); 3] = [(0, 0), (7, 7), (u64::MAX, u64::MAX)];
const AHIGHER: [(u64, u64); 4] = [(1, 0), (9, 7), (u64::MAX, u64::MAX - 1), (u64::MAX, 0)];

fn generations(order: Order) -> &'static [(u64, u64)] {
    match order {
        ALower => &ALOWER,
        Equal => &EQUAL,
        AHigher => &AHIGHER,
    }
}

fn block(generation: u64) -> BootControlBlock {
    let mut b = BootControlBlock::new(generation);
    b.seal();
    b
}

/// The copy of this kind. A block has `generation`; a fault is one of the several each kind has, chosen by `variant`.
fn copy(kind: Kind, generation: u64, variant: usize) -> BcbCopy {
    match kind {
        Block => Ok(block(generation)),
        Damaged => Err(BcbSectorFault::Undecodable(BcbFault::Damaged(
            [BcbDamage::Short, BcbDamage::BadMagic, BcbDamage::BadCrc][variant % 3],
        ))),
        Foreign => Err(BcbSectorFault::Undecodable(BcbFault::Foreign(
            match variant % 5 {
                0 => BcbForeign::Version { found: 4 },
                1 => BcbForeign::SlotState { found: 9 },
                2 => BcbForeign::SlotId { found: 9 },
                3 => BcbForeign::Confirmed { found: 2 },
                _ => BcbForeign::Tries {
                    remaining: 4,
                    allowed: 3,
                },
            },
        ))),
        Unreadable => Err(BcbSectorFault::Unreadable),
    }
}

/// What the decision answered, in the table's words, and whether it **carried what it was given**: the block it names is the one that was
/// passed in at that mirror, and the faults of an answer with none are the ones that were passed in.
fn answer(got: &BcbDiskSelection, a: &BcbCopy, b: &BcbCopy) -> Result<Answer, String> {
    match got {
        BcbDiskSelection::BothDecoded { mirror, block }
        | BcbDiskSelection::OnlyDecoded { mirror, block, .. } => {
            let given = match mirror {
                BcbMirror::A => a,
                BcbMirror::B => b,
            };
            if given.as_ref() != Ok(block) {
                return Err(format!(
                    "the block named at {mirror:?} is not the one given there: {got:?}"
                ));
            }
            if let BcbDiskSelection::OnlyDecoded { other, .. } = got {
                let other_given = match mirror {
                    BcbMirror::A => b,
                    BcbMirror::B => a,
                };
                if other_given.as_ref().err() != Some(other) {
                    return Err(format!(
                        "the fault of the other copy is not the one given: {got:?}"
                    ));
                }
            }
            Ok(match mirror {
                BcbMirror::A => UseA,
                BcbMirror::B => UseB,
            })
        }
        BcbDiskSelection::NoneValid { a: da, b: db } => {
            let ok = a.as_ref().err() == Some(&BcbSectorFault::Undecodable(BcbFault::Damaged(*da)))
                && b.as_ref().err() == Some(&BcbSectorFault::Undecodable(BcbFault::Damaged(*db)));
            if ok {
                Ok(Create)
            } else {
                Err(format!("the damage is not the one given: {got:?}"))
            }
        }
        BcbDiskSelection::Unusable { a: fa, b: fb } => {
            if a.as_ref().err() == Some(fa) && b.as_ref().err() == Some(fb) {
                Ok(WriteNothing)
            } else {
                Err(format!("the faults are not the ones given: {got:?}"))
            }
        }
    }
}

#[test]
fn every_pair_of_copies_has_the_answer_the_specification_gives() {
    let mut cases = 0;
    for (ka, kb, answers) in SPECIFICATION {
        for (i, order) in [ALower, Equal, AHigher].into_iter().enumerate() {
            for &(ga, gb) in generations(order) {
                // Every variant of a fault, on each side, so the answer cannot depend on which damage or which foreign reason it was.
                for va in 0..5 {
                    for vb in 0..5 {
                        let (a, b) = (copy(ka, ga, va), copy(kb, gb, vb));
                        let got = decide_bcb(a, b);
                        let said = answer(&got, &a, &b)
                            .unwrap_or_else(|why| panic!("{ka:?}/{kb:?} {ga}/{gb}: {why}"));
                        assert_eq!(said, answers[i], "{ka:?} at {ga}, {kb:?} at {gb}: {got:?}");
                        cases += 1;
                    }
                }
            }
        }
    }
    assert!(cases > 1000, "{cases}");
}

/// The table's own shape, so a row cannot be dropped or the three answers disagree where the generations do not matter.
#[test]
fn the_specification_table_is_whole() {
    assert_eq!(SPECIFICATION.len(), 16);
    for ka in [Block, Damaged, Foreign, Unreadable] {
        for kb in [Block, Damaged, Foreign, Unreadable] {
            assert_eq!(
                SPECIFICATION
                    .iter()
                    .filter(|(a, b, _)| *a == ka && *b == kb)
                    .count(),
                1,
                "{ka:?}/{kb:?}"
            );
        }
    }
    for (ka, kb, answers) in SPECIFICATION {
        if !(ka == Block && kb == Block) {
            assert!(answers.iter().all(|x| *x == answers[0]), "{ka:?}/{kb:?}");
        }
        assert_eq!(
            answers.iter().any(|x| *x == Create),
            ka == Damaged && kb == Damaged,
            "{ka:?}/{kb:?}"
        );
    }
}

/// The boot reaches the decision through the sectors. The same table, over what the sectors hold: a block's bytes, a blank sector
/// (damaged), a sector of another version (foreign), and no sector at all (unreadable).
#[test]
fn the_sectors_are_decided_by_the_same_table() {
    let mut other_version = block(3).encode();
    other_version[8] = 4; // the version field; checked before the checksum
    let bytes = |kind: Kind, generation: u64| -> Option<Vec<u8>> {
        match kind {
            Block => Some(block(generation).encode().to_vec()),
            Damaged => Some(vec![0u8; fjell_upgrade_format::BCB_BYTES]),
            Foreign => Some(other_version.to_vec()),
            Unreadable => None,
        }
    };
    for (ka, kb, answers) in SPECIFICATION {
        for (i, order) in [ALower, Equal, AHigher].into_iter().enumerate() {
            for &(ga, gb) in generations(order) {
                let (sa, sb) = (bytes(ka, ga), bytes(kb, gb));
                let got = select_bcb_sectors(sa.as_deref(), sb.as_deref());
                let said = match got {
                    BcbDiskSelection::BothDecoded {
                        mirror: BcbMirror::A,
                        ..
                    }
                    | BcbDiskSelection::OnlyDecoded {
                        mirror: BcbMirror::A,
                        ..
                    } => UseA,
                    BcbDiskSelection::BothDecoded {
                        mirror: BcbMirror::B,
                        ..
                    }
                    | BcbDiskSelection::OnlyDecoded {
                        mirror: BcbMirror::B,
                        ..
                    } => UseB,
                    BcbDiskSelection::NoneValid { .. } => Create,
                    BcbDiskSelection::Unusable { .. } => WriteNothing,
                };
                assert_eq!(said, answers[i], "{ka:?} at {ga}, {kb:?} at {gb}: {got:?}");
            }
        }
    }
}

/// **The write permission** (RFC-0.57-005 D4, D7), for every fault, from the specification and not from the function: a copy that is
/// damaged holds nothing to keep and may be written; one of another version is not understood, one that was not read is not read; neither
/// may be written.
#[test]
fn the_write_permission_of_a_copy_that_gave_no_block_is_the_specifications() {
    for v in 0..3 {
        let Err(fault) = copy(Damaged, 0, v) else {
            unreachable!()
        };
        assert_eq!(
            fault.other_copy(),
            OtherCopy::MayBeWritten,
            "damaged variant {v}"
        );
    }
    for v in 0..5 {
        let Err(fault) = copy(Foreign, 0, v) else {
            unreachable!()
        };
        assert_eq!(
            fault.other_copy(),
            OtherCopy::NotUnderstood,
            "foreign variant {v}"
        );
    }
    assert_eq!(BcbSectorFault::Unreadable.other_copy(), OtherCopy::NotRead);
    // And the permission is the one `may_be_written` states: only the damaged one.
    assert!(OtherCopy::MayBeWritten.may_be_written());
    assert!(!OtherCopy::NotUnderstood.may_be_written());
    assert!(!OtherCopy::NotRead.may_be_written());
}

#[test]
fn the_decision_is_total_over_the_matrix() {
    // BCB-VERUS-005: every combination yields one defined answer, without panicking -- the loops above ran each; this one names it.
    let kinds = [Block, Damaged, Foreign, Unreadable];
    for ka in kinds {
        for kb in kinds {
            let _ = decide_bcb(copy(ka, 1, 0), copy(kb, 2, 0));
        }
    }
    println!("CONFORMANCE:BOOT-CONTROL-MIRROR:PASS");
}

/// **The top of the range** (RFC-0.57-006 D2, `raise` in the proof): the generation is raised by one, and at `u64::MAX` it is refused and
/// the block is left as it was, not wrapped to a generation every other copy would outrank.
#[test]
fn the_generation_is_raised_by_one_and_refused_at_the_top() {
    for (from, to) in [
        (0u64, 1u64),
        (7, 8),
        (u64::MAX - 2, u64::MAX - 1),
        (u64::MAX - 1, u64::MAX),
    ] {
        let mut b = BootControlBlock::new(from);
        assert!(b.raise_generation().is_ok(), "{from}");
        assert!(b.generation == to, "{from}: raised to {}", b.generation);
    }
    let mut b = BootControlBlock::new(u64::MAX);
    assert!(b.raise_generation().is_err());
    assert!(
        b.generation == u64::MAX,
        "refused, and not changed: {}",
        b.generation
    );
}
