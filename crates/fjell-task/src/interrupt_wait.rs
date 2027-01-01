//! Which interrupt the kernel waits for when nothing is ready (RFC-0.57-012 D4, E-204).
//!
//! While no task can run, the kernel stays where it is: it waits until an interrupt is **pending and enabled**, takes it there, and
//! looks again. It used to execute `wfi` once and then return to the task that ran last, whatever had become of it; the RISC-V
//! specification allows `wfi` to return for no reason, and then that task ran -- with registers that hold no answer, or after its end.
//!
//! This is the one decision in that loop that needs no CSR, so it is here and has tests: **what counts**. Three things must not:
//!
//! * a source that is pending but that the kernel has not asked for (`sie` says so): the console is one. Waiting for it would turn the
//!   loop without end on an interrupt that nobody wants;
//! * a source that is enabled but not pending;
//! * a source that is enabled and pending and that the kernel has **no handler for** (`sie` is a register and anything may be written
//!   in it): it would not be taken, it would stay pending, and the loop would spin on it.

/// `sip.SEIP` / `sie.SEIE`: a supervisor external interrupt (the PLIC: the UART, the virtio devices).
pub const SEIP: usize = 1 << 9;
/// `sip.STIP` / `sie.STIE`: a supervisor timer interrupt.
pub const STIP: usize = 1 << 5;
/// The interrupts the kernel takes when it waits. Anything else in `sip & sie` is not a reason to leave the wait.
pub const HANDLED: usize = SEIP | STIP;

/// The interrupts that end the wait: pending (`sip`), enabled (`sie`), and one the kernel takes. `0` means keep waiting.
pub const fn awaited(sip: usize, sie: usize) -> usize {
    sip & sie & HANDLED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_pending_is_waited_for() {
        assert_eq!(awaited(0, SEIP | STIP), 0);
    }

    #[test]
    fn pending_and_enabled_ends_the_wait_and_says_which() {
        assert_eq!(awaited(SEIP, SEIP), SEIP);
        assert_eq!(awaited(STIP, STIP), STIP);
        assert_eq!(awaited(SEIP | STIP, SEIP | STIP), SEIP | STIP);
    }

    /// The console is a reason to wake only if the kernel asked for it: `sie` holds what the kernel has asked for.
    #[test]
    fn pending_but_not_enabled_is_not_a_reason_to_wake() {
        assert_eq!(awaited(SEIP | STIP, 0), 0);
        assert_eq!(awaited(SEIP, STIP), 0);
        assert_eq!(awaited(STIP, SEIP), 0);
    }

    #[test]
    fn enabled_but_not_pending_is_not_a_reason_to_wake() {
        assert_eq!(awaited(STIP, SEIP), 0);
        assert_eq!(awaited(0, usize::MAX), 0);
    }

    /// A software interrupt (bit 1) or any bit the kernel has no handler for: enabled and pending, and still not awaited -- it
    /// would not be taken here and the loop would turn on it for ever.
    #[test]
    fn a_source_the_kernel_has_no_handler_for_is_not_awaited() {
        assert_eq!(awaited(1 << 1, 1 << 1), 0);
        assert_eq!(awaited(usize::MAX, usize::MAX), HANDLED);
        assert_eq!(awaited(!HANDLED, usize::MAX), 0);
    }
}
