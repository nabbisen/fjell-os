# ADR-v0.5-003 — Architecture Boundary via Monomorphised Trait

**Status:** Accepted  
**Date:** 2026-05-19 (v0.5.0, RFC v0.5-003)

**Read against the tree at:** 0.57

> **As built, 0.57.** Holds: nothing of the decision is carried out: the kernel's architecture code is in `crates/fjell-kernel/src/arch/riscv64/`, and the three crates under `crates/arch/` are stubs that nothing imports. Never built: the `Arch` trait, moving the code, `ActiveArch` in `fjell-arch` (it is declared in each arch crate and used by nothing), the confinement of intrinsics to `fjell-arch-riscv64`, and an arm64 target. Current: [kernel](../external-design/kernel.md).

**As built (0.57):** the decision stands and has not been carried out. The kernel's architecture code is in
`crates/fjell-kernel/src/arch/riscv64/`; the three crates under `crates/arch/` are stubs, and nothing outside them imports
`fjell-arch`.

## Context

All RISC-V-specific code was scattered through `fjell-kernel`, `fjell-arch`, and
various services.  Adding ARM64 would require auditing and forking large sections.

## Decision

Define an `Arch` trait in `fjell-arch` (arch-neutral crate).  All arch-specific code
moves into `fjell-arch-riscv64` and `fjell-arch-arm64` (stub for now).  The kernel
and services import `fjell-arch` only; they never import RISC-V crate names directly.

The trait is monomorphised at compile time via a top-level `type ActiveArch = ...`
alias in `fjell-arch`, so there is no vtable overhead.

## Consequences

- Second-platform preparation is a crate boundary, not a grep-and-edit.
- Unsafe RISC-V intrinsics are confined to `fjell-arch-riscv64`.
- `fjell-arch-arm64` compiles as a stub today; it becomes a build target in v0.6+.
