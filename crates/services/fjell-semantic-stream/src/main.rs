//! Semantic Stream Service — M5.
//!
//! publish / validate / fan-out to presentations / action dispatch for semantic nodes (no subscribe).

#![no_std]
#![no_main]
mod rt;

use fjell_semantic_fanout::publishers::{Admission, Publishers};
use fjell_semantic_fanout::{Fanout, Kind, Next, Offer, RING_BYTES, Report};
use fjell_semantic_format::*;
use fjell_service_api::presentation;
use fjell_syscall::{ipc_sender_image_id, sys_debug_write, sys_debug_writeln};

// ── Validation (and why no ring of envelopes is kept) ─────────────────────────
//
// RFC-v0.23-001 finding: this file previously kept three 32-slot rings
// (`INTENT_RING`/`STATE_RING`/`EVENT_RING`) as `static` `UnsafeCell`s,
// written via `publish()`. Two independent defects, both now removed:
//
// 1. Sizing: `SemanticEnvelope` is kilobyte-scale (dominated by
//    `IntentNode`/`StateNode`'s `FixedVec` fields). At 32 slots, the three
//    rings reserved roughly 470 KiB of BSS. This was invisible before this
//    RFC because nothing ever called `publish()` over IPC, so the linker
//    dead-code-eliminated the unreachable statics entirely — wiring the
//    service loop up for real (this slice) made them reachable, and the
//    true size failed `sys_task_spawn` with `NoMemory` at boot.
// 2. Writability: even at a trivially small size, writing to *any* static
//    (via `UnsafeCell` or otherwise) is impossible here. `spawn.rs` maps a
//    service's entire image (text, data, bss alike) `R | X | U` —
//    deliberately no `W`, since a page cannot be both writable and
//    executable — so any write to `INTENT_RING` et al. faults
//    (`StorePageFault`, confirmed live). This is the exact constraint the
//    handoff's design decision #4 (not in the repository) already documents for `proxy-text`'s
//    `ProxyState` ("`static mut` is forbidden in services — BSS-write page
//    faults in `no_std` RISC-V"); it applies equally to a `static
//    UnsafeCell`, which was never exercised enough to be caught before.
//
// Neither is a boundary/protocol decision — both are pre-existing,
// previously-latent defects in an already-in-scope file, fixed here so the
// service can run at all. Nothing else in this RFC reads from these rings
// (there is no subscribe/query IPC handler), so the fix is to stop writing
// to them rather than to relocate them: validation is kept, storage is
// not. The one thing Slice 3 needs — the last intent's `ActionSpec`s, to
// look up `required_capability` when proxy-text calls back — is instead
// kept loop-local in `service_main` (a plain stack variable, matching the
// same loop-local pattern design decision #4 already uses).

pub fn validate_envelope(env: &SemanticEnvelope) -> bool {
    match &env.payload {
        SemanticPayload::Intent(n) => validate_intent(n).is_ok(),
        SemanticPayload::State(n) => validate_state(n).is_ok(),
        SemanticPayload::Event(_) => true,
    }
}

/// RFC-v0.23-001 Slice 3: real capability check, using the intent's own
/// declared `required_capability` as the source of truth rather than a
/// hardcoded rule (an architect ruling whose record is not in the repository).
/// `granted_rights` is **not** a payload word a caller sent — this function
/// does not read IPC at all. The caller (`service_main`'s `DISPATCH_ACTION`
/// arm) looks it up from `PRESENTATIONS[presentation_of(sender)]
/// .dispatch_rights`, the kernel-attested sender's own compiled-in policy
/// row (RFC-0.34-004 D1/D2/§A, closes E-059: a receiver never authorises on
/// a value the sender chose).
fn dispatch_action_checked(
    intent: &IntentNode,
    action_id: ActionId,
    correlation_id: CorrelationId,
    granted_rights: u32,
) -> ActionResult {
    let spec = intent.actions.iter().find(|a| a.action_id == action_id);
    let Some(spec) = spec else {
        return ActionResult {
            correlation_id,
            result: EventResult::NotApplicable,
            message: TextToken::new("unknown action_id"),
        };
    };
    let required = spec.required_capability.map(|c| c.rights).unwrap_or(0);
    // required ⊆ granted, i.e. no required bit is missing from granted.
    let allowed = required & !granted_rights == 0;
    if allowed {
        ActionResult {
            correlation_id,
            result: EventResult::Ok,
            message: TextToken::new("action accepted"),
        }
    } else {
        ActionResult {
            correlation_id,
            result: EventResult::Denied,
            message: TextToken::new("required capability not held"),
        }
    }
}

// ── IPC (RFC-v0.23-001; the receive loop is `fjell_service_api::receive::Listener`) ──

use fjell_service_api::semantic_stream as proto;

const EP_SLOT: u32 = 0;

/// What kind of presentation a row is — which decides how the stream treats one
/// that has not started (RFC-0.34-001 D15).
#[derive(Clone, Copy, PartialEq, Eq)]
enum PresentationKind {
    /// The image **expects** it. Envelopes published before it starts are queued
    /// for it and delivered when it does, and one that never starts is reported
    /// (E-058's point): its absence is a fault.
    Expected,
    /// Only a test starts it. Nothing is queued for it, counted against it or
    /// reported about it until it first asks, so a profile that never starts it
    /// pays nothing and hears nothing.
    TestOnly,
}

/// One presentation this stream serves: who it is (by the kernel-attested image
/// id of its `NEXT` call — never by a word it sends), the CSpace slot holding
/// the send capability to its own endpoint (used only for the wake), the name
/// the node's output uses for it, and what kind it is.
struct PresentationSlot {
    image_id: u16,
    wake_slot: u32,
    name: &'static str,
    kind: PresentationKind,
    /// RFC-0.34-004 §A (closes E-059): the rights this presentation may be
    /// granted when it calls `DISPATCH_ACTION` — derived from what the
    /// kernel actually installed for it (`spawn.rs`), never from anything
    /// it sends. A presentation with no dispatch capability installed gets
    /// `0`, which satisfies no non-empty requirement and changes nothing
    /// for an action whose `required_capability` is `None`.
    dispatch_rights: u32,
}

/// The presentations, in fan-out order. Adding one is a row here, a spawn-table
/// entry and an endpoint — no decoding, validation or envelope content changes
/// (RFC-0.34-001 D2). `proxy-text` asks like any other (RFC-0.34-001 D9).
const PRESENTATIONS: [PresentationSlot; 4] = [
    PresentationSlot {
        image_id: fjell_abi::service::ImageId::PROXY_TEXT.0,
        wake_slot: 1,
        name: "text",
        kind: PresentationKind::Expected,
        // RFC-0.34-004 §A: the exact bits `spawn.rs` installs at this
        // presentation's CSpace slot 2 — one constant, read in both places,
        // so a capability-install edit and this policy cannot drift apart
        // independently.
        dispatch_rights: fjell_cap::CapRights::PROXY_TEXT_DEMO.0 as u32,
    },
    PresentationSlot {
        image_id: fjell_abi::service::ImageId::PROXY_BRAILLE.0,
        wake_slot: 2,
        name: "braille",
        kind: PresentationKind::Expected,
        // Holds no dispatch capability (spawn.rs installs only the stream
        // endpoint for this row) and has never called DISPATCH_ACTION; `0`
        // is the honest value, not a placeholder.
        dispatch_rights: 0,
    },
    // RFC-0.34-001 D11: the test-only presentation that faults (only the
    // `semantic-crash` profile starts it).
    PresentationSlot {
        image_id: fjell_abi::service::ImageId::SVC_PRESENTATION_FAULT.0,
        wake_slot: 3,
        name: "fault-test",
        kind: PresentationKind::TestOnly,
        dispatch_rights: 0,
    },
    // RFC-0.34-004 D5/R6: the test-only presentation that claims rights it
    // does not hold (only the `semantic-liar` profile starts it). `wake_slot`
    // is never read: this row is `TestOnly` (dormant until its first ask),
    // and this presentation never asks, so nothing is ever queued or woken
    // for it — `4` is unused by construction, not a capability installed
    // anywhere.
    PresentationSlot {
        image_id: fjell_abi::service::ImageId::SVC_PRESENTATION_LIAR.0,
        wake_slot: 4,
        name: "liar",
        kind: PresentationKind::TestOnly,
        dispatch_rights: 0,
    },
];

/// A program that may publish into the stream (RFC-0.57-012 D1, E-202). Who is publishing is the image id that the **kernel**
/// names as the sender, never a word the message carries; a sender that is not in this table gets `PUBLISH_ERR`, and the stream
/// says so on the console, once for each program.
struct Publisher {
    image_id: u16,
}

/// The programs that may publish, in the order that the stream keeps a buffer for each of them (so that one that has begun a
/// message cannot break off the message of another). A row is a program that publishes today -- it is not "whoever may ask the
/// stream something", which is what every presentation could once do.
const PUBLISHERS: [Publisher; 2] = [
    // `init` publishes the intents that the tiers need, and the node's own status.
    Publisher {
        image_id: fjell_abi::service::ImageId::INIT.0,
    },
    // **A demonstration only.** `sample-service` publishes one intent so that the SDK's reference service has something to show
    // (RFC-v0.23-001). This row goes when an image without the test programs exists (row 62 of Known Limitations).
    Publisher {
        image_id: fjell_abi::service::ImageId::SAMPLE_SERVICE.0,
    },
];

/// The image ids of `PUBLISHERS`, derived from it (a second hand-kept list beside the table could drift from it).
const PUBLISHER_IDS: [u16; PUBLISHERS.len()] = {
    let mut ids = [0u16; PUBLISHERS.len()];
    let mut i = 0;
    while i < PUBLISHERS.len() {
        ids[i] = PUBLISHERS[i].image_id;
        i += 1;
    }
    ids
};

/// The line about a refused program: a presentation it knows, or the image id (a refused program is usually one that this table
/// has never heard of).
fn say_refused(image_id: u16) {
    sys_debug_write("semantic-stream: refused a publish from ");
    if let Some(p) = PRESENTATIONS.iter().find(|p| p.image_id == image_id) {
        sys_debug_write("the presentation `");
        sys_debug_write(p.name);
        sys_debug_write("`");
    } else {
        sys_debug_write("image ");
        write_u64(image_id as u64);
    }
    sys_debug_writeln(": it is not in the table of publishers");
    // The stream prints the marker, and not the program that was refused: the line that says PASS comes from the one that decided
    // (CHECK-005).
    sys_debug_writeln(fjell_service_api::negative_markers::SEMANTIC_PUBLISH_BY_UNLISTED_REFUSED);
}

/// Which of `PRESENTATIONS` are dormant until their first ask — **derived from
/// each row's kind**, so a row inserted anywhere cannot shift a flag onto the
/// wrong presentation (a hand-kept array parallel to the table could).
const DORMANT: [bool; PRESENTATIONS.len()] = {
    let mut d = [false; PRESENTATIONS.len()];
    let mut i = 0;
    while i < PRESENTATIONS.len() {
        d[i] = matches!(PRESENTATIONS[i].kind, PresentationKind::TestOnly);
        i += 1;
    }
    d
};

// The production presentations are never test-only: one that starts late must
// get what was published before it, and one that never starts must be reported.
// Checked at COMPILE time, against the image ids that are the product.
const _: () = {
    let mut i = 0;
    while i < PRESENTATIONS.len() {
        let id = PRESENTATIONS[i].image_id;
        let production = id == fjell_abi::service::ImageId::PROXY_TEXT.0
            || id == fjell_abi::service::ImageId::PROXY_BRAILLE.0;
        assert!(
            !production || matches!(PRESENTATIONS[i].kind, PresentationKind::Expected),
            "a production presentation is marked test-only"
        );
        i += 1;
    }
};

/// Receive-buffer size: the widest envelope the wire format can carry
/// (RFC-0.32-002 D1), rounded up to a whole number of 32-byte chunks. It is
/// no longer `size_of::<SemanticEnvelope>()` — the struct's in-memory size
/// is not the size of its encoding, and nothing here reinterprets one as the
/// other.
const ENV_BUF_SIZE: usize = wire::MAX_WIRE_BYTES.div_ceil(32) * 32;

/// Reply with `tag` and up to three words; the fourth, and any word not given, is zero. RFC-0.57-008 A7: this was a hand-written `IpcReply`
/// block that set `a2`..`a4` and left `a5` as whatever the compiler last put there (E-183); the wrapper sets all four.
fn reply(tag: u16, w0: usize, w1: usize, w2: usize) {
    let _ = fjell_syscall::sys_ipc_reply4(tag, [w0, w1, w2, 0]);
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

/// Say, on the node's own output, what happened to a presentation. This is how
/// an absent or slow presentation stays observable (RFC-0.34-001 D8; one that
/// never waits for its wake-up stalls the stream, and this does not show it: E-217): a line at the first drop and at each power of two.
fn say(name: &str, report: Report) {
    sys_debug_write("semantic-stream: presentation ");
    sys_debug_write(name);
    match report {
        Report::Behind {
            waiting,
            never_asked,
        } => {
            sys_debug_write(if never_asked {
                " has not asked for anything; "
            } else {
                " has stopped asking; "
            });
            write_u64(waiting);
            sys_debug_writeln(" envelopes waiting");
        }
        Report::NotTaking {
            dropped,
            never_asked,
        } => {
            sys_debug_write(if never_asked {
                " has not asked for anything; "
            } else {
                " is not taking envelopes; "
            });
            write_u64(dropped);
            sys_debug_writeln(" dropped");
        }
        Report::Resumed { dropped } => {
            sys_debug_write(" caught up");
            if dropped > 0 {
                sys_debug_write("; ");
                write_u64(dropped);
                sys_debug_write(" dropped while it was away");
            }
            sys_debug_writeln("");
        }
    }
}

/// Which presentation is asking, by the kernel-attested sender identity.
fn presentation_of(sender: usize) -> Option<usize> {
    let id = ipc_sender_image_id(sender);
    PRESENTATIONS.iter().position(|p| p.image_id == id)
}

// ── Entry point ───────────────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    // RFC-0.26-004 (closes E-020/E-021): this used to announce readiness by
    // sending `proto::READY` into this task's own endpoint (object 7) — a
    // message nothing has consumed since `init`'s `wait_ready_exact` was
    // removed (see `fjell-init/src/main.rs`'s M5 section): under the
    // established invariant, this endpoint's only receiver is
    // semantic-stream itself, so a self-addressed announcement has no
    // reader.
    //
    // It was also actively harmful, not merely dead: one-way `sys_ipc_send`
    // (`crates/fjell-kernel/src/cap/syscall.rs`) blocks the caller when the
    // message queues with no receiver waiting — correct kernel behaviour
    // (rendezvous IPC), but at the time this was written the wrapper was
    // named `sys_ipc_try_send` and documented a non-blocking, fire-and-
    // forget contract the kernel never implemented. Calling `send_ready()`
    // here — before this task has reached its own receive loop — queued
    // the message against the very endpoint only this task could ever
    // drain, self-deadlocking permanently (confirmed live: this task never
    // reached its own "M5: semantic-stream started" print with the old
    // call in place). This was previously masked by `init` also holding a
    // receive capability here and reaching `wait_ready_exact` first, giving
    // the send an immediate receiver; removing `init` as a receiver
    // (RFC-0.26-004) removed that accidental cover. Filed as E-022; closed
    // by RFC-0.27-002, which renamed the wrapper to `sys_ipc_send` and
    // corrected its doc comment to describe the blocking contract the
    // kernel actually has — see `crates/fjell-syscall/src/lib.rs` and
    // `rfcs/answers/RFC-0.27-002-one-way-send-contract-answer.md`.
    sys_debug_writeln("M5: semantic-stream started");

    // RFC-v0.23-001: chunked-receive state and the last published intent
    // (needed to look up an action's required_capability when proxy-text
    // later calls back with DISPATCH_ACTION). Plain locals — this loop is
    // the only thing that ever touches them, so no static/UnsafeCell needed.
    // RFC-0.57-012 D1: **one buffer for each publisher**, in the order of `PUBLISHERS`. One buffer for everybody let a publisher that
    // had begun a message be broken off by another's BEGIN.
    let mut all_frames: [fjell_service_api::chunked::Reassembler<ENV_BUF_SIZE>; PUBLISHERS.len()] =
        [const { fjell_service_api::chunked::Reassembler::<ENV_BUF_SIZE>::new() }; PUBLISHERS.len()];
    let mut publishers = Publishers::<{ PUBLISHERS.len() }>::new(PUBLISHER_IDS);
    let mut last_intent: Option<IntentNode> = None;
    // RFC-0.34-001 D8: what is queued for each presentation. On this stack, not
    // a static: a service image cannot write to one.
    let mut fanout: Fanout<{ PRESENTATIONS.len() }, RING_BYTES> = Fanout::with_dormant(DORMANT);

    // RFC-0.57-008 F1: a receive that failed is `None`. It used to be label 0 from sender 0 -- `init`'s image id -- and it ticked the stream as
    // activity. The sender identity (kernel-attested) is kept: `PRESENT_NEXT` is keyed by it (RFC-0.34-001 D8).
    let mut rx = fjell_service_api::receive::Listener::new("semantic-stream");
    loop {
        let Some(msg) = rx.recv(EP_SLOT) else {
            continue;
        };
        let [w0, w1, w2, w3] = msg.words;
        let (tag, sender) = (msg.label, msg.sender);
        // The stream's own activity is the only clock there is: every call it
        // serves ticks it, and a presentation with work queued that has not
        // asked for a while is reported (RFC-0.34-001 D8 -- absence must be
        // visible without any timer, and without any further publish).
        for (i, report) in fanout.tick().into_iter().enumerate() {
            if let Some(r) = report {
                say(PRESENTATIONS[i].name, r);
            }
        }
        // RFC-0.57-012 D1: **who is publishing is asked before anything else is read.** The sender is the kernel's, as for a presentation.
        let mut publisher = None;
        if matches!(tag, t if t == proto::PUBLISH_BEGIN || t == proto::PUBLISH_CHUNK || t == proto::PUBLISH_COMMIT)
        {
            let who = ipc_sender_image_id(sender);
            match publishers.admit(who) {
                Admission::Publisher(i) => publisher = Some(i),
                Admission::Refused { first } => {
                    if first {
                        say_refused(who);
                    }
                    reply(proto::PUBLISH_ERR, 0, 0, 0);
                    continue;
                }
            }
        }
        let frames = &mut all_frames[publisher.unwrap_or(0)];
        match tag {
            t if t == proto::PUBLISH_BEGIN => {
                // RFC-0.32-002 D3: the declared length is recorded, not
                // discarded. A length this buffer cannot hold is refused here
                // rather than absorbed and truncated later.
                match frames.begin(w0) {
                    Ok(()) => reply(proto::PUBLISH_OK, 0, 0, 0),
                    Err(_) => reply(proto::PUBLISH_ERR, 0, 0, 0),
                }
            }
            t if t == proto::PUBLISH_CHUNK => match frames.chunk(w0, w1, w2, w3) {
                Ok(()) => reply(proto::PUBLISH_OK, 0, 0, 0),
                Err(_) => {
                    frames.reset();
                    reply(proto::PUBLISH_ERR, 0, 0, 0);
                }
            },
            t if t == proto::PUBLISH_COMMIT => {
                // Two independent refusals, in order: the framing must agree
                // with what BEGIN declared, and then the bytes must decode.
                // Neither can be satisfied by what the previous message left
                // in the buffer.
                let decoded = match frames.commit() {
                    Ok(bytes) => wire::decode_exact(bytes).ok(),
                    Err(_) => None,
                };
                frames.reset();

                // Which presentations must be woken once the publisher has been
                // answered. A send blocks until its receiver takes the message, and a
                // presentation that never waits for its wake-up stops the stream (E-217),
                // so it happens *after* the reply: this publisher is answered first,
                // but the next one waits for the stream.
                let mut wake = [false; PRESENTATIONS.len()];
                let ok = match decoded {
                    Some(envelope) if validate_envelope(&envelope) => {
                        if let SemanticPayload::Intent(n) = &envelope.payload {
                            last_intent = Some(*n);
                        }
                        // §2: encode again from the value this service
                        // validated, rather than forwarding what arrived.
                        let mut out = [0u8; ENV_BUF_SIZE];
                        match wire::encode(&envelope, &mut out) {
                            Ok(n) => {
                                for (i, pres) in PRESENTATIONS.iter().enumerate() {
                                    match fanout.offer(i, &out[..n]) {
                                        Offer::Queued { wake: w } => wake[i] = w,
                                        Offer::Skipped => {}
                                        Offer::Dropped { report } => {
                                            if let Some(r) = report {
                                                say(pres.name, r);
                                            }
                                        }
                                    }
                                }
                                true
                            }
                            Err(_) => false,
                        }
                    }
                    _ => false,
                };
                reply(
                    if ok {
                        proto::PUBLISH_OK
                    } else {
                        proto::PUBLISH_ERR
                    },
                    0,
                    0,
                    0,
                );
                for (i, pres) in PRESENTATIONS.iter().enumerate() {
                    if wake[i] {
                        let _ = fjell_syscall::sys_ipc_send(pres.wake_slot, presentation::WAKE);
                    }
                }
            }
            t if t == presentation::NEXT => {
                // Answered at once, always: a reply is the one IPC that never
                // blocks its issuer. Who is asking comes from the kernel, not
                // from a word.
                match presentation_of(sender) {
                    Some(i) => {
                        let (next, report) = fanout.next(i);
                        if let Some(r) = report {
                            say(PRESENTATIONS[i].name, r);
                        }
                        match next {
                            Next::Message(m) => {
                                let tag = match m.kind {
                                    Kind::Begin => fjell_service_api::proxy_text::RENDER_BEGIN,
                                    Kind::Chunk => fjell_service_api::proxy_text::RENDER_CHUNK,
                                    Kind::Commit => fjell_service_api::proxy_text::RENDER_COMMIT,
                                };
                                presentation::reply4(
                                    tag,
                                    m.words[0] as usize,
                                    m.words[1] as usize,
                                    m.words[2] as usize,
                                    m.words[3] as usize,
                                );
                            }
                            Next::Empty => presentation::reply4(presentation::EMPTY, 0, 0, 0, 0),
                        }
                    }
                    None => reply(proto::ERR, 0, 0, 0),
                }
            }
            t if t == proto::DISPATCH_ACTION => {
                let correlation_id = CorrelationId(w0 as u64);
                let action_id = ActionId(w1 as u16);
                // RFC-0.34-004 D1/D2/§A (closes E-059): `w2` is never read.
                // The authority is a lookup keyed by the kernel-attested
                // sender identity, against the policy this presentation's
                // own compiled row carries — a sender not in `PRESENTATIONS`
                // at all gets `0`, not whatever it claimed.
                let presentation = presentation_of(sender);
                let granted_rights = presentation
                    .map(|i| PRESENTATIONS[i].dispatch_rights)
                    .unwrap_or(0);
                let name = presentation
                    .map(|i| PRESENTATIONS[i].name)
                    .unwrap_or("unknown");
                let result = match &last_intent {
                    Some(intent) => {
                        dispatch_action_checked(intent, action_id, correlation_id, granted_rights)
                    }
                    None => ActionResult {
                        correlation_id,
                        result: EventResult::NotApplicable,
                        message: TextToken::new("no intent on record"),
                    },
                };
                // §D: the decision is reported on the stream's own output —
                // not only inferred from what the caller chooses to print
                // about its own call.
                sys_debug_write("semantic-stream: dispatch ");
                sys_debug_write(name);
                sys_debug_write(" action ");
                write_u64(action_id.0 as u64);
                sys_debug_writeln(match result.result {
                    EventResult::Ok => " -> accepted",
                    EventResult::Denied => " -> refused",
                    _ => " -> not applicable",
                });
                reply(proto::ACTION_RESULT, result.result as usize, 0, 0);
            }
            _ => reply(proto::ERR, 0, 0, 0),
        }
    }
}
