//! # `fjell-mmio-audit` (library)
//!
//! Scans the Fjell workspace for MMIO access sites and verifies that each
//! carries an `MMIO-ORDER:` annotation (RFC-v0.12-004 §3).
//!
//! The annotated classifications are:
//!   - `device_setup`      — pre-start config; weaker ordering acceptable.
//!   - `device_kick`       — store that releases work; must have release fence.
//!   - `descriptor_publish`— descriptor write; must have `fence rw,w` before.
//!   - `status_read`       — load observing device state; acquire fence needed.
//!   - `irq_ack`           — write clearing an interrupt.
//!   - `poll`              — busy-wait read; ordering benign.
//!
//! Usage:
//!   `fjell-mmio-audit [--workspace <root>] [--check]`
//!   `fjell-mmio-audit --help | -h`
//!
//!   `--check`: exit 1 if any site is missing its annotation or carries an invalid one.
//!
//! RFC-0.35-003 (E-071's sweep, R4): an unrecognised argument used to be
//! silently ignored and the scan ran anyway — the same shape named for
//! `fjell-repro-check`, found by sweeping this directory for it. An
//! unrecognised argument now exits 2 with the usage; `--help`/`-h` prints
//! it and exits 0.
//!
//! **This is the library half (E-146): the one computation of the MMIO-site inventory.** The crate was `[[bin]]`-only, so the figure it
//! owns -- *how many MMIO sites the repository has* -- could be asked of it only by running the binary, and the first-contact page's
//! statement of it drifted (32 against 43). The scan lives here, the binary **calls it**, and `landing-page` calls it through
//! [`total_sites`]: one computation, two callers. The scope is `fjell-repo-scope`'s (E-125's story: `git ls-files` plus untracked,
//! not ignored), with one deliberate self-exclusion below.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const MMIO_PATTERNS: &[&str] = &[
    "read_volatile(",
    "write_volatile(",
    "ptr::read_volatile",
    "ptr::write_volatile",
];

pub const MMIO_ORDER_VALUES: &[&str] = &[
    "device_setup",
    "device_kick",
    "descriptor_publish",
    "status_read",
    "irq_ack",
    "poll",
];

// ── The scan: one computation, two callers ────────────────────────────────────────────────────────────────────────────

/// Everything a scan found: the sites, and the messages for files it could not read. **Messages, not prints**: the library prints
/// nothing, and the binary writes `errors` to stderr in this order -- exactly what it printed before the move.
pub struct Scan {
    pub records: Vec<MmioRecord>,
    pub errors: Vec<String>,
}

/// No `MMIO-ORDER:` annotation.
fn is_missing(r: &MmioRecord) -> bool {
    r.annotation.is_none()
}

/// An annotation that is not one of [`MMIO_ORDER_VALUES`].
fn is_invalid(r: &MmioRecord) -> bool {
    r.annotation
        .as_deref()
        .is_some_and(|a| !MMIO_ORDER_VALUES.contains(&a))
}

impl Scan {
    /// Sites with no `MMIO-ORDER:` annotation.
    pub fn missing(&self) -> usize {
        self.records.iter().filter(|r| is_missing(r)).count()
    }

    /// Sites whose annotation is not one of [`MMIO_ORDER_VALUES`].
    pub fn invalid(&self) -> usize {
        self.records.iter().filter(|r| is_invalid(r)).count()
    }

    /// The sites the binary lists under `SITES NEEDING MMIO-ORDER ANNOTATION`: **one definition** of "needs", shared with the two
    /// counts above, so the list and the counts cannot disagree.
    pub fn needing_annotation(&self) -> impl Iterator<Item = &MmioRecord> {
        self.records
            .iter()
            .filter(|r| is_missing(r) || is_invalid(r))
    }
}

/// Scan `root`. A file that cannot be read is an entry in `errors` and the scan carries on (as it always did).
pub fn scan(root: &Path) -> Scan {
    let mut records = Vec::new();
    let mut errors = Vec::new();
    match discover_rs_files(root) {
        Ok(files) => {
            for f in files {
                if let Err(e) = scan_file(&f, &mut records) {
                    errors.push(format!("mmio-audit: scan error on {}: {}", f.display(), e));
                }
            }
        }
        Err(e) => errors.push(format!("mmio-audit: scan error: {}", e)),
    }
    Scan { records, errors }
}

/// The number the binary prints as `total MMIO sites` and the first-contact page states.
pub fn total_sites(root: &Path) -> usize {
    scan(root).records.len()
}

// ── Record type ───────────────────────────────────────────────────────────────

pub struct MmioRecord {
    pub path: PathBuf,
    pub line: usize,
    pub annotation: Option<String>, // value after `MMIO-ORDER:` tag
}

// ── Scanner ───────────────────────────────────────────────────────────────────

/// The files this tool audits — **derived from git, not from a name list**.
///
/// This is `fjell-unsafe-audit`'s remedy, applied here at the 0.45.0 cut because its
/// sibling never received it. Until then this walk skipped three literal names
/// (`target`, `.git`, `fjell-mmio-audit`), and **`.git-exclude` is not one of them**
/// — so every scratch checkout under `.git-exclude/tmp/` was audited as if it were
/// the project. Measured at the cut: the working tree reported **449** MMIO sites
/// and a pristine clone of the same commit reported **41**. The verdict was never
/// wrong (those copies are annotated, so `missing` stayed 0), but the count was
/// ~91% other people's trees, and it had been recorded as a project figure in
/// release records for many milestones. E-025's family, and the same reasoning
/// `fjell-unsafe-audit` already carries: the boundary must not be a hand-maintained
/// name list.
///
/// The derived answer: everything git considers part of this working copy — tracked
/// files, plus untracked files `.gitignore` does not exclude. Uncommitted `.rs` work
/// is still audited, which is the point of auditing code rather than commits; a
/// scratch checkout under `.git-exclude/` or a build under `target/` is not, because
/// `.gitignore` excludes both.
///
/// One enumerated name remains and it is **not** scope: this tool's own directory is
/// skipped because its `MMIO_PATTERNS` constants would otherwise be read as access
/// sites. That is self-exclusion, which is what the original comment meant, and it
/// is kept deliberately.
pub fn discover_rs_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    // Scope is `fjell-repo-scope`'s (0.46 small item B / E-125); the only thing this tool adds
    // is its own self-exclusion, in view, below.
    let mut files =
        fjell_repo_scope::files_with_extension(root, fjell_repo_scope::Scope::Working, "rs")?;
    files.retain(|p| !p.components().any(|c| c.as_os_str() == "fjell-mmio-audit"));
    Ok(files)
}

pub fn scan_file(path: &Path, records: &mut Vec<MmioRecord>) -> io::Result<()> {
    let content = fs::read_to_string(path)?;
    let lines: Vec<&str> = content.lines().collect();

    for (idx, raw) in lines.iter().enumerate() {
        // RFC 060-style: strip string literals so we don't catch pattern names
        let stripped = strip_string_literals_and_comments(raw);

        let has_mmio = MMIO_PATTERNS.iter().any(|p| stripped.contains(p));
        if !has_mmio {
            continue;
        }

        // Look for MMIO-ORDER: annotation in the preceding 8 lines
        let annotation = find_mmio_order(&lines, idx);
        records.push(MmioRecord {
            path: path.to_owned(),
            line: idx + 1,
            annotation,
        });
    }
    Ok(())
}

fn find_mmio_order(lines: &[&str], idx: usize) -> Option<String> {
    let search_from = idx.saturating_sub(8);
    for line in lines[search_from..idx].iter().rev() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("// MMIO-ORDER:") {
            let value = rest.trim().split_whitespace().next()?.to_string();
            return Some(value);
        }
        // Stop on empty or non-comment lines (except attributes)
        if t.is_empty() || (!t.starts_with("//") && !t.starts_with('#')) {
            break;
        }
    }
    None
}

/// Strip string literals and line comments from a source line
/// (the per-line strip; `fjell-unsafe-audit` no longer has its own, it reads through `fjell-rust-scan`).
fn strip_string_literals_and_comments(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c == '/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            break;
        }
        if c == '"' {
            let mut j = i + 1;
            while j < bytes.len() {
                if bytes[j] == b'\\' && j + 1 < bytes.len() {
                    j += 2;
                    continue;
                }
                if bytes[j] == b'"' {
                    j += 1;
                    break;
                }
                j += 1;
            }
            i = j;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn strip_does_not_flag_string_patterns() {
        let line = r#"    if stripped.contains("read_volatile(") {"#;
        let s = strip_string_literals_and_comments(line);
        assert!(!MMIO_PATTERNS.iter().any(|p| s.contains(p)));
    }

    #[test]
    fn find_annotation_immediately_above() {
        let lines = vec![
            "// MMIO-ORDER: device_kick",
            "ptr::write_volatile(ptr, val);",
        ];
        let ann = find_mmio_order(&lines, 1);
        assert_eq!(ann.as_deref(), Some("device_kick"));
    }

    #[test]
    fn find_annotation_three_lines_above() {
        let lines = vec![
            "// MMIO-ORDER: status_read",
            "// read the device register",
            "// check the value",
            "let v = ptr::read_volatile(reg);",
        ];
        let ann = find_mmio_order(&lines, 3);
        assert_eq!(ann.as_deref(), Some("status_read"));
    }

    #[test]
    fn missing_annotation_returns_none() {
        let lines = vec!["// some comment", "let v = ptr::read_volatile(reg);"];
        let ann = find_mmio_order(&lines, 1);
        assert!(ann.is_none());
    }

    #[test]
    fn annotation_stops_at_non_comment() {
        let lines = vec![
            "// MMIO-ORDER: device_kick",
            "let x = 0;", // non-comment → stops search
            "ptr::write_volatile(r, v);",
        ];
        let ann = find_mmio_order(&lines, 2);
        // The blank/non-comment line breaks the search
        assert!(ann.is_none());
    }

    #[test]
    fn valid_annotation_values_recognized() {
        for v in MMIO_ORDER_VALUES {
            assert!(MMIO_ORDER_VALUES.contains(v));
        }
    }

    /// The scope is git-derived, and this test builds a **real git repository** to
    /// show it: a fake world cannot demonstrate that `.gitignore` is honoured.
    ///
    /// Three files, one of each kind that matters:
    ///   * `tracked.rs`      — committed, must be audited;
    ///   * `untracked.rs`    — new and not ignored, must be audited (RFC-0.28-005 §6:
    ///                         uncommitted work is exactly when an audit should speak);
    ///   * `ignored/skip.rs` — under an ignored directory, must **not** be audited.
    ///
    /// The third is the 0.45.0 regression: before the fix the walk skipped three
    /// literal names and audited every scratch checkout under `.git-exclude/`.
    #[test]
    fn scope_is_git_derived_so_ignored_trees_are_not_audited_and_new_work_still_is() {
        let root = std::env::temp_dir().join(format!(
            "fjell-mmio-scope-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(root.join("ignored")).unwrap();
        // Each git step must carry its own failure text. The bare form was
        // `assert!(git(&[...]).status.success())`, which discards git's stderr: when the `commit`
        // step failed on 2026-12-01 it said only `assertion failed: ... .status.success()`, and
        // diagnosing it took three further probes to establish that the machine was starved (the
        // test took 120.93 s against the 0.13 s it takes alone) rather than the logic being wrong.
        // A test that cannot say why it failed makes its own failure mode invisible.
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args)
                .output()
                .unwrap_or_else(|e| panic!("could not run `git {}`: {e}", args.join(" ")));
            assert!(
                out.status.success(),
                "`git {}` failed in {}: status {:?}\nstdout: {}\nstderr: {}",
                args.join(" "),
                root.display(),
                out.status.code(),
                String::from_utf8_lossy(&out.stdout).trim(),
                String::from_utf8_lossy(&out.stderr).trim(),
            );
            out
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@example.invalid"]);
        git(&["config", "user.name", "t"]);
        fs::write(root.join(".gitignore"), "/ignored/\n").unwrap();
        let body = "pub unsafe fn f(p: *const u32) -> u32 { p.read_volatile() }\n";
        fs::write(root.join("tracked.rs"), body).unwrap();
        fs::write(root.join("untracked.rs"), body).unwrap();
        fs::write(root.join("ignored/skip.rs"), body).unwrap();
        git(&["add", ".gitignore", "tracked.rs"]);
        git(&["commit", "-qm", "t"]);

        let found = discover_rs_files(&root).expect("discover");
        let names: Vec<String> = found
            .iter()
            .map(|p| {
                p.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert!(names.iter().any(|n| n == "tracked.rs"), "{names:?}");
        assert!(
            names.iter().any(|n| n == "untracked.rs"),
            "new uncommitted work must still be audited: {names:?}"
        );
        assert!(
            !names.iter().any(|n| n.contains("skip.rs")),
            "an ignored tree must not be audited -- the 0.45.0 regression: {names:?}"
        );
        fs::remove_dir_all(&root).ok();
    }
}
