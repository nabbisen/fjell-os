<p align="center">
  <img src="assets/logo.png" alt="Fjell OS" width="180">
</p>

# Fjell OS

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Build](https://github.com/nabbisen/fjell-os/actions/workflows/ci.yml/badge.svg)](https://github.com/nabbisen/fjell-os/actions/workflows/ci.yml)
[![Version](https://img.shields.io/badge/version-0.56.0-blue.svg)](CHANGELOG.md)
[![crates.io](https://img.shields.io/crates/v/fjell-os.svg)](https://crates.io/crates/fjell-os)

**A small operating system for devices that must be able to show what they did, and who allowed it.**

The aim: *every authority is explainable, every update is verifiable, every failure is recoverable.*

> **It is not finished, and it runs in the QEMU emulator only.** A node cannot be updated yet, and its records do not survive a power cut.
> [Known Limitations](docs/src/releasing/v1-limitations.md) lists what does not work.

Current version: **0.56.0**. Version 1.0 is not in view (decided 2026-07-30). [`ROADMAP.md`](ROADMAP.md) says what comes next.

## What it is

Fjell OS is a capability-based microkernel, written in Rust for RISC-V. **It is meant to be small, verifiable, memory-safe, and fit to run for years.** The
kernel does little: it keeps programs apart, carries their messages, and checks that each has the authority for what it asks. Storage, drivers, policy and presentation are ordinary programs outside it.

It is made for operators who have to answer three questions about a node. **The answers are the goal. None is complete today:**

| Question | The idea | Today |
|---|---|---|
| **What is running?** | Everything is measured before it starts, and a signed record says what was measured | The kernel measures the programs that it starts. Nothing measures the kernel. The key that signs is a development key, which is public |
| **Who allowed it?** | A program can do only what its capabilities allow. There is no root user and no default network. Authority can be taken back at once, and every change of it leaves a record | The kernel holds this, except for two calls. What a program starts with leaves no record. The records go to the console, and are gone when the power is |
| **How do I get it back?** | An update verifies, or does not happen. A system that fails goes back to the last good one | A node cannot be updated. It does refuse to overwrite a damaged store, and it survives a power cut while it writes its boot state |

**How a person meets the system is not decided by the system.** A program says what its state *means*, and a separate program presents it. Inclusion is a main goal beside assurance: a screen, speech and braille are different
presentations of one core. Today there are two, text and braille, both on a serial console, and nobody can answer a node through either.
[What a person cannot do yet](docs/src/releasing/v1-limitations.md#accessibility-and-inclusion--what-does-not-exist-yet) is written down.

## Who it is for

Industrial gateways, sensor and edge fleets, regulated field devices, and any of these beside a person who does not use a screen.

It is **not** for general-purpose servers, desktops, or programs written for POSIX. [Non-Goals](docs/src/releasing/v1-non-goals.md) gives the reasons.

## Quick start

```bash
# Build the kernel and every service
cargo xtask build

# Boot it in QEMU, and check that it comes up
cargo xtask qemu-test m8
# → [xtask] profile `smoke-m8` PASS (1 marker(s) matched) ✓
```

This needs Rust from `rustup`, LLVM and QEMU. [Quick Start](docs/src/tutorials/quick-start.md) shows how to install them, and what to do when a step fails.

## Documentation

**Read the book: <https://nabbisen.github.io/fjell-os/>.** Its first page leads you by what you want to do. The same pages are in [`docs/src/`](docs/src/README.md).

| You want to | Read |
|---|---|
| Write a service | [Writing a Service](docs/src/sdk/writing-a-service.md) |
| Understand the design | [Architecture Overview](docs/src/architecture/overview.md) |
| Know what it promises, and what holds today | [Requirements](docs/src/requirements/requirements-definition.md), and [how far they are met](docs/src/requirements/requirements-status.md) |
| Judge its security | [Threat Model](docs/src/security/threat-model-v1.md) — 26 in-scope threats |
| Know why something is as it is | [Decisions](docs/src/adr/README.md) — 44 architecture decision records (34 current, 10 superseded); [RFCs](rfcs/README.md) — 264 files in `done/` |
| See how near 1.0 is | [Readiness for 1.0](docs/src/releasing/v1-readiness.md) — 36 DONE, 3 IN PROGRESS, 20 DEFERRED, 0 OPEN |
| Contribute, or report a vulnerability | [Contributing](.github/CONTRIBUTING.md), [Security Policy](.github/SECURITY.md) |

## How it is checked

| | |
|---|---|
| Unsafe discipline | 372 classified sites in all crates. Each has a category and a written reason (`cargo run -p fjell-unsafe-audit` checks that) |
| MMIO discipline | 43 sites. Each access to a device is classified and explained |
| Outside code | None on a node. Only the tools on the host use crates from outside this repository |
| Proofs | The main rules for capabilities and leases, and the choice that the boot makes, are proved with Verus. [Proof Policy](docs/src/assurance/proofs/proof-gate-policy.md) says which proofs a release needs |
| Tests | Every push boots the system in QEMU many times, also with damaged disks and power cuts. [Tests in the Emulator](docs/src/internals/qemu-tests.md) |
| Mistakes | Every known difference between what a document says and what was built is in [the errata register](rfcs/ERRATA.md) |

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
