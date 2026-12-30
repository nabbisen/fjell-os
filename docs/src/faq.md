# Frequently Asked Questions

## Is Fjell a POSIX OS?

No. Fjell does not implement `read(2)`, `write(2)`, `fork(2)`, or file descriptors. Authority is granted via capability handles, not ambient descriptors. See [Non-Goals](./intro/non-goals.md).

## Can I run Linux software on Fjell?

Not directly. Linux software expects POSIX semantics. Fjell services are authored against `fjell-sdk`. See [Writing a Service](./sdk/writing-a-service.md).

## What architectures are supported?

v0.9: RISC-V RV64GC (QEMU `virt`). v0.12 adds the first real RISC-V board. ARM64 is deferred post-v1.0.

## Where is the kernel source?

`crates/fjell-kernel/` — all code in Rust with `#![forbid(unsafe_code)]` except audited boundaries under `docs/src/assurance/unsafe-charter.md`.

## Why RISC-V and not x86-64?

RISC-V has a clean privilege architecture with no legacy baggage. The M/S/U mode split, `satp`/Sv39, and CLINT are straightforward to reason about. See [ADR-0001](./adr/0001-minimal-microkernel.md).

## Does Fjell run on real hardware?

**No — it has never been booted on physical hardware.** The validated profile is
QEMU `virt`; the StarFive VisionFive 2 profile is **provisional and unvalidated on
silicon**. This answer carries no version number on purpose: it read *"Not in
v0.20"* for thirty-one milestones after v0.20, and a reader could not tell whether
it still held. The current state is **row 1** of
[v1.0 limitations](./releasing/v1-limitations.md), which a release gate checks
against the errata register at every cut — so that row, not this paragraph, is the
thing that cannot go stale quietly.

## Why no kernel heap?

A general `malloc` inside the kernel makes memory ownership harder to reason about and complicates formal verification. All kernel data structures are fixed-capacity tables held in statics (the task table, the frame allocator's bitmap and owner array, the audit ring): see [Memory model](internals/memory-model.md).

## Why does Fjell use capabilities instead of UNIX permissions?

UNIX permissions tie authority to user identity and process credentials — both are ambient and hard to revoke precisely. Capabilities are object references: you can only act on what you hold, authority can be scoped and revoked with a single `sys_lease_revoke`, and the kernel enforces the boundary without policy decisions.

## Where does the name come from?

*Fjell* is Norwegian for "mountain": solid, minimal, enduring.
