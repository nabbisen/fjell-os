//! A single capability and its containing CSpace slot (RFC 031 §2.4, RFC 032 §2.1).

use super::handle::CapHandle;
use super::rights::{CapKind, CapRights, CapState, ObjectScope};
use fjell_abi::lease::{LeaseEpoch, LeaseId};

// ── Lease binding ─────────────────────────────────────────────────────────────

/// Lease binding attached to a delegated capability (RFC 006 / RFC 033).
///
/// When the owning lease is revoked, `check_lease()` returns `Err(LeaseRevoked)`
/// because the lease table's current epoch no longer matches `epoch_at_issue`.
///
/// **A boot-time capability is bound too (RFC-0.48-001).** The grant *literals* still say `lease: None` -- they are
/// written before the task exists -- but `spawn()` creates a *boot lease* for each task it creates and binds **every**
/// capability the task holds to it in one pass, so revoking that lease (the spawner may; the lease also ends with its
/// subject) makes every funnel-checked use answer `LeaseRevoked`. Until 0.48 this line read *"Bootstrap capabilities carry
/// `lease: None`"* and was true: a boot grant passed the funnel's lease step for ever and nothing could take it back
/// (E-093). The exceptions are named, with reasons, and held by the `bootstrap-leases` subcheck: `init`, which creates the
/// leases, and slot 0 of two fixtures whose job is to bind capabilities themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeaseBinding {
    pub lease_id: LeaseId,
    pub epoch_at_issue: LeaseEpoch,
}

// ── Capability ────────────────────────────────────────────────────────────────

/// A single capability stored in a `CapSlot` (RFC 031 §2.4).
///
/// # No derivation tree
/// A capability does not record what it was derived from. It did, until 0.57 (E-214): a
/// `parent` slot index, which `cap_revoke` walked, and which the broker's grants never had
/// and `cap_copy` cleared. Authority ends when its holder drops it (`cap_drop`) and when the
/// lease it hangs on is revoked (`lease_revoke`). *Where a capability came from* is in the
/// audit trail, which records each copy and each narrowing with its source and its target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capability {
    pub kind: CapKind,
    pub state: CapState,
    /// Index of the kernel object this capability refers to.
    pub object_id: u32,
    pub rights: CapRights,
    /// Immutable badge — set at `cap_mint` time.
    pub badge: u64,
    /// Object scope that limits the target of operations (RFC 031 §2.3).
    pub scope: ObjectScope,
    /// Optional lease binding (RFC 006 / RFC 033).
    /// `None` in a grant literal; `spawn()` binds every capability a task holds to its boot lease (see [`LeaseBinding`]).
    pub lease: Option<LeaseBinding>,
}

impl Capability {
    /// Validate the lease binding against the given `checker`.
    ///
    /// Returns `Ok(())` for unbound caps or when the lease is still active.
    /// Returns `Err(CapError::LeaseRevoked)` on epoch mismatch or revoked state.
    pub fn check_lease(&self, checker: &dyn LeaseChecker) -> Result<(), super::rights::CapError> {
        if let Some(lb) = self.lease {
            checker.check_active(lb.lease_id, lb.epoch_at_issue)?;
        }
        Ok(())
    }

    /// Derive a new capability from `self` with attenuated rights and optional badge.
    ///
    /// Enforces invariant CAP-A: `new_rights ⊆ self.rights`.
    /// Enforces scope narrowing: child scope must be `Any` (inherits the source's scope)
    /// or equal to it — widening is rejected.
    ///
    /// Returns `Err(())` on rights amplification.
    pub fn derive(
        &self,
        new_rights: CapRights,
        new_badge: u64,
        new_scope: ObjectScope,
    ) -> Result<Capability, ()> {
        if !new_rights.is_subset_of(self.rights) {
            return Err(());
        }
        // Scope narrowing: child may be `Any` (inherits) or equal to its source's;
        // it may not be *broader* than that.
        let effective_scope = match new_scope {
            ObjectScope::Any => self.scope, // inherit the source's scope
            s if s == self.scope => s,      // same scope is fine
            _ => return Err(()),            // would widen: reject
        };
        Ok(Capability {
            kind: self.kind,
            state: CapState::Active,
            object_id: self.object_id,
            rights: new_rights,
            badge: new_badge,
            scope: effective_scope,
            lease: self.lease, // derived cap inherits the lease binding
        })
    }
}

// ── CapSlotState ──────────────────────────────────────────────────────────────

/// Lifecycle state of a CSpace slot (RFC 032 §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CapSlotState {
    /// The slot holds no capability and is available for allocation.
    #[default]
    Empty,
    /// The slot holds an active capability.
    Active,
    /// The slot was explicitly dropped via `cap_drop`; reserved for
    /// deferred-cleanup pathways.  At v0.2.0, `cap_drop` immediately
    /// transitions to `Empty` rather than lingering in this state.
    Dropped,
}

// ── CapSlot ───────────────────────────────────────────────────────────────────

/// One slot in a CSpace (RFC 031 §2.4, RFC 032 §2.1).
///
/// # Generation counter
/// The generation is bumped on every `clear()`.  An old `CapHandle` whose
/// generation does not match the current slot generation is rejected.
/// Invariant CAP-C.
#[derive(Clone, Copy, Debug)]
pub struct CapSlot {
    pub generation: u16,
    pub state: CapSlotState,
    pub cap: Option<Capability>,
}

impl Default for CapSlot {
    fn default() -> Self {
        Self::empty()
    }
}

impl CapSlot {
    pub const fn empty() -> Self {
        CapSlot {
            generation: 0,
            state: CapSlotState::Empty,
            cap: None,
        }
    }

    /// Is this slot occupied by a live capability?
    pub fn is_occupied(&self) -> bool {
        self.state == CapSlotState::Active && self.cap.is_some()
    }

    /// Install a capability into this slot.
    ///
    /// Returns the `CapHandle` for the installed slot.
    /// Fails if the slot is currently occupied.
    pub fn install(&mut self, slot_idx: u16, cap: Capability) -> Result<CapHandle, ()> {
        if self.state == CapSlotState::Active {
            return Err(());
        }
        self.cap = Some(cap);
        self.state = CapSlotState::Active;
        Ok(CapHandle::new(slot_idx, self.generation))
    }

    /// Clear the slot, bumping the generation.  Used by `cap_delete` and `cap_drop`.
    ///
    /// Transitions: Active → Empty, generation++.
    pub fn clear(&mut self) {
        self.cap = None;
        self.state = CapSlotState::Empty;
        self.generation = self.generation.wrapping_add(1);
    }
}

// ── LeaseChecker trait ────────────────────────────────────────────────────────

/// Abstraction over the kernel lease table for capability validation.
///
/// The kernel passes a `&dyn LeaseChecker` (or a concrete `LeaseTable` ref) to
/// `require_cap()` so the pure-logic `fjell-cap` crate can remain arch-free.
pub trait LeaseChecker {
    /// Return `Ok(())` if the lease identified by `id` is still active with
    /// epoch `epoch_issued`, otherwise `Err(CapError::LeaseRevoked)`.
    fn check_active(
        &self,
        id: LeaseId,
        epoch_issued: LeaseEpoch,
    ) -> Result<(), super::rights::CapError>;
}

/// A no-op `LeaseChecker` that always succeeds.
///
/// Used in unit tests, and where a capability has no lease bound.
pub struct NoLease;

impl LeaseChecker for NoLease {
    fn check_active(
        &self,
        _id: LeaseId,
        _epoch: LeaseEpoch,
    ) -> Result<(), super::rights::CapError> {
        Ok(())
    }
}

/// A `LeaseChecker` that always rejects (simulates a revoked lease).
///
/// Used in unit tests for RFC 031 §2.12 negative cases.
pub struct AlwaysRevoked;

impl LeaseChecker for AlwaysRevoked {
    fn check_active(
        &self,
        _id: LeaseId,
        _epoch: LeaseEpoch,
    ) -> Result<(), super::rights::CapError> {
        Err(super::rights::CapError::LeaseRevoked)
    }
}

/// Module alias for backward compatibility with code that imports `lease::LeaseRef`.
pub mod lease {
    pub type LeaseRef<'a> = dyn super::LeaseChecker + 'a;
}
