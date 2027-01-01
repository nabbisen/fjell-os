//! The four sequences that were kept as `regressions/seed_*.txt` (RFC-0.57-002 Amendment 6, criterion 23; ADR-v0.6-001), **as ordinary tests, tried on the code that
//! ships** (RFC-0.57-012 D6). A sequence that must keep failing is a test that says its steps and what it expects.
//!
//! The files were read by nothing, and each held only a comment and a line that did not encode the sequence the comment described. Each test here
//! runs the steps against the real `CSpace`, `LeaseTable` and `require_cap`, *and* the property that the sequence belongs to.

use fjell_cap::{CSPACE_SLOTS, CapError, CapKind, CapRights};
use fjell_proptest::properties;
use fjell_proptest::world::{Op, World};

const SEND: CapRights = CapRights::SEND;

/// P2: a capability that was taken back is refused, and the handle is not accepted again.
#[test]
fn p2_a_handle_that_was_dropped_is_refused() {
    let mut w = World::new();
    let n = w.install(SEND, CapKind::Endpoint, None).unwrap();
    let h = w.issued[n].handle;
    assert_eq!(w.answer(h, SEND), Ok(()));
    w.apply(&Op::Drop { which: 0 });
    assert!(w.issued[n].gone);
    assert_eq!(w.answer(h, SEND), Err(CapError::GenerationMismatch));
    let mut fresh = World::new();
    fresh.install(SEND, CapKind::Endpoint, None).unwrap();
    assert_eq!(properties::p2_taken_back_is_refused(&mut fresh, 0), Ok(()));
}

/// P3: a narrower copy may not carry rights the source does not hold (`SEND` held; `SEND|RECV|MINT` asked).
#[test]
fn p3_a_mint_cannot_exceed_the_rights_of_its_source() {
    let mut w = World::new();
    let n = w.install(SEND, CapKind::Endpoint, None).unwrap();
    let asked = CapRights(SEND.0 | CapRights::RECV.0 | CapRights::MINT.0);
    let slot = w.free_slot().unwrap();
    assert_eq!(
        w.cs.mint(w.issued[n].handle, slot, asked, 0),
        Err(fjell_abi::error::SysError::RightsExceed)
    );
    assert_eq!(w.occupied(), 1, "the refused mint left a capability");
    let mut fresh = World::new();
    fresh.install(SEND, CapKind::Endpoint, None).unwrap();
    assert_eq!(properties::p3_narrower_only(&mut fresh, 0, asked.0), Ok(()));
}

/// P4: the end of a lease refuses every capability under it, in one step, and the one that is not under it is unchanged.
#[test]
fn p4_the_end_of_a_lease_refuses_every_capability_under_it() {
    let mut w = World::new();
    let lease = w.create_lease(0).unwrap();
    let a = w.install(SEND, CapKind::Endpoint, Some(lease)).unwrap();
    let b = w
        .install(CapRights::RECV, CapKind::Endpoint, Some(lease))
        .unwrap();
    let free = w.install(SEND, CapKind::Endpoint, None).unwrap();
    assert_eq!(w.answer(w.issued[a].handle, SEND), Ok(()));
    assert_eq!(properties::p4_lease_end_refuses_its_caps(&mut w, 0), Ok(()));
    // p4 drops the first capability under the ended lease as LEASE-005 asks; the second is still there and refused.
    assert_eq!(
        w.answer(w.issued[b].handle, NOTHING),
        Err(CapError::LeaseRevoked)
    );
    assert_eq!(w.answer(w.issued[free].handle, SEND), Ok(()));
}

const NOTHING: CapRights = CapRights::NONE;

/// P10: the table holds `CSPACE_SLOTS` capabilities; the next install is refused and the count does not move.
#[test]
fn p10_the_table_refuses_the_one_past_its_capacity() {
    let mut w = World::new();
    for i in 0..CSPACE_SLOTS {
        assert!(
            w.install(SEND, CapKind::Endpoint, None).is_ok(),
            "install {i}"
        );
    }
    assert_eq!(w.occupied(), CSPACE_SLOTS);
    assert_eq!(
        w.install(SEND, CapKind::Endpoint, None),
        Err(fjell_abi::error::SysError::NoMemory)
    );
    assert_eq!(w.occupied(), CSPACE_SLOTS);
    let mut full = World::new();
    assert_eq!(properties::p10_the_table_is_bounded(&mut full), Ok(()));
}
