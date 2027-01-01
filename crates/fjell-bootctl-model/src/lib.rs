//! Boot-control state-machine model (RFC v0.6-002 §7.2).
//! Six bootctl properties + one combined property.

// ── Types ─────────────────────────────────────────────────────────────────────

pub const BOOT_COUNT_MAX: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    A,
    B,
}

impl Slot {
    pub fn other(self) -> Slot {
        match self {
            Slot::A => Slot::B,
            Slot::B => Slot::A,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SlotState {
    pub installed: bool,
    pub confirmed: bool,
    pub booted_once: bool,
    pub health_ok: bool,
}

#[derive(Clone, Debug)]
pub struct BootModel {
    pub slot_a: SlotState,
    pub slot_b: SlotState,
    pub active: Slot,
    pub pending: Option<Slot>,
    pub last_known_good: Slot,
    pub boot_count_since_confirm: u8,
}

impl BootModel {
    pub fn new() -> Self {
        Self {
            slot_a: SlotState {
                installed: true,
                confirmed: true,
                booted_once: true,
                health_ok: true,
            },
            slot_b: SlotState::default(),
            active: Slot::A,
            pending: None,
            last_known_good: Slot::A,
            boot_count_since_confirm: 0,
        }
    }

    pub fn slot(&self, s: Slot) -> &SlotState {
        match s {
            Slot::A => &self.slot_a,
            Slot::B => &self.slot_b,
        }
    }
    pub fn slot_mut(&mut self, s: Slot) -> &mut SlotState {
        match s {
            Slot::A => &mut self.slot_a,
            Slot::B => &mut self.slot_b,
        }
    }

    // ── Operations ────────────────────────────────────────────────────────────

    pub fn set_pending(&mut self, slot: Slot) {
        // A staged image is a *fresh* one: installed, not yet booted, not
        // confirmed, and healthy until a health check says otherwise.
        //
        // RFC-0.33-001 R2: this used to set only `installed` and `pending`.
        // Slot B starts with `health_ok: false` (the `Default`), and nothing
        // ever set it true, so a freshly staged candidate was *unhealthy* —
        // `SetPending(B); Reboot; MarkBooted(B); Reboot` rolled B back with no
        // health failure reported. It also left `confirmed` and `booted_once`
        // as the slot's previous image had them, so a re-staged slot could be
        // confirmed without its new image ever booting, which is exactly what
        // B1 says cannot happen. Found by running the same operations through
        // this model and through `BootControlBlock`'s state machine.
        let s = self.slot_mut(slot);
        s.installed = true;
        s.confirmed = false;
        s.booted_once = false;
        s.health_ok = true;
        self.pending = Some(slot);
    }

    pub fn mark_booted(&mut self, slot: Slot) {
        // Kernel enforces: only installed slots may be booted.
        if !self.slot(slot).installed {
            return;
        }
        self.slot_mut(slot).booted_once = true;
        self.active = slot;
        // Cap before incrementing — overflow triggers fallback on next reboot.
        if self.boot_count_since_confirm < BOOT_COUNT_MAX {
            self.boot_count_since_confirm += 1;
        }
    }

    /// Returns Ok if confirm succeeded, Err if preconditions not met.
    pub fn confirm_slot(&mut self, slot: Slot) -> Result<(), &'static str> {
        if !self.slot(slot).booted_once {
            return Err("confirm before boot");
        }
        self.slot_mut(slot).confirmed = true;
        self.last_known_good = slot;
        self.boot_count_since_confirm = 0;
        self.pending = None;
        Ok(())
    }

    pub fn health_fail(&mut self, slot: Slot) {
        self.slot_mut(slot).health_ok = false;
    }

    /// Select next boot slot. Falls back to LKG if active is unhealthy or
    /// boot count exceeded.
    pub fn reboot(&mut self) {
        let active_unhealthy = !self.slot(self.active).health_ok;
        let boot_overflow = self.boot_count_since_confirm >= BOOT_COUNT_MAX;
        if active_unhealthy || boot_overflow {
            // ADR-0009 rollback: restore the last confirmed slot AND mark the
            // candidate unbootable.
            //
            // RFC-0.33-001 R2: this used to restore the slot and leave
            // `pending` set, so the next `Reboot` selected the candidate that
            // had just failed — a rollback loop — because the model never
            // checked the pending slot's health. Found by running the same
            // operations through this model and `BootControlBlock`'s state
            // machine.
            if let Some(p) = self.pending.take() {
                self.slot_mut(p).health_ok = false;
            }
            self.active = self.last_known_good;
            self.boot_count_since_confirm = 0;
        } else if let Some(p) = self.pending {
            if self.slot(p).health_ok && p != self.active {
                self.active = p;
                // RFC-0.33-001 R2: a staged image has its own tries. This
                // counter is "boots since the last confirm", and it used to
                // carry the outgoing slot's count into the candidate, so an
                // image that had never run started with tries already spent.
                // The block's `remaining_tries` are per slot and reset at
                // staging; this makes the two say the same thing.
                self.boot_count_since_confirm = 0;
            }
        }
    }
}

// ── Operations for proptest ───────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub enum BootOp {
    SetPending(Slot),
    MarkBooted(Slot),
    ConfirmSlot(Slot),
    HealthFail(Slot),
    Reboot,
}

pub fn execute(m: &mut BootModel, op: &BootOp) {
    match op {
        BootOp::SetPending(s) => m.set_pending(*s),
        BootOp::MarkBooted(s) => m.mark_booted(*s),
        BootOp::ConfirmSlot(s) => {
            let _ = m.confirm_slot(*s);
        }
        BootOp::HealthFail(s) => m.health_fail(*s),
        BootOp::Reboot => m.reboot(),
    }
}

// ── Properties ────────────────────────────────────────────────────────────────

/// B1: ConfirmSlot succeeds only after MarkBooted for that slot.
pub fn b1_never_confirm_unbooted(m: &BootModel, slot: Slot) -> Result<(), String> {
    let mut test = m.clone();
    // Reset booted_once to false for the target slot.
    test.slot_mut(slot).booted_once = false;
    let r = test.confirm_slot(slot);
    if r.is_ok() {
        return Err(format!("B1: confirmed unbooted slot {slot:?}"));
    }
    Ok(())
}

/// B2: SetPending alone never sets confirmed=true on a previously-unconfirmed slot. **Asked of the state it is given** (RFC-0.57-012 Part 2, CHECK-003): it
/// used to ignore `m`, and look only at a fresh model, where no slot has booted -- so a `SetPending` that confirms a slot that *has* booted was never seen.
/// Every slot that `m` holds unconfirmed is staged, in a copy, and stays unconfirmed. A state in which both are confirmed has nothing for this to look at
/// and passes; `b2_looks_at_a_slot_that_has_booted` keeps one fixed state in which a slot that has booted is there to be looked at.
pub fn b2_pending_not_confirmed(m: &BootModel) -> Result<(), String> {
    for slot in [Slot::A, Slot::B] {
        if m.slot(slot).confirmed {
            continue;
        }
        let mut test = m.clone();
        test.set_pending(slot);
        if test.slot(slot).confirmed {
            return Err(format!(
                "B2: SetPending({slot:?}) produced a Confirmed slot from {:?}",
                m.slot(slot)
            ));
        }
    }
    Ok(())
}

/// B3: HealthFail on active slot causes Reboot to select LKG.
pub fn b3_health_fail_rolls_back(m: &BootModel) -> Result<(), String> {
    let mut test = m.clone();
    let active = test.active;
    let lkg = test.last_known_good;
    test.health_fail(active);
    test.reboot();
    if active != lkg && test.active != lkg {
        return Err(format!(
            "B3: after HealthFail+Reboot active={:?} not LKG={lkg:?}",
            test.active
        ));
    }
    Ok(())
}

/// B4: boot_count_since_confirm never exceeds BOOT_COUNT_MAX.
pub fn b4_boot_count_bounded(m: &BootModel) -> Result<(), String> {
    if m.boot_count_since_confirm > BOOT_COUNT_MAX {
        return Err(format!(
            "B4: boot_count {} > BOOT_COUNT_MAX {BOOT_COUNT_MAX}",
            m.boot_count_since_confirm
        ));
    }
    Ok(())
}

/// B5: After ConfirmSlot(s), last_known_good == s.
pub fn b5_lkg_advances_on_confirm(m: &BootModel) -> Result<(), String> {
    let mut test = m.clone();
    let slot = test.active;
    test.mark_booted(slot);
    if test.confirm_slot(slot).is_ok() {
        if test.last_known_good != slot {
            return Err(format!(
                "B5: confirmed {slot:?} but LKG={:?}",
                test.last_known_good
            ));
        }
    }
    Ok(())
}

/// B6 (combined): after the given sequence of operations (it need not end in Reboot), the
/// active slot is one that is installed. That is all this checks; it does not test which slot.
pub fn b6_active_is_valid_slot(m: &BootModel, ops: &[BootOp]) -> Result<(), String> {
    let mut test = m.clone();
    for op in ops {
        execute(&mut test, op);
    }
    // active must be A or B (always true) — deeper invariant: active is always
    // a slot that was once installed.
    let active_installed = test.slot(test.active).installed;
    if !active_installed {
        return Err(format!(
            "B6: active slot {:?} is not installed",
            test.active
        ));
    }
    Ok(())
}

// ── Proptest generators and properties ────────────────────────────────────────
//
// Test-only, and now **module-level test-only**: everything that needs `proptest` sits inside
// this `#[cfg(test)]` module, so the library build does not link it and `proptest` is a
// `[dev-dependencies]` entry only (0.46 small item D). It used to be a `[dependencies]` entry
// too, because the `proptest!` block and the `use` sat at module level and the lib target needed
// the macro; 0.45 item A's `unused_dependencies` lint is what showed the pair.

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    fn arb_slot() -> impl Strategy<Value = Slot> {
        prop_oneof![Just(Slot::A), Just(Slot::B)]
    }

    fn arb_boot_op() -> impl Strategy<Value = BootOp> {
        prop_oneof![
            arb_slot().prop_map(BootOp::SetPending),
            arb_slot().prop_map(BootOp::MarkBooted),
            arb_slot().prop_map(BootOp::ConfirmSlot),
            arb_slot().prop_map(BootOp::HealthFail),
            Just(BootOp::Reboot),
        ]
    }

    fn arb_boot_sequence() -> impl Strategy<Value = Vec<BootOp>> {
        prop::collection::vec(arb_boot_op(), 0..=32)
    }

    /// A slot that has **booted** and is not confirmed: staging it again must not confirm it. The model used to be asked nothing of such a state (B2 looked
    /// only at a fresh model, where nothing has booted).
    #[test]
    fn b2_looks_at_a_slot_that_has_booted() {
        let mut m = BootModel::new();
        m.set_pending(Slot::B);
        m.mark_booted(Slot::B);
        assert!(m.slot(Slot::B).booted_once && !m.slot(Slot::B).confirmed);
        assert_eq!(b2_pending_not_confirmed(&m), Ok(()));
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 1_000, ..ProptestConfig::default() })]

        #[test]
        fn test_b1_never_confirm_unbooted(ops in arb_boot_sequence(), slot in arb_slot()) {
            let mut m = BootModel::new();
            for op in &ops { execute(&mut m, op); }
            b1_never_confirm_unbooted(&m, slot).map_err(|e| TestCaseError::fail(e))?;
        }

        #[test]
        fn test_b2_pending_not_confirmed(ops in arb_boot_sequence()) {
            let mut m = BootModel::new();
            for op in &ops { execute(&mut m, op); }
            b2_pending_not_confirmed(&m).map_err(|e| TestCaseError::fail(e))?;
        }

        #[test]
        fn test_b3_health_fail_rolls_back(ops in arb_boot_sequence()) {
            let mut m = BootModel::new();
            for op in &ops { execute(&mut m, op); }
            b3_health_fail_rolls_back(&m).map_err(|e| TestCaseError::fail(e))?;
        }

        #[test]
        fn test_b4_boot_count_bounded(ops in arb_boot_sequence()) {
            let mut m = BootModel::new();
            for op in &ops { execute(&mut m, op); }
            b4_boot_count_bounded(&m).map_err(|e| TestCaseError::fail(e))?;
        }

        #[test]
        fn test_b5_lkg_advances_on_confirm(ops in arb_boot_sequence()) {
            let mut m = BootModel::new();
            for op in &ops { execute(&mut m, op); }
            b5_lkg_advances_on_confirm(&m).map_err(|e| TestCaseError::fail(e))?;
        }

        #[test]
        fn test_b6_active_is_valid_slot(ops in arb_boot_sequence()) {
            let m = BootModel::new();
            b6_active_is_valid_slot(&m, &ops).map_err(|e| TestCaseError::fail(e))?;
        }
    }
}
