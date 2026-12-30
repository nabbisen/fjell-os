//! The four sequences that were kept as `regressions/seed_*.txt`, as **ordinary tests** (RFC-0.57-002 Amendment 6, criterion 23; ADR-v0.6-001).
//!
//! The files were read by nothing: `FileFailurePersistence::WithSource("regressions")` makes proptest read and write
//! `tests/harness.regressions`, which never existed, and each `seed_*.txt` held only a comment and a line that did not encode the sequence the comment
//! described. A sequence that must keep failing is a test that says its steps and what it expects; these are those four.
//!
//! Each runs the step by step result *and* the property the sequence belongs to, so a harness that stopped looking would fail here as well.

use fjell_proptest::{
    model::{CapId, CapKind, CapRights, LeaseId, MAX_CAP_TABLE, ModelState, TaskId},
    ops::{Op, OpResult, execute},
    properties,
};

fn register(id: u32, rights: CapRights) -> Op {
    Op::CapRegister {
        id: CapId(id),
        kind: CapKind::Endpoint,
        rights,
        lease: LeaseId(0),
    }
}

/// P2: a send through a revoked capability is refused with `LeaseRevoked`.
#[test]
fn p2_a_send_through_a_revoked_capability_is_refused() {
    let mut s = ModelState::new();
    assert_eq!(execute(&mut s, &register(5, CapRights::SEND)), OpResult::Ok);
    assert_eq!(
        execute(&mut s, &Op::CapRevoke { id: CapId(5) }),
        OpResult::Ok
    );
    let send = Op::IpcSend {
        from: TaskId(0),
        cap_id: CapId(5),
        tag: 0,
        payload: 0,
    };
    assert_eq!(execute(&mut s, &send), OpResult::LeaseRevoked);
    assert_eq!(properties::p2_revoke_invalidates(&mut s, CapId(5)), Ok(()));
}

/// P3: a delegation may not carry rights the source does not hold (`SEND` held; `SEND|RECV|MINT` = 0x23 asked).
#[test]
fn p3_a_delegation_cannot_exceed_the_rights_of_its_source() {
    let mut s = ModelState::new();
    assert_eq!(execute(&mut s, &register(0, CapRights::SEND)), OpResult::Ok);
    let asked = CapRights(CapRights::SEND.0 | CapRights::RECV.0 | CapRights::MINT.0);
    assert_eq!(asked.0, 0x23);
    let delegate = Op::CapDelegate {
        src: CapId(0),
        new_id: CapId(1),
        dst_task: TaskId(1),
        sub_rights: asked,
    };
    assert_eq!(execute(&mut s, &delegate), OpResult::RightsDenied);
    assert!(
        s.active_cap(CapId(1)).is_none(),
        "the refused delegation left a capability"
    );
    let mut fresh = ModelState::new();
    execute(&mut fresh, &register(0, CapRights::SEND));
    assert_eq!(
        properties::p3_delegate_subrights(&mut fresh, CapId(0), CapId(1), asked),
        Ok(())
    );
}

/// P4: the expiry of a lease revokes every capability under it, in one step.
#[test]
fn p4_the_expiry_of_a_lease_revokes_every_capability_under_it() {
    let mut s = ModelState::new();
    assert_eq!(execute(&mut s, &register(2, CapRights::SEND)), OpResult::Ok);
    assert_eq!(execute(&mut s, &register(3, CapRights::RECV)), OpResult::Ok);
    assert_eq!(
        properties::p4_lease_expiry_revokes_caps(&mut s, LeaseId(0)),
        Ok(())
    );
    assert!(s.active_cap(CapId(2)).is_none());
    assert!(s.active_cap(CapId(3)).is_none());
    assert_eq!(s.live_cap_count(), 0);
}

/// P10: the table holds `MAX_CAP_TABLE` live capabilities; the next registration is `CapacityExhausted` and the count does not move.
#[test]
fn p10_the_capability_table_refuses_the_one_past_its_capacity() {
    let mut s = ModelState::new();
    for i in 0..MAX_CAP_TABLE as u32 {
        assert_eq!(
            execute(&mut s, &register(i, CapRights::SEND)),
            OpResult::Ok,
            "registration {i}"
        );
    }
    assert_eq!(s.live_cap_count(), MAX_CAP_TABLE);
    let one_more = register(MAX_CAP_TABLE as u32, CapRights::SEND);
    assert_eq!(execute(&mut s, &one_more), OpResult::CapacityExhausted);
    assert_eq!(s.live_cap_count(), MAX_CAP_TABLE);
    assert_eq!(properties::p10_no_capacity_underrun(&s), Ok(()));
}
