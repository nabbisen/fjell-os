//! `proptest` strategies for the runs of [`crate::world`] and for the endpoint (RFC v0.6-001 §7.2, weighted as it asked).

use crate::properties::EpOp;
use crate::world::{Op, TASKS};
use fjell_cap::CapRights;
use proptest::prelude::*;

/// A set of rights: any of the bits below 30 but the retired bit 9, so that the lattice is met in every shape (`0` and all).
pub fn arb_rights() -> impl Strategy<Value = u64> {
    (0u64..(1 << 30)).prop_map(|r| r & !CapRights::RETIRED_REVOKE_BIT)
}

/// A few of the rights that a send is about, so that the same set of rights is met often enough to matter.
pub fn arb_small_rights() -> impl Strategy<Value = u64> {
    (0u64..(1 << 9)).prop_map(|r| r & !CapRights::RETIRED_REVOKE_BIT)
}

pub fn arb_op() -> impl Strategy<Value = Op> {
    prop_oneof![
        8 => (0..TASKS).prop_map(|owner| Op::CreateLease { owner }),
        30 => (arb_rights(), prop::option::weighted(0.7, 0usize..8)).prop_map(|(rights, lease)| Op::Install { rights, lease }),
        15 => (0usize..64, arb_rights()).prop_map(|(src, rights)| Op::Mint { src, rights }),
        8 => (0usize..64).prop_map(|src| Op::Copy { src }),
        10 => (0usize..64).prop_map(|which| Op::Drop { which }),
        5 => (0usize..64).prop_map(|which| Op::Delete { which }),
        5 => (0usize..8).prop_map(|which| Op::RevokeLease { which }),
        3 => (0..TASKS).prop_map(|owner| Op::TaskEnds { owner }),
    ]
}

/// A run of 1 to 64 steps.
pub fn arb_run() -> impl Strategy<Value = Vec<Op>> {
    prop::collection::vec(arb_op(), 1..=64)
}

pub fn arb_ep_op() -> impl Strategy<Value = EpOp> {
    prop_oneof![
        40 => (0u16..200, 0u16..16).prop_map(|(label, sender)| EpOp::Send { label, sender }),
        25 => Just(EpOp::TryRecv),
        35 => (16u16..32).prop_map(|tid| EpOp::Recv { tid }),
    ]
}

pub fn arb_ep_run() -> impl Strategy<Value = Vec<EpOp>> {
    prop::collection::vec(arb_ep_op(), 1..=64)
}
