# Page Verdicts

**Read against the tree at:** 0.57

One row for each page of this book: what kind of page it is, and why. [How This Documentation Is Kept](./documentation-audit.md) explains the four kinds.

- **normative**: the page says what must be true. It carries a `**Status:**` line with the word *Normative*. It is not changed to match the code. Where it also says what holds today, it carries a stamp for that part.
- **claim-bearing**: the page says how something is today, or states a name, a number, a path or a command. It is compared with the code, and carries `**Read against the tree at:** <milestone>`, written `MAJOR.MINOR`.
- **record**: the page records one moment. It says so in a `**Status:**` line near its top, and names the page that is current. It is read for its links only, and carries no stamp.
- **index or template**: the page only points somewhere else, and states nothing.

The `page-stamps` check reads this table. It fails for a page without a row, a row without a page, a page with two rows, a page whose own first lines do not say what its row says, and a stamp that is missing
or does not belong. **The verdict itself is a person's judgement, and nothing checks it.** When in doubt, a page is *claim-bearing*: that costs reading time and hides nothing. When a page becomes something else, its row changes in the same commit.

The table has three columns: the path under `docs/src/` in backticks, the verdict, and the reason. A line that starts with `|` and is neither the head of the table nor such a row is an error.

| Page | Verdict | Why |
|---|---|---|
| `README.md` | claim-bearing | the front page of the book: what Fjell OS is, and where to go |
| `SUMMARY.md` | index or template | the book's navigation tree, held by `summary-completeness`; it states no behaviour |
| `abi/ipc-register-layout.md` | normative | the register layout of a message, which the kernel and every service must keep to |
| `abi/policy.md` | normative | which interfaces are stable, and what a breaking change has to go through (RFC-v0.10-002), with what notices one today |
| `adr/0001-minimal-microkernel.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0002-capability-based-ipc.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0003-lease-epoch-revocation.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0004-user-space-service-plane.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0005-semantic-stream-first.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0006-user-space-driver-model.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0007-append-only-state-store.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0008-verified-immutable-rootfs.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0009-ab-boot-control-health-confirmation.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0010-local-evidence-and-recovery.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0011-development-grade-crypto-before-hardware-trust.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/0012-no-general-network-before-security-closure.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-0.57-002-development-crypto-ends-by-a-condition.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-RENAME.md` | record | a record of the RFC 045 ADR renaming; it maps old numbers to new |
| `adr/ADR-v0.4-001-user-space-virtio-net-driver.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.4-002-netd-session-model.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.4-003-secure-transportd-single-suite-tls.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.4-004-operator-initiated-update-fetch.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.4-005-diagnosticsd-redaction-and-authority.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.5-001-platform-board-boundary.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.5-002-no-runtime-dtb-parse.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.5-003-arch-trait-monomorphised.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.5-004-semantic-catalog-v1-frozen.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.5-005-proxy-text-no-input.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.6-001-property-test-harness.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.6-002-store-bootctl-model-tests.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.6-003-format-fuzzing.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.6-004-unsafe-audit-automation.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.7-001-node-identity-trust-model.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.7-002-signed-snapshot-envelope.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.7-003-summary-format.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/ADR-v0.7-004-conflict-domain-snapshot-v2.md` | claim-bearing | a decision, kept as it was taken; its *As built* note says what holds today |
| `adr/README.md` | claim-bearing | the index of the decisions, with how much of each is built |
| `adr/superseded/0001-target-architecture.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/0002-microkernel-boundary.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/0003-capability-security.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/0004-semantic-stream.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/0005-v010-scope.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/0006-device-driver-model.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/0007-persistent-store-model.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/0008-verified-rootfs-trust-model.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/0009-ab-boot-control.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/0010-inline-init-workaround.md` | record | a replaced decision; its status line names the one in force |
| `adr/superseded/README.md` | record | the index of the replaced decisions |
| `api/semantic-catalog.md` | claim-bearing | the intent catalog: numbers and shapes a producer and a consumer rely on |
| `api/syscalls.md` | claim-bearing | every system call and error value; `syscall-doc` compares numbers, names, wrappers and values with the code |
| `architecture/fleet.md` | claim-bearing | says what exists for running several nodes, on the host and on a node |
| `architecture/measurement-and-attestation.md` | claim-bearing | says what a node measures, what it signs, and what that is worth |
| `architecture/overview.md` | claim-bearing | the one overview of the parts of the system and what each may do |
| `architecture/v0.3-001-trust-provider.md` | claim-bearing | says what the trust provider is and who uses it |
| `architecture/v0.3-002-keyring.md` | claim-bearing | says what the keyring checks and what it does not |
| `assurance/documentation-audit.md` | claim-bearing | says how this documentation is kept, what checks it, and what nothing checks |
| `assurance/instrument-audit-backlog.md` | record | a decision brief dated 2026-09-08 for the owner's choice of the next milestone's theme: a record of that decision |
| `assurance/instrument-audit-closeout.md` | record | the disposition of that audit, dated 2026-08-03: a record |
| `assurance/instrument-audit.md` | record | the row-level register of one dated audit (RFC-0.24-001), whose close-out disposed of it: a record of what was found then |
| `assurance/mmio-audit-v0.12.md` | record | the MMIO ordering audit made at v0.12, with its 23 sites: a record of that moment (its status line says so, and names the command that gives the current figure) |
| `assurance/page-verdicts.md` | claim-bearing | this list, and what each verdict means |
| `assurance/proofs/proof-gate-policy.md` | normative | which proofs a release needs, and how a proof gets there |
| `assurance/proofs/review-records/v0.17-pilot-targets.md` | record | the record of one proof review |
| `assurance/proofs/review-records/v0.18-architect-review-decisions.md` | record | the record of one proof review |
| `assurance/proofs/review-records/v0.21.3-prover-upgrade.md` | record | the record of one proof review |
| `assurance/proofs/review-records/v0.42-prover-upgrade.md` | record | the record of one proof review |
| `assurance/proofs/review-records/v0.57-boot-control-promotion.md` | record | the record of one proof review |
| `assurance/proofs/working-with-proofs.md` | claim-bearing | a guide to writing, reviewing and running the proofs, with commands and files |
| `assurance/property-tests.md` | claim-bearing | says which tests run the code that ships and which a model, and what is fuzzed |
| `assurance/unsafe-charter.md` | claim-bearing | states the rules for `unsafe` code, and what the check reads |
| `audit/capability-lease-enforcement-audit-v0.1.md` | record | a dated audit of v0.1.x (input to the v0.2 RFC set): a record of the state it audited |
| `audit/evidence-export-audit-v0.1.md` | record | a dated audit of v0.1.x evidence export: a record of the state it audited |
| `audit/mmio-dma-boundary-audit-v0.1.md` | record | a dated audit of v0.1.x MMIO/DMA boundaries: a record of the state it audited |
| `compliance/standards-mapping.md` | claim-bearing | maps requirements to artifacts; held in part by `standards-mapping`, which checks that a path resolves and not that the row is true |
| `contributing/rfc-process.md` | claim-bearing | states the RFC process and where an RFC lives at each stage |
| `contributing/tests-and-checks.md` | normative | the rules for tests and checks, so that a green result means something, with whether each holds today |
| `deployment/starfive-visionfive2.md` | claim-bearing | says what is known about one real board, and that Fjell does not run on it |
| `design-rules/README.md` | normative | the index of the design rules, and what the words in their *Today* column mean |
| `design-rules/audit.md` | normative | the design rules for what is recorded, and by whom, with whether each holds today |
| `design-rules/authority.md` | normative | the design rules for capabilities, leases, the broker, messages, with whether each holds today |
| `design-rules/formats.md` | normative | the design rules for what is stored or sent and for what a program calls, with whether each holds today |
| `design-rules/kernel.md` | normative | the design rules for memory, tasks, scheduling, traps, with whether each holds today |
| `design-rules/semantic.md` | normative | the design rules for nodes, actions, presentations, with whether each holds today |
| `design-rules/services.md` | normative | the design rules for services, health, configuration, drivers, with whether each holds today |
| `design-rules/storage.md` | normative | the design rules for block writes, the store, boot control, installing, with whether each holds today |
| `design-rules/trust-and-recovery.md` | normative | the design rules for verification, keys, snapshots, measurement, attestation, recovery, with whether each holds today |
| `dev/modes.md` | claim-bearing | describes the ways to run the system while developing |
| `dev/trust-report.md` | claim-bearing | says what the trust report must hold, and what it holds |
| `external-design/README.md` | claim-bearing | the index of the design pages, and the form that they share |
| `external-design/abdd-semantic.md` | claim-bearing | how one subsystem works today |
| `external-design/audit-observability.md` | claim-bearing | how one subsystem works today |
| `external-design/boot-upgrade.md` | claim-bearing | how one subsystem works today |
| `external-design/capability-lease.md` | claim-bearing | how one subsystem works today |
| `external-design/developer-surface.md` | claim-bearing | how one subsystem works today |
| `external-design/ipc.md` | claim-bearing | how one subsystem works today |
| `external-design/kernel.md` | claim-bearing | how one subsystem works today |
| `external-design/security-trust.md` | claim-bearing | how one subsystem works today |
| `external-design/services.md` | claim-bearing | how one subsystem works today |
| `external-design/storage.md` | claim-bearing | how one subsystem works today |
| `faq.md` | claim-bearing | answers questions about what the system does and does not do |
| `history/README.md` | record | the index of the records; its status line says what a record is |
| `history/changelog-0.0x.md` | record | a record; its status line says of what and when |
| `history/changelog-0.1x.md` | record | a record; its status line says of what and when |
| `history/changelog-0.2x.md` | record | a record; its status line says of what and when |
| `history/changelog-0.3x.md` | record | a record; its status line says of what and when |
| `history/changelog-0.4x.md` | record | a record; its status line says of what and when |
| `history/documentation-structure-audit.md` | record | a record; its status line says of what and when |
| `history/handoff-0.21.2/README.md` | record | a record; its status line says of what and when |
| `history/handoff-0.21.2/decision-log.md` | record | a record; its status line says of what and when |
| `history/handoff-0.21.2/evidence/README.md` | record | a record; its status line says of what and when |
| `history/handoff-0.21.2/external-design.md` | record | a record; its status line says of what and when |
| `history/handoff-0.21.2/implementation-notes.md` | record | a record; its status line says of what and when |
| `history/handoff-0.21.2/ops-security.md` | record | a record; its status line says of what and when |
| `history/handoff-0.21.2/project-summary.md` | record | a record; its status line says of what and when |
| `history/handoff-0.21.2/testing-and-gates.md` | record | a record; its status line says of what and when |
| `history/handoff-v0.17-v0.18.md` | record | a record; its status line says of what and when |
| `history/handoff-v0.19-v0.20.md` | record | a record; its status line says of what and when |
| `history/handoff-v0.9-v0.15.md` | record | a record; its status line says of what and when |
| `history/lessons-from-v0.14.md` | record | a record; its status line says of what and when |
| `history/limitations-record-to-0.57.md` | record | the limitations page as it stood on 2026-12-31, before it was shortened |
| `history/readiness-record-to-0.57.md` | record | the readiness page as it stood on 2026-12-31, before its log was taken out |
| `history/release-checklist-record-to-0.57.md` | record | the checklist for 1.0 as it stood on 2026-12-31, when it was still a complete second procedure |
| `history/release-cycle-record-to-0.57.md` | record | the page on the release cycle as it stood on 2026-12-31, before it was shortened |
| `history/release-handoff-record-to-0.57.md` | record | the standing handoff for a candidate as it stood on 2026-12-31, before it was shortened |
| `history/roadmap-to-0.27.md` | record | a record; its status line says of what and when |
| `history/v0.1.0-limitations.md` | record | a record; its status line says of what and when |
| `history/v0.1.0-scope.md` | record | a record; its status line says of what and when |
| `history/v0.1.1-dev-summary.md` | record | a record; its status line says of what and when |
| `history/v0.1.x-release-checklist.md` | record | a record; its status line says of what and when |
| `history/v0.2.0-release-gate.md` | record | a record; its status line says of what and when |
| `history/v0.2.x-dev-summary.md` | record | a record; its status line says of what and when |
| `history/v0.7-release-notes.md` | record | a record; its status line says of what and when |
| `history/v1.0-release-notes.md` | record | draft release notes for a v1.0.0 release that was never made; its status line says so and points at `v1-limitations.md` |
| `identity/v1-direction.md` | normative | the identity of the project and its permanent invariants (RFC 061), with how far each holds today |
| `internals/design-philosophy.md` | normative | the six principles that every design has to serve, with how far each holds today |
| `internals/local-development.md` | claim-bearing | commands and folders that a contributor uses |
| `internals/memory-model.md` | claim-bearing | explains how the kernel handles memory; the rules are in `design-rules/kernel.md` |
| `internals/qemu-tests.md` | claim-bearing | says how the tests in the emulator work, and how to add one |
| `internals/task-model.md` | claim-bearing | explains tasks and the scheduler; the rules are in `design-rules/kernel.md` |
| `internals/trap-syscall.md` | claim-bearing | explains traps; the rules are in `design-rules/kernel.md` |
| `intro/what-is-fjell.md` | claim-bearing | states what the system is and does |
| `intro/why-fjell.md` | claim-bearing | states the purpose and the properties the design claims |
| `operations/reading-a-node-image.md` | claim-bearing | describes `cargo xtask disk explain` and what it prints |
| `operations/recovery-drills/v0.16-dr-walkthrough.md` | record | a dated drill attestation (v0.16.0): a record |
| `operations/recovery-guide.md` | claim-bearing | an operator's guide: commands and procedures a reader acts on during an incident |
| `perf/baseline.md` | claim-bearing | states benchmark figures and tolerances |
| `releasing/release-checklist.md` | claim-bearing | what 1.0.0 needs in addition: commands and an order of steps that a person follows |
| `releasing/release-handoff.md` | claim-bearing | how a release candidate is prepared: steps, commands and rules |
| `releasing/reproducibility.md` | claim-bearing | states what the builds depend on to be bit-for-bit reproducible |
| `releasing/v0-release-cycle.md` | claim-bearing | how a version is released: exit criteria, commands, and sentences that gates read |
| `releasing/v0.16-release-notes.md` | record | release notes of one release, dated 2026-05-28: a record |
| `releasing/v1-limitations.md` | claim-bearing | what a node does not do today |
| `releasing/v1-non-goals-review.md` | record | a dated review required by RFC-v0.15-005 before 0.15.0 landed: a record |
| `releasing/v1-non-goals.md` | normative | what the project decided not to do in 1.0 (RFC-v0.15-005) |
| `releasing/v1-readiness.md` | claim-bearing | what 1.0 was planned to need and what exists, with a summary that `readiness-summary` checks |
| `requirements/designs-not-built.md` | claim-bearing | says which parts of the accepted designs nobody has built, and where each stands |
| `requirements/requirements-analysis.md` | record | a structured summary of the original discovery dialogue: the narrative of how the requirements arose |
| `requirements/requirements-definition.md` | normative | the requirements, as the project was founded on them |
| `requirements/requirements-status.md` | claim-bearing | says for each requirement whether it is met today, and what is missing |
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
