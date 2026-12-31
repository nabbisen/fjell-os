#!/usr/bin/env bash
# E-172 / RFC-0.56-003 D6: REFUSE, by name, the one condition measured to make `deploy-pages` fail on a re-run -- and say what to do.
#
# The condition: more than one UNEXPIRED artifact named `github-pages` carrying THIS run's id. A job re-run and a "Re-run all jobs" are
# both new attempts of the same run, so each inherits the prior attempt's retained artifact and `deploy-pages` refuses with
# "Multiple artifacts named "github-pages" were unexpectedly found for this workflow run". Measured at the 0.55.0 cut (run 47737872383):
# the run-scoped endpoint listed ONE of the two artifacts; only the repository-wide query listed both, so that is the query used here.
#
# This is a REFUSAL, where `pages-artifact-probe.sh` is EVIDENCE: two roles, two steps. The probe stays read-only and never fails the job;
# this script fails the job, and only on a positive observation of the condition above.
#
#   exit 1  a duplicate was OBSERVED (two or more unexpired `github-pages` artifacts of this run in the listing read) -- even if part of the
#           listing could not be read or is not complete: a positive observation is never invalidated by what the rest of the listing failed to say
#   exit 0  everything else -- including every case in which the question could not be answered. It FAILS OPEN, loudly: an unreachable API,
#           an unreadable reply, a missing tool or id, or a listing that cannot be shown complete is not the condition, and refusing on it
#           would turn a GitHub outage into a deadlock (attempt 1 has already uploaded; the "re-run" the refusal would send the cutter to
#           uploads a second artifact and is then refused correctly, with the manual deletion as its only exit). The residue is accepted
#           and named: a duplicate that exists while the API is unreachable is not caught here, and stays the probe's territory.
#
# PAGINATION: one request, `per_page=100`, newest first, repository-wide. The reply's `total_count` is compared with the number of artifacts
# it carries; where they differ the listing is NOT complete, and then
#   * a duplicate seen in the part read is still a duplicate (a positive observation does not need the rest of the list), and refuses;
#   * none seen cannot mean none exist, so it says so in a loud line and does not refuse.
# The probe's own `per_page=5` is not inherited, and is not changed (it is not this step's).
#
# NO MECHANISM IS CLAIMED for the other signature measured at that cut (`Deployment failed, try again later.` on a created deployment
# with a resolved artifact): D6 refuses a KNOWN condition, and E-133's lesson is that the offered explanations were each refuted.
#
# The API call is `gh api ...`, so a test puts a `gh` of its own first on PATH and the decision below is exercised on checked-in fixtures
# (.github/scripts/fixtures/pages-duplicate-refusal/); the call itself is exercised only in CI.
#
# Reads: GITHUB_RUN_ID GITHUB_REPOSITORY (set by Actions) and GH_TOKEN (`permissions: actions: read` suffices; nothing here writes or deletes).
set +e

cannot_answer() {
  echo "::warning::pages duplicate-artifact check could NOT answer ($1); it is NOT refusing, and does NOT mean there is no duplicate. deploy-pages will do what it would have done without this step. A duplicate that exists now is not caught by this step -- see the artifact listing the probe steps print."
  exit 0
}

run="${GITHUB_RUN_ID:-}"
repo="${GITHUB_REPOSITORY:-}"
[ -n "$run" ] && [ -n "$repo" ] || cannot_answer "GITHUB_RUN_ID or GITHUB_REPOSITORY is not set"
command -v jq >/dev/null 2>&1 || cannot_answer "jq is not available"

echo "== pages duplicate-artifact check (E-172) run=$run"
# stderr is kept APART from the reply: a notice `gh` prints there (an upgrade hint, a deprecation) must not turn a valid listing into
# something that cannot be read -- that would hide a real duplicate behind a warning.
errf="$(mktemp 2>/dev/null)" || errf=/dev/null
reply="$(timeout 60 gh api "repos/${repo}/actions/artifacts?name=github-pages&per_page=100" 2>"$errf")"
rc=$?
if [ "$rc" -ne 0 ]; then
  why="$(head -c 300 "$errf" 2>/dev/null | tr '\n' ' ')"
  [ "$errf" = /dev/null ] || rm -f "$errf"
  cannot_answer "gh api exited $rc: ${why:-no message}"
fi
[ "$errf" = /dev/null ] || rm -f "$errf"

# THE SHAPE IS ASSERTED BEFORE IT IS TRUSTED, in two tiers, because the two failures differ in what they can still prove.
#
# FATAL, and decided before anything else: `total_count` is a number and `artifacts` is an array. Without them there is no listing to decide on.
#
# PER-ARTIFACT (name, expired, and the chain `.workflow_run.id`): a reply from which GitHub had dropped or renamed one of these selected nothing,
# counted zero and printed "Not a duplicate" -- green and blind, a reassurance supplied by the step's own blindness. So an unreadable artifact must
# stop the step from CLAIMING there is no duplicate. But it must not stop it from REFUSING one it can see: two artifacts that positively satisfy every
# field ARE two artifacts, whatever a third entry is missing. An unreadable artifact is a locally incomplete listing, and the rule for an incomplete one
# applies (round 1): it can prove existence and cannot prove absence. So these checks only RECORD a reason, and the decision below takes it AFTER the
# count -- the same place, and the same asymmetry, as `total_count` greater than the artifacts listed.
#   `has("workflow_run")` and `null` are deliberate: GitHub returns `workflow_run: null` for an artifact whose run was deleted, an honest reply that is
#   simply not this run's (fixture workflow-run-null.json). `workflow_run` is read as `.workflow_run.id`, so it is walked link by link -- present, then
#   null-or-object, then (if an object) carrying an id -- and says which link is missing; `{}` is not `null`.
printf '%s' "$reply" | jq -e '(.total_count | type == "number") and (.artifacts | type == "array")' >/dev/null 2>&1 \
  || cannot_answer "the reply is not shaped as this decision needs: no numeric total_count and artifacts array -- not the artifact listing"
unreadable=""
soft_shape() { [ -n "$unreadable" ] || printf '%s' "$reply" | jq -e "$1" >/dev/null 2>&1 || { [ -n "$unreadable" ] || unreadable="$2"; }; }
soft_shape 'all(.artifacts[]; type == "object")' 'an artifact is not an object'
soft_shape 'all(.artifacts[]; .name | type == "string")' 'an artifact has no string name'
soft_shape 'all(.artifacts[]; has("expired") and (.expired | type == "boolean"))' 'an artifact has no boolean expired'
soft_shape 'all(.artifacts[]; has("workflow_run"))' 'an artifact has no workflow_run key (null is fine; absent is not)'
soft_shape 'all(.artifacts[]; .workflow_run == null or (.workflow_run | type == "object"))' 'an artifact has a workflow_run that is neither null nor an object'
soft_shape 'all(.artifacts[]; .workflow_run == null or .workflow_run.id != null)' 'an artifact has a workflow_run object with no id (null is fine; an object without id is not)'
total="$(printf '%s' "$reply" | jq -er '.total_count')" || cannot_answer "total_count could not be read"
listed="$(printf '%s' "$reply" | jq -er '.artifacts | length')" || cannot_answer "the artifacts array could not be read"

# Unexpired (`expired` is exactly false), named github-pages, belonging to THIS run (any attempt: the run id is the same across attempts).
# THE COUNT IS READ FROM THE DATA, never from the display: `mine` below is text built out of fields this script does not type-check (`id`, `created_at`,
# `size_in_bytes`, `workflow_run.id`), and counting its lines made the decision read its own rendering -- one artifact whose `created_at` held a newline
# was reported as two. `mine` is the human-readable LISTING only -- nothing decides from it, and the ids a cutter is told to delete are not taken from it.
sel='.name == "github-pages" and .expired == false and ((((.workflow_run | objects | .id) // "none")) | tostring) == $run'
count="$(printf '%s' "$reply" | jq -r --arg run "$run" "[.artifacts[] | objects | select($sel)] | length" 2>/dev/null)"
[ $? -eq 0 ] && [ -n "$count" ] || cannot_answer "the artifacts of this run could not be counted"
mine="$(printf '%s' "$reply" | jq -r --arg run "$run" ".artifacts[] | objects | select($sel)
  | \"  id=\\(.id) created=\\(.created_at) size=\\(.size_in_bytes) expired=\\(.expired) run=\\(.workflow_run.id)\"" 2>/dev/null)"
[ $? -eq 0 ] || cannot_answer "the artifact listing could not be read"
complete=yes
[ "$total" -gt "$listed" ] 2>/dev/null && complete=no

if [ "$count" -ge 2 ]; then
  # The ids are the argument list of a DELETE ("once per id above"), so they come from the DATA through the same selection as the count -- never from
  # the rendering in `mine`, where a newline inside a field could name an artifact that does not exist.
  ids="$(printf '%s' "$reply" | jq -r --arg run "$run" "[.artifacts[] | objects | select($sel) | .id] | join(\",\")" 2>/dev/null)"
  [ -n "$ids" ] || ids="(could not be read from the listing; see the artifacts below)"
  echo "::error::This run (${run}) has ${count} unexpired artifacts named github-pages (ids ${ids}); deploy-pages refuses a run with more than one. Delete them, then re-run THIS job. Re-running without deleting them fails the same way, and dispatching the workflow again deploys nothing (ci-pages is skipped on workflow_dispatch)."
  echo "Artifacts of this run, newest listing first:"
  echo "$mine"
  [ "$complete" = no ] && echo "(the listing read is not complete -- total_count=${total}, listed=${listed} -- so there may be more than these)"
  [ -z "$unreadable" ] || echo "(part of the listing could not be read -- ${unreadable} -- so there may be more than these; it does not change what is seen above)"
  echo
  echo "Why: a job re-run and a 'Re-run all jobs' are both new attempts of the SAME run, and the earlier attempt's artifact is still retained (observed unexpired for at least 12 h 54 m)."
  echo "To remove them: Actions -> run ${run} -> Artifacts, or, once per id above:"
  echo "  gh api -X DELETE repos/${repo}/actions/artifacts/<id>"
  echo "Deleting is a deliberate act this workflow cannot do for you (it holds actions: read only, by design); record that you did it and which ids."
  echo "Register entry: E-172 (rfcs/ERRATA.md); what to do: docs/src/releasing/v0-release-cycle.md, 'The documentation was not published'."
  exit 1
fi

[ -z "$unreadable" ] || cannot_answer "the reply is not shaped as this decision needs: ${unreadable}"

if [ "$complete" = no ]; then
  echo "::warning::pages duplicate-artifact check: the listing is NOT complete (total_count=${total}, listed=${listed}); this run's artifacts seen: ${count}. It cannot show that there is no duplicate, so it says so and does not refuse."
  exit 0
fi
echo "ok: ${count} unexpired github-pages artifact(s) for run ${run}; listing complete (${listed} of ${total}). Not a duplicate."
exit 0
