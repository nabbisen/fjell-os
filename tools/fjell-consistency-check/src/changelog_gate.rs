//! RFC-0.57-004: the `changelog` subcheck's file-reading and printing half. The judgement is `fjell_consistency_check::changelog::evaluate`,
//! in the library, where its tests are.

use fjell_consistency_check::changelog::{Inputs, evaluate};
use std::process::ExitCode;

const NAME: &str = "changelog";

pub fn check() -> ExitCode {
    check_in(std::path::Path::new("."))
}

pub fn check_in(root: &std::path::Path) -> ExitCode {
    let at = |p: &str| root.join(p).to_string_lossy().to_string();
    let Some(changelog) = crate::read_file(NAME, &at("CHANGELOG.md")) else {
        return ExitCode::FAILURE;
    };
    let Some(cargo) = crate::read_file(NAME, &at("Cargo.toml")) else {
        return ExitCode::FAILURE;
    };
    let Some(repo_url) = fjell_consistency_check::changelog::repository_url(&cargo) else {
        eprintln!("{NAME}: FAIL — Cargo.toml has no [workspace.package] repository = \"...\"");
        return ExitCode::FAILURE;
    };
    let history = match fjell_consistency_check::changelog::read_history_pages(root) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{NAME}: FAIL — {e}");
            return ExitCode::FAILURE;
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const CYCLE: &str =
        "`CHANGELOG.md` holds the **2** most recent version sections; older ones are retired.\n";
    const CL: &str = "# C\n\n---\n\n## [0.3.0] — d — t\n\nthree\n\n---\n\n## [0.2.0] — d — t\n\ntwo\n\n---\n\n## Previous releases\n\nsee history\n\n---\n\n[0.3.0]: releases/0.3.0.md\n[0.2.0]: releases/0.2.0.md\n";
    const PAGE: &str = "# CHANGELOG — 0.0x\n\n**Status:** Historical\n\n## [0.1.0] — d — t\n\none\n\n[0.1.0]: https://example.org/o/r/blob/main/releases/0.1.0.md\n";

    /// A scratch tree with its **own** text (E-169: a fixture read from the live files breaks on the tree a cut stands on).
    fn tree(tag: &str, cycle: &str, changelog: &str, page: Option<&str>) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("fjell-changelog-gate-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for d in ["releases", "docs/src/releasing", "docs/src/history"] {
            fs::create_dir_all(root.join(d)).unwrap();
        }
        fs::write(root.join("CHANGELOG.md"), changelog).unwrap();
        fs::write(root.join("docs/src/releasing/v0-release-cycle.md"), cycle).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[workspace.package]\nrepository = \"https://example.org/o/r\"\n",
        )
        .unwrap();
        for v in ["0.3.0", "0.2.0", "0.1.0"] {
            fs::write(root.join(format!("releases/{v}.md")), "# record\n").unwrap();
        }
        if let Some(p) = page {
            fs::write(root.join("docs/src/history/changelog-0.0x.md"), p).unwrap();
        }
        root
    }

    #[test]
    fn the_control_is_green_and_n_changed_in_the_scratch_tree_changes_what_the_gate_asks_about() {
        for (tag, cycle, want) in [
            ("n2", CYCLE.to_string(), ExitCode::SUCCESS),
            ("n1", CYCLE.replace("**2**", "**1**"), ExitCode::FAILURE),
            ("n3", CYCLE.replace("**2**", "**3**"), ExitCode::SUCCESS),
            (
                "nosentence",
                "nothing here\n".to_string(),
                ExitCode::FAILURE,
            ),
        ] {
            let root = tree(tag, &cycle, CL, Some(PAGE));
            assert_eq!(check_in(&root), want, "{tag}");
            let _ = fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn a_missing_pages_directory_is_red_and_a_page_holding_a_section_the_file_holds_is_red() {
        // a section lost from its page is `release-records`' line (`locate`: in neither place; its tests and the mutation table name it); here the
        // pages directory's own absence is an error to read, not an empty list
        let root = tree("nopage", CYCLE, CL, None);
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        fs::remove_dir_all(root.join("docs/src/history")).unwrap();
        assert_eq!(
            check_in(&root),
            ExitCode::FAILURE,
            "a tree without the pages directory cannot say its retired sections are in none"
        );
        let _ = fs::remove_dir_all(&root);
        // the same section in both places: the page holds a version the file holds too -> not newest-first / out of order, red
        let both = format!(
            "{PAGE}\n## [0.2.0] — d — t\n\ntwo\n\n[0.2.0]: https://example.org/o/r/blob/main/releases/0.2.0.md\n"
        );
        let root = tree("both", CYCLE, CL, Some(&both));
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_repository_is_read_from_the_workspace_table_only() {
        assert_eq!(fjell_consistency_check::changelog::repository_url("[package]\nrepository = \"https://x/y\"\n[workspace.package]\nrepository = \"https://example.org/o/r/\"\n").as_deref(), Some("https://example.org/o/r"));
        assert_eq!(
            fjell_consistency_check::changelog::repository_url(
                "[package]\nrepository = \"https://x/y\"\n"
            ),
            None
        );
    }
}
