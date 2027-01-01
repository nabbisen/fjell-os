# Index of the RFCs

An RFC records one decision: what was wrong, what will be done about it, and why. **The folder says where it stands.**

```
rfcs/
  proposed/   suggested, and not decided
  accepted/   decided, and not released yet
  done/       released
  archive/    will never be released: withdrawn, or replaced by another RFC
  handoffs/   how an accepted RFC is to be built
  answers/    answers to questions that an RFC asked (0.26 to 0.41)
  ERRATA.md   every place where an RFC, or a page, said more than the code did
```

How an RFC comes about is in [RFC Process](../docs/src/contributing/rfc-process.md). How it gets its name is in [RFC 000](./done/000-rfc-lifecycle-policy.md#naming-and-numbering): the number says when it was raised, and the last column below says when
it was released.

**Before you rely on an old one:**

- **An RFC says what was decided at its time, and is not corrected later.** What is true today is in the [documentation](https://nabbisen.github.io/fjell-os/).
- ***With errata*** means that it asks for something that was not built, or says something that is not true. The [register](./ERRATA.md) has the details, and [Designs That Were Not Built](../docs/src/requirements/designs-not-built.md) lists
  what is missing.
- Handoffs and answers are the working papers of their time. Once the RFC is in `done/`, nothing in them is an order any more.

What each release was about is in the [roadmap](../ROADMAP.md#what-has-been-released).

---

## Implemented (done/) — 264 files

263 RFCs plus `v0.7.x-index.md`, an overview of the repairs of 0.7.

### 0.1 — First prototype, M0 to M8

| RFC | Title | Shipped |
|-----|-------|---------|
| 000 | [RFC Lifecycle Policy](./done/000-rfc-lifecycle-policy.md) | 0.1.0 |
| 001 | [Fix t5/t6 register save in trap entry](./done/001-fix-trap-entry-t5-t6-register-save.md) | 0.1.0 |
| 002 | [Fix BootControlBlock initial slot B state](./done/002-fix-bootcontrolblock-slot-b-initial-state.md) | 0.1.0 |
| 003 | [Fix fjell-kernel Cargo.toml version pin](./done/003-fix-fjell-kernel-version-pin.md) | 0.1.0 |
| 004 | [Capability gating for TaskSpawn / TaskStart / Lease syscalls](./done/004-capability-gating-task-lease-syscalls.md) | 0.1.0 |
| 005 | [sys_mmio_map — exclude kernel RAM](./done/005-sys-mmio-map-ram-exclusion.md) | 0.1.0 |
| 006 | [LeaseBinding in Capability](./done/006-lease-binding-in-capability.md) | 0.1.0 |
| 007 | [Per-task DMA allocator](./done/007-per-task-dma-allocator.md) | 0.1.0 |
| 008 | [CRC32 for BootControlBlock and StoreSuperblock](./done/008-bootcontrolblock-crc32.md) | 0.1.0 |
| 009 | [W^X enforcement for kernel page table](./done/009-wx-kernel-page-permissions.md) | 0.1.0 |
| 010 | [Generation field in task handle ABI](./done/010-task-handle-generation-abi.md) | 0.1.0 |
| 011 | [Service plane separation](./done/011-service-separation.md) | 0.1.0 |
| 012 | [Real digest verification](./done/012-real-digest-verification.md) | 0.1.0, with errata |
| 013 | [Create ADRs 0006–0010 for M6/M7](./done/013-adr-creation-m6-m7.md) | 0.1.0 |
| 014 | [Complete capability gating](./done/014-complete-capability-gating.md) | 0.1.0 |
| 015 | [Lease validation in IPC / cap paths](./done/015-lease-validation-in-ipc-cap-paths.md) | 0.1.0 |
| 016 | [MmioRegion capability](./done/016-mmio-region-capability.md) | 0.1.0 |
| 017 | [DmaRegion capability](./done/017-dma-region-capability.md) | 0.1.0 |
| 018 | [W^X three-region linker alignment](./done/018-wx-three-region-linker-align.md) | 0.1.0 |
| 019 | [sys_ipc_try_recv + cooperative service loop](./done/019-ipc-try-recv-cooperative-services.md) | 0.1.0 |
| 020 | [Audit drain implementation](./done/020-audit-drain-implementation.md) | 0.1.0 |
| 021 | [cap-broker real policy evaluation](./done/021-cap-broker-policy-evaluation.md) | 0.1.0 |
| 022 | [sys_task_start entry_pc / stack_top validation](./done/022-task-start-entry-validation.md) | 0.1.0 |
| 023 | [BCB mirror selection test](./done/023-bcb-mirror-selection-tests.md) | 0.1.0 |
| 024 | [Release freeze and scope declaration](./done/024-release-freeze-and-scope-declaration.md) | 0.1.0 |
| 025 | [CI / QEMU automation foundation](./done/025-ci-qemu-automation-foundation.md) | 0.1.0 |
| 026 | [Negative test harness](./done/026-negative-test-harness.md) | 0.1.2 |
| 027 | [Threat model and security boundary documentation](./done/027-threat-model-and-security-boundaries.md) | 0.1.2 |
| 028 | [Syscall, ABI, and protocol inventory](./done/028-syscall-abi-protocol-inventory.md) | 0.1.2 |
| 029 | [Capability / lease enforcement audit](./done/029-capability-lease-enforcement-audit.md) | 0.1.3 |
| 030 | [MMIO / DMA boundary audit](./done/030-mmio-dma-boundary-audit.md) | 0.1.3 |
| 044 | [Audit / snapshot / semantic evidence audit](./done/044-audit-snapshot-semantic-evidence-audit.md) | 0.1.3 |
| 045 | [ADR and documentation synchronization](./done/045-adr-and-documentation-synchronization.md) | 0.1.4 |
| 046 | [v0.1.x release checklist](./done/046-v01x-release-checklist.md) | 0.1.4 |
| 047 | [v0.2 preparation backlog](./done/047-v02-preparation-backlog.md) | 0.1.5 |

### 0.2 — Security boundaries

| RFC | Title | Shipped |
|-----|-------|---------|
| 031 | [Unified capability enforcement (require_cap)](./done/031-unified-capability-enforcement.md) | 0.2.0 |
| 032 | [Capability slot drop and CSpace GC](./done/032-capability-slot-drop-cspace-gc.md) | 0.2.0, with errata |
| 033 | [Lease epoch revocation integration](./done/033-lease-epoch-revocation-integration.md) | 0.2.0 |
| 034 | [Blocked IPC revocation semantics](./done/034-blocked-ipc-revocation-semantics.md) | 0.2.0, with errata |
| 035 | [MmioRegion capability and MMIO ABI change](./done/035-mmio-region-capability-abi-change.md) | 0.2.0 |
| 036 | [DmaRegion capability, zeroize, and quarantine](./done/036-dma-region-capability-zeroize-quarantine.md) | 0.2.0, with errata |
| 037 | [Non-blocking IPC, cooperative loop, timer fail-safe](./done/037-non-blocking-ipc-cooperative-loop-timer-fail-safe.md) | 0.2.0, with errata |
| 038 | [Service plane separation foundation](./done/038-service-plane-separation-foundation.md) | 0.2.0, with errata |
| 039 | [Safe user copy and real audit drain](./done/039-safe-user-copy-and-real-audit-drain.md) | 0.2.0, with errata |
| 040 | [cap-broker bootstrap handoff and default-deny](./done/040-cap-broker-bootstrap-default-deny.md) | 0.2.0, with errata |
| 041 | [Persistent evidence hardening](./done/041-persistent-evidence-hardening.md) | 0.2.0, with errata |
| 042 | [v0.2 negative test expansion](./done/042-v02-negative-test-expansion.md) | 0.2.0, with errata |
| 048 | [Handle-based require_cap for task/lease syscalls](./done/048-handle-based-require-cap-task-lease-syscalls.md) | 0.2.10 |
| 049 | [Capability management rights enforcement](./done/049-capability-management-rights-enforcement.md) | 0.2.10, with errata |
| 050 | [Specific-error-code negative tests](./done/050-specific-error-code-negative-tests.md) | 0.2.10 |
| 051 | [Device VMA range and MMIO mapping correctness](./done/051-device-vma-range-mmio-mapping-correctness.md) | 0.2.11 |
| 052 | [DMA region-table-full rollback and cap-based revoke](./done/052-dma-table-full-rollback-cap-based-revoke.md) | 0.2.11, with errata |
| 053 | [Audit drain no-loss ordering](./done/053-audit-drain-no-loss-ordering.md) | 0.2.11 |
| 054 | [sys_audit_drain unified require_cap](./done/054-audit-drain-unified-require-cap.md) | 0.2.11 |
| 055 | [Kernel-attested sender identity in IPC](./done/055-kernel-attested-sender-identity-ipc.md) | 0.2.12 |
| 056 | [cap-broker capability installation primitive](./done/056-cap-broker-capability-installation-primitive.md) | 0.2.12 |
| 057 | [bootctl service extraction](./done/057-bootctl-service-extraction.md) | 0.2.12 |
| 058 | [service-manager READY tracking](./done/058-service-manager-ready-tracking.md) | 0.2.12, with errata |
| 059 | [v0.2.12 release-gate criteria](./done/059-v0_2_12-release-gate-criteria.md) | 0.2.12, with errata |

### 0.3 — Hardware trust

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.3-001 | [HardwareTrustProvider Interface and Provider Registry](./done/RFC-v0.3-001-hardwaretrustprovider-interface-and-provider-registry.md) | 0.3.0, with errata |
| v0.3-002 | [Keyring, Key Purpose, Signature Provider, and Key Epoch Model](./done/RFC-v0.3-002-keyring-key-purpose-signature-provider-and-key-epoch-model.md) | 0.3.0, with errata |
| v0.3-003 | [Anti-Rollback Metadata and upgraded Confirmation Hardening](./done/RFC-v0.3-003-anti-rollback-metadata-and-upgraded-local-confirmation-hardening.md) | 0.3.0, with errata |
| v0.3-004 | [Local Attestation Profile v2 and Measurement Binding](./done/RFC-v0.3-004-local-attestation-profile-v2-and-measurement-binding.md) | 0.3.0, with errata |

### 0.4 — Networking

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.4-001 | [virtio-net User-Space Driver and Network Device Capabilities](./done/RFC-v0.4-001-virtio-net-user-space-driver-and-network-device-capabilities.md) | 0.4.0, with errata |
| v0.4-002 | [Minimal netd Packet and Session Service](./done/RFC-v0.4-002-minimal-netd-packet-and-session-service.md) | 0.4.0, with errata |
| v0.4-003 | [secure-transportd Authenticated Control-Plane Channel](./done/RFC-v0.4-003-secure-transportd-authenticated-control-plane-channel.md) | 0.4.0, with errata |
| v0.4-004 | [Remote Update Metadata Fetch and Staged upgraded Integration](./done/RFC-v0.4-004-remote-update-metadata-fetch-and-staged-upgraded-integration.md) | 0.4.0, with errata |
| v0.4-005 | [Remote Diagnostics and Attestation Transport Foundation](./done/RFC-v0.4-005-remote-diagnostics-and-attestation-transport-foundation.md) | 0.4.0, with errata |

### 0.5 — More platforms, and a stable semantic interface

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.5-001 | [PlatformProfile and BoardProfile Format](./done/RFC-v0.5-001-platformprofile-and-boardprofile-format.md) | 0.5.0, with errata |
| v0.5-002 | [Device Discovery Strategy — DTB / ACPI and devmgr Boundary](./done/RFC-v0.5-002-device-discovery-strategy-dtb-acpi-and-devmgr-boundary.md) | 0.5.0, with errata |
| v0.5-003 | [Architecture Boundary Cleanup and Second-Platform Preparation](./done/RFC-v0.5-003-architecture-boundary-cleanup-and-second-platform-preparation.md) | 0.5.0, with errata |
| v0.5-004 | [Semantic API Stabilization and Compatibility Policy](./done/RFC-v0.5-004-semantic-api-stabilization-and-compatibility-policy.md) | 0.5.0, with errata |
| v0.5-005 | [Text Proxy Hardening and Critical-Intent Rendering](./done/RFC-v0.5-005-text-proxy-hardening-and-critical-intent-rendering.md) | 0.5.0, with errata |

### 0.6 — Tests and proofs

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.6-001 | [Capability, IPC, and Lease Property-Test Harness](./done/RFC-v0.6-001-capability-ipc-and-lease-property-test-harness.md) | 0.6.0, with errata |
| v0.6-002 | [Store Recovery and Boot-Control State-Machine Model Tests](./done/RFC-v0.6-002-store-recovery-and-boot-control-state-machine-model-tests.md) | 0.6.0, with errata |
| v0.6-003 | [Semantic Schema Compatibility and Format Fuzzing](./done/RFC-v0.6-003-semantic-schema-compatibility-and-format-fuzzing.md) | 0.6.0, with errata |
| v0.6-004 | [Unsafe Boundary Inventory and Audit Automation](./done/RFC-v0.6-004-unsafe-boundary-inventory-and-audit-automation.md) | 0.6.0, with errata |

### 0.7 — Snapshots between nodes, and its repairs

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.7-001 | [Node Identity and Snapshot Exchange Trust Model](./done/RFC-v0.7-001-node-identity-and-snapshot-exchange-trust-model.md) | 0.7.0, with errata |
| v0.7.1-001 | [Release Metadata and Reproducibility](./done/RFC-v0.7.1-001-release-metadata-and-reproducibility.md) | 0.7.1, with errata |
| v0.7.1-002 | [CI Coverage and Verification Gate Activation](./done/RFC-v0.7.1-002-ci-coverage-and-verification-gates.md) | 0.7.4, with errata |
| v0.7.1-003 | [Service Plane Integration for v0.4–v0.7 Services](./done/RFC-v0.7.1-003-service-plane-integration.md) | 0.7.1, with errata |
| v0.7-002 | [Signed Snapshot Export and Import Verification](./done/RFC-v0.7-002-signed-snapshot-export-and-import-verification.md) | 0.7.0, with errata |
| v0.7.2-001 | [Distributed Sync Service IPC Wiring](./done/RFC-v0.7.2-001-distributed-sync-service-wiring.md) | 0.7.3, with errata |
| v0.7.2-002 | [Snapshot Envelope Size Safety and Conflict-Domain Merge Rules](./done/RFC-v0.7.2-002-snapshot-envelope-safety-and-merge-rules.md) | 0.7.1, with errata |
| v0.7.2-003 | [NodeIdentity Constructor Safety and Trust Mode Fail-Closed](./done/RFC-v0.7.2-003-node-identity-safety-and-trust-mode-fail-closed.md) | 0.7.2, with errata |
| v0.7-003 | [Measurement Audit Policy and Release Summary Sync](./done/RFC-v0.7-003-measurement-audit-policy-and-release-summary-sync.md) | 0.7.0, with errata |
| v0.7.3-001 | [v0.4 Networking Runtime Completion](./done/RFC-v0.7.3-001-networking-runtime-completion.md) | 0.7.2, with errata |
| v0.7.3-002 | [Crypto Profile Documentation and Production-Mode Gate](./done/RFC-v0.7.3-002-crypto-profile-documentation.md) | 0.7.1, with errata |
| v0.7-004 | [Conflict Domain Metadata and Offline-First Sync Queue](./done/RFC-v0.7-004-conflict-domain-metadata-and-offline-first-sync-queue.md) | 0.7.0, with errata |
| v0.7.4-001 | [DMA Lifetime Safety](./done/RFC-v0.7.4-001-dma-lifetime-safety.md) | 0.7.1, with errata |
| v0.7.4-002 | [MMIO/DMA Mapping Failure and User-Copy Documentation](./done/RFC-v0.7.4-002-mmio-mapping-failure-and-user-copy-docs.md) | 0.7.1, with errata |
| v0.7.4-003 | [Capability Authority Hardening](./done/RFC-v0.7.4-003-capability-authority-hardening.md) | 0.7.2, with errata |
| v0.7.5-001 | [Semantic Catalog Ownership and Documentation Currency](./done/RFC-v0.7.5-001-catalog-ownership-and-documentation-currency.md) | 0.7.4, with errata |

### 0.8 — Fleet

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.8-001 | [Fleet Identity, Enrollment, and Node Registry](./done/RFC-v0.8-001-fleet-identity-enrollment-and-node-registry.md) | 0.8.0, with errata |
| v0.8-002 | [Semantic State Aggregation and Fleet View](./done/RFC-v0.8-002-semantic-state-aggregation-and-fleet-view.md) | 0.8.0, with errata |
| v0.8-003 | [Staged Rollout Plan and Update Governance](./done/RFC-v0.8-003-staged-rollout-plan-and-update-governance.md) | 0.8.0, with errata |
| v0.8-004 | [Remote Diagnostics and Recovery Intent](./done/RFC-v0.8-004-remote-diagnostics-and-recovery-intent.md) | 0.8.0, with errata |
| v0.8-005 | [Policy Governance and Fleet Policy Distribution](./done/RFC-v0.8-005-policy-governance-and-fleet-policy-distribution.md) | 0.8.0, with errata |
| 060 | [`fjell-unsafe-audit` string-literal false positives](./done/060-unsafe-audit-string-literal-false-positives.md) | 0.8.1 |

### 0.9 — Writing services, and what the project is for

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.9-001 | [Service SDK and Stable Service API Subset](./done/RFC-v0.9-001-service-sdk-and-stable-service-api-subset.md) | 0.9.0, with errata |
| v0.9-002 | [Capability Request Manifest and Policy Lint](./done/RFC-v0.9-002-capability-request-manifest-and-policy-lint.md) | 0.9.0, with errata |
| v0.9-003 | [Semantic Node Authoring Toolkit](./done/RFC-v0.9-003-semantic-node-authoring-toolkit.md) | 0.9.0, with errata |
| v0.9-004 | [Bundle Builder and Signed Service Package](./done/RFC-v0.9-004-bundle-builder-and-signed-service-package.md) | 0.9.0, with errata |
| v0.9-005 | [QEMU Developer Workflow and Service Test Harness](./done/RFC-v0.9-005-qemu-developer-workflow-and-service-test-harness.md) | 0.9.0, with errata |
| 061 | [Fjell OS v1.0 Direction and Identity](./done/061-v1-direction-and-identity.md) | 0.9.4, with errata |

### 0.10 — Release maturity

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.10-001 | [v0.10 Release Maturity Overview](./done/RFC-v0.10-001-release-maturity-overview.md) | 0.10.0, with errata |
| v0.10-002 | [ABI and Semantic Schema Compatibility Policy](./done/RFC-v0.10-002-abi-and-semantic-schema-compatibility-policy.md) | 0.10.0 |
| v0.10-003 | [Reproducible Build and Release Gate](./done/RFC-v0.10-003-reproducible-build-and-release-gate.md) | 0.10.0, with errata |
| v0.10-004 | [Benchmark Baseline and Regression Tracking](./done/RFC-v0.10-004-benchmark-baseline-and-regression-tracking.md) | 0.10.0, with errata |
| v0.10-005 | [Reference QEMU Fleet Deployment](./done/RFC-v0.10-005-reference-qemu-fleet-deployment.md) | 0.10.0, with errata |
| v0.10-006 | [Documentation Maturity and Persona Guides](./done/RFC-v0.10-006-documentation-maturity-and-persona-guides.md) | 0.10.0, with errata |
| v0.10-007 | [v1.0 Readiness Matrix](./done/RFC-v0.10-007-v1-readiness-matrix.md) | 0.10.0 |

### 0.11 — Keys and signatures

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.11-001 | [Trust Spine Hardening Overview](./done/RFC-v0.11-001-trust-spine-hardening-overview.md) | 0.11.0, with errata |
| v0.11-002 | [Ed25519 Signature Provider and Real Crypto Backend](./done/RFC-v0.11-002-ed25519-signature-provider-and-real-crypto-backend.md) | 0.11.0, with errata |
| v0.11-003 | [Bundle Signing Pipeline and Key Material Management](./done/RFC-v0.11-003-bundle-signing-pipeline-and-key-material-management.md) | 0.11.0, with errata |
| v0.11-004 | [Keyring Rotation and Key Revocation Records](./done/RFC-v0.11-004-keyring-rotation-and-key-revocation-records.md) | 0.11.0, with errata |
| v0.11-005 | [Replay Cache and Attestation Freshness](./done/RFC-v0.11-005-replay-cache-and-attestation-freshness.md) | 0.11.0, with errata |

### 0.12 — A first real board

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.12-001 | [Deployment Profile Hardening Overview](./done/RFC-v0.12-001-deployment-profile-hardening-overview.md) | 0.12.0, with errata |
| v0.12-002 | [Real-Board Target Selection](./done/RFC-v0.12-002-real-board-target-selection.md) | 0.12.0, with errata |
| v0.12-003 | [DTB and Boot Handoff Validation](./done/RFC-v0.12-003-dtb-and-boot-handoff-validation.md) | 0.12.0, with errata |
| v0.12-004 | [Interrupt and MMIO Ordering Audit](./done/RFC-v0.12-004-interrupt-and-mmio-ordering-audit.md) | 0.12.0, with errata |
| v0.12-005 | [Field Operations Notes and Deployment Guide](./done/RFC-v0.12-005-field-operations-notes-and-deployment-guide.md) | 0.12.0, with errata |

### 0.13 — Reliability of a fleet

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.13-001 | [Fleet Reliability and Recovery Depth Overview](./done/RFC-v0.13-001-fleet-reliability-and-recovery-depth-overview.md) | 0.13.0, with errata |
| v0.13-002 | [Fleet Split, Reconnect, and Reconciliation](./done/RFC-v0.13-002-fleet-split-reconnect-and-reconciliation.md) | 0.13.0, with errata |
| v0.13-003 | [Key Compromise Recovery Playbook](./done/RFC-v0.13-003-key-compromise-recovery-playbook.md) | 0.13.0, with errata |
| v0.13-004 | [Bulk Re-attestation and Staged Rollout Failure Handling](./done/RFC-v0.13-004-bulk-reattestation-and-staged-rollout-failure-handling.md) | 0.13.0, with errata |
| v0.13-005 | [Disaster Recovery Patterns and Semantic Summary Consistency](./done/RFC-v0.13-005-disaster-recovery-patterns-and-semantic-summary-consistency.md) | 0.13.0, with errata |

### 0.14 — Trying out the SDK

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.14-001 | [Developer Ecosystem Trial Overview](./done/RFC-v0.14-001-developer-ecosystem-trial-overview.md) | 0.14.0, with errata |
| v0.14-002 | [First Non-Trivial External Service (Reference)](./done/RFC-v0.14-002-first-non-trivial-external-service-reference.md) | 0.14.0, with errata |
| v0.14-003 | [Typed Catalog Structs and Service Cookbook](./done/RFC-v0.14-003-typed-catalog-structs-and-service-cookbook.md) | 0.14.0, with errata |
| v0.14-004 | [Bundle Publishing Flow and Local Artifact Registry](./done/RFC-v0.14-004-bundle-publishing-flow-and-local-artifact-registry.md) | 0.14.0, with errata |
| v0.14-005 | [Developer Mode Tooling](./done/RFC-v0.14-005-developer-mode-tooling.md) | 0.14.0, with errata |

### 0.15 — Freeze for 1.0

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.15-001 | [v1.0 Freeze Candidate Overview](./done/RFC-v0.15-001-v1-freeze-candidate-overview.md) | 0.15.0, with errata |
| v0.15-002 | [Threat Model Finalization](./done/RFC-v0.15-002-threat-model-finalization.md) | 0.15.0, with errata |
| v0.15-003 | [Release Checklist and Security Advisory Process](./done/RFC-v0.15-003-release-checklist-and-security-advisory-process.md) | 0.15.0, with errata |
| v0.15-004 | [Operator Recovery Guide and Field Documentation](./done/RFC-v0.15-004-operator-recovery-guide-and-field-documentation.md) | 0.15.0, with errata |
| v0.15-005 | [v1.0 Non-Goals and Constraint Lock](./done/RFC-v0.15-005-v1-non-goals-and-constraint-lock.md) | 0.15.0, with errata |

### 0.16 — Closing what was claimed

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.16-001 | [Ed25519 Interoperability Closure](./done/RFC-v0.16-001-ed25519-interoperability-closure.md) | 0.16.0 |
| v0.16-002 | [QEMU Fleet Partition Drill](./done/RFC-v0.16-002-qemu-fleet-partition-drill.md) | 0.16.0 |
| v0.16-003 | [Recovery Playbook Drill and Attestation](./done/RFC-v0.16-003-recovery-playbook-drill-and-attestation.md) | 0.16.0, with errata |
| v0.16-004 | [RFC Errata and Drift Governance](./done/RFC-v0.16-004-rfc-errata-and-drift-governance.md) | 0.16.0 |
| v0.16-005 | [v1.0 Scope Reduction and Adversarial Reviews](./done/RFC-v0.16-005-v1-scope-reduction-and-reviews.md) | 0.16.0 |
| v0.16-006 | [Key Handling — Encryption at Rest](./done/RFC-v0.16-006-key-handling-encryption-patch.md) | 0.16.0 |
| v0.16-007 | [Runtime SDK Trial with fjell-config-sync](./done/RFC-v0.16-007-runtime-sdk-trial.md) | 0.16.0, with errata |
| v0.16-008 | [Release Rehearsal and v1.0 Tag Gate](./done/RFC-v0.16-008-release-rehearsal-and-tag-gate.md) | 0.16.0 |

### 0.17 — Proofs with Verus

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.17-002 | [Capability Rights Non-Amplification](./done/RFC-v0.17-002-capability-rights.md) | 0.17.0 |
| v0.17-003 | [Lease Epoch Revocation](./done/RFC-v0.17-003-lease-epoch.md) | 0.17.0 |
| v0.17-004 | [Boot-Control Mirror Selection](./done/RFC-v0.17-004-boot-control-mirror.md) | 0.17.0 |
| v0.17-005 | [CI Proof Gate and Staging Policy](./done/RFC-v0.17-005-ci-proof-gate.md) | 0.17.0 |
| v0.17-006 | [Selective Verus Adoption (umbrella)](./done/RFC-v0.17-006-verus-selective-adoption.md) | 0.17.0 |

### 0.18 — Proofs that block a release

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.18-001 | [Verus Target Promotion to Release-Required](./done/RFC-v0.18-001-verus-target-promotion.md) | 0.18.0 |

### 0.20 — The first trusted key

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.17-001 | [Trust Anchor Provisioning and Manufacturing Flow](./done/RFC-v0.17-001-trust-anchor-provisioning.md) | 0.20.0, with errata |

### 0.21 — Repairs to the build

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.21.3-001 | [Build Restoration and As-Built Reconciliation](./done/RFC-v0.21.3-001-build-restoration-and-as-built-reconciliation.md) | 0.21.3 |
| v0.21.3-002 | [v0 Development Release Cycle](./done/RFC-v0.21.3-002-v0-release-cycle.md) | 0.21.3 |

### 0.22 — Gates that hold

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.22-001 | [Gate Integrity](./done/RFC-v0.22-001-gate-integrity.md) | 0.22.0 |

### 0.23 — The first presentation that shows a live node

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.23-001 | [ABDD Live Path](./done/RFC-v0.23-001-abdd-live-path.md) | 0.23.0 |
| v0.23-002 | [Milestone Markers by Identity](./done/RFC-v0.23-002-milestone-markers-by-identity.md) | 0.23.0 |

### 0.24

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.24-001 | [Instrument Audit — do the checks check what they claim?](./done/RFC-0.24-001-instrument-audit.md) | 0.24.0, with errata |
| 0.24-002 | [Instrument Repairs — the seven that cannot wait for the cut](./done/RFC-0.24-002-instrument-repairs.md) | 0.24.0 |
| 0.24-003 | [ABI Snapshot Identity — what the gate compares, and what it is comparing it to](./done/RFC-0.24-003-abi-snapshot-identity.md) | 0.24.0 |

### 0.25

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.25-001 | [The External Interrupt Plane — and the first console input path](./done/RFC-0.25-001-external-interrupt-plane.md) | 0.25.0 |
| 0.25-002 | [Adopt the 5-folder RFC lifecycle policy, and make RFC 000 say what the project actually does](./done/RFC-0.25-002-rfc-lifecycle-policy-adoption.md) | 0.25.0 |

### 0.26

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.26-001 | [The scheduler priority defect — and what depends on it](./done/RFC-0.26-001-scheduler-priority-unification.md) | 0.26.0 |
| 0.26-004 | [Readiness needs a channel of its own](./done/RFC-0.26-004-readiness-channel.md) | 0.26.0, with errata |

### 0.27

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.27-001 | [Nothing verifies what our documents say about themselves](./done/RFC-0.27-001-document-self-verification.md) | 0.27.0 |
| 0.27-002 | [`try_send` does not try — the one-way send contract](./done/RFC-0.27-002-one-way-send-contract.md) | 0.27.0 |
| 0.27-003 | [The standards mapping](./done/RFC-0.27-003-standards-mapping.md) | 0.27.0 |
| 0.27-004 | [Evidence that survives the run that produced it](./done/RFC-0.27-004-evidence-that-survives.md) | 0.27.0 |

### 0.28

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.28-001 | [The readiness protocol is split in two, and its completion signal cannot fire](./done/RFC-0.28-001-readiness-topology.md) | 0.28.0, with errata |
| 0.28-002 | [Thirty-five hand-rolled syscall blocks, two register-contract bugs, and one wrapper that was already correct](./done/RFC-0.28-002-syscall-asm-consolidation.md) | 0.28.0 |
| 0.28-003 | [The blocked-recv rendezvous exists — the test just cannot name the task](./done/RFC-0.28-003-blocked-recv-rendezvous.md) | 0.28.0 |
| 0.28-004 | [The wrapper crate worked around its own helpers instead of fixing them](./done/RFC-0.28-004-syscall-helper-contracts.md) | 0.28.0 |
| 0.28-005 | [Three tools, three different answers to "what is this repository?"](./done/RFC-0.28-005-scan-scope-and-sweep.md) | 0.28.0 |

### 0.29

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.29-001 | [305 tests nothing runs, and five lists that disagree about one thing](./done/RFC-0.29-001-tests-that-run-and-lists-that-derive.md) | 0.29.0 |
| 0.29-002 | [The gate that blocks releases on open errata cannot see one that has a comment](./done/RFC-0.29-002-predicates-that-parse.md) | 0.29.0 |

### 0.30

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.30-001 | [The reproducibility check compares a file to itself, and the kernel is not in the baseline](./done/RFC-0.30-001-reproducibility-that-reproduces.md) | 0.30.0 |
| 0.30-002 | [Four subchecks that fail without saying which, and a baseline step nothing enforces](./done/RFC-0.30-002-checks-that-name-themselves.md) | 0.30.0 |
| 0.30-003 | [The toolchain is declared in twenty-two places, and no artefact records which one built it](./done/RFC-0.30-003-a-toolchain-that-records-itself.md) | 0.30.0 |

### 0.31

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.31-001 | [Six milestones the smoke runner accepts and nothing can pass](./done/RFC-0.31-001-milestones-that-can-pass.md) | 0.31.0, with errata |
| 0.31-002 | [A CI that builds the product](./done/RFC-0.31-002-ci-that-builds-the-product.md) | 0.31.0 |
| 0.31-003 | [A toolchain that is current, and stays that way](./done/RFC-0.31-003-a-toolchain-that-stays-current.md) | 0.31.0 |

### 0.32

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.32-001 | [A fuzz harness that has never run, aimed mostly at formats with nothing to parse](./done/RFC-0.32-001-fuzzing-that-fuzzes.md) | 0.32.0 |
| 0.32-002 | [Bytes from another service are not a struct](./done/RFC-0.32-002-bytes-are-not-a-struct.md) | 0.32.0 |
| 0.32-003 | [Documentation that can be found](./done/RFC-0.32-003-documentation-that-can-be-found.md) | 0.32.0 |
| 0.32-004 | [Advisories that exist](./done/RFC-0.32-004-advisories-that-exist.md) | 0.32.0 |

### 0.33

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.33-001 | [A boot control that controls boot](./done/RFC-0.33-001-a-boot-control-that-controls-boot.md) | 0.33.0 |
| 0.33-002 | [Who Fjell is for](./done/RFC-0.33-002-who-fjell-is-for.md) | 0.33.0 |
| 0.33-003 | [Schemas that describe the bytes](./done/RFC-0.33-003-schemas-that-describe-the-bytes.md) | 0.33.0, with errata |
| 0.33-004 | [Checks that cover what they claim](./done/RFC-0.33-004-checks-that-cover-what-they-claim.md) | 0.33.0 |
| 0.33-005 | [A parser with no tree](./done/RFC-0.33-005-a-parser-with-no-tree.md) | 0.33.0 |
| 0.34-001 | [A second presentation](./done/RFC-0.34-001-a-second-presentation.md) | 0.33.0, with errata |
| 0.34-002 | [What the machine tells a person](./done/RFC-0.34-002-what-the-machine-tells-a-person.md) | 0.33.0 |
| 0.34-003 | [What the instruments cannot see](./done/RFC-0.34-003-what-the-instruments-cannot-see.md) | 0.33.0 |

### 0.34

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.34-004 | [A word that claims an authority it does not carry](./done/RFC-0.34-004-a-word-that-claims-an-authority.md) | 0.34.0 |
| 0.34-005 | [The presentation in the threat model](./done/RFC-0.34-005-the-presentation-in-the-threat-model.md) | 0.34.0 |

### 0.35

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.35-001 | [The capabilities the update path never had](./done/RFC-0.35-001-the-capabilities-the-update-path-never-had.md) | 0.35.0, with errata |
| 0.35-002 | [Protocols and authority nobody serves](./done/RFC-0.35-002-protocols-and-authority-nobody-serves.md) | 0.35.0 |
| 0.35-003 | [Instruments that answer the question you asked](./done/RFC-0.35-003-instruments-that-answer-the-question-you-asked.md) | 0.35.0 |
| 0.35-004 | [Two digests that describe themselves](./done/RFC-0.35-004-two-digests-that-describe-themselves.md) | 0.35.0 |

### 0.36

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.36-001 | [A field must say what it is](./done/RFC-0.36-001-a-field-must-say-what-it-is.md) | 0.36.0 |
| 0.36-002 | [A benchmark flag that does what it says](./done/RFC-0.36-002-a-benchmark-flag-that-does-what-it-says.md) | 0.36.0 |

### 0.37

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.37-001 | [A bundle gets asked for and produced](./done/RFC-0.37-001-a-bundle-gets-asked-for-and-produced.md) | 0.37.0 |
| 0.37-002 | [Instruments that cannot be bought](./done/RFC-0.37-002-instruments-that-cannot-be-bought.md) | 0.37.0 |

### 0.38

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.38-001 | [The measurement chain measures something](./done/RFC-0.38-001-the-measurement-chain-measures-something.md) | 0.38.0 |
| 0.38-002 | [A lease binding needs the authority it claims](./done/RFC-0.38-002-a-lease-binding-needs-the-authority-it-claims.md) | 0.38.0 |
| 0.38-003 | [A non-blocking receive must not strand its sender](./done/RFC-0.38-003-a-non-blocking-receive-must-not-strand-its-sender.md) | 0.38.0 |
| 0.38-004 | [A lease binding is set once](./done/RFC-0.38-004-a-lease-binding-is-set-once.md) | 0.38.0 |

### 0.39

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.39-001 | [The chain records who actually said it](./done/RFC-0.39-001-the-chain-records-who-actually-said-it.md) | 0.39.0 |
| 0.39-002 | [The head is readable, and says how much of it is real](./done/RFC-0.39-002-the-head-is-readable-and-says-how-much-of-it-is-real.md) | 0.39.0 |
| 0.39-003 | [Find out why a live page reads as zeros](./done/RFC-0.39-003-find-out-why-a-live-page-reads-as-zeros.md) | 0.39.0 |
| 0.39-004 | [A revoked frame stops being reachable](./done/RFC-0.39-004-a-revoked-frame-stops-being-reachable.md) | 0.39.0 |

### 0.40

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.40-001 | [The attestation record stops asserting what never happened](./done/RFC-0.40-001-the-attestation-record-stops-asserting-what-never-happened.md) | 0.40.0 |
| 0.40-002 | [A revocation is audited under a code the decoder knows](./done/RFC-0.40-002-a-revocation-is-audited-under-a-code-the-decoder-knows.md) | 0.40.0 |
| 0.40-003 | [The allocator's tests get a home a gate can run](./done/RFC-0.40-003-the-allocators-tests-get-a-home-a-gate-can-run.md) | 0.40.0 |

### 0.41

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.41-001 | [The audit trail reaches someone, and says when it did not](./done/RFC-0.41-001-the-audit-trail-reaches-someone-and-says-when-it-did-not.md) | 0.41.0 |
| 0.41-002 | [No service receives on a shared endpoint object](./done/RFC-0.41-002-no-service-receives-on-a-shared-endpoint-object.md) | 0.41.0, with errata |
| 0.41-003 | [The attestation record's remaining placeholders stop reading as state](./done/RFC-0.41-003-the-attestation-records-placeholders-stop-reading-as-state.md) | 0.41.0 |
| 0.41-004 | [Frame reservation is all-or-nothing, and its doc says what it does](./done/RFC-0.41-004-frame-reservation-is-all-or-nothing.md) | 0.41.0 |
| 0.41-005 | [A gate catches prose that still asserts a closed erratum](./done/RFC-0.41-005-a-gate-catches-prose-that-still-asserts-a-closed-erratum.md) | 0.41.0 |
| 0.41-006 | [The intermittent boot fault gets a cause](./done/RFC-0.41-006-the-intermittent-boot-fault-gets-a-cause.md) | 0.41.0 |

### 0.42

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.42-001 | [Every capability has a revocation path, and the premise that says so is enforced](./done/RFC-0.42-001-every-capability-has-a-revocation-path.md) | 0.42.0 |
| 0.42-002 | [User space can read a clock, and the timer stays dormant](./done/RFC-0.42-002-user-space-can-read-a-clock.md) | 0.42.0 |
| 0.42-003 | [`storaged` writes where it is told, and the success it reports is the write that was asked for](./done/RFC-0.42-003-storaged-writes-where-it-is-told.md) | 0.42.0 |

### 0.43

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.43-001 | [The solver pin is enforced, and the comment stops describing what the code does not do](./done/RFC-0.43-001-the-solver-pin-is-enforced.md) | 0.43.0 |
| 0.43-002 | [Every declaration is visible to the instrument that checks it](./done/RFC-0.43-002-every-declaration-is-visible-to-the-instrument-that-checks-it.md) | 0.43.0 |
| 0.43-003 | [`driver-virtio-net` says only what it does](./done/RFC-0.43-003-driver-virtio-net-says-only-what-it-does.md) | 0.43.0 |
| 0.43-004 | [The milestone's RFCs move by one command](./done/RFC-0.43-004-the-milestones-rfcs-move-by-one-command.md) | 0.43.0 |

### 0.44

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.44-001 | [The attestation can be asked for, and the export nobody wants goes](./done/RFC-0.44-001-the-attestation-can-be-asked-for.md) | 0.44.0 |

### 0.45

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.45-001 | [The test environment presents a NIC, and the driver reports only what it read](./done/RFC-0.45-001-the-test-environment-presents-a-nic.md) | 0.45.0 |
| 0.45-002 | [Capability installation is made to run — narrowly — and the broker's grant is lease-bound](./done/RFC-0.45-002-capability-installation-runs-and-the-brokers-grant-is-lease-bound.md) | 0.45.0 |
| 0.45-003 | [An RFC marked `Implemented` shows that its mechanism runs](./done/RFC-0.45-003-an-implemented-rfc-shows-that-its-mechanism-runs.md) | 0.45.0 |

### 0.46

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.46-001 | [Lease slots are recycled, and the proof says why that is safe](./done/RFC-0.46-001-lease-slots-are-recycled-and-the-proof-says-why-that-is-safe.md) | 0.46.0 |
| 0.46-002 | [An installer derives a capability it holds; it does not fabricate one from an integer](./done/RFC-0.46-002-an-installer-derives-a-capability-it-holds.md) | 0.46.0 |
| 0.46-003 | [The kernel bounds revocation itself — a lease is revoked by its owner](./done/RFC-0.46-003-the-kernel-bounds-revocation-itself.md) | 0.46.0 |

### 0.47

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.47-001 | [`require_cap` becomes the sole authority path, in fact](./done/RFC-0.47-001-require-cap-is-the-sole-authority-path-in-fact.md) | 0.47.0 |
| 0.47-002 | [The lifecycle policy's kept rules are written down, and a check can find them missing](./done/RFC-0.47-002-the-lifecycle-policys-kept-rules-are-written-down.md) | 0.47.0 |

### 0.48

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.48-001 | [A bootstrap capability can be taken back — measured first, designed second](./done/RFC-0.48-001-a-bootstrap-capability-can-be-taken-back.md) | 0.48.0 |
| 0.48-002 | [A safety annotation describes the operation it is attached to — and the audit says what it cannot know](./done/RFC-0.48-002-a-safety-annotation-describes-the-operation-it-annotates.md) | 0.48.0 |
| 0.48-003 | [A GitHub Release is published from a tag that has been checked](./done/RFC-0.48-003-a-release-is-published-from-a-tag-that-has-been-checked.md) | 0.48.0 |

### 0.49

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.49-001 | [A task the system can stop, and a slot it can take back — measured first, designed second](./done/RFC-0.49-001-a-task-the-system-can-stop-and-a-slot-it-can-take-back.md) | 0.49.0 |
| 0.49-002 | [The ABI declares only syscalls the kernel dispatches — `MmioUnmap` built, `DmaShare` decided, the gate made a rule](./done/RFC-0.49-002-the-abi-declares-only-syscalls-the-kernel-dispatches.md) | 0.49.0 |
| 0.49-003 | [The next Pages failure yields evidence — and what I did and did not do of the small items](./done/RFC-0.49-003-a-pages-failure-yields-evidence-and-the-small-items-said-plainly.md) | 0.49.0 |

### 0.50

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.50-001 | [The kernel's decidable logic runs outside a boot — the 27 tests that never compiled, and the one that was never written](./done/RFC-0.50-001-the-kernels-decidable-logic-runs-outside-a-boot.md) | 0.50.0 |
| 0.50-002 | [The published interface is checked against the interface — `syscall-doc`, and the check that was named for this and aimed at three source files](./done/RFC-0.50-002-the-published-interface-is-checked-against-the-interface.md) | 0.50.0 |
| 0.50-003 | [A driver gives back the device memory it does not use — and `storaged`'s scan says what it does](./done/RFC-0.50-003-a-driver-gives-back-the-device-memory-it-does-not-use.md) | 0.50.0 |
| 0.50-004 | [The small items said plainly — E-135's repair and its three-set check, the `MmioUnmap` comments and the sweep for their shape, criterion 9's classification, and the figure that is not mine](./done/RFC-0.50-004-the-small-items-said-plainly.md) | 0.50.0 |

### 0.51

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.51-001 | [A task the system can bring back — the frames, the restart, and the bound, as one design](./done/RFC-0.51-001-a-task-the-system-can-bring-back.md) | 0.51.0 |
| 0.51-002 | [No one task can take the mapping table from everyone else — a per-owner quota with its own refusal](./done/RFC-0.51-002-no-one-task-can-take-the-mapping-table-from-everyone-else.md) | 0.51.0 |
| 0.51-003 | [A boot grant names the rights it confers — nineteen sites, no default set](./done/RFC-0.51-003-a-boot-grant-names-the-rights-it-confers.md) | 0.51.0 |
| 0.51-004 | [The small items said plainly — criterion 3 in the runner, a runner that says what it leaves out, the CI census, and a release record that carries its table](./done/RFC-0.51-004-the-small-items-said-plainly.md) | 0.51.0 |

### 0.54

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.54-001 | [The boot reads the store before it formats it — and a store it cannot read is not formatted at all](./done/RFC-0.54-001-the-boot-reads-the-store-before-it-formats-it.md) | 0.54.0 |

### 0.55

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.55-001 | [The boot reads the boot-control block before it overwrites it](./done/RFC-0.55-001-the-boot-reads-the-boot-control-block-before-it-overwrites-it.md) | 0.55.0 |
| 0.55-002 | [The small items said plainly](./done/RFC-0.55-002-the-small-items-said-plainly.md) | 0.55.0 |
| 0.55-004 | [What ships is decided by the record, not by the filename](./done/RFC-0.55-004-what-ships-is-decided-by-the-record-not-the-filename.md) | 0.55.0 |
| 0.55-005 | [One source for who does what — the repository stops keeping its own copy, and an unreviewed cut costs the owner's signature](./done/RFC-0.55-005-the-cut-is-the-architects-and-the-role-source-is-not-in-this-repository.md) | 0.55.0 |

### 0.56

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.55-003 | [The boot-control block carries a change into the next boot, and the sector a service may write is decided by the disk's owner](./done/RFC-0.55-003-the-boot-control-block-carries-a-change-into-the-next-boot.md) | 0.56.0, with errata |
| 0.56-001 | [One definition of a run's summary, and a run that declares what it ran against](./done/RFC-0.56-001-one-definition-of-a-runs-summary-and-a-run-that-declares-what-it-ran.md) | 0.56.0 |
| 0.56-002 | [A citation a released record carries leads somewhere a reader can go](./done/RFC-0.56-002-a-citation-a-released-record-carries-leads-somewhere-a-reader-can-go.md) | 0.56.0 |
| 0.56-003 | [The small items said plainly — an unread requirement, and a published remedy that cannot work](./done/RFC-0.56-003-the-small-items-said-plainly.md) | 0.56.0 |
| 0.56-004 | [A procedure document does not get to assert what happened](./done/RFC-0.56-004-a-procedure-document-does-not-get-to-assert-what-happened.md) | 0.56.0 |
| 0.56-005 | [The published Pages remedy cannot work, and a job re-run is not a re-dispatch](./done/RFC-0.56-005-the-published-pages-remedy-cannot-work.md) | 0.56.0 |
| 0.56-006 | [An implemented RFC's evidence cannot be rewritten by the run that attests it](./done/RFC-0.56-006-an-implemented-rfcs-evidence-cannot-be-rewritten-by-the-run-it-attests.md) | 0.56.0 |
| 0.57-003 | [The list a page shows a reader is the list the parse reads](./done/RFC-0.57-003-the-list-a-page-shows-a-reader-is-the-list-the-parse-reads.md) | 0.56.0 |

*No RFC was released with 0.19, 0.52 or 0.53.*

---

## Accepted (accepted/) — 11 RFCs

They move to `done/` when 0.57.0 is released. The work of the first nine is done and accepted. The audit of the documentation (2026-12-31) found eleven places where the code broke a rule. RFC-0.57-012 repaired all of them and is accepted. One gate has to learn about calls that were retired. RFC-0.57-011 comes after that. No release is made before that.

| RFC | Title | Ships in |
|-----|-------|----------|
| 0.57-001 | [The roadmap says where the project is going, and a check knows when it stopped saying](./accepted/RFC-0.57-001-the-roadmap-says-where-the-project-is-going-and-a-check-knows-when-it-stopped.md) | 0.57 |
| 0.57-002 | [Every page that says how a mechanism behaves is read against the mechanism](./accepted/RFC-0.57-002-every-page-that-says-how-a-mechanism-behaves-is-read-against-the-mechanism.md) | 0.57 |
| 0.57-004 | [The changelog points at the record, and holds a window rather than everything](./accepted/RFC-0.57-004-the-changelog-points-at-the-record-and-holds-a-window-rather-than-everything.md) | 0.57 |
| 0.57-005 | [The copy being written is never the one the node would need](./accepted/RFC-0.57-005-the-copy-being-written-is-never-the-one-the-node-would-need.md) | 0.57 |
| 0.57-006 | [The proof that blocks a release is of the decision the boot makes](./accepted/RFC-0.57-006-the-proof-that-blocks-a-release-is-of-the-decision-the-boot-makes.md) | 0.57 |
| 0.57-007 | [The node says only what it checked](./accepted/RFC-0.57-007-the-node-says-only-what-it-checked.md) | 0.57 |
| 0.57-008 | [A message carries what was sent and nothing else](./accepted/RFC-0.57-008-a-message-carries-what-was-sent-and-nothing-else.md) | 0.57 |
| 0.57-009 | [A demo that cannot pass is not kept](./accepted/RFC-0.57-009-a-demo-that-cannot-pass-is-not-kept.md) | 0.57 |
| 0.57-010 | [A signature covers the file and not a weak checksum of it](./accepted/RFC-0.57-010-a-signature-covers-the-file-and-not-a-weak-checksum-of-it.md) | 0.57 |
| 0.57-011 | [A requirement cannot be lost or reworded without being seen](./accepted/RFC-0.57-011-a-requirement-cannot-be-lost-or-reworded-unseen.md) | 0.57 |
| 0.57-012 | [Where the code breaks one of its own rules, the code is repaired](./accepted/RFC-0.57-012-where-the-code-breaks-one-of-its-own-rules-the-code-is-repaired.md) | 0.57 |

`accepted/README.md` keeps the folder in a fresh clone when this list is empty.

---

## Proposed (proposed/) — 0 RFCs

`proposed/README.md` keeps the folder in a fresh clone when this list is empty.

---

## Archive (archive/) — 3 RFCs

| RFC | Title | Why |
|-----|-------|-----|
| 043 | [v0.2 security boundary release gate](./archive/043-v02-security-boundary-release-gate.md) | Replaced by 059: its list of conditions could not be checked |
| 0.26-002 | [The ABDD path must synchronise, not assume](./archive/RFC-0.26-002-abdd-path-synchronisation.md) | Replaced by 0.26-004. It assumed a signal that did not exist |
| 0.26-003 | [The blocked-recv test needs a rendezvous it cannot currently have](./archive/RFC-0.26-003-ipc-blocked-recv-rendezvous.md) | Replaced by 0.28-003. It assumed that no such signal can be had. The kernel can be asked |

---
