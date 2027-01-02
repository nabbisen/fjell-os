//! Fjell OS host-side development tools (`cargo xtask` entry point).
//!
//! Usage: `cargo xtask <subcommand>`
//!
//! Subcommands (some only; every one is in `USAGE` below, which `consistency-check xtask-help` holds equal to the dispatch):
//!   build-services                     — build service crates → prebuilt/*.bin
//!   build                              — build-services + fjell-kernel,
//!                                        then the crate-level-allow census
//!                                        (RFC-0.37-002 R5, below)
//!   lint-allow-report                  — crate-level #![allow(...)] census
//!                                        alone, as a record figure, never
//!                                        a gate (RFC-0.37-002 R5)
//!   qemu                               — build + launch QEMU interactively
//!   qemu-test [m7|m8]                  — build + run smoke test, check
//!                                        TEST:M*:PASS  (RFC 025)
//!   qemu-negative <category> [--no-build] — build, then run a profile-driven
//!                                        negative test  (RFC 025, RFC 026, RFC 042)
//!   qemu-log-check <log-file> <marker> — substring-match a marker in a
//!                                        captured log  (RFC 025)
//!   qemu-run --profile <name> [--no-build] — build, then run an explicit profile from
//!                                        tests/qemu/profiles/<name>.toml
//!   boot-loop [--boots N] [--jobs J] [--drive-extra S] — boot to the M6 decision
//!                                        many times, each on its own disk (RFC-0.41-006 R5)
//!   release-rehearsal                  — run the release gates; takes minutes, rewrites releases/trust-report.txt (RFC-v0.16-008)
//!   consistency-check [<subcheck>|--all] — declared vs. actual state
//!   normative-accept --decision <D> <ID>… — write the entries of docs/normative-snapshot.toml that a decision changed (RFC-0.57-011)
//!                                        checks  (RFC-v0.22-001, Gate 12)
//!   host-lib-tests                     — every crate's lib tests, workspace-derived;
//!                                        the one definition test-all, CI and Gate 1 share
//!   host-check                         — `cargo check` over every crate the host can type-check,
//!                                        workspace-derived; the one definition test-all and CI share
//!   sdk-examples                       — build, for RISC-V, the services the SDK's pages include
//!                                        (the guide's service is a file, and this compiles it)
//!   test-all [--no-qemu]              — run every test tier; write
//!                                        dated log bundle to tests/runs/
//!   evidence promote ...               — promote a QEMU serial log (or, with
//!                                        `--summary`, a test-all run's summary.json)
//!                                        into tests/evidence/ with provenance
//!                                        (RFC-0.27-004, RFC-0.56-002)
//!   schema dump|check|show <id>        — the .frozen files are generated from the
//!                                        encoders; check fails on drift (RFC-0.33-003)
//!   repro-check                        — fast staleness check: committed
//!                                        prebuilts vs. recorded baseline
//!                                        (--skip-build, no build)
//!   two-build-check                    — the real reproducibility check:
//!                                        two independent builds, compared
//!                                        bit-for-bit  (RFC-0.30-001)

mod audit_trail; // RFC-0.41-001: judging auditd's output against what a test did
mod bench;
mod boot_loop; // RFC-0.41-006 R5: boot to the M6 decision, many times
mod callsite_audit;
mod cargo_metadata; // RFC-0.29-001: derived bare-metal crate set for test-all/CI
mod chain_head;
mod changelog_retire; // RFC-0.57-004 (A3): `changelog retire`, the one way a CHANGELOG section leaves the file
mod cli; // RFC-0.57-002 Amendment 6, E-196: the one place that decides which arguments a command may be given
mod dev; // RFC v0.9-005 developer workflow
mod dev_modes;
mod disk_explain; // RFC-0.55-002 item B: a node's image, read and not touched
mod evidence; // RFC-0.27-004 evidence promotion
mod image_set; // RFC-0.38-001 R6: the independent host recomputation of the image-set digest
mod key_crypto; // RFC-v0.16-006 encrypted key storage
mod lint_allow_report; // RFC-0.37-002 R5: crate-level #![allow(...)] census
mod negative;
mod package_release;
mod qemu;
mod qemu_log_check;
mod qemu_run;
mod qemu_shutdown; // RFC-0.33-001: telling a machine reset from a hang
mod release_preflight; // RFC-0.48-003: what judges a release tag before a Release is created from it
mod release_rehearsal; // RFC-v0.16-008 release gate runner
mod rfc_promote; // RFC-0.43-004 rfc promote (step 7 of the cut)
mod run_info; // RFC-0.56-002 D4: one definition of run-info.txt, written by qemu_run and test_all
mod run_summary; // RFC-0.56-001: one definition of a test-all run's summary.json
mod schema; // RFC-0.33-003: generated .frozen files
mod sdk_examples; // RFC-0.57-002 Amendment 3 A1: the services the SDK's pages include, built for RISC-V
mod sign_bundle;
mod smoke;
mod staged_disk; // RFC-0.54-001 D9: the store tiers' disks, staged and proved before QEMU
mod test_all; // full test-all runner with log bundle
mod trust_report; // RFC 061 §6 Trust Report
mod verus_check; // RFC-v0.17-005 verus proof gate

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // RFC-0.57-002 Amendment 6 (E-196): which arguments a command may be given is decided here, once, before the dispatch does any work.
    match cli::admit(&args, USAGE) {
        cli::Admission::Run => {}
        cli::Admission::Help(text) => {
            println!("{text}");
            return ExitCode::SUCCESS;
        }
        cli::Admission::Refuse(message) => {
            eprintln!("fjell-tools: {message}");
            return ExitCode::from(2);
        }
    }
    match args.first().map(String::as_str) {
        Some("build-services") => {
            if qemu::build_services() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("build") => {
            qemu::build_all();
            ExitCode::SUCCESS
        }
        Some("lint-allow-report") => lint_allow_report::cmd_lint_allow_report(),
        Some("qemu") => qemu::cmd_qemu(),
        Some("qemu-test") => smoke::cmd_qemu_test(args.get(1).map(String::as_str)),
        Some("qemu-negative") => {
            let (category, build) = qemu_run::profile_and_build(&args[1..]);
            negative::cmd_qemu_negative(category, build)
        }
        Some("list-negative-categories") => negative::cmd_list_negative_categories(),
        Some("host-lib-tests") => cargo_metadata::cmd_host_lib_tests(),
        Some("host-check") => cargo_metadata::cmd_host_check(),
        Some("sdk-examples") => sdk_examples::cmd_sdk_examples(),
        Some("host-bin-tests") => cargo_metadata::cmd_host_bin_tests(),
        Some("qemu-log-check") => qemu_log_check::cmd_qemu_log_check(
            args.get(1).map(String::as_str),
            args.get(2).map(String::as_str),
        ),
        Some("boot-loop") => boot_loop::cmd_boot_loop(&args[1..]),
        Some("qemu-run") => {
            // Accept either `qemu-run --profile NAME` or `qemu-run NAME`, with `--no-build` anywhere.
            let (profile, build) = qemu_run::profile_and_build(&args[1..]);
            qemu_run::cmd_qemu_run(profile, build)
        }
        Some("dev") => {
            if args.get(1).map(String::as_str) == Some("run") {
                dev_modes::cmd_dev_run(&args[2.min(args.len())..])
            } else if args.get(1).map(String::as_str) == Some("log-check") {
                dev::cmd_dev_log_check(
                    args.get(2).map(String::as_str),
                    args.get(3).map(String::as_str),
                )
            } else {
                dev::cmd_dev(args.get(1).map(String::as_str), &args[2.min(args.len())..])
            }
        }
        Some("sign-bundle") => sign_bundle::cmd_sign_bundle(&args[1..]),
        Some("verify-bundle-sig") => sign_bundle::cmd_verify_bundle_sig(&args[1..]),
        Some("key") => {
            sign_bundle::cmd_key(args.get(1).map(String::as_str), &args[2.min(args.len())..])
        }
        Some("bench") => bench::cmd_bench(&args[1..]),
        Some("repro-check") => {
            // Forward any extra flags (e.g. --record-baseline, --baseline
            // <path>) after the default --skip-build. Previously these were
            // silently dropped, so `cargo xtask repro-check --record-baseline`
            // had no way to reach the tool at all.
            let status = std::process::Command::new("cargo")
                .args(["run", "-p", "fjell-repro-check", "--", "--skip-build"])
                .args(&args[1..])
                .status()
                .map(|s| s.code().unwrap_or(1))
                .unwrap_or(1);
            if status == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("two-build-check") => {
            // RFC-0.30-001: the real reproducibility check — two genuinely
            // independent builds (a scoped `cargo clean` precedes each one),
            // compared bit-for-bit. Distinct from `repro-check`, which is a
            // fast staleness check against the committed baseline and does
            // not build anything. §5: placed in CI, every push — the
            // measured cost (~2-4s per build) does not warrant deferring it
            // to the release cut or a nightly job.
            let status = std::process::Command::new("cargo")
                .args(["run", "-p", "fjell-repro-check", "--"])
                .args(&args[1..])
                .status()
                .map(|s| s.code().unwrap_or(1))
                .unwrap_or(1);
            if status == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("abi-snapshot") => {
            // RFC-v0.10-002: generate or verify the stable ABI surface snapshot
            let sub = args.get(1).map(String::as_str).unwrap_or("--verify");
            let snap = args
                .windows(2)
                .find(|w| w[0] == "--snapshot")
                .and_then(|w| w.get(1))
                .map(String::as_str)
                .unwrap_or("tests/abi/snapshot.json");
            let argv: Vec<String> = vec![sub.into(), "--snapshot".into(), snap.into()];
            // delegate to the abi-snapshot binary
            let status = std::process::Command::new("cargo")
                .args(["run", "-p", "fjell-abi-snapshot", "--"])
                .args(&argv)
                .status()
                .map(|s| s.code().unwrap_or(1))
                .unwrap_or(1);
            if status == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("readiness-check") => {
            let path = args
                .get(1)
                .map(String::as_str)
                .unwrap_or("docs/src/releasing/v1-readiness.md");
            let status = std::process::Command::new("cargo")
                .args(["run", "-p", "fjell-readiness-check", "--", "--matrix", path])
                .status()
                .map(|s| s.code().unwrap_or(1))
                .unwrap_or(1);
            if status == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(status as u8)
            }
        }
        Some("consistency-check") => {
            // RFC-v0.22-001 (Gate 12): declared vs. actual repository state
            let sub = args.get(1).map(String::as_str).unwrap_or("--all");
            let status = std::process::Command::new("cargo")
                .args(["run", "-q", "-p", "fjell-consistency-check", "--", sub])
                .status()
                .map(|s| s.code().unwrap_or(1))
                .unwrap_or(1);
            if status == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("normative-accept") => {
            // RFC-0.57-011: the one way `docs/normative-snapshot.toml` is written. The check reads it; this writes the entries it is given, and no others.
            let status = std::process::Command::new("cargo")
                .args([
                    "run",
                    "-q",
                    "-p",
                    "fjell-consistency-check",
                    "--",
                    "normative-accept",
                ])
                .args(&args[1..])
                .status()
                .map(|s| s.code().unwrap_or(1))
                .unwrap_or(1);
            if status == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(status as u8)
            }
        }
        Some("disk") => disk_explain::cmd_disk(&args[1..]),
        Some("trust-report") => trust_report::cmd_trust_report(&args[1..]),
        Some("callsite-audit") => callsite_audit::cmd_callsite_audit(),
        Some("package-release") => package_release::cmd_package_release(),
        Some("verus-check") => verus_check::cmd_verus_check(&args[1..]),
        Some("verus-count") => verus_check::cmd_verus_count(&args[1..]),
        Some("rfc") => rfc_promote::cmd_rfc(&args[1..]),
        Some("release-rehearsal") => release_rehearsal::cmd_release_rehearsal(&args[1..]),
        Some("release-preflight") => release_preflight::cmd_release_preflight(&args[1..]),
        Some("release-notes") => release_preflight::cmd_release_notes(&args[1..]),
        Some("changelog") => changelog_retire::cmd_changelog(&args[1..]),
        Some("schema") => schema::cmd_schema(&args[1..]),
        Some("test-all") => test_all::cmd_test_all(&args[1..]),
        Some("evidence") => evidence::cmd_evidence(&args[1..]),
        Some(other) => {
            eprintln!("fjell-tools: unknown subcommand `{other}`");
            usage();
            ExitCode::FAILURE
        }
        None => {
            eprintln!("fjell-tools: no subcommand given");
            usage();
            ExitCode::FAILURE
        }
    }
}

fn usage() {
    // Every arm of the dispatch above must appear here, and nothing here may name a subcommand the
    // dispatch does not have. `consistency-check xtask-help` holds the two equal, because this list
    // was hand-maintained and had drifted to 19 of 39 entries: a command the root README's own
    // Quick Start told the reader to run was missing, so the tool denied having the command its
    // documentation had just recommended. That is the same family as E-025/E-125 -- an explicit
    // enumeration drifting from reality -- in the operator-facing surface rather than in a gate.
    eprintln!("{USAGE}");
}

/// The text of `cargo xtask`'s usage: what `usage()` prints, and what `--help` of a single command is cut from (`cli::admit`).
const USAGE: &str = "Usage: cargo xtask <subcommand>

Every subcommand this tool dispatches is listed below, and `cargo xtask consistency-check xtask-help`
holds the list equal to the dispatch: a command that runs is a command you can find here. Every
subcommand answers `--help` with its own lines from this list and exits 0, and refuses an argument it does not know with exit 2
before it does any work (`cargo xtask <subcommand> --help` is always safe to ask).

Build and boot:
  build-services
  build
  qemu
  qemu-run --profile <name> [--no-build]   build the kernel and the services, then boot the profile; --no-build boots what is built
  qemu-test [m7|m8]
  qemu-negative <capability|ipc|mmio|dma|store|upgrade|...> [--no-build]   as qemu-run: builds first unless told not to
  list-negative-categories
  qemu-log-check <log-file> <marker>
  boot-loop [--boots N] [--jobs J] [--drive-extra STR] [--kernel PATH] [--out DIR]
  disk explain <image>           print the boot's own reports of a node image; reads it only (RFC-0.55-002)
  dev run <--trace|--gdb>        boot as the smoke test does; --trace ends itself at the pass marker  (RFC v0.9-005, RFC-0.57-009)
  dev lint <manifest.toml>  |  dev log-check ...

Tests, audits and proofs:
  test-all [--no-qemu]           run every tier, save logs to tests/runs/
  host-lib-tests                 the entry point CI's `ci-test-lib` job runs
  host-bin-tests
  host-check                     the entry point CI's `ci-check` job runs: `cargo check` over every crate the host can check
  sdk-examples                   build for RISC-V the services the SDK's pages include (the guide's service is a file, not a copy)
  bench
  repro-check [--record-baseline]  compare the images already built with the recorded digests; builds nothing
  two-build-check                the reproducibility check: two independent builds, compared
  callsite-audit
  lint-allow-report
  abi-snapshot
  schema <dump|check|show <id>>
  consistency-check [<subcheck>|--all]  declared vs. actual state (RFC-v0.22-001)
  normative-accept --decision <RFC-… or ADR-…> <identifier>…  record that a decision changed these statements of what must be true, and no others (RFC-0.57-011)
  readiness-check
  verus-check [--candidate] [<target>|--all-pilot|--release-required]  (RFC-v0.17-005; --candidate: RFC-0.43-001 A1, run proofs under a mismatched pin, certifies nothing)
  verus-count                    state the prover's verified counts and the named ids, each with its definition; gates nothing (0.47 item D)

Keys and signatures:
  sign-bundle --bundle <f> --key <k> --out <sig>   sign the SHA-256 of a file (RFC-0.57-010)
  verify-bundle-sig --bundle <f> --sig <s> --pubkey <hex>   prints the SHA-256 and the key id it checked
  key <gen|show> [options]

Release:
  rfc promote <version> [--dry-run]  (RFC-0.43-004: step 7 of the cut -- move the milestone's RFCs accepted/ -> done/; never touches the git index)
  release-rehearsal              run v1.0 tag gates (RFC-v0.16-008)
  release-preflight <tag> [--dry-run] [--main <ref>]  judge a release tag before a GitHub Release is created from it (RFC-0.48-003)
  release-preflight --resolve <sha> [--main <ref>]    find the release tag at a commit, as the workflow does
  release-notes <version>        the Release body: that version's CHANGELOG section + a link to its release record (RFC-0.48-003)
  changelog retire               move CHANGELOG.md's last version section, and its link, to its docs/src/history page (RFC-0.57-004)
  package-release
  trust-report [--dry-run]       RFC 061 §6 six-section trust report; `--verify [--require-published]` reads the committed report against the run summary it cites (RFC-0.56-002)
  evidence promote ...           promote a QEMU log, or with `--summary` a test-all run's summary.json, into tests/evidence/ (RFC-0.27-004, RFC-0.56-002)
";
