//! Low-level assembly helpers that do not belong to a specific CSR module.

/// Execute the `wfi` (Wait For Interrupt) instruction.
///
/// Used by `wait_for_an_interrupt_and_take_it` (`trap/dispatch.rs`), inside the trap handler,
/// while no task is runnable.
///
/// # Safety
/// Needs an interrupt enabled in `sie` that can become pending; `sstatus.SIE` may be clear, and
/// with nothing enabled the hart waits for ever. It may also return for no reason: loop.
#[inline]
// SAFETY: category=csr-asm an S-mode instruction, used by the idle loop; it waits and changes no memory.
pub unsafe fn wfi() {
    // SAFETY: category=csr-asm caller ensures interrupts are enabled so the hart can wake up.
    unsafe { core::arch::asm!("wfi") };
}
