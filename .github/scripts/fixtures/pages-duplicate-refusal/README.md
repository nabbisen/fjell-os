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
