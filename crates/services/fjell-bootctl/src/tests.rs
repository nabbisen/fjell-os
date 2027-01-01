//! The owner of the block, driven by the framing `init` uses (`fjell_service_api::chunked::send_with`).

use super::*;
use fjell_service_api::chunked::send_with;
use fjell_upgrade_format::{BcbMirror, OtherCopy, SlotId, SlotState};
use std::string::String;
use std::vec::Vec;

const INIT: u16 = ImageId::INIT.0;

fn block(generation: u64) -> BootControlBlock {
    let mut b = BootControlBlock::new(generation);
    b.seal();
    b
}

/// `bytes` as `init` frames them, from `sender`. Returns the reply to `COMMIT` and what was said.
pub(crate) fn send_bytes(owner: &mut Owner, sender: u16, bytes: &[u8]) -> (u16, String) {
    let mut out = String::new();
    let reply = send_with(
        |tag, words| Some(owner.handover(sender, tag, words, &mut out)),
        tags::BOOT_HANDOVER_BEGIN,
        tags::BOOT_HANDOVER_CHUNK,
        tags::BOOT_HANDOVER_COMMIT,
        bytes,
    )
    .expect("this call cannot fail: it is a function call, not an IPC call");
    (reply, out)
}

fn send(owner: &mut Owner, sender: u16, told: BootHandover) -> (u16, String) {
    let (bytes, n) = told.encode();
    send_bytes(owner, sender, &bytes[..n])
}

#[test]
fn before_it_is_told_there_is_no_block() {
    assert_eq!(Owner::new().block(), Err(NoBlock::NotTold));
}

/// R7/D2: the block decided with is the block handed over -- its generation, its counts -- with this boot's try consumed.
#[test]
fn the_block_it_decides_with_is_the_one_it_was_handed() {
    let mut handed = block(7);
    handed.slot_a.state = SlotState::Confirmed;
    handed.slot_a.remaining_tries = 2;
    handed.seal();
    for (told, said) in [
        (
            BootHandover::Selected {
                mirror: BcbMirror::B,
                block: handed,
                other: OtherCopy::MayBeWritten,
            },
            "bootctl: deciding with the block init read from mirror B: generation 7, slot A, tries left 1\n",
        ),
        (
            BootHandover::Created(handed),
            "bootctl: deciding with the block init wrote: generation 7, slot A, tries left 1\n",
        ),
    ] {
        let mut owner = Owner::new();
        let (reply, out) = send(&mut owner, INIT, told);
        assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
        assert_eq!(out, said);
        let mut expected = handed;
        expected.begin_boot().unwrap();
        assert_eq!(owner.block(), Ok(&mut expected));
    }
}

/// A1-1 and A1-6: told there is none, it has none. It does not make one.
#[test]
fn told_there_is_no_usable_mirror_it_has_no_block() {
    let mut owner = Owner::new();
    let (reply, out) = send(&mut owner, INIT, BootHandover::NoUsableMirror);
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
    assert_eq!(owner.block(), Err(NoBlock::NoUsableMirror));
    assert_eq!(
        out,
        "bootctl: init found no usable boot-control block; A/B answers refused\n"
    );
}

#[test]
fn a_refusal_says_which_request_and_why() {
    for (none, said) in [
        (
            NoBlock::NotTold,
            "bootctl: no boot-control block (not yet told what the boot found); health report refused\n",
        ),
        (
            NoBlock::NoUsableMirror,
            "bootctl: no boot-control block (init found no usable mirror); health report refused\n",
        ),
        (
            NoBlock::BootRefused(BootError::SlotFailed),
            "bootctl: no boot-control block (the block refused the boot); health report refused\n",
        ),
    ] {
        let mut out = String::new();
        none.refuse("health report", &mut out);
        assert_eq!(out, said);
    }
}

#[test]
fn only_init_is_believed() {
    for sender in [ImageId::SERVICE_MANAGER.0, ImageId::NEG_TEST.0, 0xFFFF] {
        let mut owner = Owner::new();
        let (reply, out) = send(&mut owner, sender, BootHandover::Created(block(9)));
        assert_eq!(reply, tags::BOOT_HANDOVER_REFUSED);
        assert_eq!(owner.block(), Err(NoBlock::NotTold), "sender {sender}");
        assert!(
            out.contains("from a sender other than init: refused"),
            "{out}"
        );
    }
}

/// Another sender between `init`'s messages changes nothing of `init`'s transfer.
#[test]
fn another_sender_cannot_disturb_a_handover_in_progress() {
    let mut owner = Owner::new();
    let (bytes, n) = BootHandover::Created(block(7)).encode();
    let mut frames = Vec::new();
    send_with(
        |tag, words| {
            frames.push((tag, words));
            Some(0)
        },
        tags::BOOT_HANDOVER_BEGIN,
        tags::BOOT_HANDOVER_CHUNK,
        tags::BOOT_HANDOVER_COMMIT,
        &bytes[..n],
    );
    let mut out = String::new();
    let mut reply = 0;
    for (tag, words) in frames {
        for intruder in [
            (tags::BOOT_HANDOVER_BEGIN, [1, 0, 0, 0]),
            (tags::BOOT_HANDOVER_CHUNK, [usize::MAX; 4]),
            (tags::BOOT_HANDOVER_COMMIT, [0; 4]),
        ] {
            owner.handover(ImageId::NEG_TEST.0, intruder.0, intruder.1, &mut out);
        }
        reply = owner.handover(INIT, tag, words, &mut out);
    }
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
    assert_eq!(owner.block().map(|b| b.generation == 7), Ok(true));
}

#[test]
fn it_is_told_once() {
    for first in [
        BootHandover::Created(block(1)),
        BootHandover::NoUsableMirror,
    ] {
        let mut owner = Owner::new();
        send(&mut owner, INIT, first);
        let before = owner.block().copied();
        let (reply, out) = send(&mut owner, INIT, BootHandover::Created(block(9)));
        assert_eq!(reply, tags::BOOT_HANDOVER_REFUSED);
        assert_eq!(owner.block().copied(), before, "{out}");
    }
}

#[test]
fn what_is_not_a_handover_leaves_it_untold() {
    let (good, n) = BootHandover::Created(block(1)).encode();
    let mut flipped = good;
    flipped[12] ^= 1;
    let too_long = [1u8; HANDOVER_BYTES + 1];
    for bytes in [&good[..n - 1], &flipped[..n], &[0u8; 1][..], &too_long[..]] {
        let mut owner = Owner::new();
        let (reply, out) = send_bytes(&mut owner, INIT, bytes);
        assert_eq!(reply, tags::BOOT_HANDOVER_REFUSED, "{out}");
        assert_eq!(owner.block(), Err(NoBlock::NotTold), "{out}");
        // ...and a good one after it is still taken.
        let (reply, out) = send_bytes(&mut owner, INIT, &good[..n]);
        assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
    }
    // A COMMIT with no BEGIN.
    let mut owner = Owner::new();
    let mut out = String::new();
    let reply = owner.handover(INIT, tags::BOOT_HANDOVER_COMMIT, [0; 4], &mut out);
    assert_eq!(reply, tags::BOOT_HANDOVER_REFUSED);
    assert_eq!(owner.block(), Err(NoBlock::NotTold));
}

#[test]
fn a_block_that_cannot_be_booted_gives_no_answers() {
    let mut empty = BootControlBlock::new(1);
    empty.active_slot = SlotId::B as u8; // holds no image
    empty.seal();
    let mut owner = Owner::new();
    let (reply, out) = send(&mut owner, INIT, BootHandover::Created(empty));
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED);
    assert_eq!(
        owner.block(),
        Err(NoBlock::BootRefused(BootError::SlotEmpty)),
        "{out}"
    );
}

/// **This image makes no block** (R7): what the tests above cannot see is a fallback written in the service itself.
/// A tripwire, **not a proof** (RFC-0.55-001 A2-4). This is a text match over the
/// service's own source, and any text match can be spelled around: a fallback written
/// `<BootControlBlock>::new(1)` passes this test and every other host test
/// (RFC-0.55-001 round-2 mutation S4b). What it catches is the obvious spelling, cheaply,
/// with a positive control below so it cannot pass by reading the wrong thing.
///
/// **The instrument of record for this property is the `boot-control-unusable` QEMU tier**,
/// where a `bootctl` that invents a block answers the health report and the probe it must
/// refuse. Declared here rather than left for a reader to assume, on the standard
/// `service-table` is held to: a check that names what it does not cover is a bounded
/// instrument, one that does not is a misleading one.
#[test]
fn the_service_constructs_no_block_of_its_own() {
    for (file, source) in [
        ("lib.rs", include_str!("lib.rs")),
        ("main.rs", include_str!("main.rs")),
    ] {
        let code: String = source
            .lines()
            .map(|l| l.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(code.contains("Owner"), "{file}: read the wrong thing");
        for making in [
            "BootControlBlock::new",
            "BootControlBlock {",
            "Block::default",
        ] {
            assert!(!code.contains(making), "{file} makes a block: `{making}`");
        }
    }
}

// ── What `bootctl` answers to the state query (RFC-0.57-007 D3) ─────────────────────────────────────────────────────────────────────────────────

use fjell_service_api::boot_state::{Health as Said, Reported, Slot};

fn told(owner: &mut Owner, b: BootControlBlock) {
    let (reply, out) = send(owner, INIT, BootHandover::Created(b));
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
}

fn candidate_b() -> BootControlBlock {
    let mut b = BootControlBlock::new(11);
    b.slot_a.state = SlotState::Confirmed;
    b.slot_a.remaining_tries = 2;
    b.set_candidate(SlotId::B, 2).expect("stage B");
    b.reboot().expect("switch to B");
    b.seal();
    b
}

#[test]
fn without_a_block_there_is_no_state_to_report() {
    assert_eq!(Owner::new().state(), Err(NoBlock::NotTold));
}

/// The slot is the block's **active** slot, not a constant: a block that runs B says B, and one that runs A says A.
#[test]
fn the_slot_is_the_one_the_block_runs() {
    let mut a = Owner::new();
    told(&mut a, block(3));
    assert_eq!(a.state().unwrap().slot, Some(Slot::A));
    let mut b = Owner::new();
    told(&mut b, candidate_b());
    assert_eq!(b.state().unwrap().slot, Some(Slot::B));
}

/// **The verdict is this boot's, not the slot's record** (RFC-0.57-007 Amendment 2 A3). A new block's slot A is *confirmed from birth*; the answer is still
/// *not decided*, because no health check has run in this boot. This is the case the first version got wrong: it answered from the block's `confirmed` bit.
#[test]
fn a_slot_confirmed_from_birth_is_not_decided_until_this_boots_check_passes() {
    let mut o = Owner::new();
    told(&mut o, block(3));
    assert_eq!(
        o.state(),
        Ok(Reported {
            slot: Some(Slot::A),
            health: Said::NotDecided,
            on_trial: false
        }),
        "a slot confirmed in an earlier boot (or from birth) has not passed THIS boot's check"
    );
    let mut said = String::new();
    assert_eq!(
        o.decide(true, &mut |_, _| None, &mut said),
        Decision::Confirmed,
        "{said}"
    );
    assert_eq!(o.state().unwrap().health, Said::Passed);
}

/// A candidate is on trial and not decided; the verdict follows the decision and the trial follows the block (a confirmation ends it).
#[test]
fn a_candidate_is_on_trial_until_a_pass_confirms_it() {
    let mut o = Owner::new();
    told(&mut o, candidate_b());
    assert_eq!(
        o.state(),
        Ok(Reported {
            slot: Some(Slot::B),
            health: Said::NotDecided,
            on_trial: true
        })
    );
    let mut said = String::new();
    let decision = o.decide(true, &mut |_, _| None, &mut said);
    assert_eq!(decision, Decision::Confirmed, "{said}");
    assert_eq!(
        o.state(),
        Ok(Reported {
            slot: Some(Slot::B),
            health: Said::Passed,
            on_trial: false
        })
    );
}

/// **A failure is final for the boot** (criterion 14): a pass that arrives after it does not clear it -- whether `service-manager` restarts and sends again,
/// or anything else does. The failure comes first, over each of two ways a failure is decided.
#[test]
fn a_failed_verdict_followed_by_a_passed_one_is_still_failed() {
    // A candidate: the failure is a rollback (recorded, here: the disk answers nothing, so it is "not recorded" -- still a failure).
    let mut o = Owner::new();
    told(&mut o, candidate_b());
    let mut said = String::new();
    let _ = o.decide(false, &mut |_, _| None, &mut said);
    assert_eq!(o.state().unwrap().health, Said::Failed, "{said}");
    let _ = o.decide(true, &mut |_, _| None, &mut said);
    assert_eq!(
        o.state().unwrap().health,
        Said::Failed,
        "a later pass cleared a failure: {said}"
    );
    // The last confirmed slot failing (no fallback): the block is unchanged, so a later pass IS accepted by the block -- and still must not clear the verdict.
    let mut n = Owner::new();
    told(&mut n, block(3));
    assert_eq!(
        n.decide(false, &mut |_, _| None, &mut said),
        Decision::NoFallback
    );
    assert_eq!(n.state().unwrap().health, Said::Failed);
    let _ = n.decide(true, &mut |_, _| None, &mut said);
    assert_eq!(
        n.state().unwrap().health,
        Said::Failed,
        "a pass cleared a no-fallback failure: {said}"
    );
}

/// A verdict that is **held** or **refused** decides nothing: the answer stays *not decided*.
#[test]
fn a_held_or_refused_verdict_sets_nothing() {
    let mut said = String::new();
    // Held: no block yet.
    let mut early = Owner::new();
    assert_eq!(
        early.decide(false, &mut |_, _| None, &mut said),
        Decision::Held
    );
    told(&mut early, block(3));
    assert_eq!(
        early.state().unwrap().health,
        Said::NotDecided,
        "a held verdict was recorded before it was applied"
    );
    // Refused: the block that cannot boot gives no state, and a verdict to it decides nothing.
    let mut empty = BootControlBlock::new(1);
    empty.active_slot = SlotId::B as u8;
    empty.seal();
    let mut refused = Owner::new();
    let (reply, _) = send(&mut refused, INIT, BootHandover::Created(empty));
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED);
    assert!(matches!(
        refused.decide(true, &mut |_, _| None, &mut said),
        Decision::Refused(_)
    ));
    assert!(refused.state().is_err());
}

/// The verdict is not in the block: a new owner over the same bytes starts at *not decided*, however the last boot ended.
#[test]
fn the_verdict_is_not_stored_in_the_block() {
    let mut first = Owner::new();
    told(&mut first, candidate_b());
    let mut said = String::new();
    let _ = first.decide(true, &mut |_, _| None, &mut said);
    let held = *first.block().unwrap();
    let mut second = Owner::new();
    told(&mut second, held);
    assert_eq!(second.state().unwrap().health, Said::NotDecided);
}

/// A block that cannot be booted gives no state at all (the refusal, not a guess).
#[test]
fn a_refused_block_says_nothing() {
    let mut empty = BootControlBlock::new(1);
    empty.active_slot = SlotId::B as u8; // holds no image
    empty.seal();
    let mut refused = Owner::new();
    let (reply, _) = send(&mut refused, INIT, BootHandover::Created(empty));
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED);
    assert_eq!(
        refused.state(),
        Err(NoBlock::BootRefused(BootError::SlotEmpty))
    );
}

// ── The probe says *not yet* apart from *never* (RFC-0.57-002 §19 item 1) ──────────────────────────────────────────────────────

/// Before `init` has said anything, the probe is answered *not yet*: the one answer that means ask again.
#[test]
fn the_probe_before_init_has_told_it_anything_says_not_yet() {
    let mut owner = Owner::new();
    let mut out = String::new();
    assert_eq!(
        owner.probe_active_slot_write(&mut out),
        tags::BOOT_NOT_TOLD_YET
    );
    assert_eq!(
        out,
        "bootctl: no boot-control block (not yet told what the boot found); candidate-set probe refused\n"
    );
}

/// Told there is no usable mirror, the answer is final: `REFUSED`, which is *never*, not *not yet*. Asking again cannot change it.
#[test]
fn the_probe_with_no_usable_mirror_is_refused_for_good() {
    let mut owner = Owner::new();
    let (reply, out) = send(&mut owner, INIT, BootHandover::NoUsableMirror);
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
    for _ in 0..3 {
        let mut said = String::new();
        assert_eq!(owner.probe_active_slot_write(&mut said), tags::REFUSED);
        assert_eq!(
            said,
            "bootctl: no boot-control block (init found no usable mirror); candidate-set probe refused\n"
        );
    }
}

/// A block whose active slot cannot be booted is final too.
#[test]
fn the_probe_on_a_block_the_boot_refused_is_refused_for_good() {
    let mut empty = BootControlBlock::new(1);
    empty.active_slot = SlotId::B as u8; // holds no image
    empty.seal();
    let mut owner = Owner::new();
    let (reply, out) = send(&mut owner, INIT, BootHandover::Created(empty));
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
    let mut said = String::new();
    assert_eq!(owner.probe_active_slot_write(&mut said), tags::REFUSED);
    assert!(said.contains("the block refused the boot"), "{said}");
}

/// Told what the boot found, the probe is refused with the refusal it exists to show, and the line the tier reads is printed.
#[test]
fn the_probe_with_a_block_gets_the_active_slot_refusal() {
    let mut owner = Owner::new();
    let (reply, out) = send(&mut owner, INIT, BootHandover::Created(block(7)));
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
    let mut said = String::new();
    assert_eq!(
        owner.probe_active_slot_write(&mut said),
        tags::BOOT_ACTIVE_SLOT_WRITE_REJECTED
    );
    assert_eq!(
        said,
        "bootctl: candidate-set into the active slot REFUSED\n"
    );
}

/// A block that **accepts** the write into its active slot, or refuses it for another reason, is the failure the probe looks for. It is not answered
/// `REFUSED`, which `neg-test` reads as "no block on this boot" and passes over.
#[test]
fn a_write_the_block_did_not_refuse_is_not_answered_as_no_block() {
    for outcome in [Ok(()), Err(BootError::LastConfirmedSlot)] {
        let mut said = String::new();
        assert_eq!(
            active_slot_probe_answer(outcome, &mut said),
            tags::BOOT_ACTIVE_SLOT_WRITE_NOT_REJECTED
        );
        assert_eq!(
            said,
            "bootctl: active-slot-write probe did not get ActiveSlot\n"
        );
    }
}

/// *Not yet* and *never* are different labels, and neither is the refusal the probe shows, nor its failure.
#[test]
fn the_four_probe_answers_are_distinct() {
    let all = [
        tags::BOOT_NOT_TOLD_YET,
        tags::REFUSED,
        tags::BOOT_ACTIVE_SLOT_WRITE_REJECTED,
        tags::BOOT_ACTIVE_SLOT_WRITE_NOT_REJECTED,
    ];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
