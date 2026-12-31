# External Design

**Read against the tree at:** 0.57

One page for each part of the system: what it is responsible for, what it offers to the others, how it works, and what it does not do yet.

These pages describe **what is there today**. Two others say what should be:

- [Requirements](../requirements/requirements-definition.md) say what the system must do, and [Requirements Status](../requirements/requirements-status.md) how far it does.
- [Design Rules](../design-rules/) say what must always be true inside it.

## The parts

| Part | Covers | Requirements |
|---|---|---|
| [Kernel](./kernel.md) | System calls, address spaces, scheduling, device access | FR-KRN-001 to 007, NFR-SEC-002, NFR-PERF-001 to 003 |
| [Capability & Lease](./capability-lease.md) | Who may do what, and how that ends | FR-KRN-003, FR-SEC-001 to 004, FR-AUD-003, NFR-SEC-001 |
| [IPC](./ipc.md) | Messages between tasks | FR-KRN-004, NFR-PERF-001 |
| [Boot & Upgrade](./boot-upgrade.md) | The order of a boot, the two slots, an interrupted write | FR-BOOT-001 to 003, NFR-REL-003, FR-SEC-004 |
| [Storage](./storage.md) | The layout of the disk, the state store, who may write | FR-SVC-003, FR-SVC-004, NFR-SEC-003 |
| [User-Space Services](./services.md) | Every program, and what it does today | FR-SVC-001 to 006, NFR-REL-001 and 002 |
| [Audit & Observability](./audit-observability.md) | The audit trail, and reading the state of a node | FR-AUD-001 to 005, NFR-SEC-003 and 004 |
| [Semantic Streams & ABDD](./abdd-semantic.md) | Meaning instead of pixels, and who presents it | §2.6, FR-SEM-001 to 005, NFR-ACC-001 to 004 |
| [Security & Trust](./security-trust.md) | Signatures, keys, measurement, failing safely | FR-SEC-004, FR-SEM-004, NFR-SEC-001 to 004 |
| [Developer Surface](./developer-surface.md) | The SDK, published types, stable interfaces | FR-DEV-001 to 003, NFR-MNT-001 to 004 |

**Where to start:** [Kernel](./kernel.md) and [Capability & Lease](./capability-lease.md). Everything else depends on them.

*Row 42*, on any of these pages, means row 42 of [Known Limitations](../releasing/v1-limitations.md#row-42).
