// ── Bare-metal service runtime ────────────────────────────────────────────────
use core::arch::global_asm;
use core::panic::PanicInfo;
// _start: load stack pointer then jump to service_main.
// GP relaxation is not used (services are small; no GP init needed).
//
// RFC-0.57-012 Part 2: five more entry points, **each 16 bytes after the one before** (`fjell_service_api::svc_fault::ENTRY_STRIDE`), so that
// `neg-test` chooses the attempt by the address it starts this task at. `.option norvc` keeps every stub the size that `.balign 16` gives it.
global_asm!(
    ".section .text.init",
    ".option push",
    ".option norvc",
    ".global _start",
    "_start:",
    "  la   sp, __stack_top",
    "  tail service_main",
    ".balign 16",
    "  la   sp, __stack_top", // entry 1: read a page of the kernel
    "  tail reach_read_kernel",
    ".balign 16",
    "  la   sp, __stack_top", // entry 2: write a page of the kernel
    "  tail reach_write_kernel",
    ".balign 16",
    "  la   sp, __stack_top", // entry 3: jump into the kernel
    "  tail reach_run_kernel",
    ".balign 16",
    "  la   sp, __stack_top", // entry 4: write its own code
    "  tail reach_write_own_code",
    ".balign 16",
    "  la   sp, __stack_top", // entry 5: read the page below its stack
    "  tail reach_below_stack",
    ".option pop",
);
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    fjell_syscall::sys_exit(1)
}
