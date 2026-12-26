# Developer Handoff — RFC-0.57-003

**Governing RFC:** [RFC-0.57-003](../../done/RFC-0.57-003-the-list-a-page-shows-a-reader-is-the-list-the-parse-reads.md)
**Milestone:** 0.56 — pulled from the 0.57 line by the owner on 2026-12-23
**Status:** inherited from the governing RFC (Implemented, 0.56.0)
**Audience:** implementation model

| | |
|---|---|
| **Line** | the fifth of milestone 0.56, and the last one asking anything of you |
| **Why it moved** | it was written for 0.57. **E-171** is live drift, and Gate 7 refuses a tag while any erratum is `OPEN`, so the defect could not stay tracked to a milestone *after* the tag it affects. The `0.56.0` record is the **first** record the `required_evidence` floor has ever governed |
| **Depends on** | **RFC-0.56-003 Item A, shipped.** Its `required_evidence.rs` is what you are changing. Nothing else in the 0.56 line touches that module |
| **Not yours** | whether section 4's thirteen items are the *right* thirteen (the RFC says so twice); making an anchor true; the `0.56.0` record itself; anything in `releases/` |
| **Not yours, and not anyone's** | the three **false refusals** D2 accepts (`---`, a fenced block, a note between two items). They are accepted costs with named remedies, not bugs to design around. Do not add exceptions for them |

## §0 The one sentence this line exists for

**D1: the items the parse reads must be exactly the lines a reader of the published page counts as numbered
items of section 4.** Every clause of D2, D3, D3a, D4 and D5 is justified by that sentence and by nothing
else. If you find yourself adding a rule that cannot be traced back to it, the rule is wrong — that is how
the present enumeration grew, and it is the defect you are removing.

The failure is **one-sided and silent**: a fourteenth item written `(14) …`, `#14 …`, as a table row, or
`Item 14: …` is unread, the gate prints *"section 4 lists 13 items"*, and **every record from the `0.56.0`
floor is held to one item fewer and passes**. Nothing goes red. This sits in the instrument built because
nine records had silently omitted item 9 — the same shape, one level up.

## §0.1 Figures, re-measured at `8f59597` before this was written

The RFC measured at `999949a`. Re-measured today, in this tree, with the real binary — all four hold:

| What | Measured now | Where |
|---|---|---|
| section 4's parse | **13 items, numbered 1-13** | `cargo run -p fjell-consistency-check -- release-records` |
| the line that motivates D3a | present, **indent 4** | `docs/src/releasing/release-handoff.md:452` — `    12).** At the cut, by` |
| the stale comment figure criterion 5 corrects | *"44 such lines"* | `tools/fjell-consistency-check/src/required_evidence.rs:349` |
| the sentence D5 retires | **live in the binary's output** | the `release-records` run above prints *"that is a CLOSED LIST, so a final item written in any other spelling … is unread and the records are held to one item fewer"* |

**Test baseline, for criterion 9's "before and after":** `cargo test -p fjell-consistency-check` is green at
**293** and **333** across the crate's two targets; **11** match the filter `required_evidence`. Give both
numbers after, by the same commands.

## §1 Where the work is

One module: `tools/fjell-consistency-check/src/required_evidence.rs`, around `items_of_handoff` (the parse)
and the enumeration guard at roughly `:115`. One document: `docs/src/releasing/release-handoff.md`, for D4's
move. No new subcheck, no new file, no new gate.

**Stage order, and it matters.** D4 first — moving section 4's trailing notes under `## 4.1` is what makes
the margin rule satisfiable by the real document. If you tighten the margin before the document is ready for
it, you will be looking at refusals of the real page and tempted to loosen D2 to make them go away. That
temptation is the defect. Then D2, then D3 with D3a removed in the same change, then D5's wording.

## §2 The three places this is easy to get subtly wrong

**1 — D3's column is carried, never constant.** The parse walks the region holding one integer: the open
item's marker width, which is its content column. Items 1-9 have content column 3; items 10-13 have 4. A
constant of 3 is the **E-125** shape — a figure typed into a checker — and it is wrong for items 10-13 while
refusing content legitimately nested under 1-9. **Acceptance criterion 4 is built to catch exactly this**:
the same line `   - a sub-bullet` at indent 3 must be GREEN under item 9 and RED under item 13. A constant
cannot pass it in both directions. Write that test early; it is the design's own check on you.

**2 — D3a is a removal, not an addition.** `other_numbering`'s standalone rule goes. It trims leading
whitespace and refuses `N) ` at any indent, which means it refuses a `12) …` the renderer nests *inside*
item 13 — and the real document carries that line. Do not keep it beside D2 and D3 "for safety": two rules
for one question is how this grew.

**3 — D4's heading must not contain the words "Required evidence"**, or the heading finder sees two
candidates and refuses as ambiguous. The RFC proposes `## 4.1 How a record anchors them`. Sections 5 and 6
are **not** renumbered — prose across the document cites them by number.

## §3 What the evidence must show

The acceptance criteria are the RFC's nine, unchanged; read them there, not here. Three notes on what will
be checked hardest when you hand this back:

- **Criterion 1's mutation table must be RED *by name*,** each refusal quoting the offending line. A
  compile error is `INVALID`, not RED. The first four spellings are **green today** — each of those rows is
  a behaviour change, so a row that was already red proves nothing.
- **Criterion 6 is a grep of a real run, not of the source.** The sentence must be absent from the binary's
  output. §0.1 above gives you the before-state from the live binary; produce the after-state the same way.
- **Criterion 5 re-states a test, and never deletes it.** `indented_continuations_that_look_like_items_are_left_alone`
  keeps its name and says the new thing. The shared `handoff(n)` fixture's trailing `prose` line is moved or
  indented **in the fixture** — never by loosening D2 — and you state how many tests that touched. A test
  whose meaning changes is rewritten, never dropped.

**Criterion 7's arithmetic moved with the schedule.** This RFC adds no subcheck, and because it now ships
*before* RFC-0.57-001 and -002, the figure to hold is **37**, not 39. The RFC carries that correction dated
2026-12-23.

**You must add the RFC's `**Evidence:**` header line, and the cut refuses without it.** Measured at
`8f59597`, with this RFC accepted into 0.56: `cargo xtask rfc promote 0.56.0 --dry-run` **REFUSES** with one
reason — *"is (or is about to be) `Implemented` and from 0.45 on, so it must cite how its mechanism is shown
to run, and its header block … has no `**Evidence:**` line"*. That refusal is the gate working, not a
problem to route around, and it is yours to clear: add the line to the **header block** (the lines before the
first `## ` heading — a field written in the body is not seen), citing the module and the named tests your
work adds. `test:` is the weakest kind; prefer `file:` plus named `test:` citations here, since this line
changes a host-testable parse and needs no QEMU evidence.

## §4 What closes when this lands

**E-171.** Its register entry names what closes it, and it is not this handoff's to assert: *"section 4's
margin reserved, the indent rule derived rather than typed, the real document still parsing to thirteen
items, and a mutation table showing each of the four measured spellings RED by name."* That is criteria 1,
2, 3 and 8. The register's Summary table is where the status moves, and moving it is the architect's, not
yours — **do not edit `rfcs/ERRATA.md`.**

This is the last 0.56 line that asks anything of you. When it is accepted, the 0.56.0 cut is the architect's
to perform.

## §5 Review

Hand back through a review request as usual. Expect the column rule (§2.1) and the mutation table's
by-name redness to be read first, and expect the real document — not only the fixtures — to be re-parsed
against your change.
