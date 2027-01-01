//! `cargo xtask qemu-log-check <log-file> <marker>` — generic marker
//! validator.
//!
//! Asks whether a captured serial log contains a given `TEST:Mx:PASS` or
//! `NEG:CATEGORY:CASE:PASS` marker, by hand; no CI job and no other command
//! calls it. Kept deliberately tiny — a line-by-line contains-check.
//!
//! It is not the judge of a profile run: `qemu_run::run_profile` judges the
//! profile's own expectations (markers, boot counts, order, ...) itself.

use std::path::Path;
use std::process::ExitCode;

/// Entry point: `cargo xtask qemu-log-check <log-file> <marker>`.
pub fn cmd_qemu_log_check(log: Option<&str>, marker: Option<&str>) -> ExitCode {
    let log = match log {
        Some(p) => p,
        None => {
            eprintln!("Usage: cargo xtask qemu-log-check <log-file> <marker>");
            return ExitCode::FAILURE;
        }
    };
    let marker = match marker {
        Some(m) => m,
        None => {
            eprintln!("Usage: cargo xtask qemu-log-check <log-file> <marker>");
            return ExitCode::FAILURE;
        }
    };
    log_check(Path::new(log), marker)
}

/// Read the file and search for the marker.  Returns SUCCESS only if
/// the marker appears as a substring of any line.
///
/// A `pub` function, called only by `cmd_qemu_log_check` above; the
/// smoke and negative runners do not use it.
pub fn log_check(log_path: &Path, marker: &str) -> ExitCode {
    let content = match std::fs::read_to_string(log_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "[xtask] qemu-log-check: cannot read {}: {e}",
                log_path.display()
            );
            return ExitCode::FAILURE;
        }
    };
    if content.lines().any(|l| l.contains(marker)) {
        println!("[xtask] FOUND `{marker}` in {} ✓", log_path.display());
        ExitCode::SUCCESS
    } else {
        eprintln!("[xtask] `{marker}` NOT found in {}", log_path.display());
        ExitCode::FAILURE
    }
}
