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

---

## Round 2 — the architect's review of round 1 (2026-12-06)

Request: `.git-exclude/review-requests/review-request-0.55-005.md`. Tip `2642f96`
(`1732381` · `c51172d` · `92f652e` · `1ced266` · `2642f96`). Verified at the tree, not from the request:
`consistency-check --all` **PASS (37 subchecks)**, `fjell-consistency-check` **270 + 325** tests, `fjell-tools`
**336** unit tests (plus 10 in three integration binaries — your 336 is the figure you named and it is right),
book builds, tree clean.

### Accepted: A, B, C and E

**Item E is right, and I established the one-implementation claim the way E-R2 asked** — by reading, and by
sweeping wider than the two files you named: `/usr/bin/grep -rn "handoffs" --include="*.rs"` over `crates/`,
`tools/` and `xtask` shows the path built only in `status.rs`; every other hit is a `BTreeMap` key, a message
or a test fixture (`rfc_promote.rs:1771`). The private `HANDOFFS_DIR` and the two `let stem` constructions are
gone.

**And I ran my own control on a different handoff than you used — an `archive/`-pointing one**, which tests
E-R5 and E-R3 together. Renaming `rfcs/handoffs/RFC-0.26-002-abdd-path-synchronisation` to
`…-abdd-path-sync` gave **`handoff-status: FAIL`** naming the directory and the whole check FAIL, while
`rfc promote 0.55.0 --dry-run` was **unaffected** — 0.26 is not what this version promotes. **That is the
stronger result and it is worth stating: the gate now refuses a misnamed directory the cut would never
reach**, because the cut only looks at what it promotes. Restored; `PASS (105 handoffs checked; 105 handoff
directories)`.

**Item A**: the table is gone with no replacement, DEC-002's reservation was lifted out first and is
role-neutral (A-R6), and the dated note says what it said and that it contradicted the body — **without
carrying a duration figure, which was right of you** (see *My error* below). **Item B**: §0's rationale is
intact, the table and its legend are gone with no pointer, and §5's new bullet names the whole act rather
than three acts. **Item C**: the present-tense claim is gone, the live situation is stated against E-166, and
you ran `closed-erratum-prose` **with a failing control** rather than reading the row — which is the standard.

### Your two open questions, ruled

1. **`release-handoff.md:3`, `**Audience:** dev team (implementation model)` — keep it.** It names the
   document's reader, which a document must do; it assigns no step, and §5 now forbids the whole act. E-166
   was about an *assignment* restated from an authority this repository cannot read, not about the role's
   name appearing.
2. **`v0-release-cycle.md:595` — leave it.** *"poor as the record that gets handed to an implementer"* is a
   true statement about a handoff being handed to an implementer, which is still what happens. Not a cut
   assignment, so not in scope. Your instinct to ask rather than edit was right.

### My error, which you caught

**The RFC said the table stood for *"fifteen months"*, twice, and I never measured it.** Nothing in the tree
supports it: the table's own dated note says 2026-09-10, so the span is just under **three months** and
**twenty-five releases** (`0.30.0`–`0.54.0`, re-counted in `releases/`). You declined to carry the figure into
the document and said why. Corrected in the RFC with the correction recorded, not quietly replaced — and it is
my own standing rule that was broken: name the command or re-measure the file, never restate a figure from
prose.

### Corrections required — Item D only, both in Amendment 2

**D-R7. `names_own_record` filters `.` and `..` instead of resolving them, and two spellings of this record's
own file pass.** Measured on the real binary in my own scratch tree:

| value | result |
|---|---|
| `releases/0.55.0.md`, `./releases/0.55.0.md`, `0.55.0.md`, `docs/../releases/0.55.0.md` | FAIL, correctly |
| **`releases//0.55.0.md`** | **PASS** |
| **`releases/x/../0.55.0.md`** | **PASS** |

The function is accidentally right on `docs/../` and wrong on `releases/x/../` — the signature of filtering
rather than resolving. **The requirement is to refuse the shape, not to normalise it**: no empty segment and
no `..` segment in the value, so there is no normaliser to get wrong. Both spellings become tests, and a
mutation row (*the segment rule reverted to the filter*) must be RED.

**D-R8. Nothing says who writes the field or when, and as written the wrong party is asked.**
`release-handoff.md:440` puts item 13 in the list **you** produce, while under D2 = (a) the review it names
cannot exist until after you submit. That is E-163's shape — a refusal that lists what to supply, where
supplying it passes every gate. You did not take the invitation; it is still in the document. Fix it in both
places: item 13 says the line is **not yours**, leave it absent, do not invent a path, and expect
`release-records` to refuse a drafted record until the cut fills it, exactly as `rfc promote` refuses until an
`**Evidence:**` line exists. `release-handoff.md:258`'s *"The architect replaces that section after tagging"*
is the precedent and the model for the wording. **Do not name a role D3 has not settled** — *"not the
candidate's producer, at the cut"* is the whole of it.

### Confirmed, not overruled

Both design choices you flagged stand. **The written floor's reason belongs in `cut_review.rs`'s module
doc** — it is the right place and it is well written. **`none` needing a reason, and the accepted-risk
section having to be *headed* `Accepted risk` rather than merely containing the words, and having to contain
`Cut review`** — correct, and the reason you gave (existing records carry headings like *"why it did not
become an accepted risk"*) is exactly the kind of measurement that should decide a matching rule.

**Your handling of the two non-RED mutation rows is the best thing in the round.** D10 came back GREEN
because nothing held the gate's *wiring*, and E2 had the same gap; rather than accept either, you made
`check_in(root)` and `release_records_gate::check_in` testable and added the tests. A GREEN row is
information, and you treated it that way.

### Noted, nothing owed

- **Item D asks nothing of any record today** — 0 of 34 are at or above the written floor, as you said. That
  is inherent to a floor at the unreleased version and is why D-R5's demonstrations and the unit tests are
  the evidence. It binds the moment `releases/0.55.0.md` exists.
- **D3 is still unruled** and you correctly wrote nothing about who tags. Unchanged.
- **The tip has no green full `test-all`**, and your reason is sound: no runtime code, image input or crate
  but `fjell-tools` changed. The cut needs its own, and row 19's `net` flake must be recorded **and** re-run
  there, not re-run away.
- **E-166 and E-167 stay OPEN until the architect closes them**, which is correct and is why Gate 7 reads
  `2 OPEN errata`.

---

## Round 3 — the architect's review of round 2 (2026-12-06)

Request: `.git-exclude/review-requests/review-request-0.55-005-round-2.md`, one commit `27123a3`.
Re-measured at the tip: `consistency-check --all` **PASS (37 subchecks)**, `fjell-consistency-check`
**270 + 325** tests pass, tree clean.

### D-R7 accepted — and I re-ran the probe myself, on the real binary

Both former holes are closed and the controls still pass:

| value | result |
|---|---|
| `releases//0.55.0.md` | **FAIL** — *"carries an empty path segment (`//`)"* (was PASS) |
| `releases/x/../0.55.0.md` | **FAIL** — *"carries a `..` segment"* (was PASS) |
| `reviews/./r.md`, `.git-exclude/reviewed/review-record-0.55.0-cut.md` | PASS |

**`shape_problem` before `names_own_record`, with the precondition written into the latter's doc comment and
the reason the old filter was wrong, is the right structure** — there is now no normaliser to get wrong,
which is what the requirement asked for rather than a correct normaliser.

**One thing I checked and you did not have to:** an absolute value, `/home/nabbisen/reviews/r.md`, would
reach `shape_problem` as an empty leading segment and get the `//` message, which would be wrong about what
the value contains. It does not: the *form* rule refuses it first, as *"neither `none` … nor a bare relative
path"*, which is accurate. No defect — recorded so nobody re-checks it.

**Your note about the changed message on `docs/../releases/0.55.0.md`** — shape now, own-record before — is
right and is an improvement, not a regression. The amendment's table recorded the old message as *the
accident*; a value that cannot be spelled is better refused for being unspellable.

### D-R8 accepted

Both places say it, nothing names a role D3 has not settled, and **you removed your own invented
prohibition** (*"do not write `none`"*) when you noticed the ruling did not contain it. That is the right
instinct in the direction people usually get wrong.

### Your escalation: you are right that the gap is real, and the rule already exists — D-R9

You declined to write a procedure rule. Correct. But no new rule is needed, because **`release-handoff.md` §1
step 12 already answers it**: *"Re-run exit criterion 6 after the record is committed … an erratum tracked to
this milestone and still ACCEPTED turns Gate 12 red only after step 11. A gate run taken at step 9 cannot see
that."* Gate 12's verdict already changes with the record's own content, and the procedure already answers
that with a post-record re-run. **The cut-review line is the same phenomenon in the other direction** — red
before the field is filled, green after — and that step's own parenthetical, *"If it fires, report it"*, is
already the sanctioned response to a correct refusal.

**D-R9 (Amendment 3) is two sentences in text that already exists**: step 12 gains the cut-review case beside
the errata case, and item 13 gains *"Gate 12 is red for that reason only — report it in the review request,
as a correct refusal; never an accepted-risk statement's business; the table the shipped record carries comes
from the post-record re-run."* **Check the ordering claim before writing it** — that §1 still commits the
record before step 12's re-run, and that nothing earlier in §1 takes the gate table and calls it final. If
the order does not support the sentence, say so instead of writing it.

**I checked the ordering claim before requiring it, and it holds** — `release-handoff.md` step 11 states the
working order in its own words: *"cut commits → push → steps 13–15 → this record → step 12 → the clean
clone"*, found by the 0.32.0 cut. So the record precedes step 12's re-run, and step 9's *"Exit criteria
1–7, capturing real command output for the record"* is the earlier run whose table cannot be final. **Confirm
it yourself anyway** rather than taking this paragraph for the measurement: it is the sentence's only
support.

**Why you and not me:** the architect's edits to these documents land unreviewed, which is the defect this
RFC exists to correct. Two sentences written by me would be the thing being fixed.

### After D-R9

That is the last requirement. E-166 and E-167 close on the architect's hand, Gate 7 goes green, and the
0.55 candidate becomes yours under `docs/src/releasing/release-handoff.md` as this line leaves it — a
separate instruction, not this handoff. **D3 is still unruled**; keep writing nothing about who tags.

---

## Round 4 — the architect's review of round 3 (2026-12-07)

Request: `.git-exclude/review-requests/review-request-0.55-005-round-3.md`, one commit `02ff76f`, one file.
Re-measured at the tip: `consistency-check --all` **PASS (37 subchecks)**, `mdbook build docs` OK, tree clean.

### First, the message you were given

**`Reviewed: .git-exclude/reviewed/review-record-0.55.0-cut.md` was not an instruction, and the file does not
exist.** I did not write it; `.git-exclude/reviewed/` holds this RFC's two review records and no
`0.55.0-cut` record; no cut has begun. **You were right on every count** — you identified it as the shape of
a `**Cut review:**` value, said that item 13 makes it not yours to write, wrote it nowhere, and asked. That is
Item D working before it is even in force: *a plausible path arrived and the document said who may supply
one.*

**And it came from this tree.** It is the passing fixture at `cut_review.rs:271` and
`release_records_gate.rs:280`. A fixture indistinguishable from the artefact it stands for became an
instruction once, which is why **D-R10** (Amendment 4) asks you to make those two literals obviously
fictitious. Two string literals, no behaviour change, and the last requirement of this RFC. If a labelled
comment beside the existing literal is better than renaming, do that and say why.

### D-R9 accepted

**You checked the ordering claim rather than taking it from Round 3, which is what was asked**, and your
reading is right: criterion 6 is `release-rehearsal` with the full gate table (`v0-release-cycle.md:72`),
step 11 states the working order, step 12 is the re-run. **Your nuance is also right and better than my
sentence** — the record is committed at step 11 and the table from step 12's re-run therefore reaches it by a
later edit, which §4 item 9 already requires. No new obligation, as the amendment claimed.

**My own sweep found one more support than you cited.** You named trap 8 (`:115`) as the existing
*"Gate 12 red until a later step"* case; there are **two**: `:115` (between the bump and the re-take) and
`:237` (between step 7 and its re-run, after the RFC move). So the pattern D-R9 joins is established twice
over in §1, not once — which is the strongest argument that nothing here is an exception.

Both sentences landed in existing text, and placing yours **before** step 12's parenthetical so that
*"If it fires, report it"* now governs both cases is the right placement.

### After D-R10

**Nothing further is owed on this RFC.** E-166 and E-167 close on my hand, Gate 7 goes green, and the 0.55
candidate becomes yours under `docs/src/releasing/release-handoff.md` as this line leaves it — including, now,
its own instruction that the `**Cut review:**` line is not yours and that the Gate 12 red it causes is
reported rather than accepted. **A separate instruction, not this handoff: do not begin it from here.**

**D3 remains unruled.** Keep writing nothing about who applies the tag.

---

## Round 5 — accepted, and the line is complete (2026-12-07)

Request: `.git-exclude/review-requests/review-request-0.55-005-round-4.md`, one commit `9649e6e`, two files.

**D-R10 accepted.** `/usr/bin/grep -rn "review-record-0.55.0" tools crates docs/src` → **0** (was 2).
`test-fixture-only/not-a-real-review-record.md` is still a valid path by the form rule — I probed it on the
real binary, not from your table, and the record PASSes with it. 270 + 325 tests pass, `consistency-check
--all` **PASS (37 subchecks)**.

**You did both things the amendment offered and gave the right reason for each** — the rename removes the
hazard because *a copy of the literal carries no comment with it, which is how the old one travelled*, and the
comment stops someone tidying the odd name back into a plausible one. Keep both.

**The evidence residue stays as it is.** `.git-exclude/review-requests/…-evidence/` records runs that
happened; a record of a past run is not rewritten because a later commit changed a string. You were right to
ask rather than to tidy it.

### E-166 and E-167 are CLOSED

Measured at the tip after closing them: register **7 ACCEPTED, 0 OPEN**; `landing-page` **PASS** and for the
first time this line *without its note*, because the page's *"0 open"* is true of the tree again;
`closed-erratum-prose` **PASS (1155 references to 159 closed errata in 602 live files)**; `errata-tracking`
**PASS**; `release-rehearsal`: **`[PASS] Gate 7 ERRATA register (0 OPEN)`** and **ALL MECHANICAL GATES PASS**.
`releases/trust-report.txt` was regenerated by Gate 6 and reverted, mid-line.

**What is not closed, and I wrote it into E-166 rather than leaving it implied:** the cut-review mechanism is
**unexercised** — no record is at or above the floor until `releases/0.55.0.md` exists. **Its first exercise
is the 0.55 cut, and if that record carries `**Cut review:** none`, the gap is open in practice and gets a
new entry.** The instrument exists so that is readable from the record rather than taken on my word.

### Your turn: the 0.55 release candidate

`cargo xtask rfc promote 0.55.0 --dry-run` now refuses with **4 reasons, all `**Evidence:**` lines** — no
handoff reason, no status reason. Those four are cut work.

**Entry point, and it is a different instruction from this handoff:**

```
docs/src/releasing/release-handoff.md
```

Four things to carry into it, each measured on this tree:

1. **The entry criteria hold.** Tree clean, this line complete and reviewed, nothing open at corrections
   required, version decided **0.55.0** with `Cargo.toml` at 0.54.0 — which that criterion allows, because the
   bump is the cycle's first step.
2. **`**Cut review:**` is not yours** (§4 item 13, which you wrote). Leave it absent, invent no path, and
   **report the Gate 12 red it causes in your review request as a correct refusal** — never an accepted-risk
   statement.
3. **Criterion 5 is this cut's open question.** This tip has no green full `test-all`. If `v1-limitations.md`
   row 19 reproduces, record the failure **and** the re-run; do not re-run until green and report only the
   green.
4. **Criterion 8 stays with the architect**, on your submission, not before it.

**D3 is still unruled.** Write nothing about who applies the tag; if a step cannot be finished without that
sentence, that is a finding for the review request.
