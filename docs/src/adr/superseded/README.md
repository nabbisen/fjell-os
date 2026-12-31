# Superseded ADRs

**Status:** Historical — the index of replaced decisions, kept for the record. The decisions in force are in [Architecture Decisions](../).

**Do not use these pages to learn how the system works.** Two were replaced because the decision changed. The others were rewritten and renamed at 0.1.4
(RFC 045), and what they decided lives on in the new page.

| Decision | What happened to it |
|---|---|
| [ADR-0001 — Target Architecture: RISC-V 64 + QEMU](./0001-target-architecture.md) | Taken into [ADR-0001](../0001-minimal-microkernel.md) |
| [ADR-0002 — Microkernel Boundary](./0002-microkernel-boundary.md) | Taken into [ADR-0001](../0001-minimal-microkernel.md) |
| [ADR-0003 — Capability-Based Security](./0003-capability-security.md) | Split into [ADR-0002](../0002-capability-based-ipc.md) and [ADR-0003](../0003-lease-epoch-revocation.md) |
| [ADR-0004 — Semantic Stream (ABDD)](./0004-semantic-stream.md) | Extended as [ADR-0005](../0005-semantic-stream-first.md) |
| [ADR-0005 — v0.1.0 Scope](./0005-v010-scope.md) | **Replaced:** 0.1.0 was finished, and RFC 024 set the scope after it |
| [ADR 0006: User-space driver model and MMIO/DMA capability boundary](./0006-device-driver-model.md) | Extended as [ADR-0006](../0006-user-space-driver-model.md) |
| [ADR 0007: Persistent append-only store and recovery model](./0007-persistent-store-model.md) | Extended as [ADR-0007](../0007-append-only-state-store.md) |
| [ADR 0008: Verified immutable rootfs and signed artifact model](./0008-verified-rootfs-trust-model.md) | Extended as [ADR-0008](../0008-verified-immutable-rootfs.md) |
| [ADR 0009: A/B boot-control and health-based confirmation model](./0009-ab-boot-control.md) | Extended as [ADR-0009](../0009-ab-boot-control-health-confirmation.md) |
| [ADR 0010: Inline init smoke workaround and service separation deprecation plan](./0010-inline-init-workaround.md) | **Replaced** by RFC 038: the services are tasks of their own |
