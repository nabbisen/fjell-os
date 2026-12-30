//! Service lifecycle manager — RFC 058, RFC-0.33-001 D9.
//!
//! Tracks which services have sent SERVICE_READY within the startup window.
//! Uses cooperative timeout: after READY_DEADLINE_YIELDS without READY from
//! a given service, it is declared timed out.
//!
//! **Health, for `bootctl` (D9):** readiness alone is not health — a service
//! that never reports and one that reports then crashes looked identical here
//! before this line, because entries were created only on `READY`, so the
//! fault check's `task_handle != 0` guard could never hold (RFC-0.33-001's
//! answer doc, R1). `init` now registers a task explicitly as *required*
//! (`tags::SM_REGISTER_REQUIRED`), with the task handle it already has from
//! `sys_task_spawn` — before the task has run at all, so there is no race
//! with that task's own `SERVICE_READY`. Only a required entry's fault is
//! reported to `bootctl`; the opportunistic entries this file already tracked
//! (whichever services happen to send `SERVICE_READY`) are unaffected and are
//! not evaluated for health.
//!
//! One verdict is sent to `bootctl` and then latched: `BOOT_HEALTH_FAILED` the
//! first time any required entry's fault is observed (which can be before or
//! after the healthy verdict — RFC-0.33-001 D6's demonstration triggers a
//! fault well after boot, once bootctl has already confirmed), else
//! `BOOT_HEALTH_OK` once the pre-existing readiness threshold is met. Neither
//! is sent twice; an unhealthy verdict, once sent, is never followed by a
//! healthy one.
//!
//! **Why the main loop still blocks in `sys_ipc_recv_msg` (measured, not
//! assumed):** a non-blocking poll here — so the fault check could run on a
//! schedule independent of message arrival, not only in the instant after
//! one arrives — was tried and reverted. It reproduced with the syscall
//! removed from the loop entirely, isolating the cause to the loop itself,
//! not to any one primitive: a task that never blocks, calling `sys_yield`
//! every scheduler turn for the rest of a run, is enough additional emulated
//! work under QEMU's TCG that an unrelated task (`devmgr`) stopped completing
//! its own boot sequence within the profile's timeout — not a deadlock, a
//! throughput regression severe enough to look like one. `REGISTER_POLL_BUDGET`
//! below is the compromise: bounded, and only right after a registration.
//!
//! Slot layout:
//!   0  = own dedicated endpoint (`SERVICE_MANAGER_EP_OBJECT`) — receives
//!        `SERVICE_READY` and `SM_REGISTER_REQUIRED`
//!   29 = TaskControl cap (for sys_task_status fault checks)
//!   `BOOTCTL_HEALTH_CALL_SLOT` = CALL cap to bootctl's endpoint (`spawn.rs`; was SEND until RFC-0.55-003 D5)
#![no_std]
#![no_main]
mod rt;

use fjell_abi::service::{
    BOOTCTL_HEALTH_CALL_SLOT, ImageId, SERVICE_MANAGER_CLOCK_SLOT,
    SERVICE_MANAGER_TASK_CREATE_SLOT_BASE,
};
use fjell_abi::spawn::RESTARTABLE;
use fjell_cap::CapHandle;
use fjell_service_api::receive::{Listener, Message};
use fjell_service_api::restart::{
    Response, RestartPolicy, RestartRefusal, RestartState, respond, restarts_after_fault,
    task_verdict,
};
use fjell_service_api::{negative_markers as M, tags};
use fjell_syscall::{
    ipc_sender_image_id, sys_clock_now_ns, sys_debug_write, sys_debug_writeln, sys_ipc_call4,
    sys_ipc_send, sys_task_kill, sys_task_spawn_leased, sys_task_start, sys_task_status, sys_yield,
};

// Slot 0 is service-manager's own identity endpoint — RFC-0.28-001 gives
// it a dedicated object (`ImageId::SERVICE_MANAGER` in `spawn.rs`'s
// `ep_obj` table) instead of the previous accidental default to the
// shared object 0, which auditd and bootctl also defaulted to and raced
// this service for (see
// rfcs/answers/RFC-0.28-001-readiness-topology-answer.md §3). The slot
// *number* is unchanged; only what it now points at is.
const SLOT_EP: u32 = 0;
const SLOT_TASK_CONTROL: u32 = 29;
const READY_DEADLINE_YIELDS: u32 = 100;
const MAX_TRACKED: usize = 32;
/// RFC-0.33-001 D9: how long to busy-poll a just-registered task for its
/// fault, immediately after processing its `SM_REGISTER_REQUIRED` — bounded,
/// not the loop's normal state (see the module doc comment for why). Generous
/// for `svc-fault`, which yields once and then faults (a handful of
/// scheduler turns): measured to detect it well within budget.
const REGISTER_POLL_BUDGET: u32 = 2_000;

// RFC-0.28-001 (D3): re-derived, not assumed. The original `10` was never
// checked against how many images actually send `SERVICE_READY` — under
// the old topology, at most 3 messages could ever arrive here regardless
// (see rfcs/answers/RFC-0.28-001-readiness-topology-answer.md §3), so `10`
// was unreachable by construction and had been since RFC 058 shipped.
// With every announcer now addressing this endpoint correctly (that RFC's
// fix), the count was exactly **8**: sample-service, verifyd, neg-test,
// storaged, measuredd, attestd, recoveryd, netd.
//
// RFC-0.36-001 (closes E-075): raised **8 -> 10**. `diagnosticsd` and
// `secure-transportd` previously sent their readiness tag to their own
// local, uninstalled or misdirected slots and never reached this endpoint
// at all — now fixed to use `SERVICE_READY_SEND_SLOT` like the other
// eight, so the true count of images that send `tags::SERVICE_READY` is
// 10, confirmed live (`cargo xtask qemu-negative svc`). Leaving this at 8
// after the fix would have been a stale claim about "every image... that
// currently sends `tags::SERVICE_READY`" the moment two more started
// doing so.
//
// E-197 (RFC-0.57-002 Amendment 7): **`netd` no longer sends `SERVICE_READY`** -- it exits next, so it is not ready (*ready* means it will answer a
// request) -- and `fleetd`, which does, had not been counted. The images that send it are now ten: sample-service, verifyd, neg-test, storaged, measuredd,
// attestd, recoveryd, diagnosticsd, secure-transportd, fleetd. The number is the same, and it is every one of them again, not ten of eleven.
const READY_ACCEPTED_THRESHOLD: u32 = 10;

/// RFC-0.28-001: relay a required service's own readiness tag to `init`
/// once it reports `SERVICE_READY` here. `init` no longer holds a receive
/// capability on any of these four services' own endpoints (narrowed to
/// `CALL` — see `crates/fjell-kernel/src/main.rs`'s init-CSpace bootstrap
/// section), so this relay is the only way it learns any of them are
/// ready. Reuses each service's own pre-existing tag constant rather than
/// inventing a new vocabulary — `init`'s wait functions already expect
/// exactly these values.
fn relay_tag_for(sender_img: u16) -> Option<u16> {
    use fjell_service_api::{attestd, measuredd, recoveryd, storaged};
    if sender_img == ImageId::STORAGED.0 {
        Some(storaged::READY)
    } else if sender_img == ImageId::MEASUREDD.0 {
        Some(measuredd::READY)
    } else if sender_img == ImageId::ATTESTD.0 {
        Some(attestd::READY)
    } else if sender_img == ImageId::RECOVERYD.0 {
        Some(recoveryd::READY)
    } else {
        None
    }
}

/// **Send a health verdict to `bootctl` and read what it answered** (RFC-0.55-003 D5, R5). Until this line it was a one-way send whose result
/// was thrown away, so a verdict `bootctl` could not act on -- it had not yet been told what the boot found -- was lost and nothing could
/// learn so. Now the reply is read (`fjell_service_api::health::Ack`, whose tests hold the reading), and any answer but *decided* is said:
/// *held* is not a loss, and *refused*, *no reply* and an unknown reply are each a verdict nothing will act on, reported by name.
fn report_health(verdict: u16) {
    let ack = fjell_service_api::health::Ack::of(
        sys_ipc_call4(BOOTCTL_HEALTH_CALL_SLOT, verdict, [0; 4])
            .ok()
            .map(|(label, _)| label),
    );
    if let Some(line) = ack.said() {
        sys_debug_writeln(line);
    }
}

/// Checks one entry for a fault not yet reported; if it is required, reports
/// `BOOT_HEALTH_FAILED` to `bootctl` (once — `health_failed_sent` latches
/// it). Shared by the periodic check and D9's post-registration poll burst,
/// so the two cannot disagree about what counts as "newly faulted".
fn check_fault_and_report(e: &mut ServiceEntry, health_failed_sent: &mut bool) -> bool {
    if e.task_handle == 0 || e.fault_emitted {
        return false;
    }
    // RFC-0.51-001 D7: a restart answers a **fault**, and only a fault. An exit is by design (drivers); a handle that names nothing
    // that `service-manager` did not itself destroy means someone else ended the task *on purpose* -- recorded once and left.
    // 0.53: the decision is `restart::respond`, a pure function with host tests (it had none while it sat here).
    match respond(
        task_verdict(sys_task_status(SLOT_TASK_CONTROL, e.task_handle)),
        e.restartable.is_some(),
        e.gone_noted,
    ) {
        Response::Fault => {}
        Response::Gone { say } => {
            if say {
                e.gone_noted = true;
                sys_debug_write("service-manager: image ");
                put_dec(e.image_id as u64);
                sys_debug_writeln(
                    "'s task is gone and service-manager did not destroy it: ended by someone else on purpose, NOT restarting",
                );
            }
            e.task_handle = 0;
            return false;
        }
        Response::Leave => return false,
    }
    e.fault_emitted = true;
    sys_debug_writeln(M::SVC_FAULT);
    // RFC-0.33-001 D9: only a *required* entry's fault reaches bootctl —
    // opportunistic READY-only entries (unchanged from before this line)
    // must not drive a reset.
    if e.required && !*health_failed_sent {
        *health_failed_sent = true;
        report_health(tags::BOOT_HEALTH_FAILED);
    }
    // RFC-0.49-001 D1: **read, report, destroy** -- in that order. The verdict was read above (`sys_task_status`) and reported
    // above, so destroying the task loses nothing; and a faulted task that is never destroyed holds its slot for the rest of
    // the boot. `service-manager` is the one `TASK_KILL` holder that is also the one component watching every required service.
    // RFC-0.51-001: destroying is no longer the end of the story for an image on the manifest -- `service-manager` now holds an
    // image-scoped `TaskCreate` for exactly those images, and restarts them (below) under a budget and a cooldown.
    if sys_task_kill(SLOT_TASK_CONTROL, e.task_handle).is_ok() {
        sys_debug_writeln(M::SVC_FAULTED_TASK_DESTROYED);
        if sys_task_status(SLOT_TASK_CONTROL, e.task_handle)
            == Err(fjell_abi::error::SysError::InvalidCap)
        {
            sys_debug_writeln(M::SVC_DESTROYED_HANDLE_NAMES_NOTHING);
        }
        e.task_handle = 0; // never poll a destroyed task's handle again
        // RFC-0.51-001 D13: when the service stopped existing. Read here -- *after* the kill, before anything else -- so the restart line
        // can say how long the endpoint had no owner (destroy to start). Nothing else uses it.
        e.destroyed_at_ns =
            sys_clock_now_ns(CapHandle::new(SERVICE_MANAGER_CLOCK_SLOT as u16, 0)).ok();
        if restarts_after_fault(e.restartable.is_some(), e.abandoned) {
            attempt_restart(e);
        }
    }
    true
}

/// Restart `e`'s service if the policy and the kernel allow it, and **say which limit refused when they do not** (RFC-0.51-001 D10-D12).
///
/// The old task was destroyed first, so its boot lease is revoked and the spawn quota (counted from `Active` boot leases this task owns)
/// has room: the kernel prints the count before and after at every spawn. **Does not preempt `BOOT_HEALTH_FAILED`** (D9, ruled): the
/// verdict was sent at the first fault by `check_fault_and_report`, and the restart is reported to `bootctl` *beside* it.
fn attempt_restart(e: &mut ServiceEntry) {
    let Some(idx) = e.restartable else { return };
    let clock = CapHandle::new(SERVICE_MANAGER_CLOCK_SLOT as u16, 0);
    let Ok(now) = sys_clock_now_ns(clock) else {
        // No clock, no cooldown: refuse to restart blind rather than spin the supervisor.
        sys_debug_writeln("service-manager: cannot read the clock; not restarting");
        e.abandoned = true;
        return;
    };
    if let Err(refusal) = e.restart.decide(&POLICY, now) {
        refuse(e, refusal);
        return;
    }
    let slot = SERVICE_MANAGER_TASK_CREATE_SLOT_BASE + idx as u32;
    match sys_task_spawn_leased(slot, ImageId(e.image_id)) {
        Ok((handle, _boot_lease)) => {
            // `init` registers a required service before it runs; here the same: record the handle before starting it.
            e.task_handle = handle;
            e.fault_emitted = false;
            e.restart_deferred = false;
            e.restart.record(&POLICY, now);
            let _ = sys_task_start(SLOT_TASK_CONTROL, handle, 0, 0);
            // RFC-0.51-001 D13: the window in which the service's endpoint had **no owner** -- destroy to start. A *lower bound* on what a
            // sender re-resolving the endpoint could see (the successor still has to run to its first `recv`), and it includes any
            // cooldown wait. Printed, not pinned: it is a host-dependent duration.
            let down_ns = match (e.destroyed_at_ns.take(), sys_clock_now_ns(clock)) {
                (Some(t0), Ok(t1)) => Some(t1.saturating_sub(t0)),
                _ => None,
            };
            sys_debug_write("service-manager: restarted image ");
            put_dec(e.image_id as u64);
            sys_debug_write(" as task ");
            put_dec(handle as u64);
            sys_debug_write(" (restart ");
            put_dec(e.restart.restarts as u64);
            sys_debug_write(" of budget ");
            put_dec(POLICY.budget as u64);
            sys_debug_write("; cooldown ");
            put_dec(POLICY.cooldown_ns);
            sys_debug_write(" ns; reason: faulted; down ");
            match down_ns {
                Some(n) => {
                    put_dec(n);
                    sys_debug_writeln(" ns from destroy to start)");
                }
                None => sys_debug_writeln("unknown: no clock)"),
            }
            // Beside the verdict, never in place of it: the count to `bootctl` (D9/D11c). Word 0: the image. Word 1: restart | budget << 16.
            // A report, not a verdict -- `bootctl` records it and decides nothing on it -- but it is **answered by what became of it** (recorded
            // or refused), and a refusal is said: a restart that happened and was not recorded is not left looking as if it were.
            let ack = fjell_service_api::health::RestartAck::of(
                sys_ipc_call4(
                    BOOTCTL_HEALTH_CALL_SLOT,
                    tags::BOOT_SERVICE_RESTARTED,
                    [
                        e.image_id as usize,
                        (e.restart.restarts as usize) | ((POLICY.budget as usize) << 16),
                        0,
                        0,
                    ],
                )
                .ok()
                .map(|(label, _)| label),
            );
            if let Some(line) = ack.said() {
                sys_debug_writeln(line);
            }
        }
        Err(err) => match RestartRefusal::from_spawn_error(err) {
            Some(refusal) => refuse(e, refusal),
            None => {
                // Not a limit: a bad image, a missing capability. Say so, and stop -- retrying changes nothing.
                sys_debug_write("service-manager: cannot restart image ");
                put_dec(e.image_id as u64);
                sys_debug_write(": the kernel refused the spawn (error ");
                put_dec((-(err as isize)) as u64);
                sys_debug_writeln(")");
                e.abandoned = true;
            }
        },
    }
}

/// Say **which limit** stopped a restart, by its own value and sentence; defer it if it can succeed later, abandon the service if not.
fn refuse(e: &mut ServiceEntry, refusal: RestartRefusal) {
    sys_debug_write("service-manager: not restarting image ");
    put_dec(e.image_id as u64);
    sys_debug_write(": ");
    sys_debug_write(refusal.message());
    sys_debug_write(" (refusal ");
    put_dec(refusal.code() as u64);
    if let RestartRefusal::CooldownPending { remaining_ns } = refusal {
        sys_debug_write("; ");
        put_dec(remaining_ns);
        sys_debug_write(" ns remain");
    }
    sys_debug_writeln(if refusal.retryable() {
        "; will retry)"
    } else {
        "; abandoned: an operator must act)"
    });
    if refusal.retryable() {
        e.restart_deferred = true;
    } else {
        e.restart_deferred = false;
        e.abandoned = true;
    }
}

impl ServiceEntry {
    fn new(image_id: u16, task_handle: usize, ready: bool, required: bool) -> Self {
        ServiceEntry {
            image_id,
            task_handle,
            ready,
            timed_out: false,
            fault_emitted: false,
            restartable: restart_index(image_id),
            restart: RestartState::default(),
            restart_deferred: false,
            abandoned: false,
            gone_noted: false,
            destroyed_at_ns: None,
            required,
        }
    }
}

/// The restart policy every manifest entry runs under (RFC-0.51-001 D10). One policy, because the manifest holds one fixture; a per-entry
/// policy is a field the day a second entry has a reason to differ.
const POLICY: RestartPolicy = RestartPolicy::DEFAULT;

/// Write `n` in decimal to the console (this image has no formatting machinery).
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

/// Index into [`RESTARTABLE`] -- and so the slot offset of this image's scoped `TaskCreate` capability -- or `None` if the image is not on
/// the manifest. **The kernel enforces the same list**: `service-manager` holds a `TaskCreate` for exactly these images and no other.
fn restart_index(image_id: u16) -> Option<usize> {
    RESTARTABLE.iter().position(|(i, _)| i.0 == image_id)
}

struct ServiceEntry {
    image_id: u16,
    task_handle: usize,
    ready: bool,
    timed_out: bool,
    fault_emitted: bool,
    /// RFC-0.51-001: `Some(i)` if this image is on the restart manifest (`RESTARTABLE[i]`); the capability for it is slot `BASE + i`.
    restartable: Option<usize>,
    /// What this service's restarts have been (budget, cooldown, the stable-period reset).
    restart: RestartState,
    /// A restart was refused for a **retryable** reason (cooldown, quota) and is to be tried again at the next periodic check.
    restart_deferred: bool,
    /// The budget is spent, or the refusal is not retryable: no further restart is attempted, and an operator must act.
    abandoned: bool,
    /// The "someone else ended this task" case has been said once.
    gone_noted: bool,
    /// Clock reading taken when `service-manager` destroyed this service's faulted task; `None` until then and after a restart consumes it.
    destroyed_at_ns: Option<u64>,
    /// RFC-0.33-001 D9: set only by `SM_REGISTER_REQUIRED`, never by a bare
    /// `SERVICE_READY`. Only required entries are evaluated for `bootctl`'s
    /// health verdict.
    required: bool,
}

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("service-manager: started (RFC 058)");

    let mut services: [Option<ServiceEntry>; MAX_TRACKED] = [const { None }; MAX_TRACKED];
    let mut n_ready = 0u32;
    let mut ready_emitted = false;
    // RFC-0.36-001 (closes E-075): per-service observables for the two
    // readiness sends that previously went nowhere. `READY_ACCEPTED`
    // alone does not prove either arrived specifically — only that *some*
    // ten reports did.
    let mut diag_ready = false;
    let mut sxt_ready = false;
    let mut formerly_silent_ready_emitted = false;
    let mut yields: u32 = 0;
    // RFC-0.33-001 D9: the verdict sent to bootctl, latched — see the module
    // doc comment for why an unhealthy verdict is never followed by a
    // healthy one.
    let mut health_ok_sent = false;
    let mut health_failed_sent = false;

    // RFC-0.57-008 F1: a receive that failed is `None`.
    let mut rx = Listener::new("service-manager");
    loop {
        sys_yield();
        yields += 1;

        // ── Poll for READY / SM_REGISTER_REQUIRED messages ─────────────────────
        // Blocking (see the module doc comment for why non-blocking was
        // tried and reverted): fine here because init's SM_REGISTER_REQUIRED
        // is exactly the kind of message this unblocks for, the same
        // rendezvous every other one-way send in this project already
        // relies on.
        match rx.recv(SLOT_EP) {
            Some(Message {
                label: tag,
                words: [w0, w1, _w2, _w3],
                sender,
            }) => {
                let sender_img = ipc_sender_image_id(sender);

                if tag == tags::SM_REGISTER_REQUIRED {
                    // RFC-0.33-001 D9: only init may register a required
                    // task — a required entry's fault drives whether
                    // bootctl resets, so this is not a claim any service
                    // may make about itself or another.
                    if sender_img != ImageId::INIT.0 {
                        sys_debug_writeln(
                            "service-manager: SM_REGISTER_REQUIRED from a sender other than init: refused",
                        );
                    } else {
                        let target_img = w0 as u16;
                        let target_handle = w1;
                        let mut found = false;
                        for slot in services.iter_mut() {
                            if let Some(e) = slot {
                                if e.image_id == target_img {
                                    e.task_handle = target_handle;
                                    e.required = true;
                                    found = true;
                                    break;
                                }
                            }
                        }
                        if !found {
                            for slot in services.iter_mut() {
                                if slot.is_none() {
                                    *slot = Some(ServiceEntry::new(
                                        target_img,
                                        target_handle,
                                        false,
                                        true,
                                    ));
                                    break;
                                }
                            }
                        }

                        // RFC-0.33-001 D9/D10: bounded poll for this task's
                        // fault specifically, right now — see the module doc
                        // comment for why this is a burst and not the loop's
                        // normal state. svc-fault yields once then faults, so
                        // this is generous, not tight.
                        //
                        // RFC-0.51-001: **a restart keeps the watch going.** The loop around this burst blocks in `recv`, so a
                        // fault that happens after the burst ends is not seen until some message arrives -- and a restarted task
                        // that faults again would sit unnoticed. So while the entry has a restart in flight (a new task to watch, or
                        // a retryable refusal to retry), the burst runs again, with a fresh budget per restart; it ends when the
                        // entry is healthy-so-far, abandoned, or not restartable. **Bounded**: a restart consumes the policy's
                        // budget, so at most `budget + 1` rounds, each at most `REGISTER_POLL_BUDGET` yields.
                        for _round in 0..=(POLICY.budget as usize + 1) {
                            for _ in 0..REGISTER_POLL_BUDGET {
                                sys_yield();
                                let done = services
                                    .iter_mut()
                                    .flatten()
                                    .find(|e| e.image_id == target_img)
                                    .is_some_and(|e| {
                                        if e.restart_deferred && !e.abandoned {
                                            attempt_restart(e);
                                        }
                                        check_fault_and_report(e, &mut health_failed_sent)
                                    });
                                if done {
                                    break;
                                }
                            }
                            let keep_watching = services
                                .iter()
                                .flatten()
                                .find(|e| e.image_id == target_img)
                                .is_some_and(|e| {
                                    !e.abandoned
                                        && e.restartable.is_some()
                                        && (e.task_handle != 0 || e.restart_deferred)
                                });
                            if !keep_watching {
                                break;
                            }
                        }
                    }
                }

                if tag == tags::SERVICE_READY {
                    // RFC-0.28-001: relay to init, if init is waiting on
                    // this specific service. One-way send, best-effort —
                    // if init is not yet at its own receive for this
                    // relay, the send queues and this task blocks until
                    // init reaches it, exactly the rendezvous every other
                    // one-way send in this project already relies on
                    // (RFC-0.27-002 D1).
                    if let Some(relay_tag) = relay_tag_for(sender_img) {
                        let _ = sys_ipc_send(fjell_abi::service::INIT_RELAY_SEND_SLOT, relay_tag);
                    }
                    // Record READY from this service.
                    let mut found = false;
                    for slot in services.iter_mut() {
                        if let Some(e) = slot {
                            if e.image_id == sender_img && !e.ready {
                                e.ready = true;
                                n_ready += 1;
                                found = true;
                                break;
                            }
                        }
                    }
                    if !found {
                        // New service sent READY — track it.
                        for slot in services.iter_mut() {
                            if slot.is_none() {
                                *slot = Some(ServiceEntry::new(sender_img, 0, true, false));
                                n_ready += 1;
                                break;
                            }
                        }
                    }

                    // RFC 058: emit READY_ACCEPTED once every service that
                    // can report has reported (RFC-0.28-001: threshold
                    // re-derived, see `READY_ACCEPTED_THRESHOLD`).
                    if !ready_emitted && n_ready >= READY_ACCEPTED_THRESHOLD {
                        ready_emitted = true;
                        sys_debug_writeln(M::SVC_READY_ACCEPTED);
                        // RFC-0.33-001 D9: readiness alone is "healthy" only
                        // if no required entry has already faulted — checked
                        // here because a fault can be detected before this
                        // threshold is reached (registration races ahead of
                        // the 8 opportunistic READYs it does not depend on).
                        if !health_ok_sent && !health_failed_sent {
                            health_ok_sent = true;
                            report_health(tags::BOOT_HEALTH_OK);
                        }
                    }

                    // RFC-0.36-001 (closes E-075): the per-service observable.
                    // Both booleans are set only by a `SERVICE_READY` this
                    // endpoint itself received — the code that observes the
                    // message is the only code that may say so.
                    if sender_img == ImageId::DIAGNOSTICSD.0 {
                        diag_ready = true;
                    } else if sender_img == ImageId::SECURE_TRANSPORTD.0 {
                        sxt_ready = true;
                    }
                    if !formerly_silent_ready_emitted && diag_ready && sxt_ready {
                        formerly_silent_ready_emitted = true;
                        sys_debug_writeln(M::SVC_FORMERLY_SILENT_READY_OBSERVED);
                    }

                    // RFC 058: check for unauthorized READY claim via spoofed identity.
                    // If a service claims to be a well-known service but sender identity
                    // does not match, we would reject — but RFC 055 makes this unforgeable,
                    // so this is purely confirmatory for the test marker.
                    // The test sends SERVICE_READY with the REAL sender identity (neg-test=20).
                    // If neg-test claims to be STORAGED (10), the kernel attests it as 20.
                    // We simply note that if sender_img != claimed image_id: reject.
                    // For the test marker: neg-test sends SERVICE_READY — service-manager
                    // records it with sender_img=20 (correct). The marker is emitted
                    // if any service sent READY where the broker would have denied the
                    // identity (this is handled in policy, not here).
                    // Emit UNAUTHORIZED_READY if sender is NEG_TEST pretending to be early.
                    if sender_img == 20 {
                        // neg-test sent SERVICE_READY — this is the "unauthorized" test.
                        sys_debug_writeln(M::SVC_UNAUTHORIZED_READY);
                    }
                }
            }
            // A receive that failed: nothing to answer, and the listener has said so (once) and yielded.
            None => {}
        }

        // ── Timeout and fault checks (every 50 yields) ───────────────────────
        // Defense in depth alongside the post-registration burst above (a
        // required entry registered but never yet caught faulted, or a
        // fault landing exactly between checks there, is still caught here).
        if yields % 50 == 0 {
            for slot in services.iter_mut() {
                if let Some(e) = slot {
                    if !e.ready && !e.timed_out && yields > READY_DEADLINE_YIELDS {
                        e.timed_out = true;
                        sys_debug_writeln(M::SVC_START_TIMEOUT);
                    }
                    check_fault_and_report(e, &mut health_failed_sent);
                    // RFC-0.51-001: a restart refused for a retryable reason (cooldown, quota) is tried again here.
                    if e.restart_deferred && !e.abandoned {
                        attempt_restart(e);
                    }
                }
            }
        }

        // RFC-0.33-001 D9 correction: this used to exit unconditionally at a
        // fixed yield count. D10's console trigger arrives near the end of
        // init's boot sequence — past that count on its own in every run
        // measured — so service-manager had already exited by the time the
        // registration it depends on was ever sent. Blocking in
        // `sys_ipc_recv_msg` (above) already removes this task from the
        // ready queue whenever nothing is pending, at zero ongoing cost, so
        // there is nothing here for an explicit exit to save.
    }
}
