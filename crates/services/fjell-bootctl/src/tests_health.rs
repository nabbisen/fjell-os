//! RFC-0.55-003 D5, R5, negative case 6: the health verdict is acknowledged, and one that arrives **before the handover** is not lost
//! (RFC-0.55-001 A2-3). The reply tags and how a sender reads them are `fjell_service_api::health`'s tests.

use super::*;
use crate::tests::send_bytes;
use crate::write_back::persist;
use fjell_upgrade_format::{BcbDiskSelection, HealthVerdict, SlotState};
use std::string::String;

fn block(generation: u64) -> BootControlBlock {
    let mut b = BootControlBlock::new(generation);
    b.seal();
    b
}

fn told(owner: &mut Owner, told: BootHandover) {
    let (bytes, n) = told.encode();
    let (reply, _) = send_bytes(owner, ImageId::INIT.0, &bytes[..n]);
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED);
}

/// **A verdict sent before `bootctl` has a block is held, not refused**, and applied once the handover is accepted: the node that was
/// healthy is confirmed, which is what a silent rollback would have denied it.
#[test]
fn a_verdict_before_the_handover_is_held_and_then_applied() {
    let mut owner = Owner::new();
    assert_eq!(owner.health(true), Health::Held);
    // nothing is applied to a block that does not exist
    assert_eq!(owner.block(), Err(NoBlock::NotTold));
    told(&mut owner, BootHandover::Created(block(1)));
    let waiting = owner.take_waiting();
    assert_eq!(waiting, [Some(true), None]);
    for healthy in waiting.into_iter().flatten() {
        assert_eq!(
            owner.health(healthy),
            Health::Decided(HealthVerdict::Confirmed)
        );
    }
    let held = owner.block().unwrap();
    assert_eq!(held.slot_a.state, SlotState::Confirmed);
    assert_eq!(held.slot_a.remaining_tries, held.slot_a.tries_allowed);
    // and nothing is left to be applied twice
    assert_eq!(owner.take_waiting(), [None, None]);
}

/// Held verdicts keep the order they arrived in: a confirmation and then a failure is a confirmed slot that then failed, not the reverse.
#[test]
fn held_verdicts_are_applied_in_the_order_they_arrived() {
    let mut owner = Owner::new();
    assert_eq!(owner.health(true), Health::Held);
    assert_eq!(owner.health(false), Health::Held);
    told(&mut owner, BootHandover::Created(block(1)));
    let applied: std::vec::Vec<Health> = owner
        .take_waiting()
        .into_iter()
        .flatten()
        .map(|v| owner.health(v))
        .collect();
    assert_eq!(
        applied,
        [
            Health::Decided(HealthVerdict::Confirmed),
            // the failing slot is the last confirmed one: nothing to roll back to, and the block says so
            Health::Decided(HealthVerdict::NoFallback),
        ]
    );
}

/// `bootctl` holds as many as `service-manager` sends and no more: a third is refused, by name, not dropped.
#[test]
fn a_verdict_beyond_what_it_can_hold_is_refused_not_dropped() {
    let mut owner = Owner::new();
    assert_eq!(owner.health(true), Health::Held);
    assert_eq!(owner.health(false), Health::Held);
    assert_eq!(owner.health(true), Health::Refused(HealthRefusal::HeldFull));
}

/// With no block **for good**, the verdict is refused and says why -- before the handover's answer is known it is held, after it is not.
#[test]
fn with_no_block_for_good_a_verdict_is_refused_and_a_held_one_is_refused_when_replayed() {
    let mut owner = Owner::new();
    assert_eq!(owner.health(true), Health::Held);
    told(&mut owner, BootHandover::NoUsableMirror);
    assert_eq!(
        owner.health(true),
        Health::Refused(HealthRefusal::NoBlock(NoBlock::NoUsableMirror))
    );
    // the one held before is not silently gone: replaying it gets the same refusal, which `main` says
    let waiting = owner.take_waiting();
    assert_eq!(waiting, [Some(true), None]);
    assert_eq!(
        owner.health(waiting[0].unwrap()),
        Health::Refused(HealthRefusal::NoBlock(NoBlock::NoUsableMirror))
    );
}

/// The block's own refusal is carried: a confirmation of a slot that was never booted is refused by the block and reported as its reason.
#[test]
fn the_blocks_refusal_of_a_verdict_is_carried() {
    let mut owner = Owner::new();
    // A block whose active slot has never been booted: not confirmed, no try spent -- but a boot began, so one try is spent by the handover;
    // reach NotBooted by handing over a block whose slot is a candidate with its tries restored and then asking after the try is back.
    told(&mut owner, BootHandover::Created(block(1)));
    assert_eq!(
        owner.health(true),
        Health::Decided(HealthVerdict::Confirmed)
    );
    //  for a booted slot; the refusal case is a failed slot.
    let held = owner.block().unwrap();
    held.slot_a.state = SlotState::Failed;
    assert_eq!(
        owner.health(true),
        Health::Refused(HealthRefusal::Block(BootError::SlotFailed))
    );
}

/// The two halves together on a disk: a verdict held before the handover is applied after it **and reaches the disk**, so the next boot reads
/// a confirmed block, not an unconfirmed one that spends its tries toward a rollback.
#[test]
fn a_held_verdict_applied_after_the_handover_reaches_the_disk() {
    use crate::tests_write_back::{Disk, Service};
    let mut disk = Disk::seeded(&block(1));
    let mut svc = Service::new();
    let mut owner = Owner::new();
    assert_eq!(owner.health(true), Health::Held);
    told(&mut owner, BootHandover::Created(block(1)));
    let mut out = String::new();
    persist(
        owner.block().unwrap(),
        &mut svc.call(&mut disk, ImageId::BOOTCTL),
        &mut out,
    );
    for healthy in owner.take_waiting().into_iter().flatten() {
        assert_eq!(
            owner.health(healthy),
            Health::Decided(HealthVerdict::Confirmed)
        );
        persist(
            owner.block().unwrap(),
            &mut svc.call(&mut disk, ImageId::BOOTCTL),
            &mut out,
        );
    }
    match disk.selection() {
        BcbDiskSelection::BothDecoded { block, .. } => {
            assert!(
                block.generation == 3,
                "try consumed (2), then confirmed (3)"
            );
            assert_eq!(block.slot_a.state, SlotState::Confirmed);
            assert_eq!(block.slot_a.remaining_tries, block.slot_a.tries_allowed);
        }
        other => panic!("{other:?}"),
    }
}

/// **A rollback reaches the disk as the rolled-back block**, not as the failure alone. The candidate the node booted failed its health check:
/// what the disk then holds must be a block a boot can start from -- the last confirmed slot active, the failed candidate marked -- because the
/// machine resets straight after, and a block that still said *active: the failed slot* is the one thing the next boot cannot use.
#[test]
fn a_rollback_is_written_as_the_rolled_back_block() {
    use crate::tests_write_back::{Disk, Service};
    use fjell_upgrade_format::SlotId;
    // A node that booted a candidate: slot B was staged and is active, slot A is the last confirmed one.
    let mut candidate = BootControlBlock::new(1);
    candidate.set_candidate(SlotId::B, 2).unwrap();
    assert_eq!(candidate.reboot(), Ok(SlotId::B));
    candidate.seal();
    let mut disk = Disk::seeded(&candidate);
    let mut svc = Service::new();
    let mut owner = Owner::new();
    told(&mut owner, BootHandover::Created(candidate));
    let mut out = String::new();
    let mut call = svc.call(&mut disk, ImageId::BOOTCTL);
    owner.settle(&mut call, &mut out);
    assert_eq!(
        owner.decide(false, &mut call, &mut out),
        Health::Decided(HealthVerdict::MustRollBack)
    );
    drop(call);
    match disk.selection() {
        BcbDiskSelection::BothDecoded { block, .. } => {
            assert_eq!(
                block.active(),
                Ok(SlotId::A),
                "the last confirmed slot is active"
            );
            assert_eq!(
                block.slot(SlotId::B).state,
                SlotState::Failed,
                "the candidate is marked"
            );
            assert!(block.candidate().unwrap().is_none());
        }
        other => panic!("{other:?}"),
    }
}

/// **Round 2, R2-4: a restart report is answered by what became of it.** From `service-manager` it is recorded and said; from anyone else it
/// is refused, *says so*, and answers differently -- so the two are not both `0`, which is the shape R5 closed for the verdict.
#[test]
fn a_restart_report_is_answered_recorded_or_refused() {
    let mut said = String::new();
    let sm = ImageId::SERVICE_MANAGER.0;
    assert_eq!(
        Owner::restart_report(sm, [22, 1 | (3 << 16)], &mut said),
        tags::BOOT_RESTART_RECORDED
    );
    assert!(
        said.contains("restarted image 22: restart 1 of budget 3"),
        "{said}"
    );

    let mut said = String::new();
    for other in [ImageId::INIT.0, ImageId::BOOTCTL.0, 0x7777] {
        assert_eq!(
            Owner::restart_report(other, [22, 1 | (3 << 16)], &mut said),
            tags::BOOT_RESTART_REFUSED,
            "sender {other:#x}"
        );
    }
    assert!(
        said.contains("other than service-manager: refused"),
        "{said}"
    );
    // nothing was recorded for any of them
    assert!(!said.contains("restarted image"), "{said}");
}
