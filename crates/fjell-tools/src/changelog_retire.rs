//! RFC-0.57-004 (A3): `cargo xtask changelog retire` -- move the last version section of `CHANGELOG.md`, and its link definition, to the
//! history page of its version.
//!
//! The judgement is `fjell_consistency_check::changelog::plan_retire` (pure; its tests are there). This file is what touches the disk, and
//! what it does about **order**: the destination is written first, read back and checked against the plan, and only then is the source
//! shortened. An interruption between the two leaves the section in both places -- which the `changelog` subcheck names -- and never in
//! neither; a re-run finds the destination already holding exactly that text and finishes the move.

use fjell_consistency_check::changelog::{
    RETIRE_COMMAND, RetirePlan, blocks, history_page, plan_retire, read_history_pages,
    repository_url, window,
};
use std::path::Path;
use std::process::ExitCode;

/// Where to stop, for the test that proves the order of the two writes. A real run is [`Stop::Never`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Never,
    /// Return after the destination is written and verified, before the source is touched.
    AfterDestination,
}

pub fn cmd_changelog(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("retire") if args.len() == 1 => match retire_in(Path::new("."), Stop::Never) {
            Ok(msg) => {
                println!("changelog retire: {msg}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("changelog retire: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: {RETIRE_COMMAND}");
            ExitCode::FAILURE
        }
    }
}

/// Replace `path` by `text` through a temporary file in the same directory and a rename, so a reader never sees half of it.
fn write_whole(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let tmp = path.with_extension("md.retire-tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("cannot replace {}: {e}", path.display()))
}

/// The versions that have a non-empty `releases/<v>.md`.
fn records_in(root: &Path) -> Result<Vec<String>, String> {
    let rd = std::fs::read_dir(root.join("releases"))
        .map_err(|e| format!("cannot read releases/: {e}"))?;
    let mut out = Vec::new();
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if let Some(v) = n.strip_suffix(".md")
            && fjell_consistency_check::release_records::is_bare_tag(v)
            && e.metadata().map(|m| m.len() > 0).unwrap_or(false)
        {
            out.push(v.to_string());
        }
    }
    Ok(out)
}

/// Retire the last section of `<root>/CHANGELOG.md`. `Ok` says what was moved, `Err` says exactly what was found.
pub fn retire_in(root: &Path, stop: Stop) -> Result<String, String> {
    let read = |rel: &str| {
        std::fs::read_to_string(root.join(rel)).map_err(|e| format!("cannot read {rel}: {e}"))
    };
    let changelog = read("CHANGELOG.md")?;
    let cycle = read("docs/src/releasing/v0-release-cycle.md")?;
    let cargo = read("Cargo.toml")?;
    let n = window(&cycle)?;
    let repo = repository_url(&cargo).ok_or("Cargo.toml has no [workspace.package] repository")?;
    let records = records_in(root)?;
    let pages = read_history_pages(root)?;
    // the page the last section belongs on, by the one rule; whether it may go there is `plan_retire`'s to say
    let page_path = blocks(&changelog)
        .iter()
        .rev()
        .find_map(|b| b.version.as_deref())
        .and_then(history_page)
        .ok_or("CHANGELOG.md has no version section the reader can parse")?;
    let existing = pages
        .iter()
        .find(|(p, _)| *p == page_path)
        .map(|(_, t)| t.as_str());
    let plan: RetirePlan = plan_retire(
        &changelog,
        existing,
        &|v| records.iter().any(|r| r == v),
        &repo,
        n,
    )?;

    // ── first write: the destination, checked as read back ──
    if !plan.finishing {
        write_whole(&root.join(&plan.page), &plan.new_page)?;
    }
    let back = read(&plan.page)?;
    let ok = back == plan.new_page
        && blocks(&back).iter().any(|b| {
            b.version.as_deref() == Some(plan.version.as_str())
                && back[b.start..b.end].trim_end_matches(['\n', '\r']) == plan.moved
        });
    if !ok {
        return Err(format!(
            "{} does not hold the section for {} exactly as it was after writing; CHANGELOG.md was not touched",
            plan.page, plan.version
        ));
    }
    if stop == Stop::AfterDestination {
        return Err("stopped between the two writes (a test)".into());
    }

    // ── second write: the source, shortened ──
    write_whole(&root.join("CHANGELOG.md"), &plan.new_changelog)?;
    let after = read("CHANGELOG.md")?;
    if after != plan.new_changelog
        || blocks(&after)
            .iter()
            .any(|b| b.version.as_deref() == Some(plan.version.as_str()))
    {
        return Err(format!(
            "CHANGELOG.md still holds the section for {} after the move",
            plan.version
        ));
    }
    Ok(format!(
        "{} moved from CHANGELOG.md to {}{}{}",
        plan.version,
        plan.page,
        if plan.finishing {
            " (finished an interrupted move: the page already held it)"
        } else {
            ""
        },
        if plan.created {
            "\nthe page is new: list it in docs/src/SUMMARY.md, or the summary-completeness subcheck is red"
        } else {
            ""
        }
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const CYCLE: &str = "`CHANGELOG.md` holds the **2** most recent version sections";
    const CL: &str = "# C\n\n---\n\n## [0.3.0] — d — t\n\nthree\n\n---\n\n## [0.2.0] — d — t\n\ntwo\n\n---\n\n## [0.1.0] — d — t\n\none\n\n---\n\n## Previous releases\n\nSee history.\n\n---\n\n[0.3.0]: releases/0.3.0.md\n[0.2.0]: releases/0.2.0.md\n[0.1.0]: releases/0.1.0.md\n";

    /// A scratch tree that holds its own text (E-169): never read from the live files.
    fn tree(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fjell-changelog-retire-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["releases", "docs/src/releasing", "docs/src/history"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("CHANGELOG.md"), CL).unwrap();
        std::fs::write(root.join("docs/src/releasing/v0-release-cycle.md"), CYCLE).unwrap();
        std::fs::write(
            root.join("Cargo.toml"),
            "[workspace.package]\nversion = \"0.3.0\"\nrepository = \"https://example.org/o/r\"\n",
        )
        .unwrap();
        for v in ["0.3.0", "0.2.0", "0.1.0"] {
            std::fs::write(root.join(format!("releases/{v}.md")), "# record\n").unwrap();
        }
        root
    }
    fn text(root: &Path, rel: &str) -> String {
        std::fs::read_to_string(root.join(rel)).unwrap()
    }

    #[test]
    fn a_retirement_moves_the_text_byte_for_byte_and_nothing_else() {
        let root = tree("exact");
        let msg = retire_in(&root, Stop::Never).unwrap();
        assert!(
            msg.contains("0.1.0 moved from CHANGELOG.md to docs/src/history/changelog-0.0x.md"),
            "{msg}"
        );
        assert!(
            msg.contains("the page is new: list it in docs/src/SUMMARY.md"),
            "{msg}"
        );
        let cl = text(&root, "CHANGELOG.md");
        assert_eq!(
            cl,
            CL.replace("## [0.1.0] — d — t\n\none\n\n---\n\n", "")
                .replace("[0.1.0]: releases/0.1.0.md\n", "")
        );
        assert!(
            cl.contains("## Previous releases\n\nSee history.\n\n---\n"),
            "the closing matter is whole"
        );
        let page = text(&root, "docs/src/history/changelog-0.0x.md");
        assert!(page.contains("\n## [0.1.0] — d — t\n\none\n\n---\n"));
        // nothing beyond the window: the second run refuses
        let e = retire_in(&root, Stop::Never).unwrap_err();
        assert!(e.contains("nothing to retire"), "{e}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The second retirement meets a page that exists: the section goes on top, its definition on top of the foot, and what was there is not touched.
    #[test]
    fn a_second_retirement_goes_on_top_of_the_page_and_touches_nothing_already_there() {
        let root = tree("second");
        std::fs::write(
            root.join("docs/src/releasing/v0-release-cycle.md"),
            CYCLE.replace("**2**", "**1**"),
        )
        .unwrap();
        retire_in(&root, Stop::Never).unwrap();
        let after_first = text(&root, "docs/src/history/changelog-0.0x.md");
        let msg = retire_in(&root, Stop::Never).unwrap();
        assert!(!msg.contains("SUMMARY.md"), "the page is not new: {msg}");
        let page = text(&root, "docs/src/history/changelog-0.0x.md");
        let two = "## [0.2.0] — d — t\n\ntwo\n\n---\n\n";
        let one = "## [0.1.0] — d — t\n\none\n\n---\n";
        assert!(
            page.contains(&format!("{two}{one}")),
            "newest first, each byte for byte:\n{page}"
        );
        assert!(page.contains(one) && after_first.contains(one));
        assert!(page.find("[0.2.0]: https://example.org/o/r/blob/main/releases/0.2.0.md\n[0.1.0]: https://example.org/o/r/blob/main/releases/0.1.0.md\n").is_some(), "{page}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn stopped_between_its_two_writes_it_leaves_the_section_in_both_places_and_a_re_run_finishes() {
        let root = tree("interrupted");
        let e = retire_in(&root, Stop::AfterDestination).unwrap_err();
        assert!(e.contains("stopped between the two writes"), "{e}");
        // in both places, never neither
        assert!(text(&root, "CHANGELOG.md").contains("## [0.1.0] — "));
        assert!(text(&root, "docs/src/history/changelog-0.0x.md").contains("## [0.1.0] — "));
        assert_eq!(
            text(&root, "CHANGELOG.md"),
            CL,
            "the source is untouched until the destination is checked"
        );
        // the re-run finishes it, and says so
        let msg = retire_in(&root, Stop::Never).unwrap();
        assert!(msg.contains("finished an interrupted move"), "{msg}");
        assert!(!text(&root, "CHANGELOG.md").contains("## [0.1.0] — "));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn it_refuses_when_the_destination_already_holds_that_version_with_other_text() {
        let root = tree("refuse");
        std::fs::write(
            root.join("docs/src/history/changelog-0.0x.md"),
            "# p\n\n**Status:** Historical\n\n## [0.1.0] — d — t\n\nONE, edited\n",
        )
        .unwrap();
        let e = retire_in(&root, Stop::Never).unwrap_err();
        assert!(
            e.contains("already holds `## [0.1.0] — `") && e.contains("nothing was written"),
            "{e}"
        );
        assert_eq!(text(&root, "CHANGELOG.md"), CL, "the source is as it was");
        assert!(
            text(&root, "docs/src/history/changelog-0.0x.md").contains("ONE, edited"),
            "the page is as it was"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn with_no_window_sentence_it_does_not_guess() {
        let root = tree("nosentence");
        std::fs::write(
            root.join("docs/src/releasing/v0-release-cycle.md"),
            "nothing\n",
        )
        .unwrap();
        let e = retire_in(&root, Stop::Never).unwrap_err();
        assert!(e.contains("must state the window once"), "{e}");
        assert_eq!(text(&root, "CHANGELOG.md"), CL);
        let _ = std::fs::remove_dir_all(&root);
    }
}
