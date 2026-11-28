//! Syscall error codes returned in register `a0`.

/// Syscall return status.
///
/// Zero means success; negative values indicate specific errors.
#[repr(isize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SysError {
    Ok = 0,
    // ── General errors ─────────────────────────────────────────────────────
    UnknownSyscall = -1,
    InvalidArg = -2,
    PermissionDenied = -3,
    BadState = -4,
    InternalError = -5,
    // ── Capability errors ──────────────────────────────────────────────────
    /// Handle is invalid or generation has been recycled.
    InvalidCap = -10,
    /// Capability kind does not match the expected kind.
    WrongType = -11,
    /// The referenced slot is empty.
    SlotEmpty = -12,
    /// The destination slot is already occupied.
    SlotOccupied = -13,
    /// Attempted to grant more rights than the source capability holds.
    RightsExceed = -14,
    /// Capability transfer is not permitted by the source rights.
    CapTransferDenied = -15,
    // ── IPC errors ─────────────────────────────────────────────────────────
    /// Non-blocking operation would have blocked.
    WouldBlock = -20,
    /// Endpoint send or receive queue is full.
    QueueFull = -21,
    /// Message exceeds the maximum word or cap count.
    MsgTooLong = -22,
    /// Waiting endpoint or reply edge was cancelled.
    Canceled = -23,
    // ── Resource errors ────────────────────────────────────────────────────
    NoMemory = -30,
    AlreadyMapped = -31,
    NotMapped = -32,
    InvalidAddress = -33,
    NotSupported = -34,
    /// The task table has no free slot (RFC-0.34-002 D1). Distinct from `NoMemory`
    /// (no physical frame, or a mapping failed): a caller — and a person reading
    /// what `init` prints — must be able to tell *the table is full* from *the
    /// allocator is exhausted*, because the remedies differ (raise `MAX_TASKS`
    /// and its dependents, or free memory).
    TaskTableFull = -35,
    // ── Lease / v0.2 errors ────────────────────────────────────────────────
    /// The capability's lease has been revoked (epoch mismatch or state Revoked).
    LeaseRevoked = -40,
    /// Lease not yet active or epoch check invalid.
    LeaseExpired = -41,
    /// Handle generation does not match the slot's current generation.
    GenerationMismatch = -42,
    /// The lease table has no free or reclaimable slot (RFC-0.46-001). Distinct from
    /// [`SysError::LeaseQuotaExceeded`]: the *system* is out of lease slots, as opposed to *this owner*
    /// holding its share (the same split `TaskTableFull` makes against `NoMemory`).
    LeaseTableFull = -43,
    /// The caller already owns the maximum number of `Active` leases (RFC-0.46-001 R-Q): no single owner
    /// can deny the lease table to everyone else. Back off and revoke something of your own.
    LeaseQuotaExceeded = -44,
    // ── Device-mapping errors (RFC-0.51-002, E-138) ─────────────────────────
    /// The caller already holds the maximum number of device mappings (`MAX_MMIO_MAPPINGS_PER_OWNER`): **this owner** is at its share,
    /// so no single task can take the mapping table from everyone else. **Retryable by the caller**, once it unmaps something of its
    /// own. The sibling of [`SysError::LeaseQuotaExceeded`]; before 0.51 this condition did not exist and a full table answered
    /// `NoMemory`, which is also what an out-of-frames allocator answers -- so a driver could not tell *the table is full* from
    /// *you are over your share* from *there is no memory*.
    MmioQuotaExceeded = -45,
    /// The device-mapping table has no free entry for anyone (RFC-0.51-002): **the system** is out, not this owner. The sibling of
    /// [`SysError::LeaseTableFull`] and [`SysError::TaskTableFull`], and distinct from [`SysError::NoMemory`], which is now only the
    /// frame allocator being out. Not retryable by this caller: other holders must release.
    MmioTableFull = -46,
    /// The spawner already has the maximum number of **live children** its image is allowed (RFC-0.51-001 D8): *this spawner* is at
    /// its share. Retryable after one of its children exits -- the count is the `Active` boot leases it owns, which the death path
    /// revokes. Distinct from [`SysError::TaskTableFull`] (the **system** has no free task slot; not retryable by this caller) and
    /// from [`SysError::NoMemory`] (the allocator is out).
    TaskQuotaExceeded = -47,
}

impl SysError {
    pub fn from_isize(v: isize) -> Self {
        match v {
            0 => Self::Ok,
            -1 => Self::UnknownSyscall,
            -2 => Self::InvalidArg,
            -3 => Self::PermissionDenied,
            -4 => Self::BadState,
            -10 => Self::InvalidCap,
            -11 => Self::WrongType,
            -12 => Self::SlotEmpty,
            -13 => Self::SlotOccupied,
            -14 => Self::RightsExceed,
            -15 => Self::CapTransferDenied,
            -20 => Self::WouldBlock,
            -21 => Self::QueueFull,
            -22 => Self::MsgTooLong,
            -23 => Self::Canceled,
            -30 => Self::NoMemory,
            -31 => Self::AlreadyMapped,
            -32 => Self::NotMapped,
            -33 => Self::InvalidAddress,
            -34 => Self::NotSupported,
            -35 => Self::TaskTableFull,
            -40 => Self::LeaseRevoked,
            -41 => Self::LeaseExpired,
            -42 => Self::GenerationMismatch,
            -43 => Self::LeaseTableFull,
            -44 => Self::LeaseQuotaExceeded,
            -45 => Self::MmioQuotaExceeded,
            -46 => Self::MmioTableFull,
            -47 => Self::TaskQuotaExceeded,
            _ => Self::InternalError,
        }
    }
}
