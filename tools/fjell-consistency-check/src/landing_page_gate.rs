//! 0.48 small item A (E-130): the `landing-page` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::landing_page`, in the library, where its tests are.
//!
//! It covers **two published pages**: the crates.io landing page (`crates/fjell-os/README.md`: the errata figure, and
//! *no gate count*) and the repository's root `README.md` (the readiness figures and the `done/` file count), the
//! second added at the 0.48 stage-1 review because leaving two figures ungated after discovering they drift is the
//! error E-125 recorded against E-025.

use fjell_consistency_check::landing_page::{
    ADR_DIR, Derived, ERRATA_PATH, LANDING_PAGE, READINESS_PATH, ROOT_README, THREAT_MODEL_PATH,
    adr_pages, gate_count_claims, judge, judge_root, judge_root_derived,
};
use fjell_consistency_check::readme_counts::count_folders;
use std::path::Path;
use std::process::ExitCode;

const NAME: &str = "landing-page";

pub fn check() -> ExitCode {
    let Some(page) = crate::read_file(NAME, LANDING_PAGE) else {
        return ExitCode::FAILURE;
    };
    let Some(errata) = crate::read_file(NAME, ERRATA_PATH) else {
        return ExitCode::FAILURE;
    };
    let Some(root) = crate::read_file(NAME, ROOT_README) else {
        return ExitCode::FAILURE;
    };
    let Some(matrix) = crate::read_file(NAME, READINESS_PATH) else {
        return ExitCode::FAILURE;
    };
    let done = match count_folders(Path::new(".")) {
        Ok(c) => c.done_total,
        Err(e) => {
            eprintln!("{NAME}: FAIL — cannot count rfcs/done: {e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(threats) = crate::read_file(NAME, THREAT_MODEL_PATH) else {
        return ExitCode::FAILURE;
    };
    let threats_actual = crate::threat_model::sections(&threats).len();
    // Recursive, and `superseded/` counts: the README's sentence is about pages the book publishes,
    // and SUMMARY.md lists all of them. Counting only the top level gave 31, a top-level glob gave 43
    // (that one counts `adr/README.md`, which is the index, not a record), and the page said 41 --
    // three candidate answers for one sentence, which is why the wording now states the split.
    let adrs_actual = match adr_pages(Path::new(ADR_DIR)) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{NAME}: FAIL — cannot count {ADR_DIR}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut problems: Vec<String> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    // E-146: the two site counts come from the audit tools' LIBRARIES -- the function each binary calls -- not from a parser here.
    let unsafe_sites = match fjell_unsafe_audit::total_sites(Path::new(".")) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{NAME}: FAIL — fjell-unsafe-audit could not scan: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mmio_sites = fjell_mmio_audit::total_sites(Path::new("."));
    match judge_root_derived(
        &root,
        &Derived {
            threats: threats_actual,
            adrs: adrs_actual,
            unsafe_sites,
            mmio_sites,
        },
    ) {
        Ok(line) => lines.push(line),
        Err(mut p) => problems.append(&mut p),
    }
    match judge(&page, &errata) {
        Ok(l) => lines.push(l),
        Err(p) => problems.extend(p),
    }
    match judge_root(&root, &matrix, done) {
        Ok(l) => lines.push(l),
        Err(p) => problems.extend(p),
    }
    for g in gate_count_claims(&page) {
        problems.push(format!(
            "{LANDING_PAGE} states a gate count ({g}): a hand-maintained figure on a published page. State no number; \
             the gates are in the release-rehearsal table"
        ));
    }
    if problems.is_empty() {
        for l in lines {
            println!("{l}");
        }
        ExitCode::SUCCESS
    } else {
        eprintln!("{NAME}: FAIL");
        for p in &problems {
            eprintln!("  {p}");
        }
        ExitCode::FAILURE
    }
}
