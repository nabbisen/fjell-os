//! Thin user-space wrappers around Fjell OS syscalls.
//!
//! Each function corresponds to one `ecall` instruction.  The calling
//! convention follows the Fjell ABI: syscall number in `a7`, arguments in
//! `a0`–`a5`, status returned in `a0`.
//!
//! # Safety model
//! Every syscall wrapper is `unsafe`-free from the caller's perspective
//! (the kernel validates all inputs).  The inline assembly is `unsafe`
//! internally.
//!
//! # no_std
//! This crate targets both `no_std` bare-metal services and host-side tools.

#![no_std]

use fjell_abi::error::SysError;
use fjell_abi::lease::{LeaseEpoch, LeaseId};
use fjell_abi::service::ImageId;
use fjell_abi::syscall::SyscallNumber;
use fjell_cap::{CapHandle, CapKind, CapRights};

// ── raw ecall primitive ───────────────────────────────────────────────────────

/// Execute a syscall with up to 4 arguments; returns (a0, a1).
#[inline]
fn ecall2(nr: usize, a0: usize, a1: usize, a2: usize, a3: usize) -> (usize, usize) {
    let r0: usize;
    let r1: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7") nr,
            inlateout("a0") a0 => r0,
            inlateout("a1") a1 => r1,
            in("a2") a2,
            in("a3") a3,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = (nr, a0, a1, a2, a3);
        r0 = 0;
        r1 = 0;
    }
    (r0, r1)
}
/// Execute a syscall returning three registers (a0, a1, a2).
#[inline]
fn ecall3(nr: usize, a0: usize, a1: usize, a2: usize) -> (usize, usize, usize) {
    let r0: usize;
    let r1: usize;
    let r2: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7") nr,
            inlateout("a0") a0 => r0,
            inlateout("a1") a1 => r1,
            inlateout("a2") a2 => r2,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = (nr, a0, a1, a2);
        r0 = 0;
        r1 = 0;
        r2 = 0;
    }
    (r0, r1, r2)
}

#[inline]
fn ecall1(nr: usize, a0: usize) -> usize {
    ecall2(nr, a0, 0, 0, 0).0
}

#[inline]
fn ecall0(nr: usize) -> usize {
    ecall2(nr, 0, 0, 0, 0).0
}

/// Receive an IPC message and return all values (label, w0..w3, sender identity).
///
/// Returns `Ok((label, w0, w1, w2, w3, sender))` on success. **`label` is a `u16`** (RFC-0.57-008 A3, A4): a message's tag is a
/// 16-bit label and a word count, and what comes back is the label. The words the sender did not send are zero (D3).
/// Use this variant when the caller needs the full 4-word payload.
/// RFC 055: returns 6-tuple; a6 carries kernel-attested sender identity.
///
/// The 6th element packs `(sender_tid as u16) | (sender_image_id << 16)`.
/// This allows receivers (e.g. cap-broker) to authenticate the sender without
/// trusting message payload words.
#[inline]
pub fn sys_ipc_recv_msg(ep: u32) -> Result<(u16, usize, usize, usize, usize, usize), SysError> {
    let status: usize;
    let label: usize;
    let w0: usize;
    let w1: usize;
    let w2: usize;
    let w3: usize;
    let sender: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "li a7, 21", "ecall",
            inlateout("a0") ep as usize => status,
            lateout("a1") label,
            lateout("a2") w0,
            lateout("a3") w1,
            lateout("a4") w2,
            lateout("a5") w3,
            lateout("a6") sender,
            lateout("a7") _,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = ep;
        status = 0;
        label = 0;
        w0 = 0;
        w1 = 0;
        w2 = 0;
        w3 = 0;
        sender = 0;
    }
    to_result(status)?;
    Ok((label_of(label), w0, w1, w2, w3, sender))
}

// RFC-0.33-001 D9: a `sys_ipc_try_recv_msg` (non-blocking, full message —
// `cap::syscall::sys_ipc_try_recv`'s kernel handler already calls the same
// `deliver()` the blocking receive does, filling words and sender identity;
// the existing `sys_ipc_try_recv` wrapper only reads the label) was added and
// removed again in this line. It let service-manager's fault-check run on a
// schedule independent of message arrival, which was the point — but calling
// it on every scheduler turn, for the rest of a run, once nothing further
// would ever be sent, was enough additional emulated work under QEMU's TCG
// that an unrelated task stopped completing its own boot sequence within the
// profile's timeout. Not a deadlock; a throughput regression severe enough to
// look like one, reproduced with the syscall removed from the loop entirely
// (isolating the cause to the always-runnable loop itself, not the
// primitive). service-manager instead blocks in `sys_ipc_recv_msg` as its
// normal state and only busy-polls in a bounded window right after a
// registration (`crates/services/fjell-service-manager/src/main.rs`,
// `REGISTER_POLL_BUDGET`). Left out of the stable surface rather than kept
// unused: nothing here calls it, and "added but never used" is exactly what
// the ABI-snapshot discipline (RFC-0.30-002 §5) means to catch.

/// Decode the sender identity word from `sys_ipc_recv_msg`'s 6th return value.
#[inline]
pub fn ipc_sender_image_id(identity: usize) -> u16 {
    (identity >> 16) as u16
}
#[inline]
pub fn ipc_sender_tid(identity: usize) -> u16 {
    (identity & 0xFFFF) as u16
}

fn to_result(raw: usize) -> Result<usize, SysError> {
    let code = raw as isize;
    if code >= 0 {
        Ok(raw)
    } else {
        Err(SysError::from_isize(code))
    }
}

/// The tag a send, a call or a reply puts in `a1`: the 16-bit `label` and the number of data words that follow (RFC-0.57-008 A1, A3).
/// A word count is the wrapper's to say and never the caller's, so a label cannot be built from a value, and the kernel copies exactly
/// this many words and writes zero for the rest.
#[inline]
const fn ipc_tag(label: u16, words: usize) -> usize {
    (label as usize) | (words << 16)
}

/// The label of a tag the kernel delivered: its low 16 bits (RFC-0.57-008 A4).
#[inline]
const fn label_of(tag: usize) -> u16 {
    (tag & 0xFFFF) as u16
}

// ── M2 syscalls ───────────────────────────────────────────────────────────────

/// Cooperatively yield the CPU.
#[inline]
pub fn sys_yield() {
    ecall0(SyscallNumber::Yield as usize);
}

/// Exit the current task with the given code.
#[inline]
pub fn sys_exit(code: i32) -> ! {
    ecall1(SyscallNumber::Exit as usize, code as usize);
    loop {
        sys_yield();
    }
}

// ── M3 IPC syscalls ───────────────────────────────────────────────────────────

/// Blocking call to `ep_handle` with no data word; returns the **label** of the reply.
///
/// RFC-0.57-008 D2: this used to go through the general `ecall2`, which tells the compiler that `a2` and `a3` survive and says nothing of
/// `a4` and `a5`, while the kernel writes all of `a1`..`a5` when the reply arrives. A source comment called that "structurally exempt"
/// because the return type shows nothing of them; the reason was wrong, since a value the compiler kept in one of those registers was
/// silently replaced. All five are declared as overwritten here, and the callsite audit holds that.
pub fn sys_ipc_call(ep_handle: u32, label: u16) -> Result<u16, SysError> {
    let status: usize;
    let reply: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7") SyscallNumber::IpcCall as usize,
            inlateout("a0") ep_handle as usize => status,
            inlateout("a1") ipc_tag(label, 0) => reply,
            inlateout("a2") 0usize => _,
            inlateout("a3") 0usize => _,
            inlateout("a4") 0usize => _,
            inlateout("a5") 0usize => _,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = (ep_handle, label);
        status = 0;
        reply = 0;
    }
    to_result(status).map(|_| label_of(reply))
}

/// Block waiting to receive on `ep_handle`; returns the message's label.
///
/// RFC-0.28-004 (closes E-033, widened): this used to route through `ecall2`,
/// which declares only `a0`/`a1`. On delivery the kernel also writes `a2`-`a5`
/// (payload words, discarded here by design — see `sys_ipc_recv_msg` for the
/// variant that keeps them) and `a6` (RFC-055 attested sender identity,
/// `cap/syscall.rs`'s `deliver()`) — both undeclared, `E-032`'s Bug A and Bug
/// B in the crate that consolidates services *away* from exactly this
/// defect. The discarded values are unchanged: this call returns only the
/// label (a `u16`, RFC-0.57-008 A3), on purpose (see the governing RFC's answer document
/// §5(c) for whether that discard is still worth a dedicated wrapper — an
/// open escalation, not resolved by this fix).
pub fn sys_ipc_recv(ep_handle: u32) -> Result<u16, SysError> {
    let status: usize;
    let label: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7") SyscallNumber::IpcRecv as usize,
            inlateout("a0") ep_handle as usize => status,
            lateout("a1") label,
            lateout("a2") _,
            lateout("a3") _,
            lateout("a4") _,
            lateout("a5") _,
            lateout("a6") _,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = ep_handle;
        status = 0;
        label = 0;
    }
    to_result(status).map(|_| label_of(label))
}

/// Reply to the pending reply edge with `label` and **no data word**; the caller receives zero in all four.
///
/// RFC-0.57-008 D1, A1, A3. The reply's tag carries a word count (here zero) and the kernel copies that many words and writes zero in the
/// rest, so what the caller receives does not depend on what this function leaves in `a2`..`a5`. It also sets all four to zero, as a second
/// layer: until this, `a2` and `a3` were zero and `a4` and `a5` were whatever the compiler last left there, and the kernel copied them to
/// the caller (E-183). `label` is a `u16`: a value belongs in a word ([`sys_ipc_reply4`]), never in the label.
#[inline]
pub fn sys_ipc_reply(label: u16) -> Result<(), SysError> {
    reply_with(label, 0, [0; 4])
}

/// Reply to the caller blocked in `IpcCall`, carrying **four words** (RFC-0.44-001 R3).
///
/// A reply that must carry a whole 32-byte digest (`attestd`'s `LATEST_DIGEST_REPLY`), or a value such as a lease id or an epoch, uses
/// this. Whatever a caller does not need it passes as zero.
pub fn sys_ipc_reply4(label: u16, words: [usize; 4]) -> Result<(), SysError> {
    reply_with(label, 4, words)
}

/// The one `IpcReply` block: every register the kernel reads (`a1` the tag, `a2`..`a5` the words) is set, and `a0` -- where the kernel
/// writes its status -- is declared as overwritten (RFC-0.57-008 D1, D5).
fn reply_with(label: u16, count: usize, words: [usize; 4]) -> Result<(), SysError> {
    let status: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "li a7, 23", "ecall",
            inlateout("a0") 0usize => status,
            in("a1") ipc_tag(label, count),
            in("a2") words[0],
            in("a3") words[1],
            in("a4") words[2],
            in("a5") words[3],
            lateout("a7") _,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = (label, count, words);
        status = 0;
    }
    to_result(status).map(|_| ())
}

// ── M4 task syscalls ──────────────────────────────────────────────────────────

/// RFC 048: first arg is the `TaskCreate` cap handle; second is the image id.
/// Returns the packed task handle `(index | generation<<16)` on success.
///
/// **RFC-0.48-001:** the kernel now also returns the new task's *boot lease* in `a2`, so this wrapper declares `a2`
/// as an output (`ecall3`) -- under the previous `ecall2` the compiler was told `a2` survives the call, which would
/// have been false. The lease id is discarded here; use [`sys_task_spawn_leased`] to keep it.
#[inline]
pub fn sys_task_spawn(cap_handle: u32, image_id: ImageId) -> Result<usize, SysError> {
    sys_task_spawn_leased(cap_handle, image_id).map(|(handle, _lease)| handle)
}

/// [`sys_task_spawn`], also returning the new task's **boot lease** (RFC-0.48-001).
///
/// Every capability the new task was granted at boot is bound to this lease, which **the caller owns** -- so the caller
/// may revoke it, with `sys_lease_revoke` and a `LeaseAdmin` holding `LEASE_REVOKE` and *no* `LEASE_REVOKE_ANY`, and
/// every funnel-checked use of those capabilities then answers `LeaseRevoked`. (Revoking the lease does not take back an
/// MMIO mapping the task already holds: unmapping is the holder's own act, `MmioUnmap`, or its death.) The lease also ends when the task does.
///
/// # ABI
/// ```text
/// a7 = SyscallNumber::TaskSpawn, a0 = TaskCreate cap handle, a1 = image id
/// → a0 = SysError (0 = Ok), a1 = task handle, a2 = boot lease id (u32)
/// ```
#[inline]
pub fn sys_task_spawn_leased(
    cap_handle: u32,
    image_id: ImageId,
) -> Result<(usize, fjell_abi::lease::LeaseId), SysError> {
    let (r0, r1, r2) = ecall3(
        SyscallNumber::TaskSpawn as usize,
        cap_handle as usize,
        image_id.0 as usize,
        0,
    );
    to_result(r0).map(|_| (r1, fjell_abi::lease::LeaseId(r2 as u32)))
}

/// Start a spawned task (transition to Runnable).
/// `entry_pc` and `stack_top` may be 0 to use the image's default entry.
#[inline]
/// RFC 048: first arg is `TaskControl` cap handle.
pub fn sys_task_start(
    cap_handle: u32,
    task_handle: usize,
    entry_pc: usize,
    stack_top: usize,
) -> Result<(), SysError> {
    to_result(
        ecall2(
            SyscallNumber::TaskStart as usize,
            cap_handle as usize,
            task_handle,
            entry_pc,
            stack_top,
        )
        .0,
    )
    .map(|_| ())
}

/// RFC 048: first arg is `TaskControl` cap handle; second is the task handle.
#[inline]
pub fn sys_task_status(cap_handle: u32, task_handle: usize) -> Result<u8, SysError> {
    to_result(
        ecall2(
            SyscallNumber::TaskStatus as usize,
            cap_handle as usize,
            task_handle,
            0,
            0,
        )
        .0,
    )
    .map(|v| v as u8)
}

/// RFC-0.49-002: take back a device mapping `sys_mmio_map` made, by the virtual address it returned. `cap_handle` is the
/// `MmioRegion` capability (with `MMIO_MAP`) for the mapping's **own region**; `user_va` is the **base** address.
///
/// Whole-mapping only: an interior address, an address never mapped, a second unmap of the same address, and another task's
/// address are all `InvalidArg`; a capability for a different region is `PermissionDenied`; a capability whose lease has been
/// revoked is `LeaseRevoked` -- **a task whose lease is revoked cannot unmap its own mapping**, which is the bound
/// `v1-limitations.md` row 12 records. The device page is never returned to the frame allocator.
#[inline]
pub fn sys_mmio_unmap(cap_handle: CapHandle, user_va: usize) -> Result<(), SysError> {
    to_result(
        ecall2(
            SyscallNumber::MmioUnmap as usize,
            cap_handle.0 as usize,
            user_va,
            0,
            0,
        )
        .0,
    )
    .map(|_| ())
}

/// RFC-0.49-001: **destroy** a task -- afterwards its handle names nothing. `cap_handle` is a `TaskControl` capability
/// carrying `TASK_KILL`; `task_handle` is the `index | generation << 16` handle `sys_task_spawn` returned.
///
/// A live task is stopped and everything the kernel held for it is taken back; a task that already exited or faulted
/// has its slot released (**read its verdict with [`sys_task_status`] first**: after this call the status read is
/// `InvalidCap`). `PermissionDenied` for the caller itself and for the idle task; `InvalidCap` for a stale handle.
#[inline]
pub fn sys_task_kill(cap_handle: u32, task_handle: usize) -> Result<(), SysError> {
    to_result(
        ecall2(
            SyscallNumber::TaskKill as usize,
            cap_handle as usize,
            task_handle,
            0,
            0,
        )
        .0,
    )
    .map(|_| ())
}

// ── M4 lease syscalls ─────────────────────────────────────────────────────────

/// RFC 048: first arg is `LeaseAdmin` cap handle; second is flags.
#[inline]
pub fn sys_lease_create(cap_handle: u32, flags: u32) -> Result<LeaseId, SysError> {
    let (r0, r1) = ecall2(
        SyscallNumber::LeaseCreate as usize,
        cap_handle as usize,
        flags as usize,
        0,
        0,
    );
    to_result(r0).map(|_| LeaseId(r1 as u32))
}

/// One-way IPC send (no reply expected). This is **rendezvous** send, not a
/// buffered post: `sendq`/`recvq` are waiter queues, not message buffers.
/// If a receiver is already waiting, the message is delivered immediately
/// and this call returns. **If no receiver is waiting, this call blocks the
/// caller** until one arrives and takes the message — the kernel's own
/// `SendResult::Queued` states this directly ("must block"), symmetric with
/// `RecvResult::Queued`. `WouldBlock` means the endpoint's **waiter** queue
/// (blocked senders, not buffered messages) is full — too many senders
/// already queued, not a full buffer. RFC-0.27-002 (closes E-022): renamed
/// from `sys_ipc_try_send`, which described a fire-and-forget primitive
/// this kernel does not implement — a caller announcing into an endpoint
/// only it will ever receive on deadlocks here, permanently, with this
/// same blocking behaviour. See `crates/fjell-kernel/src/cap/syscall.rs`'s
/// `sys_ipc_send` for the kernel side, and RFC-0.27-002's `§4` answer
/// document for why a non-blocking variant is not added instead.
pub fn sys_ipc_send(ep_slot: u32, label: u16) -> Result<(), SysError> {
    to_result(
        ecall2(
            SyscallNumber::IpcSend as usize,
            ep_slot as usize,
            ipc_tag(label, 0),
            0,
            0,
        )
        .0,
    )
    .map(|_| ())
}

/// One-way send carrying up to two data words. RFC-0.33-001 D9.
///
/// `sys_ipc_send` cannot carry one: it passes the raw `label` with no word
/// count set, and the kernel's `build_msg` reads the word count from bits
/// 16-23 of that same word and copies only that many words from `a2..`. This
/// packs `tag | (2 << 16)` into `a1` and the two words into `a2`/`a3`, the
/// same convention `sys_ipc_call_words` uses for `IpcCall`.
pub fn sys_ipc_send_words(ep_slot: u32, tag: u16, w0: usize, w1: usize) -> Result<(), SysError> {
    let r0: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7")        SyscallNumber::IpcSend as usize,
            inlateout("a0") ep_slot as usize => r0,
            in("a1")        ipc_tag(tag, 2),
            in("a2")        w0,
            in("a3")        w1,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = (ep_slot, tag, w0, w1);
        r0 = 0;
    }
    to_result(r0).map(|_| ())
}

/// RFC 048: first arg is `LeaseAdmin` cap handle; second is the lease id.
#[inline]
pub fn sys_lease_revoke(cap_handle: u32, lease_id: LeaseId) -> Result<LeaseEpoch, SysError> {
    let (r0, r1) = ecall2(
        SyscallNumber::LeaseRevoke as usize,
        cap_handle as usize,
        lease_id.0 as usize,
        0,
        0,
    );
    to_result(r0).map(|_| LeaseEpoch(r1 as u32))
}

/// RFC 048: first arg is `LeaseAdmin` cap handle; second is the lease id.
#[inline]
pub fn sys_lease_inspect(cap_handle: u32, lease_id: LeaseId) -> Result<LeaseEpoch, SysError> {
    let (r0, r1) = ecall2(
        SyscallNumber::LeaseInspect as usize,
        cap_handle as usize,
        lease_id.0 as usize,
        0,
        0,
    );
    to_result(r0).map(|_| LeaseEpoch(r1 as u32))
}

// ── M4 audit syscalls ─────────────────────────────────────────────────────────

/// Drain up to `buf.len()` bytes of serialized audit records into `buf`.
/// Returns the number of bytes written.
#[inline]
/// Drain kernel audit records into `buf`.
///
/// `cap` is the `CapKind::AuditDrain` capability handle (slot 1 for auditd).
///
/// Returns `Ok((n_records, n_dropped))` where:
/// - `n_records` — number of [`fjell_audit_format::AuditRecordBin`] records
///    written into `buf` (each exactly 32 bytes).
/// - `n_dropped` — cumulative records dropped by the kernel due to ring-full.
/// RFC 054: `cap` is first argument; RFC 053: returns per-drain drop count.
pub fn sys_audit_drain(cap: u32, buf: &mut [u8]) -> Result<(usize, usize), SysError> {
    let (r0, r1, r2) = ecall3(
        SyscallNumber::AuditDrain as usize,
        cap as usize,
        buf.as_mut_ptr() as usize,
        buf.len(),
    );
    to_result(r0)?;
    Ok((r1, r2))
}

/// Issue a syscall number the kernel does not know, for a test that needs the
/// kernel to append an audit record it chooses (RFC-0.41-001).
///
/// The kernel answers `UnknownSyscall` and appends one `unknown_syscall` audit record
/// whose `arg0` is `nr` -- a record a test can cause at will, carrying a value of its
/// own choosing, with no other effect. `nr` must not be a number the kernel dispatches.
pub fn sys_probe_unknown(nr: usize) {
    let _ = ecall0(nr);
}

/// Block until the kernel audit ring is non-empty (RFC-0.41-001).
///
/// `cap` is the same `CapKind::AuditDrain` handle `sys_audit_drain` takes. Returns
/// `Ok(())` at once if the ring already holds records, so a caller that drains until
/// empty and then waits cannot sleep through a record appended in between. Only one
/// task may wait at a time (`BadState` otherwise). Wakes when a record is appended;
/// the caller then drains.
///
/// The `bool` is whether the call **parked** the caller (`true`) or returned at once
/// because the ring was already non-empty (`false`). The second is the lost-wakeup
/// guard's path -- a record appended between the caller's empty drain and this call --
/// and a test that means to exercise it needs to be able to see that it ran.
pub fn sys_audit_wait(cap: u32) -> Result<bool, SysError> {
    let r = ecall2(SyscallNumber::AuditWait as usize, cap as usize, 0, 0, 0);
    to_result(r.0)?;
    Ok(r.1 != 0)
}

/// Raw-pointer variant for negative testing (RFC 050).
///
/// RFC 054: `cap` is first argument; `buf_va`/`buf_len` follow.
// SAFETY: category=raw-pointer-deref forwards a caller-supplied address to the kernel unchecked by this wrapper; the kernel's UserPtr check is the guard, and the negative tests pass deliberately invalid addresses to prove it.
pub unsafe fn sys_audit_drain_ptr(
    buf_va: usize,
    buf_len: usize,
    cap: u32,
) -> Result<(usize, usize), SysError> {
    // RFC 054: cap is a0, buf_va is a1, buf_len is a2.
    let (r0, r1, r2) = ecall3(
        SyscallNumber::AuditDrain as usize,
        cap as usize,
        buf_va,
        buf_len,
    );
    to_result(r0)?;
    Ok((r1, r2))
}

/// Read the monotone clock, in **nanoseconds** (RFC-0.42-002).
///
/// `clock` is a `CapKind::Clock` handle carrying `CLOCK_READ`; without one the kernel
/// refuses. The value counts from an origin the ABI does not define, so **only the
/// difference between two readings is meaningful** -- use `later - earlier`, never the
/// absolute number. It is monotone (never decreases). The resolution is the platform's
/// counter tick (100 ns on QEMU `virt`), so two readings in quick succession may be equal.
///
/// This is a clock to *read*. There is no `sleep` and no wait-until: blocking on time
/// needs the timer interrupt, which stays masked.
pub fn sys_clock_now_ns(clock: CapHandle) -> Result<u64, SysError> {
    let (a0, a1) = ecall2(SyscallNumber::ClockNow as usize, clock.0 as usize, 0, 0, 0);
    to_result(a0)?;
    Ok(a1 as u64)
}

/// RFC 057: request a platform reboot.  Requires a `Reboot` cap with `REBOOT` right.
/// On success, this call never returns.
/// RFC 057: request platform reboot. Never returns on success.
pub fn sys_reboot(reboot_cap: CapHandle, mode: u32) -> Result<(), SysError> {
    let r0 = ecall2(
        SyscallNumber::PlatformReboot as usize,
        reboot_cap.0 as usize,
        mode as usize,
        0,
        0,
    )
    .0;
    to_result(r0).map(|_| ())
}

// ── Debug write (testing only) ────────────────────────────────────────────────

/// Write a single byte to the kernel UART (smoke-test helper).
#[inline]
pub fn sys_debug_write_byte(b: u8) {
    ecall1(SyscallNumber::DebugWrite as usize, b as usize);
}

/// Write a string slice to the kernel UART (smoke-test helper).
#[inline]
pub fn sys_debug_write(s: &str) {
    for b in s.bytes() {
        sys_debug_write_byte(b);
    }
}

/// Write a string followed by '\n'.
#[inline]
pub fn sys_debug_writeln(s: &str) {
    sys_debug_write(s);
    sys_debug_write_byte(b'\n');
}

// ── M6 syscall wrappers ───────────────────────────────────────────────────────

/// `sys_platform_info_get() -> virtio_base_pa`
pub fn sys_platform_info_get() -> Result<usize, SysError> {
    let (a0, a1) = ecall2(SyscallNumber::PlatformInfoGet as usize, 0, 0, 0, 0);
    if a0 != 0 {
        Err(SysError::from_isize(a0 as isize))
    } else {
        Ok(a1)
    }
}

/// `sys_dma_alloc(dma_cap, size_bytes) -> (user_va, phys_addr)`
///
/// The caller must pass `dma_cap`, a `CapKind::DmaRegion` handle with `DMA_ALLOC`
/// (slot 2 for storaged / driver-virtio-blk).  RFC 017; the `DmaAlloc` kind is never granted.
pub fn sys_dma_alloc(dma_cap: u32, size_bytes: usize) -> Result<(usize, usize), SysError> {
    #[allow(unused_variables)]
    let nr = SyscallNumber::DmaAlloc as usize;
    let r0: usize;
    let r1: usize;
    let r2: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7") nr,
            inlateout("a0") dma_cap as usize => r0,
            inlateout("a1") size_bytes => r1,
            lateout("a2") r2,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = (dma_cap, size_bytes);
        r0 = 0;
        r1 = 0;
        r2 = 0;
    }
    to_result(r0)?;
    Ok((r1, r2))
}

/// `sys_ipc_try_recv(ep_handle) -> Ok((label, words)) | Err(WouldBlock | ...)`
///
/// RFC 019: Non-blocking IPC receive.  Returns `Err(SysError::WouldBlock)` if
/// no message is pending, without blocking the calling task. On delivery the kernel writes the same registers a blocking receive does
/// (`a1` the tag, `a2`..`a5` the words, `a6` the sender's identity), and all of them are declared as overwritten here (RFC-0.57-008 A8:
/// this wrapper went through `ecall2`, which declared two of the six). The four words are returned: a word that was not sent is zero (D3).
pub fn sys_ipc_try_recv(ep: CapHandle) -> Result<(u16, [usize; 4]), SysError> {
    let status: usize;
    let tag: usize;
    let (w0, w1, w2, w3): (usize, usize, usize, usize);
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7") SyscallNumber::IpcTryRecv as usize,
            inlateout("a0") ep.0 as usize => status,
            lateout("a1") tag,
            lateout("a2") w0,
            lateout("a3") w1,
            lateout("a4") w2,
            lateout("a5") w3,
            lateout("a6") _,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = ep;
        (status, tag, w0, w1, w2, w3) = (0, 0, 0, 0, 0, 0);
    }
    to_result(status).map(|_| (label_of(tag), [w0, w1, w2, w3]))
}

/// `sys_mmio_map(mmio_cap, offset, size) → Ok(user_va) | Err`
///
/// RFC 016: Caller must hold a `CapKind::MmioRegion` capability.
/// `offset + size` is bounds-checked against the region by the kernel.
pub fn sys_mmio_map(mmio_cap: CapHandle, offset: usize, size: usize) -> Result<usize, SysError> {
    let (r0, r1) = ecall2(
        SyscallNumber::MmioMap as usize,
        mmio_cap.0 as usize,
        offset,
        size,
        0,
    );
    to_result(r0).map(|_| r1)
}
/// `sys_cap_drop(cap_handle) -> Ok(()) | Err`
///
/// RFC 032 (v0.2.0): Explicitly drop a capability slot so it can be reused.
///
/// Succeeds even when the capability's lease has been revoked — a task must always be
/// able to release a dead slot. So does `sys_cap_delete`: the two share one kernel
/// implementation (RFC-0.47-001 D5); see [`sys_cap_delete`] for the two differences.
///
/// # ABI
/// ```text
/// a7 = SyscallNumber::CapDrop (15)
/// a0 = cap_handle (u32)
/// → a0 = SysError (0 = Ok)
/// ```
pub fn sys_cap_drop(cap: CapHandle) -> Result<(), SysError> {
    let r0 = ecall1(SyscallNumber::CapDrop as usize, cap.0 as usize);
    to_result(r0).map(|_| ())
}

/// `sys_cap_delete(cap_handle) -> Ok(()) | Err`
///
/// Releases the capability in `cap`'s slot, **by the same kernel implementation as `sys_cap_drop`**
/// (RFC-0.47-001 D5): no authority is checked and a revoked lease does not stop it, because releasing what you
/// hold can only reduce authority. It differs in exactly two ways: an **empty slot** answers `SlotEmpty`
/// (`sys_cap_drop`: `InvalidCap`), and the kernel **audits every attempt**, failures included (`sys_cap_drop`
/// audits successes). Until 0.47 this had no wrapper, so no service could reach the syscall.
///
/// # ABI
/// ```text
/// a7 = SyscallNumber::CapDelete (12)
/// a0 = cap_handle (u32)
/// → a0 = SysError (0 = Ok)
/// ```
pub fn sys_cap_delete(cap: CapHandle) -> Result<(), SysError> {
    let r0 = ecall1(SyscallNumber::CapDelete as usize, cap.0 as usize);
    to_result(r0).map(|_| ())
}

/// `sys_dma_revoke(a0=device_pa) -> a0=status`  (RFC 036 explicit revoke)
/// RFC 052: cap-validated DMA revoke.
///
/// `cap_handle` must be a `DmaRegion` cap with `DMA_REVOKE` right.
/// `device_pa` identifies the specific region (object_id-based tracking deferred to v0.3).
pub fn sys_dma_revoke(cap_handle: CapHandle, device_pa: usize) -> Result<(), SysError> {
    let (r0, _) = ecall2(
        SyscallNumber::DmaRevoke as usize,
        cap_handle.0 as usize,
        device_pa,
        0,
        0,
    );
    to_result(r0).map(|_| ())
}

/// Raw audit-drain call for negative testing (RFC 042).
///
/// Unlike `sys_audit_drain`, accepts an arbitrary destination pointer so
/// the negative-test service can verify that `UserPtr::new` rejects invalid
/// addresses (null, kernel-space) before any page-table access.
///
/// Returns the raw kernel status code (`0` = Ok, non-zero = error).
///
/// # Safety
/// Must only be called from the negative-test service for error-path testing.
/// The pointed-to memory is NOT read on error; the caller must not use
/// results from a non-Ok status.
// SAFETY: category=raw-pointer-deref forwards a caller-supplied address to the kernel unchecked by this wrapper; the kernel's UserPtr check is the guard, and the negative tests pass deliberately invalid addresses to prove it.
pub unsafe fn sys_audit_drain_raw(ptr: usize, cap: u32) -> usize {
    let (r0, _, _) = ecall3(SyscallNumber::AuditDrain as usize, ptr, 4096, cap as usize);
    r0
}

/// `sys_ipc_call` with three data words (RFC 042 / cap-broker protocol).
///
/// The cap-broker protocol passes:
/// - `w0` = requester ImageId
/// - `w1` = resource class discriminant
/// - `w2` = requested rights mask
///
/// Returns `Ok(reply_label)`. The reply's words are not returned here; [`sys_ipc_call4`] returns them.
/// Passes w0→a2, w1→a3, w2→a4 in the ECALL so the kernel copies them into the `PendingMessage.words` array for the server to read; the
/// fourth word is not sent and arrives as zero (RFC-0.57-008 D3).
///
/// All of `a1`..`a5` are declared as overwritten: the kernel writes the reply's tag into `a1` and its words into `a2`..`a5`
/// (RFC-0.28-004 declared `a2`..`a5`, RFC-0.57-008 D2 holds `sys_ipc_call` to the same).
pub fn sys_ipc_call_words(
    ep: u32,
    tag: u16,
    w0: usize,
    w1: usize,
    w2: usize,
) -> Result<u16, SysError> {
    let r0: usize;
    let r1: usize; // reply tag
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7")          SyscallNumber::IpcCall as usize,
            inlateout("a0")   ep as usize => r0,
            // The word count (3) is the wrapper's, in bits 16-23 of the tag; the kernel copies exactly that many words.
            inlateout("a1")   ipc_tag(tag, 3) => r1,
            inlateout("a2")   w0 => _,
            inlateout("a3")   w1 => _,
            inlateout("a4")   w2 => _,
            // No fourth data word is sent, and the kernel overwrites `a5` with the reply's fourth word.
            inlateout("a5")   0usize => _,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = (ep, tag, w0, w1, w2);
        r0 = 0;
        r1 = 0;
    }
    to_result(r0)?;
    Ok(label_of(r1))
}

/// `IpcCall` with four request words and **all four reply words returned**
/// (RFC-0.38-001 R4).
///
/// `sys_ipc_call_words` sends three words and returns the label alone; this returns the reply's label and its four words, which a service
/// that must receive a whole 32-byte value (`measuredd`'s `HEAD_REPLY`) needs. Returns `Ok((reply_label, [w0, w1, w2, w3]))`; a word the
/// replier did not send is zero (RFC-0.57-008 D3).
///
/// All of `a1`..`a5` are declared `inlateout`: the kernel writes the reply's tag into `a1` and its words into `a2..a5`.
pub fn sys_ipc_call4(ep: u32, tag: u16, words: [usize; 4]) -> Result<(u16, [usize; 4]), SysError> {
    let status: usize;
    let reply: usize;
    let (w0, w1, w2, w3): (usize, usize, usize, usize);
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "li a7, 22", "ecall",
            inlateout("a0") ep as usize => status,
            // Word count 4 in tag bits 16-23, as `ipc_call4` does.
            inlateout("a1") ipc_tag(tag, 4) => reply,
            inlateout("a2") words[0] => w0,
            inlateout("a3") words[1] => w1,
            inlateout("a4") words[2] => w2,
            inlateout("a5") words[3] => w3,
            lateout("a7") _,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = (ep, tag, words);
        (status, reply, w0, w1, w2, w3) = (0, 0, 0, 0, 0, 0);
    }
    to_result(status)?;
    Ok((label_of(reply), [w0, w1, w2, w3]))
}

// ── Cap manipulation wrappers (RFC 042) ───────────────────────────────────────

/// `sys_cap_copy(src, dst_slot) → Ok(new_handle)` (SyscallNumber::CapCopy = 10)
///
/// Copies the capability in `src` into `dst_slot`, returning the new handle.
pub fn sys_cap_copy(src: CapHandle, dst_slot: u32) -> Result<CapHandle, SysError> {
    let (r0, r1) = ecall2(
        SyscallNumber::CapCopy as usize,
        src.0 as usize,
        dst_slot as usize,
        0,
        0,
    );
    to_result(r0)?;
    Ok(CapHandle(r1 as u32))
}

/// `sys_cap_mint(src, dst_slot, rights) → Ok(new_handle)` (SyscallNumber::CapMint = 11)
///
/// Mints a derived capability into `dst_slot` with exactly `rights`, which must be
/// a subset of `src`'s (else `RightsExceed`; `CSpace::mint`).  Used to create caps
/// with fewer rights for rights-denied testing.
pub fn sys_cap_mint(src: CapHandle, dst_slot: u32, rights: u64) -> Result<CapHandle, SysError> {
    let (r0, r1) = ecall2(
        SyscallNumber::CapMint as usize,
        src.0 as usize,
        dst_slot as usize,
        rights as usize,
        0,
    );
    to_result(r0)?;
    Ok(CapHandle(r1 as u32))
}

/// `sys_cap_revoke(cap) → Ok(())` — RFC 049: requires REVOKE right.
///
/// Revokes the capability subtree rooted at `cap`.  Fails with
/// `PermissionDenied` if the source cap lacks `CapRights::REVOKE`.
pub fn sys_cap_revoke(cap: CapHandle) -> Result<(), SysError> {
    to_result(ecall2(SyscallNumber::CapRevoke as usize, cap.0 as usize, 0, 0, 0).0).map(|_| ())
}

/// `sys_cap_install` -- RFC 056, as made true by RFC-0.45-002 and made *derivation* by RFC-0.46-002.
///
/// Installs a capability into the CSpace of **the task the caller is serving**: the caller of the
/// pending IPC reply edge. **There is no target argument**, so a stale or forged target cannot be
/// expressed; call this between `sys_ipc_recv_msg` and `sys_ipc_reply`.
///
/// **There is no object argument either.** `src_cap` is a slot in the *caller's own* CSpace: the kernel
/// takes the object, the kind and the ceiling on the rights from the capability the caller **holds** there.
/// `rights` may be at most what `src_cap` carries (and what the caller's `CapInstall` envelope allows);
/// the installed capability is bound to `lease`, which the caller must own. Authority is derived and
/// attenuated, never minted from an integer.
///
/// Returns `Ok(handle)` -- the new slot's handle in *the target's* CSpace.
pub fn sys_cap_install(
    install_cap: CapHandle,
    src_cap: CapHandle,
    rights: u64,
    lease: LeaseId,
) -> Result<CapHandle, SysError> {
    let (r0, r1) = ecall2(
        SyscallNumber::CapInstall as usize,
        install_cap.0 as usize,
        src_cap.0 as usize,
        rights as usize,
        lease.0 as usize,
    );
    to_result(r0)?;
    Ok(CapHandle(r1 as u32))
}

/// What `sys_cap_inspect` tells a program about one capability it holds, **by name**
/// (E-216). It used to be three numbers in a row (`(usize, u64, u64)`), and the first
/// of them was read against a second table of kind numbers that did not match the
/// kernel's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapInfo {
    /// The kind of object the capability is for.
    pub kind: CapKind,
    /// The rights it holds.
    pub rights: CapRights,
    /// Its badge.
    pub badge: u64,
}

/// `sys_cap_inspect(cap) → Ok(CapInfo { kind, rights, badge })` — RFC 049: requires INSPECT right.
///
/// Fails with `PermissionDenied` if the source cap lacks `CapRights::INSPECT`.
///
/// **A kind number this library does not know is `Err(NotSupported)`** (E-216). The kernel
/// answered, and the answer is a number that no [`CapKind`] has: a kernel newer than the
/// library. It is never turned into a kind (least of all into `Endpoint`, which is what a
/// guess would be): the program is told that it cannot say what it holds.
///
/// RFC-0.28-004 (closes E-033, widened): this used to issue `ecall2` (which
/// only declares `a0`/`a1`) for the real call, then a second raw `ecall` to
/// pick up `rights`/`badge` from `a2`/`a3`. That second block was hardcoded
/// to a stale syscall-number literal with a comment claiming `SyscallNumber::CapInspect`;
/// the literal drifted from the enum at some point and nothing caught it. One
/// syscall now, correctly numbered via the `SyscallNumber` constant rather than a
/// literal, declaring every register the kernel writes.
pub fn sys_cap_inspect(cap: CapHandle) -> Result<CapInfo, SysError> {
    let status: usize;
    let kind: usize;
    let rights: usize;
    let badge: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7") SyscallNumber::CapInspect as usize,
            inlateout("a0") cap.0 as usize => status,
            lateout("a1") kind,
            lateout("a2") rights,
            lateout("a3") badge,
            options(nostack),
        );
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = cap;
        status = 0;
        kind = 0;
        rights = 0;
        badge = 0;
    }
    to_result(status)?;
    let kind = u8::try_from(kind)
        .ok()
        .and_then(CapKind::from_u8)
        .ok_or(SysError::NotSupported)?;
    Ok(CapInfo {
        kind,
        rights: CapRights(rights as u64),
        badge: badge as u64,
    })
}

///
/// Binds a lease to an existing capability in the caller's CSpace.
/// After binding, `require_cap` step 7 verifies the lease is still active
/// before allowing the cap to be used.
///
/// Requires: caller must hold a `LeaseAdmin` capability with `LEASE_CREATE`.
pub fn sys_cap_bind_lease(
    cap: CapHandle,
    lease_id: fjell_abi::lease::LeaseId,
) -> Result<(), SysError> {
    let r = ecall2(
        SyscallNumber::CapBindLease as usize,
        cap.0 as usize,
        lease_id.0 as usize,
        0,
        0,
    );
    to_result(r.0).map(|_| ())
}

// ── v0.4 IRQ and network syscalls (RFC v0.4-001) ─────────────────────────────

/// Bind the calling task to the interrupt line described by `irq_cap`.
///
/// After binding, `sys_irq_wait` will block until that IRQ fires.
/// Requires `Interrupt` cap with `IRQ_BIND` right.
pub fn sys_irq_bind(irq_cap: CapHandle) -> Result<(), SysError> {
    let r = ecall2(SyscallNumber::IrqBind as usize, irq_cap.0 as usize, 0, 0, 0);
    to_result(r.0).map(|_| ())
}

/// Block the calling task until the interrupt line described by `irq_cap`
/// fires.
///
/// Returns once the IRQ has been latched by the kernel.  The driver must call
/// `sys_irq_ack` to re-arm the PLIC line after completing its handling.
/// Requires `Interrupt` cap with `IRQ_BIND` right.
pub fn sys_irq_wait(irq_cap: CapHandle) -> Result<(), SysError> {
    let r = ecall2(SyscallNumber::IrqWait as usize, irq_cap.0 as usize, 0, 0, 0);
    to_result(r.0).map(|_| ())
}

/// Re-arm the interrupt line after `sys_irq_wait` has returned.
///
/// Informs the PLIC that the driver has finished handling the interrupt and
/// is ready to receive another one.  Must be called before blocking on
/// `sys_irq_wait` again.
/// Requires `Interrupt` cap with `IRQ_ACK` right.
pub fn sys_irq_ack(irq_cap: CapHandle) -> Result<(), SysError> {
    let r = ecall2(SyscallNumber::IrqAck as usize, irq_cap.0 as usize, 0, 0, 0);
    to_result(r.0).map(|_| ())
}

/// Symbolic region identifier returned by `sys_platform_info_get`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RegionId(pub u32);

/// `sys_platform_region_resolve(region_id, region_inspect_cap)
///   -> Ok((phys_base_pa, size_bytes))`
///
/// RFC-v0.7.5-001: resolves a symbolic `RegionId` to a physical address pair.
/// Requires a `DeviceInventory` capability with `REGION_RESOLVE` right.
///
/// v0.7.x: the kernel handler is not yet implemented; returns `SysError::UnknownSyscall`.
/// Full implementation in v0.8 alongside `DeviceInventory` capability kind.
pub fn sys_platform_region_resolve(
    region_id: RegionId,
    inspect_cap: CapHandle,
) -> Result<(usize, usize), SysError> {
    let _ = (region_id, inspect_cap);
    Err(SysError::UnknownSyscall)
}

#[cfg(test)]
mod syscall_ext_tests {
    use super::*;

    #[test]
    fn region_id_is_transparent() {
        let r = RegionId(42);
        assert_eq!(r.0, 42);
    }

    #[test]
    fn platform_region_resolve_stub_returns_unknown_syscall() {
        let result = sys_platform_region_resolve(RegionId(0), CapHandle(0));
        // v0.7.x: always UnknownSyscall (not yet implemented)
        assert_eq!(result, Err(fjell_abi::error::SysError::UnknownSyscall));
    }
}
