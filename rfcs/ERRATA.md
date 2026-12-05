# RFC Errata Register

This file records every case where an RFC's normative text claims more
than the merged implementation delivered. Established by RFC-v0.16-004
in response to architect review RB-05.

Each entry names the RFC, the over-claim, what actually shipped, the
resolution status, and the tracking RFC that closes it.

Status legend: **OPEN** (drift live) · **CLOSED** (reconciled) ·
**ACCEPTED** (drift is a documented, deliberate v1.0 limitation).

**What files an entry, and what it does to the RFC it names** — the procedure for
[the drift and errata rule](./done/000-rfc-lifecycle-policy.md#the-drift-and-errata-rule),
which RFC 000 states normatively (and `rfc-policy` holds there): an RFC whose normative text claims more than
the merged code satisfies is marked **Implemented-with-Errata** instead of Implemented, and an entry is filed
here naming the RFC, the claim, what shipped, and the tracking RFC. **An RFC found to over-claim after it was
marked Implemented is re-marked in the same change that files the entry.** The mark is permanent: it records
the RFC when it shipped, and this file's Summary table — not the RFC's status — is where a disposition lives.

**The `- **RFC:**` field.** An entry says which RFC's normative text over-claims with a line
`- **RFC:** <RFC id>`, or `- **RFC:** none` when the drift is not an RFC's text (an instrument, a document, a
count); **either value may be followed by a reason** — `none — an instrument` reads as well as
`RFC-0.41-002 — its R5 is the claim`, and the check takes the first token of both. It is **required of
entries from E-130 on**, the live entries carry it (backfilled 2026-11-23), and the closed entries are
not rewritten. `rfc-policy` fails an `OPEN` or `ACCEPTED` entry whose field names an RFC still marked
plain Implemented.

**Where an erratum's status lives — one place, stated here because it was ambiguous and four
entries disagreed with themselves (E-114).** The **Summary table at the foot of this file is the
single live status**, and it is what every instrument reads: `errata-tracking`,
`errata-limitations` and `closed-erratum-prose` all consume it through one shared parser.

An entry **body** therefore records **events, not state**:

- `- **Status:** …` is the disposition **as of filing** — a dated fact that does not change.
- `- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-…**` records a later change, with the
  superseded word struck through so the original is still legible.

So a body saying `**Status:** **ACCEPTED**` under an entry the table calls CLOSED is **not a
contradiction** — it is what was true when the entry was filed, and the `Resolution:` bullet says
what happened next. **What would be a defect is a closed entry with no `Resolution:` bullet at
all**, because then the body records no event explaining the table. Four entries were in that
state on 2026-11-11 (E-091, E-098, E-105, E-106) and were repaired.

*Written 2026-11-12. An earlier architect proposal would have added a 22nd `consistency-check`
subcheck to reconcile the two copies; it was withdrawn, because adding a mechanism to police a
fact written twice is what **E-030** and **E-037** exist to warn against — the toolchain action
takes no version input precisely so there is no second place. Naming which of the two is state and
which is history removes the disagreement instead of detecting it, and needs no new gate.*

---

## E-001 — RFC-v0.11-002 §4: Ed25519 test vectors

- **Claim:** all RFC 8032 §7.1 TV1 tests pass.
- **Shipped (v0.11–v0.15):** two tests removed; seed→pubkey and sign
  paths unverified due to a corrupted test-vector seed constant.
- **Resolution:** **CLOSED** by RFC-v0.16-001. Seed corrected;
  both tests restored and passing; cross-verified against OpenSSL and
  libsodium. Root cause was a transcription error, not a crypto defect.

## E-002 — RFC-v0.11-003 §5: key encryption at rest

- **Claim:** signing keys encrypted at rest with an Argon2id-derived key.
- **Shipped:** keys written as plaintext with magic `FJKY`.
- **Resolution:** **CLOSED** by RFC-v0.16-006 — Argon2id encryption
  implemented; plaintext path retained only behind an explicit
  `--insecure-plaintext` flag for CI fixtures.

## E-003 — RFC-v0.11-004 §3: revocation record wire length

- **Claim:** `WIRE_LEN` = 106 bytes.
- **Shipped:** actual layout is 116 bytes (4+2+16+4+2+8+16+64).
- **Resolution:** **CLOSED** in v0.15.x — constant corrected to 116;
  RFC text updated. No external consumer existed at correction time.

## E-004 — RFC-v0.12-002: real-board target selection

- **Claim:** StarFive VisionFive 2 selected as a validated "Path A"
  real-world deployment target.
- **Shipped:** board profile, DTB validator, MMIO audit, deployment
  guide — but no hardware was booted.
- **RFC:** RFC-v0.12-002 -- re-marked `Implemented-with-Errata` 2026-11-23 by the architect, per the restored rule.
- **Resolution:** **ACCEPTED** as a v1.0 limitation per RFC-v0.16-005.
  v1.0 scope is narrowed to "QEMU `virt` supported profile; VisionFive 2
  profile is provisional and unvalidated on silicon." Hardware bring-up
  tracked for v1.1.

## E-005 — RFC-v0.13-005 §6: disaster-recovery drill attestation

- **Claim:** recovery procedures rehearsed; drill attestation committed.
- **Shipped:** recovery guide written; no drill run; no attestation.
- **Resolution:** **CLOSED** by RFC-v0.16-003 — a QEMU recovery drill
  is executed and its attestation committed under
  `docs/src/operations/recovery-drills/`.

## E-006 — RFC-v0.14-002 §5: catalog intent tags

- **Claim:** `cap-manifest.toml` intent tags 0x0501–0x0503 exist in the
  catalog.
- **Shipped:** the tags were referenced before the catalog generation
  step was run for them.
- **Resolution:** **CLOSED** by RFC-v0.16-007 — the runtime SDK trial
  regenerates the catalog and confirms the tags resolve.

## E-007 — RFC-v0.15-002 §5.8: threat-model adversarial review

- **Claim:** threat model passed an adversarial review.
- **Shipped:** threat model written; no adversarial review recorded.
- **Resolution:** **CLOSED** by RFC-v0.16-005 — a recorded adversarial
  review pass is committed; findings folded into the threat model.

## E-008 — RFC-v0.15-004 §3: recovery guide follow-test

- **Claim:** recovery guide validated by a non-author follow-test.
- **Shipped:** guide written; no follow-test.
- **Resolution:** **CLOSED** by RFC-v0.16-003 (same drill as E-005).

## E-009 — RFC-v0.15-005 §3: non-goals adversarial review

- **Claim:** non-goals list passed an adversarial review.
- **Shipped:** list written; no review recorded.
- **Resolution:** **CLOSED** by RFC-v0.16-005 — review recorded together
  with the threat-model review.


## E-010 — RFC 034 / RFC 042: IPC payload word delivery

- **Claim:** `sys_ipc_call_words` transfers w0..w2 to the receiver's trap
  frame, accessible via `sys_ipc_recv_msg` as `(label, w0, w1, w2, ...)`.
- **Shipped (v0.1–v0.19):** two independent defects silently dropped every
  payload word: (a) the `sys_ipc_call_words` wrapper sent the raw label
  without packing the word count into tag bits 16–23, so the kernel's
  `build_msg` read `tag.words = 0` and copied nothing; (b) `deliver()` wrote
  the sender badge to `a2` and the words to `a3..a6`, while userspace
  `sys_ipc_recv_msg` read `w0` from `a2` (the badge, always 0). Every
  word-carrying protocol failed silently; label-only protocols were unaffected
  and masked the breakage. The neg-test IPC profiles false-passed by
  accidentally binding `LeaseId(0)` (a previously-revoked lease) and failing
  instantly rather than exercising the real protocol.
- **Resolution:** **CLOSED** in v0.20.0. `sys_ipc_call_words` packs
  `tag | (word_count << 16)`; `deliver()` writes w0..w3 to a2..a5, identity
  to a6, badge removed (no user-space consumer existed). Covered by the
  three new real IPC negative markers now passing for the first time.

## E-011 — RFC-v0.7.4-003: `cap_install` rights validation

- **Claim:** `sys_cap_install`'s doc-comment states "the kernel validates that
  `rights` ⊆ installer authority"; `sys_cap_install_with_rights`'s doc-comment
  states it "[a]llows cap-broker to install caps with a narrower right set
  than `ALL_NON_META`."
- **Shipped:** neither claim executes. `sys_cap_install_with_rights`
  (`crates/fjell-syscall/src/lib.rs:639`) discards its `rights_bits` argument
  (`let _ = rights_bits;`) and falls back to `sys_cap_install`. More
  fundamentally, `CapInstall` (17) has no dispatch arm in
  `crates/fjell-kernel/src/trap/syscall.rs` at all (RFC-v0.21.3-001 §M2) — both
  wrappers issue a syscall number the kernel rejects with `UnknownSyscall`.
  No rights check of any kind currently executes for this path, because the
  path itself is unreachable.
- **Resolution:** **CLOSED 2026-11-21 by RFC-0.45-002** (`8d5742e`, shipped in **0.45.0**), which
  resolved **both halves of the claim**:
  - *"the kernel validates that `rights` ⊆ installer authority"* **now executes** — it is check **d**
    of `fjell_cap::install::check_install`: `rights` must be non-empty and inside the installer's own
    rights masked to `ALL_NON_META`, so a meta-right can never be conferred. It is a pure function
    with host tests and each refusal is shown red by its own mutation;
  - *"[a]llows cap-broker to install caps with a narrower right set than `ALL_NON_META`"* — the
    wrapper that carried this doc-comment, `sys_cap_install_with_rights`, **is deleted**. A claim
    whose subject no longer exists cannot be false.
  Every particular of the "Shipped" paragraph above is now obsolete: the discarded `rights_bits` is
  gone with the wrapper, and `CapInstall` (17) has a dispatch arm — `syscall-surface` reports **36
  declared / 33 dispatched / 3 undispatched**.
- **Closed late, and the reason is recorded rather than tidied away.** **0.45 narrowed this entry
  where it should have closed it.** The 0.45.0 CHANGELOG says "narrows **E-011**" and the architect's
  review record said the same, neither having re-read the claim against what had shipped — the claim
  was two doc-comments, and 0.45-002 had made one true and deleted the other. Found on 2026-11-21
  while scoping 0.46, by reading the entry instead of the summary of it. The lesson is the one this
  register exists for: **a narrowed erratum is a claim about what remains, and it must be checked
  against the tree like any other.**
- **What this entry was never about, so its closure is not read too widely.** The *durable
  disposition* of the remaining declared-but-undispatched syscalls — now **three**: `TaskKill`,
  `MmioUnmap`, `DmaShare`, where the old Resolution said *"the other 8"* — is a roadmap item and
  lives in `v1-limitations.md` row **7**, not here. Closing E-011 closes the doc-comment divergence
  and nothing else.

## E-012 — RFC-v0.15-003: v1.0 release checklist Step 9 bundle path

- **Claim:** `docs/src/releasing/release-checklist.md` Step 9 ("Sign all bundles")
  iterates `target/release-bundles/*.bundle` and signs each one.
- **Shipped:** `cargo xtask package-release`
  (`crates/fjell-tools/src/package_release.rs`) produces a single
  `fjell-os-v{version}.tar.gz` archive at the repository root. No code under
  `crates/` or `tools/` writes to `target/release-bundles/`, and no
  `.bundle` file is produced anywhere in the toolchain — Step 9's glob would
  match nothing.
- **Resolution:** **CLOSED** (architect, 2026-11-22, at RFC-0.47-002's stage-1 review). Was ACCEPTED
  (architect, 2026-07-31; reclassified from the initial recording as OPEN), recorded per RFC-v0.22-001
  §Scope item 5, on the grounds that not investigating it was a deliberate owner decision rather than live
  drift.
- **Fixed in 0.47 (small item B).** Step 9 is now a pointer and the signing work is **Step 12b**, which
  carries the real `sign-bundle` and `verify-bundle-sig` invocations with their expected output, because the
  archive does not exist until Step 12. **The commands were run verbatim on the real 5.9 MB archive** with a
  throwaway key, and with two controls: the signature against a wrong public key gave
  `FAIL — SigVerifyFailed`, and one appended byte gave `FAIL — Tampered: bundle digest mismatch`.
- **What closes it is that the step was run, not that it was reworded.** This project's standing rule is
  that a command written into a procedure document is executed, verbatim, on real output, before it is
  committed — and this entry existed for four months because nobody had run Step 9's loop even once. It is
  the second release-procedure defect closed by running the step rather than reading it, after 0.45.0's
  Gate 1 command.
  Declining to investigate E-012 was a deliberate owner decision
  (2026-07-30 — cutting the v1.0 checklist audit because v1.0 is not in
  view), which is ACCEPTED semantics under this register's own legend
  (a documented, deliberate limitation), on the same grounds as E-004.
  Not investigated or fixed; must be resolved before v1.0 preparation
  begins. See `docs/src/releasing/v1-limitations.md`.

## E-013 — `crates/fjell-tools/src/test_all.rs` tier 1: "Host library tests" claim

> **Scope widened 2026-08-02 (RFC-0.24-001 Pass 1).** This entry originally
> described `fjell-kernel` alone. Measured across the workspace: **40 of 89
> manifests have no lib target**, and **10 of those carry 166 `#[test]`
> functions that `--lib` never reaches.**
>
> The composition is the point. Eight of the ten are the **gate tools
> themselves**: `fjell-tools` (68, including `callsite_audit`'s — Gate 11's own
> demonstrations), `fjell-consistency-check` (26 — Gate 12's),
> `fjell-unsafe-audit` (10 — Gate 2's), `fjell-abi-snapshot` (8 — Gate 4's),
> `fjell-mmio-audit` (7 — Gate 3's), `fjell-readiness-check` (5 — Gate 5's),
> plus `fjell-repro-check` (6), `fjell-ci-coverage` (4), `fjell-summary-check`
> (2), and `fjell-kernel` (30).
>
> So the demonstrations that establish five gates as sound are themselves never
> run by the tier that claims to run the test suite. They pass when invoked
> directly; nothing in `test-all` or `release-rehearsal` would catch a
> regression in them.
>
> This is not "kernel unit tests do not run" but **"the verification tooling's
> own tests do not run under the tier that claims to run the test suite."**
>
> The follow-up RFC therefore has two separable halves: the **nine host
> binaries**, ordinary `std` crates where the gap is the bare `--lib` flag and
> the fix is trivial; and **`fjell-kernel`**, where it is architectural
> (a `[lib]` target, or splitting out a host-testable subset).

- **Claim:** tier 1 of `cargo xtask test-all` ("Host library tests",
  `cargo test --workspace --lib --exclude fjell-proptest`) verifies the
  workspace's host-side unit tests.
- **Shipped:** `crates/fjell-kernel/Cargo.toml` declares only a `[[bin]]`
  target, no `[lib]`. `cargo test --workspace --lib` silently skips any
  package with no library target — no error, no warning — so tier 1 has
  never once executed fjell-kernel's own `#[cfg(test)]` modules:
  `mm/frame_alloc.rs`, `mm/user_ptr.rs`, `task/scheduler.rs`,
  `trap/dispatch.rs` (including the RFC-v0.23-002 milestone-marker tests
  added under that RFC's Slice 1), and **`lease/mod.rs`** — the kernel-side
  lease table, one half of a Verus release-required target. The proof
  covers the predicate; these tests cover the table that invokes it, and
  neither has executed. The real target, `riscv64gc-unknown-none-elf`, is
  bare-metal with no OS and no libtest harness, so no alternate `cargo
  test` invocation reaches them either.
- **Resolution:** **CLOSED** by RFC-0.29-001. ~~ACCEPTED (architect,
  2026-08-01)~~ → fixed for the host-binary half (see the 2026-09-09
  addendum above); `fjell-kernel`'s host-testability remains a distinct,
  unaddressed architectural question — explicitly this line's non-goal,
  and, per this entry's own words, never its core claim ("this is not
  'kernel unit tests do not run'") — tracked separately rather than
  reopening this entry. Originally found during RFC-v0.23-002 Slice 1
  while writing the two-demonstration unit tests that RFC requires — they
  could not be proven to run under tier 1 or any other `cargo test`
  invocation. See `docs/src/releasing/v1-limitations.md`.

> **Second confirmation 2026-08-03 (RFC-0.24-001 Pass 4).** The six gate-tool
> crates — `fjell-abi-snapshot`, `fjell-consistency-check`, `fjell-mmio-audit`,
> `fjell-readiness-check`, `fjell-repro-check`, `fjell-summary-check` — are
> **also never named in any job in `.github/workflows/ci.yml`**, which lists its
> packages explicitly by name. So nothing runs their tests anywhere, by any
> mechanism, in ordinary operation: not `test-all` tier 1 (`--lib`, no lib
> target), and not CI (never enumerated).
>
> Not a new erratum — the same one, reached by a second independent mechanism.
> Recorded because the disclosure understates the reach without it.
>
> The three crates backing Gate 8's validation drills (`fjell-sig-ed25519`,
> `fjell-fleet-sync`, `fjell-config-sync`) are **deliberately not folded in**:
> their tests exist and are reachable, and CI simply never invokes them. That is
> **E-015**, and filing it here would blur an erratum that is currently precise.

> **Re-derived 2026-09-08, scoping RFC-0.29-001.** The figure has grown from
> **166** to **305** unreachable `#[test]` functions: **285** in crates with no
> lib target, plus **20** in integration `tests/` directories (excluding
> `fjell-proptest`'s 24, which tier 2 runs). The two largest are now
> `fjell-consistency-check` (**98** — Gate 12's ten subchecks) and `fjell-tools`
> (**86** — Gate 11's five callsite checks, including the 36 behind
> `SYSCALL-CALLSITE-001`/`-002` that 0.28 added). **Every instrument this
> project adds lands inside this erratum**, which is why it is the one of the
> four that has been actively worsening. `--bins` reaches the 285; `--tests`
> reaches the 20.

> **Fixed by RFC-0.29-001 R1, 2026-09-09 — and both figures above had
> already moved by the time they were used.** Re-derived rather than
> reproduced: **41** no-lib crates (not 40), **288** unit tests in them
> (258 host + 30 `fjell-kernel`, not 285 — `fjell-tools`'s own share grew
> to 89 while this line was being built), **27** integration-test-dir
> tests excluding proptest (not 20 — `fjell-cap` 16, `fjell-upgrade-format`
> 7, `fjell-config-sync` 2, `fjell-fleet-sync` 2). `--bins`/`--tests`
> cannot be added `--workspace`-wide as this entry's own phrasing implied:
> `crates/fjell-kernel`, every `crates/services/*`, and every
> `crates/drivers/*` crate are `#![no_std]` binaries with their own
> `panic_impl`, and either flag tries to build all 31 of them for the host
> — a compile error, not a test failure, demonstrated live. Fixed by
> deriving the exclude set from `cargo metadata` (`crates/fjell-tools/src/
> cargo_metadata.rs`, new) rather than reaching for the flag without
> checking what it broke — the same mistake this erratum was filed to
> correct in `--lib`. **`fjell-kernel`'s 30 remain unreachable** —
> unchanged, and, per the RFC's own text above, never this erratum's core
> claim ("this is not 'kernel unit tests do not run'"). See the answer
> document for the full count reconciliation and the `ci-host-bins` CI job
> that now runs the same command in ordinary CI, not only `test-all`.

## E-014 — Verification instruments that decide by matching a fixed string

- **Claim:** several instruments assert a semantic property —
  RFC-v0.22-001 Slice 4 (`errata-limitations`: *"every ACCEPTED erratum appears
  in `v1-limitations.md`"*), Gates 5/6/7, RFC 026's negative harness
  (`FORBIDDEN` markers), and `fjell-unsafe-audit`'s category tagging.
- **Shipped:** each decides by matching a fixed literal, satisfiable without the
  property holding, and unsatisfiable when the property holds in a form the
  literal does not anticipate. Found by RFC-0.24-001, Passes 1–4:
  - **Gate 5** counts rows containing `**OPEN**`. A row marked `**BLOCKED**` is
    counted in none of the four buckets — not miscounted, absent. Demonstrated.
  - **Gate 6** counts the literals `§1`..`§6` in `trust-report.txt` and discards
    the regeneration's own exit status (`let _ = sh(...)`).
  - **Gate 7** counts `OPEN` in this register.
  - **`FORBIDDEN`** matches `"TEST:FAIL"`, which is not a substring of the real
    message `TEST:M7:FAIL (init did not exit cleanly)`.
  - **`errata-limitations`** requires only that an erratum's *ID string* appear
    in `v1-limitations.md`. It passed over a live divergence in which the
    architect widened E-013 here and not there — the content disagreed while the
    ID matched.
  - **`fjell-unsafe-audit`'s category extractor** splits on whitespace and commas
    only, so `category=csr-asm; <explanation>` yields the token `"csr-asm;"` and
    falls to `Unknown`. All 283 pre-existing sites happen to use the convention
    that works; nothing enforces it.
  - **The shared TOML array parser** closes an array at a `]` inside a string
    literal, loading 2 of 4 markers silently.
- **RFC:** none — the claim belongs to several instruments, not to one RFC's normative text.
- **Resolution:** **ACCEPTED**, tracked **RFC-0.29-002** — not `CLOSED`.
  ~~ACCEPTED (architect, 2026-08-03), 0.25 candidate~~ → six of the seven
  instances above are fixed by RFC-0.29-002 (2026-09-09), each demonstrated
  on the exact input the old literal missed (D1: parse the structure,
  don't match the surface — see that RFC's answer document). **The shared
  TOML array parser survives, unfixed, and is named rather than swept
  in**: `qemu_run.rs`'s multi-line-array joiner still closes an array at
  the first line *containing* `]`, not the first unquoted one, so a
  marker string with a literal `]` (e.g. `"[INTENT] ..."`) still truncates
  the array early — confirmed still live
  (`multiline_array_still_closes_early_on_a_bracket_inside_a_marker_string`).
  Not this RFC's R3 to fix (five specific instruments were named; this was
  not one of them) — left open rather than closed around, per R6's
  instruction for a surviving instance.

  **Update 2026-09-25: that surviving instance is fixed** by RFC-0.33-004 D6 (E-057):
  the reader now closes an array at the first `]` outside a string. The test named
  above was renamed `a_bracket_inside_a_marker_is_part_of_the_marker` and asserts the
  fix, no longer the bug. E-014's other instances and status are unchanged.

  **Two more instances found inside `errata-tracking` itself** while
  retracking E-015 below, in the same instrument that guards the
  register's tracking column:
  - **Fixed:** `header_claims_close`'s clause-scoped "clos" stem search
    misattributed a claim to the file being scanned when the clause's real
    subject was a *different*, explicitly-cited RFC — live and not
    hypothetical: RFC-0.29-001's own `**Relates to:**` clause reads *"RFC-
    0.28-005 (which closed one E-015 instance and established the
    template)"*, background about RFC-0.28-005's action, and the check
    flagged RFC-0.29-001 as claiming to close E-015 the moment E-015's
    tracking field moved to RFC-0.29-002 below. Fixed by comparing the
    clause's own cited RFC id (`own_rfc_id`/`find_rfc_id_in`) against the
    file actually being scanned.
  - **Found, not fixed:** the same search still does not recognise this
    project's own `**Tracks.**` field convention (RFC-0.28-003's header:
    `**Tracks.** **E-019** — ...`, no "clos" stem nearby) — confirmed as a
    real historical incident, not hypothetical: E-019's tracking field sat
    stale at `RFC-0.26-003` after RFC-0.28-003 shipped, undetected, until
    manually retracked. A fix was built (treating every `**Tracks.**`
    mention as an exclusive current claim) and reverted after it broke on
    a legitimate case in testing: this project tracks some errata across a
    *sequence* of RFCs as work continues (E-015 itself: RFC-0.29-001, then
    RFC-0.29-002), and an earlier, already-`Implemented` RFC's historical
    `**Tracks.**` mention is not a wrong claim, just a true statement about
    an earlier point in the erratum's life. Left open rather than shipped
    with a demonstrated false-positive.

  See `docs/src/assurance/instrument-audit-closeout.md` §3.1 and
  `docs/src/releasing/v1-limitations.md`.

> **A further instance, recorded 2026-09-15 — not fixed.** Gate 5's readiness
> checker (`tools/fjell-readiness-check/src/main.rs`) counts a matrix row as
> done if it contains the substring `DONE (` anywhere, so a cell reading
> "NOT DONE (…)" would count as done; and a row carrying none of its four
> recognised statuses is counted nowhere, so an unrecognised status can never
> block. Neither misfires on the current matrix. Found while choosing a
> status for the fuzz row under E-043, which had to avoid writing `DONE (`.

> **A further instance, recorded 2026-09-15 — not fixed.** `errata-tracking`'s
> closing-claim detector (`header_claims_close` in
> `tools/fjell-consistency-check/src/errata_tracking.rs`) treats any clause in
> an RFC header that names an erratum and contains the substring `clos` as a
> claim to close it — so "closure", "enclosed" and "disclosed" all read as
> "closes". Found when RFC-0.32-001's header described E-041 as an erratum
> "whose closure read this job's skipped as passing" and the gate refused the
> RFC for claiming to close E-041. The RFC was reworded; the matcher still
> matches a substring, not a claim.

## E-015 — Hand-enumerated instrument scopes that no longer match reality

- **Claim:** RFC 025 (CI/QEMU automation foundation) and RFC 026 (negative test
  harness) present CI and the negative-test harness as covering the workspace
  and its negative categories.
- **Shipped:** both enumerate their subjects by hand, and the lists have drifted.
  Found by RFC-0.24-001 Passes 2 and 4:
  - **21 of 91 workspace crates are never named in any `ci.yml` job.** *(Measured 2026-08-27. This figure read **19 of 89** until today: it went stale when `fjell-driver-uart` was added in `0.25.0` and again when `fjell-os` was added, both times unnoticed. RFC-0.27-001's S5 exists for exactly this.)* Six are
    the gate tools (see E-013); three back Gate 8's validation drills
    (`fjell-sig-ed25519`, `fjell-fleet-sync`, `fjell-config-sync`), whose five
    markers therefore run only at `release-rehearsal` time and never on a push
    or PR. Possibly intentional; nothing in the workflow says so.
  - **`ci-qemu-negative`'s matrix lists nine categories; `test_all.rs` runs
    ten.** The `semantic` category, added by RFC-v0.23-001, has never run in
    ordinary CI since the RFC that introduced it.
  - **`KNOWN_V01X_CATEGORIES` / `KNOWN_V02_CATEGORIES`** no longer describe the
    profiles on disk.
  - **`smoke.rs`'s `v0.6-verification` milestone** appears in neither CI matrix
    nor `SMOKE_PROFILES` — defined in code, invoked by nothing, anywhere.
    Vestigial from a naming transition.
- **Resolution:** **CLOSED** by RFC-0.29-002. ~~ACCEPTED, tracked
  RFC-0.29-001~~ — three of the four bullets above were fixed by
  RFC-0.29-001 (2026-09-09), leaving `smoke.rs`'s vestigial
  `v0.6-verification` milestone as the one named, surviving instance.
  **Retracked from RFC-0.29-001 to RFC-0.29-002 deliberately**, not because
  a gate prompted it: two live RFCs cannot both claim the same erratum,
  and `errata-tracking` (this same subcheck) correctly refused the
  alternative while RFC-0.29-002 was still being written to fix it.
  RFC-0.29-002 R5 deletes the dead match arm and its usage-string mention
  (no kernel/service code has ever emitted `TEST:V0.6-VERIFY:PASS`, so
  "wire it up" was not an available choice) — `cargo xtask qemu-test
  v0.6-verification` now correctly reports `unknown milestone` rather than
  silently accepting a name nothing backs. Distinct in kind from E-014:
  these were checks that **did not run**, or ran over an incomplete set —
  not checks that report success without checking.

  > **Correction, architect, 2026-09-10.** *"The one named, surviving
  > instance"* was wrong: **six more survived in the same `match` statement**
  > — `m1` through `m6` all expect a `TEST:M<n>:PASS` marker the kernel has
  > never emitted. The R5 search looked for what `v0.6-verification` emitted
  > rather than asking which milestones the file offers can pass at all.
  > E-015 stays CLOSED on its own four bullets, which were genuinely fixed;
  > the survivors are carried by **E-040**.

> **Re-derived 2026-09-08, scoping RFC-0.29-001.** The negative-test categories
> are enumerated in **five** places and no two agree: `test_all.rs`'s
> doc-comment says *"× 9 categories"*; `NEG_CATEGORIES` three lines below holds
> **12**; `ci.yml`'s matrix lists **9**; there are **15** profiles on disk; and
> `KNOWN_V01X_CATEGORIES` + `KNOWN_V02_CATEGORIES` hold 13 entries including an
> alias. Concretely: **`semantic`, `uart-rx` and `uart-rx-unbound` run in
> `test-all` and have never run in ordinary CI.** The crate figure is now
> **23 of 93** never named in `ci.yml` — it read 21 of 91 and went stale exactly
> as this entry describes.

> **Partially fixed by RFC-0.29-001, 2026-09-09 — three of four bullets
> above, not all.** The crate figure was re-derived again rather than
> trusted: **21 of 91** today, not 23 of 93 — the same number the
> 2026-08-27 measurement found, reported as measured rather than
> reconciled against either prior figure. `NEG_CATEGORIES`, `ci.yml`'s
> hardcoded matrix, and `KNOWN_V01X_CATEGORIES`/`KNOWN_V02_CATEGORIES` are
> all **removed** — `qemu_run::discover_negative_categories` (derived from
> `tests/qemu/profiles/*.toml`) is the one answer all three call sites
> use now, including `ci.yml` via a new `ci-negative-matrix` job *(the
> listing job passes; every `qemu-negative` job it feeds fails at the service
> build and always has — E-041, 2026-09-12)* and
> `cargo xtask list-negative-categories`. `fjell-sig-ed25519`,
> `fjell-fleet-sync`, `fjell-config-sync`'s tests now also run in ordinary
> CI (`ci-host-bins`, R1's own fix) — closing this bullet's "possibly
> intentional; nothing in the workflow says so" ambiguity: it was not
> intentional, and now it runs. **`smoke.rs`'s `v0.6-verification`
> milestone bullet is untouched** — `smoke.rs` is outside this line's
> `Touches`, and the same defect shape recurring there is a finding to
> report, not a scope to fold in. Full reconciliation and the
> `fjell-driver-uart`/`fjell-svc-fault`/`fjell-svc-timeout` cross-check
> gap (a `cargo check` gap, not a test gap — all three have zero
> `#[test]`s) are in the answer document.

> **Closed by RFC-0.29-002 R5, 2026-09-09.** The one surviving instance —
> `smoke.rs`'s `v0.6-verification` match arm, mapping to a marker
> (`TEST:V0.6-VERIFY:PASS`) no kernel or service code has ever emitted,
> and to a profile (`v0.6-verify`) neither `SMOKE_PROFILES` nor any
> `ci.yml` job has ever run — is deleted, along with its mention in the
> usage string. Demonstrated: `cargo xtask qemu-test v0.6-verification`
> now reports `unknown milestone` (the same fail-closed path RFC-0.24-002
> Slice 2 already built for a typo), rather than accepting a name with
> nothing behind it. No instance survives.

## E-016 — No instrument verifies any document link, index, or count

- **Claim:** RFC 000 (RFC Lifecycle Policy) makes `rfcs/README.md` the
  repository's RFC index, and the documentation set is presented as
  cross-navigable.
- **Shipped:** nothing checks any of it. Found by RFC-0.24-001 Pass 3 and the
  0.24 review cycle:
  - **`rfcs/README.md` has zero instrument coverage.** The only trace of it
    anywhere in the instrument set is a **doc comment in
    `rfc_status_folder.rs` that mentions the file without opening it.** A search
    for coverage found a sentence claiming coverage.
  - **13 broken relative links** in tracked documentation.
  - **The audit's own totals table drifted** — maintained as prose arithmetic
    across four passes and three RFCs, by two parties, with nothing checking
    it; it stated a population of 56 while summing to 54. Found by the
    implementer during RFC-0.24-003 and corrected in review. This instance is
    inside the verification record itself.
  - **The index's "Shipped" column names a release for roughly 150 rows as
    `v0.3.0`, `v0.22.0`, and so on — tags that do not exist under those names.**
    Release tags have never carried a `v` prefix. Its section headers do the
    same. The 0.24 series was renamed to match (2026-08-03); historical rows
    were left, because renaming ~150 files to apply a convention retroactively
    would break the links that commits and release records point at.
- **Resolution:** **ACCEPTED** (architect, 2026-08-03). Recorded, not fixed.
  One link-and-count integrity instrument closes all three, and **adding an
  instrument was RFC-0.24-001's explicit non-goal** — which is why this waits
  for 0.25 rather than being fixed quietly by the person who would then write
  the checker. The drift and the reason nobody noticed it are the same finding.
  See `docs/src/assurance/instrument-audit-closeout.md` §3.3.

## E-017 — RFC-0.24-001: "every instrument claimed as sound has a committed demonstration"

- **Claim:** RFC-0.24-001's acceptance criteria require that *"every instrument
  claimed as sound has a **committed demonstration of it failing**"*, and its
  handoff §0.1 states that *"an instrument with no demonstration is recorded
  `UNAUDITED`, never `sound`."*
- **Shipped:** the criterion held for most rows and demonstrably failed for two,
  both caught only in review and on opposite sides of the review boundary:
  - **`ci-proptest`** was certified `sound` on the completeness of its crate
    list. The list was correct; the predicate (`--lib`) was never examined, and
    the job ran **zero** tests.
  - **`Gate 4 — ABI snapshot verify`** was certified `sound`, by the architect
    in Pass 1, because the tool's own unit suite passed. A tool's unit tests
    passing is not the gate observed failing on a broken repository state — it
    is **mode 2, proxy attestation**, the taxonomy's own second entry, and it is
    why a 45-item identity collapse stayed invisible.

  Both were repaired (RFC-0.24-002 Slice 6; RFC-0.24-003). **The re-derivation
  of the remaining `sound` rows against the same question — *was a demonstration
  produced, or was something else mistaken for one?* — is incomplete.** Gate 4
  was the first re-derived and it fell immediately, so the base rate is not
  known to be low.
- **Resolution:** **CLOSED** by RFC-0.29-002. ~~ACCEPTED (architect,
  2026-08-03), 0.25 candidate~~ — the 22 `sound` verdicts were provisional
  pending re-derivation; all are now re-derived or corrected (see the
  2026-09-09 addendum below), and no instance survives. This is why
  RFC-0.24-001 shipped `Implemented-with-Errata` rather than `Implemented`:
  its normative text claimed more than the merged work verified at the
  time. See `docs/src/assurance/instrument-audit-closeout.md` §4.1 and
  `docs/src/releasing/v1-limitations.md`.

> **Counted 2026-09-09, at the owner's request, before scheduling.** E-017 was
> read as *"two rows verified, twenty assumed."* Going through the register row
> by row, the remainder is **smaller than that and differently shaped**, and a
> large part of closing it is updating the register rather than producing new
> demonstrations.
>
> **The register holds 21 `sound` rows. Its own summary table (line 1418) says
> 22.** The per-pass cells sum to 22; the `###` headings number 21. One of the
> two is wrong, and this is the same table whose arithmetic was corrected once
> before, in the RFC-0.24-002 review.
>
> Classified by the *basis* each row actually states — not by whether the word
> "demonstration" appears, which would be E-014's predicate applied to E-014's
> own audit:
>
> | Basis | Rows | Which |
> |---|---|---|
> | **First-hand demonstration** — broke an input, ran the instrument, saw it fail | **8** | Gate 1, Gate 8, Tier 2, Tier 3b, `abi/snapshot.json`, `ci-format`, `ci-unsafe-audit`, `ci-schema-gate` |
> | **The tool's own unit suite**, cited as the demonstration | **4** | Gate 2, Gate 11, Gate 12, `syscall/expected.toml` (inherits Gate 12's) |
> | **Inherited** — "covered by another row's demonstration; not repeated" | **2** | Tier 3 (from Gate 2), Tier 3c (from Gate 3) |
> | **No demonstration at all** | **4** | `fjell-abi-snapshot` ×2 (repaired inside RFC-0.24-003), `repro/baseline-digests.txt` (sound by citing Tier 3b), `ci-arm64-check` (reasoned: *"narrowly scoped by design… No finding"*) |
> | Cited to a prior RFC / repaired since | 3 | Gate 3, Gate 4, `ci-proptest` |
>
> **The four in row 2 are the exact defect this erratum names.** E-017 records
> that Gate 4 was certified `sound` because *"the tool's own unit suite
> passed"*, and calls that **mode 2, proxy attestation**. Gate 2, Gate 11 and
> Gate 12 cite `cargo test -p <tool>` in precisely the same way. **Gate 4 was
> re-derived by RFC-0.24-003; the other three never were.**
>
> **But the conclusion mostly holds anyway, and that is the useful part.** Real
> demonstrations for those instruments exist now — Gate 2 on a live category
> violation (0.24.0 release record), Gate 11's `SYSCALL-CALLSITE-001`/`-002`
> (RFC-0.28-002, RFC-0.28-004), Gate 12's ten subchecks (RFC-0.27-001,
> RFC-0.27-003, RFC-0.27-004). **The register's stated basis is weaker than the
> evidence that now exists, and the register cannot tell you which rows those
> are.**
>
> **So E-017 is roughly: 4 rows needing a demonstration produced, 4 rows needing
> their basis corrected to cite work already done, 2 inheritances to accept or
> re-derive, and one summary-table count to reconcile.** That is a slice, not a
> milestone — and it is smaller than the architect's own 2026-09-08 brief
> implied when it guessed E-017 "may already be satisfied by RFC-v0.22-001." It
> is not satisfied; it is just less work than "twenty assumed" suggests.

> **Closed by RFC-0.29-002 R4, 2026-09-09 — and the "21 vs 22" reconciliation
> above found the wrong number wrong.** Recounting `### ... — **sound**`
> headings directly: **22**, not 21. The 2026-09-09 recount above missed
> `ci-verus`, whose heading reads `**sound (by explicit design)**` — a
> differently-bolded phrase a literal `"**sound**"` boundary check does not
> match. **The summary table's 22 was correct the whole time; the recount
> checking it was itself defeated by inconsistent formatting** — the exact
> defect family E-014/this RFC exists to fix, found live inside the audit
> record correcting for it. `ci-verus`'s row (Pass 4) verifies its own claim
> directly against the real `ci.yml` config (`continue-on-error: true`,
> matching the job's own comment) — a sixth basis, distinct from the five
> above, needing no work:
>
> | Basis | Rows | Which |
> |---|---|---|
> | First-hand demonstration | 8 | (unchanged) |
> | Tool's own unit suite (the defect) | 4 | (unchanged) |
> | Inherited | 2 | (unchanged) |
> | No demonstration at all | 4 | (unchanged) |
> | Cited to a prior RFC / repaired since | 3 | (unchanged) |
> | **Verified directly against real config ("sound by design")** | **1** | `ci-verus` |
>
> 8+4+2+4+3+1 = **22**, matching the summary table exactly. `docs/src/assurance/
> instrument-audit.md`'s totals table needed no edit; this erratum's own prior
> addendum did, and does now.
>
> **All required actions complete:**
> - **4 demonstrations produced** (not corrected citations — new, real runs):
>   `fjell-abi-snapshot` ×2 (`strip_fn_modifiers` reverted to the pre-repair
>   enumerated-prefix shape, `sys_audit_drain_ptr`/`_raw` confirmed absent
>   from the real `fjell-syscall` scan; the five-field identity key checked
>   for zero collisions across the real, current 420-item snapshot),
>   `repro/baseline-digests.txt` (one real digest byte corrupted, caught as
>   `DIGEST DIFFERS`), `ci-arm64-check` (a real type error appended to
>   `fjell-arch-arm64`, caught by the exact CI command). All reverted;
>   `git status` clean after each.
> - **4 citations corrected** (not new demonstrations — pointed at evidence
>   that already existed): Gate 2 → the 0.24.0 release record's live
>   category-violation catch; Gate 11 → `SYSCALL-CALLSITE-001`/`-002`'s own
>   regression tests (RFC-0.28-002/-004); Gate 12 → one named "fails on the
>   input it exists to catch" test per subcheck, all ten, verified passing;
>   `syscall/expected.toml` checked and found to already cite its own
>   specific tests, not a proxy — no correction needed, only confirmation.
> - **2 inheritances** (Tier 3 from Gate 2, Tier 3c from Gate 3) accepted:
>   both source rows now carry real, non-proxy demonstrations, so the
>   inheritance is no longer resting on anything weak.
> - **Count reconciled**: 22, corrected above.

## E-018 — `task::scheduler::PRIORITY_USER` has three disconnected copies, two values

- **Claim:** every spawned user task, including `init`, runs at the same
  ready-queue priority bucket, so the round-robin scheduler gives each a fair
  turn. `task::scheduler::PRIORITY_USER = 32` is the one real constant this
  implies.
- **Shipped:** two other, disconnected copies exist with a different value:
  `task/spawn.rs`'s local `const PRIORITY_USER: u8 = 2`, used for every task
  spawned through `spawn()` (i.e. every service except `init`, which is
  constructed by a separate hand-rolled path in `main.rs` using the real
  `32`), and a third hardcoded literal `2` in `trap/syscall.rs`'s
  `sys_task_start`, which ignores `Task.priority` entirely at enqueue time.
  `priority_to_bucket` places 2 and 32 in different buckets
  (`(p as usize) * 8 / 256`), and `Scheduler::choose_next` always drains the
  higher bucket first — so **`init` preempts every other spawned task
  whenever both are ready.**

  Invisible until RFC-0.25-001: every existing `init` code path that waits on
  another service uses a *blocking* `sys_ipc_recv` (`wait_service_ready`,
  `wait_storaged_ready`, `wait_ready_exact`), which removes `init` from the
  ready queue entirely and sidesteps the bug by construction — nothing before
  RFC-0.25-001 ever yield-looped from `init` while another service was still
  starting. RFC-0.25-001's `init` needed a *non-blocking* poll for its uart-rx
  byte (a blocking wait would hang every QEMU profile that never types
  anything), and that poll starved `crates/drivers/fjell-driver-uart`
  completely — `init`'s poll budget exhausted and moved on before
  `driver-uart`'s own spawn code ever ran a single instruction.

  Fixing the constant directly was attempted and reverted: it hung the M6
  boot sequence, meaning some already-shipped code path depends on today's
  (broken) ordering in a way not yet understood. RFC-0.25-001 shipped a
  narrow, `image_id`-keyed stopgap instead — `crates/drivers/
  fjell-driver-uart` alone spawned at `init`'s own priority bucket — rather
  than correcting the general constant.
- **Resolution:** **CLOSED** by RFC-0.26-001. The M6 hang was investigated
  before anything was unified (D1): `svc-timeout`
  (`crates/services/fjell-svc-timeout`) is RFC 042's negative-test service
  and *by design* never exits, looping `sys_yield()` forever. Its first
  enqueue used `sys_task_start`'s hardcoded `2` (bucket 0); every enqueue
  after its first yield used `task.priority`, set by `spawn.rs`. Changing
  only `spawn.rs`'s constant to `32` moved `svc-timeout`'s *ongoing*
  re-enqueues to bucket 1 while leaving newly spawned M6 services
  (`devmgr`, `driver-virtio-blk`, `storaged`) enqueuing into the still-`2`
  bucket 0 via `sys_task_start` — bucket 1, permanently occupied by a task
  that never blocks or exits, was drained on every scheduling decision, and
  bucket 0 was never reached again. Full explanation, with log evidence:
  `rfcs/answers/RFC-0.26-001-scheduler-priority-unification-investigation.md`.

  The fix unifies both enqueue paths to the same value —
  `task/spawn.rs` now imports `task::scheduler::PRIORITY_USER` directly
  (no local shadow), and `trap/syscall.rs::sys_task_start`'s initial enqueue
  reads `task.priority` instead of a disconnected literal — so the two
  paths can no longer disagree. The `driver-uart` stopgap is removed
  entirely; `uart-rx`/`uart-rx-unbound` both pass without it. No
  `PRIORITY_INIT` was introduced — nothing in the investigation showed
  `init` needs to be genuinely privileged.

## E-019 — The `ipc` negative profile assumes an unsynchronised scheduling order

- **Claim:** `tests/qemu/profiles/ipc.toml` and `tests/qemu/profiles/
  semantic.toml` are fail-closed, permanent regression coverage —
  `test-all`'s own framing for every profile in `NEG_CATEGORIES`.
- **Shipped:** both reproducibly fail after RFC-0.26-001 unified the
  scheduler priority (`cargo xtask qemu-run --profile ipc` /
  `--profile semantic`, deterministic across repeated runs — QEMU TCG is
  fully deterministic given the same binary and inputs, so this is not
  flakiness).

  - **`ipc`:** `fjell-neg-test` reaches `NEG:SVC:FAULT_DETECTED:PASS` (the
    scenario immediately before the IPC block) and then never reaches any
    of `NEG:IPC:BLOCKED_RECV_WAKES_ON_REVOKE`,
    `NEG:IPC:BLOCKED_CALL_WAKES_ON_REVOKE`, or `NEG:IPC:LATE_REPLY_REJECTED`.
    `test_ipc_blocked_recv` (`crates/services/fjell-neg-test/src/main.rs:435-439`)
    documents its own assumption in a comment: *"By the cooperative-
    scheduling contract, sample-service immediately calls
    `sys_ipc_recv(SLOT_LEASED_EP)` and blocks before the scheduler returns
    to neg-test. One defensive yield is included for safety."* That
    contract no longer holds exactly as assumed once every task shares one
    priority bucket rather than `init`-adjacent tasks preempting freely.
  - **`semantic`:** `sample-service`'s `emit_sample_intent()`
    (`crates/services/fjell-sample-service/src/main.rs:141-144`) is called
    once at startup on the documented assumption that *"semantic-stream and
    proxy-text are already spawned and ready by this point"* — asserted,
    not synchronised on. `M5: semantic-stream started` / `M5: proxy-text
    started` / `M5: semantic policy loaded` each now print **twice** (two
    services' boot lines happening to share identical text, not a double
    spawn — the same coincidence RFC-0.26-001's investigation document
    records for `storaged`'s and `init`'s identical "M6: storaged ready"
    lines), and `sample-service demo intent` /
    `proxy-text: action DENIED (capability not held)` never appear.

  Both are the same root cause as the M6 hang this RFC investigated and
  fixed (rfcs/answers/RFC-0.26-001-scheduler-priority-unification-
  investigation.md) — code that assumes a specific relative scheduling
  order between concurrently-running tasks rather than synchronising on it
  explicitly — surfacing in a different shape (a silently-skipped assertion
  rather than a total hang) because the assumption here is about *relative
  arrival order* between two already-running peers, not about one bucket
  permanently starving another.
- **Resolution:** **ACCEPTED** (implementer, pending review, RFC-0.26-001).
  Per the governing RFC's explicit instruction (§2, "Expect collateral, and
  do not absorb it... do not chase it"): reproduced and characterised, not
  fixed. Fixing either requires the affected service to synchronise
  explicitly (a real `READY`/rendezvous exchange) rather than assuming
  ordering — that is out of RFC-0.26-001's scope (it unifies the scheduler
  constant; it does not audit every service for ordering assumptions) and
  is real design work for its own line. `cargo xtask test-all` is 19/21
  with these two tiers failing; every other tier, including the two new
  RFC-0.25-001 uart-rx profiles, passes. See `docs/src/releasing/v1-limitations.md`.
- **Correction and closure (RFC-0.28-003, 2026-09-08).** This entry's scope
  narrowed to the `ipc` profile only once E-020 was filed separately for the
  `semantic` profile's distinct consequence (a shipped feature not
  executing, vs. this entry's lost test coverage). **The tracking field was
  left pointing at RFC-0.26-003 while this RFC's own predecessor
  (RFC-0.26-003, since superseded) held it, and while the superseding RFC
  was `proposed/` — two live RFCs cannot claim one erratum, and
  `errata-tracking` correctly refuses that; the field was retracked to
  RFC-0.28-003 deliberately, once accepted, not by watching a gate that
  could not have caught the wrong pointer anyway** (its "claims to close"
  predicate is a literal string match, blind to the phrasing difference —
  the same E-014 instrument-fragility family, in the field that tracks it).
  RFC-0.26-003's own conclusion — "there is no signal to wait on, and none
  can be trivially built" — was itself false; it reasoned only about a
  blocking task announcing its own state and never considered polling the
  kernel, which is the authority on the state in question. **CLOSED** by
  RFC-0.28-003: `fjell-neg-test::test_ipc_blocked_recv` now polls
  `sys_task_status` on `fjell-sample-service`'s kernel-attested `TaskId`
  (learned via a one-way identity exchange on their already-dedicated,
  uncontested endpoint — RFC 042's object 6 — not the shared object 0),
  bounded, failing closed on exhaustion rather than falling through to the
  revoke. Demonstrated live: with the wait removed, `sys_task_status` reads
  `Runnable`, not `Blocked`, and the profile now correctly reports FAIL.

## E-020 — RFC-v0.23-001: the ABDD live path no longer runs

- **Claim:** RFC-v0.23-001 (shipped `0.23.0`) made this project's
  distinguishing architectural bet actually execute — `sample-service` emits an
  intent, `semantic-stream` routes it, and a *separate* `proxy-text` task
  renders it, with the capability-checked refusal demonstrated alongside the
  accept. `tests/qemu/profiles/semantic.toml` was created **in that same RFC as
  a fail-closed guard so the path could not rot.**
- **Shipped (from RFC-0.26-001 onward):** the path does not run at all.
  `crates/services/fjell-sample-service/src/main.rs` calls
  `emit_sample_intent()` once from `service_main()` under the comment
  *"semantic-stream and proxy-text are already spawned and ready by this point
  (Slice 1)"* — an **assertion about scheduling order, not a synchronisation**.
  RFC-0.26-001 removed the priority asymmetry that assertion silently depended
  on. Measured on the current tree: **zero occurrences** of
  `sample-service demo intent` or `proxy-text: action` in the profile's serial
  log. The guard is now permanently red and therefore detects nothing.
- **Why this is OPEN and not ACCEPTED.** It was first filed as part of E-019,
  ACCEPTED, on the reading that both failing profiles were *"negative-test
  coverage gaps, not production-path defects — only two coordination-timing
  assertions in test harnesses."* That holds for `ipc`, whose assertion lives in
  `fjell-neg-test`, a harness. It does **not** hold here:
  `fjell-sample-service` is a service under `crates/services/`, the race is in
  its `service_main()`, and the consequence is not lost coverage but **a shipped
  feature that no longer executes**. ACCEPTED means a documented, deliberate
  limitation; this is live drift in a released capability, which is the
  register's own definition of OPEN.
- **Consequence, deliberately.** Gate 7 (`ERRATA register (0 OPEN)`) now fails,
  so `release-rehearsal` is red and **no release can be cut until this is
  fixed.** That is the gate doing its job. Classifying it ACCEPTED was the
  choice that would have kept the gate green while the ABDD path was dead.
- **Resolution:** **CLOSED** by RFC-0.26-004. `sample-service` now
  synchronises rather than asserts: `emit_sample_intent()`'s underlying
  transport (`fjell_service_api::chunked::send`) is a blocking `sys_ipc_call`,
  which queues and blocks the caller until `semantic-stream` actually reaches
  its receive loop and replies (`SendResult::Queued`) — a real wait, not a
  timing assumption. This is safe under RFC-0.26-004's established invariant
  (see E-021's resolution below): `semantic-stream`'s and `proxy-text`'s
  endpoints each have exactly one receiver (the service itself), so the call
  can never be delivered to, and dropped by, anyone else. Confirmed live: all
  four `semantic.toml` markers pass, and the serial log shows the causal
  order — `semantic-stream` validating and forwarding the intent precedes
  `sample-service`'s own `"intent emitted"` print, and `proxy-text`'s
  accept/deny both fire from the forwarded envelope — not merely both present
  in isolation.

## E-021 — `init::wait_ready_exact` silently consumes and drops other tasks' IPC

- **Claim:** RFC 058's readiness protocol, and `fjell-init`'s use of it, treat a
  service's dedicated endpoint as the channel on which that service announces
  itself ready. `wait_ready_exact(ep, expected)` is documented as waiting *"for
  exactly one expected READY tag"*.
- **Shipped:** `crates/services/fjell-init/src/main.rs:147` loops on a blocking
  `IpcRecv` and, when the tag does not match, **discards the message with no
  `else` branch** — not replied to, not re-queued, not logged.

  `init` holds receive-capable capabilities to endpoint objects **7** and **8**
  (slots 6 and 7), which are also `semantic-stream`'s and `proxy-text`'s *own*
  endpoints, and which `sample-service` and `semantic-stream` hold send-capable
  capabilities to for ordinary protocol traffic. **Two tasks receive on one
  queue with nothing arbitrating between them.**

  A blocking `sys_ipc_call` consumed by `init` therefore **leaves its caller
  blocked forever**, because the task that received the message does not know it
  owed a reply. Observed live during RFC-0.26-002: `init` consumed
  `semantic_stream::PUBLISH_BEGIN` (`0x501`), the first word of
  `sample-service`'s `chunked::send`, and looped back to `recv`.

  Not a probabilistic race that used to get luckier: it is unsafe on any
  endpoint another task can call into. RFC-0.26-001's scheduling change only
  altered where it lands.
- **Resolution:** **CLOSED** by RFC-0.26-004, cleanly, with no residual hazard.
  `wait_ready_exact` — the function with the missing `else` — is **removed
  entirely**, not patched: `init` no longer receives on endpoint objects 7 or
  8 at all. Its capability to object 7 (slot 6) is narrowed from
  `ALL_NON_META` to `CALL` only (its one remaining use is `emit_envelope`'s
  outbound `ipc_call`, checked against `CapRights::CALL`, not `SEND`/`RECV` —
  even a future `sys_ipc_recv` added there would fail the rights check, not
  silently reintroduce the hazard); its capability to object 8 (the old slot
  7) is removed outright, since `init` never sent to `proxy-text` directly.
  **Invariant established: a service's endpoint has exactly one receiver —
  the service itself.** No other task holds a receive-capable capability to
  either endpoint. See
  `rfcs/answers/RFC-0.26-004-readiness-channel-answer.md` for the full design
  answer and the rejected alternatives.

## E-022 — `sys_ipc_send`'s one-way path blocks the sender against its own documented contract

- **Claim:** `sys_ipc_try_send`'s doc-comment (`crates/fjell-syscall/src/
  lib.rs:278-279`) states *"One-way IPC send (no reply expected). If no
  receiver is waiting the message is queued."* — describing a non-blocking
  fire-and-forget contract: the call returns, the message waits.
  RFC-0.26-004's own handoff (§0.1) independently asserted the same reading
  of `sys_ipc_send`'s `SendResult::Queued`: *"the READY message is not
  dropped — it queues,"* framing the remaining race as *"who dequeues
  first,"* not whether the sender itself proceeds.
- **Shipped:** `sys_ipc_send`'s `Ok(SendResult::Queued)` arm
  (`crates/fjell-kernel/src/cap/syscall.rs:540-544`) calls `block(tasks,
  sched, cur_id)` — it suspends the **calling** task, exactly like a
  two-way `sys_ipc_call` would, whenever no receiver is currently waiting.
  Nothing sets up a reply edge for this case (unlike `sys_ipc_call`'s
  `Queued` arm, which the later `sys_ipc_recv`/`sys_ipc_reply` path
  correctly wires up), so wake-up depends entirely on some other task later
  calling `sys_ipc_recv` on the same endpoint and dequeuing the message —
  the recv-side handler does then call `wake()` on the original sender for
  a one-way message, but only *if* some other task ever reaches that
  `recv`.

  **This self-deadlocks a task that announces into an endpoint only it will
  ever receive on.** Found live while implementing RFC-0.26-004: with
  `init` correctly removed as a co-receiver of `semantic-stream`'s and
  `proxy-text`'s endpoints (E-021's resolution, establishing "exactly one
  receiver"), both services' pre-existing `send_ready()` call — a one-way
  `sys_ipc_send` into their *own* endpoint, issued before either task first
  reaches its own `recv_call()` — queued against a queue only that same
  task could ever drain, blocking it permanently. Confirmed by instrumented
  diagnostic (`sys_debug_writeln` immediately before/after `send_ready()`
  and around the loop's `recv_call()`, added and removed during
  investigation): the task's own post-`send_ready()` debug lines never
  printed, in a build otherwise confirmed alive and scheduled.

  Previously masked, not previously safe: under the design E-021 replaces,
  `init` also held a receive capability to these same endpoints and reached
  its own blocking `wait_ready_exact` receive almost immediately after
  spawning each service — so by the time `send_ready()` ran, a receiver was
  already waiting, hitting `SendResult::Delivered` rather than `Queued`, and
  the sender never blocked. Removing that accidental, unsynchronised
  co-receiver (correctly, per E-021) removed the cover along with it.
- **Resolution:** **CLOSED** by RFC-0.27-002. The prior recording
  classified this as a kernel defect outside RFC-0.26-004's authorised
  `Touches`; RFC-0.27-002 investigated further and found **the kernel is
  correct** — `sendq`/`recvq` are waiter queues implementing coherent
  rendezvous IPC deliberately and symmetrically with `RecvResult`, not a
  message buffer with a bug. The defect was entirely in the userspace
  wrapper: `sys_ipc_try_send` was named as though it tries and documented
  as though it queues and returns, when the kernel has never offered a
  non-blocking one-way send. **Fixed by renaming** `sys_ipc_try_send` →
  `sys_ipc_send` and rewriting its doc-comment
  (`crates/fjell-syscall/src/lib.rs`) to state the actual contract: it
  blocks the caller until a receiver takes the message, and `WouldBlock`
  means the *waiter* queue is full, not a message buffer. The three
  normative docs describing the old, incorrect contract
  (`docs/src/abi/ipc-register-layout.md`, `docs/src/api/syscalls.md`,
  `docs/src/external-design/ipc.md`) are corrected in the same commit.

  **Correction to this entry's own prior claim.** It previously stated *"no
  other one-way `sys_ipc_send`/`sys_ipc_try_send` call site in the current
  tree is known to send into an endpoint the sender itself exclusively
  receives on."* RFC-0.27-002's R2 audit found this incomplete: five more
  services share the identical self-targeting shape, each currently
  surviving it because the sender genuinely **blocks** — `block(tasks,
  sched, cur_id)` at `cap/syscall.rs:540` — and is later woken by the
  matching `wake()` at the receive side (`cap/syscall.rs:605`) once `init`'s
  own wait reaches that endpoint; confirmed live via the kernel's own audit
  ring, not inferred from timing (`fjell-attestd`'s `send_ready()`: `arg1 ==
  0`, i.e. `Queued`, immediately before `init`'s matching wait resolves it).
  **Filed as its own erratum, E-024**, rather than restated here: describing
  a live defect only inside the text of an erratum this RFC closes would
  leave it tracked by nothing once E-022 closes. See E-024 for the full
  finding, and
  `rfcs/answers/RFC-0.27-002-one-way-send-contract-answer.md` for the audit and
  the design-answer document naming this a real, six-instance, unmet
  primitive need — not decided here. May be relevant to **E-019 /
  RFC-0.26-003**'s `ipc` investigation — flagged, not absorbed. See
  `docs/src/releasing/v1-limitations.md`.

## E-023 — RFC-v0.7.1-001: the release tool's `RELEASE.md` and consistency checks were never built

- **Claim:** RFC-v0.7.1-001 (`Implemented (v0.7.1)`) specifies that each release
  tarball carries a root `RELEASE.md` containing *"exact git commit (or
  'unreleased') and tag, exact Rust channel and toolchain components used, the
  precise cargo invocations that produced the headline counts, SHA-256 of every
  prebuilt `.bin`… known-broken items quoted from CHANGELOG"*, and that the
  release tool **generates** it. Its §Implementation lists five behaviours for
  that tool.
- **Shipped:** `crates/fjell-tools/src/package_release.rs` is 121 lines and
  contains no digest, manifest, generation, or grep logic. Of the five specified
  behaviours, **one shipped**:

  | Specified | Shipped |
  |---|---|
  | reads `Cargo.toml` version | **yes** |
  | greps for stale version mentions outside `CHANGELOG.md` | **no** |
  | generates `RELEASE.md` with the headline command and counts | **no** |
  | generates a file-digest manifest of `crates/fjell-kernel/prebuilt/` | **no** |
  | exits non-zero on any inconsistency | **no** |

  `package-release` tars the repository root with exclusions, so whatever
  `RELEASE.md` sat at the root was what shipped. That file was a ten-line
  signpost carrying three links and **none of the five specified contents**. It
  was removed on 2026-08-27 as serving no purpose; its removal turns a
  misleadingly-present artefact into a cleanly absent one, and does not change
  whether the RFC's claim is met.

  **The second row is the one that matters.** A check that grepped for stale
  version mentions outside `CHANGELOG.md` is exactly what would have caught
  `README.md` sitting at `0.21.3` — with five wrong counts — through five
  releases, found only when the owner asked. The instrument that would have
  caught it was specified, marked `Implemented`, and never written.
- **Resolution:** **ACCEPTED** (architect, 2026-08-27). Recorded, not fixed.
  Same family as **E-016** (nothing verifies a document's claims) and the same
  shape as **E-012** (a checklist step referencing a build output that does not
  exist). Building it is a real instrument, which E-016's own disposition
  already carries as a 0.27 candidate — this entry gives that candidate a
  concrete, already-specified starting point rather than a blank page. See
  `docs/src/releasing/v1-limitations.md`.

---

## E-024 — `init` co-receives on four services' own endpoints; RFC-0.26-004's one-receiver invariant is narrower in the tree than in its text

- **Claim:** RFC-0.26-004 established the invariant *a service's endpoint has
  exactly one receiver*, and removed `init` as a co-receiver of
  `semantic-stream`'s and `proxy-text`'s endpoints (objects 7 and 8) to satisfy
  it.
- **Tree:** the invariant holds for objects 7 and 8 and **is violated on
  objects 1–4**. `crates/fjell-kernel/src/task/spawn.rs:204` gives `storaged`,
  `measuredd`, `attestd` and `recoveryd` their own endpoint objects; each
  service both announces into that object (raw `core::arch::asm!("li a7, 20")`,
  bypassing the wrapper) and later receives protocol traffic on it, while
  `init`'s `wait_service_ready` / `wait_storaged_ready`
  (`crates/services/fjell-init/src/main.rs:118`) hold full receive rights on the
  same four objects. That co-receive is not incidental — **it is what keeps the
  announcement from deadlocking.** RFC-0.27-002's R2 audit found this; it was
  not known when RFC-0.26-004 wrote the invariant.
- **Second defect, same site.** `wait_service_ready` loops on a blocking recv
  and `break`s only on `MREADY | AREADY | RREADY`; a message carrying any other
  tag is **consumed and discarded**, and if it was a `call`, its sender is never
  replied to. That is the identical missing-`else` defect `wait_ready_exact`
  had, recorded as **E-021** and closed only for the two objects RFC-0.26-004
  touched. It remains live on four more.
- **Why this is filed separately.** RFC-0.27-002 disclosed all of the above,
  accurately and in detail — **inside E-022's entry, which that RFC closes.**
  A live defect described only in the text of a CLOSED erratum is tracked by
  nothing: Gate 7 counts `OPEN`, and `errata-tracking` derives from the
  erratum↔RFC link, so once E-022 closed, this would have left the register
  with no row and become archaeology. The disclosure was right; the placement
  made it invisible.
- **Root cause found 2026-09-06, while scoping RFC-0.28-001** — and it is one
  line, in a table nobody associated with readiness. Every service announces to
  capability **slot 0**; `crates/fjell-kernel/src/task/spawn.rs:204` decides what
  slot 0 *means*, giving **9 of 14** images a dedicated endpoint object and
  leaving 5 at object 0. `fjell-service-manager` receives `SERVICE_READY` on
  object 0. So the nine announce into their own endpoint and the five reach the
  tracker. **The slot number never changed; its meaning changed underneath the
  services** when each was given a dedicated object, for reasons the table
  records as being about test routing and ABDD paths, with no mention of
  readiness. The scope in this entry (four services) understates it: it is nine.
- **Correction to this entry's own count (RFC-0.28-001, 2026-09-07).** "Nine"
  overstated it, in the direction opposite the usual pattern this project has
  found — not four services worse than claimed, but five better. Of the nine
  `ep_obj` table entries, only **four** (`storaged`, `measuredd`, `attestd`,
  `recoveryd`) both send readiness *and* would deadlock without `init`'s
  co-receive: `semantic-stream` and `proxy-text`'s sends were already deleted
  as dead code by RFC-0.26-004 itself (the exact self-deadlock this entry
  describes, found and removed for those two first); `cap-broker` and
  `driver-uart` never send a readiness signal at all; `sample-service` has a
  dedicated endpoint but was separately patched around it. A deeper,
  previously unrecorded problem was found checking this: those four also send
  a **different tag** (their own private `0x2xx`/`0x3xx` value, not
  `tags::SERVICE_READY`) to their own object — fixing routing alone would not
  have made service-manager recognise them either. And `service-manager`'s own
  receiving object (0) was not exclusively its own: `auditd` and `bootctl`
  independently default to the same object for their own protocols, and
  live-verified, silently won two of the three `SERVICE_READY` messages that
  should have reached service-manager under the old topology. See
  `rfcs/answers/RFC-0.28-001-readiness-topology-answer.md` §3 for the full
  re-derivation and how each was checked.
- **Resolution:** **CLOSED** by RFC-0.28-001. `init` no longer holds any
  receive-capable capability on objects 1-4 (narrowed to `CALL`, the same
  narrowing RFC-0.26-004 applied to objects 7-8); the invariant "a service's
  endpoint has exactly one receiver" now holds structurally on all six
  objects, not merely two. **RFC-0.26-004's invariant text corrected** with a
  dated note rather than silently rewritten. Related: **E-019** /
  RFC-0.26-003, whose `ipc` investigation touches the same objects.

## E-025 — `trust-report`'s cap-manifest scan walks untracked scratch trees

- **Claim:** `releases/trust-report.txt`'s capability inventory reports the
  cap-manifests in this repository.
- **Tree:** `crates/fjell-tools/src/trust_report.rs:122` skips exactly
  `["target", ".git", "tests/runs"]` — a hand-maintained literal list that does
  **not** include `.git-exclude/`, the directory this project uses for
  scratch work and temporary checkouts by standing instruction. Any checkout
  under `.git-exclude/tmp/` contributes its own
  `examples/three-node-fleet/fjell-hello/cap-manifest.toml`, and the inventory
  reports "2 cap-manifest(s) found" instead of 1. Found by the implementation
  model during RFC-0.27-002 and correctly flagged rather than fixed inside an
  unrelated RFC. The interfering checkout on that occasion was the architect's
  own clean-clone verification of `0785c96`.
- **Demonstrated live, and it is larger than the manifest count** (architect,
  2026-08-28). Regenerating the report with a clean-clone checkout present under
  `.git-exclude/tmp/` produced, against the committed report:

  ```
  -  1 cap-manifest(s) found:
  +  2 cap-manifest(s) found:
  +  ┌ ./.git-exclude/tmp/verify-clean-0785/examples/.../cap-manifest.toml
  -  total unsafe sites : 311
  -  with SAFETY comment: 311
  +  total unsafe sites : 622
  +  with SAFETY comment: 622
  ```

  **The unsafe-site inventory doubles**: every `unsafe` site in the repository is
  counted twice, once from the tree and once from the checkout. The manifest
  count was the visible symptom; the trust report's principal safety number is
  the one that actually moves. `311/311` and `622/622` are both internally
  consistent, so nothing in the report signals that it is wrong — it simply
  reports a different repository than the one it is committed to.
- **A second walker, found while scoping RFC-0.28-005.** The doubled unsafe
  count does not come from `trust_report` at all — §5 shells out to
  `fjell-unsafe-audit --workspace .`, whose own `walk`
  (`tools/fjell-unsafe-audit/src/main.rs:280`) skips `target`, `.git` and
  `node_modules`, and not `.git-exclude`. **So two tools have the defect,
  with two different hand-written lists**, and a third
  (`consistency-check`'s `evidence`) has a third list that is the only
  correct one — added unprompted by the implementation model after watching
  this erratum happen. Three tools, three answers to what counts as this
  repository, pairwise disagreeing: **E-015's family, caught live.**
- **Two defects, not one.** The inventory can be inflated by anything sitting in
  a scratch directory — the report is a function of the developer's working
  tree, not of the repository. And the skip list is an **explicit enumeration**
  that drifts from reality, the same family as **E-015**; adding `.git-exclude`
  to it fixes today's instance and leaves the family intact. The scan should be
  bounded by what git tracks.
- **Resolution:** **CLOSED** by RFC-0.28-005. ~~ACCEPTED (architect, 2026-08-28), scheduled **0.27**~~ → rescheduled 0.28 (architect, 2026-09-05) → fixed.
- **Slipped once, and recorded rather than quietly re-dated.** It was scheduled
  for 0.27 and 0.27 shipped without it. `errata-tracking` — RFC-0.27-001's own
  subcheck — refused the cut: *"tracking names milestone 0.27, which has
  already shipped, but status is ACCEPTED (not CLOSED)"*. That is the
  subcheck doing precisely what it was built for, against the architect who
  made the commitment. The fix was not attempted during the cut because
  extending an instrument carries RFC-v0.22-001's demonstration requirement
  and a release cut is the wrong place for it — the same reasoning applied to
  **E-030** in the same cut.
- **Fixed, per §6 of RFC-0.28-005's answer document:** both walkers now derive
  their scope from `git` instead of an enumerated skip list. `fjell-unsafe-audit`
  (which must still see a developer's uncommitted work) uses
  `git ls-files --cached --others --exclude-standard`; `trust_report`'s
  cap-manifest scan (which reports on the repository as shipped) uses
  `git ls-files` alone, tracked-only. Neither hand-lists `.git-exclude` or
  any other scratch-directory name — a scratch checkout is excluded because
  `.gitignore` already says so.
- **Demonstrated against a live checkout (2026-09-08), not the original
  numbers.** The cited `622/622` → `311/311` had already drifted: the
  unmodified tool, re-run on today's clean tree, reports `284/284` (most
  plausibly RFC-0.28-002's syscall-asm consolidation reduced real unsafe
  sites since 2026-08-28) — an unrelated finding, checked and reported
  rather than carried forward silently. Against a fresh `git clone --depth
  1` checkout under `.git-exclude/tmp/`: cap-manifest count **2 → 1**,
  unsafe inventory **568/568 → 284/284**. Against the clean tree with the
  checkout removed: **284/284 before and after** — the required invariant
  that the fix does not exclude anything real.

## E-026 — no QEMU evidence this project cites has ever been committed with the document citing it

- **Claim:** kernel-side behaviour in this repository is evidenced by QEMU serial
  logs. **E-013** makes that the *only* available evidence — `fjell-kernel` has
  no `[lib]`, so nothing kernel-side is host-testable — and every architect
  handoff since 0.24 has instructed "cite the QEMU log" on those grounds.
- **Tree:** `.gitignore:28` is `*.log`. **No QEMU serial log has ever been
  committed**, and the two places one can live are each insufficient on their
  own:

  | Location | Overwritten? | Committed? |
  |---|---|---|
  | `tests/qemu/artifacts/<profile>/serial.log` | **yes**, by the next run | no |
  | `tests/runs/<timestamp>/` | no | **no** — also `*.log` |

  And `tests/runs/<id>/04-qemu-smoke-*.log` does not contain a serial
  transcript at all: `test-all`'s per-tier logs capture the xtask/build stdout
  only (`grep -c "Fjell OS kernel started"` → `0`). Found by the implementation
  model during RFC-0.27-002's resubmission, after the architect's review
  proposed `tests/runs/` as the fix — it solves the overwriting half and not the
  committed half, which the implementer checked rather than accepted.
- **How it surfaced.** RFC-0.27-002's first submission cited
  `tests/qemu/artifacts/smoke-m8/serial.log` for a trace that file no longer
  contained; the only surviving copy of the quoted lines was the citing document
  itself. That is not a mistake peculiar to that submission — it is the
  guaranteed end state of the instruction, for every kernel claim this project
  has made.
- **Scope.** Every QEMU-evidenced claim in `docs/`, `rfcs/` and the release
  records. The claims are not thereby wrong; they are **unverifiable from the
  tree**, which is a different and lesser thing, and is the thing this register
  exists to say out loud.
- **Shapes offered, not decided** (RFC-0.27-002's answer document,
  §"Persisting this evidence"): a narrow `.gitignore` exception for an evidence
  directory that only hand-copied logs enter; or a committed transcript of the
  cited lines alongside the document, with the raw log referenced by run id.
- **Resolution:** **CLOSED** by RFC-0.27-004. `tests/evidence/` plus a
  narrow `!tests/evidence/**` `.gitignore` exception (shape 1 of the two
  offered); `cargo xtask evidence promote` requires D2/D3 provenance
  (run id, commit sha, command, and an explicit `instrumented` answer —
  never defaulted) for every promoted log; `qemu_run` retains a per-run
  copy so the next tier's run of the same profile no longer destroys the
  only one worth promoting; a Gate 12 `evidence` subcheck verifies both
  directions (every citation resolves with valid, ancestor-checked
  provenance; every promoted file is cited by something), demonstrated
  failing on all four required broken inputs against the real CLI.
  **R6's reconciliation count:** of the citations this project had already
  made, **1 of 3 was resolvable** — RFC-0.27-002's own citation, promoted
  to `tests/evidence/RFC-0.27-002/m8-attestd-storaged-audit-ring.log` with
  full provenance (the log was produced by an instrumented build; the
  provenance says so explicitly rather than letting `commit_sha` imply a
  reproducible build it is not). **2 of 3 were not** — the specific runs
  `RFC-0.26-004-readiness-channel-answer.md` and the archived
  `RFC-0.26-002-abdd-path-synchronisation.md` cited no longer exist to
  promote, and were **not re-run to stand in for the original** (D4); the
  first is annotated in place, the second (already `Superseded`, already
  framing its citation as a past measurement rather than a live one) was
  left as the point-in-time record it already was. That 2-of-3 figure —
  not the RFC's own estimate of three tracked documents plus this one — is
  the honest count after checking rather than assuming; see the review
  request for the search method. Tracked to resolution as **E-029**, below.

## E-027 — the "threat-model gate" named in the v0.9–v0.15 handoff was never built

- **Claim:** `docs/src/history/handoff-v0.9-v0.15.md` §4.2 stated that each of
  the threat model's 20 in-scope threats *"references an existing merged RFC
  (the threat-model gate fails otherwise)"* — asserting an instrument that
  enforces the property.
- **Tree:** there is no such gate, and there never was. `grep -rani threat`
  across every tracked `.rs`, `.yml`, `.toml` and `.sh` returns nothing outside
  documentation, and `git log -S "threat" --all` over those file types returns
  no commit on any branch. It is not a gate that was built and later removed;
  it was never written.
- **The property itself holds**, checked by hand on 2026-08-31:
  `docs/src/security/threat-model-v1.md` carries 20 `### Tn` sections, every one
  citing an RFC, and 8 `OSn` rows — matching the handoff's counts exactly. So
  the sentence was wrong about the mechanism while being right about the
  outcome, which is the shape this project keeps finding: **a claim that reads
  as enforcement, standing in for a check nobody wrote.** Compare **E-023**,
  where four of five specified release-tool behaviours were never built while
  the RFC read `Implemented`.
- **What is actually at risk:** nothing today, and nothing detectable tomorrow.
  If a threat's RFC reference were deleted, or a 21st threat added without one,
  no instrument would report it — and the handoff told a reader one would.
- **Found:** while fixing an unrelated mdBook render warning
  (`T<n>` parsed as an unclosed HTML tag) raised in passing during the logo
  work, and pursued rather than noted because a wrong statement is to be
  corrected, not flagged.
- **Resolution:** **ACCEPTED** (architect, 2026-08-31), `unscheduled`. The
  handoff paragraph is corrected in place with a dated note rather than
  silently rewritten — it is a published record, and erasing the false sentence
  would leave no trace that it had been believed. Building the gate is a
  natural fit for whatever line takes **E-026** and the **E-014** literal-
  predicate family; if built, it carries RFC-v0.22-001's demonstration
  requirement.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **0.44 small item A**.

  > **Closed 2026-11-15.** `cargo xtask consistency-check threat-model` is the 22nd subcheck. It
  > derives the `T<n>` population rather than hard-coding it, requires each to cite **at least one**
  > RFC resolving to a file in `rfcs/done/` — *merged*, as the original claim said — and requires
  > **every** well-formed citation to resolve, because a pointer to nothing is E-028's shape. It
  > also checks the `OS<n>` numbering and that **`standards-mapping.md`'s in-scope count agrees**,
  > which is the one place that figure is restated and exactly what drifted from 20 to 23
  > unnoticed. The predicate excludes `RFC 8032` — T10's citation of the IETF's Ed25519 — because
  > a bare `RFC` substring matches external standards and prose.
  >
  > **Two things this closure records that the entry above did not know.**
  >
  > **First: the claim lived in two documents, and this entry was scoped to one.** It cites the
  > v0.9–v0.15 handoff. The **live threat model** carried the same claim by a specific name —
  > *"Gate: `ci-threat-model-check` verifies every T<n> references a merged RFC in `done/`"* — and
  > nobody noticed, because the entry named the handoff and the search stopped there. **The same
  > one-document scoping as E-117 (one directory), E-119 (one page of two) and E-121 (one file of
  > two).** That line now names the subcheck that exists and records what it used to claim.
  >
  > **Second: "the property itself holds" was false, and the error was the architect's script.**
  > This entry says the property was *"checked by hand on 2026-08-31"* and the 0.44 scope repeated
  > it as *"all 23 cite an RFC"*. **T23 cites none** — its own text reads `**Defence:** None.` The
  > scope's figure came from a script that split on `### T[0-9]` and ran the **last** section to
  > end-of-file, so T23 swallowed the *Out-of-scope* and *Operator obligations* sections after it,
  > which cite `RFC-v0.13-003`, `RFC-v0.13-004` and `RFC-v0.13-003/005`. The implementer diagnosed
  > the mechanism and pinned it with a test,
  > `the_last_section_does_not_inherit_the_citations_that_follow_it`.
  >
  > **T23 is waived by name, not excused.** The waiver holds only while its `Defence` line reads
  > exactly `None.`; it expires loudly if T23 gains a citation; naming a section that no longer
  > exists is a failure; and **a new uncited section is not covered** — *"a new unmitigated threat
  > needs a reviewed code edit, not a freedom the document grants itself."* The in-scope heading
  > now states that its commitment is to *mitigating* rather than to *having mitigated*, naming
  > T23; whether v1.0 should instead require a defence for every in-scope threat is the owner's,
  > and deleting the waiver is the one line that puts it to them.

## E-028 — `RFC-v0.7.3-002`'s specified deliverable docs do not exist in the tree

- **Claim:** `rfcs/done/RFC-v0.7.3-002-crypto-profile-documentation.md`
  (Status: Implemented, v0.7.1) specifies creating
  `docs/src/security/crypto-profile.md` (current state, risks, threat
  model of the development crypto profile) and
  `docs/src/security/crypto-roadmap.md` (migration plan to v0.9), and lists
  `docs/src/security/crypto-roadmap.md exists` among its own acceptance
  criteria.
- **Tree:** neither file exists anywhere under `docs/`; `docs/src/security/`
  contains only `threat-model-v0.1.md` and `v0.1.0-known-non-goals.md`, both
  superseded. `crates/fjell-sxt-crypto/src/lib.rs`'s live doc-comment still
  points a reader at both nonexistent paths, twice, as the place to read
  about the crate's non-production status and migration plan.
- **Found:** building the CRA/IEC standards mapping (RFC-0.27-003), tracing
  the confidentiality clauses' evidence into `fjell-sxt-crypto` per the
  handoff's instruction to open every artifact before citing it.
- **What is actually at risk:** a reader following the crate's own pointer
  for the crypto profile's risk description and migration plan finds
  nothing at either path. The underlying disclosure — this crate is
  development-only, must not be used in production, and has a documented
  cache-timing leak — is not lost; it is stated directly in the crate's own
  doc-comment. What is missing is the dedicated write-up RFC-v0.7.3-002
  promised and marked done.
- **Same shape as E-023**: an RFC marked `Implemented` while a named,
  checkable piece of its own specified deliverable was never built (or was
  later deleted; `git log` was not searched to distinguish the two, and the
  distinction does not change the resolution).
- **Resolution:** **ACCEPTED**, `unscheduled`. Not fixed here — building
  documentation content is outside RFC-0.27-003's non-goals (no mechanism
  gets built inside a documentation RFC), and the standards mapping's own
  row (CRA-I-2e, IEC-4-2-FR4) already discloses the underlying gap this
  missing documentation would have described.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **0.44 small item B**.

  > **Closed 2026-11-15, and what was fixed is the pointers rather than the absence.** The crate's
  > doc-comment and its `compile_error!` both named `crypto-profile.md` and `crypto-roadmap.md`;
  > the `compile_error!` mattered most, because it is what a developer sees on a misconfigured
  > build — an error message telling them to read a file that is not there. Both now state that
  > the two documents **do not exist** and that the crate's own Development Profile Notice is the
  > whole of the write-up.
  >
  > **The two documents are still missing, deliberately.** Writing them is real work about a
  > development crypto profile's risk and migration plan, and it was not commissioned — the item
  > was scoped to the pointers precisely so that the architect did not volunteer the owner for
  > documentation inside a cleanup. `standards-mapping.md`'s and `v1-limitations.md`'s bullets are
  > updated to say that the pointers were corrected and the deliverables remain absent; the
  > annotation of `rfcs/done/RFC-v0.7.3-002`, whose acceptance criteria were not met, is still open.

## E-029 — two historical QEMU-log citations remain unresolvable, with a sunset

- **Claim:** `RFC-0.26-004-readiness-channel-answer.md`'s "Evidence the wait
  executed" section, and the archived
  `RFC-0.26-002-abdd-path-synchronisation.md`'s "zero occurrences" measurement,
  each cite a specific `tests/qemu/artifacts/semantic/serial.log`.
- **Tree:** that path has been overwritten many times since either was
  written — including by later `test-all` runs of the same profile as a
  QEMU negative-test category — and RFC-0.27-004's own R3 fix (retaining
  per-run copies) postdates both citations, so no run-id-keyed copy exists
  to promote. **Not re-run to stand in for the original** (D4): the
  underlying architectural facts (the readiness wait blocks and is woken;
  the capability-checked refusal fires) rest on code paths unchanged since
  RFC-0.26-004 shipped, so a fresh run would demonstrate the same claim
  truthfully — but presenting it as the 2026-era original would not be.
- **Resolution:** **CLOSED** by RFC-0.28-005 R3. ~~ACCEPTED, tracked to
  `0.28`~~ (not `unscheduled` — see RFC-0.27-004's §7 answer document for
  why a real milestone was chosen here rather than deferred indefinitely:
  reusing the `errata-tracking` subcheck's own already-verified tracking
  column as the sunset RFC-0.27-004 §7 argues for, rather than building a
  second, purpose-specific instrument to track it) → fixed. The `semantic`
  QEMU profile was re-run fresh (commit `6582d04`,
  `tree_dirty_at_run_time = false`) and promoted via
  `cargo xtask evidence promote` with real provenance
  (`tests/evidence/RFC-0.28-005/semantic-fresh-2026-09-08.log`,
  `instrumented = none`); `RFC-0.26-004-readiness-channel-answer.md` now
  cites it **alongside** the historical annotation, which stays as the
  honest record of what happened between 0.26 and 0.28 rather than being
  deleted once superseded. The same causal argument (the readiness wait
  blocks and is genuinely woken, not merely scheduled-lucky) reproduces at
  different line numbers in the fresh run, checked rather than assumed.
  The archived `RFC-0.26-002` citation is left as-is: it is a `Superseded`
  RFC's own point-in-time measurement, already framed as a past
  observation rather than a live claim, consistent with this project's
  practice of not rewriting archived records (RFC-0.27-002's precedent).

## E-030 — nothing checks that the two version strings agree

- **Claim:** `version-currency` (RFC-0.27-001 S4) exists to stop the project's
  stated version drifting from the workspace version. It checks `README.md`.
- **Tree:** the version is written in **two** places that must agree, and the
  subcheck sees neither of them as a pair:

  | Site | What it is |
  |---|---|
  | `Cargo.toml` `[workspace.package] version` | the release version |
  | `crates/fjell-os/Cargo.toml` `fjell-abi = { path = "...", version = "..." }` | a publishability requirement that must match it |

  A path dependency needs an explicit `version` to be publishable, and Cargo
  cannot inherit the workspace *package* version into a dependency requirement,
  so the second string is hand-maintained. **When the two disagree the workspace
  does not resolve** — `cargo metadata` fails, and with it every gate, tier and
  build, because none of them can run.
- **How it surfaced:** the 0.27.0 cut. Bumping `[workspace.package]` to `0.27.0`
  left `fjell-os` requiring `fjell-abi 0.26.0` from a workspace containing
  `0.27.0`; the first command of the cycle after the bump failed. Recorded
  rather than silently fixed because *the cut caught it by breaking* — which is
  luck, not a check, and is the same discovery process RFC-0.24-001 was written
  to replace.
- **Why it was ACCEPTED rather than fixed at the cut:** extending
  `version-currency` is an instrument change and carries RFC-v0.22-001's
  demonstration requirement — show it failing on a deliberately mismatched
  pair before trusting it. That did not belong inside a release cut. The
  procedure step was written down at the time
  (`docs/src/releasing/v0-release-cycle.md`, "Before criterion 1"), the same
  interim treatment the repro-baseline step got at 0.24.0 before anything
  enforced it.
- **Fail-closed, at least.** This defect cannot produce a silent wrong result:
  a mismatch stops the workspace resolving. It cost time, not correctness —
  which is why it was `0.28` rather than urgent.
- **Fixed by RFC-0.28-005 R2.** `version-currency` now also parses
  `crates/fjell-os/Cargo.toml`'s `fjell-abi` version pin and compares it
  against `[workspace.package] version`, demonstrated failing on the real
  CLI against the exact mismatch the 0.27.0 cut hit (`0.26.0` pin vs.
  `0.27.0` workspace version — necessarily run via the already-built binary
  directly, since the mismatch itself stops `cargo run` from resolving the
  workspace to reach the check at all). The check's own failure message
  states the fail-closed caveat: catching this here buys the time of a
  named failure instead of a `cargo metadata` stack trace at a cut — it
  does not add correctness a passing run didn't already have.
- **Resolution:** **CLOSED** by RFC-0.28-005. ~~ACCEPTED (architect,
  2026-09-05), tracked 0.28~~ → fixed.

## E-031 — RFC 058's readiness tracking has never completed, and the test was narrowed to match

- **Claim:** RFC 058 (`Implemented`, v0.2.12) specifies that service-manager
  receives `SERVICE_READY` from every service, records ready state, and emits
  `NEG:SVC:READY_ACCEPTED:PASS` once the startup set has reported.
- **Tree:** `crates/fjell-service-manager/src/main.rs:85` emits that marker at
  `n_ready >= 10`. Per **E-024**'s root cause, **at most 5 of the 14 images can
  ever report** — the other nine announce into their own endpoint. **The
  threshold is unreachable by construction**, and the marker appears in no log
  this project has produced.
- **The test was narrowed to fit.** `fjell-service-api` defines **four** SVC
  markers (`SVC_START_TIMEOUT`, `SVC_READY_ACCEPTED`, `SVC_UNAUTHORIZED_READY`,
  `SVC_FAULT`); `tests/qemu/artifacts/svc/expected-markers.txt` expects **two**.
  The absent pair is exactly the two requiring service-manager to receive a READY
  message. A profile that expects only what already passes detects nothing about
  the rest.
- **And the recorded cause was wrong.** `docs/src/releasing/v1-limitations.md` read
  *"svc 2/4 — READY pair pending a startup-timing fix."* It is not timing; it is
  topology. **A wrong diagnosis on the record is why nobody looked again** —
  corrected 2026-09-06.
- **Family.** This is **E-023**'s shape (an RFC reading `Implemented` with
  specified behaviour never built) compounded by **E-014**'s (an expectation
  reduced until the instrument agreed with the defect).
- **Correction to "at most 5" (RFC-0.28-001, 2026-09-07).** Re-derived per the
  handoff's instruction, not trusted: under the old topology the real number
  able to reach service-manager reliably was **3** (`sample-service`,
  `verifyd`, `neg-test`) — worse than claimed, not better, because
  `service-manager`'s own receiving object (0) was also `auditd`'s and
  `bootctl`'s default and raced them for the same messages (found live;
  see **E-024**'s correction and
  `rfcs/answers/RFC-0.28-001-readiness-topology-answer.md` §3). `10` was
  unreachable by an even wider margin than this entry stated.
- **Resolution:** **CLOSED** by RFC-0.28-001. All four SVC markers restored to
  `tests/qemu/profiles/svc.toml` and confirmed firing over repeated runs.
  `service-manager` now has its own dedicated, uncontested endpoint; every
  image that sends `tags::SERVICE_READY` reaches it (8 of them, confirmed
  live), and the threshold is re-derived to **8** — not lowered to make the
  marker fire, raised to the number of services actually capable of firing
  it, per D3's requirement to state the reason in writing (see
  `crates/services/fjell-service-manager/src/main.rs`'s
  `READY_ACCEPTED_THRESHOLD`).

## E-032 — 12 of 15 raw `IpcRecv` asm blocks omit the `a6` clobber

- **Claim:** userspace inline-asm syscall blocks declare every register the
  kernel may write, so the compiler does not keep live values in them across an
  `ecall`.
- **Tree:** `crates/fjell-kernel/src/cap/syscall.rs:497` writes the
  kernel-attested sender identity into **`a6`** (`tf.gpr[16]`) on **every**
  successful IPC delivery, one-way sends included (RFC 055). Of the 15 raw
  `core::arch::asm!` blocks issuing `li a7, 21` in `crates/`, **12 do not
  declare `a6`**:

  | Crate | Sites |
  |---|---|
  | `fjell-attestd` | 2 |
  | `fjell-diagnosticsd`, `fjell-measuredd`, `fjell-netd`, `fjell-proxy-text`, `fjell-recoveryd`, `fjell-secure-transportd`, `fjell-semantic-stream`, `fjell-storaged`, `fjell-upgraded`, `fjell-verifyd` | 1 each |

  `fjell-syscall`'s `sys_ipc_recv_msg` wrapper declares it correctly, and
  RFC-0.28-001 corrected the two blocks it had itself introduced.
- **How it surfaced:** RFC-0.28-001's bring-up. Two newly-written blocks omitted
  `a6`; the compiler kept loop-carried state there, the kernel overwrote it, and
  a three-way relay wait exited after two of three arrivals — a permanent hang,
  reproducible across 6 consecutive builds and **made to disappear by adding
  debug prints**, which the implementer correctly identified as a timing-shaped
  mask rather than a fix. Root cause found by reading the kernel's `deliver()`.
- **Why the other 12 have never been seen:** the bug fires only when the
  compiler happens to allocate a live value to `a6` across the `ecall`. It is
  latent, non-deterministic, and its symptom is a hang rather than an error —
  the worst combination this project has for a defect to have.
- **Not fixed in RFC-0.28-001**, correctly: repairing eleven unrelated services
  is outside that line's scope, and the same judgement was applied to **E-025**.
  The extent was recorded in that RFC's answer document during review, because
  the submission scoped the finding to the two blocks it had repaired.
- **A fix should be mechanical, not manual.** Twelve hand-edits invite a
  thirteenth omission. The candidates are a shared `recv` wrapper the raw sites
  call instead, or a callsite-conformance check in the Gate 11 family asserting
  that any block containing `li a7, 21` names `a6`. Whichever is chosen carries
  RFC-v0.22-001's demonstration requirement.
- **Widened 2026-09-07, while scoping RFC-0.28-002.** The `a6` omission is one
  of **two** register-contract violations in this code, and the surface is
  larger than twelve sites:

  | | Count |
  |---|---|
  | Raw syscall `asm!` blocks in `crates/` | **37** |
  | …in `fjell-syscall`, where they belong | 2 |
  | …hand-rolled inside services | **35** |
  | **Bug A** — `a6` omitted (`IpcRecv`) | 12 |
  | **Bug B** — `a0` declared a plain `in` where the kernel writes status (`IpcRecv`, `IpcReply`) | **18** |

  **Bug B was found independently by the implementation model during
  RFC-0.28-001**, in its own new code, fixed there, and correctly reported as
  real-but-not-the-cause of that line's hang. It was recorded nowhere else and is
  live in eighteen places. A and B overlap; neither contains the other.

  All five syscalls issued from raw asm (13, 20, 21, 22, 23) **already have a
  wrapper in `fjell-syscall`**, so every one of the 35 duplicates something
  audited and correct. That makes the root cause plainer than "a missing
  register": **thirty-five places are each independently responsible for knowing
  what the kernel writes.**
- **Correction to the counts, and to "eleven services" (RFC-0.28-002,
  2026-09-07).** Re-derived rather than trusted:

  | | Widening claimed | Actual |
  |---|---|---|
  | Raw syscall `asm!` blocks in `crates/` | 37 | **41** |
  | …in `fjell-syscall` | 2 | **6** — four set `a7` via a register (`in("a7") nr`) rather than the literal `"li a7, N"` the earlier count searched for |
  | …hand-rolled elsewhere | 35 | 35 (same total) |
  | Crates containing the 35 | 11 named | **14** — `fjell-init` (3), `fjell-service-api` (1), and `fjell-driver-virtio-net` (1) also had hand-rolled blocks, exactly the "sibling the audit turns up" RFC-0.28-002's own scope text anticipated |
  | Distinct syscalls issued by the 35 | 13, 20, 21, 22, 23 | **20, 21, 22, 23 only** — 13 (`CapInspect`) appears solely inside `fjell-syscall`'s own wrapper, never in a service |

  **A third register-contract bug, found auditing the two originally
  claimed:** `IpcCall`'s reply path (`sys_ipc_reply` copies the replier's
  `a2`-`a5` into the caller's frame unconditionally on completion) has the
  same shape as Bug B, on the call side. Three sites needed it
  (`fjell-init::ipc_call`, `fjell-service-api::chunked::ipc_call4`,
  `fjell-proxy-text::ipc_call_action` — the last already documented a live
  incident from exactly this bug, in its own `a2`, fixed there but not in
  `a3`-`a5`). Fixed in all three as part of RFC-0.28-002's per-site pass,
  since these three sites are kept (no wrapper covers 4-word `IpcCall`),
  not deleted.
- **Resolution:** **CLOSED** by **RFC-0.28-002**, which deleted 28 of the 35
  hand-rolled blocks (calling the audited `fjell-syscall` wrapper instead)
  and fixed the register contract of the 7 kept — three 4-word `IpcCall`
  sites and four worded `IpcReply` sites, neither shape covered by an
  existing wrapper. Closed structurally, not case-by-case: `SYSCALL-
  CALLSITE-001` (Gate 11's fourth check) refuses any raw syscall-issuing
  `asm!` block outside `fjell-syscall` unless it is on an explicit,
  guard-owned allowlist naming exactly those 7 sites, and an allowlisted
  site must still declare every register the kernel writes as a correct
  clobber — a 36th block, or a weakened one of the 7, requires editing the
  guard's own source, not adding a comment next to new code.

## E-033 — `fjell-syscall::sys_ipc_recv` has Bug A's shape, live, in five services

- **Claim:** a syscall wrapper in `fjell-syscall` declares every register
  the kernel writes for that syscall, so no caller can be exposed to E-032's
  Bug A (an undeclared clobber silently corrupting compiler-assumed-live
  state).
- **Tree:** `sys_ipc_recv(ep) -> Result<usize, SysError>`
  (`crates/fjell-syscall/src/lib.rs`) is implemented via the generic
  `ecall2(nr, a0, a1, a2, a3)` helper, passing `0, 0` for `a2`/`a3` as
  though they were real inputs. For `IpcRecv` they are not inputs at all —
  the kernel writes `w0`/`w1` into them on delivery — and `ecall2` never
  mentions `a4`, `a5`, or `a6` in its asm operand list, so none of `w2`,
  `w3`, or the RFC-055 sender identity are declared as clobbered, despite
  the kernel writing all three on every successful delivery
  (`crates/fjell-kernel/src/cap/syscall.rs`'s `deliver()`). This is the
  *distinct* wrapper from `sys_ipc_recv_msg`, which declares all of these
  correctly and is what E-032's fix routes every service through instead.
- **Who is exposed:** `sys_ipc_recv` is called live today by `fjell-auditd`,
  `fjell-bootctl`, `fjell-configd`, and three sites across
  `fjell-neg-test`/`fjell-sample-service` — not a theoretical risk; the
  exact shape of bug that produced RFC-0.28-001's permanent hang, inside
  code this project calls a "wrapper" and therefore trusts without the
  per-site audit E-032's services just received.
- **How it surfaced:** RFC-0.28-002's own per-site audit of `fjell-syscall`,
  done to confirm the wrapper being routed to was actually correct rather
  than assumed so — one verified `IpcRecv` shape (`sys_ipc_recv_msg`) and
  one read of `ecall2`'s signature surfaced the gap in the other.
- **Not fixed here.** `fjell-syscall` is RFC-0.28-002's own explicit
  non-goal (D1/D2 are about *service*-side blocks calling *into* the
  wrapper crate, not about auditing the wrapper crate's own correctness),
  and fixing a public wrapper's contract is a decision about that contract,
  not a mechanical swap — recorded here rather than resolved unilaterally.
- **Widened 2026-09-08, while scoping RFC-0.28-004.** `ecall2` is worse than
  "Bug A's shape": it declares `a2`/`a3` as **plain inputs** as well as omitting
  `a4`–`a6`, so `sys_ipc_recv` carries **both** E-032 bug classes. And it is not
  the only casualty. **`sys_cap_inspect` (`lib.rs:671-695`) issues its syscall
  twice** — once through `ecall2`, then again in raw `asm!` to read the
  `rights`/`badge` the helper could not return — **and never checks the second
  call's status.** Since `schedule_next` runs after every trap (RFC-0.28-001),
  another task runs between the two `ecall`s as a matter of course; a revocation
  in that window leaves the function returning `Ok((kind, garbage, garbage))` to
  a caller asking a security question. Live at `fjell-proxy-text:53`.
- **Bounded scope, verified:** 27 call sites use `ecall2`; **exactly two** issue
  a syscall the kernel writes past `a1` for. The other 25 are correct today.
- **The shape of it.** Not two bugs — a helper layer whose contract is narrower
  than the ABI it fronts, which the crate routed around twice instead of
  widening. The comment at `lib.rs:674` is the tell: the author knew `ecall2`
  was insufficient and reached for a second `ecall`.
- **Why RFC-0.28-002 did not catch it:** `SYSCALL-CALLSITE-001` exempts
  `fjell-syscall` entirely, so the one place the register contract must be right
  is the one place nothing checks it.
- **Correction to the mechanism (RFC-0.28-004, 2026-09-08): it is not a race
  window, it is a wrong syscall number.** `SyscallNumber::CapInspect = 14`
  (`crates/fjell-abi/src/syscall.rs:32`); the second raw block issued
  `"li a7, 13"` — **`CapRevoke`**, not `CapInspect`, most likely a literal left
  stale when `CapRevoke` was inserted ahead of `CapInspect`'s current slot.
  **Demonstrated live, not reasoned about:** instrumented the one real caller
  (`fjell-proxy-text`) and ran `cargo xtask qemu-test m8` — `granted_rights`
  read `0x448` on every call, the *correct* `SEND|REPLY|INSPECT` value, with
  both accept and deny outcomes observed in the same run. It "works" because
  `DEMO_CAP_SLOT` correctly lacks `REVOKE`, so the mis-numbered call fails
  closed (`PermissionDenied`, which touches only `a0`) without disturbing
  `a2`/`a3` — leaving the *first* (correctly-numbered) call's real
  `rights`/`badge`, already written into those physical registers by
  `cap/syscall.rs:217-218`, sitting there to be read back by coincidence.
  **The scheduling-race mechanism this entry originally proposed does not
  apply as described:** a task's own register state is preserved in its own
  saved trap frame across a context switch, so another task running between
  the two `ecall`s does not, by itself, disturb this task's pending
  `a2`/`a3`. The actual defect is simpler and does not depend on scheduling
  at all — and worse in the direction that matters: a capability that *does*
  hold `REVOKE` would not get today's coincidence; it would be revoked, as a
  side effect of being inspected. No such caller exists today (checked
  `fjell-neg-test`'s two other call sites: one only checks `Ok`/`Err` on
  empty slots, the other deliberately tests a cap missing `INSPECT`, so the
  *first* call fails and the second's identity never matters).
- **The counts, re-derived once more:** "27 call sites" is a literal
  `grep -c "ecall2("` count that includes `ecall2`'s own definition (26 real
  calls) and does not separate `ecall0`/`ecall1`'s internal delegation (2,
  independently verified safe — the four syscalls reaching `ecall2` this way,
  `Yield`/`Exit`/`DebugWrite`/`CapDrop`, each write only `a0`) from the 24
  named `sys_*` functions. Of those 24, **2** write past `a1` — the same
  total, more precisely derived. A **third** instance of E-032's exact
  register-contract defect was found extending `SYSCALL-CALLSITE-001` into
  this crate (D3): `sys_ipc_call_words` never declared `a5` at all (not
  merely as a plain `in`), since `sys_ipc_reply` copies all four of `a2`-`a5`
  regardless of the original call's declared word count. Its one caller
  (`fjell-init`'s `BOOTSTRAP_COMPLETE`) discards the result entirely, so this
  was latent, not confirmed-firing. Fixed alongside the other two.
- **The audit-record count does not move — contrary to this entry's own
  prediction.** `CapInspect` has no `AuditKindInternal` variant and is never
  audited at all; the phantom second call's only audit line
  (`AuditKindInternal::CapRevoke`, `cap/syscall.rs:182`) sits *after* the
  `PermissionDenied` early return the mis-numbered call always took, so it
  was never reached either. Zero audit records before this fix, zero after —
  checked, not assumed, per the governing RFC's own explicit instruction not
  to adjust a moved count without reporting it as a finding.
- **Resolution:** **CLOSED** by **RFC-0.28-004**. `sys_cap_inspect` now
  issues one syscall, correctly numbered via the `SyscallNumber` constant
  rather than a literal; `sys_ipc_recv` now declares `a2`-`a6`; `SYSCALL-
  CALLSITE-002` (Gate 11's fifth check) enforces both inside `fjell-syscall`
  going forward. `sys_ipc_recv`'s long-term future (fix vs. remove) is
  escalated, not decided — see the governing RFC's answer document §5(c):
  a recommendation to migrate its three callers to `sys_ipc_recv_msg` and
  remove it, not a ruling.

## E-034 — four `send` helpers take a payload word the kernel has never carried

- **Claim:** `fjell-attestd::sxt_send(tag, w0)`,
  `fjell-diagnosticsd::send_tag(ep, tag, w0)`,
  `fjell-secure-transportd::send_tag(ep, tag, w0)` and
  `fjell-upgraded::send_sxt(tag, w0)` each take a data word and, by their
  signatures, send it.
- **Tree:** none of them ever has. The kernel's `build_msg`
  (`cap/syscall.rs:321`) reads the word count from `(raw >> 16) & 0xFF` of the
  tag; all four pass a bare tag with no count packed, so **zero words are
  copied** and the payload never reaches the receiver. The parameter is
  accepted, named, and dropped.
- **Not caused by RFC-0.28-002.** The defect predates it. What that line changed
  is that the word used to be placed in `a2` — where the kernel ignored it —
  and now is discarded explicitly, because the wrapper it swapped to cannot
  carry a word either. **The swap is bit-for-bit behaviour-preserving**, which
  the submission stated accurately and demonstrated over 16 clean runs.
- **What made this an erratum rather than a note.** The swap left `w0`
  genuinely unused, and `let _ = w0;` was added to each site to silence the
  compiler. That is defensible — a build carrying four permanent warnings is
  not a better record — but it removed **the only mechanical signal** that
  these four functions promise something they do not deliver, and
  `cargo xtask build` reports 0 warnings. The finding was documented honestly
  in RFC-0.28-002's answer document; an answer document is not derivable, and
  the same reasoning produced **E-024** when a live defect was disclosed only
  inside a closing erratum's text.
- **Nothing is broken today.** No reachable receiver reads these words. The
  hazard is the next person who writes one, reads the signature, and is
  silently given nothing.
- **Family:** **E-011** — a declaration describing behaviour that does not
  execute.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-08), `unscheduled`. Each
  discard now carries a comment naming this erratum, added in review. The real
  fix is to pack a word count and give these flows a receiver, or to delete the
  parameter — whichever, it is a behaviour decision, not a cleanup.~~ →
  **CLOSED** by **RFC-0.34-004**.

  > **Closed by RFC-0.34-004, 2026-10-13.** The parameter, deleted: all four
  > signatures (`sxt_send(tag)`, `send_tag(ep, tag)` ×2, `send_sxt(tag)`) no
  > longer take a data word, and every call site stopped passing one. Checked
  > first, with a control, whether any caller passed a value a receiver
  > genuinely reads (the RFC's own lean assumed all were dummies): **three of
  > the four categories are inert** — `diagnosticsd`'s `max_count`
  > (`fjell-auditd` never implements `AUDIT_QUERY` over IPC at all), `attestd`'s
  > `record_seq` (`secure-transportd` has no receive arm for `AttestPush`), and
  > every `SxtError` payload (every receiver branches on the reply tag, never a
  > payload word — `SXT_FAULTED` was `#[allow(dead_code)]` in two of three).
  > **One is not:** `upgraded`'s `channel_id` for `UpdateMetadataFetch`/`Close`
  > genuinely reaches a receiver that reads it and always finds `0` — a live,
  > independent defect (`fetch_update_index` has always returned `None` against
  > a real `secure-transportd`), pre-existing and unaffected by this change,
  > **named here rather than fixed**: carrying the word for real is an ABI
  > change to the tag packing, its own line, not this one (RFC-0.34-004 §C).
  > Also found and named, not fixed: `secure-transportd`'s receive loop polls
  > only `CAP_UPGRAD_EP`, never `CAP_DIAG_EP`/`CAP_ATTEST_EP`, so `attestd`'s and
  > `diagnosticsd`'s `OpenChannel`/`DiagPush`/`AttestPush` are unreachable by any
  > receiver today, independent of this erratum. Full detail in
  > `rfcs/answers/RFC-0.34-004-a-word-that-claims-an-authority-answer.md` §C.

## E-035 — the ABI baseline is never re-recorded, so additive drift accumulates silently

- **Claim:** `tests/abi/snapshot.json` is the record of the surface this project
  promises not to break, and Gate 4 verifies the tree against it.
- **Tree:** the baseline holds **413** items; the tree has **418**. Gate 4
  reports `Added: 5 (additive — OK)` and **PASSes**, correctly — additions do
  not break anyone. The five are `fjell-abi::service` consts added by
  RFC-0.28-001 and never baselined.
- **Nothing ever re-records it.** `docs/src/releasing/v0-release-cycle.md` does not
  mention the ABI snapshot at any point; the `0.27.0` cut did not touch it; the
  last regeneration was `40ea59b` (RFC-0.27-002), and that was a
  removal-plus-addition reconciliation, not a release step.
- **Why this matters even though the gate is green.** Removals and signature
  changes are still caught, so nothing is currently at risk. But the baseline
  stops describing any shipped release, `Added: N` grows monotonically into
  noise nobody reads, and **whenever someone finally regenerates, every
  accumulated addition is absorbed in a single unreviewed step** — which is
  exactly the hazard RFC-0.24-003 exists to prevent, arriving by patience
  instead of by mistake.
- **Found:** during the RFC-0.28-004 review. The implementation model reported
  the `Added: 5` while verifying its own ABI diff was clean, and correctly left
  it alone as out of scope.
- **Interim fix applied:** the release cycle now carries a step to re-record the
  baseline at each cut with the additions enumerated and justified before
  regeneration (`docs/src/releasing/v0-release-cycle.md`). **Nothing enforces
  that step** — which is why this is an erratum and not just a procedure edit.
  A `Gate 4`-adjacent check could assert `Added == 0` at a cut; that is an
  instrument change and carries RFC-v0.22-001's demonstration requirement.
- **Slipped 0.29 → 0.30** (architect, 2026-09-09), recorded rather than
  re-dated. `errata-tracking` refused the 0.29.0 cut on it. The *procedure* step
  was written at the 0.28.0 cut and has now been exercised twice — the 0.29.0
  cut reported `Added: 0, Removed: 0, Changed sig: 0` and regenerated nothing,
  because nothing had drifted. **What has not happened is the enforcement**, and
  that is what this erratum tracks: the step is still a paragraph in a document,
  not a check.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-08), tracked **0.29**.~~ →
  **CLOSED** by **RFC-0.30-002**.

  > **Closed by RFC-0.30-002, 2026-09-10.** §5 answered shape 1: `Gate
  > 4`/`fjell-abi-snapshot --verify` now fails whenever `Added != 0`, not
  > only on `Removed`/`Changed sig`. Cost argued, not assumed:
  > `tests/abi/snapshot.json` has been touched in 8 commits across this
  > project's entire 176-RFC history — the stable surface changes rarely,
  > so the gate is red only on the line that made the addition, closed by
  > the one command (`--generate`) that same line already needed. Full
  > argument, including why shapes 2 (cut-only) and 3 (version-stamped
  > baseline) were not built, in
  > `rfcs/answers/RFC-0.30-002-checks-that-name-themselves-answer.md`.
  >
  > **Demonstrated failing** (D5/R4) on a deliberately un-regenerated
  > baseline — a temp copy of the real, current `snapshot.json` with 3 real
  > current items removed, fed via `--snapshot`, no tracked file touched:
  > `Added: 3`, previously `Result: PASS`, now `Result: FAIL` naming all
  > three added items. Confirmed the old code passes the identical input
  > (`git stash` comparison).
  >
  > `docs/src/releasing/v0-release-cycle.md`'s "before criterion 6" step
  > rewritten from a cut-time task to a cut-time confirmation — the
  > enumeration now happens where an addition is made, not deferred to
  > whoever runs the cut.

## E-036 — T20's two-build reproducibility check has never been run

- **Claim:** `docs/src/security/threat-model-v1.md` §T20
  (*Reproducibility-failure-as-substitution*) states its defence as
  *"RFC-v0.10-003 (reproducible build gate). **Two-build SHA-256 digest
  comparison** (hardened from FNV-1a in RFC-v0.16-005, H-04)."*
- **Tree:** `tools/fjell-repro-check` has exactly two modes.
  `two_build_check` builds twice and compares — **it is invoked nowhere**
  (`git grep two_build_check` returns only its definition and its one internal
  call site inside `main`, reached only when `--skip-build` is absent).
  Every invocation in the repository passes `--skip-build`:

  | Caller | Mode |
  |---|---|
  | `crates/fjell-tools/src/main.rs:125` | `--skip-build` |
  | `crates/fjell-tools/src/test_all.rs:151` (tier 3b) | `--skip-build` |
  | release records `0.23.0`, `0.25.0`, `0.26.0`, `0.27.0` | `--skip-build` |
  | CI | **no repro job at all** — `grep repro .github/workflows/` is empty |

- **What `--skip-build` actually verifies**, and it is not nothing: the
  committed `prebuilt/*.bin` still hash to `tests/repro/baseline-digests.txt`.
  That catches a corrupted or stale committed binary. **It does not build
  anything**, so it cannot detect a build that fails to reproduce — which is
  the property T20 names and the word "reproducible" means.
- **The tier's label is honest** — `"Reproducible build (skip-build)"` — and the
  threat model's is not. The gap is in T20's defence line, not in the tier.
- **How it surfaced:** the owner asked whether `rust-toolchain.toml` was stale.
  It is not; checking what depends on it led here.
- **Family:** **E-023**/**E-027** — a specified mechanism that exists in code
  and is never invoked, with documentation asserting it runs.
- **Widened 2026-09-09, while scoping RFC-0.30-001, by running the check
  instead of reading about it.** This entry said the two-build comparison is
  never invoked. It is worse than that: **it could not fail if it were.**

  `two_build_check` runs `cargo xtask build`, hashes, runs `cargo xtask build`
  again, hashes, compares. **There is no clean between the builds and no
  separate target directory**, so the second build is an incremental no-op, the
  files are never rewritten, and the comparison is between a file and itself:

  ```
  fjell-repro-check: build 1 / 2 …
      Finished `release` profile [optimized] target(s) in 0.41s
  fjell-repro-check: build 2 / 2 …
      Finished `release` profile [optimized] target(s) in 0.40s
  fjell-repro-check: PASS (30 artefacts identical)
  ```

  Neither build compiled anything, and the tree was unchanged afterwards. This
  is **`ci-proptest`'s shape** (RFC-0.24-002 Slice 6) — a gate named for a
  comparison that compares nothing.
- **And neither mode covers the kernel.** `DEFAULT_TARGETS` is the kernel ELF
  plus `prebuilt/`, so the two-build path collects **30** artefacts.
  `tests/repro/baseline-digests.txt` holds **29**, every one a `prebuilt/*.bin`.
  **The kernel binary is in no baseline** — collected by one code path, absent
  from the other, mentioned by neither.
- **What `--skip-build` is worth, stated fairly:** it catches a committed
  prebuilt rebuilt without re-recording, which is a real incident this project
  has had. It is a **staleness check on committed artefacts**, and T20 claims a
  reproducibility check.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-08; widened 2026-09-09),
  tracked **RFC-0.30-001**. That RFC settles T20's text regardless of whether a
  real two-build check proves affordable — a threat model naming a defence that
  cannot fail is worse than one naming none. Either
  run the two-build check somewhere real (it is slow, which is presumably why it
  never was) or correct T20's defence line to describe what is actually done.
  **Correcting the claim is a legitimate outcome** — a weaker defence honestly
  stated beats a stronger one nothing performs.~~ → **CLOSED** by
  **RFC-0.30-001**.

  > **Closed by RFC-0.30-001, 2026-09-09.** The "it is slow" guess above was
  > never measured and was wrong: `fjell-repro-check`'s `two_build_check` now
  > runs a scoped `cargo clean --release --target riscv64gc-unknown-none-elf`
  > immediately before each build, and a genuine two-build run costs **on the
  > order of 4–7 seconds total** (measured twice, 2026-09-09; see
  > `RFC-0.30-001-reproducibility-that-reproduces-answer.md` §R1). It runs in
  > CI on every push now (`ci-repro-check`), not nowhere.
  >
  > *Corrected 2026-09-12 (E-041): that job has never succeeded. Every CI job that builds services fails at `-Z build-std` because Ubuntu's apt `rust-src` ships no `library/Cargo.lock`; the workflow has had one green run in 152, on 2026-05-05.* The check itself is real and its local
  > demonstrations stand; the CI half of this closure was never true.
  >
  > **The build is, as measured, reproducible.** Two independent runs — each
  > preceded by its own clean — produced bit-for-bit identical output across
  > all 30 artefacts (kernel ELF + 29 service prebuilts), confirmed twice.
  > Also checked, out of caution: building the identical commit from a
  > *different absolute checkout path* (the classic embedded-build-path
  > hazard) — also identical, ruling out that specific cause for this
  > toolchain/profile combination.
  >
  > **The check's sensitivity was demonstrated, not assumed:** forcing a
  > differing `-C metadata` value for the `riscv64gc-unknown-none-elf` target
  > only (`CARGO_TARGET_RISCV64GC_UNKNOWN_NONE_ELF_RUSTFLAGS`, no source
  > touched — kernel/service source stayed off-limits per this line's
  > Non-goals) reproduced the exact failure mode this project has already
  > seen once (RFC-v0.16-005 H-04: `-C metadata` moving digests on a version
  > bump). Run through the actual fixed comparison code (not a synthetic
  > harness): 14 of 29 service prebuilts differed, correctly reported `FAIL`.
  >
  > **The kernel's coverage:** `DEFAULT_TARGETS` already included the kernel
  > ELF alongside `prebuilt/`, so the real two-build check has always covered
  > it (30 artefacts, re-derived and confirmed correct this time); this was
  > never stated anywhere, which is now fixed (T20, this entry,
  > `v1-limitations.md`). `--skip-build`'s committed baseline stays
  > services-only, unchanged, and unable to include the kernel — it isn't a
  > committed artefact, so there is nothing there to record a baseline
  > digest of. Two checks, two different, now-honestly-scoped claims.
  >
  > **T20 corrected** to state exactly this: genuinely independent builds,
  > same-machine only (E-037 still open for cross-machine), 30 artefacts, run
  > in CI every push. *(The "run in CI" clause corrected 2026-09-12 — E-041.)*

## E-037 — the toolchain is declared in twenty-two places and recorded nowhere

- **Claim:** builds are reproducible from the pinned toolchain.
- **Tree:** the toolchain is declared in **two** places that cannot see each
  other, and neither is recorded alongside the artefacts it produced:

  | Where | What |
  |---|---|
  | `rust-toolchain.toml` | `channel = "1.91"`, `rust-src`, `riscv64gc-unknown-none-elf` |
  | `.github/workflows/ci.yml:33-55` | `apt-get install rustc-1.91 cargo-1.91`, symlinked into `PATH`, with `rust-src` hand-added in one job |

  **CI never reads `rust-toolchain.toml`** — it bypasses rustup entirely — so
  the file governs local builds only, and CI hand-maintains the same intent
  separately. E-015's family.
- **`channel = "1.91"` floats.** It matches any `1.91.x`; the machine that
  produced the current baseline ran `1.91.1`. A patch bump changes codegen and
  therefore digests, exactly as the workspace version does through `-C metadata`
  (0.24.0's release record).
- **Nothing records which toolchain produced the baseline.**
  `tests/repro/baseline-digests.txt` is digests and a header line; the trust
  report does not carry a toolchain either. So a digest mismatch on another
  machine is indistinguishable from a real reproducibility failure.
- **Why this has never bitten:** **E-036** (now **CLOSED** by RFC-0.30-001) — at
  filing time, the two-build check never ran, and `--skip-build` compares
  committed files to a baseline recorded from those same files on the same
  machine. The two errata insulated each other. **This is only partly fixed by
  E-036's closure**: the real two-build check now runs in CI *(it does not —
  E-041, 2026-09-12: the job has never succeeded)*, but each CI run
  is itself one machine building twice — nothing here yet compares digests
  *across* two different machines/toolchains, so a toolchain-driven drift is
  still exactly as invisible as before. E-037 remains open on its own merits.
- **The apt toolchain cannot build this product at all (E-041, 2026-09-12).**
  Ubuntu 24.04's apt `rust-src` ships no `library/Cargo.lock`, so `-Z
  build-std` fails in every CI job that builds a service, and has since the
  first such job was added. CI's "independence" from `rust-toolchain.toml`,
  which RFC-0.30-003 §7 credited with containing the 1.98.1 drift, is
  coincident with CI's inability to build the kernel. **Shape 1 — rustup in
  CI — is therefore not survivor 1's successor; it is a precondition of CI
  doing anything this erratum is about.** `rustup` is already on the runner
  (`ci.yml:442,549,589`).
- **`rust-toolchain.toml` is not the defect and must not be removed.** It is
  load-bearing: `-Z build-std=core,compiler_builtins`
  (`crates/fjell-tools/src/qemu.rs:63,107`) requires `rust-src`, and the RISC-V
  target comes from it. The defect is that it is one of two declarations and
  that neither is captured with the output.
- **Changed 2026-09-09: the file was removed** (`4cebbc4`), to clear a VS Code
  warning that the pinned toolchain was *"too old for the extension shipped
  rust-analyzer."* The stated reason for it being safe — *"`Cargo.toml` had
  already pointed MSRV to 1.91"* — **does not hold: there is no `rust-version`
  field anywhere in the workspace.** `git grep rust-version -- '*.toml'` returns
  nothing.
- **What that changed, precisely.** The erratum's "declared twice" is now
  "declared once, in CI only":

  | | Before | After |
  |---|---|---|
  | CI | `apt-get install rustc-1.91 cargo-1.91 rust-src` | unchanged — **CI is unaffected** |
  | Local | `rust-toolchain.toml`: channel, `rust-src`, target | **nothing** |
  | MSRV | none | none |

  `crates/fjell-tools/src/qemu.rs` builds with `-Z build-std=core,compiler_builtins`
  under `RUSTC_BOOTSTRAP=1`, which **requires the `rust-src` component**. This
  machine still builds because `rust-src` was installed while the file existed;
  a fresh clone has nothing that installs it and nothing that says it is needed.
- **So the defect moved rather than closed.** It is no longer two declarations
  that can drift; it is one declaration that covers CI and a local setup with no
  declaration at all, and still no record of which toolchain produced any
  artefact.
- **The narrower fix for the warning that prompted this** is adding
  `rust-analyzer` to the toolchain file's `components`, which makes the
  extension use the toolchain's own server instead of its shipped one. Untested
  here — the architect cannot exercise the extension — and offered as the option
  that would have kept both properties, not as a correction to the owner's call.
- **Restored 2026-09-09**, at the owner's direction, after the removal was found
  to have silently moved local builds from **1.91.1 to 1.98.1** — seven minor
  versions — changing **24** of the 29 committed prebuilt binaries and turning
  `repro-check` red. Discovered only because the architect happened to rebuild
  while checking the removal was safe. **This is the erratum's own predicted
  failure mode, realised within a day.**
- **`rust-version = "1.91"` added** to `[workspace.package]` — the field the
  removal was believed to rely on, which had **never existed**. It is recorded
  as a *verified floor*, not a bisected minimum: the project is known to build on
  1.91 and on 1.98.1, and the true minimum has never been determined.

  > **Correction, architect, 2026-09-12.** That field was added and **reached
  > no crate**. `[workspace.package]` entries are inherited only by crates
  > that opt in with `rust-version.workspace = true`, and none did:
  > `cargo metadata` reported `rust_version: None` for every package in the
  > workspace, including both published crates, for the three days this
  > entry has claimed the field was added as a fix. A declaration that
  > exists and does nothing is this erratum's own subject, committed inside
  > the entry that names it — and it was mine.
  >
  > **Fixed the same day:** `rust-version.workspace = true` added to
  > `crates/fjell-abi` and `crates/fjell-os`, the two crates this project
  > actually publishes, where a floor is a promise to a consumer rather than
  > decoration. `cargo metadata` now reports `rust_version: 1.91` for both.
  > The floor remains *verified-at*, not bisected — nobody has established
  > that 1.91 is the minimum, only that the project builds there.
- **The version is declared in five places, not two.** Bumping it is a scoped
  piece of work, not an edit:

  | Site | What it says |
  |---|---|
  | `rust-toolchain.toml` | `channel = "1.91"` |
  | `.github/workflows/ci.yml` | `apt-get install rustc-1.91 cargo-1.91`, in several jobs |
  | `docs/src/releasing/release-checklist.md:25` | `rustc --version \| grep "1.91"` — **a verification step** |
  | `docs/src/internals/local-development.md:7,21` | documented prerequisite, `rustup toolchain install 1.91` |
  | `Cargo.toml` | `rust-version = "1.91"` (added today) |

  Two of those are checks that would go on asserting 1.91 after a bump. And CI
  installs from **apt on ubuntu-24.04**, which does not carry a current rustc —
  so bumping CI means changing its install method to rustup, not editing a
  number. **E-015's family, in the project's own toolchain declaration.**
- **The channel still floats within `1.91.x`.** Restoring verbatim kept that
  deliberately: pinning an exact patch is a behaviour change, and it belongs
  with the bump rather than smuggled into a restore.

  > **Measured for the owner's question, 2026-09-12** — *"why pin at 1.91.1
  > rather than something newer?"* The declared channel `1.91` currently
  > resolves to `1.91.1 (ed61e7d7e 2025-11-07)`, **ten months and seven
  > minor versions behind** the current stable `1.98.1 (48a229cea
  > 2026-09-01)`. Probed rather than assumed, each with a positive control:
  > the **kernel** checks clean on 1.98.1 under `-Z build-std`
  > (`cargo +1.98.1 check -p fjell-kernel --target riscv64gc-unknown-none-elf`,
  > 0 errors), and **all 22 host packages** in `ci-check`'s list check clean
  > on 1.98.1 and on 1.91.1 alike. The 2026-09-09 incident is corroborating
  > evidence that the full build succeeds there: it rebuilt the prebuilts
  > without a compile error.
  >
  > *Figure corrected 2026-09-12, while writing RFC-0.31-003's handoff, and
  > **the correction was itself wrong** — re-corrected the same day at that
  > RFC's review. The tree holds **29** prebuilts (verified at `4cebbc4`,
  > `0.29.0` and `0.30.0`; the repro baseline has 29 entries), and this
  > entry's original **24** was not a miscount of that total: it was the
  > number that **changed**. RFC-0.31-003 measured the identical
  > 1.91.1 → 1.98.1 transition and found exactly 24 of 29 moved, the five
  > unchanged being 32–54 byte stubs. Total and changed-set are different
  > quantities, and the morning's correction made one replace the other
  > everywhere it appeared. The implementer caught it by measuring rather
  > than inheriting the figure.*
  >
  > *A first probe of the host crates used `--workspace --exclude
  > fjell-kernel` and reported 43 errors on 1.98.1. The control found 35 on
  > 1.91.1 from the same command: it was compiling RISC-V `asm!` crates for
  > the host, and proved nothing about either toolchain. Recorded because
  > the count looked like a finding.*
  >
  > **What is still unverified is behaviour, not compilation** — no QEMU
  > tier has run against a 1.98.1-built kernel, and the committed
  > prebuilts, the repro baseline and every evidence log were produced at
  > 1.91.1. That is what a bump line has to establish, and it is why the
  > bump is a line rather than an edit.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-08; updated 2026-09-09),
  tracked **RFC-0.30-003** (scoped 2026-09-10). Closing it means one
  declaration, an exact pin, and a record of which toolchain produced each
  artefact. Whatever closes it must state where `rust-src` and the target come
  from for a fresh clone, and record the toolchain with the artefacts.~~ →
  **ACCEPTED**, two survivors named, by **RFC-0.30-003**.

  > **Correction, architect, 2026-09-10, while scoping RFC-0.30-003.** Two of
  > this entry's own figures are wrong, both measured directly for the RFC.
  > **It is twenty-two places, not five:** `.github/workflows/ci.yml` carries
  > the same apt-install-and-symlink block in **17 of its 19 jobs**, and the
  > entry missed `docs/src/tutorials/quick-start.md` — the install instruction
  > a new user actually follows, which additionally names `rust-1.91-src` where
  > CI names `rust-src`. **And one of them is a check, not two:** only
  > `docs/src/releasing/release-checklist.md:25`'s `rustc --version | grep "1.91"`
  > asserts the version; the rest declare or describe it. A third thing this
  > entry never said: most occurrences of `1.91` in the tree are **historical
  > records** (release notes, handoffs, the changelog) that are correct as
  > written and must not move on a bump — which is why "one declaration" is
  > harder here than the entry implies. See RFC-0.30-003 Findings 1-3.

  > **Dispositioned by RFC-0.30-003, 2026-09-10.** §7 chose shape 3 — a new
  > `toolchain-declarations` subcheck comparing `rust-toolchain.toml`'s
  > `channel` against the other 21 live sites — over shape 1 (rustup in
  > CI), on a reason neither the RFC nor the handoff gave: **CI's
  > independence from `rust-toolchain.toml` contained the 1.91→1.98.1
  > incident to local builds.** (Corrected at review: CI did not *detect*
  > the drift — `repro-check` did, locally, against the committed
  > baseline. CI's independence bought containment, not detection.) Making CI read that file too would make
  > the *next* accidental removal silently drift CI as well, not catch it —
  > shape 1 would have reintroduced this erratum's own failure mode one
  > layer up, not removed it. Full argument:
  > `rfcs/answers/RFC-0.30-003-a-toolchain-that-records-itself-answer.md`.
  >
  > **D1/D2 built.** All three artefact-producing paths now record the
  > *observed* toolchain (`rustc -vV`'s `release`/`commit-hash`/`host`/
  > `LLVM version`, via one shared `fjell_consistency_check::toolchain`
  > function) — never the declared one, per D2. `tests/repro/
  > baseline-digests.txt`'s header, `tests/evidence/**/*.provenance.txt`'s
  > new required `toolchain` field (7 pre-existing files backfilled with an
  > honest `unknown (predates this field; not recoverable)`, per the
  > handoff's explicit instruction not to guess), and `trust-report.txt`'s
  > new `Toolchain :` line.
  >
  > **Demonstrated failing, both required inputs (D6):** a baseline
  > hand-edited to record a different toolchain than the one currently
  > running now prints an explicit "this mismatch may be toolchain drift"
  > note on a digest mismatch, where before there was no attribution at
  > all — the exact gap Finding 5 named. And bumping `rust-toolchain.toml`
  > alone (leaving the other 21 sites at `1.91`) makes
  > `toolchain-declarations` fail, naming every site that disagrees; both
  > demonstrations reverted, `git status` empty.
  >
  > **Does not close, honestly.** E-037's own bar was "one declaration, an
  > exact pin, and a record." Shape 3 delivers the record in full and turns
  > the one-declaration problem into a checked invariant, but two survivors
  > remain, named rather than smoothed over:
  > 1. **Still 22 places to edit at a bump** — shape 3 makes a left-behind
  >    site loud, it does not make one impossible. Consolidation (shape 1
  >    or 2) is a named successor line, not this one.
  > 2. **The channel still floats within `1.91.x`.** Argued in the answer
  >    doc — probably worth pinning eventually, given this project has now
  >    been bitten by a version move twice, but the cost (every upstream
  >    patch becomes a deliberate edit) has not been weighed with the care
  >    the decision deserves. D5's instruction stood: argue it, do not do
  >    it here.
  >
  >    **Found at review, 2026-09-10:** pinning is not a one-line change,
  >    because it collides with survivor 1's own gate. `channel = "1.91.1"`
  >    makes `toolchain-declarations` **fail on a correct tree** — Ubuntu's
  >    apt carries `rustc-1.91`, never `rustc-1.91.1`, so CI can never name
  >    a patch-level version while it installs from apt. Whoever pins must
  >    decide then whether the CI comparison drops to major.minor (a real
  >    asymmetry between rustup channels and apt package names, not a
  >    weakened predicate) or whether CI's install method changes with it —
  >    which is shape 1, survivor 1's own successor. The two survivors are
  >    therefore coupled, and closing either alone is harder than it looks.
  >    Asserted by
  >    `an_exact_patch_pin_currently_fails_against_apts_major_minor_packages`
  >    so the collision is a deliberate edit rather than a surprise.
  >
  >    **Corrected 2026-09-12, scoping RFC-0.31-003.** RFC-0.31-002 recorded
  >    this collision as resolved, because `ci.yml` no longer names an apt
  >    package. **True of `ci.yml`, false of the tree.**
  >    `docs/src/tutorials/quick-start.md` still reads `sudo apt install
  >    rustc-1.91 cargo-1.91 …`, and `toolchain-declarations` compares
  >    documentation sites to the anchor exactly — so a pin at `1.98.1`
  >    would demand `rustc-1.98.1`, a package that cannot exist. **The
  >    collision moved from `ci.yml` to `quick-start.md`; it did not go.**
  >    The replacement test `an_exact_patch_pin_no_longer_collides_with_ci`
  >    uses the fixture `sudo apt install rustc-1.91.1 cargo-1.91.1` — an
  >    apt invocation that would fail. It proves the gate accepts an exact
  >    pin, not that the tree can have one.
  >
  >    **Worse, and live today:** that apt line is the path **E-041** proved
  >    cannot `-Z build-std` (Ubuntu's `rust-src` ships no
  >    `library/Cargo.lock`). The quick start tells a new reader to install
  >    a toolchain that cannot build this project, producing the exact error
  >    that kept CI red for four months. E-041 was closed on CI going green;
  >    its cause was never removed from the tutorial. RFC-0.31-003 moves the
  >    quick start to rustup, which fixes both at once.
  >
  > `Cargo.toml`'s `rust-version` floor and the Verus/`nightly` toolchains
  > are named (Finding 4) and explicitly not folded into the drift gate —
  > a floor is not a mirror, and unifying either was never this line's
  > Non-goal to take on.

  > **Survivor 1 CLOSED; survivor 2 survives, re-stated — RFC-0.31-002,
  > 2026-09-12.**
  >
  > **~~Still 22 places to edit at a bump~~ → five.** `ci.yml`'s seventeen
  > hand-copied apt blocks are gone; every job that needs a toolchain uses
  > `.github/actions/toolchain`, which reads `rust-toolchain.toml` and
  > nothing else. The five that remain are `rust-toolchain.toml` itself —
  > the declaration, which is not a duplicate of anything — and the four
  > sites a *human* reads and types by hand:
  > `docs/src/internals/local-development.md` (the prerequisite table row
  > and the `rustup toolchain install` line),
  > `docs/src/tutorials/quick-start.md`'s apt line, and
  > `docs/src/releasing/release-checklist.md`'s `rustc --version | grep` check.
  > Those four are still compared against the channel by
  > `toolchain-declarations`, unchanged. A bump is now one declaration plus
  > four documentation edits that a gate names if you forget them, against
  > twenty-two sites of which twenty-one were machine instructions.
  >
  > **Survivor 2 — the channel still floats — is not closed, and E-037
  > therefore does not close.** E-037's own bar was *"one declaration, an
  > exact pin, and a record."* The record arrived with RFC-0.30-003; the
  > one declaration arrives here; **the exact pin has still not been
  > taken**, `channel = "1.91"` still matches any `1.91.x`, and the
  > cross-machine digest comparison this erratum is ultimately about is
  > still performed nowhere. Two of three is not three.
  >
  > **What did change about survivor 2: it is now a free decision.** The
  > 2026-09-10 review found that pinning collided with survivor 1's own
  > gate — `channel = "1.91.1"` made `toolchain-declarations` fail on a
  > correct tree, because Ubuntu's apt carries `rustc-1.91` and never
  > `rustc-1.91.1`. **That collision is gone.** `ci.yml` names no apt
  > package now, and rustup accepts an exact patch channel, so the
  > asymmetry between rustup channel names and apt package names has no
  > remaining point of contact with this project. The two survivors were
  > recorded as coupled; closing survivor 1 uncoupled them. Pinning is now
  > a decision about pinning alone — its real cost (every upstream patch
  > release becomes a deliberate edit) against its real benefit — and it is
  > still not this line's to take (RFC-0.31-002 Non-goals).
  >
  > The test that asserted the collision is replaced by
  > `an_exact_patch_pin_no_longer_collides_with_ci`, which asserts the
  > opposite and would fail if an apt block ever came back.

  > **CLOSED — RFC-0.31-003, 2026-09-12.** `channel = "1.98.1"`. All three
  > of this erratum's own closure conditions — *"one declaration, an exact
  > pin, and a record"* — are now met: the record by RFC-0.30-003, the one
  > declaration by RFC-0.31-002, the exact pin here.
  >
  > **The collision had not gone; it had moved, and survivor 2 could not be
  > closed until it was found.** RFC-0.31-002's review recorded pinning as
  > free because `ci.yml` no longer named an apt package and the gate's test
  > passed. Both true, and the conclusion was still wrong:
  > `docs/src/tutorials/quick-start.md` still read `sudo apt install
  > rustc-1.91 …`, and `toolchain-declarations` compares every documentation
  > site to the channel **exactly**, so a patch-level pin would have demanded
  > `rustc-1.98.1` — a package Ubuntu cannot ship. The test that certified
  > the collision gone used the fixture `sudo apt install rustc-1.91.1
  > cargo-1.91.1`, an apt invocation that has never been runnable: it proved
  > the *gate* accepted a pin while asserting a *tree* that could not exist.
  > RFC-0.31-003 moved the quick start to rustup first (R2, its own commit),
  > which fixed a live defect independently — that page had been telling
  > every first-time reader to install the one toolchain E-041 proved cannot
  > build this project — and only then was the pin possible.
  >
  > **What the pin was taken *at*, and why that was a second decision.**
  > `1.91` resolved to a compiler from 2025-11-07: ten months and seven minor
  > versions behind stable. Pinning there would have frozen a gap nobody had
  > chosen. Pinned at **1.98.1**, current stable, verified by a 24-tier QEMU
  > pass and a fully green CI run (`34695574958`, 34 jobs) rather than by
  > compilation alone.
  >
  > **Twenty-two declaration sites are now five**, of which four are
  > documentation a human types and all five are gated. A version bump is one
  > declaration plus four documentation edits that a check names if you miss
  > one — demonstrated by bumping the channel with the doc sites left behind
  > and watching all four be named.
  >
  > **What does not come with this closure, stated so it is not lost.**
  > Cross-machine reproducibility is still compared nowhere: every digest this
  > project has ever recorded was produced on one machine, and this erratum
  > had been carrying that disclosure. It is **not** a surviving instance of
  > E-037 — E-037 was "declared in twenty-two places and recorded nowhere",
  > and no claim of cross-machine reproducibility exists anywhere in this
  > project to be contradicted. It stays a disclosed non-claim in
  > `docs/src/releasing/v1-limitations.md`, now stated on its own rather than
  > inside this entry's parenthesis, so closing E-037 does not quietly retire
  > it. Likewise the true MSRV minimum remains undetermined (RFC-0.31-003 R6:
  > the floor is now verified at exactly `1.91.0` rather than assumed, but
  > verified is not bisected).
  >
  > **And the pin's own cost is now instrumented.** An exact pin converts
  > silent drift into silent staleness — the same ten-month gap can recur
  > with nobody deciding. Release-cycle **exit criterion 10** records the pin,
  > current stable and the gap at every cut, and more than three minor
  > versions behind blocks the tag or takes an accepted-risk statement
  > (RFC-0.31-003 §7).

## E-038 — four subchecks fail without naming themselves when an RFC folder is absent

- **Claim:** `consistency-check` reports which subcheck failed and why.
- **Tree:** when `rfcs/accepted/` does not exist, **`rfc-status-folder`,
  `errata-tracking` and `doc-counts` produce no output at all** — not a failure
  line, not an error, nothing. They vanish from the results list, and the run
  ends on a bare `consistency-check: FAIL` with no indication of which of the
  ten subchecks failed or what was wrong.
- **How it surfaced:** the `0.28.0` cut. All five 0.28 RFCs moved to `done/`
  together, emptying `rfcs/accepted/` for the first time; git does not track
  empty directories, so the folder vanished from a fresh clone. The clean-clone
  verification step caught it **before the tag** — the working tree was green
  throughout.
- **Fail-closed on the aggregate, silent on the diagnosis.** The overall result
  is `FAIL`, so nothing ships broken. But a reader gets no name, no path and no
  reason, and the three checks that would have said "`rfcs/accepted/` is
  missing" are exactly the three that cannot speak.
- **This is the third discovery of one property of git.** `proposed/` emptied at
  `d5edf31` and turned Gate 12 red for every clone; `archive/` was given a stub
  by RFC-0.25-002 R1 for the same reason; `accepted/` has now done it a third
  time. Each was fixed with a keeper file and none of the three fixes prevented
  the next.
- **Corrected 2026-09-09, while scoping RFC-0.30-002, by reproducing it.** This
  entry says *three* subchecks emit *no output at all*. **Both halves are
  wrong.** Moving `rfcs/accepted/` aside and running the tool shows **four**
  affected — `rfc-status-folder`, **`handoff-status`**, `errata-tracking`,
  `doc-counts` — and three of them do print a `consistency-check: cannot read …`
  line. What none of them prints is a **result line naming itself**, which is the
  format every passing subcheck uses and the thing a reader scans for. The
  aggregate ends `consistency-check: FAIL` with no `<name>: FAIL` anywhere.
  `handoff-status` is the one this entry never named.

  > **Correction, RFC-0.30-002 R2, 2026-09-10.** The paragraph above (and the
  > RFC's own §0.1 reproduction) says `handoff-status` "really is silent —
  > header and nothing else." **Reproduced directly against two real
  > commits — the one that filed E-038 and the one immediately before this
  > RFC — and that is not what happens either time.** At the E-038 filing
  > commit it **passes** (`handoff-status: PASS (23 handoffs checked)`) with
  > `rfcs/accepted/` missing entirely, because no live handoff's Governing
  > RFC link happened to resolve into that folder at that moment. At the
  > commit immediately before this RFC, it **fails with a real, if unnamed,
  > message** (`... links to governing RFC ... which could not be read`),
  > because by then one did (RFC-0.30-001's). Neither is silence. The first
  > is worse: unlike the other three, which enumerate
  > `rfcs/{proposed,accepted,done}` directly and so notice a missing one
  > unconditionally, `handoff-status` only ever touched them incidentally —
  > through whichever RFC a handoff happened to cite — so right after a cut,
  > the exact moment `rfcs/accepted/` is emptiest, it could pass while blind
  > to the very thing it was supposed to notice. Fixed by making it check
  > all three lifecycle folders directly, same as the others, independent of
  > which RFCs currently have handoffs.
- **Interim fix applied:** `rfcs/accepted/README.md`, matching the existing
  keepers, added during this cut. **The silence is not fixed** — that is what
  this erratum tracks.
- **Two candidates.** A subcheck that cannot read a required directory should
  say so by name. And a keeper-file check would close the family rather than its
  third instance — the same "close the class, not the case" argument
  RFC-0.28-002 made for `a6`.
- **Slipped 0.29 → 0.30** (architect, 2026-09-09), recorded rather than
  re-dated. `errata-tracking` refused the 0.29.0 cut on it. RFC-0.29-002
  repaired seven literal-matching predicates and did not touch this one: three
  subchecks still emit **no diagnostic at all** when an RFC folder is absent.
  The keeper files added at 0.28.0 mean the condition is unlikely to recur, which
  is precisely why it stayed unfixed — and why it will stay unfixed until
  something forces it.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-08), tracked **0.29**.~~ →
  **CLOSED** by **RFC-0.30-002**. Text corrected in place above: it is
  **four** subchecks, not three, and none of the four fails to speak — what
  none of them does is name itself.

  > **Closed by RFC-0.30-002, 2026-09-10.** `read_file`/`read_dir_named`
  > (`tools/fjell-consistency-check/src/main.rs`) now take the calling
  > subcheck's own name and print `<name>: FAIL — <reason>` on any I/O
  > failure, replacing the generic `consistency-check: cannot read ...`
  > shape. Applied everywhere that shape appeared in this crate — not only
  > the four named here. The sweep reaches **all ten** subchecks: the six
  > beyond this erratum — `doc-links`, `version-currency`, `syscall-surface`,
  > `evidence`, `standards-mapping` and `errata-limitations` — each had at
  > least one unnamed early-failure message of their own, undemonstrated only
  > because their specific inputs were not the ones this reproduction happened
  > to break. D2's "fix the class" reached all of them, since the mechanism
  > already did once built.
  >
  > **`handoff-status` fixed on its actual defect** (see the correction
  > above, not the one originally filed): it now enumerates
  > `rfcs/{proposed,accepted,done}` directly before touching any handoff, so
  > a missing lifecycle folder fails unconditionally rather than only when
  > some handoff's link happens to route through it.
  >
  > **Demonstrated** (D5/R4): `mv rfcs/accepted /tmp/... && cargo run -p
  > fjell-consistency-check -- --all` now shows all four —
  > `rfc-status-folder`, `handoff-status`, `errata-tracking`, `doc-counts` —
  > reporting `<name>: FAIL — cannot read rfcs/accepted: ...`. Isolated
  > further: with the two live handoffs that reference `rfcs/accepted/`
  > *also* moved aside (simulating the true post-cut state, no live handoff
  > routing through it at all), `handoff-status` still correctly fails —
  > confirming the blind-pass defect, not just the naming defect, is fixed.
  > Folder and handoffs restored; `git status` empty both times.

## E-039 — the architect has performed the implementer's role at every cut for five releases

- **Claim:** `docs/src/releasing/v0-release-cycle.md`'s Roles table assigns the
  release cycle's work:

  | Step | Owner | Architect | Implementer |
  |---|---|---|---|
  | Verify exit criteria | I | **A** | **R** |
  | Produce the release record | I | **C** | **R** |
  | Apply the tag | A | C | **R** |

  Read as RACI, the **implementer is Responsible** for verifying exit criteria
  and producing the release record; the architect is *Accountable* and
  *Consulted* respectively.
- **Practice:** the architect has been Responsible for all of it. Every release
  record from `0.25.0` to `0.29.0` reads **"Prepared by: architect"** — five
  consecutive releases. The architect has bumped the versions, rebuilt, deleted
  and re-recorded the repro baseline, run the tiers and gates, written the
  CHANGELOG entry, corrected documents under criterion 8, moved RFCs to `done/`,
  rescheduled slipped errata, and staged and committed the cut.
- **The cost is not tidiness. It is that the cut is the only work in this
  project nobody reviews.** Every change the implementation model makes is
  reviewed by the architect before it lands. Changes the architect makes at a
  cut land unreviewed, and they have not been defect-free:
  - `0.27.0` — a `git add` naming a path `git mv` had already moved aborted on
    the pathspec and staged nothing; the acceptance took four commits and was
    pushed broken twice before being noticed.
  - `0.28.0` — moving all five RFCs to `done/` emptied `rfcs/accepted/`, which
    git then dropped from every fresh clone, turning `consistency-check` red for
    anyone cloning. Caught only because the architect chose to run a clean-clone
    check that no procedure requires.
  - `0.29.0` — two documents corrected under criterion 8 with nobody checking
    the corrections.
- **Why it drifted:** **there is no handoff for the release cycle.** Every RFC
  has one, written by the architect and handed to the implementer. The cut has
  none, so it has been done by whoever was holding it.
- **A contributing gap:** the Roles table uses `A`/`R`/`C`/`I` and **the legend
  is defined nowhere** in the cycle document or in RFC-v0.21.3-002. The
  conventional reading is unambiguous, but a table whose key is absent is easy
  to read past.
- **Found:** the owner asked, at the `0.29.0` cut, whether it was right for the
  architect to do the preparation rather than hand part of it over. It is not
  what the cycle says.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-09), `unscheduled`.~~ →
  ~~**ACCEPTED**, tracked **0.30** — the cut itself (owner decision,
  2026-09-10):
  *"make work of dev team and handoffs for it if necessary and reasonable."*~~
  → **CLOSED** at the **0.30.0** cut, on the architect's review of it
  (2026-09-12).

  > **Closed 2026-09-12.** The 0.30.0 cut was executed by the implementer
  > from `docs/src/releasing/release-handoff.md` and reviewed by the architect —
  > the first release in this project whose preparation anyone checked. The
  > cut's own record and CHANGELOG reported, correctly and without resolving
  > it, that `errata-tracking` refused the cut on this very entry: committing
  > the release record is what makes milestone 0.30 count as shipped, and
  > this entry was tracked to 0.30 and still ACCEPTED. That is property 2
  > firing as designed, and the implementer left the disposition to the
  > review rather than closing an erratum about themselves. This is that
  > review, and the evidence is the one the entry's own text named.
  >
  > **What reviewing the cut found**, which is the argument for having done
  > it: under exit criterion 8 the threat model's T20 row still read "the
  > toolchain is not yet recorded (E-037)" two days after RFC-0.30-003 had
  > recorded it on every artefact — a stale row no gate can see, corrected.
  > Two "ten subchecks" phrasings in `v1-limitations.md` that had become
  > present-tense-wrong when the eleventh subcheck landed, corrected. And
  > the implementer found a cycle defect from the inside: the written order
  > ran exit criterion 6 before the release record existed, so a refusal
  > caused by the record's own commit could not be seen — the clean-clone
  > check caught it instead. The handoff now re-runs criterion 6 after the
  > record lands.
  >
  > One trap-6 instance occurred and was self-reported: three `git mv`
  > renames rode into the preceding commit because `git mv` stages
  > immediately. No wrong content; the commit boundary did not match its
  > message. Caught by the trap's own instruction, after the fact.

  > **Dispositioned 2026-09-10.** Both halves of this entry are addressed, and
  > it closes when the cut it describes has actually been executed and reviewed
  > that way — not before, because the drift is a fact about practice and only
  > practice can settle it.
  >
  > **The missing handoff is written**:
  > [`docs/src/releasing/release-handoff.md`](../docs/src/releasing/release-handoff.md), standing
  > rather than per-cut, since the defect was that *every* cut lacked one. It
  > carries the six traps each named by the release that found it, the settled
  > decisions, the order (which is load-bearing — trap 2 exists because the
  > order was wrong once), the prohibited shortcuts, and the required evidence.
  > `docs/src/releasing/v0-release-cycle.md` now points at it from the Roles
  > table.
  >
  > **The contributing gap is closed**: the Roles table's `A`/`R`/`C`/`I` legend
  > was defined nowhere and is now stated in both documents.
  >
  > **Exit criterion 8 stays with the architect** and is documented as staying
  > there — reading `v1-limitations.md` and `standards-mapping.md` against a
  > release's actual changes is judgement, not procedure, and `standards-mapping`
  > /`evidence` both disclose that a resolving path is not a true row.
  >
  > The 0.30.0 cut is the first executed under this split. Its handoff is
  > `.git-exclude/handoff/handoff-0.30.0-cut.md`.
## E-040 — `qemu-test` offers six milestones nothing can pass, and E-015 was closed with them in it

- **Claim:** E-015 is **CLOSED**. Its own resolution says RFC-0.29-002 fixed
  *"the one named, surviving instance"* — `smoke.rs`'s vestigial
  `v0.6-verification` milestone, deleted because *"no kernel/service code has
  ever emitted `TEST:V0.6-VERIFY:PASS`, so 'wire it up' was not an available
  choice."*
- **Tree:** **six identical instances survived, in the same `match` statement,
  three lines above the one that was deleted.** `crates/fjell-tools/src/smoke.rs`
  accepts eleven milestones; the kernel can emit exactly five PASS markers.

  | `smoke.rs` accepts | Kernel emits (`grep 'kprintln!("TEST:'`) |
  |---|---|
  | `m1` `m2` `m3` `m4` `m5` `m6` | **nothing** |
  | `m7` `m8` `v0.4-net` `v0.5-platform` `v0.7-sync` | `TEST:M7:PASS` (and `:FAIL`), `TEST:M8:PASS`, `TEST:V0.4-NET:PASS`, `TEST:V0.5-PLATFORM:PASS`, `TEST:V0.7-SYNC:PASS` |

  `crates/fjell-kernel/src/trap/dispatch.rs:470-486` is the only site that emits
  any of them.
- **What that costs, concretely.** `cargo xtask qemu-test m5` boots QEMU, runs
  the full 60-second timeout, and reports `FAIL` — not `unknown milestone`. It
  is indistinguishable from a real regression, and it is how this was found:
  three untracked directories under `tests/qemu/artifacts/` (`smoke-m5`,
  `smoke-m7`, `_investigate-m8-long`) turned out to be the residue of exactly
  this, with `smoke-m5/result-summary.txt` reading `FAIL` against an
  `expected-markers.txt` of `TEST:M5:PASS` while the same serial log shows
  `TEST:M7:PASS` and `TEST:M8:PASS` from the same boot.
- **Why the closure missed them.** RFC-0.29-002 R5 searched for the marker
  **`v0.6-verification` names** and correctly found nothing emitting it. It did
  not ask the general question — *which of the milestones this file offers can
  any of them pass?* — which is one `grep` and would have returned six more.
  **A search scoped to the instance you already know about cannot find the
  instances you do not**: E-014's scope-blindness family, in the sweep that
  closed a scope-blindness erratum.
- **Not the same as deleting them.** `m2`/`m3` still have live scaffolding
  (`crates/fjell-kernel/src/task/user_image.rs`: *"Embedded static user task
  images for M2/M3 smoke testing"*) and `m6` names a real driver
  (`crates/drivers/fjell-driver-virtio-blk`: *"virtio-blk driver skeleton — M6
  smoke test"*). Whether these six are deleted like `v0.6-verification` was, or
  reconnected to markers, or reported as `not implemented` instead of `FAIL`, is
  a design question and is deliberately **not** decided here.
- **E-015 is not reopened.** Its four original bullets were genuinely fixed and
  its history should stay readable. This entry carries the survivors instead, and
  E-015's resolution now points here.
- **The leak it was found through is fixed; the six milestones are not.**
  `ArtifactDir::for_run` used to write `expected-markers.txt`,
  `qemu-command.txt` and `result-summary.txt` for **every** run. Those three
  are tracked for the 18 profiles `test-all` gates — `.gitignore` says they
  "must stay tracked" — so a re-run rewrites them in place and `git status`
  stays clean. **That design silently assumed every runnable profile's
  directory is already tracked**, which is false for the six milestones above
  and for any ad-hoc name: each such run left three untracked files behind
  permanently, clearable only by a human noticing and deleting them.

  Fixed 2026-09-10: the three summary files are written only where
  `expected-markers.txt` is **already committed**. An ungated run now leaves
  `serial.log` (ignored by `*.log`) and `runs/<run-id>/` (ignored) and nothing
  else, and the run's full output survives under `runs/<run-id>/`. The skip is
  printed, never silent — a genuinely new gated profile opts in by committing
  its `expected-markers.txt`.

  > **The first version of this fix was wrong, and its own demonstration
  > caught it.** It keyed on whether the directory already existed — but the
  > demonstrating run *created* the directory, so a second run of the same
  > ungated milestone would have found it present and started writing. The
  > leak would have taken two runs instead of one. `expected-markers.txt` is
  > the stable key: committed for every gated profile, never written for an
  > ungated one, so the guard holds however many times a milestone runs.
  > Demonstrated end to end: `cargo xtask qemu-test m6` twice, the second
  > against the directory the first created, leaving `git status` clean both
  > times; `cargo xtask qemu-negative harness` unchanged, summaries still
  > rewritten in place. Asserted by
  > `repeated_ungated_runs_never_start_writing_summaries`.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-10), tracked
  **RFC-0.31-001** (scoped 2026-09-12). Closing it means every milestone
  `smoke.rs` accepts either passes or fails closed with a reason, and the
  general question is asked once rather than per-instance. The artefact leak
  above is already closed; what remains is the six milestones themselves.~~ →
  **CLOSED** by **RFC-0.31-001**.

  > **Closed by RFC-0.31-001, 2026-09-12.** The six arms are deleted;
  > `m1`–`m6` reach the fail-closed `unknown milestone` path RFC-0.24-002
  > Slice 2 built and never reached. `cargo xtask qemu-test m5` now answers
  > in **0.36s** with `known: m7, m8, v0.4-net, v0.5-platform, v0.7-sync`,
  > against a build-boot-and-time-out that previously cost 60 seconds to
  > produce a `FAIL` indistinguishable from a regression. They were deleted
  > rather than reconnected (D4): `TEST:M7:PASS` is the cumulative pass for
  > everything M1–M6 ever checked, and re-adding user-space markers would
  > recreate the concurrent-UART garbling `9363b91` moved emission into the
  > kernel to fix.
  >
  > **The general question is now asked by a check, not per instance** (D2).
  > A test in `crates/fjell-tools/src/smoke.rs` reads
  > `crates/fjell-kernel/src/trap/dispatch.rs` and asserts both directions —
  > every accepted marker is emitted, every emitted `…:PASS` is accepted —
  > plus a third assertion that keeps those two honest: after comments are
  > blanked, every surviving `TEST:` must lie inside a literal the parser
  > recognised, so a marker built by `concat!` or printed from a `const`
  > fails on the construction instead of reading as absence. Demonstrated
  > red in all three directions on real files, reverted, `git status` clean;
  > the third was demonstrated on a case where **both** agreement checks
  > pass and only it fires.
  >
  > **A correction to this entry's own history, and to the RFC's.** Both say
  > no kernel commit ever emitted `TEST:M1:PASS`…`TEST:M6:PASS`, citing
  > `git log -S … -- crates/fjell-kernel` as empty for all six. Re-derived
  > with a positive control (M7/M8 in the same command shape, to prove an
  > empty result means absence and not a broken invocation): **that command
  > is empty only for M1.** `TEST:M2:PASS` and `TEST:M3:PASS` were emitted
  > by **kernel source** — `crate::kprintln!` in `trap/dispatch.rs` itself,
  > added at `0c0b61a`, replaced by M3 at `7d10af8`, removed at `c587bdb`
  > when the PASS moved to user space and the kernel kept only
  > `TEST:M4:FAIL`. The M5/M6 hits under that pathspec are
  > `prebuilt/fjell-init.bin`, the committed user-space binary, which
  > embeds the string. The conclusion is unaffected — nothing emits any of
  > the six **today**, which is what D1 turns on — but the true history is
  > that the markers started in the kernel, moved to user space at M4, and
  > moved back to the kernel at M7/M8 (`9363b91`). The replace-don't-join
  > pattern held in both planes; the RFC tells only the user-space half.
  >
  > **And the six were gated after all — by CI, on every push.** This
  > erratum was scoped, and `v1-limitations.md` disclosed it, on the
  > understanding that *"none of the six is gated by `test-all` or CI, so
  > nothing that decides a release is affected."* `test-all` is right:
  > `SMOKE_PROFILES` is four and none of the six is in it. **CI is not.**
  > `.github/workflows/ci.yml:227` runs `ci-qemu-smoke` over a matrix of
  > `[m1, m2, m3, m4, m5, m6, m7, m8]` and invokes `cargo xtask qemu-test`
  > on each at line 240, with `fail-fast: false` and no
  > `continue-on-error` — so six of that job's eight matrix entries name
  > milestones nothing can pass.
  >
  > *Corrected at review, 2026-09-12.* The submission wrote that those six
  > *"have been booting QEMU, waiting out the timeout and failing on every
  > push"*. That was read from `ci.yml`, not from a run. Observed with
  > `gh`: **none of the eight boots QEMU on CI — all eight, `m7` and `m8`
  > included, fail at the service build in seconds**, because apt's
  > `rust-src` cannot `build-std`; the workflow has had one green run in
  > 152. The six dead entries are real and go in the CI-repair line
  > (**E-041**), but they are not what has been making CI red, and the
  > review's own instruction against them — *invisible is indistinguishable
  > from absent* — applied one level up: a YAML matrix is a declaration,
  > not an observation.
  >
  > **Not repaired by this line.** The obvious change — reduce that matrix
  > to `[m7, m8]` — is a change to *what CI gates*, adjacent to this line's
  > explicit "do not change what `test-all` gates" non-goal, and `ci.yml`
  > is outside its `Touches`. Reported for a decision rather than resolved
  > in code, per the handoff's standing instruction. Note that this line
  > does improve those six jobs regardless: they now fail in under a second
  > naming the milestone, instead of after a 60-second timeout looking like
  > a regression.

## E-041 — CI has been red for four months, every job that builds the product fails before building it, and every "runs in CI" claim was written without looking

- **Claim:** RFC-0.30-001 (E-036's closure, T20, CHANGELOG 0.30.0, the 0.30.0
  release record): the two-build reproducibility check *"runs in CI on every
  push"*. RFC-0.29-001 (E-015's closure): the negative matrix is *"derived …
  including `ci.yml` via a new `ci-negative-matrix` job"*. RFC-0.31-001's
  submission: six dead smoke milestones *"have been booting QEMU, waiting out
  the timeout and failing on every push"*. `README.md` carries the workflow's
  status badge.
- **Tree, observed 2026-09-12 with `gh run list` / `gh run view`, not inferred
  from `ci.yml`:**

  | | |
  |---|---|
  | Workflow runs, all time | **152 — 1 success, 151 failures** |
  | Last successful run | **2026-05-05** (`843d724`) — before any QEMU-building job existed |
  | Failing in the latest run (`6ea1a5d`) | `qemu-smoke` ×8 (**including `m7` and `m8`**), `qemu-negative` ×12 (every gated profile), `qemu-v07` ×3, `repro-check`, `test-services`, `test-v07-formats`, `proptest`, `cross-check` |
  | Passing | `check`, `format`, `docs`, `test-host`, `host-bins`, `unsafe-audit`, `schema-gate`, `verus`, `negative-matrix` (the listing step only), and the two `continue-on-error` profiles |

  **The dominant cause, in 25 of the 28 failing jobs**, from the logs:

  ```
  error: "/usr/lib/rust-1.91/lib/rustlib/src/rust/library/Cargo.lock" does not exist,
  unable to build with the standard library
  [xtask] service build FAILED
  ```

  Ubuntu 24.04's apt `rust-src` package does not ship the standard library's
  `Cargo.lock`, and `-Z build-std=core,compiler_builtins` (`crates/fjell-tools/src/qemu.rs`)
  requires it. **No CI job has ever built the kernel or a service.** Nothing
  that boots QEMU, and nothing that compares two builds, has ever run on CI.

  > **Corrected 2026-09-12, the same day, while scoping RFC-0.31-002.** This
  > entry first said "one cause, in every failing job". Reading every
  > failing job's log rather than the eight I had opened: **three causes.**
  > (1) `build-std` on apt `rust-src`, above — `qemu-smoke` ×8,
  > `qemu-negative` ×12, `qemu-v07` ×3, `repro-check`, `cross-check`, and
  > `test-services`' second step. (2) `test-v07-formats`: `fjell-sxt-crypto`'s
  > `compile_error!` guard fires because the job passes no
  > `crypto-profile-development` feature — **already named by RFC-0.29-001**
  > ("exposed to the identical masking — named, not fixed there") and never
  > fixed. (3) `proptest`: the job's own command does not compile —
  > `error[E0405]: cannot find trait \`Strategy\` in this scope`, ten times —
  > while `test-all`'s local proptest tier passes by running nothing
  > (RFC-0.29-001's own finding about that tier). Three failures, three
  > mechanisms, one habit: nobody opened a log.
- **Three distinct defects, one entry:**
  1. **The instrument is red and nobody reads it.** Gate 7's own defect class
     at the top of the stack: CI ran on every push, failed on every push, and
     every RFC, erratum closure, threat-model row and release record written
     since June described what `ci.yml` *says* rather than what CI *did*.
     Mode 5, stale assertion — except these assertions were never true.
  2. **The apt toolchain cannot build this product.** E-037 said CI's apt
     install was a *choice* whose independence from `rust-toolchain.toml`
     contained the 1.98.1 drift (RFC-0.30-003 §7). It is not a choice: apt's
     toolchain structurally cannot `build-std`. CI's "independence" from the
     product's toolchain declaration is coincident with CI's inability to build
     the product. **E-037's shape 1 (rustup in CI) is not a successor line; it
     is the only way CI can ever build the kernel** — and `rustup` is already
     on the runner (`ci.yml:442,549,589`).
  3. **RFC-0.31-001's submission repeated the pattern while naming it.** Its
     lead finding — six matrix entries "booting QEMU, waiting out the timeout
     and failing" — was read off `ci.yml`'s text. On CI, none of the eight
     boots QEMU; all eight, `m7` and `m8` included, fail at the service build
     in seconds. The six dead entries are real and should go, but they are not
     what has been making CI red, and removing them would change nothing
     observable.
- **What is true**: every release gate in this project runs locally, and
  every release record's evidence was produced locally. Nothing shipped on a
  claim CI made, because CI never made one. What is false is every sentence
  that said CI was doing the work.
- **Corrected in place today**, each with a dated note: T20; `v1-limitations.md`
  (E-036, E-040); E-015, E-036, E-037 and E-040's closure text; CHANGELOG
  0.30.0; the 0.30.0 release record; RFC-0.30-001's and RFC-0.29-001's answer
  documents; RFC-0.30-003's §7 argument.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-12), tracked
  **RFC-0.31-002** (scoped 2026-09-12).~~ → **CLOSED** by **RFC-0.31-002**,
  on run `34692058308` (2026-09-12). Closing it meant: CI installs the toolchain through rustup from
  `rust-toolchain.toml` (which, per RFC-0.30-003's own reasoning, must fail
  closed when that file is absent — the drift gate already does); every
  service-building job green at least once, observed with `gh`, not read from
  YAML; the dead `qemu-smoke` matrix entries removed in the same line; and a
  release-cycle step that records the CI conclusion for the release commit in
  the release record, so "runs in CI" can never again be written from the
  workflow file.

  > **RFC-0.31-002 implemented, 2026-09-12. Three of this entry's four
  > closure conditions are met and observed; one job is not green, for a
  > reason outside RFC-0.31-002's scope, so this entry stays `ACCEPTED`
  > pending the architect's ruling rather than being closed by the
  > implementer.**
  >
  > **Observed on run `34674794847`** (`c3e6035`, push): **33 success, 1
  > failure, 1 skipped** (`fuzz-nightly`, schedule-only). Every job that
  > builds the product is green for the first time in this project's
  > history — `qemu-smoke` (`m7`, `m8`), all fourteen `qemu-negative`
  > profiles, all three `qemu-v07` categories, `cross-check`,
  > `arm64-check`, `repro-check`, `proptest`, `test-v07-formats`. The
  > kernel boots under QEMU on CI. `repro-check` builds the product twice
  > and compares it, on CI — which RFC-0.30-001 claimed on 2026-09-09, and this
  > is the first time it has been true.
  >
  > **The one red job is `test-services`, and it is a service source
  > defect, not a CI defect.** `fjell-identityd` does not compile for
  > `riscv64gc-unknown-none-elf` and never has: see **E-042**. It
  > reproduces locally, identically, with no CI involved. RFC-0.31-002
  > *"does not touch the kernel, the ABI surface, or any service"*, so the
  > implementer filed it rather than fixing it. Nineteen of the twenty
  > service crates in that job's list cross-check clean.
  >
  > **Corrections to this entry's own failure table**, re-derived from every
  > failing job's log rather than from the eight opened when it was
  > written:
  >
  > 1. **29 failing jobs, not 28.** `arm64-check` appears in neither this
  >    entry's failure list nor its passing list. It was failing, on cause
  >    1, on the very run this entry was written from (`34650936565`, job
  >    `103433269310`). A job omitted from both columns of a two-column
  >    census is this entry's own defect, one level in.
  > 2. **Cause 1's cell says 25 and its own list enumerates 26**
  >    (8+12+3+1+1+1). 26+1+1 = 28, the total stated. The list was right and
  >    the number was a slip.
  > 3. **Cause 3 was mischaracterised, and the correction matters.**
  >    `proptest` was recorded as *"the job's own command does not
  >    compile"*. It compiles. It runs **24 real property tests** — 10 in
  >    `tests/harness.rs`, 14 in `tests/verus_lemma_properties.rs` — and all
  >    24 pass, on CI, on run `34657033682`, job `103451689336`. The ten
  >    `E0405` errors are cascade. The first error is `E0514`, and it
  >    arrives *after* every test has already passed, in the doc-test phase:
  >    the apt blocks shimmed `rustc` and `cargo` into `$HOME/.local/bin`
  >    and **not `rustdoc`**, so `cargo test`'s doc-test step ran the
  >    runner's ambient rustup `rustdoc`, which auto-installed the official
  >    `1.91.1` and then refused rlibs built by Ubuntu's source-tarball
  >    `1.91.1` of the same version number. Two compilers in one job, from
  >    an incomplete shim. **That is cause 1's root cause wearing a
  >    different hat** — so the three causes were really two, and the job
  >    was never the uncovered liability it was written up as. It needed no
  >    fix of its own: installing one toolchain removed it.
  > 4. **A fourth cause existed by the time implementation started**, and it
  >    was this project's own: RFC-0.31-001 deleted `m1`-`m6` from
  >    `crates/fjell-tools/src/smoke.rs` at `7c859f6` while `ci.yml`'s
  >    matrix still named them, so from run `34655244163` onward the six
  >    failed at argument parsing (`[xtask] qemu-test: unknown milestone`)
  >    rather than at `build-std`. Closed by D5 in the same line.
  >
  > **A defect nothing could have seen until cause 1 was fixed:**
  > `.cargo/config.toml:18` names `ld.lld` as the RISC-V linker, Ubuntu's
  > `llvm` package does not ship it (the separate `lld` package does), and
  > **every apt block in this workflow asked for `llvm` alone.** No job ever
  > reached a linker, so nothing found out. It surfaced in the first run
  > where the toolchain worked (`34674222129`) and was fixed in the next
  > commit. Two never-executed defects stacked behind one another, the
  > second invisible for exactly as long as the first kept failing.

  > **CLOSED 2026-09-12, on an observed run.** All four closure conditions
  > are met: CI installs through rustup from `rust-toolchain.toml` and fails
  > closed when it is absent (demonstrated red on run `34675044074`, job
  > `103503283586`, at the assert step with the build step skipped); the
  > dead `qemu-smoke` matrix entries are gone; the release cycle gained exit
  > criterion 9 and handoff step 13, which record the release commit's run
  > id and per-job conclusions; and **every job is green**.
  >
  > **Run `34692058308`** (`c3e16a6`, the E-042 deletion): **34 success, 0
  > failure, 1 skipped** (`fuzz-nightly`, schedule-only). Confirmed on the
  > next commit too — run `34692184045` (`593be17`): 34 / 0 / 1.
  >
  > **This workflow has 3 successful runs in 165.** The first was
  > 2026-05-05, before any job that builds for RISC-V existed. The other two
  > are these, and they are the first in this project's history in which CI
  > compiled the kernel, booted it under QEMU, ran all fourteen negative
  > profiles, and compared two independent builds of the product. Every
  > sentence this register corrected on 2026-09-12 — nine documents saying a
  > check "runs in CI on every push" — is true now, and was not when it was
  > written.
  >
  > *Closed on a run id, which is the entry's own rule. `gh run view
  > 34692058308 --json jobs` is the evidence; `ci.yml` is not.*

  > **Reviewed 2026-09-12 (architect).** The implementer's run id, per-job
  > table and every correction above were re-derived from `gh` and hold:
  > `34675339851` is 33 green / 1 red / 1 skipped, and the red job is
  > `test-services` on E-042 alone. **At review this entry stayed ACCEPTED,
  > on exactly that job** — E-042 turned out to be deeper than the two-line
  > fix the submission estimated, so it was an owner decision rather than a
  > review edit, and the job stayed red on purpose until it was taken. The
  > owner took it the same day (delete); the job went green; this entry is
  > closed above. A closure condition that says *every* job means every
  > job, and now it is every job.
  >
  > **Correction, architect, 2026-09-15.** *"Every job is green"* (above) and
  > *"now it is every job"* are false, and I wrote both. Both runs this entry
  > cites list `fuzz-nightly` as **skipped**: it runs only on the weekly
  > schedule (`if: github.event_name == 'schedule'`), and no scheduled run was
  > read before this entry closed. Every scheduled run since the job was added
  > has failed — including `34829212731` on 2026-09-14, against the released
  > 0.31.0 tree, which turned the README's CI badge red. What this entry's
  > four conditions actually established is that every job CI runs **on
  > push** is green. The closure stands on that narrower ground — the product
  > builds and boots on CI — and the scheduled job is carried by **E-043**.
  > *Skipped* was read as *not failing*: the scope blindness this entry was
  > filed about, inside its own closure.

## E-042 — `fjell-identityd` has never compiled for its own target

- **Claim:** `ci-test-services`' second step cross-checks twenty service
  binaries for `riscv64gc-unknown-none-elf`; `fjell-identityd` is the first
  crate in its list.
- **Tree:** `fjell-identityd` does not compile for that target, and there is
  no sign it ever did. Observed on CI (run `34674794847`, job
  `103502643804`) and reproduced locally with the identical three errors:

  ```
  error[E0432]: unresolved import `fjell_cap`
    --> crates/services/fjell-identityd/src/main.rs:16:5
  error[E0433]: failed to resolve: use of unresolved module or unlinked
                crate `fjell_service_api`
    --> crates/services/fjell-identityd/src/main.rs:22:5
  error[E0432]: unresolved imports `fjell_identity_format::Decision`,
                `fjell_identity_format::NodeIdentityBuilder`
    --> crates/services/fjell-identityd/src/main.rs:18:24
  ```

  Two are missing dependencies: `crates/services/fjell-identityd/Cargo.toml`
  declares `fjell-abi`, `fjell-syscall`, `fjell-identity-format` and
  `fjell-measure-format`, while the source imports `fjell_cap` and
  `fjell_service_api`, neither of which is a dependency. The third is two
  import paths that moved into submodules
  (`fjell_identity_format::policy::Decision`,
  `fjell_identity_format::identity::NodeIdentityBuilder`) with the `use`
  left at the crate root. An unused-import warning sits on the same line.
- **Why it was invisible:** the job that checks it has never reached it.
  `ci-test-services` died at `-Z build-std` on every run since the job was
  added (E-041), and no local gate runs this crate for this target —
  `cargo xtask build` does not include it, `test-all`'s tiers do not, and
  the host `cargo check` list in `ci-check` does not name it. The crate sits
  in the workspace and in one CI job's argument list, and that job could not
  start. **This is E-041's cost made concrete:** an instrument that reports
  nothing is not neutral, it is cover.
- **Scope:** the other nineteen service crates in that job's list all
  cross-check clean, checked one at a time.
- **Not fixed here.** RFC-0.31-002 *"does not touch the kernel, the ABI
  surface, or any service"* — its own scope line, repeated in its handoff's
  prohibited shortcuts. The implementer found it, reproduced it, bounded it
  and filed it. **It is the one job standing between E-041 and closure**, so
  it needs a decision rather than a queue slot.
- **Resolution:** ~~**OPEN**, unscheduled — awaiting the architect.~~ →
  ~~**ACCEPTED** (architect, 2026-09-12), tracked **0.31**, awaiting an owner
  decision between the two shapes below.~~ → **CLOSED** (owner decision,
  2026-09-12): deleted as scaffolding whose design precondition never
  shipped.

  > **Ruled at RFC-0.31-002's review, 2026-09-12.** The implementer's
  > escalation was correct, and the estimate that came with it — *"two
  > `Cargo.toml` lines and two `use` paths"* — was not. I applied exactly
  > that fix and a **fourth error** appeared behind the three:
  > `fjell_service_api::storaged::{StoreResult, store_append, store_read}`
  > do not exist in the compiled crate. They exist in
  > `crates/fjell-service-api/src/storaged.rs` — **an orphan file**, added
  > at `348f36b` (2026-06-06, "v0.7.x hardening batch 3"), that no `mod`
  > declaration has ever included, because `lib.rs:58` already declared an
  > inline `pub mod storaged { … }` of IPC tag constants at `97abad7`. The
  > file's own doc says what it is: *"wired as a documented skeleton … returns
  > `ServiceUnavailable` … full wiring requires storaged to expose its
  > endpoint cap through the service-manager manifest before identityd
  > starts. The manifest ordering and cap-broker policy are v0.7.2.1
  > deliverables."* Those deliverables never landed.
  >
  > So `fjell-identityd` has never compiled **since it was written**, not
  > since the reorganisation: the API it was written against was never part
  > of the crate. Making it compile means wiring a stub whose every call
  > returns `ServiceUnavailable`, so the service would build, be spawned by
  > nothing, and do nothing. **That is a product decision, not a review
  > edit**, and the partial fix was reverted so this entry's evidence stays
  > exact. Nineteen of twenty crates in the job cross-check clean; the
  > `fjell-identity-format` crate the service depends on is unaffected.
  >
  > **Two shapes, for the owner:** (1) **delete** `fjell-identityd` and the
  > orphan `storaged.rs` as v0.7 scaffolding whose design precondition never
  > shipped — the ADR (`ADR-v0.7-001`) stays as the record of the intent;
  > (2) **wire** the orphan into `fjell-service-api` (merging its `tags` with
  > the inline constants other services already use) and accept a service
  > that compiles and cannot function until the manifest work is done. The
  > architect recommends (1): a crate that was never built, never spawned
  > and never could have worked is not coverage, and keeping it compiling
  > would be the E-015 shape — a thing that exists so a list can name it.
  >
  > **Owner decision, 2026-09-12: delete.** Asked whether this was technical
  > debt risk; it is, and specifically the kind this project keeps finding —
  > a thing that exists so a list can name it. The crate sat in
  > `crates/services/` indistinguishable at a glance from twenty that build,
  > was a workspace member and therefore in `cargo metadata` and every list
  > derived from it, and was named in the one job that would have caught it,
  > which is why that job was red. `v0.7-release-notes.md` disclosed it as a
  > "stub" — honest for what was believed, and wrong in kind: a stub
  > compiles and does nothing, this did not compile.
  >
  > **Deleted:** `crates/services/fjell-identityd/` (5 files) and
  > `crates/fjell-service-api/src/storaged.rs` (the orphan it was written
  > against, referenced by no `mod` declaration and by no other crate —
  > `fjell-summaryd` names `store_append` only in comments). Removed from
  > `Cargo.toml`'s members and from `ci-test-services`' cross-check list;
  > `ci-host-bins`' exclude list is derived from `cargo metadata`
  > (RFC-0.29-001) and needed no edit.
  >
  > **The design survives; only the unbuilt daemon is gone.** The trust
  > model of `ADR-v0.7-001` is implemented by `fjell-identity-format`
  > (`NodeIdentity`, `NodeIdentityPolicy`, `Decision`, `identity_digest`),
  > which `fjell-fleet-format`, `fjell-fleet-sync`, `fjell-summary-format`
  > and `fjell-fleetd` all depend on and which compiles and is tested. The
  > ADR carries a dated note saying so. `fjell-service-api`'s inline
  > `pub mod storaged` of IPC tag constants — a different thing with the
  > same name, and the reason the orphan was never wired — is untouched.
  >
  > The nineteen remaining crates in `ci-test-services`' list cross-check
  > clean locally, verified after the deletion.
  >
  > Status was **ACCEPTED** rather than OPEN because the drift was disclosed,
  > bounded to a crate no artefact includes, and scheduled; leaving it OPEN
  > would have blocked the 0.31.0 cut on a decision the cut does not depend
  > on. The decision was taken the same day.

## E-043 — the fuzz harness has never run, and the release process cannot see the job that would show it

- **Claim:** `docs/src/adr/ADR-v0.6-003-format-fuzzing.md`: *"A `fuzz/`
  directory using `cargo +nightly fuzz` contains 8 targets"*, *"Fuzzing runs
  nightly with the seeded corpora as starting points"*, and *"Format
  regressions that cause parser panics are caught before merge."*
  `docs/src/releasing/v1-readiness.md`: *"Fuzz targets (≥ 4) … **DONE** (v0.6.0)"*.
  `docs/src/intro/what-is-fjell.md` and `docs/src/architecture/overview.md`
  list fuzzing among the project's test tiers. E-041's closure: *"every job is
  green"*.
- **Tree, observed:** every scheduled run of `ci-fuzz-nightly` since the
  harness was added (`e63d19f`, 2026-06-06) has failed — all eight targets,
  every week *(corrected at RFC-0.32-001: the scheduled runs of 2026-07-27 and
  2026-08-24, both at `891a1ec`, failed before defect 1 — the root
  `Cargo.toml` itself had unterminated strings until `f3519dc`; the first two
  runs' logs have expired and their cause cannot be checked)*. The latest, `34829212731` on 2026-09-14, ran against the released
  0.31.0 tree and turned the README's CI badge red. The badge shows the most
  recent run of any event, so the next push (`eb71cbe`, run `34951074576`)
  turned it green again: it is red from each Monday's scheduled run until the
  next push and green otherwise, while every cut reads a push run — which is
  why nothing at a cut noticed.
  Three defects are stacked, each hiding the next:

  | # | Defect | Since |
  |---|---|---|
  | 1 | `fuzz/` is neither a workspace member nor excluded, so cargo refuses: *"current package believes it's in a workspace when it's not"* | `e63d19f`, 2026-06-06 |
  | 2 | its dependency paths point at `../crates/<name>`; the format crates moved to `crates/formats/` | `a5b5167`, 2026-07-23 |
  | 3 | **6 of 8 targets do not compile**, and five of them call functions that **never existed** — `fjell_attestation_format::v2::parse_record`, `fjell_keyring::snapshot::parse`, `fjell_upgrade_format::release_metadata::parse`, `fjell_diag_format::parse_bundle`, and the module `fjell_upgrade_format::rollback`. Only `semantic_record_parse` and `update_index_parse` compile *(corrected at RFC-0.32-001: **5 of 8** — `board_profile_parse` also builds once defects 1 and 2 are repaired; the five that do not are exactly the five calling functions that never existed)* | **the harness's creation** — none of the five existed at `e63d19f` |

  Defects 2 and 3 were found by repairing 1, then 2, in a scratch clone; the
  tracked tree is unchanged. **The harness has never run once.** ADR-v0.6-003's
  consequence could not have held even with the harness working: the job does
  not run on push or pull request at all, so it cannot catch anything "before
  merge".
- **Why nothing saw it — three instruments, one blind spot.**
  1. The instrument audit (`docs/src/assurance/instrument-audit.md`) recorded
     `ci-fuzz-nightly` as **UNAUDITED** because it is schedule-only, and its
     close-out resolved that *"these stay `UNAUDITED` and are not converted to
     anything."* Honest at the time; never followed up.
  2. E-041 closed on push runs in which the job was **skipped**, and read
     skipped as not failing.
  3. Exit criterion 9 reads the CI run **of the release commit**, which is a
     push run. A job that runs only on schedule is structurally outside it, so
     every cut since the criterion was added would have passed with this job
     red — and 0.31.0 did.
- **Resolution:** ~~**ACCEPTED**~~ **CLOSED** 2026-09-15 by **RFC-0.32-001** (scoped by the architect, accepted by the owner the same day). *(Corrected at review: this said "accepted by the architect".)*
  Closing it means: the harness builds; every target exercises a real decoder
  of untrusted bytes, and targets that do not are retired; the seed corpora
  are actually used; a real fuzz run is observed green, with a run id; the job can be triggered on demand, so a fix is not
  waiting a week to be proven; the release cycle reads the latest scheduled
  run as well as the release commit's push run; and the claims above are made
  true or corrected. **Not** by filtering the README badge to push events,
  which would hide the job rather than fix it. Corrected in place today:
  ADR-v0.6-003, `v1-readiness.md`, `what-is-fjell.md`, `overview.md`, and
  E-041's closure.

> **Further findings, 2026-09-15, while scoping RFC-0.32-001.** The harness was
> never a working harness that rotted. At the commit that created it
> (`e63d19f`), five of its eight targets already called functions that did not
> exist — `fjell-identityd`'s shape (E-042): code written against an API that
> was never there. Of the remaining three, `update_index_parse`'s entire body
> is `let _ = data.len();` — it compiles because it tests nothing — and
> `board_profile_parse` decodes no input, only checking that a digest is
> deterministic. That leaves **one real target**, `semantic_record_parse`. The
> formats most targets were named after mostly have no byte decoder at all;
> they are Rust structs with constructors, digests and signatures. The seeded
> corpora under `fuzz/corpora/` are never passed to `cargo fuzz run`, so even a
> working job would start empty. The originating RFC,
> `RFC-v0.6-003-semantic-schema-compatibility-and-format-fuzzing`, was marked
> Implemented; it is reclassified `Implemented-with-Errata`, and its other
> mechanism — the schema freeze — is **E-045**.
>
> **And a crash would leave nothing to reproduce it (found 2026-09-15, writing
> the handoff).** The job's last step is named *"Upload corpus/crash
> artifacts"* and uploads `fuzz/corpus/<target>/` only. cargo-fuzz writes a
> crashing input to `fuzz/artifacts/<target>/`, which no step uploads. Once a
> target runs, a crash on CI turns the job red and discards the one input that
> explains it. The step's name claims what its `path:` does not do.

> **CLOSED — RFC-0.32-001, 2026-09-15.** Every closing condition above,
> observed rather than read from the workflow:
>
> | Condition | Evidence |
> |---|---|
> | The harness builds | `fuzz/Cargo.toml` carries its own `[workspace]` table and correct paths; `fuzz-build` green on push run `34976519663` |
> | Every target exercises a real decoder of bytes from outside its component; the rest retired | seven retired (five called functions that never existed, one was `let _ = data.len();`, one decoded no input); six kept or added, one per decoder below |
> | The seed corpora are used | `fuzz/corpora/<target>/`, generated from the crates' own encoders or real inputs and verified through the real decoder; passed to every run and replayed on every push |
> | A real fuzz run observed green, with a run id | run `34976532420`, all six targets, 300 s each — the `Done` lines are in ADR-v0.6-003's resolution |
> | The job can be triggered on demand | `workflow_dispatch`, admitted by `fuzz-run`'s `if:` — first used on run `34975568093` |
> | The release cycle reads the scheduled run | exit criterion 9 now dispatches `fuzz-run` against the release commit and records its `Done` lines, with the latest scheduled run as context |
> | The claims made true or corrected | ADR-v0.6-003, `v1-readiness.md`, `overview.md`, `what-is-fjell.md`, RFC-v0.6-003's status line |
> | Not by filtering the badge | the badge is unfiltered |
>
> **The weekly cadence, observed 2026-09-21.** The closure above rested on a
> dispatched run; the first *scheduled* run of the rebuilt harness has now
> happened — run `35584998572` on `74885e8`, **45/45 green**, all seven targets
> at `Done … 301 second(s)`, with `miri` and `dependency-advisories` green in
> the same run. Every scheduled run from 2026-06-06 to 2026-09-14 had failed;
> this is the first that did not.
>
> **Demonstrated failing on real runs** (D8): dispatch run `34975568093`
> ran `fuzz-run` rather than skipping it; the same run and push run
> `34975556300` went red on the crash later filed as E-047, and the crashing
> input was downloaded from both and reproduced locally, byte-identical; push
> run `34976500584` went red at *Build fuzz targets* on a target calling a
> function that does not exist, with the replay never reached.
>
> **The decoders, and which are fuzzed.** The measure is decoders exercised,
> not target files — one before this line, six after.
>
> | Decoder | Input comes from | Live caller | Fuzzed |
> |---|---|---|---|
> | `fjell_semantic_v1::decode` | encoded intent envelopes | none at runtime (fixture checks; `fjell-proxy-text`'s `ingest`, called only by its tests) | yes |
> | `fjell_keyring::RevocationRecord::from_bytes` | revocation records | none | yes, with a round-trip check |
> | `fjell_audit_format::AuditRecordBin::from_bytes` | the kernel's audit ring | `fjell-auditd` | yes |
> | ~~`fjell_dtb_derive::derive_board_profile` and its token walk~~ | a firmware device tree | none (E-048) | yes — found E-047. **Deleted 2026-09-25 (RFC-0.33-005), with the crate.** |
> | `fjell_dtb_validate::validate_dtb` | a firmware device tree | none | yes |
> | `fjell_cap_manifest::parse_manifest` | manifests read from disk by `fjell-tools` | `fjell-tools` | yes |
> | `fjell_service_api::chunked::reassemble` | IPC bytes from another service | `fjell-semantic-stream`, `fjell-proxy-text` | **no** — unsound by construction until E-046's line |
>
> *(Superseded 2026-09-16, RFC-0.32-002: `reassemble` no longer exists. The
> same path is now `fjell_semantic_format::wire::decode`, and it **is** fuzzed
> — target `semantic_envelope_wire_decode`.)*
> | `fjell-tools`' key-file and signature-manifest parsers | files on disk | `fjell-tools` | **no** — modules of a bin-only crate |
> | `fjell-measuredd`'s IPC word decoders; `fjell-driver-virtio-net`'s MMIO readers | IPC words; device memory | the service; the driver | **no** — bare-metal crates |
>
> **Stated, not survivors:** none of the six fuzzed decoders has a live
> caller that receives untrusted bytes, so fuzzing protects code before it
> is wired rather than code on a live boundary; the one live cross-service
> byte path is `reassemble`, and a target against a sound `reassemble` is
> the condition for fuzzing on every push (RFC-0.32-001 §7). The fuzzing
> nightly floats, revisited at the first build-step failure on an unchanged
> tree (§8). The grown corpus is kept as a run artifact, not written back.
> Each is in `docs/src/releasing/v1-limitations.md`.
>
> **The count, and how it moved (updated 2026-09-25, RFC-0.33-005).** Six
> fuzzed decoders at this closure (2026-09-15); **seven** once RFC-0.32-002 added
> `semantic_envelope_wire_decode` (the row above that says "one before this line, six
> after" is the closure's own moment); **six again** now that
> `fjell_dtb_derive` is deleted — a coincidence of number, not a return: the six are
> **not** the same six. Today's are `semantic_v1::decode`, `RevocationRecord::from_bytes`,
> `AuditRecordBin::from_bytes`, `validate_dtb` (whose target now also calls the
> kernel's `fdt_extent`), `parse_manifest` and `semantic_format::wire::decode`. All six
> were among the seven fuzzed for 300 s at the 0.32.0 cut (dispatch run `35089305545`);
> **the target that changed (`dtb_validate`) has not been run on CI since**, only
> locally (5.28M executions in 61 s, no crash). A dispatched `fuzz-run` after the push is
> owed. `v1-readiness.md`'s row said "six … run `34976532420`" all along — a run that
> fuzzed a *different* six, without the wire decoder — and is corrected to say so.
>
> *Corrected in this closure: this entry and its summary row said six of
> the eight targets did not compile and called functions that "no longer
> exist". Five did not compile, and those functions never existed.*

## E-044 — the A/B boot-control state machine has no runtime client

- **Claim:** `docs/src/adr/0009-ab-boot-control-health-confirmation.md`
  (Accepted), Consequences: *"The A/B model is structurally in place; the smoke
  test exercises the state transitions with simulated health checks,"* and
  *"Real reboot-and-confirm is blocked on the preemptive scheduler (M8
  prerequisite)."* Its body: *"CandidateBoot: In M7 this is simulated inline in
  `fjell-init`"*, *"`health_ok` is currently a fixed `true` constant"*, and
  *"The mirror selection algorithm is defined but untested."*
- **Tree, observed 2026-09-15:**
  - `fjell-bootctl` is spawned at boot (`ImageId::BOOTCTL`) and loops in
    `sys_ipc_recv`, answering four messages — `BOOT_PENDING_QUERY`,
    `BOOT_CONFIRM`, `BOOT_ROLLBACK`, `BOOT_SHUTDOWN`. **No crate sends it any of
    them**, and no promoted evidence log contains a line of its output. Nothing
    exercises the state transitions, simulated or otherwise.
  - `fjell-init` no longer simulates a candidate boot, and nothing else does.
  - `fjell-bootctl-model` implements health failure and last-known-good
    fallback (`health_fail`, `reboot()`), with six tests — and **no crate
    depends on it**. So `health_ok` is no longer a hardcoded constant, and
    there is still no health check at runtime.
  - Mirror selection **is** tested: four tests in `fjell-upgrade-format`.
  - The rollback arm, if reached, discards the reboot error
    (`let _ = sys_reboot(...)`) and busy-spins in `loop {}`, because neither
    reboot syscall (`PlatformReboot` 18, `Reboot` 120) is dispatched.
  - M8 shipped without timer preemption: the timer interrupt has never been
    enabled (`crates/fjell-kernel/src/arch/riscv64/csr.rs`). Whether
    reboot-and-confirm truly requires preemption is not established; that no
    reboot syscall is dispatched is.
- **Not a live hazard**, because nothing reaches rollback. It is an Accepted
  ADR describing a mechanism that exists only as parts: a model nothing uses,
  a service nothing talks to, and a reboot nothing dispatches.
- **Resolution:** **ACCEPTED** (architect, 2026-09-15), tracked
  **RFC-0.33-001** (scoped 2026-09-22), with the undispatched syscalls it
  depends on. ADR-0009 corrected in place today.

  > **Re-derived while scoping, 2026-09-22 — three parts further apart than
  > this entry recorded.** `fjell-bootctl`'s entire state is a three-state
  > enum; it never constructs or reads a `BootControlBlock`, and **no crate
  > does** — the A/B model has no runtime representation at all, not merely no
  > client. There are **two** boot-control protocols: `BOOT_*`, which the
  > service implements and nothing sends, and `fjell_service_api::bootctl`'s
  > `READ_BCB`/`WRITE_BCB`, which nothing implements or sends. And **the kernel
  > has no reset path to dispatch to**: no SBI call, no `syscon` or test-device
  > write anywhere in it, so dispatching `PlatformReboot` means the kernel
  > driving the board's reset device itself — a new MMIO site under the
  > MMIO-ordering gate, for a device the `BoardProfile` does not list.
  >
  > Also observed: `fjell-bootctl-model` (tested, no dependents) and the Verus
  > mirror-selection proof make **the best-verified component here a model of a
  > runtime that does not exist**, while the service that does run is the least
  > verified. And `tests/qemu/profiles/upgrade.toml` already expects
  > `NEG:UPGRADE:HEALTH_FAILURE_NOT_CONFIRMED:PASS`, which nothing emits.

- **Resolution:** **CLOSED** 2026-09-24 by **RFC-0.33-001**, with survivors.

  | | before | after |
  |---|---|---|
  | `bootctl`'s state | a three-state enum; never constructs or reads a `BootControlBlock` | owns the block, tied to `fjell-bootctl-model` by a refinement test |
  | boot-control protocols | two (`BOOT_*`, `READ_BCB`/`WRITE_BCB`), one sent by nothing and one implemented by nothing | one, `BOOT_*` |
  | health at runtime | none | evaluated by `service-manager`, reported to `bootctl`, decided there; observed in the `health-fail` tier |
  | reboot syscalls | neither dispatched | `PlatformReboot` (18) dispatched with a capability check; `Reboot` (120) retired; `syscall-surface` **34 declared, 30 dispatched, 4 undispatched** |
  | the kernel's reset path | none | the reset device mapped kernel-only, its write audited |
  | a reset demonstrated | never | tier `reboot`: QEMU's own `SHUTDOWN{guest-reset}`, not a marker; a reset that did not happen fails (control). And tier `reboot-again`: the machine **comes back** and does not reset again, counted exactly, with two controls |

  **What closing this does not do — the survivors, as ruled (D18):**

  - **No reset follows a health decision in this deployment.** The active slot is
    also the last confirmed one, so `fail_health` correctly refuses to strand the
    system; joining the decision to the reset needs slot switching (D7) and a
    durable block (§A). The decision and the reset are each demonstrated end to
    end, and **they are not joined**.
  - **Four syscalls remain undispatched** (`CapInstall`, `TaskKill`, `MmioUnmap`,
    `DmaShare`).
  - **Nothing durable bounds a reset**, so an organic health failure would loop —
    which is why the failure path is reachable only through a deliberate trigger.

  **Retired at the second review (D21): "no tier boots the machine a second
  time"** *(found by the implementer while checking D17)*. The harness passes
  `-no-reboot` when it judges a reset, so QEMU exits instead of rebooting. Run by
  hand without it, the machine reset and then **did not come back**: QEMU leaves
  `satp` as the previous boot set it, so the second boot's first page-table write
  faulted and the trap handler faulted on its own first store. The kernel now
  clears `satp` at entry, and tier **`reboot-again`** (profile field `expect_boots`)
  runs without `-no-reboot`, injects the trigger once and counts the boots
  exactly. Controls, both run: with **no byte** the machine boots once and the
  tier fails as *"did not come back"*; with **the `satp` clear reverted** the tier
  goes red and its log ends at `mm: frame allocator ready`. Until that commit the
  reset D15 demonstrated was a reset into a hung machine.

  **Corrections along the way:** the reset trigger was refused at review (D17) — a
  virtio entropy device survives the reset it causes — and is now a console byte,
  which does not.

## E-045 — the frozen wire-format schemas were never enforced, and have already drifted

- **Claim:** RFC-v0.6-003 (Implemented, v0.6.0) specified a frozen schema file
  per public format, a `fjell-tools schema dump` generator, and a
  `schema_dump_matches_frozen_baseline` test.
  `docs/src/adr/ADR-v0.6-003-format-fuzzing.md`: *"Frozen schema files lock
  field layouts. Any layout change must be accompanied by a BREAKING-SCHEMA
  commit, a schema version bump, and an ADR — enforced by CI"*; *"Schema drift
  (accidental field reorder, size change) is caught per-PR"*; *"The frozen
  schema files serve as authoritative wire-format documentation."* Every
  `.frozen` file's header reads *"generated by fjell-tools schema dump"*.
- **Tree, observed 2026-09-15:**
  - **The generator and the comparison test were never built.** No commit on
    any branch defines `fn schema_dump` or a `schema-dump` command
    (`git log --all -S`).
  - **Nothing reads a `.frozen` file.** No code or test in the workspace
    references one, and the six frozen-format crates checked contain no
    `size_of`/`offset_of` layout assertions.
  - **`ci-schema-gate` checks that eleven files exist and are non-empty** —
    nothing more.
  - **The schemas have drifted, in both formats checked.**
    `rollback-record-v1.frozen` describes `channel u8[16]`, `min_counter u32`
    and `updated_tick u64`; the struct has `channel_id [u8; 8]`,
    `min_counter u64`, `last_advance_tick u64` and two further fields.
    `release-metadata-v1.frozen` describes a signature block
    (`signature.purpose`, `.epoch`, `.bytes`) and three digests; the struct has
    no signature field and a different set of counters, digests and provenance
    fields. **Neither `schema_version` was bumped.**
- **Why nothing saw it:** a presence check reported as a drift check, and the
  one mechanism that would compare layouts was specified, marked implemented,
  and never written.
- **Earlier resolution:** **ACCEPTED** (architect, 2026-09-15), tracked **RFC-0.33-003** (scoped 2026-09-24), with
  the ABI work these formats belong to. Closing it means either a generated
  schema with a real comparison gate, or retiring the frozen files and the
  claims made for them; a census of all eleven files is part of that line.
  RFC-v0.6-003 reclassified `Implemented-with-Errata`; ADR-v0.6-003 corrected in
  place today.

- **Resolution:** **CLOSED** 2026-09-24 by **RFC-0.33-003**, with survivors named.
  The premise of the RFC's own question — *can a generator learn a layout from a
  struct?* — was **no**: a struct says what a value holds, and the bytes are decided
  by the function that writes them. So the encoders were rewritten to write through
  one small trait (`fjell-canon`'s `Canon`), each byte-producing function is
  **both** what the digest or sector is computed from **and** what the description
  is generated from, and every rewrite is held bit-identical by golden digests
  captured from the unmodified code first.

  | | before | after |
  |---|---|---|
  | who writes a `.frozen` file | a person; the header named `fjell-tools schema dump`, which did not exist | `cargo xtask schema dump`, from the encoder |
  | what compares one with the code | nothing; `ci-schema-gate` checked eleven paths were non-empty and said it could not detect drift | `fjell-schema`'s test, naming the field (`field min_counter: the committed file says u32 LE, the encoder writes u64 LE`), in `ci-host-bins` and `test-all` tier 1b; `ci-schema-gate` **retired** |
  | files | 11, hand-written | **17**, generated (11 + `platform-v1` + `store-superblock`, `record-header`, `boot-control-block` + `fleet-roster-v1`, `fleet-policy-v1`) |
  | agreed with the code | 3 of 11 | all 17 |

  **What the census found, that the two formats the finding measured did not
  show:** of the eleven, **three agreed, one differed by spelling, and seven
  described something other than what is hashed** — `release-metadata` a different
  structure altogether, `attestation v2` sixteen fields for a stream of about fifty.
  Each corrected file carries a dated note of what it used to claim. No digest
  moved (17 golden digests); no version line moved, because no byte did. **What a
  description does not carry:** the *values* of ordinary fields — it records names,
  types, widths, order, counted groups with their capacity, and constants where the
  encoder marks one — and a version bump is a review obligation the file's diff
  makes visible, not a check.

  **Survivors:** five format crates produce bytes and still have no generated
  description — **E-065**. Registering them is now a test failure rather than a
  choice: a crate under `crates/formats/` must have a file or a stated reason, and
  the reasons are re-checked.

## E-046 — Rust structs are reinterpreted as raw bytes without the guarantees that would make it sound, including across a service boundary

- **Claim:** each site carries a `// SAFETY:` justification, and Gate 2
  verifies that it exists.
  - `fjell_service_api::chunked::reassemble<T: Copy>(buf: &[u8]) -> T`:
    *"bytewise reinterpretation is sound as long as sender and receiver share
    the identical type definition, compiled by the identical compiler for the
    identical target"*; its SAFETY comment cites a *"caller contract"* that
    `buf` holds `size_of::<T>()` initialised bytes of `T`.
  - `BootControlBlock::seal`/`is_valid` (`fjell-upgrade-format`) and
    `StoreSuperblock::seal`/`is_valid` (`fjell-store-format`): *"byte slice is
    aligned and sized correctly by the caller; no aliasing."*
- **Tree, observed 2026-09-15:**
  1. **`reassemble` turns bytes another task sent into a type most byte
     patterns are not valid values of.** `fjell-semantic-stream`
     (`PUBLISH_COMMIT`) and `fjell-proxy-text` (`RENDER_COMMIT`) rebuild a
     `SemanticEnvelope` from chunks received over IPC — sent today by
     `fjell-sample-service` — and reinterpret the bytes with `read_unaligned`.
     `SemanticEnvelope` is not `#[repr(C)]` and contains an enum
     (`SemanticPayload`) and `Option` fields. **An invalid discriminant from a
     buggy or compromised sender is undefined behaviour in the receiver**, at
     the boundary a capability microkernel exists to distrust. The "caller
     contract" binds no one: `reassemble` is a safe `pub fn` with no length
     check, so a short slice from any future caller would be an out-of-bounds
     read. The two current call sites are not short — their buffers are
     `ENV_SIZE.div_ceil(32) * 32` bytes by construction.
  2. **The checksum paths read padding.** `BootControlBlock` and
     `StoreSuperblock` are `#[repr(C)]` with a `u16` immediately followed by a
     `u64` — at least six padding bytes each — and `seal`/`is_valid` view
     `size_of::<Self>()` bytes as `&[u8]`. Reading padding through a byte slice
     is undefined behaviour, and `is_valid`'s `let mut copy = *self` is not
     required to preserve it. Nothing reads either structure from disk today
     (E-044), so this is latent.
  3. **The sending side does the same:** `fjell-sample-service` views the
     non-`repr(C)` `SemanticEnvelope` as bytes over its full in-memory size, a
     layout Rust does not specify for such a type.
- **Why nothing saw it:** Gate 2 is sound for what it claims — that every
  unsafe site *has* a SAFETY comment. It cannot check the comment is true, and
  none of these mentions padding, discriminant validity or `repr`. The one fuzz
  target that works exercises `fjell_semantic_v1::decode`, a different, safe
  codec; the envelope receive path has never been fuzzed or fed malformed input.
- **Further findings, 2026-09-16, scoping RFC-0.32-002 — measured in the tree.**
  1. **The receivers never read the length `BEGIN` declares**, and `buf` is
     declared outside the receive loop. A sender that sends `BEGIN` then
     `COMMIT` **with no chunks** makes the receiver reinterpret the *previous*
     message's bytes; a short message leaves the previous tail in place; and
     `write_chunk` silently drops anything past the buffer instead of refusing
     it. No malice is required — any sender bug produces it.
  2. **`validate_envelope` cannot protect the path**: it runs after
     `reassemble` and matches on `env.payload`, reading the discriminant that
     may already be invalid. It checks payload semantics, never framing.
  3. **The sender publishes its own padding.** `SemanticEnvelope` is **4936
     bytes**, `repr(Rust)`; its padding is not required to be initialised, so
     the bytes `fjell-sample-service` ships can carry whatever was on its
     stack — an information leak across the boundary the system exists to
     separate. The transfer is also **157 blocking IPC calls** per envelope
     (`BEGIN` + 155 `CHUNK` + `COMMIT`; this entry said 155, which is the chunk
     count — corrected at review 2026-09-16).
  4. **The padding the checksums read, counted:** `BootControlBlock` is 88
     bytes for 73 bytes of fields (**15** padding); `StoreSuperblock` 64 for 50
     (**14**).
  5. **A sixth site, same class:** `fjell-sxt-crypto`'s `HkdfRoundBuf` stores
     `overflow_info: *const u8` taken from a caller's slice and rebuilds a
     slice from it, with the lifetime argued in the SAFETY comment
     (*"called and used within the same `hkdf_expand` iteration"*). True
     today, enforced by nothing.
- **Not demonstrated at runtime.** No current sender produces an invalid
  envelope, and no misbehaviour has been observed. **Miri is *not* installed**
  (`cargo +nightly miri` → *"'cargo-miri' is not installed for the toolchain
  'nightly-x86_64-unknown-linux-gnu'"*) — this entry said it was available,
  which was read from the toolchain's component *list*, not from running it.
  Installing it is part of RFC-0.32-002.
- **Demonstrated at runtime, 2026-09-16.** Miri is now installed, and it
  reports the defect on the old path, named:

  ```
  error: Undefined Behavior: constructing invalid value of type
    std::ptr::Unaligned<fjell_semantic_format::SemanticEnvelope>:
    at .0.correlation_id.<enum-tag>, encountered 0xffffffffffffffff,
    but expected a valid enum tag
   --> src/lib.rs:6:14
    |
  6 |     unsafe { core::ptr::read_unaligned(buf.as_ptr().cast()) }
  ```

  **One correction to this entry, from taking that measurement.** The
  stale-buffer case in point 2 above is worse than "undefined behaviour", not
  better: a **zero-filled** buffer — what a receiver holds before its first
  message — is *not* rejected by Miri at all. It decodes silently into a
  fabricated envelope (`schema_version 0`, `stream Intent`, `correlation
  None`, `payload State`), because every one of those enums admits a zero
  discriminant and `Option`'s niche is not zero. So the first message a
  receiver mishandles produces a plausible envelope rather than a trap, and
  the demonstration above needed a non-zero pattern to find a byte Rust
  considers invalid. Silent corruption is the common case; UB is the case a
  tool can see.

- **Resolution:** **CLOSED** 2026-09-16 by **RFC-0.32-002**.
  `reassemble` is deleted rather than length-checked — `git grep reassemble
  -- '*.rs'` matches one line at the tip, a comment in the new fuzz target
  recording what the decoder replaced; no code refers to it *(the review
  request's transcript showed exit 1, captured before that target existed)* — and with it the last of the six non-kernel sites:
  `grep -rn 'reassemble\|from_raw_parts' --include='*.rs' crates | grep -v
  fjell-kernel` now matches nothing, where it matched six sites in three
  crates on 2026-09-15. (Control: the same probe still finds the kernel's
  four, which this line does not touch — E-044.)
  - The envelope crosses the boundary as a **defined wire format**
    (`fjell-semantic-format`'s `wire` module): safe code, no `unsafe`, a
    version field, explicit lengths, and an exhaustive tag mapping generated
    by a macro that matches on variants, so a new model variant is a compile
    error rather than an unencodable value. An unknown discriminant is
    `WireError::BadTag` — an error value, not a value.
  - **Both receive loops enforce their own framing** (`chunked::Reassembler`):
    `BEGIN`'s declared length is recorded and checked, extra chunks are
    refused rather than dropped, and a `COMMIT` that does not match is
    refused with the protocol's error reply. `write_chunk`, whose documented
    behaviour was to drop bytes past the end, is gone with it.
  - **`fjell-semantic-stream` no longer forwards the bytes it received.** It
    decodes, validates, and re-encodes, so a malformed message is refused
    once rather than reinterpreted twice, in two services.
  - **The sender encodes** rather than publishing a view of its own stack, so
    `repr(Rust)` padding no longer crosses a capability boundary.
  - **Both checksums are computed over an explicit field serialisation**
    shared by `seal` and `is_valid`, with no struct-memory view and no
    padding: 45 bytes for `BootControlBlock` (of 88) and 46 for
    `StoreSuperblock` (of 64). The on-disk bytes change, so both `version`
    constants move to **2**.
  - **`HkdfRoundBuf` borrows with a lifetime**; its crate's 20 tests pass.
  - Miri is clean afterwards on the same inputs, and on all three crates'
    tests; a scheduled `miri` CI job runs them.
- **What this does not close.** The kernel's four raw sites (E-044's
  boundary), and the fact that no QEMU tier drives a *malformed* envelope —
  the `semantic` negative profile exercises the live path, not a hostile
  sender. The refusals are host tests.

  > **Correction, 2026-09-22 (RFC-0.33-001 R1) — two statements above were
  > false, and the second was worse than the first.**
  >
  > **1. "Now matches nothing" was not true of the tree.** The probe went
  > through a `grep` that skips any file containing a NUL byte, and
  > `crates/services/fjell-init/src/main.rs` had two (a byte-string literal
  > written with raw NULs — now `\0\0`, binary-identical). With a NUL-safe
  > grep the same command matches **five sites, all in `fjell-init`**, and the
  > "control" that found the kernel's four could not have shown the probe was
  > blind, because it ran on other files. **Four remain**: `StoreSuperblock`
  > (two write sites), `RecordHeader` and `BootControlBlock` are viewed as
  > bytes with `from_raw_parts` to fill sector buffers — Finding 4's class on
  > the write side: struct padding read through a byte slice and written to
  > disk. The CRC no longer reads it; the bytes on disk still contain it.
  > **Not fixed; a ruling is needed on where**, because it is the on-disk twin
  > of D5's checksum work and changes on-disk bytes.
  >
  > **2. "The sender encodes" was true of one sender of two.** The fifth site
  > was `init`'s `emit_envelope`, which sent raw `SemanticEnvelope` structs to
  > `semantic-stream` after that service began decoding the wire format. It
  > refused all 18 of `init`'s emissions at `BEGIN`, silently — `init` does not
  > read the reply — from `201d191` until fixed in `244c4ab`. The same command
  > against three kernels: 0.31.0 rendered 8 `[STATE]`, 3 `[EVENT]` and 3
  > `[INTENT]` lines; the tree with RFC-0.32-002 rendered 0, 0 and 1; the tree
  > with the fix renders 8, 3 and 3. **This was a regression this erratum's
  > own fix introduced**, and no tier saw it because the four `semantic`
  > markers all come from the one sender that was converted. A fifth marker,
  > `Verified boot status`, now comes from `init`'s.
  >
  > **Also wrong, in dated records that are not edited here:** the 0.32.0
  > CHANGELOG entry and `releases/0.32.0.md` both say the non-kernel sites are
  > gone (*"0 at this tip, re-probed"*). They are not; this note is where the
  > correction lives.

## E-047 — `fjell-dtb-derive` adds two offsets taken from the device tree it is parsing without checking the sum

- **Claim:** `docs/src/adr/ADR-v0.5-002-no-runtime-dtb-parse.md`: *"DTB
  complexity is isolated to a single, well-tested library."*
  `crates/fjell-dtb-derive/src/parser.rs`: `get_string` *"Read[s] a
  NUL-terminated string from the strings block"*, returning `Option` — `None`
  when there is no such string.
- **Tree:** `get_string(dtb, str_off, name_off)` computes
  `(str_off + name_off) as usize` (`parser.rs:108`). Both are `u32`s read from
  the input: `str_off` is the header's `off_dt_strings`, and `name_off` comes
  from every `FDT_PROP` token. A device tree whose two values sum past
  `u32::MAX` panics with *"attempt to add with overflow"* in any build with
  overflow checks — tests, debug builds, and every fuzz build. Without overflow
  checks the sum wraps, and the lookup reads a string from the wrong offset.
  The `Option` return cannot help: the panic is in the addition, before the
  bounds-checked `get`.
- **How it surfaced:** RFC-0.32-001 R1. The first-ever run of the new
  `dtb_derive_board_profile` fuzz target, local and started from QEMU's own
  `virt` device tree, reached it in 30 seconds:

  ```
  panicked at crates/fjell-dtb-derive/src/parser.rs:108:17:
  attempt to add with overflow
  SUMMARY: libFuzzer: deadly signal
  ```

  The 5044-byte crashing input (`crash-ea5342043de319156e738a33741fa7a084b9441c`)
  is committed as the regression seed
  `fuzz/corpora/dtb_derive_board_profile/regression-e047-get-string-add-overflow`,
  and `cargo fuzz run dtb_derive_board_profile <input>` reproduces the panic.
- **Reach:** nothing calls `fjell-dtb-derive` today (**E-048**), so this is
  latent. Its input is firmware-supplied by design.
- **The fix, verified in a scratch copy:** `str_off.checked_add(name_off)?` —
  one line, inside the decoder. With it, `fjell-dtb-derive`'s 11 unit tests
  pass, the crashing input executes cleanly, and a further 120-second run (11.1M
  executions) found nothing more. It is applied only after a real CI run has
  shown this crash turning the fuzz job red with its input uploaded
  (RFC-0.32-001 D8).
- **Resolution:** ~~**OPEN**~~ **CLOSED**, tracked **0.32** (RFC-0.32-001).

  > **CLOSED — RFC-0.32-001, 2026-09-15.** Shown on real runs before the fix:
  > push run `34975556300` went red at *Replay committed seeds* and dispatch
  > run `34975568093` at *Fuzz dtb_derive_board_profile for 300 seconds*, both
  > with `attempt to add with overflow` at `parser.rs:108:17` and the input
  > uploaded. The input was downloaded from both runs, found byte-identical to
  > the committed seed, and reproduced locally from the downloaded file.
  >
  > Fixed in `058c586`: `str_off.checked_add(name_off)?`. Push run
  > `34976519663` replays the input cleanly, and dispatch run `34976532420`
  > fuzzed the fixed parser for 300 seconds without a crash:
  > `Done 10721172 runs in 301 second(s)`. The input stays in `fuzz/corpora/` as a
  > regression seed replayed on every push.

- **Where the regression seed went (RFC-0.33-005, 2026-09-25).** `fjell-dtb-derive`,
  its fuzz target and this entry's seed
  `fuzz/corpora/dtb_derive_board_profile/regression-e047-get-string-add-overflow` were
  **deleted** (E-048). This entry stays **CLOSED**: the defect was in code that no
  longer exists, so there is nothing left to regress. The 5,044-byte input is in git
  history and reproduces nothing today; to read it,
  `git show 34974f5:fuzz/corpora/dtb_derive_board_profile/regression-e047-get-string-add-overflow`.
  Its sibling, `dtb_validate`, is fuzzed from the same committed QEMU tree.

## E-048 — `fjell-dtb-derive` has never derived a board profile from a real device tree, and nothing that is documented as using it exists

- **Claim:**
  - `docs/src/adr/ADR-v0.5-002-no-runtime-dtb-parse.md`: *"DTB parsing is done
    exactly once: at `devmgr` boot, using `fjell-dtb-derive`"*; *"Unknown
    `compatible` values produce `DeriveError::UnknownNode`; the service fails
    hard rather than registering an unknown device"*; *"DTB complexity is
    isolated to a single, well-tested library"*; *"Unknown hardware is rejected
    at boot rather than silently ignored."*
  - `rfcs/done/RFC-v0.5-002-device-discovery-strategy-dtb-acpi-and-devmgr-boundary.md`,
    **Implemented (v0.5.0)**: an operator workflow `fjell-tools profile derive
    --dtb boards/qemu-virt.dtb …` (§5.1); acceptance *"CI uses derived profile
    for v0.5 QEMU boot"*, *"QEMU boots with derived profile"*, and the marker
    `SMOKE:DERIVE:QEMU_VIRT_MATCHES_BASELINE`.
  - `crates/fjell-dtb-derive/src/parser.rs:4`: unknown nodes *"are passed to the
    caller as `DeriveError::UnknownNode`"*.
- **Tree, observed 2026-09-15:**
  1. **On QEMU's own `virt` device tree it fails.** `derive_board_profile` on
     the DTB QEMU generates for exactly the configuration the test runner boots
     (`-machine virt -bios none`, `crates/fjell-tools/src/qemu_run.rs`) returns
     **`Err(MissingPlic)`**. QEMU places every device under `/soc` — the PLIC at
     `/soc/interrupt-controller@c000000`, the UART, all eight `virtio_mmio`
     nodes — at node depth 3. The parser records devices only at
     `node_depth == 2` (`derive.rs:90`). Its compatibles are not the problem:
     the PLIC declares `"sifive,plic-1.0.0", "riscv,plic0"`, and `riscv,plic0`
     is accepted.
  2. **Its tests pass because they never use a real layout.** Every test builds
     a synthetic tree with the device directly under the root
     (`tests.rs`, `make_plic_dtb`: `plic@c000000` at depth 2).
  3. **Nothing uses it.** No crate depends on `fjell-dtb-derive`.
     `fjell-devmgr` parses no device tree; it builds
     `BoardProfile::qemu_virt_default(…)` in code (`fjell-devmgr/src/main.rs`).
     `fjell-tools` has no `profile` subcommand. `boards/` does not exist. No
     `SMOKE:DERIVE:*` marker is emitted anywhere (control: `TEST:M8:PASS` is
     found in `fjell-kernel/src/trap/dispatch.rs`).
  4. **`DeriveError::UnknownNode` does not exist.** The enum is
     `DtbParseFailed, TooManyDevices, MissingPlic, OverlappingRanges,
     OutOfDmaSpace`. An unknown `compatible` makes `classify_compat` return
     `None` and the node is **skipped** — the opposite of *"rejected at boot
     rather than silently ignored"*.
  5. **Every `virtio,mmio` node classifies as `VirtioNetMmio`**
     (`classify_compat`), so even a correct depth rule would register block
     devices as network devices.
- **How it surfaced:** RFC-0.32-001 R1, verifying the seed corpus for the new
  `dtb_derive_board_profile` fuzz target through the real decoder. The seed was
  QEMU's own device tree, and the decoder rejected it. The same line's first
  fuzz run found a crash in the same parser (**E-047**).
- **Why nothing saw it:** the parser was written against a synthetic tree and
  tested against the same synthetic tree, and the one path that would have fed
  it a real one — `devmgr` at boot, or `profile derive` at build time — was
  never built. `fjell-identityd`'s shape (**E-042**) and the fuzz harness's
  (**E-043**): code recorded as in use, with no caller and no real input.
- **Re-derived 2026-09-16, at the owner's question "is fixing it reasonable?" —
  and the answer is that deriving cannot be made to work here at all.**
  QEMU's `virt` tree carries **eight identical `virtio,mmio` nodes**;
  `classify_compat` (`derive.rs:175`) maps every one of them to
  `DeviceClass::VirtioNetMmio`, and the declared profile has exactly one
  `VirtioNetMmio` and one `VirtioBlkMmio` (`board.rs`). Which virtio device a
  node is lives in the device's own MMIO register, not in the device tree, so
  **no depth fix makes a derived profile match the declared one** — the
  comparison RFC-v0.5-002 specifies cannot pass on this board.
- **The same hole, one crate over: `fjell-dtb-validate` has no caller either.**
  Its own header says it is *"Called from `_start` after the trap table is
  installed"*. The kernel forwards `dtb_pa` from firmware
  (`boot.rs`) and parses nothing: `crates/fjell-kernel/src/platform/dtb.rs` is
  a stub, *"deferred to a future milestone"*. **RFC-v0.12-003 (Implemented,
  v0.12.0)** requires the kernel to validate the inbound DTB and emit
  `BOOT.DTB_MISMATCH`; **ADR-v0.5-001** says `fjell-dtb-derive` derives the
  profile *"from the kernel-handed-off DTB at boot"*; the VisionFive 2 guide
  tells an operator to expect `FJELL-BOOT-FAIL: DTB` on mismatch. No such
  marker exists in the tree (control: `TEST:M8:PASS` is found), and nothing
  reads `platform/starfive-visionfive2/board-profile.toml`. Corrected in place
  today; RFC-v0.12-003 reclassified `Implemented-with-Errata`.
  **`validate_dtb` itself works**: run against the committed QEMU tree and the
  declared profile it returns `Ok(sha256:195a5d87…)`. It is wiring that is
  missing, not correctness.
- **The architect's recommendation, for the owner's decision:** delete
  `fjell-dtb-derive` with its fuzz target and seeds (nothing uses it, and its
  documented purpose is unreachable on this board); keep `fjell-dtb-validate`
  and give it a host test that validates the committed QEMU tree against
  `qemu_virt_default`, which turns "the declared profile still matches the
  machine we boot" into a check; and leave boot-time validation to the
  hardware bring-up that needs it (E-004, v1.1), rather than claiming it now.
- **Not fixed here.** It is not a crash, and RFC-0.32-001's handoff permits a
  fix only for a crash whose fix is inside the decoder and small. Fixing it
  means deciding what the parser should derive from a real tree — depth,
  `/soc` handling, virtio device identification — and whether anything should
  call it at all.
- **Earlier resolution:** ~~**OPEN**~~ **ACCEPTED** (architect, 2026-09-15, at
  RFC-0.32-001's review), tracked **RFC-0.33-005** (scoped 2026-09-24) (owner, 2026-09-22: the deletion is
  approved and scheduled into the milestone that does the boot-plane work). Verified before ruling: in a scratch
  crate outside the tree, `derive_board_profile` on the committed seed
  `fuzz/corpora/dtb_validate/qemu-virt-bios-none.dtb` — a real FDT
  (`d00dfeed`) carrying `riscv-virtio,qemu` and `virtio,mmio` nodes — returns
  `Err(MissingPlic)`; `node_depth == 2` is at `derive.rs:90`; the only
  manifests naming the crate are the root workspace's member list and
  `fuzz/Cargo.toml`; `UnknownNode` appears once in the crate, in the doc
  comment at `parser.rs:4`; `fjell-devmgr`
  (`crates/services/fjell-devmgr/src/main.rs`) builds
  `BoardProfile::qemu_virt_default` in code.

  **ACCEPTED, not OPEN:** OPEN is live drift in something relied on, and
  nothing shipped relies on this crate. What is live is the documentation's
  claim that something does — corrected in place today in ADR-v0.5-002 and
  RFC-v0.5-002's status line (`Implemented-with-Errata`). **Its disposition is
  the owner's, the way E-042's was:** delete `fjell-dtb-derive` and its fuzz
  target, or make it derive from a real tree and give it a caller. Until then
  the fuzz target stays: E-047 shows it finds real defects in code that is
  still published in the tree.

- **Resolution:** **CLOSED** 2026-09-25 by **RFC-0.33-005**, with survivors.
  **`fjell-dtb-derive` is deleted** — crate, fuzz target, seeds, both workspace
  lists, the fuzz manifest's edge and its lock entries — in one commit with the
  figures it moved. Re-derived first, with controls: no manifest names it but the
  fuzz crate's and the root's; on the committed QEMU tree it returns
  `Err(MissingPlic)`; the tree has **8** `virtio,mmio` nodes and `classify_compat`
  maps them all to `VirtioNetMmio`.
  **`fjell-dtb-validate` stays and now has its test** (D2): the committed tree validates
  against `BoardProfile::qemu_virt_default` in Gate 1, with five controls that break
  the same tree or board and are each refused by the check that names them.
  **The kernel's dependency list shrank** (D6): the 14-line header reader the kernel
  runs every boot moved to a dependency-free crate, `fjell-fdt-header`, so the kernel
  no longer links the validator or the crates beside it — **8 crates → 5** (`fjell-abi`, `fjell-audit-format`, `fjell-cap`, `fjell-fdt-header`, `fjell-ipc`; corrected at review — the first figure counted `fjell-cap` twice),
  `fjell-dtb-validate`, `fjell-platform-format`, `fjell-measure-format` and
  `fjell-canon` out, `fjell-fdt-header` in (`fjell-canon` had reached the kernel by
  this route after RFC-0.33-003).

  **The three published figures the deletion moved, and what they said before:**

  | Where | Before | After |
  |---|---|---|
  | `v1-limitations.md`, fuzzing bullet | "seven decoders" | **six**, with how the number moved |
  | `v1-readiness.md`, fuzz row | "six decoders … run `34976532420`" — **already wrong** (seven decoders since RFC-0.32-002; that run fuzzed a different six) | six, run `35089305545`, and a post-deletion run owed |
  | E-043's decoder table | derive row live; "six" and "seven" both in the entry | derive row struck; a dated note on how the count moved |

  The deletion does not move the count *seven → six* uniformly: in one place the old
  number was already wrong, and the new number happens to equal it. Both are said.

  **Survivors:** (1) `validate_dtb` still has **no caller** and boot-time full
  validation is not built (E-004, hardware bring-up; the RFC's D5). (2) **What the test
  proves is narrower than "the declared profile matches the machine":** R4 matches
  `compatible` strings, not `reg`, and QEMU's eight identical `virtio,mmio` nodes
  cannot be told apart from the tree — so it shows compatible strings present, and the
  test's own doc says so. (3) The extended `dtb_validate` target has run only locally;
  a CI `fuzz-run` is owed. (4) Nothing derives a board profile from a device tree on any
  board, and nothing here builds it; a bring-up line will need a parser it does not
  have — git history holds the deleted one, and this record says why it went.

## E-049 — `fjell-ci-coverage --check` has been red and nothing runs it; its matcher counts any `-p ` as a package

- **Claim:** `tools/fjell-ci-coverage/src/main.rs:7` — the tool scans CI YAML
  *"for `-p <name>` references, and reports which packages are missing"*; its
  existence implies CI coverage of workspace packages is checked.
- **Tree, observed 2026-09-15:** `cargo run -p fjell-ci-coverage -- --check`
  exits **1** on today's workflow, listing 19 uncovered packages (the red
  predates RFC-0.32-001 and was present at 0.31.0, per the implementer).
  **Nothing runs `--check`:** CI builds and
  tests the tool (`-p fjell-ci-coverage` in `ci.yml`'s `check` list), and
  neither `xtask`, `release-rehearsal` nor the release cycle invokes it. Its
  inline matcher (`main.rs`, the "Also match inline" loop) takes the word after
  any `-p ` on a line, so `mkdir -p "fuzz/corpus/$t"` counts
  `"fuzz/corpus/$t"` as a covered package — the implementer measured the
  covered count rising from 70 to 72 when RFC-0.32-001's jobs landed.
- **Its report is wrong in both directions — re-derived 2026-09-16, after the
  entry above was filed on the report rather than on the tree.**
  1. **False positives.** CI's `ci-host-bins` job runs `cargo xtask
     host-bin-tests`, which is `cargo test --workspace --bins --tests` with
     `fjell-proptest` and the bare-metal crates excluded and
     `fjell-sxt-crypto/crypto-profile-development` passed explicitly
     (`cargo_metadata::host_bin_test_argv`). It names no package, so the tool
     sees no `-p` and reports every bin-only crate as uncovered — including
     `fjell-consistency-check`'s 143 tests, `fjell-abi-snapshot`'s 37, and the
     rest of the gate tools. They run in CI on every push.
  2. **The real gap is narrower and worse.** What no CI job reaches is the
     **`--lib` unit tests of ten crates no `-p` list names**: `fjell-sig-ed25519`
     (11 tests), `fjell-replay-cache` (11), `fjell-semantic-toolkit` (27),
     `fjell-fleet-sync` (13), `fjell-config-sync` (12), `fjell-cap-manifest`
     (12), `fjell-bundle-format` (12), `fjell-dev-harness` (8),
     `fjell-dtb-validate` (7), `fjell-sdk` (5) — 118 tests, two of them
     security-relevant. They do run locally: Gate 1 and `test-all` tier 1 are
     `cargo test --workspace --lib --exclude fjell-proptest`.
  3. **And some `-p` entries that look like coverage test nothing.** CI's
     service list passes `--lib` for crates that have no lib target.
     `cargo test -p fjell-devmgr --lib` alone exits **101** (*"no library
     targets found"*); mixed with a crate that has one —
     `-p fjell-devmgr -p fjell-cap --lib` — cargo builds `fjell-cap` only and
     **succeeds silently**. Fifteen service entries are in that list. The
     tool counts each as covered, because the string `-p fjell-devmgr` is
     there.
- **Measured, not proposed:** `cargo test --workspace --lib --exclude
  fjell-proptest --features fjell-sxt-crypto/crypto-profile-development` runs
  **49 lib crates, 580 tests, exit 0**, and includes all ten crates above. The
  explicit `--features` matters: `cargo test -p fjell-sxt-crypto --lib` alone
  fails its own `compile_error!` guard (exit 101), and a workspace run passes
  only because `fjell-secure-transportd` enables the feature through
  unification — an accident `host_bin_test_argv` already refuses to rely on.
- **How it surfaced:** RFC-0.32-001 R4 — the implementer tried the tool as a
  commit gate, found it red, and showed the red was pre-existing.
- **Why nothing saw it:** an instrument nobody runs cannot fail anyone, and a
  literal `-p ` match cannot tell a package flag from `mkdir -p` (**E-014**'s
  family).
- **Earlier resolution:** **ACCEPTED** (architect, 2026-09-15; re-derived and
  re-scoped 2026-09-16), tracked **RFC-0.33-004** (scoped 2026-09-24) (owner, 2026-09-16: cut 0.32 now
  rather than hold it for this line; the design above is settled and approved). Closing it means the hand-written
  `-p` lists are gone, not that the tool that polices them is improved:
  CI runs the same workspace-derived invocations as Gate 1 and tier 1b, from
  one shared definition; the entries that silently test nothing disappear with
  the lists; a subcheck refuses a CI test job that hand-lists packages
  (`toolchain-declarations`' inversion, demonstrated failing); and
  `fjell-ci-coverage` — with `[workspace.metadata.fjell.ci_excluded]`, which
  nothing else reads — is deleted, because a tool that checks a list that no
  longer exists is one more thing to keep true.

- **Resolution:** **CLOSED** 2026-09-25 by **RFC-0.33-004 D1, D2, D3**, with a CI run
  owed (nothing is pushed).
  CI's lib tests are one job, `ci-test-lib`, running `cargo xtask host-lib-tests` —
  `cargo_metadata::host_lib_test_argv()`: `cargo test --workspace --lib --exclude
  fjell-proptest --features fjell-sxt-crypto/crypto-profile-development`. **One
  definition, three consumers:** `test-all`'s tier 1 calls the function, the release
  checklist's Gate 1 step is the subcommand, and CI runs the subcommand; a test
  asserts none spells its own command. It replaced `ci-test-host`, the test step of
  `ci-test-services` (that job is now `ci-cross-check-services`, its `cargo check`
  unchanged) and `ci-test-v07-formats`, and two `--lib` lines in `ci-proptest`.
  A new consistency subcheck, **`ci-test-jobs`** (the eighteenth), refuses a `-p` on
  a `cargo test` command in any job, printing the rule in the failure itself, with
  one allowance (`-p fjell-proptest`, which the derived runs exclude by name).
  `fjell-ci-coverage` and `[workspace.metadata.fjell.ci_excluded]` are **deleted**
  (nothing else read the metadata).
  **At review (RFC-0.33-004 D8, D11):** the subcheck scanned every line containing
  `cargo test`, so a step whose `name:` read *"… (was: cargo test -p fjell-abi --lib)"*
  was refused although its `run:` was correct. It now scans `run:` bodies only (inline
  and block; `name:`, `if:`, `env:` and comments are never commands) — the refusals
  demonstrated above still stand (the old workflow: still five) — and the one
  allowance, `-p fjell-proptest`, is now a single constant
  (`fjell_consistency_check::UNDERIVED_TEST_PACKAGE`) that the subcheck allows **and**
  both derived argvs exclude, with a test asserting so and that `test-all`'s tier 2
  runs exactly that package.

  **Re-derived at this tip, not the RFC's or the register's figures** (§0.1 of the
  handoff: the count grew while this waited): the hand lists were **101 occurrences on
  88 lines naming 73 crates**, and **14 lib crates were in none of them** — the ten
  of this entry, plus `fjell-consistency-check`, `fjell-os`, and **`fjell-canon`
  and `fjell-schema`, added by the previous line and named in no CI list**.

  | | before | after |
  |---|---|---|
  | crates whose `--lib` tests CI ran | 35 crates, 504 tests (measured by running the three jobs' commands, `--lib`) | **54 crates, 706 tests** |
  | newly run | | **19 crates, 202 tests** — 17 crates / **190 tests** that ran in no CI job (incl. `fjell-driver-virtio-net` **49**, `fjell-semantic-toolkit` 27, `fjell-canon` 7, the ten of this entry), and the two model crates' 12 that `ci-proptest` ran and the derived job now covers too. Three of the 19 have 0 lib tests (`fjell-arch-arm64`, `fjell-os`, `fjell-schema`, whose tests are integration tests run by `ci-host-bins`) |
  | `cargo test` commands in CI that name a package | 3 hand lists + 2 `-p` lines | **0** except `-p fjell-proptest` |
  | wall-clock, cold, this machine | 2.7 s + 0.6 s + 0.4 s (three parallel jobs) | 4.8 s (one job); one job also pays one checkout + toolchain install, not three |

  **Feature unification, measured (§A):** of the 54 lib crates run *alone*
  (`cargo test -p <crate> --lib`), **53 pass and one fails — `fjell-sxt-crypto`**, on
  its own `compile_error!`, the only guard in the workspace; the explicit `--features`
  keeps it exercised. Nothing else passes only because a neighbour enables something.
  What stays untested: that guard's *failure* path (the crate alone, feature absent)
  is a compile-time refusal no test builds.

  **Demonstrated (D7):** a new crate added to the workspace with **no** CI entry and a
  failing test — the derived run **failed (exit 101), naming it**; the old hand lists
  contain no such name and could not have run it. And the new subcheck run on the old
  workflow: **exit 1, five refusals**, each naming job and line (`ci-test-host` :134,
  `ci-test-services` :164, `ci-test-v07-formats` :416, and two in `ci-proptest`), with
  the rule printed; on the new workflow, PASS.

  **Not done, and named:** `cargo check`'s lists (`ci-check`, `ci-cross-check`) are still
  hand-written — legitimately a subset by the RFC's §B — and nothing checks them
  against the workspace. **Owed:** a CI run id (nothing pushed); the new jobs have
  run only as the same commands locally.

## E-050 — 76 files under the book root are in no book, and the book's own pages point at documents it does not contain

- **Claim:** `docs/book.toml` declares `src = "src"` and CI builds the book on
  every push (`ci-docs`: *"cd docs && mdbook build"*); `README.md` sends a
  reader to `docs/src/SUMMARY.md` as the documentation index; mdBook's contract
  is that `SUMMARY.md` is the navigation tree for what is under `src/`.
  `docs/src/releasing/v1-readiness.md` states: *"This file symlinks to the live
  matrix at `docs/src/releasing/v1-readiness.md`."*
- **Tree, observed 2026-09-16** (full audit:
  [`docs/src/assurance/documentation-structure-audit.md`](../docs/src/assurance/documentation-structure-audit.md)):
  1. **`docs/src` holds 135 `.md` files — 134 pages plus `SUMMARY.md` — and
     `SUMMARY.md` lists 59.** The other **75 pages are published nowhere**
     *(this entry said 76, counting the navigation file itself; corrected
     2026-09-16 by the instrument built to enforce it)* — not rendered, not copied. `mdbook build`
     exits 0 and warns about none of them: `docs/book/adr/` is created with
     **0 `.html` and 0 `.md`**, while the listed `intro/` chapters produce 3
     `.html` (control). Among the invisible: **all 41 ADRs**, `internals/` (9),
     `reference/` (6).
  2. **The authoritative document is usually the one outside the book**, and
     the book page is a stub: `v1-readiness` 226 B in the book against 6.0 KB
     outside; `unsafe-inventory` 241 B against `instrument-audit.md`'s 83.9 KB.
     Links from book pages to those targets (13 to `release/`, 4 to
     `verification/`, 4 to `adr/`, 2 to `rfcs/`) cannot resolve in the built
     site, because nothing outside `docs/src` is copied into it.
  3. **The "symlinks" sentence is false**: `find docs -type l` finds **zero**
     symlinks. It is a copy with a sentence describing a link.
  4. **Four directory names exist twice** (`perf`, `security`, `verification`,
     `release` — inside and outside `docs/src`), one of them three times
     (`verification/` also at the repo root). `docs/src/perf/baseline.md` and
     `docs/src/perf/baseline.md` differ by **one character** (`../../` vs
     `../../../`) — a copy made to relocate its own link.
  5. **Names that collide otherwise:** `docs/src/releasing/` (process) beside
     `docs/src/history/` (session handoffs), both in `SUMMARY.md`;
     `rfcs/answers/` (errata + 18 answer documents) beside the root `rfcs/` (224
     files); `ROADMAP.md` (23.8 KB) beside `docs/src/roadmap/roadmap.md`
     (16.1 KB), neither marked as superseding the other.
  6. **`docs/book/` is not in `.gitignore`**, so a local build leaves the whole
     site untracked and committable — the artefact-leak shape fixed in 0.30,
     one directory over.
  7. **And nothing publishes the book at all** (found 2026-09-16, confirming
     the owner's answer on migration): `ci-docs` runs `mdbook build` and
     discards the output — no deploy step, no artifact upload, no `gh-pages`
     branch, and the repository reports **`has_pages=false`** with the Pages
     API returning 404. The 59 chapters that *are* listed are therefore as
     unreachable to an outside reader as the 76 that are not. Tracked in
     RFC-0.32-003 (D18); enabling Pages is the owner's action.
- **Why nothing saw it:** no instrument reads `SUMMARY.md`. `doc-links` checks
  that links resolve *on disk*, which they do — a reader on GitHub follows them
  fine, and only a reader of the built book cannot. mdBook itself reports
  nothing about files it was never told to include, so the build is green at 0
  chapters or 59.
- **Not a broken build.** Everything is present in the repository; what is
  missing is reachability and one honest sentence.
- **Resolution:** **ACCEPTED** (architect, 2026-09-16), tracked
  **RFC-0.32-003** (scoped 2026-09-16, at the owner's direction to schedule it
  as soon as is reasonable; it starts after RFC-0.32-002's review lands,
  because that line's closure edits three of the files this one moves).
  Closing it means: one documentation root
  with everything a human reads under `docs/src` and in `SUMMARY.md`; the
  duplicate directory names gone; the stub-and-pointer pattern replaced by the
  document itself; `docs/book/` ignored; and **a subcheck that fails when a
  file under `docs/src` is absent from `SUMMARY.md`, or an entry resolves to
  nothing** — demonstrated failing in both directions, so the 76 cannot
  reaccumulate.

  > **Mid-line ruling, 2026-09-16.** The four subchecks were built first and run
  > against the tree, failing as D11 requires: 75 pages in no book, 70 prose
  > files outside it, 3 stub pages, 7 duplicate-name collisions. Two collisions
  > (`assets`, `verification`) cannot be reached by any move group, so the
  > book's copies are renamed — `docs/src/images/` and `docs/src/assurance/` —
  > rather than the predicate being narrowed to prose-bearing directories.
  > `docs/src/assurance/proofs/`'s prose is in scope and becomes
  > `docs/src/assurance/proofs/`; the non-goal covers the **root**
  > `verification/verus/`, which is proof source.
  >
  > **A further instance of this erratum, found by the implementation and
  > verified here:** `docs/src/assurance/unsafe-inventory.md` is generated
  > output frozen at v0.6.0 stating *"Total unsafe sites: 0"*, while
  > `fjell-unsafe-audit` reports **277 sites, 277 with a SAFETY comment, 0
  > missing**. A page in the book, looking maintained, asserting something false
  > about the kernel — the documentation form of the defect class this project
  > files errata about. It is deleted rather than regenerated: a generated page
  > needs a generator and a freshness check, which is E-045's shape.

  *Found while scoping: the book's own toolchain is undeclared and already
  forked — CI installs **mdBook 0.4.40** (`ci.yml`), while the machine that
  built this audit has **0.5.4**. Nothing says which is correct, and nothing
  would notice a build behaving differently under the other. E-037's shape, one
  tool over; folded into RFC-0.32-003 (D10).*

- **Resolution:** **CLOSED** 2026-09-16 by **RFC-0.32-003**.

  | | before | after |
  |---|---|---|
  | pages under `docs/src` in `SUMMARY.md` | 59 of 170 | **171 of 171** |
  | ADR pages in the built site | 0 | **43** |
  | markdown under `docs/` outside the book | 70 | **0** |
  | pointer pages | 3 (a fourth was stale generated output) | **0** |
  | duplicate directory names | 7 collisions across 6 names | **0** |
  | `docs/book/` ignored | no | yes, and asserted |
  | the book's mdBook version | declared nowhere, forked 0.4.40 / 0.5.4 | `docs/MDBOOK.lock`, checked against CI |
  | published | nowhere | GitHub Pages, from `main` |

  Held by five instruments rather than by intent, each demonstrated failing
  before the moves that made it pass: `summary-completeness`,
  `prose-in-the-book`, `no-stub-pages`, `unique-doc-directory-names` and
  `historical-status-lines`. Gate 12 runs 16 subchecks, up from 11.

  **Two corrections to this entry, from implementing it.** "76 of 135" is
  **75 pages of 134**: the 135th file is `SUMMARY.md`, which is the navigation
  and cannot list itself. And the four stub pages named above are four
  different defects — two pointers, one thin page that points nowhere, and one
  stale generated report — so a single predicate finds two of them, plus a
  fifth page the audit did not name (`tutorials/three-node-fleet.md`). The
  count was right about the symptom and wrong about the shape.

  **Survivors, named rather than implied:** the five mdBook 0.5 warnings about
  unclosed HTML tags in page content are recorded in `docs/MDBOOK.lock` and not
  fixed — they are content, and this line does not edit content. And nothing
  checks that the *published site* stays complete between deploys; `ci-pages`
  verifies the artifact contains the ADRs, which is a control on the build,
  not a monitor on the site.

## E-051 — the security advisory process was specified, marked Implemented, and has neither of its artefacts; two intake channels are published at once

- **Claim:** `rfcs/done/RFC-v0.15-003-release-checklist-and-security-advisory-process.md`
  is **`Implemented (v0.15.0)`**, and its §3 specifies
  `docs/src/security/advisory-process.md` (*"what happens between 'vulnerability
  reported' and 'patched release shipped'"*) and a record per closed advisory at
  `docs/src/security/advisories/FSAD-<year>-<seq>.md`.
  `docs/src/releasing/release-checklist.md` repeats the process and states:
  *"Committed to `docs/src/security/advisories/FSAD-YYYY-NNN.md`."*
  `CHANGELOG.md` lists *"security advisory process"* among v0.15's deliverables.
- **Tree, observed 2026-09-16:**
  1. **Neither artefact exists.** `docs/src/security/` holds two files
     (`adversarial-review-v0.16.md`, `threat-model-v1.md`); there is no
     `advisory-process.md`, no `advisories/` directory, and no `FSAD-*` file
     anywhere in the tree (control: the same search finds `.github/SECURITY.md`).
     What exists is a condensed copy of the process inside the release
     checklist, naming a directory that has never existed.
  2. **Two intake channels are published simultaneously.** `.github/SECURITY.md`
     — the file GitHub surfaces — directs a reporter to a private GitHub
     security advisory at a working URL, and promises acknowledgement *"within a
     small number of days"*. The release checklist directs them to
     `security@<domain>`, *"(fill in before v1.0 landing)"*, and promises **72
     hours**. One of the two published addresses cannot receive mail, and the
     project has published a commitment it never chose.
  3. **Nothing watches dependency advisories.** `Cargo.lock` holds **153**
     third-party packages — `aes-gcm`, `argon2`, `ed25519-dalek 2.2.0`,
     `curve25519-dalek`, `sha2`, `getrandom`, `proptest`, `criterion` among them
     — and there is no `cargo-audit`, no `cargo-deny`, no `deny.toml` and no CI
     job consulting any advisory database. *Narrowing the claim honestly:* the
     two **published** crates, `fjell-os` and `fjell-abi`, have **zero**
     third-party dependencies, so the exposure is the build and host surface,
     not the shipped artefacts.
- **Why nothing saw it:** the process is prose about a future event, and no
  instrument reads prose. `doc-links` cannot fail on a directory that is
  described but never linked, and the two channel statements live in different
  files that no check compares — the toolchain-declaration problem, one subject
  over. The CRA mapping is already honest about the neighbouring gap
  (`CRA-II-1` not-met, II-2/4/8 roadmap), which is why this was visible to an
  audit but not to a gate.
- **Not an emergency, and that is the argument for doing it now.** No
  vulnerability has been reported; zero advisories is the correct count. The
  process will otherwise first be exercised under time pressure, by one
  maintainer, on the day a real report arrives.
- **Resolution:** ~~**ACCEPTED**~~ **CLOSED** 2026-09-16 by **RFC-0.32-004**,
  when the owner's acknowledgement commitment replaced the placeholder (below).
  Originally ACCEPTED (architect, 2026-09-16). Closing it meant: one process document
  at one path, referenced rather than restated; one intake channel and one
  acknowledgement commitment; an advisory register with the errata register's
  discipline, checked — and **passing while empty**; a mechanical dependency
  advisory check that names the surface it covered; and RFC-v0.15-003
  reclassified `Implemented-with-Errata`.

  > **Addressed by RFC-0.32-004, 2026-09-16 — not closed, because one of its
  > own closing conditions is the owner's to meet.**
  >
  > Built: [`docs/src/security/advisory-process.md`](../docs/src/security/advisory-process.md),
  > the one statement of the process, which the release checklist now links to
  > rather than restating; one intake channel, `security@<domain>` removed; the
  > register at `docs/src/security/advisories/`, empty, and the seventeenth
  > subcheck `security-advisories`, which passes on it and was shown failing on
  > a missing field, a duplicate id and a `Fixed in` naming an untagged
  > version; `.github/scripts/dependency-advisories.sh` in CI on every event,
  > stating its surface and refusing a stale database; exit criterion 11; and
  > RFC-v0.15-003 reclassified, naming **three** unbuilt artefacts where this
  > entry named two.
  >
  > **Survivors, named:**
  > - **The acknowledgement commitment.** Both documents carry
  >   `{{ACKNOWLEDGEMENT-WINDOW}}` until the owner chooses (RFC-0.32-004 §D;
  >   7 days proposed). That is one commitment in the sense that there are no
  >   longer two — `security-advisories` fails if the documents ever disagree —
  >   but a placeholder is not a promise, and `.github/SECURITY.md` is what
  >   GitHub shows a reporter. **This erratum closes when it is replaced.**
  > - **The rehearsal record** (RFC-v0.15-003 §3.7) was never built and is not
  >   built here. A real end-to-end rehearsal needs a private advisory to run
  >   through; the demonstrations exercise the register's shape, not intake.
  >
  > The first run of the dependency check was red: **E-053**.

  > **CLOSED 2026-09-16, at the owner's decision.** The placeholder is replaced
  > by **7 days** — and the owner, asked whether one rule was enough, added the
  > commitment the process lacked: **a severity decision within 14 days of the
  > report**. Severity already tiered the fix targets, but nothing bounded
  > triage, so a reporter could be acknowledged and then wait indefinitely for
  > the decision that starts the fix clock. Severity cannot sensibly tier the
  > acknowledgement itself: it comes before severity is known, so a tiered
  > window would have to trust the reporter's own claim.
  >
  > Both windows now stand in `.github/SECURITY.md` and the process, and
  > **`security-advisories` compares both**, extended at review with a
  > sentence-bounded reader and demonstrated failing on a disagreeing triage
  > window against the real files. The owner also ruled that an internally
  > found defect gets an advisory only when it reaches a published crate —
  > E-046 does not.
  >
  > **Survivor:** the rehearsal record (RFC-v0.15-003 §3.7), never built; a real
  > rehearsal needs a private advisory to run through.

## E-052 — eleven citations in the published book point outside the site, and two instruments require exactly that spelling

- **Claim:** RFC-0.32-003 R8 — *"no chapter links to a path the site does not
  contain"* — and `docs/src/compliance/standards-mapping.md`'s own purpose: each
  row cites the artefact that supports it, so a reader can check the claim.
- **Tree and site, observed 2026-09-16, after RFC-0.32-003 shipped:** ten links
  in `compliance/standards-mapping.md` and one in
  `releasing/v0-release-cycle.md` are relative paths that leave the book —
  `../../../rfcs/done/RFC-0.27-003-standards-mapping.md` and similar. On disk
  they resolve, so `doc-links` passes. **Served, they escape the site root and
  404**, with the extension rewritten: fetched from the live page, the hrefs
  read `../../../rfcs/done/RFC-0.27-003-standards-mapping.html`. A reader of
  the published book cannot follow a compliance row to its evidence.
- **Why they were not converted, which is the part that matters:** the two
  instruments that read those documents resolve a citation **as a filesystem
  path**. `standards-mapping` checks every cited path exists; `evidence` matches
  citations against promoted evidence files. Given
  `https://github.com/nabbisen/fjell-os/blob/main/rfcs/…`, `standards-mapping`
  resolves it to `docs/src/compliance/https:/github.com/…` and fails, and
  `evidence` reports its logs as orphaned. **Converting the links turns Gate 12
  red**; the implementation tried it and reported the conflict rather than
  editing instruments its line did not own.
- **Why nothing saw it earlier:** before this milestone the book was never
  published (E-050), so no link had ever been resolved against a served site.
  `doc-links` checks paths on disk and is right to; the site is a second
  namespace, and until now there was none.
- **Earlier resolution:** **ACCEPTED** (architect, 2026-09-16), tracked **RFC-0.33-003** (scoped 2026-09-24).
  Closing it means both subchecks accept an absolute repository URL as a
  citation — they already know the repository — and the eleven links are
  converted, with the site checked for them afterwards rather than the
  filesystem. Two demonstrations: a citation that resolves nowhere is still
  refused, and a converted citation is accepted.

- **Resolution:** **CLOSED** 2026-09-25 by **RFC-0.33-004 D4**, with the site check
  owed at the push (stated below, not claimed).
  `standards-mapping` and `evidence` accept an absolute repository URL —
  `<git-repository-url>/blob/main/<path>` (or `/tree/main/`), the URL read from
  `docs/book.toml`, one function (`citation::classify`) shared by both — and check
  it as they check a relative citation: it must exist on disk; for `evidence` it must
  have its provenance sidecar and it counts as citing the log (the orphan direction).
  A URL that resolves nowhere is **still refused**, and so is a URL into another
  repository or a pinned commit (not a citation this tree can check).

  **The count, because three numbers were in circulation.** This register said
  **eleven** (2026-09-16: ten + one); RFC-0.33-004 said **23 + 1** (lines); the
  probe at this tip finds **34 link occurrences in three files** — 32 in
  `standards-mapping.md` (23 lines, 15 distinct targets), 1 in `v0-release-cycle.md`,
  and **1 in `v1-limitations.md`, a file neither earlier count had** (a cited
  evidence log). All 34 are converted. The probe (every relative link in
  `docs/src/**` whose target leaves `docs/src`) had a control: the same script finds
  34 links that stay inside the book in the same file.

  | | before | after |
  |---|---|---|
  | the old `standards-mapping` on the converted document | **30 refusals**, resolving to `docs/src/compliance/https:/github.com/…` (the register's claim, reproduced) | 37 rows PASS |
  | `evidence` | 12 citations checked | **12** — the converted log link is still recognised as a citation |
  | a citation URL to `blob/main/rfcs/NOSUCH-…` | (old check: refused everything absolute) | **refused**, `does not exist (resolves to rfcs/NOSUCH-done/…)` |
  | a URL into `somebody-else/repo` | | **refused**, naming the rule |
  | the locally built book's hrefs (an *earlier* build, `docs/book/`, untracked) | **32** `href="../../../rfcs/…html"` in `standards-mapping.html` — the 404 form | — |

  **Beyond D4, one guard:** `doc-links` now refuses a link on a page of the book
  that resolves outside `docs/src` (it resolves on disk, which is why nothing saw it
  for three files), demonstrated by reintroducing one. Pages outside the book, the
  RFCs among them, keep their relative links.

  **What is owed:** the served site. `mdbook build` was not run (declined in this
  session), and the site is published only on a push, so the converted hrefs have
  **not** been followed from the live page (RFC-0.32-003 R8's shape). At the push:
  fetch `…/compliance/standards-mapping.html` and follow any evidence link from it.

## E-053 — two published RustSec advisories applied to crates in `Cargo.lock`, and nothing in the project would have said so

- **Claim:** none — which is the finding. No document claimed the dependency
  graph was free of published advisories, and nothing checked. RFC-0.32-004's
  third demonstration was written to *add* a vulnerable crate in a scratch
  clone, on the assumption that the tree held none.
- **Tree, observed 2026-09-16** by the first run of RFC-0.32-004's dependency
  check, against the RustSec database at `e2e6404` (2026-09-14, 1,246
  advisories):

  | Advisory | Crate | Kind | Patched |
  |---|---|---|---|
  | **RUSTSEC-2026-0204** | `crossbeam-epoch 0.9.18` | vulnerability — *Invalid pointer dereference in `fmt::Pointer` impl for `Atomic` and `Shared`* | `>=0.9.20` |
  | **RUSTSEC-2026-0190** | `anyhow 1.0.102` | unsound — *Unsoundness in `Error::downcast_mut()`* | `>=1.0.103` |

- **Reach — narrow, and derived rather than assumed:**
  - `crossbeam-epoch` arrives through `criterion` → `rayon` → `rayon-core` →
    `crossbeam-deque`, and `criterion` is only a **dev-dependency of
    `fjell-benchmarks`**.
  - `anyhow` is in the lockfile only through `wit-bindgen` and
    `wasm-metadata`, and `cargo tree -i anyhow --target all` resolves it into
    **no build graph at all**: locked, never compiled for a target this project
    builds.
  - Neither reaches a published crate, the kernel, or a service. Both published
    crates, `fjell-os` and `fjell-abi`, have no third-party dependencies.
- **Resolution:** **CLOSED**, tracked **0.32** — fixed by RFC-0.32-004, the line
  that found it, on 2026-09-16. Tracked to the milestone rather than the RFC,
  as E-047 was: the RFC was written before this existed and does not name it.

  > Fixed by patch-level lockfile updates, nothing added or removed:
  > `anyhow 1.0.102 → 1.0.104` and `crossbeam-epoch 0.9.18 → 0.9.21`, both
  > past their patched floors and within the 1.91 compatibility floor. The
  > check then reports `PASS — 2 lockfile(s), no vulnerability and no
  > unsoundness advisory`, and `fjell-benchmarks` still builds.
  >
  > **Shown red before the fix, locally, on the real tree** — the transcript
  > is in RFC-0.32-004's review request. Unlike E-047, it was not first pushed
  > red to CI: RFC-0.32-003 D24 ruled that a red `main` is not the
  > demonstration and the transcript is.
  >
  > **This is what an advisory against a dependency looks like when it reaches
  > the project mechanically**, and it is the reason D5 exists: the check went
  > red on day one, and the correct reading of that red was "the benchmark
  > harness and an uncompiled lockfile entry", not "Fjell OS is vulnerable".

## E-054 — the documentation cannot say who Fjell is for: inclusion is a founding pillar and absent from every page a reader meets first

- **Claim:** the founding requirements
  (`fjell-os-requirements-v1-20260504.md`, carried into the book as
  `docs/src/requirements/requirements-definition.md`) make ABDD one of six
  design principles (§2.6), list *"devices requiring integration with accessible
  external UIs"* among **primary** targets (§3.1), make GUI-independent semantic
  streams a **Must** (§8), and close by naming **inclusion** as one of four
  things the design makes point in the same direction.
- **Tree, observed 2026-09-22:**
  1. **`docs/src/intro/what-is-fjell.md` and `intro/why-fjell.md` — the two
     pages a reader meets first — do not mention accessibility, ABDD or
     inclusion at all.** Their three archetypes are an industrial gateway, a
     fleet node and a regulated field device.
  2. **`v1-non-goals.md`'s N3 rationale states a narrower target set than the
     requirements do**: *"Fjell targets headless edge/fleet nodes (A1/A2/A3)"*.
  3. **`identity/v1-direction.md` lists "Desktop / laptop user environments"**
     under what Fjell is not, which a reader may read as excluding a person
     operating a node through an assistive presentation.
  4. Meanwhile the **same book's** requirements chapter still lists accessible-UI
     devices as a primary target, and `external-design/abdd-semantic.md` still
     says *a screen, a screen reader and an assistive personal device run the
     same core; only the proxy differs*. **The book contradicts itself about its
     own audience.**
  5. **One proxy exists** (`fjell-proxy-text`), and it is **output-only by
     decision** (ADR-v0.5-005), while `FR-SEM-001` includes *"input requests"*
     in the Intent Stream — so there is no path *in* for a person operating
     through a proxy.
  6. **No accessibility conformance is claimed anywhere** — no EN 301 549, no
     Section 508, no WCAG — and `v1-limitations.md` has **no section** saying
     what a person needing speech, braille or simplified presentation cannot do
     yet.
- **What is *not* the cause.** §4.1's *"not a general-purpose desktop OS"*
  excludes a desktop environment, an app store, gaming, video/3D work and
  drop-in application compatibility — and §8 labels it *"Won't (initial
  phase)"*. It excludes no person. The architectural non-goal that does the real
  work is §4.5, *no GUI rendering stack in the core*, which is what makes
  presentation a proxy's job and inclusion possible at all.
- **How it happened, dated:** the 2026-07-31 system proposal §6.3 repositioned
  ABDD from the headline to *"the co-equal benefit it genuinely is"*, explicitly
  *"a positioning change… not for code"*. The demotion was applied to the
  documents; the co-equal half was never written anywhere a reader arrives.
- **Why no instrument saw it:** the five documentation subchecks added in 0.32
  check that a page is reachable, is not a pointer, and says whether it is
  maintained. **None reads a page**, and none can notice that two chapters of
  one book describe different audiences. This is the limit E-050's closure named.
- **Resolution:** **ACCEPTED** (architect, 2026-09-22), tracked
  **RFC-0.33-002** — an identity-level RFC, as `v1-non-goals.md`'s own rule
  requires. Closing it means: inclusion named a primary goal in the pages a
  reader meets first; §4.5 untouched; §4.1 re-stated to say what it means; N3's
  rationale and the identity list corrected; a fourth archetype for a node
  operated through an accessible presentation; and a limitations section saying
  what such a person cannot do today — because a primary goal with no
  limitations section is how a goal becomes an overclaim.

  > **The owner's decisions, 2026-09-22.** Asked why richer proxies sat at
  > "v2+" and what remained for v1, two things came out of the tree. First, by
  > the founding requirements' own priorities inclusion's v1 obligation is
  > **already met** — GUI-independent semantic design is a *Must* (met), a
  > sample Presentation Proxy a *Should* (met, `proxy-text`), an advanced
  > Personal Proxy a *Could*. Second, and not expected: **the v1.0 readiness
  > matrix's 80 rows mention ABDD, accessibility and proxies nowhere**, so v1.0
  > could be tagged with no inclusive capability and no row would ask.
  >
  > The owner ruled that **v1.0 must demonstrate inclusion**: the matrix gains
  > three rows — a second presentation modality end to end, a decided input
  > path, and the accessibility limitations section — marked
  > `**IN PROGRESS** → v1.x` so that Gate 5, which blocks on `**OPEN**` alone,
  > stays green on a tree that is merely honest about future work. And the
  > roadmap says **v1.x** for richer proxies, tied to the second-proxy line
  > approved for 0.34, superseding the two untracked papers that said v1.5 and
  > v2+ and disagreed with each other.

- **Resolution:** **CLOSED** 2026-09-24 by **RFC-0.33-002**. The documents now
  say the same thing about who Fjell is for, and the limits are on the page
  beside the goal.

  | | before | after |
  |---|---|---|
  | intro pages that name inclusion or presentation | 0 of 3 | **3 of 3** |
  | archetypes | A1–A3 | **A1–A4**; A4 a concrete node, in the two pages that list them |
  | places stating the audience as A1–A3 only | 9 (the RFC named 3) | **2 left on purpose**: N10's rationale (WASM; A4 is not a use case for it) and a dated readiness row (*"Archetypes A1, A2, A3 defined"*, v0.9.4) |
  | requirements §4.1 | *"Not aim to be a general-purpose desktop OS"* — the founding document's "initially" dropped | *"Not initially aim…"*, *"it excludes no person"*, a note recording the old wording |
  | requirements §4.5 | — | **byte-identical** (compared, not eyeballed) |
  | N3's rationale | *"Fjell targets headless edge/fleet nodes"* | targets nodes whose interface is meaning, incl. assistive presentations; *"What N3 does not exclude: a person"* |
  | limitations section for a person needing speech, braille or simplified presentation | none | **nine items** in `v1-limitations.md`, a row 8 in the Gate 9 table, written **before** the pages that state the goal |
  | readiness matrix rows that mention inclusion | 0 of 58 | **3 of 61**, each marked in progress and never blocking; `readiness-check` 55/0/3/0 → 55/3/3/0, exit 0 both, and the same row marked blocking turns it red (control) |
  | roadmap | richer proxies at v2+ (and, in two untracked papers, v1.5 and v2+) | **v1.x**, the 0.34 line named; the adaptive Personal Proxy **unscheduled**, not dated |

  **Two corrections to this entry, from implementing it.** *"80 rows"* is **80
  table lines**: 58 are status rows. And item 4's *"a screen, a screen reader and
  an assistive personal device run the same core"* is a paraphrase presented as
  the text of `abdd-semantic.md`, which says *"a display-less industrial robot
  and an assistive personal device run the same core"*. The claim stands; the
  words were not the file's.

  **What closing this did not do, named rather than implied.** It closes the
  *contradiction between documents*, not the inclusion it describes: a second
  presentation, a decided input path and any tested conformance are the three
  readiness rows, in progress. **Four things found while writing it are not
  E-054 and are not fixed here** — candidates for the architect to file:
  (1) **an absent or crashed presentation stalls the publisher** —
  `semantic-stream` forwards to `proxy-text` with a blocking call before
  replying, so `init` stops at its next publish (measured: 125 and 229 lines
  against 313 in the `semantic` profile; `rfcs/answers/RFC-0.33-002-…-answer.md`
  has the two edits); (2) **the proxy's return leg carries its rights as a
  payload word the stream cannot verify** and executes nothing, under a comment
  that calls it kernel-verified; (3) **the threat model contains no proxy or
  presentation boundary**; (4) **ADR-v0.5-005 names a `fjell-tools` input route
  that does not exist**. And the limit E-054 itself named survives: **no
  instrument reads a page**, so nothing would notice two chapters describing
  different audiences again.

## E-055 — `fjell-init` writes struct padding to disk through four raw byte-slice views, and the probe that said otherwise was blind

- **Claim:** E-046's closure, the 0.32.0 CHANGELOG entry and the 0.32.0 release
  record each state that the raw reinterpretation sites outside the kernel are
  **gone** — the record says *"0 at this tip, re-probed"*.
- **Tree, observed 2026-09-22:** `/usr/bin/grep -a` finds **five** such sites in
  `crates/services/fjell-init/src/main.rs`; one was removed by RFC-0.33-001's
  correction of `init`'s emitter, and **four remain**: `StoreSuperblock` (two
  sites), `RecordHeader` and `BootControlBlock` are viewed as byte slices with
  `from_raw_parts` to fill sector buffers. **This is E-046 Finding 4's class on
  the write side** — the checksums no longer read padding, but the bytes written
  to disk still contain it, and for a `repr(Rust)`-adjacent read of struct
  memory that padding is not required to be initialised.
- **Why the probe was blind, exactly:** the shell's `grep` is a `ugrep` function
  carrying `-I`, which **skips any file containing a NUL byte and says nothing**.
  `fjell-init/src/main.rs` held two raw NULs and was the only tracked
  `.rs`/`.md`/`.toml` file that did. The implementer's positive control passed —
  on other files. **A control proves a probe works somewhere, not that it works
  on the file the claim is about.** The architect's review of RFC-0.32-002 ran
  the same command and reached the same wrong number, so the error is in both the
  implementation's evidence and the review's.
- **Not a live hazard today**: nothing reads a `BootControlBlock` or a
  `StoreSuperblock` back from disk (E-044), so the padding written is never
  interpreted. It becomes one the moment anything reads it — which is what
  RFC-0.33-001's §A would have done had persistence stayed in scope.
- **Earlier resolution:** **ACCEPTED** (architect, 2026-09-22), tracked **RFC-0.33-003** (scoped 2026-09-24).
  E-046 is **not** reopened: it shipped, it fixed the receive path it named, and
  its resolution now records this correction and points here. Closing E-055
  means the four sites serialise named fields — the shape RFC-0.32-002 used for
  the checksums — and the on-disk bytes change, so it pairs naturally with
  **E-045**'s schema work rather than being done twice.

- **Resolution:** **CLOSED** 2026-09-24 by **RFC-0.33-003 D5**. `StoreSuperblock`,
  `RecordHeader` and `BootControlBlock` each have a `write_canonical` that writes
  every field, named and little-endian, and **nothing else**; `fjell-init` fills a
  sector from `encode()` and zero-fills the rest **explicitly**, and the four
  `from_raw_parts` views are gone (re-probed with `/usr/bin/grep -a`, controlled on
  the file itself). The test is not that the sector round-trips: the same serialiser is run into a buffer pre-filled with
  `0x00` and into one pre-filled with `0xFF`, and the two outputs must agree
  everywhere — a byte no named field wrote would show the fill (`fjell-canon` holds
  the control that proves it would). `StoreSuperblock` (now v3: 14 of its 64
  in-memory bytes were padding; the block is the 50 that are fields) and
  `BootControlBlock` (now v3, 49 bytes) moved on disk; `RecordHeader` did not (it
  has no padding) and stays v1. Nothing reads any
  of them back, so this was not a migration — and that window closes at the first
  read-back.

## E-056 — the ABI snapshot hashes an enum's declaration line, so adding or removing a variant is zero drift

- **Claim:** `tests/abi/snapshot.json` is the ABI baseline, and Gate 4 verifies
  it at every cut; RFC-0.30-002 exists because *"additive drift accumulates and
  would be absorbed unreviewed"*. The tool records `kind: fn | struct | enum |
  trait | const | type` and flags a change when *"the whole-line hash differs"*.
- **Tree, observed 2026-09-23:** for an `enum`, the hashed line is the
  **declaration** (`pub enum SyscallNumber {`), not the variant list. So
  `Reboot = 120`'s removal and `PlatformReboot = 18`'s earlier addition — both
  changes to the syscall ABI — registered **`Added: 0, Removed: 0, Changed sig:
  0`**. Verified against the tool's own doc comment and this line's two
  syscall-numbering commits. New `pub fn`/`pub const` items *are* caught (five
  in this line, each flagged correctly), so the gap is specific to enum bodies.
- **How it surfaced:** the implementer predicted in an answer document that the
  removal would show as `Changed sig: 1`, then checked and found it did not, and
  reported the prediction as wrong rather than the tool as right.
- **Why nothing saw it:** `syscall-surface` covers the syscall enum specifically
  (declared vs dispatched vs expected), and it is what caught this ABI change —
  so the one enum whose drift matters most is watched by a different instrument,
  and the snapshot's blindness never showed.
- **Earlier resolution:** **ACCEPTED** (architect, 2026-09-23), tracked **RFC-0.33-004** (scoped 2026-09-24).
  Closing it means an enum's item hash covers its variants, demonstrated by a
  variant added and removed, and the baseline re-recorded once with the drift
  that has accumulated invisibly named rather than absorbed.

- **Resolution:** **CLOSED** 2026-09-25 by **RFC-0.33-004 D5**, with a survivor (E-067).
  The scanner's hash for an `enum` covers its **variants** — the text between the
  enum's braces, comments removed, whitespace normalised, split at top-level commas,
  **order kept** (reordering variants without explicit discriminants renumbers
  them). `--dump-enums` prints them, so a change to the hash can be *named*: the
  snapshot itself still stores only the hash.

  | Demonstration in a scratch tree, `--verify`'s exit status | `Changed sig` | before this line | after |
  |---|---|---|---|
  | variant **added** to `SyscallNumber` | 1 (`~ fjell-abi::syscall enum SyscallNumber`) | 0, PASS | **FAIL** |
  | variant **removed** | 1 | 0, PASS | **FAIL** |
  | variant **renumbered** (`Exit = 1` → `2`) | 1 | — | **FAIL** |
  | after reverting | 0 | | PASS |

  **What the re-record revealed (§C).** `--verify` *before* regenerating: **19 enums
  changed hash — every enum in the scanned set, by construction** (the hash algorithm
  changed; nothing else moved: 19 lines changed in `tests/abi/snapshot.json`, all
  enums, none of the other 423 items). So the *content* of the drift was named by
  running the new scanner over every release tag from `0.10.0` (the first release
  tag that contains the snapshot; absent at `0.9.1`) to the tip and diffing consecutive variant lists:

  | Between | What changed in an enum |
  |---|---|
  | `0.18.0` → `0.18.1` | `fjell-abi::lease::RevokeOutcome` **appears** (`Advanced(u32)`, `MustRetire`) — a new enum, not a change to one |
  | `0.20.2` → `0.21.0` | `fjell-audit-format::AuditKind` (22 variants), `fjell-bundle-format::BundleError` (3), `BundleLifecycle` (6) **appear** — the two crates joined the scanned set |
  | `0.21.2` → `0.21.3` | `SemanticError::InvalidPresentByte= 0x15` → `InvalidPresentByte = 0x15`: **formatting only** (RFC-v0.21.3-001's `cargo fmt`) |
  | `0.31.0` → `0.32.0` | `fjell-service-api::chunked::FrameError` **appears** (4 variants) |
  | `0.32.0` → tip | **`SyscallNumber::Reboot = 120` REMOVED** (commit `3dd3bc6`, 2026-09-22, RFC-0.33-001 D8 (1/4): *"undispatched duplicate of `PlatformReboot` (18)"*); `fjell-service-api::presentation::Ask` **appears** (`Message { tag, words }`, `Empty`; RFC-0.34-001) |

  **So: across twenty-two releases no variant was added to, or removed from, a
  pre-existing enum except one — `Reboot = 120`, removed deliberately and
  documented at the time, and covered by `syscall-surface`.** No variant was removed
  that nobody noticed; nothing needed escalating. (The RFC and this register
  expected drift; there was less than feared. That is a finding, and it is stated as
  one, not adjusted.) Each new enum was already visible as an added *item*.

  **Survivor — E-067:** the same blindness holds for a braced `struct`'s fields and
  a `trait`'s items; a test states the boundary (`a_braced_structs_fields_are_still_outside_its_hash`).

## E-057 — the QEMU profile reader splits marker strings on any comma, silently

- **Claim:** `tests/qemu/profiles/*.toml`'s `expected_markers` is the list a
  profile matches against, and RFC-0.29-001 D1 derives the negative-test scope
  from these files.
- **Tree, observed 2026-09-23:** `qemu_run.rs::load_profile`'s hand-rolled array
  reader splits on **every** comma, including one inside a quoted marker, and on
  the first `]` even inside a string — `semantic.toml` already documents the
  bracket half in its own comment, having silently loaded **2 of 4** markers.
  This line hit the comma half: a marker containing one was split into two
  fragments, and the profile matched them as separate markers.
- **Why it matters beyond a typo:** a marker that can never match reads as a
  tier that is not gated on what its author wrote, and a split marker makes the
  count look right while the text checked is shorter. Both fail *open*.
- **Earlier resolution:** **ACCEPTED** (architect, 2026-09-23), tracked **RFC-0.33-004** (scoped 2026-09-24). The
  fix is a reader that respects quoting, and a check that refuses a marker
  containing a character the reader cannot carry. The workaround in
  `health-fail.toml` (splitting the marker deliberately, with a comment) stands
  until then — it is honest and it is documented.

- **Resolution:** **CLOSED** 2026-09-25 by **RFC-0.33-004 D6**, failing case first.
  `qemu_run.rs` reads an array with a quote-aware scanner (`scan_array`): it ends at
  the first `]` **outside a string**, a comma or bracket inside a marker belongs to
  it, `#` comments outside strings are ignored, `"…"` carries `\"` and `\\` and
  `'…'` is literal. What it cannot carry is **refused at load**, naming the profile,
  key and line: an unterminated string or array, a bare word, an unknown escape, a
  missing comma, text after the `]`, and an **empty marker** (which would match
  every output — a fail-open the old reader shared silently).

  | | before | after |
  |---|---|---|
  | `["…slot, not resetting", "b"]` | 3 items, `"…slot` and `not resetting"` with **stray quotes** | 2 items, the marker whole |
  | a `]` inside a marker on a multi-line array | array closed at that line; later markers dropped (`semantic.toml`: 2 of 4) | carried |
  | a `#` comment inside the array | folded into the last marker (`capability.toml`) | ignored |
  | the reader's unit tests, run against the **unmodified** reader | **15 of 17 fail** | 17 pass |
  | `health-fail` | 7 markers, one printed line split in two, with a comment explaining the workaround | **6**; the line whole (`…slot; no fallback, not resetting`), workaround removed; PASS, and a control with a wrong tail (`…resettingX`) **FAILS** with `missing marker` |

  A test also loads every committed profile (they all still load) and asserts
  `health-fail`'s marker is the printed line whole. The old test that **asserted the
  bug** (`multiline_array_still_closes_early_on_a_bracket_inside_a_marker_string`,
  "still live") now asserts the fix. **Not done, deliberately:** `uart-rx.toml` and
  `semantic-braille.toml` were written bracket-free to avoid this; their markers are
  unchanged (changing what a tier asserts is not this fix's to do) and their stale notes
  now say so. **`semantic.toml` is restored** (RFC-0.33-004 D12, at review): its marker
  had been *weakened to suit the old reader*, so `[INTENT][Normal] sample-service demo
  intent` is asserted whole again, PASS, and a control with the wrong tag
  (`[Critical]`) FAILS with `missing marker` — a live profile carrying a real
  bracketed marker, not only the reader's unit tests. E-014's surviving instance, which that test
  recorded, is closed with it. It is not a TOML parser and is not meant to become
  one.

## E-058 — an absent or crashed presentation stalls the publishers it was meant to be independent of

- **Claim:** ADR-0005 and `external-design/abdd-semantic.md`: services emit
  meaning and a proxy renders it, so *"a screen, a screen reader and an assistive
  personal device run the same core; only the proxy differs"*. RFC-0.33-002's
  archetype **A4** is a node attended through such a presentation.
- **Tree, observed 2026-09-24:** `fjell-semantic-stream`'s `PUBLISH_COMMIT` arm
  calls `forward_to_proxy_text` — a **blocking** `chunked::send` — **before** it
  replies to the publisher. So the publisher's own call cannot complete until the
  proxy has answered. Measured by the implementer in scratch builds, on the
  `semantic` profile: with `proxy-text` never started, output falls from 313
  lines to **125** and every semantic marker count to **0**, `init` stopping at
  its first publish after boot; with `proxy-text` faulting mid-run, 229 lines and
  the publisher stopping at its next publish. Other services carry on in both.
- **Why it matters more than a hang:** the property the design claims is that the
  core does not depend on how it is presented. **Here the presentation's
  availability gates the core**, so the archetype that exists *because* a person
  needs a different presentation is the archetype whose presentation can wedge
  the node's narration. It is a defect against the design's own claim, not a
  trade-off anyone chose.
- **Why nothing saw it:** every tier runs with `proxy-text` present and healthy —
  its markers are load-bearing in three profiles — so the dependency was never
  exercised in the one configuration that would show it. Writing A4's "what it
  does when the presentation is unavailable" sentence is what produced the
  question.
- **Resolution:** **ACCEPTED** (architect, 2026-09-24), tracked
  **RFC-0.34-001**. A second presentation multiplies this — each proxy becomes
  something a publisher can be stuck behind — so the line that adds one is the
  line that must remove the coupling: a publisher's reply may not wait on any
  presentation, and an unavailable or faulting proxy must be observable without
  stalling anything.

- **Resolution:** **CLOSED** 2026-09-24 by **RFC-0.34-001**. The stream never
  initiates a blocking IPC to a presentation: each one asks and is answered by
  reply (the only IPC that never blocks its issuer — the kernel has no
  non-blocking send, a server holds one reply edge, and a dead receiver never
  releases a blocked sender, so reordering the forward would only have moved the
  stall to the next publish). `proxy-text` and the new `proxy-braille` both ask.
  *(Amended at the review, D9: a `proxy-relay` task that asked on `proxy-text`'s
  behalf, so that its source stayed untouched, was built first and then removed —
  it was a permanent shim, an image, an endpoint and a prebuilt to avoid about ten
  lines. The measurements below were taken with it in place; the tiers and the
  `semantic` counts were re-run without it, identical.)*

  | | before | after |
  |---|---|---|
  | `semantic` profile, `proxy-text` never started | **124** lines (this entry said 125), every semantic count 0; `init` stops at its first publish and never reaches `driver-uart` | tier **`semantic-absent`**: **270** lines with braille still running; `TEST:M7:PASS` and `driver-uart: ready` reached; the stream prints `presentation text has not asked for anything` |
  | control: the *old* stream on that same profile | — | **124** lines, `TEST:M7:PASS`, `driver-uart: ready` and the stream's line all missing, exit 1 |
  | a presentation faulting mid-run | **229** lines (`proxy-text` faulting on its 40th call, scratch build); 3 `[STATE]` / 1 `[EVENT]` / 1 `[INTENT]`; `init` stops at its next publish | tier **`semantic-crash`** (RFC-0.34-001 D11, committed): a test-only presentation registers, is woken and faults on its first message — the kernel reports `svc-presentation-fault` faulting; **`init`'s twelve publishes are all answered**; the stream prints `presentation fault-test has stopped asking; 12 envelopes waiting`; the text and braille presentations render what was published after it died. Control: with the stream's tick disabled the tier fails on that report's marker. (The same case as a scratch build with `proxy-text` faulting, before the review: 313 lines, `init` reaching its last phase.) |
  | presentations that exist | one | two: `proxy-braille` renders the same envelope, asserted by content in `semantic-braille` |

  **Two corrections to this entry**, from measuring it: the figures were **313 →
  125**; on this tree they are **314 → 124** (each off by one). And the first
  design of the absence *report* was wrong: it counted envelopes offered, so a
  presentation that died after the publishers had finished — which is what the
  mid-run case is — was never reported. The report is now driven by the stream's
  own calls (`fjell-semantic-fanout`, 27 host tests, one of them that shape).

  **What closing this does not do, named rather than implied.** Four survivors,
  all also in `v1-limitations.md`: (a) a presentation that is alive but silent is
  not detected as dead — there is no wall-clock timer, only the stream's own
  activity, and one with **nothing** queued is never reported; (b) a presentation
  that faults in the two instructions between being told "parked" and reaching
  `recv` would still block the stream on its next wake — the one place it can
  wait on one, in code this project wrote; (c) envelopes a presentation cannot
  take are queued to **8 KiB and then dropped**, newest first, and the gap is
  reported on the node's console line, **not through the presentation**; (d)
  nothing restarts a stuck presentation. **Both cases are now committed tiers**
  (absence-from-boot, and a presentation that dies mid-run — the latter added at
  the review, D11, because it was the case that found the counting defect in the
  first absence report). And **E-059 and E-060 are unchanged**: the stream now keys a presentation by the kernel-attested
  sender identity, but `DISPATCH_ACTION` still authorises on a payload word it
  cannot verify, and the threat model still has no presentation boundary.

  **Found while closing it, fixed rather than flagged** (each its own commit):
  the kernel's task table was full (`MAX_TASKS` 32 → 40, and the per-task debug
  buffer was sized by its own constant and would have aliased); and the kernel
  named a faulting task by **table index**, so `proxy-text` faulted as
  `virtio-blk` — it now names it by `ImageId`.

## E-059 — the action a person could take is authorised on a payload word the authoriser cannot verify

- **Claim:** `fjell-semantic-stream`'s `dispatch_action_checked` doc comment:
  *"`granted_rights` is the caller's kernel-verified rights bitmask (read via
  `sys_cap_inspect` on the caller's side, **not self-asserted**)."*
- **Tree, observed 2026-09-24:** the proxy's return leg sends `DISPATCH_ACTION`
  with that bitmask as **an ordinary IPC payload word** (`granted_rights = w2 as
  u32`), and the stream authorises the action by `required & !granted_rights ==
  0`. The proxy does read its own rights through `sys_cap_inspect` — so the value
  is kernel-verified **where it is read**, and **self-asserted where it is
  used**: nothing on the receiving side can confirm that the word it got came
  from that inspection rather than from anywhere else. The kernel attests *who*
  sent the message, never *what the sender holds*.
- **Not exploitable today, and the reason is not reassuring:** a permitted action
  **executes nothing**. `dispatch_action_checked` returns `Ok` or `Denied` as a
  message and performs no operation, so the defect is currently a false statement
  about authority rather than a way to obtain it. **An input path would be built
  on exactly this leg** (RFC-0.33-002 §C), which is when it would start to
  matter.
- **Why nothing saw it:** the comment asserts the property, the code is short and
  reads plausibly, and no instrument checks that an authority claim crossing IPC
  is attested rather than carried. Gate 11's callsite checks cover
  `sys_cap_inspect`'s own use, not what a service does with the answer.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-24), tracked **0.34**, with
  §C's input-path decision: either the stream inspects the caller's rights itself
  from the kernel-attested sender identity, or the action is authorised by a
  capability the proxy must present rather than a number it may claim. The false
  comment goes with the fix, not before it.~~ → **CLOSED** by **RFC-0.34-004**.

  > **Closed by RFC-0.34-004, 2026-10-13.** §B, verified with a control: no
  > kernel syscall lets a task ask about another task's rights (`sys_cap_inspect`
  > resolves only the caller's own CSpace slot; `sys_task_status` returns only a
  > lifecycle enum). The capability route would need a new syscall — an ABI
  > change, its own line — so §A is the policy route: `fjell-semantic-stream`'s
  > `PRESENTATIONS` table gains a `dispatch_rights: u32` field per row, and
  > `DISPATCH_ACTION`'s authority check reads it, keyed by the kernel-attested
  > sender identity already used for fan-out — **`w2` is no longer read at
  > all**. `proxy-text`'s row holds `CapRights::PROXY_TEXT_DEMO` (new constant,
  > `crates/fjell-cap`), the exact bits `spawn.rs` installs at its CSpace slot 2
  > — one declaration, read in both places, not two hand-kept values that could
  > drift. `proxy-braille`'s and the test-only rows hold `0`, the honest value:
  > neither has ever held a dispatch capability. The false comment (`:60`–`:61`)
  > is corrected; the sweep found the same claim, accurately describing
  > `proxy-text`'s own honest self-read, in that service's file, corrected to
  > note the value no longer decides the outcome. The decision is now also
  > reported on the stream's own output (§D), not only inferred from the
  > caller's print. **Demonstrated both ways:** a scratch build with
  > `proxy-text`'s self-inspection replaced by a hardcoded `0xFFFFFFFF` was
  > accepted before this change (6/6 actions accepted, 0 denied, against an
  > honest-baseline control of 5/1) and refused after (5/1, unchanged from
  > honest — the forgery had zero effect); the "refused" half is now a
  > permanent, committed tier (`semantic-liar`, `svc-presentation-liar` —
  > installed with no dispatch capability at all, claims `0xFFFFFFFF` for a
  > dedicated test action requiring `MMIO_MAP`, refused every run). **D6
  > unaffected and checked:** dispatch still executes nothing; this closure
  > does not say otherwise. Full detail in
  > `rfcs/answers/RFC-0.34-004-a-word-that-claims-an-authority-answer.md`.

## E-060 — the presentation boundary is absent from the threat model

- **Claim:** `docs/src/security/threat-model-v1.md` is *"Authoritative for
  v1.0.0"* (RFC-v0.15-002) and enumerates T1–T20 with adversaries, defences and
  residuals; the 0.32.0 cut's review added to **T17** the class adjacent to
  sender forgery — a correctly identified sender whose payload is malformed.
- **Tree, observed 2026-09-24:** the file contains **no proxy and no
  presentation** (searched with a control: `T17` is found in the same file). So
  the component that receives every operator-facing byte, that RFC-0.33-002 now
  names in an archetype, and that E-058 shows can stall the node, has never been
  analysed as a boundary — including the case the model does name in the
  abstract, a legitimate sender sending something malformed.
- **Why nothing saw it:** the model was written when `proxy-text` was a
  demonstration of a rendering, not a component an archetype depends on. Nothing
  re-reads a threat model when a document elsewhere starts relying on a component
  it omits.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-09-24), tracked **0.34**. The
  model is authoritative for v1.0 and changes require their own RFC, so closing
  this means an amendment RFC covering the presentation boundary — the proxy as a
  sender, as a receiver, and as a component whose absence is a failure mode —
  alongside the second-presentation line that makes the boundary real.~~ →
  **CLOSED** by **RFC-0.34-005**.

  > **Closed by RFC-0.34-005, 2026-10-13.** Three new entries, **T21–T23**,
  > covering the three directions D1 required: **sender** (T21, the
  > authority-claim instance of T17's adjacent class, closed by
  > RFC-0.34-004); **absence/crash** (T22, closed by RFC-0.34-001, five
  > residuals named); and **receiver** — reframed as the first entry whose
  > receiver is a person rather than a task (T23: a compromised presentation
  > showing false state to the attending operator, for which **no defence
  > exists**, named rather than asserted away). T17's own residual now points
  > at T21 by name, so the two cannot drift apart. **§B's question, answered
  > and bounded:** the model covers a presentation as a same-node task —
  > "in the TCB" exactly as every other service already is, not a new
  > adversary capability — and explicitly **excludes** a presentation on a
  > separate or personal device, named rather than analysed; that
  > configuration still needs its own amendment before being called safe,
  > which is this erratum's own closing condition, carried forward rather
  > than met. T1–T20 untouched; `standards-mapping.md`'s threat count (20 →
  > 23) and two citation rows updated in the same commits, named for
  > criterion 8. Full detail in
  > `rfcs/answers/RFC-0.34-005-the-presentation-in-the-threat-model-answer.md`.

## E-061 — a full task table and three other failures report `NoMemory`

- **Claim:** `init` reports why a service did not start; `SysError::NoMemory`
  names a memory exhaustion.
- **Tree, observed 2026-09-24:** `crates/fjell-kernel/src/task/spawn.rs` returns
  `SysError::NoMemory` from **four distinct failures** (lines 41, 48, 62, 79),
  one of which is *the task table is full*.

  > **Corrected 2026-09-25, re-derived at the tip while scoping the line that
  > closes this.** The count was **wrong and too kind**: `NoMemory` is returned
  > from **thirteen** sites in that file (41, 48, 62, 79, 100, 126, 143, 148, 163,
  > 189, 198, 204, 220), and the distinct causes behind them are *no free task
  > slot* (41), *no frame* for the kernel page table (48), for user text (62, 126,
  > 148), for the user stack (189) and for the kernel stack (204), and *the task
  > table rejected the insert* (220). Four was the number I counted from the first
  > four occurrences; it is thirteen sites and at least three genuinely different
  > conditions. When RFC-0.34-001's two new services
  overflowed the 32-entry table, the whole diagnosis a reader got was
  `init: spawn error` — the caller cannot distinguish an exhausted table from an
  exhausted allocator, and the table's own limit has no error value.
- **Why nothing saw it:** no test asserts *which* error a failed spawn returns;
  every tier asserts the success markers. The value is only read by a human, and
  only when something has already gone wrong.
- **Earlier resolution:** **ACCEPTED** (architect, 2026-09-24), tracked **0.34**. A
  distinct error for a full table, and `init` naming the image it could not
  spawn. An error a person reads is user surface: a value that cannot say which
  limit was hit is a defect, not polish.

- **Resolution:** **CLOSED** 2026-09-25 by **RFC-0.34-002 D1**. `SysError::TaskTableFull`
  (`-35`) is returned at the two sites where the table has no free slot (41 and 220);
  the other eleven keep `NoMemory` (no frame, or a mapping failed). `init` now says
  what it could not do: `init: cannot spawn image N: <reason> (error M)`. **Shown** by
  overflowing a 20-entry table in a scratch tree: `init: cannot spawn image 29: the
  task table is full (raise MAX_TASKS and its dependents) (error 35)` — the line that
  was `init: spawn error`. **ABI:** `--verify` *before* regenerating reported
  `Changed sig: 1` (`fjell-abi::error enum SysError`) — the first addition Gate 4
  caught by *body* since RFC-0.33-004 D5; `syscall-surface` is unchanged (34 / 30 / 4:
  it counts `SyscallNumber`, not `SysError`). **Survivor:** the frame and mapping
  conditions still share `NoMemory`, and six of the sites discard the mapping error's
  kind (`map_err(|_| …)`); distinguishing them was not asked for. The dated correction
  above stays.

## E-062 — the console line buffer prefixes a task's first line with a dead task's bytes

- **Claim:** `sys_debug_write`'s per-task line buffering exists so that
  *"a timer preemption between two bytes"* cannot interleave output; lines are
  *"flushed as one atomic UART write"*
  (`crates/fjell-kernel/src/trap/syscall.rs`, the line-buffering comment).
- **Tree, observed 2026-09-24:** the buffer is indexed by
  `current_task_idx() % DBG_TASKS` and is **flushed only on a newline or at 160
  bytes** — never when a task exits. A task that dies or exits mid-line leaves
  its bytes in the slot, and the next task to take that index has them **emitted
  in front of its first line**. Observed in every profile's serial log at the
  same point: eight non-printing bytes (`90 90 90 90 90 90 90 92`; `…94` under
  `reboot`) between `devmgr: profiles verified` and the next line, present in
  `tests/qemu/artifacts/*/serial.log` and in archived runs back to
  **2026-09-02**. Two further defects in the same path: `DBG_LINE = 160` splits
  any longer line **silently**, and a braille presentation line is already 136
  bytes at this input size; and the `% DBG_TASKS` masks an out-of-range task
  index into an alias rather than failing, the class of E-014.
- **Why nothing saw it:** every tier asserts markers with a substring match, and
  a prefix of junk in front of a marker still contains the marker. The one
  surface a person actually reads is the one nothing asserts the shape of.
- **Earlier resolution:** **ACCEPTED** (architect, 2026-09-24), tracked **0.34**. Flush
  or clear a slot when its task leaves; mark a split line as split; make the
  index out of range fail rather than alias. Closing it needs the failing case
  demonstrated — a task exiting mid-line, and the leftover appearing on the next
  task's line — not only the corrupted bytes disappearing.

- **Resolution (2026-09-25, RFC-0.34-002; closed at review 2026-09-29): the register's own
  mechanism was wrong, and once that was named, the survivor was small enough to close.**
  **What was measured (§A), before anything was changed:** on an instrumented kernel,
  across 24 tier logs, **277 task departures — 250 exits, 27 faults — and the task's
  line buffer was empty at every one.** `TaskTable::remove` has **no caller**, so no
  slot is ever reused. **The mechanism this entry describes — a dead task's bytes
  emitted in front of the next task's line — has never occurred in any tier and cannot
  occur in the current kernel.**
  **What the eight bytes are (§E):** `90 90 90 90 90 90 90 92` are written, one `ecall`
  at a time, by **`storaged`** (task index 13 = image 10, shown by a spawn probe) —
  **on purpose**: `fjell-storaged/src/main.rs:276`,
  `sys_debug_write_byte(0x90 + (devid as u8 & 0xF)); // devid`, one byte per virtio
  slot it scans (seven empty → `0x90`, the block device → `0x92`). Two more probes of
  the same kind (`0xB0 + lba`, `0xC0 + lba`, lines 352 and 376) surface as junk in any
  tier that writes to the disk. They precede `M6: storaged ready` because that is
  storaged's own next line. **The task whose buffer held them was alive.**
  **What was still defective and is fixed:** (D2) nothing flushed a task's line when it
  left, so a task that exited or faulted mid-line **lost its last words silently** — and
  would have handed the slot's bytes to the next occupant the day slots are reused. The
  buffer now resolves its slot on exit and on fault (`debug_leave`): the partial line is
  shown, ending `[cut]`. (D3) a line longer than 160 bytes is split with the chunks
  saying so (`[cont]` ends one and begins the next); **on the old kernel the same
  scenario showed the first chunk glued to another task's line and the tail as its own
  line, with nothing between.** (D4) the `% DBG_TASKS` alias is gone: an out-of-range
  index — and a missing current task, which `current_task_idx()` reported as 0, a case
  this entry did not name — **fails** the write. The single-hart argument for flushing
  from the exit path is re-made in the code's own comment. **Bound (§B):** 160 bytes,
  unchanged; the longest console line in any committed log is 153, the longest braille
  line 135, so nothing has been split yet; sizing from `MAX_WIRE_BYTES` would cost 185 KB.
  **The escalation was ruled at review (D9), and delivered.** *"Do not change what any
  service prints"* protects service *behaviour*; it was never written to protect debug
  residue that is itself the defect — three writes labelled `// devid`, `// begin probe`,
  `// lba probe`, emitting bytes no terminal renders, with no reader. **Deleted**, all
  three, from `fjell-storaged/src/main.rs` (was `:276`, `:352`, `:376`). **R7 delivered**:
  `semantic.toml` — the tier this entry's bytes were found in, between
  `devmgr: profiles verified` and `M6: storaged ready` — now asserts `clean_console = true`:
  the whole serial log must be valid UTF-8 with no control character other than `\n`, `\r`,
  `\t`. **A byte-range check is not enough and the first cut of this one got it wrong**: a
  check for `byte < 0x20` misses `0x90`/`0x92` entirely, because those are C1 controls
  (`0x80..=0x9F`), not C0 — confirmed by running that exact check against the unmodified
  `storaged` in a scratch worktree, where it wrongly reported the console clean. Deciding by
  valid UTF-8 plus Unicode's control-character classification catches both C0 and C1
  controls, demonstrated both ways: the unmodified `storaged` (old probes, in a scratch
  worktree) fails with `invalid UTF-8 at byte offset 1811`; with the probes deleted, the
  same tier passes with `console is clean (valid UTF-8, no control character other than
  \n \r \t)`. **The per-byte `sys_debug_write` is not redesigned** (D7) — survivor, as
  the RFC always said. **E-062 CLOSED.**

## E-063 — `M6: storaged ready` is printed by two tasks, and nothing said which one

- **Claim:** the marker `M6: storaged ready` records that `storaged` came up;
  QEMU profiles and archived evidence assert it.
- **Tree, observed 2026-09-24:** it is printed by **`storaged`**
  (`crates/services/fjell-storaged/src/main.rs:334`) **and by `init`**
  (`crates/services/fjell-init/src/main.rs:533`, after its relay wait). Both
  lines appear in every serial log. A profile asserting the marker therefore
  passes on `init`'s line alone — the assertion does not identify its writer,
  and would survive `storaged` never printing anything.
- **Why nothing saw it:** the duplicate reads as an echo. The marker has been
  present twice for as long as the archived logs go back.

  > **Corrected 2026-09-25, re-derived at the tip while scoping the line that
  > closes this.** This entry said *"QEMU profiles and archived evidence assert
  > it"* and that a profile asserting it *"passes on `init`'s line alone"*.
  > **No committed marker specification asserts this marker at all**: all 45
  > `tests/qemu/profiles/*.toml` and `tests/qemu/artifacts/*/expected-markers.txt`
  > files were searched, with the control `driver-uart: ready`, which is found in
  > four of them. So the live consequence I stated does not exist. What is true:
  > **two tasks print the identical line**, a person reading the console cannot
  > tell which one came up, and any assertion added later would be satisfied by
  > either writer — E-014's class waiting rather than an instance of it. The
  > defect is the ambiguity, not a passing tier.
- **Earlier resolution:** **ACCEPTED** (architect, 2026-09-24), tracked **0.34**. One
  writer per marker, or markers that name their writer. This is the
  weak-predicate class the project polices, in the evidence base itself.

- **Resolution:** **CLOSED** 2026-09-25 by **RFC-0.34-002 D5**. `init`'s line is
  **removed, not renamed** (its wait returning is not an event a person needs to read;
  the line that means two things is what made the marker ambiguous); `storaged`'s stays.
  §C's check that nothing depended on two: no profile or artefact specification asserts
  it (0 of 45, control `driver-uart: ready` — **found in 12, not the four this entry's
  correction says**; a third figure I had to correct), and the seven archived evidence
  logs record output and assert no count. **The absence is now checked, not
  remembered:** a new harness key `once_markers` counts a marker and fails if it does not
  appear **exactly once**, and `semantic.toml` asserts `M6: storaged ready` that way.
  **Shown both ways:** with both writers present the tier **fails** — `once-marker check
  FAILED — \`M6: storaged ready\` must appear exactly once but appeared 2x: two writers print it`
  (exit 1) — and with `init`'s line gone it passes with the marker once. The dated
  correction above stays. **Not a tier that was fixed:** none asserted it.

## E-064 — the boot shim destroys the DTB pointer three lines above the comment saying it does not

- **Claim:** `crates/fjell-kernel/src/boot.rs`'s own module doc — *"S-mode
  receives `hart_id` (a0) and `dtb_pa` (a1) forwarded from firmware"* — and the
  comment at step 3, *"dtb_pa is in a1 from firmware — we do not touch it"*. In
  `kmain`, the DTB page is reserved so firmware's device tree is not handed out
  as free memory: `reserve_range(dtb_pa, dtb_pa + 4096, FrameOwner::Dtb)`.
- **Tree, observed 2026-09-24:** step 2's BSS zero-fill does
  `la a1, __bss_end`, **overwriting the DTB pointer**, and nothing restores it —
  `a0` is reloaded from `mhartid`, `a1` is not. So `m_mode_setup` forwards, and
  `kmain` receives, `dtb_pa = __bss_end` (**0x8007ccb8** in the current build,
  from the kernel's own symbol table). Two consequences, both traced to their
  end:
  - `platform::detect` stores it: `PlatformInfo.dtb_pa` holds a kernel address
    labelled as the device tree. It is otherwise unused today because `detect`
    ignores the tree and returns the hard-coded `qemu_virt` profile.
  - The reserve's first frame (pfn `0x8007c`) is already inside the kernel range
    `[RAM_BASE, kernel_end_pa() = 0x8007d000)`, so `reserve_range` returns
    `AlreadyReserved` **at its first frame** and the error is discarded by
    `let _`. **The real DTB page QEMU placed in RAM is therefore never reserved
    and is allocatable** — the one thing that call exists to prevent.
- **Why nothing saw it:** nothing reads the device tree, so a wrong pointer has
  no symptom; the reserve is deliberately written to swallow its own failure; and
  no test asserts what `dtb_pa` is. The comment asserts the invariant that the
  instruction three lines above it breaks — the claim-versus-mechanism class, in
  the first twenty instructions the machine executes.
- **Resolution:** **ACCEPTED** (architect, 2026-09-24), tracked **0.34**.
  Preserve `a1` across the BSS clear; validate the tree's magic before storing or
  reserving anything from it (`fjell-dtb-validate` exists); and let the reserve's
  failure be heard rather than discarded. Closing it needs the failing case shown
  first — the value the kernel receives, printed at boot, equal to `__bss_end` —
  then the real page reserved. It is also the reason no DTB path in this tree has
  ever run on a real device tree, which bears on E-048.

- **Resolution:** **CLOSED** 2026-09-24 by **RFC-0.33-001 D22**, failing case first.

  | | before | after |
  |---|---|---|
  | `dtb_pa` the kernel receives | **`0x8007ccb8` = `__bss_end`** (printed at boot beside the linker symbol, in a scratch edit, before any fix) | **`0x87e00000`**, firmware's real tree |
  | the BSS loop | used `a0`/`a1`, so `a1` was clobbered three lines above the comment saying it was not touched | uses `t1`/`t2`; `a1` is untouched from entry to `kmain` |
  | what is checked before use | nothing | the FDT magic and `totalsize` (`fjell_dtb_validate::fdt_extent`, 5 host tests, incl. the old value's zeros refused), and that the tree lies in RAM |
  | the reserve | one fixed page, its error discarded (and, with the wrong pointer, failing on its first frame) | the tree's **real extent** (5,044 bytes → 2 frames), the result printed |
  | free frames at boot | 32131 — the tree's two pages were allocatable | **32129** |
  | asserted | nothing | `reboot-again` requires `mm: device tree reserved`, on **both** boots (the reset boot receives the pointer again) |

  **What closing this does not do:** only the *header* is read. `platform::detect`
  still ignores the tree, and `fjell-dtb-validate`'s full validation is still not
  wired into boot (E-048; hardware bring-up, E-004), so no DTB path here has run on
  a real board's tree. Also fixed along the way: a dead `DtbHeader` struct and a
  duplicate copy of the magic constant in that crate.

## E-065 — five format crates produce bytes and still have no generated description

- **Claim:** RFC-0.33-003 D6 — *"every format written to disk or sent over IPC has a
  file or a recorded reason; 'nobody wrote one' is not a reason."*
- **Tree, observed 2026-09-24**, by the coverage registry that RFC added
  (`fjell_schema::registry::EXCLUSIONS`, re-checked by `crates/fjell-schema/tests/frozen.rs`):
  of the 22 crates under `crates/formats/`, **nine** define no function that turns a
  value into bytes (probed with the fixed-string list in that test, with a positive
  control that finds producers in three crates known to have them) and are excused
  as in-memory only; **nine** have a generated file (RFC-0.33-003 gave them one);
  and **five produce bytes and have none** — named here so each is a survivor and
  not a gap nobody noticed:
  - **`fjell-semantic-format`** — `wire`, the IPC codec for `SemanticEnvelope`
    (RFC-0.32-002 D1): the format services exchange, an encoder and decoder whose
    writer calls carry no field names. The largest byte format in the tree.
  - **`fjell-measure-format`** — `MeasurementEvent::compute_chain_digest`, the
    measurement chain's digest stream (`of_parts`).
  - **`fjell-bundle-format`** — `compute_bundle_digest`, an `of_parts` stream of
    **big-endian** integers, which `Canon` does not yet express.
  - **`fjell-audit-format`** — `AuditRecordBin` (written raw by the kernel's
    `sys_audit_drain`), `AuditPersistRecord` and `AuditLogHeader`: `#[repr(C)]`
    layouts, padding-free with compile-time size assertions, and **no encoder to
    record** — the layout *is* the struct.
  - **`fjell-net-format`** — `NetDescriptorHeader` and `NetDriverPacket`:
    `#[repr(C)]`, and nothing outside the crate uses either.

  > **Re-tracked 0.34 → unscheduled, 2026-10-13.** The owner scoped 0.34 on this date
  > and **deferred this work** — *"consider with C later"* — so the tracking value was
  > stale against a decision already taken, not against a gate. It is corrected **now,
  > with no cut in motion**, deliberately: `errata-tracking` requires an erratum
  > tracked to a shipped milestone to be CLOSED, so left alone this row would have
  > turned Gate 12 red at step 12 of a 0.34 cut — the moment at which re-tracking it
  > would have been indistinguishable from the gate dodge the 0.33.0 cut handoff
  > prohibits in writing. The semantic wire codec, the one of the five on a live
  > cross-service boundary, was resolved by RFC-0.34-003; these four remain, each with
  > its reason above, and none has a milestone until the owner gives it one.
- **Why nothing saw it:** the eleven files were the census, and a format outside
  the census had no reason to be counted.
- **Resolution:** **ACCEPTED** (architect, 2026-09-25), tracked **0.34** for the
  semantic wire codec; the other four remain **unscheduled survivors** with the
  reasons above, and all five are in `v1-limitations.md`. Ruled ACCEPTED rather
  than OPEN because each of the five has a real reason not to have been converted
  in RFC-0.33-003's line, and an unsized fix must not block a cut — what OPEN
  would do. **The semantic codec is scheduled first** because it is the only one on
  a live cross-service boundary: it is the format the presentations and every
  publisher exchange (RFC-0.32-002 D1, RFC-0.34-001), so a description of its bytes
  is worth more than four descriptions of formats nothing outside their crate
  reads. What closing it needs, so it is not re-derived: the three digest streams move onto
  `Canon` against goldens captured first (as RFC-0.33-003 did for eleven), `Canon`
  gaining a big-endian integer for the bundle; the semantic wire codec is its own
  line; and the `#[repr(C)]` layouts get named-field serialisers **with the same
  bytes** (possible because they are padding-free, unlike E-055's), after which the
  kernel's raw write of `AuditRecordBin` is a separate, kernel-side change.

- **Re-tracked unscheduled → 0.35, and split, 2026-10-14 at 0.35's scoping.** The
  owner answered *"Now. Or at least should be managed in some way."* It **is**
  already managed, and that was worth checking before proposing machinery for it:
  `fjell_schema::registry::EXCLUSIONS` types every crate under `crates/formats/` as
  either `InMemoryOnly` or `Survivor { erratum, what }`, and
  `crates/fjell-schema/tests/frozen.rs` asserts that **every** formats crate is
  described or excused (`missing.is_empty()`), that a survivor **names an erratum
  the register actually contains**, and that a survivor's probe still finds a
  producer (*"reclassify it"*). **A fifth undescribed format cannot appear
  silently**; the four are named, typed and tested. So scheduling is a choice, not a
  necessity, and this entry is scheduled by what is **bounded**:
  - **Tracked RFC-0.35-004 (accepted 2026-10-15): the two digest streams.** `fjell-measure-format`'s
    `compute_chain_digest` and `fjell-bundle-format`'s `compute_bundle_digest` move
    onto `Canon`, which gains a **big-endian integer** — the one real design piece,
    and a small one. Goldens captured from the **unmodified** encoders first, as
    RFC-0.33-003 and RFC-0.34-003 both did.

  > **Measured 2026-10-15, at RFC-0.35-004's acceptance, because this entry's own
  > words overstate the gap.** It says *"big-endian integers, which `Canon` does
  > not yet express"* — plural, and reading as an endianness feature. Read at
  > `234e395`: `compute_chain_digest` needs **no new `Canon` primitive at all**
  > (domain, `u16` LE, `u64` LE, three `u8`s, 32-byte digests, and a presence byte
  > followed by a **fixed** 32-byte slot — note that this is *not* `Canon::optional`,
  > which writes its body only when present, so reaching for it would describe a
  > different format). `compute_bundle_digest` needs **one** method, a big-endian
  > `u32`. One primitive, two encoders, two files. The scheduling argument was
  > never the size; the size was smaller than this entry implied.
  - **Split out as E-073: the two `#[repr(C)]` layouts.** `fjell-audit-format` and
    `fjell-net-format` need named-field serialisers writing the same bytes **plus a
    kernel-side change** to `sys_audit_drain`'s raw write of `AuditRecordBin`. That
    is kernel audit-path work and must not ride inside a format line. Split so this
    entry can **close** at the 0.35 cut rather than sit ACCEPTED against a shipped
    milestone, which `errata-tracking` refuses — and so the kernel-side dependency
    is scheduled on its own merits rather than inherited.

- **Update 2026-09-25 (RFC-0.34-003): the first survivor is resolved; four remain.**
  **`fjell-semantic-format::wire`** now writes through `Canon` and has a generated
  description, `schema/wire-v1.frozen`, compared in Gate 1 — **18** generated files (17
  before), and the eighteen include every format services exchange across a trust boundary.
  `Canon` gained what the codec needed and **the gap is named**: `scope`, `optional`, `variant`,
  `i64` and `refuse` (all with defaults that write what the codec always wrote, so no
  existing description moved: **17 files unchanged**), and the recorder merges a *set* of samples
  because one encoder run takes one arm of each union. **What the file does not cover, and
  says so in its header:** the decoder (a second, hand-written reading of the same layout —
  checked only by a round trip per sample), the values behind a tag byte, and the encoder's
  refusals and their precedence. Goldens were captured from the **unmodified** encoder
  (183, 47, 159, 94, 47 bytes) before the first edit and are reproduced byte for byte. **Still
  unresolved, unscheduled:** the measurement chain digest, the bundle digest, and the audit and
  net `#[repr(C)]` layouts.

> **CLOSED by RFC-0.35-004, 2026-10-15.** R1 re-derived and confirmed both of that
> RFC's own claims at tip: `compute_chain_digest` needed no new `Canon` primitive
> (the metadata slot is a presence byte plus a **fixed** 32 bytes, written either
> way — not `Canon::optional`, whose body is written only when present, which
> would have described a different format); `compute_bundle_digest`'s one gap was
> a big-endian `u32`. `Canon` gained exactly that one method, `u32_be`, with the
> same treatment RFC-0.34-003's five additions got — a default that writes what
> the encoder already wrote — and **the existing eighteen files are unchanged**,
> confirmed by `frozen.rs`'s own comparison test. Goldens captured from the
> unmodified encoders first (a metadata-absent and a metadata-present case for the
> chain; a short and a `SERVICE_NAME_MAX`-length name for the bundle, plus the raw
> byte stream for one case each); both moved encoders reproduce them byte for
> byte. `compute_bundle_digest`'s `name` carries no length prefix — R4's argument,
> written down rather than assumed: every field after it is fixed-width, so the
> total stream length determines where `name` ends, and the generated file states
> this in a note beside the field rather than leaving a reader to work it out.
> Both files say what they do not cover — nothing reads either stream back, so the
> file and the encoder are the only description a second implementation has — and
> the chain digest's header reads its own `SCHEMA_VERSION`; the bundle digest's
> states plainly that it carries no version field of its own (R6). Both registry
> entries moved from `Survivor` to a generated file (`crates/fjell-schema/tests/
> frozen.rs`'s own four checks re-run clean); the survivor count is down to
> **exactly two**, both **E-073**'s, split out and left untouched. Full detail in
> `rfcs/answers/RFC-0.35-004-two-digests-that-describe-themselves-answer.md`.

## E-066 — a fleet roster's digest covered only its first eight members

- **Claim:** `fjell-fleet-format`'s `roster_digest` is *"the canonical digest of a
  `NodeRoster`"*, and `roster.rs`: *"Opaque reference to a fleet roster (hash of the
  canonical encoding)"*; a roster holds up to `MAX_ROSTER_ENTRIES` = **64** members
  and is what a fleet's policy commits to (`FleetPolicy.roster_digest`).
- **Tree, observed 2026-09-24**, found while surveying the byte producers for
  E-065: the digest stream was built in a fixed **512-byte** buffer by a local
  `write_bytes` that copies `src.len().min(buf.len() - pos)` bytes — **it truncates
  silently**. The stream is 77 bytes of header plus 54 per member, so it holds
  eight members (509 bytes) and drops the rest. **Two rosters that differ only in
  their ninth member had the same digest**, and a signature or policy commitment
  over that digest covered less than the roster. (`policy_digest` had the same
  pattern in a 256-byte buffer, which its maximum, 32 statements = 237 bytes, fits,
  so it was never truncated.) This is the failure `RFC-v0.7.2-002` (C-RB-02) fixed
  in `fjell-snapshot-format` by streaming the digest, left in place here.
- **Failing case first**, on the unmodified digest code
  (`a_change_to_the_last_member_of_a_full_roster_changes_the_digest`):
  `assertion left != right failed: 9-member rosters differing only in the last member share a digest`.
  Eight members passed; nine failed.
- **Not a live hazard today:** nothing outside the crate's own tests calls
  `add_member` (`/usr/bin/grep -a -rn add_member` over `crates` and `tools`,
  controlled against the crate's own hits), and `fjell-fleetd`'s roster self-check
  digests an empty roster. It would have been live at the first fleet of nine.
- **Resolution:** **CLOSED** 2026-09-24, found and fixed inside RFC-0.33-003 — which
  did not name it, so it is flagged there. Both digests are now written through
  `Canon` into a buffer sized from the capacity constants
  (`ROSTER_STREAM_MAX` = 3,533 bytes, `POLICY_STREAM_MAX` = 237), so nothing can fall
  outside them and an overrun would panic instead of truncating. Digests of rosters
  of eight members or fewer and of every policy are **unchanged** (golden digests
  captured from the unmodified encoder on three-member/three-statement samples
  still pass); only rosters of nine or more, whose digest was wrong, change. Nothing
  persisted such a digest (E-044/E-055: nothing reads these formats back), so no
  stored value is invalidated. The two streams now have generated descriptions
  (`fleet-roster-v1.frozen`, `fleet-policy-v1.frozen`).

## E-067 — the ABI snapshot's hash of a braced struct or a trait is its declaration line, so adding a field or a method is zero drift

- **Claim:** `tests/abi/snapshot.json` is the ABI baseline (Gate 4); RFC-0.33-004 D5
  made an enum's hash cover its variants and said why: *"the declaration line says
  nothing about the body"*.
- **Tree, observed 2026-09-25**, while closing E-056: the scanner hashes
  `pub struct AuditRecordBin {` — not its fields — and does not descend into a
  `trait`'s items at all. A test (`a_braced_structs_fields_are_still_outside_its_hash`)
  shows two structs differing by a field hashing alike, against the enum control
  that now differs. Tuple and unit structs are unaffected (their fields are on the
  declaration line). Among the scanned crates are `fjell-abi`, `fjell-audit-format`
  (`#[repr(C)]` layouts, one written raw by the kernel), `fjell-cap` and
  `fjell-service-api` — the surface the baseline exists for.
- **Not fixed here, and why:** the RFC's D5 is about enums, and re-recording every
  struct and trait needs its own drift reading (§C's discipline: name every change)
  that the line was not sized for. The mechanism is the same — one condition beside
  the enum's — so the fix is small and the review is the cost.
- **Resolution:** **ACCEPTED** (architect, 2026-09-25), tracked **0.34**, and in
  `v1-limitations.md`. The mechanism is one condition beside the enum's; the cost is
  reading the drift across the scanned set with §C's discipline, which is exactly
  why it does not belong inside RFC-0.33-004 — a baseline re-recorded without its
  drift read is the instrument this project has twice found reporting on nothing.
  ACCEPTED rather than OPEN for the same reason as E-065: it must be visible in the
  limitations and it must not block a cut. It is the last known blind spot in Gate
  4, and a v1.0 that ships with it ships a baseline that cannot see a field added
  to `AuditRecordBin`.

- **Resolution:** **CLOSED** 2026-09-25 by **RFC-0.34-003 D3, D4**. The scanner's hash for a
  braced `struct`, an `enum` and a `trait` covers the item's **members** (fields, variants,
  trait-item signatures) and its **ABI attributes**; `--dump-members` prints them, so a change
  to a hash can be *named*. The rules are in the tool's own doc, as a table:

  | | | why |
  |---|---|---|
  | comments, doc comments, whitespace, layout; the bracket and trailing-comma spacing a wrapped rendering adds | **out** | cannot change the ABI; a hash that moves on a reflow is regenerated unread |
  | `#[repr(...)]`, `#[non_exhaustive]` | **in** | the layout; what a downstream `match` may assume |
  | `#[derive]`, `#[doc]`, `#[must_use]`, other item attributes | **out** | trait impls and lints, not shape. **Cost stated:** removing `Copy` is not seen |
  | a member's own attributes; **private fields**; field, variant and item **order** | **in** | private fields set a `#[repr(C)]` layout; order is layout, and renumbers implicit discriminants |
  | a trait item's default body | **out** | behaviour, not surface; the signature is in |

  **Demonstrated / controlled:** the test that asserted the blindness
  (`a_braced_structs_fields_are_still_outside_its_hash`) is **inverted**
  (`a_field_added_to_a_braced_struct_changes_its_hash`); a field removed, retyped, renamed,
  reordered or made private each move the hash; `#[repr(C)]` added moves it and `#[derive]`
  does not; a method added, removed or retyped moves a trait hash; and **the reflow control —
  one-line, multi-line, doc-commented, re-aligned, with `#[derive]` and `#[must_use]` added,
  and a method signature wrapped with a trailing comma — hashes identically.** 49 tests (42
  before).

  **What the re-record revealed (§C, D4).** `--verify` *before* regenerating: **37 items
  changed hash — 27 structs, 9 enums, 1 trait — by construction** (the hash now covers
  members and, for enums, `#[repr]`); nothing else moved, and 37 lines of
  `tests/abi/snapshot.json` changed, all of them structs, enums or the trait. The *content*
  of the drift was named by running the new scanner over **every release tag from `0.10.0`** to
  the tip and diffing consecutive member lists (attributes included):

  | Between | What changed |
  |---|---|
  | `0.18.0` → `0.18.1` | `fjell-abi::lease::RevokeOutcome` **appears** |
  | `0.20.2` → `0.21.0` | `fjell-audit-format` and `fjell-bundle-format` join the scanned set: `AuditKind`, `AuditEvent`, `AuditLogHeader`, `AuditPersistRecord`, `AuditRecordBin` (and the bundle items) **appear** |
  | `0.21.2` → `0.21.3` | `InvalidPresentByte= 0x15` → `= 0x15`: **formatting only** |
  | `0.31.0` → `0.32.0` | `fjell-service-api::chunked::FrameError` and `Reassembler` **appear** |
  | `0.32.0` → tip | **`SyscallNumber::Reboot = 120` removed** (`3dd3bc6`, deliberate, RFC-0.33-001 D8); `SysError::TaskTableFull = -35` added (RFC-0.34-002, this line's neighbour); `presentation::Ask` **appears** |

  **Across twenty-two releases no field was removed from, added to, or retyped in a pre-existing
  struct, and no method was removed from or added to the trait.** The only two lines that
  changed in an existing item are the `Reboot = 120` removal and the formatting change above.
  Nothing needed escalating: there was no removed field or method to stop for. (Less drift than
  feared, said as such.) **Survivor:** attributes other than `repr` and `non_exhaustive` are not
  hashed, so a `Copy` removed from a struct is invisible — **except in a published crate (see the
  review's D8, below).**

  **Review ruling D8 (2026-09-25), done:** the **`#[derive]` set enters the hash — sorted, so a
  reorder is free — for a crate that is published, and stays out for the rest.** Which crates are
  published is **read from each crate's `Cargo.toml`** (no `publish = false`), not from a list:
  of the eight scanned crates only **`fjell-abi`** (on crates.io) qualifies, asserted by a test that
  reads all eight manifests. For the other seven the workspace compiler catches a removed derive at
  its use site; for `fjell-abi` there is no use site in this tree. `#[doc]`, `#[must_use]`,
  `#[allow]` stay out everywhere. **Its re-record, read (D4):** `--verify` *before* regenerating:
  **11 items changed hash, all in `fjell-abi`** — 6 structs (`BootInfo`, `LeaseEpoch`, `LeaseId`,
  `ImageId`, `ServiceId`, `TaskId`) and 5 enums (`SysError`, `RevokeOutcome`, `ServiceState`,
  `TaskLifecycle`, `SyscallNumber`) — 11 lines of `snapshot.json`, nothing else. **Drift by the tag walk:**
  the derive sets *appear* at `0.26.0` → `0.27.0`, because `fjell-abi` **became publishable** there
  (`e002306`, 2026-08-27, *"prepare fjell-abi for a crates.io name booking"* removed `publish = false`) —
  the flag changing, not a derive changing. **From `0.27.0` to the tip no derived trait was added to or
  removed from any `fjell-abi` type**; the only changes are the two known variant edits (`Reboot = 120`
  removed, `TaskTableFull = -35` added). Nothing removed; nothing to escalate. **Cost now stated
  narrowly:** a removed derive is invisible in the seven `publish = false` crates.

## E-068 — `fjell-diagnosticsd` sends an audit query `fjell-auditd` has never answered

- **Claim:** `fjell-diagnosticsd` documents an `AUDIT_QUERY` protocol over IPC and
  sends it (`main.rs:98`, with the protocol written out at `:51` and `:87`).
- **Tree, observed 2026-10-13:** `fjell-auditd` mentions `AUDIT_QUERY` **zero**
  times — it drains the audit ring and never serves a query. So a diagnostics audit
  query is sent to a service with no arm for it.
- **Consequence corrected, RFC-0.35-002, 2026-10-14.** This entry originally said
  the query *"returns nothing, silently."* That understates it: `collect_audit_events`
  loops on `recv_msg` until it sees `AUDIT_STREAM_END`, a tag `auditd` never sends,
  and a recv error maps to `(0, 0, 0)` — neither `AUDIT_STREAM_END` nor
  `AUDIT_RECORD` — so the loop `continue`s forever. **The first
  operator-triggered diagnostic bundle hangs the service**, not silently returns
  nothing; nothing in the tree had ever sent the trigger (`BUILD_BUNDLE`/`PUSH`
  each have exactly two sites — their declaration and `diagnosticsd`'s own
  comparison), which is why this had never been seen.
- **Found by:** the implementer, while sweeping comments for RFC-0.34-004 D3; they
  corrected `diagnosticsd`'s comment to say the protocol is unimplemented and raised
  the gap rather than filing it themselves.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-13), **unscheduled**, in
  `v1-limitations.md`. Either `auditd` answers the query or `diagnosticsd` stops
  sending it; what is not acceptable is a request path that reports nothing and
  cannot say why.~~ → **CLOSED** by **RFC-0.35-002**.

  > **Closed by RFC-0.35-002, 2026-10-14.** The hang demonstrated in a scratch
  > build before any fix (a `BUILD_BUNDLE` call that never returns, killed only by
  > the harness's own 30-second timeout) and shown gone after. **Retracted, not
  > answered**: the owner's ruling was to retract rather than build `auditd` an
  > `AUDIT_QUERY` arm it was never designed to carry (see the governing RFC's
  > ruling section). `AUDIT_QUERY`/`AUDIT_RECORD`/`AUDIT_STREAM_END` leave
  > `fjell-service-api`; `collect_audit_events` and `diagnosticsd`'s declared
  > `CAP_AUDITD_EP` (slot 3) are deleted. Every `DiagnosticBundle` now carries an
  > `audit_available: bool` (`fjell-diag-format`, schema regenerated) so a caller
  > can tell "no records" from "not implemented" — the distinction this erratum
  > was filed over — rather than inferring it from a zero count. What designing
  > the query for real requires: a capability decision (who may read the audit
  > log, which right, what badge, revocable how, observed by which tier) that has
  > not been made; see the governing RFC's ruling §1. Full detail in
  > `rfcs/answers/RFC-0.35-002-protocols-and-authority-nobody-serves-answer.md`.

## E-069 — `fjell-secure-transportd` declares four client endpoints, polls one, and says it polls three

- **Claim:** `crates/services/fjell-secure-transportd/src/main.rs:132` — *"In
  v0.4.0-alpha.1 we poll the three client endpoints in round-robin."*
- **Tree, observed 2026-10-13:** four endpoint handles are declared — `CAP_SMGR_EP`
  (1), `CAP_UPGRAD_EP` (2), `CAP_DIAG_EP` (3), `CAP_ATTEST_EP` (4) — and the service
  makes exactly **one** `recv_msg(CAP_…)` call, on `CAP_UPGRAD_EP`. There is no
  round-robin and there are four endpoints, not three. **`diagnosticsd` and
  `attestd` can never be served by it**, and `service-manager`'s endpoint is never
  received on either.
- **Why nothing saw it:** nothing calls the unserved endpoints, so nothing blocks or
  errors; the comment describes the intended loop and reads as a description of the
  code beneath it.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-13), **unscheduled**, in
  `v1-limitations.md`. The comment must stop claiming a loop that does not exist
  whatever else is done; serving the other endpoints is a design decision, not a
  correction.~~ → **CLOSED** by **RFC-0.35-002**.

  > **Closed by RFC-0.35-002, 2026-10-14.** Retracted, not served: `CAP_DIAG_EP`
  > and `CAP_ATTEST_EP`, the two declared-and-never-received-on client endpoints
  > this entry named, are deleted — re-derived at this line's own tip, unchanged
  > from the original finding. `CAP_SMGR_EP` (send-only, readiness) and
  > `CAP_UPGRAD_EP` (this service's one real receive) stay. The comment at the
  > top of the IPC loop no longer claims a round-robin; it describes the one
  > endpoint this service receives on. Full detail in
  > `rfcs/answers/RFC-0.35-002-protocols-and-authority-nobody-serves-answer.md`.

## E-070 — the update-index fetch has never completed, and its tier is one of the two that are not gated

- **Claim:** `fjell-upgraded::fetch_update_index` opens a metadata channel through
  `secure-transportd` and returns the channel on success.
- **Tree, observed 2026-10-13:** it returns `Some(channel_id)` only if both replies
  arrive with the expected tags, and **the implementer measured that it has always
  returned `None` against a real `secure-transportd`**. The channel-kind word its
  open request should carry is **never carried** — E-034's class, the one of four
  cases where a dropped word was read by a real receiver, which always sees `0`.
- **Why this one matters more than its neighbours:** it is **behaviour**, not a
  promise. And it sits in the one area of the tree whose QEMU tiers — `store` and
  `upgrade` — are **not release-gated and have no emitting scenario**, so nothing
  would have caught it and nothing will catch the next one.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-13), tracked **RFC-0.35-001**
  (accepted 2026-10-14; re-tracked from the bare milestone `0.35` when that RFC was
  written, since the closing RFC is now known), in `v1-limitations.md`. **0.35's
  first line**, with the emitting scenario for the `upgrade` tier in it: a silently broken path in the
  only unexercised area is the shape this project exists to refuse. The causal chain
  from the uncarried word is the implementer's measurement and is to be re-derived,
  not assumed, by whoever takes the line.~~ → **CLOSED** by **RFC-0.35-001**.

  > **Closed by RFC-0.35-001, 2026-10-14.** Re-derived, not assumed: the uncarried
  > channel-kind word was never the first cause — `upgraded` sent on slot 6,
  > `secure-transportd` received on slot 2, and neither slot existed (E-072). With
  > the capability installed (E-072's own closure) and both words carried for real
  > (R6), `fetch_update_index` was called for the first time ever (it had been a
  > `pub fn` nothing called) and reached a real round trip: `OpenChannel` succeeds,
  > a TLS handshake is attempted and **correctly fails closed** —
  > `fjell-sxt-crypto`'s own doc comment: no real certificate verification exists
  > yet, in `v1-limitations.md` already — so `fetch_update_index` still returns
  > `None`, now for an honest, already-disclosed reason instead of a message that
  > never arrived. **This does not mean the update path fetches anything real**
  > (the RFC's own non-goal) — it means the one defect this erratum tracked, a
  > silently vanishing message, is gone. `upgrade.toml`'s four markers now have a
  > real emitting scenario (R7) and the tier is release-gated; `store`'s is scoped
  > as its own candidate, named in this entry's own amendment above. Full detail in
  > `rfcs/answers/RFC-0.35-001-the-capabilities-the-update-path-never-had-answer.md`.
- **Amended 2026-10-14, at 0.35's scoping.** This entry first said the emitting
  scenarios for **both** `store` and `upgrade` belonged in the same line as the fix.
  **That was wrong about `store`, and it was wrong because I had not read for it.**
  `upgrade`'s four markers are reachable from machinery that exists — `verifyd`'s
  `VERIFY_FAIL` arm, `fjell-bootctl`'s slots from 0.33's A/B boot control, and
  `upgraded`'s own `confirm`. `store`'s four are not: `fjell-storaged` contains **no**
  CRC, superblock, mirror or recovery code (0 hits for each at this tip), so
  "add an emitting scenario" there means **implementing a store that can reject** —
  a feature line, not a test line. The host model `fjell-store-model` (299 lines,
  properties S1–S3 under proptest) is its specification and is the right starting
  point, but it is a model and refines nothing in the guest today. Scoped as its own
  candidate accordingly.
- **A second observation, from reading the mechanism rather than the measurement:**
  the fetch fails **closed** today only because `ChannelTable::new` starts `next_id`
  at `1`, so the absent word's `0` matches no live channel. That is arithmetic luck,
  not a decision — and `next_id` is `wrapping_add(1)`, so the invalid id is inside
  the space the allocator will eventually hand out. Whoever takes this line must make
  `0` invalid **by construction** and say so, not leave the fail-closed behaviour
  resting on where the counter happens to start.

## E-071 — `fjell-repro-check` treats an unrecognised flag as "do the expensive thing"

- **Claim:** the tool's usage line offers `[--artefacts <dir>] [--build-cmd <cmd>]
  [--skip-build]`, and `--skip-build` is the fast, read-only mode.
- **Tree, observed 2026-10-13:** flags are read with
  `args.iter().any(|a| a == "--skip-build")`, so **any unrecognised argument is
  silently ignored** and the tool falls through to its full two-build mode — which
  rebuilds into the shared `target/` and can race a concurrent `test-all`. There is
  **no `--help`**, so the natural way to ask what the flags are is the way to trigger
  the expensive path.
- **This has now happened twice.** It was recorded as a note after a prebuilt rebuild
  earlier in 0.33, and it happened again at RFC-0.34-004, where
  `fjell-repro-check -- --help` fell through to a real two-build run beside a live
  `test-all` — disclosed by the implementer, killed by a broken pipe before any write
  completed, and verified afterwards to have corrupted nothing.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-13), tracked **RFC-0.35-003**
  (accepted 2026-10-14; re-tracked from the bare milestone `0.35` once the closing
  RFC existed), in `v1-limitations.md`. An unknown flag must **exit non-zero with
  the usage**, and
  `--help` must print it; closing it needs the failing case shown — an unknown flag
  that used to start a build and now does not. It is also release-handoff trap 7's
  rule in a second instrument: *one `test-all` at a time per tree*, which an
  accidental build violates.~~ → **CLOSED** by **RFC-0.35-003**.

  > **Closed by RFC-0.35-003, 2026-10-14.** Demonstrated both ways: a scratch-tree
  > transcript of `fjell-repro-check -- --help` starting a full two-build run
  > (`build 1 took 7.83s`, `PASS (33 artefacts identical)`, never a usage line) and
  > the same invocation, after the fix, printing usage and exiting 0. An
  > unrecognised argument now exits non-zero with the usage; `--help`/`-h` prints
  > it and exits 0; neither starts a build. `--artefacts <dir>`, documented and
  > never implemented, is removed rather than carried forward as a second instance
  > of this entry's own defect.
  >
  > **The sweep (R4) found a live instance, not just the pattern.** Two other tools
  > in `tools/` shared the shape (no `--help`, no rejection) and are fixed the same
  > way — `fjell-unsafe-audit`, `fjell-mmio-audit`. Fixing `fjell-unsafe-audit`
  > surfaced a real bug its old silence had been hiding: **four call sites**
  > (`release-rehearsal` Gate 2, `test-all` tier 3, the trust report's §5, and CI's
  > own `ci-unsafe-audit` job) pass `--workspace .` — `fjell-mmio-audit`'s flag
  > name, not this tool's own (`--root`) — silently ignored before this line,
  > harmless only because the ignored value equalled `root`'s own default either
  > way. All four, plus three documentation pages giving the same wrong command,
  > corrected to `--root`; each command run for real before being written down.
  > Full detail in
  > `rfcs/answers/RFC-0.35-003-instruments-that-answer-the-question-you-asked-answer.md`.

## E-072 — five services declare CSpace slots the kernel never installs, and two of them spin forever on the absence

- **Claim:** `fjell-secure-transportd`, `fjell-diagnosticsd`, `fjell-upgraded`,
  `fjell-attestd` and `fjell-netd` each declare a *"CSpace layout"* (the comment is
  `diagnosticsd`'s own words, `main.rs:24`) of named capability slots, and address
  their peers through it: `transportd` receives on slot **2** and sends on **1**;
  `diagnosticsd` receives on **1** and sends on **0**, **3**, **4**; `upgraded` uses
  **6**; `attestd` **5**; `netd` **1**.
- **Tree, observed 2026-10-14 at `9dc6454`:** `crates/fjell-kernel/src/task/spawn.rs`
  installs, for **every** image, exactly two things — slot **0** (the task's own
  endpoint, object taken from a per-image `match` that **falls to the shared object
  `0`** for all five of these services) and `SERVICE_READY_SEND_SLOT`. Every further
  install is inside an `if image_id == …` block, and those blocks exist only for
  `BOOTCTL`, `SERVICE_MANAGER`, `DRIVER_UART`, `NEG_TEST`, `SAMPLE_SERVICE`,
  `SEMANTIC_STREAM`, `SVC_PRESENTATION_LIAR`, `PROXY_TEXT`, `CAP_BROKER` and the
  MMIO-region holders. **There is no block for any of the five.** So **eleven
  declared slots hold nothing**, and every IPC addressed through them fails the
  capability check.
- **Control, so this is not an artefact of reading one file:** the kernel's other
  install site (`main.rs:1064`–`1331`) populates **`init`'s** CSpace, not the
  services'; and none of the three worst-affected services acquires a capability at
  runtime — `cap_broker`/`cap_install`/`sys_cap` appear **0** times in each of
  `secure-transportd`, `diagnosticsd`, `upgraded` (control: `fjell-cap-broker`
  itself matches).
- **Why it is worse than a dead path.** `sys_ipc_recv`
  (`crates/fjell-kernel/src/cap/syscall.rs:552`) resolves the handle with
  `cs.get(ep_h)` and, on `Err`, **returns the error immediately — it does not
  block** (an empty slot yields `Err(InvalidCap)`; `fjell-neg-test:109` already
  records that shape for `sys_cap_inspect`). Both services then map
  `Err(_) => (0, 0, 0)`, and tag `0` is in neither protocol's vocabulary
  (`SxtTag::from_u16(0)` → `None`; `diagnosticsd` compares against `0x401`/`0x403`),
  so both fall out of the bottom of their event loop and re-enter it at once.
  **`secure-transportd` and `fjell-diagnosticsd` busy-spin for the lifetime of every
  boot**, each under a comment describing the work it is doing.
- **Observed, 27 boots:** `secure-transportd` prints `starting` then `ready` and
  **never one of its three per-outcome lines** (`channel opened`, `handshake
  failed`, `channel table full`) in any recorded serial log. Control: logs from the
  same boots carry real traffic lines for services that do receive.
- **Two readiness notifications are also wrong, in two different ways.**
  `transportd:128` *"Notify service-manager we are ready"* sends on slot **1**,
  which is empty — the send simply fails. `diagnosticsd:33` does the same on slot
  **0**, which is **its own** endpoint on the **shared** object `0`, so the
  notification goes to whoever else receives there. Nine services use
  `SERVICE_READY_SEND_SLOT`, which RFC-0.28-001 installed uniformly for exactly
  this reason; these two do not. `fjell-netd:50` states the hazard in its own
  comment — a fixed install *"instead of a per-image declaration that has to be
  remembered to wire up"* — two lines above a per-image declaration nobody wired up.
- **What this means for E-070.** The uncarried channel-kind word is **not** the
  first cause of the update-index fetch failing. The IPC never happens at all:
  `upgraded` sends on slot 6 and `transportd` receives on slot 2, and neither slot
  exists. E-070's amendment told whoever takes that line to re-derive the chain
  rather than assume it; **this is the chain**, and it sits under the word.
- **Why nothing saw it:** the service-side slot layout and the kernel-side install
  are **two independent declarations of one topology**, and no gate compares them.
  Gate 11's callsite conformance checks LEASE / CAP / SYSCALL / BCB callsites, not
  this. Every affected tier passes, because nothing asserts that these services ever
  exchange a message.
- **Found by:** the architect, 2026-10-14, while scoping 0.35 — specifically while
  deciding E-068/E-069's direction, which could not be decided without knowing
  whether the endpoints in question exist.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-14), tracked **RFC-0.35-001**,
  in `v1-limitations.md`. Folded into 0.35's first line, because **E-070 cannot be
  closed without it**. What closing it requires: **one** declaration of each
  service's CSpace layout that the kernel install and the service agree on by
  construction, and **a gate that fails when a service names a slot the kernel does
  not install for it** — the absence of that comparison is the defect; the eleven
  slots are its instances. Separately and not optionally: **a recv error must not be
  a tight loop.** `attestd`'s and `netd`'s own consequences are **not re-derived
  here** and must be, individually, by whoever takes the line — they are recorded as
  the same class, not as the same outcome.~~ → **CLOSED** by **RFC-0.35-001**, with
  **`attestd` and `netd` named as survivors**.

  > **Closed by RFC-0.35-001, 2026-10-14, for the update path; two survivors
  > named, not rounded into this line.** R1 re-derived both controls: the
  > kernel's `init`-only install site is a different one (`main.rs`, not
  > `spawn.rs`); `cap_broker`/`cap_install`/`sys_cap` still appear 0 times in
  > `secure-transportd`, `diagnosticsd`, `upgraded`. **R2, taken live before any
  > fix** (scratch instrumentation, a counter printed every 10,000 iterations):
  > `secure-transportd` reached **4,380,000+ iterations in a single 60-second
  > boot**, confirming the spin — and confirming it does not freeze the
  > machine, because the kernel's trap-return path re-enters the scheduler on
  > *every* ecall, including a failed one, so other runnable tasks still get
  > their turn. **R3/R4**: a new Gate 12 subcheck, `capability-topology`,
  > enumerates the same eleven slots this entry names and checks each two
  > ways — the service still declares it (so the table cannot go stale) and
  > `spawn.rs` installs it. Its first run, before `spawn.rs` changed, printed
  > all eleven as declared-but-uninstalled; nine are marked `waived_by` a
  > named line (`RFC-0.35-002`, or — for `secure-transportd`'s own slot 1, a
  > readiness send superseded by `SERVICE_READY_SEND_SLOT` and never this
  > line's business either) and do not fail the gate; the two the update path
  > needs do, until fixed. **R5**: one shared endpoint object,
  > `UPDATE_CHANNEL_EP_OBJECT`, with a SEND|RECV capability in both
  > `secure-transportd` (slot 2) and `upgraded` (slot 6) — nothing else
  > installed for either. **R6**: the channel-kind and channel-id words are
  > carried for real now (`sys_ipc_send_words`, restoring what RFC-0.34-004
  > §C named as its own line); channel id `0` is invalid by construction
  > (`INVALID_CHANNEL_ID`, checked in `find_mut` regardless of state, not
  > inherited from `next_id`'s starting value). **Demonstrated live**: with
  > the capability installed, `upgraded`'s first-ever call to
  > `fetch_update_index` now reaches `secure-transportd` for real — a channel
  > opens, a TLS handshake is attempted and correctly fails closed (no real
  > certificate verification exists yet, a different, already-known
  > limitation, not this one's) — instead of the message never arriving at
  > all. **The general case, not just the two fixed slots**: both busy-spin
  > sites now `sys_yield()` on a recv error rather than re-entering at once;
  > `diagnosticsd`'s own loop still receives on an unfixed slot
  > (RFC-0.35-002's), so it still errors every iteration, but no longer
  > wastefully. **`attestd` and `netd` are named as survivors, not closed
  > here — and re-derived individually, not rounded in, per this entry's own
  > instruction that same class is not same outcome.** Neither spins.
  > `attestd`'s `push_attestation` is the only caller of its declared slot 5
  > (`CAP_SXT_EP`) and has **zero call sites anywhere in the tree** — a dead
  > `pub fn`, not a live loop, so `sxt_recv`'s `Err(_) => (0, 0)` on the
  > missing capability is never reached at runtime at all; `attestd`'s own
  > main loop receives on slot 0 (`EP_SLOT`), not slot 5. `netd`'s declared
  > slot 1 (`CAP_DRV_EP`) has **no reference anywhere outside its own `const`
  > declaration** — `recv_msg` hardcodes `sys_ipc_recv_msg(0)`, never
  > `CAP_DRV_EP.0`. Both are unreachable dead declarations, not busy-spins:
  > a materially better outcome than `secure-transportd`'s and
  > `diagnosticsd`'s, named rather than assumed. `secure-transportd`'s and
  > `diagnosticsd`'s wrong readiness-notification slots (named in this entry)
  > are also untouched, unrelated to this re-derivation. Full detail in
  > `rfcs/answers/RFC-0.35-001-the-capabilities-the-update-path-never-had-answer.md`.

## E-073 — two `#[repr(C)]` wire layouts are described by nothing a gate compares, and one is written raw by the kernel

- **Split from E-065, 2026-10-14**, where both were two of five survivors. E-065
  keeps the two digest streams, which are bounded; these two are not, for one
  reason that belongs to the kernel.
- **Claim:** RFC-0.33-003 D6 — *"every format written to disk or sent over IPC has a
  file or a recorded reason; 'nobody wrote one' is not a reason."*
- **Tree, observed 2026-10-14:** both crates are typed
  `Exclusion::Survivor` in `fjell_schema::registry::EXCLUSIONS`, so neither is a
  gap nobody noticed — but **the bytes are described by nothing a gate compares**:
  - **`fjell-audit-format`** — `AuditRecordBin`, written **raw by the kernel's
    `sys_audit_drain`**, plus `AuditPersistRecord` and `AuditLogHeader`.
  - **`fjell-net-format`** — `NetDescriptorHeader` and `NetDriverPacket`; nothing
    outside the crate uses either today.
- **Why it is not simply scheduled with the rest:** the layouts are `#[repr(C)]` and
  padding-free with compile-time size assertions, so a named-field serialiser **can**
  write the same bytes — that part is ordinary work. What is not ordinary is that
  closing `AuditRecordBin` honestly means **changing where the kernel writes an audit
  record**, on the path that every audit entry in the system takes. A description
  that describes a serialiser the kernel does not use would be the E-014 class: a
  file asserting coverage of bytes nobody writes that way.
- **RFC:** RFC-0.33-003 -- its **D6** is the claim; re-marked `Implemented-with-Errata` 2026-11-23.
- **Resolution:** **ACCEPTED** (architect, 2026-10-14), **unscheduled**, in
  `v1-limitations.md`. What closing it needs, so it is not re-derived: named-field
  serialisers producing **byte-identical** output against goldens captured from the
  present layouts first; then the kernel's raw write moved onto the serialiser as a
  **separate, kernel-side** change with its own demonstration that the bytes did not
  move. Until the kernel half is designed, `fjell-audit-format` stays a survivor and
  says why. `fjell-net-format` has no kernel dependency and may go first.
- **The `fjell-net-format` half examined 2026-11-15, scoping 0.44 — and a line to close it was
  withdrawn before it was written, on this entry's own reasoning.** A schema for those two types
  was scoped, then refused: **neither has any consumer.** `netd` imports `MAX_SESSIONS`,
  `NetDeviceDescriptor`, `NetIpcTag`, `NetSession`, `SessionError`, `SessionId`, `SessionState` —
  neither of them. `driver-virtio-net`'s unlinked `src/core/` imports `NET_DESCRIPTOR_PAYLOAD`,
  `NET_RING_DESCRIPTORS`, `NetDeviceState`, `NetMac` — neither of them. **`NetDescriptorHeader` is
  not even re-exported** from the crate's `lib.rs` and has no use beyond its definition;
  `NetDriverPacket` has an `impl` and three tests, all inside the crate.
  - **So nothing writes those bytes, and describing them would be "a file asserting coverage of
    bytes nobody writes that way"** — the E-014 class this entry names and refuses, three bullets
    above, about its *other* half. The architect was one commit from doing in the net half what
    this entry forbids in the audit half.
  - **And D6 is already satisfied for them.** Its rule is *"a file **or a recorded reason**"*;
    these are written nowhere and `fjell-schema`'s registry carries the reason. The
    `Exclusion::Survivor` entry **is** the compliant answer, not a gap in it.
  - **What they actually are: dead declarations waiting on the virtio-net driver decision.** They
    are the wire types a real driver would need, in a crate whose first-named consumer
    RFC-0.43-003 reduced to a 44-line stub. Their fate belongs with the 1,293-line `src/core/`
    library that line kept deliberately — delete both together, or keep both with the exclusion.
    **Writing a description in the meantime would manufacture coverage.**
  - **The audit half is unaffected** and remains the only part of this entry with a real closure
    path, which is kernel-side: `AuditRecordBin` is still written raw at
    `trap/syscall.rs:782`, on the path every audit record takes.

## E-074 — two capability-addressing functions that no caller reaches, inside an entry that is now closed

- **Split from E-072 at its closure, 2026-10-14**, where `fjell-attestd` and
  `fjell-netd` were named as survivors. They are a **different defect with a
  different remedy**, which is why they get a number rather than living on inside a
  CLOSED entry: E-072 is *declared but not installed*, and its remedy is install or
  waive; this is *built and never wired to a caller*, and its remedy is call it or
  delete it.
- **Claim:** `fjell-attestd` offers `push_attestation`, which addresses
  `secure-transportd` through its declared slot **5** (`CAP_SXT_EP`); `fjell-netd`
  declares slot **1** (`CAP_DRV_EP`) for its driver.
- **Tree, observed 2026-10-14 at `78e1637`**, re-derived by the implementer
  individually rather than inferred from E-072's shared shape (the handoff required
  that, and they did it):
  - `attestd`'s `push_attestation` is the **only** user of slot 5 and has **zero
    call sites anywhere in the tree** — a dead `pub fn`. Its own main loop receives
    on slot 0 (`EP_SLOT`), so the missing capability is never reached at runtime.
  - `netd`'s `CAP_DRV_EP` has **no reference outside its own `const` declaration**;
    `recv_msg` hardcodes `sys_ipc_recv_msg(0)`.
- **Why this is materially better than E-072's two spinners, and still not
  acceptable:** neither busy-spins, because neither path runs at all. But a function
  that addresses a peer through a capability nobody installed, with no caller, is a
  promise in the shape of code — the next person to call it gets E-072's failure,
  and the `Err(_) => (0, 0)` arm underneath it will convert that into a plausible
  zero.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-14), tracked **RFC-0.35-002**, in
  `v1-limitations.md`. It belongs there and not in RFC-0.35-001 because the decision
  is the same one that line is already making for `diagnosticsd` and `transportd`:
  **serve it or retract it**, and the ruling in that RFC — retract — applies by the
  same four arguments. Deleting a dead `pub fn` is the cheapest honest outcome; if
  either is kept, it needs a caller and a capability in the same line, not a
  declaration waiting for one.~~ → **CLOSED** by **RFC-0.35-002**.

  > **Closed by RFC-0.35-002, 2026-10-14.** Retracted, as ruled. `attestd`'s whole
  > "Remote attestation push" section — `push_attestation`, `CAP_SXT_EP` (slot 5),
  > and the `sxt_send`/`sxt_recv` helpers only it called — is deleted, not just
  > the function: nothing else in the tree referenced any of it. `netd`'s
  > `CAP_DRV_EP` (slot 1) is deleted the same way. Found in passing, worth
  > recording rather than silently sidestepped: `push_attestation`'s own write to
  > `CACHED_NONCE`, a `static mut`, would have page-faulted the moment it ran —
  > a service's image is mapped `R | X | U`, never `W`, the same constraint
  > `fjell-semantic-stream`'s own module doc already documents for a different
  > service — a second, previously-latent defect this deletion removes rather
  > than needing to fix. Full detail in
  > `rfcs/answers/RFC-0.35-002-protocols-and-authority-nobody-serves-answer.md`.

## E-075 — two services announce their readiness to nobody, each under a comment saying otherwise

- **Carried out of E-072 at its closure, 2026-10-14**, where it was named in the
  entry's own body — *"Two readiness notifications are also wrong, in two different
  ways"* — and then left behind when `attestd` and `netd` were carried out as E-074.
  **A live defect whose only home is a CLOSED entry is not tracked**, and this
  register has spent a milestone correcting exactly that shape. The architect's
  omission, not the implementer's.
- **Claim:** `crates/services/fjell-secure-transportd/src/main.rs:160` —
  *"Notify service-manager we are ready."* `crates/services/fjell-diagnosticsd/src/main.rs:164`
  sends `proto::READY` to `CAP_SMGR_EP`.
- **Tree, observed 2026-10-14 at `3d78826`:** neither notification reaches
  `service-manager`, in two different ways.
  - `transportd`'s `CAP_SMGR_EP` is **slot 1**, which `spawn.rs` never installs
    (E-072's own waiver names it *"superseded by `SERVICE_READY_SEND_SLOT`"*), so the
    send fails the capability check and returns an error the `let _ =` discards.
  - `diagnosticsd`'s `CAP_SMGR_EP` is **slot 0** — its **own** identity endpoint on
    the **shared** object `0`. The tag goes to whichever service receives there,
    which is not `service-manager`.
- **Why nothing saw it:** RFC-0.28-001 installed `SERVICE_READY_SEND_SLOT`
  uniformly for every image precisely so readiness could not be sent to the wrong
  place, and **nine** services use it. These two never adopted it and kept their own
  constant. Nothing compares a readiness send against that slot, and no tier asserts
  that either service is seen ready.
- **Resolution:** **ACCEPTED** (architect, 2026-10-14), **unscheduled**, in
  `v1-limitations.md`. What closing it needs: both services send readiness through
  `fjell_service_api::ready::SERVICE_READY_SEND_SLOT` like the other nine, their own
  `CAP_SMGR_EP` constants go, and something asserts that `service-manager` actually
  observes them — the last part being the reason this is not simply a two-line edit.
  Until then **the comments must not say the notification happens**; that part is
  corrected now, in this review, because a comment claiming a delivery that fails is
  the defect class this milestone exists to remove.

> **CLOSED by RFC-0.36-001, 2026-10-15.** Both services send readiness through
> `fjell_service_api::ready::SERVICE_READY_SEND_SLOT` now, matching the nine that
> already did; their own `CAP_SMGR_EP` constants are gone (`capability-topology`'s
> `SECURE_TRANSPORTD` slot-1 waiver is gone with it — the declaration no longer
> exists to discover). The "something asserts service-manager observes them" half
> this entry named as the real cost is a new per-service observable,
> `NEG:SVC:FORMERLY_SILENT_READY_OBSERVED:PASS`, set only when
> `service-manager`'s own endpoint has received `SERVICE_READY` from **both**
> `DIAGNOSTICSD` and `SECURE_TRANSPORTD` — not merely that `READY_ACCEPTED`'s
> aggregate threshold was met, which neither service's absence from the prior
> eight could prove either way. `READY_ACCEPTED_THRESHOLD` raised **8 → 10**, since
> the true count of images that send `tags::SERVICE_READY` is now 10 and leaving it
> at 8 would itself have become the stale claim this register exists to catch.
> Asserted in `tests/qemu/profiles/svc.toml`, confirmed live: both readiness lines
> and the new marker appear in the profile's own serial log, in order, before
> `READY_ACCEPTED` fires.

## E-076 — a diagnostic bundle reports a measurement head of zeros when it could not ask for one

- **Claim:** `fjell-diagnosticsd`'s `build_bundle` fills
  `DiagnosticBundle::measurement_head` with the measurement chain's head, queried
  from `measuredd`.
- **Tree, observed 2026-10-14 at `3d78826`:** `query_measurement_head` sends on
  `CAP_MEASUREDD_EP` — **slot 4, which `spawn.rs` never installs** — and on a recv
  error or an unexpected tag **returns `Digest32([0u8; 32])`**. The bundle then
  carries thirty-two zero bytes in the field that attests what the system measured,
  **indistinguishable from a real digest**, with no flag saying the value was never
  obtained. `push_bundle` shares the shape on slot 2 but fails *closed* — it returns
  `false` and the caller replies `PUSH_FAULT` — so the defect is the measurement
  head alone.
- **This is the mechanism E-074's own entry predicted**, one line before it was
  closed: *"the next person to call it gets E-072's failure, and the
  `Err(_) => (0, 0)` arm underneath it will convert that into a plausible zero."*
  E-074's two functions had no caller. This one does: `build_bundle`, from the main
  loop's `BUILD_BUNDLE` and `PUSH` arms — as reachable as the hang RFC-0.35-002
  demonstrated and fixed, by the same scratch capability install.
- **The asymmetry is what makes it an erratum rather than a note.** RFC-0.35-002
  established the principle in its own words — *"a caller must be able to tell 'no
  records' from 'not implemented'"* — and added `DiagnosticBundle::audit_available`
  so the audit section could not be silently empty. **The measurement head, in the
  same struct and the same commit, still fails open to zeros.** The bundle now
  states honestly that it has no audit events and claims falsely that it measured
  nothing.
- **Why nothing saw it:** nothing in the tree sends `BUILD_BUNDLE`, so no bundle is
  ever built outside a scratch harness; and a zero digest is a valid `Digest32`, so
  no decoder refuses it.
- **Found by:** the architect, 2026-10-14, reviewing RFC-0.35-002 — by asking what
  the remaining `capability-topology` waivers would mean once the line they name had
  finished.
- **Resolution:** **ACCEPTED** (architect, 2026-10-14), **unscheduled**, in
  `v1-limitations.md`. Not a correction to RFC-0.35-002: that line's scope was the
  audit query, and it is the line's own principle that condemns this. What closing it
  needs: either the field carries its own availability, as `audit_available` now
  does, or the bundle refuses to be built without a measurement head — **not** a zero
  that reads as a measurement. The same question then applies to every other field
  filled from a slot nobody installs.

> **CLOSED by RFC-0.36-001, 2026-10-15.** `DiagnosticBundle` gains
> `measurement_head_available`, adjacent to the field it qualifies, set `true` only
> by `query_measurement_head` itself when a real `MEASUREDD_HEAD_REPLY` was
> received — the code that obtains the value is the only code that may say so
> (confirmed: no other call site can set it). `write_canonical` zeroes
> `measurement_head` in the digest whenever the flag is `0`, regardless of what the
> struct happens to hold, so a stale or mismatched raw value cannot leak through
> either. `DIAG_BUNDLE_VERSION` 2 → 3; `bundle-v1.frozen` regenerated; `golden.rs`'s
> stored digest updated with a note citing the bump. The sweep this entry asked for
> ("the same question then applies to every other field") is what found E-079 and,
> through it, E-080.

## E-077 — `cargo xtask bench`'s `--baseline`/`--check` flags fail open to "just print" on a typo

- **Claim:** `cargo xtask bench [--baseline] [--check]` — `--baseline` writes a
  fresh `benches/baseline.json`; `--check` fails if any metric exceeds its
  tolerance band.
- **Tree, observed 2026-10-14:** `crates/fjell-tools/src/bench.rs::cmd_bench`
  reads both with `args.iter().any(|a| a == "--baseline")` / `"--check"`. A
  typo'd or misremembered flag — `--basline`, `--record` — matches neither,
  and `cmd_bench` silently falls to its **default** arm: run the benches,
  print the results, exit `SUCCESS`. A user who meant to write a new baseline
  gets a printout and believes they recorded one; a user who meant to gate on
  tolerance gets a printout and believes they checked it, with `cargo xtask
  bench`'s own exit status reporting success either way.
- **Found by:** the implementer, 2026-10-14, during RFC-0.35-003 R4's own sweep
  of `crates/fjell-tools/` and `tools/` for the same unrecognised-argument
  shape E-071 named — filed rather than fixed, per that requirement's own
  instruction.
- **A different defect from E-071's own shape, named rather than folded in
  (R4's own instruction).** E-071 was an unrecognised argument silently
  triggering the **more expensive** of two modes; this is an unrecognised
  argument silently triggering the **cheapest** of three, with the two
  consequential modes — write, check — both skipped without a word said about
  it. Every path already runs the one genuinely expensive step (`cargo bench`
  itself), so there is no race-with-`test-all` hazard E-071 had; the hazard
  here is silent loss of the caller's actual intent.
- **Resolution:** **ACCEPTED** (architect, 2026-10-14), **unscheduled**. An
  unrecognised argument to `cmd_bench` should be rejected with a usage line,
  the same shape `fjell-repro-check`, `fjell-unsafe-audit` and
  `fjell-mmio-audit` now use — not repaired here, per R4's own scope: report
  the same defect, fix it; file what turns out to be a different one.
- **The sweep's one named-not-filed case, recorded here so it is not only in an
  answer document** (architect, at review, 2026-10-14).
  `tools/fjell-readiness-check` has **both** ingredients of E-071's predicate —
  no `--help`, and an unrecognised argument silently accepted — and **not** the
  consequence: its single behaviour is a cheap read of `v1-readiness.md`, so a
  mistyped flag selects nothing different and costs nothing. The implementer
  judged it outside R4's bound and named it in the sweep table rather than
  repairing it; **that judgement is right**, and R4's own wording ("fix the same
  defect; file the rest") left a third case it did not describe — neither fixed
  nor filed, but reasoned about. It is reasoned about **here** now. If it ever
  grows a second mode, it acquires E-071's shape on that day and must be fixed
  then, not swept again.
- **Three tools, one exit-code contract** (architect, at review, 2026-10-14). The
  three repairs first returned **1** for a usage error in `fjell-repro-check` and
  `fjell-mmio-audit` and **2** in `fjell-unsafe-audit`, and `fjell-mmio-audit`'s
  own module doc said *"exits 2"* beside code that exited 1. `1` is already
  "the artefacts are not reproducible" / "a site is missing its annotation" — the
  loudest thing either tool can say — so a mistyped flag would have been reported
  to a caller as a real finding. All three now exit **2** for a usage error and
  keep **1** for a finding, which is what `fjell-unsafe-audit` had right first.

> **CLOSED by RFC-0.36-002, 2026-10-15.** `cmd_bench` now rejects an
> unrecognised argument with its usage printed, exiting **2** — confirmed at
> the shell (`cargo xtask bench --nonsense`; `$? == 2`), not merely from the
> function's own return value: unlike the three precedents, `cmd_bench`
> returns its `ExitCode` to `fjell-tools`' own dispatcher rather than from a
> standalone `main`, and the dispatcher was shown to preserve it rather than
> assumed to. `--help`/`-h` print the usage and exit 0 without running a
> benchmark; every flag `--help` names (`--baseline`, `--check`, `--fast`,
> `--help`, `-h`) exists. `1` is unchanged: a metric exceeding tolerance or a
> failed baseline write. The typo this entry was filed over
> (`cargo xtask bench --basline`) now exits 2 instead of running the full
> benches and exiting 0 — demonstrated before and after the fix, not only
> the absent case. The fourth application of E-071's remedy, same exit-code
> contract as the three precedents (RFC-0.35-003), the mistake in that
> family's second application (the `1`-vs-`2` split) not repeated.

## E-078 — `fjell-diagnosticsd` cannot be asked for anything, and every path inside it is dead

- **Filed 2026-10-15, at 0.36's scoping.** Not a new discovery: the fact appears
  inside **E-068**'s closure (*"nothing in the tree had ever sent the trigger"*) and
  inside **E-076**'s own *"why nothing saw it"*. It has never been an entry, and it
  is **absent from `v1-limitations.md`**. That is the third time this milestone a
  live fact has been found living only inside another erratum's body — E-074 and
  E-075 were the first two — and the reason it matters here is that it is the
  **premise** of E-075 and E-076: both are latent *because* of it.
- **Claim:** `fjell-service-api::diagnosticsd` declares a six-constant protocol —
  `READY`, `BUILD_BUNDLE`, `BUNDLE_READY`, `PUSH`, `PUSH_ACK`, `PUSH_FAULT` — and
  `fjell-diagnosticsd` implements a service that builds and pushes signed
  diagnostic bundles (RFC v0.4-005).
- **Tree, observed 2026-10-15 at `8c53796`:** every path is dead.
  - **It cannot receive.** `CAP_TOOLS_EP` is slot **1**, which `spawn.rs` installs
    for no image. The main loop errors on every iteration and yields, disclosing
    once (RFC-0.35-002 R5).
  - **Nothing can ask it.** `BUILD_BUNDLE` and `PUSH` each have exactly **two**
    sites tree-wide: the declaration, and `diagnosticsd`'s own comparison. No
    sender exists.
  - **It cannot reach `measuredd`** (slot 4, uninstalled) — which is E-076, the
    zero digest.
  - **It cannot push** (slot 2, uninstalled) — `push_bundle` fails closed and
    replies `PUSH_FAULT`, which is honest.
  - ~~**Its readiness announcement reaches its own endpoint** — E-075.~~
    **Corrected 2026-10-15, by RFC-0.36-001's own closure of E-075:** it now
    reaches `service-manager`, confirmed live. Every other symptom above is
    unchanged — this service still cannot receive, cannot be asked, cannot
    reach `measuredd`, and cannot push.
- **Why this is the entry and the others are its symptoms.** E-075 and E-076 are
  both *claims a component cannot keep*, and both are harmless **today** only
  because nothing reaches the component. Fixing them makes an unreachable service
  honest, which is worth doing — a latent falsehood becomes live the day someone
  wires a caller, and E-074's own entry predicted exactly that chain one line
  before it closed. But it does not make the service work, and a reader of a
  release that closes them should not be able to conclude it did.
- **Corrected 2026-10-15, within hours of filing: this does *not* need the deferred
  input path, and saying it did was the load-bearing error in this entry.** The
  owner asked what they should decide on, which sent me to look for the asker
  instead of assuming one. **The asker is already designed and already named.**
  `crates/formats/fjell-remote-diag-format` (RFC v0.8-005) defines the whole
  conversation in its own header: *"the fleet manager sends a `RemoteDiagRequest`;
  the node responds with a `RemoteDiagResponse` containing a signed `DiagBundle`
  snapshot… No general remote execution. The node always controls what it
  exports."* The initiator is **a fleet manager over the network, not a person at a
  console**, so no operator input path is involved. `fjell-fleetd` is the node-side
  endpoint and already depends on that format crate.
- **What is actually missing is the wiring, and it is missing at both ends.**
  `fleetd` constructs a `RemoteDiagRequest` as a **self-check** (`let _req = …`,
  then prints *"fleetd: remote diag format verified"*) and makes **zero** IPC calls
  — `sys_ipc_send`/`sys_ipc_call` appear **0** times in that file. `diagnosticsd`
  cannot receive. Two stubs facing each other across a designed protocol.
- **So "retract" is the harder half to justify, not the easier one.** It would mean
  withdrawing an accepted RFC's deliverable, with a format crate, a trust provider
  and a signed digest behind it — a different weight from RFC-0.35-002's retraction
  of a comment and three constants.
- **The weight on the other side is a security surface, not a schedule.** Wiring
  this makes real a path that **exports node state off-box**: measurement head,
  audit events, semantic intents, signed. RFC v0.8-005 anticipated that and
  constrains it, but `threat-model-v1.md`'s T21–T23 are about **presentations**,
  not export, so the model does not yet carry this boundary. That is the argument
  for giving it its own line rather than a corner of a small milestone — the same
  argument RFC-0.34-005 made for the presentation.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-15), **unscheduled**, in
  `v1-limitations.md`. What closing it needs, stated so it is not re-derived:
  **Corrected again 2026-10-17, at 0.37's scoping — the second load-bearing error
  in this entry.** It calls `fleetd` and `diagnosticsd` *"two stubs facing each
  other across a designed protocol."* **One of them has exited.** `fjell-fleetd`
  has **no event loop at all**: `loop {` appears zero times, it declares no
  capability slots, and it calls `sys_exit(0)` directly beneath a section header
  naming an event loop (**E-081**). So this entry's named asker **cannot ask because
  it is not running**, and "wire the two together" is a larger job than the sentence
  above admits: the asker must become a service first. Measured by looking at
  `fleetd`, which I had described without reading to the end of its `main`.
  **wire `fleetd` to `diagnosticsd` across the protocol RFC v0.8-005 already
  specifies**: an IPC pair between the two, `diagnosticsd`'s three slots installed,
  and a tier in which a `RemoteDiagRequest` produces a signed bundle — **plus a
  threat-model entry for the export boundary**, because that is what changes when
  the path becomes real. Retraction remains available and remains the heavier act.
  **What is not acceptable is the present state** — a service that announces
  readiness to itself, cannot be asked, and would answer with zeros if it were.~~
  → **CLOSED** by **RFC-0.37-001**.

  > **Closed by RFC-0.37-001, 2026-10-18.** Wired, not retracted. `fjell-fleetd` was
  > not even a bootable image before this line — no `_start` symbol in its own
  > `rt.rs`, absent from the kernel's image table, the build list, and `init`'s own
  > spawn sequence (found while re-deriving this line's own R1, a more literal
  > reading of "becomes a service" than the entry's own text names). It now is: a
  > real event loop, never exiting, asking `diagnosticsd` for a bundle on a
  > console-byte trigger (not a real `RemoteDiagRequest` over the network — that
  > stays out of scope, per the governing RFC's own non-goals). `diagnosticsd`'s
  > `CAP_TOOLS_EP` (slot 1) is installed; `BUILD_BUNDLE`/`BUNDLE_READY` now have a
  > real caller. Demonstrated live (`tests/qemu/profiles/remote-diag.toml`): inject
  > `D`, `init` relays the trigger, `fleetd` asks, `diagnosticsd` answers — printing
  > each of the bundle's four availability flags by name, all `false`, each for a
  > stated reason (E-085 is why `measurement_head_available` is one of them; the
  > other three have never had a source, per RFC-0.36-001). **No threat-model entry
  > was needed**: `push_bundle` still addresses slot 2, still uninstalled, so no
  > bundle leaves the node — the export boundary this entry's own text anticipated
  > does not yet exist to carry one. Full detail in
  > `rfcs/answers/RFC-0.37-001-a-bundle-gets-asked-for-and-produced-answer.md`.

## E-079 — a signed diagnostic bundle carries a fabricated semantic intent and an attestation digest nobody asked for

- **Found 2026-10-15, by doing the sweep E-076's own entry called for** — *"the same
  question then applies to every other field filled from a slot nobody installs"* —
  while scoping 0.36. Two more fields in the same struct, and one of them is a
  **different and worse class** than E-076's.
- **E-076's class, second instance — `last_attestation`.**
  `fjell-diagnosticsd::build_bundle` passes `Digest32([0u8; 32])` as the bundle's
  `last_attestation`: a **literal zero, never queried at all**. The measurement head
  at least asks and fails; this one does not ask. Thirty-two zero bytes in a field
  named for an attestation, with no flag saying none was obtained.
- **A different class — the semantic intent is invented.** The same function calls
  `builder.add_intent(1, INTENT_UPDATE_STAGING_CONFIRMED, 0, tick - 2000)` with
  literal arguments. `add_intent` has **no other caller anywhere in the tree** except
  `fjell-diag-format`'s own unit tests, so nothing gathers a real intent from the
  running system. **The bundle's semantic-intents section is one hardcoded record
  asserting that an update staging was confirmed, two seconds ago, whether or not
  anything of the kind happened.**
- **Why this is worse than E-076.** E-076 is *absent* data presented as present —
  bad, and a reader who knew the convention could spot an all-zero digest. This is
  **fabricated** data, well-formed, plausible, and inside an artefact the bundle
  builder **signs**. A consumer cannot distinguish it from a real record by
  inspection, which is the whole purpose of signing it.
- **Why nothing saw it:** E-078 — nothing can ask `diagnosticsd` for a bundle, so no
  bundle is ever built and no consumer has ever read one. And the intent is a valid
  `INTENT_UPDATE_STAGING_CONFIRMED` with a plausible tick, so no decoder would
  refuse it.
- **A third instance, found by the implementer and escalated rather than absorbed,
  2026-10-15.** `keyring_anchor_epoch` is the **same defect as `last_attestation`**
  and this entry did not name it: `build_bundle` passes the bare literal **`1`** as
  `BundleBuilder::new`'s fourth argument, into a real `u32` struct field, never
  queried. **`fjell-diagnosticsd` does not depend on `fjell-keyring` at all**, so
  unlike `fjell-attestd` — which reads
  `keyring.anchors_for(KeyPurpose::AttestationSigning).next().map(|a| a.epoch.raw()).unwrap_or(1)`,
  a real query with its fallback visible in its own code — there is no local path to
  a real epoch and no fallback, just a literal indistinguishable from a rotated
  epoch to anything reading the struct. Folded in here rather than given a number,
  because the defect and the remedy are identical to `last_attestation`'s; splitting
  on instance count rather than on remedy is how a register grows without becoming
  clearer.
- **Where the implementer drew the line, and why I agree.** They excluded
  `provider_id` and `bundle_id`, both also compile-time constants in the same
  function, on the ground that every service uses that convention for its **own
  identity** (`ATTESTD_PROVIDER_ID`, `MEASUREDD_PROVIDER_ID`,
  `VERIFYD_PROVIDER_ID`, `UPGRADED_PROVIDER_ID` — all `const`, none queried), and
  that an identity which never varies is not the same shape as a literal standing
  in for state that is supposed to vary. **That is the right line.** An epoch is
  supposed to track real key rotation; a provider id is supposed to be a name.
  They flagged their own uncertainty about it instead of asserting it, which is why
  it is recorded here as a ruling rather than left as a judgement nobody reviewed.
- **Resolution:** **ACCEPTED** (architect, 2026-10-15), tracked **RFC-0.36-001**,
  in `v1-limitations.md`. All three go with E-076's fix, in one line, because they
  are the same struct, the same function and the same question: **a field must say
  what it is.** For `last_attestation`, the same availability treatment as the
  measurement head. For the intent, **delete it** — a bundle with no intents is
  honest and a bundle with an invented one is not; gathering real intents is a
  feature, and inventing one is not a down payment on it.

> **CLOSED by RFC-0.36-001, 2026-10-15.** All three. `last_attestation_available`
> and `keyring_anchor_epoch_available` are new fields, each adjacent to the field
> they qualify, and — unlike `measurement_head_available` — permanently `false`:
> nothing in this crate or `fjell-diagnosticsd` has ever obtained either value, so
> `BundleBuilder::new` no longer has a parameter to receive either one. A literal
> cannot be fabricated into a field the constructor does not accept. The fabricated
> `add_intent` call in `build_bundle` is deleted outright, no flag, no placeholder;
> `semantic_intent_count` is `0` on every bundle this crate can build today, and
> `audit_available: false` beside it already says what an empty section means.
> Verified both ways: `bundle_digest_covers_all_fields` (named for E-080, below)
> and `unavailable_fields_are_zeroed_not_the_callers_raw_value` pin the zeroing
> behaviour directly, bypassing the builder to construct hypothetical available
> cases the builder itself can no longer produce.

## E-080 — the diagnostic bundle's signed digest does not cover two of the fields its own specification lists

- **Found 2026-10-15 by the implementer**, while checking E-079's third instance,
  and **escalated without being fixed** — correctly, since it is a different shape
  from the line they were on.
- **Claim:** `RFC-v0.4-005` §6.4 states the digest formula, in the specification's
  own words: `bundle_digest = SHA256("FJELL-DIAG-V1" || schema u16 LE || bundle_id
  8 B || created_tick u64 LE || provider_id u32 LE || keyring_anchor_epoch u32 LE ||
  measurement_head 32 B || last_attestation 32 B || …)`. §8's test checklist names
  **`bundle_digest_covers_all_fields`**.
- **Tree, observed 2026-10-15 at `d110d74`:** `DiagnosticBundle::write_canonical` —
  the function the digest is computed from and the frozen description generated from
  — writes `schema_version`, `bundle_id`, `created_tick`, `measurement_head`,
  `last_attestation`, `audit_available`, the audit events and the intents. It does
  **not** write **`provider_id`** or **`keyring_anchor_epoch`**, which exist as
  struct fields (`bundle.rs:33`, `:34`) and are set by `BundleBuilder::new`. The
  named test **does not exist**: zero occurrences of
  `bundle_digest_covers_all_fields` anywhere in the tree.
- **Why this is worse than a divergence from a spec.** The digest is what the
  bundle builder **signs**. Two fields of a signed attestation artefact — the
  **trust provider it claims to come from** and the **key epoch it claims to be
  anchored at** — are **outside the signature**. They can be altered without
  invalidating it. The purpose of signing a diagnostic bundle is to let a fleet
  manager believe its provenance, and provenance is precisely what these two fields
  carry.
- **It compounds with E-079.** `keyring_anchor_epoch` is both a **fabricated
  literal** (E-079) and **unauthenticated** (this entry). The field says something
  untrue, and nothing would detect it being changed to something else untrue.
- **Why nothing saw it:** the frozen description is generated **from
  `write_canonical`**, so it faithfully describes a stream missing two fields and
  cannot disagree with it — the one case where "the encoder is the description"
  offers no protection, because the question is not whether the description matches
  the encoder but whether the encoder matches the **specification**. The test that
  would have asked was named in the spec and never written. And nothing can ask
  `diagnosticsd` for a bundle (**E-078**), so no bundle has ever been verified by a
  consumer.
- **Resolution:** **ACCEPTED** (architect, 2026-10-15), tracked **RFC-0.36-001**,
  because that line is already bumping `DIAG_BUNDLE_VERSION` and re-taking this
  struct's goldens: fixing coverage later would mean a **second** version bump and
  a second goldens cycle on the same digest, invalidating the first. What closing
  it needs: `write_canonical` writes both fields **in the specification's own
  order**, the `bundle_digest_covers_all_fields` test §8 names is written and
  **fails against the present encoder first**, and the generated description is
  regenerated so it describes the complete stream. **This reconciles the encoder to
  an accepted RFC — it does not design a new format**, which is why it belongs with
  the version bump rather than in a line of its own.

> **CLOSED by RFC-0.36-001, 2026-10-15.** `write_canonical` now writes `provider_id`
> then `keyring_anchor_epoch` (with its own availability flag), right after
> `created_tick` and before `measurement_head` — the specification's own order.
> `bundle_digest_covers_all_fields` is written and demonstrated both ways: stashed
> against the unmodified encoder, two bundles differing only in `provider_id`
> produced **identical** digests (the bug, reproduced); restored, the same test
> passes. `bundle-v1.frozen` regenerated, header reading `v3 wire`. Both fields are
> now inside the signature; the asymmetry E-079 named — `keyring_anchor_epoch` both
> fabricated and unauthenticated — is resolved on both halves by the same version
> bump, since the fabrication fix (E-079) removed the value's source entirely and
> this fix covers whatever the field legitimately becomes once E-078 or a
> successor gives it one.
>
> **One thing this closure must say, or the next reader files its inverse**
> (architect, at review, 2026-10-17). Closing this entry made the encoder match
> §6.4 **for the two fields it omitted** — and the stream now carries **four
> availability flags §6.4 does not list**: `audit_available` (RFC-0.35-002) and
> `keyring_anchor_epoch_available`, `measurement_head_available`,
> `last_attestation_available` (this line). So `RFC-v0.4-005` §6.4 and
> `write_canonical` still disagree, now in the opposite direction, and extra fields
> **inside** the digest are strictly more coverage rather than less — the security
> property this entry was about is not at risk. **§6.4 describes v1; the stream is
> `DIAG_BUNDLE_VERSION` 3.** The authoritative, current formula is the one in
> `crates/formats/fjell-diag-format/src/builder.rs`'s `finalise` doc comment, which
> lists all four flags and cites this entry; §6.4's text stands as the v1 record, as
> a done RFC's text does. Recorded here because this entry was itself found by
> comparing those two places, and a reader doing that comparison again should find
> the answer rather than the question.

## E-081 — two services' event loops do not run: one is a comment, one is unreachable

- **Found 2026-10-17, scoping 0.37**, by measuring what E-078 actually drags with it
  rather than trusting that entry's own description of it.
- **Corrected at this entry's closure, 2026-10-18: it never ran at all, and this
  entry described its source as behaviour.** The text below says the service
  *"prints `fleetd: ready`"* and *"terminates"*. **Neither happened.** `fleetd` had
  **no `ImageId`** (zero occurrences of `FLEETD` in `fjell-abi/src/service.rs` at
  `4d82005`), was absent from the build list and the kernel's image table, and its
  own `rt.rs` had no `_start` — it had never been cross-compiled and linked as a
  bootable image, and its only appearance in any run log is inside a `--exclude`
  list. **So it was not a program that ran and exited; it was a crate that was never
  built into the image.** Found by the implementer while doing R3, reported without
  escalation as a more literal reading of *"fleetd becomes a service"* than this
  entry's text names — **the right call**, since making it bootable is implied by
  that requirement and escalating it would have cost a round for nothing. The
  architect's third description-as-behaviour error in this area, after E-078's
  input-path claim and its *"two stubs facing each other"*; the cause is the same
  each time — reading source and narrating it as what the system does.
- **`fjell-fleetd` has no event loop at all.** `main.rs` runs a series of format
  self-checks, prints `fleetd: ready`, and then — directly beneath the section
  header `// ── IPC event loop (v0.8.1 — storaged + cap-broker wiring) ───` — calls
  **`sys_exit(0)`** (`:118`–`:119`). `loop {` appears **zero** times in the file; it
  declares **no** capability slots. The header names a loop that was never written,
  and the service **terminates**.
- **`fjell-netd` had the same class with a different remedy, and is now E-084.**
  Its complete event loop is statically unreachable after `sys_exit(0)`. **Split out
  2026-10-18**, when the owner authorised 0.37 as two lines: `fleetd` must *become*
  a service (RFC-0.37-001) while `netd` must *say* that it exits (RFC-0.37-002), and
  `errata-tracking` names one closing RFC per entry. Split on **remedy**, not on
  instance count, which is the test this register uses.
- **Why E-078 understated this, and it is my error.** That entry calls `fleetd` and
  `diagnosticsd` *"two stubs facing each other across a designed protocol."* One of
  them is not facing anything: it has exited. **E-078's named asker cannot ask
  because it is not running**, which makes "wire `fleetd` to `diagnosticsd`" a
  larger job than that entry describes — the asker must become a service first.
  This is the **second** load-bearing error in E-078, after the claim that it needed
  the deferred input path.
- **What is and is not already disclosed.** `fjell-netd` **is** in
  `v1-limitations.md`'s list of smoke-test stubs that *"signal ready and exit by
  design"*, so its exit is disclosed — **its unreachable loop is not**, and a reader
  of that file would not expect a full IPC implementation sitting behind the exit.
  **`fjell-fleetd` is in no such list**: its only mention in that file is inside
  E-078's own bullet, calling it *"the designated node-side endpoint"*.
- **Why nothing saw it:** `netd`'s case is invisible because the crate suppresses
  the lint that names it — see **E-082**. `fleetd`'s is invisible because nothing
  asserts that it is alive: it prints `fleetd: ready`, which is what a tier would
  look for, and then exits.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-17), **unscheduled**, in
  `v1-limitations.md`. What closing it needs: for each service, **the code and the
  comment must say the same thing as the behaviour.** If a service exits, the
  section header for its event loop goes and `v1-limitations.md` names it among the
  services that exit by design. If it is meant to run, the loop runs and something
  asserts it is still alive after `ready` — printing `ready` and exiting is
  indistinguishable, to every instrument this project has, from printing `ready`
  and serving.~~ → **CLOSED** by **RFC-0.37-001** (`netd`'s own half is **E-084**,
  closed separately by **RFC-0.37-002**).

  > **Closed by RFC-0.37-001, 2026-10-18.** The section header now names a loop
  > that exists: `service_main` sends readiness and calls `run_event_loop() -> !`,
  > which blocks on `fleetd`'s own trigger endpoint and never returns. Something
  > now does assert it is alive after `ready` — the console-byte-triggered
  > `remote-diag` tier, which only passes if `fleetd` genuinely received the
  > trigger, genuinely asked `diagnosticsd`, and genuinely read back a reply;
  > printing `ready` and going quiet would not produce `fleetd: bundle ready
  > (audit_event_count=0)` on the next line. Full detail in
  > `rfcs/answers/RFC-0.37-001-a-bundle-gets-asked-for-and-produced-answer.md`.

## E-082 — exit criterion 2's "0 warning lines" is partly bought by crate-level lint suppression

- **Claim:** exit criterion 2 of the release cycle is *"Build clean"* — `cargo xtask
  build` at **0 warning lines** — and every cut since 0.30.0 has recorded it met.
- **Tree, observed 2026-10-17:** **13 crates** carry a crate-level
  `#![allow(...)]`. The suppressed lints, by frequency: `unused_assignments` (10),
  `dead_code` (7), `unused_imports` (4), `unused_variables` (3),
  **`unreachable_code` (3)**, `unused_mut` (3). The three suppressing
  `unreachable_code` are `fjell-netd`, `fjell-driver-virtio-net` and
  `fjell-secure-transportd`, each with the identical six-lint block.
- **What the suppression is actually hiding, measured rather than assumed:**
  - **`fjell-netd`** — a complete, statically unreachable IPC event loop
    (**E-081**). This is the lint doing exactly the job it exists for, switched
    off.
  - **`fjell-secure-transportd`** and **`fjell-driver-virtio-net`** — **nothing.**
    Their only `sys_exit` is the panic handler's `exit(1)`, and their loops are
    reachable. The allow suppresses no current warning in either; it is copied
    boilerplate that would silently hide the next instance.
- **Why this is an erratum and not a tidying task.** *"0 warning lines"* is a
  **gate**, and a gate whose result can be bought by a crate-level `allow` reports
  on less than it claims — the E-014 class, in the criterion the release cycle
  checks second. It is not that suppression is never right; it is that the gate
  cannot tell a crate with nothing to warn about from a crate that turned the
  warning off, and the record says *"0 warning lines"* either way.
- **Found by:** the architect, 2026-10-17, while establishing why `fjell-netd`'s
  unreachable event loop produced no build warning.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-17), **unscheduled**, in
  `v1-limitations.md`. What closing it needs: **remove every allow that suppresses
  nothing** (demonstrated by deleting it and building), and for each that remains,
  **state the reason in the file** and prefer the narrowest scope — an item-level
  `#[allow]` with a comment over a crate-level blanket. Then the gate can say what
  it means. Whether criterion 2 should also *count* surviving allows is a design
  question for whoever takes it, and the answer this project usually reaches is that
  an instrument should report what it cannot see.~~ → **CLOSED** by **RFC-0.37-002**.

  > **Closed by RFC-0.37-002, 2026-10-18.** Re-derived at the tip rather than
  > inherited (R1): of the 13 crate-level `#![allow(...)]` blocks, **9 suppressed
  > nothing** and were deleted outright (`fjell-cap`, `fjell-ipc`, `fjell-measuredd`,
  > `fjell-proxy-text`, `fjell-recoveryd`, `fjell-semantic-stream`, `fjell-upgraded`,
  > `fjell-verifyd`, and one of the three `unreachable_code` suppressors —
  > `fjell-driver-virtio-net`, whose loop was already reachable), each confirmed by
  > deleting it and rebuilding with a forced (`touch`) recompile — a plain rebuild
  > without forcing one gave a false "clean" reading once (`fjell-attestd`,
  > corrected before trusting the rest). The other **3** survive, narrowed and
  > reasoned at item/enum scope per R3: `fjell-attestd` (one `#[allow(unused_imports)]`
  > on five v2 claim-type names), `fjell-secure-transportd` (three, across
  > `main.rs` and `channel.rs` — a declared-not-yet-wired cap slot, an unconstructed
  > enum variant pair, a diagnostic accessor), and `fjell-storaged` (kept
  > crate-level, deliberately: 13 single-purpose VirtIO register constants
  > scattered through a hardware register map, where item-level annotation would
  > only change how the allow is spelled, not what it covers). **The 13th,
  > `fjell-netd`, is E-084** — closed separately below, since its allow was hiding
  > a complete event loop rather than nothing. Criterion 2 now additionally reports
  > a count via `cargo xtask build` / `cargo xtask lint-allow-report`
  > (`crates/fjell-tools/src/lint_allow_report.rs`): **1 crate-level allow survives
  > tree-wide** (`fjell-storaged`), a figure, never a gate (R5) — demonstrated
  > moving (R6) both by an isolated unit test and live, against the real tree, by
  > adding and removing a scratch allow. Full detail in
  > `rfcs/answers/RFC-0.37-002-instruments-that-cannot-be-bought-answer.md`.

## E-083 — `fjell-diagnosticsd` invents tag numbers for a conversation the server already speaks, and two of them are already taken

- **Found 2026-10-17, scoping 0.37**, while checking whether installing
  `diagnosticsd`'s slot 4 would give its bundle a real measurement head. It would
  not, for a reason no entry named.
- **The server speaks a different protocol than the client sends.**
  `fjell-measuredd` serves the shared `fjell_service_api::measuredd::GET_HEAD`
  (**`0x303`**) and replies `HEAD_REPLY` (**`0x304`**) — a real arm, with a real
  head digest (`main.rs:212`). `fjell-diagnosticsd` sends **its own locally
  declared** `MEASUREDD_HEAD_QUERY` (**`0x320`**) and expects
  `MEASUREDD_HEAD_REPLY` (**`0x321`**) (`main.rs:59`–`:60`, `:113`, `:117`). The
  numbers do not match, so the query would reach `measuredd`, match no arm, and get
  no reply **even with the capability installed**.
- **And those two numbers are already taken.**
  `fjell_service_api::recoveryd::READY` is **`0x320`** and
  `recoveryd::LIST_SNAPSHOTS` is **`0x321`** (`lib.rs:186`, `:188`). So
  `diagnosticsd` invented tag values that the shared API had already assigned to
  another service's protocol. Tags are interpreted per endpoint, so nothing
  misfires today; what is gone is any guarantee that they cannot, and the tag space
  has no registry that would have refused the collision.
- **A third hand-kept copy in the same file.** `diagnosticsd` also declares
  `SXT_OPEN_CHANNEL`/`SXT_OPENED`/`SXT_DIAG_PUSH`/`SXT_DIAG_ACK`/`SXT_CLOSE`
  (`:52`–`:56`) by hand, duplicating `secure-transportd`'s own `SxtTag` values.
  **This is precisely the shape RFC-0.36-001 removed for `verifyd`**, by moving
  `VERIFY`/`VERIFY_OK`/`VERIFY_FAIL` into `fjell_service_api::tags` so that
  *"neg-test reads the same declaration verifyd dispatches on, not a second
  hand-kept copy of the same three numbers."* The same argument applies here and
  nobody made it.
- **What this means for E-076's closure, and it is good news.** 0.36 made
  `measurement_head_available` tell the truth, and it still does: with the tag
  mismatch the flag reads `false`, which is correct. **The honesty mechanism holds
  under a defect it was not designed for** — the bundle says it could not obtain a
  measurement head, and it could not. What would have been wrong is a line that
  installed slot 4, assumed the head was now real, and set the flag `true`.
- **Why nothing saw it:** **E-078** — nothing can ask `diagnosticsd` for a bundle,
  so `query_measurement_head` has never run against a live `measuredd`; and the
  slot it would use is uninstalled, so the tag never reaches a dispatcher that
  could reject it.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-17), **unscheduled**, in
  `v1-limitations.md`. What closing it needs: `diagnosticsd` reads the **shared**
  `fjell_service_api::measuredd::{GET_HEAD, HEAD_REPLY}` and its local `0x320`/
  `0x321` go; the five hand-copied `SXT_*` constants likewise come from one
  declaration with `secure-transportd`; and **whoever schedules "install slot 4 and
  get a real measurement head" must close this first**, or the install will look
  like a fix and change nothing. Whether the tag space should have a registry that
  refuses a collision is a larger question this entry raises and does not answer.~~
  → **CLOSED** by **RFC-0.37-001**.

  > **Closed by RFC-0.37-001, 2026-10-18.** Demonstrated failing first: with
  > `CAP_MEASUREDD_EP` temporarily installed against the real `measuredd` and the
  > old `0x320`/`0x321` tags still in place, `query_measurement_head` got no reply
  > and the flag stayed `false` — confirmed, not assumed. `diagnosticsd` now reads
  > `fjell_service_api::measuredd::{GET_HEAD, HEAD_REPLY}`; the five hand-copied
  > `SXT_*` constants now read `fjell_service_api::sxt`, the single declaration
  > `secure-transportd`'s own `SxtTag` enum's five matching discriminants also
  > reference (`channel.rs`), closing the second hand-kept copy this entry named.
  > **"Install slot 4 and get a real measurement head" was scheduled by this very
  > line and did not close this first** — it found, before writing a line against
  > it, that fixing only the tags would have landed a sequence number in a
  > `Digest32` and reported it available: filed as **E-085**, ruled, and slot 4
  > stays uninstalled. The tag-registry question this entry raised remains
  > unanswered, same as the entry left it. Full detail in
  > `rfcs/answers/RFC-0.37-001-a-bundle-gets-asked-for-and-produced-answer.md`.

> **Addendum, 2026-10-24 (architect).** This entry named **one** reason
> `diagnosticsd`'s head query could not work — the wrong tag constants — and there
> were **two**. The call site also sent `GET_HEAD` **one-way** and then `recv`d on
> `measuredd`'s own endpoint, reading two words as if they were a reply: a one-way
> send is never answered, so the query was structurally incapable of working even
> with the right tags and the capability installed. RFC-0.37-001 fixed the tags, which
> is what this entry asked for; the shape survived it. Found and fixed by
> **RFC-0.38-001** R4, which made it a real `IpcCall`, so no new entry is filed — but
> this entry's analysis was incomplete, and the architect accepted RFC-0.37-001
> without noticing the second half.

## E-084 — `fjell-netd`'s event loop is statically unreachable, behind a lint the crate switches off

- **Split from E-081, 2026-10-18**, because the remedy differs: `fleetd` must become
  a service, `netd` must say that it exits.
- **Claim:** `fjell-netd` implements an IPC event loop — receiving messages,
  handling `NetIpcTag::LinkUp`, pre-allocating an update-metadata session for
  `secure-transportd`.
- **Tree, observed 2026-10-17:** `sys_exit(0)` at `main.rs:144`, then `loop {` at
  `:146`. `fjell_syscall::sys_exit` is **`-> !`**, so the entire loop is
  **statically unreachable**. The service prints `ready` and terminates; the loop is
  a complete implementation that can never run.
- **Why no build warning:** the crate opens with
  `#![allow(dead_code, unused_variables, unreachable_code, unused_imports,
  unused_assignments, unused_mut)]` — six lints crate-wide, **`unreachable_code`
  among them**, which is exactly the lint that names this. See **E-082**: the same
  allow is what lets exit criterion 2 report *"0 warning lines"*.
- **What is and is not disclosed.** `fjell-netd` **is** in `v1-limitations.md`'s
  list of smoke-test stubs that *"signal ready and exit by design"*, so the exit is
  disclosed and intentional. **The unreachable loop is not** — a reader of that
  list would not expect a full IPC implementation sitting behind the exit, and
  anyone reading `netd`'s source top-down finds a service that handles messages.
- **Resolution:** ~~**ACCEPTED** (architect, 2026-10-18), tracked **RFC-0.37-002**.
  What closing it needs: **the code says what the service does.** Either the loop
  runs — which is a networking feature, not this line's business — or the
  unreachable code goes and what remains is an exit the stub list already
  describes. **Deleting a working implementation is a real loss**, so whichever is
  chosen must be stated with its reason in the file, and if the loop is kept for a
  future line it belongs somewhere a reader cannot mistake for live code. What is
  not acceptable is a complete event loop that the compiler knows is dead and the
  crate has told the compiler to stop mentioning.~~ → **CLOSED** by **RFC-0.37-002**.

  > **Closed by RFC-0.37-002, 2026-10-18.** The loop was not deleted — a working
  > implementation deleted for tidiness would be a real loss (R4) — and it was not
  > wired live either (out of this line's business). Instead it was extracted out
  > of `service_main`, which now ends cleanly at `sys_exit(0)` with nothing after
  > it, into a free function, `run_event_loop(sessions: SessionTable) -> !`, that
  > `service_main` never calls. A reader now meets it as `dead_code` the compiler
  > names explicitly ("function `run_event_loop` is never used") rather than as a
  > code path sitting, unreachable and unremarked, after a diverging call in the
  > function that runs — which is what the crate-level `#![allow(unreachable_code,
  > ...)]` this line also removed (see **E-082**) had been hiding. `run_event_loop`
  > and the three `SessionTable` methods only it would ever call
  > (`new`/`activate`/`count_active`) each carry an item-level `#[allow(dead_code)]`
  > stating this reason. Full detail in
  > `rfcs/answers/RFC-0.37-002-instruments-that-cannot-be-bought-answer.md`.

## E-085 — `measuredd`'s `GET_HEAD` has never been able to answer with the chain digest it names

- **Found 2026-10-18 by the implementer**, during RFC-0.37-001's R1 sweep, and
  **escalated with no code written** — correctly, and the governing RFC's own Risks
  section predicted this shape: *"the first thing that runs on a path nothing has
  ever exercised tends to find the next defect."*
- **Claim:** `fjell_service_api::measuredd::GET_HEAD` asks for the measurement
  chain's head; `HEAD_REPLY` returns it. `fjell-diagnosticsd` fills a `Digest32`
  from that reply.
- **Tree, observed 2026-10-18:** `fjell-measuredd`'s handler
  (`main.rs:211`–`:219`) replies
  `reply(HEAD_REPLY, h.latest_seq, cd_lo, h.dropped)` where
  `cd_lo = chain_digest.0[0..8]` — **eight of the digest's thirty-two bytes.**
  `reply`'s own signature is `fn reply(tag, w0, w1, w2)`: three data words, of
  which **one** carries digest content, the others a sequence number and a
  dropped-event count. **So this protocol cannot return a chain digest, and never
  could** — for any consumer, not just `diagnosticsd`.
- **The trap it sets for the obvious fix.** `diagnosticsd`'s
  `query_measurement_head` reads the two words it keeps as two halves of a digest
  prefix: `w0 → d[0..8]`, `w1 → d[8..16]`. **Fixing only E-083's tags** would make
  a real `HEAD_REPLY` arrive and land `latest_seq` in the first eight bytes, the
  digest's first eight in the second, and zeros after — **a `Digest32` that is
  neither the chain digest nor an honest zero, reported
  `measurement_head_available: true`**, because the flag would be set by the code
  that asked, from a reply that genuinely came back. It would pass
  RFC-0.36-001's `unavailable_fields_are_zeroed_not_the_callers_raw_value` and
  RFC-0.37-001's own trap 3. **The implementer saw this before writing it**, which
  is the whole value of the escalation.
- **Why it is a fifth entry and not E-083 widened** (the implementer asked, and did
  not decide it themselves): E-083 is `diagnosticsd` choosing tag numbers the
  server does not answer — the client's side, fixed by reading a shared constant.
  This is `measuredd`'s **reply layout** — the server's side, fixed by carrying the
  whole digest — and it misleads **every** consumer of `GET_HEAD`, present and
  future. Different side, different remedy, different blast radius.
- **Why nothing saw it:** `GET_HEAD` has exactly **two** occurrences tree-wide — its
  declaration and `measuredd`'s own arm. **No caller has ever existed**, so the
  truncation has never reached a consumer, and E-078 kept `diagnosticsd` from
  becoming the first.
- **Resolution:** **ACCEPTED** (architect, 2026-10-18), **unscheduled**, in
  `v1-limitations.md`. **Ruled: the digest travels whole or not at all.** A
  genuinely partial digest — eight real bytes and twenty-four zeros — is refused:
  a `Digest32` is not a thing that has partial presence, nothing comparing it to a
  real digest would match, and `available: true` beside it is the defect
  RFC-0.36-001 closed. Equally refused is squeezing thirty-two bytes into four
  reply words by silently dropping `latest_seq` or `dropped`, which trades a
  truncated digest for truncated metadata. **The mechanism this project already
  uses for payloads larger than the register window is chunking** — `measuredd`'s
  own `EXPORT_LOG`/`EXPORT_CHUNK`/`EXPORT_DONE` (`0x307`–`0x309`) is the pattern,
  and `fjell-service-api`'s ABDD note records the same choice for nodes. Until the
  head can travel whole, **`measurement_head_available` stays `false`** and the
  bundle says so, which is correct and is what RFC-0.36-001 built the flag for.
- **Corrected 2026-10-19, at 0.38's scoping — two errors in the resolution above,
  both mine.**
  1. **It names `measuredd`'s own `EXPORT_LOG`/`EXPORT_CHUNK`/`EXPORT_DONE` as "the
     pattern".** That handler is a **stub**: two replies, a sequence number and
     zeros, no loop, no content, and no caller has ever existed (**E-087**). I cited
     constants in the shared API as evidence of a working mechanism without reading
     the handler. The genuinely working pattern is **`fjell-storaged`'s
     `WRITE_BEGIN`/`WRITE_CHUNK`/`WRITE_COMMIT`** — 32 bytes per message into a
     bounded buffer, then a commit — which `fjell-service-api`'s own ABDD note
     already names as the model.
  2. **Chunking is not needed at all.** The kernel's `sys_ipc_reply` copies **four**
     words — `for i in 0..4 { caller.trap_frame.gpr[12 + i] = tf.gpr[12 + i] }` in
     `cap/syscall.rs` — so a reply carries **4 × 8 = 32 bytes, exactly one
     `Digest32`**. `measuredd`'s `reply` helper sets only three (`a2..a4`), leaving
     `a5` unused, and its own doc comment already says the kernel copies `a2..a5`.
     The remedy is therefore small: widen the helper, let `HEAD_REPLY` carry the
     digest in all four words, give `latest_seq`/`dropped` their own tag, and have
     the caller stop discarding `w2`/`w3`.
- **And the ordering this entry did not know about: E-086 comes first.** Closing
  this one alone would transmit a **complete placeholder** rather than a truncated
  one and set `measurement_head_available: true` on it — strictly worse than
  today's honest `false`, because nothing in the system measures anything
  (**E-086**).

- **Status (2026-10-24):** the **ACCEPTED**, **unscheduled** resolution above is
  superseded → **CLOSED** by **RFC-0.38-001**, after **E-086**, in the order this
  entry itself required.

  > **Closed by RFC-0.38-001, 2026-10-24.** R4 as corrected on 2026-10-19 above — no
  > chunking. `measuredd`'s `reply` helper now sets all four words (`a2..a5`), so
  > `HEAD_REPLY` carries the **whole 32-byte chain digest**: word *i* is bytes
  > `8i..8i+8`, little-endian, and
  > `fjell_service_api::measuredd::{digest_to_words, words_to_digest}` is the one
  > definition `init`, `measuredd` and `diagnosticsd` share. `latest_seq`, `dropped`
  > and the last event's kind moved to their own request, `GET_HEAD_STATS` →
  > `HEAD_STATS_REPLY` (`0x30B`/`0x30C`). `APPEND_OK` now carries only the sequence
  > number; it used to carry, in its second word, an eight-byte fragment of the chain
  > digest that no caller read — the same truncation, in a second reply.
  >
  > **The caller was wrong in a way this entry did not name, and "stops discarding
  > `w2`/`w3`" would not have fixed it.** `diagnosticsd::query_measurement_head`
  > sent `GET_HEAD` **one-way** and then **received on `measuredd`'s own endpoint**.
  > `measuredd` answers with `sys_ipc_reply`, which needs the reply edge only an
  > `IpcCall` creates — a one-way send is never answered — and a `recv` on that
  > endpoint would have taken its other clients' requests. It could not have received
  > a reply in any configuration. It is now a call (`fjell_syscall::sys_ipc_call4`,
  > new: four request words, all four reply words returned) and reads all four.
  >
  > **Demonstrated, with the technique RFC-0.37-001 used for E-083.** A temporary
  > `CALL` capability to `measuredd` in `diagnosticsd`'s slot 4, run under the
  > `remote-diag` tier: `measuredd` sent
  > `248b098422c551b9f2577387755d91f10a41c3f7c1dcde4ba3fddc2846ec2a9c`, `diagnosticsd`
  > received the identical 64 hex digits, and a Python replay of the four recorded
  > events from the documented stream (`chain-digest-v1.frozen`) produced the same
  > head — all 32 bytes. Reverted and proved: the scratch marker is absent from the
  > tree, the 33 prebuilt hashes and the kernel binary hash are identical to before,
  > and the committed `remote-diag` tier passes unchanged with
  > `measurement_head_available=false`.
  >
  > **`measurement_head_available` still reads `false`.** Slot 4 stays uninstalled
  > by the owner's scoping decision of 2026-10-19: installing it and flipping the
  > flag is the next milestone's, so the head is not made visible in a signed bundle
  > in the line that makes it true. That is now the *only* reason, and the
  > `capability-topology` waiver says so.

## E-086 — the measurement chain is fed placeholder literals on every boot, because nothing measures anything

- **Found 2026-10-19, scoping 0.38**, by following E-085's remedy to what it would
  actually deliver. **This is live on every boot, not latent** — unlike every other
  entry in the diagnostics family.
- **Claim:** `fjell-measuredd` maintains the measurement chain — `APPEND_EVENT`
  records a measurement of a subject, `compute_chain_digest` hashes it into the
  chain, `attestd` takes its provider measurement from `chain.head`, and a
  diagnostic bundle reports that head. The chain is the node's attestation root.
- **Tree, observed 2026-10-19 at `1337d23`:** `fjell-init` appends **four** events
  on every boot (`main.rs:955`, `:970` ×3) and the "subject digest" it sends is a
  **literal constant** — `0x0011` for boot evidence, `0xAB` for each of the three
  verification results — with the remaining words **0**. `measuredd` rebuilds
  `sd[0..8]` from `w1` and `sd[8..16]` from `w2`, leaving `sd[16..32]` **zero**
  (`main.rs:198`–`:199`). Each recorded measurement is a magic number followed by
  twenty-four zero bytes. **It is not a digest of anything.**
- **Nothing computes one, which is why.** `fjell-init` has no real digest to send:
  its other digest fields are `Digest32([0xBBu8; 32])` and `Digest32([0xCCu8; 32])`
  (`:990`, `:1104`). The kernel embeds every service binary with `include_bytes!`
  and **never hashes one** — `Digest32::of` does not appear in
  `crates/fjell-kernel/src/task/image.rs`. There is no measurement in the
  measurement subsystem.
- **It compounds through the whole attestation path.** `measuredd` receives 16 of
  32 bytes (discarding `w3`, which `recv_call` already hands it), replies with 8 of
  32 (**E-085**), `attestd` sets its provider measurement from that head, and
  `diagnosticsd` would report it in a **signed** bundle. Every step is faithful; the
  value they are faithful about is a constant.

  > **Correction, 2026-10-22 (architect); the two paragraphs above are left as
  > written.** The `attestd` step does not exist. `provider.set_measurement(chain.head)`
  > has one call site, `fjell-measuredd/src/main.rs:204`, on **`measuredd`'s own**
  > provider in its own address space, which nothing else reads. `attestd` holds no
  > endpoint to `measuredd` and never receives the head; `init` passes `GENERATE` the
  > literal `4u64`. So this entry's "compounds through the whole attestation path" is
  > wrong in its middle link: the chain does not reach the signed record, and
  > **repairing the chain will not change what any attestation record says.** The
  > signed record is its own, larger defect — built from constants including three
  > `*_verified: true` flags — filed separately as **E-094**. Found by the
  > implementer of RFC-0.38-001 extending R1's sweep; re-derived by the architect.
- **Why this changes E-085's remedy.** Closing E-085 alone would transmit the
  **complete placeholder** instead of a truncated one, and set
  `measurement_head_available: true` on it — strictly worse than today, where the
  flag reads `false` and the bundle is honest. **E-086 closes before or with
  E-085**, the same ordering E-083 required before slot 4 one milestone ago.
- **Why nothing saw it:** the appends print `M8: boot evidence imported` and
  succeed; the chain accepts any `Digest32`; `compute_chain_digest` hashes whatever
  it is given; and until RFC-0.37-001 no consumer had ever read the head. **No
  instrument here compares a recorded measurement against the thing it claims to
  measure**, because nothing in the tree produces the latter.
- **Resolution:** **ACCEPTED** (architect, 2026-10-19), **unscheduled**, in
  `v1-limitations.md`. What closing it needs: **something must measure something.**
  The obvious candidate is the kernel hashing each service image it already embeds
  and handing that digest to the chain, which makes a recorded measurement a fact
  about what booted. That is a **feature**, not a wiring fix, and the first one in
  this family. Until then the placeholders must be **disclosed**: a release that
  reports a measurement head at all implies it measured, and nothing in
  `v1-limitations.md` has ever said otherwise.

- **Status (2026-10-24):** the **ACCEPTED**, **unscheduled** resolution above is
  superseded → **CLOSED** by **RFC-0.38-001**, with the survivors named below.

  > **Closed by RFC-0.38-001, 2026-10-24. Something now measures something; not
  > everything, and not the whole attestation path.**
  >
  > **What changed.** The kernel hashes each of the **33** service images it embeds
  > (`SHA-256` of the flat binary) and then hashes those results, with their ids and
  > the image count, into one *image-set digest* — an encoding written through
  > `Canon` and described by a generated file,
  > `crates/formats/fjell-measure-format/schema/image-set-digest-v1.frozen`
  > (domain `FJELL-IMAGE-SET-V1`; a different digest from the chain's, whose frozen
  > stream is untouched). It writes the result into a read-only `BootInfo` page in
  > `init`'s address space and passes the page's address in `a1` (the module doc of
  > `fjell_abi::boot` always said so; the kernel set `a1 = 0`). `init` sends the
  > digest to `measuredd` with a new operation, `APPEND_IMAGE_SET` (`0x30A`) —
  > the existing `APPEND_EVENT` carries four words, one of which is its kind word, so
  > it cannot carry 32 bytes — and `measuredd` fixes the event's classification
  > itself (`BootEvidenceImported`, source `Kernel`, subject `BootEvidence`), so a
  > caller cannot relabel another digest as the image set. If `BootInfo` is absent or
  > malformed `init` stops the boot rather than record anything in its place.
  >
  > **The instrument this entry said was missing.** *"No instrument here compares a
  > recorded measurement against the thing it claims to measure."* The new
  > `measurement` tier requires the kernel's own boot line **and** the line
  > `measuredd` prints from the event it *stored* to **equal** a digest the host
  > recomputes when the run is judged — with the external `sha2` crate, the
  > documented layout assembled by hand, and a file → `ImageId` table derived from
  > file names and `fjell-abi`, not from the kernel's `task/image.rs`. A present,
  > non-zero, well-formed digest passes nothing. Demonstrated failing three ways
  > (review request): against the unchanged kernel (no such lines); with one byte of
  > one prebuilt changed after the kernel was built (a well-formed non-zero digest in
  > both lines, **MISMATCH** on both); and with `init` zeroing one word of the digest
  > in transit (kernel line equal, `measuredd` line **MISMATCH**, the last eight bytes
  > zero) — which is also how a disagreement is *located*. The same value was derived
  > a fourth way, with coreutils `sha256sum` and a separate script, and agreed.
  > `init`'s status line `measurement.seq` is now what `measuredd` reports
  > (`GET_HEAD_STATS`), not the literal `4`.
  >
  > **Cost, measured (R3).** 25 boots each with the hashing and with it skipped:
  > the span that contains it went from 0.25 ms to 3.43 ms, i.e. **about 3.2 ms**
  > under QEMU TCG; the two batches' boot-to-init-exit medians differ by less than
  > their own spread. No tier's timeout moved.
  >
  > *Byte count corrected by the architect, 2026-10-24: this read "for 154,972
  > bytes". The 33 prebuilts total **158,660** bytes at this line's tip — 154,972 was
  > the total before the line rebuilt three of the very images it measures. A 2.4%
  > difference that does not touch the conclusion, but the measured set includes the
  > measurer, which is worth stating rather than leaving as a stale figure.*
  >
  > **Survivors, named so they are not read as closed.** (1) **Three of the chain's
  > four recorded events are still placeholders** — release, rootfs and policy
  > "verified" record the literal `0xAB`; nothing in the tree verifies a release, a
  > rootfs or a policy bundle, and this line's non-goals exclude doing so. (2) **Only
  > the service images are measured** — not the kernel's own image, configuration or
  > runtime state. (3) **`measuredd` takes the digest on `init`'s word**, which is the
  > kernel's; the relay is not attested. (4) **The attestation record is untouched and
  > independent of the chain** (**E-094**): this line does not make attestation
  > real, and nothing it says should be read as if it did. (5)
  > `measurement_head_available` is `false` (see **E-085**). These are in
  > `docs/src/releasing/v1-limitations.md` as row 14. *Whether they should instead be
  > split to an erratum of their own, as E-074 was from E-072, is the architect's
  > call; this entry carries them as named survivors, the form E-045, E-048, E-056
  > and E-070 use.*
  >
  > **Architect's ruling, 2026-10-24: survivor (1) is split to E-095; (2)–(5) stay
  > as named survivors.** The question was asked well and both forms have precedent,
  > so the test is E-074's own — is the residual *a different defect with a different
  > remedy*, or a statement of this line's scope? Survivor (1) is the former: making
  > release, rootfs and policy verification real is substantial work this line's
  > non-goals exclude, and nobody can schedule what the register does not carry.
  > Survivors (2), (3) and (5) are scope statements already recorded where they
  > belong — row 14, the `capability-topology` waiver, and 0.39 — and (4) is already
  > **E-094**. So only the one with its own remedy becomes its own entry.
  >
  > **Nothing is retro-claimed.** Boots before this line recorded `0x0011` and `0xAB`
  > for all four events; those were not measurements, and no document written here
  > says they were.

## E-095 — three of the measurement chain's four recorded events are placeholders, because nothing in the tree verifies a release, a rootfs or a policy bundle

- **Split from E-086 on 2026-10-24**, at that entry's closure, by the architect's
  ruling on the implementer's own question of whether to split or name survivors. The
  test applied is **E-074**'s, split from **E-072** for the same reason: a residual
  with *a different defect and a different remedy* becomes its own entry, where a
  statement of the closing line's scope stays a named survivor. A closed entry must
  not be the only record of live work.
- **Claim:** the measurement chain records four events per boot and is the node's
  measurement record.
- **Tree, observed 2026-10-24 at `eb09691`:** RFC-0.38-001 made **one** of the four
  real — the boot-evidence event now carries the digest of the 33 service images the
  kernel embeds, computed by the kernel over the bytes it booted. The other **three**
  — release, rootfs and policy "verified" — still record the literal `0xAB` with the
  remaining bytes zero, appended by `fjell-init`'s `append_placeholder_event`, which
  is named so a reader of the call site can see what it is.
- **Why they are placeholders and not a bug in the chain.** Nothing in the tree
  verifies a release, a rootfs or a policy bundle. The events are placeholders because
  the verifications they would record do not happen; the chain is faithfully recording
  that nothing verified anything. RFC-0.38-001's non-goals exclude release, rootfs and
  policy attestation explicitly, and that scoping was the owner's.
- **Distinct from E-094**, which is the signed attestation record asserting
  `release_verified`/`rootfs_verified`/`policy_verified: **true**`. E-094 is a false
  claim; this is an honest placeholder. They have the same root — no verification
  exists — and different remedies: E-094 must stop asserting `true`, while this needs
  the verification itself.
- **RFC:** none — the claim is the measurement chain's own. RFC-0.38-001's non-goals exclude
  release, rootfs and policy attestation explicitly, and that scoping was the owner's.
- **Status:** **ACCEPTED**, `unscheduled`. A documented v1.0 limitation, recorded in
  `docs/src/releasing/v1-limitations.md` row 14. What closing it needs is real release,
  rootfs and policy-bundle verification — a milestone, not a line, and one that should
  take E-094 with it so the record and the chain become true together.
- **Why it is unscheduled — added 2026-11-11 by the architect, because `unscheduled` with no
  reason reads as merely unprioritised.** It is **not blocked**: `cargo xtask provision-dev
  --allow-tofu-provision` is implemented (`crates/fjell-tools/src/provision.rs`, silent default
  TOFU prohibited), and `fjell-verifyd` already verifies signatures through a `Keyring` with a
  `DevDigest32` anchor and `DevSignatureProvider`. **The 0.42 and 0.43 scope documents said it
  stood downstream of trust-anchor provisioning; that was the architect's own wording, never
  this entry's, and it is withdrawn.** What is true: it is **three artifact classes** — a
  release, a rootfs, a policy bundle — and both the crypto and the trust provider underneath
  them are **development-grade**, so verification shipped today would be bounded by that rather
  than by its own logic. **What would change this:** a production signature provider and a
  non-development trust anchor (row 6's factory station, v1.1), or an explicit owner decision
  that verification against the dev provider is worth shipping first and is labelled as such
  wherever it reports.

  > **Dependency carried here from E-096, 2026-10-27.** `APPEND_EVENT` reconstructs the
  > subject digest from `w1`/`w2` only — **16 of 32 bytes** — and a request cannot carry
  > more: four words, one of them the kind word, leaves three payload words = 24 bytes
  > against the 32 a `Digest32` needs. That is E-085's defect on the append side. It is
  > harmless while the three events carry a literal and load-bearing the moment they carry
  > a real digest, so **whichever line closes this entry must widen that path** (a
  > dedicated op like `APPEND_IMAGE_SET`, or chunking). It was recorded in E-096, which
  > closed on 2026-10-27; it is carried here so closing that entry does not drop it.

  > **Disclosed in the signed bundle, 2026-10-28 (RFC-0.39-002).** Installing
  > `DIAGNOSTICSD` slot 4 makes the chain head readable in a signed diagnostic bundle. So that
  > the head is not read as more than it is, the bundle (`DIAG_BUNDLE_VERSION` 4) carries
  > `measurement_event_count` and `measurement_events_kernel_digested` beside it — **4 and 1**
  > on a normal boot. That *discloses* this entry's condition (three of four events carry a
  > digest a service supplied) by number; it does **not** close it, and the second count is a
  > structural one — it cannot say what those digests are. Whoever makes the three events
  > real must also change `chain_head.rs`'s oracle and this disclosure's expected figures,
  > or the `remote-diag` tier will say so.

  > **Also, from RFC-0.40-001, 2026-10-29.** The signed attestation record now has an
  > availability flag for each of the release, rootfs and policy digests and a
  > `verified_flags` bit gated by it, all currently `false`. Whoever makes release, rootfs
  > and policy verification real must make those available **and** change the `measurement`
  > tier's expectations (`verified_flags=0`, the availability line), or that tier says so.

## E-087 — `measuredd`'s `EXPORT_LOG` exports nothing, and E-085 cited it as the working pattern

- **Found 2026-10-19, scoping 0.38**, while checking whether E-085's ruling could be
  implemented as written. It could not: the mechanism that ruling named does not
  exist.
- **Claim:** `fjell_service_api::measuredd` declares `EXPORT_LOG` (`0x307`),
  `EXPORT_CHUNK` (`0x308`) and `EXPORT_DONE` (`0x309`) — a chunked export of the
  measurement log.
- **Tree, observed 2026-10-19:** the handler is two lines (`main.rs:221`–`:223`):
  `reply(EXPORT_CHUNK, chain.head.latest_seq, 0, 0)` then
  `reply(EXPORT_DONE, 0, 0, 0)`. **No loop, no chunk sequence, no log content** —
  one sequence number and zeros. `EXPORT_LOG` has **two** occurrences tree-wide, its
  declaration and that arm: **no caller has ever existed.**
- **The architect's error this exposes.** **E-085's resolution names this very
  mechanism as the pattern to follow**, and `v1-limitations.md` repeats it. I cited
  constants in the shared API as evidence of a working implementation **without
  reading the handler** — the same mistake, in the same subsystem, that E-085 itself
  was filed about. The genuinely working pattern is `fjell-storaged`'s
  `WRITE_BEGIN`/`WRITE_CHUNK`/`WRITE_COMMIT`, which accumulates 32 bytes per message
  into a bounded 512-byte buffer and commits it, and which `fjell-service-api`'s own
  ABDD note already names as the model. E-085 is corrected.
- **Resolution:** **ACCEPTED** (architect, 2026-10-19), **unscheduled**, in
  `v1-limitations.md`. What closing it needs: the export either works —
  accumulating real log content across chunks as `storaged` does — or the three
  constants and the arm go the way `AUDIT_QUERY` went in RFC-0.35-002, with the
  decision recorded. **A declared export that replies "done" having sent nothing is
  not acceptable**, least of all one cited elsewhere as proof the capability exists.
- **Resolution:** ~~**ACCEPTED**, `unscheduled`~~ → **CLOSED** by **RFC-0.44-001**.

  > **Closed by RFC-0.44-001, 2026-11-15.**
  > `measuredd`'s `EXPORT_LOG`/`EXPORT_CHUNK`/`EXPORT_DONE` and their two-line arm are **deleted**,
  > the way `AUDIT_QUERY` went in RFC-0.35-002 — and `0x307`–`0x309` are recorded as **retired, not
  > reassigned**, the lesson of syscall 120. The removal rested on a sweep over `crates tools tests
  > docs/src .github` that found only the declarations, the arm, snapshot entries and limitations
  > prose: no sender, no test, no `init` call. A stray request now reaches `_ => ERR`.
  > `fjell_measure_format::MAX_EXPORT_CHUNK`, the export's dead companion with zero uses, went with
  > it.

## E-088 — `sys_cap_bind_lease` performs no authority check, fails open, and its own justification is false

- **Found 2026-10-21 by the newly onboarded developer** (onboarding notes, finding
  F1), by reading `crates/fjell-kernel/src/cap/syscall.rs:408`–`:477` against its own
  doc comment. **Re-derived independently by the architect the same day**; every
  element below was confirmed in the tree, not inherited.
- **Claim:** the function's doc comment (`:413`–`:415`) — *"Requires: caller holds
  `CapKind::LeaseAdmin` with `CapRights::LEASE_CREATE`. This ensures only privileged
  services (init, service-manager) can create lease-bound caps, preventing
  unprivileged escalation."*
- **Tree, observed 2026-10-21 at `4d8044a`:** **the body contains no check of any
  kind.** In its place is a comment recording that the enforcement was reverted over
  a `&mut` aliasing concern, with a follow-up *"targets v0.8.x"*, and this
  justification: *"For now the check passes (all spawned services receive a
  LeaseAdmin cap at slot 4 with LEASE_CREATE right, so the invariant holds
  implicitly)."* Then `:464`–`:466` sets `cap.lease = Some(binding)`
  **unconditionally**, overwriting any existing binding.
- **The justification is false in both halves.** `LeaseAdmin` is granted to exactly
  **three** tasks: `SAMPLE_SERVICE` at **slot 1** (`spawn.rs:622`–`:629`),
  `NEG_TEST` at **slot 4** (`:657`–`:663`), and `init` at **slot 30**
  (`main.rs:1141`–`:1145`). Not "all spawned services", and only one of them at
  slot 4.
- **And it is self-defeating even if it were true.** If *every* service held
  `LeaseAdmin` with `LEASE_CREATE`, a check for it would gate nothing, and the doc
  comment's actual claim — *"only privileged services … preventing unprivileged
  escalation"* — would still be false. There is no reading on which the
  documentation describes the shipped behaviour.
- **It is reachable by any task.** `CapBindLease` (syscall 16) is routed into
  `dispatch_m3` (`trap/syscall.rs:29`) and dispatched at `:393` with **no
  per-syscall gate**, and the function performs none. So any task that can issue the
  syscall can bind any **Active** lease to any capability in its own CSpace.
- **The finder's "32 slots, never recycled" is exact, and the architect's first
  draft of this entry wrongly softened it.** `LeaseId` is
  `(generation << 16) | index` over 32 slots. Nothing in `lease/mod.rs` ever returns
  a slot to `Empty` and nothing increments a lease slot's `generation` — the public
  surface is `create`, `current_epoch`, `revoke`, `check_active`, `revoke_owned_by`,
  and `revoke` leaves the state `Revoked`. So the generation is `0` for every lease
  a boot creates and **`LeaseId` is literally the slot index, `0..32`**: a small
  integer, exactly as filed. (Two comments in that module claimed otherwise — `:45`
  that the generation is "incremented when the slot is freed", and `revoke`'s
  retire-before-wrap note that "slot reuse bumps the generation, which invalidates
  old LeaseIds independently". Neither happens; both were corrected on 2026-10-21.
  The retire-before-wrap conclusion stands on its first ground, 2^32 revocations of
  one slot.)
- **Consequence — sharper still than the finder's reading, and derived in the tree.**
  The finder wrote that a task could rebind to "any other Active lease it can name."
  It needs no other lease and no guessing at all: **a task can rebind its capability to its own
  revoked lease and recover it.** `LeaseTable::revoke` (`lease/mod.rs:135`) sets
  `state = Revoked` and advances the epoch, after which capabilities holding the old
  `epoch_at_issue` fail. But `sys_cap_bind_lease` reads the epoch through
  `current_epoch` → **`get` (`lease/mod.rs:172`), which refuses only a generation
  mismatch or an `Empty` slot — a `Revoked` slot passes** — and then writes
  `cap.lease = Some(LeaseBinding { lease_id, epoch_at_issue: <current epoch> })`. One
  ungated syscall, on the caller's own lease id, re-stamps the capability with the
  post-revocation epoch, and the step-7 check passes again. **Epoch revocation is
  undone at the binding step** — the invariant ADR-0003
  (`docs/src/adr/0003-lease-epoch-revocation.md`) and the Verus target
  `verification/verus/lease/lease_epoch.rs` are built on.
- **The check was installed everywhere except the step that feeds it.** RFC 006
  introduced `Capability::check_lease()`; RFC 015 installed it in `check_right()`
  (IPC), `sys_cap_copy`, `sys_cap_mint` and `sys_cap_inspect`, its stated consequence
  for omitting it being *"a revoked cap can still be used for IPC and capability
  operations"*. **`sys_cap_bind_lease` appears in neither list**: the call that
  decides which lease and which epoch a capability answers to was never brought under
  the guard it supplies.
- **Two further claims inside the same function are false.** The step-2 comment reads
  *"Get the current epoch for the lease (must be Active)"* — it need not be, and that
  is exactly what makes the paragraph above work. And the doc comment's provenance,
  *"RFC 042: bind a lease to an existing capability so that `require_cap` step 7
  verifies the lease is still active on every use,"* names the wrong RFC:
  `rfcs/done/042-v02-negative-test-expansion.md` is v0.2.0 negative-test expansion
  and mentions neither `bind_lease` nor `LeaseBinding`. The mechanism is RFC 006's.
- **Why this is OPEN and not ACCEPTED, with the precedent that decides it.** The
  closest entry is **E-011**, a capability-rights-validation gap classified ACCEPTED
  — and its own resolution gives the ground: *"Not a live security hole — the
  syscall fails closed (`UnknownSyscall`) rather than installing with excess
  rights."* **This one fails open**: it is dispatched, it performs no check, and it
  **succeeds**. The register's legend defines ACCEPTED as *"drift is a documented,
  deliberate v1.0 limitation"*, and labelling a fail-open authority gap deliberate
  would be a false label. By the same legend this is **OPEN — drift live**.
- **What that costs, stated plainly:** Gate 7 refuses while any entry is OPEN, so
  this blocks a 0.38.0 cut. That is the gate doing its job, and the remedy is the
  owner's to choose: fix it inside 0.38, schedule it as its own line, or record an
  accepted-risk rationale that says why a fail-open authority gap is tolerable —
  which is a decision the standing instruction reserves and the architect does not
  make alone.
- **Status:** ~~**OPEN** (architect, 2026-10-21), scheduled to **RFC-0.38-002** on
  2026-10-21 by the owner's acceptance of a separate line for it. What closing it needs:
  the check the doc comment already describes, implemented against the `ct`
  parameter the function already holds — which is what the reverted version got
  wrong and what its own follow-up note describes — plus the lease-state check the
  step-2 comment already claims (the epoch read must refuse a `Revoked` slot), a
  negative tier proving an unprivileged task is refused, and a tier proving a revoked
  lease cannot be rebound. **No negative test covers this path today.**~~ →
  **CLOSED** by **RFC-0.38-002**.

  > **Closed by RFC-0.38-002, 2026-10-22.** `sys_cap_bind_lease` now refuses a caller
  > that holds no `Active` `LeaseAdmin` capability carrying `LEASE_CREATE`
  > (`PermissionDenied`), then refuses a lease that is not `Active`
  > (`LeaseRevoked`; `InvalidCap` if there is no such lease), then binds. The
  > authority is found by scanning the caller's CSpace through the `ct` and `tidx`
  > the function already holds (`ct.cspace(tidx)`, a shared reborrow that ends before
  > `cspace_mut`) — no second `get_kernel_state()`, no `unsafe`, which is what the
  > reverted attempt got wrong. `LeaseTable::active_epoch` is the new accessor;
  > `current_epoch` keeps admitting a `Revoked` slot because `sys_lease_inspect`
  > reads it. The doc comment now describes the behaviour, the "reverted … targets
  > v0.8.x" note is gone, and the `RFC 042` provenance is corrected to RFC 006 at
  > both sites. Five markers in the `capability` profile: `REBIND_AFTER_REVOKE_REFUSED`,
  > `REVOKED_STAYS_REVOKED`, `BIND_LEASE_WITHOUT_RIGHT_REJECTED`,
  > `BIND_LEASE_WITHOUT_AUTHORITY_REJECTED`, `REVOKED_NOT_REVIVED_BY_UNPRIVILEGED_BIND`
  > — the tier was run against the unfixed kernel first and failed (three
  > `NEG:HARNESS:UNEXPECTED_OK`, the last of them a dead capability usable again).
  >
  > **Correction to this entry's own "Consequence" paragraph, found by that run
  > (the original text above is left as written).** *A task cannot recover a
  > revoked capability by rebinding it to its own revoked lease.* Before the fix the
  > kernel did accept that bind (the epoch read admitted a `Revoked` slot), but the
  > capability stayed unusable afterwards: `LeaseTable::check_active`
  > (`lease/mod.rs`) requires `state == Active` as well as an epoch match, and a
  > revoked slot is never `Active` again, so re-stamping the epoch cannot satisfy
  > step 7. Measured, not argued — `NEG:CAP:REVOKED_STAYS_REVOKED:PASS` appeared in
  > the pre-fix run beside the accepted bind. What **did** recover authority before
  > the fix was the finder's original path: **binding the dead capability to a
  > different `Active` lease, by a task holding no `LeaseAdmin` at all.** That is
  > the case the last marker above now refuses, and it was shown reviving the
  > capability before the fix. Refusing a bind to a `Revoked` lease is kept as
  > fail-closed hardening (a binding that can never pass is only a way to hide the
  > revocation from the binder), not as the recovery fix.
  >
  > **What the check does not do, stated so it is not read as more.** A task that
  > *does* hold `LeaseAdmin` (`init`, `sample-service`, `neg-test`) can still bind
  > any capability it owns to any `Active` lease, replacing an earlier binding —
  > that is what the authority means, and the ABI carries no way to name which
  > lease a particular administrator may use. Whether a bound capability should be
  > immutable once bound is a design question for the architect; it is not
  > answered here. Nothing about lease or task-slot lifetimes changed. Full detail
  > in `rfcs/answers/RFC-0.38-002-a-lease-binding-needs-the-authority-it-claims-answer.md`.

## E-089 — `sys_ipc_try_recv` neither wakes a blocked sender nor installs a reply edge, and UART RX delivers one byte per boot

- **Found 2026-10-21 by the newly onboarded developer** (onboarding notes, finding
  F2). **Re-derived independently by the architect the same day.**
- **Claim:** `fjell-driver-uart` forwards each received byte to `init` over IPC, and
  ROADMAP 0.25 describes the console as interactive.
- **Tree, observed 2026-10-21 at `4d8044a`:** `sys_ipc_try_recv`
  (`cap/syscall.rs:785`–`:827`) takes `table: &TaskTable` and **discards it** —
  `let _ = table; // future: per-task stats` — and on success calls `deliver(tf,
  &msg)` and nothing else. `sys_ipc_recv` (`:593`–`:608`) does two further things:
  for a call it installs the reply edge, and for a one-way send it
  **`wake`s the sender** (*"One-way send: sender can proceed immediately"*).
- **The chain, each link confirmed:**
  1. `sys_ipc_send` on `SendResult::Queued` calls **`block(tasks, sched, cur_id)`**
     (`:540`–`:543`) — a sender with no waiting receiver blocks.
  2. `fjell-driver-uart` calls `sys_ipc_send(CAP_INIT_EP.0, byte)` and then
     `sys_irq_ack(CAP_IRQ)` on the **next line** (`main.rs:89`, `:91`).
  3. The only receive on that endpoint is `init`'s **polling**
     `sys_ipc_try_recv(UART_RX_EP)` (`main.rs:1173`). There is no blocking recv on
     `UART_RX_EP` anywhere.
- **So:** the first byte queues; the driver **blocks inside the send**; `init`'s
  `try_recv` takes the message but never wakes the driver; the driver never reaches
  `sys_irq_ack`; the UART interrupt is never acknowledged; **no second byte is ever
  delivered.** The same defect strands any caller whose `ipc_call` is dequeued by a
  `try_recv` receiver, because no reply edge is installed.
- **Why nothing saw it, and this is the part that matters.** **Every QEMU profile
  that injects input injects exactly one byte** — nine profiles, each a single
  character (`"D"`, `"F"` ×2, `"L"`, `"P"`, `"Q"`, `"R"` ×2, `"Z"`). The tiers pass
  because no test has ever sent a second byte. The defect is not hidden by a weak
  assertion; it is hidden by the **shape of the test inputs**, which is a harder
  thing to notice and exactly what an outside reader found on their first pass.
- **A gap in the original design, not a regression.** RFC 019
  (`rfcs/done/019-ipc-try-recv-cooperative-services.md`, Implemented v0.1.0) added
  `sys_ipc_try_recv` precisely to escape a deadlock — *"spawned services cannot
  signal readiness without blocking on recv (which deadlocks without preemption)"* —
  and specified it as `EndpointTable::try_recv()` *"without blocking"*, returning
  `Ok` / `WouldBlock` / `InvalidCap`. Waking a blocked sender and installing a reply
  edge appear nowhere in that specification. The receiver-side deadlock it was built
  to avoid is now reproduced on the **sender** side, by the same absence of
  preemption.
- **Status:** ~~**OPEN** (architect, 2026-10-21), scheduled to **RFC-0.38-003** on
  2026-10-21. Live drift, not a
  deliberate limitation, by the same reasoning as E-088 — and it fails open in its
  own way: the driver is stranded rather than erroring, so nothing reports a
  failure. What closing it needs: `try_recv` takes `&mut TaskTable` and a scheduler
  and does what `recv` does on delivery — wake a one-way sender, install a reply
  edge for a call — **and a tier that injects at least two bytes**, which no profile
  has ever done. The second half is the one that keeps it closed.~~ →
  **CLOSED** by **RFC-0.38-003**.

  > **Closed by RFC-0.38-003, 2026-10-22.** `sys_ipc_try_recv` and `sys_ipc_recv`
  > now share one function, `complete_receive` (`cap/syscall.rs`), for what happens
  > to a message once it is off an endpoint's send queue: a call gets its reply edge
  > (with its lease binding, RFC 034) and is not woken; a one-way send wakes its
  > sender; then the message is delivered and the audit event recorded. The handler
  > takes `&mut CapTable`, `&mut TaskTable` and the scheduler — the ones
  > `dispatch_ipc_try_recv` already holds from its single `get_kernel_state()`, so
  > no second borrow and no `unsafe`. The wake helper is the existing `wake`.
  > Two tiers, both run against the unfixed kernel first and failing:
  > `uart-rx` now types **two** bytes and asserts both, by value and by order
  > (`uart byte='Q' … (#1)`, `uart byte='W' … (#2)`); and `ipc` gained
  > `NEG:IPC:TRY_RECV_CALL_REPLIED`, the one call in the tree served through the
  > non-blocking receive (`neg-test` drains with `try_recv` only; `sample-service`
  > is the caller and prints the marker only on the reply label it was told to
  > expect). Before the fix the reply was refused
  > (`NEG:HARNESS:TRY_RECV_REPLY_REFUSED`) and the caller was never woken.
  >
  > **A second cause the chain above did not name, found by the first run.**
  > With the kernel fixed and the two-byte profile otherwise unchanged, the
  > driver took *both* bytes (two `driver-uart: byte received`) but the second was
  > never delivered: `fjell-init`'s poll loop `break`s after the first byte it
  > receives and then exits, so there was no receiver. The kernel defect was real
  > and is fixed; it was not the only thing making the console deliver one byte.
  > `init` now ends the window at a trigger byte (`F`, `R`, `P`, `L`, `D`), as
  > before, and otherwise keeps polling until its budget runs out.
  >
  > **What this does not make true.** The ROADMAP's "interactive" (0.25) was more
  > than the tree delivers and carries a dated correction: bytes are delivered, in
  > order, while `init` is polling; after `init` exits nothing receives, and the
  > driver, measured, takes one further byte, blocks in its send and reads no more.
  > A long-lived console consumer is not built and was not this line's. Full detail
  > in `rfcs/answers/RFC-0.38-003-a-non-blocking-receive-must-not-strand-its-sender-answer.md`.

## E-090 — `RFC-v0.7.4-003` specified a `LEASE_BIND` right and a lease-scope check for `sys_cap_bind_lease`; neither exists

- **Found 2026-10-22 by the implementer of RFC-0.38-002**, while establishing which
  right the authority check should require. **Re-derived by the architect the same
  day.**
- **Claim:** `rfcs/done/RFC-v0.7.4-003-capability-authority-hardening.md` (Status:
  Implemented) specifies, at `:54`, that "sys_cap_bind_lease requires LeaseAdmin +
  LEASE_BIND right and" a scope check; at `:155`–`:156` it writes the handler as
  `require_cap_on_ct(CapKind::LeaseAdmin, LEASE_BIND)?` with the comment "scope must
  cover the target lease"; at `:196` it declares
  `pub const LEASE_BIND: Self = CapRights(1 << 25);`; and at `:359` it allocates an
  audit code `AUDIT_LEASE_BIND_REJECTED = 0x0604`.
- **Tree, observed 2026-10-22 at `1bb0142`:** `crates/fjell-cap/src/rights.rs` defines
  `LEASE_CREATE` (`1 << 16`), `LEASE_REVOKE` (`1 << 17`) and `LEASE_INSPECT`
  (`1 << 18`). **There is no `LEASE_BIND` bit anywhere in the tree** — `1 << 25` is
  unallocated — and no scope check exists on any lease path. The only occurrences of
  the identifier are inside that RFC's own text.
- **Same shape as E-023 and E-028**: an RFC marked `Implemented` while a named,
  checkable piece of its own specified deliverable was never built. The register now
  has three instances of this shape, which is itself worth noting — `rfc-status-folder`
  verifies that a Status matches its folder and nothing verifies that an RFC's
  deliverables exist.
- **What this costs, stated precisely.** RFC-0.38-002 closed **E-088** by requiring
  `CapKind::LeaseAdmin` + `CapRights::LEASE_CREATE`, which is what the syscall's own
  doc comment and RFC 049 `:78` both name, and which is the right the implementer was
  correct to use rather than inventing the missing one. So the syscall now fails
  closed for a task without authority. What is still absent is the **granularity**
  RFC-v0.7.4-003 specified: with no `LEASE_BIND` bit, the right that gates *creating*
  a lease also gates *binding* one, and with no scope check **a holder of
  `LeaseAdmin` + `LEASE_CREATE` may bind any capability it owns to any `Active`
  lease, replacing an existing binding**. Three tasks hold such a capability
  (`sample-service` slot 1, `neg-test` slot 4, `init` slot 30).
- **Why ACCEPTED and not OPEN.** Unlike E-088, this does not fail open: the
  authority check runs and refuses, and the residual is a coarse grant to three
  privileged tasks rather than an escalation path for an unprivileged one — which is
  the same distinction **E-011**'s ACCEPTED status rests on. It is a documented v1.0
  limitation from this entry forward, recorded in
  `docs/src/releasing/v1-limitations.md` row 9.
- **Status:** **ACCEPTED**, `unscheduled`. What closing it would need: the
  `LEASE_BIND` bit, the scope representation a lease-scoped capability would carry,
  and the scope representation a lease-scoped capability would carry.
- **Ruled 2026-10-22 (architect, at the owner's delegation): a lease binding is set
  once and cannot be replaced.** This removes the *rebind* half of the gap above
  without any of RFC-v0.7.4-003's machinery. The ground: ADR-v0.7.4-003 removed
  parent-based cascading revocation (`parent = None`) on the promise that lease
  revocation invalidates every copy sharing a binding — a promise only as strong as
  the binding's immutability, since a mutable one lets the party being revoked move
  off the lease first. A scope check would shrink that hole, not close it: a holder
  could still move a capability between two in-scope leases. Immutability is one
  rule, needs no new rights bit or ABI, and **is a no-op for every current caller**:
  bootstrap capabilities carry `lease: None` (`cspace.rs:140`, `slot.rs:14`), a copy
  inherits its source's binding, and all three live call sites bind a copy of an
  unbound capability. What remains of this entry is the *first-bind* question — which
  lease a holder may bind to at all — which immutability does not answer. Placement
  is the owner's.
- **Scope narrowed 2026-10-22, and the remainder split to E-091.** The owner accepted
  RFC-0.38-004 for the ruling above, so **this entry is now the *rebind* half only**:
  that `sys_cap_bind_lease` replaces an existing binding. The *first-bind* half — the
  unbuilt `LEASE_BIND` right, the unbuilt scope check, and the question of which lease
  a holder may bind to at all — is **E-091**, ACCEPTED and unscheduled. Split before
  closure rather than at it, so the implementing line has one unambiguous target;
  the precedent for splitting at all is **E-074** from **E-072**, "so a closed entry
  does not carry live residuals". The body above is left as written.

- **Resolution (rebind half):** ~~**ACCEPTED**, `unscheduled`~~ → **CLOSED** by
  **RFC-0.38-004**. The *first-bind* half stays open as **E-091** (ACCEPTED,
  unscheduled) and is not touched by this closure.

  > **Closed by RFC-0.38-004, 2026-10-22.** `sys_cap_bind_lease` refuses a capability
  > that already carries a `LeaseBinding` with `BadState` — to a different `Active`
  > lease and to the very same lease and epoch alike; there is no idempotent
  > exception, no unbind, and `cap_copy` still inherits the source's binding. The
  > order inside the handler is authority (RFC-0.38-002), then the target (an
  > occupied slot, not already bound), then the lease's state, then the write — so a
  > caller without authority gets `PermissionDenied` whatever the target's state.
  > `BadState` is the existing error that says "the object is in a state that forbids
  > this"; no `SysError` was added. Evidence: the `capability` profile gained
  > `SAME_LEASE_REBIND_REFUSED`, `SECOND_BIND_REFUSED` and, the property,
  > `ORIGINAL_LEASE_STILL_KILLS` (revoke the first lease; the capability dies) —
  > run against the unfixed kernel first, where the second bind succeeded and the
  > capability survived the revocation. Premise checked: the only writer of
  > `Capability.lease` is this syscall; every bootstrap capability is `lease: None`;
  > the live callers bind fresh copies of unbound slots.
  >
  > **Not done, and why.** The audit record for a bind is still
  > `AuditKindInternal::CapMint`. The kernel's kind value is the `u16` user space
  > decodes through `fjell_audit_format::AuditKind` (a published enum in the ABI
  > snapshot; unknown values decode to `Internal`), so a distinct kind is an ABI
  > addition and was left, as the RFC directs. The same check found an older
  > mismatch: the kernel's enum defines `LeaseRevoked = 40` and `CapDenied = 41`, which that
  > decoder does not know (it has `LeaseRevoked = 16`); a record of either would read as
  > `Internal`. (Whether the kernel appends them was not checked here.)
  > The dated correction to RFC-v0.7.4-003's "recursive primitive" paragraph is in
  > that RFC beside its text.

## E-091 — the `LEASE_BIND` right and lease-scope check `RFC-v0.7.4-003` specified still do not exist: nothing limits *which* lease a holder may bind to

- **Split from E-090 on 2026-10-22** when the owner accepted RFC-0.38-004 for that
  entry's rebind half. Originally found 2026-10-22 by the implementer of RFC-0.38-002.
  Split before closure so that a closed entry carries no live residual — the **E-074
  from E-072** precedent.
- **Claim:** `rfcs/done/RFC-v0.7.4-003-capability-authority-hardening.md` (Status:
  Implemented) specifies at `:54` that "sys_cap_bind_lease requires LeaseAdmin +
  LEASE_BIND right and" a scope check; writes the handler at `:155`–`:156` as
  `require_cap_on_ct(CapKind::LeaseAdmin, LEASE_BIND)?` with "scope must cover the
  target lease"; declares `pub const LEASE_BIND: Self = CapRights(1 << 25);` at `:196`;
  and allocates `AUDIT_LEASE_BIND_REJECTED = 0x0604` at `:359`.
- **Tree, observed 2026-10-22 at `3683f04`:** `crates/fjell-cap/src/rights.rs` has
  `LEASE_CREATE` (`1 << 16`), `LEASE_REVOKE` (`1 << 17`), `LEASE_INSPECT` (`1 << 18`).
  **No `LEASE_BIND` bit exists**, `1 << 25` is unallocated, no scope check exists on any
  lease path, and that audit code is unallocated. The identifier's only occurrences in
  the tree are inside that RFC's own text.
- **What remains at risk once RFC-0.38-004 lands.** That line makes a binding
  immutable, so a capability can no longer *escape* the lease governing it. It does not
  constrain the **first** bind: the right that gates *creating* a lease still gates
  *binding* one, and with no scope check a holder of `LeaseAdmin` + `LEASE_CREATE` may
  bind an unbound capability to **any** `Active` lease, including one it does not own.
  Three tasks hold such a capability (`sample-service` slot 1, `neg-test` slot 4,
  `init` slot 30).
- **Third instance of a shape the register now tracks three times**: an RFC marked
  `Implemented` while a named, checkable piece of its own specified deliverable was
  never built — with **E-023** and **E-028**. `rfc-status-folder` verifies that a
  Status matches its folder; **nothing verifies that an RFC's named deliverables
  exist**, which is the gap all three share and which may deserve an instrument of its
  own.
- **Why ACCEPTED and not OPEN.** It does not fail open: `sys_cap_bind_lease` refuses a
  caller without authority (RFC-0.38-002, closing E-088) and, once RFC-0.38-004 lands,
  refuses to replace a binding. The residual is a coarse grant to three privileged
  tasks, not an escalation path for an unprivileged one — the distinction **E-011**'s
  ACCEPTED status rests on. Recorded in `docs/src/releasing/v1-limitations.md` row 10.
- **Status:** **ACCEPTED**, `unscheduled`. What closing it would need: the `LEASE_BIND`
  bit, the scope representation a lease-scoped capability would carry, and a decision
  about whether lease ownership alone should constrain the target. None of that is
  decided here.
- **Resolution:** ~~**ACCEPTED**, `unscheduled`~~ → **CLOSED** by **RFC-0.42-001**.

  > **Closed by RFC-0.42-001, 2026-11-10.** `LEASE_BIND` took bit **30**, not the `1 << 25`
  > the done RFC specified: bit 25 is held by `REBOOT`, and moving a shipped bit is an ABI
  > break, which is refused. No widening was needed — `CapRights` is `pub u64`, widened from
  > `u32` in v0.2.0, with bits 0–29 allocated and 34 free. **The done RFC is annotated rather
  > than silently deviated from**, so a reader who finds `1 << 25` in `rfcs/done/` can
  > discover why without reading the diff. **Owner-only bind** was kept: the done RFC's
  > `caller_has_lease_admin_over` clause was the hole, which the architect's first summary
  > stated more narrowly than its source. Two amendments were needed, both correcting the
  > architect: Amendment 1 withdrew R3/R4 as written, and Amendment 2 removed **E-093** from
  > the line, leaving it restated and unscheduled.

## E-092 — the kernel audits lease revocation under a code the published decoder does not know, and the decoder's own `LeaseRevoked` is unreachable

- **Noticed 2026-10-22 by the implementer of RFC-0.38-004** while establishing whether
  a distinct audit kind for a bind would be an ABI addition (it would be, so the
  `CapMint` mislabel was correctly left). They flagged the discrepancy and said they had
  **not** checked whether the kernel appends the values. **The architect checked: it
  does.**
- **Tree, observed 2026-10-22 at `b118465`:**
  - Kernel: `AuditKindInternal::LeaseRevoked = 40` and `CapDenied = 41`
    (`crates/fjell-kernel/src/audit/ring.rs:45`–`:46`). `LeaseRevoked` **is appended on
    every lease revocation** (`crates/fjell-kernel/src/lease/mod.rs:343`).
  - User space: `AuditKind::LeaseRevoked = 16` and `Internal = 255`
    (`crates/formats/fjell-audit-format/src/lib.rs:40`, `:49`), and `from_u16` ends
    `_ => Self::Internal` with **no arm for 40**.
- **So two things are true at once.** Every lease-revocation record the kernel writes
  decodes as **`Internal`** — `fjell-auditd` reads it that way — and the published ABI's
  `LeaseRevoked` variant is **unreachable**, because nothing anywhere emits 16. The
  audit trail silently loses the classification of the one event class the lease
  mechanism exists to record, which is also the event three lines of this milestone
  (RFC-0.38-002, -004) were spent making trustworthy.
- `CapDenied = 41` has **no emitter and no decoder arm** — a dead declaration on both
  sides.
- **Cheaper than the mislabel it was found beside.** The `CapMint`-for-a-bind defect
  needs a new `AuditKind` variant, which is an ABI addition, and RFC-0.38-004 therefore
  left it. **This one does not**: it is a disagreement between two existing values, and
  nothing depends on the current wire value because nothing successfully decodes it.
  Whichever line takes it should pick one direction deliberately and say which — adding
  a `40 =>` arm preserves the wire format; changing the kernel to emit 16 preserves the
  published enum.
- **Why ACCEPTED and not OPEN.** No authority is granted or withheld wrongly and
  nothing fails open; the defect is observability, and the record is still written, just
  classified `Internal`. Same ground as **E-011** and **E-028**. Recorded in
  `docs/src/releasing/v1-limitations.md` row 11.
- **Status:** **ACCEPTED**, `unscheduled`. What closing it needs: one of the two
  directions above, a check that no other kernel audit kind is undecodable (the two
  enums should be compared wholesale, not just for these values), and a disposition for
  `CapDenied`.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-0.40-002**.

  > **Closed by RFC-0.40-002, 2026-10-29.** **Direction (a): the kernel emits 16.**
  > `AuditKind` is the published ABI and the kernel is the implementation, so the
  > implementation moved; it also leaves one value meaning the event where (b) would have
  > left two and the published one forever unemitted. The reason to take (b) would have been
  > something that depends on the value 40, so that was looked for: nothing in the tree does
  > (no evidence file, expected-markers artefact, tier or decoder; `auditd:51` is the only
  > decode site; the only `40` near audit code is `SysError::LeaseRevoked`'s unrelated
  > syscall error code `-40`).
  >
  > **The wholesale comparison**, by a script that parses both enums and diffs the value
  > sets rather than a reading: **22 variants each; exactly one mismatched value —
  > `LeaseRevoked`, kernel 40, userspace 16; one kernel-only name, `CapDenied = 41`; one
  > userspace-only name, `Internal = 255`** — the architect's table, exactly. Control: the
  > same script on a copy with an unrelated value changed (`CapDrop` 15 → 14) flagged both
  > `CapDrop` and `LeaseRevoked` without being told where to look. After the fix the same
  > script reports no mismatch.
  >
  > **`CapDenied = 41` is deleted:** emitted by nothing, decoded by nothing. **No emitter
  > was added.** Whether capability denials should be audited at all is a separate decision
  > and is raised in the review request, not answered here.
  >
  > **Evidence.** The `audit` tier asserts the *decoded name*, not the raw kind word: a lease
  > is created and revoked, the ring is drained, and the record the kernel emitted is run
  > through the decode `auditd` uses (`AuditRecordBin::from_bytes` → `AuditKind::from_u16` →
  > `label`). Against the unfixed kernel it printed *"decodes as 'internal'"* and the tier
  > failed on the missing marker; after the fix, *"decodes as 'lease.revoked'"* and it
  > passes. The ABI snapshot moved only by the tier's marker constant (+1); `AuditKind` did
  > not move (Removed 0, Changed sig 0).
  >
  > **A finding this line did not fix.** The assertion could not go through `auditd`'s own
  > output: `auditd` drains the ring once when it starts and then only when something sends
  > it a message, and nothing does (its trigger was named as never fixed in RFC-0.28-001 and
  > RFC-0.33-001). In a normal boot its output holds 9 early-boot records and no revocation.
  > So the decoded name is asserted in `neg-test` through the same decode, and whether
  > `auditd` should get a working trigger is the architect's.

## E-093 — `RFC-v0.7.4-003` removed recursive revocation on the premise that "every meaningful cap MUST have a lease"; that was never enforced, so most capabilities have neither mechanism

- **Found 2026-10-22 by the implementer of RFC-0.38-004**, in the course of R5's
  correction to that RFC, and offered unasked with a request to check that it belonged.
  **It belongs**, and it is the larger half of what R5 uncovered. **Re-derived by the
  architect.**
- **Claim:** `rfcs/done/RFC-v0.7.4-003-capability-authority-hardening.md:243`–`:246`:
  "The behaviour is preserved (`parent = None`) but the rationale is codified:
  kernel-local recursive revocation is intentionally not supported **because every
  meaningful cap MUST have a lease**, and lease revocation is the recursive primitive."
- **Tree:** nothing enforces it, and it is not true. `CSpace::install` sets
  `lease: None` (`crates/fjell-cap/src/cspace.rs:140`), documented at
  `crates/fjell-cap/src/slot.rs:14` — "Bootstrap capabilities carry `lease: None`" — and
  `CSpace::copy` inherits a source's binding *or its absence*. Only a capability a
  `LeaseAdmin` holder has explicitly bound is lease-governed, and in the shipped tree
  the only callers that bind are `sample-service` and `neg-test`.
- **The consequence is architectural, not cosmetic.** Parent-based recursive revocation
  was *removed* on this premise. Where the premise does not hold — which is the common
  case — a copied capability has **no recursive revocation at all**: not parent links,
  which were deleted, and not a lease, because it has none. `cap_revoke` clears one slot
  and copies survive, which is documented as intentional on the understanding that
  leases cover the recursive case. For unbound capabilities nothing covers it.
- **Distinct from E-090 and E-091**, both of which concern a capability that *is* bound:
  E-090 was that a binding could be replaced (closed by RFC-0.38-004); E-091 is that
  nothing limits which lease a bind may target. This is about the capabilities that were
  never bound at all — the coverage of the mechanism rather than its behaviour.
- **Why ACCEPTED and not OPEN.** No live delegation path in the shipped tree depends on
  revoking a delegated capability: production services receive fixed bootstrap
  capabilities and do not delegate, and the two services that bind leases are test
  fixtures. So nothing fails open today. It is a real limit on the design and is
  recorded as one, in `docs/src/releasing/v1-limitations.md` row 12.
- **RFC:** RFC-v0.7.4-003 -- its text at `:243`-`:246` is the claim; re-marked `Implemented-with-Errata` 2026-11-23.
- **Status:** **CLOSED** (architect, 2026-11-24, at RFC-0.48-001's stage-2 review). Was ACCEPTED and
  `unscheduled`, on the view that closing it needed a decision rather than an implementation: enforce
  the premise, or withdraw it and say that recursive revocation covers only lease-bound capabilities.
  **0.48 took the first path**, which is the one that changes nothing the capability model promises.
- **What closes it.** `spawn()` creates a **boot lease** before any frame is allocated — so a full
  table fails the spawn with nothing to undo — and **one pass binds every capability the task holds**,
  so no `lease: None` literal was edited and a new grant cannot forget to be bound. The lease is owned
  by the **spawner** and recorded in the subject's TCB, revoked when the subject exits or faults; it is
  deliberately **not** ended by its owner's death, because `init` exiting must not strip every service
  it started. `MAX_LEASES` is **128** with a compile-time assert that the table holds one lease per
  task plus a delegator's whole quota, and **0 Verus obligations changed** — the model has no capacity
  token.
- **Two named exceptions remain, and they are the honest residue:** `neg-test`'s and
  `sample-service`'s slot 0 stay unbound, because those two fixtures exist to bind capabilities to
  leases *they* create and a capability binds **once** (E-090) — a source already bound at boot could
  never be bound again, and their lease scenarios would have nothing to copy. **2 of the ~101
  capabilities a boot installs**, each named with its reason in the `bootstrap-leases` subcheck, which
  fails if the list grows without a reason or if an entry outlives its need.
- **What this does not buy, said plainly so the claim cannot drift.** Lease revocation withdraws
  authority exercised **per call**. It does not reclaim authority that has become a **mapping**: an
  `MmioRegion` capability bound to a revoked lease stops a task mapping *again*, and the pages it
  already mapped stay, because **`MmioUnmap` is declared in the ABI and dispatched nowhere** (v1.0
  limitations row 7). DMA is the counter-example and the proof the project can do this when it
  chooses: `sys_dma_revoke` is dispatched, requires `DmaRegion` + `DMA_REVOKE` through the funnel, and
  unmaps the owner's page **verified**. `bootstrap-leases` fails if `MmioUnmap` is ever dispatched, so
  the day the premise changes the check says *restate the claim* rather than letting it rot.

## E-094 — the signed attestation record is built from constants, including three `*_verified: true` flags, and is independent of the measurement chain

- **Found 2026-10-22 by the implementer of RFC-0.38-001**, extending R1's placeholder
  sweep past the three crates it had covered — the sweep that requirement asked for,
  which the earlier pass had scoped too narrowly. **Re-derived by the architect the same
  day.** Filed rather than folded into RFC-0.38-001, on the architect's ruling, because
  it is a separate defect one hop downstream and widening that line would delay E-086
  behind it.
- **Claim:** `attestd` produces a signed attestation record describing this node's boot,
  verification and measurement state. **E-086** and RFC-0.38-001 both say the
  measurement chain is that record's root — "`attestd` sets its provider measurement
  from `chain.head` … Every step is faithful."
- **Tree, observed 2026-10-22 at `88f03d4`:** `attestd` always runs `sign_v2`
  (`registry.enter_enforcing()` is unconditional), and `sign_v2` builds the record with
  `AttestationRecordV2::dev`
  (`crates/formats/fjell-attestation-format/src/v2.rs:321`–`:336`), which supplies:
  `boot.kernel_digest` `Digest32([0x11; 32])`; `verification.release_digest`
  `[0x22; 32]`, `rootfs_digest` `[0x33; 32]`, `policy_digest` `[0x44; 32]`;
  `measurement.head_seq: 1`, `measurement.chain_digest` `[0x55; 32]`,
  `included_from_seq: 1`, `included_to_seq: 1`; and
  **`release_verified: true`, `rootfs_verified: true`, `policy_verified: true`**.
  `sign_v1` (the Bootstrap fallback, unreachable in practice) carries the same shape.
- **The sequence number is accepted and discarded.** `sign_v2`'s parameter is
  `#[allow(dead_code)] _meas_seq: u64`, commented "v0.7: forwarded to measurement chain
  header", and is never read. `init` passes `GENERATE` the literal `4u64`
  (`fjell-init/src/main.rs:1019`–`:1023`), so even the discarded value was a literal.
- **`attestd` has no route to the chain.** `provider.set_measurement(chain.head)` has
  exactly one call site — `fjell-measuredd/src/main.rs:204` — on `measuredd`'s own
  `DevelopmentTrustProvider`, in `measuredd`'s address space. `attestd` holds no
  endpoint to `measuredd`. **So RFC-0.38-001 making the chain real cannot change what
  any attestation record says**, and E-086's "compounds through the whole attestation
  path" is wrong in its middle link. Both carry dated corrections.
- **Why this is worse than E-086, which it was found beside.** E-086 is placeholders in
  a chain nothing yet reads. This is placeholders in an artefact that **is signed,
  transmitted and verified** — the three `*_verified: true` flags assert that release,
  rootfs and policy verification succeeded, and no verification runs. A consumer
  checking the signature gets `VERIFY_OK` over assertions with nothing behind them. It
  is the E-086 shape at the point where it is hardest to notice, because the
  cryptography is real and the content is not.
- **Why ACCEPTED and not OPEN.** The crate is a development profile: `attestd`'s
  provider is `DevelopmentTrustProvider`, the keyed-SHA-256 dev signer (see **E-028**,
  and the `development-ed25519` label the onboarding review flagged), and nothing in a
  shipped deployment consumes these records as authority — there is no deployment. It
  does not fail open against an attacker; it misreports to a reader. By the same ground
  as **E-011** and **E-028**, ACCEPTED. Recorded in
  `docs/src/releasing/v1-limitations.md` row 13.
- **Status:** **ACCEPTED**, `unscheduled`. What closing it needs, and it is a line of
  its own, not a patch: a route from the chain to `attestd` (an endpoint, which is the
  capability-topology question RFC-0.38-001 defers to 0.39), real values for
  `kernel_digest` and the three verification digests, and — first — a decision about
  the three `*_verified` flags, which must not be `true` until something verifies.
  Asserting `false` honestly is available immediately and is probably the right first
  step.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-0.40-001**.

  > **Closed by RFC-0.40-001, 2026-10-29.** The record stops asserting what never
  > happened. `AttestationRecordV2::dev` is replaced by `local`, and the record's
  > `SCHEMA_VERSION` goes 2 → 3: the three `*_verified` flags are **`false`**; the five
  > digests nothing computes are **zero behind an adjacent availability flag**
  > (`ClaimAvailability`), zeroed by the *encoder* whatever the field holds — the pattern
  > `fjell-diag-format` already implements, not a second one — and a `verified_flags` bit
  > is written only beside an available digest. The measurement section is the chain's
  > real head: `attestd` holds a `CALL` capability to `measuredd` (slot 4) and reads it
  > through `fjell_service_api::measuredd::read_chain`, the same consistent
  > head-plus-counts reader `diagnosticsd` uses; if the chain cannot be read the section
  > is unavailable (shown: with the capability removed the record says `measurement=0`,
  > `head_seq=0`, a zero digest — no stale or literal head). `sign_v2` no longer takes the
  > sequence number it never read, and `GENERATE` now takes no words (a non-zero one is
  > refused, not ignored; `init` had been passing a number nothing used). `sign_v1`'s three
  > flags are `false` too (free; the path is unreachable, `enter_enforcing()` being
  > unconditional).
  >
  > **The half that would have been found late (R5):** `GET_HEAD` is ungated by sender,
  > so the capability needs only the endpoint — but it also lets `attestd` *append*, and
  > `ATTESTD` was in `measuredd`'s source mapping. Shown, not argued, with a scratch probe
  > (reverted): **with the mapping present `attestd`'s `APPEND_EVENT` was accepted and
  > recorded `source=11` (Attestd), a fifth chain event; with it removed both appends are
  > `PermissionDenied` and the chain keeps its four events.** `ATTESTD` is out of the
  > mapping and named in `the_services_that_must_be_refused_are`; the capability and the
  > removal landed in one change.
  >
  > **Evidence.** The `measurement` tier now asserts what the record claims, read out of the
  > record `attestd` signs (nothing outside the service could read it before): against the
  > unchanged record it read `verified_flags=7`, `head_seq=1`, chain digest `0x5555…`; after,
  > `verified_flags=0`, every unproduced digest `=0`, `head_seq=4 included=1..4` and a chain
  > digest **equal to the head the host derives independently** (not merely non-zero). The
  > attestation format is not in the ABI snapshot, so what noticed the version bump was the
  > golden (re-taken with a proof: the v3 stream with the six flag bytes removed and the
  > version rewound hashes to the v2 golden), the regenerated `v2.frozen`, and the crate's
  > own tests.
  >
  > **Not done, and why this is truthful rather than complete.** The kernel's own image is
  > unmeasured (the service-image digest is *not* put in `kernel_digest`); release, rootfs and
  > policy verification does not exist (**E-095**); snapshots are another subsystem. The
  > record **still carries other literal claims** this line did not touch: keyring epochs
  > `1/1/0`, boot slot `0` and id `1`, snapshot id `SN000001`, health target/status,
  > `rollback.last_advance_source = UpgradedConfirmation`, `trust_provider_counter_supported =
  > true`, `freshness.key_epoch = 1`. Whether those are in E-094's class is the architect's
  > ruling; they were reported, not widened into this line.
  >
  > **Scope of this closure (added in review, 2026-10-29).** It covers E-094's **enumerated**
  > fields — the three `*_verified` flags, the five digests and the measurement section — and
  > does **not** mean nothing in the record is now false. The same class left behind (a) the
  > **counter pair**, `trust_provider_counter_supported` (documented as "whether
  > `read_anti_rollback_counter()` succeeded", set `true` though nothing called it) and
  > `trust_provider_counter_value` (the genesis rollback minimum, not the provider's counter),
  > fixed in the fix-forward to this line (`attestd` now reads the provider's counter once per
  > record and reports whether the read succeeded and what it returned); and (b) the remaining
  > unqualified placeholders, now **E-101**. E-094 is not reopened: its enumerated defect is closed.

## E-096 — the measurement chain's `source` is declared by the caller, not attested, and three events per boot declare a service that had no part in them

- **Found 2026-10-24 by the architect**, scoping 0.39 — the milestone whose purpose is to
  let a consumer read the chain head — and asking what a reader of that head would be
  entitled to believe.
- **Claim:** `MeasurementSource` records "**which service produced** the measurement
  event" (`crates/formats/fjell-measure-format/src/event.rs`). A signed diagnostic bundle
  reports the chain head, so a consumer reads the chain as a provenance record.
- **Tree, observed 2026-10-24 at `ae635f4`:**
  - `measuredd`'s `APPEND_EVENT` arm decodes `kind`, **`source`** and `subject` from the
    caller's own word `w0` and appends them verbatim
    (`crates/services/fjell-measuredd/src/main.rs`).
  - **The kernel-attested sender is received and thrown away.** measuredd's receive
    helper returns it and the call site discards it, with the comment *"also returns the
    sender identity, **unused here**"* (`:50`–`:52`). The kernel attests sender identity
    in `a6` (`tid | image_id << 16`); measuredd has it and does not look.
  - **The three placeholder events declare a source that is false.** `fjell-init` appends
    them as `(kind, src, subj)` of `(2,2,2)`, `(3,2,3)`, `(4,2,4)` — `src = 2` is
    `MeasurementSource::Verifyd` — while `init` is the sender. `init` only *spawns*
    `verifyd` and registers its name; it never consults it about any of these. So the
    chain asserts, three times per boot, that **`verifyd` produced a verification result
    it had no part in**.
- **RFC-0.38-001 established the right principle on one path and left the other.** Its
  `APPEND_IMAGE_SET` arm fixes kind, source and subject inside `measuredd`, with the
  comment *"the classification is fixed here so a caller cannot relabel it"*. That is
  exactly the reasoning this entry asks for everywhere; `APPEND_EVENT` still trusts the
  caller.
- **Not a digest problem, which is why 0.38 did not touch it.** E-086 was about the
  *subject digest* being a literal and RFC-0.38-001 made one of the four real. This is
  about the *provenance* of every event, which no line has addressed. A chain can record
  a true digest under a false source, and after 0.38 it does.
- **Also noted, and a dependency for E-095:** `APPEND_EVENT` reconstructs the subject
  digest from `w1`/`w2` only — **16 of 32 bytes**, with the rest left zero. That is
  E-085's defect on the append side rather than the reply side. It is harmless while the
  three events are placeholders and becomes load-bearing the moment they are real, so
  whichever line closes E-095 must widen this path as well.
- **Why ACCEPTED and not OPEN.** Nothing reads the chain head yet: `DIAGNOSTICSD` slot 4
  is uninstalled and `measurement_head_available` reads `false`, so no consumer receives
  the false provenance. Nothing fails open and no authority is granted from it. This is
  the same ground on which E-086 was ACCEPTED while nothing read the chain. **It stops
  being ACCEPTED the moment a consumer can read the head**, which is precisely what 0.39
  is for — so this entry is 0.39's reason to exist rather than a thing 0.39 may defer.
- **Status:** **ACCEPTED**, scheduled to **RFC-0.39-001** on 2026-10-24 by the owner’s
  authorisation of the 0.39 scope. What closing
  it needs: `measuredd` derives `source` from the attested sender it already receives and
  stops accepting a declared one, so a service that wants to be the recorded source must
  append its own event — which is also the end state E-095 needs, where `verifyd` appends
  when `verifyd` verifies. Recorded in `docs/src/releasing/v1-limitations.md` row 15.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-0.39-001**.

  > **Closed by RFC-0.39-001, 2026-10-27.** `measuredd` no longer reads `source` from the
  > request. It derives the source from the kernel-attested image id of the sender
  > (`fjell_measure_format::source_for_sender`) and the byte that used to carry it is
  > reserved: a non-zero value is refused with `InvalidSource` (0x02), not ignored. An
  > appender with no source is refused with `PermissionDenied` (0x06) — there is no
  > default arm, so the next service added cannot inherit a false source. These are the
  > first real error codes on a path that had only ever replied `Internal`. The three
  > placeholder events are now `source: Init` (new value `0x0D`), which is true: `init`
  > produced the literal. `MeasurementSource` is defined as *who produced the measured
  > fact*, which is why the image-set event stays `Kernel` — and why
  > `APPEND_IMAGE_SET` is now gated on the attested sender being `init`, since without
  > that `source: Kernel` would be a label any holder of the capability could obtain.
  > Found and fixed in the same line: `decode_kind` / `decode_subject` recorded an
  > unrecognised byte as `BootEvidenceImported` / `BootEvidence`, the chain's most
  > load-bearing claim; both now refuse (`InvalidKind` 0x09, `InvalidSubject` 0x0A).
  > Evidence: a host test over all 65 536 image ids, and the `measurement` tier reading
  > each stored event back (`source=13` for events 2–4, run against the unfixed tree
  > first, where it read `source=2`). With a scratch capability, reverted: a non-`init`
  > appender, a declared source, an unknown kind and an image-set append from a
  > non-`init` task were all **accepted** before and are all refused after.
  >
  > **Not done, and why.** Chains recorded before this line asserted `Verifyd` for three
  > events per boot; that source was never attested, it was a literal `init` sent. The
  > `APPEND_EVENT` 16-of-32-byte digest is E-095's and is carried there. The three events
  > are still placeholders (E-095), kind and subject are still caller-chosen within the
  > valid set, and nothing yet publishes the head (`measurement_head_available` is
  > `false`; RFC-0.39-002).

## E-097 — the `semantic` tier fails intermittently: a live service's text page reads as 46 NUL bytes

- **Found 2026-10-27 by the implementer of RFC-0.39-001**, whose first full `test-all` run
  went red on a tier that line does not touch, and who investigated it rather than
  re-running until green. **Reproduced independently by the architect the same day**, at
  that line's tip: **5 of 10 runs failed** (runs 2–6 failed, 7–10 passed).
  > **Correction, same day, by the architect against himself.** This first read "notably
  > clustered … what carries across runs is unidentified and is itself a lead". That was an
  > over-reading. A run of five or more identical outcomes occurs in **10.9%** of ten fair
  > trials — a one-in-nine coincidence, and the fair test here, because the failure count was
  > not fixed in advance. (Conditional on exactly five failures the arrangement is rarer, 2.4%,
  > but conditioning on a number observed after the fact is not evidence.) **The clustering is
  > not a lead on this sample and must not be allowed to direct the investigation toward
  > cross-run state.** A larger sample could change that, which is why the line that takes this
  > entry is required to measure a rate before it theorises about one.
- **Signature, observed directly:** `clean-console check FAILED — control character '\0' at
  byte offset 7210`, and the serial log contains exactly one NUL run, of **46** bytes,
  while the string `upgraded: update index fetch returned no index` — **46 characters** —
  is absent. `upgraded`'s own text, at offset 4290 of its text page, read back as zeros.
  Strings earlier on the same page print correctly. A second shape
  (`TEST:M7:FAIL (init did not exit cleanly)` with `M6: block I/O error`) was seen once by
  the implementer.
- **It is placement-sensitive, not content-sensitive.** The implementer established the
  failure is **bimodal in `upgraded`'s physical address** — at `0x80451000` it passes, at
  `0x80481000` it fails — so it correlates with spawn order and frame allocation rather
  than with any source change. `upgraded.bin` is byte-identical across every run.
- **RFC-0.39-001 is not the cause, and the architect verified the keystone rather than
  taking it:** `upgraded` is untouched by that line, `fjell-upgraded.bin` is
  **byte-identical** from its base commit to its tip, and **no kernel source was touched
  at all** (`git diff --quiet aeb07db..HEAD -- crates/fjell-kernel/src/` is clean). The
  corrupted text belongs to a binary that line never changed, running under a kernel it
  never changed. Its only channel to the outcome is **physical placement** — it moved
  `init` by −32 bytes and `measuredd` by +589 — which is exactly what the bimodality says
  the failure depends on. The implementer's own elimination experiments agree: base
  `measuredd` in their tree still failed, and base `init` too (6 of 8).
- **The rate depends on the working directory, which nobody can explain.** Same source,
  byte-identical kernel ELF and prebuilts, identical QEMU command line, identical disk
  image: roughly 1 in 10 at the base commit in the main tree, 25–87% for the line's
  variants there, and **about 0 in 40 in a scratch worktree** for the base and two
  variants. The implementer reported this instead of using the clean worktree result to
  claim innocence, which is the right handling of a result one cannot explain.
- **Ruled out, each by experiment** (implementer, 8-run blocks unless stated): the line's
  new console prints; the new `fjell-measure-format → fjell-abi` dependency edge; binary
  size as such; `measuredd`'s new logic; `init`'s change; a path leaking into the kernel;
  the disk image; the host tool; and DMA-zeroed frames overlapping `upgraded`'s text pages
  — a scratch kernel instrument printed every DMA zero PA against every text PA over ten
  runs and **they never overlapped**.
- **Strongest lead, and explicitly not a cause:** **E-098**, the `revoke_by_pa` workaround
  whose own comment describes an unisolated root cause *"clobbering the task's text/rodata
  PTEs"* — the same symptom class — and which discards the result of freeing the frame. The
  non-overlap instrumentation above argues against that specific path. **No causal link is
  established, and this entry does not claim one.**
- **Why OPEN.** A tier in the release suite fails intermittently, which means the suite
  will be re-run until green and a release will ship on a green run while the condition
  persists — the shape this project's own standard rejects in the words *a gate that
  cannot run is not a passing gate*. And the underlying symptom is memory belonging to a
  live task reading as zeros, whose extent is unknown: today it costs a log line, and
  nothing establishes that it is confined to one. **This blocks a cut.** That is the
  correct outcome: 0.39 must not be released with its own suite intermittently red and the
  cause unknown.
- **Status:** **OPEN**, scheduled to **RFC-0.39-003** on 2026-10-27; the owner held 0.39
  for it. What closing it needs is a cause, not a quieter
  tier. Raising a timeout, retrying the tier, or relaxing `clean-console` would convert a
  visible intermittent failure into an invisible one and is explicitly refused here. The
  owner decides whether it takes its own line before 0.39 cuts, or whether 0.39 is held.
- **The second shape's "not reproduced" inference is superseded — 2026-10-31.** The closure note
  below says the `TEST:M7:FAIL (init did not exit cleanly)` / `M6: block I/O error` shape "was not
  reproduced after the first, so that is an inference, not a result". It has now been seen again,
  **after this entry's cause was fixed and while its boot invariant did not fire**, in a tier other
  than `semantic`. It is filed as **E-104** rather than reopening this entry, whose own cause is
  established and fixed. This note exists so the two can be found from each other.
- **Resolution:** ~~**OPEN**~~ → **CLOSED** by **RFC-0.39-003**, with the cause found.

  > **Closed by RFC-0.39-003, 2026-10-28.** **The cause: the kernel's own stack overlapped
  > frames the allocator hands to tasks.** `link.ld` puts a 4 MiB stack in BSS
  > (`__stack_bottom`..`__stack_top`); trap entry resets `sp` to `__stack_top` on every trap,
  > so the kernel's frames always sit just under it. `kmain` reserved `[RAM_BASE,
  > __bss_end)` and a 2 MiB "boot allocator" window starting at `__bss_end` — which is where
  > the stack starts, so that window covered the stack's **lower** half by coincidence and
  > nothing covered the **upper** 2 MiB. Those frames were free, and the allocator gave
  > them to tasks. Whichever task's text, stack or page-table frame landed in the
  > top ~16 KiB had the kernel stack written through it. Which task that was depended on
  > allocation order, hence the "placement" correlation and the bimodal `0x80451000` /
  > `0x80481000`.
  >
  > **How it was established**, not argued: (1) a physical check at `upgraded`'s exit
  > compared its two text frames with the embedded image — **0 bytes differ in passing runs
  > and ~1 KB differ in failing runs**, the debris being pointers into kernel statics and
  > into the same frames, i.e. a stack; (2) the frames (`0x80481000..0x80484000`) lie under
  > `__stack_top` (`0x80485000` in that build) and above the end of the boot window
  > (`0x80285000`); (3) a new boot invariant, run on the old reservation layout, **stops
  > the boot** naming `frame 0x802b5000 is free but lies inside the kernel image or stack`.
  >
  > **The two unexplained facts are explained.** *The working-directory dependence* was the
  > filesystem under the disk image: the main tree is on btrfs over LUKS, the worktree on
  > tmpfs. Slow or variable host disk I/O changes when the guest's tasks run and therefore
  > the allocation order. With a low-bandwidth fsync storm on btrfs, **19 of 20** runs
  > failed with the disk on btrfs and **0 of 20** with it on tmpfs, run alternately in one
  > tree. *The clustering* was real at 40 runs (6 outcome changes against ~19 expected) —
  > the earlier retraction was right that it is not cross-run state (the harness recreates
  > a zero-filled disk every run) but wrong to call it a coincidence on a larger sample:
  > host storage latency varies slowly, so failures come in stretches.
  >
  > **The fix and its measure.** The whole stack is reserved (`KernelStack`), the boot
  > window starts after it, and `kmain` checks `first_free_in(RAM_BASE, __stack_top)` and
  > panics if any frame is free. Under the same storm, disk on btrfs: **0 of 40** in the main
  > tree and **0 of 40** in a scratch worktree (byte-identical kernel, storm mean fsync
  > latency 7–10 ms against 3.5 ms in the failing baseline); tmpfs control 0 of 40. R1's
  > nominal rate (23 of 40, then 18 of 40 interleaved, main tree) is not a usable baseline
  > any more — it varied with host disk load, 0 of 40 in a quiet hour — and the storm is.
  >
  > **What this closes and what it does not.** The 46-NUL symptom, which was reproduced and
  > measured. The second shape seen once (`TEST:M7:FAIL`, `M6: block I/O error`) is
  > **plausibly** the same cause — a kernel stack written through a page-table or text
  > frame would produce it — but it was not reproduced after the first, so that is an
  > inference, not a result. This does not close **E-098** (see its note), and it does not
  > establish that no *other* frame is wrongly free: the invariant checks the kernel image
  > and stack only. **Not demonstrated here, but it follows from the mechanism:** any task
  > whose `R|W|U` stack page landed under `__stack_top` could read the kernel's stack
  > residue (pointers into kernel statics) from its own stack page, in every release that
  > shipped the overlap. The kernel overwrites that region on the next trap before reading
  > it, so no corruption of the kernel's own state is evident; the disclosure is the part
  > to weigh, and nobody measured whether any shipped boot placed a task's stack there.

## E-098 — `revoke_by_pa` skips the user unmap over an unisolated page-table corruption, calls the stale mapping harmless on a ground that is the damage mechanism, and discards the frame free's result

- **Found 2026-10-27**: named as a lead by the implementer of RFC-0.39-001 while
  investigating **E-097**, and **verified in the tree by the architect**, who is filing it
  on its own merits rather than as that entry's explanation.
- **Tree, observed 2026-10-27 at `2283250`**, `crates/fjell-kernel/src/main.rs`
  `revoke_by_pa` (from `:259`). Its own comment reads:

  > User VA unmap deferred to v0.3 (RFC-v0.7.4-001 clause 1). The unmap path caused
  > page-table corruption in v0.8.x smoke tests: `revoke_by_pa` was called with a stale or
  > wrong `user_va`, clobbering the task's text/rodata PTEs. **Until the root cause is
  > isolated** the safest fix is to skip the unmap and just zeroize + free the frame. **The
  > stale PTE is harmless because the frame is zeroed before reuse.**

  Three defects, in rising order:
  1. **An admitted, never-isolated root cause**, disclosed in a comment and tracked by no
     register entry until this one. Its stated symptom — *clobbering the task's
     text/rodata PTEs* — is the symptom class E-097 exhibits.
  2. **The justification is backwards.** A frame zeroed *while a live task still maps it*
     is not made safe by the zeroing; the zeroing is what destroys that task's view of the
     page. "Harmless because the frame is zeroed before reuse" is a safety claim about the
     *next* owner that says nothing about the *current* one, and the function deliberately
     leaves the current owner's PTE in place.
  3. **The free's result is discarded** — `let _ = (*fa).free_frame(frame);`. A refused or
     failed free is invisible, so the allocator's state can diverge from reality with
     nothing reporting it. That is the fail-open-on-a-discarded-error shape this register
     already tracks as the **E-014** family, in the allocator.
- **The deferral is 35 milestones stale.** "Deferred to v0.3" was written when v0.3 was
  ahead; the project released **0.38.0** on 2026-10-24.
- **Why OPEN.** The discarded free fails open: an error that would say "this frame was not
  yours to free" is dropped, and a frame returned twice or wrongly is how a live mapping
  comes to be handed out. The comment's safety claim is live drift between a stated
  justification and what the code does. Nothing here is a deliberate, documented v1.0
  limitation — the comment says the opposite, that the cause is unknown and the fix
  pending.
- **This entry does not claim to explain E-097.** The implementer's instrumentation found
  DMA-zeroed PAs never overlapping `upgraded`'s text PAs across ten runs, which argues
  against this specific path. Both entries are filed separately for that reason, and the
  relationship between them is a lead, not a finding.
- **Status:** **OPEN**, scheduled to **RFC-0.39-003** on 2026-10-27. What closing it needs: the free's result checked
  rather than discarded; a decision about the stale PTE that does not rest on the backwards
  claim; and either the isolation of the v0.8.x root cause or an honest statement that it
  is unknown, in the register rather than in a comment. **Kernel memory management, and not
  a line to fold into a measurement milestone.**
- **Resolution:** ~~**OPEN**~~ → **CLOSED** by **RFC-0.39-003**.

  > **Closed by RFC-0.39-003.** All three defects were fixed: the discarded result of the
  > frame free, the claim that the stale PTE was "harmless because the frame is zeroed
  > before reuse", and the page-table corruption the comment said was never isolated. **The
  > residue was split rather than carried in this entry** — the stale `R/W/U` mapping that
  > survived the fix became **E-099**, found by the E-090/E-091 test. This bullet records in
  > the body what the Summary table and that split already recorded.

  > **Partly addressed by RFC-0.39-003, 2026-10-28 — still OPEN, narrowed.**
  > *Done:* (1) the free's result is checked — four release sites (`revoke_by_id`,
  > `revoke_by_pa`, `release_task`, and `sys_dma_alloc`'s rollback) now go through one
  > helper that checks the allocator records the frame as held by the releasing task
  > **before** zeroing it, then zeroes and frees and reports a refused free. On any failure
  > the frame is neither zeroed nor freed: it stays allocated (one 4 KiB frame leaked) and
  > the console says why. The old order zeroed first, so a frame already given to someone
  > else would have been destroyed and the free then failed silently. (2) the comments that
  > called the stale mapping "harmless … because the frame is zeroed" and claimed a "1.
  > Unmap user PTE" step that never ran are corrected. (3) "deferred to v0.3" is withdrawn.
  > *Evidence on the lead:* **the evidence does not support E-098 as E-097's cause.**
  > E-097's cause is the kernel-stack overlap above, which involves no DMA frame. It does
  > leave a candidate for the v0.8.x "page-table corruption … clobbering the task's
  > text/rodata PTEs" that motivated the skipped unmap: the same overlap overwrites page-
  > table and text frames. **That is untested** — nobody has re-enabled the unmap on the
  > fixed layout — and this note says so rather than the code comment.
  > *Still open, and not a cosmetic leftover:* `revoke_by_pa` (and the `sys_dma_alloc`
  > rollback) free a frame whose `R|W|U` mapping stays in the caller's page table. If the
  > allocator hands the frame to another task, the first task can read and write that
  > task's memory. Zeroing does not prevent it. Closing it is a design change to the unmap
  > path — RFC-0.39-003's non-goal — and the decision is the architect's: re-enable the
  > unmap against the fixed layout, or record it as an accepted limitation with its
  > hazard stated.

## E-099 — a revoked DMA frame returns to the allocator with the caller's `R|W|U` mapping intact, so a DMA-capable service can read and write another task's memory

- **Split from E-098 on 2026-10-28**, at that entry's closure, on the implementer's own
  recommendation and by the **E-090 → E-091** test: a residual with a different defect and
  a different remedy becomes its own entry rather than keeping a closed one open. The
  implementer narrowed E-098 to this and deliberately did not file it, because the stale
  mapping was that line's stated non-goal. **Verified by the architect in the tree.**
- **Mechanism, each step read:**
  1. `sys_dma_alloc` maps the frame into the **caller's** page table at
     `VmPerms::R | VmPerms::W | VmPerms::U` (`crates/fjell-kernel/src/trap/syscall.rs`).
  2. `sys_dma_revoke(cap, device_pa)` → `revoke_by_pa` → `free_dma_frame`: the frame is
     zeroed and `fa.free_frame(frame)` returns it to the **general pool**
     (`mm/frame_alloc.rs:154`). **The user-VA unmap is deliberately skipped** and has been
     since v0.8.x; the caller's PTE stays valid.
  3. The allocator hands that frame to any task — `UserText`, `UserStack`,
     `KernelPageTable`.
  4. The first task **still maps it `R|W|U`** and can read and write whatever now lives
     there.
- **Zeroing does not mitigate it.** The frame is cleared at revoke time, which says nothing
  about the contents a *later* owner writes into it. This is the same confusion E-098's
  "harmless because the frame is zeroed before reuse" made, now isolated to the part that
  the fixes did not address.
- **Reachable through the documented API, by three services.** `DmaRegion` with
  `CapRights::ALL_NON_META` is granted to **`STORAGED`**, **`DRIVER_VIRTIO_BLK`** and
  **`NEG_TEST`** (`task/spawn.rs:528`–`:556`). A holder needs no trickery: allocate, revoke,
  keep reading. That `NEG_TEST` is one of them means a tier can demonstrate it.
- **The rollback path too.** `sys_dma_alloc`'s own failure path frees the frame it just
  mapped; RFC-0.39-003 added the comment that names it — *"'unmap'; it never did: the frame
  was mapped into the caller's page table above and stays mapped `R|W|U` after it is
  freed."*
- **Why OPEN, and why this is the register's most serious entry.** It **fails open**, it is
  **live**, it is reachable by an ordinary capability holder, and the capability it yields is
  **read and write access to another task's memory** — which is the boundary the whole
  capability architecture exists to enforce. Every other OPEN entry this project has had was
  a gate or a claim; this is the thing the gates are for.
- **Pre-existing, and not RFC-0.39-003's doing.** The unmap has been skipped since v0.8.x.
  That line fixed E-098's three verified defects, documented this residual in the code, and
  stopped at its non-goal — correctly.
- **The architect's recommendation, as a hypothesis and not a conclusion.** The v0.8.x
  reason for skipping the unmap was *"page-table corruption … clobbering the task's
  text/rodata PTEs"*. **That is E-097's symptom exactly**, and E-097 was the kernel stack
  overwriting task frames, now fixed and verified. So the unmap may have been innocent all
  along and the corruption it was blamed for may have been E-097. **Re-enabling the unmap
  against the fixed layout is therefore the first thing to test** — the implementer reached
  the same reading and marked it untested, which is how it should stay until someone runs it.
- **Status:** **OPEN**, scheduled to **RFC-0.39-004** on 2026-10-28; 0.39's last line.
  **This blocks a cut, and should.** What closing it
  needs: the user-VA unmap performed on revoke and on the alloc rollback, against the
  post-E-097 layout, with a tier that demonstrates a revoked frame is no longer reachable
  from the revoking task — `NEG_TEST` already holds the capability to prove it. Filing an
  ACCEPTED limitation instead would be recording that one service may read another's memory,
  which this project's own standard does not permit.
- **Resolution:** ~~**OPEN**~~ → **CLOSED** by **RFC-0.39-004**.

  > **Closed by RFC-0.39-004, 2026-10-28.** After `sys_dma_revoke` returns `Ok` the revoking
  > task **has no mapping of the frame**. `revoke_by_pa` (and `revoke_by_id`, unused, and
  > `sys_dma_alloc`'s table-full rollback) now run one sequence: **read** the owner's PTE and
  > require it to be the frame the region records; **unmap** and require the frame removed to
  > equal it again; flush the TLB; **only then** zero the frame and read it back as zero; **only
  > then** free it. The PTE is read *before* it is cleared because `unmap_page` clears it before it
  > returns the frame: checking only its result would already have clobbered a wrong PTE, which
  > is the failure v0.8.x blamed the unmap for. If the unmap cannot be verified, **nothing is
  > zeroed or freed**, the region stays Active, the task keeps what is its own, and the syscall
  > returns `InternalError`. A region of other than one page is refused (the entry records only
  > the first frame, so the rest could not be verified; `DMA-003` allows one page).
  > `sys_dma_alloc` now checks `map_page`'s result (the E-014 family, in the same function): a
  > failed map refuses the allocation instead of reporting success with no mapping.
  >
  > **Evidence.** `dma.toml`'s new scenario revokes a region and reads through the revoked
  > address; the assertion is the kernel's `LoadPageFault` line, **not** the data, because the
  > revoke zeroes the frame and a surviving mapping would return innocent-looking zeros. Against
  > the unfixed kernel the read **succeeded** (`NEG:HARNESS:UNEXPECTED_OK`, no fault line); against
  > the fixed one it faults with `stval` equal to the address `neg-test` printed beforehand.
  > `semantic` was run 10 times under the fsync storm that reproduced E-097 and 10 times plain, and
  > `dma` 10 times: **30 of 30 pass, no NUL byte, no kernel refusal line.**
  >
  > **The v0.8.x question, as far as this sample answers it.** The frame-identity check **never
  > fired** — in those 30 runs or in `test-all`. That is what the explanation "the corruption was
  > E-097 and the unmap was innocent" predicts; the other explanation ("it was called with a wrong
  > VA") predicts at least one firing. It supports the first, it does not prove it, and the check
  > stays because it is correct under both.
  >
  > **A consequence the RFC did not name.** `dma_zeroize` read the frame back through the revoked
  > address and expected zeros — it depended on the hole. It cannot any longer, so the zeroing is now
  > verified where it can be observed: `free_dma_frame` reads the frame back after zeroing, and
  > `NEG:DMA:ZEROIZE_ON_EXIT` is emitted when `sys_dma_revoke` returns `Ok`, which now means all of
  > the above. The kernel's refusal lines are named in the harness's forbidden set, so one appearing
  > fails any tier.
  >
  > **Not done, and why.** `release_task` still does not unmap — an exiting task is never scheduled
  > again — and that argument was re-checked: `free_dma_frame` is the only caller of `free_frame`, so no
  > other path frees a frame at all. Intermediate page-table pages are not freed by `unmap_page` (unchanged;
  > E-093's territory). Reclaiming task memory in general is E-093. The hazard was live from v0.8.x
  > through 0.38.0.

## E-100 — the frame allocator's unit tests exist and **no gate runs them**

- **Found 2026-10-28 by the implementer of RFC-0.39-003**, who needed them while fixing
  E-097, discovered nothing runs them, ran them in a scratch harness (5 pass, plus two new
  ones) and reported it rather than leaving it.
- **Tree:** the tests are `#[cfg(test)]` inside `fjell-kernel`, which is a `no_std` binary
  that cannot be host-built, so `cargo test` never reaches them and no `test-all` tier or
  release gate executes them. They are source that has never run in CI or in a cut.
- **Why it matters here specifically.** E-097 was a frame-allocator reservation defect that
  cost 35 milestones of intermittent corruption. The code with the weakest automated
  coverage in the tree turned out to be the code that held that defect, and the tests that
  would speak to it have never executed.
- **The family.** This project's standard is *a gate that cannot run is not a passing
  gate*; tests that no gate runs are the same shape one level down — coverage that exists
  as source and never as evidence. Related: **E-027**'s never-built gate and the instrument
  audit's `UNAUDITED` row.
- **Why ACCEPTED and not OPEN.** Nothing fails open and no claim is currently false — the
  tests pass when run by hand. It is a gap in the gate set, not a live defect. **No document
  may count these as coverage** while this entry stands; if one does, that is a separate
  claim-versus-reality defect and should be filed as one.
- **Status:** **ACCEPTED**, `unscheduled`. What closing it needs: a host-buildable crate the
  allocator's logic can live in or be exercised from, and a gate that runs it. Recorded in
  `docs/src/releasing/v1-limitations.md` row 16 **as the table stood in 2026-10 before this
  closure; that row was removed when E-100 closed, and row 16 is now E-103.**
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-0.40-003**.

  > **Closed by RFC-0.40-003, 2026-10-29.** `mm/frame_alloc.rs`, `mm/address.rs` and
  > `mm/error.rs` (415 lines, **zero** `crate::` references — checked by command, not taken from
  > the RFC) moved to a new `no_std` crate, `fjell-frame-alloc`, with `forbid(unsafe_code)`
  > (the three files contain none, so the unsafe audit's figure did not move: 284). The kernel
  > re-exports them as `mm::{address, error, frame_alloc}`, so every other kernel file is
  > unchanged. **No gate needed wiring:** `cargo test --workspace --lib` — the host-lib tier —
  > picked the crate up as a workspace member. That tier's count went from **742 passed across 54
  > lib test binaries to 753 across 55** (+11: the six existing tests, which had only ever been
  > run in a scratch harness, plus five new) with 1 `#[ignore]`d. All 33 prebuilts are
  > byte-identical, as a pure re-home must leave them.
  >
  > **The deliverable was not "the tests now run" but "would they have caught E-097".** Five
  > tests assert the property RFC-0.39-003's boot invariant enforces — a reserved range contains
  > no free frame — on E-097's own layout in miniature (image, a 32-frame stack, and a
  > 16-frame "boot window" that begins where the stack does). One *builds the defect* and
  > asserts the invariant sees it (`first_free_in` finds the stack's 17th frame, which
  > `alloc_frame` then hands out); one asserts the fixed layout leaves nothing free; ranges
  > reserved across two calls in either order; a range reserved after allocation began. Run
  > against a deliberately half-reserved stack, the whole-stack test **fails** (`Some(0x18000)`
  > against `None`); the scratch edit was reverted and the revert proved.
  >
  > **What the new tests found — filed here as a finding, not fixed, as the RFC directs.**
  > `FrameAllocator::reserve_range` stops at the first frame already in use and returns
  > `AlreadyReserved`, but frames it had not reached **stay free**: reserving `[2,6)` after
  > `[0,4)` returns `Err` and leaves frames 4–5 allocatable. That is E-097's shape one level
  > down. Its doc comment also says it "does not fail if a frame is already reserved with the
  > same owner"; the code fails on any used frame and the allocator may not even carry an
  > owner map. **No kernel caller overlaps today** (every reservation in `kmain` was read), so
  > nothing is wrong yet. The property is written as an `#[ignore]`d test that fails when run
  > on purpose, so it exists and is not passing; whether to fix the allocator (reserve atomically
  > or not at all) or its comment is the architect's ruling.

## E-101 — the attestation record still carries unqualified placeholders that read as state: keyring epochs, a snapshot id, a health status, a last-advance source, a freshness key epoch

- **Found 2026-10-29 in review of RFC-0.40-001**, from the implementer's list of the literals
  that line left in the signed record, ruled by class by the architect (0.40-001 review
  record §5). Filed because RFC-0.40-001's field table enumerated three flags and five digests
  and the implementation followed the enumeration; the same class has members that table did
  not list.
- **Claim:** `attestd` signs a record that describes this node. Its fields are meant to read as
  that node's state.
- **Tree, observed at `2220740`:** `AttestationRecordV2::local` sets, from constants, keyring
  anchor epochs `1`/`1`/`0`, `snapshot_id = "SN000001"` with `reason 0`, `health.status`,
  `rollback.last_advance_source = UpgradedConfirmation` and `freshness.key_epoch = 1`.
- **Why it matters, and why it is not E-094.** None of them asserts that an operation
  *succeeded* — E-094's shape — but `"SN000001"` reads as a snapshot identifier and an epoch
  reads as a keyring state, and nothing computes either. They want the treatment the digests
  got (zero or absent beside an availability disclosure). The natural time is when **E-095**
  makes verification real and the whole record is re-read.
- **A property, not a field name: the encoder zeroes every flag-and-value pair.** Every
  flag-and-value pair in the record is written zero by the **encoder** when its flag is `false`,
  not merely by the factory that happens to build it. Today the five digests and the measurement
  section are (`v2.rs`'s `zeroed` closure in `write_canonical`, and `measurement_written()`); the
  `trust_provider_counter_*` pair is not — `write_canonical` writes the caller's value
  unconditionally and only `AttestationRecordV2::local` zeroes it (maps `None` to `0`).
  `RollbackClaims` is `pub` with `pub` fields, so `local()` is the only honest path, not the only
  path; `bundle-v1.frozen` gives the reason the pattern exists (zeroed "in the encoder itself
  whenever unavailable rather than trusting the caller's raw value"). Closing this is **not** a
  `SCHEMA_VERSION` bump: no byte of any record the tree can construct moves (every construction
  sets the flag `true`), and the precedent for regenerating `v2.frozen` without a bump is its own
  2026-09-24 note (RFC-0.33-003 D3, "Corrected toward the encoder; no byte moved"). It is right,
  cheap and scheduled with the rest of this entry rather than done at the 0.40.0 cut, because it
  recompiles the format crate into `attestd.bin` and moves a prebuilt and the repro baseline for
  no change in any record this tree produces.
- **Not in this entry.** The counter pair (`trust_provider_counter_supported`/`_value`), which
  asserted a call that was never made and carried the genesis rollback minimum as the
  provider's counter: it is fixed in the fix-forward to RFC-0.40-001, not scheduled. And
  `boot.selected_slot`, `boot_id` and `health.target`, which are true of this deployment (one
  slot, one boot, one target).
- **Status:** **CLOSED** 2026-10-31 by **RFC-0.41-003**. R2 moved the one flag-and-value pair
  that only `local()` zeroed into the encoder; R1 gave each of the five remaining placeholder
  claims its own availability byte, written zero by the encoder, at `SCHEMA_VERSION` **3 -> 4**.
  The architect's R4 premise — that no byte of a constructible record moves — was true of R2 and
  **false of R1**; the implementer measured it (12 bytes) and escalated rather than proceeding,
  and the bump was ruled. The 3 -> 4 move is proved the way 2 -> 3 was: strip the five flags,
  rewind the version word, recover the v3 golden exactly — and the architect verified the proof
  refuses a layout change by moving a flag and watching it fail at the named offset.
  `v1-limitations.md` row 13 and `docs/src/releasing/v1-readiness.md` line 48 were rewritten in
  the same commit as this closure, because a closed id beside a live status word is what
  `closed-erratum-prose` rejects. One item remains open against the RFC, not against this
  entry: `snapshot.id_available` governs the snapshot reason as well as the id and names only
  the id, and is to be renamed for the claim before the cut.
- *Until 2026-10-31 this read:* **ACCEPTED**, `0.41`. Recorded in `docs/src/releasing/v1-limitations.md` row 13.
- **Progress — RFC-0.41-003 (2026-10-31): the encoder-zeroing property is done; the placeholders are not.**
  `write_canonical` now writes `trust_provider_counter_value` as 0 whenever
  `trust_provider_counter_supported` is 0, so the property holds for a record built by field assignment as
  well as by `local()`; a test builds exactly that record, was seen failing against the old encoder, and
  `SCHEMA_VERSION` stayed 3 with the golden unchanged. **R1 — an availability disclosure beside each
  placeholder — is not done, because it moves bytes** (a new byte per claim, and the placeholders written as
  zero): the RFC's premise that no constructible record moves a byte is true of the counter pair only. It is
  escalated, with the measurement, in that line's review request. The entry stays ACCEPTED.
- **Progress — RFC-0.41-003 R1 (2026-10-31): the placeholders are disclosed; every defect this entry
  names is fixed.** `SCHEMA_VERSION` 3 → 4. Five availability bytes are written, each immediately before
  the claim it qualifies — the three keyring anchor epochs (one flag), the snapshot id with its reason
  (one), `health.status`, `rollback.last_advance_source` and `freshness.key_epoch` (one each) — and the
  claim is written as zero when its flag is 0, by the encoder. `AttestationRecordV2::local` sets all five
  flags `false`, and `attestd` prints them (`attestd: record availability keyring_epochs=0 …`). The golden
  moved `241d4c91…b9` → `adefb58c…ab69`; the move is proved, not assumed — removing the five bytes and
  rewinding the version word recovers the v3 golden exactly. Ready to close at the architect's word, with
  `docs/src/releasing/v1-limitations.md` row 13 and `docs/src/releasing/v1-readiness.md` line 48, which
  still describe these placeholders as unqualified, rewritten in the same commit.

## E-102 — `auditd` drains the kernel ring once at start-up and then only on a message nothing sends, so the audit trail stops at boot

- **Found 2026-10-29 by the implementer of RFC-0.40-002**, who could not assert a revocation's
  decoded name through `auditd` and said why; **verified independently by the architect** (0.40-002
  review record §3). RFC-0.28-001 and RFC-0.33-001 had each recorded the trigger as "never
  fixed", E-068 retracted past it, and RFC-0.40-002 routed around it: three lines have now
  worked around the same gap.
- **Tree:** `fjell-auditd`'s `main` calls `drain_once` once, then `loop { sys_ipc_recv(0);
  drain_once() }`, so every drain after boot needs a message on its receive object. `AUDITD` is
  not in `spawn.rs`'s dedicated-endpoint table, so it receives on the shared default object 0, and
  **nothing sends to object 0**: the one declared capability that could have carried a trigger
  (`diagnosticsd`'s `CAP_AUDITD_EP`, slot 3) was deleted when E-068 closed by retraction. The
  comment above that loop ("Other services (or init) send a message to endpoint 0 to trigger a
  drain") describes a sender that does not exist.
- **Claim versus tree.** The kernel records the trail and the published decoder names it; the
  one consumer that renders it cannot see anything after boot. **A lease revocation that happens
  after boot is never printed by `auditd`** — its whole output in a normal boot is the early-boot
  records. The property RFC-0.40-002 delivered is true of the ring and the decoder and is asserted
  inside `neg-test`; it is not true of anything an operator reading `auditd`'s console sees.
- **A latent hazard, same entry.** *(Corrected 2026-10-29, here and in the **Tree** bullet above, by an
  enumeration of every `sys_ipc_send`/`sys_ipc_call`/`sys_ipc_call_words` site in
  `crates/services/` and every `EP_SLOT`, resolved against `spawn.rs`'s `ep_obj` table: the first
  wording counted holders where it meant receivers, and said no service sends to its own slot 0.
  The enumeration is the reviewer's; the two receivers, the sample-service send and the ten
  `EP_SLOT = 0` services were re-checked against the source by the implementer, the per-category
  send counts were not.)* `crates/fjell-abi/src/service.rs` declares **35** `ImageId`s; `spawn.rs`'s `ep_obj`
  match has **15** dedicated arms and `_ => 0`, so **20 images hold slot 0 against object 0**, each
  installed `CapRights::ALL_NON_META` (`(1 << 26) - 1`), which includes SEND (`1 << 3`). But only a few
  tasks receive on object 0. *(**Corrected 2026-10-31 by the architect**, from RFC-0.41-002's R4
  survey — a scratch kernel log of every syscall presenting handle slot 0, with the calling image,
  over all 28 profile boots of a full `test-all`, plus a reading of each image. The figure below was
  wrong **in both directions** and the error is the reviewer's, in the entry that warns against it:
  it searched for `recv(0…)` and so missed **`fjell-configd`**, a real serving loop that binds the
  literal first — `let ep = 0u32;` (`src/main.rs:64`), `sys_ipc_recv(ep)` (`:79`) — and it counted
  **`fjell-netd`** as live when its receive is **dead code**: `run_event_loop` (`src/main.rs:169`) is
  never called, because `service_main` reaches `sys_exit(0)` (`:154`) first, as that file's own
  comments say and E-084 records. `neg-test` receives on **copies** of its slot 0, a third shape the
  enumeration had no category for. So the live set was `auditd` and `configd`; had RFC-0.41-002 been
  implemented as its R1 and R2 were written, `configd` and `neg-test` would still have been
  receiving on object 0 while the invariant read as established. A text match was the hypothesis;
  the survey was the instrument.)* The ten
  services whose `EP_SLOT` is `0` — attestd, measuredd, proxy-text, recoveryd, semantic-stream,
  storaged, verifyd, proxy-braille and the two presentation fakes — are all in the dedicated-object
  table, which is why the receiver set is so much smaller than the holder set. Those receivers are
  the race a message-based trigger for `auditd` would be built into. **Nothing sends
  to object 0 today, which is why this is latent**, and that now rests on an enumeration rather
  than one grep: 14 readiness sends to object 10, 3 `init` sends to named slots, `diagnosticsd`'s
  `send_tag` to slots 1–2, `fjell-sample-service` to its **own dedicated object 6**
  (`src/main.rs:241`, a send to its own slot 0 that is safe because slot 0 is wired to object 6,
  not 0 — the comment above it, RFC-0.28-003, says so), `neg-test` to named peer slots, and
  `bootctl` to its health slot. The day anything sends to object 0, `auditd` or `netd` may win the
  receive race and take a message meant for the other. RFC-0.28-001 fixed exactly this shape for
  `service-manager` by giving it object 10 and left the rest sharing 0. Whoever scopes this should
  settle the two together, because a message-based trigger for `auditd` would be built on the
  contested object. **For that fix to clean up:** the comment above that send in
  `fjell-sample-service` still names "auditd/bootctl's shared-object-0 receive loops"; `bootctl`
  has had `BOOTCTL_EP_OBJECT` since RFC-0.33-001 D8, so the pair today is auditd/netd. It is a
  comment in a service whose binary was not moved at the 0.40.0 cut.
- **The drop count is received and discarded — found 2026-10-30 by the architect while ruling on
  the direction.** The kernel counts lost records twice (`dropped_count` lifetime,
  `drops_since_advance` per drain), documents the per-drain figure at `trap/syscall.rs:687` and
  returns it in `a2` (`:797`). `fjell-auditd`'s `drain_once` binds it to `_`:
  `Ok((n_records, _n_dropped)) => {` (`src/main.rs:76`). So the one consumer that renders the trail
  throws the loss count away, and an operator sees a trail with silent holes. Not hypothetical: the
  volume below is what overflows the ring, and the ring drops the **newest** record. Scheduled with
  this entry.
- **The drain under-drains by construction — found 2026-10-30 by the architect, same reading.**
  `DRAIN_BUF_RECORDS` is **64** (`src/main.rs:24`); `AUDIT_RING_CAPACITY` is **256**
  (`audit/ring.rs:12`). One `drain_once` copies at most 64 of up to 256 pending records and then the
  loop blocks again, so *any* design that drains once per wake leaves up to 192 records behind —
  including a working message trigger. This is why the fix is "drain until the ring reports empty",
  independent of how the wake arrives. Scheduled with this entry.
- **Also open, a volume question.** While services start, `TaskSwitch` records refill the 256-slot
  ring faster than a 64-drain loop empties it (observed: 32 consecutive-sequence records per drain,
  kind 4). That made RFC-0.40-002's first tier flaky until it stopped needing the ring empty. Whether
  the trail should carry scheduling events at that rate is the same unbounded-volume question as a
  capability-denial event.
- **Direction — decided 2026-10-30.** The owner delegated the direction to the architect, with the
  standing design bar as the instrument; the architect ruled. **Drain on a kernel-side wake, not on
  a message and not on a timer:** a new `AuditWait` syscall parks `auditd` on the ring's own state,
  modelled on `IrqWait`; the ring's append path wakes it, carrying the same lost-wakeup guard the
  IRQ path implements (`trap/dispatch.rs:158`-`180`); `auditd` drains **until the ring reports
  empty**, then parks, and receives on **no endpoint at all**. A separate number rather than making
  `AuditDrain` block, because a syscall named `Drain` that parks the caller forever implies less
  than it does, and because `IrqBind`/`IrqAck`/`IrqWait` already establish the idiom. It is an ABI
  addition, so the surface moves off 498 by declaration rather than by `ci-abi-check` discovering it.
- **The architect's earlier recommendation is withdrawn.** It was *"a periodic drain rather than a
  wake"*. The tree refutes it: `BlockReason` has a `Sleep` variant that **nothing sets** — the only
  setters are `ReservedForIpc` (`cap/syscall.rs:924`) and `Irq` (`trap/syscall.rs:1261`), `Yield` is
  unset too — and there is no sleep syscall and no userspace timer facility. A periodic drain means
  inventing one, which is *more* permanent structure than one syscall following an existing pattern;
  and it is less correct, because it is stale by up to one period by construction and the ring
  overflows *between* ticks under the volume below. The recommendation assumed a timer path existed
  without checking whether the kernel could do it.
  **E-068 still does not decide this.** E-068 retracted a *query sub-protocol* with an unanswered
  capability question (who may read the audit log); this is a *trigger* for `auditd`'s own drain
  loop and needs no new authority over who may read anything. The two rhyme and are not the same.
  The ruling is deliberately built so as not to need E-068's answer: a wake on the ring grants
  authority over nothing, and `auditd` already holds `AuditDrain`.
- **The volume question, decided with it.** `TaskSwitch` is to be **filterable at the append site
  and default off** — not for chattiness, but because the ring drops the *newest* record on overflow
  (`audit/ring.rs:116`-`117`), so a high-rate kind evicts the bounded kinds that matter and a flood
  of scheduling telemetry becomes a denial of audit. The default is a design position, the
  architect's, open to the owner's reversal; the correctness half — an unbounded kind can evict a
  bounded one, invisibly — holds whichever way the default goes.
- **The shared-object-0 settlement, decided with it:** the defect is the shared default grant, not
  the race. In order — this ruling removes `auditd` from object 0 outright; `netd` gains a dedicated
  object, the shape RFC-0.28-001 used for `service-manager`; and then `_ => 0` stops granting an
  endpoint at all, the default becoming *no* endpoint capability rather than a shared one. The third
  step is the one that stops this recurring; the first two only make the present instance safe.
- **Status:** **CLOSED** 2026-10-31 by **RFC-0.41-001** (the trigger, the drop report, the
  under-drain, the `TaskSwitch` volume) and **RFC-0.41-002** (the shared-receive-object hazard).
  Every defect this entry names is fixed; the two progress notes above record which line fixed
  which, and the architect's review records carry the verification. `v1-limitations.md` row 11 and
  `standards-mapping.md`'s `CRA-I-2l` and `IEC-4-2-FR6` were rewritten in the same commit as this
  closure, because a closed id beside a live status word is what `closed-erratum-prose`
  (RFC-0.41-005) exists to reject.
- *Until 2026-10-31 this read:* **ACCEPTED**, `0.41` — the lead candidate. Weight is expressed by scheduling, not by an
  OPEN status: Gate 7 fails on any OPEN row and the rehearsal requires every gate. Recorded in
  `docs/src/releasing/v1-limitations.md` row 11.
- **Progress — RFC-0.41-001 landed (2026-10-30); the entry stays ACCEPTED until RFC-0.41-002.**
  Fixed by that line: the **trigger** (`AuditWait = 61`, `BlockReason::AuditRing`; `auditd` drains
  until empty, then waits, and receives on no endpoint), the **discarded drop count** (`auditd` now
  prints a `{"gap":{"dropped":N,"after_seq":S}}` notice at the point of the loss) and the
  **under-drain** (a drain per wake copied 64 of up to 256). `TaskSwitch` is no longer recorded
  (`audit::ring::RECORD_TASK_SWITCH = false`, one constant). One departure from the ruling's wording,
  reported in that line's review request: the *append* only records that a parked waiter is owed a
  wake; the two operations that make it runnable (mark runnable, enqueue) run at the end of the same
  trap, in `trap::dispatch::schedule_next`, because the append runs inside code that already holds
  `&mut` to the task table and scheduler. The text above is left as written.
- **Progress — RFC-0.41-002 landed (2026-10-31); every defect this entry names is now fixed, and
  closing it is the architect's call.** The shared default is gone: `_ => 0` is `_ => None`, so an
  image without a dedicated arm gets **no** slot-0 endpoint; `init`'s own slot-0 grant to object 0
  (`main.rs`) is gone with it. The count above was low: **three** images received on slot 0, not two —
  `configd` (a real serving loop, `let ep = 0u32; sys_ipc_recv(ep)`), `neg-test` (on copies of its
  slot 0) and `netd` (whose receive is dead code behind its own early exit); each now has a dedicated
  object (`CONFIGD_EP_OBJECT`, `NEG_TEST_OWN_EP_OBJECT`, `NETD_EP_OBJECT`). `capability-topology` now
  fails if any install gives a capability to receive on object 0, and it was shown failing on four
  planted shapes. The stale `fjell-sample-service` comment is corrected.

## E-103 — `FrameAllocator::reserve_range` is not all-or-nothing in either direction, and its doc comment describes a contract it does not implement

- **Found 2026-10-29 by the implementer of RFC-0.40-003** (the unreached tail), **extended by the
  architect in review** (0.40-003 review record §3, with two probes of their own against `2220740`):
  three divergences. Filed as a number because a finding that lives only inside the closure note of a
  CLOSED entry is tracked by nothing: `errata-tracking` counts entries and Gate 7 counts OPEN.
- **Tree:** `crates/fjell-frame-alloc/src/frame_alloc.rs`, `reserve_range`.
  1. **The unreached tail stays free.** It returns `AlreadyReserved` at the first used frame; frames
     it had not reached are left **free** inside a range the caller asked to reserve. Reserve `[0,4)`,
     then `[2,6)`: `Err`, and frames 4–5 are allocatable. E-097's shape one level down.
  2. **The reached head is consumed and relabelled.** The frames *before* the conflict are already
     marked used, with the owner map overwritten, when the call returns `Err`. Reserve `[4,8)` as
     `KernelText`, then `[0,8)` as `KernelStack`: the call fails, `free_count` drops by 4 and frames 0–3
     report `owner_of == KernelStack` — the map RFC-0.39-003 added so a frame's holder could be named.
     A caller that treats `Err` as "nothing happened" is wrong in both directions. (The loop sets the
     used bit and the owner before it reaches the conflict; the architect's probe demonstrated it.)
  3. **The documented contract is not the implemented one.** The doc says it "does not fail if a frame
     is already reserved with the same owner, but returns `AlreadyReserved` for conflicting owners";
     the check never reads `owner` and fails on any used frame. A same-owner reservation fails.
- **Latent, not live.** No kernel caller overlaps today (every reservation in `kmain` was read —
  image, stack, boot window, DTB, MMIO are disjoint), and RFC-0.39-003's boot invariant backstops the
  consequence of the tail.
- **The test.** `an_overlapping_reservation_does_not_leave_the_rest_of_its_range_free` exists and is
  `#[ignore]`d: it asserts divergence 1's property and **fails when run on purpose**. Coverage that
  exists as source and never as evidence is the shape E-100 was filed for; this entry and the ignore
  reason name each other so each can be found from the other. It covers divergence 1 only.
- **Ruling on direction (architect):** make the reservation **all-or-nothing** — validate the whole
  range first, then apply, so an `Err` leaves the allocator untouched; that fixes 1 and 2 with one change
  of shape. **Do not implement the same-owner tolerance**: correct the comment to say any already-used
  frame fails (no caller needs the tolerance, and adding behaviour to match a comment is the wrong
  direction of travel).
- **Status:** **CLOSED** 2026-10-31 by **RFC-0.41-004**. All three divergences are fixed by one
  change of shape — validate the whole range, then apply — and the same-owner tolerance was
  deliberately **not** built; the doc comment now describes the code. The `#[ignore]`d test is gone
  and the host-lib ignored count is **0**. `v1-limitations.md` row 16 was rewritten in the same
  commit as this closure.
- *Until 2026-10-31 this read:* **ACCEPTED**, `0.41`. ACCEPTED rather than OPEN because no live caller reaches it and the
  boot invariant backstops the consequence. Recorded in `docs/src/releasing/v1-limitations.md` row 16.
- **Progress — RFC-0.41-004 landed (2026-10-31); every divergence is fixed, and closing the entry is the
  architect's call** (closing it makes `v1-limitations.md` row 16, which describes the defect as live, stale,
  and row judgement is the architect's). `reserve_range` validates the whole range, then applies (two passes,
  no `unsafe`, no new primitive), so a failed call leaves the allocator **bit-for-bit untouched** — used
  bits, owner map, `free_count` and the allocation hint — and a caller may read `Err` as "nothing happened".
  The doc comment now says what the code does: any already-used frame fails, whatever its owner. **The
  same-owner tolerance was deliberately not built** (the ruling; no caller needs it). Divergence 1 as
  written is dissolved by the new contract rather than fixed: the frames a failed call did not reach are
  free *because the caller was told the reservation did not happen*, and the old `#[ignore]`d test, which
  asserted the opposite (that a failed call should reserve what it could reach), is replaced by tests of
  the ruled contract.
  **Where the coverage now lives** (`crates/fjell-frame-alloc/src/frame_alloc.rs`, running in the host-lib
  tier; nothing is `#[ignore]`d): `a_failed_reservation_neither_consumes_nor_relabels_the_head_of_its_range`
  (divergence 2, both halves: `free_count` and `owner_of`),
  `a_failed_reservation_leaves_the_allocator_bit_for_bit_untouched` (every place the conflict can sit, with
  and without an owner map), `the_frames_a_failed_reservation_did_not_reach_are_exactly_as_they_were`
  (divergence 1 under the ruled contract), `a_same_owner_overlapping_reservation_fails_and_changes_nothing`
  (divergence 3), and `a_successful_reservation_still_marks_every_frame_and_ignores_unmanaged_ones`. Seen
  failing against the old implementation: the first three named here that can fail on it (the
  `free_count`/`owner_of` test, the bit-for-bit test, the same-owner test's no-change half); the same-owner
  test's refusal half already held (the code never had the tolerance) and was shown failing against a
  scratch version that builds it. No `kmain` caller overlapped, as read; the QEMU tiers are green.

## E-104 — the `mmio` tier fails intermittently with `M6: block I/O error` and an unclean `init` exit, after E-097's cause was fixed

- **Found 2026-10-31 by the implementer of RFC-0.41-003's rename**, whose first full `test-all` of
  that tree went red on a tier the change does not touch, and who reported it, kept the logs, and
  did **not** reopen or annotate any entry. **Rate measured by the architect** from the retained run
  directories rather than from the sighting: **1 failure in 11 full-suite runs** across the 0.41
  line (`20261030-045720`, `-052941`, `20261030-212225`, `-215907`, `-223731`, `-231251`,
  `-235644`, `20261031-053921`, `-062716`, **`-074707` FAIL**, `-082359`). That is close to E-097's
  own observed "roughly 1 in 10".
- **Signature:** `M6: block I/O error`, then `TEST:V0.5-PLATFORM:PASS`, then
  `TEST:M7:FAIL (init did not exit cleanly)` — the forbidden marker the tier fails on. This is the
  **second shape** E-097 recorded as *"seen once by the implementer"*.
- **Why it is a new entry rather than a note on E-097.** E-097's cause was found and fixed (the
  kernel stack overlapped frames the allocator handed to tasks) and is now guarded by a boot
  invariant that stops the boot. The boot did **not** stop in the failing run, so this is either a
  different cause or an incomplete fix, and E-097's closure note's premise — *"it was not reproduced
  after the first, so that is an inference, not a result"* — is superseded by this sighting. A
  finding that lives only inside the closure note of a CLOSED entry is tracked by nothing
  (`errata-tracking` counts entries, Gate 7 counts OPEN); that is the reason E-103 was filed as a
  number, and it applies here.
- **The host-load confound is weak, and the architect weighed it rather than leaving it open.** The
  implementer named it honestly and said they could not weigh it: another project's
  `cargo test --workspace` was running on the machine, the tier's own log shows
  `Blocking waiting for file lock on package cache`, and the tier took **72.3 s** against the
  60.1 s every passing run takes. But **in that same failing run every other tier ran at its normal
  duration** — 60.1 s, 90.1 s, 61.2 s — and host contention would have slowed the neighbours too.
  The 72.3 s is most likely an **effect**: `init` did not exit cleanly, so the harness waited for a
  shutdown that did not come. So the slowdown is specific to that guest run, not to the machine.
  *(Confirmed live: a foreign `rustc`/`rust-lld`/`clippy-driver` build was running on this host
  during the architect's own reruns.)*
- **Not reproduced, and the attempts are stated so the absence is not read as a result.** The
  implementer ran `mmio` 6 times in isolation: 6 passes. The architect ran it **6 more times under
  deliberate heavy host load** (four `dd … conv=fsync` writers and six CPU spinners, load average
  25–35, concurrent with the foreign build above): **6 passes**, none of the shape. CI runs the tier
  as its own job (`qemu-negative (mmio, true)`) and the two runs covering this line —
  `41150561872`, `41179812666` — are green. **Twelve isolated runs and two CI runs do not sample
  what one full-suite run in eleven hit**, and nobody has yet shown why the full suite differs.
  That difference is the first thing the line taking this entry should measure.
- **What closing it needs is a cause, not a quieter tier.** Raising the timeout, retrying the tier,
  or relaxing the marker would convert a visible intermittent failure into an invisible one. E-097
  refused that explicitly and this entry refuses it on the same ground.
- **Why OPEN.** A tier in the release suite fails intermittently and the cause is unknown, so the
  suite will be re-run until green and a release will ship on a green run while the condition
  persists — *a gate that cannot run is not a passing gate*. And the symptom is a block I/O error
  and a task that did not exit cleanly, whose extent is unknown: nothing establishes it is confined
  to a log line. **This blocks a cut**, by Gate 7, which is the mechanism E-097 used when the owner
  held 0.39 for it. The architect has set it OPEN on that precedent; whether 0.41.0 is held for it,
  or it takes its own line first, or the owner directs otherwise with these facts stated, is the
  owner's decision and not the architect's.
- **REPRODUCED 2026-10-31 by the architect, on the owner's authorisation to measure.** Eight
  consecutive full suites at `8b37f69`, stopping on the first reproduction so its state was kept:
  **7 PASS, then run 8 FAIL**. With the implementer's 1-in-11 that is **2 failures in 19 full
  suites**. Each suite is ~28 QEMU boots, so the per-boot rate is roughly **1 in 270** — not 1 in
  10. The suite-level figure was an artefact of counting suites.
- **It is not tier-specific, which the first sighting could not show.** Run 8 failed in **`svc`**
  (90.2 s), and **`mmio` passed in that same run** (60.5 s). With `semantic` (pre-fix) and `mmio`,
  that is a **third distinct tier**. Whichever profile is running when the condition occurs fails on
  the forbidden `TEST:<milestone>:FAIL` marker, so the tier in the summary names the victim, not the
  cause.
- **The printed error is `init`'s own, and that explains the unclean exit.** `M6: block I/O error` is
  printed at three sites in `crates/services/fjell-init/src/main.rs` (`:724`, `:742`, `:753`), each
  **followed by `sys_exit(1)`** — so `TEST:M7:FAIL (init did not exit cleanly)` is the consequence,
  not a second defect. Each site guards a `storaged_write`. `init`'s M6 section runs in **every**
  boot, which is why no profile is safe from it. In the failing `svc` log the error is the **only**
  `M6:` line (init got no further); in the failing `mmio` log it follows `block write ok`,
  `store formatted or recovered` and `store append ok`, so the failing write is **not always the
  same one**.
- **WITHDRAWN 2026-11-01 — the "controlled lead" below was the architect's error, twice over.**
  The fault at `sepc 0x400aa` is **not an anomaly**: it is the deliberate null read in
  `fjell-svc-fault` (`src/main.rs:35`, `read_volatile(0usize as *const u8)`, commented *"Deliberately
  fault: read from null pointer"*), which is also why `stval` is 0. The console line
  `fault(LoadPageFault) sepc=0x400aa stval=0x0` is present in **27 of 27** current passing serial
  logs. The control that appeared to exclude it counted `task.fault` **audit records**, and the record
  is often not printed because **the ring dropped it** — the same passing log carries **three
  `{"gap"}` notices**. RFC-0.41-001 added those notices so a reader would know records were lost, and
  the architect then read a trail that was declaring itself incomplete as though it were complete.
  **A record count is not an event count in a lossy trail.** Found by the implementer of
  RFC-0.41-006; the paragraph below is kept as written so the error can be found from its correction.
- **Also withdrawn: the claim that the kernel recorded `task` and the renderer dropped it.** At the
  time of filing, `AuditRecord` was built with `tick: 0` (`audit/ring.rs:167`) and the drain
  hard-coded `task: 0xFFFF` (`trap/syscall.rs:772`). The field existed and was never populated; the
  architect read `pub task: u16` and its doc comment as evidence of behaviour. RFC-0.41-006 R1 made
  the kernel record both.
- **MECHANISM, established 2026-11-01 by RFC-0.41-006 and reproducible on demand.** `init`'s
  `M6: block I/O error` is a `storaged` write whose completion never arrived: `do_io` polls the used
  ring for **500,000 `sys_yield` rounds** and then replies `WRITE_ERR`; each of `init`'s three M6
  write sites then prints the error and calls `sys_exit(1)`. **Throttling the disk so one request
  outlives the bound reproduces the whole signature**: at `-drive …,bps-total=50` (≈10 s/request)
  16 of 16 failed in a scratch harness and 6 of 6 through the in-tree one, with the `svc-fault` line,
  `M6: block I/O error`, `TEST:M7:FAIL` and `"task":15`; at `bps-total=150` (≈3.4 s/request) 16 of 16
  passed. So the bound is crossed somewhere between ~3.4 s and ~10 s of wall time per request.
  Corroboration from the retained logs: in all three failing logs `svc-fault` is task **#15** where
  it is **#21** in most passing logs of the same era — `init` was already running behind.
  **What is still unknown is what makes one request take seconds.** Host write latency for QEMU's own
  operation measured ≤1.6 ms, and ≤18 ms under twelve `fsync` churners.
- **Six more clean suites, 2026-11-01 — the sample is now 2 failures in 25 full suites.** The
  architect ran a hunt for a natural failure with `storaged`'s new `io timeout` line in place; it
  completed **6 suites, all 32 PASS / 0 FAIL / 1 NOT-GATED**, was interrupted mid-way through a
  seventh (it reached `semantic-liar`), and **caught nothing**. The hunt's own log was lost — it was
  written to a scratchpad on `tmpfs` and the machine has since rebooted — but the outcome was
  recoverable because `test-all` writes its run directories into the repository
  (`tests/runs/20261101-000229` … `-025449`). Recorded because a clean suite is evidence about the
  rate even when it is not the evidence wanted: at 2 in 25 the suite-level rate is ~8%, so a hunt
  needs on the order of a dozen suites per expected catch. The hunt is relaunched.
- **The rate cannot currently be measured, and the harness that was built says so.**
  `cargo xtask boot-loop` boots to `init`'s M6 decision at ~0.06 s per boot. **~25,000 boots, zero
  natural failures**, against 18–90 expected, across eight conditions including 24-way parallelism,
  CPU spinners, `dd conv=fsync` writers, a throttled disk at 1–3 s/request, the real `qemu-run` path,
  and the pre-R1 kernel rebuilt byte-identically. **Its clean counts are therefore not evidence of
  absence**; it is a harness for the mechanism, not yet for the rate. Instrumentation also moves the
  interleaving: `svc-fault`'s task index is 21 in ~78% of sequential boots, 16 in ~85% of 16-parallel,
  and 15 in 97% through `qemu-run`.
- **The bound is a poll count, not a time limit — architect, 2026-11-03.** `do_io` expires on
  `t >= 500_000` with a `sys_yield()` each round (`fjell-storaged/src/main.rs:270`), so the wall time
  it allows the device depends on how often `storaged` is rescheduled. **Expiry therefore does not
  establish that a request took seconds.** The ~3.4 s–10 s crossing is a property of the throttle
  experiment, which held device latency fixed; for a natural failure "the device stalled" and "the
  bound ran out fast" are indistinguishable in the present instrument. Scheduled as **R7** of
  RFC-0.41-006: record the `tick` delta across the poll, which separates them.
- **A missed doorbell is largely excluded — architect, 2026-11-03.** The poll re-rings
  `R_QUEUE_NOTIFY` **every 1000 iterations**, ~500 times across the bound, on top of the initial
  double kick covering the direct and ioeventfd paths. A request that was published and re-announced
  500 times and still never completed is not a lost notification.
- **The next datum, and the instrument for it.** `storaged`'s `do_io` now prints once on the timeout
  path: `storaged: io timeout lba=… status=… isr=… avail=… used=… prev=… hdr_type=… req_status=…`.
  The throttled control prints `avail=1 used=0 prev=0 req_status=0xff` — a request the device was
  given and did not finish. **A natural failure printing `status & 0x40|0x80` means the device or
  the queue memory is wrong, which is the E-097 class and would redirect this line;** one printing
  the control's shape means the request was outstanding and the stall is below the guest.
  **Correction, architect 2026-11-03: this bullet first named `isr=1` as part of that
  discriminator, and that was wrong.** `storaged` never writes InterruptACK (`0x64`) — there is no
  such write in the service — so `InterruptStatus` bit 0 latches on the **first** completion of the
  boot and stays set. `isr` says nothing about the request that stalled, and the natural failure
  caught on 2026-11-03 printed `isr=0x01` with three prior completions (`used=3`), which by the
  original wording would have redirected E-104 to a class it has nothing to do with. The field is
  still dumped; it is not a discriminator.
- *(Superseded — kept so the correction above can be found from it.)* **A lead, controlled: a task fault at the same PC precedes both failures.** Both failing logs carry
  exactly one `{"kind":"task.fault","arg0":262314,"arg1":0}`, a few lines before the error in `svc`
  and ~112 lines before it in `mmio`. `arg0` is `tf.sepc` and `arg1` is `tf.stval`
  (`trap/fault.rs:36`), so this is a fault at PC **`0x400aa`** with `stval` 0. Services link at
  `0x40000`, putting it about 170 bytes into a service image — very early, in or near entry.
  **Controlled against a freshly produced passing run of the same profile: 0 faults and 0 block I/O
  errors in 1747 lines, against 1 and 1 in the failing run.** A task whose memory is wrong at entry
  is **E-097's symptom class**, reached by a path E-097's own boot invariant does not cover — which
  is why the shapes rhyme while that entry's cause is genuinely fixed. **No causal link is
  established and this entry does not claim one;** it is the first thing the line taking this entry
  should pull on.
- **Two method traps found the hard way by the architect, recorded so the next investigator does not
  repeat them.** (1) `tests/qemu/artifacts/<profile>/serial.log` is **untracked**: every run
  overwrites it and `git checkout` does not restore it. The architect first "ruled out" the fault
  lead by comparing the failing log with **itself**, having not noticed the file had been overwritten
  by the failing run, and announced that conclusion before catching it. (2) The per-tier logs
  (`NN-qemu-neg-*.log`) contain serial context **only on failure** — 8 lines for a passing `svc`
  against 73 for a failing one — so they **cannot** serve as passing controls, and a zero count in
  one means nothing. The only valid control is a passing `serial.log` produced on purpose.
- **Status:** **OPEN**, filed 2026-10-31, **scheduled to RFC-0.41-006** on 2026-10-31 — the owner
  directed that it be fixed rather than disclosed, and the architect scoped the line. What closes
  it is a cause and a rate measured against the ~1-in-270 baseline, not a quiet run. Evidence: the
  failing serial and tier logs are in the implementer's session scratchpad and the run directory
  `tests/runs/20261031-074707/` is retained.
- **Progress — RFC-0.41-006 (2026-11-01): two premises of this entry are corrected, the mechanism of
  the failure is established, and its cause is not found.**
  - **The fault at `0x400aa` is not an anomaly; it happens in every boot.** `0x400aa` is
    `lbu zero, 0x0(zero)` in `fjell-svc-fault`, the deliberate NULL load `neg-test` starts a task to
    perform (`crates/services/fjell-svc-fault/src/main.rs`; disassembled from the built image). The
    console line `[task#N svc-fault]: fault(LoadPageFault) sepc=0x400aa stval=0x0` is in **every**
    passing log too (3,047 retained logs carry it). What differs is whether its **audit record** is
    printed: it is dropped when the ring is full (a passing log carries `{"gap":…}` notices around
    that time, e.g. `dropped:28,after_seq:262` where the failing log's fault is `seq:265`), so
    "0 faults in the passing run" was a sampling artefact of the ring, and the *"controlled lead"*
    above does not hold. E-097's symptom class is therefore not implicated by this fault.
  - **The trail could not say which task, because the kernel did not record it.** `AuditRecord.tick`
    was always `0` and the drain wrote `task: 0xFFFF`; the renderer had nothing to print. RFC-0.41-006
    R1 now stamps the running task's slot and a logical tick (traps taken — the timer interrupt is
    deliberately never enabled) and `auditd` prints both.
  - **Mechanism of the failure, reproduced on demand.** The failing write is a `storaged` I/O whose
    completion `storaged` waits for with a bound of 500,000 `sys_yield` rounds
    (`fjell-storaged` `do_io`); when it expires the driver replies `WRITE_ERR`, `init` prints
    `M6: block I/O error` and exits 1. Making the disk slow enough that one request takes longer than
    that bound (`-drive …,throttling.bps-total=50`) reproduces the whole signature, 6 of 6: the
    `svc-fault` console line, `M6: block I/O error`, `TEST:M7:FAIL`, and — with R1 — a
    `task.fault` record naming `"task":15`. A disk slow by 3.4 s per request (`bps-total=150`) passes.
  - **What is not known: why a request is that slow in a suite.** `cargo xtask boot-loop` boots to
    `init`'s M6 decision and counts; it has run **about 25,000 boots with no failure** (sequential and
    parallel; disks on tmpfs and on the repository's btrfs; under 4 fsync writers; under 64 CPU
    spinners; with the disk throttled to 250 ms per request; through the real `qemu-run` path with a
    short-timeout profile; against the pre-R1 kernel). The baseline predicts roughly 18 (the retained-log rate, 3 in 4,077)
    to 90 (the suite rate, 1 in 270) failures in that many boots. **The harness does not reproduce the natural rate and so cannot show absence.**
    Host write latency, measured directly for QEMU's own operation (46.7 M writes of 512 B into fresh
    sparse 16 MiB files on the btrfs volume), peaked at 1.6 ms, and at 18 ms with 12 processes
    churning files — nothing near the seconds the mechanism needs.
  - **`storaged` now reports the device on a timeout** — `storaged: io timeout lba=… status=…
    isr=… avail=… used=… prev=… hdr_type=… req_status=…` — so the next natural failure classifies
    itself: `status=0x07, used==prev, avail==prev+1, req_status==0xff` is a request the device was
    given and did not finish (a stall); `status & 0x40` or `0x80` is the device or the queue
    memory being wrong (the E-097 class). The stall signature above is what the throttled control
    prints. *(Corrected 2026-11-03: `isr` was first listed in both halves of this discriminator and
    belongs in neither — bit 0 latches on the first completion and this driver never acknowledges
    it. See the correction in E-104's notes.)*
  - **A defect found in passing, not touched:** `storaged` takes its LBA from the wrong message
    words (`recv_call` returns the first word as `_badge` and the handler reads `w1`/`w2`), so every
    write lands at sector 0, and a chunk's first word is dropped. It is unrelated to the stall.
    Correcting it changes what every storage tier writes to disk, which is for the architect to rule.

- **Progress — 2026-11-03, architect: the bound's wall-time value is now known, and the "bound is too
  tight" branch is dead.** RFC-0.41-006 R7 asked for a `tick_delta` on the `io timeout` line to
  separate "little wall time passed" from "the device really did not finish". The implementer
  escalated instead of implementing, and was right to: **no service can read `tick`** — it lives in
  the kernel audit ring and reaches user space only inside a drained record; no syscall exposes a
  clock or a counter. R7's premise was the architect's and was false. **R7 is withdrawn, and the
  question it asked is answered by controls already taken.**
  - **The bound is worth seconds of wall time, not milliseconds — and the figures are derived, not
    measured.** At `bps-total=150` the poll did **not** expire, 16 of 16; at `bps-total=50` it
    expired, 16 of 16. The per-request latencies attached to those settings (≈3.4 s and ≈10 s) are
    **arithmetic on the throttle rate** (512 B ÷ rate), not an instrumented latency: nobody timed a
    request, and a leaky bucket does not deliver its average to every operation. **The architect
    first recorded this bracket as measured; it is not.**
    - **The conservative floor is the one to rely on, and it comes from a different limiter.**
      `iops-total` from 1000 down to **1** — about **1 s per operation**, a direct statement about
      one operation rather than a byte rate — **passed**, as did `bps-total=400`. Two unlike
      limiters agree that 500,000 rounds outlast about a second.
    - Both controls hold the condition that matters: `init` is blocked in a synchronous `IpcCall`,
      so `storaged` is near-alone on the CPU, which is the **fastest** those rounds can ever be
      spent — anything else runnable makes them slower, never faster. So the floor holds in every
      condition.
    - **The conclusion survives at the conservative floor:** a natural expiry means one 512-byte
      write did not complete in **over a second**, against a host write latency measured at **≤18
      ms** — roughly 55× — so it is anomalous by any reading, and the branch "the bound is too
      tight" is dead without needing the 3.4 s figure at all.
  - **Independently:** the kernel idles in `wfi`, so traps are work, not spin; the last audit record
    of a passing `harness` boot carries `tick` **323,040**, so the bound of 500,000 yielded rounds is
    about **1.5× the traps a whole passing boot takes**.
  - **The audit trail cannot be used as the instrument instead.** `do_io` runs between `storaged`'s
    `ipc.recv` and `ipc.reply`, both now tick-stamped, and the poll adds no ring pressure
    (`TaskSwitch` is filtered at the append site) — so the bracket exists for free. It is still
    unusable: a **passing** `harness` boot produced **2352** records and `auditd` drained only **905**
    of them — **1447 lost** across two `{"gap"}` notices — and just **three** of the 905 belong to
    `storaged`'s slot. A second passing boot, measured separately, produced the same 2352 total and
    lost **973**. An instrument that loses more than it keeps
    cannot be relied on to catch a 1-in-270 event once.
  - **Where this leaves the cause.** Host write latency was measured at ≤18 ms for QEMU's own
    operation; the poll re-rings the doorbell ~500 times, so a single missed notification cannot
    explain it; and the bound is not tight. What remains is the guest-side pair the existing line
    already discriminates — a request the device holds and never finishes, versus a device or queue
    memory that is wrong (the E-097 class). **No further instrumentation is needed and none is being
    added**; the hunt resumes on the tree as it stands.
  - **A cost to record against the architect:** the hunt was stopped for a field now withdrawn, and
    R5's own `bps-total=150` control had already answered the question that stopped it.

- **CLOSED on a cause — architect 2026-11-03, on the owner's approval.** What closes this entry is a
  cause, and there is one. **Three natural failures were captured on 2026-11-03** with the
  classifying line in place: one by the architect's hunt (run 15 of 20, profile `dma`, 06:34Z) and
  two by the implementer in consecutive full suites (`capability`, then `audit`). Evidence under
  `.git-exclude/tmp/e104-hunt/natural{,3,4}/`.
  - **The device was healthy and held the request.** All three printed `status=0x07` — neither
    `0x40` (`NEEDS_RESET`) nor `0x80` (`FAILED`) — with `used == prev`, `avail == prev + 1` and
    `req_status` still the driver's untouched `0xff` sentinel, on a **write** (`hdr_type=0x01`) at
    **lba 0**. That is the published-and-never-completed shape, not the E-097 class. The queue was
    not rejected, and the ~500 doorbell re-kicks across the poll exclude a lost notification.
  - **The decisive measurement was free, and it is a within-boot comparison.** In the architect's
    capture the audit trail brackets the poll with consecutive records (0 gap notices):
    `ipc.recv` at `tick` 796,517 and `ipc.reply` at 1,801,306 — **1,004,789 traps**. The implementer's
    `audit` capture gives **1,004,892** between `seq` 320 and 321. Two independent failures within
    **103 traps** of each other, ≈2.01 traps per 500,000-round poll.
    **In the same boot, 65 of 73 `storaged` round-trips cost 3 or 6 traps**, and a matched passing
    control of the same profile never exceeded **271**. So the stalled request exceeded its own
    boot's normal completion by about **five orders of magnitude**. **"The bound ran out fast" is
    excluded**: a normally-completing write finishes inside a single poll round.
  - **The failure is a threshold crossing on a continuously varying quantity.** The architect's
    capture also contains **two near-misses that completed** — 181,169 traps (~18% of the bound) and
    612,734 (~**61%**) — in the same boot that then crossed it. Host write-completion latency
    develops extreme outliers and degrades with accumulated host state (a 92%-full btrfs over
    dm-crypt). **There is no guest-side defect**: the guest reported, correctly, that a healthy
    device had not completed a published write within a fixed number of polls.
  - **This explains every failed search, and corrects the rate reasoning in this entry's own
    earlier notes.** ~25,000 `boot-loop` boots at ~0.06 s never accumulate host load and caught
    nothing; the hunt ran 14 clean suites and caught one on the 15th, hours into sustained load; the
    implementer's two reds were consecutive. **Failures cluster, so suite-level counts are not a
    Bernoulli rate** and the "~1 in 270 boots" framing above should not be read as one. The
    host-load confound called "weak" in the summary row was in fact the cause.
  - **A reproducible correlate, mechanism unestablished.** All three failures carry `svc-fault` at
    slot **15** — both as the `[task#15 svc-fault]` console marker and as `"task":15` on the
    `task.fault` record — against **21** in passing `dma` and `mmio` controls and **16** in `svc`.
    It **precedes** the stall, so it is not a consequence of it. Recorded as a correlate, not a
    mechanism. *(The same comparison asserted before 2026-11-03 was unsourced: the 2026-10-31 logs
    carry no `"task"` field at all, the drain having hardcoded `0xFFFF` until R1 on 2026-11-01. It
    was an unsourced claim that later turned out to be true.)*
  - **What is closed and what is not.** The cause is established; **the behaviour is not fixed**,
    deliberately. A healthy-but-slow device still fails the boot, because `do_io`'s budget is a
    round count that cannot express "wait up to N milliseconds" — **E-106**, whose remedy is an ABI
    addition held for 0.42. **The bound is not raised**: a *passing* boot already reached 61% of it,
    so any constant is arbitrary, and raising it would be a workaround preserved in the
    architecture. Disclosed instead as **row 19** of `docs/src/releasing/v1-limitations.md` — the
    implementation handoff asked for that question to be confirmed at closure rather than assumed,
    and the answer is that a row **is** owed, because closing without a fix leaves a real
    user-visible behaviour.

## E-107 — two clean builds of the kernel produced different binaries, once in eighteen runs

- **Observed 2026-11-03 by the architect**, while gating E-104's closure. `cargo run -p
  fjell-repro-check` reported:

  ```
  fjell-repro-check: FAIL — 1 mismatch(es):
    DIGEST DIFFERS: target/riscv64gc-unknown-none-elf/release/fjell-kernel
    build1=18a2785f
    build2=f856200d
  ```

  Each build is preceded by `cargo clean --release --target riscv64gc-unknown-none-elf`, so these
  are two independent builds of the same tree, and the tool's own message confirms they are not an
  incremental no-op. **The gate's central assertion failed on its own terms.**
- **Rate: 1 failure in 18 runs** on one tree (~6%), the other 17 reporting `PASS (34 artefacts
  identical)`. The failing artefact is one of those 34; the kernel is a release artefact even
  though `tests/repro/baseline-digests.txt` records only the 33 prebuilts.
- **What this contradicts.** `docs/src/releasing/reproducibility.md` states that *all* release
  artefacts are bit-for-bit reproducible given the same toolchain and `RUSTFLAGS`. One unexplained
  counterexample makes that claim false as written.
- **One hypothesis tested and refuted.** The failure was the first run after a service source edit,
  so "a source edit leaves the target tree in a state the clean does not cover" was tested
  directly: a no-op comment was appended to `fjell-storaged/src/main.rs`, `repro-check` was run, and
  it **passed**; the source was then restored `cmp`-identically. **Not that.**
- **The leading alternative, and why it is not an excuse.** This host was shown today — E-104 — to
  stall I/O completion intermittently, on a **92%-full btrfs over dm-crypt**. A build whose output
  is written or read across such a stall could plausibly digest short or stale. That would make the
  defect the **gate's reliability on this host** rather than the kernel's determinism. **Both
  readings are serious and neither is established**, which is exactly why this is OPEN and not
  ACCEPTED: by this register's own usage, OPEN means unexplained.
- **Why it is filed rather than noted.** Gate 7 refuses a cut while anything is unexplained, and
  that is the gate working as intended. Classifying an unexplained reproducibility failure as
  "understood and deferred" to keep a cut moving would be a fiction in the one place the project
  makes a verifiable security claim. **It re-blocks the 0.41.0 cut, deliberately.**
- **Cause class established 2026-11-04, and the host hypothesis above is withdrawn.** The retained
  capture (`00f4b10` made retention possible; the mismatch recurred on its second run) gives both
  binaries. Re-derived by the architect from the trees, not from the report:
  - The two outputs are **stable across two independent sessions** — `18a2785fcbc0…ae53f`
    (340,200 B) and `f856200d431b…eeb0a2` (340,208 B), the same pair both times. Not drifting noise.
  - **1211 symbols in each.** Only the kernel differs; the 33 prebuilts are identical in both trees.
  - **Every difference is compiler-internal**: jump tables renumber (`.LJTI10_0`/`.LJTI12_0` vs
    `.LJTI17_0`/`.LJTI61_0`), `.L_MergedGlobals.521` vs `.479`,
    `.Lswitch.table.…image_bytes.505` vs `.463`, and mangled names differ **only in LLVM's trailing
    disambiguation number** (`…frame_alloc…Debug3fmt.459` vs `.417`; one case has the suffix in one
    build and not the other). Sections: `.rodata` −8 bytes, `.strtab` +4.
  - **Control: strip the numeric suffixes and the `.L` locals, and all 174 source-level symbols are
    identical.** The same program with different internal numbering.
  - **So the architect's "this host's I/O stalls (E-104) corrupted a write or a read" is wrong and
    is withdrawn.** A corrupted read cannot produce a structurally valid ELF with an identical
    symbol set and internally consistent renumbering. **E-107 is not an E-104 symptom.**
  - **Cause class: nondeterministic LLVM codegen/LTO ordering.** Not the kernel's source, not the
    host, not the measurement.
- **The knob is a hypothesis under test, not a finding.** `[profile.release]` sets `lto = true` and
  `opt-level = "s"` and **does not set `codegen-units`**, so Cargo's default of **16** applies;
  parallel codegen is the standard cause of this signature and `codegen-units = 1` the standard
  remedy. **Not landed on a plausible story:** a controlled experiment is handed off — a 25-run
  control on the tree as it stands beside a 50-run soak with the knob set, in a scratch worktree,
  reported as the counts come. Fifty clean runs would be luck about once in a hundred at the
  measured ~9%; twenty would not. If it holds, the fix moves **all 34 release artefacts** and needs
  a baseline re-record, which is the owner's call during a held cut.
- **The rate is per build, not per run — and both earlier sizings were wrong, mine included.**
  `repro-check` reports whether *two* builds differ, which spends two builds for one bit and
  discards which kernel each produced. From **2 failures in 48 runs**, P(fail) = 2p(1−p) = 2/48
  gives a per-build minority rate of **p ≈ 2.1%**. Against that, P(zero minority outputs) is **94%
  at 3 builds, 58% at 25, 34% at 50, and 4.0% at 150**. So the implementer's clean 25-run control
  (2026-11-04) is fully explained without any change in host state, and the architect's own
  three-build probes establish nothing about determinism either. **150 clean builds is the first
  number that means anything**, and the instrument must record every build's digest rather than
  every pair's verdict.
- **Measured configurations, on this machine.** Default parallel: `18a2785f…ae53f` (340,200 B) and
  the minority `f856200d…eeb0a2` (340,208 B). Default with `CARGO_BUILD_JOBS=1`: `18a2785f…`, 3 of
  3 — suggestive that the majority output is the serial answer, but 3 builds cannot carry it.
  **`codegen-units = 1`: `229decee…`, 3 of 3, at 336,288 B — a third, distinct output and 3,912
  bytes smaller (−1.15%)**; the size change is a deterministic fact independent of the statistics.
- **The remedy is larger than the knob — self-review, architect 2026-11-04.** `reproducibility.md`
  promises bit-for-bit reproducibility **"given the same `rust-toolchain.toml` and `RUSTFLAGS`"**.
  Those preconditions are **incomplete**: the output also depends on the **Cargo release profile**,
  which is exactly what this entry proves — `codegen-units` changes the kernel and 19 prebuilts. So
  **pinning the knob leaves that sentence false as written.** And pinning without recording *why*
  is one deletion away from silently reverting, which is a workaround preserved in the
  architecture, not a fix. **Required with the knob:** the profile named as a precondition of the
  claim, and a load-bearing comment at the knob saying it is load-bearing for reproducibility and
  must not be removed. *(A companion claim — that the gate tests only one of its 34 artefacts — was filed as E-108 and **withdrawn the same day**: the gate does rebuild and compare all 34.)*
- **Ruling, architect 2026-11-04: `codegen-units` is to be pinned on first principles, not on the
  soak.** `docs/src/releasing/reproducibility.md` asserts that all release artefacts are
  bit-for-bit reproducible, and Cargo's default of **16 codegen units carries no such guarantee**;
  pinning it is the documented prerequisite. **The claim never had grounds** — a configuration
  defect, true whether or not the next 150 builds are clean. **Risk not papered over:**
  `codegen-units = 1` gives one unit *per crate* and `lto = true` still merges across crates, so if
  the race lives in fat-LTO merge ordering the knob changes the output without fixing the
  determinism. The soak tests **sufficiency**, not permission.
- **The knob is sufficient on the evidence — measured 2026-11-04 by the implementer.** One scratch
  worktree, the two configurations **interleaved** for 150 iterations (300 builds), every build's
  digest recorded, stop rules coded in advance and none fired:
  - **Unpinned control: 139 × `f856200d…` and 11 × `18a2785f…` — a minority output in 11 of 150
    (7.3%).** This measured rate supersedes the architect's 2.1% estimate, which was derived from
    run-level data.
  - **`codegen-units = 1`: one digest in 150** (`229decee…`, 336,288 B). At 7.3% the chance of 150
    identical builds from an unpinned configuration is ~10⁻⁵.
  - Three distinct digests in total; **no fourth**. Build time **2.9 s → 3.4 s (+17%)**; kernel
    **3,912 bytes smaller (−1.15%)**.
- **The structure of the two unpinned outputs, corrected.** The implementer reported that which
  output dominates depends on the checkout path. **It does not:** 20 clean parallel builds in the
  main tree gave `f856200d…` **20 of 20**, matching the worktree's 139 of 150. The evidence for
  path-dependence could not support it, and half of it was the architect's: the `JOBS=1` probe was
  **serialised**, so it measured the serial answer, and a `repro-check` `PASS` never says which
  digest the two builds agreed on. **What holds instead:** `18a2785f…` is the **serial** answer;
  parallel builds give `f856200d…` dominantly with `18a2785f…` as the ~7% minority — the race
  resolving the way serialisation does. `codegen-units = 1` gave the **same** digest in two
  different trees, so the pinned output is not path-dependent either.
- **Second limb: the two-build gate has only ever tested one of its 34 artefacts.**
  `repro-check`'s `DEFAULT_TARGETS` (`tools/fjell-repro-check/src/main.rs:53`) is the **built**
  kernel plus the directory `crates/fjell-kernel/prebuilt`, whose `*.bin` files are **committed
  artefacts that `cargo xtask build` never rewrites**. Between build 1 and build 2 they are the same
  bytes on disk, so **`PASS (34 artefacts identical)` is one real comparison and thirty-three
  tautologies**, while `reproducibility.md` claims bit-for-bit reproducibility for *all* release
  artefacts. **Evidence gathered rather than only filed** (architect, scratch worktree): 8 clean
  `cargo xtask build-services` runs produced **one distinct 33-artefact set**, and the fresh
  binaries are **byte-identical to the committed prebuilts**. So the services look reproducible —
  consistent with the mechanism, since they are single-crate binaries while the kernel is the one
  artefact linked with **fat LTO across many crates**. *8 builds is 8 builds; this is the first time
  it was tested at all.* **This limb was wrong and is withdrawn — see E-108.** It was first kept
  as a limb here, then refiled as E-108 on self-review (correctly: folding it to avoid a second cut
  blocker had been schedule reasoning). Both steps argued about **where** to record a defect that
  **does not exist**: `cargo xtask build` rebuilds all 33 services and rewrites every prebuilt, so
  the gate's 34 comparisons are real. **What survives is evidence for this entry:** ~50 two-build
  runs have compared all 33 services and **only the kernel ever differed**.
- **Release consequence, the owner's to time — and the figure was wrong.** **Pinning moves 20 of
  the 34 artefacts, not all 34**: the kernel plus **19 of the 33 prebuilts**, with **14 byte-identical**
  under the knob (measured in a scratch worktree 2026-11-04; `fjell-bootctl.bin`,
  `fjell-driver-uart.bin` and `fjell-driver-virtio-blk.bin` are among those that do not move).
  *The architect stated "all 34" to the owner three times and wrote it into this entry twice; it is
  corrected here and in the summary row.* It still changes the kernel's code layout, so it needs a
  full `test-all`, not a baseline re-record alone.
- **Two gaps the architect asserted past, now closed — both favourably.** Sufficiency was first
  claimed from 150 builds at one job count, which left untested the very axis on which the unpinned
  build demonstrably varies.
  - **The pinned kernel does not depend on parallelism:** `229decee…` at `CARGO_BUILD_JOBS=1` **and**
    at `=32`, two builds each. Unpinned, that axis separates the two outputs.
  - **The services are reproducible under the knob:** three clean `build-services` runs gave one
    33-artefact set. The earlier 8-run service check was made **unpinned**, so it did not cover the
    configuration being recommended.
- **The instrument gap is closed.**
  `fjell-repro-check` discards both artefacts on mismatch, so a one-byte timestamp difference and a
  structurally different binary are indistinguishable after the fact. **Retain both binaries (and
  their `.d`/link inputs) on mismatch**, then the next occurrence is diagnosable on sight — and if
  it never recurs under deliberate host I/O pressure, that itself is evidence. Until then the cause
  is open between the two readings above. *Not reproduced on demand; no mechanism claimed.*

- **CLOSED 2026-11-04, on the owner's approval.** `codegen-units = 1` is pinned in the root
  `Cargo.toml`'s `[profile.release]` with a nine-line comment at the knob stating that it is
  load-bearing, what the default costs, and that deleting it silently reverts a compliance claim.
  `docs/src/releasing/reproducibility.md` now names **the committed `[profile.release]`** as an
  input alongside the toolchain and `RUSTFLAGS`, says why, and describes what the gate actually
  compares.
  - **Every prediction the architect made was checked by the implementer and held**: **19** of 33
    prebuilts moved and **14** were byte-identical (`fjell-bootctl.bin`, `fjell-driver-uart.bin`,
    `fjell-driver-virtio-blk.bin` among the latter); the kernel became **336,288 B** with digest
    `229decee…`, the soak's fixed value; and `git diff --numstat` on the baseline showed exactly
    **`19 19`**.
  - **Verified independently by the architect at the implementer's tip**: `repro-check` **5 of 5
    PASS (34 artefacts identical)** on top of the implementer's **16 of 16**; the committed
    prebuilts match a fresh build; `consistency-check --all` 21 subchecks; full `test-all` exit 0
    (33 tiers, 32 PASS, 1 NOT-GATED, 0 FAIL, tier 6 PASS).
  - **The build-time figure is deliberately not restated as a measurement.** The implementer's
    pinned runs spanned **3.9–9.3 s** under host load ≈51 and **2.79–3.44 s** at load ≈8–17, and the
    only unpinned numbers available came from other sessions at other loads — so the honest range is
    "+0% to +44%, i.e. not measured." **The soak's interleaved A/B (2.9 s → 3.4 s, +17%) remains the
    only like-for-like figure**, because both arms ran under the same conditions. Reporting the
    contaminated numbers as contaminated was correct.
  - **Confirmed at closure rather than assumed: no `v1-limitations.md` row is owed.** The E-104
    lesson was that a closure which fixes nothing still owes the reader a row; this closure **fixes
    the defect**, so there is no residual behaviour to disclose. The one thing a reader must know —
    that the profile is an input — is a **precondition of the claim**, and it now lives in the claim
    itself and at the knob, which is where someone about to break it will be looking.
- **What the companion false entry cost, kept on the record.** E-108 blocked the cut for a few hours
  on a premise the architect never tested. **The compensating fact is better evidence than anything
  hand-run here**: because `cargo xtask build` regenerates all 33 services, every `repro-check` run
  ever made has compared them, and across ~50 two-build runs **only `fjell-kernel` ever differed** —
  precisely the artefact linked with fat LTO across many crates.

## E-108 — WITHDRAWN: the reproducible-build gate does test all thirty-four artefacts

- **Filed and withdrawn the same day, 2026-11-04, both by the architect.** Kept so the correction can
  be found from it.
- **What it claimed.** That `repro-check`'s two-build comparison covers one artefact, because
  `DEFAULT_TARGETS` (`tools/fjell-repro-check/src/main.rs:53`) is the built kernel plus the
  directory of **committed** `prebuilt/*.bin` files, which — the entry asserted — `cargo xtask
  build` never rewrites, making `PASS (34 artefacts identical)` one real comparison and
  thirty-three tautologies.
- **Why it is false.** `cargo xtask build` runs `build_all()` (`crates/fjell-tools/src/qemu.rs:131`),
  whose **first** action is `build_services()` — which rebuilds all 33 service ELFs and **rewrites
  every `prebuilt/*.bin`** (`qemu.rs:84-91`). `repro-check`'s `run_build` calls exactly that command
  (`main.rs:328`). So each of the two builds regenerates all 33 prebuilts and the kernel, and
  `collect_digests` reads them afterwards. **All 34 comparisons are real.**
- **The instrument that settled it**, run after the entry was already filed: a prebuilt was
  deliberately corrupted (`fjell-auditd.bin`, 7 bytes appended), `git status` confirmed the
  modification, `cargo xtask build` was run, and the file came back **byte-identical to the
  original** with `git status` clean. A gate that cannot see those files could not have restored it.
- **How the error was made, because it is a recorded trap of the architect's own.** The premise was
  read out of two sources — `DEFAULT_TARGETS` and the `Some("build")` dispatch arm — and never
  tested by running `build` and looking at the files. **"A text match is a hypothesis, not a
  finding; run the instrument that owns the question."** The implementer's caveat that their *soak*
  said nothing about the prebuilts was true of their soak, which drove only the kernel path; it was
  generalised into a claim about the *gate*, which was not checked.
- **What is true, and it strengthens E-107 rather than weakening anything.** Every `repro-check` run
  has been rebuilding and comparing all 33 services all along. Across roughly **50 two-build runs**
  — about 100 service builds — **only `fjell-kernel` ever differed**. That is far stronger evidence
  than the architect's 11 hand-run builds, and it fits the mechanism exactly: the services are
  single-crate binaries, while the kernel is the one artefact linked with **fat LTO across many
  crates** and therefore the only one with merge-order freedom.
- **Consequence for the cut:** this entry blocked it for a few hours on a false premise. **E-107
  remains the only OPEN entry**, and the only real blocker.

## E-109 — the setup document called the release-blocking prover "optional", and its recipe installed a retired one

- **Found 2026-11-09 by the architect**, while unblocking the 0.41.0 cut's second missing-tool pause.
  Filed rather than fixed silently because this project's posture — stated in the published crate
  README — is that **every divergence between what a document claims and what shipped is recorded in
  the register**. **CLOSED by the same commit that files it.**
- **Three divergences, all in documentation, all contradicted claims:**
  1. **`docs/src/internals/local-development.md` said "Verus is *optional* — only needed to run the
     formal proof checks (Gate 10)", and omitted it from the Prerequisites table entirely.** Gate 10
     is **release-required**: `verus_check.rs` blocks `--release-required` on anything other than a
     real prover PASS, **conformance-only explicitly included**, and `release-rehearsal` exits
     non-zero without it. So "optional" is true for a contributor and **false for a release
     machine**, and the page said only the first half.
  2. **The same page's Verus "quick reference" was a verbatim copy of the retired recipe** —
     `TAG=release%2F0.2026.05.24.ecee80a`, rustup `1.95.0`, and `verus --version # should show
     0.2026.05.24.ecee80a`. `TOOLCHAIN.md` retired that pin on **2026-07-30** in favour of
     `release/0.2026.07.27.31579f0` / rustup `1.97.1`. **Following the document installed a prover
     Gate 10 then rejects on a version mismatch.**
  3. **Two files restated Fjell's own Rust channel as `1.91`** — that page, and
     `verification/verus/TOOLCHAIN.lock`'s comment — while `rust-toolchain.toml` pins **1.98.1**.
- **It cost real time, which is why it is worth an entry.** At the 0.41.0 cut the machine was
  provisioned from that Prerequisites table — including its own `pacman -S qemu-system-riscv lld`
  line — so QEMU was installed and **Verus was skipped as "optional"**. The cut then reached
  criterion 6 and stopped at Gate 10. Two sequential mid-cut pauses for missing tools, the second
  of which the document caused.
- **The fix is structural, not a version bump.** The page no longer carries a copy of the recipe at
  all: the pinned version and the install route live in `verification/verus/TOOLCHAIN.md` and are
  **cited, not duplicated**, because a duplicated pin is what drifted. The Prerequisites table now
  lists `verus` with its real status — not needed to build or test, **required to cut a release** —
  and points at `TOOLCHAIN.lock` rather than naming a version. The lock's comment no longer restates
  the Fjell channel.
- **A separate, non-documentary obstacle found in the same pass, and recorded where it belongs.**
  `TOOLCHAIN.md` recommends the AUR package `verus-bin` as package-managed. **AUR tracks upstream and
  has overshot the pin: measured 2026-11-09 it served `0.2026.11.02.8bf68ee`, three months past
  `release/0.2026.07.27.31579f0`.** That is not a stale document — it was right when written — but it
  means the recommended route no longer yields the pinned prover, and `verus-check` **fails closed**
  on the mismatch, which is correct. A caveat is now in `TOOLCHAIN.md` saying to check
  `verus --version` against the lock before trusting the package, and naming the only two honest
  ways forward when it has overshot: install the pinned release by hand, or **update the pin, which
  that file's own rule requires a recorded proof-review re-run for — and so is never cut work.**

## E-110 — a boot can create at most 32 leases, ever, and the comment that defers the question points at nothing

- **Filed 2026-11-10 by the architect**, from RFC-0.42-001's design work, and filed **because that
  RFC refused a design on this constraint** — the alternative was to smuggle the remedy into a line
  whose non-goals exclude it.
- **`MAX_LEASES = 32` is a whole-boot lifetime budget, not a concurrency limit.**
  `lease/mod.rs:48`: *"No lease slot is ever freed: nothing in this module returns a slot to
  `Empty`… So this stays `0` for every lease a boot ever creates, which makes `LeaseId` equal to the
  slot index, `0..32`."* `create()` scans for an `Empty` slot and **fails closed**
  (`Err(SysError::NoMemory)`) when there is none, which is the correct behaviour and is also the
  whole problem: the failure is a resource exhaustion that no caller can recover from, because
  nothing ever returns a slot.
- **Measured, from retained boots:** lease ids **0–8** are already consumed in a normal boot, and
  the count varies by profile — `dma` revokes 7 where `harness` revokes 5. Task slots up to **21**
  are observed, there are 35 service images and `MAX_TASKS = 40`.
- **The consequence, and why it is worth an entry.** Any design wanting a lease per task — or per
  anything that scales with task count — needs roughly 20–40 slots on top of the ~9 already used,
  against 32 that are never returned. **RFC-0.42-001 refused per-task revocation anchoring on
  exactly this arithmetic**, because it would exhaust **by profile** and so fail intermittently,
  which is the shape 0.41 spent its whole milestone chasing. The architect's own scope said
  "32 → 40+" would do; that figure was wrong for the same reason.
- **A false pointer, now made true by this entry.** `lease/mod.rs:54-56` says *"Whether slots should
  be recycled at all is the lifetime question **the register tracks**"*. **The register did not track
  it** — the only mention of recycling was inside **E-088**'s text, and E-088 is CLOSED and was about
  `sys_cap_bind_lease`'s missing authority check. So a code comment deferred a design question to a
  register entry that did not exist. **This entry is that pointer's referent**, and the comment is
  accurate from now on.
- **Remedy, deliberately deferred:** make slots recyclable — return a slot to `Empty` and increment
  its `generation`, which the `LeaseId` encoding (`(generation << 16) | index`) and the live
  generation check already anticipate but have never had anything to discriminate. That is a
  lifetime design with a revocation-safety question inside it (a recycled slot must not let an old
  `LeaseId` address a new lease), and it must not be taken under a milestone that needs it. **Not
  scheduled; it unlocks per-task anchoring when it lands.**

## E-111 — seven of eleven harness failure markers were invisible to the gate, and a profile claimed one of them failed closed

- **Found 2026-11-10 by the architect**, reviewing RFC-0.42-001, from a disclosure the implementer
  made rather than hid: an `audit`-profile boot printed `NEG:HARNESS:SETUP_FAILED` and **the profile
  still reported PASS**. They found it by reading the log, fixed their own cause, and flagged the
  gate as a possible gap. It is one.
- **The mechanism.** `qemu_run.rs` holds a **hard-coded, opt-in list** of forbidden `NEG:HARNESS:*`
  markers, and its own comment says so: *"NEG:HARNESS:* marker has no effect on this gate until it
  is added."* `fjell-neg-test` emits **eleven** such markers; **four** were listed
  (`WRONG_ERROR`, `UNEXPECTED_OK`, `BLOCKED_RECV_IDENTITY_EXCHANGE_FAILED`,
  `BLOCKED_RECV_POLL_EXHAUSTED`). **The other seven were read and ignored.**
- **The sharpest one is a documented safety claim that was false.**
  `tests/qemu/profiles/reboot.toml:36` states that if `sys_reboot` returns, `neg-test` prints
  `NEG:HARNESS:REBOOT_RETURNED`, *"a forbidden harness marker, and the run fails closed."*
  **It was not on the list**, so it would not have failed closed. A profile asserting a
  fail-closed property the harness did not implement is the class this register exists for.
- **Each of the seven was checked at its emitting site**, not assumed from its name — including
  `TRY_RECV_REPLY_REFUSED`, which fires when the harness's own `sys_ipc_reply` is refused so the
  caller never receives one, i.e. a failure and not an expected outcome.
- **CLOSED in the same commit.** All seven added. **None appears in any retained serial log**, so the
  change turns no tier red today — which is also the reason the gap could persist: a list that is
  only exercised when something breaks is only wrong when something breaks.
- **Not a new instrument, and deliberately so.** A profile-level `forbidden_markers` field was
  considered and refused for this entry: `reboot.toml`'s comment shows the hazard is prose drifting
  from a hard-coded list, and a per-profile field would multiply the places that can drift. The
  honest fix for the drift is that the list is now complete and the comment is now true.

## E-112 — `TOOLCHAIN.lock` pins the SMT solver and nothing checks it

- **Found 2026-11-11 by the architect**, doing 0.42-004's prover upgrade. The upgrade is what
  exposed it: **z3 moved from 4.12.5 to 4.16.0 and no gate noticed.**
- **The lock pins z3 as part of a reproducibility pin.** `verification/verus/TOOLCHAIN.lock` has a
  `[z3]` section with `version` and `path`, under a header calling the file a *"reproducibility
  pin"* whose rule is *"Update only with a recorded proof-review re-run."*
- **`verus-check` compares only the Verus release.** `verus_check.rs:85`'s own comment says it will
  *"print detected Verus/z3 versions and compare against the pinned TOOLCHAIN.lock release"*. It
  calls `detect_verus_version()` and `read_lock_release()` and **neither detects nor compares z3**,
  nor prints it. So the comment describes behaviour the code does not have, and the z3 pin is
  **documentation, not enforcement**.
- **Why it matters more than the Verus version does.** z3 is what actually discharges the
  obligations. A solver change is the likeliest single cause of a proof ceasing to verify —
  different heuristics, different incompleteness, different timeouts. The gate that fails closed on
  a *prover* mismatch is silent on the *solver*, which is the component with the greater effect on
  whether `20 verified, 0 errors` means anything.
- **It did not hide a regression this time**, and that is luck rather than process: all 20
  obligations re-verified unchanged under 4.16.0 (`v0.42-prover-upgrade.md`). Had one failed, the
  cause would have been ambiguous between two simultaneous changes, because nothing recorded which
  solver ran.
- **A second, smaller inaccuracy in the same section:** `[z3] path = "/opt/verus/z3"` is the AUR
  layout and is wrong for a hand-install, where z3 sits beside the binary. Annotated rather than
  replaced with one machine's path — the authority on what ran is `verus --version`'s own report.
- **Corrected 2026-11-12 by the implementer of RFC-0.43-001, and the correction narrows this
  entry: "no gate noticed" was too strong.** Verus has its **own** solver-version check
  (`-V no-solver-version-check` appears in `verus --help` as *"skip the check that the solver has
  the expected version"*), so a mismatched solver would have been refused **for the Verus release
  it shipped with**. Established by experiment rather than from the flag's name: a wrapper
  reporting `4.99.0` for `--version` while delegating the SMT session was **accepted**
  (`1 verified, 0 errors`), so that check does not read `--version` — it enforces Verus's own
  hard-coded expectation over the session. **What nothing enforced is what this entry is actually
  about:** that the solver equals **`TOOLCHAIN.lock`'s record**, and that the run records which
  solver it used. Both remain true, and the z3 pin was still documentation rather than
  enforcement. The sweep of the original wording is withdrawn; its substance is not.
- **Remedy, not taken here.** Detect the bundled z3's version (it answers `--version`) and compare
  it against the lock, failing closed as the prover comparison does; and fix the comment either way.
  **Deliberately not done inside the upgrade**: 0.42-004's whole discipline is that the pin moves
  only behind a recorded re-run, and bundling a gate change into that commit would mean the upgrade
  and the instrument that validates it landing together, unreviewed against each other.
  **Unscheduled.**
- **Resolution:** ~~**ACCEPTED**, `unscheduled`~~ → **CLOSED** by **RFC-0.43-001**.

  > **Closed by RFC-0.43-001 and its Amendment 1, 2026-11-12.** The solver is read from the binary
  > the prover will actually run — `VERUS_Z3_PATH` if set, else `z3` beside the symlink-resolved
  > `verus` — compared against `[z3] version`, and **both pins now block in every mode**, including
  > a version that cannot be *established*. The `[z3] path` field is **deleted** rather than
  > corrected: it was right for the AUR layout and wrong for a hand-install, and the authority is
  > the solver's own `--version`. The comment at `verus_check.rs:85` now states the asymmetry it
  > used to hide.
  >
  > **The amendment is the part worth reading.** Enforcing the pin in every mode made the procedure
  > the pin exists to govern *unperformable*: a new prover bundles a new z3, so nothing could run
  > the proofs until the pin moved, while the lock says the pin moves only behind a recorded re-run.
  > `verus-check --candidate` runs the proofs under a mismatched pin, emits
  > `CANDIDATE-ONLY`/`CANDIDATE-FAIL` and **never** the machine-checked marker, and is refused under
  > `--release-required`. Rehearsed end to end on a copy of the lock, and written into
  > `TOOLCHAIN.md` as a five-step procedure. `v1-limitations.md` row 22 now records what is true.

## E-105 — `storaged` writes every sector to LBA 0, shifted and truncated, while `init` reports success

- **Found 2026-11-01 by the implementer of RFC-0.41-006**, in passing while establishing E-104's
  mechanism, reported as *"a defect I found and did not touch"* and correctly left for a ruling.
  **Verified and extended by the architect**, who found the chunk path worse than reported.
- **Tree.** `init` sends **four** data words per message — `ipc_call` packs the count as
  *"always 4 data words"* (`fjell-init/src/main.rs:56`). `storaged`'s service loop binds
  `let (tag_packed, _badge, w1, w2, w3) = recv_call();` while `recv_call` returns
  `(tag, w0, w1, w2, w3)` (`fjell-storaged/src/main.rs:310`, `:419`) — so **`_badge` is the first
  data word**, discarded as if it were a badge. Therefore:
  1. **Every write lands at sector 0.** `WRITE_BEGIN` computes `lba = (w1) | (w2 << 32)`, which is
     the LBA's *high* word, so any LBA below 2^32 becomes **0**. `init` writes sector 193, then
     superblock A at `LBA_SUPERBLOCK_A`, then a record at `LBA_LOG_START`; all three go to 0.
  2. **Every 32-byte chunk is shifted and truncated.** `WRITE_CHUNK` sets `let w4 = 0usize;` — a
     **hard-coded zero, not a received word** — and copies 32 bytes from `[w1, w2, w3, w4]`. So the
     chunk's first 8 bytes are lost, the next 24 shift down, and the last 8 are written as zeros.
- **Claim versus tree.** `init` prints `M6: block write ok`, `M6: store formatted or recovered` and
  `M6: store append ok` for writes that went to the wrong sector with a third of each chunk lost and
  a quarter zeroed. **A success message for a corrupt write to the wrong place** is the same class of
  defect as the one 0.40 and 0.41 have been closing, one subsystem over.
- **Why nothing caught it, which is the finding rather than the shift itself.** The `store` tier is
  the one gate that would notice, and it is **NOT-GATED** — *"no emitting scenario yet; markers are
  specified but nothing produces them"* — so it asserts nothing about what was written. A tier that
  cannot fail did not fail.
- **ACCEPTED, not OPEN, and the reason is checked rather than assumed: nothing reads the store
  back.** `storaged`'s read path is a stub — `READ_CHUNK => { reply(READ_CHUNK); // placeholder;
  READ not used in M7 }` — so no live behaviour depends on the written bytes, and no release claim
  rests on them. **This is latent, not live.** It is also not E-104: E-104 is a write whose
  *completion* never arrives, this is a write that completes and is wrong.
- **What closing it needs.** The word binding corrected on both the `WRITE_BEGIN` and `WRITE_CHUNK`
  paths, the fabricated `w4` removed, **and the `store` tier given something to assert** — fixing the
  protocol while the only gate over it still asserts nothing would leave the next such defect equally
  invisible. Correcting it changes what every storage tier writes, which is why the architect did not
  take it inside RFC-0.41-006's scope.
- **Closed 2026-11-21 by RFC-0.46-001** (`5a10e9c`), verified by the architect at stage 2. **Both**
  closing conditions landed, and the entry closes on the pair rather than on either half:
  - **R-R — slots are recycled.** `LeaseTable::create` prefers a never-used slot and otherwise
    reclaims a `Revoked` one, round-robin from a cursor, bumping the slot's generation. Reclamation
    is **lazy, on allocation pressure, not in `revoke`** — an eager reclaim would race the next
    `create` against a capability that must still answer `LeaseRevoked`.
  - **R-Q — no owner can take the table from everyone else.** `MAX_LEASES_PER_OWNER = 16` of 32,
    refused with the new `SysError::LeaseQuotaExceeded`, distinct from `LeaseTableFull` (*"the system
    is out, not this owner"*) on **RFC-0.34-002 D1**'s precedent for `TaskTableFull`. The broker also
    bounds a requester to `MAX_GRANTS_PER_REQUESTER = 4` outstanding grants, which is service policy
    and defence in depth, never the only bound.
- **Why recycling alone would not have closed it — a premise the architect got wrong and the dev team
  corrected.** The 0.45 measurement was a loop of *request → **drop** the capability*, and the
  0.45-002 request described it as *"the grant is dropped **and its lease revoked**"*. **It was not
  revoked.** `sys_cap_drop` takes only the `CapTable`, has no lease-table access, and
  `fjell_cap::enforcement::cap_drop` carries the comment *"Note: no lease check"* — it transitions the
  CSpace slot and bumps the **slot** generation, nothing more. So all 26 leases stayed `Active` and a
  recycler of `Revoked` slots would have reclaimed **none of them**. The architect carried that clause
  into the 0.46 scope and built a line on it without checking the mechanism behind a measurement he
  was quoting; the dev team found it by reading the path. **R-Q is what closes the measured half**,
  and this entry closes on R-Q and R-R together.
- **The demonstration:** `NEG:POLICY:ABANDON_LOOP_BOUNDED:PASS` — the request-and-abandon loop is
  refused after a bounded number of grants with the broker's own reason, and **another task's
  `sys_lease_create` still succeeds afterwards**, which is the property the entry was about.
  Beside it, `NEG:LEASE:OWNER_QUOTA_ENFORCED:PASS` and
  **`NEG:LEASE:QUOTA_DOES_NOT_STARVE_OTHERS:PASS`** — the second states the property rather than the
  number, which is what makes 16 arguable without being load-bearing.
- **The proof was extended, not re-verified.** `verification/verus/lease/` modelled `revoke`,
  `check_active` and retire-before-wrap and **not slot reuse at all**; it now carries a `recycle`
  transition and the obligation that a recycled slot cannot be mistaken for its previous incarnation
  — **11 verified, 0 errors**, and shown **non-vacuous**: dropping the generation clause from
  `usable` gives **8 verified, 3 errors**. Gate 10 is green on the new obligations.
- **Status:** **CLOSED** (was ACCEPTED, `0.42`, then carried to `0.46`). Recorded in
  `docs/src/releasing/v1-limitations.md` row **21**, which is narrowed with it.
  *(This entry's Status line said "row 17" until 2026-11-21; the row is 21, and the architect copied
  the stale reference into this closure before checking it. Nothing gates an erratum's row pointer —
  `errata-limitations` checks only that an ACCEPTED erratum is referenced *somewhere* in that file,
  not that the row it names is the row that carries it.)*
- **Resolution:** ~~**ACCEPTED**, `0.42`~~ → **CLOSED** by **RFC-0.42-003**.

  > **Closed by RFC-0.42-003, 2026-11-10.** The defect was a **wire-format disagreement**,
  > not a `storaged` bug: `init` sends `WRITE_BEGIN(lba_lo, lba_hi)` with the low half in its
  > first data word, while `storaged`'s only caller bound that word to `_badge`. The fix
  > **removes the opportunity to misname it** rather than renaming it — `storaged` no longer
  > unpacks the receive at all, passing the whole tuple to a shared encode/decode in
  > `fjell_service_api::storaged` that `init` now encodes with too, so the two ends cannot
  > drift again. Verified three ways, including five host tests **shown red against the old
  > binding first** and four sectors of a real disk image compared against a scratch build of
  > the base commit as the failure control. `v1-limitations.md` row 17 follows it, and records
  > that its second closing condition was met by host tests rather than by the `store` tier,
  > which stays NOT-GATED.

## E-106 — Fjell exposes no notion of time to user space, so no service can express a duration, and one prints a round count as a timeout

- **Found 2026-11-03 by the implementer of RFC-0.41-006 R7**, who was asked to read a logical clock
  "by the cheapest means a service already has", found that there is no such means, and **escalated
  instead of inventing one**. The premise was the architect's and was false. That is the right
  handling: the alternative was a new ABI item chosen in code, days before a cut, to serve a
  diagnostic.
- **Verified, not inherited.** `SyscallNumber` (`crates/fjell-abi/src/syscall.rs`) has no clock and
  no counter: `Yield` returns a status only, `PlatformInfoGet` returns static platform description,
  `TaskStatus` returns a state. The trap counter RFC-0.41-006 R1 added lives in the kernel's audit
  ring and reaches user space **only** inside a drained `AuditRecordBin`, which needs an
  `AuditDrain` capability and competes with `auditd` for the records.
- **And the kernel keeps no wall clock either, though the hardware offers one.**
  `arch/riscv64/timer.rs` has `read_mtime()` and `set_mtimecmp()`; the **only** caller of either is
  `schedule_next_tick()`, and the only caller of *that* is the timer-interrupt arm in
  `trap/dispatch.rs` — which re-arms a timer **nothing ever arms first**. So the timer never fires,
  `mtime` is never read, and the facility sits one `unsafe` read away, unused. The kernel is
  deliberately tickless; what is missing is not the hardware but any interface over it.
- **The consequence, which is the defect.** A service that waits on a device cannot say "wait up to
  N milliseconds". `fjell-storaged`'s `do_io` substitutes **a count of 500,000 `sys_yield` rounds**
  and, when the count expires, prints `storaged: io timeout …`. **The name claims a property the
  code does not implement**: nothing in that bound is a duration, and the same count stands for very
  different amounts of elapsed time depending on what else is runnable. A reader of that line — or
  of the `WRITE_ERR` it causes — is told the device took too long, when what happened is that a loop
  ran out of turns. That is the design bar's second clause failing on the operator's screen, and it
  is the same class as E-105's `block write ok`: a message that asserts more than the code knows.
- **Why the ABI half is ACCEPTED and not OPEN.** No live result is wrong beyond what E-104 already
  tracks, and the substitution is bounded rather than open-ended: where it fires the count outlasts
  about a second of wall time, from E-104's throttle controls (and **those figures are derived from
  the throttle rate, not measured latencies** — see E-104). So the behaviour is bounded and
  understood even though its name is wrong. The remedy is an **ABI addition**, and an ABI item is
  forever — this project retired syscall number 120 rather than reuse it. It must be designed on its
  own merits and not under a cut.
- **But the misleading word is not deferred with it, and that is a correction to this entry's first
  disposition.** The ABI needs design; **the line's text does not.** Leaving `io timeout` in place
  until 0.42 would be choosing to keep a message the project knows misleads, when the fix costs one
  string in one service and no ABI at all — and the design bar gives that clause equal weight with
  correctness. It already misled its own author: RFC-0.41-006 R7 was written because the architect
  read that word as a duration. **Required for 0.41:** the line says what the code did — the round
  count, named as a count — and `v1-limitations.md` row 18 follows it.
  - **Sequenced, not immediate.** That line is the instrument E-104's hunt depends on, and
    rewriting it mid-hunt changes the thing being measured; it also moves `fjell-storaged.bin`, so
    the repro baseline is re-recorded in the same commit. It lands **after the hunt concludes and
    before the 0.41.0 cut**. Checked rather than assumed: **no judge or expected-marker file matches
    `io timeout`** — the live consumers are the service, its prebuilt, this register, the
    limitations page and the hunt script — so the rename has no gate consequence beyond the
    baseline.
- **What closing it needs.** A decision, on its own line, about whether Fjell offers user space a
  notion of time at all, and if so what: a monotonic duration source read from `mtime` with the
  platform's timebase frequency, capability-gated or deliberately not, with the covert-timing
  channel that grants every task weighed explicitly. **Two shapes are already refused** (recorded in
  RFC-0.41-006's fourth amendment): publishing the audit ring's trap counter as ABI, because it is
  not a clock and would be read as one; and returning it in `sys_yield`'s unused `a1`, because that
  makes a counter a side effect of yielding and changes a shipped item's meaning. Whichever shape is
  chosen, `do_io`'s bound and the word "timeout" in its line must then say the same thing.
- **Status:** **ACCEPTED**, `0.42`. Recorded in `docs/src/releasing/v1-limitations.md` row 18.
- **Resolution:** ~~**ACCEPTED**, `0.42`~~ → **CLOSED** by **RFC-0.42-002**.

  > **Closed by RFC-0.42-002, 2026-11-10.** `sys_clock_now_ns` (syscall **113** — `120`
  > stayed retired) returns a monotone nanosecond counter, capability-gated on a new `Clock`
  > kind and `CapRights::CLOCK_READ` at bit 31, **in neither rights aggregate**, granted by
  > name to `storaged` alone. Neither refused shape was taken. **The design turned on a
  > separation the entry had not drawn:** the kernel's timer machinery was already written and
  > wholly dormant, because `enable_interrupts()` — the only function setting `STIE` — has
  > zero callers; reading a counter needs no interrupt, so the line exposes the counter and
  > **leaves `STIE` masked**. One premise of the RFC was wrong and the implementer said so:
  > the counter was *not* already readable, so they used the `time` CSR with `mcounteren` bit
  > 1 (TM) only. **What this does not give is blocking on time**, which needs the interrupt
  > plane; `v1-limitations.md` row 18 says so.

## E-113 — every GitHub action but `checkout` targeted the removed Node 20 runtime, and one action was pinned at two majors at once

- **Found 2026-11-11 by the architect**, taking a 0.42 scope item that was recorded as one line.
  **The scope note was wrong about the size of it:** it named `actions/upload-artifact@v4` at
  `.github/workflows/ci.yml:308` and called the item cheap. Measured, the file held **seven stale
  pins across four actions** — `upload-artifact@v4` at **four** sites (308, 365, 485, 689),
  `configure-pages@v5`, `upload-pages-artifact@v4` and `deploy-pages@v4`. Recording the first grep
  hit as the whole population is the same error as the scope's "only two rights bits remain"
  (E-091's entry).
- **The sharper half is not staleness but self-contradiction.** The same file pinned
  `actions/upload-artifact` at **v4 and v7 simultaneously**: the three fuzz-job uploads (548, 590,
  599) already used `@v7`, with the *identical* input shape (`name`, `path`, `if-no-files-found`)
  as the four `@v4` sites. One file, one action, two majors, no comment anywhere saying which was
  intended.
- **The runner is the instrument, not a changelog.** Both affected jobs printed, verbatim:
  `##[warning]Node.js 20 is deprecated. The following actions target Node.js 20 but are being
  forced to run on Node.js 24: …` — naming `upload-artifact@v4` in `qemu-smoke`, and
  `configure-pages@v5`, `deploy-pages@v4` and `upload-artifact@ea165f8d…` in `pages`.
- **That third name is transitive, and it is why the Pages bump matters twice.**
  `upload-artifact@ea165f8d…` is not one of our pins — it is `upload-pages-artifact@v4`'s own
  internal dependency, pinned by SHA inside that action. `upload-pages-artifact@v5.0.0`'s changelog
  entry is literally *"Update upload-artifact action to version 7"*, so the single bump removes the
  direct and the transitive instance together.
- **Nothing was broken, and the entry says so plainly.** All four were *forced* onto Node 24 and
  every affected job passed. What makes it a defect rather than untidiness is that **Node 20's
  scheduled removal date, 2026-09-23, is already past**: the forcing is the post-removal fallback,
  so there is no further runway, and the behaviour depends on GitHub continuing to force rather
  than refuse. `upload-artifact@v4` under Node 24 additionally emits `url.parse()`'s deprecation,
  whose own text notes that **CVEs are not issued** for its vulnerabilities.
- **This was noticed once before and the note had nowhere to live.**
  `rfcs/handoffs/RFC-0.32-001-fuzzing-that-fuzzes/implementation-handoff.md:157` already said:
  *"`actions/upload-artifact@v4` beside `actions/checkout@v7` — confirm v4 is current rather than
  assume the mismatch is deliberate."* Nothing ever closed it, and the mismatch then widened from
  *two different actions at different majors* into *one action at two majors*. **A handoff is not
  an instrument** — nothing re-reads it after the line it belonged to is done.
- **Breaking changes were read, not assumed.** Each target major's release body: the Pages trio
  (`configure-pages@v6`, `upload-pages-artifact@v5`, `deploy-pages@v5`) are Node 24 plus dependency
  bumps, with **no stated breaking change and no required pairing** between the three.
  `upload-artifact@v5` is *labelled* `BREAKING CHANGE` while its own body says *"not a breaking
  change per-se"* — it is the Node 24 move; `v7` only **adds** an optional `archive` input, with
  nothing removed or renamed, which is why the four call sites' inputs are untouched. Each major
  tag was also checked to **exist and to point at the newest patch in its major** (`v6`, `v5`, `v5`,
  `v7` → 6.0.0, 5.0.0, 5.0.1, 7.0.2), because a major tag only works if the maintainer publishes
  one.
- **Fixed:** the seven pins. `actions/checkout@v7` (21 sites) is already current and was left alone;
  pins stay major tags, the file's existing style — moving to SHA pinning is a separate question
  and was not taken unasked.
- **Verified by absence, with a control.** The closing evidence is that the Node 20 warning is
  **gone from both jobs**, read from the run rather than inferred — an absence probe, so it is
  re-run at the tip, and the quoted warning above is the control that it was ever there.
  `actionlint` 1.7.12 exits 0 on the changed file; `consistency-check --all` PASS at 21 subchecks.
- **Cause, and the half that is not fixed: nothing watches action currency.** There is no
  `dependabot.yml` or `renovate.json`, and `consistency-check`'s 21 subchecks cannot test currency
  at all without network access, which the release cycle rules out on purpose (*"The gates stay
  local, and that is deliberate"*). Two remedies are **proposed to the owner and are that decision,
  not this entry's**: a local subcheck for the *contradiction* rather than the currency — one action
  must not be pinned at two majors in one workflow, which needs no network and would have caught
  this the day it appeared — and a cut criterion for action currency shaped like criterion 10's
  toolchain-currency rule. Until one exists, the only thing standing between this and a repeat is
  that someone looks.
- **Status:** **CLOSED 2026-11-11**, milestone `0.42`.

## E-114 — four closed errata still read as live in their own entry bodies, and nothing checks the register against itself

- **Found 2026-11-11 by the architect**, noticing that E-106's body ended `- **Status:**
  **ACCEPTED**, `0.42`` while the Summary table, `v1-limitations.md` row 18 and the closing commit
  all said CLOSED. **The first guess was wrong and measuring the population corrected it:** this is
  not one stale line but **four**, and it is not a missing convention but a convention skipped.
- **The convention, read off the register rather than assumed.** A closed entry keeps its
  filing-time `- **Status:**` bullet as the dated record and adds
  `- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-…**` with a blockquote. Of the 20
  entries carrying a `Status` bullet, 12 are CLOSED in the Summary table; **eight already carried
  that Resolution bullet** (E-090, E-092, E-094, E-096, E-097, E-099, E-100, and E-104 in a prose
  variant).
- **The four that carried no closure anywhere in the body:** **E-091**, **E-098**, **E-105**,
  **E-106**. Read alone, each said `ACCEPTED` or `OPEN` about a defect the project had fixed.
  **Three of the four are this milestone's own closures and so the architect's** — E-091
  (RFC-0.42-001), E-105 (RFC-0.42-003), E-106 (RFC-0.42-002); E-098 (RFC-0.39-003) predates them.
- **Why no gate saw it, stated as the mechanism and not as a guess.** `closed-erratum-prose`
  excludes `rfcs/ERRATA.md` **deliberately** — its own scope note says the register is *"read, never
  edited: the register is the source of truth and the check consumes it."* That is the right
  decision for that check's purpose, and it has a consequence the note does not draw: **the
  register's internal agreement is checked by nothing.** Every other instrument reads the Summary
  table's status, so a body contradicting it is invisible to all of them. The two superseded-status
  bullets that *are* struck through (E-088, E-089) show the project has a mechanism for this; what
  it lacks is something that notices when the mechanism is not used.
- **Also why it is easy to skip:** closing an erratum touches **three** places — the Summary row,
  the `v1-limitations.md` row where one exists, and the body bullet. The first two have gates behind
  them (`errata-tracking`, `errata-limitations`); the third has nothing.
- **Fixed:** a `Resolution` bullet added to each of the four, in the established form, with the
  closing RFC taken from the Summary table's tracking column in every case rather than from memory
  — including E-098's, whose row states *"All three fixed by RFC-0.39-003"* with the residue split
  to E-099. **The `Status` bullets were left untouched**, because they are the disposition as of
  filing and the convention supersedes rather than rewrites them.
- **Remedy proposed, not taken here.** A `consistency-check` subcheck comparing **each entry body's
  recorded status against its own Summary row** — purely local, reading only the register, which is
  the one document every other errata gate already trusts. It is offered to the owner beside E-113's
  two proposals rather than written unasked, since it adds a 22nd subcheck.
- **Status:** **CLOSED 2026-11-11**, milestone `0.42`.

## E-115 — RUSTSEC-2026-0486 applied to `rustix` in `Cargo.lock`, published between one push and the next

- **Claim:** none — which is again the finding, as in E-053. Nothing claimed the graph was free of
  published advisories; the mechanism that checks is what spoke.
- **Found 2026-11-11 by CI**, on the run of `979dbd4`. `dependency-advisories` was green on
  `cefce90` the day before and red here **with no dependency change in between**: the advisory was
  published, not introduced. The database read was **0 days old** —
  `31cf5a8673e10d3a4d7d829ad5095f47ed419049`, updated `2026-11-11T09:37:09+01:00`, 1,453 advisories.
  This is `advisory-process.md` §7 working as written: *"found **mechanically**, not by chance."*

  | Advisory | Crate | Kind | Patched |
  |---|---|---|---|
  | **RUSTSEC-2026-0486** | `rustix 1.1.4` | unsound — *xattr functions mark unwritten bytes as initialized when given a zero-length buffer* | `>=1.1.6` |

- **Reach — narrow, and derived rather than assumed.** `rustix` arrives only through
  `tempfile` ← `proptest`, and `proptest` is reached from exactly three crates:
  `fjell-bootctl-model`, `fjell-store-model` and `fjell-proptest`. **`cargo tree -i` shows all three
  are leaves — nothing in the workspace depends on any of them.** So it reaches neither the kernel,
  nor any of the 33 prebuilts, nor either published crate (`fjell-os` and `fjell-abi` have no
  third-party dependencies at all). It is **absent from `fuzz/Cargo.lock`**, which the script checks
  separately and which reported clean.
- **No built artefact moves, so no repro baseline is re-recorded.** Checked rather than assumed: a
  dependency that reached a prebuilt would have required the baseline re-recorded in this same
  commit, and the leaf result above is why it does not.
- **Resolution:** **CLOSED**, tracked **`0.42`** — fixed the day it appeared by a patch-level
  lockfile update, nothing added or removed.

  > `rustix 1.1.4 → 1.1.6`, **exactly its patched floor**, one package and two lines of
  > `Cargo.lock`, resolved within the Rust 1.91 compatibility floor (`cargo update -p rustix`
  > reported *"Locking 1 package"*). `cargo test -p fjell-proptest` passes — 10 in `harness.rs`,
  > 14 in `verus_lemma_properties.rs` — and the three affected crates build under `--all-targets`.
  >
  > **The correct reading of this red**, as E-053 established for its own: the property-test
  > harness's temporary-file crate, not Fjell OS. A green run here was never a statement about what
  > Fjell ships, and a red one is not either.
- **What this entry cannot show, stated rather than glossed.** E-053 recorded its red **locally,
  before the fix**, and cited RFC-0.32-003 **D24** for why it was not pushed red. **D24 does not
  govern this case** — it reads *"the deliberately-red tree is not pushed"*, and this red arrived
  from upstream between two pushes rather than being made on purpose. But the local transcript is
  still the stronger evidence and **it is missing here**: reproducing it requires
  `cargo install cargo-audit --locked --version 0.22.2`, and the architect does not install tools.
  The evidence is therefore CI's own run, quoted above, and §7's two commands reproduce it for
  anyone who can install.
- **Status:** **CLOSED 2026-11-11**, milestone `0.42`.

## E-116 — the cut needs eight version strings and five more steps than it documents; the gates, not the procedure, are what keep it correct

- **Claim:** `v0-release-cycle.md`'s *"Before criterion 1 — bump the two version strings, **not
  one**"* enumerates where a release's version lives: two in `Cargo.toml`, plus the three
  crates.io logo URLs in its own later section. **Five strings.** The section exists precisely
  because the version is written in more than one place, and **E-030** records the cut where
  missing one broke the workspace.
- **Tree, observed 2026-11-11 at the 0.42.0 cut: the version lives in eight places.** The three
  the procedure never names:
  - `README.md:22` — `Current version: **<version>**`
  - `README.md:9` — the shields.io version badge, `version-<version>-blue.svg`
  - `docs/src/releasing/v1-readiness.md` — the `## Summary at <version>` heading
- **And a sixth step the procedure never names, larger than all of them: the milestone's RFCs
  move `accepted/` → `done/`.** Every cut since at least 0.35.0 has done it as an explicit
  numbered step — the 0.41.0 commit subject reads *"0.41.0 step 7: move 0.41's six RFCs
  accepted/ -> done/, links, Status lines, rfcs/README.md"* — and it is **five** tasks, not the
  four that subject implies: the `git mv`; each RFC's `**Status:** Accepted` →
  `Implemented (<version>)`; each handoff's governing-RFC **link**; each handoff's own
  `**Status:** inherited from the governing RFC (Accepted, …)` → `(Implemented, <version>)`;
  and both counts plus two tables in `rfcs/README.md`.
- **The correction this entry turns on, and it overturns its own first draft.** This was filed
  asserting *"nothing checks `README.md:22`"*. **That is false.** `consistency-check`'s
  **`version-currency`** subcheck reads `README.md` against the workspace version and fails on
  any stale mention — observed here, quoted: `README.md mentions 0.41.0, but the workspace
  version is 0.42.0`, which is how the badge at line 9 was found at all. **`readiness-summary`**
  fails on the heading (`heading says "Summary at 0.41.0"; the workspace version is 0.42.0`), and
  **`handoff-status`** fails a handoff whose Status disagrees with its governing RFC's — all
  three fired at this cut and all three were fixed because they fired.
  - *The first reading was reached by grepping the procedure and reasoning about which gate
    existed, instead of running the instrument that owns the question — `consistency-check --all`
    after a version bump, which names every one of them. That is this project's own rule about a
    text match being a hypothesis, broken by the architect twice in one day.*
- **So the defect is documentation, not enforcement — which is a sharper finding, not a milder
  one.** A reader following only the written procedure produces a tree that **four subchecks then
  reject**. The procedure is not what keeps the cut correct; `consistency-check` is. That is fine
  as a safety net and poor as a record, because the written cut is the thing handed to an
  implementer (E-039's cut was handed over exactly that way).
- **The one genuinely ungated residue:** a **wholly skipped** `accepted/ → done/` move. If
  nothing moves, every `Status:` still says `Accepted` and agrees with every handoff, and
  `doc-counts` checks the five counts against the folders *as they are*, so RFCs left in
  `accepted/` keep them self-consistent and **nothing fires**. Only a *partial* move is caught.
- **Resolution:** **CLOSED**, tracked **`0.42`** — all eight strings bumped, step 7 performed in
  full with its five tasks, and **all of it written into the procedure**, naming for each
  omission the subcheck that catches it and the one case that none do. Two stale line pointers in
  the neighbouring section were corrected with it (`Cargo.toml:153` → `:187`,
  `crates/fjell-os/Cargo.toml:14` → `:15`), each confirmed against the tree rather than
  renumbered by eye.
- **Status:** **CLOSED 2026-11-11**, milestone `0.42`.
- **The residue is narrowed, not closed — added 2026-11-12 after RFC-0.43-004.** This entry's one
  ungated case was a **wholly skipped** `accepted/` → `done/` move. `cargo xtask rfc promote
  <version>` now performs all five tasks as one all-or-nothing operation, refusing on any of a
  dozen preconditions and putting everything back if a write fails mid-apply. **But nothing gates
  that the command was run**, so the wholly-skipped case is now *unlikely* rather than *detected*,
  and `v0-release-cycle.md`'s step 7 says so in those words.
  - **What the tool does close is the failure that actually happened.** `a130ace` committed three
    renames with none of their `Status:` edits, because `git mv` stages the rename the moment it
    runs and the edits come after. The tool **never touches the index** — plain rename, then it
    prints the changed paths for explicit staging — so there is no state in which the index shows
    a rename whose edits are missing. Demonstrated: after a real run nothing was staged and
    `git status` showed `M`/`D`/`??`; staging exactly the printed list left `0` `RM` entries.
  - **Validated against this project's own history rather than only against tests:** promoted on a
    worktree of `a130ace^` and compared to the hand-performed cut — RFCs and handoffs
    byte-identical, `rfcs/README.md` identical but for three hand-written summary cells. That
    comparison caught a bug no unit test had: the Implemented section's closing rule is the *last*
    `---` before the next heading, not the first.

## E-117 — `capability-topology` checks nine fewer declarations than exist, and its slot-0 exclusion rests on a fallback RFC-0.41-002 deleted

- **Claim:** `capability-topology` (RFC-0.35-001 R3/R4, E-072) exists so that *"a service's own
  CSpace declaration and the kernel's install must agree"*, and its module doc states the
  principle it was revised to serve: **"The universe is discovered, not enumerated"** — because a
  hand-maintained list *"would be a third independent declaration of the topology"* and a twelfth
  instance *"would simply not appear in it"*. A planted `CAP_ARCH_PROBE_12TH` passing silently
  against the old enumerated list is recorded there as the review finding that forced the rewrite.
- **Tree, observed 2026-11-12.** The universe is discovered **within one directory**:
  `const SERVICES_DIR: &str = "crates/services"`. **The driver crates live in
  `crates/drivers/`**, so `fjell-driver-uart` and `fjell-driver-virtio-net` are outside the scan
  entirely. **Nine of the nineteen `const … CapHandle(<slot>)` declarations in the tree are
  invisible to the instrument built to check them** — and a constant planted in `crates/drivers/`
  would pass silently, which is the same defect the rewrite was for, on a different axis.
- **One of the nine is wrong, and wrong twice.** `fjell-driver-virtio-net/src/main.rs:58` declares
  `const CAP_MMIO: CapHandle = CapHandle(0)` under a header saying `slot 0 — MmioRegion (device
  registers)`.
  - **No slot-0 install reaches it.** The single `install_raw(0, …)` in `spawn.rs` is fed by a
    `match image_id` with arms for eighteen images and `_ => None`; **`DRIVER_VIRTIO_NET` has no
    arm**, so it gets nothing in slot 0.
  - **And the kind is wrong even if it did.** That site installs `CapKind::Endpoint`, not
    `MmioRegion`. MMIO capabilities install at **`31 + region_idx`**; virtio-net's region is 3, so
    its slot is **34**.
  - **`driver-uart` is the worked precedent and is correct:** `CAP_MMIO = CapHandle(32)` for
    region 1 — *and it uses it*, in `sys_mmio_map`. virtio-net never uses its own, which is the
    only reason the error has never fired. Its `CAP_INIT_EP = CapHandle(0)` **is** right, because
    `DRIVER_UART => Some(9)` is one of the eighteen arms.
- **The second half, and the more interesting one: the slot-0 exclusion's stated reason is false.**
  The module excludes slot 0 *"for every service"* and gives this justification: *"every image's
  own identity endpoint, installed unconditionally for every `image_id` by `spawn.rs`'s `_ => 0`
  fallback arm"*. **That fallback does not exist.** `spawn.rs:327` records its removal in its own
  words — *"`_ => 0`: twenty images pointed at one object, each with SEND"* — and RFC-0.41-002 R3
  replaced it with `_ => None`: *"An image without a dedicated arm gets no capability in slot 0."*
  - **The mechanical half of the exclusion still holds**: the install is inside a `match`, and the
    module's `image_block_installs_slot` reads `if image_id == …` blocks, which it cannot name. So
    the exclusion is not *unfounded* — it is **justified by a sentence that is no longer true**.
  - **What changed is the consequence.** Before RFC-0.41-002 a declared slot 0 *could not be
    wrong*, because every image got one; excluding it cost nothing. Now an image without an arm
    gets nothing there, so a declared slot 0 **can** be wrong — and two declarations sit in
    exactly that position unchecked: virtio-net's (wrong, above) and
    `fjell-secure-transportd`'s `CAP_SESSION = CapHandle(0)`.
  - **`CAP_SESSION` is *not* a defect**, and this entry says so because the 0.41 review record's
    phrase *"never installed"* was carried into two scope documents as "false declaration" and is
    withdrawn: the service's own header says it *"Receives a `Session` cap from `netd` via
    cap-broker"*, so slot 0 is where a **runtime-delivered** capability arrives, and cap-broker's
    `SxtSession = 9` is a `ResourceClass` discriminant, not a slot. It belongs in `WAIVERS` with
    that reason once slot 0 is checked — which is the point: a waiver with a reason is the
    instrument's own designed answer, and today the slot cannot even reach it.
- **A third declaration — and it is *not* a defect. This bullet replaces one filed hours earlier
  that said it was.** `spawn.rs:932` installs `proxy-text`'s slot 2 as `CapKind::Endpoint` with
  `object_id: 0` and `SEND | REPLY | INSPECT`. The first version of this entry called that *"a
  send capability to an object with no possible receiver: it can never deliver"* — **fiction in a
  state machine**, in the design bar's words. **That was wrong, and the mistake was not reading
  what the slot is for.**
  - **It is not a send path. It is an introspection subject.** The install's own comment says so:
    slot 2 is a capability *"that proxy-text introspects via `sys_cap_inspect` to obtain its OWN
    kernel-verified rights, rather than self-asserting a bitmask"*, and *"INSPECT must be included
    on **this** capability itself"* because RFC 049's `sys_cap_inspect` checks
    `cap.rights.contains(INSPECT)` on the inspected capability. `proxy-text` uses it exactly that
    way, at `main.rs:44`.
  - **`object_id: 0` is immaterial to that purpose**, checked rather than assumed:
    `cap/syscall.rs:185`'s `sys_cap_inspect` resolves the slot, checks the lease and the `INSPECT`
    right, and returns `(kind, rights, badge)`. **It never dereferences the object.** The
    `SEND | REPLY` bits are the *content being demonstrated*, not an intent to send.
  - **So one of the three "pre-existing false declarations" is real, not three.** That phrase
    originated in the 0.41 line's review record and was carried unexamined into the 0.42 scope,
    the 0.43 scope, and the first version of this entry — four documents. Only virtio-net's is a
    defect; `CAP_SESSION` is a runtime-delivered slot needing a waiver; proxy-text's is correct and
    documented at both ends. *The residue worth a reader's notice is cosmetic: a capability whose
    object designation is meaningless for its purpose reads, at a glance in `spawn.rs`, like a send
    path — and both the install comment and the service header already say otherwise.*

- **Why this is one erratum and not three declaration fixes.** All three declarations were noted
  before 0.41, listed as unverified candidates in the 0.42 scope, and survived a milestone whose
  stated subject was the measuring apparatus. They survived because **the instrument that owns
  this exact class could not see two of them and does not judge the third's predicate.** Fixing
  the declarations and leaving the instrument is the shape **E-113** records — a handoff asked
  someone to confirm a pin and nothing re-read it. The design bar's first clause rules here: no
  mechanism kept because removing it is awkward, and the smaller diff is to repair the instrument
  once rather than to chase instances it will keep hiding.
- **Status:** **OPEN**, scheduled to **0.43** (the scope's 0.43-003, reshaped by this entry from
  "three declarations" to "the instrument, and then the declarations fall out of it").
- **Resolution:** ~~**OPEN**~~ → **CLOSED** by **RFC-0.43-002**.

  > **Closed by RFC-0.43-002, 2026-11-12.** Discovery now walks every `.rs` under `crates/` at any
  > depth, attributes each hit to its crate and then to an `ImageId` read from `service.rs`, and
  > **fails rather than skips** on a declaration in a crate that is not a spawnable image — so the
  > nine declarations in `crates/drivers/` are inside the universe and `SERVICES_DIR` is gone. Slot 0
  > is **judged** from the `ep_obj` arms instead of excluded, and the stale sentence about a `_ => 0`
  > fallback is deleted. **The implementer had to go beyond R2** and attribute the
  > `mmio_regions_for_service` table as well, with the base read from the install rather than
  > restated — without it `driver-uart`'s correct `CapHandle(32)` would have been reported as a
  > defect or waived falsely. **The control is the proof:** with a constant planted in
  > `crates/drivers/`, the old instrument reported `PASS … 7 checked` and the new one names it —
  > the same silent pass that forced this module's rewrite, on the axis this entry identified.
  > `capability-topology: PASS (10 installed, 2 waived to a named line, 12 checked)`, both waivers
  > printing their reasons. **R3 was superseded** rather than applied: RFC-0.43-003 deleted the
  > declaration there was to correct.

## E-118 — `driver-virtio-net` is spawned every boot, exits at its first capability-bearing syscall, and prints four lines of device work it never did

- **Found 2026-11-12.** Layers 1 and 2 by the implementer of RFC-0.43-002, from the widened
  `capability-topology`; layer 3 by the architect, checking their evidence against the crate.
- **Layer 1 — six declarations, no installs.** `fjell-driver-virtio-net` declares
  `CAP_MMIO(0)`, `CAP_DMA_RX(1)`, `CAP_DMA_TX(2)`, `CAP_IRQ(3)`, `CAP_NETD_EP(4)` and
  `CAP_SMGR_EP(5)`. **`spawn.rs` installs none of them.** `DRIVER_VIRTIO_NET` has no arm in the
  `ep_obj` match, so slot 0 is empty; it appears only in `mmio_regions_for_service`, whose install
  lands at `31 + region_idx` — region 3, so slot **34**, not 0. This is **E-117**'s blind spot
  showing what it was hiding, and it is why the RFC predicted one defect here and the instrument
  found six.
  - **The header's explanation is false.** `main.rs:52` says *"devmgr installs capabilities into
    these CSpace slots before starting the driver"*. `devmgr` prints
    `devmgr: registered virtio-net` and installs nothing, and `sys_cap_install` has no dispatch
    arm. Nothing has ever installed these.
  - **Slot 5 is wrong in a second way:** `CAP_SMGR_EP` names the service-manager ready endpoint,
    which is installed at `SERVICE_READY_SEND_SLOT = 20` for every service. Installing at 5 would
    not have fixed it — RFC-0.36-001 already applied slot 20 to `secure-transportd`.
- **Layer 2 — the image is spawned every boot and dies.** `init` starts it; `main.rs:146` calls
  `sys_irq_bind(CAP_IRQ)` on slot 3, fails, and `sys_exit(1)`s. Slots 4 and 5 are used after that
  point and are unreachable; slots 1 and 2 are `#[allow(dead_code)]` and read nowhere. So the
  driver has **never worked**, on any boot, since it was added.
- **Layer 3 — and before it dies it asserts four things that did not happen.**
  **`sys_mmio_map` is never called in the crate.** `CAP_MMIO` is declared at `main.rs:58` and used
  nowhere. Yet the console, on a real `audit` boot (`tests/qemu/artifacts/audit/serial.log`,
  2026-11-11), carries:

  ```
  driver-virtio-net: device descriptor loaded
  driver-virtio-net: legacy mode (no VIRTIO_F_VERSION_1)
  driver-virtio-net: features negotiated
  driver-virtio-net: rx queue initialised
  ```

  **The device's registers were never mapped**, so no descriptor was read, no features were
  negotiated and no queue was initialised against hardware. These are `sys_debug_writeln` calls at
  lines 99, 122 and 143 standing in for work the code does not do. This is **E-105's class
  exactly** — *a message that asserts more than the code knows* — and it is the design bar's second
  clause failing on the operator's screen, which that bar gives equal weight to correctness.
- **Why no tier is red.** `TEST:V0.4-NET:PASS` is emitted **four times in the same boot by
  `netd`**, which reaches its own exit without needing the driver. The marker names the v0.4 net
  path; a reader of that tier cannot tell the driver died in it. **This is not a new gate defect** —
  the marker is `netd`'s and says what it says — but it is why eight console lines of a failing
  driver have sat in retained logs unexamined.
- **What closing it needs, and the order matters.** The fix for layer 3 is **not** a capability: a
  driver that has not mapped its device must not print that it has, and that correction is
  available immediately and independently. The fix for layers 1 and 2 is a **capability grant to a
  driver** — two `DmaRegion`s, an `Interrupt`, an `Endpoint`, and slot **20** for the ready send —
  which is authority and architecture, and is `0.43-003`'s subject. **`CAP_MMIO` → 34** rides with
  it, derived as `31 + 3` against `driver-uart`'s correct `CapHandle(32)` for region 1.
  **Slots 1 and 2 are deleted rather than installed or waived** (RFC-0.35-002's settled treatment
  of a dead declaration).
- **Refused as a disposition: waiving slots 3–5.** `WAIVERS` means *"slots this line does not
  install"* — a decision about authority a component **does not exercise**. These are exercised,
  and their absence stops the image, so a waiver would make `capability-topology` report the
  topology consistent over a driver that cannot start. The implementer proposed it, said in the
  same breath that *"a waiver pointing at nothing is the instrument talked out of its finding"*,
  and declined to write the reasons without an erratum id. The architect refused the mechanism:
  an erratum makes a finding recorded, it does not make a waiver's claim true.
- **Status:** **OPEN**, scheduled to **0.43-003**.
- **Resolution:** ~~**OPEN**~~ → **CLOSED** by **RFC-0.43-003**.

  > **Closed by RFC-0.43-003, 2026-11-12.** The image is a **44-line stub** that prints
  > `driver-virtio-net: registration stub, not wired to the device` and exits 0, matching
  > `driver-virtio-blk`. All six declarations are gone, so layer 1 has nothing left to be wrong
  > about; it no longer reaches an uninstalled slot, so layer 2 is gone; and the four assertions of
  > unperformed device work are gone, which was layer 3. **The crate collapsed rather than being
  > trimmed**, on the implementer's reading that every remaining statement was a transition with no
  > device behind it, a queue posting buffers at a hard-coded *"placeholder QEMU PA"*, or a
  > negotiation over a compile-time constant — *"keeping a skeleton would be keeping the claim"*.
  > The MMIO region grant is removed from **both** stub drivers; `storaged`'s region 3 is untouched
  > and shown still doing its I/O with identical `TEST:` marker sets.
  >
  > **Two notes for a later reader.** The `src/core/` library (1,293 lines, 270 of them tests) is
  > **kept deliberately** — unlinked, no other crate depends on it, its tests its only consumer —
  > because it is the substance a real driver line would otherwise rewrite, and its fate is tied to
  > that milestone rather than left to drift. And **this entry's "four times per boot" is the
  > after-state**: `check_smoke_pass` re-emits every milestone marker on each task exit once `netd`
  > has exited cleanly, so the count tracks task exits, not what passed. Judges test marker
  > *presence*, so nothing gated moved — verified independently at review.
- **A document had claimed the opposite since 0.37, and criterion 8 found it at the 0.43.0 cut.**
  `v1-limitations.md`'s E-082 account states that this image *"is also not one of these"* — not an
  early-exit stub — because *"it has no `sys_exit(0)` anywhere, and `service_main` reaches a real
  `loop { sys_irq_wait(...) }` after binding its IRQ"*. **It never bound its IRQ**: the call was
  made on a slot nothing installed and failed on every boot, so that loop was never reached, and
  `IRQ bind failed` was already in retained artefacts going back to **2026-07-31** — before the
  sentence was written.
  - **The judgement was read off the source's structure rather than from a boot**, which is this
    project's recurring failure in its sharpest form: the structure was real (the loop exists
    after the bind) and the behaviour was the opposite (the bind never succeeded).
  - **And it inverted a comment that was accidentally right.** RFC-0.37-002 deleted the crate's
    top comment for *"independently and falsely"* claiming an early exit "by design". The image
    did exit early — **not by design but by failure** — so the comment was wrong about the reason
    and right about the behaviour, and the correction removed the true half.
  - Annotated rather than rewritten, since the account is a dated record of what RFC-0.37-002
    concluded; what is added is that it was false when written.

## E-119 — `verus-setup.md` carried its own copy of the pinned versions, two upgrades stale, and E-109's remedy was never applied to it

- **Claim:** `docs/src/assurance/verus-setup.md` carried a section headed **"### Pinned version"**
  listing the prover, the rustup channel and z3 — in the document a contributor installs Verus
  from.
- **Tree, observed 2026-11-12** at RFC-0.43-001 Amendment 1's review. All three figures were wrong:

  | line | said | was |
  |---|---|---|
  | `verus:` | `release/0.2026.05.24.ecee80a` | `release/0.2026.11.02.8bf68ee` — **two pins** behind |
  | `toolchain:` | `1.95.0 … (separate from Fjell's 1.91)` | Verus requires `1.99.1`; **Fjell's channel is 1.98.1** |
  | `z3:` | `4.12.5 (bundled in the release asset)` | `4.16.0` |

  **"Fjell's 1.91" is the same stale figure `TOOLCHAIN.lock`'s own comment was corrected for** — the
  identical wrong number, in a second document, surviving the correction of the first.
- **This is E-109's defect in a page E-109 never reached.** That erratum was *"the setup document
  called the release-blocking prover optional, and its recipe installed a retired one"*, and **its
  fix was structural, not a version bump**: the page stops carrying a copy at all, because the
  pinned version and the install route live in `verification/verus/TOOLCHAIN.md`. E-109 names
  `docs/src/internals/local-development.md`. **Nobody asked whether a second page had the same
  copy**, and one did.
- **The implementer judged it historical and left it; that judgement is overturned.** They flagged
  it rather than editing it, which was right — the page is the architect's — and described it as
  *"a historical block I did not edit"*. A block under the heading "Pinned version", in a setup
  guide, is **what a reader installs from**. It is a live claim.
- **Amendment 1 made it bite harder, which is why it surfaced on that line.** R8 makes both pins
  block in **every** mode. Before, a contributor who installed the version this page named would
  have got a warning and a run; now they get a hard refusal with no conformance fallback. The page
  would have sent them to install exactly the prover the gate refuses.
- **Why no gate caught it.** `toolchain-declarations` checks the *Fjell* channel against
  `rust-toolchain.toml` across instruction files; the Verus pin is not the Fjell channel and lives
  in `TOOLCHAIN.lock`, which no doc-facing subcheck reads. `version-currency` compares `README.md`
  to the workspace version, not a prover release. So the figures were in no instrument's scope —
  the same gap in a different direction from **E-117**'s.
- **Resolution:** **CLOSED 2026-11-12**, tracked **`0.43`** — by **E-109's own remedy**, applied
  where it had not been: the block is replaced by a statement that this page does not carry the
  pinned versions, pointing at `TOOLCHAIN.lock` and `TOOLCHAIN.md`, and naming both errata so the
  next person to consider adding a copy reads why there isn't one. **One place for the figures, so
  there is no second place to go stale.**
- **Status:** **CLOSED 2026-11-12**, milestone `0.43`.

## E-120 — `attestd`'s export replies "done" having sent nothing, and its chunk constant is used nowhere at all

- **Found 2026-11-15 by the architect**, scoping 0.44 — by reading **E-087** on the merits for the
  first time (it had been carried as a title since 2026-10-19) and noticing that
  `fjell-service-api` declares a **second** `EXPORT_CHUNK`/`EXPORT_DONE` pair.
- **Claim:** `fjell_service_api::attestd` declares `EXPORT` (`0x316`), `EXPORT_CHUNK` (`0x317`) and
  `EXPORT_DONE` (`0x318`), under the doc comment *"Export attestation record (PlainText
  projection)"* — a chunked export of the attestation record.
- **Tree, observed 2026-11-15.** The handler is **one line**
  (`fjell-attestd/src/main.rs:401`–`:403`):

  ```rust
  proto::EXPORT => {
      reply(proto::EXPORT_DONE);
  }
  ```

  - **`EXPORT` (0x316) has two occurrences tree-wide** — its declaration and that arm. **No caller
    has ever existed.**
  - **`EXPORT_CHUNK` (0x317) has one occurrence tree-wide: its declaration.** It is used by
    nothing, **not even by the handler that would send the chunks it exists for.**
  - So the reply is `EXPORT_DONE` over an export that sent **zero chunks** and **zero bytes**.
- **This is strictly worse than the instance already on record.** E-087's `measuredd` export at
  least replies one `EXPORT_CHUNK` carrying a sequence number before `EXPORT_DONE`; this one sends
  no chunk at all. Both are the same defect: **a declared export that reports success having
  transferred nothing**, which the design bar's second clause rules out on its own — a caller
  cannot distinguish "exported, nothing to send" from "not implemented".
- **Why it was not found with E-087, and the shape is familiar.** E-087 was found by reading
  `measuredd`'s handler; **nothing then asked whether another service declared the same protocol
  shape.** That is the axis-blindness of **E-117** (an instrument that searched one directory) and
  **E-119** (a remedy applied to one page of two) — a correct finding, scoped to the instance that
  produced it. The register now holds two instances of one class, and **neither was found by an
  instrument**: both were found by a person reading a handler.
- **What closing it needs — E-087's plan applies verbatim, and the two should be decided together.**
  Either the export works, accumulating real content across chunks as `fjell-storaged`'s
  `WRITE_BEGIN`/`WRITE_CHUNK`/`WRITE_COMMIT` does — the pattern `fjell-service-api`'s own ABDD note
  names as the model — or the three constants and the arm go the way `AUDIT_QUERY` went in
  **RFC-0.35-002**, with the decision recorded. Deciding one and leaving the other would repeat the
  mistake that produced this entry.
- **One thing a reader should not conclude.** The attestation record itself is real and is exercised
  elsewhere (`GENERATED`, `VERIFY_LATEST`). What is hollow is the **export path**, and no live
  result depends on it, because nothing calls it.
- **Status:** **ACCEPTED**, `unscheduled` pending the owner's 0.44 decision; proposed there beside
  **E-087** as one line covering both.
- **Resolution:** ~~**ACCEPTED**, `unscheduled`~~ → **CLOSED** by **RFC-0.44-001**.

  > **Closed by RFC-0.44-001, 2026-11-15.**
  > `attestd`'s `EXPORT`/`EXPORT_CHUNK`/`EXPORT_DONE` and the one-line arm are **deleted**;
  > `0x316`–`0x318` are retired, not reassigned. **The reason is not that nothing called it** — that
  > was the reasoning this entry's own scoping had to withdraw. It is that once the consumer was
  > identified, it wants **32 bytes**: `fjell-diag-format`'s `last_attestation: Digest32`, which a
  > single reply carries in four words. A chunked export of the dozen-field record is wanted by
  > nobody.

## E-121 — ~~`attestd`'s whole request surface is unreachable~~ → **no *bundle* could ask**: the title's claim was false

- **RETRACTED IN PART, 2026-11-15, at RFC-0.44-001's review, by the implementer of that line.**
  **This entry's central claim was wrong and is withdrawn before anything else is read.** It said
  `attestd` *"cannot be asked for anything"*, that *"no `install_raw` anywhere targets
  `object_id: 3`"*, and that its `GENERATE` arm's line *"has never been printed by any boot"*.
  - **`crates/fjell-kernel/src/main.rs` installs slot 4 → `object_id: 3`, `CapRights::CALL`, into
    `init`'s CSpace** (comment: `// attestd (ep id=3)`), and `init`'s M8 step 5 sends `GENERATE`
    and `VERIFY_LATEST` through it. A real `audit` boot carries `attestd: record generated (v2)`,
    `M8: attestation record generated`, `M8: attestation verified`. **Every boot.**
  - **How the error was made, because it is the error this entry was about.** The architect
    enumerated every endpoint install **in `spawn.rs`** and wrote it up as *every endpoint
    install*. `init` is not spawned through `spawn.rs` — and `capability-topology`'s own module
    doc says so: *"`fjell-init`, entirely — `init` is spawned directly in
    `crates/fjell-kernel/src/main.rs`, never through `spawn.rs`'s per-image blocks this module
    reads."* That sentence had been read in full three days earlier, while analysing **E-117**.
    So this entry committed, inside a finding about axis-blindness, the same axis-blindness:
    **a complete enumeration of one file presented as a complete enumeration of the system** —
    E-117 was one directory, E-119 one page of two, this one file of two.
- **What was true, and what the line was built on.** **No `diagnosticsd`, and therefore no
  diagnostic bundle, could ask.** `fjell-diag-format`'s `last_attestation_available` was
  *"permanently `false` today"* for exactly that reason, and `builder.rs` declined the value as a
  parameter *"on purpose. Nothing in [the tree] queries a real last attestation."* And
  `ATTESTD_EP_OBJECT` was a bare literal `3` in `spawn.rs`'s arm, unlike the five named endpoint
  objects beside it.
- **Why no instrument caught the narrow truth either.** `capability-topology` compares a service's
  own declared `CapHandle` slots against the installs — *"does this service get what it says it
  needs?"*, never *"can this consumer reach that producer?"* A bundle field documented as
  permanently false satisfies every check in the tree.
- **Resolution:** ~~**ACCEPTED**, `unscheduled`~~ → **CLOSED** by **RFC-0.44-001**.

  > **Closed by RFC-0.44-001, 2026-11-15.** `ATTESTD_EP_OBJECT` is a named constant used by
  > `spawn.rs`'s arm, the kernel's allocation assertion and `init`'s own install; `diagnosticsd`
  > holds `CAP_ATTESTD_EP` at slot 5 as a **`CALL`-only** capability; and a digest query
  > (`LATEST_DIGEST` → `LATEST_DIGEST_REPLY` | `NO_RECORD`) lets the bundle obtain the last
  > record's `Digest32`. `last_attestation_available` now reads `true` **because something
  > obtained the value**, which E-076's rule requires. `capability-topology` reports 13 judged
  > slots, naming `DIAGNOSTICSD slot 5 CAP_ATTESTD_EP: installed`.
  >
  > **The implementation went past the requirement in the way that matters:** `attestd`'s state
  > became a single `Option<Digest32>`, replacing a `bool` plus a digest that was `ZERO` on
  > signing failure — **two variables that together could present a zero digest** — and
  > `BundleBuilder` takes the `Option`, so digest and availability are one value. **E-076's defect
  > is now unrepresentable rather than guarded against.**

## E-122 — the v0.4 network plane is three non-functional images, one of them published as working, and no test environment has ever presented a NIC

- **Found 2026-11-15 by the architect**, answering the owner's question about what the virtio-net
  driver decision actually covered. The decision turned out to be wider than the driver, and the
  foundation turned out to be missing.
- **Claim:** `docs/src/external-design/services.md` publishes the three v0.4 images by capability —
  `netd` *"Packet/session routing"* (FR-SVC-001), `secure-transportd` *"Authenticated control-plane
  channel"* (FR-SEM-004) — and a separate bullet names *some* of them as stubs: *"Some services are
  smoke-test stubs at v1.0 (`netd`, `driver-virtio-net`, and others signal ready and exit by
  design)"*.
- **Tree and a real `audit` boot, observed 2026-11-15. All three are non-functional:**
  - **`driver-virtio-net`** — a 44-line stub since RFC-0.43-003 (**E-118**), correctly described.
  - **`netd`** (206 lines) — prints `starting`, `session table initialised`, then exits before its
    event loop. Named in the stub bullet.
  - **`secure-transportd`** (273 lines) — prints `starting`, `ready`, then **`handshake failed`**,
    on every boot. **Corrected 2026-11-15: this entry and row 25 attributed that to the undelivered
    session capability, and that was the wrong mechanism.** The release build's
    `perform_tls_handshake` (`main.rs:146-160`) **returns `Err(HandshakeFailed)` unconditionally**
    — *"Full implementation in v0.7.3 (RFC-v0.7.3-001); for now fails closed"* — so it fails **by
    construction**, and no capability would change it. The undelivered `CAP_SESSION` (**E-123**) is
    a second, independent gap, and the stub's documented step 1 reads a **`sys_net_recv` that exists
    nowhere in the tree**. **It is published as an *"Authenticated control-plane channel"* and is NOT in
    the stub bullet.** That is the same overclaim `driver-virtio-net`'s row carried until
    RFC-0.43-003 corrected it — in the row directly below it, left standing.
- **The foundation: the machine has no network device, and never has.** The harness builds one argv
  (`qemu_run.rs`): `-machine virt -bios none -nographic -kernel … -drive file=…,id=hd0 -device
  virtio-blk-device,drive=hd0`. **There is no `-netdev` and no `virtio-net-device`**, and no
  profile adds one — **every** `extra_args` in `tests/qemu/profiles/*.toml` is `[]`, and
  `netdev`/`virtio-net` appear nowhere in that directory.
- **What that explains, and it is the part worth keeping.**
  - **E-118's fiction was doubly fictional.** `driver-virtio-net` printed *"device descriptor
    loaded"*, *"features negotiated"* and *"rx queue initialised"*; E-118 recorded that it never
    called `sys_mmio_map`. **Even had it mapped, there was nothing at the virtio-mmio range to
    map.**
  - **`netd` exiting "by design" and the handshake failing are consistent, not independent
    defects.** There is nothing to route and no transport underneath.
  - **`driver-virtio-net`'s `src/core/` — 1,293 lines, 270 of them tests — has never executed
    against a device.** RFC-0.43-003 kept it deliberately, with its fate tied to the driver
    decision; this entry is why that decision could not be made on the code alone.
- **Why no instrument catches any of it.**
  - **Nothing compares a `services.md` capability row against what its image does.** That table is
    prose; `summary-completeness` checks pages are reachable, `doc-links` that links resolve, and
    neither reads a row against a boot. It is how `driver-virtio-net`'s row survived until a person
    read it.
  - **Nothing checks that a declared device driver has a device.** `capability-topology` asks
    whether a service receives the capabilities it declares — and an image can declare, receive and
    still face no hardware.
  - **The plane's state is in no limitations row and no readiness row.** The only mention in
    `v1-limitations.md` is one clause inside a footnote about a receiver reading `0`; the readiness
    matrix has no network row at all. So the project has never published that it has no working
    network.
- **What closing it needs — and the order is the finding.** The owner has ruled that *"an OS without
  networking is useful"* is not a position they hold, so the plane is **in view**. But **a NIC in
  the test environment is step one**, not the driver: until the machine presents a device, anything
  built above it is indistinguishable from what 0.43 and 0.44 spent two milestones deleting. Then
  **who drives it** — the tree answers this for storage, where `storaged` drives the device itself
  and `driver-virtio-blk` is a 14-line stub, so a driver *image* for the NIC would be the opposite
  pattern and is an architecture decision. Then the authority E-118 lists (two `DmaRegion`s, an
  `Interrupt`, an `Endpoint`, the ready slot), then `netd`'s loop and `secure-transportd`'s session
  delivery, which cap-broker's `SxtSession` class exists for and which **E-121**'s waiver records as
  *"not live yet"*.
- **Immediately, and independent of that milestone:** `services.md` stops publishing
  `secure-transportd` as a working channel. That is corrected with this entry.
- **Narrowed 2026-11-18 by RFC-0.45-001 (`629acda`), at the 0.45.0 cut — step one is done, and this
  entry's title is now half false.** **A test environment presents a NIC.** The `net` profile
  attaches `-netdev user,id=n0,restrict=on -device virtio-net-device,netdev=n0`, and the profile's
  committed `qemu-command.txt` is the evidence; `net-absent` attaches none and its own
  `qemu-command.txt` has zero occurrences of either flag. **`driver-virtio-net` is no longer a
  44-line registration stub**: it scans the eight virtio-mmio transports through one `MMIO_MAP`-only
  capability, reads `MagicValue` and `DeviceID`, and prints exactly one of *found* (measured at
  transport slot 6 under QEMU 11.1.3), *no device after all eight were read*, or *cannot scan* — the
  last being **E-118 from the other side**, and the rule is a pure host-tested predicate. So
  *"no Fjell boot has ever faced a network device"* is no longer true, and the sentence in this
  entry's own title is superseded rather than withdrawn: it was true when written.
  **What is unchanged, which is why this stays ACCEPTED:** nothing sends or receives a packet,
  `sys_net_recv` still exists nowhere, `netd` still prints `session table initialised` and exits
  before its event loop, `secure-transportd` still fails by construction, the authority E-118 lists
  beyond the MMIO mapping (two `DmaRegion`s, an `Interrupt`, an `Endpoint`, the ready slot) is still
  not taken, and `src/core/`'s virtqueue logic is still **not linked into the image** — 0.45 links
  one module from that crate, the scan predicate, and nothing else.
- **RFC:** none — the claim is in `docs/src/external-design/services.md`, not in an RFC's
  normative text.
- **Status:** **ACCEPTED**, `unscheduled` — the documentation half is fixed here, and its
  *foundation* half is **narrowed by 0.45.0** (above); the plane itself is still
  a milestone awaiting the owner's direction on what networking is *for* first: packets routed by
  `netd`, or the authenticated control plane the fleet services were built against.

## E-123 — RFC 056 is marked `Implemented`, the kernel rejects the primitive it specifies, and the broker that would call it cites a requirement that does not exist

- **Found 2026-11-15 by the architect**, scoping 0.45 — reading the capability-delivery path that
  **E-121**'s `SECURE_TRANSPORTD` slot-0 waiver points at, to size the work.
- **Claim:** `rfcs/done/056-cap-broker-capability-installation-primitive.md:5` reads
  **`**Status:** Implemented`**. The RFC specifies `sys_cap_install` as a *new kernel primitive*
  held by cap-broker alone, with `CapKind::CapInstall` and `CapRights::CAP_INSTALL = 1 << 26`, and
  shows the broker calling it to install a capability into a requester's CSpace.
- **Shipped, measured at `9d1cb26`:**
  - **`CapInstall` has no dispatch arm.** `SyscallNumber::CapInstall` has **zero** occurrences in
    `crates/fjell-kernel/src/trap/syscall.rs`. `syscall-surface` reports **36 declared / 32
    dispatched / 4 undispatched**; the four are `CapInstall`, `DmaShare`, `MmioUnmap`, `TaskKill`.
    Every call fails closed with `UnknownSyscall`, so **the primitive the RFC's title names has
    never executed**.
  - **The broker cites a requirement that exists nowhere.**
    `crates/services/fjell-cap-broker/src/main.rs:587-588` reads `// BROKER-004: make the grant
    lease-bound.` followed by `let _lease_id: u16 = 0; // lease binding for installed cap
    (simplified)` — **a discarded variable**. **`BROKER-004` is defined in no document, RFC or
    register in the live tree**; its only other occurrences are `.git-exclude/tmp/` scratch copies
    of this same file. This is **E-027's class** — a named obligation nobody built — found one
    layer in from where E-027 found it, and with no document to correct, because there is none.
  - **The kind mapping fails open.** `main.rs:594-599` ends `_ => fjell_cap::CapKind::Endpoint as
    u8`, so an unrecognised `ResourceClass` — including `SxtSession = 9`, the class
    `secure-transportd` waits on — would receive an **Endpoint capability rather than a refusal**.
    Unreachable today **only** because the install syscall is rejected. It is the `_ => 0` fallback
    class **RFC-0.41-002** deleted elsewhere and **E-117** found still cited after deletion.
- **What was already recorded, stated so this entry is not read as new where it is not.** **E-011**
  (ACCEPTED) records the doc-comments' unexecuted rights validation, the discarded `rights_bits`,
  the missing dispatch arm and the fail-closed behaviour; **E-118**'s body notes in passing that
  *"`sys_cap_install` has no dispatch arm"*. **Neither records RFC 056's `Implemented` status, the
  `BROKER-004` citation, or the fail-open fallback** — and E-011's own Resolution still says *"the
  other 8 declared-but-undispatched syscalls"*, a count that is now **3**.
- **No instrument reaches it, and this is the structural half.** `rfc-status-folder` compares an
  RFC's **status string against its folder** — that is its documented job
  (`tools/fjell-consistency-check/src/rfc_status_folder.rs:1-11`) — so RFC 056 passes it correctly
  across **229 RFCs checked**. **Nothing in the tree compares an RFC's claim to have been
  implemented against whether the mechanism it specifies runs.** `syscall-surface` prints the
  undispatched *count* at every rehearsal and names no syscall, and `capability-topology` asks
  whether a service gets what it declares, never whether the path that would deliver it exists.
- **The consumer is named, waived on every run, and failing in a live boot** — which is why this
  closes by implementing rather than deleting, the ruling **E-121** cost us the hard way.
  `capability-topology` prints `SECURE_TRANSPORTD` slot 0 as *"a capability delivered at runtime by
  cap-broker… That delivery is not live yet"* at every rehearsal — **that waiver is the evidence,
  and it is enough on its own.** *Corrected 2026-11-15: this bullet also cited
  `secure-transportd: handshake failed` as evidence that the undelivered capability is what blocks
  the channel. It is not: the release handshake returns `Err(HandshakeFailed)` unconditionally and
  would fail with the capability in hand.* The honest statement is narrower and still sufficient —
  **a declared slot with a named deliverer and no delivery path**, printed at every rehearsal.
- **Closing needs**, in this order: `CapInstall` dispatched **with the rights validation its
  doc-comment promises** (dispatching it without the check would ship the hole the check was
  claimed to close — E-011's live half); the broker's grant made genuinely lease-bound **or**
  `BROKER-004` no longer cited; and `_ =>` made a refusal. The negative cases — wrong rights, no
  `CAP_INSTALL`, unknown resource class, a revoked lease — matter more than the happy path and each
  must be shown red, because this is the most authority-bearing surface in the milestone.
- **Amended 2026-11-17, at RFC-0.45-002's review: the prescription above was necessary and not
  sufficient, and a reader following it would have shipped a worse defect than the one it names.**
  **No capability in the tree carries `CAP_INSTALL`.** It is bit 26 (`fjell-cap/src/rights.rs:68`);
  `ALL_NON_META` is `(1 << 26) - 1` (`:104`) and a test pins that it **excludes** `CAP_INSTALL`
  (`:422-423`); and **both** `CapInstall` grants confer `ALL_NON_META` — cap-broker's slot 10
  (`task/spawn.rs:985`) and `init`'s slot 27 (`main.rs:1373-1375`). So dispatching the arm with its
  promised check and changing nothing else yields **`PermissionDenied` to every caller**: a path
  that runs and refuses everyone, **which is worse than one that is never reached**, because a
  refusal reads as policy working. Granting the right where the arm requires it — and nowhere else —
  is therefore part of closing this, not a separate concern. Found by the dev team reading the whole
  path rather than the arm; the architect's own statement of this erratum had enumerated the kernel
  arm and the broker and still missed it.
- **Closed 2026-11-17 by RFC-0.45-002 (`8d5742e`), verified by the architect at the implementation
  review.** All four closing conditions above, including the 2026-11-17 amendment, were checked
  against the tree rather than against the request:
  - **Dispatched, with the rights validation the doc-comment promised.** `syscall-surface`: **36
    declared / 33 dispatched / 3 undispatched** (`DmaShare`, `MmioUnmap`, `TaskKill`). The rights
    check is `fjell_cap::install::check_install`'s check **d** — non-empty, and inside the
    installer's envelope masked to `ALL_NON_META` so `CAP_INSTALL` can never be conferred — a pure
    function with host tests, shown red by two separate mutations.
  - **`BROKER-004` is now defined**, in `cap-broker`'s own header, and satisfied: the broker creates
    a lease per grant, the kernel binds the installed capability to it, and the **real** lease id
    reaches the `DelegationRecord`. The QEMU mutation that unbinds it (`GRANT_REVOKE_KILLS_CAP`
    missing) is red on a real boot.
  - **The fail-open `_ => CapKind::Endpoint` is gone.** The class→kind `match` has no wildcard arm;
    an unmapped class replies `CAP_DENIED` with *"resource class has no installable mapping"*.
  - **`CAP_INSTALL` is granted where the arm requires it and nowhere else** — conferred at exactly
    one site (`task/spawn.rs:1041`, cap-broker slot 10, `CAP_INSTALL | ENDPOINT_ENVELOPE`) and
    required at exactly one (`cap/syscall.rs:284`). **`init`'s slot 27 is removed**, the capability
    whose comment promised a revocation that never happened.
- **Not closed by this, and carried forward rather than buried:** the kernel does not bound *which*
  `object_id` an installer may name. That is a **new** finding of the review, not part of this
  entry, and it is filed separately; RFC 056 carries a dated annotation for the three ways the
  shipped design differs from its text.
  *Narrowed 2026-11-18, the same day, by the 0.45 follow-ups (`9cdf071`): as first written this
  bullet said `object_id` "arrives in a register and is installed unexamined, with `RECV` inside the
  envelope, so `object-zero`'s invariant now rests on cap-broker's policy table rather than on the
  kernel". Two of those bounds now exist in the kernel — `check_install` refuses endpoint object 0
  (`PermissionDenied`) and an object that names no allocated endpoint (`InvalidArg`), both
  host-tested and shown red by mutation — so **`object-zero`'s invariant is a kernel refusal again,
  not a property of the policy table.** What remains is narrower and is the 0.46 item: which
  **allocated, non-zero** endpoint may be named is still the policy table's choice, because the
  installer **fabricates** a capability from an integer rather than deriving one it holds. The dev
  team pointed out that this bullet and `v1-limitations.md` row 26 both over-stated the gap by
  exactly those two bounds.*
  *Resolved 2026-11-21 by RFC-0.46-002 (`03f07c1`): **the object is no longer named at all.** The
  call names a **source capability the installer holds**, and `kind` and `object` are read from it —
  `sys_cap_install` went from five arguments to four, and `ecall5` was deleted with the fifth. So the
  gap this bullet carried forward is closed by making the field **unrepresentable** rather than
  checked, which is the third time this project has taken that route (0.45-002's deleted target, this
  line's deleted object). What replaces it is not a gap but a price, recorded in row 26: the broker
  **holds** what it delegates.*
- **Status:** **CLOSED** (was ACCEPTED, tracking **0.45** — the milestone, not an RFC id, because
  the line that closed this, **0.45-002**, was not written at filing time and `errata-tracking`
  rightly refuses a tracking id with no file behind it). The owner approved the 0.45 scope on
  2026-11-15 and authorised this filing. Filed ACCEPTED rather than OPEN on **E-011's precedent**
  (*"ACCEPTED pending RFC-v0.21.3-001"*): the path **fails closed**, so it is a documented
  divergence and not a live hole. Disclosed as v1.0 limitation row **26** while it stands.


## E-125 — `mmio-audit`'s site count was never a property of this project, and E-025 closed on its instances while naming the family

- **Found 2026-11-19 by the architect**, at the 0.45.0 cut. The release suite reported **490** MMIO
  sites where the previous run reported **449**, on a tree with **no source change between them**.
  The difference was a scratch clone made minutes earlier for the clean-clone check, sitting under
  `.git-exclude/tmp/`. Owner authorised this filing on 2026-11-21.
- **Claim:** `fjell-mmio-audit`'s `total MMIO sites` is the number of MMIO access sites in this
  repository, and it has been recorded as such in release records since the gate existed — `448` at
  0.44.0, `449` during 0.45.
- **Measured three ways, because two numbers only disagree and three explain why:**

  ```
  working tree, clean clone present     : 490 sites
  working tree, clone moved out of repo : 449 sites
  pristine clone of the same commit     :  41 sites
  ```

  `490 − 449 = 41`, exactly one pristine copy's worth. **This project has 41 MMIO access sites.**
  The recorded `449` is 41 real sites plus roughly **408 from the dozen scratch checkouts** under
  `.git-exclude/tmp/`, so the figure was a function of the developer's machine, not of the
  repository.
- **The verdict was never wrong, and the distinction is the whole point.** Those scratch copies are
  copies of an annotated tree, so `missing annotation` stayed `0` and **no safety claim ever rested
  on the count**. What was wrong is that a gate reported a number that reads as coverage and was
  mostly noise — **E-014**'s class, in the release evidence rather than in the product.
- **Cause:** the walk skipped three literal names — `target`, `.git`, `fjell-mmio-audit` — and
  **`.git-exclude` is none of them**, while `.gitignore` has carried `/.git-exclude/` throughout.
- **This is E-025's family, and E-025 is why this entry exists.** That erratum recorded the identical
  defect in two sibling tools, demonstrated `unsafe-audit` going **311 → 622** from one scratch
  checkout, and **named the family in its own words**: *"the skip list is an explicit enumeration
  that drifts from reality, the same family as E-015; adding `.git-exclude` to it fixes today's
  instance and leaves the family intact. The scan should be bounded by what git tracks."* Its title
  even counted the population — *"three tools carry three disagreeing exclusion lists"*. It then
  fixed the two defective tools it had enumerated (`trust_report`, `unsafe-audit`; `evidence` was
  already correct) and **CLOSED**.
  **`fjell-mmio-audit` was a fourth tool with the same hand-written list, never enumerated, and it
  survived roughly seventeen milestones inside a release gate.** The defect in E-025's closure is not
  that it fixed the wrong things — it fixed exactly the right things — but that **a family was
  correctly diagnosed and nothing was left behind that could find its next member.**
- **The register already knows a CLOSED entry can go stale**, one layer down:
  `closed-erratum-prose` exists because *"`errata-limitations` only checks that every ACCEPTED
  erratum is referenced; a CLOSED one has no obligation, so nothing looked at prose about it"*, built
  after 0.40.0 shipped prose asserting a defect it had fixed. This is that lesson applied to a closed
  entry's **family** rather than its prose.
- **Fixed, in part, at `06398b7`:** `mmio-audit` now derives its scope from
  `git ls-files --cached --others --exclude-standard`, the same remedy `unsafe-audit` carries. One
  enumerated name remains and is **not** scope — the tool's own directory, because its
  `MMIO_PATTERNS` constants would otherwise read as access sites. Verified both directions: the
  working tree reports **41, 0 missing, 0 invalid**, matching a pristine clone, and an **uncommitted**
  unannotated site is **still caught** (`missing annotation: 1`), because auditing uncommitted work
  is the point (RFC-0.28-005 §6). The test that should have caught the drift *asserted nothing* — it
  called the walk and wrote `let _ = records.len();` — and is replaced by one that builds a **real git
  repository** and proves a committed file is audited, an untracked unignored file is still audited,
  and a file under an ignored directory is not.
- **What is not fixed, and is why this is ACCEPTED rather than CLOSED.** **The family is still
  ungated.** Four tools answer *"what counts as this repository"* from git today — `mmio-audit`,
  `unsafe-audit`, `doc-links`, `trust-report` — and **nothing stops a fifth being written with a
  literal list tomorrow.** Closing this entry on its instance is precisely the error it records
  against E-025, so it stays open until the family has a gate. **0.46 small item B** is that gate.
- **Unfixable, and stated rather than quietly left:** the `448`/`449` figures in the release records
  of previous milestones are wrong by this mechanism and **cannot be corrected in place** — this
  project does not rewrite released records, by the same rule that forbids moving a tag. This entry
  is the pointer that makes them findable from the register, which is the only recovery path a
  released record has.
- **Closed 2026-11-21 by 0.46 small item B** (`34cf8c5`, with ruling 19 completed at `4b7c5bd`),
  verified by the architect. **The family is gated, which is the only thing this entry was waiting
  for** — it was deliberately not closed on its instance, because closing on the instance is the
  error it records against E-025.
  - **`tools/fjell-repo-scope`** answers *"what counts as this repository"* once: `Scope::Working`
    (tracked plus untracked-not-ignored) and `Scope::Tracked`, **with no name in it**, and an error
    rather than an empty scope outside a repository.
  - **`repo-scope`, the 25th subcheck, derives its own population** — every Rust source in the
    repository, through the shared function — and **fails on a file that walks the tree by itself and
    is not classified**, on a stale classification, on a `git ls-files` shell-out outside the shared
    crate, and on a walking crate in a manifest. Importing the shared scope does **not** excuse a walk
    of one's own, and a test holds that. A planted fifth tool with its own name-list walk reddens it.
  - **The population it found was wider than the architect's handoff claimed.** That document said
    four tools already derived their scope from `git ls-files`; in fact `doc-links` and `evidence`
    each carried the *identical* three-name list, `fjell-schema`'s `frozen.rs` had a four-name one,
    and `trust-report` used `ls-files` for one of its two scans. `doc_links`'s own header even read
    *"Verified equivalent to `git ls-files '*.md'` against the current tree"* — **a one-time
    verification stated as a property**, which is this entry's own defect in a neighbouring file.
  - **Measured equal, not assumed:** on the tree at the time the new scope answered exactly as the
    old walks did — **591 `.md` files either way**, diffed — so no figure moved when the mechanism
    changed. MMIO stayed **41**, unsafe **299** (now 298 for an unrelated deletion).
  - **The honest residual, which this entry closes *with* rather than *despite*.** Nine files are
    **classified** by hand — each walks a named subtree or lists a fixed folder, with a recorded
    reason — and the check forces that list to be **complete and to stay true** while being unable to
    judge a reason. Two that walked `crates/` with **no exclusion at all** (`callsite_audit`,
    `lint_allow_report`) were migrated at the architect's ruling rather than left recorded, and
    `repo-scope` then **retired its own stale `callsite_audit` entry** — the check keeping its own
    list honest is what makes the residual acceptable.
- **Unfixable, and left stated:** the `448`/`449` figures in release records before 0.45.0 remain
  wrong by the original mechanism and **cannot be corrected in place**, because this project does not
  rewrite released records. This entry is the pointer that makes them findable from the register.
- **Status:** **CLOSED** (was ACCEPTED, tracking **0.46**; filed ACCEPTED rather than OPEN because the
  instrument was already fixed and only the family's gate was outstanding). v1.0 limitation row **27**
  is retired with it.

## E-126 — the 0.46 line recorded a missing capability funnel; the funnel has existed since v0.2.0, and the real defect is that it is not sole

- **Found 2026-11-22 by the architect**, while scoping 0.47 — by verifying the prerequisite before
  building a milestone on it, which is the only reason it was found at all.
- **Claim:** four documents record the prerequisite for `CapRights::DELEGATE_ONLY` as the absence of a
  single capability-rights funnel:

  > *"`DELEGATE_ONLY` would be the clean form and is **not** taken, because enforcing a negative right
  > needs one funnel for capability checks **and there is none** (~20 `require_cap*` sites plus direct
  > `rights.contains` checks)."*

  `releases/0.46.0.md:278`, `CHANGELOG.md:70`–`:72`,
  `rfcs/done/RFC-0.46-002-an-installer-derives-a-capability-it-holds.md:174`–`:177`, and that RFC's
  companion handoff at `:45`–`:49`. **All four were written by the architect.**
- **Tree:** `crates/fjell-cap/src/enforcement.rs:56` defines `pub fn require_cap(...)`, and its module
  doc (`:1`–`:24`) calls it *"the **sole** production authority-checking path for all kernel
  operations that require a capability"*, with a check order it attributes to RFC 031 §2.6.
  **It has existed since v0.2.0** (RFC 031/032, "Capability Enforcement Core"). The parenthetical was
  counting *call sites of the funnel* and reported them as the funnel's absence.
- **The true defect is the opposite shape, and worse.** The funnel exists, declares itself sole, and
  is not sole. Measured at `fb0a22d`:

  ```
  require_cap via require_cap_on_ct : 11 call sites in trap/syscall.rs,
                                      exactly 1 in cap/syscall.rs (sys_cap_install)
  require_cap called directly       : 5 sites in trap/syscall.rs
                                      (:1049 :1291 :1359 :1433 :1492)
  check_right (cap/syscall.rs:491)  : a second local funnel, 4 IPC callers,
                                      rights -> lease, no kind check, no scope check
  inline hand-rolled copies         : sys_cap_copy, _mint, _revoke, _inspect
                                      lease -> rights, i.e. NOT the normative order
  no check at all                   : sys_cap_delete (CSpace::delete checks
                                      resolution and Active, nothing else)
  ```

  So a capability that both lacks the required right *and* carries a revoked lease is refused with
  `PermissionDenied` by `require_cap` and with `LeaseRevoked` by the inline four: **one input, two
  ABI answers, depending on which path happens to serve the syscall.** A reader who predicts an error
  code from the order RFC 031 §2.6 calls normative gets it wrong for four syscalls.
- **Why the claim was not caught for a milestone.** Nothing compares a module doc's assertion of
  sole-ness against the call graph, and the figure in the parenthetical looked like a measurement
  because it contained numbers. It was a grep count read as a conclusion — the same error this
  register records against instruments in the **E-014** family, made by hand in prose.
- **Not correctable in place.** `releases/0.46.0.md` and the `CHANGELOG.md` entry for 0.46.0 are
  **released records, and this project does not rewrite released records** — the rule applied to the
  historical MMIO figures at E-125 and v1.0 limitations row 27. `rfcs/done/RFC-0.46-002` and its
  companion handoff are records of a shipped decision. **This entry is the correction, and it is what
  makes the four false statements findable from the register.**
- **Corrected at RFC-0.47-001's stage-1 review (2026-11-22), by the implementer.** This entry first said
  **12** call sites; there are **11**, the twelfth being a doc-comment mention at `trap/syscall.rs:1243`.
  With the 5 direct `require_cap` calls the funnel has **17 production callers**. The implementer also
  found the path table **two short**: `sys_dma_alloc` decides kind inline and accepts `CapKind::DmaAlloc`,
  **a kind nothing in the tree grants** while `fjell-syscall/src/lib.rs:590` tells callers to pass one; and
  `sys_cap_bind_lease` decides authority by **scanning** the CSpace with no handle, which the handle-based
  funnel cannot serve as it stands. **So the entry that records a miscounted claim was itself miscounted** —
  which is the argument for the gate in RFC-0.47-001 R9 rather than for more careful reading.

- **RFC:** none — the four false statements sit in a release record, a CHANGELOG entry, an RFC's
  *decisions* discussion and a handoff, not in any RFC's normative requirements.
- **Status:** **CLOSED** (architect, 2026-11-23, at RFC-0.47-001's stage-2 review). Was OPEN rather than
  ACCEPTED because it was live, unresolved drift rather than a documented deliberate limitation — the
  distinction this register draws at E-004/E-011/E-012 — and Gate 7 blocked a release throughout.
- **What closes it.** `require_cap` is sole in fact: `cap_copy`/`mint`/`revoke`/`inspect`, the four IPC
  syscalls, `sys_dma_alloc`, `sys_cap_bind_lease` and `sys_cap_install`'s source resolution all reach one
  body through `require_cap`, `require_cap_any_kind` or `require_held`; `check_right`, the four inline
  copies, the CSpace scan, `build_msg`'s duplicate kind check and the wrapper's second error table are
  **deleted**. `cap/syscall.rs` now contains **0** `rights.contains` and **0** `check_lease` sites.
  `authority-funnel`, the 27th `consistency-check` subcheck, is green at the tip (44 kernel files, 316
  functions, 2 classified tokens each with a reason) and was shown red five ways.
- **The gate was then run against the kernel as it stood before the fix, and reported 26 findings** --
  every inline path, `check_right`, `sys_dma_alloc`, the `bind_lease` scan, and **exactly the seven false
  SAFETY claims at lines 35, 83, 146, 187, 467, 504 and 923**, the same set the architect had derived by
  hand at stage 1. **Two independent methods agreeing on the same seven lines is the evidence the check
  works on the real defect rather than on fixtures** (re-verified by the architect in a scratch worktree at
  stage-2 review).
- **What it caught that nobody had:** `sys_cap_install` -- written in 0.46, by the author of the false claim
  this entry records -- hand-rolled the funnel's steps 1-3 and 7 to resolve its source capability. **The
  line that claimed to be the one place authority is decided had missed one in the line written just before
  it.**

## E-127 — `sys_lease_revoke` asked whether a caller held a revoke capability and never whose lease it was revoking: a confused deputy, bounded only by a check inside the deputy

- **Filed 2026-11-22, and closed the same day**, at the architect's handoff for 0.47 (small item A). The
  defect was found and fixed in 0.46 (RFC-0.46-003, `2839f0a`); **it was never entered in the register**,
  because RFC-0.46-003's header recorded that it *"narrows the `CAP_REVOKE` confused-deputy filing (the
  owner's); closes no register entry on its own"* — and the owner's filing was never made. A defect fixed
  without an entry is invisible to the register that is meant to be the project's memory; this entry is
  the repair of that, and nothing more.
- **Claim:** RFC-0.42-001 made `sys_cap_bind_lease` owner-only, and RFC-0.45-002 gave `sys_cap_install` a
  lease-owner check; the kernel's lease operations were presented as owner-bounded.
- **Tree (as at `3f141a9`, before 0.46-003):** `sys_lease_revoke` required a `LeaseAdmin` capability with
  `LEASE_REVOKE` and passed `Some(&ObjectScope::Lease(id))`, so a *scoped* grant would have been bounded to
  the lease it names. **All four `LeaseAdmin` grants carried `ObjectScope::Any`** (`sample-service`,
  `neg-test`, `cap-broker`, `init`), because the leases these holders revoke are created at runtime and
  cannot be named in a spawn-time grant. So any holder could revoke **any lease in the system**, and the
  only thing between the broker and a stranger's lease was `fjell_service_api::cap_broker::revoke_authorised`
  — a predicate **inside the broker**, the most privileged client. The kernel did not ask whose lease it was.
- **The shape is a confused deputy:** authority to revoke *one's own* leases was held as authority to revoke
  *anyone's*, and the bound on it lived in the deputy rather than in the kernel.
- **What was and was not exposed.** Revocation is a denial, not a disclosure: a wrongful revoke kills a
  stranger's capability binding and wakes tasks blocked on it with `LeaseRevoked`. It does not confer
  anything. That is why it was not a privilege escalation, and also why a compromised or mistaken broker
  was unbounded on **availability** of every other service's leases.
- **A finding that shaped the fix.** Two existing `ipc` scenarios revoke a lease **they do not own**
  (`sample-service` creates it, `neg-test` revokes it to wake the blocked owner). An owner-only rule breaks
  both, and by construction: *a task blocked on a lease-bound capability must be woken by revocation, and
  the owner is the blocked task*. So ownership could not be the whole rule.
- **Fixed by RFC-0.46-003, `2839f0a`:** `sys_lease_revoke` checks ownership *after* the capability check
  (`fjell_cap::lease_revoke::revoke_permitted`); the exception is a new right, `LEASE_REVOKE_ANY`
  (`1<<32`, in **no** aggregate), held only by `neg-test`'s second `LeaseAdmin` and counted by
  `capability-topology` (a grant to any other service is red); a refusal is audited as
  `LeaseRevokeRejected = 0x0606`. `revoke_authorised` stays in the broker as defence in depth, and the
  boot matrix shows it: with the kernel check on and the broker's off, the foreign revoke is still refused.
- **Evidence it holds:** `marker:ipc:NEG:LEASE:REVOKE_NOT_OWNER_REFUSED:PASS` (needs the kernel check — with
  it off the profile is red by `UNEXPECTED_OK`), `NEG:POLICY:REVOKE_FOREIGN_LEASE_REFUSED:PASS`, the host
  tests of `revoke_permitted` (four mutations red), and `capability-topology`'s count of the right's holders.
- **Status:** **OPEN** at the defect's existence (since the first `LeaseAdmin` grant); **filed already fixed**.
- **Resolution:** ~~**OPEN**~~ → **CLOSED** by **RFC-0.46-003** (`2839f0a`), verified at 0.46.0.
- **Why this is not "an RFC claimed more than shipped", and why it is filed anyway.** No RFC claimed the
  kernel bounded revocation. The register's scope (RFC-v0.16-004) is *normative text exceeds what merged*;
  this is the adjacent and equally dangerous case — **a bound that existed only as a service's convention,
  recorded nowhere as a defect** — and its absence from the register is what the filing corrects.

## E-128 — the lifecycle policy's five kept rules landed, and a rewrite two months later deleted them

- **Found 2026-11-22 by the architect** while scoping 0.47; **re-measured and extended by the implementer**
  at `8d90f44`; **diagnosis corrected by the architect at stage-1 review**, which is why this entry's title
  changed. **Its first version said RFC-0.25-002's decision D1 "never landed". That was wrong, and the
  correction matters more than the original claim.**
- **Claim.** `rfcs/done/RFC-0.25-002-rfc-lifecycle-policy-adoption.md` is `Implemented (0.25.0) — R1–R5
  complete`. Its decision **D1** (`:102`–`:103`): *"Keep from the in-repo policy: `Accepted`,
  `Implemented-with-Errata`, `Closed`, the drift/errata rule, and the required-sections list"*, with an
  acceptance checklist (`:257`–`:261`) requiring *"All five kept rules present and checked **by name**."*
- **Tree today.** **None of the five is in `rfcs/done/000-rfc-lifecycle-policy.md`.** The state table defines
  `Draft`, `Proposed`, `Implemented`, `Withdrawn`, `Superseded`; `Accepted` appears once, as what *"some
  projects add"* — in a project that has `rfcs/accepted/` and uses the status at every cut.
  `Implemented-with-Errata` is defined nowhere and **12 RFCs carry it**. `Closed` is defined nowhere and
  **no RFC carries it**. The required-sections list is absent. The drift/errata rule — *"An RFC may not be
  marked **Implemented** if its normative text makes a claim the merged code does not satisfy"* — exists in
  exactly **two** tracked files, `RFC-0.25-002:80` and that RFC's handoff `:28`-`:29`, **both records of a
  decision to write it down**. Reproduce with
  `git ls-files -z | xargs -0 /usr/bin/grep -ailn 'may not be marked [I]mplemented'`; the bracket stops the
  command matching this entry. **The rule exists nowhere as a rule.**
- **But it did exist, and it was verified by name.** `be8cf6f` (2026-08-15) landed the merged RFC 000 at
  **430 lines containing the rule**, and its own commit message states: *"All five kept rules verified
  independently by name rather than by reading for sense: Accepted, Implemented-with-Errata, Closed, the
  drift/errata rule **verbatim as a normative blockquote**, and all nine required sections."* **RFC-0.25-002
  did what it said.**
- **The defect is a regression, and this is it:** `4d8044a` (2026-10-21), whose entire commit message is
  **"RFC 000 life cycle policy: revised"** with no body - 537 insertions, 421 deletions, 501 to 617 lines:

  ```
  in RFC 000                                 before 4d8044a   after
  the drift rule ("may not be marked")                    1       0
  Implemented-with-Errata                                13       0
  the **Accepted** table row                              1       0
  Closed                                                  7       0
  Test plan (the required-sections list)                   1       0
  NNN-slug (the portable document's shape)                2      16
  ```

  The rewrite **reinstated the general-purpose shape and removed the five project-specific rules - the exact
  straight replacement RFC-0.25-002 had analysed and rejected with a table of consequences.** No erratum was
  filed, and it stood two months.
- **Therefore RFC-0.25-002 keeps `Implemented`** (architect, stage-1 review). Its normative text *was*
  satisfied by the merged code when it shipped; `Implemented-with-Errata` records that an RFC claimed more
  than the tree delivered, so applying it here would record a false fact about that RFC and misuse the very
  rule. **A status is a fact about an RFC at the time it shipped, not a moving summary of the register.**
- **A second live instance, and it predates the deletion.** **E-004** records `RFC-v0.12-002`'s *"validated
  Path A real-world deployment target"* against *"no hardware was booted"*, and that RFC was
  `Implemented (v0.12.0)`. By the rule it should have been `Implemented-with-Errata` from the start - so the
  rule was **not being applied while it was still written down**. Re-marked by the architect at stage-1
  review.
- **The instruments invert the dependency.** `rfc-status-folder` accepts `Implemented-with-Errata` and
  `Closed` from `DONE_STATUSES`, in code, and `status.rs`'s module doc says *"RFC 000 ... names the fixed set
  of lifecycle states"* - it does not name those. **The gate enforces a vocabulary the policy it cites does
  not define**, so the words are legal because a Rust constant says so. RFC-0.47-002 R5.1 reverses the
  direction rather than monitoring it.
- **Why nothing noticed.** Every disposition in this register applies the deleted rule - at the time of
  filing, **125 entries** (117 `CLOSED`, 7 `ACCEPTED`, 1 `OPEN`). **The failure is self-concealing: the check
  that would have caught a 958-line rewrite dropping the rule is the rule's own presence check, which did
  not exist because the rule did not.** RFC 000 names the anti-pattern itself at `:552`, *"Status fields that
  lie"*.
- **Not a drift in a shipped binary.** Nothing in the kernel is wrong. This is the project's governance
  recording a rule it does not state.
- **RFC:** none — the deletion is a commit's effect on a policy document, not an RFC
  over-claiming. RFC-0.25-002's own text was satisfied when it shipped, which is why it keeps
  `Implemented`.
- **Status:** **CLOSED** (architect, 2026-11-23, at RFC-0.47-002's stage-2 review). Was OPEN because it was
  live, unresolved drift, and Gate 7 blocked a release throughout.
- **What closes it.** RFC 000 carries a `State | Folder | Meaning` table defining six states -- `Proposed`,
  `Accepted`, `Implemented`, `Implemented-with-Errata` (**permanent once marked**), `Superseded`,
  `Withdrawn` -- with `Draft` and `Closed` stated absent and why. **The drift/errata rule is normative in
  the definition of `Implemented`**, with the discovery clause the original lacked: an RFC found to
  over-claim *after* it was marked is **re-marked in the same change that files the entry**.
  `ERRATA.md`'s header states the procedure, links the rule, and defines the `- **RFC:**` field.
- **The dependency is reversed, not monitored.** `status.rs` no longer holds a vocabulary: it **parses RFC
  000's table**, and `rfc-status-folder` takes each folder's allowed set from the `Folder` column. An
  instrument can no longer make a word legal that the policy does not define.
- **Two defects in the instruments themselves, found while reversing it:** `rfc-status-folder` treated a
  Status field naming **no defined state** as *"no Status field"* and skipped it, so `Closed` or a typo
  passed unseen; and `Implemented-with-Errata` **matched its own prefix `Implemented`**, so deleting the
  state from the vocabulary would have silently re-read every such RFC as plain `Implemented`. A state word
  must now stand alone. **Verified by the architect at stage-2 review:** deleting the
  `Implemented-with-Errata` row from RFC 000 turns both `rfc-policy` and `rfc-status-folder` red, naming
  every affected RFC, where the prefix match would have hidden it.
- **`rfc-policy`, the 26th subcheck**, checks the vocabulary three ways, the rule's presence at both ends by
  name -- *the half RFC-0.25-002's own checklist asked for and never got* -- that every
  `Implemented-with-Errata` RFC is named in this register, and the forward field. Shown red six ways on the
  real files.
- **The rule's first harvest, at this review:** four RFCs re-marked `Implemented-with-Errata` because a live
  erratum records their normative text over-claiming -- **RFC-v0.12-002** (E-004, a *"validated"* board
  target with no hardware booted), **RFC-0.41-002** (E-129), **RFC-0.33-003** (E-073) and
  **RFC-v0.7.4-003** (E-093). Three of the four predate the deletion, so **the rule was not being applied
  while it was still written down** -- which is why a written rule needed a check.

## E-129 — `sys_ipc_recv` and `sys_ipc_try_recv` never check a capability's kind: a `LeaseAdmin`, `TaskCreate`, `TaskControl` or `Reboot` capability polls endpoint 0, and the gate that says nobody can receive there is green

- **Found 2026-11-22 by the implementer**, answering the 0.47 handoff's open question *"can a non-`Endpoint`
  capability carry `SEND`?"*, and **confirmed independently and statically by the architect** at the
  0.47 stage-1 review (`cap/syscall.rs:811`, `:1039`; `ALL_NON_META` includes `RECV`; the grants below).
- **Claim:** RFC-0.41-002 R5 states, and `object-zero` (`tools/fjell-consistency-check/src/object_zero.rs`)
  gates, that **no task can receive on endpoint object 0**: *"the kernel will not let a task receive on an
  endpoint unless it holds a capability to it that carries `RECV`"*, so the property reduces to *no install
  gives anyone a `RECV`-carrying capability to object 0*.
- **Tree:** the kernel does not require that capability to be an **endpoint** one. `sys_ipc_recv` and
  `sys_ipc_try_recv` take `c.object_id` from `cs.get(handle)` and use it as an endpoint id; `check_right`
  tests the `RECV` **bit** only. `RECV` is bit 4, inside `ALL_NON_META`, and the tree grants
  `ALL_NON_META` to non-endpoint capabilities whose `object_id` is **0**: `LeaseAdmin`
  (`spawn.rs:735 :769`, `main.rs:1408`), `TaskControl` (`spawn.rs:830 :902`, `main.rs:1394`), `Reboot`
  (`spawn.rs:872`), `TaskCreate` (`spawn.rs:889`, `main.rs:1380`). `send` and `call` are not affected —
  `build_msg` checks `kind == Endpoint`, after the rights and lease checks.
- **Demonstrated, not argued.** On a real boot (scratch worktree, one scenario added to `neg-test`, never
  committed), `sys_ipc_try_recv` on `neg-test`'s own `LeaseAdmin`, `TaskCreate`, `TaskControl` and `Reboot`
  slots returned **`WouldBlock` (−20)** for all four — not `WrongType`, not `InvalidCap`: the kernel polled
  the allocated, empty endpoint 0 through a capability that is not an endpoint. **A fifth, `DmaRegion`, was in
  the run; its number was lost in the serial interleave with the audit stream and is not claimed.**
- **The gate's scope is part of the defect.** `object-zero` reads **`Endpoint` installs only**, so it is
  **green while four other kinds can receive on object 0.** Its own header says *"no task can receive on
  endpoint object 0"*; what it establishes is *"no `Endpoint` capability carrying `RECV` names object 0"*.
- **Not a leak today.** Nothing sends to endpoint 0 — which `object_zero.rs` itself records as *"the only
  reason two receivers on one object never took each other's messages"*. The invariant is held by that
  accident and not by the kernel.
- **RFC:** RFC-0.41-002 -- its **R5** is the claim the kernel did not satisfy. **Re-marked
  `Implemented-with-Errata` by the architect on 2026-11-23**, in the change that records this field, which
  is the procedure the restored rule prescribes.
- **Status:** **CLOSED** (architect, 2026-11-23, at RFC-0.47-001's stage-2 review). Was OPEN because it was
  live drift in a kernel path, and Gate 7 blocked a release throughout.
- **What closes it.** `sys_ipc_recv` and `sys_ipc_try_recv` reach the funnel through `require_endpoint`
  with `CapKind::Endpoint`, so a non-endpoint capability is refused **`WrongType` before its `object_id` is
  read**. Demonstrated by marker `NEG:CAP:RECV_REFUSES_NON_ENDPOINT` on a real boot, and shown red by
  mutation B2 -- which reddened **only** that marker, the rights markers staying green because `try_recv`
  still refuses by right first. That is a mutation discriminating the kind check from the rights check
  rather than reporting one failure for two causes.
- **`object-zero`'s scope statement is corrected too**, which was the half of the defect that let this
  stand: it read `Endpoint` installs only while claiming *"no task can receive on endpoint object 0"*. The
  doc now says what it establishes and names the kernel half that establishes the rest.

## E-130 — the cycle orders the pre-publish landing-page re-read after the tag, so any correction it finds puts the publish ahead of the tag

- **Found 2026-11-23 by the architect**, at the 0.47.0 cut, **for the second time**: the same
  divergence happened at 0.45.0 and was argued as a one-off bound there rather than recognised as a
  defect in the step order.
- **RFC:** none
  The defect is in a procedure document's ordering, not in an RFC's normative text.
- **Claim.** `docs/src/releasing/v0-release-cycle.md` and `release-handoff.md` order the cut so that
  the **mandated re-read of `crates/fjell-os/README.md`** — the crates.io landing page — happens
  **after** the tag is applied and pushed, alongside the logo-URL checks.
- **Tree / what happens.** `cargo publish` packages the **working tree**, not the tag. So when the
  re-read finds a stale figure — which is its purpose, and it has found one in two of the last three
  cuts — the correction necessarily lands *after* the tag, and the published crate is one commit ahead
  of the tag it is supposed to correspond to. **At 0.47.0:** the page claimed *"7 accepted limitations
  and 0 open"* where the register carried 6, because E-012 closed in that same milestone; corrected at
  `da7061f` while the tag names `0fcf537`.
- **Why the order is wrong rather than merely unlucky.** Only the **logo-URL checks** need the tag to
  exist, because they fetch `raw.githubusercontent.com/<tag>/…`. The landing-page re-read needs
  nothing from the tag. Ordering the two together forces a correction found by the second to land after
  the first.
- **The remedy is a step reorder, not a new check:** re-read and correct the landing page **before**
  the tag step; keep the logo-URL checks after it. Then the tree, `HEAD`, the tag and the published
  tarball are one commit, as they were at 0.46.0.
- **Not a defect in the published artefact.** The 0.47.0 bound is one corrected integer in README
  prose — no `.rs`, no `Cargo.toml` — and `.cargo_vcs_info.json` records the publishing commit, so the
  tarball self-documents the difference. **Publishing the corrected page was right**; this entry is
  about the procedure that made the choice necessary.
- **Related, and the reason this is filed rather than noted:** the figure that was stale is a
  **hand-maintained count on the same page** whose tier count 0.47 small item C had just made derived
  and gated. The accepted-limitations count is the same family (E-015/E-025/E-125) and is **still
  hand-maintained**, which is why it was wrong. A gate for it belongs with the reorder.
- **Status:** **CLOSED** (architect, 2026-11-24, at 0.48's stage-2 review). Was ACCEPTED, tracking
  0.48, because deferring the reorder past a cut in progress was a deliberate decision rather than live
  drift.
- **What closes it.** The landing-page re-read is now a **pre-tag** step in the cycle document and the
  handoff; only the logo-URL **fetch**, the one check that needs the tag to exist, stays after it. A
  **publish precondition** is written into the cycle and **was run against the real failure**:
  `test "$(git rev-parse HEAD)" = "$(git rev-list -n1 <v>)" && test -z "$(git status --porcelain)"`
  **refuses the actual 0.47.0 situation** (HEAD three commits ahead of the tag), accepts the tag's
  clean tree, and refuses it dirty. A procedure command executed before being committed, which is this
  project's standing rule, and tested against the case that produced the entry rather than a
  hypothetical.
- **And the figure it existed for is gated now.** `landing-page`, the 28th subcheck, counts the
  crates.io page's *"N accepted limitations and M open"* from this register's Summary table through the
  shared parser, gates the root `README.md`'s readiness counts and `done/` file count the same way, and
  **fails if either page states a count of gates** — so *"eleven mechanical gates, one manual check"*
  was reworded to carry no number. **Closing this entry reddens that subcheck until the page moves with
  it, which is the point:** the figure went 7 → 6 → 7 inside one hour at the 0.47.0 cut precisely
  because nothing held them together.

## E-131 — `unsafe-audit` cannot see 49 of the tree's `unsafe` declarations, so "291 sites, 0 missing" is a count of what its scanner matches

- **Found 2026-11-23 by the implementer**, while prototyping RFC-0.48-002's category rule, and
  **re-measured by the architect at the stage-1 review**, which is where the count changed from 49 to
  48 and the mechanism was identified.
- **RFC:** none — the defect is in an instrument, not in an RFC's normative text.
- **Claim.** `cargo xtask unsafe-audit` reports **291 sites, 291 with a SAFETY comment, 0 missing**,
  Gate 2 passes on it, and *"full unsafe audit with SAFETY comments"* is a v0.1.0 deliverable cited on
  the crates.io landing page as how this project verifies itself.
- **Tree.** The scanner classifies a line by substring (`tools/fjell-unsafe-audit/src/main.rs:185`–
  `:193`): `unsafe {`, `unsafe fn `, `unsafe impl `, `unsafe trait `. **Forty-eight `unsafe`
  declarations match none of them:**

  ```
  #[unsafe(no_mangle)]                    41   no pattern contains `unsafe(`
  #[unsafe(naked)]                         1   same, and on the trap entry stub
  unsafe extern "C" fn ...                 6   `extern "C"` sits between `unsafe` and `fn`
  unsafe impl<T> Sync for KS<T> {}         1   `impl<` has no space, and the pattern is `unsafe impl `
  ```

  Each was checked against all four patterns: none matches. **The invisible set is 49.**

- **The architect's count of 48 was wrong, and the error is this entry's own subject.** The first
  filing said 49; the architect "corrected" it to 48 at the stage-1 review, having grepped
  `#[unsafe(no_mangle)]` — the attribute already known — and never asked what *other* `#[unsafe(...)]`
  forms the tree held. One `grep -oh '#\[unsafe([a-z_]*)\]'` returns both: **41 `no_mangle` and 1
  `naked`**, measured at `50d45f8` and at the filing commit, so it is not a scoping difference.
  **A narrow search produced a confident wrong number inside an entry about an instrument that matches
  too narrowly** — the error `feedback-text-match-is-a-hypothesis` and E-125's own body describe.
  Restored to 49 by the implementer at stage 2.
- **The missed one is the worse of the two.** `#[unsafe(naked)]` sits at
  `crates/fjell-kernel/src/trap/entry.rs:51`, one line above
  `unsafe extern "C" fn supervisor_trap_entry` — the trap entry stub, which runs with the interrupted
  task's registers live. **Two invisible declarations on that one function**, and it is the function
  every trap in the system enters through.
- **The single `unsafe impl` is the one that matters, and the cause is a space.** There are **nine**
  `unsafe impl` declarations under `crates/`. **Eight match `"unsafe impl "` and exactly one does
  not:** `crates/fjell-kernel/src/main.rs:319`, `unsafe impl<T> Sync for KS<T> {}`. `KS<T>` is the
  kernel-state wrapper that every `get_kernel_state()` call in the kernel goes through, so **a `Sync`
  soundness claim about the most widely shared static in the system is invisible to the audit because
  of one character in a substring match** — and it carries a `SAFETY` comment directly above it that
  no recorded site is attached to.
- **Why this is the E-014 class and not a missing feature.** The instrument does not report that its
  population is partial; it reports **`0 missing`**, which reads as *every unsafe site is justified*.
  The number is honest about what the scanner matched and silent about what it cannot match, and a
  release gate consumes it as coverage. E-014 is *"instruments deciding by fixed-string match"*; this
  is that family, in the instrument behind the project's central safety claim.
- **What closing it changes, and it must be said out loud.** Fixing the population **raises the
  reported site count**, and a reader who sees 291 become a larger number will read it as new `unsafe`
  being written unless the release record, the CHANGELOG and the trust report say why. The count rises
  because the scanner's eyes open, not because the kernel changed.
- **Status:** **CLOSED** (architect, 2026-11-24, at RFC-0.48-002's stage-2 review). Was OPEN because
  the audit under-reported, so Gate 7 blocked a release until the population was fixed — the same
  disposition E-126, E-128 and E-129 carried through 0.47.
- **What closes it.** The scanner finds every `unsafe` declaration in the tree, and the audit now
  refuses a `category=` its operation does not support: **344 sites, 344 commented, 0 missing, 4
  permanent exemptions, 0 seeded**, with 292 judged against an operation shape and 52 — the `impl`s,
  the attributes and one `extern` block, which have no body to judge — judged on a comment and a tag.
  The sweep re-tagged or re-worded **66 flagged sites** and wrote **49 new comments** for the
  declarations the audit could not previously see; two new categories, `linker-symbol` and
  `symbol-export`, replace the taxonomy gap that had six sites claiming `phys-id-map-assumption` for
  the address of a linker symbol.
- **The headline figure rises 291 → 344, and the reason must travel with it.** The kernel wrote no new
  `unsafe`: **the scanner's eyes opened.** A reader who meets 344 without that sentence will conclude
  fifty-three unsafe blocks were added in one milestone.
- **What a green now means, and what it does not** — pinned by a test in the check's own PASS line:
  *a tag is not contradicted by the operation beneath it*. It is **not** a claim that any comment's
  prose is true. **161 distinct comment texts of 311** remain the measure of how much prose review is
  still owed, and where only the tag was wrong the sentence was left alone and said so.

## E-132 — `sys_lease_inspect` returned the lease id as the epoch, so half of two revocation claims could not fail

- **Found 2026-11-24 by the implementer**, while testing RFC-0.48-001's boot-lease revocation, and
  **confirmed by the architect at the stage-2 review** by diffing the arm itself.
- **RFC:** none
  The defect is a register-convention mistake in a syscall, not an RFC over-claiming.
- **Claim.** `sys_lease_inspect(a0=cap, a1=lease_id) -> epoch` is the instrument RFC-0.46-003 added so
  a scenario could show that a refused revocation **left the lease untouched**. Every syscall in this
  project returns its status in `a0` and its value in `a1`, which is what
  `docs/src/abi/v0.1-inventory.md` documents and what every user wrapper reads.
- **Tree, at `50d45f8` (`crates/fjell-kernel/src/trap/syscall.rs`):**

  ```rust
  Ok(ep) => { tf.gpr[REG_A0] = ep.0 as usize; }   // the EPOCH, into the status register
  ```

  and `a1` was never written — so it still held **the lease id the caller had passed in** a few lines
  earlier. The wrapper read status from `a0` and the value from `a1`. **`lease_inspect(id)` therefore
  returned `id`, as the epoch, for every lease, always.**
- **What it cost, stated precisely, because overstating it would be as wrong as missing it.** Two
  scenarios compare a lease's epoch before and after an attempted *foreign* revocation —
  `NEG:CAP:REVOKE_NOT_OWNER_REFUSED` (RFC-0.46-003) and the broker's
  `REVOKE_FOREIGN_LEASE_REFUSED`. **That half of each claim compared `id` with `id` and could not
  fail.** The other half — that the attempt is refused (`PermissionDenied`; the broker's reply) — was
  always real, which is why RFC-0.46-003's mutation table showed those pairs red and the defect
  survived its own review. **A vacuous half, not a vacuous test.**
- **How it was found, which is the part worth keeping.** A new check for *"the boot lease ended with
  its subject"* read `before=27 after=27` against a kernel line that had just printed
  `revoke -> Ok(2)`. The implementer chased the disagreement instead of adjusting the expectation.
- **`abi-snapshot` cannot see it.** The snapshot hashes the *declarations* of public items, not which
  register a path writes, so a syscall returning its value in the wrong register moves nothing. This
  is the second milestone in which that limit has mattered (RFC-0.47-001 D2 recorded the first), and
  it is why boot scenarios and not the snapshot are the gate for register-level behaviour.
- **Fixed in 0.48** (RFC-0.48-001): status in `a0`, epoch in `a1`. Pinned by a new scenario,
  `NEG:CAP:INSPECT_REPORTS_EPOCH` — a fresh lease reads *e*, and after a revoke *e*+1 — and shown red
  against the old kernel by mutation **M9**. **ABI-visible, so it carries a CHANGELOG line of its
  own**; a caller that had compensated for the old behaviour would break, and none existed outside the
  two scenarios.
- **Status:** **CLOSED** (architect, 2026-11-24). Filed already fixed, as E-127 was: the defect, the
  two scenarios it weakened and the register convention are recorded because **the register is where a
  defect in an instrument this project relies on belongs**, and a fix without an entry is invisible to
  it.

## E-133 — the release cycle's own CI dispatch deploys GitHub Pages a second time for the same commit, cannot succeed at it, and the 0.46.0 record called that transient

- **Found 2026-11-26 by the architect**, at the 0.48.0 cut, **by a re-dispatch failing identically**.
  The same failure was seen at 0.44.0 and 0.46.0 and misdiagnosed both times.
- **RFC:** none
  The defect is a CI job's trigger condition, not an RFC over-claiming.
- **Claim.** `releases/0.46.0.md` records the `pages` job's failure in that cut's dispatched CI run as
  *"an artifact-store read-after-write failure"*, *"transient infrastructure"*, and resolves it by
  re-dispatching — *"the cycle's own precedent is to re-dispatch (0.43.0 did exactly this)"*. The
  record states that **no accepted-risk statement was needed** because the failure was transient.
- **Tree / what actually happens.** `ci.yml`'s `ci-pages` job ran on **every** `main` event except
  `pull_request`, so **criterion 9's own dispatch of the release commit deploys Pages a second time
  for a tree the push run has already deployed.** `ci.yml`'s concurrency note has said since the
  0.32.0 cut that *"Both deploys serve the same commit, so queueing costs a redundant deploy"* — the
  redundancy was known; that it **cannot succeed** was not. Both runs upload an artifact named
  `github-pages`; in the queued (dispatch) run `deploy-pages` reports **`Found 0 artifact(s)`** for an
  artifact **its own run finalised seconds earlier**:

  ```
  run 45635983360  upload: Artifact github-pages ... ID 15032877851, 2880817 bytes   deploy: Found 0 artifact(s)
  run 45639520772  upload: Artifact github-pages ... ID 15034772762, 2900003 bytes   deploy: Found 0 artifact(s)
  push 45635982956 (same commit 59231b1)                                             pages: success
  ```

- **Two consecutive identical failures are what disprove "transient".** At 0.46.0 one re-dispatch
  happened to pass and the architect read that as confirmation of the diagnosis. **It was a single
  success generalised into a mechanism** — the error this register records against instruments, made
  in a release record about a release gate. The 0.46.0 record's reasoning (*"an artifact finalised
  with an id and unreadable a tenth of a second later is an artifact-store read-after-write
  failure"*) described the symptom correctly and the cause wrongly.
- **Not correctable in place.** `releases/0.46.0.md` is a **released record and this project does not
  rewrite released records** — the rule applied at E-125 and E-130. This entry is the correction, and
  it is what makes that record's claim findable.
- **Changed in 0.48, and the redundancy is genuinely gone:** `ci-pages` no longer runs on
  `workflow_dispatch`. The push run deploys the release commit's documentation; criterion 9's dispatch
  exists to exercise `miri` and `fuzz-run`, which it still does. That removal stands on its own
  merits — `ci.yml`'s own note called the second deploy redundant from 0.32.0 — and it means criterion
  9's dispatch can no longer produce this failure.
- **But it did not fix the failure, and this entry's first version said it did.** Within an hour of
  that claim the **push** run for the tag target `a12a3fb` (run **45707204884**) failed identically,
  with **no competing deploy of any kind**: `upload-pages-artifact` finalised artifact
  **15066176363** at 2,887,431 bytes, and `deploy-pages` then reported **`Found 0 artifact(s)`** for
  it. So *"the redundant deploy is gone and the failure with it"* was false, and the
  second-deploy-cannot-succeed mechanism was wrong too.
- **What is established, and nothing beyond it.** `upload-pages-artifact` succeeds and
  `deploy-pages` cannot see the artifact its own run just finalised. It happens in **both** event
  types, **intermittently**: four observed failures (0.44.0; 0.46.0; two dispatches at the 0.48.0
  cut) plus this one in a push run, against push runs on `59231b1` and `c88820f` the same day that
  **succeeded**. The action's own error text names `githubstatus.com` and says to *"re-run the
  deployment at a later time"*, which is the remedy applied.
- **What is NOT established: the cause.** Three explanations have now been offered and two have been
  disproved by the next observation — *transient artifact-store race* (0.46.0, on one lucky
  re-dispatch) and *the queued second deploy cannot succeed* (this entry's first version). **A fourth
  guess is not what this entry needs.** It is recorded as an intermittent external failure whose
  remedy is a job re-run, with the evidence for that and no mechanism claimed.
- **Status:** **CLOSED** (architect, 2026-11-26), **as a record of two misdiagnoses and one
  justified-but-unrelated fix** — not as a solved problem. The ungated residue is named in
  `v1-limitations.md`: documentation deployment fails intermittently on GitHub's side and a cut may
  need a job re-run. **Twice I explained this failure and twice the next run refuted me; the entry
  now says only what was measured.**

## E-134 — `fjell-kernel` carries twenty-seven `#[test]` functions that cannot compile, so the crate the kernel lives in has no unit tests at all

- **Found 2026-11-26 by the implementer**, at 0.49 stage 2, **by a scheduler bug that only a QEMU boot
  could find**. Confirmed by the architect at the same stage.
- **RFC:** none
  No RFC over-claims here: the defect is a crate's test configuration and the dead code it leaves
  looking live.
- **Claim.** `fjell-kernel` contains **27 `#[test]` functions** — `mm/user_ptr.rs` 9, `trap/dispatch.rs`
  8, `lease/mod.rs` 7, `task/scheduler.rs` 3 — in `#[cfg(test)]` modules indistinguishable, to a
  reader, from the host tests the rest of the workspace runs.
- **Tree / what actually happens.** `cargo test -p fjell-kernel` **does not build**: 19 errors
  (`E0152` duplicate lang items, `E0433`), as a `no_std` kernel binary cannot link a host test
  harness. **Not one of the 27 has ever run.** They are not skipped, not ignored and not reported —
  they are never compiled, so nothing anywhere counts them or notices their absence.
- **The E-014 class, and the instance that proves the cost.** This is twenty-seven instruments
  reporting coverage they have not got. 0.49 wrote `ReadyQueue::remove`, which emptied a bucket and
  left the `non_empty_mask` bit set, so the next dequeue popped nothing and handed the CPU to idle
  while tasks were runnable — **the machine hung**. It was found by booting QEMU, in
  `task/scheduler.rs`, a file that carries **3 dead `#[test]` functions**. A developer reading that
  file sees tests beside the code that broke.
- **What is NOT claimed, and this is why the status is not OPEN.** No published document says the
  kernel crate has unit tests, and the published host-test counts (996 lib, 1719 bins at 0.49.0)
  genuinely exclude it, because it cannot build. **So nothing published is false and this is not
  drift.** What is wrong is in the source tree, where a reader is misled by code rather than by prose.
- **Status:** **ACCEPTED** (architect, 2026-11-26) as a **v1.0 limitation**, recorded in
  `v1-limitations.md` row 29.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-0.50-001** (architect, 2026-11-30; the work
  landed at the 0.50.0 cut and **this bullet is four days late — see E-142**). Closed **not** by either
  option this entry named (a host-testable library target, or deleting the tests) but by a third: the
  27 tests' **subjects** were extracted into `fjell-user-ptr`, `fjell-lease` and `fjell-task`, where
  they compile and run on the host. **26 of the 27 bodies are byte-identical after the move and the
  27th differs only in a `use` path**, verified by the architect against `b5d488d` rather than
  asserted. `cargo test -p fjell-kernel` now **exits 0 with nothing to run** — honest only because
  **`dead-tests`** makes zero provably correct, which is why `test = false` and that guard landed in
  one commit. **Do not cite that command as the evidence**: it no longer demonstrates anything. The
  evidence is the absence of `#[test]` in the crate (**0** today) and the guard that holds it.
- **What it did not close, and 0.51 did:** `Scheduler`'s own methods stayed in the kernel untested at
  0.50 and were extracted in 0.51 (RFC-0.51-001 D14, 8 tests). `task/destroy.rs` still has none. **The bound:** every kernel-crate behaviour is covered by a QEMU boot
  tier or by nothing; `ReadyQueue::remove` is covered **only** by the boot. **What closing it needs:**
  either a host-testable library target split out of the kernel binary so the 27 run, or their
  deletion — leaving them is the one option that keeps misleading a reader. Deliberately **not**
  scheduled to 0.49: adding a target or deleting tests after a full verification run would put
  unexercised work in a release commit.

## E-135 — a newly gated QEMU profile can never record its own marker artefacts, so two of the twenty-seven gated categories have none, and `fleet-demo` (a 28th profile outside that set) has never had any, and nothing notices

*(Headline corrected 2026-11-27, at 0.50 stage 1: it read "so three of twenty-seven have none". That added two sets together: the 27 are the categories `qemu-negative` lists, and `fleet-demo` is `multi_node` and not among them. Measured at `b5d488d`: **25 of the 27 categories agree**; `mmio-unmap` and `task-lifecycle` are the two without; `fleet-demo` is the third profile, outside the 27. The body below already named all three correctly.)*

- **Found 2026-11-26 by the architect**, at the 0.49.0 cut, **while trying to cite
  `marker:task-lifecycle:…` as RFC evidence and finding nothing for the citation to resolve against**.
- **RFC:** none
  The defect is in `qemu_run.rs`'s artefact gating and in what no instrument checks; no RFC
  over-claims it.
- **Claim.** `.gitignore` says in its own words that `expected-markers.txt`, `qemu-command.txt` and
  `result-summary.txt` **"must stay tracked"** for every profile `test-all` gates, and
  `qemu_run.rs::write_summary`'s doc repeats it: *"those three files are tracked for every profile
  `test-all` gates"*.
- **Tree / what actually happens.** They are tracked for **25** of the **27** gated categories *(corrected 2026-11-27: this read "24 of the 27 gated profiles"; re-measured at `b5d488d` with the comparison below, 27 categories less the two named are 25; the 27 includes `store`, which is not release-gated, so the release-gated categories are 26)*.
  `fleet-demo` has **never** had them — not in any commit, since the profile was added — and
  `task-lifecycle` and `mmio-unmap`, added at 0.49 stage 2 (`b4a37ee`), have none either.
- **Why it cannot fix itself, which is the interesting part.** `ArtifactDir::for_run` sets
  `summaries_committed` from whether `expected-markers.txt` **was already on disk when the run
  started**, and `write_summary` writes nothing unless it is. That is a deliberate fix (E-040): it
  stops an *ungated* milestone leaving three untracked files behind for ever. **But the same
  condition means a newly gated profile can never produce its first copy** — absent, so not written;
  not written, so never committed; never committed, so absent. The only remedy is a human seeding the
  file by hand, which is precisely the human remedy E-040's comment says the design existed to
  remove.
- **What it does and does not cost.** The markers themselves **are** checked: the authority is
  `tests/qemu/profiles/<name>.toml`'s `expected_markers`, and `test-all` gates all 27 — so no tier is
  unguarded and no published pass figure is inflated. What is missing is the **recorded rendering**,
  which is what an `rfc-evidence` `marker:` citation resolves against. **So RFC-0.49-001's primary
  profile cannot be cited by marker in its own Evidence line**, and that is how this was found.
- **The E-014 class, again, in the gate layer.** Twenty-seven gated profiles, three with no recorded
  evidence, and **nothing compares the set of gated profiles against the set of recorded ones** —
  which is a one-line comparison that would have failed on `fleet-demo` for however many releases it
  has been absent.
- **Status:** **ACCEPTED** (architect, 2026-11-26) as a **v1.0 limitation**, recorded in
  `v1-limitations.md` row 30. **Not seeded by hand at this cut**, deliberately: hand-seeding would
  make the register consistent while hiding the defect that produced it, and the fix is a condition
  change in `write_summary` (gate on *being gated*, not on the file's presence) plus the missing
  comparison as a subcheck — **code, and so not work to add after a release's verification run**.
  **What closing it needs:** that change, the comparison subcheck, and the three profiles' artefacts
  recorded by a real run.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-0.50-004 §A** (architect, 2026-11-27).
  All three of the closing conditions above were met, and the Status bullet above stays as the dated
  record the convention supersedes (E-114). What landed: `write_summary` now keys on
  `release_gated || already committed` rather than on the file's presence; `qemu-records` compares
  **three** sets — the profile TOMLs, the gated categories and the recorded directories — because the
  obvious two-set comparison this entry proposed as *"a one-line comparison"* **would still have
  missed `fleet-demo`**, which is in neither of the two sets; and `task-lifecycle` and `mmio-unmap`
  were recorded **by the mechanism**, from a real run of each profile, nothing hand-seeded.
- **The residue, named rather than closed over.** `fleet-demo` still has no record and **no change to
  `write_summary` can give it one**: `cargo xtask fleet-demo` never goes through `run_profile` or
  `ArtifactDir`, `test-all` does not run it and no workflow names it. `qemu-records` **waives it by
  name with that reason, and the waiver goes stale and fails** if the profile ever gains a record.
  **A deeper finding came out of writing that waiver** (architect, 2026-11-27): the demo's four pass
  markers were declared in **three** places — this profile, `examples/three-node-fleet/fleet-demo.toml`'s
  `[verify]` block, and a `const PASS_MARKERS` in `fleet_demo.rs` — **identical in all three and
  compared by nothing**, with the runner reading the only copy no document pointed at. Since 0.50
  `verify` reads the profile and the other two declarations are gone. The three-node **topology**
  (ports and roles) is still duplicated between `fleet_demo.rs` and the examples TOML: recorded here,
  not fixed, because parsing that node table was not this line's work.
- **This entry's own figures were wrong twice** and are corrected above with their dates: *"three of
  twenty-seven"* added two sets together, and *"24 of 27"* followed from it. Both were the
  architect's, in the entry the architect filed.

## E-136 — `releases/0.48.0.md` claims `git diff 0.48.0 HEAD` is empty, in one of the sixty-nine lines that made it non-empty

- **Found 2026-11-26 by the architect**, at the 0.49.0 cut, **while checking how the previous cut
  sequenced its own record against its tag** — not by a gate.
- **RFC:** none
  No RFC is over-claiming: a release record states a checkable fact about itself and the fact is
  wrong.
- **Claim.** `releases/0.48.0.md`, under *"Why this cut's tree, tag and publish are one commit"*:
  **"`git diff 0.48.0 HEAD` is **empty**."** It is offered as the evidence that E-130's reorder
  worked, against 0.47.0 where the publish ran three commits ahead of the tag.
- **Tree / what actually happens.** The `0.48.0` tag points at `cc91c98`. The sentence was added by
  **`b2c17b7`**, the follow-up commit that appended the record's tag-and-publish section — and
  `git diff 0.48.0 b2c17b7` reports **`releases/0.48.0.md | 70 +++-`, 69 insertions and 1
  deletion**. Verified by locating the sentence inside that commit's own added lines: `git show
  b2c17b7 -- releases/0.48.0.md` carries it as an added line. **The claim is self-referentially
  false: the commit that asserts the diff is empty is the commit that makes it non-empty**, and it
  was false at the moment it was written rather than becoming so later.
- **What the sentence was reaching for, and which is true.** No source file, gate input, instrument
  output or build artefact differs between the tag and the commit that follows it — **the only
  difference is the record's own tag-and-publish section, which cannot exist before the tag it
  describes.** That is a real and meaningful property, and it is what E-130's reorder bought. The
  published sentence overstates it into something arithmetically checkable and wrong.
- **Not correctable in place.** `releases/0.48.0.md` is a **released record, and this project does
  not rewrite them** — the same rule that governs E-126 and E-133. The correction lives here and in
  `releases/0.49.0.md`, which states the same property in the form that is true.
- **Whose error.** **The architect's**, in a document the architect alone writes. It is the second
  release record of mine to carry a false claim about itself or its subject (E-126 was the first), and
  both were found by reading the record against the tree rather than by any instrument. **No gate
  checks a release record's claims about the tag**, because `consistency-check` is by design a pure
  function of the committed tree and a tag is a ref — which is the correct boundary, and leaves this
  class to a reader.
- **Status:** **CLOSED** (architect, 2026-11-26) **as a record of a false published claim**, not as a
  corrected one. The claim stands in 0.48.0's record for ever; what changes is that 0.49.0's record
  makes the same point without asserting an empty diff.

## E-137 — `releases/0.49.0.md` records exit criterion 9 with one CI run where the criterion requires two, so `fuzz-run` and `miri` were not read for the release commit

- **Found 2026-11-27 by the architect**, while scoping 0.50 and comparing the last four records'
  criterion-9 sections against the cycle document — not by a gate, because no gate read a record's
  criterion-9 section until this milestone added one.
- **RFC:** none
  No RFC is over-claiming: a release record is incomplete against the procedure it
  cites, and the procedure's own text was right.
- **Claim.** `releases/0.49.0.md:277`–`:278`, under *CI for the tagged commit — criterion 9*:
  **"Run | push `45843432462`, head `093ccdf5` — the tagged commit's own run, not a dispatch"** and
  **"Result | 48 success · 0 failure · 2 skipped (`miri`, `fuzz-run`, skipped by design)"**. The
  record's exit-criteria entry for criterion 9 reads only *"see Tag and publish"*, so that section is
  the whole of it.
- **What the procedure requires.** `docs/src/releasing/v0-release-cycle.md` §*Criterion 9 also covers
  the fuzz run, which no push run contains*: `fuzz-run` runs only on `schedule` and
  `workflow_dispatch`, so *"At every cut, **dispatch the workflow against the release commit** and
  read that run too."* `ci-miri` is skipped on push for the same reason. **So two correctness-gating
  jobs are read only in the dispatched run, and 0.49.0's record names no dispatched run.**
- **Tree / what actually happens.** The three cuts before it each name both:
  **0.46.0** push `44911794179` + dispatch `44911793524`; **0.47.0** push `45167759567` + dispatch
  `45167758989`; **0.48.0** push `45708634122` + dispatch `45642086476`, whose row states in its own
  words *"`miri` and all six `fuzz-run` targets are in that 52"*. 0.49.0 is the **first** cut since
  the dispatch step was added at 0.32.0 to record one.
- **What cannot be established, and is not guessed at.** Whether the dispatch was run and left out of
  the record, or never run, **cannot be told from the tree**; settling it would need a GitHub API call
  naming this repository, which this project does not make. It does not change the finding: the record
  is what the project has, and criterion 9's own rule is *"read from the run, never from anything
  else."*
- **Why this is the E-043 family.** The dispatch step exists *because* of this failure — the cycle
  document records that *"0.31.0 shipped while every scheduled run of the old fuzz job had failed for
  three months (E-043)"*. The step added to stop a job being structurally invisible at a cut was the
  step the cut skipped, or failed to record.
- **Whose error.** **The architect's**, who ran that cut and wrote that record. The third release
  record of mine to be wrong about itself or its subject (E-126, E-136), and the third found by reading
  a record against the tree.
- **Not correctable in place.** `releases/0.49.0.md` is a **released record and this project does not
  rewrite them** — the rule that governs E-126, E-133 and E-136.
- **Status:** **CLOSED** (architect, 2026-11-27) **as a record**, with the remedy in the live
  documents rather than the dead one: `v0-release-cycle.md` now **classifies** CI jobs as
  *correctness-gating* (a red one blocks the tag) and *publishing* (`ci-pages` alone — the only job
  carrying `pages: write`, an `environment:` and a `deploy-pages` step — a red one is recorded with its
  run id and what was not published, and does not block the tag), and says which run each kind is read
  from; and **`release-records` now judges criterion 9**: for every record at or above a **derived**
  floor (`0.32.0`, the first to name both), the criterion-9 **section** must name a push run **and** a
  dispatch run. It is **section-scoped and label-based for a measured reason** — a document-scoped
  count of run ids **passes `0.49.0.md`**, which holds three long numbers, two of them decoys
  (`45843464701`, the `release` workflow's own run, and `151289025`, a Pages artifact id). The
  architect specified the document-scoped version first and tested it against this very record before
  it was built. 0.49.0 is **exempt by name in the gate**, and that exemption **goes stale and fails the
  gate** the day the record names both runs.

## E-138 — a negative-test fixture fills the device-mapping table and can break two production services mid-boot, in a release-gated tier

- **Found 2026-11-27 by the implementer**, from a measured baseline boot taken for RFC-0.50-003 — not
  from a failing tier. Reported rather than banked quietly, which is how it reached this register.
- **RFC:** none
  No RFC is over-claiming: nothing in the tree claims the fixture is isolated. **Tracked 0.51** (the
  Summary table's tracking column): not fixed in 0.50 because the remedy is `init`'s startup
  sequencing, no part of the three lines this milestone carries.
- **Claim.** Nothing in the tree claims the fixture is isolated, so **nothing published is false.**
  What is recorded here is an unstated and unbounded interaction: a test fixture can make two
  production services fail, in a suite the release gates on.
- **The fixture.** `crates/services/fjell-neg-test/src/main.rs` (`test_mmio_unmap`, RFC-0.49-002)
  pins the mapping table's bound the only way it can — by reaching it: `let mut vas = [0usize; 96]`,
  then `while n < vas.len() { sys_mmio_map(..) }` until the kernel answers `NoMemory`, then unmapping
  all of them. `MAX_MMIO_MAPPINGS` is **64**. **There is no `sys_yield` in that loop**, and the fill
  runs in `neg-test`'s default sequence, on **every** boot.
- **Why that is not confined to the fixture, measured and not assumed.** `trap/dispatch.rs`'s
  `trap_dispatch` calls **`schedule_next(tf)` unconditionally after every trap**, `UserEcall`
  included, and `handle_timer` additionally sets the preemption flag and calls `request_yield()`. **So
  the scheduler is consulted between every pair of `sys_mmio_map` calls in the fill**, and any task it
  picks during the window between the fill and the unmaps meets a table at 64 of 64. A green
  `test-all` is the scheduler's current choices, **not an invariant**.
- **What it did, once.** In an instrumented baseline `net` boot (a print-only kernel patch in a scratch
  worktree, never committed — it shifts timing), `driver-virtio-net` printed
  **`cannot scan the virtio-mmio region (read 5 of 8 transports, last error code -30)`**.
  `SysError::NoMemory = -30` (`fjell-abi/src/error.rs:39`). It has not recurred in any `test-all` or
  any run of the 0.50 line.
- **The two exposures are not symmetric, and this is the part that matters.**
  `driver-virtio-net` **degrades honestly** — reporting what it read and how far it got is the
  behaviour RFC-0.43-003 built, so a refusal there costs a line of output and no verdict.
  **`storaged` does not degrade: it exits.** Its scan counts a refused map as `unmappable` and
  continues; with every transport refused, `found == 0`, and it prints `storaged: no blk` and calls
  `sys_exit(1)` — a boot with no storage, so `TEST:M8:PASS` (which needs `upgraded`, which needs
  `storaged`) fails. **A release-gated tier can therefore fail for a reason that is not the code under
  test.**
- **The window narrowed in 0.50, by accident rather than by design.** RFC-0.50-003 made `storaged`'s
  scan descend, so on every profile that attaches blk first it needs **one** successful map — slot 7,
  its first attempt — where before it made eight. The exposure is one syscall per boot instead of
  eight; on `transport-order`, where blk is on 6, it is two. Narrower, and not closed.
- **Why it is not fixed here, and why a cheap mitigation would be wrong.** Bounding the fill below 64
  would destroy the fixture's purpose, which is to reach the bound and be refused
  (`MMIO_MAP_TABLE_FULL_REFUSED`, and `MMIO_MAP_TABLE_REUSED` after the unmaps — the pair that proves
  the table is given back). The fix is to run the fill where no production service is still
  discovering: `init`'s sequencing, 0.51.
- **Whose error.** **The architect's by approval** — the fixture was reviewed and accepted at 0.49
  stage 2 without asking what it does to a task the scheduler picks between two of its syscalls — and
  the implementer's by construction. The capacity question was asked of the *table* and never of the
  *machine*.
- **Amended 2026-11-27, at the 0.50.0 cut, and it is the evidence this entry most needed.** The
  paragraph above said the fault *"has not recurred in any `test-all` or any run of the 0.50 line"*.
  **It had recurred, on CI, and I asserted non-recurrence without looking there.** The `ci.yml` push
  run **45845212495**, on `b5d488d` — the 0.49.0 record's follow-up commit, a **documentation-only**
  change — failed its `qemu-negative (net, true)` job. Its artefact's serial log reads:
  **`driver-virtio-net: cannot scan the virtio-mmio region (read 0 of 8 transports, last error code
  -30)`**, and **`NEG:MMIO:MAP_REFUSED_WHEN_TABLE_FULL:PASS` is in the same log** — the fixture had
  the table full at that moment. `-30` is `SysError::NoMemory`.
  **So this is not a timing artefact of a print-only patch:** it is **zero of eight** transports on
  unmodified code on a hosted runner, where the local observation was five of eight under a patch.
  **Measured frequency, bounded to what the API lists: one failure in the thirteen completed `ci.yml`
  runs**, and the one it broke was a release's follow-up commit. The disposition stays **ACCEPTED** —
  disclosed, deliberate, bounded, scheduled — and the bound is unchanged, but *"has not recurred"* was
  wrong and is withdrawn here rather than quietly dropped.
- **Status:** **ACCEPTED** (architect, 2026-11-27) as a **v1.0 limitation**, recorded in
  `v1-limitations.md` row 31, tracked **0.51**.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-0.51-002** (architect, 2026-11-30). **Closed
  by the structure, not by moving the fixture** — which is what the owner's bar rejected when the 0.51
  scope proposed it: moving the fill would have left the starvation reachable by any task and relocated
  only the test. The mapping table now has a **per-owner quota of 16 of 64**, counted on the whole
  `TaskId` and **checked before `Full`**, following the lease table's rule **R-Q** — *"so no one task
  can take the table from everyone else"* — which is how **E-110** was closed in the sibling table.
  **And the two limits are now two values:** `MmioQuotaExceeded (−45)`, retryable, beside
  `MmioTableFull (−46)`, the system is out; `NoMemory` means only the allocator. That is the split
  `fjell-abi/src/error.rs` had already documented twice (`TaskTableFull` *"Distinct from `NoMemory`"*;
  `LeaseQuotaExceeded` beside `LeaseTableFull`) and the mapping table was the third table of the shape
  and the only one without it.
- **Shown by construction, not by the absence of a flake** — which the entry's own measurement made
  necessary: one failure in thirteen runs is invisible to any single run. A host test shows a holder at
  its quota refused **while entries remain**; and in the `mmio` profile `neg-test` holds its full share
  while a **peer** `driver-virtio-net` completes its scan **between** the hold's begin and end lines.
  `storaged` retries a quota refusal 8 times then exits naming it, and exits at once on table-full or
  no-memory. The fixture keeps its assertion, now against its own share. The bound, stated so that whoever next sees it flake
  has the sentence: *a release-gated tier can fail for a reason that is not the code under test, the
  mechanism is a negative-test fixture filling the device-mapping table while production services are
  still scanning, and `storaged` is the one that exits rather than degrades.*

## E-139 — exit criterion 3 was not performed at the 0.50.0 cut, so the first tag named a tree that could not pass CI

- **Found 2026-11-27 by `ci-format`**, on the push run for the tagged commit — **after the tag was
  pushed**, which is the only place it could have been found given what the cut did and did not run.
- **RFC:** none
  No RFC is over-claiming. The procedure is right and the cut did not follow it.
- **Claim.** `docs/src/releasing/v0-release-cycle.md`'s exit-criteria table, row **3**:
  **"Formatting | `cargo fmt --all --check` exit 0"**, listed among the twelve *"all required before
  the tag"*.
- **Tree / what actually happened.** `cargo fmt --all --check` was red from **`3b2248a`** (0.50's line
  1) onward — **93 diffs across 19 files**: the three extracted crates, the five new subchecks,
  `qemu_run.rs` and `storaged`. It survived three review stages, the architect's pre-cut pass, a
  38-tier `test-all`, a 12-gate `release-rehearsal` and 34 consistency subchecks, because **none of
  those runs it**: `release-rehearsal` has no `fmt` step, and criterion 3 is a criterion, not a gate.
  The first tag `0.50.0` therefore named a commit whose CI concluded `failure`, `release-preflight`
  **precondition 7 refused** (*"CI on the tagged commit did not succeed"*), the `create the Release`
  job was **skipped**, and **no Release was created and no crate published** — the mechanism behaving
  exactly as RFC-0.48-003 designed it.
- **The architect's own account of it was wrong, in a commit message, and that is the sharper half.**
  `72c2c9d`'s message states that `cargo fmt --check` *"runs in CI and in NO local gate, no `test-all`
  tier and no exit criterion before criterion 9"*. **The last clause is false: it is exit criterion
  3.** The procedure document was open while that was written. **Fourth instance this milestone of an
  absence asserted from a search that did not cover the place the thing was** — after the two
  `MmioUnmap` comments, the lease-seam grep, and the `services.md` miscount. A commit message is not
  rewritten, so the correction lives here and in `releases/0.50.0.md`.
- **What was and was not at risk.** Nothing shipped: the refusal is what stopped it. The reformat is
  whitespace only and **changed no compiled output** — all 33 artefacts bit-identical to the baseline
  recorded in the first tagged commit, no prebuilt moved — so the 38-tier `test-all` result for those
  images still applies, which is why the fix needed no new QEMU run and the record says so.
- **Why no gate caught it, stated as a boundary and not an excuse.** `release-rehearsal` runs the
  twelve **gates**; the exit criteria are twelve **criteria**, and the two sets are not the same.
  Criteria 1, 2, 3, 9, 10, 11 and 12 are commands or reads a person performs, and **the procedure
  nowhere says which criteria the runner covers** — so a reader who runs the runner and reads its
  table has done six of the twelve and has no prompt for the rest.
- **Status:** **CLOSED** (architect, 2026-11-27). The tree is `fmt`-clean, the criterion is satisfied,
  and the owner authorized moving the tag, nothing having been published from it. **The procedure is
  corrected here too**: the exit-criteria table now says, per row, which criteria `release-rehearsal`
  covers and which it does not, so the runner's green table can no longer read as twelve of twelve.
  **Folding criterion 3 into `release-rehearsal`** — one command, mechanically checkable, and the
  thing that would actually have prevented this — is **0.51's**, with the rest of the
  criteria-outside-the-runner question: a code change after a verification run is what this cut has
  already had to do once.

## E-140 — the release record's exit-criteria table was dropped from two records, and one of them hid an unmet criterion

- **Found 2026-11-28 by the architect**, while scoping 0.51 and checking whether 0.50 was closed — not
  by a gate, because no gate read a record's exit-criteria section until this milestone added one.
- **RFC:** none
  No RFC is over-claiming: a release record omitted a required part and the requirement is right.
- **Claim.** `docs/src/releasing/v0-release-cycle.md`'s *Required artifacts per release* says a release
  record contains **"the exit-criteria table above, with real command output for each row"**.
- **Tree / what actually happened.** Measured over every record:

  | Records | Exit-criteria rows |
  |---|---|
  | 0.40.0 – 0.42.0 | 11 (before criterion 12 existed) |
  | **0.43.0 – 0.48.0** | **12 — six consecutive records following the rule** |
  | **0.49.0, 0.50.0** | **0 — prose naming three criteria** |

  **Both of the empty ones are the architect's.** The format was carried for six releases and dropped
  two cuts before it was needed.
- **Why it is not bookkeeping.** `releases/0.50.0.md` says *"All twelve are met. The ones worth
  naming:"* and then names three. A reader has the project's word that twelve criteria passed and the
  evidence for three — and **in that record's case one of the nine unshown was not met**, which is
  **E-139**: `cargo fmt --all --check`, exit criterion 3, was never run, and the first `0.50.0` tag
  named a tree CI refused to publish. **A table demanding real output for row 3 could not have left it
  silently unrun.** The format that would have prevented E-139 existed and had been abandoned.
- **The owner's second bar, in the document that exists to satisfy the first.** *"A page that reads as
  a claim"* is on the owner's list of defects rather than polish, and this cycle's own justification for
  the record is that **"a tag without a record is a claim without evidence"**. A record that asserts
  twelve and evidences three is that failure inside the instrument built to prevent it.
- **Not correctable in place.** `releases/0.49.0.md` and `releases/0.50.0.md` are **released records and
  this project does not rewrite them** — the rule governing E-126, E-133, E-136 and E-137. **Nor may
  they be back-filled:** a table of figures reconstructed after the cut is the opposite of *"real
  command output for each row"*, and would be the same defect wearing the right shape.
- **Whose error.** **The architect's**, in the document the architect alone writes, and the **fourth**
  release record of mine to be wrong about its own subject (E-126, E-136, E-137). All four were found
  by reading a record against the tree or the procedure rather than by any instrument.
- **Status:** **CLOSED** (architect, 2026-11-28). The format is restored at the 0.51 cut and
  **`release-records` now judges it**: a record at or above a **derived** floor (`0.43.0`, the first to
  carry the table) must have one evidenced row per exit criterion, **the criteria read from the cycle
  document's own table rather than a count typed into the checker** — so a thirteenth criterion turns it
  red until a record carries thirteen. Shown red first against the real records with no exemption, where
  **exactly `0.49.0` and `0.50.0` fail and nothing else**; both are then named exemptions citing this
  entry, each going stale the day its record carries the table — which it never will, so the exemptions
  are permanent and say why.

## E-141 — the generation bump 0.49 put on a destroyed task's CSpace made a reused slot unusable, and the property justifying it was one nothing could exercise

- **Found 2026-11-28 by the implementer**, while building 0.51's restart path, after chasing an
  **intermittent** `NEG:HARNESS:WRONG_ERROR` that was already in the tree. Found only by making
  `svc-timeout` print the error it received.
- **RFC:** **RFC-0.49-001** (D4/D5), whose text is `Implemented (0.49.0)`.
- **Claim.** RFC-0.49-001 D4 bumps **every** slot's generation when a task's CSpace is reset on
  destroy, so that *"a stale handle must not reach the new occupant's capability"*. `destroy`'s own
  comment carries it: *"every slot generation bumped (so a stale handle names nothing, and the next
  occupant's grants are not refused by `install_raw` against the predecessor's capabilities)"*.
- **Tree / what actually happens.** **A `CapHandle` is `(generation << 16) | slot`** (`handle.rs:23`)
  and **every service image addresses its capabilities by the raw slot number its image was built
  with** — a generation-**0** handle. After a destroy, the slot's generation is no longer 0, so the
  next occupant's grants land at a non-zero generation and **every call the new task makes through one
  of its own handles is refused `GenerationMismatch (−42)`**. **A task spawned into a reused slot could
  use none of its capabilities** — and since a restart reuses the destroyed task's slot, **no restart
  could ever have worked.** Whether a service was affected depended on whether a destroy had happened
  before it spawned, which is why the symptom was intermittent.
- **The protection it was justified by is one nothing can exercise.** A handle is meaningful **only in
  the CSpace of the task that presents it**; the only holder of handles into a destroyed task's CSpace
  is that task, which no longer exists, and the kernel's per-index structures (endpoint queues, reply
  edges, waiters, IRQ lines) are **purged by `destroy`** in the same pass. So between incarnations the
  bump protected against nothing. **Within an incarnation it is live and is kept:** the generation still
  moves on every `cap_delete`/`cap_revoke`, so a task's own stale handle to a slot it has released and
  that has been re-granted is still refused.
- **Fixed by RFC-0.51-001:** `CSpace::begin_incarnation()` at the start of a spawn's grant section
  returns **empty** slots to generation 0 — the state a never-used slot is in, which is the state the
  images' raw slot numbers are valid for. A slot still holding a capability keeps its generation.
- **Shown both ways, deterministically.** A host test asserts the defect and the fix in one function
  (`cspace.rs`: reset-then-grant leaves the raw gen-0 handle refused; the same sequence with
  `begin_incarnation` between reaches it). At a boot, `neg-test` now spawns and destroys one
  `svc-timeout` first **so the real one is certain to land on a reused slot**: with the fix the `svc`
  profile is green; **with the call removed it is red every time** (`svc-timeout: probe got -42`).
- **Whose error.** **The architect's.** I wrote D4 and D5, reviewed the implementation over four
  stages, and the justifying property was mine. **The evidence was in the tree across two cuts** — an
  intermittent negative-tier failure — and I did not chase it; 0.50's `qemu-records` discloses that it
  does **not** check whether a recorded profile's content is current, which is the gap that let an
  intermittent red sit unexplained. *(The three `FAIL` summaries the implementer found were in the
  working tree, not committed: no released artefact carried them, and the only committed `FAIL` is
  `store`'s, which is declared NOT-GATED. The defect was real; its committed footprint was not.)*
- **Status:** **CLOSED** by **RFC-0.51-001** (architect, 2026-11-28). RFC-0.49-001 keeps
  `Implemented (0.49.0)` — its mechanism shipped and worked as written; what was wrong is the property
  the mechanism was justified by, and this entry is where that is recorded, with D4's stale-handle
  sentence **narrowed to within an incarnation**.

## E-142 — a released record said an erratum was closed while the register and Gate 9's list still described the defect as live

- **Found 2026-11-30 by the architect**, at the 0.51.0 cut, while checking which errata the milestone
  changed — not by a gate, because no gate compares a release record's closure claim with the register.
- **RFC:** none
  No RFC is over-claiming. The work was done and recorded in the RFC; what was not done is the
  register's and Gate 9's half of the closure.
- **Claim.** `releases/0.50.0.md:130` — a **released record** — heads its section
  *"RFC-0.50-001 — the kernel's decidable logic runs outside a boot **(closes E-134)**"*.
- **Tree / what actually happened.** From 0.50.0 shipping until this cut, **four days**, the register's
  **E-134** entry carried `**Status:** **ACCEPTED**` with no `Resolution:` bullet, its Summary row read
  `ACCEPTED (v1.0 limitation)`, and **`v1-limitations.md` row 29 — Gate 9's *"single authoritative
  list"* — described the defect in the present tense and was false in every clause**: *"`cargo test -p
  fjell-kernel` does not build (19 errors…)"* (it exits **0**), *"The crate's **27 `#[test]`
  functions** … are therefore **never compiled**"* (the crate has **0**), and the host-test counts
  *"(996 lib, 1719 bins)"* (1139 / 1884 at this tip).
- **Why no instrument caught it, and the gap is narrow and nameable.** `errata-limitations` requires
  every **ACCEPTED** erratum to have a limitations row — E-134 had row 29, so it passed, and the check
  has no opinion on whether the row is *true*. `closed-erratum-prose` checks the opposite direction (no
  live file may assert a **closed** defect as live). And **nothing compares a release record's
  `closes E-nnn` against the register's status for that entry** — a one-line comparison, in the family
  of `errata-limitations` and `closed-erratum-prose`, which both exist because this register's
  agreement with the documents around it is not self-evident.
- **The E-114 family, one layer out.** E-114 recorded *"four closed errata still read as live in their
  own entry bodies"* and noted that **the register's internal agreement is checked by nothing**. This is
  the same defect between the register and the two documents that consume it.
- **Whose error.** **The architect's.** At the 0.50.0 cut I closed E-135, filed E-137 and E-138,
  rewrote row 30 and amended a standards row — and did not close the erratum that milestone's **first
  line** was about. The record I wrote says it closes E-134; I wrote both sides and they disagreed.
  **The fifth release record of mine to be wrong about its own subject** (E-126, E-136, E-137, E-140).
- **Not correctable in place.** `releases/0.50.0.md` is a released record; its claim was **true of the
  tree** and stays as written. What was wrong is the register and row 29, and both are corrected at this
  cut.
- **Status:** **CLOSED** (architect, 2026-11-30). E-134 now carries its `Resolution:` bullet and a
  CLOSED Summary row; row 29 is rewritten as what the closure left. **The remedy beyond this instance
  is a check** — a release record's `closes E-nnn` compared against that entry's status — **and it is
  0.52's**, named in the bank rather than built after a verification run.

## E-143 — RUSTSEC-2026-0620 against `curve25519-dalek 4.1.3`, found by the gate at the 0.51.0 cut and patched rather than accepted

- **Found 2026-11-30 by `ci-dependency-advisories`**, on both CI runs for the first `0.51.0` tag —
  **mechanically, which is what that criterion is for.** The advisory was published **2026-11-29**; the
  0.50.0 cut's run three days earlier read database `c9f6c91a…` and was green. An external event, not a
  change in this tree.
- **RFC:** none
  No RFC is over-claiming; a published advisory landed against a crate in `Cargo.lock`.
- **The finding.** `VULNERABLE RUSTSEC-2026-0620 curve25519-dalek 4.1.3 patched: >=5.1.0`, advisory
  database `05e4504a7e156a2c313ce29dd5b4c15cd76ce1dc`. Title: *"Scalar Multiplication Arithmetic Bug in
  AVX-512 Backend"*. The advisory's own words: *"Any user using the AVX-512 backend … could have
  produced incorrect outputs on computations involving a scalar multiplication on an attacker-chosen
  Edwards or Ristretto point"*, and *"No other backends are affected: `serial`, `fiat`, and `simd`
  (AVX2) are all fine."* For `ed25519-dalek` it says the worst case is that *"a valid signature under an
  attacker-chosen public key would appear as invalid"* — a **false negative**, fail-closed.
- **Reach, read before severity** (the rule the release cycle states for this criterion). Three bounds,
  each established by reading rather than reasoning:
  1. **The affected code was not compiled in any build this project makes.** Every AVX-512 path in
     `curve25519-dalek 4.1.3` is `#[cfg(all(curve25519_dalek_backend = "simd", nightly))]`
     (`src/backend/mod.rs:49`, `:56`, `:91`, `:103`), and its `build.rs:38`–`:43` sets that `nightly`
     cfg **only** when `rustc_version::version_meta().channel == Channel::Nightly`. The toolchain is
     pinned **stable `1.100.0`**, and CI's toolchain action refuses a rustc that is not the declared
     channel. **`RUSTC_BOOTSTRAP=1`, which `ci.yml` sets workspace-wide, permits unstable features
     without changing the reported channel** — so it does not reach this.
  2. **Nothing shipped links it.** `ed25519-dalek` is an **optional** dependency of
     `fjell-sig-ed25519`, behind its `sign` feature; **no service or driver image declares it**, and
     the published crates `fjell-os` and `fjell-abi` have no third-party dependencies at all.
  3. *The architect's machine does have `avx512ifma` and `avx512vl`, so the CPU gate would have passed.
     It is the compile gate that does not, which is why the bound is stated as "not compiled" and not
     as "no capable hardware".*
- **Patched, not accepted — and this is the disposition worth recording.** The release cycle permits
  *"an accepted-risk statement under the existing rule: the finding is an erratum, ACCEPTED by the
  architect, with a limitation in `v1-limitations.md`"*. **That path was available and was not taken**,
  because a fix existed and was verified: `fjell-sig-ed25519`'s `ed25519-dalek = "2"` → `"3"` resolves
  **`ed25519-dalek 3.0.0` → `curve25519-dalek 5.1.0`**, at or above the patched version, and the crate
  **compiles unchanged** — no API migration. Accepting would have left a tag the automation could not
  publish from (`release-preflight` precondition 7 requires CI success), so acceptance would have been
  a statement without a release.
- **Verified before the tag moved, and the signing path run rather than assumed** (E-012's standing
  rule): all **6** host tiers PASS; **0 prebuilts moved** and `repro-check --skip-build` reports 33
  artefacts identical, so no image changed and the QEMU tiers' results stood; the project's own
  `dependency-advisories.sh` run locally against the **same** database commit — **PASS, 257 + 24
  packages, 0 days old**; and a real sign/verify round-trip with a throwaway key printed
  `verify-bundle-sig: PASS`, with **both controls** — a wrong public key gave
  `FAIL — SigVerifyFailed` and one appended byte gave `FAIL — Tampered: bundle digest mismatch`.
- **What it cost, and what that says about the criterion.** The first `0.51.0` tag was refused by the
  mechanism (precondition 7) and **moved on the owner's authorization**; nothing was published from it.
  **Criterion 11 did exactly what RFC-0.32-004 §A wrote it for** — it read what is known to be wrong
  with the dependencies, on the day, against a database one day old, and it caught an advisory
  published the day before the cut.
- **Status:** **CLOSED** (architect, 2026-11-30) by the dependency bump in the 0.51.0 release commit.
  **No `v1-limitations.md` row**, because none is owed: the row the cycle requires accompanies an
  **ACCEPTED** finding, and this one is patched.

## E-144 — the Release workflow waits 30 minutes for a CI run that now takes 77, so every cut's first verify run fails

- **Found 2026-11-30 by the architect**, at the 0.51.0 cut, when the release workflow failed on a tag
  whose CI then concluded **success** on both runs.
- **RFC:** none
  No RFC is over-claiming. `RELEASE_CI_WAIT_MINUTES` was a sound bound when it was written and the
  thing it bounds has outgrown it.
- **Claim.** `docs/src/releasing/v0-release-cycle.md`, on the workflow's preconditions: *"CI on that
  commit concluded `success` (it **waits up to `RELEASE_CI_WAIT_MINUTES`, default 30**, and **a timeout
  fails — it never publishes**)"*.
- **Tree / what actually happened.** Release-workflow run **46346475827** refused with
  *"precondition 7: CI on the tagged commit did not finish in the allowed wait: a run is still in
  progress, after 30 minute(s)"*. Both CI runs on that commit then succeeded — push **46346459354**
  (49 success, 2 skipped by design) and dispatch **46346524441** (55 success, 1 skipped). **The refusal
  was a timeout, not a verdict.**
- **And it is a trend, stated as one because a single observation is what E-133 records the cost of
  misreading.** Push-run wall time at the last four cuts:

  | Cut | Commit | Push run |
  |---|---|---|
  | 0.49.0 | `093ccdf` | **6 min** |
  | 0.50.0, first tag | `4832229` | 13 min |
  | 0.50.0 | `f1aae24` | **30 min** |
  | **0.51.0** | `d8ab653` | **77 min** (its dispatch run: **119 min**) |

  **The bound was exactly at its limit at 0.50.0 and is now exceeded by 2.5×.** So this is not
  contention on the day: **every cut from here fails its first verify run and needs a manual re-run**,
  in the one mechanism the project automated precisely so that a tag would publish without a human
  step.
- **What it does not cost.** The refusal writes nothing: no Release, no half-state, nothing published —
  and precondition 6 refuses to duplicate, so **the re-run is safe and is what the cycle already
  prescribes** (*"Fix the cause and re-run the job"*). The re-run at this cut succeeded: `verify the
  tag` and `create the Release` both green, Release published `2026-11-30T05:23:36Z`. **What changed is
  that the failure is now predictable rather than exceptional**, and a documented recovery for an
  exceptional case is a manual step when the case becomes the rule.
- **Why it is not fixed at this cut.** `RELEASE_CI_WAIT_MINUTES` lives in the workflow, and a tag-push
  workflow is read from **the tag's own tree** — so changing it would require moving the tag a **third**
  time, for a defect whose documented remedy is a re-run that worked. The architect judged a third tag
  move disproportionate; the owner authorized the second one for a security patch, which is a different
  weight of reason.
- **Status:** **ACCEPTED** (architect, 2026-11-30) as a v1.0 limitation, recorded in
  `v1-limitations.md` row 32, tracked **0.52**. **The remedy, named rather than left open:** either
  raise the bound with a margin derived from recent runs rather than a guess, or — better — stop polling
  and have the verify job **trigger on CI completion** for that SHA, which removes the bound instead of
  re-tuning it. The second is the shape that cannot go stale again.
- **CLOSED** (architect, 2026-12-01, reviewing 0.52's line 2). **The second remedy was taken: the bound
  is removed, not raised.** `RELEASE_CI_WAIT_MINUTES`, the compiled `DEFAULT_CI_WAIT_MINUTES` and the
  polling loop are **deleted**, and a host test scans only the production half of
  `release_preflight.rs` — everything before `#[cfg(test)]`, so it cannot be satisfied by its own search
  strings — for `sleep(`, `Instant`, `deadline` and both constants. `release-preflight` now reads CI
  **once**: `success` → ready, any other conclusion → **refused** (exit 1, `publish` skipped), still
  running or no run yet → **deferred** (exit 0, nothing published). `release.yml` gained a second
  trigger, `workflow_run` on `ci` completing with `branches: [main]`, which finishes the deferred case;
  `publish` runs only on `needs.verify.outputs.ready == 'true'`, written only by an online `Ready`, so
  an early death leaves it unset and the shape **fails closed**. Verified at review: `ci.yml` triggers
  on `push: branches: [main]` only, so CI for a release commit is always triggered by the **main** push
  — its `workflow_run.head_branch` is `main` and its event is `push`, which is what the filter and the
  job's `if` require — while the weekly schedule and `workflow_dispatch` runs are correctly excluded by
  that same `if`, so a dispatch cannot trigger a publish.
- **Confirmed on the 0.52.0 tag, which was this path's first real execution — both halves.** CI was
  still queued when the tag was pushed, so the tag-push run (`46643756681`) **deferred**: green,
  `create the Release` **skipped**, nothing published, and its log said so — *"DEFERRED … CI has not
  concluded … this workflow runs again when `ci` concludes for that commit"*. When `ci`
  (`46643666912`) concluded **success**, the `workflow_run` trigger fired and run `46648522095`
  published, **with no manual intervention** — where 0.51.0's identical situation expired the old
  30-minute wait and needed `verify the tag` re-run by hand. The criterion-9 dispatch run created **no
  `release` run at all**, because it was raised on the tag ref and the trigger is filtered to
  `branches: [main]` — one level earlier than the job's `if`. **What has still never run is the other
  order**, where CI has already succeeded before the tag is pushed and the publish should happen on the
  spot; that is recorded in `v1-limitations.md` row 32.

## E-145 — the first-contact page's three derived-elsewhere figures were stale, two of them since the milestone that fixed the instrument producing them

- **Found 2026-11-30 by the architect**, when the owner asked whether the new-user and installation
  guides were *kind and easy enough* and the architect read the root `README.md` as a stranger would.
- **RFC:** none
  the defect is in a published figure, not in an RFC's normative text.
- **Claim.** `README.md` — the page GitHub shows first, before the book — stated **286** audited,
  classified `unsafe` boundaries **twice** (the Overview and the Design Notes table), **32** MMIO
  sites, and **20** in-scope threats.
- **Measured, each against the tool or document that owns the figure, not against a grep:**

  ```
  unsafe sites   claimed 286   fjell-unsafe-audit says  362
  MMIO sites     claimed  32   fjell-mmio-audit   says   43
  in-scope       claimed  20   threat-model-v1.md has    23  (T1..T23)
  ```

- **The sharp part is not the staleness, it is when it happened.** Both audit figures went stale at
  the moment this project **fixed the instrument that produces them**. **E-131** found that
  `unsafe-audit` could not see 48 of the tree's `unsafe` declarations and closed on 2026-11-24, which
  *raised* the count from 291 toward today's 362. **E-125** found that `mmio-audit`'s count was a
  function of the developer's machine — 490 in a working tree holding scratch clones against **41** in
  a pristine clone of the same commit — and re-scoped the tool to `git ls-files`. Each of those
  milestones corrected a number and **left the first-contact page stating the pre-correction one.**
  The Overview's sentence even hands the reader `cargo run -p fjell-unsafe-audit`, **the command that
  disproves the figure in the same sentence.**
- **A natural experiment, which is the whole argument for the fix.** That page carries six
  maintained figures. The **two** a gate already derived — the readiness counts `56 DONE, 2 IN
  PROGRESS, 3 DEFERRED, 0 OPEN` and `252 files in done/`, both added at 0.48 by `landing-page` — were
  **both right.** Of the four nothing derived, **three were wrong.** No opinion about documentation
  discipline is needed; the page measured itself.
- **The reviewer's own error, recorded because it is the same lesson.** The architect first reported a
  **fourth** wrong figure, the ADR count, on the strength of
  `git ls-files 'docs/src/adr/*.md' | wc -l` returning **43** against the page's **41**. That glob
  crosses `/` in git's pathspec syntax, so it swept `superseded/` **and** counted two `README.md`
  indexes as records. Four methods gave four answers — 32, 31, 43, 41 — and **41, the page's own
  figure, was right.** This is `feedback-text-match-is-a-hypothesis` exactly: a glob is not the
  instrument that owns the question. It was caught by the gate being written at the time, which failed
  on the architect's own correction before any commit, and the counting rule now lives in the library
  with a test that pins the nested-`README.md` case.
- **Fixed, same commit.** The three figures corrected; the ADR sentence now states its split
  (31 current and 10 superseded) so that *"how many ADRs"* has one answer rather than four; and
  `landing-page` now **derives** the threat count (from `threat_model::sections`, the parser that
  already owns it) and the ADR count (`adr_pages`, over the one named subtree). The two audit figures
  are **not** derived, which is **E-146**.

## E-146 — the landing page's `unsafe` and MMIO figures stay ungated, because the tools that own them are bin-only and a second parser here would be the defect

- **Found 2026-11-30 by the architect**, as the part of E-145 that a correction does not fix.
- **RFC:** none
  the gap is in a check's reach, not in an RFC's normative text.
- **Claim.** E-145 corrected three figures and gated two of them. The `unsafe` site count — stated
  **twice** on the page — and the MMIO site count are still hand-maintained, so they will drift again,
  and the history in E-145 shows they drift precisely when the project improves the instrument.
- **Why they are not gated, stated rather than left silent.** `fjell-unsafe-audit` and
  `fjell-mmio-audit` are **`[[bin]]`-only crates with no `[lib]` target**, so `landing-page` cannot ask
  them for a count. The alternatives are both worse than waiting: re-implementing their scans inside
  the check would be **a second parser for a figure another tool owns**, which is the defect
  `syscall_table` exists to prevent and which E-125 shows is hard to get right — that tool needed a
  `git ls-files` scope and one deliberate self-exclusion to be correct at all; and shelling out to the
  binaries from a subcheck would make a documentation gate depend on a release-length build.
- **The gate says so on every run**, rather than passing quietly over its own gap:
  *"NOT derived, because the tools that own them are bin-only and a second parser here would be the
  defect: the `unsafe` site count (stated twice) and the MMIO site count."* A stated gap, not a silent
  one.
- **Status:** **ACCEPTED** (architect, 2026-11-30) as a v1.0 limitation, recorded in
  `v1-limitations.md` row 33, tracked **0.52**. **The remedy, named rather than left open:** give both
  tools a `[lib]` target exposing the count their binary already computes, and have `landing-page` ask
  it — the same shape `threat_model::sections` already provides for the threat figure. That is a
  scoped change to two tools, not something to bolt onto a subcheck while a cut is being reviewed.
- **CLOSED** (architect, 2026-12-01, reviewing 0.52's line 3). Both tools gained a library target
  holding the scan, **and the binaries call it** rather than keeping a copy — the constraint that
  decided whether this helped or harmed. `landing-page` asks the same functions and now derives **all
  six** of `README.md`'s figures, printing no gap. Verified at review: `fjell-unsafe-audit` reports
  **362** and `fjell-mmio-audit` **43**, the gate's line states both, and mutating the `unsafe` figure
  in **each** of the two places it appears goes red **naming which** — *"says 999 audited `unsafe` sites
  in its table"* for the table, distinctly from the prose. The dev team also captured both binaries'
  stdout, stderr and exit code over **26 invocations**, 6 of them on a scratch repository with real
  findings, because the clean tree never enters the branches that moved. What remains is a review
  obligation rather than a gate — nothing forbids a future change re-implementing a count beside the
  library — and is recorded in `v1-limitations.md` row 33.

## E-147 — `cargo xtask --help` named 19 of its 39 subcommands, and the missing twenty included the one the README's own Quick Start tells a reader to run

- **Found 2026-11-30 by the architect**, walking the installation path as a newcomer after the owner
  authorised doing so. The owner's question was whether the new-user and installation guides were
  *kind and easy enough*; this is what the walk found, and it is not in a guide.
- **RFC:** none
  the defect is in a tool's own help text, not in an RFC's normative text.
- **Claim.** `cargo xtask --help` prints a hand-written list of subcommands. The dispatch in
  `crates/fjell-tools/src/main.rs` has **39** arms. The list named **19**.
- **The twenty it did not name**, every one of which runs: `abi-snapshot`, `bench`,
  `callsite-audit`, **`fleet-demo`**, `host-bin-tests`, `host-lib-tests`, `install`, `key`,
  `lint-allow-report`, `list-negative-categories`, `package-release`, `provision-dev`, `publish`,
  `readiness-check`, `repro-check`, `schema`, `sign-bundle`, `toolkit`, `two-build-check`,
  `verify-bundle-sig`.
- **Why `fleet-demo` is the one that matters.** The repository's own `README.md` — the first page
  GitHub shows — has a *Quick Start* block that tells the reader to run
  `cargo xtask fleet-demo deploy`, and the whole Three-Node Fleet Tutorial is built on the command. A
  newcomer who followed that documentation and then did the obvious next thing, asking the tool what
  it can do, **was told the command did not exist.** Nothing about that is recoverable by reasoning:
  the reader's choice is to disbelieve the documentation or disbelieve the tool, and both are wrong.
- **The milder half, stated because it bounds the defect.** Nothing in the list was fake — the check
  added here tests both directions and found **no** phantom entry. The help under-reported; it never
  offered a command that cannot run.
- **This is a family, not an instance, and the family already has a name.** **E-025** wrote it down:
  *"the skip list is an explicit enumeration that drifts from reality … adding `.git-exclude` to it
  fixes today's instance and leaves the family intact."* **E-125** then found a fourth member that had
  survived roughly seventeen milestones. It is also **0.50's theme** — the published description of an
  interface not matching the interface, which `syscall-doc` holds for the syscall tables — appearing on
  the **operator-facing** surface, where nothing was checking.
- **Found only by running the thing.** No gate, no tier and no subcheck reads the help text; the 35
  subchecks in force at the time all passed on the tree that carried this. It surfaced because the
  owner authorised walking the installation path and the first step of orienting oneself in a tool is
  `--help`.
- **Fixed, same commit.** `usage()` now lists all 39, grouped by purpose, preserving every existing
  line's wording verbatim and adding the twenty with the argument shapes each command itself reports;
  it also states that most subcommands print their own usage when run with no arguments, which was
  verified against `key`, `schema`, `rfc`, `evidence`, `toolkit`, `fleet-demo` and `publish` rather
  than assumed. **New subcheck `xtask-help`** (36 now) holds the list equal to the dispatch in both
  directions, fails loudly rather than vacuously if it ever reads no arms at all, and was shown RED on
  the real tree against the real defect — `fleet-demo` deleted from the help gives
  *"does not name 1 subcommand(s) the dispatch has … [\"fleet-demo\"]"* — and GREEN on restore.

## E-148 — three documents described a per-record checksum, a read path and mirror redundancy for the state store; none of the three existed

- **Found 2026-12-02 by the implementer**, building 0.53's line 1 against the specification rather than
  against the four `store` markers — which is the constraint the handoff set, and this is what it caught.
  Confirmed by the architect at the 0.53 review.
- **RFC:** none
  the defect is in published descriptions of a format, not in an RFC's normative text.
- **Claim.** `docs/src/adr/0007-append-only-state-store.md` and `docs/src/abi/v0.1-inventory.md`
  described a store that detects record corruption by CRC32, chooses between two superblock mirrors on
  read, ignores a partial tail and recovers a valid prefix. **None of it was implemented.**
- **Measured, one claim at a time:**

  | Document | What it said | What the tree had |
  |---|---|---|
  | ADR-0007 `:47` | *"CRC32 is computed on write but not yet verified on recovery scan"* | **Neither.** `RecordHeader::new` wrote `crc32: 0`; `is_valid()` compared **only the magic** |
  | ADR-0007 `:79` | *"Store corruption detection (CRC32 per record)"* | none |
  | ADR-0007 `:39` | *"CRC32 on read. Recovery chooses the mirror with the higher valid generation"* | **no read path existed anywhere in the tree** — no `from_bytes`, `parse`, `read_*`, `load_*`, `recover_*` or `verify_*` for a superblock, record or log |
  | ADR-0007 `:71`–`:72` | *"both mirrors are written identically on each checkpoint"* | `init` contains **zero** references to `LBA_SUPERBLOCK_B`. **Mirror B has never been written** |
  | `v0.1-inventory.md:245` | *"CRC32 per record \| partial tail ignored; prefix recovered"* | three behaviours, none of which existed |

- **The sharpest part: the tree said so, in writing, beside the documents that denied it.** The crate's
  own doc comment read *"`crc32` is written as it stands and is `0`: nothing computes a record …"*. So
  the specification and the implementation disagreed **in prose, in the same repository**, and nothing
  compared them for the eight milestones since the frozen schema was first generated at v0.33.0.
- **This is 0.50's theme — a published description that does not match the interface — in a format
  specification, and it is the most consequential instance so far.** E-145 and E-147 were counts on a
  landing page and a command list. **This one an auditor would have read as a safety property.**
- **Why no gate caught it.** `syscall-doc` holds the syscall tables to the tree and `landing-page` holds
  six figures to their sources, but **nothing compares a format's documented behaviour with the code
  that implements it** — and the one artefact that could have, the frozen schema, pins the *layout*,
  which was correct throughout. A frozen byte layout says nothing about whether a field is computed.
- **Fixed at 0.53 (`89bf71c`).** The record checksum exists and is checked; the parse direction and the
  recovery policy exist as a pure function with **no write path**; `RECORD_HEADER_VERSION` moved **1 →
  2** because the layout is unchanged and the **meaning of four bytes** changed, so a version-1 record
  now reads as `BadVersion` rather than as a record whose checksum happens to be zero. ADR-0007 carries
  a dated *"Amended at 0.53"* section stating each false claim, appended without editing the text above
  it. **What is not fixed is the boot path: E-149.**
- **Amended 2026-12-02, at the 0.53.0 cut: the sweep above stopped at three documents and there were
  seven.** Criterion 8's re-read — *"no doc asserts behaviour the tree does not have"* — found the same
  false claim in four more places, each written independently of the others:

  | Document | What it said | Why it was false |
  |---|---|---|
  | `docs/src/security/threat-model-v0.1.md:191` | under the heading **Current enforcement (v0.1.2)**: *"includes CRC32 … and is **rejection-checked on recovery** (M5). Partial tail records are ignored on recovery"* | nothing read a record to check anything |
  | `docs/src/internals/negative-tests.md:142` | *"Store corruption rejection **is part of** the M5 + M6 recovery path"* | there was no recovery path to be part of |
  | `tests/qemu/profiles/store.toml:3`–`:4` | *"the CRC32 / partial-tail rejection **is part of the M5 baseline**"* | **contradicted by `not_gated_reason` five lines below it, in the same file** |
  | `docs/src/audit/evidence-export-audit-v0.1.md:34`–`:35` | `Partial (CRC32 rejection)` and **`Yes (recovery log)`** across four channels | **no recovery log exists or ever has**; nothing emits one |

  **The threat model is the one that matters.** The first three instances were specifications and test
  scaffolding; this one is the document an auditor opens to learn what protects the store, and it told
  them the store rejects corruption, under a heading that says *Current*. All four are corrected in this
  cut's version-bump commit, each with a dated note stating what it had claimed.
- **The lesson is mine, not the implementer's.** They found the defect against the specification and
  reported three documents; I confirmed three and filed the entry on three. **This project's own rule is
  that retracting a claim means sweeping every instance with a grep** — the rule exists because a
  correction in four documents once missed a fifth that stayed published for two days (E-142's family) —
  and the grep that would have found these four (`git grep -i crc32 -- docs/ tests/`) is one command,
  which I did not run until the cut. **An erratum about documents drifting from the tree, filed from an
  incomplete sweep of the documents.**

## E-149 — the boot formats the state store on every boot without reading it, so recovery protects the module and not the system

- **Found 2026-12-02 by the implementer**, while building the recovery policy; reported in the 0.53
  review request as a finding the architect should read. Filed by the architect at that review.
- **RFC:** none
  the defect is in a service's boot path.
- **Claim.** 0.53 made *"never destroy what you cannot parse"* **unexpressible** in `recovery.rs` — its
  `SectorSource` has a `read_sector` and no write of any kind, and the only verdict permitting a format
  requires **both mirror sectors to be entirely zero**. **The boot does not use it.** `init` writes
  superblock A and the first log sector **unconditionally, on every boot, without reading any of them**,
  so **a damaged store is overwritten before anything looks at it** — and the property now holds of the
  module while failing of the system.
- **Measured:** three unconditional `storaged_write` calls in `crates/services/fjell-init/src/main.rs`
  (LBA 193, `LBA_SUPERBLOCK_A`, `LBA_LOG_START`), no `READ_` tag used anywhere in that path, and the only
  conditionals are error checks on the write's own result. **Mirror B is never written at all**, which is
  E-148's fourth row.
- **Why it was right not to fix it inside 0.53's line.** A boot-path change that formats **less** needs a
  scenario that proves it formatted less, and that scenario is the half (c)(d) the architect had already
  offered as 0.54. Changing it without one would replace a known-bad boot with an unproven one.
- **Status:** **ACCEPTED** (architect, 2026-12-02) as a v1.0 limitation, recorded in `v1-limitations.md`
  row 34, tracked **0.54**. **The remedy, named rather than left open:** `init` reads both mirrors and the
  log first, formats **only** when the verdict's own `may_format()` is true — not a fresh test written at
  the call site — prints the report either way, and writes **both** mirrors so ADR-0007's sentence becomes
  true. **This is the prerequisite for 0.54's scenario**, in the implementer's own words: without it *"the
  scenario is destroying the evidence it exists to examine."*
- **Amended 2026-12-02, at the 0.53.0 cut, having read the boot path line by line rather than by its
  write count.** Three things are sharper than the entry above, and one of them changes what 0.54 must do:
  1. **The write that looks like the mirror write is not one.** `init` builds a *second* superblock
     (`StoreSuperblock::new(2)`, with `log_tail_seq` and `active_checkpoint_seq` set), seals it, prints
     `M6: checkpoint created` — and writes it to **`LBA_SUPERBLOCK_A` again**. So the store ends every
     boot with generation 2 in mirror A and **mirror B blank**, and the code that reads like redundancy
     is an overwrite of the sector it just wrote.
  2. **The correct shape is already in the same function.** Eight lines further down, the boot-control
     block *is* written to both `LBA_BOOT_CTL_A_START` and `LBA_BOOT_CTL_B_START`, and prints
     `M6: boot-control mirror valid`. The remedy for the store is a copy of its neighbour, not a design.
  3. **`M6: store formatted or recovered` names an outcome the code cannot produce.** That path can only
     format; *"or recovered"* has never once been true. It is not in any profile's `expected_markers`
     (only in historical evidence logs, which are not rewritten), so it is free to fix — but it is a
     service source change, hence a boot mutation, and it is **not** made at a cut. It belongs with the
     remedy, where the boot can finally do both and the marker must say **which**: an operator reading
     `formatted or recovered` after a disk fault cannot tell whether their state survived.
- **A fourth write, not counted above, is now E-150** — the ramp pattern `init` writes to LBA 193 as a
  block-I/O smoke test, which is the log's first sector. **Fixing this entry alone would activate it**,
  so the two are one change.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-0.54-001** (architect, 2026-12-04, at the round-5
  review). The boot's store path is now `crates/services/fjell-init/src/store_boot.rs`: it reads both
  mirrors and the log through `recovery::recover` **before it writes anything of the store's**, prints the
  report line by line and the verdict either way, and formats only on a `FormatPermit` the verdict's own
  `may_format()` issues — a token `format()` cannot be called without, rather than a fresh test at the call
  site, which is what the entry asked for. Each superblock it commits is written to **both** mirrors, A then
  B, so ADR-0007's sentence is true. **`M6: store formatted or recovered` is gone**; the boot says which, in
  one of five lines of its own (`said::FORMATTED`, `KEPT_HEALTHY`, `KEPT_RECOVERED`, `KEPT_DEGRADED`,
  `REFUSED`). **Measured at three release-gated boots over disks the runner damaged before power-on** — the
  scenario this entry's defect would have erased the evidence for: `store` keeps a store it reports
  `DEGRADED`, `store-tail` keeps one it recovered, `store-refused` refuses one it cannot read and halts
  without writing. `v1-limitations.md` row 34 is rewritten to the bound that remains.

## E-150 — the boot writes a test pattern to the log's first sector, and fixing E-149 alone turns that into an unbootable store

- **Found 2026-12-02 by the architect**, at the 0.53.0 cut, reading `init`'s store path to confirm
  E-149's claim that mirror B is never written. The claim held; this was beside it.
- **RFC:** none — a service's boot path.
- **Claim.** Before it writes anything of the store's, `init` fills a 512-byte buffer with a ramp
  (`*b = (i & 0xFF) as u8`) and writes it to **LBA 193** to prove the block path works, printing
  `M6: block write ok`. **LBA 193 is `LBA_LOG_START`** — the sector the log's first record is written to
  three statements later. The literal is spelled `193`, not the constant, so a reader grepping
  `LBA_LOG_START` in `init` does not find this write at all.
- **Why it is invisible today, and exactly how E-149's fix makes it fatal.** Today the ramp is
  overwritten within the same boot, and a boot that dies in between is erased by the next boot, which
  reformats unconditionally — **the defect is hidden by the other defect.** Once `init` reads before it
  formats (E-149's remedy), that same interrupted boot leaves a garbage sector at the log head; the
  recovery policy reads it, gets `BadMagic` on the first record, and returns a verdict whose
  `may_format()` is **false**, correctly refusing to destroy what it cannot parse. The node then cannot
  proceed, and the state it is protecting is a smoke test's leftovers. **A correct fix for E-149,
  landed by itself, converts a harmless scribble into an unbootable store.**
- **Status:** **ACCEPTED** (architect, 2026-12-02) as a v1.0 limitation, recorded in `v1-limitations.md`
  row 35, tracked **0.54**, where it is **not optional**: E-149's remedy and this one are a single
  change, in that order within one line of work. **The remedy:** prove the block path on a sector the
  store does not own — or, better, delete the proof. `storaged_write` already returns a status that
  `init` checks and exits on, three times in the next twenty lines; a separate write whose only purpose
  is to discover whether writes work is a test the real writes already perform.
- **Why no gate catches it.** Nothing relates an LBA literal in a service to the format crate's named
  constants; `consistency-check` holds documents to the tree and the frozen schema pins the layout. The
  `store` QEMU profile is where a scenario would notice, and it is `release_gated = false` with no
  emitting scenario — the same blind spot E-148 and E-149 came through.
- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-0.54-001** D6/R7 (architect, 2026-12-04, at the
  round-5 review). The rehearsal write is **deleted, not relocated**: no sector is written in order to find
  out whether writing works. `M6: block write ok` now follows the **first real write** — mirror A of the
  superblock a format commits — so the marker means a write of the store's own succeeded.
  `crates/services/fjell-init/src/main.rs:704` records in a comment what was removed and why, so the next
  reader does not reintroduce it. **The bound that remains, measured rather than reasoned:** that write
  happens only on the formatting path, so a boot that **keeps** its store prints no block-path marker at all
  — `M6: block write ok` occurs 0 times in `store`, `store-tail` and `store-refused`, and once in
  `smoke-m7`, which formats. `v1-limitations.md` row 35 is rewritten to that bound.

## E-151 — the trust report's host-test line read "0 passed, 0 failed  [PASS]", because its verdict was computed from the absence of failures

- **Found 2026-12-03 by the architect**, at the 0.53.0 cut, reading the regenerated
  `releases/trust-report.txt` diff instead of only checking that step 10 exited 0.
- **RFC:** none — an instrument, and the artefact it writes.
- **Claim.** §6 *CI EVIDENCE* of the trust report ended with a **Live host test count** whose first
  line read `Host tests   : 0 passed, 0 failed  [PASS]`. The project has **1,239 host library tests
  across 62 targets**, every one passing. The artefact named *trust report* reported none of them and
  called it a pass.
- **Measured, and the cause is two lines of one function:**

  | What | Value |
  |---|---|
  | The command `trust_report.rs` ran | `cargo test --workspace --lib --exclude fjell-proptest` |
  | What Gate 1 runs | `cargo_metadata::host_lib_test_argv()` — the same, **plus `--features fjell-sxt-crypto/crypto-profile-development`** |
  | What the project's own command does without that feature | hits `fjell-sxt-crypto`'s deliberate `compile_error!` |
  | So `test result:` lines parsed | **0** → `total = 0`, `failed = 0` |
  | The verdict expression | `if failed == 0 { "PASS" }` → **PASS** |
  | Whether the exit status was examined | **no.** `o.status` was never read; the `Err` arm catches only a failure to *spawn* `cargo` |

- **This is the project's own named lesson, in the artefact least able to afford it:** *an assertion
  whose evidence the assertion itself provides.* The verdict was computed from the **absence** of
  failures, and absence is exactly what a command that never built produces. It **failed open**, in
  the file a reader opens to decide whether to trust the release — and `0.52.0`'s committed
  `trust-report.txt` carries the identical three lines, so it shipped at least one release and
  probably every one since the section was written.
- **Why no gate caught it.** Gate 6 checks the trust report has **six sections**, not that a section
  is true; it is a structural check, and it passed on every cut. `ci-test-jobs` holds CI's `-p` list
  to one derived definition, but **nothing held this tool's argv to the one Gate 1 derives** — which
  is E-146's lesson (*one computation, two callers*) in a third place.
- **Fixed at this cut.** The tool now asks `cargo_metadata::host_lib_test_argv()` for the argv instead
  of spelling a copy beside it, **reads `o.status`**, and decides the line in a pure function,
  `host_test_line`, which reports `UNKNOWN — the run did not complete … no verdict is stated for a
  run that did not happen` whenever the command failed **or** printed no `test result:` line. Five
  tests, and the fix is **mutation-proved**: restoring the fail-open guard goes red naming
  `a_run_that_did_not_happen_is_never_a_pass` and
  `zero_targets_is_unknown_even_when_the_command_succeeded`; re-spelling the argv as a literal goes
  red naming `the_host_test_argv_is_the_one_gate_1_derives`, which reads only the production half of
  the file (everything before `#[cfg(test)]`) so it cannot be satisfied by its own search string. The
  regenerated line reads **`1239 passed, 0 failed, 62 target(s)  [PASS]`**, equal to what
  `cargo xtask host-lib-tests` reports independently.
- **What remains, stated rather than closed quietly.** §6 also prints *"Latest test-all run"*, and
  *latest* means whatever ran last — which at a cut is always the rehearsal's **Gate 15
  `--no-qemu`** run, so the trust report's CI evidence shows `PASS: 6 | SKIP: 32` while the cut's own
  criterion 5 ran **37 of 38 tiers**. Nothing false is printed (the skip count and the reason are
  both there), so this is **not** filed as a second erratum; it is an evidence-selection weakness in
  which the artefact shows the weakest run it can find. **0.54 candidate:** cite the newest run that
  ran the QEMU tiers, or name both runs and label each.

## E-152 — a won race in the release workflow is reported as a failed release, because one condition is "nothing to do" on one path and a refusal on the other

- **Found 2026-12-03 by the architect**, at the 0.53.0 cut, when the tag push's own release run went
  red **after** the Release had already been published correctly by a different run.
- **RFC:** none — an instrument (`release-preflight`'s precondition 6, and `release.yml`'s concurrency group).
- **Nothing over-claims here, which is why this entry is about a reported outcome and not a drift.**
  `release.yml` anticipates the race exactly: *"Two triggers for one commit must not race into two
  Releases, so the group is the COMMIT … The loser queues and then finds the Release already made
  (precondition 6, or \"nothing to do\" for a `workflow_run`)."* What no document says is that the
  first of those two outcomes is **exit 1** — a red workflow run, and a failure notification, for a
  release that **succeeded**.
- **Measured at this cut:**

  | Run | Trigger | Outcome |
  |---|---|---|
  | `47012096804` | `workflow_run`, CI concluding on `fed3f408` | **success — published the Release** at 01:39:15 UTC |
  | `47012307756` | the tag push, 86 seconds later | queued behind it on the commit's group, then **`precondition 6: a Release already exists for 0.53.0`**, exit 1 |

- **The asymmetry is two lines of one tool.** `release_preflight.rs:491` answers the identical
  condition with *"a Release already exists for {tag}: published already, nothing to do"* at **exit
  0** on the `--resolve` path; `:128` makes it a precondition **failure** on the tag-named path. No
  document states why the difference is right, and the safety property the refusal exists for — *a
  re-run must not duplicate or overwrite it* — is delivered by **declining to write**, not by the exit
  status.
- **Why this is the ordinary case and not a freak ordering.** Whenever CI concludes shortly before the
  tag is pushed, that same CI completion has already started a `workflow_run` release run; the
  commit's concurrency group runs it first; it publishes; and the tag-push run is left to refuse. So
  the operator's **normal** signal for a healthy release of this shape is a red X — while the one
  genuinely alarming case, a tag whose version already has a Release **at a different commit**, is
  reported in the same words and the same colour. The project's rule is that a failure mode invisible
  to the operator must be made visible; this is the inverse fault, an alarm that fires when nothing is
  wrong, and its cost is that it teaches the reader to discount the alarm.
- **E-151's mirror image, filed at the same cut.** One instrument called a run that never happened a
  **PASS**; this one calls a release that completed a **FAILURE**. Same class — *the reported outcome
  is not the outcome* — now once in each direction on the release path.
- **Remedy, for 0.54.** Decide by **commit**, not by existence: a Release for this tag at the tag's
  **own** commit is *published already, nothing to do* (exit 0, naming the run that made it); a
  Release for this tag at a **different** commit keeps today's refusal, which is where *must not
  duplicate or overwrite* actually belongs. Both paths then agree, the refusal keeps the property it
  was written for, and a red `release` run goes back to meaning a release that did not happen.
- **Status:** **ACCEPTED** — tracked **0.54**, row 36 of `v1-limitations.md`. Nothing is wrong with
  what shipped: one Release, correct contents, no duplicate, both crates published.
- **Event, 0.54.0 tag (2026-12-05 JST): the race did not fire, and this is the condition under which
  it does not.** The defect is unfixed and the status is unchanged — but at this tag the two triggers
  were never concurrent. CI concluded on the tagged commit `fafc0176` at 2026-12-04 15:17:59 UTC; the
  `workflow_run` release run it started (`47363287190`) ran **25 seconds** and ended green with
  `create the Release` **skipped**, E-144's tagless path; the tag was pushed **7 h 18 m 51 s later**, at
  22:36:50 UTC. With nothing in the concurrency group to queue behind, the tag-push run
  (**`47439709939`**, 57 seconds) judged the tag online — *"no existing Release, CI success"* — and
  **published on the spot**, green. So the race needs the tag push to fall **inside** one release-run
  duration of CI's conclusion, which is seconds, not minutes; 0.53.0 hit it at 83 seconds. Recorded
  here because the remedy is still owed and an operator needs to know when to expect the false red.
- **Event, 2026-12-05: the remedy above asks for a discriminator the facts cannot supply, and the tool
  already holds the right shape.** Read in the source while the owner was deciding this entry's
  disposition, not inferred:
  - **`release_exists` is tag-scoped.** It is `gh release view <tag> --json tagName`
    (`release_preflight.rs:338-342`), so `Exists::Yes` can only ever mean *a Release for this tag
    exists*, and a tag names one commit. **The remedy's second half — "a Release for this tag at a
    different commit keeps today's refusal" — describes a state that cannot arise**, because there is
    no other commit for this tag to be at. Deciding "by commit" is machinery for a distinction the
    fact does not carry.
  - **The safety is not in the exit status, and this is checkable.** The `--resolve` escape at `:489`
    returns `ExitCode::SUCCESS` **and** `write_output("ready", "false")`, and `ready` is what `publish`
    trusts. `Outcome::Refused` writes the same `ready=false` and differs only in the exit code. So
    *must not duplicate or overwrite* is delivered by declining to write, exactly as this entry said —
    and the exit code is carrying notification, not protection.
  - **The outcome class already exists.** `Outcome::Deferred` is *nothing refuses, publish nothing now,
    exit 0* — a state that is not ready and not a failure. A won race is that class: the work is done
    rather than pending, and in neither case has anything gone wrong.
  - **The actual defect is one decision in two places, which is E-146's family.** `judge`'s own doc
    comment reads *"The one place readiness is decided"* (`:156`) and **that is false**: the
    `--resolve` branch at `:489` returns before `judge` is ever called, which is precisely why the two
    paths disagree. Adding a second `if` to the tag path would make it three places. **The remedy this
    supersedes:** delete the bypass, give `judge` a fourth outcome for *already published*, and let
    both triggers receive it from the one function — after which the doc comment is true for the first
    time. **Both triggers stay**: 0.54.0 exercised the tag-push order and 0.53.0 the `workflow_run`
    order, so each covers an order the other does not, and removing one to remove the race would
    remove a path that works.
  - **What this does not settle:** whether it lands, which is the owner's. The status is unchanged.
- **Event, 2026-12-05: the owner ruled that it lands, on the superseding remedy**, accepted in those
  terms the same day the finding above was put to them. The work is **item A of RFC-0.55-002**, and this
  entry's **tracking moves from the bare milestone `0.54` to `RFC-0.55-002`** — which also removes the
  one thing `errata-tracking`'s rule 2 would have caught had its population not been empty since 0.42
  (RFC-0.55-001 R12). **The status stays ACCEPTED** until the remedy lands: an erratum is not closed by
  a decision to fix it. Row 36 of `v1-limitations.md` is retired of its claim when it does (A-R6).
- **CLOSED 2026-12-05, at RFC-0.55-002's round-1 review.** `judge` has a fourth outcome for *a Release for
  this tag already exists*; the pre-`judge` branch that returned SUCCESS with `ready=false` is deleted; and
  both `--resolve <sha>` and `<tag>` reach the decision through `judge`, which is the one place readiness is
  decided for the first time since the comment at `:156` claimed it. **Two precedences had to be decided and
  the RFC had not ordered them:** a refusal wins over *already published*, without which the bypass would
  have been rebuilt with extra steps, and *already published* wins over a pending CI, which is this
  erratum's own defect pointing the other way. `ready` stays the gate and the exit code never became the
  safety property (A-D4). **Precondition 6 is retained with a narrowed meaning, not retired** — it still
  refuses for `Exists::Unknown` — so nothing is renumbered and no number is reused, which is the invariant
  `release_preflight.rs:125` records. Row 36 is retired of its claim and kept, and the comment at
  `release.yml:47` that this change made false is corrected.

## E-153 — `may_format()` permits formatting a disk whose log the policy never read, so 0.53's property holds of the code and not of the permission it hands out

- **Found 2026-12-03 by the dev team**, as finding 1 of the RFC-0.54-001 implementation review, and
  confirmed by the architect at that review. **It is not a defect in that implementation**: it is
  0.53's rule, which the implementation obeyed exactly as specified, and the implementation is what
  made it observable.
- **RFC:** none — the claim is in **E-149's own amendment** (above), `v1-limitations.md` **row 34**
  and `rfcs/README.md`'s 0.54 narrative, not in an RFC's normative text.
- **The claim, and the half of it that is false.** All three say 0.53 built a recovery policy that
  **cannot destroy what it cannot parse**. Of the *code* that is true, and unexpressible otherwise:
  `SectorSource` has one method, `read_sector`, and no write of any kind, which RFC-0.54-001 D3 keeps
  so. It is false of the **permission**. `Selection::NeverFormatted` is *"both mirror sectors are
  entirely zero"* (`recovery.rs:249`); `Verdict::NeverFormatted` is the only verdict whose
  `may_format()` is true; and `recover()` scans the log **only** under `Selection::Use`
  (`recovery.rs:186-188`). So on a disk whose two mirror sectors are zero the log is **never read**,
  `may_format()` is **true**, and a caller that obeys the permission writes over records the policy
  never looked at. The property the three documents assert of 0.53 does not hold of any caller,
  however obedient.
- **Measured, at a real boot**, on RFC-0.54-001 stage 4's kernel (the review's evidence,
  `manual-boots/zero-mirrors.log` and `.summary.txt`): a blank disk was formatted, the eight bytes
  `EVIDENCE` were placed in the log's first sector, both mirror sectors were zeroed, and the machine
  was powered on again. The boot read `store: superblock A: blank (never written)`,
  `store: superblock B: blank (never written)`, `store: verdict: NEVER-FORMATTED`, formatted, and the
  eight bytes read back as `00 00 00 00 00 00 00 00`.
- **A second consequence, same rule.** `recovery.rs` reaches `Selection::Unrecoverable` for *any*
  mirror pair with no valid member that is not both-zero — including **mirror A torn, mirror B blank,
  log empty**, which is a first format interrupted before it completed. Nothing parseable is on that
  disk and nothing committed is lost, yet the node refuses for ever once the boot obeys the verdict
  (RFC-0.54-001 D1). Here the rule's conservatism is the unrecoverable outcome, not the safe one.
- **Why it was invisible until now.** Before this line `init` formatted on **every** boot without
  reading anything (**E-149**), so no caller ever consulted the permission and the gap had no
  consequence to observe. Making the boot obey the verdict is what turned the rule into the system's
  behaviour — which is why this entry is filed at the review of the change that fixes E-149 and not
  against it.
- **What this is not.** Not a tampering defence and not claimed as one: CRC32 detects accidental
  damage. Whoever can zero two sectors can still get a store formatted — the remedy below narrows
  that to *whoever can zero two sectors **and** the log's first sector*, and the threat model says so
  in those terms (`docs/src/security/threat-model-v0.1.md`, 0.54).
- **Remedy** — RFC-0.54-001 **Amendment 1, D10**: formatting is permitted when **no mirror is valid,
  no read failed, and the log's first sector is entirely zero** — *nothing here to keep* rather than
  *both mirrors are zero*. One rule, read in one place, that fixes both consequences above: it refuses
  the blank-mirrors-over-a-log disk and permits the interrupted first format. A format writes both
  mirrors before it writes the log, so no state a completed or interrupted 0.54 format can leave is
  newly refused by it.
- **Amended 2026-12-04, at the round-2 review: the same rule has a second instance, found by the dev
  team and left in the code as D10 specified.** D10's *"no mirror is valid"* includes two rejections
  that **are** a store: `Rejected(BadGeometry)` is a **CRC-valid** superblock declaring another sector
  size or another `log_start_lba` (`lib.rs:224-226`, checked after the CRC), and `Rejected(BadVersion)`
  carries this project's own magic with a version this reader does not know. Neither store's log is at
  this reader's `LBA_LOG_START`, so finding that sector zero says nothing whatever about what they
  hold — and D10 would format over them. It is this entry's own defect one layer up: **the permission
  granted over bytes nothing read.** The remedy is RFC-0.54-001 **Amendment 2, D12/R17**: a mirror that
  declares a layout this reader does not use is `Unrecoverable`, decided by a `match` with no wildcard
  arm. **R18** narrows the sentence that justifies the format to what was actually checked.
- **Amended 2026-12-04, at the round-4 review: what the exhaustive match does and does not hold.** The
  sentence above first continued *"so a fault added later cannot inherit permission silently"*, and
  the architect's R17 said the same. The implementer showed it false and measured it: a catch-all put
  in place of the **permitting** group repeats today's answers, **43 + 17 tests pass with no
  warning**, and a fault variant added after it is formatted over. The compile error holds only while
  the matches stay exhaustive, and the direction that is *not* held is the destructive one.
  **R19** is the replacement: a host test reads that function's source and requires every arm to name
  a variant, so a catch-all fails by name. This entry does not close until it exists.
- **Status:** **OPEN** — tracked **RFC-0.54-001**, to be closed inside 0.54, before the cut. It is
  deliberately **not** ACCEPTED: the remedy is a condition in one function, and a disk whose log is
  readable is exactly the state D1 exists to protect.
- **Resolution:** ~~**OPEN**~~ → **CLOSED** by **RFC-0.54-001** D10/D12/R19 (architect, 2026-12-04, at
  the round-5 review). `Selection::NothingToKeep` replaces `NeverFormatted`, and one arm of `select`
  reaches it: no mirror valid, **neither mirror rejected for a version or a geometry this reader does not
  use**, no read failed, **and** the log's first sector read back entirely zero. The permission is no
  longer handed out over bytes nothing looked at, and the report line says what was checked
  (**R18**). **What holds that arm is now a check and not a review** (**R19**):
  `the_layout_decision_has_no_catch_all_arm` reads `declares_another_layout`'s own source — cut at the
  test module, comments stripped, the signature required to be found exactly once — and refuses an arm,
  or one alternative of an `|`, that does not name a variant of the type it matches. **Eleven mutations,
  each RED by that test and by no other**, reproduced by the architect on a tree verified clean before
  and after: the catch-all that passed before (in place of the permitting group, and again with a fault
  variant added after it), one in place of the refusing group, a named `other =>`, one inside an `|`, one
  in the outer match, one added beside the full lists, an early return before the match, the two matches
  flattened into one, and the function renamed or removed with its logic inlined — the last two RED on
  the control, with behaviour unchanged, which is the case a source-reading test is most likely to miss.

## E-154 — a handoff stated an unpushed-commit count that the commit writing it had already changed, and the split was wrong too

- **Found 2026-12-04 by the implementer**, reading Round 6.1's closing line against
  `origin/main..HEAD` on their own tree, and reported rather than edited: *"I haven't edited the line,
  since it's the architect's record."* Filed by the architect, whose line it was.
- **RFC:** none — the architect's own handoff document.
- **Claim.** `rfcs/handoffs/RFC-0.54-001-the-boot-reads-the-store-before-it-formats-it/implementation-handoff.md`
  ended Round 6.1 with *"Twenty-one commits are unpushed, sixteen yours and five mine."* **Both halves
  are false.** The range held **22**: **17** the implementer's and **5** the architect's. The count of
  theirs missed `db01856`, the only one of their commits whose subject carries no stage label — so the
  figure was derived by reading labels and quietly skipped what was not labelled. And the total was
  **unreachable by construction**: the sentence was written in the working tree that became `65449a2`,
  which was itself the twenty-second commit. **A record cannot state the size of a range its own commit
  extends.**
- **Second occurrence of E-136's class, in a document by the author of E-136's own rule.** E-136 was
  `releases/0.48.0.md` claiming `git diff 0.48.0 HEAD` was empty, in one of the sixty-nine lines that
  made it non-empty. The shape is identical and the lesson was already written down; what repeated is
  not the arithmetic but the assumption that a figure about the repository can be stated from inside
  the change that moves it.
- **Why no gate catches it, and why none should.** `consistency-check` holds documents to the **tree**.
  This is a claim about the tree's relation to a **remote**, which no subcheck reads and none should: a
  gate whose answer depends on `git fetch` fails when the network does, and would pass or fail the same
  tree differently on two machines. The handoff is not a released record either, so `release-records`
  never looks at it. **It was caught by a reader with the range in front of them**, which is the only
  instrument this class has.
- **Resolution:** **CLOSED** by the commit that files it (architect, 2026-12-04). The figure is
  **removed, not corrected**: the line now names `git rev-list --count origin/main..HEAD` and says the
  split is read from subject lines, because every commit in the range carries the owner's git identity
  — the owner commits for both parties, so no `git shortlog` can divide it. A number that goes stale
  the moment it is written is not made safe by being right once.

## E-155 — a CHANGELOG entry stated a row count it had quoted from a released record's figure table, which that record's own tag commit had moved

- **Found 2026-12-05 (00:0x JST) by the architect**, while writing `releases/0.54.0.md` and measuring every figure
  the 0.54.0 CHANGELOG entry states rather than carrying them across. Before the 0.54.0 tag.
- **RFC:** none — the architect's own release-cycle work.
- **Claim.** The `## [0.54.0]` entry committed at `c856cb9` read
  *"`v1-limitations.md` keeps its 35 rows"*. At that same commit the table holds **36** numbered rows,
  1–36. The figure was **wrong when written**, not made wrong afterwards.
- **Mechanism, and it is structural rather than careless.** The 35 was quoted from
  `releases/0.53.0.md`'s *measured figures* table, which states `v1-limitations.md` | **35 rows**. That
  was true of the 0.53.0 tag — `git show 0.53.0:docs/src/releasing/v1-limitations.md` counts 35 — and
  became false **eighteen minutes later**, when 0.53.0's own tag-and-publish commit `aac36ee` (tag made
  2026-12-03 10:31:15 JST, commit 10:49:54) added **row 36** for E-152. That commit deliberately did
  **not** back-fill 0.53.0's figure table, and says so in its own last paragraph: *"a released record is
  not back-filled"*. **So the rule that keeps a released record honest is exactly what makes its figure
  table unsafe to quote at a later cut.** A released record's figures are a snapshot of one commit; any
  cut that carries one forward instead of re-measuring is wrong whenever the follow-up commit moved it,
  and the follow-up commit moves something by definition — it is the commit that records the tag.
- **Third occurrence in two days of one habit: a figure stated without running the instrument that owns
  it.** E-136 (a record claiming an empty tag-to-HEAD diff, in the lines that filled it), E-154 (a
  handoff counting a range from inside the commit that extended it), and this. The first two are
  self-referential; this one is not — it is a figure about a *different* document, which is why the
  earlier two lessons did not catch it. The common cause is narrower and more useful than
  *"self-reference"*: **a derived figure was copied from prose instead of taken from the file it
  describes.** `grep -cE '^\| [0-9]+ ' docs/src/releasing/v1-limitations.md` is one command.
- **Why no gate catches it.** `errata-limitations` holds the register's ACCEPTED entries to the rows
  that cite them, and `landing-page` holds the crates.io page's *accepted* and *open* figures to the
  register's Summary table — neither reads a row **count**, and nothing reads the CHANGELOG's prose at
  all. A `landing-page`-shaped subcheck could hold any `N rows` claim about `v1-limitations.md` equal to
  the table, in the two documents where that phrase is a derived figure rather than history; that is a
  tool candidate for the dev team, not a rule invented here. **Caught by the one instrument this class
  has: re-measuring at the tree before repeating a number.**
- **Resolution:** **CLOSED** by the commit that files it (architect, 2026-12-05 JST, before the 0.54.0 tag).
  The CHANGELOG entry now states **36**, measured at `c856cb9`, and its E-154 subsection — retitled
  *"Two records that stated figures they had not measured"* — records this one beside it. The entry's
  register and limitations figures are left as the **release commit** measured them, and now say so,
  because this erratum is filed in the follow-up commit and back-filling them would be the defect
  `aac36ee` correctly declined to commit.

## E-156 — the published external design says audit records are persisted, as-built, and nothing writes them

- **Found 2026-12-05 by the architect**, while verifying a 0.55 proposal whose first item was a durable
  record of consequential events. The search for the existing sink found the format already designed and
  the claim already published.
- **RFC:** none — a document. RFC 041 designed the format and did not claim it was wired.
- **Claim.** `docs/src/external-design/audit-observability.md` carried a section headed *"Append-only
  persistence (FR-SVC-004, **as-built**)"* reading: *"`AuditPersistRecord` + `AuditLogHeader` define the
  on-store append-only format; `auditd` collects kernel-drained events and persists them. The store is
  tamper-evident and preserves temporal ordering."* Its requirements table named those two types as the
  **as-built evidence** for **NFR-SEC-003** (tamper detection) and **NFR-SEC-004** (auditability); its §6
  said events *"are persisted by the Services plane"*; and its §5, *"As-built scope limits & gaps"*, did
  not mention the absence. `docs/src/external-design/services.md` gave `auditd` *"Audit event collection
  and persistence"* and answered **FR-SVC-004** with *"`snapshotd`, append-only audit store"*.
- **What shipped.** Nothing. `AuditPersistRecord`, `AuditLogHeader` and `AUDIT_LOG_MAGIC` have **zero
  producers and zero consumers**: outside `crates/formats/fjell-audit-format/src/lib.rs` the only
  occurrences of the type names in the repository are a `fjell-schema` registry note (*"have no encoder to
  record"*) and an `abi-snapshot` test fixture, and `FJLAUDIT` occurs **nowhere else at all**.
  `fjell-auditd` writes with `sys_debug_write*` only, holds no `storaged` capability and *receives on no
  endpoint*. `fjell-snapshotd` is a **nine-line** image whose `service_main` calls `sys_exit(0)`.
  **No audit record survives a power cycle.**
- **It was false when written, not made false by drift.** Those pages anchor themselves *"at v0.21.2"*.
  At that tag — `0.21.2`, 2026-07-23 — `git grep AuditPersistRecord 0.21.2` finds the type in **no crate
  but its own**, and `git grep -l FJLAUDIT 0.21.2` returns **one file**, the format crate. The word
  *as-built* was wrong at the version it was anchored to.
- **The one true statement in the tree read as a plan.** `fjell-auditd`'s own module comment said
  *"persistent storage via `storaged` is **M8 work**"* — M8 shipped at **v0.1.0**, so the only accurate
  account of the gap named a milestone that had already passed, and could be read as scheduled work
  rather than as a standing absence. It is corrected in the same commit as the documents.
- **The compliance mapping never carried the overclaim**, which is why the exposure is confined:
  CRA-I-2l is `partial` (*"what recorded events reach is still an operator's console on the machine"*) and
  IEC-4-2-FR6 is `unassessed`. The external-design pages are what a reader is pointed at, which is why
  this is filed rather than noted.
- **Why no gate catches it, and the gate says so itself.** `service-table` holds the service table's
  **first cells** equal to the set of programs and PASSes with its own limits in words: *"NOT checked: the
  Responsibility text, the Requirement column, stub claims, or that a row is true of its program."*
  Declared, not hidden — so this is a **missing** instrument, not a broken one. A check that compares a
  row's claim against what its image does is the tool candidate, and it is the same candidate **E-122**
  named from the capability side (*"nothing compares a capability row against what its image does"*). It
  is a candidate for the dev team, not a rule invented here.
- **What `AuditLogHeader` already gets right, and an implementation must keep:** `dropped_at_open` carries
  the global drop count at segment open, so a gap in a persisted trail would be **accounted for** rather
  than silently absent — the on-disk half of the drop-visibility contract `sys_audit_drain` and `auditd`
  already honour in the console trail.
- **Status: ACCEPTED (v1.0 limitation).** The **documentation** half is corrected by the commit that files
  this entry — `audit-observability.md` (§1, §2, the requirements table, §5, §6), `services.md` (two rows),
  and `fjell-auditd`'s module comment — and `v1-limitations.md` gains **row 37**, which is the disclosure
  this status requires. The **absence** stands and is **unscheduled**: wiring it needs a `storaged`
  capability for `auditd`, a segment allocation inside the store's log, and a decision about what a node
  does when the audit sink fills — none of which RFC 041 settled. **RFC-0.55-001 does not implement it**
  and says so.

## E-157 — the boot overwrites the boot-control block with a constant without reading it, and then says the mirror is valid

- **Found 2026-12-05 by the architect**, while looking for a durable structure that survives a store
  format. **Live at `73e3b1f`.**
- **RFC:** none — the image's own console claim, and a write path no RFC's text promised to make durable.
- **Claim.** `crates/services/fjell-init/src/main.rs:744` prints **`M6: boot-control mirror valid`**. A
  reader is told a mirror was found valid.
- **What happens.** The three statements before it construct `BootControlBlock::new(1)`, seal it and write
  the same sector to `LBA_BOOT_CTL_A_START` and `LBA_BOOT_CTL_B_START`. **Nothing is read.** The line
  follows two blind writes and means only that both writes returned success. It cannot mean anything else:
  `BootControlBlock` has **no `decode`** — `fn decode` appears **0 times** in
  `crates/formats/fjell-upgrade-format/src/lib.rs` — and that crate says so at `:47-48`, *"Nothing reads a
  boot-control block back from disk."* **No profile asserts the marker**;
  `grep -rn 'boot-control mirror valid' tests/qemu/profiles/` is empty, and it appears only in retained
  serial logs.
- **Three consequences, each measured.**
  1. **The A/B boot state is destroyed on every boot.** Generation, confirmation and remaining tries are
     replaced by the constants in `new(1)`.
  2. **`init` and `bootctl` hold two blocks that never meet.** `fjell-bootctl/src/main.rs:87` constructs
     `BootControlBlock::new(INITIAL_GENERATION)` in memory and `bootctl` holds no `storaged` capability, so
     its comment — *"Every boot is a trial of the active slot: it consumes a try until the health report
     confirms it"* — describes a counter rebuilt from a constant at every power-on.
  3. **The verified mirror selection has never run on a disk.** `select_bcb_mirror` (RFC 023) has a
     conformance test, property tests and a Verus lemma check, and **no caller in any service** — only
     tests and `callsite_audit`'s prose.
- **This is E-149's defect in the structure E-149 held up as the correct shape.** That entry reads: *"The
  correct shape is already in the same function. Eight lines further down, the boot-control block *is*
  written to both `LBA_BOOT_CTL_A_START` and `LBA_BOOT_CTL_B_START`, and prints `M6: boot-control mirror
  valid`. The remedy for the store is a copy of its neighbour, not a design."* It was
  right about the two mirrors and the neighbour had the same read gap, so 0.54 copied the mirroring and not
  the lack. **An exemplar is only exemplary in the respect it was examined for** — the narrower lesson, and
  the reason this went a milestone unnoticed.
- **What was already disclosed, and what was not.** `v1-limitations.md`'s A/B row records *"nothing
  durable"* for this plane, so the **absence** of durability is disclosed. The **marker that claims
  validity nothing read** is not, and it is the part a person reading a console is misled by — which is
  the same defect `M6: store formatted or recovered` (RFC-0.54-001 D4, a marker naming an outcome the code
  could not produce) and `M6: block write ok` (D6, the only positive block-path marker, asserted by
  nobody) were corrected for one milestone ago, in the same function.
- **Status: OPEN.** Tracking **0.55**. **This turns release-rehearsal Gate 7 (`ERRATA register (0 OPEN)`)
  red until it closes**, which is what OPEN is for: the defect is live, and a cut taken before it is fixed
  should have to say so. **RFC-0.55-001** specifies the remedy — the boot reads LBA 1 and LBA 33 through
  the read path 0.54 built, `select_bcb_mirror` decides, a fresh block is written only on `NoneValid`
  through a token constructible from that selection alone, `bootctl` reasons about the selected block, and
  the marker text differs per outcome with a profile asserting each.
- **CLOSED 2026-12-05, at the round-2 review.** The boot reads LBA 1 and LBA 33, `decode` refuses a block
  this reader cannot account for, `select_bcb_sectors` decides, a fresh block is written **only** when both
  mirrors are damaged and only through a permit constructible from that selection, each outcome has its own
  marker, and six profiles assert them. `bootctl` decides with the block `init` found — it constructs none,
  checks the kernel-attested sender on every handover message, and refuses its A/B answers outright when
  told there was no usable mirror. The staged tiers show `tries left 1` where a constructed block would say
  2, so the **count** is proved to have come off the disk and not from `new(…)`.
- **What closing this does NOT mean, stated because the fix invites the wrong reading (A1-2).** **Nothing
  writes a change to the boot-control block back.** A try consumed by this boot, a confirmation from a
  healthy one, and a rollback decision are all still absent from the next boot's block. The region is now
  *read* before it is written and is no longer destroyed on every boot; it is **not** yet a durable A/B
  state. *The boot reads the block* must not be read as *the A/B plane works*. Write-back is owed its own
  RFC and is unscheduled.

## E-158 — the RFC required a path that does not exist, asserted an instrument that cannot see the change, and prescribed a type that would have overwritten the block the line protects

- **Found 2026-12-05 by the implementer**, at RFC-0.55-001's round-1 review, and confirmed by the architect
  at `dd08163` against the kernel's grant table, `STABLE_CRATES` and the format crate.
- **RFC:** RFC-0.55-001 — its own normative text, and its handoff's.
- **Four instances, one cause.** Each was written against a mechanism its author had not read.
- **1. R7 has no path.** R7 requires `bootctl` to reason about the block `init` selected.
  `BOOTCTL_EP_OBJECT` is object **12**, and exactly two capabilities on it are installed:
  `SERVICE_MANAGER` gets `SEND` (`task/spawn.rs:446`, for the two boot-health tags) and `NEG_TEST` gets
  `CALL` (`:760`, RFC-0.35-001 R7). **`init` gets neither.** In the other direction `ImageId::BOOTCTL`
  occurs twice in the whole of `spawn.rs` — its own receive endpoint at `:356` and a `Reboot` capability at
  `:593` — so `bootctl` holds nothing on `storaged` either. R7 required a conversation **neither party can
  open**, and neither the RFC nor the handoff named the kernel change it needs. Ruled 2026-12-05 by the
  architect, on the implementer's analysis: option A, `init` calls `bootctl`, carrying the **outcome** and
  not only a block.
- **2. R11 asserts an instrument that does not scan the crate it is about.** R11 requires `abi-snapshot` to
  move "only by the addition of `decode`". `STABLE_CRATES` holds **eight** crates
  (`fjell-abi-snapshot/src/main.rs:59-73`) and `fjell-upgrade-format` is **not one of them**: the tool reads
  **635** items before this line and 635 after. The requirement was not merely hard to satisfy — it asserted
  a movement that cannot occur, so an implementation that changed every field of `BootControlBlock` would
  have satisfied it equally. **E-122's shape** — a claim of coverage an instrument does not hold — in a
  requirement rather than a document. **Withdrawn 2026-12-05**; what stands in its place is the four types
  shown identical, the frozen schemas untouched, and the added public items listed by name.
- **3. The handoff's §0.1(2) prescribed `Option`s of blocks, which would have overwritten a foreign block.**
  A bare `None` cannot say *another version*: it collapses *a damaged sector, which is nothing to keep* into
  the same value as *a block this reader does not implement*, and the distinction between those two is
  precisely what RFC-0.54-001 Amendment 2 exists to draw — the first may be overwritten, the second may not.
  The prescribed shape would have reintroduced the defect the line exists to remove, **in the document
  written to prevent it**, and it was prescriptive rather than advisory. **Corrected by the implementer
  before it was built:** `select_bcb_sectors` takes the two sectors **as read**, and `decode` returns
  `BcbFault::Damaged(..)` or `BcbFault::Foreign(..)` — two variants in the type, so no catch-all arm can
  widen the permission. Only `(Damaged, Damaged)` reaches `NoneValid`; unreadable and foreign both land in
  `Unusable`, where creating is refused.
- **4. R1 is incomplete.** R1 names version, state and slot. `confirmed`, `tries_allowed` and
  `remaining_tries` are raw `u8` (`fjell-upgrade-format/src/lib.rs:128-130`) and nothing range-checks them,
  so `decode` accepts a block **carrying this version's number that no writer of this version could have
  produced** — `remaining_tries` above `tries_allowed`, or `confirmed` neither 0 nor 1 — and hands it on as
  authoritative. The CRC proves the bytes arrived intact; it does not prove the block is one this version
  wrote, which is the entire reason R1 made the other three fields into checks. Reported by the implementer
  in the review request's own limits section, not discovered by a gate.
- **What the four have in common, and the reason this is one entry.** Three were checkable in a single
  command and the fourth in a glance at the struct. The architect had measured evidence for the **defect**
  (E-157, counted at the file) and wrote the **remedy** from the shape he expected the tree to have — the
  grant table, the snapshot's crate list, and the meaning of an `Option`. Filed grouped by cause, as
  E-014/E-015/E-016 were.
- **No gate sees any of them.** A requirement naming an ungranted capability is the one of the four a check
  could reach, and `capability-topology` already reads the grant table; whether a requirement's prose can be
  tied to it is not settled here.
- **Status: OPEN.** Tracking **RFC-0.55-001**. Instances 2 and 3 are settled — 2 withdrawn, 3 corrected in
  the implementation. Instances 1 and 4 are **owed under the same line**, specified in Round 2 of its
  handoff; instance 4's block is `BcbForeign`, never `BcbDamage`, because `Damaged` is what permits
  creating.
- **CLOSED 2026-12-05, at the round-2 review.** Instance 1 is built as option A — the `CALL` grant at
  `INIT_BOOTCTL_CALL_SLOT`, the outcome carried as `BootHandover`, the sender checked **before any state is
  touched**, and `bootctl` refusing to serve without a block. Instance 4 is built as specified: `confirmed`
  above 1 and `remaining_tries` above `tries_allowed` are `BcbFault::Foreign`, through one closure applied
  to both slots, **after** the CRC check — so corruption is still `Damaged` and only a whole block is judged
  impossible. Instances 2 and 3 were already settled. Two property tests and four mutations hold instance 4;
  three boot mutations and six host mutations hold instance 1.
## E-159 — a callsite gate reported PASS over three scan roots that do not exist, and was skipping every service it was written to read

- **Found 2026-12-05 by the implementer**, while making `BCB-CALLSITE-001` fire on a deliberate duplicate
  (RFC-0.55-001 mutation 2). **Live at `6a65233`.**
- **RFC:** none — an instrument defect, found by a requirement to demonstrate the instrument working.
- **What happened.** `BCB-CALLSITE-001` scanned four roots: `crates/fjell-kernel/src`,
  `crates/fjell-bootctl/src`, `crates/fjell-init/src` and `crates/fjell-upgraded/src`. The services moved
  under `crates/services/` and the roots were never updated, so **three of the four did not exist**. The
  loop was `if let Ok(entries) = walk_rs(root)`: an unreadable root produced no files, **no message and no
  failure**. The check then printed `[PASS] BCB-CALLSITE-001 no duplicate mirror-selection logic outside
  crates/fjell-upgrade-format/src/lib.rs` — a claim about the whole tree, made having read **one**
  directory, and that one the kernel, which is the single place a service's mirror selection would never be.
- **Compounding it, the pattern could not have matched.** It required `.generation` **and** `.valid`, where
  this format's API is `is_valid()` and, as of this line, `BootControlBlock::decode`. So even inside the one
  root it did read, a real duplicate written against the real API was invisible.
- **Why it matters beyond this check.** `BCB-CALLSITE-001` is the **sole** instrument behind
  RFC 023's rule that `select_bcb_mirror` is called and never re-implemented, and it is one of the five
  checks Gate 11 of `release-rehearsal` reports as *callsite conformance*. It has passed every run since the
  services were grouped while reading no service.
- **Third occurrence of the family.** `rfc-status-folder` was given its *fails closed when a folder cannot
  be read* rule after `d5edf31`; `handoff-status` was repaired by RFC-0.30-002 R2 for passing incorrectly
  when `rfcs/accepted/` was absent. Both fixes were to subchecks of `consistency-check`; `callsite_audit`
  is a different tool and did not inherit the lesson. **A gate whose population is a path list fails open
  unless something makes it fail closed**, and this is the third time this tree has learned it.
- **CLOSED 2026-12-05 by `ec90341`.** The roots name `crates/services/`; `bcb_duplicates` returns `Err` both
  when a root cannot be scanned **and when it holds no Rust source**, and `Err` is a `[FAIL]`; the pattern
  now matches `BootControlBlock` with `::decode(` or `is_valid(` beside `.generation`, keeping the old
  `.valid` disjunct; and **the PASS line names the four roots it read**, so the output states its own
  population. Two tests hold it — the fail-closed one probes the **old** path, so the exact regression is
  the control. Proved by mutation: moving a scan root is RED, and a duplicate selection written against the
  real API is seen (RFC-0.55-001 mutations 2a, 2b, X3).
- **A match is still a WARN, and that is now a known gap, not this entry's.** Mutation 2b showed a
  **faithful** duplicate — same behaviour, separate code — leaves every host test green and raises only the
  WARN. See the architect's Round 2 ruling: a WARN is not a gate, and the answer is the guard-owned
  allowlist already used by `SYSCALL-CALLSITE-001` in the same file.
- **2026-12-05 — the check is retired, and the rule it guarded moved into the type system** (RFC-0.55-002
  item C, owner-authorized). `BootControlBlock::generation` is a `BcbGeneration` newtype with a private
  inner value, deriving exactly `Clone, Copy, Debug, PartialEq, Eq` and carrying no inherent `impl` block at
  all, so outside the format crate a generation **cannot be ordered and cannot even be constructed**.
  `select_bcb_mirror` keeps the one comparison. Check 3, `BCB_SCAN_ROOTS`, `bcb_duplicates`,
  `bcb_pattern_present` and their tests are gone; **checks 4 and 5 keep their numbers**, as a withdrawn
  precondition's number is kept (`release_preflight.rs:125`); and `callsite-audit` now prints four `[PASS]`
  lines and **no warning**, held by a test that runs the binary. The module doc names the type and
  `select_bcb_mirror` so a reader meeting the absence is not left to guess (C-D4).
- **What is now guarded by nothing, measured rather than reasoned to.** A service that orders two
  generations read out of `BootControlBlock::encode()`'s bytes compiles and passes every test
  (RFC-0.55-002 mutation C11, **GREEN**), and the retired check could not have seen it either — its pattern
  needed `.generation`. **So this is not a regression**, and C-D3 said so before the work started. The
  `Canon` stream `write_canonical` hands any implementer is the second such path and **cannot be sealed**:
  `fjell-schema/src/registry.rs:177` needs it to record the frozen schema. Both are named in
  `BcbGeneration`'s own doc comment, which is where a reader will be.
- **A note on how that GREEN was obtained, because it is the reason to trust it.** The implementer's first
  attempt at the bypass was caught — but by `the_service_constructs_no_block_of_its_own`, and only because
  the mutation's own text contained `BootControlBlock {`. **That is a text match on the mutation, not on the
  bypass**: the instrument detected the shape of the probe rather than the thing probed, which is the
  self-supplying-evidence family this register keeps meeting. It was redone with a type alias and the real
  result recorded.
## E-160 — `storaged` keeps one staged-transfer session for every caller and discards the sender, so a second client can redirect a transfer in flight

- **Found 2026-12-05 by the implementer**, as evidence bearing on RFC-0.55-001's R7 escalation — not as the
  subject of the review. Confirmed by the architect at `dd08163`. **Live.**
- **RFC:** none — a service defect, latent because the service has one client.
- **What is there.** `Session { buf: [u8; SECTOR_BYTES], off, lba, readable }`
  (`fjell-storaged/src/lib.rs:45-51`) is the whole in-flight state of a staged transfer: the sector being
  assembled, how far it has been filled, and **which LBA it will be written to**. `main.rs:627` constructs
  **one** of it, outside the service loop, and `:635` is `reply(session.handle(recv, &mut disk))` for every
  arriving call. `recv_call` (`:436-443`) binds the sender identity to `_sender` and throws it away, with a
  comment saying so.
- **The consequence.** Two clients interleaving share one `lba` and one `buf`. A second client's `BEGIN`
  between the first's `BEGIN` and its `COMMIT` **overwrites the LBA the first client's chunks will be
  written to**, and `COMMIT` then writes them there. Neither caller is told. This is a confused deputy: the
  authority used is `storaged`'s own, and the caller that redirects it needs no capability on the target
  sector at all.
- **Why it is latent, and exactly how latent.** `fjell-init` is the only client today — it holds the
  endpoint at slot 2 (`fjell-init/src/main.rs:695`) and is the only image granted one — and it runs its two
  disk phases sequentially in one task, so no interleaving is reachable in any shipped configuration. The
  defect is not that something misbehaves now; it is that **nothing in the service refuses the second
  client**, and the service's shape is what a reader would copy.
- **What it blocks.** It is the hard half of the architect's refusal of option B for RFC-0.55-001 R7
  (`bootctl` owning the boot-control block and writing it back through `storaged`). Option B's first effect
  is to give `storaged` a second client, which makes this reachable — so option B is not merely against
  ADR-0.55-001's grain, it is **blocked until this is fixed**. Any future second client — a write-back
  path, a log reader, a snapshot writer — meets the same bar.
- **The fix, for when it is scheduled.** Per-sender sessions: read the sender `sys_ipc_recv_msg` already
  returns, key the session on it, and refuse a `CHUNK` or `COMMIT` whose sender is not the one that sent
  `BEGIN`. The sender is available at the one call site that discards it. RFC-0.55-001 R7's own ruling
  requires `bootctl` to read the sender for the opposite reason — to accept the block only from `init` —
  so the mechanism is being built in the same milestone, one service over.
- **Status: ACCEPTED (v1.0 limitation).** Tracking **unscheduled**. `v1-limitations.md` **row 38** records
  it, and names it as a precondition on adding any second client rather than as a thing to remember.
- **2026-12-05 — the remedy is specified, and it is not a prerequisite but a foundation.** RFC-0.55-003
  (**Accepted** 2026-12-05, D1-D9; **0.56's first line**) makes the boot-control write-back's confinement and this entry's
  fix **one change**: both are things `storaged` can do only by reading the sender it throws away, at the
  same call site, so scheduling them apart would edit the same five lines twice and leave a window with two
  clients and no per-sender state. **Tracking moves from `unscheduled` to `RFC-0.55-003`**, as E-152's moved
  from a bare milestone when its remedy was specified. **The status stays ACCEPTED** until the fix lands.

## E-161 — `chunked::Reassembler` dropped the bytes of a word straddling the end of its buffer, and `commit` returned a previous message's bytes in their place

- **Found 2026-12-05 by the implementer**, when the first user with a buffer that is not a multiple of 8 —
  RFC-0.55-001's 50-byte boot-control handover — sent a message through it. **Live from the primitive's
  introduction until `5a3e8e5`.**
- **RFC:** none — a defect in shared infrastructure, found by a new caller rather than by a gate.
- **What happened.** `chunk()` copied each of a message's four words with
  `if at + 8 <= N { self.buf[at..at + 8].copy_from_slice(..) }`. Where `N` is not a multiple of 8 the
  declared bytes can end **inside** a word, and that word failed the test and was **skipped entirely** —
  not truncated, dropped. `received` was still advanced by `CHUNK_BYTES`, so `commit()` found
  `received >= declared`, returned `Ok(&self.buf[..declared])`, and the caller read bytes in the tail that
  **this message never wrote**.
- **What those bytes were.** `reset()` clears `declared` and `received` and **does not clear `buf`**, so the
  tail held whatever the previous message left there. The primitive's own promise is that every byte
  `commit` returns was written by a `CHUNK` of this message; what it returned instead was a short message
  silently completed with the bytes of an earlier one — **across senders, on a shared endpoint**. It is a
  disclosure shape as well as a corruption one, and `commit` reported success in both.
- **Why no shipped node was affected, and why that was luck.** The three users before this line —
  `proxy-text`, `proxy-braille` and `semantic-stream` — all size their buffer
  `wire::MAX_WIRE_BYTES.div_ceil(32) * 32`, a multiple of 32 and therefore of 8, so no word could straddle.
  That expression was chosen to match the 32-byte `CHUNK` granularity, **not** to avoid this, and it is the
  reason the defect sat unreachable: every existing caller rounded up, and the first caller to declare an
  exact size (`HANDOVER_BYTES = 1 + BCB_BYTES = 50`, where the seventh word straddles) hit it immediately.
  A latent defect that the next natural use triggers is not a near miss.
- **No gate reached it, and the type system could not.** `N` is a const parameter, so every buffer size is a
  distinct type and nothing required `N % 8 == 0`; the primitive's tests used multiples of 8 throughout, so
  the untested case was the only broken one. `receive_framing.rs` now covers a straddling buffer.
- **CLOSED 2026-12-05 by `5a3e8e5`**, in its own commit ahead of the work that found it. The word is **cut
  at the end of the buffer** rather than dropped: `if at < N { let n = (N - at).min(8); ... }`. Proved by
  mutation F1 — the fix reverted is RED. **Three semantic prebuilts changed** (`fjell-proxy-text`,
  `fjell-proxy-braille`, `fjell-semantic-stream`) because the primitive is compiled into each, and the
  repro baseline was re-recorded in the same commit.

## E-162 — the same cause as E-158, in the RFC written to replace the design E-158 was filed against, one day later and with E-158 cited in the handoff warning against it

- **Found 2026-12-05 by the implementer**, at RFC-0.55-002's round-1 review: one requirement unsatisfiable,
  one claiming a guarantee that does not hold, and two pairs of clauses contradicting each other.
  Confirmed by the architect at the files. **Live at `1660a89` for the three unbuilt parts.**
- **RFC:** RFC-0.55-002 — its own normative text, and its handoff's.
- **Why this is a separate entry and not an amendment to E-158.** E-158 recorded four requirements written
  against mechanisms their author had not read, closed 2026-12-05. These four were written **the same day**,
  in the RFC item that replaced the design E-158 was filed against, in a document whose own handoff tells
  the implementer to *"read the cause, not the list"* of E-158 — and they have E-158's cause exactly. An
  amendment would record a continuation; **a second entry records that filing the first one changed
  nothing**, which is the fact worth keeping.
- **1. C-R1 and C-R3 could not both hold.** C-R3 required the conformance and round-trip tests to pass
  **untouched**, and the handoff's §0.1(4) named an edit to a conformance test as *the signal that the
  format moved*. Rust converts nothing on assignment, so changing a field's **type** necessarily touches
  every construction and assignment site: `mirror_conformance.rs:13` is `b.generation = generation;`. The
  requirement was unsatisfiable, and the signal was a **false** signal — it told the implementer to stop
  on the evidence of doing the thing correctly. One `grep` of the test it named would have shown it.
- **2. C-R2 claimed a guarantee that does not hold.** It said `select_bcb_mirror` is the only site in the
  workspace that orders two generations and *"that is true **by compilation**"*. Two paths compile:
  `encode()[10..18]`, which C-D3 had already accepted, and `write_canonical(&mut dyn Canon)`, where `Canon`
  is a public trait with `fn u64(&mut self, name, v: u64)` so any implementor receives the raw value.
  **The second cannot be closed**: `fjell-schema/src/registry.rs:177` calls it to record the frozen schema,
  so the mechanism that proves the format frozen is the mechanism that leaks the field. **This is the
  sharpest instance**, because item C was itself a rewrite whose stated reason for replacing an allowlist
  was that *"a FAIL that can be spelled around is worse than a WARN that can, because it looks like a
  guarantee"* — and the replacement shipped a requirement asserting a guarantee that can be spelled around.
- **3. A-D6 and A-R4 contradicted each other.** A-D6 kept precondition 6's number *"dead beside 5's"* if it
  ceased refusing for `Exists::Yes`; A-R4 kept `Exists::Unknown`'s present text, which begins `6:`. The
  premise was wrong rather than the pair unlucky: ceasing to refuse for one `Exists` value is not ceasing
  to exist, and precondition 6 still fires for `Unknown`. The implementer settled it correctly and asked
  for the ruling rather than editing the RFC.
- **4. A-D3's *"`release.yml` is untouched"* was over-broad**, and the implementer obeyed it literally and
  correctly, leaving a comment at `:47` that this item's own change made false. The clause meant the
  triggers and the concurrency group; as written it also forbade fixing prose about behaviour the change
  altered, which contradicts the project's standing rule on stale documentation.
- **The cause, stated once.** In all four the author had the measured evidence for the **problem** and
  wrote the **remedy** from the shape he expected the mechanism to have — Rust's assignment rules, `Canon`'s
  visibility, what *retired* means for a precondition with two callers, what *untouched* covers. E-158's
  entry says the same sentence about four different requirements. **Filing an erratum about a habit does
  not interrupt the habit**; what interrupts it is reading the named mechanism before writing the clause
  that constrains it, and the only instance here where that was done — pricing B-13's rewording against
  `expected-markers.txt` before requiring it — took one command.
- **No gate sees any of these.** Two are contradictions between clauses of one document, one is an
  unsatisfiable evidence requirement, and one is a false claim about a type system. A check that reads an
  RFC's requirements against the tree they constrain does not exist and is not proposed here on the
  strength of a bad week.
- **Status: CLOSED 2026-12-05 by the commit that files it.** All four are settled in RFC-0.55-002's
  **Amendment 1**: C-R3 replaced with an evidence rule that distinguishes editing a *construction* site
  from editing an *expected value*; C-R2 narrowed to the typed path with both open paths named and not
  claimed closed; precondition 6 recorded as retained with a narrowed meaning; A-D3 clarified to its
  triggers and concurrency group. Nothing is owed to the implementer by this entry.

## E-163 — `rfc promote` chooses what to mark Implemented by filename, not by the milestone each RFC declares, so the 0.55 cut cannot be done with the tool and its refusal names the two fields that would make a false claim true

- **RFC:** none — an instrument.
- **Filed:** 2026-12-05, by the architect, before the 0.55 cut began, by running the tool's own
  `--dry-run` against the tree rather than reading its documentation.
- **The claim.** `v0-release-cycle.md`'s task 1 says the cut *moves `rfcs/accepted/RFC-<ver>-*.md` to
  `rfcs/done/`*, and `cargo xtask rfc promote <version>` implements it. `rfc_promote.rs:413` builds
  `let prefix = format!("RFC-{milestone}-")` and `:431` selects on `name.starts_with(&prefix)`. **The
  variable is named `milestone` and holds a filename number** — the conflation is in the code's own naming.
- **Why that is wrong.** An RFC's number names **the line it was written in**; the milestone it **ships in**
  is a separate fact, and every RFC already states it on a `**Milestone:**` header line. The tool never
  reads that field: it appears in `rfc_promote.rs` only inside test fixtures (`:914`, `:922`).
- **What it does at this cut, measured.** `cargo xtask rfc promote 0.55.0 --dry-run` lists
  **RFC-0.55-003** as a promotion target. That RFC declares `**Milestone:** 0.56, its first line`, was
  accepted by the owner on 2026-12-05 for the *next* line, and **has no implementation at all**. Promoting
  it would write `**Status:** Implemented (0.55.0)` onto a design nothing has built.
- **And the tool cannot complete this cut.** It is **all-or-nothing** by design — a good property, and the
  reason `a130ace` is not repeatable. Combined with a selection that always includes RFC-0.55-003, the two
  give an outcome neither intends: **either the cut marks an unbuilt RFC Implemented, or the tool refuses
  for ever.** There is no third result available from the tool. The by-hand path the cycle document keeps
  written down is the only way through, and it is the path with four subchecks watching and a precedent of
  going wrong under cut pressure.
- **The shape of the trap is the refusal itself, and this is the part worth keeping.** The tool refuses and
  **lists what to supply**: an `**Evidence:**` line, and a handoff directory. Both are absent from
  RFC-0.55-003 for the same honest reason — **nothing has been built, so there is no evidence and no
  handoff.** An implementer clearing a refusal item by item, under cut pressure, reaches a tree where an
  unbuilt RFC carries fabricated evidence and a stub handoff, and **every gate passes**, because no
  instrument reads an `Evidence:` line against the thing it claims. The fail-closed behaviour here is
  **accidental**: it comes from two absent files, not from the tool knowing 0.55-003 does not ship. The
  moment 0.56's line opens and that handoff exists, the guard thins by one.
- **Not novel, and the other direction already happened.** RFC-0.34-001, -002 and -003 shipped in
  **0.33.0** (`rfcs/README.md`'s Implemented table). There the same prefix match **under**-selected and the
  cut had to move them by hand. So the number and the shipping version have diverged before, in both
  directions, and the tool has been wrong about it both times — silently missing files then, silently
  including one now. The second is worse: a tool that does nothing is noticed.
- **The fix, and why it is not a flag.** Select on the `**Milestone:**` field each record already carries,
  not on the filename. An `--exclude` or `--only` flag would be a workaround kept in the architecture: it
  puts the knowledge *that 0.55-003 does not ship in 0.55* in the operator's head at the moment of the
  command, which is exactly where this project has repeatedly found it is not. The field is already
  written, already reviewed, and already part of the record. Reading it removes the whole class, including
  the 0.34 direction.
- **Status: OPEN**, tracked by `0.55`. **It blocks the cut and should**: Gate 7 requires 0 OPEN errata, so
  the register refuses the tag until this is fixed. That is the mechanism working, not an obstacle to route
  around — and the date is not to be moved to get the cut out (`release-handoff.md` §5).
- **2026-12-05 — this entry's own stated remedy was refused on review, and is corrected here.** The
  bullet above recommends *"select on the `**Milestone:**` field each record already carries"*, and
  RFC-0.55-004's first draft of item A did exactly that. The owner asked for it to be re-read against the
  project's design standard, and it fails: **that field is prose.** `**Milestone:**` is required by RFC 000
  only *advisorily* — the policy says in the same sentence that **no check enforces it** — it specifies no
  grammar for the value, **nothing in production reads it** (its three occurrences in code are all `format!`
  test fixtures), and its meaning is not uniform: on RFC-0.55-001 it names the line the RFC was written in,
  on RFC-0.55-003 it was written to name the line it ships in, while that same line's prose says the
  opposite. A first-token grammar over it **accepts `0.55 line; ships in 0.56`, `0.55 line, deferred to
  0.56` and `0.55 (written), 0.56 (ships)` as `0.55`** — measured, not argued — which is **this erratum
  reproduced through its own fix, silently.** The remedy is instead a field made for the purpose,
  `**Ships in:** <milestone>`, with one legal form held by a subcheck that runs on every invocation rather
  than by a parser that must stay lucky. **A tolerant parser is a workaround kept in the architecture**, the
  same fault RFC-0.55-002's item C was rewritten to remove one document earlier. See RFC-0.55-004 A-D2,
  A-D3.
- **Resolution: ~~OPEN~~ → CLOSED 2026-12-06 by RFC-0.55-004 item A.** Selection is now the declared
  `**Ships in:**` field, read by one function (`fjell_consistency_check::ships_in::declared`) that the new
  `ships-in` subcheck and `rfc promote` both call — so a malformed value is refused on every
  `consistency-check` run, not when a cut starts. **Verified by the architect at the tip:**
  `rfc promote 0.55.0 --dry-run` names **RFC-0.55-001, -002 and -004 and not -003**, and
  `rfc promote 0.56.0 --dry-run` names **-003 only**. Every prose row of A-D3's table is now a rejected
  case in a const (`ships_in::A_D3_PROSE_ROWS`) that both crates read, and mutations A1-A7 — first-token
  grammar, whitespace tolerated, `**Milestone:**` as fallback, body read, filename selection restored,
  filename fallback, silent subcheck — are each RED by a named failing test. `**Milestone:**` is unread and
  RFC-0.55-003's narrative is untouched. No flag was added.
- **2026-12-05 — tracking moves from `0.55` to RFC-0.55-004.** The remedy is specified as that RFC's item A; the bare milestone said *fixed in this line* and named nothing that could be reviewed. **The status is unchanged** — an erratum is not closed by a document.

## E-164 — two instruments disagree about one line of every RFC, and only the one that runs after the cut begins enforces the stricter form

- **RFC:** none — an instrument.
- **Filed:** 2026-12-05, by the architect, found while clearing E-163's dry-run.
- **The claim.** `rfc_promote.rs:491` requires line 3 to begin exactly
  `**Status:** Accepted — accepted <date>`, and refuses the promotion otherwise. The `rfc-status-folder`
  subcheck reads the same line and **accepts any trailing prose**: it extracts the status *word*, checks it
  names a state RFC 000 defines and that the folder allows it, and stops
  (`rfc_status_folder.rs:101-113`).
- **How that showed.** All three RFC-0.55-00x files carried
  `**Status:** Accepted — by the owner, 2026-12-05`, and both handoffs carried the matching free form on
  line 5. **`consistency-check` passed all 36 subchecks on every one of them**, through several commits and
  several reviews. The form was only refused by a tool that runs after the cut has started — six of the
  nine reasons in E-163's first dry-run were this, not E-163.
- **The sharp part.** `rfc_status_folder.rs:165` uses
  `"**Status:** Accepted — by the owner, 2026-08-03
"` **as a passing test fixture.** The gate does not
  merely fail to notice the free form; it is *tested* to accept it. So the two instruments are each correct
  by their own tests and contradict each other about the same bytes, and the contradiction is only
  reachable by starting a cut.
- **This is E-139's family.** A thing that is red only at the cut, while every gate is green, is the exact
  failure that made criterion 3 a gate. The difference is that E-139's was caught by CI after the tag; this
  one has no instrument behind it at all.
- **Fixed in the filing commit** for the five live files: the three RFCs' line 3 now reads
  `**Status:** Accepted — accepted 2026-12-05` and both handoffs' line 5 reads
  `(Accepted, 2026-12-05)`. The owner's attribution is not lost — it is on each RFC's `Tracks`
  or `Milestone` line, which is prose and the right place for it; line 3 is a field two tools parse.
- **Status: OPEN**, tracked by `0.55`. The five files are repaired, but **nothing stops the next RFC from
  carrying the free form again**, and the gate's fixture still blesses it. The remedy is for
  `rfc-status-folder` to hold an `Accepted` RFC's line 3 to the form the cut requires — one parser, read by
  both — and for that fixture to become a failing case. **Repairing the instances is not closing this**;
  the entry stays open until one instrument owns the form.
- **Resolution: ~~OPEN~~ → CLOSED 2026-12-06 by RFC-0.55-004 item B**, for the two lines it named. One
  parse of `**Status:** Accepted — accepted YYYY-MM-DD` (`status::accepted_line_date`) is called by both
  `rfc-status-folder` and `rfc_promote.rs`, whose private `is_date` is gone; binding the rule to
  `accepted/` required the subcheck to learn the folder, and judgement was split from printing so its tests
  assert the **named** problem. **B-R3 was met in the form that keeps the evidence:** the fixture that
  asserted SUCCESS on the loose form is *kept with its polarity reversed*, renamed
  `the_loose_accepted_form_the_cut_refuses_now_fails_the_gate`, with the canonical form as a new passing
  case and twelve further loose forms walked. **B-R4's answer was measured, not assumed:** no instrument
  owned a handoff's line 5 — loosening RFC-0.55-001's made `handoff-status` **and the whole**
  `consistency-check --all` pass while the cut refused it — so the same treatment was extended to it, and
  the tool's own reading was kept neither tighter nor looser. **A third line of the same class was found
  and is filed separately as E-165**; this entry closes on the two lines it was filed about.
- **2026-12-05 — tracking moves from `0.55` to RFC-0.55-004.** The remedy is specified as that RFC's item B; the bare milestone said *fixed in this line* and named nothing that could be reviewed. **The status is unchanged** — an erratum is not closed by a document.


## E-165 — a handoff's governing-RFC link must be on line 3 for the cut, and the gate that reads that link does not care which line it is on

- **RFC:** none — an instrument.
- **Filed:** 2026-12-06, by the architect, on the implementer's report. **They found it by reading the
  source, said plainly that they had not probed it and had not extended their fix to it, and gave the
  reason — `test-all` was running on the tree.** B-R4 named line 5 only, so stopping at its boundary and
  reporting the neighbour was the correct call, and it is why this is a separate entry.
- **The claim.** `rfc_promote.rs` requires a handoff's **line 3** to carry `**Governing RFC:**` with the
  `../../accepted/<name>` link, and rewrites that link to `../../done/` when it promotes. `handoff-status`
  finds the governing-RFC link on **any** line and checks only that it resolves. So the position is load
  bearing for the cut and unowned by any gate.
- **Measured at the tip, with the file restored afterwards.** Moving the link from line 3 to line 4 of
  `rfcs/handoffs/RFC-0.55-004-…/implementation-handoff.md` left **`handoff-status: PASS (104 handoffs
  checked)`** and **the whole `consistency-check --all` at `PASS (37 subchecks)`**, while
  `rfc promote 0.55.0 --dry-run` refused and named the file. The whole gate was run, not only the subcheck
  the grep pointed at, because a grep naming two files is a hypothesis.
- **Latent, precisely.** All 104 handoffs currently carry the link on line 3, and the 0.55.0 dry-run's
  three refusals are all about absent `**Evidence:**` lines. **Nothing is wrong in the tree; nothing would
  notice if it were.**
- **This is the third instance of E-164's class, and it was live while E-164's fix was being built.** That
  is the fact worth keeping, and it is why this is an entry rather than an amendment — the same reason
  **E-162** was filed separately from E-158. A fix aimed at *two instruments disagreeing about one line*
  closed the two lines it named and left a third, because the entry had named lines instead of naming the
  class.
- **Resolution: ~~OPEN~~ → CLOSED 2026-12-06 by RFC-0.55-004 B-R5.** `handoff-status` now holds the
  governing-RFC link's **position** through `status::accepted_handoff_governing_line_ok` — **one
  implementation** (`tools/fjell-consistency-check/src/status.rs:208`) with **two call sites**, the gate at
  `handoff_status.rs:129` and the cut at `crates/fjell-tools/src/rfc_promote.rs:573`, which dropped its
  inline test. It binds only when the governing RFC is `Accepted`, as line 5 does, and no other header
  line's position is checked. **Verified by the architect with a before-and-after control on a different
  handoff than the implementer used:** the same probe that yesterday left `handoff-status: PASS (104
  handoffs checked)` and `consistency-check: PASS (37 subchecks)` now makes **`handoff-status: FAIL`** and
  the whole check fail, while the cut refuses the same file — so the gate and the cut agree where they
  disagreed, and the rule is not tuned to one file. Restored; tree clean.
- **Status: OPEN**, tracked by **RFC-0.55-004** (its new **B-R5**). The remedy is the one the implementer
  has already built twice: hold the position through `status::`, from the same function the tool reads.
  **Gate 7 therefore still refuses the 0.55 tag**, over a one-line extension of work already done.


## Summary

| Errata | Tracking RFC | Status |
|--------|--------------|--------|
| E-001 Ed25519 vectors | RFC-v0.16-001 | CLOSED |
| E-002 key encryption | RFC-v0.16-006 | CLOSED |
| E-003 wire length | 0.15 | CLOSED |
| E-004 hardware boot | RFC-v0.16-005 | ACCEPTED (v1.0 limitation) |
| E-005 recovery drill | RFC-v0.16-003 | CLOSED |
| E-006 catalog tags | RFC-v0.16-007 | CLOSED |
| E-007 threat review | RFC-v0.16-005 | CLOSED |
| E-008 recovery follow-test | RFC-v0.16-003 | CLOSED |
| E-009 non-goals review | RFC-v0.16-005 | CLOSED |
| E-010 IPC words delivery | 0.20 | CLOSED |
| E-011 cap_install rights validation | RFC-v0.21.3-001 | CLOSED |
| E-012 **the v1.0 release checklist's Step 9 signed a glob that matched nothing** - it iterated `target/release-bundles/*.bundle`; nothing in the toolchain writes that path or produces a `.bundle`, and the signable artefact is `fjell-os-v{version}.tar.gz`, which exists only after Step 12. ACCEPTED 2026-07-31 as a deliberate deferral (the v1.0 checklist audit was cut from v0.22 scope). **Fixed in 0.47:** Step 9 is a pointer and the signature is **Step 12b**, carrying the real `sign-bundle` / `verify-bundle-sig` commands. **Run verbatim on the real 5.9 MB archive with a throwaway key, with two controls** - wrong public key gave `FAIL - SigVerifyFailed`, one appended byte gave `FAIL - Tampered: bundle digest mismatch` - which is the standing rule that a command written into a procedure document is run before it is committed. The second release-procedure defect this project has closed by running the step rather than reading it | RFC-v0.22-001 | CLOSED |
| E-013 gate tools' own tests run under no mechanism (tier 1 `--lib`, and never named in CI) | RFC-0.29-001 | CLOSED |
| E-014 instruments deciding by fixed-string match | RFC-0.29-002 | ACCEPTED |
| E-015 hand-enumerated instrument scopes drifted from reality | RFC-0.29-002 | CLOSED |
| E-016 no link, index, or count integrity instrument | RFC-0.27-001 | CLOSED |
| E-017 audit `sound` verdicts not all demonstration-backed | RFC-0.29-002 | CLOSED |
| E-018 `PRIORITY_USER` three copies, two values — init starves other tasks | RFC-0.26-001 | CLOSED |
| E-019 `ipc` negative profile assumes an unsynchronised scheduling order | RFC-0.28-003 | CLOSED |
| E-020 ABDD live path no longer runs — `sample-service` asserts peer readiness instead of synchronising | RFC-0.26-004 | CLOSED |
| E-021 `init::wait_ready_exact` consumes and drops other tasks' IPC, blocking callers forever | RFC-0.26-004 | CLOSED |
| E-022 `sys_ipc_send`'s one-way path blocks the sender on `Queued`, against its own documented contract | RFC-0.27-002 | CLOSED |
| E-023 release tool's `RELEASE.md` generation and consistency checks never built (4 of 5 behaviours) | RFC-0.27-001 | CLOSED |
| E-024 `init` co-receives on four services' own endpoints (corrected from "nine"); RFC-0.26-004's one-receiver invariant is narrower than its text | RFC-0.28-001 | CLOSED |
| E-025 `trust-report` and `unsafe-audit` walk untracked scratch trees; three tools carry three disagreeing exclusion lists | RFC-0.28-005 | CLOSED |
| E-026 no QEMU evidence has ever been committed with the document citing it; `tests/runs/` tier logs carry no serial transcript | RFC-0.27-004 | CLOSED |
| E-027 the "threat-model gate" asserted by the v0.9–v0.15 handoff was never built | 0.44 | CLOSED |
| E-028 RFC-v0.7.3-002's specified crypto-profile/crypto-roadmap docs do not exist in the tree | 0.44 | CLOSED |
| E-029 two historical QEMU-log citations (RFC-0.26-004, archived RFC-0.26-002) remain unresolvable | RFC-0.28-005 | CLOSED |
| E-030 nothing checks that `[workspace.package] version` and `fjell-os`'s `fjell-abi` version pin agree | RFC-0.28-005 | CLOSED |
| E-031 RFC 058's `READY_ACCEPTED` is unreachable by construction; the svc profile expects 2 of 4 markers | RFC-0.28-001 | CLOSED |
| E-032 35 hand-rolled syscall `asm!` blocks in 14 crates carried three register-contract bugs (`a6` omitted ×12, `a0` as plain `in` ×18, `IpcCall` reply words ×3) | RFC-0.28-002 | CLOSED |
| E-033 `sys_ipc_recv`/`sys_cap_inspect`/`sys_ipc_call_words` carried E-032's bug classes inside fjell-syscall itself; `sys_cap_inspect`'s second call was `CapRevoke`, not a race window | RFC-0.28-004 | CLOSED |
| E-034 four `send` helpers take a payload word the kernel has never carried (no word count packed in the tag) | RFC-0.34-004 | CLOSED |
| E-035 the ABI baseline is never re-recorded; additive drift accumulates and would be absorbed unreviewed | RFC-0.30-002 | CLOSED |
| E-036 T20's two-build check is invoked nowhere, could not fail if it were (no clean between builds), and no mode covers the kernel | RFC-0.30-001 | CLOSED |
| E-037 the toolchain version is declared in twenty-two places (a drift gate now checks 21 of them agree); ~~two survivors~~ -> ~~one~~ -> none: consolidation CLOSED by RFC-0.31-002 (22 places -> five, four of them documentation), and the channel pinned exactly at 1.98.1 by RFC-0.31-003 | RFC-0.31-003 | CLOSED |
| E-038 four subchecks fail without a result line naming themselves when an RFC folder is absent | RFC-0.30-002 | CLOSED |
| E-039 the architect has been Responsible for the cut at five consecutive releases; the Roles table assigns that to the implementer | 0.30 | CLOSED |
| E-040 `qemu-test` accepts six milestones (`m1`-`m6`) whose PASS marker nothing emits; they burn a full QEMU timeout and report FAIL, and E-015 was closed with them surviving | RFC-0.31-001 | CLOSED |
| E-041 CI had one green run in 152 (last 2026-05-05): apt `rust-src` cannot `build-std`, so no CI job had ever built the kernel or a service, and every "runs in CI" claim since June was read from `ci.yml`, not from a run | RFC-0.31-002 | CLOSED |
| E-042 `fjell-identityd` has never compiled for `riscv64gc-unknown-none-elf`: it was written against `fjell-service-api/src/storaged.rs`, an orphan skeleton no `mod` ever included; the one job that checks it had never reached it | 0.31 | CLOSED |
| E-043 the fuzz harness had never run: every weekly `fuzz-nightly` run since 2026-06-06 failed (workspace membership, paths broken by the July reorg, 5 of 8 targets calling functions that never existed), and the job was schedule-only; rebuilt against the six real byte decoders and fuzzed on CI | RFC-0.32-001 | CLOSED |
| E-044 ADR-0009's A/B boot-control state machine has no runtime client: nothing sends `bootctl` a message, the health model is used by nothing, and no reboot syscall is dispatched | RFC-0.33-001 | CLOSED |
| E-045 the frozen wire-format schemas were never enforced: the generator and comparison test RFC-v0.6-003 specified were never built, CI checks only that the files exist, and both formats checked have drifted with no version bump | RFC-0.33-003 | CLOSED |
| E-046 Rust structs reinterpreted as raw bytes unsoundly: `reassemble` decodes cross-service IPC bytes into an enum-bearing, non-`repr(C)` type, and the boot-control and store-superblock checksums read padding | RFC-0.32-002 | CLOSED |
| E-047 `fjell-dtb-derive`'s `get_string` adds two `u32` offsets from the device tree unchecked: a crafted tree panics it (overflow checks) or reads the wrong string (none); found by RFC-0.32-001's first fuzz run | 0.32 | CLOSED |
| E-048 `fjell-dtb-derive` has never derived a board profile from a real device tree (QEMU `virt` gives `MissingPlic`), nothing uses it, and ADR-v0.5-002 and RFC-v0.5-002 describe callers, a `profile derive` command and an `UnknownNode` error that do not exist | RFC-0.33-005 | CLOSED |
| E-049 `fjell-ci-coverage --check` exits 1 on today's workflow and nothing runs it; its matcher counts any `-p ` on a line, so `mkdir -p "<path>"` reads as a covered package | RFC-0.33-004 | CLOSED |
| E-050 76 of the 135 files under `docs/src` are absent from `SUMMARY.md`, so they are in no book — all 41 ADRs among them; the book's pages point at documents outside it, one claiming to be a symlink where none exists; four directory names exist twice and `docs/book/` is not ignored | RFC-0.32-003 | CLOSED |
| E-051 the security advisory process is specified by RFC-v0.15-003 (Implemented) and has neither artefact — no `advisory-process.md`, no `advisories/` directory; the release checklist publishes a placeholder `security@<domain>` beside SECURITY.md's working channel, with a different acknowledgement commitment; and nothing checks advisories for 153 third-party packages | RFC-0.32-004 | CLOSED |
| E-052 eleven citations in the published book are relative paths that leave the book: they resolve on disk, so `doc-links` passes, and 404 on the site — and converting them to repository URLs turns `standards-mapping` and `evidence` red, because both resolve a citation as a filesystem path | RFC-0.33-004 | CLOSED |
| E-053 two published RustSec advisories applied to `Cargo.lock` — RUSTSEC-2026-0204 (`crossbeam-epoch`, a benchmark dev-dependency) and RUSTSEC-2026-0190 (`anyhow`, locked but compiled for no target) — and nothing checked; found by RFC-0.32-004's first dependency-check run | 0.32 | CLOSED |
| E-054 the book cannot say who Fjell is for: inclusion is a founding pillar of the requirements and is absent from both intro pages, while N3's rationale and the identity list narrow the audience to headless industrial nodes — and the same book's requirements chapter still lists accessible-UI devices as a primary target | RFC-0.33-002 | CLOSED |
| E-055 `fjell-init` writes struct padding to disk through four raw `from_raw_parts` views — E-046 Finding 4's class on the write side; the probe that reported "0 sites outside the kernel" in E-046's closure, the 0.32.0 CHANGELOG and the 0.32.0 record was a `grep` that silently skips NUL-containing files, and `fjell-init` was the only one | RFC-0.33-003 | CLOSED |
| E-056 the ABI snapshot hashes an enum's declaration line, not its variants, so `Reboot = 120`'s removal and `PlatformReboot`'s addition — both syscall-ABI changes — registered zero drift; `pub fn`/`pub const` items are caught correctly | RFC-0.33-004 | CLOSED |
| E-067 the ABI snapshot's hash of a braced struct or a trait is its declaration line, so adding a field or a method is zero drift (E-056's class, beyond enums) | 0.34 | CLOSED |
| E-068 `fjell-diagnosticsd` documents and sends an `AUDIT_QUERY` protocol that `fjell-auditd` has never implemented — **closed by retraction**: the sub-protocol is deleted, not implemented; its consequence was corrected from "returns nothing, silently" to a hang, and every bundle now states its audit section unavailable rather than silently empty | RFC-0.35-002 | CLOSED |
| E-069 `fjell-secure-transportd` declares four client endpoints and polls exactly one, under a comment saying it polls three in round-robin — **closed by retraction**: the two never-served endpoint constants are deleted, the comment no longer claims a round-robin | RFC-0.35-002 | CLOSED |
| E-070 `fjell-upgraded`'s update-index fetch has never completed — the channel-kind word its open request should carry is never carried — in the one area whose QEMU tiers are not release-gated and have no emitting scenario — **closed as to the vanishing message, not as to the fetch**: it still returns `None`, now because the TLS handshake correctly fails closed against an unprovisioned trust anchor, a separate limitation already in `v1-limitations.md` | RFC-0.35-001 | CLOSED |
| E-071 `fjell-repro-check` silently ignores an unrecognised flag and falls through to its full two-build mode, and has no `--help`, so asking for usage starts a build that can race a concurrent `test-all` — twice now — **closed by rejection**: an unrecognised argument exits non-zero, `--help` prints the usage, neither builds; the sweep for the same shape found and fixed two more tools and a real four-site caller bug it had been hiding | RFC-0.35-003 | CLOSED |
| E-072 five services declare CSpace slots the kernel never installs (eleven slots, zero installs); `secure-transportd` and `diagnosticsd` busy-spin for the lifetime of every boot on the recv error, each under a comment describing the work it is doing; E-070 sits on top of this | RFC-0.35-001 | CLOSED |
| E-057 `qemu_run.rs::load_profile` splits `expected_markers` on every comma and the first `]`, including inside a quoted string, so a marker can be silently split or truncated — both failing open | RFC-0.33-004 | CLOSED |
| E-058 an absent or crashed presentation stalls the publishers the design claims are independent of it: `semantic-stream` forwards to the proxy with a blocking call before replying, measured at 313 → 125 output lines with the proxy absent | RFC-0.34-001 | CLOSED |
| E-059 the presentation's action return leg carries its rights as an IPC payload word and `semantic-stream` authorises against it, under a comment claiming the value is kernel-verified and not self-asserted; a permitted action executes nothing today | RFC-0.34-004 | CLOSED |
| E-060 the threat model contains no proxy and no presentation, so the component that receives every operator-facing byte — and can stall the node (E-058) — has never been analysed as a boundary | RFC-0.34-005 | CLOSED |
| E-061 a full task table, and three other failures in `spawn.rs`, all report `SysError::NoMemory`, so an overflowing table surfaces as a bare `init: spawn error` | 0.34 | CLOSED |
| E-062 the per-task console line buffer is never resolved when a task leaves, so a dying task's last words are lost (and, had a slot ever been reused, would have prefixed a live task's line); `DBG_LINE = 160` also split longer lines silently. **The eight junk bytes this was filed over were a different defect** — `storaged`'s own probe writes — and both are fixed | 0.34 | CLOSED |
| E-063 `M6: storaged ready` is printed by both `storaged` and `init`, so every tier asserting it passes on `init`'s line alone and does not identify the writer | 0.34 | CLOSED |
| E-064 the boot shim's BSS zero-fill overwrites the DTB pointer in `a1` three lines above the comment saying it does not, so the kernel receives `__bss_end` as `dtb_pa`, the reserve meant to protect the device tree fails on its first frame and is discarded, and the real DTB page stays allocatable | 0.34 | CLOSED |
| E-065 two digest streams that produce bytes (the measurement chain digest, and the bundle digest, whose one big-endian `u32` `Canon` did not yet express) still had no generated description — named survivors of E-045's census; the semantic wire codec was resolved by RFC-0.34-003, and the two `#[repr(C)]` layouts split to E-073 — **closed by moving both onto `Canon`**, against goldens captured first, with the existing eighteen descriptions unchanged | RFC-0.35-004 | CLOSED |
| E-073 `fjell-audit-format`'s and `fjell-net-format`'s `#[repr(C)]` layouts are described by nothing a gate compares, and `AuditRecordBin` is written raw by the kernel's `sys_audit_drain`, so closing it honestly is a kernel-side change — split from E-065 | unscheduled | ACCEPTED |
| E-074 `fjell-attestd`'s `push_attestation` and `fjell-netd`'s `CAP_DRV_EP` address a peer through a capability nobody installs and have no caller at all — split from E-072 at its closure so a CLOSED entry does not carry live residuals; **closed by deletion**, as ruled | RFC-0.35-002 | CLOSED |
| E-075 `fjell-secure-transportd` and `fjell-diagnosticsd` each announce readiness to somewhere that is not `service-manager` — one into an uninstalled slot, one into its own shared identity endpoint — each under a comment saying it notifies `service-manager`; named inside E-072 and left behind when that entry closed — closed by adopting `SERVICE_READY_SEND_SLOT` and a new per-service observable | RFC-0.36-001 | CLOSED |
| E-076 `fjell-diagnosticsd`'s `query_measurement_head` addresses a slot nobody installs and returns a 32-byte zero digest on failure, so a diagnostic bundle claims it measured nothing rather than saying it could not ask — in the same struct and commit as the `audit_available` flag added so the audit section could not be silently empty — closed by an availability flag the querying code alone may set true | RFC-0.36-001 | CLOSED |
| E-077 `cargo xtask bench`'s `--baseline`/`--check` flags fail open to "just print" on a typo or misremembered flag, so a caller believes a baseline was written or checked when it was only printed — closed by rejecting an unrecognised argument with usage, exit 2 | RFC-0.36-002 | CLOSED |
| E-078 `fjell-diagnosticsd` cannot receive (slot 1 uninstalled), nothing in the tree can ask it (`BUILD_BUNDLE`/`PUSH` have no sender), and it cannot reach `measuredd` or push — every path dead behind a six-constant protocol; the premise E-075 and E-076 were latent because of (both closed by RFC-0.36-001, which also fixed the readiness send this row used to name); the asker is already specified — RFC-v0.8-005's fleet manager, not an operator console — so what is missing is the wiring at both ends plus a threat-model entry for the export boundary | RFC-0.37-001 | CLOSED |
| E-079 `fjell-diagnosticsd::build_bundle` passes a literal zero as `last_attestation` without ever querying one (E-076's class, second instance), a literal `1` as `keyring_anchor_epoch` the same way (found by the implementer's own sweep), and calls `add_intent` with literal arguments, so the bundle's semantic-intents section is one fabricated record claiming an update staging was confirmed — invented data inside an artefact the builder signs — closed by removing both literals' constructor parameters and deleting the fabricated call | RFC-0.36-001 | CLOSED |
| E-080 `DiagnosticBundle::write_canonical` omits `provider_id` and `keyring_anchor_epoch`, which RFC-v0.4-005 §6.4's own digest formula lists, so the trust provider and key epoch a signed diagnostic bundle claims are outside the signature and can be altered without invalidating it; the `bundle_digest_covers_all_fields` test §8 names has zero occurrences in the tree — closed by writing both fields and the named test, demonstrated failing against the unmodified encoder first | RFC-0.36-001 | CLOSED |
| E-081 `fjell-fleetd` has no event loop at all — it prints `ready` then `sys_exit(0)` directly beneath a section header naming one, and declares no capability slots. E-078 calls it one of "two stubs facing each other"; it has exited, so E-078's named asker cannot ask. `fjell-netd`'s same-class defect split to E-084 | RFC-0.37-001 | CLOSED |
| E-082 exit criterion 2's "0 warning lines" is partly bought by crate-level `#![allow(...)]` in 13 crates, 3 of them suppressing `unreachable_code` — behind which `fjell-netd` hides E-081's unreachable loop while `fjell-secure-transportd` and `fjell-driver-virtio-net` suppress nothing at all | RFC-0.37-002 | CLOSED |
| E-083 `fjell-diagnosticsd` sends `0x320`/`0x321` for a head query `fjell-measuredd` serves as the shared `GET_HEAD`/`HEAD_REPLY` (`0x303`/`0x304`), so the query would match no arm even with the capability installed — and `0x320`/`0x321` are already `recoveryd::READY`/`LIST_SNAPSHOTS` in the shared API; plus five hand-copied `SXT_*` values, the shape RFC-0.36-001 removed for `verifyd` | RFC-0.37-001 | CLOSED |
| E-084 `fjell-netd`'s complete IPC event loop is statically unreachable after `sys_exit(0)` (which is `-> !`), and the crate suppresses `unreachable_code` crate-wide so the compiler never says so; the exit is disclosed in the stub list, the dead loop behind it is not — split from E-081 because the remedy differs | RFC-0.37-002 | CLOSED |
| E-085 `fjell-measuredd`'s `GET_HEAD` replies with 8 of the chain digest's 32 bytes (`cd_lo`) alongside a sequence number and a dropped count, in a 3-word `reply` — so the protocol cannot return the digest it names, for any consumer; fixing E-083's tags alone would land a sequence number in a `Digest32` and report it `available: true` | RFC-0.38-001 | CLOSED |
| E-086 `fjell-init` appends four measurement events per boot whose "subject digest" is a literal (`0x0011`, `0xAB` ×3) with the rest zero, and nothing in the tree computes a digest of anything — the kernel embeds every service binary with `include_bytes!` and never hashes one. The attestation root is built from placeholders, live on every boot, disclosed nowhere | RFC-0.38-001 | CLOSED |
| E-087 `measuredd`'s `EXPORT_LOG` replies `EXPORT_CHUNK` with a sequence number and zeros then `EXPORT_DONE` — no loop, no content, no caller ever — and E-085's own resolution cited it as the working chunking pattern to follow | RFC-0.44-001 | CLOSED |
| E-088 `sys_cap_bind_lease` performs no authority check, is dispatched ungated, and sets `cap.lease` unconditionally — its doc comment promises a `LeaseAdmin`/`LEASE_CREATE` gate and its own justification ("all spawned services receive a LeaseAdmin cap at slot 4") is false: three tasks hold one, only `neg-test` at slot 4. The epoch read admitted a `Revoked` slot too; the closure records that rebinding to the *same* revoked lease was measured **not** to revive the capability (`check_active` needs `Active`), and that a task with no `LeaseAdmin` binding it to a *different* `Active` lease did — the one step RFC 015 never covered. Fails **open**, so E-011's ground for ACCEPTED does not apply | RFC-0.38-002 | CLOSED |
| E-089 `sys_ipc_try_recv` discards its task table, so it never wakes a one-way sender nor installs a reply edge; `driver-uart` blocks in its send and never reaches `sys_irq_ack`, so UART RX delivers exactly one byte per boot — invisible because all nine injecting profiles send a single character | RFC-0.38-003 | CLOSED |
| E-090 `RFC-v0.7.4-003` (Implemented) specified a `LEASE_BIND` right at `1 << 25`, a lease-scope check and an audit code for `sys_cap_bind_lease`; none of the three exists, and `1 << 25` is unallocated. RFC-0.38-002 therefore gated the syscall on `LEASE_CREATE`, as its doc comment and RFC 049 name — so it fails closed, but the right that gates creating a lease also gates binding one, and with no scope check a `LeaseAdmin` holder may bind any capability it owns to any `Active` lease. Third instance of an RFC marked Implemented with an unbuilt named deliverable (E-023, E-028). **Narrowed 2026-10-22 to the rebind half**; the first-bind half is E-091 | RFC-0.38-004 | CLOSED |
| E-091 nothing limits *which* lease a holder may bind to: `RFC-v0.7.4-003` (Implemented) specified a `LEASE_BIND` right at `1 << 25`, a lease-scope check and audit code `0x0604`, and none exists. Split from E-090 when RFC-0.38-004 took that entry's rebind half; RFC-0.38-004 makes a binding immutable but does not constrain the first bind, so a `LeaseAdmin` + `LEASE_CREATE` holder may still bind an unbound capability to any `Active` lease, including one it does not own. **CLOSED 2026-11-10 by RFC-0.42-001.** `CapRights::LEASE_BIND = 1 << 30` exists and is granted explicitly at exactly the three `LeaseAdmin` sites, with **neither aggregate carrying it** — `ALL_NON_META` and `ALL_DEFINED` both stop below bit 30, so a blanket grant does not confer the new authority. `sys_cap_bind_lease` now requires `LEASE_CREATE` **and** `LEASE_BIND` on the **same** capability and refuses a lease whose recorded owner is not the caller. **The done RFC's own clause was the hole, not the fix:** it refused only when the caller was neither owner *nor* a `LeaseAdmin` with scope over the lease, and every `LeaseAdmin` here is `ObjectScope::Any`, so implementing it faithfully would have permitted everything; the implemented rule is *a task binds only a lease it created*, and `rfcs/done/RFC-v0.7.4-003` is annotated with both deviations. Audit `0x0604` is a **published** `AuditKind::LeaseBindRejected` rather than a kernel-private code that the decoder would render as `Internal` — which is E-092, closed by RFC-0.40-002. **Verified on a real boot:** `{"kind":"lease.bind_rejected","arg0":4,"arg1":10,"result":-3,...}` (`-3` is `PermissionDenied`), asserted by a new `expect_echoed` line in `audit.toml`, with both `NEG:IPC:*` revoke markers still emitted after the two test protocols were reversed; and with a **failure-case control** — removing the owner check turned the `audit` tier FAIL. *(E-093 left this line by Amendment 2.)* | RFC-0.42-001 | CLOSED |
| E-092 the kernel appends `AuditKindInternal::LeaseRevoked = 40` on every lease revocation while the published decoder has `LeaseRevoked = 16` and `_ => Internal` with no arm for 40 — so every revocation record reads as `Internal` and the ABI's own `LeaseRevoked` is unreachable, nothing emitting 16. `CapDenied = 41` has no emitter and no decoder arm. Unlike the `CapMint`-for-a-bind mislabel beside which it was found, fixing this needs no ABI addition | RFC-0.40-002 | CLOSED |
| E-093 `RFC-v0.7.4-003` removed kernel-local recursive revocation (`parent = None`) on the stated premise that "every meaningful cap MUST have a lease"; nothing enforces it and bootstrap capabilities carry `lease: None`, which a copy inherits. So a capability that was never lease-bound has no recursive revocation at all. Distinct from E-090 (a binding could be replaced) and E-091 (which lease a bind may target): this is the mechanism's coverage. **Correction, architect 2026-11-09, from 0.42-001's investigation: this entry said the capability has "neither parent links, which were deleted, nor a lease", and the first half is wrong.** `Capability::derive()` (`fjell-cap/src/slot.rs:65`) sets **`parent: Some(self_slot)`** and inherits `lease: self.lease`, so the derivation tree *does* form; `cspace.rs:208-210` clears `parent` **on copy only**, deliberately. **Second correction, 2026-11-10, and it supersedes the first: "unanchored roots" was also not the defect.** RFC-0.42-001 Amendment 1 ruled that the anchor belonged at *propagation*; the implementer then measured and **there is no propagation**. `cap_present` is constructed `false` at all four of its construction sites, so **a message never carries a capability**, and every `cspace_mut` in `cap/syscall.rs` targets the caller's own CSpace except `sys_cap_install`'s, **which has no dispatch arm**. No live path puts a capability into another task's CSpace, so "the copy that outlives the copier" does not exist — a copy lives in its copier's CSpace and dies with it. **The true gap is the absence of *external* revocation:** an unbound kernel grant can be removed from a task only by killing the task or by the holder dropping it, and nothing can say *"revoke authority X from task T"* without ending T. That is smaller and more precise than "recursive revocation covers nothing", and its remedy is a **mechanism that does not exist** — a revoke-by-slot syscall for a privileged holder, or kernel-minted per-task leases once **E-110**'s slot recycling lands. **Removed from 0.42-001 by Amendment 2** rather than pretend-fixed there: that line is E-091 only. *Three framings of this entry have now been wrong — "parent links deleted", then "unanchored roots", then "propagation" — each time because the architect reasoned from this register and from `cspace.rs`'s doc comment instead of measuring the code, and each time the implementer's measurement settled it.* **Unscheduled** | unscheduled | CLOSED |
| E-094 `attestd`'s signed record is built by `AttestationRecordV2::dev` from constants — `kernel_digest` `0x11`, release/rootfs/policy `0x22`/`0x33`/`0x44`, `chain_digest` `0x55`, `head_seq: 1` — and asserts `release_verified`/`rootfs_verified`/`policy_verified: **true**` with nothing verifying; `sign_v2` takes the sequence number as `_meas_seq` and never reads it, and `attestd` holds no endpoint to `measuredd`. So repairing the measurement chain cannot change what any attestation record says, and E-086's "compounds through the whole attestation path" is wrong in its middle link — both corrected | RFC-0.40-001 | CLOSED |
| E-095 three of the measurement chain's four recorded events still record the literal `0xAB` — release, rootfs and policy "verified" — because nothing in the tree verifies a release, a rootfs or a policy bundle; RFC-0.38-001 made the fourth real. Split from E-086 at its closure by the E-074-from-E-072 test, a residual with its own remedy rather than a statement of the closing line's scope. Distinct from E-094, which asserts those same three verifications succeeded | unscheduled | ACCEPTED |
| E-096 the measurement chain's `source` — "which service produced the event" — is decoded from the caller's own word by `measuredd`'s `APPEND_EVENT`, while the kernel-attested sender is received and discarded ("unused here"). Three events per boot declare `MeasurementSource::Verifyd` although `init` sends them and never consults `verifyd`. RFC-0.38-001 fixed the classification inside `measuredd` for `APPEND_IMAGE_SET` — "so a caller cannot relabel it" — and left `APPEND_EVENT` trusting the caller. Also: `APPEND_EVENT` carries 16 of a digest's 32 bytes, E-085's defect on the append side, a dependency for E-095 | RFC-0.39-001 | CLOSED |
| E-097 the `semantic` tier fails intermittently: `upgraded`'s 46-character text string reads back as 46 NUL bytes and `clean-console` refuses. Bimodal in `upgraded`'s physical address, so placement-sensitive rather than content-sensitive; reproduced by the architect, 2 of 3 runs. **Not caused by RFC-0.39-001** — `upgraded.bin` is byte-identical and no kernel source was touched; that line's only channel is placement. Cause unknown; E-098 is the strongest lead and no causal link is established | RFC-0.39-003 | CLOSED |
| E-098 `revoke_by_pa` skips the user-VA unmap because of a page-table corruption its own comment says was never isolated — *"clobbering the task's text/rodata PTEs"*, the symptom class E-097 shows — calls the stale PTE "harmless because the frame is zeroed before reuse" when zeroing a frame a live task still maps is the damage rather than the safety, and discards the frame free's result (`let _ =`), so a failed free is invisible. Deferred "to v0.3"; 0.38.0 shipped. **All three fixed by RFC-0.39-003**; the stale `R/W/U` mapping that survived is split to **E-099**, by the E-090/E-091 test | RFC-0.39-003 | CLOSED |
| E-099 `sys_dma_alloc` maps a DMA frame into the caller `R/W/U`; `sys_dma_revoke` zeroes it and returns it to the **general** pool while **deliberately skipping the user-VA unmap**, so the caller keeps a live `R/W/U` mapping to a frame the allocator then hands to another task — cross-task read and write, reachable through the documented API by `STORAGED`, `DRIVER_VIRTIO_BLK` and `NEG_TEST`. Zeroing clears it at revoke time and says nothing about a later owner's contents. Split from E-098 at its closure. The v0.8.x reason for skipping the unmap matches E-097's symptom, now fixed, so re-enabling it is the first thing to test | RFC-0.39-004 | CLOSED |
| E-100 the frame allocator's unit tests are `#[cfg(test)]` inside a `no_std` binary that cannot be host-built, so **no gate runs them** — the code that held E-097 for 35 milestones is the code with the weakest automated coverage. They pass when run by hand (5, plus two new) in a scratch harness | RFC-0.40-003 | CLOSED |
| E-101 the attestation record's remaining unqualified placeholders — keyring epochs `1`/`1`/`0`, `snapshot_id "SN000001"` and reason `0`, `health.status`, `rollback.last_advance_source`, `freshness.key_epoch` — read as state nothing computes. Not E-094's shape (none asserts an operation succeeded); the counter pair, which did, is fixed in the fix-forward to RFC-0.40-001. Closed by RFC-0.41-003: the encoder zeroes every flag-and-value pair, and each of the five remaining placeholder claims carries its own availability byte at `SCHEMA_VERSION` 3 -> 4 | RFC-0.41-003 | CLOSED |
| E-102 `auditd` drains the kernel ring once at start-up and then only on a message nothing sends, so the audit trail stops at boot — plus a latent shared-receive-object hazard (twenty images hold slot 0 against object 0, each with SEND; two receive on it, `auditd` and `netd`; nothing sends to it today) and the `TaskSwitch` record volume, the discarded per-drain drop count and a drain that copies at most 64 of 256 pending records. Direction decided 2026-10-30 by the architect on the owner's delegation: a kernel-side wake (`AuditWait`, modelled on `IrqWait`), drain until empty, no endpoint; the earlier periodic-drain recommendation is withdrawn. The receiver figure was corrected 2026-10-31: three images received on slot 0, not two — `configd` (missed) and `netd` (dead code). Closed by RFC-0.41-001 (the drain) and RFC-0.41-002 (the shared object) | 0.41 | CLOSED |
| E-103 `FrameAllocator::reserve_range` is not all-or-nothing in either direction — it leaves the unreached tail free **and** consumes and relabels the reached head on `Err` — and its doc comment describes a same-owner tolerance the code does not implement. Latent: no caller overlaps. An `#[ignore]`d test carries divergence 1 | RFC-0.41-004 | CLOSED |
| E-104 a tier fails intermittently — `M6: block I/O error` then `TEST:M7:FAIL (init did not exit cleanly)` — after E-097's cause was fixed and while its boot invariant did not fire. Not tier-specific: seen in `mmio`, `svc`, `dma`, `capability` and `audit`; the error is `init`'s own, printed beside a `sys_exit(1)` in its M6 `storaged_write` guards, which run every boot. E-097's second shape, whose "not reproduced" inference this supersedes. **Cause established 2026-11-03** from three natural captures: the host does not complete a published write within `do_io`'s **500,000-round** budget, while the device stays healthy (`status=0x07`, `used == prev`, `avail == prev + 1`, `req_status=0xff`). The poll spans **1,004,789** and **1,004,892** traps in two captures where 65 of 73 round-trips in the same boot cost **3 or 6** and a matched passing control never exceeds **271** — so the stall is ~5 orders of magnitude beyond normal and "the bound ran out fast" is excluded. One capture holds two **near-misses that completed**, at 18% and **61%** of the budget: a threshold crossing on host latency, which degrades with accumulated host state, so **failures cluster and suite counts are not a Bernoulli rate**. Two earlier claims in this row were wrong and are withdrawn: the `task.fault` at `sepc 0x400aa` is `svc-fault`'s deliberate test and occurs in passing runs, and the host-load confound called weak **was the cause**. **No guest defect; deliberately not fixed** — the budget cannot express a duration (E-106, ABI, 0.42), the bound is not raised, and the residual behaviour is disclosed as row 19 of `v1-limitations.md` | RFC-0.41-006 | CLOSED |
| E-105 `storaged` discards the first data word of every message as a badge, so `WRITE_BEGIN` reads the LBA's high word only — **every write lands at sector 0** — and `WRITE_CHUNK` copies `[w1, w2, w3, 0]` with a **hard-coded** fourth word, losing 8 bytes of every 32 and zeroing 8 more, while `init` prints `block write ok`. Latent: nothing reads the store back (`READ_CHUNK` is a placeholder). The `store` tier, the only gate over it, is NOT-GATED. **CLOSED 2026-11-10 by RFC-0.42-003.** The defect was a **wire-format disagreement**, not a `storaged` bug: `init` documents and sends `WRITE_BEGIN(lba_lo, lba_hi)` with the low half in its first data word, while `storaged`'s own `recv_call` said it returned `(tag, w0, w1, w2, w3)` and its only caller bound that second value — a data word — to `_badge`. The fix removes the opportunity to misname it rather than renaming it: `storaged` no longer unpacks the receive at all, passing the whole tuple to a shared encode/decode in `fjell_service_api::storaged` that **`init` now also encodes with**, so the two ends cannot drift again. `READ_BEGIN` carried the same one-word-late binding and was fixed with it. `init` also stops discarding the ACK of every `WRITE_BEGIN` and all sixteen `WRITE_CHUNK` calls, which is why nothing had noticed. **Verified three ways:** five host tests **shown red against the old binding** first (`0 passed; 5 failed`, the two consequences exactly), then green in the host-lib tier (768 → 773); the throttled control printing **`lba=0x000000c1`** for `init`'s LBA 193 in 4 of 4 boots, re-run by the architect in 2 of 2; and — beyond what the RFC asked — four sectors of a real disk image compared against what `init` builds, with a **scratch build of the base commit as the failure control**, where sector 0 had taken every write. **On the closing condition:** `v1-limitations.md` row 17 required the binding fixed *and* the `store` tier given something to assert. **The second was met by different means than the row anticipated** — host-lib tests that fail if the binding regresses — and not by the tier, which stays NOT-GATED as a declared non-goal. That substitution is stated here rather than slid past, because the condition was written to prevent a silent regression and it is that protection, not the tier specifically, which now exists. **Scheduled: RFC-0.42-003**, accepted 2026-11-09 — the defect is a wire-format disagreement (`init` sends the LBA in its first data word; `storaged` discards that word as a badge), and `init` compounds it by discarding seventeen of its eighteen replies. All three natural E-104 captures print `lba=0x00000000`, which is this entry showing through | RFC-0.42-003 | CLOSED |
| E-106 Fjell exposes **no notion of time to user space** — no syscall returns a clock or a counter, and the kernel never arms the timer or reads `mtime`, so no service can express a duration. `storaged`'s `do_io` substitutes a count of **500,000 `sys_yield` rounds**. **The misleading name was fixed in 0.41** and is no longer part of what is deferred: the failure report reads `storaged: io incomplete after 500000 poll rounds …`, over **two** console lines because all eight fields behind a prefix naming a count came to 187 characters and the kernel cuts anything past `DBG_LINE` (160) mid-field. **What the budget is worth is now measured, in traps, not derived from a throttle rate:** two natural failures spanned **1,004,789** and **1,004,892** traps — about three times an entire normal boot — where 65 of 73 service round-trips in the same boot cost 3 or 6. *(The earlier "outlasts about a second of wall time" bracket was arithmetic on QEMU's throttle rate and is withdrawn; see E-104.)* **No wall-time figure is quoted, and that is the entry's own point** — nothing in the guest can convert traps to seconds. **CLOSED 2026-11-10 by RFC-0.42-002.** `sys_clock_now_ns` (syscall **113** — `120` stayed retired) returns a monotone nanosecond counter, capability-gated on a new `Clock` kind and `CapRights::CLOCK_READ` at bit 31, **in neither aggregate**, granted by name to `storaged` alone. **Neither refused shape was taken:** not the audit trap counter as ABI, not `sys_yield`'s `a1`. **The design turned on a separation the entry had not drawn:** the kernel's timer machinery — `read_mtime`, `set_mtimecmp`, `schedule_next_tick`, `handle_timer`, a preemption flag — was already written and wholly dormant, because `enable_interrupts()`, the only function setting `STIE`, has **zero callers**. Reading a counter needs no interrupt, so the line exposes the counter and **leaves `STIE` masked**, keeping RFC 037's preemption path dormant rather than changing scheduling on every profile. **One premise of the RFC was wrong and the implementer said so:** the counter was *not* already readable — CLINT's `mtime` page is unmapped in per-task page tables and, under `-bios none`, nothing sets `mcounteren`, so an S-mode `rdtime` would trap as an illegal instruction. They used the `time` CSR with **`mcounteren` bit 1 (TM) only** — `cycle` and `instret` stay closed — which is a boot change the RFC had not named, and smaller than mapping CLINT into every task. **Measured on a real boot:** `elapsed_ns=6928362100` and `7583096000`, with a failure-case control (the right removed → `elapsed_ns=unavailable`, behaviour otherwise identical). *Footnote worth keeping: the "≈3.4 s–10 s" bracket withdrawn on 2026-11-03 as derived-not-measured contained these figures. Withdrawing it was still right — it was unmeasured — and it is measured now.* **What this does not give is blocking on time**, which needs the interrupt plane; limitations row 18 says so | RFC-0.42-002 | CLOSED |
| E-107 two clean builds of `fjell-kernel` produced **different binaries** — `repro-check` reported `build1=18a2785f` / `build2=f856200d`, each build preceded by `cargo clean --release --target`, so not an incremental artefact. **1 failure in 18 runs** on one tree; the other 17 reported 34 artefacts identical. Contradicts `reproducibility.md`'s claim that all release artefacts are bit-for-bit reproducible. One hypothesis tested and **refuted** (a service source edit does not trigger it; probed with a no-op comment, then restored `cmp`-identically). **Cause class established 2026-11-04** from a retained capture: the two outputs are **stable across sessions**, carry **1211 symbols each**, and differ **only** in compiler-internal numbering — jump tables, `.L_MergedGlobals`, `.Lswitch.table`, and LLVM's trailing disambiguation suffixes; strip those and **all 174 source-level symbols are identical**. The architect's own "this host's I/O stalls (E-104) corrupted a read" is **withdrawn**: a corrupted read cannot yield a valid ELF with an identical symbol set. **Not an E-104 symptom** — it is nondeterministic LLVM codegen/LTO ordering. **The rate is per build:** from 2 failures in 48 runs, P(fail) = 2p(1−p) gives **p ≈ 2.1% per build**, so P(zero minority) is 94% at 3 builds, 58% at 25 and 4.0% at 150 — which explains a clean 25-run control without any change in host state and voids both earlier soak sizings, the architect's included. Measured: default+`JOBS=1` gives the majority digest 3 of 3; **`codegen-units = 1` gives a third output, `229decee…`, 3,912 bytes smaller (−1.15%)**. **Confirmed sufficient 2026-11-04:** interleaved 150-build arms gave the unpinned control a minority output **11 times in 150 (7.3%, superseding the 2.1% estimate)** and the pinned arm **one digest in 150** — ~10⁻⁵ by luck; +17% build time, kernel 3,912 B smaller. The two unpinned outputs are **not path-dependent** (20/20 in the main tree matched the worktree's dominant): `18a2785f…` is the **serial** answer and surfaces as the ~7% minority under parallelism. **Second limb:** `repro-check` hashes the built kernel plus the **committed** prebuilt directory, which `xtask build` never rewrites, so `PASS (34 artefacts identical)` is **one real comparison and 33 tautologies** — 8 clean `build-services` runs gave one 33-artefact set, byte-identical to the committed files, so the services look reproducible, but the gate never tested them. **Ruled 2026-11-04: pin `codegen-units` on first principles** — `reproducibility.md` claims bit-for-bit reproducibility and Cargo's default of 16 guarantees none, so **the claim never had grounds**; the 150-build interleaved soak tests sufficiency, not permission, and may yet show the race is in fat-LTO merge order rather than unit count. Stays **OPEN**; pinning moves **20 of 34 artefacts** — the kernel and **19 of 33 prebuilts**, 14 unchanged (the "all 34" figure was the architect's error, stated three times) — and needs a full `test-all`. **Self-review 2026-11-04 widened the remedy:** the claim's stated preconditions omit the Cargo profile, so pinning alone leaves `reproducibility.md` false as written, and an unexplained pin is one deletion from reverting; the knob lands with the precondition stated and a load-bearing comment. Verified since: the pinned kernel is **jobs-independent** (`JOBS=1` and `=32` agree) and the services are reproducible under the knob. A companion gate-coverage claim was filed as **E-108** and **withdrawn the same day** — the gate does compare all 34, and across ~50 runs **only the kernel ever differed**, which is stronger evidence for this entry than anything hand-run. **CLOSED 2026-11-04:** `codegen-units = 1` pinned with a load-bearing comment at the knob, and `reproducibility.md` now names the committed `[profile.release]` as an input and says why. Every prediction held — 19 prebuilts moved, 14 identical, kernel 336,288 B / `229decee…`, baseline `19 19` — with `repro-check` 16 of 16 (implementer) plus 5 of 5 (architect) and a full `test-all` green. No limitations row owed: this closure fixes the defect, and the one thing a reader needs — the profile is an input — is a precondition carried by the claim and the knob | 0.41 | CLOSED |
| E-108 **WITHDRAWN, filed and withdrawn 2026-11-04, both by the architect** — kept so the correction can be found from it. It claimed `repro-check`'s two-build comparison covers one artefact because `cargo xtask build` never rewrites the committed `prebuilt/*.bin`. **It does:** `build_all()` (`qemu.rs:131`) calls `build_services()` first, which rebuilds all 33 service ELFs and rewrites every `.bin`, and `run_build` invokes exactly that command — so **all 34 comparisons are real**. Settled by deliberately corrupting `fjell-auditd.bin` and watching `cargo xtask build` restore it byte-identically. The premise was read out of `DEFAULT_TARGETS` and the dispatch arm and never tested, against the architect's own rule that a text match is a hypothesis. **What is true strengthens E-107:** ~50 two-build runs have been comparing all 33 services all along and **only the kernel ever differed**, which fits the kernel being the only artefact linked with fat LTO across crates | 0.41 | CLOSED |
| E-109 `local-development.md` called **Verus "optional"** and left it out of the Prerequisites table, while **Gate 10 is release-required** — `verus_check` blocks on anything but a real prover PASS, conformance-only included, and `release-rehearsal` exits non-zero without it. The same page's Verus "quick reference" was a verbatim copy of the recipe **retired on 2026-07-30** (`release/0.2026.05.24.ecee80a`, rustup `1.95.0`), so following it installed a prover Gate 10 **rejects on a version mismatch**; and two files restated Fjell's Rust channel as `1.91` against `rust-toolchain.toml`'s **1.98.1**. **It cost real time:** the 0.41.0 cut's machine was provisioned from that table, Verus skipped as optional, and the cut stopped at Gate 10 — the second mid-cut pause for a missing tool. Fixed structurally: the recipe is **cited, not copied**, the table lists `verus` as required to cut a release and points at `TOOLCHAIN.lock` instead of naming a version. Recorded alongside: AUR's `verus-bin` has **overshot the pin** (`0.2026.11.02.8bf68ee` on 2026-11-09), so the package route no longer yields the pinned prover and `verus-check` fails closed, as it should | 0.41 | CLOSED |
| E-110 **a boot can create at most 32 leases, ever.** `MAX_LEASES = 32` and **slots are never recycled** (`lease/mod.rs:48`), so the figure is a whole-boot lifetime budget, not a concurrency limit; `create()` fails closed with `NoMemory` and nothing can recover, because nothing returns a slot. Measured: ids **0–8** already consumed in a normal boot, varying by profile, against task slots up to 21, 35 service images and `MAX_TASKS = 40`. **RFC-0.42-001 refused per-task revocation anchoring on this arithmetic** — ~20–40 slots on top of ~9, against 32 never returned, exhausting *by profile* and so failing intermittently; the architect's scope figure of "32 → 40+" was wrong for the same reason. **Also a false pointer, now made true by this entry:** `lease/mod.rs:54` deferred the question to "the lifetime question the register tracks" and the register did not track it. Remedy deferred: recyclable slots, which the `LeaseId` generation encoding already anticipates — a lifetime design with a revocation-safety question inside it, not to be taken under a milestone that needs it | unscheduled | CLOSED |
| E-111 **seven of eleven `NEG:HARNESS:*` failure markers were invisible to the release gate.** `qemu_run.rs` holds a hard-coded, opt-in forbidden list whose own comment says a marker *"has no effect on this gate until it is added"*; `fjell-neg-test` emits eleven and four were listed, so the gate read a harness failure and passed. Found from an implementer's disclosure that an `audit` boot printed `SETUP_FAILED` while the profile reported PASS. **Worst case was a false safety claim:** `reboot.toml:36` stated `REBOOT_RETURNED` is "a forbidden harness marker" and that "the run fails closed", and it was not on the list. All seven added after checking each at its emitting site; none appears in any retained log, so no tier turns red — which is why it could persist. A per-profile `forbidden_markers` field was refused: prose drifting from a hard-coded list is the hazard, and another field would multiply the places that can drift | 0.42 | CLOSED |
| E-112 **`TOOLCHAIN.lock` pins the SMT solver and nothing checks it.** The lock has a `[z3]` section under a header calling the file a reproducibility pin, and `verus_check.rs:85`'s own comment says it will *"print detected Verus/z3 versions and compare against the pinned TOOLCHAIN.lock release"* — it detects and compares **only the Verus release**, never z3, and does not print it. Found doing 0.42-004's upgrade, which is what exposed it: **z3 moved 4.12.5 → 4.16.0 and no gate noticed.** It matters more than the prover version does, because z3 is what discharges the obligations and a solver change is the likeliest cause of a proof ceasing to verify. It hid no regression this time — all 20 obligations re-verified under 4.16.0 — which was luck, not process: had one failed, the cause would have been ambiguous between two simultaneous changes. Remedy (detect and compare z3, failing closed; fix the comment either way) **deliberately not bundled into the upgrade commit**, since the pin is supposed to move only behind a recorded re-run and the instrument validating it must not land in the same change | RFC-0.43-001 | CLOSED |
| E-113 **every GitHub action but `checkout` targeted the removed Node 20 runtime, and `upload-artifact` was pinned at two majors in one file.** Seven stale pins across four actions — `upload-artifact@v4` at four sites, plus `configure-pages@v5`, `upload-pages-artifact@v4`, `deploy-pages@v4` — where the 0.42 scope note had recorded **one** site and called the item cheap. The sharper half is self-contradiction, not staleness: the three fuzz-job uploads already used `@v7` with the *identical* input shape, so one file pinned one action at two majors with nothing saying which was intended. Evidence is the runner's own `##[warning]Node.js 20 is deprecated … forced to run on Node.js 24` in both jobs, naming a **transitive** instance too — `upload-pages-artifact@v4`'s internal SHA-pinned `upload-artifact@v4`, which `@v5`'s own changelog line (*"Update upload-artifact action to version 7"*) removes with the same bump. **Nothing was broken** — all four were forced onto Node 24 and the jobs passed — but **Node 20's removal date, 2026-09-23, is already past**, so the forcing is the post-removal fallback with no runway left, and v4 under Node 24 also emits `url.parse()`'s deprecation, whose text notes CVEs are not issued for it. **Noticed once before with nowhere to live:** RFC-0.32-001's handoff asked to *"confirm v4 is current rather than assume the mismatch is deliberate"* and nothing closed it, because a handoff is not an instrument. Target majors' release bodies read rather than assumed (no breaking change or required pairing in the Pages trio; `v7` only *adds* an optional `archive` input), and each major tag checked to exist and point at its newest patch. Closed by **absence with a control**: the warning is gone from both jobs, read from the run. **The cause is not fixed — nothing watches action currency:** no `dependabot.yml`, and currency cannot be a subcheck without network, which the release cycle rules out by design; a local *contradiction* subcheck and a criterion-10-shaped currency criterion are proposed to the owner | 0.42 | CLOSED |
| E-114 **four closed errata still read as live in their own entry bodies.** E-091, E-098, E-105 and E-106 carried a filing-time `- **Status:** **ACCEPTED**/**OPEN**` bullet and **no closure anywhere in the body**, while the Summary table, the tracking RFC and the `v1-limitations.md` rows all said CLOSED — so each entry, read alone, asserted a defect the project had fixed. **Three of the four are this milestone's own closures and so the architect's.** The convention was skipped, not missing: of the 12 CLOSED entries with a `Status` bullet, eight already carried `- **Resolution:** ~~**ACCEPTED**~~ → **CLOSED** by **RFC-…**`. **No gate saw it, by design:** `closed-erratum-prose` excludes `rfcs/ERRATA.md` because *"the register is the source of truth and the check consumes it"* — correct for that check, with a consequence its note does not draw, that **the register's internal agreement is checked by nothing** while every other instrument reads only the Summary status. Closing an erratum touches three places and only two have gates behind them. Fixed by adding the `Resolution` bullet to each, with the closing RFC taken from the tracking column rather than memory, leaving the `Status` bullets as the dated record the convention supersedes. Remedy proposed to the owner, not taken here: a subcheck comparing each body's recorded status against its own Summary row | 0.42 | CLOSED |
| E-115 **RUSTSEC-2026-0486 applied to `rustix 1.1.4`** — unsound, *xattr functions mark unwritten bytes as initialized when given a zero-length buffer*, patched `>=1.1.6`. Found by CI on `979dbd4`, green on `cefce90` the day before **with no dependency change in between**: the advisory was published, not introduced, and the database read was **0 days old** (1,453 advisories). `advisory-process.md` §7's mechanism working as written. **Reach, derived not assumed:** `rustix` arrives only via `tempfile` ← `proptest`, reached from three crates that `cargo tree -i` shows are **leaves — nothing depends on them** — so it reaches neither the kernel, the 33 prebuilts, nor either published crate, and is absent from `fuzz/Cargo.lock`. No built artefact moves, so **no repro baseline is re-recorded**, checked rather than assumed. Fixed the day it appeared: `rustix 1.1.4 → 1.1.6`, exactly its patched floor, one package and two lockfile lines, `cargo test -p fjell-proptest` passing (10 + 14). **What it cannot show:** E-053 recorded its red locally before the fix; **D24 does not govern this case** (it reads *"the deliberately-red tree is not pushed"*, and this red came from upstream), but the local transcript is still stronger evidence and is missing — reproducing it needs `cargo install cargo-audit`, which the architect does not do | 0.42 | CLOSED |
| E-116 **the cut needs eight version strings and five more steps than it documents; the gates, not the procedure, are what keep it correct.** `v0-release-cycle.md`'s *"bump the two version strings, **not one**"* section enumerates five places the version lives — two in `Cargo.toml` plus three logo URLs — and names neither `README.md:22` (*"Current version"*), `README.md:9` (the shields.io badge), nor `v1-readiness.md`'s `## Summary at <version>` heading. Nor does it name the largest step of all: the milestone's RFCs move `accepted/` → `done/`, which is **five** tasks (the `git mv`, each RFC's `Status:` to `Implemented (<version>)`, each handoff's governing-RFC link, each handoff's own inherited `Status:`, and both counts plus two tables in `rfcs/README.md`), done as an explicit numbered step since at least 0.35.0 and written nowhere. **This entry overturns its own first draft:** it was filed asserting *"nothing checks `README.md:22`"*, which is **false** — `version-currency` reads `README.md` against the workspace version (*README.md mentions 0.41.0, but the workspace version is 0.42.0* — which is how the badge was found), `readiness-summary` fails on the heading, and `handoff-status` fails a handoff disagreeing with its RFC. All three fired at this cut. *The first reading came from grepping the procedure instead of running the instrument that owns the question, which is this project's own rule broken by the architect twice in one day.* **So the defect is documentation, not enforcement — the sharper finding:** a reader following only the written procedure produces a tree that **four subchecks reject**, and the written cut is what gets handed to an implementer. **The one ungated residue:** a *wholly skipped* move, where every `Status:` still agrees and `doc-counts` counts the folders as they are, so nothing fires. All eight strings bumped, step 7 done in full, and all of it written into the procedure naming which subcheck catches each omission | 0.42 | CLOSED |
| E-117 **`capability-topology` checks nine fewer declarations than exist, and its slot-0 exclusion rests on a fallback RFC-0.41-002 deleted.** The instrument exists so *"a service's own CSpace declaration and the kernel's install must agree"*, and its doc states *"the universe is discovered, not enumerated"* after a planted constant passed against an enumerated list. But discovery is `const SERVICES_DIR = "crates/services"`, so **`crates/drivers/` is outside the scan** and **9 of the 19 `CapHandle(<slot>)` declarations are unchecked** — a constant planted in `crates/drivers/` would pass silently, the same defect on a different axis. **One of the nine is wrong twice:** `virtio-net`'s `CAP_MMIO = CapHandle(0)` gets no slot-0 install (the single `install_raw(0, …)` is fed by a `match` with arms for eighteen images and `_ => None`; `DRIVER_VIRTIO_NET` has no arm) and names the wrong kind anyway (that site installs `Endpoint`; MMIO installs at `31 + region_idx`, so region 3 means slot **34**). `driver-uart` is correct at `CapHandle(32)` for region 1 *and uses it*; virtio-net never uses its own, which is why it has never fired. **The slot-0 exclusion is justified by a false sentence:** it cites a `_ => 0` fallback installing slot 0 *"unconditionally for every `image_id`"*, which RFC-0.41-002 R3 replaced with `_ => None`. The mechanical reason (the install sits in a `match`, not an `if image_id ==` block) still holds; what changed is that a declared slot 0 **can** now be wrong, and two sit there unchecked. **`secure-transportd`'s `CAP_SESSION` is not a defect** — the 0.41 record's *"never installed"* was carried into two scope documents as "false declaration" and is withdrawn: slot 0 is where a runtime cap-broker delivery arrives, and it belongs in `WAIVERS` with that reason once the slot is checked at all. **Corrected hours after filing:** this entry first called `proxy-text`'s slot 2 (`Endpoint` at `object_id: 0`) a send capability that can never deliver. **It is not a send path but an introspection subject** — the install comment says proxy-text *"introspects [it] via `sys_cap_inspect` to obtain its OWN kernel-verified rights"*, it does so at `main.rs:44`, and `sys_cap_inspect` resolves the slot, checks lease and `INSPECT`, and **never dereferences the object**. So **one** of the three "pre-existing false declarations" is real, not three — a phrase carried unexamined from the 0.41 review record through four documents. Filed as one erratum rather than three fixes because all three survived a milestone about instruments, and they survived because the instrument that owns the class cannot see them | RFC-0.43-002 | CLOSED |
| E-118 **`driver-virtio-net` is spawned every boot, exits at its first capability-bearing syscall, and prints four lines of device work it never did.** Three layers. **One:** all six of its `CapHandle` declarations — `CAP_MMIO(0)`, `CAP_DMA_RX(1)`, `CAP_DMA_TX(2)`, `CAP_IRQ(3)`, `CAP_NETD_EP(4)`, `CAP_SMGR_EP(5)` — have **no install**; `DRIVER_VIRTIO_NET` has no `ep_obj` arm and its MMIO install lands at `31 + region 3` = slot **34**, not 0. The header's claim that *"devmgr installs capabilities into these CSpace slots"* is false: devmgr installs nothing and `sys_cap_install` has no dispatch arm. `CAP_SMGR_EP` is wrong twice — the ready endpoint is `SERVICE_READY_SEND_SLOT = 20` (RFC-0.36-001's shape). **Two:** `init` starts the image every boot and `sys_irq_bind(CAP_IRQ)` on slot 3 fails and exits, so the driver has **never worked**; slots 4–5 are unreachable past that point and 1–2 are dead. **Three, found checking the evidence rather than reported:** `sys_mmio_map` is **never called in the crate**, yet a real `audit` boot's console carries *"device descriptor loaded"*, *"legacy mode (no VIRTIO_F_VERSION_1)"*, *"features negotiated"* and *"rx queue initialised"* — four assertions of device work with the registers never mapped. **E-105's class** on the operator's screen. No tier is red because `TEST:V0.4-NET:PASS` is emitted four times by `netd`, which never needed the driver. Layer 3's fix is not a capability and is available immediately; layers 1–2 need a capability grant to a driver, which is `0.43-003`. **Waiving slots 3–5 was proposed and refused:** `WAIVERS` means authority a component does not exercise, these are exercised, and a waiver would have the gate report consistency over an image that cannot start | RFC-0.43-003 | CLOSED |
| E-119 **`verus-setup.md` carried its own copy of the pinned versions, two upgrades stale.** A section headed *"### Pinned version"*, in the document a contributor installs Verus from, naming `release/0.2026.05.24.ecee80a` (two pins behind), `1.95.0 … (separate from Fjell's 1.91)` — the same wrong channel figure `TOOLCHAIN.lock`'s own comment was corrected for, in a second document — and `z3: 4.12.5` against 4.16.0. **This is E-109's defect in a page E-109 never reached:** that erratum's fix was structural, the page ceasing to carry a copy because the figures live in `TOOLCHAIN.md`, and it names `local-development.md`; nobody asked whether a second page had the same copy. **Amendment 1 made it bite harder**, which is why it surfaced there: R8 makes both pins block in every mode, so a contributor installing the version this page named now gets a hard refusal rather than a warning and a run. **No gate's scope reached it** — `toolchain-declarations` checks the Fjell channel, not a prover release, and `version-currency` reads `README.md` against the workspace version. The implementer flagged it as historical and left it, correctly leaving the page to the architect; that judgement was overturned, because a block under that heading is what a reader installs from. Closed by E-109's own remedy applied here: the block is replaced by a pointer to `TOOLCHAIN.lock` and `TOOLCHAIN.md`, naming both errata so the next person reads why there is no copy | 0.43 | CLOSED |
| E-120 **`attestd`'s export replies "done" having sent nothing, and its chunk constant is used nowhere at all.** `fjell_service_api::attestd` declares `EXPORT` (0x316), `EXPORT_CHUNK` (0x317) and `EXPORT_DONE` (0x318) under *"Export attestation record (PlainText projection)"*; the handler is one line, `proto::EXPORT => { reply(proto::EXPORT_DONE); }`. **`EXPORT` has two occurrences tree-wide** — its declaration and that arm, so no caller ever existed — and **`EXPORT_CHUNK` has one: its declaration**, used by nothing, not even the handler that would send the chunks it exists for. **Strictly worse than E-087's `measuredd` instance**, which at least replies one chunk carrying a sequence number. Same defect: a declared export reporting success having transferred nothing, so a caller cannot distinguish *"exported, nothing to send"* from *"not implemented"*. **Found scoping 0.44 by reading E-087 on the merits for the first time** and noticing a second `EXPORT_CHUNK`/`EXPORT_DONE` pair in the shared API — the axis-blindness of **E-117** (one directory searched) and **E-119** (one page of two): a correct finding scoped to the instance that produced it. Two instances of one class now stand in the register and **neither was found by an instrument**; both were found by a person reading a handler. Closing needs E-087's plan applied to both together — the export works as `storaged`'s `WRITE_BEGIN`/`WRITE_CHUNK`/`WRITE_COMMIT` does, or the constants and the arm go the way `AUDIT_QUERY` went in RFC-0.35-002, with the decision recorded. No live result depends on it, because nothing calls it | RFC-0.44-001 | CLOSED |
| E-121 **`attestd`'s whole request surface is unreachable: it receives on an endpoint no image can address.** The *"Local attestation service"* serves `GENERATE`, `VERIFY_LATEST` and `EXPORT`, and `spawn.rs` gives it `Some(3)` to receive on — but **no `install_raw` anywhere has `object_id: 3`**, so nothing can send it any of them. Every endpoint install was enumerated; object 3 appears nowhere as a destination, and **`ATTESTD_EP_OBJECT` does not exist as a named constant** unlike measuredd's, bootctl's, verifyd's, netd's and configd's. **The contrast shows the shape is not inherent:** `measuredd` has a named constant and two holders (`diagnosticsd` and `attestd`, both slot 4). **What is real:** attestd constructs a record at boot and reports its availability flags (`measurement=1`, the rest 0 — E-095); its `GENERATE` arm's *"record generated (v2)"* line has never been printed, because the arm never runs. **No instrument catches it:** `capability-topology` asks *"does this service get what it says it needs?"*, never *"can anyone reach this service?"* — an endpoint with a receiver and no sender satisfies every check. It is **E-068/E-069's declared-but-not-serving shape inverted**, and the same defect **RFC-0.35-002 deleted code for in this very file**, removing `push_attestation` because it *"had no caller anywhere in the tree"* and addressed a peer *"through a capability nobody installs"* — deleted, not stubbed, on the reasoning that bolting a path onto an existing comment retrofits a design to a sentence. Closing needs a decision: one named endpoint constant plus one install for a named caller, or the three tags go as `push_attestation` did, leaving the boot-time record that works. **E-087 and E-120 fold into this**, because an export for an unreachable service cannot be judged alone | RFC-0.44-001 | CLOSED |
| E-122 **the v0.4 network plane is three non-functional images, one published as working, and no test environment has ever presented a NIC.** `driver-virtio-net` is a 44-line stub (E-118); `netd` prints `session table initialised` and exits before its event loop; `secure-transportd` prints `ready` then **`handshake failed`** on every boot **because its release-build handshake returns `Err(HandshakeFailed)` unconditionally** (*"for now fails closed"*, deferring to RFC-v0.7.3-001 — which is itself marked **`Implemented (v0.7.2)`**), not because of the undelivered session capability, which this entry first said and which was corrected 2026-11-15; the plan's step 1 also reads a **`sys_net_recv` that exists nowhere** — and is published in `services.md` as an *"Authenticated control-plane channel"* **without** being listed among the stubs, the same overclaim `driver-virtio-net`'s row carried until RFC-0.43-003, in the row directly below it. **The foundation is the finding:** the harness's QEMU argv carries only `-device virtio-blk-device`, **no `-netdev` and no `virtio-net-device`**, and every profile's `extra_args` is `[]`. So **E-118's fiction was doubly fictional** — even had the driver mapped MMIO, nothing was at the virtio-mmio range — `netd`'s early exit and the failed handshake are consistent rather than independent defects, and `src/core/`'s 1,293 lines have **never executed against a device**. **No instrument reaches it:** nothing compares a `services.md` capability row against what its image does, nothing checks that a declared driver has a device, and the plane appears in no limitations row and no readiness row, so the project has never published that it has no working network. The owner has ruled the plane **in view**; closing needs a NIC in the test environment **first**, then who drives it (storage answers this the other way — `storaged` drives its device and `driver-virtio-blk` is a stub), then E-118's authority list, then `netd`'s loop and the `SxtSession` delivery E-121 records as not live. The documentation half is corrected here | unscheduled | ACCEPTED |
| E-123 **RFC 056 is marked `Implemented`, the kernel rejects the primitive it specifies, and the broker that would call it cites a requirement that does not exist.** RFC 056 specifies `sys_cap_install` as a new kernel primitive held by cap-broker alone; **`CapInstall` has no dispatch arm** (`syscall-surface`: 36 declared / 32 dispatched / 4 undispatched — `CapInstall`, `DmaShare`, `MmioUnmap`, `TaskKill`), so the primitive in the RFC's title has never executed and every call fails closed with `UnknownSyscall`. Beside it, `cap-broker/src/main.rs:587-588` cites **`BROKER-004`, a requirement defined nowhere in the live tree**, and "implements" it with a discarded `let _lease_id: u16 = 0` — **E-027's class** with no document to correct — while `main.rs:594-599`'s `_ => CapKind::Endpoint` would grant an Endpoint for any unrecognised `ResourceClass`, `SxtSession = 9` included, **fail-open**, unreachable only because the install is rejected. **E-011** and **E-118** record the missing dispatch arm; **neither records the RFC's `Implemented` status, `BROKER-004`, or the fallback**. **The structural half:** `rfc-status-folder` compares status against **folder**, its documented job, so RFC 056 passes correctly across 229 RFCs — **nothing compares an RFC's claim to implement against whether its mechanism runs**. The consumer is named and waived at every rehearsal (`SECURE_TRANSPORTD` slot 0, *"not live yet"*), which is the evidence; **it is not the reason `secure-transportd` fails its handshake** — that is an unconditional `Err` in the release stub, a claim corrected here 2026-11-15 — so this closes by **implementing, not deleting** on the waiver's evidence alone, which is E-121's lesson | 0.45 | CLOSED |
| E-066 a fleet roster's digest was built in a 512-byte buffer by a writer that truncates silently, so it covered only the first eight of up to 64 members: rosters differing only in the ninth had the same digest | 0.33 | CLOSED |
E-018 was filed during RFC-0.25-001 (ACCEPTED, after the 0.24.0 cut) and
closed by RFC-0.26-001; E-019 was filed during RFC-0.26-001 itself, as the
newly-surfaced collateral its own investigation document names. At the
0.24.0 cut (2026-08-03): **0 OPEN, 9 CLOSED, 8
ACCEPTED.** E-014,
E-015 and E-016 were filed together as the instrument audit's
disposition — grouped by root cause rather than one per finding, so the register
records four families instead of thirty-three individually-true rows. Each names
its member findings explicitly; `docs/src/assurance/instrument-audit.md` remains
the authoritative row-level record and
`docs/src/assurance/instrument-audit-closeout.md` the disposition. All three are
**ACCEPTED, not OPEN**, on the same grounds as E-004/E-011/E-012/E-013:
scheduled deferral to a named future line is a deliberate decision, not live
unresolved drift. Seven of the audit's findings were repaired in RFC-0.24-002
and are therefore not filed here; one more (Gate 4's ABI identity collapse) is
in flight under RFC-0.24-003 and blocks the 0.24 cut, so it is not filed either.

**E-017 was filed at the cut itself**, and is the one that qualifies the rest:
RFC-0.24-001 requires every instrument claimed `sound` to carry a committed
demonstration of it failing, and two rows were found violating that — one on
each side of the review boundary. Both were repaired, but the re-derivation of
the remaining `sound` rows is incomplete, and the first one re-derived (Gate 4)
fell immediately. It is why RFC-0.24-001 ships `Implemented-with-Errata` and
why the audit's 22 `sound` verdicts are recorded as provisional.

At v0.23 update: 0 OPEN, 9 CLOSED, 4 ACCEPTED. The ACCEPTED items
(hardware boot, `cap_install` rights validation) are reflected in the v1.0
scope statement / RFC-v0.21.3-001; both are disclosed limitations, not
silent drift. E-012 is a v1.0-checklist-specific finding recorded per
RFC-v0.22-001 §Scope item 5. **Classified ACCEPTED, not OPEN** (architect,
2026-07-31): this register defines OPEN as live, unresolved drift and ACCEPTED
as a documented, deliberate limitation. Not investigating E-012 was a deliberate
owner decision (2026-07-30, cutting the v1.0 checklist audit from v0.22 scope
because v1.0 is not in view), which is ACCEPTED semantics — the same grounds on
which E-004 is ACCEPTED. To be revisited when v1.0 preparation actually begins.
E-013 is recorded per RFC-v0.23-002, found while authoring that RFC's required
unit tests. **Classified ACCEPTED, not OPEN** (architect, 2026-08-01): deferring
the fix to a dedicated RFC after the `0.23.0` cut is a deliberate decision, not
live unresolved drift — the same distinction applied to E-004/E-011/E-012.
| E-125 **`mmio-audit`'s site count was never a property of this project** — it reported `total MMIO sites` as a repository figure, and release records carried it as one (`448` at 0.44.0, `449` during 0.45). Measured three ways at the 0.45.0 cut: **490** with a scratch clone present, **449** with it moved out, **41** in a pristine clone — `490 − 449 = 41`, one pristine copy's worth, so the project has **41** sites and the recorded figure was ~408 sites of scratch checkouts under `.git-exclude/`. **The verdict was never affected** (`missing annotation: 0` throughout, because those copies are annotated); the **count** was a function of the developer's machine. Cause: a walk skipping three literal names, none of them `.git-exclude`. **E-025 recorded this defect in two sibling tools, named the family in its own words, fixed the two it had enumerated and CLOSED — `mmio-audit` was a fourth, never enumerated, and survived ~17 milestones inside a release gate.** Fixed at `06398b7` by deriving scope from `git ls-files`, verified both directions; **stays ACCEPTED because the family is still ungated** — closing on the instance is the error this entry records against E-025. The historical figures cannot be corrected in place, and this entry is what makes them findable | 0.46 | CLOSED |
| E-126 **the 0.46 line recorded a missing capability funnel; it has existed since v0.2.0 and the real defect is that it is not sole** — four documents (`releases/0.46.0.md:278`, `CHANGELOG.md:70`, `RFC-0.46-002:174`, its handoff `:45`), all written by the architect, record `DELEGATE_ONLY`'s prerequisite as *"one funnel for capability checks and there is none"*. `fjell-cap/src/enforcement.rs:56` has defined `require_cap` since v0.2.0 (RFC 031/032), and its module doc calls it *"the sole production authority-checking path"*. The parenthetical counted the funnel's **call sites** and reported them as its absence. The real defect is worse and the opposite shape: **three authority paths and three check orders** — `require_cap` (11 wrapper call sites plus 5 direct in `trap/syscall.rs`, 1 in `cap/syscall.rs` — 17 callers; this entry first said 12, corrected at stage-1 review), `check_right` (4 IPC callers, no kind or scope check), four inline copies in `cap_copy`/`mint`/`revoke`/`inspect` that check **lease before rights**, contradicting the order RFC 031 §2.6 calls normative, and `sys_cap_delete` which checks nothing. One input — lacking the right *and* lease revoked — yields `PermissionDenied` on one path and `LeaseRevoked` on another. Found while verifying the prerequisite before scoping 0.47. **Not correctable in place**: two of the four are released records | 0.47 | CLOSED |
| E-127 **`sys_lease_revoke` asked whether a caller held a revoke capability and never whose lease it was revoking** — all four `LeaseAdmin` grants carried `ObjectScope::Any`, so the only bound on revoking a stranger's lease was `revoke_authorised`, a predicate inside the broker: a confused deputy whose limit lived in the deputy. A denial rather than a disclosure, so not an escalation, but unbounded on availability. Filed already fixed: the owner's `CAP_REVOKE` filing was named by RFC-0.46-003 and never made, so a defect fixed in 0.46 had no register entry. Fixed by owner check + `LEASE_REVOKE_ANY` (in no aggregate, one holder, counted by `capability-topology`) + audit `0x0606` | RFC-0.46-003 | CLOSED |
| E-128 **the lifecycle policy's five kept rules landed, and a rewrite two months later deleted them** - RFC-0.25-002's D1 kept `Accepted`, `Implemented-with-Errata`, `Closed`, the drift/errata rule and the required-sections list; `be8cf6f` landed all five and its message records them *verified independently by name*. **`4d8044a` (2026-10-21), message "RFC 000 life cycle policy: revised" with no body, deleted every one** (drift rule 1->0, `Implemented-with-Errata` 13->0, `Closed` 7->0, the `Accepted` row, the required-sections list; `NNN-slug` 2->16), reinstating the general-purpose shape RFC-0.25-002 had analysed and rejected. No erratum; it stood two months. The rule *"An RFC may not be marked Implemented if its normative text makes a claim the merged code does not satisfy"* now exists in two tracked files, **both records of a decision to write it down** - so every disposition in this register applies a rule citable from no normative document. **RFC-0.25-002 keeps `Implemented`** (its text was satisfied when it shipped); **`RFC-v0.12-002` re-marked `Implemented-with-Errata`** per E-004, a live instance that predates the deletion. The instruments invert the dependency: the vocabulary is legal because a Rust constant says so | RFC-0.47-002 | CLOSED |
| E-129 **`sys_ipc_recv`/`sys_ipc_try_recv` never check a capability's kind** — a `LeaseAdmin`, `TaskCreate`, `TaskControl` or `Reboot` capability (all `ALL_NON_META`, all `object_id: 0`, so all carry `RECV`) polls endpoint 0 (`WouldBlock` on a real boot, four of four; a fifth unclaimed). `object-zero` reads `Endpoint` installs only, so the gate for *"no task can receive on endpoint 0"* is green while four other kinds can. Not a leak today (nothing sends to endpoint 0); the invariant held by accident, not by the kernel | RFC-0.47-001 | CLOSED |
| E-130 **the cycle orders the pre-publish landing-page re-read after the tag, so any correction it finds puts the publish ahead of the tag** — `cargo publish` packages the working tree, not the tag, and the mandated re-read of `crates/fjell-os/README.md` is ordered with the logo-URL checks *after* tagging. Only the logo checks need the tag to exist. At 0.47.0 the page claimed *"7 accepted limitations and 0 open"* where the register carried 6 (E-012 closed in that milestone); corrected at `da7061f` while the tag names `0fcf537`. **Second occurrence** — 0.45.0 argued the same divergence as a one-off bound instead of a step-order defect. Remedy is a reorder, not a new check: re-read before the tag, keep the logo checks after. The stale figure is itself a hand-maintained count on the page whose tier count 0.47 item C had just made derived and gated, so a gate for it belongs with the reorder | 0.48 | CLOSED |
| E-131 **`unsafe-audit` cannot see 49 of the tree's `unsafe` declarations, so "291 sites, 0 missing" is a count of what its scanner matches** — it classifies by substring (`unsafe {`, `unsafe fn `, `unsafe impl `, `unsafe trait `), and **41 `#[unsafe(no_mangle)]`, 1 `#[unsafe(naked)]`, 6 `unsafe extern "C" fn` and 1 `unsafe impl<T>` match none of them — 49 in all**. The one `unsafe impl` is `crates/fjell-kernel/src/main.rs:319`, `unsafe impl<T> Sync for KS<T> {}` — **eight of the nine `unsafe impl` declarations match and this one does not, because `impl<` has no space** — and `KS<T>` is the kernel-state wrapper every `get_kernel_state()` call goes through, so a `Sync` soundness claim about the most widely shared static in the system is invisible to the audit, with a SAFETY comment above it attached to no recorded site. The instrument reports `0 missing` rather than that its population is partial, and a release gate consumes that as coverage: the E-014 family, in the instrument behind this project's central safety claim. Found by the implementer; the mechanism was identified at the architect's stage-1 review, where the architect also "corrected" 49 to 48 by grepping the attribute already known instead of the attribute shape, and the implementer restored it at stage 2 — a narrow search producing a wrong number inside an entry about narrow matching. **Closing it raises the reported count**, which the record must explain, because the scanner's eyes open and the kernel does not change | 0.48 | CLOSED |
| E-132 **`sys_lease_inspect` returned the lease id as the epoch, so half of two revocation claims could not fail** — it wrote the epoch into `a0`, the **status** register, and never wrote `a1`, which still held the lease id the caller passed in; every wrapper reads status from `a0` and the value from `a1`, so `lease_inspect(id)` returned `id` for every lease, always. `NEG:CAP:REVOKE_NOT_OWNER_REFUSED` (RFC-0.46-003) and the broker's `REVOKE_FOREIGN_LEASE_REFUSED` compare an epoch before and after a refused foreign revocation: **that half compared `id` with `id`**. The refusal half was always real, which is why 0.46-003's mutation table showed the pairs red and the defect survived its own review — a vacuous half, not a vacuous test. **`abi-snapshot` cannot see it** (it hashes declarations, not which register a path writes), the second milestone where that limit has mattered. Found when a new check read `before=27 after=27` against a kernel line printing `revoke -> Ok(2)` and the implementer chased the disagreement. Fixed in 0.48: status `a0`, epoch `a1`, pinned by `INSPECT_REPORTS_EPOCH` and shown red by mutation M9 | 0.48 | CLOSED |
| E-133 **the release cycle's CI dispatch deploys Pages a second time for the same commit, cannot succeed at it, and the 0.46.0 record called that transient** — `ci-pages` ran on every `main` event but `pull_request`, so criterion 9's dispatch of the release commit re-deployed a tree the push run had already deployed. Both runs upload an artifact named `github-pages`; in the queued run `deploy-pages` reports **`Found 0 artifact(s)`** for an artifact its own run finalised seconds earlier. **Two consecutive identical failures at the 0.48.0 cut (45635983360, 45639520772) disprove "transient"**, while the push run on the same commit succeeded; at 0.46.0 one lucky re-dispatch was generalised into a mechanism, which is a single success read as a cause — in a release record, about a release gate. `ci.yml`'s concurrency note had said since 0.32.0 that both deploys serve the same commit and the second is redundant; that it could not succeed was not known. **Not correctable in place**: `releases/0.46.0.md` is a released record. `ci-pages` was removed from `workflow_dispatch` in 0.48, which is right on its own merits but **did not fix the failure**: within the hour the **push** run for the tag target failed identically with no competing deploy (run 45707204884, artifact 15066176363 finalised, then `Found 0 artifact(s)`). **Three explanations, two refuted by the next run** — a transient store race, then the queued-deploy theory. What is established: upload succeeds, deploy cannot see its own run's artifact, in both event types, intermittently; the remedy is a job re-run, which the action's own text prescribes. **No mechanism is claimed.** CLOSED as a record of two misdiagnoses and one unrelated fix, with the residue named in v1-limitations | 0.48 | CLOSED |
| E-134 **`fjell-kernel` carries twenty-seven `#[test]` functions that cannot compile, so the crate the kernel lives in has no unit tests at all** — `cargo test -p fjell-kernel` fails to build with 19 errors (`E0152`, `E0433`): a `no_std` kernel binary cannot link a host test harness, so the 27 functions in `mm/user_ptr.rs` (9), `trap/dispatch.rs` (8), `lease/mod.rs` (7) and `task/scheduler.rs` (3) are **never compiled** — not skipped, not ignored, not reported, and counted by nothing. **The E-014 class, with the instance that proves its cost:** 0.49's `ReadyQueue::remove` left the `non_empty_mask` bit set on an emptied bucket and **hung the machine**, and it was found by a QEMU boot, in a file carrying three dead `#[test]`s. **Nothing published is false** — no document claims the kernel has unit tests and the published host-test counts genuinely exclude it — so this is not drift but a source tree that misleads by code. ACCEPTED as a v1.0 limitation (row 29) with the bound stated: kernel behaviour is covered by a boot tier or by nothing. Closing it needs a host-testable library target or the tests' deletion; leaving them is the only option that keeps misleading a reader **CLOSED in 0.50 by RFC-0.50-001**, by a third route this entry did not name: the 27 tests' subjects were extracted to `fjell-user-ptr`, `fjell-lease` and `fjell-task`, 26 of 27 bodies byte-identical and the 27th differing only in a `use` path. `cargo test -p fjell-kernel` exits 0 with nothing to run, which is honest only because `dead-tests` makes zero provably correct — so **that command is no longer the evidence**; the absence of `#[test]` and the guard are. `Scheduler` was still untested at 0.50 and was extracted at 0.51. **This row's status bullet was four days late (E-142)** | RFC-0.50-001 | CLOSED |
| E-135 **a newly gated QEMU profile can never record its own marker artefacts, so two of the twenty-seven gated categories have none, `fleet-demo` has never had any, and nothing notices** — `.gitignore` and `qemu_run.rs::write_summary` both say the three per-profile summary files are tracked for every profile `test-all` gates; they are tracked for **25 of the 27 categories** *(corrected 2026-11-27 from "24 of 27")*. `fleet-demo` has never had them in any commit; `task-lifecycle` and `mmio-unmap` (added at 0.49 stage 2) have none. **It cannot fix itself:** `write_summary` writes them only when `expected-markers.txt` was already on disk, a deliberate E-040 fix to stop *ungated* milestones leaking files — so a newly gated profile is absent, therefore not written, therefore never committed, therefore absent. The markers themselves are still checked (the profile TOML is the authority and `test-all` gates all 27), so no tier is unguarded and no pass figure is inflated; what is missing is the recorded rendering an `rfc-evidence` `marker:` citation resolves against, which is how this was found — RFC-0.49-001's primary profile cannot be cited by marker in its own Evidence line. **Nothing compares the gated set against the recorded set**, a one-line check that would have failed on `fleet-demo` for many releases. ACCEPTED as a v1.0 limitation (row 30), deliberately **not** hand-seeded at the cut: that would make the register consistent while hiding the defect **CLOSED in 0.50 by RFC-0.50-004 §A**: `write_summary` keys on a profile being release-gated (or already having a record, which keeps `store`'s refreshed), `qemu-records` compares THREE sets (the two-set comparison this entry proposed would still have missed `fleet-demo`), and the two missing records were written by the mechanism. Residue: `fleet-demo` is reachable by no writer and is waived by name, a waiver that goes stale and fails. Its markers had been declared in three places and compared by nothing; one reader now. Two of this entry's own figures were the architect's and are corrected in place with dates | RFC-0.50-004 | CLOSED |
| E-136 **`releases/0.48.0.md` claims `git diff 0.48.0 HEAD` is empty, in one of the sixty-nine lines that made it non-empty** — the sentence is offered as proof that E-130's reorder worked, and it was added by `b2c17b7`, the follow-up commit that appended the tag-and-publish section; `git diff 0.48.0 b2c17b7` reports 69 insertions and 1 deletion in that very file. **Self-referentially false**, and false when written. What it was reaching for is true and is what the reorder bought: no source, gate input, instrument output or build artefact differs between the tag and the commit after it — only the record's own tag-and-publish section, which cannot exist before the tag it describes. **Not correctable in place**: a released record, under the same rule as E-126 and E-133. The architect's error, in a document the architect alone writes, and the second release record of mine to carry a false claim about itself; both were found by reading the record against the tree, since no gate checks a record's claims about a tag — `consistency-check` is a pure function of the tree and a tag is a ref. CLOSED as a record, with 0.49.0's record stating the property in the form that is true | 0.49 | CLOSED |
| E-137 **`releases/0.49.0.md` records exit criterion 9 with one CI run where the criterion requires two** — the section names push `45843432462`, says *"not a dispatch"*, reports `miri` and `fuzz-run` as *"skipped by design"*, and names **no dispatch run**; the exit-criteria entry only says *"see Tag and publish"*. Those two jobs are skipped on push and read only in the dispatched run, so they were **not read for the release commit** — or were read and left out, which the tree cannot distinguish and which does not change the finding. The three cuts before it each name both runs (0.48.0's row: *"`miri` and all six `fuzz-run` targets are in that 52"*). **The E-043 family**: the dispatch step exists because 0.31.0 shipped while every scheduled fuzz run had failed for three months. The architect's, who ran the cut and wrote the record — the third of mine wrong about its own subject. Not correctable in place. **Remedy in the live documents**: the cycle document now classifies jobs *correctness-gating* vs *publishing* (`ci-pages` alone) and says which run each is read from, and `release-records` judges the criterion-9 **section** for a push **and** a dispatch id above a derived `0.32.0` floor — section-scoped and label-based because a document-scoped count **passes this very record** (three long numbers, two of them a `release`-workflow run and a Pages artifact id; the architect specified the weaker form first and tested it). 0.49.0 is exempt by name and the exemption goes stale | 0.50 | CLOSED |
| E-138 **a negative-test fixture fills the 64-entry device-mapping table on every boot and can make two production services fail, in a release-gated tier** — `neg-test`'s `test_mmio_unmap` pins the table's bound by reaching it (`while n < 96 { sys_mmio_map }` until `NoMemory`, then unmapping all) with **no `sys_yield` in the loop**. That is not confined to the fixture: `trap_dispatch` calls `schedule_next` **unconditionally after every trap**, `UserEcall` included, and `handle_timer` requests a yield — so the scheduler is consulted between every pair of maps, and a task picked inside the window meets 64 of 64. **The exposures are asymmetric**: `driver-virtio-net` degrades honestly (measured once under a print-only patch: *"read 5 of 8 transports, last error code -30"*, `NoMemory`), while **`storaged` exits** (`no blk`, `sys_exit(1)`), taking `TEST:M8:PASS` with it — so a gated tier can fail for a reason that is not the code under test. 0.50's descending scan narrowed the window from eight syscalls to one, by accident. **Not fixed here**: bounding the fill would destroy its purpose (reaching the bound *is* the assertion); the remedy is `init`'s sequencing. The architect's by approval at 0.49 stage 2 — the capacity question was asked of the table and never of the machine. Found by measuring a baseline boot and reported, not banked **CLOSED in 0.51 by RFC-0.51-002** — by a **per-owner quota of 16 of 64** counted on the whole `TaskId` and checked before `Full`, following the lease table's rule R-Q that closed E-110, **not** by moving the fixture (which the owner's design bar rejected as a workaround kept in the architecture). The two limits are now two values, `MmioQuotaExceeded (−45)` retryable beside `MmioTableFull (−46)` — the split `error.rs` had documented twice and this table was the only one of the three without. Shown **by construction**: a host test refuses a holder at its share while entries remain, and in the `mmio` profile a peer driver completes its scan while `neg-test` holds its full share | RFC-0.51-002 | CLOSED |
| E-139 **exit criterion 3 was not performed at the 0.50.0 cut, so the first tag named a tree that could not pass CI** — the procedure lists it as **criterion 3, `cargo fmt --all --check` exit 0**, among the twelve required before the tag. It was red from `3b2248a` on (**93 diffs, 19 files**) and survived three review stages, a pre-cut pass, a 38-tier `test-all`, a 12-gate `release-rehearsal` and 34 subchecks, because **none of them runs it**: `release-rehearsal` has no `fmt` step and criterion 3 is a criterion, not a gate. The first tag's CI concluded `failure`, `release-preflight` **precondition 7 refused**, `create the Release` was **skipped**, and nothing was published — the mechanism working. **The architect's commit message `72c2c9d` then claimed no exit criterion covers `fmt`, which is false — it is criterion 3** — the fourth absence this milestone asserted from a search that did not cover the place the thing was, and a commit message is not rewritten. The reformat changed **no compiled output** (33 artefacts bit-identical, no prebuilt moved), so the tier results stood. CLOSED: the tree is clean, the tag moved on the owner's authorization, and the exit-criteria table now says per row what `release-rehearsal` does and does not cover. **Folding criterion 3 into the runner is 0.51's** | 0.50 | CLOSED |
| E-140 **the release record's exit-criteria table was dropped from two records, and one of them hid an unmet criterion** — the cycle's *Required artifacts* says a record carries *"the exit-criteria table above, with real command output for each row"*. Measured: **11 rows for 0.40.0–0.42.0, 12 for 0.43.0–0.48.0 (six consecutive), and 0 for 0.49.0 and 0.50.0** — prose naming three criteria. Both empty ones are the architect's. **`releases/0.50.0.md` says "All twelve are met" and evidences three, and one of the nine unshown was not met** (E-139, `cargo fmt --all --check` unrun, the first tag refused by CI). A table demanding real output for row 3 could not have left it unrun: **the format that would have prevented E-139 had been abandoned two cuts earlier.** The owner's second bar, inside the instrument built to satisfy the first, whose own justification is that a tag without a record is a claim without evidence. Not correctable in place and **not back-fillable** — reconstructed figures are not real command output. The fourth release record of mine wrong about its own subject. CLOSED: the format is restored and `release-records` judges it against the cycle document's own criteria list, red first on exactly those two records | 0.51 | CLOSED |
| E-141 **the generation bump 0.49 put on a destroyed task's CSpace made a reused slot unusable, and the property justifying it was one nothing could exercise** — a `CapHandle` packs the generation above the slot index and every image addresses its capabilities by the **raw slot number**, a generation-0 handle; after a destroy the next occupant's grants land at a non-zero generation, so **every call a task made through its own handle was refused `GenerationMismatch (−42)`**. A task spawned into a reused slot could use **none** of its capabilities, and since a restart reuses the destroyed slot, **no restart could ever have worked**; the symptom was intermittent because it depended on whether a destroy had happened first. **The protection D4 cited is unexercisable**: a handle is meaningful only in its own task's CSpace, the only holder is the dead predecessor, and the per-index structures are purged by `destroy` — while **within** an incarnation the bump stays live and is kept. Fixed by `CSpace::begin_incarnation()`, shown both ways by a host test and by a boot made deterministic (`neg-test` destroys one `svc-timeout` first; red every time with the call removed). **The architect's**: I wrote D4 and D5 and reviewed four stages, and the intermittent red sat in the tree across two cuts unchased | RFC-0.51-001 | CLOSED |
| E-142 **a released record said an erratum was closed while the register and Gate 9's list still described the defect as live** — `releases/0.50.0.md:130` heads a section *"(closes E-134)"*, and for **four days** the register's E-134 entry read `ACCEPTED` with no `Resolution:` bullet while **`v1-limitations.md` row 29, Gate 9's "single authoritative list", was false in every clause**: the command it says does not build exits **0**, the 27 uncompiled tests are **0**, and its host-test counts were two milestones stale. **No instrument looks:** `errata-limitations` only requires an ACCEPTED entry to *have* a row, never that the row is true; `closed-erratum-prose` checks the opposite direction; and nothing compares a record's `closes E-nnn` with the register. **The E-114 family one layer out** — that entry recorded the register's internal agreement being checked by nothing. **The architect's:** at the 0.50.0 cut I closed E-135, filed E-137 and E-138 and rewrote row 30, and did not close the erratum that milestone's first line was about, in a record I wrote both sides of. The fifth record of mine wrong about its own subject. CLOSED: E-134 closed properly and row 29 rewritten; **the check is 0.52's** | 0.51 | CLOSED |
| E-143 **RUSTSEC-2026-0620 against `curve25519-dalek 4.1.3`, found by the gate at the 0.51.0 cut and patched rather than accepted** — *"Scalar Multiplication Arithmetic Bug in AVX-512 Backend"*, published **2026-11-29**, one day before the cut; the 0.50.0 run three days earlier was green. **Reach read before severity:** every AVX-512 path in 4.1.3 is `cfg(all(curve25519_dalek_backend = "simd", nightly))` and `build.rs` sets that cfg only when the rustc **channel** is Nightly, which a pinned stable 1.100.0 is not and which `RUSTC_BOOTSTRAP=1` does not change — **so the affected code is compiled in no build this project makes**; `ed25519-dalek` is optional behind `fjell-sig-ed25519`'s `sign` feature, **no image declares it**, and the published crates have no third-party dependencies. The cycle's accepted-risk path was available and **not taken**: `ed25519-dalek "2"` → `"3"` resolves curve25519-dalek **5.1.0**, the crate compiles unchanged, 6 host tiers pass, **0 prebuilts moved** (33 artefacts identical), the script passes locally against the same database commit, and the signing path was **run** — `verify-bundle-sig: PASS` with both controls red. The first tag was refused by precondition 7 and moved on the owner's authorization; nothing was published from it. **Criterion 11 did what it was written for.** CLOSED; no limitations row is owed, because that accompanies an ACCEPTED finding | 0.51 | CLOSED |
| E-144 **the Release workflow waits 30 minutes for a CI run that now takes 77, so every cut's first verify run fails** — run 46346475827 refused with *"precondition 7: CI on the tagged commit did not finish in the allowed wait … after 30 minute(s)"*, and both CI runs on that commit then succeeded. **A timeout, not a verdict.** Stated as a trend and not as contention, because a single observation is what E-133 records the cost of misreading: push-run wall time was **6 min at 0.49.0, 13 and 30 at 0.50.0, and 77 at 0.51.0** (its dispatch run 119) — **the bound was at its limit a cut ago and is now exceeded 2.5×**. It costs nothing published (the refusal writes nothing, precondition 6 refuses to duplicate) and the prescribed re-run worked, Release published 05:23:36Z; what changed is that **a documented recovery for an exceptional case is now a manual step at every cut**. Not fixed here because the bound lives in the workflow, which a tag push reads from the tag's own tree, so changing it needs a **third** tag move. ACCEPTED, row 32, tracked 0.52. **Remedy:** raise the bound from measured runs, or better, **trigger the verify job on CI completion instead of polling** — the shape that cannot go stale again | 0.52 | CLOSED |
| E-145 **the first-contact page's three derived-elsewhere figures were stale, two since the milestone that fixed the instrument producing them** — `README.md` stated 286 audited `unsafe` boundaries twice against 362, 32 MMIO sites against 43, and 20 in-scope threats against 23; E-131's and E-125's fixes each corrected a number and left the landing page stating the pre-correction one, in a sentence that hands the reader the command disproving it. Of the page's six maintained figures the two a gate already derived were both right and three of the four ungated ones were wrong | 0.52 | CLOSED |
| E-146 **the landing page's `unsafe` and MMIO figures stay ungated, because the tools that own them are bin-only and a second parser here would be the defect** — `fjell-unsafe-audit` and `fjell-mmio-audit` have no `[lib]`, so `landing-page` cannot ask them; the remedy is to give them one rather than re-implement their scans. The gate reports the gap on every run | 0.52 | CLOSED |
| E-147 **`cargo xtask --help` named 19 of its 39 subcommands, and the missing twenty included the one the README's own Quick Start tells a reader to run** — `fleet-demo` ran fine and the tool denied having it, so a newcomer who followed the documentation had to disbelieve either the docs or the tool. Nothing listed was fake, so the help under-reported rather than lied. E-025's family and 0.50's theme on the operator-facing surface; found by walking the install path, which no gate does. Fixed, and the new `xtask-help` subcheck holds help equal to dispatch both ways | 0.52 | CLOSED |
| E-148 **three documents described a per-record checksum, a read path and mirror redundancy for the state store; none of the three existed** — ADR-0007 said CRC32 was *"computed on write"* while `RecordHeader::new` wrote `crc32: 0` and `is_valid()` compared only the magic; it said recovery chose the higher-generation mirror while **no read path existed anywhere**; it said both mirrors were written identically while `init` has **never** written mirror B; and the inventory claimed partial-tail and prefix recovery, neither of which existed. The crate's own doc comment said the checksum was zero, so specification and implementation disagreed in prose side by side for eight milestones. 0.50's theme in a format specification, and the first instance an auditor would have read as a safety property | 0.53 | CLOSED |
| E-149 **the boot formats the state store on every boot without reading it, so recovery protects the module and not the system** — 0.53 made *"never destroy what you cannot parse"* unexpressible in `recovery.rs` (no write method; formatting permitted only when both mirrors are entirely zero), but `init` writes superblock A and the first log sector unconditionally, every boot, without reading them, so a damaged store is overwritten before anything looks at it. Mirror B is never written at all. The remedy is named: read first, format only on the verdict's own `may_format()`, print the report either way, write both mirrors. **CLOSED 2026-12-04, at the round-5 review:** the boot reads both mirrors and the log through the policy before it writes anything of the store's, prints the report and the verdict either way, formats only on a permit the verdict itself issues, and writes both mirrors — measured at three release-gated boots over disks the runner damaged before power-on, one kept as `DEGRADED`, one recovered, one refused without a write | RFC-0.54-001 | CLOSED |
| E-150 **the boot writes a test pattern to the log's first sector, and fixing E-149 alone turns that into an unbootable store** — `init` writes a 512-byte ramp to LBA 193 to prove the block path works; LBA 193 is `LBA_LOG_START`, spelled as a literal rather than the constant, and the log's first record is written there three statements later. Today the ramp is overwritten in the same boot and an interrupted boot is erased by the next unconditional format — one defect hiding behind another. Once E-149's remedy makes `init` read first, that interrupted boot leaves garbage at the log head, recovery reads `BadMagic`, `may_format()` is false, and the node correctly refuses to proceed from a smoke test's leftovers. The two are one change. **CLOSED 2026-12-04, at the round-5 review:** the rehearsal write is deleted rather than relocated, and `M6: block write ok` now follows the first real write; the bound row 35 records instead is that only a formatting boot writes, so a boot that keeps its store prints no block-path marker at all | RFC-0.54-001 | CLOSED |
| E-151 **the trust report's host-test line read "0 passed, 0 failed  [PASS]", because its verdict was computed from the absence of failures** — `trust_report.rs` ran `cargo test --workspace --lib` without the `--features fjell-sxt-crypto/crypto-profile-development` that Gate 1's derived argv carries, so the command hit a deliberate `compile_error!`, parsed **0** `test result:` lines, and `if failed == 0 { "PASS" }` reported a pass; `o.status` was never read. 1,239 host tests across 62 targets exist and the artefact named *trust report* reported none of them. Gate 6 checks the report has six sections, not that one is true. Fixed at 0.53: the derived argv, the exit status read, and a pure `host_test_line` that answers `UNKNOWN` for a run that did not happen — mutation-proved in both directions | 0.53 | CLOSED |
| E-152 **a won race in the release workflow is reported as a failed release** — `release.yml` serializes two triggers for one commit on the commit's own concurrency group, and at 0.53.0 the `workflow_run` run published the Release while the tag-push run, queued behind it, exited 1 with *"precondition 6: a Release already exists"*. One Release, correct contents, no duplicate — and a red run with a failure notification for a release that succeeded. The identical condition is *"published already, nothing to do"* at exit 0 on the `--resolve` path (`release_preflight.rs:491`) and a precondition failure on the tag path (`:128`), with no stated reason; the safety property is delivered by declining to write, not by the exit status. E-151's mirror image at the same cut — one instrument called a run that never happened a PASS, this one calls a completed release a FAILURE. Remedy: decide on the tag's commit, so the same commit is *nothing to do* and a different commit keeps the refusal — **superseded 2026-12-05**: `release_exists` is `gh release view <tag>`, so the different-commit case cannot arise; the remedy is one outcome from `judge` reaching both paths, with the `--resolve` bypass deleted (**RFC-0.55-002 A**, owner-ruled). **CLOSED 2026-12-05:** `judge` has a fourth outcome, the pre-`judge` branch is gone, and both triggers reach the decision through the one function the comment at `:156` always claimed decided readiness. A refusal now wins over *already published* — without that precedence the bypass would have been rebuilt with extra steps — and *already published* wins over a pending CI, which is this erratum's own defect in the other direction. `ready` stays the gate, the exit code never became the safety property, and precondition 6 is retained with a narrowed meaning (it still refuses for `Exists::Unknown`) rather than retired, so no number is reused or shifted | RFC-0.55-002 | CLOSED |
| E-153 **`may_format()` permits formatting a disk whose log the policy never read** — 0.53's `Selection::NeverFormatted` is *"both mirror sectors are entirely zero"* and `recover()` reads the log only when a superblock is selected, so on a zero-mirror disk the log is never read, `may_format()` is true, and an obedient caller overwrites records nothing parsed. Measured at a boot: eight bytes at the log head read back as zero. The same rule refuses a first format interrupted before it completed, where nothing parseable is on the disk at all. Found at RFC-0.54-001's review, in 0.53's rule and not in that implementation; the remedy is Amendment 1 D10 — format only when no mirror is valid, no read failed, **and** the log's first sector is entirely zero — narrowed by Amendment 2 D12: **and** no mirror declares a version or layout this reader does not use, which R19 holds with a test over that decision's own source after the implementer measured that an exhaustive match holds it only until someone writes a catch-all. **CLOSED 2026-12-04, at the round-5 review:** R19 is built and eleven mutations of that decision are RED by it alone, including the two that remove the function with its behaviour unchanged | RFC-0.54-001 | CLOSED |
| E-154 **a handoff stated an unpushed-commit count that the commit writing it had already changed** — Round 6.1 of RFC-0.54-001's handoff ended *"Twenty-one commits are unpushed, sixteen yours and five mine"*; the range held **22**, **17** the implementer's and **5** the architect's, the count of theirs having skipped the one commit with no stage label — and the total was unreachable by construction, because the sentence was written in the tree that became the twenty-second commit. Found by the implementer, who reported it rather than editing the architect's record. **Second occurrence of E-136's class** — a record stating a figure about a range its own commit moves — in a document by the author of that rule. **No gate sees it and none should:** `consistency-check` holds documents to the tree, this is a claim about the tree's relation to a remote, and a gate that needs `git fetch` fails when the network does. **CLOSED 2026-12-04 by the commit that files it:** the figure is removed rather than corrected — the line names `git rev-list --count origin/main..HEAD`, and the split is read from subject lines because the owner commits for both parties, so no `git shortlog` can divide the range | 0.54 | CLOSED |
| E-155 **a CHANGELOG entry stated a row count quoted from a released record's figure table, which that record's own tag commit had moved** — the `## [0.54.0]` entry said *"`v1-limitations.md` keeps its 35 rows"*; the table holds **36**, and did at the same commit. The 35 was carried across from `releases/0.53.0.md`'s measured-figures table, true of the 0.53.0 tag and false eighteen minutes later when that release's own tag-and-publish commit `aac36ee` added row 36 for E-152 and — correctly — did not back-fill the table it had just invalidated. **The no-back-fill rule is what makes a released record's figure table unsafe to quote at a later cut**, so this is not E-136's self-reference but its neighbour: a derived figure copied from prose instead of measured at the file it describes, which is one `grep -c`. Third occurrence in two days, after E-136 and E-154. No subcheck reads a row count or the CHANGELOG's prose; a `landing-page`-shaped check over `N rows` claims is a tool candidate. **CLOSED 2026-12-05 by the commit that files it, before the tag:** the figure is re-measured at the release commit and the entry now says which commit its register and limitations figures belong to | 0.54 | CLOSED |
| E-156 **the published external design says audit records are persisted, as-built, and nothing writes them** — `external-design/audit-observability.md` carried a section headed *"Append-only persistence (FR-SVC-004, **as-built**)"* stating that `auditd` *"collects kernel-drained events and persists them"* and that the store *"is tamper-evident and preserves temporal ordering"*, and named `AuditLogHeader` and `AuditPersistRecord` as the as-built evidence for NFR-SEC-003 and NFR-SEC-004; `services.md` gave `auditd` *"collection and persistence"* and answered FR-SVC-004 with *"`snapshotd`, append-only audit store"*. Both types have **zero producers and zero consumers** — `FJLAUDIT` occurs nowhere outside the crate defining it — `auditd` writes only to the UART and receives on no endpoint, and `snapshotd` is nine lines and `sys_exit(0)`. **No audit record survives a power cycle.** False at `0.21.2`, the version those pages anchor to, not merely stale. The only true account in the tree called it *"M8 work"*, a milestone that shipped at v0.1.0. `service-table` declares every run that it checks none of this. **Documentation corrected and `v1-limitations.md` row 37 added by the commit that files this**; the absence is unscheduled | unscheduled | ACCEPTED (v1.0 limitation) |
| E-157 **the boot overwrites the boot-control block with a constant without reading it, then prints `M6: boot-control mirror valid`** — `fjell-init/src/main.rs:730-744` builds `BootControlBlock::new(1)`, seals it and writes the same sector to LBA 1 and LBA 33; the marker follows the two blind writes and means only that both returned success. It cannot mean more: `BootControlBlock` has **no `decode`**, and the crate says *"Nothing reads a boot-control block back from disk."* No profile asserts the marker. So the A/B state is destroyed every boot, `init` and `bootctl` hold two blocks that never meet (`bootctl` builds its own in memory and holds no `storaged` capability, so its *"consumes a try"* counter restarts at every power-on), and `select_bcb_mirror` — conformance-tested, property-tested and Verus-lemma-checked since RFC 023 — has **no caller in any service**. **This is E-149's defect in the structure E-149 held up as the correct shape to copy**, so 0.54 took the mirroring and not the read. Remedy specified by RFC-0.55-001. **CLOSED 2026-12-05, at the round-2 review:** the boot reads both mirrors, `decode` refuses what it cannot account for, a fresh block is written only when both are damaged and only through a permit, each outcome has its own marker with a profile asserting it, and `bootctl` decides with the block `init` found — constructing none, checking the kernel-attested sender, and refusing its A/B answers when told there was no usable mirror. **It does not mean the A/B plane is durable:** nothing writes a try, a confirmation or a rollback back, which write-back's own RFC owes (A1-2) | RFC-0.55-001 | CLOSED |
| E-158 **the RFC required a path that does not exist, asserted an instrument that cannot see the change, and prescribed a type that would have overwritten the block the line protects** — four defects in RFC-0.55-001's own normative text and its handoff's, grouped by cause. **R7** requires `bootctl` to reason about the block `init` selected, and the two capabilities on `BOOTCTL_EP_OBJECT` go to `service-manager` (`SEND`, `spawn.rs:446`) and `neg-test` (`CALL`, `:760`); `init` has neither, `ImageId::BOOTCTL` occurs twice in all of `spawn.rs` (its own endpoint, a `Reboot` cap), so neither party can open the conversation and no kernel change was named. **R11** requires `abi-snapshot` to move only by `decode`'s addition, and `STABLE_CRATES` does not hold `fjell-upgrade-format`: 635 items before and after, so changing every field would have satisfied it equally — E-122's shape in a requirement. **The handoff's §0.1(2)** prescribed `Option`s of blocks, where a bare `None` collapses *a damaged sector, which may be overwritten* into *a block of another version, which may not* — the very distinction Amendment 2 exists to draw, undone by the document written to prevent it. **R1** range-checks version, state and slot and leaves `confirmed`, `tries_allowed` and `remaining_tries` raw, so `decode` accepts a block bearing this version's number that no writer of this version could produce. Three were one command away and the fourth a glance at the struct: the defect was measured, the remedy written from the shape the author expected. R11 withdrawn and §0.1(2) corrected by the implementer before it was built. **CLOSED 2026-12-05:** R7 is built as option A — the `CALL` grant, the outcome carried, the sender checked before any state is touched, `bootctl` refusing to serve without a block — and R1 now refuses `confirmed` above 1 and `remaining_tries` above `tries_allowed` as `Foreign`, through one closure over both slots and after the CRC, so corruption stays `Damaged` | RFC-0.55-001 | CLOSED |
| E-159 **a callsite gate reported PASS over three scan roots that do not exist, and was skipping every service it was written to read** — `BCB-CALLSITE-001` scanned `crates/fjell-bootctl/src`, `crates/fjell-init/src` and `crates/fjell-upgraded/src` after those services moved under `crates/services/`, in a loop whose `if let Ok(entries) = walk_rs(root)` dropped an unreadable root with no message and no failure. It then claimed *no duplicate mirror-selection logic outside* the format crate having read **one** directory — the kernel, the one place a service's selection would never be. Its pattern wanted `.generation` **and** `.valid` where the API is `is_valid()`/`decode`, so a real duplicate was invisible inside that root too. It is the sole instrument behind RFC 023's call-never-reimplement rule and one of the five checks Gate 11 reports as callsite conformance, and it has passed every run since the services were grouped while reading no service. **Third occurrence of the family** after `rfc-status-folder` (`d5edf31`) and `handoff-status` (RFC-0.30-002 R2), both in a different tool, which did not inherit the lesson. **CLOSED 2026-12-05 by `ec90341`:** roots corrected, a root that cannot be scanned **or holds no source** is a `[FAIL]`, the pattern reads `BootControlBlock` with `::decode(`/`is_valid(`, and the PASS line names the four roots it read — the output states its own population, held by two tests whose fail-closed probe is the old path. A match remains a WARN, which mutation 2b showed is not a gate for a faithful duplicate | RFC-0.55-001 | CLOSED |
| E-160 **`storaged` keeps one staged-transfer session for every caller and discards the sender, so a second client can redirect a transfer in flight** — `Session { buf, off, lba, readable }` (`fjell-storaged/src/lib.rs:45-51`) is the whole in-flight state of a staged write, including the LBA the assembled sector lands on; `main.rs:627` builds **one**, outside the loop, and `:635` hands every arriving call to it, while `recv_call` (`:436-443`) binds the sender to `_sender` and throws it away. Two clients interleaving share one `lba` and one `buf`: a second client's `BEGIN` between the first's `BEGIN` and `COMMIT` **redirects where the first client's chunks are written**, and neither is told. A confused deputy — the authority spent is `storaged`'s own and the redirecting caller needs no capability on the target sector. Latent, precisely: `fjell-init` is the only image holding the endpoint (slot 2, `fjell-init/src/main.rs:695`) and runs its two disk phases sequentially in one task, so no interleaving is reachable in any shipped configuration; the defect is that **nothing in the service refuses the second client**. It is the hard half of the architect's refusal of option B for R7 — option B's first effect is to give `storaged` a second client — so that option is blocked, not merely disfavoured, and so is any other second client. Fix: key the session on the sender `sys_ipc_recv_msg` already returns and refuse a `CHUNK`/`COMMIT` from another, the mechanism R7's ruling has `bootctl` building one service over. `v1-limitations.md` **row 38**. **Remedy specified 2026-12-05** by **RFC-0.55-003** (Accepted the same day; 0.56's first line), where per-sender sessions are not a prerequisite but the foundation: the sender this service discards is the same read the boot-control write-back's LBA confinement needs, at the same call site (its D1, D2). **Tracking moves from `unscheduled` to that RFC; the status stays ACCEPTED** — an erratum is not closed by a document | RFC-0.55-003 | ACCEPTED (v1.0 limitation) |
| E-161 **`chunked::Reassembler` dropped the bytes of a word straddling the end of its buffer, and `commit` returned a previous message's bytes in their place** — `chunk()` copied a word only `if at + 8 <= N`, so where `N` is not a multiple of 8 the word holding the last declared bytes was **skipped entirely** while `received` still advanced by `CHUNK_BYTES`; `commit()` then saw `received >= declared` and returned `Ok(&buf[..declared])`. `reset()` never clears `buf`, so the tail carried whatever the **previous message** left there — a short message silently completed with an earlier sender's bytes, on a shared endpoint, reported as success. Against the primitive's own promise that every byte `commit` returns was written by a `CHUNK` of this message: a disclosure shape as much as a corruption one. No shipped node was affected and that was luck rather than design — `proxy-text`, `proxy-braille` and `semantic-stream` all size their buffer `MAX_WIRE_BYTES.div_ceil(32) * 32`, a multiple of 32 to match `CHUNK` granularity and not to avoid this, so the **first** caller to declare an exact size (`HANDOVER_BYTES = 50`, seventh word straddling) hit it on its first message. `N` is a const parameter, nothing required `N % 8 == 0`, and the primitive's tests used multiples of 8 throughout, so the untested size was the only broken one. **CLOSED 2026-12-05 by `5a3e8e5`**, in its own commit ahead of the work that found it: the word is cut at the buffer's end rather than dropped, a straddling case is tested, mutation F1 (the fix reverted) is RED, and the three semantic prebuilts that compile the primitive changed with the baseline re-recorded | RFC-0.55-001 | CLOSED |
| E-162 **the same cause as E-158, in the RFC written to replace the design E-158 was filed against, one day later and with E-158 cited in the handoff warning against it** — four defects in RFC-0.55-002's normative text and its handoff's. **C-R1 and C-R3 could not both hold**: C-R3 wanted the conformance and round-trip tests passing *untouched* and the handoff called an edit to a conformance test *the signal that the format moved*, but Rust converts nothing on assignment, so changing a field's type must touch every construction site — `mirror_conformance.rs:13` is `b.generation = generation;` — making the requirement unsatisfiable and the signal a false one that told the implementer to stop on the evidence of doing it right. **C-R2 claimed a guarantee that does not hold**: *only `select_bcb_mirror` orders two generations, and that is true by compilation*, while `encode()[10..18]` compiles (C-D3 had accepted it) and so does `write_canonical(&mut dyn Canon)`, where `Canon` is a public trait handing any implementor `("generation", u64)` — and that one **cannot be closed**, because `fjell-schema/src/registry.rs:177` calls it to record the frozen schema, so the mechanism proving the format frozen is the mechanism leaking the field. That is the sharpest instance: item C was a rewrite whose stated reason for refusing an allowlist was that *"a FAIL that can be spelled around … looks like a guarantee"*. **A-D6 and A-R4 contradicted each other** on whether precondition 6's number is dead, on a wrong premise — ceasing to refuse for one `Exists` value is not ceasing to exist. **A-D3's *"`release.yml` is untouched"* was over-broad**, and the implementer obeyed it literally and correctly, leaving a comment the change had made false. One cause in all four: the measured evidence was for the problem and the remedy was written from the shape the author expected the mechanism to have. A second entry rather than an amendment to E-158, because **filing the first one changed nothing**, and that is the fact worth keeping. **CLOSED 2026-12-05 by the commit that files it**, all four settled in RFC-0.55-002 Amendment 1; nothing is owed to the implementer | RFC-0.55-002 | CLOSED |
| E-163 **`rfc promote` chooses what to mark Implemented by filename, not by the milestone each RFC declares** — `rfc_promote.rs:413` builds `format!("RFC-{milestone}-")` and `:431` selects on `starts_with`, so the variable named `milestone` holds a filename number; the `**Milestone:**` line every RFC carries is read only in test fixtures (`:914`, `:922`). Measured with the tool's own `--dry-run`: `rfc promote 0.55.0` lists **RFC-0.55-003**, which declares `Milestone: 0.56` and **has no implementation**, so promoting it writes `Implemented (0.55.0)` onto a design nothing built. The tool is **all-or-nothing** — a good property — so with that file always selected the only two outcomes are *mark an unbuilt RFC Implemented* or *refuse for ever*: *the 0.55 cut cannot be done with the tool*. Worse, the refusal **lists what to supply** (an `Evidence:` line, a handoff), both absent because nothing was built; an implementer clearing it item by item under cut pressure lands a fabricated evidence line and a stub handoff, and **every gate passes**, since no instrument reads an `Evidence:` line against what it claims. Fail-closed here is **accidental** — two missing files, not knowledge — and thins when 0.56 opens. Not novel: RFC-0.34-001/-002/-003 shipped in **0.33.0**, where the same match **under**-selected. Fix: select on the declared `Milestone`, not a flag, which would keep the knowledge in the operator's head | RFC-0.55-004 | CLOSED |
| E-164 **two instruments disagree about line 3 of every RFC, and the stricter one runs only after the cut begins** — `rfc_promote.rs:491` requires `**Status:** Accepted — accepted <date>` and refuses otherwise, while `rfc-status-folder` extracts the status *word* and accepts any trailing prose (`rfc_status_folder.rs:101-113`). All three RFC-0.55-00x files and both handoffs carried the free form `Accepted — by the owner, 2026-12-05` through several commits and reviews with **all 36 subchecks passing**; six of the nine reasons in E-163's first dry-run were this. The sharp part: `rfc_status_folder.rs:165` uses the free form **as a passing fixture**, so the gate is *tested* to accept what the cut tool refuses, and the contradiction is only reachable by starting a cut — E-139's family, with no instrument behind it at all. The five live files are repaired in the filing commit (attribution moved to the `Tracks`/`Milestone` prose, where it belongs; line 3 is a field two tools parse), but **repairing instances is not closing it**: nothing stops the next RFC carrying the free form, and the fixture still blesses it. Remedy: one parser both read, and that fixture becomes a failing case | RFC-0.55-004 | CLOSED |
| E-165 **a handoff's governing-RFC link must be on line 3 for the cut, and the gate that reads that link does not care which line it is on** — `rfc_promote.rs` requires `**Governing RFC:**` and its `../../accepted/<name>` link on **line 3** (it rewrites that link to `../../done/` when promoting), while `handoff-status` finds the link on **any** line and checks only that it resolves. Measured: moving it to line 4 left `handoff-status: PASS (104 handoffs)` and the whole `consistency-check --all` at `PASS (37 subchecks)` while the cut refused and named the file; the whole gate was run because a grep naming two files is a hypothesis. **Latent** — all 104 handoffs have it on line 3 today, so nothing is wrong in the tree and nothing would notice if it were. **The third instance of E-164's class, live while E-164's fix was being built**, which is why it is a separate entry and not an amendment: that entry named two lines instead of naming the class. Found by the implementer from source, who reported it, said they had not probed it, and did not extend their fix past B-R4's stated boundary — the right call. Remedy: hold the position through `status::`, from the function the tool already reads | RFC-0.55-004 | CLOSED |
