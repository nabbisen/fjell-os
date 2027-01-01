//! First user-space task. It spawns the services, reads the persistent store and the boot-control block, hands
//! what the boot found to `bootctl`, publishes the boot's status to semantic-stream, and relays console-byte triggers.
//!
//! It verifies nothing, and runs no snapshot, upgrade or rollback: the M7 scenarios that once stood here
//! were removed (RFC-0.57-007 D1/D2/D5), and `verifyd`, `rootfsd` and `snapshotd` are started as stubs.
#![no_std]
#![no_main]
mod rt;

use fjell_abi::service::ImageId;
// RFC 048: init's pre-installed TaskCreate/TaskControl cap slots. (A `LeaseAdmin` in slot 30 was
// installed too, for a boot lease that was never made: RFC-0.57-012 D3 removed it -- a program holds
// what it uses.)
const INIT_SLOT_TASK_CREATE: u32 = 28;
const INIT_SLOT_TASK_CONTROL: u32 = 29;
use core::cell::Cell;
use fjell_init::boot_control;
use fjell_init::boot_status::{self, Boot, Reason, Store};
use fjell_init::store_boot::{self, Outcome};
use fjell_semantic_format::*;
use fjell_syscall::{
    sys_debug_write, sys_debug_write_byte, sys_debug_writeln, sys_exit, sys_ipc_call_words,
    sys_ipc_call4, sys_ipc_send_words, sys_ipc_try_recv, sys_task_spawn, sys_task_start, sys_yield,
};

// ── helpers ───────────────────────────────────────────────────────────────────

// ── RFC 019: storaged IPC helpers (IpcCall protocol) ──────────────────────────

use fjell_service_api::attestd as attestd_proto;
use fjell_service_api::measuredd as measuredd_proto;
use fjell_service_api::storaged as storaged_proto;

/// IpcCall: send a label and four words, block until the reply; return the reply's label.
///
/// RFC-0.57-008 A7: this was a hand-written `IpcCall` block, allowed by name in the callsite audit, kept since RFC-0.28-002 on the ground
/// that the wrapper returned no reply word. [`sys_ipc_call4`] does, and the block is gone. A call that failed has no reply: it is `None`
/// (R2; it was label `0`, which a service also answered for *ok* and for *I do not know this*).
fn ipc_call(ep: u32, label: u16, words: [usize; 4]) -> Option<u16> {
    sys_ipc_call4(ep, label, words).ok().map(|(reply, _)| reply)
}

/// `storaged`, over its private endpoint: the audited four-word call.
struct IpcStoraged(u32);

impl store_boot::Storaged for IpcStoraged {
    fn call(&mut self, label: u16, words: [usize; 4]) -> Option<(u16, [usize; 4])> {
        sys_ipc_call4(self.0, label, words).ok()
    }
}

/// The console, for text that arrives in pieces (the kernel assembles each task's line).
struct Console;

impl core::fmt::Write for Console {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        sys_debug_write(s);
        Ok(())
    }
}

// RFC-0.28-001: `wait_storaged_ready`/`wait_service_ready` used to receive
// directly on each target service's own dedicated endpoint — the same
// co-receiver hazard `wait_ready_exact` had (below), just not yet
// triggered, because nothing besides `init`'s own wait ever sent to those
// objects out of order. Reproduced live as a total boot hang by removing
// just the storaged wait, before this fix (see
// rfcs/answers/RFC-0.28-001-readiness-topology-answer.md §0.1). Both
// functions are replaced by a single relay-receive: `init` now holds no
// receive capability on any of storaged/measuredd/attestd/recoveryd's own
// endpoints (narrowed to `CALL` — see `crates/fjell-kernel/src/main.rs`'s
// init-CSpace bootstrap section); service-manager is the one receiver of
// each, and relays each one's readiness to `init` on a dedicated object
// nothing else ever touches.

/// Block until `expected_tag` arrives on `init`'s relay-receive slot
/// (`INIT_RELAY_RECV_SLOT`). Used for the single, specific dependency M6
/// needs (storaged) before it can proceed.
///
/// RFC-0.28-001 found the `a6`-clobber bug here (and in
/// `wait_relay_all_m8_ready` below) live, in a hand-rolled `IpcRecv` block
/// each function wrote for this RFC — a permanent, non-deterministic hang,
/// full mechanism in `rfcs/answers/RFC-0.28-001-readiness-topology-answer.md`.
/// RFC-0.28-002 (E-032, closing it structurally rather than case-by-case)
/// deletes both hand-rolled blocks entirely: `sys_ipc_recv_msg` already
/// declares every register the kernel writes, including `a6`.
fn wait_relay_exact(expected_tag: u16) {
    // RFC-0.57-008 F1: a receive that failed was `continue`d in silence, at full speed; the listener says so once, with the error, and yields.
    let mut rx = fjell_service_api::receive::Listener::new("init");
    loop {
        let Some(msg) = rx.recv(fjell_service_api::ready::INIT_RELAY_RECV_SLOT) else {
            continue;
        };
        if msg.label == expected_tag {
            break;
        }
    }
}

/// Block until relay messages for all three M8 dependencies
/// (measuredd/attestd/recoveryd) have each arrived at least once, in any
/// order — the same order-tolerant matching `wait_service_ready` already
/// had, preserved exactly: nothing about which of the three becomes ready
/// first was ever guaranteed, and still isn't.
fn wait_relay_all_m8_ready() {
    use fjell_service_api::attestd::READY as AREADY;
    use fjell_service_api::measuredd::READY as MREADY;
    use fjell_service_api::recoveryd::READY as RREADY;
    let (mut m, mut a, mut r) = (false, false, false);
    // RFC-0.57-008 F1: as `wait_relay_exact`.
    let mut rx = fjell_service_api::receive::Listener::new("init");
    while !(m && a && r) {
        let Some(msg) = rx.recv(fjell_service_api::ready::INIT_RELAY_RECV_SLOT) else {
            continue;
        };
        match msg.label {
            t if t == MREADY => m = true,
            t if t == AREADY => a = true,
            t if t == RREADY => r = true,
            _ => {}
        }
    }
}

// `wait_ready_exact` (RFC-v0.23-001) removed by RFC-0.26-004 (closes E-021):
// it received on the same endpoint object (`semantic-stream`'s / `proxy-
// text`'s own, object 7 / 8) that each service itself receives real
// protocol traffic on, with nothing arbitrating between the two receivers.
// A mismatched blocking `ipc_call` (as opposed to the one-way `send` this
// function expected) was silently consumed and never replied to, blocking
// its caller forever — confirmed live via a diagnostic instrumenting this
// function, during the RFC-0.26-002 escalation this RFC's investigation
// grew out of. See the M5 section below for what replaced it and why
// nothing needed to replace the wait itself.

// ── RFC-v0.23-001 Slice 2(b): emit semantic nodes instead of rendering them ────
//
// `init` used to construct StateNode/EventNode/IntentNode values and render
// them itself by linking `fjell-proxy-text` as a library — 13 call sites, in
// init's own address space, which is the ABDD violation this RFC exists to
// remove. `init` no longer depends on `fjell-proxy-text` at all (see
// Cargo.toml); it emits the same node content over IPC to semantic-stream
// instead, which forwards to proxy-text for rendering.

// semantic-stream endpoint cap (object 7), slot 6 — already installed by
// spawn.rs (init no longer waits for semantic-stream's READY: RFC-0.26-004);
// it is the emission target here.
const SEM_STREAM_EP: u32 = 6;

fn emit_envelope(envelope: SemanticEnvelope) -> bool {
    // The sender encodes (RFC-0.32-002 D4); it does not publish a view of its
    // own stack. This function was the one sender that RFC missed: it kept
    // shipping `size_of::<SemanticEnvelope>()` raw struct bytes after
    // semantic-stream began decoding the wire format, so every emission below
    // was refused at BEGIN (4,936 declared against a 4,640-byte buffer) — and
    // because the send's reply is not read here, nothing said so. 0.31.0
    // rendered 8 [STATE], 3 [EVENT] and 3 [INTENT] lines from this path; the
    // tree between 201d191 and the fix rendered none of init's.
    let mut out = [0u8; wire::MAX_WIRE_BYTES];
    let n = match wire::encode(&envelope, &mut out) {
        Ok(n) => n,
        Err(_) => {
            sys_debug_writeln("init: semantic envelope encode FAILED");
            return false;
        }
    };
    let bytes: &[u8] = &out[..n];
    // Whether the stream answered `PUBLISH_OK`. Most callers ignore it (as they
    // always did); the presentation-fault test counts it.
    fjell_service_api::chunked::send(
        SEM_STREAM_EP,
        fjell_service_api::semantic_stream::PUBLISH_BEGIN,
        fjell_service_api::semantic_stream::PUBLISH_CHUNK,
        fjell_service_api::semantic_stream::PUBLISH_COMMIT,
        bytes,
    ) == Some(fjell_service_api::semantic_stream::PUBLISH_OK)
}

/// producer_index=1 (init's own task index) for every node init emits.
const INIT_PRODUCER: u16 = 1;

fn emit_state(n: StateNode) -> bool {
    let node_id = NodeId {
        producer_index: INIT_PRODUCER,
        local_sequence: 0,
    };
    emit_envelope(SemanticEnvelope::new_state(node_id, 1, n))
}

fn emit_event(n: EventNode) {
    let node_id = NodeId {
        producer_index: INIT_PRODUCER,
        local_sequence: 0,
    };
    emit_envelope(SemanticEnvelope::new_event(node_id, 1, n));
}

fn emit_intent(n: IntentNode) {
    let node_id = NodeId {
        producer_index: INIT_PRODUCER,
        local_sequence: 0,
    };
    emit_envelope(SemanticEnvelope::new_intent(node_id, 1, n));
}

// ── Boot status (RFC-0.57-007 D3, A1) ──────────────────────────────────────────

/// What the boot knows of itself that a stop must report. **On `init`'s stack, not in a static**: the image's pages are not writable, and a store into
/// `.bss` faults (found by running the tier, not by reading).
struct Ctx {
    /// Set when `semantic-stream` and the presentations have been started. **Only then** can a stop be published; before it there is nobody to tell, and a
    /// send to an endpoint nobody serves would block rather than exit.
    presentations_running: Cell<bool>,
    /// What the store boot decided, as [`Store::code`], or `0` before it did.
    store_seen: Cell<u8>,
}

impl Ctx {
    const fn new() -> Self {
        Ctx {
            presentations_running: Cell::new(false),
            store_seen: Cell::new(0),
        }
    }

    fn store(&self) -> Option<Store> {
        Store::from_code(self.store_seen.get())
    }

    /// Tell a person **why `init` is stopping**, then stop. Every way out after the presentations are running comes through here or through
    /// [`Ctx::stop_at_store`] (RFC-0.57-007 A1): a node that exits and says nothing leaves the display showing its last good word.
    ///
    /// **Publishing cannot prevent the stop, and it can delay it.** An absent *presentation* (proxy-text, proxy-braille) does not hold it up:
    /// `semantic-stream` never waits on one. But the publication is a **blocking call to `semantic-stream`** itself, so if *that* service is dead `init`
    /// waits in the call and never reaches `sys_exit`. The boot is still stopped -- nothing after this point runs, and nothing in `init` goes on -- which is
    /// the property that matters; it is not stopped by an exit. **Every caller prints its reason on the console first** (the sites are `M6: block I/O
    /// error`, the two `BootInfo` lines, `M8: image-set measurement FAILED`, `M8: measurement head stats FAILED`, and `spawn_or`'s
    /// `init: cannot spawn image …`), so a stop that waits here has still said why on the one channel that does not depend on `semantic-stream`.
    fn stop(&self, reason: Reason) -> ! {
        if self.presentations_running.get() {
            let _ = emit_state(boot_status::node(self.store(), Boot::Stopped(reason)));
        }
        sys_exit(1)
    }

    /// The same for a stop at the store: it names the store's own outcome and asks nothing after it.
    fn stop_at_store(&self, store: Store) -> ! {
        self.store_seen.set(store.code());
        let _ = emit_state(boot_status::node(Some(store), Boot::NotAsked));
        sys_exit(1)
    }

    /// `spawn`, for after the presentations are running: a service that cannot be started is a stop, and is published as one.
    fn spawn(&self, img: ImageId, label: &str) -> usize {
        spawn_or(img, label, |_| self.stop(Reason::ServiceNotStarted))
    }
}

/// **Test-only:** ask `bootctl` until it says *failed*, at most [`FAILURE_ASKS`] times with [`FAILURE_YIELDS`] yields between, and return the last answer.
/// Says so on the console when the bound is reached. It waits on the **answer**, not on a clock.
fn wait_for_failed(ep: u32) -> Boot {
    let mut last = ask_bootctl(ep);
    for _ in 0..FAILURE_ASKS {
        if matches!(last, Boot::Answered(r) if r.health == fjell_service_api::boot_state::Health::Failed)
        {
            return last;
        }
        for _ in 0..FAILURE_YIELDS {
            sys_yield();
        }
        last = ask_bootctl(ep);
    }
    sys_debug_writeln(
        "init: bootctl did not say failed within the bound; the display is told what it said last",
    );
    last
}

/// How many times the test-only wait asks, and how long it yields between asks. A count, not a duration: a timeout lengthened until a race goes away is
/// not a fix.
const FAILURE_ASKS: u32 = 200;
const FAILURE_YIELDS: u32 = 500;

/// Ask `bootctl` what the boot is running and what it has decided about this boot's health. **Its answer or none**: a refusal, a failed call or a reply this reader does
/// not understand is [`Boot::NoAnswer`], and nothing is made up in its place.
fn ask_bootctl(ep: u32) -> Boot {
    match sys_ipc_call4(ep, fjell_service_api::tags::BOOT_PENDING_QUERY, [0; 4]) {
        Ok((label, words)) => match fjell_service_api::boot_state::decode(label, words) {
            Some(r) => Boot::Answered(r),
            None => Boot::NoAnswer,
        },
        Err(_) => Boot::NoAnswer,
    }
}

// ── M8 semantic node constructors ──────────────────────────────────────────────
//
// What `init` publishes about the measurement chain and the attestation record: each reports a result that was produced (the chain's head statistics, an
// attestation record `attestd` generated and verified). The status nodes that reported results nothing produced were removed with RFC-0.57-007 D2.

fn emit_measurement_status(seq: u64, dropped: u64) {
    let mut n = StateNode {
        kind: StateKind::MeasurementStatus,
        title: TextToken::new("Measurement status"),
        summary: TextToken::new("measurement chain active"),
        status: Status::Ok,
        facts: FixedVec::new(),
    };
    let _ = n.facts.push(StateFact {
        key: TextToken::new("measurement.seq"),
        value: FactValue::U64(seq),
        importance: Importance::Normal,
    });
    let _ = n.facts.push(StateFact {
        key: TextToken::new("measurement.dropped"),
        value: FactValue::U64(dropped),
        importance: Importance::Normal,
    });
    emit_state(n);
}

fn emit_attestation_status() {
    // What `attestd` answered, and nothing it did not: `GENERATED`, then `VERIFY_OK`. The reply carries no profile and no signature scheme, so
    // none is stated here (they were literals written in this file, E-180). The words are `fjell_init::attestation`'s: the check is real, and shows that
    // the record was not damaged -- not who made it (the key is public; ADR-0.57-002, RFC-0.57-002 criterion 25).
    let n = StateNode {
        kind: StateKind::AttestationStatus,
        title: TextToken::new("Attestation status"),
        summary: TextToken::new(fjell_init::attestation::DISPLAY_SUMMARY),
        status: Status::Ok,
        facts: FixedVec::new(),
    };
    emit_state(n);
}

/// RFC-0.34-001 D11: a presentation that dies mid-run, as a committed tier.
///
/// Starts `svc-presentation-fault` — which registers with the stream by asking,
/// is woken when there is something to show, takes its first message and
/// faults — lets it register, then publishes `PUBLISH_COUNT` real envelopes and
/// says how many the stream **answered**. Every one is a call that returns only
/// if the stream is not stuck behind the dead presentation: that is exactly what
/// E-058 used to prevent (`init` stopped at its next publish). The stream's own
/// output says the presentation stopped asking, and the two live presentations
/// keep rendering what is published after it died.
fn presentation_fault_test(ctx: &Ctx) {
    const PUBLISH_COUNT: u32 = 12;
    sys_debug_writeln("init: presentation-fault trigger received; spawning svc-presentation-fault");
    let _ = ctx.spawn(ImageId::SVC_PRESENTATION_FAULT, "");
    // Let it run far enough to ask and park. (If it has not, nothing is queued
    // for it -- it is dormant until it asks -- and it never faults: the tier
    // then fails on its missing markers instead of passing by accident.)
    for _ in 0..8 {
        sys_yield();
    }
    let mut answered = 0u32;
    for _ in 0..PUBLISH_COUNT {
        let n = StateNode {
            kind: StateKind::ServiceStatus,
            title: TextToken::new("presentation fault test"),
            summary: TextToken::new(""),
            status: Status::Ok,
            facts: FixedVec::new(),
        };
        if emit_state(n) {
            answered += 1;
        }
    }
    sys_debug_write("init: presentation-fault test: ");
    sys_debug_write(if answered == PUBLISH_COUNT {
        "all 12"
    } else {
        "NOT all 12"
    });
    sys_debug_writeln(" envelopes published and answered");
}

/// RFC-0.34-004 D5/R6: a presentation that claims rights it does not hold,
/// as a committed tier rather than a scratch edit.
///
/// Publishes a dedicated test intent — action 1 requires `MMIO_MAP` — so this
/// test does not depend on which intent another publisher last sent (by the
/// time this trigger fires, `semantic-stream`'s `last_intent` may already
/// hold a later, more permissive one). Then starts `svc-presentation-liar` —
/// installed with no dispatch capability at all — which immediately calls
/// `DISPATCH_ACTION` for that action, claiming every right there is. The
/// claim is never read: the stream's policy for this presentation's row is
/// `0`, derived from what the kernel actually installed for it, never from
/// anything it sends (RFC-0.34-004 D1/§A, closes E-059).
fn presentation_liar_test(ctx: &Ctx) {
    sys_debug_writeln(
        "init: presentation-liar trigger received; publishing a test intent and spawning svc-presentation-liar",
    );
    let mut n = IntentNode {
        kind: IntentKind::ActionRequest,
        severity: Severity::Normal,
        title: TextToken::new("presentation-liar test intent"),
        description: TextToken::new(""),
        consequences: FixedVec::new(),
        actions: FixedVec::new(),
        expires_at_tick: None,
    };
    let _ = n.actions.push(ActionSpec {
        action_id: ActionId(1),
        label: TextToken::new("test action requiring MMIO_MAP"),
        kind: ActionKind::Inspect,
        required_capability: Some(CapabilityRequirement {
            resource_class: BoundedText::from_str("demo"),
            resource_name: ResourceName::new("liar-mmio"),
            rights: fjell_cap::CapRights::MMIO_MAP.0 as u32,
        }),
        reversibility: Reversibility::Reversible,
        confirmation: ConfirmationPolicy::None,
    });
    emit_intent(n);
    let _ = ctx.spawn(ImageId::SVC_PRESENTATION_LIAR, "");
    // Let it run far enough to make its one call and print the outcome.
    for _ in 0..8 {
        sys_yield();
    }
}

/// Read the `BootInfo` the kernel put at `ptr` (the `a1` register at entry).
///
/// RFC-0.38-001 R2: the kernel writes a read-only page of `BootInfo::WIRE_BYTES`
/// bytes into this address space and passes its address in `a1`. `None` for a
/// null pointer, a short record, or a version older than this build requires —
/// the caller must not invent a record in its place.
fn read_boot_info(ptr: usize) -> Option<fjell_abi::boot::BootInfo> {
    if ptr == 0 {
        return None;
    }
    let mut raw = [0u8; fjell_abi::boot::BootInfo::WIRE_BYTES];
    // SAFETY: category=raw-pointer-deref the kernel maps exactly one read-only user page at this address (a1) holding the record before init runs; WIRE_BYTES is far smaller than the page.
    unsafe {
        core::ptr::copy_nonoverlapping(ptr as *const u8, raw.as_mut_ptr(), raw.len());
    }
    fjell_abi::boot::BootInfo::from_bytes(&raw).ok()
}

fn spawn(img: ImageId, label: &str) -> usize {
    spawn_or(img, label, |_| sys_exit(1))
}

/// Spawn `img`; if it cannot be, say which image and which limit, then call `failed`, which does not return.
fn spawn_or(img: ImageId, label: &str, failed: impl FnOnce(ImageId) -> !) -> usize {
    match sys_task_spawn(INIT_SLOT_TASK_CREATE, img) {
        Ok(h) => {
            let _ = sys_task_start(INIT_SLOT_TASK_CONTROL, h, 0, 0);
            if !label.is_empty() {
                sys_debug_writeln(label);
            }
            h
        }
        Err(e) => {
            // RFC-0.34-002 D1: a person reading this line must learn WHICH image
            // could not be spawned and WHICH limit was hit. The old line,
            // `init: spawn error`, was the whole diagnosis when a 32-entry task
            // table overflowed, and named neither. The line is built from several
            // writes but reaches the console as one: the kernel buffers a task's
            // bytes until the newline.
            sys_debug_write("init: cannot spawn image ");
            debug_dec(img.0 as u32);
            sys_debug_write(": ");
            // RFC-0.51-001 D12: the sentence lives in `fjell_abi::spawn` (one tested function, every limit its own words) -- a hand-written
            // `match` here sent the new `TaskQuotaExceeded` into `_` and said nothing.
            sys_debug_write(fjell_abi::spawn::spawn_refusal_reason(e));
            sys_debug_write(" (error ");
            debug_dec((-(e as isize)) as u32);
            sys_debug_writeln(")");
            failed(img)
        }
    }
}

/// Write `n` in decimal to the console (no allocation, no formatting machinery).
fn debug_dec(mut n: u32) {
    let mut digits = [0u8; 10];
    let mut i = digits.len();
    loop {
        i -= 1;
        digits[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    for &d in &digits[i..] {
        sys_debug_write_byte(d);
    }
}

// ── Main ──────────────────────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main(_a0: usize, boot_info_va: usize) -> ! {
    // `a0`/`a1` are the registers the kernel sets at init's entry (`_start` is
    // `la sp, __stack_top; tail service_main`, so they arrive untouched): `a1`
    // is the address of the `BootInfo` page (RFC-0.38-001 R2). No other
    // service's `service_main` takes arguments; init's does because it is the
    // only task the kernel hands a record to.
    let ctx = Ctx::new();
    // ── M4 ───────────────────────────────────────────────────────────────────
    spawn(ImageId::CONFIGD, "M4: configd started");
    spawn(ImageId::CAP_BROKER, "M4: cap-broker started");
    // RFC 040: send BOOTSTRAP_COMPLETE to cap-broker on slot 1 (endpoint 5).
    // Yield twice first so cap-broker enters its recv loop.
    sys_yield();
    sys_yield();
    // RFC-0.57-008 R3: the line is a person's evidence that the boundary is up, so it is printed on the broker's own word that it is, and not
    // because a call returned. Anything else -- a refusal, an answer that is not that one, no answer -- is said, and the boot goes on as it did.
    if fjell_init::broker::broker_confirms_enforcing(sys_ipc_call_words(
        1,
        fjell_service_api::tags::BOOTSTRAP_COMPLETE,
        0,
        0,
        0,
    )) {
        sys_debug_writeln("M4: cap-broker Enforcing");
    } else {
        sys_debug_writeln("M4: cap-broker did NOT confirm Enforcing");
    }
    spawn(ImageId::AUDITD, "M4: auditd started");
    spawn(ImageId::SERVICE_MANAGER, "M4: service-manager started");
    spawn(ImageId::SAMPLE_SERVICE, "M4: sample service started");
    spawn(ImageId::NEG_TEST, "v0.2: neg-test service started");
    // (`M4: core.target ready` stood here: printed after the spawns above and before nothing was asked of them. RFC-0.57-002 Amendment 8, criterion 28.)

    // ── M5 ───────────────────────────────────────────────────────────────────
    spawn(ImageId::SEMANTIC_STREAM, "M5: semantic-stream started");
    // RFC-0.34-001: the second presentation, asking the stream like the first.
    spawn(ImageId::PROXY_BRAILLE, "M5: proxy-braille started");
    // RFC-0.34-001 D8's demonstration needs a presentation that is *absent*, in
    // the shipped image, from boot. The switch is the machine's configuration:
    // a virtio balloon device, which only the `semantic-absent` profile adds
    // (`fjell_service_api::machine`). It is a test affordance, disclosed in
    // `v1-limitations.md` beside D10's console byte and D15's `Reboot`
    // capability, and its only power is to *not start* a presentation.
    if fjell_service_api::machine::has_virtio_device(
        CapHandle::new(34, 0),
        fjell_service_api::machine::virtio_device::BALLOON,
    ) {
        sys_debug_writeln("init: presentation-absent test configuration; proxy-text not started");
    } else {
        spawn(ImageId::PROXY_TEXT, "M5: proxy-text started");
    }
    // RFC-0.26-004 (closes E-020/E-021): this used to block here on
    // `wait_ready_exact(6/7, ...)`, receiving on the same endpoint objects
    // (7, 8) that `semantic-stream`/`proxy-text` themselves receive real
    // protocol traffic on. Two receivers on one queue, arbitrated by
    // nothing: whichever task called `recv` first took the next message,
    // and a mismatched *call* (as opposed to a one-way send) was silently
    // dropped without a reply, blocking its caller forever — confirmed
    // live, this is what made `sample-service`'s own emission hang.
    //
    // Removed rather than patched: `init`'s own `emit_envelope` (used
    // throughout M7/M8) is already a blocking `ipc_call` to slot 6 — if
    // `semantic-stream` is not yet in its receive loop, the call simply
    // queues and blocks until it is (`SendResult::Queued`), which is a
    // real wait, not an assumption. The two prints below no longer gate on
    // anything; they never needed to — nothing downstream depends on their
    // exact timing relative to `semantic-stream`/`proxy-text` starting.
    //
    // Invariant established: a service's endpoint has exactly one
    // receiver. `init` retains slot 6 (object 7) only for `CALL` — it no
    // longer holds any right to receive there — and no longer holds any
    // capability to object 8 (proxy-text) at all, having never needed one
    // beyond this removed wait. See `crates/fjell-kernel/src/main.rs`'s
    // init-CSpace bootstrap section.
    ctx.presentations_running.set(true);
    // (`M5: semantic policy loaded` and `M5: semantic operations ready` stood here, printed by `init` after it had spawned the stream and asked it
    // nothing -- Amendment 8, criterion 28. `semantic-stream` prints one line when it starts, and what it does is shown by what it dispatches.)

    // ── M6: device / virtio / storaged / bootctl / upgraded ──────────────────
    ctx.spawn(ImageId::DEVMGR, "");
    // (`M6: virtio-mmio blk discovered` stood here, with `sys_platform_info_get().unwrap_or(0x1000_1000)`: non-zero by its own default, so it was printed
    // whatever the call said. `storaged` scans for the device and says what it found. Amendment 8, criterion 28.)

    // RFC 019: storaged is now a real IPC service owning virtio-blk.
    ctx.spawn(ImageId::DRIVER_VIRTIO_BLK, "");
    ctx.spawn(ImageId::STORAGED, "");
    // RFC-0.28-001: relayed via service-manager, not received directly on
    // storaged's own endpoint (slot 2) any more.
    wait_relay_exact(storaged_proto::READY);
    // RFC-0.34-002 D5 / E-063: `M6: storaged ready` is printed by `storaged`, once,
    // when it becomes ready. `init` used to print it again here, after its relay wait
    // returned, so every serial log carried two of the same marker. Removed — not
    // renamed: the wait returning is not an event a person needs to read, and a line
    // that means two things is what made the marker ambiguous.
    use fjell_cap::CapHandle;
    let storaged_ep = CapHandle::new(2, 0); // slot 2 = storaged private endpoint (ep id=1)

    // RFC 019: virtio I/O is now handled by storaged, reached through `IpcStoraged`.
    // RFC-0.54-001 D6 (E-150): **no rehearsal write.** A 512-byte ramp used to be written to LBA 193 -- the log's first sector -- to find out
    // whether writes work; every real write below checks its own status, and the ramp destroyed whatever record was there. `M6: block write ok`
    // now follows the first real write, so it means *a real write succeeded*.

    // RFC-0.54-001 (E-149): **the store is read before any of it is written**, and formatted only if what was read permits it. The
    // decision, the order of the writes and what each outcome says are `fjell_init::store_boot`'s, where host tests run them.
    let outcome = store_boot::boot_store(&mut IpcStoraged(storaged_ep.0), &mut Console);
    let store = Store::from_outcome(&outcome);
    ctx.store_seen.set(store.code());
    match outcome {
        Outcome::Formatted | Outcome::Kept(_) => {}
        Outcome::Refused => {
            // D1 (the owner's ruling): refuse and halt. The report and the refusal line are already out. **The display is told first** (RFC-0.57-007 A1): it
            // would otherwise show the last good word of a node that has stopped. An absent presentation cannot keep the halt from happening; the call is a
            // blocking one into `semantic-stream`, so a dead `semantic-stream` would hold `init` here -- which is a halt as well (see `Ctx::stop`). Then block on `init`'s relay endpoint rather than exit (D11): the kernel would report a deliberate refusal as an unclean
            // exit, and exiting revokes the leases `init` holds. Only if that receive itself fails does `init` exit -- which then *is* unclean -- rather than
            // spin (R16).
            let _ = emit_state(boot_status::node(Some(store), Boot::NotAsked));
            let _ = store_boot::halt(|| {
                fjell_syscall::sys_ipc_recv_msg(fjell_service_api::ready::INIT_RELAY_RECV_SLOT)
            });
            sys_debug_writeln("M6: the refusal halt's receive failed; init exits");
            sys_exit(1);
        }
        Outcome::WriteFailed => {
            sys_debug_writeln("M6: block I/O error");
            ctx.stop_at_store(store);
        }
    }

    ctx.spawn(ImageId::BOOTCTL, "");
    // RFC-0.55-001 (E-157): **the boot-control region is read before any of it is written**, and written only if neither mirror holds
    // anything to keep. The reading, the writing and what each outcome says are `fjell_init::boot_control`'s, where host tests run them.
    let found = boot_control::boot_control(&mut IpcStoraged(storaged_ep.0), &mut Console);
    // RFC-0.55-001 R7: `bootctl` decides with what was found here, or with nothing. It is called before anything else can have
    // reason to: until it accepts this it gives no A/B answer.
    let Some(handover) = boot_control::handover(&found) else {
        sys_debug_writeln("M6: block I/O error");
        ctx.stop(Reason::BootControlIo);
    };
    let bootctl_ep = CapHandle::new(fjell_abi::service::INIT_BOOTCTL_CALL_SLOT as u16, 0);
    let accepted = boot_control::tell(
        |tag, words| sys_ipc_call4(bootctl_ep.0, tag, words).ok().map(|(r, _)| r),
        &handover,
    );
    if !accepted {
        // The boot goes on, as with no usable mirror (A1-6): `bootctl`, not told, refuses its answers.
        sys_debug_writeln("M6: boot-control: bootctl did NOT accept what the boot found");
    }
    // RFC-0.57-007 D3, A3: the display's account of the boot. The store is what the store boot decided; the slot and **this boot's health verdict** are what
    // `bootctl` answers now -- asked, not read back from what was handed over, which `bootctl` goes on to change. The verdict is not the slot's `confirmed`
    // bit (true from a new block's birth). Before the health decision the honest answer is *not decided*; the end of this function asks again.
    let boot_said = ask_bootctl(bootctl_ep.0);
    let _ = emit_state(boot_status::node(Some(store), boot_said));

    ctx.spawn(ImageId::UPGRADED, "");
    // RFC-0.33-001 D11: "M6: boot confirmation simulated" removed — bootctl
    // now confirms for real (BOOT_HEALTH_OK/D9), printed once per boot in
    // every tier ("bootctl: health passed; active slot confirmed"). Two
    // sources for one fact, one of them always claiming success, is how a
    // confirm path stops being evidence.
    ctx.spawn(ImageId::POWERD, "");
    // D9 (RFC-0.57-007), Amendment 8 criterion 28: this line marks how far the boot got -- the store was read (or formatted, after it was read) and `bootctl`
    // was told what the boot found -- and says that and nothing more. It used to say *persistent store and upgrade foundation ready*: no upgrade foundation
    // exists. If `bootctl` did not accept, it does not say that it did (`fjell_init::boot_control::reached`).
    sys_debug_writeln(boot_control::reached(accepted));

    // ═══════════════════════════════════════════════════════════════════════
    //  M7: verifyd, rootfsd, snapshotd started (stubs: nothing is verified, snapshotted or rolled back)
    // ═══════════════════════════════════════════════════════════════════════

    ctx.spawn(ImageId::VERIFYD, "M7: verifyd started");
    ctx.spawn(ImageId::ROOTFSD, "M7: rootfsd started");
    ctx.spawn(ImageId::SNAPSHOTD, "M7: snapshotd started");

    // RFC-0.57-007 D1/D2/D5 (closes E-180): everything that stood here -- the boot evidence, three manifests that `verify_dev` compared with a constant,
    // an immutable rootfs, two snapshots, a staged slot B, a confirmation after health, and the rejection of an invalid signature -- was written in this
    // file, and the display said it as fact on every boot. The rule that rejects an invalid signature is held by a host test
    // (`fjell-verify-format`: `an_invalid_signature_is_not_verified`), not by a boot.

    // RFC-0.33-001 D11: "M7: health failure rollback simulated" and "M7:
    // rollback selected as expected" removed — both were printed
    // unconditionally (`let health_fail = true`), claiming a rollback that
    // never happened, on every single boot. bootctl decides this for real
    // now (D9); rfcs/../tests/qemu/profiles/health-fail.toml demonstrates
    // the health-failure path it decides — and reports what it actually
    // does, which is not always a rollback (see that profile's own
    // comment).

    // D9: `TEST:M7:PASS` marks how far the boot got and nothing else. It is waited for by many tiers.
    sys_debug_writeln("TEST:M7:PASS");

    // ──────────────────────────────────────────────────────────────────────
    // M8: Local Evidence / Attestation / Recovery Plane
    // ──────────────────────────────────────────────────────────────────────

    // v0.7: Distributed Sync (`syncd` does nothing yet).
    ctx.spawn(ImageId::SYNCD, "v0.7: syncd started");

    // v0.4: Networking Plane (`netd` does nothing yet).
    ctx.spawn(
        ImageId::DRIVER_VIRTIO_NET,
        "v0.4: virtio-net driver started",
    );
    ctx.spawn(ImageId::NETD, "v0.4: netd started");
    ctx.spawn(
        ImageId::SECURE_TRANSPORTD,
        "v0.4: secure-transportd started",
    );
    ctx.spawn(ImageId::DIAGNOSTICSD, "v0.4: diagnosticsd started");

    // v0.8: Fleet Operations Plane (RFC-0.37-001, closes E-078/E-081). The
    // node-side endpoint of the conversation RFC-v0.8-004 specifies; asks
    // `diagnosticsd` for a bundle only on the console byte `D` (below).
    ctx.spawn(ImageId::FLEETD, "v0.8: fleetd started");

    // Start M8 services.
    ctx.spawn(ImageId::MEASUREDD, "M8: measuredd started");
    ctx.spawn(ImageId::ATTESTD, "M8: attestd started");
    ctx.spawn(ImageId::RECOVERYD, "M8: recoveryd started");

    // RFC-v0.23-002: these are CSpace slot numbers in init's own CSpace,
    // not endpoint IDs — sys_ipc_recv/ipc_call index by slot. The kernel
    // installs measuredd/attestd/recoveryd (endpoint ids 2,3,4) into
    // init's CSpace at slots 3,4,5 respectively (crates/fjell-kernel/src/
    // main.rs, init-CSpace section). Passing the endpoint ids themselves
    // (2,3,4) here silently pointed at the wrong slots (storaged's slot
    // and unallocated ones), so this section never actually ran.
    let measuredd_ep = 3usize;
    let attestd_ep = 4u32;

    // RFC-0.28-001: relayed via service-manager, not received directly on
    // each service's own private endpoint any more — this single call
    // blocks until all three have reported, in whatever order they
    // arrive (unchanged from before: nothing here ever depended on a
    // specific order among the three).
    wait_relay_all_m8_ready();

    // 1. Record the measurement of the service images the kernel embeds.
    //
    // RFC-0.38-001 R2: the digest is the kernel's (`BootInfo`), computed from the
    // bytes of every embedded image — not a literal. If there is no usable
    // `BootInfo`, nothing is recorded in its place: a chain that quietly held
    // a made-up first measurement is the defect (E-086) this replaces, so the
    // boot stops, loudly.
    let Some(boot_info) = read_boot_info(boot_info_va) else {
        sys_debug_writeln(
            "init: BootInfo missing or malformed; refusing to record a boot measurement",
        );
        ctx.stop(Reason::BootInfoMissing);
    };
    if boot_info.image_set_count == 0 {
        sys_debug_writeln(
            "init: BootInfo covers no service images; refusing to record a boot measurement",
        );
        ctx.stop(Reason::BootInfoMissing);
    }
    {
        match sys_ipc_call4(
            measuredd_ep as u32,
            measuredd_proto::APPEND_IMAGE_SET,
            measuredd_proto::digest_to_words(&boot_info.image_set_digest),
        ) {
            Ok((label, _)) if label == measuredd_proto::APPEND_OK => {}
            _ => {
                sys_debug_writeln("M8: image-set measurement FAILED");
                ctx.stop(Reason::MeasurementNotRecorded);
            }
        }
        sys_debug_writeln(fjell_init::attestation::IMAGE_SET_RECORDED);
    }

    // RFC-0.57-007 A2 (closes E-095): three more events were appended here -- release, rootfs and policy bundle "verified" -- each with the literal `0xAB` as
    // its digest. Nothing verified any of them. The chain holds the one event that was measured, and `measuredd` refuses those kinds from `init`.

    // RFC-0.57-007 D5: the freshness checks that ran here were run on records `init` made up (`release-m8-dev`, `release-stale-00`); they tested library code.
    // `fjell-recovery-format`'s host tests hold the same cases (`valid_freshness`, `expired_rejected`, `generation_rollback_rejected`).

    // Ask measuredd where its chain stands (RFC-0.38-001 ruling 6). These were
    // the literals `4` and `0` -- true only because there happened to be four
    // appends -- and are now what the chain reports.
    let (meas_seq, meas_dropped): (u64, u64) =
        match sys_ipc_call4(measuredd_ep as u32, measuredd_proto::GET_HEAD_STATS, [0; 4]) {
            Ok((label, w)) if label == measuredd_proto::HEAD_STATS_REPLY => {
                (w[0] as u64, w[1] as u64)
            }
            _ => {
                sys_debug_writeln("M8: measurement head stats FAILED");
                ctx.stop(Reason::MeasurementNotRecorded);
            }
        };
    sys_debug_writeln("M8: measurement chain ready");
    emit_measurement_status(meas_seq, meas_dropped);

    // 5. Generate local attestation record.
    let mut attestation_checked = false;
    {
        let r = ipc_call(
            attestd_ep,
            attestd_proto::GENERATE,
            // RFC-0.40-001: no word. `attestd` reads the chain itself and refuses a
            // non-zero one; the sequence used to be passed here and never read.
            [0; 4],
        );
        let generated = r == Some(attestd_proto::GENERATED);
        if generated {
            sys_debug_writeln(
                "M8: attestation record generated and signed with the development key",
            );
        } else {
            sys_debug_writeln("M8: attestation FAILED: attestd did not say that it made a record");
            // Non-fatal: the boot goes on, and does not say that M8 was reached (below).
        }
        // Check the latest record. **Whatever `attestd` answers is said**: a check that nobody reported on, or one that failed, used to print nothing at all.
        let vr = ipc_call(attestd_ep, attestd_proto::VERIFY_LATEST, [0; 4]);
        if vr == Some(attestd_proto::VERIFY_OK) {
            sys_debug_writeln(fjell_init::attestation::CONSOLE_CHECKED);
            emit_attestation_status();
            attestation_checked = generated;
        } else {
            sys_debug_writeln(fjell_init::attestation::CONSOLE_NOT_CHECKED);
        }
    }

    // RFC-0.57-007 D2/D4: `init` no longer asks `recoveryd` for anything, and publishes no recovery status, no recovery action, no rollback and no
    // stale bundle. Each was a literal (E-180).

    // RFC-0.57-002 Amendment 8 (E-198, criterion 26): `TEST:M8:PASS` is `init`'s alone (the kernel printed it when `upgraded` exited, before `measuredd`,
    // `attestd` or `recoveryd` had been started) and is printed where M8's evidence has been gathered: the image-set measurement is in the chain and
    // was read back above (a failure of either stops the boot), and `attestd` made a record and said that it checks out. When it did not, the boot goes on
    // as it did, and says so instead of printing a marker that a tier would take for M8.
    if attestation_checked {
        sys_debug_writeln("TEST:M8:PASS");
    } else {
        sys_debug_writeln(fjell_init::attestation::M8_NOT_REACHED);
    }

    // ── RFC-0.25-001: External Interrupt Plane — first console input path ────
    //
    // driver-uart runs its own IRQ-wait loop indefinitely (like
    // driver-virtio-net); init does not wait for it to exit. Instead init
    // polls its uart-rx endpoint (slot 8, ep id=9) non-blockingly: most QEMU
    // profiles never type anything, and a blocking recv here would hang
    // every one of them until timeout. The poll budget below is generous
    // enough for a byte injected right after "driver-uart: ready" to arrive,
    // but bounded so profiles with nothing typed fall through quickly.
    ctx.spawn(ImageId::DRIVER_UART, "v0.25: uart driver started");
    let mut failure_waited_for: Option<Boot> = None;
    {
        use fjell_cap::CapHandle;
        const UART_RX_EP: CapHandle = CapHandle(8);
        const POLL_BUDGET: u32 = 20_000;
        // RFC-0.33-001 D10: this byte's only power is "spawn the fault
        // service" -- never "reset". Whether the machine resets is
        // bootctl's own conclusion from the health report that follows
        // (D9), not something a console byte can request directly, or this
        // demonstration would be testing the console rather than the
        // system's decision (the mid-line ruling's D10 constraint).
        const HEALTH_FAIL_TRIGGER: u8 = b'F';
        // RFC-0.33-001 D17: this byte's only power is to ask `neg-test` to run
        // its reboot scenario, over an endpoint that is `neg-test`'s alone.
        // `neg-test` still makes the capability check. Unlike the entropy
        // device that used to arm this scenario, the byte does not survive the
        // reset it causes: injected once, by an external agent, absent on the
        // next boot.
        const RESET_TRIGGER: u8 = b'R';
        // RFC-0.34-001 D11: this byte's only power is to start a test-only
        // presentation that faults on its first message, and then to publish
        // envelopes and say how many were answered. Injected once, by an external
        // agent, absent on the next boot.
        const PRESENTATION_FAULT_TRIGGER: u8 = b'P';
        // RFC-0.34-004 D5/R6: this byte's only power is to start a test-only
        // presentation that claims rights it does not hold and report
        // whether the claim was believed. Injected once, by an external
        // agent, absent on the next boot.
        const PRESENTATION_LIAR_TRIGGER: u8 = b'L';
        // RFC-0.37-001 R3/R6: this byte's only power is to ask `fleetd` to
        // run its one scenario (ask `diagnosticsd` for a bundle), over an
        // endpoint that is `fleetd`'s alone. `fleetd` still does the
        // asking itself. Injected once, by an external agent; `fleetd`
        // keeps listening for it on every subsequent boot (unlike `R`,
        // this trigger does not cause a reset).
        const REMOTE_DIAG_TRIGGER: u8 = b'D';
        // RFC-0.39-004 R4: this byte's only power is to ask `neg-test` to revoke a
        // DMA region and read through the revoked address, over the endpoint that
        // is `neg-test`'s alone. `neg-test` takes the fault itself. Injected once,
        // by the `dma` profile only.
        const DMA_REVOKED_READ_TRIGGER: u8 = b'V';
        // RFC-0.49-001: asks `neg-test` to run the task-lifecycle scenario (destroy, reuse, exhaust-and-refill).
        const TASK_LIFECYCLE_TRIGGER: u8 = b'K';
        // RFC-0.49-002: asks `neg-test` to map a device page, unmap it, and read through the old address (which faults).
        const MMIO_UNMAPPED_READ_TRIGGER: u8 = b'M';
        let mut received = false;
        // RFC-0.38-003 R3: bytes delivered so far, printed as an ordinal so a
        // profile can assert the bytes AND their order. The line keeps its old
        // text as a prefix (`...delivered over IPC`), so existing markers match.
        let mut delivered: u32 = 0;
        for _ in 0..POLL_BUDGET {
            match sys_ipc_try_recv(UART_RX_EP) {
                // The byte is word 0 of a `UART_BYTE` message; any other label on this endpoint is not a byte and is ignored.
                Ok((fjell_service_api::tags::UART_BYTE, [byte, ..])) => {
                    delivered += 1;
                    sys_debug_write("v0.25: uart byte='");
                    sys_debug_write_byte(byte as u8);
                    sys_debug_write("' delivered over IPC (#");
                    debug_dec(delivered);
                    sys_debug_writeln(")");
                    received = true;
                    if byte as u8 == RESET_TRIGGER {
                        sys_debug_writeln(
                            "init: reset trigger received; asking neg-test to run its reboot scenario",
                        );
                        let _ = fjell_syscall::sys_ipc_send(
                            fjell_abi::service::INIT_NEG_TEST_SEND_SLOT,
                            fjell_service_api::neg_test::RUN_REBOOT,
                        );
                    }
                    if byte as u8 == PRESENTATION_FAULT_TRIGGER {
                        presentation_fault_test(&ctx);
                    }
                    if byte as u8 == PRESENTATION_LIAR_TRIGGER {
                        presentation_liar_test(&ctx);
                    }
                    if byte as u8 == HEALTH_FAIL_TRIGGER {
                        sys_debug_writeln("init: health-fail trigger received; spawning svc-fault");
                        let handle = ctx.spawn(ImageId::SVC_FAULT, "");
                        // service-manager alone decides what a fault here
                        // means (D9); this only tells it the task exists and
                        // is required. SERVICE_READY_SEND_SLOT already
                        // points at service-manager's endpoint -- installed
                        // for every service, including init, though init
                        // sends a different tag over it than SERVICE_READY.
                        let _ = sys_ipc_send_words(
                            fjell_abi::service::SERVICE_READY_SEND_SLOT,
                            fjell_service_api::tags::SM_REGISTER_REQUIRED,
                            ImageId::SVC_FAULT.0 as usize,
                            handle,
                        );
                        sys_debug_writeln("init: svc-fault spawned and registered as required");
                        // Test-only (A4): this branch exists to show a failed health check, so it asks `bootctl` until the answer says *failed*, within a bound,
                        // before `init` goes on to ask once more and publish. Without it the order was a race: `init` asked a few lines after the failure.
                        // A timeout is not lengthened to hide the race; the bound is a count of asks, and reaching it is said.
                        failure_waited_for = Some(wait_for_failed(bootctl_ep.0));
                    }
                    if byte as u8 == DMA_REVOKED_READ_TRIGGER {
                        sys_debug_writeln(
                            "init: dma-revoked-read trigger received; asking neg-test to run its scenario",
                        );
                        let _ = fjell_syscall::sys_ipc_send(
                            fjell_abi::service::INIT_NEG_TEST_SEND_SLOT,
                            fjell_service_api::neg_test::RUN_DMA_REVOKED_READ,
                        );
                    }
                    if byte as u8 == TASK_LIFECYCLE_TRIGGER {
                        sys_debug_writeln(
                            "init: task-lifecycle trigger received; asking neg-test to run its scenario",
                        );
                        let _ = fjell_syscall::sys_ipc_send(
                            fjell_abi::service::INIT_NEG_TEST_SEND_SLOT,
                            fjell_service_api::neg_test::RUN_TASK_LIFECYCLE,
                        );
                    }
                    if byte as u8 == MMIO_UNMAPPED_READ_TRIGGER {
                        sys_debug_writeln(
                            "init: mmio-unmapped-read trigger received; asking neg-test to run its scenario",
                        );
                        let _ = fjell_syscall::sys_ipc_send(
                            fjell_abi::service::INIT_NEG_TEST_SEND_SLOT,
                            fjell_service_api::neg_test::RUN_MMIO_UNMAPPED_READ,
                        );
                    }
                    if byte as u8 == REMOTE_DIAG_TRIGGER {
                        sys_debug_writeln(
                            "init: remote-diag trigger received; asking fleetd to run its scenario",
                        );
                        let _ = fjell_syscall::sys_ipc_send(
                            fjell_abi::service::INIT_FLEETD_SEND_SLOT,
                            fjell_service_api::fleetd::RUN_REMOTE_DIAG,
                        );
                    }
                    // RFC-0.38-003 R3: a trigger byte starts one scenario and ends the
                    // console window, exactly as before. Any other byte leaves the window
                    // open, so the next one is delivered too: with the window closed
                    // after the first byte there is no receiver for a second, and
                    // `driver-uart` would block in its send for good (E-089's other half).
                    if matches!(
                        byte as u8,
                        RESET_TRIGGER
                            | PRESENTATION_FAULT_TRIGGER
                            | PRESENTATION_LIAR_TRIGGER
                            | HEALTH_FAIL_TRIGGER
                            | REMOTE_DIAG_TRIGGER
                            | DMA_REVOKED_READ_TRIGGER
                            | TASK_LIFECYCLE_TRIGGER
                            | MMIO_UNMAPPED_READ_TRIGGER
                    ) {
                        break;
                    }
                }
                // Not a console byte: this endpoint carries none other, and nothing is made of it.
                Ok(_) => {}
                Err(_) => sys_yield(),
            }
        }
        if !received {
            sys_debug_writeln("v0.25: no uart byte received (informational; nothing typed)");
        }
    }

    // RFC-0.57-007 D3, A4: the health decision may have come after the display said *not decided*. Ask again; **say something only if the verdict changed**:
    // the event, **then *Boot status* again**, so the last state shown is the current one. If it is still undecided, what was shown remains true.
    let now = failure_waited_for.unwrap_or_else(|| ask_bootctl(bootctl_ep.0));
    if let Some(event) = boot_status::decided(boot_said, now) {
        emit_event(event);
        let _ = emit_state(boot_status::node(Some(store), now));
    }
    // A4: `init` exits next, and nothing tells the display about a failure after that. The last event of every completed boot says so.
    emit_event(boot_status::report_complete());

    sys_exit(0)
}
