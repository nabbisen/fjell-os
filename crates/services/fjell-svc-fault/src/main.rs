//! RFC 042: svc-fault test service.
//!
//! Yields once (simulating startup work), writes two console lines (RFC-0.34-002 D6), then
//! deliberately causes a RISC-V page fault by reading from virtual address 0.  The kernel marks this task
//! as `TaskState::Faulted`; neg-test detects the fault via `sys_task_status`
//! and emits `NEG:SVC:FAULT_DETECTED:PASS`.
#![no_std]
#![no_main]
mod rt;

use fjell_service_api::svc_fault::Attempt;
use fjell_syscall::{sys_debug_write, sys_debug_writeln, sys_yield};

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    // Yield once so neg-test can spawn-and-yield in the right order.
    sys_yield();

    // RFC-0.34-002 D6: this is a TEST service, and the console is what it exercises
    // here. (1) A line longer than the kernel's 160-byte console buffer: it must be
    // shown split, the chunks saying so (`[cont]` ends the first, begins the second),
    // not as two lines with nothing between them. 22 + 138 = 160 bytes, then a tail.
    sys_debug_write("svc-fault: long line: ");
    for _ in 0..138 {
        sys_debug_write("a");
    }
    sys_debug_writeln("TAIL-END");
    // (2) A task that leaves mid-line: these words end with no newline and the task
    // faults below. They must be SHOWN, ending `[cut]` — before the fault this line
    // was lost silently, because nothing flushed a task's buffer when it left.
    sys_debug_write("svc-fault: last words before the fault");

    // Deliberately fault: read from null pointer → page fault → kernel marks Faulted.
    // SAFETY: category=raw-pointer-deref intentional fault for negative testing.
    // MMIO-ORDER: poll
    let _ = unsafe { core::ptr::read_volatile(0usize as *const u8) };

    // Unreachable — fault above will trap and the kernel will Faulted the task.
    loop {
        sys_yield();
    }
}

// ── RFC-0.57-012 Part 2: what a program of user mode must not be able to do (MM-VM-001, MM-VM-003, MM-VM-004, T26) ──────────
//
// Each of these is started by `neg-test` at its own entry address (`rt.rs`), says what it is about to do, and does it. **Each ends in a
// fault of this task, and of nothing else.** If one of them went through, the line after it would say so: it is the one line that a
// kernel which protected nothing would print, and the profile forbids it.

fn announce(a: Attempt) {
    sys_debug_writeln(a.said());
}

/// Reached only if the kernel let the attempt through.
fn went_through(a: Attempt) -> ! {
    sys_debug_write("svc-fault: reach: WENT THROUGH: ");
    sys_debug_writeln(a.said());
    loop {
        sys_yield();
    }
}

// SAFETY: category=symbol-export the entry stub `reach_read_kernel` in rt.rs tail-calls this symbol; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn reach_read_kernel() -> ! {
    announce(Attempt::ReadKernel);
    // SAFETY: category=raw-pointer-deref intentional fault for negative testing: a page of the kernel, read from user mode.
    // MMIO-ORDER: poll
    let _ = unsafe { core::ptr::read_volatile(Attempt::ReadKernel.address() as *const u8) };
    went_through(Attempt::ReadKernel)
}

// SAFETY: category=symbol-export the entry stub `reach_write_kernel` in rt.rs tail-calls this symbol; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn reach_write_kernel() -> ! {
    announce(Attempt::WriteKernel);
    // SAFETY: category=raw-pointer-deref intentional fault for negative testing: a page of the kernel, written from user mode.
    // MMIO-ORDER: poll
    unsafe { core::ptr::write_volatile(Attempt::WriteKernel.address() as *mut u8, 0) };
    went_through(Attempt::WriteKernel)
}

// SAFETY: category=symbol-export the entry stub `reach_run_kernel` in rt.rs tail-calls this symbol; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn reach_run_kernel() -> ! {
    announce(Attempt::RunKernel);
    // SAFETY: category=raw-pointer-deref intentional fault for negative testing: a jump to an address of the kernel, from user mode.
    let f: extern "C" fn() = unsafe { core::mem::transmute(Attempt::RunKernel.address()) };
    f();
    went_through(Attempt::RunKernel)
}

// SAFETY: category=symbol-export the entry stub `reach_write_own_code` in rt.rs tail-calls this symbol; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn reach_write_own_code() -> ! {
    announce(Attempt::WriteOwnCode);
    // SAFETY: category=raw-pointer-deref intentional fault for negative testing: the program's own code, mapped to be read and run, written.
    // MMIO-ORDER: poll
    unsafe { core::ptr::write_volatile(Attempt::WriteOwnCode.address() as *mut u8, 0) };
    went_through(Attempt::WriteOwnCode)
}

// SAFETY: category=symbol-export the entry stub `reach_below_stack` in rt.rs tail-calls this symbol; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn reach_below_stack() -> ! {
    announce(Attempt::BelowStack);
    // SAFETY: category=raw-pointer-deref intentional fault for negative testing: the page below the stack, where nothing is mapped.
    // MMIO-ORDER: poll
    let _ = unsafe { core::ptr::read_volatile(Attempt::BelowStack.address() as *const u8) };
    went_through(Attempt::BelowStack)
}
