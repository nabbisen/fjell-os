# RFC-0.55-005: The cut is the architect's, the candidate is the dev team's, and the document that says otherwise is not the source

**Status:** Proposed — awaiting owner acceptance
**Milestone:** 0.55
**Ships in:** 0.55
**Author:** architect
**Errata:** closes **E-166** if its requirements are met. E-166 is OPEN and tracked by this RFC, so
**Gate 7 refuses the 0.55 tag until this lands** — the hold the owner authorised on 2026-12-06. Nothing else.
**Touches (proposed):** `docs/src/releasing/v0-release-cycle.md` (the `## Roles` section and the sentence at
`:828`); `docs/src/releasing/release-handoff.md` (`:3`'s `Audience`, and §0 with the table it prints);
`docs/src/releasing/v1-limitations.md` (the E-039 row at `:1256-1270`);
`tools/fjell-consistency-check/src/release_records_gate.rs` and `release_records.rs` (one added assertion and
one written floor); `releases/0.55.0.md` (the new field, written at the cut); `rfcs/ERRATA.md` (E-166's
closure, the architect's).
**Not in this RFC:** any change to the twelve exit criteria, the gates, or the order of steps; any edit to a
released record (`0.42.0`–`0.54.0` stand as written); any instrument that reads `.git-exclude/`, which is not
committed; any change to DEC-002's reservation of `v1.0.0` to the owner; any re-opening of E-039, which is
CLOSED and stays closed as an account of `0.25.0`–`0.29.0`.

---

## Why this exists, in one paragraph

**Three live documents in `docs/src/releasing/` assign the release cut to the one role the project's role
instructions forbid to publish, tag or release.** The architect read that in-tree table, cited it to hand the
0.55 cut to the dev team, and the owner stopped it. The role source — `.git-exclude/roles/` and
`.git-exclude/rules/` — is **gitignored**, so the documents in the book are a restatement that nothing can
check against its source, which is why this drifted and stayed drifted. It is not only wording. **E-039's
finding — "the cut is the only work in this project nobody reviews" — is live again**: twelve consecutive
cuts (`0.30.0`–`0.41.0`) carry a cut review record and the last thirteen (`0.42.0`–`0.54.0`) carry none,
while `v1-limitations.md` publishes the correction as holding. **E-166.**

## Measured facts — each read at the file named, 2026-12-06

1. `.git-exclude/` is ignored at `.gitignore:63` and `git ls-files .git-exclude` returns **0**. No
   `consistency-check` subcheck can read the role source: the check is *a pure function of the committed
   tree* by the project's own written rule.
2. `.git-exclude/rules/project-instructions-general-common.md:47` — *"Both to make schedule and to **manage
   release cycles** are the roles of the High-Capability Model. One of owner's roles is to **authorize**
   them."*
3. `.git-exclude/roles/mid-capability-model-operating-instructions.md:329` — the dev team must not *"Rewrite
   history, **publish, tag, or release** unless **explicitly assigned**"*. `:333` — must not *"**Declare
   release readiness**; provide evidence and let the high-capability model evaluate it."* `:11` — not
   responsible for *"release strategy"*.
4. `.git-exclude/roles/ai-multi-agent-software-development-organization-and-workflow.md` §4: *Produce release
   candidate* — owner `I`, architect `A`, dev team `R`. *Prepare release recommendation* — architect `A/R`.
   *Approve release* — owner **`A/R`**, architect `C`, dev team `I`. *Execute release* — owner **"A or
   delegated"**, architect `R/C`, dev team `R`.
5. **Fact 4's last row is the only one that is conditional, and the condition is now answered.** The dev
   team's `R` for *Execute release* is the *"explicitly assigned"* of fact 3; the owner withheld it on
   2026-12-06: *"The cut is roles of you, the architect, and me only. The dev team can help the preps but can
   not do the cut itself."*
6. `docs/src/releasing/v0-release-cycle.md:812-817` puts `R` on the Implementer for *Verify exit criteria*,
   *Produce the release record* **and *Apply the tag***; `:828` reads *"**The implementer executes this
   cycle**"*.
7. **The same document's body says the opposite about the tag**: `:358` *"the tag **is** the authorization
   signal"*, `:412` *"moving a tag is the owner's act"*, `:465` *"The tag is the owner's"*, `:469` *"This
   step is the owner's, like the tag"*. `:403` makes the signature verification *"the architect at the
   cut"*.
8. `docs/src/releasing/release-handoff.md:3` is `**Audience:** implementation model`; `:20-29` reprints the
   table of fact 6 as *"a Roles table that assigns it to you"*.
9. **The same document forbids its reader the step that table assigns them.** `:454`, §5's first bullet:
   **"Do not tag, push a tag, or publish."**
10. **The handoff's body is governance-correct and only its framing is not.** §2 (`:368`) reserves exit
    criterion 8 to the architect; §6 (`:465`) requires a review request; §5 forbids tag, publish, `git add
    -A`, editing the criterion-8 documents and writing an accepted-risk statement. That is a description of
    **producing a release candidate**, which is exactly fact 4's dev-team `R` row.
11. `.git-exclude/reviewed/` holds `review-record-<version>-cut.md` for **0.30.0 through 0.41.0** — twelve
    consecutive cuts — and **none for 0.42.0 through 0.54.0**. The only later file is
    `review-record-0.50-pre-cut.md`, which is *line* work handed over: its closing section is *"Not done —
    the cut is yours"*, listing the CHANGELOG, the record, `rfc promote`, the version strings and
    `release-rehearsal` as untouched.
12. No release record since **0.41.0** names the implementer. Of the thirteen records `0.42.0`–`0.54.0`,
    **ten state the architect executed the cut** (`0.42`–`0.48`, `0.52`–`0.54`) and three state nobody
    (`0.49`, `0.50`, `0.51`).
13. `releases/0.42.0.md:296` opens a section titled **"The architect's own findings this cut, recorded"**,
    with the reason: *"a record that lists only the gates' findings and not the cutter's"* is incomplete.
    The cutter's findings are recorded by the cutter — self-supplied evidence.
14. `docs/src/releasing/v1-limitations.md:1256-1270` states *"**Corrected at 0.30.0** … The 0.30.0 cut was
    the first executed by the implementer from that handoff and reviewed by the architect like any other
    line."* True of `0.30.0`; true of none of the last thirteen.
15. E-039 is **CLOSED** in `rfcs/ERRATA.md`'s Summary table. *(No line number: the register's line numbers
    move whenever an entry is filed above them — E-166's own filing moved this row from `:11574` to `:11652`
    in the same commit that wrote this fact.)*
16. `tools/fjell-consistency-check/src/closed_erratum_prose.rs` states the governing principle and its own
    scope includes `v1-limitations.md`: *"A stale claim in a dated document is a record of its time; a stale
    claim in a live one is the defect."* Fact 14's sentence passes it, because that check nets two syntactic
    shapes and this is neither — a true account of `0.30.0`, in the present tense, with no live status word.
17. `release_records_gate.rs` already carries two **derived** floors (*"the first to name both"*, *"the first
    to carry every row"*) and a hand-written exemption list whose stale entries fail (`:141-145`).
18. `v0-release-cycle.md:597-600` records the failure mode a derived floor has: *"The one case no gate
    catches: a wholly skipped move"* — a check whose scope is derived from what exists is satisfied by
    nothing existing.

## What is actually wrong, separated

**P1 — the documents name one activity where there are three, and assign the whole of it to the wrong role.**
*Producing a release candidate*, *executing the cut*, and *approving the release* are three activities with
three different owners (fact 4). The live documents call all of it "the cut" and give it to the dev team
(facts 6, 8), then forbid the dev team half of it (fact 9).

**P2 — E-039's review gap is open, and published as closed.** For thirteen consecutive cuts the architect has
produced the candidate *and* executed the cut with no review request (facts 11, 12). The partial substitute
is the cutter recording their own findings (fact 13). `v1-limitations.md` publishes the gap as corrected
(fact 14).

**P1 and P2 have one cause, which is why E-166 is one entry.** E-039 was decided from a derived in-tree table
instead of from the role instructions, so its remedy moved the cut **to** the role governance forbids to
release. The wording defect and the live review gap are the same mistake seen twice.

## Item A — the cycle document states the three activities, and names what it is derived from

**A-R1.** Replace the `## Roles` table (`:812-817`) with one naming the three activities separately. The
`R`/`A`/`C`/`I` legend below it stays. The rows:

| Activity | Owner | Architect | Dev team |
|---|---|---|---|
| Decide a release is warranted | A | R | I |
| Produce the release candidate | I | A | R |
| Review the release candidate | I | A/R | C |
| Execute the cut (promote, record, bump, gates) | A | R | I |
| Apply the tag | A/R | see **D2** | I |
| Approve the release | **A/R** | C | I |
| Approve `v1.0.0` specifically | **A/R** | C | I |

**A-R2.** Delete the sentence at `:828`, *"The implementer executes this cycle"*. Replace it with one that
distinguishes the two: the dev team produces the candidate under `release-handoff.md` when assigned; the
architect executes the cut on the owner's authorisation; the owner approves the release.

**A-R3.** Add, immediately under the table: **this table is derived, and its source is not in this
repository.** Name the three files of facts 2–4 by path, state that `.git-exclude/` is gitignored so no
subcheck can compare them, and state the consequence in one sentence — *a conflict between this table and
those files is resolved in their favour, and reported as an erratum.* This is the only defence available
against the restatement drifting again, and this RFC does not pretend it is a mechanical one.

**A-R4.** Keep the existing `*Added 2026-09-10 …*` provenance note under the table, and add a dated note for
this change naming **E-166** and the fact that the table's *Apply the tag* row contradicted this document's
own body (fact 7) for fifteen months of releases.

**Trap, A.** `:36`'s entry-criterion note (*"Clarified 2026-09-10, while handing the cut to the
implementer (E-039)"*) is a **dated account of why that criterion was clarified** and is still true. Do not
rewrite it. Facts about the past stay; only live assignments change. The same applies to `:595`, `:688` and
`:750`, which are dated accounts of who found what.

## Item B — the handoff says what it is for

**B-R1.** `:3` becomes `**Audience:** dev team (implementation model) — the standing instruction for
**producing a release candidate**`, or wording to that effect. The point to carry: this document is not the
instruction for executing a cut, and never was — §5 forbids its reader to tag or publish (fact 9).

**B-R2.** `:1`'s title and §0's opening must stop calling the reader's work *the cut*. §0's rationale is
**kept** — the five-release drift, the three named defects (`0.27.0`, `0.28.0`, `0.29.0`), *"You are being
handed this so the cut gets reviewed like everything else"* — because that reasoning is correct and is the
reason this document exists. What changes is that it describes producing a candidate that the architect
reviews, not performing the cut.

**B-R3.** §0's reprinted table must match A-R1's rows, or be replaced by a pointer to the cycle document's
`## Roles`. **One of the two documents holds the table; the other links to it.** State which, and say why in
one line. *(Recommendation: the cycle document holds it; the handoff links. The handoff is addressed to one
role and a role table addressed to one of its rows invites exactly the misreading E-166 records.)*

**B-R4.** Add to §5 the one prohibition that follows from fact 5 and is currently absent: **do not execute the
cut, and do not treat this document as authorisation to begin one.** §5 forbids the individual acts and not
the whole, which is how the architect read the whole as assigned.

**Trap, B.** `:467`'s `*Corrected at the 0.38.0 cut …*` note names the implementer and the newly onboarded
developer. Dated account; keep it.

## Item C — `v1-limitations.md` stops publishing a correction that has not held

**C-R1.** The E-039 row (`:1256-1270`) keeps its account of `0.25.0`–`0.29.0` and of what `0.30.0` changed —
all true, all past tense. Its **present-tense claim** must go: it currently reads as *the cut is now executed
by the implementer and reviewed by the architect*, which has not described a cut since `0.41.0` (facts 11,
12, 14).

**C-R2.** The row must then state the live situation, in the form this document uses for a thing that is not
fixed: the cut has been produced and executed by the architect for thirteen consecutive releases with no
review request; the cutter records their own findings (fact 13); and **this is tracked as E-166**, not as
E-039, which is closed.

**C-R3.** `closed-erratum-prose` is in scope for this file and E-039 is CLOSED. The row must not place a live
status word nearer to `E-039` than a closure word — put the live status on **E-166** and keep E-039's mentions
in closure or past-tense form. Run the subcheck, not the eye: `cargo run -p fjell-consistency-check --
closed-erratum-prose`.

**C-R4.** `errata-limitations` requires every **ACCEPTED** erratum to be referenced from this document.
E-166 is OPEN and then CLOSED by this RFC, so it carries no such obligation — **do not add a row to satisfy a
check that is not asking.** If the owner's D1 ruling defers the remedy instead, E-166 becomes ACCEPTED and
*then* the obligation exists. State which case you are in.

## Item D — a release record says how its cut was reviewed, and the check cannot be satisfied by silence

**D-R1.** Every release record from a **written** floor of `0.55.0` carries a field naming how the cut was
reviewed — the review record's path, or, if the owner's ruling is that the architect cuts unreviewed, the
section of the record that carries the cutter's own findings. The field is one line, in the record's header
block, in the shape the other header fields use.

**D-R2.** `release_records_gate.rs` asserts it, as a third sub-assertion beside the two it has, reported in
the same one-line form with its own `NOT checked` clause — **it checks that the record says how it was
reviewed, never that the review was any good.**

**D-R3.** **The floor is written, not derived, and the reason is recorded in the source.** The two existing
floors are derived because they date conventions that predate them (fact 17); a derived floor for this field
would be *"the first record to carry it"*, which is undefined until someone carries it and therefore
satisfied by nobody ever carrying it — fact 18's failure mode, in a check written to prevent exactly the
omission it would permit. Write `0.55.0`.

**D-R4.** Demonstrate it failing: with `releases/0.55.0.md` absent the field, the subcheck must FAIL and name
the file; with it present, PASS. A control, per the standing rule: show the same run passing on a record
**below** the floor that lacks the field, so the floor is doing the work and not the field's mere absence.

**Trap, D.** Do not add the field to records `0.42.0`–`0.54.0`. Released records are never back-filled; the
floor exists so that nothing asks them.

## Decision request D1 — who produces the release candidate from here

Governance assigns it to the dev team with the architect accountable (fact 4). Practice has been the
architect doing both for thirteen cuts (facts 11, 12). The options, with costs:

- **(a) The dev team produces the candidate; the architect reviews it and then executes the cut.** What
  governance says, and what `0.30.0`–`0.41.0` demonstrated for twelve consecutive cuts. Cost: every cut is a
  two-party round trip, and `release-handoff.md`'s traps exist because that round trip found them. Benefit:
  the substantive cut work — bump, re-record, CHANGELOG, record, `rfc promote` — is checked by someone who
  did not do it. **Recommended.**
- **(b) The architect produces and executes; the dev team reviews before the tag.** Cost: fact 3 forbids the
  dev team to declare release readiness, so its review is input and cannot be the gate; and the reviewer is
  reviewing the author of its own instructions. Benefit: no handover latency.
- **(c) Status quo: the architect produces, executes, and records its own findings.** Cost: self-supplied
  evidence, against which this project has a standing rule, and E-039's finding stands unremedied. Benefit:
  none beyond convenience. **If this is the ruling, it is an accepted risk and the limitations document must
  say so in those words** — which is honest, and is the only form of (c) this RFC will write.

**The architect's recommendation is (a).** It is the only option under which a cut is reviewed by a party that
did not produce it, and it needs no new mechanism: the handoff, the review-request format and the review
record all exist and were used twelve times.

## Decision request D2 — who applies the tag

Governance makes *Approve release* the owner's `A/R` (fact 4), and the cycle document's body states four
times that the tag is the owner's act (fact 7) — while its table assigns *Apply the tag* `R` to the
implementer (fact 6) and practice is that **the architect applies it on the owner's explicit per-release
authorisation** (`0.52.0`, `0.53.0`, `0.54.0` all say so). Two readings:

- **(i) The owner applies the tag.** Matches the body and `v1.0.0`'s existing treatment under DEC-002.
- **(ii) The architect applies it, per release, only on the owner's explicit authorisation of the tag — which
  is what the last three records describe.** Matches practice; keeps the owner's act as the authorisation
  rather than the keystroke.

**No recommendation is offered.** This is release approval, which fact 4 reserves to the owner, and the
architect has been the beneficiary of reading (ii) for three releases. A-R1's table leaves the row pointing
here until it is ruled.

## What this RFC does not fix, stated plainly

- **The restatement cannot be mechanically checked against its source.** `.git-exclude/` is not committed
  (fact 1). A-R3 is a written instruction about which document wins, not an instrument. If the owner wants
  this gated, the role documents must be in the repository, and that is a decision about what the project
  publishes about itself — not one this RFC takes.
- **No gate can tell whether a review was real.** D-R2 checks that the record names a review. A named review
  record that says nothing is indistinguishable from one that found three defects. This is the same boundary
  exit criterion 8 lives on, and it is stated here for the same reason.
- **E-039 stays closed.** It is an accurate account of `0.25.0`–`0.29.0` and of what `0.30.0` built. What was
  wrong was its remedy's direction, which E-166 records; rewriting a closed entry would hide that the project
  held a wrong reading for fifteen months.
- **Nothing here changes the twelve exit criteria.** Criterion 8 remains the architect's, on submission.

## For the review request

Flag these, because each is a place this RFC could be satisfied in appearance only:

- **Any live document still assigning the cut to the dev team that this RFC did not name.** Sweep, do not
  trust the four paths in *Touches*: the grep is `-rn "implementer\|implementation model"` over
  `docs/src/`, and every hit is either a dated account (keep) or a live assignment (fix). Report the count of
  each.
- **D-R4's control.** A FAIL that would also have fired without the floor proves nothing about the floor.
- **Any sentence of A-R3 that reads as though a check enforces it.** It does not, and saying so is the
  requirement.
- **The exact wording of C-R2**, run through `closed-erratum-prose` rather than judged by eye.
