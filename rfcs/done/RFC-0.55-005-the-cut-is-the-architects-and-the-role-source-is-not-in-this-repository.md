# RFC-0.55-005: One source for who does what — the repository stops keeping its own copy, and an unreviewed cut costs the owner's signature

**Status:** Implemented (0.55.0) — accepted 2026-12-06
**Milestone:** 0.55
**Ships in:** 0.55
**Evidence:** file:tools/fjell-consistency-check/src/cut_review.rs, file:tools/fjell-consistency-check/src/handoff_status.rs, file:tools/fjell-consistency-check/src/status.rs, file:crates/fjell-tools/src/rfc_promote.rs, file:tools/fjell-consistency-check/src/release_records_gate.rs, test:tools/fjell-consistency-check/src/cut_review.rs::pointing_the_field_at_the_cutters_own_record_or_a_section_of_it_fails, test:tools/fjell-consistency-check/src/release_records_gate.rs::release_records_asks_a_record_at_the_floor_for_its_cut_review, test:tools/fjell-consistency-check/src/handoff_status.rs::check_in_fails_a_misnamed_handoff_directory_and_passes_the_derived_and_archived_ones
**Author:** architect
**Errata:** closes **E-166** and **E-167** (the latter added as **Item E** by Amendment 1, 2026-12-06, on the
owner's word). E-166 closes only if **both** of its halves are met — the restatement is gone *and* the review
gap is closed. **Documenting the gap is not closing it.** *(As accepted 2026-12-06 the owner ruled **D2 = (a)**,
so the gap is closed rather than accepted and this entry closes; the ACCEPTED fork and D-R3's `none` branch
stay specified for a future ruling, unexercised by the 0.55 cut.)* E-166 is OPEN and tracked by this RFC, so
**Gate 7 refuses the 0.55 tag until it closes** — the hold the owner authorised on 2026-12-06. Nothing else.
**Touches (proposed):** `docs/src/releasing/v0-release-cycle.md` (delete the `## Roles` section; the sentence
at `:828`; the tag step's actor); `docs/src/releasing/release-handoff.md` (`:3`'s `Audience`, §0, §5);
`docs/src/releasing/v1-limitations.md` (the E-039 row at `:1256-1270`);
`tools/fjell-consistency-check/src/release_records_gate.rs` and `release_records.rs` (one added assertion, one
written floor); `tools/fjell-consistency-check/src/status.rs` and `handoff_status.rs` and
`crates/fjell-tools/src/rfc_promote.rs` (Item E); `releases/0.55.0.md` (the new field, written at the cut); `rfcs/ERRATA.md` (E-166's
disposition, the architect's).
**Not in this RFC:** any change to the twelve exit criteria, the gates, or the order of steps; any edit to a
released record (`0.42.0`–`0.54.0` stand as written); any change to the *substance* of DEC-002's reservation of `v1.0.0` (A-R6 relocates its sentence and makes one clause role-neutral; the reservation itself is untouched); any
re-opening of E-039, which is CLOSED and stays closed as an account of `0.25.0`–`0.29.0`; any new document.

---

## Why this exists, in one paragraph

**Three live documents in `docs/src/releasing/` assign the release cut to the one role the project's role
instructions forbid to publish, tag or release.** The architect read that in-tree table, cited it to hand the
0.55 cut to the dev team, and the owner stopped it. The role source — `.git-exclude/roles/` and
`.git-exclude/rules/` — is **gitignored**, so those documents are a *copy* of an authority they cannot be
checked against. It is not only wording. **E-039's finding — "the cut is the only work in this project nobody
reviews" — is live again**: twelve consecutive cuts (`0.30.0`–`0.41.0`) carry a cut review record and the last
thirteen (`0.42.0`–`0.54.0`) carry none, while `v1-limitations.md` publishes the correction as holding.
**E-166.**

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
5. **Fact 4's last row is the only conditional one, and the condition is now answered.** The dev team's `R`
   for *Execute release* is the *"explicitly assigned"* of fact 3; the owner withheld it on 2026-12-06:
   *"The cut is roles of you, the architect, and me only. The dev team can help the preps but can not do the
   cut itself."*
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
    -A`, editing the criterion-8 documents, and writing an accepted-risk statement. That describes
    **producing a release candidate** — exactly fact 4's dev-team `R` row.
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
    move whenever an entry is filed above them — E-166's own filing moved this row from `:11574` to
    `:11652` in the same commit that wrote this fact.)*
16. `tools/fjell-consistency-check/src/closed_erratum_prose.rs` states the governing principle and its scope
    includes `v1-limitations.md`: *"A stale claim in a dated document is a record of its time; a stale claim
    in a live one is the defect."* Fact 14's sentence passes it, because that check nets two syntactic
    shapes and this is neither — a true account of `0.30.0`, in the present tense, with no live status word.
17. `release_records_gate.rs` already carries two **derived** floors (*"the first to name both"*, *"the first
    to carry every row"*) and a hand-written exemption list whose stale entries fail (`:141-145`).
18. `v0-release-cycle.md:597-600` records the failure mode a derived floor has: *"The one case no gate
    catches: a wholly skipped move"* — a check whose scope is derived from what exists is satisfied by
    nothing existing.
19. **The project already has machinery for a block the owner chooses to accept.**
    `v0-release-cycle.md:800-802`: a release record carries *"an accepted-risk statement, **if and only if** a
    gate that should block did not pass **and the owner explicitly accepted the risk** — never written
    unilaterally to paper over a red gate"*. `release-handoff.md:459` forbids the dev team to write one *"on
    your own judgement"*.
20. `docs/src/` already names `.git-exclude/` paths in **7 places across 4 files**
    (`releasing/reproducibility.md`, `releasing/release-handoff.md`, `releasing/v1-limitations.md`,
    `assurance/documentation-structure-audit.md`). So a published document *mentioning* an uncommitted path
    is an existing pattern; what would be new is a published document citing one as the **authority** for an
    assignment it restates.

## What is actually wrong, separated

**P1 — authority over who does what is duplicated, and the copy cannot be checked.** The role assignment
exists in the uncommitted role documents (facts 2–4) *and* as a table in two published documents (facts 6, 8)
that no instrument can reconcile with it (fact 1). The copy drifted, contradicted its own documents' bodies
(facts 7, 9), and was then cited against its own source.

**P2 — E-039's review gap is open, and published as closed.** For thirteen consecutive cuts the architect has
produced the candidate *and* executed the cut with no review request (facts 11, 12). The partial substitute is
the cutter recording their own findings (fact 13). `v1-limitations.md` publishes the gap as corrected
(fact 14).

**P1 and P2 have one cause, which is why E-166 is one entry.** E-039 was decided from the derived in-tree
table instead of from the role instructions, so its remedy moved the cut **to** the role governance forbids
to release. The wording defect and the live review gap are the same mistake seen twice.

## What this RFC said first, and why it was replaced

The first version of this document was written, committed as `b957b61`, and sent for acceptance. The owner
answered *"Almost accepted. However, review them carefully with my fundamental philosophy."* Re-read against
**"finally clean, safe and secure, and robust and sophisticated design"** and **"APIs and UI/UX for users not
to be confused or misunderstand"**, it failed in three linked places — each the same shape: it kept the
convenient structure and wrote prose around it.

1. **It rewrote the table instead of removing it.** Its A-R1 specified a *new* seven-row roles table in the
   cycle document — a second copy of the fact that had just drifted — and its A-R3 added a paragraph saying
   the copy is derived, its source is not in this repository, and *"this RFC does not pretend it is a
   mechanical one"*. **A duplicate with a note asking the reader to trust it is the workaround, and the
   note was the admission.** Worse, the same version wrote, in its own non-goals, *"If the owner wants this
   gated, the role documents must be in the repository … not one this RFC takes"* — naming the clean
   design and declining it in one sentence. A roles table that exists twice, in different words, with a
   third copy outside the repository, is also precisely the API the owner's second sentence forbids: a
   reader has three places to look and no rule for which wins beyond a paragraph's say-so.
2. **Its new instrument was satisfiable by the thing it was checking.** Its D-R1 required a release record
   to name *"how the cut was reviewed — the review record's path, **or**, if the owner's ruling is that the
   architect cuts unreviewed, the section of the record that carries the cutter's own findings"*. That
   second branch lets the cut's own author satisfy a review field by pointing at their own notes. It is the
   exact shape this project filed and fixed before — *a check passing on evidence it supplies itself* — in
   the one requirement written to stop the defect recurring.
3. **It let "CLOSED" mean "written down".** Its header said this RFC closes E-166 *"if its requirements are
   met"*, where the requirements were four document edits and one check. Under that wording the register
   would read `CLOSED` while the unreviewed cut continued — the symptom's paperwork filed, the finding
   intact.

What follows replaces all three. **Nothing in the diagnosis changed**; the facts above are as first measured.

## Item A — the repository keeps no copy of who does what

**A-R1. Delete the `## Roles` section of `docs/src/releasing/v0-release-cycle.md` (`:810-837`), table and
all. Do not write a replacement table anywhere — not in this document, not in the handoff, not in a new
page.** There is one authority for role assignment and it is not in this repository; a repository copy has no
way to be right and has now twice been wrong.

**A-R2.** In its place, one short paragraph: role and authority assignment for this project is governed
outside the repository; this document describes **the procedure**, not who is entitled to run it; and where a
step's actor is part of the procedure's safety, the step says so **at the step**. Name no `.git-exclude/`
path as the authority — fact 20's existing mentions are references to working files, and citing an
uncommitted path as the source of a published rule would leave every reader of a fresh clone unable to check
it.

**A-R3.** Delete `:828`'s *"The implementer executes this cycle"*. Nothing replaces it: with A-R1 done, the
document no longer makes that kind of statement.

**A-R4.** The four body statements of fact 7 — the tag is the owner's — **stay, and are the model for A-R2's
"at the step"**. They have been right the whole time. Resolve them against practice per **D3** and state the
outcome at the tag step, in the imperative the rest of the procedure uses.

**A-R5.** A dated note in the document's usual form, naming **E-166**: what the table said, that it
contradicted this document's own body about the tag from the day it was added, and that it was removed
rather than corrected. One sentence on why: *a derived copy of an authority this repository cannot read is
not maintainable, and the drift was found by the owner, not by any instrument here.*

**A-R6. The `v1.0.0` paragraph inside that section must survive the deletion.** `:835-837` is **DEC-002's
reservation**, not a table row: *"`v1.0.0` remains under explicit owner publication control (DEC-002) … the
owner alone applies that specific tag, cycle or no cycle."* Relocate it, intact in substance, to where this
document speaks about applying the tag — **but its clause *"the implementer prepares everything and stops"*
names a role and must become role-neutral** (*everything is prepared, and the owner alone applies that tag*),
because under D2 it is not settled who prepares. Deleting a section wholesale is how a reservation gets lost;
this one is named so that cannot happen quietly. *(Found while measuring the section's line range for A-R1 —
the first count of this RFC's own requirement would have deleted it.)*

**Trap, A.** `:36`'s entry-criterion note (*"Clarified 2026-09-10, while handing the cut to the implementer
(E-039)"*) is a **dated account of why that criterion was clarified** and is still true. Do not rewrite it.
Same for `:595`, `:688`, `:750`. Facts about the past stay; only live assignments go.

## Item B — the handoff says what it is for, and prints no table

**B-R1.** `:3` becomes `**Audience:** dev team (implementation model) — the standing instruction for
**producing a release candidate**`, or wording to that effect. The point to carry: this document is not the
instruction for executing a cut and never was — §5 has always forbidden its reader to tag or publish
(fact 9).

**B-R2.** `:1`'s title and §0's opening stop calling the reader's work *the cut*. §0's **rationale is kept** —
the five-release drift, the three named defects (`0.27.0`, `0.28.0`, `0.29.0`), *"You are being handed this so
the cut gets reviewed like everything else"* — because that reasoning is correct and is why this document
exists. What changes is that it describes producing a candidate the architect reviews.

**B-R3. Remove the reprinted Roles table at `:20-29` and put no table and no pointer-to-a-table in its
place.** State the one thing the reader needs, as a constraint on them: *you produce a candidate; you do not
execute the cut, tag, publish, or declare the release ready.* Per A-R1 there is no in-repository table to
point at, and a pointer would re-create the problem one indirection away.

**B-R4.** Add to §5 the prohibition that follows from fact 5 and is absent today: **do not execute the cut,
and do not treat this document as authorisation to begin one.** §5 forbids the individual acts and not the
whole, which is how the architect read the whole as assigned.

**Trap, B.** `:467`'s `*Corrected at the 0.38.0 cut …*` note names the implementer and the newly onboarded
developer. Dated account; keep it.

## Item C — `v1-limitations.md` stops publishing a correction that has not held

**C-R1.** The E-039 row (`:1256-1270`) keeps its account of `0.25.0`–`0.29.0` and of what `0.30.0` changed —
all true, all past tense. Its **present-tense claim** goes: it reads today as *the cut is now executed by the
implementer and reviewed by the architect*, which has described no cut since `0.41.0` (facts 11, 12, 14).

**C-R2.** The row then states the live situation: the candidate has been produced and the cut executed by the
architect for thirteen consecutive releases with no review request; the cutter records their own findings
(fact 13); **tracked as E-166**, not as E-039, which is closed.

**C-R3.** `closed-erratum-prose` is in scope for this file and E-039 is CLOSED. The row must not place a live
status word nearer to `E-039` than a closure word — the live status goes on **E-166**, and E-039's mentions
stay in closure or past-tense form. Run the subcheck, not the eye:
`cargo run -p fjell-consistency-check -- closed-erratum-prose`.

**C-R4.** If D2's ruling is **(c)**, this row is also where the accepted risk is stated in the owner's own
terms, and E-166 becomes **ACCEPTED** rather than CLOSED — at which point `errata-limitations` *does* require
it to be referenced from this document. If D2 is (a) or (b), E-166 closes and that obligation never exists:
**do not add a row to satisfy a check that is not asking.** State which case you are in, in the review
request.

## Item D — a release record names its cut's reviewer, and `none` costs the owner's signature

**D-R1.** Every release record from a **written** floor of `0.55.0` carries one header field,
`**Cut review:**`, whose value is either

- **a path** to the review record of this cut, written by a party that did **not** produce the candidate, or
- the literal **`none`**, followed by the reason.

**There is no third form, and self-review is not a path.** A section of the same record, written by the same
author, is `none` — if that is what happened, the field says `none`, because the field exists to make the
state legible, not to be satisfiable.

**D-R2.** `release_records_gate.rs` asserts the field's presence from the floor, as a third sub-assertion
beside the two it has, in the same one-line report shape, with its own `NOT checked:` clause — **it checks
that the record names a reviewer, never that the review found anything, and it cannot verify that the named
party is independent.** Say both in the output.

**D-R3. `none` requires the owner's accepted-risk statement in the same record, under the rule that already
exists** (fact 19): an unreviewed cut is a block the owner may accept and nobody else may wave through. The
check requires that when the field is `none`, the record's accepted-risk statement is present and names this
field. Consequence, deliberately: a standing practice of unreviewed cuts costs the owner an explicit
signature **every release**, which is the honest price, and `release-handoff.md:459`'s existing prohibition
means the dev team can never supply it.

**D-R4. The floor is written, not derived, and the reason goes in the source.** The two existing floors are
derived because they date conventions that predate them (fact 17); a derived floor here would be *"the first
record to carry the field"* — undefined until someone carries it, therefore satisfied by nobody ever carrying
it. That is fact 18's failure mode inside the one requirement written to prevent an omission. Write `0.55.0`.

**D-R5.** Demonstrate it failing, three ways, with the output in the review request: field absent → FAIL
naming the file; field `none` with no accepted-risk statement → FAIL; both present → PASS. **And one
control**: the same run must stay green against a record **below** the floor that lacks the field, so the
floor is doing the work rather than the field's mere absence.

**Trap, D.** Do not add the field to `0.42.0`–`0.54.0`. Released records are never back-filled; the floor
exists so nothing asks them.

## Decision request D1 — does the project publish its own governance? **RULED: (i)**

**The owner ruled (i) on 2026-12-06**, accepting the architect's recommendation: governance stays outside the
repository, A-R1 stands as written, and the repository asserts nothing about role assignment that it cannot
check. **(ii) is not refused, only not taken now** — it remains available as its own disclosure decision, and
A-R1's removal of the copy is what keeps a third version from appearing if it is ever taken.

A-R1 removes the copy. That leaves one source, outside the repository, which no instrument can read — honest,
and still not checkable. The only design in which this is **mechanically** sound is one where the role
documents are **committed**, because then one document is the source and a subcheck can read it.

- **(i) Keep governance outside the repository.** A-R1 stands as written: one authority, no copy, no
  instrument, and the defence is that nothing in here claims to know. **Recommended for 0.55** — it is
  strictly better than today and needs no disclosure decision.
- **(ii) Commit the role and rule documents** (as their own pages, not folded into the release docs). One
  source, published, readable by an instrument; drift becomes detectable instead of merely discouraged.
  **This is a decision about what the project discloses about how it is built, which is the owner's alone**,
  and it is not a prerequisite for anything else here.

If (ii) is ever taken, the follow-on is a subcheck that reads the committed source — and A-R1 having removed
the copy is what makes that possible without a third version appearing.

## Decision request D2 — who produces the release candidate. **RULED: (a)**

**The owner ruled (a) on 2026-12-06**, accepting the architect's recommendation: **the dev team produces the
release candidate; the architect reviews it and then executes the cut.** This closes E-166's P2 rather than
accepting it, so **E-166 closes — it does not become ACCEPTED**, and C-R4's accepted-risk branch and D-R3's
`none` branch are **not exercised by the 0.55 cut**. D-R3 is still built: it is the price on a future `none`,
not a prediction that one is coming.

Governance assigns it to the dev team with the architect accountable (fact 4). Practice has been the architect
doing both for thirteen cuts (facts 11, 12).

- **(a) The dev team produces the candidate; the architect reviews it, then executes the cut.** What
  governance says, and what `0.30.0`–`0.41.0` demonstrated twelve times. Cost: a two-party round trip per
  cut — and `release-handoff.md`'s seven traps exist *because* that round trip found them. Benefit: the
  substantive work — bump, re-record, CHANGELOG, record, `rfc promote` — is checked by someone who did not do
  it. E-166's P2 closes. **Recommended.**
- **(b) The architect produces and executes; the dev team reviews before the tag.** Cost: fact 3 forbids the
  dev team to declare release readiness, so its review is input and cannot be the gate; and it would be
  reviewing the author of its own instructions. Benefit: no handover latency. P2 narrows but does not close.
- **(c) The architect produces, executes, and no one reviews.** Then **D-R3 applies every release**: the
  record says `**Cut review:** none`, with the owner's accepted-risk statement beside it, and E-166 is
  **ACCEPTED**, not closed. This option is not forbidden — it is **priced**, by the project's own existing
  rule for a block the owner chooses to accept. That is the difference between an accepted risk and a
  workaround.

**The architect's recommendation is (a)**: the only option where a cut is checked by a party that did not
produce it, and it needs no new mechanism — handoff, review-request format and review record all exist and
were used twelve times.

## Decision request D3 — who applies the tag. **NOT RULED**

**Still open as of 2026-12-06.** The owner's acceptance was *"Accepted with your recommendations"*, and **the
architect offered no recommendation here** — deliberately, because this is release approval and the architect
has been the beneficiary of reading (ii) for three releases. So nothing was ruled, and **A-R4 leaves the tag
step unedited until it is.** This blocks no other requirement in this RFC and does not block producing the
0.55 candidate; it must be answered **before the 0.55 tag is applied**.

Governance makes *Approve release* the owner's `A/R` (fact 4); the cycle document's body says four times that
the tag is the owner's act (fact 7); the deleted table said the implementer (fact 6); and practice for the
last three releases is that **the architect applies it on the owner's explicit per-release authorisation**.

- **(i) The owner applies the tag.** Matches the body and `v1.0.0`'s treatment under DEC-002.
- **(ii) The architect applies it, per release, only on the owner's explicit authorisation of the tag** —
  what `0.52.0`, `0.53.0` and `0.54.0` each record. Keeps the owner's act as the authorisation rather than
  the keystroke.

**No recommendation.** This is release approval, reserved to the owner by fact 4, and the architect has been
the beneficiary of reading (ii) for three releases. A-R4 writes the ruling at the tag step; until it is ruled,
that step is not edited.

## What this RFC does not fix, stated plainly

- **Under D1 = (i) there is still no instrument.** A-R1 removes the wrong copy; it does not create a right
  one. What changes is that the repository stops asserting something it cannot check — which is the whole of
  what it can honestly do while the source is uncommitted.
- **No gate can tell whether a review was real.** D-R2 checks that a record names a reviewer and a path. A
  named review record that found nothing is indistinguishable from one that found three defects. Same
  boundary exit criterion 8 lives on, stated for the same reason.
- **D-R2 cannot verify independence.** It can refuse self-review only in the form the field takes; an author
  who names a confederate's path passes. The price in D-R3 is what makes the honest answer cheaper than the
  dishonest one, not a proof.
- **E-039 stays closed.** It is an accurate account of `0.25.0`–`0.29.0` and of what `0.30.0` built. Its
  *remedy's direction* was wrong, which is E-166's; rewriting a closed entry would hide that the project held
  a wrong reading from 2026-09-10 until 2026-12-06. *(Corrected 2026-12-06, at the review of this RFC's own
  implementation: **“fifteen months” stood here twice and was not measured — unsupported by anything in the
  tree.** The table was added 2026-09-10 by its own dated note, so the span is just under three months and
  twenty-five releases, `0.30.0` through `0.54.0`. The implementer declined to carry the figure into the
  document and said so; the architect's own standing rule is to name the command or re-measure the file
  rather than restate a figure from prose.)*
- **Nothing here changes the twelve exit criteria.** Criterion 8 remains the architect's, on submission.

## For the review request

Each of these is a place this RFC could be satisfied in appearance only:

- **Any live document still assigning the cut, or any role, to the dev team that this RFC did not name.**
  Sweep; do not trust the three paths in *Touches*. `grep -rn "implementer\|implementation model" docs/src/`
  — every hit is either a dated account (keep) or a live assignment (fix). **Report the count of each**, and
  name any hit you judged a dated account.
- **Any new table.** A-R1 and B-R3 forbid a replacement. If one appeared in a different file, the item is not
  done.
- **D-R5's control.** A FAIL that would also fire without the floor proves nothing about the floor.
- **The exact wording of C-R2**, run through `closed-erratum-prose` rather than judged by eye.
- **Whether `**Cut review:**` can be satisfied by anything the cutter wrote.** Try it: point the field at a
  section of the same record and show what the check does. If it passes, D-R1 is not implemented.

---

## Amendment 1 — Item E (2026-12-06, on the owner's word)

**Added after acceptance, before implementation began.** While writing this RFC's own handoff the architect
put it at `rfcs/handoffs/RFC-0.55-005-one-source-for-who-does-what/implementation-handoff.md`, with every
header line correct. That tree gave **`handoff-status: PASS (105 handoffs checked)`** and
**`consistency-check --all: PASS (37 subchecks)`** while **`cargo xtask rfc promote 0.55.0 --dry-run`
refused**, naming the path it expected. **E-167** — the fourth instance of E-164's class, and the first
violation of this rule in the project's history was the architect's own, on the day after E-165 recorded that
E-164 *"had named lines instead of naming the class"*.

It is added here rather than deferred because this RFC's Item D already changes
`tools/fjell-consistency-check/`, the remedy is one function and one assertion, and an OPEN erratum holds
the 0.55 tag either way.

### Item E — the handoff path is derived in one place, and the gate reads what the cut reads

**E-R1.** One function in `tools/fjell-consistency-check/src/status.rs`, beside
`accepted_handoff_governing_line_ok` (B-R5's), that derives a handoff's directory name — and, if useful, its
full path — **from an RFC's filename**. That derivation then exists **once in the tree**. It exists three
times today, measured: `crates/fjell-tools/src/rfc_promote.rs:559` (`format!("{HANDOFFS_DIR}/{stem}/…")`),
`:805-808` (`root.join(HANDOFFS_DIR).join(&stem).join(…)`), and **nowhere in the gate, which never derives
it at all** — the asymmetry that makes the directory name invisible to every check.

**E-R2.** `rfc_promote.rs` calls that function at **both** of its sites, and no third construction of the
path remains anywhere. **Establish this by reading the call sites and say that is how you established it:**
a behavioural test can pin the gate's answer to the cut's, but it cannot show there is one implementation.
That distinction is round 2 of RFC-0.55-004's, stated by the implementer and correct.

**E-R3.** `handoff-status` asserts, **through that same function**: every directory under `rfcs/handoffs/`
is the derived handoff directory of an RFC file in `rfcs/proposed/`, `rfcs/accepted/`, `rfcs/done/` **or
`rfcs/archive/`**. Report the count in the subcheck's one-line output, with its own `NOT checked:` clause.

**E-R4. One direction only, and the reason is itself a requirement.** Do **not** assert the converse — that
every RFC has a handoff. RFC-0.55-003 deliberately has none, and nothing in `proposed/` has one. `rfc
promote` already requires a handoff **for the RFCs it promotes**, which is the right place for that rule and
where it stays. A symmetric check would be red on an honest tree and would be "fixed" with an exemption
list.

**E-R5. `rfcs/archive/` belongs in the search set, and including it is not an exemption.** Two handoff
directories — `RFC-0.26-002-abdd-path-synchronisation` and `RFC-0.26-003-ipc-blocked-recv-rendezvous` —
have line 3 pointing into `../../archive/` (both superseded by RFC-0.26-004). **Measured 2026-12-06: with
`archive/` in the set, 0 of 105 directories are unmatched; without it, 2.** If the check needs a named
exemption for those two, it is the wrong check — they are correctly named handoffs of correctly archived
RFCs.

**E-R6.** Demonstrate it, and restore: rename one handoff directory; show **`handoff-status: FAIL`** naming
it and `consistency-check --all` failing; show `rfc promote 0.55.0 --dry-run` refusing the same file; restore
and show both green. **Control, in the same output:** the two `archive/`-pointing handoffs of E-R5 stay green
throughout, named.

**Trap, E.** `handoff-status` reports **105 handoffs checked** today and must still report **105** after
E-R3. A number that moved means something was excluded rather than matched.

**What Item E does not do.** It does not check any other folder's naming, does not touch the handoff's
contents rules (E-165 closed those), and does not make `rfc promote` tolerant of a name it cannot find —
the cut's refusal is correct and stays. What changes is that the gate refuses first.

---

## Amendment 2 — two corrections to Item D, from its own review (2026-12-06)

Items A, B, C and E were accepted as built at round 1. Item D works and its demonstrations are real; two
requirements were missing from D-R1 and are added here.

### D-R7 — "self-review is not a path" must hold for every spelling of the same file

`cut_review.rs`'s `names_own_record` **filters** `.` and `..` out of the value's components and compares the
last two. Filtering is not normalising, and two spellings of this record's own file therefore pass.
**Measured by the architect on the real binary, in a scratch tree of exactly the files `release-records`
reads, with `releases/0.55.0.md` present:**

| `**Cut review:**` value | Result |
|---|---|
| `releases/0.55.0.md` | FAIL — *"is this record's own file"* |
| `./releases/0.55.0.md` | FAIL — same |
| `0.55.0.md` | FAIL — same |
| `docs/../releases/0.55.0.md` | FAIL — same |
| **`releases//0.55.0.md`** | **PASS** |
| **`releases/x/../0.55.0.md`** | **PASS** |

**The tell is that the function is accidentally right on `docs/../` and wrong on `releases/x/../`** — one
`..` leaves the two trailing components intact and the other does not. That is the signature of filtering
rather than resolving, and it means the one guarantee D-R1 exists for — *the cutter cannot satisfy this field
with their own record* — is defeated by one extra character.

**Requirement: refuse the shape rather than normalise it.** A review record's path has no legitimate need of
an empty component or a `..` component, so the value's form rule gains: **no empty path segment and no `..`
segment** (a leading or interior `.` stays allowed and ignored, so `./releases/…` keeps its precise
own-record message). Then there is no normaliser to get wrong and nothing to resolve. If you judge that some
legitimate value needs `..`, say so instead and normalise properly — popping the previous component, not
dropping the token — but the architect's reading is that nothing does.

**Both spellings above become tests**, and the mutation campaign gains a row: **the segment rule reverted to
the filter** must be RED with a named failing test.

### D-R8 — who writes the field, and when

**Nobody is told, and as written the wrong party is asked.** `release-handoff.md:440` puts item 13 in the list
the **dev team** produces, and under D2 = (a) the review the field names does not exist until after they
submit. So the document asks them to name a review that has not happened — the E-163 shape: *the refusal
lists what to supply, and supplying it passes every gate.* They did not do it, and said in their review request
that they wrote no record at all; the invitation is still in the document.

**Requirement.** Both places that specify the field say who fills it and when:

- **`release-handoff.md` §4 item 13:** this line is **not yours**. Leave it absent, do not invent a path, and
  expect `release-records` to refuse a drafted record until the cut fills it — the same shape as `rfc promote`
  refusing until an `**Evidence:**` line exists, which is cut work and not candidate work.
- **`v0-release-cycle.md`'s required-artifacts entry:** the field is written when the review it names exists,
  by whoever finalises the record at the cut.

**Precedent, and the model for the wording:** `release-handoff.md:258` already says *"The architect replaces
that section after tagging"* for the tag-and-publish section. A record field filled later by another party is
an established shape in this document, not a new one.

**Not in this amendment:** who that party is in general — that is D3's neighbourhood and D3 is unruled. The
wording must say *"not the candidate's producer, at the cut"* without naming a role that D3 has not settled.

---

## Amendment 3 — D-R9, from the implementer's escalation at round 2 (2026-12-06)

D-R7 and D-R8 are accepted as built. The implementer then raised a consequence of D-R8 and **declined to fix
it**, correctly, on the ground that it is a procedure rule and inventing one is not theirs:

> Item 13 now tells the dev team that a drafted record will be **refused** by `release-records`. That subcheck
> is part of **Gate 12**, and §4 item 3 requires *"the full `release-rehearsal` gate table, all 12 rows"* in
> the record. So a candidate's gate table will show **Gate 12 red for exactly this line**, and nothing in
> either document says that red is expected and what to write about it.

**They are right that the gap is real, and wrong only in thinking a new rule is needed.** The document already
has the mechanism, in two places:

- **`release-handoff.md` §1 step 12** — *"Re-run exit criterion 6 after the record is committed. The record's
  own commit is what makes the milestone count as shipped to `errata-tracking`, so an erratum tracked to this
  milestone and still ACCEPTED turns Gate 12 red only after step 11. A gate run taken at step 9 cannot see
  that."* **Gate 12's verdict already changes with the record's own content**, and the procedure already
  answers that with a post-record re-run. The cut-review line is the same phenomenon in the other direction:
  red before the field is filled, green after.
- **The same step's parenthetical** — *"If it fires, report it; do not close the erratum yourself"* — is
  already the sanctioned response to a correct refusal, and §5 uses the same shape for `errata-tracking`.

### D-R9 — name the existing mechanism; add no new rule

**Two sentences, in text that already exists:**

1. **`release-handoff.md` §1 step 12** gains the cut-review case beside the errata case: `release-records`
   refuses a record whose `**Cut review:**` line is absent, so **Gate 12 is red until the field is filled and
   the re-run this step already requires is what the record carries.** Keep the existing errata sentence as it
   stands.
2. **`release-handoff.md` §4 item 13** gains, after *"Expect `release-records` to refuse a drafted
   record…"*: while the line is absent **Gate 12 is red for that reason only — report it in the review
   request, as a correct refusal.** It is **never** an accepted-risk statement's business (item 7), and the
   table the shipped record carries comes from the post-record re-run of criterion 6 (§1 step 12), after the
   field exists.

**The ordering claim must be true before it is written, so check it:** that §1's step numbering still puts the
record's commit before step 12's re-run, and that nothing else in §1 takes the gate table earlier and calls it
final. If the order does not support the sentence, **say so instead of writing it** — that is the same reading
the 0.30.0 cut did when it found step 12 was needed at all.

**I checked the ordering claim before requiring it, and it holds** — `release-handoff.md` step 11 states the
working order in its own words: *"cut commits → push → steps 13–15 → this record → step 12 → the clean
clone"*, found by the 0.32.0 cut. So the record precedes step 12's re-run, and step 9's *"Exit criteria
1–7, capturing real command output for the record"* is the earlier run whose table cannot be final. **Confirm
it yourself anyway** rather than taking this paragraph for the measurement: it is the sentence's only
support.

**Why this is a requirement rather than two sentences the architect writes.** The architect's edits to these
documents land unreviewed, which is the defect this RFC exists to correct (E-166, P2). Writing them here and
having them reviewed is the RFC's own principle applied to itself; doing otherwise would be the thing being
fixed.

**Not in this amendment:** any change to the gate table's required contents, to item 7, or to what a red gate
means anywhere else. Nothing becomes an *exception*: the red is correct, is reported, and is gone before the
record ships.

---

## Amendment 4 — D-R10, from a false instruction the tree itself supplied (2026-12-07)

D-R9 is accepted as built. One loose end, and it is the last requirement of this RFC.

**What happened.** The implementer's round-3 request opens by reporting a message they were given:
`Reviewed: .git-exclude/reviewed/review-record-0.55.0-cut.md`. **No such file exists** — `.git-exclude/reviewed/`
holds this RFC's two review records and no `0.55.0-cut` record, and no cut has begun. **They wrote it
nowhere** — not into a record, a test, or their request as a claim — said plainly that it is the shape of a
`**Cut review:**` value and therefore not theirs to write under item 13, and asked. That is the correct
handling, and it is the behaviour Item D exists to make possible: *a plausible path offered under pressure
was refused because the document says who may write one.*

**Where the string came from: this tree.** It is the test fixture at
`tools/fjell-consistency-check/src/cut_review.rs:271` and
`tools/fjell-consistency-check/src/release_records_gate.rs:280` — `**Cut review:**
.git-exclude/reviewed/review-record-0.55.0-cut.md` — the *passing* example of a well-formed review path, and
it reads exactly like a real artefact of the cut now pending. A fixture indistinguishable from the thing it
stands for became an instruction once.

### D-R10 — a fixture that cannot be mistaken for the artefact

**Both literals become obviously fictitious** — a name no real review record would carry, in the shape the
module already uses elsewhere (`cut_review.rs`'s accepted-risk fixture is labelled `TEST FIXTURE ONLY`).
The value must still be a *valid* path by the form rule, since that is what the test asserts, so change the
name and not the shape. Any later fixture in these modules follows the same habit.

**This is the whole of it: two string literals and no behaviour change.** It is a requirement rather than a
note because the hazard already fired, and the project's bar counts a surface that can be misread as a
defect, not as polish. **If you judge that a labelled comment beside the existing literal is better than
renaming it, do that instead and say why** — the requirement is that the fixture cannot be read as the
artefact, not the particular spelling.

**Not in this amendment:** any change to what the form rule accepts, to the tests' assertions, or to the
`TEST FIXTURE ONLY` accepted-risk fixture, which is already labelled. No erratum is filed: nothing in the
tree is wrong, and the register is not the place for a hazard that produced no defect in it.
