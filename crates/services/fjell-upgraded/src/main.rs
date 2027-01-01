//! upgraded — the update service of Fjell OS.
//!
//! **What it does on a boot:** it asks `secure-transportd` to open a channel for the update index and says what came back. That is all. It never reads an index: `fetch_update_index` returns a channel id, and no channel ever opens, so the fetch is never reached (E-197: the line after a successful open said *update index fetched*). It holds no rollback record and
//! decides nothing about a release; the anti-rollback rule is `fjell_upgrade_format::check_rollback`, held by that crate's host tests (RFC-0.57-007
//! Amendment 2 A5).
#![no_std]
#![no_main]
mod rt;

use core::fmt::Write as _;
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
            // Expected today: `secure-transportd`'s `perform_tls_handshake` has
            // no TLS and no certificate verification (it does not use
            // `fjell-sxt-crypto`) and fails closed by design — a different,
            // already-known limitation, not E-070's. The channel open/fault
            // round trip itself is what this line fixed.
            sys_debug_writeln("upgraded: update index fetch returned no index");
        }
    }

    sys_exit(0)
}

// ── Remote metadata fetch (RFC v0.4-004) ─────────────────────────────────────

// Cap slot for the secure-transportd endpoint: `CAP_SXT_EP`, below.
use fjell_cap::CapHandle;
const CAP_SXT_EP: CapHandle = CapHandle(6);

// The SXT labels are `fjell_service_api::sxt`'s: one declaration, read by this service and by `secure-transportd` (RFC-0.57-008 R7; this
// file kept its own copy of five of them).
use fjell_service_api::sxt::{
    CLOSE as SXT_CLOSE, OPEN_CHANNEL as SXT_OPEN_CHANNEL, OPENED as SXT_OPENED,
    UPDATE_METADATA_FETCH as SXT_UPDATE_METADATA_FETCH,
    UPDATE_METADATA_REPLY as SXT_UPDATE_METADATA_REPLY,
};

/// One request to `secure-transportd` and its answer: a **call** (RFC-0.57-012 D2). The answer is the result of the call, its label and its first
/// word -- `upgraded` holds `CALL` on this endpoint and no right to receive on it, so nothing but the answer to a call can reach it. `None` is
/// **no answer** (the call failed; the console says so, with the error), which is not a wrong answer and has no label (RFC-0.57-008 F1: it used to be
/// `(0, 0)`).
///
/// History: `send_sxt` (RFC-0.35-001 R6, closes E-070) carried a real data word again, and `recv_sxt` waited for the answer on the same endpoint with
/// `receive::answer`, so that both programs held `SEND | RECV` and each could receive what the other sent.
fn call_sxt(tag: u16, w0: usize) -> Option<(u16, usize)> {
    match fjell_syscall::sys_ipc_call4(CAP_SXT_EP.0, tag, [w0, 0, 0, 0]) {
        Ok((label, words)) => Some((label, words[0])),
        Err(error) => {
            let _ = writeln!(
                Console,
                "upgraded: no answer from secure-transportd: the call failed: {error:?}; it is not tried again"
            );
            None
        }
    }
}

struct Console;

impl core::fmt::Write for Console {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        fjell_syscall::sys_debug_write(s);
        Ok(())
    }
}

/// Fetch the remote update index over a `secure-transportd` channel.
///
/// Opens the channel, issues the `UPDATE_METADATA_FETCH` call on it, and
/// returns `Some(channel_id)` if it was answered, or `None` on a failed open or fetch.
///
/// RFC v0.4-004 §5.1: channel kind = 0x01 (UpdateMetadata).
pub fn fetch_update_index() -> Option<u32> {
    // Request channel open: kind = UpdateMetadata (0x01) in the high byte —
    // real now (RFC-0.35-001 R6), not the always-dropped word E-034 left it
    // as.
    const KIND_UPDATE_METADATA: usize = 0x01 << 24;
    let (reply_tag, w0) = call_sxt(SXT_OPEN_CHANNEL, KIND_UPDATE_METADATA)?;
    if reply_tag != SXT_OPENED {
        return None;
    }
    let channel_id = w0 as u32;

    // Issue metadata fetch on the established channel, carrying the real
    // channel id the `Opened` reply just gave — no longer looked up against
    // `0` on the receiving end (E-070).
    // No answer is not an answer: the channel is closed either way.
    if !matches!(
        call_sxt(SXT_UPDATE_METADATA_FETCH, channel_id as usize),
        Some((SXT_UPDATE_METADATA_REPLY, _))
    ) {
        let _ = call_sxt(SXT_CLOSE, channel_id as usize);
        return None;
    }

    // No payload is read: a caller would read it from a shared memory page,
    // which nothing here sets up; we return the channel_id.
    Some(channel_id)
}
