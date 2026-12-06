# Developer Handoff — RFC-0.55-005: One source for who does what

**Governing RFC:** [RFC-0.55-005](../../accepted/RFC-0.55-005-the-cut-is-the-architects-and-the-role-source-is-not-in-this-repository.md)
**Milestone:** 0.55
**Status:** inherited from the governing RFC (Accepted, 2026-12-06)
**Audience:** implementation model

---

## 0. What this is, and the correction it begins with

**On 2026-12-05 the architect ended RFC-0.55-004's round-3 review with *"The 0.55 cut is unblocked and it is
your work, per the Roles table."* That was wrong and the owner stopped it.** The retraction is in that
handoff's *"What happens next"* section (`241b08c`, refined `b3ab1f8`). The short version: the project's role
instructions — **not in this repository**, under `.git-exclude/roles/` and `.git-exclude/rules/` — make
managing the release cycle the architect's role under the owner's authorisation, and forbid you to *publish,
tag, or release unless explicitly assigned*, or to *declare release readiness*. The architect cited an in-tree
table instead of reading them.

**This RFC removes that table rather than correcting it**, and that is the shape of the work: four documents
stop asserting something this repository cannot check, and one new check makes a cut's reviewer a matter of
record.

**Read Amendment 1 as well — it was added after the RFC was accepted and before you started.** Its **Item
E** closes **E-167**, which the architect caused and found while writing *this handoff*: it was first put at
`rfcs/handoffs/RFC-0.55-005-one-source-for-who-does-what/`, every header line correct, and that tree gave
`handoff-status: PASS (105 handoffs checked)` and `consistency-check --all: PASS (37 subchecks)` while
`cargo xtask rfc promote 0.55.0 --dry-run` **refused** and named the path it expected. **The fourth instance
of E-164's class**, one level up from E-165: not a line inside the file but the name of the directory holding
it.

**Read the RFC in full before starting.** It is unusual in one way you need to know about: it carries a
section called *"What this RFC said first, and why it was replaced"*. The owner returned the first version
with *"Almost accepted. However, review them carefully with my fundamental philosophy."* The three failures
named there are the three places this work can be done in appearance only — **so that section is a map of how
to get this wrong**, and §6 below asks you to probe exactly those places.

## 1. The rulings you are working under

The owner ruled on 2026-12-06, accepting the architect's recommendations:

- **D1 = (i).** Governance stays outside the repository. **So A-R1 is a deletion with no replacement.** Do
  not add a pointer, a new page, or a "see the role documents at `<path>`" citation: a published document
  citing an uncommitted path as its authority is unusable by anyone with a fresh clone.
- **D2 = (a).** **The dev team produces the release candidate; the architect reviews it and then executes the
  cut.** So E-166 **closes** rather than becoming ACCEPTED, and neither C-R4's accepted-risk branch nor
  D-R3's `none` branch is exercised at the 0.55 cut. **D-R3 is still built** — it is the price on a future
  `none`, not a prediction. Build it and demonstrate it (D-R5), then write `**Cut review:**` with a real
  path.
- **D3 — not ruled.** Who applies the tag is still open: the architect offered no recommendation, so
  *"with your recommendations"* settled nothing here. **A-R4 therefore leaves the tag step's actor unedited.**
  Do the rest of A-R4 (the four body statements stay; they are the model for A-R2) and **stop at the wording
  of who applies it.** If you find yourself needing to write that sentence to finish an item, that is a
  finding for the review request, not a decision for you.

## 2. Order, and why this one

1. **Item A** — delete the `## Roles` section of `docs/src/releasing/v0-release-cycle.md` (`:810-837`).
   **A-R6 first**: that range contains DEC-002's `v1.0.0` reservation (`:835-837`), which must survive,
   relocated, with its *"the implementer prepares everything and stops"* clause made role-neutral. **Lift it
   out before you delete anything**, or you will delete a reservation the architect's own line count missed.
2. **Item B** — `release-handoff.md`: audience, §0's framing, remove the reprinted table (`:20-29`) with no
   pointer in its place, and add §5's missing whole-act prohibition (B-R4).
3. **Item C** — the `v1-limitations.md` E-039 row. Run `closed-erratum-prose` on it, not your eye.
4. **Item D** — the `**Cut review:**` field and its assertion in `release_records_gate.rs`, with the
   **written** floor `0.55.0` and the three failure demonstrations plus the below-floor control.
5. **Item E** (Amendment 1) — one shared derivation of a handoff's directory name from its RFC's filename,
   in `status.rs`; both of `rfc_promote.rs`'s constructions calling it; `handoff-status` asserting every
   directory under `rfcs/handoffs/` is a derived name, **with `rfcs/archive/` in the search set**.

A before B because B's removal is justified by A's; C after both because its row describes what the other two
now say; D and E last because they are the only code and the only things a mutation can be run against.
**E is independent of A–D** — take it first if you prefer starting with code; nothing in it depends on the
document work, and nothing in the document work depends on it.

## 3. The traps, each one real

1. **DEC-002 is inside the section you are deleting.** Named above, named again here. *(The architect's first
   measurement of A-R1's range would have deleted it.)*
2. **Four statements in the cycle document's body say the tag is the owner's** — `:358`, `:412`, `:465`,
   `:469`. They have been right the whole time and the deleted table contradicted them. **Do not "reconcile"
   them by editing them**; they are the model A-R2 points at.
3. **Dated accounts stay.** `v0-release-cycle.md:36`, `:595`, `:688`, `:750` and
   `release-handoff.md:467` name the implementer inside accounts of who found what, when. Those are records
   of their time and they are true. Only **live assignments** go. Every hit of
   `grep -rn "implementer\|implementation model" docs/src/` is one or the other — **classify every one and
   report both counts.**
4. **§0 of the handoff is kept, not softened.** Its rationale — the five-release drift, `0.27.0`/`0.28.0`/
   `0.29.0`'s three named defects, *"You are being handed this so the cut gets reviewed like everything
   else"* — is correct and is why that document exists. What changes is that it describes producing a
   candidate the architect reviews. **If your diff makes that section shorter or milder, you have done the
   wrong thing.**
5. **`errata-limitations` is not asking for an E-166 row.** It obliges only **ACCEPTED** errata. Under
   D2 = (a) E-166 closes, so adding a row to satisfy that check is satisfying a check that is not asking —
   C-R4. State in the review request which case you are in and why.
6. **A derived floor would make Item D vacuous.** `release_records_gate.rs` has two derived floors and they
   are right for conventions that predate them. Yours is a convention starting now: derived would mean *"the
   first record to carry the field"*, which nobody carrying it satisfies. **Write `0.55.0`**, and put the
   reason in the source so the next person does not "simplify" it.
7. **`releases/0.42.0.md`–`0.54.0.md` are not back-filled.** The floor exists so nothing asks them. A control
   in D-R5 proves the floor is what refuses, rather than the field's mere absence.
8. **The field must not be satisfiable by its author.** `**Cut review:**` is a path to a review by a party
   that did not produce the candidate, or the literal `none`. **Self-review spells itself `none`** — there is
   no third form. Probe this: point it at a section of the same record and show what the check does.
9. **`none` is priced, not forbidden.** D-R3 ties it to the accepted-risk statement that already exists
   (`v0-release-cycle.md:800-802`, *"never written unilaterally"*). You may not write such a statement
   (`release-handoff.md:459`), which is the point: the honest answer costs the owner a signature and the
   dishonest one is unavailable to you.
10. **Do not touch the twelve exit criteria, the gates, or the order of steps.** Criterion 8 stays the
    architect's, on your submission.
11. **Item E's count must not move.** `handoff-status` reports **105 handoffs checked** today and must still
    report **105** after E-R3. A number that moved means something was excluded rather than matched — most
    likely the two `archive/`-pointing handoffs of E-R5, which are correct and must stay green.
12. **Item E is one direction only.** Every handoff directory must be a derived name; **not** every RFC must
    have a handoff. RFC-0.55-003 deliberately has none and nothing in `proposed/` has one, so the symmetric
    check would be red on an honest tree — and the obvious repair for that red is an exemption list, which
    is how this class of defect keeps surviving its own fixes.
13. **Item E's one-implementation claim is established by reading, not by a test.** E-R2 asks you to read the
    two call sites and say so. A test can pin the gate's answer to the cut's; it cannot show there is one
    implementation. You made that distinction yourself in RFC-0.55-004 round 2 and it was right.

## 4. What is yours after this, and what is not

**After this lands, D2 = (a) makes producing the 0.55 release candidate yours**, under
`docs/src/releasing/release-handoff.md` as this RFC leaves it. **That is a separate instruction and it is not
this handoff** — do not begin any part of it here, and do not treat item B's edits as its authorisation
(B-R4 adds the sentence that says so). When it comes, three things are already known and will be repeated
there: `rfc promote 0.55.0` selects RFC-0.55-001, -002, -004 **and now -005**, not -003; it refuses until each
carries an `**Evidence:**` line, which is candidate work; and **criterion 5 is this cut's open question** —
the tip has no green full `test-all`, and if `v1-limitations.md` row 19 reproduces, record the failure **and**
the re-run rather than re-running until green.

**Not yours, either now or then:** executing the cut, the tag, the publish, declaring the release ready, and
exit criterion 8.

## 5. Prohibited shortcuts

- Do not write a replacement roles table, anywhere, in any form — including a list, a sentence per role in
  one place, or a pointer to the role documents' paths. A-R1 and B-R3 are deletions.
- Do not delete DEC-002's `v1.0.0` reservation (trap 1).
- Do not edit the four body statements about the tag (trap 2), or write who applies it (D3 unruled).
- Do not rewrite dated accounts to remove the word *implementer* (trap 3).
- Do not back-fill the new field into released records (trap 7).
- Do not write an accepted-risk statement under any circumstances.
- Do not begin any part of the cut or the candidate.
- Do not make `rfc promote` tolerant of a handoff directory it cannot find (Item E). Its refusal is correct
  and stays; what changes is that the gate refuses first.
- Do not add an exemption list to Item E's check (traps 11 and 12).

## 6. Review request

Standard format, in `.git-exclude/review-requests/`. Flag these, because each is where this RFC can be
satisfied in appearance only — they are the three failures of its first version, turned into probes:

- **Any new table or any surviving live assignment.** Report the classified counts from trap 3 and name
  every hit you judged a dated account, so the judgement is reviewable rather than asserted.
- **The `**Cut review:**` self-review probe** (trap 8): what the check does when the field points at the
  cutter's own section. If it passes, D-R1 is not implemented.
- **D-R5's three failures and the below-floor control**, with real output.
- **C-R2's wording as `closed-erratum-prose` judges it**, not as it reads.
- **Item E's demonstration and its control** (E-R6): a renamed directory failing the gate *and* refused by
  the cut, the two `archive/`-pointing handoffs green throughout and named, `105` before and after.
- **How you established Item E's one-implementation claim** — which call sites you read, and that no third
  construction of the path remains.
- **Anything you had to decide that D3 should have decided.** Expected, and worth more than a workaround.
