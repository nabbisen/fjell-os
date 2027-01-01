//! Profile-driven QEMU runner.
//!
//! A *profile* is a small declarative description of one QEMU run:
//! kernel, disk image, timeout, expected markers, run id.  Both the
//! smoke runner (`qemu-test`) and the negative runner (`qemu-negative`)
//! are thin wrappers around `run_profile`.
//!
//! Profiles live under `tests/qemu/profiles/<name>.toml`, read by a
//! minimal hand-parsed TOML reader (`load_profile`), not by the `toml`
//! crate.  It supports the subset the profiles use: the keys that
//! `load_profile` names, as strings, numbers and arrays of strings.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::qemu::{KERNEL_ELF, build_all};
use crate::qemu_shutdown;

/// One QEMU run.  Loaded from a profile file or built inline by the
/// smoke runner.
#[derive(Debug)]
pub struct Profile {
    pub name: String,
    /// Path to the kernel ELF, relative to the workspace root.
    pub kernel: PathBuf,
    /// Path to the disk image to attach. **Deleted and recreated zero-filled (16 MiB) on every
    /// run**, not created-if-missing: nothing a previous run left survives. If [`Profile::staged_disk`] names a case, the runner then
    /// writes that case's sectors into the image before QEMU starts; otherwise the machine powers on with a blank disk.
    pub disk: PathBuf,
    /// RFC-0.54-001 D9: the disk state to power on with, by the name of a case in [`crate::staged_disk`] -- never a path to an image.
    /// The runner proves what it wrote before it starts QEMU (R14). It adds nothing to the command line. `None` for every other
    /// profile.
    pub staged_disk: Option<String>,
    /// Hard timeout in seconds for the `timeout(1)` wrapper.
    pub timeout_secs: u32,
    /// Markers that must appear in the captured serial log for the run
    /// to count as a pass. **A profile that expects nothing at all is refused** (RFC-0.57-012 Part 2, CHECK-009): the RFC 025
    /// "placeholder" exemption ended with the negative tests it waited for, and a run that checks nothing must not say PASS.
    pub expected_markers: Vec<String>,
    /// Optional extra QEMU args beyond the defaults.
    pub extra_args: Vec<String>,
    /// QEMU args placed **before** the blk device (`-drive` / `-device virtio-blk-device`), where `extra_args` cannot reach
    /// (RFC-0.50-003 D5, the architect's ruling on the stage-1 review). QEMU `virt` assigns virtio-mmio transports in reverse
    /// creation order, so **a device created before blk takes a higher slot and blk lands lower**; `extra_args` is appended after
    /// blk, so no profile could ever put a device first. Empty for every profile that does not set it -- an additive field, so
    /// every existing command line is byte-identical (a test checks that against the committed `qemu-command.txt` of each one).
    pub pre_blk_args: Vec<String>,
    /// RFC-0.25-001 (Demonstration 6): once this marker appears in the
    /// captured output, write `.1`'s bytes to QEMU's stdin — `-nographic`
    /// wires the guest's UART0 RX to the host process's stdin by default,
    /// so this simulates a character typed at the console. `None` for every
    /// other profile: they keep the plain `Command::output()` path
    /// unchanged (no piped stdin, no reader threads).
    pub inject_after_marker: Option<(String, Vec<u8>)>,
    /// RFC-0.29-001 D5: `true` unless the profile's own `.toml` says
    /// otherwise. A category can be swept into derived scope (D1) while
    /// still being explicitly excluded from what a release blocks on —
    /// such a category runs and fails honestly rather than being silently
    /// skipped. No profile in the tree opts out today (`upgrade` stopped at
    /// RFC-0.35-001, `store` at RFC-0.54-001, each when it got a scenario
    /// that could fail). The loader requires `not_gated_reason` whenever
    /// this is `false` — there is no way to opt out without also saying
    /// why, in the one file a reader checking this category will already
    /// have open.
    pub release_gated: bool,
    /// Required, non-empty, whenever `release_gated` is `false`.
    pub not_gated_reason: Option<String>,
    /// RFC-0.33-001 D5/R6: the way this run must *end*, as QEMU reports it —
    /// `"guest-reset"` for a machine that reset itself, `"guest-shutdown"` for
    /// one that powered off. `None` for every other profile, which keep the
    /// runner's existing behaviour exactly (no QMP socket, no `-no-reboot`).
    ///
    /// When set, the run adds `-no-reboot` and a QMP socket and **fails
    /// unless QEMU reports `SHUTDOWN{guest:true, reason:<this>}` and exited by
    /// itself** rather than being killed by the timeout wrapper. Without this
    /// a reset is a boot loop that ends as exit 124 — identical to a hang —
    /// and even with `-no-reboot` a reset and a power-off both exit 0. The
    /// machine's own account is the evidence, not a marker (see
    /// `qemu_shutdown`'s module doc for the measurements).
    pub expect_shutdown: Option<String>,
    /// RFC-0.33-001 D21: how many times the machine must **boot to
    /// `boot_banner`** in one run — `2` for a machine that resets itself once
    /// and must come back. The run is made **without `-no-reboot`** (which
    /// `expect_shutdown` adds, and which is why no tier ever booted a second
    /// time: QEMU exits at the reset, so the boot after it is never observed),
    /// the trigger is injected **once**, and the count of banners in the serial
    /// log is judged **exactly**: fewer is a machine that did not come back,
    /// more is a reset that repeats. Requires `boot_banner`; excludes
    /// `expect_shutdown`.
    pub expect_boots: Option<u32>,
    /// A line printed **late in every boot** — late enough that a boot which
    /// hangs early (the first `satp` failure died six lines in) never prints it.
    pub boot_banner: Option<String>,
    /// RFC-0.33-001 D23: lines that must each appear **exactly once per boot**,
    /// i.e. exactly `expect_boots` times in the run. `expected_markers` match
    /// anywhere in the log, so a claim like "the reset boot reaches readiness
    /// again" is satisfied by the first boot alone; a marker here is counted, so
    /// a second boot that prints the banner and then dies fails. **At least one
    /// should be a service-level line** (e.g. `driver-uart: ready`), not only the
    /// kernel's own: that a service came back means the machine reached the
    /// readiness the first boot did. Requires `expect_boots`.
    pub per_boot_markers: Vec<String>,
    /// RFC-0.34-002 D5 / E-063: lines that must appear **exactly once** in the run.
    /// `expected_markers` match anywhere, so a marker printed by two writers
    /// (`M6: storaged ready` was, by `storaged` and by `init`) passes as happily as
    /// one printed once — the ambiguity is invisible until someone asserts the line
    /// and trips on it. A marker here is counted, so a second writer is a failure.
    pub once_markers: Vec<String>,
    /// RFC-0.34-002 D9: the run's whole serial log must contain no control byte other
    /// than `\n`, `\r`, `\t` — the check R7 asks for, now that E-062's actual source
    /// (three debug probe writes) is gone. Not the default: most profiles' QEMU
    /// banners and the harness's own timeout/shutdown text are not being asserted
    /// here, only opted-in tiers that want the console-cleanliness claim checked.
    pub clean_console: bool,
    /// RFC-0.38-001 R6: line prefixes. For **each**, the run must print that
    /// prefix followed by the 64 hex digits of the service-image set digest **as
    /// the host recomputes it** from `crates/fjell-kernel/prebuilt/*.bin` when
    /// the run is judged (`image_set::image_set_digest`: external `sha2`, the
    /// documented layout assembled by hand, file names mapped to `ImageId`s
    /// without the kernel's own table). The value is *derived at judging time*,
    /// never written in the profile, so it cannot be a stale literal; and it is
    /// compared for **equality** — a digest that is merely present, non-zero or
    /// well-formed passes nothing. Several prefixes make the agreement
    /// three-way (the kernel's line, `measuredd`'s recorded line, and the host),
    /// which also says *where* a disagreement is. Empty for every other profile.
    pub expect_image_set_digest: Vec<String>,
    /// RFC-0.39-002 R5: the same discipline for the **measurement chain head**.
    /// For each prefix the run must print that prefix followed by the 64 hex
    /// digits of the chain head after the one event a boot appends, as the
    /// host derives it (`chain_head::boot_chain_head`: external `sha2`, the
    /// preimage assembled by hand, the events written out in the module, the
    /// image-set digest recomputed from the prebuilt images). Equality, not
    /// "non-zero": a tier asserting only that the flag is `true` and the head
    /// is non-zero would pass against a placeholder chain reported as a
    /// measured one. Empty for every other profile.
    pub expect_chain_head: Vec<String>,
    /// RFC-0.41-001: `"<source prefix> => <template with {}> [=> <bound prefix>]"`.
    /// For **every** line carrying the source prefix, the number after it must be
    /// echoed by a line containing the template with `{}` replaced -- and, with a
    /// bound, **before** the first bound line that follows. This is how a tier asserts
    /// that something a test *did* reached the audit trail, and reached it *in time*
    /// (a record `auditd` slept through is late, not absent). See
    /// `audit_trail::judge_echoes`. Empty for every other profile.
    pub expect_echoed: Vec<String>,
    /// RFC-0.41-001: `"<begin prefix> => <end prefix> => noise<=N"`, the lines a test prints around a burst
    /// of probe records (the end line carries `count=<B> base=<N>`). The trail must **account** for the burst:
    /// records printed plus the records the gap notices declare lost equals `B` (plus up to `N` unrelated
    /// ones), and at least one was lost. See `audit_trail::judge_accounted`. Empty elsewhere.
    pub expect_accounted: Vec<String>,
    /// RFC-0.41-001 R11: `"<begin prefix> => <end prefix> => <required text>"`. At least
    /// one line containing the required text must fall between the first begin line and
    /// the first end line after it. Used to require that a sweep reached the path it
    /// exists to test -- it asserts that the test still tests, not a kernel property.
    /// See `audit_trail::judge_observed`. Empty elsewhere.
    pub expect_observed: Vec<String>,
    /// RFC-0.57-012 D5: `"<begin prefix> => <end prefix> => <present text> => <absent text>"`. Between the first begin line and the first
    /// end line after it, at least one line contains the present text and **none contains the absent text**: how a tier asks for
    /// *nothing*, next to a presence that shows the window saw the trail. See `audit_trail::judge_between`. Empty elsewhere.
    pub expect_between: Vec<String>,
    /// RFC-0.41-006 R1: `"<line substring> => <number|null>"`. Every record line
    /// containing the substring must carry a `"task"` that is a number (or `null`) and
    /// a `"tick"`. See `audit_trail::judge_scoped`. Empty elsewhere.
    pub expect_scoped: Vec<String>,
    /// 0.44 small item E: `"<prefix A> => <prefix B>"`. Two services print the same 32-byte
    /// digest, one as the producer and one as the consumer that fetched it (`attestd`'s
    /// `record digest` and `diagnosticsd`'s `last_attestation`). Each prefix is followed by 64
    /// hex digits; **every B line must equal the most recent A line before it**. It fails when
    /// the values differ, when either line is **absent** (a comparison that passes on a
    /// missing line is worse than none), when a line is malformed, when B precedes any A, and
    /// when the value is all zeros (two zeros "agree", and a zero is what a failed query used
    /// to look like -- E-076). Console lines only: nothing is recomputed on the host. See
    /// [`judge_equal_digests`]. Empty for every other profile.
    pub expect_equal: Vec<String>,
    /// RFC-0.45-001 D3: `"<text>"`. **No console line may contain `<text>`.** A scenario-specific
    /// negation: the `net-absent` profile attaches no NIC, and the driver must then print no
    /// `driver-virtio-net: found` line -- a gate that passes only when a device *is* present would
    /// leave E-118's hole where it was. **Not** a profile-level `forbidden_markers`: E-111 refused
    /// that because it would duplicate the global hard-coded list (`FORBIDDEN_EVERYWHERE`) with prose
    /// free to drift from it. This has no hard-coded twin. The loader rejects a profile whose
    /// `expect_absent` text is contained in one of its own required markers (it could never pass)
    /// and a profile that has `expect_absent` but no required marker at all (a run that never
    /// booted would pass it). See [`judge_absent`]. Empty for every other profile.
    pub expect_absent: Vec<String>,
    /// RFC-0.51-001 N1: `"<line contains> => <number follows this>"`. **Every line containing the first text must carry the same
    /// integer after the second**, and there must be **at least two** such lines (a single line is not a comparison, and a profile
    /// whose run never produced them fails rather than passes over nothing). The restart loop's exhaustion evidence: the allocator's
    /// free-frame count is **equal at cycle 1 and cycle N** -- a leak per cycle moves it, and no tag, count or retained figure the
    /// kernel prints about itself could say so. See [`judge_steady`]. Empty for every other profile.
    pub expect_steady: Vec<String>,
    /// RFC-0.57-007 Amendment 2 criterion 12: **markers that must appear in this order**. Each is looked for on a line **after** the line where the previous
    /// one was found, so a tier can say *the display was not Ok, then `bootctl` decided, then the display was Ok* and not only that all three were printed
    /// somewhere. Presence alone passed a display that said *Ok* at line 228 of a log whose check passed at line 353. See [`judge_order`]. Empty for every
    /// other profile.
    pub expect_order: Vec<String>,
    /// RFC-0.57-007 Amendment 2 criterion 13: `"<line ends with> => <the last such line contains>"`. **The last line that ends with the first text must contain
    /// the second.** A state that is published more than once is judged by its last word: the display's last *Boot status* is the one a person is left with.
    /// See [`judge_last`]. Empty for every other profile.
    pub expect_last: Vec<String>,
}

impl Profile {
    /// True when the profile asks for **nothing**: a run of it could not fail on what the node printed. Every field that asks for something is in the
    /// list below, and a field added to [`Profile`] that asks for something has to be added here (`a_profile_that_asks_for_each_thing_is_not_empty`).
    pub fn expects_nothing(&self) -> bool {
        self.expected_markers.is_empty()
            && self.once_markers.is_empty()
            && self.expect_shutdown.is_none()
            && self.expect_boots.is_none()
            && self.expect_image_set_digest.is_empty()
            && self.expect_chain_head.is_empty()
            && self.expect_echoed.is_empty()
            && self.expect_accounted.is_empty()
            && self.expect_observed.is_empty()
            && self.expect_between.is_empty()
            && self.expect_scoped.is_empty()
            && self.expect_equal.is_empty()
            && self.expect_absent.is_empty()
            && self.expect_steady.is_empty()
            && self.expect_order.is_empty()
            && self.expect_last.is_empty()
    }

    /// Build the default smoke profile for one milestone (`m7` or `m8`: `smoke::MILESTONES`).
    pub fn smoke(milestone: &str, marker: &str) -> Self {
        // Whether a smoke milestone is release-gated is a fact about `test-all`, not a default: `SMOKE_PROFILES` is the list it
        // runs, and `qemu-test` accepts more names than that (`m7`). A synthesised profile that said `true` for every name would
        // make `ArtifactDir` (which now keys its writes on this field, E-135) leave three untracked files behind for every
        // ungated milestone -- E-040 again, one level up.
        let gated = crate::test_all::SMOKE_PROFILES.contains(&milestone);
        Self {
            name: format!("smoke-{milestone}"),
            kernel: PathBuf::from(KERNEL_ELF),
            disk: PathBuf::from("fjell-disk.img"),
            staged_disk: None,
            timeout_secs: 60,
            expected_markers: vec![marker.to_string()],
            extra_args: vec![],
            pre_blk_args: vec![],
            inject_after_marker: None,
            release_gated: gated,
            not_gated_reason: if gated {
                None
            } else {
                Some(
                    "not run by `test-all` (`test_all::SMOKE_PROFILES`): an ad-hoc `qemu-test` run, which records nothing"
                        .to_string(),
                )
            },
            expect_shutdown: None,
            expect_boots: None,
            boot_banner: None,
            per_boot_markers: vec![],
            once_markers: vec![],
            clean_console: false,
            expect_image_set_digest: vec![],
            expect_chain_head: vec![],
            expect_echoed: vec![],
            expect_accounted: vec![],
            expect_observed: vec![],
            expect_between: vec![],
            expect_scoped: vec![],
            expect_equal: vec![],
            expect_absent: vec![],
            expect_steady: vec![],
            expect_order: smoke_order(milestone, marker),
            expect_last: vec![],
        }
    }
}

/// `fjell_init::attestation::CONSOLE_CHECKED`: `init`'s line when `attestd` answered that the record checks out. Written here because `fjell-init` is a
/// dev-dependency of this tool; `smoke.rs` has a test that holds the two equal.
const SMOKE_M8_ATTESTATION_CHECKED: &str = "M8: attestation record checked with a public development key: it was not damaged since it was made; this does not show who made it";

/// What the smoke profile requires **before** a milestone's marker (RFC-0.57-002 Amendment 8, criterion 27). `TEST:M8:PASS` is `init`'s, printed after M8's
/// evidence: the measurement chain read back from `measuredd`, then the attestation record checked by `attestd`. A profile that waited for the marker
/// alone would pass on a marker printed anywhere -- it was printed when `upgraded` exited, before `measuredd` was started -- so for `m8` the three are
/// required **in that order** (`expect_order`: each on a line after the one before). `m7` is how far the boot got, and has nothing before it.
fn smoke_order(milestone: &str, marker: &str) -> Vec<String> {
    if milestone == "m8" {
        vec![
            "M8: measurement chain ready".to_string(),
            SMOKE_M8_ATTESTATION_CHECKED.to_string(),
            marker.to_string(),
        ]
    } else {
        vec![]
    }
}

/// For each `prefix`, the run output must contain a line with `prefix` followed
/// by exactly the 64 hex digits `want` (equal, and not merely a prefix of a
/// longer run of hex). Prints a `✓` or a MISMATCH naming what was seen, appends
/// the evidence to `record`, and returns whether **every** prefix matched.
/// Shared by the image-set digest (RFC-0.38-001 R6) and the chain head
/// (RFC-0.39-002 R5), so the two cannot drift into judging differently.
fn judge_hex_prefixes(
    text: &str,
    prefixes: &[String],
    want: &str,
    label: &str,
    over: &str,
    detail: &str,
    record: &mut String,
) -> bool {
    let mut all = true;
    for prefix in prefixes {
        let wanted_line = format!("{prefix}{want}");
        let seen: Vec<&str> = text
            .lines()
            .filter(|l| l.contains(prefix.as_str()))
            .collect();
        let found = seen.iter().any(|l| {
            l.find(&wanted_line).is_some_and(|at| {
                !l[at + wanted_line.len()..].starts_with(|c: char| c.is_ascii_hexdigit())
            })
        });
        record.push_str(&format!(
            "prefix = {prefix}\nlines_with_prefix = {}\nequal = {found}\n",
            seen.join(" | ")
        ));
        if found {
            println!("[xtask] `{prefix}…` equals the host recomputation ({detail}) ✓");
        } else {
            eprintln!(
                "[xtask] {label} MISMATCH at `{prefix}…` — the host recomputes sha256:{want} \
                 {over}; the run printed: {}",
                if seen.is_empty() {
                    format!("no line containing `{prefix}`")
                } else {
                    seen.join(" | ")
                }
            );
            all = false;
        }
    }
    all
}

/// RFC-0.45-001 D3: the `expect_absent` judge. **No line of `text` may contain `needle`.**
///
/// `Err` names the **first offending line and its number** -- the line is the evidence. An empty
/// needle is refused (it is contained in every line, so it would "fail" for no reason, and a
/// typo that left one blank would pass the loader). The judge says nothing about whether the run
/// *happened*; that is the loader's rule (a profile with `expect_absent` must also require a
/// marker), and the profile's own required markers.
pub fn judge_absent(text: &str, needle: &str) -> Result<String, String> {
    if needle.trim().is_empty() {
        return Err("bad expect_absent: the text must be non-empty".to_string());
    }
    for (i, line) in text.lines().enumerate() {
        if line.contains(needle) {
            return Err(format!(
                "`{needle}` must not occur, but line {} reads `{}`",
                i + 1,
                line.trim()
            ));
        }
    }
    Ok(format!(
        "no line of {} contains `{needle}`",
        text.lines().count()
    ))
}

/// RFC-0.57-007 criterion 1 (E-180): **statements no serial log of any tier may carry**, because each was written in a source file and printed on every boot
/// as though it had happened. Judged on every profile run, with `judge_absent`, and recorded in `forbidden-everywhere.txt` beside the log.
///
/// The list is what the node used to say: console lines of `init` and `upgraded`, and the title or summary of each state, event and intent `init` published
/// on the strength of a literal. A profile may not *require* one of them (a unit test below holds that), so a tier can never again hold a false statement in place,
/// which is what `semantic.toml` did with *Verified boot status*.
pub const FORBIDDEN_EVERYWHERE: &[&str] = &[
    // console lines
    "M6: inactive slot staged",
    "M6: candidate slot set",
    "M7: inactive slot staged",
    "M7: slot marked verified",
    "M7: candidate slot set",
    "M7: release manifest verified",
    "M7: rootfs manifest verified",
    "M7: policy bundle verified",
    "M7: immutable rootfs ready",
    "M7: pre-upgrade snapshot created",
    "M7: post-confirmation snapshot created",
    "M7: boot evidence loaded",
    "M7: invalid signature rejected",
    "M8: verification freshness ok",
    "M8: expired bundle rejected as expected",
    "M8: stale bundle rejected as expected",
    "M8: recovery target available",
    "M8: unconfirmed rollback rejected as expected",
    "M8: rollback selected",
    "M8: verification freshness failed",
    "M8: candidate bundle rejected as stale",
    "M8: recovery target entered",
    "M8: last confirmed slot A preserved",
    // RFC-0.57-007 A2: the three verification events `init` appended with a literal, and the line that said so.
    "M8: verification results appended",
    "M8: verification-result placeholder append FAILED",
    "upgraded: boot confirmation simulated",
    // RFC-0.57-007 Amendment 2 A5: self-tests about records the service had just made up, printed on every boot. The rules are host tests.
    "upgraded: release 1 confirmed",
    "upgraded: release 2 confirmed",
    "upgraded: rollback correctly rejected",
    "upgraded: anti-rollback confirmed",
    "fleetd: roster_digest verified",
    "fleetd: fleet policy verified",
    "fleetd: rollout plan advance verified",
    "fleetd: fleet action verified",
    "fleetd: remote diag format verified",
    "fleetd: policy bundle verified",
    "fleetd: all v0.8 format self-checks passed",
    // what the presentations were told
    "Verified boot status",
    "all manifests verified",
    "Immutable rootfs",
    "rootfs verified and read-only",
    "System snapshot",
    "snapshots created",
    "Slot confirmed after health",
    "confirmed after health target success",
    "Rollback preserved last confirmed slot",
    "rollback selected to last confirmed slot",
    "Bundle freshness",
    "candidate bundle rejected as stale",
    "Recovery status",
    "recovery target available",
    "Recovery action available",
    // RFC-0.57-007 Amendment 2 A3: the display says what this boot's health check decided, never that the slot "is confirmed" -- a record that is true from a new
    // block's birth. The first version of the state said it before any check had run, and kept saying it after one failed.
    "Slot A in use, confirmed",
    "Slot B in use, confirmed",
    "bootctl confirmed slot",
    // RFC-0.57-012 D8 (E-212): no line of a boot offers a development key to a node. `verifyd` printed a warning that told a person to run `cargo xtask
    // provision-dev`; the command wrote a key that the build never found, and the warning came back at every start. Neither the command nor the
    // warning exists, and no line of a boot may name either, or say that a key is waiting to be provisioned.
    "provision-dev",
    "unprovisioned dev trust anchor",
    // RFC-0.57-012 correction 1 (E-204): what `auditd` says when a wait or a drain is refused. With `wfi` a `nop` the old kernel returned to the frame of a task that was
    // blocked, and `auditd` printed the first of these 962,024 times in one tier, which then passed. None of the logs held either before these lines, and the tier `uart-rx-idle` makes sure that a tier reaches the wait.
    "auditd: audit wait error",
    "auditd: drain error",
    // RFC-0.57-012 Part 2 (MM-VM-001, MM-VM-003, MM-VM-004, T26): `svc-fault` prints this only if the kernel let it read, write or run a page that
    // it must not reach. Each attempt ends in a fault of its own task; a line that says one did not is a kernel that protects nothing.
    "svc-fault: reach: WENT THROUGH",
];

/// Judge a whole log against [`FORBIDDEN_EVERYWHERE`]: the first line that carries any of them is the error.
pub fn judge_forbidden_everywhere(text: &str) -> Result<String, String> {
    for needle in FORBIDDEN_EVERYWHERE {
        judge_absent(text, needle)?;
    }
    Ok(format!(
        "no line of {} contains any of the {} statements E-180 lists",
        text.lines().count(),
        FORBIDDEN_EVERYWHERE.len()
    ))
}

/// Why a profile's `expect_absent` is unusable, if it is (RFC-0.45-001 D3's loader checks).
fn expect_absent_problem(absent: &[String], required: &[String]) -> Option<String> {
    if absent.is_empty() {
        return None;
    }
    if required.is_empty() {
        return Some(
            "`expect_absent` with no required marker: a run that never booted would satisfy it. \
             Require at least one marker (for an absence scenario, the line that reports the \
             absence)"
                .to_string(),
        );
    }
    for a in absent {
        if a.trim().is_empty() {
            return Some("`expect_absent` holds an empty text".to_string());
        }
        if let Some(m) = required.iter().find(|m| m.contains(a.as_str())) {
            return Some(format!(
                "`expect_absent` text `{a}` is contained in the required marker `{m}`: the \
                 profile contradicts itself and could never pass"
            ));
        }
    }
    None
}

/// 0.44 small item E: compare two digests that two services print on the console.
///
/// `spec` is `"<prefix A> => <prefix B>"`. A *digest line* for a prefix is a line containing
/// the prefix immediately followed by exactly 64 hex digits (and no further hex digit). Lines are
/// read in order, and **every B line must equal the most recent A line before it** -- the
/// consumer reports the latest thing the producer printed. It is `Err` when:
///   * the spec is not `A => B` with both prefixes non-empty and different;
///   * no line contains A, or none contains B -- **absence is a failure, never a pass**;
///   * a line containing a prefix is not followed by 64 hex digits (malformed);
///   * a B line comes before any A line;
///   * a B value differs from the A value in force;
///   * the value is all zeros (two zero digests "agree", and a zero is what a failed query
///     used to look like -- E-076).
pub fn judge_equal_digests(text: &str, spec: &str) -> Result<String, String> {
    let Some((a, b)) = spec.split_once(" => ") else {
        return Err(format!(
            "bad expect_equal `{spec}`: want `<prefix A> => <prefix B>`"
        ));
    };
    let (a, b) = (a.trim_end(), b.trim_start());
    if a.is_empty() || b.is_empty() || a == b {
        return Err(format!(
            "bad expect_equal `{spec}`: the two prefixes must be non-empty and different"
        ));
    }
    // The 64 hex digits after `prefix` on `line`, or why there are not.
    let digest_after = |line: &str, prefix: &str| -> Result<String, String> {
        let at = line
            .find(prefix)
            .expect("caller checked the prefix is present");
        let rest = &line[at + prefix.len()..];
        let hex: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        if hex.len() == 64 {
            Ok(hex.to_ascii_lowercase())
        } else {
            Err(format!(
                "the line `{}` carries {} hex digits after `{prefix}`, not 64",
                line.trim(),
                hex.len()
            ))
        }
    };
    // Absence first, and named as absence: "B before any A" would be the symptom of a missing
    // producer line, not its cause.
    for (p, who) in [(a, "producer's"), (b, "consumer's")] {
        if !text.lines().any(|l| l.contains(p)) {
            return Err(format!(
                "no line contains `{p}`: the {who} digest was never printed, so nothing was compared"
            ));
        }
    }
    let mut last_a: Option<String> = None;
    let (mut a_lines, mut b_lines) = (0usize, 0usize);
    for line in text.lines() {
        if line.contains(a) {
            let d = digest_after(line, a)?;
            if d.bytes().all(|c| c == b'0') {
                return Err(format!("`{a}…` is an all-zero digest: {}", line.trim()));
            }
            a_lines += 1;
            last_a = Some(d);
        } else if line.contains(b) {
            let d = digest_after(line, b)?;
            if d.bytes().all(|c| c == b'0') {
                return Err(format!("`{b}…` is an all-zero digest: {}", line.trim()));
            }
            b_lines += 1;
            match &last_a {
                None => {
                    return Err(format!(
                        "`{b}…` is printed before any `{a}…` line, so there is nothing for it to equal"
                    ));
                }
                Some(want) if *want != d => {
                    return Err(format!(
                        "DIFFERENT digests: `{a}…` printed sha256:{want}, but `{b}…` printed sha256:{d}"
                    ));
                }
                Some(_) => {}
            }
        }
    }
    Ok(format!(
        "{b_lines} `{b}…` line(s) equal the `{a}…` digest before them ({a_lines} produced)"
    ))
}

/// The QEMU command line of a run, before the shutdown flags (`-no-reboot -qmp ...`) that `expect_shutdown` appends: the timeout, the
/// machine, the kernel, then **`pre_blk_args`**, then the blk drive and device, then `extra_args`. Pure, so a test can compare it
/// with every committed `qemu-command.txt`.
pub(crate) fn base_argv(p: &Profile, kernel_str: &str, drive_arg: &str) -> Vec<String> {
    let mut argv: Vec<String> = vec![
        format!("{}", p.timeout_secs),
        "qemu-system-riscv64".into(),
        "-machine".into(),
        "virt".into(),
        "-bios".into(),
        "none".into(),
        "-nographic".into(),
        "-kernel".into(),
        kernel_str.to_string(),
    ];
    argv.extend(p.pre_blk_args.iter().cloned());
    argv.extend([
        "-drive".into(),
        drive_arg.to_string(),
        "-device".into(),
        "virtio-blk-device,drive=hd0".into(),
    ]);
    argv.extend(p.extra_args.iter().cloned());
    argv
}

/// Where artefacts are written for one run.
pub struct ArtifactDir {
    pub path: PathBuf,
    /// Whether this run writes the profile's three summary files (`expected-markers.txt`, `qemu-command.txt`,
    /// `result-summary.txt`) -- see [`ArtifactDir::write_summary`] and [`ArtifactDir::for_run`] for the rule.
    pub writes_summaries: bool,
}

impl ArtifactDir {
    /// `tests/qemu/artifacts/<profile>/`.  Created on demand.
    ///
    /// **The rule (E-135): a profile's summary files are written when the profile is release-gated, or when they are already
    /// committed.** `release_gated` is the profile TOML's own field (`Profile::release_gated`, which the loader requires a
    /// reason for when it is `false`) -- the authority for "does `test-all` gate this".
    ///
    /// It used to be *only* "was `expected-markers.txt` already on disk", a deliberate E-040 fix against ungated milestones
    /// leaving three untracked files behind. That condition has a consequence nobody wanted: **a newly gated profile is absent,
    /// therefore not written, therefore never committed, therefore absent.** Keying on being gated lets a gated profile write
    /// its own first copy, which a human then commits -- the files exist because the mechanism wrote them, never because anyone
    /// seeded them. Keying on *already committed* as well keeps the one case the new rule alone would regress: a profile that
    /// is **not** gated but whose files are tracked keeps being refreshed in place rather than silently going stale.
    ///
    /// The file-presence sample is taken *before* creating anything, and on `expected-markers.txt` rather than on the
    /// directory: the directory is the wrong test, because this run creates it, so a second run of the same ungated milestone
    /// would find it present and start writing after all -- the leak would take two runs instead of one. (Found exactly that
    /// way, by running an ungated milestone while demonstrating the first version of the E-040 fix.)
    /// `expected-markers.txt` is stable under repetition: committed for every recorded profile, so present in any checkout; and
    /// never written for an ungated run, so absent however often it runs.
    pub fn for_run(name: &str, release_gated: bool) -> Self {
        let dir = PathBuf::from("tests/qemu/artifacts").join(name);
        let already_committed = dir.join("expected-markers.txt").is_file();
        let _ = fs::create_dir_all(&dir);
        ArtifactDir {
            path: dir,
            writes_summaries: release_gated || already_committed,
        }
    }
    pub fn join(&self, p: &str) -> PathBuf {
        self.path.join(p)
    }

    /// Write one of the three committed per-profile summary files
    /// (`expected-markers.txt`, `qemu-command.txt`, `result-summary.txt`)
    /// -- but **only for a profile that is release-gated or already has them committed**
    /// (the rule is [`ArtifactDir::for_run`]'s).
    ///
    /// Those three files are tracked for every profile `test-all` gates,
    /// and `.gitignore` says in its own words that they "must stay
    /// tracked": a re-run rewrites them in place, so `git status` stays
    /// clean. The first design silently assumed every runnable profile's
    /// directory is already tracked -- true for the gated ones, false for
    /// the ungated smoke milestones (E-040) and for any ad-hoc name.
    /// Running one of those left three untracked files behind **forever**,
    /// and the only remedy was for a human to notice and delete them.
    ///
    /// An ungated run therefore leaves `serial.log` (ignored by `*.log`)
    /// and `runs/<run-id>/` (ignored) and nothing else, so it is clean by
    /// construction rather than by anyone remembering -- and stays clean
    /// however many times that milestone is run. The run's own output is
    /// not lost: `run_dir()` holds a complete per-invocation copy.
    ///
    /// The skip is announced, never silent (see `run_profile`).
    pub fn write_summary(&self, file: &str, bytes: &[u8]) {
        if self.writes_summaries {
            let _ = fs::write(self.join(file), bytes);
        }
    }
    /// `tests/qemu/artifacts/<profile>/runs/<run-id>/` — RFC-0.27-004 R3.
    /// Unlike the flat `serial.log` above (still written, still overwritten
    /// by the next run of this profile — that stays true, unchanged), this
    /// path is unique per invocation, so a promotable copy survives the
    /// next tier running the same profile.
    pub fn run_dir(&self, run_id: &str) -> PathBuf {
        let dir = self.path.join("runs").join(run_id);
        let _ = fs::create_dir_all(&dir);
        dir
    }
}

/// `YYYYMMDD-HHMMSS`, same construction as `test_all::timestamp_str` —
/// duplicated rather than shared (small, self-contained, and the two
/// modules stay independent by this project's own convention; see
/// `standards_mapping::normalise`'s doc-comment for the same call made
/// elsewhere in this codebase).
fn run_id_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or(std::time::Duration::ZERO)
        .as_secs();
    let s = secs % 86400;
    let d = secs / 86400;
    let hh = s / 3600;
    let mm = (s % 3600) / 60;
    let ss = s % 60;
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

/// The argument that says **do not build before the boot** (RFC-0.57-002 Amendment 8, criterion 29). Without it `qemu-run` and `qemu-negative` build the
/// kernel and the services first, as `qemu-test` does: a tier that boots whatever kernel was built last is a tier about the previous images, and it
/// reported what the previous images did (a stale kernel gave `image-set digest MISMATCH` in `measurement` and `remote-diag`, 0.57). `test-all` builds once
/// and then runs many tiers, and says so with this argument -- by an argument, not by a guess about file times.
pub const NO_BUILD: &str = "--no-build";

/// Read the arguments of `qemu-run` / `qemu-negative` (what follows the command): the profile or category -- `--profile NAME` or a bare `NAME` -- and
/// whether to build first (`true` unless [`NO_BUILD`] is given).
pub fn profile_and_build(args: &[String]) -> (Option<&str>, bool) {
    let mut name = None;
    let mut build = true;
    let mut it = args.iter().map(String::as_str);
    while let Some(a) = it.next() {
        match a {
            NO_BUILD => build = false,
            "--profile" => name = it.next(),
            other if !other.starts_with("--") && name.is_none() => name = Some(other),
            _ => {}
        }
    }
    (name, build)
}

/// Entry point: `cargo xtask qemu-run --profile <name> [--no-build]`.
pub fn cmd_qemu_run(profile_name: Option<&str>, build: bool) -> ExitCode {
    let name = match profile_name {
        Some(n) => n,
        None => {
            eprintln!("Usage: cargo xtask qemu-run --profile <name> [--no-build]");
            return ExitCode::FAILURE;
        }
    };
    let profile = match load_profile(Path::new("."), name) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("[xtask] qemu-run: {e}");
            return ExitCode::FAILURE;
        }
    };
    if build {
        // Builds the services and then the kernel, and ends the process if either fails: the boot is of what the tree says now.
        let _ = build_all();
    }
    run_profile(&profile)
}

/// Console text no profile may contain, whatever else it matched (see `run_profile`).
const FORBIDDEN: &[&str] = &[
    "NEG:HARNESS:WRONG_ERROR",
    "NEG:HARNESS:UNEXPECTED_OK",
    // RFC-0.28-003: test_ipc_blocked_recv's own D3-required exhaustion
    // markers. This list is a closed, hand-maintained set (E-014's own
    // "instruments deciding by fixed-string match" family) — a new
    // NEG:HARNESS:* marker has no effect on this gate until it is added
    // here explicitly, which is why these two are, rather than a
    // rename or a generic prefix match (the latter would also catch
    // NEG:HARNESS:CSpace_LAYOUT_VALID:PASS, a real passing marker).
    "NEG:HARNESS:BLOCKED_RECV_IDENTITY_EXCHANGE_FAILED",
    "NEG:HARNESS:BLOCKED_RECV_POLL_EXHAUSTED",
    // RFC-0.42-001's review, 2026-11-10: the seven below were emitted by
    // `fjell-neg-test` and absent from this list, so the gate read a harness
    // failure and passed. `fjell-neg-test` emits eleven `NEG:HARNESS:*`
    // markers; four were listed. Found because an `audit`-profile boot printed
    // `SETUP_FAILED` and the profile still reported PASS. `REBOOT_RETURNED` is
    // the sharpest: `tests/qemu/profiles/reboot.toml:36` states it is "a
    // forbidden harness marker" and that "the run fails closed", which was not
    // true of this list. Each is a failure or a failed-setup signal, checked at
    // its emitting site; none appears in any retained serial log, so adding
    // them turns no tier red today.
    "NEG:HARNESS:SETUP_FAILED",
    "NEG:HARNESS:REBOOT_NARROW_MINT_FAILED",
    "NEG:HARNESS:REBOOT_RETURNED",
    "NEG:HARNESS:TRY_RECV_REPLY_REFUSED",
    "NEG:HARNESS:UPGRADE_ACTIVE_SLOT_CALL_FAILED",
    // `bootctl` was never told what the boot found, within the bound the probe waits for it (not the same as "no usable block", which is
    // `NEG:UPGRADE:ACTIVE_SLOT_WRITE:NOT_APPLICABLE` and is not a failure).
    "NEG:HARNESS:UPGRADE_ACTIVE_SLOT_BOOTCTL_NEVER_TOLD",
    "NEG:HARNESS:UPGRADE_ACTIVE_SLOT_UNEXPECTED_REPLY",
    // There is a block and it did not refuse a write into the active slot.
    "NEG:HARNESS:UPGRADE_ACTIVE_SLOT_WRITE_NOT_REJECTED",
    // A read of an unmapped page that did not fault. Printed since the scenario was written, and absent here until 0.57's review compared the
    // two sets; the test `every_harness_failure_neg_test_prints_is_forbidden` compares them now.
    "NEG:HARNESS:UNMAPPED_READ_DID_NOT_FAULT",
    // RFC-0.39-004: the kernel's own refusals when it will not zero, free or
    // unmap a DMA frame it cannot verify. They are printed and the frame is
    // left alone, which is safe -- and invisible to a gate unless named here.
    // In a normal run none ever appears; if one does, the v0.8.x question
    // ("was the unmap called with a wrong VA?") has an answer.
    "kernel: DMA frame",
    "kernel: DMA region",
    "kernel: free of DMA frame",
    "kernel: sys_dma_alloc for task",
    // RFC-0.51-001 D6: a task's page tables grow at runtime on two paths (`sys_mmio_map`, `sys_dma_alloc`); after each the kernel
    // walks the caller's tree and says this **only if** a table in it is not tagged to the caller -- i.e. a path was given the wrong
    // owner. Silent when right, so its absence in a boot where the path ran is the evidence, and **no task has to be destroyed**.
    " are not tagged to it (",
    "kernel panic",
    "panicked at",
];

/// The core run loop, shared by smoke / negative / explicit run.
///
/// 1. Build the kernel if missing.
/// 2. (Re)create the disk image.
/// 3. Run QEMU with `timeout(N) qemu-system-riscv64 ...`.
/// 4. Capture combined stdout + stderr to `serial.log`.
/// 5. Write `qemu-command.txt` and `expected-markers.txt`.
/// 6. Judge every expectation of the profile against the log, here in this function (not through `qemu-log-check`).
/// 7. Write `result-summary.txt` and return the verdict.
pub fn run_profile(p: &Profile) -> ExitCode {
    let art = ArtifactDir::for_run(&p.name, p.release_gated);
    println!(
        "[xtask] running profile `{}` (timeout {}s)",
        p.name, p.timeout_secs
    );
    if !art.writes_summaries {
        // Announced, not silent -- see `ArtifactDir::write_summary`.
        println!(
            "[xtask] profile `{}` is not release-gated and tests/qemu/artifacts/{}/expected-markers.txt is not \
             committed, so this profile's summary files are not written and this run leaves nothing untracked \
             behind. Full output is under runs/<run-id>/. A profile `test-all` gates writes them on its own; \
             to gate `{}`, set `release_gated = true` in its profile.",
            p.name, p.name, p.name
        );
    }

    // Build kernel only if it is missing here (`qemu-test` and `qemu-run` build before they get
    // here: `qemu-run` unless `--no-build`).
    if !Path::new(&p.kernel).exists() {
        eprintln!("[xtask] kernel ELF missing — running build_all()");
        let _ = build_all();
    }

    // (Re)create disk image — required by virtio-blk smoke path.
    // Pure-Rust fallback: a raw QEMU disk image is just a zero-filled
    // sparse file. This avoids requiring qemu-img (a separate package on
    // Arch Linux: `qemu-img`; on Debian/Ubuntu: `qemu-utils`).
    if p.disk.exists() {
        let _ = fs::remove_file(&p.disk);
    }
    if let Err(e) = fs::File::create(&p.disk).and_then(|f| f.set_len(16 * 1024 * 1024)) {
        eprintln!(
            "[xtask] WARNING: could not create disk image {}: {e}",
            p.disk.display()
        );
    }

    // RFC-0.54-001 D9/R14: the staged state goes into the image now, and is read back and judged before anything boots from it.
    let staged = match &p.staged_disk {
        None => None,
        Some(case) => match crate::staged_disk::stage(&p.disk, case) {
            Ok(record) => {
                art.write_summary("staged-disk.txt", record.as_bytes());
                println!("[xtask] staged disk `{case}`, read back and as declared");
                Some(record)
            }
            Err(why) => {
                eprintln!(
                    "[xtask] profile `{}` NOT STARTED: staging refused: {why}",
                    p.name
                );
                art.write_summary(
                    "result-summary.txt",
                    format!("FAIL (not started: staging refused)\n{why}\n").as_bytes(),
                );
                return ExitCode::FAILURE;
            }
        },
    };

    let kernel_str = p.kernel.to_string_lossy().to_string();
    let disk_str = p.disk.to_string_lossy().to_string();
    let drive_arg = format!("file={disk_str},format=raw,if=none,id=hd0");

    // Build the command vector once so we can both run it and persist
    // it to qemu-command.txt.
    let mut argv = base_argv(p, &kernel_str, &drive_arg);

    // RFC-0.33-001: a profile that expects the machine to stop is run with
    // `-no-reboot` (so a reset ends the run instead of looping) and a QMP
    // socket (so QEMU can say *why* it stopped). Both are part of the
    // command written to `qemu-command.txt`, so the artefact shows what ran.
    //
    // The socket is a *relative* path: AF_UNIX paths are limited to ~107
    // bytes, and an absolute path under a deep checkout blows that limit
    // (found the hard way, measuring this).
    let qmp_sock: Option<PathBuf> = p
        .expect_shutdown
        .as_ref()
        .map(|_| art.path.join("qmp.sock"));
    if let Some(sock) = &qmp_sock {
        let s = sock.to_string_lossy().to_string();
        if s.len() > 100 {
            eprintln!(
                "[xtask] QMP socket path `{s}` is {} bytes; AF_UNIX allows ~107. Use a shorter \
                 profile name.",
                s.len()
            );
            return ExitCode::FAILURE;
        }
        let _ = fs::remove_file(sock);
        argv.push("-no-reboot".into());
        argv.push("-qmp".into());
        argv.push(format!("unix:{s},server=on,wait=on"));
    }

    art.write_summary("qemu-command.txt", argv.join(" ").as_bytes());
    let mut expected_text = p.expected_markers.join("\n");
    for m in &p.once_markers {
        expected_text.push_str(&format!("\n{m}    [exactly 1x]"));
    }
    for m in &p.per_boot_markers {
        // The count is part of the assertion, so it is part of the record.
        expected_text.push_str(&format!(
            "\n{m}    [exactly {}x: once per boot]",
            p.expect_boots.unwrap_or(0)
        ));
    }
    for prefix in &p.expect_image_set_digest {
        // The value is derived when the run is judged, so the committed record
        // states the rule, not a digest that would go stale with the next build.
        expected_text.push_str(&format!(
            "\n{prefix}<64 hex: the service-image set digest, recomputed on the host from \
             crates/fjell-kernel/prebuilt/*.bin>    [equality]"
        ));
    }
    for prefix in &p.expect_chain_head {
        expected_text.push_str(&format!(
            "\n{prefix}<64 hex: the measurement chain head after the one event a boot \
             appends, recomputed on the host (chain_head.rs)>    [equality]"
        ));
    }
    for spec in &p.expect_echoed {
        expected_text.push_str(&format!(
            "\n{spec}    [echoed: every such line must be echoed by the trail, in time]"
        ));
    }
    for prefix in &p.expect_accounted {
        expected_text.push_str(&format!(
            "\n{prefix}count=<B> base=<N>    [accounted: printed + lost after the begin line == B (+ a stated allowance for unrelated records), lost > 0]"
        ));
    }
    for spec in &p.expect_observed {
        expected_text.push_str(&format!(
            "\n{spec}    [observed: the required line occurs between the begin and end lines]"
        ));
    }
    for spec in &p.expect_between {
        expected_text.push_str(&format!(
            "\n{spec}    [between: the present text occurs between the begin and end lines, and the absent text does not]"
        ));
    }
    for spec in &p.expect_equal {
        expected_text.push_str(&format!(
            "\n{spec}    [equal: every B digest equals the most recent A digest before it; both present, 64 hex, non-zero]"
        ));
    }
    for text in &p.expect_absent {
        expected_text.push_str(&format!(
            "\n{text}    [absent: no console line may contain this text]"
        ));
    }
    for spec in &p.expect_steady {
        expected_text.push_str(&format!(
            "\n{spec}    [steady: at least two such lines, the number after the second text equal in every one]"
        ));
    }
    for (n, m) in p.expect_order.iter().enumerate() {
        expected_text.push_str(&format!(
            "\n{m}    [order: number {} of {}, on a line after the previous one]",
            n + 1,
            p.expect_order.len()
        ));
    }
    for spec in &p.expect_last {
        expected_text.push_str(&format!(
            "\n{spec}    [last: the last line ending with the first text contains the second]"
        ));
    }
    for spec in &p.expect_scoped {
        expected_text.push_str(&format!(
            "\n{spec}    [scoped: every such record names its task (or null) and carries a tick]"
        ));
    }
    art.write_summary("expected-markers.txt", expected_text.as_bytes());

    // A run that expects a particular ending needs the exit status and QMP's
    // account, which the two older paths discard. Only those profiles take
    // this path; every other profile keeps the behaviour it had.
    let mut outcome: Option<RunOutcome> = None;
    let combined = if qmp_sock.is_some() {
        let o = run_qemu(
            &argv,
            p.inject_after_marker
                .as_ref()
                .map(|(m, b)| (m.as_bytes(), b.as_slice())),
            qmp_sock.as_deref(),
            std::time::Duration::from_secs(p.timeout_secs as u64),
        );
        let out = o.output.clone();
        outcome = Some(o);
        out
    } else {
        match &p.inject_after_marker {
            None => {
                let output = Command::new("timeout")
                    .args(&argv[..])
                    .output()
                    .expect("failed to run qemu-system-riscv64");
                let mut combined = output.stdout.clone();
                combined.extend_from_slice(&output.stderr);
                combined
            }
            Some((marker, inject_bytes)) => {
                run_with_stdin_injection(&argv, marker.as_bytes(), inject_bytes)
            }
        }
    };

    let log_path = art.join("serial.log");
    let _ = fs::write(&log_path, &combined);

    // RFC-0.27-004 R3: also retain this run under a run-id-keyed directory,
    // so the flat path above being overwritten by the *next* run of this
    // profile no longer destroys the only copy — `evidence promote` reads
    // from here, not from the flat path. Provenance captured now, at run
    // time, because the commit sha and dirty-tree state are true facts only
    // at this moment; asking for them later at promotion time would be
    // asking the wrong point in history (D2/D3).
    let run_id = run_id_now();
    let run_dir = art.run_dir(&run_id);
    let _ = fs::write(run_dir.join("serial.log"), &combined);
    let _ = fs::write(run_dir.join("qemu-command.txt"), argv.join(" ").as_bytes());
    let run_info = crate::run_info::RunInfo {
        run_id: run_id.clone(),
        profile: p.name.clone(),
        commit_sha: crate::run_info::git_head_sha(),
        tree_dirty_at_run_time: crate::run_info::git_tree_dirty(),
        emulator: crate::run_info::emulator_version(),
        command: argv.join(" "),
    }
    .render();
    let _ = fs::write(run_dir.join("run-info.txt"), run_info.as_bytes());
    if let Some(record) = &staged {
        let _ = fs::write(run_dir.join("staged-disk.txt"), record.as_bytes());
    }

    // A profile that expects nothing -- no marker, no ending, no number of boots, nothing between lines -- checks nothing, and a run of it used to
    // end with *PASS (placeholder)*. The RFC 025 exemption that allowed it ended with the tests it waited for (the head of `negative.rs` says so),
    // and no profile is empty today. It is a failure now, and it says why.
    if p.expects_nothing() {
        art.write_summary(
            "result-summary.txt",
            b"FAIL (this profile expects nothing, so nothing was checked)\n",
        );
        eprintln!(
            "[xtask] profile `{}` FAILS: it expects no marker, no ending and no order, so this run checked nothing. \
             Give it what it is there to show, or remove it (RFC-0.57-012 Part 2, CHECK-009).",
            p.name
        );
        return ExitCode::FAILURE;
    }

    // Check every expected marker.
    let mut all_ok = true;

    // RFC-0.33-001 D21: did the machine come back from its own reset, and did
    // it do so exactly as often as expected? Counted from the serial log, which
    // is what a reader can open; recorded per run before it is judged.
    if let (Some(expected), Some(banner)) = (p.expect_boots, &p.boot_banner) {
        let counted = qemu_shutdown::count_boots(&combined, banner.as_bytes());
        let _ = fs::write(
            run_dir.join("boots.txt"),
            format!("expected = {expected}\nobserved = {counted}\nboot_banner = {banner}\n"),
        );
        match qemu_shutdown::judge_boots(expected, counted, banner) {
            Ok(()) => println!(
                "[xtask] the machine booted {counted} time(s), as expected (`{banner}` seen \
                 {counted}x, no -no-reboot) ✓"
            ),
            Err(why) => {
                eprintln!("[xtask] boot count check FAILED — {why}");
                all_ok = false;
            }
        }
        // D23: each per-boot marker, once per boot. Recorded beside the boot
        // count before it is judged, so a failure can be read without re-running.
        let mut record = String::new();
        for m in &p.per_boot_markers {
            let n = qemu_shutdown::count_boots(&combined, m.as_bytes());
            record.push_str(&format!("per_boot_marker = {m}\nobserved = {n}\n"));
            match qemu_shutdown::judge_per_boot(expected, n, m) {
                Ok(()) => println!("[xtask] `{m}` seen {n}x — once per boot ✓"),
                Err(why) => {
                    eprintln!("[xtask] per-boot marker check FAILED — {why}");
                    all_ok = false;
                }
            }
        }
        if !record.is_empty() {
            use std::io::Write;
            if let Ok(mut f) = fs::OpenOptions::new()
                .append(true)
                .open(run_dir.join("boots.txt"))
            {
                let _ = f.write_all(record.as_bytes());
            }
        }
    }

    // RFC-0.33-001 D5: how the run ended, by QEMU's own account. Recorded
    // before it is judged, so a failure can be read without re-running.
    if let (Some(expected), Some(o)) = (&p.expect_shutdown, &outcome) {
        let shutdown = o.qmp.as_ref().and_then(|q| q.shutdown.as_ref());
        let qmp_error = o.qmp.as_ref().and_then(|q| q.error.as_deref());
        let record = format!(
            "expected = {expected}\nobserved = {}\nguest_initiated = {}\nqemu_exit_code = {}\n\
             qmp_events = {}\nqmp_error = {}\n",
            shutdown.map_or("(none)".to_string(), |s| s.reason.clone()),
            shutdown.map_or("(none)".to_string(), |s| s.guest.to_string()),
            o.exit_code.map_or("(none)".to_string(), |c| c.to_string()),
            o.qmp
                .as_ref()
                .map_or("(none)".to_string(), |q| q.events.join(",")),
            qmp_error.unwrap_or("(none)"),
        );
        // Per-run only: `runs/<run-id>/` is ignored, so this leaves nothing to
        // commit or churn, unlike the three flat summary files.
        let _ = fs::write(run_dir.join("qemu-shutdown.txt"), &record);
        match qemu_shutdown::judge(expected, shutdown, o.exit_code, qmp_error) {
            Ok(()) => println!(
                "[xtask] QEMU reported SHUTDOWN `{expected}`, guest-initiated, and exited by \
                 itself (exit {}) ✓",
                o.exit_code.unwrap_or(-1)
            ),
            Err(why) => {
                eprintln!("[xtask] shutdown check FAILED — {why}");
                all_ok = false;
            }
        }
    }
    // RFC-0.34-002 D9/R7: the console is a surface a person reads, and this is where
    // "clean" becomes a checked claim rather than an assertion that a fix compiled.
    if p.clean_console {
        // A byte-range check (`b < 0x20`) is not enough: the bytes E-062 was filed
        // over, `0x90`/`0x92`, are C1 controls (`0x80..=0x9F`), which that range
        // misses entirely — confirmed by running this exact check against the
        // unmodified `storaged` in a scratch worktree, where it wrongly reported
        // clean. Deciding by valid UTF-8 plus Unicode's own control-character
        // classification catches both C0 and C1 controls correctly, and — unlike a
        // blanket "no byte ≥ 0x80" — still allows a tier that prints braille (valid
        // multi-byte UTF-8) to opt in later without this check flagging it.
        match core::str::from_utf8(&combined) {
            Err(e) => {
                eprintln!(
                    "[xtask] clean-console check FAILED — invalid UTF-8 at byte offset {} in {}",
                    e.valid_up_to(),
                    log_path.display()
                );
                all_ok = false;
            }
            Ok(text) => match text
                .char_indices()
                .find(|&(_, c)| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
            {
                Some((i, c)) => {
                    eprintln!(
                        "[xtask] clean-console check FAILED — control character {c:?} at byte offset {i} in {}",
                        log_path.display()
                    );
                    all_ok = false;
                }
                None => println!(
                    "[xtask] console is clean (valid UTF-8, no control character other than \\n \\r \\t) ✓"
                ),
            },
        }
    }
    // D5: each once-marker appears exactly once (a second writer is a failure).
    for m in &p.once_markers {
        let n = qemu_shutdown::count_boots(&combined, m.as_bytes());
        if let Err(why) = qemu_shutdown::judge_once(n, m) {
            eprintln!("[xtask] once-marker check FAILED — {why}");
            all_ok = false;
        }
    }
    // RFC-0.38-001 R6: the recorded measurement must EQUAL the host's independent
    // recomputation. Recorded before it is judged, so a failure can be read
    // without re-running.
    if !p.expect_image_set_digest.is_empty() {
        match crate::image_set::image_set_digest(Path::new(".")) {
            Err(why) => {
                eprintln!("[xtask] image-set digest cannot be recomputed on the host — {why}");
                all_ok = false;
            }
            Ok((count, want)) => {
                let text = String::from_utf8_lossy(&combined);
                let mut record = format!("images = {count}\nhost_recomputed = {want}\n");
                let detail = format!("{count} images, sha256:{want}");
                if !judge_hex_prefixes(
                    &text,
                    &p.expect_image_set_digest,
                    &want,
                    "image-set digest",
                    &format!("over {count} prebuilt image(s)"),
                    &detail,
                    &mut record,
                ) {
                    all_ok = false;
                }
                let _ = fs::write(run_dir.join("image-set-digest.txt"), record);
            }
        }
    }
    // RFC-0.39-002 R5: the chain head a signed bundle carries must EQUAL the
    // host's independent derivation, not merely be present.
    if !p.expect_chain_head.is_empty() {
        match crate::chain_head::boot_chain_head(Path::new(".")) {
            Err(why) => {
                eprintln!("[xtask] chain head cannot be recomputed on the host — {why}");
                all_ok = false;
            }
            Ok((events, want)) => {
                let text = String::from_utf8_lossy(&combined);
                let mut record = format!("events = {events}\nhost_recomputed = {want}\n");
                let detail = format!("{events} events, sha256:{want}");
                if !judge_hex_prefixes(
                    &text,
                    &p.expect_chain_head,
                    &want,
                    "chain head",
                    &format!("over the {events} events a boot appends"),
                    &detail,
                    &mut record,
                ) {
                    all_ok = false;
                }
                let _ = fs::write(run_dir.join("chain-head.txt"), record);
            }
        }
    }
    // 0.44 small item E: a digest one service produced and another reports it fetched must
    // be the same digest, compared as two console lines.
    if !p.expect_equal.is_empty() {
        let text = String::from_utf8_lossy(&combined);
        let mut record = String::new();
        for spec in &p.expect_equal {
            match judge_equal_digests(&text, spec) {
                Ok(note) => {
                    println!("[xtask] `{spec}` — {note} ✓");
                    record.push_str(&format!("equal: {spec}: {note}\n"));
                }
                Err(why) => {
                    eprintln!("[xtask] equality check FAILED — {why}");
                    record.push_str(&format!("equal: {spec}: FAILED {why}\n"));
                    all_ok = false;
                }
            }
        }
        let _ = fs::write(run_dir.join("equal-digests.txt"), record);
    }
    // RFC-0.45-001 D3: lines that must NOT occur (an absence scenario: no NIC attached, so no
    // `found` line may be printed).
    if !p.expect_absent.is_empty() {
        let text = String::from_utf8_lossy(&combined);
        let mut record = String::new();
        for needle in &p.expect_absent {
            match judge_absent(&text, needle) {
                Ok(note) => {
                    println!("[xtask] absent: {note} ✓");
                    record.push_str(&format!("absent: {needle}: {note}\n"));
                }
                Err(why) => {
                    eprintln!("[xtask] absence check FAILED — {why}");
                    record.push_str(&format!("absent: {needle}: FAILED {why}\n"));
                    all_ok = false;
                }
            }
        }
        let _ = fs::write(run_dir.join("absent.txt"), record);
    }
    // RFC-0.57-007 criterion 1: statements no tier's log may carry, whatever the profile asked for.
    {
        let text = String::from_utf8_lossy(&combined);
        let (line, ok) = match judge_forbidden_everywhere(&text) {
            Ok(note) => (format!("forbidden-everywhere: {note}\n"), true),
            Err(why) => (format!("forbidden-everywhere: FAILED {why}\n"), false),
        };
        if ok {
            print!("[xtask] {line}");
        } else {
            eprint!("[xtask] forbidden statement FAILED -- {line}");
            all_ok = false;
        }
        let _ = fs::write(run_dir.join("forbidden-everywhere.txt"), line);
    }
    // RFC-0.51-001 N1: a count the kernel printed at every cycle must be the same at the first and the last.
    if !p.expect_steady.is_empty() {
        let text = String::from_utf8_lossy(&combined);
        let mut record = String::new();
        for spec in &p.expect_steady {
            match judge_steady(&text, spec) {
                Ok(note) => {
                    println!("[xtask] steady: `{spec}`: {note} ✓");
                    record.push_str(&format!("steady: {spec}: {note}\n"));
                }
                Err(why) => {
                    eprintln!("[xtask] steadiness check FAILED — {why}");
                    record.push_str(&format!("steady: {spec}: FAILED {why}\n"));
                    all_ok = false;
                }
            }
        }
        let _ = fs::write(run_dir.join("steady.txt"), record);
    }
    // RFC-0.57-007 Amendment 2: the order things were said in, and what a repeated state said last.
    if !p.expect_order.is_empty() || !p.expect_last.is_empty() {
        let text = String::from_utf8_lossy(&combined);
        let mut record = String::new();
        match judge_order(&text, &p.expect_order) {
            Ok(note) => {
                println!("[xtask] order: {note} ✓");
                record.push_str(&format!("order: {note}\n"));
            }
            Err(why) => {
                eprintln!("[xtask] order check FAILED — {why}");
                record.push_str(&format!("order: FAILED {why}\n"));
                all_ok = false;
            }
        }
        for spec in &p.expect_last {
            match judge_last(&text, spec) {
                Ok(note) => {
                    println!("[xtask] last: `{spec}`: {note} ✓");
                    record.push_str(&format!("last: {spec}: {note}\n"));
                }
                Err(why) => {
                    eprintln!("[xtask] last-word check FAILED — {why}");
                    record.push_str(&format!("last: {spec}: FAILED {why}\n"));
                    all_ok = false;
                }
            }
        }
        let _ = fs::write(run_dir.join("order-and-last.txt"), record);
    }
    // RFC-0.41-001: what a test did must reach the trail (in time), and the trail
    // must account for a burst it overflowed.
    if !p.expect_echoed.is_empty()
        || !p.expect_accounted.is_empty()
        || !p.expect_observed.is_empty()
        || !p.expect_between.is_empty()
        || !p.expect_scoped.is_empty()
    {
        let text = String::from_utf8_lossy(&combined);
        let mut record = String::new();
        for spec in &p.expect_echoed {
            match crate::audit_trail::judge_echoes(&text, spec) {
                Ok(note) => {
                    println!("[xtask] `{spec}` — {note} ✓");
                    record.push_str(&format!("echoed: {spec}: {note}\n"));
                }
                Err(why) => {
                    eprintln!("[xtask] echo check FAILED — {why}");
                    record.push_str(&format!("echoed: {spec}: FAILED {why}\n"));
                    all_ok = false;
                }
            }
        }
        for prefix in &p.expect_accounted {
            match crate::audit_trail::judge_accounted(&text, prefix) {
                Ok(note) => {
                    println!("[xtask] `{prefix}…` — {note} ✓");
                    record.push_str(&format!("accounted: {prefix}: {note}\n"));
                }
                Err(why) => {
                    eprintln!("[xtask] accounting check FAILED — {why}");
                    record.push_str(&format!("accounted: {prefix}: FAILED {why}\n"));
                    all_ok = false;
                }
            }
        }
        for spec in &p.expect_observed {
            match crate::audit_trail::judge_observed(&text, spec) {
                Ok(note) => {
                    println!("[xtask] `{spec}` — {note} ✓");
                    record.push_str(&format!("observed: {spec}: {note}\n"));
                }
                Err(why) => {
                    eprintln!("[xtask] observation check FAILED — {why}");
                    record.push_str(&format!("observed: {spec}: FAILED {why}\n"));
                    all_ok = false;
                }
            }
        }
        for spec in &p.expect_between {
            match crate::audit_trail::judge_between(&text, spec) {
                Ok(note) => {
                    println!("[xtask] `{spec}` — {note} ✓");
                    record.push_str(&format!("between: {spec}: {note}\n"));
                }
                Err(why) => {
                    eprintln!("[xtask] between check FAILED — {why}");
                    record.push_str(&format!("between: {spec}: FAILED {why}\n"));
                    all_ok = false;
                }
            }
        }
        for spec in &p.expect_scoped {
            match crate::audit_trail::judge_scoped(&text, spec) {
                Ok(note) => {
                    println!("[xtask] `{spec}` — {note} ✓");
                    record.push_str(&format!("scoped: {spec}: {note}\n"));
                }
                Err(why) => {
                    eprintln!("[xtask] scope check FAILED — {why}");
                    record.push_str(&format!("scoped: {spec}: FAILED {why}\n"));
                    all_ok = false;
                }
            }
        }
        let _ = fs::write(run_dir.join("audit-trail.txt"), record);
    }
    for marker in &p.expected_markers {
        let ok = combined
            .windows(marker.len())
            .any(|w| w == marker.as_bytes());
        if !ok {
            eprintln!(
                "[xtask] missing marker `{marker}` in {}",
                log_path.display()
            );
            all_ok = false;
        }
    }

    // Fail-closed (architect review v0.19 RB-01): the run FAILS if the serial
    // log contains any harness-failure or panic marker, even when every
    // expected marker matched. A wrong-error or unexpected-success result must
    // never produce a green profile.
    for bad in FORBIDDEN {
        let found = combined.windows(bad.len()).any(|w| w == bad.as_bytes());
        if found {
            eprintln!(
                "[xtask] FORBIDDEN marker `{bad}` present in {}",
                log_path.display()
            );
            all_ok = false;
        }
    }
    // `init` did not exit cleanly: the kernel says so, in words that are not a test's (RFC-0.57-002 Amendment 8, criterion 26). This was a structural check for
    // `TEST:<token>:FAIL`, the shape of the message the kernel printed until then (RFC-0.29-002 R3). A node that refuses its store and halts does not exit -- `init`
    // blocks (`store_boot::halt`) -- so no tier expects this line.
    if let Err(why) = judge_init_finished(&String::from_utf8_lossy(&combined)) {
        eprintln!("[xtask] {why} (in {})", log_path.display());
        all_ok = false;
    }
    let summary = if all_ok { "PASS\n" } else { "FAIL\n" };
    art.write_summary("result-summary.txt", summary.as_bytes());

    if all_ok {
        println!(
            "[xtask] profile `{}` PASS ({} marker(s) matched) ✓",
            p.name,
            p.expected_markers.len()
        );
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "[xtask] profile `{}` FAIL — see {}",
            p.name,
            log_path.display()
        );
        // Print the last 60 lines of serial.log directly so failures are
        // visible without opening a separate file (RFC-v0.7.1-003 §smoke).
        if let Ok(log_bytes) = fs::read(&log_path) {
            let log_text = String::from_utf8_lossy(&log_bytes);
            let lines: Vec<&str> = log_text.lines().collect();
            let tail = if lines.len() > 60 {
                &lines[lines.len() - 60..]
            } else {
                &lines[..]
            };
            eprintln!("[xtask] --- serial.log tail ({} lines) ---", tail.len());
            for line in tail {
                eprintln!("[serial] {line}");
            }
            eprintln!("[xtask] --- end serial.log ---");
        }
        ExitCode::FAILURE
    }
}

/// Everything one QEMU run produced.
struct RunOutcome {
    /// stdout and stderr merged as they arrived (the serial console).
    output: Vec<u8>,
    /// The wrapper's exit status. **124 means `timeout` killed QEMU** — the
    /// signature of a hang, and of a reset loop.
    exit_code: Option<i32>,
    /// QEMU's own account of why it stopped, when a QMP socket was requested.
    qmp: Option<qemu_shutdown::QmpResult>,
}

/// Run `timeout <argv...>` with piped stdio.
///
/// * `inject` — write `.1` to the child's stdin the first time `.0` appears
///   in its output (RFC-0.25-001 Demonstration 6: simulates a character typed
///   at the QEMU console, since `-nographic` wires UART0's RX to host stdin).
/// * `qmp_sock` — watch QEMU's QMP socket for its `SHUTDOWN` event
///   (RFC-0.33-001): the guest's own store to a reset device is invisible to
///   the serial log, but QEMU reports it. The socket must already be in
///   `argv` (`-qmp unix:<sock>,server=on,wait=on`).
///
/// Output is merged as it arrives rather than stdout-then-stderr, which is
/// more accurate about ordering, not less.
fn run_qemu(
    argv: &[String],
    inject: Option<(&[u8], &[u8])>,
    qmp_sock: Option<&Path>,
    qmp_deadline: std::time::Duration,
) -> RunOutcome {
    let mut child = Command::new("timeout")
        .args(argv)
        .stdin(if inject.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn qemu-system-riscv64");

    let child_stdin = child.stdin.take();
    let mut child_stdout = child.stdout.take().expect("piped stdout");
    let mut child_stderr = child.stderr.take().expect("piped stderr");

    let buf: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let injected = Arc::new(AtomicBool::new(false));

    let stdout_thread = {
        let buf = Arc::clone(&buf);
        let injected = Arc::clone(&injected);
        let inject = inject.map(|(m, b)| (m.to_vec(), b.to_vec()));
        let mut stdin = child_stdin;
        thread::spawn(move || {
            let mut chunk = [0u8; 256];
            loop {
                match child_stdout.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let mut b = buf.lock().unwrap();
                        b.extend_from_slice(&chunk[..n]);
                        if let (Some((marker, bytes)), Some(stdin)) = (&inject, stdin.as_mut()) {
                            if !injected.load(Ordering::SeqCst)
                                && !marker.is_empty()
                                && b.windows(marker.len()).any(|w| w == marker.as_slice())
                            {
                                let _ = stdin.write_all(bytes);
                                let _ = stdin.flush();
                                injected.store(true, Ordering::SeqCst);
                            }
                        }
                    }
                }
            }
        })
    };

    let stderr_thread = {
        let buf = Arc::clone(&buf);
        thread::spawn(move || {
            let mut chunk = [0u8; 256];
            loop {
                match child_stderr.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.lock().unwrap().extend_from_slice(&chunk[..n]),
                }
            }
        })
    };

    let qmp_thread = qmp_sock.map(|sock| {
        let sock = sock.to_path_buf();
        thread::spawn(move || qemu_shutdown::watch(&sock, qmp_deadline))
    });

    let status = child.wait();
    let _ = stdout_thread.join();
    let _ = stderr_thread.join();
    let qmp = qmp_thread.and_then(|t| t.join().ok());

    RunOutcome {
        output: Arc::try_unwrap(buf)
            .map(|m| m.into_inner().unwrap())
            .unwrap_or_default(),
        exit_code: status.ok().and_then(|s| s.code()),
        qmp,
    }
}

/// The stdin-injection path (`uart-rx` profiles), as a wrapper over
/// [`run_qemu`] — one runner, so the two cannot drift.
fn run_with_stdin_injection(argv: &[String], marker: &[u8], inject_bytes: &[u8]) -> Vec<u8> {
    run_qemu(
        argv,
        Some((marker, inject_bytes)),
        None,
        std::time::Duration::ZERO,
    )
    .output
}

/// Does this profile end by the machine's own reset (`expect_shutdown`)? Such a
/// tier finishes in well under a second while its neighbours wait out a
/// 60-second timeout, which reads like a skipped run in a summary table; the
/// summary says what it is instead (RFC-0.33-001's D15 review).
pub(crate) fn profile_ends_by_machine_shutdown(root: &Path, name: &str) -> bool {
    load_profile(root, name).is_ok_and(|p| p.expect_shutdown.is_some())
}

/// Minimal TOML reader for the profile files.
///
/// Supports, among others (the list is not complete; the keys the body below reads are):
///   name             = "string"
///   kernel           = "path"
///   disk             = "path"
///   timeout_secs     = integer
///   expected_markers = ["a", "b", "c"]
///   extra_args       = ["-d", "trace:..."]
///   pre_blk_args     = ["-netdev", ...]   (RFC-0.50-003 D5: QEMU args placed BEFORE the blk device)
///   staged_disk      = "<case>"     (RFC-0.54-001: the disk state at power-on, a case in `staged_disk.rs`)
///   release_gated    = true|false   (RFC-0.29-001; requires not_gated_reason when false)
///   not_gated_reason = "string"     (RFC-0.29-001)
///   expect_shutdown  = "guest-reset" | "guest-shutdown"   (RFC-0.33-001)
pub(crate) fn load_profile(root: &Path, name: &str) -> Result<Profile, String> {
    let path = root
        .join("tests/qemu/profiles")
        .join(format!("{name}.toml"));
    let src =
        fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;

    let mut name_v = name.to_string();
    let mut kernel_v = PathBuf::from(KERNEL_ELF);
    let mut disk_v = PathBuf::from("fjell-disk.img");
    let mut staged_disk_v: Option<String> = None;
    let mut timeout_v: u32 = 60;
    let mut markers: Vec<String> = Vec::new();
    let mut pre_blk: Vec<String> = Vec::new();
    let mut extra: Vec<String> = Vec::new();
    let mut inject_after_marker_v: Option<String> = None;
    let mut inject_bytes_v: Option<String> = None;
    let mut release_gated_v = true;
    let mut not_gated_reason_v: Option<String> = None;
    let mut expect_shutdown_v: Option<String> = None;
    let mut expect_boots_v: Option<u32> = None;
    let mut boot_banner_v: Option<String> = None;
    let mut per_boot_v: Vec<String> = Vec::new();
    let mut once_v: Vec<String> = Vec::new();
    let mut clean_console_v = false;
    let mut expect_image_set_digest_v: Vec<String> = Vec::new();
    let mut expect_chain_head_v: Vec<String> = Vec::new();
    let mut expect_echoed_v: Vec<String> = Vec::new();
    let mut expect_accounted_v: Vec<String> = Vec::new();
    let mut expect_observed_v: Vec<String> = Vec::new();
    let mut expect_between_v: Vec<String> = Vec::new();
    let mut expect_scoped_v: Vec<String> = Vec::new();
    let mut expect_equal_v: Vec<String> = Vec::new();
    let mut expect_absent_v: Vec<String> = Vec::new();
    let mut expect_steady_v: Vec<String> = Vec::new();
    let mut expect_order_v: Vec<String> = Vec::new();
    let mut expect_last_v: Vec<String> = Vec::new();

    let mut lines = src.lines().enumerate().peekable();
    while let Some((idx, raw)) = lines.next() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (k, v) = match line.split_once('=') {
            Some((k, v)) => (k.trim(), v.trim()),
            None => continue,
        };
        // An array (`key = [ ... ]`, on one line or several) is read by a
        // quote-aware reader (RFC-0.33-004 D6, E-057): the array ends at the
        // first `]` **outside a string**, a comma or bracket inside a marker is
        // part of the marker, and a `#` comment outside a string is ignored.
        // What it cannot carry is refused here, with the line, instead of being
        // reshaped — the old reader split on every comma and closed at the first
        // `]` anywhere, so a marker could be shortened without a word.
        let v_owned: String = if v.starts_with('[') {
            let mut acc = String::from(v);
            loop {
                match scan_array(&acc) {
                    Scan::Done(_) => break,
                    Scan::Bad(msg, at) => {
                        return Err(format!(
                            "{}: `{k}` (line {}): {msg}",
                            path.display(),
                            idx + 1 + acc[..at].matches('\n').count()
                        ));
                    }
                    Scan::Incomplete => {
                        let Some((_, cont)) = lines.next() else {
                            return Err(format!(
                                "{}: `{k}` (line {}): the array is never closed",
                                path.display(),
                                idx + 1
                            ));
                        };
                        acc.push('\n');
                        acc.push_str(cont);
                    }
                }
            }
            acc
        } else {
            v.to_string()
        };
        let v = v_owned.as_str();
        match k {
            "name" => name_v = unquote(v),
            "kernel" => kernel_v = PathBuf::from(unquote(v)),
            "disk" => disk_v = PathBuf::from(unquote(v)),
            "staged_disk" => staged_disk_v = Some(unquote(v)),
            "timeout_secs" => {
                timeout_v = v
                    .parse::<u32>()
                    .map_err(|e| format!("bad timeout_secs: {e}"))?
            }
            "expected_markers" => markers = array_items(&path, k, idx, v)?,
            "extra_args" => extra = array_items(&path, k, idx, v)?,
            "pre_blk_args" => pre_blk = array_items(&path, k, idx, v)?,
            // RFC-0.25-001 (Demonstration 6): a byte is written to QEMU's
            // stdin once `inject_after_marker` appears in the output.
            // `inject_bytes` is the literal string whose bytes are sent —
            // both keys must be present or injection is disabled.
            "inject_after_marker" => inject_after_marker_v = Some(unquote(v)),
            "inject_bytes" => inject_bytes_v = Some(unquote(v)),
            "release_gated" => {
                release_gated_v = parse_bool(v).map_err(|e| format!("bad release_gated: {e}"))?
            }
            "not_gated_reason" => not_gated_reason_v = Some(unquote(v)),
            "expect_shutdown" => expect_shutdown_v = Some(unquote(v)),
            "expect_boots" => {
                expect_boots_v = Some(
                    v.parse::<u32>()
                        .map_err(|e| format!("bad expect_boots: {e}"))?,
                )
            }
            "boot_banner" => boot_banner_v = Some(unquote(v)),
            "per_boot_markers" => per_boot_v = array_items(&path, k, idx, v)?,
            "once_markers" => once_v = array_items(&path, k, idx, v)?,
            "clean_console" => {
                clean_console_v = parse_bool(v).map_err(|e| format!("bad clean_console: {e}"))?
            }
            "expect_image_set_digest" => expect_image_set_digest_v = array_items(&path, k, idx, v)?,
            "expect_chain_head" => expect_chain_head_v = array_items(&path, k, idx, v)?,
            "expect_echoed" => expect_echoed_v = array_items(&path, k, idx, v)?,
            "expect_accounted" => expect_accounted_v = array_items(&path, k, idx, v)?,
            "expect_observed" => expect_observed_v = array_items(&path, k, idx, v)?,
            "expect_between" => expect_between_v = array_items(&path, k, idx, v)?,
            "expect_scoped" => expect_scoped_v = array_items(&path, k, idx, v)?,
            "expect_equal" => expect_equal_v = array_items(&path, k, idx, v)?,
            "expect_absent" => expect_absent_v = array_items(&path, k, idx, v)?,
            "expect_steady" => expect_steady_v = array_items(&path, k, idx, v)?,
            "expect_order" => expect_order_v = array_items(&path, k, idx, v)?,
            "expect_last" => expect_last_v = array_items(&path, k, idx, v)?,
            _ => {} // forward-compatibility: ignore unknown keys
        }
    }

    if !release_gated_v && not_gated_reason_v.as_deref().unwrap_or("").is_empty() {
        return Err(format!(
            "{}: release_gated = false requires a non-empty not_gated_reason (RFC-0.29-001 D5) \
             — say why this category isn't release-gated, in the file a reader checking it will \
             already have open",
            path.display()
        ));
    }

    // RFC-0.54-001: a case that does not exist is refused at load time, not at the boot.
    if let Some(case) = &staged_disk_v {
        if crate::staged_disk::case(case).is_none() {
            return Err(format!(
                "{}: staged_disk = {case:?} is not a case; the cases are: {}",
                path.display(),
                crate::staged_disk::case_names()
            ));
        }
    }

    // RFC-0.45-001 D3: an `expect_absent` that cannot work is refused at load time.
    {
        let mut required: Vec<String> = markers.clone();
        required.extend(once_v.iter().cloned());
        required.extend(per_boot_v.iter().cloned());
        if let Some(why) = expect_absent_problem(&expect_absent_v, &required) {
            return Err(format!("{}: {why}", path.display()));
        }
    }

    // RFC-0.33-001: a typo here must not silently become "no expectation" —
    // the unknown-key arm above ignores misspelt *keys*, so a misspelt
    // *value* is refused at load time instead.
    if let Some(v) = &expect_shutdown_v {
        if !qemu_shutdown::EXPECTABLE.contains(&v.as_str()) {
            return Err(format!(
                "{}: expect_shutdown = {v:?} is not one of {:?} (`host-signal` is what a hang \
                 looks like, and is never an outcome to expect)",
                path.display(),
                qemu_shutdown::EXPECTABLE
            ));
        }
    }

    // RFC-0.33-001 D21: the count of boots is only meaningful against a banner,
    // and only when QEMU is allowed to reboot — `expect_shutdown` adds
    // `-no-reboot`, so the two cannot describe one run.
    if let Some(n) = expect_boots_v {
        if n == 0 || boot_banner_v.as_deref().unwrap_or("").is_empty() {
            return Err(format!(
                "{}: expect_boots = {n} needs a count of at least 1 and a non-empty boot_banner \
                 (a line printed late in every boot)",
                path.display()
            ));
        }
        if expect_shutdown_v.is_some() {
            return Err(format!(
                "{}: expect_boots and expect_shutdown cannot both be set: expect_shutdown runs \
                 with -no-reboot, so a second boot could never happen",
                path.display()
            ));
        }
    }

    if !per_boot_v.is_empty() && expect_boots_v.is_none() {
        return Err(format!(
            "{}: per_boot_markers is judged against expect_boots (a marker must appear once per \
             boot), and expect_boots is not set",
            path.display()
        ));
    }

    let inject_after_marker = match (inject_after_marker_v, inject_bytes_v) {
        (Some(m), Some(b)) => Some((m, b.into_bytes())),
        _ => None,
    };

    Ok(Profile {
        name: name_v,
        kernel: kernel_v,
        disk: disk_v,
        staged_disk: staged_disk_v,
        timeout_secs: timeout_v,
        expected_markers: markers,
        extra_args: extra,
        pre_blk_args: pre_blk,
        inject_after_marker,
        release_gated: release_gated_v,
        not_gated_reason: not_gated_reason_v,
        expect_shutdown: expect_shutdown_v,
        expect_boots: expect_boots_v,
        boot_banner: boot_banner_v,
        per_boot_markers: per_boot_v,
        once_markers: once_v,
        clean_console: clean_console_v,
        expect_image_set_digest: expect_image_set_digest_v,
        expect_chain_head: expect_chain_head_v,
        expect_echoed: expect_echoed_v,
        expect_accounted: expect_accounted_v,
        expect_observed: expect_observed_v,
        expect_between: expect_between_v,
        expect_scoped: expect_scoped_v,
        expect_equal: expect_equal_v,
        expect_absent: expect_absent_v,
        expect_steady: expect_steady_v,
        expect_order: expect_order_v,
        expect_last: expect_last_v,
    })
}

/// RFC-0.51-001 N1: the `expect_steady` judge. `spec` is `"<A> => <B>"`; **every line containing `A` carries the same non-negative
/// integer immediately after the first `B` in it**, and there are at least two such lines.
///
/// `Err` says which: a malformed spec, fewer than two lines (*evidence that never appeared is a failure, not a pass*), a matching line
/// with no number after `B`, or the first line whose value differs from the first line's -- with both numbers, because the numbers are
/// the evidence. It compares what the **console** printed; nothing is recomputed on the host.
pub fn judge_steady(text: &str, spec: &str) -> Result<String, String> {
    let Some((a, b)) = spec.split_once(" => ") else {
        return Err(format!(
            "bad expect_steady `{spec}`: expected `<line contains> => <number follows this>`"
        ));
    };
    let (a, b) = (a.trim(), b);
    if a.is_empty() || b.trim().is_empty() {
        return Err(format!(
            "bad expect_steady `{spec}`: both sides must be non-empty"
        ));
    }
    let mut first: Option<(usize, u64)> = None;
    let mut n = 0usize;
    for (i, line) in text.lines().enumerate() {
        if !line.contains(a) {
            continue;
        }
        let Some(at) = line.find(b) else {
            return Err(format!(
                "line {} contains `{a}` but not `{b}`: `{}`",
                i + 1,
                line.trim()
            ));
        };
        let digits: String = line[at + b.len()..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let Ok(v) = digits.parse::<u64>() else {
            return Err(format!(
                "line {}: no number after `{b}`: `{}`",
                i + 1,
                line.trim()
            ));
        };
        n += 1;
        match first {
            None => first = Some((i + 1, v)),
            Some((l0, v0)) if v != v0 => {
                return Err(format!(
                    "not steady: line {l0} says {v0} and line {} says {v} (`{}`)",
                    i + 1,
                    line.trim()
                ));
            }
            Some(_) => {}
        }
    }
    match first {
        Some((_, v)) if n >= 2 => Ok(format!("{n} lines, every one {v}")),
        _ => Err(format!(
            "fewer than two lines contain `{a}` ({n} found): one line is not a comparison, and a run that never produced them has shown nothing"
        )),
    }
}

/// RFC-0.57-007 Amendment 2 criterion 12: the `expect_order` judge. **Each marker is found on a line after the line of the one before it**; the first is
/// found from the top. `Err` names the marker that was not found after its predecessor, and the line the predecessor was found on, which is the evidence:
/// *printed, but before it should have been* is a different failure from *never printed*, and the message says which.
pub fn judge_order(text: &str, markers: &[String]) -> Result<String, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut from = 0usize;
    let mut at: Vec<usize> = Vec::new();
    for m in markers {
        if m.trim().is_empty() {
            return Err("bad expect_order: a marker must be non-empty".to_string());
        }
        match lines
            .iter()
            .enumerate()
            .skip(from)
            .find(|(_, l)| l.contains(m.as_str()))
        {
            Some((i, _)) => {
                at.push(i + 1);
                from = i + 1;
            }
            None => {
                let earlier = lines
                    .iter()
                    .position(|l| l.contains(m.as_str()))
                    .map(|i| i + 1);
                return Err(match (earlier, at.last()) {
                    (Some(e), Some(prev)) => format!(
                        "`{m}` is printed at line {e}, which is not after line {prev} where the marker before it was found: the order is wrong"
                    ),
                    _ => format!("`{m}` is not printed after line {from}"),
                });
            }
        }
    }
    Ok(format!(
        "{} markers in order, at lines {}",
        markers.len(),
        at.iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

/// RFC-0.57-007 Amendment 2 criterion 13: the `expect_last` judge. `spec` is `"<A> => <B>"`: **of the lines that end with `A`, the last must contain `B`**,
/// and there must be at least one. A display that publishes its state twice is judged by what it said last.
pub fn judge_last(text: &str, spec: &str) -> Result<String, String> {
    let Some((a, b)) = spec.split_once(" => ") else {
        return Err(format!(
            "bad expect_last `{spec}`: expected `<line ends with> => <the last such line contains>`"
        ));
    };
    if a.trim().is_empty() || b.trim().is_empty() {
        return Err(format!(
            "bad expect_last `{spec}`: both sides must be non-empty"
        ));
    }
    let mut last: Option<(usize, &str)> = None;
    let mut n = 0usize;
    for (i, line) in text.lines().enumerate() {
        if line.trim_end().ends_with(a) {
            last = Some((i + 1, line));
            n += 1;
        }
    }
    match last {
        None => Err(format!(
            "no line ends with `{a}`: a run that never said it has shown nothing"
        )),
        Some((l, line)) if line.contains(b) => Ok(format!(
            "{n} line(s) end with it; the last, line {l}, reads `{}`",
            line.trim()
        )),
        Some((l, line)) => Err(format!(
            "the last line ending with `{a}` is line {l}, `{}`, and it does not contain `{b}`",
            line.trim()
        )),
    }
}

fn parse_bool(v: &str) -> Result<bool, String> {
    match v.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(format!("expected true or false, got {other:?}")),
    }
}

/// One entry of `discover_negative_categories`'s derived list.
pub struct CategoryInfo {
    pub name: String,
    pub release_gated: bool,
    pub not_gated_reason: Option<String>,
}

/// RFC-0.29-001 D1/§6: the authority for "the negative-test categories" is
/// `tests/qemu/profiles/*.toml` itself, not any of the five lists the RFC
/// found disagreeing (this project's own `NEG_CATEGORIES`, `ci.yml`'s
/// matrix, two `KNOWN_*` constants, and a stale doc-comment). Every profile
/// is a negative-test category, and every profile is run by this module's
/// single-QEMU `run_profile` (RFC-0.57-009: the one profile that needed a
/// different runner is gone, and with it the key that excluded it).
///
/// Every profile is included, gated or not (D5): one with
/// `release_gated = false` is swept in like any other category,
/// distinguished only by that field — the derivation does not special-
/// case anything by name.
pub fn discover_negative_categories() -> Result<Vec<CategoryInfo>, String> {
    discover_negative_categories_at(Path::new("."))
}

/// `root` is `.` for the real invocation (`cargo xtask` always runs from
/// the workspace root); tests pass an absolute path computed from
/// `CARGO_MANIFEST_DIR` instead, since `cargo test` runs test binaries
/// with the crate's own directory as the working directory, not the
/// workspace's (same reasoning as `callsite_audit`'s `test_workspace_root`).
pub fn discover_negative_categories_at(root: &Path) -> Result<Vec<CategoryInfo>, String> {
    let dir = root.join("tests/qemu/profiles");
    let entries = fs::read_dir(&dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;

    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("toml") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names.sort();

    let mut out = Vec::new();
    for name in names {
        let p = load_profile(root, &name)?;
        out.push(CategoryInfo {
            name,
            release_gated: p.release_gated,
            not_gated_reason: p.not_gated_reason,
        });
    }
    Ok(out)
}

/// Did the kernel say that `init` did not exit cleanly? Forbidden in every tier's log.
fn judge_init_finished(log: &str) -> Result<(), String> {
    if log.contains(crate::boot_loop::INIT_DID_NOT_EXIT) {
        Err("FORBIDDEN: the kernel says `init` did not exit cleanly".into())
    } else {
        Ok(())
    }
}

fn unquote(s: &str) -> String {
    let t = s.trim();
    if (t.starts_with('"') && t.ends_with('"') && t.len() >= 2)
        || (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2)
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

/// The result of reading a (possibly partial) array value.
enum Scan {
    /// The array closed; the items, in order.
    Done(Vec<String>),
    /// The text ended outside a string with no closing `]`: more lines may follow.
    Incomplete,
    /// The text cannot be read as an array of strings: what is wrong, and the
    /// byte offset it is at.
    Bad(&'static str, usize),
}

/// Read a TOML-style array of strings: `["a", 'b', ...]`, across any number of
/// lines (`s` holds them joined with `\n`).
///
/// Supported, deliberately little: basic strings with the escapes `\"` and `\\`,
/// literal `'...'` strings, `#` comments outside strings, a trailing comma.
/// Everything else — a bare word, an unknown escape, a string that runs to the
/// end of its line, an empty marker (which matches every output), a missing
/// comma, text after the `]` — is [`Scan::Bad`]. Not a TOML parser; the profile
/// schema needs no more than this.
fn scan_array(s: &str) -> Scan {
    let b = s.as_bytes();
    debug_assert_eq!(b.first(), Some(&b'['));
    let mut i = 1;
    let mut items: Vec<String> = Vec::new();
    let mut want_item = true; // false after an item: a comma or `]` must follow
    while i < b.len() {
        match b[i] {
            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
            b'#' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b',' => {
                if want_item {
                    return Scan::Bad("a comma with no marker before it", i);
                }
                want_item = true;
                i += 1;
            }
            b']' => {
                // Only whitespace or a comment may follow the closing bracket.
                let mut j = i + 1;
                while j < b.len() {
                    match b[j] {
                        b' ' | b'\t' | b'\r' | b'\n' => j += 1,
                        b'#' => {
                            while j < b.len() && b[j] != b'\n' {
                                j += 1;
                            }
                        }
                        _ => return Scan::Bad("text after the closing `]`", j),
                    }
                }
                return Scan::Done(items);
            }
            q @ (b'"' | b'\'') => {
                if !want_item {
                    return Scan::Bad("expected a comma between two markers", i);
                }
                let start = i;
                i += 1;
                let mut item: Vec<u8> = Vec::new();
                loop {
                    match b.get(i) {
                        None | Some(b'\n') => return Scan::Bad("unterminated string", start),
                        Some(&c) if c == q => {
                            i += 1;
                            break;
                        }
                        Some(b'\\') if q == b'"' => match b.get(i + 1) {
                            Some(b'"') => {
                                item.push(b'"');
                                i += 2;
                            }
                            Some(b'\\') => {
                                item.push(b'\\');
                                i += 2;
                            }
                            _ => {
                                return Scan::Bad(
                                    "unsupported escape (only \\\" and \\\\ are carried)",
                                    i,
                                );
                            }
                        },
                        Some(&c) => {
                            item.push(c);
                            i += 1;
                        }
                    }
                }
                if item.is_empty() {
                    return Scan::Bad("an empty marker matches every output", start);
                }
                // The bytes came from a `&str` and only whole ASCII escapes were
                // substituted, so this is valid UTF-8.
                items.push(String::from_utf8(item).expect("utf-8 preserved"));
                want_item = false;
            }
            _ => return Scan::Bad("expected a quoted string", i),
        }
    }
    Scan::Incomplete
}

/// The items of the array a key holds, or the reason the profile is refused.
fn array_items(path: &Path, key: &str, idx: usize, v: &str) -> Result<Vec<String>, String> {
    if !v.starts_with('[') {
        return Err(format!(
            "{}: `{key}` (line {}): expected an array `[...]`",
            path.display(),
            idx + 1
        ));
    }
    match scan_array(v) {
        Scan::Done(items) => Ok(items),
        Scan::Bad(msg, at) => Err(format!(
            "{}: `{key}` (line {}): {msg}",
            path.display(),
            idx + 1 + v[..at].matches('\n').count()
        )),
        Scan::Incomplete => Err(format!(
            "{}: `{key}` (line {}): the array is never closed",
            path.display(),
            idx + 1
        )),
    }
}

#[cfg(test)]
mod forbidden_tests {
    use super::*;
    use crate::boot_loop::INIT_DID_NOT_EXIT;

    /// The words the kernel prints are not a test's (RFC-0.57-002 Amendment 8, criterion 26): nothing here can be mistaken for, or matched as, a marker.
    #[test]
    fn the_line_the_kernel_prints_is_not_a_test_marker() {
        assert!(!INIT_DID_NOT_EXIT.contains("TEST:"));
        assert!(!INIT_DID_NOT_EXIT.contains("PASS") && !INIT_DID_NOT_EXIT.contains("FAIL"));
    }

    #[test]
    fn a_log_that_carries_the_line_fails_and_one_that_does_not_passes() {
        let log = format!("a\n{INIT_DID_NOT_EXIT}\nb\n");
        assert!(judge_init_finished(&log).is_err());
        assert!(judge_init_finished("a\nTEST:M7:PASS\nb\n").is_ok());
        // the words it replaced are no longer what is looked for: a log with only the old marker is not one the new check reads
        assert!(judge_init_finished("TEST:M7:FAIL (init did not exit cleanly)").is_ok());
    }
}

/// RFC-0.57-002 Amendment 8, criterion 29: `qemu-run` and `qemu-negative` build before the boot unless the argument says not to.
#[cfg(test)]
mod build_before_boot_tests {
    use super::*;

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_default_is_to_build_and_only_the_argument_says_not_to() {
        assert_eq!(profile_and_build(&a(&["store"])), (Some("store"), true));
        assert_eq!(
            profile_and_build(&a(&["--profile", "store"])),
            (Some("store"), true)
        );
        assert_eq!(
            profile_and_build(&a(&["store", "--no-build"])),
            (Some("store"), false)
        );
        assert_eq!(
            profile_and_build(&a(&["--no-build", "--profile", "store"])),
            (Some("store"), false)
        );
        assert_eq!(
            profile_and_build(&a(&["--profile", "store", "--no-build"])),
            (Some("store"), false)
        );
        // nothing about the tree or its files decides it: no argument, builds
        assert_eq!(profile_and_build(&a(&[])), (None, true));
        assert_eq!(profile_and_build(&a(&["--no-build"])), (None, false));
    }

    #[test]
    fn cmd_qemu_run_builds_in_the_one_place_and_only_when_asked_to() {
        // The source says it: `build_all()` is called from `cmd_qemu_run` under `if build`, and nowhere on the path `--no-build` takes.
        let src = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/qemu_run.rs"),
        )
        .unwrap();
        let body = &src[src.find("pub fn cmd_qemu_run(").unwrap()..];
        let body = &body[..body.find("\n}\n").unwrap()];
        assert!(
            body.contains("if build {") && body.contains("build_all()"),
            "{body}"
        );
        assert!(body.find("if build {").unwrap() < body.find("run_profile(&profile)").unwrap());
    }
}

/// RFC-0.57-007 criterion 1 and 4: the forbidden list can fail, and no profile requires one of its statements.
#[cfg(test)]
mod forbidden_everywhere_tests {
    use super::*;

    #[test]
    fn each_statement_is_caught_in_a_log_that_carries_it_and_a_clean_log_passes() {
        let clean = "M6: reached; the store was read and boot control was handed over to bootctl\nTEST:M7:PASS\n[STATE][Ok] Boot status\n";
        assert!(judge_forbidden_everywhere(clean).is_ok());
        for needle in FORBIDDEN_EVERYWHERE {
            let log = format!("{clean}init: {needle}\nTEST:M8:PASS\n");
            let e = judge_forbidden_everywhere(&log).unwrap_err();
            assert!(e.contains(needle) && e.contains("line 4"), "{needle}: {e}");
        }
    }

    #[test]
    fn the_list_has_no_empty_or_duplicate_entry() {
        let mut seen = std::collections::BTreeSet::new();
        for n in FORBIDDEN_EVERYWHERE {
            assert!(!n.trim().is_empty());
            assert!(seen.insert(*n), "duplicate {n}");
        }
    }

    /// A profile that *required* a forbidden statement could never pass, and one that required a substring of it would hold the statement in place.
    #[test]
    fn no_profile_requires_a_statement_the_list_forbids() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = root.join("tests/qemu/profiles");
        let mut checked = 0;
        for e in fs::read_dir(&dir).unwrap().flatten() {
            let path = e.path();
            if path.extension().is_none_or(|x| x != "toml") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            let p = load_profile(&root, &name).unwrap_or_else(|e| panic!("{name}: {e}"));
            for m in &p.expected_markers {
                for f in FORBIDDEN_EVERYWHERE {
                    assert!(
                        !m.contains(f),
                        "{name} requires `{m}`, which contains the forbidden `{f}`"
                    );
                }
            }
            checked += 1;
        }
        assert!(checked > 30, "read {checked} profiles");
    }
}

/// RFC-0.33-004 D6 / E-057: the profile reader respects quoting. Each test loads a
/// real file through `load_profile`, so it exercises the reader as `qemu-negative`
/// does, not a helper beside it.
#[cfg(test)]
mod array_reader_tests {
    use super::*;

    fn load(body: &str) -> Result<Profile, String> {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("qemu_run_array_{}_{n}", std::process::id()));
        let profiles = dir.join("tests/qemu/profiles");
        fs::create_dir_all(&profiles).unwrap();
        fs::write(profiles.join("p.toml"), format!("name = \"p\"\n{body}")).unwrap();
        let r = load_profile(&dir, "p");
        fs::remove_dir_all(&dir).ok();
        r
    }

    fn markers(body: &str) -> Vec<String> {
        load(body).expect("loads").expected_markers
    }

    /// RFC-0.54-001: a staged disk is named by case. A misspelt one is refused when the profile loads, and a staged profile's QEMU
    /// command line is the unstaged one's: staging writes the image and adds no argument.
    #[test]
    fn a_staged_disk_is_a_known_case_and_adds_nothing_to_the_command_line() {
        let why = load("staged_disk = \"uncommited-tail\"\n")
            .err()
            .expect("refused");
        assert!(why.contains("is not a case"), "{why}");
        let plain = load("").expect("loads");
        let staged = load("staged_disk = \"uncommitted-tail\"\n").expect("loads");
        assert_eq!(staged.staged_disk.as_deref(), Some("uncommitted-tail"));
        assert_eq!(plain.staged_disk, None);
        assert_eq!(base_argv(&plain, "k", "d"), base_argv(&staged, "k", "d"));
    }

    /// E-014's originally-filed instance and E-057's bracket half: a `]` inside a
    /// marker string is part of the marker. (This test used to assert the *bug*,
    /// "still live"; it now asserts the fix.)
    #[test]
    fn a_bracket_inside_a_marker_is_part_of_the_marker() {
        let m = markers(
            "expected_markers = [\n    \"[INTENT] marker one\",\n    \"marker two\",\n    \"marker three\",\n]\n",
        );
        assert_eq!(m, ["[INTENT] marker one", "marker two", "marker three"]);
    }

    /// E-057's comma half: `health-fail.toml` had to split one printed line in two.
    #[test]
    fn a_comma_inside_a_marker_is_part_of_the_marker() {
        let m = markers("expected_markers = [\"one, two\", \"three\"]\n");
        assert_eq!(m, ["one, two", "three"]);
    }

    #[test]
    fn both_at_once_on_one_line_and_across_lines() {
        assert_eq!(
            markers("expected_markers = [\"[A] x, y ]\", \"z\"]\n"),
            ["[A] x, y ]", "z"]
        );
        assert_eq!(
            markers("expected_markers = [\n  \"[A] x, y ]\",\n  \"z\",\n]\n"),
            ["[A] x, y ]", "z"]
        );
    }

    #[test]
    fn a_comment_inside_an_array_is_not_a_marker() {
        let m = markers(
            "expected_markers = [\n  # a note, with a comma and a ] bracket\n  \"a\", # trailing, note ]\n  \"b\",\n]\n",
        );
        assert_eq!(m, ["a", "b"]);
    }

    #[test]
    fn a_hash_inside_a_string_is_not_a_comment() {
        assert_eq!(markers("expected_markers = [\"a # b\"]\n"), ["a # b"]);
    }

    #[test]
    fn escaped_quote_and_backslash_are_carried() {
        assert_eq!(
            markers("expected_markers = [\"say \\\"hi\\\" and \\\\ done\"]\n"),
            [r#"say "hi" and \ done"#]
        );
    }

    #[test]
    fn single_quoted_literal_strings_are_carried_verbatim() {
        assert_eq!(
            markers("expected_markers = ['a, \"b\" ]']\n"),
            ["a, \"b\" ]"]
        );
    }

    #[test]
    fn a_trailing_comma_and_an_empty_array_are_fine() {
        assert_eq!(markers("expected_markers = [\"a\",]\n"), ["a"]);
        assert!(
            load("expected_markers = []\nrelease_gated = false\nnot_gated_reason = \"x\"\n")
                .unwrap()
                .expected_markers
                .is_empty()
        );
    }

    /// **RFC-0.50-003 D5, verified and not assumed:** adding `pre_blk_args` changed no existing command line. For every committed
    /// profile with a recorded `qemu-command.txt`, the pure argv builder reproduces that file **byte for byte** (a profile that ends
    /// by machine reset appends `-no-reboot -qmp ...` after the builder's output, so for those the record must *start with* it).
    /// Moving the blk `-device` after `extra_args` instead -- the tidier-looking fix -- would fail this for every profile.
    #[test]
    fn every_existing_command_line_is_byte_identical_after_pre_blk_args() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut checked = 0;
        for entry in fs::read_dir(root.join("tests/qemu/profiles"))
            .unwrap()
            .flatten()
        {
            let path = entry.path();
            let Some(name) = path.file_stem().map(|s| s.to_string_lossy().to_string()) else {
                continue;
            };
            if path.extension().is_none_or(|e| e != "toml") || name == "README" {
                continue;
            }
            let p = load_profile(&root, &name).unwrap();
            let rec = root
                .join("tests/qemu/artifacts")
                .join(&name)
                .join("qemu-command.txt");
            let Ok(recorded) = fs::read_to_string(&rec) else {
                continue;
            };
            if !p.pre_blk_args.is_empty() {
                continue; // a profile that sets the new field is, by definition, not an old command line
            }
            let kernel = p.kernel.to_string_lossy().to_string();
            let disk = p.disk.to_string_lossy().to_string();
            let built = base_argv(
                &p,
                &kernel,
                &format!("file={disk},format=raw,if=none,id=hd0"),
            )
            .join(" ");
            if p.expect_shutdown.is_none() {
                assert_eq!(recorded, built, "{name}: the command line changed");
            } else {
                assert!(
                    recorded.starts_with(&built),
                    "{name}: the command line changed"
                );
            }
            checked += 1;
        }
        assert!(
            checked >= 20,
            "only {checked} recorded profiles were compared: the test is not looking at the tree"
        );
    }

    #[test]
    fn pre_blk_args_land_between_the_kernel_and_the_blk_device_and_extra_args_stay_after_it() {
        let mut p = Profile::smoke("m8", "x");
        p.pre_blk_args = vec![
            "-netdev".into(),
            "user,id=n0".into(),
            "-device".into(),
            "virtio-net-device,netdev=n0".into(),
        ];
        p.extra_args = vec!["-d".into(), "trace:a".into()];
        let argv = base_argv(&p, "K", "D").join(" ");
        let at = |needle: &str| {
            argv.find(needle)
                .unwrap_or_else(|| panic!("{needle} missing in {argv}"))
        };
        assert!(
            at("-kernel K") < at("virtio-net-device") && at("virtio-net-device") < at("-drive D")
        );
        assert!(
            at("-drive D") < at("virtio-blk-device") && at("virtio-blk-device") < at("-d trace:a")
        );
    }

    #[test]
    fn extra_args_use_the_same_reader() {
        let p = load("expected_markers = [\"a\"]\nextra_args = [\"-d\", \"trace:a,b\"]\n").unwrap();
        assert_eq!(p.extra_args, ["-d", "trace:a,b"]);
    }

    // ── What the reader cannot carry is refused, not silently reshaped ────────

    fn refused(body: &str, needle: &str) {
        let e = load(body).expect_err("should be refused");
        assert!(
            e.contains(needle),
            "the refusal should mention {needle:?}: {e}"
        );
        assert!(
            e.contains("expected_markers") || e.contains("extra_args"),
            "{e}"
        );
    }

    #[test]
    fn an_unterminated_string_is_refused_naming_the_line() {
        refused(
            "expected_markers = [\n  \"a\",\n  \"b,\n]\n",
            "unterminated string",
        );
    }

    #[test]
    fn an_unterminated_array_is_refused() {
        refused("expected_markers = [\n  \"a\",\n", "never closed");
    }

    #[test]
    fn a_bare_word_is_refused() {
        refused("expected_markers = [a, b]\n", "quoted string");
    }

    #[test]
    fn an_unsupported_escape_is_refused() {
        refused("expected_markers = [\"a\\qb\"]\n", "escape");
    }

    #[test]
    fn an_empty_marker_is_refused_because_it_matches_everything() {
        refused("expected_markers = [\"\"]\n", "empty");
    }

    #[test]
    fn text_after_the_closing_bracket_is_refused() {
        refused("expected_markers = [\"a\"] junk\n", "after the closing");
    }

    #[test]
    fn a_missing_comma_between_two_markers_is_refused() {
        refused("expected_markers = [\"a\" \"b\"]\n", "comma");
    }

    /// The committed profiles all still load, and `health-fail`'s marker is the
    /// printed line whole, comma and all — the workaround is gone.
    /// RFC-0.57-012 Part 2 (CHECK-009): a profile that expects nothing is *nothing*, and every committed profile expects something. The runner used to
    /// end such a run with `PASS (placeholder)`.
    #[test]
    fn a_profile_that_expects_nothing_is_recognised_and_no_committed_profile_is_one() {
        let mut p = Profile::smoke("m1", "x");
        assert!(
            !p.expects_nothing(),
            "the control: a smoke profile expects its marker"
        );
        p.expected_markers.clear();
        p.expect_order.clear();
        assert!(p.expects_nothing(), "no marker and no order");
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut n = 0;
        for e in fs::read_dir(root.join("tests/qemu/profiles"))
            .unwrap()
            .flatten()
        {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("toml") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let prof = load_profile(&root, &name).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(!prof.expects_nothing(), "{name} expects nothing");
            n += 1;
        }
        assert!(n > 20, "only {n} profiles were read");
    }

    /// Each thing a profile can ask for makes it not empty (so a run of it is judged on something).
    #[test]
    fn a_profile_that_asks_for_each_thing_is_not_empty() {
        let empty = || {
            let mut p = Profile::smoke("m1", "x");
            p.expected_markers.clear();
            p.expect_order.clear();
            p
        };
        let s = || vec!["a".to_string()];
        type Make = fn(&mut Profile, Vec<String>);
        let each: [(&str, Make); 13] = [
            ("expected_markers", |p, v| p.expected_markers = v),
            ("once_markers", |p, v| p.once_markers = v),
            ("expect_image_set_digest", |p, v| {
                p.expect_image_set_digest = v
            }),
            ("expect_chain_head", |p, v| p.expect_chain_head = v),
            ("expect_echoed", |p, v| p.expect_echoed = v),
            ("expect_accounted", |p, v| p.expect_accounted = v),
            ("expect_observed", |p, v| p.expect_observed = v),
            ("expect_between", |p, v| p.expect_between = v),
            ("expect_scoped", |p, v| p.expect_scoped = v),
            ("expect_equal", |p, v| p.expect_equal = v),
            ("expect_absent", |p, v| p.expect_absent = v),
            ("expect_steady", |p, v| p.expect_steady = v),
            ("expect_order", |p, v| p.expect_order = v),
        ];
        assert!(empty().expects_nothing());
        for (name, set) in each {
            let mut p = empty();
            set(&mut p, s());
            assert!(!p.expects_nothing(), "{name} is not counted");
        }
        let mut p = empty();
        p.expect_last = vec!["a => b".to_string()];
        assert!(!p.expects_nothing(), "expect_last is not counted");
    }

    #[test]
    fn every_committed_profile_loads_and_health_fail_has_its_line_whole() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut n = 0;
        for e in fs::read_dir(root.join("tests/qemu/profiles"))
            .unwrap()
            .flatten()
        {
            let file = e.file_name().to_string_lossy().to_string();
            let Some(name) = file.strip_suffix(".toml") else {
                continue; // the directory's README
            };
            load_profile(&root, name).unwrap_or_else(|err| panic!("{name}: {err}"));
            n += 1;
        }
        assert!(n >= 14, "expected the committed profiles, found {n}");
        let hf = load_profile(&root, "health-fail").unwrap();
        assert!(
            hf.expected_markers.iter().any(|m| m
                == "bootctl: health FAILED on the last confirmed slot; no fallback, not resetting"),
            "{:?}",
            hf.expected_markers
        );
    }
}

#[cfg(test)]
mod discover_tests {
    use super::*;

    /// `cargo test` runs test binaries with the crate's own directory as
    /// the working directory, not the workspace root the real `cargo
    /// xtask` invocation always uses.
    fn test_workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn scratch_root(tag: &str, profile: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("fjell-qemu-run-{tag}-{}", std::process::id()));
        let dir = root.join("tests/qemu/profiles");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("p.toml"), profile).unwrap();
        root
    }

    #[test]
    fn expect_boots_loads_from_the_real_profile_and_is_absent_elsewhere() {
        let root = test_workspace_root();
        let p = load_profile(&root, "reboot-again").expect("reboot-again loads");
        assert_eq!(p.expect_boots, Some(2));
        assert_eq!(p.boot_banner.as_deref(), Some("sched: started"));
        assert!(p.expect_shutdown.is_none(), "the two are exclusive");
        let r = load_profile(&root, "reboot").expect("reboot loads");
        assert_eq!(r.expect_boots, None);
        assert!(r.expect_shutdown.is_some());
    }

    #[test]
    fn expect_boots_is_refused_without_a_banner_or_alongside_expect_shutdown() {
        let no_banner = scratch_root("nb", "name = \"p\"\nexpect_boots = 2\n");
        let e = load_profile(&no_banner, "p").err().expect("refused");
        assert!(e.contains("boot_banner"), "{e}");
        let zero = scratch_root("z", "name = \"p\"\nexpect_boots = 0\nboot_banner = \"b\"\n");
        assert!(load_profile(&zero, "p").is_err());
        let both = scratch_root(
            "both",
            "name = \"p\"\nexpect_boots = 2\nboot_banner = \"b\"\nexpect_shutdown = \"guest-reset\"\n",
        );
        let e = load_profile(&both, "p").err().expect("refused");
        assert!(e.contains("-no-reboot"), "{e}");
        // Control: the same profile without the conflict loads.
        let ok = scratch_root(
            "ok",
            "name = \"p\"\nexpect_boots = 2\nboot_banner = \"b\"\n",
        );
        assert!(load_profile(&ok, "p").is_ok());
    }

    #[test]
    fn a_profile_that_ends_by_machine_reset_is_recognised_and_others_are_not() {
        let root = test_workspace_root();
        // `reboot` sets `expect_shutdown`, so it ends by the machine's own reset.
        assert!(profile_ends_by_machine_shutdown(&root, "reboot"));
        // Controls: profiles that wait out their timeout, and one that does not exist.
        assert!(!profile_ends_by_machine_shutdown(&root, "semantic"));
        assert!(!profile_ends_by_machine_shutdown(&root, "health-fail"));
        assert!(!profile_ends_by_machine_shutdown(&root, "no-such-profile"));
    }

    #[test]
    fn discover_negative_categories_includes_every_profile_and_the_store_tiers_gated() {
        let cats = discover_negative_categories_at(&test_workspace_root())
            .expect("discover should succeed against the real tree");
        let names: Vec<&str> = cats.iter().map(|c| c.name.as_str()).collect();
        // Every profile TOML is a category: a count read from the directory, not a number written here.
        let tomls = fs::read_dir(test_workspace_root().join("tests/qemu/profiles"))
            .expect("the profile directory")
            .filter(|e| {
                e.as_ref()
                    .is_ok_and(|e| e.path().extension().and_then(|x| x.to_str()) == Some("toml"))
            })
            .count();
        assert!(tomls > 0, "a count over no profiles proves nothing");
        assert_eq!(names.len(), tomls);
        assert!(names.contains(&"upgrade"));
        // RFC-0.54-001 R15: all three can fail, so all three block a release.
        for name in ["store", "store-tail", "store-refused"] {
            let c = cats.iter().find(|c| c.name == name).expect(name);
            assert!(c.release_gated && c.not_gated_reason.is_none(), "{name}");
        }
    }

    /// E-040's neighbour, found while accounting for three untracked
    /// directories left by ungated smoke milestones: the summary files must
    /// not appear for a profile that is neither gated nor already recorded,
    /// or every ungated run leaks three untracked files that only a human
    /// deleting them can clear.
    #[test]
    fn summary_files_are_written_only_for_a_profile_that_writes_them() {
        let base = std::env::temp_dir().join(format!("qemu_art_test_{}", std::process::id()));
        fs::remove_dir_all(&base).ok();

        let fresh = base.join("ungated");
        fs::create_dir_all(&fresh).unwrap();
        let ungated = ArtifactDir {
            path: fresh.clone(),
            writes_summaries: false,
        };
        ungated.write_summary("result-summary.txt", b"FAIL\n");
        assert!(
            !fresh.join("result-summary.txt").exists(),
            "an ungated run must leave no summary file behind"
        );

        let gated = base.join("gated");
        fs::create_dir_all(&gated).unwrap();
        let tracked = ArtifactDir {
            path: gated.clone(),
            writes_summaries: true,
        };
        tracked.write_summary("result-summary.txt", b"PASS\n");
        assert_eq!(
            fs::read_to_string(gated.join("result-summary.txt")).unwrap(),
            "PASS\n"
        );

        fs::remove_dir_all(&base).ok();
    }

    /// **E-135, the defect itself.** A newly gated profile has no `expected-markers.txt` yet, and under the old rule that made it
    /// unable to write its first copy. A release-gated profile writes in a directory with nothing in it.
    #[test]
    fn a_newly_gated_profile_writes_its_first_summaries() {
        let name = format!("_qemu_art_newly_gated_{}", std::process::id());
        let dir = PathBuf::from("tests/qemu/artifacts").join(&name);
        fs::remove_dir_all(&dir).ok();
        assert!(!dir.join("expected-markers.txt").exists());

        let art = ArtifactDir::for_run(&name, true);
        assert!(art.writes_summaries, "a gated profile writes on its own");
        art.write_summary("expected-markers.txt", b"TEST:X:PASS");
        art.write_summary("result-summary.txt", b"PASS\n");
        assert!(dir.join("expected-markers.txt").is_file());
        assert!(dir.join("result-summary.txt").is_file());

        fs::remove_dir_all(&dir).ok();
    }

    /// The property that makes the E-040 guard hold under repetition -- and the one a directory-existence check does *not*
    /// have. The first version of that fix keyed on `dir.is_dir()`; the run that demonstrated it created the directory, so the
    /// *second* run of the same ungated milestone would have found it present and started writing. For a profile that is not
    /// gated, nothing changes with E-135: still nothing written, however often, until `expected-markers.txt` is committed.
    #[test]
    fn repeated_ungated_runs_never_start_writing_summaries() {
        let name = format!("_qemu_art_probe_{}", std::process::id());
        let dir = PathBuf::from("tests/qemu/artifacts").join(&name);
        fs::remove_dir_all(&dir).ok();

        let first = ArtifactDir::for_run(&name, false);
        assert!(!first.writes_summaries);
        first.write_summary("result-summary.txt", b"FAIL\n");

        // The directory now exists -- created by the first run -- which is
        // exactly the state a directory-existence guard would misread.
        assert!(dir.is_dir());
        let second = ArtifactDir::for_run(&name, false);
        assert!(
            !second.writes_summaries,
            "a second ungated run must still write nothing"
        );
        second.write_summary("result-summary.txt", b"FAIL\n");
        assert!(!dir.join("result-summary.txt").exists());

        // A profile that is not gated but whose summaries are already committed keeps being refreshed in place.
        fs::write(dir.join("expected-markers.txt"), b"TEST:X:PASS").unwrap();
        let third = ArtifactDir::for_run(&name, false);
        assert!(third.writes_summaries);
        third.write_summary("result-summary.txt", b"PASS\n");
        assert!(dir.join("result-summary.txt").exists());

        fs::remove_dir_all(&dir).ok();
    }

    /// `Profile::smoke` says whether `test-all` gates the milestone, so an ad-hoc `qemu-test m7` does not leave files behind.
    #[test]
    fn a_smoke_milestone_is_gated_exactly_when_test_all_runs_it() {
        for m in crate::test_all::SMOKE_PROFILES {
            let p = Profile::smoke(m, "x");
            assert!(p.release_gated, "{m} is run by test-all");
            assert!(p.not_gated_reason.is_none());
        }
        let p = Profile::smoke("m7", "x");
        assert!(!crate::test_all::SMOKE_PROFILES.contains(&"m7"));
        assert!(
            !p.release_gated,
            "m7 is accepted by qemu-test and not run by test-all"
        );
        assert!(p.not_gated_reason.is_some());
    }

    #[test]
    fn release_gated_false_without_reason_is_rejected() {
        let dir = std::env::temp_dir().join(format!("qemu_run_test_{}", std::process::id()));
        let profiles_dir = dir.join("tests/qemu/profiles");
        fs::create_dir_all(&profiles_dir).unwrap();
        fs::write(
            profiles_dir.join("bad.toml"),
            "name = \"bad\"\nexpected_markers = []\nrelease_gated = false\n",
        )
        .unwrap();
        match load_profile(&dir, "bad") {
            Err(e) => assert!(e.contains("not_gated_reason")),
            Ok(_) => panic!("release_gated=false with no reason must fail closed"),
        }
        fs::remove_dir_all(&dir).ok();
    }

    // ── RFC-0.33-001 D23: markers counted once per boot ─────────────────────

    #[test]
    fn per_boot_markers_are_refused_without_expect_boots() {
        let r = scratch_root(
            "pb1",
            "name = \"p\"\nper_boot_markers = [\"a\"]\nexpected_markers = [\"x\"]\n",
        );
        let e = load_profile(&r, "p").unwrap_err();
        assert!(
            e.contains("per_boot_markers") && e.contains("expect_boots"),
            "{e}"
        );
    }

    #[test]
    fn per_boot_markers_load_with_expect_boots_and_the_real_profile_has_a_service_level_one() {
        let r = scratch_root(
            "pb2",
            "name = \"p\"\nexpect_boots = 2\nboot_banner = \"b\"\nper_boot_markers = [\"a, b\", \"c\"]\n",
        );
        let p = load_profile(&r, "p").unwrap();
        assert_eq!(p.per_boot_markers, ["a, b", "c"]);
        // the committed tier: the device tree AND a service, per boot
        let real = load_profile(&test_workspace_root(), "reboot-again").unwrap();
        assert_eq!(real.expect_boots, Some(2));
        assert!(
            real.per_boot_markers
                .iter()
                .any(|m| m == "mm: device tree reserved")
        );
        assert!(
            real.per_boot_markers
                .iter()
                .any(|m| m == "driver-uart: ready"),
            "at least one per-boot marker must be a service's line"
        );
    }

    // ── RFC-0.39-002 R5: expect_chain_head and the shared judge ─────────────
    #[test]
    fn rfc_0_41_001_directives_are_opt_in_and_load_lists() {
        let m = Profile::smoke("m1", "x");
        assert!(m.expect_echoed.is_empty() && m.expect_accounted.is_empty());
        let r = scratch_root("ea1", "name = \"p\"\nexpected_markers = [\"a\"]\n");
        let p = load_profile(&r, "p").unwrap();
        assert!(p.expect_echoed.is_empty() && p.expect_accounted.is_empty());
        let r = scratch_root(
            "ea2",
            "name = \"p\"\nexpect_echoed = [\"src => t{} => bound\"]\nexpect_accounted = [\"burst: \"]\n",
        );
        let p = load_profile(&r, "p").unwrap();
        assert_eq!(p.expect_echoed, ["src => t{} => bound"]);
        assert_eq!(p.expect_accounted, ["burst: "]);
    }

    #[test]
    fn expect_observed_is_opt_in_and_loads_a_list() {
        assert!(Profile::smoke("m1", "x").expect_observed.is_empty());
        let r = scratch_root("eo1", "name = \"p\"\nexpected_markers = [\"a\"]\n");
        assert!(load_profile(&r, "p").unwrap().expect_observed.is_empty());
        let r = scratch_root("eo2", "name = \"p\"\nexpect_observed = [\"b => e => w\"]\n");
        assert_eq!(
            load_profile(&r, "p").unwrap().expect_observed,
            ["b => e => w"]
        );
    }

    #[test]
    fn expect_between_is_opt_in_and_loads_a_list() {
        assert!(Profile::smoke("m1", "x").expect_between.is_empty());
        let r = scratch_root(
            "eb1",
            "name = \"p\"\nexpect_between = [\"b => e => p => a\"]\n",
        );
        assert_eq!(
            load_profile(&r, "p").unwrap().expect_between,
            ["b => e => p => a"]
        );
    }

    // ── 0.44 small item E: judge_equal_digests ───────────────────────────────────

    const EQ_SPEC: &str =
        "attestd: record digest sha256: => diagnosticsd: last_attestation sha256:";

    fn hex(c: char) -> String {
        std::iter::repeat(c).take(64).collect()
    }

    fn eq_log(a: Option<&str>, b: Option<&str>) -> String {
        let mut t = String::from("noise\n");
        if let Some(a) = a {
            t.push_str(&format!("attestd: record digest sha256:{a}\n"));
        }
        t.push_str("middle line\n");
        if let Some(b) = b {
            t.push_str(&format!("diagnosticsd: last_attestation sha256:{b}\n"));
        }
        t
    }

    #[test]
    fn equal_digests_pass() {
        let d = hex('a');
        let note = judge_equal_digests(&eq_log(Some(&d), Some(&d)), EQ_SPEC).unwrap();
        assert!(
            note.contains("1 `diagnosticsd: last_attestation sha256:…` line(s) equal"),
            "{note}"
        );
    }

    /// The three reds the handoff asks for.
    #[test]
    fn digests_that_differ_fail() {
        let e =
            judge_equal_digests(&eq_log(Some(&hex('a')), Some(&hex('b'))), EQ_SPEC).unwrap_err();
        assert!(e.contains("DIFFERENT digests"), "{e}");
        assert!(e.contains(&hex('a')) && e.contains(&hex('b')), "{e}");
    }

    #[test]
    fn a_missing_producer_line_fails_rather_than_passing_vacuously() {
        let e = judge_equal_digests(&eq_log(None, Some(&hex('b'))), EQ_SPEC).unwrap_err();
        // named as ABSENCE (the cause), not as "B before any A" (the symptom)
        assert!(
            e.contains("no line contains `attestd: record digest sha256:`"),
            "{e}"
        );
        // and with NEITHER side present at all
        let e = judge_equal_digests("just noise\n", EQ_SPEC).unwrap_err();
        assert!(
            e.contains("no line contains `attestd: record digest sha256:`"),
            "{e}"
        );
    }

    /// Both present, but the consumer printed first: nothing for it to equal at that point.
    #[test]
    fn a_consumer_line_before_the_producers_fails() {
        let log = format!(
            "diagnosticsd: last_attestation sha256:{}\nattestd: record digest sha256:{}\n",
            hex('a'),
            hex('a')
        );
        let e = judge_equal_digests(&log, EQ_SPEC).unwrap_err();
        assert!(e.contains("before any"), "{e}");
    }

    #[test]
    fn a_missing_consumer_line_fails_rather_than_passing_vacuously() {
        let e = judge_equal_digests(&eq_log(Some(&hex('a')), None), EQ_SPEC).unwrap_err();
        assert!(
            e.contains("no line contains `diagnosticsd: last_attestation sha256:`"),
            "{e}"
        );
    }

    #[test]
    fn malformed_zero_and_overlong_values_fail() {
        // short
        let e = judge_equal_digests(&eq_log(Some(&hex('a')), Some("abcd")), EQ_SPEC).unwrap_err();
        assert!(e.contains("carries 4 hex digits"), "{e}");
        // 65 hex digits: the value is not 64
        let long = format!("{}f", hex('a'));
        assert!(judge_equal_digests(&eq_log(Some(&hex('a')), Some(&long)), EQ_SPEC).is_err());
        // all zeros on both sides: "equal", and exactly E-076's failure
        let z = "0".repeat(64);
        let e = judge_equal_digests(&eq_log(Some(&z), Some(&z)), EQ_SPEC).unwrap_err();
        assert!(e.contains("all-zero"), "{e}");
        // a prefix with nothing after it
        assert!(judge_equal_digests(&eq_log(Some(&hex('a')), Some("")), EQ_SPEC).is_err());
    }

    /// The consumer reports the latest thing the producer printed: a second record
    /// supersedes the first, and a consumer line that matches only the OLD one is stale.
    #[test]
    fn the_consumer_must_equal_the_most_recent_producer_line_before_it() {
        let (a1, a2) = (hex('1'), hex('2'));
        let log = format!(
            "attestd: record digest sha256:{a1}\nattestd: record digest sha256:{a2}\n\
             diagnosticsd: last_attestation sha256:{a2}\n"
        );
        assert!(judge_equal_digests(&log, EQ_SPEC).is_ok());
        let stale = log.replace(
            &format!("last_attestation sha256:{a2}"),
            &format!("last_attestation sha256:{a1}"),
        );
        assert!(
            judge_equal_digests(&stale, EQ_SPEC)
                .unwrap_err()
                .contains("DIFFERENT")
        );
    }

    #[test]
    fn a_bad_spec_is_an_error_not_a_pass() {
        for bad in ["only one prefix", " => b", "a => ", "same => same"] {
            assert!(
                judge_equal_digests("a\nb\n", bad)
                    .unwrap_err()
                    .contains("bad expect_equal"),
                "{bad}"
            );
        }
    }

    // ── RFC-0.57-007 Amendment 2: expect_order and expect_last ──────────────────

    const LOG: &str = "a: first\n[STATE][Unknown] Boot status\nbootctl: health passed\n[STATE][Ok] Boot status\nTEST:M7:PASS\n";

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn judge_order_accepts_the_right_order_and_names_the_lines() {
        let n = judge_order(
            LOG,
            &v(&[
                "[STATE][Unknown] Boot status",
                "bootctl: health passed",
                "[STATE][Ok] Boot status",
            ]),
        )
        .unwrap();
        assert!(n.contains("lines 2, 3, 4"), "{n}");
    }

    /// The failure it exists for: all three printed, in the wrong order (the display said Ok before the check).
    #[test]
    fn judge_order_refuses_all_present_but_in_the_wrong_order() {
        let wrong = "[STATE][Ok] Boot status\nbootctl: health passed\n";
        let e = judge_order(
            wrong,
            &v(&["[STATE][Unknown] Boot status", "bootctl: health passed"]),
        )
        .unwrap_err();
        assert!(e.contains("not printed"), "{e}");
        let swapped = "bootctl: health passed\n[STATE][Unknown] Boot status\n";
        let e = judge_order(
            swapped,
            &v(&["[STATE][Unknown] Boot status", "bootctl: health passed"]),
        )
        .unwrap_err();
        assert!(e.contains("the order is wrong"), "{e}");
    }

    #[test]
    fn judge_order_refuses_an_empty_marker() {
        assert!(judge_order(LOG, &v(&[" "])).is_err());
    }

    #[test]
    fn judge_last_is_judged_by_the_last_line_and_nothing_earlier() {
        let spec = "Boot status => [STATE][Ok] Boot status";
        assert!(judge_last(LOG, spec).is_ok());
        // An earlier Ok does not save a display whose last word is Failed.
        let log = "[STATE][Ok] Boot status\n[STATE][Failed] Boot status\n";
        let e = judge_last(log, spec).unwrap_err();
        assert!(e.contains("[STATE][Failed] Boot status"), "{e}");
        // An earlier Failed does not damn a display whose last word is Ok.
        assert!(
            judge_last(
                "[STATE][Failed] Boot status\n[STATE][Ok] Boot status\n",
                spec
            )
            .is_ok()
        );
        assert!(
            judge_last("nothing here\n", spec).is_err(),
            "no line at all is not a pass"
        );
        assert!(judge_last(LOG, "no separator").is_err());
    }

    // ── RFC-0.51-001 N1: expect_steady ────────────────────────────────────────
    const CYCLES: &str = "kernel: bounded spawn by task#4: 0 live children before, 1 of 2 after; allocator free frames 30573\nnoise\nkernel: bounded spawn by task#4: 0 live children before, 1 of 2 after; allocator free frames 30573\nkernel: bounded spawn by task#4: 0 live children before, 1 of 2 after; allocator free frames 30573\n";
    const SPEC: &str = "kernel: bounded spawn by => allocator free frames ";

    #[test]
    fn judge_steady_accepts_equal_counts_across_cycles() {
        assert_eq!(
            judge_steady(CYCLES, SPEC).unwrap(),
            "3 lines, every one 30573"
        );
    }

    /// A leak of one frame per cycle is exactly what it exists to see: the count moves.
    #[test]
    fn judge_steady_refuses_a_count_that_moves_and_names_both_numbers() {
        let leaky = CYCLES
            .replacen("30573", "30567", 1)
            .replacen("30573", "30567", 1);
        // lines: 30567, 30567, 30573 -> the third differs from the first
        let e = judge_steady(&leaky, SPEC).unwrap_err();
        assert!(
            e.contains("not steady") && e.contains("30567") && e.contains("30573"),
            "{e}"
        );
        let mut drifting = String::new();
        for v in [30573u64, 30572, 30571] {
            drifting.push_str(&format!(
                "kernel: bounded spawn by task#4: allocator free frames {v}\n"
            ));
        }
        assert!(judge_steady(&drifting, SPEC).is_err());
    }

    #[test]
    fn judge_steady_needs_two_lines_and_a_number_and_a_well_formed_spec() {
        let one = "kernel: bounded spawn by task#4: allocator free frames 5\n";
        assert!(
            judge_steady(one, SPEC)
                .unwrap_err()
                .contains("fewer than two")
        );
        assert!(
            judge_steady("", SPEC)
                .unwrap_err()
                .contains("fewer than two"),
            "no line at all is a failure, not a pass"
        );
        let no_number = "kernel: bounded spawn by x: allocator free frames lots\nkernel: bounded spawn by y: allocator free frames 5\n";
        assert!(
            judge_steady(no_number, SPEC)
                .unwrap_err()
                .contains("no number")
        );
        let missing_b = "kernel: bounded spawn by x\n";
        assert!(
            judge_steady(missing_b, SPEC)
                .unwrap_err()
                .contains("not `allocator free frames `")
        );
        assert!(
            judge_steady(CYCLES, "no separator")
                .unwrap_err()
                .contains("bad expect_steady")
        );
        assert!(judge_steady(CYCLES, " => b").is_err());
    }

    // ── RFC-0.45-001 D3: expect_absent ─────────────────────────────────────────

    const RUN: &str =
        "boot\ndriver-virtio-net: no virtio-net device found (scanned 8 transports)\ndone\n";

    #[test]
    fn absent_passes_when_no_line_contains_the_text_and_names_what_it_checked() {
        let note = judge_absent(RUN, "driver-virtio-net: found").unwrap();
        assert!(
            note.contains("no line of 3 contains `driver-virtio-net: found`"),
            "{note}"
        );
    }

    #[test]
    fn absent_fails_on_the_first_offending_line_and_names_it() {
        let run =
            "boot\ndriver-virtio-net: found virtio-mmio device id=1 at slot 6 magic=0x74726976\n";
        let e = judge_absent(run, "driver-virtio-net: found").unwrap_err();
        assert!(
            e.contains("line 2") && e.contains("found virtio-mmio device id=1"),
            "{e}"
        );
    }

    #[test]
    fn absent_is_a_containment_test_not_a_prefix_test() {
        // A device fact printed after another prefix on the line still counts.
        let run = "[1.0] driver-virtio-net: found x\n";
        assert!(judge_absent(run, "driver-virtio-net: found").is_err());
        // And a near miss does not.
        assert!(
            judge_absent(
                "driver-virtio-net: no device found\n",
                "driver-virtio-net: found"
            )
            .is_ok()
        );
    }

    #[test]
    fn absent_refuses_an_empty_text_which_every_line_contains() {
        assert!(judge_absent(RUN, "").unwrap_err().contains("non-empty"));
        assert!(judge_absent(RUN, "   ").is_err());
    }

    #[test]
    fn absent_on_an_empty_run_passes_which_is_why_the_loader_demands_a_required_marker() {
        // The judge cannot tell "nothing happened" from "nothing wrong": that is the loader's
        // rule, below. This pins that the judge alone is vacuous on an empty run.
        assert!(judge_absent("", "driver-virtio-net: found").is_ok());
    }

    #[test]
    fn the_loader_rejects_an_absent_text_contained_in_its_own_required_marker() {
        let r = scratch_root(
            "ea-self",
            "name = \"p\"\nexpected_markers = [\"driver-virtio-net: found one\"]\nexpect_absent = [\"driver-virtio-net: found\"]\n",
        );
        let e = load_profile(&r, "p").unwrap_err();
        assert!(
            e.contains("contradicts itself") && e.contains("driver-virtio-net: found one"),
            "{e}"
        );
    }

    #[test]
    fn the_loader_rejects_expect_absent_with_no_required_marker() {
        let r = scratch_root("ea-vac", "name = \"p\"\nexpect_absent = [\"x: found\"]\n");
        let e = load_profile(&r, "p").unwrap_err();
        assert!(e.contains("never booted"), "{e}");
    }

    #[test]
    fn the_loader_accepts_a_sound_profile_and_it_is_opt_in() {
        assert!(Profile::smoke("m1", "x").expect_absent.is_empty());
        let r = scratch_root(
            "ea-ok",
            "name = \"p\"\nexpected_markers = [\"driver-virtio-net: no virtio-net device found\"]\nexpect_absent = [\"driver-virtio-net: found\"]\n",
        );
        assert_eq!(
            load_profile(&r, "p").unwrap().expect_absent,
            ["driver-virtio-net: found"]
        );
    }

    #[test]
    fn expect_equal_is_opt_in_and_loads_a_list() {
        assert!(Profile::smoke("m1", "x").expect_equal.is_empty());
        let r = scratch_root("ee1", "name = \"p\"\nexpect_equal = [\"a: => b:\"]\n");
        assert_eq!(load_profile(&r, "p").unwrap().expect_equal, ["a: => b:"]);
    }

    #[test]
    fn expect_scoped_is_opt_in_and_loads_a_list() {
        assert!(Profile::smoke("m1", "x").expect_scoped.is_empty());
        let r = scratch_root("es1", "name = \"p\"\nexpect_scoped = [\"k => number\"]\n");
        assert_eq!(
            load_profile(&r, "p").unwrap().expect_scoped,
            ["k => number"]
        );
    }

    #[test]
    fn expect_chain_head_is_opt_in_and_loads_a_list() {
        assert!(Profile::smoke("m1", "x").expect_chain_head.is_empty());
        let r = scratch_root("ech1", "name = \"p\"\nexpected_markers = [\"a\"]\n");
        assert!(load_profile(&r, "p").unwrap().expect_chain_head.is_empty());
        let r = scratch_root(
            "ech2",
            "name = \"p\"\nexpect_chain_head = [\"head: \", \"also: \"]\n",
        );
        let p = load_profile(&r, "p").unwrap();
        assert_eq!(p.expect_chain_head, ["head: ", "also: "]);
    }

    #[test]
    fn judge_hex_prefixes_demands_equality_not_presence() {
        let want = "ab".repeat(32);
        let mut rec = String::new();
        // Equal: passes.
        assert!(judge_hex_prefixes(
            &format!("noise\nhead: {want}\n"),
            &["head: ".to_string()],
            &want,
            "chain head",
            "over x",
            "d",
            &mut rec
        ));
        // Present and well-formed but different: fails.
        let other = "cd".repeat(32);
        assert!(!judge_hex_prefixes(
            &format!("head: {other}\n"),
            &["head: ".to_string()],
            &want,
            "chain head",
            "over x",
            "d",
            &mut rec
        ));
        // Equal followed by more hex (a longer value): fails.
        assert!(!judge_hex_prefixes(
            &format!("head: {want}ff\n"),
            &["head: ".to_string()],
            &want,
            "chain head",
            "over x",
            "d",
            &mut rec
        ));
        // Absent: fails.
        assert!(!judge_hex_prefixes(
            "nothing here\n",
            &["head: ".to_string()],
            &want,
            "chain head",
            "over x",
            "d",
            &mut rec
        ));
    }

    // ── RFC-0.38-001 R6: expect_image_set_digest ────────────────────────────

    #[test]
    fn expect_image_set_digest_is_opt_in_and_loads_a_list() {
        let r = scratch_root("eisd1", "name = \"p\"\nexpected_markers = [\"a\"]\n");
        assert!(
            load_profile(&r, "p")
                .unwrap()
                .expect_image_set_digest
                .is_empty()
        );
        let r = scratch_root(
            "eisd2",
            "name = \"p\"\nexpect_image_set_digest = [\"one: \", \"two, sha256:\"]\n",
        );
        let p = load_profile(&r, "p").unwrap();
        assert_eq!(p.expect_image_set_digest, ["one: ", "two, sha256:"]);
    }

    #[test]
    fn an_empty_digest_prefix_is_refused() {
        // The array reader refuses an empty entry for every key: it would match the
        // digest anywhere in the log.
        let r = scratch_root(
            "eisd3",
            "name = \"p\"\nexpect_image_set_digest = [\"ok: \", \"\"]\n",
        );
        let e = load_profile(&r, "p").unwrap_err();
        assert!(
            e.contains("expect_image_set_digest") && e.contains("empty marker"),
            "{e}"
        );
    }

    #[test]
    fn a_digest_expectation_alone_is_not_a_placeholder_profile() {
        // `expected_markers` empty must not make the profile pass vacuously when
        // it states a digest to be checked: it loads with that expectation intact.
        let r = scratch_root(
            "eisd4",
            "name = \"p\"\nexpect_image_set_digest = [\"d: \"]\n",
        );
        let p = load_profile(&r, "p").unwrap();
        assert!(p.expected_markers.is_empty());
        assert_eq!(p.expect_image_set_digest.len(), 1);
    }

    #[test]
    fn clean_console_defaults_false_and_semantic_opts_in() {
        let r = scratch_root("cc", "name = \"p\"\nexpected_markers = [\"a\"]\n");
        assert!(
            !load_profile(&r, "p").unwrap().clean_console,
            "clean_console is opt-in"
        );
        let semantic = load_profile(&test_workspace_root(), "semantic").unwrap();
        assert!(
            semantic.clean_console,
            "semantic.toml should opt into the clean-console check"
        );
        let health_fail = load_profile(&test_workspace_root(), "health-fail").unwrap();
        assert!(!health_fail.clean_console, "health-fail did not opt in");
    }
}

/// RFC-0.33-001: the `expect_shutdown` key.
#[cfg(test)]
mod expect_shutdown_tests {
    use super::*;

    /// A throwaway workspace root holding one profile, so the loader is
    /// exercised on real files without touching `tests/qemu/profiles/`.
    fn root_with(profile: &str, body: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "qemu_expect_shutdown_{}_{profile}",
            std::process::id()
        ));
        let dir = root.join("tests/qemu/profiles");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{profile}.toml")), body).unwrap();
        root
    }

    #[test]
    fn a_profile_may_expect_a_reset() {
        let root = root_with(
            "reset-ok",
            "name = \"reset-ok\"\nexpect_shutdown = \"guest-reset\"\nexpected_markers = [\n  \"a\",\n]\n",
        );
        let p = load_profile(&root, "reset-ok").expect("loads");
        assert_eq!(p.expect_shutdown.as_deref(), Some("guest-reset"));
    }

    /// The default: every existing profile keeps today's behaviour exactly.
    #[test]
    fn a_profile_that_says_nothing_expects_nothing() {
        let root = root_with(
            "plain",
            "name = \"plain\"\nexpected_markers = [\n  \"a\",\n]\n",
        );
        assert_eq!(load_profile(&root, "plain").unwrap().expect_shutdown, None);
        assert_eq!(Profile::smoke("m8", "TEST:M8:PASS").expect_shutdown, None);
    }

    /// A misspelt *value* must fail at load time. The loader ignores unknown
    /// *keys* for forward compatibility, so without this a typo would quietly
    /// become "no expectation" and the profile would pass without checking
    /// the ending at all.
    #[test]
    fn a_misspelt_expectation_is_refused() {
        let root = root_with(
            "typo",
            "name = \"typo\"\nexpect_shutdown = \"guest-rest\"\nexpected_markers = [\n  \"a\",\n]\n",
        );
        let err = load_profile(&root, "typo").err().expect("must refuse");
        assert!(err.contains("guest-rest"), "{err}");
    }

    #[test]
    fn host_signal_cannot_be_expected() {
        let root = root_with(
            "hostsig",
            "name = \"hostsig\"\nexpect_shutdown = \"host-signal\"\nexpected_markers = [\n  \"a\",\n]\n",
        );
        assert!(load_profile(&root, "hostsig").is_err());
    }
}

/// `FORBIDDEN` names each `NEG:HARNESS:*` line by hand, and it has drifted from what `fjell-neg-test` prints in both directions.
#[cfg(test)]
mod forbidden_lines {
    use super::FORBIDDEN;

    const PREFIX: &str = "NEG:HARNESS:";

    /// The `NEG:HARNESS:*` names in the string literals of `source`, comments left out.
    fn printed(source: &str) -> Vec<String> {
        let mut out = Vec::new();
        for line in source.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for part in line.split(&format!("\"{PREFIX}")).skip(1) {
                let name: String = part
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':'))
                    .collect();
                out.push(format!("{PREFIX}{}", name.trim_end_matches(':')));
            }
        }
        out
    }

    /// Lines printed and not forbidden, and lines forbidden and printed by nothing. `:PASS` lines are what a passing run prints.
    fn disagreements(printed: &[String], forbidden: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for p in printed.iter().filter(|p| !p.ends_with(":PASS")) {
            if !forbidden.iter().any(|f| p.starts_with(f)) {
                out.push(format!("printed and not forbidden: {p}"));
            }
        }
        for f in forbidden.iter().filter(|f| f.starts_with(PREFIX)) {
            if !printed.iter().any(|p| p.starts_with(f)) {
                out.push(format!("forbidden and printed by nothing: {f}"));
            }
        }
        out
    }

    fn sources() -> Vec<String> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        [
            "services/fjell-neg-test/src/main.rs",
            "fjell-service-api/src/lib.rs",
        ]
        .iter()
        .flat_map(|p| printed(&std::fs::read_to_string(root.join(p)).expect(p)))
        .collect()
    }

    #[test]
    fn every_harness_failure_neg_test_prints_is_forbidden() {
        let printed = sources();
        assert!(
            printed.len() > 8,
            "the reader found too little: {printed:?}"
        );
        assert_eq!(disagreements(&printed, FORBIDDEN), Vec::<String>::new());
    }

    #[test]
    fn a_line_missing_on_either_side_is_named() {
        let printed = printed(
            "w(\"NEG:HARNESS:NEW_FAILURE\");\n// w(\"NEG:HARNESS:IN_A_COMMENT\");\nw(\"NEG:HARNESS:X:PASS\");",
        );
        assert_eq!(
            disagreements(&printed, &["NEG:HARNESS:STALE", "kernel panic"]),
            [
                "printed and not forbidden: NEG:HARNESS:NEW_FAILURE",
                "forbidden and printed by nothing: NEG:HARNESS:STALE",
            ]
        );
    }
}
