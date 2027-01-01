//! RISC-V Control and Status Register (CSR) access helpers.
//!
//! All functions are `unsafe`. Many are unused in M2 but are required by
//! M3+ (IPC, capability, SMP) and are intentionally kept for future milestones.

#![allow(dead_code)]

/// Read `mhartid`.
///
/// # Safety
/// Must be called from M-mode.
#[inline]
// SAFETY: category=csr-asm `mhartid` is an M-mode CSR: this read is made only from M-mode boot code, where the register name is correct for riscv64gc.
pub unsafe fn read_mhartid() -> usize {
    let v: usize;
    // SAFETY: category=csr-asm read-only CSR, no side effects.
    unsafe { core::arch::asm!("csrr {}, mhartid", out(reg) v) };
    v
}

/// Read `sstatus`.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn read_sstatus() -> usize {
    let v: usize;
    // SAFETY: category=csr-asm read-only CSR access.
    unsafe { core::arch::asm!("csrr {}, sstatus", out(reg) v) };
    v
}

/// Read `sip` (supervisor interrupt-pending).
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn read_sip() -> usize {
    let v: usize;
    // SAFETY: category=csr-asm read-only CSR access, no side effects.
    unsafe { core::arch::asm!("csrr {}, sip", out(reg) v) };
    v
}

/// Read `sie` (supervisor interrupt-enable).
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn read_sie() -> usize {
    let v: usize;
    // SAFETY: category=csr-asm read-only CSR access, no side effects.
    unsafe { core::arch::asm!("csrr {}, sie", out(reg) v) };
    v
}

/// Write `sstatus`.
///
/// # Safety
/// Caller must ensure the new value preserves required kernel invariants
/// (e.g. SIE, SPP bits).
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn write_sstatus(v: usize) {
    // SAFETY: category=csr-asm caller upholds CSR write invariants.
    unsafe { core::arch::asm!("csrw sstatus, {}", in(reg) v) };
}

/// Read `scause`.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn read_scause() -> usize {
    let v: usize;
    // SAFETY: category=csr-asm read-only CSR access.
    unsafe { core::arch::asm!("csrr {}, scause", out(reg) v) };
    v
}

/// Read `stval`.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn read_stval() -> usize {
    let v: usize;
    // SAFETY: category=csr-asm read-only CSR access.
    unsafe { core::arch::asm!("csrr {}, stval", out(reg) v) };
    v
}

/// Read `sepc`.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn read_sepc() -> usize {
    let v: usize;
    // SAFETY: category=csr-asm read-only CSR access.
    unsafe { core::arch::asm!("csrr {}, sepc", out(reg) v) };
    v
}

/// Write `sepc`.
///
/// # Safety
/// `v` must be a valid canonical user-space virtual address.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn write_sepc(v: usize) {
    // SAFETY: category=csr-asm caller guarantees `v` is a valid user-space address.
    unsafe { core::arch::asm!("csrw sepc, {}", in(reg) v) };
}

/// Write `stvec` (trap-vector base address, direct mode).
///
/// # Safety
/// `addr` must be 4-byte aligned and point to the trap entry assembly stub.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn write_stvec(addr: usize) {
    // SAFETY: category=csr-asm caller ensures `addr` points to a valid trap handler with
    // correct alignment and that MODE = 0 (direct).
    unsafe { core::arch::asm!("csrw stvec, {}", in(reg) addr) };
}

/// Read `sscratch`.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn read_sscratch() -> usize {
    let v: usize;
    // SAFETY: category=csr-asm read-only CSR access.
    unsafe { core::arch::asm!("csrr {}, sscratch", out(reg) v) };
    v
}

/// Write `sscratch`.
///
/// # Safety
/// Caller manages the value stored in `sscratch` (used as per-hart pointer).
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn write_sscratch(v: usize) {
    // SAFETY: category=csr-asm caller owns the sscratch convention.
    unsafe { core::arch::asm!("csrw sscratch, {}", in(reg) v) };
}

/// Write `sie` (supervisor interrupt-enable).
///
/// # Safety
/// Enabling interrupts at the wrong time can cause re-entrant trap handling.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn write_sie(v: usize) {
    // SAFETY: category=csr-asm caller is responsible for interrupt-enable timing.
    unsafe { core::arch::asm!("csrw sie, {}", in(reg) v) };
}

/// Enable supervisor external and timer interrupts. Nothing calls this: the kernel calls `enable_external_interrupt`.
///
/// # Safety
/// Must only be called after `stvec` is installed and the trap handler is ready.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn enable_interrupts() {
    // SEIE (bit 9) | STIE (bit 5) | SSIE (bit 1)
    // SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
    unsafe { write_sie(0x222) };
    // Set SIE bit in sstatus to globally enable S-mode interrupts.
    // SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
    let s = unsafe { read_sstatus() };
    // SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
    unsafe { write_sstatus(s | (1 << 1)) }; // SIE = bit 1
}

/// Enable only the supervisor external interrupt (SEIE, bit 9).
///
/// RFC-0.25-001: deliberately narrower than `enable_interrupts` (which also
/// sets STIE/SSIE). This kernel has never enabled the timer interrupt
/// before — `sie` has been `0` since boot on every prior milestone — and
/// turning STIE on as a side effect of bringing up the external-interrupt
/// plane would silently activate RFC 037's dormant timer-preemption path
/// kernel-wide, on every existing QEMU profile, which is not this RFC's
/// scope to change.
///
/// # Safety
/// Must only be called after `stvec` is installed, the trap handler is
/// ready, and `sscratch` points at a valid scratch record.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn enable_external_interrupt() {
    // SEIE = bit 9 only.
    // SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
    unsafe { write_sie(1 << 9) };
    // SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
    let s = unsafe { read_sstatus() };
    // SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
    unsafe { write_sstatus(s | (1 << 1)) }; // SIE = bit 1
}

// ── M-mode CSRs (only accessible from M-mode shim) ──────────────────────────

/// Write `mstatus`.
///
/// # Safety
/// Must be called from M-mode only.
#[inline]
// SAFETY: category=csr-asm `mstatus` is an M-mode CSR: called only from the M-mode entry code, before S-mode starts.
pub unsafe fn write_mstatus(v: usize) {
    // SAFETY: category=csr-asm M-mode shim context; caller upholds M-mode invariants.
    unsafe { core::arch::asm!("csrw mstatus, {}", in(reg) v) };
}

/// Write `medeleg` (machine exception delegation).
///
/// # Safety
/// Delegating the wrong exceptions to S-mode can break kernel trap handling.
#[inline]
// SAFETY: category=csr-asm `medeleg` is an M-mode CSR: called only from the M-mode entry code, before S-mode starts.
pub unsafe fn write_medeleg(v: usize) {
    // SAFETY: category=csr-asm caller selects only safe-to-delegate exception bits.
    unsafe { core::arch::asm!("csrw medeleg, {}", in(reg) v) };
}

/// Write `mideleg` (machine interrupt delegation).
///
/// # Safety
/// Delegating the wrong interrupts can break timer and IPI handling.
#[inline]
// SAFETY: category=csr-asm `mideleg` is an M-mode CSR: called only from the M-mode entry code, before S-mode starts.
pub unsafe fn write_mideleg(v: usize) {
    // SAFETY: category=csr-asm caller selects only safe-to-delegate interrupt bits.
    unsafe { core::arch::asm!("csrw mideleg, {}", in(reg) v) };
}

/// Write `mcounteren`: which counters S-mode may read.
///
/// RFC-0.42-002: bit 1 (`TM`) lets S-mode execute `rdtime`. With `-bios none` nothing
/// before the kernel sets it, and an S-mode `rdtime` with it clear is an illegal
/// instruction. **It governs reading the counter only** -- it enables no interrupt,
/// and `sie`/`STIE` are not touched.
///
/// # Safety
/// Must be called from M-mode.
#[inline]
// SAFETY: category=csr-asm CSR access is valid in M-mode; register name is correct for riscv64gc.
pub unsafe fn write_mcounteren(v: usize) {
    // SAFETY: category=csr-asm M-mode shim context; the bits written only permit reads of counters.
    unsafe { core::arch::asm!("csrw mcounteren, {}", in(reg) v) };
}

/// Read the `time` CSR: the same free-running counter as the CLINT's `mtime`.
///
/// # Safety
/// S-mode needs `mcounteren.TM` set (see [`write_mcounteren`]); otherwise this traps
/// as an illegal instruction.
#[inline]
// SAFETY: category=csr-asm read-only CSR, no side effects.
pub unsafe fn read_time() -> u64 {
    let v: u64;
    // SAFETY: category=csr-asm read-only CSR, no side effects.
    unsafe { core::arch::asm!("csrr {}, time", out(reg) v) };
    v
}

/// Write `mepc` (machine exception program counter).
///
/// # Safety
/// `v` must point to the S-mode entry function.
#[inline]
// SAFETY: category=csr-asm `mepc` is an M-mode CSR: called only from the M-mode entry code, before S-mode starts.
pub unsafe fn write_mepc(v: usize) {
    // SAFETY: category=csr-asm caller provides the valid S-mode entry address.
    unsafe { core::arch::asm!("csrw mepc, {}", in(reg) v) };
}

/// Execute `mret` to return from M-mode to the privilege level encoded in `mstatus.MPP`.
///
/// # Safety
/// `mepc` and `mstatus.MPP` must be correctly set up before calling this.
/// This function does not return; control transfers to `mepc`.
#[inline]
// SAFETY: category=csr-asm `mret` is an M-mode instruction: used once, at the end of the M-mode entry code.
pub unsafe fn mret() -> ! {
    // SAFETY: category=csr-asm caller has correctly set mepc (S-mode entry) and mstatus.MPP = S.
    unsafe {
        core::arch::asm!("mret", options(noreturn));
    }
}

/// Write `pmpaddr0` (Physical Memory Protection address register 0).
///
/// # Safety
/// Must be called from M-mode.  Incorrect values can lock out all memory access.
#[inline]
// SAFETY: category=csr-asm `pmpaddr0` is an M-mode CSR: called only from the M-mode entry code, before S-mode starts.
pub unsafe fn write_pmpaddr0(v: usize) {
    // SAFETY: category=csr-asm caller is in M-mode and chooses the address range.
    unsafe { core::arch::asm!("csrw pmpaddr0, {}", in(reg) v) };
}

/// Write `pmpcfg0` (Physical Memory Protection configuration register 0).
///
/// # Safety
/// Must be called from M-mode.  Incorrect values can lock out all memory access.
/// Once a PMP entry is locked (L-bit set) it cannot be changed until reset.
#[inline]
// SAFETY: category=csr-asm `pmpcfg0` is an M-mode CSR: called only from the M-mode entry code, before S-mode starts.
pub unsafe fn write_pmpcfg0(v: usize) {
    // SAFETY: category=csr-asm caller is in M-mode and chooses the permissions of the range.
    unsafe { core::arch::asm!("csrw pmpcfg0, {}", in(reg) v) };
}

/// Execute `sfence.vma` to flush the TLB after page table modifications.
#[inline(always)]
// SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
pub unsafe fn sfence_vma() {
    // SAFETY: category=csr-asm CSR access is valid in S-mode; register name is correct for riscv64gc.
    unsafe {
        core::arch::asm!("sfence.vma", options(nostack));
    }
}
