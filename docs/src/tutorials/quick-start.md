# Quick Start

**Read against the tree at:** 0.57

Build Fjell OS, start it in the QEMU emulator, and see it finish its start. The commands are for Ubuntu 24.04 and Arch Linux. For more see [Local Development](../internals/local-development.md#qemu-and-the-linker).

## 1. Install the tools

```bash
# Rust, with rustup. Skip the first command if you have rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup toolchain install 1.100.0 \
    --component rust-src \
    --target riscv64gc-unknown-none-elf

# The linker and the binary tools, and the emulator
sudo apt install lld llvm qemu-system-misc        # Ubuntu, Debian
sudo pacman -S lld llvm qemu-system-riscv         # Arch Linux

qemu-system-riscv64 --version
```

- **Do not install Rust with `apt`.** Its package lacks a file that the kernel build needs.
- Any version of QEMU that prints its number will do. The tests ran on 8.2 to 11.2.

## 2. Build

```bash
git clone https://github.com/nabbisen/fjell-os
cd fjell-os
cargo xtask build
```

This builds the services and puts them into the kernel. The first time takes the longest. **It is done when the prompt comes back and no line says `error`.** A last line about `#![allow(...)]` is a count, and not a fault.

## 3. Start it

```bash
cargo xtask qemu-test m8
```

**This last line is success.** Above it stand the lines of the build, and of two more checks:

```text
[xtask] profile `smoke-m8` PASS (1 marker(s) matched) ✓
```

The test starts a node, waits until it has finished its start, stops it, and checks what it said. It takes about a minute, and shows none of the node's own output.

## 4. See what the node said

It is in `tests/qemu/artifacts/smoke-m8/serial.log`, in the folder that you cloned:

```text
Fjell OS kernel started.
mode: S
platform: qemu-virt
...
boot: service image set: 33 images, digest sha256:9fc568a3...
M4: init task ready
...
M4: cap-broker started
...
{"seq":0,"kind":"boot","arg0":0,"arg1":0,"result":0,"task":null,"tick":0}
...
M8: measurement chain ready
...
M8: attestation record checked with a public development key: it was not damaged since it was made; this does not show who made it
...
TEST:M8:PASS
```

- The lines in `{…}` are the [audit trail](../external-design/audit-observability.md): what the kernel recorded.
- Your numbers, addresses and digests differ, and so does the order of some lines. **The log goes on after `TEST:M8:PASS`,** because the node keeps running until the test stops it. To find that line: `grep -a -n TEST:M8:PASS tests/qemu/artifacts/smoke-m8/serial.log`
- Some lines say `fault(`. Here a test program does what is forbidden, and is stopped.

To watch a node yourself, run `cargo xtask qemu`. It prints more than two thousand lines and then falls silent, with no prompt. That is normal: the node has finished its start, and waits. **To leave it, press Ctrl-A, let go, and press X.** You cannot type commands to a node: it has none ([row 57](../releasing/v1-limitations.md#row-57)).

## If it does not work

| You see | The reason | What to do |
|---|---|---|
| `error: ".../library/Cargo.lock" does not exist` | Rust came from `apt` | Install it with rustup, as above |
| `[xtask] ERROR: no objcopy found.` | `llvm` is missing | Install it, as above |
| `failed to run command ‘qemu-system-riscv64’`, or `command not found` | QEMU for RISC-V is missing | Install it, as above |
| `[xtask] cargo build failed`, or `[xtask] aborting: service build failed` | The code does not compile | Read the `cargo` error above that line |
| `` [xtask] missing marker `TEST:M8:PASS` `` and ``profile `smoke-m8` FAIL — see …`` | The node did not finish its start | Read the serial log that the message names. If it is empty, QEMU did not start |
| `cargo xtask qemu` does not end | You are at the console of the node | Ctrl-A, then X |

If nothing fits, open an issue and attach the serial log.

## Where to go next

- What just started: [Architecture Overview](../architecture/overview.md).
- What it cannot do yet: [Known Limitations](../releasing/v1-limitations.md).
- Write a service of your own: [Writing a Service](../sdk/writing-a-service.md).
- Run the tests on your machine: `cargo xtask test-all --no-qemu` takes about 20 seconds after the build. With the emulator, `cargo xtask test-all` takes about 50 minutes, and your machine will be busy all that time.
