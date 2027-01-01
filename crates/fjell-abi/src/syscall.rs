//! Syscall numbers for the Fjell OS ABI.
//!
//! Calling convention:
//!   a7 = syscall number
//!   a0–a5 = arguments
//!   a0 (return) = SysError code (0 = Ok, negative = error)
//!   a1.. (return) = values on success (`IpcRecv`: tag a1, words a2–a5, sender a6)
//!
//! After `ecall`, `sepc` is advanced by 4 before `sret`.

/// Syscall numbers.
#[repr(usize)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyscallNumber {
    // ── M2 syscalls ────────────────────────────────────────────────────────
    Yield = 0,
    Exit = 1,
    /// Append one byte (`a0`) to the task's console line, no capability; present in every build, and the console path of every service.
    DebugWrite = 2,

    // ── M3 capability syscalls ─────────────────────────────────────────────
    /// Copy a capability within the calling task's CSpace.
    CapCopy = 10,
    /// Copy with rights attenuation and/or badge assignment.
    CapMint = 11,
    // 12 was `CapDelete`, a second way to release a capability: the same work as `CapDrop`, with another error for an empty slot and a record of
    // every attempt. Two names for one act (RFC-0.57-012 D13). Removed at 0.57. **The number is not used again**: a program built for the old ABI
    // is told `UnknownSyscall`, and never gets another function. A capability is given up with `CapDrop`.
    // 13 was `CapRevoke`, which said that it took back what a capability had been derived into, and left a part of it usable
    // (E-214, RFC-0.57-012 D10). Removed at 0.57 with the right `REVOKE` and the link from a capability to its source. **The number
    // is not used again**: a program built for the old ABI is told `UnknownSyscall`, and never gets another function. Authority ends
    // when its holder drops it (`CapDrop`), and when its lease is revoked (`LeaseRevoke`).
    /// Inspect a capability slot (debug / introspection).
    CapInspect = 14,
    /// Explicitly drop a capability slot, freeing it for reuse (RFC 032 / v0.2). **The one way to give a capability up** (RFC-0.57-012 D13).
    ///
    /// Succeeds even when the capability's lease has been revoked. An empty slot is answered `SlotEmpty`, and a
    /// refusal is recorded with its error (`cap.drop`), as for `CapCopy` and `CapMint`.
    CapDrop = 15,
    /// Bind a lease to an existing capability (RFC 006 `LeaseBinding`).
    ///
    /// After binding, `require_cap` step 7 checks whether the lease is still
    /// active before allowing the cap to be used.  The caller must hold a
    /// `LeaseAdmin` capability with `LEASE_CREATE` (otherwise
    /// `PermissionDenied`), and the lease must be `Active` (otherwise
    /// `LeaseRevoked`).
    CapBindLease = 16,
    /// RFC 056, made real by RFC-0.45-002 and a *derivation* by RFC-0.46-002: install a capability into the
    /// CSpace of **the task the caller is serving** -- the caller of its pending IPC reply edge. There is no
    /// target argument and no object argument: `a0` install capability, `a1` **source capability** (a slot
    /// in the caller's own CSpace, from which the kernel takes the object, kind and rights ceiling), `a2`
    /// rights, `a3` lease id; returns the handle in the target's CSpace in `a1`. `Endpoint` only; always
    /// lease-bound to a lease the installer owns.
    CapInstall = 17,
    /// RFC 057 / RFC-0.33-001 D8: platform reset. Requires a `Reboot`
    /// capability with the `REBOOT` right; on success does not return.
    PlatformReboot = 18,

    // ── M3 IPC syscalls ────────────────────────────────────────────────────
    /// Synchronous send (blocks until a receiver is ready).
    IpcSend = 20,
    /// Synchronous receive (blocks until a sender delivers).
    IpcRecv = 21,
    /// Send + block waiting for a one-shot reply.
    IpcCall = 22,
    /// Consume the one-shot reply edge and deliver a reply.
    IpcReply = 23,
    /// Non-blocking IPC recv — returns WouldBlock if no message pending.
    IpcTryRecv = 24,

    // ── M4 task-spawn syscalls ─────────────────────────────────────────────
    /// Spawn a new task from a named embedded image; returns task_handle.
    TaskSpawn = 40,
    /// Make a Spawned task Runnable (first-time start).
    TaskStart = 41,
    /// Query a task's current state.
    TaskStatus = 42,
    /// Terminate a running task (optional M4).
    TaskKill = 43,

    // ── M4 lease syscalls ──────────────────────────────────────────────────
    /// Create a new lease; returns LeaseId packed into a0.
    LeaseCreate = 50,
    /// Revoke a lease (increment epoch); invalidates all bound capabilities.
    LeaseRevoke = 51,
    /// Inspect a lease's current epoch.
    LeaseInspect = 52,

    // ── M4 audit syscalls ──────────────────────────────────────────────────
    /// Copy pending audit records from the kernel ring into user buffer.
    AuditDrain = 60,
    /// Block the calling task until the kernel audit ring is non-empty
    /// (RFC-0.41-001). Takes the same `AuditDrain` capability as `AuditDrain`: a
    /// wake on the ring grants authority over nothing. A syscall of its own, not
    /// `AuditDrain` blocking when empty, because a `Drain` that parks its caller
    /// implies less than it does -- the idiom is `IrqBind`/`IrqAck`/`IrqWait`.
    AuditWait = 61,
    // ── M6: device / MMIO / DMA primitives ─────────────────────────────────
    PlatformInfoGet = 80,
    MmioMap = 90,
    MmioUnmap = 91,
    IrqBind = 100,
    IrqAck = 101,
    /// Block the calling task until the bound IRQ fires (RFC v0.4-001).
    IrqWait = 102,
    DmaAlloc = 110,
    // 111 was `DmaShare`, a syscall that was declared and never dispatched, and that was mis-specified (RFC-0.49-002 D6):
    // it would have routed inter-service messaging through device DMA memory. Retired at 0.49; the number is not reused.
    DmaRevoke = 112,
    /// Read the monotone clock, in nanoseconds (RFC-0.42-002). Needs a
    /// `CapKind::Clock` capability carrying `CLOCK_READ`. The next free number after
    /// `DmaRevoke`: `120` is retired (below) and is not reused.
    ClockNow = 113,
    // 120 was `Reboot`, an undispatched duplicate of `PlatformReboot` (18).
    // Retired at RFC-0.33-001 D8, once 18 had a real dispatch arm: two
    // numbers for one syscall is the thing D2 exists to not repeat. The
    // number is retired, not reassigned.
}

impl SyscallNumber {
    /// Decode a raw `usize` into a `SyscallNumber`, returning `None` for
    /// unknown values.
    pub fn from_usize(n: usize) -> Option<Self> {
        match n {
            0 => Some(Self::Yield),
            1 => Some(Self::Exit),
            2 => Some(Self::DebugWrite),
            10 => Some(Self::CapCopy),
            11 => Some(Self::CapMint),
            14 => Some(Self::CapInspect),
            15 => Some(Self::CapDrop),
            16 => Some(Self::CapBindLease),
            17 => Some(Self::CapInstall),
            18 => Some(Self::PlatformReboot),
            20 => Some(Self::IpcSend),
            21 => Some(Self::IpcRecv),
            22 => Some(Self::IpcCall),
            23 => Some(Self::IpcReply),
            24 => Some(Self::IpcTryRecv),
            40 => Some(Self::TaskSpawn),
            41 => Some(Self::TaskStart),
            42 => Some(Self::TaskStatus),
            43 => Some(Self::TaskKill),
            50 => Some(Self::LeaseCreate),
            51 => Some(Self::LeaseRevoke),
            52 => Some(Self::LeaseInspect),
            60 => Some(Self::AuditDrain),
            61 => Some(Self::AuditWait),
            80 => Some(Self::PlatformInfoGet),
            90 => Some(Self::MmioMap),
            91 => Some(Self::MmioUnmap),
            100 => Some(Self::IrqBind),
            101 => Some(Self::IrqAck),
            // RFC-0.25-001: this arm was missing — IrqWait's ecalls (a7=102)
            // fell through to `None`/UnknownSyscall no matter what dispatch
            // logic R4 added, since `from_usize` never round-tripped 102 at
            // all. IrqBind/IrqAck happened to be adjacent and correct, which
            // is presumably why this was never noticed before now: nothing
            // exercised IrqWait's numeric round-trip until R4 gave it a real
            // dispatch arm to reach. Caught live via a QEMU serial log
            // showing "irq_wait error" with no kernel-side log line at all
            // from `sys_irq_wait` — i.e. the syscall never reached it.
            102 => Some(Self::IrqWait),
            110 => Some(Self::DmaAlloc),
            112 => Some(Self::DmaRevoke),
            113 => Some(Self::ClockNow),
            _ => None,
        }
    }
}

#[cfg(test)]
mod rfc_0_41_001_tests {
    use super::SyscallNumber;

    /// RFC-0.41-001: `from_usize` must round-trip `AuditWait`. `IrqWait`'s arm was
    /// once silently missing (see below), so the new number is checked by name.
    #[test]
    fn audit_wait_round_trips_beside_audit_drain() {
        assert_eq!(SyscallNumber::AuditWait as usize, 61);
        assert_eq!(SyscallNumber::AuditDrain as usize, 60);
        assert_eq!(
            SyscallNumber::from_usize(SyscallNumber::AuditWait as usize),
            Some(SyscallNumber::AuditWait)
        );
        assert_eq!(
            SyscallNumber::from_usize(SyscallNumber::AuditDrain as usize),
            Some(SyscallNumber::AuditDrain)
        );
    }
}

#[cfg(test)]
mod rfc_0_25_001_tests {
    use super::SyscallNumber;

    /// RFC-0.25-001: `from_usize` must round-trip IrqBind/IrqWait/IrqAck —
    /// 102 (IrqWait) was silently absent from the match until this RFC,
    /// discovered live via a QEMU log showing the syscall never reaching
    /// its kernel dispatch arm at all.
    #[test]
    fn irq_syscalls_round_trip() {
        assert_eq!(
            SyscallNumber::from_usize(SyscallNumber::IrqBind as usize),
            Some(SyscallNumber::IrqBind)
        );
        assert_eq!(
            SyscallNumber::from_usize(SyscallNumber::IrqWait as usize),
            Some(SyscallNumber::IrqWait)
        );
        assert_eq!(
            SyscallNumber::from_usize(SyscallNumber::IrqAck as usize),
            Some(SyscallNumber::IrqAck)
        );
    }
}
// v0.7.x additions
impl SyscallNumber {
    // PlatformRegionResolve: resolve a symbolic RegionId to (pa, size).
    // Requires DeviceInventory capability with REGION_RESOLVE right.
    // Reserved slot; the kernel has no handler, so the wrapper answers UnknownSyscall.
    pub const PLATFORM_REGION_RESOLVE: usize = 0x60;
}

#[cfg(test)]
mod rfc_0_42_002_tests {
    use super::SyscallNumber;

    #[test]
    fn clock_now_is_113_and_round_trips() {
        assert_eq!(SyscallNumber::ClockNow as usize, 113);
        assert_eq!(
            SyscallNumber::from_usize(113),
            Some(SyscallNumber::ClockNow)
        );
    }

    /// `120` was `Reboot`; reviving it would make old and new ABIs disagree silently.
    #[test]
    fn the_retired_number_stays_retired() {
        assert_eq!(SyscallNumber::from_usize(120), None);
    }

    /// `13` was `CapRevoke` (E-214, RFC-0.57-012 D10): removed, and its number is not used again, so a program built for the
    /// old ABI is told `UnknownSyscall` and never gets another function.
    #[test]
    fn cap_revoke_13_stays_retired() {
        assert_eq!(SyscallNumber::from_usize(13), None);
        // The numbers either side are untouched.
        assert_eq!(SyscallNumber::CapMint as usize, 11);
        assert_eq!(SyscallNumber::CapInspect as usize, 14);
    }

    /// `12` was `CapDelete` (RFC-0.57-012 D13): the same work as `CapDrop`, removed; its number is not used again, so a program built for the old ABI is
    /// told `UnknownSyscall` and never gets another function.
    #[test]
    fn cap_delete_12_stays_retired() {
        assert_eq!(SyscallNumber::from_usize(12), None);
        // The numbers either side are untouched.
        assert_eq!(SyscallNumber::CapMint as usize, 11);
        assert_eq!(SyscallNumber::CapInspect as usize, 14);
        assert_eq!(SyscallNumber::CapDrop as usize, 15);
    }

    /// `111` was `DmaShare` (RFC-0.49-002 D6): declared, never dispatched, mis-specified; reviving it would make old and new
    /// ABIs disagree silently.
    #[test]
    fn dma_share_111_stays_retired() {
        assert_eq!(SyscallNumber::from_usize(111), None);
        // The numbers either side are untouched.
        assert_eq!(SyscallNumber::DmaAlloc as usize, 110);
        assert_eq!(SyscallNumber::DmaRevoke as usize, 112);
    }
}
