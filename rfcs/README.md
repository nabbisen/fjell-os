# Fjell OS — RFC Index

**Folder is the source of truth for state** — [RFC 000, § Folder
layout](./done/000-rfc-lifecycle-policy.md#folder-layout--the-5-folder-variant-as-adopted).

> This line previously cited RFC 000 for that rule while RFC 000 did not
> state it — it mentioned folders zero times. The citation was removed
> rather than propagated, and restored here now that RFC-0.25-002 R2 has
> written the rule into RFC 000's merged successor.

```
rfcs/
  proposed/   — under review
  accepted/   — signed off; implementer may start; not yet shipped
  done/       — implemented; historical record
  archive/    — withdrawn or superseded
  handoffs/   — companion execution docs; status inherited from the RFC
```

**5-folder variant**, adopted 2026-08-03 (RFC-0.25-002). Every folder listed
here exists. `rfc-status-folder` reads `proposed/`, `accepted/` and `done/` and
enforces that each RFC's Status field matches its folder.

---

## Implemented (done/) — 257 files

256 RFCs plus `v0.7.x-index.md`, an overview page for the v0.7.x patch set
below — it is not itself an RFC and carries no Status field.

### v0.1.0 — M0–M8 prototype (000–025, 048–059)

| ID | Title | Shipped |
|----|-------|---------|
| 000 | [RFC Lifecycle Policy](./done/000-rfc-lifecycle-policy.md) | v0.1.0 |
| 001 | [Fix t5/t6 register save in trap entry](./done/001-fix-trap-entry-t5-t6-register-save.md) | v0.1.0 |
| 002 | [Fix BootControlBlock initial slot B state](./done/002-fix-bootcontrolblock-slot-b-initial-state.md) | v0.1.0 |
| 003 | [Fix fjell-kernel Cargo.toml version pin](./done/003-fix-fjell-kernel-version-pin.md) | v0.1.0 |
| 004 | [Capability gating for TaskSpawn / TaskStart / Lease syscalls](./done/004-capability-gating-task-lease-syscalls.md) | v0.1.0 |
| 005 | [sys_mmio_map — exclude kernel RAM](./done/005-sys-mmio-map-ram-exclusion.md) | v0.1.0 |
| 006 | [LeaseBinding in Capability](./done/006-lease-binding-in-capability.md) | v0.1.0 |
| 007 | [Per-task DMA allocator](./done/007-per-task-dma-allocator.md) | v0.1.0 |
| 008 | [CRC32 for BootControlBlock and StoreSuperblock](./done/008-bootcontrolblock-crc32.md) | v0.1.0 |
| 009 | [W^X enforcement for kernel page table](./done/009-wx-kernel-page-permissions.md) | v0.1.0 |
| 010 | [Generation field in task handle ABI](./done/010-task-handle-generation-abi.md) | v0.1.0 |
| 011 | [Service plane separation](./done/011-service-separation.md) | v0.1.0 |
| 012 | [Real digest verification](./done/012-real-digest-verification.md) | v0.1.0 |
| 013 | [Create ADRs 0006–0010 for M6/M7](./done/013-adr-creation-m6-m7.md) | v0.1.0 |
| 014 | [Complete capability gating](./done/014-complete-capability-gating.md) | v0.1.0 |
| 015 | [Lease validation in IPC / cap paths](./done/015-lease-validation-in-ipc-cap-paths.md) | v0.1.0 |
| 016 | [MmioRegion capability](./done/016-mmio-region-capability.md) | v0.1.0 |
| 017 | [DmaRegion capability](./done/017-dma-region-capability.md) | v0.1.0 |
| 018 | [W^X three-region linker alignment](./done/018-wx-three-region-linker-align.md) | v0.1.0 |
| 019 | [sys_ipc_try_recv + cooperative service loop](./done/019-ipc-try-recv-cooperative-services.md) | v0.1.0 |
| 020 | [Audit drain implementation](./done/020-audit-drain-implementation.md) | v0.1.0 |
| 021 | [cap-broker real policy evaluation](./done/021-cap-broker-policy-evaluation.md) | v0.1.0 |
| 022 | [sys_task_start entry_pc / stack_top validation](./done/022-task-start-entry-validation.md) | v0.1.0 |
| 023 | [BCB mirror selection test](./done/023-bcb-mirror-selection-tests.md) | v0.1.0 |
| 024 | [Release freeze and scope declaration](./done/024-release-freeze-and-scope-declaration.md) | v0.1.0 |
| 025 | [CI / QEMU automation foundation](./done/025-ci-qemu-automation-foundation.md) | v0.1.0 |
| 048 | [Handle-based require_cap for task/lease syscalls](./done/048-handle-based-require-cap-task-lease-syscalls.md) | v0.1.0 |
| 049 | [Capability management rights enforcement](./done/049-capability-management-rights-enforcement.md) | v0.1.0 |
| 050 | [Specific-error-code negative tests](./done/050-specific-error-code-negative-tests.md) | v0.1.0 |
| 051 | [Device VMA range and MMIO mapping correctness](./done/051-device-vma-range-mmio-mapping-correctness.md) | v0.1.0 |
| 052 | [DMA region-table-full rollback and cap-based revoke](./done/052-dma-table-full-rollback-cap-based-revoke.md) | v0.1.0 |
| 053 | [Audit drain no-loss ordering](./done/053-audit-drain-no-loss-ordering.md) | v0.1.0 |
| 054 | [sys_audit_drain unified require_cap](./done/054-audit-drain-unified-require-cap.md) | v0.1.0 |
| 055 | [Kernel-attested sender identity in IPC](./done/055-kernel-attested-sender-identity-ipc.md) | v0.1.0 |
| 056 | [cap-broker capability installation primitive](./done/056-cap-broker-capability-installation-primitive.md) | v0.1.0 |
| 057 | [bootctl service extraction](./done/057-bootctl-service-extraction.md) | v0.1.0 |
| 058 | [service-manager READY tracking](./done/058-service-manager-ready-tracking.md) | v0.1.0 |
| 059 | [v0.2.12 release-gate criteria](./done/059-v0_2_12-release-gate-criteria.md) | v0.1.0 |

### v0.1.x stabilisation (026–030, 044–047)

| ID | Title | Shipped |
|----|-------|---------|
| 026 | [Negative test harness](./done/026-negative-test-harness.md) | v0.1.2 |
| 027 | [Threat model and security boundary documentation](./done/027-threat-model-and-security-boundaries.md) | v0.1.2 |
| 028 | [Syscall, ABI, and protocol inventory](./done/028-syscall-abi-protocol-inventory.md) | v0.1.2 |
| 029 | [Capability / lease enforcement audit](./done/029-capability-lease-enforcement-audit.md) | v0.1.3 |
| 030 | [MMIO / DMA boundary audit](./done/030-mmio-dma-boundary-audit.md) | v0.1.3 |
| 044 | [Audit / snapshot / semantic evidence audit](./done/044-audit-snapshot-semantic-evidence-audit.md) | v0.1.3 |
| 045 | [ADR and documentation synchronization](./done/045-adr-and-documentation-synchronization.md) | v0.1.4 |
| 046 | [v0.1.x release checklist](./done/046-v01x-release-checklist.md) | v0.1.4 |
| 047 | [v0.2 preparation backlog](./done/047-v02-preparation-backlog.md) | v0.1.5 |

### v0.2.0 — Security Boundary Closure (031–043)

| ID | Title | Shipped |
|----|-------|---------|
| 031 | [Unified capability enforcement (require_cap)](./done/031-unified-capability-enforcement.md) | v0.2.0 |
| 032 | [Capability slot drop and CSpace GC](./done/032-capability-slot-drop-cspace-gc.md) | v0.2.0 |
| 033 | [Lease epoch revocation integration](./done/033-lease-epoch-revocation-integration.md) | v0.2.0 |
| 034 | [Blocked IPC revocation semantics](./done/034-blocked-ipc-revocation-semantics.md) | v0.2.0 |
| 035 | [MmioRegion capability and MMIO ABI change](./done/035-mmio-region-capability-abi-change.md) | v0.2.0 |
| 036 | [DmaRegion capability, zeroize, and quarantine](./done/036-dma-region-capability-zeroize-quarantine.md) | v0.2.0 |
| 037 | [Non-blocking IPC, cooperative loop, timer fail-safe](./done/037-non-blocking-ipc-cooperative-loop-timer-fail-safe.md) | v0.2.0 |
| 038 | [Service plane separation foundation](./done/038-service-plane-separation-foundation.md) | v0.2.0 |
| 039 | [Safe user copy and real audit drain](./done/039-safe-user-copy-and-real-audit-drain.md) | v0.2.0 |
| 040 | [cap-broker bootstrap handoff and default-deny](./done/040-cap-broker-bootstrap-default-deny.md) | v0.2.0 |
| 041 | [Persistent evidence hardening](./done/041-persistent-evidence-hardening.md) | v0.2.0 |
| 042 | [v0.2 negative test expansion](./done/042-v02-negative-test-expansion.md) | v0.2.0 |
| 043 | [v0.2 security boundary release gate](./done/043-v02-security-boundary-release-gate.md) | v0.2.0 |

### v0.3.0 — Hardware Trust Abstraction

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.3-001 | [HardwareTrustProvider Interface and Provider Registry](./done/RFC-v0.3-001-hardwaretrustprovider-interface-and-provider-registry.md) | v0.3.0 |
| v0.3-002 | [Keyring, Key Purpose, Signature Provider, and Key Epoch Model](./done/RFC-v0.3-002-keyring-key-purpose-signature-provider-and-key-epoch-model.md) | v0.3.0 |
| v0.3-003 | [Anti-Rollback Metadata and upgraded Confirmation Hardening](./done/RFC-v0.3-003-anti-rollback-metadata-and-upgraded-local-confirmation-hardening.md) | v0.3.0 |
| v0.3-004 | [Local Attestation Profile v2 and Measurement Binding](./done/RFC-v0.3-004-local-attestation-profile-v2-and-measurement-binding.md) | v0.3.0 |

### v0.4.0 — Secure Networking Stack

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.4-001 | [virtio-net User-Space Driver and Network Device Capabilities](./done/RFC-v0.4-001-virtio-net-user-space-driver-and-network-device-capabilities.md) | v0.4.0 |
| v0.4-002 | [Minimal netd Packet and Session Service](./done/RFC-v0.4-002-minimal-netd-packet-and-session-service.md) | v0.4.0 |
| v0.4-003 | [secure-transportd Authenticated Control-Plane Channel](./done/RFC-v0.4-003-secure-transportd-authenticated-control-plane-channel.md) | v0.4.0 |
| v0.4-004 | [Remote Update Metadata Fetch and Staged upgraded Integration](./done/RFC-v0.4-004-remote-update-metadata-fetch-and-staged-upgraded-integration.md) | v0.4.0 |
| v0.4-005 | [Remote Diagnostics and Attestation Transport Foundation](./done/RFC-v0.4-005-remote-diagnostics-and-attestation-transport-foundation.md) | v0.4.0 |

### v0.5.0 — Multi-Platform Foundation and Semantic API Stabilization

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.5-001 | [PlatformProfile and BoardProfile Format](./done/RFC-v0.5-001-platformprofile-and-boardprofile-format.md) | v0.5.0 |
| v0.5-002 | [Device Discovery Strategy — DTB / ACPI and devmgr Boundary](./done/RFC-v0.5-002-device-discovery-strategy-dtb-acpi-and-devmgr-boundary.md) | v0.5.0 |
| v0.5-003 | [Architecture Boundary Cleanup and Second-Platform Preparation](./done/RFC-v0.5-003-architecture-boundary-cleanup-and-second-platform-preparation.md) | v0.5.0 |
| v0.5-004 | [Semantic API Stabilization and Compatibility Policy](./done/RFC-v0.5-004-semantic-api-stabilization-and-compatibility-policy.md) | v0.5.0 |
| v0.5-005 | [Text Proxy Hardening and Critical-Intent Rendering](./done/RFC-v0.5-005-text-proxy-hardening-and-critical-intent-rendering.md) | v0.5.0 |

### v0.6.0 — Verification Hardening

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.6-001 | [Capability, IPC, and Lease Property-Test Harness](./done/RFC-v0.6-001-capability-ipc-and-lease-property-test-harness.md) | v0.6.0 |
| v0.6-002 | [Store Recovery and Boot-Control State-Machine Model Tests](./done/RFC-v0.6-002-store-recovery-and-boot-control-state-machine-model-tests.md) | v0.6.0 |
| v0.6-003 | [Semantic Schema Compatibility and Format Fuzzing](./done/RFC-v0.6-003-semantic-schema-compatibility-and-format-fuzzing.md) | v0.6.0 |
| v0.6-004 | [Unsafe Boundary Inventory and Audit Automation](./done/RFC-v0.6-004-unsafe-boundary-inventory-and-audit-automation.md) | v0.6.0 |

### v0.7.0 — Distributed Snapshot Sync Foundation

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.7-001 | [Node Identity and Snapshot Exchange Trust Model](./done/RFC-v0.7-001-node-identity-and-snapshot-exchange-trust-model.md) | v0.7.0 |
| v0.7-002 | [Signed Snapshot Export and Import Verification](./done/RFC-v0.7-002-signed-snapshot-export-and-import-verification.md) | v0.7.0 |
| v0.7-003 | [Measurement Audit Policy and Release Summary Sync](./done/RFC-v0.7-003-measurement-audit-policy-and-release-summary-sync.md) | v0.7.0 |
| v0.7-004 | [Conflict Domain Metadata and Offline-First Sync Queue](./done/RFC-v0.7-004-conflict-domain-metadata-and-offline-first-sync-queue.md) | v0.7.0 |

### v0.7.x — Incremental hardening patches

Filed in response to two architect review documents covering v0.7.0; see
[`v0.7.x-index.md`](./done/v0.7.x-index.md) for the reviews' findings and fix
ordering (not itself an RFC).

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.7.1-001 | [Release Metadata and Reproducibility](./done/RFC-v0.7.1-001-release-metadata-and-reproducibility.md) | v0.7.1 |
| v0.7.1-002 | [CI Coverage and Verification Gate Activation](./done/RFC-v0.7.1-002-ci-coverage-and-verification-gates.md) | v0.7.4 |
| v0.7.1-003 | [Service Plane Integration for v0.4–v0.7 Services](./done/RFC-v0.7.1-003-service-plane-integration.md) | v0.7.1 |
| v0.7.2-001 | [Distributed Sync Service IPC Wiring](./done/RFC-v0.7.2-001-distributed-sync-service-wiring.md) | v0.7.3 |
| v0.7.2-002 | [Snapshot Envelope Size Safety and Conflict-Domain Merge Rules](./done/RFC-v0.7.2-002-snapshot-envelope-safety-and-merge-rules.md) | v0.7.1 |
| v0.7.2-003 | [NodeIdentity Constructor Safety and Trust Mode Fail-Closed](./done/RFC-v0.7.2-003-node-identity-safety-and-trust-mode-fail-closed.md) | v0.7.2 |
| v0.7.3-001 | [v0.4 Networking Runtime Completion](./done/RFC-v0.7.3-001-networking-runtime-completion.md) | v0.7.2 |
| v0.7.3-002 | [Crypto Profile Documentation and Production-Mode Gate](./done/RFC-v0.7.3-002-crypto-profile-documentation.md) | v0.7.1 |
| v0.7.4-001 | [DMA Lifetime Safety](./done/RFC-v0.7.4-001-dma-lifetime-safety.md) | v0.7.1 |
| v0.7.4-002 | [MMIO/DMA Mapping Failure and User-Copy Documentation](./done/RFC-v0.7.4-002-mmio-mapping-failure-and-user-copy-docs.md) | v0.7.1 |
| v0.7.4-003 | [Capability Authority Hardening](./done/RFC-v0.7.4-003-capability-authority-hardening.md) | v0.7.2 |
| v0.7.5-001 | [Semantic Catalog Ownership and Documentation Currency](./done/RFC-v0.7.5-001-catalog-ownership-and-documentation-currency.md) | v0.7.4 |

### v0.8.0 — Fleet / Edge Operations Plane

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.8-001 | [Fleet Identity, Enrollment, and Node Registry](./done/RFC-v0.8-001-fleet-identity-enrollment-and-node-registry.md) | v0.8.0 |
| v0.8-002 | [Semantic State Aggregation and Fleet View](./done/RFC-v0.8-002-semantic-state-aggregation-and-fleet-view.md) | v0.8.0 |
| v0.8-003 | [Staged Rollout Plan and Update Governance](./done/RFC-v0.8-003-staged-rollout-plan-and-update-governance.md) | v0.8.0 |
| v0.8-004 | [Remote Diagnostics and Recovery Intent](./done/RFC-v0.8-004-remote-diagnostics-and-recovery-intent.md) | v0.8.0 |
| v0.8-005 | [Policy Governance and Fleet Policy Distribution](./done/RFC-v0.8-005-policy-governance-and-fleet-policy-distribution.md) | v0.8.0 |

### v0.8.1 — Unsafe-audit hotfix

| ID | Title | Shipped |
|----|-------|---------|
| 060 | [`fjell-unsafe-audit` string-literal false positives](./done/060-unsafe-audit-string-literal-false-positives.md) | v0.8.1 |

### v0.9.0 — Developer Service Platform

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.9-001 | [Service SDK and Stable Service API Subset](./done/RFC-v0.9-001-service-sdk-and-stable-service-api-subset.md) | v0.9.0 |
| v0.9-002 | [Capability Request Manifest and Policy Lint](./done/RFC-v0.9-002-capability-request-manifest-and-policy-lint.md) | v0.9.0 |
| v0.9-003 | [Semantic Node Authoring Toolkit](./done/RFC-v0.9-003-semantic-node-authoring-toolkit.md) | v0.9.0 |
| v0.9-004 | [Bundle Builder and Signed Service Package](./done/RFC-v0.9-004-bundle-builder-and-signed-service-package.md) | v0.9.0 |
| v0.9-005 | [QEMU Developer Workflow and Service Test Harness](./done/RFC-v0.9-005-qemu-developer-workflow-and-service-test-harness.md) | v0.9.0 |

### v0.9.4 — v1.0 Direction and Identity

Identity / constraint RFC, not an implementation RFC — establishes the
archetypes (A1/A2/A3), non-goals, and commitments that bind v0.10 → v1.0.

| ID | Title | Shipped |
|----|-------|---------|
| 061 | [Fjell OS v1.0 Direction and Identity](./done/061-v1-direction-and-identity.md) | v0.9.4 |

### v0.10.0 — Release Maturity

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.10-001 | [v0.10 Release Maturity Overview](./done/RFC-v0.10-001-release-maturity-overview.md) | v0.10.0 |
| v0.10-002 | [ABI and Semantic Schema Compatibility Policy](./done/RFC-v0.10-002-abi-and-semantic-schema-compatibility-policy.md) | v0.10.0 |
| v0.10-003 | [Reproducible Build and Release Gate](./done/RFC-v0.10-003-reproducible-build-and-release-gate.md) | v0.10.0 |
| v0.10-004 | [Benchmark Baseline and Regression Tracking](./done/RFC-v0.10-004-benchmark-baseline-and-regression-tracking.md) | v0.10.0 |
| v0.10-005 | [Reference QEMU Fleet Deployment](./done/RFC-v0.10-005-reference-qemu-fleet-deployment.md) | v0.10.0 |
| v0.10-006 | [Documentation Maturity and Persona Guides](./done/RFC-v0.10-006-documentation-maturity-and-persona-guides.md) | v0.10.0 |
| v0.10-007 | [v1.0 Readiness Matrix](./done/RFC-v0.10-007-v1-readiness-matrix.md) | v0.10.0 |

### v0.11.0 — Trust Spine Hardening

| RFC | Title |
|-----|-------|
| v0.11-001 | [Trust Spine Hardening Overview](./done/RFC-v0.11-001-trust-spine-hardening-overview.md) |
| v0.11-002 | [Ed25519 Signature Provider and Real Crypto Backend](./done/RFC-v0.11-002-ed25519-signature-provider-and-real-crypto-backend.md) |
| v0.11-003 | [Bundle Signing Pipeline and Key Material Management](./done/RFC-v0.11-003-bundle-signing-pipeline-and-key-material-management.md) |
| v0.11-004 | [Keyring Rotation and Key Revocation Records](./done/RFC-v0.11-004-keyring-rotation-and-key-revocation-records.md) |
| v0.11-005 | [Replay Cache and Attestation Freshness](./done/RFC-v0.11-005-replay-cache-and-attestation-freshness.md) |

### v0.12.0 — First Real-World Deployment Profile

| RFC | Title |
|-----|-------|
| v0.12-001 | [Deployment Profile Hardening Overview](./done/RFC-v0.12-001-deployment-profile-hardening-overview.md) |
| v0.12-002 | [Real-Board Target Selection](./done/RFC-v0.12-002-real-board-target-selection.md) |
| v0.12-003 | [DTB and Boot Handoff Validation](./done/RFC-v0.12-003-dtb-and-boot-handoff-validation.md) |
| v0.12-004 | [Interrupt and MMIO Ordering Audit](./done/RFC-v0.12-004-interrupt-and-mmio-ordering-audit.md) |
| v0.12-005 | [Field Operations Notes and Deployment Guide](./done/RFC-v0.12-005-field-operations-notes-and-deployment-guide.md) |

### v0.13.0 — Fleet Reliability and Recovery Depth

| RFC | Title |
|-----|-------|
| v0.13-001 | [Fleet Reliability and Recovery Depth Overview](./done/RFC-v0.13-001-fleet-reliability-and-recovery-depth-overview.md) |
| v0.13-002 | [Fleet Split, Reconnect, and Reconciliation](./done/RFC-v0.13-002-fleet-split-reconnect-and-reconciliation.md) |
| v0.13-003 | [Key Compromise Recovery Playbook](./done/RFC-v0.13-003-key-compromise-recovery-playbook.md) |
| v0.13-004 | [Bulk Re-attestation and Staged Rollout Failure Handling](./done/RFC-v0.13-004-bulk-reattestation-and-staged-rollout-failure-handling.md) |
| v0.13-005 | [Disaster Recovery Patterns and Semantic Summary Consistency](./done/RFC-v0.13-005-disaster-recovery-patterns-and-semantic-summary-consistency.md) |

### v0.14.0 — Developer Ecosystem Trial

| RFC | Title |
|-----|-------|
| v0.14-001 | [Developer Ecosystem Trial Overview](./done/RFC-v0.14-001-developer-ecosystem-trial-overview.md) |
| v0.14-002 | [First Non-Trivial External Service (Reference)](./done/RFC-v0.14-002-first-non-trivial-external-service-reference.md) |
| v0.14-003 | [Typed Catalog Structs and Service Cookbook](./done/RFC-v0.14-003-typed-catalog-structs-and-service-cookbook.md) |
| v0.14-004 | [Bundle Publishing Flow and Local Artifact Registry](./done/RFC-v0.14-004-bundle-publishing-flow-and-local-artifact-registry.md) |
| v0.14-005 | [Developer Mode Tooling](./done/RFC-v0.14-005-developer-mode-tooling.md) |

### v0.15.0 — v1.0 Freeze Candidate

| RFC | Title |
|-----|-------|
| v0.15-001 | [v1.0 Freeze Candidate Overview](./done/RFC-v0.15-001-v1-freeze-candidate-overview.md) |
| v0.15-002 | [Threat Model Finalization](./done/RFC-v0.15-002-threat-model-finalization.md) |
| v0.15-003 | [Release Checklist and Security Advisory Process](./done/RFC-v0.15-003-release-checklist-and-security-advisory-process.md) |
| v0.15-004 | [Operator Recovery Guide and Field Documentation](./done/RFC-v0.15-004-operator-recovery-guide-and-field-documentation.md) |
| v0.15-005 | [v1.0 Non-Goals and Constraint Lock](./done/RFC-v0.15-005-v1-non-goals-and-constraint-lock.md) |

### v0.16.0 — Ed25519 Interoperability Closure and v1 Hardening Reviews

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.16-001 | [Ed25519 Interoperability Closure](./done/RFC-v0.16-001-ed25519-interoperability-closure.md) | v0.16.0 |
| v0.16-002 | [QEMU Fleet Partition Drill](./done/RFC-v0.16-002-qemu-fleet-partition-drill.md) | v0.16.0 |
| v0.16-003 | [Recovery Playbook Drill and Attestation](./done/RFC-v0.16-003-recovery-playbook-drill-and-attestation.md) | v0.16.0 |
| v0.16-004 | [RFC Errata and Drift Governance](./done/RFC-v0.16-004-rfc-errata-and-drift-governance.md) | v0.16.0 |
| v0.16-005 | [v1.0 Scope Reduction and Adversarial Reviews](./done/RFC-v0.16-005-v1-scope-reduction-and-reviews.md) | v0.16.0 |
| v0.16-006 | [Key Handling — Encryption at Rest](./done/RFC-v0.16-006-key-handling-encryption-patch.md) | v0.16.0 |
| v0.16-007 | [Runtime SDK Trial with fjell-config-sync](./done/RFC-v0.16-007-runtime-sdk-trial.md) | v0.16.0 |
| v0.16-008 | [Release Rehearsal and v1.0 Tag Gate](./done/RFC-v0.16-008-release-rehearsal-and-tag-gate.md) | v0.16.0 |

### v0.17/v0.18 — Selective Verus Adoption + Promotion (implemented)

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.17-002 | [Capability Rights Non-Amplification](./done/RFC-v0.17-002-capability-rights.md) | v0.17.0 (machine-checked v0.17.1) |
| v0.17-003 | [Lease Epoch Revocation](./done/RFC-v0.17-003-lease-epoch.md) | v0.17.0 (C6 amendment v0.18.1) |
| v0.17-004 | [Boot-Control Mirror Selection](./done/RFC-v0.17-004-boot-control-mirror.md) | v0.17.0 (machine-checked v0.17.1) |
| v0.17-005 | [CI Proof Gate and Staging Policy](./done/RFC-v0.17-005-ci-proof-gate.md) | v0.17.0–v0.18.0 |
| v0.17-006 | [Selective Verus Adoption (umbrella)](./done/RFC-v0.17-006-verus-selective-adoption.md) | v0.17.0 (promotion v0.18.0) |
| v0.18-001 | [Verus Target Promotion to Release-Required](./done/RFC-v0.18-001-verus-target-promotion.md) | v0.18.0 (closed v0.18.1) |

### v0.17 — closed (architect ruling recorded 2026-06-04)

| RFC | Title |
|-----|-------|
| v0.17-001 | [Trust Anchor Provisioning and Manufacturing Flow](./done/RFC-v0.17-001-trust-anchor-provisioning.md) — **Accepted**; TOFU dev profile flag-gated (`--allow-tofu-provision`), factory station v1.1, hardware-anchored v2+ |

### v0.21.3 — Build Restoration and As-Built Reconciliation

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.21.3-001 | [Build Restoration and As-Built Reconciliation](./done/RFC-v0.21.3-001-build-restoration-and-as-built-reconciliation.md) — handoff: [`handoffs/`](./handoffs/RFC-v0.21.3-001-build-restoration-and-as-built-reconciliation/implementation-handoff.md) | v0.21.3 |
| v0.21.3-002 | [v0 Development Release Cycle](./done/RFC-v0.21.3-002-v0-release-cycle.md) — handoff: [`handoffs/`](./handoffs/RFC-v0.21.3-002-v0-release-cycle/implementation-handoff.md) | v0.21.3 |

### v0.22 — Gate Integrity

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.22-001 | [Gate Integrity](./done/RFC-v0.22-001-gate-integrity.md) — handoff: [`handoffs/`](./handoffs/RFC-v0.22-001-gate-integrity/implementation-handoff.md) | v0.22.0 |

### v0.23 — Semantic Plane Live + Gate Integrity

| RFC | Title | Shipped |
|-----|-------|---------|
| v0.23-001 | [ABDD Live Path](./done/RFC-v0.23-001-abdd-live-path.md) — handoff: [`handoffs/`](./handoffs/RFC-v0.23-001-abdd-live-path/implementation-handoff.md) | v0.23.0 |
| v0.23-002 | [Milestone Markers by Identity](./done/RFC-v0.23-002-milestone-markers-by-identity.md) — handoff: [`handoffs/`](./handoffs/RFC-v0.23-002-milestone-markers-by-identity/implementation-handoff.md) | v0.23.0 |

---

### 0.24 — Instrument Audit and Repairs

The first milestone of this project whose subject is the verification apparatus
itself rather than the system it verifies. From 0.24 onward, RFC identifiers
carry no `v` prefix, matching the release tags, which never did.

| RFC | Title |
|-----|-------|
| 0.24-001 | [Instrument Audit — do the checks check what they claim?](./done/RFC-0.24-001-instrument-audit.md) — shipped 0.24.0 as `Implemented-with-Errata` (E-017); 4 passes, 58 instruments, 22 sound / 33 findings / 3 unaudited; handoff: [`handoffs/`](./handoffs/RFC-0.24-001-instrument-audit/implementation-handoff.md) |
| 0.24-002 | [Instrument Repairs — the seven that cannot wait for the cut](./done/RFC-0.24-002-instrument-repairs.md) — accepted 2026-08-03; seven slices implemented and reviewed; closed at seven — the proposed eighth became 0.24-003; handoff: [`handoffs/`](./handoffs/RFC-0.24-002-instrument-repairs/implementation-handoff.md) |
| 0.24-003 | [ABI Snapshot Identity — what the gate compares, and what it is comparing it to](./done/RFC-0.24-003-abi-snapshot-identity.md) — accepted 2026-08-03; blocks the 0.24 cut; handoff: [`handoffs/`](./handoffs/RFC-0.24-003-abi-snapshot-identity/implementation-handoff.md) |

---

### 0.25 — governance

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.25-001 | [The External Interrupt Plane — and the first console input path](./done/RFC-0.25-001-external-interrupt-plane.md) — R1–R7 complete, 7 QEMU demonstrations; handoff: [`handoffs/`](./handoffs/RFC-0.25-001-external-interrupt-plane/implementation-handoff.md) | 0.25.0 |
| 0.25-002 | [Adopt the 5-folder RFC lifecycle policy, and make RFC 000 say what the project actually does](./done/RFC-0.25-002-rfc-lifecycle-policy-adoption.md) — R1–R5 complete; handoff: [`handoffs/`](./handoffs/RFC-0.25-002-rfc-lifecycle-policy-adoption/implementation-handoff.md) | 0.25.0 |

### 0.26 — the scheduler priority defect, and the assumptions it was holding up

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.26-001 | [The scheduler priority defect — and what depends on it](./done/RFC-0.26-001-scheduler-priority-unification.md) — closed **E-018**; investigation at [`rfcs/answers/`](../rfcs/answers/RFC-0.26-001-scheduler-priority-unification-investigation.md) | 0.26.0 |
| 0.26-004 | [Readiness needs a channel of its own](./done/RFC-0.26-004-readiness-channel.md) — supersedes **0.26-002**; closed **E-020** and **E-021**; answer at [`rfcs/answers/`](../rfcs/answers/RFC-0.26-004-readiness-channel-answer.md) | 0.26.0 |

### 0.27 — the documents start being checked

Gate 12 entered this milestone running 4 consistency subchecks and left running
**10**. The errata register went from 23 entries to 30 — seven divergences that
already existed, made visible.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.27-001 | [Nothing verifies what our documents say about themselves](./done/RFC-0.27-001-document-self-verification.md) — closed **E-016** and **E-023**; four new subchecks | 0.27.0 |
| 0.27-002 | [`try_send` does not try — the one-way send contract](./done/RFC-0.27-002-one-way-send-contract.md) — closed **E-022**, filed **E-024**; answer at [`rfcs/answers/`](../rfcs/answers/RFC-0.27-002-one-way-send-contract-answer.md) | 0.27.0 |
| 0.27-003 | [The standards mapping](./done/RFC-0.27-003-standards-mapping.md) — CRA Annex I clause-level, IEC 62443 structural; filed **E-028**; [`docs/src/compliance/`](../docs/src/compliance/standards-mapping.md) | 0.27.0 |
| 0.27-004 | [Evidence that survives the run that produced it](./done/RFC-0.27-004-evidence-that-survives.md) — closed **E-026**, filed **E-029**; answer at [`rfcs/answers/`](../rfcs/answers/RFC-0.27-004-evidence-that-survives-answer.md) | 0.27.0 |

### 0.28 — five lines, each finding something below its own subject

Every line's scoping was wrong in the same direction: the defect was larger, and
one level beneath where it was being looked for.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.28-001 | [The readiness protocol is split in two, and its completion signal cannot fire](./done/RFC-0.28-001-readiness-topology.md) — closed **E-024**, **E-031**; all four SVC markers fire for the first time | 0.28.0 |
| 0.28-002 | [Thirty-five hand-rolled syscall blocks, two register-contract bugs, and one wrapper that was already correct](./done/RFC-0.28-002-syscall-asm-consolidation.md) — closed **E-032**; 28 blocks deleted, `SYSCALL-CALLSITE-001` added | 0.28.0 |
| 0.28-003 | [The blocked-recv rendezvous exists — the test just cannot name the task](./done/RFC-0.28-003-blocked-recv-rendezvous.md) — closed **E-019**; supersedes **0.26-003** | 0.28.0 |
| 0.28-004 | [The wrapper crate worked around its own helpers instead of fixing them](./done/RFC-0.28-004-syscall-helper-contracts.md) — closed **E-033**; the second `sys_cap_inspect` call was `CapRevoke` | 0.28.0 |
| 0.28-005 | [Three tools, three different answers to "what is this repository?"](./done/RFC-0.28-005-scan-scope-and-sweep.md) — closed **E-025**, **E-029**, **E-030** | 0.28.0 |

### 0.29 — the audit backlog, six milestones on

The 0.24 instrument audit deferred four findings. Three closed here; the fourth
survives with two named instances rather than a tidy count.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.29-001 | [305 tests nothing runs, and five lists that disagree about one thing](./done/RFC-0.29-001-tests-that-run-and-lists-that-derive.md) — closed **E-013**, reduced **E-015**; a new tier runs 800 tests | 0.29.0 |
| 0.29-002 | [The gate that blocks releases on open errata cannot see one that has a comment](./done/RFC-0.29-002-predicates-that-parse.md) — closed **E-015**, **E-017**; **E-014** left open with two survivors | 0.29.0 |

### 0.30 — the instruments that decide whether a release may happen were themselves unchecked

Every line in this milestone found a checking mechanism reporting success
without having checked something.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.30-001 | [The reproducibility check compares a file to itself, and the kernel is not in the baseline](./done/RFC-0.30-001-reproducibility-that-reproduces.md) — closed **E-036**; a genuinely independent two-build check, in CI | 0.30.0 |
| 0.30-002 | [Four subchecks that fail without saying which, and a baseline step nothing enforces](./done/RFC-0.30-002-checks-that-name-themselves.md) — closed **E-035**, **E-038**; every subcheck now names itself on failure | 0.30.0 |
| 0.30-003 | [The toolchain is declared in twenty-two places, and no artefact records which one built it](./done/RFC-0.30-003-a-toolchain-that-records-itself.md) — narrowed **E-037** to two named, coupled survivors; toolchain now observed and recorded, not declared | 0.30.0 |

### 0.31 — the checks that had never run

0.30 found instruments reporting success without having checked. 0.31 found
instruments that had never executed at all, and the reporting that covered for
them. Six smoke milestones nothing could pass; a CI with one green run in 152
that had never once built the kernel, while eleven documents said it ran on
every push; a compiler ten months stale behind a floating channel. E-037
closes the arc that opened at E-035.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.31-001 | [Six milestones the smoke runner accepts and nothing can pass](./done/RFC-0.31-001-milestones-that-can-pass.md) — closed **E-040**; one list, checked against the kernel's own markers in both directions | 0.31.0 |
| 0.31-002 | [A CI that builds the product](./done/RFC-0.31-002-ci-that-builds-the-product.md) — closed **E-041** and **E-037**'s consolidation survivor; CI installs from `rust-toolchain.toml` through one composite action and builds the kernel for the first time | 0.31.0 |
| 0.31-003 | [A toolchain that is current, and stays that way](./done/RFC-0.31-003-a-toolchain-that-stays-current.md) — closed **E-037**; pinned exactly at 1.98.1, and the cut now records how far behind the pin has drifted | 0.31.0 |

### 0.32 — things that claimed to exist

0.31 found instruments that had never executed. 0.32 found artefacts that had
been specified, marked Implemented, and described as working, without existing
in the form described: a fuzz harness that had never once run; a decoder that
trusted another service's bytes as a struct; a book no reader could reach, most
of which was in no book at all; and an advisory process that was a description
of itself. Each is now built, and each is held by an instrument shown failing
before it was trusted.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.32-001 | [A fuzz harness that has never run, aimed mostly at formats with nothing to parse](./done/RFC-0.32-001-fuzzing-that-fuzzes.md) — closed **E-043**, **E-047**; six real decoders fuzzed, a dispatchable run, crash inputs uploaded | 0.32.0 |
| 0.32-002 | [Bytes from another service are not a struct](./done/RFC-0.32-002-bytes-are-not-a-struct.md) — closed **E-046**; a defined wire format, framing enforced, no reinterpreting `unsafe` at the service boundary | 0.32.0 |
| 0.32-003 | [Documentation that can be found](./done/RFC-0.32-003-documentation-that-can-be-found.md) — closed **E-050**; one book root, every page navigable, published | 0.32.0 |
| 0.32-004 | [Advisories that exist](./done/RFC-0.32-004-advisories-that-exist.md) — closed **E-051**, **E-053**; one process, one channel, a register checked while empty, dependency advisories in CI | 0.32.0 |

---

### 0.33 — a boot control, and three of 0.34's RFCs shipped early

Milestone 0.34 is not complete — E-059, E-060 and E-065 remain **ACCEPTED** and
tracked to it — but three of its RFCs were reviewed and implemented inside
this cut, so they ship under the 0.33.0 tag alongside the five RFCs drafted
for 0.33. Each keeps its own milestone number in its RFC id; the Status line
names the release that actually shipped it.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.33-001 | [A boot control that controls boot](./done/RFC-0.33-001-a-boot-control-that-controls-boot.md) — closed **E-044**; a real A/B boot-control runtime, a health decision and a reset reachable from the console, not just specified | 0.33.0 |
| 0.33-002 | [Who Fjell is for](./done/RFC-0.33-002-who-fjell-is-for.md) — closed **E-054**; identity-level — who the project is for, and what it explicitly is not, stated once | 0.33.0 |
| 0.34-001 | [A second presentation](./done/RFC-0.34-001-a-second-presentation.md) — closed **E-058**; delivers RFC-0.33-002 D9's first v1.0 criterion | 0.33.0 |
| 0.33-003 | [Schemas that describe the bytes](./done/RFC-0.33-003-schemas-that-describe-the-bytes.md) — closed **E-045**, **E-055**; generated schemas for the wire formats, one source for what a decoder accepts | 0.33.0 |
| 0.33-004 | [Checks that cover what they claim](./done/RFC-0.33-004-checks-that-cover-what-they-claim.md) — closed **E-049**, **E-052**, **E-056**, **E-057**; CI test jobs derived from the workspace rather than hand-listed, enum-body hashing in the ABI snapshot, the profile reader's marker split fixed | 0.33.0 |
| 0.33-005 | [A parser with no tree](./done/RFC-0.33-005-a-parser-with-no-tree.md) — closed **E-048**; the untested derive parser deleted, the header reader it duplicated kept, fuzzed, and given a leaf crate of its own | 0.33.0 |
| 0.34-002 | [What the machine tells a person](./done/RFC-0.34-002-what-the-machine-tells-a-person.md) — closed **E-061**, **E-062**, **E-063**; the console is a checked claim, the three probe writes removed, `map_page`'s real error no longer discarded | 0.33.0 |
| 0.34-003 | [What the instruments cannot see](./done/RFC-0.34-003-what-the-instruments-cannot-see.md) — closed **E-067**, resolves **E-065**'s first survivor; the ABI hash now covers derive-generated code, read from the manifest of the one scanned crate that is published | 0.33.0 |

### 0.34 — the authority word, and the boundary it sits on

The two RFCs 0.33.0 tracked to this milestone, and nothing else: a smaller,
focused cut by design.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.34-004 | [A word that claims an authority it does not carry](./done/RFC-0.34-004-a-word-that-claims-an-authority.md) — closed **E-059**, **E-034**; the authority decision reads a kernel-attested sender's own compiled policy row, never a payload word a presentation could forge | 0.34.0 |
| 0.34-005 | [The presentation in the threat model](./done/RFC-0.34-005-the-presentation-in-the-threat-model.md) — closed **E-060**; T21–T23, including the first entry in this model with no defence at all | 0.34.0 |

### 0.35 — a service plane that had never exchanged a message, and a census closed

Four lines, all drafted for this milestone and all shipped in it.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.35-001 | [The capabilities the update path never had](./done/RFC-0.35-001-the-capabilities-the-update-path-never-had.md) — closed **E-070**, **E-072**; five services address their peers through CSpace slots the kernel never installs, and the update-index fetch that never completed is what that looks like from inside the service that needed the channel | 0.35.0 |
| 0.35-002 | [Protocols and authority nobody serves](./done/RFC-0.35-002-protocols-and-authority-nobody-serves.md) — closed **E-068**, **E-069**, **E-074**; a component claiming a conversation that does not happen, once in a shared API's protocol constants and once in a service's endpoint set | 0.35.0 |
| 0.35-003 | [Instruments that answer the question you asked](./done/RFC-0.35-003-instruments-that-answer-the-question-you-asked.md) — closed **E-071**; an instrument that reports on less than it claims, once in a tool's argument handling and once in the document that is the v1.0 gate; readiness-summary added as Gate 12's 20th subcheck | 0.35.0 |
| 0.35-004 | [Two digests that describe themselves](./done/RFC-0.35-004-two-digests-that-describe-themselves.md) — closed **E-065**; the measurement chain digest and the bundle digest moved onto `Canon`, against goldens captured from the unmodified encoders first | 0.35.0 |

### 0.36 — a field must say what it is

Two lines, both drafted for this milestone and both shipped in it.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.36-001 | [A field must say what it is](./done/RFC-0.36-001-a-field-must-say-what-it-is.md) — closed **E-075**, **E-076**, **E-079**, **E-080**; a signed diagnostic bundle stopped claiming measurements it never took, stopped carrying a record it invented, and started covering the two fields its own specification always said it signed | 0.36.0 |
| 0.36-002 | [A benchmark flag that does what it says](./done/RFC-0.36-002-a-benchmark-flag-that-does-what-it-says.md) — closed **E-077**; an unrecognised `bench` flag now refuses with usage and exit 2 instead of silently running the cheapest default | 0.36.0 |

### 0.37 — a bundle gets asked for, and the instruments are not bought

Two lines, both drafted for this milestone and both shipped in it.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.37-001 | [A bundle gets asked for and produced](./done/RFC-0.37-001-a-bundle-gets-asked-for-and-produced.md) — closed **E-078**, **E-081**, **E-083**; a diagnostic export whose every path was dead behind a six-constant protocol, facing a fleet manager that had printed `ready` and exited. `fleetd` was given the event loop RFC-v0.8-005 always specified for it, rather than being retracted | 0.37.0 |
| 0.37-002 | [Instruments that cannot be bought](./done/RFC-0.37-002-instruments-that-cannot-be-bought.md) — closed **E-082**, **E-084**; exit criterion 2's "0 warning lines" was partly purchased with crate-level `#![allow(…)]`, and behind one of those suppressions sat a complete IPC event loop the compiler already knew was unreachable | 0.37.0 |

### 0.38 — the measurement chain measures something, and three authority gaps close

Four lines, all drafted for this milestone and all shipped in it.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.38-001 | [The measurement chain measures something](./done/RFC-0.38-001-the-measurement-chain-measures-something.md) — closed **E-086**, **E-085**; the attestation root was rebuilt from placeholder literals on every boot, and the head query could not return the digest it names. The kernel now hashes the 33 service images it embeds and hands `init` the digest, and the head query returns all 32 bytes. Slot 4 stays uninstalled and `measurement_head_available` stays `false` — that half is 0.39's | 0.38.0 |
| 0.38-002 | [A lease binding needs the authority it claims](./done/RFC-0.38-002-a-lease-binding-needs-the-authority-it-claims.md) — closed **E-088**; `sys_cap_bind_lease` enforced nothing, and because the epoch read admits a `Revoked` slot a task could rebind its capability to its own revoked lease and recover what revocation took away | 0.38.0 |
| 0.38-003 | [A non-blocking receive must not strand its sender](./done/RFC-0.38-003-a-non-blocking-receive-must-not-strand-its-sender.md) — closed **E-089**; `try_recv` woke no sender and installed no reply edge, so the UART driver blocked in its send, never acknowledged the interrupt, and the console delivered one byte per boot — behind nine profiles that each inject a single character | 0.38.0 |
| 0.38-004 | [A lease binding is set once](./done/RFC-0.38-004-a-lease-binding-is-set-once.md) — closed **E-090**; a `LeaseAdmin` holder could move a capability off the lease governing it, so the cascading revocation `ADR-v0.7.4-003` promised when it dropped parent links had an opt-out available to the party being revoked. A binding is now set once — a no-op for every current caller | 0.38.0 |

### 0.39 — the chain says who, the head can be read, and two memory defects close

Four lines, all drafted for this milestone and all shipped in it.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.39-001 | [The chain records who actually said it](./done/RFC-0.39-001-the-chain-records-who-actually-said-it.md) — closed **E-096**; the measurement chain's `source` was decoded from the caller's own word while the kernel-attested sender was discarded, and three events per boot declared a service that had no part in them. `measuredd` now derives it from the attested sender and refuses a declared one | 0.39.0 |
| 0.39-002 | [The head is readable, and says how much of it is real](./done/RFC-0.39-002-the-head-is-readable-and-says-how-much-of-it-is-real.md) — installed `DIAGNOSTICSD` slot 4 as a `CALL` capability so the chain head can be read, and the bundle (`DIAG_BUNDLE_VERSION` 4) states how much of the chain carries a digest the kernel produced (4 events, 1 kernel-digested), so `measurement_head_available: 1` cannot be read as "fully measured". Depended on 0.39-001 | 0.39.0 |
| 0.39-003 | [Find out why a live page reads as zeros](./done/RFC-0.39-003-find-out-why-a-live-page-reads-as-zeros.md) — closed **E-097** and **E-098**; the first an intermittent failure in which a live service's text page read back as 46 NUL bytes: the kernel's 4 MiB stack was only half reserved in the frame allocator, so tasks were handed frames the kernel stack then overwrote. Fixed, with a boot invariant that refuses to boot if it recurs; the second was the `revoke_by_pa` workaround — its three verified defects fixed here, and the stale-mapping residual split to **E-099** for **RFC-0.39-004** | 0.39.0 |
| 0.39-004 | [A revoked frame stops being reachable](./done/RFC-0.39-004-a-revoked-frame-stops-being-reachable.md) — closed **E-099**; a revoked DMA frame returned to the general pool while the caller kept a live mapping to it. The unmap is now performed and **verified against the frame the region entry records** — correct whether the v0.8.x corruption that caused it to be skipped was E-097 or a wrong VA. 0.39's last line | 0.39.0 |

### 0.40 — the record stops asserting what never happened, and two smaller defects close

Three independent lines, all drafted for this milestone and all shipped in it.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.40-001 | [The attestation record stops asserting what never happened](./done/RFC-0.40-001-the-attestation-record-stops-asserting-what-never-happened.md) — closed **E-094**; a signed record asserted three verifications that never ran, over five literal digests, with a measurement section of `head_seq: 1` and a constant chain digest. The flags now read `false`, the digests nothing computes are zero behind availability flags the encoder zeroes, and the chain head is real, read from `measuredd` through a `CALL` capability — with `ATTESTD` out of the append mapping, so the capability grants the read and refuses the append. A review fix-forward made the rollback counter pair report the provider's own read | 0.40.0 |
| 0.40-002 | [A revocation is audited under a code the decoder knows](./done/RFC-0.40-002-a-revocation-is-audited-under-a-code-the-decoder-knows.md) — closed **E-092**; the kernel emitted `LeaseRevoked = 40` and the published decoder knew 16, so every revocation read as `Internal`. The kernel now emits 16 and the dead `CapDenied` is deleted; a tier asserts the decoded name. It found that `auditd` renders nothing after boot (**E-102**) | 0.40.0 |
| 0.40-003 | [The allocator's tests get a home a gate can run](./done/RFC-0.40-003-the-allocators-tests-get-a-home-a-gate-can-run.md) — closed **E-100**; the frame allocator moved into a `no_std` crate (`fjell-frame-alloc`) that the host-lib tier builds, with the test E-097 would have failed. The new tests found that `reserve_range` is not all-or-nothing (**E-103**) | 0.40.0 |

### 0.41 — the audit trail reaches someone, and says when it did not

Six lines, all drafted for this milestone and all shipped in it. 0.41-001 and 0.41-002 are the two
halves of **E-102**; 0.41-006 was added when an intermittent boot failure (**E-104**) turned up
mid-milestone and blocked the cut.

| RFC | Title | Shipped |
|-----|-------|---------|
| 0.41-001 | [The audit trail reaches someone, and says when it did not](./done/RFC-0.41-001-the-audit-trail-reaches-someone-and-says-when-it-did-not.md) — closed **E-102** with 0.41-002; `auditd` drained the kernel ring once at start-up and then waited on a message nothing sent, so the trail stopped at boot. It now parks on the ring itself (`sys_audit_wait`, which reports in `a1` whether it parked), drains until empty, and prints a `{"gap":…}` notice where records were lost; `TaskSwitch` is no longer recorded, because the ring drops the newest record when full | 0.41.0 |
| 0.41-002 | [No service receives on a shared endpoint object](./done/RFC-0.41-002-no-service-receives-on-a-shared-endpoint-object.md) — closed **E-102** with 0.41-001; three images received on the one shared endpoint object 0 (`configd`, `neg-test` through copies of slot 0, and `netd`'s dead receive). Each now has a dedicated object, the default arm grants none, and `capability-topology` rejects any install that would give a receive right on object 0 | 0.41.0 |
| 0.41-003 | [The attestation record's remaining placeholders stop reading as state](./done/RFC-0.41-003-the-attestation-records-placeholders-stop-reading-as-state.md) — closed **E-101**; `SCHEMA_VERSION` 3 → 4, five availability bytes each written before the placeholder it qualifies (keyring epochs, snapshot id with its reason, health status, last-advance source, freshness key epoch), the claim written as zero by the encoder when its flag is 0. A v3 verifier cannot read a v4 record | 0.41.0 |
| 0.41-004 | [Frame reservation is all-or-nothing, and its doc says what it does](./done/RFC-0.41-004-frame-reservation-is-all-or-nothing.md) — closed **E-103**; `FrameAllocator::reserve_range` validates the whole range before it changes anything, so a failed reservation is a no-op, and its doc comment no longer promises a same-owner tolerance it never had | 0.41.0 |
| 0.41-005 | [A gate catches prose that still asserts a closed erratum](./done/RFC-0.41-005-a-gate-catches-prose-that-still-asserts-a-closed-erratum.md) — no erratum; a 21st `consistency-check` subcheck, `closed-erratum-prose`, fails a live status word beside a closed erratum and a present-tense claim resting on one — the two shapes 0.40.0 shipped | 0.41.0 |
| 0.41-006 | [The intermittent boot fault gets a cause](./done/RFC-0.41-006-the-intermittent-boot-fault-gets-a-cause.md) — closed **E-104** on a cause, not a fix: a `storaged` write that does not complete inside a 500,000-round poll budget, the device healthy; disclosed as `v1-limitations.md` row 19. The audit trail now carries `task` and `tick`, `cargo xtask boot-loop` boots to the M6 decision many times, and `storaged` reports an incomplete I/O on two console lines | 0.41.0 |
| 0.42-001 | [Every capability has a revocation path, and the premise that says so is enforced](./done/RFC-0.42-001-every-capability-has-a-revocation-path.md) — closed **E-091**; `sys_cap_bind_lease` let a `LeaseAdmin` holder bind an unbound capability to any `Active` lease, including one it did not own, because `RFC-v0.7.4-003`'s `LEASE_BIND` right and lease-scope check were **never built**. `CapRights::LEASE_BIND` now exists at bit **30** — the done RFC's `1 << 25` belongs to `REBOOT`, and moving a shipped bit is an ABI break — **in neither rights aggregate**, so a blanket grant does not confer it; binding requires `LEASE_CREATE` *and* `LEASE_BIND` on the same capability and refuses a lease the caller does not own, auditing the refusal as `lease.bind_rejected` (`0x0604`). The implemented rule is deliberately **narrower than the document it came from**, whose own clause permitted everything. Two amendments withdrew the architect's R3/R4 and removed **E-093** from the line | 0.42.0 |
| 0.42-002 | [User space can read a clock, and the timer stays dormant](./done/RFC-0.42-002-user-space-can-read-a-clock.md) — closed **E-106**; Fjell exposed **no notion of time to user space**, so no service could express a duration. `sys_clock_now_ns` (syscall **113** — `120` stayed retired) returns a monotone nanosecond counter, gated on a new `Clock` kind and `CapRights::CLOCK_READ` at bit **31**, in neither aggregate and granted by name to `storaged` alone. `STIE` stays **masked** and RFC 037's preemption path stays dormant, because reading a counter needs no interrupt. The RFC's premise that the counter was already readable was **wrong and the implementer said so**: CLINT is unmapped and `mcounteren` unset, so they used the `time` CSR with `mcounteren.TM` only. There is still no way to block on time | 0.42.0 |
| 0.42-003 | [`storaged` writes where it is told, and the success it reports is the write that was asked for](./done/RFC-0.42-003-storaged-writes-where-it-is-told.md) — closed **E-105**; `storaged` bound `init`'s first data word to `_badge`, so **every write landed at sector 0** and each chunk lost 8 bytes of every 32 while `init` printed `block write ok`. The fix **removes the chance to misname the word** rather than renaming it: both ends share one encode/decode in `fjell_service_api::storaged`, so they cannot drift again, and `init` stops discarding seventeen of its eighteen replies. The `store` tier stays **NOT-GATED** — row 17's second condition was met by host tests instead, which is recorded rather than slid past | 0.42.0 |
| 0.43-001 | [The solver pin is enforced, and the comment stops describing what the code does not do](./done/RFC-0.43-001-the-solver-pin-is-enforced.md) — closed **E-112**; `TOOLCHAIN.lock` recorded a `[z3]` version that `verus-check` never compared, so the 0.42 upgrade moved z3 4.12.5 → 4.16.0 with nothing noticing. The solver is now read from the binary the prover will actually run and **both pins block in every mode**, including a version that cannot be *established*; the `[z3] path` field is deleted rather than corrected, since it was right for one install route and wrong for the other. **Amendment 1** adds `--candidate`, because enforcing the pin made the procedure the pin governs unperformable: it runs the proofs under a mismatched pin, emits `CANDIDATE-ONLY` and never the machine-checked marker, and is refused under `--release-required` | 0.43.0 |
| 0.43-002 | [Every declaration is visible to the instrument that checks it](./done/RFC-0.43-002-every-declaration-is-visible-to-the-instrument-that-checks-it.md) — closed **E-117**; `capability-topology` discovered `CapHandle` declarations in one hard-coded directory, so **nine of nineteen** sat outside its universe and a constant planted in `crates/drivers/` passed silently — the same defect that forced the module's rewrite once before, on a different axis. Discovery now walks every crate and **fails rather than skips** on a non-spawnable one; slot 0 is judged from the `ep_obj` arms instead of excluded on a `_ => 0` fallback RFC-0.41-002 had deleted; the `mmio_regions_for_service` table is attributed too, with its base read from the install | 0.43.0 |
| 0.43-003 | [`driver-virtio-net` says only what it does](./done/RFC-0.43-003-driver-virtio-net-says-only-what-it-does.md) — closed **E-118**; the image was spawned every boot, called `sys_irq_bind` on a slot nothing installed and exited — and printed *"device descriptor loaded"*, *"features negotiated"* and *"rx queue initialised"* with `sys_mmio_map` **never called in the crate**. `IRQ bind failed` was in 5,075 retained artefacts going back to 2026-07-31, unread, because `netd` emits the v0.4 net marker without needing the driver. Now a 44-line stub that says what it is and exits 0; the MMIO region grant is removed from **both** stub drivers. **Not a decision against a real NIC driver** — that needs an authority design and is neither taken nor foreclosed | 0.43.0 |
| 0.43-004 | [The milestone's RFCs move by one command](./done/RFC-0.43-004-the-milestones-rfcs-move-by-one-command.md) — no erratum closed; narrows **E-116**'s residue. The `accepted/` → `done/` move was five hand tasks, documented for the first time in 0.42 after twelve correct repetitions — and `a130ace` committed three renames with none of their `Status:` edits, because `git mv` stages the rename the moment it runs. `cargo xtask rfc promote <version>` performs all five all-or-nothing, **never touches the git index** (so no state exists in which a staged rename hides missing edits), and restores everything if a write fails mid-apply. Validated by promoting a worktree of the real 0.42.0 cut and comparing byte-for-byte with the hand result. **Still ungated: that the command was run at all** | 0.43.0 |
| 0.44-001 | [The attestation can be asked for, and the export nobody wants goes](./done/RFC-0.44-001-the-attestation-can-be-asked-for.md) — closed **E-121**, **E-120** and **E-087**; `attestd` built a record on every boot that **no image could ask it for**, while `fjell-diag-format`'s bundle carried `last_attestation_available` documented *"permanently `false` today"* precisely because nothing queried. `diagnosticsd` now holds `CAP_ATTESTD_EP` — slot 5, **`CALL` only** — and sends `LATEST_DIGEST`, answered with a 32-byte `LATEST_DIGEST_REPLY` or `NO_RECORD`; `attestd`'s state became a single `Option<Digest32>`, which makes **E-076's zero digest unrepresentable** rather than guarded against. The two chunked exports that replied success having transferred nothing were **deleted rather than implemented** — `0x307`–`0x309` and `0x316`–`0x318` are **retired, not reassigned** — on the ground that the consumer wants 32 bytes, which one reply carries in four words, and not on the ground that nothing called them. **The architect's first ruling was the opposite and is recorded as such:** it reasoned from *nothing calls it*, which cannot distinguish unwanted from unfinished, and the owner's challenge is what turned the surface into a caller. | 0.44.0 |
| 0.45-001 | [The test environment presents a NIC, and the driver reports only what it read](./done/RFC-0.45-001-the-test-environment-presents-a-nic.md) — narrowed **E-122** and followed through on **E-118**; no test environment had ever presented a network device, so `driver-virtio-net` was a stub that could not be wrong about anything. Two profiles now exist — `net` attaches a `virtio-net-device`, `net-absent` attaches none, and each profile's committed `qemu-command.txt` is the evidence — and the driver scans the eight virtio-mmio transports through one `MMIO_MAP`-only capability and prints **one of three** lines: found, absence **only after all eight were read**, or *cannot scan*. The distinction between "no device" and "could not look" is **E-118 from the other side**, and it is a pure host-tested predicate (`scan.rs`), not a shape a boot has to catch. A new profile key `expect_absent` asserts a line is **absent**, and the loader refuses one that could never fail. Measured and reported against the RFC's own assumption: attaching a NIC **does** move the logical clock — 944 → 971 audit records — through the driver's different path, so `audit` stays NIC-less | 0.45.0 |
| 0.45-002 | [Capability installation is made to run — narrowly — and the broker's grant is lease-bound](./done/RFC-0.45-002-capability-installation-runs-and-the-brokers-grant-is-lease-bound.md) — closed **E-123** and narrowed **E-011**; `sys_cap_install` is dispatched, so RFC 056's `Implemented` became true after being false for every day before it. **There is no target argument**: the capability goes to the caller of the installer's pending reply edge, read without consuming it, so a forged target is *unrepresentable* rather than rejected — stronger than the validation RFC 056 specified, reached by deleting the parameter. `Endpoint` only, exactly the rights asked for inside the installer's envelope, never object 0, always an allocated endpoint, and always bound to a lease the installer owns, so revoking it kills the capability (`BROKER-004`, previously a requirement defined nowhere). The decision is `fjell_cap::install::check_install`, a pure function whose every refusal is shown red by its own mutation; the fail-open `_ => Endpoint` arm is gone, `init`'s never-revoked `CapInstall` is removed, and `sys_cap_install_with_rights` is deleted. **What is still not bounded** is *which* allocated endpoint the broker may name — the installer fabricates from an integer rather than deriving a capability it holds — which is limitations row 26 and a 0.46 property | 0.45.0 |
| 0.45-003 | [An RFC marked `Implemented` shows that its mechanism runs](./done/RFC-0.45-003-an-implemented-rfc-shows-that-its-mechanism-runs.md) — closed the **structural half of E-123**: `rfc-status-folder` compares a status string against its folder, which is its job, so **nothing compared an RFC's claim to have been implemented against whether its mechanism runs**, and three RFCs asserted it falsely. `rfc-evidence` is the 23rd subcheck: an RFC from 0.45 on may not be `Implemented` without an `**Evidence:**` line whose citations **resolve** — `syscall:` (declared *and* dispatched), `marker:` (a line of a profile's committed rendering), `file:`, `test:` — and `cargo xtask rfc promote` refuses the move by calling the gate's own predicate rather than a second parser. **Its PASS line states its own limits in words**: what it does not cover, that it enforces nothing yet, and the count broken down by kind, with the two known-false statuses named rather than suppressed — the discipline it exists to impose, applied to itself | 0.45.0 |
| 0.46-001 | [Lease slots are recycled, and the proof says why that is safe](./done/RFC-0.46-001-lease-slots-are-recycled-and-the-proof-says-why-that-is-safe.md) — closed **E-110**, and on two requirements rather than the one the scope asked for. A boot could create 32 leases ever: `create` allocated only over `Empty` and `revoke` never bumped the generation. **Recycling alone would not have closed it** — the measured denial looped *request → **drop** the capability*, and dropping a capability does not touch its lease (`sys_cap_drop` has no lease-table access; `cap_drop` says *"no lease check"*), so all 26 leases stayed `Active` and a recycler of `Revoked` slots would have reclaimed none. **R-Q is what closes the measured half:** `MAX_LEASES_PER_OWNER = 16` of 32, refused with `LeaseQuotaExceeded` — **distinct from `LeaseTableFull`**, because *the system is out* and *this owner is out* are different answers (RFC-0.34-002 D1's precedent for `TaskTableFull`). Reclamation is **lazy, on allocation pressure, not in `revoke`**: a capability bound to a just-revoked lease must still answer `LeaseRevoked`, and an eager reclaim would race the next `create`. **The proof was extended, not re-verified** — `verification/verus/lease/` modelled `revoke`, `check_active` and retire-before-wrap and **not slot reuse at all**; it now carries a `recycle` transition and `LEASE-VERUS-008`, *the obligation the epoch cannot carry*, at **11 verified, 0 errors** against 5 before, and shown **non-vacuous**: dropping the generation clause gives 8 verified, 3 errors | 0.46.0 |
| 0.46-002 | [An installer derives a capability it holds; it does not fabricate one from an integer](./done/RFC-0.46-002-an-installer-derives-a-capability-it-holds.md) — closed the last unbounded field in `sys_cap_install` (limitations row **26**). The installer named an **integer** and the kernel built a capability to it: demonstrated at 0.45's follow-ups by asking for object 22, `configd`'s endpoint, which installed successfully while only the `audit` tier noticed. Now the call **names a source capability the installer holds**, and `kind` and `object` are read from it — so the signature went from **five arguments to four**, `ecall5` was deleted with the fifth, and a forged object is **unrepresentable** rather than rejected. That is the third time this project has deleted a parameter instead of validating it, after 0.45-002's target and this line's object. Rights may only narrow against the source. **The price is recorded where the next author reads it:** *holding is authority* — to confer `SEND` on object 23 the broker must hold `SEND` there. A rule conferring `RECV`, `MINT` or `COPY` on a service endpoint would require the broker to hold that right, i.e. to take messages out of another service's endpoint, and `endpoint-envelope` refuses any such rule until the reviewed `BROKERED_ENDPOINTS` table says so — **the only way a rule acquires a source**. `DELEGATE_ONLY` would be the clean form and is **not** taken: enforcing a negative right needs one funnel for capability checks and there is none | 0.46.0 |
| 0.46-003 | [The kernel bounds revocation itself — a lease is revoked by its owner](./done/RFC-0.46-003-the-kernel-bounds-revocation-itself.md) — took back the bound on revocation that only a service was holding. `sys_lease_revoke` already validated the capability's **scope** against the lease, but **all four `LeaseAdmin` grants carry `ObjectScope::Any`** — necessarily, since the leases they revoke are created at runtime and cannot be named in a spawn-time grant — so the scope bound was unusable for the one case that mattered, and `cap-broker`'s own `revoke_authorised` was the only thing standing between a caller and any lease in the system. The kernel now checks **ownership**, the question `sys_cap_install` already asked of a lease it binds; R7 becomes defence in depth, **shown** rather than claimed: with the broker's check mutated off the marker stays green because the kernel refuses, and only removing *both* reddens it. **One named exception, and it is less authority than before:** an owner blocked on its own leased capability cannot revoke it, so two `ipc` scenarios need a non-owner revoker — `LEASE_REVOKE_ANY` (bit 32, in neither aggregate) is held by `neg-test` alone, on a capability carrying nothing else, with `init` getting none because it revokes no lease. Four images could already revoke any lease; this leaves **one**, and `capability-topology` counts the holders | 0.46.0 |
| 0.47-001 | [`require_cap` becomes the sole authority path, in fact](./done/RFC-0.47-001-require-cap-is-the-sole-authority-path-in-fact.md) — closed **E-126** and **E-129**. The funnel had existed since v0.2.0 and its own module doc called it *"the sole production authority-checking path"*; three paths and three check orders said otherwise, and the inline four tested the lease before the right, so one input gave two ABI answers. Now one body behind `require_cap`, `require_cap_any_kind` and `require_held`, with `check_right`, the four inline copies, the CSpace scan and the second error table deleted. **E-129** was found inside it: `ipc_recv`/`try_recv` never checked a capability's **kind**, so four non-endpoint kinds could poll endpoint 0 — demonstrated on a real boot, and green in `object-zero` throughout. `authority-funnel` (27th subcheck) reports **26 findings** against the pre-fix kernel, including the seven false SAFETY claims `unsafe-audit` cannot see | 0.47.0 |
| 0.47-002 | [The lifecycle policy's kept rules are written down, and a check can find them missing](./done/RFC-0.47-002-the-lifecycle-policys-kept-rules-are-written-down.md) — closed **E-128**. RFC-0.25-002's five kept rules — `Accepted`, `Implemented-with-Errata`, `Closed`, the drift/errata rule and the required-sections list — **landed at `be8cf6f` and were deleted by `4d8044a`**, an untitled *"RFC 000 life cycle policy: revised"* that reinstated the general-purpose shape that RFC had rejected. For two months **the rule every disposition in the register applies was citable from no normative document.** RFC 000 now defines six states with the drift rule inside the definition of `Implemented`, `status.rs` **parses** that table instead of holding a vocabulary, and `rfc-policy` (26th subcheck) checks the rule's presence by name — the half RFC-0.25-002's own checklist asked for and never got. Its first harvest: **four RFCs re-marked `Implemented-with-Errata`**, three of them predating the deletion | 0.47.0 |
| 0.48-001 | [A bootstrap capability can be taken back — measured first, designed second](./done/RFC-0.48-001-a-bootstrap-capability-can-be-taken-back.md) — closed **E-093**, and **E-132** found inside it. `RFC-v0.7.4-003` removed recursive revocation on the premise that every meaningful capability has a lease; nothing enforced it, so **no authority granted at boot could be withdrawn by anyone** — not the holder's own `cap_revoke`, which deletes descendants and not the named slot; not another task's, because revocation never crosses a CSpace; not lease revocation, because those grants had no lease. Now `spawn()` creates a boot lease **owned by the spawner** before any frame, and one pass binds every capability the task holds, so a new grant cannot forget. The architect's motive for the line (*"lose its MMIO window"*) was **unachievable** — `MmioUnmap` is declared and dispatched nowhere — and the implementer said so before building; `bootstrap-leases` now fails the day it is dispatched, so the claim must be restated rather than rot. `MAX_LEASES` 32 → **128** on a measured boot (31 holders, not the architect's 55 literals), with **0 Verus obligations changed** | 0.48.0 |
| 0.48-002 | [A safety annotation describes the operation it is attached to — and the audit says what it cannot know](./done/RFC-0.48-002-a-safety-annotation-describes-the-operation-it-annotates.md) — closed **E-131**. The audit reported *291 sites, 0 missing* and **could not see 49 declarations**: 41 `#[unsafe(no_mangle)]`, 1 `#[unsafe(naked)]`, 6 `unsafe extern "C" fn`, and **one `unsafe impl<T>`** — because the scanner matched `"unsafe impl "` *with a trailing space*, so eight of nine matched and the ninth was `unsafe impl<T> Sync for KS<T>`, **a `Sync` soundness claim about the static every `get_kernel_state()` call in the kernel goes through**. Now **344 sites, 0 missing, 4 permanent exemptions, 0 seeded**, and a `category=` its operation does not support is refused. **The headline rose because the scanner's eyes opened, not because the kernel wrote new `unsafe`.** A green means a tag is not contradicted — **not** that any comment's prose is true, which the PASS line says and a test pins | 0.48.0 |
| 0.48-003 | [A GitHub Release is published from a tag that has been checked](./done/RFC-0.48-003-a-release-is-published-from-a-tag-that-has-been-checked.md) — the owner's request of 2026-11-23, who **overruled the architect's draft-first recommendation**: the tag is already the authorization, so publishing from it bypasses nothing, and the care belongs in the trigger. Notes are extracted from the CHANGELOG section for that exact version and the record is **linked, never copied**; the bare-tag convention is enforced, so a `v`-prefixed tag cannot fire it; `permissions: {}` at the top with `contents: write` in exactly one job and every action pinned by a SHA resolved from the API. **The architect asked for something impossible** — attach and verify the signed archive — because Step 12b signs it *after* the tag with the offline key. The correspondence it gates **does not hold before `0.21.3`**, so the floor is derived; and the tag checks **cannot** be a `consistency-check` subcheck, which is a pure function of the committed tree | 0.48.0 |
| 0.49-001 | [A task the system can stop, and a slot it can take back — measured first, designed second](./done/RFC-0.49-001-a-task-the-system-can-stop-and-a-slot-it-can-take-back.md) — `TaskKill` dispatched and meaning **destroy**, with `service-manager` as the destroyer reading a verdict before it releases the slot; **row 7 inverted** (every declared syscall is now dispatched) and **row 12's bound moved** rather than removed. Slots are reclaimed, generations are real (20 production `TaskId::new(_, 0)` → 0), `TASK_KILL` left the `ALL_NON_META` blanket that was conferring it on a test fixture unnoticed, and `bootstrap-leases` premise 6 retired with its successor in the same commit. **Reclamation, not restart** — nothing refills a slot, by design and stated. | 0.49.0 |
| 0.49-002 | [The ABI declares only syscalls the kernel dispatches — `MmioUnmap` built, `DmaShare` decided, the gate made a rule](./done/RFC-0.49-002-the-abi-declares-only-syscalls-the-kernel-dispatches.md) — `MmioUnmap` dispatched with a runtime mapping record, owner-only and two-phase verified, and the device page **never** freed (observed through the allocator's own count, not asserted); `DmaShare` **retired** on the owner's ruling as mis-specified, its number never reused, and the requirement it named kept open as **row 28** with the cost measured and pinned by a test. `syscall-surface` is now a **rule**: 35/35/0, the `undispatched` key refused, a new declared-but-undispatched variant **fails** the gate instead of being counted by it. | 0.49.0 |
| 0.49-003 | [The next Pages failure yields evidence — and what I did and did not do of the small items](./done/RFC-0.49-003-a-pages-failure-yields-evidence-and-the-small-items-said-plainly.md) — E-133's next occurrence will produce data instead of a third theory: a read-only probe that cannot fail the job lists the artifacts as the API sees them either side of the deploy. **No fix attempted.** The clippy gate was **dropped on its own measurement** (six of nine tool crates are bin-only, so the instructed gate covered three and said nothing), and the readiness figure remains the owner's, unresolved for six milestones. | 0.49.0 |
| 0.50-001 | [The kernel's decidable logic runs outside a boot — the 27 tests that never compiled, and the one that was never written](./done/RFC-0.50-001-the-kernels-decidable-logic-runs-outside-a-boot.md) — **closed E-134** (`v1-limitations.md` row 29): the 27 `#[test]` functions that had never been compiled now run, in `fjell-user-ptr`, `fjell-lease` and `fjell-task` — **26 of 27 bodies byte-identical after the move and the 27th differing only in a `use` path**, verified by the architect against `b5d488d` rather than asserted. The lease seam is **the wake, not a hook trait**: the crate returns what must be woken and the kernel wakes, so all seven lease tests moved with no text change at all. `cargo test -p fjell-kernel` goes from *19 errors, exit 101* to **exit 0 with nothing to run** — honest only because `dead-tests` makes zero provably correct, which is why `test = false` and that guard landed in one commit. The second deliverable is the test that was never written: `ReadyQueue::remove` now has four, shown red against the 0.49 defect that hung the machine. **Not tested, and said:** `Scheduler`'s own methods, the latch, `destroy.rs`. | 0.50.0 |
| 0.50-002 | [The published interface is checked against the interface — `syscall-doc`, and the check that was named for this and aimed at three source files](./done/RFC-0.50-002-the-published-interface-is-checked-against-the-interface.md) — **built `syscall-doc`** and corrected what it was red on. The published surface was wrong in **nine** places, seven found by the architect by reading and two more by the gate itself: the Syscall Reference omitted **seven live syscalls** and told the reader nine were undispatched; `kernel.md` repeated a stale **26** twice and asserted the interrupt syscalls had no dispatch arm — **false since 0.25**, over a path two gated profiles exercise, citing as its authority the section of its own file that refutes it; `CapDelete`'s wrapper was said not to exist and `ipc_try_send`'s to exist. **The red run was captured before any document was touched**, which is the line's evidence and exists only in that order. `doc_counts.rs`'s scope note — which had declined this question on the grounds that `syscall-surface` covered it, reading four source files and no document — now names the checks that do. **The check 0.22 named for exactly this drift was built then and aimed at the enum**; the figures in its handoff are, to the name, what the Reference still said 28 milestones later. | 0.50.0 |
| 0.50-003 | [A driver gives back the device memory it does not use — and `storaged`'s scan says what it does](./done/RFC-0.50-003-a-driver-gives-back-the-device-memory-it-does-not-use.md) — **gave `MmioUnmap` its first production caller**, which 0.49 built and nothing used. `storaged` now scans from the highest virtio-mmio transport **down** — through `BUS_OFFSETS`, the dead constant its own comment had described while the loop ascended — and releases every transport that is not blk, reporting released/refused/unmappable separately so `0 released, 8 unmappable` cannot read as a clean scan. **8 → 1** mappings held by `storaged`, **9 → 2** live once the drivers settle. The unmap **runs in a gated boot**: `transport-order` places a NIC ahead of blk through an additive `pre_blk_args`, proven to leave all 20+ committed command lines byte-identical. **Its first profile was GREEN under the mutation that mattered** — requiring only `storaged`'s own *"released 1"*, which a scan that counted a release it never made satisfies identically; it now requires **the kernel's own unmap line, exactly once**, and that line is this RFC's Evidence. | 0.50.0 |
| 0.50-004 | [The small items said plainly — E-135's repair and its three-set check, the `MmioUnmap` comments and the sweep for their shape, criterion 9's classification, and the figure that is not mine](./done/RFC-0.50-004-the-small-items-said-plainly.md) — **closed E-135** and filed **E-137** and **E-138**. A newly gated profile can record its first artefacts (`write_summary` keys on being gated, not on the file already existing), and `qemu-records` compares **three** sets — because the two-set comparison E-135 itself proposed as *"a one-line comparison"* **would still have missed `fleet-demo`**, the profile it was filed for. `fleet-demo`'s four markers had been declared in **three** places and read in **one**; `verify` now reads the profile. `release-records` judges criterion 9 for a push **and** a dispatch run — **section-scoped and label-based because the architect's first specification, counted over the document, passes the very record it was written for** (E-137, the 0.49.0 cut's own gap). `service-table` compares the service table with the tree, which was five programs short. **The readiness figure was the owner's**: *20 obligations* matched none of the four figures `verus-count` reports and is now **19**, after eight milestones. | 0.50.0 |
| 0.51-001 | [A task the system can bring back — the frames, the restart, and the bound, as one design](./done/RFC-0.51-001-a-task-the-system-can-bring-back.md) — **closed E-134's residue and E-141**, and the cycle 0.49 opened is shut: a destroyed task's page-table frames come back, something restarts a service, and a quota bounds it. **The walker two milestones deferred was never needed** — `FrameOwner` carried `task` on every per-task frame class except `KernelPageTable`, so the frames are now **tagged** (`UserPageTable { task }`, `table_owner` a *parameter* so a missed caller is a compile error) and freed by tag; a boot table cannot match. `AddressSpaceId` — **written and never read** — is deleted rather than given the generation the architect proposed. **`destroy`'s "retained" figure was not a measurement**: `frames_taken` was a spawn-time snapshot, so a runtime table was in neither term and the figure *could not go positive for the case it existed to catch* — a driver printed `26 of 24 frames freed, 0 retained`. It is a read-only walk now, and retained is **0** for every destroyed task. **And the defect that made 0.49 unusable: E-141** — a task in a reused slot could use **none** of its capabilities, so no restart could ever have worked; the architect's D4 property was unexercisable. `Scheduler` extracted and tested. Restart: budget 3, cooldown from the Clock, **five refusal codes host-tested distinct**, the health verdict **not** preempted (the owner's ruling), and **its only consumer is the `svc-fault` fixture — said in those words** | 0.51.0 |
| 0.51-002 | [No one task can take the mapping table from everyone else — a per-owner quota with its own refusal](./done/RFC-0.51-002-no-one-task-can-take-the-mapping-table-from-everyone-else.md) — **closed E-138** by the structure rather than by moving the test the owner's bar rejected moving: the device-mapping table has a **per-owner quota of 16 of 64**, counted on the whole `TaskId` and checked **before** table-full, following the lease table's **R-Q** — *"so no one task can take the table from everyone else"* — which is how E-110 was closed in the sibling table. **The two limits are two values**: `MmioQuotaExceeded (−45)` retryable beside `MmioTableFull (−46)`, the split `error.rs` had documented twice and this table was the only one of three without. **Shown by construction, because absence of a flake is not evidence** (one failure in thirteen CI runs): a host test refuses a holder at its share **while entries remain**, and in the `mmio` profile a peer `driver-virtio-net` completes its scan **between** the hold's begin and end lines. Both documented error tables were **20 and 6 of 29** and are now complete and **held to the enum by `syscall-doc`** | 0.51.0 |
| 0.51-003 | [A boot grant names the rights it confers — nineteen sites, no default set](./done/RFC-0.51-003-a-boot-grant-names-the-rights-it-confers.md) — **a boot grant names the rights it confers.** All **19** blanket `ALL_NON_META` grants enumerated; the constant is *a mask, never a grant* and `capability-topology` fails a tree that grants it. **Seven rights nothing checks** are conferred by none — the architect said three, and `REPLY` was the seventh, found and removed after the ruling named six. `REBOOT` is on `Reboot` capabilities only; it had been on **18 that were not**, while `bootctl`'s own grant already named the single right. **Narrowing broke a test's power, not its setup:** E-129's scenario could only show the *kind* check because the blanket supplied `RECV`, so it now uses four classified `RECV`-only fixtures and four more scenarios derive their narrowing from what the slot holds. **(c) is partial and says so:** four `Endpoint` grants carry the kind's universe, not a per-holder minimum, and the exit is **measure, don't judge** — a funnel trace over a boot that runs every image | 0.51.0 |
| 0.51-004 | [The small items said plainly — criterion 3 in the runner, a runner that says what it leaves out, the CI census, and a release record that carries its table](./done/RFC-0.51-004-the-small-items-said-plainly.md) — **closed E-139 and E-140's remedies and filed E-142.** Criterion 3 is **Gate 13** and `mdbook` **Gate 14**, so the command whose omission made a tag unpublishable is now run by the runner; **Gate 15 runs `test-all --no-qemu`**, closing criterion 4, which E-139's own text had claimed covered *in full* when the runner ran three of its six tiers. **The runner stops over-claiming**: it prints every criterion it did **not** run, derived from the cycle document at run time, and closes with *"ALL MECHANICAL GATES PASS -- NOT THE CUT VERIFIED"*. **`ci-census`** classifies all 21 `ci.yml` jobs and keeps the classification equal to the file. And **`release-records` now judges the exit-criteria table** against the cycle document's own criteria list — red first on exactly `0.49.0` and `0.50.0`, the two records the architect wrote without it | 0.51.0 |
| 0.54-001 | [The boot reads the store before it formats it — and a store it cannot read is not formatted at all](./done/RFC-0.54-001-the-boot-reads-the-store-before-it-formats-it.md) — **closed E-149, E-150 and E-153**, and the property 0.53 made unexpressible in a module now holds of the system: `init` reads both superblock mirrors and the log **before it writes anything of the store's**, prints the recovery report either way, formats only on a `FormatPermit` the verdict itself issues — a token `format()` cannot be called without — and writes **both** mirrors, so ADR-0007's *"both mirrors are written identically on each checkpoint"* is true for the first time. **D1 is the owner's ruling**: a store the node cannot read is **not** formatted; the node reports what it found and stops, and the operational cost is accepted by name. **The `store` tier is release-gated for the first time**, with `store-tail` and `store-refused` beside it — the runner damages each disk before power-on and **proves it through the policy before the boot**, because the two-boot shape the architect designed needed something inside the shipped image with the authority to destroy the store on command (**D7 overturned by D9**, on the architect's own `pre_blk_args` precedent). **Three of the architect's requirements were wrong, and the implementer refused each rather than appearing to satisfy it:** R8 was unsatisfiable arithmetic — one powered-on disk yields one verdict and one log end, so no number of boots of it prints five markers; **D10** would have formatted over a store whose version or geometry this reader does not know, whose log is not where this reader looks (**D12**); and **R17 was wrong in the direction that matters** — the exhaustive match holds the *refusing* direction, while a catch-all repeating today's answers passes 43 + 17 tests with no warning and formats over the next fault variant added. **R19** replaces that claim with a check: a host test reads the decision's own source and refuses a catch-all **by name**, with eleven mutations red by it and no other test. The permitting verdict is renamed to what it means (`NothingToKeep`, not `NeverFormatted`) and narrowed to *nothing this boot can recover*; and the boot says which of five things it did, in place of `M6: store formatted or recovered` — a marker naming an outcome that path could not produce and that had never once been true | 0.54.0 |
| 0.55-001 | [The boot reads the boot-control block before it overwrites it](./done/RFC-0.55-001-the-boot-reads-the-boot-control-block-before-it-overwrites-it.md) — tracks 0.55 | 0.55.0 |
| 0.55-002 | [The small items said plainly](./done/RFC-0.55-002-the-small-items-said-plainly.md) — tracks 0.55 | 0.55.0 |
| 0.55-004 | [What ships is decided by the record, not by the filename](./done/RFC-0.55-004-what-ships-is-decided-by-the-record-not-the-filename.md) — tracks **0.55**, before the cut — it closes E-163 and E-164, which Gate 7 refuses the tag over | 0.55.0 |
| 0.55-005 | [One source for who does what — the repository stops keeping its own copy, and an unreviewed cut costs the owner's signature](./done/RFC-0.55-005-the-cut-is-the-architects-and-the-role-source-is-not-in-this-repository.md) — tracks **0.55**, before the cut — it closes **E-166**, which Gate 7 refuses the tag over | 0.55.0 |

---

## Accepted (accepted/) — 10 RFCs

**Two lines, accepted and awaiting implementation.** RFC-0.55-003 was accepted on 2026-12-05 and the three
written for the 0.56 line on 2026-12-08, the day after `0.55.0` shipped; RFC-0.57-001 and -002 were accepted on
2026-12-22, before the 0.56.0 cut. **RFC-0.57-003 was accepted on 2026-12-23 and ships in 0.56, not 0.57** —
the owner pulled it forward because **E-171** is live drift and Gate 7 refuses a tag while any erratum is
`OPEN`, so a defect in the instrument that governs the `0.56.0` record could not stay tracked to a milestone
after the tag it affects. **RFC-0.56-004 was accepted on 2026-12-23**, as revised that day: it was written on
2026-12-08 and held while its D1 was tightened — a row naming a release must cite evidence inside that
release's own record, without which the gate would not have caught the case that produced the RFC. **RFC-0.56-005 is the fourth of the 0.56 line and carries that same
2026-12-08 date**: it was RFC-0.56-003's Item B until the owner made it its own RFC on 2026-12-22, and the
date is when the text was accepted, not when it was re-homed. **RFC-0.56-006 was accepted on 2026-12-23**,
the sixth of the 0.56 line and the last written: it takes over **E-170**'s remainder from RFC-0.56-002, and
it ships in 0.56 for the same reason RFC-0.57-003 does — the tag it blocks is this one. None is promoted by filename: `rfc promote` selects on the declared
`**Ships in:**` field (RFC-0.55-004), which is why RFC-0.55-003 carries a 0.55 number and ships in 0.56.

| RFC | Title | Milestone |
|-----|-------|-----------|
| 0.55-003 | [The boot-control block carries a change into the next boot, and the sector a service may write is decided by the disk's owner](./accepted/RFC-0.55-003-the-boot-control-block-carries-a-change-into-the-next-boot.md) | **0.56, its first line** (owner, 2026-12-05); written in the 0.55 line |
| 0.56-001 | [One definition of a run's summary, and a run that declares what it ran against](./accepted/RFC-0.56-001-one-definition-of-a-runs-summary-and-a-run-that-declares-what-it-ran.md) | 0.56 |
| 0.56-002 | [A citation a released record carries leads somewhere a reader can go](./accepted/RFC-0.56-002-a-citation-a-released-record-carries-leads-somewhere-a-reader-can-go.md) | 0.56 |
| 0.56-003 | [The small items said plainly — an unread requirement, and a published remedy that cannot work](./accepted/RFC-0.56-003-the-small-items-said-plainly.md) — Item A; its Item B is now RFC-0.56-005 (Amendment 3) | 0.56 |
| 0.56-004 | [A procedure document does not get to assert what happened](./accepted/RFC-0.56-004-a-procedure-document-does-not-get-to-assert-what-happened.md) — accepted as revised 2026-12-23 | 0.56 |
| 0.56-005 | [The published Pages remedy cannot work, and a job re-run is not a re-dispatch](./accepted/RFC-0.56-005-the-published-pages-remedy-cannot-work.md) — RFC-0.56-003's Item B until 2026-12-22; keeps **D5-D8** and acceptance criteria **5-8** | 0.56 |
| 0.56-006 | [An implemented RFC's evidence cannot be rewritten by the run that attests it](./accepted/RFC-0.56-006-an-implemented-rfcs-evidence-cannot-be-rewritten-by-the-run-it-attests.md) — tracks **E-170** (re-tracked from RFC-0.56-002) | 0.56 |
| 0.57-001 | [The roadmap says where the project is going, and a check knows when it stopped saying](./accepted/RFC-0.57-001-the-roadmap-says-where-the-project-is-going-and-a-check-knows-when-it-stopped.md) | 0.57 |
| 0.57-002 | [Every page that says how a mechanism behaves is read against the mechanism](./accepted/RFC-0.57-002-every-page-that-says-how-a-mechanism-behaves-is-read-against-the-mechanism.md) | 0.57 |
| 0.57-003 | [The list a page shows a reader is the list the parse reads](./accepted/RFC-0.57-003-the-list-a-page-shows-a-reader-is-the-list-the-parse-reads.md) — closes **E-171** | **0.56** (owner, 2026-12-23); written for the 0.57 line |

The 0.56 line's entry point for the implementation model is
[RFC-0.55-003's handoff](./handoffs/RFC-0.55-003-the-boot-control-block-carries-a-change-into-the-next-boot/implementation-handoff.md);
the others are reachable from it. **RFC-0.56-005 asks nothing of the implementation model** — D5-D8 are
implemented and reviewed, and its handoff links the record rather than copying it. **Two lines are still open for the implementation
model, and both block the 0.56.0 tag** — each declares `**Ships in:** 0.56`, so step 7 of the cut
promotes it, and `rfc promote` refuses an RFC becoming `Implemented` without an `**Evidence:**` line:
[RFC-0.57-003's handoff](./handoffs/RFC-0.57-003-the-list-a-page-shows-a-reader-is-the-list-the-parse-reads/implementation-handoff.md)
(E-171), [RFC-0.56-006's](./handoffs/RFC-0.56-006-an-implemented-rfcs-evidence-cannot-be-rewritten-by-the-run-it-attests/implementation-handoff.md)
(E-170). **RFC-0.56-004 is implemented and reviewed closed** (two rounds, 2026-12-23) and carries its
`**Evidence:**` line, so `rfc promote 0.56.0 --dry-run` no longer names it; it resolves no register entry
and waits only for the cut. **RFC-0.56-006's stage 1 is done and was the architect's** — promotion is a deliberate act
(RFC-0.27-004) and amending a released document is governance — so **21 logs were promoted and 40 citations
moved across 16 released RFCs**, each with a dated amendment; only stage 2, the two refusals and the
profile-liveness criterion, is the implementation model's, and nothing blocks it. **RFC-0.57-001 and -002 have no handoff yet** — they are written and accepted
ahead of the 0.56.0 cut, and their handoffs are the architect's to write once that cut is done, so that
nothing competes for the implementation model's attention.

`accepted/README.md` keeps the folder in a fresh clone when this list is empty.

---

## Proposed (proposed/) — 1 RFC

**One awaits the owner's acceptance.** **RFC-0.57-004** was written on 2026-12-22, on the owner's
instruction, and answers the owner's note that `CHANGELOG.md` *"tends to become bloated"*: no section links
its own release record, and the file holds every release rather than a window. *(Two RFCs written in the same
days are no longer here: RFC-0.57-003 was accepted on 2026-12-23 and scheduled into 0.56, and RFC-0.56-004 —
split out of RFC-0.56-003 because its subject is neither small nor one rule — was accepted the same day as
revised. Both are listed above.)*

| RFC | Title | Milestone |
|-----|-------|-----------|
| 0.57-004 | [The changelog points at the record, and holds a window rather than everything](./proposed/RFC-0.57-004-the-changelog-points-at-the-record-and-holds-a-window-rather-than-everything.md) | 0.57 |

`proposed/README.md` keeps the folder in a fresh clone when this list is empty.

---

## Archive (archive/) — 2 RFCs

| RFC | Title | Reason |
|-----|-------|--------|
| 0.26-002 | [The ABDD path must synchronise, not assume](./archive/RFC-0.26-002-abdd-path-synchronisation.md) | Superseded by **0.26-004** — its premise, that a usable readiness signal already existed, was false |
| 0.26-003 | [The blocked-recv test needs a rendezvous it cannot currently have](./archive/RFC-0.26-003-ipc-blocked-recv-rendezvous.md) | Superseded by **0.28-003** — its premise, that no signal existed and none could be built, was false: the kernel is the authority on a task's blocked state and can be polled |

---

## Note — no RFC coverage for v0.19–v0.21

No RFCs exist for the v0.19, v0.20, or v0.21 release lines, though the
roadmap (`ROADMAP.md`, `docs/src/roadmap/roadmap.md`) records them as
complete themes. This is inconsistent with the project's stated rule that
every significant change is RFC-governed. Raised for the record by
RFC-v0.21.3-001 §Open questions; not resolved by this index update, and no
v0.21.3 action is proposed for it.

---
