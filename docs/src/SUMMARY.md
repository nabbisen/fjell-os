# Summary

[Fjell OS Documentation](./README.md)

---

# Start here

- [What is Fjell OS?](./intro/what-is-fjell.md)
- [Why Fjell OS?](./intro/why-fjell.md)
- [Quick Start](./tutorials/quick-start.md)
- [FAQ](./faq.md)

---

# Writing a service

- [SDK Overview](./sdk/overview.md)
- [Writing a Service](./sdk/writing-a-service.md)
- [Service Cookbook](./sdk/cookbook.md)
- [Capability Manifest](./sdk/cap-manifest.md)
- [System Calls](./api/syscalls.md)
- [IPC Registers](./abi/ipc-register-layout.md)
- [Semantic Catalog](./api/semantic-catalog.md)
- [Interface Stability](./abi/policy.md)

---

# What it must do

- [Requirements](./requirements/requirements-definition.md)
  - [How Far They Are Met](./requirements/requirements-status.md)
  - [Designs That Were Not Built](./requirements/designs-not-built.md)
- [Direction and Identity](./identity/v1-direction.md)
- [Non-Goals](./releasing/v1-non-goals.md)

---

# How it is designed

- [Design Philosophy](./internals/design-philosophy.md)
- [Architecture Overview](./architecture/overview.md)
- [External Design](./external-design/README.md)
  - [Kernel](./external-design/kernel.md)
    - [Memory Model](./internals/memory-model.md)
    - [Task Model](./internals/task-model.md)
    - [Traps and System Calls](./internals/trap-syscall.md)
  - [Capability & Lease](./external-design/capability-lease.md)
  - [IPC](./external-design/ipc.md)
  - [User-Space Services](./external-design/services.md)
  - [Storage](./external-design/storage.md)
  - [Boot & Upgrade](./external-design/boot-upgrade.md)
  - [Audit & Observability](./external-design/audit-observability.md)
  - [ABDD / Semantic Streams](./external-design/abdd-semantic.md)
  - [Security & Trust](./external-design/security-trust.md)
    - [Measurement and Attestation](./architecture/measurement-and-attestation.md)
    - [Trust Provider](./architecture/v0.3-001-trust-provider.md)
    - [Keyring](./architecture/v0.3-002-keyring.md)
  - [Fleet](./architecture/fleet.md)
  - [Developer Surface](./external-design/developer-surface.md)
- [Design Rules](./design-rules/README.md)
  - [Kernel](./design-rules/kernel.md)
  - [Authority and Messages](./design-rules/authority.md)
  - [Formats and Interfaces](./design-rules/formats.md)
  - [Services](./design-rules/services.md)
  - [Audit](./design-rules/audit.md)
  - [Semantic Streams](./design-rules/semantic.md)
  - [Storage and Upgrade](./design-rules/storage.md)
  - [Trust and Recovery](./design-rules/trust-and-recovery.md)
- [Architecture Decisions](./adr/README.md)
  - [ADR-0001 — Minimal Microkernel](./adr/0001-minimal-microkernel.md)
  - [ADR-0002 — Capability-Based IPC](./adr/0002-capability-based-ipc.md)
  - [ADR-0003 — Lease Epoch Revocation](./adr/0003-lease-epoch-revocation.md)
  - [ADR-0004 — User-Space Service Plane](./adr/0004-user-space-service-plane.md)
  - [ADR-0005 — Semantic Stream First](./adr/0005-semantic-stream-first.md)
  - [ADR-0006 — User-Space Driver Model](./adr/0006-user-space-driver-model.md)
  - [ADR-0007 — Append-Only State Store](./adr/0007-append-only-state-store.md)
  - [ADR-0008 — Verified Immutable Rootfs](./adr/0008-verified-immutable-rootfs.md)
  - [ADR-0009 — A/B Boot Control and Health Confirmation](./adr/0009-ab-boot-control-health-confirmation.md)
  - [ADR-0010 — Local Evidence and Recovery](./adr/0010-local-evidence-and-recovery.md)
  - [ADR-0011 — Development-Grade Crypto Before Hardware Trust](./adr/0011-development-grade-crypto-before-hardware-trust.md)
  - [ADR-0012 — No General Network Before Security Closure](./adr/0012-no-general-network-before-security-closure.md)
  - [ADR-v0.4-001 — User-space virtio-net Driver](./adr/ADR-v0.4-001-user-space-virtio-net-driver.md)
  - [ADR-v0.4-002 — netd: Capability-brokered Session Model](./adr/ADR-v0.4-002-netd-session-model.md)
  - [ADR-v0.4-003 — secure-transportd: Single-Suite TLS 1.3](./adr/ADR-v0.4-003-secure-transportd-single-suite-tls.md)
  - [ADR-v0.4-004 — Operator-Initiated Remote Update Metadata Fetch](./adr/ADR-v0.4-004-operator-initiated-update-fetch.md)
  - [ADR-v0.4-005 — diagnosticsd: Redaction and Bundle Authority](./adr/ADR-v0.4-005-diagnosticsd-redaction-and-authority.md)
  - [ADR-v0.5-001 — PlatformProfile / BoardProfile Boundary](./adr/ADR-v0.5-001-platform-board-boundary.md)
  - [ADR-v0.5-002 — No Runtime DTB Parsing in Services](./adr/ADR-v0.5-002-no-runtime-dtb-parse.md)
  - [ADR-v0.5-003 — Architecture Boundary via Monomorphised Trait](./adr/ADR-v0.5-003-arch-trait-monomorphised.md)
  - [ADR-v0.5-004 — Semantic Catalog v1 Is Frozen](./adr/ADR-v0.5-004-semantic-catalog-v1-frozen.md)
  - [ADR-v0.5-005 — proxy-text Is Output-Only](./adr/ADR-v0.5-005-proxy-text-no-input.md)
  - [ADR-v0.6-001 — Capability/IPC/Lease Property-Test Harness](./adr/ADR-v0.6-001-property-test-harness.md)
  - [ADR-v0.6-002 — Store Recovery and Boot-Control Model Tests](./adr/ADR-v0.6-002-store-bootctl-model-tests.md)
  - [ADR-v0.6-003 — Format Fuzzing and Frozen Schema Registry](./adr/ADR-v0.6-003-format-fuzzing.md)
  - [ADR-v0.6-004 — Unsafe Boundary Inventory and Audit Automation](./adr/ADR-v0.6-004-unsafe-audit-automation.md)
  - [ADR-v0.7-001 — Node Identity and Snapshot Exchange Trust Model](./adr/ADR-v0.7-001-node-identity-trust-model.md)
  - [ADR-v0.7-002 — Signed Snapshot Export and Import Verification](./adr/ADR-v0.7-002-signed-snapshot-envelope.md)
  - [ADR-v0.7-003 — Measurement and Release Summary Sync](./adr/ADR-v0.7-003-summary-format.md)
  - [ADR-v0.7-004 — Conflict Domain Metadata and Snapshot v2](./adr/ADR-v0.7-004-conflict-domain-snapshot-v2.md)
  - [ADR-0.55-001 — No In-Image Authority to Destroy the State Store](./adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md)
  - [ADR-0.57-001 — How Authority Is Given, Named and Ended](./adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md)
  - [ADR-0.57-002 — Development Crypto Ends by a Condition, Not a Version](./adr/ADR-0.57-002-development-crypto-ends-by-a-condition.md)
  - [ADR Rename / Migration Note](./adr/ADR-RENAME.md)
  - [Superseded ADRs](./adr/superseded/README.md)
    - [ADR-0001 — Target Architecture: RISC-V 64 + QEMU](./adr/superseded/0001-target-architecture.md)
    - [ADR-0002 — Microkernel Boundary](./adr/superseded/0002-microkernel-boundary.md)
    - [ADR-0003 — Capability-Based Security](./adr/superseded/0003-capability-security.md)
    - [ADR-0004 — Semantic Stream (ABDD)](./adr/superseded/0004-semantic-stream.md)
    - [ADR-0005 — v0.1.0 Scope](./adr/superseded/0005-v010-scope.md)
    - [ADR 0006 — User-space driver model and MMIO/DMA capability boundary](./adr/superseded/0006-device-driver-model.md)
    - [ADR 0007 — Persistent append-only store and recovery model](./adr/superseded/0007-persistent-store-model.md)
    - [ADR 0008 — Verified immutable rootfs and signed artifact model](./adr/superseded/0008-verified-rootfs-trust-model.md)
    - [ADR 0009 — A/B boot-control and health-based confirmation model](./adr/superseded/0009-ab-boot-control.md)
    - [ADR 0010 — Inline init smoke workaround](./adr/superseded/0010-inline-init-workaround.md)

---

# What is true today

- [Known Limitations](./releasing/v1-limitations.md)
- [Readiness for 1.0](./releasing/v1-readiness.md)
- [Performance Baseline](./perf/baseline.md)

---

# How it is checked

- [Rules for Tests and Checks](./contributing/tests-and-checks.md)
- [Tests in the Emulator](./internals/qemu-tests.md)
- [Property Tests and Fuzzing](./assurance/property-tests.md)
- [Proof Policy](./assurance/proofs/proof-gate-policy.md)
  - [Working with Proofs](./assurance/proofs/working-with-proofs.md)
- [Unsafe Code](./assurance/unsafe-charter.md)
- [How This Documentation Is Kept](./assurance/documentation-audit.md)
  - [Page Verdicts](./assurance/page-verdicts.md)

---

# Security and compliance

- [Threat Model](./security/threat-model-v1.md)
- [Standards Mapping](./compliance/standards-mapping.md)
- [Reporting a Vulnerability](./security/advisory-process.md)
  - [Security Advisories](./security/advisories/README.md)

---

# Operating a node

- [Reading a Node's Image](./operations/reading-a-node-image.md)
- [Recovery Guide](./operations/recovery-guide.md)
- [StarFive VisionFive 2](./deployment/starfive-visionfive2.md)

---

# Contributing and releasing

- [Local Development](./internals/local-development.md)
- [Developer Modes](./dev/modes.md)
- [RFC Process](./contributing/rfc-process.md)
- [Releasing a Version](./releasing/v0-release-cycle.md)
  - [Preparing a Release Candidate](./releasing/release-handoff.md)
  - [Releasing Version 1.0.0](./releasing/release-checklist.md)
- [Reproducible Builds](./releasing/reproducibility.md)
- [Trust Report](./dev/trust-report.md)

---

# Records

- [Records](./history/README.md)
  - [Requirements Analysis (discovery)](./requirements/requirements-analysis.md)
  - [Roadmap, 0.1.1 to 0.1.5](./roadmap/v0.1.x-stabilization.md)
  - [Preparation Backlog, 0.2](./roadmap/v0.2-preparation-backlog.md)
  - [Direction Options, 0.23](./roadmap/v0.23-direction-options.md)
  - [Roadmap, to 0.27](./history/roadmap-to-0.27.md)
  - [Audit: Capability and Lease Enforcement, 0.1](./audit/capability-lease-enforcement-audit-v0.1.md)
  - [Audit: Evidence Export, 0.1](./audit/evidence-export-audit-v0.1.md)
  - [Audit: MMIO and DMA Boundary, 0.1](./audit/mmio-dma-boundary-audit-v0.1.md)
  - [Audit: MMIO Ordering, 0.12](./assurance/mmio-audit-v0.12.md)
  - [Audit: The Instruments, 0.24](./assurance/instrument-audit.md)
    - [Close-Out](./assurance/instrument-audit-closeout.md)
    - [Decision Brief on What Remained](./assurance/instrument-audit-backlog.md)
  - [Audit: Documentation Structure, 2026-09](./history/documentation-structure-audit.md)
  - [Review: Non-Goals, 0.15](./releasing/v1-non-goals-review.md)
  - [Review: Threat Model and Non-Goals, 0.16](./security/adversarial-review-v0.16.md)
  - [Recovery Drill, 0.16](./operations/recovery-drills/v0.16-dr-walkthrough.md)
  - [Proof Review: Pilot Targets, 0.17](./assurance/proofs/review-records/v0.17-pilot-targets.md)
  - [Proof Review: Architect's Decisions, 0.18](./assurance/proofs/review-records/v0.18-architect-review-decisions.md)
  - [Proof Review: Prover Upgrade, 0.21.3](./assurance/proofs/review-records/v0.21.3-prover-upgrade.md)
  - [Proof Review: Prover Upgrade, 0.42](./assurance/proofs/review-records/v0.42-prover-upgrade.md)
  - [Proof Review: Boot-Control Promotion, 0.57](./assurance/proofs/review-records/v0.57-boot-control-promotion.md)
  - [Changelog, 0.4x](./history/changelog-0.4x.md)
  - [Changelog, 0.3x](./history/changelog-0.3x.md)
  - [Changelog, 0.2x](./history/changelog-0.2x.md)
  - [Changelog, 0.1x](./history/changelog-0.1x.md)
  - [Changelog, 0.0x](./history/changelog-0.0x.md)
  - [Release Notes, 0.7.1](./history/v0.7-release-notes.md)
  - [Release Notes, 0.16.0](./releasing/v0.16-release-notes.md)
  - [Release Notes, 1.0.0 (a draft, never released)](./history/v1.0-release-notes.md)
  - [Limitations: The Record to 0.57](./history/limitations-record-to-0.57.md)
  - [Readiness for 1.0: The Record to 0.57](./history/readiness-record-to-0.57.md)
  - [Release Cycle: The Record to 0.57](./history/release-cycle-record-to-0.57.md)
  - [Release Handoff: The Record to 0.57](./history/release-handoff-record-to-0.57.md)
  - [Release Checklist for 1.0: The Record to 0.57](./history/release-checklist-record-to-0.57.md)
  - [Handoff, 0.9 to 0.15](./history/handoff-v0.9-v0.15.md)
  - [Handoff, 0.17 to 0.18](./history/handoff-v0.17-v0.18.md)
  - [Handoff, 0.19 to 0.20](./history/handoff-v0.19-v0.20.md)
  - [Handoff Bundle, 0.21.2](./history/handoff-0.21.2/README.md)
    - [Project Summary](./history/handoff-0.21.2/project-summary.md)
    - [External Design](./history/handoff-0.21.2/external-design.md)
    - [Implementation Notes](./history/handoff-0.21.2/implementation-notes.md)
    - [Testing and Gates](./history/handoff-0.21.2/testing-and-gates.md)
    - [Operations, Release and Security](./history/handoff-0.21.2/ops-security.md)
    - [Decision Log](./history/handoff-0.21.2/decision-log.md)
    - [Evidence](./history/handoff-0.21.2/evidence/README.md)
  - [Lessons from the SDK Trial, 0.14](./history/lessons-from-v0.14.md)
  - [Scope, 0.1.0](./history/v0.1.0-scope.md)
  - [Limitations, 0.1.0](./history/v0.1.0-limitations.md)
  - [Known Non-Goals, 0.1.0](./security/v0.1.0-known-non-goals.md)
  - [Threat Model, 0.1](./security/threat-model-v0.1.md)
  - [Developer Summary, 0.1.1](./history/v0.1.1-dev-summary.md)
  - [Release Checklist, 0.1](./history/v0.1.x-release-checklist.md)
  - [Release Gate, 0.2.0](./history/v0.2.0-release-gate.md)
  - [Developer Summary, 0.2](./history/v0.2.x-dev-summary.md)
