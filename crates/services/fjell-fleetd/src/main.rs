//! fleetd — Fleet operations manager for Fjell OS v0.8.
//!
//! Responsibilities:
//!   1. Load and verify `NodeRoster` from storaged.
//!   2. Load and verify `FleetPolicy` from storaged.
//!   3. Load and apply `FleetRolloutPlan` (if active).
//!   4. Validate incoming `FleetAction` requests against policy.
//!   5. Process `RemoteDiagRequest` (cap-controlled; no arbitrary exec).
//!
//! Today it does the last of these only (and announces itself ready); the roster, policy, rollout and action rules are in `fjell-fleet-format`, held by that
//! crate's host tests (RFC-0.57-007 Amendment 2 A5).
//!
//! RFC-0.37-001 (closes E-078, E-081): this service was never spawned at
//! all before this line — absent from the kernel's image table, the build
//! list, and `init`'s own spawn sequence, and its own `src/rt.rs` had no
//! `_start` symbol, so it could not even have been cross-compiled and
//! linked as a bootable image. `main.rs`'s own section header below
//! (`// ── IPC event loop (v0.8.1 ...) ───`) sat directly above a
//! `sys_exit(0)`, naming a loop this file never wrote. This line gives it
//! one: `service_main` now
//! sends readiness and enters a real loop rather than exiting, becoming the
//! node-side endpoint of the conversation RFC-v0.8-005 specifies — not a
//! real `RemoteDiagRequest` arriving over the network (that stays out of
//! scope; the trigger is a console byte `init` relays, like
//! `fjell_service_api::neg_test::RUN_REBOOT`), but a genuine IPC round trip
//! with `diagnosticsd`, asking for a bundle and reading back what it says.
#![no_std]
#![no_main]
mod rt;

use fjell_cap::CapHandle;
use fjell_service_api::diagnosticsd as proto;
use fjell_syscall::{sys_debug_write, sys_debug_writeln, sys_exit};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_debug_writeln("fleetd: panic");
    sys_exit(1);
}

// ── CSpace layout ─────────────────────────────────────────────────────────────
//
//   slot 1 — `diagnosticsd`'s CAP_TOOLS_EP, the one endpoint this line
//            installs a capability to (RFC-0.37-001 R4, least privilege:
//            the same argument RFC-0.35-001 R5 made for the update-path
//            channel). SEND|RECV: both sides send a request and block on a
//            reply, the same shape as that channel.
//
// The trigger-receive slot (`init` → `fleetd`) is not declared here as a
// named `CapHandle` constant — see
// `fjell_abi::service::FLEETD_TRIGGER_RECV_SLOT`'s own doc for why
// (`NEG_TEST_TRIGGER_RECV_SLOT` sets the precedent).
const CAP_DIAGNOSTICSD_EP: CapHandle = CapHandle(1);

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("fleetd: started (v0.8 fleet operations plane)");

    // RFC-0.57-007 Amendment 2 A5: this stood here -- a roster, a policy, a rollout plan, an action, a remote-diag request and a policy bundle, each built in
    // this file and "verified", with a line saying so (`policy bundle verified`, `fleet policy verified`, ...). Every one was a record `fleetd` had just made
    // up, run through a library function, and the line was a statement about the node. (`fleetd: policy bundle verified` was word for word a line D2 removed
    // from `init`.) The rules are held by host tests, where they run:
    //   roster digest is not zero ......... `fjell-fleet-format`: `roster_digest_nonzero`
    //   an allow statement permits ........ `fjell-fleet-format`: `policy_allow_statement_permits`; a deny blocks: `policy_deny_statement_blocks`
    //   a rollout advances after confirm .. `fjell-fleet-format`: `rollout_advance_after_confirm`
    //   a zero target is fleet-wide ....... `fjell-fleet-format`: `fleet_action_fleet_wide_detection`
    //   a policy bundle permits ........... `fjell-policy-format`: `bundle_allow_statement_permits`, `bundle_wildcard_object_tag`
    // What `fleetd` does on a boot is announce itself ready and serve the one trigger below.

    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
    sys_debug_writeln("fleetd: ready");

    run_event_loop()
}

// ── IPC event loop (RFC-0.37-001) ───────────────────────────────────────────────

/// Blocks on the console-byte trigger `init` relays
/// (`fjell_service_api::fleetd::RUN_REMOTE_DIAG`), and on each one asks
/// `diagnosticsd` for a bundle. Never exits — the structural fact E-081
/// named missing.
fn run_event_loop() -> ! {
    // RFC-0.57-008 F1: a receive that failed is `None`; the listener says so once, with the error, and yields (this loop said it every time).
    let mut rx = fjell_service_api::receive::Listener::new("fleetd");
    loop {
        match rx.recv(fjell_abi::service::FLEETD_TRIGGER_RECV_SLOT) {
            Some(msg) if msg.label == fjell_service_api::fleetd::RUN_REMOTE_DIAG => {
                sys_debug_writeln(
                    "fleetd: remote-diag trigger received; asking diagnosticsd for a bundle",
                );
                request_remote_diag();
            }
            Some(_) => {
                sys_debug_writeln("fleetd: unexpected tag on trigger endpoint");
            }
            // A receive that failed: said, once, and yielded, by the listener (RFC-0.35-001 R5: a recv error must not be a tight loop).
            None => {}
        }
    }
}

/// RFC-0.37-001 R6: the instigator's own read, alongside `diagnosticsd`'s
/// own output (printed by `diagnosticsd` itself) — the pattern
/// RFC-0.34-004's `semantic-liar` tier established.
fn request_remote_diag() {
    let _ = fjell_syscall::sys_ipc_send(CAP_DIAGNOSTICSD_EP.0, proto::BUILD_BUNDLE);
    match fjell_service_api::receive::Listener::new("fleetd").recv(CAP_DIAGNOSTICSD_EP.0) {
        Some(msg) if msg.label == proto::BUNDLE_READY => {
            sys_debug_write("fleetd: bundle ready (audit_event_count=");
            write_u64(msg.words[0] as u64);
            sys_debug_writeln(")");
            sys_debug_writeln(fjell_service_api::negative_markers::REMOTE_DIAG_BUNDLE_READY);
        }
        Some(_) => sys_debug_writeln("fleetd: unexpected reply from diagnosticsd"),
        // No answer (the listener has said why).
        None => sys_debug_writeln("fleetd: diagnosticsd gave no answer"),
    }
}

fn write_u64(mut n: u64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    if n == 0 {
        sys_debug_write("0");
        return;
    }
    while n > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    if let Ok(s) = core::str::from_utf8(&buf[i..]) {
        sys_debug_write(s);
    }
}
