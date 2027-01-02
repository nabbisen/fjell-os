//! Library half of `fjell-consistency-check` (RFC-0.29-002 §7).
//!
//! `errata::parse_summary_rows` is the one shared parser for
//! `rfcs/ERRATA.md`'s `## Summary` table, reused by this crate's own
//! `errata-tracking`/`errata-limitations` subchecks *and* by
//! `crates/fjell-tools`'s `release_rehearsal` (Gate 7) — a different
//! crate, which is why this needs a `[lib]` target at all rather than a
//! `pub(crate)` module.
//!
//! `toolchain::observe` (RFC-0.30-003 D2) is the one shared "what actually
//! built this" function, reused by `tools/fjell-repro-check` and
//! `crates/fjell-tools` — three artefact-producing paths, one observation.

/// The one package a `cargo test` in CI may name with `-p`: the package the
/// workspace-derived test runs **exclude by name** (`fjell-proptest`: its own tier and
/// job, `--release`, its tests in `tests/`). One fact, one place: the `ci-test-jobs`
/// subcheck allows it and `crates/fjell-tools`' shared test argv excludes it, both
/// reading this, so a change moves both or a test fails (RFC-0.33-004 D11).
pub const UNDERIVED_TEST_PACKAGE: &str = "fjell-proptest";

pub mod authority_funnel; // RFC-0.47-001: no authority check outside the funnel, and no false SAFETY claim about it
pub mod book_anchors; // RFC-0.57-011 D5: the anchors of a page, as the published book derives them
pub mod bootstrap_leases; // RFC-0.48-001: every boot grant is bound to a lease, or classified with a reason
pub mod capability_use; // RFC-0.57-012 D3 (E-203): each right of each grant has a call that needs it, through that slot
pub mod changelog; // RFC-0.57-004: the one reader of the changelog's sections, the window, and the retirement of a section
pub mod ci_census; // 0.51 small item A: every ci.yml job is classified in the cycle document's census
pub mod closes_claims; // 0.52 small item A (E-142's remedy): a release record's `closes E-nnn` against the register
pub mod criterion9; // 0.50 small item C: a release record names the push run and the dispatched run criterion 9 reads
pub mod cut_review; // RFC-0.55-005 Item D (E-166): a release record from 0.55.0 names who reviewed its cut, or says `none` and carries the owner's accepted-risk statement
pub mod dead_tests; // RFC-0.50-001 D6 (E-134): a bare-metal crate's binary contains no test
pub mod errata;
pub mod exit_criteria; // 0.51 small item B: a release record carries one evidenced row per exit criterion
pub mod fuzz_decoders; // RFC-0.57-012 Part 2 (CHECK-022): every decoder in a library has a fuzz target or a reason; the list of decoders is the code's
pub mod landing_page; // 0.48 small item A (E-130): the crates.io landing page's errata figures are derived from the register
pub mod normative_rows; // RFC-0.57-011 D3/D4: each identifier has one status in its own row, and a row that says Held names what exists
pub mod normative_text; // RFC-0.57-011 D1/D2: the words of what must be true, recorded; what changed is named
pub mod page_stamps; // RFC-0.57-002 D5: every page has a verdict, every claim-bearing page a stamp (in SUBCHECK_NAMES since round 3)
pub mod process_by_name; // RFC-0.57-009 D5/A5: no tool finds a process by name or stops one it did not start
pub mod qemu_records; // E-135: the gated profiles and the recorded ones are compared, as three sets
pub mod readme_counts;
pub mod release_records; // RFC-0.48-003: a release has a CHANGELOG section and a record; the workflow is the one described
pub mod required_evidence; // RFC-0.56-003 Item A: a release record from 0.56.0 anchors every item of release-handoff.md section 4
pub mod rfc_evidence; // RFC-0.45-003: what an `Implemented` RFC cites, and whether it resolves
pub mod rfc_policy; // RFC-0.47-002: the lifecycle policy's kept rules are written down, and a check can find them missing
pub mod rights_census; // 0.52 small item C: the set of rights nothing checks, derived from the tree over grants and requests
pub mod roadmap_currency; // RFC-0.57-001: the roadmap's table of releases is the changelog's, and the owner's affirmation is not older than the latest release
pub mod sdk_examples; // RFC-0.57-002 Amendment 3 A1: an example in docs/src/sdk/ is a file the build compiles, and the page includes it
pub mod service_table; // RFC-0.50-002 D5: the service table names every program in the tree, and only those
pub mod ships_in; // RFC-0.55-004 (E-163): the one field that says which milestone an RFC ships in, and the one reader of it
pub mod status; // shared status-keyword parsing (was a bin module)
pub mod status_line; // RFC-0.57-002 A2: the one rule for "this page says it is a record", shared by historical-status-lines and page-stamps
pub mod syscall_doc; // RFC-0.50-002: the published syscall tables are compared with `SyscallNumber`
pub mod syscall_table; // `syscall-surface`'s two parsers, shared with `rfc-evidence`
pub mod toolchain;
pub mod xtask_commands; // RFC-0.57-002 A1/A2: E-179, the recovery guide sent an operator to commands that do not exist
pub mod xtask_help; // E-147: `cargo xtask --help` named 19 of 39 subcommands, one the README itself told the reader to run among the missing

/// The names of every subcheck, in the order Gate 12 reports them.
///
/// Added at RFC-0.30-003's review. `crates/fjell-tools`'s Gate 12 line
/// carried its own hand-typed copy of this list, and adding
/// `toolchain-declarations` made that copy stale the moment it landed —
/// the same duplicate-list defect the dispatcher in this crate's `main.rs`
/// had until RFC-0.30-002's review, one crate over. Gate 12 now renders
/// this constant, and `main.rs` asserts its own `ALL_SUBCHECKS` agrees
/// with it, so a subcheck cannot be added to one and not the
/// other.
pub const SUBCHECK_NAMES: &[&str] = &[
    "syscall-surface",
    "errata-limitations",
    "rfc-status-folder",
    "handoff-status",
    "errata-tracking",
    "version-currency",
    "doc-links",
    "doc-counts",
    "standards-mapping",
    "evidence",
    "toolchain-declarations",
    "summary-completeness",
    "prose-in-the-book",
    "no-stub-pages",
    "unique-doc-directory-names",
    "historical-status-lines",
    "security-advisories",
    "ci-test-jobs",
    "capability-topology",
    "readiness-summary",
    "closed-erratum-prose",
    "threat-model",
    "rfc-evidence",
    "repo-scope",
    "rfc-policy",
    "authority-funnel",
    "xtask-help",
    "landing-page",
    "bootstrap-leases",
    "release-records",
    "qemu-records",
    "syscall-doc",
    "dead-tests",
    "service-table",
    "ci-census",
    "ships-in",
    "procedure-exercised",
    "changelog",
    "xtask-commands",
    "process-by-name",
    "sdk-examples",
    "page-stamps",
    "roadmap-currency",
    "normative-text",
];
