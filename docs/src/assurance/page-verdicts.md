# Page verdicts

**Read against the tree at:** 0.57

One row for every Markdown page under `docs/src/`, with a verdict and the reason for it. This is the list the `page-stamps` subcheck
reads, and [the documentation audit](./documentation-audit.md) says what it is for.

- **claim-bearing**: the page says how a mechanism behaves, or states a figure, a name, a path or a command about the tree. It is read
  against the tree, and carries a `**Read against the tree at:** <milestone>` line saying when. The milestone is `MAJOR.MINOR`.
- **record**: the page records a moment (a review, an audit, a drill, release notes, a superseded decision), and **says so on its own page**,
  in a `**Status:**` line near the top that names what it records, when, and where the current statement is, if there is one. It is read
  for its pointers only and carries no stamp.
- **index or template**: the page only points the reader somewhere, or holds placeholders. It states no behaviour, carries no stamp, and
  needs no status line.

A page is therefore one of three things: read against the tree, or telling its reader that it was not, or stating nothing.

**The bound.** The pages are read from the tree; the verdict is a reader's judgement, and no instrument can make it. A page wrongly
called *record* or *index or template* is dropped silently from reading, which is why a record must say so itself: a reader of the page,
not only of this list, can see that it was not read for claims. A page wrongly called *claim-bearing* costs reading time and nothing
else, so a page in doubt is *claim-bearing*. A page that changes what it is moves its row in the same commit: the subcheck is red for a
page with no row, a row with no page, a page with two rows, a record without its status line, and a stamp that does not belong.

**Format, for the reader that is a program.** The table below has three columns. The first holds the page's path under `docs/src/` in
backticks, the second is exactly `claim-bearing`, `record` or `index or template`, the third is the reason. A line that does not start with `|`, and anything inside a code fence, is prose; the table's header and
separator lines are skipped; any other line that starts with `|` and is not a row of that table is an error.

| Page | Verdict | Reason |
|---|---|---|
| `README.md` | claim-bearing | the first page of the book: says what Fjell is and sends the reader on; a statement a reader acts on |
| `SUMMARY.md` | index or template | the book's navigation tree, held by `summary-completeness`; it states no behaviour |
| `abi/ipc-register-layout.md` | claim-bearing | states the IPC register layout, a contract the kernel and services implement |
| `abi/policy.md` | claim-bearing | states the ABI stability policy and what a breaking change requires |
| `abi/stability.md` | claim-bearing | states the stability tiers the ABI snapshot carries |
| `abi/v0.1-inventory.md` | claim-bearing | an inventory of the v0.1 ABI and protocols: names, numbers and layouts a reader would trust |
| `adr/0001-minimal-microkernel.md` | claim-bearing | an accepted ADR ("ADR-0001 — Minimal Microkernel"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0002-capability-based-ipc.md` | claim-bearing | an accepted ADR ("ADR-0002 — Capability-Based IPC"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0003-lease-epoch-revocation.md` | claim-bearing | an accepted ADR ("ADR-0003 — Lease Epoch Revocation"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0004-user-space-service-plane.md` | claim-bearing | an accepted ADR ("ADR-0004 — User-Space Service Plane"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0005-semantic-stream-first.md` | claim-bearing | an accepted ADR ("ADR-0005 — Semantic Stream First"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0006-user-space-driver-model.md` | claim-bearing | an accepted ADR ("ADR-0006 — User-Space Driver Model"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0007-append-only-state-store.md` | claim-bearing | an accepted ADR ("ADR-0007 — Append-Only State Store"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0008-verified-immutable-rootfs.md` | claim-bearing | an accepted ADR ("ADR-0008 — Verified Immutable Rootfs"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0009-ab-boot-control-health-confirmation.md` | claim-bearing | an accepted ADR ("ADR-0009 — A/B Boot Control and Health Confirmation"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0010-local-evidence-and-recovery.md` | claim-bearing | an accepted ADR ("ADR-0010 — Local Evidence and Recovery"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0011-development-grade-crypto-before-hardware-trust.md` | claim-bearing | an accepted ADR ("ADR-0011 — Development-Grade Crypto Before Hardware Trust"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/0012-no-general-network-before-security-closure.md` | claim-bearing | an accepted ADR ("ADR-0012 — No General Network Before Security Closure"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md` | claim-bearing | an accepted ADR ("ADR-0.55-001 — No In-Image Authority to Destroy the State Store"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md` | claim-bearing | an accepted ADR ("ADR-0.57-001 — How Authority Is Given, Named and Ended"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-0.57-002-development-crypto-ends-by-a-condition.md` | claim-bearing | an accepted ADR ("ADR-0.57-002 — Development Crypto Ends by a Condition, Not a Version"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-RENAME.md` | record | a record of the RFC 045 ADR renaming; it maps old numbers to new |
| `adr/ADR-v0.4-001-user-space-virtio-net-driver.md` | claim-bearing | an accepted ADR ("ADR-v0.4-001 — User-space virtio-net Driver with Capability-gated Net Access"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.4-002-netd-session-model.md` | claim-bearing | an accepted ADR ("ADR-v0.4-002 — netd: Capability-brokered Session Model for Network Access"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.4-003-secure-transportd-single-suite-tls.md` | claim-bearing | an accepted ADR ("ADR-v0.4-003 — secure-transportd: Single-Suite TLS 1.3 with In-Process Crypto"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.4-004-operator-initiated-update-fetch.md` | claim-bearing | an accepted ADR ("ADR-v0.4-004 — Operator-Initiated Remote Update Metadata Fetch"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.4-005-diagnosticsd-redaction-and-authority.md` | claim-bearing | an accepted ADR ("ADR-v0.4-005 — diagnosticsd: Typed Allow-List Redaction and Bundle Authority"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.5-001-platform-board-boundary.md` | claim-bearing | an accepted ADR ("ADR-v0.5-001 — PlatformProfile / BoardProfile Boundary"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.5-002-no-runtime-dtb-parse.md` | claim-bearing | an accepted ADR ("ADR-v0.5-002 — No Runtime DTB Parsing in User-Space Services"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.5-003-arch-trait-monomorphised.md` | claim-bearing | an accepted ADR ("ADR-v0.5-003 — Architecture Boundary via Monomorphised Trait"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.5-004-semantic-catalog-v1-frozen.md` | claim-bearing | an accepted ADR ("ADR-v0.5-004 — Semantic Catalog v1 Is Frozen"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.5-005-proxy-text-no-input.md` | claim-bearing | an accepted ADR ("ADR-v0.5-005 — proxy-text Is Output-Only; No Remote Input Path"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.6-001-property-test-harness.md` | claim-bearing | an accepted ADR ("ADR-v0.6-001 — Capability/IPC/Lease Property-Test Harness"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.6-002-store-bootctl-model-tests.md` | claim-bearing | an accepted ADR ("ADR-v0.6-002 — Store Recovery and Boot-Control State-Machine Model Tests"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.6-003-format-fuzzing.md` | claim-bearing | an accepted ADR ("ADR-v0.6-003 — Format Fuzzing and Frozen Schema Registry"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.6-004-unsafe-audit-automation.md` | claim-bearing | an accepted ADR ("ADR-v0.6-004 — Unsafe Boundary Inventory and Audit Automation"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.7-001-node-identity-trust-model.md` | claim-bearing | an accepted ADR ("ADR-v0.7-001 — Node Identity and Snapshot Exchange Trust Model"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.7-002-signed-snapshot-envelope.md` | claim-bearing | an accepted ADR ("ADR-v0.7-002 — Signed Snapshot Export and Import Verification"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.7-003-summary-format.md` | claim-bearing | an accepted ADR ("ADR-v0.7-003 — Measurement and Release Summary Sync"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/ADR-v0.7-004-conflict-domain-snapshot-v2.md` | claim-bearing | an accepted ADR ("ADR-v0.7-004 — Conflict Domain Metadata and Snapshot v2"): its decision is not rewritten, but it says how the system behaves now where it describes the mechanism |
| `adr/README.md` | claim-bearing | states the ADR rule (replace, never edit; amendments dated) and indexes the decisions: a statement of how the record is kept |
| `adr/superseded/0001-target-architecture.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/0002-microkernel-boundary.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/0003-capability-security.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/0004-semantic-stream.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/0005-v010-scope.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/0006-device-driver-model.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/0007-persistent-store-model.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/0008-verified-rootfs-trust-model.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/0009-ab-boot-control.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/0010-inline-init-workaround.md` | record | a superseded ADR, replaced by a later decision (its status line names it); read for pointers only |
| `adr/superseded/README.md` | record | the index of the replaced decisions; its own status line says nothing under it describes how the system works today |
| `api/semantic-catalog.md` | claim-bearing | the intent catalog: numbers and shapes a producer and a consumer rely on |
| `api/syscalls.md` | claim-bearing | the syscall reference, held in part by the `syscall-doc` subcheck |
| `architecture/capability-system.md` | claim-bearing | states how authority is held (CSpace, handles, no ambient authority) |
| `architecture/fleet.md` | claim-bearing | states what fleet operations are and how they flow |
| `architecture/leases.md` | claim-bearing | states how a lease bounds a capability and what revocation does |
| `architecture/measurement-and-attestation.md` | claim-bearing | describes the measurement chain and attestation |
| `architecture/overview.md` | claim-bearing | the architecture overview: components and how they relate |
| `architecture/v0.3-001-trust-provider.md` | claim-bearing | describes the trust-provider design and says it landed: a mechanism description |
| `architecture/v0.3-002-keyring.md` | claim-bearing | describes the keyring and key-purpose design and says it landed: a mechanism description |
| `assurance/documentation-audit.md` | claim-bearing | states how the documentation is checked and what is and is not covered |
| `assurance/instrument-audit-backlog.md` | record | a decision brief dated 2026-09-08 for the owner's choice of the next milestone's theme: a record of that decision |
| `assurance/instrument-audit-closeout.md` | record | the disposition of that audit, dated 2026-08-03: a record |
| `assurance/instrument-audit.md` | record | the row-level register of one dated audit (RFC-0.24-001), whose close-out disposed of it: a record of what was found then. **Exclusion to review: it is the longest page** |
| `assurance/mmio-audit-v0.12.md` | record | the MMIO ordering audit made at v0.12, with its 23 sites: a record of that moment (its status line says so, and names the command that gives the current figure) |
| `assurance/page-verdicts.md` | claim-bearing | the list the `page-stamps` subcheck reads; it states what each verdict means and no mechanism beyond that |
| `assurance/proofs/appendices/A-risk-register.md` | claim-bearing | states rules in the present tense ("do not gate ordinary PRs", "start with optional CI") that CI now contradicts or confirms |
| `assurance/proofs/appendices/B-anti-patterns.md` | claim-bearing | states rules about what a proof must be and when to wait; in doubt, claim-bearing |
| `assurance/proofs/appendices/C-glossary-additions.md` | claim-bearing | defines what a tier and a proof gate are, which the proof gate policy also does |
| `assurance/proofs/checklists/proof-drift-review-checklist.md` | claim-bearing | a checklist whose items are commands and files |
| `assurance/proofs/checklists/release-proof-gate-checklist.md` | claim-bearing | a checklist whose items are commands and files of the release gate |
| `assurance/proofs/checklists/verus-pr-checklist.md` | claim-bearing | a checklist whose items are commands and files |
| `assurance/proofs/guides/01-verus-developer-handoff.md` | claim-bearing | a guide that tells a developer how the proof workflow runs, with commands |
| `assurance/proofs/guides/02-proof-authoring-guide.md` | claim-bearing | a guide to authoring proofs in this repository's layout, with commands |
| `assurance/proofs/guides/03-proof-to-rust-conformance-workflow.md` | claim-bearing | describes the conformance workflow between proof and Rust, with names |
| `assurance/proofs/guides/04-reviewer-guide.md` | claim-bearing | tells a reviewer what to check and with which tools |
| `assurance/proofs/guides/05-migration-guide-for-existing-rust-modules.md` | claim-bearing | a procedure with commands and file names |
| `assurance/proofs/guides/06-when-not-to-use-verus.md` | claim-bearing | guidance on scope that names what the proof gate covers |
| `assurance/proofs/proof-gate-policy.md` | claim-bearing | states what the proof gate blocks and when |
| `assurance/proofs/review-records/v0.17-pilot-targets.md` | record | a proof review record: it records one review at one moment |
| `assurance/proofs/review-records/v0.18-architect-review-decisions.md` | record | a proof review record: it records one review at one moment |
| `assurance/proofs/review-records/v0.21.3-prover-upgrade.md` | record | a proof review record: it records one review at one moment |
| `assurance/proofs/review-records/v0.42-prover-upgrade.md` | record | a proof review record: it records one review at one moment |
| `assurance/proofs/review-records/v0.57-boot-control-promotion.md` | record | a proof review record: it records one review at one moment |
| `assurance/proofs/templates/proof-review-record-template.md` | index or template | a template with placeholders (`<...>`); it states no behaviour |
| `assurance/proofs/templates/rfc-supplement-template.md` | index or template | a template with placeholders (`<...>`); it states no behaviour |
| `assurance/proofs/templates/verus-target-proposal-template.md` | index or template | a template with placeholders (`<...>`); it states no behaviour |
| `assurance/property-tests.md` | claim-bearing | states a count of properties and cases and the command that runs them |
| `assurance/unsafe-charter.md` | claim-bearing | states the rules for `unsafe` and where it is allowed |
| `assurance/unsafe-gate.md` | claim-bearing | states what the unsafe gate checks and how |
| `assurance/verus-setup.md` | claim-bearing | installation and invocation steps for the proof toolchain |
| `audit/capability-lease-enforcement-audit-v0.1.md` | record | a dated audit of v0.1.x (input to the v0.2 RFC set): a record of the state it audited |
| `audit/evidence-export-audit-v0.1.md` | record | a dated audit of v0.1.x evidence export: a record of the state it audited |
| `audit/mmio-dma-boundary-audit-v0.1.md` | record | a dated audit of v0.1.x MMIO/DMA boundaries: a record of the state it audited |
| `compliance/standards-mapping.md` | claim-bearing | maps requirements to artifacts; held in part by `standards-mapping`, which checks that a path resolves and not that the row is true |
| `contributing/rfc-process.md` | claim-bearing | states the RFC process and where an RFC lives at each stage |
| `deployment/starfive-visionfive2.md` | claim-bearing | a deployment procedure with commands and addresses ("follow these steps exactly") |
| `dev/modes.md` | claim-bearing | describes developer modes and says when they land; the statement can be false either way |
| `dev/trust-report.md` | claim-bearing | shows the `trust-report` command and the sections it produces |
| `external-design/README.md` | claim-bearing | states the external-design tier's scope and says it maps the as-built codebase at a named version |
| `external-design/abdd-semantic.md` | claim-bearing | the external design of a subsystem, mapped to the as-built code ("External Design — ABDD / Semantic Streams") |
| `external-design/audit-observability.md` | claim-bearing | the external design of a subsystem, mapped to the as-built code ("External Design — Audit & Observability") |
| `external-design/boot-upgrade.md` | claim-bearing | the external design of a subsystem, mapped to the as-built code ("External Design — Boot & Upgrade") |
| `external-design/capability-lease.md` | claim-bearing | the external design of a subsystem, mapped to the as-built code ("External Design — Capability & Lease") |
| `external-design/developer-surface.md` | claim-bearing | the external design of a subsystem, mapped to the as-built code ("External Design — Developer Surface") |
| `external-design/ipc.md` | claim-bearing | the external design of a subsystem, mapped to the as-built code ("External Design — IPC") |
| `external-design/kernel.md` | claim-bearing | the external design of a subsystem, mapped to the as-built code ("External Design — Kernel") |
| `external-design/security-trust.md` | claim-bearing | the external design of a subsystem, mapped to the as-built code ("External Design — Security & Trust") |
| `external-design/services.md` | claim-bearing | the external design of a subsystem, mapped to the as-built code ("External Design — User-Space Services") |
| `faq.md` | claim-bearing | answers questions about what the system does and does not do |
| `history/changelog-0.1x.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/changelog-0.2x.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/changelog-0.3x.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/changelog-0.4x.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/documentation-structure-audit.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-0.21.2/README.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-0.21.2/decision-log.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-0.21.2/evidence/README.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-0.21.2/external-design.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-0.21.2/implementation-notes.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-0.21.2/ops-security.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-0.21.2/project-summary.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-0.21.2/testing-and-gates.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-v0.17-v0.18.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-v0.19-v0.20.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/handoff-v0.9-v0.15.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/lessons-from-v0.14.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/roadmap-to-0.27.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/v0.1.0-limitations.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/v0.1.0-scope.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/v0.1.1-dev-summary.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/v0.1.x-release-checklist.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/v0.2.0-release-gate.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/v0.2.x-dev-summary.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/v0.7-release-notes.md` | record | a record of its moment, kept under `history/` with a *Historical* status line; read for pointers only |
| `history/v1.0-release-notes.md` | record | draft release notes for a v1.0.0 release that was never made; its status line says so and points at `v1-limitations.md` |
| `identity/v1-direction.md` | claim-bearing | lists the project's permanent invariants in the present tense |
| `internals/architecture-overview.md` | claim-bearing | describes how the kernel and tooling work ("Architecture Overview") |
| `internals/design-philosophy.md` | claim-bearing | describes how the kernel and tooling work ("Design Philosophy") |
| `internals/local-development.md` | claim-bearing | describes how the kernel and tooling work ("Local Development") |
| `internals/memory-model.md` | claim-bearing | describes how the kernel and tooling work ("Memory Model") |
| `internals/negative-tests.md` | claim-bearing | describes how the kernel and tooling work ("Fjell OS — Negative Tests") |
| `internals/qemu-tests.md` | claim-bearing | describes how the kernel and tooling work ("QEMU Tests") |
| `internals/task-model.md` | claim-bearing | describes how the kernel and tooling work ("Task Model") |
| `internals/trap-syscall.md` | claim-bearing | describes how the kernel and tooling work ("Trap and Syscall") |
| `internals/unsafe-policy.md` | claim-bearing | describes how the kernel and tooling work ("`unsafe` Policy") |
| `intro/non-goals.md` | claim-bearing | states what the project does not target |
| `intro/what-is-fjell.md` | claim-bearing | states what the system is and does |
| `intro/why-fjell.md` | claim-bearing | states the purpose and the properties the design claims |
| `operations/reading-a-node-image.md` | claim-bearing | describes `cargo xtask disk explain` and what it prints |
| `operations/recovery-drills/v0.16-dr-walkthrough.md` | record | a dated drill attestation (v0.16.0): a record. Round 2 adds one dated note at its top, as the handoff directs |
| `operations/recovery-guide.md` | claim-bearing | an operator's guide: commands and procedures a reader acts on during an incident |
| `perf/baseline.md` | claim-bearing | states benchmark figures and tolerances |
| `reference/audit-event-format.md` | claim-bearing | states the audit event's fields and the ring's behaviour |
| `reference/capability-model.md` | claim-bearing | states the capability model |
| `reference/configuration-format.md` | claim-bearing | states the configuration format and what is implemented |
| `reference/intent-stream-schema.md` | claim-bearing | states the intent schema and what is implemented |
| `reference/ipc-model.md` | claim-bearing | states IPC operations and which block |
| `reference/syscall-abi.md` | claim-bearing | states the syscall ABI |
| `releasing/release-checklist.md` | claim-bearing | the release checklist: commands and an order of steps a cutter follows |
| `releasing/release-handoff.md` | claim-bearing | the standing handoff for a release candidate: steps, commands and rules |
| `releasing/reproducibility.md` | claim-bearing | states what the builds depend on to be bit-for-bit reproducible |
| `releasing/v0-release-cycle.md` | claim-bearing | the release cycle: exit criteria, commands, and sentences that gates read |
| `releasing/v0.16-release-notes.md` | record | release notes of one release, dated 2026-05-28: a record |
| `releasing/v1-limitations.md` | claim-bearing | the limitations register: each row says what the system does not do. **Findings come to the architect, who stamps it** |
| `releasing/v1-non-goals-review.md` | record | a dated review required by RFC-v0.15-005 before 0.15.0 landed: a record |
| `releasing/v1-non-goals.md` | claim-bearing | states what v1.0 does not do, each individually justified |
| `releasing/v1-readiness.md` | claim-bearing | the readiness matrix: a status per requirement, with a summary block `readiness-summary` checks |
| `requirements/requirements-analysis.md` | record | a structured summary of the original discovery dialogue: the narrative of how the requirements arose |
| `requirements/requirements-definition.md` | claim-bearing | the requirements baseline: states what is required; its note under the title says the as-built is elsewhere, and the present-tense requirement text can be false of the tree |
| `roadmap/v0.1.x-stabilization.md` | record | the plan for v0.1.1 to v0.1.5, a record of what was planned then: its status line says Historical and names `ROADMAP.md` as the current plan |
| `roadmap/v0.2-preparation-backlog.md` | record | frozen at the v0.1.5 tag, by its own header: a record |
| `roadmap/v0.23-direction-options.md` | record | an options paper that says it "decides nothing" and whose numbers were measured at 0.22.0: a record of that planning moment |
| `sdk/cap-manifest.md` | claim-bearing | describes the manifest and its validation command |
| `sdk/cookbook.md` | claim-bearing | recipes with code for writing a service |
| `sdk/overview.md` | claim-bearing | states what `fjell-sdk` exports and how it is used |
| `sdk/writing-a-service.md` | claim-bearing | a procedure for writing a service, with code and commands |
| `security/adversarial-review-v0.16.md` | record | a dated review that closed E-007 and E-009: a record of that review |
| `security/advisories/README.md` | claim-bearing | states that no advisory has been published; the `security-advisories` subcheck holds its shape |
| `security/advisory-process.md` | claim-bearing | states how a vulnerability is reported, triaged and disclosed |
| `security/threat-model-v0.1.md` | record | the threat model of v0.1.2, superseded by `threat-model-v1.md`; its status line says so |
| `security/threat-model-v1.md` | claim-bearing | the threat model, authoritative for v1.0.0: threats and the mechanisms said to counter them |
| `security/v0.1.0-known-non-goals.md` | record | its status line: Frozen at v0.1.0 (May 2026) |
| `tutorials/quick-start.md` | claim-bearing | commands a newcomer runs, in order |
