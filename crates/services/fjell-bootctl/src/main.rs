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
//!   confirmation and a rollback reach the disk, mirror A then mirror B, through
//!   the one capability it holds on `storaged` -- which refuses every sector but
//!   those two.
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
use fjell_bootctl::{Health, HealthRefusal, Owner};
use fjell_cap::CapHandle;
use fjell_service_api::tags;
use fjell_syscall::{
    ipc_sender_image_id, sys_debug_write, sys_debug_writeln, sys_exit, sys_ipc_recv_msg,
    sys_ipc_reply, sys_reboot,
};
use fjell_upgrade_format::{BootControlBlock, BootError, HealthVerdict, SlotState};

const SLOT_OWN_EP: u32 = 0;
const SLOT_REBOOT: u32 = 1;
/// `storaged`, `CALL` only: the one authority `bootctl` has over the disk (RFC-0.55-003 D3).
const SLOT_STORAGED: u32 = fjell_abi::service::BOOTCTL_STORAGED_CALL_SLOT;

/// One call to `storaged`, the shape `fjell_service_api::storaged::write_sector` writes through.
fn call_storaged(label: usize, words: [usize; 4]) -> Option<(usize, [usize; 4])> {
    fjell_syscall::sys_ipc_call4(SLOT_STORAGED, label, words).ok()
}

/// Write the block to disk and say what happened (`fjell_bootctl::write_back`). Whether it reached both mirrors is said on the console.
fn write_back(bcb: &mut BootControlBlock) -> bool {
    fjell_bootctl::write_back::persist(bcb, &mut call_storaged, &mut Console)
}

/// `BOOT_STATE_REPLY`'s state word: what the running boot's slot is.
const STATE_UNCONFIRMED: usize = 0;
const STATE_CONFIRMED: usize = 1;
const STATE_FAILED: usize = 2;

fn state_word(bcb: &BootControlBlock) -> usize {
    let Ok(active) = bcb.active() else {
        // A block whose active slot is not a slot is not a state to report as
        // healthy; say "failed".
        return STATE_FAILED;
    };
    let info = bcb.slot(active);
    if info.state == SlotState::Failed {
        STATE_FAILED
    } else if info.confirmed == 1 {
        STATE_CONFIRMED
    } else {
        STATE_UNCONFIRMED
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

/// Write `n` in decimal to the console.
fn put_dec(mut n: u64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    sys_debug_write(core::str::from_utf8(&buf[i..]).unwrap_or("?"));
}

/// A health verdict, applied, written back and answered. `live` is true for a call -- the caller is blocked on the answer -- and false
/// when a verdict that was held is being applied now, which has no caller left to answer.
///
/// A confirmation is written back **before** it is answered, so `DECIDED` on a confirmation means the block on the disk says so. A rollback
/// is answered **before** the machine resets, because the reset does not return.
fn health(owner: &mut Owner, healthy: bool, live: bool) {
    let answer = |tag: usize| {
        if live {
            let _ = sys_ipc_reply(tag);
        }
    };
    match owner.health(healthy) {
        Health::Held => {
            sys_debug_writeln(
                "bootctl: health verdict before the handover: held until init tells bootctl what the boot found",
            );
            answer(tags::BOOT_HEALTH_HELD);
        }
        Health::Refused(why) => {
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
        Health::Decided(HealthVerdict::Confirmed) => {
            sys_debug_writeln("bootctl: health passed; active slot confirmed");
            if let Ok(bcb) = owner.block() {
                write_back(bcb);
            }
            answer(tags::BOOT_HEALTH_DECIDED);
        }
        Health::Decided(HealthVerdict::NoFallback) => {
            // The failing slot is the last confirmed one. A reset would change nothing, and the block is unchanged -- nothing to write:
            // report it, do not reset.
            sys_debug_writeln(
                "bootctl: health FAILED on the last confirmed slot; no fallback, not resetting",
            );
            // RFC-0.35-001 R7: the real, deciding verdict -- the active slot's `confirmed` bit was never set. This is the reachable
            // case in a fresh block (`health-fail`'s own tier); `MustRollBack` below is the other.
            sys_debug_writeln(
                fjell_service_api::negative_markers::UPGRADE_HEALTH_FAILURE_NOT_CONFIRMED,
            );
            answer(tags::BOOT_HEALTH_DECIDED);
        }
        Health::Decided(HealthVerdict::MustRollBack) => {
            sys_debug_writeln("bootctl: health FAILED; rolling back");
            // Also "not confirmed" -- named for completeness, not reachable in any committed tier today (no line stages a second
            // candidate yet; health-fail's own tier explains why NoFallback is the one this project can demonstrate).
            sys_debug_writeln(
                fjell_service_api::negative_markers::UPGRADE_HEALTH_FAILURE_NOT_CONFIRMED,
            );
            answer(tags::BOOT_HEALTH_DECIDED);
            if let Ok(bcb) = owner.block() {
                let _ = bcb.reboot();
                // The rolled-back block -- the failed candidate marked, the last confirmed slot active -- is on the disk before the
                // machine resets, so the next boot decides with it. It is written after `reboot`, not after the failure alone: a block
                // that says *the active slot failed* and has not yet rolled back is not one a boot can start from.
                write_back(bcb);
            }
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

    loop {
        let (label, w0, w1, w2, w3, sender) = match sys_ipc_recv_msg(SLOT_OWN_EP) {
            Ok(m) => m,
            Err(_) => {
                let _ = sys_ipc_reply(usize::MAX);
                continue;
            }
        };
        let label = label & 0xFFFF;
        // RFC-0.51-001 D9/D11c: `service-manager` reports a **restart** of a required service. It travels beside the health verdict and
        // **never in place of it**: a service that restarts cleanly and is still broken must not silently disable A/B rollback. `bootctl`
        // records it and decides nothing on it -- the verdict, sent at the first fault, is what it acts on.
        if label == (tags::BOOT_SERVICE_RESTARTED & 0xFFFF) {
            if ipc_sender_image_id(sender) != fjell_abi::service::ImageId::SERVICE_MANAGER.0 {
                sys_debug_writeln(
                    "bootctl: restart report from a sender other than service-manager: refused",
                );
            } else {
                sys_debug_write("bootctl: service-manager restarted image ");
                put_dec(w0 as u64);
                sys_debug_write(": restart ");
                put_dec((w1 & 0xFFFF) as u64);
                sys_debug_write(" of budget ");
                put_dec((w1 >> 16) as u64);
                sys_debug_writeln(" (reported beside the health verdict; it does not change it)");
            }
            let _ = sys_ipc_reply(0);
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
            // The try this boot consumed is on the disk before `init` is told it was accepted.
            if reply == tags::BOOT_HANDOVER_ACCEPTED
                && let Ok(bcb) = owner.block()
            {
                write_back(bcb);
            }
            let _ = sys_ipc_reply(reply);
            // A health verdict that arrived before this handover was held, not lost (RFC-0.55-003 R5, RFC-0.55-001 A2-3): it is applied
            // now, in the order it arrived, on the path a live one takes -- after `init` has been answered, because nothing here is
            // `init`'s to wait for, and a rollback that resets the machine must not strand it mid-call.
            if reply == tags::BOOT_HANDOVER_ACCEPTED {
                for healthy in owner.take_waiting().into_iter().flatten() {
                    health(&mut owner, healthy, false);
                }
            }
            continue;
        }
        if label == (tags::BOOT_SHUTDOWN & 0xFFFF) {
            let _ = sys_ipc_reply(0);
            sys_exit(0);
        }
        // BOOT_HEALTH_OK / BOOT_HEALTH_FAILED carry the verdict in the label itself, not in a data word (see `tags::BOOT_HEALTH_OK`'s
        // doc comment). Since RFC-0.55-003 (D5, R5) they are **calls**, and the reply says what became of the verdict: `BOOT_HEALTH_DECIDED`,
        // `BOOT_HEALTH_HELD` (no block yet; applied when `init` tells us) or `BOOT_HEALTH_REFUSED`. Nothing is answered `0` or `usize::MAX`
        // any more: a sender that cannot tell a verdict that was acted on from one that was thrown away is the fault this closes.
        let health_report = match label {
            l if l == (tags::BOOT_HEALTH_OK & 0xFFFF) => Some(true),
            l if l == (tags::BOOT_HEALTH_FAILED & 0xFFFF) => Some(false),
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
        let request = if label == (tags::BOOT_PENDING_QUERY & 0xFFFF) {
            "state query"
        } else if label == (tags::BOOT_PROBE_ACTIVE_SLOT_WRITE & 0xFFFF) {
            "candidate-set probe"
        } else {
            let _ = sys_ipc_reply(usize::MAX);
            continue;
        };
        // Everything below is an A/B answer, and there is none without a block.
        let bcb = match owner.block() {
            Ok(bcb) => bcb,
            Err(none) => {
                none.refuse(request, &mut Console);
                let _ = sys_ipc_reply(usize::MAX);
                continue;
            }
        };
        match label {
            l if l == (tags::BOOT_PENDING_QUERY & 0xFFFF) => {
                let _ = sys_ipc_reply(tags::BOOT_STATE_REPLY | (state_word(bcb) << 16));
            }
            l if l == (tags::BOOT_PROBE_ACTIVE_SLOT_WRITE & 0xFFFF) => {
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
                        let _ = sys_ipc_reply(usize::MAX);
                    }
                }
            }
            _ => {
                let _ = sys_ipc_reply(usize::MAX);
            }
        }
    }
}
