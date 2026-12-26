# RFC-0.56-005: The published Pages remedy cannot work, and a job re-run is not a re-dispatch

**Status:** Implemented (0.56.0) — accepted 2026-12-08
**Milestone:** 0.56
**Ships in:** 0.56
**Written:** 2026-12-07, in the 0.55 line, at `3f968f5`
**Author:** the architect
**Evidence:** `file:.github/scripts/pages-duplicate-refusal.sh`, `test:crates/fjell-tools/tests/pages_duplicate_refusal.rs::two_unexpired_artifacts_of_this_run_are_refused_with_the_ids_and_the_remedy`, `test:crates/fjell-tools/tests/pages_duplicate_refusal.rs::the_ids_a_refusal_names_are_the_ids_in_the_listing`, `file:docs/src/releasing/v1-limitations.md`
**Errata:** **E-172**, filed 2026-12-22 at `OPEN`, and this RFC is its remedy. `ACCEPTED` remains the
owner's alone and would remove the tag-blocking pressure deliberately.

**This RFC was RFC-0.56-003's Item B until 2026-12-22**, when the owner decided it should be its own RFC.
Three things are kept rather than tidied, because every review round, commit message, errata entry and
handoff section written between 2026-12-08 and 2026-12-22 cites them: the **decision numbers D5-D8**, the
**acceptance criteria numbered 5-8**, and the **acceptance date**, which is when the owner accepted this
text as part of RFC-0.56-003 and not when it was re-homed. The implementation record — seven review rounds,
six corrections — is in [RFC-0.56-003's handoff](../handoffs/RFC-0.56-003-the-small-items-said-plainly/implementation-handoff.md),
under the name the work was done through; this RFC's own handoff links there rather than copying it.

**Context, not a claim.** **E-133** — whose register status is final, recorded there as *two misdiagnoses,
not a solved problem* — is adjacent and **is not this**: a different signature and a different mechanism,
both measured below.

## What is true now, measured

Read from the run's own logs with `gh api --allow-escape-sequences` on 2026-12-07. (Without that flag the
endpoint emits zero bytes and exits 1, so a grep over it returns a clean no-hit indistinguishable from an
absent line — recorded in `releases/0.55.0.md`.)

1. **What the published row says.** `docs/src/releasing/v1-limitations.md:1834-1849`: the signature is
   **`Found 0 artifact(s)`**, the cause is unclaimed, and *"criterion 9 reads the release commit's CI, so a
   cut that hits this must **re-run the job** and record that it did."*
2. **The run.** `47737872383` — `ci`, event `push`, commit `3f968f5`, three attempts of the `pages` job:
   `146364216914` **failure**, `146387422351` **failure**, `146392827101` **success**.
3. **Attempt 1 is a different signature from the row's.** It printed `Found 6 artifact(s)`, resolved
   `"artifact_id": 16025318186`, printed `Created deployment for 3f968f52da02cb069e72f313e2d50ac9d5b5fa6f`
   at `03:15:11Z`, and then at `03:15:17Z`: `##[error]Deployment failed, try again later.` **The artifact
   was found and the deployment was created.** The failure is on the deployment, six seconds later — not
   the artifact lookup the row describes.
4. **Attempt 2 — the re-run the row prescribes — failed for a reason the row does not mention.**
   `Multiple artifacts named "github-pages" were unexpectedly found for this workflow run. Artifact count
   is 2.` Attempt 1's artifact `16025318186` was still retained and carries the same `run=47737872383` as
   attempt 2's `16027393536`. **A same-run job re-run of `pages` cannot succeed while the earlier
   attempt's artifact is retained**, and "Re-run all jobs" is another attempt of the same run, so it meets
   the same refusal.
5. **The retention window is longer than a working session.** Measured from the probe's own output: an
   artifact created `2026-12-06T15:03:37Z` was still `expired=false` at `2026-12-07T03:58:00Z` — **at
   least 12 h 54 m**.
6. **A re-dispatch does not deploy at all.** `.github/workflows/ci.yml:242` guards `ci-pages` with
   `github.event_name != 'workflow_dispatch'`. So dispatching `ci` makes the run green without deploying
   the documentation — green for the wrong reason.
7. **Attempt 3 succeeded once both retained artifacts were deleted** (`Found 43 artifact(s)`, no duplicate
   error, deployment completed). **So the only remedy that works at a cut is: delete the run's retained
   `github-pages` artifact(s), then re-run the `pages` job.**
8. **The evidence was printed and nothing could act on it.** `.github/scripts/pages-artifact-probe.sh` is
   read-only, `continue-on-error`, and `exit 0` whatever happens — deliberately (its own header, and
   `ci.yml:284-288`). At attempt 2 its **run-scoped** query, `GET /actions/runs/{run}/artifacts`, listed
   **one** `github-pages` artifact (`16027393536`); its **repository-wide** query,
   `GET /actions/artifacts?name=github-pages`, listed **both**, each with `run=47737872383`. So the
   run-scoped endpoint and `deploy-pages` disagree about what belongs to a run, and **the only query that
   can predict the refusal is the repository-wide one.**
9. **The architect caused the second failure by following the published remedy**, at this cut, and then
   deleted two artifacts where one had been authorised, because deleting one would have left a pair.
   `releases/0.55.0.md` records both.

## The decisions

**D5 — The row is corrected to name two signatures, one verified mechanism, and the remedy that works.**
It must say: `Found 0 artifact(s)` (E-133's, unexplained) **and** *artifact found, deployment created,
`Deployment failed, try again later.`*; that a **job re-run and a full-run re-run are both new attempts of
the same run** and cannot succeed while the prior attempt's artifact is retained (item 4), with the
retention measurement (item 5); that a **re-dispatch does not deploy** (item 6); and that the remedy is to
delete the run's retained `github-pages` artifacts first (item 7). **Fix forward: the current sentence is
replaced, not annotated** — it is an instruction a future cutter will follow.

**D6 — `ci-pages` refuses the condition by name, before `deploy-pages` can be confused.** A new, separately
named step queries `GET /actions/artifacts?name=github-pages` (item 8 — the run-scoped query cannot see
it), and fails the job when more than one unexpired artifact carries this run's id, naming the artifact ids
and the remedy. **The E-133 probe is not touched**: it stays read-only and non-failing, because its job is
to produce evidence about an unexplained failure and a gate's job is to refuse a known one. Two roles, two
steps.

**D7 — `permissions:` is not widened.** The refusal needs only `actions: read`, which `ci-pages` already
holds (`ci.yml:248`). *Deleting* the stale artifact automatically would need `actions: write` — rejected:
it buys convenience at a cut in exchange for a workflow that can destroy evidence, and the cutter deleting
it by hand is a deliberate act that gets recorded.

**D8 — The architect's own error is written where the next cutter reads it,** not only in the release
record: the row says the remedy was wrong, that following it produced the second failure, and on what date.

## What this does not do

* **It does not explain attempt 1.** `Deployment failed, try again later.` on a created deployment with a
  resolved artifact has no mechanism here, and this RFC claims none — E-133's exact lesson is that two
  offered explanations were each refuted by the next run. D6 refuses a *known* condition; the unexplained
  one keeps its probe.
* It does not change whether `ci-pages` runs on `workflow_dispatch`. That guard has a recorded reason
  (`ci.yml:234-242`) and criterion 9 depends on it.
* It does not file the erratum. See the `**Errata:**` line. *Amended 2026-12-22: the erratum **is**
  filed — **E-172**, at `OPEN`. This bullet was true when the text was accepted on 2026-12-08 and is
  corrected rather than deleted; the reservation that kept it unfiled for fifteen days was the
  architect's own invention and is retracted in E-172's own entry.*

## Acceptance criteria

5. The corrected row states both signatures, the verified mechanism, the measured retention figure, that a
   re-dispatch does not deploy, and the working remedy — and the old sentence is gone, by `grep`.
6. D6's step is demonstrated **red** against the real condition: a scratch branch where two
   `github-pages` artifacts carry one run id, or the recorded attempt-2 inputs replayed, with the refusal
   text quoted. A step that has never refused anything is not evidence that it would.
7. D6's step is demonstrated **green** on an ordinary push run, so it is not a step that fails always.
8. `ci-census` stays green — `ci.yml`'s job count is unchanged by D6 (a step, not a job).

## Criteria 6 and 7, as shown — 2026-12-26

**7, green on an ordinary push run.** Run `51868757731` (`push`, `d0a2a43`), job `160361371462`: *"ok: 1 unexpired
github-pages artifact(s) for run 51868757731; listing complete (2 of 2). Not a duplicate."* The deploy that followed
reported success.

**6, red, by the replay the criterion admits.** `.github/scripts/pages-duplicate-refusal.sh`, with a stand-in `gh`
that prints a stored reply:

| Reply | Run id | Exit |
|---|---|---|
| `two-unexpired.json`: the two artifact ids of the 0.55.0 cut's attempt 2 (its sizes are filler) | `47737872383` | **1** |
| the live API reply of 2026-12-26, both artifacts' run id set to one run | `51868757731` | **1** |
| control: that live reply, unmodified | `51868757731` | 0 |

The refusal: *"This run (47737872383) has 2 unexpired artifacts named github-pages (ids 16027393536,16025318186);
deploy-pages refuses a run with more than one. Delete them, then re-run THIS job."*

**What this does not show.** The step has not refused inside a real GitHub run. The live green exercised the API call
and the token; the replays exercised the decision; no single run has exercised both on a duplicate.
