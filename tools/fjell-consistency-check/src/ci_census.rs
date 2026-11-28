//! 0.51 small item A (E-139's census): **every job in `ci.yml` is classified, and the classification is the procedure's own table.**
//!
//! `fmt` was the CI job that bit at 0.50: red since the milestone's first line, every local gate and tier green, found by CI after the tag was
//! pushed. It was not the only job with no local counterpart. The census is a table in `docs/src/releasing/v0-release-cycle.md` (*"CI jobs --
//! where each is read"*), so the people who cut a release read the boundary where they read the procedure; **this check keeps that table equal
//! to `.github/workflows/ci.yml`**, so a job added tomorrow cannot arrive unclassified and become a discovery at the next cut.
//!
//! Each job is one of (a closed vocabulary):
//!
//! * `gate` -- a `release-rehearsal` gate runs the same thing locally (`Gate N`);
//! * `tier` -- a `test-all` tier runs it (`01-host-lib`, `smoke tiers`, `negative tiers`, ...);
//! * `by hand, local` -- a person runs it locally under an exit criterion (no gate or tier does);
//! * `can be local` -- **no local run today and one could be**: an open item, listed, never a pass;
//! * `criterion 9` -- **cannot run locally** (it needs the network, a nightly toolchain, minutes of budget, or it publishes), so it is read
//!   from the CI run at exit criterion 9. A stated boundary and not a discovery.
//!
//! **A `gate` or `tier` claim is verified, not trusted**: the counterpart named in backticks must be a `Gate N` the runner defines, a tier id
//! `test_all.rs` defines, or one of two recognised group names; a counterpart this check does not recognise is a **failure**, so the vocabulary
//! is extended by deliberate edit and not by typing something plausible. **Not checked:** that the local command is *equivalent* to the CI
//! job's (that is a judgement, and the table says which commands), or that a `can be local` job could in fact be.

use std::collections::BTreeSet;

pub const ANCHOR: &str = "### CI jobs";
pub const CLASSES: [&str; 5] = [
    "gate",
    "tier",
    "by hand, local",
    "can be local",
    "criterion 9",
];

#[derive(Debug)]
pub struct Report {
    pub jobs: usize,
    pub gate: usize,
    pub tier: usize,
    pub by_hand: usize,
    pub can_be_local: Vec<String>,
    pub criterion_9: usize,
    pub counterparts_verified: usize,
}

/// The job ids under `jobs:` in a workflow: two-space-indented `ci-...:` keys.
pub fn jobs_of_workflow(yml: &str) -> Vec<String> {
    let mut in_jobs = false;
    let mut out = Vec::new();
    for line in yml.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if in_jobs {
            if !line.is_empty() && !line.starts_with(' ') && !line.starts_with('#') {
                break; // a new top-level key
            }
            if let Some(rest) = line.strip_prefix("  ")
                && !rest.starts_with(' ')
                && !rest.starts_with('#')
                && let Some(id) = rest.strip_suffix(':')
                && !id.is_empty()
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            {
                out.push(id.to_string());
            }
        }
    }
    out
}

fn cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

/// `(job, class, counterpart cell)` for each row of the census table in the cycle document; `None` when the heading or table is absent.
pub fn rows_of_doc(cycle: &str) -> Option<Vec<(String, String, String)>> {
    let mut in_section = false;
    let mut in_table = false;
    let mut found = false;
    let mut out = Vec::new();
    for line in cycle.lines() {
        if line.starts_with(ANCHOR) {
            in_section = true;
            found = true;
            continue;
        }
        if in_section && line.starts_with('#') {
            break;
        }
        if !in_section {
            continue;
        }
        let t = line.trim_start();
        if !t.starts_with('|') {
            if in_table {
                break;
            }
            continue;
        }
        let c = cells(t);
        if !in_table {
            if c.first().map(String::as_str) == Some("Job") {
                in_table = true;
            }
            continue;
        }
        if c.len() >= 3 && !c[0].starts_with('-') && !c[0].starts_with(':') {
            out.push((
                c[0].trim_matches('`').to_string(),
                c[1].trim_matches('*').to_string(),
                c[2].clone(),
            ));
        }
    }
    found.then_some(out)
}

/// A backticked span that **claims to be a counterpart**: a `Gate N`, a tier id (`01-host-lib`), or one of the two group names. Anything else
/// in backticks is explanation (a command line, a flag) and is not a claim -- but a `gate`/`tier` row must carry at least one claim.
fn is_claim(token: &str) -> bool {
    let gate = token
        .strip_prefix("Gate ")
        .is_some_and(|n| !n.trim().is_empty() && n.trim().chars().all(|c| c.is_ascii_digit()));
    let tier_id = token.len() > 3
        && token.as_bytes()[..2].iter().all(u8::is_ascii_digit)
        && token.contains('-');
    gate || tier_id || matches!(token, "smoke tiers" | "negative tiers")
}

/// What must appear in which source for a claim, as alternatives (any one suffices): the runner defines a gate either through `run_gate("N", ..)`
/// or, for the gates it prints inline (10, 11, 12), as the text `Gate N `.
fn needles<'a>(token: &str, test_all: &'a str, rehearsal: &'a str) -> (&'a str, Vec<String>) {
    if let Some(n) = token.strip_prefix("Gate ") {
        let n = n.trim();
        return (
            rehearsal,
            vec![format!("run_gate(\"{n}\""), format!("Gate {n} ")],
        );
    }
    match token {
        "smoke tiers" => (test_all, vec!["const SMOKE_PROFILES".into()]),
        "negative tiers" => (test_all, vec!["discover_negative_categories".into()]),
        t => (test_all, vec![format!("\"{t}\"")]),
    }
}

fn backticked(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(a) = rest.find('`') {
        let after = &rest[a + 1..];
        let Some(b) = after.find('`') else { break };
        out.push(after[..b].to_string());
        rest = &after[b + 1..];
    }
    out
}

/// `workflow`: `ci.yml`; `cycle`: the cycle document; `test_all` / `rehearsal`: the two runners' sources.
pub fn evaluate(
    workflow: &str,
    cycle: &str,
    test_all: &str,
    rehearsal: &str,
) -> Result<Report, Vec<String>> {
    let jobs = jobs_of_workflow(workflow);
    if jobs.is_empty() {
        return Err(vec![".github/workflows/ci.yml: no jobs found under `jobs:`: a check over nothing is not a pass".into()]);
    }
    let Some(rows) = rows_of_doc(cycle) else {
        return Err(vec![format!(
            "docs/src/releasing/v0-release-cycle.md: the `{ANCHOR}` section was not found: a renamed or removed census is a failure, not a pass over nothing"
        )]);
    };
    if rows.is_empty() {
        return Err(vec![format!(
            "docs/src/releasing/v0-release-cycle.md: the `{ANCHOR}` table has no rows (a `| Job | Class | ... |` header and one row per job)"
        )]);
    }
    let mut problems = Vec::new();
    let in_ci: BTreeSet<&str> = jobs.iter().map(String::as_str).collect();
    let mut seen = BTreeSet::new();
    let (mut gate, mut tier, mut by_hand, mut crit9, mut verified) = (0, 0, 0, 0, 0);
    let mut can_be_local = Vec::new();
    for (job, class, counterpart) in &rows {
        if !seen.insert(job.as_str()) {
            problems.push(format!("the census names `{job}` twice"));
        }
        if !in_ci.contains(job.as_str()) {
            problems.push(format!(
                "the census names `{job}`, and ci.yml has no such job (a ghost row)"
            ));
        }
        match class.as_str() {
            "gate" | "tier" => {
                if class == "gate" {
                    gate += 1
                } else {
                    tier += 1
                }
                let claims: Vec<String> = backticked(counterpart)
                    .into_iter()
                    .filter(|t| is_claim(t))
                    .collect();
                if claims.is_empty() {
                    problems.push(format!(
                        "`{job}` is classed `{class}` and names no counterpart this check recognises (a `Gate N`, a tier id such as `01-host-lib`, `smoke tiers` or `negative tiers`, in backticks); a claim it cannot verify is a failure, and the vocabulary is extended by a deliberate edit"
                    ));
                }
                for t in &claims {
                    let (src, alts) = needles(t, test_all, rehearsal);
                    if alts.iter().any(|n| src.contains(n.as_str())) {
                        verified += 1;
                    } else {
                        problems.push(format!(
                            "`{job}` is classed `{class}` by `{t}`, and the runner's source has none of {}: the counterpart does not exist",
                            alts.iter().map(|a| format!("`{a}`")).collect::<Vec<_>>().join(" / ")
                        ));
                    }
                }
            }
            "by hand, local" => by_hand += 1,
            "can be local" => can_be_local.push(job.clone()),
            "criterion 9" => crit9 += 1,
            other => problems.push(format!(
                "`{job}` has class `{other}`, which is not one of {}",
                CLASSES.join(" | ")
            )),
        }
        if counterpart.trim().is_empty() {
            problems.push(format!(
                "`{job}` has an empty explanation: say which local command, or why none"
            ));
        }
    }
    for j in &jobs {
        if !seen.contains(j.as_str()) {
            problems.push(format!(
                "ci.yml has the job `{j}` and the census does not classify it: say whether it has a local counterpart, can be one, or is read at criterion 9 -- a job the procedure does not know about is how criterion 3 went unrun"
            ));
        }
    }
    if problems.is_empty() {
        Ok(Report {
            jobs: jobs.len(),
            gate,
            tier,
            by_hand,
            can_be_local,
            criterion_9: crit9,
            counterparts_verified: verified,
        })
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YML: &str = "name: CI\non:\n  push:\n\njobs:\n  ci-format:\n    name: fmt\n    runs-on: x\n  ci-test-lib:\n    steps:\n      - run: y\n  # a comment\n  ci-fuzz-run:\n    if: x\n\nenv:\n  other:\n    ci-not-a-job:\n";
    const TEST_ALL: &str = "pub const FIXED_TIER_IDS: [&str; 1] = [\"01-host-lib\"];\nconst SMOKE_PROFILES: &[&str] = &[\"m8\"];\nfn x() { discover_negative_categories(); }\n";
    const REHEARSAL: &str = "gates.push(run_gate(\"13\", \"Formatting\", || {}));\nprintln!(\"  [{}] Gate 10 Verus release-required proofs\", m);\n";
    fn doc(rows: &str) -> String {
        format!(
            "## Exit\n\ntext\n\n### CI jobs — where each is read\n\nprose\n\n| Job | Class | Local counterpart, or why none |\n|---|---|---|\n{rows}\n### Next\n\n| `ci-other` | gate | `Gate 1` |\n"
        )
    }
    const OK_ROWS: &str = "| `ci-format` | gate | `Gate 13` |\n| `ci-test-lib` | tier | `01-host-lib` |\n| `ci-fuzz-run` | criterion 9 | needs a nightly and minutes |\n";

    #[test]
    fn jobs_are_the_two_space_keys_under_jobs_and_nothing_else() {
        assert_eq!(
            jobs_of_workflow(YML),
            ["ci-format", "ci-test-lib", "ci-fuzz-run"]
        );
        assert!(jobs_of_workflow("name: x\n").is_empty());
    }

    #[test]
    fn a_census_that_classifies_every_job_passes_and_verifies_its_counterparts() {
        let r = evaluate(YML, &doc(OK_ROWS), TEST_ALL, REHEARSAL).unwrap();
        assert_eq!(
            (
                r.jobs,
                r.gate,
                r.tier,
                r.criterion_9,
                r.counterparts_verified
            ),
            (3, 1, 1, 1, 2)
        );
    }

    /// The failure this exists for: a job added to ci.yml and not classified.
    #[test]
    fn a_job_ci_has_and_the_census_does_not_fails() {
        let rows = OK_ROWS.replace(
            "| `ci-fuzz-run` | criterion 9 | needs a nightly and minutes |\n",
            "",
        );
        let err = evaluate(YML, &doc(&rows), TEST_ALL, REHEARSAL).unwrap_err();
        assert!(
            err.iter()
                .any(|e| e.contains("`ci-fuzz-run`") && e.contains("does not classify it")),
            "{err:?}"
        );
    }

    #[test]
    fn a_ghost_row_a_duplicate_and_an_unknown_class_fail() {
        let rows = format!(
            "{OK_ROWS}| `ci-ghost` | tier | `01-host-lib` |\n| `ci-format` | gate | `Gate 13` |\n| `ci-x` | maybe | y |\n"
        );
        let err = evaluate(YML, &doc(&rows), TEST_ALL, REHEARSAL).unwrap_err();
        assert!(
            err.iter()
                .any(|e| e.contains("`ci-ghost`") && e.contains("ghost row"))
        );
        assert!(err.iter().any(|e| e.contains("`ci-format` twice")));
        assert!(err.iter().any(|e| e.contains("class `maybe`")));
    }

    /// A counterpart is verified, not trusted: a gate the runner does not define, a tier it does not have, and a token this check
    /// does not recognise are each a failure.
    #[test]
    fn a_counterpart_that_does_not_exist_or_is_not_recognised_fails() {
        for (rows, want) in [
            ("| `ci-format` | gate | `Gate 99` |\n", "does not exist"),
            (
                "| `ci-format` | tier | `07-nonexistent` |\n",
                "does not exist",
            ),
            (
                "| `ci-format` | tier | `the big tier` |\n",
                "names no counterpart this check recognises",
            ),
            (
                "| `ci-format` | gate | no backticks here |\n",
                "names no counterpart",
            ),
        ] {
            let r = format!(
                "{rows}| `ci-test-lib` | by hand, local | criterion 2 |\n| `ci-fuzz-run` | criterion 9 | x |\n"
            );
            let err = evaluate(YML, &doc(&r), TEST_ALL, REHEARSAL).unwrap_err();
            assert!(err.iter().any(|e| e.contains(want)), "{rows}: {err:?}");
        }
    }

    /// A command in backticks beside the counterpart is explanation, not a claim; and a gate the runner prints inline (10, 11, 12) counts.
    #[test]
    fn explanatory_spans_are_not_claims_and_an_inline_gate_is_recognised() {
        let rows = "| `ci-format` | gate | `Gate 13` (`cargo fmt --all --check`; `--flag`) |\n| `ci-test-lib` | gate | `Gate 10` |\n| `ci-fuzz-run` | criterion 9 | x |\n";
        let r = evaluate(YML, &doc(rows), TEST_ALL, REHEARSAL).unwrap();
        assert_eq!(r.counterparts_verified, 2);
    }

    #[test]
    fn can_be_local_is_reported_and_never_a_silent_pass() {
        let rows = OK_ROWS.replace(
            "| `ci-test-lib` | tier | `01-host-lib` |",
            "| `ci-test-lib` | can be local | a hand-written list that must be derived |",
        );
        let r = evaluate(YML, &doc(&rows), TEST_ALL, REHEARSAL).unwrap();
        assert_eq!(r.can_be_local, ["ci-test-lib"]);
    }

    #[test]
    fn a_missing_section_or_workflow_is_a_failure_not_a_pass() {
        assert!(
            evaluate(YML, "## nothing\n", TEST_ALL, REHEARSAL).unwrap_err()[0]
                .contains("was not found")
        );
        assert!(evaluate("name: x\n", &doc(OK_ROWS), TEST_ALL, REHEARSAL).is_err());
        assert!(
            evaluate(YML, "### CI jobs\n\nno table\n", TEST_ALL, REHEARSAL).unwrap_err()[0]
                .contains("no rows")
        );
    }

    #[test]
    fn rows_after_the_next_heading_are_not_the_census() {
        let rows = rows_of_doc(&doc(OK_ROWS)).unwrap();
        assert!(!rows.iter().any(|(j, _, _)| j == "ci-other"), "{rows:?}");
    }
}
