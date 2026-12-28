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
    BCB_BYTES, BcbCopy, BcbDamage, BcbDiskSelection, BcbFault, BcbForeign, BcbMirror,
    BcbSectorFault, BootControlBlock, NO_CANDIDATE, SlotId, SlotInfo, SlotState, decide_bcb,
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

/// One copy as the decision is given it: kind 0 is a block at `generation`, 1 damaged, 2 foreign, 3 unreadable.
fn copy(kind: u8, generation: u64) -> BcbCopy {
    let mut b = BootControlBlock::new(generation);
    b.seal();
    match kind {
        0 => Ok(b),
        1 => Err(BcbSectorFault::Undecodable(BcbFault::Damaged(
            BcbDamage::BadCrc,
        ))),
        2 => Err(BcbSectorFault::Undecodable(BcbFault::Foreign(
            BcbForeign::Version { found: 4 },
        ))),
        _ => Err(BcbSectorFault::Unreadable),
    }
}

proptest! {
    // Proof obligation: the decision is total -- any two copies give one of the four answers, and never panic.
    #[test]
    fn prop_decision_total(ka in 0u8..4, ga in any::<u64>(), kb in 0u8..4, gb in any::<u64>()) {
        let got = decide_bcb(copy(ka, ga), copy(kb, gb));
        let ok = matches!(got,
            BcbDiskSelection::BothDecoded { .. } | BcbDiskSelection::OnlyDecoded { .. }
            | BcbDiskSelection::NoneValid { .. } | BcbDiskSelection::Unusable { .. });
        prop_assert!(ok);
    }

    // Proof obligation: creation_only_when_both_damaged -- the expectation is from the inputs.
    #[test]
    fn prop_create_iff_both_damaged(ka in 0u8..4, ga in any::<u64>(), kb in 0u8..4, gb in any::<u64>()) {
        let created = matches!(decide_bcb(copy(ka, ga), copy(kb, gb)), BcbDiskSelection::NoneValid { .. });
        prop_assert_eq!(created, ka == 1 && kb == 1);
    }

    // Proof obligation: higher_generation_a_wins / b_wins (two blocks), and the tie to A.
    #[test]
    fn prop_higher_generation_wins_and_a_takes_the_tie(ga in any::<u64>(), gb in any::<u64>()) {
        let want = if gb > ga { BcbMirror::B } else { BcbMirror::A };
        match decide_bcb(copy(0, ga), copy(0, gb)) {
            BcbDiskSelection::BothDecoded { mirror, .. } => prop_assert_eq!(mirror, want),
            other => prop_assert!(false, "unexpected {:?}", other),
        }
    }

    // Proof obligation: a lone block is used, whatever the other copy is.
    #[test]
    fn prop_a_lone_block_is_used(k in 1u8..4, g in any::<u64>(), ga in any::<u64>()) {
        match decide_bcb(copy(0, ga), copy(k, g)) {
            BcbDiskSelection::OnlyDecoded { mirror, .. } => prop_assert_eq!(mirror, BcbMirror::A),
            other => prop_assert!(false, "unexpected {:?}", other),
        }
        match decide_bcb(copy(k, g), copy(0, ga)) {
            BcbDiskSelection::OnlyDecoded { mirror, .. } => prop_assert_eq!(mirror, BcbMirror::B),
            other => prop_assert!(false, "unexpected {:?}", other),
        }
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

    /// Over two decodable sectors the answer is the decision's over the two blocks, and the expectation is from the generations written.
    #[test]
    fn prop_sector_selection_follows_the_generations(ga in any::<u64>(), gb in any::<u64>()) {
        let (a, b) = (copy(0, ga).expect("a block"), copy(0, gb).expect("a block"));
        let (sa, sb) = (a.encode(), b.encode());
        let expected = if gb > ga {
            BcbDiskSelection::BothDecoded { mirror: BcbMirror::B, block: b }
        } else {
            BcbDiskSelection::BothDecoded { mirror: BcbMirror::A, block: a }
        };
        prop_assert_eq!(select_bcb_sectors(Some(&sa), Some(&sb)), expected);
    }
}
