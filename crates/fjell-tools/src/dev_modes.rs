//! `cargo xtask dev run <--trace|--gdb>` (exactly one of the two; `--measure` does not exist, see below)
//! Developer mode tooling for the Fjell service development loop.
//! RFC-v0.14-005; RFC-0.57-009 D4/A3.
//!
//! `--trace` boots the kernel as the smoke test does (the same command line, a **blank disk**) and prints the serial lines that carry a
//! `TEST:` marker, with the time each arrived. It **ends by itself**: it returns success only when the smoke profile's own pass marker
//! has been printed, and fails if QEMU ends first or the smoke profile's own time limit passes. It stops the QEMU it started, by that
//! process's handle, and **no other** -- nothing here finds a process by name.
//!
//! `--gdb` starts the same machine paused with a gdb stub on port 1234, and says the kernel is waiting only once QEMU is running and the
//! port is listening; if QEMU is missing, stops at once, or the port is taken, it fails and says which.
//!
//! **`--measure` does not exist** (RFC-0.57-007 D8, E-182): it printed a measurement written in this file, after a half-second pause
//! that looked like waiting; it now says so and fails. **`--svc` is refused**: it was accepted and did nothing. No mode invents output
//! when it cannot do its job.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::qemu_run::{Profile, base_argv};

const GDB_PORT: u16 = 1234;

/// What `--measure` says. It names no digest, no sequence number and no bundle: it has nothing to show.
const MEASURE_REFUSAL: &str = "[dev] --measure: not available. There is no measurement stream to show: the node keeps its measurement chain inside `measuredd` and offers no live feed of it, and this mode used to print a measurement that was written in this file. To read what a boot measured, run `cargo xtask qemu-negative measurement` and read its serial log (`measuredd: event ...`), or `cargo xtask test-all`.";

/// What `--svc` says. The option named a service the modes never read.
const SVC_REFUSAL: &str = "[dev] --svc: not accepted. `dev run` boots the whole node, not one service, and this option was read and never used. To check a service's manifest, run `cargo xtask dev lint <manifest.toml>`.";

pub fn cmd_dev_run(args: &[String]) -> ExitCode {
    // Refused before anything else: whether a kernel exists changes nothing about a mode or an option that is not there.
    if args.iter().any(|a| a == "--measure") {
        eprintln!("{}", MEASURE_REFUSAL);
        return ExitCode::FAILURE;
    }
    if args.iter().any(|a| a == "--svc") {
        eprintln!("{}", SVC_REFUSAL);
        return ExitCode::FAILURE;
    }
    if let Some(other) = args.iter().find(|a| *a != "--trace" && *a != "--gdb") {
        eprintln!("[dev] unknown argument `{other}`; the modes are --trace and --gdb");
        return ExitCode::FAILURE;
    }
    let trace = args.iter().any(|a| a == "--trace");
    let gdb = args.iter().any(|a| a == "--gdb");
    if trace == gdb {
        eprintln!("[dev] specify exactly one of --trace, --gdb");
        return ExitCode::FAILURE;
    }

    // The machine is the smoke test's: its profile is the one place the kernel path, the disk size, the marker and the time limit are written.
    let profile = crate::smoke::default_profile();
    if !profile.kernel.exists() {
        eprintln!("[dev] kernel not found — run `cargo xtask build` first");
        return ExitCode::FAILURE;
    }
    let disk = match BlankDisk::create() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[dev] cannot create the blank disk the smoke test boots with: {e}");
            return ExitCode::FAILURE;
        }
    };
    if gdb {
        return run_gdb_mode(&profile, &disk);
    }
    run_trace_mode(qemu_command(&profile, &disk, &[]), &profile, &disk)
}

// ── the machine ───────────────────────────────────────────────────────────────

/// A zero-filled 16 MiB disk image in the temp directory, **deleted when this is dropped**. The smoke test makes its own the same way, in
/// `fjell-disk.img`; this one has its own name so a `dev run` beside a test run touches nothing the test owns.
struct BlankDisk {
    path: PathBuf,
}

impl BlankDisk {
    fn create() -> std::io::Result<Self> {
        let path = std::env::temp_dir().join(format!("fjell-dev-run-{}.img", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::fs::File::create(&path)?.set_len(16 * 1024 * 1024)?;
        Ok(Self { path })
    }

    /// Take the name away once QEMU has the file open: QEMU keeps its open file, and a run ended by Ctrl-C (which runs no `Drop`) then
    /// leaves nothing behind.
    fn unlink(&self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

impl Drop for BlankDisk {
    fn drop(&mut self) {
        self.unlink();
    }
}

/// The smoke test's QEMU command line (`qemu_run::base_argv`, the function every profile's command comes from) with this disk, and `extra`
/// after it. `base_argv` begins with the `timeout <secs>` wrapper the smoke runner puts in front; this module keeps its own time limit and
/// ends its own child, so those two words are dropped.
fn qemu_command(p: &Profile, disk: &BlankDisk, extra: &[&str]) -> Command {
    let drive = format!("file={},format=raw,if=none,id=hd0", disk.path.display());
    let argv = base_argv(p, &p.kernel.to_string_lossy(), &drive);
    let mut cmd = Command::new(&argv[1]);
    cmd.args(&argv[2..]).args(extra);
    cmd
}

/// A child that is killed and reaped when this goes out of scope, however the function that holds it returns. It is the **handle** that is
/// stopped, which is a process this module started: nothing in this file looks a process up by name.
struct Guard(Child);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// ── --trace mode ──────────────────────────────────────────────────────────────

/// How a `--trace` run ended.
#[derive(Debug)]
enum TraceEnd {
    /// The pass marker was printed; the child was stopped.
    Marker,
    /// The child ended first, with this status (`None`: its output closed and its status could not be read).
    Ended(Option<ExitStatus>),
    /// The time limit passed first; the child was stopped.
    Timeout,
    /// The command could not be started.
    NotStarted(std::io::Error),
}

fn run_trace_mode(qemu: Command, profile: &Profile, disk: &BlankDisk) -> ExitCode {
    let marker = profile.expected_markers[0].as_str();
    let limit = Duration::from_secs(profile.timeout_secs as u64);
    println!(
        "[dev] --trace: booting the kernel as the smoke test does (blank disk), printing the serial lines that contain `TEST:`; stops at `{marker}`, or fails after {} s",
        limit.as_secs()
    );
    println!("[dev] each line is prefixed with the seconds since launch: [t=<secs>s] <line>\n");

    match trace(qemu, marker, limit, |t, line| {
        disk.unlink(); // the kernel is running, so QEMU has it open
        println!("[t={:.3}s] {}", t.as_secs_f64(), line)
    }) {
        TraceEnd::Marker => {
            println!("[dev] --trace: `{marker}` seen — QEMU stopped");
            ExitCode::SUCCESS
        }
        TraceEnd::Ended(status) => {
            eprintln!(
                "[dev] --trace: FAIL — QEMU ended before `{marker}` appeared ({}); no trace of a good boot was produced",
                status.map_or("status unknown".to_string(), |s| s.to_string())
            );
            ExitCode::FAILURE
        }
        TraceEnd::Timeout => {
            eprintln!(
                "[dev] --trace: FAIL — `{marker}` did not appear within {} s (the smoke profile's own limit); QEMU stopped",
                limit.as_secs()
            );
            ExitCode::FAILURE
        }
        TraceEnd::NotStarted(e) => {
            // Nothing is printed in place of the trace: a stream that was not produced is not shown (RFC-0.57-007 D8, E-182).
            eprintln!(
                "[dev] --trace: QEMU launch failed: {e} (is qemu-system-riscv64 installed?); no trace was produced"
            );
            ExitCode::FAILURE
        }
    }
}

/// Run `cmd`, calling `show(time since launch, line)` for each output line that contains `TEST:`, until a line contains `marker`
/// (success), the output closes (the child ended), or `limit` passes. **The child it started is stopped on every path out of here;
/// no other process is touched.**
fn trace(
    mut cmd: Command,
    marker: &str,
    limit: Duration,
    mut show: impl FnMut(Duration, &str),
) -> TraceEnd {
    // stdin is not the terminal's: QEMU with `-nographic` reads its serial input from it, and this mode has nothing to send.
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    let start = Instant::now();
    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return TraceEnd::NotStarted(e),
    };
    let mut guard = Guard(child);
    let stdout = guard.0.stdout.take().expect("stdout was piped");

    // The reader runs on its own thread so that the time limit is judged by this one, and a boot that prints nothing still ends.
    let (tx, rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        for line in BufReader::new(stdout).split(b'\n').map_while(Result::ok) {
            if tx
                .send(String::from_utf8_lossy(&line).into_owned())
                .is_err()
            {
                break;
            }
        }
    });

    loop {
        let Some(left) = limit.checked_sub(start.elapsed()) else {
            return TraceEnd::Timeout;
        };
        match rx.recv_timeout(left) {
            Ok(line) => {
                if line.contains("TEST:") {
                    show(start.elapsed(), &line);
                }
                if line.contains(marker) {
                    return TraceEnd::Marker;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => return TraceEnd::Timeout,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                // The output closed: the child has ended or is about to; its status says how.
                let status = guard.0.wait().ok();
                return TraceEnd::Ended(status);
            }
        }
    }
}

// ── --gdb mode ────────────────────────────────────────────────────────────────

fn run_gdb_mode(profile: &Profile, disk: &BlankDisk) -> ExitCode {
    println!("[dev] --gdb: launching QEMU with a gdb stub on port {GDB_PORT}");

    // QEMU stops at once when the port is taken, and says so only on its own stderr: ask first, so that the reason is stated here.
    if let Err(e) = port_is_free(GDB_PORT) {
        eprintln!(
            "[dev] --gdb: FAIL — port {GDB_PORT} is in use ({e}); nothing was started. Stop what holds it, or attach to that."
        );
        return ExitCode::FAILURE;
    }

    // A listener on IPv6 only leaves the IPv4 port free to bind, so the question above misses it. It would then be taken for QEMU's
    // below, and gdb's `:1234` may reach it instead of QEMU.
    if port_listening(GDB_PORT) == Some(true) {
        eprintln!(
            "[dev] --gdb: FAIL — something already listens on port {GDB_PORT}; nothing was started. Stop what holds it, or attach to that."
        );
        return ExitCode::FAILURE;
    }

    let mut qemu = qemu_command(
        profile,
        disk,
        &["-s", "-S"], // -s: gdb stub on :1234, -S: start paused
    );
    qemu.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    let child = match qemu.spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!(
                "[dev] --gdb: FAIL — QEMU launch failed: {e} (is qemu-system-riscv64 installed?); nothing is waiting"
            );
            return ExitCode::FAILURE;
        }
    };
    let mut guard = Guard(child);

    // "Waiting" is said only once QEMU is listening on the port, and never if it ended first.
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match guard.0.try_wait() {
            Ok(Some(status)) => {
                eprintln!(
                    "[dev] --gdb: FAIL — QEMU ended at once ({status}); the kernel is not waiting. Its own message is above."
                );
                return ExitCode::FAILURE;
            }
            Ok(None) => {}
            Err(e) => {
                eprintln!("[dev] --gdb: FAIL — cannot tell whether QEMU is running: {e}");
                return ExitCode::FAILURE;
            }
        }
        match port_listening(GDB_PORT) {
            Some(true) => break,
            Some(false) if Instant::now() < deadline => thread::sleep(Duration::from_millis(50)),
            Some(false) => {
                eprintln!(
                    "[dev] --gdb: FAIL — QEMU is running but nothing listens on port {GDB_PORT} after 5 s; the kernel is not waiting for a debugger"
                );
                return ExitCode::FAILURE;
            }
            // No way to ask here (not Linux): QEMU has run for a moment without ending, which is all that can be said.
            None => {
                thread::sleep(Duration::from_millis(500));
                if let Ok(Some(status)) = guard.0.try_wait() {
                    eprintln!("[dev] --gdb: FAIL — QEMU ended ({status})");
                    return ExitCode::FAILURE;
                }
                println!(
                    "[dev] (this platform cannot show whether the port is listening; QEMU is running)"
                );
                break;
            }
        }
    }

    disk.unlink(); // QEMU has it open, and Ctrl-C from here on runs no destructor
    let gdb_binary = find_gdb_binary();
    println!("[dev] kernel paused at _start, listening on port {GDB_PORT}. Attach with:");
    println!("[dev]   {gdb_binary} \\");
    println!("[dev]       -ex 'target remote :{GDB_PORT}'  \\");
    println!("[dev]       -ex 'set architecture riscv:rv64' \\");
    println!("[dev]       {}", profile.kernel.display());
    println!();
    println!("[dev] Press Enter to terminate QEMU …");
    let _ = std::io::stdin().read_line(&mut String::new());
    ExitCode::SUCCESS
}

/// `Ok` if nothing is listening on `port` here (it could be bound), else why it could not be.
fn port_is_free(port: u16) -> Result<(), String> {
    std::net::TcpListener::bind(("0.0.0.0", port))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Whether some process is listening on TCP `port`, read from `/proc/net/tcp` and `tcp6` -- without connecting, because a connection to
/// QEMU's gdb stub that closes lets the paused guest run. `None` where those files do not exist.
fn port_listening(port: u16) -> Option<bool> {
    let mut read_any = false;
    for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
        let Ok(text) = std::fs::read_to_string(table) else {
            continue;
        };
        read_any = true;
        if listens_on(&text, port) {
            return Some(true);
        }
    }
    read_any.then_some(false)
}

/// Whether a `/proc/net/tcp`-format table has a socket in state LISTEN (`0A`) whose local port is `port`.
fn listens_on(table: &str, port: u16) -> bool {
    table.lines().skip(1).any(|l| {
        let mut f = l.split_whitespace();
        let local = f.nth(1).and_then(|a| a.rsplit(':').next());
        let state = f.nth(1); // fields: sl, local, remote, state
        local.is_some_and(|p| u16::from_str_radix(p, 16) == Ok(port)) && state == Some("0A")
    })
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
        for invented in ["a3b4c5d6", "seq        :", "prev_digest"] {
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

    /// RFC-0.57-009 A3: `--svc` was read and never used; it is refused, with either mode, before a kernel is looked for.
    #[test]
    fn svc_is_refused() {
        for args in [
            &["--trace", "--svc", "fjell-hello"][..],
            &["--gdb", "--svc", "x"][..],
            &["--svc"][..],
        ] {
            let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
            assert!(ExitCode::FAILURE == cmd_dev_run(&a), "{args:?}");
        }
        assert!(SVC_REFUSAL.contains("not accepted"));
        // an argument that is not a mode is refused too, not skipped; two modes at once are not one mode
        assert!(ExitCode::FAILURE == cmd_dev_run(&["--tracee".to_string()]));
        assert!(ExitCode::FAILURE == cmd_dev_run(&["--trace".to_string(), "--gdb".to_string()]));
    }

    /// The machine is the smoke test's: the command is `base_argv`'s with the `timeout` wrapper dropped, a drive on the blank disk, and the
    /// kernel the profile names; the marker and limit come from the smoke profile and are not written here.
    #[test]
    fn the_machine_is_the_smoke_profile_with_a_blank_disk() {
        let p = crate::smoke::default_profile();
        let disk = BlankDisk::create().unwrap();
        let cmd = qemu_command(&p, &disk, &["-s", "-S"]);
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(cmd.get_program(), "qemu-system-riscv64");
        assert_eq!(args[0], "-machine");
        assert!(args.contains(&p.kernel.to_string_lossy().into_owned()));
        assert!(
            args.iter()
                .any(|a| a.starts_with("file=") && a.contains("fjell-dev-run-"))
        );
        assert!(args.ends_with(&["-s".to_string(), "-S".to_string()]));
        // blank: 16 MiB of zeros
        let bytes = std::fs::read(&disk.path).unwrap();
        assert_eq!(bytes.len(), 16 * 1024 * 1024);
        assert!(bytes.iter().all(|b| *b == 0));
        let path = disk.path.clone();
        drop(disk);
        assert!(!path.exists(), "the disk is removed when the run is over");
        assert_eq!(p.expected_markers, ["TEST:M8:PASS"]);
        assert_eq!(p.timeout_secs, 60);
    }

    fn sh(script: &str) -> Command {
        let mut c = Command::new("sh");
        c.args(["-c", script]);
        c
    }

    fn alive(pid: u32) -> bool {
        // A reaped child has no entry; one that is stopped but not reaped shows as Z (zombie), which is not running.
        std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .map(|s| !s.rsplit(") ").next().unwrap_or("").starts_with('Z'))
            .unwrap_or(false)
    }

    /// Criterion 2, in small: `trace` stops at the marker, returns success, ends the child it started -- and a second process started beside
    /// it is still running afterwards. The second is this test's own, stopped here by its id.
    #[test]
    fn trace_ends_at_the_marker_and_stops_only_its_own_child() {
        let mut beside = Command::new("sleep").arg("300").spawn().unwrap();
        let beside_id = beside.id();
        let mut shown = Vec::new();
        let end = trace(
            // prints a line, the marker, then would run for a long time (as a booted node does)
            sh("echo noise; echo TEST:X:PASS; echo after; exec sleep 300"),
            "TEST:X:PASS",
            Duration::from_secs(20),
            |_, l| shown.push(l.to_string()),
        );
        assert!(matches!(end, TraceEnd::Marker), "{end:?}");
        assert_eq!(
            shown,
            ["TEST:X:PASS"],
            "only `TEST:` lines are shown, and nothing after the marker"
        );
        assert!(alive(beside_id), "the second process must still be running");
        beside.kill().unwrap();
        beside.wait().unwrap();
    }

    /// Criterion 6: QEMU stopped half-way (it ends before the marker) is a failure, with its status.
    #[test]
    fn trace_fails_when_the_child_ends_early() {
        let end = trace(
            sh("echo TEST:OTHER:PASS; exit 3"),
            "TEST:X:PASS",
            Duration::from_secs(20),
            |_, _| {},
        );
        match end {
            TraceEnd::Ended(Some(s)) => assert_eq!(s.code(), Some(3)),
            other => panic!("{other:?}"),
        }
    }

    /// A boot that prints nothing and does not end is stopped at the limit and fails.
    #[test]
    fn trace_fails_at_the_time_limit_and_stops_its_child() {
        let t0 = Instant::now();
        let end = trace(
            sh("exec sleep 300"),
            "TEST:X:PASS",
            Duration::from_millis(700),
            |_, _| {},
        );
        assert!(matches!(end, TraceEnd::Timeout), "{end:?}");
        assert!(t0.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn trace_fails_when_the_command_does_not_exist() {
        let end = trace(
            Command::new("fjell-no-such-program"),
            "TEST:X:PASS",
            Duration::from_secs(5),
            |_, _| {},
        );
        assert!(matches!(end, TraceEnd::NotStarted(_)), "{end:?}");
    }

    /// Criterion 6, `--gdb`: a port that is taken is found out and refused before anything starts. While this test holds the port, both functions say
    /// so, always. Once it lets go, they say it is free -- unless another test in this binary has been handed the same ephemeral port in that
    /// instant, so a fresh port is tried a few times: a function that never said "free" would fail every attempt.
    #[test]
    fn a_taken_port_is_refused() {
        let mut said_free = false;
        for _ in 0..20 {
            let held = std::net::TcpListener::bind(("0.0.0.0", 0)).unwrap();
            let port = held.local_addr().unwrap().port();
            assert!(port_is_free(port).is_err(), "port {port} is held here");
            assert_eq!(port_listening(port), Some(true), "port {port} is held here");
            drop(held);
            if port_is_free(port).is_ok() && port_listening(port) == Some(false) {
                said_free = true;
                break;
            }
        }
        assert!(said_free, "a port that was let go is never reported free");
    }

    /// A listener on IPv6 loopback only: the IPv4 bind succeeds, so `port_listening` is what finds it, and `--gdb` asks both.
    #[test]
    fn a_port_held_on_ipv6_only_is_seen_by_the_listening_table() {
        let Ok(held) = std::net::TcpListener::bind(("::1", 0)) else {
            eprintln!("no IPv6 loopback here: not tested");
            return;
        };
        let port = held.local_addr().unwrap().port();
        assert_eq!(port_listening(port), Some(true));
    }

    #[test]
    fn the_listening_table_is_read_by_state_and_port() {
        let t = "  sl  local_address rem_address   st\n   0: 00000000:04D2 00000000:0000 0A 00000000:00000000\n   1: 0100007F:0050 0100007F:9999 01 00000000:00000000\n";
        assert!(listens_on(t, 1234));
        assert!(
            !listens_on(t, 80),
            "port 80 is ESTABLISHED (01) in the table, not listening"
        );
        assert!(!listens_on(t, 81));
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
            // `--trace` printed a line the demo's pass marker and a second stop condition no boot prints.
            "FLEET",
        ] {
            assert!(!code.contains(invented), "{invented}");
        }
    }
}
