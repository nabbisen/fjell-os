# RFC-0.56-003: The small items said plainly — an unread requirement, and a published remedy that cannot work

**Status:** Accepted — accepted 2026-12-08
**Milestone:** 0.56
**Ships in:** 0.56
**Written:** 2026-12-07, in the 0.55 line, at `3f968f5`
**Author:** continuing RFC-0.55-002's shape — the architect
**Errata:** **Item B's defect is now filed as E-172** (2026-12-22, at `OPEN`), and Item B is its remedy.
`ACCEPTED` remains the owner's alone and would remove the tag-blocking pressure deliberately. *Amended
2026-12-22: this field read "Item B's defect is not filed. Whether it is, and at what status, is the
owner's." The conflict of interest it names is real — the architect caused the second occurrence by
following the published remedy — but it covers the **status word**, which `OPEN` leaves untouched, not
whether an entry exists. Extending it to filing was the architect's own invention and cost fifteen days of
a live wrong instruction with nothing in the register pointing at it; see E-172's own entry.*

**Context, not a claim.** **E-133** — whose register status is final, recorded there as *two misdiagnoses,
not a solved problem* — is adjacent and **is not this**: a different signature and a different mechanism,
both measured below.

Two items. Each is one rule, read by an instrument or written where the next cutter will read it, rather
than remembered by a person. Both were found by the `0.55.0` cut.

## Item A — a release record is held to the evidence its own handoff requires

### What is true now, measured

1. **The requirement is nine releases old.** §4 item 9 of `docs/src/releasing/release-handoff.md:419-420`
   — *"The **clean-clone check** result (§1 step 16), and the post-record re-run of criterion 6 (§1 step
   12)"* — entered the document at `44b8af8`, **2026-09-16** (RFC-0.32-003), found by
   `git log -S "clean-clone check"`.
2. **Nine records since carry no trace of it.** Measured with
   `/usr/bin/grep -a -c -i "clean clone\|clean-clone"` over every record, then re-run with a five-wording
   control (`fresh clone`, `git clone`, `step 16`): **`0.42.0`, `0.43.0`, `0.44.0`, `0.49.0`, `0.50.0`,
   `0.51.0`, `0.52.0`, `0.53.0`, `0.54.0` score 0 on both probes** — six of them consecutively,
   `0.49.0`–`0.54.0`. Positive controls: every record `0.33.0`–`0.41.0` scores at least 1, `0.45.0` scores
   6, `0.55.0` scores 9. **The four most recent of the nine were the architect's own cuts.**
3. **Nothing in the tree mentions the clean clone.** `/usr/bin/grep -rn -i "clean clone\|clean-clone\|step
   16"` over all of `tools/fjell-consistency-check/src/` and `crates/fjell-tools/src/release_rehearsal.rs`
   returns **no lines**. The requirement has no instrument of any kind.
4. **Three of §4's thirteen items do have one, and the project built them for this exact reason.**
   `release-records` prints five parts (run at this tip): record structure, **criterion 9** (item 10's two
   run ids — 0.50 small item C, built because `0.49.0` named one run), **exit criteria** (item 2's table —
   0.51 small item B, built because `0.49.0` and `0.50.0` carried prose instead of a table), closes-claims,
   and **cut review** (item 13 — RFC-0.55-005). Items 1, 3–9, 11 and 12 are read by nothing.
5. **So the pattern is established and item 9 is the gap it has not reached.** Both existing parts were
   built after a record omitted something, both use a **derived floor** with **named exemptions that go
   stale**, and both state in the PASS line what they do not cover.

### Why this matters under the design bar

A clean clone is the only check in the cycle that asks *does this release work for someone who is not us*.
It is also the one a cutter is most likely to skip, because it costs minutes and always passes — until the
cut where it does not. Nine omissions out of fourteen is not a discipline problem to be solved by
remembering harder; the long-run clause says to build the instrument.

### The decisions

**D1 — A fourth part of `release-records`: each record at or above a floor carries a nameable anchor for
every one of §4's enumerated items.** Presence of an anchor, not a judgement of content — the shape
`exit_criteria` already uses for an evidence cell.

**D2 — The item list is read from `release-handoff.md` §4, not typed into the checker.** The numbered items
of that section are the population, so adding a fourteenth item makes every record at or above the floor
red until it carries one. A count typed into a checker is the **E-125** shape, and a test holds the parse
to the current document.

**D3 — The floor is written, not derived, and it is `0.56.0`.** A floor derived as *"the first record to
carry every anchor"* is undefined until one does, and therefore satisfied by none ever doing — RFC-0.55-005
D-R4's recorded reason, and `v0-release-cycle.md`'s *"a wholly skipped move"* failure mode. Released
records `0.21.3`–`0.55.0` are **not** back-filled and not rewritten.

**D4 — An omission is an exemption with a reason, and it goes stale.** The `criterion9` shape exactly: a
record below the floor is not asked; at or above it, a record missing an anchor is red unless named with a
reason, and the exemption is red once it is no longer true.

### What this does not do

* It does not verify a clean clone was run, or that what the record says about it is true. **It cannot**,
  and the PASS line must say so — a record can satisfy D1 by writing the words. What it removes is the
  *silent* omission, which is what nine records did.
* It does not judge whether §4's items are the right thirteen.

### Acceptance criteria

1. `release-records` prints a fourth part naming the item count it read **from the handoff**, the floor,
   and what it does not cover.
2. A constructed record missing item 9's anchor is **red**, with the failure text quoted.
3. Adding a fourteenth item to §4 in a scratch tree turns the check red for `0.56.0` — the control that
   D2's population is derived, run and recorded.
4. `0.55.0.md` and every earlier record are unchanged, and `consistency-check --all` is green.

## Item B — the published Pages remedy cannot work, and a job re-run is not a re-dispatch

### What is true now, measured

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

### The decisions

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

### What this does not do

* **It does not explain attempt 1.** `Deployment failed, try again later.` on a created deployment with a
  resolved artifact has no mechanism here, and this RFC claims none — E-133's exact lesson is that two
  offered explanations were each refuted by the next run. D6 refuses a *known* condition; the unexplained
  one keeps its probe.
* It does not change whether `ci-pages` runs on `workflow_dispatch`. That guard has a recorded reason
  (`ci.yml:234-242`) and criterion 9 depends on it.
* It does not file the erratum. See the `**Errata:**` line.

### Acceptance criteria

5. The corrected row states both signatures, the verified mechanism, the measured retention figure, that a
   re-dispatch does not deploy, and the working remedy — and the old sentence is gone, by `grep`.
6. D6's step is demonstrated **red** against the real condition: a scratch branch where two
   `github-pages` artifacts carry one run id, or the recorded attempt-2 inputs replayed, with the refusal
   text quoted. A step that has never refused anything is not evidence that it would.
7. D6's step is demonstrated **green** on an ordinary push run, so it is not a step that fails always.
8. `ci-census` stays green — `ci.yml`'s job count is unchanged by D6 (a step, not a job).
