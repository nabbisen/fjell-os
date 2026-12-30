//! Bare-metal runtime for fjell-example-service (the same as every service's: `_start` sets the stack and jumps to `service_main`).
use core::arch::global_asm;
global_asm!(
    ".section .text.init",
    ".global _start",
    "_start:",
    "  la   sp, __stack_top",
    "  tail service_main",
);
