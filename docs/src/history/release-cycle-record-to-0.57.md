# Release Cycle: The Record to 0.57

**Status:** Historical — the text of the page on the release cycle as it stood on 2026-12-31, word for word. Only the addresses of its links were changed. It is not maintained. To release a version, follow [Releasing a Version](../releasing/v0-release-cycle.md).

The page had grown to 980 lines, because each rule carried the story of the mistake that led to it. The rules are on the current page, and the stories are here. Released records cite the numbers of the twelve exit criteria. They are the same on both pages.

---

*Governed by RFC-v0.21.3-002. This is the operative procedure — follow it,
don't just read it once. For a v1.0 release, use
[the v1.0 release checklist](../releasing/release-checklist.md)
instead; this cycle does not apply there.*

This is the lightweight, actually-used release path for every v0.x release.
It does not replace the v1.0 checklist — it fills the gap beneath it. Every
release before v1.0.0 goes through this cycle.

## When to cut a release (trigger)

Cut a release at a **logical breaking point**:

- an RFC reaches a disposition, or
- a major theme inside a large RFC is completed, or
- a compliance process (a doc review, an audit) completes.

**Do not batch releases.** If two triggers occur close together, cut two
releases, not one combined tag. A tag is cheap to make; an unverifiable tag
is expensive to live with.

## Entry criteria — before starting the cycle

All four must hold before beginning:

1. Working tree is clean (`git status --short` is empty).
2. The governing RFC's slices are complete and architect-reviewed.
3. No review finding is open at "corrections required".
4. The version being released is **decided**, and `Cargo.toml` holds either it
   or the previous release's version — nothing else. Bumping it to the new
   version is the cycle's first step ("Before criterion 1" below), not a
   precondition of starting.

   *Clarified 2026-09-10, while handing the cut to the implementer (E-039).
   This criterion read "the version in `Cargo.toml` is the version being
   released", which cannot hold before the cycle begins: the bump is a step
   inside it. Read literally, no cut could ever start. Found by checking the
   entry criteria from the written procedure rather than from memory — which is
   the whole reason the cut was handed over.*

## Exit criteria — all required before the tag

**Which of these `release-rehearsal` covers, and which it does not (E-139).** The runner runs *gates*; these are
*criteria*, and the two sets are not the same. **A green gate table is not the cut verified.** The runner now says so
itself: beside its matrix it prints *"What this run covers"* -- the criteria it ran, and **every criterion it did not,
by number and name, derived from this table** -- and its closing line reads *"NOT THE CUT VERIFIED"*. The `Runner`
column below is the same claim in the document, and a test holds the two equal in both directions (a criterion the
column says the runner runs and the code does not, or the reverse, fails). **This paragraph states no count**: the
one it used to carry (*"three of twelve"*) was a figure a person typed, and it was already wrong about criterion 4.

**Criterion 4 was covered only partly until 0.51, and is now covered in full.** Its evidence is `cargo xtask test-all
--no-qemu`, which runs **eight** tiers (the seventh, `01c-host-check`, joined at 0.57 with RFC-0.57-008 F2, and the eighth, `01d-sdk-examples`, with RFC-0.57-002 Amendment 3); the runner's Gates 1, 2 and 3 run three of them (host-lib, unsafe-audit,
mmio-audit), so the 0.50 text -- *"in full"* -- over-claimed the row above the one that bit. **Gate 15 now runs the
command itself** (all eight tiers), at the price of running three of them twice; a test holds the document's evidence
cell and the gate's argv to the same command. *The block the runner prints still lists what it does not cover: that is
the thing that would have stopped E-139, and it stays whatever the gates are.*

*Added 2026-11-27 at the 0.50.0 cut, where **criterion 3 was simply not run**: `cargo fmt --all
--check` had been red since that milestone's first line, every gate and tier was green, and CI found
it after the tag was pushed -- which refused the release, correctly. **E-139.** Criterion 3 is Gate 13 of the runner
from 0.51.*

| # | Criterion | Evidence | Runner |
|---|---|---|---|
| 1 | Workspace resolves | `cargo metadata --no-deps` exit 0 | by hand |
| 2 | Build clean | `cargo xtask build`, warning count recorded | by hand |
| 3 | Formatting | `cargo fmt --all --check` exit 0 | by `release-rehearsal` (Gate 13) |
| 4 | Host tiers | `cargo xtask test-all --no-qemu` | by `release-rehearsal` (Gate 15) |
| 5 | QEMU tiers | `cargo xtask test-all` | by `test-all` when QEMU is present |
| 6 | Mechanical gates | `cargo xtask release-rehearsal`, full gate table recorded | **is** `release-rehearsal` |
| 7 | CHANGELOG entry | present, version and date correct; the file within its window (see [The CHANGELOG holds a window](#the-changelog-holds-a-window-and-points-at-the-record)) and the section's bracket linked to its record | by hand for the content; `release-records` checks the pairing, `changelog` the window and the link |
| 8 | Docs match reality | no doc asserts behaviour the tree does not have | by hand — two documents re-read, see below |
| 9 | The release commit's CI runs read | the push run and a `workflow_dispatch` run of the release commit, each by `gh run view <id> --json jobs`: run ids and per-job conclusions, plus a `Done N runs` line per `fuzz-run` job; the latest `schedule` run's id and date as context | by hand; `release-records` judges the *record* at the next cut |
| 10 | Toolchain currency | `rustup check` vs `rust-toolchain.toml`; pin, current stable and the gap recorded; >3 minor versions behind blocks the tag | by hand (needs the network) |
| 11 | Advisories read | the release commit's `dependency-advisories` job: run id, conclusion, packages checked per lockfile, and the advisory database's commit and date — no more than 7 days old at the cut; the advisory register's count, from Gate 12 | by hand (needs the network) |
| 12 | Action currency read | every `uses:` pin in `.github/workflows/` compared against its action's current major upstream; each pin, the current major and the gap recorded. **A pin whose runtime upstream has removed blocks the tag**; one merely behind is recorded and does not. Currency needs the network, so this is a criterion and not a subcheck — and it is the only thing that looks (E-113) | by hand (needs the network) |

### CI jobs — where each is read

*The census behind E-139, kept equal to `.github/workflows/ci.yml` by the `ci-census` subcheck of `consistency-check`: a job
added to `ci.yml` and not classified here fails Gate 12, so the gap between what CI runs and what a cut runs is a stated
boundary and not a discovery at the next cut.* Each job is one of: **gate** (a `release-rehearsal` gate runs the same thing),
**tier** (a `test-all` tier does), **by hand, local** (a person runs it under an exit criterion), **can be local** (*no local run
today, and one could be -- an open item, listed by the check on every run, never a pass*), or **criterion 9** (cannot run locally:
it needs the network, a nightly toolchain, minutes of budget, or it publishes -- so it is **read from the CI run**). A `gate` or
`tier` counterpart is verified against the runners' sources. Whether a local command is *equivalent* to its CI job is a judgement
the table does not make for you.

| Job | Class | Local counterpart, or why none |
|---|---|---|
| `ci-format` | gate | `Gate 13` (`cargo fmt --all --check`; exit criterion 3) |
| `ci-check` | tier | `01c-host-check` (`cargo xtask host-check`): `cargo check --workspace` for the host, **derived from the workspace**, not the 22-crate `-p` list the job used to hold; the one definition (`cargo_metadata::host_check_argv`) is the one `test-all` runs. A crate the host cannot check is left out by name and **reason** in `HOST_CHECK_EXCLUDED` (`fjell-kernel` alone: hand-written RISC-V in a service is guarded by `cfg` instead), and each run prints it. Opened as *can be local* in 0.51; closed by RFC-0.57-008 F2 after the job failed on `neg-test` with no local run to show it |
| `ci-cross-check` | by hand, local | `cargo xtask build` (exit criterion 2) builds the same kernel and services for `riscv64gc-unknown-none-elf` |
| `ci-test-lib` | tier | `01-host-lib` (also `Gate 1`) |
| `ci-gates` | gate | `Gate 12` (`consistency-check --all`) and `Gate 4` (`abi-snapshot --verify`), on every push since 0.57 |
| `ci-cross-check-services` | tier | `01d-sdk-examples` (`cargo xtask sdk-examples`): the service the SDK's guide shows is a file of `crates/services/`, which the pages include, built for RISC-V and not embedded. The job's own hand-written `-p` list of services is the by-hand part: `cargo xtask build` (exit criterion 2) builds the same services locally |
| `ci-docs` | gate | `Gate 14` (`cd docs && mdbook build`) |
| `ci-dependency-advisories` | criterion 9 | reads the network and a database no more than 7 days old; exit criterion 11 |
| `ci-pages` | criterion 9 | **publishes** (`pages: write`); the one *publishing* job, recorded rather than blocking (above) |
| `ci-qemu-smoke` | tier | `smoke tiers` |
| `ci-negative-matrix` | tier | `negative tiers` (it only derives the category list the next job fans out over) |
| `ci-qemu-negative` | tier | `negative tiers` |
| `ci-proptest` | tier | `02-proptest` |
| `ci-unsafe-audit` | tier | `03-unsafe-audit` (also `Gate 2`) |
| `ci-host-bins` | tier | `01b-host-bins` |
| `ci-repro-check` | tier | `03b-repro-check` |
| `ci-arm64-check` | can be local | `cargo check -p fjell-arch-arm64 --target aarch64-unknown-none -Z build-std`: the `aarch64-unknown-none` target is **not installed** by `rust-toolchain.toml` (`targets` lists only `riscv64gc-unknown-none-elf`), so a local run first needs the target added there |
| `ci-fuzz-build` | criterion 9 | needs a nightly toolchain; runs on schedule and on dispatch |
| `ci-fuzz-run` | criterion 9 | needs a nightly toolchain and 300 s of fuzzing per target; skipped on push |
| `ci-miri` | criterion 9 | needs a nightly toolchain; skipped on push |
| `ci-verus` | gate | `Gate 10` (`verus-check --release-required`; the job runs `--all-pilot`, installs the prover that `TOOLCHAIN.lock` pins and checks its digest before unpacking it, and is **red** unless every target has one `MACHINE-CHECKED-PASS` -- it had `continue-on-error` and a hard-coded version until 0.57, and proved nothing from 0.43.0 to 0.56.0, E-174) |

**Criterion 8 includes re-opening two documents by hand, not just running a
gate.** [`docs/src/releasing/v1-limitations.md`](../releasing/v1-limitations.md)
and [`docs/src/compliance/standards-mapping.md`](../compliance/standards-mapping.md)
each assert, row by row, that a specific mechanism exists and works a
specific way. Gate 12's `standards-mapping` subcheck confirms every cited
path in the mapping still exists — it does **not** confirm the cited
artifact still supports the row's claim (RFC-0.27-003 R3's own disclosure).
A path that resolves is not the same thing as a row that is still true;
re-read both documents against the release's actual changes before the tag.

**The same limit applies to [`tests/evidence/`](https://github.com/nabbisen/fjell-os/blob/main/tests/evidence/README.md)
(RFC-0.27-004).** Gate 12's `evidence` subcheck confirms a citation resolves
to a file with well-formed provenance whose commit is a real ancestor of
`HEAD` — it does not and cannot confirm the provenance is *honest*, or that
the citing document's reading of the log is correct (the same weak
predicate, disclosed the same way, in the subcheck's own module doc and in
`tests/evidence/README.md`). Re-check any newly-promoted log's citation by
hand at each cut, the same as the two documents above.

**Criterion 9 is read from the run, never from anything else.**
`gh run list --workflow ci.yml` for the run whose `headSha` is the release
commit; `gh run view <id> --json jobs` for the conclusions. The run id and a
per-job table go in the release record.

**The jobs are of two kinds, and a red one is handled differently** (classified
at 0.50; until then this paragraph treated all 21 as one kind):

- **Correctness-gating — every job that concludes something about the tree.**
  A red one **blocks the tag or takes an accepted-risk statement under the
  existing rule — it is not noted and walked past.**
- **Publishing — `ci-pages` alone.** It is the only job in `ci.yml` that holds
  `pages: write`, an `environment:` and a `deploy-pages` step; if it fails,
  nothing about the tree is in doubt and withholding the tag is not the remedy.
  A red one is **recorded in the release record with its run id and what was
  not published** — recorded, not waived, not silent — and does not block the
  tag. To check that no other job has become one:

  ```sh
  grep -n 'pages: write\|deploy-pages\|^    environment:' .github/workflows/ci.yml
  ```

  Every hit lies between the `ci-pages:` and `ci-qemu-smoke:` job keys (two are
  comments inside `ci-pages`). A hit elsewhere means this classification is out
  of date.

**Criterion 9 reads two runs, and neither holds the whole set.** `ci-fuzz-run`
and `ci-miri` run only on `schedule` and `workflow_dispatch`, so the push run
skips them; `ci-pages` is guarded by `github.event_name != 'workflow_dispatch'`,
so the dispatched run skips it. So: **the correctness-gating jobs `fuzz-run`
and `miri` are read from the *dispatched* run; `ci-pages` (publishing) from the
*push* run; every other job from both.** The record names the two runs in its
criterion-9 section **labelled** — `push` followed by the run id, `dispatch`
followed by the run id, as `0.32.0` through `0.48.0` do — and **the
`release-records` subcheck of `consistency-check` reads exactly that wording**:
it fails a record, at or above the first one that names both, whose criterion-9
section does not. (`0.49.0` names only its push run; it is the one named
exemption, because a released record is not rewritten, and the exemption fails
the gate the day the record names both.) The check judges that the record *says*
it read both runs; whether they were green is the record's table, and the cut's.

This criterion exists because for four months nothing in this cycle
consulted CI, and so nothing noticed that **no CI job had ever built this
product**: every job that compiled for `riscv64gc-unknown-none-elf` died at
`-Z build-std` against an apt toolchain that ships the standard library's
source without its `Cargo.lock` (E-041, RFC-0.31-002). The badge on
`README.md` was red for the whole period and was right. Eleven documents
said "runs in CI on every push", each written from `ci.yml`'s text.

**The gates stay local, and that is deliberate.** This criterion records
what CI concluded; it does not move any gate into CI or make a release
depend on one. What it removes is the possibility of shipping while an
instrument the project believes in has been reporting nothing.

**Criterion 9 also covers the fuzz run, which no push run contains.**
`fuzz-run` runs only on `schedule` and `workflow_dispatch` (RFC-0.32-001 D5), so
the release commit's push run never includes it. Until 0.32 that made the job
structurally invisible at every cut: 0.31.0 shipped while every scheduled run
of the old fuzz job had failed for three months (E-043).

At every cut, **dispatch the workflow against the release commit** and read
that run too:

```sh
gh workflow run ci.yml --ref main          # main must be at the release commit
gh run list --workflow ci.yml --event workflow_dispatch --limit 5 \
  --json databaseId,headSha,createdAt,conclusion
```

Record its run id, date and per-job table beside the push run's, and for each
`fuzz-run (<target>)` job, the libFuzzer line from its log:

```sh
gh run view --job <job-id> --log | grep -oE 'Done [0-9]+ runs in [0-9]+ second\(s\)'
```

*Corrected at review, 2026-09-15: this command was committed as
`grep -E '^Done …'`, which matches nothing. `gh run view --log` prefixes every
line with the job name, the step name and a timestamp, so no line begins with
`Done`. Run against the green job `104405944986` it returned 0 lines while the
unanchored form returned 1. Under the rule below that a green job with no
`Done` line is red, the command as written would have turned every green
`fuzz-run` red, on the first cut to use it.*

- **A not-gated tier's job conclusion is not its result.** The negative-test
  jobs with `release_gated = false` run their step under `continue-on-error`,
  and GitHub's jobs API reports a step's *conclusion*, not its *outcome* — so a
  tier that failed reads `success`. For those jobs, read the log for the
  profile's own line (``profile `store` FAIL``) and record that. Found at the
  0.32.0 cut: `store` and `upgrade` failed in both runs, as recorded, and the
  0.31.0 record had listed both under success.
- **The dispatched run is the evidence; the latest scheduled run is context.**
  Record the scheduled run's id, date and head commit, but do not let it
  stand in for the dispatch. A scheduled run is almost always of an older
  tree — it ran on the last Monday — so it can show the job green on some
  earlier commit and never on this one.
- **If the dispatched run's head commit is not the release commit**, it is not
  the evidence. Dispatch again.
- **No scheduled run since the last cut** is recorded as such. It does not
  block; the dispatched run decides.
- **A green `fuzz-run` job with no `Done N runs in M second(s)` line, or with
  `M` below the configured 300 seconds,** is treated as red. A job can succeed
  while fuzzing nothing — an empty target, a missing corpus, `-runs=0` — and
  "the job passed" is not evidence it fuzzed. *The presence of the line alone
  does not show that: a seed replay prints it too, as `Done 5 runs in 0
  second(s)` — observed in `fuzz-build` job `104405551669`. Tightened at
  review, 2026-09-15.*
- **A red `fuzz-build` or `fuzz-run` job** blocks the tag or takes an
  accepted-risk statement under the existing rule. Record the failing step's
  name: a failure at *Build fuzz targets* on an unchanged tree is nightly
  drift; a failure at *Replay committed seeds* or *Fuzz `<target>` for 300 seconds* is a crash,
  and its input is in the run's artifacts. The answer document for
  RFC-0.32-001 §8 sets out why those two cannot land in the same step.

*Added by RFC-0.32-001 D6.*

**Criterion 11 reads what is known to be wrong with the dependencies.**
Its rule is written here, before the first cut that needs it, rather than
decided on the day ([RFC-0.32-004 §A](https://github.com/nabbisen/fjell-os/blob/main/rfcs/answers/RFC-0.32-004-advisories-that-exist-answer.md)).

- **A cut needs a green `dependency-advisories` run against the release
  commit's exact `Cargo.lock`, whose advisory database is no more than 7 days
  old.** Every run prints the database's commit, date and age. Record all
  three, with the run id.
- **If the database is unreachable on the day**, a green run from the
  previous 7 days against an **identical** `Cargo.lock` satisfies this
  criterion, and the record says so — naming that run. Nothing older does, and
  nothing against a different lockfile does. **Otherwise the cut waits.** It
  does not proceed with a note: a check that can be waived by writing that it
  was not run is a note, not a check. The window exists only so that an outage
  somewhere else cannot hold a release indefinitely.
- **A red run blocks the tag**, or takes an accepted-risk statement under the
  existing rule: the finding is an erratum, ACCEPTED by the architect, with a
  limitation in `v1-limitations.md`. A dependency advisory takes the same path
  as every other known defect.
- **The run's exit status matters, not only its colour.** Exit 1 is a
  finding. Exit 2 is a run that could not tell — including one that read a
  stale database, which `cargo-audit` does silently when it cannot fetch. Both
  are red; neither is read as "probably fine".
- **Read the finding's reach before its severity.** The run states that the
  published crates carry no third-party dependencies, and checks that it is
  true before printing it. Its first ever run was red (E-053) — for a
  benchmark harness and a lockfile entry compiled for no target. Record what a
  finding reaches, not only that it exists.

**The advisory register is read by Gate 12** (`security-advisories`) at
criterion 6, and the count of published advisories is recorded here. **An
advisory disclosed with this release is not part of the release commit.** Its
record names the release in `Fixed in`, and Gate 12 accepts only a version
that has been tagged — so the record is committed after the tag, which is also
when the process allows it to be public at all
([Security Advisory Process](../security/advisory-process.md) §4–§5).

*Added by RFC-0.32-004.*

**Criterion 10 exists because an exact pin goes stale by default.**
`rust-toolchain.toml` names one version and nothing moves it; that is the
point (E-037: a floating channel moved the compiler underneath every
committed artefact). The cost is that the version now only changes when
somebody decides, and this project reached **ten months and seven minor
versions** behind current stable without anybody deciding — in a
security-focused kernel.

Staleness was never an information problem: `rustup check` would have
printed the gap on any day of those ten months. What was missing was a
moment at which somebody had to answer for it. This is that moment, and the
threshold is what makes it one — a step that records a number and requires
nothing is a report, and this project has a demonstrated record of reports
not being read (E-041).

**Three minor versions** is about four and a half months at Rust's six-week
cadence: long enough to skip a release or two while something else is
urgent, short enough that no drift reaches ten months without a dated,
signed statement in a release record. It is a starting value; that one
exists is what matters.

**Read at the cut, not gated in the tree.** Every gate in this project is a
pure function of the committed tree, and the clean-clone check (which found
E-038) depends on that: re-running `consistency-check --all` on a committed
tree must answer what it answered then. A gate that consulted upstream's
current release would make every historical commit eventually red and every
record's "the gates passed" quietly false. So the gap is *observed* at the
cut and *recorded*, the same way criterion 9 treats CI — the gates stay
offline and deterministic; the outside world is read at a moment, written
where someone is already looking, and given teeth.

### Before criterion 4 — re-record the repro baseline after a version bump

**The workspace version is an input to the built binaries.** Cargo's `-C
metadata` incorporates the package version, so bumping
`[workspace.package] version` changes the emitted artefacts even when no source
line changed. `tests/repro/baseline-digests.txt` therefore goes stale at every
version bump, and tier 5 (reproducible build) fails until it is re-recorded:

```
rm tests/repro/baseline-digests.txt
cargo run -p fjell-repro-check -- --skip-build --record-baseline
```

The tool refuses to re-record over an existing baseline by design
(RFC-v0.21.3-001 §M4) — recording must never be a side effect of a check. The
deletion is deliberate and must be.

**Verify the regeneration before trusting it.** `git diff --numstat` on the
baseline must show only the lines a version bump can explain. A baseline
regenerated without that check would silently absorb a genuine reproducibility
failure, and the gate would report `PASS` from then on.

*Added 2026-08-03, during the 0.24.0 cut. The 0.23.0 cut hit the same thing and
handled it correctly, but the step was never written down, so it was
rediscovered as a red tier rather than followed as a procedure.*

**Criterion 1 is listed first and separately on purpose.** `0.21.2` failed
only this one criterion, and failing it makes every other criterion
unevaluable — a workspace that doesn't resolve means no gate, no test, and
no build can even run to tell you whether it would otherwise have passed.

**A gate that cannot run is not a passing gate.** If Gate 10 (Verus) reports
`CONFORMANCE-ONLY` because the prover is absent, that is a **failure**, not
an abstention (RFC-v0.18-001). This is the criterion most likely to be
softened under time pressure — it must not be.

## After the tag — the GitHub Release is created by `release.yml`

**Pushing the tag publishes a GitHub Release** (RFC-0.48-003; the owner's rule: the tag *is* the authorization signal, so
publishing from it bypasses nothing). The workflow `.github/workflows/release.yml` is **two jobs, and `contents: write` exists
in exactly one of them** — the last, which runs only if the first passed **and its `ready` output is `true`** (a *deferred* run ends
green having published nothing, and only that condition keeps it from publishing). The workflow has **two triggers** — the tag push, and
`ci` concluding on `main` (E-144) — because a tag pushed after CI finished must publish at once, and a tag pushed during CI must not wait. `verify` runs `cargo xtask release-preflight`, whose
preconditions each **refuse**: the tag is a bare `MAJOR.MINOR.PATCH`; it equals the workspace version **at the tagged commit**;
that commit is an ancestor of `main`; `CHANGELOG.md` has a non-empty `## [<v>] — ` section and `releases/<v>.md` exists
(both read from the **tag's** tree, not the checkout of `main`); whether a Release already exists can be told; CI on that commit concluded `success` (**read once, never waited for** — E-144: a wait bound went stale at the cut where CI
passed it, so there is none; a run still in progress is **deferred**, the workflow ends green having published nothing, and its
`workflow_run` trigger runs it again **when `ci` concludes for that commit**; a `ci` that concluded anything but `success` **refuses**, and
nothing publishes); and no `v`-prefixed tag exists.

**A Release that already exists is not a failure** (E-152, RFC-0.55-002). When both triggers run for one tag, the later one finds the
Release made and ends green, saying `NOTHING TO DO` and that it published nothing — on the tag-push path as on the `workflow_run` path.
It is not ready, so `publish` does not run. A precondition that refuses still refuses, Release or no Release.

**It does not verify the tag's signature** (see *The signature is verified at the cut, not by the workflow*, below). The number
**5** is deliberately absent from the list: it was a precondition, withdrawn before the first release, and the others keep their
numbers because the workflow's output and this document already use them.

**Run it first.** Before pushing the tag:

```
cargo xtask release-preflight <version> --dry-run
```

It judges everything it can read offline and says plainly which two it did not (no Release exists; CI succeeded). *(Run at 0.48:
against the real `0.47.0` tag it passes; against `0.48.0` before that tag exists it fails on exactly preconditions **1, 2, 3
and 4**, the ones that read the tag's tree or commit, and on nothing else. A `v`-prefixed name fails by precondition number.)*

**The Release's body is the CHANGELOG section for that exact version** plus one line linking `releases/<v>.md` **at the tag**.
GitHub's generated commit list is never used, and the record is **linked, never copied** — two drifting copies of one fact is
the E-114 family. `cargo xtask release-notes <version>` prints it.

**What the workflow does not do, on purpose.** It attaches **no archive**. `fjell-os-v{version}.tar.gz` is signed with the offline
release key at Step 12b, *after* the tag; at the moment the push fires, the signature does not exist and cannot be verified
there, and an unsigned archive beside a trust report is the claim-without-enforcement this project spent a milestone deleting.
**Attaching it with a CI-held signing key would trade the property Step 12b exists to keep — the release key offline — for a
convenience, and is not an improvement.** The archive and its signature are attached as a cut step, after Step 12b, and verified
by the `verify-bundle-sig` run the checklist already prescribes. *(Whether that step — `gh release upload` — has ever been performed is
row `12b` of [the checklist's table of what each step has been exercised at](./release-checklist-record-to-0.57.md#what-each-step-has-been-exercised-at), which
cites the record that says so; this note does not restate it, because it used to predict a cut that never came and stood for seven releases
as though it were a record. The reason a Release carries no assets is design, and stays here: the release key is offline, so signing and
attaching is the owner's step and not the cutter's.)*

**The signature is verified at the cut, not by the workflow.** The workflow does **not** check that the tag is signed, annotated or
verifies against any key, and there is **no key in the repository** for it to check against. The signature is verified by the
architect at the cut, with `git tag -v <version>`, **before the tag is pushed**, and the result is recorded in the release record
(its `Signature` row). That is where the assurance lives. **Neither GitHub's "Verified" badge nor `gh release create --verify-tag`
covers it:** the badge is visible and not enforced, and `--verify-tag` only aborts when the tag does not exist in the remote.
*(A workflow check would have caught an accidentally unsigned or lightweight tag and nothing else — whoever can push a tag can
push to `main` and change a committed key — and it would have repeated a step every cut already performs. RFC-0.48-003 records
the withdrawal.)*

**A failed run is not a failed release.** The tag, the crates and the cut stand. A red `verify` job leaves **no Release and no
half-state** (it writes nothing). Fix the cause and re-run the job — a re-run is safe, because a tag that already has a
Release is never ready, so nothing is duplicated. Delete and re-push the tag **only if the tag itself was wrong**; moving a tag is the owner's act, in the open. The
first time this goes red it will look like a failed release to whoever sees the email; it is not.

**The first real fire is the owner's, and it is the only part not demonstrated in advance.** Everything else is: each
precondition is a tested pure function shown failing by its own number; `release-records` (Gate 12) judges this file. The live GitHub run is the one thing that cannot be, so the release record for the first tag says so rather than claiming
the mechanism is proven end to end.

## After the tag — republish the crates.io front page

Two crates are published: **`fjell-abi`** (the stable ABI surface) and
**`fjell-os`** (the project's entry point — its README *is* the crates.io
landing page, and it states the project's version and status).

**Both go stale the moment a release ships without them.** `fjell-os`'s page
asserts where the project is; if `0.27.0` is tagged and nothing republishes,
crates.io shows `0.26.0` and `0.26`-era status text indefinitely — a document
making a claim with nothing keeping it current, which is the exact defect this
project has spent several milestones removing from its own tree.

After the tag is applied, in this order:

```
cargo publish -p fjell-abi
cargo publish -p fjell-os      # depends on the version just published
```

`fjell-os` cannot publish first: it depends on `fjell-abi` at the workspace
version, so that version must already be on the index.

**And it cannot be dry-run first either** — measured at the 0.33.0 cut:
`cargo package -p fjell-abi --no-verify` succeeds and writes the `.crate`, while
`cargo package -p fjell-os --no-verify` **fails, exit 101**, *"failed to prepare
local package for uploading"*, because the index has no `fjell-abi 0.33.0` yet
(*"candidate versions found which didn't match: 0.32.0, 0.31.0, …"*). So the first
irreversible step is necessarily taken with the second crate unpackaged. **That
failure is the expected state before the first publish, not a defect** — do not
chase it, and do not take it as a reason to loosen the dependency to a range.
Package `fjell-abi` first to confirm the manifest and the file list, publish it,
then package and publish `fjell-os`.

**The landing page was re-read and corrected before the tag**
([*Before the tag — re-read the crates.io landing page*](#before-the-tag--re-read-the-cratesio-landing-page)),
so nothing remains to change here, and **this step now checks that rather than assuming it**:

```
test "$(git rev-parse HEAD)" = "$(git rev-list -n1 <version>)" && test -z "$(git status --porcelain)" && echo "publishing the tag's tree"
```

It prints nothing and exits 1 unless `HEAD` **is** the tagged commit and the working tree is clean —
`cargo publish` packages the **working tree**, not the tag, so this is the one comparison that makes
*the tag, `HEAD`, and the published tarball are one commit* a fact rather than a hope. *(Run at 0.48 against
the real 0.47.0 situation, where `HEAD` was three commits ahead of the tag: it refuses. At the tag, clean: it
prints the line. At the tag with one byte appended to a tracked file: it refuses.)*
**If it refuses, stop: do not publish a tree the tag does not name.** A correction that cannot wait is a new
commit and a new tag, not a quiet divergence (E-130).

**Who applies the tag (D3, ruled 2026-12-23).** The tag is the **owner's decision and the architect's act**:
the architect applies it, per release, **only on the owner's explicit authorisation for that release**. This
stood unruled from `0.52.0` to `0.55.0` — those four records recorded exactly this practice while this step
said only *"the tag is the owner's"*, and `releases/0.55.0.md` left the step unedited rather than let a
document assert a rule nobody had made. **Per release, not standing**, and the reason is the irreversibility:
pushing the tag publishes a GitHub Release (RFC-0.48-003 — the tag *is* the authorization signal), so it is
the one act in this cycle that cannot be taken back, and a version can be yanked but never deleted. A
standing authorisation would remove the human decision immediately before the only unrepeatable step.

**Publishing is irreversible.** A version can be yanked but never deleted, and
the name cannot be released. This step has the tag's shape: the owner's authorisation, per release, and the
architect's act on it — which is what `0.52.0`–`0.55.0` record, where **one answer authorised both**
(*"You may do the tag and publish of 0.55.0 if ready"*). *Recorded here as the practice those four records
hold; D3's ruling of 2026-12-23 was put and answered about the tag, and this step was not separately ruled.*

### Before criterion 12 — read the action pins against upstream

**Shaped deliberately like criterion 10**, which records the toolchain pin against current stable
and blocks a tag at more than three minor versions behind. The same question, for the actions that
produce a release's evidence.

```sh
/usr/bin/grep -arn 'uses:' .github/ | sort -u
```

For each distinct `actions/<name>@vN`, compare `N` against the action's current major, and record
the pin, the current major and the gap. **What blocks a tag is not being behind — it is being
behind on a runtime upstream has removed.** A pin two majors back that still runs is recorded; a
pin whose Node runtime no longer exists on the runner is a release blocker, because the evidence
criterion 9 reads arrives through those actions.

**Why this is a cut criterion and not a subcheck.** Currency cannot be judged without the network,
and *"the gates stay local, and that is deliberate"* — the sentence criterion 9's own section uses.
There is no `dependabot.yml` either; **this criterion is the only thing that looks.**

*Added 2026-11-12, after **E-113**. At the 0.42 cut, four actions targeted Node 20 — whose removal
from hosted runners was already seven weeks past — and the runner said so in every job:
`##[warning]Node.js 20 is deprecated … forced to run on Node.js 24`. Nothing read it. The 0.42
scope had recorded the problem as **one** stale pin at one line; it was **seven pins across four
actions**, and `upload-artifact` was pinned at **two different majors in the same file** with
nothing saying which was intended. A second subcheck forbidding that split was proposed and
**withdrawn**: it catches the symptom, and this criterion catches the cause whether or not a
second major ever appears.*

### Before criterion 1 — bump the two version strings, not one

`[workspace.package] version` in the root `Cargo.toml` is the version being
released. It is **not the only place the version is written**:

```
Cargo.toml                     [workspace.package] version
crates/fjell-os/Cargo.toml:15  fjell-abi = { path = "...", version = "<same>" }
```

A path dependency needs an explicit `version` to be publishable, and Cargo
offers no way to inherit the workspace *package* version into a dependency
requirement — so this string must be bumped by hand at every release, and the
two must agree. **If they disagree the workspace does not resolve at all**,
which fails exit criterion 1 and makes every other criterion unevaluable.

*Added 2026-09-05, during the 0.27.0 cut, which is where it was found: bumping
only the workspace version left `fjell-os` requiring `fjell-abi 0.26.0` from a
workspace that now contained `0.27.0`, and `cargo metadata` failed. Nothing
checks the two agree — recorded as **E-030**.*

### Before criterion 1 — three more version strings, and the step 7 this procedure never named

The section above names five strings: the two in `Cargo.toml`, and the three logo URLs
below. **The version lives in eight places.** The other three:

```
README.md:22                        Current version: **<version>**
README.md:9                         the shields.io badge, version-<version>-blue.svg
docs/src/releasing/v1-readiness.md  ## Summary at <version>   (the heading)
```

Re-taking the readiness heading also means appending the cut's clause and re-running
`cargo xtask readiness-check` for the counts rather than copying the previous cut's.

**And the step nobody wrote down: the milestone's RFCs move `accepted/` → `done/`.** Every
cut since at least 0.35.0 has done it as an explicit numbered step — the 0.41.0 commit
subject reads *"0.41.0 step 7: move 0.41's six RFCs accepted/ -> done/, links, Status lines,
rfcs/README.md"* — and it is **five** tasks, not the four that subject implies.

**Run the command (RFC-0.43-004, E-116):**

```bash
cargo xtask rfc promote 0.43.0 --dry-run   # prints exactly what it would change; writes nothing
cargo xtask rfc promote 0.43.0             # does it
```

`<version>` is the full release version. It selects the RFCs in `rfcs/accepted/` whose
**`**Ships in:** <milestone>`** header field is that version's milestone (`0.43.0` and a later
`0.43.1` both mean `0.43`) — **not** by the number in the filename (RFC-0.55-004, E-163) — and
is written into each RFC's `Implemented (<version>)` status and the README's `Shipped` column.
The command is **all-or-nothing** — if any task cannot be derived for any RFC it changes nothing
and lists every reason — and it **does not touch the git index**: it renames with the filesystem
(not `git mv`) and prints the complete list of changed paths, **old and new**, for you to stage
explicitly (`git add -- <the printed paths>`). That is deliberate: `git mv` stages the rename the
moment it runs, and the edits come after, which is the window in which `a130ace` committed three
renames with none of their `Status:` edits. It does **not** repair a half-moved tree (it refuses
and says what is inconsistent) and it does not run the gates: run
`cargo xtask consistency-check --all` afterwards.

**What it does not write is prose.** The moved README rows are mechanical stubs
(`— tracks <erratum>`); the hand-written summary — `closed **E-nnn**; …` — is the architect's.
And when the Accepted folder empties, the milestone narrative in that README section is replaced
by the fixed "Nothing is accepted" text, as the 0.42.0 cut did by hand: copy the narrative
elsewhere first if it should be kept.

**The five tasks it performs — kept written down, so the shape of the move survives the tool
and can be done by hand if the tool is unavailable:**

1. move each `rfcs/accepted/RFC-*.md` whose **declared `**Ships in:**` field** is this release's
   milestone to `rfcs/done/` (the folder is the source of truth) — selection is by that field,
   **not** by the number in the filename, which names the line an RFC was *written* in: RFC-0.34-001,
   -002 and -003 shipped in 0.33.0 and a filename match missed them, and RFC-0.55-003 was written in
   0.55 and ships in 0.56 and a filename match included it. The `ships-in` subcheck holds the field
   on every RFC in `proposed/` and `accepted/`. Move with a plain rename, **then stage explicitly**,
   not `git mv` followed by edits;
2. each RFC's line 3, `**Status:** Accepted — accepted <date>` →
   `**Status:** Implemented (<version>) — accepted <date>`, keeping its own accepted date;
3. each `rfcs/handoffs/<RFC>/implementation-handoff.md` line 3 — the governing-RFC **link**,
   `../../accepted/` → `../../done/`;
4. the same file's line 5 — `**Status:** inherited from the governing RFC (Accepted, …)` →
   `(Implemented, <version>)`;
5. `rfcs/README.md`: move each RFC's row from the **Accepted** table to the **last Implemented**
   table with `<version>` in its `Shipped` column, set the Accepted heading to `— none` with
   its one-line "Nothing is accepted and awaiting a cut" text, and update **both** counts at
   the top of the file (`## Implemented (done/) — N files`, and the
   `N RFCs plus \`v0.7.x-index.md\`` line, which is that total minus one).

**Every omission above is caught by a subcheck — which is the point, and the problem.**
`version-currency` reads `README.md` against the workspace version and fails on any stale
mention; `readiness-summary` fails on the heading; `handoff-status` fails a handoff whose
Status disagrees with its governing RFC's; `doc-links` fails a link left pointing into
`accepted/`. A reader following only the five documented strings produces a tree that **four
subchecks reject**. So the cut has been kept correct by `consistency-check` rather than by
this document — adequate as a safety net, poor as the record that gets handed to an
implementer.

**The one case no gate catches: a wholly skipped move.** If nothing moves, every `Status:`
still says `Accepted` and agrees with every handoff, and `doc-counts` checks the five counts
against the folders *as they are* — so RFCs left in `accepted/` keep them self-consistent and
nothing fires. Only a *partial* move is caught. (`cargo xtask rfc promote` makes the wholly
skipped move unlikely rather than detected: there is one command to run, and it refuses rather than
half-doing it. It does not make the skip impossible — nothing gates that the command was run.)

*Added 2026-11-11, during the 0.42.0 cut, where `README.md:22` still read `0.41.0` after all
five documented strings had been bumped. Recorded as **E-116**, whose first draft claimed
nothing checked that line — `version-currency` does, and finding that out is what located the
badge at line 9. The lesson kept in the entry: the question "is this gated?" is owned by
running `consistency-check --all` after a bump, not by reading this procedure.*

### Before criterion 4 — rebuild before re-recording the repro baseline

The repro-baseline step below records digests of the **committed prebuilt
binaries** (`crates/fjell-kernel/prebuilt/*.bin`). `--skip-build` does not
rebuild them, so recording a baseline before `cargo xtask build` has run at the
new version captures the **previous** version's binaries and locks in a digest
that a later real build will not reproduce.

Order: **bump the versions → `cargo xtask build` → delete and re-record the
baseline → verify the diff.**

*Added 2026-09-05, during the 0.27.0 cut. Recording first produced an empty
`git diff` — which looks like a clean result and is actually the failure: the
baseline had absorbed 0.26.0-era digests unchanged. After the build, the diff
was one line, for the one binary the version bump moved.*

### Before criterion 6 — confirm the ABI baseline is current (it should already be)

`tests/abi/snapshot.json` is the record of the surface this project promises not
to break.

```
cargo run -p fjell-abi-snapshot --release -- --verify
```

**`Removed`, `Changed sig`, and — since RFC-0.30-002 — `Added` must all be 0.**
Gate 4 now fails the moment any of the three is non-zero (`Added` used to be
treated as free; it no longer is), so an ABI-adding line cannot merge without
having already enumerated the additions, named the RFC behind each, and
re-recorded the baseline itself — the enumeration happens **where the
knowledge is**, not deferred to whoever happens to run the cut.

This step is therefore a **confirmation, not a task**: if it finds `Added: N`
here, an ABI-touching line merged without regenerating, which Gate 4 should
have already refused. Treat a non-zero reading at the cut as its own finding
— the enforcement failed somewhere upstream — not as routine cut-time work to
do now.

*Added 2026-09-08, during the RFC-0.28-004 review. The cycle had no ABI step at
all: the `0.27.0` cut did not touch the snapshot, the baseline had not moved
since `40ea59b`, and the tree had drifted five items ahead of it. Recorded as
**E-035** — this step is written down but nothing enforces it.*

*Rewritten 2026-09-10, RFC-0.30-002 §5/R3 (E-035 closed). The cut-time
"enumerate here" step above is what let the drift happen — a hazard that is
free to defer is a hazard that gets deferred, exactly as this project's own
five-item drift (recorded just above) demonstrated. Moved the enumeration to
the moment of addition, where nothing about it has to be reconstructed
later.*

### Before the tag — verify the CI run for the exact commit being tagged

Exit criterion 9 has the release record cite a CI run, and **a record can
never cite the run of its own commit**: the commit that names a run id is
always later than the run it names. That is unavoidable and it leaves the
final commit — the one the tag goes on — uncovered by the record's own
citation.

**The tag closes it, because a tag is not a commit.** Before applying it:

```sh
gh run list --workflow ci.yml --limit 5 --json databaseId,headSha,conclusion \
  --jq '.[] | select(.headSha=="<commit being tagged>")'
```

Green, for that exact SHA, observed — not inferred from the record's run and
not read from `ci.yml`. A red or missing run blocks the tag under the same
rule as criterion 9 itself.

**The fuzz dispatch is not repeated for the tagged commit when nothing it
fuzzes has changed.** The dispatched run of the release commit covers the tag
if `git diff --name-only <release commit> <commit being tagged>` touches
nothing under `fuzz/`, `crates/`, `tools/` or `.github/` — the commits after the
release commit are the record and review documents. If it touches any of them,
dispatch again against the commit being tagged and read its `fuzz-run` jobs as
criterion 9 does. *(Added at RFC-0.32-001's review: criterion 9 now reads a
dispatched run, and the boundary above applies to it the same way.)*

*Added 2026-09-13, at the 0.31.0 cut's review. The implementer raised the
boundary on criterion 9's first exercise and offered three options, all of
which moved the uncovered commit rather than removing it. Putting the check
at the tag terminates the regress: applying a tag creates no new commit to
verify. They had already observed the final tree's run (`34703982615`) and
declined to invent the requirement, which is why it is written here rather
than assumed.*

### Before the tag — re-read the crates.io landing page

**`crates/fjell-os/README.md` is the page outsiders see first**, and it carries counts and status claims —
errata totals, what has and has not booted on hardware, what is and is not a stable dependency. Those are the
same kind of claims that went stale in `README.md`, `ROADMAP.md` and the errata register. **Re-read it against
this release's actual changes, and correct it, *before the tag is applied*.**

**Why before, and not after as this document used to order it (E-130).** `cargo publish` packages the
**working tree**, not the tag. A correction the re-read finds *after* the tag therefore lands in a commit the
tag does not name, and the published crate is one commit ahead of the tag it is supposed to correspond to.
That happened at 0.45.0 (argued there as a one-off) and again at 0.47.0, where the page said *"7 accepted
limitations"* against a register carrying 6 — **twice in three cuts**, and the second time the re-read had
been correctly done and was correctly acted on; it was the *order* that made acting on it divergent. **Only the
logo-URL checks need the tag to exist** (they fetch `raw.githubusercontent.com/<tag>/…`); the re-read needs
nothing from it. The two used to be ordered together, so a correction found by the second landed after the
first.

**What is gated and what is not.** Gate 12's `landing-page` subcheck compares the crates.io page's one errata figure —
*N accepted limitations and M open* — with the register's Summary table, **fails if that page states a count of gates**
(*"eleven mechanical gates"* was a third hand-maintained figure; the page now states none), and compares the repository's
root `README.md` — its readiness counts and its *N files in `done/`* — with the matrix's own summary table and the
folder. **Nothing else on either page is checked**: prose, the claim about what has booted on hardware, and what is and is
not a stable dependency are the re-read's job, by hand. The tier count is derived and gated separately
(`the_readme_tier_count_is_the_derived_one`).

*Reordered at 0.48 (E-130). The paragraph used to sit under "After the tag" as "Before publishing, re-read".*

### Before the tag — pin the crates.io logo URLs to this release's tag

`assets/` sits at the repository root and is therefore **not in either crate's
published tarball**, so the logo has to be fetched over the network. Three URLs
do that:

```
crates/fjell-os/README.md:2      the crates.io landing-page banner
crates/fjell-os/src/lib.rs:5     html_logo_url      (rustdoc sidebar)
crates/fjell-os/src/lib.rs:6     html_favicon_url
```

Between releases they carry **the previous release's tag**, and each cut
rewrites them to its own.

The reason is that a `main`-pinned URL would be **wrong for a published
page**: crates.io renders a version's README forever but re-fetches the image
every time someone loads it, so a `main`-pinned URL means an old release's
page silently changes appearance whenever the logo is touched — and breaks
outright if the file is ever moved. A published page is a point-in-time
artifact and its images should be too.

*(Corrected 2026-09-13, at the 0.31.0 cut's review. This paragraph said the
URLs "point at `main` between releases". They did, for five days: between
`4afdcd7` (2026-08-31, when the logo landed) and the `0.27.0` cut that first
pinned them. `git log -S` confirms they have been touched at cuts and nowhere
else since, so the sentence had been untrue for four releases. Flagged by the
implementer and left for the architect, correctly — it is this document's
statement of its own intent.)*

So, **in the version-bump commit, before the tag is applied**, rewrite the
previous release's version to this one in all three (`/main/` only if this is
the first cut after a logo change):

```
https://raw.githubusercontent.com/nabbisen/fjell-os/0.27.0/assets/logo.png
```

**The tag has no `v` prefix** (see *Required artifacts*, item 1). `/v0.27.0/`
would 404 — the same broken-reference class the `Shipped` column carried for
~150 rows before RFC-0.27-001.

The URL is deliberately committed pointing at a tag that does not exist yet;
it starts resolving the moment the owner applies it. **After tagging, verify
rather than assume** — this is the one landing-page check that needs the tag, and the only one that stays
after it:

```
curl -s -o /dev/null -w "%{http_code}
" \
  https://raw.githubusercontent.com/nabbisen/fjell-os/<version>/assets/logo.png
```

`200` before `cargo publish`, not after — publishing is irreversible, and a
404 baked into a published page cannot be corrected without a new version.

*Added 2026-08-31 (owner-approved). The `main`-pinned form shipped in the logo
commit and was briefly a live 404, because `main` was 116 commits behind the
branch carrying `assets/`; fast-forwarding `main` fixed that instance and left
the moving-target problem, which this step closes. Nothing mechanical checks
these three URLs — a candidate for whichever line takes E-026 and the E-014
literal-predicate family.*

*Added 2026-08-27, when the two crates were first published. Written down
immediately rather than after the first stale page, on the reasoning that the
repro-baseline step cost a red tier before anyone recorded it.*

## The owner is asked about the forward plan before a cut starts

*Ruled 2026-12-28 (RFC-0.57-001, Amendment 1).*

The request to start a cut asks the owner whether the plan in `ROADMAP.md` still holds, and lists what has changed since they were last
asked: steps finished or begun, and limitation rows a step depends on. The answer is recorded in the line *Forward plan affirmed by the owner*, as
the version being released and the date of the answer. **Only the owner's answer moves that line.** An authorisation that does not mention the
plan is not an answer about it. Ask again.

## The CHANGELOG holds a window, and points at the record

*Added with RFC-0.57-004, at `0.57.0`.*

`CHANGELOG.md` is the short, current answer to "what changed lately"; the long answer is the release record, `releases/<version>.md`, and
it is never retired. So the file does not keep every section for ever, and it does not repeat the record:

`CHANGELOG.md` holds the **10** most recent version sections; older ones are retired to `docs/src/history/changelog-<major>.<tens>x.md`
(`0.46.0` to `changelog-0.4x.md`), newest first on each page, listed in the book's `SUMMARY.md`.

* **The number above is the one place the window is written.** The `changelog` subcheck reads it from this sentence, holds no number of its
  own, and is red if the sentence is missing or unreadable. Changing the window is a change to this sentence.
* **The window is counted from the file's headings**, not from the records, so the check speaks in the commit that adds the eleventh
  section -- before any record exists. The commit that adds a section therefore also retires the oldest one.
* **Retiring is a command, not an edit:** `cargo xtask changelog retire` moves the last version section, and its link definition, to its
  page. It refuses if the text would change by a byte, or if the page already holds that version, and it writes the destination before it
  shortens the source, so an interruption leaves the section in both places (which the `changelog` subcheck names) and never in neither.
  Re-running it finishes the move. Run it when the `changelog` subcheck asks.
* **Every version section's bracket is a link to its record:** `[0.56.0]: releases/0.56.0.md` at the foot of `CHANGELOG.md`; on a history
  page the same definition is the absolute repository URL, because the book does not contain `releases/`. A version with no record
  (`0.18.3`..`0.21.2`) has no link and the page says so. Which versions have a link is **derived from which records exist**, not listed.
* A version's section is in `CHANGELOG.md` **or** on its one page, never both, never neither: `release-records` finds a record's section
  through the same lookup (`changelog::locate`), so retiring a section does not make a record "have no section".

## Required artifacts per release

1. **A git tag** — bare version, no `v` prefix (e.g. `0.21.3`, not `v0.21.3`;
   Rust crate convention).
2. **A CHANGELOG entry**, dated, under the version being released, with its link definition at the foot of `CHANGELOG.md`, and the file
   within its window (older sections retired by `cargo xtask changelog retire` to `docs/src/history/changelog-<major>.<tens>x.md`).
   From `0.57.0` it says what changed for a user or maintainer and what they must do; the measurements are in the record (step 8 of
   [the handoff](../releasing/release-handoff.md)).
3. **A release record**, committed at `releases/<version>.md`,
   containing:
   - the exit-criteria table above, with real command output for each row
   - the full `release-rehearsal` gate table
   - known limitations at this release
   - from `0.55.0`, a `**Cut review:**` header line (RFC-0.55-005, E-166): the
     path of the review record of this cut, written by a party that did not
     produce the candidate, or `none` with the reason — and `none` requires the
     accepted-risk statement below, naming this field. Written when the review
     it names exists, by whoever finalises the record at the cut — not by the
     candidate's producer, so a candidate's draft record lacks it and
     `release-records` refuses it until the cut fills it. Gate 12's
     `release-records` asserts it; it checks that a reviewer is named, not that
     the review found anything
   - **from `0.56.0`** (RFC-0.56-002 D3, D5), that path must **resolve in the
     tree the record is published in** — a non-empty file the repository's
     `.gitignore` does not exclude. A path outside the published tree is still
     allowed, but the record must then carry a second header line,
     `**Cut review not in this tree:** <reason>`, saying so and why; a record
     naming a path the tree lacks and stating nothing **fails**. That reason
     line is refused beside a path that does resolve, and beside `none`.
     Records below `0.56.0` are judged only on carrying the field, so `0.55.0`
     — whose value is a `.git-exclude/` path — still passes and is not
     retargeted. **Why the floor is not retroactive:** a released record is
     never rewritten, and the published `0.55.0` record names a path no clone
     contains. Cut reviews from `0.56.0` are committed in the tree at
     `releases/reviews/<version>-<round>.md` (D2), so the ordinary case is that
     the path resolves and no second line is needed
   - an accepted-risk statement, if and only if a gate that should block did
     not pass and the owner explicitly accepted the risk — never written
     unilaterally to paper over a red gate
4. **From `0.56.0`, the run summary the trust report cites, promoted into the
   tree** (RFC-0.56-002 D4). `releases/trust-report.txt` §6 names a `test-all`
   run, and a run lives under the gitignored `tests/runs/`, so a reader of the
   published tree cannot recompute §6's figures from it. Three steps, **in this
   order**, after the full `test-all` whose run the record cites:

   1. **Run the command §6 prints, with one word replaced.** When nothing is
      published, §6's `Published copy:` line carries the exact
      `cargo xtask evidence promote --summary --run-dir tests/runs/<run-id>
      --instrumented DECIDE-none-or-describe` invocation for that run. Paste it
      rather than reconstructing it — the generator and the tool share one
      definition of its **shape**, and a test holds them equal — then **replace
      `DECIDE-none-or-describe`**, with `none` if the run was of an unmodified
      build, or with a description of what was instrumented and that it is gone.
      **Pasting it unchanged is refused by name and promotes nothing**, on
      purpose: `--instrumented` has no default answer
      (`tests/evidence/README.md`), and a printed command that pre-filled it
      would let a paste assert a provenance fact nobody decided. Promotion is a
      deliberate act — there is no path to it from `test-all` or
      `release-rehearsal`.
   2. **Regenerate the report**, so `Published copy:` names the promoted file
      and the QEMU smoke line carries the verdicts instead of pointing at a run
      directory no clone contains.
   3. **Verify it:**

      ```
      cargo xtask trust-report --verify --require-published
      ```

      which reads the committed report against the summary it cites and exits
      non-zero when a figure disagrees, when the file does not read, or when
      the report publishes nothing. **`--require-published` is not optional
      here**: without it the command exits 0 with `NOTHING COMPARED`, which is
      not a pass of the figures and says so itself.

   Between steps 1 and 2 the `evidence` subcheck is **red**, by design: the
   promoted summary is not yet cited by anything, which is what that subcheck
   refuses. Finish the sequence rather than reverting step 1.

`v1.0.0` remains under explicit owner publication control (DEC-002),
unaffected by this cycle: everything is prepared, and the owner alone applies
that specific tag, cycle or no cycle.

The release record is the substantive addition this cycle makes. Before it,
"all eleven gates pass" lived only in prose in a handoff bundle and could
not be re-derived after the fact. A tag without a record is a claim without
evidence — the exact failure mode this project exists to eliminate in its
product, and it should not be tolerated in its process either.

## Who runs the procedure

Who may run this procedure, and who must authorise a step, is governed outside this repository. This document
describes **the procedure**, not who is entitled to run it. Where a step's actor is part of the procedure's
safety, **the step says so, at the step**.

*Added 2026-12-06 (E-166, RFC-0.55-005). This section was a Roles table, added 2026-09-10 to give an earlier
table the key it lacked (E-039). It assigned **Apply the tag** to the implementer, and said the implementer
executes this cycle, while this document's own body says the tag is the owner's — it says so in its
account of the GitHub Release and again of publishing. It was removed rather than corrected: a derived copy
of an authority this repository cannot read is not maintainable, and the drift was found by the owner, not by
any instrument here.*

## Known-bad releases

When a released version is later found unusable, add a **`KNOWN-BAD`** note
to its changelog section, in `CHANGELOG.md` or on its history page, naming the
defect and the superseding version.
**Do not delete or move the tag** — history stays honest; the record
explains what went wrong rather than hiding that it happened.

`0.21.2` is marked `KNOWN-BAD` under this rule (RFC-v0.21.3-001, RFC-v0.21.3-002
Decision request 2): its workspace manifest did not parse, so nothing in
that release builds and no gate in it could run.

## Release archive convention

Fjell's release archive is `fjell-os-v{version}.tar.gz` and unpacks to a
single top-level `fjell-os-v{version}/` directory (e.g.
`fjell-os-v0.21.3.tar.gz` → `fjell-os-v0.21.3/README.md`, not `README.md`
directly at archive root). This is this project's convention, stated once,
here — not an exception logged against a generic rule, and not duplicated
elsewhere. The reason: extracting ~90 entries directly into the caller's
current directory has no undo; a single named parent directory does.
`crates/fjell-tools/src/package_release.rs` implements this and does not
change (RFC-v0.21.3-002 Decision request 1, owner-accepted 2026-07-30).

## What this cycle does not cover

- It does not replace [the v1.0 release checklist](../releasing/release-checklist.md),
  which stays authoritative for `v1.0.0` specifically (bundle signing,
  offline release key, attestation — deliberately heavier than any v0
  release needs).
- **It does not move any gate into CI.** Every gate in this cycle runs
  locally and still does; a release does not depend on a CI run passing,
  and CI runs no gate that the cycle relies on. What the cycle now does
  with CI is *read it*: exit criterion 9 records the release commit's run
  id and per-job conclusions, and a red job blocks the tag or takes an
  accepted-risk statement. Recorded, not deferred to.
  *(Until 2026-09-12 this line read "It adds no CI enforcement. This is a
  documented, followed-by-hand cycle." That was honest and it was the
  reason nothing noticed E-041 for four months — a cycle that consults no
  instrument cannot be told the instrument is broken. RFC-0.31-002 D7.)*
- It does not change version-numbering semantics or decide `v1.0` timing —
  both remain owner authority, untouched.
