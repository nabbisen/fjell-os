//! Sample user-space service.
//!
//! Serves heartbeat requests from service-manager and, for RFC 042 negative
//! testing, handles the `BIND_LEASE_FOR_IPC_TEST` protocol below (and likewise `BIND_LEASE_AND_CALL_BACK`, `TRY_RECV_CALL_TEST` and the IPC probes; it emits one intent to semantic-stream):
//!
//! 1. neg-test sends `BIND_LEASE_FOR_IPC_TEST`.
//! 2. sample-service **creates a lease** (RFC-0.42-001 R2: a task binds only
//!    leases it created, so the binder is the creator), copies its endpoint cap
//!    to a scratch slot, binds the lease, replies with the lease id (label
//!    `LEASE_REPLY`, the id in word 0), then calls `sys_ipc_recv` on the leased copy.
//! 3. neg-test revokes the lease and the kernel wakes sample-service with `LeaseRevoked`
//!    → sample-service prints `NEG:IPC:BLOCKED_RECV_WAKES_ON_REVOKE:PASS`.
//!
//!    **Why a non-owner may revoke it, which changed in 0.46.0.** This comment used to say
//!    `sys_lease_revoke` is *"checked by the `LeaseAdmin` capability's scope, not by who created
//!    the lease"*. **That is no longer true:** RFC-0.46-003 made the kernel check **ownership**,
//!    because every `LeaseAdmin` carries `ObjectScope::Any` and the scope bound was therefore
//!    unusable for a lease created at runtime. The scenario works because `neg-test` holds the one
//!    named exception, `LEASE_REVOKE_ANY`, on a second `LeaseAdmin` — and the exception exists
//!    *for this scenario's shape*: **an owner blocked on its own leased capability cannot revoke
//!    it, so only a non-owner can wake it.** `capability-topology` asserts exactly one holder.

#![no_std]
#![no_main]
mod rt;

use fjell_cap::{CapHandle, CapRights};
use fjell_semantic_format::*;
use fjell_service_api::semantic_stream as sem_proto;
use fjell_service_api::{negative_markers as M, tags};
use fjell_syscall::{
    sys_cap_bind_lease, sys_cap_copy, sys_cap_drop, sys_debug_writeln, sys_exit, sys_ipc_recv,
    sys_ipc_reply, sys_ipc_reply4, sys_lease_create, sys_lease_revoke, sys_yield,
};

// Scratch CSpace slots for IPC tests.
const SLOT_LEASED_EP: u32 = 5; // blocked-recv test (BIND_LEASE_FOR_IPC_TEST)
const SLOT_CALL_EP: u32 = 6; // blocked-call test (BIND_LEASE_AND_CALL_BACK)
// Own endpoint slot (pre-installed; object 6 — dedicated, RFC 042). `sample-service` receives here, and only here.
const SLOT_OWN_EP: u32 = 0;
// `neg-test`'s own endpoint (object 23, where `neg-test` receives; RFC-0.57-012 D2). Everything that `sample-service` sends to
// `neg-test`, or asks it, goes through this slot: one receiver for each endpoint, so the two programs no longer both receive on
// object 6 (this program used to send to its own endpoint and `neg-test` received there too).
const SLOT_NEG_TEST_EP: u32 = 2;
// LeaseAdmin capability (installed by spawn.rs; RFC 042, `LEASE_BIND` per RFC-0.42-001).
const SLOT_LEASE_ADMIN: u32 = 1;

/// Yields enough that neg-test, on the other end, has reached its `IpcRecv` and is waiting in it.
const SETTLE: u32 = 400;

/// The probes of RFC-0.57-008, in the order neg-test serves them. Each *call* is checked here against what the reply must hold; each
/// *send* has no reply, and neg-test prints what it received.
fn ipc_probes() {
    use fjell_service_api::ipc_probe::{
        AFTER_BAD_COUNT, AFTER_CAP_CLAIM, AFTER_RESERVED_BITS, CALLER_WORDS, HELPER_WORDS,
        SENTINELS,
    };
    // RFC-0.57-008 R4: the caller sends **its own non-zero words** in all four registers. With zeros going in, a kernel that did not write
    // the registers a reply leaves unsent would hand back the caller's zeros, and the probe would read them as the zeros it was told to expect.
    // With these going in, such a register comes back as one of them, which no reply carries.
    let call = |label: u16| fjell_syscall::sys_ipc_call4(SLOT_NEG_TEST_EP, label, CALLER_WORDS);
    // 1. neg-test replies with count zero and sentinels in all four registers: all four arrive zero.
    match call(tags::IPC_PROBE_REPLY_COUNT_ZERO) {
        Ok((l, w)) if l == tags::IPC_PROBE_REPLIED && w == [0; 4] => {
            sys_debug_writeln(M::IPC_REPLY_COUNT_ZERO_GIVES_ZEROS)
        }
        _ => sys_debug_writeln("sample: ipc probe 1: the reply was not four zeros"),
    }
    // 2. Count two: the two sent words and two zeros.
    match call(tags::IPC_PROBE_REPLY_COUNT_TWO) {
        Ok((l, w)) if l == tags::IPC_PROBE_REPLIED && w == [SENTINELS[0], SENTINELS[1], 0, 0] => {
            sys_debug_writeln(M::IPC_REPLY_COUNT_TWO_GIVES_TWO)
        }
        _ => sys_debug_writeln("sample: ipc probe 2: the reply was not two words and two zeros"),
    }
    // 3. neg-test's first reply is refused; the second is the one that reaches this caller.
    match call(tags::IPC_PROBE_REPLY_BAD_COUNT) {
        Ok((l, w)) if l == tags::IPC_PROBE_REPLIED && w == [AFTER_BAD_COUNT, 0, 0, 0] => {
            sys_debug_writeln(M::IPC_REPLY_AFTER_BAD_COUNT_REACHES_CALLER)
        }
        _ => sys_debug_writeln("sample: ipc probe 3: the reply after a refused one did not arrive"),
    }
    // 4. Likewise, for a tag that claimed a capability.
    match call(tags::IPC_PROBE_REPLY_CLAIMS_CAP) {
        Ok((l, w)) if l == tags::IPC_PROBE_REPLIED && w == [AFTER_CAP_CLAIM, 0, 0, 0] => {
            sys_debug_writeln(M::IPC_REPLY_AFTER_CAP_CLAIM_REACHES_CALLER)
        }
        _ => sys_debug_writeln("sample: ipc probe 4: the reply after a refused one did not arrive"),
    }
    // 4b. R5: likewise, for a reply tag that set a reserved bit.
    match call(tags::IPC_PROBE_REPLY_RESERVED_BITS) {
        Ok((l, w)) if l == tags::IPC_PROBE_REPLIED && w == [AFTER_RESERVED_BITS, 0, 0, 0] => {
            sys_debug_writeln(M::IPC_REPLY_AFTER_RESERVED_BITS_REACHES_CALLER)
        }
        _ => {
            sys_debug_writeln("sample: ipc probe 4b: the reply after a refused one did not arrive")
        }
    }
    // 5. A call of three words to a receiver that is already waiting: settle first, so neg-test is in its receive.
    for _ in 0..SETTLE {
        sys_yield();
    }
    let _ = fjell_syscall::sys_ipc_call_words(
        SLOT_NEG_TEST_EP,
        tags::IPC_PROBE_CALL_WAITING,
        HELPER_WORDS[0],
        HELPER_WORDS[1],
        HELPER_WORDS[2],
    );
    // 6. ... and to a receiver that comes later: at once, while neg-test settles.
    let _ = fjell_syscall::sys_ipc_call_words(
        SLOT_NEG_TEST_EP,
        tags::IPC_PROBE_CALL_LATER,
        HELPER_WORDS[0],
        HELPER_WORDS[1],
        HELPER_WORDS[2],
    );
    // 7. A send of two words to a receiver that is already waiting (neg-test is in its receive once the call above returned and it looped).
    for _ in 0..SETTLE {
        sys_yield();
    }
    let _ = fjell_syscall::sys_ipc_send_words(
        SLOT_NEG_TEST_EP,
        tags::IPC_PROBE_SEND_WAITING,
        HELPER_WORDS[0],
        HELPER_WORDS[1],
    );
    // 8. ... and to a receiver that comes later.
    let _ = fjell_syscall::sys_ipc_send_words(
        SLOT_NEG_TEST_EP,
        tags::IPC_PROBE_SEND_LATER,
        HELPER_WORDS[0],
        HELPER_WORDS[1],
    );
}

/// Create a lease, copy the capability in slot `src` to `dst`, and bind the copy to the lease.
///
/// RFC-0.42-001 R2: a task binds only leases it created, so the lease is made here,
/// by the task that binds it. Returns the lease and the bound copy; on any failure
/// nothing is left behind (the lease is revoked, the copy dropped).
///
/// Thread the generation-correct handle returned here through recv and the final
/// drop. Earlier revisions dropped via the raw slot constant, which failed the
/// generation check after the first cycle and left the slot occupied (architect
/// review v0.18 follow-up -- same defect class as the neg-test quartet).
fn lease_and_bound_copy(
    src: u32,
    dst: u32,
    what: &str,
) -> Option<(fjell_abi::lease::LeaseId, CapHandle)> {
    let lease_id = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
        Ok(id) => id,
        Err(_) => {
            sys_debug_writeln("sample: lease create failed");
            return None;
        }
    };
    let h = match sys_cap_copy(CapHandle(src), dst) {
        Ok(h) => h,
        Err(_) => {
            sys_debug_writeln(what);
            sys_debug_writeln("sample: setup copy failed");
            let _ = sys_lease_revoke(SLOT_LEASE_ADMIN, lease_id);
            return None;
        }
    };
    if sys_cap_bind_lease(h, lease_id).is_err() {
        sys_debug_writeln(what);
        sys_debug_writeln("sample: setup bind failed");
        let _ = sys_cap_drop(h);
        let _ = sys_lease_revoke(SLOT_LEASE_ADMIN, lease_id);
        return None;
    }
    Some((lease_id, h))
}
// RFC-0.28-001: the old dedicated "shared endpoint (object 0)" patch for
// the SERVICE_READY signal is gone — every service now gets an
// unconditional slot for this instead
// (`fjell_service_api::ready::SERVICE_READY_SEND_SLOT`), routed to
// service-manager's own dedicated object rather than the then-shared
// object 0 (also defaulted-to by auditd and bootctl — see
// rfcs/answers/RFC-0.28-001-readiness-topology-answer.md §3; RFC-0.41-002 ended it).
// semantic-stream endpoint cap (object 7), pre-installed by spawn.rs
// (RFC-v0.23-001) so the SDK reference service can emit an intent node.
const SEM_STREAM_EP: u32 = 3;

/// Build and emit a demonstration `IntentNode` to semantic-stream (RFC-v0.23-001).
///
/// Two actions are declared, deliberately requiring different capabilities:
/// one whose required right (`SEND | REPLY`) matches what proxy-text is
/// granted, and one requiring `MMIO_MAP`, which it is not. This is what lets
/// the return leg (Slice 3) demonstrate both the accept and the refuse case
/// from a single intent, rather than asserting success alone.
fn emit_sample_intent() {
    let mut actions: FixedVec<ActionSpec, MAX_ACTIONS> = FixedVec::new();
    actions.push(ActionSpec {
        action_id: ActionId(1),
        label: TextToken::new("acknowledge"),
        kind: ActionKind::Confirm,
        required_capability: Some(CapabilityRequirement {
            resource_class: BoundedText::from_str("demo"),
            resource_name: ResourceName::new("proxy-ack"),
            rights: (CapRights::SEND.0 | CapRights::REPLY.0) as u32,
        }),
        reversibility: Reversibility::Reversible,
        confirmation: ConfirmationPolicy::None,
    });
    actions.push(ActionSpec {
        action_id: ActionId(2),
        label: TextToken::new("remap-device"),
        kind: ActionKind::Inspect,
        required_capability: Some(CapabilityRequirement {
            resource_class: BoundedText::from_str("demo"),
            resource_name: ResourceName::new("proxy-mmio"),
            rights: CapRights::MMIO_MAP.0 as u32,
        }),
        reversibility: Reversibility::Reversible,
        confirmation: ConfirmationPolicy::None,
    });

    let intent = IntentNode {
        kind: IntentKind::ActionRequest,
        title: TextToken::new("sample-service demo intent"),
        description: TextToken::new("RFC-v0.23-001 ABDD live path demonstration"),
        severity: Severity::Normal,
        actions,
        consequences: FixedVec::new(),
        expires_at_tick: None,
    };

    // producer_index=6 (ImageId::SAMPLE_SERVICE's endpoint id, for a stable
    // demo identifier — not itself load-bearing for the capability check).
    let node_id = NodeId {
        producer_index: 6,
        local_sequence: 1,
    };
    let envelope = SemanticEnvelope::new_intent(node_id, 1, intent);

    // RFC-0.32-002 D4: the sender encodes. It does not publish a view of its
    // own stack memory — `SemanticEnvelope` is `repr(Rust)`, so its padding
    // bytes are not required to be initialised, and shipping
    // `size_of::<SemanticEnvelope>()` bytes of it sent whatever happened to
    // be on this service's stack across a capability boundary.
    let mut out = [0u8; wire::MAX_WIRE_BYTES];
    let bytes: &[u8] = match wire::encode(&envelope, &mut out) {
        Ok(n) => &out[..n],
        Err(_) => {
            sys_debug_writeln("sample-service: intent encode FAILED");
            return;
        }
    };

    let reply = fjell_service_api::chunked::send(
        SEM_STREAM_EP,
        sem_proto::PUBLISH_BEGIN,
        sem_proto::PUBLISH_CHUNK,
        sem_proto::PUBLISH_COMMIT,
        bytes,
    );
    if reply == Some(sem_proto::PUBLISH_OK) {
        sys_debug_writeln("sample-service: intent emitted");
    } else {
        sys_debug_writeln("sample-service: intent emit FAILED");
    }
}

/// Print a SysError discriminant as a decimal line (no alloc, no fmt).
fn debug_err(e: fjell_abi::error::SysError) {
    let mut buf = [0u8; 24];
    let mut n = e as usize;
    let mut i = buf.len();
    if n == 0 {
        i -= 1;
        buf[i] = b'0';
    }
    while n > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    sys_debug_writeln(core::str::from_utf8(&buf[i..]).unwrap_or("?"));
}

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    // RFC 058: signal service-manager we are ready.
    // RFC 058: signal READY to service-manager (best-effort; no reply expected).
    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
    let ep: u32 = 0; // slot 0 = own endpoint (object 6, dedicated)

    // RFC-v0.23-001: emit a demonstration intent to semantic-stream. Done
    // once at startup, before the request loop.
    //
    // RFC-0.26-004 (closes E-020): this call does not assume semantic-
    // stream is ready — it doesn't need to. `emit_sample_intent`'s
    // underlying transport (`fjell_service_api::chunked::send`) is a
    // blocking `sys_ipc_call`: if semantic-stream has not yet reached its
    // receive loop, the call queues (`SendResult::Queued`) and this task
    // blocks until semantic-stream actually processes it — a real wait,
    // not a timing assumption. The previous comment here ("already spawned
    // and ready by this point") *was* an assumption, and it was false as
    // soon as a scheduler fix (RFC-0.26-001) removed the ordering it
    // silently depended on. What makes the call safe now is not timing —
    // it's that semantic-stream's endpoint has exactly one receiver
    // (semantic-stream itself; `init` no longer holds a receive-capable
    // capability to it — see `crates/fjell-kernel/src/main.rs`'s
    // init-CSpace bootstrap section), so this call can never be delivered
    // to, and silently dropped by, anyone else.
    emit_sample_intent();

    // RFC-0.57-008 F1: a receive that failed is `None` -- it has no caller to answer (R2: it used to be answered with label 0), and the listener says
    // so once and yields.
    let mut rx = fjell_service_api::receive::Listener::new("sample-service");
    loop {
        // RFC 055: ignore sender identity
        let Some(fjell_service_api::receive::Message { label, .. }) = rx.recv(ep) else {
            continue;
        };

        match label {
            // ── Normal service operations ────────────────────────────────────
            l if l == tags::SERVICE_HEARTBEAT => {
                let _ = sys_ipc_reply(tags::SERVICE_HEARTBEAT);
            }
            l if l == tags::SERVICE_SHUTDOWN => {
                break;
            }

            // ── RFC 042: IPC blocked-recv negative test protocol ─────────────
            //
            // neg-test sends BIND_LEASE_FOR_IPC_TEST (RFC-0.42-001 R2: we create the
            // lease, because a task binds only leases it created):
            //   1. Create a lease; copy slot 0 (our own endpoint, object 6) → SLOT_LEASED_EP;
            //      bind the lease to the copy.
            //   2. Reply `LEASE_REPLY`, with the lease id in word 0, so neg-test knows we're ready to
            //      block, and which lease to revoke (and to try, and fail, to bind).
            //   3. Call sys_ipc_recv(SLOT_LEASED_EP):
            //      - Lease still active → task enters recvq.
            //      - neg-test revokes the lease → kernel wakes us with LeaseRevoked.
            //   4. Print marker; drop scratch slot; loop continues.
            l if l == tags::BIND_LEASE_FOR_IPC_TEST => {
                let leased =
                    lease_and_bound_copy(SLOT_OWN_EP, SLOT_LEASED_EP, "sample: blocked_recv");
                let Some((lease_id, leased_h)) = leased else {
                    let _ = sys_ipc_reply(tags::REFUSED); // setup failed
                    continue;
                };
                // Reply with the lease -- neg-test is now unblocked.
                let _ = sys_ipc_reply4(tags::LEASE_REPLY, [lease_id.0 as usize, 0, 0, 0]);

                // RFC-0.28-003 (§4, shape 3): announce our identity to
                // neg-test before blocking, so it can poll sys_task_status
                // instead of assuming a cooperative-scheduling ordering
                // that no longer holds (RFC-0.26-001 removed the priority
                // asymmetry the old comment here relied on). One-way send
                // on **`neg-test`'s own endpoint** (object 23, slot 2): it is
                // the one receiver there, and no other program's receive loop
                // can take this send (RFC-0.57-012 D2: one receiver for each
                // endpoint; this used to be a send to our own object 6, which
                // `neg-test` received on as well).
                // Carries no payload; the point is the delivery's kernel-
                // attested sender identity, not anything self-reported.
                let _ =
                    fjell_syscall::sys_ipc_send(SLOT_NEG_TEST_EP, tags::IPC_TEST_ABOUT_TO_BLOCK);

                // Block in ipc_recv with the leased cap.
                // Woken by wake_or_cancel_blocked_ipc_for_lease when neg-test revokes.
                match sys_ipc_recv(leased_h.0) {
                    Err(_) => {
                        // LeaseRevoked (or other error) — the RFC 034 revoke path works.
                        sys_debug_writeln(M::IPC_BLOCKED_RECV);
                    }
                    Ok(_) => {
                        // Unexpected message arrived before the lease was revoked.
                        // Reply and continue — marker is not emitted in this case.
                        let _ = sys_ipc_reply(tags::REFUSED);
                    }
                }
                let _ = sys_cap_drop(leased_h);
            }

            // ── RFC 042: IPC blocked-call + late-reply test protocol ─────────
            //
            // neg-test sends BIND_LEASE_AND_CALL_BACK (we create the lease; see above):
            //   1. Create a lease; copy slot 2 (neg-test's endpoint) → slot SLOT_CALL_EP; bind it to the copy.
            //   2. Reply `LEASE_REPLY`, with the lease id in word 0, so neg-test knows we're ready.
            //   3. Call neg-test back on the leased copy → blocks waiting reply.
            //   4. neg-test revokes lease → kernel wakes us with LeaseRevoked.
            //      → print BLOCKED_CALL_WAKES_ON_REVOKE marker.
            //   5. Drop SLOT_CALL_EP; continue.
            l if l == tags::BIND_LEASE_AND_CALL_BACK => {
                let Some((lease_id, call_h)) =
                    lease_and_bound_copy(SLOT_NEG_TEST_EP, SLOT_CALL_EP, "sample: blocked_call")
                else {
                    let _ = sys_ipc_reply(tags::REFUSED);
                    continue;
                };
                // Reply with the lease -- neg-test will now call sys_ipc_recv(0).
                let _ = sys_ipc_reply4(tags::LEASE_REPLY, [lease_id.0 as usize, 0, 0, 0]);
                // Call neg-test back with the leased cap.
                // neg-test will receive this, revoke the lease, and try to reply.
                // Fail-closed (RB-01 pattern): the marker is emitted ONLY for
                // the contract-specified LeaseRevoked wake. Any other error
                // means the call failed for an unrelated reason (no callback
                // ever reached neg-test) and must be visible, not a false PASS.
                match fjell_syscall::sys_ipc_call(call_h.0, tags::CALL_BACK_MSG) {
                    Err(fjell_abi::error::SysError::LeaseRevoked) => {
                        // Woken with LeaseRevoked — the BLOCKED_CALL path works.
                        sys_debug_writeln(M::IPC_BLOCKED_CALL);
                    }
                    Err(e) => {
                        sys_debug_writeln("sample: blocked_call callback errored:");
                        debug_err(e);
                    }
                    Ok(_) => {
                        // Got a reply (unexpected in the test scenario).
                        // Continue normally.
                    }
                }
                let _ = sys_cap_drop(call_h);
            }

            // ── RFC-0.38-003 R4: a call that is served through try_recv ──────
            //
            // neg-test sends TRY_RECV_CALL_TEST. We reply (so neg-test, blocked
            // in its own call, goes on to drain this endpoint), then CALL neg-test's own
            // endpoint (object 23, slot 2) and block. neg-test dequeues that
            // call with the non-blocking receive only and replies. The marker is
            // printed by the CALLER, on the reply label it was told to expect:
            // the property is "the caller got its reply", not "the server's
            // reply returned Ok".
            l if l == tags::TRY_RECV_CALL_TEST => {
                let _ = sys_ipc_reply(tags::TRY_RECV_CALL_STARTED);
                // `sys_ipc_call_words` returns the reply label; `sys_ipc_call` returns
                // only the status, which cannot tell a reply from another reply.
                match fjell_syscall::sys_ipc_call_words(
                    SLOT_NEG_TEST_EP,
                    tags::TRY_RECV_CALL_MSG,
                    0,
                    0,
                    0,
                ) {
                    Ok(v) if v == tags::TRY_RECV_CALL_REPLY => {
                        sys_debug_writeln(M::IPC_TRY_RECV_CALL_REPLIED);
                    }
                    Ok(_) => sys_debug_writeln("sample: try_recv call: unexpected reply label"),
                    Err(e) => {
                        sys_debug_writeln("sample: try_recv call errored:");
                        debug_err(e);
                    }
                }
            }

            // ── RFC-0.57-008: what a message carries ─────────────────────────
            //
            // neg-test sends IPC_PROBE_TEST. We reply, then CALL (or SEND to) neg-test's own endpoint (object 23, slot 2) once for each probe, and
            // print what came back. neg-test serves each one with IPC syscalls it issues by hand (`neg-test`'s `ipc_probe.rs`); it prints
            // the markers for what *it* received.
            l if l == tags::IPC_PROBE_TEST => {
                let _ = sys_ipc_reply(tags::IPC_PROBE_STARTED);
                ipc_probes();
            }

            // ── Unknown label ────────────────────────────────────────────────
            // RFC-0.57-008 R2: a label this service does not know is refused, not answered with a label that also means *ok*.
            _ => {
                let _ = sys_ipc_reply(tags::REFUSED);
            }
        }
    }

    sys_exit(0)
}
