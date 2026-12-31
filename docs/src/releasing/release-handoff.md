# Preparing a Release Candidate

**Read against the tree at:** 0.57

What to do, and in which order, so that a release can be reviewed. This is step 2 of [Releasing a Version](./v0-release-cycle.md#the-order).

**You prepare it, and then you stop.** You do not review it, tag it or publish it, and you do not call it ready. If this page and *Releasing a Version* say different things, stop and ask. Do not settle it in a commit.

## 1. The order

**Work from top to bottom.** The numbers are the ones that released records cite. That is why 13 to 15 stand before 11.

| Step | What you do |
|---|---|
| 1 | Check [the four conditions](./v0-release-cycle.md#when) |
| 2 | Write the new version in [all eight places](#3-the-eight-places-of-the-version), and take the readiness summary again. All of it in one commit |
| 3 | Read `crates/fjell-os/README.md` against what this release changes, and correct it. It is the page that crates.io will show |
| 4 | `cargo xtask build` |
| 5 | [Record the digests of the images again](./reproducibility.md#after-a-change-to-an-image), and read the difference |
| 6 | `cargo xtask abi-snapshot --verify`. *Added*, *Removed* and *Changed* must be 0 |
| 7 | [Move the RFCs](#step-7-the-rfcs) of this release to `rfcs/done/` |
| 8 | [Write the changelog](#step-8-the-changelog) |
| | **Commit.** The next step needs a clean tree |
| 9 | Run [criteria 1 to 7](./v0-release-cycle.md#exit-criteria), and keep what they print. **The full `test-all` first, alone, until it has ended.** Then `release-rehearsal` |
| 10 | [Make the trust report](#step-10-the-trust-report) |
| | **Commit, and push.** This is the release commit |
| 13 | Read what CI said about it, in two runs: [criterion 9](./v0-release-cycle.md#criterion-9-what-did-ci-say) |
| 14 | Read how old the toolchain and the actions are: [criteria 10](./v0-release-cycle.md#criterion-10-is-the-toolchain-current) and [12](./v0-release-cycle.md#criterion-12-are-the-actions-current) |
| 15 | Read the advisories: [criterion 11](./v0-release-cycle.md#criterion-11-is-anything-known-to-be-wrong-with-the-dependencies) |
| 11 | Write the record, `releases/<version>.md`, with [its thirteen items](#4-required-evidence), its line at the foot of `CHANGELOG.md`, and its row in the table of releases in `ROADMAP.md`. Commit |
| 12 | Run criterion 6 again. Some checks speak only when the record is there: an erratum that was due in this version is late from now on. Report it, and do not close it yourself |
| 16 | Clone the committed tree into an empty directory, and run `cargo xtask consistency-check --all` there |
| 17 | Stop, and [ask for the review](#6-the-review-request) |

### Eight things that look right

Each of them went wrong in a real release, and most of them looked like success.

| Trap | It looks right | What is true |
|---|---|---|
| 1 | You changed the version in `Cargo.toml` | It stands in eight places. If the two `Cargo.toml` files differ, the workspace does not resolve, and nothing at all can run |
| 2 | You recorded the digests, and `git diff` is empty | You recorded them before the build. The order is: version, build, record, read the difference. **A few changed lines are right**, and their number proves nothing. [Only a second build does](./reproducibility.md#after-a-change-to-an-image) |
| 3 | The ABI check says `Added: 2`, and you record the snapshot again | What is added is recorded in the change that adds it. If something is left for you, a check failed earlier. Report it |
| 4 | `rfcs/accepted/` is empty now, and you delete its `README.md` | Git keeps no empty folder, and `consistency-check` then fails for everybody who clones. That is what the file is for |
| 5 | `git add -A` is quicker | It once took 44 files into a release that nobody meant. Name each path |
| 6 | You ran `git add` | It stops at a path that it cannot find, and then stages nothing. Read `git status --short` and `git diff --cached --name-only` before every commit |
| 7 | You run two things at once, to save time | Two runs of `test-all` write to the same disk image, both results are worthless, and neither says so. **A helper is the same risk:** whoever only has to propose a text must not be able to write the file, and you compare the proposal with the commits before you believe it |
| 8 | Gate 12 is red after the new version | It is right. The readiness page still names the last version. Take its summary again in the same commit, and you never see this |

### Step 7: the RFCs

```sh
cargo xtask rfc promote <version> --dry-run     # changes nothing
cargo xtask rfc promote <version>
```

It takes every RFC in `rfcs/accepted/` whose field `**Ships in:**` names this version: `0.57.0` and `0.57.1` both mean `0.57`. The number in the name of the file says when an RFC was written, and not when it ships.

- **Read the list that the dry run prints, and not its exit status.** It must be exactly the RFCs that this release implements. **If it surprises you, stop and ask.** Do not change a field to make the list fit.
- **A refusal is not a list of things to fill in.** It may ask for an `**Evidence:**` line. For an RFC that was built, writing it is part of this step. For one that nobody built, the line would be a false statement, **and every check would pass**.
- **It stages nothing.** It prints every path that it changed, the old and the new. Stage exactly these.
- It moves the rows in `rfcs/README.md`, under a heading for this release. A row holds the number, the title and the release, and nothing is added by hand.
- If you forget this step completely, no check notices. Only a move that is half done is red.

What it does, in five parts, is written at the top of `crates/fjell-tools/src/rfc_promote.rs`.

### Step 8: the changelog

- **Say what changed for somebody who uses or maintains Fjell OS, and what they have to do.** Use the headings of [Keep a Changelog](https://keepachangelog.com/): Added, Changed, Deprecated, Removed, Fixed, Security. Leave out the empty ones.
- **Say that the system can do something only when a node does it.** What exists as a format, or as a library with tests on the host, is called that. A service that starts, says so and ends is not a function (ruling on 0.7.0, RFC-v0.7.2-001). Until 0.15 this was not kept, and readers were misled for years (Errata E-205). No check looks at this. The reviewer does.
- **No measurements.** The numbers of tests, tiers and errata are in the record, one link away. No check looks at this either.
- Do not rewrite the section of a released version.
- If the check `changelog` says that the file holds too many versions, run `cargo xtask changelog retire` ([how it works](./v0-release-cycle.md#the-changelog-holds-a-window-and-points-at-the-record)).
- The link of the version, and its row in `ROADMAP.md`, need the record. They come in step 11. The checks `changelog` and `roadmap-currency` print the line that they want.

### Step 10: the trust report

The report is committed at a release, and at no other time. It cites the newest full `test-all`, with its commit, and says whether the tree was clean.

1. **Publish the summary of the run.** Section 6 of the report prints the command, after `Published copy:`. Replace `DECIDE-none-or-describe` in it with `none`, or with what was changed in the build for a test. If you leave it, the command refuses.
2. **Make the report again:** `cargo xtask trust-report`.
3. **Compare it with the run:** `cargo xtask trust-report --verify --require-published`. Without the last word, it also ends with 0 when it has compared nothing.

Between 1 and 2 the check `evidence` is red, because nothing cites the new file yet. Go on.

**`release-rehearsal` writes this file too**, in its Gate 6. If a `test-all` is still running then, the report says `(no summary.json found)`. Read its difference before you commit it.

## 2. What you leave to the reviewer

**[Criterion 8](./v0-release-cycle.md#criterion-8-do-the-pages-say-what-is-true): whether the pages say what is true.** If you believe that a row is false, say so in the review request. That is exactly what is worth finding. Do not change the row.

## 3. The eight places of the version

| | Where | What |
|---|---|---|
| 1 | `Cargo.toml` | `version`, under `[workspace.package]` |
| 2 | `crates/fjell-os/Cargo.toml` | the version of `fjell-abi` that it needs. Cargo cannot take this one from the workspace |
| 3 | `README.md` | the badge at the top |
| 4 | `README.md` | *Current version* |
| 5 | `docs/src/releasing/v1-readiness.md` | the heading `## Summary at <version>`. Run `cargo xtask readiness-check`, and make the four numbers below it agree with what it prints |
| 6 | `crates/fjell-os/README.md` | the address of the picture |
| 7, 8 | `crates/fjell-os/src/lib.rs` | the addresses of the two pictures for docs.rs |

**6 to 8 name a tag that does not exist yet, and that is right.** crates.io shows the page of a version for ever and loads its picture each time. An address that names `main` would change old pages later, or break them. The tag has no `v`. **No check reads these three.**

## 4. Required evidence

The record `releases/<version>.md` carries:

1. **The four conditions** for a start, each with what you saw.
2. **The table of the twelve exit criteria**, with the real output of each. Not the word *PASS*.
3. **The whole table of `release-rehearsal`**, with every row that it prints.
4. **The full `test-all`:** how many tiers, and the number of the run.
5. **What is in this release**, with one section for each RFC.
6. **The known limitations** at this release.
7. **An accepted risk, if and only if** a gate that should have stopped the release did not pass, and the owner accepted that in writing. Never write one to get past a red gate.
8. **The difference of the recorded digests:** which images changed, and why exactly these.
9. **The clean-clone check** (step 16) and the second run of criterion 6 (step 12), with their results.
10. **The CI runs of the release commit** (step 13). No summary, no badge, and no sentence that says *it runs in CI*:
    1. the run that the push started, and the one that you started, each with its number and the result of **every** job by name
    2. for each `fuzz-run` job its line `Done N runs in M second(s)`, with `M` at least 300
    3. the last run that the calendar started, with its number, its date and its commit
    4. for each red job: why, and at which step. Then the tag is blocked, or item 7 applies
11. **How old the toolchain is** (step 14): the pinned version, the current one, the distance in minor versions, and the command that said so. If it is more than three, the tag is blocked, or item 7 applies and says why staying behind is right **for this release**.
12. **The advisories** (step 15): the number of the run and its exit status, the packages that it checked for each lockfile, and the commit, the date and the age of the database. If the database could not be reached: which earlier run counts, and why its `Cargo.lock` is the same.
    For each finding, what it reaches. And how many advisories this project has published, from Gate 12.
13. **The line `**Cut review:**`, which is not yours.** It names the review of this candidate, and that does not exist yet. Leave the line out, and invent no path. **Gate 12 is red for this reason, and for no other.** Say so in the review request. It is not an accepted risk.
    The reviewer writes the line ([what it must say](./v0-release-cycle.md#required-artifacts-per-release)), and the table of the gates in the published record comes from the run after that.

## 4.1 How a record anchors them

The record has a section `## Required evidence`, with a table `| # | Item | Where in this record |` and one row for each item above. The third cell names a heading, a line or a table. For an item that does not apply it gives the reason: `n/a -- no gate was red`. An empty cell, `-`, `TBD` or a bare `n/a` fails.

The check `release-records` reads the numbers from the list above, so a new item there is asked of the next record. **It checks that a row is there, and not that it is true.** That is why item 9 asks for the result.

The record ends with a section `## Tag and publish` that says **Tag: Not applied.** It is replaced after the tag.

For the form, follow the newest record in [`releases/`](https://github.com/nabbisen/fjell-os/tree/main/releases).

## 5. What you do not do

- **Tag, push a tag, or publish.** Nothing on this page allows you to start a release.
- `git add -A`.
- Change [Known Limitations](./v1-limitations.md) or the [Standards Mapping](../compliance/standards-mapping.md) for criterion 8, or to make a check pass.
- Record the ABI snapshot again to make `Added` go away.
- Delete the `README.md` of a folder of RFCs.
- Write an accepted risk by your own judgement.
- Move the date of an erratum because `errata-tracking` refuses. Report it. It was right each time.

## 6. The review request

It goes into `.git-exclude/review-requests/`, which is not published. Say above all:

- **what looked right, and you checked it anyway**
- each statement in Known Limitations or the Standards Mapping that you think is no longer true
- each number that you derived again and found different
- the difference of the digests, and why exactly these images changed
