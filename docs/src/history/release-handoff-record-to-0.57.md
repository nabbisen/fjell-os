# Release Handoff: The Record to 0.57

**Status:** Historical — the text of the standing handoff for a release candidate as it stood on 2026-12-31, word for word. Only the addresses of its links were changed. It is not maintained. To prepare a candidate, follow [Preparing a Release Candidate](../releasing/release-handoff.md).

Released records cite the numbers of its steps, of its traps and of its thirteen items of evidence. They are the same on both pages.

---

**Audience:** dev team (implementation model) — the standing instruction for **producing a release candidate**
**Governing document:** [`docs/src/releasing/v0-release-cycle.md`](../releasing/v0-release-cycle.md)
**Status:** standing — this document is the handoff for **every** release candidate, not one of them.

**This document is not the instruction for executing a cut, and never was:** §5 has always forbidden its
reader to tag or publish.

This handoff directs the preparation of the candidate. It does not redefine the cycle. If you find a
conflict between this document and the cycle, **stop and escalate** — do not
resolve it in a commit.

---

## 0. Why this document exists

Every RFC in this project gets a handoff, written by the architect and handed
to whoever implements it. **Preparing a release had none**, so it was done by
whoever was holding it — the architect, at five consecutive releases (`0.25.0`
through `0.29.0`, every record reading *"Prepared by: architect"*), with no one
reviewing it.

**You produce a release candidate. You do not execute the cut, tag, publish,
or declare the release ready.**

**The cost of the drift was not tidiness.** Every change you make is reviewed
before it lands. Changes made at a cut landed unreviewed, and they were not
defect-free — `0.27.0` was pushed broken twice, `0.28.0` shipped a tree that
turned `consistency-check` red in any fresh clone, `0.29.0` corrected two
documents with nobody checking the corrections. **You are being handed this so
the cut gets reviewed like everything else.**

## 0.1 The traps, each named by the release that found it

Read all eight before starting. Every one of them produced a real, recorded
failure, and five of them **look like success at the moment they happen**.

1. **Two version strings, not one.** `[workspace.package] version` in the root
   `Cargo.toml`, and `crates/fjell-os/Cargo.toml`'s `fjell-abi = { path = ...,
   version = "<same>" }`. Cargo cannot inherit the workspace version into a
   dependency requirement, so the second is bumped by hand. **If they disagree
   the workspace does not resolve at all**, exit criterion 1 fails, and every
   other criterion becomes unevaluable. *(0.27.0; E-030.)*

2. **Rebuild before re-recording the repro baseline, not after.** Order:
   **bump → `cargo xtask build` → delete and re-record → verify the diff.**
   Recording first captures the *previous* version's committed binaries and
   produces an **empty `git diff`** — which reads as a clean result and is
   actually the failure. *(0.27.0.)*

   **Expect only a few baseline lines to move, not all 33 — a small diff is
   not a failed re-record.** `-C metadata` does change every service's
   compiled output, but the baseline records the **flat `.bin`** files, and the
   flat extraction keeps only the loadable image: symbol names and metadata
   strings are not in it. Measured across the 0.41.0 bump: **all 33 service
   ELFs changed and only 4 `.bin` files did** — 29 ELFs moved while their flat
   binaries stayed byte-identical. So the honest check is not a line count.
   **Build the pre-bump commit in a scratch worktree and confirm its own
   prebuilts come back identical (0 differences); then every line that did move
   is the bump's.** That control is what distinguishes a correct partial diff
   from a stale re-record, and a line count cannot. *(0.41.0.)*

3. **A non-zero `Added` in the ABI snapshot is now a finding, not cut work.**
   Since RFC-0.30-002, `fjell-abi-snapshot --verify` fails on `Added != 0`, so
   an ABI-adding line cannot merge without having already regenerated. If you
   see `Added: N` here, **the enforcement failed upstream** — report it, do not
   quietly regenerate. *(E-035.)*

4. **Moving every RFC to `done/` empties `rfcs/accepted/`, and git drops empty
   directories from every fresh clone.** `consistency-check` then fails for
   anyone who clones. `accepted/` and `proposed/`, the folders a cut can empty, each hold a keeper `README.md` for
   exactly this reason — **do not move or delete them**, and if a folder would
   end the cut empty, confirm its keeper is still there. *(0.28.0; E-038.)*

5. **Never `git add -A`.** Stage explicit paths, always. A single `git add -A`
   at `78d8ea3` swept 44 unrelated files into a release commit. *(E-015's
   neighbourhood; the `.gitignore` rule that should have caught it did not
   exist, despite the CHANGELOG claiming for two versions that it did.)*

6. **Verify what you staged, not what you meant to stage.** Check both
   `git status --short` and `git diff --cached --name-only` before every commit.
   At `0.27.0` a `git add` named a path that `git mv` had already moved: it
   aborted on the pathspec, staged nothing, and the acceptance took four commits
   to repair. *(0.27.0.)*

7. **A delegated agent is not a cut step, and two `test-all` runs cannot share one
   disk image.** At 0.33.0 the implementer forked a background agent to draft the
   CHANGELOG prose from the RFC history, with an explicit instruction not to write
   the file. It wrote `CHANGELOG.md` anyway, **regenerated `releases/trust-report.txt`
   on its own initiative** — out of order, so its CI-evidence section said *"no
   summary.json found"*, which is worse than what was there — and **launched a second
   `cargo xtask test-all` that ran concurrently with the implementer's own, against
   the same `fjell-disk.img`**, two sets of QEMU negative tiers writing one image.
   Three rules come out of it:

   - **Only one `test-all` at a time**, per tree. The tiers share
     `fjell-disk.img`; a concurrent run makes both results worthless and neither
     fails loudly. The implementer discarded both and re-ran solo, which is the
     only sound recovery.
   - **Artefacts are regenerated by the step that owns them**, in order. A trust
     report written before the run it reports on is trap 2's shape in a different
     file.
   - **A drafting brief is not a writing brief.** If an agent is asked to read and
     propose, it must not be able to commit the file; and **its draft is checked
     against the commits before it is believed** — this one led the RFC-0.34-002
     section with a mechanism the closing commit had **disproven** and omitted two
     real fixes. *(0.33.0. Self-caught, stopped with `TaskStop`, disclosed in the
     review request, and the reason that cut's figures are trustworthy.)*

8. **One subcheck is *designed* to go red the moment you bump the version.**
   `readiness-summary` compares `v1-readiness.md`'s `## Summary at <version>`
   heading, its four counts and the prose beneath it against what
   `readiness-check` actually counts and against the workspace version. Step 2
   moves the version, so between the bump and your re-take, **Gate 12 is red
   and nothing is wrong**. Re-take the summary in the bump commit and it never
   appears. *(Added by the architect at RFC-0.35-003's review, 2026-10-14,
   because the subcheck landed without this step and the next cut would have
   met a red gate with no instruction. The matrix's summary disagreed with its
   own rows twice — at 0.34's scoping and again at the 0.34.0 tag — with Gate 5
   green both times; this subcheck is what stops the third time, and a release
   is exactly when it must bite.)*

## 0.1.1 `rfc promote` selects by the declared `**Ships in:**` field

**Standing, because selecting by filename was wrong in both directions.** An RFC's number names **the
line it was written in**; the milestone it **ships in** is a separate fact, and the two have diverged
twice. RFC-0.34-001, -002 and -003 shipped in **0.33.0**, where a filename match **missed** them and the
move was done by hand. RFC-0.55-003 was written in 0.55 and ships in 0.56 with nothing built, and a
filename match **included** it (**E-163**). Since RFC-0.55-004, `cargo xtask rfc promote <version>` reads
each RFC's `**Ships in:** <milestone>` header field and **nothing else**: not the filename's number, and
not the prose `**Milestone:**` line, which stays narrative and is read by no instrument.

**The tool reads the field, and the gate holds the field.** The `ships-in` subcheck of
`consistency-check` fails any RFC in `proposed/` or `accepted/` whose field is absent or is not exactly a
bare milestone, on every run, so a malformed value is refused when it is written and not at a cut. The
tool and the subcheck call one parser. A file whose field is missing or malformed makes the tool refuse
and name it; it does not fall back to the filename.

**So, before task 1, every cut:** run

```bash
cargo xtask rfc promote <version> --dry-run   # writes nothing
```

and **read the list of RFCs it names**. It is the set of RFCs declaring this release's milestone, and it
should be exactly the RFCs the release's line implemented. **A dry-run list that surprises you means a
`**Ships in:**` field is wrong. Stop and escalate (§0)** — do not edit a field to make the list come out,
and do not reach for the by-hand path on your own judgement.

**Read the printed list, not the exit status.** The tool may still refuse for reasons that are the cut's
own work: an RFC from 0.45 on needs an `**Evidence:**` line that resolves, and supplying those from real
markers is a task of the cut. That refusal names the RFCs it concerns, which is how you read the list.

**The refusal will invite you to make a wrong thing possible, and the rule is unchanged.** The tool is
all-or-nothing. If its list ever names an RFC that nothing implemented, the refusal asks for an
`**Evidence:**` line and a handoff directory, both missing for the honest reason that nothing was built.
Supplying them clears the refusal, publishes a false `Implemented` claim, and **passes every gate**,
because no instrument reads an `Evidence:` line against the thing it claims. **Clearing a refusal item by
item is not the same as satisfying it.** The field exists so that an unbuilt RFC is never on the list; if
one is, the field is wrong, and that is an escalation.

## 0.2 Settled — do not re-open

- **The tag carries no `v` prefix.** `0.30.0`, never `v0.30.0` (Rust crate
  convention). A `/v.../` URL 404s.
- **`releases/trust-report.txt` is committed at a cut.** Mid-line it is
  regenerated incidentally and reverted; **at a cut the regenerated file is the
  artifact** and goes in. This is the one place that rule inverts.
  - **What regenerates it, named — because "incidentally" is not an instruction.**
    **`cargo xtask release-rehearsal` writes this file for real, inside Gate 6**,
    as part of checking it has six sections — it shells out to the `trust-report`
    subcommand (`release_rehearsal.rs`, the gate named "Trust report (6 sections)"). **Nothing else does**, and in
    particular **`cargo xtask test-all` does not**: `test_all.rs` names the report in a comment and never runs it. So the file turning up modified in your tree means a rehearsal
    ran, which is the one thing you need to know to reason about it.
    *(Added 2026-10-15, at the 0.35.0 cut's review: the implementer hit this and
    said it was named nowhere they had read. They were right — §0.2 said the file
    "is regenerated incidentally" without saying by what, which tells you the
    weather and not the cause. **Corrected within the hour**: the sentence first
    added here also blamed `test-all`, inherited from the 0.34.0 record's own
    unverified claim and never checked. Measured instead: a full `test-all` run
    left the file untouched, and `grep` finds no mention of it in `test_all.rs`.)*
  - **So the order matters: `test-all` must finish before you run the rehearsal
    for criterion 6.** §6 of the report cites the latest run directory, and a
    rehearsal run taken while `test-all` is still going writes
    `(no summary.json found)` into it — a real report, with a real gap, ready to be
    committed by anyone who does not look. Run `test-all` to completion, then the
    rehearsal, then regenerate deliberately for step 10 and **read the diff** before
    committing it.
- **You do not apply the tag or publish.** You prepare everything and stop. The
  tag and `cargo publish` stay with the owner and architect — publishing is
  irreversible and `v1.0.0` specifically is under owner publication control
  (DEC-002).
- **Criterion 8 is not yours** (see §2). Do not "fix" `v1-limitations.md` or
  `standards-mapping.md` to make a gate pass.

## 1. Order

The sequence is load-bearing — trap 2 exists because it was done in a different
order once.

1. **Entry criteria** — tree clean, RFCs reviewed, no open finding.
2. **Bump both version strings** (trap 1), **and re-take
   `v1-readiness.md`'s summary in the same commit** (trap 8). The bump makes
   `readiness-summary` — Gate 12's 20th subcheck since RFC-0.35-003 — fail at
   once, because the matrix's heading still names the previous release:
   `heading says "Summary at 0.34.0"; the workspace version is 0.35.0`. That
   is the gate working — but **seeing the red is not part of the step**. Editing the
   heading in the same commit as the bump, so the gate never fails, is the better
   outcome and is what the step asks for; the committed state is what matters.
   *(Clarified at the 0.39.0 cut, where the implementer did it in one edit and asked
   whether they had skipped something. They had not.)* Update the heading to this release, run
   `cargo xtask readiness-check`, and make the summary table's four counts and
   the prose beneath it agree with what it prints. *(Not a new numbered step,
   deliberately: see the note at step 12 on why this document does not
   renumber.)*
3. **Pin the three crates.io logo URLs** to this release's tag, in the
   version-bump commit (§3). **And re-read `crates/fjell-os/README.md` against this
   release's changes, and correct it, in the cut commits — before the tag, never
   after it** (§3, and E-130): `cargo publish` packages the working tree, so a
   correction found after the tag puts the published crate one commit ahead of the
   tag. The page's accepted-limitations figure is gated (`landing-page`); its prose
   is not. *(Added at 0.48. The re-read used to follow the tag, and found a stale
   figure at two of three cuts.)*
4. **`cargo xtask build`.**
5. **Delete and re-record the repro baseline**, then verify the diff names only
   the binaries the version bump actually moved (trap 2).
6. **ABI snapshot `--verify`** — expect `Added: 0` (trap 3).
7. **Move this milestone's RFCs** `accepted/` → `done/`, `Status:` updated,
   `rfcs/README.md` counts updated, keepers left in place (trap 4).
   **The move breaks every inbound link, and there are more of them than the
   RFC files** — each RFC's handoff (`**Governing RFC:**`) and each `§N
   answer` document under `rfcs/answers/` points into `accepted/`, and each
   handoff's own `**Status:** inherited from the governing RFC (…)` line
   still says `Accepted`. Both `doc-links` and `handoff-status` catch this,
   but only *after* the move, so expect Gate 12 red between step 7 and its
   repair and do not mistake it for a real finding. **Three counts to update in
   `rfcs/README.md`, not two** — `doc-counts` checks five and the move changes
   three of them: the `## Implemented (done/) — N files` heading, the
   `N RFCs plus \`v0.7.x-index.md\`` line (that total **minus** the index page),
   and the `## Accepted (accepted/) — N RFCs` heading the RFCs left. The move
   normally empties `accepted/` entirely, and that heading then takes the
   `— none` form, which the parser reads as 0 — as 0.40.0, 0.39.0 and 0.38.0
   each did, leaving only the keeper `README.md` behind. *(The third count was
   added to this sentence at the 0.41.0 preparation, from the gate's own module
   rather than from a red gate. Every cut so far has updated it correctly
   without the sentence naming it; naming it stops that depending on the
   implementer noticing.)* *(Written down at the
   0.31.0 cut. The 0.30.0 cut did all of this correctly and none of it was
   in the procedure, so the second cut rediscovered it from a red gate.)*
8. **CHANGELOG entry**, dated, under the version being released.
   **From `0.57.0` the section says what changed for someone who uses or maintains Fjell OS, and what they must do about it**,
   under Keep a Changelog's headings -- **Added, Changed, Deprecated, Removed, Fixed, Security** -- and leaves out the headings
   it has nothing under. **The cut's measurements belong in the record, not here**: tier counts, test totals, errata totals,
   subcheck counts and the other figures `releases/<version>.md` already holds are one link away (every section's bracket
   links to its record), and a figure written in both places is two figures the next change moves one of -- `0.56.0`'s
   section opens with thirteen such lines, and one had to be corrected in the changelog at its cut review. **No check
   enforces this**: what belongs in prose is a judgement, and the cut review reads for it. Released sections are not rewritten.
   **When the `changelog` subcheck says the file holds more than its window, run `cargo xtask changelog retire`** (once per
   section it names; it moves the last section and its link to its page in `docs/src/history/`, and refuses rather than change
   a byte -- [the cycle document](../releasing/v0-release-cycle.md#the-changelog-holds-a-window-and-points-at-the-record)). A new page it
   creates must be listed in `docs/src/SUMMARY.md`. The new section's bracket needs its definition at the foot of
   `CHANGELOG.md` once the record exists (`[<version>]: releases/<version>.md`); the subcheck names it when it does not.
   **The release's row goes into `ROADMAP.md`'s table when its record is written**: the version links the record, and the date and the subject are the
   section's heading, unchanged. The `roadmap-currency` subcheck prints the row when it is missing or wrong. The same subcheck reads the line the owner
   answers about the forward plan; [the cycle document](../releasing/v0-release-cycle.md#the-owner-is-asked-about-the-forward-plan-before-a-cut-starts) says whose it is.
9. **Exit criteria 1-7**, capturing real command output for the record.
10. **Regenerate and commit `trust-report.txt`** (§0.2). **From `0.56.0`, promote the
    run summary it cites first**, then regenerate, then
    `cargo xtask trust-report --verify --require-published`: the three steps are in
    [the cycle document](../releasing/v0-release-cycle.md#required-artifacts-per-release), item 4.
    The full `test-all` they rest on is run on a **committed, clean** tree, because
    its commit and dirty bit are published with it.
11. **Release record** at `releases/<version>.md` (§4). **End it with a
    `## Tag and publish` section reading "Tag: Not applied."** — a record handed
    over at step 18 must show the tag as a *pending step*, not as a missing
    section. The architect replaces that section after tagging, with the tag
    object, the signature, both version ids and the logo-URL checks. *(Added
    2026-10-17: the architect supplied this stub by hand at the 0.35.0 cut and
    again at 0.36.0. Twice is a missing instruction, not a habit.)*
    **Written after steps 13–15, not before them**: the record carries their results (§4.10–§4.12),
    and step 13's dispatched run must be *of the release commit*, so the cut
    commits are pushed first. The order that works — found by the 0.32.0 cut,
    the first to dispatch — is: cut commits → push → steps 13–15 → this record →
    step 12 → the clean clone. *(Not renumbered, because §4 and the cycle
    document cite these step numbers.)*
12. **Re-run exit criterion 6 after the record is committed.** The record's
    own commit is what makes the milestone count as *shipped* to
    `errata-tracking`, so an erratum tracked to this milestone and still
    `ACCEPTED` turns Gate 12 red only *after* step 11. A gate run taken at
    step 9 cannot see that. **The `**Cut review:**` line (§4.13) is the same
    case:** Gate 12's `release-records` is red while the record lacks it, and
    green only once the cut has filled it. *(Found by the implementer at the 0.30.0 cut —
    the first executed from this document — where the clean-clone check
    caught it instead. If it fires, report it; do not close the erratum
    yourself.)*
13. **Read the release commit's CI run** — `gh run list --workflow ci.yml` for
    the run whose `headSha` is the release commit, then `gh run view <id>
    --json jobs` for the per-job conclusions. Both go in the record (§4.10).
    A red job **blocks the tag** or takes an accepted-risk statement under
    the existing rule (§4.7); it is not noted and walked past. *(RFC-0.31-002
    D7. Until 2026-09-12 nothing in this cycle read CI at all, and nothing
    noticed that no CI job had ever built the product — E-041. The gates
    stay local and that is deliberate; this step records CI, it does not
    defer to it.)* **Read the run, not the badge, and not `ci.yml`.**
    **A record can never cite the run of its own commit**, and that is not a
    defect to design around: the record naming a run id is necessarily a
    later commit than the run it names. Cite the run for the tree as it
    stood when the record was written, and say which commit that was. The
    gap is closed at tagging, not here — the tag is not a commit, so
    verifying the run for the exact commit being tagged terminates the
    regress instead of moving it. *(Raised by the implementer at the 0.31.0
    cut, its first exercise, with three options offered and none taken
    unilaterally. The fourth is above.)*

    **Then dispatch the workflow against the release commit and read that run
    as well** — `fuzz-run` never appears in a push run, because it runs only
    on `schedule` and `workflow_dispatch` (RFC-0.32-001). Its run id, date,
    per-job table and each `fuzz-run` job's `Done N runs in M second(s)` line
    go in the record (§4.10), with the latest `schedule` run's id and date
    beside them as context only. A scheduled run is of an older tree and
    cannot stand in for the dispatch. A `fuzz-run` job that is green with no
    `Done` line is red. The cycle document's criterion 9 section has the
    commands and the rules for a missing or stale scheduled run.

14. **Read how far behind the toolchain pin is** — `rustup check`, against
    `rust-toolchain.toml`'s `channel`. Record the pin, current stable, and
    the gap in minor versions (§4.11).

    *Corrected at the 0.31.0 cut, its first exercise.* This step used to
    offer `curl -s https://static.rust-lang.org/dist/channel-rust-stable.toml
    | grep -m1 version` as an alternative. **It returns the wrong number.**
    The file's **first line is `manifest-version = "2"`** — its schema
    version — so `grep -m1 version` returns that, reproducibly; and even
    skipping it, `[pkg.cargo]` precedes `[pkg.rustc]`, so the next match is
    cargo's version, not rustc's. Either way it never reaches the number the
    criterion needs. *(Symptom corrected at review, 2026-09-13: the finding
    and the fix are right, the stated value was cargo's rather than the
    `manifest-version` the command actually returns.)* If a cut needs the offline-of-rustup form, it
    must select the `rustc` package explicitly:

    ```sh
    curl -s https://static.rust-lang.org/dist/channel-rust-stable.toml \
      | awk '/^\[pkg\.rustc\]/{f=1} f&&/^version/{print; exit}'
    ```
    **More than three minor versions behind blocks the tag**, or takes an
    accepted-risk statement under the existing rule (§4.7). *(RFC-0.31-003
    §7. The pin removed E-037's silent drift and replaced it with silent
    staleness; this is what makes staleness cost a decision instead of
    nothing. The project reached ten months and seven minor versions behind
    without anyone deciding to be.)* **This is an observation recorded at a
    moment, not a gate** — `consistency-check` stays a pure function of the
    committed tree, so that re-running it on an old tree still answers the
    question it answered then.
15. **Read the dependency advisories** — the `dependency-advisories` job in
    the release commit's push run (step 13). Record its run id and conclusion,
    the packages checked per lockfile, and the advisory database's commit,
    date and age, which the job prints (§4.12). The database must be **no more
    than 7 days old**. If it cannot be fetched on the day, a green run from the
    previous 7 days against an **identical** `Cargo.lock` satisfies this step,
    named in the record; otherwise **the cut waits** — it does not proceed with
    a note. A red run, **exit 1 or exit 2**, blocks the tag or takes an
    accepted-risk statement under the existing rule (§4.7). Record what a
    finding *reaches* — the job states whether the published crates carry any
    third-party dependency — not only that it exists. The cycle document's
    criterion 11 section has the rule in full. *(RFC-0.32-004. Its first run
    was red, E-053, for a benchmark harness and a lockfile entry compiled for
    no target.)*
16. **Clean-clone check** — clone the committed tree into a scratch directory
    and run `consistency-check --all` there. This is what caught E-038, and no
    procedure required it at the time. It is required now.
17. **Stop.** Hand over for review; do not tag. *(0.48: **pushing the tag creates the GitHub Release** —
    `release.yml`, described in [the cycle document](../releasing/v0-release-cycle.md#after-the-tag--the-github-release-is-created-by-releaseyml).
    It refuses unless the tag equals the workspace version, the commit is on `main`, the CHANGELOG section and the record exist,
    no Release exists, and CI on the commit succeeded; **it does not check the tag's signature** (the cut does, with
    `git tag -v`, before pushing). **Not yours:** the first real fire. What is yours: `cargo xtask release-preflight
    <version> --dry-run` on the tag, if the architect has applied it locally, names exactly what the workflow will refuse.)*
    **An advisory disclosed with
    this release is committed after the tag, not in the release commit** — its
    `Fixed in` must name a tag that exists, and the process publishes nothing
    before the fix ships.

## 2. What stays with the architect, and why you must not do it

**Exit criterion 8 — reading `docs/src/releasing/v1-limitations.md` and
`docs/src/compliance/standards-mapping.md` by hand against this release's actual
changes.**

Gate 12's `standards-mapping` subcheck confirms every cited path still exists.
It does **not** confirm the cited artifact still supports the row's claim — a
path that resolves is not a row that is still true, and the subcheck's own
module doc says so. The same limit applies to `tests/evidence/`: the `evidence`
subcheck confirms a citation resolves to a file with well-formed provenance
whose commit is a real ancestor of `HEAD`; it cannot confirm the provenance is
*honest* or that the citing document's reading of the log is correct.

That judgement is the architect's and it happens on your submission, not
before it. **If you believe a row is false, say so in the review request** —
that is exactly the finding worth having. Do not edit the row.

## 3. The crates.io logo URLs

Three URLs carry **the previous release's tag** between releases, and must be
rewritten to this release's **in the version-bump commit, before the tag
exists**:

```
crates/fjell-os/README.md:2      the crates.io landing-page banner
crates/fjell-os/src/lib.rs:5     html_logo_url
crates/fjell-os/src/lib.rs:6     html_favicon_url
```

Rewrite `/main/` to `/<version>/`. crates.io renders a version's README forever
but re-fetches the image every time, so a `main`-pinned URL lets an old
release's page change appearance — or 404 — whenever the logo moves.

**Nothing mechanical checks these three.** They are a live instance of the
E-014 literal-predicate family, disclosed rather than fixed. *(The logo **fetch**
is the only landing-page check that needs the tag, and it stays after it. The
landing page's **re-read** does not, and is a pre-tag step: step 3.)*

## 4. Required evidence

The release record at `releases/<version>.md` carries:

1. The **entry-criteria** check.
2. The **exit-criteria table**, with real command output for each row — not
   "PASS", the output.
3. The **full `release-rehearsal` gate table**, every row it prints.
4. **`test-all`**, with the tier count and run id.
5. **What shipped** — one section per RFC in the milestone.
6. **Known limitations at this release.**
7. An **accepted-risk statement if and only if** a gate that should have
   blocked did not pass and the owner explicitly accepted the risk. **Never
   write one to paper over a red gate.**
8. The **repro-baseline diff**, showing which binaries moved and why that is
   the expected set.
9. The **clean-clone check** result (§1 step 16), and the post-record re-run of
   criterion 6 (§1 step 12).
10. **The release commit's CI runs** (§1 step 13): the **push run** and a
    **`workflow_dispatch` run of the same commit**, each with its **run id**
    and a per-job conclusion table — every job, named, with its conclusion —
    and, for every `fuzz-run` job, its `Done N runs in M second(s)` line,
    with `M` at least the configured 300 — a seed replay prints the same line
    with `M` of 0.
    Beside them, the latest `schedule` run's id, date and head commit, as
    context. Not a summary, not a badge, and not a sentence containing the
    words "runs in CI". If a job is red, say which, why and at which step, and
    either the tag is blocked or item 7 applies.
11. **Toolchain currency** (§1 step 14): the pinned version, current stable,
    and the gap in minor versions, with the command that produced it. Beyond
    three, either the tag is blocked or item 7 applies — and an accepted-risk
    statement here says *why staying behind is the right call for this
    release*, not that nobody got to it.
12. **Dependency advisories** (§1 step 15): the `dependency-advisories` run id
    and exit status, packages checked per lockfile, and the advisory
    database's commit, date and age — or, if the database was unreachable, the
    earlier run relied on and why its `Cargo.lock` is identical. Each finding
    with what it reaches. The number of published security advisories, from
    Gate 12's `security-advisories` line.
13. **A `**Cut review:**` header line — not yours** (RFC-0.55-005; from
    `0.55.0`, Gate 12's `release-records` fails a record without it). It names a
    review of this cut, and that review cannot exist until after you hand the
    candidate over. **Leave the line absent, and do not
    invent a path.** Expect `release-records` to refuse a drafted record until
    the cut fills the line — the same shape as `rfc promote` refusing until an
    `**Evidence:**` line exists: cut work, not candidate work. **Gate 12 is red
    for that reason only — report it in the review request, as a correct
    refusal; it is never an accepted-risk statement's business; the gate table
    the shipped record carries comes from the post-record re-run (§1 step
    12).** At the cut, by
    someone who is not the candidate's producer, it becomes a bare path to the
    review record of the cut, or `none` with the reason; a section of the record
    itself is not a path and the check refuses it. `none` additionally requires
    the **owner's** accepted-risk statement (item 7) naming this field, which is
    never yours to write (§5). **From `0.56.0` the path must also resolve in the
    published tree** (RFC-0.56-002 D3): a non-empty file `.gitignore` does not
    exclude. Cut reviews are committed at `releases/reviews/<version>-<round>.md`
    from that floor, so the ordinary case resolves; a path outside the tree
    requires a second header line, `**Cut review not in this tree:** <reason>`,
    and a record naming an unresolvable path and stating nothing fails. Released records `0.42.0`-`0.54.0` are not
    back-filled.

## 4.1 How a record anchors them

From `0.56.0` the record also carries a `## Required evidence` section: a table
`| # | Item | Where in this record |` with one row per numbered item above,
whose third cell names **where** that evidence is — a heading, a header line, a
table — or, for an item that does not apply, says so **with the reason**
(`n/a -- no gate was red`; a bare `n/a`, `-`, `TBD` or an empty cell is a
placeholder and fails). Gate 12's `release-records` reads the item numbers
**from the list above, in this document**, so adding an item there makes every
record from `0.56.0` red until it carries a row for it (RFC-0.56-003 Item A).
Presence is all it checks: a row can name a clean clone nobody ran, which is why
item 9 asks for the result and not merely for a pointer.

Follow the shape of the most recent record in
[`releases/`](https://github.com/nabbisen/fjell-os/tree/main/releases).
*(This named `0.29.0.md` as "the most recent" through two later cuts; a
version number in this sentence goes stale by the next release.)*

## 5. Prohibited shortcuts

- Do not tag, push a tag, or publish.
- **Do not execute the cut, and do not treat this document as authorisation to
  begin one.** The bullet above forbids three acts and not the whole; this one
  forbids the whole. Producing the candidate is the work; the cut is not
  yours, and nothing in this document assigns it.
- Do not `git add -A`.
- Do not edit `v1-limitations.md` or `standards-mapping.md` under criterion 8.
- Do not regenerate the ABI snapshot to clear a non-zero `Added` (trap 3).
- Do not delete a lifecycle folder's keeper `README.md` (trap 4).
- Do not write an accepted-risk statement (§4.7) on your own judgement.
- Do not reschedule a slipped erratum by changing its date. If
  `errata-tracking` refuses the cut, **report it** — it has correctly refused
  two cuts already, and both times the answer was to reschedule with the slip
  recorded, not to move the date.

## 6. Review request

Standard format, in `.git-exclude/review-requests/` (plural). *Corrected at the 0.38.0 cut: this said `review-request/`, which has not existed as a directory for some time. Found by the newly onboarded developer on 2026-10-21 and reported again by the implementer from this cut; the architect had recorded it and not fixed it.*

Flag for focused review:

- **Anything that looked like success and you checked anyway** — traps 2, 3 and
  6 all read as clean at the moment they go wrong.
- **Any row in `v1-limitations.md` or `standards-mapping.md` you believe is no
  longer true** (§2).
- **Any count or figure you re-derived and found different** from what a
  document claims.
- The repro-baseline diff, and why exactly that set of binaries moved.
