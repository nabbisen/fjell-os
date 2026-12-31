//! RFC-0.57-001: the `roadmap-currency` subcheck's file-reading and printing half. The judgement is `fjell_consistency_check::roadmap_currency::evaluate`, in
//! the library, where its tests are.
//!
//! Every file it needs is read here and **a file it cannot read is red**, under this subcheck's name: a roadmap, a changelog, a record directory or a
//! workspace manifest that is not there is not a reason to pass.

use fjell_consistency_check::changelog::read_history_pages;
use fjell_consistency_check::roadmap_currency::{Inputs, NAME, evaluate};
use std::path::Path;
use std::process::ExitCode;

pub fn check() -> ExitCode {
    check_in(Path::new("."))
}

pub fn check_in(root: &Path) -> ExitCode {
    let fail = |m: String| {
        eprintln!("{NAME}: FAIL — {m}");
        ExitCode::FAILURE
    };
    let read = |rel: &str| {
        std::fs::read_to_string(root.join(rel)).map_err(|e| format!("cannot read {rel}: {e}"))
    };
    let (roadmap, changelog, cargo) =
        match (read("ROADMAP.md"), read("CHANGELOG.md"), read("Cargo.toml")) {
            (Ok(a), Ok(b), Ok(c)) => (a, b, c),
            (a, b, c) => {
                let why: Vec<String> = [a, b, c].into_iter().filter_map(Result::err).collect();
                return fail(why.join("; "));
            }
        };
    let pages = match read_history_pages(root) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let names: Vec<String> = match std::fs::read_dir(root.join("releases")) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect(),
        Err(e) => return fail(format!("cannot read releases/: {e}")),
    };
    match evaluate(&Inputs {
        roadmap: &roadmap,
        record_names: &names,
        changelog: &changelog,
        history_pages: &pages,
        cargo_toml: &cargo,
    }) {
        Ok(r) => {
            println!(
                "{NAME}: PASS — the table of releases in ROADMAP.md has {} rows, one for each release record in releases/, newest first, each row's date and subject the changelog heading's and each version linking its own record (the newest is {}). \
                 The plan is affirmed at {}, on {}: not older than the newest record and not newer than the workspace version ({}). \
                 NOT judged: whether the plan is good or followed (its prose is not read: a changed word leaves this green); whether a row's subject is true (it is the heading's); \
                 and who wrote the affirmation (the line says the owner, and a check cannot know who typed it). This holds the plan's age, not its worth.",
                r.rows, r.newest, r.affirmed, r.affirmed_on, r.workspace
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tree(tag: &str, roadmap: Option<&str>) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fjell-roadmap-currency-{tag}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("releases")).unwrap();
        fs::create_dir_all(root.join("docs/src/history")).unwrap();
        fs::write(root.join("releases/1.0.0.md"), "# r\n").unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[workspace.package]\nversion = \"1.0.0\"\n",
        )
        .unwrap();
        fs::write(
            root.join("CHANGELOG.md"),
            "# C\n\n## [1.0.0] — 2040-01-01 — One\n\n### Added\n- x\n",
        )
        .unwrap();
        if let Some(r) = roadmap {
            fs::write(root.join("ROADMAP.md"), r).unwrap();
        }
        root
    }
    const OK: &str = "# R\n\n**Forward plan affirmed by the owner:** 1.0.0, 2040-01-02\n\n## What has been released\n\n| Version | Date | What it was about |\n|---|---|---|\n| [1.0.0](releases/1.0.0.md) | 2040-01-01 | One |\n";

    /// A scratch tree with its **own** text (E-169): the control is green, and each file that cannot be read makes it red, with no skip.
    #[test]
    fn a_scratch_tree_is_green_and_each_unreadable_input_is_red() {
        let root = tree("ok", Some(OK));
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        // the roadmap gone
        fs::remove_file(root.join("ROADMAP.md")).unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        fs::write(root.join("ROADMAP.md"), OK).unwrap();
        // the records directory gone, and then empty
        fs::remove_dir_all(root.join("releases")).unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        fs::create_dir_all(root.join("releases")).unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        fs::write(root.join("releases/1.0.0.md"), "# r\n").unwrap();
        // the history pages' directory gone
        fs::remove_dir_all(root.join("docs/src/history")).unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        fs::create_dir_all(root.join("docs/src/history")).unwrap();
        // the manifest gone
        fs::remove_file(root.join("Cargo.toml")).unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        fs::write(
            root.join("Cargo.toml"),
            "[workspace.package]\nversion = \"1.0.0\"\n",
        )
        .unwrap();
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        let _ = fs::remove_dir_all(&root);
    }
}
