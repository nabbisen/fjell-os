# Releasing a Version

**Read against the tree at:** 0.57

How a version below 1.0.0 is released: when, in which order, what must be true first, and what to do when something goes wrong. Decided in RFC-v0.21.3-002. Version 1.0.0 takes the same way, and [some steps in addition](./release-checklist.md).

**This page says what is done, and not who may do it.** Who may act for the project is decided outside this repository. A step names a person only where that is what makes the step safe. The story behind each rule is in [the record](../history/release-cycle-record-to-0.57.md).

## When

Release when one piece of work is complete: an RFC, a large part of one, or an audit. **Do not save up finished work:** two finished pieces are two releases. A tag costs little. A release that nobody can check costs much.

**It may start when all four are true:**

1. The working tree is clean: `git status --short` prints nothing.
2. The work that it releases is complete and reviewed.
3. No review still asks for a correction.
4. The version is decided. `Cargo.toml` holds it, or the one before it.

## The order

| | Step | Where it is described |
|---|---|---|
| 1 | **Ask the owner** whether the forward plan still holds, and whether the release may start | [The owner is asked](#the-owner-is-asked-about-the-forward-plan-before-a-cut-starts) |
| 2 | **Prepare the candidate:** the version, the images, the RFCs, the changelog, the evidence and the record | [Preparing a Release Candidate](./release-handoff.md) |
| 3 | **Review it.** The reviewer is somebody who did not prepare it, and also judges criterion 8 | [The record and its review](#required-artifacts-per-release) |
| 4 | **Ask the owner for the tag, and for publishing the crates.** For this release, and never once for all | [Before the tag](#before-the-tag--re-read-the-cratesio-landing-page) |
| 5 | Read the crates.io page once more, and CI for the commit that gets the tag. Then tag | [Before the tag](#before-the-tag--re-read-the-cratesio-landing-page) |
| 6 | Look whether the GitHub Release is there | [After the tag](#after-the-tag--the-github-release-is-created-by-releaseyml) |
| 7 | Publish the two crates, and look at what crates.io serves | [After the tag](#after-the-tag--publish-the-crates) |
| 8 | Replace the end of the record, in a commit after the tag: the tag, what `git tag -v` said, the Release, and the two published crates | [The record](#required-artifacts-per-release) |

## Exit criteria

All twelve must hold before the tag.

**A green gate table is not a checked release.** `cargo xtask release-rehearsal` runs gates. It says at its end which of these criteria it ran, and names every one that it did not. **A gate that cannot run has not passed:** if Gate 10 says `CONFORMANCE-ONLY` because the
prover is missing, that is a failure.

| # | Criterion | Evidence | Runner |
|---|---|---|---|
| 1 | Workspace resolves | `cargo metadata --no-deps` ends with 0. If it does not, nothing below can run | by hand |
| 2 | Build clean | `cargo xtask build`, and the number of its warnings | by hand |
| 3 | Formatting | `cargo fmt --all --check` ends with 0 | by `release-rehearsal` (Gate 13) |
| 4 | Host tiers | `cargo xtask test-all --no-qemu` | by `release-rehearsal` (Gate 15) |
| 5 | QEMU tiers | `cargo xtask test-all`, with every tier passed and **none that says `SKIP`** | by `test-all` when QEMU is present |
| 6 | Mechanical gates | `cargo xtask release-rehearsal`, with its whole table | **is** `release-rehearsal` |
| 7 | CHANGELOG entry | The section of this version, with the right version and date and a link to its record, and the file within [its window](#the-changelog-holds-a-window-and-points-at-the-record) | by hand for the content; `release-records` and `changelog` check the rest |
| 8 | Docs match reality | No page says that the tree does what it does not do | by hand, [see below](#criterion-8-do-the-pages-say-what-is-true) |
| 9 | The release commit's CI runs read | Two runs, with the result of every job | by hand, [see below](#criterion-9-what-did-ci-say); `release-records` checks the *record* at the next release |
| 10 | Toolchain currency | The pinned version, the current one, and the distance between them | by hand (needs the network), [see below](#criterion-10-is-the-toolchain-current) |
| 11 | Advisories read | The run, its result, and the age of the advisory database | by hand (needs the network), [see below](#criterion-11-is-anything-known-to-be-wrong-with-the-dependencies) |
| 12 | Action currency read | Every action that CI uses, with its pinned and its current major version | by hand (needs the network), [see below](#criterion-12-are-the-actions-current) |

When a criterion does not hold, the release waits. The one other way is **an accepted risk, in writing, by the owner**. Nobody else writes one, and never to get past a red gate.

### Criterion 8: do the pages say what is true?

Only a person can judge that. Gate 12 checks that a file which a page cites exists, and not that the file still shows what the page says. Compare these with what this release changed:

- [Known Limitations](./v1-limitations.md) and [Standards Mapping](../compliance/standards-mapping.md), row by row
- the *Today* columns of [How Far the Requirements Are Met](../requirements/requirements-status.md), the [Design Rules](../design-rules/) and the [Threat Model](../security/threat-model-v1.md), wherever this release touches them
- every log that was newly promoted into `tests/evidence/`, together with the sentence that cites it

**Whoever prepared the candidate does not judge this.** They say what they doubt, and change none of these rows.

### Criterion 9: what did CI say?

**Read the run, and not the badge or `ci.yml`.** For four months no CI job had ever built this system. The badge was red, and eleven documents said that CI built it (Errata E-041).

Two runs of the release commit are needed, because neither has every job:

| Run | Only here |
|---|---|
| The one that the push started | `ci-pages` |
| One that you start by hand | `ci-fuzz-run`, `ci-miri` |

```sh
gh workflow run ci.yml --ref main       # main must be at the release commit
gh run list --workflow ci.yml --limit 10 --json databaseId,headSha,event,conclusion
gh run view <id> --json jobs
gh run view --job <job-id> --log | grep -oE 'Done [0-9]+ runs in [0-9]+ second\(s\)'
```

The record names both runs, in the row of criterion 9 or under a heading that names it: the word `push` and the number of the run, the word `dispatch` and the number of the run. `release-records` looks for exactly that. Below them stands the result of every job.

| What you see | Then |
|---|---|
| A red job, other than `ci-pages` | **It blocks the tag** |
| `ci-pages` is red | The documentation was not published. This does not block, because nothing is wrong with the tree. Record the run and what was not published, and [repair it](#when-something-goes-wrong) |
| `fuzz-run` is green, and its log has no line `Done N runs in M second(s)`, or `M` is below 300 | **It counts as red.** It did not fuzz. Trying old inputs again prints the line too, with `M` at 0 |
| `fuzz-build` or `fuzz-run` is red | It blocks. Look at the step. *Build fuzz targets*, and nothing changed here: the nightly compiler did. *Replay committed seeds* or *Fuzz … for 300 seconds*: a crash, and its input is among the files of the run |
| The run that you started has another commit | It is no evidence. Start it again |
| A run that the calendar started | It is of an older tree. Record its number, date and commit beside the others, or that there was none |
| A test profile says `release_gated = false` | Its job is green even when the profile failed. Find the profile's own line in the log, and record that |

### Criterion 10: is the toolchain current?

`rustup check`, against the version in `rust-toolchain.toml`. Record both, and the distance. **More than three minor versions behind blocks the tag.** An accepted risk then says why it is right to stay behind.

A pinned version moves only when somebody decides, and once this project was seven versions behind without anybody having decided it. This is read at a release, and is not a gate: a gate gives the same answer for the same tree at any time.

### Criterion 11: is anything known to be wrong with the dependencies?

Read the job `ci-dependency-advisories` of the release commit. Record the run, its result, how many packages it checked for each lockfile, and the commit, the date and the age of the advisory database. Gate 12 prints how many advisories this project has published. Record that too.

- **The database is at most 7 days old.**
- If it cannot be reached, a green run of the last 7 days for an **identical** `Cargo.lock` counts, and the record names it. If there is none, **the release waits**. It does not go on with a note.
- **Exit 1 is a finding. Exit 2 means that the job could not tell.** Both block. A finding becomes an erratum, and a row in Known Limitations if it is accepted.
- Record what a finding reaches, and not only that it exists. Nothing that runs on a node uses a crate from outside.

An advisory that is made public with this release is committed **after** the tag, because its `Fixed in` must name a version that exists ([Reporting a Vulnerability](../security/advisory-process.md)).

### Criterion 12: are the actions current?

```sh
/usr/bin/grep -arn 'uses:' .github/ | sort -u
```

Compare the major version of each action with its newest one, and record both. Being behind does not block. **An action whose runtime GitHub has removed blocks the tag**, because the evidence for criterion 9 comes through it. Nothing else looks at this (Errata E-113).

### CI jobs — where each is read

Gate 12 compares this table with `.github/workflows/ci.yml`. A job without a row fails it. The classes: **gate** and **tier**: `release-rehearsal` or `test-all` runs the same thing. **by hand, local**: a person runs it for a criterion. **can be local**: nobody runs it here,
and somebody could. **criterion 9**: it cannot run here, so it is read from CI.

| Job | Class | Local counterpart, or why none |
|---|---|---|
| `ci-format` | gate | `Gate 13` (`cargo fmt --all --check`) |
| `ci-check` | tier | `01c-host-check` (`cargo xtask host-check`): every crate that a host can check. `HOST_CHECK_EXCLUDED` names the one that it cannot, with the reason |
| `ci-cross-check` | by hand, local | `cargo xtask build` (criterion 2) builds the same kernel and services |
| `ci-test-lib` | tier | `01-host-lib` (also `Gate 1`) |
| `ci-gates` | gate | `Gate 12` (`consistency-check --all`) and `Gate 4` (`abi-snapshot --verify`) |
| `ci-cross-check-services` | tier | `01d-sdk-examples` (`cargo xtask sdk-examples`): the service that the SDK guide shows, built for RISC-V. The other services in the job are built by `cargo xtask build` |
| `ci-docs` | gate | `Gate 14` (`mdbook build`) |
| `ci-dependency-advisories` | criterion 9 | It reads the network. See criterion 11 |
| `ci-pages` | criterion 9 | **It publishes**, and is the only job that does. A red one is recorded and does not block |
| `ci-qemu-smoke` | tier | `smoke tiers` |
| `ci-negative-matrix` | tier | `negative tiers`: it only makes the list for the next job |
| `ci-qemu-negative` | tier | `negative tiers` |
| `ci-proptest` | tier | `02-proptest` |
| `ci-unsafe-audit` | tier | `03-unsafe-audit` (also `Gate 2`) |
| `ci-host-bins` | tier | `01b-host-bins` |
| `ci-repro-check` | tier | `03b-repro-check` compares the recorded digests. **The two builds that the job makes are `cargo xtask two-build-check`**, which no tier runs |
| `ci-arm64-check` | can be local | It needs the target `aarch64-unknown-none`, which `rust-toolchain.toml` does not install |
| `ci-fuzz-build` | criterion 9 | It needs a nightly toolchain |
| `ci-fuzz-run` | criterion 9 | It needs a nightly toolchain, and 300 seconds for each target. A push does not run it |
| `ci-miri` | criterion 9 | It needs a nightly toolchain. A push does not run it |
| `ci-verus` | gate | `Gate 10` (`verus-check --release-required`) |

To see whether `ci-pages` is still the only job that publishes: `grep -n 'pages: write\|deploy-pages\|^    environment:' .github/workflows/ci.yml` finds lines in that job only.

## Before the tag — re-read the crates.io landing page

`crates/fjell-os/README.md` is the page that an outsider sees first. Read it against what this release changed, and correct it **before** the tag. `cargo publish` packs the working tree and not the tag, so a later correction makes a crate that no tag names. That happened in
two releases (Errata E-130). Gate 12 compares the numbers on this page and on the front page of the repository. Nothing checks their sentences.

**Then read CI once more, for exactly the commit that gets the tag.** The record cannot name the run of its own commit, because that run comes later:

```sh
gh run list --workflow ci.yml --limit 5 --json databaseId,headSha,conclusion \
  --jq '.[] | select(.headSha=="<the commit>")'
```

It must be green, for this commit. The fuzz run is not needed again if nothing under `fuzz/`, `crates/`, `tools/` or `.github/` has changed since the release commit.

**Then tag:**

```sh
cargo xtask release-preflight <version> --dry-run
git tag -s <version> -m "Fjell OS <version>"
git tag -v <version>          # must say "Good signature"
git push origin <version>
```

- **The owner authorises the tag, for this release, and the architect applies it** (decided 2026-12-23). A permission for the last release does not count for this one: pushing the tag publishes, and nobody can take that back.
- **The tag has no `v`:** `0.57.0`, and not `v0.57.0`.
- **The signature is checked here and nowhere else.** The workflow does not check it, and the word *Verified* on GitHub stops nothing. What `git tag -v` printed goes into the record.
- **The preflight judges what the workflow will judge.** Before the tag exists, it fails on the four conditions that need the tag, 1 to 4, and on nothing else. Run it again when the tag is made and not yet pushed: then it must pass. It names the two conditions that it left out,
  because they need the network.

## After the tag — the GitHub Release is created by `release.yml`

Pushing the tag starts `.github/workflows/release.yml`. It makes a GitHub Release from the section of this version in `CHANGELOG.md`, with a link to the record. **It refuses unless all of this is true:**

- The tag is `MAJOR.MINOR.PATCH`, and is the version of the workspace at that commit.
- The commit is on `main`.
- In the tree of the tag, the changelog has a section for it, and `releases/<version>.md` exists.
- It can tell whether a Release exists already.
- CI ended green for this commit.
- No tag with a `v` exists.

**It attaches no files.** The archive is signed after the tag, with a key that is kept offline, so the workflow cannot have the signature. A Release without files is what you should see ([signing it](./release-checklist.md#step-6--sign-the-archive-and-attach-it) comes with 1.0.0).

## After the tag — publish the crates

```sh
v=<version>
test "$(git rev-parse HEAD)" = "$(git rev-list -n1 $v)" && test -z "$(git status --porcelain)" && echo "publishing the tag's tree"
for f in logo.png logo-256.png favicon.svg; do
  curl -s -o /dev/null -w "%{http_code} $f\n" "https://raw.githubusercontent.com/nabbisen/fjell-os/$v/assets/$f"
done
cargo publish -p fjell-abi
cargo publish -p fjell-os
```

1. **The first command must print its sentence.** If it prints nothing, stop: the crates would not be what the tag names.
2. **The three pictures must answer `200`.** crates.io and docs.rs load them from the tag. A page that is published with a wrong address can only be corrected with a new version.
3. **`fjell-abi` comes first.** `fjell-os` needs it on crates.io. Until it is there, even packing `fjell-os` fails, with *failed to prepare local package for uploading*. That is not a fault.
4. **Look at what crates.io serves.** Both crates carry the commit that they were made from, and it must be the commit of the tag:

   ```sh
   for c in fjell-abi fjell-os; do
     curl -sL "https://static.crates.io/crates/$c/$c-$v.crate" | tar -xzO "$c-$v/.cargo_vcs_info.json"
   done
   git rev-list -n1 $v
   ```

**Publishing cannot be undone.** A version can be withdrawn, and never deleted. It has the same rule as the tag: the owner authorises it for this release, and the architect does it.

## When something goes wrong

| What you see | What it means | What to do |
|---|---|---|
| **`release.yml` is red** | The tag, the crates and the release stand. Nothing is half done, because only its last job writes | Repair the cause, and run the job again. That is safe: an existing Release is not made twice |
| **`release.yml` is green, and there is no Release** | *Deferred.* CI for this commit had not ended | Wait. It starts again by itself when CI ends |
| **`release.yml` says `NOTHING TO DO`** | The Release exists. The tag and the end of CI each started a run | Nothing |
| **`ci-pages` is red** | The documentation was not published. The tree is not in doubt | [Delete its artifacts first, then run it again](#the-documentation-was-not-published) |
| **The tag itself is wrong** | It names the wrong commit or version | Only the owner decides whether a tag is deleted and made again, and it is said openly |
| **Something must be corrected after the tag** | The crates and the tag must stay one commit | A new commit and a new version |
| **A released version cannot be used** | Its users have to know, and its history stays as it was | Write `KNOWN-BAD` into its section of the changelog, with the defect and the version that replaces it. **Never delete or move its tag.** `0.21.2` is marked like this |
| **`errata-tracking` refuses**, because an erratum was due in this version | It is right | Do not just move the date. Give the erratum a new place, and write down that it slipped |

### The documentation was not published

The job `ci-pages` failed with *Found 0 artifact(s)*, or with *Deployment failed, try again later*. The cause is not known (Errata E-133, E-172).

**Running the job again is not enough.** It fails then with *Multiple artifacts named "github-pages"*, because the file of the first attempt is still there. A run that you start by hand does not help either: it is green, and it publishes nothing.

```sh
gh api "repos/nabbisen/fjell-os/actions/runs/<run>/artifacts?name=github-pages" --jq '.artifacts[].id'
gh api -X DELETE repos/nabbisen/fjell-os/actions/artifacts/<id>     # once for each number
```

Then run the job `pages` again, in the same run, and write into the record that you did it, with the numbers. The same can be done on the page of the run on GitHub, under *Artifacts*.

## The owner is asked about the forward plan before a cut starts

*Decided 2026-12-28 (RFC-0.57-001, Amendment 1).*

The request to start a release asks whether the plan in `ROADMAP.md` still holds. It lists what has changed since the owner was last asked: steps that were finished or begun, and limitations that a step depends on. The answer goes into the line *Forward plan affirmed by the owner*, as the version
that is being released and the date of the answer. **Only the owner's answer moves that line.** A permission that does not speak of the plan is not an answer about it. Ask again.

## The CHANGELOG holds a window, and points at the record

*Decided in RFC-0.57-004.*

`CHANGELOG.md` answers *what changed lately?* The long answer is the release record, `releases/<version>.md`, which is never moved.

`CHANGELOG.md` holds the **10** most recent version sections; older ones are retired to `docs/src/history/changelog-<major>.<tens>x.md`. A version is in one place or in the other, never in both.

- **This sentence is the only place where the number stands.** The `changelog` check reads it from here.
- **When the check asks for it, run `cargo xtask changelog retire`.** It moves the oldest section and its link. It refuses if a byte of the text would change. If it is interrupted, run it again. A page that it makes new must be added to `docs/src/SUMMARY.md`.
- **The version in each heading links to its record**, with a line at the foot of the file: `[0.56.0]: releases/0.56.0.md`. On a page of the book it is the whole address on GitHub. The versions `0.18.3` to `0.21.2` have no record, and so no link.

## Required artifacts per release

1. **A tag** without a `v`.
2. **A section in the changelog**, dated, with its link. It says what changed for somebody who uses or maintains Fjell OS, and what they have to do. Measurements are in the record.
3. **A record**, `releases/<version>.md`, with [thirteen items of evidence](./release-handoff.md#4-required-evidence). **Real output, and not the word *PASS*.**
4. **A review of the candidate**, `releases/reviews/<version>-<round>.md`, by somebody who did not prepare it. The record names it in a line `**Cut review:**`, which the reviewer writes. The check asks that the file exists in the published tree. It cannot ask whether the review found
   anything. If the review is somewhere else, a second line says why: `**Cut review not in this tree:** <reason>`. `none` needs an accepted risk by the owner.
5. **The trust report**, `releases/trust-report.txt`, and **the summary of the test run that it cites**, promoted into `tests/evidence/`. How to make them is [step 10](./release-handoff.md#1-the-order) of the candidate.

A released record is never rewritten. What was forgotten in one is said in the next.

## The release archive

`cargo xtask package-release` lets git write the archive from the commit that is checked out: the files that `git ls-tree -r --name-only HEAD` names, with the content of that commit, and nothing that only lies in the folder (E-215). It holds one folder, with the name of the archive, so that unpacking it does not scatter files. **A tracked file that is changed is refused** and named.

**Only a release is named like one.** With the tag of the version on the commit (`0.57.0`, without a `v`), the archive is `fjell-os-v{version}.tar.gz` and the last line names the commit and the tag. With no tag of a version, the name holds the short hash of the commit (`fjell-os-<12 hex>.tar.gz`) and the last line says *this is not a release*. With only the tag of another version, the command refuses and names that tag. The `v` belongs to the name of the archive, and not to the tag.

No release has an archive so far, and only 1.0.0 will need one.

## What this procedure does not do

- **It moves no gate into CI.** Every gate runs on the machine of the person who releases. CI is read and recorded.
- **It does not decide version numbers, or when 1.0.0 comes.** The owner does, and the owner alone applies the tag `1.0.0` ([DEC-002](../history/handoff-0.21.2/decision-log.md)).
