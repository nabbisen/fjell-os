//! Property tests for the Verus pilot proof obligations (architect C4 wording).
//!
//! These properties exercise the *Rust mirrors* of the intended proof
//! obligations over random inputs. They are empirical conformance evidence
//! that the shipped predicates match the modeled behaviour — they are not
//! proofs, and they never substitute for the Verus machine-check. Proof
//! status is recorded in docs/src/assurance/proofs/review-records/ and the
//! pinned toolchain in verification/verus/TOOLCHAIN.lock (the pilot
//! obligations are machine-checked as of v0.17.1). The pack lists
//! property/corpus tests as a valid conformance artifact (guides/03 §3).
//!
//! Each property below names the candidate lemma / proof obligation whose
//! Rust mirror it exercises.

use fjell_abi::lease::{RevokeOutcome, lease_revoke, lease_usable};
use fjell_cap::rights::CapRights;
use fjell_upgrade_format::{
    BCB_BYTES, BcbDiskSelection, BcbFault, BcbForeign, BcbMirror, BcbMirrorSelection,
    BootControlBlock, NO_CANDIDATE, SlotId, SlotInfo, SlotState, select_bcb_mirror,
    select_bcb_sectors,
};
use proptest::prelude::*;

// ── Capability rights (RFC-v0.17-002) ─────────────────────────────────────────

proptest! {
    // Proof obligation: subset_is_transitive
    #[test]
    fn prop_subset_transitive(a in any::<u64>(), b in any::<u64>(), c in any::<u64>()) {
        let (ra, rb, rc) = (CapRights(a), CapRights(b), CapRights(c));
        if ra.is_subset_of(rb) && rb.is_subset_of(rc) {
            prop_assert!(ra.is_subset_of(rc), "transitivity violated: {a:#x} {b:#x} {c:#x}");
        }
    }

    // Proof obligation: mint_never_amplifies — an allowed mint sets no bit outside parent.
    #[test]
    fn prop_no_amplification(parent in any::<u64>(), child in any::<u64>()) {
        if CapRights(child).is_subset_of(CapRights(parent)) {
            prop_assert_eq!(child & !parent, 0, "amplification slipped through");
        }
    }

    // Proof obligation: zero_is_subset
    #[test]
    fn prop_zero_is_subset(parent in any::<u64>()) {
        prop_assert!(CapRights(0).is_subset_of(CapRights(parent)));
    }

    // Proof obligation: equal_rights_allowed (reflexivity)
    #[test]
    fn prop_reflexive(r in any::<u64>()) {
        prop_assert!(CapRights(r).is_subset_of(CapRights(r)));
    }

    // The mint relation is antisymmetric over distinct equal-bit sets:
    // if a ⊆ b and b ⊆ a then a == b.
    #[test]
    fn prop_subset_antisymmetric(a in any::<u64>(), b in any::<u64>()) {
        if CapRights(a).is_subset_of(CapRights(b)) && CapRights(b).is_subset_of(CapRights(a)) {
            prop_assert_eq!(a, b);
        }
    }
}

// ── Lease epoch revocation (RFC-v0.17-003) ─────────────────────────────────────

proptest! {
    // Proof obligation: revoke_advances_epoch + revoke_bounded_in_domain
    // (LEASE-VERUS-005). Bounded domain: every revoke below MAX advances by
    // exactly one and never wraps; at MAX the outcome is MustRetire (C6).
    #[test]
    fn prop_revoke_monotonic(e in 0u32..u32::MAX) {
        match lease_revoke(e) {
            RevokeOutcome::Advanced(n) => {
                prop_assert!(n > e, "epoch must strictly advance");
                prop_assert_eq!(n, e + 1, "advance is exactly +1");
            }
            RevokeOutcome::MustRetire =>
                prop_assert!(false, "MustRetire only at u32::MAX"),
        }
    }

    // C6 boundary: at the top of the domain the lease must be retired.
    #[test]
    fn prop_revoke_at_max_must_retire(_ in any::<bool>()) {
        prop_assert_eq!(lease_revoke(u32::MAX), RevokeOutcome::MustRetire);
    }

    // Proof obligation: revoked_binding_not_usable — usable before ⇒ not usable after.
    #[test]
    fn prop_revoked_not_usable(epoch in 0u32..u32::MAX) {
        // Binding issued at `epoch`, lease active at `epoch` → usable.
        prop_assert!(lease_usable(true, epoch, epoch));
        // After revoke: lease inactive, epoch advanced → not usable.
        let new_epoch = match lease_revoke(epoch) {
            RevokeOutcome::Advanced(n) => n,
            RevokeOutcome::MustRetire => { prop_assert!(false, "inside domain"); return Ok(()); }
        };
        prop_assert!(!lease_usable(false, new_epoch, epoch));
    }

    // Proof obligation: revoke_blocks_even_new_epoch_binding — inactive rejects any binding.
    #[test]
    fn prop_inactive_rejects_any(cur in any::<u32>(), issue in any::<u32>()) {
        prop_assert!(!lease_usable(false, cur, issue),
            "inactive lease must reject every binding");
    }

    // Usability requires BOTH active and exact epoch match.
    #[test]
    fn prop_usable_iff_active_and_match(active in any::<bool>(),
                                        cur in any::<u32>(), issue in any::<u32>()) {
        prop_assert_eq!(lease_usable(active, cur, issue), active && cur == issue);
    }
}

// ── Boot-control mirror selection (RFC-v0.17-004) ──────────────────────────────

fn mk(valid: bool, generation: u64) -> BootControlBlock {
    let mut b = BootControlBlock::new(generation);
    b.generation = generation;
    b.seal();
    if !valid {
        b.magic = *b"BADMAGIC";
    }
    b
}

proptest! {
    // Proof obligation: selection_is_total — never panics, always one of four variants.
    #[test]
    fn prop_selection_total(va in any::<bool>(), ga in any::<u64>(),
                            vb in any::<bool>(), gb in any::<u64>()) {
        let a = mk(va, ga);
        let b = mk(vb, gb);
        let sel = select_bcb_mirror(&a, &b);
        let ok = matches!(sel,
            BcbMirrorSelection::SelectedA(_) | BcbMirrorSelection::SelectedB(_)
            | BcbMirrorSelection::BothValidSameGeneration(_) | BcbMirrorSelection::NoneValid);
        prop_assert!(ok);
    }

    // Proof obligation: none_only_when_both_invalid
    #[test]
    fn prop_none_iff_both_invalid(ga in any::<u64>(), gb in any::<u64>(),
                                  va in any::<bool>(), vb in any::<bool>()) {
        let a = mk(va, ga); let b = mk(vb, gb);
        let is_none = matches!(select_bcb_mirror(&a, &b), BcbMirrorSelection::NoneValid);
        prop_assert_eq!(is_none, !a.is_valid() && !b.is_valid());
    }

    // Proof obligation: higher_generation_a_wins / b_wins (both valid, strict gen order).
    #[test]
    fn prop_higher_generation_wins(ga in any::<u64>(), gb in any::<u64>()) {
        prop_assume!(ga != gb);
        let a = mk(true, ga); let b = mk(true, gb);
        match select_bcb_mirror(&a, &b) {
            BcbMirrorSelection::SelectedA(_) => prop_assert!(ga > gb),
            BcbMirrorSelection::SelectedB(_) => prop_assert!(gb > ga),
            other => prop_assert!(false, "unexpected {:?} for distinct gens", other),
        }
    }

    // Proof obligation: equal_generation_is_tiebreak (both valid, equal gen → tie variant).
    #[test]
    fn prop_equal_generation_tiebreak(g in any::<u64>()) {
        let a = mk(true, g); let b = mk(true, g);
        prop_assert!(matches!(select_bcb_mirror(&a, &b),
            BcbMirrorSelection::BothValidSameGeneration(_)));
    }
}

// ── Boot-control block: the parse direction (RFC-0.55-001 R2) ──────────────────

fn any_slot() -> impl Strategy<Value = SlotInfo> {
    let state = prop_oneof![
        Just(SlotState::Empty),
        Just(SlotState::Bootable),
        Just(SlotState::Candidate),
        Just(SlotState::Confirmed),
        Just(SlotState::Failed),
    ];
    // `confirmed` is yes or no, and no slot has more tries left than it is allowed.
    let tries = any::<u8>().prop_flat_map(|allowed| (Just(allowed), 0..=allowed));
    (state, any::<u64>(), 0u8..2, tries).prop_map(
        |(state, image_generation, confirmed, (tries_allowed, remaining_tries))| SlotInfo {
            state,
            image_generation,
            confirmed,
            tries_allowed,
            remaining_tries,
        },
    )
}

/// One step of the block's writer: `BootControlBlock::new`'s transitions (ADR-0009).
fn step(b: &mut BootControlBlock, op: u8, generation: u64) {
    let slot = if op & 0x10 == 0 { SlotId::A } else { SlotId::B };
    // A refused transition changes nothing, so its result does not matter here.
    let _ = match op % 5 {
        0 => b.set_candidate(slot, generation),
        1 => b.begin_boot().map(drop),
        2 => b.confirm(),
        3 => b.fail_health().map(drop),
        _ => b.reboot().map(drop),
    };
}

/// Every sealed block this version's fields allow: the slot fields name a slot (or,
/// for the candidate, none), each slot's `confirmed` and tries are possible, and
/// every other number is free.
fn any_block() -> impl Strategy<Value = BootControlBlock> {
    let candidate = prop_oneof![Just(0u8), Just(1u8), Just(NO_CANDIDATE)];
    (
        any::<u64>(),
        0u8..2,
        0u8..2,
        candidate,
        any_slot(),
        any_slot(),
    )
        .prop_map(
            |(generation, active_slot, last_confirmed_slot, candidate_slot, slot_a, slot_b)| {
                let mut b = BootControlBlock::new(generation);
                b.active_slot = active_slot;
                b.last_confirmed_slot = last_confirmed_slot;
                b.candidate_slot = candidate_slot;
                b.slot_a = slot_a;
                b.slot_b = slot_b;
                b.seal();
                b
            },
        )
}

proptest! {
    #[test]
    fn prop_decode_inverts_encode(b in any_block()) {
        let back = BootControlBlock::decode(&b.encode());
        prop_assert_eq!(back, Ok(b));
        prop_assert!(b.is_valid());
    }

    #[test]
    fn prop_a_single_flipped_bit_is_refused(b in any_block(), byte in 0..BCB_BYTES, bit in 0..8u32) {
        let mut bytes = b.encode();
        bytes[byte] ^= 1 << bit;
        prop_assert!(BootControlBlock::decode(&bytes).is_err());
    }

    /// A1-5, the other direction: **no block the writer reaches is refused.** Any order of its
    /// transitions, from a new block.
    #[test]
    fn prop_no_block_the_writer_reaches_is_refused(
        first in any::<u64>(),
        ops in prop::collection::vec((any::<u8>(), any::<u64>()), 0..64),
    ) {
        let mut b = BootControlBlock::new(first);
        for (op, generation) in ops {
            step(&mut b, op, generation);
            b.seal();
            prop_assert_eq!(BootControlBlock::decode(&b.encode()), Ok(b));
        }
    }

    /// A1-5: both impossible shapes are refused, in either slot, **as foreign** -- so two such
    /// mirrors, or one beside nothing, permit no writing.
    #[test]
    fn prop_an_impossible_slot_is_foreign(
        b in any_block(),
        in_b in any::<bool>(),
        confirmed in 2u8..,
        allowed in 0u8..u8::MAX,
        over in any::<u8>(),
    ) {
        let remaining = allowed + 1 + over % (u8::MAX - allowed);
        let spoil = |f: fn(&mut SlotInfo, u8, u8, u8)| {
            let mut bad = b;
            let slot = if in_b { &mut bad.slot_b } else { &mut bad.slot_a };
            f(slot, confirmed, allowed, remaining);
            bad.seal();
            bad.encode()
        };
        let shapes = [
            (spoil(|s, c, _, _| s.confirmed = c), BcbForeign::Confirmed { found: confirmed }),
            (
                spoil(|s, _, a, r| (s.tries_allowed, s.remaining_tries) = (a, r)),
                BcbForeign::Tries { remaining, allowed },
            ),
        ];
        for (bytes, why) in shapes {
            prop_assert_eq!(BootControlBlock::decode(&bytes), Err(BcbFault::Foreign(why)));
            for other in [bytes, [0u8; BCB_BYTES]] {
                let got = select_bcb_sectors(Some(&bytes), Some(&other));
                let unusable = matches!(got, BcbDiskSelection::Unusable { .. });
                prop_assert!(unusable, "{:?}", got);
            }
        }
    }

    /// Over two decodable sectors the answer is `select_bcb_mirror`'s over the two blocks.
    #[test]
    fn prop_sector_selection_is_the_mirror_selection(a in any_block(), b in any_block()) {
        let (sa, sb) = (a.encode(), b.encode());
        let expected = match select_bcb_mirror(&a, &b) {
            BcbMirrorSelection::SelectedA(x) | BcbMirrorSelection::BothValidSameGeneration(x) => {
                BcbDiskSelection::BothDecoded { mirror: BcbMirror::A, block: *x }
            }
            BcbMirrorSelection::SelectedB(x) => {
                BcbDiskSelection::BothDecoded { mirror: BcbMirror::B, block: *x }
            }
            BcbMirrorSelection::NoneValid => {
                return Err(TestCaseError::fail("two sealed blocks read as none valid"));
            }
        };
        prop_assert_eq!(select_bcb_sectors(Some(&sa), Some(&sb)), expected);
    }
}
