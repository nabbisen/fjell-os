//! 0.51 small item A: the `ci-census` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::ci_census::evaluate`, in the library, where its tests are.

use fjell_consistency_check::ci_census::evaluate;
use std::process::ExitCode;

const NAME: &str = "ci-census";

pub fn check() -> ExitCode {
    let Some(ci) = crate::read_file(NAME, ".github/workflows/ci.yml") else {
        return ExitCode::FAILURE;
    };
    let Some(cycle) = crate::read_file(NAME, "docs/src/releasing/v0-release-cycle.md") else {
        return ExitCode::FAILURE;
    };
    let Some(test_all) = crate::read_file(NAME, "crates/fjell-tools/src/test_all.rs") else {
        return ExitCode::FAILURE;
    };
    let Some(rehearsal) = crate::read_file(NAME, "crates/fjell-tools/src/release_rehearsal.rs")
    else {
        return ExitCode::FAILURE;
    };
    match evaluate(&ci, &cycle, &test_all, &rehearsal) {
        Ok(r) => {
            println!(
                "{NAME}: PASS ({} ci.yml jobs, each classified in the cycle document's census: {} run by a release-rehearsal gate, {} by a test-all tier, {} by hand locally, {} read at criterion 9 because they cannot run locally; \
                 {} `gate`/`tier` counterparts verified against the runners' sources. {} CAN be local and are NOT: {}. NOT checked: that a local command is equivalent to its CI job, or that a `can be local` job could in fact be)",
                r.jobs,
                r.gate,
                r.tier,
                r.by_hand,
                r.criterion_9,
                r.counterparts_verified,
                r.can_be_local.len(),
                if r.can_be_local.is_empty() {
                    "none".to_string()
                } else {
                    r.can_be_local.join(", ")
                }
            );
            ExitCode::SUCCESS
        }
        Err(problems) => {
            eprintln!("{NAME}: FAIL");
            for p in &problems {
                eprintln!("  {p}");
            }
            ExitCode::FAILURE
        }
    }
}
