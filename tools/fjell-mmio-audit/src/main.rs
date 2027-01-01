//! # `fjell-mmio-audit`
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

use std::path::Path;
use std::process::ExitCode;

// ── Main ──────────────────────────────────────────────────────────────────────

const USAGE: &str =
    "Usage: fjell-mmio-audit [--workspace <root>] [--check]\n       fjell-mmio-audit --help | -h";
const KNOWN_FLAGS: &[&str] = &["--check", "--help", "-h"];
const KNOWN_VALUE_FLAGS: &[&str] = &["--workspace"];

fn first_unrecognized(args: &[String]) -> Option<&str> {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if KNOWN_VALUE_FLAGS.contains(&a) {
            i += 2;
            continue;
        }
        if KNOWN_FLAGS.contains(&a) {
            i += 1;
            continue;
        }
        return Some(a);
    }
    None
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if let Some(bad) = first_unrecognized(&args) {
        eprintln!("mmio-audit: unrecognised argument: {bad}");
        eprintln!("{USAGE}");
        // **2, not 1.** This module's own doc above said "exits 2" while
        // this line returned `ExitCode::FAILURE` (1) — corrected at review,
        // 2026-10-14. The distinction is load-bearing: `1` is this tool's
        // "a site is missing its annotation", a real finding a caller
        // reports as a defect. A caller that typoes a flag must not be told
        // the audit failed. `fjell-unsafe-audit` already separates the two
        // this way.
        return ExitCode::from(2);
    }

    let check_mode = args.iter().any(|a| a == "--check");
    let workspace = args
        .windows(2)
        .find(|w| w[0] == "--workspace")
        .and_then(|w| w.get(1))
        .map(String::as_str)
        .unwrap_or(".");

    // The scan is the library's (E-146); its error messages go to stderr first, as they always did.
    let scan = fjell_mmio_audit::scan(Path::new(workspace));
    for e in &scan.errors {
        eprintln!("{e}");
    }
    let records = &scan.records;
    let total = records.len();
    let missing = scan.missing();
    let invalid = scan.invalid();

    println!("  total MMIO sites   : {}", total);
    println!("  annotated          : {}", total - missing);
    println!("  missing annotation : {}", missing);
    println!("  invalid annotation : {}", invalid);

    if missing > 0 || invalid > 0 {
        println!("\nSITES NEEDING MMIO-ORDER ANNOTATION:");
        for r in scan.needing_annotation() {
            println!(
                "  {}:{} [{}]",
                r.path.display(),
                r.line,
                r.annotation.as_deref().unwrap_or("MISSING")
            );
        }
    }

    if check_mode && (missing > 0 || invalid > 0) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_args_is_recognised() {
        assert_eq!(first_unrecognized(&strs(&[])), None);
    }

    #[test]
    fn known_flags_are_recognised() {
        assert_eq!(
            first_unrecognized(&strs(&["--check", "--workspace", "."])),
            None
        );
    }

    #[test]
    fn an_unrecognised_flag_is_named() {
        assert_eq!(first_unrecognized(&strs(&["--bogus"])), Some("--bogus"));
    }
}
