# Architecture Decisions

**Read against the tree at:** 0.57

Every architectural decision of this project, with its reasons.

**A decision is not a description of the system.** The *Today* column says how much of each is built. Every page also begins with a note, **As built**, that says what holds, what was
never built, what has changed, and which page is current. The text below the note stays as it was decided.

| When | What to do |
|---|---|
| A decision changes | Write a new ADR that replaces the old one, or a part of it. Never edit the old decision: the reason for a change is often worth more than the decision itself |
| Something that a decision foresaw has happened | Add it to that ADR with a date: an `## Amended at …` section, or a `> **Note**` beside the sentence |
| A decision is replaced as a whole | Move it to [Superseded ADRs](./superseded/) |

## Kernel and authority

| Decision | What it decides | Today |
|---|---|---|
| [ADR-0001 — Minimal Microkernel](./0001-minimal-microkernel.md) | What belongs in the kernel, and what does not | Built, without the timer interrupt |
| [ADR-0002 — Capability-Based IPC](./0002-capability-based-ipc.md) | Every act needs a capability. Messages are synchronous | Built. How a capability is transferred: replaced by ADR-0.57-001 |
| [ADR-0003 — Lease Epoch Revocation](./0003-lease-epoch-revocation.md) | Authority ends in one step, for everybody who holds it | Built. A number that wraps round: replaced by ADR-0.57-001 |
| [ADR-0.57-001 — How Authority Is Given, Named and Ended](./ADR-0.57-001-how-authority-is-given-named-and-ended.md) | What accepted RFCs had changed in ADR-0002, 0003, 0004 and 0006 | Built |

## Services, drivers and boards

| Decision | What it decides | Today |
|---|---|---|
| [ADR-0004 — User-Space Service Plane](./0004-user-space-service-plane.md) | Every service is a task of its own, and is reached by messages only | Built. Several services do no work yet. How a service is named: replaced by ADR-0.57-001 |
| [ADR-0006 — User-Space Driver Model](./0006-user-space-driver-model.md) | A driver is a service, and its device is a capability | Built. Finding the device, and the right to map it: replaced by ADR-0.57-001 |
| [ADR-v0.5-001 — PlatformProfile / BoardProfile Boundary](./ADR-v0.5-001-platform-board-boundary.md) | A board is described by a signed profile | The formats only |
| [ADR-v0.5-002 — No Runtime DTB Parsing in User-Space Services](./ADR-v0.5-002-no-runtime-dtb-parse.md) | No service reads a raw device tree | Holds. The profile that was to come from the device tree is not built |
| [ADR-v0.5-003 — Architecture Boundary via Monomorphised Trait](./ADR-v0.5-003-arch-trait-monomorphised.md) | Code for one processor sits behind one trait | Not built |

## Storage, boot and update

| Decision | What it decides | Today |
|---|---|---|
| [ADR-0007 — Append-Only State Store](./0007-append-only-state-store.md) | State is a log that only grows, and recovery reads it | Partly built: the store holds one record |
| [ADR-0.55-001 — No In-Image Authority to Destroy the State Store](./ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md) | No program on a node can erase a store that is damaged | Holds |
| [ADR-0008 — Verified Immutable Rootfs](./0008-verified-immutable-rootfs.md) | The system image is verified and is never written | Not built |
| [ADR-0009 — A/B Boot Control and Health Confirmation](./0009-ab-boot-control-health-confirmation.md) | A new system is kept only after a healthy boot | Partly built: the block and the confirmation. There is no second system |
| [ADR-0010 — Local Evidence and Recovery](./0010-local-evidence-and-recovery.md) | A node keeps evidence about itself, and recovers with it | Partly built: the evidence, in memory only |
| [ADR-v0.4-004 — Operator-Initiated Remote Update Metadata Fetch](./ADR-v0.4-004-operator-initiated-update-fetch.md) | A node asks for an update only when a person starts it | Not built |

## Trust and cryptography

| Decision | What it decides | Today |
|---|---|---|
| [ADR-0011 — Development-Grade Crypto Before Hardware Trust](./0011-development-grade-crypto-before-hardware-trust.md) | Cryptography for development may be used, and says that it is | Holds. The time limit: replaced by ADR-0.57-002 |
| [ADR-0.57-002 — Development Crypto Ends by a Condition, Not a Version](./ADR-0.57-002-development-crypto-ends-by-a-condition.md) | It ends when hardware holds the key of a node | Holds. The condition is not met |

## Network

| Decision | What it decides | Today |
|---|---|---|
| [ADR-0012 — No General Network Before Security Closure](./0012-no-general-network-before-security-closure.md) | No network before the security boundary is closed | Holds: there is no network |
| [ADR-v0.4-001 — User-space virtio-net Driver with Capability-gated Net Access](./ADR-v0.4-001-user-space-virtio-net-driver.md) | The network driver is a service, and only `netd` may use it | Partly built: it finds the device, and moves no packet |
| [ADR-v0.4-002 — netd: Capability-brokered Session Model for Network Access](./ADR-v0.4-002-netd-session-model.md) | One service hands out connections, each for one purpose | The formats only |
| [ADR-v0.4-003 — secure-transportd: Single-Suite TLS 1.3 with In-Process Crypto](./ADR-v0.4-003-secure-transportd-single-suite-tls.md) | Protected channels use one TLS 1.3 suite | The primitives only. Every handshake fails |

## Several nodes

| Decision | What it decides | Today |
|---|---|---|
| [ADR-v0.4-005 — diagnosticsd: Typed Allow-List Redaction and Bundle Authority](./ADR-v0.4-005-diagnosticsd-redaction-and-authority.md) | What a diagnostic bundle may hold, and that a person must send it | Partly built: a bundle in memory, which cannot leave the node |
| [ADR-v0.7-001 — Node Identity and Snapshot Exchange Trust Model](./ADR-v0.7-001-node-identity-trust-model.md) | From which nodes a snapshot is accepted | The format only |
| [ADR-v0.7-002 — Signed Snapshot Export and Import Verification](./ADR-v0.7-002-signed-snapshot-envelope.md) | A snapshot travels in a signed envelope | The format only, without the signature |
| [ADR-v0.7-003 — Measurement and Release Summary Sync](./ADR-v0.7-003-summary-format.md) | Nodes exchange summaries of what they measured | The format only |
| [ADR-v0.7-004 — Conflict Domain Metadata and Snapshot v2](./ADR-v0.7-004-conflict-domain-snapshot-v2.md) | Each record says who may decide about it | The format only |

## The semantic stream

| Decision | What it decides | Today |
|---|---|---|
| [ADR-0005 — Semantic Stream First](./0005-semantic-stream-first.md) | The system states what it means, and a presentation decides how to show it | Partly built: a part of the state is on the stream |
| [ADR-v0.5-004 — Semantic Catalog v1 Is Frozen](./ADR-v0.5-004-semantic-catalog-v1-frozen.md) | Published intents never change their meaning | Built |
| [ADR-v0.5-005 — proxy-text Is Output-Only; No Remote Input Path](./ADR-v0.5-005-proxy-text-no-input.md) | A presentation shows, and does not take commands. A flood cannot hide a critical message | The first part holds. The second is not built (E-210) |

## How the system is checked

| Decision | What it decides | Today |
|---|---|---|
| [ADR-v0.6-001 — Capability/IPC/Lease Property-Test Harness](./ADR-v0.6-001-property-test-harness.md) | Random histories test the rules of authority | Built |
| [ADR-v0.6-002 — Store Recovery and Boot-Control State-Machine Model Tests](./ADR-v0.6-002-store-bootctl-model-tests.md) | Models of the store and of boot control are tested in the same way | Built. The model of the store is not tied to the code |
| [ADR-v0.6-003 — Format Fuzzing and Frozen Schema Registry](./ADR-v0.6-003-format-fuzzing.md) | Every format is frozen, and its readers get random input | Built, for six readers |
| [ADR-v0.6-004 — Unsafe Boundary Inventory and Audit Automation](./ADR-v0.6-004-unsafe-audit-automation.md) | Every `unsafe` block says why it is right, and a tool checks that it does | Built |

[ADR Rename / Migration Note](./ADR-RENAME.md) is a record of 0.1.4: how the first decisions were renamed.
