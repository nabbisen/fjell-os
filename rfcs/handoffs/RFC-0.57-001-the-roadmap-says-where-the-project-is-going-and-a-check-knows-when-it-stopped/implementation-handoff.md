# Developer Handoff — RFC-0.57-001

**Governing RFC:** [RFC-0.57-001](../../accepted/RFC-0.57-001-the-roadmap-says-where-the-project-is-going-and-a-check-knows-when-it-stopped.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-31. What follows is the order as it was given, and no task any more.

**Read Amendment 1 first: it overrides the text above it.** Start from the current `main`. This is small and touches little that RFC-0.57-002 touches, so do
it while a round of that RFC is in review. Keep the two in separate commits and separate review requests.

| | |
|---|---|
| **Done already, by me** | the forward plan, the old roadmap's move to `docs/src/history/`, the owner's question in `v0-release-cycle.md` |
| **Yours** | the table of releases in `ROADMAP.md`, the `roadmap-currency` subcheck, one line in `release-handoff.md` |
| **Not yours** | **every word of `ROADMAP.md` above *What has been released*.** The owner approved it. If a sentence is wrong, tell me |

## §1 The table

Under *What has been released*, replace my paragraph with one sentence and a table: `Version`, `Date`, `What it was about`. One row per
release record, newest first. The version links `releases/<version>.md`; the date and the subject are the changelog heading's, unchanged.
Keep the links to the history pages and the old roadmap. Produce the rows from the headings with a script, not by hand.

Then add to *How this plan is kept*, and nothing else there: *"A check fails when that line is older than the latest release. It knows the
plan's age. It does not know whether the plan is good, or who wrote the line."* Its first half is the owner's approved wording, left out until it is true.

## §2 The subcheck, `roadmap-currency`

- **The releases come from the names of the record files**, by the function `errata_tracking` uses for its shipped set. If it is private, move it to the
  library and let both call it. No second derivation.
- **Dates and subjects come from RFC-0.57-004's reader** (`changelog::blocks` and the history pages). If you need the date and the subject apart, extend that module, do not parse
  a heading again.
- The affirmation line follows A2 and A3. The workspace version comes from `workspace_version`.
- It is red, not skipped, when it cannot find or read the table, the line, or the records.
- Its PASS line says what it did not judge: whether the plan is good, whether a subject is true, and who wrote the affirmation.
- No version and no count in its source.

## §3 `release-handoff.md`

Where the changelog step is, add that the release's row goes into `ROADMAP.md` when its record is written, and that the check prints the row.
Point to the cycle document for the owner's question. Do not repeat its text.

## §4 Mutations, each with the failing test or the gate's line named

A row removed; a date changed; one word of a subject changed; a link to another version's record; two rows swapped; a row for a version with no record; the
table removed; the affirmation missing, doubled, unreadable, older than the newest record, newer than the workspace version. **And two controls that must stay
green:** a word changed in the plan's prose, and the affirmation naming the workspace version before its record exists.

Test fixtures hold their own text and are never read from the live files (E-169).

**Also walk one cut on a scratch copy:** raise the version, add a changelog section, move the affirmation, write the record, add the row. Show what each gate says
after each step. The order the gates ask for must be one a person can follow.

## §5 What to run, on the commit you hand over and before each commit

`cargo xtask consistency-check --all`; `cargo xtask host-lib-tests`; `cargo test` for the crates you touch; `cargo xtask test-all --no-qemu`; `cargo fmt --all --check`. No QEMU tier.

## §6 Review request

`.git-exclude/review-requests/review-request-0.57-001.md`: each criterion as amended with its evidence, the mutation table, the walked cut, and anything you are unsure of.
Check each sentence against the tree before you send it. Do not push; I review first. Stop only processes you started, by id.

## §7 Accepted 2026-12-31: this RFC's work is done

Accepted: `1ac5624e`, `7338e83e`. All ten criteria are met. The walked cut answers the question that mattered: the affirmation can move before the record exists, the row is asked for only afterwards, and no step contradicts another gate.

Your six points: 1, 3, 4 and 5 stay as you built them. On 2, escaping is right.

**What I changed**

- *"Every release is a row"* was false. The repository has tags older than `0.21.3`, and those releases have no record. The sentence now says which releases have a row.
- The crate had three copies of the function that reads the shape of a date, and this work added a fourth inside `changelog.rs`. All callers now use `status::is_date`.

**Next:** nothing to start yet. The 0.57.0 candidate begins when the owner authorises the cut, with its own handoff.
