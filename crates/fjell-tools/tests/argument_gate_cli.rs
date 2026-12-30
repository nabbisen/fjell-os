//! RFC-0.57-002 Amendment 6, criterion 22 (E-196): **every `cargo xtask` command refuses an argument it does not know, with exit 2 and before it
//! does any work, and answers `--help` with its usage and exit 0** -- through the real binary, so a `main` that stopped asking `cli::admit` first
//! fails here, which the unit tests of `cli` cannot see.
//!
//! The list of commands is **the dispatch's**, read from `src/main.rs` by the parser `xtask-help` uses, so a command added there is run through
//! this test the day it is added.
//!
//! **Safe to run even when it is broken.** Each command runs in a fresh, empty directory with an empty environment: if the gate were missing, the
//! command would find no workspace, no `cargo`, no `qemu` and nothing to overwrite, and fail; the test then fails on the exit code, and the
//! directory is checked to be still empty. (The repository's `releases/trust-report.txt` is out of reach.)

use std::path::PathBuf;
use std::process::Command;

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fjell-arg-gate-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("a scratch directory");
    d
}

fn run(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_fjell-tools"))
        .current_dir(dir)
        .env_clear()
        .env("PATH", "")
        .args(args)
        .output()
        .expect("fjell-tools")
}

fn commands() -> Vec<String> {
    let main_rs = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs"),
    )
    .expect("src/main.rs");
    let d = fjell_consistency_check::xtask_help::dispatched(&main_rs);
    assert!(
        d.len() >= 30,
        "read only {} commands from the dispatch",
        d.len()
    );
    d
}

#[test]
fn every_command_refuses_an_unknown_argument_with_exit_2_and_writes_nothing() {
    let dir = scratch("refuse");
    for c in commands() {
        let o = run(&dir, &[&c, "--definitely-not-a-flag"]);
        let said = String::from_utf8_lossy(&o.stderr);
        assert_eq!(
            o.status.code(),
            Some(2),
            "`{c} --definitely-not-a-flag` exited {:?}: {said}",
            o.status.code()
        );
        assert!(said.contains("nothing was run"), "`{c}`: {said}");
    }
    let left: Vec<_> = std::fs::read_dir(&dir).unwrap().collect();
    assert!(left.is_empty(), "a refused command left {left:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_command_answers_help_with_its_usage_and_exit_0_and_writes_nothing() {
    let dir = scratch("help");
    for c in commands() {
        for flag in ["--help", "-h"] {
            let o = run(&dir, &[&c, flag]);
            let out = String::from_utf8_lossy(&o.stdout);
            assert_eq!(
                o.status.code(),
                Some(0),
                "`{c} {flag}` exited {:?}: {}",
                o.status.code(),
                String::from_utf8_lossy(&o.stderr)
            );
            assert!(
                out.lines().any(|l| l.trim_start().starts_with(c.as_str())),
                "`{c} {flag}` printed no line about {c}: {out}"
            );
        }
    }
    let left: Vec<_> = std::fs::read_dir(&dir).unwrap().collect();
    assert!(
        left.is_empty(),
        "a command asked for its usage left {left:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
