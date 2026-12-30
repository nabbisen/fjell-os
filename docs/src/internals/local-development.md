# Local Development

**Read against the tree at:** 0.57

## Prerequisites

| Tool | Version | Purpose |
|---|---|---|
| Rust | 1.100.0 (pinned exactly) | Kernel and all service crates |
| `riscv64gc-unknown-none-elf` target | — | Bare-metal kernel cross-build |
| `qemu-system-riscv64` | any version that runs (no floor is known: see the [Quick Start](../tutorials/quick-start.md)) | Boot, smoke, and negative tests |
| `ld.lld` (LLVM linker) | any | Cross-linker for the kernel |
| `verus` | pinned exactly — see [`verification/verus/TOOLCHAIN.lock`](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.lock) | **Required to cut a release** (Gate 10); not needed to build or test |

**On Verus, precisely, because the distinction matters when provisioning a
machine:** it is **not needed to build or test Fjell** — `verus-check` falls
back to conformance-only mode when `verus` is absent, and nothing in the test
suite requires it. It **is required to cut a release**: Gate 10 of
`release-rehearsal` is release-required, **conformance-only is explicitly not
accepted as proof**, and the rehearsal exits non-zero without a real prover
PASS. So "optional" is true for a contributor and false for a release machine.
See [Verus](#verus-gate-10) below.

---

## Install Rust

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup toolchain install 1.100.0
rustup target add riscv64gc-unknown-none-elf
```

*`rust-src` is not listed here and does not need to be: `rust-toolchain.toml`
declares it as a component, so rustup installs it the first time you run cargo
inside the clone. The [Quick Start](../tutorials/quick-start.md) names it
explicitly and explains the `-Z build-std` error you get without it (**E-041**),
which is worth reading once.*

---

## Install QEMU and the linker

The kernel build requires `ld.lld` **and an `objcopy`**; the test harness
requires `qemu-system-riscv64`. The disk image is created in pure Rust — no
external `qemu-img` is needed.

**`objcopy` is why `llvm` is in the list below**: `cargo xtask build` flattens
each service ELF with the first of `$FJELL_OBJCOPY`, `llvm-objcopy`,
`riscv64-unknown-elf-objcopy`, `llvm-objcopy-{18,17,16,15}` that it finds
(`crates/fjell-tools/src/qemu.rs`), and on a clean Ubuntu 24.04 with only `lld`
installed **none of those exists**, so the build fails at the first service.

### Ubuntu / Debian

```sh
sudo apt-get install qemu-system-misc lld llvm
```

### Arch Linux

```sh
sudo pacman -S qemu-system-riscv lld llvm
```

### macOS (Homebrew)

```sh
brew install qemu llvm
# add LLVM bin to PATH so ld.lld is found:
export PATH="$(brew --prefix llvm)/bin:$PATH"
```

---

## Build

### Host crates (services and tools)

```sh
cargo xtask host-check # every crate the host can check, the services included
cargo check            # the host libraries: `default-members` in the root Cargo.toml
cargo build            # the same set, built
cargo test --package fjell-cap
cargo test --package fjell-ipc
cargo test --package fjell-audit-format
```

The kernel and the services are not in `default-members`, because they build for
RISC-V only. `cargo xtask host-check` can still type-check the services on the host.

### Kernel (RISC-V cross-compile)

```sh
cargo check --package fjell-kernel --target riscv64gc-unknown-none-elf
cargo build --package fjell-kernel --target riscv64gc-unknown-none-elf --release
```

> **Common mistake:** `--package` and `--target` must always be supplied
> together for the kernel.
>
> ```sh
> # Wrong — builds every default member for RISC-V, and fails on the ones that use std
> cargo build --target riscv64gc-unknown-none-elf
>
> # Wrong — builds the kernel for the host, and fails on the RISC-V arch module
> cargo build --package fjell-kernel
>
> # Correct
> cargo build --package fjell-kernel --target riscv64gc-unknown-none-elf --release
> ```

### Full kernel + services (recommended)

```sh
cargo xtask build
```

This compiles all services for RISC-V, runs `objcopy`, and compiles the
kernel with the service binaries embedded.

---

## Run in QEMU

```sh
cargo xtask qemu            # interactive (exit with Ctrl-A then X)
cargo xtask qemu-test m8    # smoke test, non-interactive
```

---

## Test suite

### Host tiers only (fast, no QEMU)

```sh
cargo xtask test-all --no-qemu
```

### Full suite including QEMU

```sh
cargo xtask test-all
```

### Individual negative profiles

```sh
cargo xtask qemu-negative capability
cargo xtask qemu-negative ipc
# ... see tests/qemu/profiles/ for all categories
```

### Release rehearsal (all mechanical gates)

```sh
cargo xtask release-rehearsal
```

---

## Documentation

```sh
# one-time: the mdBook version pinned in docs/MDBOOK.lock (see `[mdbook] version`)
cargo install mdbook --version 0.5.4 --locked
cd docs && mdbook serve --open
```

---

## Verus (Gate 10)

Verus runs the formal proof checks for the three pilot targets
(capability, lease, boot-control). It is **never** required to build or
test Fjell — `verus-check` falls back to conformance-only mode if `verus`
is not on `PATH`. **Gate 10 of `release-rehearsal` requires a real prover
PASS, so a release cannot be cut without it**, and conformance-only does not
count.

**The pinned version and the install recipe live in
[`verification/verus/TOOLCHAIN.md`](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.md),
and this page deliberately does not repeat them:** a copy drifts, and Gate 10
rejects a prover whose version does not match the pin.

---

## Workspace layout

```
fjell-os/
├── Cargo.toml                  workspace root
├── .cargo/config.toml          xtask alias + RISC-V linker settings
├── crates/
│   ├── arch/                   three stub crates (fjell-arch, -riscv64, -arm64); the
│   │                           kernel's own arch code is crates/fjell-kernel/src/arch/riscv64/
│   ├── drivers/                hardware device drivers (UART, virtio-blk, virtio-net)
│   ├── formats/                data schema crates — *-format
│   ├── services/               RISC-V runtime programs — *d, the test services and helpers
│   ├── fjell-kernel/           the kernel
│   │   ├── .cargo/config.toml  QEMU runner
│   │   ├── link.ld
│   │   └── src/
│   ├── fjell-abi/              stable ABI types
│   ├── fjell-cap/              capability model (host-testable)
│   ├── fjell-ipc/              IPC state machine (host-testable)
│   ├── fjell-lease/            the lease table (host-testable; the kernel wakes what it revokes)
│   ├── fjell-task/             task table, ready queue, milestone queries (host-testable)
│   ├── fjell-user-ptr/         user-pointer validation (host-testable)
│   ├── fjell-syscall/          userspace syscall wrappers
│   ├── fjell-service-api/ …    and the other crates/fjell-* libraries
│   └── fjell-tools/            the xtask build and test driver
├── tools/                      host-side checks (unsafe audit, ABI snapshot, consistency check, …)
├── docs/
│   ├── src/                    mdBook source (rendered docs)
│   ├── book.toml, MDBOOK.lock  the book's configuration and its pinned mdBook
│   └── theme/
├── rfcs/                       RFC documents
├── tests/
│   ├── qemu/                   QEMU profile definitions and artifacts
│   └── repro/                  reproducibility check baselines
└── verification/
    └── verus/                  Verus targets, TOOLCHAIN.lock, guides
```
