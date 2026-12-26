# RFC-0.57-003: The list a page shows a reader is the list the parse reads

**Status:** Implemented (0.56.0) — accepted 2026-12-23
**Milestone:** **0.56 — DECIDED BY THE OWNER, 2026-12-23.** Written for the 0.57 line and pulled forward, because its subject is the instrument that holds the `0.56.0` record to section 4's items and **E-171** blocks the 0.56.0 tag through Gate 7. The number still names the line it was written in, not what it ships in (RFC-0.55-004, E-163); line 3 carries the date in the mechanical form the cut tool reads.
**Ships in:** 0.56
**Written:** 2026-12-22, in the 0.56 line, before the 0.56.0 cut
**Author:** architect
**Evidence:** file:tools/fjell-consistency-check/src/required_evidence.rs, file:tools/fjell-consistency-check/src/release_records_gate.rs, file:docs/src/releasing/release-handoff.md, test:tools/fjell-consistency-check/src/required_evidence.rs::a_line_short_of_the_open_items_column_is_refused_whatever_it_looks_like, test:tools/fjell-consistency-check/src/required_evidence.rs::a_three_space_sub_bullet_is_inside_item_nine_and_outside_item_thirteen, test:tools/fjell-consistency-check/src/required_evidence.rs::the_content_column_is_the_open_items_own_marker_width_for_every_item, test:tools/fjell-consistency-check/src/required_evidence.rs::a_bracketed_number_is_judged_by_its_column_like_every_other_item_shaped_line, test:tools/fjell-consistency-check/src/required_evidence.rs::indented_continuations_that_look_like_items_are_left_alone, test:tools/fjell-consistency-check/src/required_evidence.rs::the_parse_reads_the_current_release_handoff, test:tools/fjell-consistency-check/src/required_evidence.rs::a_marker_followed_by_two_spaces_is_refused_and_the_message_says_so, test:tools/fjell-consistency-check/src/required_evidence.rs::a_wrapped_line_indented_short_of_its_item_is_refused_and_says_to_indent_it

**Errata:** this RFC resolves no register entry and is the tracking RFC of the one it files, **E-171** — the
parse that holds every release record to section 4's items reads that list from prose, so a fourteenth item
written any other way is unread and every record is held to one item fewer. The defect is the **E-125** shape
seen from the other side — not a count typed into a checker, but a count a checker infers from prose it
cannot fully read — and the same two-sided reading failure as **E-163**, where selection by filename both
missed RFCs and included one.

**What the owner asked for, and what this proposes instead.** The question put to the owner on 2026-12-22
was whether section 4's items should be *declared in a table*, as a release record's already are. This RFC
proposes a different instrument and records the table as considered and rejected (D6), for one structural
reason: **the table does not remove the need for the rule below, and the rule below does not need the
table.** The owner may overrule; D6 names exactly what the table would buy.

**Accepted 2026-12-23, and what acceptance settled.** The owner accepted this RFC as written and scheduled
it into **0.56** rather than 0.57. Two things follow, recorded here so no later reader has to infer them.
**The instrument is decided:** the reserved margin, not the declared table — D6 stands as written and the
table stays considered and rejected. **The schedule changed for a stated reason:** **E-171** is live drift
and Gate 7 refuses a tag while any erratum is `OPEN`, so a defect in the instrument that governs the
`0.56.0` record could not be left tracked to a milestone after the tag it affects. The `0.56.0` record is
the **first** record the `required_evidence` floor has ever governed, which is why this is not a cosmetic
ordering point. Nothing in D1-D6 was renegotiated as the price of moving it.

## What is true now, measured

All figures taken at `999949a`, in this tree, with the real binary.

1. **`required_evidence::items_of_handoff` reads section 4's population from prose**, and its guard against
   a line it would not read is an enumeration of three spellings at the left margin: begins with a digit
   and is not `N. `, begins with `- `/`* `/`+ `, or begins with `**` and a digit
   (`required_evidence.rs:115`). A fourteenth item written in any other spelling is read as prose. Measured,
   one spelling at a time, inserted after item 13, with the tree restored after each: `(14) …`, `#14 …`,
   `| 14 | … |` and `Item 14: …` each leave `release-records` printing *"section 4 lists 13 items, numbered
   1-13"*; the house-style control `14. …` prints *"14 items, numbered 1-14"*. **The error is one-sided and
   silent:** every record from the `0.56.0` floor is then held to thirteen anchors and passes.
2. **A narrow pattern for each of those four would be green on section 4 as it stands.** Each of `^\(\d`,
   `^#\d`, `^\|\s*\d+\s*\|` and `^Item \d+:` collides with **0** of section 4's 77 body lines (404–480).
   So the bound is not *"no pattern can reach it"* — the architect's round-2 ruling on RFC-0.56-003 Item A
   said so and was too strong, and
   the correction is part of this RFC's premise. The bound is that **a list of spellings is never
   finished**, which is a different and weaker claim, and one an instrument can be built against.
3. **Section 4's left-margin content is: one intro line, the thirteen items, and fifteen lines of trailing
   notes** (lines 465–479, two paragraphs). Nothing else is at the margin. The trailing notes are the only
   honest margin content that a total rule would refuse today.
4. **Indentation in the item region: 5 lines at 3 spaces, 39 at 4.** Item-shaped indented lines: exactly
   **one**, `    12).** At the cut, by` at indent 4, which escapes today's refusal of `N)` numbering only
   because the character after `)` is `.` and not a space. The present rule is heuristic in both
   directions, and its false-refusal side is one line-wrap away from firing on the real document.
5. **The same three-space indent means two different things inside this one section.** Items 1–9 carry a
   single-digit marker, so their content column is 3; items 10–13 carry two digits, so theirs is 4. A line
   indented three spaces is therefore *inside* item 9 and *outside* item 13. It cannot be judged against a
   constant — but it can be judged exactly, against the content column of the item it follows, which is the
   width of that item's own marker and needs no parser to compute.
6. **A test comment overstates the document.** `indented_continuations_that_look_like_items_are_left_alone`
   says *"today's section 4 has 44 such lines"* of lines beginning with a list marker, a digit or a bold
   number; measured, section 4 has **one** (item 4 above). 44 is the count of *all* indented lines, 5 + 39.
7. **The module's own shared test fixture ends section 4 with a margin line.** `handoff(n)` emits
   `"\nprose\n\n## 5. Prohibited"` after the items (`required_evidence.rs:300`), so the pattern D2 must
   refuse is one the fixture's author wrote by reflex — which is the evidence that D4's home for trailing
   notes is needed and not decorative. Every test built on that fixture is touched; see criterion 5.
8. **One instrument reads this document** — `required_evidence.rs`; no other `.rs` in `tools/` parses it.
9. **The checker has no third-party dependency** (`tools/fjell-consistency-check/Cargo.toml`: four path
   dependencies on sibling crates, nothing else), and `Cargo.lock` holds no Markdown parser of any kind.
   *(Numbering here is this RFC's own list, not section 4's.)*

## Why this fails the project's design bar

The module's own documentation states the right rule and the code does not implement it. It says the guard
is *"closed at the margin rather than enumerating spellings"* (`required_evidence.rs:113`); the code
enumerates three spellings at the margin. The gap between the two is the defect, and the remedy shipped for
it in the 0.56 line was a sentence in the PASS line saying the gap is there. **A statement that a mechanism
is missing is not the mechanism** — it is the same move this project has refused elsewhere, and it leaves a
reader of a green run to decide how much of the green to believe.

It also fails *"APIs and UI/UX for users not to be confused"* from the writer's side. The writer of section
4 cannot tell, from the page, which spellings are load-bearing. The page shows a numbered list; the
instrument reads a subset of the ways to write one; nothing on the page says so.

## The decisions

**D1 — the criterion: the population is what the page shows a reader.** The items the parse reads must be
exactly the lines a reader of the published page counts as numbered items of section 4. Every clause below
is justified by that sentence and by nothing else, and it is written into the module documentation as the
rule the guard serves — which makes the existing "closed at the margin" claim true instead of aspirational.

**D2 — the margin is reserved, with no enumeration.** From the first `N. ` line to the end of the section,
a non-blank line at column 0 that is not `N. ` is a **refusal**, whatever it looks like. The message quotes
the line and names the three remedies: write it `N. ` at the margin, indent it into the item it belongs to,
or put it below the list under the heading D4 adds. The intro paragraph, which precedes the first item, is
outside the region and untouched.

**D3 — an item-shaped line is judged against the content column of the item it follows, not against a
constant.** While walking the region the parse carries one integer: the width of the open item's marker,
which is its content column. An **item-shaped** line (the same shapes D2 names at the margin) indented at or
beyond that column is a continuation or a nested list — the renderer puts it inside the item, the parse
reads it inside the item, and the two agree, so it is untouched, as today. One indented **below** that
column is **refused**: the renderer puts it outside the open item, and whether a reader then counts it as a
fourteenth item of the same list is the thing that cannot be known from the line. A line that is not
item-shaped is prose at any indent and is never judged. A constant of 3 would be the single-digit marker's
column typed in — the E-125 shape, and wrong for items 10–13 — and would refuse content legitimately nested
under items 1–9. Today the exact rule refuses **nothing**: section 4 has one item-shaped indented line, at
indent 4 under a two-digit item (measured item 4), and its five three-space lines are prose.

**D3a — `other_numbering`'s standalone rule goes, because D2 and D3 subsume it and it is wrong where they
disagree with it.** That rule trims leading whitespace and refuses `N) ` at any indent, so it refuses a
`12) …` the renderer nests inside item 13 — and the real document carries `    12).** At the cut, by`, which
it misses today by one character (measured item 4). Under D2, `N) ` at the margin is refused as any
non-`N. ` margin line is; under D3, indented it is judged by column like every other item-shaped line. The
standalone check is removed rather than kept beside them, because two rules for one question is how the
present enumeration grew, and that real line is its regression case.

**D4 — section 4's trailing notes move under `## 4.1`, which the parse already ends the region at.** The
document's own style for a subsection is `## N.M` (`## 0.1`, `## 0.1.1`); it contains zero `### ` headings,
so no new terminator is needed and the parse's region end is unchanged. Sections 5 and 6 are **not**
renumbered: prose across the document cites them by number. One constraint on the new heading: its text
must not contain *"Required evidence"*, or the heading finder sees two candidates and refuses as ambiguous
— `## 4.1 How a record anchors them` is the proposed title.

**D5 — the PASS line's statement is replaced, not extended.** Once D2, D3 and D3a hold, the sentence about a
closed list of spellings and a final item in another spelling is **false** and must go. What replaces it is
what is still not covered: that section 4's items are the *right* ones, and that the margin rule is this
project's reading of how the page renders rather than the renderer itself. RFC-0.56-003 Item A's amended
wording stands until this ships; the two are sequenced, not competing, and this RFC's implementation is
where that sentence is retired.

**D6 — considered and rejected, each with its reason.**

- **A declared table for section 4's items**, `| # | Item |`, matching the record's
  `| # | Item | Where in this record |`. **Insufficient alone:** a fourteenth item written `14. …` inside a
  table-form section renders to a reader as an item and is read by no row parser, so a reserved region is
  load-bearing with or without the table. **Costly when added:** items 7, 10, 11, 12 and 13 carry
  multi-paragraph normative text — item 13 alone is 22 lines — which a cell cannot hold without either
  truncating it, so a reader follows a cell that does not state the whole rule, or restating it below,
  which is the E-114 shape of two copies that drift. What the table *would* buy is explicit row identity;
  `N. ` plus the existing contiguity check already supplies it, and a wrong number there is loud, not
  silent.
- **A real Markdown parser**, which would make D1 true by construction. The checker has no third-party
  dependency at all (measured item 9), and this is the instrument that judges the project, in a repository
  that gates on `dependency-advisories`: widening its trusted base to settle a 13-item list is the wrong
  trade. The margin rule is the dependency-free route to the same criterion, and the one place the renderer
  is context-dependent is computed rather than guessed (D3).
- **A declared count**, `**Items:** 13`, held against the parse. It fails open for the one writer it must
  catch: whoever adds an item in a spelling the parse does not read is also whoever does not update the
  count, and parse and declaration then agree at thirteen. A second statement of one fact is also the E-114
  shape.
- **A new subcheck.** None is added; this is a refusal added to a parse that already runs on every
  `consistency-check --all`. That is not the shape this RFC was in danger of taking — it changes behaviour
  rather than recording an absence — and the distinction is the point of D5.

## What this does not do, so a green is not over-read

- It does not judge whether section 4's thirteen items are the right thirteen. Nothing proposed here reads
  the items' content.
- It does not make an anchor true. A record still satisfies the rule by writing the words, and a clean
  clone nobody ran can still be anchored. That is RFC-0.56-003 Item A's stated bound and it is unchanged.
- **An item written `    14. …` at indent 4 is not a hole.** The parse reads it as a continuation of item
  13 and the page renders it nested under item 13; parse and reader agree, which is D1 satisfied. The
  writer who wrote it wrote a sub-point of item 13, and the page says so.
- It accepts three **false refusals** at the margin, each named here with its remedy, which the message
  must state: a thematic break (`---`), a fenced code block, and a short note written between two items.
  Each is written indented into the item it belongs to, or placed under `## 4.1`. Section 4 contains none of
  the three today, and D3 means none of them is refused when indented.

## Acceptance criteria

1. A mutation table, **RED by name**, one row per spelling, each refusal quoting the offending line:
   `(14) …`, `#14 …`, `| 14 | … |`, `Item 14: …`, `---`, a plain margin paragraph after item 13, and an
   item-shaped line indented below the open item's content column. The first four are measured green today
   (measured item 1), so each of those rows is a behaviour change and not a restatement.
2. Section 4, after D4's move, parses to **exactly 13 items, numbered 1-13**, with item 9 still the
   clean-clone check — the existing real-document test, unchanged in intent, is the control.
3. The five three-space prose continuations stay exactly where they are and the document stays green: the
   rule must not force a reflow of prose it does not govern.
4. **One test carries both halves of D3 against the same line.** `   - a sub-bullet` at indent 3 is GREEN
   under item 9, whose content column is 3, and RED under item 13, whose content column is 4, with the
   parse still reading 13 in the green case. A constant threshold cannot pass this test in both
   directions, which is why it is the criterion rather than a restatement of D3.
5. `indented_continuations_that_look_like_items_are_left_alone` is **re-stated, not deleted**: D3 narrows
   the property it asserts, so it keeps its name, says the new thing, and its comment's *"44 such lines"* is
   corrected to the measured figure (measured item 6). The shared `handoff(n)` fixture's trailing `prose`
   line (measured item 7) is moved or indented **in the fixture** — never by loosening D2 — and the evidence
   states how many tests that touched. A test whose meaning changes is rewritten, never dropped.
6. The `release-records` PASS line carries D5's replacement wording, and the sentence about a closed list of
   spellings is **absent from the binary's output** — shown with a grep of a real run, not of the source.
7. `cargo xtask consistency-check --all` PASS. This RFC adds **no subcheck**: the count is whatever the
   other two 0.57 RFCs leave it at — 37 → 39 if both ship in 0.57 — and this one does not move it. *(Corrected 2026-12-23, when the owner scheduled this into 0.56: it now ships* **before** *RFC-0.57-001 and -002, so the figure to hold is* **37**, *and the 39 is theirs to reach in 0.57. The decision — that this RFC adds no subcheck — is unchanged; only the arithmetic around it moved.)*
8. **D3a shown both ways:** `12) x` at the margin inside the region is RED, and `    12) x` indented to the
   open item's content column is GREEN, with the real document's `    12).** At the cut, by` line named as
   the case that motivated it and still parsing to 13.
9. `cargo fmt --all --check` clean, and `cargo test -p fjell-consistency-check` green, with the new cases
   named in the evidence and the count of tests before and after both given.
10. **D3b, RED by name on the real document's shape:** each of `(14) …`, `#14 …`, `| 14 | … |`, `Item 14: …`,
    `---` and a plain note, placed after item 13 at **one** space and at **three**, is refused quoting the line;
    each at item 13's content column is GREEN. `1.  text` (two spaces after the dot) is refused. Section 4
    itself still parses to 13 with no reflow, and `is_item_shaped` is **gone from the code**.

---

## Amendment 1 — D3's shape list is withdrawn: the column is the whole rule (2026-12-26, in review)

**A1-1. What was found.** The implementation built D3 as written, and D3 as written leaves E-171 open one space
in from the margin. D3 judged only *item-shaped* indented lines and said a line that is not item-shaped "is
prose at any indent and is never judged". Measured at `455b07e` with the real binary, each line inserted after
item 13 and the document restored: ` (14) …`, ` #14 …`, ` | 14 | … |` at one space and `   Item 14: …` at three
each leave `release-records` printing *"lists 13 items, numbered 1-13"*. Those are the **same four spellings**
E-171 was filed on. After a blank line, a line indented short of item 13's content column is outside the item,
so the page shows it beside the list and the parse calls it prose: D1 broken. **The fault is the RFC's, not the
code's.** D2 deleted the list of spellings at the margin, and D3 kept the same list for every other column.

**A1-2. D3b, replacing D2's and D3's tests with one.** From the first `N. ` line to the end of the region, every
non-blank line is **either** an item, `N. ` at column 0, **or** indented to at least the open item's content
column. Anything else is refused, whatever it looks like. The margin is the case where the indent is 0. No
shape is consulted, so there is no list to finish, and `is_item_shaped` goes.

**A1-3. An item's marker is followed by exactly one space.** The implementation reported that `digits + 2` is not
the renderer's column when the marker is followed by two spaces, and it is right: a bullet at indent 3 under
`9.  text` passes today and is outside item 9 on the page. The remedy is to refuse the second space, not to
compute around it: one form, and `digits + 2` is then exact.

**A1-4. What it costs today: nothing.** Measured on section 4 at `455b07e`: **0** lines are indented below their
item's content column, and **0** markers are followed by two spaces. The five three-space lines are all under
single-digit items, whose column is 3, so criterion 3 holds unchanged. One more false refusal is accepted: a
wrapped line indented short of its item, with no blank line before it, which the renderer would join to the
item. The remedy is the same as for the others, indent it. Test fixtures that continue items 10-13 at three
spaces are corrected in the fixture.

**A1-5. Criterion 7's figure is 38**, not 37: RFC-0.56-004's `procedure-exercised` landed first. This RFC still
adds none.

**A1-6. Reviewed closed, 2026-12-26.** Amendment 1 landed at `4d611eb`. Review found one remainder: the indent
counted any Unicode whitespace, so a line led by non-breaking or ideographic (U+3000) spaces passed as indented
while the page shows it at the margin. Fixed by the architect in the closing commit, with a test shown RED first:
only a space and a tab indent.
