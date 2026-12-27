# RFC-0.57-004: The changelog points at the record, and holds a window rather than everything

**Status:** Accepted — accepted 2026-12-27
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-22, in the 0.56 line, before the 0.56.0 cut
**Author:** architect

**Errata:** this RFC resolves no register entry and files none. The cycle document's rule — *"the record is
**linked, never copied** — two drifting copies of one fact is the E-114 family"* — was written about the
**GitHub Release body**, and `release-notes` satisfies it there. No document in the tree claims the
changelog itself links anything, so nothing over-claims and there is nothing to file. What follows is a gap
between a rule and the one document it was never applied to, which is a design question and not a drift.

**What the owner asked, and what this answers.** The note queued for this cut said the changelog *"tends to
become bloated"* and that <https://keepachangelog.com/en/1.1.0/> *"may be helpful"*. It is: the form that
standard uses for a version heading is the mechanism this RFC needs, and the file already carries one half
of it, unused, 43 times.

## What is true now, measured

All figures taken at `7c1d9f3`, counted in this tree.

1. **The file is 4,507 lines and 43 version sections**, median section **105** lines, longest **357**
   (`0.18.3`). The 34 sections from `0.22.0` to `0.55.0` are **3,624** lines, 80% of the file, and average
   **107** lines each. At the project's release rate the file grows by roughly that much per release,
   whatever any one entry does.
2. **No section links its own release record. One mentions it in prose.** Counted by parsing each
   `## [<v>]` heading and looking for `releases/<v>.md` inside that section: **0 of 43** carry it as a
   Markdown link or URL, and **1 of 43** names the path at all — `0.55.0`, in a sentence about a check.
   *(An earlier figure in this session said "8 of 43". That was a grep for the substring `releases/` across
   the whole file; all eight hits are prose about **other** releases' records — "`releases/0.50.0.md` says
   its first line…" — and none is the section's own. A text match is a hypothesis, not a finding, and the
   corrected count is worse than the one it replaces.)*
3. **Every one of the 43 headings carries a `[version]` bracket, and the file has 0 link reference
   definitions.** `grep -cE '^\[[^]]+\]:'` returns zero; the single line beginning with a bracket
   (line 303, `[PASS]` in prose) is not one. Keep a Changelog brackets the version **because it is a link**;
   here the bracket renders as literal text in every renderer. The anchor the remedy needs is already
   written 43 times and points nowhere.
4. **The Release page does link the record, so the reader on GitHub is served and the reader of the file is
   not.** `release_preflight::release_notes` appends
   `Release record: https://github.com/{repo}/blob/{version}/releases/{version}.md` — tag-pinned,
   generated, one line. The asymmetry is the whole defect: the README points a reader at `CHANGELOG.md`,
   and from there the evidence for 42 of 43 releases is unreachable without knowing the convention.
5. **The gate requires one section per record, so the file cannot shrink by retiring recent entries.**
   `release_records.rs` rule 1 is *every `releases/<v>.md` has a `## [<v>] — ` CHANGELOG section*; there are
   **35** records, `0.21.3` upward, so **35** sections are mandatory where they are. Rule 2 asks the
   converse of sections at or above the **derived** floor — the lowest version holding a record, `0.21.3`.
6. **Exactly 8 sections sit below that floor, 782 lines, 17% of the file.** They have no record, and no rule
   touches them in either direction.
7. **The file has already done this once.** Its last line reads *"See `docs/src/history/` for v0.1.x–v0.9.x
   release notes."* `docs/src/history/` holds 11 pages and one directory. Retirement is this project's own
   established answer, applied at v0.10 and never again.
8. **`CHANGELOG.md` is deliberately out of the book** (`book_structure`'s `ROOT_PAGES`: *"those four files
   are what a visitor to the repository sees first, so they stay at the root and out of the book"*), so a
   **relative** link from it resolves where it is read and an absolute repository URL is not needed. This
   was checked before it was assumed; the opposite assumption would have put a URL in 43 places.

## Why this fails the project's design bar

Two different failures, and the second is the one the owner named.

**A reader of the changelog cannot reach the evidence.** The project's rule that a record is linked rather
than copied exists so that one fact lives in one place. The changelog is where that rule matters most — it
is the narrative, the record is the evidence — and it is the one document the rule was never applied to.
Item 4 measures the result: the same release, read on GitHub's Releases page, links its record; read in the
file the README sends you to, it does not. *"APIs and UI/UX for users not to be confused"* is failed by a
document whose two renderings disagree about whether the evidence exists.

**"It tends to become bloated" is a growth problem, and no per-entry rule touches it.** Item 1's arithmetic
is the argument: ~107 lines per release, every release, with a median entry that is not extravagant. Item 5
is why the obvious lever does not exist — the gate requires one section per record, so the file cannot be
made shorter by writing shorter entries about the same releases, only by holding fewer of them. Any remedy
that trims once and adds no rule is the shape this project keeps catching: a cleanup where a mechanism was
needed.

## The decisions

**D1 — every version section's bracket becomes a link to that version's record.** A reference definition per
section, in Keep a Changelog's own layout, at the foot of the file: `[0.55.0]: releases/0.55.0.md`, relative
(item 8). **The headings do not change by a single byte** — the bracket is already there, and a reference
definition is what gives it a target — so `release_records.rs`'s `## [<v>] — ` match, the section extractor
and every other reader are untouched. A subcheck derives the expected definition from each heading's own
version, fails when one is missing or points anywhere else, and **fails closed** when the heading parse
yields nothing, for `readme_counts`' recorded reason.

**D2 — `release-notes` emits the definition too, pinned at the tag.** The Release body gets
`[<version>]: https://github.com/{repo}/blob/{version}/releases/{version}.md` beneath the section, so the
bracket is a live link there as well, pinned where that page is frozen. **The existing `Release record:`
line stays**: every published Release since `0.48.0` carries it and the cycle document states it normatively,
so removing it is a separate decision and not this RFC's. The two links in a Release body are not the E-114
shape — both are produced by one function from one argument, so neither is maintained and neither can drift
from the other.

**D3 — the changelog holds the most recent N releases, N is declared where policy lives, and the floor is
derived from it.** The **size** is what `v0-release-cycle.md` states — *"the changelog holds the most recent
N releases; older entries are in `docs/src/history/`"* — and the checker reads N from there, deriving the
floor as the Nth newest record. **A declared floor was drafted first and is rejected:** a floor only moves
when somebody moves it, so a file governed by one grows exactly as it does today until a person remembers,
and *"someone remembers"* is the absence of a design — especially here, where the defect being answered is a
file nobody pruned for 34 releases. A declared size advances the floor **every release, by arithmetic**, and
the gate names the section that must move. Retirement then is not an act of initiative but a step the cut
is told to take, recorded in that cut's record like any other.

**Proposed N = 10, and the arithmetic is the argument.** File size settles at roughly N × the median entry:
**10 × 105 ≈ 1,100 lines** against today's 4,507, with the ten most recent releases — about three weeks of
this project's rate — readable without scrolling past history. N is the one number in this design; it is a
policy, it lives in the cycle document and not in the instrument, and the owner may set it to anything
without any code changing.

**Rule 1 is restated, not weakened.** `release_records.rs`'s *every record has a section* becomes *every
record's section exists and is reachable*, resolved by **one** lookup function reading `CHANGELOG.md` and the
declared history pages — so the record-to-section binding is exactly as strong as today and no second
resolver appears, which is RFC-0.56-002 Amendment 2's constraint applied here for the same reason.

**D4 — the migration is stated at its real size, and the 8 pre-floor sections are its first step and not
its substance.** At N = 10, measured: the newest ten sections are **1,205** lines and **33 sections, 3,290
lines, retire** — of which **8** (782 lines) are already below the derived record floor and touched by no
rule in either direction (item 6), and **25** are inside today's rules and move only because D3 says where
they live. The 8 can move before D3's machinery exists; the 25 cannot, and pretending otherwise would be the
cleanup-without-a-mechanism this RFC's own premise rejects. Retired sections go to `docs/src/history/` under
their era's page, listed in `SUMMARY.md` so `summary-completeness` stays green, with the file's existing
closing pointer extended to name them. After the one migration, **one section retires per release**, named
by the gate.

**D5 — a per-entry line ceiling is considered and rejected, and the measurement is why.** A declared maximum
per section, with exemptions carrying reasons that go stale, is this project's established shape and it was
the first thing drafted here. Measured against the file it would govern — the last 15 sections, `0.41.0` to
`0.55.0`, median **111** lines and longest **176**: a ceiling of 120 would have been exempted **5 times in
15 releases**, one cut in three, and one of 180 bounds nothing that has ever happened. So any ceiling tight
enough to bound growth is exempted routinely, and **a limit that is routinely exempted is theatre** — it
converts a judgement about prose into a form to fill in. It also bounds an entry and not the file: 43
entries at a perfect 100 lines is still 4,300 lines. D3 bounds the file, which is what was asked for. *(The
number itself was the other problem: there is no source in the tree a ceiling could be derived from, so it
would be a literal chosen to fit today's median — the shape caught in RFC-0.57-003's first draft.)*

**D6 — one more thing this does not become.** The window does not retire a version whose Release page could
still need regenerating: `release-notes` reads the section from `CHANGELOG.md`, so the floor is never within
the release being cut. Stated as a decision because it is a one-line constraint that is invisible until it
breaks a cut.

## What this does not do, so a green is not over-read

- **It does not judge a section's prose.** Nothing here reads whether an entry is clear, complete, or
  honest about the release. The subcheck resolves a definition and a path.
- **It does not make the linked record true**, or check that the record is about the same release in
  anything but its name. A record naming a clean clone nobody ran is still anchored by its own gate's
  stated bound, not by this one.
- **It does not bound what a section says about figures the record also holds.** Each section's figures are
  a cut-time statement, correct as of that release and not back-filled; a check comparing them with today's
  tree would be wrong, not useful.
- **It changes no heading and no existing parse**, which is the point of D1's form and also the limit of
  it: a renderer that does not implement reference definitions shows the bracket as text, exactly as all 43
  do today.

## Acceptance criteria

1. Every version section's definition exists and resolves; removing **one** definition makes the subcheck
   **RED by name**, naming the version and the expected path, and pointing it at the wrong version's record
   is RED for a different stated reason.
2. A heading parse that yields no sections is **RED**, not a pass over nothing, with the reason in the
   message — the `required_evidence` control.
3. The 43 brackets render as links: shown by the definition count equalling the heading count, derived both
   times from the file, with neither number typed into the check.
4. `release-notes <version>` emits the tag-pinned definition and the existing `Release record:` line, shown
   on real output for the version being cut, and its test asserts both by parsing, not by substring.
5. The retired sections are in `docs/src/history/`, listed in `SUMMARY.md`, and
   `cargo xtask consistency-check --all` is green including `summary-completeness`, `doc-links`,
   `prose-in-the-book` and `release-records`.
6. **A record whose section has been retired still resolves**: a test retires a section in a scratch tree,
   and `release-records` finds it in the history page and stays green — then the same tree with the section
   in neither place is RED, naming the version.
7. **N is read from `v0-release-cycle.md`**, and a test shows N changed in a scratch tree changing which
   sections the gate asks about, with **no N and no floor literal in the checker's source** (E-125).
8. A section older than the window still sitting in `CHANGELOG.md` is **RED**, naming that version and where
   it belongs — the half that makes the window advance rather than merely exist.
9. `cargo xtask consistency-check --all` PASS and `cargo fmt --all --check` clean. This RFC adds **one**
   subcheck; with RFC-0.57-001's and RFC-0.57-002's that is 37 → 40 if all three ship in 0.57, and whichever
   lands last moves the documents asserting the count.

## Amendment 1 — 2026-12-27, at acceptance

The owner accepted this RFC and asked that it be checked against the project's philosophy. The direction and N = 10
stand. Five things did not survive the check. **Where this section and the text above disagree, this section holds.**

**A1 — D2 is withdrawn, because it would do nothing.** `release_notes` publishes a section's **body** and leaves its
heading out, so the bracket D2 meant to turn into a link is never on the Release page. The existing `Release record:`
line already serves that reader. Acceptance criterion 4 becomes: `release-notes` output is unchanged.

**A2 — the window is counted from the changelog's own headings, not from the records.** D3 took the Nth newest *record*.
At a cut the section is written first, in the reviewed candidate, and the record last. Counted from records, the gate
would ask for the retirement only after the candidate had been reviewed and its CI read. Counted from headings, it asks
in the commit that adds the new section.

**A3 — a retired section goes to a page named by its version, moved by a command.** *"Their era's page"* left a person to
choose. The page is `docs/src/history/changelog-<major>.<tens>x.md`: `0.46.0` goes to `changelog-0.4x.md`. No page can
then grow without limit, and the lookup knows the one place to look. `cargo xtask changelog retire` moves the section and
its link definition, and refuses if the text would change. **The section to retire is always the last one in the file**,
and today's extractor reads a last section through to the end of the file. It must stop at the closing matter, or every
retirement would carry that along.

**A4 — a version with no record says so and has no link.** Criterion 1 asked for a link from every section, but the eight
before `0.21.3` have no record to link to. Their history page says that in one sentence. Links from history pages are
absolute repository URLs, because the book does not contain `releases/`.

**A5 — the figures move to the record. This is the workaround the first version kept.** The RFC rests on *"linked, never
copied"* and then declined, in *What this does not do*, to apply it to the figures a section copies from its record.
`0.56.0` shows the cost: its section opens with thirteen lines of tier counts, test totals, errata totals and subcheck
counts, all of them also in `releases/0.56.0.md`, and one had to be corrected in the changelog at the cut review. From
`0.57.0` a section says **what changed for someone who uses or maintains Fjell OS, and what they must do**, under Keep a
Changelog's headings: Added, Changed, Deprecated, Removed, Fixed, Security. The cut's measurements are in the record,
one link away. `release-handoff.md` step 8 states this and the cut review reads for it. **No check enforces it**: what
belongs in prose is a judgement, and D5 already says why a limit on length is not a substitute. Released sections are not
rewritten.

**Acceptance criteria added:**

10. Adding an eleventh section turns the gate **RED** before any record exists, naming the section to retire and the
    command that retires it.
11. `cargo xtask changelog retire` on a scratch tree leaves the moved section's text byte-identical, takes nothing from
    the closing matter, and is refused when the destination already holds that version.
12. `release-handoff.md` step 8 carries A5's rule. The subcheck count is whatever the tool prints at the time: criterion
    9's *"37 → 40"* was already out of date at `0.56.0`, which has 38.
