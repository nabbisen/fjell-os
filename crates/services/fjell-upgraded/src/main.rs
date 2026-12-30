//! upgraded — the update service of Fjell OS.
//!
//! **What it does on a boot:** it asks `secure-transportd` to open a channel for the update index and says what came back. That is all. It never reads an index: `fetch_update_index` returns a channel id, and `secure-transportd` has no handler for the fetch (E-197: the line after a successful open said *update index fetched*). It holds no rollback record and
//! decides nothing about a release; the anti-rollback rule is `fjell_upgrade_format::check_rollback`, held by that crate's host tests (RFC-0.57-007
//! Amendment 2 A5).
#![no_std]
#![no_main]
mod rt;

use fjell_syscall::{sys_debug_writeln, sys_exit};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_debug_writeln("upgraded: panic");
    sys_exit(1);
}

// RFC-0.57-007 Amendment 2 A5: this service used to build a rollback record of its own, "install" release 1, then 2, "try" 1 again, and print `release 1
// confirmed`, `release 2 confirmed` and `rollback correctly rejected` on every boot -- about records it had just made up, which tested
// `fjell_upgrade_format::check_rollback` and said it as a fact about the node (D5's fault, in a second service). The rules are held where they run:
// `fjell-upgrade-format`'s host tests (`check_rollback_*`, `advance_min_counter_takes_maximum`, and `a_release_sequence_installs_advances_and_refuses_the_old_one`).
// What this service does on a boot is fetch the update index, below.

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("upgraded: starting");

    // RFC-0.57-007 D2 (E-180): `upgraded: boot confirmation simulated` was printed on every boot and confirmed nothing; `bootctl` confirms, and says so.

    // RFC-0.35-001 R5/R6 (closes E-070): exercised for the first time ever
    // — `fetch_update_index` has always been reachable only as a `pub fn`
    // nothing called. The capability now exists, so this is a real
    // rendezvous with `secure-transportd`, not a call into an empty slot.
    sys_debug_writeln("upgraded: fetching update index");
    match fetch_update_index() {
        Some(_channel_id) => {
            // Not reached today (the channel never opens). If it is, the update source answered a fetch and **no index was read from it**.
            sys_debug_writeln("upgraded: the update source answered; no index is read from it");
        }
        None => {
            // Expected today: `perform_tls_handshake`'s release path has no
            // real certificate verification yet (`fjell-sxt-crypto`'s own
            // doc comment) and fails closed by design — a different,
            // already-known limitation, not E-070's. The channel open/fault
            // round trip itself is what this line fixed.
            sys_debug_writeln("upgraded: update index fetch returned no index");
        }
    }

    sys_exit(0)
}

// ── Remote metadata fetch (RFC v0.4-004) ─────────────────────────────────────

/// Cap slot for the secure-transportd endpoint.
use fjell_cap::CapHandle;
const CAP_SXT_EP: CapHandle = CapHandle(6);

/// The SXT labels are `fjell_service_api::sxt`'s: one declaration, read by this service and by `secure-transportd` (RFC-0.57-008 R7; this
/// file kept its own copy of five of them).
use fjell_service_api::sxt::{
    CLOSE as SXT_CLOSE, OPEN_CHANNEL as SXT_OPEN_CHANNEL, OPENED as SXT_OPENED,
    UPDATE_METADATA_FETCH as SXT_UPDATE_METADATA_FETCH,
    UPDATE_METADATA_REPLY as SXT_UPDATE_METADATA_REPLY,
};

/// RFC-0.35-001 R6 (closes E-070): `send_sxt` carries a real data word
/// again, via `sys_ipc_send_words`. RFC-0.34-004 §C dropped the parameter
/// because nothing reached `secure-transportd` at all then (E-072: the
/// capability did not exist); this is that fix's own named "its own line" —
/// `spawn.rs` now installs `CAP_SXT_EP` (RFC-0.35-001 R5), so the channel
/// id and channel kind this function's callers pass are facts the receiver
/// can and does act on.
fn send_sxt(tag: u16, w0: usize) {
    let _ = fjell_syscall::sys_ipc_send_words(CAP_SXT_EP.0, tag, w0, 0);
}

/// Wait for one answer from `secure-transportd`: its label and first word. `None` is **no answer** (the receive failed; the console says so,
/// with the error), which is not a wrong answer and has no label (RFC-0.57-008 F1: it used to be `(0, 0)`).
fn recv_sxt() -> Option<(u16, usize)> {
    let msg = fjell_service_api::receive::answer("upgraded", CAP_SXT_EP.0)?;
    Some((msg.label, msg.words[0]))
}

/// Fetch the remote update index over a `secure-transportd` channel.
///
/// Returns `Some(channel_id)` on success so the caller can issue the actual
/// `UPDATE_METADATA_FETCH` IPC, or `None` on handshake failure.
///
/// RFC v0.4-004 §5.1: channel kind = 0x01 (UpdateMetadata).
pub fn fetch_update_index() -> Option<u32> {
    // Request channel open: kind = UpdateMetadata (0x01) in the high byte —
    // real now (RFC-0.35-001 R6), not the always-dropped word E-034 left it
    // as.
    const KIND_UPDATE_METADATA: usize = 0x01 << 24;
    send_sxt(SXT_OPEN_CHANNEL, KIND_UPDATE_METADATA);
    let (reply_tag, w0) = recv_sxt()?;
    if reply_tag != SXT_OPENED {
        return None;
    }
    let channel_id = w0 as u32;

    // Issue metadata fetch on the established channel, carrying the real
    // channel id the `Opened` reply just gave — no longer looked up against
    // `0` on the receiving end (E-070).
    send_sxt(SXT_UPDATE_METADATA_FETCH, channel_id as usize);
    // No answer is not an answer: the channel is closed either way.
    if !matches!(recv_sxt(), Some((SXT_UPDATE_METADATA_REPLY, _))) {
        send_sxt(SXT_CLOSE, channel_id as usize);
        return None;
    }

    // Caller would read the payload from a shared memory page; here we return
    // the channel_id so the integration test can verify the round-trip.
    Some(channel_id)
}
