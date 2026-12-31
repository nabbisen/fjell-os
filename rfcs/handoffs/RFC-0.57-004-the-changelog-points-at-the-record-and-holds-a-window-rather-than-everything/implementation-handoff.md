# Developer Handoff — RFC-0.57-004

**Governing RFC:** [RFC-0.57-004](../../accepted/RFC-0.57-004-the-changelog-points-at-the-record-and-holds-a-window-rather-than-everything.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-28. What follows is the order as it was given, and no task any more.

RFC-0.57-006 is accepted and pushed, and no erratum is open. **Start from the current `main`.** This handoff directs
execution and does not redefine the RFC. **Read Amendment 1 first: it overrides the text above it**, and it withdraws D2. If
you find a design conflict, stop and report it.

| | |
|---|---|
| **Yours** | `tools/fjell-consistency-check`, the `changelog` command, `CHANGELOG.md`'s layout, the new history pages and `SUMMARY.md`, `v0-release-cycle.md`, `release-handoff.md` step 8 |
| **Not yours** | `rfcs/ERRATA.md`, `v1-limitations.md`, `rfcs/done/`, `releases/`, and **the words of any released section** |

## §1 What this line is for

A reader of `CHANGELOG.md` cannot reach a release's evidence, and the file only grows. When you finish, each version in it
links its record, it holds ten releases, and a gate names the section to move when an eleventh arrives.

**The state today, measured on the commit before this handoff** (measure again, and trust yours): 4,623 lines, 44 version
sections, no link definition. At N = 10, `0.47.0` to `0.56.0` stay and 34 sections retire: 7 to `changelog-0.4x.md`, 10 to
`-0.3x`, 15 to `-0.2x` and 2 to `-0.1x`. The RFC's own figures were taken before `0.56.0` and differ.

## §2 Order of work

**Stage 1 — one reader of sections.** `extract_changelog_section`, in `release_records.rs`, reads the last section through to
the end of the file, *Previous releases* included. Show that with a failing test, then make a section end at the next
second-level heading of any kind. **`release-notes` output is unchanged for every version that has a record** (criterion 4 as
amended): capture it for all of them before and after, and compare bytes. Stage 3's link definitions go at the foot of the
file, so they must not enter a section either.

**Stage 2 — one lookup.** Given a version, it finds its section in `CHANGELOG.md` or on the one history page A3 names. Rule 1
of `release_records` uses it, and so does everything else that asks where a section is. A section in both places is an
error, not a preference.

**Stage 3 — the link definitions (D1, A4).** `[0.56.0]: releases/0.56.0.md` at the foot of `CHANGELOG.md`, relative. On
history pages it is the absolute repository URL, because the book does not contain `releases/`. The eight versions before
`0.21.3` have no record: their page says so in one sentence, and they get no definition. The rule *no record, no link* is
derived from whether the record exists, not from a list of versions. No heading changes by a byte.

**Stage 4 — the window (D3, A2).** `v0-release-cycle.md` states N once, in a sentence a person reads, and the checker reads it
there. No N and no floor in the source. If the sentence is missing or unreadable the gate is red, not at some default. The
window is counted from the **changelog's headings**, so the gate speaks in the commit that adds the eleventh section.

**Stage 5 — `cargo xtask changelog retire` (A3), then the migration made with it.** Not by hand: the migration is the
command's first test on real data. It moves the last section and its definition, creates the page if needed, and refuses if
the text would change or the destination already holds that version. **If it stops half way, nothing may be lost:** write the
destination first, check it, then shorten the source. A run after an interruption either finishes the move or says exactly
what it found. Newest first on every page.

**Stage 6 — the documents.** `release-handoff.md` step 8 carries A5's rule: from `0.57.0` a section says what changed for
someone who uses or maintains Fjell OS and what they must do, under Added, Changed, Deprecated, Removed, Fixed and Security,
and the measurements stay in the record. It also says to run `changelog retire` when the gate asks. The cycle document's
artifact list and criterion 7 follow. The closing pointer of `CHANGELOG.md` names the new pages.

## §3 Traps

1. **Old text will meet checks it has never met.** `CHANGELOG.md` is outside the book, and the history pages are inside it. If
   `closed-erratum-prose`, `doc-counts`, `doc-links` or another goes red on a retired section, **do not edit the section.**
   Tell me which check, which line, and how that check already treats `docs/src/history/`.
2. **`0.18.3` is the longest section because older releases were folded into it.** It moves as it is.
3. Nothing in the tree links to a changelog heading today; I searched for `CHANGELOG.md#`. Search again before you move.
4. `README.md` and `crates/fjell-os/README.md` send readers to the changelog. Check that what they say of it stays true.
5. Test fixtures hold their own text. A fixture read from the live file breaks on the tree a cut stands on (E-169).

## §4 Mutations, each with the failing test or the gate's line named

- one definition removed; one pointing at another version's record;
- a heading parse that yields nothing;
- a retired section in neither place; the same section in both;
- N changed in a scratch tree; the sentence that states N removed;
- an eleventh section added with no record;
- the retired text altered by one byte;
- `retire` stopped between its two writes.

## §5 What to run

`cargo xtask consistency-check --all`; `cargo xtask host-lib-tests`; `cargo test` for the crates you touch;
`cargo xtask test-all --no-qemu`; `mdbook build` to a scratch directory; `cargo fmt --all --check`. **No QEMU tier**: nothing
here reaches the image, and if a prebuilt moves, something is wrong. The subcheck count is whatever the tool prints.

Show the move is exact: every section of the old file, compared byte for byte with where it now is, by a script that is not
the command itself.

## §6 Review request

One file, `.git-exclude/review-requests/review-request-0.57-004.md`: each criterion as amended with its evidence, the mutation
table, the byte comparison, and anything you are unsure of. Do not push; I review first.

**From the last review, for every line:** do not stop processes by name (`pkill -f`). The owner runs virtual machines on this
computer. Stop only a process you started, by its id.
