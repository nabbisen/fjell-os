//! RFC-0.27-004 R2: `cargo xtask evidence promote`.
//!
//! Copies one QEMU serial log into `tests/evidence/<rfc-id>/<name>.log` and
//! writes its D2/D3 provenance to a sidecar
//! `tests/evidence/<rfc-id>/<name>.provenance.txt`. Promotion is a
//! deliberate act with required arguments (D1) — there is no default path,
//! no default `--instrumented` answer, and no code path that reaches this
//! from `test-all` or `release-rehearsal`.
//!
//! Two source shapes for a log (a third, `--summary`, copies a `test-all` run's `summary.json` to `tests/evidence/test-all/<run-id>.summary.json`, RFC-0.56-002):
//!
//!   - `--run-dir <dir>` — a directory `qemu_run::run_profile` wrote (R3):
//!     `run_id`, `profile`, `commit_sha` and `command` are read from its
//!     `run-info.txt` rather than re-typed, because that file recorded them
//!     at the one moment they were true. `--instrumented` is still always
//!     required from the human promoting it (D3: the dirty-tree bit alone
//!     is a proxy, not an answer).
//!   - `--source <log-file>` with `--run-id`, `--profile`, `--commit`, and
//!     `--command` all supplied explicitly — for a log produced before this
//!     tooling existed (R6's historical reconciliation), which has no
//!     `run-info.txt` to read. Nothing is inferred or defaulted here either;
//!     a missing field is a refusal to promote, not a guess.
//!
//! `--instrumented <text>` is mandatory in every shape. Write the literal
//! `none` for a clean build, or a description of what existed and that it
//! is gone. There is no flag that promotes without answering this, and the
//! command the trust report prints carries a placeholder the tool refuses
//! by name -- the answer is the cutter's, never pasted in.

use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

struct PromoteArgs {
    run_dir: Option<String>,
    source: Option<String>,
    run_id: Option<String>,
    profile: Option<String>,
    commit: Option<String>,
    command: Option<String>,
    rfc: Option<String>,
    name: Option<String>,
    instrumented: Option<String>,
    /// RFC-0.56-002 D4: promote the run directory's `summary.json` (a `test-all` run) instead of its `serial.log`.
    summary: bool,
}

fn parse_args(args: &[String]) -> PromoteArgs {
    let mut a = PromoteArgs {
        run_dir: None,
        source: None,
        run_id: None,
        profile: None,
        commit: None,
        command: None,
        rfc: None,
        name: None,
        instrumented: None,
        summary: false,
    };
    let mut i = 0;
    while i < args.len() {
        let val = |i: usize| args.get(i + 1).cloned();
        match args[i].as_str() {
            "--run-dir" => a.run_dir = val(i),
            "--source" => a.source = val(i),
            "--run-id" => a.run_id = val(i),
            "--profile" => a.profile = val(i),
            "--commit" => a.commit = val(i),
            "--command" => a.command = val(i),
            "--rfc" => a.rfc = val(i),
            "--name" => a.name = val(i),
            "--instrumented" => a.instrumented = val(i),
            "--summary" => a.summary = true,
            _ => {}
        }
        i += 1;
    }
    a
}

pub fn cmd_evidence(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("promote") => cmd_promote(&args[1..]),
        _ => {
            eprintln!(
                "Usage: cargo xtask evidence promote --rfc <id> --name <name> \
                 --instrumented <none|description> \
                 (--run-dir <tests/qemu/artifacts/<profile>/runs/<run-id>> \
                 | --source <log> --run-id <id> --profile <name> --commit <sha> --command <cmd>)\n       \
                 cargo xtask evidence promote --summary --run-dir <tests/runs/<run-id>> \
                 --instrumented <none|description>"
            );
            ExitCode::FAILURE
        }
    }
}

fn cmd_promote(args: &[String]) -> ExitCode {
    let a = parse_args(args);
    match promote_at(Path::new("."), &a, observe_toolchain, check_ancestor) {
        Ok(msg) => {
            println!("{msg}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("[xtask] evidence promote: {e}");
            ExitCode::FAILURE
        }
    }
}

/// RFC-0.30-003 D1/D2: the toolchain observed at promotion time, not `rust-toolchain.toml`'s declared channel (see
/// `fjell_consistency_check::toolchain`). A failed observation refuses the promotion rather than recording a guess.
fn observe_toolchain() -> Option<String> {
    fjell_consistency_check::toolchain::observe().map(|o| o.format_line())
}

/// What the promotion reads about the run it promotes, whichever shape it came in.
struct Source {
    file: std::path::PathBuf,
    run_id: String,
    profile: String,
    commit_sha: String,
    command: String,
    emulator: Option<String>,
    /// `None` for a run recorded before the field existed, and always for the historical `--source` shape.
    dirty: Option<bool>,
}

/// Where a promoted `test-all` run summary goes: `tests/evidence/test-all/<run-id>.summary.json` and `<run-id>.provenance.txt` beside it.
/// The directory is the **kind** of artefact, not an RFC id, because a release's run summary evidences a release.
pub const SUMMARY_DIR: &str = "test-all";

/// What the printed command carries in the place of the `--instrumented` answer. **It is not an answer and the tool refuses it by name**, so
/// pasting the printed line produces a message that names the decision, never a sidecar asserting "none" that nobody chose (RFC-0.56-002
/// round 3, R3-1: README "no default `--instrumented` answer"). It has no shell metacharacters on purpose: `<none|description>` pasted into a
/// shell is a redirect and a pipe, and the cutter would meet the shell's error and not ours.
pub const INSTRUMENTED_PLACEHOLDER: &str = "DECIDE-none-or-describe";

/// The command that publishes a `test-all` run's summary, **complete except for the one answer only the cutter has** -- the one definition,
/// printed by the trust report and parsed by a test, so what the report tells the cut operator to type is what the tool accepts *in shape*
/// (RFC-0.56-002 round 2: it once printed a command that failed with `--rfc <id> is required`, and a test held the failing text in place).
pub fn promote_summary_command(run: &str) -> String {
    format!(
        "cargo xtask evidence promote --summary --run-dir tests/runs/{run} --instrumented {INSTRUMENTED_PLACEHOLDER}"
    )
}

const PREDATES: &str = "unknown (predates this field; not recoverable)";

/// The promotion, with the destination root, the toolchain observation and the ancestry check **injected**, so each refusal is a test and
/// not only a message (RFC-0.56-002 §2.5: promotion refuses a run directory with no `run-info.txt`; one with it is promoted).
///
/// `Ok` is the line to print; `Err` is the refusal. Nothing is written before the last refusal that can happen without writing.
fn promote_at(
    root: &Path,
    a: &PromoteArgs,
    observe: fn() -> Option<String>,
    ancestor: fn(&str) -> AncestorCheck,
) -> Result<String, String> {
    // A log is promoted *for an RFC that cites it*, so it needs that RFC's id and a name. A run summary evidences a **release**, not an RFC (RFC-0.56-002
    // round 2): it has no honest RFC id, and `--rfc 0.56.0` would be a false label in a flag named `--rfc`. So `--summary` takes neither, and the
    // copy's place is fixed by the run it is a copy of.
    if a.summary && (a.rfc.is_some() || a.name.is_some()) {
        return Err(format!(
            "--summary places the copy at {SUMMARY_DIR}/<run-id>.summary.json, named by the run; --rfc and --name belong to a log promoted for an RFC and do not apply"
        ));
    }
    let log_target = if a.summary {
        None
    } else {
        Some((
            a.rfc.as_deref().ok_or("--rfc <id> is required")?,
            a.name.as_deref().ok_or("--name <name> is required")?,
        ))
    };
    let instrumented = a.instrumented.as_deref().ok_or(
        "--instrumented <none|description> is required — D3: an instrumented build must say so, and there is no default answer",
    )?;
    if instrumented.trim().is_empty() {
        return Err("--instrumented must not be empty".into());
    }
    if instrumented.trim() == INSTRUMENTED_PLACEHOLDER {
        return Err(format!(
            "--instrumented {INSTRUMENTED_PLACEHOLDER} is the placeholder the trust report prints, not an answer. Decide it: `none` if the run was of an unmodified build, or a description of what was instrumented and that it is gone (D3: an instrumented build must say so, and there is no default answer). Nothing was promoted"
        ));
    }

    let src = if let Some(run_dir) = &a.run_dir {
        let run_dir = Path::new(run_dir);
        let info_src = fs::read_to_string(run_dir.join("run-info.txt")).map_err(|_| {
            format!(
                "cannot read {}/run-info.txt — a run that recorded no provenance is not promoted (a missing field is a refusal, not a guess)",
                run_dir.display()
            )
        })?;
        let info = crate::run_info::RunInfo::parse(&info_src).ok_or_else(|| {
            format!(
                "{}/run-info.txt is missing a required field",
                run_dir.display()
            )
        })?;
        Source {
            file: run_dir.join(if a.summary {
                "summary.json"
            } else {
                "serial.log"
            }),
            run_id: info.run_id,
            profile: info.profile,
            commit_sha: info.commit_sha,
            command: info.command,
            emulator: info.emulator,
            dirty: info.tree_dirty_at_run_time,
        }
    } else if a.summary {
        return Err("--summary promotes a `test-all` run directory and needs --run-dir: its identity and provenance are read from the run's own run-info.txt, and nothing is inferred for a summary".into());
    } else {
        let (Some(source), Some(run_id), Some(profile), Some(commit), Some(command)) = (
            a.source.clone(),
            a.run_id.clone(),
            a.profile.clone(),
            a.commit.clone(),
            a.command.clone(),
        ) else {
            return Err("--source requires --run-id, --profile, --commit, and --command all supplied explicitly — nothing is inferred for a historical log".into());
        };
        // `--source` is the historical-log shape, and this module infers nothing for one: there is no `run-info.txt` to read an emulator or a
        // dirty bit from and no flag to supply them, so each is recorded as unrecoverable rather than guessed.
        Source {
            file: std::path::PathBuf::from(source),
            run_id,
            profile,
            commit_sha: commit,
            command,
            emulator: None,
            dirty: None,
        }
    };

    if !src.file.exists() {
        return Err(format!("source {} does not exist", src.file.display()));
    }

    if a.summary {
        // RFC-0.56-002 D4. Three refusals, each of a way the promoted copy could name a run it is not.
        if src.profile != "test-all" {
            return Err(format!(
                "{}'s run-info.txt names profile {:?}, not `test-all`: `--summary` promotes a full-runner run's summary.json",
                a.run_dir.as_deref().unwrap_or(""),
                src.profile
            ));
        }
        if src.dirty.is_none() {
            return Err("the run-info.txt carries no readable `tree_dirty_at_run_time`: a summary is not promoted under a commit sha alone, which would name a tree that may not have been that sha".into());
        }
        let dir_name = a
            .run_dir
            .as_deref()
            .and_then(|d| Path::new(d).file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if dir_name != src.run_id {
            return Err(format!(
                "the run directory is named {dir_name:?} and its run-info.txt says run {:?}: a copied directory, which is not promoted",
                src.run_id
            ));
        }
        let text = fs::read_to_string(&src.file)
            .map_err(|e| format!("cannot read {}: {e}", src.file.display()))?;
        match crate::run_summary::parse(&text) {
            Ok(crate::run_summary::Parsed::Current(sum)) if sum.run == src.run_id => {}
            Ok(crate::run_summary::Parsed::Current(sum)) => {
                return Err(format!(
                    "{} says it is run {:?} and the run-info.txt beside it says run {:?}: not promoted",
                    src.file.display(),
                    sum.run,
                    src.run_id
                ));
            }
            Ok(crate::run_summary::Parsed::PreSchema(_)) => {
                return Err(format!(
                    "{} is a pre-schema summary (it declares no run and no tier set): a published copy is a current-schema one",
                    src.file.display()
                ));
            }
            Err(r) => {
                return Err(format!(
                    "{} is not a readable summary: {r}",
                    src.file.display()
                ));
            }
        }
    }

    let toolchain = observe().ok_or(
        "cannot observe the toolchain (`rustc -vV` failed) — refusing to promote without it",
    )?;
    // Say so rather than guess when promoting a run recorded before the field existed.
    let emulator = src.emulator.clone().unwrap_or_else(|| PREDATES.into());
    let dirty = src
        .dirty
        .map(|d| d.to_string())
        .unwrap_or_else(|| PREDATES.into());

    match ancestor(&src.commit_sha) {
        AncestorCheck::Ancestor => {}
        AncestorCheck::NotAncestor => {
            return Err(format!(
                "commit {:?} is not an ancestor of HEAD — refusing to promote",
                src.commit_sha
            ));
        }
        AncestorCheck::Inconclusive(reason) => {
            eprintln!(
                "[xtask] evidence promote: WARNING — could not verify commit {:?} is an ancestor of HEAD ({reason}). Promoting anyway; the `evidence` subcheck will re-verify this from a full clone.",
                src.commit_sha
            );
        }
    }

    let (dir_key, name) = log_target.unwrap_or((SUMMARY_DIR, src.run_id.as_str()));
    let dest_dir = root.join("tests/evidence").join(dir_key);
    fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("cannot create {}: {e}", dest_dir.display()))?;
    let ext = if a.summary { "summary.json" } else { "log" };
    let dest_file = dest_dir.join(format!("{name}.{ext}"));
    let dest_prov = dest_dir.join(format!("{name}.provenance.txt"));

    fs::copy(&src.file, &dest_file).map_err(|e| {
        format!(
            "cannot copy {} to {}: {e}",
            src.file.display(),
            dest_file.display()
        )
    })?;
    let provenance = format!(
        "run_id = {}\nprofile = {}\ncommit_sha = {}\ntree_dirty_at_run_time = {dirty}\ncommand = {}\nemulator = {emulator}\ninstrumented = {instrumented}\ntoolchain = {toolchain}\n",
        src.run_id, src.profile, src.commit_sha, src.command
    );
    fs::write(&dest_prov, provenance.as_bytes())
        .map_err(|e| format!("cannot write {}: {e}", dest_prov.display()))?;

    Ok(format!(
        "[xtask] promoted {} -> {} (provenance: {})",
        src.file.display(),
        dest_file.display(),
        dest_prov.display()
    ))
}

enum AncestorCheck {
    Ancestor,
    NotAncestor,
    Inconclusive(String),
}

/// Is `sha` an ancestor of `HEAD`? This is the one place in this project's
/// tooling that shells out to `git` for a repository-graph question rather
/// than reading committed files — a deliberate, narrow exception to the
/// convention `errata_tracking`'s design note states (no subcheck shells
/// out to git, so behaviour is identical in a full clone, a shallow clone,
/// or an exported tarball). "Is this exact commit object reachable from
/// HEAD" has no git-free proxy: there is no committed file recording every
/// commit that was ever HEAD, unlike "has this version shipped" (which
/// `errata_tracking` answers from `releases/*.md` instead).
/// On a **shallow clone**, this can report `Inconclusive` for a genuinely
/// valid historical sha whose object was never fetched — a real limitation,
/// disclosed rather than silently producing a false FAIL.
fn check_ancestor(sha: &str) -> AncestorCheck {
    if sha == "unknown" || sha.is_empty() {
        return AncestorCheck::Inconclusive("no commit sha recorded".into());
    }
    let exists = Command::new("git")
        .args(["cat-file", "-e", &format!("{sha}^{{commit}}")])
        .output();
    match exists {
        Ok(o) if o.status.success() => {}
        Ok(_) => {
            return AncestorCheck::Inconclusive(
                "commit object not present locally — possibly a shallow clone".into(),
            );
        }
        Err(e) => return AncestorCheck::Inconclusive(format!("git unavailable: {e}")),
    }
    match Command::new("git")
        .args(["merge-base", "--is-ancestor", sha, "HEAD"])
        .status()
    {
        Ok(s) if s.success() => AncestorCheck::Ancestor,
        Ok(_) => AncestorCheck::NotAncestor,
        Err(e) => AncestorCheck::Inconclusive(format!("git unavailable: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run_info::RunInfo;
    use crate::run_summary::{Row, Summary};

    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("fjell-evidence-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn tc() -> Option<String> {
        Some("toolchain = test".into())
    }
    fn anc(_: &str) -> AncestorCheck {
        AncestorCheck::Ancestor
    }

    fn row(id: &str) -> Row {
        Row {
            id: id.into(),
            label: id.into(),
            passed: true,
            duration_ms: 1,
            log: format!("{id}.log"),
            skip_note: None,
            not_gated_reason: None,
        }
    }

    const RUN: &str = "20261209-101500";

    /// A `tests/runs/<RUN>/`-shaped directory under `root`: `summary.json`, and a `run-info.txt` unless `info` is `None`.
    fn run_dir(root: &Path, info: Option<RunInfo>, summary_run: &str) -> std::path::PathBuf {
        let d = root.join("runs").join(RUN);
        fs::create_dir_all(&d).unwrap();
        let ids: Vec<String> = ["a", "b"].iter().map(|s| s.to_string()).collect();
        let s = Summary::new(
            summary_run,
            ids.clone(),
            ids.iter().map(|i| row(i)).collect(),
        );
        fs::write(d.join("summary.json"), s.to_json()).unwrap();
        fs::write(d.join("serial.log"), "log text\n").unwrap();
        if let Some(i) = info {
            fs::write(d.join("run-info.txt"), i.render()).unwrap();
        }
        d
    }

    fn info(profile: &str) -> RunInfo {
        RunInfo {
            run_id: RUN.into(),
            profile: profile.into(),
            commit_sha: "abc123".into(),
            tree_dirty_at_run_time: false,
            emulator: "QEMU test".into(),
            command: "cargo xtask test-all".into(),
        }
    }

    fn args(dir: &Path, summary: bool) -> PromoteArgs {
        let mut a = parse_args(&[]);
        a.run_dir = Some(dir.to_string_lossy().to_string());
        if !summary {
            a.rfc = Some("RFC-0.99-001".into());
            a.name = Some("the-run".into());
        }
        a.instrumented = Some("none".into());
        a.summary = summary;
        a
    }

    /// **Required demonstration 5, both halves.** A run directory with no `run-info.txt` is refused -- and nothing is written -- and the
    /// same directory with one is promoted. The two are one directory, so the file is what moved the answer.
    #[test]
    fn promotion_refuses_a_run_directory_with_no_run_info_and_promotes_the_same_one_with_it() {
        let root = scratch("refuse");
        let d = run_dir(&root, None, RUN);
        for summary in [true, false] {
            let e = promote_at(&root, &args(&d, summary), tc, anc).unwrap_err();
            assert!(
                e.contains("run-info.txt") && e.contains("not promoted"),
                "{e}"
            );
        }
        assert!(
            !root.join("tests/evidence").exists(),
            "a refusal writes nothing"
        );
        fs::write(d.join("run-info.txt"), info("test-all").render()).unwrap();
        let ok = promote_at(&root, &args(&d, true), tc, anc).unwrap();
        assert!(ok.contains("test-all/20261209-101500.summary.json"), "{ok}");
        let dest = root.join("tests/evidence/test-all");
        let prov = fs::read_to_string(dest.join("20261209-101500.provenance.txt")).unwrap();
        assert!(
            prov.contains("run_id = 20261209-101500\n")
                && prov.contains("profile = test-all\n")
                && prov.contains("tree_dirty_at_run_time = false\n")
                && prov.contains("instrumented = none\n"),
            "{prov}"
        );
        // byte-for-byte the run's summary, and the published copy reads back through its own reader
        assert_eq!(
            fs::read(dest.join("20261209-101500.summary.json")).unwrap(),
            fs::read(d.join("summary.json")).unwrap()
        );
        let read = crate::run_summary::read_published(
            &fs::read_to_string(dest.join("20261209-101500.summary.json")).unwrap(),
            &prov,
        )
        .unwrap();
        assert_eq!(read.summary.run, RUN);
        let _ = fs::remove_dir_all(&root);
    }

    /// Each way a promoted summary could name a run it is not, refused by name, with the promotion otherwise valid (so the refusal is the
    /// one under test): another profile, no dirty bit, a copied directory, a summary of another run, a pre-schema file, no run directory.
    #[test]
    fn a_summary_that_would_name_a_run_it_is_not_is_not_promoted() {
        let root = scratch("identity");
        let cases: [(&str, Option<RunInfo>, &str, &str); 3] = [
            (
                "not test-all",
                Some(info("boot-control")),
                RUN,
                "not `test-all`",
            ),
            (
                "summary of another run",
                Some(info("test-all")),
                "20990101-000000",
                "not promoted",
            ),
            (
                "copied directory",
                Some(RunInfo {
                    run_id: "20990101-000000".into(),
                    ..info("test-all")
                }),
                "20990101-000000",
                "a copied directory",
            ),
        ];
        for (tag, i, summary_run, want) in cases {
            let d = run_dir(&root, i, summary_run);
            let e = promote_at(&root, &args(&d, true), tc, anc).unwrap_err();
            assert!(e.contains(want), "{tag}: {e}");
        }
        // no dirty bit: a run-info from before the field
        let d = run_dir(&root, None, RUN);
        let old: String = info("test-all")
            .render()
            .lines()
            .filter(|l| !l.starts_with("tree_dirty"))
            .map(|l| format!("{l}\n"))
            .collect();
        fs::write(d.join("run-info.txt"), old).unwrap();
        let e = promote_at(&root, &args(&d, true), tc, anc).unwrap_err();
        assert!(e.contains("tree_dirty_at_run_time"), "{e}");
        // a pre-schema summary
        fs::write(d.join("run-info.txt"), info("test-all").render()).unwrap();
        fs::write(
            d.join("summary.json"),
            r#"[{"id":"a","label":"a","passed":true,"duration_ms":1,"log":"a.log"}]"#,
        )
        .unwrap();
        let e = promote_at(&root, &args(&d, true), tc, anc).unwrap_err();
        assert!(e.contains("pre-schema"), "{e}");
        // `--summary` with no run directory
        let mut a = parse_args(&[]);
        a.summary = true;
        a.instrumented = Some("none".into());
        a.source = Some("x".into());
        assert!(
            promote_at(&root, &a, tc, anc)
                .unwrap_err()
                .contains("needs --run-dir")
        );
        assert!(!root.join("tests/evidence").exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// The log shape is unchanged by the summary shape: a serial log promotes from a run directory as before, now with the dirty bit; a
    /// commit that is not an ancestor is still refused; and an unobservable toolchain still refuses.
    #[test]
    fn a_log_still_promotes_and_the_old_refusals_still_hold() {
        let root = scratch("log");
        let d = run_dir(&root, Some(info("boot-control")), RUN);
        let ok = promote_at(&root, &args(&d, false), tc, anc).unwrap();
        assert!(ok.contains("the-run.log"), "{ok}");
        let dest = root.join("tests/evidence/RFC-0.99-001");
        assert_eq!(
            fs::read_to_string(dest.join("the-run.log")).unwrap(),
            "log text\n"
        );
        let prov = fs::read_to_string(dest.join("the-run.provenance.txt")).unwrap();
        assert!(
            prov.contains("tree_dirty_at_run_time = false\n")
                && prov.contains("profile = boot-control\n"),
            "{prov}"
        );
        let e =
            promote_at(&root, &args(&d, false), tc, |_| AncestorCheck::NotAncestor).unwrap_err();
        assert!(e.contains("not an ancestor"), "{e}");
        let e = promote_at(&root, &args(&d, false), || None, anc).unwrap_err();
        assert!(e.contains("toolchain"), "{e}");
        let mut a = args(&d, false);
        a.instrumented = None;
        assert!(
            promote_at(&root, &a, tc, anc)
                .unwrap_err()
                .contains("--instrumented")
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// RFC-0.56-002 round 2 (R2-3): a run summary evidences a release, not an RFC, so `--summary` is complete **without** `--rfc` and `--name`, puts
    /// the copy at `tests/evidence/test-all/<run-id>.summary.json`, and **refuses** the two flags rather than accepting a false label.
    #[test]
    fn a_summary_is_promoted_without_an_rfc_id_and_refuses_the_flags_that_would_label_it_with_one()
    {
        let root = scratch("no-rfc");
        let d = run_dir(&root, Some(info("test-all")), RUN);
        // exactly the arguments the trust report prints, and nothing else
        let mut printed = parse_args(&[
            "--summary".to_string(),
            "--run-dir".to_string(),
            d.to_string_lossy().to_string(),
            "--instrumented".to_string(),
            "none".to_string(),
        ]);
        assert!(printed.rfc.is_none() && printed.name.is_none());
        promote_at(&root, &printed, tc, anc).unwrap();
        assert!(
            root.join("tests/evidence/test-all/20261209-101500.summary.json")
                .is_file()
        );
        assert!(
            root.join("tests/evidence/test-all/20261209-101500.provenance.txt")
                .is_file()
        );
        for (what, rfc, name) in [("--rfc", Some("0.56.0"), None), ("--name", None, Some("x"))] {
            printed.rfc = rfc.map(String::from);
            printed.name = name.map(String::from);
            let e = promote_at(&root, &printed, tc, anc).unwrap_err();
            assert!(
                e.contains("--rfc and --name") && e.contains("do not apply"),
                "{what}: {e}"
            );
        }
        // and a log still needs both: the old refusals are unchanged
        let mut log = args(&d, false);
        log.rfc = None;
        assert!(
            promote_at(&root, &log, tc, anc)
                .unwrap_err()
                .contains("--rfc <id> is required")
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// **The printed command is run.** The words after `evidence promote` in what the report prints are parsed exactly as the tool parses its
    /// argv and promoted -- with only the run directory pointed at a scratch copy of the run -- so a printed command that errors cannot be held
    /// in place by a test asserting its text.
    #[test]
    fn the_command_the_report_prints_has_the_tools_shape_and_cannot_assert_an_answer_nobody_chose()
    {
        let printed = promote_summary_command(RUN);
        let argv: Vec<String> = printed
            .split_once("evidence promote ")
            .expect("it is an `evidence promote` command")
            .1
            .split_whitespace()
            .map(String::from)
            .collect();
        let mut a = parse_args(&argv);
        assert!(a.summary && a.rfc.is_none() && a.name.is_none());
        assert_eq!(
            a.run_dir.as_deref(),
            Some(format!("tests/runs/{RUN}").as_str())
        );
        let root = scratch("printed");
        let d = run_dir(&root, Some(info("test-all")), RUN);
        a.run_dir = Some(d.to_string_lossy().to_string());
        // R3-1: pasted as printed, it is refused by name and writes nothing -- the one thing it carries is not an answer
        assert_eq!(a.instrumented.as_deref(), Some(INSTRUMENTED_PLACEHOLDER));
        let e = promote_at(&root, &a, tc, anc).unwrap_err();
        assert!(
            e.contains("not an answer") && e.contains("Nothing was promoted"),
            "{e}"
        );
        assert!(
            !root.join("tests/evidence").exists(),
            "a refused paste wrote something"
        );
        // control: the same printed command with only the answer supplied is accepted, for `none` and for a description alike
        for answer in ["none", "a debug counter in svc-init, since removed"] {
            a.instrumented = Some(answer.into());
            let ok = promote_at(&root, &a, tc, anc).unwrap();
            assert!(ok.contains("test-all/20261209-101500.summary.json"), "{ok}");
            let prov = fs::read_to_string(
                root.join("tests/evidence/test-all/20261209-101500.provenance.txt"),
            )
            .unwrap();
            assert!(
                prov.contains(&format!("instrumented = {answer}\n")),
                "{prov}"
            );
            let _ = fs::remove_dir_all(root.join("tests/evidence"));
        }
        let _ = fs::remove_dir_all(&root);
    }
}
