//! RFC-0.48-003 D5: the `release-records` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::release_records::evaluate`, in the library, where its tests are.

use fjell_consistency_check::closes_claims;
use fjell_consistency_check::criterion9::{self, Exemption};
use fjell_consistency_check::cut_review;
use fjell_consistency_check::exit_criteria::{self, Exemption as TableExemption};
use fjell_consistency_check::release_records::{
    Inputs, WORKFLOW_PATH, evaluate, is_bare_tag, workspace_version,
};
use std::process::ExitCode;

const NAME: &str = "release-records";

pub fn check() -> ExitCode {
    let Some(changelog) = crate::read_file(NAME, "CHANGELOG.md") else {
        return ExitCode::FAILURE;
    };
    let Some(cargo) = crate::read_file(NAME, "Cargo.toml") else {
        return ExitCode::FAILURE;
    };
    let Some(workflow) = crate::read_file(NAME, WORKFLOW_PATH) else {
        return ExitCode::FAILURE;
    };
    let Some(ws) = workspace_version(&cargo) else {
        eprintln!("{NAME}: FAIL — Cargo.toml has no [workspace.package] version");
        return ExitCode::FAILURE;
    };
    let Some(dir) = crate::read_dir_named(NAME, "releases") else {
        return ExitCode::FAILURE;
    };
    let mut records: Vec<(String, String)> = Vec::new();
    for e in dir.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if let Some(v) = n.strip_suffix(".md")
            && is_bare_tag(v)
        {
            let Some(text) = crate::read_file(NAME, &e.path().to_string_lossy()) else {
                return ExitCode::FAILURE;
            };
            records.push((v.to_string(), text));
        }
    }
    records.sort();
    // 0.50 small item C: criterion 9 names two runs. Judged beside the structure checks and reported in the same line.
    let c9 = criterion9::evaluate(&records, CRITERION_9_EXEMPTIONS, Some(ws.as_str()));
    // 0.51 small item B: a record carries one evidenced row per exit criterion, the criteria being the cycle document's own table.
    let Some(cycle) = crate::read_file(NAME, "docs/src/releasing/v0-release-cycle.md") else {
        return ExitCode::FAILURE;
    };
    let ec = exit_criteria::evaluate(&records, &cycle, EXIT_CRITERIA_EXEMPTIONS);
    // 0.52 small item A (E-142's remedy): every `closes E-nnn` a record makes resolves to a CLOSED entry in the register.
    let Some(errata) = crate::read_file(NAME, "rfcs/ERRATA.md") else {
        return ExitCode::FAILURE;
    };
    let cl = closes_claims::evaluate(&records, &errata);
    // RFC-0.55-005 Item D (E-166): from the written floor, a record names who reviewed its cut, or says `none` and carries the owner's accepted-risk statement.
    let cr = cut_review::evaluate(&records);
    match evaluate(&Inputs {
        records: &records,
        changelog: &changelog,
        workspace_version: &ws,
        workflow: &workflow,
    }) {
        Ok(r) if c9.is_ok() && ec.is_ok() && cl.is_ok() && cr.is_ok() => {
            let c = c9.as_ref().unwrap();
            let e = ec.as_ref().unwrap();
            let k = cl.as_ref().unwrap();
            let w = cr.as_ref().unwrap();
            println!(
                "{NAME}: PASS ({} release records, each with a CHANGELOG section; {} released sections from the derived floor {} each with a record; \
                 {WORKFLOW_PATH} triggers on exactly the bare tag filter, holds `contents: write` once in a job that needs `verify`, and pins every \
                 action by SHA. This judges the tree: whether a tag is signed, and whether the workflow runs, are `release-preflight`'s and the \
                 first real tag's)",
                r.records, r.sections_checked, r.floor
            );
            println!(
                "{NAME}: criterion 9 -- of the {} records at or above the derived floor {} (the first to name both), {} name a push run and a \
                 dispatch run in their criterion-9 section and {} are exempt by name: {}; the {} below it, up to {}, are not asked (criterion 9 was \
                 first exercised at 0.31.0 and the dispatch step added at 0.32.0). NOT covered: whether an id is a real `ci.yml` run, or the run \
                 was green -- that is the record's table",
                c.records - c.below_floor.len(),
                c.floor,
                c.naming_both,
                c.exempt.len(),
                c.exempt
                    .iter()
                    .map(|(v, why)| format!("{v} ({why})"))
                    .collect::<Vec<_>>()
                    .join("; "),
                c.below_floor.len(),
                c.below_floor.last().map(String::as_str).unwrap_or("?"),
            );
            println!(
                "{NAME}: exit criteria -- the cycle document lists {} criteria; of the {} records at or above the derived floor {} (the first to carry every \
                 row with an evidence cell), {} carry the whole table and {} are exempt by name: {}; the {} below it are not asked. NOT covered: that an \
                 evidence cell is true or is real command output, or that a row's command was run -- a machine can see an empty cell, not a made-up one",
                e.criteria,
                e.records - e.below_floor,
                e.floor,
                e.carrying,
                e.exempt.len(),
                e.exempt
                    .iter()
                    .map(|(v, why)| format!("{v} ({why})"))
                    .collect::<Vec<_>>()
                    .join("; "),
                e.below_floor,
            );
            println!(
                "{NAME}: closes claims -- {} `closes E-nnn` references read in {} of {} records, each resolving to a CLOSED entry in the register; {} possessive \
                 (partial) references, e.g. `E-037's consolidation survivor`, read and not judged. NOT covered: a record that closed an erratum without saying \
                 `closes` (the other direction), and whether a CLOSED entry's closure is itself true",
                k.references, k.records_with_claims, k.records, k.partial
            );
            println!(
                "{NAME}: cut review -- of the {} records, {} are at or above the WRITTEN floor {} (not derived: a floor derived as \"the first record to carry the field\" is \
                 satisfied by nobody ever carrying it) and each of those names a review path ({}) or says `none` with the owner's accepted-risk statement naming the field ({}); \
                 the {} below it, `0.42.0`-`0.54.0` among them, are not asked and are not back-filled. NOT covered: that the review found anything, that the named party \
                 is independent of whoever produced the candidate (an author who names a confederate's path passes), that the path resolves (it is normally under the \
                 ignored `.git-exclude/`, absent from a fresh clone), or that a `none` carries the owner's own signature",
                w.records,
                w.asked,
                cut_review::FLOOR,
                w.paths,
                w.none,
                w.below_floor
            );
            ExitCode::SUCCESS
        }
        r => {
            eprintln!("{NAME}: FAIL");
            if let Err(problems) = r {
                for p in &problems {
                    eprintln!("  {p}");
                }
            }
            if let Err(problems) = &c9 {
                for p in problems {
                    eprintln!("  criterion 9: {p}");
                }
            }
            if let Err(problems) = &ec {
                for p in problems {
                    eprintln!("  exit criteria: {p}");
                }
            }
            if let Err(problems) = &cl {
                for p in problems {
                    eprintln!("  closes claims: {p}");
                }
            }
            if let Err(problems) = &cr {
                for p in problems {
                    eprintln!("  cut review: {p}");
                }
            }
            ExitCode::FAILURE
        }
    }
}

/// **Records at or above the derived floor that do not name both runs, by version and reason.** The shape of `unsafe-audit`'s
/// exemptions: hand-written, a reason each, and a stale entry fails (the record now names both, or is below the floor, or
/// does not exist). Released records are not rewritten, so the one record that predates the rule is named here, not edited.
const CRITERION_9_EXEMPTIONS: &[Exemption<'static>] = &[Exemption {
    version: "0.49.0",
    reason: "its criterion-9 section records one run -- push 45843432462, \"the tagged commit's own run, not a dispatch\" -- and names no dispatch run, \
             so `fuzz-run` and `miri` (skipped on push) were not read for the release commit, or were read and left out of the record; the tree \
             cannot distinguish them. A released record is not rewritten: the gap is E-137 (CLOSED as a record), and this \
             exemption goes stale -- and the gate fails -- the day the record names both runs",
}];

/// **Records at or above the derived floor that do not carry the exit-criteria table, by version and reason** (0.51 small item B). The
/// same shape as `CRITERION_9_EXEMPTIONS`: hand-written, a reason each, a stale entry fails. Released records are not rewritten, so the
/// two that dropped the table are named here and not back-filled -- figures reconstructed afterwards are the opposite of the rule's
/// purpose. **E-140 records this** (filed at the 0.51 stage-1 review, and cited here only once it existed: a gate must not assert a
/// register entry that is not in the register).
const EXIT_CRITERIA_EXEMPTIONS: &[TableExemption<'static>] = &[
    TableExemption {
        version: "0.49.0",
        reason: "its `## Exit criteria` section is prose naming three criteria and carries no table (E-140); a released record is not rewritten and a \
                 table reconstructed afterwards is the opposite of what the rule is for. Goes stale -- and the gate fails -- the day the record carries the table",
    },
    TableExemption {
        version: "0.50.0",
        reason: "its `## Exit criteria` section is prose beginning \"All twelve are met. The ones worth naming:\" and naming three, and carries no table \
                 -- the project's word for twelve and the evidence for three, one of the nine unshown (criterion 3) not met (E-139, E-140). A released \
                 record is not rewritten. Goes stale -- and the gate fails -- the day the record carries the table",
    },
];
