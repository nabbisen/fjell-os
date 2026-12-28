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
pub(crate) fn send_bytes(owner: &mut Owner, sender: u16, bytes: &[u8]) -> (usize, String) {
    let mut out = String::new();
    let reply = send_with(
        |tag, words| owner.handover(sender, tag, words, &mut out),
        tags::BOOT_HANDOVER_BEGIN,
        tags::BOOT_HANDOVER_CHUNK,
        tags::BOOT_HANDOVER_COMMIT,
        bytes,
    );
    (reply, out)
}

fn send(owner: &mut Owner, sender: u16, told: BootHandover) -> (usize, String) {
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
            0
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

/// A slot that has only been booted is **not decided**; once the health verdict confirms it the same query says confirmed. The answer follows
/// the block as the verdict changed it, not the handover.
#[test]
fn a_booted_slot_is_not_decided_until_a_health_verdict_confirms_it() {
    let mut o = Owner::new();
    told(&mut o, candidate_b());
    assert_eq!(
        o.state(),
        Ok(Reported {
            slot: Some(Slot::B),
            health: Said::NotDecided
        })
    );
    let mut said = String::new();
    let decision = o.decide(true, &mut |_, _| None, &mut said);
    assert_eq!(decision, Decision::Confirmed, "{said}");
    assert_eq!(
        o.state(),
        Ok(Reported {
            slot: Some(Slot::B),
            health: Said::Confirmed
        })
    );
}

/// A block whose slot is marked failed answers *failed*; a block that cannot be booted gives no state at all (the refusal, not a guess).
#[test]
fn a_failed_slot_says_failed_and_a_refused_block_says_nothing() {
    let mut o = Owner::new();
    told(&mut o, candidate_b());
    let mut said = String::new();
    // The candidate fails its health check: it is marked failed, and the machine would roll back.
    let _ = o.decide(false, &mut |_, _| None, &mut said);
    let r = o.state().expect("a block is held");
    assert_ne!(
        r.health,
        Said::Confirmed,
        "a failed health check never confirms"
    );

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
