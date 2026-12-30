# Quick Start

**Read against the tree at:** 0.57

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
`ubuntu-24.04` ships (8.2.x) and this project's own development machine has run 11.1.3 to 11.2.0 (each run records its own), and the QEMU tiers pass on both. Every run **records** the emulator it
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
embeds them into the kernel, and boots QEMU `virt`. The command prints only `[xtask]` lines; the boot lines go to
`tests/qemu/artifacts/smoke-m8/serial.log`, and the command shows a serial tail only when the run fails. Early boot output in that file looks like
this — copied from a real run at **0.51.0**, not retyped:

```text
Fjell OS kernel started.
mode: S
platform: qemu-virt
mm: device tree at 0x87e00000 (5044 bytes)
memory: detected (128 MiB)
mm: boot allocator ready
mm: kernel image and stack reserved [0x80000000, 0x804c3000)
mm: device tree reserved
mm: frame allocator ready  (31035 free frames)
vm: sv39 enabled
trap: stvec installed
M3: capability table initialized
...
TEST:M8:PASS
```

**Your output will differ from that, and differing is not a fault.** The free-frame
count moves whenever the kernel image's size changes, the addresses depend on the
build, and lines are added as the kernel gains boot steps — this block carried a
v0.20.0 example until 0.51 that was three lines short and about 1,100 frames off,
which is a difference a newcomer could easily read as their own mistake. **Two
things actually matter:** the first line appears, and the run ends with the marker.
Everything between them is detail that changes release to release.

The xtask exits successfully when the `TEST:M8:PASS` marker is matched:

```text
[xtask] profile `smoke-m8` PASS (1 marker(s) matched) ✓
```

## If it does not work

Every symptom below is a message one of these commands really prints; none is
invented. A newcomer whose **first** command fails should have help at hand, so
this table is here and not further on.

| What you see | What it means | What to do |
|---|---|---|
| `error: ".../library/Cargo.lock" does not exist` | Rust came from `apt`, not rustup — the `-Z build-std` case the Prerequisites explain (**E-041**) | Install via rustup, as above. An apt toolchain cannot be made to work |
| `[xtask] ERROR: no objcopy found.` | `llvm` is missing | The command lists the package for several distributions — on Ubuntu, `sudo apt install llvm`. Or point `FJELL_OBJCOPY` at one |
| `[xtask] cargo build failed` / `[xtask] aborting: service build failed` | A genuine compile error, in the kernel or a service | Read the `cargo` error above the line; it is not a setup problem |
| `qemu-system-riscv64: command not found` | QEMU's riscv64 emulator is missing | `sudo apt install qemu-system-misc` — the package name does not contain "riscv" |
| `` [xtask] missing marker `TEST:M8:PASS` in … ``, then `profile `smoke-m8` FAIL — see …` and a serial tail | The kernel booted but did not reach the marker | Read the serial log the command names. If the last line is early boot, it is the kernel; if there is no output at all, it is QEMU |
| `cargo xtask qemu` starts and never returns | You are at the emulator's console | **Ctrl-A, then X.** The launch line says so. (`qemu-test`, which this guide runs, has no console: it stops QEMU itself after at most a minute) |

If none of these fits, the serial log is the evidence: every run writes one under
`tests/qemu/artifacts/<profile>/`, and that file — not the terminal — is what to
read first, and what to attach if you ask.

## Where to go next

- Run the **host** tiers, which are fast: `cargo xtask test-all --no-qemu`
  (host tests, property tests, audits, reproducibility) — **about 20 seconds.**
- Run the full local gate only when you want it: `cargo xtask test-all` adds all
  the QEMU tiers (`cargo xtask test-all` lists them) and takes **most of an hour of continuous emulation**, which will
  keep a laptop's fans up throughout. The QEMU tiers are about **99 %** of that time; the
  host tiers above are the other 1 %. Nothing in this guide needs the full run.
- Write your first service: [Writing a Service](../sdk/writing-a-service.md).
- Understand what just booted: [Architecture Overview](../architecture/overview.md).
