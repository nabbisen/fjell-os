# RFC-0.57-001: The roadmap says where the project is going, and a check knows when it stopped saying

**Status:** Accepted — accepted 2026-12-22
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-22, in the 0.56 line, before the 0.56.0 cut
**Author:** architect

**Errata:** this RFC resolves no register entry. Whether the drift below is filed as one is the owner's
call at acceptance; it is a documentation defect of the same class as **E-023** (`README.md` five releases
stale, found because the owner happened to read it) and **E-136** (a figure asserted from prose), and the
remedy here is the one E-023 got: an instrument, scoped to one document whose purpose is the present.

**Occasion.** The owner asked, on 2026-12-16, for housekeeping on `ROADMAP.md`: *"A plan needs to be clear
and organized with the latest status and situation, as well as the history up to that point."*

## What is true now, measured

Measured at `12cc7a0` on 2026-12-22. Every figure is from the command named, not from a document.

1. **The executed history stops at 0.27.** `ROADMAP.md` is 626 lines. Its last shipped-release heading is
   `### 0.27 — document self-verification (RFC-0.27-001)` at line 366. `releases/` holds **35** records, of
   which **28** are `0.28.0` through `0.55.0` — twenty-eight shipped releases with no roadmap entry
   (`ls releases/ | grep -c '^0\.\(2[89]\|3[0-9]\|4[0-9]\|5[0-5]\)\.'`).
2. **The forward-looking half declares itself unmaintained.** The heading reads *"Beyond 0.27 — the options
   paper as it stood in 2026-08 (a snapshot, not maintained)"*, and carries a 2026-11-12 architect note
   listing three things in it that are no longer true. The document is honest about being stale; it is not
   a plan.
3. **Nothing watches it, and the reason is written down.** `version-currency`'s design note names
   `ROADMAP.md`'s shipped-release table among the *legitimate* stale-version sites, and scopes that
   subcheck to `README.md` alone, because a tree-wide version sweep *"surfaces over 800 occurrences across
   30+ distinct historical version strings, almost all of them legitimate"*. That scoping is correct and is
   not reopened here. It is also exactly why this rot was invisible for twenty-eight releases.
4. **The only other instrument that reads the file reads its location, not its content.**
   `book_structure`'s `ROOT_PAGES` holds `ROADMAP.md` as *"the surviving roadmap (D13); the book's copy is
   merged into it"* — it asserts the file stays at the root and out of the book, and nothing about what it
   says.
5. **The derivation this needs already exists.** `errata_tracking` takes the shipped set from the release
   records' **file names** (RFC-0.55-001 D9), chosen over a `**Version:**` line because *"a file name
   cannot be left out"* — after thirteen consecutive records failed to carry that field and the rule
   compared nothing since 0.42.0.

## Why this fails the project's design bar

A document whose stated purpose is *"the latest status and situation"* and which answers with August is a
document that misleads a reader who trusts it — the same defect the 0.56 line spent three RFCs closing in
checkers and procedure documents, in the one place where the reader is a newcomer deciding whether to
trust the project at all. The project's bar is that an API or a document must be one *"for users not to be
confused or misunderstand"*. A roadmap twenty-eight releases behind fails it by the plainest reading.

It also fails the bar in the way the 0.56 line keeps finding: the gap is **disclosed but not fixed**. The
stale snapshot carries a note saying it is stale. Disclosure is the right move when nothing better is
available (RFC-0.56-003 A2 rests on exactly that), but here something better is available — the history is
in `releases/`, derivable, and the forward plan is the owner's to state.

## The decisions

**D1 — the shipped section links the records; it never retells them.** Each shipped milestone appears as a
row naming the version, its date and its one-line subject, linking `releases/<v>.md`. The release record
stays the single account. `v0-release-cycle.md` already rules on this shape for the GitHub Release body:
*"the record is linked, never copied — two drifting copies of one fact is the E-114 family."* Retelling
twenty-eight releases in the roadmap manufactures the second copy this project exists to prevent.

**D2 — the forward-looking half is either rewritten as the current plan or retired to
`docs/src/history/`.** A snapshot of what was being weighed in 2026-08 is a historical record, and
`docs/src/history/` is where this project keeps those (11 pages today, including `v0.7-release-notes.md`).
It does not stay inside the document whose job is the present, wearing a note that says to disregard it.
**Which of the two it is — rewritten or retired — is the owner's, not the implementer's**, because the
forward plan is the owner's to state. The implementation may not invent one. **What it may not produce is
the third outcome**: the snapshot retired and nothing in its place. A file named `ROADMAP.md` holding only
a shipped-release table is a history page wearing a plan's name, and it would pass D3 while answering none
of *"where is this going"*. If there is to be no forward plan, the document is renamed or merged into the
history it actually is.

**D3 — a `roadmap-currency` subcheck, deriving its population from the tree.** Every shipped milestone,
read from `releases/*.md` **file names** via the derivation `errata_tracking` already uses, appears in
`ROADMAP.md`'s shipped table. It **names no version and holds no count**: a typed list or figure here
would be the E-125 shape — a population typed into a checker instead of derived from the thing it is
about. It **fails closed**: a table it cannot find or parse is a disagreement, not a skip, in the shape
`readme_counts` established (*"A claim that cannot be found or parsed is a disagreement, not a skip"*).

**D4 — the forward plan carries the milestone it was last affirmed at, and the check reads it.**
`ROADMAP.md` carries one field — `**Forward plan affirmed:** <milestone>` — and `roadmap-currency` compares
it with the latest shipped milestone, from the same `releases/*.md` file names D3 derives. Behind is **red**.

This judges **no content whatsoever**: it cannot know whether the plan is good, or right, or followed. What
it converts is the one thing that actually went wrong here — *"the plan might be from August, and no one
can tell"* becomes *"the plan was read and affirmed at 0.56.0, or the gate is failing."* Twenty-eight
releases passed with nobody remembering to look; a design that answers that by asking the owner to remember
next time is not a design.

**The cost, stated.** This project cuts a release every few days, so *affirmed at the latest shipped
milestone* means reading the plan at every cut and touching one line — usually to confirm it, occasionally
to change it. That is the cadence the cut already runs at, and the cut is the only moment the project
reliably stops to check anything. **A looser rule is available and is the owner's to choose** (affirmed
within the last N milestones, N written and not derived); the recommendation is per-cut, because any N
above one re-admits a window in which the plan is stale and the gate is green.

**Accepted as written on 2026-12-22**, which carries the recommendation: **per-cut**. The cadence stays the
owner's to loosen, and doing so costs one written constant — but it is settled unless they say otherwise,
and the implementation builds per-cut.

**D5 — the check's own bound is stated in its PASS line.** With D4 in place, what it still cannot judge is
the plan's *content* — only its age. It cannot judge that a row's subject is *true*, that the plan is any
good, or that the links resolve to the right record. That is the same weak predicate `standards-mapping` discloses
(*"a path that resolves is not the same thing as a row that is still true"*), and it is disclosed the same
way, in the module doc and in the line the subcheck prints. A reader must not be able to take a green
`roadmap-currency` for a current roadmap.

**D6 — `version-currency` is not widened.** Its scoping to `README.md` is reasoned and stands. This
subcheck reads the roadmap for *presence of shipped milestones*, not for *absence of stale version
strings*, so the two do not overlap and neither needs the other's exemption.

## What this does not do, so a green is not over-read

- It does not make the roadmap's forward half correct, or judge a word of it. Nothing can; that half is the
  owner's statement of intent, and an instrument that claimed to judge it would be the self-supplying
  shape. D4 holds its **age**, which is a different and checkable fact, and a reader must not take a green
  for a good plan — only for a recently-read one.
- It does not check the `CHANGELOG.md` or the documentation corpus. Those are their own subjects — the
  changelog's duplication of the release records is measured and still awaiting the owner's ruling, and
  the corpus sweep is RFC-0.57-002.
- It does not read the roadmap's prose for staleness of any other kind.
- It adds a subcheck, so **`consistency-check --all` goes 37 → 38**, and every document asserting 37 must
  move in the same commit — the touch-point `ships-in` established at 0.55 when it took the count 36 → 37.

## Acceptance criteria

1. `ROADMAP.md`'s shipped section names every milestone in `releases/`, each linking its record, with no
   release retold in the roadmap's own prose.
2. The 2026-08 options snapshot is gone from `ROADMAP.md` — rewritten as the current plan or moved to
   `docs/src/history/` with its links repointed, per the owner's ruling on D2.
3. `roadmap-currency` exists, derives the shipped set from `releases/*.md` file names by the same function
   `errata_tracking` calls, and holds no version string or count of its own.
4. **A mutation of the shipped table makes it RED by name**, and a mutation of the forward plan's *prose*
   does not (the control that the check judges presence and age, not content).
5. A table that cannot be found or parsed is RED, not a skip, with its own named test.
6. **An affirmation field naming a milestone behind the latest record is RED by name**, and one naming the
   latest is green — both shown, since a check that cannot go red on the thing it was built for is the
   shape this project keeps finding. A missing field is RED, not a skip.
7. The subcheck's PASS line states what it did not judge, per D5 — in particular that it holds the plan's
   age and not its worth.
8. `consistency-check --all` passes at 38 subchecks, with every document asserting the count moved in the
   same commit; `cargo fmt --all --check` clean; `cargo xtask test-all --no-qemu` exit 0.

## Amendment 1 — 2026-12-28, accepted by the owner

The owner chose to rewrite the plan (D2), approved its text, its order and `0.58` for its first step, and accepted the two changes below.
**Where this section and the text above disagree, this section holds.**

**A1 — D2 is carried out.** The approved plan is in `ROADMAP.md`. The former roadmap is whole in `docs/src/history/roadmap-to-0.27.md`.

**A2 — the affirmation is the owner's, and says so. This is the first workaround the RFC kept.** D4 asked for a field and a check, and did not
say who affirms. The easy way to turn that check green was for whoever makes the release to change the version, and the document would then
say that the owner had confirmed something they never saw. The line is now
`**Forward plan affirmed by the owner:** <version>, <YYYY-MM-DD>`. The question is part of the request to start a cut
(`v0-release-cycle.md`). The check cannot know who typed the line, and says so.

**A3 — which versions the check accepts.** Not older than the newest release record, and not newer than the workspace version. The owner answers before
the cut, so the line may name the release being made before its record exists. It can never name one beyond that.

**A4 — the table of releases is held to the changelog. This is the second.** Since RFC-0.57-004 every release has a heading with its date and its subject, on `CHANGELOG.md` or
a history page. A typed table is a second copy, which D1 itself forbids. The owner wants the plan with its history, so the
table stays, and each row must equal its heading in date and subject and link the version's record. When a row is missing or wrong, the
check prints the correct one. Rows are newest first.

**A5 — how many subchecks there are is what the tool prints.** Criterion 8's *38* is out of date.

**Acceptance criteria, added or replaced:**

9. A row with a changed date, a changed subject, or another version's record is RED, each with its own message and the correct row printed. A version with a record
   and no row is RED, and so is a row for a version with no record.
10. The affirmation line is RED when it is missing, appears twice, cannot be parsed, names a version older than the newest record, or names one
    newer than the workspace version.
