//! diagnosticsd — Diagnostic bundle builder and remote push service.
//!
//! Assembles a `DiagnosticBundle` via `fjell-diag-format` and, on `PUSH`, asks
//! `secure-transportd` to open a channel and push it (RFC v0.4-005). No bytes of the
//! bundle are sent and no channel opens (`secure-transportd`'s handshake always fails).
//!
//! RFC-0.35-002 (closes E-068): this used to also query `auditd` for
//! recent audit records. `fjell-auditd` never implemented that protocol,
//! so the wait for its reply could not terminate — the first
//! operator-triggered bundle hung the service. Retracted, not stubbed:
//! every bundle's audit section states itself unavailable
//! (`DiagnosticBundle::audit_available`) rather than silently containing
//! nothing. See `rfcs/ERRATA.md`'s E-068 entry for what implementing it
//! for real requires.
//!
//! RFC-0.37-001 (closes E-078, E-083): `CAP_TOOLS_EP` (slot 1) is installed
//! now — `fleetd` is this service's first real caller, over a console-byte
//! trigger (RFC-v0.8-004's conversation, made real within one node rather
//! than over the network). The tag mismatch E-083 found
//! (the head query addressing numbers `measuredd` never answered,
//! two of which the shared API had already assigned to `recoveryd`) is
//! fixed.
//!
//! RFC-0.38-001 (closes E-085, E-086): `measuredd`'s `HEAD_REPLY` carries the
//! chain digest whole (four words), and the head query reads all four.
//!
//! RFC-0.39-002: `CAP_MEASUREDD_EP` (slot 4) is **installed**, as a `CALL`
//! capability (the head query is a call, not a send and a receive), and
//! `measurement_head_available` reads `true` when the query succeeds. It is not
//! just "the flag turned on": the bundle also carries the chain's composition --
//! how many events it holds and how many of them arrived by the path where the
//! kernel produced the digest -- because a signed bundle that reported a
//! measurement root while withholding how little the chain holds would be a misleading artefact. **This does not
//! make the chain fully measured**: since RFC-0.57-007 A2 it holds **one** event, the image-set measurement the kernel took, and says so -- it no longer
//! records three verifications that did not happen (E-095).
//!
//! RFC-0.44-001: `CAP_ATTESTD_EP` (slot 5) is **installed**, as a `CALL` capability,
//! and `last_attestation_available` reads `true` when `attestd` answers
//! `LATEST_DIGEST` with a digest (`NO_RECORD`, no reply, or anything else leaves it
//! `false` and the digest zero -- E-076's rule). **Available is not attested:** the
//! record whose digest this fetches is mostly placeholders (E-095) and signed by the
//! development provider; see `DiagnosticBundle::last_attestation_available`.
#![no_std]
#![no_main]
mod rt;

use fjell_cap::CapHandle;
use fjell_diag_format::{BundleBuilder, MeasurementReport};
use fjell_measure_format::Digest32;
use fjell_service_api::diagnosticsd as proto;
use fjell_service_api::{measuredd, sxt};
use fjell_syscall::{sys_debug_write, sys_debug_writeln, sys_exit};
use fjell_trust_provider::ids::TrustProviderId;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_debug_writeln("diagnosticsd: panic");
    sys_exit(1);
}

// ── CSpace layout ─────────────────────────────────────────────────────────────
//
// RFC-0.35-002 (closes E-068): slot 3 — the endpoint to `auditd` the
// retracted audit-query sub-protocol addressed — is gone. Least privilege:
// a slot for a protocol nobody implements grants standing authority this
// service does not exercise (RFC-0.35-002's own ruling, reason 3).
//
// RFC-0.36-001 (closes E-075): `CAP_SMGR_EP` (slot 0) is gone, not reused —
// it was this service's own identity endpoint, not a path to
// `service-manager`, so the readiness send over it reached whichever
// service received there instead (see E-075). Readiness now goes out via
// `fjell_service_api::ready::SERVICE_READY_SEND_SLOT`, the slot every
// correctly-wired service uses, which needs no local constant. The
// remaining slots keep their original numbers: `capability_topology`'s
// waivers and E-076/E-078's own text cite them by number.
const CAP_TOOLS_EP: CapHandle = CapHandle(1);
const CAP_SXT_EP: CapHandle = CapHandle(2);
const CAP_MEASUREDD_EP: CapHandle = CapHandle(4);
/// RFC-0.44-001 R2: a `CALL` capability to `attestd`'s endpoint, so the bundle can carry
/// the digest of the last attestation record. `CALL` and nothing else. Slot 5: free for this
/// image (0 and 3 are retired, 1/2/4 are the three above), and installed by `spawn.rs`.
const CAP_ATTESTD_EP: CapHandle = CapHandle(5);

// RFC-0.37-001 R2 (closes E-083): this used to hand-copy five of
// `secure-transportd`'s own `SxtTag` values under local `SXT_*` names, and
// separately declare `MEASUREDD_HEAD_QUERY`/`MEASUREDD_HEAD_REPLY` as
// `0x320`/`0x321` — numbers `fjell-measuredd` has never answered (its real
// `GET_HEAD`/`HEAD_REPLY` arm is `0x303`/`0x304`) and that the shared API had
// already assigned to `recoveryd::READY`/`LIST_SNAPSHOTS`. Demonstrated
// failing first (see the review request): with `CAP_MEASUREDD_EP`
// temporarily installed against the real `measuredd` and these old tags
// still in place, `query_measurement_head` got no reply and the flag stayed
// `false`. Both now read `fjell_service_api::{measuredd, sxt}` (imported
// above) — the single declaration `secure-transportd`'s own `SxtTag` enum
// also reads (`channel.rs`) and `measuredd`'s own dispatch arm already
// used, not a second hand-kept copy.

// ── IPC helpers ───────────────────────────────────────────────────────────────

/// Answer the call just received: a **reply** (RFC-0.57-012 D2). `fleetd` calls this service and gets its answer as the result of its call;
/// this service holds `RECV` on that endpoint and no right to send on it. A reply carries no word here: the answers of this protocol have none.
fn answer(tag: u16) {
    let _ = fjell_syscall::sys_ipc_reply(tag);
}

/// One request to `secure-transportd` and its answer: a **call**. `None` is **no answer** -- the call failed -- which has no label and is not
/// a wrong answer (RFC-0.57-008 F1: a caller used to read it as label 0).
fn call_sxt(tag: u16) -> Option<(u16, usize)> {
    match fjell_syscall::sys_ipc_call4(CAP_SXT_EP.0, tag, [0; 4]) {
        Ok((label, words)) => Some((label, words[0])),
        Err(_) => None,
    }
}

// ── Measurement head query ────────────────────────────────────────────────────

/// What `measuredd` reported, as one snapshot: the head, how many events it had
/// appended, and how many of those arrived by `APPEND_IMAGE_SET`.
///
/// RFC-0.36-001 (closes E-076): the result is `Some` only when real replies were
/// received -- the code that obtains the value is the only code that may say so.
/// A call error, an unexpected tag, or an incoherent answer is `None`, never a
/// zero digest that `build_bundle` could forward as if it were data.
///
/// RFC-0.37-001 (closes E-083): the tags are the shared, real
/// `measuredd::{GET_HEAD, HEAD_REPLY, GET_HEAD_STATS, HEAD_STATS_REPLY}`.
/// RFC-0.38-001 R4 (closes E-085): `measuredd` answers with `sys_ipc_reply`, which
/// needs the reply edge only an `IpcCall` creates, so every query here is a call
/// and the slot needs `CALL`.
///
/// RFC-0.39-002: the head and the counts come from **two** calls, and an append
/// between them would pair a head with the wrong counts. So the statistics are
/// read before and after the head and must be identical, else the read is tried
/// again and then gives `None`: that is `measuredd::read_chain`'s (RFC-0.40-001),
/// and this turns its answer into a `MeasurementReport`, or `None`.
fn query_measurement() -> Option<MeasurementReport> {
    // RFC-0.40-001: the consistent head-plus-counts read moved to
    // `fjell_service_api::measuredd::read_chain`, shared with `attestd`.
    let r = measuredd::read_chain(CAP_MEASUREDD_EP.0)?;
    MeasurementReport::new(
        Digest32(r.head),
        u32::try_from(r.events).ok()?,
        u32::try_from(r.kernel_digested).ok()?,
    )
    .ok()
}

// ── Last attestation digest query ─────────────────────────────────────────────

/// What `attestd` answered when asked for the last record's digest. Three outcomes, kept
/// apart so the reason for an unavailable attestation can be printed, while the bundle
/// itself only ever sees `Option<Digest32>`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Attestation {
    /// `LATEST_DIGEST_REPLY` with a non-zero digest. The only variant that is data.
    Record(Digest32),
    /// `NO_RECORD`: `attestd` answered, and said there is nothing to report yet.
    NoRecord,
    /// A call error (no capability, `attestd` gone), a tag that is neither of the two
    /// replies, or a digest of all zeros. **Never data.**
    Unanswered,
}

/// RFC-0.44-001 R3/R4. Ask `attestd` (a call: its reply needs the reply edge only an
/// `IpcCall` creates) for the digest of its last verified record.
///
/// E-076's rule, which binds here: whatever makes the flag `true` is the code that
/// obtained the value. A call error, an unexpected tag, or a zero digest is
/// [`Attestation::Unanswered`] -- never a `Record`, and in particular never a 32-byte zero
/// that `build_bundle` could forward as if it were a reading.
fn query_attestation() -> Attestation {
    let Ok((label, w)) = fjell_syscall::sys_ipc_call4(
        CAP_ATTESTD_EP.0,
        fjell_service_api::attestd::LATEST_DIGEST,
        [0; 4],
    ) else {
        return Attestation::Unanswered;
    };
    match label {
        fjell_service_api::attestd::LATEST_DIGEST_REPLY => {
            let d = measuredd::words_to_digest(w);
            if d == [0u8; 32] {
                Attestation::Unanswered
            } else {
                Attestation::Record(Digest32(d))
            }
        }
        fjell_service_api::attestd::NO_RECORD => Attestation::NoRecord,
        _ => Attestation::Unanswered,
    }
}

// ── Bundle assembly ───────────────────────────────────────────────────────────

/// RFC-0.35-002 (closes E-068): this used to also query `auditd` here, via
/// a protocol nothing implemented — the wait for a reply that never came
/// could not terminate (`collect_audit_events`, deleted). Retracted, not
/// stubbed: `BundleBuilder::new` leaves `audit_available` at its default
/// `false`, so every bundle states its audit section unavailable rather
/// than silently reporting zero records.
///
/// RFC-0.36-001 (closes E-079): this used to also pass a literal zero as
/// `last_attestation` (never queried) and call `add_intent` with literal
/// arguments claiming an update staging was confirmed two seconds ago,
/// whether or not anything of the kind happened. Both are gone:
/// `BundleBuilder::new` has no parameter to receive a fabricated
/// attestation digest any more, and no call here invents an intent. A
/// bundle with no intents is honest; one with an invented one was not.
///
/// RFC-0.44-001 (closes the second half of E-079's third instance): `last_attestation` is a
/// real input again, obtained by [`query_attestation`]. Returned alongside the bundle is what
/// `attestd` said, so the caller can print *why* the attestation is unavailable.
fn build_bundle(
    provider_id: TrustProviderId,
    tick: u64,
) -> (fjell_diag_format::bundle::DiagnosticBundle, Attestation) {
    let attestation = query_attestation();
    let last = match attestation {
        Attestation::Record(d) => Some(d),
        Attestation::NoRecord | Attestation::Unanswered => None,
    };
    let builder = BundleBuilder::new(*b"diag0001", tick, provider_id, query_measurement(), last);
    (builder.finalise(), attestation)
}

// ── Push via secure-transportd ────────────────────────────────────────────────

fn push_bundle(_bundle: &fjell_diag_format::bundle::DiagnosticBundle) -> bool {
    let Some((reply, w0)) = call_sxt(sxt::OPEN_CHANNEL) else {
        return false;
    };
    if reply != sxt::OPENED {
        return false;
    }
    let _channel_id = w0;
    // No answer is not the wrong answer; neither is an acknowledgement.
    let acknowledged = matches!(call_sxt(sxt::DIAG_PUSH), Some((sxt::DIAG_ACK, _)));
    let _ = call_sxt(sxt::CLOSE);
    acknowledged
}

/// Print `n` in decimal (no allocation; `sys_debug_write` takes a `&str`).
fn print_dec(mut n: u64) {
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
    if let Ok(s) = core::str::from_utf8(&buf[i..]) {
        sys_debug_write(s);
    }
}

fn print_count(name: &str, value: u32) {
    sys_debug_write("diagnosticsd: ");
    sys_debug_write(name);
    sys_debug_write("=");
    print_dec(value as u64);
    sys_debug_writeln("");
}

/// RFC-0.37-001 R6: one line per flag, at the deciding service's own
/// output — `diagnosticsd: measurement_head_available=false`, and so on for
/// each of the four. The tier asserts these, not just that a bundle exists.
fn print_bool(name: &str, value: bool) {
    sys_debug_write("diagnosticsd: ");
    sys_debug_write(name);
    sys_debug_write("=");
    sys_debug_writeln(if value { "true" } else { "false" });
}

// ── Entry point ───────────────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("diagnosticsd: starting");
    const PROVIDER_ID: TrustProviderId = TrustProviderId(1);

    // RFC-0.36-001 (closes E-075): used to send `proto::READY` on
    // `CAP_SMGR_EP` (slot 0), this service's own identity endpoint, so the
    // tag reached whichever service received there, never
    // `service-manager`. Now sends the generic readiness tag on the
    // uniformly-installed slot every other correctly-wired service uses,
    // matching e.g. `fjell-measuredd`'s `send_ready`.
    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
    sys_debug_writeln("diagnosticsd: ready");

    // RFC-0.37-001 R4 (closes E-078): `CAP_TOOLS_EP` (slot 1) is installed
    // now — `fleetd` is its first real caller. The error path below is no
    // longer the expected, unchanging per-iteration condition RFC-0.35-002
    // R5 described (that was true only while this slot stayed uninstalled);
    // it is now genuine defensive handling for a recv failure that should
    // not happen once the capability is correctly installed, kept rather
    // than removed on the same "yield and keep listening, not exit"
    // principle — a transient failure should not take the service down.
    // RFC-0.57-008 F1: a receive that failed is `None` and is said once, with the error (it was said once here, without the error, and the
    // client side of this file read it as label 0).
    let mut rx = fjell_service_api::receive::Listener::new("diagnosticsd");
    loop {
        let Some(msg) = rx.recv(CAP_TOOLS_EP.0) else {
            continue;
        };
        let (tag, w0) = (msg.label, msg.words[0]);
        if tag == proto::BUILD_BUNDLE {
            let (bundle, attestation) = build_bundle(PROVIDER_ID, w0 as u64);
            sys_debug_writeln("diagnosticsd: bundle built");
            // RFC-0.37-001 R6: the deciding service's own output, not only
            // the instigator's (`fleetd`'s) — the tier asserts flags, not
            // merely "a bundle was built", so each flag's value is printed
            // by name here, the only place that knows why each is what it
            // is.
            print_bool(
                "measurement_head_available",
                bundle.measurement_head_available,
            );
            // RFC-0.39-002 R5: the head itself, read back out of the BUNDLE (what
            // the encoder will sign), so a tier can compare it with the value the
            // host derives. Only when available -- an unavailable head is zero by
            // construction and printing it would be noise.
            if bundle.measurement_head_available {
                let mut hex = [0u8; 64];
                sys_debug_write("diagnosticsd: measurement_head sha256:");
                sys_debug_writeln(bundle.measurement_head.to_hex(&mut hex));
            }
            print_count("measurement_event_count", bundle.measurement_event_count);
            print_count(
                "measurement_events_kernel_digested",
                bundle.measurement_events_kernel_digested,
            );
            print_bool(
                "keyring_anchor_epoch_available",
                bundle.keyring_anchor_epoch_available,
            );
            print_bool(
                "last_attestation_available",
                bundle.last_attestation_available,
            );
            // RFC-0.44-001: the digest itself, read back out of the BUNDLE (what the
            // encoder will sign), so a tier can compare it with the line `attestd`
            // printed when it generated the record. Only when available. And WHY not,
            // when not: `NO_RECORD` (attestd answered, nothing to report) is a different
            // fact from "no usable reply" (no capability, no answer, a malformed one).
            if bundle.last_attestation_available {
                let mut hex = [0u8; 64];
                sys_debug_write("diagnosticsd: last_attestation sha256:");
                sys_debug_writeln(bundle.last_attestation.to_hex(&mut hex));
            } else {
                sys_debug_writeln(match attestation {
                    Attestation::NoRecord => {
                        "diagnosticsd: last_attestation unavailable: attestd has no record yet"
                    }
                    _ => "diagnosticsd: last_attestation unavailable: attestd gave no usable reply",
                });
            }
            print_bool("audit_available", bundle.audit_available);
            answer(proto::BUNDLE_READY);
        } else if tag == proto::PUSH {
            let (bundle, _attestation) = build_bundle(PROVIDER_ID, w0 as u64);
            let ok = push_bundle(&bundle);
            let reply = if ok {
                proto::PUSH_ACK
            } else {
                proto::PUSH_FAULT
            };
            answer(reply);
            sys_debug_writeln(if ok {
                "diagnosticsd: bundle pushed"
            } else {
                "diagnosticsd: push failed"
            });
        } else {
            // RFC-0.35-002 R5: a real message this loop does not recognise
            // — distinct from a recv error above — is disclosed every time
            // it happens. Unlike the recv error, this is not an expected,
            // unchanging condition: it is an actual message arriving, rate
            // limited by whatever is sending it, not by this loop.
            // A caller that nobody answers never comes back (RFC-0.57-012 D2): what this service does not know is refused.
            answer(fjell_service_api::tags::REFUSED);
            sys_debug_writeln("diagnosticsd: unexpected tag on CAP_TOOLS_EP");
        }
    }
}
