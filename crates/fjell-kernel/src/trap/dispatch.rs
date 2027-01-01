//! Rust trap dispatcher — called from the assembly entry stub.
//!
//! # Architecture
//! The assembly stub calls `trap_dispatch(tf)` where `tf` points to the
//! saved registers of the task that just trapped.  `trap_dispatch` handles
//! the trap and returns a (possibly different) `*mut TrapFrame` pointer.
//! The assembly stub then restores that frame and executes `sret`, entering
//! the next (or same) task's user mode.
//!
//! This means ALL scheduling decisions happen inside `trap_dispatch`; there
//! is no separate "run loop" in Rust that srets to user mode repeatedly.

use super::{fault::handle_user_fault, syscall::handle_syscall};
use crate::{
    arch::riscv64::trap::{TrapKind, decode_trap},
    audit::ring::{AUDIT, AuditKind},
    task::{
        scheduler::{PRIORITY_IDLE, PRIORITY_USER},
        tcb::{BlockReason, FaultCause, TaskState, TrapFrame},
    },
};
use fjell_abi::service::ImageId;

// ── Shared kernel state accessed from trap_dispatch ───────────────────────────
// The kernel state (the KS statics defined in main.rs) is reached through
// `crate::get_kernel_state()` and `crate::get_lease_table()`.

/// Transfer control to the first user task.
///
/// Restores `TrapFrame` registers and executes `sret` to enter user mode.
/// This function never returns; all subsequent scheduling happens in
/// `trap_dispatch`.
///
/// `sscratch` must already point to the static `TRAP_SCRATCH` record
/// (set up in `kmain` before calling this function).
///
/// # Safety
/// - `tf.sepc` must be a canonical user-space VA.
/// - `tf.sstatus.SPP` = 0 (U-mode), `SPIE` = 1.
/// - `sscratch` must point to the static `TRAP_SCRATCH`.
#[cfg(target_arch = "riscv64")]
// SAFETY: category=csr-asm first entry into user mode: `tf` is the first task's trap frame, with sepc in user VA and sstatus.SPP=0; it is restored and `sret` taken, so this never returns.
pub unsafe fn first_entry(tf: &TrapFrame) -> ! {
    // Pin tf to a0 (x10).  The load sequence restores every register in order;
    // if the compiler chose s3 (x19) as the base, `ld x19, 19*8(s3)` would
    // overwrite the base with TrapFrame.gpr[19] (often 0), causing the next
    // load to fault.  With a0 as the base, only x10 is clobbered — and that
    // happens on the very last load, immediately before sret.
    // SAFETY: category=csr-asm trap frame pointer is valid for the duration of the handler; no aliasing with task state.
    unsafe {
        core::arch::asm!(
            "ld   t0, {sstatus_off}(a0)",
            "csrw sstatus, t0",
            "ld   t0, {sepc_off}(a0)",
            "csrw sepc,    t0",
            "ld   x1,   1*8(a0)",
            "ld   x2,   2*8(a0)",
            "ld   x3,   3*8(a0)",
            "ld   x4,   4*8(a0)",
            "ld   x5,   5*8(a0)",
            "ld   x6,   6*8(a0)",
            "ld   x7,   7*8(a0)",
            "ld   x8,   8*8(a0)",
            "ld   x9,   9*8(a0)",
            // x10 = a0 (base) — restored last
            "ld   x11, 11*8(a0)",
            "ld   x12, 12*8(a0)",
            "ld   x13, 13*8(a0)",
            "ld   x14, 14*8(a0)",
            "ld   x15, 15*8(a0)",
            "ld   x16, 16*8(a0)",
            "ld   x17, 17*8(a0)",
            "ld   x18, 18*8(a0)",
            "ld   x19, 19*8(a0)",
            "ld   x20, 20*8(a0)",
            "ld   x21, 21*8(a0)",
            "ld   x22, 22*8(a0)",
            "ld   x23, 23*8(a0)",
            "ld   x24, 24*8(a0)",
            "ld   x25, 25*8(a0)",
            "ld   x26, 26*8(a0)",
            "ld   x27, 27*8(a0)",
            "ld   x28, 28*8(a0)",
            "ld   x29, 29*8(a0)",
            "ld   x30, 30*8(a0)",
            "ld   x31, 31*8(a0)",
            "ld   x10, 10*8(a0)",   // a0 last — clobbers base, sret follows
            "sret",
            in("a0") tf,            // force base into a0 to prevent self-clobber
            sstatus_off = const 32 * 8,
            sepc_off    = const 33 * 8,
            options(noreturn),
        );
    }
}

/// Main trap dispatch function.
///
/// Called from `supervisor_trap_entry` with a pointer to the TrapFrame of
/// the task that just trapped.  Returns the TrapFrame pointer for the next
/// task to run (may be the same task after a yield, or a different task).
///
/// The assembly stub restores the returned TrapFrame and executes `sret`.
///
/// # Safety
/// - `tf` must point to the current task's valid, fully-saved `TrapFrame`.
/// - Must be called from the assembly trap entry with a valid kernel stack.
// SAFETY: category=symbol-export `trap_dispatch` is called by name from the assembly trap entry; it is the only definition of the symbol.
#[unsafe(no_mangle)]
// SAFETY: category=raw-pointer-deref `tf` must point to the current task's valid, fully-saved TrapFrame, and this is called only from the assembly trap entry on a valid kernel stack (the function's `# Safety` contract).
pub unsafe extern "C" fn trap_dispatch(tf: *mut TrapFrame) -> *mut TrapFrame {
    // SAFETY: category=raw-pointer-deref tf is provided by the assembly trap entry stub.
    let tf_ref = unsafe { &mut *tf };
    let scause = tf_ref.scause;
    // RFC-0.41-006 R1: the audit clock is the trap count.
    crate::audit::ring::AUDIT.note_trap();

    match decode_trap(scause) {
        TrapKind::UserEcall => handle_syscall(tf_ref),
        TrapKind::SupervisorTimer => handle_timer(),
        TrapKind::SupervisorExternal => handle_external_interrupt(),
        TrapKind::InstructionPageFault => {
            handle_user_fault(tf_ref, FaultCause::InstructionPageFault)
        }
        TrapKind::LoadPageFault => handle_user_fault(tf_ref, FaultCause::LoadPageFault),
        TrapKind::StorePageFault => handle_user_fault(tf_ref, FaultCause::StorePageFault),
        TrapKind::IllegalInstruction => handle_user_fault(tf_ref, FaultCause::IllegalInstruction),
        TrapKind::Other(cause) => handle_unhandled(tf_ref, cause),
    }

    // Schedule the next task and return its TrapFrame pointer.
    schedule_next()
}

// ── Internal helpers ──────────────────────────────────────────────────────────

fn handle_timer() {
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=mmio-access CLINT MMIO; single hart; no concurrent access.
    unsafe {
        crate::arch::riscv64::timer::schedule_next_tick()
    };
    // RFC 037: mark this as a timer preemption (distinct from voluntary yield).
    TIMER_PREEMPTED.store(true);
    super::syscall::request_yield();
}

/// RFC-0.25-001 (D1): claim from the PLIC, identify the bound task, unblock
/// it. The kernel does not touch the device's data registers here — the
/// driver task reads its own device after `sys_irq_wait` returns.
fn handle_external_interrupt() {
    // SAFETY: category=mmio-access PLIC MMIO is mapped into every task's
    // page table by spawn.rs (see `plic::MAPPED_PAGES`); called only from
    // trap context, single hart.
    let irq = unsafe { crate::plic::claim() };
    if irq == 0 {
        // Spurious claim: nothing pending, nothing to complete.
        return;
    }
    crate::kprintln!("[irq] external interrupt: source={}", irq);

    let it = crate::irq_table();
    match it.bound_task(irq) {
        Some(task_id) => {
            // SAFETY: category=kernel-global-mutable single-hart; no
            // concurrent access.
            let (table, sched, _, _) = unsafe { crate::get_kernel_state() };
            let woke = table
                .get_mut(task_id)
                .map(|t| {
                    if matches!(t.state, TaskState::Blocked(BlockReason::Irq(w)) if w == irq) {
                        t.state = TaskState::Runnable;
                        sched.enqueue_runnable(task_id, PRIORITY_USER);
                        true
                    } else {
                        false
                    }
                })
                .unwrap_or(false);
            if !woke {
                // Lost-wakeup guard (handoff §0.1): the bound task exists
                // but has not called sys_irq_wait yet (or is between ack
                // and its next wait). Record the interrupt so the next
                // sys_irq_wait returns immediately instead of blocking on
                // an event that already happened.
                it.set_pending(irq);
            }
            // Deliberately NOT completed here. While claimed-and-not-
            // completed, the PLIC will not re-raise this source (that is
            // what claim/complete pairing is for) — `sys_irq_ack`
            // completes it, once the driver has actually cleared the
            // device-side condition (D2). Completing synchronously here,
            // while the level-triggered condition is still asserted
            // (unread data in RBR), re-fires the interrupt before the
            // woken task ever gets to run: confirmed live as an infinite
            // "[irq] external interrupt" storm during Demonstration 6
            // testing, with the driver task never reaching its own code.
        }
        None => {
            // Demonstration 3: no task is bound to this source. Left
            // claimed-and-not-completed, exactly like the bound-but-not-
            // yet-waiting case above — masked until something completes
            // it. `sys_irq_bind` completes any outstanding claim on the
            // source it just bound (see there), so this does not mask the
            // source forever once a driver shows up.
            //
            // Consequence, stated plainly: this source is masked at the
            // PLIC gateway until something binds it. If nothing ever does,
            // it is dead for the rest of this run — no further interrupts
            // from it, ever, not even a re-log of this same line. This is
            // contained (PLIC completion is per-source, so one outstanding
            // claim cannot wedge any other source), but it is real, and a
            // future reader must not have to re-derive it from PLIC
            // semantics. The cleaner long-term shape is an explicit
            // per-source PLIC enable-bit disable on this path, re-enabled
            // at bind, which states the intent in the register rather than
            // in an outstanding claim — recorded as a follow-up, not worth
            // reopening this working, demonstrated path for now.
            //
            // Completing synchronously here (an earlier revision did) is
            // categorically worse than the storm this whole function's
            // comment already describes for the bound case: with nobody
            // ever going to ack it, UART's level-triggered RX condition
            // stays asserted, so the source re-fires on every single
            // instruction boundary once SIE is restored — confirmed live
            // as *no task in the system making forward progress at all*,
            // not merely this IRQ line, while testing Demonstration 3.
            crate::kprintln!("[irq] source={} has no bound task; discarding", irq);
        }
    }
}

// ── RFC 037: timer-preemption flag ───────────────────────────────────────────

/// Set when a timer interrupt fires; cleared in `schedule_next`.
///
/// Distinguishes involuntary timer preemption from voluntary `sys_yield` so
/// the scheduler can track per-task quantum violations.
static TIMER_PREEMPTED: super::syscall::Flag = super::syscall::Flag::new();

/// Set when the kernel has said that it waits for an interrupt (it says so once, at its first wait).
static FIRST_WAIT_SAID: super::syscall::Flag = super::syscall::Flag::new();

fn take_timer_preempted() -> bool {
    TIMER_PREEMPTED.take()
}

fn handle_unhandled(tf: &mut TrapFrame, cause: usize) {
    let from_user = tf.sstatus & (1 << 8) == 0; // SPP bit
    if from_user {
        handle_user_fault(tf, FaultCause::KernelRejectedReturn);
    } else {
        panic!("kernel trap: scause={:#x} sepc={:#x}", cause, tf.sepc);
    }
}

/// RFC-0.41-001 R3: deliver the wake an audit append owes the parked waiter.
///
/// The two operations the IRQ path performs in `handle_external_interrupt` -- mark
/// the task runnable and enqueue it -- and nothing else (nothing here can fail or
/// block). They happen *here*, not inside the ring's append, because the append
/// runs inside code that already holds `&mut` to the task table and the scheduler
/// (the capability, IPC and lease paths, and this function's own `TaskExit` and
/// yield records); reaching them from the append would alias them. This is the one
/// point in a trap where both are in hand and nothing else holds them, and it runs
/// at the end of **every** trap, immediately before the scheduler chooses -- so
/// the delivery is event-driven (the same trap that appended), not timer-driven.
///
/// The state check mirrors the IRQ path's: only a task still `Blocked` on the audit
/// ring is woken, so a waiter that died or was woken by something else is ignored.
fn deliver_audit_wake(
    table: &mut crate::task::tcb::TaskTable,
    sched: &mut crate::task::scheduler::Scheduler,
) {
    if let Some(id) = AUDIT.take_wake() {
        if let Some(t) = table.get_mut(id) {
            if matches!(t.state, TaskState::Blocked(BlockReason::AuditRing)) {
                t.state = TaskState::Runnable;
                let prio = t.priority;
                sched.enqueue_runnable(id, prio);
            }
        }
    }
}

/// Pick the next task and return its TrapFrame pointer.
///
/// Handles yield/exit/fault state transitions, then asks the scheduler for
/// the next runnable task.  Updates the sscratch record so the trap entry
/// points at the new task's TrapFrame.
///
/// **It has one way out, with a task whose state it has just set to `Running`** (RFC-0.57-012 D4): it takes no frame from its caller, because
/// there is none to fall back to that is safe to return to.
fn schedule_next() -> *mut TrapFrame {
    // Access global kernel state.
    // SAFETY: category=kernel-global-mutable single-hart M2/M3; initialised in kmain before first trap.
    let (table, sched, _ct, _et) = unsafe { crate::get_kernel_state() };

    let current_id = sched.current();

    // Apply trap result to the current task.
    if let Some(id) = current_id {
        if let Some(task) = table.get_mut(id) {
            if let Some(code) = super::syscall::take_exit() {
                let _label = task_label(id, task.image_id);
                // RFC-0.34-002 D2: resolve the console slot before the task is gone.
                super::syscall::debug_leave(id.index as usize);
                // RFC 017: zeroize and release DMA regions before marking exited.
                crate::dma_table().release_task(id);
                // RFC-0.49-002 D4: and give back the device-mapping records, or a restart loop fills the table.
                crate::mmio_mappings().release_task(id);
                // RFC 033: lifecycle revoke on task exit.
                // SAFETY: category=kernel-global-mutable lease table single-threaded.
                let lt = unsafe { crate::get_lease_table() };
                lt.revoke_owned_by(id);
                // RFC-0.48-001 R4: and the lease this task's own capabilities are bound to -- owned by its spawner,
                // so `revoke_owned_by` cannot find it; without this every restart would leak a slot.
                if let Some(bl) = task.boot_lease.take() {
                    let _ = lt.revoke(bl);
                }
                task.state = TaskState::Exited(code);
                if code != 0 {
                    say_init_did_not_finish(task.image_id);
                }
                task.accounting.quantum_violations = 0;
                AUDIT.lock_free_append(AuditKind::TaskExit, code as usize, 0, 0);
                sched.on_exit();
            } else if let Some(fault) = super::fault::take_fault() {
                let label = task_label(id, task.image_id);
                // RFC-0.34-002 D2: a faulting task's last words, before the fault line.
                super::syscall::debug_leave(id.index as usize);
                // RISC-V ABI: x14=a4, x29=t4, x30=t5 — the registers used
                // by the LBU string-print loop at the observed fault sites.
                crate::kprintln!(
                    "[task#{} {}]: fault({:?}) sepc={:#x} stval={:#x}",
                    id.index,
                    label,
                    fault.cause,
                    fault.sepc,
                    fault.stval
                );
                // RFC 017: also zeroize DMA on fault.
                crate::dma_table().release_task(id);
                // RFC-0.49-002 D4: and the device-mapping records.
                crate::mmio_mappings().release_task(id);
                // RFC 033: lifecycle revoke on task fault.
                // SAFETY: category=kernel-global-mutable lease table single-threaded.
                let lt = unsafe { crate::get_lease_table() };
                lt.revoke_owned_by(id);
                // RFC-0.48-001 R4: see the exit path.
                if let Some(bl) = task.boot_lease.take() {
                    let _ = lt.revoke(bl);
                }
                task.state = TaskState::Faulted(fault);
                task.accounting.quantum_violations = 0;
                sched.on_fault();
                say_init_did_not_finish(task.image_id);
            } else if super::syscall::take_yield() {
                let _label = task_label(id, task.image_id);
                task.state = TaskState::Runnable;
                // Voluntary yield: reset quantum violation counter (RFC 037).
                task.accounting.quantum_violations = 0;
                AUDIT.lock_free_append(AuditKind::TaskSwitch, id.index as usize, 0, 0);
                let prio = task.priority;
                sched.on_yield(id, prio);
            } else {
                // Timer preempt or spurious: re-enqueue current.
                if matches!(task.state, TaskState::Running) {
                    task.state = TaskState::Runnable;
                    let prio = task.priority;
                    // RFC 037: track timer preemptions.
                    if take_timer_preempted() {
                        task.accounting.quantum_violations += 1;
                        if task.accounting.quantum_violations
                            >= crate::task::tcb::QUANTUM_VIOLATION_THRESHOLD
                        {
                            AUDIT.lock_free_append(
                                AuditKind::TaskQuantumExceeded,
                                id.index as usize,
                                task.accounting.quantum_violations as usize,
                                0,
                            );
                        }
                    }
                    sched.enqueue_runnable(id, prio);
                }
            }
        }
    }

    // RFC-0.57-012 D4 (E-204): **one way out, with a task that is `Running`.** While nothing is ready the kernel stays here: it waits for an
    // interrupt, takes it, and chooses again. It used to wait once and then return `current_tf` -- the frame of the task that last trapped, which
    // may be waiting for a message or may have ended -- and that is what the two `return current_tf` below did as well. The RISC-V specification
    // lets `wfi` return for no reason, and then that task ran. Nothing is held across a round: `table` and `sched` are borrowed again in each,
    // because `handle_external_interrupt` and `handle_timer` borrow the kernel state themselves.
    let next_tf = loop {
        // SAFETY: category=kernel-global-mutable single-hart; this round's borrow ends before the wait below, which takes its own.
        let (table, sched, _ct, _et) = unsafe { crate::get_kernel_state() };

        // RFC-0.41-001 R3: let a parked `auditd` run if an append claimed it. In every round: what the interrupt taken below woke may have
        // appended a record.
        deliver_audit_wake(table, sched);

        // Pick next task.
        let next_id = sched.choose_next();
        crate::task::scheduler::dispatch_to(sched, next_id);

        // Idle: nothing is ready. Wait here, take what arrives, and look again.
        let is_idle = table
            .get(next_id)
            .map(|t| t.priority == PRIORITY_IDLE)
            .unwrap_or(false);
        if is_idle {
            wait_for_an_interrupt_and_take_it();
            continue;
        }

        // Mark next task as running and switch to its address space.
        let Some(task) = table.get_mut(next_id) else {
            // An id that names no task: choose again. (It used to fall back to `current_tf`.)
            crate::kprintln!(
                "[sched] BUG: chose task #{} which is not in the table",
                next_id.index
            );
            continue;
        };
        // Safety guard: Exited or Faulted tasks must never be dispatched.
        // If one ends up here it means something enqueued it incorrectly; skip
        // it and choose again, so the kernel stays alive (it used to return `current_tf`).
        if matches!(task.state, TaskState::Exited(_) | TaskState::Faulted(_)) {
            crate::kprintln!(
                "[sched] BUG: dispatched dead task #{} {} state={:?}",
                next_id.index,
                task_label(next_id, task.image_id),
                task.state
            );
            continue;
        }
        task.state = TaskState::Running;
        task.accounting.run_count += 1;

        // Switch satp to the next task's root page table.
        // For the idle task (satp_root_pfn = 0) keep the kernel mapping.
        // SAFETY: category=csr-asm satp_root_pfn was set from a valid PhysFrame.pfn during task
        // creation; sfence.vma flushes stale TLB entries for ASID 0.
        #[cfg(target_arch = "riscv64")]
        if task.satp_root_pfn != 0 {
            // SAFETY: category=csr-asm trap frame pointer is valid for the duration of the handler; no aliasing with task state.
            unsafe { crate::arch::riscv64::satp::enable_sv39(task.satp_root_pfn) };
        }

        break &mut task.trap_frame as *mut TrapFrame;
    };

    // Update TRAP_SCRATCH[1] to point at the next task's TrapFrame so the
    // trap entry stub saves/restores the correct registers next time.
    // TRAP_SCRATCH[0] (kernel sp) stays constant — always the boot stack top.
    //
    // Also restore sscratch to &TRAP_SCRATCH[0]. The trap entry swaps `t6` and `sscratch`
    // (step 1), which leaves sscratch = the user's t6, and **step 6 of `trap/entry.rs` writes
    // it back** before the handler is called; this write is the same value, made where the
    // frame to return to is set, so that the next trap finds the scratch record whichever
    // path chose the task. (The comment that stood here described an entry stub that was
    // changed long ago, in which this write was the only one.)
    //
    // SAFETY: category=kernel-global-mutable TRAP_SCRATCH is static and was initialised in kmain before any
    // trap fired.  Single-hart M3; no concurrent access.
    #[cfg(target_arch = "riscv64")]
    unsafe {
        let s = &mut *crate::TRAP_SCRATCH.0.get();
        s[1] = next_tf as usize;
        crate::arch::riscv64::csr::write_sscratch(s.as_ptr() as usize);
    }

    next_tf
}

/// RFC-0.57-012 D4 (E-204): **the kernel waits in the kernel.** Wait until an interrupt is pending *and* enabled and one that the kernel takes
/// (`fjell_task::interrupt_wait::awaited`), then take it here and return, and the caller chooses again.
///
/// * `wfi` is only a hint to stop the clock: it may return at once and for no reason, so it sits in a loop that reads `sip & sie` each
///   time. **Replaced by an instruction that does nothing, this function still waits** (criterion 5).
/// * **What is waited for is `sip & sie`, and not `sip`:** the console, for one, is pending without the kernel having asked for it.
/// * Taking an interrupt is what the trap path does for it -- `note_trap` (the audit clock counts traps), then the handler of the source --
///   and not a trap of its own: the kernel runs here with `sstatus.SIE` clear. `handle_external_interrupt` claims from the PLIC and wakes the
///   bound task; it borrows the kernel state itself, so the caller holds none across this call.
/// * **A tick of the timer taken here leaves two notes behind**, `TIMER_PREEMPTED` and `YIELD_REQUESTED` (`handle_timer`). Left, the next task
///   that begins to wait would be marked as ready by `take_yield()`, and one would be counted as a preemption by `take_timer_preempted()`. Both
///   are taken back before the caller chooses again. The timer is off today (E-200, `sie.STIE` is clear), so no test shows this one.
fn wait_for_an_interrupt_and_take_it() {
    #[cfg(target_arch = "riscv64")]
    {
        use fjell_task::interrupt_wait::{SEIP, STIP, awaited};
        // RFC-0.57-012 correction 1 (E-204): **say once that the kernel has nothing to run and waits.** A tier that reaches this line is a tier that
        // tests the wait; without the line, a program that never rests (`svc-timeout` did not) takes that coverage away and nobody sees it -- it was
        // lost this way, and `wfi` could have been a `nop`. `uart-rx-idle` types its byte after this line.
        if !FIRST_WAIT_SAID.load() {
            FIRST_WAIT_SAID.store(true);
            crate::kprintln!("kernel: nothing is ready to run; waiting for an interrupt");
        }
        let bits = loop {
            // SAFETY: category=csr-asm reads of `sip` and `sie`, valid in S-mode, no side effects.
            let bits = unsafe {
                awaited(
                    crate::arch::riscv64::csr::read_sip(),
                    crate::arch::riscv64::csr::read_sie(),
                )
            };
            if bits != 0 {
                break bits;
            }
            // SAFETY: category=csr-asm `wfi` waits and changes no memory; it may return at once, and the loop asks again.
            unsafe { crate::arch::riscv64::asm::wfi() };
        };
        // An interrupt taken is a trap taken, for the audit clock.
        AUDIT.note_trap();
        if bits & SEIP != 0 {
            handle_external_interrupt();
        }
        if bits & STIP != 0 {
            handle_timer();
            // Take back what `handle_timer` noted for a task that was running: none was.
            let _ = take_timer_preempted();
            let _ = super::syscall::take_yield();
        }
    }
}

/// A task's name for diagnostics, from what actually identifies it: its
/// `ImageId`. This used to be a hard-coded list keyed by **table index**, whose
/// own comment admitted that spawn order shifts — so every service added after
/// the list was written was reported under another service's name (RFC-0.34-001
/// found `proxy-text` faulting as `virtio-blk`). A fault report that names the
/// wrong service is worse than one that names none. Only the `neg-test` fault line is matched
/// (`tests/qemu/profiles/dma.toml`, `mmio-unmap.toml`); the labels are for a person reading a log.
fn task_label(id: crate::task::TaskId, image_id: ImageId) -> &'static str {
    if id.index == 0 {
        return "idle";
    }
    image_label(image_id)
}

fn image_label(image_id: ImageId) -> &'static str {
    match image_id {
        ImageId::INIT => "init",
        ImageId::CONFIGD => "configd",
        ImageId::CAP_BROKER => "cap-broker",
        ImageId::AUDITD => "auditd",
        ImageId::SERVICE_MANAGER => "service-manager",
        ImageId::SAMPLE_SERVICE => "sample-service",
        ImageId::SEMANTIC_STREAM => "semantic-stream",
        ImageId::PROXY_TEXT => "proxy-text",
        ImageId::DEVMGR => "devmgr",
        ImageId::DRIVER_VIRTIO_BLK => "driver-virtio-blk",
        ImageId::STORAGED => "storaged",
        ImageId::BOOTCTL => "bootctl",
        ImageId::UPGRADED => "upgraded",
        ImageId::POWERD => "powerd",
        ImageId::VERIFYD => "verifyd",
        ImageId::ROOTFSD => "rootfsd",
        ImageId::SNAPSHOTD => "snapshotd",
        ImageId::MEASUREDD => "measuredd",
        ImageId::ATTESTD => "attestd",
        ImageId::RECOVERYD => "recoveryd",
        ImageId::NEG_TEST => "neg-test",
        ImageId::SVC_TIMEOUT => "svc-timeout",
        ImageId::SVC_FAULT => "svc-fault",
        ImageId::DRIVER_VIRTIO_NET => "driver-virtio-net",
        ImageId::NETD => "netd",
        ImageId::SECURE_TRANSPORTD => "secure-transportd",
        ImageId::DIAGNOSTICSD => "diagnosticsd",
        ImageId::IDENTITYD => "identityd",
        ImageId::SUMMARYD => "summaryd",
        ImageId::SYNCD => "syncd",
        ImageId::DRIVER_UART => "driver-uart",
        ImageId::PROXY_BRAILLE => "proxy-braille",
        ImageId::SVC_PRESENTATION_FAULT => "svc-presentation-fault",
        _ => "task",
    }
}

/// **The kernel prints no test marker** (RFC-0.57-002 Amendment 8, E-198, criterion 26). It used to print `TEST:M8:PASS` when `upgraded`
/// exited -- before `measuredd`, `attestd` or `recoveryd` was started -- and `TEST:V0.4-NET:PASS`, `TEST:V0.5-PLATFORM:PASS` and
/// `TEST:V0.7-SYNC:PASS` when `netd`, `devmgr` and `syncd` exited with status 0, which two of the three do on every boot and nothing else. A marker
/// is a statement about the boot, and the kernel knows only that a task ended. `TEST:M7:PASS` and `TEST:M8:PASS` are `init`'s, printed where
/// `init` has done what they name. (The exit latch and the table scans that served those markers went with them.)
///
/// What the kernel does know, and a person or `boot-loop` needs, is that `init` -- the task that runs the boot -- ended and did not end well:
/// it exited with a non-zero status, or it faulted. Said once, at that event, in words that are not a test's.
fn say_init_did_not_finish(image_id: ImageId) {
    if image_id == ImageId::INIT {
        crate::kprintln!("{INIT_DID_NOT_EXIT_CLEANLY}");
    }
}

/// The line [`say_init_did_not_finish`] prints. `fjell-tools` reads it (`boot-loop`) and forbids it in every tier's log (`qemu_run`); a host test
/// there holds the three to this one string.
pub const INIT_DID_NOT_EXIT_CLEANLY: &str =
    "kernel: init did not exit cleanly; the boot did not complete";

/// Return the index of the currently running task (used by M4 syscall dispatch).
///
/// [`current_task_idx`] is the same, with `None` turned into 0 (`task_label` reads 0 as idle).
/// The running task's table index, or `None` when there is no current task.
/// Unlike [`current_task_idx`] this does not report 0 for "none" (RFC-0.34-002 D4).
pub fn current_task_index() -> Option<usize> {
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, sched, _, _) = unsafe { crate::get_kernel_state() };
    sched.current().map(|id| id.index as usize)
}

/// The running task's **real** `TaskId` (index and generation) -- what an owner comparison needs (RFC-0.49-001 D3).
pub fn current_task_id() -> crate::task::TaskId {
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, sched, _, _) = unsafe { crate::get_kernel_state() };
    // RFC-0.49-001 D3: the running task's **real** id (index *and* generation), as the scheduler holds it. Every syscall
    // handler runs on behalf of `sched.current()`, so the fallback -- the idle task, which is never destroyed and whose
    // generation is 0 -- is unreachable from a syscall; it exists so this is not an `Option` at every call site.
    sched.current().unwrap_or(crate::task::TaskId::new(0, 0))
}

pub fn current_task_idx() -> usize {
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, sched, _, _) = unsafe { crate::get_kernel_state() };
    sched.current().map(|id| id.index as usize).unwrap_or(0)
}
