//! Early kernel console backed by the UART driver.
//!
//! Provides `print!` and `println!` macros for use before a proper locking
//! mechanism is available.
//!
//! # Design note
//! `UART` is stored in a `static UnsafeCell` because `fmt::Write` requires
//! `&mut self` and the kernel runs on one hart.
//! Edition 2024 denies mutable references to `static mut`, so we use
//! `UnsafeCell` + raw pointer dereference instead — which has identical
//! runtime semantics but makes the unsafety explicit at each call site.
//! There is no console lock: a spinlock is deferred with multi-hart support, and `_print` masks `SIE`.

use crate::uart::Uart;
use core::cell::UnsafeCell;
use core::fmt::{self, Write};

/// Newtype wrapper so we can implement `Sync` for a `static UnsafeCell<Uart>`.
///
/// # SAFETY
/// `Uart` is only accessed from the single boot hart.
/// `Sync` is required to place the value in a `static`.
struct SyncUnsafeCell(UnsafeCell<Uart>);

// SAFETY: category=kernel-global-mutable single-hart invariant — accessed
// exclusively from hart 0, no concurrency. v1.0 DESIGN DECISION (not a
// pending action): multi-hart is a v1.0 non-goal (docs/src/releasing/v1-non-goals.md),
// so a spinlock is intentionally deferred to the multi-hart milestone.
unsafe impl Sync for SyncUnsafeCell {}

/// Global UART instance, wrapped in `UnsafeCell` to allow interior mutability
/// from a shared `static` without triggering edition-2024 `static_mut_refs`.
static UART: SyncUnsafeCell = SyncUnsafeCell(UnsafeCell::new(Uart::new()));

/// Initialise the UART hardware.
///
/// Must be called exactly once, before any `print!` / `println!` use.
///
/// # Safety
/// Caller must guarantee single-threaded context and that `init` has not
/// already been called.
// SAFETY: category=mmio-access called once at boot, before anything is printed; one hart, so nothing else writes to the UART.
pub unsafe fn init() {
    // SAFETY: category=kernel-global-mutable single boot hart; `init` called exactly once before any print.
    unsafe { (*UART.0.get()).init() }
}

/// Enable the UART's RX interrupt (RFC-0.25-001 R5). Must be called exactly
/// once, after `init`, before `sie.SEIE` is enabled.
///
/// # Safety
/// Same single-hart, call-once invariant as `init`.
// SAFETY: category=kernel-global-mutable single boot hart; called exactly once, after `init`.
pub unsafe fn enable_rx_interrupt() {
    // SAFETY: category=kernel-global-mutable single boot hart; called exactly once, after `init`.
    unsafe { (*UART.0.get()).enable_rx_interrupt() }
}

/// Internal print implementation called by the `print!` macro.
pub fn _print(args: fmt::Arguments) {
    // Mask supervisor interrupts (SSTATUS.SIE, bit 1) for the duration of one
    // formatted write so a timer preemption cannot interleave another task's
    // console output mid-line. Discovered via QEMU negative-test markers being
    // character-shredded by concurrent service output (architect review
    // v0.18 follow-up: marker atomicity). Single hart: an interrupt-masked
    // critical section is sufficient; a spinlock remains unnecessary
    // (one hart; multi-hart is deferred, docs/src/adr/0001-minimal-microkernel.md). The previous
    // SIE state is restored, so calls from trap context (interrupts already
    // off) are unaffected.
    // SAFETY: category=csr-asm single hart; SIE masked for the
    // critical section so no preemption interleaves the UART write.
    let saved = unsafe {
        let s = crate::arch::riscv64::csr::read_sstatus();
        crate::arch::riscv64::csr::write_sstatus(s & !(1 << 1)); // clear SIE
        s
    };
    // SAFETY: category=mmio-access M1 invariant — single hart, preemption
    // masked above, so no concurrent callers. The raw pointer dereference is
    // sound because:
    //   - `UART.0.get()` always returns a valid, aligned pointer.
    //   - No other reference to `*UART.0.get()` exists concurrently.
    // SAFETY: category=kernel-global-mutable single hart with SIE masked around this access (above), so nothing else touches the UART static; the console state is set once during init.
    unsafe {
        (*UART.0.get()).write_fmt(args).unwrap();
    }
    // SAFETY: category=csr-asm restore the caller's SIE state.
    unsafe {
        if saved & (1 << 1) != 0 {
            let s = crate::arch::riscv64::csr::read_sstatus();
            crate::arch::riscv64::csr::write_sstatus(s | (1 << 1));
        }
    }
}

/// Print without a trailing newline.
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::console::_print(format_args!($($arg)*))
    };
}

/// Print with a trailing newline.
#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => {
        $crate::print!("{}\n", format_args!($($arg)*))
    };
}
