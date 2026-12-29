//! Boot-control service — RFC 057, RFC-0.33-001.
//!
//! `bootctl` owns the [`BootControlBlock`](fjell_upgrade_format::BootControlBlock) (D1): the state ADR-0009 describes —
//! which slot runs, which was last confirmed, which is staged — and the
//! transitions between them, which live in `fjell-upgrade-format` where the
//! model checks them (`fjell-bootctl-model`'s `tests/refines.rs`). This file is
//! the IPC around that.
//!
//! **Which block** is not this service's to make up (RFC-0.55-001 R7): `init`
//! reads the disk and hands over what it found, and until then — or if there was
//! no usable block — every A/B request is refused (`fjell_bootctl::Owner`).
//!
//! What it does not do, stated so a reader of the markers is not misled:
//!
//! * **What it decides is written back** (RFC-0.55-003): a try consumed, a
//!   confirmation and a rollback reach the disk -- the mirror that is not the
//!   newest first, then the newest (RFC-0.57-005), and neither when the other
//!   copy was not understood or not read -- through the one capability it holds
//!   on `storaged`, which refuses every sector but those two.
//! * **It selects state, not an image.** There is one kernel image, so "roll
//!   back to slot A" changes what this block says and nothing else (D7).
//! * **It does not confirm or roll back on command.** `service-manager` *reports*
//!   health (`BOOT_HEALTH_OK` / `BOOT_HEALTH_FAILED`); the block decides what
//!   that means (§E).
//!
//! Slot layout:
//!   0 = Endpoint — `BOOTCTL_EP_OBJECT`, its own dedicated object (RFC-0.33-001
//!       D8; previously the shared object 0, raced by other receivers)
//!   1 = Reboot cap (CapKind::Reboot, REBOOT right) — installed by the kernel
//!       (RFC-0.33-001 D8; `spawn.rs`)
//!   2 = `storaged`'s endpoint, `CALL` only (RFC-0.55-003 R3; `BOOTCTL_STORAGED_CALL_SLOT`),
//!       confined by `storaged` to the two boot-control sectors (D1)
#![no_std]
#![no_main]
mod rt;

use core::fmt::Write;
use fjell_bootctl::{Decision, HealthRefusal, Owner};
use fjell_cap::CapHandle;
use fjell_service_api::boot_state::{self, Health, Reported, Slot};
use fjell_service_api::tags;
use fjell_syscall::{
    ipc_sender_image_id, sys_debug_write, sys_debug_writeln, sys_exit, sys_ipc_reply,
    sys_ipc_reply4, sys_reboot,
};
use fjell_upgrade_format::BootError;

const SLOT_OWN_EP: u32 = 0;
const SLOT_REBOOT: u32 = 1;
/// `storaged`, `CALL` only: the one authority `bootctl` has over the disk (RFC-0.55-003 D3).
const SLOT_STORAGED: u32 = fjell_abi::service::BOOTCTL_STORAGED_CALL_SLOT;

/// One call to `storaged`, the shape `fjell_service_api::storaged::write_sector` writes through.
fn call_storaged(label: u16, words: [usize; 4]) -> Option<(u16, [usize; 4])> {
    fjell_syscall::sys_ipc_call4(SLOT_STORAGED, label, words).ok()
}

/// The state in words, for the console line: `slot A, health not decided yet`, `slot B, health passed (on trial)`.
fn state_sentence(r: Reported) -> &'static str {
    match (r.slot, r.health, r.on_trial) {
        (Some(Slot::A), Health::NotDecided, false) => "slot A, health not decided yet",
        (Some(Slot::A), Health::NotDecided, true) => "slot A, health not decided yet, on trial",
        (Some(Slot::A), Health::Passed, false) => "slot A, health passed",
        (Some(Slot::A), Health::Passed, true) => "slot A, health passed, on trial",
        (Some(Slot::A), Health::Failed, false) => "slot A, health failed",
        (Some(Slot::A), Health::Failed, true) => "slot A, health failed, on trial",
        (Some(Slot::B), Health::NotDecided, false) => "slot B, health not decided yet",
        (Some(Slot::B), Health::NotDecided, true) => "slot B, health not decided yet, on trial",
        (Some(Slot::B), Health::Passed, false) => "slot B, health passed",
        (Some(Slot::B), Health::Passed, true) => "slot B, health passed, on trial",
        (Some(Slot::B), Health::Failed, false) => "slot B, health failed",
        (Some(Slot::B), Health::Failed, true) => "slot B, health failed, on trial",
        (None, _, _) => "no slot, health failed",
    }
}

/// The console, for text that arrives in pieces (the kernel assembles each task's line).
struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        sys_debug_write(s);
        Ok(())
    }
}

/// A health verdict, applied, written back and answered. `live` is true for a call -- the caller is blocked on the answer -- and false
/// when a verdict that was held is being applied now, which has no caller left to answer.
///
/// **`DECIDED` means the block decided on the verdict, not that the disk records it.** `Owner::decide` writes the block back before this
/// answers, but a write that is refused, or is not made because the other copy was not understood or not read, does not stop the answer: the
/// console line it prints says so (`boot-control NOT written back`, `write-back FAILED`), and the answer is the same. A rollback is the one
/// case that acts on it: `decide` says [`Decision::RollBack`] only when the rolled-back block is on the disk, and the machine resets then; when
/// it could not be recorded it says so, and **nothing here resets** (RFC-0.57-005 D6, E-177). A rollback is answered before the machine resets,
/// because the reset does not return.
fn health(owner: &mut Owner, healthy: bool, live: bool) {
    let answer = |tag: u16| {
        if live {
            let _ = sys_ipc_reply(tag);
        }
    };
    match owner.decide(healthy, &mut call_storaged, &mut Console) {
        Decision::Held => {
            sys_debug_writeln(
                "bootctl: health verdict before the handover: held until init tells bootctl what the boot found",
            );
            answer(tags::BOOT_HEALTH_HELD);
        }
        Decision::Refused(why) => {
            match why {
                HealthRefusal::NoBlock(none) => none.refuse("health report", &mut Console),
                HealthRefusal::Block(_) => {
                    sys_debug_writeln("bootctl: health report refused by the block")
                }
                HealthRefusal::HeldFull => sys_debug_writeln(
                    "bootctl: health report refused: as many are held as service-manager sends",
                ),
            }
            answer(tags::BOOT_HEALTH_REFUSED);
        }
        Decision::Confirmed => {
            sys_debug_writeln("bootctl: health passed; active slot confirmed");
            answer(tags::BOOT_HEALTH_DECIDED);
        }
        Decision::NoFallback => {
            // The failing slot is the last confirmed one. A reset would change nothing, and the block is unchanged -- nothing to write:
            // report it, do not reset.
            sys_debug_writeln(
                "bootctl: health FAILED on the last confirmed slot; no fallback, not resetting",
            );
            // RFC-0.35-001 R7: the real, deciding verdict -- the active slot's `confirmed` bit was never set. This is the reachable
            // case in a fresh block (`health-fail`'s own tier); `RollBack` below is the other.
            sys_debug_writeln(
                fjell_service_api::negative_markers::UPGRADE_HEALTH_FAILURE_NOT_CONFIRMED,
            );
            answer(tags::BOOT_HEALTH_DECIDED);
        }
        Decision::RollBackNotRecorded(_) => {
            // `decide` has said why, on the console: the health check failed and the rollback is not on the disk. A reset would start the same
            // candidate again and decide the same rollback, for ever, so it is not made. The running slot is still the candidate.
            //
            // The marker is as true here as in the arms above and below: **a failed health check never confirms the slot** -- whether or not the
            // rollback it decided could be recorded (RFC-0.57-006 section 3). A reader should not have to wonder why this arm is the quiet one.
            sys_debug_writeln(
                fjell_service_api::negative_markers::UPGRADE_HEALTH_FAILURE_NOT_CONFIRMED,
            );
            answer(tags::BOOT_HEALTH_DECIDED);
        }
        Decision::RollBack => {
            sys_debug_writeln("bootctl: health FAILED; rolling back");
            // Also "not confirmed" -- named for completeness, not reachable in any committed tier today (no line stages a second candidate
            // yet; health-fail's own tier explains why NoFallback is the one this project can demonstrate).
            sys_debug_writeln(
                fjell_service_api::negative_markers::UPGRADE_HEALTH_FAILURE_NOT_CONFIRMED,
            );
            // `decide` has rolled the block back and the disk holds it; the machine resets only now.
            answer(tags::BOOT_HEALTH_DECIDED);
            // RFC-0.33-001 D8: the dispatch arm and the Reboot capability both exist, so this resets the machine -- it does not return
            // on success. The `loop` below is reached only if the device did not do what it is documented to do
            // (`sys_platform_reboot`'s own doc comment), which the caller cannot repair by retrying.
            let _ = sys_reboot(CapHandle(SLOT_REBOOT), 0);
            loop {}
        }
    }
}

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("bootctl: started (RFC 057)");

    // No block until `init` hands one over (RFC-0.55-001 R7).
    let mut owner = Owner::new();

    // RFC-0.57-008 F1: a receive that failed is `None`. It was answered `REFUSED` -- a reply to a caller nobody had sent.
    let mut rx = fjell_service_api::receive::Listener::new("bootctl");
    loop {
        let Some(msg) = rx.recv(SLOT_OWN_EP) else {
            continue;
        };
        let (label, sender) = (msg.label, msg.sender);
        let [w0, w1, w2, w3] = msg.words;

        // RFC-0.51-001 D9/D11c: `service-manager` reports a **restart** of a required service. It travels beside the health verdict and
        // **never in place of it**: a service that restarts cleanly and is still broken must not silently disable A/B rollback. `bootctl`
        // records it and decides nothing on it -- the verdict, sent at the first fault, is what it acts on.
        if label == tags::BOOT_SERVICE_RESTARTED {
            // **Answered by what became of it** (RFC-0.55-003 round 2, R2-4): recorded, or refused. Unlike a health verdict nothing here
            // is decided, but a restart that happened and was not recorded is something its sender can say, so the two are not both `0`.
            let reply = Owner::restart_report(ipc_sender_image_id(sender), [w0, w1], &mut Console);
            let _ = sys_ipc_reply(reply);
            continue;
        }
        // RFC-0.55-001 R7: what `init` found in the boot-control region. The sender is checked there, on every message.
        if Owner::is_handover(label) {
            let reply = owner.handover(
                ipc_sender_image_id(sender),
                label,
                [w0, w1, w2, w3],
                &mut Console,
            );
            // The try this boot consumed is on the disk before `init` is told it was accepted (`Owner::settle`, which a host test
            // calls too). The verdicts that arrived before the handover were held, not lost (RFC-0.55-003 R5, RFC-0.55-001 A2-3): they
            // are applied after `init` has been answered, in the order they arrived, on the path a live one takes -- because nothing
            // here is `init`'s to wait for, and a rollback that resets the machine must not strand it mid-call.
            let waiting = if reply == tags::BOOT_HANDOVER_ACCEPTED {
                owner.settle(&mut call_storaged, &mut Console)
            } else {
                [None; 2]
            };
            let _ = sys_ipc_reply(reply);
            for healthy in waiting.into_iter().flatten() {
                health(&mut owner, healthy, false);
            }
            continue;
        }
        if label == tags::BOOT_SHUTDOWN {
            let _ = sys_ipc_reply(tags::BOOT_SHUTTING_DOWN);
            sys_exit(0);
        }
        // BOOT_HEALTH_OK / BOOT_HEALTH_FAILED carry the verdict in the label itself, not in a data word (see `tags::BOOT_HEALTH_OK`'s
        // doc comment). Since RFC-0.55-003 (D5, R5) they are **calls**, and the reply says what became of the verdict: `BOOT_HEALTH_DECIDED`,
        // `BOOT_HEALTH_HELD` (no block yet; applied when `init` tells us) or `BOOT_HEALTH_REFUSED`. Nothing is answered `0` or `usize::MAX`
        // any more: a sender that cannot tell a verdict that was acted on from one that was thrown away is the fault this closes.
        let health_report = match label {
            l if l == tags::BOOT_HEALTH_OK => Some(true),
            l if l == tags::BOOT_HEALTH_FAILED => Some(false),
            _ => None,
        };
        // Only the service that observes health may report it. The sender is
        // the kernel's word, not the message's.
        if health_report.is_some()
            && ipc_sender_image_id(sender) != fjell_abi::service::ImageId::SERVICE_MANAGER.0
        {
            sys_debug_writeln(
                "bootctl: health report from a sender other than service-manager: refused",
            );
            let _ = sys_ipc_reply(tags::BOOT_HEALTH_REFUSED);
            continue;
        }
        if let Some(healthy) = health_report {
            health(&mut owner, healthy, true);
            continue;
        }
        let request = if label == tags::BOOT_PENDING_QUERY {
            "state query"
        } else if label == tags::BOOT_PROBE_ACTIVE_SLOT_WRITE {
            "candidate-set probe"
        } else {
            let _ = sys_ipc_reply(tags::REFUSED);
            continue;
        };
        // The state query is answered from the block as it stands now, and says what it said (RFC-0.57-007 D3).
        if label == tags::BOOT_PENDING_QUERY {
            match owner.state() {
                Ok(reported) => {
                    // The line a tier compares with what `init` published: the same answer, from the one place that holds it.
                    let _ = writeln!(
                        Console,
                        "bootctl: state query: {}",
                        state_sentence(reported)
                    );
                    let _ = sys_ipc_reply4(tags::BOOT_STATE_REPLY, boot_state::encode(reported));
                }
                Err(none) => {
                    none.refuse(request, &mut Console);
                    let _ = sys_ipc_reply(tags::REFUSED);
                }
            }
            continue;
        }
        // Everything below is an A/B answer, and there is none without a block.
        let bcb = match owner.block() {
            Ok(bcb) => bcb,
            Err(none) => {
                none.refuse(request, &mut Console);
                let _ = sys_ipc_reply(tags::REFUSED);
                continue;
            }
        };
        match label {
            l if l == tags::BOOT_PROBE_ACTIVE_SLOT_WRITE => {
                // RFC-0.35-001 R7: no payload read — the slot this probes is
                // `bcb`'s own `active()`, never a word a caller could
                // misreport (the whole point: a receiver never authorises,
                // or in this case never *acts*, on a value the sender
                // chose).
                match bcb.active().and_then(|active| bcb.set_candidate(active, 2)) {
                    Err(BootError::ActiveSlot) => {
                        // The deciding service's own output is this distinct
                        // line, not the NEG marker itself — `neg-test`
                        // (the instigator) owns printing the canonical
                        // marker, from its own independent read of the
                        // reply, matching the other three markers in this
                        // tier and RFC-0.34-004's `semantic-liar` pattern.
                        sys_debug_writeln("bootctl: candidate-set into the active slot REFUSED");
                        let _ = sys_ipc_reply(tags::BOOT_ACTIVE_SLOT_WRITE_REJECTED);
                    }
                    other => {
                        // Not the refusal this probe exists to demonstrate —
                        // named rather than silently treated as a pass.
                        sys_debug_writeln(
                            "bootctl: active-slot-write probe did not get ActiveSlot",
                        );
                        let _ = other; // observable only via the absent marker
                        let _ = sys_ipc_reply(tags::REFUSED);
                    }
                }
            }
            _ => {
                let _ = sys_ipc_reply(tags::REFUSED);
            }
        }
    }
}
