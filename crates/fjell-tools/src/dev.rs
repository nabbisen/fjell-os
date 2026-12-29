//! `cargo xtask dev lint` and `dev log-check` — the offline half of the service developer loop (RFC v0.9-005).
//!
//! `dev run` (the QEMU modes) is `dev_modes.rs`; `main.rs` dispatches it there. This file held a second, older `dev run --svc <name>` that
//! `main.rs` never reached, which launched the kernel as-is, derived a pass marker from the service name and so could never find it
//! (RFC-0.57-009 A3 removed it with the `--svc` option).

use fjell_cap_manifest::{lint_manifest, parse_manifest};
use std::process::ExitCode;

/// The SDK API revision this tool was built against (RFC v0.9-001).
const HOST_SDK_API_REV: u32 = 1;

/// Entry point for `cargo xtask dev <sub>`.
pub fn cmd_dev(sub: Option<&str>, args: &[String]) -> ExitCode {
    match sub {
        Some("lint") => cmd_dev_lint(args),
        Some(other) => {
            eprintln!("fjell-tools dev: unknown subcommand `{other}`");
            dev_usage();
            ExitCode::FAILURE
        }
        None => {
            dev_usage();
            ExitCode::FAILURE
        }
    }
}

// ── dev lint ──────────────────────────────────────────────────────────────────

fn cmd_dev_lint(args: &[String]) -> ExitCode {
    let manifest_path = match args.first() {
        Some(p) => p,
        None => {
            eprintln!("dev lint: <manifest.toml> path required");
            return ExitCode::FAILURE;
        }
    };

    let content = match std::fs::read_to_string(manifest_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("dev lint: cannot read `{}`: {}", manifest_path, e);
            return ExitCode::FAILURE;
        }
    };

    match lint_text(&content) {
        Ok((service, rev)) => {
            println!("dev lint: OK  service=`{service}` sdk_api_rev={rev}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// What `dev lint` does to a manifest's text: parse it, lint it against the SDK API revision this tree builds. Returns the service
/// name and revision, or the line `dev lint` prints on failure. **One function, so the host test that lints `examples/cap-manifest.toml`
/// runs the command's own judgement and not a copy of it.**
fn lint_text(content: &str) -> Result<(String, u32), String> {
    let manifest = parse_manifest(content).map_err(|e| format!("dev lint: parse error: {e}"))?;
    lint_manifest(&manifest, HOST_SDK_API_REV).map_err(|e| format!("dev lint: FAIL  {e}"))?;
    Ok((manifest.service, manifest.sdk_api_rev))
}

#[cfg(test)]
mod lint_tests {
    use super::*;

    const EXAMPLE: &str = "examples/cap-manifest.toml";

    fn example_text() -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(EXAMPLE);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
    }

    /// RFC-0.57-009 Amendment 1: the one manifest example is linted by the command the pages tell a reader to run, so it cannot go stale.
    #[test]
    fn the_example_manifest_passes_the_lint_a_reader_is_told_to_run() {
        let (service, rev) = lint_text(&example_text()).expect("examples/cap-manifest.toml lints");
        assert_eq!((service.as_str(), rev), ("fjell-sample-service", 1));
    }

    /// The control: the same function refuses an invalid manifest, so the test above is not one that passes whatever it is given.
    #[test]
    fn the_same_lint_refuses_the_example_made_invalid() {
        let text = example_text();
        // a duplicate capability, an SDK revision this tree does not build, and an empty service name
        let duplicated = text.replace(
            "caps        = [\"Endpoint\", \"AuditDrain\"]",
            "caps        = [\"Endpoint\", \"Endpoint\"]",
        );
        assert_ne!(duplicated, text, "the mutation must change the file");
        assert!(
            lint_text(&duplicated)
                .unwrap_err()
                .contains("duplicate cap")
        );
        let future = text.replace("sdk_api_rev = 1", "sdk_api_rev = 99");
        assert_ne!(future, text);
        assert!(lint_text(&future).is_err());
        let nameless = text.replace(
            "service     = \"fjell-sample-service\"",
            "service     = \"\"",
        );
        assert_ne!(nameless, text);
        assert!(lint_text(&nameless).is_err());
        assert!(lint_text("not a manifest").is_err());
    }
}

// ── dev log-check (bonus helper) ─────────────────────────────────────────────

/// Check a captured log file for a marker — useful in CI without re-running.
pub fn cmd_dev_log_check(log_path: Option<&str>, marker: Option<&str>) -> ExitCode {
    let (log_path, marker) = match (log_path, marker) {
        (Some(l), Some(m)) => (l, m),
        _ => {
            eprintln!("dev log-check: <log-file> <marker> required");
            return ExitCode::FAILURE;
        }
    };
    let content = match std::fs::read_to_string(log_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("dev log-check: {}", e);
            return ExitCode::FAILURE;
        }
    };
    if log_has_marker(&content, marker) {
        println!("PASS: `{}` found in `{}`", marker, log_path);
        ExitCode::SUCCESS
    } else {
        eprintln!("FAIL: `{}` NOT found in `{}`", marker, log_path);
        ExitCode::FAILURE
    }
}

/// Whether `marker` appears anywhere in a captured serial log. What `dev log-check` decides, kept apart from the file read so a test can
/// give it a log and a marker. (It was `fjell_dev_harness::check_log_for_marker`; RFC-0.57-009 follow-up removed that crate with the
/// QEMU launcher no command called.)
fn log_has_marker(log_content: &str, marker: &str) -> bool {
    log_content.contains(marker)
}

fn dev_usage() {
    eprintln!(
        "Usage: cargo xtask dev <subcommand>

Subcommands:
  run  --trace | --gdb          (dispatched by `main.rs` to `dev_modes.rs`; run `cargo xtask dev run` to see it)

  lint <manifest.toml>
       Parse and lint a CapManifest against the SDK (RFC v0.9-002).

  log-check <log-file> <marker>
       Check a captured serial log for a marker (offline CI check)."
    );
}

#[cfg(test)]
mod log_check_tests {
    use super::*;

    const LOG: &str = "boot ok\nTEST:M8:PASS\nshutdown\n";

    #[test]
    fn a_marker_in_the_log_is_found() {
        assert!(log_has_marker(LOG, "TEST:M8:PASS"));
    }

    #[test]
    fn a_marker_not_in_the_log_is_not_found() {
        assert!(!log_has_marker(LOG, "TEST:M9:PASS"));
        assert!(!log_has_marker("", "TEST:M8:PASS"));
    }
}
