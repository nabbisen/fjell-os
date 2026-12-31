# Frequently Asked Questions

**Read against the tree at:** 0.57

## Is Fjell a POSIX OS?

No. Fjell does not implement `read(2)`, `write(2)`, `fork(2)`, or file descriptors. Authority is granted via capability handles, not ambient descriptors. See [Non-Goals](./releasing/v1-non-goals.md).

## Can I run Linux software on Fjell?

Not directly. Linux software expects POSIX semantics. Fjell services are authored against `fjell-sdk`. See [Writing a Service](./sdk/writing-a-service.md).

## What architectures are supported?

RISC-V RV64GC, validated only on QEMU `virt`. The VisionFive 2 profile is provisional: no board has booted (limitations row 1). `fjell-arch-arm64` is compile-checked in CI; there is no ARM64 board profile.

## Where is the kernel source?

`crates/fjell-kernel/` — `no_std` Rust. The kernel does not forbid `unsafe`: every `unsafe` site carries a `SAFETY:` comment and a category, checked by `cargo run -p fjell-unsafe-audit -- --root . --check` (see `docs/src/assurance/unsafe-charter.md`).

## Why RISC-V and not x86-64?

RISC-V has a clean privilege architecture with no legacy baggage. The M/S/U mode split, `satp`/Sv39, and CLINT are straightforward to reason about. The reasons were first written down in [the decision on the target architecture](./adr/superseded/0001-target-architecture.md).

## Does Fjell run on real hardware?

**No. It has never been booted on physical hardware.** The validated profile is
QEMU `virt`. The StarFive VisionFive 2 profile is **provisional**: no board has
booted it ([Known Limitations](./releasing/v1-limitations.md), row 1).

## Why no kernel heap?

A general `malloc` inside the kernel makes memory ownership harder to reason about and complicates formal verification. All kernel data structures are fixed-capacity tables held in statics (the task table, the frame allocator's bitmap and owner array, the audit ring): see [Memory model](internals/memory-model.md).

## Why does Fjell use capabilities instead of UNIX permissions?

UNIX permissions tie authority to user identity and process credentials — both are ambient and hard to revoke precisely. Capabilities are object references: you can only act on what you hold, authority can be scoped and revoked with a single `sys_lease_revoke`, and the kernel enforces the boundary without policy decisions.

## Where does the name come from?

*Fjell* is Norwegian for "mountain": solid, minimal, enduring.
