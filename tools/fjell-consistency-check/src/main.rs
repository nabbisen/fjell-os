//! # `fjell-consistency-check`
//!
//! RFC-v0.22-001 (Gate Integrity): checks that the repository's *declared*
//! state agrees with its *actual* state. One tool, several independent
//! subchecks — Slices 1 and 4 of the RFC both answer the same question
//! ("does the repo say what it does?"), so they live here together rather
//! than as separate tools, per the architect's decision recorded in the
//! implementation handoff §0.1.
//!
//! Subchecks:
//!   - `syscall-surface` — declared vs. dispatched syscalls vs. the
//!     committed expectations file (Slice 1)
//!   - `errata-limitations` — every ACCEPTED erratum is referenced in the
//!     v1.0 limitations doc (Slice 4)
//!   - `rfc-status-folder` — each RFC's Status agrees with its folder
//!     (Slice 4)
//!   - `handoff-status` — each handoff's inherited Status matches its
//!     governing RFC (Slice 4)
//!   - `standards-mapping` — the CRA/IEC standards mapping's row-level
//!     contract: closed status vocabulary, `met`/`partial`/`unassessed` rows cite a
//!     path, every cited path exists (RFC-0.27-003 R3)
//!   - `evidence` — every `tests/evidence/` citation resolves with valid
//!     provenance (direction A) and every promoted file is cited by
//!     something (direction B) (RFC-0.27-004 R4)
//!   - `errata-tracking` — every erratum's tracked RFC agrees with what
//!     that RFC and the release records actually claim
//!   - `version-currency` — `README.md`, the workspace version and
//!     `crates/fjell-os`'s `fjell-abi` pin all agree
//!   - `doc-links` — every relative Markdown link resolves, minus the
//!     recorded known-broken set
//!   - `doc-counts` — `rfcs/README.md`'s lifecycle-folder counts match the
//!     tree
//!   - `toolchain-declarations` — every live Fjell-toolchain declaration
//!     site agrees with `rust-toolchain.toml`'s `channel` (RFC-0.30-003 §7)
//!   - `readiness-summary` — `v1-readiness.md`'s own "Summary at …" block
//!     agrees with the rows it summarises (RFC-0.35-003 R5)
//!   - `closed-erratum-prose` — live prose does not still assert a defect the
//!     register says is CLOSED: no live status beside a closed erratum, no
//!     present-tense claim resting on one (RFC-0.41-005)
//!   - `threat-model` — every `### Tn` threat cites an RFC that exists in
//!     `rfcs/done/`; `Tn`/`OSn` numbering and the one count another document states
//!     are derived from the document (0.44 small item A, E-027)
//!   - `rfc-evidence` — an RFC from 0.45 on that says `Implemented` cites machine-checkable
//!     evidence and every citation resolves; older RFCs are counted, not covered; the known-false
//!     statuses are reported by name (RFC-0.45-003)
//!   - `syscall-doc` — the Syscall Reference's table and `kernel.md`'s group table agree with `SyscallNumber`: a row naming no variant,
//!     a variant no row names, a wrong number, an alias that is not a wrapper or reaches another syscall (RFC-0.50-002)
//!   - `ci-census` — every `ci.yml` job is classified in the cycle document's census (a gate, a tier, by hand, can-be-local, or read at
//!     criterion 9), and a `gate`/`tier` counterpart is verified against the runners' sources (0.51 small item A, E-139)
//!   - `service-table` — `services.md`'s service table names every program under `crates/services/` and `crates/drivers/`, and only those
//!     (a set comparison; RFC-0.50-002 D5)
//!   - `dead-tests` — a bare-metal crate's binary contains no `#[test]`/`#[cfg(test)]`: the host cannot compile one, so it would report
//!     coverage it has not got (E-134, RFC-0.50-001 D6)
//!   - `qemu-records` — every release-gated QEMU profile (and each smoke milestone `test-all` runs) has its recorded marker
//!     artefacts, and no record is orphaned (E-135)
//!   - `repo-scope` — every Rust source that walks the tree asks `fjell-repo-scope` or is classified
//!     with a reason; an unclassifiable walker fails (0.46 small item B, E-125)
//!   - `process-by-name` — no tracked source finds a process by name or stops one it did not start (RFC-0.57-009 D5/A5); it names the ways it knows and says it cannot prove there is no other
//!   - `ships-in` — every RFC in `proposed/` and `accepted/` declares `**Ships in:** <milestone>`, a bare milestone and nothing else;
//!     `rfc promote` selects by it (RFC-0.55-004, E-163)
//!   - `normative-text` — the words of every statement of what must be true (requirements, invariants, non-goals, design rules, the direction page) are as `docs/normative-snapshot.toml`
//!     records; each has one status in its own row; a row that says *Held* or *Met* names what exists (RFC-0.57-011). `normative-accept` is the command that writes the file
//!   - `procedure-exercised` — every numbered step of `release-checklist.md` has a row in its table of what each step has been exercised at
//!     (`never`, or a release whose own record holds the cited heading), and every locator resolves; derived from the step headings (RFC-0.56-004)
//!
//! `ALL_SUBCHECKS` is the authoritative list; the by-name dispatch and the
//! usage string are both derived from it. **This comment is not** — it is
//! hand-maintained and had already gone stale (four of the first ten were
//! missing from it, and later subchecks are missing too), which is why it says so rather than implying a
//! guarantee it does not have.
//!
//! Usage:
//!   `fjell-consistency-check <subcheck>`
//!   `fjell-consistency-check --all`   — runs every subcheck (this is Gate 12)

use std::fs;
use std::process::ExitCode;

mod authority_funnel_gate; // RFC-0.47-001: the subcheck's file-reading half (logic is in the lib)
mod book_structure;
mod bootstrap_leases_gate; // RFC-0.48-001: the subcheck's file-reading half (logic is in the lib)
mod capability_topology;
mod changelog_gate; // RFC-0.57-004: the changelog's links to the record, and its window
mod ci_census_gate; // 0.51 small item A: the subcheck's file-reading half (logic is in the lib)
mod ci_test_jobs;
mod citation;
mod closed_erratum_prose; // RFC-0.41-005: prose that still asserts a closed erratum
mod dead_tests_gate; // RFC-0.50-001 D6 (E-134): the subcheck's file-reading half (logic is in the lib)
mod doc_counts;
mod doc_links;
mod errata_limitations;
mod errata_tracking;
mod evidence;
mod handoff_status;
mod landing_page_gate; // 0.48 small item A (E-130): the subcheck's file-reading half (logic is in the lib)
mod normative_text_gate; // RFC-0.57-011: the words of what must be true, and the command that records a change of them
mod object_zero; // RFC-0.41-002 R5: nothing may receive on endpoint object 0
mod page_stamps_gate; // RFC-0.57-002 D5: every page has a verdict, every claim-bearing page a stamp
mod procedure_exercised; // RFC-0.56-004: the checklist's table of what each step has been exercised at, and what each row cites resolves
mod process_by_name_gate; // RFC-0.57-009 D5/A5: the subcheck's file-reading half (logic is in the lib)
mod qemu_records_gate; // E-135: the subcheck's file-reading half (logic is in the lib)
mod readiness_summary;
mod release_records_gate; // RFC-0.48-003: the subcheck's file-reading half (logic is in the lib)
mod repo_scope; // 0.46 small item B (E-125): no tool answers 'what counts as this repository' from a name list
mod rfc_evidence_gate; // RFC-0.45-003: the subcheck's printing half (logic is in the lib)
mod rfc_policy_gate; // RFC-0.47-002: the subcheck's file-reading half (logic is in the lib)
mod rfc_status_folder;
mod roadmap_currency_gate; // RFC-0.57-001: the roadmap's table of releases and the age of the owner's affirmation
mod sdk_examples_gate; // RFC-0.57-002 Amendment 3 A1: the subcheck's file-reading half (logic is in the lib)
mod security_advisories;
mod service_table_gate; // RFC-0.50-002 D5: the subcheck's file-reading half (logic is in the lib)
mod ships_in_gate; // RFC-0.55-004 (E-163): the subcheck's file-reading half (logic is in the lib)
mod standards_mapping;
mod xtask_commands_gate; // RFC-0.57-002 A2: every `cargo xtask <command>` a page shows exists
mod xtask_help_gate; // E-147: the CLI's own help listed 19 of 39 subcommands
use fjell_consistency_check::status; // shared with the lib (RFC-0.45-003)
mod syscall_doc_gate; // RFC-0.50-002: the subcheck's file-reading half (logic is in the lib)
mod syscall_surface;
mod threat_model; // 0.44 small item A (E-027): the threat-model gate the handoff claimed
mod toolchain_declarations;
mod version_currency;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let sub = args.first().map(String::as_str).unwrap_or("--help");

    if sub == "--all" {
        return run_all();
    }
    // RFC-0.57-011: the one way the snapshot is written after the first file. Not a subcheck: it changes a file, and `--all` only reads.
    if sub == "normative-accept" {
        return normative_text_gate::accept(&args[1..]);
    }
    // RFC-0.30-002 D2, extended at review: the subcheck names were listed
    // three times — once per `match` arm, once in `ALL_SUBCHECKS`, and once
    // in the usage string — so a further subcheck could reach `--all` and
    // Gate 12 while being unreachable by name, or vice versa, with nothing
    // noticing. `ALL_SUBCHECKS` is now the single list all three derive from.
    if let Some((name, check)) = ALL_SUBCHECKS.iter().find(|(n, _)| *n == sub) {
        return run_named(name, *check);
    }
    let names: Vec<&str> = ALL_SUBCHECKS.iter().map(|(n, _)| *n).collect();
    eprintln!("Usage: fjell-consistency-check <{}|--all>", names.join("|"));
    ExitCode::FAILURE
}

type Subcheck = (&'static str, fn() -> ExitCode);

/// All subchecks, in the order Gate 12 reports them.
const ALL_SUBCHECKS: &[Subcheck] = &[
    ("syscall-surface", syscall_surface::check),
    ("errata-limitations", errata_limitations::check),
    ("rfc-status-folder", rfc_status_folder::check),
    ("handoff-status", handoff_status::check),
    ("errata-tracking", errata_tracking::check),
    ("version-currency", version_currency::check),
    ("doc-links", doc_links::check),
    ("doc-counts", doc_counts::check),
    ("standards-mapping", standards_mapping::check),
    ("evidence", evidence::check),
    ("toolchain-declarations", toolchain_declarations::check),
    // RFC-0.32-003 D8: the four that hold the documentation's structure.
    ("summary-completeness", book_structure::summary_completeness),
    ("prose-in-the-book", book_structure::prose_in_the_book),
    ("no-stub-pages", book_structure::no_stub_pages),
    (
        "unique-doc-directory-names",
        book_structure::unique_doc_directory_names,
    ),
    (
        "historical-status-lines",
        book_structure::historical_status_lines,
    ),
    ("security-advisories", security_advisories::check), // RFC-0.32-004 D3: the advisory register, valid while empty.
    // RFC-0.33-004 D2: a CI test job may not hand-list packages.
    ("ci-test-jobs", ci_test_jobs::check),
    // RFC-0.35-001 R4: a service's declared CSpace slot and the kernel's
    // install must agree.
    ("capability-topology", capability_topology::check),
    // RFC-0.35-003 R5: v1-readiness.md's own "Summary at …" block must
    // agree with the rows it summarises.
    ("readiness-summary", readiness_summary::check),
    // RFC-0.41-005: a CLOSED erratum's id may not sit in live prose beside a live
    // status or as the grounds of a present-tense claim.
    ("closed-erratum-prose", closed_erratum_prose::check),
    // 0.44 small item A (E-027): every in-scope threat cites a merged RFC; the counts are
    // derived from the document, not written down.
    ("threat-model", threat_model::check),
    // RFC-0.45-003: an `Implemented` RFC cites evidence that resolves -- and the line says
    // what it does NOT cover.
    ("rfc-evidence", rfc_evidence_gate::check),
    // (0.46 small item C's install-envelope check now runs as the broker's host tests: crates/services/fjell-cap-broker/src/tests.rs.)
    // 0.46 small item B (E-125): the scope of a scan is `fjell-repo-scope`'s, or classified.
    ("repo-scope", repo_scope::check),
    // RFC-0.47-002: the drift/errata rule is written down, the vocabulary is the policy's, and a marked RFC is in the register.
    ("rfc-policy", rfc_policy_gate::check),
    // RFC-0.47-001: no production authority check outside the funnel; no false SAFETY claim about it.
    ("authority-funnel", authority_funnel_gate::check),
    // E-147: every dispatched subcommand is named in `--help`, and `--help` names no other.
    ("xtask-help", xtask_help_gate::check),
    // 0.48 small item A (E-130): the landing page's accepted/open figures equal the register's.
    ("landing-page", landing_page_gate::check),
    // RFC-0.48-001: every boot capability is bound to a lease, or classified with a reason.
    ("bootstrap-leases", bootstrap_leases_gate::check),
    // RFC-0.48-003: every release record has a CHANGELOG section; the release workflow is the one the RFC describes.
    ("release-records", release_records_gate::check),
    // E-135: every release-gated QEMU profile has its recorded marker artefacts; nothing recorded is orphaned.
    ("qemu-records", qemu_records_gate::check),
    // RFC-0.50-002: the Syscall Reference and kernel.md's group table are compared with `SyscallNumber` (the check 0.22 named and aimed at source).
    ("syscall-doc", syscall_doc_gate::check),
    // RFC-0.50-001 D6 (E-134): a bare-metal crate cannot compile a test on the host, so it must not contain one.
    ("dead-tests", dead_tests_gate::check),
    // RFC-0.50-002 D5: every program under crates/services/ and crates/drivers/ is a row of services.md's table, and every row is a program.
    ("service-table", service_table_gate::check),
    // 0.51 small item A (E-139): every ci.yml job is classified in the cycle document's census; what has no local counterpart is a stated boundary.
    ("ci-census", ci_census_gate::check),
    // RFC-0.55-004 (E-163): every RFC in proposed/ and accepted/ declares the one bare milestone it ships in; `rfc promote` selects by it.
    ("ships-in", ships_in_gate::check),
    // RFC-0.56-004: every numbered step of the release checklist has a row of what it has been exercised at, and each row's locator resolves.
    ("procedure-exercised", procedure_exercised::check),
    // RFC-0.57-004: every version section links to its record, the window is what the cycle document says, and a retired section is in one place.
    ("changelog", changelog_gate::check),
    ("xtask-commands", xtask_commands_gate::check),
    // RFC-0.57-009 D5/A5: nothing under crates/, tools/, scripts/, xtask/ or .github/ finds a process by name or stops one it did not start.
    ("process-by-name", process_by_name_gate::check),
    // RFC-0.57-002 Amendment 3 A1: a Rust or TOML block in docs/src/sdk/ is one include of a file that a gate compiles or lints.
    ("sdk-examples", sdk_examples_gate::check),
    // RFC-0.57-002 D5 (round 3): every page has a verdict, and every claim-bearing page the stamp that says it was read against the tree.
    ("page-stamps", page_stamps_gate::check),
    // RFC-0.57-001: ROADMAP.md's table has a row for every release record, equal to its changelog heading, and the owner's affirmation is not older than the latest record.
    ("roadmap-currency", roadmap_currency_gate::check),
    // RFC-0.57-011: the words of every requirement, invariant, non-goal and rule are as recorded; each has one status in its own row, and a row that says Held names what exists.
    ("normative-text", normative_text_gate::check),
];

#[cfg(test)]
mod dispatch_tests {
    use super::ALL_SUBCHECKS;

    /// RFC-0.30-003 review: the library's `SUBCHECK_NAMES` is what Gate 12
    /// renders; this table is what actually runs. They must not diverge.
    #[test]
    fn all_subchecks_matches_the_exported_name_list() {
        let names: Vec<&str> = ALL_SUBCHECKS.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, fjell_consistency_check::SUBCHECK_NAMES.to_vec());
    }
}

fn run_all() -> ExitCode {
    let mut all_ok = true;
    for (name, check) in ALL_SUBCHECKS {
        println!("--- consistency-check: {name} ---");
        if check() != ExitCode::SUCCESS {
            all_ok = false;
        }
    }
    if all_ok {
        println!(
            "consistency-check: PASS ({} subchecks)",
            ALL_SUBCHECKS.len()
        );
        ExitCode::SUCCESS
    } else {
        eprintln!("consistency-check: FAIL");
        ExitCode::FAILURE
    }
}

fn run_named(name: &str, check: fn() -> ExitCode) -> ExitCode {
    println!("--- consistency-check: {name} ---");
    check()
}

/// Read a file to a `String`, printing a **named** error (RFC-0.30-002 D1)
/// and returning `None` on failure so callers can report FAIL rather than
/// panic. `name` is the calling subcheck's own name — the message this
/// prints is a result line in its own right (it may be the only one a
/// failing subcheck ever produces), not a generic diagnostic a reader has
/// to positionally correlate with a `--- consistency-check: <name> ---`
/// header on a different output stream.
pub(crate) fn read_file(name: &str, path: &str) -> Option<String> {
    match fs::read_to_string(path) {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("{name}: FAIL — cannot read {path}: {e}");
            None
        }
    }
}

/// `read_file`'s counterpart for a directory listing — same reasoning,
/// same guarantee: any subcheck that cannot enumerate a required directory
/// reports that failure under its own name, not a bare `cannot read`.
pub(crate) fn read_dir_named(name: &str, path: &str) -> Option<fs::ReadDir> {
    match fs::read_dir(path) {
        Ok(entries) => Some(entries),
        Err(e) => {
            eprintln!("{name}: FAIL — cannot read {path}: {e}");
            None
        }
    }
}
