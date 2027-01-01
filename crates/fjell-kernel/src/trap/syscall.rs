#![allow(dead_code)]
//! Syscall dispatch and individual syscall handlers.
//!
//! Invariants (TRAP-*):
//!   TRAP-001  sepc is advanced by 4 after every ecall.
//!   TRAP-002  Unknown syscall → SysError::UnknownSyscall, no panic.

use crate::task::tcb::{BlockReason, REG_A0, REG_A1, REG_A2, REG_A3, REG_A7, TaskState, TrapFrame};
use fjell_abi::{error::SysError, syscall::SyscallNumber};

/// Dispatch a syscall.
///
/// Reads `a7` from the trap frame, routes to the appropriate handler, then
/// advances `sepc` by 4 (TRAP-001).
pub fn handle_syscall(tf: &mut TrapFrame) {
    let nr = tf.gpr[REG_A7];

    match SyscallNumber::from_usize(nr) {
        Some(SyscallNumber::Yield)      => sys_yield(tf),
        Some(SyscallNumber::Exit)       => sys_exit(tf),
        Some(SyscallNumber::DebugWrite) => sys_debug_write(tf),
        // M3 capability syscalls
        Some(SyscallNumber::CapCopy) |
        Some(SyscallNumber::CapMint) |
        Some(SyscallNumber::CapDelete) |
        Some(SyscallNumber::CapInspect) |
        Some(SyscallNumber::CapDrop)    |
        Some(SyscallNumber::CapBindLease) |
        // RFC-0.45-002: the broker's runtime install (E-123).
        Some(SyscallNumber::CapInstall) |
        // M3 IPC syscalls
        Some(SyscallNumber::IpcSend) |
        Some(SyscallNumber::IpcRecv) |
        Some(SyscallNumber::IpcCall) |
        Some(SyscallNumber::IpcReply)   => dispatch_m3(tf, nr),
        Some(SyscallNumber::IpcTryRecv)  => dispatch_ipc_try_recv(tf),
        // M4 task syscalls
        Some(SyscallNumber::TaskSpawn)  => dispatch_task_spawn(tf),
        Some(SyscallNumber::TaskStart)  => dispatch_task_start(tf),
        Some(SyscallNumber::TaskStatus) => dispatch_task_status(tf),
        Some(SyscallNumber::TaskKill) => dispatch_task_kill(tf),
        Some(SyscallNumber::MmioUnmap) => sys_mmio_unmap(tf),
        // M4 lease syscalls
        Some(SyscallNumber::LeaseCreate)  => dispatch_lease_create(tf),
        Some(SyscallNumber::LeaseRevoke)  => dispatch_lease_revoke(tf),
        Some(SyscallNumber::LeaseInspect) => dispatch_lease_inspect(tf),
        // M4 audit
        Some(SyscallNumber::AuditDrain)   => sys_audit_drain(tf),
        Some(SyscallNumber::AuditWait)    => sys_audit_wait(tf),
        // M6 device / MMIO / DMA
        Some(SyscallNumber::PlatformInfoGet) => sys_platform_info_get(tf),
        Some(SyscallNumber::MmioMap)         => sys_mmio_map(tf),
        Some(SyscallNumber::DmaAlloc)        => sys_dma_alloc(tf),
        Some(SyscallNumber::DmaRevoke)       => sys_dma_revoke(tf),
        // RFC-0.25-001: external interrupt plane
        Some(SyscallNumber::IrqBind)         => sys_irq_bind(tf),
        Some(SyscallNumber::IrqWait)         => sys_irq_wait(tf),
        Some(SyscallNumber::IrqAck)          => sys_irq_ack(tf),
        // RFC-0.33-001 D8: platform reset.
        Some(SyscallNumber::PlatformReboot)  => sys_platform_reboot(tf),
        // RFC-0.42-002: read the monotone clock.
        Some(SyscallNumber::ClockNow)        => sys_clock_now(tf),
        // DebugWrite handled before
        Some(_) | None => {
            // TRAP-002: unknown syscall is not a kernel panic.
            tf.gpr[REG_A0] = SysError::UnknownSyscall as isize as usize;
            // Record in audit ring if available. A refusal: one that repeats is counted (RFC-0.57-012 D5).
            crate::audit::ring::AUDIT.refused(
                crate::audit::ring::AuditKind::UnknownSyscall,
                nr,
                0,
                SysError::UnknownSyscall as isize,
            );
        }
    }

    // Advance past the ecall instruction (TRAP-001).
    tf.sepc = tf.sepc.wrapping_add(4);
}

// ── Individual syscall implementations ───────────────────────────────────────

// ── The kernel's three entries to the funnel (RFC-0.47-001) ──────────────────────────────────

/// The lease table, as the checker the funnel consults.
///
/// The one place the three `*_on_ct` wrappers below reach the table, so the justification is written once.
fn lease_checker() -> &'static dyn fjell_cap::slot::LeaseChecker {
    // SAFETY: category=kernel-global-mutable the kernel is single-hart and a syscall runs to completion with
    // the trap handler's interrupts masked, so no other path holds `&mut LeaseTable` while this runs; the
    // funnel only calls `check_active(&self, ..)` on it, so the reference is used shared and not retained
    // past the call that receives it.
    let lt = unsafe { crate::get_lease_table() };
    lt
}

/// Map the funnel's error to the ABI. **There is one map**: `CapError::to_sys_error` (RFC 031 §"Syscall-visible error mapping"). An
/// earlier revision of this file carried a second table that collapsed invalid, stale and empty handles
/// to `InvalidCap` and sent every error it did not name to `PermissionDenied`; it is deleted (E-126, F6).
fn abi(e: fjell_cap::rights::CapError) -> SysError {
    e.to_sys_error()
}

/// Handle-based capability enforcement for an operation **about a kind of object** (RFC 048, RFC 031 §"Proposed fix"):
/// all seven checks through [`fjell_cap::enforcement::require_cap`].
///
/// `required_scope = None` skips the scope check (used for creation ops where no target object exists yet).
pub(crate) fn require_cap_on_ct(
    ct: &crate::cap::table::CapTable,
    tidx: usize,
    handle: fjell_cap::handle::CapHandle,
    expected_kind: fjell_cap::CapKind,
    required_rights: fjell_cap::CapRights,
    required_scope: Option<&fjell_cap::rights::ObjectScope>,
) -> Result<(), SysError> {
    let cs = ct.cspace(tidx).ok_or(SysError::InternalError)?;
    fjell_cap::enforcement::require_cap(
        cs,
        handle,
        expected_kind,
        required_rights,
        required_scope,
        lease_checker(),
    )
    .map(|_| ())
    .map_err(abi)
}

/// [`require_cap_on_ct`] for an operation that acts on a capability **whatever kind it is**
/// (`cap_copy`, `cap_mint`, `cap_inspect`): step 4 is skipped, nothing else.
pub(crate) fn require_cap_any_kind_on_ct(
    ct: &crate::cap::table::CapTable,
    tidx: usize,
    handle: fjell_cap::handle::CapHandle,
    required_rights: fjell_cap::CapRights,
) -> Result<(), SysError> {
    let cs = ct.cspace(tidx).ok_or(SysError::InternalError)?;
    fjell_cap::enforcement::require_cap_any_kind(cs, handle, required_rights, None, lease_checker())
        .map(|_| ())
        .map_err(abi)
}

/// Authority **by possession** (`sys_cap_bind_lease`): the caller holds an `Active` capability of `kind`
/// with `required_rights` and a live lease. See [`fjell_cap::enforcement::require_held`].
pub(crate) fn require_held_on_ct(
    ct: &crate::cap::table::CapTable,
    tidx: usize,
    kind: fjell_cap::CapKind,
    required_rights: fjell_cap::CapRights,
) -> Result<(), SysError> {
    let cs = ct.cspace(tidx).ok_or(SysError::InternalError)?;
    fjell_cap::enforcement::require_held(cs, kind, required_rights, lease_checker())
        .map(|_| ())
        .map_err(abi)
}

/// `sys_yield` — voluntarily relinquish the CPU.
///
/// The actual task switch happens in `schedule_next`, which `trap_dispatch`
/// calls after this handler returns; this handler just marks the intent.
fn sys_yield(tf: &mut TrapFrame) {
    // Signal to `schedule_next` that a yield was requested; a0 = Ok is the
    // result handed back to the caller.
    tf.gpr[REG_A0] = SysError::Ok as usize;
    // `schedule_next` detects the yield through the YIELD_REQUESTED flag.
    YIELD_REQUESTED.store(true);
}

/// `sys_exit` — terminate the calling task.
fn sys_exit(tf: &mut TrapFrame) {
    let code = tf.gpr[10] as i32; // a0 = exit code
    tf.gpr[REG_A0] = SysError::Ok as usize;
    EXIT_CODE.store(code);
    EXIT_REQUESTED.store(true);
}

// `sys_debug_write(a0=byte)` — write one byte to UART (smoke-test helper).
//
// Used by `fjell_syscall::sys_debug_write_byte` in user-space services.
// ── Per-task debug-write line buffering ───────────────────────────────────────
//
// `sys_debug_write` is a per-byte syscall (one byte per ecall). Without
// buffering, a timer preemption between two bytes interleaves another task's
// console output mid-line, shredding QEMU test markers (architect review
// v0.18 follow-up: marker atomicity for the negative-test profiles).
//
// Bytes are accumulated per task and flushed as one atomic UART write
// (interrupts masked) when a newline arrives, when the line buffer fills, or —
// RFC-0.34-002 — when the task **leaves**. Single-hart Cell/UnsafeCell pattern,
// same as `Flag` below.
//
// **What a reader of the console can rely on (RFC-0.34-002 D2, D3, D4):**
//
// * A line is **never shown as two without saying so.** A line longer than
//   `DBG_LINE` (160 bytes) is split; the chunk ends `[cont]` and the next begins
//   `[cont]`. The bound is a bound, not a promise of one line per write: a
//   presentation that writes more than 160 bytes to the console will be cut, and
//   says so (`docs/src/releasing/v1-limitations.md`).
// * A task's partial line is **flushed when it leaves** (exit or fault), ending
//   `[cut]`, so a dying task's last words are shown, and its slot is never left
//   holding bytes for whoever occupies it next. (A destroyed
//   task's slot is reused, `task/destroy.rs`: without the flush its words would be
//   lost silently, or shown as the next occupant's.)
// * An index outside the table **fails** the write; it is never folded onto
//   another task's buffer with `%`.
//
// ## Why flushing on the exit path is sound (the single-hart argument, re-made)
//
// The argument that makes the buffer safe is: single hart, and a line reaches the
// UART only inside `debug_flush`, which masks `SSTATUS.SIE` for the whole byte
// loop — so no line is ever *open* on the UART while another task runs. The exit
// path is a new caller of that argument and it holds for the same reasons:
// (1) `debug_leave` runs in `schedule_next`, in trap context, on the one hart, so
// nothing else is executing; (2) it touches only the *leaving* task's slot, and that
// task is not running, so no concurrent `sys_debug_write` can be appending to it;
// (3) it emits through the same `debug_flush`, so the UART write is atomic exactly
// as a newline-triggered one is — it cannot land inside another task's line because
// no other task's line is ever partly written.

const DBG_TASKS: usize = crate::task::tcb::MAX_TASKS;
const DBG_LINE: usize = 160;
/// Ends a chunk of a line that continues, and begins the chunk that continues it.
const DBG_CONT: &[u8] = b"[cont]";
/// Ends a task's partial line when the task leaves before ending it.
const DBG_CUT: &[u8] = b"[cut]";

struct DebugLineBufs {
    len: [core::cell::Cell<usize>; DBG_TASKS],
    /// The slot's previous chunk ended in a split, so this one starts `[cont]`.
    continued: [core::cell::Cell<bool>; DBG_TASKS],
    buf: core::cell::UnsafeCell<[[u8; DBG_LINE]; DBG_TASKS]>,
}
// SAFETY: category=kernel-global-mutable single-hart; accessed only from the
// syscall handler and the exit path with interrupts implicitly serialised per task.
unsafe impl Sync for DebugLineBufs {}

#[allow(clippy::declare_interior_mutable_const)]
const ZERO_LEN: core::cell::Cell<usize> = core::cell::Cell::new(0);
#[allow(clippy::declare_interior_mutable_const)]
const NOT_CONT: core::cell::Cell<bool> = core::cell::Cell::new(false);
static DEBUG_LINES: DebugLineBufs = DebugLineBufs {
    len: [ZERO_LEN; DBG_TASKS],
    continued: [NOT_CONT; DBG_TASKS],
    buf: core::cell::UnsafeCell::new([[0u8; DBG_LINE]; DBG_TASKS]),
};

/// Flush one task's buffered bytes to the UART as a single atomic write: a
/// `[cont]` prefix if the previous chunk was split, the bytes, then `tail`
/// (empty when the bytes end their line with `\n`; `[cont]\n` for a split;
/// `[cut]\n` for a task that left mid-line).
fn debug_flush(slot: usize, tail: &[u8]) {
    let n = DEBUG_LINES.len[slot].get();
    if n == 0 {
        return;
    }
    let prefix: &[u8] = if DEBUG_LINES.continued[slot].get() {
        DBG_CONT
    } else {
        b""
    };
    // Mask SSTATUS.SIE so the byte loop cannot be preempted mid-line
    // (mirrors console::_print; single hart, so masking suffices).
    // SAFETY: category=csr-asm single hart; SIE masked for the
    // critical section so no preemption interleaves the UART write.
    let saved = unsafe {
        let s = crate::arch::riscv64::csr::read_sstatus();
        crate::arch::riscv64::csr::write_sstatus(s & !(1 << 1));
        s
    };
    // SAFETY: category=mmio-access UART PA is identity-mapped; single hart
    // with preemption masked above, so no concurrent writer.
    unsafe {
        let lines = &*DEBUG_LINES.buf.get();
        for &b in prefix.iter().chain(&lines[slot][..n]).chain(tail) {
            // MMIO-ORDER: device_kick
            (0x1000_0000usize as *mut u8).write_volatile(b);
        }
    }
    // SAFETY: category=csr-asm restore the caller's SIE state.
    unsafe {
        if saved & (1 << 1) != 0 {
            let s = crate::arch::riscv64::csr::read_sstatus();
            crate::arch::riscv64::csr::write_sstatus(s | (1 << 1));
        }
    }
    DEBUG_LINES.len[slot].set(0);
    DEBUG_LINES.continued[slot].set(tail == DBG_CONT_TAIL);
}

/// The tail of a split chunk: `[cont]` and a newline.
const DBG_CONT_TAIL: &[u8] = b"[cont]\n";
const DBG_CUT_TAIL: &[u8] = b"[cut]\n";

/// A task is leaving (exit or fault): resolve its slot **now** (RFC-0.34-002 D2).
/// Whatever it had not ended with a newline is shown, ending `[cut]`, and the slot
/// is left empty and not-continued. The safety argument for calling this from the
/// exit path is in this section's header.
pub(crate) fn debug_leave(idx: usize) {
    if idx >= DBG_TASKS {
        return; // such a task could never have written (the write fails, D4)
    }
    debug_flush(idx, DBG_CUT_TAIL);
    DEBUG_LINES.continued[idx].set(false);
}

fn sys_debug_write(tf: &mut TrapFrame) {
    let b = tf.gpr[REG_A0] as u8;
    // RFC-0.34-002 D4: the index must be a real slot. It used to be
    // `current_task_idx() % DBG_TASKS`, which turned an out-of-range index — and a
    // missing current task, which `current_task_idx` reports as 0 — into an alias
    // of another task's buffer. Either is a bug to surface, not to fold.
    let slot = match crate::trap::dispatch::current_task_index() {
        Some(i) if i < DBG_TASKS => i,
        other => {
            static REPORTED: Flag = Flag::new();
            if !REPORTED.load() {
                REPORTED.store(true);
                crate::kprintln!(
                    "kernel: sys_debug_write refused: task index {:?} is outside the {}-slot console table",
                    other,
                    DBG_TASKS
                );
            }
            tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
            return;
        }
    };
    let n = DEBUG_LINES.len[slot].get();
    // SAFETY: category=kernel-global-mutable single-hart; only this handler and
    // `debug_leave` touch the per-task line buffer, `slot < DBG_TASKS` is checked
    // above and `n < DBG_LINE` because a full line is flushed the moment it fills.
    unsafe {
        (*DEBUG_LINES.buf.get())[slot][n] = b;
    }
    DEBUG_LINES.len[slot].set(n + 1);
    if b == b'\n' {
        debug_flush(slot, b"");
        DEBUG_LINES.continued[slot].set(false);
    } else if n + 1 == DBG_LINE {
        debug_flush(slot, DBG_CONT_TAIL);
    }
    tf.gpr[REG_A0] = SysError::Ok as usize;
}

// ── Shared state between syscall handler and `schedule_next` ─────────────────

/// Simple non-atomic flag (single-hart M2; no concurrency).
pub(crate) struct Flag(core::cell::Cell<bool>);
// SAFETY: category=kernel-global-mutable single-hart, no concurrent access in M2.
unsafe impl Sync for Flag {}
impl Flag {
    pub(crate) const fn new() -> Self {
        Flag(core::cell::Cell::new(false))
    }
    pub(crate) fn store(&self, v: bool) {
        self.0.set(v);
    }
    pub(crate) fn load(&self) -> bool {
        self.0.get()
    }
    pub(crate) fn take(&self) -> bool {
        let v = self.0.get();
        self.0.set(false);
        v
    }
}

pub(crate) struct I32Cell(core::cell::Cell<i32>);
// SAFETY: category=kernel-global-mutable single-hart.
unsafe impl Sync for I32Cell {}
impl I32Cell {
    const fn new() -> Self {
        I32Cell(core::cell::Cell::new(0))
    }
    fn store(&self, v: i32) {
        self.0.set(v);
    }
    fn load(&self) -> i32 {
        self.0.get()
    }
}

pub(crate) static YIELD_REQUESTED: Flag = Flag::new();
pub(crate) static EXIT_REQUESTED: Flag = Flag::new();
pub(crate) static EXIT_CODE: I32Cell = I32Cell::new();

/// Called by the timer handler to request a preemptive yield.
pub fn request_yield() {
    YIELD_REQUESTED.store(true);
}
/// Called by trap_dispatch to check if the current task yielded.
pub fn take_yield() -> bool {
    YIELD_REQUESTED.take()
}
/// Called by `schedule_next` to check if the current task exited.
pub fn take_exit() -> Option<i32> {
    if EXIT_REQUESTED.take() {
        Some(EXIT_CODE.load())
    } else {
        None
    }
}

// ── M3 syscall dispatcher ─────────────────────────────────────────────────────

fn dispatch_m3(tf: &mut TrapFrame, nr: usize) {
    use crate::cap::syscall::*;
    use fjell_abi::syscall::SyscallNumber;

    // Get kernel state — SAFETY: single-hart, initialised before first trap.
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, sched, ct, et) = unsafe { crate::get_kernel_state() };

    // The calling task's index is the scheduler's current() task.
    // (It is not read from sscratch → TrapFrame ptr.)
    let cur_id = crate::trap::dispatch::current_task_id();
    let tidx = cur_id.index as usize;

    match SyscallNumber::from_usize(nr) {
        Some(SyscallNumber::CapCopy) => sys_cap_copy(tf, tidx, ct),
        Some(SyscallNumber::CapMint) => sys_cap_mint(tf, tidx, ct),
        Some(SyscallNumber::CapDelete) => sys_cap_delete(tf, tidx, ct),
        Some(SyscallNumber::CapInspect) => sys_cap_inspect(tf, tidx, ct),
        Some(SyscallNumber::CapDrop) => sys_cap_drop(tf, tidx, ct),
        Some(SyscallNumber::CapBindLease) => sys_cap_bind_lease(tf, tidx, ct),
        Some(SyscallNumber::CapInstall) => sys_cap_install(tf, tidx, ct, table, et),
        Some(SyscallNumber::IpcSend) => sys_ipc_send(tf, tidx, ct, et, table, sched, cur_id),
        Some(SyscallNumber::IpcRecv) => sys_ipc_recv(tf, tidx, ct, et, table, sched, cur_id),
        Some(SyscallNumber::IpcCall) => sys_ipc_call(tf, tidx, ct, et, table, sched, cur_id),
        Some(SyscallNumber::IpcReply) => sys_ipc_reply(tf, tidx, ct, table, sched),
        _ => { /* already handled in caller */ }
    }
}

// ── M4 syscall handlers ───────────────────────────────────────────────────────

/// `sys_task_spawn(a0=cap_handle, a1=image_id) -> a0=status, a1=task_handle, a2=boot_lease`
/// Requires `CapKind::TaskCreate` capability (RFC 004).
/// RFC 048: handle-based ABI; a2 is the boot lease the spawner owns (RFC-0.48-001).
pub fn sys_task_spawn(
    tf: &mut TrapFrame,
    table: &mut crate::task::tcb::TaskTable,
    sched: &mut crate::task::scheduler::Scheduler,
    kernel_root: crate::mm::frame_alloc::PhysFrame,
    fa: *mut crate::mm::frame_alloc::FrameAllocator<'static>,
    ct: &crate::cap::table::CapTable,
    tidx: usize,
) {
    use crate::task::spawn::spawn;
    use fjell_abi::service::ImageId;
    // RFC 048: require TaskCreate capability via handle in a0.
    let cap_h = fjell_cap::handle::CapHandle(tf.gpr[REG_A0] as u32);
    let image_id = ImageId(tf.gpr[REG_A1] as u16);
    // RFC-0.51-001 D8: the **image is the scope**. This used to pass `None`, and the funnel does not consult a capability's scope when
    // none is requested -- so every `TaskCreate` holder could spawn every image (`neg-test`, with `LEASE_REVOKE_ANY` and a `Reboot`
    // capability, included). `init` and `neg-test` hold `Any`, which satisfies every image (pinned by a test in `fjell-cap`);
    // `service-manager` holds one `Object(image)` per restartable image and nothing else.
    let req_scope = fjell_cap::rights::ObjectScope::Object(image_id.0 as u32);
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        fjell_cap::CapKind::TaskCreate,
        fjell_cap::CapRights::TASK_CREATE,
        Some(&req_scope),
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }
    // SAFETY: category=raw-pointer-deref `fa` is the kernel frame allocator's static pointer, passed down by `dispatch_task_spawn`; single hart; no concurrent access.
    let fa_ref = unsafe { &mut *fa };
    // RFC-0.48-001: the new task's boot lease is owned by the caller -- the spawner -- who is told its id.
    let spawner = crate::trap::dispatch::current_task_id();
    // RFC-0.51-001 D8: the spawn quota, **before** the boot lease is created or a frame is taken. Keyed by the *spawner's image*; the
    // count is the `Active` boot leases it owns, which the death path revokes, so it falls when a child dies. A holder whose image has
    // no entry is refused (fail-closed; `capability-topology` fails the tree that grants `TaskCreate` to one).
    {
        use fjell_abi::spawn::{SpawnBound, spawn_allowed, spawn_bound};
        let spawner_image = table.get(spawner).map(|t| t.image_id);
        // SAFETY: category=kernel-global-mutable lease table single-threaded; the reference is dropped before `spawn` takes its own.
        let live = unsafe { crate::get_lease_table() }.live_boot_children(spawner);
        match spawner_image.and_then(spawn_bound) {
            None => {
                crate::kprintln!(
                    "kernel: task spawn refused for task#{}: its image has no spawn-quota entry (a TaskCreate holder must have one)",
                    spawner.index
                );
                tf.gpr[REG_A0] = SysError::PermissionDenied as isize as usize;
                return;
            }
            Some(bound) if !spawn_allowed(live, bound) => {
                crate::kprintln!(
                    "kernel: task spawn refused for task#{}: this spawner is at its share (error -47); it has {} live children, its bound is {:?}",
                    spawner.index,
                    live,
                    bound
                );
                tf.gpr[REG_A0] = SysError::TaskQuotaExceeded as isize as usize;
                return;
            }
            Some(SpawnBound::TableOnly) => {}
            Some(SpawnBound::Max(max)) => {
                // RFC-0.51-001 D8/N1: for a **bounded** spawner, say what the count was and what the allocator had, at every spawn. The
                // count is read from the lease table, which the death path revokes from -- so across a restart loop the "before" figure
                // returns to 0 each cycle (shown, not argued), and the allocator's free count is the same at the first cycle and the
                // last (the profile requires it: `expect_steady`).
                crate::kprintln!(
                    "kernel: bounded spawn by task#{}: {} live children before, {} of {} after; allocator free frames {}",
                    spawner.index,
                    live,
                    live + 1,
                    max,
                    fa_ref.free_count()
                );
            }
        }
    }
    match spawn(image_id, table, sched, kernel_root, fa_ref, spawner) {
        Ok((tid, boot_lease)) => {
            // RFC 010: encode (index, generation) into a single u32 handle.
            // handle = index | (generation << 16)
            let handle = (tid.index as u32) | ((tid.generation as u32) << 16);
            tf.gpr[REG_A0] = 0; // SysError::Ok
            tf.gpr[REG_A1] = handle as usize; // task handle
            tf.gpr[REG_A2] = boot_lease.0 as usize; // RFC-0.48-001: the boot lease, which the spawner owns
        }
        Err(e) => {
            tf.gpr[REG_A0] = e as isize as usize;
        }
    }
}

/// `sys_task_start(a0=cap_handle, a1=task_handle, a2=entry_pc, a3=stack_top)` — RFC 048.
pub fn sys_task_start(
    tf: &mut TrapFrame,
    table: &mut crate::task::tcb::TaskTable,
    sched: &mut crate::task::scheduler::Scheduler,
    ct: &crate::cap::table::CapTable,
    tidx: usize,
) {
    use crate::task::TaskId;
    use crate::task::tcb::TaskState;
    use fjell_abi::error::SysError;
    use fjell_cap::rights::ObjectScope;
    // RFC 048: decode target task handle from a1; scope-check the TaskControl cap.
    let cap_h = fjell_cap::handle::CapHandle(tf.gpr[REG_A0] as u32);
    let raw = tf.gpr[REG_A1] as u32;
    let index = (raw & 0xFFFF) as u16;
    let generation = (raw >> 16) as u16;
    let target_tid = TaskId::new(index, generation);
    let req_scope = ObjectScope::Task(target_tid);
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        fjell_cap::CapKind::TaskControl,
        fjell_cap::CapRights::TASK_START,
        Some(&req_scope),
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }
    let entry = tf.gpr[REG_A2]; // a2
    let stack = tf.gpr[REG_A3]; // a3

    // RFC 022: validate entry_pc and stack_top are in user address range.
    // Kernel RAM starts at RAM_BASE = 0x8000_0000; user code must be below it.
    const USER_ADDR_MAX: usize = crate::platform::qemu_virt::RAM_BASE;
    if entry != 0 && (entry >= USER_ADDR_MAX || entry < 0x1000) {
        tf.gpr[REG_A0] = SysError::InvalidCap as isize as usize;
        return;
    }
    if stack != 0 && (stack >= USER_ADDR_MAX || stack < 0x2000) {
        tf.gpr[REG_A0] = SysError::InvalidCap as isize as usize;
        return;
    }

    let tid = TaskId::new(index, generation);
    match table.get_mut(tid) {
        Some(task) => {
            if task.state != TaskState::Created {
                tf.gpr[REG_A0] = SysError::PermissionDenied as isize as usize;
                return;
            }
            if entry != 0 {
                task.trap_frame.sepc = entry;
            }
            if stack != 0 {
                task.trap_frame.gpr[2] = stack;
            }
            task.state = TaskState::Runnable;
            // RFC-0.26-001 (closes E-018): the initial enqueue now uses the
            // task's own stored priority — the same source `schedule_next`'s
            // yield path already uses for every later re-enqueue — instead
            // of a disconnected hardcoded literal. See rfcs/answers/
            // RFC-0.26-001-scheduler-priority-unification-investigation.md
            // for why the previous literal happening to disagree with
            // `task/spawn.rs`'s own (also-wrong) constant was load-bearing.
            let priority = task.priority;
            sched.enqueue_runnable(tid, priority);
            tf.gpr[REG_A0] = 0;
        }
        None => {
            tf.gpr[REG_A0] = SysError::InvalidCap as isize as usize;
        }
    }
}

/// `sys_task_status(a0=cap_handle, a1=task_handle) -> a0=lifecycle_byte` — RFC 048.
pub fn sys_task_status(
    tf: &mut TrapFrame,
    table: &crate::task::tcb::TaskTable,
    ct: &crate::cap::table::CapTable,
    tidx: usize,
) {
    use crate::task::TaskId;
    use crate::task::tcb::TaskState;
    use fjell_abi::error::SysError;
    use fjell_abi::service::TaskLifecycle;
    use fjell_cap::rights::ObjectScope;
    // RFC 048: handle-based TaskControl check with Task-scope validation.
    let cap_h = fjell_cap::handle::CapHandle(tf.gpr[REG_A0] as u32);
    let raw = tf.gpr[REG_A1] as u32;
    let tid = TaskId::new((raw & 0xFFFF) as u16, (raw >> 16) as u16);
    let req_scope = ObjectScope::Task(tid);
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        fjell_cap::CapKind::TaskControl,
        fjell_cap::CapRights::TASK_STATUS,
        Some(&req_scope),
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }
    match table.get(tid) {
        Some(task) => {
            let lc = match task.state {
                TaskState::Empty => {
                    tf.gpr[REG_A0] = SysError::InvalidCap as isize as usize;
                    return;
                }
                TaskState::Created => TaskLifecycle::Created,
                TaskState::Runnable => TaskLifecycle::Runnable,
                TaskState::Running => TaskLifecycle::Running,
                TaskState::Blocked(_) => TaskLifecycle::Blocked,
                TaskState::Exited(_) => TaskLifecycle::Exited,
                TaskState::Faulted(_) => TaskLifecycle::Faulted,
            };
            tf.gpr[REG_A0] = lc as usize;
        }
        None => {
            tf.gpr[REG_A0] = SysError::InvalidCap as isize as usize;
        }
    }
}

/// `sys_task_kill(a0=cap_handle, a1=task_handle) -> a0=status` -- RFC-0.49-001.
///
/// **Destroys** the target: afterwards its id names nothing. A live task is stopped and everything the kernel held on its
/// behalf is taken back; a task that already exited or faulted has only its slot released (its verdict stays readable by
/// `sys_task_status` until this call -- read it first). Through the funnel: a `TaskControl` capability carrying `TASK_KILL`,
/// scope `Task(target)`. **Refused:** the caller itself (`sys_exit` is that verb) and the idle task, `PermissionDenied`; a
/// stale or never-issued handle, `InvalidCap`.
pub fn sys_task_kill(tf: &mut TrapFrame, ct: &crate::cap::table::CapTable, tidx: usize) {
    use crate::task::TaskId;
    use fjell_cap::rights::ObjectScope;
    let cap_h = fjell_cap::handle::CapHandle(tf.gpr[REG_A0] as u32);
    let raw = tf.gpr[REG_A1] as u32;
    let target = TaskId::new((raw & 0xFFFF) as u16, (raw >> 16) as u16);
    let req_scope = ObjectScope::Task(target);
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        fjell_cap::CapKind::TaskControl,
        fjell_cap::CapRights::TASK_KILL,
        Some(&req_scope),
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }
    let caller = crate::trap::dispatch::current_task_id();
    tf.gpr[REG_A0] = match crate::task::destroy::destroy_task(target, caller) {
        Ok(_) => 0,
        Err(e) => e as isize as usize,
    };
}

/// `sys_lease_create(a0=cap_handle, a1=flags) -> a0=ok, a1=LeaseId` — RFC 048.
pub fn sys_lease_create(
    tf: &mut TrapFrame,
    lt: &mut crate::lease::LeaseTable,
    ct: &crate::cap::table::CapTable,
    tidx: usize,
) {
    // RFC 048: handle-based LeaseAdmin check; no scope (creation, no target yet).
    let cap_h = fjell_cap::handle::CapHandle(tf.gpr[REG_A0] as u32);
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        fjell_cap::CapKind::LeaseAdmin,
        fjell_cap::CapRights::LEASE_CREATE,
        None,
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }
    let flags = tf.gpr[REG_A1] as u32;
    // RFC-0.49-001 D3: the owner is the caller's REAL id, so a lease cannot be inherited by a later occupant of its slot.
    let owner = crate::trap::dispatch::current_task_id();
    match lt.create(owner, flags) {
        Ok(id) => {
            tf.gpr[REG_A0] = 0;
            tf.gpr[REG_A1] = id.0 as usize;
        }
        Err(e) => {
            tf.gpr[REG_A0] = e as isize as usize;
        }
    }
}

/// `sys_lease_revoke(a0=cap_handle, a1=lease_id) -> a0=ok, a1=new_epoch` — RFC 048.
pub fn sys_lease_revoke(
    tf: &mut TrapFrame,
    lt: &mut crate::lease::LeaseTable,
    ct: &crate::cap::table::CapTable,
    tidx: usize,
) {
    // RFC 048: handle-based LeaseAdmin check with Lease-scope validation.
    use fjell_abi::lease::LeaseId;
    use fjell_cap::rights::ObjectScope;
    let cap_h = fjell_cap::handle::CapHandle(tf.gpr[REG_A0] as u32);
    let id = LeaseId(tf.gpr[REG_A1] as u32);
    let req_scope = ObjectScope::Lease(id);
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        fjell_cap::CapKind::LeaseAdmin,
        fjell_cap::CapRights::LEASE_REVOKE,
        Some(&req_scope),
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }
    // RFC-0.46-003: the kernel asks who owns the lease. The scope check above is unusable for a
    // runtime-created lease (every `LeaseAdmin` grant is `ObjectScope::Any`), so ownership is the
    // bound: the owner may revoke; a non-owner only with `LEASE_REVOKE_ANY` on the capability it
    // presents. Asked *after* the capability check, so a caller without authority learns nothing
    // about a lease -- not even who owns it (RFC-0.42-001 R2's order).
    let owner = match lt.owner(id) {
        Ok(o) => o,
        Err(e) => {
            // No such lease: the same `InvalidCap` `revoke` would have given.
            tf.gpr[REG_A0] = e as isize as usize;
            return;
        }
    };
    let caller_owns = owner == crate::trap::dispatch::current_task_id();
    let rights = ct
        .cspace(tidx)
        .and_then(|cs| cs.get(cap_h).ok())
        .map(|c| c.rights)
        .unwrap_or(fjell_cap::CapRights::NONE);
    if let Err(e) = fjell_cap::lease_revoke::revoke_permitted(caller_owns, rights) {
        tf.gpr[REG_A0] = e as isize as usize;
        crate::audit::ring::AUDIT.refused(
            crate::audit::ring::AuditKind::LeaseRevokeRejected,
            id.0 as usize,
            owner.index as usize,
            e as isize,
        );
        return;
    }
    match lt.revoke(id) {
        Ok(ep) => {
            tf.gpr[REG_A0] = 0;
            tf.gpr[REG_A1] = ep.0 as usize;
        }
        Err(e) => {
            tf.gpr[REG_A0] = e as isize as usize;
        }
    }
}

/// `sys_lease_inspect(a0=cap_handle, a1=lease_id) -> a0=status, a1=epoch` — RFC 048.
///
/// **Corrected at 0.48.** This used to return the epoch in `a0` *as the status*, while the user wrapper
/// (`fjell_syscall::sys_lease_inspect`) -- like every other syscall -- reads the status from `a0` and the value from
/// `a1`. `a1` was never written, so the wrapper returned **the lease id it had passed in** as the "epoch", for every
/// lease, always. Two scenarios compared a lease's epoch before and after an attempted foreign revocation
/// (`REVOKE_NOT_OWNER_REFUSED`, RFC-0.46-003, and the broker's `REVOKE_FOREIGN_LEASE_REFUSED`) and could not fail on that
/// half: *before* and *after* were both the id. They passed because the refusal itself (`PermissionDenied`, the broker's
/// reply) is checked as well; the claim *"the epoch is exactly as it was"* was not.
pub fn sys_lease_inspect(
    tf: &mut TrapFrame,
    lt: &crate::lease::LeaseTable,
    ct: &crate::cap::table::CapTable,
    tidx: usize,
) {
    // RFC 048: handle-based LeaseAdmin check with Lease-scope validation.
    use fjell_abi::lease::LeaseId;
    use fjell_cap::rights::ObjectScope;
    let cap_h = fjell_cap::handle::CapHandle(tf.gpr[REG_A0] as u32);
    let id = LeaseId(tf.gpr[REG_A1] as u32);
    let req_scope = ObjectScope::Lease(id);
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        fjell_cap::CapKind::LeaseAdmin,
        fjell_cap::CapRights::LEASE_INSPECT,
        Some(&req_scope),
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }
    match lt.current_epoch(id) {
        Ok(ep) => {
            tf.gpr[REG_A0] = SysError::Ok as isize as usize;
            tf.gpr[REG_A1] = ep.0 as usize;
        }
        Err(e) => {
            tf.gpr[REG_A0] = e as isize as usize;
        }
    }
}

/// Drain pending kernel audit records into a caller-supplied buffer.
///
/// `sys_audit_drain(a0=cap_handle, a1=buf_va, a2=buf_len)` — RFC 053/054.
///
/// RFC 054: first arg is the AuditDrain cap handle (handle-based `require_cap`).
/// RFC 053: peek-copy-advance — records are not consumed until copy succeeds.
///
/// Returns:
///   `a0` = status (0 = ok)
///   `a1` = n_records_copied
///   `a2` = n_dropped_since_last_drain (per RFC 053; resets on each drain)
pub fn sys_audit_drain(tf: &mut TrapFrame) {
    use crate::audit::ring::AUDIT;
    use crate::mm::user_copy::{copy_to_user_bytes, look_to_user};
    use fjell_audit_format::{AUDIT_RECORD_BIN_SIZE, AuditRecordBin};
    use fjell_cap::{CapKind, CapRights};

    let cap_raw = tf.gpr[REG_A0] as u32;
    let buf_va = tf.gpr[REG_A1];
    let buf_len = tf.gpr[REG_A2];

    // ── 1. RFC 054: handle-based AuditDrain require_cap with lease check ─────
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, sched, ct, _) = unsafe { crate::get_kernel_state() };
    let cur_id = match sched.current() {
        Some(id) => id,
        None => {
            tf.gpr[REG_A0] = SysError::BadState as isize as usize;
            return;
        }
    };
    let tidx = cur_id.index as usize;
    let cap_h = fjell_cap::handle::CapHandle(cap_raw);
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        CapKind::AuditDrain,
        CapRights::AUDIT_DRAIN,
        None,
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }

    // ── 2. RFC 039/050: validate the user buffer range upfront ───────────────
    //
    // Discovered by the real QEMU negative tests (architect review v0.18
    // follow-up): the drain loop's per-record copy failure only broke the
    // loop, so a null or kernel-space buffer returned Ok with 0 records —
    // observably violating the UserPtr contract (null → InvalidArg)
    // whenever the ring was empty. Validate before any short-circuit.
    if let Err(e) = crate::mm::user_copy::UserPtr::new(buf_va, buf_len) {
        tf.gpr[REG_A0] = SysError::from(e) as isize as usize;
        return;
    }

    // ── 3. Trivial: buffer too small for one record ───────────────────────────
    if buf_len < AUDIT_RECORD_BIN_SIZE {
        tf.gpr[REG_A0] = SysError::Ok as isize as usize;
        tf.gpr[REG_A1] = 0;
        tf.gpr[REG_A2] = 0;
        return;
    }

    // ── 3a. Get caller page-table root for copy_to_user ──────────────────────
    let root_pfn = match table.get(cur_id) {
        Some(task) => task.satp_root_pfn,
        None => {
            tf.gpr[REG_A0] = SysError::BadState as isize as usize;
            return;
        }
    };

    let max_records = (buf_len / AUDIT_RECORD_BIN_SIZE).min(64);

    // ── 3b. RFC-0.57-012 D9 (E-213): look at what may be written, **before a record is read** ──────────────
    //
    // The bare numbers above are not enough: a page that is not there, a page of the program's own code, and the registers of the serial port
    // (in every program's table, without the right for user mode, and below the address of the kernel) all pass them. Each used to end the loop
    // below at the first record, and the call answered *Ok, 0 records* -- the same as *nothing waits*, whatever was in the ring -- so a reader
    // with a wrong buffer was woken again at once, for ever, and nobody could tell. The look is the **same** one the copy makes
    // (`mm/user_copy.rs`: `writable_frame`), over the part of the buffer that this call may write: at most 64 records, 2 KiB.
    // The answer is the reason (`InvalidAddress`, `PermissionDenied`), **whether or not a record is waiting**, and a call that is refused has
    // taken nothing out of the ring.
    // SAFETY: category=page-table-mutation `root_pfn` is the caller's own root table, read above from the task table; the look only reads it.
    if let Err(e) = unsafe { look_to_user(root_pfn, buf_va, max_records * AUDIT_RECORD_BIN_SIZE) } {
        tf.gpr[REG_A0] = SysError::from(e) as isize as usize;
        return;
    }

    // ── 4. RFC 053: peek-copy-advance ─────────────────────────────────────────
    //
    // Records are peeked (non-consuming) and copied to user space.
    // Only AFTER each successful copy is the cursor advanced.
    // If copy fails at record i, records 0..i have already been copied and
    // committed; records i..n remain in the ring for the next drain call.
    let mut n_copied = 0usize;

    'drain: for i in 0..max_records {
        // Peek without consuming.
        let rec = match AUDIT.peek_at(i) {
            Some(r) => r,
            None => break 'drain, // ring exhausted
        };
        // Serialize to binary format.
        let bin = AuditRecordBin {
            seq: rec.seq,
            tick: rec.tick,
            kind: rec.kind as u16,
            task: rec.task,
            arg0: rec.arg0 as u32,
            arg1: rec.arg1 as u32,
            result: rec.result as i32,
        };
        // SAFETY: category=user-copy all user-supplied pointers are checked against the task address space before dereferencing.
        let bytes = unsafe {
            core::slice::from_raw_parts(
                &bin as *const AuditRecordBin as *const u8,
                AUDIT_RECORD_BIN_SIZE,
            )
        };
        let dst = buf_va + i * AUDIT_RECORD_BIN_SIZE;
        // Copy to user; stop at first failure (remaining records stay in ring).
        // SAFETY: category=page-table-mutation all user-supplied pointers are checked against the task address space before dereferencing.
        match unsafe { copy_to_user_bytes(root_pfn, dst, bytes) } {
            Ok(_) => n_copied += 1,
            // The look above has seen every page of this range, so this is not a wrong address: it is the kernel's own inconsistency. It is
            // said, and **nothing is advanced**: a record leaves the ring only when its reader has it (AUD-020), and this reader was told no.
            Err(_) => {
                tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
                return;
            }
        }
    }

    // 5. Advance ring head by exactly n_copied and get per-drain drop count.
    let n_dropped = AUDIT.advance(n_copied);

    tf.gpr[REG_A0] = SysError::Ok as isize as usize;
    tf.gpr[REG_A1] = n_copied;
    tf.gpr[REG_A2] = n_dropped as usize;
}

/// `sys_audit_wait(a0=cap_handle) -> a0=status, a1=parked` -- RFC-0.41-001.
///
/// Blocks the caller until the kernel audit ring is non-empty. `a1` is `1` if the
/// call parked the caller and `0` if it returned at once because the ring was
/// already non-empty (R11: that is the lost-wakeup guard's path, and a test must be
/// able to tell it ran). It is a plain word, not a reason code; it is meaningful only
/// when `a0` is `Ok`. Requires the same
/// `AuditDrain` capability `sys_audit_drain` does: a wake on the ring grants
/// authority over nothing (who may *read* the trail is E-068's question and is
/// not needed here), so no new right exists.
///
/// Returns `Ok` immediately if the ring already holds records. That check is the
/// lost-wakeup guard (see [`crate::audit::ring::AuditRing::park`]). A second task
/// asking to wait while another is parked gets `BadState`: the ring has one
/// consumer. Modelled on `sys_irq_wait`: the same `Blocked` state and
/// `suspend_current`, with `a0` set to `Ok` *before* blocking so it is already
/// correct when the wake lets the task resume past the `ecall`.
pub fn sys_audit_wait(tf: &mut TrapFrame) {
    use crate::audit::ring::{AUDIT, ParkOutcome};
    use fjell_cap::{CapKind, CapRights};

    let cap_h = fjell_cap::handle::CapHandle(tf.gpr[REG_A0] as u32);
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, sched, ct, _) = unsafe { crate::get_kernel_state() };
    let cur_id = match sched.current() {
        Some(id) => id,
        None => {
            tf.gpr[REG_A0] = SysError::BadState as isize as usize;
            return;
        }
    };
    let tidx = cur_id.index as usize;
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        CapKind::AuditDrain,
        CapRights::AUDIT_DRAIN,
        None,
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }

    let stale = |w: crate::task::TaskId| {
        !matches!(
            table.get(w).map(|t| &t.state),
            Some(TaskState::Blocked(BlockReason::AuditRing))
        )
    };
    match AUDIT.park(cur_id, stale) {
        ParkOutcome::NotEmpty => {
            tf.gpr[REG_A0] = SysError::Ok as isize as usize;
            tf.gpr[REG_A1] = 0;
        }
        ParkOutcome::Busy => {
            tf.gpr[REG_A0] = SysError::BadState as isize as usize;
        }
        ParkOutcome::Parked => {
            if let Some(t) = table.get_mut(cur_id) {
                t.state = TaskState::Blocked(BlockReason::AuditRing);
            }
            tf.gpr[REG_A0] = SysError::Ok as isize as usize;
            tf.gpr[REG_A1] = 1;
            sched.suspend_current();
        }
    }
}

// ── M4 dispatch wrappers ──────────────────────────────────────────────────────

fn dispatch_task_spawn(tf: &mut TrapFrame) {
    use crate::mm::frame_alloc::PhysFrame;
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, sched, ct, _et) = unsafe { crate::get_kernel_state() };
    let tidx = crate::trap::dispatch::current_task_idx();
    let pfn = crate::KERNEL_ROOT_PFN.load(core::sync::atomic::Ordering::Relaxed);
    let kernel_root = PhysFrame::from_pfn(pfn as u64).unwrap();
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let fa_ptr = unsafe { crate::fa_static_ptr() };
    sys_task_spawn(tf, table, sched, kernel_root, fa_ptr, ct, tidx);
}

fn dispatch_task_start(tf: &mut TrapFrame) {
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, sched, ct, _et) = unsafe { crate::get_kernel_state() };
    let tidx = crate::trap::dispatch::current_task_idx();
    sys_task_start(tf, table, sched, ct, tidx);
}

fn dispatch_task_kill(tf: &mut TrapFrame) {
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, _, ct, _et) = unsafe { crate::get_kernel_state() };
    let tidx = crate::trap::dispatch::current_task_idx();
    sys_task_kill(tf, ct, tidx);
}

fn dispatch_task_status(tf: &mut TrapFrame) {
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, _, ct, _et) = unsafe { crate::get_kernel_state() };
    let tidx = crate::trap::dispatch::current_task_idx();
    sys_task_status(tf, table, ct, tidx);
}

fn dispatch_lease_create(tf: &mut TrapFrame) {
    // SAFETY: category=kernel-global-mutable lease table single-threaded.
    let lt = unsafe { crate::get_lease_table() };
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
    let tidx = crate::trap::dispatch::current_task_idx();
    sys_lease_create(tf, lt, ct, tidx);
}

fn dispatch_lease_revoke(tf: &mut TrapFrame) {
    // SAFETY: category=kernel-global-mutable lease table single-threaded.
    let lt = unsafe { crate::get_lease_table() };
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
    let tidx = crate::trap::dispatch::current_task_idx();
    // `LeaseTable::revoke` wakes everybody who waits on the lease, and writes what it did (RFC-0.57-012 D5). This used to look the lease up
    // a second time afterwards, with the epoch worked out before, and cancel what the first had cancelled: it found nobody, and wrote its
    // record all the same -- 283 of the 284 `ipc.denied` of a boot. It is gone.
    sys_lease_revoke(tf, lt, ct, tidx);
}

fn dispatch_lease_inspect(tf: &mut TrapFrame) {
    // SAFETY: category=kernel-global-mutable lease table single-threaded.
    let lt = unsafe { crate::get_lease_table() };
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
    let tidx = crate::trap::dispatch::current_task_idx();
    sys_lease_inspect(tf, lt, ct, tidx);
}

// ── M6 syscall handlers ───────────────────────────────────────────────────────

/// `sys_platform_info_get() -> a0=status, a1=virtio_blk_base_pa`
///
/// Returns the physical base address of entry `MMIO_REGION_VIRTIO` (3) of the
/// static MMIO region table, or `0x1000_1000` if the table is shorter. It scans
/// nothing and looks at no device.
///
/// **Nobody calls it.** `fjell-init` did, with `unwrap_or(0x1000_1000)`, and no
/// longer does (`crates/services/fjell-init/src/main.rs`); `storaged` scans for
/// the device itself. `fjell-syscall` has the wrapper, and a stub for
/// `sys_platform_region_resolve` that returns `UnknownSyscall`. RFC-v0.7.5-001
/// planned symbolic RegionIds for the return value; they were never
/// built.
pub fn sys_platform_info_get(tf: &mut TrapFrame) {
    use crate::platform::qemu_virt::{MMIO_REGION_VIRTIO, mmio_region_table};

    // Take the virtio region from the MMIO region table (no scan) and return its PA.
    let table = mmio_region_table();
    let virtio_pa = if (MMIO_REGION_VIRTIO as usize) < table.len() {
        table[MMIO_REGION_VIRTIO as usize].base
    } else {
        0x1000_1000 // QEMU virt fallback
    };

    tf.gpr[REG_A0] = 0;
    tf.gpr[REG_A1] = virtio_pa;
}

/// `sys_mmio_map(a0=mmio_cap_handle, a1=offset, a2=size) -> a0=status, a1=user_va`
///
/// RFC 035 (v0.2.0): Map a bounded MMIO physical sub-range into the caller's
/// address space.  Enforces the full `require_cap` check order:
///   1. CSpace lookup + generation check
///   2. Slot-state check
///   3. Kind check      — must be `CapKind::MmioRegion`
///   4. Rights check    — must carry `CapRights::MMIO_MAP`
///   5. Scope check     — none asked for (`None` is passed); the scope is not compared
///   6. Lease check     — epoch must still match
///   7. Offset/size bounds within the static `MmioRegionTable` entry
///   8. Non-RAM (RFC 005 defense-in-depth)
///   9. Non-executable mapping
pub fn sys_mmio_map(tf: &mut TrapFrame) {
    use crate::mm::{address::VirtAddr, vspace::VmPerms};
    use crate::platform::qemu_virt::{RAM_BASE, RAM_END, mmio_region_table};
    use fjell_cap::{CapKind, CapRights};

    let cap_handle = fjell_cap::CapHandle(tf.gpr[REG_A0] as u32);
    let offset = tf.gpr[10 + 1]; // a1
    // RFC-v0.7.4-002: use checked_add to prevent overflow before masking
    // (closes W-H-01 / C-H-05).
    let raw_size = tf.gpr[10 + 2];
    let size_bytes = match raw_size.checked_add(0xFFF) {
        Some(v) => v & !0xFFF,
        None => {
            tf.gpr[REG_A0] = SysError::InvalidArg as isize as usize;
            return;
        }
    };

    if size_bytes == 0 {
        tf.gpr[REG_A0] = SysError::InvalidArg as isize as usize;
        return;
    }

    let tidx = crate::trap::dispatch::current_task_idx();
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, _, cap_table, _) = unsafe { crate::get_kernel_state() };
    // SAFETY: category=kernel-global-mutable lease table single-threaded.
    let lt = unsafe { crate::get_lease_table() };

    let cs = match cap_table.cspace(tidx) {
        Some(c) => c,
        None => {
            tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
            return;
        }
    };

    // RFC 035 §"Kernel validation" + RFC 031: unified require_cap — kind=MmioRegion, right=MMIO_MAP.
    let region_idx = match fjell_cap::enforcement::require_cap(
        cs,
        cap_handle,
        CapKind::MmioRegion,
        CapRights::MMIO_MAP,
        None,
        lt,
    ) {
        Ok(cap) => cap.object_id as usize,
        Err(e) => {
            tf.gpr[REG_A0] = e.to_sys_error() as isize as usize;
            return;
        }
    };

    // Bounds-check offset + size and verify the region is Active.
    let mmio_table = mmio_region_table();
    let region = match mmio_table.get(region_idx) {
        Some(r) => r,
        None => {
            tf.gpr[REG_A0] = SysError::InvalidCap as isize as usize;
            return;
        }
    };
    if !region.is_accessible(offset, size_bytes) {
        tf.gpr[REG_A0] = SysError::InvalidArg as isize as usize;
        return;
    }
    let phys_addr = region.base + offset;

    // RFC 005 defense-in-depth: reject kernel RAM.
    let end_pa = phys_addr.saturating_add(size_bytes);
    if phys_addr < RAM_END && end_pa > RAM_BASE {
        tf.gpr[REG_A0] = SysError::InvalidArg as isize as usize;
        return;
    }

    // Map pages R|W|U — explicitly no X bit (RFC 009 / RFC 035).
    // RFC 051: allocate user VA from the task's device VMA bump allocator
    // instead of using PA directly as VA (which could alias user heap).
    let task_id = crate::trap::dispatch::current_task_id(); // RFC-0.49-001 D3: the real id
    // SAFETY: category=kernel-global-mutable
    //   get_kernel_state returns globally unique pointers; single-hart kernel.
    let (table, _, _, _) = unsafe { crate::get_kernel_state() };
    let root_pfn = table.get(task_id).map(|t| t.satp_root_pfn).unwrap_or(0);
    if root_pfn == 0 {
        tf.gpr[REG_A0] = SysError::NoMemory as isize as usize;
        return;
    }

    // Allocate a contiguous device VA range for this mapping.
    let device_va_base = {
        let task = match table.get_mut(task_id) {
            Some(t) => t,
            None => {
                tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
                return;
            }
        };
        let va = task.dev_vma_next;
        let end = match va.checked_add(size_bytes) {
            Some(e) => e,
            None => {
                tf.gpr[REG_A0] = SysError::InvalidArg as isize as usize;
                return;
            }
        };
        if end > crate::platform::qemu_virt::DEVICE_VMA_END {
            tf.gpr[REG_A0] = SysError::NoMemory as isize as usize;
            return;
        }
        task.dev_vma_next = (end + 4095) & !4095; // page-align next
        va
    };

    // RFC-0.49-002 R2: **reserve the record before a PTE is written.** The kernel used to map device pages and keep no
    // record that it had, so nothing could take a mapping back. A full table refuses the map here, with nothing changed; a map
    // that fails below releases the entry again, so there is no mapping without a record and no record without a mapping.
    let page_count = (size_bytes + 4095) / 4096;
    let record = match crate::mmio_mappings().reserve(
        fjell_frame_alloc::mmio_mappings::MmioMapping {
            owner: task_id,
            region_id: region_idx as u32,
            user_va: device_va_base,
            pa: phys_addr,
            page_count: page_count.min(u16::MAX as usize) as u16,
        },
    ) {
        Ok(i) => i,
        // RFC-0.51-002 D2 (E-138): **each limit answers with its own value.** Until 0.51 every refusal here was `NoMemory`, which is also
        // what an out-of-frames allocator answers, so a driver could not tell *the table is full* from *you are over your share* from
        // *there is no memory* -- the failure `TaskTableFull` and `LeaseTableFull`/`LeaseQuotaExceeded` were added to end elsewhere.
        Err(e) => {
            use fjell_frame_alloc::mmio_mappings::MmioMapError;
            let (code, why) = match e {
                MmioMapError::OwnerQuota => {
                    (SysError::MmioQuotaExceeded, "this owner is at its share")
                }
                MmioMapError::Full => (SysError::MmioTableFull, "the table is full"),
                // `(owner, va)` already recorded: the device-window bump allocator never hands out an address twice, so this is
                // unreachable today, and "already mapped" is what it would mean (it used to be reported as `NoMemory`).
                MmioMapError::Duplicate => {
                    (SysError::AlreadyMapped, "that address is already recorded")
                }
            };
            // Corroboration, not the demonstration (RFC-0.51-002 D5): the kernel says which limit and what the table held, so a log
            // reader sees that a quota refusal came with entries to spare.
            let held = crate::mmio_mappings().held_by(task_id);
            let used = crate::mmio_mappings().used();
            crate::kprintln!(
                "kernel: MMIO map refused for task#{}: {} (error {}); it holds {} of {}, the table has {} of {} in use ({} held by other tasks)",
                task_id.index,
                why,
                code as isize,
                held,
                fjell_frame_alloc::mmio_mappings::MAX_MMIO_MAPPINGS_PER_OWNER,
                used,
                fjell_frame_alloc::mmio_mappings::MAX_MMIO_MAPPINGS,
                used - held
            );
            tf.gpr[REG_A0] = code as isize as usize;
            return;
        }
    };

    // RFC-v0.7.4-002: check every map result; rollback on failure.
    // SAFETY: category=kernel-global-mutable
    //   fa_static_ptr is the physical frame allocator accessed single-threaded.
    let fa = unsafe { &mut *crate::fa_static_ptr() };
    // RFC-0.57-012 Part 2 (MM-PHY-008): all the pages or none, by `map_all_or_none`, which a host test runs with a page that fails.
    let mapped = fjell_frame_alloc::mmio_mappings::map_all_or_none(
        page_count,
        |i| {
            let pa = phys_addr + i * 4096;
            let va = device_va_base + i * 4096;
            let f = crate::mm::frame_alloc::PhysFrame::from_pa(pa).map_err(|_| ())?;
            // SAFETY: category=page-table-mutation
            //   root_pfn valid; va from task dev_vma bump allocator, never previously mapped.
            unsafe {
                crate::mm::page_table::remap_page(
                    root_pfn << 12,
                    VirtAddr(va),
                    f,
                    VmPerms::R | VmPerms::W | VmPerms::U,
                    fa,
                    // RFC-0.51-001 D3: a task's tables **grow after spawn**, here -- tagged to the caller so `destroy` frees them.
                    crate::mm::frame_alloc::FrameOwner::UserPageTable { task: task_id },
                )
            }
            .map_err(|_| ())
        },
        |i| {
            let va = device_va_base + i * 4096;
            // SAFETY: category=page-table-mutation
            //   We are unmapping a page we just mapped; root_pfn is still valid.
            let _ = unsafe { crate::mm::page_table::unmap_page(root_pfn << 12, VirtAddr(va)) };
        },
    );

    if mapped.is_err() {
        // SAFETY: category=csr-asm  sfence after rollback unmap.
        unsafe {
            crate::arch::riscv64::csr::sfence_vma();
        }
        // RFC-0.49-002 R2: the mapping did not happen, so neither does its record.
        let _ = crate::mmio_mappings().release(record);
        tf.gpr[REG_A0] = SysError::NoMemory as isize as usize;
        return;
    }

    // SAFETY: category=csr-asm  TLB flush after successful mapping.
    unsafe {
        crate::arch::riscv64::csr::sfence_vma();
    }
    audit_runtime_tables("sys_mmio_map", task_id, root_pfn, fa);
    tf.gpr[REG_A0] = 0;
    tf.gpr[REG_A1] = device_va_base; // RFC 051: VA in device range, not PA
}

/// `sys_mmio_unmap(a0=cap_handle, a1=user_va) -> a0=status` -- RFC-0.49-002.
///
/// Takes back a device mapping the caller made with `sys_mmio_map`, **verified the way `sys_dma_revoke` is**, and **never
/// returning the page to the frame allocator** (an MMIO frame is a device register page, not RAM).
///
/// * the funnel: an `MmioRegion` capability with `MMIO_MAP` and a live lease -- **so a task whose capability's lease has been
///   revoked cannot unmap its own mapping**, which is the bound limitations row 12 records, exact;
/// * the capability's region must be the mapping's region (`PermissionDenied` otherwise), and the caller must be the owner
///   (the record is looked up by `(owner, va)`, so another task's address finds nothing: `InvalidArg`);
/// * **whole mapping only:** `va` is the base `sys_mmio_map` returned. An interior address, an address never mapped, and a
///   second unmap of the same address are all `InvalidArg`;
/// * **two phases:** every page's PTE is read first and must point at the recorded physical page; only then is anything
///   unmapped, and each unmap must remove the frame it was expected to. A mismatch changes nothing (`InternalError`).
pub fn sys_mmio_unmap(tf: &mut TrapFrame) {
    use crate::mm::address::VirtAddr;
    use crate::platform::qemu_virt::{RAM_BASE, RAM_END};
    use fjell_cap::{CapKind, CapRights};

    let cap_handle = fjell_cap::CapHandle(tf.gpr[REG_A0] as u32);
    let user_va = tf.gpr[REG_A1];
    let tidx = crate::trap::dispatch::current_task_idx();
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, _, cap_table, _) = unsafe { crate::get_kernel_state() };
    // SAFETY: category=kernel-global-mutable lease table single-threaded.
    let lt = unsafe { crate::get_lease_table() };
    let cs = match cap_table.cspace(tidx) {
        Some(c) => c,
        None => {
            tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
            return;
        }
    };
    let cap_region = match fjell_cap::enforcement::require_cap(
        cs,
        cap_handle,
        CapKind::MmioRegion,
        CapRights::MMIO_MAP,
        None,
        lt,
    ) {
        Ok(cap) => cap.object_id,
        Err(e) => {
            tf.gpr[REG_A0] = e.to_sys_error() as isize as usize;
            return;
        }
    };

    let owner = crate::trap::dispatch::current_task_id();
    let (index, m) = match crate::mmio_mappings().find(owner, user_va) {
        Some(r) => r,
        None => {
            tf.gpr[REG_A0] = SysError::InvalidArg as isize as usize;
            return;
        }
    };
    if m.region_id != cap_region {
        tf.gpr[REG_A0] = SysError::PermissionDenied as isize as usize;
        return;
    }
    // A device page is never RAM (`sys_mmio_map` refused anything that overlapped it), and **must never reach the frame
    // allocator**: this function does not call `free_frame` anywhere, and refuses a record that says otherwise.
    if m.pa < RAM_END && m.pa.saturating_add(m.page_count as usize * 4096) > RAM_BASE {
        tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
        return;
    }
    let root_pfn = table.get(owner).map(|t| t.satp_root_pfn).unwrap_or(0);
    if root_pfn == 0 {
        tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
        return;
    }
    let root = root_pfn << 12;
    // SAFETY: category=kernel-global-mutable the frame allocator, single hart; read only (its free count) -- this function never frees.
    let free_before = unsafe { &*crate::fa_static_ptr() }.free_count();

    // Phase 1: read every PTE first; nothing is changed unless all of them are exactly what was installed.
    for i in 0..m.page_count as usize {
        let va = VirtAddr(m.user_va + i * 4096);
        // SAFETY: category=page-table-mutation read-only walk of the owner's live page table.
        match unsafe { crate::mm::page_table::translate(root, va) } {
            Ok((f, _)) if f.pa() == m.pa + i * 4096 => {}
            _ => {
                crate::kprintln!(
                    "kernel: MMIO mapping of task {} at {:#x}: page {} is not the recorded device page; refusing to unmap",
                    owner.index,
                    m.user_va,
                    i
                );
                tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
                return;
            }
        }
    }
    // Phase 2: unmap, requiring each removed frame to be the one expected.
    let mut ok = true;
    for i in 0..m.page_count as usize {
        let va = VirtAddr(m.user_va + i * 4096);
        // SAFETY: category=page-table-mutation the PTE was read in phase 1 and is the mapping `sys_mmio_map` installed.
        match unsafe { crate::mm::page_table::unmap_page(root, va) } {
            Ok(f) if f.pa() == m.pa + i * 4096 => {}
            _ => ok = false,
        }
    }
    // The task must not keep reaching the device through a cached translation.
    // SAFETY: category=csr-asm global fence after PTE clears.
    unsafe {
        crate::arch::riscv64::csr::sfence_vma();
    }
    if !ok {
        // Phase 1 verified every page, so this should be unreachable; the record is KEPT (a page may still be mapped) and
        // dropped when the task ends, rather than claiming an unmap that did not fully happen.
        crate::kprintln!(
            "kernel: MMIO mapping of task {} at {:#x}: an unmap removed an unexpected page; the record is kept",
            owner.index,
            m.user_va
        );
        tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
        return;
    }
    let _ = crate::mmio_mappings().release(index);
    // **Observable, not asserted:** an MMIO frame is a device page and must never reach the allocator. The free count is read
    // before the first PTE is touched and after the last, and the line says whether it moved.
    // SAFETY: category=kernel-global-mutable the frame allocator, single hart; read only.
    let free_after = unsafe { &*crate::fa_static_ptr() }.free_count();
    crate::kprintln!(
        "kernel: MMIO unmap: {} page(s) of region {} at {:#x} from task {}; allocator free frames {} -> {} ({})",
        m.page_count,
        m.region_id,
        m.user_va,
        owner.index,
        free_before,
        free_after,
        if free_before == free_after {
            "unchanged"
        } else {
            "CHANGED: a device page reached the allocator"
        }
    );
    tf.gpr[REG_A0] = 0;
}

// ── RFC-0.25-001: IRQ syscalls ──────────────────────────────────────────────

// `sys_irq_bind(a0=irq_cap) -> a0=status`
//
// Records the calling task as the owner of the interrupt line described by
// `irq_cap`. Requires an `Interrupt` capability with `IRQ_BIND`. Does not
// touch the PLIC — the source's PLIC-level enable/priority is programmed
// once at boot (`plic::init` + `plic::enable`, `main.rs`); binding only
// records which task the trap handler should wake.
/// `sys_reboot(a0=reboot_cap, a1=mode) -> a0=status`
///
/// RFC-0.33-001 D8. Requires a `Reboot` capability with the `REBOOT` right —
/// today `bootctl` (slot 1) and the `neg-test` fixture (slot 16) hold one. `mode` is accepted and
/// ignored: this kernel has one reset mechanism and no distinct modes to
/// choose between yet.
///
/// On success this does not return: the store below resets the board. If it
/// *does* return, the device did not do what it is documented to do, which is
/// a kernel-internal fact, not a caller error, so the reply is
/// `SysError::InternalError`.
pub fn sys_platform_reboot(tf: &mut TrapFrame) {
    use crate::platform::qemu_virt::{RESET_DEVICE_PA, RESET_DEVICE_RESET_VALUE};
    use fjell_cap::{CapKind, CapRights};

    let cap_raw = tf.gpr[REG_A0] as u32;
    let tidx = crate::trap::dispatch::current_task_idx();
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        fjell_cap::handle::CapHandle(cap_raw),
        CapKind::Reboot,
        CapRights::REBOOT,
        None,
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }

    // RFC-0.33-001 §D: everything the kernel wants visible before the machine
    // goes (UART bytes already written, the capability check above) is
    // already ordered before this store by program order on a single hart —
    // the same reasoning `uart::write_byte`'s `device_kick` site relies on,
    // with no additional fence there either.
    //
    // SAFETY: category=mmio-access RESET_DEVICE_PA is mapped R|W, kernel-only,
    // into every task's page table (spawn.rs, main.rs's init bootstrap); this
    // handler runs on the calling task's page table. Single hart; no
    // concurrent access.
    unsafe {
        // MMIO-ORDER: device_kick
        (RESET_DEVICE_PA as *mut u32).write_volatile(RESET_DEVICE_RESET_VALUE);
    }

    // Reached only if the device did not reset the machine.
    tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
}

/// `sys_clock_now_ns(a0 = clock_cap) -> a0 = status, a1 = nanoseconds`
///
/// RFC-0.42-002. Needs a `CapKind::Clock` capability carrying `CLOCK_READ`; any other
/// kind, a missing right, or an empty slot is refused by `require_cap_on_ct` before the
/// counter is read. On success `a1` is a monotone count of **nanoseconds** since an
/// origin the ABI does not define (the counter's zero, which is the machine's reset): only
/// *differences* between two readings mean anything. `a1` is a plain word, meaningful
/// only when `a0` is `Ok`.
///
/// **This reads; it does not arm.** The counter is observed through the `time` CSR. Nothing
/// here sets `mtimecmp`, enables `STIE` or touches `sie`, so no interrupt is delivered
/// that was not delivered before (R3). It never blocks and never changes scheduling.
pub fn sys_clock_now(tf: &mut TrapFrame) {
    use fjell_cap::{CapKind, CapRights};

    let cap_h = fjell_cap::handle::CapHandle(tf.gpr[REG_A0] as u32);
    let tidx = crate::trap::dispatch::current_task_idx();
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
    if let Err(e) = require_cap_on_ct(ct, tidx, cap_h, CapKind::Clock, CapRights::CLOCK_READ, None)
    {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }
    tf.gpr[REG_A0] = SysError::Ok as isize as usize;
    tf.gpr[REG_A1] = crate::arch::riscv64::timer::now_ns() as usize;
}

pub fn sys_irq_bind(tf: &mut TrapFrame) {
    use fjell_cap::{CapKind, CapRights};

    let cap_handle = fjell_cap::CapHandle(tf.gpr[REG_A0] as u32);
    let tidx = crate::trap::dispatch::current_task_idx();
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, sched, cap_table, _) = unsafe { crate::get_kernel_state() };
    let cur_id = match sched.current() {
        Some(id) => id,
        None => {
            tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
            return;
        }
    };
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let lt = unsafe { crate::get_lease_table() };
    let cs = match cap_table.cspace(tidx) {
        Some(c) => c,
        None => {
            tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
            return;
        }
    };
    let irq = match fjell_cap::enforcement::require_cap(
        cs,
        cap_handle,
        CapKind::Interrupt,
        CapRights::IRQ_BIND,
        None,
        lt,
    ) {
        Ok(cap) => cap.object_id,
        Err(e) => {
            tf.gpr[REG_A0] = e.to_sys_error() as isize as usize;
            return;
        }
    };

    if !crate::irq_table().bind(irq, cur_id) {
        tf.gpr[REG_A0] = SysError::InvalidArg as isize as usize;
        return;
    }
    // Demonstration 3 (recovery half): if this source fired with no bound
    // task before now, the trap handler left it claimed-and-not-completed
    // (masked) rather than storming on a persistently-asserted level
    // condition — see `trap/dispatch.rs::handle_external_interrupt`. Binding
    // now completes that outstanding claim so the source can re-arm for its
    // new owner. With nothing outstanding this breaks `plic::complete`'s
    // contract (the last `claim()` value), and is harmless on QEMU's model.
    // SAFETY: category=mmio-access `irq` came from a capability-checked
    // Interrupt cap.
    unsafe { crate::plic::complete(irq) };
    tf.gpr[REG_A0] = SysError::Ok as isize as usize;
}

/// `sys_irq_wait(a0=irq_cap) -> a0=status`
///
/// Blocks the calling task until the interrupt line described by `irq_cap`
/// fires. Requires an `Interrupt` capability with `IRQ_BIND` (the same right
/// as bind — there is no separate `IRQ_WAIT` right; see `rights.rs`).
///
/// D3 / handoff §0.1 (lost-wakeup guard): if the interrupt already arrived
/// before this call (recorded as "pending" by the trap handler because the
/// task was not yet blocked), this returns immediately instead of blocking —
/// the same check-then-block shape `sys_ipc_try_recv`/`sys_ipc_recv` already
/// use for endpoints. Otherwise this reuses the scheduler's existing
/// `Blocked` state and `suspend_current` wake path (`scheduler.rs`), not a
/// second blocking mechanism.
pub fn sys_irq_wait(tf: &mut TrapFrame) {
    use fjell_cap::{CapKind, CapRights};

    let cap_handle = fjell_cap::CapHandle(tf.gpr[REG_A0] as u32);
    let tidx = crate::trap::dispatch::current_task_idx();
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, sched, cap_table, _) = unsafe { crate::get_kernel_state() };
    let cur_id = match sched.current() {
        Some(id) => id,
        None => {
            tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
            return;
        }
    };
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let lt = unsafe { crate::get_lease_table() };
    let cs = match cap_table.cspace(tidx) {
        Some(c) => c,
        None => {
            tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
            return;
        }
    };
    let irq = match fjell_cap::enforcement::require_cap(
        cs,
        cap_handle,
        CapKind::Interrupt,
        CapRights::IRQ_BIND,
        None,
        lt,
    ) {
        Ok(cap) => cap.object_id,
        Err(e) => {
            tf.gpr[REG_A0] = e.to_sys_error() as isize as usize;
            return;
        }
    };

    let it = crate::irq_table();
    if it.bound_task(irq) != Some(cur_id) {
        // Waiting without having successfully bound first is a caller error
        // (and guards against a stray cap to the same irq object_id
        // "hijacking" wakeups meant for the task that actually bound it).
        tf.gpr[REG_A0] = SysError::BadState as isize as usize;
        return;
    }

    if it.take_pending(irq) {
        tf.gpr[REG_A0] = SysError::Ok as isize as usize;
        return;
    }

    // Block exactly as blocked IPC does (D3): Blocked state + suspend_current.
    // a0 is set to Ok now, before blocking, so it is already correct in the
    // trap frame when the interrupt handler later wakes this task and it
    // resumes past the ecall (same pattern as sys_ipc_call's Queued path).
    if let Some(t) = table.get_mut(cur_id) {
        t.state = TaskState::Blocked(BlockReason::Irq(irq));
    }
    tf.gpr[REG_A0] = SysError::Ok as isize as usize;
    sched.suspend_current();
}

/// `sys_irq_ack(a0=irq_cap) -> a0=status`
///
/// Re-arms the interrupt line after `sys_irq_wait` has returned. Requires an
/// `Interrupt` capability with `IRQ_ACK`.
///
/// The PLIC-level claim/complete pairing (R1) is split: the trap handler
/// (`trap/dispatch.rs::handle_external_interrupt`) claims at the moment the
/// interrupt fires and does not complete it; the complete is here — so this is a
/// capability-checked protocol step for the driver ("I have finished
/// handling the last interrupt") and, having verified that, completes the
/// PLIC claim the trap handler deliberately left outstanding
/// (`trap/dispatch.rs::handle_external_interrupt`) — completing any earlier
/// re-arms the source, which is only safe once the driver has actually
/// cleared the device-side condition. Completing synchronously in the trap
/// handler instead was tried and reverted: with a level-triggered source
/// (UART RX-data-ready) it re-fires before the woken driver task ever gets
/// to run, an infinite-interrupt storm confirmed live during Demonstration
/// 6 testing.
pub fn sys_irq_ack(tf: &mut TrapFrame) {
    use fjell_cap::{CapKind, CapRights};

    let cap_handle = fjell_cap::CapHandle(tf.gpr[REG_A0] as u32);
    let tidx = crate::trap::dispatch::current_task_idx();
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, _, cap_table, _) = unsafe { crate::get_kernel_state() };
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let lt = unsafe { crate::get_lease_table() };
    let cs = match cap_table.cspace(tidx) {
        Some(c) => c,
        None => {
            tf.gpr[REG_A0] = SysError::InternalError as isize as usize;
            return;
        }
    };
    let irq = match fjell_cap::enforcement::require_cap(
        cs,
        cap_handle,
        CapKind::Interrupt,
        CapRights::IRQ_ACK,
        None,
        lt,
    ) {
        Ok(cap) => cap.object_id,
        Err(e) => {
            tf.gpr[REG_A0] = e.to_sys_error() as isize as usize;
            return;
        }
    };
    // SAFETY: category=mmio-access `irq` came from a capability-checked
    // Interrupt cap; completing an irq that was not actually outstanding is
    // a PLIC-spec violation but harmless on QEMU's model (see `plic::complete`).
    unsafe { crate::plic::complete(irq) };
    tf.gpr[REG_A0] = SysError::Ok as isize as usize;
}

/// `sys_dma_alloc(a0=dma_cap_handle, a1=size_bytes) -> a0=status, a1=user_va, a2=device_pa`
///
/// RFC 036 (v0.2.0): Allocate a DMA region.  Requires `CapKind::DmaRegion`
/// with `CapRights::DMA_ALLOC` right (replaces v0.1.x kind-only check).
///
/// Maximum 1 page (4 KiB) per DMA region — invariant DMA-005.
pub fn sys_dma_alloc(tf: &mut TrapFrame) {
    use crate::mm::{address::VirtAddr, frame_alloc::FrameOwner, vspace::VmPerms};
    use crate::task::tcb::REG_A2;
    use fjell_cap::{CapKind, CapRights};

    let cap_raw = tf.gpr[REG_A0] as u32;
    // RFC-0.57-012 Part 2 (DMA-005): the rounding does not wrap (`round_up_to_page`); a length that cannot be rounded is refused below, after the capability.
    let size_bytes = fjell_user_ptr::round_up_to_page(tf.gpr[REG_A1]);
    let cap_handle = fjell_cap::CapHandle(cap_raw);

    // RFC 036 + RFC 031 + RFC-0.47-001 R5: one funnel call -- kind `DmaRegion`, right `DMA_ALLOC`. This used
    // to be a sixth hand-rolled path that also accepted a legacy `DmaAlloc` kind, which nothing in the tree
    // has granted since the grant was modernised (`spawn.rs`), so the branch accepted a kind no one could hold.
    let tidx = crate::trap::dispatch::current_task_idx();
    {
        // SAFETY: category=kernel-global-mutable single hart; this handler is handed only the trap frame, so
        // this is its first access to kernel state, and the view of the capability table ends with this
        // block, before the later `get_kernel_state()` below.
        let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
        if let Err(e) = require_cap_on_ct(
            ct,
            tidx,
            cap_handle,
            CapKind::DmaRegion,
            CapRights::DMA_ALLOC,
            None,
        ) {
            tf.gpr[REG_A0] = e as isize as usize;
            return;
        }
    }

    // RFC 036: MAX 1 page — invariant DMA-005.
    let Some(size_bytes) = size_bytes else {
        tf.gpr[REG_A0] = SysError::InvalidArg as isize as usize;
        return;
    };
    let pages = size_bytes / 4096;
    if pages == 0 || pages > 1 {
        tf.gpr[REG_A0] = SysError::InvalidArg as isize as usize;
        return;
    }
    let _ = REG_A2;

    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, _, _, _) = unsafe { crate::get_kernel_state() };
    let task_id = crate::trap::dispatch::current_task_id(); // RFC-0.49-001 D3: the real id
    let root_pfn = table.get(task_id).map(|t| t.satp_root_pfn).unwrap_or(0);
    if root_pfn == 0 {
        tf.gpr[REG_A0] = SysError::NoMemory as isize as usize;
        return;
    }
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let fa = unsafe { &mut *crate::fa_static_ptr() };

    let user_va_start =
        crate::DMA_VA_NEXT.fetch_add(pages * 4096, core::sync::atomic::Ordering::Relaxed);

    let frame = match fa.alloc_frame(FrameOwner::Dma { task: task_id }) {
        Ok(f) => f,
        Err(_) => {
            tf.gpr[REG_A0] = SysError::NoMemory as isize as usize;
            return;
        }
    };
    let first_pa = frame.pa();
    // RFC-0.39-004 R3 (E-014 family): the map's result is CHECKED. It used to be
    // `let _ =`, so a failed map returned success to the caller with no mapping
    // (or, for the rollback below, unmapped a page that was never mapped).
    // `map_page` installs the leaf PTE as its last step, so a failure leaves
    // nothing mapped and the frame, never visible to the caller, is simply freed.
    // SAFETY: category=page-table-mutation all user-supplied pointers are checked against the task address space before dereferencing.
    let mapped = unsafe {
        crate::mm::page_table::map_page(
            root_pfn << 12,
            VirtAddr(user_va_start),
            frame,
            VmPerms::R | VmPerms::W | VmPerms::U,
            fa,
            // RFC-0.51-001 D3: the DMA region is mapped into the **caller's** root at runtime; the tables this creates are the caller's.
            FrameOwner::UserPageTable { task: task_id },
        )
    };
    if let Err(e) = mapped {
        crate::kprintln!(
            "kernel: sys_dma_alloc for task {} could not map frame {:#x} at {:#x} ({:?}); allocation refused",
            task_id.index,
            first_pa,
            user_va_start,
            e
        );
        let _released = crate::free_dma_frame(first_pa, task_id);
        tf.gpr[REG_A0] = SysError::NoMemory as isize as usize;
        return;
    }
    // SAFETY: category=csr-asm all user-supplied pointers are checked against the task address space before dereferencing.
    unsafe {
        crate::arch::riscv64::csr::sfence_vma();
    }

    // RFC 036 + RFC 052: record ownership; rollback if table is full.
    if !crate::dma_table().alloc(task_id, user_va_start, first_pa, pages as u8) {
        // Table full. RFC-0.39-004: this rollback now really unmaps. It used to say
        // "unmap" and did not -- the frame was freed with the caller's `R|W|U`
        // mapping still in place (E-099). Unmap (verified) first; only then zero
        // and free. If the unmap cannot be verified the frame is neither zeroed nor
        // freed: it stays allocated and mapped in the caller, who was told
        // `NoMemory` and does not know it is there. A leak, loudly, not a hole.
        if crate::unmap_dma_region_verified(task_id, user_va_start, first_pa, pages as u8) {
            let _released = crate::free_dma_frame(first_pa, task_id);
            // RFC-0.57-012 Part 2 (DMA-005): said only on this path -- the page was unmapped (verified), zeroed and freed; the refusal leaves nothing behind.
            crate::kprintln!(
                "kernel: the DMA table is full for task {}: the page at {:#x} was unmapped (verified) and freed, and the request refused",
                task_id.index,
                user_va_start
            );
        }
        tf.gpr[REG_A0] = SysError::NoMemory as isize as usize; // DMA table full (RFC 052)
        return;
    }

    audit_runtime_tables("sys_dma_alloc", task_id, root_pfn, fa);
    tf.gpr[REG_A0] = 0;
    tf.gpr[REG_A1] = user_va_start;
    tf.gpr[12] = first_pa;
}

/// RFC-0.51-001 D6: after a path that **grows a task's page tables at runtime** (`sys_mmio_map`, `sys_dma_alloc`), walk the caller's
/// tree and **say so if any table in it is not tagged to the caller**. Silent when the tags are right -- so a profile that forbids the
/// words below is evidence the tag reached this path, in a boot where the path ran and **no task has to be destroyed**. (`destroy`'s
/// own count needs a destroyed task that exercised the path; the only callers of `sys_dma_alloc` are `neg-test` and `storaged`, and
/// neither is destroyed in a boot.)
fn audit_runtime_tables(
    path: &str,
    task_id: fjell_abi::task::TaskId,
    root_pfn: usize,
    fa: &crate::mm::frame_alloc::FrameAllocator<'_>,
) {
    let a = crate::mm::page_table::audit_tables(root_pfn, task_id, fa);
    if a.untagged != 0 || a.unmanaged != 0 {
        crate::kprintln!(
            "kernel: {}: {} page-table frame(s) of task#{} are not tagged to it ({} unmanaged) -- destroy would retain them",
            path,
            a.untagged,
            task_id.index,
            a.unmanaged
        );
    }
}

/// `sys_dma_revoke(a0=cap_handle, a1=device_pa) -> a0=status` — RFC 052.
///
/// RFC 052: validates DmaRegion cap with DMA_REVOKE right (closes RB-09 right check).
/// Region identified by device_pa (object_id-based tracking deferred to v0.3).
///
/// RFC-0.39-004 (closes E-099): on success the caller **no longer has the frame**.
/// Its user mapping is removed -- verified to be the mapping the region entry
/// records -- the TLB is flushed, the frame is zeroed and read back, and only then
/// returned to the allocator. A read or write through the revoked address now
/// faults. This comment used to say "User VA unmap deferred to v0.3 ... VA stays
/// mapped", which was the hole: a mapping to a frame another task could be handed.
///
/// `InternalError` means the kernel could not do that safely and so did not do it:
/// either nothing changed (the region is still Active; the caller keeps its frame
/// and mapping) or the frame was unmapped but leaked.
pub fn sys_dma_revoke(tf: &mut TrapFrame) {
    use fjell_cap::{CapKind, CapRights};
    let cap_raw = tf.gpr[REG_A0] as u32;
    let device_pa = tf.gpr[REG_A1];
    let tidx = crate::trap::dispatch::current_task_idx();
    let cap_h = fjell_cap::handle::CapHandle(cap_raw);
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (_, _, ct, _) = unsafe { crate::get_kernel_state() };

    // RFC 052: require DmaRegion + DMA_REVOKE right, lease check.
    if let Err(e) = require_cap_on_ct(
        ct,
        tidx,
        cap_h,
        CapKind::DmaRegion,
        CapRights::DMA_REVOKE,
        None,
    ) {
        tf.gpr[REG_A0] = e as isize as usize;
        return;
    }

    let task_id = crate::trap::dispatch::current_task_id(); // RFC-0.49-001 D3: the real id
    use crate::DmaRevokeError;
    tf.gpr[REG_A0] = match crate::dma_table().revoke_by_pa(task_id, device_pa) {
        Ok(()) => 0,
        Err(DmaRevokeError::NotFound) => SysError::InvalidArg as isize as usize,
        Err(DmaRevokeError::Unverified | DmaRevokeError::NotReleased) => {
            SysError::InternalError as isize as usize
        }
    };
}

/// Dispatch `sys_ipc_try_recv` (RFC 019 — non-blocking IPC receive).
fn dispatch_ipc_try_recv(tf: &mut TrapFrame) {
    use crate::cap::syscall::sys_ipc_try_recv;
    let tidx = crate::trap::dispatch::current_task_idx();
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let (table, sched, ct, et) = unsafe { crate::get_kernel_state() };
    sys_ipc_try_recv(tf, tidx, ct, et, table, sched);
}
