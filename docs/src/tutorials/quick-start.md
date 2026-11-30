# Quick Start

**Goal:** reach `TEST:M8:PASS` on a QEMU RISC-V node in five minutes.

## Prerequisites

Ubuntu 24.04 (or compatible), x86_64 host.

```bash
# Rust, through rustup. Do not install Rust from apt: Ubuntu's `rust-src`
# package ships the standard library's source without its `Cargo.lock`, and
# this kernel is built with `-Z build-std`, which needs both. An apt
# toolchain fails with
#   error: ".../library/Cargo.lock" does not exist, unable to build with
#          the standard library
# which is the error that kept this project's CI red for four months
# (ERRATA E-041). rustup is the only path that works.
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup toolchain install 1.100.0 \
    --component rust-src \
    --target riscv64gc-unknown-none-elf

# The linker and binary tools the kernel build needs. `ld.lld` is in the
# `lld` package, not `llvm`; `llvm` provides llvm-objcopy and llvm-nm.
# These are not Rust, so apt is the right source for them.
sudo apt install lld llvm
# QEMU with the riscv64 system emulator (package: qemu-system-misc)
sudo apt install qemu-system-misc
qemu-system-riscv64 --version   # any version that runs; see the note below
```

**No QEMU version is required, and this guide deliberately does not name one.**
It used to say *"expect 8.2.x"*, which **failed on a correct installation** once
distributions moved on — the check made a working setup look broken, which is
worse than no check. There is no known version floor: CI runs whatever
`ubuntu-24.04` ships (8.2.x) and this project's own development machine runs
11.1.3, and the QEMU tiers pass on both. Every run **records** the emulator it
used, in `tests/qemu/artifacts/<profile>/runs/<id>/run-info.txt`
(`emulator = QEMU emulator version …`), so the version that produced a result is
always recoverable from the result. If `qemu-system-riscv64` runs at all, continue.

Once you have cloned the repository, `rust-toolchain.toml` is what decides
the toolchain: rustup reads it and installs the exact version, components
and target the project declares, so the version above is a starting point
rather than a second declaration.

## Build

```bash
git clone https://github.com/nabbisen/fjell-os
cd fjell-os
cargo xtask build
```

## Run the smoke test

```bash
cargo xtask qemu-test m8
```

The build compiles all service binaries for `riscv64gc-unknown-none-elf`,
embeds them into the kernel, and boots QEMU `virt`. Early boot output looks
like this (example from v0.20.0 era):

```text
Fjell OS kernel started.
mode: S
platform: qemu-virt
memory: detected (128 MiB)
mm: boot allocator ready
mm: frame allocator ready  (32159 free frames)
vm: sv39 enabled
trap: stvec installed
M3: capability table initialized
M3: endpoint table initialized
...
TEST:M8:PASS
```

The xtask exits successfully when the `TEST:M8:PASS` marker is matched:

```text
[xtask] profile `smoke-m8` PASS (1 marker(s) matched) ✓
```

## Where to go next

- Run the **host** tiers, which are fast: `cargo xtask test-all --no-qemu`
  (host tests, property tests, audits, reproducibility) — **about 20 seconds.**
- Run the full local gate only when you want it: `cargo xtask test-all` adds all
  32 QEMU tiers and takes **about 35 minutes of continuous emulation**, which will
  keep a laptop's fans up throughout. The QEMU tiers are **99 %** of that time; the
  host tiers above are the other 1 %. Nothing in this guide needs the full run.
- Write your first service: [Writing a Service](../sdk/writing-a-service.md).
- Understand what just booted: [Architecture Overview](../architecture/overview.md).
