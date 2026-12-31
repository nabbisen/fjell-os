# Readiness for 1.0: The Record to 0.57

**Status:** Historical — the text of the readiness page as it stood on 2026-12-31, word for word. It is not maintained. For what is true today, read [Readiness for 1.0](../releasing/v1-readiness.md).

Most of it is a log. At each release from 0.35.0 to 0.56.0 somebody counted the rows again and wrote down what the release had changed in them. It was nothing, but for the row about the proofs.

**This page counted 52 rows as done. The current one counts fewer, and nothing was lost in between.** A row was done here as soon as something with its name existed. Twelve such rows named a library that nothing uses, a playbook that was never
written, a guide whose steps do not work, or a report without its main content. They are *deferred* on the current page. Three rows that said the same as another one are gone.

---

*Governed by RFC-v0.10-007. Every cell must be DONE or DEFERRED
(with rationale) before the v1.0.0 tag. OPEN cells block the release.*

*Amended 2026-09-24 (RFC-0.33-002's review): **IN PROGRESS is a transitional
state, not a third verdict.** A row may stand at `IN PROGRESS → <version>` while
the work is scheduled, and **must** have become DONE or DEFERRED before the
v1.0.0 tag — the rule above is unchanged, and an in-progress cell at the tag is a
blocked release. Only the literal blocking marker reddens Gate 5, which is why
the distinction is written here rather than left to the tool.*

*Rows checked against the tree in 0.57 (RFC-0.57-002). **DONE says that what the row names was built.** Where it exists only as host library code that no node
runs, the row says so.*

---

## Dimension 1 — Identity

| Item | RFC | Status |
|------|-----|--------|
| Identity statement adopted | RFC 061 §2 | **DONE** (v0.9.4) |
| Archetypes A1, A2, A3 defined | RFC 061 §3 | **DONE** (v0.9.4) |
| Non-goals explicitly listed | RFC 061 §3.4, §7 | **DONE** (v0.9.4) |
| Identity guide published (`docs/src/identity/`) | RFC-v0.10-006 | **DONE** (v0.9.4) |
| A second presentation modality, end to end — speech or braille output driven by the same Intent Stream as `proxy-text`, observed in a QEMU tier | RFC-0.33-002 D9; RFC-0.34-001 | **DONE** (shipped in **0.33.0**: braille **cells on a serial console**, asserted by content in `semantic-braille`; `test-all` run `20261012-221731`, the cut's own. **Driven on no braille device and read by no braille reader** — QEMU `virt` has none; see the accessibility section of `v1-limitations.md`) |
| An input path, decided — a recorded decision (an ADR) for how a person operating through a proxy reaches the system without bypassing capability policy; a decision, not necessarily an implementation | RFC-0.33-002 D9, §C; ADR-v0.5-005 | **IN PROGRESS** → v1.x |
| Accessibility limitations, written — the section of `v1-limitations.md` saying what a person needing speech, braille or a simplified presentation cannot do today, kept true at each cut | RFC-0.33-002 D6, D9 | **IN PROGRESS** → v1.x |

*The inclusion rows still open — an input path, and the limitations section — are marked `IN PROGRESS → v1.x`, not the blocking status (the first, a second presentation, is done): the gate counts the literal blocking marker only, and a row that is honest about future work must not redden a release that never claimed it (RFC-0.33-002 D9). The 1.x series begins at the v1.0 tag, and these are its criteria. The header above says every cell must be DONE or DEFERRED before that tag; whether an in-progress cell may reach it is not decided here.*

## Dimension 2 — Surface / ABI

| Item | RFC | Status |
|------|-----|--------|
| Stable surface enumerated (S1–S9) | RFC-v0.10-002 §2 | **DONE** (v0.9.4) |
| Stability tiers per item | RFC-v0.10-002 §3 | **DONE** (v0.9.4) |
| ABI check runs in CI | RFC-v0.10-002 §6 | **DONE** (v0.9.4) — a step of the `gates` job, and Gate 4 of the rehearsal |
| ABI snapshot committed (`tests/abi/snapshot.json`) | RFC-v0.10-002 | **DONE** (v0.9.4) |
| SDK_API_REV bound to surface | RFC v0.9-001 | **DONE** (v0.9.0) |

## Dimension 3 — Trust Spine

| Item | RFC | Status |
|------|-----|--------|
| HardwareTrustProvider interface | RFC v0.3-001 | **DONE** (v0.3.0) |
| Keyring and KeyEpoch model | RFC v0.3-002 | **DONE** (v0.3.0) |
| Anti-rollback metadata | RFC v0.3-003 | **DONE** (v0.3.0) |
| Attestation profile v2 | RFC v0.3-004 | **DONE** (v0.3.0) — the *profile* is implemented, and since **0.40.0** the record it produces no longer claims a verification that nobody made (**RFC-0.40-001**, closes **E-094**, limitations row 13): the three `*_verified` flags read **false**, the digests nothing computes are written as zero behind an availability byte the encoder zeroes rather than trusting the caller, and `attestd` holds a `CALL`-only capability to `measuredd`, so the measurement section is the chain's real head or says it is unavailable. **Not complete**: the boot slot, the boot id, the freshness status and the nonce are absent, and were signed as constants until 0.57 (**E-193**, closed by RFC-0.57-002 Amendment 5, `SCHEMA_VERSION` 5), the kernel's own image is unmeasured, nothing verifies a release, a rootfs or a policy bundle, and since 0.57 the chain no longer records that something did (**E-095**, closed by RFC-0.57-007), five more claims carry an availability byte and are written zero by the encoder (**E-101**, closed 2026-10-31 by RFC-0.41-003, `SCHEMA_VERSION` 4), and the signature is the development provider's keyed SHA-256 rather than a hardware root |
| Real Ed25519 signature backend | RFC-v0.11-002 | **DONE** (v0.11.0) |
| Bundle signing pipeline | RFC-v0.11-003 | **DONE** (v0.11.0; it signed an FNV checksum until 0.57, when RFC-0.57-010 made it SHA-256, E-185). No release has been signed with it |
| Key rotation and revocation records | RFC-v0.11-004 | **DONE** (v0.11.0) — library code on the host; no node uses it |
| Replay cache and attestation freshness | RFC-v0.11-005 | **DONE** (v0.11.0) — library code on the host; no node uses it, and the record `attestd` signs carries no nonce |

## Dimension 4 — Quality / Verification

| Item | RFC | Status |
|------|-----|--------|
| Host test suite (≥ 487 tests; 566 confirmed at v0.20.0) | — | **DONE** (v0.9.4) |
| Proptest harness (≥ 10 properties; 14 confirmed at v0.20.0) | RFC v0.6-001 | **DONE** (v0.6.0) |
| Verus formal proofs — capability, lease and boot-control, all `release_required=true`; **32 prover-verified items in the release-required targets**, machine-checked; callsite-audit Gate 11 blocking | RFC-v0.17-002…006, RFC-v0.18-001 | **DONE** (v0.18.1 proofs; v0.20.0 gate). *This row promised **20 obligations** from v0.18.1 until 0.50.0, and **20 matched none of the four figures `cargo xtask verus-count` reports** — release-required prover-verified **19**, all targets **26**, release-required named ids **12**, all targets **17**. The owner ruled **19** on 2026-11-27, the figure for the set this row describes: the prover's own `verification results:: N verified` units in the targets marked `release_required = true`. The word "obligations" is dropped with it — it named no measured quantity, which is how a figure matching nothing survived eight milestones. **32 since 0.57**, by the same definition: boot-control joined the set with 13 (RFC-0.57-006).* |
| Reproducible build gate (SHA-256 baseline, two-build mode) | RFC-v0.16-005 H-04 | **DONE** (v0.18.2) |
| Every byte decoder a host fuzz crate can reach is fuzzed | RFC v0.6-003, RFC-0.32-001 | **DONE** (0.32; corrected and re-run 2026-09-25) — six decoders, **all six fuzzed on CI for 301 s each in dispatch run `36064695680`** (2026-09-25, at the tip that deleted `fjell-dtb-derive`): `semantic_record_parse` 149,369,918 runs, `revocation_record_parse` 202,879,453, `audit_record_parse` 293,020,079, `cap_manifest_parse` 9,968,854, `dtb_validate` 17,537,434, `semantic_envelope_wire_decode` 98,808,034 — each read from its own job log, not from the run's conclusion. Decoders a host fuzz crate cannot reach are named in E-043's closure, not counted. *(This row said "six … run `34976532420`", and was wrong: that run fuzzed a different six, and there were seven decoders from RFC-0.32-002 until RFC-0.33-005 deleted `fjell-dtb-derive`; the run cited before this one, `35089305545`, was the 0.32.0 cut's, when `dtb_validate` had not yet been changed by RFC-0.33-005.)* *(This row read "Fuzz targets (≥ 4)" until 2026-09-15. Eight target files satisfied it while five had never compiled and one fuzzed anything; a count of targets was the defect.)* |
| Unsafe-audit gate, zero gaps | RFC v0.6-004, RFC 060 | **DONE** (v0.8.24) |
| QEMU smoke tier: a whole boot, to the end of M8 | — | **DONE** (v0.8.0; corrected in 0.57) — one tier, `m8`. It requires, in this order, the measurement chain read back, the attestation record checked, and `TEST:M8:PASS`, which `init` prints. *This row asked for four profiles or more until 0.57. There were four, and three of them passed when a service that did nothing exited (E-198). They are removed, and the row now asks for what the tier shows, not for a number* |
| QEMU negative tier (≥ 9 categories, fail-closed) | RFC-v0.7.1-002 | **DONE** (v0.20.0 — real from v0.19.0; fail-closed gate v0.20.0) |
| Reproducible-build gate | RFC-v0.10-003 | **DONE** (v0.9.4) |
| ABI snapshot gate | RFC-v0.10-002 | **DONE** (v0.9.4) |
| Benchmark baseline + regression check | RFC-v0.10-004 | **DONE** (v0.10.0) — a command, `cargo xtask bench --check`. The RFC made it a tier of `test-all`; no tier, workflow or rehearsal gate runs it. **Until 0.57 it compared nothing** (E-195); it now fails if it did not |
| MMIO ordering audit | RFC-v0.12-004 | **DONE** (v0.12.0) |

## Dimension 5 — Operability

| Item | RFC | Status |
|------|-----|--------|
| Reference QEMU fleet demo | RFC-v0.10-005 | **DEFERRED** (this row said DONE from v1.0.0 until 0.57). The demo could not pass: nothing printed its markers, and its nodes could not reach each other. RFC-0.57-009 removed it. A demo returns when nodes can reach each other, step 5 of the forward plan in `ROADMAP.md` |
| Trust Report (six sections) | RFC 061 §6 | **DONE** (v0.9.4) |
| Fleet partition reconciliation | RFC-v0.13-002 | **DONE** (v0.13.0) — library code on the host; no node uses it |
| Key compromise recovery playbook | RFC-v0.13-003 | **DONE** (v0.13.0) — library code on the host; there is no playbook page and no command an operator can run (E-179) |
| Bulk re-attestation workflow | RFC-v0.13-004 | **DEFERRED** (this row said DONE from v0.13.0 until 0.57). Only the record type `ReattestManifest` exists. The operator command that the RFC names was never built. It needs nodes that can be reached, step 5 of the forward plan in `ROADMAP.md` |
| Staged rollout failure handling | RFC-v0.13-004 | **DONE** (v0.13.0) — library code on the host; no node uses it |
| Disaster recovery patterns | RFC-v0.13-005 | **DONE** (v0.13.0) — library code on the host; no operator procedure exists (E-179) |

## Dimension 6 — Reach / Deployment

| Item | RFC | Status |
|------|-----|--------|
| QEMU `virt` profile supported | — | **DONE** (v0.1.0) |
| DTB and boot handoff validation | RFC-v0.12-003 | **DONE** (v0.12.0) — at boot the kernel checks the tree's *header* only. The full validator is host library code: Gate 1 runs it on QEMU's tree, and no node does |
| First real RISC-V board profile | RFC-v0.12-002 | **DONE** (v0.12.0) — provisional: it was never booted on the board (E-004) |
| Field operations deployment guide | RFC-v0.12-005 | **DONE** (v0.12.0) |
| ARM64 second-platform | RFC 061 §P1 | **DEFERRED** — post-v1.0 (RFC 061 §5 P1) |

## Dimension 7 — Ecosystem / SDK

| Item | RFC | Status |
|------|-----|--------|
| `fjell-sdk` exists as the surface for service authors | RFC v0.9-001 | **DONE** (v0.9.0) — used from this repository; it is not on crates.io |
| CapManifest format | RFC v0.9-002 | **DONE** (v0.9.0) |
| Bundle format | RFC v0.9-004 | **DONE** (v0.9.0) |
| Dev-harness | RFC v0.9-005 | **DEFERRED** (this row said DONE from v0.9.0 until 0.57). It started QEMU for one service, but no step ever put that service in the image. RFC-0.57-009 removed it. `cargo xtask dev run` boots the whole node |
| Typed catalog structs + cookbook | RFC-v0.14-003 | **DONE** (v0.14.0) |
| First external service (reference) | RFC-v0.14-002 | **DONE** (v0.14.0) |
| Bundle publishing flow + registry | RFC-v0.14-004 | **DEFERRED** (this row said DONE from v0.14.0 until 0.57). Nothing builds a bundle, and `install` installed nothing. RFC-0.57-009 and RFC-0.57-010 removed both commands. A registry returns with the update path, step 4 of the forward plan in `ROADMAP.md` |
| Developer mode tooling | RFC-v0.14-005 | **DONE** (v0.14.0) |

## Dimension 8 — Governance and Process

| Item | RFC | Status |
|------|-----|--------|
| RFC lifecycle policy | RFC 000 | **DONE** (v0.1.0) |
| Unsafe charter | RFC v0.6-004 | **DONE** (v0.6.0) |
| Threat model finalized | RFC-v0.15-002 | **DONE** (v0.15.0) |
| Release checklist | RFC-v0.15-003 | **DONE** (v0.15.0) |
| Security advisory process | RFC-v0.15-003 | **DONE** (v0.15.0) |
| Operator recovery guide | RFC-v0.15-004 | **DONE** (v0.15.0) — cut back in 0.57 to the one failure it can help with (E-179) |
| v1.0 non-goals locked | RFC-v0.15-005 | **DONE** (v0.15.0) |
| LTS branch policy | — | **DEFERRED** — post-v1.0 |
| Contributor governance | — | **DEFERRED** — post-v1.0 |

---

## Summary at 0.56.0

| Status | Count |
|--------|-------|
| DONE | 52 |
| IN PROGRESS | 2 |
| DEFERRED | 7 |
| OPEN | 0 |

*Zero OPEN cells. Two IN PROGRESS rows — RFC-0.33-002 D9's remaining inclusion rows,
an input path decided and the limitations section kept true — both `→ v1.x`.*

> **Changed 2026-12-29 and 2026-12-30, between releases.** Four rows moved from DONE to DEFERRED: the fleet demo (E-184), the
> dev-harness, the registry, and bulk re-attestation. This table counts **DONE 52 / IN PROGRESS 2 / DEFERRED 7 / OPEN 0**. The 0.56.0 record says 56 and 3, and is not changed.
>
> **Corrected 2026-10-13, at 0.34's scoping.** This summary disagreed with its own
> rows in three ways: it was headed *"at v0.9.4"*, it said **DONE 42** where
> `readiness-check` counts **56**, and its prose said **three** IN PROGRESS items
> where the table said **0** and the rows number **2**. Gate 5 passed throughout,
> because it looks only for `**OPEN**` cells and never compares what this document
> *claims* with what it *contains* — the E-014 class, in the document that is the
> v1.0 readiness gate. The figures above are `readiness-check`'s. **Nothing yet
> checks that they stay its.**
>
> **Amended 2026-10-14, at the 0.34.0 tag.** The sentence above ended *"which is
> why 0.34 carries a line for it"*. **0.34 did not**: when the owner scoped 0.34
> on 2026-10-13 they left that check out, and 0.34.0 shipped without it. It is
> unscheduled, not tracked. Re-taken at this tag, `readiness-check` still counts
> **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0** — unchanged by 0.34.0, whose
> two RFCs touch no cell of this matrix — so only the heading and this clause
> moved. A note that corrects a stale claim is not exempt from going stale
> itself.
>
> **Carried by RFC-0.35-003, 2026-10-14 (closes E-071).** `readiness-summary`,
> Gate 12's 20th subcheck, now compares this table's four counts and this
> paragraph's own prose against what counting every `|`-prefixed row in the
> matrix actually produces, and the heading above against the workspace
> version — failing on the 2026-10-12 disagreement this note describes,
> reconstructed as a fixture, before passing on the tree at this tip. The
> figures above are still `readiness-check`'s; something now checks that
> they stay its.
>
> **Re-taken 2026-10-15, at the 0.35.0 cut.** `readiness-summary` fired
> immediately on the version bump, as designed (release-handoff.md trap 8):
> the heading still said `0.34.0` against a `0.35.0` workspace. `readiness-check`
> still counts **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0** — unchanged
> by 0.35.0, whose four RFCs (capability-topology wiring and the format census)
> touch no cell of this matrix — so only the heading and this clause moved.
>
> **Re-taken 2026-10-17, at the 0.36.0 cut.** `readiness-summary` fired
> immediately on the version bump, as designed: the heading still said
> `0.35.0` against a `0.36.0` workspace. `readiness-check` still counts
> **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0** — unchanged by 0.36.0,
> whose two RFCs (a diagnostic bundle's honesty, a benchmark flag's exit
> code) touch no cell of this matrix — so only the heading and this clause
> moved.
>
> **Re-taken 2026-10-19, at the 0.37.0 cut.** `readiness-summary` fired
> immediately on the version bump, as designed: the heading still said
> `0.36.0` against a `0.37.0` workspace. `readiness-check` still counts
> **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0** — unchanged by 0.37.0,
> whose two RFCs (a service that had never been built into the image now
> runs and is asked a question; exit criterion 2's "0 warning lines" can no
> longer be bought with a crate-level `allow`) touch no cell of this matrix
> — so only the heading and this clause moved.
>
> **Re-taken 2026-10-24, at the 0.38.0 cut.** `readiness-summary` fired
> immediately on the version bump, as designed: the heading still said
> `0.37.0` against a `0.38.0` workspace. `readiness-check` still counts
> **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0** — unchanged by 0.38.0,
> whose four RFCs (the measurement chain records the image set that booted,
> a lease binding's authority check and set-once rule, a non-blocking receive
> that no longer strands its sender) touch no cell of this matrix — so only
> the heading and this clause moved.
>
> **Re-taken 2026-10-28, at the 0.39.0 cut.** `readiness-summary` fired
> immediately on the version bump, as designed: the heading still said
> `0.38.0` against a `0.39.0` workspace. `readiness-check` still counts
> **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0** — unchanged by 0.39.0,
> whose four RFCs (the chain records who actually said it, the head is
> readable and says how much of it is real, a live page that read as zeros,
> a revoked frame that stays reachable) touch no cell of this matrix — so
> only the heading and this clause moved.

> **Re-taken 2026-10-29, at the 0.40.0 cut.** `readiness-summary` fired
> immediately on the version bump, as designed: the heading still said
> `0.39.0` against a `0.40.0` workspace. `readiness-check` still counts
> **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0** — unchanged by 0.40.0,
> whose three RFCs (the attestation record stops asserting what never
> happened, a revocation is audited under a code the decoder knows, the
> allocator's tests get a home a gate can run) touch no cell of this matrix
> — so only the heading and this clause moved.

> **Re-taken 2026-11-07, at the 0.41.0 cut.** The heading was re-taken in the
> version-bump commit itself, so `readiness-summary` was not seen red.
> `readiness-check` still counts **DONE 56 / IN PROGRESS 2 / DEFERRED 3 /
> OPEN 0** — unchanged by 0.41.0, whose six RFCs (the audit trail reaches
> someone, no service receives on a shared endpoint object, the attestation
> record's placeholders stop reading as state, frame reservation is
> all-or-nothing, a gate catches prose that still asserts a closed erratum, the
> intermittent boot fault gets a cause) change the *wording* of rows — the
> attestation row was rewritten at E-101's closure — and no cell's *status* —
> so only the heading and this clause moved.

> **Re-taken 2026-11-11, at the 0.42.0 cut.** The heading was left to fire
> rather than pre-empted: `readiness-summary` was seen red on the version
> bump — *heading says "Summary at 0.41.0"; the workspace version is 0.42.0*
> — which is the subcheck doing its job and is recorded here instead of a
> clean transcript that proves nothing. `readiness-check` still counts
> **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0** — unchanged by 0.42.0,
> whose four lines (a capability is bound to a lease only with a right no
> blanket grant carries, user space can read a clock while the timer stays
> dormant, the store is written to the sector it was told, the prover pin
> catches up to upstream) touch no cell of this matrix. Checked rather than
> assumed that the *wording* also stands: no row in the matrix mentions a
> clock, a duration, lease binding or the store, so unlike 0.41.0 there was
> no row to rewrite — so only the heading and this clause moved.

> **Re-taken 2026-11-13, at the 0.43.0 cut.** The heading was moved in the
> version-bump commit, so `readiness-summary` was not seen red this time — the
> opposite choice from 0.42.0, and worth noting only because the subcheck's
> firing is itself the evidence that it works, which 0.42.0's record carries.
> `readiness-check` still counts **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0**
> — unchanged by 0.43.0, whose four lines (the solver pin enforced in every mode
> with a candidate mode for the re-run it governs, every `CapHandle` declaration
> visible to the instrument that checks it, `driver-virtio-net` reduced to a stub
> that says only what it does, and the milestone's RFC move performed by one
> command) touch no cell of this matrix. **Checked rather than assumed that the
> wording also stands:** the Verus row claims *"20 obligations machine-checked;
> callsite-audit Gate 11 blocking"*, and 0.43-001 changed how the toolchain pin is
> *enforced* rather than the obligations or the gate, so the row is still exact. No
> other row mentions a solver, a declaration or a driver — so only the heading and
> this clause moved.

> **Re-taken 2026-11-15, at the 0.44.0 cut.** The heading moved in the
> version-bump commit again, so `readiness-summary` was not seen red — this cut's
> evidence that the subcheck works is instead that `release-rehearsal` read it
> green with the heading and the workspace version both at 0.44.0.
> `readiness-check` counts **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0**,
> exit 0 — unchanged by 0.44.0, whose line and five small items (the attestation
> record made askable and its two hollow chunked exports deleted, the
> threat-model gate built after a year of being asserted, the Clock gate's rights
> check demonstrated, two pointers at unwritten documents corrected,
> `doc-counts`' rule implemented once instead of twice, and the `remote-diag`
> bundle's digest judged) touch no cell of this matrix.
>
> **Checked rather than assumed that the wording also stands**, on the two rows
> 0.44 could have moved. *Attestation profile v2* says the record's uncomputable
> digests "are written as zero behind an availability byte the encoder zeroes"
> and that `attestd` holds a `CALL`-only capability to `measuredd`. 0.44 adds a
> second `CALL` edge in the same direction — `diagnosticsd` to `attestd` — and
> turns `attestd`'s *last verified record's* digest into an `Option<Digest32>`
> ([`crates/services/fjell-attestd/src/main.rs:374`](https://github.com/nabbisen/fjell-os/blob/main/crates/services/fjell-attestd/src/main.rs)),
> which is not one of the record's claim fields, so neither clause moves. *Threat
> model finalized* stands too, and it is the row worth a sentence: 0.44's new gate
> found **T23 citing no RFC, its own `Defence` line reading `None.`**, and this
> project's in-scope heading now promises *mitigating* rather than *having
> mitigated*. A model is finalized when its enumeration is settled; a threat
> without a defence is a gap in mitigation, not an unfinished model.
>
> **The finding this re-reading produced is about the matrix itself:** the word
> *mitigate* appears **nowhere** in this document. **No row requires a defence
> for every in-scope threat**, so an unmitigated entry touches no cell and v1.0
> is not, as written, blocked by one. Making it a requirement would need a **new
> row**, not a status change — which is the owner's decision and is left open
> here rather than taken. It is recorded because a gate document that quietly
> does not require what its readers assume is the **E-014** class, and the
> response to that is to say so.
>
> **Re-taken 2026-11-18, at the 0.45.0 cut.** The heading moved in the version-bump
> commit, so `readiness-summary` was not seen red; the evidence that the subcheck
> works is `release-rehearsal` reading it green with the heading and the workspace
> version both at 0.45.0. `readiness-check` counts **DONE 56 / IN PROGRESS 2 /
> DEFERRED 3 / OPEN 0**, exit 0 — **unchanged by 0.45.0**, and the reason is worth
> stating rather than implying: 0.45's three lines are a kernel primitive made to
> run (`sys_cap_install`, **E-123**), an instrument that compares an RFC's
> `Implemented` claim against whether its mechanism runs (`rfc-evidence`), and a
> test environment that presents a NIC with a driver that reports only what it
> read (**E-122**, **E-118**). **No cell of this matrix is about runtime capability
> delivery, about an instrument, or about a test NIC**, so none moves.
>
> **The one row worth checking rather than assuming** is *Verus formal proofs —
> capability + lease … 20 obligations machine-checked; callsite-audit Gate 11
> blocking*, because 0.45-002 adds a pure decision function to `fjell-cap`
> (`install::check_install`). It stands: Verus here verifies **standalone model
> specifications** under `verification/verus/{capability,lease,boot-control}`, not
> the Rust sources, so a new Rust function adds no obligation — the count is still
> 20, and Gate 11 judges its call sites, which the rehearsal read green.
>
> **No finding about the matrix itself this time.** The `mitigate` observation
> recorded in the 0.44.0 clause above is unchanged and still the owner's to decide.
>
> **Re-taken 2026-11-21, at the 0.46.0 cut.** The heading moved in the version-bump commit, so
> `readiness-summary` was never red; the evidence the subcheck works is `release-rehearsal` reading it
> green with the heading and the workspace version both at 0.46.0. `readiness-check` counts
> **DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0**, exit 0 — **unchanged by 0.46.0**, and the reason
> is worth stating: 0.46's three lines are all **kernel authority** — a lease revoked only by its
> owner, lease slots recycled with a per-owner quota, and an installer that derives a capability it
> holds instead of fabricating one from an integer. **No cell of this matrix is about who may revoke a
> lease, about lease-table capacity, or about how the broker comes by what it delegates**, so none
> moves.
>
> **Re-taken 2026-11-23, at the 0.47.0 cut.** The heading moved in the version-bump commit, so
> `readiness-summary` was never red. `readiness-check` counts **DONE 56 / IN PROGRESS 2 / DEFERRED 3 /
> OPEN 0**, exit 0 — **unchanged by 0.47.0**, and the reason is the same shape as 0.46's: both of 0.47's
> lines are about **what the project's own statements are worth**, not about a capability the matrix
> tracks. 0.47-001 routes every authority decision through one funnel that already existed and had
> stopped being sole; 0.47-002 writes down the governance rule the register's every disposition applies.
> **No cell of this matrix asserts that `require_cap` is the only authority path, or that the lifecycle
> policy defines its own vocabulary** — which is itself the observation worth recording, because both
> were true of the project and neither was visible here.
>
> **The obligation row, measured rather than assumed, for the third cut running.** `cargo xtask
> verus-count` (0.47 small item D) now states the candidates with their definitions:
> **release-required prover-verified items 19** (capability 8 + lease 11), **all targets 26**
> (+ boot-control 7), **release-required named ids 12**, **all targets named ids 17**. The row promises
> **20**, which matches none of the four. The figure is **unchanged by this cut** and is **left as the
> owner's** — which number that row should promise, and under which definition, is a judgement about
> what the row means, not a measurement. `verus-count` gates nothing by design, so nothing is red while
> it stands.
>
> **Re-taken 2026-11-25, at the 0.48.0 cut.** The heading moved in the version-bump commit, so
> `readiness-summary` was never red. `readiness-check` counts **DONE 56 / IN PROGRESS 2 / DEFERRED 3 /
> OPEN 0**, exit 0 — **unchanged by 0.48.0**, and for once the reason is not that the milestone missed
> the matrix: 0.48 **closed the defect row 12 recorded**, and row 12 is a limitation, not a readiness
> cell. Boot capabilities are now bound to a lease their spawner owns, so authority can be withdrawn
> from a task without ending it; no cell of this matrix asserted that it could not.
>
> **The obligation row, for the fourth cut running, and this time it is the only thing in the matrix
> that is false.** `cargo xtask verus-count` states the candidates with their definitions:
> **release-required prover-verified items 19** (capability 8 + lease 11), **all targets 26**
> (+ boot-control 7), **release-required named ids 12**, **all targets named ids 17**. The row promises
> **20**, which matches none of the four, and `verus-count` gates nothing by design so nothing is red
> while it stands.
>
> **The architect's recommendation, recorded because it was asked for and is not a ruling: 19**, read
> as *"prover-verified items in release-required targets"*, derived rather than written. The other
> three mislead — **26** counts `boot-control`, which is `release_required = false`, so it flatters;
> and **12** and **17** count labels the project chose to write, not what the prover verified, which is
> why `capability` would report **0 named ids against 8 verified items**. **The number remains the
> owner's**, because which of the four the row should promise is a judgement about what the row means.
> **Noted plainly: a cell asserting a figure nothing can produce is what exit criterion 8 exists to
> catch**, and it has now survived four cuts because the fix is a ruling and not an edit.
>
> **The row worth checking rather than assuming** is again *Verus formal proofs — capability + lease …
> 20 obligations machine-checked; callsite-audit Gate 11 blocking*, because 0.46-001 **extended the
> lease model** rather than leaving it alone: it added a `recycle` transition and the obligation the
> epoch cannot carry (`LEASE-VERUS-008`/`-009`). **The row's wording survives; its number is stale,
> and I am not replacing one guess with another.** Measured at this tree: the rehearsal reads every
> release-required target `MACHINE-CHECKED-PASS`, `capability` at **8 verified, 0 errors** and
> `lease` at **11 verified, 0 errors** — 11 against **5** before. **The row says 20, and that agrees
> with neither live measure:** the prover's release-required total is **19**, and the named
> obligation ids number **17** (12 `LEASE-VERUS-*`, 5 `BCB-VERUS-*`; `capability`'s carry no ids in
> that form). So "20" is a hand-maintained figure matching nothing countable — the matrix's last
> such count, and the same shape as the tier count that nearly shipped wrong on the crates.io page
> at 0.45.0. **Recorded, not silently corrected:** which number that row should promise — prover
> totals, named ids, or release-required only — is a judgement about what the row *means*, and it is
> the owner's to take. I counted rather than guessed, having nearly written "more than 20" first.
>
> **Re-taken 2026-11-27, at the 0.50.0 cut — and the one figure in this matrix that
> matched nothing is settled.** `readiness-check` still counts **DONE 56 / IN PROGRESS 2 /
> DEFERRED 3 / OPEN 0**, run rather than copied; 0.50's four RFCs touch no cell, so the
> counts move not at all. What moved is the **Verus row**, which had promised *"20
> obligations machine-checked"* since v0.18.1 — **a figure matching none of the four
> `cargo xtask verus-count` reports**: release-required prover-verified **19**, all targets
> **26**, release-required named ids **12**, all targets **17**. The architect recommended
> **19** at 0.43 and carried it unresolved for **eight milestones**; the owner ruled **19**
> on 2026-11-27 and the row now names the set it counts. *The word "obligations" went with
> it: it named no measured quantity, which is how a figure matching nothing survived eight
> milestones inside the v1.0 readiness gate while `readiness-summary` passed — that subcheck
> compares this table's counts with its rows, and never a row's prose with the tool that owns
> it. Still the E-014 class, one cell further in.*
>
> **Re-taken 2026-11-30, at the 0.51.0 cut.** `readiness-check` still counts **DONE 56 / IN PROGRESS 2 /
> DEFERRED 3 / OPEN 0**, run rather than copied; 0.51's four RFCs touch no cell, so only the heading and
> this clause moved. The **Verus row is unchanged at 19** — settled by the owner at the 0.50.0 cut after
> eight milestones, and this is the first cut since where it needed no argument. *What did move is
> elsewhere and is recorded there: accepted limitations fall **7 → 5**, the first fall since they rose
> 5 → 7 at 0.49. **E-138 is CLOSED** by this milestone, and **E-134 is CLOSED** — its work landed at
> 0.50 and its register status followed four days later, which is **E-142, itself CLOSED at this cut**
> with `v1-limitations.md` row 29 rewritten to what the closure left. The lesson worth keeping in *this*
> document: `readiness-summary` compares this table's counts with its own rows, so a sibling list going
> stale is **not a question it asks** — and saying which questions a check does not ask is the habit
> E-142 exists to reinforce.*
>
> **Re-taken 2026-12-01, at the 0.52.0 cut.** `readiness-check` still counts **DONE 56 / IN PROGRESS 2 /
> DEFERRED 3 / OPEN 0**, run rather than copied, and the **Verus row is unchanged at 19** for a second
> cut. **0.52 has no RFC at all** — `cargo xtask rfc promote 0.52.0` refuses because `rfcs/accepted/`
> names no 0.52 milestone, the work having produced dated appends to a settled RFC instead — so there is
> not even an RFC to check against this matrix, and only the heading and this clause moved. *What moved
> is elsewhere: accepted limitations fall **7 → 5** again, by **E-144** and **E-146** both being closed
> through removing the thing they described rather than through argument. The lesson worth keeping in
> *this* document is the one the cut found in its own neighbour: the dev team's review request named
> **two** of my documents as stale when **four** were — E-146 and `v1-limitations.md` row 33 had gone
> stale in the same commit that fixed them — which is the sweep-all-instances error, and the reason this
> clause states the count it re-ran rather than the count it remembered.*
>
> **Re-taken 2026-12-02, at the 0.53.0 cut.** `readiness-check` still counts **DONE 56 / IN PROGRESS 2 /
> DEFERRED 3 / OPEN 0**, run rather than copied, and the **Verus row is unchanged at 19** for a third cut —
> `verus-count` re-run, not remembered: release-required prover-verified **19**, all targets **26**. **0.53
> has no RFC either**, and `cargo xtask rfc promote 0.53.0` refuses in the same words 0.52's did. Two
> consecutive RFC-less milestones is a governance fact worth stating rather than a coincidence worth
> repeating twice: the work is now scoped in handoff documents the repository does not carry, so this
> matrix has nothing of 0.53's to check itself against, and again only the heading and this clause moved.
> *What moved is elsewhere, and it moved the other way: accepted limitations **rise 5 → 7**, the first rise
> since 0.49, because this cut accepted **two**: **E-149**, `init` formats the store on every boot without
> first reading it, so a damaged store is overwritten before the recovery code 0.53 added can examine it;
> and **E-150**, found at this cut while confirming E-149, where the boot's block-I/O smoke test writes a
> ramp pattern to **the log's own first sector** — harmless only because E-149 erases it, and **fatal the
> moment E-149 is fixed alone**. Both were accepted rather than argued closed. The lesson worth keeping in this document: **a matrix whose
> counts do not move is not evidence that nothing was learned.** 0.53's most consequential finding —
> **E-148**, three documents describing a store format that existed in none of them — touches no cell here,
> and a reader who tracked only these four numbers across this cut would see a milestone in which nothing
> happened.*
>
> **Re-taken 2026-12-04, at the 0.54.0 cut.** `readiness-check` counts **DONE 56 / IN PROGRESS 2 /
> DEFERRED 3 / OPEN 0** for a fourth consecutive cut, run rather than copied, and `verus-count` is
> **unchanged at 19** release-required prover-verified items (26 across all targets) for a fourth. **0.54
> does have an RFC** — the first since 0.51 — so unlike the previous two cuts this matrix had something
> of the milestone's to check itself against, and it still did not move: RFC-0.54-001 is a boot path, a
> recovery policy and three test tiers, and no cell here asks about any of them.
> *What moved is elsewhere: accepted limitations fall **8 → 6** and the register's one OPEN entry is
> closed (**E-149**, **E-150**, **E-153**), with **E-154** filed and closed at the cut itself.*
> **The lesson worth keeping in this document is about this document's own test rows.** Line 65 reads
> *"QEMU negative tier (≥ 9 categories, fail-closed, 27 real markers) — **DONE**"*, and it has read DONE
> since v0.20.0. For that entire time the `store` tier was `release_gated = false` with every one of its
> markers unemitted — **a tier that could not fail, sitting inside a row that counts categories and
> markers and never asks whether a gate can go red.** This milestone's substance is exactly that
> conversion: 40 tiers, **0 NOT-GATED**, for the first time. The matrix recorded none of it, because a
> threshold met is not the same question as a claim that can be falsified, and only the first is counted
> here.
>
> **Re-taken 2026-12-07, at the 0.55.0 cut.** `readiness-check` counts **DONE 56 / IN PROGRESS 2 /
> DEFERRED 3 / OPEN 0** for a fifth consecutive cut, run rather than copied, and `verus-count` is
> **unchanged at 19** release-required prover-verified items (26 across all targets, 12 / 17 named ids)
> for a fifth. **0.55 has four RFCs** (RFC-0.55-001, -002, -004, -005), and the matrix still did not
> move. One row names the milestone's subject: the Verus row (line 60) counts the `boot-control` proofs
> among the 26, as a pilot with `release_required = false`. RFC-0.55-001 makes the boot read a
> boot-control block through `decode` before it writes one, which adds no proof and removes none, so
> the figure in that row is the same figure it was. *Whether a row should now say that the verified
> function runs on a disk is a reading of the row's wording, not a count, and is the architect's.*
>
> **Re-taken 2026-12-26, at the 0.56.0 cut.** `readiness-check` counts **DONE 56 / IN PROGRESS 2 /
> DEFERRED 3 / OPEN 0** for a sixth consecutive cut, run rather than copied, and `verus-count` is
> **unchanged at 19** release-required prover-verified items (26 across all targets, 12 / 17 named ids)
> for a sixth. **0.56 moves eight RFCs to `done/`** (RFC-0.55-003, RFC-0.56-001 to -006, RFC-0.57-003),
> and the matrix did not move: none of them adds or removes a proof, and the figure in the Verus row
> (line 60) is the figure it was. This clause reads no row's wording against the milestone; that
> reading, as at 0.55.0, is the architect's.


*Corrected 2026-09-24: this line read "v1.0.0 released. Zero OPEN cells. Zero IN
PROGRESS items." **There is no v1.0.0 tag** — 96 tags exist, the most recent
`0.32.0` — and the owner's direction of 2026-07-30 is that v1.0 is explicitly not
in view. The sentence stated a release that has not happened, in the document that
defines what the release requires, and nothing read it. Found at RFC-0.33-002's
review, having predated that line.*

---

*CI gate: `cargo xtask readiness-check` counts OPEN cells and fails
if any are present. Maintained by [`tools/fjell-readiness-check/`](https://github.com/nabbisen/fjell-os/blob/main/tools/fjell-readiness-check)
(RFC-v0.10-007 §4).*
