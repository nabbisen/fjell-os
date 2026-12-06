# Developer Handoff — RFC-0.55-004: What ships is decided by the record, not by the filename

**Governing RFC:** [RFC-0.55-004](../../accepted/RFC-0.55-004-what-ships-is-decided-by-the-record-not-the-filename.md)
**Milestone:** 0.55
**Status:** inherited from the governing RFC (Accepted, 2026-12-05)
**Audience:** implementation model

---

## 0. What this is, and why it is urgent

**The 0.55 cut cannot start until this lands.** `cargo xtask rfc promote 0.55.0` selects what to mark
`Implemented` from a filename prefix, so it selects **RFC-0.55-003** — accepted for **0.56**, with nothing
built. The tool is all-or-nothing, so the only outcomes available today are *mark an unbuilt RFC
Implemented* or *refuse for ever*. **E-163.** Clearing that refusal exposed a second defect: two instruments
read line 3 of every RFC by different rules and the stricter one runs only after a cut begins. **E-164.**

Both errata are **OPEN** and tracked by this RFC, so **Gate 7 reports `2 OPEN errata` and
`release-rehearsal` ends `ONE OR MORE GATES FAILED`.** That is expected, it is the register refusing the
tag, and **it is not something you broke.** It goes green when the architect closes the errata on your
submission — **do not close them yourself, and do not touch their dates** (`release-handoff.md` §5).

Read the RFC. It carries **16 measured facts**, each with the file and line it was read at. The two that
decide the design are **fact 15** (the `**Milestone:**` field is required only *advisorily*, RFC 000 says in
the same sentence that no check enforces it, and no grammar is specified anywhere) and **A-D3's table**
(a first-token grammar over that field silently returns the *wrong* milestone for three plausible prose
values).

## 1. Order

**Item A first, then item B.** A defines the new field and brings the shared parser into
`fjell-consistency-check`; B reuses that placement. Either order compiles, but doing A first means the
parser lands once with its own tests.

A-R9 (amending RFC 000's advisory header list) goes with item A.

## 2. The traps

1. **Do not parse prose.** Not `**Milestone:**`, not any free-form field, not "just the first token". This
   is negative case 1 and the reason item A was rewritten before you saw it. **A grammar that reads today's
   four files correctly is not evidence** — A-D3's table is the test, and your tests must pin it.
2. **`**Milestone:**` stays exactly as it is and stays unread.** Do not wire an instrument to it, do not
   tidy it, and **do not delete RFC-0.55-003's narrative from it** — the explanation of why it waits is the
   record.
3. **No flag.** No `--exclude`, `--only` or `--force`. A-D7 says why: it moves the knowledge into the
   operator's head at the one moment this project keeps finding it absent.
4. **No fallback to the filename** when `**Ships in:**` is missing or malformed. Refuse and name the file.
   A fallback restores E-163 in the one case nobody is looking at.
5. **Do not supply an `**Evidence:**` line or a handoff directory for RFC-0.55-003** to make a refusal go
   away. Nothing is built; both absences are honest, and this RFC exists so the tool stops asking.
6. **`rfc promote 0.55.0 --dry-run` will still refuse after item A lands, and that is correct.**
   RFC-0.55-001 and -002 have no `**Evidence:**` line, which `rfc-evidence` requires of anything becoming
   `Implemented`; supplying those from real markers is the **cut's** work, not yours. **A-R7's requirement
   is on the printed list, not the exit status** — read the list. Treating the refusal as item A failing,
   or its disappearance as success, is negative case 10.
7. **Item B: do not edit the loose fixture into the canonical form and leave it passing.**
   `accepted_rfc_in_accepted_passes` feeds `**Status:** Accepted — by the owner, 2026-08-03` and asserts
   SUCCESS (`rfc_status_folder.rs:165`). It must become a **failing** case, renamed to say what it
   demonstrates, with a new passing case using the canonical form. Editing it quiet would delete the
   evidence that the loose form is now refused, which is the whole content of the item.
8. **Do not relax `rfc_promote.rs:491` instead of tightening the gate.** That is the easy direction and it
   discards the only parse that extracts a date.
9. **No back-fill.** Do not add `**Ships in:**` or `**Milestone:**` to `rfcs/done/`'s 139 field-less files.
   RFC 000 itself says earlier RFCs are not retro-applied and released records are not rewritten.
10. **The subcheck count moves 36 → 37.** `consistency-check` computes it, so nothing breaks — but
    `CHANGELOG.md`, `releases/0.52.0.md`, `0.53.0.md`, `0.54.0.md` and two earlier handoffs say *36*, and
    every one of those is a released record or a dated statement. **Leave all of them.** Re-measure the new
    count from the tool's output; never edit a count from memory.

## 3. Item A touch list

- A new header field `**Ships in:** <milestone>` on the **four** live RFCs (A-R5): `0.55` on RFC-0.55-001,
  -002 and **-004**, and **`0.56` on RFC-0.55-003**. Getting that last one backwards is the defect.
- A new `consistency-check` subcheck (A-R2) failing an RFC in `proposed/` or `accepted/` whose field is
  absent or is not exactly a bare milestone.
- `crates/fjell-tools/src/rfc_promote.rs` selection (A-R3): name pattern, then the field. The filename's
  number stops being compared to the version anywhere.
- One milestone parser (A-R4), in `fjell-consistency-check` — **it cannot live in `fjell-tools`**, because
  `crates/fjell-tools/Cargo.toml:23` depends on that crate and **the reverse is not a dependency**. Reuse
  `classify_tracking`'s grammar (`errata.rs:42`) rather than writing a second.
- `docs/src/releasing/v0-release-cycle.md` task 1, and `release-handoff.md` **§0.1.1** — which currently
  tells you to check the dry-run *by hand because the tool cannot*. Once the tool reads the field that
  instruction changes meaning: **rewrite it, do not leave it** (A-R8).
- `rfcs/done/000-rfc-lifecycle-policy.md`'s *Required header items (advisory)* section (A-R9): name the new
  field and record that, **unlike the items beside it, this one is enforced**. Do not restate the others as
  enforced, and do not retro-apply.

## 4. Item B touch list

- `tools/fjell-consistency-check/src/rfc_status_folder.rs` (B-R1): fail an RFC in `accepted/` whose line 3
  is not exactly `**Status:** Accepted — accepted YYYY-MM-DD`. One implementation of that form, shared with
  `rfc_promote.rs:491` (B-R2).
- The fixture's polarity (B-R3, trap 7).
- **B-R4 is a requirement to measure, not a shape.** `rfc_promote.rs:545` requires a handoff's line 5 to
  read `(Accepted, …)`, and the same free form was live there too. **The architect did not measure whether
  any subcheck enforces that line and says so rather than guessing.** Find out: if no instrument owns it,
  extend B-R1's treatment and say so; if one does, name it and leave it alone. **Say which you found in the
  review request** — that answer is wanted either way.

## 5. Prohibited shortcuts

- Do not change `rfc promote`'s all-or-nothing behaviour. It is a property worth keeping and the reason
  `a130ace` cannot recur.
- Do not change what `rfc-evidence` requires, or the `**Evidence:**` field.
- Do not promote anything, move anything into `rfcs/done/`, or begin any part of the cut. The cut is a
  separate piece of work with its own standing handoff, and it starts after this is reviewed.
- Do not start RFC-0.55-003. It is 0.56's first line and has no handoff.

## 6. Required evidence

- `cargo xtask rfc promote 0.55.0 --dry-run` output, **in full**, showing the selected list is
  RFC-0.55-001, -002 and -004 and **not** -003 — and whatever it then refuses for (A-R7).
- The same for `0.56.0`, showing **-003 selected**.
- Tests for: the `0.56` field not selected at `0.55.0`; an absent field and a malformed one failing the
  subcheck **and** making the tool refuse; and **every prose row of A-D3's table rejected rather than
  parsed**.
- `consistency-check --all` with the new count, `cargo xtask test-all`, `cargo fmt --all --check`,
  `release-rehearsal` (Gate 7 will still fail on the two OPEN errata — include it anyway and say so).
- Mutation evidence for the two load-bearing claims: that a prose value cannot be accepted, and that the
  loose status form is now refused. **A RED needs a named failure; a compile error is INVALID.**
- If a requirement here cannot be satisfied as written, **stop and say so in the review request.** Four of
  the architect's requirements per line have been wrong on this milestone (**E-158**, **E-162**), and
  item A of this very RFC was rewritten after the owner asked for it to be re-read. **An escalation is the
  expected outcome of finding one, not a failure.**

## 7. Review request

Standard format, `.git-exclude/review-requests/review-request-0.55-004.md`.

Flag for focused review: anything that looked like success and you checked anyway; B-R4's answer; any count
you re-derived and found different; and any place where you were tempted to make a parser more tolerant.

## Round 2 — 2026-12-06, the architect's review of `337a3ca`…`22d0c03`

**Items A and B are accepted.** The rulings are **Amendment 1** (1–7). **E-163 and E-164 are CLOSED.**
**One item is owed: B-R5**, below — a one-line extension of work you have already done twice.

| You reported | Verdict |
|---|---|
| B-R4: no instrument owned line 5, measured with a control at the **whole** gate | **Accepted, and the method is the point.** Running `--all` rather than the subcheck the grep named is the discipline this project learned twice |
| B-R3: fixture kept, polarity reversed, renamed | **Accepted** — the form that keeps the evidence |
| A: one reader, no prose parsed, no flag, no fallback | **Verified at the tree.** My own dry-runs: `0.55.0` → -001, -002, -004, **not -003**; `0.56.0` → **-003 only** |
| The first mutation campaign printed 12 INVALID | **Reporting that is why the table means anything** (Amendment 1 §4) |
| `net` tier FAIL, re-ran twice alone, no green full `test-all` | **It is `v1-limitations.md` row 19 manifesting**, not your change — see below |
| Handoff line 3 read from source, not probed, not extended | **Correct call. I probed it; it is confirmed and filed as E-165** → **B-R5** |
| `rfc_file_id`'s looseness; the `repo()` dead-code fix | **Left as-is** / **fixed in passing is the expectation**, not a favour |

### B-R5 — the one thing owed

`rfc_promote.rs` requires a handoff's **line 3** to carry `**Governing RFC:**` and the
`../../accepted/<name>` link, and rewrites that link on promotion. `handoff-status` finds the link on **any**
line and checks only that it resolves. Measured: with it moved to line 4, `handoff-status` reads
`PASS (104 handoffs checked)` and the whole `consistency-check --all` reads `PASS (37 subchecks)`, while the
cut refuses and names the file.

**Hold the position through `status::`, from the same function the tool reads**, so `handoff-status` fails a
handoff whose line 3 is not that line. **Closes E-165**, and Gate 7 goes green with it.

**Scope it to the line the cut reads and no further.** Do not start checking other header lines' positions,
and do not touch `rfcs/done/`. Mutation evidence: the gate fails a handoff with the link on line 4, and
still passes all 104 as they stand.

### Why this was a new erratum and not an amendment to E-164

E-164 named **two lines**, so its fix closed two lines and left a third standing *while that fix was being
built*. **Naming instances instead of naming the class** is what E-162 recorded against E-158 one line ago.
Nothing about that is a mark against your work — you found the third one.

### The `net` tier, and what it does and does not settle

The signature is row 19 of `v1-limitations.md` — *"A healthy disk that is merely slow fails the boot"* —
whose cause RFC-0.41-006 gave and whose erratum **E-104 is CLOSED**. I verified independently that
`git diff --stat 337a3ca HEAD -- crates ':!crates/fjell-tools'` is empty and no prebuilt, release artefact
or QEMU test moved, so there is no runtime code in this change to have caused it.

**Your handling was right, and the part that matters is what you did not claim.** You did not offer *"I did
not touch the boot path"* as the answer; you re-ran the tier alone, restored the `result-summary.txt` the
failing run rewrote, declined the full re-run on machine cost, and said plainly that the tip has no green
full `test-all`.

**For this review that is enough. For the cut it is not, and that is not yours to carry.** Criterion 5 is
`cargo xtask test-all`, judged at the **release commit**. If row 19 bites there, the answer is **not** to
re-run until green and report the green: record the failure **and** the re-run, as the 0.32.0 cut recorded
two failing profiles rather than inheriting 0.31.0's claim of success.

### After B-R5

Gate 7 goes green and **the cut can start** — a separate piece of work, under
`docs/src/releasing/release-handoff.md`, with exit criterion 8 reserved to the architect and §0.1.1 now
rewritten by you. **RFC-0.55-003 is still 0.56's first line and still has no handoff.** Do not begin it.

## Round 3 — 2026-12-06, the architect's review of `40c8f70`…`05089a0`

**B-R5 is accepted. RFC-0.55-004 is complete and nothing is owed on this line.** The rulings are
**Amendment 2** (8–11). **E-165 is CLOSED**, so all three errata this RFC tracked are closed, the register
stands at **0 OPEN**, and `release-rehearsal` reports **ALL MECHANICAL GATES PASS**.

**Verified with a control on a handoff you did not use.** The same probe that on 2026-12-05 left
`handoff-status: PASS (104 handoffs)` and `consistency-check: PASS (37)` now makes `handoff-status: FAIL`
and the whole check fail, while the cut refuses the same file — run on RFC-0.55-002's handoff rather than
RFC-0.55-001's, so the rule is not fitted to the file it was found on. One implementation at
`status.rs:208`; two call sites, `handoff_status.rs:129` and `rfc_promote.rs:573`; no duplicate left behind.

### The GREEN mutation, and why it is the best thing in this round

**C5 came back GREEN and you did not treat that as fine.** The reason was real: nothing tested the cut's
own line-3 reading, because the existing refusal test exercised a different thing. You added the test and
C5 went RED.

**And you bounded the claim exactly right** — that the new test pins the tool's *behaviour* to the gate's,
not that there is literally one implementation, *"which only reading the two call sites shows."* That is
the correct statement of what a behavioural test can establish, and it is the distinction this project has
had to learn more than once. **I did the reading you said was required**, and it is recorded in Amendment 2
§8. The claim and its evidence are now both on the record, from the two parties who can each supply one.

### What happens next — **corrected 2026-12-06**

**Correction, before anything else in this section.** What stood here said *"The 0.55 cut is unblocked and
it is your work, per the Roles table — the architect is `A`, you are `R`."* **The owner has ruled that it is
not yours:** *"The cut is roles of you, the architect, and me only. The dev team can help the preps but can
not do the cut itself."* (2026-12-06). Do not begin any part of the cut, and do not read the retracted
sentence as standing because it is quoted here.

**The citation was accurate about the in-tree table and wrong about the project's governance, which is
above it.** `docs/src/releasing/v0-release-cycle.md:812-817` and `docs/src/releasing/release-handoff.md:20-29`
do put `R` on the Implementer for all three cut steps, and that handoff's `Audience` line names the
implementation model. The project's role documents say otherwise, and they are the source those two are
derived from:

- `.git-exclude/rules/project-instructions-general-common.md:47` — *"Both to make schedule and to **manage
  release cycles** are the roles of the High-Capability Model. One of owner's roles is to **authorize**
  them."*
- `.git-exclude/roles/mid-capability-model-operating-instructions.md:329` — you must not *"Rewrite history,
  **publish, tag, or release** unless **explicitly assigned**"*; `:333` — you must not *"**Declare release
  readiness**; provide evidence and let the high-capability model evaluate it."*
- `.git-exclude/roles/ai-multi-agent-software-development-organization-and-workflow.md` §4 — *Produce release
  candidate* is `A` architect / `R` you; *Approve release* is `A/R` the owner; *Execute release* is
  *"A or delegated"* for the owner, with the mid-capability `R` **conditional on that delegation**, which is
  the same "explicitly assigned" the prohibition above names. **The owner has now withheld it explicitly.**

So the division is: **producing the release candidate** — builds, tiers, evidence — can be yours when
assigned; **managing the cycle and executing the cut** is the architect's, on the owner's authorisation;
**approving the release** is the owner's alone. The practice matches that: no release record since
**0.41.0** names the implementer, and of the thirteen records `0.42.0`–`0.54.0`, **ten state the architect
executed the cut** and three state nobody. **Practice is aligned with governance and the in-tree table is
not** — it is a stale claim in a live document, which is exactly the defect
`tools/fjell-consistency-check/src/closed_erratum_prose.rs` was built around: *"A stale claim in a dated
document is a record of its time; a stale claim in a live one is the defect."* **That is the architect's to
carry, not yours** — an erratum and the document change are owed, and the shape waits on the owner,
because `release-handoff.md:7-9` requires a conflict with the cycle to be escalated and not resolved in a
commit.

**The 0.55 cut is unblocked** — that part stands, and it is what this RFC was for. Entry point, the standing
instruction for every cut, for whoever the ruling puts on it:

```
docs/src/releasing/release-handoff.md
```

Four things found in this review that the cut carries. **Items 1–3 are the cut's own work, not yours**;
item 4 is yours and stays true whoever executes:

1. **The entry criteria hold.** Tree clean, both governing RFCs complete and reviewed, nothing open at
   corrections-required, and the version is decided as **0.55.0** with `Cargo.toml` still at 0.54.0 — which
   that criterion allows, because the bump is the cycle's first step.
2. **`rfc promote 0.55.0` now selects RFC-0.55-001, -002 and -004 and not -003** — the behaviour you built.
   It will still refuse until those three carry an `**Evidence:**` line, and **supplying those from real
   markers is the cut's work.** Read the printed list, not the exit status.
3. **Criterion 5 is the open question of this cut.** The tip has no green full `test-all`. If row 19
   reproduces, **record the failure and the re-run** — do not re-run until green and report only the green.
   The 0.32.0 cut recorded two failing profiles rather than inheriting 0.31.0's claim of success.
4. **§0.1.1 is now your own text.** You rewrote it; it is the instruction you will be following.

**Criterion 8 stays with the architect** either way — it is judgement, not procedure, and it is where this
same class of defect gets caught: reading `docs/src/releasing/v1-limitations.md` against a release's real
changes is what found the stale row described in the correction above.

**Nothing on any 0.55 line is owed by you.** RFC-0.55-004 is complete and accepted; if the ruling gives you
prep work it will come as its own instruction, named, and not inferred from this paragraph. **RFC-0.55-003 is
0.56's first line, has no handoff, and does not start until 0.55 ships.**
