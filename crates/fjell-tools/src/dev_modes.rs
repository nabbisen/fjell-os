//! `cargo xtask dev run [--trace] [--measure] [--gdb]`
//! Developer mode tooling for the Fjell service development loop.
//! RFC-v0.14-005.
//!
//! `--gdb` starts QEMU paused with a gdb stub. `--trace` boots the kernel and prints
//! the serial lines that carry a `TEST:` or `FLEET:` marker, with the time each arrived.
//! **`--measure` does not exist** (RFC-0.57-007 D8, E-182): it printed a measurement
//! written in this file, after a half-second pause that looked like waiting; it now
//! says so and fails. Neither mode invents output when it cannot do its job.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::Duration;

const KERNEL: &str = "target/riscv64gc-unknown-none-elf/release/fjell-kernel";
const GDB_PORT: u16 = 1234;

/// What `--measure` says. It names no digest, no sequence number and no bundle: it has nothing to show.
const MEASURE_REFUSAL: &str = "[dev] --measure: not available. There is no measurement stream to show: the node keeps its measurement chain inside `measuredd` and offers no live feed of it, and this mode used to print a measurement that was written in this file. To read what a boot measured, run `cargo xtask qemu-negative measurement` and read its serial log (`measuredd: event ...`), or `cargo xtask test-all`.";

pub fn cmd_dev_run(args: &[String]) -> ExitCode {
    let trace = args.iter().any(|a| a == "--trace");
    let measure = args.iter().any(|a| a == "--measure");
    let gdb = args.iter().any(|a| a == "--gdb");
    let svc = args
        .windows(2)
        .find(|w| w[0] == "--svc")
        .and_then(|w| w.get(1))
        .cloned()
        .unwrap_or_else(|| "fjell-hello".into());

    // Refused before anything else: whether a kernel exists changes nothing about a mode that is not there.
    if measure {
        eprintln!("{}", MEASURE_REFUSAL);
        return ExitCode::FAILURE;
    }

    if !Path::new(KERNEL).exists() {
        eprintln!("[dev] kernel not found — run `cargo xtask build` first");
        return ExitCode::FAILURE;
    }

    if gdb {
        return run_gdb_mode(&svc);
    }
    if trace {
        return run_trace_mode(&svc);
    }
    eprintln!("[dev] specify one of --trace, --gdb");
    ExitCode::FAILURE
}

// ── --trace mode ──────────────────────────────────────────────────────────────

fn run_trace_mode(svc: &str) -> ExitCode {
    println!(
        "[dev] --trace: booting the kernel under QEMU; printing the serial lines that contain `TEST:` or `FLEET:`"
    );
    println!("[dev] each line is prefixed with the seconds since launch: [t=<secs>s] <line>");
    println!("[dev] service argument (not used by this mode): {}", svc);
    println!("[dev] Ctrl-C to stop\n");

    // Start QEMU in background
    let mut qemu = match Command::new("qemu-system-riscv64")
        .args([
            "-machine",
            "virt",
            "-cpu",
            "rv64",
            "-m",
            "128M",
            "-nographic",
            "-bios",
            "none",
            "-kernel",
            KERNEL,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            // Nothing is printed in place of the trace: a stream that was not produced is not shown (RFC-0.57-007 D8, E-182).
            eprintln!(
                "[dev] --trace: QEMU launch failed: {} (is qemu-system-riscv64 installed?); no trace was produced",
                e
            );
            return ExitCode::FAILURE;
        }
    };

    // Read stdout and decode semantic intent records
    let stdout = qemu.stdout.take().unwrap();
    let reader = BufReader::new(stdout);
    let start = std::time::Instant::now();

    for line in reader.lines().flatten() {
        let t = start.elapsed().as_secs_f64();
        // Decode any semantic record markers embedded in the serial log
        if line.contains("TEST:") || line.contains("FLEET:") {
            println!("[t={:.3}s] {}", t, line);
        }
        // Stop on pass marker
        if line.contains("TEST:M8:PASS") || line.contains("TEST:V0.10-FLEET-DEMO:PASS") {
            println!("[dev] --trace: PASS marker seen — stopping");
            break;
        }
    }
    let _ = qemu.kill();
    ExitCode::SUCCESS
}

// ── --gdb mode ────────────────────────────────────────────────────────────────

fn run_gdb_mode(svc: &str) -> ExitCode {
    println!(
        "[dev] --gdb: launching QEMU with gdbserver on port {}",
        GDB_PORT
    );
    println!("[dev] service argument (not used by this mode): {}", svc);
    println!();

    let gdb_binary = find_gdb_binary();

    // Try to launch QEMU with GDB stub
    let qemu_result = Command::new("qemu-system-riscv64")
        .args([
            "-machine",
            "virt",
            "-cpu",
            "rv64",
            "-m",
            "128M",
            "-nographic",
            "-bios",
            "none",
            "-kernel",
            KERNEL,
            "-s",
            "-S", // -s: gdbserver on :1234, -S: start paused
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    match qemu_result {
        Ok(mut qemu) => {
            // Give QEMU a moment to start the gdbserver
            thread::sleep(Duration::from_millis(300));

            println!("[dev] kernel paused at _start. Attach with:");
            println!("[dev]   {} \\", gdb_binary);
            println!("[dev]       -ex 'target remote :{}'  \\", GDB_PORT);
            println!("[dev]       -ex 'set architecture riscv:rv64' \\");
            println!("[dev]       {}", KERNEL);
            println!();
            println!("[dev] Press Enter to terminate QEMU …");
            let _ = std::io::stdin().read_line(&mut String::new());
            let _ = qemu.kill();
        }
        Err(_) => {
            println!("[dev] QEMU not available — printing attach instructions only:");
            println!("[dev]   {} \\", gdb_binary);
            println!("[dev]       -ex 'target remote :{}'  \\", GDB_PORT);
            println!("[dev]       {}", KERNEL);
        }
    }
    ExitCode::SUCCESS
}

fn find_gdb_binary() -> &'static str {
    // Prefer riscv64-specific GDB
    for candidate in &["gdb-multiarch", "riscv64-linux-gnu-gdb", "gdb"] {
        if Command::new(candidate)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok()
        {
            return candidate;
        }
    }
    "gdb-multiarch"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC-0.57-007 D8, acceptance criterion 6: `--measure` fails, whether or not a kernel exists, and says why without printing a measurement.
    #[test]
    fn measure_fails_and_prints_no_measurement() {
        assert!(ExitCode::FAILURE == cmd_dev_run(&["--measure".to_string()]));
        // The message holds no digest (64 hex digits), no `seq`, and no bundle name.
        let hex_run = MEASURE_REFUSAL
            .split(|c: char| !c.is_ascii_hexdigit())
            .any(|w| w.len() >= 16);
        assert!(!hex_run, "{MEASURE_REFUSAL}");
        for invented in [
            "a3b4c5d6",
            "fjell-hello@0.1.0",
            "seq        :",
            "prev_digest",
        ] {
            assert!(!MEASURE_REFUSAL.contains(invented));
        }
        assert!(MEASURE_REFUSAL.contains("not available"));
    }

    /// With no mode at all the command fails and names the modes that exist.
    #[test]
    fn dev_run_without_a_mode_fails() {
        // The kernel image may or may not be built here; either way no mode was named.
        assert!(ExitCode::FAILURE == cmd_dev_run(&[]));
    }

    /// The source holds no stream of made-up trace lines and no made-up measurement (a text check, with the mutation in the review request as the control).
    #[test]
    fn the_source_holds_no_invented_output() {
        let code: String = include_str!("dev_modes.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap()
            .to_string();
        for invented in [
            "demo trace stream",
            "PLATFORM.PROFILES_READY",
            "a3b4c5d6e7f80910",
            "measurement #1",
            // Hints `--gdb` used to print that name things the tree does not have: no `dev-symbols` feature, no `docs/dev/breakpoints.gdb`,
            // no `fjell_kernel::init::run` or `service_manager::ready` function.
            "dev-symbols",
            "breakpoints.gdb",
            "fjell_kernel::init::run",
            "service_manager::ready",
        ] {
            assert!(!code.contains(invented), "{invented}");
        }
    }
}
