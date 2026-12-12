//! RFC-0.56-002 D4: **one definition of `run-info.txt`**, the provenance a run records about itself, written by two writers.
//!
//! `qemu_run::run_profile` has written this file beside every QEMU run since RFC-0.27-004 R3, and `evidence promote --run-dir` reads it
//! (`a missing field is a refusal to promote, not a guess`). A `test-all` run directory (`tests/runs/<id>/`) had none -- so the promotion
//! tool would have refused the one thing D4 promotes, the run summary §6 of the trust report cites. `test_all` now writes it too, **through
//! the same type**: not a second shape written beside the first (the review of RFC-0.56-001 ruled that), and not a copy of the format
//! string that could drift from it.
//!
//! The shape is the existing one, in its existing order, byte for byte (a test holds the bytes):
//!
//! ```text
//! run_id = <id>
//! profile = <profile, or `test-all`>
//! commit_sha = <HEAD at run time>
//! tree_dirty_at_run_time = <true|false>
//! emulator = <what QEMU reported, or why none ran>
//! command = <what was run>
//! ```
//!
//! **A commit sha without `tree_dirty_at_run_time` is false precision**: a clean-looking sha for a tree that was not that sha. So the two
//! travel together, and the dirty bit **fails safe** -- if `git status` cannot be run it is `true`, never a silent clean.

use std::process::Command;

/// What a run recorded about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunInfo {
    pub run_id: String,
    /// A QEMU profile's name, or `test-all` for the runner that executes every tier.
    pub profile: String,
    pub commit_sha: String,
    pub tree_dirty_at_run_time: bool,
    pub emulator: String,
    pub command: String,
}

impl RunInfo {
    /// The file's text. **The one place the shape is written.**
    pub fn render(&self) -> String {
        format!(
            "run_id = {}\nprofile = {}\ncommit_sha = {}\ntree_dirty_at_run_time = {}\nemulator = {}\ncommand = {}\n",
            self.run_id,
            self.profile,
            self.commit_sha,
            self.tree_dirty_at_run_time,
            self.emulator,
            self.command
        )
    }

    /// Read a `run-info.txt`. `None` when a **required** field is missing (`run_id`, `profile`, `commit_sha`, `command`): a missing field
    /// is a refusal, not a guess. `emulator` and `tree_dirty_at_run_time` are optional **in what is read** because every file written before
    /// they existed lacks them; they come back as `None`, and whoever needs them (a promotion of a summary needs the dirty bit) says so.
    pub fn parse(src: &str) -> Option<Parsed> {
        let (mut run_id, mut profile, mut commit_sha, mut command) = (None, None, None, None);
        let (mut emulator, mut dirty) = (None, None);
        for line in src.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim().to_string());
            match k {
                "run_id" => run_id = Some(v),
                "profile" => profile = Some(v),
                "commit_sha" => commit_sha = Some(v),
                "command" => command = Some(v),
                "emulator" => emulator = Some(v),
                "tree_dirty_at_run_time" => dirty = Some(v),
                _ => {}
            }
        }
        Some(Parsed {
            run_id: run_id?,
            profile: profile?,
            commit_sha: commit_sha?,
            command: command?,
            emulator,
            tree_dirty_at_run_time: dirty.and_then(|d| d.parse().ok()),
        })
    }
}

/// A `run-info.txt` as read: the required fields, and the two that older files lack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    pub run_id: String,
    pub profile: String,
    pub commit_sha: String,
    pub command: String,
    pub emulator: Option<String>,
    /// `None` for a file that predates the field **or** whose value is not `true`/`false`.
    pub tree_dirty_at_run_time: Option<bool>,
}

/// `HEAD`'s sha, or `unknown` (which `evidence promote` treats as inconclusive, never as an ancestor).
pub fn git_head_sha() -> String {
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

/// Whether any tracked file differs from `HEAD` at run time -- the mechanical proxy for "was this build instrumented" (RFC-0.27-004 D3).
/// Not proof by itself, so `evidence promote` still requires a human `--instrumented` answer. **Fails safe**: if `git status` cannot be
/// run it reports dirty rather than silently claiming a clean tree.
pub fn git_tree_dirty() -> bool {
    Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=no"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| !o.stdout.is_empty())
        .unwrap_or(true)
}

/// The emulator that produced a run's boot evidence, as it reports itself (`v1-limitations.md` row 20), or `unknown`.
pub fn emulator_version() -> String {
    Command::new("qemu-system-riscv64")
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .next()
                .map(|l| l.trim().to_string())
        })
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> RunInfo {
        RunInfo {
            run_id: "20261209-101500".into(),
            profile: "boot-control".into(),
            commit_sha: "abc123".into(),
            tree_dirty_at_run_time: false,
            emulator: "QEMU emulator version 9.2.0".into(),
            command: "qemu-system-riscv64 -machine virt".into(),
        }
    }

    /// The shape is **the existing one**: these are the bytes `qemu_run` wrote before the type existed, so moving the writer behind
    /// `RunInfo` did not move the file every promoted run was read from.
    #[test]
    fn the_rendered_bytes_are_the_shape_qemu_run_has_always_written() {
        assert_eq!(
            sample().render(),
            "run_id = 20261209-101500\nprofile = boot-control\ncommit_sha = abc123\ntree_dirty_at_run_time = false\nemulator = QEMU emulator version 9.2.0\ncommand = qemu-system-riscv64 -machine virt\n"
        );
    }

    #[test]
    fn what_is_written_is_what_is_read_including_the_dirty_bit() {
        for dirty in [false, true] {
            let i = RunInfo {
                tree_dirty_at_run_time: dirty,
                ..sample()
            };
            let p = RunInfo::parse(&i.render()).unwrap();
            assert_eq!(p.tree_dirty_at_run_time, Some(dirty));
            assert_eq!(
                (p.run_id, p.profile, p.commit_sha, p.command, p.emulator),
                (
                    i.run_id,
                    i.profile,
                    i.commit_sha,
                    i.command,
                    Some(i.emulator)
                )
            );
        }
    }

    /// A required field missing is a refusal -- each of the four, one at a time -- and the two optional fields missing is not: it reads as
    /// `None`, which is how a file from before the field existed looks.
    #[test]
    fn a_missing_required_field_is_a_refusal_and_a_missing_optional_one_is_none() {
        let full = sample().render();
        for key in ["run_id", "profile", "commit_sha", "command"] {
            let without: String = full
                .lines()
                .filter(|l| !l.starts_with(&format!("{key} =")))
                .map(|l| format!("{l}\n"))
                .collect();
            assert!(RunInfo::parse(&without).is_none(), "{key}");
        }
        let old: String = full
            .lines()
            .filter(|l| !l.starts_with("emulator") && !l.starts_with("tree_dirty"))
            .map(|l| format!("{l}\n"))
            .collect();
        let p = RunInfo::parse(&old).unwrap();
        assert_eq!((p.emulator, p.tree_dirty_at_run_time), (None, None));
    }

    /// A dirty bit that is neither `true` nor `false` is read as absent, not as clean.
    #[test]
    fn an_unreadable_dirty_bit_is_not_a_clean_one() {
        let src = sample().render().replace("= false", "= maybe");
        assert_eq!(RunInfo::parse(&src).unwrap().tree_dirty_at_run_time, None);
    }
}
