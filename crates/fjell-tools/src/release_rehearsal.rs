//! Release rehearsal — RFC-v0.16-008.
//!
//! Runs the mechanical v1.0 tag gates and prints a PASS/FAIL matrix: gates
//! 1–8, 10, 11, and 12 (RFC-v0.22-001 added Gate 12), 13 (formatting), 14 (the book builds) and 15 (every host tier: `test-all --no-qemu`). Gate 9 (release-notes
//! limitations section) is a human checklist item and is reported as a
//! manual reminder, not auto-checked.
//!
//! **A green matrix is not the cut verified, and the runner says so (0.51 small item A, E-139).** The gates are not the exit criteria:
//! [`COVERS`] is the one place that says which criteria this runner runs, a test holds it equal to the cycle document's *Runner* column in
//! both directions, and the block printed beside the matrix names every criterion it does **not** run, by number, from that document.
//!
//! This does not apply any tag. The v1.0.0 tag remains owner/architect
//! gated; this command only produces the evidence that the gates pass.

use std::process::{Command, ExitCode};

/// One exit criterion this runner runs. **The criteria are the cycle document's** (`docs/src/releasing/v0-release-cycle.md`); this is only
/// which of them the runner covers, and the test `covers_equals_the_cycle_documents_runner_column` fails if the two disagree in either direction.
pub(crate) struct Cover {
    pub criterion: u32,
    /// `None`: the criterion is covered in full. `Some(what)`: **partly**, and `what` is the part this runner does not run.
    pub partly: Option<&'static str>,
    /// What runs it, for the printed block.
    pub by: &'static str,
}

/// The exit criteria this runner runs. Written next to the gates so that a gate added or removed is edited beside the claim it changes.
pub(crate) const COVERS: &[Cover] = &[
    Cover {
        criterion: 3,
        partly: None,
        by: "Gate 13 (`cargo fmt --all --check`)",
    },
    Cover {
        criterion: 4,
        // Gate 15 runs `cargo xtask test-all --no-qemu` itself -- every host tier (`test_all::FIXED_TIER_IDS`). Until 0.51 the runner ran
        // three of them through Gates 1-3 and the cycle text said "in full": counting the tiers against the gates showed it did not, and the
        // architect ruled the gap closed rather than stated. Gates 1-3 stay (they are the v1 tag gates and cost a double run of three tiers).
        partly: None,
        by: "Gate 15 (`cargo xtask test-all --no-qemu`)",
    },
    Cover {
        criterion: 6,
        partly: None,
        by: "this runner",
    },
];

/// The coverage block: what this runner ran, and **what it did not**, by criterion number and name, derived from the cycle document.
/// `None` when the document's table cannot be read -- the caller must then fail, because a runner that cannot say what it leaves out must not
/// print a green line.
pub(crate) fn coverage_block(cycle: &str) -> Option<String> {
    let table = fjell_consistency_check::exit_criteria::criteria_table(cycle)?;
    let covered = |n: u32| COVERS.iter().find(|c| c.criterion == n);
    let mut ran: Vec<String> = Vec::new();
    let mut not_run: Vec<String> = Vec::new();
    for (n, name, _) in &table {
        match covered(*n) {
            Some(c) => ran.push(match c.partly {
                None => format!("{n} {name} (by {})", c.by),
                Some(missing) => format!("{n} {name} (PARTLY, by {}; NOT run: {missing})", c.by),
            }),
            None => not_run.push(format!("{n} {name}")),
        }
    }
    Some(format!(
        "  This runner ran {} of the cycle's {} exit criteria: {}.\n  It did NOT run, and a green matrix says nothing about: {}.\n  Each of those is a command or a read a person performs, with its real output in the release record (docs/src/releasing/v0-release-cycle.md).",
        ran.len(),
        table.len(),
        ran.join("; "),
        not_run.join("; ")
    ))
}

struct Gate {
    id: &'static str,
    name: &'static str,
    passed: bool,
    detail: String,
}

/// `(machine-checked passes, conformance-only, failures)` counted from a `verus-check` marker
/// log. Pulled out of the gate so the question "does a candidate run count as a pass?" can be
/// asked of the real counting code: it must not (RFC-0.43-001 Amendment 1, R7 -- a candidate
/// run emits `CANDIDATE-ONLY`/`CANDIDATE-FAIL`, never the exact string counted here).
fn verus_marker_counts(log: &str) -> (usize, usize, usize) {
    (
        log.matches(":MACHINE-CHECKED-PASS").count(),
        log.matches(":CONFORMANCE-ONLY").count(),
        log.matches(":MACHINE-CHECKED-FAIL").count() + log.matches(":CONFORMANCE-FAIL").count(),
    )
}

pub fn cmd_release_rehearsal(args: &[String]) -> ExitCode {
    // It takes minutes and rewrites `releases/trust-report.txt`, so a person who only asked what it does must not start it.
    if let Some(first) = args.first() {
        let asked = matches!(first.as_str(), "--help" | "-h");
        if !asked {
            eprintln!("release-rehearsal: unknown argument `{first}`; nothing was run");
        }
        println!("usage: cargo xtask release-rehearsal");
        println!(
            "Runs the release gates and prints a table. Takes no arguments, applies no tag, and rewrites releases/trust-report.txt."
        );
        return if asked {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    println!("=== Fjell OS release rehearsal (RFC-v0.16-008) ===");
    println!("Running v1.0 tag gates. No tag will be applied.\n");

    let mut gates: Vec<Gate> = Vec::new();

    // Gate 1 — host tests
    // RFC-0.24-002 Slice 1: the exit status is the verdict. `cargo test`
    // failing to even compile prints neither "FAILED" nor "test result:
    // FAILED" — a substring check alone reported PASS on a non-compiling
    // workspace (RFC-0.24-001 Pass 1).
    //
    // **The command is `cargo_metadata::host_lib_test_argv()`, not a copy of it**
    // (0.45.0 cut). That function's own doc calls itself "the one command Gate 1
    // names", and until 2026-11-18 this gate held a *second* hardcoded copy that
    // omitted `--features fjell-sxt-crypto/crypto-profile-development`. The copies
    // agreed only while some workspace crate happened to enable that feature as a
    // side effect of depending on the crate; `e3fa023` deleted that dependency --
    // correctly, it was unused -- and Gate 1 began failing to *compile* while
    // `test-all`, CI and `cargo xtask host-lib-tests` stayed green, because all
    // three call the shared function. A gate whose definition is a copy of the one
    // it claims to share is the E-014 class, and it is the shape 0.44 small item D
    // and RFC-0.45-003 R6 each removed elsewhere: one predicate, not a second parser.
    gates.push(run_gate("1", "Host test suite (0 failures)", || {
        let argv = crate::cargo_metadata::host_lib_test_argv();
        let args: Vec<&str> = argv.iter().map(String::as_str).collect();
        let (ok, _out) = sh_status(&args);
        (
            ok,
            "host lib tests (cargo_metadata::host_lib_test_argv)".into(),
        )
    }));

    // Gate 2 — unsafe audit
    // RFC-0.24-002 Slice 1: exit status, not a substring, is the verdict —
    // `fjell-unsafe-audit --check` now also exits non-zero on an
    // unrecognised/missing category tag (Slice 3), which the old
    // `"missing comment    : 0"` substring check could never see.
    //
    // RFC-0.35-003 (E-071's sweep, R4): this passed `--workspace .` --
    // `fjell-mmio-audit`'s flag name, not this tool's own (`--root`).
    // `--workspace` silently matched nothing before this line's fix
    // tightened `fjell-unsafe-audit` to reject an unrecognised argument,
    // and only worked because the ignored flag's value happened to equal
    // `root`'s own default (".") either way. Found by running this exact
    // invocation after the fix, not assumed safe.
    gates.push(run_gate("2", "Unsafe audit (0 missing)", || {
        let (ok, _out) = sh_status(&[
            "cargo",
            "run",
            "-q",
            "-p",
            "fjell-unsafe-audit",
            "--",
            "--root",
            ".",
            "--check",
        ]);
        (ok, "unsafe-audit".into())
    }));

    // Gate 3 — MMIO audit
    gates.push(run_gate("3", "MMIO audit (0 missing)", || {
        let out = sh(&[
            "cargo",
            "run",
            "-q",
            "-p",
            "fjell-mmio-audit",
            "--",
            "--workspace",
            ".",
            "--check",
        ]);
        (out.contains("missing annotation : 0"), "mmio-audit".into())
    }));

    // Gate 4 — ABI snapshot verify
    gates.push(run_gate("4", "ABI snapshot verify", || {
        let out = sh(&[
            "cargo",
            "run",
            "-q",
            "-p",
            "fjell-tools",
            "--",
            "abi-snapshot",
            "--verify",
        ]);
        (
            out.contains("Result         : PASS") || out.contains("Result: PASS"),
            "abi-snapshot".into(),
        )
    }));

    // Gate 5 — readiness matrix: 0 OPEN
    //
    // RFC-0.29-002 R3/D1: `out.contains("PASS") && out.contains("OPEN     :
    // 0")` is coupled to `fjell-readiness-check`'s own print formatting,
    // not to the verdict it already computes correctly — that tool exits
    // `ExitCode::SUCCESS` on zero OPEN cells and non-zero otherwise
    // (`tools/fjell-readiness-check/src/main.rs`). Demonstrated: a purely
    // cosmetic reformat of that tool's output (`"OPEN: {}"` instead of
    // `"OPEN     : {}"`) makes the old literal-matching gate report FAIL
    // on a genuinely passing matrix. Fixed the same way Gates 1/2 already
    // are — real exit status, not the text a downstream tool happens to
    // print today.
    gates.push(run_gate("5", "Readiness matrix (0 OPEN)", || {
        let (ok, _out) = sh_status(&[
            "cargo",
            "run",
            "-q",
            "-p",
            "fjell-tools",
            "--",
            "readiness-check",
        ]);
        (ok, "via readiness-check".into())
    }));

    // Gate 6 — trust report populates
    //
    // RFC-0.29-002 R2/D1: `let _ = sh(...)` discarded the regeneration's
    // exit status and then counted section markers in whatever file was
    // already on disk. A failed regeneration leaves the *previous*
    // report there, still holding six markers from a prior, unrelated
    // run — the gate passed on a stale artefact it never actually
    // verified was regenerated. Fixed by checking the real exit status
    // first (`sh_status`, the same mechanism Gates 1/2 already use) and
    // failing closed before counting anything.
    gates.push(run_gate("6", "Trust report (6 sections)", || {
        let (regen_ok, regen_out) = sh_status(&[
            "cargo",
            "run",
            "-q",
            "-p",
            "fjell-tools",
            "--",
            "trust-report",
        ]);
        if !regen_ok {
            return (
                false,
                format!(
                    "regeneration failed (exit non-zero): {}",
                    regen_out.lines().last().unwrap_or("").trim()
                ),
            );
        }
        let report = sh(&["cat", "releases/trust-report.txt"]);
        let sections = ["§1", "§2", "§3", "§4", "§5", "§6"]
            .iter()
            .filter(|s| report.contains(**s))
            .count();
        (sections >= 6, format!("{} sections", sections))
    }));

    // Gate 7 — ERRATA: 0 OPEN
    //
    // RFC-0.29-002 R1/D1: this used to be `grep -c "| OPEN |"` — an exact
    // literal that does not match the register's own established shape
    // for an annotated status (`E-004`'s reads `ACCEPTED (v1.0
    // limitation)`), so `| OPEN (blocked on X) |` counted as zero and this
    // gate — the one whose entire job is to stop a release shipping with
    // an open erratum — would have reported PASS regardless. Fixed by
    // reading the actual table structure via the one shared parser
    // (`fjell_consistency_check::errata`, RFC-0.29-002 §7) instead of
    // grepping the rendered line.
    gates.push(run_gate(
        "7",
        "ERRATA register (0 OPEN)",
        || match std::fs::read_to_string("rfcs/ERRATA.md") {
            Ok(src) => {
                let rows = fjell_consistency_check::errata::parse_summary_rows(&src);
                let n = rows
                    .iter()
                    .filter(|r| fjell_consistency_check::errata::is_open(&r.status))
                    .count();
                (n == 0, format!("{} OPEN errata", n))
            }
            Err(e) => (false, format!("cannot read rfcs/ERRATA.md: {e}")),
        },
    ));

    // Gate 8 — validation drills
    gates.push(run_gate("8", "Validation drills (markers)", || {
        let mut ok = true;
        let mut missing = Vec::new();

        let ed1 = sh(&[
            "cargo",
            "test",
            "-p",
            "fjell-sig-ed25519",
            "--features",
            "sign",
            "from_seed_matches_tv1_public",
        ]);
        let ed2 = sh(&[
            "cargo",
            "test",
            "-p",
            "fjell-sig-ed25519",
            "--features",
            "sign",
            "sign_tv1_produces_tv1_sig",
        ]);
        if !ed1.contains("1 passed") {
            ok = false;
            missing.push("ed25519-derive-tv1");
        }
        if !ed2.contains("1 passed") {
            ok = false;
            missing.push("ed25519-sign-tv1");
        }
        let part = sh(&[
            "cargo",
            "test",
            "-p",
            "fjell-fleet-sync",
            "--test",
            "partition_drill",
            "--",
            "--nocapture",
        ]);
        for m in [
            "DRILL:FLEET-PARTITION-RECONCILE:PASS",
            "DRILL:FLEET-PARTITION-ROLLBACK-REJECTED:PASS",
        ] {
            if !part.contains(m) {
                ok = false;
                missing.push(m);
            }
        }
        let sdk = sh(&[
            "cargo",
            "test",
            "-p",
            "fjell-config-sync",
            "--test",
            "runtime_trial",
            "--",
            "--nocapture",
        ]);
        for m in [
            "DRILL:SDK-CONFIG-SYNC-RUNTIME:PASS",
            "DRILL:SDK-CONFIG-SYNC-CONVERGENCE:PASS",
        ] {
            if !sdk.contains(m) {
                ok = false;
                missing.push(m);
            }
        }
        let detail = if ok {
            "every marker present".into()
        } else {
            format!("missing: {}", missing.join(", "))
        };
        (ok, detail)
    }));

    // Gate 13 — formatting (exit criterion 3, which no gate ran until 0.51: E-139). The exit status is the verdict.
    gates.push(run_gate("13", "Formatting (cargo fmt --check)", || {
        let (ok, _out) = sh_status(&["cargo", "fmt", "--all", "--check"]);
        (ok, "cargo fmt --all --check (exit criterion 3)".into())
    }));

    // Gate 14 — the book builds (`ci-docs`'s one command). Its tool is the project's pinned mdBook (`docs/MDBOOK.lock`); **a missing mdbook is a
    // FAIL, not a skip**: a gate that silently does not run reads as a pass, which is the shape this milestone exists to remove.
    gates.push(run_gate("14", "Book builds (mdbook build)", || {
        let version = sh(&["mdbook", "--version"]);
        if version.trim().is_empty() {
            return (
                false,
                "`mdbook` is not installed: install the version in docs/MDBOOK.lock; a missing tool is a failure, not a skip".into(),
            );
        }
        let ok = Command::new("mdbook")
            .arg("build")
            .current_dir("docs")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        (ok, format!("`cd docs && mdbook build` ({})", version.trim()))
    }));

    // Gate 15 — exit criterion 4 in full: every host tier, exactly as the cycle document names the command. The exit status is the verdict.
    // (A double run of the host-lib, unsafe-audit and mmio-audit tiers that Gates 1-3 also run: accepted, because the alternative was a
    // criterion the runner printed as covered while it ran three of six tiers.)
    gates.push(run_gate("15", "Host tiers (test-all --no-qemu)", || {
        let (ok, _out) = sh_status(&[
            "cargo",
            "run",
            "-q",
            "-p",
            "fjell-tools",
            "--",
            "test-all",
            "--no-qemu",
        ]);
        (
            ok,
            format!(
                "cargo xtask test-all --no-qemu (exit criterion 4: {})",
                crate::test_all::FIXED_TIER_IDS.join(", ")
            ),
        )
    }));

    // ── Matrix ────────────────────────────────────────────────────────────────
    println!("\n=== Gate matrix ===");
    let mut all_pass = true;
    for g in &gates {
        let mark = if g.passed { "PASS" } else { "FAIL" };
        if !g.passed {
            all_pass = false;
        }
        println!("  [{}] Gate {:<2} {:<32} {}", mark, g.id, g.name, g.detail);
    }

    println!(
        "\n  [ -- ] Gate 9  Release-notes limitations    MANUAL: confirm \
              docs/src/releasing/v1-limitations.md covers hardware, multi-hart, POSIX, \
              kernel-IPC, ZeroizeOnDrop, trust-anchor provisioning"
    );

    // Verus proof targets. Experimental targets (Stage A) are reported but
    // never block. Release-required targets (RFC-v0.18-001) are a hard gate:
    // `verus-check --release-required` must exit 0 (every release-required
    // target PROVED, prover actually run).
    let verus = sh(&[
        "cargo",
        "run",
        "-q",
        "-p",
        "fjell-tools",
        "--",
        "verus-check",
        "--all-pilot",
    ]);
    let (pass, conf, vfail) = verus_marker_counts(&verus);
    println!(
        "  [ ~~ ] Verus  Proof targets (all)           {} machine-checked, {} conformance-only, {} fail (experimental targets non-blocking)",
        pass, conf, vfail
    );

    let rr_ok = run_cmd_status(&[
        "cargo",
        "run",
        "-q",
        "-p",
        "fjell-tools",
        "--",
        "verus-check",
        "--release-required",
    ]);
    let rr_mark = if rr_ok { "PASS" } else { "FAIL" };
    if !rr_ok {
        all_pass = false;
    }
    println!(
        "  [{}] Gate 10 Verus release-required proofs  every release-required target MACHINE-CHECKED-PASS",
        rr_mark
    );

    // Gate 11 (architect review v0.19 RB-02): static callsite conformance.
    // Blocking: the proved predicates must be the enforced ones.
    let g11_ok = run_cmd_status(&[
        "cargo",
        "run",
        "-q",
        "-p",
        "fjell-tools",
        "--",
        "callsite-audit",
    ]);
    let g11_mark = if g11_ok { "PASS" } else { "FAIL" };
    if !g11_ok {
        all_pass = false;
    }
    println!(
        "  [{}] Gate 11 Callsite conformance           LEASE/CAP/SYSCALL-CALLSITE checks (static heuristic guard; BCB-CALLSITE-001 retired, see callsite_audit.rs)",
        g11_mark
    );

    // Gate 12 (RFC-v0.22-001): repository consistency — declared state vs.
    // actual state (syscall surface, errata/limitations binding, RFC
    // folder/Status agreement, handoff status inheritance).
    let g12_ok = run_cmd_status(&[
        "cargo",
        "run",
        "-q",
        "-p",
        "fjell-tools",
        "--",
        "consistency-check",
        "--all",
    ]);
    let g12_mark = if g12_ok { "PASS" } else { "FAIL" };
    if !g12_ok {
        all_pass = false;
    }
    // RFC-0.30-003 review: rendered from the library's own list rather
    // than re-typed here. This line carried a hand-copied set of names and
    // went stale the moment `toolchain-declarations` was added.
    let g12_names = fjell_consistency_check::SUBCHECK_NAMES;
    println!(
        "  [{}] Gate 12 Consistency check                {} subchecks: {}",
        g12_mark,
        g12_names.len(),
        g12_names.join(", ")
    );

    // The coverage block, in the same block as the table and on BOTH outcomes: a runner that cannot say what it leaves out does not get to
    // print a green line (E-139: "ALL MECHANICAL GATES PASS" was read as "the cut is verified" when it was three criteria of twelve).
    let cycle =
        std::fs::read_to_string("docs/src/releasing/v0-release-cycle.md").unwrap_or_default();
    println!("\n=== What this run covers ===");
    match coverage_block(&cycle) {
        Some(block) => println!("{block}"),
        None => {
            all_pass = false;
            println!(
                "  [FAIL] cannot read the exit-criteria table in docs/src/releasing/v0-release-cycle.md, so this run cannot say which criteria it leaves out"
            );
        }
    }

    if all_pass {
        println!(
            "\nRELEASE-REHEARSAL: ALL MECHANICAL GATES PASS -- NOT THE CUT VERIFIED: \"What this run covers\" above lists the exit criteria it did not run."
        );
        println!("v1.0.0 tag remains owner/architect-gated (gate 9 + explicit approval).");
        ExitCode::SUCCESS
    } else {
        println!("\nRELEASE-REHEARSAL: ONE OR MORE GATES FAILED");
        ExitCode::FAILURE
    }
}

fn run_gate(id: &'static str, name: &'static str, f: impl FnOnce() -> (bool, String)) -> Gate {
    eprint!("  running gate {} ({}) ... ", id, name);
    let (passed, detail) = f();
    eprintln!("{}", if passed { "ok" } else { "FAIL" });
    Gate {
        id,
        name,
        passed,
        detail,
    }
}

fn run_cmd_status(parts: &[&str]) -> bool {
    Command::new(parts[0])
        .args(&parts[1..])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn sh(parts: &[&str]) -> String {
    let out = Command::new(parts[0]).args(&parts[1..]).output();
    match out {
        Ok(o) => {
            let mut s = String::from_utf8_lossy(&o.stdout).into_owned();
            s.push_str(&String::from_utf8_lossy(&o.stderr));
            s
        }
        Err(e) => format!("command failed: {}", e),
    }
}

/// Like `sh`, but also returns the real process exit status (RFC-0.24-002
/// Slice 1). `sh` alone lets a gate's verdict rest on a substring of
/// captured text, which reads a compile error or a spawn failure as neither
/// pass nor fail — silence that a text-only check cannot distinguish from
/// success. Used by Gates 1, 2, 5, 6, 13 and 15; the other gates' predicates are
/// unchanged (RFC-0.24-001's deferred literal-matching family).
fn sh_status(parts: &[&str]) -> (bool, String) {
    let out = Command::new(parts[0]).args(&parts[1..]).output();
    match out {
        Ok(o) => {
            let mut s = String::from_utf8_lossy(&o.stdout).into_owned();
            s.push_str(&String::from_utf8_lossy(&o.stderr));
            (o.status.success(), s)
        }
        Err(e) => (false, format!("command failed: {}", e)),
    }
}

#[cfg(test)]
mod verus_marker_tests {
    use super::verus_marker_counts;

    /// A real ordinary run's markers (three targets, all machine-checked).
    const ORDINARY: &str = "VERUS:TARGET:capability:MACHINE-CHECKED-PASS\n\
        {\"target\":\"capability\",\"machine_check\":\"pass\"}\n\
        VERUS:TARGET:lease:MACHINE-CHECKED-PASS\n\
        VERUS:TARGET:boot-control:MACHINE-CHECKED-PASS\n";

    /// The shape of a real `--candidate` run's markers (RFC-0.43-001 Amendment 1).
    const CANDIDATE: &str = "verus-check: CANDIDATE RUN -- this run certifies nothing.\n\
        VERUS:TARGET:capability:CANDIDATE-ONLY\n\
        {\"target\":\"capability\",\"machine_check\":\"candidate_pass\",\"status\":\"candidate_only\"}\n\
        VERUS:TARGET:lease:CANDIDATE-ONLY\n\
        VERUS:TARGET:boot-control:CANDIDATE-FAIL\n";

    #[test]
    fn an_ordinary_run_counts_as_passes() {
        assert_eq!(verus_marker_counts(ORDINARY), (3, 0, 0));
    }

    /// The control the amendment asks for: a candidate log fed through the gate's own
    /// counting contributes **no** machine-checked pass.
    #[test]
    fn a_candidate_run_counts_as_no_passes() {
        let (pass, _conf, _fail) = verus_marker_counts(CANDIDATE);
        assert_eq!(pass, 0);
        assert!(!CANDIDATE.contains("MACHINE-CHECKED-PASS"));
    }

    /// And mixing the two cannot launder one into the other.
    #[test]
    fn a_candidate_log_appended_to_an_ordinary_one_adds_nothing() {
        let both = format!("{ORDINARY}{CANDIDATE}");
        assert_eq!(verus_marker_counts(&both), verus_marker_counts(ORDINARY));
    }
}

#[cfg(test)]
mod coverage_tests {
    use super::*;

    fn cycle_doc() -> String {
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../docs/src/releasing/v0-release-cycle.md"),
        )
        .unwrap()
    }

    /// **The two claims about what the runner covers are one claim, checked.** The cycle document's *Runner* column says which criteria
    /// `release-rehearsal` runs; [`COVERS`] says it in code. A criterion the document says the runner runs and the code does not (or the
    /// reverse) is exactly E-139's shape -- a table that reads as coverage while a gate is absent -- so each direction fails, and `partly` in
    /// code must be `partly` in the document.
    #[test]
    fn covers_equals_the_cycle_documents_runner_column() {
        let table = fjell_consistency_check::exit_criteria::criteria_table(&cycle_doc())
            .expect("the cycle's table");
        for (n, name, runner) in &table {
            let doc_says = runner.contains("release-rehearsal");
            let code = COVERS.iter().find(|c| c.criterion == *n);
            assert_eq!(
                doc_says,
                code.is_some(),
                "criterion {n} ({name}): the document's Runner cell is {runner:?} and COVERS says {}",
                if code.is_some() {
                    "covered"
                } else {
                    "not covered"
                }
            );
            if let Some(c) = code {
                assert_eq!(
                    c.partly.is_some(),
                    runner.to_lowercase().contains("partly"),
                    "criterion {n}: `partly` must agree between code and document ({runner:?})"
                );
            }
        }
        for c in COVERS {
            assert!(
                table.iter().any(|(n, _, _)| *n == c.criterion),
                "COVERS names criterion {} and the cycle document has no such row",
                c.criterion
            );
        }
    }

    /// The block names what was NOT run, by number and name, from the document -- and a criterion added to the document appears in it without
    /// anyone editing the runner.
    #[test]
    fn the_coverage_block_names_every_criterion_it_does_not_run_and_follows_the_document() {
        let b = coverage_block(&cycle_doc()).unwrap();
        for n in [1, 2, 5, 7, 8, 9, 10, 11, 12] {
            assert!(
                b.contains(&format!("{n} ")),
                "criterion {n} must be listed as not run: {b}"
            );
        }
        assert!(
            b.contains("3 Formatting (by Gate 13")
                && b.contains("6 Mechanical gates (by this runner)"),
            "{b}"
        );
        assert!(
            b.contains("4 Host tiers (by Gate 15"),
            "criterion 4 is covered in full by Gate 15: {b}"
        );
        assert!(
            !b.contains("PARTLY"),
            "nothing is covered partly any more: {b}"
        );
        let more = cycle_doc().replacen(
            "| 12 |",
            "| 13 | A new criterion | `cmd` | by hand |\n| 12 |",
            1,
        );
        assert!(
            coverage_block(&more)
                .unwrap()
                .contains("13 A new criterion"),
            "the block is derived, not typed"
        );
        assert!(
            coverage_block("no table here").is_none(),
            "a runner that cannot read the table must not print a green line"
        );
    }

    /// **A claim that a gate covers a criterion must be a gate the runner runs.** `COVERS` says *"Gate 13"* covers criterion 3; nothing else ties
    /// that sentence to a `run_gate("13", ..)` call, so deleting the gate would leave the document, the table and the printed block all saying
    /// criterion 3 is covered -- E-139 again, with the lie written down. Each `Gate N` a `Cover` names must be run by the runner's own source.
    /// **Only the runner's code is searched** (everything before this test module): this module's assertions contain the very strings they look
    /// for, so scanning the whole file would find them in the test and pass whatever the runner does -- the lesson RFC-0.50-004 names.
    #[test]
    fn every_gate_a_cover_names_is_run_by_the_runner() {
        let code = include_str!("release_rehearsal.rs")
            .split("#[cfg(test)]\nmod coverage_tests")
            .next()
            .unwrap();
        let mut named = 0;
        for c in COVERS {
            let mut words =
                c.by.split(|ch: char| !ch.is_ascii_alphanumeric())
                    .peekable();
            let mut in_gates = false;
            while let Some(w) = words.next() {
                if w == "Gate" || w == "Gates" {
                    in_gates = true;
                    continue;
                }
                if in_gates && !w.is_empty() && w.chars().all(|ch| ch.is_ascii_digit()) {
                    named += 1;
                    // `run_gate("N"` only: the text `Gate N ` also appears in `COVERS`'s own `by` strings and in comments, which are in this
                    // same non-test code, so accepting it would let the claim vouch for itself (the first version did, and stayed GREEN when the
                    // gate was renamed). Every gate `COVERS` names is run through `run_gate`.
                    assert!(
                        code.contains(&format!("run_gate(\"{w}\"")),
                        "criterion {} is claimed covered by Gate {w}, and the runner's code does not run a Gate {w}",
                        c.criterion
                    );
                } else if !w.is_empty() && !matches!(w, "and" | "cargo" | "fmt" | "all" | "check") {
                    in_gates = false;
                }
            }
        }
        assert!(
            named >= 2,
            "the test saw only {named} gate names in COVERS (Gate 13 and Gate 15): it is not reading them"
        );
    }

    /// **Criterion 4 is the whole host tier set, and Gate 15 runs exactly the command the cycle document names for it.** The document's
    /// evidence cell and the gate's argv are two statements of one command, held equal here. The row is looked for under `## Exit criteria`:
    /// the page has another numbered table, and the first `| 4 |` of the file is not this one. The page states no number of tiers, so none is
    /// held here. The gate's argv is read from the code above this module (as in
    /// `every_gate_a_cover_names_is_run_by_the_runner`): this module's assertions contain the strings they look for.
    #[test]
    fn criterion_4_is_the_whole_host_tier_set_and_gate_15_runs_the_command_the_document_names() {
        let table = fjell_consistency_check::exit_criteria::criteria_table(&cycle_doc()).unwrap();
        let (_, _, runner) = table.iter().find(|(n, _, _)| *n == 4).expect("criterion 4");
        assert!(
            runner.contains("Gate 15"),
            "the document must name the gate that covers criterion 4: {runner:?}"
        );
        let doc = cycle_doc();
        let (_, criteria) = doc.split_once("\n## Exit criteria").expect("the section");
        let evidence = criteria
            .lines()
            .find(|l| l.trim_start().starts_with("| 4 |"))
            .unwrap();
        assert!(
            evidence.contains("test-all --no-qemu"),
            "the document's evidence for criterion 4 is `test-all --no-qemu`: {evidence}"
        );
        let code = include_str!("release_rehearsal.rs")
            .split("#[cfg(test)]\nmod coverage_tests")
            .next()
            .unwrap();
        assert!(
            code.contains("\"test-all\"") && code.contains("\"--no-qemu\""),
            "Gate 15's argv must be that command"
        );
        assert!(
            COVERS
                .iter()
                .any(|c| c.criterion == 4 && c.partly.is_none()),
            "criterion 4 is covered in full"
        );
    }
}
