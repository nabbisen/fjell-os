//! **One place decides which arguments a `cargo xtask` command may be given** (RFC-0.57-002 Amendment 6, criterion 22; closes E-196).
//!
//! `main` asks [`admit`] before the dispatch does any work, so a command cannot forget to. An argument a command does not know is refused
//! with exit **2** and "nothing was run"; `--help` and `-h` print the command's own usage and exit **0**. Until 0.57 each command read its own
//! arguments, and ten of them never did: `cargo xtask trust-report --help` rewrote `releases/trust-report.txt`, `host-bin-tests --help`
//! started the test build, and a mistyped flag to `build`, `qemu`, `callsite-audit` and others was lost without a word.
//!
//! A command's entry says which flags it has (and which of them take a value) and how many words that are not flags it takes. **A command
//! with no entry here is refused**, so a new command cannot be reached until it says what it accepts, and the host test takes its list of
//! commands from the dispatch in `main.rs`, so a command added there without an entry fails it.
//!
//! This is the *shape* of the command line. What a command does with a value it was given -- an unknown milestone name, a missing file -- stays
//! the command's, and many commands keep a stricter parser of their own behind this one.

/// A flag a command has, and whether it takes the next word as its value.
pub struct Flag {
    pub name: &'static str,
    pub value: bool,
}

const fn flag(name: &'static str) -> Flag {
    Flag { name, value: false }
}

const fn valued(name: &'static str) -> Flag {
    Flag { name, value: true }
}

/// What a command accepts.
pub struct Spec {
    pub name: &'static str,
    pub flags: &'static [Flag],
    /// The most words that are not flags (or flag values) it takes.
    pub positionals: usize,
}

const fn spec(name: &'static str, flags: &'static [Flag], positionals: usize) -> Spec {
    Spec {
        name,
        flags,
        positionals,
    }
}

/// Every command `main` dispatches. A test holds this equal to the dispatch.
pub const SPECS: &[Spec] = &[
    // Build and boot.
    spec("build-services", &[], 0),
    spec("build", &[], 0),
    spec("qemu", &[], 0),
    spec("qemu-run", &[valued("--profile"), flag("--no-build")], 1),
    spec("qemu-test", &[], 1),
    spec("qemu-negative", &[flag("--no-build")], 1),
    spec("list-negative-categories", &[], 0),
    spec("qemu-log-check", &[], 2),
    spec(
        "boot-loop",
        &[
            valued("--boots"),
            valued("--jobs"),
            valued("--drive-extra"),
            valued("--kernel"),
            valued("--out"),
        ],
        0,
    ),
    spec("disk", &[], 2),
    // `--measure` and `--svc` are options `dev run` has and refuses by name, with the reason; they are known here so that reason is the one said.
    spec(
        "dev",
        &[
            flag("--trace"),
            flag("--gdb"),
            flag("--measure"),
            flag("--svc"),
        ],
        3,
    ),
    // Tests, audits and proofs.
    spec("test-all", &[flag("--no-qemu")], 0),
    spec("host-lib-tests", &[], 0),
    spec("host-bin-tests", &[], 0),
    spec("host-check", &[], 0),
    spec("sdk-examples", &[], 0),
    spec(
        "bench",
        &[flag("--baseline"), flag("--check"), flag("--fast")],
        0,
    ),
    spec(
        "repro-check",
        &[
            flag("--skip-build"),
            flag("--record-baseline"),
            valued("--baseline"),
            valued("--build-cmd"),
        ],
        0,
    ),
    spec(
        "two-build-check",
        &[
            flag("--skip-build"),
            flag("--record-baseline"),
            valued("--baseline"),
            valued("--build-cmd"),
        ],
        0,
    ),
    spec("callsite-audit", &[], 0),
    spec("lint-allow-report", &[], 0),
    spec(
        "abi-snapshot",
        &[
            flag("--generate"),
            flag("--verify"),
            flag("--dump-members"),
            flag("--dump-enums"),
            valued("--snapshot"),
        ],
        0,
    ),
    spec("schema", &[], 2),
    spec("consistency-check", &[flag("--all")], 1),
    // RFC-0.57-011: the identifiers are the words of what must be true, so the most that one decision can cover is a whole page of them.
    spec("normative-accept", &[valued("--decision")], 200),
    spec("readiness-check", &[], 1),
    spec(
        "verus-check",
        &[
            flag("--candidate"),
            flag("--all-pilot"),
            flag("--release-required"),
        ],
        1,
    ),
    spec("verus-count", &[], 0),
    // Keys and signatures.
    spec(
        "sign-bundle",
        &[
            valued("--bundle"),
            valued("--key"),
            valued("--out"),
            // Refused by the command, by name and with the reason (RFC-0.57-010 A3).
            valued("--key-id"),
        ],
        0,
    ),
    spec(
        "verify-bundle-sig",
        &[valued("--bundle"), valued("--sig"), valued("--pubkey")],
        0,
    ),
    spec(
        "key",
        &[
            valued("--out"),
            valued("--in"),
            valued("--passphrase"),
            flag("--insecure-plaintext"),
        ],
        1,
    ),
    // Release.
    spec("rfc", &[flag("--dry-run")], 2),
    spec("release-rehearsal", &[], 0),
    spec(
        "release-preflight",
        &[flag("--dry-run"), valued("--main"), valued("--resolve")],
        1,
    ),
    spec("release-notes", &[], 1),
    spec("changelog", &[], 1),
    spec("package-release", &[], 0),
    spec(
        "trust-report",
        &[
            flag("--dry-run"),
            valued("--out"),
            flag("--verify"),
            valued("--report"),
            flag("--require-published"),
        ],
        0,
    ),
    spec(
        "evidence",
        &[
            valued("--rfc"),
            valued("--name"),
            valued("--instrumented"),
            valued("--run-dir"),
            valued("--source"),
            valued("--run-id"),
            valued("--profile"),
            valued("--commit"),
            valued("--command"),
            flag("--summary"),
        ],
        1,
    ),
];

/// What `main` does with a command line.
#[derive(Debug, PartialEq, Eq)]
pub enum Admission {
    /// Dispatch it.
    Run,
    /// Print this to standard output and exit 0. Nothing is run.
    Help(String),
    /// Print this to standard error and exit 2. Nothing is run.
    Refuse(String),
}

/// The lines of `usage` that are about `command`: those whose first word is its name.
fn usage_of(command: &str, usage: &str) -> String {
    let lines: Vec<&str> = usage
        .lines()
        .filter(|l| {
            l.strip_prefix("  ").is_some_and(|r| {
                !r.starts_with(' ') && r.split_whitespace().next() == Some(command)
            })
        })
        .collect();
    if lines.is_empty() {
        usage.to_string()
    } else {
        lines.join("\n")
    }
}

/// Decide, before anything runs. `args` is the command line after `cargo xtask`; `usage` is the text of `cargo xtask`'s own usage.
///
/// An empty command line, or a word that is not a command, is `Run`: `main`'s dispatch says so, and says it once.
pub fn admit(args: &[String], usage: &str) -> Admission {
    let Some(name) = args.first() else {
        return Admission::Run;
    };
    if name == "--help" || name == "-h" {
        return Admission::Help(usage.to_string());
    }
    let Some(spec) = SPECS.iter().find(|s| s.name == name) else {
        return Admission::Run;
    };
    let rest = &args[1..];
    let mut words = 0usize;
    let mut i = 0;
    while i < rest.len() {
        let a = rest[i].as_str();
        if a == "--help" || a == "-h" {
            return Admission::Help(usage_of(spec.name, usage));
        }
        if a.len() > 1 && a.starts_with('-') {
            match spec.flags.iter().find(|f| f.name == a) {
                Some(f) => {
                    if f.value {
                        // A flag whose value is missing is refused, and so is one followed by another of the command's flags:
                        // `trust-report --out` used to fall back to the default path, which is the release record.
                        i += 1;
                        let missing = match rest.get(i).map(String::as_str) {
                            None | Some("--help") | Some("-h") => true,
                            Some(v) => spec.flags.iter().any(|g| g.name == v),
                        };
                        if missing {
                            return Admission::Refuse(format!(
                                "{}: `{a}` needs a value; nothing was run\n{}",
                                spec.name,
                                usage_of(spec.name, usage)
                            ));
                        }
                    }
                }
                None => {
                    return Admission::Refuse(format!(
                        "{}: unknown argument `{a}`; nothing was run\n{}",
                        spec.name,
                        usage_of(spec.name, usage)
                    ));
                }
            }
        } else {
            words += 1;
            if words > spec.positionals {
                return Admission::Refuse(format!(
                    "{}: unexpected argument `{a}`; nothing was run\n{}",
                    spec.name,
                    usage_of(spec.name, usage)
                ));
            }
        }
        i += 1;
    }
    Admission::Run
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    const MAIN_RS: &str = include_str!("main.rs");

    /// The commands the dispatch has -- **read from the dispatch**, by the parser `xtask-help` holds the usage text equal to it with.
    fn dispatched() -> Vec<String> {
        fjell_consistency_check::xtask_help::dispatched(MAIN_RS)
    }

    /// Amendment 8, criterion 29: `--no-build` is an argument of the two commands that boot a profile, in either position, and of no other command that builds.
    #[test]
    fn no_build_is_admitted_by_the_two_commands_that_boot_a_profile_and_by_no_other() {
        for ok in [
            a(&["qemu-negative", "store", "--no-build"]),
            a(&["qemu-negative", "--no-build", "store"]),
            a(&["qemu-run", "--profile", "store", "--no-build"]),
            a(&["qemu-run", "store", "--no-build"]),
        ] {
            assert!(matches!(admit(&ok, "u"), Admission::Run), "{ok:?}");
        }
        for refused in [
            a(&["build", "--no-build"]),
            a(&["qemu-test", "m8", "--no-build"]),
            a(&["test-all", "--no-build"]),
        ] {
            assert!(
                matches!(admit(&refused, "u"), Admission::Refuse(_)),
                "{refused:?}"
            );
        }
    }

    #[test]
    fn the_dispatch_is_read_and_is_not_empty() {
        let d = dispatched();
        assert!(
            d.len() >= 30,
            "read only {} commands from the dispatch: {d:?}",
            d.len()
        );
        assert!(d.iter().any(|c| c == "trust-report"));
    }

    #[test]
    fn every_dispatched_command_has_a_spec_and_every_spec_is_dispatched() {
        let d = dispatched();
        let s: Vec<&str> = SPECS.iter().map(|s| s.name).collect();
        let missing: Vec<&String> = d.iter().filter(|c| !s.contains(&c.as_str())).collect();
        let stray: Vec<&&str> = s.iter().filter(|n| !d.iter().any(|c| c == **n)).collect();
        assert!(
            missing.is_empty(),
            "dispatched with no argument spec: {missing:?}"
        );
        assert!(
            stray.is_empty(),
            "a spec for a command the dispatch lacks: {stray:?}"
        );
        let mut names = s.clone();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), s.len(), "a command has two specs");
    }

    /// The list comes from the dispatch, not from `SPECS`: a command added to `main.rs` and not here fails the test above, and one added here
    /// and not to `main.rs` fails it too; this one runs every dispatched command through the gate.
    #[test]
    fn every_command_refuses_an_argument_it_does_not_know_with_nothing_run() {
        let usage = crate::USAGE;
        for c in dispatched() {
            let got = admit(&a(&[&c, "--definitely-not-a-flag"]), usage);
            assert!(
                matches!(&got, Admission::Refuse(m) if m.contains("nothing was run") && m.contains("--definitely-not-a-flag")),
                "`{c} --definitely-not-a-flag` was {got:?}"
            );
        }
    }

    #[test]
    fn every_command_answers_help_with_its_usage_and_runs_nothing() {
        let usage = crate::USAGE;
        for c in dispatched() {
            for flag in ["--help", "-h"] {
                let got = admit(&a(&[&c, flag]), usage);
                match &got {
                    Admission::Help(text) => {
                        assert!(
                            text.lines().any(|l| l
                                .strip_prefix("  ")
                                .is_some_and(|r| r.split_whitespace().next() == Some(c.as_str()))),
                            "`{c} {flag}` printed no line about {c}: {text}"
                        );
                    }
                    other => panic!("`{c} {flag}` was {other:?}"),
                }
            }
        }
    }

    #[test]
    fn a_command_that_takes_no_words_refuses_one() {
        for c in dispatched() {
            let spec = SPECS.iter().find(|s| s.name == c).unwrap();
            // One word more than the command takes.
            let words: Vec<String> = (0..=spec.positionals).map(|i| format!("w{i}")).collect();
            let mut argv = vec![c.as_str()];
            argv.extend(words.iter().map(String::as_str));
            let got = admit(&a(&argv), crate::USAGE);
            assert!(
                matches!(got, Admission::Refuse(_)),
                "`{c}` takes {} word(s) and was given {}",
                spec.positionals,
                words.len()
            );
        }
    }

    #[test]
    fn the_commands_that_never_read_their_arguments_now_refuse_them() {
        // E-196's list. Each would have run, and trust-report would have written the release record.
        for c in [
            "trust-report",
            "host-bin-tests",
            "build",
            "build-services",
            "host-lib-tests",
            "host-check",
            "sdk-examples",
            "package-release",
            "callsite-audit",
            "lint-allow-report",
            "list-negative-categories",
            "qemu",
        ] {
            assert!(
                matches!(
                    admit(&a(&[c, "--dryrun"]), crate::USAGE),
                    Admission::Refuse(_)
                ),
                "{c} --dryrun"
            );
            assert!(
                matches!(admit(&a(&[c, "--help"]), crate::USAGE), Admission::Help(_)),
                "{c} --help"
            );
        }
    }

    #[test]
    fn a_flag_and_its_value_are_not_mistaken_for_an_unknown_argument() {
        let u = crate::USAGE;
        assert_eq!(admit(&a(&["trust-report", "--dry-run"]), u), Admission::Run);
        assert_eq!(
            admit(&a(&["trust-report", "--dry-run", "--out", "x.txt"]), u),
            Admission::Run
        );
        // A value may start with a dash, if it is not one of the command's own flags.
        assert_eq!(
            admit(&a(&["boot-loop", "--drive-extra", "-x"]), u),
            Admission::Run
        );
        assert_eq!(admit(&a(&["test-all", "--no-qemu"]), u), Admission::Run);
        assert_eq!(admit(&a(&["qemu-test", "m8"]), u), Admission::Run);
        assert_eq!(
            admit(&a(&["qemu-log-check", "log", "MARK"]), u),
            Admission::Run
        );
    }

    /// Every flag that takes a value, of every command: with none it is refused, and so it is when the next word is a flag of the command.
    /// `trust-report --out` read as "no `--out`" and wrote the default path, `releases/trust-report.txt`.
    #[test]
    fn a_flag_with_its_value_missing_is_refused() {
        let u = crate::USAGE;
        let mut asked = 0;
        for s in SPECS {
            for f in s.flags.iter().filter(|f| f.value) {
                asked += 1;
                for line in [
                    a(&[s.name, f.name]),
                    a(&[s.name, f.name, f.name]),
                    a(&[s.name, f.name, "--help"]),
                ] {
                    let got = admit(&line, u);
                    assert!(
                        matches!(&got, Admission::Refuse(m) if m.contains("needs a value")),
                        "{line:?} was {got:?}"
                    );
                }
            }
        }
        assert!(asked > 0);
        assert!(matches!(
            admit(&a(&["trust-report", "--out", "--dry-run"]), u),
            Admission::Refuse(_)
        ));
    }

    #[test]
    fn the_typo_that_overwrote_the_release_record_is_refused() {
        let got = admit(&a(&["trust-report", "--dryrun"]), crate::USAGE);
        assert!(matches!(got, Admission::Refuse(m) if m.contains("--dryrun")));
    }

    #[test]
    fn a_word_that_is_not_a_command_and_an_empty_line_are_left_to_the_dispatch() {
        assert_eq!(
            admit(&a(&["no-such-command", "--x"]), crate::USAGE),
            Admission::Run
        );
        assert_eq!(admit(&[], crate::USAGE), Admission::Run);
    }

    #[test]
    fn the_help_of_a_command_is_its_lines_and_not_the_whole_list() {
        let Admission::Help(text) = admit(&a(&["disk", "--help"]), crate::USAGE) else {
            panic!()
        };
        assert!(text.contains("disk explain"), "{text}");
        assert!(!text.contains("build-services"), "{text}");
    }
}
