//! `cargo xtask test-all [--no-qemu]` — full test suite runner.
//!
//! Runs every test tier in order, captures all output, and writes a
//! dated log bundle to `tests/runs/<timestamp>/`. The bundle is safe
//! to archive and attach to release notes.
//!
//! ## Tier order
//!
//! 1. **host-lib**   — `cargo_metadata::host_lib_test_argv` (the workspace's lib tests)
//! 1b. **host-bins** — `cargo_metadata::host_bin_test_argv` (`--bins --tests`, excluding `fjell-proptest`, which tier 2 runs;
//!     RFC-0.29-001 R1: `--lib` alone leaves every crate with no lib target, the gate tools among them, untested)
//! 1c. **host-check** — `cargo_metadata::host_check_argv` (`cargo check` over every crate the host can type-check; CI's `ci-check` runs the same)
//! 1d. **sdk-examples** — `cargo xtask sdk-examples` (the services the SDK's pages include, built for RISC-V; not embedded)
//! 2. **proptest**   — `cargo test -p fjell-proptest --release`
//! 3. **unsafe-audit**— `cargo run -p fjell-unsafe-audit -- --root . --check`
//!    then 3c **mmio-audit** (`fjell-mmio-audit --check`) and 3b **repro-check**
//!    (`fjell-repro-check --skip-build`); the ids are `FIXED_TIER_IDS`, below
//! 4. **qemu-smoke** — `cargo xtask qemu-test <profile>`, once per profile in `SMOKE_PROFILES`
//! 5. **qemu-neg**   — `cargo xtask qemu-negative <category>`, once per
//!     category `qemu_run::discover_negative_categories` derives from
//!     `tests/qemu/profiles/*.toml` (RFC-0.29-001 R3) — not a count fixed
//!     here, so this comment has nothing left to go stale against.
//!
//! Tiers 4 and 5 are skipped when `--no-qemu` is passed or when
//! `qemu-system-riscv64` is not on `PATH`. A category not release-gated
//! (RFC-0.29-001 D5; none today) still runs in tier 5; its result is
//! reported but excluded from the tier's pass/fail count.
//!
//! ## Output layout
//!
//! ```text
//! tests/runs/
//!   20260524-123456/          ← `YYYYMMDD-HHMMSS`
//!     summary.txt        ← human-readable pass/fail table
//!     summary.json       ← machine-readable for CI artefacts
//!     01-host-lib.log
//!     02-proptest.log
//!     03-unsafe-audit.log
//!     04-qemu-smoke-m8.log
//!     05-qemu-neg-capability.log
//!     05-qemu-neg-mmio.log
//!     … (one file per negative category)
//! ```

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::cargo_metadata;
use crate::qemu_run;
use crate::run_summary;

// ── Constants ─────────────────────────────────────────────────────────────────

/// Smoke test profiles run in tier 4.
pub(crate) const SMOKE_PROFILES: &[&str] = &["m8"];

/// The ids of the tiers `cmd_test_all` always runs, before the QEMU ones (0.47 small item C).
///
/// **Why this list exists:** the number of tiers is a figure the project states in prose
/// (`crates/fjell-os/README.md`) and it used to be edited by hand at a cut, with nothing checking it
/// (E-125's family: a figure a person maintains). It is now *derived*: this list plus
/// [`SMOKE_PROFILES`] plus the negative categories `qemu_run::discover_negative_categories` finds in
/// `tests/qemu/profiles/` (the same derivation the run itself uses), and
/// `readme_figures` fails the host-bins tier when the README disagrees. The ids below are **checked
/// against this file's own source** by a test, so a tier added to `cmd_test_all` without being added
/// here is a failure, not a silent undercount.
pub const FIXED_TIER_IDS: [&str; 8] = [
    "01-host-lib",
    "01b-host-bins",
    "01c-host-check",
    "01d-sdk-examples",
    "02-proptest",
    "03-unsafe-audit",
    "03c-mmio-audit",
    "03b-repro-check",
];

/// The id of the QEMU smoke tier for `profile`. **One function, used by the run and by the plan**, so the id a row carries and the id the
/// plan names cannot be spelled two ways.
fn smoke_tier_id(profile: &str) -> String {
    format!("{SMOKE_TIER_PREFIX}{}", profile.replace('.', "_"))
}

/// What every QEMU smoke tier's id starts with. One definition: [`smoke_tier_id`] writes it and the trust report reads a run summary's
/// smoke verdicts by it (RFC-0.56-002 D4), so neither can drift from the other.
pub const SMOKE_TIER_PREFIX: &str = "04-qemu-smoke-";

/// The command a negative tier runs. **`--no-build`**: `qemu-negative` builds first unless told not to (Amendment 8, criterion 29), and `test-all` has just
/// built once for all of its tiers -- it says so by this argument, not by a guess about file times.
fn negative_argv(category: &str) -> Vec<String> {
    [
        "cargo",
        "xtask",
        "qemu-negative",
        category,
        qemu_run::NO_BUILD,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// The id of the QEMU negative tier for the category `name` (see [`smoke_tier_id`]).
fn negative_tier_id(name: &str) -> String {
    format!("05-qemu-neg-{name}")
}

/// **The ids of the tiers a full `test-all` runs on this tree, in the order it runs them** (RFC-0.56-001 D3): the fixed host/audit tiers,
/// the smoke profiles, and one per negative category. This is the one derivation of the tier set -- the run writes it into its summary as
/// the plan it ran against, the reader asks it what the tree plans now, and [`planned_tier_count`] is its length. A second derivation
/// would be a second definition of the same fact (E-030, E-037).
///
/// `root` is the workspace root (`.` under `cargo xtask`; tests pass one computed from `CARGO_MANIFEST_DIR`, because `cargo test` runs
/// from the crate's own directory). **Not** a list of what a particular run produced -- a run with QEMU absent reports the same tiers as
/// skipped, under these ids.
pub fn planned_tier_ids(root: &Path) -> Result<Vec<String>, String> {
    let negatives = qemu_run::discover_negative_categories_at(root)?;
    Ok(FIXED_TIER_IDS
        .iter()
        .map(|s| s.to_string())
        .chain(SMOKE_PROFILES.iter().map(|p| smoke_tier_id(p)))
        .chain(negatives.iter().map(|c| negative_tier_id(&c.name)))
        .collect())
}

/// How many tiers a full `test-all` runs on this tree: the length of [`planned_tier_ids`].
pub fn planned_tier_count(root: &Path) -> Result<usize, String> {
    planned_tier_ids(root).map(|ids| ids.len())
}

/// The tier count a prose document states: the integer `N` in the first `N-tier` occurrence.
/// `None` when the text has no such phrase -- which the caller must treat as a failure, not a pass
/// (a gate that finds nothing to compare has not compared anything).
#[cfg(test)]
pub fn stated_tier_count(text: &str) -> Option<usize> {
    let i = text.find("-tier")?;
    let digits: String = text[..i]
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse().ok()
}

// ── Entry point ───────────────────────────────────────────────────────────────

pub fn cmd_test_all(args: &[String]) -> ExitCode {
    let no_qemu = args.iter().any(|a| a == "--no-qemu");
    let qemu_available = !no_qemu && qemu_on_path();

    // Create the dated run directory.
    let run_dir = make_run_dir();
    println!("[test-all] run dir: {}", run_dir.display());
    // RFC-0.56-002 D4: the run says what it ran *at*. Written first, before any tier can change the tree, because the sha and the dirty bit
    // are true only at this moment -- and through the one `RunInfo` that `qemu_run` also writes, so `evidence promote --run-dir` can read it.
    if let Err(e) = fs::write(
        run_dir.join("run-info.txt"),
        run_info_of(&run_dir, args, no_qemu, qemu_available).render(),
    ) {
        eprintln!("[test-all] cannot write run-info.txt: {e}");
        return ExitCode::FAILURE;
    }
    println!(
        "[test-all] QEMU: {}",
        if qemu_available { "enabled" } else { "skipped" }
    );
    println!();

    let mut results: Vec<TierResult> = Vec::new();

    // ── Tier 1: host lib tests ────────────────────────────────────────────────
    // RFC-0.33-004 D1: the shared definition, the same one `cargo xtask
    // host-lib-tests` (CI's `ci-test-lib`) and the release checklist run.
    results.push(run_tier_owned(
        &run_dir,
        "01-host-lib",
        "Host library tests",
        &cargo_metadata::host_lib_test_argv(),
    ));

    // ── Tier 1b: host bin/integration tests (RFC-0.29-001 R1, E-013) ────────
    // D3, said explicitly: `--bins` reaches unit tests in the crates
    // `--lib` cannot (no lib target — the gate tools among them);
    // `--tests` additionally reaches the integration-test-dir tests
    // (excluding `fjell-proptest`'s, which tier 2 already runs with
    // `--release`). Neither flag can be added `--workspace`-wide on its
    // own — see `cargo_metadata::host_bin_test_argv`'s own doc-comment for
    // why, and CI's `ci-host-bins` job runs the identical, shared
    // invocation via `cargo xtask host-bin-tests`.
    match cargo_metadata::host_bin_test_argv() {
        Ok(argv) => {
            results.push(run_tier_owned(
                &run_dir,
                "01b-host-bins",
                "Host bin/integration tests",
                &argv,
            ));
        }
        Err(e) => {
            eprintln!("[test-all] 01b-host-bins: cargo_metadata failed: {e}");
            fs::write(run_dir.join("01b-host-bins.log"), &e).ok();
            results.push(TierResult::failed(
                "01b-host-bins",
                "Host bin/integration tests",
                run_dir.join("01b-host-bins.log"),
            ));
        }
    }

    // ── Tier 1c: host type-check (RFC-0.57-008 F2) ───────────────────────────
    // CI's `ci-check` job had a hand-written `-p` list and no local run, so a crate that compiled for RISC-V only failed it unseen. The shared
    // definition is the same one `cargo xtask host-check` (that job) runs.
    results.push(run_tier_owned(
        &run_dir,
        "01c-host-check",
        "Host type-check (CI's ci-check)",
        &cargo_metadata::host_check_argv(),
    ));

    // ── Tier 1d: the services the SDK's pages include, for RISC-V (RFC-0.57-002 Amendment 3 A1) ──────────────────────────────────────────────
    // The guide's service is a file, not a copy typed into a page; the host cannot build it, and this is the tier that does. The recipes and the
    // manifests are host files, and tiers 1/1b already compile and lint them.
    results.push(run_tier(
        &run_dir,
        "01d-sdk-examples",
        "SDK examples (the guide's service, for RISC-V)",
        &["cargo", "xtask", "sdk-examples"],
    ));

    // ── Tier 2: proptest ─────────────────────────────────────────────────────
    results.push(run_tier(
        &run_dir,
        "02-proptest",
        "Property tests (proptest)",
        &["cargo", "test", "-p", "fjell-proptest", "--release"],
    ));

    // ── Tier 3: unsafe audit ─────────────────────────────────────────────────
    // RFC-0.35-003 (E-071's sweep, R4): `--workspace` is `fjell-mmio-audit`'s
    // flag name, not this tool's (`--root`) -- silently ignored here until
    // this line tightened `fjell-unsafe-audit` to reject an unrecognised
    // argument, and only ever harmless because the ignored flag's value
    // equalled `root`'s own default (".") either way.
    results.push(run_tier(
        &run_dir,
        "03-unsafe-audit",
        "Unsafe site audit",
        &[
            "cargo",
            "run",
            "-p",
            "fjell-unsafe-audit",
            "--",
            "--root",
            ".",
            "--check",
        ],
    ));

    // ── Tier 3c: MMIO ordering audit ───────────────────────────────────────
    results.push(run_tier(
        &run_dir,
        "03c-mmio-audit",
        "MMIO ordering audit",
        &[
            "cargo",
            "run",
            "-p",
            "fjell-mmio-audit",
            "--",
            "--workspace",
            ".",
            "--check",
        ],
    ));

    // ── Tier 3b: repro-check (skip-build mode — fast) ───────────────────────
    results.push(run_tier(
        &run_dir,
        "03b-repro-check",
        "Reproducible build (skip-build)",
        &[
            "cargo",
            "run",
            "-p",
            "fjell-repro-check",
            "--",
            "--skip-build",
        ],
    ));

    // RFC-0.29-001 R3/§6: the negative categories are derived from
    // `tests/qemu/profiles/*.toml`, not enumerated here — see
    // `qemu_run::discover_negative_categories`'s own doc-comment: every profile is a
    // category, gated or not.
    let neg_categories = match qemu_run::discover_negative_categories() {
        Ok(cats) => cats,
        Err(e) => {
            eprintln!("[test-all] cannot derive negative-test categories: {e}");
            fs::write(run_dir.join("05-qemu-neg-derive.log"), &e).ok();
            results.push(TierResult::failed(
                "05-qemu-neg-derive",
                "QEMU negative: category derivation",
                run_dir.join("05-qemu-neg-derive.log"),
            ));
            Vec::new()
        }
    };

    // ── Tier 4: QEMU smoke ───────────────────────────────────────────────────
    if qemu_available {
        // Build once before running any QEMU test.
        println!("[test-all] building kernel + services …");
        let build_ok = run_silent(&["cargo", "xtask", "build"]);
        if !build_ok {
            // The build's output is not captured (`run_silent`); the row names a log, so the log says what it can: that file existing and saying nothing was the defect.
            fs::write(run_dir.join("04-qemu-build.log"), "`cargo xtask build` failed; its output was not captured. Run it by hand to see why.\n").ok();
            results.push(TierResult {
                id: "04-qemu-build".into(),
                label: "QEMU build (kernel + services)".into(),
                passed: false,
                duration: Duration::ZERO,
                log_path: run_dir.join("04-qemu-build.log"),
                skip_note: None,
                not_gated_reason: None,
            });
        } else {
            for profile in SMOKE_PROFILES {
                let id = smoke_tier_id(profile);
                let label = format!("QEMU smoke: {}", profile);
                results.push(run_tier(
                    &run_dir,
                    &id,
                    &label,
                    &["cargo", "xtask", "qemu-test", profile],
                ));
            }

            // ── Tier 5: QEMU negative ─────────────────────────────────────
            for cat in &neg_categories {
                let id = negative_tier_id(&cat.name);
                // A tier that ends by the machine's own reset finishes in a
                // fraction of a second while its neighbours wait out their
                // timeouts; say so in the row rather than let it read as a skip.
                let ends_by_reset =
                    crate::qemu_run::profile_ends_by_machine_shutdown(Path::new("."), &cat.name);
                let label = if ends_by_reset {
                    format!("QEMU negative: {} (ends by machine reset)", cat.name)
                } else {
                    format!("QEMU negative: {}", cat.name)
                };
                let argv = negative_argv(&cat.name);
                let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
                let argv = argv.as_slice();
                match &cat.not_gated_reason {
                    None => results.push(run_tier(&run_dir, &id, &label, argv)),
                    Some(reason) => {
                        results.push(run_tier_not_gated(&run_dir, &id, &label, argv, reason))
                    }
                }
            }
        }
    } else {
        let note = if no_qemu {
            "skipped via --no-qemu"
        } else {
            "qemu-system-riscv64 not found on PATH"
        };
        println!("[test-all] QEMU tiers skipped: {}", note);
        // A skipped tier is a row under **its own id**, so the reader can name which tier did not run.
        for (id, label) in SMOKE_PROFILES
            .iter()
            .map(|p| (smoke_tier_id(p), format!("QEMU smoke: {}", p)))
            .chain(neg_categories.iter().map(|c| {
                (
                    negative_tier_id(&c.name),
                    format!("QEMU negative: {}", c.name),
                )
            }))
        {
            results.push(TierResult::skipped(id, label, note));
        }
    }

    // 0.47 small item C: the rows this run produced against the plan the README is gated on. They
    // differ legitimately only when a build or a derivation failed above (their own failed row says
    // so), and a difference otherwise means a tier was added or removed without the plan -- say so.
    match planned_tier_count(Path::new(".")) {
        Ok(planned) if planned != results.len() => println!(
            "[test-all] note: {} tier rows this run, {} planned (crates/fjell-os/README.md is gated on the plan)",
            results.len(),
            planned
        ),
        Ok(_) => {}
        Err(e) => println!("[test-all] note: cannot derive the planned tier count: {e}"),
    }

    // ── Write summary ────────────────────────────────────────────────────────
    // A tier counts toward PASS/FAIL only if it neither skipped (never ran)
    // nor opted out of release gating (RFC-0.29-001 D5: ran for real, but
    // its outcome is a known, disclosed gap, not a regression to block a
    // release on).
    fn counts_toward_gate(r: &TierResult) -> bool {
        r.skip_note.is_none() && r.not_gated_reason.is_none()
    }
    let passed = results
        .iter()
        .filter(|r| counts_toward_gate(r) && r.passed)
        .count();
    let skipped = results.iter().filter(|r| r.skip_note.is_some()).count();
    let not_gated = results
        .iter()
        .filter(|r| r.not_gated_reason.is_some())
        .count();
    let failed = results
        .iter()
        .filter(|r| counts_toward_gate(r) && !r.passed)
        .count();

    let txt = format_summary(&results, passed, skipped, not_gated, failed);
    // RFC-0.56-001 D3: the run declares the tier set it ran against -- the tree's plan at write time -- beside the rows it produced.
    let json = summary_of(&results, &run_dir, Path::new(".")).to_json();

    let txt_path = run_dir.join("summary.txt");
    let json_path = run_dir.join("summary.json");
    fs::write(&txt_path, &txt).ok();
    fs::write(&json_path, &json).ok();

    println!();
    print!("{}", txt);
    println!("Logs: {}", run_dir.display());
    // RFC-0.57-012 Part 2 (CHECK-011): **the last line says whether the run is complete**, and the exit status lets a script see it. A run that skipped
    // tiers printed `SKIP` in the middle of a table and ended `0`, like a run of everything.
    if let Some(line) = not_complete_line(skipped, results.len(), no_qemu) {
        println!("{line}");
    }
    ExitCode::from(exit_status(failed, skipped, no_qemu))
}

/// The exit status of a run: `1` when a tier failed; `3` when nothing failed **but a tier did not run** and the reader did not ask for that; `0` when
/// everything that was meant to run passed.
///
/// `--no-qemu` is the reader asking for the host tiers alone, and its skips are what it says it does, so it still ends `0` (with the *NOT COMPLETE* line):
/// `release-rehearsal` Gate 15 runs exactly `test-all --no-qemu` and reads success, and `.github/CONTRIBUTING.md` tells a contributor to. A QEMU that is not on the
/// PATH is a skip that nobody asked for: `3`.
pub fn exit_status(failed: usize, skipped: usize, asked_not_to_run_qemu: bool) -> u8 {
    if failed > 0 {
        1
    } else if skipped > 0 && !asked_not_to_run_qemu {
        3
    } else {
        0
    }
}

/// The last line of a run that skipped a tier, or `None` when every tier ran.
pub fn not_complete_line(
    skipped: usize,
    total: usize,
    asked_not_to_run_qemu: bool,
) -> Option<String> {
    (skipped > 0).then(|| {
        format!(
            "test-all: NOT COMPLETE -- {skipped} of {total} tiers did not run ({}); a run with a SKIP is not a release run and shows nothing about the tiers it skipped",
            if asked_not_to_run_qemu {
                "--no-qemu was given"
            } else {
                "a tier could not run: QEMU is not on the PATH"
            }
        )
    })
}

// ── Tier execution ────────────────────────────────────────────────────────────

struct TierResult {
    id: String,
    label: String,
    passed: bool,
    duration: Duration,
    log_path: PathBuf,
    /// Set when the tier did not run at all (`--no-qemu`, a prior build
    /// failure, `qemu-system-riscv64` missing). `passed` is meaningless
    /// when this is set.
    skip_note: Option<String>,
    /// Set when the tier ran for real and `passed` reflects its actual
    /// outcome, but that outcome is excluded from the release-gating
    /// PASS/FAIL determination (RFC-0.29-001 D5).
    not_gated_reason: Option<String>,
}

impl TierResult {
    fn skipped(id: impl Into<String>, label: impl Into<String>, note: &str) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            passed: false,
            duration: Duration::ZERO,
            log_path: PathBuf::new(),
            skip_note: Some(note.into()),
            not_gated_reason: None,
        }
    }

    /// A tier that could not even be attempted (a mechanical error, not a
    /// test outcome) — counts as a real failure, distinct from `skipped`.
    fn failed(id: &str, label: &str, log_path: PathBuf) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            passed: false,
            duration: Duration::ZERO,
            log_path,
            skip_note: None,
            not_gated_reason: None,
        }
    }
}

fn run_tier(run_dir: &Path, id: &str, label: &str, argv: &[&str]) -> TierResult {
    let (passed, duration, log_path) = execute_tier(run_dir, id, label, argv);
    TierResult {
        id: id.into(),
        label: label.into(),
        passed,
        duration,
        log_path,
        skip_note: None,
        not_gated_reason: None,
    }
}

/// Same execution as `run_tier`, for a category whose result is derived
/// (not release-gated — RFC-0.29-001 D5): it still runs for real and
/// `passed` reflects the actual outcome, but the tier is excluded from the
/// PASS/FAIL count either way.
fn run_tier_not_gated(
    run_dir: &Path,
    id: &str,
    label: &str,
    argv: &[&str],
    reason: &str,
) -> TierResult {
    let (passed, duration, log_path) = execute_tier(run_dir, id, label, argv);
    TierResult {
        id: id.into(),
        label: label.into(),
        passed,
        duration,
        log_path,
        skip_note: None,
        not_gated_reason: Some(reason.to_string()),
    }
}

/// `run_tier`'s owned-`String`-argv sibling, for a command line built at
/// runtime (RFC-0.29-001 R1: the bare-metal exclude list is derived, not a
/// fixed-length literal).
fn run_tier_owned(run_dir: &Path, id: &str, label: &str, argv: &[String]) -> TierResult {
    let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
    run_tier(run_dir, id, label, &refs)
}

fn execute_tier(run_dir: &Path, id: &str, label: &str, argv: &[&str]) -> (bool, Duration, PathBuf) {
    let log_path = run_dir.join(format!("{}.log", id));
    print!("[test-all] {:.<55} ", label);
    std::io::stdout().flush().ok();

    let t0 = Instant::now();
    let (passed, output) = capture_command(argv);
    let duration = t0.elapsed();

    // Write the log regardless of pass/fail.
    let header = format!(
        "# fjell test-all — tier: {}\n# command: {}\n# {}\n\n",
        label,
        argv.join(" "),
        format_duration(duration),
    );
    fs::write(&log_path, header + &output).ok();

    let status = if passed { "PASS" } else { "FAIL" };
    println!("{} ({:.1}s)", status, duration.as_secs_f32());

    (passed, duration, log_path)
}

fn capture_command(argv: &[&str]) -> (bool, String) {
    let (prog, rest) = match argv.split_first() {
        Some(pair) => pair,
        None => return (false, "empty command".into()),
    };

    let out = Command::new(prog)
        .args(rest)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output();

    match out {
        Ok(o) => {
            let combined = format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            );
            (o.status.success(), combined)
        }
        Err(e) => (false, format!("spawn error: {}", e)),
    }
}

fn run_silent(argv: &[&str]) -> bool {
    let (prog, rest) = match argv.split_first() {
        Some(pair) => pair,
        None => return false,
    };
    Command::new(prog)
        .args(rest)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// The provenance of this run, in the shape `qemu_run` writes ([`crate::run_info::RunInfo`]). `profile` is `test-all`; `emulator` is what
/// QEMU reported, or -- when no QEMU tier can run -- the reason, never the version of a program that did not run.
fn run_info_of(
    run_dir: &Path,
    args: &[String],
    no_qemu: bool,
    qemu_available: bool,
) -> crate::run_info::RunInfo {
    use crate::run_info as ri;
    let command = std::iter::once("cargo xtask test-all".to_string())
        .chain(args.iter().cloned())
        .collect::<Vec<_>>()
        .join(" ");
    let emulator = if qemu_available {
        ri::emulator_version()
    } else if no_qemu {
        "not run (--no-qemu)".into()
    } else {
        "not run (qemu-system-riscv64 not on PATH)".into()
    };
    ri::RunInfo {
        run_id: run_dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        profile: "test-all".into(),
        commit_sha: ri::git_head_sha(),
        tree_dirty_at_run_time: ri::git_tree_dirty(),
        emulator,
        command,
    }
}

fn make_run_dir() -> PathBuf {
    let ts = timestamp_str();
    let dir = PathBuf::from("tests/runs").join(&ts);
    fs::create_dir_all(&dir).expect("cannot create run dir");
    dir
}

fn timestamp_str() -> String {
    // Use UNIX seconds so we never need chrono.
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs();
    // Format as YYYYMMDD-HHMMSS (approximate UTC from raw epoch).
    let s = secs % 86400;
    let d = secs / 86400;
    let hh = s / 3600;
    let mm = (s % 3600) / 60;
    let ss = s % 60;
    // Days since epoch → approximate date (good enough for a log filename).
    // All arithmetic uses u64; no signed adjustment needed.
    let days = d + 719_468;
    let era = days / 146_097;
    let doe = days - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        year, month, day, hh, mm, ss
    )
}

fn qemu_on_path() -> bool {
    Command::new("qemu-system-riscv64")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

fn format_duration(d: Duration) -> String {
    if d.as_secs() >= 60 {
        format!("{}m {:.0}s", d.as_secs() / 60, d.as_secs() % 60)
    } else {
        format!("{:.1}s", d.as_secs_f32())
    }
}

// ── Summary formatters ────────────────────────────────────────────────────────

fn format_summary(
    results: &[TierResult],
    passed: usize,
    skipped: usize,
    not_gated: usize,
    failed: usize,
) -> String {
    let total = results.len();
    let mut s = String::new();

    s.push_str("═══════════════════════════════════════════════════════════\n");
    s.push_str("                    FJELL TEST-ALL SUMMARY\n");
    s.push_str("═══════════════════════════════════════════════════════════\n");
    s.push('\n');

    // Column headers
    s.push_str(&format!(
        "{:<5} {:<50} {:>6}  {}\n",
        "Tier", "Label", "Time", "Result"
    ));
    s.push_str(&format!("{}\n", "─".repeat(75)));

    for (i, r) in results.iter().enumerate() {
        let result = if let Some(note) = &r.skip_note {
            format!("SKIP ({})", note)
        } else if let Some(reason) = &r.not_gated_reason {
            let outcome = if r.passed { "PASS" } else { "FAIL" };
            format!("{outcome} (not release-gated: {reason})")
        } else if r.passed {
            "PASS".into()
        } else {
            "FAIL ←".into()
        };
        let time = if r.duration == Duration::ZERO {
            String::new()
        } else {
            format!("{:>5.1}s", r.duration.as_secs_f32())
        };
        s.push_str(&format!(
            "{:<5} {:<50} {:>6}  {}\n",
            i + 1,
            &r.label[..r.label.len().min(49)],
            time,
            result
        ));
    }

    s.push_str(&format!("{}\n", "─".repeat(75)));
    s.push_str(&format!(
        "Total: {}  |  PASS: {}  |  FAIL: {}  |  SKIP: {}  |  NOT-GATED: {}\n",
        total, passed, failed, skipped, not_gated
    ));
    s.push('\n');

    if failed == 0 {
        s.push_str("✓ ALL REQUIRED TIERS PASSED\n");
    } else {
        s.push_str("✗ FAILURES DETECTED — check per-tier logs above\n");
    }
    s
}

/// The run, as the one declared type (RFC-0.56-001 D1): serialized by `serde_json`, read back by `run_summary::parse`.
///
/// **The plan it declares is derived here, from `root`'s tree, and is not a parameter**: a caller that handed in the plan could hand in the
/// rows' own ids, which is the tautology RFC-0.56-001 item 7 names, moved to the writer. If the plan cannot be derived the summary
/// declares none, and says so; the reader then refuses it by name rather than judge its rows by themselves.
fn summary_of(results: &[TierResult], run_dir: &Path, root: &Path) -> run_summary::Summary {
    let planned = planned_tier_ids(root).unwrap_or_else(|e| {
        println!(
            "[test-all] note: cannot derive the planned tier ids: {e}; the summary declares none"
        );
        Vec::new()
    });
    // The run's identity is its directory's name (D1): what a release record cites, and what the reader checks the file against.
    let run = run_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    run_summary::Summary::new(
        run,
        planned,
        results
            .iter()
            .map(|r| run_summary::Row {
                id: r.id.clone(),
                label: r.label.clone(),
                passed: r.passed,
                duration_ms: u64::try_from(r.duration.as_millis()).unwrap_or(u64::MAX),
                log: r.log_path.display().to_string(),
                skip_note: r.skip_note.clone(),
                not_gated_reason: r.not_gated_reason.clone(),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_str_has_correct_length() {
        let ts = timestamp_str();
        // YYYYMMDD-HHMMSS = 15 chars
        assert_eq!(ts.len(), 15, "timestamp: {}", ts);
        assert!(ts.chars().nth(8) == Some('-'));
    }

    #[test]
    fn format_duration_short() {
        assert!(format_duration(Duration::from_secs(5)).contains('s'));
    }

    #[test]
    fn format_duration_long() {
        let s = format_duration(Duration::from_secs(125));
        assert!(s.contains('m') && s.contains('s'));
    }

    #[test]
    fn format_summary_contains_headers() {
        let r = vec![TierResult {
            id: "01".into(),
            label: "host tests".into(),
            passed: true,
            duration: Duration::from_secs(3),
            log_path: PathBuf::from("01.log"),
            skip_note: None,
            not_gated_reason: None,
        }];
        let txt = format_summary(&r, 1, 0, 0, 0);
        assert!(txt.contains("PASS"));
        assert!(txt.contains("host tests"));
        assert!(txt.contains("ALL REQUIRED TIERS PASSED"));
    }

    #[test]
    fn format_summary_shows_failures() {
        let r = vec![TierResult {
            id: "01".into(),
            label: "broken".into(),
            passed: false,
            duration: Duration::from_secs(1),
            log_path: PathBuf::from("01.log"),
            skip_note: None,
            not_gated_reason: None,
        }];
        let txt = format_summary(&r, 0, 0, 0, 1);
        assert!(txt.contains("FAIL"));
        assert!(txt.contains("FAILURES DETECTED"));
    }

    /// RFC-0.29-001 D5: a not-release-gated tier's own failure must not be
    /// reported as blocking, and must be visually distinct from both a
    /// plain FAIL and a SKIP (it did run).
    #[test]
    fn format_summary_shows_not_gated_failure_without_blocking() {
        let r = vec![TierResult {
            id: "05-qemu-neg-store".into(),
            label: "QEMU negative: store".into(),
            passed: false,
            duration: Duration::from_secs(1),
            log_path: PathBuf::from("store.log"),
            skip_note: None,
            not_gated_reason: Some("no emitting scenario yet".into()),
        }];
        let txt = format_summary(&r, 0, 0, 1, 0);
        assert!(txt.contains("not release-gated"));
        assert!(txt.contains("ALL REQUIRED TIERS PASSED"));
        assert!(
            !txt.contains("SKIP ("),
            "the row itself must not render as a skip"
        );
    }

    fn tier(id: &str, label: &str) -> TierResult {
        TierResult {
            id: id.into(),
            label: label.into(),
            passed: true,
            duration: Duration::from_millis(1500),
            log_path: PathBuf::from(format!("{id}.log")),
            skip_note: None,
            not_gated_reason: None,
        }
    }

    /// **RFC-0.56-001 D7: the test that says the output is valid parses it.** What this replaces asserted that the text started with `[`,
    /// ended with `]` and contained `"passed":true`, which holds of output that is not JSON. This one writes what `cmd_test_all` writes,
    /// parses it with the one parser, and compares the result to what went in -- including the skip and not-gated keys, and a label
    /// with the control character that broke the writer before.
    #[test]
    fn the_summary_cmd_test_all_writes_parses_back_to_what_it_was() {
        let mut skipped = TierResult::skipped(
            smoke_tier_id("m8"),
            "QEMU smoke: m8",
            "skipped via --no-qemu",
        );
        skipped.log_path = PathBuf::new();
        let mut not_gated = tier("05-qemu-neg-x", "QEMU negative: x");
        not_gated.not_gated_reason = Some("no emitting scenario yet".into());
        let results = vec![
            tier("01-host-lib", "Host library tests"),
            tier("02-proptest", "tier\u{1f}label with \"quotes\" and a \\"),
            skipped,
            not_gated,
        ];
        let run_dir = Path::new("tests/runs/20261208-000000");
        let written = summary_of(&results, run_dir, &workspace_root());
        let planned = planned_tier_ids(&workspace_root()).unwrap();
        let json = written.to_json();
        let parsed = run_summary::parse(&json).expect("what test-all writes, the reader parses");
        assert_eq!(parsed, run_summary::Parsed::Current(written));
        let run_summary::Parsed::Current(back) = parsed else {
            unreachable!()
        };
        assert_eq!(back.run, "20261208-000000", "the run's identity");
        assert_eq!(back.planned, planned);
        assert_eq!(
            back.rows[1].label,
            "tier\u{1f}label with \"quotes\" and a \\"
        );
        assert_eq!(back.rows[0].duration_ms, 1500);
        assert_eq!(
            back.rows[2].skip_note.as_deref(),
            Some("skipped via --no-qemu")
        );
        assert_eq!(
            back.rows[3].not_gated_reason.as_deref(),
            Some("no emitting scenario yet")
        );
    }

    /// **The run declares the tree's plan, not its own rows** (RFC-0.56-001 D3). A run that produced two rows declares all of the tree's
    /// tiers, which is what lets the reader see that it covered two.
    #[test]
    fn the_run_declares_the_trees_plan_and_not_the_rows_it_produced() {
        let results = vec![tier("01-host-lib", "a"), tier("02-proptest", "b")];
        let written = summary_of(&results, Path::new("r"), &workspace_root());
        assert_eq!(written.rows.len(), 2);
        assert_eq!(
            written.planned,
            planned_tier_ids(&workspace_root()).unwrap()
        );
        assert!(written.planned.len() > written.rows.len());
    }

    /// CHECK-011: a run that skipped a tier says so on its last line, and a script can see it.
    #[test]
    fn a_run_that_skipped_a_tier_is_not_complete_and_says_so() {
        assert_eq!(
            not_complete_line(0, 50, false),
            None,
            "a complete run has no such line"
        );
        let l = not_complete_line(9, 50, true).unwrap();
        assert!(
            l.starts_with("test-all: NOT COMPLETE")
                && l.contains("9 of 50")
                && l.contains("--no-qemu was given"),
            "{l}"
        );
        let m = not_complete_line(9, 50, false).unwrap();
        assert!(m.contains("QEMU is not on the PATH"), "{m}");
        // the status: 0 only when everything ran (or the reader asked for the host tiers alone), 3 for a skip nobody asked for, 1 for a failure first
        assert_eq!(exit_status(0, 0, false), 0);
        assert_eq!(
            exit_status(0, 9, true),
            0,
            "--no-qemu: release-rehearsal Gate 15 reads success"
        );
        assert_eq!(
            exit_status(0, 9, false),
            3,
            "QEMU missing: not complete, and not success"
        );
        assert_eq!(exit_status(2, 9, false), 1);
        assert_eq!(exit_status(2, 0, true), 1);
    }

    /// A skipped tier is a row under **its own id**: the reader names the tier that did not run, which `"skip"` for all forty could not.
    #[test]
    fn a_skipped_row_carries_the_id_of_the_tier_it_stands_for() {
        let r = TierResult::skipped(negative_tier_id("audit"), "QEMU negative: audit", "x");
        assert_eq!(r.id, "05-qemu-neg-audit");
        assert_ne!(r.id, "skip");
    }

    /// The plan, and what a run writes as the plan it ran against, are one derivation: this tree's plan is the fixed tiers, then the smoke
    /// profiles, then one per negative category, and its length is the count the README is held to.
    #[test]
    fn the_planned_ids_are_the_derivation_and_the_count_is_their_length() {
        let ids = planned_tier_ids(&workspace_root()).expect("derivable");
        assert_eq!(ids.len(), planned_tier_count(&workspace_root()).unwrap());
        assert_eq!(&ids[..FIXED_TIER_IDS.len()], &FIXED_TIER_IDS[..]);
        assert_eq!(ids[FIXED_TIER_IDS.len()], "04-qemu-smoke-m8");
        assert!(ids.iter().any(|i| i == "05-qemu-neg-boot-control"));
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "no tier id is planned twice");
    }

    /// The fixed list must be the set of fixed-tier ids this file actually uses: scan our own source for
    /// string literals shaped like a tier id (`"0N[a-z]?-name"`, N in 0..=3) and compare. A further fixed
    /// tier (a 03d one) that is pushed but not listed makes the figure the README is checked against
    /// too low, silently -- which is the thing this test exists to prevent.
    #[test]
    fn the_fixed_tier_list_is_the_set_of_fixed_ids_in_this_file() {
        let src = include_str!("test_all.rs");
        let mut found: Vec<String> = Vec::new();
        // Every double-quoted literal anywhere in the file, not only a line that starts with one: a
        // single-line push of a tier must be seen too (a first version of this scan looked only at
        // lines beginning with a quote, and a planted 03d tier slipped past it).
        for (i, piece) in src.split('"').enumerate() {
            if i % 2 == 0 {
                continue; // outside a literal
            }
            let b = piece.as_bytes();
            let shaped = b.len() > 3
                && !piece.ends_with(".log") // a log file's name, not a tier's id
                && b[0] == b'0'
                && (b'0'..=b'3').contains(&b[1])
                && (b[2] == b'-' || (b[2].is_ascii_lowercase() && b[3] == b'-'));
            if shaped && !found.iter().any(|f| f == piece) {
                found.push(piece.to_string());
            }
        }
        found.sort();
        let mut listed: Vec<String> = FIXED_TIER_IDS.iter().map(|s| s.to_string()).collect();
        listed.sort();
        assert_eq!(
            found, listed,
            "a fixed tier id in cmd_test_all is not in FIXED_TIER_IDS (or the reverse)"
        );
    }

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// 0.47 small item C: the README's tier count is a *derived* figure, held by this test.
    /// It fails when the README states a number other than the one `cmd_test_all` plans, and it
    /// fails (rather than passes) when the README states none.
    #[test]
    fn the_readme_tier_count_is_the_derived_one() {
        let readme = fs::read_to_string(workspace_root().join("crates/fjell-os/README.md"))
            .expect("crates/fjell-os/README.md readable");
        let stated = stated_tier_count(&readme)
            .expect("crates/fjell-os/README.md must state its tier count as `N-tier`");
        let derived = planned_tier_count(&workspace_root()).expect("derivable");
        assert_eq!(
            stated,
            derived,
            "crates/fjell-os/README.md says {stated}-tier but `cargo xtask test-all` plans {derived} \
             (fixed {} + smoke {} + negative categories derived from tests/qemu/profiles/)",
            FIXED_TIER_IDS.len(),
            SMOKE_PROFILES.len()
        );
    }

    #[test]
    fn stated_tier_count_reads_the_number_and_refuses_absence() {
        assert_eq!(stated_tier_count("a 35-tier test suite"), Some(35));
        assert_eq!(stated_tier_count("no figure here"), None);
        assert_eq!(stated_tier_count("a -tier suite"), None);
    }

    /// Amendment 8, criterion 29: `qemu-negative` builds unless told not to, and `test-all` builds once and tells it not to, in the argument it passes.
    #[test]
    fn test_all_builds_once_and_says_so_to_every_negative_tier() {
        let argv = negative_argv("store");
        assert_eq!(
            argv,
            ["cargo", "xtask", "qemu-negative", "store", "--no-build"]
        );
        assert_eq!(argv.last().map(String::as_str), Some(qemu_run::NO_BUILD));
        // the one build: `cmd_test_all` runs `cargo xtask build` once, before the smoke and negative tiers
        let src = fs::read_to_string(workspace_root().join("crates/fjell-tools/src/test_all.rs"))
            .unwrap();
        assert_eq!(src.matches("&[\"cargo\", \"xtask\", \"build\"]").count(), 1);
    }

    #[test]
    fn smoke_profiles_non_empty() {
        assert!(!SMOKE_PROFILES.is_empty());
    }

    /// RFC-0.56-002 D4: a `test-all` run's provenance is the one `RunInfo` shape -- `evidence promote --run-dir` reads it back -- and says
    /// what ran: the run's own directory name as its id, `test-all` as its profile, and **why there is no emulator** when none ran, rather
    /// than the version of a program that was not started.
    #[test]
    fn the_runs_provenance_is_the_shared_shape_and_says_why_there_was_no_emulator() {
        let dir = Path::new("tests/runs/20261209-101500");
        let args = vec!["--no-qemu".to_string()];
        let info = run_info_of(dir, &args, true, false);
        let parsed = crate::run_info::RunInfo::parse(&info.render()).unwrap();
        assert_eq!(parsed.run_id, "20261209-101500");
        assert_eq!(parsed.profile, "test-all");
        assert_eq!(parsed.command, "cargo xtask test-all --no-qemu");
        assert_eq!(parsed.emulator.as_deref(), Some("not run (--no-qemu)"));
        assert!(
            parsed.tree_dirty_at_run_time.is_some(),
            "the dirty bit travels with the sha"
        );
        let absent = run_info_of(dir, &[], false, false);
        assert_eq!(absent.emulator, "not run (qemu-system-riscv64 not on PATH)");
        assert_eq!(absent.command, "cargo xtask test-all");
    }
}
