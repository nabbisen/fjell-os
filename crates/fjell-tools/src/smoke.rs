//! QEMU smoke test runner for `cargo xtask qemu-test [milestone]`.
//!
//! Thin wrapper around `qemu_run::Profile::smoke` + `run_profile`; only the
//! execution path is shared with negative tests (RFC 025).
//!
//! ## "Preserved verbatim from the v0.1.0 runner" — the sentence that was
//! ## this file's defect (E-040, RFC-0.31-001 R6)
//!
//! This comment used to say the milestone → marker mapping was *"preserved
//! verbatim from the v0.1.0 runner"*, and it was — that is precisely what
//! went wrong. The mapping accumulated one arm per milestone while the code
//! that **emits** the markers only ever kept the current one, so the runner
//! went on accepting `m1`–`m6` after nothing could print their markers. Each
//! of those names built the tree, booted QEMU, waited out the full 60-second
//! timeout and reported `FAIL` — indistinguishable from a real regression,
//! and the reason three stray artefact directories under
//! `tests/qemu/artifacts/` led to E-040 being filed at all.
//!
//! **`TEST:M7:PASS` is the cumulative pass for everything M1–M6 ever
//! checked** (`trap/dispatch.rs`: *"init orchestrates M1-M7 and exits after
//! those complete"*). The six were deleted rather than reconnected
//! (RFC-0.31-001 D4): re-adding user-space markers would recreate the
//! concurrent-UART garbling that `9363b91` moved emission into the kernel to
//! fix, and would test nothing `m7` does not.
//!
//! What replaces "verbatim": `MILESTONES` below is the **one** list, and a
//! test in this module reads the source tree and asserts, for each marker
//! accepted here, that it is printed **in one place only** -- `init`, at the
//! point the marker names -- and that the kernel prints **none**
//! (RFC-0.57-002 Amendment 8, E-198, criteria 26 and 27). Until then the test
//! asked the opposite -- that the *kernel* printed each one -- and a marker the
//! kernel printed on a task's exit was true of nothing but the exit: `m8` passed
//! when `upgraded` ended, before `measuredd`, `attestd` or `recoveryd` was
//! started. RFC-0.29-002 R5 deleted one dead arm from this same `match` by
//! asking what emitted *that* marker; it did not ask which of the names this
//! file offers can pass at all. The check is so that nobody has to ask a third time.

use std::process::ExitCode;

use crate::qemu::build_all;
use crate::qemu_run::{Profile, run_profile};

/// Every milestone `qemu-test` accepts, paired with the marker its PASS is
/// keyed on.
///
/// **The one list** (RFC-0.31-001 D3). The dispatch below, the `known:` line
/// printed on an unknown name, and the kernel-agreement check in this
/// module's tests all read it — there is no second copy to go stale, which
/// is the defect RFC-0.30-002's review removed from `consistency-check`'s
/// dispatcher one crate over.
///
/// `test_all.rs`'s `SMOKE_PROFILES` is deliberately *not* this list: it is
/// the subset `test-all` gates on, a different question (`m8` alone, since
/// RFC-0.57-002 Amendment 8 removed `v0.4-net`, `v0.5-platform` and `v0.7-sync`).
const MILESTONES: &[(&str, &str)] = &[("m7", "TEST:M7:PASS"), ("m8", "TEST:M8:PASS")];

/// `qemu-test` with no argument runs the current milestone.
///
/// Stated as a name, never as "the last entry in `MILESTONES`"
/// (RFC-0.31-001 Risks): a default that follows the end of a list changes
/// meaning whenever the list grows, silently. A test asserts this name is
/// one `MILESTONES` actually accepts.
const DEFAULT_MILESTONE: &str = "m8";

pub fn cmd_qemu_test(milestone: Option<&str>) -> ExitCode {
    let requested = milestone.unwrap_or(DEFAULT_MILESTONE);

    // RFC-0.24-002 Slice 2: an unrecognised *name* is a hard error, never
    // another route to the default (RFC-0.24-001 Pass 2: `qemu-test
    // totally-bogus-xyz` once ran `m8` and reported PASS for it). Since
    // RFC-0.31-001 this path also catches `m1`-`m6`, which cost a full QEMU
    // boot and a 60-second timeout to reach the same answer.
    let Some((mid, marker)) = lookup(requested) else {
        eprintln!("[xtask] qemu-test: unknown milestone `{requested}`");
        eprintln!("[xtask] known: {}", known_names());
        return ExitCode::FAILURE;
    };

    // Smoke always rebuilds before running so the test reflects the
    // current source tree.
    let _ = build_all();

    let profile = Profile::smoke(mid, marker);
    run_profile(&profile)
}

/// The profile `qemu-test` runs with no argument: the one place a developer mode (`dev run`) takes the smoke test's machine, its pass
/// marker and its time limit from, so none of the three is written a second time.
pub(crate) fn default_profile() -> Profile {
    let (mid, marker) =
        lookup(DEFAULT_MILESTONE).expect("the default milestone is one MILESTONES accepts");
    Profile::smoke(mid, marker)
}

fn lookup(name: &str) -> Option<(&'static str, &'static str)> {
    MILESTONES.iter().copied().find(|(n, _)| *n == name)
}

fn known_names() -> String {
    MILESTONES
        .iter()
        .map(|(n, _)| *n)
        .collect::<Vec<_>>()
        .join(", ")
}

/// RFC-0.31-001 D2, changed by RFC-0.57-002 Amendment 8: the general question -- *can any of the milestones this file offers pass for a reason
/// other than the one it names?* -- asked once, by a check, against the source that prints the markers.
#[cfg(test)]
mod marker_agreement {
    use super::*;
    use crate::callsite_audit::strip_comments_only;
    use std::path::{Path, PathBuf};

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Every file that can run on the node: the kernel, the services, the drivers and the libraries they share. (`fjell-tools` is this program, and a
    /// host test of it names markers on purpose; `tests/` directories are host tests.) The files are the repository's own, from the shared scope
    /// (`fjell_repo_scope`), not a walk of this test's.
    fn node_sources() -> Vec<(String, String)> {
        let root = workspace_root();
        let root = root.canonicalize().expect("the workspace root");
        let prefixes = [
            "crates/fjell-kernel/",
            "crates/services/",
            "crates/drivers/",
            "crates/fjell-service-api/",
            "crates/fjell-sdk/",
        ];
        fjell_repo_scope::files_with_extension(&root, fjell_repo_scope::Scope::Working, "rs")
            .expect("the repository's files")
            .into_iter()
            .filter_map(|f| {
                let rel = f.strip_prefix(&root).ok()?.display().to_string();
                if !prefixes.iter().any(|p| rel.starts_with(p)) || rel.contains("/tests/") {
                    return None;
                }
                let src = std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{rel}: {e}"));
                Some((rel, strip_comments_only(&src)))
            })
            .collect()
    }

    /// Where `needle` is **written in code** (comments are blanked: a comment prints nothing): `(file, count)`. Test modules are not code that runs on the node,
    /// and `#[cfg(test)]` blocks in these crates do not name the markers.
    fn printed_at(needle: &str) -> Vec<(String, usize)> {
        node_sources()
            .into_iter()
            .filter_map(|(f, s)| {
                let n = s.matches(needle).count();
                (n > 0).then_some((f, n))
            })
            .collect()
    }

    /// Each marker this runner accepts is printed in one place only, and that place is `init`: the program that knows what the marker says.
    #[test]
    fn every_accepted_milestone_marker_is_printed_in_one_place_and_that_place_is_init() {
        for (name, marker) in MILESTONES {
            let at = printed_at(&format!("\"{marker}\""));
            assert_eq!(
                at,
                vec![("crates/services/fjell-init/src/main.rs".to_string(), 1)],
                "qemu-test accepts `{name}`, keyed on {marker:?}; it must be written in one place only, `init`'s source, at the point it names \
                 (found: {at:?}). A second place that prints it is how `TEST:M8:PASS` came to be printed when `upgraded` exited, before M8 had run (E-198)."
            );
        }
    }

    /// The kernel prints no test marker, whatever its name: a marker is a statement about the boot, and the kernel knows only that a task ended.
    #[test]
    fn the_kernel_prints_no_test_marker() {
        let at: Vec<_> = node_sources()
            .into_iter()
            .filter(|(f, _)| f.starts_with("crates/fjell-kernel/"))
            .filter(|(_, s)| s.contains("TEST:"))
            .map(|(f, _)| f)
            .collect();
        assert!(
            at.is_empty(),
            "the kernel's source contains `TEST:` outside a comment: {at:?}"
        );
    }

    /// The words the kernel does print when `init` ends badly are the ones `boot-loop` and `qemu-run` read (one string, written in the kernel and in the tool), and
    /// are printed from one place.
    #[test]
    fn the_line_the_kernel_prints_when_init_did_not_finish_is_the_one_the_tools_read() {
        let kernel = workspace_root().join("crates/fjell-kernel/src/trap/dispatch.rs");
        let src = strip_comments_only(&std::fs::read_to_string(&kernel).unwrap());
        // rustfmt may wrap the line after `=`: read the constant and its literal with the whitespace between them collapsed.
        let flat = src.split_whitespace().collect::<Vec<_>>().join(" ");
        let lit = format!(
            "INIT_DID_NOT_EXIT_CLEANLY: &str = \"{}\";",
            crate::boot_loop::INIT_DID_NOT_EXIT
        );
        assert!(
            flat.contains(&lit),
            "the kernel's constant is not the text the tools read: {lit}"
        );
        assert_eq!(
            src.matches("{INIT_DID_NOT_EXIT_CLEANLY}").count(),
            1,
            "the line is printed from one place"
        );
        assert!(!crate::boot_loop::INIT_DID_NOT_EXIT.contains("TEST:"));
    }

    /// The check the other two stand on: a marker built so this parser cannot see it (`concat!`, a `const` printed through `{}`) would look exactly like a
    /// marker that is not there. Every `TEST:` outside a comment in the node's sources is a whole `"TEST:...:PASS"` literal this parser recognises.
    #[test]
    fn no_marker_can_hide_from_this_parser() {
        for (f, s) in node_sources() {
            let mut i = 0;
            while let Some(rel) = s[i..].find("TEST:") {
                let at = i + rel;
                i = at + "TEST:".len();
                // `BIND_LEASE_FOR_IPC_TEST: u16` is a name, not a marker: `TEST:` preceded by an identifier character is skipped.
                if s[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
                {
                    continue;
                }
                let open = s[..at].rfind('"');
                let line_start = s[..at].rfind('\n').map_or(0, |n| n + 1);
                let ok = open.is_some_and(|o| o >= line_start && s[o + 1..].starts_with("TEST:"));
                assert!(
                    ok,
                    "{f} contains `TEST:` that is not at the start of a string literal this check can read; a marker built by concat! or printed from a const is invisible \
                     to the check above, and invisible is indistinguishable from absent. Context: {:?}",
                    &s[at.saturating_sub(60)..(at + 40).min(s.len())]
                );
            }
        }
    }

    /// `qemu-test` with no argument must run something it accepts.
    #[test]
    fn the_default_milestone_is_one_this_runner_accepts() {
        assert!(
            lookup(DEFAULT_MILESTONE).is_some(),
            "DEFAULT_MILESTONE is {DEFAULT_MILESTONE:?}, which MILESTONES does not accept"
        );
    }

    /// The `known:` line and the dispatch read the same list (D3).
    #[test]
    fn known_names_lists_exactly_what_lookup_accepts() {
        for name in known_names().split(", ") {
            assert!(
                lookup(name).is_some(),
                "`known:` advertises {name:?}, which lookup rejects"
            );
        }
        assert_eq!(known_names().split(", ").count(), MILESTONES.len());
    }

    /// The six E-040 names, and the three that Amendment 8 removed, reach the fail-closed path and cost no QEMU boot to get there (D1).
    #[test]
    fn the_names_whose_markers_nothing_can_print_are_not_accepted() {
        for dead in [
            "m1",
            "m2",
            "m3",
            "m4",
            "m5",
            "m6",
            "v0.4-net",
            "v0.5-platform",
            "v0.7-sync",
        ] {
            assert!(
                lookup(dead).is_none(),
                "`{dead}` is accepted; nothing prints its marker, so it can only boot QEMU and time out (E-040)"
            );
        }
    }

    /// `m8` requires the evidence before the marker, in order (criterion 27); `m7` is how far the boot got and requires nothing before it.
    #[test]
    fn m8_requires_the_chain_then_the_attestation_check_then_the_marker() {
        let p = default_profile();
        assert_eq!(
            p.expect_order,
            [
                "M8: measurement chain ready",
                fjell_init::attestation::CONSOLE_CHECKED,
                "TEST:M8:PASS"
            ],
            "the text `m8` requires is the text `init` prints, in that order"
        );
        assert!(
            crate::qemu_run::Profile::smoke("m7", "TEST:M7:PASS")
                .expect_order
                .is_empty()
        );
    }
}
