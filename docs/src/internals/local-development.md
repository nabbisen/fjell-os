# Local Development

**Read against the tree at:** 0.57

What to install, and the commands to build, run and test. For a first run, follow the [Quick Start](../tutorials/quick-start.md). Before you change something, read
[Contributing](https://github.com/nabbisen/fjell-os/blob/main/.github/CONTRIBUTING.md).

## What to install

| Tool | Version | Needed for |
|---|---|---|
| Rust | 1.100.0 (pinned exactly) | Everything |
| `ld.lld` and an `objcopy` | any | The kernel and the services |
| `qemu-system-riscv64` | any that runs | Starting a node, and the tests in the emulator |
| `mdbook` | 0.5.4 | Building this book |
| `verus` | [pinned exactly](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.lock) | The formal proofs. **Only a release needs it** |

### Rust

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup toolchain install 1.100.0
```

`rust-toolchain.toml` names the version, the target and the components. `rustup` reads it and adds what is missing when you first run `cargo` in the repository. Rust from `apt` cannot build the kernel: its package lacks `library/Cargo.lock`.

### QEMU and the linker

```sh
sudo apt install qemu-system-misc lld llvm     # Ubuntu, Debian
sudo pacman -S qemu-system-riscv lld llvm      # Arch Linux
```

- `llvm` brings `llvm-objcopy`. To use another one, name it in the variable `FJELL_OBJCOPY`.
- **On macOS nobody has tried it.** You need `ld.lld` and `llvm-objcopy` on the `PATH`, and `timeout` from the GNU coreutils, which the tests call.

## Build

| Command | What it builds |
|---|---|
| `cargo xtask build` | **Everything that a node runs:** the services, and then the kernel with the services in it |
| `cargo xtask host-check` | Nothing. It checks that every crate compiles which can be checked on the host, services included |
| `cargo build` | The libraries, for the host |

For the kernel alone, name the crate **and** the target. With one of the two, the build fails:

```sh
cargo check --package fjell-kernel --target riscv64gc-unknown-none-elf
```

`cargo xtask build` writes the services to `crates/fjell-kernel/prebuilt/`, which is in git. If you changed a service, commit its new image and [record its digest again](../releasing/reproducibility.md).

## Run and test

| Command | What it does | Time |
|---|---|---|
| `cargo xtask qemu` | Starts a node, and you watch. **Ctrl-A, then X, ends it** | |
| `cargo xtask qemu-test m8` | Starts a node, and judges its start | 1 minute |
| `cargo xtask qemu-negative capability` | One test in the emulator. Without a name, it lists all ([how they work](./qemu-tests.md)) | 1 minute |
| `cargo test -p fjell-cap` | The tests of one crate | |
| `cargo xtask test-all --no-qemu` | All tests on the host | 20 seconds |
| `cargo xtask test-all` | All tests, with every one in the emulator. The machine is busy all that time | 50 minutes |
| `cargo xtask consistency-check --all` | Compares documents, tables and code with each other | seconds |

The times are without the first build. `cargo xtask --help` lists every command, and each one explains itself with `--help`. To follow a start in a debugger, see [Developer Modes](../dev/modes.md).

## This book

```sh
cargo install mdbook --version 0.5.4 --locked
mdbook serve docs --open
```

## Verus (Gate 10)

You do not need the prover to build or to test. Without it, `cargo xtask verus-check` runs the ordinary tests of the same functions, and says `CONFORMANCE-ONLY`: nothing was proved. **A release needs a real run.**

How to install the version that is pinned is in [`verification/verus/TOOLCHAIN.md`](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.md), and how to work on a proof in [Working with Proofs](../assurance/proofs/working-with-proofs.md).

## Where things are

| Directory | What is there |
|---|---|
| `crates/` | The system: kernel, services, drivers, formats, libraries, and `fjell-tools`, which is `cargo xtask` ([list](../architecture/overview.md#where-the-code-is)) |
| `tools/` | The checks that read the source: unsafe code, device access, interfaces, documents |
| `tests/` | `qemu/profiles/`: one file for each test in the emulator. `evidence/`: logs that a record relies on. `abi/`, `syscall/`, `repro/`: what a check compares with. `runs/`: the logs of your own runs, not in git |
| `fuzz/`, `benches/` | Fuzz targets, in a workspace of their own, and benchmarks |
| `verification/verus/` | The proofs, and the version of the prover |
| `examples/` | A capability manifest, and the code that the SDK pages show |
| `platform/` | The description of a board. Nothing reads it yet |
| `docs/` | This book |
| `rfcs/` | What was decided, and why. `ERRATA.md` lists where a document was wrong |
| `releases/` | One record for each release |
