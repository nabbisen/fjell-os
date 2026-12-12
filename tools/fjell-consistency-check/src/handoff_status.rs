//! Slice 4 (RFC-v0.22-001): the `handoff-status` subcheck.
//!
//! Each `rfcs/handoffs/<RFC>/implementation-handoff.md` declares its Status
//! as "inherited from the governing RFC". This subcheck verifies the
//! inheritance actually holds: the handoff's own Status keyword must match
//! its governing RFC's current Status keyword. This is exactly RFC-v0.22-001
//! Motivation instance 4 — a handoff stayed `Proposed` after its governing
//! RFC moved to `Implemented`.
//!
//! RFC-0.30-002 R2 diagnosis: E-038's own repro table describes this
//! subcheck as printing "nothing" when `rfcs/accepted/` is moved aside.
//! Reproduced directly, twice, against the exact commits involved, and
//! that is not what happens: it either (a) prints a real, if unnamed,
//! `... links to governing RFC ... which could not be read` message, if
//! some live handoff's Governing RFC link currently resolves into the
//! missing folder, or (b) **passes** — incorrectly — if none currently
//! does. (b) is the real defect, and it is worse than silence: unlike
//! `rfc-status-folder`/`errata-tracking`/`doc-counts`, which enumerate
//! `rfcs/{proposed,accepted,done}` directly and so notice a missing one
//! unconditionally, this subcheck only ever touched those folders
//! incidentally, through whichever RFC a handoff happened to cite. Right
//! after a release cut — the exact moment `rfcs/accepted/` is emptiest and
//! likeliest to vanish from a fresh clone, per E-038's own history — no
//! handoff yet cites anything in it, and this subcheck would pass on a
//! clone missing the folder entirely. Fixed below by checking all three
//! lifecycle folders directly, matching the others, rather than waiting to
//! notice one by accident.

use crate::status::extract_status_keyword;
use std::fs;
use std::process::ExitCode;

const PROPOSED_DIR: &str = "rfcs/proposed";
const ACCEPTED_DIR: &str = "rfcs/accepted";
const DONE_DIR: &str = "rfcs/done";
/// RFC-0.55-005 Item E (E-R5): superseded RFCs live here and their handoffs stay (`RFC-0.26-002`, `-003`).
/// It is in the search set, not an exemption: those handoffs are correctly named handoffs of correctly
/// archived RFCs.
const ARCHIVE_DIR: &str = "rfcs/archive";
/// The folders whose RFC files' derived names a handoff directory may carry.
const RFC_FOLDERS: [&str; 4] = [PROPOSED_DIR, ACCEPTED_DIR, DONE_DIR, ARCHIVE_DIR];
use crate::status::{HANDOFF_FILE, HANDOFFS_DIR, handoff_dir_name};
const NAME: &str = "handoff-status";

pub fn check() -> ExitCode {
    check_in(std::path::Path::new(""))
}

/// [`check`] against the tree rooted at `root` (the empty path is the current directory, so messages keep
/// their repository-relative form). Tests run it on a scratch tree, so the wiring -- not only the pure
/// helpers -- is held to account.
pub fn check_in(root: &std::path::Path) -> ExitCode {
    let at = |rel: &str| root.join(rel).to_string_lossy().to_string();
    if let Err(e) = crate::status::vocabulary() {
        eprintln!("{NAME}: FAIL — {e}");
        return ExitCode::FAILURE;
    }
    // A Governing RFC link can resolve into any of the lifecycle folders depending on where that RFC
    // currently lives. Verify all of them are readable unconditionally, the same way the other three
    // E-038 subchecks do -- not only when a handoff's link happens to touch one of them.
    // RFC-0.55-005 Item E: and collect the RFC file names of all four folders, whose derived handoff
    // directory names are the only names a directory under `rfcs/handoffs/` may have.
    let mut derived: Vec<String> = Vec::new();
    for dir in RFC_FOLDERS {
        let Some(entries) = crate::read_dir_named(NAME, &at(dir)) else {
            return ExitCode::FAILURE;
        };
        for e in entries.filter_map(|e| e.ok()) {
            let name = e.file_name().to_string_lossy().to_string();
            if !fjell_consistency_check::readme_counts::NON_RFC_FILES.contains(&name.as_str())
                && let Some(d) = handoff_dir_name(&name)
                && e.path().extension().is_some_and(|x| x == "md")
            {
                derived.push(d.to_string());
            }
        }
    }

    let Some(entries) = crate::read_dir_named(NAME, &at(HANDOFFS_DIR)) else {
        return ExitCode::FAILURE;
    };
    let mut dirs: Vec<_> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();

    let dir_names: Vec<String> = dirs
        .iter()
        .filter_map(|d| d.file_name().map(|n| n.to_string_lossy().to_string()))
        .collect();
    let underived = underived_handoff_dirs(&dir_names, &derived);

    let mut pairs: Vec<(String, String, String)> = Vec::new();
    for dir in dirs {
        let handoff_path = dir.join(HANDOFF_FILE);
        let Some(handoff_src) = crate::read_file(NAME, &handoff_path.to_string_lossy()) else {
            return ExitCode::FAILURE;
        };
        let Some(rel_link) = extract_governing_rfc_link(&handoff_src) else {
            eprintln!(
                "{NAME}: FAIL — {} has no '**Governing RFC:**' link",
                handoff_path.display()
            );
            return ExitCode::FAILURE;
        };
        let governing_path = dir.join(&rel_link);
        let Ok(governing_src) = fs::read_to_string(&governing_path) else {
            eprintln!(
                "{NAME}: FAIL — {} links to governing RFC {} which could not be read",
                handoff_path.display(),
                governing_path.display()
            );
            return ExitCode::FAILURE;
        };
        pairs.push((
            handoff_path.to_string_lossy().to_string(),
            handoff_src,
            governing_src,
        ));
    }
    let refs: Vec<(&str, &str, &str)> = pairs
        .iter()
        .map(|(p, h, g)| (p.as_str(), h.as_str(), g.as_str()))
        .collect();
    report(&refs, underived, Some(dir_names.len()))
}

/// RFC-0.55-005 Item E (E-167): the handoff directories (names under `rfcs/handoffs/`) that **no RFC file
/// derives** ([`handoff_dir_name`] -- the function `rfc promote` finds a handoff by), as one message each.
/// `derived` is the derived name of every RFC file in `proposed/`, `accepted/`, `done/` and `archive/`.
///
/// **One direction only**: not every RFC has a handoff, and a symmetric check would be red on an honest
/// tree and "fixed" with an exemption list. `rfc promote` already refuses an RFC *it promotes* that has no
/// handoff, which is where that rule lives.
///
/// **No example is named here, on purpose.** The one that stood here -- RFC-0.55-003, "deliberately has
/// none" -- acquired a handoff during 0.56, and this sentence and the PASS line below both went false
/// while the subcheck stayed green. An illustration in a diagnostic is hand-maintained state; the dated
/// records that describe the 0.55 tree (RFC-0.55-005 and its handoff) are correct about *then* and are
/// not edited.
pub fn underived_handoff_dirs(dirs: &[String], derived: &[String]) -> Vec<String> {
    dirs.iter()
        .filter(|d| !derived.contains(d))
        .map(|d| {
            format!(
                "{HANDOFFS_DIR}/{d}/: no RFC file in proposed/, accepted/, done/ or archive/ derives this \
                handoff directory name (an RFC's handoff is `{HANDOFFS_DIR}/<its file name without .md>/\
                {HANDOFF_FILE}`, which is the path `rfc promote` looks for and refuses on)"
            )
        })
        .collect()
}

/// Core comparison, pure in its inputs for testing with synthetic fixtures.
/// Each tuple is `(handoff path label, handoff content, governing RFC content)`. Tests only: the subcheck
/// itself goes through [`report`], which also carries the directory-name findings.
#[cfg(test)]
pub fn run_check(pairs: &[(&str, &str, &str)]) -> ExitCode {
    report(pairs, Vec::new(), None)
}

fn report(
    pairs: &[(&str, &str, &str)],
    mut problems: Vec<String>,
    dirs_checked: Option<usize>,
) -> ExitCode {
    for (path, handoff_src, governing_src) in pairs {
        let Some(handoff_status) = extract_status_keyword(handoff_src) else {
            problems.push(format!("{path}: no Status field found in the handoff"));
            continue;
        };
        let Some(governing_status) = extract_status_keyword(governing_src) else {
            problems.push(format!(
                "{path}: governing RFC has no Status field to inherit"
            ));
            continue;
        };
        if handoff_status != governing_status {
            problems.push(format!(
                "{path}: handoff Status is {handoff_status:?} but governing RFC Status is {governing_status:?}"
            ));
        }
        // RFC-0.55-004 B-R4 (E-164): the handoff of an `Accepted` RFC has one line 5, the one `rfc promote`
        // reads. Only `Accepted` is bound (B-D4's reasoning): a `Proposed` handoff is never parsed by a cut.
        if governing_status == "Accepted" {
            // RFC-0.55-004 B-R5 (E-165): and one line 3, the governing-RFC link the cut rewrites. The
            // RFC's file name is the link's own last segment (the link is checked to resolve elsewhere).
            let line3 = handoff_src.lines().nth(2).unwrap_or("");
            let rfc_file = extract_governing_rfc_link(handoff_src)
                .map(|l| l.rsplit('/').next().unwrap_or("").to_string())
                .unwrap_or_default();
            if !crate::status::accepted_handoff_governing_line_ok(line3, &rfc_file) {
                problems.push(format!(
                    "{path}: line 3 is {line3:?}, but the handoff of an Accepted RFC must have a \
                    `**Governing RFC:**` line there linking `(../../accepted/<the RFC's file>)` \
                    (`rfc promote` reads that line and refuses anything else)"
                ));
            }
            let line5 = handoff_src.lines().nth(4).unwrap_or("");
            if !crate::status::accepted_handoff_line_ok(line5) {
                problems.push(format!(
                    "{path}: line 5 is {line5:?}, but the handoff of an Accepted RFC must have exactly \
                    `**Status:** inherited from the governing RFC (Accepted, …)` there, ending in `)` \
                    (`rfc promote` reads that line and refuses anything else)"
                ));
            }
        }
    }
    if problems.is_empty() {
        match dirs_checked {
            Some(n) => println!(
                "handoff-status: PASS ({} handoffs checked; {n} handoff directories under rfcs/handoffs/, each \
                the derived name of an RFC file in proposed/, accepted/, done/ or archive/. NOT checked: that \
                every RFC has a handoff -- only `rfc promote` asks that, of what it promotes -- or the \
                contents of a handoff beyond the lines the cut reads)",
                pairs.len()
            ),
            None => println!("handoff-status: PASS ({} handoffs checked)", pairs.len()),
        }
        ExitCode::SUCCESS
    } else {
        eprintln!("handoff-status: FAIL");
        for p in &problems {
            eprintln!("  {p}");
        }
        ExitCode::FAILURE
    }
}

/// Parse `**Governing RFC:** [label](relative/path.md)` and return the
/// relative path, which is resolved relative to the handoff file's own
/// directory by the caller.
fn extract_governing_rfc_link(src: &str) -> Option<String> {
    let line = src.lines().find(|l| l.contains("**Governing RFC:**"))?;
    let open = line.find('(')?;
    let close = line[open..].find(')')? + open;
    Some(line[open + 1..close].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_governing_rfc_relative_link() {
        let src =
            "**Governing RFC:** [RFC-v0.22-001](../../proposed/RFC-v0.22-001-gate-integrity.md)\n";
        assert_eq!(
            extract_governing_rfc_link(src),
            Some("../../proposed/RFC-v0.22-001-gate-integrity.md".to_string())
        );
    }

    #[test]
    fn matching_status_passes() {
        let handoff = "**Status:** inherited from the governing RFC — **Implemented (v0.21.3)**\n";
        let governing = "**Status:** Implemented (v0.21.3)\n";
        let pairs = [("h.md", handoff, governing)];
        assert_eq!(run_check(&pairs), ExitCode::SUCCESS);
    }

    /// Required failure demonstration: the recorded live instance — a
    /// handoff whose inherited Status stayed `Proposed` after its
    /// governing RFC moved to `Implemented`.
    #[test]
    fn stale_proposed_handoff_after_rfc_implemented_fails() {
        let handoff = "**Status:** inherited from the governing RFC (Proposed — under review)\n";
        let governing = "**Status:** Implemented (v0.21.3)\n";
        let pairs = [("h.md", handoff, governing)];
        assert_eq!(
            run_check(&pairs),
            ExitCode::FAILURE,
            "a handoff whose Status disagrees with its governing RFC must fail the check"
        );
    }

    /// RFC-0.55-004 B-R4: a handoff whose RFC is `Accepted` passes in the form the cut reads...
    #[test]
    fn an_accepted_handoff_in_the_canonical_form_passes() {
        let h = "# h\n\n**Governing RFC:** [x](../../accepted/x.md)\n**Milestone:** 0.55\n**Status:** inherited from the governing RFC (Accepted, 2026-12-05)\n";
        let g = "# x\n\n**Status:** Accepted — accepted 2026-12-05\n";
        assert_eq!(run_check(&[("h.md", h, g)]), ExitCode::SUCCESS);
    }

    /// ...and the loose forms -- which passed the gate and were refused by the cut -- now fail it.
    #[test]
    fn a_loose_accepted_handoff_line_5_that_the_cut_refuses_now_fails_the_gate() {
        let g = "# x\n\n**Status:** Accepted — accepted 2026-12-05\n";
        for line5 in [
            "**Status:** inherited from the governing RFC — Accepted by the owner, 2026-12-05",
            "**Status:** inherited from the governing RFC (Accepted by the owner)",
            "**Status:** inherited from the governing RFC (Accepted, 2026-12-05) — note",
            "**Status:** inherited from the governing RFC (Accepted, 2026-12-05",
            "**Status:** inherited from the governing RFC (Accepted)",
            "**Status:** inherited from the governing RFC (Proposed, 2026-12-05)",
            "**Status:** inherited from the governing RFC",
        ] {
            let h = format!(
                "# h\n\n**Governing RFC:** [x](../../accepted/x.md)\n**Milestone:** 0.55\n{line5}\n"
            );
            assert_eq!(
                run_check(&[("h.md", h.as_str(), g)]),
                ExitCode::FAILURE,
                "{line5}"
            );
        }
        // the right text on the wrong line is not line 5
        let h = "# h\n**Status:** inherited from the governing RFC (Accepted, 2026-12-05)\n\n\n\n";
        assert_eq!(run_check(&[("h.md", h, g)]), ExitCode::FAILURE);
    }

    /// RFC-0.55-004 B-R5 (E-165): the governing-RFC link is on **line 3**, where the cut reads and rewrites
    /// it. With it on line 4 the gate passed and the cut refused; now the gate fails it too.
    #[test]
    fn an_accepted_handoff_whose_governing_link_is_not_on_line_3_fails() {
        let g = "# x\n\n**Status:** Accepted — accepted 2026-12-05\n";
        let l5 = "**Status:** inherited from the governing RFC (Accepted, 2026-12-05)";
        // control: on line 3, passes
        let ok = format!(
            "# h\n\n**Governing RFC:** [x](../../accepted/x.md)\n**Milestone:** 0.55\n{l5}\n"
        );
        assert_eq!(run_check(&[("h.md", ok.as_str(), g)]), ExitCode::SUCCESS);
        // the link on line 4 (line 3 something else), and each other way it can differ
        for h in [
            format!(
                "# h\n\n**Milestone:** 0.55\n**Governing RFC:** [x](../../accepted/x.md)\n{l5}\n"
            ),
            format!("# h\n\nGoverning RFC: [x](../../accepted/x.md)\n**Milestone:** 0.55\n{l5}\n"),
            format!(
                "# h\n\n- **Governing RFC:** [x](../../accepted/x.md)\n**Milestone:** 0.55\n{l5}\n"
            ),
            format!("# h\n\n**Governing RFC:** [x](../../done/x.md)\n**Milestone:** 0.55\n{l5}\n"),
            format!(
                "# h\n\n**Governing RFC:** [x](../../accepted/x.md\n**Milestone:** 0.55\n{l5}\n"
            ),
        ] {
            assert_eq!(
                run_check(&[("h.md", h.as_str(), g)]),
                ExitCode::FAILURE,
                "{h}"
            );
        }
    }

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// RFC-0.55-005 Item E (E-167): a directory no RFC file derives is named; derived ones are not.
    #[test]
    fn a_handoff_directory_no_rfc_derives_is_named() {
        let derived = strs(&[
            "RFC-0.55-004-what-ships",
            "RFC-0.26-002-abdd-path-synchronisation",
        ]);
        // control: both derived (the second is an archive/ RFC's handoff) -> nothing
        let ok = strs(&[
            "RFC-0.55-004-what-ships",
            "RFC-0.26-002-abdd-path-synchronisation",
        ]);
        assert_eq!(underived_handoff_dirs(&ok, &derived), Vec::<String>::new());
        // the E-167 shape: a directory named for what the RFC says, not for its file
        let bad = strs(&[
            "RFC-0.55-004-what-ships",
            "RFC-0.55-005-one-source-for-who-does-what",
        ]);
        let msgs = underived_handoff_dirs(&bad, &derived);
        assert_eq!(msgs.len(), 1, "{msgs:?}");
        assert!(
            msgs[0].contains("RFC-0.55-005-one-source-for-who-does-what"),
            "{msgs:?}"
        );
        assert!(msgs[0].contains("rfc promote"), "{msgs:?}");
        // near misses are not matches: a prefix, a case change, the `.md` left on
        for near in [
            "RFC-0.55-004",
            "rfc-0.55-004-what-ships",
            "RFC-0.55-004-what-ships.md",
        ] {
            assert_eq!(
                underived_handoff_dirs(&strs(&[near]), &derived).len(),
                1,
                "{near}"
            );
        }
    }

    /// The real tree, through the constants the subcheck itself searches: no handoff directory is unmatched,
    /// and **the two `archive/`-pointing handoffs (E-R5) are among the matches**, not exempted from them.
    #[test]
    fn the_real_handoff_directories_are_all_derived_including_the_archive_ones() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut derived = Vec::new();
        for f in RFC_FOLDERS {
            for e in fs::read_dir(root.join(f)).unwrap().flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.ends_with(".md")
                    && !fjell_consistency_check::readme_counts::NON_RFC_FILES.contains(&n.as_str())
                {
                    derived.push(handoff_dir_name(&n).unwrap().to_string());
                }
            }
        }
        let dirs: Vec<String> = fs::read_dir(root.join(HANDOFFS_DIR))
            .unwrap()
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert!(
            dirs.len() > 100,
            "the real tree was not read: {}",
            dirs.len()
        );
        assert_eq!(
            underived_handoff_dirs(&dirs, &derived),
            Vec::<String>::new()
        );
        for archived in [
            "RFC-0.26-002-abdd-path-synchronisation",
            "RFC-0.26-003-ipc-blocked-recv-rendezvous",
        ] {
            assert!(
                dirs.iter().any(|d| d == archived),
                "{archived} is a handoff directory"
            );
            assert!(
                derived.iter().any(|d| d == archived),
                "{archived} is matched by an RFC file"
            );
        }
    }

    /// The gate's **wiring** on a scratch tree: a handoff directory no RFC file derives fails the subcheck;
    /// the same tree with the directory named for its RFC file passes; and a handoff whose RFC is in
    /// `archive/` passes too (E-R5). This is what a mutation of `check_in` itself is held to.
    #[test]
    fn check_in_fails_a_misnamed_handoff_directory_and_passes_the_derived_and_archived_ones() {
        let root =
            std::env::temp_dir().join(format!("fjell-handoff-status-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for d in [
            "rfcs/proposed",
            "rfcs/accepted",
            "rfcs/done",
            "rfcs/archive",
            "rfcs/handoffs",
        ] {
            fs::create_dir_all(root.join(d)).unwrap();
        }
        let rfc = "# x\n\n**Status:** Accepted — accepted 2026-12-05\n";
        fs::write(root.join("rfcs/accepted/RFC-0.55-009-thing.md"), rfc).unwrap();
        fs::write(root.join("rfcs/accepted/README.md"), "# keeper\n").unwrap();
        let archived = "# x\n\n**Status:** Superseded\n";
        fs::write(root.join("rfcs/archive/RFC-0.26-002-old.md"), archived).unwrap();
        let handoff = |link: &str| {
            format!(
                "# h\n\n**Governing RFC:** [x]({link})\n**Milestone:** 0.55\n**Status:** inherited from the governing RFC (Accepted, 2026-12-05)\n"
            )
        };
        let arch_handoff = "# h\n\n**Governing RFC:** [x](../../archive/RFC-0.26-002-old.md)\n**Milestone:** 0.26\n**Status:** inherited from the governing RFC (Superseded)\n";
        let write = |dir: &str, text: &str| {
            let d = root.join("rfcs/handoffs").join(dir);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join(HANDOFF_FILE), text).unwrap();
        };
        write("RFC-0.26-002-old", arch_handoff);
        // misnamed: named for what the RFC says, not for its file
        write(
            "RFC-0.55-009-the-thing-by-another-name",
            &handoff("../../accepted/RFC-0.55-009-thing.md"),
        );
        assert_eq!(
            check_in(&root),
            ExitCode::FAILURE,
            "a directory no RFC file derives must fail"
        );
        // the same handoff in the derived directory: green
        fs::remove_dir_all(root.join("rfcs/handoffs/RFC-0.55-009-the-thing-by-another-name"))
            .unwrap();
        write(
            "RFC-0.55-009-thing",
            &handoff("../../accepted/RFC-0.55-009-thing.md"),
        );
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        // one direction only: an RFC with no handoff is not a problem
        fs::write(root.join("rfcs/accepted/RFC-0.55-010-no-handoff.md"), rfc).unwrap();
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        let _ = fs::remove_dir_all(&root);
    }

    /// One direction only (E-R4): an RFC with no handoff is not a problem.
    #[test]
    fn an_rfc_with_no_handoff_is_not_a_problem() {
        let derived = strs(&[
            "RFC-0.55-003-no-handoff-by-design",
            "RFC-0.55-004-what-ships",
        ]);
        assert_eq!(
            underived_handoff_dirs(&strs(&["RFC-0.55-004-what-ships"]), &derived),
            Vec::<String>::new()
        );
        assert_eq!(underived_handoff_dirs(&[], &derived), Vec::<String>::new());
    }

    /// A misnamed directory fails the whole subcheck (not only the message).
    #[test]
    fn a_misnamed_directory_fails_the_check() {
        let h = "# h\n\n**Governing RFC:** [x](../../accepted/x.md)\n**Milestone:** 0.55\n**Status:** inherited from the governing RFC (Accepted, 2026-12-05)\n";
        let g = "# x\n\n**Status:** Accepted — accepted 2026-12-05\n";
        let pairs = [("h.md", h, g)];
        assert_eq!(report(&pairs, Vec::new(), Some(1)), ExitCode::SUCCESS);
        let bad = underived_handoff_dirs(&strs(&["wrong"]), &strs(&["right"]));
        assert_eq!(report(&pairs, bad, Some(1)), ExitCode::FAILURE);
    }

    /// B-D4's reasoning: only an `Accepted` RFC's handoff is bound; `Proposed` stays free.
    #[test]
    fn a_proposed_handoffs_line_5_is_not_bound() {
        let h = "# h\n\n**Governing RFC:** [x](y)\n**Milestone:** 0.55\n**Status:** inherited from the governing RFC (Proposed — whatever prose, 2026-12-05)\n";
        let g = "# x\n\n**Status:** Proposed — awaiting owner acceptance\n";
        assert_eq!(run_check(&[("h.md", h, g)]), ExitCode::SUCCESS);
    }

    #[test]
    fn both_proposed_passes() {
        let handoff = "**Status:** inherited from the governing RFC (Proposed — accepted for implementation)\n";
        let governing = "**Status:** Proposed — accepted for implementation\n";
        let pairs = [("h.md", handoff, governing)];
        assert_eq!(run_check(&pairs), ExitCode::SUCCESS);
    }
}
