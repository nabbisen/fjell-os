//! `xtask-help`: every subcommand `cargo xtask` dispatches is named in its own `--help`, and
//! `--help` names no subcommand the dispatch does not have.
//!
//! **Why this exists.** The list in `usage()` is hand-written, and it had drifted to **19 of 39**
//! entries. The twenty missing included a command that the repository's own `README.md`
//! Quick Start tells a reader to run — so a newcomer who followed the documentation and then asked
//! the tool what it could do was told that command did not exist. Nothing listed was fake, which is
//! the milder half: the list under-reported, it did not lie about what runs.
//!
//! That is the family E-025 named in its own words — *"the skip list is an explicit enumeration that
//! drifts from reality"* — and E-125 recorded a fourth member of surviving seventeen milestones. It is
//! also 0.50's theme (the published description of an interface not matching the interface) on the
//! **operator-facing** surface rather than in the syscall tables, where `syscall-doc` already holds it.
//!
//! Found 2026-11-30 while walking the installation path as a newcomer, after the owner asked whether
//! the new-user guides were kind enough. Filed as **E-147**.

/// The subcommands the dispatch really has: every `match` arm at the dispatch's own indentation.
///
/// Eight spaces is the discipline that makes this unambiguous — the file has **no** `Some("…")` arm
/// at any deeper indentation, so nested verbs (`dev run`, `key gen`) cannot be mistaken for
/// subcommands, and flag matches like `Some("--profile")` are excluded by requiring a lowercase
/// letter first. A future nested arm would have to be taught to this parser, which is the point: it
/// would otherwise read as a subcommand the help must list.
pub fn dispatched(main_rs: &str) -> Vec<String> {
    let mut v: Vec<String> = main_rs
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("        Some(\"")?;
            if l.starts_with("         ") {
                return None;
            }
            let name = rest.split('"').next()?;
            let ok = name.starts_with(|c: char| c.is_ascii_lowercase())
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            (ok && rest[name.len()..].starts_with("\") =>")).then(|| name.to_string())
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// The subcommands `usage()` names: the first token of each indented list line in its text.
pub fn listed(main_rs: &str) -> Vec<String> {
    let Some(i) = main_rs.find("fn usage() {") else {
        return Vec::new();
    };
    let mut v: Vec<String> = main_rs[i..]
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("  ")?;
            if rest.starts_with(' ') {
                return None;
            }
            // A trailing `"` is the Rust string literal's terminator, which the last entry abuts and
            // the reader never sees -- strip it, so this reads the help as printed rather than as source.
            let name = rest.split_whitespace().next()?.trim_end_matches('"');
            let ok = name.starts_with(|c: char| c.is_ascii_lowercase())
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            ok.then(|| name.to_string())
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Hold the two equal, in both directions.
pub fn judge(main_rs: &str) -> Result<String, Vec<String>> {
    let d = dispatched(main_rs);
    let l = listed(main_rs);
    if d.is_empty() {
        return Err(vec![
            "xtask-help: read no subcommands at all from the dispatch, so this check would pass on \
             any help text -- an assertion whose evidence it supplies itself. The dispatch's shape \
             must have changed; teach this parser rather than leave it vacuous"
                .to_string(),
        ]);
    }
    let mut problems = Vec::new();
    let missing: Vec<&String> = d.iter().filter(|c| !l.contains(c)).collect();
    let phantom: Vec<&String> = l.iter().filter(|c| !d.contains(c)).collect();
    if !missing.is_empty() {
        problems.push(format!(
            "`cargo xtask --help` does not name {} subcommand(s) the dispatch has, so the tool \
             denies having commands it runs: {:?}",
            missing.len(),
            missing
        ));
    }
    if !phantom.is_empty() {
        problems.push(format!(
            "`cargo xtask --help` names {} subcommand(s) the dispatch does not have, so it offers \
             commands that cannot run: {:?}",
            phantom.len(),
            phantom
        ));
    }
    if problems.is_empty() {
        Ok(format!(
            "xtask-help: PASS ({} subcommands dispatched, every one named in `--help`, and `--help` \
             names no subcommand the dispatch lacks)",
            d.len()
        ))
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAKE: &str = r#"
    match args.first().map(String::as_str) {
        Some("build") => build(),
        Some("sample-cmd") => {
            sample();
        }
        Some("dev") => {
            if args.get(1).map(String::as_str) == Some("run") {
                dev_run();
            }
        }
            Some("--profile") => nope(),
                Some("nested") => nope(),
    }
}

fn usage() {
    eprintln!(
        "Usage: cargo xtask <subcommand>

Build:
  build
  sample-cmd <up|down>
  dev run --svc <name>  |  dev lint <m.toml>"
    );
}
"#;

    #[test]
    fn reads_top_level_arms_only() {
        // `run` is a nested verb, `--profile` a flag, `nested` is deeper than the dispatch.
        assert_eq!(dispatched(FAKE), ["build", "dev", "sample-cmd"]);
    }

    #[test]
    fn reads_the_first_token_of_each_help_line() {
        assert_eq!(listed(FAKE), ["build", "dev", "sample-cmd"]);
    }

    #[test]
    fn the_last_entry_abutting_the_string_terminator_is_still_read() {
        // Regression: a help whose final line abuts the closing quote (`  name"`), and reading the quote as part
        // of the name reported the tool as denying a command it lists. The text is this module's own; it does not
        // depend on which command the real help ends with.
        let s = FAKE.replace(
            "  dev run --svc <name>  |  dev lint <m.toml>\"",
            "  dev run --svc <name>\n  sample-cmd\"",
        );
        assert!(
            listed(&s).contains(&"sample-cmd".to_string()),
            "{:?}",
            listed(&s)
        );
    }

    #[test]
    fn a_complete_help_passes() {
        assert!(judge(FAKE).is_ok());
    }

    #[test]
    fn a_missing_subcommand_is_caught_and_named() {
        let s = FAKE.replace("  sample-cmd <up|down>\n", "");
        let e = judge(&s).unwrap_err();
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("denies having commands it runs"), "{:?}", e);
        assert!(e[0].contains("sample-cmd"), "{:?}", e);
    }

    #[test]
    fn a_help_line_for_a_command_that_does_not_exist_is_caught() {
        let s = FAKE.replace("  build\n", "  build\n  ghost-command\n");
        let e = judge(&s).unwrap_err();
        assert!(e[0].contains("cannot run"), "{:?}", e);
        assert!(e[0].contains("ghost-command"), "{:?}", e);
    }

    #[test]
    fn both_directions_are_reported_together() {
        let s = FAKE
            .replace("  sample-cmd <up|down>\n", "")
            .replace("  build\n", "  build\n  ghost-command\n");
        assert_eq!(judge(&s).unwrap_err().len(), 2);
    }

    #[test]
    fn a_dispatch_it_cannot_read_fails_rather_than_passing_vacuously() {
        // If the parser stops matching, every help text would look complete. That must fail loudly:
        // it is the "assertion whose evidence it supplies itself" shape this project tracks.
        let e = judge("fn usage() {\n  eprintln!(\"Subcommands:\\n  build\");\n}").unwrap_err();
        assert!(e[0].contains("supplies itself"), "{:?}", e);
    }

    #[test]
    fn the_real_tool_is_consistent() {
        let src = std::fs::read_to_string("../../crates/fjell-tools/src/main.rs")
            .expect("main.rs readable from the crate dir");
        let d = dispatched(&src);
        assert!(d.len() > 30, "parser read only {} arms", d.len());
        assert!(judge(&src).is_ok(), "{:?}", judge(&src).unwrap_err());
    }
}
