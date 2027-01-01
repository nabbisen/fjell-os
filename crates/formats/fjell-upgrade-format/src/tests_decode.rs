//! RFC-0.55-001 R1/R2 and D3-D5: the parse direction, and what two sectors mean.

extern crate std;
use crate::*;

/// A block with every field distinct, so a field read from the wrong place shows.
fn busy(generation: u64) -> BootControlBlock {
    let mut b = BootControlBlock {
        magic: BOOT_CTL_MAGIC,
        version: BOOT_CONTROL_VERSION,
        generation: BcbGeneration(generation),
        active_slot: SlotId::B as u8,
        last_confirmed_slot: SlotId::A as u8,
        candidate_slot: SlotId::B as u8,
        slot_a: SlotInfo {
            state: SlotState::Confirmed,
            image_generation: 0x0102_0304_0506_0708,
            confirmed: 1,
            tries_allowed: 5,
            remaining_tries: 4,
        },
        slot_b: SlotInfo {
            state: SlotState::Candidate,
            image_generation: 0x1112_1314_1516_1718,
            confirmed: 0,
            tries_allowed: 7,
            remaining_tries: 2,
        },
        crc32: 0,
    };
    b.seal();
    b
}

fn sector(bytes: &[u8]) -> [u8; 512] {
    let mut s = [0u8; 512];
    s[..bytes.len()].copy_from_slice(bytes);
    s
}

/// `busy`'s bytes with one byte replaced and the CRC recomputed: a **whole** block
/// holding that byte, as another writer would leave it.
fn resealed_with(at: usize, value: u8) -> [u8; BCB_BYTES] {
    let mut bytes = busy(9).encode();
    bytes[at] = value;
    let crc = crc32(&bytes[..BCB_BYTES - 4]);
    bytes[BCB_BYTES - 4..].copy_from_slice(&crc.to_le_bytes());
    bytes
}

// The offsets `write_covered` gives these fields.
const ACTIVE_SLOT: usize = 18;
const LAST_CONFIRMED_SLOT: usize = 19;
const CANDIDATE_SLOT: usize = 20;
const SLOT_A_STATE: usize = 21;
const SLOT_B_STATE: usize = 33;
// ...and, from each slot's state byte: its `confirmed`, `tries_allowed` and `remaining_tries`.
const CONFIRMED: usize = 9;
const TRIES_ALLOWED: usize = 10;
const REMAINING_TRIES: usize = 11;

const DAMAGED_MAGIC: BcbFault = BcbFault::Damaged(BcbDamage::BadMagic);

#[test]
fn decode_is_the_inverse_of_encode() {
    let b = busy(9);
    assert_eq!(BootControlBlock::decode(&b.encode()), Ok(b));
    // ...and of a whole sector, as the boot reads it.
    assert_eq!(BootControlBlock::decode(&sector(&b.encode())), Ok(b));
    // Every byte of the block went somewhere: encoding what was decoded gives it back.
    let again = BootControlBlock::decode(&b.encode()).expect("decodes");
    assert_eq!(again.encode(), b.encode());
    assert!(again.is_valid());
}

#[test]
fn the_offsets_these_tests_use_are_the_formats() {
    let bytes = busy(9).encode();
    assert_eq!(bytes[ACTIVE_SLOT], SlotId::B as u8);
    assert_eq!(bytes[LAST_CONFIRMED_SLOT], SlotId::A as u8);
    assert_eq!(bytes[CANDIDATE_SLOT], SlotId::B as u8);
    assert_eq!(bytes[SLOT_A_STATE], SlotState::Confirmed.as_u8());
    assert_eq!(bytes[SLOT_B_STATE], SlotState::Candidate.as_u8());
    // `busy` gives the two slots different numbers, so a wrong offset reads one.
    for (slot, confirmed, allowed, remaining) in [(SLOT_A_STATE, 1, 5, 4), (SLOT_B_STATE, 0, 7, 2)]
    {
        assert_eq!(bytes[slot + CONFIRMED], confirmed);
        assert_eq!(bytes[slot + TRIES_ALLOWED], allowed);
        assert_eq!(bytes[slot + REMAINING_TRIES], remaining);
    }
}

#[test]
fn too_few_bytes_and_a_blank_sector_are_damage() {
    let b = busy(9).encode();
    assert_eq!(
        BootControlBlock::decode(&b[..BCB_BYTES - 1]),
        Err(BcbFault::Damaged(BcbDamage::Short))
    );
    assert_eq!(BootControlBlock::decode(&[0u8; 512]), Err(DAMAGED_MAGIC));
    assert_eq!(BootControlBlock::decode(&[0xFFu8; 512]), Err(DAMAGED_MAGIC));
}

/// R2: **every** single-bit flip of the block is refused, the stored CRC's included.
/// Which reason depends on where it lands, and only the version's is not damage.
#[test]
fn every_single_bit_flip_is_refused() {
    let good = busy(9).encode();
    for byte in 0..BCB_BYTES {
        for bit in 0..8 {
            let mut bad = good;
            bad[byte] ^= 1 << bit;
            let fault = BootControlBlock::decode(&bad).expect_err("a flipped bit was accepted");
            match byte {
                0..8 => assert_eq!(fault, DAMAGED_MAGIC, "byte {byte} bit {bit}"),
                8..10 => assert!(
                    matches!(fault, BcbFault::Foreign(BcbForeign::Version { .. })),
                    "byte {byte} bit {bit}: {fault:?}"
                ),
                _ => assert_eq!(
                    fault,
                    BcbFault::Damaged(BcbDamage::BadCrc),
                    "byte {byte} bit {bit}"
                ),
            }
        }
    }
}

/// D3: another version is not nothing -- and is reported as that even though its
/// checksum does not match either.
#[test]
fn another_version_is_foreign() {
    for version in [0u16, 1, 2, 4, u16::MAX] {
        let mut b = busy(9);
        b.version = version;
        b.seal();
        let foreign = Err(BcbFault::Foreign(BcbForeign::Version { found: version }));
        assert_eq!(BootControlBlock::decode(&b.encode()), foreign);
        let mut unsealed = b.encode();
        unsealed[BCB_BYTES - 1] ^= 0xFF;
        assert_eq!(BootControlBlock::decode(&unsealed), foreign);
    }
}

#[test]
fn a_slot_state_this_reader_does_not_define_is_foreign() {
    for at in [SLOT_A_STATE, SLOT_B_STATE] {
        for found in [5u8, 0x7F, 0xFF] {
            assert_eq!(
                BootControlBlock::decode(&resealed_with(at, found)),
                Err(BcbFault::Foreign(BcbForeign::SlotState { found })),
                "byte {at}"
            );
        }
        for known in 0u8..5 {
            let b = BootControlBlock::decode(&resealed_with(at, known)).expect("a known state");
            assert_eq!(b.encode()[at], known);
        }
    }
}

#[test]
fn a_slot_this_reader_does_not_define_is_foreign() {
    for at in [ACTIVE_SLOT, LAST_CONFIRMED_SLOT, CANDIDATE_SLOT] {
        assert_eq!(
            BootControlBlock::decode(&resealed_with(at, 2)),
            Err(BcbFault::Foreign(BcbForeign::SlotId { found: 2 })),
            "byte {at}"
        );
    }
    // `NO_CANDIDATE` names no slot and is defined for the candidate alone.
    assert!(BootControlBlock::decode(&resealed_with(CANDIDATE_SLOT, NO_CANDIDATE)).is_ok());
    for at in [ACTIVE_SLOT, LAST_CONFIRMED_SLOT] {
        assert_eq!(
            BootControlBlock::decode(&resealed_with(at, NO_CANDIDATE)),
            Err(BcbFault::Foreign(BcbForeign::SlotId {
                found: NO_CANDIDATE
            }))
        );
    }
}

/// A1-5: a whole block of this version that no writer of it could have produced is
/// **foreign** -- not damage, which would permit writing over it.
#[test]
fn a_confirmed_value_that_is_neither_yes_nor_no_is_foreign() {
    for slot in [SLOT_A_STATE, SLOT_B_STATE] {
        for found in [2u8, 0x80, 0xFF] {
            assert_eq!(
                BootControlBlock::decode(&resealed_with(slot + CONFIRMED, found)),
                Err(BcbFault::Foreign(BcbForeign::Confirmed { found })),
                "slot at {slot}"
            );
        }
        for known in 0u8..2 {
            assert!(BootControlBlock::decode(&resealed_with(slot + CONFIRMED, known)).is_ok());
        }
    }
}

#[test]
fn more_tries_left_than_allowed_is_foreign() {
    // `busy`'s slots are allowed 5 and 7.
    for (slot, allowed) in [(SLOT_A_STATE, 5u8), (SLOT_B_STATE, 7)] {
        for remaining in [allowed + 1, u8::MAX] {
            assert_eq!(
                BootControlBlock::decode(&resealed_with(slot + REMAINING_TRIES, remaining)),
                Err(BcbFault::Foreign(BcbForeign::Tries { remaining, allowed })),
                "slot at {slot}"
            );
        }
        // All of them left, and none, are both blocks a writer produces.
        for remaining in [allowed, 0] {
            assert!(
                BootControlBlock::decode(&resealed_with(slot + REMAINING_TRIES, remaining)).is_ok()
            );
        }
    }
}

/// A field is given no meaning until the block that carries it is known whole.
#[test]
fn an_undefined_byte_under_a_bad_crc_is_damage() {
    let mut bytes = resealed_with(SLOT_A_STATE, 9);
    bytes[BCB_BYTES - 1] ^= 0xFF;
    assert_eq!(
        BootControlBlock::decode(&bytes),
        Err(BcbFault::Damaged(BcbDamage::BadCrc))
    );
}

// ── what two sectors mean ────────────────────────────────────────────────────

/// What one mirror's sector can be.
#[derive(Clone, Copy, Debug)]
enum Held {
    Block(u64),
    Blank,
    BitFlipped,
    OtherVersion,
    UnknownState,
    UnknownSlot,
    ImpossibleConfirmed,
    ImpossibleTries,
    Unreadable,
}

const EVERY: [Held; 10] = [
    Held::Block(1),
    Held::Block(2),
    Held::Blank,
    Held::BitFlipped,
    Held::OtherVersion,
    Held::UnknownState,
    Held::UnknownSlot,
    Held::ImpossibleConfirmed,
    Held::ImpossibleTries,
    Held::Unreadable,
];

fn bytes_of(h: Held) -> Option<[u8; 512]> {
    Some(match h {
        Held::Block(generation) => sector(&busy(generation).encode()),
        Held::Blank => [0u8; 512],
        Held::BitFlipped => {
            let mut s = sector(&busy(1).encode());
            s[11] ^= 1;
            s
        }
        Held::OtherVersion => sector(&resealed_with(8, 4)),
        Held::UnknownState => sector(&resealed_with(SLOT_A_STATE, 9)),
        Held::UnknownSlot => sector(&resealed_with(ACTIVE_SLOT, 9)),
        Held::ImpossibleConfirmed => sector(&resealed_with(SLOT_A_STATE + CONFIRMED, 2)),
        Held::ImpossibleTries => sector(&resealed_with(SLOT_B_STATE + REMAINING_TRIES, 8)),
        Held::Unreadable => return None,
    })
}

fn select(a: Held, b: Held) -> BcbDiskSelection {
    let (a, b) = (bytes_of(a), bytes_of(b));
    select_bcb_sectors(a.as_ref().map(|s| &s[..]), b.as_ref().map(|s| &s[..]))
}

/// **Over every pair**: a block is used wherever one decodes, a new one is permitted
/// only where both sectors were read and neither holds anything to keep, and every
/// other pair gives neither.
#[test]
fn every_pair_of_sectors_has_one_answer() {
    for a in EVERY {
        for b in EVERY {
            let got = select(a, b);
            let nothing = |h| matches!(h, Held::Blank | Held::BitFlipped);
            match (a, b) {
                (Held::Block(x), Held::Block(y)) => {
                    let (mirror, generation) = if y > x {
                        (BcbMirror::B, y)
                    } else {
                        (BcbMirror::A, x)
                    };
                    assert_eq!(
                        got,
                        BcbDiskSelection::BothDecoded {
                            mirror,
                            block: busy(generation)
                        },
                        "{a:?} {b:?}"
                    );
                }
                (Held::Block(x), _) => assert!(
                    matches!(got, BcbDiskSelection::OnlyDecoded { mirror: BcbMirror::A, block, .. } if block == busy(x)),
                    "{a:?} {b:?}: {got:?}"
                ),
                (_, Held::Block(y)) => assert!(
                    matches!(got, BcbDiskSelection::OnlyDecoded { mirror: BcbMirror::B, block, .. } if block == busy(y)),
                    "{a:?} {b:?}: {got:?}"
                ),
                _ if nothing(a) && nothing(b) => assert!(
                    matches!(got, BcbDiskSelection::NoneValid { .. }),
                    "{a:?} {b:?}: {got:?}"
                ),
                _ => assert!(
                    matches!(got, BcbDiskSelection::Unusable { .. }),
                    "{a:?} {b:?}: {got:?}"
                ),
            }
        }
    }
}

/// With one block, the block is used whatever the other copy's generation was: a damaged copy has none to compare.
#[test]
fn one_decoded_mirror_is_chosen_whatever_the_other_one_held() {
    let good = busy(3);
    let mut bad = busy(4); // a *higher* generation must not win
    bad.magic = [0u8; 8];
    let (g, b) = (sector(&good.encode()), sector(&bad.encode()));
    assert_eq!(
        select_bcb_sectors(Some(&g), Some(&b)),
        BcbDiskSelection::OnlyDecoded {
            mirror: BcbMirror::A,
            block: good,
            other: BcbSectorFault::Undecodable(DAMAGED_MAGIC)
        }
    );
    assert_eq!(
        select_bcb_sectors(None, Some(&g)),
        BcbDiskSelection::OnlyDecoded {
            mirror: BcbMirror::B,
            block: good,
            other: BcbSectorFault::Unreadable
        }
    );
}

#[test]
fn the_reasons_are_carried_to_the_answer() {
    assert_eq!(
        select(Held::Blank, Held::BitFlipped),
        BcbDiskSelection::NoneValid {
            a: BcbDamage::BadMagic,
            b: BcbDamage::BadCrc
        }
    );
    assert_eq!(
        select(Held::Unreadable, Held::OtherVersion),
        BcbDiskSelection::Unusable {
            a: BcbSectorFault::Unreadable,
            b: BcbSectorFault::Undecodable(BcbFault::Foreign(BcbForeign::Version { found: 4 }))
        }
    );
}

/// The seeds of `fuzz/corpora/bootctl_block_decode` and `fuzz/corpora/boot_handover_decode` (RFC-0.57-012 Part 2, CHECK-022). They are written from the
/// real encoders, so a change to the format fails here until they are written again: `FJELL_WRITE_SEEDS=1 cargo test -p fjell-upgrade-format the_fuzz_seeds`.
#[test]
#[cfg_attr(
    miri,
    ignore = "reads the seed files, and Miri opens no file; every ordinary run does it"
)]
fn the_fuzz_seeds_are_what_the_encoders_write() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fuzz/corpora");
    let write = std::env::var_os("FJELL_WRITE_SEEDS").is_some();
    let check = |target: &str, name: &str, want: &[u8]| {
        let dir = root.join(target);
        let path = dir.join(name);
        if write {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(&path, want).unwrap();
        }
        let got = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(
            got,
            want,
            "{} is not what the encoders write",
            path.display()
        );
    };
    // The block: one, and two side by side (the target splits its input in half for `select_bcb_sectors`).
    let (a, b) = (busy(9).encode(), busy(10).encode());
    check("bootctl_block_decode", "one-block", &a);
    check("bootctl_block_decode", "two-blocks", &[a, b].concat());
    // The handover: one message for each outcome.
    let created = BootHandover::Created(busy(1));
    let selected = |mirror| BootHandover::Selected {
        mirror,
        block: busy(2),
        other: OtherCopy::NotUnderstood,
    };
    for (name, h) in [
        ("created", created),
        ("selected-a", selected(BcbMirror::A)),
        ("selected-b", selected(BcbMirror::B)),
        ("no-usable-mirror", BootHandover::NoUsableMirror),
    ] {
        let (bytes, used) = h.encode();
        check("boot_handover_decode", name, &bytes[..used]);
    }
}
