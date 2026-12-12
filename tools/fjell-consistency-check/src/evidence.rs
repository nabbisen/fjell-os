//! RFC-0.27-004: the `evidence` subcheck (Gate 12's 10th subcheck).
//!
//! `tests/evidence/` is the one place this project deliberately commits a
//! QEMU **serial log** (R1). Every `serial.log` and every per-run directory
//! elsewhere stays gitignored and overwritable exactly as before.
//!
//! *Corrected 2026-09-10: this comment used to say "everything else under
//! `tests/qemu/artifacts/` and `tests/runs/` stays gitignored", which is
//! wrong about the first of the two and misled a reader into proposing a
//! `.gitignore` rule for it. `tests/runs/` is ignored wholesale;
//! `tests/qemu/artifacts/` is **not** — `.gitignore` ignores only
//! `*/runs/` under it (plus `*.log` globally), and the per-profile
//! `expected-markers.txt`, `qemu-command.txt` and `result-summary.txt` are
//! tracked for all 18 gated profiles and, in `.gitignore`'s own words,
//! "must stay tracked".*
//! Direction A and B, same shape as `errata-tracking`'s two directions:
//!
//!   - **A** — every citation of a `tests/evidence/...` path, in any
//!     tracked `.md` file, resolves to a file that exists and carries
//!     well-formed provenance (a `.provenance.txt` sidecar with `run_id`,
//!     `profile`, `commit_sha`, `command`, `instrumented` all present),
//!     whose `commit_sha` is a real ancestor of `HEAD`.
//!   - **B** — every `.log` file under `tests/evidence/` is cited by at
//!     least one tracked `.md` file. An uncited file is either a document
//!     deleted without its evidence, or a promotion made for no reason —
//!     both are drift, and B is what stops this directory becoming the
//!     landfill `tests/runs/` already is (handoff §3).
//!
//! ## The one place this tool shells out to git, and why
//!
//! Every other subcheck in this crate reads only committed files — see
//! `errata_tracking`'s design note on the same question — so behaviour is
//! identical in a full clone, a shallow clone, or an exported tarball.
//! "Is this exact commit object an ancestor of `HEAD`" has no such
//! git-free answer: unlike "has this version shipped" (which
//! `errata_tracking` answers from `releases/*.md` instead),
//! there is no committed file recording every commit that was ever `HEAD`.
//! This check shells out to `git cat-file` and `git merge-base
//! --is-ancestor` — a deliberate, narrow exception, disclosed here rather
//! than silently breaking the stated convention.
//!
//! **Known limitation, disclosed rather than silently wrong:** on a
//! **shallow clone**, this can report a genuinely valid historical sha as
//! unverifiable, because the commit object itself was never fetched. That
//! is a false FAIL, not a false PASS — this check never reports a
//! fabricated sha as valid, but it can refuse to vouch for a real one on
//! an incomplete clone. See the handoff's own instruction (§R5.4) to say
//! so in writing rather than drop the check.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const EVIDENCE_DIR: &str = "tests/evidence";
// RFC-0.30-003 R2: `toolchain` added. All seven files that existed before
// this field were backfilled with an honest `unknown (predates this
// field; not recoverable)` value (D2 — a guessed real version would be a
// worse record than admitting it cannot be recovered), so the field is
// required unconditionally rather than exempting pre-existing files —
// one rule, no legacy carve-out for the checker to special-case.
const REQUIRED_PROVENANCE_FIELDS: &[&str] = &[
    "run_id",
    "profile",
    "commit_sha",
    // RFC-0.56-002 round 2 (R2-2): a commit sha without whether the tree was that sha is false precision. Required unconditionally, as
    // `toolchain` was: the seven files that predate it carry the honest `unknown (predates this field; not recoverable)` -- one rule,
    // no legacy carve-out.
    "tree_dirty_at_run_time",
    "command",
    "instrumented",
    "toolchain",
];

const NAME: &str = "evidence";

/// The committed trust report, whose `Published copy: <path>` line cites the promoted run summary (RFC-0.56-002 D4).
const TRUST_REPORT: &str = "releases/trust-report.txt";

pub fn check() -> ExitCode {
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    if let Err(e) = crate::doc_links::repo_markdown(&mut files) {
        eprintln!("{NAME}: FAIL — cannot walk repository tree: {e}");
        return ExitCode::FAILURE;
    }
    // RFC-0.56-002 round 2: the trust report is a tracked **`.txt`**, not markdown, and it is where a promoted run summary is cited (its
    // `Published copy:` line). `repo_markdown` does not return it, so it is read here: without this a summary cited only by the report would
    // be an orphan the day it is promoted, and the instruction to promote it would end in a red gate.
    if let Ok(report) = fs::read_to_string(TRUST_REPORT) {
        files.push((PathBuf::from(TRUST_REPORT), report));
    }
    let docs: Vec<(&Path, &str)> = files
        .iter()
        .map(|(p, c)| (p.as_path(), c.as_str()))
        .collect();

    let mut evidence_logs = Vec::new();
    if let Err(e) = walk_evidence_logs(Path::new(EVIDENCE_DIR), &mut evidence_logs) {
        eprintln!("{NAME}: FAIL — cannot walk {EVIDENCE_DIR}: {e}");
        return ExitCode::FAILURE;
    }

    let repository_url = match crate::citation::repository_url() {
        Ok(u) => u,
        Err(e) => {
            eprintln!("{NAME}: FAIL — {e}");
            return ExitCode::FAILURE;
        }
    };
    run_check_with(
        &docs,
        &evidence_logs,
        EVIDENCE_DIR,
        &repository_url,
        check_ancestor_real,
    )
}

/// A promoted artefact's path without the suffix its provenance sidecar is named from: `x.log` and (RFC-0.56-002 D4) `x.summary.json` are
/// the two kinds `evidence promote` writes, each with `x.provenance.txt` beside it. `None` for the sidecar itself and for anything else.
fn promoted_stem(path: &str) -> Option<&str> {
    path.strip_suffix(".log")
        .or_else(|| path.strip_suffix(".summary.json"))
}

/// Every promoted artefact (`.log`, and `.summary.json` from RFC-0.56-002 D4) under `tests/evidence/`, repo-root-relative, forward
/// slashed. Sidecars (`.provenance.txt`) and `README.md` are not evidence
/// files themselves and are not subject to direction B.
fn walk_evidence_logs(dir: &Path, out: &mut Vec<String>) -> std::io::Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            walk_evidence_logs(&path, out)?;
        } else {
            let shown = path.to_string_lossy().replace('\\', "/");
            if promoted_stem(&shown).is_some() {
                out.push(shown);
            }
        }
    }
    Ok(())
}

/// Same bracket-scan `[label](url)` extractor as `doc_links::extract_links`
/// — duplicated per this crate's own established convention (see
/// `standards_mapping::extract_evidence_paths`'s doc-comment for the same
/// call made there).
fn extract_links(src: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut i = 0;
    while i < src.len() {
        if src.as_bytes()[i] == b'[' {
            if let Some(close_bracket) = src[i..].find(']') {
                let after = i + close_bracket + 1;
                if src.as_bytes().get(after) == Some(&b'(') {
                    if let Some(close_paren_rel) = src[after..].find(')') {
                        let inner = &src[after + 1..after + close_paren_rel];
                        let url = inner.split_whitespace().next().unwrap_or("");
                        links.push(url.to_string());
                        i = after + close_paren_rel + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    links
}

fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[derive(Debug, PartialEq, Eq)]
enum AncestorResult {
    Ancestor,
    NotAncestor,
    Inconclusive(String),
}

/// The real, git-shelling implementation — kept behind a function pointer
/// so `run_check` can be tested with a synthetic answer, the same
/// separation `syscall_surface` and friends use to keep `run_check` pure.
fn check_ancestor_real(sha: &str) -> AncestorResult {
    if sha.is_empty() {
        return AncestorResult::Inconclusive("empty commit_sha".into());
    }
    match Command::new("git")
        .args(["cat-file", "-e", &format!("{sha}^{{commit}}")])
        .output()
    {
        Ok(o) if o.status.success() => {}
        Ok(_) => {
            return AncestorResult::Inconclusive(
                "commit object not present locally — possibly a shallow clone".into(),
            );
        }
        Err(e) => return AncestorResult::Inconclusive(format!("git unavailable: {e}")),
    }
    match Command::new("git")
        .args(["merge-base", "--is-ancestor", sha, "HEAD"])
        .status()
    {
        Ok(s) if s.success() => AncestorResult::Ancestor,
        Ok(_) => AncestorResult::NotAncestor,
        Err(e) => AncestorResult::Inconclusive(format!("git unavailable: {e}")),
    }
}

fn parse_provenance(src: &str) -> std::collections::BTreeMap<String, String> {
    src.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

/// Core comparison, pure in its inputs (`ancestor_check` is injected so
/// tests never shell out to git for a synthetic sha; `evidence_prefix` lets
/// tests sandbox against a temp directory instead of the real
/// `tests/evidence`). `docs` is every tracked markdown file; `evidence_logs`
/// is every real `.log` path found under `evidence_prefix`.
#[cfg(test)]
fn run_check(
    docs: &[(&Path, &str)],
    evidence_logs: &[String],
    evidence_prefix: &str,
    ancestor_check: fn(&str) -> AncestorResult,
) -> ExitCode {
    run_check_with(
        docs,
        evidence_logs,
        evidence_prefix,
        crate::citation::TEST_REPOSITORY_URL,
        ancestor_check,
    )
}

/// As [`run_check`], with the repository URL a citation may use (RFC-0.33-004 D4):
/// `{url}/blob/main/tests/evidence/…` is the path `tests/evidence/…`, checked
/// exactly as a relative citation to it is.
fn run_check_with(
    docs: &[(&Path, &str)],
    evidence_logs: &[String],
    evidence_prefix: &str,
    repository_url: &str,
    ancestor_check: fn(&str) -> AncestorResult,
) -> ExitCode {
    use crate::citation::{Citation, classify};
    let mut problems: Vec<String> = Vec::new();
    let mut cited: BTreeSet<String> = BTreeSet::new();
    let mut citations_checked = 0usize;
    let prefix_slash = format!("{evidence_prefix}/");

    // Direction A. **Two ways a document cites a promoted artefact**, one check for both: a markdown link into `tests/evidence/`, and
    // (RFC-0.56-002 D6) an `evidence:<rfc-id>/<name>:<LINE>` citation in an `**Evidence:**` header line, which `rfc-evidence` resolves to a
    // line of the log and this subcheck holds to the log's provenance and ancestry -- so a log cited that way is neither unattested nor an orphan.
    let mut targets: Vec<(String, String)> = Vec::new(); // (citing file, resolved path)
    for (path, content) in docs {
        let dir = path.parent().unwrap_or(Path::new("."));
        let file_label = path.to_string_lossy().replace('\\', "/");
        let file_label = file_label
            .strip_prefix("./")
            .unwrap_or(&file_label)
            .to_string();
        for link in extract_links(content) {
            let resolved = match classify(&link, repository_url) {
                Citation::Relative(rel) => {
                    let target = rel.split('#').next().unwrap_or(rel);
                    normalise(&dir.join(target))
                }
                Citation::Repository(path) => normalise(Path::new(&path)),
                // A foreign URL cannot point into the evidence directory.
                Citation::Foreign(_) => continue,
            };
            let resolved_str = resolved.to_string_lossy().replace('\\', "/");
            if resolved_str.starts_with(&prefix_slash) {
                targets.push((file_label.clone(), resolved_str));
            }
        }
        // `Published copy: <path> (...)` -- the trust report's citation of a promoted summary, as `trust_report.rs` writes it.
        for line in content.lines() {
            if let Some(rest) = line.trim_start().strip_prefix("Published copy: ")
                && let Some(p) = rest.split_whitespace().next()
                && p.starts_with(&prefix_slash)
            {
                targets.push((file_label.clone(), p.to_string()));
            }
        }
        if let Ok(Some(field)) = fjell_consistency_check::rfc_evidence::evidence_field(content)
            && let Ok(cs) = fjell_consistency_check::rfc_evidence::parse_citations(&field)
        {
            for c in cs {
                if let fjell_consistency_check::rfc_evidence::Citation::Evidence {
                    rfc, name, ..
                } = c
                {
                    targets.push((
                        file_label.clone(),
                        format!("{evidence_prefix}/{rfc}/{name}.log"),
                    ));
                }
            }
        }
    }
    for (file_label, resolved_str) in &targets {
        let resolved = Path::new(resolved_str);
        cited.insert(resolved_str.clone());
        citations_checked += 1;

        if !resolved.exists() {
            problems.push(format!(
                "{file_label}: cites {resolved_str:?}, which does not exist"
            ));
            continue;
        }
        let Some(stem) = promoted_stem(resolved_str) else {
            continue; // a citation of the directory itself, or a provenance file directly
        };
        let prov_path = PathBuf::from(stem.to_string() + ".provenance.txt");
        let Ok(prov_src) = fs::read_to_string(&prov_path) else {
            problems.push(format!(
                "{file_label}: cites {resolved_str:?}, which has no provenance sidecar ({})",
                prov_path.display()
            ));
            continue;
        };
        let fields = parse_provenance(&prov_src);
        let missing: Vec<&str> = REQUIRED_PROVENANCE_FIELDS
            .iter()
            .filter(|f| !fields.contains_key(**f))
            .copied()
            .collect();
        if !missing.is_empty() {
            problems.push(format!(
                "{file_label}: {resolved_str:?}'s provenance is missing field(s) {missing:?}"
            ));
            continue;
        }
        let sha = &fields["commit_sha"];
        match ancestor_check(sha) {
            AncestorResult::Ancestor => {}
            AncestorResult::NotAncestor => {
                problems.push(format!(
                    "{file_label}: {resolved_str:?}'s provenance names commit {sha:?}, which is NOT an ancestor of HEAD"
                ));
            }
            AncestorResult::Inconclusive(reason) => {
                problems.push(format!(
                    "{file_label}: {resolved_str:?}'s provenance commit {sha:?} could not be verified as an ancestor of HEAD ({reason})"
                ));
            }
        }
    }

    // Direction B.
    for log in evidence_logs {
        if !cited.contains(log) {
            problems.push(format!(
                "{log}: orphaned — not cited by any tracked document"
            ));
        }
    }

    if problems.is_empty() {
        println!(
            "evidence: PASS ({citations_checked} citation(s) checked, {} evidence file(s), 0 orphans)",
            evidence_logs.len()
        );
        ExitCode::SUCCESS
    } else {
        eprintln!("evidence: FAIL");
        for p in &problems {
            eprintln!("  {p}");
        }
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn always_ancestor(_: &str) -> AncestorResult {
        AncestorResult::Ancestor
    }
    fn always_not_ancestor(_: &str) -> AncestorResult {
        AncestorResult::NotAncestor
    }

    fn write_evidence(dir: &Path, rfc: &str, name: &str, log: &str, provenance: Option<&str>) {
        let d = dir.join(rfc);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(format!("{name}.log")), log).unwrap();
        if let Some(p) = provenance {
            fs::write(d.join(format!("{name}.provenance.txt")), p).unwrap();
        }
    }

    fn full_provenance() -> String {
        "run_id = 20260101-000000\nprofile = smoke-m8\ncommit_sha = deadbeef\ntree_dirty_at_run_time = false\ncommand = cargo xtask qemu-test m8\ninstrumented = none\ntoolchain = 1.91.1 / ed61e7d7e / x86_64-unknown-linux-gnu / LLVM 21.1.2\n".to_string()
    }

    /// Isolated temp dir per test so `tests/evidence/` on the real
    /// checkout is never touched by the test suite itself.
    fn tmp_evidence_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fjell-evidence-subcheck-test-{tag}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn well_formed_citation_with_valid_provenance_passes() {
        let dir = tmp_evidence_dir("wellformed");
        write_evidence(&dir, "RFC-1", "x", "log body", Some(&full_provenance()));
        let evidence_dir_str = dir.to_string_lossy().replace('\\', "/");
        let doc_content = format!("[x]({evidence_dir_str}/RFC-1/x.log)");
        let docs = [(Path::new("some/doc.md"), doc_content.as_str())];
        let logs = vec![format!("{evidence_dir_str}/RFC-1/x.log")];
        assert_eq!(
            run_check(&docs, &logs, &evidence_dir_str, always_ancestor),
            ExitCode::SUCCESS
        );
    }

    /// Required demonstration 1: a citation to a missing evidence file.
    #[test]
    fn citation_to_missing_file_fails_naming_both() {
        let dir = tmp_evidence_dir("missingfile");
        let evidence_dir_str = dir.to_string_lossy().replace('\\', "/");
        let doc_content = format!("[x]({evidence_dir_str}/RFC-1/gone.log)");
        let docs = [(Path::new("some/doc.md"), doc_content.as_str())];
        let result = run_check(&docs, &[], &evidence_dir_str, always_ancestor);
        assert_eq!(result, ExitCode::FAILURE);
    }

    /// Required demonstration 2: an evidence file with no provenance.
    #[test]
    fn evidence_file_with_no_provenance_fails() {
        let dir = tmp_evidence_dir("noprov");
        write_evidence(&dir, "RFC-1", "x", "log body", None);
        let evidence_dir_str = dir.to_string_lossy().replace('\\', "/");
        let doc_content = format!("[x]({evidence_dir_str}/RFC-1/x.log)");
        let docs = [(Path::new("some/doc.md"), doc_content.as_str())];
        let logs = vec![format!("{evidence_dir_str}/RFC-1/x.log")];
        assert_eq!(
            run_check(&docs, &logs, &evidence_dir_str, always_ancestor),
            ExitCode::FAILURE
        );
    }

    /// Required demonstration 3: an orphan evidence file.
    #[test]
    fn orphan_evidence_file_fails() {
        let dir = tmp_evidence_dir("orphan");
        write_evidence(&dir, "RFC-1", "x", "log body", Some(&full_provenance()));
        let evidence_dir_str = dir.to_string_lossy().replace('\\', "/");
        let logs = vec![format!("{evidence_dir_str}/RFC-1/x.log")];
        // No document cites it.
        let docs: [(&Path, &str); 0] = [];
        assert_eq!(
            run_check(&docs, &logs, &evidence_dir_str, always_ancestor),
            ExitCode::FAILURE
        );
    }

    /// Required demonstration 4 — the one that matters: provenance naming
    /// a commit sha that is not an ancestor of HEAD.
    #[test]
    fn provenance_naming_a_non_ancestor_commit_fails() {
        let dir = tmp_evidence_dir("nonancestor");
        write_evidence(&dir, "RFC-1", "x", "log body", Some(&full_provenance()));
        let evidence_dir_str = dir.to_string_lossy().replace('\\', "/");
        let doc_content = format!("[x]({evidence_dir_str}/RFC-1/x.log)");
        let docs = [(Path::new("some/doc.md"), doc_content.as_str())];
        let logs = vec![format!("{evidence_dir_str}/RFC-1/x.log")];
        assert_eq!(
            run_check(&docs, &logs, &evidence_dir_str, always_not_ancestor),
            ExitCode::FAILURE
        );
    }

    #[test]
    fn missing_provenance_field_fails_naming_it() {
        let dir = tmp_evidence_dir("missingfield2");
        write_evidence(
            &dir,
            "RFC-1",
            "x",
            "log body",
            Some("run_id = 1\nprofile = m8\n"),
        );
        let evidence_dir_str = dir.to_string_lossy().replace('\\', "/");
        let doc_content = format!("[x]({evidence_dir_str}/RFC-1/x.log)");
        let docs = [(Path::new("some/doc.md"), doc_content.as_str())];
        let logs = vec![format!("{evidence_dir_str}/RFC-1/x.log")];
        assert_eq!(
            run_check(&docs, &logs, &evidence_dir_str, always_ancestor),
            ExitCode::FAILURE
        );
    }

    #[test]
    fn citation_outside_tests_evidence_is_ignored() {
        let docs = [(
            Path::new("some/doc.md"),
            "[x](../docs/src/security/threat-model-v1.md)",
        )];
        assert_eq!(
            run_check(&docs, &[], "tests/evidence", always_ancestor),
            ExitCode::SUCCESS
        );
    }

    #[test]
    fn extracts_links() {
        assert_eq!(
            extract_links("see [a](b/c.log) and [d](e.md)"),
            vec!["b/c.log".to_string(), "e.md".to_string()]
        );
    }

    // ── RFC-0.33-004 D4 / E-052: a citation may be a repository URL ──────────

    /// A log cited *only* by URL is cited: the orphan direction counts it, and the
    /// citation direction checks it exists and has its provenance sidecar, exactly
    /// as it does for a relative link.
    #[test]
    fn a_log_cited_by_repository_url_is_checked_and_not_an_orphan() {
        let dir = tmp_evidence_dir("url_cite");
        write_evidence(&dir, "RFC-X", "a", "log", Some(&full_provenance()));
        let evidence_dir_str = dir.to_string_lossy().replace('\\', "/");
        let url = format!(
            "{}/blob/main/{evidence_dir_str}/RFC-X/a.log",
            crate::citation::TEST_REPOSITORY_URL
        );
        let doc = format!("[e]({url})");
        let docs = [(Path::new("./doc.md"), doc.as_str())];
        let logs = [format!("{evidence_dir_str}/RFC-X/a.log")];
        assert_eq!(
            run_check(&docs, &logs, &evidence_dir_str, always_ancestor),
            ExitCode::SUCCESS
        );
        // and with no document citing it, it is an orphan (the control)
        assert_eq!(
            run_check(&[], &logs, &evidence_dir_str, always_ancestor),
            ExitCode::FAILURE
        );
    }

    #[test]
    fn a_repository_url_to_a_missing_evidence_file_is_refused() {
        let dir = tmp_evidence_dir("url_missing");
        let evidence_dir_str = dir.to_string_lossy().replace('\\', "/");
        let url = format!(
            "{}/blob/main/{evidence_dir_str}/RFC-X/gone.log",
            crate::citation::TEST_REPOSITORY_URL
        );
        let doc = format!("[e]({url})");
        let docs = [(Path::new("./doc.md"), doc.as_str())];
        assert_eq!(
            run_check(&docs, &[], &evidence_dir_str, always_ancestor),
            ExitCode::FAILURE
        );
    }

    // ── RFC-0.56-002 D4: a promoted run summary is evidence of the same kind as a promoted log ──────────────────────────────────

    fn write_summary(dir: &Path, rfc: &str, name: &str, provenance: Option<&str>) {
        let d = dir.join(rfc);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(format!("{name}.summary.json")), "{}").unwrap();
        if let Some(p) = provenance {
            fs::write(d.join(format!("{name}.provenance.txt")), p).unwrap();
        }
    }

    /// The walk finds a promoted summary, and not its sidecar or the README: so direction B can orphan-check it.
    #[test]
    fn the_walk_finds_summaries_beside_logs_and_not_sidecars() {
        let dir = tmp_evidence_dir("walk-summary");
        write_evidence(&dir, "RFC-1", "a", "x", Some(&full_provenance()));
        write_summary(&dir, "RFC-1", "b", Some(&full_provenance()));
        fs::write(dir.join("README.md"), "r").unwrap();
        let mut found = Vec::new();
        walk_evidence_logs(&dir, &mut found).unwrap();
        found.sort();
        let tail = |p: &String| p.rsplit('/').next().unwrap().to_string();
        assert_eq!(
            found.iter().map(tail).collect::<Vec<_>>(),
            ["a.log", "b.summary.json"]
        );
    }

    #[test]
    fn a_cited_summary_with_valid_provenance_passes_and_one_without_fails_and_an_uncited_one_is_an_orphan()
     {
        let dir = tmp_evidence_dir("summary");
        write_summary(&dir, "RFC-1", "ok", Some(&full_provenance()));
        write_summary(&dir, "RFC-1", "bare", None);
        let d = dir.to_string_lossy().replace('\\', "/");
        let cite = |n: &str| format!("[x]({d}/RFC-1/{n}.summary.json)");
        let listed = |n: &str| format!("{d}/RFC-1/{n}.summary.json");

        let doc = cite("ok");
        let docs = [(Path::new("some/doc.md"), doc.as_str())];
        assert_eq!(
            run_check(&docs, &[listed("ok")], &d, always_ancestor),
            ExitCode::SUCCESS
        );
        // the same file, its commit not an ancestor: refused -- the provenance is read, not only the file's presence
        assert_eq!(
            run_check(&docs, &[listed("ok")], &d, always_not_ancestor),
            ExitCode::FAILURE
        );

        let doc = cite("bare");
        let docs = [(Path::new("some/doc.md"), doc.as_str())];
        assert_eq!(
            run_check(&docs, &[listed("bare")], &d, always_ancestor),
            ExitCode::FAILURE
        );

        // uncited: direction B
        assert_eq!(
            run_check(&[], &[listed("ok")], &d, always_ancestor),
            ExitCode::FAILURE
        );
    }

    /// RFC-0.56-002 D6: an `evidence:` citation in an RFC's `**Evidence:**` header counts as a citation of the promoted log -- the log is not an
    /// orphan, its provenance is read, and a citation of a log that is not there is a problem naming it.
    #[test]
    fn an_evidence_header_citation_holds_the_log_to_its_provenance_and_is_not_an_orphan() {
        let dir = tmp_evidence_dir("header-cite");
        write_evidence(&dir, "RFC-1", "x", "a line\n", Some(&full_provenance()));
        let d = dir.to_string_lossy().replace('\\', "/");
        let rfc =
            "# RFC\n\n**Status:** Implemented\n**Evidence:** evidence:RFC-1/x:a line\n\n## s\n";
        let docs = [(Path::new("rfcs/done/RFC-9.md"), rfc)];
        let logs = vec![format!("{d}/RFC-1/x.log")];
        assert_eq!(
            run_check(&docs, &logs, &d, always_ancestor),
            ExitCode::SUCCESS
        );
        // the same citation with a commit that is not an ancestor: the log's provenance was read
        assert_eq!(
            run_check(&docs, &logs, &d, always_not_ancestor),
            ExitCode::FAILURE
        );
        // the same log with no citation at all is an orphan (control: it is the citation that clears direction B)
        assert_eq!(
            run_check(&[], &logs, &d, always_ancestor),
            ExitCode::FAILURE
        );
        // a citation of a log nobody promoted
        let gone = "# RFC\n\n**Evidence:** evidence:RFC-1/gone:a line\n\n## s\n";
        let docs = [(Path::new("rfcs/done/RFC-9.md"), gone)];
        assert_eq!(
            run_check(&docs, &logs, &d, always_ancestor),
            ExitCode::FAILURE
        );
    }

    /// RFC-0.56-002 round 2: a sidecar with every field *but* `tree_dirty_at_run_time` is refused, naming it -- so a later promotion path
    /// that omits the dirty bit does not pass. Control: the same sidecar with the field passes.
    #[test]
    fn a_sidecar_without_the_dirty_bit_is_refused_and_the_same_one_with_it_passes() {
        let dir = tmp_evidence_dir("dirtybit");
        let without: String = full_provenance()
            .lines()
            .filter(|l| !l.starts_with("tree_dirty_at_run_time"))
            .map(|l| format!("{l}\n"))
            .collect();
        let d = dir.to_string_lossy().replace('\\', "/");
        let doc = format!("[x]({d}/RFC-1/x.log)");
        let docs = [(Path::new("some/doc.md"), doc.as_str())];
        let logs = vec![format!("{d}/RFC-1/x.log")];
        write_evidence(&dir, "RFC-1", "x", "log body", Some(&without));
        assert_eq!(
            run_check(&docs, &logs, &d, always_ancestor),
            ExitCode::FAILURE
        );
        write_evidence(&dir, "RFC-1", "x", "log body", Some(&full_provenance()));
        assert_eq!(
            run_check(&docs, &logs, &d, always_ancestor),
            ExitCode::SUCCESS
        );
        // and the honest value for a file that predates the field is accepted: one rule, no carve-out
        let predates = full_provenance().replace(
            "tree_dirty_at_run_time = false",
            "tree_dirty_at_run_time = unknown (predates this field; not recoverable)",
        );
        write_evidence(&dir, "RFC-1", "x", "log body", Some(&predates));
        assert_eq!(
            run_check(&docs, &logs, &d, always_ancestor),
            ExitCode::SUCCESS
        );
    }

    /// RFC-0.56-002 round 2: a promoted run summary cited **only** by the trust report's `Published copy:` line -- a `.txt`, not markdown -- is
    /// not an orphan, and its provenance is read. Control: the same summary with no such line is an orphan.
    #[test]
    fn a_summary_cited_only_by_the_trust_reports_published_copy_line_is_not_an_orphan() {
        let dir = tmp_evidence_dir("report-cite");
        let d = dir.to_string_lossy().replace('\\', "/");
        let fs_dir = dir.join("test-all");
        fs::create_dir_all(&fs_dir).unwrap();
        fs::write(fs_dir.join("20261209-101500.summary.json"), "{}").unwrap();
        fs::write(
            fs_dir.join("20261209-101500.provenance.txt"),
            full_provenance(),
        )
        .unwrap();
        let listed = vec![format!("{d}/test-all/20261209-101500.summary.json")];
        let report = format!(
            "  Latest full test-all run: 20261209-101500\n  Published copy: {d}/test-all/20261209-101500.summary.json (provenance: x; commit abc, tree clean at run time)\n"
        );
        let docs = [(Path::new("releases/trust-report.txt"), report.as_str())];
        assert_eq!(
            run_check(&docs, &listed, &d, always_ancestor),
            ExitCode::SUCCESS
        );
        assert_eq!(
            run_check(&docs, &listed, &d, always_not_ancestor),
            ExitCode::FAILURE
        );
        let none = "  Published copy: none -- run x's summary is under tests/runs\n";
        let docs = [(Path::new("releases/trust-report.txt"), none)];
        assert_eq!(
            run_check(&docs, &listed, &d, always_ancestor),
            ExitCode::FAILURE
        );
    }
}
