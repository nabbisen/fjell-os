//! Per-task fixed-capacity capability space (CSpace).
//!
//! # Invariants
//! - CAP-A: derived capability rights ⊆ source rights  (enforced in `mint`)
//! - CAP-B: a capability records nothing of what it was derived from -- there is no
//!           derivation tree, so there is no cycle to have (E-214, RFC-0.57-012 D10).
//!           Authority ends when its holder drops it, and when its lease is revoked.
//! - CAP-C: stale handles (wrong generation) are rejected by `slot_by_handle`

use super::handle::CapHandle;
use super::rights::{CapError, CapKind, CapRights, CapState, ObjectScope};
use super::slot::{CapSlot, CapSlotState, Capability};
use fjell_abi::error::SysError;

/// Maximum number of capability slots per task.
pub const CSPACE_SLOTS: usize = 64;

/// Per-task capability table.
pub struct CSpace {
    slots: [CapSlot; CSPACE_SLOTS],
    /// Grants refused since the last [`CSpace::finish_grants`] (RFC-0.49-001 R2). A grant that cannot be
    /// installed is **recorded**, never lost: see [`CSpace::grant`].
    grant_failures: u8,
    /// The slot of the first refused grant, for the message. Meaningful only while `grant_failures > 0`.
    first_failed_slot: u8,
    /// Grants installed since the last [`CSpace::finish_grants`]; compared with the occupied-slot count there.
    grants_installed: u8,
}

/// Why a grant section did not end clean ([`CSpace::finish_grants`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrantError {
    /// `n` grants were refused (the slot was already `Active`, or out of range); the first was into `first_slot`.
    Refused { first_slot: usize, n: usize },
    /// Every grant installed, but the CSpace holds **more capabilities than were granted**: something was already in it.
    /// On a reused CSpace that is the previous occupant's authority, which nothing in the new image asked for.
    Leftover { occupied: usize, granted: usize },
}

impl CSpace {
    pub const fn new() -> Self {
        CSpace {
            slots: [CapSlot::empty(); CSPACE_SLOTS],
            grant_failures: 0,
            first_failed_slot: 0,
            grants_installed: 0,
        }
    }

    /// Install a **boot grant** into `slot` and, if it cannot be installed, **remember that it could not** (RFC-0.49-001).
    ///
    /// This replaces the `let _ = cs.install_raw(..)` form the kernel's 55 grant sites used. `install_raw` refuses a slot
    /// that is already `Active`, and a discarded refusal is invisible on a fresh CSpace only because nothing has ever
    /// collided; **in a reused CSpace the refusal is the whole story** -- the new task would hold the previous occupant's
    /// capability in that slot and its own grant would silently not exist. The spawner calls [`CSpace::finish_grants`]
    /// once after its grant section and **refuses the spawn** if any grant was refused.
    pub fn grant(&mut self, slot: usize, cap: Capability) {
        if self.install_raw(slot, cap).is_err() {
            if self.grant_failures == 0 {
                self.first_failed_slot = slot.min(u8::MAX as usize) as u8;
            }
            self.grant_failures = self.grant_failures.saturating_add(1);
        } else {
            self.grants_installed = self.grants_installed.saturating_add(1);
        }
    }

    /// End of a grant section. `Ok` only if **every** [`CSpace::grant`] installed **and the CSpace holds exactly the
    /// capabilities that were granted** -- nothing more. The second half is what makes reuse safe *by invariant* rather than by
    /// a test someone remembers to run: a CSpace that still holds a previous occupant's capability in a slot the new image does
    /// not grant is refused here, at every spawn, not found by a scenario.
    ///
    /// Clears the record either way, so one section's failure is never charged to the next.
    pub fn finish_grants(&mut self) -> Result<(), GrantError> {
        let (n, first, installed) = (
            self.grant_failures as usize,
            self.first_failed_slot as usize,
            self.grants_installed as usize,
        );
        self.grant_failures = 0;
        self.first_failed_slot = 0;
        self.grants_installed = 0;
        if n > 0 {
            return Err(GrantError::Refused {
                first_slot: first,
                n,
            });
        }
        let occupied = self.slots.iter().filter(|s| s.is_occupied()).count();
        if occupied != installed {
            return Err(GrantError::Leftover {
                occupied,
                granted: installed,
            });
        }
        Ok(())
    }

    /// Start a new occupant's CSpace at **generation 0** in every slot (RFC-0.51-001): the state of a never-used slot, and the only state
    /// the images' raw slot numbers (generation-0 handles) are valid for. Call it **once, after [`CSpace::reset`] and before the
    /// grant section** of a spawn into a reused task slot. A no-op on a fresh CSpace.
    ///
    /// Only meaningful on an **empty** space -- it moves no capability, and a slot still holding one keeps its generation, so
    /// [`CSpace::finish_grants`] still refuses a space that holds something nobody granted. See the test
    /// `a_new_incarnations_grants_are_addressable_by_the_raw_slot_numbers_its_image_uses` for what this fixes and why the protection
    /// it removes (a *dead* predecessor's handles) was one no live task could exercise.
    pub fn begin_incarnation(&mut self) {
        for s in self.slots.iter_mut() {
            if s.cap.is_none() {
                s.generation = 0;
            }
        }
    }

    /// Empty every slot, **bumping each slot's generation** (RFC-0.49-001 D4). Used when a task's slot is destroyed so the
    /// next occupant starts with no capability of its predecessor's, and a handle the predecessor held -- or handed to
    /// anyone -- names nothing. Also clears the grant record.
    pub fn reset(&mut self) {
        for s in self.slots.iter_mut() {
            if s.state != CapSlotState::Empty || s.cap.is_some() {
                s.clear();
            }
        }
        self.grant_failures = 0;
        self.first_failed_slot = 0;
        self.grants_installed = 0;
    }

    // ── Internal helpers ──────────────────────────────────────────────────

    /// Find the first empty slot index.
    fn alloc_slot_idx(&self) -> Result<usize, SysError> {
        self.slots
            .iter()
            .position(|s| s.state == CapSlotState::Empty)
            .ok_or(SysError::NoMemory)
    }

    /// Install a capability into the first available empty slot.
    /// Returns the handle of the installed slot, or `Err(SysError::NoMemory)` when no slot is empty.
    pub fn install_any(&mut self, cap: Capability) -> Result<CapHandle, SysError> {
        use fjell_abi::error::SysError;
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if slot.state == CapSlotState::Empty {
                slot.cap = Some(cap);
                slot.state = CapSlotState::Active;
                let h = CapHandle::new(i as u16, slot.generation);
                return Ok(h);
            }
        }
        Err(SysError::NoMemory)
    }

    /// Whether `install_any` would find a slot: the one predicate `sys_cap_install` asks
    /// **before** it writes (RFC-0.45-002 R3 f), so a full CSpace refuses with nothing touched.
    /// It is `install_any`'s own scan, so the two cannot disagree (a host test holds them to it).
    pub fn has_free_slot(&self) -> bool {
        self.slots.iter().any(|s| s.state == CapSlotState::Empty)
    }

    /// Build a handle for slot `idx` using its current generation.
    fn handle_for(&self, idx: usize) -> CapHandle {
        CapHandle::new(idx as u16, self.slots[idx].generation)
    }

    // ── Slot accessors used by enforcement.rs ─────────────────────────────

    /// Resolve a handle to an immutable slot reference, validating generation.
    ///
    /// Returns `Err(CapError::InvalidHandle)` if out of range.
    /// Returns `Err(CapError::GenerationMismatch)` on a stale handle.
    pub fn slot_by_handle(&self, h: CapHandle) -> Result<&CapSlot, CapError> {
        let idx = h.slot() as usize;
        let slot = self.slots.get(idx).ok_or(CapError::InvalidHandle)?;
        if slot.generation != h.generation() {
            return Err(CapError::GenerationMismatch);
        }
        Ok(slot)
    }

    /// Resolve a handle to a mutable slot reference, validating generation.
    pub fn slot_by_handle_mut(&mut self, h: CapHandle) -> Result<&mut CapSlot, CapError> {
        let idx = h.slot() as usize;
        if idx >= CSPACE_SLOTS {
            return Err(CapError::InvalidHandle);
        }
        if self.slots[idx].generation != h.generation() {
            return Err(CapError::GenerationMismatch);
        }
        Ok(&mut self.slots[idx])
    }

    // ── Legacy resolve helpers (used by copy / mint / delete / revoke) ────

    fn resolve(&self, h: CapHandle) -> Result<(usize, &CapSlot), SysError> {
        let idx = h.slot() as usize;
        let slot = self.slots.get(idx).ok_or(SysError::InvalidCap)?;
        if slot.generation != h.generation() {
            return Err(SysError::InvalidCap);
        }
        Ok((idx, slot))
    }

    fn resolve_mut(&mut self, h: CapHandle) -> Result<(usize, &mut CapSlot), SysError> {
        let idx = h.slot() as usize;
        if idx >= CSPACE_SLOTS {
            return Err(SysError::InvalidCap);
        }
        if self.slots[idx].generation != h.generation() {
            return Err(SysError::InvalidCap);
        }
        Ok((idx, &mut self.slots[idx]))
    }

    // ── Public API ────────────────────────────────────────────────────────

    /// Install a root capability with `ObjectScope::Any` (bootstrap / test use).
    pub fn install_root(
        &mut self,
        kind: CapKind,
        object_id: u32,
        rights: CapRights,
    ) -> Result<CapHandle, SysError> {
        self.install_root_scoped(kind, object_id, rights, ObjectScope::Any)
            .map_err(|_| SysError::NoMemory)
    }

    /// Install a root capability with an explicit scope.
    ///
    /// Used by the kernel during task creation and by the enforcement tests.
    pub fn install_root_scoped(
        &mut self,
        kind: CapKind,
        object_id: u32,
        rights: CapRights,
        scope: ObjectScope,
    ) -> Result<CapHandle, ()> {
        let idx = self.alloc_slot_idx().map_err(|_| ())?;
        let cap = Capability {
            kind,
            state: CapState::Active,
            object_id,
            rights,
            badge: 0,
            scope,
            lease: None,
        };
        self.slots[idx].install(idx as u16, cap)
    }

    /// Install a capability into a specific slot (bootstrap use only).
    pub fn install_raw(&mut self, slot: usize, cap: Capability) -> Result<(), ()> {
        let s = self.slots.get_mut(slot).ok_or(())?;
        if s.state == CapSlotState::Active {
            return Err(());
        }
        s.cap = Some(cap);
        s.state = CapSlotState::Active;
        Ok(())
    }

    /// Get an immutable reference to the capability in slot `h`.
    pub fn get(&self, h: CapHandle) -> Result<&Capability, SysError> {
        let (_, slot) = self.resolve(h)?;
        slot.cap.as_ref().ok_or(SysError::SlotEmpty)
    }

    /// `cap_copy`: copy capability `src` into `dst_slot`.
    ///
    /// A copy is an **independent authority**: it is a clone of the source, and the two do not
    /// know of each other. Dropping one leaves the other usable. (There was a `parent` link
    /// until 0.57, and `cap_revoke` walked it; a copy never had one. E-214.)
    ///
    /// What ends both is the **lease** they hang on, not the slot:
    ///
    ///   - The copy **inherits its source's lease binding**, so a copy of a bound capability is
    ///     governed by the same lease, and `sys_lease_revoke` ends the source and every copy
    ///     at once. A binding is **set once** (RFC-0.38-004): `sys_cap_bind_lease` refuses a
    ///     capability that already has one, even to the same lease, so the holder cannot move
    ///     a capability off its lease before the lease is revoked.
    ///   - If the source is not bound, bind each capability once via `sys_cap_bind_lease` (the
    ///     caller must hold `LeaseAdmin` with `LEASE_CREATE`, and the lease must be `Active`;
    ///     anything else is refused). To move a capability to another lease, drop it and copy
    ///     again from an unbound source -- there is deliberately no unbind.
    ///   - A holder gives up what it derived with `sys_cap_drop`: it chose the slots itself,
    ///     and knows them.
    ///
    /// See RFC-v0.7.4-003 (referred to as ADR-v0.7.4-003 in older text).
    pub fn copy(&mut self, src: CapHandle, dst_slot: usize) -> Result<CapHandle, SysError> {
        let (src_idx, _) = self.resolve(src)?;
        let cap = self.slots[src_idx]
            .cap
            .as_ref()
            .ok_or(SysError::SlotEmpty)?
            .clone();

        if dst_slot >= CSPACE_SLOTS {
            return Err(SysError::InvalidArg);
        }
        if self.slots[dst_slot].state == CapSlotState::Active {
            return Err(SysError::SlotOccupied);
        }

        self.slots[dst_slot].cap = Some(cap);
        self.slots[dst_slot].state = CapSlotState::Active;
        Ok(self.handle_for(dst_slot))
    }

    /// `cap_mint`: derive a capability with attenuated rights and/or new badge.
    ///
    /// Enforces CAP-A: new_rights ⊆ source.rights.
    pub fn mint(
        &mut self,
        src: CapHandle,
        dst_slot: usize,
        new_rights: CapRights,
        new_badge: u64,
    ) -> Result<CapHandle, SysError> {
        let (src_idx, _) = self.resolve(src)?;
        let source_cap = self.slots[src_idx]
            .cap
            .as_ref()
            .ok_or(SysError::SlotEmpty)?
            .clone();

        if !new_rights.is_subset_of(source_cap.rights) {
            return Err(SysError::RightsExceed);
        }
        if dst_slot >= CSPACE_SLOTS {
            return Err(SysError::InvalidArg);
        }
        if self.slots[dst_slot].state == CapSlotState::Active {
            return Err(SysError::SlotOccupied);
        }

        // Inherit the source's scope; badge change is allowed.
        let derived = source_cap
            .derive(new_rights, new_badge, ObjectScope::Any)
            .map_err(|_| SysError::RightsExceed)?;
        self.slots[dst_slot].cap = Some(derived);
        self.slots[dst_slot].state = CapSlotState::Active;
        Ok(self.handle_for(dst_slot))
    }

    /// `cap_delete`: remove the capability in slot `h`.
    ///
    /// The slot is cleared and the generation bumped.  The kernel object is
    /// not destroyed (other CSpace references may exist).
    pub fn delete(&mut self, h: CapHandle) -> Result<(), SysError> {
        let (idx, _) = self.resolve_mut(h)?;
        if self.slots[idx].state != CapSlotState::Active {
            return Err(SysError::SlotEmpty);
        }
        self.slots[idx].clear();
        Ok(())
    }

    /// `cap_inspect`: return basic information about a capability slot.
    pub fn inspect(&self, h: CapHandle) -> Result<(CapKind, CapRights, u64), SysError> {
        let cap = self.get(h)?;
        Ok((cap.kind, cap.rights, cap.badge))
    }

    /// Read-only view of all slots (for kernel scan paths).
    pub fn slots(&self) -> &[CapSlot; CSPACE_SLOTS] {
        &self.slots
    }

    /// Mutable view of all slots (test/bootstrap use only).
    pub fn slots_mut(&mut self) -> &mut [CapSlot; CSPACE_SLOTS] {
        &mut self.slots
    }

    /// Iterate over all occupied capability slots, yielding `&Capability`.
    /// Used by the kernel to scan CSpaces for authority checks (RFC-v0.7.4-003).
    pub fn iter_occupied(&self) -> impl Iterator<Item = &Capability> {
        self.slots.iter().filter_map(|slot| {
            if slot.state == crate::slot::CapSlotState::Active {
                slot.cap.as_ref()
            } else {
                None
            }
        })
    }
}

#[cfg(test)]
mod grant_tests {
    use super::*;
    use crate::rights::{CapKind, CapRights, CapState, ObjectScope};

    fn cap() -> Capability {
        Capability {
            kind: CapKind::Endpoint,
            object_id: 0,
            rights: CapRights::SEND,
            badge: 0,
            scope: ObjectScope::Any,
            state: CapState::Active,
            lease: None,
        }
    }

    #[test]
    fn a_grant_into_a_free_slot_installs_and_finishes_ok() {
        let mut cs = CSpace::new();
        cs.grant(3, cap());
        assert!(cs.slots()[3].is_occupied());
        assert_eq!(cs.finish_grants(), Ok(()));
    }

    #[test]
    fn a_refused_grant_is_remembered_not_lost() {
        let mut cs = CSpace::new();
        cs.grant(3, cap());
        cs.grant(3, cap()); // the slot is Active: install_raw refuses
        cs.grant(70, cap()); // out of range: refused
        assert_eq!(
            cs.finish_grants(),
            Err(GrantError::Refused {
                first_slot: 3,
                n: 2
            }),
            "first refused slot, and the count"
        );
        cs.reset();
        assert_eq!(
            cs.finish_grants(),
            Ok(()),
            "the record is cleared, so one section is not charged to the next"
        );
    }

    #[test]
    fn reset_empties_every_slot_and_bumps_each_generation() {
        let mut cs = CSpace::new();
        cs.grant(0, cap());
        cs.grant(5, cap());
        let h0 = CapHandle::new(0, cs.slots()[0].generation);
        assert!(cs.get(h0).is_ok());
        cs.reset();
        assert!(cs.slots().iter().all(|s| !s.is_occupied()));
        assert!(
            cs.get(h0).is_err(),
            "the predecessor's handle names nothing"
        );
        // the new occupant's grant into the same slot now installs, and the stale handle still does not reach it
        cs.grant(0, cap());
        assert_eq!(cs.finish_grants(), Ok(()));
        assert!(
            cs.get(h0).is_err(),
            "a stale handle must not reach the new occupant's capability"
        );
    }

    /// RFC-0.51-001 (found while building the restart path, and as the cause of an intermittent `WRONG_ERROR` in `svc`/`policy`/
    /// `semantic`): **a task spawned into a REUSED task slot could not use any capability it was granted.** `destroy` resets the old
    /// occupant's CSpace, bumping every slot's generation; the new occupant's grants land in slots whose generation is now `>= 1`, but
    /// every service addresses its capabilities by the **raw slot number** the image was built with -- a handle whose generation is
    /// `0` -- so every call through one was refused `GenerationMismatch` (-42). Intermittent because whether a spawn lands on a reused
    /// slot depends on whether an earlier destroy had happened yet. **It would have made every restart a task that cannot act.**
    ///
    /// `begin_incarnation` starts the new occupant's CSpace at generation 0 -- the state a never-used slot is in, which is the only
    /// state the images' raw slot numbers are valid for. The predecessor's handles cannot be used by anyone (it is dead; a handle is
    /// meaningful only in its own CSpace; the kernel's per-index structures are purged by `destroy`), so what the bump protected
    /// between incarnations was nothing a live task could exercise. Within an incarnation the generation still moves on every
    /// `cap_delete`/`cap_drop`, so a stale handle from *this* task's own earlier use of a slot is still refused.
    #[test]
    fn a_new_incarnations_grants_are_addressable_by_the_raw_slot_numbers_its_image_uses() {
        // the defect, as the kernel stood: reset (bump), then grant -> the raw gen-0 handle does not reach it
        let mut cs = CSpace::new();
        cs.grant(5, cap());
        cs.reset();
        cs.grant(5, cap());
        assert_eq!(cs.finish_grants(), Ok(()));
        assert!(
            cs.slot_by_handle(CapHandle::new(5, 0)).is_err(),
            "without `begin_incarnation` the new occupant's own raw handle is refused (GenerationMismatch through the funnel)"
        );
        // the fix: the same sequence with `begin_incarnation` between reset and grants
        let mut cs = CSpace::new();
        cs.grant(5, cap());
        cs.reset();
        cs.begin_incarnation();
        cs.grant(5, cap());
        assert_eq!(cs.finish_grants(), Ok(()));
        assert!(
            cs.slot_by_handle(CapHandle::new(5, 0)).is_ok(),
            "the raw slot number reaches the capability the kernel just granted into it"
        );
        // ...and within this incarnation, deleting and re-installing still moves the generation: the old handle is stale again
        cs.delete(CapHandle::new(5, 0)).unwrap();
        cs.grant(5, cap());
        assert!(cs.slot_by_handle(CapHandle::new(5, 0)).is_err());
    }

    #[test]
    fn without_reset_a_reused_cspace_refuses_the_new_grant_which_is_the_hazard() {
        let mut cs = CSpace::new();
        cs.grant(0, cap()); // the predecessor's
        cs.grant(0, cap()); // the new occupant's, into the same slot
        assert!(cs.finish_grants().is_err());
    }

    #[test]
    fn a_capability_nobody_granted_is_a_leftover_and_refuses_the_section() {
        let mut cs = CSpace::new();
        // the previous occupant's capability, installed outside the new section's grants
        cs.install_raw(9, cap()).unwrap();
        cs.grant(0, cap());
        assert_eq!(
            cs.finish_grants(),
            Err(GrantError::Leftover {
                occupied: 2,
                granted: 1
            }),
            "every grant installed, and the space still holds something nobody granted"
        );
    }

    #[test]
    fn reset_then_grants_is_a_clean_section_and_the_record_does_not_leak_between_sections() {
        let mut cs = CSpace::new();
        cs.install_raw(9, cap()).unwrap(); // a predecessor's
        cs.reset();
        cs.grant(0, cap());
        cs.grant(1, cap());
        assert_eq!(cs.finish_grants(), Ok(()));
        // a second, empty section on the same space: 2 occupied, 0 granted -> not clean, which is the right answer
        assert_eq!(
            cs.finish_grants(),
            Err(GrantError::Leftover {
                occupied: 2,
                granted: 0
            })
        );
    }
}

/// E-214: authority ends when its holder drops it and when its lease is revoked, and there is no
/// third way. The test that showed the fault (a grandchild alive after `revoke(5)`) cannot be
/// written any more: there is no call that revokes by derivation.
#[cfg(test)]
mod e214_no_derivation_tree_tests {
    use super::*;
    use crate::slot::LeaseBinding;
    use fjell_abi::lease::{LeaseEpoch, LeaseId};

    fn root(lease: Option<LeaseBinding>) -> Capability {
        Capability {
            kind: CapKind::Endpoint,
            object_id: 1,
            rights: CapRights::SEND | CapRights::MINT | CapRights::COPY,
            badge: 0,
            scope: ObjectScope::Any,
            state: CapState::Active,
            lease,
        }
    }

    /// What was derived does not depend on the slot it was derived from: dropping the source
    /// ends the source, and nothing else. A holder gives up what it derived by dropping it, in
    /// the slots it chose itself.
    #[test]
    fn dropping_the_source_ends_the_source_and_nothing_derived_from_it() {
        let mut cs = CSpace::new();
        cs.grant(5, root(None));
        let h5 = CapHandle::new(5, 0);
        let h6 = cs
            .mint(h5, 6, CapRights::SEND | CapRights::MINT, 0)
            .unwrap();
        let h7 = cs.mint(h6, 7, CapRights::SEND, 0).unwrap();
        let h8 = cs.copy(h5, 8).unwrap();
        cs.delete(h5).unwrap();
        assert!(cs.get(h5).is_err(), "the source is gone");
        assert!(cs.get(h6).is_ok(), "a derived capability is independent");
        assert!(cs.get(h7).is_ok(), "and so is the one derived from that");
        assert!(cs.get(h8).is_ok(), "and a copy");
        // the holder gives up what it derived, by name
        cs.delete(h6).unwrap();
        cs.delete(h7).unwrap();
        cs.delete(h8).unwrap();
        assert!(cs.slots().iter().all(|s| !s.is_occupied()));
    }

    /// What ends a chain at once is the lease: the copy and the narrowed capability inherit the
    /// binding of their source, so one `lease_revoke` reaches every one of them.
    #[test]
    fn a_derived_capability_and_a_copy_hang_on_the_lease_of_their_source() {
        let lb = LeaseBinding {
            lease_id: LeaseId::new(3, 1),
            epoch_at_issue: LeaseEpoch(1),
        };
        let mut cs = CSpace::new();
        cs.grant(5, root(Some(lb)));
        let h5 = CapHandle::new(5, 0);
        let h6 = cs
            .mint(h5, 6, CapRights::SEND | CapRights::MINT, 0)
            .unwrap();
        let h7 = cs.mint(h6, 7, CapRights::SEND, 0).unwrap();
        let h8 = cs.copy(h5, 8).unwrap();
        for h in [h5, h6, h7, h8] {
            assert_eq!(cs.get(h).unwrap().lease, Some(lb), "{h:?}");
        }
    }
}
