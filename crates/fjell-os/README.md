<p align="center">
  <img src="https://raw.githubusercontent.com/nabbisen/fjell-os/0.56.0/assets/logo.png" alt="Fjell OS" width="180">
</p>

# Fjell OS

**A small operating system for devices that must be able to show what they did, and who allowed it.** It is a
capability-based microkernel, written in Rust for RISC-V (`riscv64gc-unknown-none-elf`).

The aim: *every authority is explainable, every update is verifiable, every failure is recoverable.*

**This crate is where to start reading.** Fjell OS is an operating system and not a library, so you cannot depend on a
crate to get it. This crate has the links, and re-exports the one part that is a library: the interface between the
kernel and the programs, as [`fjell_os::abi`](https://docs.rs/fjell-os/latest/fjell_os/abi/).

## Read this first

**Fjell OS is at version 0 and is not finished. Version 1.0 is not in view.** Neither this crate nor `fjell-abi` is meant
as a stable dependency yet. They are published so that the project can be found and its interface can be read.

- **It runs in the QEMU emulator only.** It has never been started on a real board. The profile for the StarFive
  VisionFive 2 is provisional.
- **A node cannot be updated.** There is one kernel image, nothing prepares a second one, and no node goes back to an
  earlier system.
- **Its keys are development keys, and they are public.** What a node signs does not show that it is authentic.
- **Its records go to the console and are lost when the power is.**
- **A store that the boot cannot read is not repaired.** The boot refuses to overwrite it, says what it found, and stops.
  The node works again only with a disk that the boot may format, and then the old store is lost.
  [What to do](https://github.com/nabbisen/fjell-os/blob/main/docs/src/operations/recovery-guide.md).
- **Every boot writes to the disk**, to keep its boot state. A power cut while it writes leaves a copy that the next boot
  can use.

[Known Limitations](https://github.com/nabbisen/fjell-os/blob/main/docs/src/releasing/v1-limitations.md) has the whole
list. [`CHANGELOG.md`](https://github.com/nabbisen/fjell-os/blob/main/CHANGELOG.md) says what each release changed.

## Where to go

| | |
|---|---|
| **The book** | <https://nabbisen.github.io/fjell-os/> |
| **Source** | <https://github.com/nabbisen/fjell-os> |
| **What comes next** | [`ROADMAP.md`](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md) |
| **Why it is as it is** | [`rfcs/`](https://github.com/nabbisen/fjell-os/tree/main/rfcs): every change of the design, with its reasons |
| **What is known to be wrong** | [`rfcs/ERRATA.md`](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md) |
| **The interface** | [`fjell-abi`](https://crates.io/crates/fjell-abi) |

## What it is for

An operator has to answer three questions about a node. **The answers are the goal. None is complete today:**

- **What is running?** The kernel measures the programs that it starts. Nothing measures the kernel, and the node checks
  no signature over either.
- **Who allowed it?** A program can do only what its capabilities allow. The kernel records each one that is given or
  taken back later, and not the ones that a program starts with. The records last for one boot.
- **How do I get it back?** The boot refuses to overwrite a damaged store, and survives a power cut while it writes its
  boot state. That is all so far.

It is not for general-purpose servers, desktops, or programs written for POSIX.
[Non-Goals](https://github.com/nabbisen/fjell-os/blob/main/docs/src/releasing/v1-non-goals.md) gives the reasons.

## How it is checked

A release needs mechanical gates to pass, a review by somebody who did not prepare it, and a 50-tier test suite. When a document and the code
turn out to differ, that is recorded in the errata register, and not corrected in silence. The register currently carries
**10 accepted limitations and 11 open**.

## Licence

Apache-2.0.
