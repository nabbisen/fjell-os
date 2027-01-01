//! Property tests of the code that ships (RFC v0.6-001; RFC-0.57-012 D6) — 10 properties × 1000 cases, each **asked of `fjell-cap`, `fjell-lease` and
//! `fjell-ipc`**, and not of a model of them.
//!
//! Run with: cargo test -p fjell-proptest
//! A failing run is saved by proptest's default into `tests/harness.proptest-regressions`, beside this file, and replayed from there; a sequence
//! that must keep failing is written as an ordinary test in `tests/regressions.rs`.

use fjell_proptest::properties;
use fjell_proptest::strategies::{arb_ep_run, arb_rights, arb_run, arb_small_rights};
use fjell_proptest::world::World;
use proptest::prelude::*;

const CASES: u32 = 1_000;

fn run(ops: &[fjell_proptest::world::Op]) -> World {
    let mut w = World::new();
    for op in ops {
        w.apply(op);
    }
    w
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: CASES,
        ..ProptestConfig::default()
    })]

    // P1 — an old handle is never accepted again
    #[test]
    fn p1_no_generation_alias(ops in arb_run()) {
        let w = run(&ops);
        properties::p1_no_generation_alias(&w).map_err(TestCaseError::fail)?;
    }

    // P2 — a capability that was taken back is refused, and the others are as they were
    #[test]
    fn p2_taken_back_is_refused(ops in arb_run(), which in 0usize..64) {
        let mut w = run(&ops);
        properties::p2_taken_back_is_refused(&mut w, which).map_err(TestCaseError::fail)?;
    }

    // P3 — a narrower copy only
    #[test]
    fn p3_narrower_only(ops in arb_run(), which in 0usize..64, ask in arb_rights()) {
        let mut w = run(&ops);
        properties::p3_narrower_only(&mut w, which, ask).map_err(TestCaseError::fail)?;
    }

    // P4 — a lease that ends refuses its capabilities
    #[test]
    fn p4_lease_end_refuses_its_caps(ops in arb_run(), which in 0usize..8) {
        let mut w = run(&ops);
        properties::p4_lease_end_refuses_its_caps(&mut w, which).map_err(TestCaseError::fail)?;
    }

    // P5 — a task that ends ends its leases
    #[test]
    fn p5_task_end_ends_its_leases(ops in arb_run(), owner in 0u16..3) {
        let mut w = run(&ops);
        properties::p5_task_end_ends_its_leases(&mut w, owner).map_err(TestCaseError::fail)?;
    }

    // P6 — a send needs the right (and the kind)
    #[test]
    fn p6_send_needs_the_right(ops in arb_run(), rights in arb_small_rights(), as_endpoint in any::<bool>()) {
        let mut w = run(&ops);
        properties::p6_send_needs_the_right(&mut w, rights, as_endpoint).map_err(TestCaseError::fail)?;
    }

    // P7 — a receive gets what was sent, in order
    #[test]
    fn p7_receive_gets_what_was_sent(ops in arb_ep_run()) {
        properties::p7_receive_gets_what_was_sent(&ops).map_err(TestCaseError::fail)?;
    }

    // P8 — a message that waits goes with its lease
    #[test]
    fn p8_a_waiting_message_goes_with_its_lease(
        bindings in prop::collection::vec(prop::option::of(any::<bool>()), 1..=6),
        end_first in any::<bool>(),
    ) {
        let mut w = World::new();
        properties::p8_a_waiting_message_goes_with_its_lease(&mut w, &bindings, end_first).map_err(TestCaseError::fail)?;
    }

    // P9 — a generation only goes up, by one, when a capability is taken out
    #[test]
    fn p9_generation_only_goes_up(ops in arb_run()) {
        let mut w = World::new();
        for op in &ops {
            let before = w.generations();
            w.apply(op);
            properties::p9_generation_only_goes_up(&before, &w.generations()).map_err(TestCaseError::fail)?;
        }
    }

    // P10 — the table is bounded
    #[test]
    fn p10_the_table_is_bounded(ops in arb_run()) {
        let mut w = run(&ops);
        properties::p10_the_table_is_bounded(&mut w).map_err(TestCaseError::fail)?;
    }
}
