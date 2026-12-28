<p align="center">
  <img src="https://raw.githubusercontent.com/nabbisen/fjell-os/0.56.0/assets/logo.png" alt="Fjell OS" width="180">
</p>

# Fjell OS

> **Every authority is explainable. Every update is verifiable. Every failure is
> recoverable.**

A capability-based microkernel for high-assurance edge and fleet nodes, written
in Rust (2024 edition) for `riscv64gc-unknown-none-elf`.

**This crate is the project's entry point on crates.io.** Fjell OS is an
operating system, not a library — you cannot depend on it to get an OS. What
this crate offers is a place to start reading, and a re-export of the one part
of the project that *is* a library: the stable ABI surface, as
[`fjell_os::abi`](https://docs.rs/fjell-os/latest/fjell_os/abi/).

## Where to go

| | |
|---|---|
| **Source** | <https://github.com/nabbisen/fjell-os> |
| **Changelog** | [`CHANGELOG.md`](https://github.com/nabbisen/fjell-os/blob/main/CHANGELOG.md) |
| **Roadmap** | [`ROADMAP.md`](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md) |
| **RFCs** | [`rfcs/`](https://github.com/nabbisen/fjell-os/tree/main/rfcs) — every design decision, with its review record |
| **Known limitations** | [`docs/src/releasing/v1-limitations.md`](https://github.com/nabbisen/fjell-os/blob/main/docs/src/releasing/v1-limitations.md) |
| **Errata register** | [`rfcs/ERRATA.md`](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md) — where every known divergence is recorded |
| **ABI crate** | [`fjell-abi`](https://crates.io/crates/fjell-abi) |

## Status — read this before depending on anything here

**Fjell OS is v0 software under active development. v1.0 is explicitly not in
view**, and functional advancement precedes any v1.0 consideration.

It runs on QEMU `virt`. It has never been booted on physical hardware — the
StarFive VisionFive 2 profile is provisional and unvalidated on silicon.

Neither this crate nor `fjell-abi` is yet intended as a stable dependency for
outside consumers. They are published so the project is findable and its ABI
surface inspectable.

**New at 0.54, and worth knowing before you put state on a node:** the boot now
reads the state store before it writes anything to it, and **refuses to format a
store it cannot parse** — it reports what it found, by line, and stops. That is
the safe answer to a damaged disk, and it has a cost this page would rather state
than let you discover: **nothing in Fjell repairs a store**, and the shipped image
carries no authority to destroy one on command, so a node in that state does not
come up by itself. It returns to service only on a disk it may format — which
loses the old store. The playbook, including what the refusal looks like in a
serial log, is
[§3.8 of the recovery guide](https://github.com/nabbisen/fjell-os/blob/main/docs/src/operations/recovery-guide.md).

**New at 0.55:** the boot now reads the boot-control block before it writes one. A
block it can read is kept, not replaced with a constant as it was before; a block
of a version it does not implement is left alone too, and the node's `bootctl`
then refuses to answer about A/B state and says why. Six test tiers boot a disk
in each of those states. `cargo xtask disk explain` reads a node's image and
says what the boot would do with it, without booting it.

**New at 0.56:** the boot-control block now carries a change into the next boot. The
try a boot spends, and the confirmation a healthy boot earns, are written back to
the disk — the whole block, at a higher generation, to the mirror that is not the
newest first and then to the newest — and the next boot reads what was written.
**So every boot that has a usable block now writes to the disk**; at 0.55 a boot
that kept its store did not. If power is lost between the two mirrors, or part-way
through the first, the next boot selects the intact one without an operator, and
a write-back never starts with the only good copy. A copy of a version it does not
implement, or one that could not be read, is not written over, and then the block
is not written back at all. `storaged`, which owns the disk, refuses a write to
any sector its caller may not write: `bootctl` may write the two boot-control sectors
and nothing else. **What it still does not do:** there is one kernel image and nothing
stages a second slot, so no node rolls back on its own.

## What the project is for

Fjell is for operators who need to answer three questions about every node in a
fleet. **They are the goal. None is fully answered today:**

- **What is running?** The kernel measures the service images it starts. Its own
  image is not measured, and the node verifies no signature over either.
- **Who authorised it?** Authority is held as capabilities the kernel checks, and what
  is granted and revoked is recorded. The record is on the console for one boot, and
  does not survive a power cycle.
- **How do I recover?** The boot refuses a damaged store rather than overwrite it, and
  survives an interrupted boot-control write. A node cannot be updated yet, and most of
  the recovery guide describes fleet tools that were never built.

Not for general-purpose servers, desktop environments, or POSIX workloads. See
the [v1.0 non-goals](https://github.com/nabbisen/fjell-os/blob/main/docs/src/releasing/v1-non-goals.md).

## How the project verifies itself

Every release must pass a set of mechanical gates, a manual review and a
49-tier test suite, and every divergence between what a document claims and
what shipped is recorded in the errata register rather than fixed silently.

That register currently carries **6 accepted limitations and 2 open** — including
several found by auditing the verification tooling itself, which turned out to
have instruments that reported success without checking. See
[`docs/src/assurance/instrument-audit-closeout.md`](https://github.com/nabbisen/fjell-os/blob/main/docs/src/assurance/instrument-audit-closeout.md).

## Licence

Apache-2.0.
