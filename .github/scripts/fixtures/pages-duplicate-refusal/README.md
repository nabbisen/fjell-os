Fixtures for `.github/scripts/pages-duplicate-refusal.sh` (E-172, RFC-0.56-003 D6). Each is shaped like the reply of
`GET /repos/{owner}/{repo}/actions/artifacts?name=github-pages&per_page=100`; the run under test is `47737872383`, the artifact
ids are the two measured at the 0.55.0 cut. `crates/fjell-tools/tests/pages_duplicate_refusal.rs` runs the script against each
with a stand-in `gh`, and states which exit status each must give.

| fixture | the condition | exit |
|---|---|---|
| `two-unexpired.json` | two unexpired of this run | 1 (refuses) |
| `one-artifact.json` | one | 0 |
| `earlier-expired.json` | two, the earlier `expired: true` | 0 |
| `two-of-other-runs.json` | two unexpired, but not both this run's | 0 |
| `two-differently-named.json` | two unexpired of this run, one not named `github-pages` | 0 |
| `incomplete-no-duplicate.json` | `total_count` 120, two listed, no duplicate seen | 0, loud |
| `incomplete-with-duplicate.json` | `total_count` 120, the part read holds the duplicate | 1 |
| `not-the-listing.json` | a reply that is not the listing (a 401 body) | 0, loud |
| `shape-expired-absent.json` | two of this run, but no `expired` key on any artifact | 0, loud: not shaped as the decision needs |
| `shape-name-absent.json` | the same, no `name` key | 0, loud |
| `shape-workflow-run-absent.json` | the same, no `workflow_run` key | 0, loud |
| `shape-total-count-not-a-number.json` | one artifact, `total_count` is a string (the old script called this listing "complete") | 0, loud |
| `shape-workflow-run-no-id.json` | the two of this run carry `workflow_run: {"head_branch": "main"}` -- an object with no `id`, which the decision reads | 0, loud |
| `duplicate-with-unreadable-third.json` | the real duplicate, fully readable, plus an UNRELATED third artifact with `workflow_run: {"head_branch": "main"}` | **1** (refuses), with the note that part of the listing could not be read |
| `no-duplicate-with-unreadable-third.json` | one artifact of this run plus an unreadable one -- it might have been the second match | 0, loud: cannot answer (the absence cannot be shown) |
| `one-artifact-newline-in-created-at.json` | ONE artifact of this run whose `created_at` holds a newline and a plausible second display line (the count must come from the data, not the rendering) | 0, `ok: 1` |
| `duplicate-newline-in-created-at.json` | the real duplicate, one of the two with a newline in `created_at` shaped like a listing line naming a THIRD id (`16025318999`) | **1**, and the ids named are exactly the two in the listing |
| `workflow-run-null.json` | one of this run, one with `workflow_run: null` (what GitHub returns for an artifact whose run was deleted) | 0, **`ok:`** -- the guard must NOT trip on an honest reply |
