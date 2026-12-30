//! `cargo xtask bench [--baseline] [--check]`
//!
//! Runs the host criterion benches and optionally compares against the
//! committed baseline in `benches/baseline.json` (RFC-v0.10-004).
//!
//! Modes:
//!   (default)    — run benches, print results, do not compare.
//!   `--baseline` — run and write a fresh `benches/baseline.json`, recording the machine.
//!   `--check`    — run and fail if any metric exceeds its tolerance band.
//!
//! **A command, not a gate.** No `test-all` tier, workflow or release gate runs this: times from a shared machine would fail for reasons that
//! are not the project's. (This header said until 0.57 that a tier in `test-all` ran `--check`; none ever did.)
//!
//! **What `--check` refuses to call a pass (RFC-0.57-002 Amendment 6, criterion 21; closes E-195).** It fails if it compared nothing; if a
//! metric it measured has no baseline; if a baseline metric was not measured; and if the baseline was recorded on another machine
//! (identified by processor model and `rustc` version -- no host name, user name or path). Until 0.57 the reader looked for a key the file did
//! not use and for names the run did not produce, so every metric printed "NEW metric" and the run ended `0 regression(s)`, exit 0.
//!
//! **One piece of code defines the form of the file**: [`Baseline`], written with `serde_json` and read back with it. The file is not parsed
//! line by line; a file of another form is refused, not skipped.
//!
//! RFC-0.36-002 (closes E-077): an unrecognised argument used to fall
//! through to the default (just-print) arm silently — a caller who meant
//! `--baseline` or `--check` believed one had happened when neither did.
//! An unrecognised argument now exits **2** with the usage printed;
//! `--help`/`-h` exits 0 without running anything. `1` stays reserved for
//! "a metric exceeded its tolerance" and "the baseline write failed" — the
//! loudest things this command says, which a usage error must not be
//! confused with.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

const BASELINE_PATH: &str = "benches/baseline.json";

const USAGE: &str = "Usage:
  fjell-tools bench [--baseline | --check] [--fast]
  fjell-tools bench --help | -h

(default)    run benches, print results, do not compare
  --baseline run and write a fresh benches/baseline.json, recording the
             processor model and the rustc version (implies --fast)
  --check    run and fail if any metric exceeds its tolerance band, if
             nothing was compared, if a metric has no baseline or was not
             measured, or if the baseline is from another machine
             (implies --fast)
  --fast     use a short criterion profile (--sample-size 10, etc.)
  --help, -h print this usage and exit";

/// The first argument that is neither a recognised flag nor `--help`/`-h`.
fn first_unrecognized(args: &[String]) -> Option<&str> {
    args.iter()
        .map(String::as_str)
        .find(|a| !matches!(*a, "--baseline" | "--check" | "--fast" | "--help" | "-h"))
}

pub fn cmd_bench(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if let Some(unknown) = first_unrecognized(args) {
        eprintln!("[bench] unrecognised argument: {unknown}");
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }

    let write_baseline = args.iter().any(|a| a == "--baseline");
    let check = args.iter().any(|a| a == "--check");
    if write_baseline && check {
        eprintln!(
            "[bench] --baseline writes the file that --check reads: give one of them; nothing was run"
        );
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    // `--baseline` and `--check` use the same short profile: a baseline recorded under one profile and checked under another would fail
    // for the difference between the profiles.
    let fast = args.iter().any(|a| a == "--fast") || check || write_baseline;

    // A baseline that will be refused is refused before the run, not after it.
    let baseline = if check {
        match load_for_check() {
            Ok(b) => Some(b),
            Err(e) => {
                eprintln!("[bench] {e}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        None
    };

    println!("[bench] running criterion benches …");

    let results = run_benches(fast);
    if results.is_empty() {
        eprintln!("[bench] no results captured; bench run may have failed");
        return ExitCode::FAILURE;
    }

    if write_baseline {
        return write_new_baseline(&results);
    }
    if let Some(baseline) = &baseline {
        return check_against_baseline(baseline, &results);
    }

    // Default: just print
    for (name, median_ns) in &results {
        println!("  {:<45} {:>10.1} ns", name, median_ns);
    }
    ExitCode::SUCCESS
}

// ── Run benches and parse output ──────────────────────────────────────────────

fn run_benches(fast: bool) -> BTreeMap<String, f64> {
    let mut cmd = Command::new("cargo");
    cmd.args(["bench", "-p", "fjell-benchmarks", "--"]);
    if fast {
        cmd.args([
            "--warm-up-time",
            "0.1",
            "--measurement-time",
            "0.3",
            "--sample-size",
            "10",
        ]);
    }
    let output = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).output();

    let combined = match output {
        // A run that failed part of the way has measured part of the benches. It is no result, and least of all a baseline.
        Ok(o) if !o.status.success() => {
            eprintln!(
                "[bench] `cargo bench` failed ({}):\n{}",
                o.status,
                String::from_utf8_lossy(&o.stderr)
            );
            return BTreeMap::new();
        }
        Ok(o) => format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
        Err(e) => {
            eprintln!("[bench] spawn error: {}", e);
            return BTreeMap::new();
        }
    };

    parse_criterion_output(&combined)
}

/// Extract median values from criterion output lines like:
/// `cap/require_cap/ok   time:   [8.92 ns 9.01 ns 9.15 ns]`
fn parse_criterion_output(output: &str) -> BTreeMap<String, f64> {
    let mut map = BTreeMap::new();
    let mut current_bench = String::new();

    for line in output.lines() {
        let t = line.trim();
        // Lines starting with a bench name (no leading whitespace) before "time:"
        if !line.starts_with(' ') && !line.starts_with('\t') && t.contains('/') {
            current_bench = t.split_whitespace().next().unwrap_or("").to_string();
        }
        if t.contains("time:") && t.contains('[') {
            let median_ns = extract_median_ns(t);
            if let (Some(ns), name) = (median_ns, &current_bench) {
                if !name.is_empty() {
                    let key = name.replace('/', "_");
                    map.insert(key, ns);
                }
            }
        }
    }
    map
}

/// Extract the middle value from `time:   [low mid high]`, converting to ns.
fn extract_median_ns(line: &str) -> Option<f64> {
    let after_bracket = line.split('[').nth(1)?;
    let inside = after_bracket.split(']').next()?;
    let parts: Vec<&str> = inside.split_whitespace().collect();
    // Parts are: [low unit mid unit high unit] or [low mid high] with implicit unit
    if parts.len() >= 4 {
        let mid_val: f64 = parts[2].parse().ok()?;
        let unit = parts[3];
        return to_ns(mid_val, unit);
    }
    if parts.len() >= 2 {
        let mid_val: f64 = parts[0].parse().ok()?;
        let unit = parts[1];
        return to_ns(mid_val, unit);
    }
    None
}

/// `None` for a unit this does not know: the metric is then *not measured*, which `--check` says. It used to be read as nanoseconds, and
/// criterion prints picoseconds for the fastest benches.
fn to_ns(val: f64, unit: &str) -> Option<f64> {
    Some(match unit.trim_end_matches(',') {
        "ps" => val / 1_000.0,
        "ns" | "ns/iter" => val,
        "µs" | "us" => val * 1_000.0,
        "ms" => val * 1_000_000.0,
        "s" => val * 1_000_000_000.0,
        _ => return None,
    })
}

// ── The baseline file: its one definition ────────────────────────────────────

/// The form of `benches/baseline.json`. Bump when the form changes: a baseline of another schema is refused.
const SCHEMA: u32 = 2;

/// The tolerance (percent) `--baseline` records for every metric.
const DEFAULT_TOL_PCT: f64 = 20.0;

/// What the times were measured on. **Processor model and `rustc` version only**: a host name, a user name or a path would put the
/// person who recorded it into a committed file.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Machine {
    processor: String,
    rustc: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Metric {
    median_ns: f64,
    tol_pct: f64,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Baseline {
    schema: u32,
    /// The workspace version the baseline was recorded at.
    version: String,
    machine: Machine,
    metrics: BTreeMap<String, Metric>,
}

impl Baseline {
    fn record(results: &BTreeMap<String, f64>, machine: Machine, version: &str) -> Baseline {
        Baseline {
            schema: SCHEMA,
            version: version.to_string(),
            machine,
            metrics: results
                .iter()
                .map(|(k, &ns)| {
                    (
                        k.clone(),
                        Metric {
                            median_ns: ns,
                            tol_pct: DEFAULT_TOL_PCT,
                        },
                    )
                })
                .collect(),
        }
    }

    fn render(&self) -> String {
        let mut s = serde_json::to_string_pretty(self).expect("a Baseline serialises");
        s.push('\n');
        s
    }

    /// Read a baseline. **A file of another form is an error**, never an empty baseline: the reader that looked for `median_ns` in a file that
    /// said `median` read nothing and said so to nobody.
    fn parse(text: &str) -> Result<Baseline, String> {
        let b: Baseline = serde_json::from_str(text).map_err(|e| {
            format!("the baseline is not in the form this command writes (schema {SCHEMA}): {e}; record a new one with `cargo xtask bench --baseline`")
        })?;
        if b.schema != SCHEMA {
            return Err(format!(
                "the baseline is schema {}, this command reads schema {SCHEMA}; record a new one with `cargo xtask bench --baseline`",
                b.schema
            ));
        }
        for (name, m) in &b.metrics {
            if !(m.median_ns.is_finite() && m.median_ns > 0.0)
                || !(m.tol_pct.is_finite() && m.tol_pct >= 0.0)
            {
                return Err(format!(
                    "the baseline's metric `{name}` has a median or a tolerance that is not a usable number"
                ));
            }
        }
        Ok(b)
    }
}

// ── The machine ──────────────────────────────────────────────────────────────

/// The processor model: `model name` in `/proc/cpuinfo` on Linux, `machdep.cpu.brand_string` on macOS. **An unidentifiable machine is an
/// error**, because a baseline that cannot say where it was measured cannot be refused on another.
fn processor_model() -> Result<String, String> {
    if let Ok(text) = fs::read_to_string("/proc/cpuinfo") {
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("model name")
                && let Some((_, v)) = rest.split_once(':')
            {
                let v = v.split_whitespace().collect::<Vec<_>>().join(" ");
                if !v.is_empty() {
                    return Ok(v);
                }
            }
        }
    }
    if let Ok(o) = Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        && o.status.success()
    {
        let v = String::from_utf8_lossy(&o.stdout)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if !v.is_empty() {
            return Ok(v);
        }
    }
    Err("cannot identify the processor model (no `model name` in /proc/cpuinfo, no `machdep.cpu.brand_string`)".to_string())
}

fn rustc_version() -> Result<String, String> {
    let o = Command::new("rustc")
        .arg("--version")
        .output()
        .map_err(|e| format!("cannot run `rustc --version`: {e}"))?;
    let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if !o.status.success() || v.is_empty() {
        return Err("`rustc --version` gave no version".to_string());
    }
    Ok(v)
}

fn current_machine() -> Result<Machine, String> {
    Ok(Machine {
        processor: processor_model()?,
        rustc: rustc_version()?,
    })
}

// ── Baseline write ────────────────────────────────────────────────────────────

fn write_new_baseline(results: &BTreeMap<String, f64>) -> ExitCode {
    let machine = match current_machine() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("[bench] {e}: not writing a baseline that cannot say where it was measured");
            return ExitCode::FAILURE;
        }
    };
    let json = Baseline::record(results, machine, env!("CARGO_PKG_VERSION")).render();
    if let Some(parent) = Path::new(BASELINE_PATH).parent() {
        fs::create_dir_all(parent).ok();
    }
    match fs::write(BASELINE_PATH, json) {
        Ok(_) => {
            println!("[bench] baseline written to {}", BASELINE_PATH);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("[bench] write error: {}", e);
            ExitCode::FAILURE
        }
    }
}

// ── Baseline check ────────────────────────────────────────────────────────────

/// What a run found against a baseline. Every list is kept, so a message names every metric and not the first.
#[derive(Debug, Default, PartialEq)]
struct Comparison {
    compared: usize,
    /// `(name, was_ns, now_ns, tol_pct)`
    regressions: Vec<(String, f64, f64, f64)>,
    /// `(name, pct_change)`
    improvements: Vec<(String, f64)>,
    /// Measured, and the baseline has no such metric.
    unbaselined: Vec<String>,
    /// In the baseline, and not measured.
    unmeasured: Vec<String>,
}

fn compare(baseline: &Baseline, results: &BTreeMap<String, f64>) -> Comparison {
    let mut c = Comparison::default();
    for (name, &now) in results {
        match baseline.metrics.get(name) {
            None => c.unbaselined.push(name.clone()),
            Some(m) => {
                c.compared += 1;
                let pct = (now - m.median_ns) / m.median_ns * 100.0;
                if pct > m.tol_pct {
                    c.regressions
                        .push((name.clone(), m.median_ns, now, m.tol_pct));
                } else if pct < -m.tol_pct {
                    c.improvements.push((name.clone(), pct));
                }
            }
        }
    }
    for name in baseline.metrics.keys() {
        if !results.contains_key(name) {
            c.unmeasured.push(name.clone());
        }
    }
    c
}

/// A baseline recorded on another machine says nothing about this one.
fn check_machine(baseline: &Baseline, here: &Machine) -> Result<(), String> {
    if &baseline.machine == here {
        return Ok(());
    }
    Err(format!(
        "the baseline was recorded on another machine ({} / {}), and this is {} / {}: times do not carry across; record one here with `cargo xtask bench --baseline`",
        baseline.machine.processor, baseline.machine.rustc, here.processor, here.rustc
    ))
}

/// Every reason a comparison is not a pass. Empty means pass.
fn failures(c: &Comparison) -> Vec<String> {
    let mut why = Vec::new();
    if c.compared == 0 {
        why.push("nothing was compared: no measured metric has a baseline".to_string());
    }
    for (name, was, now, tol) in &c.regressions {
        why.push(format!(
            "REGRESSION: {name} (was {was:.1} ns, now {now:.1} ns, tolerance {tol:.0}%)"
        ));
    }
    for name in &c.unbaselined {
        why.push(format!("measured and not in the baseline: {name}"));
    }
    for name in &c.unmeasured {
        why.push(format!("in the baseline and not measured: {name}"));
    }
    why
}

/// Read the baseline and refuse it **before the benches run**: a baseline of another form, or from another machine, is no reason to spend the
/// minutes the run takes.
fn load_for_check() -> Result<Baseline, String> {
    let text = fs::read_to_string(BASELINE_PATH)
        .map_err(|e| format!("cannot read {BASELINE_PATH}: {e}"))?;
    let baseline = Baseline::parse(&text).map_err(|e| format!("{BASELINE_PATH}: {e}"))?;
    check_machine(&baseline, &current_machine()?)?;
    Ok(baseline)
}

fn check_against_baseline(baseline: &Baseline, results: &BTreeMap<String, f64>) -> ExitCode {
    let c = compare(baseline, results);
    for (name, pct) in &c.improvements {
        println!("[bench] IMPROVEMENT: {name} {pct:.1}%");
    }
    let why = failures(&c);
    if why.is_empty() {
        println!(
            "[bench] PASS: {} metric(s) compared, 0 regression(s), {} improvement(s)",
            c.compared,
            c.improvements.len()
        );
        return ExitCode::SUCCESS;
    }
    for w in &why {
        eprintln!("[bench] FAIL: {w}");
    }
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn combining_recognised_flags_is_fine() {
        assert_eq!(
            first_unrecognized(&strs(&["--check", "--fast"])).map(str::to_string),
            None
        );
        assert_eq!(
            first_unrecognized(&strs(&["--baseline"])).map(str::to_string),
            None
        );
    }

    #[test]
    fn help_is_not_unrecognised() {
        assert_eq!(first_unrecognized(&strs(&["--help"])), None);
        assert_eq!(first_unrecognized(&strs(&["-h"])), None);
    }

    #[test]
    fn an_unrecognised_flag_is_named() {
        assert_eq!(first_unrecognized(&strs(&["--basline"])), Some("--basline"));
    }

    #[test]
    fn an_unrecognised_flag_after_recognised_ones_is_still_found() {
        assert_eq!(
            first_unrecognized(&strs(&["--check", "--nonsense"])),
            Some("--nonsense")
        );
    }

    /// Criterion prints picoseconds for the fastest benches; read as nanoseconds they are a regression of a thousand times.
    #[test]
    fn picoseconds_are_read_and_an_unknown_unit_is_not_a_number() {
        assert!((to_ns(500.0, "ps").unwrap() - 0.5).abs() < 0.001);
        assert_eq!(to_ns(1.0, "fortnights"), None);
    }

    /// Together they would have measured, overwritten the baseline and compared nothing.
    #[test]
    fn baseline_with_check_is_refused() {
        assert_eq!(
            cmd_bench(&strs(&["--check", "--baseline"])),
            ExitCode::from(2)
        );
    }

    #[test]
    fn to_ns_conversions() {
        assert!((to_ns(1.0, "ns").unwrap() - 1.0).abs() < 0.001);
        assert!((to_ns(1.0, "µs").unwrap() - 1000.0).abs() < 0.001);
        assert!((to_ns(1.0, "ms").unwrap() - 1_000_000.0).abs() < 1.0);
    }

    #[test]
    fn parse_criterion_output_extracts_medians() {
        let sample = "\
cap/require_cap/ok      time:   [8.91 ns 9.01 ns 9.15 ns]\n\
semantic/encode         time:   [33.1 ns 34.3 ns 35.2 ns]\n";
        let results = parse_criterion_output(sample);
        let want: BTreeMap<String, f64> = [
            ("cap_require_cap_ok".to_string(), 9.01),
            ("semantic_encode".to_string(), 34.3),
        ]
        .into_iter()
        .collect();
        assert_eq!(results, want);
    }

    #[test]
    fn extract_median_ns_ns_unit() {
        let line = "cap/ok  time:   [8.91 ns 9.01 ns 9.15 ns]";
        assert_eq!(extract_median_ns(line), Some(9.01));
    }

    #[test]
    fn extract_median_ns_us_unit() {
        let line = "bundle  time:   [19.1 µs 20.3 µs 21.5 µs]";
        let v = extract_median_ns(line).expect("a median");
        assert!((v - 20_300.0).abs() < 0.001, "expected 20300 ns, got {v}");
    }

    // ── E-195: what `--check` calls a pass ───────────────────────────────────

    fn here() -> Machine {
        Machine {
            processor: "Test Processor 1".into(),
            rustc: "rustc 1.0.0 (abc 2026-01-01)".into(),
        }
    }

    fn measured() -> BTreeMap<String, f64> {
        [
            ("cap_require_cap_ok".to_string(), 9.0),
            ("semantic_encode".to_string(), 34.0),
            ("bundle_build_bundle_4kib".to_string(), 20_000.0),
        ]
        .into_iter()
        .collect()
    }

    fn baseline() -> Baseline {
        Baseline::record(&measured(), here(), "0.57.0")
    }

    #[test]
    fn a_baseline_written_is_a_baseline_read_back() {
        let b = baseline();
        assert_eq!(Baseline::parse(&b.render()).expect("reads back"), b);
    }

    #[test]
    fn the_same_run_against_its_own_baseline_passes_and_compares_every_metric() {
        let c = compare(&baseline(), &measured());
        assert_eq!(c.compared, 3);
        assert_eq!(failures(&c), Vec::<String>::new());
    }

    #[test]
    fn a_planted_regression_fails_and_names_the_metric() {
        let written = baseline().render();
        let read = Baseline::parse(&written).unwrap();
        let mut now = measured();
        *now.get_mut("semantic_encode").unwrap() = 34.0 * 1.5; // +50%, tolerance 20%
        let why = failures(&compare(&read, &now));
        assert_eq!(why.len(), 1, "{why:?}");
        assert!(
            why[0].contains("REGRESSION") && why[0].contains("semantic_encode"),
            "{why:?}"
        );
    }

    #[test]
    fn a_change_inside_the_tolerance_is_not_a_regression() {
        let mut now = measured();
        *now.get_mut("semantic_encode").unwrap() = 34.0 * 1.1;
        assert_eq!(failures(&compare(&baseline(), &now)), Vec::<String>::new());
    }

    #[test]
    fn an_improvement_beyond_the_band_is_noticed_and_does_not_fail() {
        let mut now = measured();
        *now.get_mut("semantic_encode").unwrap() = 34.0 * 0.5;
        let c = compare(&baseline(), &now);
        assert_eq!(c.improvements.len(), 1);
        assert_eq!(failures(&c), Vec::<String>::new());
    }

    #[test]
    fn nothing_compared_is_not_a_pass() {
        // A baseline that names none of what was measured (the shape the committed file had: `audit_from_bytes_ns` against `audit_from_bytes`).
        let mut other = BTreeMap::new();
        other.insert("audit_from_bytes_ns".to_string(), 7.7);
        let b = Baseline::record(&other, here(), "0.9.4");
        let why = failures(&compare(&b, &measured()));
        assert!(
            why.iter().any(|w| w.contains("nothing was compared")),
            "{why:?}"
        );
        assert!(
            why.iter().any(|w| w.contains("audit_from_bytes_ns")),
            "{why:?}"
        );
    }

    #[test]
    fn a_measured_metric_with_no_baseline_fails() {
        let mut b = baseline();
        b.metrics.remove("semantic_encode");
        let why = failures(&compare(&b, &measured()));
        assert_eq!(
            why,
            vec!["measured and not in the baseline: semantic_encode".to_string()]
        );
    }

    #[test]
    fn a_baseline_metric_that_was_not_measured_fails() {
        let mut now = measured();
        now.remove("cap_require_cap_ok");
        let why = failures(&compare(&baseline(), &now));
        assert_eq!(
            why,
            vec!["in the baseline and not measured: cap_require_cap_ok".to_string()]
        );
    }

    #[test]
    fn a_baseline_recorded_on_another_machine_is_refused() {
        let mut other = here();
        other.processor = "Another Processor".into();
        let err = check_machine(&baseline(), &other).unwrap_err();
        assert!(
            err.contains("another machine") && err.contains("Another Processor"),
            "{err}"
        );
        let mut other_rustc = here();
        other_rustc.rustc = "rustc 2.0.0".into();
        assert!(check_machine(&baseline(), &other_rustc).is_err());
        assert!(check_machine(&baseline(), &here()).is_ok());
    }

    #[test]
    fn a_baseline_of_another_form_is_refused_not_read_as_empty() {
        // The form the file had until 0.57: a `median` key, no machine, schema 1.
        let old = r#"{ "schema": 1, "version": "0.9.4", "metrics": { "cap_require_ok_ns": { "median": 9.0, "unit": "ns", "tol_pct": 20 } } }"#;
        assert!(Baseline::parse(old).is_err());
        let mut b = baseline();
        b.schema = 1;
        let err = Baseline::parse(&b.render()).unwrap_err();
        assert!(err.contains("schema 1"), "{err}");
    }

    #[test]
    fn a_median_that_is_not_a_usable_number_is_refused() {
        let mut b = baseline();
        b.metrics.get_mut("semantic_encode").unwrap().median_ns = 0.0;
        assert!(Baseline::parse(&b.render()).is_err());
    }

    #[test]
    fn what_is_recorded_about_the_machine_is_the_processor_and_the_compiler_only() {
        let text = baseline().render();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let keys: Vec<&str> = v["machine"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["processor", "rustc"]);
    }

    #[test]
    fn the_committed_baseline_is_in_the_form_the_command_writes() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benches/baseline.json");
        let text = fs::read_to_string(&path).expect("benches/baseline.json is committed");
        let b = Baseline::parse(&text).unwrap_or_else(|e| panic!("{e}"));
        assert!(!b.metrics.is_empty());
        assert!(!b.machine.processor.is_empty() && b.machine.rustc.starts_with("rustc "));
    }
}
