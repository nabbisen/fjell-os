//! `xtask-commands` (RFC-0.57-002 Amendment 1, A2): every `cargo xtask <command>` a page shows is a command that exists.
//!
//! **Why this exists.** E-179. The operator recovery guide told a person in an incident to run `cargo xtask fleet …` and
//! `cargo xtask key revoke`. `xtask` has no `fleet` command and `key` has only `gen` and `show`. `xtask-help` holds the help text equal to
//! the dispatch; `doc-links` reads links. Nothing read the *documentation* against either, so the page a reader opens in an incident sent
//! them to commands that fail, for as long as nobody ran them.
//!
//! **What it reads.** The pages are every `.md` under `docs/src` except `docs/src/history/` (the dated records of the moves, which are not
//! read for claims), and the two READMEs. The commands are read the way `xtask-help` reads them: the dispatch's own `match` arms
//! ([`crate::xtask_help::dispatched`]) and the `--help` list ([`crate::xtask_help::listed`] is the same list, entry by entry). A command
//! exists when the dispatch has it. A *subcommand* (`key gen`, `disk explain`) is checked only for a command whose `--help` entry names its
//! subcommands, as a word (`disk explain <image>`) or as an alternation (`key <gen|show>`); an entry that takes an argument, a flag or an
//! open list (`qemu-negative <capability|ipc|…|...>`) is not read as having subcommands, and nothing after it is judged.
//!
//! **What it does not check.** That the command does what the page says it does. A page can show `cargo xtask test-all` and be wrong about
//! what that does; this reads the *name*. A command wrapped across two lines is read as the command alone, and a placeholder
//! (`cargo xtask <subcommand>`) or a flag (`cargo xtask --help`) is not a command. The PASS line says all of this in fewer words.
//!
//! **An unreadable command list is RED**, not a pass: a dispatch or a help list it cannot read, or a tree that shows no command at all,
//! would otherwise pass any page.

use std::collections::BTreeMap;

pub const SCAN: &str = "cargo xtask";

/// The commands the dispatch has, and for each command whose `--help` entry names them, its subcommands.
pub struct Commands {
    pub dispatched: Vec<String>,
    pub subcommands: BTreeMap<String, Vec<String>>,
}

fn is_name(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The subcommands one command's `--help` entries name, or `None` when they do not name a closed set of words.
fn subcommands_of(usage: &str, command: &str) -> Option<Vec<String>> {
    let mut set: Vec<String> = Vec::new();
    for line in usage.lines() {
        let Some(rest) = line.strip_prefix("  ") else {
            continue;
        };
        if rest.starts_with(' ') {
            continue;
        }
        let toks: Vec<&str> = rest.split_whitespace().collect();
        if toks.first().map(|t| t.trim_end_matches('"')) != Some(command) {
            // `dev run … | dev lint …` repeats the command after a bar, in the same entry
            if !toks.contains(&command) {
                continue;
            }
        }
        for (i, t) in toks.iter().enumerate() {
            if *t != command {
                continue;
            }
            let Some(next) = toks.get(i + 1) else {
                continue;
            };
            let next = next.trim_end_matches('"');
            if let Some(alt) = next.strip_prefix('<') {
                if !alt.contains('|') {
                    continue; // `<image>`: an argument, not a verb
                }
                let words: Vec<&str> = alt.trim_end_matches('>').split('|').collect();
                if words.iter().all(|w| is_name(w)) {
                    set.extend(words.iter().map(|w| w.to_string()));
                } else {
                    return None; // `<a|b|...>`: an open list
                }
            } else if is_name(next) {
                set.push(next.to_string());
            }
        }
    }
    set.sort();
    set.dedup();
    (!set.is_empty()).then_some(set)
}

/// Read the command list from `crates/fjell-tools/src/main.rs`, or say why it cannot be read.
pub fn read_commands(main_rs: &str) -> Result<Commands, String> {
    let dispatched = crate::xtask_help::dispatched(main_rs);
    if dispatched.is_empty() {
        return Err(
            "read no subcommand from the dispatch, so every command a page shows would pass"
                .to_string(),
        );
    }
    let Some(i) = main_rs.find("fn usage() {") else {
        return Err(
            "found no `fn usage()` in the dispatch's file, so no subcommand list can be read"
                .to_string(),
        );
    };
    let usage = &main_rs[i..];
    if crate::xtask_help::listed(main_rs).is_empty() {
        return Err("read no entry from the `--help` list".to_string());
    }
    let mut subcommands = BTreeMap::new();
    for c in &dispatched {
        if let Some(s) = subcommands_of(usage, c) {
            subcommands.insert(c.clone(), s);
        }
    }
    Ok(Commands {
        dispatched,
        subcommands,
    })
}

/// Every `cargo xtask <command> [<subcommand>]` on one line: `(command, subcommand)`. A placeholder or a flag is not a command.
pub fn mentions(line: &str) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = line[from..].find(SCAN) {
        let start = from + at;
        let end = start + SCAN.len();
        from = end;
        if line[..start]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            continue;
        }
        let Some(rest) = line[end..].strip_prefix([' ', '\t']) else {
            continue;
        };
        let rest = rest.trim_start();
        let word = |s: &str| -> Option<(String, usize)> {
            let w: String = s
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
                .collect();
            if !is_name(&w) {
                return None;
            }
            // a word that runs into `<`, `=`, `/`, `.` or a letter of another kind is not a bare word
            let after = s[w.len()..].chars().next();
            let clean = match after {
                None => true,
                Some(c) => c.is_whitespace() || "`.,;:)\"'|]>*".contains(c),
            };
            clean.then_some((w.clone(), w.len()))
        };
        let Some((cmd, n)) = word(rest) else {
            continue;
        };
        let after = rest[n..].trim_start_matches([' ', '\t']);
        let sub = if rest[n..].starts_with([' ', '\t']) {
            word(after).map(|(s, _)| s)
        } else {
            None
        };
        out.push((cmd, sub));
    }
    out
}

/// `(path, text)` pages against the commands in `main_rs`.
pub fn judge(main_rs: &str, pages: &[(String, String)]) -> Result<String, Vec<String>> {
    let commands = read_commands(main_rs).map_err(|e| vec![format!("xtask-commands: {e}")])?;
    let mut problems = Vec::new();
    let (mut shown, mut with_sub, mut on_pages) = (0usize, 0usize, 0usize);
    for (path, text) in pages {
        let mut any = false;
        for (i, line) in text.lines().enumerate() {
            for (cmd, sub) in mentions(line) {
                shown += 1;
                any = true;
                if !commands.dispatched.contains(&cmd) {
                    problems.push(format!(
                        "{path}:{}: `cargo xtask {cmd}` -- the dispatch has no command `{cmd}`, so a reader who runs what this page shows is told it is not a command",
                        i + 1
                    ));
                    continue;
                }
                if let (Some(set), Some(s)) = (commands.subcommands.get(&cmd), &sub) {
                    with_sub += 1;
                    if !set.contains(s) {
                        problems.push(format!(
                            "{path}:{}: `cargo xtask {cmd} {s}` -- `--help` lists `{cmd}` with {}, not `{s}`",
                            i + 1,
                            set.iter().map(|w| format!("`{w}`")).collect::<Vec<_>>().join(", ")
                        ));
                    }
                }
            }
        }
        if any {
            on_pages += 1;
        }
    }
    if shown == 0 {
        problems.push(
            "xtask-commands: read no `cargo xtask <command>` from any page, so this check would pass on any text -- an assertion whose evidence it supplies itself; the pages were not read, or the form of a command changed".to_string(),
        );
    }
    if problems.is_empty() {
        Ok(format!(
            "xtask-commands: PASS ({shown} `cargo xtask` commands shown on {on_pages} of {} pages (docs/src outside history/, and both READMEs) all exist in the dispatch, {with_sub} of them with a subcommand that `--help` names. This does not check that a command does what the page says, and a command wrapped across two lines is read as its first word)",
            pages.len()
        ))
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: &str = r#"
    match args.first().map(String::as_str) {
        Some("build") => build(),
        Some("key") => key(),
        Some("disk") => disk(),
        Some("dev") => dev(),
        Some("qemu-negative") => qn(),
        Some("test-all") => t(),
        Some("fleet-demo") => f(),
    }
}

fn usage() {
    eprintln!(
        "Usage: cargo xtask <subcommand>

Build:
  build
  key <gen|show> [options]
  disk explain <image>
  dev run --svc <n> | dev lint <m> | dev log-check ...
  qemu-negative <capability|ipc|...>
  test-all [--no-qemu]
  fleet-demo <up|down|status>
"
    );
}
"#;

    fn pages(t: &str) -> Vec<(String, String)> {
        vec![("p.md".to_string(), t.to_string())]
    }

    #[test]
    fn the_subcommands_are_read_from_the_help_entries_that_name_them() {
        let c = read_commands(MAIN).unwrap();
        assert_eq!(c.subcommands["key"], vec!["gen", "show"]);
        assert_eq!(c.subcommands["disk"], vec!["explain"]);
        assert_eq!(c.subcommands["dev"], vec!["lint", "log-check", "run"]);
        assert_eq!(c.subcommands["fleet-demo"], vec!["down", "status", "up"]);
        // an open list, a flag and a bare command are not read as having subcommands
        for none in ["qemu-negative", "test-all", "build"] {
            assert!(!c.subcommands.contains_key(none), "{none}");
        }
    }

    #[test]
    fn a_command_that_exists_and_a_subcommand_that_exists_pass() {
        let t = "run `cargo xtask build` then\n```\ncargo xtask key gen --epoch 2\ncargo xtask fleet-demo up\n```\n";
        let r = judge(MAIN, &pages(t)).unwrap();
        assert!(r.contains("3 `cargo xtask` commands"), "{r}");
        assert!(
            r.contains("does not check that a command does what the page says"),
            "{r}"
        );
    }

    #[test]
    fn a_command_that_does_not_exist_is_red_naming_page_line_and_command() {
        let t = "intro\n\n```\ncargo xtask fleet status\n```\n";
        let e = judge(MAIN, &pages(t)).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].starts_with("p.md:4:") && e[0].contains("`cargo xtask fleet`"),
            "{e:?}"
        );
    }

    #[test]
    fn a_subcommand_that_does_not_exist_is_red_naming_page_line_and_command() {
        let t = "ok `cargo xtask key show`\nrevoke: `cargo xtask key revoke --key-id 1`\n";
        let e = judge(MAIN, &pages(t)).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].starts_with("p.md:2:")
                && e[0].contains("`cargo xtask key revoke`")
                && e[0].contains("`gen`, `show`"),
            "{e:?}"
        );
    }

    #[test]
    fn a_command_with_no_named_subcommands_is_not_judged_on_what_follows_it() {
        let t = "`cargo xtask test-all --no-qemu`, `cargo xtask qemu-negative store`, `cargo xtask build foo`\n";
        assert!(judge(MAIN, &pages(t)).is_ok());
    }

    #[test]
    fn a_placeholder_a_flag_and_a_word_inside_another_word_are_not_commands() {
        for t in [
            "cargo xtask <subcommand>",
            "cargo xtask --help",
            "cargo xtask",
            "`cargo xtask`.",
            "mycargo xtask nothing",
            "cargo xtask Nothing",
            "cargo xtask foo=bar",
            "cargo xtask foo/bar",
        ] {
            assert!(mentions(t).is_empty(), "{t}: {:?}", mentions(t));
        }
        assert_eq!(
            mentions("`cargo xtask build`."),
            vec![("build".to_string(), None)]
        );
        assert_eq!(
            mentions("cargo xtask key gen; then cargo xtask disk explain img"),
            vec![
                ("key".to_string(), Some("gen".to_string())),
                ("disk".to_string(), Some("explain".to_string()))
            ]
        );
    }

    #[test]
    fn an_unreadable_command_list_is_red_not_a_pass() {
        let t = "`cargo xtask build`\n";
        for bad in [
            "",
            "fn usage() {\n \"  build\"\n}\n",
            "match x { Some(\"build\") => 1 }\n",
        ] {
            let e = judge(bad, &pages(t)).unwrap_err();
            assert!(e[0].starts_with("xtask-commands:"), "{bad:?}: {e:?}");
        }
    }

    #[test]
    fn a_tree_that_shows_no_command_at_all_is_red_not_a_pass() {
        let e = judge(MAIN, &pages("no commands here\n")).unwrap_err();
        assert!(
            e[0].contains("read no `cargo xtask <command>` from any page"),
            "{e:?}"
        );
        assert!(judge(MAIN, &[]).is_err());
    }

    /// Each guard on its own: the fixtures below pass every *other* guard, so a guard that is removed is seen by its own message.
    #[test]
    fn each_reason_a_command_list_cannot_be_read_is_its_own_red() {
        let usage_ok = "fn usage() {\n    eprintln!(\n        \"Usage\n\n  build\n  key <gen|show>\n\"\n    );\n}\n";
        let arms_ok = "        Some(\"build\") => b(),\n        Some(\"key\") => k(),\n";
        // no arm in the dispatch, a good help list
        let e = read_commands(usage_ok).err().unwrap();
        assert!(e.contains("no subcommand from the dispatch"), "{e}");
        // arms, but no `fn usage()` at all
        let e = read_commands(arms_ok).err().unwrap();
        assert!(e.contains("no `fn usage()`"), "{e}");
        // arms and a `fn usage()` with no entry in it
        let e = read_commands(&format!(
            "{arms_ok}\nfn usage() {{\n    eprintln!(\"Usage\");\n}}\n"
        ))
        .err()
        .unwrap();
        assert!(e.contains("no entry from the `--help` list"), "{e}");
        // and the same arms with the good list read
        assert!(read_commands(&format!("{arms_ok}\n{usage_ok}")).is_ok());
    }

    /// An open list anywhere in a command's entries means nothing is judged for it, even if another entry names a word.
    #[test]
    fn an_open_list_in_any_entry_means_no_subcommand_of_that_command_is_judged() {
        let usage = "  thing <a|b|...> | thing c\n";
        assert_eq!(subcommands_of(usage, "thing"), None);
        let usage = "  thing <a|b> | thing c\n";
        assert_eq!(
            subcommands_of(usage, "thing"),
            Some(vec!["a".to_string(), "b".to_string(), "c".to_string()])
        );
    }
}
