//! Audit event schema for Fjell OS.
//!
//! Defines the logical `AuditEvent` record and the binary records that `sys_audit_drain`
//! copies out. The kernel ring keeps its own `AuditRecord`; nothing else uses `AuditEvent`.
//!
//! # Binary wire format
//!
//! `sys_audit_drain` copies [`AuditRecordBin`] structs into the caller's
//! buffer.  Each record is exactly [`AUDIT_RECORD_BIN_SIZE`] bytes.
//! The layout is `#[repr(C)]` and stable across builds for a given Fjell
//! version.

#![no_std]

pub mod refusal;

// ── Kind discriminant ────────────────────────────────────────────────────────

/// Declares [`AuditKind`] and the one list that [`AuditKind::from_u16`] reads, from the
/// same text: the number of each kind is written once, beside its name (E-216). Before,
/// the kernel kept a second enum of its own (`AuditKindInternal`) and this crate a
/// third place, the `match` of `from_u16`; they agreed, and once they did not (E-092).
macro_rules! audit_kinds {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $num:literal, )*
        }
    ) => {
        $(#[$meta])*
        $vis enum $name {
            $( $(#[$vmeta])* $variant = $num, )*
        }

        /// Every kind, in the order written above. Private: `AuditKind::ALL` shows it.
        const ALL_KINDS: &[$name] = &[ $( $name::$variant, )* ];
    };
}

audit_kinds! {
    /// Discriminant for each auditable kernel action.
    ///
    /// **Stability**: values are the ones [`AuditRecordBin`] carries in the wire
    /// format.  Do not reorder without bumping the format version.
    ///
    /// **The number of each kind is written here, beside its name, once.** The kernel
    /// uses this enum for what it records, [`AuditKind::from_u16`] is made from this same
    /// list, and two kinds with one number do not compile.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[non_exhaustive]
    #[repr(u16)]
    pub enum AuditKind {
        Boot = 0,
        VmMap = 1,
        VmFault = 2,
        TaskCreate = 3,
        TaskSwitch = 4,
        TaskExit = 5,
        TaskFault = 6,
        Syscall = 7,
        UnknownSyscall = 8,
        // M3 capability / IPC events
        CapCopy = 10,
        CapMint = 11,
        // 12 was `CapDelete` (RFC-0.57-012 D13): the call is removed, and the number is not used again.
        // 13 was `CapRevoke` (E-214, RFC-0.57-012 D10): the call is removed, and the number is not used again.
        // v0.2 capability events (RFC 031–036)
        /// RFC 032 (v0.2.0): explicit slot drop via `sys_cap_drop`.
        CapDrop = 15,
        /// A lease was revoked (RFC-v0.7.4-003 / W-H-02). RFC-0.40-002 (closes E-092): **16**.
        /// The kernel once wrote 40, a number the decoder did not know, so every lease
        /// revocation decoded as `Internal` and this variant was never emitted by anything.
        LeaseRevoked = 16,
        IpcSend = 20,
        IpcRecv = 21,
        IpcCall = 22,
        IpcReply = 23,
        /// A send, a receive, a try-receive or a call that ended in an error other than `WouldBlock`, or a task that was woken
        /// because the lease it waited on was revoked (RFC-0.57-012 D5, E-206).
        ///
        /// `arg0` = the slot of the handle, `arg1` = the number of the system call, `result` = the error (`SysError`). For a task
        /// woken by a revocation the record's `task` is the one that was woken, `arg0` and `arg1` are the slot and the call that it
        /// waited in, and `result` is `LeaseRevoked`.
        IpcDenied = 24,
        /// A refusal that repeats (RFC-0.57-012 D5, E-206): the same task was refused the same thing, with the same error, again.
        /// Only the 2nd, 4th, 8th time and so on is written ([`refusal::Repeat`]).
        ///
        /// `arg0` = the kind of the refusal (`AuditKind` as `u16`), `arg1` = how many times so far, `result` = the error.
        RefusedAgain = 25,
        // v0.2 scheduler events (RFC 037)
        /// RFC 037 (v0.2.0): task consumed its quantum without voluntary yield.
        TaskQuantumExceeded = 30,
        /// RFC-0.42-001 R6 (E-091): a `sys_cap_bind_lease` that was refused. **`0x0604`**, the
        /// code RFC-v0.7.4-003 specified (`AUDIT_LEASE_BIND_REJECTED`).
        ///
        /// `arg0` = the lease id asked for, `arg1` = the capability slot, `result` = the
        /// refusal (`SysError`).
        LeaseBindRejected = 0x0604,
        /// A capability was bound to a lease (RFC-0.57-012 D5, E-206): **`0x0603`**, the code RFC-v0.7.4-003 specified
        /// (`AUDIT_LEASE_BOUND`). Before, a binding was written as `cap.mint` with the two arguments the other way round.
        ///
        /// `arg0` = the lease id, `arg1` = the capability slot (as in `lease.bind_rejected`), `result` = 0.
        LeaseBound = 0x0603,
        /// RFC-0.45-002 R4 (ruling 4): a `sys_cap_install` that succeeded. **`0x0601`**, the
        /// code RFC-v0.7.4-003 specified (`AUDIT_CAP_INSTALLED`).
        ///
        /// `arg0` = the target task index, `arg1` = the object id, `result` = 0.
        CapInstalled = 0x0601,
        /// RFC-0.45-002 R4 (ruling 4): a `sys_cap_install` that was refused. **`0x0602`**
        /// (`AUDIT_CAP_INSTALL_REJECTED`). A separate kind from `CapInstalled` so a reader of
        /// the ring need not decode a result field to tell a grant from a refusal.
        ///
        /// `arg0` = the target task index, or `0xFFFF` if none had been determined;
        /// `arg1` = the object id asked for; `result` = the refusal (`SysError`).
        CapInstallRejected = 0x0602,
        /// RFC-0.46-003: a `sys_lease_revoke` refused because the caller does not own the lease
        /// and its capability lacks `LEASE_REVOKE_ANY`. **`0x0606`**, the next code after
        /// `RFC-v0.7.4-003`'s list. A *successful* revocation is `LeaseRevoked = 16`.
        ///
        /// `arg0` = the lease id asked for, `arg1` = the owner's task index (`0xFFFF` if the
        /// lease could not be read), `result` = the refusal (`SysError`).
        LeaseRevokeRejected = 0x0606,
        // Internal / unclassified
        Internal = 255,
    }
}

impl AuditKind {
    /// Every kind, in the order written in the enum.
    pub const ALL: &'static [AuditKind] = ALL_KINDS;

    /// Convert the wire-format `u16` discriminant back to `AuditKind`.
    ///
    /// A number that is no kind is `Internal`: what a reader does not know is shown as
    /// such, and is never taken for one of the others. Made from the same list as the
    /// enum, so it reads back exactly the number that `kind as u16` writes.
    pub fn from_u16(v: u16) -> Self {
        let mut i = 0;
        while i < ALL_KINDS.len() {
            if ALL_KINDS[i] as u16 == v {
                return ALL_KINDS[i];
            }
            i += 1;
        }
        Self::Internal
    }

    /// Short ASCII label used in JSON Lines output.
    pub fn label(self) -> &'static str {
        match self {
            Self::Boot => "boot",
            Self::VmMap => "vm.map",
            Self::VmFault => "vm.fault",
            Self::TaskCreate => "task.create",
            Self::TaskSwitch => "task.switch",
            Self::TaskExit => "task.exit",
            Self::TaskFault => "task.fault",
            Self::Syscall => "syscall",
            Self::UnknownSyscall => "unknown_syscall",
            Self::CapCopy => "cap.copy",
            Self::CapMint => "cap.mint",
            Self::CapDrop => "cap.drop",
            Self::LeaseRevoked => "lease.revoked",
            Self::IpcSend => "ipc.send",
            Self::IpcRecv => "ipc.recv",
            Self::IpcCall => "ipc.call",
            Self::IpcReply => "ipc.reply",
            Self::IpcDenied => "ipc.denied",
            Self::RefusedAgain => "refused.again",
            Self::TaskQuantumExceeded => "task.quantum_exceeded",
            Self::LeaseBindRejected => "lease.bind_rejected",
            Self::LeaseBound => "lease.bound",
            Self::CapInstalled => "cap.installed",
            Self::CapInstallRejected => "cap.install_rejected",
            Self::LeaseRevokeRejected => "lease.revoke_rejected",
            Self::Internal => "internal",
        }
    }
}

// ── Logical record (used inside fjell-audit-format consumers) ────────────────

/// A logical view of one audit record; the kernel ring stores its own `AuditRecord`, and nothing uses this type.
#[derive(Clone, Copy, Debug)]
pub struct AuditEvent {
    /// Monotonically increasing sequence number.
    pub seq: u64,
    /// Logical clock when the event was recorded: traps the kernel had taken (RFC-0.41-006 R1).
    pub tick: u64,
    /// Task index, if the event is task-scoped.
    pub task: Option<u16>,
    pub kind: AuditKind,
    pub arg0: usize,
    pub arg1: usize,
    /// Zero on success; negative `SysError` value on failure.
    pub result: isize,
}

// ── Stable binary wire format ─────────────────────────────────────────────────

/// Size of one [`AuditRecordBin`] in bytes (32 bytes).
pub const AUDIT_RECORD_BIN_SIZE: usize = 32;

/// How many records the kernel's audit ring holds (RFC-0.41-001).
///
/// One definition, here, because both sides need it: the kernel sizes its ring
/// by it, and `auditd` uses it to say *where* in the trail a loss happened. The
/// ring drops the **newest** record when full and a dropped record takes no
/// sequence number, so the gap cannot be read off the records' `seq`; but it is
/// known to follow the ring's last pending record, and a ring that has dropped
/// anything is full -- so the gap lies after `first_seq + AUDIT_RING_CAPACITY - 1`.
pub const AUDIT_RING_CAPACITY: usize = 256;

/// Flat binary representation of one audit record as drained by
/// `sys_audit_drain`.
///
/// Layout (C, little-endian):
/// ```text
/// offset  size  field
///  0       8    seq    (u64)
///  8       8    tick   (u64)
/// 16       2    kind   (u16, see AuditKind discriminant)
/// 18       2    task   (u16, 0xFFFF = no task)
/// 20       4    arg0   (u32)
/// 24       4    arg1   (u32)
/// 28       4    result (i32)
/// ```
/// Total: 32 bytes.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AuditRecordBin {
    pub seq: u64,
    pub tick: u64,
    pub kind: u16,
    /// Task slot index, or `0xFFFF` if not task-scoped.
    pub task: u16,
    pub arg0: u32,
    pub arg1: u32,
    pub result: i32,
}

// Compile-time size check.
const _: () = assert!(core::mem::size_of::<AuditRecordBin>() == AUDIT_RECORD_BIN_SIZE);

impl AuditRecordBin {
    /// Parse the canonical binary record from a 32-byte slice.
    /// Returns `None` if `bytes.len() < 32`.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < AUDIT_RECORD_BIN_SIZE {
            return None;
        }
        Some(Self {
            seq: u64::from_le_bytes(bytes[0..8].try_into().ok()?),
            tick: u64::from_le_bytes(bytes[8..16].try_into().ok()?),
            kind: u16::from_le_bytes(bytes[16..18].try_into().ok()?),
            task: u16::from_le_bytes(bytes[18..20].try_into().ok()?),
            arg0: u32::from_le_bytes(bytes[20..24].try_into().ok()?),
            arg1: u32::from_le_bytes(bytes[24..28].try_into().ok()?),
            result: i32::from_le_bytes(bytes[28..32].try_into().ok()?),
        })
    }

    /// Return the `AuditKind` discriminant.
    pub fn kind(self) -> AuditKind {
        AuditKind::from_u16(self.kind)
    }
}

// ── RFC 041: audit persistence pipeline types ─────────────────────────────────

/// Size of one [`AuditPersistRecord`] in bytes (40 bytes).
///
/// Extends `AuditRecordBin` (32 bytes) with `persist_seq` and a reserved word (8 bytes).
pub const AUDIT_PERSIST_RECORD_SIZE: usize = 40;

/// Binary record laid out for an `auditd`-to-storaged log (RFC 041); nothing writes it.
///
/// Layout (C, little-endian):
/// ```text
/// offset  size  field
///  0       8    seq           (u64)
///  8       8    tick          (u64)
/// 16       2    kind          (u16)
/// 18       2    task          (u16, 0xFFFF = no task)
/// 20       4    arg0          (u32)
/// 24       4    arg1          (u32)
/// 28       4    result        (i32)
/// 32       4    persist_seq   (u32) — write ordinal in storaged log
/// 36       4    reserved      (u32, must be 0)
/// ```
/// Total: 40 bytes.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AuditPersistRecord {
    pub seq: u64,
    pub tick: u64,
    pub kind: u16,
    pub task: u16,
    pub arg0: u32,
    pub arg1: u32,
    pub result: i32,
    /// Ordinal of this write in the storaged audit log segment.
    pub persist_seq: u32,
    pub _reserved: u32,
}

const _: () = assert!(core::mem::size_of::<AuditPersistRecord>() == AUDIT_PERSIST_RECORD_SIZE);

impl AuditPersistRecord {
    /// Build from an `AuditRecordBin` and a storaged write ordinal.
    pub fn from_bin(bin: &AuditRecordBin, persist_seq: u32) -> Self {
        AuditPersistRecord {
            seq: bin.seq,
            tick: bin.tick,
            kind: bin.kind,
            task: bin.task,
            arg0: bin.arg0,
            arg1: bin.arg1,
            result: bin.result,
            persist_seq,
            _reserved: 0,
        }
    }

    /// Extract the base `AuditRecordBin`.
    pub fn to_bin(&self) -> AuditRecordBin {
        AuditRecordBin {
            seq: self.seq,
            tick: self.tick,
            kind: self.kind,
            task: self.task,
            arg0: self.arg0,
            arg1: self.arg1,
            result: self.result,
        }
    }

    /// Return the `AuditKind` discriminant.
    pub fn kind(&self) -> AuditKind {
        AuditKind::from_u16(self.kind)
    }
}

/// Magic bytes for an on-disk audit log segment header (RFC 041); nothing reads or writes it.
pub const AUDIT_LOG_MAGIC: [u8; 8] = *b"FJLAUDIT";

/// Schema version for the v0.2 audit log format.
pub const AUDIT_LOG_SCHEMA_V2: u16 = 2;

/// Header laid out for the start of a storaged audit log segment; nothing writes it.
///
/// Size: 32 bytes (matches `AUDIT_RECORD_BIN_SIZE` for alignment).
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AuditLogHeader {
    /// Magic identifier `FJLAUDIT`.
    pub magic: [u8; 8], // offset 0
    /// Sequence number of the first record in this segment.
    pub first_seq: u64, // offset 8
    /// Records dropped, as `sys_audit_drain.a2` reports them (since the last drain), at segment open.
    pub dropped_at_open: u64, // offset 16
    /// Schema version (`AUDIT_LOG_SCHEMA_V2 = 2`).
    pub schema_version: u16, // offset 24
    /// Flags (reserved, must be 0).
    pub flags: u16, // offset 26
    /// Reserved (padding to 32 bytes).
    pub _reserved: u32, // offset 28
                        // Total: 32 bytes
}

const _: () = assert!(core::mem::size_of::<AuditLogHeader>() == AUDIT_RECORD_BIN_SIZE);

impl AuditLogHeader {
    pub fn new(first_seq: u64, dropped_at_open: u64) -> Self {
        AuditLogHeader {
            magic: AUDIT_LOG_MAGIC,
            first_seq,
            dropped_at_open,
            schema_version: AUDIT_LOG_SCHEMA_V2,
            flags: 0,
            _reserved: 0,
        }
    }
    pub fn is_valid(&self) -> bool {
        self.magic == AUDIT_LOG_MAGIC
            && self.schema_version == AUDIT_LOG_SCHEMA_V2
            && self.flags == 0
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persist_record_roundtrip() {
        let bin = AuditRecordBin {
            seq: 42,
            tick: 100,
            kind: 15, /* CapDrop */
            task: 3,
            arg0: 1,
            arg1: 0,
            result: 0,
        };
        let persist = AuditPersistRecord::from_bin(&bin, 7);
        assert_eq!(persist.persist_seq, 7);
        assert_eq!(persist.kind(), AuditKind::CapDrop);
        let back = persist.to_bin();
        assert_eq!(back.seq, 42);
        assert_eq!(back.kind, 15);
    }

    #[test]
    fn audit_log_header_validity() {
        let h = AuditLogHeader::new(0, 0);
        assert!(h.is_valid());
        let bad_magic = AuditLogHeader {
            magic: *b"BADBADBA",
            ..h
        };
        assert!(!bad_magic.is_valid());
    }

    #[test]
    fn audit_kind_v2_labels() {
        assert_eq!(AuditKind::CapDrop.label(), "cap.drop");
        assert_eq!(AuditKind::LeaseRevoked.label(), "lease.revoked");
        assert_eq!(
            AuditKind::TaskQuantumExceeded.label(),
            "task.quantum_exceeded"
        );
    }

    // RFC-0.42-001 R6: a refused lease bind decodes under its own name. Without the
    // variant it would decode as `Internal` -- the E-092 defect, again.
    #[test]
    fn a_refused_lease_bind_decodes_as_itself() {
        assert_eq!(AuditKind::from_u16(0x0604), AuditKind::LeaseBindRejected);
        assert_eq!(AuditKind::LeaseBindRejected.label(), "lease.bind_rejected");
        assert_eq!(AuditKind::LeaseBindRejected as u16, 0x0604);
        assert_eq!(AuditKind::from_u16(0x0601), AuditKind::CapInstalled);
        assert_eq!(AuditKind::CapInstalled.label(), "cap.installed");
        assert_eq!(AuditKind::CapInstalled as u16, 0x0601);
        assert_eq!(AuditKind::from_u16(0x0602), AuditKind::CapInstallRejected);
        assert_eq!(
            AuditKind::CapInstallRejected.label(),
            "cap.install_rejected"
        );
        assert_eq!(AuditKind::CapInstallRejected as u16, 0x0602);
        assert_eq!(AuditKind::from_u16(0x0606), AuditKind::LeaseRevokeRejected);
        assert_eq!(
            AuditKind::LeaseRevokeRejected.label(),
            "lease.revoke_rejected"
        );
        assert_eq!(AuditKind::LeaseRevokeRejected as u16, 0x0606);
    }

    #[test]
    fn persist_record_size_check() {
        assert_eq!(
            core::mem::size_of::<AuditPersistRecord>(),
            AUDIT_PERSIST_RECORD_SIZE
        );
    }

    #[test]
    fn audit_log_header_size_check() {
        assert_eq!(
            core::mem::size_of::<AuditLogHeader>(),
            AUDIT_RECORD_BIN_SIZE
        );
    }
}

/// E-216: a kind of audit record has one number, written once, and the way back from the
/// number and the name come from the same list.
#[cfg(test)]
mod e216_one_number_per_kind_tests {
    use super::AuditKind;

    /// The numbers the published kinds have. They are on the wire (`AuditRecordBin.kind`),
    /// so they do not change; this list is a test, and nothing reads it. A kind added
    /// to the enum must be written here too, on purpose.
    const NUMBERS: &[(AuditKind, u16)] = &[
        (AuditKind::Boot, 0),
        (AuditKind::VmMap, 1),
        (AuditKind::VmFault, 2),
        (AuditKind::TaskCreate, 3),
        (AuditKind::TaskSwitch, 4),
        (AuditKind::TaskExit, 5),
        (AuditKind::TaskFault, 6),
        (AuditKind::Syscall, 7),
        (AuditKind::UnknownSyscall, 8),
        (AuditKind::CapCopy, 10),
        (AuditKind::CapMint, 11),
        (AuditKind::CapDrop, 15),
        (AuditKind::LeaseRevoked, 16),
        (AuditKind::IpcSend, 20),
        (AuditKind::IpcRecv, 21),
        (AuditKind::IpcCall, 22),
        (AuditKind::IpcReply, 23),
        (AuditKind::IpcDenied, 24),
        (AuditKind::RefusedAgain, 25),
        (AuditKind::TaskQuantumExceeded, 30),
        (AuditKind::LeaseBindRejected, 0x0604),
        (AuditKind::LeaseBound, 0x0603),
        (AuditKind::CapInstalled, 0x0601),
        (AuditKind::CapInstallRejected, 0x0602),
        (AuditKind::LeaseRevokeRejected, 0x0606),
        (AuditKind::Internal, 255),
    ];

    #[test]
    fn every_kind_reads_back_as_itself() {
        assert!(!AuditKind::ALL.is_empty());
        for &k in AuditKind::ALL {
            assert_eq!(AuditKind::from_u16(k as u16), k, "{k:?} = {}", k as u16);
        }
    }

    #[test]
    fn the_numbers_are_the_published_ones() {
        assert_eq!(
            AuditKind::ALL.len(),
            NUMBERS.len(),
            "a kind was added or removed: write its number in NUMBERS too, on purpose"
        );
        for (&k, &(named, n)) in AuditKind::ALL.iter().zip(NUMBERS) {
            assert_eq!(k, named, "ALL and NUMBERS differ in order");
            assert_eq!(k as u16, n, "{k:?}");
        }
    }

    /// Every kind has a label, and no two share one: `label` is a `match` with no
    /// catch-all arm, so a kind without a label does not compile, and this finds two
    /// that were given the same.
    #[test]
    fn every_kind_has_its_own_label() {
        for (i, a) in AuditKind::ALL.iter().enumerate() {
            assert!(!a.label().is_empty(), "{a:?}");
            for b in &AuditKind::ALL[i + 1..] {
                assert_ne!(a.label(), b.label(), "{a:?} and {b:?}");
            }
        }
    }

    /// A number that is no kind is `Internal`: shown as unknown, never as another kind.
    #[test]
    fn a_number_that_is_no_kind_is_internal() {
        for n in [
            9u16, 12, 13, 14, 17, 40, 41, 0x0605, 0x0607, 254, 256, 0xFFFF,
        ] {
            assert!(
                AuditKind::ALL.iter().all(|&k| k as u16 != n),
                "{n} is a kind: this list of free numbers is stale"
            );
            assert_eq!(AuditKind::from_u16(n), AuditKind::Internal, "{n}");
        }
    }
}
