//! RFC-0.57-004: the `changelog` subcheck's file-reading and printing half. The judgement is `fjell_consistency_check::changelog::evaluate`,
//! in the library, where its tests are.

use fjell_consistency_check::changelog::{Inputs, evaluate};
use std::process::ExitCode;

const NAME: &str = "changelog";

pub fn check() -> ExitCode {
    check_in(std::path::Path::new("."))
}

/// `[workspace.package] repository = "<url>"`, without a trailing slash -- read the way `release_records::workspace_version` reads the same table.
pub fn repository_url(cargo_toml: &str) -> Option<String> {
    let mut in_table = false;
    for line in cargo_toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_table = t == "[workspace.package]";
            continue;
        }
        if in_table
            && let Some(rest) = t.strip_prefix("repository")
            && let Some(v) = rest.trim_start().strip_prefix('=')
        {
            return Some(v.trim().trim_matches('"').trim_end_matches('/').to_string());
        }
    }
    None
}

pub fn check_in(root: &std::path::Path) -> ExitCode {
    let at = |p: &str| root.join(p).to_string_lossy().to_string();
    let Some(changelog) = crate::read_file(NAME, &at("CHANGELOG.md")) else {
        return ExitCode::FAILURE;
    };
    let Some(cargo) = crate::read_file(NAME, &at("Cargo.toml")) else {
        return ExitCode::FAILURE;
    };
    let Some(repo_url) = repository_url(&cargo) else {
        eprintln!("{NAME}: FAIL — Cargo.toml has no [workspace.package] repository = \"...\"");
        return ExitCode::FAILURE;
    };
    let Some(history) = crate::release_records_gate::read_history_pages(&at(
        fjell_consistency_check::changelog::HISTORY_DIR,
    )) else {
        return ExitCode::FAILURE;
    };
    let Some(rd) = crate::read_dir_named(NAME, &at("releases")) else {
        return ExitCode::FAILURE;
    };
    let mut records: Vec<String> = Vec::new();
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if let Some(v) = n.strip_suffix(".md")
            && fjell_consistency_check::release_records::is_bare_tag(v)
            && e.metadata().map(|m| m.len() > 0).unwrap_or(false)
        {
            records.push(v.to_string());
        }
    }
    records.sort();
    let Some(cycle) = crate::read_file(NAME, &at("docs/src/releasing/v0-release-cycle.md")) else {
        return ExitCode::FAILURE;
    };
    match evaluate(&Inputs {
        changelog: &changelog,
        history: &history,
        records: &records,
        repo_url: &repo_url,
        cycle: &cycle,
    }) {
        Ok(r) => {
            let n = fjell_consistency_check::changelog::window(&cycle).unwrap_or(0);
            println!(
                "{NAME}: PASS — the window is {n}, read from docs/src/releasing/v0-release-cycle.md; {} version sections ({} in CHANGELOG.md, the rest on {} history pages); {} have a record and each links to it, {} have none and are not linked",
                r.sections,
                r.in_changelog,
                history.len(),
                r.linked,
                r.unlinked
            );
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for p in &problems {
                eprintln!("{NAME}: FAIL — {p}");
            }
            ExitCode::FAILURE
        }
    }
}
