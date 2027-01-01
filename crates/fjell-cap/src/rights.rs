//! Capability rights bitmask, kind discriminant, object scope, and error types.
//!
//! All types in this module are from RFC 031 §2.1–§2.7 (v0.2.0).
//!
//! # Backward-compatibility note
//! `CapRights` was extended from `u32` to `u64` in v0.2.0 (RFC 031 §2.1).
//! Service crates that hardcode raw `u32` constants must be migrated to the
//! named constants in this module.

use fjell_abi::lease::LeaseId;
use fjell_abi::task::TaskId;

// ── CapRights ─────────────────────────────────────────────────────────────────

/// Permission bits attached to a capability (RFC 031 §2.1).
///
/// Invariant CAP-A: `child.rights ⊆ parent.rights` must hold after any
/// `cap_copy`, `cap_mint`, or delegation operation.
///
/// Rights must be checked independently of kind; a correct kind alone is
/// insufficient to authorise an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct CapRights(pub u64);

#[allow(clippy::unusual_byte_groupings)]
impl CapRights {
    // Memory / mapping rights
    pub const READ: Self = CapRights(1 << 0);
    pub const WRITE: Self = CapRights(1 << 1);
    pub const EXECUTE: Self = CapRights(1 << 2);

    // IPC rights
    pub const SEND: Self = CapRights(1 << 3);
    pub const RECV: Self = CapRights(1 << 4);
    pub const CALL: Self = CapRights(1 << 5);
    pub const REPLY: Self = CapRights(1 << 6);

    // Capability management rights
    pub const COPY: Self = CapRights(1 << 7);
    pub const MINT: Self = CapRights(1 << 8);
    // Bit 9 was `REVOKE`, the right that `cap_revoke` asked for (E-214, RFC-0.57-012 D10). Removed at 0.57 with the call, and **not
    // used again**: `Self::RETIRED_REVOKE_BIT` keeps it out of both aggregates, so a right that is ever given this bit is granted by
    // name and by nobody's blanket.
    pub const INSPECT: Self = CapRights(1 << 10);
    /// **Reserved (RFC-0.47-001 D5/F9).** Releasing a capability you hold needs no right -- it can only reduce
    /// authority -- so nothing in the kernel requires this bit and it confers nothing. It is retained, not
    /// removed, because removing a bit is an ABI change and the capability manifest and the broker name it.
    pub const DROP: Self = CapRights(1 << 11);

    // Task management rights
    pub const TASK_CREATE: Self = CapRights(1 << 12);
    pub const TASK_START: Self = CapRights(1 << 13);
    pub const TASK_STATUS: Self = CapRights(1 << 14);
    pub const TASK_KILL: Self = CapRights(1 << 15);

    // Lease management rights
    pub const LEASE_CREATE: Self = CapRights(1 << 16);
    pub const LEASE_REVOKE: Self = CapRights(1 << 17);
    pub const LEASE_INSPECT: Self = CapRights(1 << 18);

    // Device rights
    pub const MMIO_MAP: Self = CapRights(1 << 19);
    pub const DMA_ALLOC: Self = CapRights(1 << 20);
    pub const DMA_USE: Self = CapRights(1 << 21);
    pub const DMA_REVOKE: Self = CapRights(1 << 22);

    // System rights
    pub const AUDIT_DRAIN: Self = CapRights(1 << 23);
    pub const BOOT_READ: Self = CapRights(1 << 24);
    pub const REBOOT: Self = CapRights(1 << 25);
    /// RFC 056: authority to call `sys_cap_install` (meta-right; bit 26).
    pub const CAP_INSTALL: Self = CapRights(1 << 26);

    // Interrupt rights (RFC-0.25-001)
    /// Authority to call `sys_irq_bind` on an `Interrupt` capability.
    pub const IRQ_BIND: Self = CapRights(1 << 27);
    /// **Reserved; checked by nothing.** This said "authority to call `sys_irq_unbind`" until 0.52, but **no such syscall exists** (`IrqBind`,
    /// `IrqWait` and `IrqAck` are all there are), so no funnel call reads this right and it is conferred on no one. It stays in the lattice
    /// (retiring a bit is an ABI change); the day an unbind syscall is written it names this right and the same change adds the check.
    /// `capability-topology` derives that no grant confers it.
    pub const IRQ_UNBIND: Self = CapRights(1 << 28);
    /// Authority to call `sys_irq_ack` on an `Interrupt` capability.
    pub const IRQ_ACK: Self = CapRights(1 << 29);

    // Lease binding (RFC-0.42-001 R1, closes the right half of E-091)
    /// Authority to call `sys_cap_bind_lease` — bit 30.
    ///
    /// `RFC-v0.7.4-003` specified this right at `1 << 25`; that bit now belongs to
    /// [`Self::REBOOT`], and moving `REBOOT` would be an ABI break, so the right lives
    /// at the first free bit above the IRQ rights. It is carried by a `LeaseAdmin`
    /// capability **alongside** `LEASE_CREATE`: binding needs both.
    ///
    /// **Deliberately in neither [`Self::ALL_NON_META`] nor [`Self::ALL_DEFINED`].**
    /// Widening an aggregate would hand a new authority to every holder of a blanket
    /// grant, which inverts the reason for adding a right. It is granted by name, at
    /// the `LeaseAdmin` grants in the kernel, and nowhere else.
    pub const LEASE_BIND: Self = CapRights(1 << 30);

    // Clock (RFC-0.42-002 R4, closes the authority half of E-106)
    /// Authority to call `sys_clock_now_ns` on a [`CapKind::Clock`] capability — bit 31.
    ///
    /// A monotone counter is a timing side channel: it is what a task needs to measure
    /// anything, including another task. So it is a right, and it is granted by name, at
    /// the one place that needs it, and **deliberately in neither [`Self::ALL_NON_META`]
    /// nor [`Self::ALL_DEFINED`]** — as [`Self::LEASE_BIND`] is, for the same reason: a
    /// blanket grant must not silently confer a new authority.
    pub const CLOCK_READ: Self = CapRights(1 << 31);

    // Lease revocation by a non-owner (RFC-0.46-003)
    /// Authority to revoke a lease **the caller does not own** -- bit 32.
    ///
    /// `sys_lease_revoke` requires the caller to own the lease it revokes (the kernel asks
    /// `lt.owner(id)`); a `LeaseAdmin` capability carrying this right is the one named exception.
    /// Every `LeaseAdmin` grant is `ObjectScope::Any` (the leases are created at runtime, so no spawn
    /// grant can name one), which made the scope bound unusable and left every holder able to revoke
    /// any lease; ownership is the only workable bound for a dynamically created lease.
    ///
    /// **Held by exactly one image, `neg-test`**, whose `ipc`-tier scenarios must wake a task that is
    /// blocked on its own leased capability -- an owner that is blocked cannot revoke, so only a
    /// non-owner can. That takes four unbounded `LeaseAdmin` holders (`sample-service`, `neg-test`,
    /// `cap-broker`, `init`) to one named test image and bounds the other three. A consistency
    /// subcheck counts the holders.
    ///
    /// **Deliberately in neither [`Self::ALL_NON_META`] nor [`Self::ALL_DEFINED`]**, as
    /// [`Self::LEASE_BIND`] and [`Self::CLOCK_READ`] are: a blanket grant must not confer it.
    pub const LEASE_REVOKE_ANY: Self = CapRights(1 << 32);

    /// Bit 9, which was `REVOKE` (E-214). In no right, and in neither [`Self::ALL_NON_META`] nor [`Self::ALL_DEFINED`].
    pub const RETIRED_REVOKE_BIT: u64 = 1 << 9;

    /// Bits 0..=25 but bit 9: every right below [`Self::CAP_INSTALL`]. **A mask, never a grant** (RFC-0.51-003): it is the lattice's non-meta
    /// bound -- `install.rs`'s envelope is `installer_rights & ALL_NON_META` -- and **no capability is granted it**. Until 0.51
    /// nineteen grants were ("use for ordinary service grants"), which conferred 26 rights on holders for which most were meaningless
    /// on their kind and seven (`READ`, `WRITE`, `EXECUTE`, `DROP`, `DMA_USE`, `BOOT_READ`, `REPLY`) were checked by nothing; every grant now
    /// names the rights it confers, and `capability-topology` fails one that names this or one of those seven. Formerly named `ALL`.
    ///
    /// **What it excludes, exactly** — the name says "non-meta" and only `CAP_INSTALL` (bit 26)
    /// is a meta-right, so read the list rather than the name: it also excludes
    /// [`Self::IRQ_BIND`], [`Self::IRQ_UNBIND`] and [`Self::IRQ_ACK`] (bits 27-29), which are
    /// ordinary rights granted **by name** at the two interrupt grants in `spawn.rs`, and
    /// [`Self::LEASE_BIND`] and [`Self::CLOCK_READ`] (bits 30-31), excluded deliberately as their
    /// own docs explain. A blanket `ALL_NON_META` grant therefore confers **none** of those five.
    ///
    /// *Corrected 2026-11-17, at RFC-0.45-002's review: this doc read "All rights EXCLUDING
    /// meta-rights (CAP_INSTALL, CAP_REVOKE)". **`CAP_REVOKE` is not a right** — that doc comment
    /// was its only occurrence in this file, and everywhere else in the tree `CAP_REVOKE` is
    /// cap-broker's protocol opcode, so a reader who went looking landed on a message tag. And the
    /// exclusion list was five rights short. The constant's value never changed; only this
    /// description of it was wrong. It matters now because RFC-0.45-002 made this mask the
    /// enforcement bound of the `sys_cap_install` envelope (`fjell_cap::install::check_install`),
    /// so this sentence is one a reader of that path relies on.*
    pub const ALL_NON_META: Self = CapRights(((1 << 26) - 1) & !Self::RETIRED_REVOKE_BIT);
    /// Backward-compatible alias for `ALL_NON_META`.
    #[deprecated(since = "0.7.1", note = "use ALL_NON_META or ALL_DEFINED explicitly")]
    pub const ALL: Self = Self::ALL_NON_META;
    /// All currently defined rights, including meta-rights CAP_INSTALL (bit 26)
    /// and the IRQ rights (bits 27-29, RFC-0.25-001), **except `LEASE_BIND`**
    /// (bit 30, RFC-0.42-001) **and `CLOCK_READ`** (bit 31, RFC-0.42-002), **and `LEASE_REVOKE_ANY`** (bit 32): those
    /// rights are granted by name only, so a blanket grant never carries them.
    /// Use only for cap-broker and trust-provider admin paths.
    pub const ALL_DEFINED: Self = CapRights(((1 << 30) - 1) & !Self::RETIRED_REVOKE_BIT);
    /// No rights.
    pub const NONE: Self = CapRights(0);

    /// **Every right, by the name it is written with**, and the bit it is. The one list that a program which reads a *name* -- the capability
    /// manifest's lint -- asks (RFC-0.57-012 D7, E-211), so that no second list of names is kept anywhere. Bit 9 is not here: it was `REVOKE`,
    /// and is retired ([`Self::RETIRED_REVOKE_BIT`]). **A right that is not in this list is refused by the lint, and a test
    /// (`every_right_that_the_file_defines_has_a_name`) reads this file and fails for a `pub const X: Self = CapRights(1 << n)` that is not.**
    pub const NAMED: &'static [(&'static str, CapRights)] = &[
        ("READ", Self::READ),
        ("WRITE", Self::WRITE),
        ("EXECUTE", Self::EXECUTE),
        ("SEND", Self::SEND),
        ("RECV", Self::RECV),
        ("CALL", Self::CALL),
        ("REPLY", Self::REPLY),
        ("COPY", Self::COPY),
        ("MINT", Self::MINT),
        ("INSPECT", Self::INSPECT),
        ("DROP", Self::DROP),
        ("TASK_CREATE", Self::TASK_CREATE),
        ("TASK_START", Self::TASK_START),
        ("TASK_STATUS", Self::TASK_STATUS),
        ("TASK_KILL", Self::TASK_KILL),
        ("LEASE_CREATE", Self::LEASE_CREATE),
        ("LEASE_REVOKE", Self::LEASE_REVOKE),
        ("LEASE_INSPECT", Self::LEASE_INSPECT),
        ("MMIO_MAP", Self::MMIO_MAP),
        ("DMA_ALLOC", Self::DMA_ALLOC),
        ("DMA_USE", Self::DMA_USE),
        ("DMA_REVOKE", Self::DMA_REVOKE),
        ("AUDIT_DRAIN", Self::AUDIT_DRAIN),
        ("BOOT_READ", Self::BOOT_READ),
        ("REBOOT", Self::REBOOT),
        ("CAP_INSTALL", Self::CAP_INSTALL),
        ("IRQ_BIND", Self::IRQ_BIND),
        ("IRQ_UNBIND", Self::IRQ_UNBIND),
        ("IRQ_ACK", Self::IRQ_ACK),
        ("LEASE_BIND", Self::LEASE_BIND),
        ("CLOCK_READ", Self::CLOCK_READ),
        ("LEASE_REVOKE_ANY", Self::LEASE_REVOKE_ANY),
    ];

    /// The right that is written `name`, or `None` for a name that is not one (the names of [`Self::NAMED`], spelled exactly).
    pub fn from_name(name: &str) -> Option<Self> {
        Self::NAMED
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, r)| *r)
    }

    /// `proxy-text`'s demonstration capability (CSpace slot 2, installed by
    /// `spawn.rs`): `SEND | REPLY | INSPECT`, deliberately narrow — no
    /// `MMIO_MAP`, no `DMA_*`, no `TASK_*`. The **single** declaration of
    /// this bit pattern: `spawn.rs`'s install and `fjell-semantic-stream`'s
    /// `DISPATCH_ACTION` policy (RFC-0.34-004 §A) both read this constant,
    /// so what the kernel grants and what the stream checks against cannot
    /// drift apart independently — editing it changes both in the same
    /// commit, by construction, rather than requiring two hand-kept values
    /// to be kept in sync.
    pub const PROXY_TEXT_DEMO: Self = CapRights(Self::SEND.0 | Self::REPLY.0 | Self::INSPECT.0);

    /// Returns `true` if `self` contains all bits in `required`.
    #[inline]
    pub fn contains(self, required: CapRights) -> bool {
        self.0 & required.0 == required.0
    }

    /// Returns `true` if `self` rights are a subset of `parent` rights.
    ///
    /// Enforces invariant CAP-A: used by `cap_mint` and `require_cap`.
    #[inline]
    pub fn is_subset_of(self, parent: CapRights) -> bool {
        self.0 & !parent.0 == 0
    }
}

impl core::ops::BitOr for CapRights {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        CapRights(self.0 | rhs.0)
    }
}

impl core::ops::BitAnd for CapRights {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        CapRights(self.0 & rhs.0)
    }
}

impl core::ops::BitOrAssign for CapRights {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

// ── CapKind ───────────────────────────────────────────────────────────────────

/// Declares [`CapKind`] and the one list that [`CapKind::from_u8`] reads, from the
/// same text: the number of each kind is written once, beside its name.
macro_rules! capability_kinds {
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

        /// Every kind, in the order written above. Private: `CapKind::ALL` shows it.
        const ALL_KINDS: &[$name] = &[ $( $name::$variant, )* ];
    };
}

capability_kinds! {
    /// Discriminant for the kind of kernel object a capability references
    /// (RFC 031 §2.2).
    ///
    /// Every authority-bearing syscall specifies a required `CapKind`.
    /// A capability of the wrong kind is rejected before rights are checked.
    ///
    /// **The number of each kind is written here, beside its name, once.** It is the
    /// number the kernel answers `cap_inspect` with and the one [`CapKind::from_u8`]
    /// reads back; `from_u8` is made from this same list by the macro, so a kind
    /// cannot be missing from it, and two kinds with one number do not compile.
    /// 22 to 25 were the four names of 0.1 that were kept "for a transition"
    /// (`DmaAlloc`, `AddressSpace`, `Frame`, `Task`); no capability had one of them,
    /// and those numbers stay free (a test holds them so).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[repr(u8)]
    pub enum CapKind {
        // ── M3 (microkernel core) ───────────────────────────────────────────────
        /// An IPC synchronous rendezvous endpoint.
        Endpoint = 0,
        /// An implicit one-shot reply edge installed by `ipc_call`.
        Reply = 1,
        /// Authority to call `task_start`, `task_status`, `task_kill`.
        TaskControl = 2,
        /// Authority to call `task_spawn`.
        TaskCreate = 3,
        /// Authority to call `task_status` read-only.
        TaskInspect = 4,
        /// Authority to call `lease_create`, `lease_revoke`, `lease_inspect`.
        LeaseAdmin = 5,

        // ── M6 (devices) ───────────────────────────────────────────────────────
        /// A bounded MMIO physical region (RFC 031 + RFC 035).
        MmioRegion = 6,
        /// A per-task DMA physical region (RFC 031 + RFC 036).
        DmaRegion = 7,

        // ── M4 (audit) ─────────────────────────────────────────────────────────
        /// Authority to call `audit_drain` (RFC 031 + RFC 039).
        AuditDrain = 8,

        // ── M8 (evidence) ──────────────────────────────────────────────────────
        /// Reserved: no syscall takes it and nothing is granted it.
        BootEvidence = 9,
        /// Authority to call `reboot`.
        Reboot = 10,
        /// RFC 056: authority to install caps into other tasks' CSpaces.
        /// Held with `CAP_INSTALL` by cap-broker alone (RFC-0.45-002).
        CapInstall = 11,
        /// Authority over the persistent state store namespace.
        PersistentStore = 12,
        /// Authority over boot-control operations.
        BootControl = 13,
        /// Authority over upgrade transactions.
        UpgradeTransaction = 14,
        /// Authority to perform rootfs / bundle verification.
        Verification = 15,
        /// Read-only access to the immutable rootfs namespace.
        RootfsRead = 16,
        /// Authority to create a system snapshot.
        SnapshotCreate = 17,
        /// Authority to read existing snapshots.
        SnapshotRead = 18,

        // ── v0.4 (networking) ──────────────────────────────────────────────────
        /// A hardware interrupt line bound to a driver task (RFC v0.4-001).
        /// Grants `IRQ_BIND | IRQ_ACK` (`IRQ_UNBIND` is reserved and conferred on no one).
        Interrupt = 19,
        /// A network device owned by `driver-virtio-net` (RFC v0.4-001).
        /// No right of its own exists for it: nothing checks a `NetDevice` capability today.
        NetDevice = 20,

        // ── v0.42 (time) ───────────────────────────────────────────────────────
        /// Authority to read the monotone clock (RFC-0.42-002). Carries `CLOCK_READ`.
        /// Its own kind, as `Reboot` and `AuditDrain` are: the object is "the clock",
        /// and no other kind's capability can be mistaken for it.
        Clock = 21,
    }
}

// ── ObjectScope ───────────────────────────────────────────────────────────────

/// Object-level scope that bounds what a capability can act on
/// (RFC 031 §2.3).
///
/// Every variant is checked the same way, by [`ObjectScope::is_satisfied_by`]:
/// `Any` accepts everything, and any other scope accepts only an equal one.
/// No variant's check is a no-op (the RFC this said it waited for never came; none is needed).
/// The variants nothing uses today are `StoreNamespace` and `BootSlot`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectScope {
    /// No scope restriction — capability acts on any object of its kind.
    Any,
    /// Scoped to a specific object by raw id.
    Object(u32),
    /// Scoped to a specific task.
    Task(TaskId),
    /// Scoped to a specific IPC endpoint.
    Endpoint(u32),
    /// Scoped to a specific lease.
    Lease(LeaseId),
    /// Scoped to a specific MMIO region (RFC 035).
    MmioRegion(u32),
    /// Scoped to a specific DMA region (RFC 036).
    DmaRegion(u32),
    /// Scoped to a persistent-store namespace.
    StoreNamespace(u32),
    /// Scoped to a specific boot slot.
    BootSlot(u8),
}

impl ObjectScope {
    /// Returns `true` if this scope is compatible with the requested scope.
    ///
    /// `self` is the scope stored in the capability; `requested` is the
    /// scope asserted by the caller.
    ///
    /// Rules (RFC 031 §2.3):
    /// - `Any` is compatible with everything (no restriction).
    /// - Two identical scopes are compatible.
    /// - Any other combination is a scope mismatch.
    pub fn is_satisfied_by(&self, requested: &ObjectScope) -> bool {
        match self {
            ObjectScope::Any => true,
            other => other == requested,
        }
    }
}

impl CapKind {
    /// Every kind, by its number (the order of [`CapKind`] is the order of its numbers).
    pub const ALL: &'static [CapKind] = ALL_KINDS;

    /// The name that a kind is written with, in a capability manifest and in a page (RFC-0.57-012 D7, E-211).
    ///
    /// **A `match` with no catch-all arm**: a new kind does not compile until it has a name, and the manifest's lint asks this function, so
    /// it cannot refuse a kind that a service can hold (it refused `Clock`).
    pub const fn name(self) -> &'static str {
        match self {
            CapKind::Endpoint => "Endpoint",
            CapKind::Reply => "Reply",
            CapKind::TaskControl => "TaskControl",
            CapKind::TaskCreate => "TaskCreate",
            CapKind::TaskInspect => "TaskInspect",
            CapKind::LeaseAdmin => "LeaseAdmin",
            CapKind::MmioRegion => "MmioRegion",
            CapKind::DmaRegion => "DmaRegion",
            CapKind::AuditDrain => "AuditDrain",
            CapKind::BootEvidence => "BootEvidence",
            CapKind::Reboot => "Reboot",
            CapKind::CapInstall => "CapInstall",
            CapKind::PersistentStore => "PersistentStore",
            CapKind::BootControl => "BootControl",
            CapKind::UpgradeTransaction => "UpgradeTransaction",
            CapKind::Verification => "Verification",
            CapKind::RootfsRead => "RootfsRead",
            CapKind::SnapshotCreate => "SnapshotCreate",
            CapKind::SnapshotRead => "SnapshotRead",
            CapKind::Interrupt => "Interrupt",
            CapKind::NetDevice => "NetDevice",
            CapKind::Clock => "Clock",
        }
    }

    /// The kind that is written `name`, or `None` (the spelling of [`CapKind::name`], exactly).
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.name() == name)
    }

    /// Convert a raw u8 discriminant to a `CapKind`.
    ///
    /// Returns `None` for a number that is not a kind (RFC-v0.7.4-003, closes C-RB-04):
    /// an unknown number is never taken for one, least of all for a usable `Endpoint`.
    /// Made from the same list as the enum (E-216), so it reads back exactly the number
    /// that `kind as u8` writes, and the kernel answers `cap_inspect` with.
    pub fn from_u8(v: u8) -> Option<Self> {
        let mut i = 0;
        while i < ALL_KINDS.len() {
            if ALL_KINDS[i] as u8 == v {
                return Some(ALL_KINDS[i]);
            }
            i += 1;
        }
        None
    }
}

// ── CapState ──────────────────────────────────────────────────────────────────

/// Lifecycle state of a capability object (RFC 031 §2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapState {
    /// The capability is present and usable.
    Active,
    /// The capability has been explicitly dropped (slot pending reuse).
    Dropped,
    /// The capability's lease has been revoked (lazy invalidation).
    ///
    /// Note: in v0.2, revocation is detected lazily via epoch mismatch in
    /// `require_cap()` rather than eagerly setting this field.  This field
    /// is reserved for future eager-revoke support.
    Revoked,
}

// ── CapError ──────────────────────────────────────────────────────────────────

/// Errors returned by `require_cap()` and the capability management functions
/// (RFC 031 §2.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapError {
    // ── lookup / generation errors ──────────────────────────────────────────
    /// Handle index is out of range or is the null handle.
    InvalidHandle,
    /// The handle's generation does not match the slot's current generation.
    GenerationMismatch,
    /// The slot is empty (no capability installed).
    EmptySlot,
    /// The capability has been explicitly dropped.
    Dropped,
    /// The capability has been revoked.
    Revoked,
    // ── enforcement errors ──────────────────────────────────────────────────
    /// The capability's kind does not match the expected kind.
    WrongKind,
    /// The capability does not carry a required right.
    MissingRight,
    /// The capability's scope does not match the required scope.
    ScopeMismatch,
    // ── lease errors ────────────────────────────────────────────────────────
    /// The capability's lease epoch does not match the current epoch.
    LeaseRevoked,
    /// The capability's lease has expired (e.g. time-bounded lease).
    LeaseExpired,
    /// The `LeaseId` generation does not match (stale lease handle).
    LeaseGenerationMismatch,
    // ── other ───────────────────────────────────────────────────────────────
    /// Internal kernel error (should not occur in correct code).
    Internal,
}

impl CapError {
    /// Map to the stable `SysError` code visible at the syscall ABI boundary
    /// (RFC 031 §2.7 error mapping table).
    pub fn to_sys_error(self) -> fjell_abi::error::SysError {
        use fjell_abi::error::SysError;
        match self {
            CapError::InvalidHandle => SysError::InvalidCap,
            CapError::GenerationMismatch => SysError::GenerationMismatch,
            CapError::EmptySlot => SysError::SlotEmpty,
            CapError::Dropped => SysError::InvalidCap,
            CapError::Revoked => SysError::InvalidCap,
            CapError::WrongKind => SysError::WrongType,
            CapError::MissingRight => SysError::PermissionDenied,
            CapError::ScopeMismatch => SysError::PermissionDenied,
            CapError::LeaseRevoked => SysError::LeaseRevoked,
            CapError::LeaseExpired => SysError::LeaseExpired,
            CapError::LeaseGenerationMismatch => SysError::InvalidCap,
            CapError::Internal => SysError::InternalError,
        }
    }
}

// ── Conversions ───────────────────────────────────────────────────────────────

impl From<CapError> for fjell_abi::error::SysError {
    /// Map `CapError` to the stable `SysError` ABI code.
    ///
    /// Used in kernel syscall handlers that return `SysError` and internally
    /// call `require_cap()` / `check_lease()` which now return `CapError`.
    fn from(e: CapError) -> Self {
        e.to_sys_error()
    }
}

#[cfg(test)]
mod rfc_v074_003_tests {
    use super::{CapKind, CapRights};

    // CapRights naming
    // RFC-0.46-003: `LEASE_REVOKE_ANY` is bit 32 and in no aggregate.
    #[test]
    fn lease_revoke_any_is_bit_32_and_in_no_aggregate() {
        assert_eq!(CapRights::LEASE_REVOKE_ANY.0, 1 << 32);
        assert!(!CapRights::ALL_NON_META.contains(CapRights::LEASE_REVOKE_ANY));
        assert!(!CapRights::ALL_DEFINED.contains(CapRights::LEASE_REVOKE_ANY));
        for other in [
            CapRights::LEASE_BIND,
            CapRights::CLOCK_READ,
            CapRights::CAP_INSTALL,
            CapRights::LEASE_REVOKE,
        ] {
            assert_eq!(other.0 & CapRights::LEASE_REVOKE_ANY.0, 0);
        }
    }

    #[test]
    fn all_non_meta_excludes_cap_install() {
        assert!(!CapRights::ALL_NON_META.contains(CapRights::CAP_INSTALL));
    }

    #[test]
    fn all_defined_includes_cap_install() {
        assert!(CapRights::ALL_DEFINED.contains(CapRights::CAP_INSTALL));
    }

    #[test]
    fn all_non_meta_is_subset_of_all_defined() {
        assert!(CapRights::ALL_NON_META.is_subset_of(CapRights::ALL_DEFINED));
    }

    // RFC-0.42-001 R1: `LEASE_BIND` is bit 30, not the `1 << 25` the done RFC named
    // (that bit is `REBOOT`'s, and moving it is an ABI break).
    #[test]
    fn lease_bind_is_bit_30_and_leaves_reboot_alone() {
        assert_eq!(CapRights::LEASE_BIND.0, 1 << 30);
        assert_eq!(CapRights::REBOOT.0, 1 << 25);
        assert_eq!(CapRights::LEASE_BIND.0 & CapRights::REBOOT.0, 0);
    }

    // The right is granted by name: a blanket grant never carries it. If an
    // aggregate were widened to include it, every holder of that grant would
    // gain the authority to bind leases, which is what the right exists to ration.
    #[test]
    fn no_aggregate_carries_lease_bind() {
        assert!(!CapRights::ALL_NON_META.contains(CapRights::LEASE_BIND));
        assert!(!CapRights::ALL_DEFINED.contains(CapRights::LEASE_BIND));
    }

    // NEG:CAP_INSTALL:UNKNOWN_KIND_REJECTED (format-level)
    #[test]
    fn from_u8_unknown_returns_none_not_endpoint() {
        // Old behaviour returned Some(Endpoint) for unknown values; now None.
        assert_eq!(CapKind::from_u8(0xFE), None);
        assert_eq!(CapKind::from_u8(0xFF), None);
        assert_eq!(CapKind::from_u8(0x80), None);
        // Known values still work
        assert_eq!(CapKind::from_u8(0), Some(CapKind::Endpoint));
        assert_eq!(CapKind::from_u8(6), Some(CapKind::MmioRegion));
        assert_eq!(CapKind::from_u8(11), Some(CapKind::CapInstall));
    }

    #[test]
    fn cap_install_right_is_bit_26() {
        assert_eq!(CapRights::CAP_INSTALL.0, 1 << 26);
    }
}

#[cfg(test)]
mod rfc_0_57_012_d7_names_tests {
    extern crate std;
    use super::{CapKind, CapRights};
    use std::format;
    use std::string::{String, ToString};
    use std::vec::Vec;

    /// Every kind has a name, it reads back to the same kind, and the name is the one the type is written with (`{:?}`), so a name that is
    /// mistyped in `CapKind::name` is found. No two kinds have one name.
    #[test]
    fn every_kind_has_its_own_name_and_reads_back() {
        let mut seen = std::collections::BTreeSet::new();
        for &k in CapKind::ALL {
            assert_eq!(
                k.name(),
                format!("{k:?}"),
                "the name of {k:?} is not its spelling"
            );
            assert_eq!(CapKind::from_name(k.name()), Some(k));
            assert!(seen.insert(k.name()), "two kinds are called {}", k.name());
        }
        assert_eq!(CapKind::from_name("Clock"), Some(CapKind::Clock));
        assert_eq!(
            CapKind::from_name("clock"),
            None,
            "a name is spelled exactly"
        );
        assert_eq!(CapKind::from_name("Nothing"), None);
    }

    /// **Rights are bits, and no compiler counts them**: this test reads the file that defines them, takes every
    /// `pub const NAME: Self = CapRights(1 << n);`, and requires that `CapRights::NAMED` holds exactly that name at exactly that bit --
    /// and that every bit from 0 to the highest one is either named or the retired bit 9. A right added without a name fails here, and
    /// so does a name that is on the wrong bit, or one for a right that is not defined.
    #[test]
    fn every_right_that_the_file_defines_has_a_name() {
        let src = include_str!("rights.rs");
        let mut defined: Vec<(String, u32)> = Vec::new();
        for line in src.lines() {
            let l = line.trim();
            let Some(rest) = l.strip_prefix("pub const ") else {
                continue;
            };
            let Some((name, tail)) = rest.split_once(": Self = CapRights(1 << ") else {
                continue;
            };
            let Some(bit) = tail.strip_suffix(");") else {
                continue;
            };
            defined.push((name.to_string(), bit.parse().expect("a bit number")));
        }
        assert!(
            defined.len() >= 30,
            "the scan found {} rights: it reads the wrong lines",
            defined.len()
        );
        for (name, bit) in &defined {
            let r = CapRights::from_name(name).unwrap_or_else(|| {
                panic!("the right {name} (bit {bit}) has no name in CapRights::NAMED")
            });
            assert_eq!(
                r.0,
                1u64 << bit,
                "CapRights::NAMED has {name} on another bit"
            );
        }
        assert_eq!(
            CapRights::NAMED.len(),
            defined.len(),
            "CapRights::NAMED names something that is not defined, or one twice"
        );
        let top = defined.iter().map(|(_, b)| *b).max().unwrap();
        for bit in 0..=top {
            let named = CapRights::NAMED.iter().any(|(_, r)| r.0 == 1u64 << bit);
            let retired = 1u64 << bit == CapRights::RETIRED_REVOKE_BIT;
            assert!(
                named != retired,
                "bit {bit}: a bit is named, or is the retired one, and not both and not neither"
            );
        }
        assert_eq!(
            CapRights::from_name("NET_SEND"),
            None,
            "no such right exists"
        );
    }
}

#[cfg(test)]
mod rfc_v074_003_cap_bind_tests {
    use super::CapRights;

    // NEG:LEASE:BIND_WITHOUT_LEASE_ADMIN_REJECTED — format-level
    #[test]
    fn lease_create_right_is_bit_16() {
        assert_eq!(CapRights::LEASE_CREATE.0, 1 << 16);
    }
}

#[cfg(test)]
mod rfc_0_42_002_clock_tests {
    use super::{CapKind, CapRights};

    #[test]
    fn clock_read_is_bit_31_and_beside_lease_bind() {
        assert_eq!(CapRights::CLOCK_READ.0, 1 << 31);
        assert_ne!(CapRights::CLOCK_READ, CapRights::LEASE_BIND);
    }

    /// The point of granting by name: no aggregate carries it.
    #[test]
    fn no_aggregate_carries_clock_read() {
        assert!(!CapRights::ALL_NON_META.contains(CapRights::CLOCK_READ));
        assert!(!CapRights::ALL_DEFINED.contains(CapRights::CLOCK_READ));
    }

    #[test]
    fn clock_kind_round_trips_and_is_new() {
        assert_eq!(CapKind::from_u8(21), Some(CapKind::Clock));
        assert_eq!(CapKind::from_u8(22), None);
    }
}

/// E-216: a kind has one number, written once, and what `cap_inspect` answers is what
/// `from_u8` reads back.
#[cfg(test)]
mod e216_one_number_per_kind_tests {
    use super::CapKind;

    /// The numbers the kernel answers `cap_inspect` with, written out. They are the
    /// order of the enum before the numbers were written beside the names, and **they
    /// are what a program already built is told**, so they do not change. This list is
    /// the one place a number is written a second time, and it is a test, not a table
    /// that anything reads: exchanging two numbers in the enum fails here.
    const ANSWERED: &[(CapKind, u8)] = &[
        (CapKind::Endpoint, 0),
        (CapKind::Reply, 1),
        (CapKind::TaskControl, 2),
        (CapKind::TaskCreate, 3),
        (CapKind::TaskInspect, 4),
        (CapKind::LeaseAdmin, 5),
        (CapKind::MmioRegion, 6),
        (CapKind::DmaRegion, 7),
        (CapKind::AuditDrain, 8),
        (CapKind::BootEvidence, 9),
        (CapKind::Reboot, 10),
        (CapKind::CapInstall, 11),
        (CapKind::PersistentStore, 12),
        (CapKind::BootControl, 13),
        (CapKind::UpgradeTransaction, 14),
        (CapKind::Verification, 15),
        (CapKind::RootfsRead, 16),
        (CapKind::SnapshotCreate, 17),
        (CapKind::SnapshotRead, 18),
        (CapKind::Interrupt, 19),
        (CapKind::NetDevice, 20),
        (CapKind::Clock, 21),
    ];

    #[test]
    fn every_kind_reads_back_as_itself() {
        assert!(!CapKind::ALL.is_empty());
        for &k in CapKind::ALL {
            assert_eq!(CapKind::from_u8(k as u8), Some(k), "{k:?} = {}", k as u8);
        }
    }

    #[test]
    fn the_numbers_are_the_ones_the_kernel_answers() {
        assert_eq!(
            CapKind::ALL.len(),
            ANSWERED.len(),
            "a kind was added or removed: write its number in ANSWERED too, on purpose"
        );
        for (&k, &(named, n)) in CapKind::ALL.iter().zip(ANSWERED) {
            assert_eq!(k, named, "ALL and ANSWERED differ in order");
            assert_eq!(k as u8, n, "{k:?}");
        }
    }

    /// No two kinds share a number. (The enum would not compile with two equal
    /// discriminants; this also holds the list `from_u8` reads.)
    #[test]
    fn no_two_kinds_share_a_number() {
        for (i, a) in CapKind::ALL.iter().enumerate() {
            for b in &CapKind::ALL[i + 1..] {
                assert_ne!(*a as u8, *b as u8, "{a:?} and {b:?}");
            }
        }
    }

    /// 22 to 25 were `DmaAlloc`, `AddressSpace`, `Frame` and `Task`, kept "for a
    /// transition" and given to no capability. They stay free, and so does every other
    /// number past the last kind: nothing but a new kind gets one.
    #[test]
    fn the_retired_numbers_stay_retired() {
        for n in 22u8..=255 {
            assert_eq!(CapKind::from_u8(n), None, "{n}");
        }
    }
}

/// E-214: the right `REVOKE` is gone, and its bit is in no aggregate.
#[cfg(test)]
mod e214_retired_right_tests {
    use super::CapRights;

    #[test]
    fn the_retired_bit_is_in_no_aggregate() {
        assert_eq!(CapRights::RETIRED_REVOKE_BIT, 1 << 9);
        assert_eq!(CapRights::ALL_NON_META.0 & CapRights::RETIRED_REVOKE_BIT, 0);
        assert_eq!(CapRights::ALL_DEFINED.0 & CapRights::RETIRED_REVOKE_BIT, 0);
        // the neighbours are untouched
        assert_eq!(CapRights::MINT.0, 1 << 8);
        assert_eq!(CapRights::INSPECT.0, 1 << 10);
        assert!(CapRights::ALL_NON_META.contains(CapRights::MINT));
        assert!(CapRights::ALL_NON_META.contains(CapRights::INSPECT));
    }
}
