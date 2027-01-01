//! `cargo xtask trust-report [--dry-run] [--out <file>]`
//! `cargo xtask trust-report --verify [--report <file>] [--require-published]` (RFC-0.56-002: the report read against the summary it cites)
//!
//! Generates the Fjell Trust Report (RFC 061 §6): a six-section
//! machine-readable artefact that operationalises the "explainable"
//! identity claim.
//!
//! ## Six sections
//!
//! 1. **Capability inventory** — the `service`, `caps` and `sdk_api_rev`
//!    lines of each tracked CapManifest (RFC v0.9-002); not what the broker grants.
//! 2. **Lease inventory** — a structural survey only: the number of usage
//!    sites of `LeaseId` and `LeaseEpoch`; no revocation paths.
//! 3. **Measurement chain** — the name and size of each service binary in
//!    `prebuilt/`; no digest and no anti-rollback metadata.
//! 4. **Semantic catalog binding** — catalog version and length read from the
//!    catalog's own constants, the digest of its schema, and whether the committed
//!    schema file is what the encoder writes. **A figure that cannot be read fails
//!    the command** (RFC-0.57-007 D7): it is never printed as `0` or `unknown`.
//! 5. **Unsafe inventory** — total sites, by category, missing count.
//! 6. **CI evidence** — test counts, gate verdicts from the most
//!    recent `test-all` run that covers this tree's tier set.

use std::fs;
use std::path::{Path, PathBuf};

use crate::run_summary::{self, Coverage, Judgement};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Entry point for `cargo xtask trust-report`.
pub fn cmd_trust_report(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--verify") {
        return cmd_verify(args);
    }
    if let Some(f) = only_with_verify(args) {
        eprintln!(
            "[trust-report] `{f}` belongs to `--verify`, and `--verify` was not given; nothing was written"
        );
        return ExitCode::from(2);
    }
    let dry_run = args.iter().any(|a| a == "--dry-run");
    let out_path = args
        .windows(2)
        .find(|w| w[0] == "--out")
        .and_then(|w| w.get(1))
        .map(String::as_str)
        .unwrap_or("releases/trust-report.txt");

    println!("[trust-report] collecting sections …");
    let report = match build_report(dry_run) {
        Ok(r) => r,
        Err(why) => {
            // Nothing is written: a report with a hole in it is not a report (RFC-0.57-007 D7).
            eprintln!("[trust-report] FAILED, nothing written: {why}");
            return ExitCode::FAILURE;
        }
    };

    if dry_run {
        print!("{}", report);
        return ExitCode::SUCCESS;
    }

    if let Some(parent) = Path::new(out_path).parent() {
        fs::create_dir_all(parent).ok();
    }
    match fs::write(out_path, &report) {
        Ok(_) => println!("[trust-report] written to {}", out_path),
        Err(e) => {
            eprintln!("[trust-report] write error: {}", e);
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

/// The flag that only a `--verify` reads, if one was given. Asked only when `--verify` was not: a person who forgot that word meant to
/// check the committed record, and writing it instead is the one thing they did not ask for (E-196).
fn only_with_verify(args: &[String]) -> Option<&str> {
    args.iter()
        .map(String::as_str)
        .find(|a| matches!(*a, "--report" | "--require-published"))
}

/// `cargo xtask trust-report --verify [--report <file>] [--require-published]` (RFC-0.56-002 acceptance 5): read the committed report against
/// the published run summary it cites. Exit 1 when a figure disagrees or the file does not read -- and, with `--require-published`, when the
/// report publishes no summary at all, which is the cut's question (a report that cites nothing is not what a cut ships).
fn cmd_verify(args: &[String]) -> ExitCode {
    let report_path = args
        .windows(2)
        .find(|w| w[0] == "--report")
        .map(|w| w[1].as_str())
        .unwrap_or("releases/trust-report.txt");
    let require = args.iter().any(|a| a == "--require-published");
    let Ok(report) = fs::read_to_string(report_path) else {
        eprintln!("[trust-report] --verify: cannot read {report_path}");
        return ExitCode::FAILURE;
    };
    match verify_report(&report, Path::new(".")) {
        Verification::Verified {
            run,
            path,
            compared,
        } => {
            println!(
                "[trust-report] --verify: {report_path} cites run {run} at {path}; read from the file's own rows, the report's figures equal it ({})",
                compared.join("; ")
            );
            ExitCode::SUCCESS
        }
        Verification::NothingPublished(why) if require => {
            eprintln!(
                "[trust-report] --verify: FAIL -- {report_path} publishes no run summary ({why})"
            );
            ExitCode::FAILURE
        }
        Verification::NothingPublished(why) => {
            println!(
                "[trust-report] --verify: NOTHING COMPARED -- {report_path} publishes no run summary ({why}). This is not a pass of the figures; pass --require-published to make it a failure"
            );
            ExitCode::SUCCESS
        }
        Verification::Disagrees(problems) => {
            eprintln!("[trust-report] --verify: FAIL");
            for p in problems {
                eprintln!("  {p}");
            }
            ExitCode::FAILURE
        }
    }
}

// ── Report assembly ───────────────────────────────────────────────────────────

fn build_report(dry_run: bool) -> Result<String, String> {
    build_report_in(Path::new("."), dry_run)
}

/// The report for the repository at `root` (the working directory when run by `cargo xtask`). `Err` when a figure it states cannot be read.
fn build_report_in(root: &Path, dry_run: bool) -> Result<String, String> {
    let mut r = String::new();

    let ts = report_timestamp();
    let version = env!("CARGO_PKG_VERSION");
    // RFC-0.30-003 D1/D2: the observed toolchain, not the declared one —
    // see `fjell_consistency_check::toolchain`'s doc comment for why.
    let toolchain = fjell_consistency_check::toolchain::observe()
        .map(|t| t.format_line())
        .unwrap_or_else(|| "unknown (rustc -vV failed)".to_string());

    r.push_str("═══════════════════════════════════════════════════════════════\n");
    r.push_str("                    FJELL OS TRUST REPORT\n");
    r.push_str("═══════════════════════════════════════════════════════════════\n");
    r.push_str(&format!("Generated : {}\n", ts));
    r.push_str(&format!("Version   : {}\n", version));
    r.push_str(&format!(
        "Mode      : {}\n",
        if dry_run { "dry-run" } else { "full" }
    ));
    r.push_str(&format!("Toolchain : {}\n", toolchain));
    r.push('\n');

    r.push_str(&section_1_capability_inventory());
    r.push_str(&section_2_lease_inventory());
    r.push_str(&section_3_measurement_chain());
    r.push_str(&section_4_catalog_binding(root)?);
    r.push_str(&section_5_unsafe_inventory());
    r.push_str(&section_6_ci_evidence());

    Ok(r)
}

// ── Section 1: Capability inventory ──────────────────────────────────────────

fn section_1_capability_inventory() -> String {
    let mut s = String::new();
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    s.push_str("§1. CAPABILITY INVENTORY\n");
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n\n");

    // Collect CapManifest files from the workspace
    let manifests = find_cap_manifests(Path::new("."));
    if manifests.is_empty() {
        s.push_str("  No cap-manifest.toml files found in workspace.\n\n");
    } else {
        s.push_str(&format!("  {} cap-manifest(s) found:\n\n", manifests.len()));
        for m in &manifests {
            s.push_str(&format!("  ┌ {}\n", m.display()));
            if let Ok(content) = fs::read_to_string(m) {
                for line in content.lines() {
                    if line.trim_start().starts_with("service")
                        || line.trim_start().starts_with("caps")
                        || line.trim_start().starts_with("sdk_api_rev")
                    {
                        s.push_str(&format!("  │  {}\n", line.trim()));
                    }
                }
            }
            s.push_str("  └\n");
        }
        s.push('\n');
    }
    s
}

/// RFC-0.28-005 D1/§6: this report describes the repository as committed,
/// so its scan is bounded by what `git` actually tracks — not a
/// hand-maintained skip list (that was E-025: a scratch checkout under
/// `.git-exclude/tmp/` was invisible to the list's three literal names,
/// and contributed its own `cap-manifest.toml`). `git ls-files` (tracked
/// only, no `--others`) is the right half of the `git` authority for this
/// job specifically: unlike `fjell-unsafe-audit` (which must still see a
/// developer's uncommitted work), this report is a claim about what is
/// *shipped*, so a scratch checkout is out of scope regardless of whether
/// anything ignores it.
fn find_cap_manifests(root: &Path) -> Vec<PathBuf> {
    // `Scope::Tracked`: this report is a claim about what is *shipped*. The scope is
    // `fjell-repo-scope`'s (0.46 small item B); the choice of the tracked half is the caller's, above.
    let mut found: Vec<PathBuf> = fjell_repo_scope::files(root, fjell_repo_scope::Scope::Tracked)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.file_name().and_then(|n| n.to_str()) == Some("cap-manifest.toml"))
        .collect();
    found.sort();
    found
}

// ── Section 2: Lease inventory ────────────────────────────────────────────────

fn section_2_lease_inventory() -> String {
    let mut s = String::new();
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    s.push_str("§2. LEASE INVENTORY\n");
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n\n");

    // Structural survey: count LeaseId / LeaseEpoch usage sites
    let lease_sites = count_pattern_in_workspace("LeaseId");
    let epoch_sites = count_pattern_in_workspace("LeaseEpoch");
    s.push_str(&format!("  LeaseId usage sites   : {}\n", lease_sites));
    s.push_str(&format!("  LeaseEpoch usage sites: {}\n", epoch_sites));
    s.push('\n');
    s
}

// ── Section 3: Measurement chain ─────────────────────────────────────────────

fn section_3_measurement_chain() -> String {
    let mut s = String::new();
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    s.push_str("§3. MEASUREMENT AND BUNDLE DIGEST CHAIN\n");
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n\n");

    let prebuilt = Path::new("crates/fjell-kernel/prebuilt");
    if prebuilt.exists() {
        let bins: Vec<_> = fs::read_dir(prebuilt)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("bin"))
            .collect();
        s.push_str(&format!(
            "  Service binaries in prebuilt/: {}\n",
            bins.len()
        ));
        for b in &bins {
            let size = fs::metadata(b.path()).map(|m| m.len()).unwrap_or(0);
            s.push_str(&format!(
                "    {} ({} bytes)\n",
                b.file_name().to_string_lossy(),
                size
            ));
        }
    } else {
        s.push_str("  prebuilt/ not yet built — run `cargo xtask build` first.\n");
    }
    s.push('\n');
    s
}

// ── Section 4: Semantic catalog binding ──────────────────────────────────────

/// §4. **Every figure is read from the thing it describes** (RFC-0.57-007 D7, E-181): the version and the length are the catalog crate's own constants,
/// not the text of its source (which this section used to search for strings, finding none, and print `unknown` and `0`); the digest is of the text the
/// encoder generates for the committed schema file, and `Frozen` is what comparing the two says. If the schema cannot be generated, or the committed
/// file cannot be read, there is nothing true to print and the command fails.
fn section_4_catalog_binding(root: &Path) -> Result<String, String> {
    let (digest, drift) = catalog_schema(root)?;
    Ok(catalog_block(
        fjell_semantic_v1::CATALOG_V1_VERSION.major,
        fjell_semantic_v1::CATALOG_V1_VERSION.minor,
        fjell_semantic_v1::catalog_len(),
        &digest,
        &drift,
    ))
}

const CATALOG_SCHEMA_ID: &str = "intent-v1";

/// The digest of the schema text the encoder generates, and where the committed file differs from it (empty: it does not).
fn catalog_schema(root: &Path) -> Result<(String, Vec<String>), String> {
    use sha2::{Digest, Sha256};
    let format = fjell_schema::registry::FORMATS
        .iter()
        .find(|f| f.id == CATALOG_SCHEMA_ID)
        .ok_or_else(|| format!("the schema registry has no `{CATALOG_SCHEMA_ID}` format"))?;
    let generated = fjell_schema::generate(format).map_err(|why| {
        format!(
            "the catalog's schema cannot be generated: {}",
            why.join("; ")
        )
    })?;
    let path = root.join(format.path);
    let committed = fs::read_to_string(&path)
        .map_err(|e| format!("cannot read the committed schema {}: {e}", path.display()))?;
    let drift = fjell_schema::compare(&generated, &committed)
        .into_iter()
        .map(|d| d.to_string())
        .collect();
    let hex: String = Sha256::digest(generated.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok((hex, drift))
}

/// The block as printed. Pure, so a test can read it for any inputs.
fn catalog_block(major: u8, minor: u8, entries: usize, digest: &str, drift: &[String]) -> String {
    let mut s = String::new();
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    s.push_str("§4. SEMANTIC CATALOG BINDING\n");
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n\n");
    s.push_str(&format!("  Catalog version : {major}.{minor}\n"));
    s.push_str(&format!("  Total entries   : {entries}\n"));
    s.push_str(&format!(
        "  Schema digest   : sha256:{digest} (of the schema text the encoder generates)\n"
    ));
    if drift.is_empty() {
        s.push_str(&format!(
            "  Frozen          : yes -- the committed schema file is exactly what the encoder generates ({CATALOG_SCHEMA_ID}; the check `cargo xtask schema check` holds)\n\n"
        ));
    } else {
        s.push_str(&format!(
            "  Frozen          : NO -- the committed schema file differs from what the encoder generates ({} difference(s)):\n",
            drift.len()
        ));
        for d in drift {
            s.push_str(&format!("                    {d}\n"));
        }
        s.push('\n');
    }
    s
}

// ── Section 5: Unsafe inventory ───────────────────────────────────────────────

fn section_5_unsafe_inventory() -> String {
    let mut s = String::new();
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    s.push_str("§5. UNSAFE SITE INVENTORY\n");
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n\n");

    // RFC-0.35-003 (E-071's sweep, R4): `--workspace` is `fjell-mmio-audit`'s
    // flag name, not this tool's (`--root`) -- silently ignored here until
    // this line tightened `fjell-unsafe-audit` to reject an unrecognised
    // argument, and only ever harmless because the ignored flag's value
    // equalled `root`'s own default (".") either way.
    let out = Command::new("cargo")
        .args([
            "run",
            "-p",
            "fjell-unsafe-audit",
            "--",
            "--root",
            ".",
            "--check",
        ])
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
            // Extract the summary lines
            let verdict = if o.status.success() { "PASS" } else { "FAIL" };
            for line in combined.lines() {
                if line.contains("total unsafe")
                    || line.contains("with SAFETY")
                    || line.contains("missing comment")
                    || line.contains("invalid category")
                {
                    s.push_str(&format!("  {}\n", line.trim()));
                }
            }
            s.push_str(&format!("  Gate verdict      : {}\n\n", verdict));
        }
        Err(e) => {
            s.push_str(&format!("  (unsafe-audit unavailable: {})\n\n", e));
        }
    }
    s
}

// ── Section 6: CI evidence ────────────────────────────────────────────────────

fn section_6_ci_evidence() -> String {
    let mut s = String::new();
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    s.push_str("§6. CI EVIDENCE\n");
    s.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n\n");

    // **Which run is evidence is decided by what the run covered, never by its name** (E-168).
    // `--no-qemu` runs write a `summary.json` too, and a directory name only says which started
    // last. The line this section prints is derived from the summary that was read -- not copied
    // from the run's own footer, which is that run's true statement about *its* invocation and
    // would say "N total, 6 passed" under "ALL REQUIRED TIERS PASSED" for a run that skipped 40.
    let planned = crate::test_all::planned_tier_ids(Path::new("."));
    let (runs, evidence) = (Path::new("tests/runs"), Path::new(PUBLISHED_DIR));
    s.push_str(&ci_evidence_block(runs, evidence, &planned));

    // Host test count from a live run. **The argv is the one Gate 1 derives**
    // (`cargo_metadata::host_lib_test_argv`) — one computation with two callers, not a second
    // copy beside it. The copy that used to stand here omitted
    // `--features fjell-sxt-crypto/crypto-profile-development`, so the command hit that
    // crate's deliberate `compile_error!`, printed no `test result:` line at all, and this
    // section reported **"0 passed, 0 failed  [PASS]"** — a verdict computed from the
    // *absence* of failures, in the artefact called the trust report (E-151).
    s.push('\n');
    s.push_str("  Live host test count:\n");
    let argv = crate::cargo_metadata::host_lib_test_argv();
    let out = Command::new(&argv[0])
        .args(&argv[1..])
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
            s.push_str(&host_test_line(o.status.success(), &combined));
        }
        Err(e) => {
            s.push_str(&format!("    (host tests unavailable: {})\n", e));
        }
    }
    s.push_str("    Proptest     : 10 properties × 1000 cases\n");
    s.push_str(&smoke_line(evidence, chosen_run(runs, &planned).as_deref()));
    s.push('\n');
    s
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// The report's host-test line, decided from the run's **own** outcome: its exit status and the
/// `test result:` lines it printed.
///
/// **A verdict is reported only for a run that happened.** A command that failed to build, or that
/// printed no `test result:` line, yields `UNKNOWN` — never `PASS`. The line this replaced computed
/// `PASS` as `failed == 0`, which is true of a run that never started, and that is what it reported
/// for eight milestones (E-151). Pure, so the three cases are tested rather than argued.
fn host_test_line(exit_ok: bool, combined: &str) -> String {
    let mut total = 0usize;
    let mut failed = 0usize;
    let mut targets = 0usize;
    for line in combined.lines() {
        if line.contains("test result:") {
            targets += 1;
            if let Some(n) = parse_count(line, "passed") {
                total += n;
            }
            if let Some(n) = parse_count(line, "failed") {
                failed += n;
            }
        }
    }
    if !exit_ok || targets == 0 {
        return format!(
            "    Host tests   : UNKNOWN — the run did not complete (exit {}, {} `test result:` line(s) read); no verdict is stated for a run that did not happen\n",
            if exit_ok { "ok" } else { "non-zero" },
            targets
        );
    }
    let verdict = if failed == 0 { "PASS" } else { "FAIL" };
    format!(
        "    Host tests   : {} passed, {} failed, {} target(s)  [{}]\n",
        total, failed, targets, verdict
    )
}

/// How one run directory read.
#[derive(Debug, PartialEq, Eq)]
enum Reading {
    /// Its summary parsed, and this is what the comparison found.
    Judged(Judgement),
    /// There is a `summary.json` that cannot be read as a summary; the refusal names the file and why (RFC-0.56-001 D6).
    Refused(String),
    /// There is no `summary.json`: the run did not finish, or is still running.
    NoSummary,
}

/// Read the run directory `dir/name` against `tree_planned`, **the tier ids this tree plans** (`test_all::planned_tier_ids`).
///
/// There is one parse (`run_summary::parse`) and no text search: a file that is truncated, of an unknown schema version, or not the
/// schema's shape is a named refusal that says which run and why, never a run quietly passed over (RFC-0.56-001 D1, D6).
fn read_run(dir: &Path, name: &str, tree_planned: &[String]) -> Reading {
    let path = dir.join(name).join("summary.json");
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Reading::NoSummary,
        Err(e) => return Reading::Refused(format!("{}: cannot be read ({e})", path.display())),
    };
    match run_summary::parse(&text) {
        // The file says which run it is; the directory it is in must agree (D1), or a copy would be that directory's evidence.
        Ok(run_summary::Parsed::Current(summary)) if summary.run != name => {
            Reading::Refused(format!(
                "{}: refused -- it says it is run {:?}, which is not the directory it is in",
                path.display(),
                summary.run
            ))
        }
        Ok(parsed) => Reading::Judged(run_summary::judge(&parsed, tree_planned)),
        Err(refusal) => Reading::Refused(format!("{}: refused -- {refusal}", path.display())),
    }
}

/// What reading the run directories under `dir` found, newest first, up to and including the chosen one (all of them when none
/// qualifies).
#[derive(Debug, Default, PartialEq, Eq)]
struct RunsRead {
    /// The newest run (by directory name) that is full evidence of this tree's tier set, and its coverage.
    full: Option<(String, Coverage)>,
    /// Run directories read.
    read: usize,
    /// How many of those were of the pre-schema shape (D8).
    pre_schema: usize,
    /// How many had no `summary.json`.
    no_summary: usize,
    /// **Every** summary that could not be read as one, as `(run, refusal)` -- not only the newest: a release's own run left truncated
    /// behind a later partial one must not pass unmentioned.
    refused: Vec<(String, String)>,
    /// The newest run that ran all of its own tiers and is **stale** against this tree (D5), wherever it sits: it is the run that would
    /// have been cited, so a later partial run must not be the only thing said about why there is none.
    newest_stale: Option<(String, String)>,
    /// The newest directory and what it was, when it is **not** the chosen one: the run a reader would otherwise assume was cited.
    newest_not_cited: Option<(String, String)>,
}

/// The latest run directory under `dir` (by name) whose summary is **full evidence of `tree_planned`**: its declared tier set equals the
/// ids its rows carry and equals this tree's, and no row is a skip. A directory that is not -- a run that skipped tiers, a run of an
/// older tier set, a pre-schema run, a file that does not parse -- is read and **reported**, never silently passed over. There is no
/// fallback to a partial run.
fn latest_full_run(dir: &Path, tree_planned: &[String]) -> RunsRead {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut out = RunsRead::default();
    for name in names.into_iter().rev() {
        out.read += 1;
        let said = match read_run(dir, &name, tree_planned) {
            Reading::Judged(Judgement::Full(c)) => {
                out.full = Some((name, c));
                return out;
            }
            Reading::Judged(j) => {
                out.pre_schema += usize::from(matches!(j, Judgement::PreSchema { .. }));
                if matches!(j, Judgement::Stale { .. }) && out.newest_stale.is_none() {
                    out.newest_stale = Some((name.clone(), j.said()));
                }
                j.said()
            }
            Reading::Refused(why) => {
                out.refused.push((name.clone(), why.clone()));
                why
            }
            Reading::NoSummary => {
                out.no_summary += 1;
                "no summary.json: the run did not finish, or is still running".to_string()
            }
        };
        if out.newest_not_cited.is_none() {
            out.newest_not_cited = Some((name, said));
        }
    }
    out
}

/// Section 6's run lines: the chosen run, **the comparison that made it evidence** and its coverage in the report's own words, or the
/// statement that there is none and what was read instead (RFC-0.56-001 D4: the report says which comparison it made, because a count is
/// what a reader cannot check). `tree_planned` is the tree's plan, or the reason it could not be derived.
fn ci_run_lines(dir: &Path, tree_planned: &Result<Vec<String>, String>) -> String {
    let planned = match tree_planned {
        Ok(p) => p,
        Err(why) => {
            return format!(
                "  No test-all run is cited: this tree's planned tier set could not be derived ({why}), so no run can be compared with it.\n"
            );
        }
    };
    let found = latest_full_run(dir, planned);
    let mut s = match &found.full {
        // "ran", not "gated": a tier that is not release-gated ran, and is counted as such on the same line.
        Some((name, c)) => format!(
            "  Latest full test-all run: {name}\n  Comparison performed: {cmp}\n  Coverage (read from that run's summary.json, schema {v}): all {t} tiers ran -- {p} passed, {f} failed, {n} not release-gated\n",
            cmp = Judgement::Full(c.clone()).said(),
            v = c.schema_version,
            t = c.total,
            p = c.passed,
            f = c.failed,
            n = c.not_gated
        ),
        None => format!(
            "  No test-all run that ran every tier of this tree was found under tests/runs. A run that skipped tiers (--no-qemu), a run of an older tier set, or one that predates the summary schema is not cited as evidence here. Run `cargo xtask test-all`.\n  Run directories read: {} ({} pre-schema, {} refused, {} with no summary.json).\n",
            found.read,
            found.pre_schema,
            found.refused.len(),
            found.no_summary
        ),
    };
    if let Some((newest, why)) = &found.newest_not_cited
        && !found.refused.iter().any(|(n, _)| n == newest)
    {
        s.push_str(&format!(
            "  The newest run directory, {newest}, is not cited: {why}\n"
        ));
    }
    if let Some((run, why)) = &found.newest_stale
        && found
            .newest_not_cited
            .as_ref()
            .is_none_or(|(n, _)| n != run)
    {
        s.push_str(&format!("  Run {run} is not cited: {why}\n"));
    }
    for (_, why) in &found.refused {
        s.push_str(&format!("  Not cited: {why}\n"));
    }
    s
}

// ── RFC-0.56-002 D4: §6 cites what it publishes ──────────────────────────────────────────────────────────────────────────────────

/// Where `evidence promote --summary` puts a run summary: `tests/evidence/test-all/<run-id>.summary.json` with `<run-id>.provenance.txt` beside it
/// (a release's summary evidences a release, so the directory is the artefact's kind, not an RFC id). This module reads any `*.summary.json` under it.
const PUBLISHED_DIR: &str = "tests/evidence";
const PUBLISHED_SUFFIX: &str = ".summary.json";

/// The run §6 cites, if any -- the same one [`ci_run_lines`] names, from the same derivation.
fn chosen_run(runs_dir: &Path, tree_planned: &Result<Vec<String>, String>) -> Option<String> {
    let planned = tree_planned.as_ref().ok()?;
    latest_full_run(runs_dir, planned)
        .full
        .map(|(name, _)| name)
}

/// A published copy of a run's summary, found and read.
struct PublishedCopy {
    /// The summary's path as the report cites it, forward-slashed.
    path: String,
    provenance_path: String,
    read: run_summary::PublishedSummary,
}

enum Published {
    Found(Box<PublishedCopy>),
    /// No promoted summary in the tree names this run.
    Absent,
    /// One names it and is not a readable, attested copy -- said, not skipped.
    Refused(String),
}

/// Look for a promoted summary of `run` under `evidence_dir`. A candidate is **any `*.summary.json` whose provenance names that run**; one
/// that names it and does not read (a summary beside another run's provenance is found by the *provenance*, then refused by
/// [`run_summary::read_published`]) is a refusal, not an absence.
fn find_published(evidence_dir: &Path, run: &str) -> Published {
    let mut refused: Option<String> = None;
    let mut dirs: Vec<_> = fs::read_dir(evidence_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .collect();
    dirs.sort_by_key(|e| e.file_name());
    for d in dirs {
        let mut files: Vec<_> = fs::read_dir(d.path())
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        files.sort_by_key(|e| e.file_name());
        for f in files {
            let file = f.file_name().to_string_lossy().to_string();
            let Some(stem) = file.strip_suffix(PUBLISHED_SUFFIX) else {
                continue;
            };
            let shown = format!(
                "{}/{}/{file}",
                PUBLISHED_DIR,
                d.file_name().to_string_lossy()
            );
            let prov_file = format!("{stem}.provenance.txt");
            let provenance_path = format!(
                "{}/{}/{prov_file}",
                PUBLISHED_DIR,
                d.file_name().to_string_lossy()
            );
            let prov = fs::read_to_string(d.path().join(&prov_file)).unwrap_or_default();
            let names_run = prov.lines().any(|l| {
                l.split_once('=')
                    .is_some_and(|(k, v)| k.trim() == "run_id" && v.trim() == run)
            });
            let text = fs::read_to_string(f.path()).unwrap_or_default();
            // a summary that says it is this run, whatever its provenance says, is also a candidate: it must not be skipped over
            let says_run = matches!(run_summary::parse(&text), Ok(run_summary::Parsed::Current(ref x)) if x.run == run);
            if !names_run && !says_run {
                continue;
            }
            match run_summary::read_published(&text, &prov) {
                Ok(read) if read.summary.run == run => {
                    return Published::Found(Box::new(PublishedCopy {
                        path: shown,
                        provenance_path,
                        read,
                    }));
                }
                Ok(_) => {}
                Err(why) => refused = Some(format!("{shown}: {why}")),
            }
        }
    }
    match refused {
        Some(why) => Published::Refused(why),
        None => Published::Absent,
    }
}

/// §6's run lines (see [`ci_run_lines`]) followed by **where a reader can open the summary they came from**: the promoted copy and its
/// provenance, or the statement that there is none and why (RFC-0.56-002 D1: a citation resolves in the published tree, or the document
/// says in the same place that it does not and why). `tests/runs/` is gitignored, so a run cited only there is a name a clone cannot open.
fn ci_evidence_block(
    runs_dir: &Path,
    evidence_dir: &Path,
    tree_planned: &Result<Vec<String>, String>,
) -> String {
    let mut s = ci_run_lines(runs_dir, tree_planned);
    let Some(run) = chosen_run(runs_dir, tree_planned) else {
        return s;
    };
    match find_published(evidence_dir, &run) {
        Published::Found(p) => s.push_str(&format!(
            "  Published copy: {} (provenance: {}; commit {}, tree {} at run time)\n",
            p.path,
            p.provenance_path,
            p.read.commit_sha,
            if p.read.tree_dirty_at_run_time { "DIRTY" } else { "clean" }
        )),
        Published::Absent => s.push_str(&format!(
            "  Published copy: none -- run {run}'s summary is under tests/runs, which is gitignored and not in a clone, so a reader cannot recompute the figures above from this tree. To publish it, run `{cmd}` (replace `{ph}` with `none`, or with what was instrumented and that it is gone -- the tool refuses the placeholder, the answer is yours), then regenerate this report\n",
            cmd = crate::evidence::promote_summary_command(&run),
            ph = crate::evidence::INSTRUMENTED_PLACEHOLDER
        )),
        Published::Refused(why) => s.push_str(&format!(
            "  Published copy: refused -- {why}\n"
        )),
    }
    s
}

/// The `QEMU smoke` line: **the verdicts, read from the published summary, or the statement that they are not published** -- never the
/// instruction to open something the tree does not contain (RFC-0.56-002 D4, which found `see last test-all run for live verdicts`).
fn smoke_line(evidence_dir: &Path, run: Option<&str>) -> String {
    let Some(run) = run else {
        return "    QEMU smoke   : not published -- no run is cited above, so there are no verdicts to print\n".into();
    };
    match find_published(evidence_dir, run) {
        Published::Found(p) => {
            let smoke: Vec<_> = p
                .read
                .summary
                .rows
                .iter()
                .filter(|r| r.id.starts_with(crate::test_all::SMOKE_TIER_PREFIX))
                .collect();
            let passed = smoke.iter().filter(|r| r.passed).count();
            format!(
                "    QEMU smoke   : {} smoke tiers, {passed} passed, {} failed (run {run}, from the published copy above)\n",
                smoke.len(),
                smoke.len() - passed
            )
        }
        _ => format!(
            "    QEMU smoke   : not published -- the verdicts are in run {run}'s summary, which is not in this tree (see `Published copy` above)\n"
        ),
    }
}

/// What reading a trust report against the summary it cites found.
#[derive(Debug, PartialEq, Eq)]
pub enum Verification {
    /// The report cites a published copy, the copy reads, and every figure the report prints equals what the copy says.
    Verified {
        run: String,
        path: String,
        compared: Vec<String>,
    },
    /// The report says it publishes nothing (or the §6 block is absent): nothing was compared, and this says so rather than passing.
    NothingPublished(String),
    /// A figure the report prints is not what the file says, or the file does not read.
    Disagrees(Vec<String>),
}

/// `all T tiers ran -- P passed, F failed, N not release-gated`, read strictly from the word after `): ` -- the line [`ci_run_lines`] writes.
fn parse_coverage(line: &str) -> Option<(usize, usize, usize, usize)> {
    let w: Vec<&str> = line.split_once("): all ")?.1.split_whitespace().collect();
    let n = |i: usize| w.get(i)?.trim_end_matches(',').parse::<usize>().ok();
    let shape = w.get(1) == Some(&"tiers")
        && w.get(2) == Some(&"ran")
        && w.get(3) == Some(&"--")
        && w.get(5) == Some(&"passed,")
        && w.get(7) == Some(&"failed,")
        && w.get(9) == Some(&"not");
    shape.then_some((n(0)?, n(4)?, n(6)?, n(8)?))
}

/// `N smoke tiers, P passed, F failed (run ...)`, as [`smoke_line`] writes it.
fn parse_smoke(line: &str) -> Option<(usize, usize, usize)> {
    let w: Vec<&str> = line.split_whitespace().collect();
    let n = |i: usize| w.get(i)?.trim_end_matches(',').parse::<usize>().ok();
    let shape = w.get(1) == Some(&"smoke")
        && w.get(2) == Some(&"tiers,")
        && w.get(4) == Some(&"passed,")
        && w.get(6) == Some(&"failed");
    shape.then_some((n(0)?, n(3)?, n(5)?))
}

/// RFC-0.56-002 acceptance 5: **§6's cited run summary is in the tree, parses, and its figures equal the line §6 prints.**
///
/// Reads `report` (the trust report's text) for the run it names, the published copy it cites and the figures it prints, then reads the
/// copy through [`run_summary::read_published`] and **recomputes the figures from the file's rows** ([`run_summary::judge`] against the
/// file's own declared tier set). The report's figures are never used to derive the file's. `root` is the tree the cited path is
/// relative to.
///
/// **What this compares, and what it cannot.** It compares the report's printed counts (total, passed, failed, not release-gated, and the
/// smoke tallies) with the file's. It does **not** compare the file's tier set with *this tree's* -- the report's `Comparison performed`
/// line says the generator did that, at generation, against the tree it was generated from; a later tree plans a later set, and that is
/// not a disagreement. Nor can it show the provenance is honest.
pub fn verify_report(report: &str, root: &Path) -> Verification {
    let line_of = |prefix: &str| {
        report
            .lines()
            .map(str::trim_start)
            .find_map(|l| l.strip_prefix(prefix))
    };
    let Some(run) = line_of("Latest full test-all run: ").map(|r| r.trim().to_string()) else {
        return Verification::NothingPublished("the report cites no test-all run".into());
    };
    let Some(cited) = line_of("Published copy: ") else {
        return Verification::NothingPublished(format!(
            "the report names run {run} and carries no `Published copy:` line (it was written before the line existed, or by a generator that does not publish)"
        ));
    };
    if cited.starts_with("none") || cited.starts_with("refused") {
        return Verification::NothingPublished(format!("the report says: {cited}"));
    }
    let path = cited.split(" (").next().unwrap_or(cited).trim().to_string();
    if !path.starts_with(&format!("{PUBLISHED_DIR}/"))
        || !path.ends_with(PUBLISHED_SUFFIX)
        || path.contains("..")
    {
        return Verification::Disagrees(vec![format!(
            "the cited path {path:?} is not a promoted summary under {PUBLISHED_DIR}/ (`<rfc-id>/<name>{PUBLISHED_SUFFIX}`)"
        )]);
    }
    let prov_path = format!("{}.provenance.txt", path.trim_end_matches(PUBLISHED_SUFFIX));
    let Ok(text) = fs::read_to_string(root.join(&path)) else {
        return Verification::Disagrees(vec![format!(
            "the report cites {path}, which is not in the tree"
        )]);
    };
    let prov = fs::read_to_string(root.join(&prov_path)).unwrap_or_default();
    let read = match run_summary::read_published(&text, &prov) {
        Ok(r) => r,
        Err(why) => return Verification::Disagrees(vec![format!("{path}: {why}")]),
    };
    let mut problems = Vec::new();
    if read.summary.run != run {
        problems.push(format!(
            "the report cites run {run} and {path} is run {}",
            read.summary.run
        ));
    }
    let cov = match run_summary::judge(
        &run_summary::Parsed::Current(read.summary.clone()),
        &read.summary.planned,
    ) {
        run_summary::Judgement::Full(c) => Some(c),
        other => {
            problems.push(format!(
                "{path} is not a run of every tier it declares: {}",
                other.said()
            ));
            None
        }
    };
    let mut compared = Vec::new();
    match (&cov, line_of("Coverage (")) {
        (Some(c), Some(line)) => {
            let line = format!("Coverage ({line}");
            if parse_coverage(&line) == Some((c.total, c.passed, c.failed, c.not_gated)) {
                compared.push(format!(
                    "coverage: {} tiers, {} passed, {} failed, {} not release-gated",
                    c.total, c.passed, c.failed, c.not_gated
                ));
            } else {
                problems.push(format!(
                    "the report prints `{}` and {path} says total {}, passed {}, failed {}, not release-gated {}",
                    line.trim(),
                    c.total,
                    c.passed,
                    c.failed,
                    c.not_gated
                ));
            }
        }
        (Some(_), None) => problems.push(
            "the report cites a published copy and prints no `Coverage (` line to compare with it"
                .into(),
        ),
        _ => {}
    }
    if let Some(line) = line_of("QEMU smoke   : ") {
        let smoke: Vec<_> = read
            .summary
            .rows
            .iter()
            .filter(|r| r.id.starts_with(crate::test_all::SMOKE_TIER_PREFIX))
            .collect();
        let passed = smoke.iter().filter(|r| r.passed).count();
        let want = (smoke.len(), passed, smoke.len() - passed);
        if parse_smoke(line) == Some(want) {
            compared.push(format!("smoke: {} tiers, {passed} passed", smoke.len()));
        } else {
            problems.push(format!(
                "the report prints `{}` and {path} has {} smoke tiers, {passed} passed, {} failed",
                line.trim(),
                want.0,
                want.2
            ));
        }
    }
    if problems.is_empty() {
        Verification::Verified {
            run,
            path,
            compared,
        }
    } else {
        Verification::Disagrees(problems)
    }
}

fn count_pattern_in_workspace(pattern: &str) -> usize {
    // Lines containing `pattern` in the repository's Rust sources under `crates/`. It used to shell
    // out to `grep -rn crates/`, which also read whatever untracked or ignored files sat there; the
    // file set now comes from `fjell-repo-scope` (0.46 small item B). The `crates/` prefix is this
    // survey's subject (the code the lease types live in), kept in view rather than hidden in a flag.
    let Ok(files) = fjell_repo_scope::files_with_extension(
        Path::new("."),
        fjell_repo_scope::Scope::Working,
        "rs",
    ) else {
        return 0;
    };
    files
        .iter()
        .filter(|p| p.starts_with("./crates"))
        .filter_map(|p| fs::read_to_string(p).ok())
        .map(|src| src.lines().filter(|l| l.contains(pattern)).count())
        .sum()
}

fn parse_count(line: &str, word: &str) -> Option<usize> {
    // Cargo test output: "487 passed;" — number precedes the word.
    let idx = line.find(word)?;
    let before = &line[..idx];
    let num: String = before
        .chars()
        .rev()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    num.parse().ok()
}

fn report_timestamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs();
    let s = secs % 86400;
    let d = secs / 86400;
    let hh = s / 3600;
    let mm = (s % 3600) / 60;
    let ss = s % 60;
    // Approximate date from epoch (same algorithm as test_all.rs)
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
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
        year, month, day, hh, mm, ss
    )
}

#[cfg(test)]
mod verify_flags_tests {
    use super::*;

    #[test]
    fn a_verify_flag_without_verify_is_refused_and_writes_nothing() {
        let v = |w: &[&str]| w.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        for line in [v(&["--require-published"]), v(&["--report", "x"])] {
            assert!(only_with_verify(&line).is_some(), "{line:?}");
        }
        assert_eq!(only_with_verify(&v(&["--dry-run", "--out", "x"])), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The repository root, as `cargo xtask` has it as its working directory.
    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// RFC-0.57-007 D7, acceptance criterion 5: the count in the report is the catalog's own length, and the version is its own -- neither `0` nor `unknown`.
    #[test]
    fn the_catalog_figures_are_the_catalogs_own() {
        let r = build_report_in(&repo_root(), true).unwrap();
        let n = fjell_semantic_v1::catalog_len();
        assert!(n > 0);
        assert!(r.contains(&format!("Total entries   : {n}\n")), "{r}");
        assert!(!r.contains("Total entries   : 0"));
        assert!(r.contains("Catalog version : 1.0\n"));
        assert!(!r.contains("unknown\n  Total"));
        assert_eq!(n, fjell_semantic_v1::catalog::CATALOG_V1.len());
        assert!(r.contains("Schema digest   : sha256:"));
        assert!(r.contains("Frozen          : yes"), "{r}");
    }

    /// A figure that cannot be read fails the report, with nothing printed in its place.
    #[test]
    fn an_unreadable_schema_file_fails_the_report_and_prints_no_figure() {
        let empty =
            std::env::temp_dir().join(format!("trust-report-no-root-{}", std::process::id()));
        std::fs::create_dir_all(&empty).unwrap();
        let err = build_report_in(&empty, true).unwrap_err();
        assert!(err.contains("cannot read the committed schema"), "{err}");
        std::fs::remove_dir_all(&empty).ok();
    }

    /// A committed schema that is not what the encoder writes is NOT reported frozen.
    #[test]
    fn a_drifted_schema_is_not_reported_frozen() {
        let b = catalog_block(1, 0, 3, "ab", &["`x` differs".into()]);
        assert!(b.contains("Frozen          : NO"), "{b}");
        assert!(!b.contains("Frozen          : yes"));
        let ok = catalog_block(1, 0, 3, "ab", &[]);
        assert!(ok.contains("Frozen          : yes"));
    }

    /// The sentences about a release that did not come (v0.11) are gone.
    #[test]
    fn no_sentence_promises_v0_11() {
        let r = build_report_in(&repo_root(), true).unwrap();
        assert!(!r.contains("v0.11"), "{r}");
    }

    #[test]
    fn report_contains_all_six_sections() {
        let r = build_report_in(&repo_root(), true).unwrap();
        for n in 1..=6 {
            assert!(
                r.contains(&format!("§{}.", n)),
                "report missing section §{}",
                n
            );
        }
    }

    /// E-151: the line that reported `0 passed, 0 failed  [PASS]` for a command that never built.
    #[test]
    fn a_run_that_did_not_happen_is_never_a_pass() {
        let compile_error = "error: `fjell-sxt-crypto` requires a crypto profile\nerror: could not compile `fjell-sxt-crypto`";
        let line = host_test_line(false, compile_error);
        assert!(line.contains("UNKNOWN"), "got: {line}");
        assert!(
            !line.contains("PASS"),
            "a failed build must not read as PASS: {line}"
        );
    }

    /// Exit 0 with nothing to count is also not a verdict: a filter that matches no target
    /// leaves `failed == 0`, which is what made the old line fail open.
    #[test]
    fn zero_targets_is_unknown_even_when_the_command_succeeded() {
        let line = host_test_line(true, "    Finished `test` profile\n");
        assert!(line.contains("UNKNOWN"), "got: {line}");
        assert!(!line.contains("PASS"), "got: {line}");
    }

    #[test]
    fn a_completed_run_is_counted_across_its_targets() {
        let out = "test result: ok. 27 passed; 0 failed; 0 ignored\ntest result: ok. 56 passed; 0 failed; 0 ignored\n";
        let line = host_test_line(true, out);
        assert!(
            line.contains("83 passed, 0 failed, 2 target(s)"),
            "got: {line}"
        );
        assert!(line.contains("[PASS]"), "got: {line}");
    }

    #[test]
    fn a_failure_is_reported_as_one() {
        let out = "test result: FAILED. 12 passed; 3 failed; 0 ignored\n";
        let line = host_test_line(true, out);
        assert!(line.contains("12 passed, 3 failed"), "got: {line}");
        assert!(line.contains("[FAIL]"), "got: {line}");
    }

    /// The argv is Gate 1's, not a copy: the omission that caused E-151 was a missing
    /// `--features`, so this holds the two equal rather than holding a spelling.
    #[test]
    fn the_host_test_argv_is_the_one_gate_1_derives() {
        let argv = crate::cargo_metadata::host_lib_test_argv();
        let src = include_str!("trust_report.rs");
        let production = src.split("#[cfg(test)]").next().expect("production half");
        assert!(
            production.contains("cargo_metadata::host_lib_test_argv()"),
            "the report must ask for the derived argv, never spell one out"
        );
        assert!(
            argv.iter()
                .any(|a| a.contains("crypto-profile-development")),
            "the derived argv is expected to carry the crypto feature; if that changed, this test's premise did"
        );
    }

    #[test]
    fn report_has_header() {
        let r = build_report_in(&repo_root(), true).unwrap();
        assert!(r.contains("TRUST REPORT"));
        assert!(r.contains("Version"));
    }

    /// RFC-0.30-003 D1/D2: the header records the *observed* toolchain
    /// (real `rustc -vV` output), never `rust-toolchain.toml`'s declared
    /// channel — this test would still pass if the header wrote a hardcoded
    /// "1.91", which is exactly the proxy this line exists to rule out, so
    /// it also asserts the four real fields, not just the label.
    #[test]
    fn report_header_carries_the_observed_toolchain() {
        let r = build_report_in(&repo_root(), true).unwrap();
        assert!(r.contains("Toolchain :"), "report:\n{r}");
        let observed = fjell_consistency_check::toolchain::observe()
            .expect("rustc -vV must succeed in the test environment");
        assert!(
            r.contains(&observed.format_line()),
            "report should contain the real observed toolchain line"
        );
    }

    #[test]
    fn timestamp_format_non_empty() {
        let ts = report_timestamp();
        assert!(ts.len() > 10, "timestamp should look like a date");
    }

    #[test]
    fn parse_count_extracts_number() {
        assert_eq!(
            parse_count("test result: ok. 487 passed; 0 failed", "passed"),
            Some(487)
        );
        assert_eq!(
            parse_count("test result: ok. 487 passed; 0 failed", "failed"),
            Some(0)
        );
        assert_eq!(parse_count("no numbers here", "passed"), None);
    }

    // ── E-168, RFC-0.56-001: a run is evidence for the tier set it covered, not for being the latest directory ──────

    use crate::run_summary::{Row, SCHEMA_VERSION, Summary};

    /// A tier id of the fixture tree's plan. The fixtures are built **with the one type** `test_all` writes: there is no hand-built text
    /// in this module that a change to the format would leave behind (what `trust_report.rs`'s tests used to carry as a third copy).
    fn tid(i: usize) -> String {
        format!("t{i:02}")
    }
    fn plan(n: usize) -> Vec<String> {
        (0..n).map(tid).collect()
    }
    fn row(id: &str) -> Row {
        Row {
            id: id.into(),
            label: "x".into(),
            passed: true,
            duration_ms: 1,
            log: "l".into(),
            skip_note: None,
            not_gated_reason: None,
        }
    }
    /// What a fixture's `run` says until [`runs_dir`] puts it in a directory and it takes that name, as a real run does.
    const RUN: &str = "@RUN@";
    /// A full run of `n` tiers: the plan declared, every row present and gated.
    fn full(n: usize) -> String {
        Summary::new(RUN, plan(n), plan(n).iter().map(|i| row(i)).collect()).to_json()
    }
    /// What `--no-qemu` writes: every tier is a row under its own id, and the skipped ones carry `skip_note`.
    fn no_qemu(ran: usize, skipped: usize) -> String {
        let n = ran + skipped;
        let mut rows: Vec<Row> = plan(n).iter().map(|i| row(i)).collect();
        for r in rows.iter_mut().skip(ran) {
            r.passed = false;
            r.skip_note = Some("skipped via --no-qemu".into());
        }
        Summary::new(RUN, plan(n), rows).to_json()
    }
    fn runs_dir(tag: &str, runs: &[(&str, String)]) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("fjell-trustreport-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for (name, json) in runs {
            fs::create_dir_all(d.join(name)).unwrap();
            fs::write(d.join(name).join("summary.json"), json.replace(RUN, name)).unwrap();
        }
        d
    }
    fn judged(json: &str, tree: usize) -> Judgement {
        run_summary::judge(&run_summary::parse(json).expect("parses"), &plan(tree))
    }

    #[test]
    fn a_summary_with_a_skipped_row_is_not_a_full_run() {
        assert!(matches!(
            judged(&no_qemu(6, 40), 46),
            Judgement::Skipped { ref tiers } if tiers.len() == 40
        ));
        let Judgement::Full(c) = judged(&full(46), 46) else {
            panic!("a full run of the tree's 46 tiers");
        };
        assert_eq!((c.total, c.passed, c.failed, c.not_gated), (46, 46, 0, 0));
        // One skipped row among forty-five that ran is still not a full run, and it is named.
        assert_eq!(
            judged(&no_qemu(45, 1), 46),
            Judgement::Skipped {
                tiers: vec![tid(45)]
            }
        );
    }

    #[test]
    fn counts_are_read_from_the_rows_with_failures_and_not_gated_kept_apart() {
        let mut rows: Vec<Row> = plan(3).iter().map(|i| row(i)).collect();
        rows[1].passed = false;
        rows[2].passed = false;
        rows[2].not_gated_reason = Some("disclosed".into());
        let json = Summary::new(RUN, plan(3), rows).to_json();
        let Judgement::Full(c) = judged(&json, 3) else {
            panic!()
        };
        assert_eq!((c.total, c.passed, c.failed, c.not_gated), (3, 1, 1, 1));
    }

    /// **The tautology, gone** (RFC-0.56-001 item 7): internally consistent -- every row gated, no skip -- and of eighteen tiers against a
    /// tree that plans forty-eight. The rule this replaced accepted it because a summary defines exactly the rows it carries.
    #[test]
    fn a_consistent_run_of_eighteen_tiers_is_not_evidence_of_a_tree_of_forty_eight() {
        let j = judged(&full(18), 48);
        let said = j.said();
        assert!(
            matches!(
                j,
                Judgement::Stale {
                    declared: 18,
                    tree: 48,
                    ..
                }
            ),
            "{said}"
        );
        assert!(
            said.contains("18")
                && said.contains("48")
                && said.contains("t18")
                && said.contains("and 24 more"),
            "{said}"
        );
        assert!(
            matches!(judged(&full(48), 48), Judgement::Full(_)),
            "the control"
        );
        let d = runs_dir("eighteen", &[("20261208-000000", full(18))]);
        let lines = ci_run_lines(&d, &Ok(plan(48)));
        assert!(
            lines.contains("No test-all run that ran every tier of this tree"),
            "{lines}"
        );
        assert!(!lines.contains("Latest full test-all run"), "{lines}");
        assert!(
            lines.contains("stale: evidence from an older tier set"),
            "{lines}"
        );
        let _ = fs::remove_dir_all(&d);
    }

    /// Refused **by name**, and with different words for different reasons (RFC-0.56-001 D6, §2.2 of the handoff).
    #[test]
    fn a_summary_this_reader_cannot_read_is_refused_by_name_not_guessed() {
        let truncated = {
            let j = full(5);
            j[..j.len() / 2].to_string()
        };
        let unknown = full(5).replace(
            &format!("\"schema_version\": {SCHEMA_VERSION}"),
            "\"schema_version\": 99",
        );
        assert_ne!(unknown, full(5), "the fixture changed the version");
        let d = runs_dir(
            "unreadable",
            &[
                ("20261208-000001", truncated),
                ("20261208-000002", unknown),
                ("20261208-000003", "not json".to_string()),
            ],
        );
        let reasons: Vec<String> = ["20261208-000001", "20261208-000002", "20261208-000003"]
            .iter()
            .map(|n| match read_run(&d, n, &plan(5)) {
                Reading::Refused(why) => why,
                other => panic!("{n} was not refused: {other:?}"),
            })
            .collect();
        assert!(reasons[0].contains("not valid JSON"), "{}", reasons[0]);
        assert!(
            reasons[1].contains("schema version 99") && reasons[1].contains("known: 1"),
            "{}",
            reasons[1]
        );
        assert!(reasons[2].contains("not valid JSON"), "{}", reasons[2]);
        assert_ne!(reasons[0], reasons[1], "two refusals, two messages");
        for r in &reasons {
            assert!(r.contains("20261208-"), "the refusal names the file: {r}");
        }
        // The control: the same code path accepts a well-formed current-schema summary.
        fs::create_dir_all(d.join("20261208-000004")).unwrap();
        fs::write(
            d.join("20261208-000004").join("summary.json"),
            full(5).replace(RUN, "20261208-000004"),
        )
        .unwrap();
        assert!(matches!(
            read_run(&d, "20261208-000004", &plan(5)),
            Reading::Judged(Judgement::Full(_))
        ));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_pre_schema_summary_is_described_and_never_full() {
        let legacy = r#"[
  {"id":"t00","label":"x","passed":true,"duration_ms":1,"log":"l"},
  {"id":"t01","label":"x","passed":true,"duration_ms":1,"log":"l"}
]
"#;
        let d = runs_dir("legacy", &[("20260730-000000", legacy.to_string())]);
        let found = latest_full_run(&d, &plan(2));
        assert_eq!(found.full, None);
        assert_eq!((found.read, found.pre_schema), (1, 1));
        let lines = ci_run_lines(&d, &Ok(plan(2)));
        assert!(lines.contains("pre-schema evidence"), "{lines}");
        assert!(
            lines.contains("20260730-000000"),
            "named, not dropped: {lines}"
        );
        assert!(!lines.contains("Latest full test-all run"), "{lines}");
        let _ = fs::remove_dir_all(&d);
    }

    /// **Every unreadable summary newer than the cited run is named**, not only the newest directory. The shape that matters: the run meant
    /// as evidence is left truncated, a later `--no-qemu` run sits on top of it, and the reader cites an older run.
    #[test]
    fn a_refused_summary_behind_a_newer_partial_run_is_still_named() {
        let truncated = full(46)[..200].to_string();
        let d = runs_dir(
            "buried",
            &[
                ("20261201-000000", full(46)),
                ("20261207-000000", truncated.clone()),
                ("20261207-120000", truncated),
                ("20261208-000000", no_qemu(6, 40)),
            ],
        );
        fs::create_dir_all(d.join("20261208-000001")).unwrap(); // no summary.json at all
        let found = latest_full_run(&d, &plan(46));
        assert_eq!(
            (found.read, found.refused.len(), found.no_summary),
            (5, 2, 1)
        );
        let lines = ci_run_lines(&d, &Ok(plan(46)));
        assert!(
            lines.contains("Latest full test-all run: 20261201-000000"),
            "{lines}"
        );
        for run in ["20261207-000000", "20261207-120000"] {
            assert!(
                lines
                    .lines()
                    .any(|l| l.contains(run) && l.contains("not valid JSON")),
                "{run} is not named with its reason: {lines}"
            );
        }
        assert!(
            lines.contains("20261208-000001, is not cited: no summary.json"),
            "{lines}"
        );
        // with nothing to cite, the counts account for every directory read
        let none = ci_run_lines(&d, &Ok(plan(47)));
        assert!(
            none.contains(
                "Run directories read: 5 (0 pre-schema, 2 refused, 1 with no summary.json)"
            ),
            "{none}"
        );
        let _ = fs::remove_dir_all(&d);
    }

    /// **D5 behind a newer partial run.** The evidence a release would have used has gone stale (a tier was added since), and a `--no-qemu`
    /// run sits on top of it: the stale run is still named, with the difference.
    #[test]
    fn a_stale_full_run_is_named_even_behind_a_newer_partial_one() {
        let d = runs_dir(
            "stale-buried",
            &[
                ("20261206-000000", full(45)),
                ("20261207-000000", full(46)),
                ("20261208-000000", no_qemu(6, 41)),
            ],
        );
        let lines = ci_run_lines(&d, &Ok(plan(47)));
        assert!(!lines.contains("Latest full test-all run"), "{lines}");
        assert!(
            lines.contains("Run 20261207-000000 is not cited: stale:") && lines.contains("t46"),
            "{lines}"
        );
        // the newest of the stale ones, once; and the newest directory's own reason beside it
        assert!(!lines.contains("20261206-000000"), "{lines}");
        assert!(
            lines.contains("20261208-000000, is not cited: 41 tier(s) did not run"),
            "{lines}"
        );
        // when the stale run is itself the newest it is said once, not twice
        fs::remove_dir_all(d.join("20261208-000000")).unwrap();
        let lines = ci_run_lines(&d, &Ok(plan(47)));
        assert_eq!(lines.matches("20261207-000000").count(), 1, "{lines}");
        let _ = fs::remove_dir_all(&d);
    }

    /// **D1: a summary is the evidence of the run it names.** A full run's file copied into a later-named directory -- the case the 0.55.0
    /// record notes is selected -- is refused by name, and the run it came from is cited instead.
    #[test]
    fn a_summary_copied_into_another_directory_is_not_that_directorys_evidence() {
        let d = runs_dir("copied", &[("20261207-000000", full(46))]);
        fs::create_dir_all(d.join("20261299-999999")).unwrap();
        fs::copy(
            d.join("20261207-000000").join("summary.json"),
            d.join("20261299-999999").join("summary.json"),
        )
        .unwrap();
        let lines = ci_run_lines(&d, &Ok(plan(46)));
        assert!(
            lines.contains("Latest full test-all run: 20261207-000000"),
            "{lines}"
        );
        assert!(
            lines.contains("20261299-999999")
                && lines.contains("it says it is run \"20261207-000000\""),
            "{lines}"
        );
        let _ = fs::remove_dir_all(&d);
    }

    /// A tier that ran and is not release-gated is not described as gated on the line that counts it as not gated.
    #[test]
    fn a_not_gated_tier_does_not_make_the_coverage_line_contradict_itself() {
        let mut rows: Vec<Row> = plan(3).iter().map(|i| row(i)).collect();
        rows[2].not_gated_reason = Some("disclosed".into());
        let d = runs_dir(
            "notgated",
            &[(
                "20261208-000000",
                Summary::new(RUN, plan(3), rows).to_json(),
            )],
        );
        let lines = ci_run_lines(&d, &Ok(plan(3)));
        assert!(
            lines.contains("all 3 tiers ran -- 2 passed, 0 failed, 1 not release-gated"),
            "{lines}"
        );
        assert!(!lines.contains("tiers gated"), "{lines}");
        let _ = fs::remove_dir_all(&d);
    }

    /// The control the architect named: the newer directory stays, and the tool stops picking it.
    #[test]
    fn a_newer_no_qemu_run_does_not_replace_the_full_run_that_precedes_it() {
        let d = runs_dir(
            "newer",
            &[
                ("20261206-152218", full(46)),
                ("20261206-160537", no_qemu(6, 40)),
            ],
        );
        let found = latest_full_run(&d, &plan(46));
        let (name, c) = found.full.clone().expect("the full run qualifies");
        assert_eq!(name, "20261206-152218");
        assert_eq!(c.total, 46);
        let lines = ci_run_lines(&d, &Ok(plan(46)));
        assert!(
            lines.contains("Latest full test-all run: 20261206-152218"),
            "{lines}"
        );
        // the newer run is named as read and not cited, with its reason -- not silently skipped
        assert!(
            lines.contains("20261206-160537") && lines.contains("40 tier(s) did not run"),
            "{lines}"
        );
        assert!(
            lines.contains("all 46 tiers ran -- 46 passed, 0 failed, 0 not release-gated"),
            "{lines}"
        );
        assert!(lines.contains("Comparison performed:"), "{lines}");
        let _ = fs::remove_dir_all(&d);
    }

    /// And among full runs the latest still wins, whatever order the directories were made in.
    #[test]
    fn among_full_runs_the_latest_by_name_is_chosen() {
        let d = runs_dir(
            "latest",
            &[("20261207-000000", full(46)), ("20261201-000000", full(46))],
        );
        assert_eq!(
            latest_full_run(&d, &plan(46)).full.unwrap().0,
            "20261207-000000"
        );
        let _ = fs::remove_dir_all(&d);
    }

    /// **The reader asks the oracle** (handoff §2.4): the same run is full against one plan and not against a plan that differs by one id,
    /// so the verdict moves with the tree's derivation and not with a number the reader holds.
    #[test]
    fn the_verdict_moves_with_the_trees_plan() {
        let d = runs_dir("oracle", &[("20261208-000000", full(46))]);
        assert!(latest_full_run(&d, &plan(46)).full.is_some());
        let mut one_more = plan(46);
        one_more.push("05-qemu-neg-new-tier".into());
        assert_eq!(latest_full_run(&d, &one_more).full, None);
        let mut one_fewer = plan(46);
        one_fewer.pop();
        assert_eq!(latest_full_run(&d, &one_fewer).full, None);
        // and a plan that cannot be derived cites nothing, and says why
        let lines = ci_run_lines(&d, &Err("cannot read tests/qemu/profiles".into()));
        assert!(
            lines.contains("cannot read tests/qemu/profiles") && !lines.contains("Latest full"),
            "{lines}"
        );
        let _ = fs::remove_dir_all(&d);
    }

    /// No qualifying run: the section says so, names the newest run's reason, and quotes no counts of a run.
    #[test]
    fn with_no_full_run_the_section_says_so_and_does_not_fall_back() {
        let d = runs_dir("none", &[("20261206-160537", no_qemu(6, 40))]);
        assert_eq!(latest_full_run(&d, &plan(46)).full, None);
        let lines = ci_run_lines(&d, &Ok(plan(46)));
        assert!(
            lines.contains("No test-all run that ran every tier of this tree"),
            "{lines}"
        );
        assert!(
            !lines.contains("Latest full") && !lines.contains("passed"),
            "{lines}"
        );
        let _ = fs::remove_dir_all(&d);
        // An absent directory is the same answer.
        assert!(
            ci_run_lines(
                &std::env::temp_dir().join("fjell-trustreport-absent"),
                &Ok(plan(46))
            )
            .contains("No test-all run")
        );
    }

    // ── RFC-0.56-002 D4: §6 cites what it publishes, and a reader can recompute it ────────────────────────────────────────────────

    const PUB_RUN: &str = "20261209-101500";

    /// A tier set with two smoke tiers among others, so the smoke line has something to count.
    fn pub_plan() -> Vec<String> {
        [
            "01-host",
            "04-qemu-smoke-m8",
            "04-qemu-smoke-m9",
            "05-qemu-neg-x",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    fn pub_summary(run: &str) -> Summary {
        Summary::new(run, pub_plan(), pub_plan().iter().map(|i| row(i)).collect())
    }

    fn pub_provenance(run: &str, profile: &str) -> String {
        format!(
            "run_id = {run}\nprofile = {profile}\ncommit_sha = abc123\ntree_dirty_at_run_time = false\ncommand = cargo xtask test-all\nemulator = e\ninstrumented = none\ntoolchain = t\n"
        )
    }

    /// A scratch tree with `tests/runs/<PUB_RUN>/summary.json` (the run §6 will cite) and, if `published`, its promoted copy at
    /// `tests/evidence/RFC-9/the-run.summary.json`. Returns `(root, runs, evidence)`.
    fn pub_tree(tag: &str, published: Option<(&Summary, &str)>) -> (PathBuf, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("fjell-pubtree-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let runs = root.join("tests/runs");
        let ev = root.join("tests/evidence");
        fs::create_dir_all(runs.join(PUB_RUN)).unwrap();
        fs::write(
            runs.join(PUB_RUN).join("summary.json"),
            pub_summary(PUB_RUN).to_json(),
        )
        .unwrap();
        if let Some((s, prov)) = published {
            fs::create_dir_all(ev.join("RFC-9")).unwrap();
            fs::write(ev.join("RFC-9/the-run.summary.json"), s.to_json()).unwrap();
            fs::write(ev.join("RFC-9/the-run.provenance.txt"), prov).unwrap();
        }
        (root, runs, ev)
    }

    /// What §6 prints about the run, from the real generator functions over the scratch tree -- the report's own words, which
    /// `verify_report` must then read back.
    fn pub_report(runs: &Path, ev: &Path) -> String {
        let plan = Ok(pub_plan());
        format!(
            "{}{}",
            ci_evidence_block(runs, ev, &plan),
            smoke_line(ev, chosen_run(runs, &plan).as_deref())
        )
    }

    /// The paths in the generator's output are the real tree's (`tests/evidence/...`), relative to the scratch root.
    #[test]
    fn a_promoted_run_is_cited_by_path_and_its_smoke_verdicts_are_printed() {
        let good = pub_summary(PUB_RUN);
        let (root, runs, ev) =
            pub_tree("cited", Some((&good, &pub_provenance(PUB_RUN, "test-all"))));
        let r = pub_report(&runs, &ev);
        assert!(
            r.contains("Published copy: tests/evidence/RFC-9/the-run.summary.json (provenance: tests/evidence/RFC-9/the-run.provenance.txt; commit abc123, tree clean at run time)"),
            "{r}"
        );
        assert!(r.contains("QEMU smoke   : 2 smoke tiers, 2 passed, 0 failed (run 20261209-101500, from the published copy above)"), "{r}");
        assert!(
            !r.contains("see last test-all run"),
            "the instruction to open what the tree lacks is gone: {r}"
        );
        let v = verify_report(&r, &root);
        assert!(
            matches!(&v, Verification::Verified { run, compared, .. } if run == PUB_RUN && compared.len() == 2),
            "{v:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// **Required demonstration 4's control, both directions.** Mutate one figure in the promoted copy -- a smoke tier recorded as failed -- and
    /// the report's line and the file disagree, **detected**; the report the generator wrote did not move, the file did.
    #[test]
    fn one_figure_changed_in_the_promoted_copy_is_detected_and_so_is_one_changed_in_the_report() {
        let good = pub_summary(PUB_RUN);
        let (root, runs, ev) = pub_tree(
            "mutate",
            Some((&good, &pub_provenance(PUB_RUN, "test-all"))),
        );
        let r = pub_report(&runs, &ev);
        assert!(matches!(
            verify_report(&r, &root),
            Verification::Verified { .. }
        ));

        let mut bad = good.clone();
        bad.rows[1].passed = false; // a smoke tier
        fs::write(ev.join("RFC-9/the-run.summary.json"), bad.to_json()).unwrap();
        let Verification::Disagrees(p) = verify_report(&r, &root) else {
            panic!("a changed file must disagree");
        };
        assert!(
            p.iter().any(|m| m.contains("failed 1")) && p.iter().any(|m| m.contains("smoke")),
            "{p:?}"
        );

        // and the other direction: the file is right, the printed figure is not
        fs::write(ev.join("RFC-9/the-run.summary.json"), good.to_json()).unwrap();
        let lie = r.replace("4 passed, 0 failed", "3 passed, 1 failed");
        assert_ne!(lie, r, "the fixture line really carries those figures");
        assert!(matches!(
            verify_report(&lie, &root),
            Verification::Disagrees(_)
        ));
        let _ = fs::remove_dir_all(&root);
    }

    /// Nothing promoted: the report says so and why, the smoke line says its verdicts are not published, and the verifier says **nothing
    /// was compared** -- it does not pass.
    #[test]
    fn a_run_nobody_promoted_is_said_to_be_unpublished_and_nothing_is_passed() {
        let (root, runs, ev) = pub_tree("unpublished", None);
        let r = pub_report(&runs, &ev);
        assert!(r.contains("Published copy: none -- run 20261209-101500's summary is under tests/runs, which is gitignored and not in a clone"), "{r}");
        assert!(
            r.contains(&format!(
                "`{}`",
                crate::evidence::promote_summary_command(PUB_RUN)
            )),
            "{r}"
        );
        assert!(r.contains("QEMU smoke   : not published"), "{r}");
        assert!(matches!(
            verify_report(&r, &root),
            Verification::NothingPublished(_)
        ));
        let _ = fs::remove_dir_all(&root);
    }

    /// A summary beside another run's provenance is **found and refused**, not skipped as absent -- and the verifier refuses what the
    /// report cites by a path that is not in the tree, or is not a promoted summary at all.
    #[test]
    fn a_misattested_copy_is_refused_by_name_and_a_citation_that_leads_nowhere_fails() {
        let other = pub_provenance("20990101-000000", "test-all");
        let (root, runs, ev) = pub_tree("misattested", Some((&pub_summary(PUB_RUN), &other)));
        let r = pub_report(&runs, &ev);
        assert!(r.contains("Published copy: refused -- tests/evidence/RFC-9/the-run.summary.json: the summary says it is run \"20261209-101500\" and the provenance beside it says run \"20990101-000000\""), "{r}");
        assert!(matches!(
            verify_report(&r, &root),
            Verification::NothingPublished(_)
        ));
        let _ = fs::remove_dir_all(&root);

        let report = format!(
            "  Latest full test-all run: {PUB_RUN}\n  Published copy: tests/evidence/RFC-9/gone.summary.json (provenance: x)\n"
        );
        let (root, ..) = pub_tree("gone", None);
        let Verification::Disagrees(p) = verify_report(&report, &root) else {
            panic!()
        };
        assert!(p[0].contains("not in the tree"), "{p:?}");
        let outside = format!(
            "  Latest full test-all run: {PUB_RUN}\n  Published copy: ../elsewhere.summary.json\n"
        );
        assert!(matches!(
            verify_report(&outside, &root),
            Verification::Disagrees(_)
        ));
        let _ = fs::remove_dir_all(&root);
    }

    /// The committed report: if it cites a published summary, its figures are compared with that summary, and the test fails when one disagrees;
    /// if it cites none, nothing is compared (`NothingPublished`) and this test passes without having compared anything.
    #[test]
    fn the_committed_report_does_not_disagree_with_the_summary_it_cites_if_it_cites_one() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let report = fs::read_to_string(root.join("releases/trust-report.txt")).unwrap();
        match verify_report(&report, &root) {
            Verification::Verified { .. } | Verification::NothingPublished(_) => {}
            Verification::Disagrees(p) => {
                panic!("the committed report disagrees with the summary it cites: {p:?}")
            }
        }
    }
}
