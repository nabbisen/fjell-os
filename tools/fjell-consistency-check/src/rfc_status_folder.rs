//! Slice 4 (RFC-v0.22-001): the `rfc-status-folder` subcheck.
//!
//! **The folder is the source of truth for an RFC's lifecycle state** — RFC
//! 000, § Folder layout. `proposed/` holds RFCs under review (`Proposed`);
//! `accepted/` holds RFCs signed off but not yet shipped (`Accepted`);
//! `done/` holds RFCs that shipped (`Implemented`, `Implemented-with-Errata`);
//! `archive/` holds the ones that never will (`Superseded`, `Withdrawn`).
//! Until 2026-12-31 this check did not read `archive/`, and said that nothing
//! had ever moved there. Two superseded RFCs had, in 0.26 and 0.28.
//!
//! This citation was false from RFC-v0.22-001 until RFC-0.25-002 R2: RFC 000
//! mentioned folders zero times, and this comment (and `rfcs/README.md`)
//! cited it anyway. The citation was removed rather than left standing, and
//! is restored here now that RFC 000's merged successor states the rule
//! this comment was already assuming. A `Status:` field that disagrees with
//! its own folder is the "status field that lies" anti-pattern RFC 000
//! exists to prevent.
//!
//! A handful of files carry no `Status:` field at all, by documented
//! design (the lifecycle policy document itself, and the v0.7.x patch-set
//! index page) — those are skipped, not failed.

use std::fs;
use std::process::ExitCode;

// RFC-0.25-002 R1/R3: the 5-folder variant. `proposed/` must not tolerate `Accepted` -- there is a
// folder for it now, and that tolerance would be a hole. **RFC-0.47-002: which states a folder allows is
// not listed here.** It is the `Folder` column of RFC 000's state table (`status::vocabulary`), so the
// words are legal because the policy defines them, not because a constant in this file says so.

/// A folder's keeper file (`README.md`, `v0.7.x-index.md`): present so the folder survives a clone, and not
/// an RFC. The list is `doc-counts`' and `rfc promote`'s own.
fn is_keeper_file(path: &str) -> bool {
    std::path::Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| fjell_consistency_check::readme_counts::NON_RFC_FILES.contains(&n))
}

pub fn check() -> ExitCode {
    let vocab = match crate::status::vocabulary() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("rfc-status-folder: FAIL — {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut files: Vec<(String, String, &str)> = Vec::new();
    for folder in crate::status::FOLDERS {
        let dir = format!("rfcs/{folder}");
        let Some(entries) = crate::read_dir_named("rfc-status-folder", &dir) else {
            return ExitCode::FAILURE;
        };
        let mut paths: Vec<_> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "md"))
            .collect();
        paths.sort();
        for path in paths {
            let content = fs::read_to_string(&path).unwrap_or_default();
            files.push((path.to_string_lossy().to_string(), content, folder));
        }
    }
    let refs: Vec<(&str, &str, &str)> = files
        .iter()
        .map(|(p, c, f)| (p.as_str(), c.as_str(), *f))
        .collect();
    run_check_in(vocab, &refs)
}

/// [`run_check_in`] against the project's own vocabulary.
#[cfg(test)]
pub fn run_check(files: &[(&str, &str, &str)]) -> ExitCode {
    match crate::status::vocabulary() {
        Ok(v) => run_check_in(v, files),
        Err(e) => {
            eprintln!("rfc-status-folder: FAIL — {e}");
            ExitCode::FAILURE
        }
    }
}

/// Core comparison, pure in its inputs for testing with synthetic fixtures.
/// Each tuple is `(path label, file content, the folder it is in: one of `status::FOLDERS`)`; the
/// statuses that folder allows are the policy's `Folder` column.
///
/// **A Status field that names no state the policy defines is a failure.** It used to be skipped as if the
/// file had no Status field (the documented exception), so a status word the policy did not define -- or a
/// defined one misspelled -- passed unseen.
///
/// **RFC-0.55-004 item B (E-164): an RFC in `accepted/` has one line 3.** It must be exactly
/// `**Status:** Accepted — accepted YYYY-MM-DD` ([`crate::status::accepted_line_date`], the parse `rfc
/// promote` also calls). The word alone used to be enough, so a form the cut refuses sat green through
/// several commits. Only `accepted/` is bound: a `Proposed` RFC's line 3 is never parsed by a cut and stays
/// free, and `done/`'s `Implemented` lines are not back-filled. The folder's keeper files are not RFCs.
pub fn run_check_in(vocab: &crate::status::Vocabulary, files: &[(&str, &str, &str)]) -> ExitCode {
    let (problems, checked) = problems_in(vocab, files);
    if problems.is_empty() {
        println!("rfc-status-folder: PASS ({checked} RFCs checked)");
        ExitCode::SUCCESS
    } else {
        eprintln!("rfc-status-folder: FAIL");
        for p in &problems {
            eprintln!("  {p}");
        }
        ExitCode::FAILURE
    }
}

/// [`run_check_in`]'s judgement: every problem, and how many files had a Status field that was checked.
pub fn problems_in(
    vocab: &crate::status::Vocabulary,
    files: &[(&str, &str, &str)],
) -> (Vec<String>, usize) {
    let mut problems = Vec::new();
    let mut checked = 0usize;
    for (path, content, folder) in files {
        let allowed = vocab.names_in(folder);
        if *folder == "accepted" && !is_keeper_file(path) {
            let line3 = content.lines().nth(2).unwrap_or("");
            if crate::status::accepted_line_date(line3).is_none() {
                problems.push(format!(
                    "{path}: line 3 is {line3:?}, but an RFC in accepted/ must have exactly \
                    `**Status:** Accepted — accepted YYYY-MM-DD` there (`rfc promote` reads that \
                    line and refuses anything else; attribution belongs on the `Tracks` or \
                    `Milestone` line)"
                ));
            }
        }
        let Some(line) = crate::status::status_field_line(content) else {
            continue; // documented exception: no Status field at all
        };
        let Some(found) = vocab.keyword_in(line) else {
            problems.push(format!(
                "{path}: Status field `{}` names no state RFC 000 defines",
                line.trim()
            ));
            continue;
        };
        checked += 1;
        if !allowed.contains(&found) {
            problems.push(format!(
                "{path}: Status is {found:?}, but its folder only allows {allowed:?}"
            ));
        }
    }
    (problems, checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A three-line RFC whose **line 3** is `status` -- where `rfc promote` and (since RFC-0.55-004) this
    /// check read it. The earlier fixtures were one line long, so line 3 did not exist.
    fn rfc(status: &str) -> String {
        format!("# RFC-0.0-001: x\n\n{status}\n**Milestone:** 0.0\n")
    }

    /// The problems `problems_in` reports for one file in `folder`.
    fn problems_of(folder: &str, content: &str) -> Vec<String> {
        let v = crate::status::vocabulary().expect("policy parses");
        let name = if folder == "done" {
            "X.md"
        } else {
            "RFC-0.0-001-x.md"
        };
        let path = format!("rfcs/{folder}/{name}");
        problems_in(v, &[(path.as_str(), content, folder)]).0
    }

    #[test]
    fn proposed_rfc_with_proposed_status_passes() {
        let files = [("rfcs/proposed/X.md", "**Status:** Proposed\n", "proposed")];
        assert_eq!(run_check(&files), ExitCode::SUCCESS);
    }

    #[test]
    fn done_rfc_with_implemented_status_passes() {
        let files = [(
            "rfcs/done/X.md",
            "**Status:** Implemented (v0.5.0)\n",
            "done",
        )];
        assert_eq!(run_check(&files), ExitCode::SUCCESS);
    }

    /// RFC-0.25-002 R3 failure demonstration (1 of 2): an `Accepted` RFC left
    /// behind in `proposed/`. Legal before the 5-folder variant, a hole after.
    #[test]
    fn accepted_rfc_left_in_proposed_fails() {
        let files = [(
            "rfcs/proposed/X.md",
            "**Status:** Accepted — by the owner, 2026-08-03\n",
            "proposed",
        )];
        assert_eq!(run_check(&files), ExitCode::FAILURE);
    }

    /// RFC-0.25-002 R3 failure demonstration (2 of 2): a `Proposed` RFC placed
    /// in `accepted/` — the opposite direction, which a one-way check misses.
    #[test]
    fn proposed_rfc_placed_in_accepted_fails() {
        let text = rfc("**Status:** Proposed — awaiting owner acceptance");
        let p = problems_of("accepted", &text);
        assert!(
            p.iter().any(|m| m.contains("its folder only allows")),
            "the folder disagreement must be named, not only the line-3 form: {p:?}"
        );
        assert_eq!(
            run_check(&[("rfcs/accepted/X.md", text.as_str(), "accepted")]),
            ExitCode::FAILURE
        );
    }

    /// RFC-0.55-004 B-R3: the canonical form is the passing case.
    #[test]
    fn accepted_rfc_in_the_canonical_form_passes() {
        let text = rfc("**Status:** Accepted — accepted 2026-08-03");
        assert_eq!(problems_of("accepted", &text), Vec::<String>::new());
        assert_eq!(
            run_check(&[("rfcs/accepted/X.md", text.as_str(), "accepted")]),
            ExitCode::SUCCESS
        );
    }

    /// RFC-0.55-004 B-R3 (E-164): **this was `accepted_rfc_in_accepted_passes`, asserting SUCCESS.** The
    /// fixture is the loose form -- attribution in line 3 -- that `rfc promote` refuses at the cut. It is
    /// kept, with its polarity reversed, because it is the evidence that the gate no longer accepts what
    /// the cut refuses. Editing it into the canonical form would delete that evidence.
    #[test]
    fn the_loose_accepted_form_the_cut_refuses_now_fails_the_gate() {
        let text = rfc("**Status:** Accepted — by the owner, 2026-08-03");
        let p = problems_of("accepted", &text);
        assert_eq!(p.len(), 1, "exactly the line-3 problem: {p:?}");
        assert!(
            p[0].contains("line 3 is") && p[0].contains("YYYY-MM-DD"),
            "{p:?}"
        );
        assert_eq!(
            run_check(&[("rfcs/accepted/X.md", text.as_str(), "accepted")]),
            ExitCode::FAILURE
        );
    }

    /// Every way line 3 can differ from the form -- the same list `rfc promote`'s own refusal test walks.
    #[test]
    fn every_other_form_of_an_accepted_line_3_is_refused() {
        for bad in [
            "**Status:** Accepted - accepted 2026-11-12", // hyphen
            "**Status:** Accepted — accepted 2026-1-12",  // not a date shape
            "**Status:** Accepted — accepted 2026-11-12 (note)",
            "**Status:** Accepted — accepted 2026-11-12 ",
            "**Status:** Accepted — accepted",
            "**Status:** Accepted",
            "**Status:** Accepted — accepted by the owner, 2026-11-12",
            "Status: Accepted — accepted 2026-11-12",
            " **Status:** Accepted — accepted 2026-11-12",
            "**Status:** Accepted — Accepted 2026-11-12",
            "**Status:** Proposed — accepted 2026-11-12",
            "**Status:** Implemented (0.43.0) — accepted 2026-11-12",
        ] {
            let p = problems_of("accepted", &rfc(bad));
            assert!(
                p.iter().any(|m| m.contains("line 3 is")),
                "{bad:?} must be refused for its line 3: {p:?}"
            );
        }
    }

    /// The form is on **line 3**: the right text on line 2 or 4 is not it.
    #[test]
    fn the_canonical_text_on_the_wrong_line_is_refused() {
        let ok = "**Status:** Accepted — accepted 2026-08-03";
        for text in [
            format!("{ok}\n\n# t\n"),
            format!("# t\n{ok}\n\n"),
            format!("# t\n\n\n{ok}\n"),
            format!("# t\n\n"),
            String::new(),
        ] {
            let p = problems_of("accepted", &text);
            assert!(p.iter().any(|m| m.contains("line 3 is")), "{text:?}: {p:?}");
        }
    }

    /// B-D4: the rule binds `accepted/` and nothing else. A `Proposed` RFC's line 3 and `done/`'s
    /// `Implemented` lines stay free.
    #[test]
    fn the_rule_binds_accepted_and_nothing_else() {
        let proposed = rfc("**Status:** Proposed — awaiting owner acceptance, drafted by someone");
        assert_eq!(problems_of("proposed", &proposed), Vec::<String>::new());
        let done = rfc("**Status:** Implemented (v0.5.0) — by the owner, 2026-08-03");
        assert_eq!(problems_of("done", &done), Vec::<String>::new());
    }

    /// An RFC in `accepted/` with no Status field at all is not "the documented exception" -- that is for
    /// two named files -- and `rfc promote` refuses it.
    #[test]
    fn an_accepted_rfc_with_no_status_line_is_refused_but_a_keeper_file_is_not() {
        let v = crate::status::vocabulary().expect("policy parses");
        let body = "# no status here\n";
        let (p, _) = problems_in(v, &[("rfcs/accepted/RFC-0.0-001-x.md", body, "accepted")]);
        assert!(p.iter().any(|m| m.contains("line 3 is")), "{p:?}");
        for keeper in ["README.md", "v0.7.x-index.md"] {
            let path = format!("rfcs/accepted/{keeper}");
            let (p, _) = problems_in(v, &[(path.as_str(), body, "accepted")]);
            assert_eq!(p, Vec::<String>::new(), "{keeper}");
        }
    }

    /// Required failure demonstration: the recorded live instance —
    /// an RFC filed under `rfcs/done/` whose Status field still reads
    /// `Accepted`, never updated to `Implemented`.
    #[test]
    fn done_rfc_with_accepted_status_fails() {
        let files = [(
            "rfcs/done/RFC-v0.17-001-trust-anchor-provisioning.md",
            "**Status:** Accepted (design options — requires architect decision)\n",
            "done",
        )];
        assert_eq!(
            run_check(&files),
            ExitCode::FAILURE,
            "an RFC in done/ with an unfinished Status must fail the check"
        );
    }

    /// The archive holds what will never ship. Its Status field is judged like every other folder's.
    #[test]
    fn a_superseded_rfc_belongs_in_the_archive_and_nowhere_else() {
        let text = rfc("**Status:** Superseded by RFC-0.26-004 — its premise was false");
        assert_eq!(problems_of("archive", &text), Vec::<String>::new());
        for folder in ["proposed", "accepted", "done"] {
            let p = problems_of(folder, &text);
            assert!(
                p.iter().any(|m| m.contains("its folder only allows")),
                "{folder}: {p:?}"
            );
        }
        let shipped = rfc("**Status:** Implemented (v0.5.0)");
        let p = problems_of("archive", &shipped);
        assert!(
            p.iter().any(|m| m.contains("its folder only allows")),
            "{p:?}"
        );
    }

    #[test]
    fn proposed_rfc_with_implemented_status_fails() {
        let files = [(
            "rfcs/proposed/X.md",
            "**Status:** Implemented (v0.5.0)\n",
            "proposed",
        )];
        assert_eq!(run_check(&files), ExitCode::FAILURE);
    }

    /// RFC-0.47-002: a status word the policy does not define used to be skipped like a missing field.
    #[test]
    fn a_status_word_the_policy_does_not_define_fails() {
        for word in ["Closed (all done)", "Draft", "Impemented"] {
            let content = format!("**Status:** {word}\n");
            let files = [("rfcs/done/X.md", content.as_str(), "done")];
            assert_eq!(run_check(&files), ExitCode::FAILURE, "{word}");
        }
    }

    #[test]
    fn files_with_no_status_field_are_skipped_not_failed() {
        let files = [(
            "rfcs/done/000-rfc-lifecycle-policy.md",
            "# no status field here\n",
            "done",
        )];
        assert_eq!(run_check(&files), ExitCode::SUCCESS);
    }
}
