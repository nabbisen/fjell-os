//! `fjell-unsafe-audit` as a library: **the one computation of the unsafe-site inventory** (E-146).
//!
//! This crate was `[[bin]]`-only, so the figure it owns -- *how many audited unsafe sites the repository has* -- could be asked of it
//! only by running the binary and reading its output, and the first-contact page's two statements of that figure drifted (**286**
//! against **362**, on a page that cites the command that disproves it). The scan now lives here and the binary **calls it**; the
//! `landing-page` check calls it too, through [`total_sites`]. **One computation, two callers**: a second parser beside this one is
//! how a figure drifts in the first place.
//!
//! The modules are unchanged; they moved with their tests. What the scan covers is `fjell-repo-scope`'s
//! (`Scope::Working`: everything git considers part of the working copy -- E-125).

pub mod audit;
pub mod exempt;

use audit::{Analysis, Exemption, analyse};
use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
};

// ── Scope discovery (RFC-0.28-005 D1) ──────────────────────────────────────────

/// This tool audits code, committed or not — uncommitted work is exactly
/// when an unsafe-site audit should speak up (RFC-0.28-005 §6), so the
/// walk cannot be "tracked files only." But the boundary still must not be
/// a hand-maintained name list (E-015's family; that was E-025): a scratch
/// checkout under `.git-exclude/tmp/` doubled this tool's own count before
/// this fix, because `.git-exclude` was not one of the three literal names
/// the old walk skipped.
///
/// The derived answer: everything git considers part of this working
/// copy — tracked files, plus untracked files `.gitignore` does not
/// exclude. A new, uncommitted `.rs` file is still audited; a scratch
/// checkout under `.git-exclude/` or `target/` is not — with zero enumerated
/// name anywhere in this tool. The question "which files count as this
/// repository" is answered in one place (`fjell-repo-scope`, 0.46 small item B / E-125).
pub fn discover_rs_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    fjell_repo_scope::files_with_extension(root, fjell_repo_scope::Scope::Working, "rs")
}

/// `[workspace.package] version` from the root `Cargo.toml`; a seeded exemption is refused once the workspace is past its milestone.
pub fn workspace_version(root: &Path) -> String {
    let text = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    let mut in_table = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_table = t == "[workspace.package]";
            continue;
        }
        if in_table && let Some(rest) = t.strip_prefix("version") {
            return rest
                .trim_start()
                .trim_start_matches('=')
                .trim()
                .trim_matches('"')
                .to_string();
        }
    }
    String::new()
}

/// Why a scan could not run. `Display` is the text the binary prints after its `fjell-unsafe-audit: ` prefix, **unchanged** from before
/// the move (the binary's output is byte-identical; a captured before/after diff is the evidence).
#[derive(Debug)]
pub enum ScanError {
    /// The set of files could not be derived.
    Discover(io::Error),
    /// A file in scope could not be read.
    Read { path: String, source: io::Error },
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScanError::Discover(e) => write!(f, "{e}"),
            ScanError::Read { path, source } => write!(f, "scan error on {path}: {source}"),
        }
    }
}

/// Scan `root`: discover the `.rs` files, read them, and analyse them against the exemptions and the workspace version.
pub fn scan(root: &Path) -> Result<Analysis, ScanError> {
    let paths = discover_rs_files(root).map_err(ScanError::Discover)?;
    let mut files: Vec<(String, String)> = Vec::new();
    for f in &paths {
        match fs::read_to_string(f) {
            Ok(t) => files.push((f.display().to_string().replace('\\', "/"), t)),
            Err(source) => {
                return Err(ScanError::Read {
                    path: f.display().to_string(),
                    source,
                });
            }
        }
    }
    let exemptions: Vec<Exemption> = exempt::exemptions();
    Ok(analyse(&files, &exemptions, &workspace_version(root)))
}

/// The number the binary prints as `total unsafe sites` and the first-contact page states: **every site the scan found**.
pub fn total_sites(root: &Path) -> Result<usize, ScanError> {
    scan(root).map(|a| a.sites.len())
}
