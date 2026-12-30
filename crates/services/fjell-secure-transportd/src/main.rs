//! secure-transportd -- the channel service for `upgraded` (RFC v0.4-003). **No channel opens: the handshake is not implemented and answers
//! `HandshakeFailed` to every request** ("fails closed").
//!
//! It receives `SXT_OPEN_CHANNEL` / `SXT_CLOSE` from `upgraded` -- its one served peer (RFC v0.4-003 §5.2) -- makes a channel-table entry for an open, asks
//! `perform_tls_handshake`, and on its failure closes the entry again and answers `Faulted`. There is no TLS in it: the crate does not depend on
//! `fjell-sxt-crypto`, and the certificate check against a pinned anchor (RFC-v0.7.3-001) is not written. (E-197: this header said the handshake with
//! `fjell-sxt-crypto` was wired. A simulated handshake behind a `simulated-transport` feature was removed with it: the feature named a crate that is not a
//! dependency, so it could not be built, and no gate ever built it.)
// RFC-0.35-001 (closes E-072, E-070): this service does **not** exit early —
// it signals readiness and enters its IPC loop, same as every other
// service, and (since this line installed the capability the kernel never
// had) now genuinely exchanges messages with `upgraded` rather than
// busy-spinning on an empty slot. The claim that it "signals readiness and
// exits before its main loop by design" was never true of the code; it is
// removed from `v1-limitations.md`'s stub list in the same commit.
//
// RFC-0.35-002 (closes E-069): this used to also declare `CAP_DIAG_EP` and
// `CAP_ATTEST_EP`, endpoints for `diagnosticsd` and `attestd` that nothing
// ever received on — a round-robin this file's own comment claimed, over
// three client endpoints, when only one was ever served. Retracted: this
// service declares only the one endpoint it uses. Real certificate
// verification (`fjell-sxt-crypto`'s own doc comment) remains a separate,
// already-documented stub.

#![no_std]
#![no_main]
mod channel;
mod rt;

use fjell_cap::CapHandle;
use fjell_net_format::ChannelKind;
use fjell_syscall::{sys_debug_writeln, sys_exit};

use channel::{ChannelState, ChannelTable, SxtError, SxtTag};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_debug_writeln("secure-transportd: panic");
    sys_exit(1);
}

// ── CSpace layout ─────────────────────────────────────────────────────────────
//
//   slot 0 — Session cap (from netd, via cap-broker)
//   slot 1 — Endpoint to service-manager (ready signal)
//   slot 2 — Endpoint for upgraded requests
//
// RFC-0.35-002 (closes E-069): slots 3 and 4 — endpoints for `diagnosticsd`
// and `attestd` — are gone. Nothing ever received on either; declaring them
// granted standing authority this service does not exercise.
//
// RFC-0.36-001 (closes E-075): `CAP_SMGR_EP` (slot 1) is gone, not reused —
// `spawn.rs` installs nothing there, so the readiness send over it always
// failed and the error was discarded (see E-075). Readiness now goes out
// via `fjell_service_api::ready::SERVICE_READY_SEND_SLOT`, the slot every
// correctly-wired service uses, which needs no local constant.
// RFC-0.37-002 (closes E-082): declared per the module doc's "Receives a
// `Session` cap from `netd` via cap-broker", never read by name elsewhere —
// the cap-broker wiring that would consume it is not yet live. Re-derived,
// not inherited from the crate-level blanket this line removed.
#[allow(dead_code)]
const CAP_SESSION: CapHandle = CapHandle(0);
const CAP_UPGRAD_EP: CapHandle = CapHandle(2);

// ── IPC helpers ───────────────────────────────────────────────────────────────

/// RFC-0.35-001 R6 (closes E-070): `send_tag` carries a real data word
/// again, via `sys_ipc_send_words` rather than the bare, zero-word
/// `sys_ipc_send` RFC-0.34-004 left it with. That was correct when nothing
/// reached this endpoint at all (E-072: the capability did not exist, so no
/// word — carried or not — was ever going anywhere); now that
/// `spawn.rs` installs `CAP_UPGRAD_EP`/`upgraded`'s `CAP_SXT_EP` to one
/// shared object (RFC-0.35-001 R5), the channel id this function's callers
/// pass is the fact that makes `UpdateMetadataFetch`/`Close` address the
/// right channel instead of channel `0` (never valid — see
/// `ChannelTable::find_mut`).
fn send_tag(ep: CapHandle, tag: u16, w0: usize) {
    let _ = fjell_syscall::sys_ipc_send_words(ep.0, tag, w0, 0);
}

// ── TLS handshake (RFC-v0.7.3-001) ───────────────────────────────────────────
//
// There is one path, and it fails: nothing simulates trust.

fn perform_tls_handshake(_channel_id: u32, _server_name: &[u8; 64]) -> Result<u32, SxtError> {
    // Release path: real peer certificate verification.
    // The keyring's ReleaseVerification anchor is used to verify the server cert.
    // Full implementation in v0.7.3 (RFC-v0.7.3-001); for now fails closed.
    //
    // Steps when implemented:
    //   1. Receive ServerHello over sys_net_recv (netd session).
    //   2. Receive Certificate chain.
    //   3. Verify cert against keyring::find_anchor(KeyPurpose::ReleaseVerification).
    //   4. Complete Finished exchange.
    //
    // Current behaviour: return HandshakeFailed (fail closed — no simulated trust).
    Err(SxtError::HandshakeFailed)
}

// ── Entry point ───────────────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("secure-transportd: starting");

    let mut channels = ChannelTable::new();

    // RFC-0.36-001 (closes E-075): used to send on `CAP_SMGR_EP` (slot 1),
    // which `spawn.rs` installs for no image, so the send always failed and
    // the error was discarded — this never reached `service-manager`. Now
    // sends the generic readiness tag on the uniformly-installed slot every
    // other correctly-wired service uses.
    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
    sys_debug_writeln("secure-transportd: ready");

    // IPC event loop.
    // RFC-0.35-002 (closes E-069): this used to say "we poll the three
    // client endpoints in round-robin." There was no round-robin — one
    // endpoint, `CAP_UPGRAD_EP`, was ever served; `diagnosticsd`'s and
    // `attestd`'s are gone (above). This loop receives on the one endpoint
    // this service actually speaks to.
    // RFC-0.57-008 F1 (RFC-0.35-001 closes E-072, RFC-0.35-002 R5): a receive that failed is `None`, not a message, and a loop on a capability the kernel
    // never installed is not a tight loop: the listener says so once, with the error, and yields. (It said it every time, without the error, and this
    // file kept its own copy of the receive.)
    let mut rx = fjell_service_api::receive::Listener::new("secure-transportd");
    loop {
        let Some(msg) = rx.recv(CAP_UPGRAD_EP.0) else {
            continue;
        };
        let (tag, w0) = (msg.label, msg.words[0]);
        match SxtTag::from_u16(tag) {
            Some(SxtTag::OpenChannel) => {
                // RFC-0.35-001 R6 (closes E-070): `w0` is carried for real
                // now (`send_tag`/`send_sxt` use `sys_ipc_send_words`), so
                // this decode is no longer dead — encodes kind (high 8
                // bits) | server_name_ptr (low 24 bits), exactly as always
                // documented. `upgraded` is this channel's only wired
                // caller (RFC-0.35-001 R5; diagnosticsd's and attestd's
                // slots remain uninstalled, RFC-0.35-002's decision), and it
                // always asks for `UpdateMetadata` — the fallback arm is
                // reachable only once another caller is wired up.
                let kind_raw = (w0 >> 24) as u8;
                let kind = match kind_raw {
                    0x01 => ChannelKind::UpdateMetadata,
                    0x02 => ChannelKind::Diagnostics,
                    0x03 => ChannelKind::Attestation,
                    _ => ChannelKind::UpdateMetadata,
                };
                let mut server_name = [0u8; 64];
                // Default SNI for update channel.
                let sni = b"update.fjell.example";
                server_name[..sni.len()].copy_from_slice(sni);

                match channels.open(kind, server_name) {
                    Ok(channel_id) => match perform_tls_handshake(channel_id, &server_name) {
                        Ok(epoch) => {
                            if let Some(ch) = channels.find_mut(channel_id) {
                                ch.state = ChannelState::Established;
                                ch.anchor_epoch = epoch;
                            }
                            // The channel id travels in the reply now — the
                            // fact `UpdateMetadataFetch`/`Close` need to
                            // address the right channel rather than `0`.
                            send_tag(CAP_UPGRAD_EP, SxtTag::Opened as u16, channel_id as usize);
                            sys_debug_writeln("secure-transportd: channel opened");
                        }
                        Err(_) => {
                            channels.close(channel_id);
                            send_tag(CAP_UPGRAD_EP, SxtTag::Faulted as u16, 0);
                            sys_debug_writeln("secure-transportd: handshake failed");
                        }
                    },
                    Err(_) => {
                        send_tag(CAP_UPGRAD_EP, SxtTag::Faulted as u16, 0);
                        sys_debug_writeln("secure-transportd: channel table full");
                    }
                }
            }
            Some(SxtTag::UpdateMetadataFetch) => {
                // RFC-0.35-001 R6: `w0` is the channel id the `Opened` reply
                // carried — real now, not the always-`0` E-034 left it as.
                let channel_id = w0 as u32;
                if let Some(ch) = channels.find_mut(channel_id) {
                    if ch.state == ChannelState::Established {
                        // Stub: in alpha.2 this sends an HTTP/1.1 GET over the TLS record.
                        send_tag(
                            CAP_UPGRAD_EP,
                            SxtTag::UpdateMetadataReply as u16,
                            channel_id as usize,
                        );
                    } else {
                        send_tag(CAP_UPGRAD_EP, SxtTag::Faulted as u16, 0);
                    }
                } else {
                    send_tag(CAP_UPGRAD_EP, SxtTag::Faulted as u16, 0);
                }
            }
            Some(SxtTag::Close) => {
                let channel_id = w0 as u32;
                channels.close(channel_id);
                send_tag(CAP_UPGRAD_EP, SxtTag::Closed as u16, 0);
            }
            _ => {
                // RFC-0.35-002 R5: a tag this service does not act on —
                // either outside `SxtTag` entirely, or one of its own
                // reply-only variants echoed back — disclosed, not
                // silently dropped, every time it happens.
                sys_debug_writeln("secure-transportd: unexpected tag on CAP_UPGRAD_EP");
            }
        }
    }
}
