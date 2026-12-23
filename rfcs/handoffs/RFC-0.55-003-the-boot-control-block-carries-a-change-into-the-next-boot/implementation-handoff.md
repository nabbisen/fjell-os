# Developer Handoff — RFC-0.55-003

**Governing RFC:** [RFC-0.55-003](../../accepted/RFC-0.55-003-the-boot-control-block-carries-a-change-into-the-next-boot.md)
**Milestone:** 0.56
**Status:** inherited from the governing RFC (Accepted, 0.56)
**Audience:** implementation model

This handoff directs execution. It does not redefine the RFC. If you find a design conflict, **stop and
escalate** — do not resolve it in code. On this project's record that is the correct response and has been
right every time it was used: **E-158** and **E-162** are both architect requirements the implementer
refused after measuring, one per line, in the last milestone alone.

## This is the milestone's entry point — everything else is reachable from here

| Document | What it is | Yours? |
|---|---|---|
| [RFC-0.55-003](../../accepted/RFC-0.55-003-the-boot-control-block-carries-a-change-into-the-next-boot.md) | the governing RFC: D1-D9 (owner-accepted 2026-12-05), R1-R8, seven negative cases, *Reproduce* | **yes — this handoff executes it** |
| **This file** | order, traps, demonstrations, prohibitions, required evidence | **yes — start here** |
| `rfcs/ERRATA.md` → **E-160** | `storaged` keeps one session for every caller and discards the sender. **ACCEPTED, tracked to this RFC.** Its fix is this line's foundation, not a prerequisite (D2) | read it first; R1 is its remedy |
| `rfcs/ERRATA.md` → **E-105** | the same service once discarded the first data word as a badge, so every write landed at sector 0. **Read before touching the `WRITE_BEGIN` message layout** | read it; it is the trap nearest R2 |
| [RFC-0.56-001](../../accepted/RFC-0.56-001-one-definition-of-a-runs-summary-and-a-run-that-declares-what-it-ran.md) | one declared type for a run's summary. **Host-only, no QEMU, independent of every stage below — it can start at any time and in parallel** | **yes, separately** — no handoff of its own yet; ask for one |
| [RFC-0.56-002](../../accepted/RFC-0.56-002-a-citation-a-released-record-carries-leads-somewhere-a-reader-can-go.md) | a released record's citations resolve. **D2 (where cut reviews live) is the owner's and the architect's, not yours**; D3's `cut_review` resolution and D4's trust-report promotion are implementation | **partly** — ask before starting; the governance half is not yours |
| [RFC-0.56-003](../../accepted/RFC-0.56-003-the-small-items-said-plainly.md) | Item A a new subcheck, Item B the Pages remedy. **Item B touches `.github/workflows/ci.yml`; do not push a workflow change without the review round** | **yes, separately** — no handoff yet |
| [RFC-0.56-004](../../accepted/RFC-0.56-004-a-procedure-document-does-not-get-to-assert-what-happened.md) | **Accepted 2026-12-23**, as revised that day. Its own [handoff](../RFC-0.56-004-a-procedure-document-does-not-get-to-assert-what-happened/implementation-handoff.md) governs it; nothing here does | no |

**There is no `scope-0.56.md`.** This line's scoping produced accepted RFCs directly, so the RFCs and
[the index](../../README.md) are the scope; there is no separate untracked scope document to read.

## 0. What makes this line different from RFC-0.55-001

RFC-0.55-001 made the boot-control region **readable**. This line makes it **writable** — and the reason
that is not a small increment is that **nothing today stops any holder of `storaged`'s endpoint writing
any sector on the device**. 0.55 put a block on disk and taught the boot to trust it. Until R1 and R2
land, that block is a new asset with no protection, so **the confinement is not a feature beside the
write-back; it is what makes the write-back safe to add.** Build it in that order.

It also touches more of the system than any 0.55 line did: `storaged` (sessions, policy), the kernel (one
grant added, one grant's rights changed), `bootctl` (the writer), `service-manager` (reading a reply it has
always discarded), and the expected markers of seven QEMU tiers.

## 0.1 The five things most likely to go wrong

1. **The attested value is two fields in one register.** The kernel sets
   `tf.gpr[16] = sender_tid | (sender_image_id << 16)` (`crates/fjell-kernel/src/cap/syscall.rs:650`).
   **The image id is the high half.** Reading `gpr[16]` as a task id gives you a number that looks
   plausible and is wrong, and a policy keyed on it would admit the wrong image. Extract and test both
   halves separately, with a case where tid and image id differ in value.
2. **`sender_badge` reaches no userspace register, and every bootstrap badge is `0`** (RFC-0.55-003 fact
   4). So a badge-keyed policy needs new kernel machinery and an image-keyed one does not — D1 chose
   image-keyed for exactly that reason. If you find yourself adding a badge delivery path, **stop**: that
   is a design change, not an implementation detail.
3. **E-105's shape, in the function R2 modifies.** `WRITE_BEGIN` once read the LBA's high word only,
   because the first data word was consumed as a badge, and **every write landed at sector 0** while the
   service looked healthy. If you change the `WRITE_BEGIN` layout to carry policy information, the test
   that catches a repeat of this is *a write whose LBA has a non-zero low word landing where it was
   asked*, not a round-trip of the happy path.
4. **Re-recording expected markers rewrites tracked derived artefacts.** Seven tiers' marker files move
   under R6. That is a real diff and it belongs in the same commit as the source change that caused it.
   The same applies to the **repro baseline**: service source changes rebuild prebuilt binaries, so
   **re-record the repro baseline in the same commit** — `test-all` stays green while `--skip-build` goes
   red otherwise, which is the failure mode this project has hit before.
5. **Serial output lives in `tests/qemu/artifacts/<profile>/`, not `tests/runs/`.** A zero-hit grep in
   `tests/runs/` proves nothing about a marker. `tests/runs/` holds build stdout.

## 0.2 Design decisions settled — do not re-open

These are the owner's rulings of 2026-12-05. Escalate against a **requirement** freely; these are not
requirements.

* **D1** — the LBA policy is keyed on the **kernel-attested image id**, not a badge, not a task id.
* **D6** — `bootctl` composes the whole block; `storaged` enforces **only where it lands**. `storaged`
  does not learn the block's format, and must not parse it.
* **D7** — **mirror A then mirror B, both at the new generation.** The order is the safety argument, not a
  preference: `select_bcb_mirror` resolves a disagreement by taking the higher generation, so A-then-B
  leaves every interruption recoverable. Reversing it is negative case 5.
* **D8** — **no new service and no new capability kind.** Both were considered and refused.
* **D9** — the destruction record stays out of scope. This line makes it *possible*; it does not add it.

## 1. Order

Each stage ends green — `cargo xtask consistency-check --all` and the host tiers — before the next begins.

| Stage | What | Why here |
|---|---|---|
| 1 | **R1** — per-sender sessions in `storaged`, keyed on the attested image id; a second sender's `CHUNK`/`COMMIT` refused | D2: the foundation. Negative case 2 is E-160's own case and must be RED first |
| 2 | **R2** — the LBA policy: one table, one consultation point, **default refuse** | The confinement, before anything writes. Negative cases 1 and 3 |
| 3 | **R3** — `bootctl` composes a whole block, raises the generation, writes A then B | The write-back itself. Negative case 4 |
| 4 | **R4** — interrupted write-back recovered by the next boot with no operator action | Two new interruption cases; negative case 5 |
| 5 | **R5** — the health verdict becomes a `CALL`; `service-manager` reads the reply; a refusal is not discarded. **Touches the kernel grant (`SEND` → `CALL`) and `spawn.rs`** | Negative case 6. Affects the `health-fail` and `upgrade` tiers |
| 6 | **R6** — restate R9's two-boot assertion to survival-by-content and re-record the expected markers | Must follow 3-5, or the markers are re-recorded twice |
| 7 | **R7** — a node booted *n* times reports *n* in the read-only inspector | Negative case 7. Closes RFC-0.55-002 B-D1's gap |
| 8 | **R8** — confirm `select_bcb_mirror` is still the only thing deciding between two blocks, and that this line added no second selection | A confirmation, by reading and by a test — not a new mechanism |

## 2. Required demonstrations

**All seven of the RFC's negative cases, each RED by a named failure, each recorded.** A compile error is
**INVALID**, not RED: the harness needs a named runtime or assertion failure. A 7-row all-RED table with no
named failures is a non-result.

Beyond them, three demonstrations this handoff adds because a passing happy path would not show them:

1. **A sender whose tid and image id differ in value** reaches the policy with the right one of the two
   (trap 1).
2. **A `WRITE_BEGIN` whose LBA has a non-zero low word** lands where it was asked (trap 3, E-105's class).
3. **An unlisted image writes nothing** — the default-refuse direction, demonstrated by adding an image to
   the test set and *not* to the table (negative case 3's second half).

## 3. Prohibited

* **Do not resolve a design conflict in code.** Stop and escalate.
* **Do not add a service or a capability kind** (D8), and do not add a badge delivery path (trap 2).
* **Do not implement the policy table as a fixed-string or pattern match** over image names. It is a table
  keyed on an id. A pattern predicate here is **E-014**'s family, which is ACCEPTED and open as a class.
* **Never `git add -A`.** Stage explicit paths.
* **No cherry-pick and no rebase.** Fix forward.
* **Do not write an accepted-risk statement.** That is the owner's alone, and `release-handoff.md` §5
  forbids it to you.
* **Do not push a `.github/workflows/` change** without the review round, if you take RFC-0.56-003 Item B.
* **Do not invent a project rule.** Cite the sentence, or there is no rule.

## 4. Required evidence

In the review request, for this line:

1. The seven negative cases, each with its named RED and the command that produced it.
2. The three demonstrations in §2, each with its control — the failing case, not only the absence of a
   failure.
3. `cargo xtask test-all`: the tier count, the run id, and the verdict. Expect the tier count to **change**
   under R4's new interruption cases; say what it became and why.
4. The **repro baseline** re-recorded in the same commit as the source change, with the diff showing which
   binaries moved and why that is the expected set.
5. The seven re-recorded marker files, with what changed in each and which stage caused it.
6. `cargo xtask consistency-check --all` — expect **37 subchecks** unless a line of yours adds one.
7. **E-160's status.** This line is its remedy; say whether you believe it closes and on what evidence.
   **An erratum is not closed by a document** — the register's own rule.

## 5. Review request

One file, in `.git-exclude/review-requests/`, which is the package: everything else is linked **from** it,
and it is the only path you hand over. Name the commits, not a file list. Report a red gate as a red gate —
a correct refusal reported is worth more than a green you cannot explain, and `release-records` refusing a
drafted record for a missing `**Cut review:**` line is the standing example.

**This line does not cut a release.** The cut is the architect's and the owner's (RFC-0.55-005); you
produce the candidate.

---

## Round 2 — 2026-12-08, the architect's rulings on the round-1 review

**Stages 1–8 are ACCEPTED at `8e234bc`.** No stage is reopened, no demonstration is withdrawn, and the
seven negative cases and three §2 demonstrations stand as recorded. Full record:
`.git-exclude/reviewed/review-record-0.55-003.md`.

**What I did in your place, because it was mine and not yours.** The `rfc-evidence` FAIL you reported as §6
is fixed: RFC-0.55-001's citation moved to `(generation 3)` and that RFC's **Amendment 3** records what it
read at 0.55.0 and why it moved. **E-160 is CLOSED** (register `Resolution:` bullet, Summary row,
`v1-limitations.md` row 38 rewritten, `crates/fjell-os/README.md` counts moved to 6 accepted and 1 open).
**E-170 is filed OPEN** for the class your failure exposed — 46 marker citations are bound to re-recordable
artefacts — and its remedy is recommended to the owner, not scheduled. You were right to refuse the edit to
a released RFC and to report it instead; do that again.

### R2-1 (C1). Rename `BOOTCTL_HEALTH_SEND_SLOT` to `BOOTCTL_HEALTH_CALL_SLOT`

Your §8.5 escalation was correct and the answer is yes. A name that says SEND over a CALL capability, on the
one surface this project publishes so it can be inspected, is the class `44b8af8` already paid to fix. In
the **same commit**: rename at `crates/fjell-abi/src/service.rs:229` and every use, regenerate
`abi-snapshot` (expect one Removed and one Added — that is the record working, not a gate to fear), drop the
doc comment's *"The name says SEND and the capability is CALL"* paragraph, keep the `was SEND until
RFC-0.55-003` history, and sweep `crates/services/fjell-service-manager/src/main.rs:43`.

### R2-2 (C2). Retire the text count that holds "one consultation point"

`the_policy_table_is_read_at_one_place` counts lines containing `may_write(` across the whole of
`fjell-storaged/src/lib.rs` — **including the test module, which is in that file.** A future test that calls
`may_write` directly makes the count 3, and the obvious repair (2 → 3) then permits a second *production*
consultation silently. **Preferred:** a `WritePermit(u64)` newtype constructible only by `may_write`, with
`staged: Option<WritePermit>`, so `self.staged = Some(lba)` cannot be written anywhere else and the count is
not needed. `staged: Option<u64>` already has the permit's shape, and `CreatePermit`
(`fjell-init/src/boot_control.rs:74`) is the same idiom already here. **Minimum acceptable:** scan only above
`mod tests`, and say in the failure message that a test calling `may_write` is not counted. Either way a
mutation adding a second production consultation must still be RED, and say which remedy you took.

> **Correction, 2026-12-08, at the round-2 review — the first sentence of this ruling was wrong, and the
> implementer disproved it.** `crate_sources()` cuts every file at `#[cfg(test)]\nmod tests` and its doc
> comment says *"so that this test is not reading itself"*, so the test module **was never scanned** and the
> failure mode named here could not occur. I read the test body and not the helper it calls, which is the
> error my own rule about text matches being hypotheses exists to prevent. The ruling's *remedy* stands on
> its own merits and was taken; the premise it was argued from is retracted. The count is rightly **kept**
> (a second consultation is not a thing a type can see), and the round-2 work added the control that was
> genuinely missing: the scan's cut-off is now asserted, not just documented. Full record:
> `.git-exclude/reviewed/review-record-0.55-003-round-2.md`.

### R2-3 (C3). Make the policy-size check a build failure

`Storaged::with_policy`'s `assert!(policy.len() <= MAX_CLIENTS, …)` is in a `const fn` that **no caller
evaluates in a const context** (`Storaged::new()` at `main.rs:628` and in six tests, all runtime), so an
over-long table panics a `no_std` service at boot instead of failing the build. Add
`const _: () = assert!(WRITE_POLICY.len() <= MAX_CLIENTS);` — `bcb_generation.rs`'s tripwire shape.
Unreachable today, so no erratum; I made the same mistake writing row 38 and corrected it before committing.

### R2-4 (C4). `BOOT_SERVICE_RESTARTED` must not answer the same thing when refused

`fjell-bootctl/src/main.rs:207` replies `0` on both branches — the wrong-sender refusal included — and
`service-manager` ignores the answer. One screen below the comment at `:233` that says nothing is answered
`0` any more, this is the surviving instance of that shape, and a refusal means a restart that happened was
not recorded. **Your choice of two, both acceptable:** make the refusal distinguishable and have
`service-manager` say it (the `Ack` shape is right there), **or** rule the report deliberately answer-free
and say so at the reply *and* at `:233`, so the two messages' different contracts are each stated. What is
not acceptable is leaving the two indistinguishable and unremarked. If you take the second, no test is owed
beyond the comment; if the first, the refusal gets a named test.

### Settled, do not re-open

§8.1 (INIT's row — I re-derived it from the write sites and it is exactly the measured set), §8.2 (reads
refused for unlisted images: keep), §8.3 (one session per policy row: keep — the starvation case is the
stronger half and is now in row 38), §8.4 (HELD in `bootctl`; `HELD_VERDICTS = 2` is justified by
`service-manager`'s real latch), §8.7 (the rollback reset reached by no tier: accepted as stated —
`negative-tests.md:189-191` names the gap and what stands in for it), §8.8 (R8: confirmed by my own sweep),
§8.9 (the sweep's division is right; the four you left were mine).

### Evidence this round owes

The four corrections, `consistency-check --all` PASS, `test-all --no-qemu`, and the boot-control family plus
`health-fail` at QEMU — **not** a second full `test-all`, which the machine-cost policy does not buy for four
small changes. One mutation row for R2-2's remedy. Re-run the host tiers after the rename, because the
snapshot regeneration touches a tracked artefact. Then a round-2 review request at the same path.
