//! Minimal JSON reader for `cargo metadata`'s output, plus the derived
//! facts this project needs from it — RFC-0.29-001 R1/R4.
//!
//! Just enough of JSON to read `cargo metadata --format-version 1`'s
//! `packages` array (objects, arrays, strings with the escapes `cargo`
//! actually emits, numbers, booleans, null): not a general-purpose parser,
//! and not meant to become one — it uses no JSON dependency, though this
//! crate has `serde_json` (RFC-0.56-001 D2) and reads its own files with it.

use std::collections::BTreeMap;
use std::process::Command;

#[derive(Debug, Clone)]
pub enum Json {
    Null,
    // Only String/Array/Object are read by this module's own callers today
    // (`bare_metal_crate_names_from` needs exactly `name`/`manifest_path`
    // strings), but the parser must still round-trip every JSON value type
    // `cargo metadata` can emit — a bool or number field elsewhere in the
    // document must not abort parsing just because nothing reads it yet.
    #[allow(dead_code)]
    Bool(bool),
    #[allow(dead_code)]
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(a) => Some(a),
            _ => None,
        }
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(m) => m.get(key),
            _ => None,
        }
    }
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while matches!(self.b.get(self.i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }
    fn parse_value(&mut self) -> Result<Json, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(Json::String),
            Some(b't') => {
                self.expect_lit("true")?;
                Ok(Json::Bool(true))
            }
            Some(b'f') => {
                self.expect_lit("false")?;
                Ok(Json::Bool(false))
            }
            Some(b'n') => {
                self.expect_lit("null")?;
                Ok(Json::Null)
            }
            Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_number(),
            other => Err(format!("unexpected byte {other:?} at offset {}", self.i)),
        }
    }
    fn expect_lit(&mut self, lit: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(lit.as_bytes()) {
            self.i += lit.len();
            Ok(())
        } else {
            Err(format!("expected `{lit}` at offset {}", self.i))
        }
    }
    fn parse_object(&mut self) -> Result<Json, String> {
        self.i += 1; // '{'
        let mut m = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(Json::Object(m));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("expected `:` at offset {}", self.i));
            }
            self.i += 1;
            let val = self.parse_value()?;
            m.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    break;
                }
                other => {
                    return Err(format!(
                        "expected `,` or `}}` at offset {} ({other:?})",
                        self.i
                    ));
                }
            }
        }
        Ok(Json::Object(m))
    }
    fn parse_array(&mut self) -> Result<Json, String> {
        self.i += 1; // '['
        let mut v = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(Json::Array(v));
        }
        loop {
            let val = self.parse_value()?;
            v.push(val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    break;
                }
                other => {
                    return Err(format!(
                        "expected `,` or `]` at offset {} ({other:?})",
                        self.i
                    ));
                }
            }
        }
        Ok(Json::Array(v))
    }
    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(format!("expected `\"` at offset {}", self.i));
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            match self.peek() {
                None => return Err("unterminated string".into()),
                Some(b'"') => {
                    self.i += 1;
                    break;
                }
                Some(b'\\') => {
                    self.i += 1;
                    match self.peek() {
                        Some(b'"') => {
                            out.push('"');
                            self.i += 1;
                        }
                        Some(b'\\') => {
                            out.push('\\');
                            self.i += 1;
                        }
                        Some(b'/') => {
                            out.push('/');
                            self.i += 1;
                        }
                        Some(b'n') => {
                            out.push('\n');
                            self.i += 1;
                        }
                        Some(b't') => {
                            out.push('\t');
                            self.i += 1;
                        }
                        Some(b'r') => {
                            out.push('\r');
                            self.i += 1;
                        }
                        Some(b'b') => {
                            out.push('\u{8}');
                            self.i += 1;
                        }
                        Some(b'f') => {
                            out.push('\u{c}');
                            self.i += 1;
                        }
                        Some(b'u') => {
                            self.i += 1;
                            let hex = self
                                .b
                                .get(self.i..self.i + 4)
                                .and_then(|s| std::str::from_utf8(s).ok())
                                .ok_or("bad \\u escape")?;
                            let cp = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                            if let Some(c) = char::from_u32(cp) {
                                out.push(c);
                            }
                            self.i += 4;
                        }
                        other => return Err(format!("bad escape {other:?}")),
                    }
                }
                Some(c) => {
                    let start = self.i;
                    self.i += utf8_len(c);
                    out.push_str(
                        std::str::from_utf8(&self.b[start..self.i]).map_err(|e| e.to_string())?,
                    );
                }
            }
        }
        Ok(out)
    }
    fn parse_number(&mut self) -> Result<Json, String> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-'))
        {
            self.i += 1;
        }
        let s = std::str::from_utf8(&self.b[start..self.i]).map_err(|e| e.to_string())?;
        s.parse::<f64>()
            .map(Json::Number)
            .map_err(|e| e.to_string())
    }
}

fn utf8_len(b: u8) -> usize {
    if b & 0x80 == 0 {
        1
    } else if b & 0xE0 == 0xC0 {
        2
    } else if b & 0xF0 == 0xE0 {
        3
    } else {
        4
    }
}

pub fn parse(s: &str) -> Result<Json, String> {
    let mut p = Parser {
        b: s.as_bytes(),
        i: 0,
    };
    p.parse_value()
}

/// Workspace member crates whose manifest lives under a bare-metal path
/// (`crates/fjell-kernel`, `crates/services/*`, `crates/drivers/*`).
/// Every one of these is `#![no_std]`/`#![no_main]` with its own
/// `panic_impl` — confirmed live (RFC-0.29-001 R1): `cargo test --bins`
/// against any of them produces `duplicate lang item 'panic_impl'` and
/// unresolved `alloc` types, not a test failure, because the host build
/// links `std` (which already defines that lang item) while these crates
/// are written only for `--target riscv64gc-unknown-none-elf`.
///
/// Derived from `cargo metadata`, not a name list: a new service or driver
/// crate is excluded automatically by where it lives on disk, the same
/// way a new profile file is picked up by
/// `qemu_run::discover_negative_categories` rather than needing to be
/// added to one more hand-maintained list.
pub fn bare_metal_crate_names() -> Result<Vec<String>, String> {
    bare_metal_crate_names_from(Path::new("."))
}

/// The single `cargo test` invocation for every crate's **lib** tests
/// (RFC-0.33-004 D1, E-049) — shared by `test_all`'s tier 1, by
/// `cargo xtask host-lib-tests` (CI's `ci-test-lib` job), by `release-rehearsal`'s
/// Gate 1 and by the trust report, so they cannot name different sets.
///
/// **The set is the workspace's**, not a list: a crate that gains a lib target is
/// tested the day it is added, with no CI edit. (The hand-written `-p` lists this
/// replaced had left fourteen crates' tests running nowhere in CI, two of them
/// added by the line before this one.) `fjell-proptest` is excluded because it
/// runs in its own tier and job (`--release`, its tests live in `tests/`).
///
/// **The feature is passed explicitly**, as `host_bin_test_argv` does. Left to
/// feature unification it is enabled only because `fjell-secure-transportd` asks for
/// it, and `cargo test -p fjell-sxt-crypto --lib` alone fails its own
/// `compile_error!` guard. Measured: of the 54 lib crates, that is the only one that
/// fails when run alone.
pub fn host_lib_test_argv() -> Vec<String> {
    [
        "cargo",
        "test",
        "--workspace",
        "--lib",
        "--exclude",
        // The one package the `ci-test-jobs` subcheck allows a `-p` for is this
        // one (RFC-0.33-004 D11): one definition, read by both.
        fjell_consistency_check::UNDERIVED_TEST_PACKAGE,
        "--features",
        "fjell-sxt-crypto/crypto-profile-development",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// `cargo xtask host-lib-tests` — the entry point CI's `ci-test-lib` job runs,
/// and the one command Gate 1 names; inherits stdio like `host-bin-tests`.
pub fn cmd_host_lib_tests() -> std::process::ExitCode {
    let argv = host_lib_test_argv();
    match Command::new(&argv[0]).args(&argv[1..]).status() {
        Ok(s) if s.success() => std::process::ExitCode::SUCCESS,
        _ => std::process::ExitCode::FAILURE,
    }
}

/// The workspace crates a host `cargo check` leaves out, **each with the reason** (RFC-0.57-008 F2).
///
/// A crate is here because it **cannot be checked for the host**, not because checking it is inconvenient: a bare-metal crate that *can* be (every
/// service, and the libraries they share) is checked, and stays checked when it grows, because the set is the workspace's. The reason is
/// read by [`host_check_argv`]'s caller and printed with the run, so a person who sees a crate missing from it is told why in the log.
///
/// An entry that names no workspace member fails `cargo check` itself (`package ID specification ... did not match any packages`), so a renamed
/// or removed crate cannot leave a stale exclusion behind.
pub const HOST_CHECK_EXCLUDED: &[(&str, &str)] = &[(
    "fjell-kernel",
    "RISC-V only: its `arch::riscv64` module, CSR access and `ecall` handling have no host build. `ci-cross-check` and `cargo xtask build` check it for its own target.",
)];

/// The single `cargo check` invocation for every crate the **host** can type-check (RFC-0.57-008 F2) -- shared by `test_all`'s tier `01c-host-check`
/// and by `cargo xtask host-check` (CI's `ci-check` job), so the two cannot name different crates.
///
/// **The set is the workspace's**, minus [`HOST_CHECK_EXCLUDED`] (each with its reason): not a `-p` list. The list in `ci.yml` this replaces held 22
/// crates (five libraries, four services and thirteen formats), and no local gate ran it; a probe that compiled only for RISC-V made `neg-test`
/// fail it, and no local run saw it. A crate added to the workspace is checked for the host the day it is added.
///
/// The feature is passed as [`host_lib_test_argv`] passes it: `fjell-sxt-crypto`'s own `compile_error!` guard needs it, and left to unification it is
/// enabled only by accident.
pub fn host_check_argv() -> Vec<String> {
    let mut argv: Vec<String> = [
        "cargo",
        "check",
        "--workspace",
        "--features",
        "fjell-sxt-crypto/crypto-profile-development",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for (name, _reason) in HOST_CHECK_EXCLUDED {
        argv.push("--exclude".into());
        argv.push((*name).into());
    }
    argv
}

/// `cargo xtask host-check` -- the entry point CI's `ci-check` job runs; prints each exclusion with its reason, then inherits stdio.
pub fn cmd_host_check() -> std::process::ExitCode {
    let argv = host_check_argv();
    for (name, reason) in HOST_CHECK_EXCLUDED {
        println!("host-check: leaves out {name}: {reason}");
    }
    match Command::new(&argv[0]).args(&argv[1..]).status() {
        Ok(s) if s.success() => std::process::ExitCode::SUCCESS,
        _ => std::process::ExitCode::FAILURE,
    }
}

/// The single `cargo test` invocation for "everything `--lib` cannot reach"
/// (RFC-0.29-001 R1) — shared by `test_all`'s own tier and
/// `cargo xtask host-bin-tests` (CI's `ci-host-bins` job), so the flag
/// choice and the bare-metal exclude list are computed in exactly one
/// place rather than kept in step by hand.
pub fn host_bin_test_argv() -> Result<Vec<String>, String> {
    let bare_metal = bare_metal_crate_names()?;
    let mut argv: Vec<String> = vec![
        "cargo".into(),
        "test".into(),
        "--workspace".into(),
        "--bins".into(),
        "--tests".into(),
        "--exclude".into(),
        fjell_consistency_check::UNDERIVED_TEST_PACKAGE.into(),
        // See `test_all`'s own comment at its tier-1b call site for why
        // this is here: excluding the bare-metal crates above removes
        // fjell-secure-transportd, which was the dependency edge quietly
        // turning this feature on for the whole build via feature
        // unification. Without it, fjell-sxt-crypto's own `compile_error!`
        // guard (RFC-v0.7.3-002) fires for real.
        "--features".into(),
        "fjell-sxt-crypto/crypto-profile-development".into(),
    ];
    for name in bare_metal {
        argv.push("--exclude".into());
        argv.push(name);
    }
    Ok(argv)
}

/// `cargo xtask host-bin-tests` — the standalone entry point CI's
/// `ci-host-bins` job runs, so it and `test_all`'s tier 1b execute the
/// literal same command rather than two invocations kept in step by hand.
/// Unlike `test_all`'s tiers, this inherits stdio directly (no capture, no
/// log-bundle write) — CI's own step output is the log.
pub fn cmd_host_bin_tests() -> std::process::ExitCode {
    let argv = match host_bin_test_argv() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("[xtask] host-bin-tests: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let status = Command::new(&argv[0]).args(&argv[1..]).status();
    match status {
        Ok(s) if s.success() => std::process::ExitCode::SUCCESS,
        _ => std::process::ExitCode::FAILURE,
    }
}

use std::path::Path;

/// `root` is `.` for the real invocation; tests pass an absolute path
/// computed from `CARGO_MANIFEST_DIR` instead, since `cargo test` runs
/// test binaries with the crate's own directory as the working directory,
/// not the workspace's (`cargo metadata` itself does not care — it always
/// resolves relative to `--manifest-path`/cwd, so this is passed through
/// as `--manifest-path <root>/Cargo.toml`, not a cwd change).
pub fn bare_metal_crate_names_from(root: &Path) -> Result<Vec<String>, String> {
    let manifest = root.join("Cargo.toml");
    let out = Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(&manifest)
        .output()
        .map_err(|e| format!("cannot run cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let root_json = parse(&text)?;
    let packages = root_json
        .get("packages")
        .and_then(Json::as_array)
        .ok_or("cargo metadata: no `packages` array")?;

    let mut names = Vec::new();
    for pkg in packages {
        let (Some(name), Some(manifest_path)) = (
            pkg.get("name").and_then(Json::as_str),
            pkg.get("manifest_path").and_then(Json::as_str),
        ) else {
            continue;
        };
        let mp = manifest_path.replace('\\', "/");
        if mp.contains("/crates/services/")
            || mp.contains("/crates/drivers/")
            || mp.ends_with("/crates/fjell-kernel/Cargo.toml")
        {
            names.push(name.to_string());
        }
    }
    names.sort();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flat_object() {
        let v = parse(r#"{"a":1,"b":"two","c":true,"d":null}"#).unwrap();
        assert_eq!(v.get("a").unwrap().as_str(), None);
        assert_eq!(v.get("b").unwrap().as_str(), Some("two"));
    }

    #[test]
    fn parses_nested_array_of_objects() {
        let v = parse(r#"{"packages":[{"name":"a"},{"name":"b"}]}"#).unwrap();
        let pkgs = v.get("packages").unwrap().as_array().unwrap();
        assert_eq!(pkgs.len(), 2);
        assert_eq!(pkgs[0].get("name").unwrap().as_str(), Some("a"));
        assert_eq!(pkgs[1].get("name").unwrap().as_str(), Some("b"));
    }

    #[test]
    fn parses_escaped_string() {
        let v = parse(r#"{"path":"C:\\Users\\x"}"#).unwrap();
        assert_eq!(v.get("path").unwrap().as_str(), Some("C:\\Users\\x"));
    }

    fn test_workspace_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn bare_metal_crate_names_excludes_host_tools_includes_kernel_and_services() {
        let names = bare_metal_crate_names_from(&test_workspace_root())
            .expect("cargo metadata should succeed against the real workspace");
        assert!(names.contains(&"fjell-kernel".to_string()));
        assert!(names.contains(&"fjell-init".to_string()));
        assert!(names.contains(&"fjell-driver-uart".to_string()));
        assert!(!names.contains(&"fjell-tools".to_string()));
        assert!(!names.contains(&"fjell-consistency-check".to_string()));
        assert!(!names.contains(&"fjell-unsafe-audit".to_string()));
    }

    // ── RFC-0.33-004 D1 (E-049): one definition of "every crate's lib tests" ──

    #[test]
    fn the_lib_argv_is_the_workspace_and_names_no_package() {
        let argv = host_lib_test_argv();
        assert!(argv.contains(&"--workspace".to_string()));
        assert!(argv.contains(&"--lib".to_string()));
        assert!(
            !argv.iter().any(|a| a == "-p" || a == "--package"),
            "a hand-picked package is what left fourteen crates untested: {argv:?}"
        );
        // The only crate the workspace run leaves out is the one with its own tier.
        let excluded: Vec<&String> = argv
            .iter()
            .zip(argv.iter().skip(1))
            .filter(|(a, _)| *a == "--exclude")
            .map(|(_, b)| b)
            .collect();
        assert_eq!(excluded, [fjell_consistency_check::UNDERIVED_TEST_PACKAGE]);
    }

    /// Not optional (the RFC's Risks): the feature `fjell-sxt-crypto`'s guard needs
    /// is passed, not inherited from a neighbour.
    #[test]
    fn the_lib_argv_passes_the_crypto_feature_explicitly() {
        let argv = host_lib_test_argv();
        let i = argv
            .iter()
            .position(|a| a == "--features")
            .expect("--features");
        assert_eq!(argv[i + 1], "fjell-sxt-crypto/crypto-profile-development");
    }

    /// One definition: `test-all`'s tier 1 calls the function rather than spelling the
    /// command, and **`release-rehearsal`'s Gate 1 calls it too**. The page for 1.0.0
    /// used to name the subcommand in a step of its own. It names no test command now
    /// (RFC-0.57-002 Amendment 10: 1.0.0 goes through the exit criteria like every
    /// version), and this test keeps it from spelling one again.
    ///
    /// The rehearsal was added to this test at the 0.45.0 cut, because it was the one
    /// consumer this test did not read and it was the one that had drifted: it held a
    /// second hardcoded `cargo test --workspace --lib` that omitted
    /// `--features fjell-sxt-crypto/crypto-profile-development`. The copies agreed only
    /// while some crate enabled that feature incidentally by depending on
    /// `fjell-sxt-crypto`; `e3fa023` removed that dependency as unused, and Gate 1
    /// then failed to **compile** while every other runner stayed green. Checking the
    /// checklist *document* was not enough -- the gate is code.
    #[test]
    fn test_all_and_the_release_checklist_use_the_shared_definition() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let test_all =
            std::fs::read_to_string(root.join("crates/fjell-tools/src/test_all.rs")).unwrap();
        assert!(test_all.contains("host_lib_test_argv()"));
        assert!(
            !test_all.contains("\"--lib\","),
            "test-all spells its own lib command again"
        );
        let checklist =
            std::fs::read_to_string(root.join("docs/src/releasing/release-checklist.md")).unwrap();
        assert!(
            !checklist.contains("cargo test"),
            "the page for 1.0.0 spells a test command of its own again: the exit criteria own them"
        );
        let rehearsal =
            std::fs::read_to_string(root.join("crates/fjell-tools/src/release_rehearsal.rs"))
                .unwrap();
        assert!(
            rehearsal.contains("host_lib_test_argv()"),
            "release-rehearsal's Gate 1 must call the shared definition, not copy it"
        );
        assert!(
            !rehearsal.contains("\"--lib\","),
            "release-rehearsal spells its own lib command again -- the 0.45.0 drift"
        );
    }

    // ── RFC-0.57-008 F2: one definition of "every crate the host can type-check" ──

    #[test]
    fn the_check_argv_is_the_workspace_and_names_no_package() {
        let argv = host_check_argv();
        assert_eq!(&argv[..3], ["cargo", "check", "--workspace"]);
        assert!(
            !argv.iter().any(|a| a == "-p" || a == "--package"),
            "a hand-picked package is what let a crate fail CI that no local run covered: {argv:?}"
        );
        let excluded: Vec<&str> = argv
            .windows(2)
            .filter(|w| w[0] == "--exclude")
            .map(|w| w[1].as_str())
            .collect();
        let declared: Vec<&str> = HOST_CHECK_EXCLUDED.iter().map(|(n, _)| *n).collect();
        assert_eq!(
            excluded, declared,
            "every exclusion is declared with a reason, and only those"
        );
        assert!(
            argv.windows(2)
                .any(|w| w[0] == "--features"
                    && w[1] == "fjell-sxt-crypto/crypto-profile-development"),
            "the crypto feature is passed, not inherited"
        );
    }

    /// An exclusion without a reason is a crate nobody can be told is missing; an exclusion of a crate that no longer exists is stale.
    #[test]
    fn every_exclusion_has_a_reason_and_names_a_crate_the_workspace_has() {
        let members = bare_metal_crate_names().unwrap();
        for (name, reason) in HOST_CHECK_EXCLUDED {
            assert!(
                reason.len() > 40,
                "{name}: the reason is a sentence, not a word"
            );
            assert!(
                members.iter().any(|m| m == name),
                "{name} is excluded from the host check and is not a bare-metal workspace member (renamed? removed? then its exclusion goes too)"
            );
        }
    }

    /// E-189: `default-members` is what a plain `cargo check` or `cargo build` builds, for the host. A bare-metal crate cannot be, and
    /// `fjell-sxt-crypto` refuses to compile without a feature that a plain build does not pass. No gate runs the plain command.
    #[test]
    fn a_plain_cargo_build_builds_for_the_host() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let toml = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
        let list = toml
            .split_once("\ndefault-members = [")
            .and_then(|(_, rest)| rest.split_once("\n]"))
            .expect("the default-members list")
            .0;
        let names: Vec<&str> = list
            .lines()
            .filter_map(|l| l.trim().strip_prefix('"')?.split('"').next())
            .filter_map(|path| path.rsplit('/').next())
            .collect();
        assert!(names.contains(&"fjell-cap"), "read nothing: {names:?}");
        let bare = bare_metal_crate_names_from(&root).unwrap();
        for n in names {
            assert!(
                n != "fjell-sxt-crypto" && !bare.iter().any(|b| b == n),
                "{n} is in default-members, and a plain `cargo build` cannot build it for the host"
            );
        }
    }

    /// Two consumers, one definition: `test-all`'s tier calls the function rather than spelling the command, and CI's `ci-check` job runs the
    /// subcommand that calls it -- with no `-p` of its own, which is what it had.
    #[test]
    fn test_all_and_ci_check_use_the_shared_check_definition() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let test_all =
            std::fs::read_to_string(root.join("crates/fjell-tools/src/test_all.rs")).unwrap();
        assert!(test_all.contains("host_check_argv()"));
        assert!(
            !test_all.contains("\"check\","),
            "test-all spells its own check command"
        );
        let ci = std::fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        let job = ci
            .split("\n  ci-check:")
            .nth(1)
            .and_then(|rest| rest.split("\n  ci-cross-check:").next())
            .expect("the ci-check job");
        assert!(
            job.contains("cargo xtask host-check"),
            "ci-check no longer runs the shared definition"
        );
        assert!(
            !job.contains("-p fjell"),
            "ci-check names packages again: {job}"
        );
    }

    /// D11: the package `ci-test-jobs` lets a CI `cargo test` name with `-p` is the
    /// package **both** derived argvs exclude — one constant, and this test fails if
    /// either drifts from it.
    #[test]
    fn both_derived_runs_exclude_exactly_the_package_the_gate_allows() {
        let allowed = fjell_consistency_check::UNDERIVED_TEST_PACKAGE;
        let lib = host_lib_test_argv();
        assert!(
            lib.windows(2)
                .any(|w| w[0] == "--exclude" && w[1] == allowed)
        );
        let bins = host_bin_test_argv().unwrap();
        assert!(
            bins.windows(2)
                .any(|w| w[0] == "--exclude" && w[1] == allowed)
        );
        // and test-all's tier 2 runs exactly that package
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let test_all =
            std::fs::read_to_string(root.join("crates/fjell-tools/src/test_all.rs")).unwrap();
        assert!(
            test_all.contains(&format!("\"-p\", \"{allowed}\", \"--release\"")),
            "tier 2 no longer runs the package the derived runs exclude"
        );
    }
}
