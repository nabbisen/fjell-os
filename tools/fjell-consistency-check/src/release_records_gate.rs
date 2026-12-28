//! RFC-0.48-003 D5: the `release-records` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::release_records::evaluate`, in the library, where its tests are.

use fjell_consistency_check::closes_claims;
use fjell_consistency_check::criterion9::{self, Exemption};
use fjell_consistency_check::cut_review;
use fjell_consistency_check::exit_criteria::{self, Exemption as TableExemption};
use fjell_consistency_check::release_records::{
    Inputs, WORKFLOW_PATH, evaluate, is_bare_tag, workspace_version,
};
use fjell_consistency_check::required_evidence::{self, Exemption as AnchorExemption};
use std::process::ExitCode;

const NAME: &str = "release-records";

/// `(path, text)` of every `changelog-*.md` page directly under the history directory, sorted by path. The path is the repository-relative
/// one (`docs/src/history/changelog-0.4x.md`), whatever `dir` is rooted at.
pub fn read_history_pages(dir: &str) -> Option<Vec<(String, String)>> {
    let rd = crate::read_dir_named(NAME, dir)?;
    let mut out = Vec::new();
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with("changelog-") && n.ends_with(".md") {
            let text = crate::read_file(NAME, &e.path().to_string_lossy())?;
            out.push((
                format!("{}/{n}", fjell_consistency_check::changelog::HISTORY_DIR),
                text,
            ));
        }
    }
    out.sort();
    Some(out)
}

pub fn check() -> ExitCode {
    check_in(std::path::Path::new(""))
}

/// [`check`] against the tree rooted at `root` (the empty path is the current directory, so messages keep their
/// repository-relative form). A test runs it on a scratch copy, so the reading half -- that each assertion is
/// actually called -- is held to account, not only the library functions.
pub fn check_in(root: &std::path::Path) -> ExitCode {
    let at = |rel: &str| root.join(rel).to_string_lossy().to_string();
    let Some(changelog) = crate::read_file(NAME, &at("CHANGELOG.md")) else {
        return ExitCode::FAILURE;
    };
    let Some(cargo) = crate::read_file(NAME, &at("Cargo.toml")) else {
        return ExitCode::FAILURE;
    };
    let Some(workflow) = crate::read_file(NAME, &at(WORKFLOW_PATH)) else {
        return ExitCode::FAILURE;
    };
    let Some(ws) = workspace_version(&cargo) else {
        eprintln!("{NAME}: FAIL — Cargo.toml has no [workspace.package] version");
        return ExitCode::FAILURE;
    };
    let Some(dir) = crate::read_dir_named(NAME, &at("releases")) else {
        return ExitCode::FAILURE;
    };
    let mut records: Vec<(String, String)> = Vec::new();
    for e in dir.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if let Some(v) = n.strip_suffix(".md")
            && is_bare_tag(v)
        {
            let Some(text) = crate::read_file(NAME, &e.path().to_string_lossy()) else {
                return ExitCode::FAILURE;
            };
            records.push((v.to_string(), text));
        }
    }
    records.sort();
    // RFC-0.57-004: the history pages that hold retired CHANGELOG sections -- the one place `changelog::history_page` names for each version.
    let Some(history) = read_history_pages(&at(fjell_consistency_check::changelog::HISTORY_DIR))
    else {
        return ExitCode::FAILURE;
    };
    // 0.50 small item C: criterion 9 names two runs. Judged beside the structure checks and reported in the same line.
    let c9 = criterion9::evaluate(&records, CRITERION_9_EXEMPTIONS, Some(ws.as_str()));
    // 0.51 small item B: a record carries one evidenced row per exit criterion, the criteria being the cycle document's own table.
    let Some(cycle) = crate::read_file(NAME, &at("docs/src/releasing/v0-release-cycle.md")) else {
        return ExitCode::FAILURE;
    };
    let ec = exit_criteria::evaluate(&records, &cycle, EXIT_CRITERIA_EXEMPTIONS);
    // 0.52 small item A (E-142's remedy): every `closes E-nnn` a record makes resolves to a CLOSED entry in the register.
    let Some(errata) = crate::read_file(NAME, &at("rfcs/ERRATA.md")) else {
        return ExitCode::FAILURE;
    };
    let cl = closes_claims::evaluate(&records, &errata);
    // RFC-0.55-005 Item D (E-166): from the written floor, a record names who reviewed its cut, or says `none` and carries the owner's accepted-risk statement.
    // RFC-0.56-002 D3: from `RESOLVE_FLOOR` the path is also *resolved* -- in the tree this record is published in, which is the checked-in tree
    // and not whatever the working directory happens to hold: an ignored file that exists here (`.git-exclude/...`) is not in a clone.
    let published = |rel: &str| published_in(root, rel);
    let cr = cut_review::evaluate(&records, &published);
    // RFC-0.56-003 Item A (D1-D4): from the written floor, a record anchors every item of `release-handoff.md` section 4 -- the list read from that document.
    let Some(handoff) = crate::read_file(NAME, &at("docs/src/releasing/release-handoff.md")) else {
        return ExitCode::FAILURE;
    };
    let re = required_evidence::evaluate(
        &records,
        &handoff,
        REQUIRED_EVIDENCE_EXEMPTIONS,
        required_evidence::FLOOR,
    );
    match evaluate(&Inputs {
        records: &records,
        changelog: &changelog,
        history: &history,
        workspace_version: &ws,
        workflow: &workflow,
    }) {
        Ok(r) if c9.is_ok() && ec.is_ok() && cl.is_ok() && cr.is_ok() && re.is_ok() => {
            let c = c9.as_ref().unwrap();
            let e = ec.as_ref().unwrap();
            let k = cl.as_ref().unwrap();
            let w = cr.as_ref().unwrap();
            let q = re.as_ref().unwrap();
            println!(
                "{NAME}: PASS ({} release records, each with a CHANGELOG section; {} released sections from the derived floor {} each with a record; \
                 {WORKFLOW_PATH} triggers on exactly the bare tag filter, holds `contents: write` once in a job that needs `verify`, and pins every \
                 action by SHA. This judges the tree: whether a tag is signed, and whether the workflow runs, are `release-preflight`'s and the \
                 first real tag's)",
                r.records, r.sections_checked, r.floor
            );
            println!(
                "{NAME}: criterion 9 -- of the {} records at or above the derived floor {} (the first to name both), {} name a push run and a \
                 dispatch run in their criterion-9 section and {} are exempt by name: {}; the {} below it, up to {}, are not asked (criterion 9 was \
                 first exercised at 0.31.0 and the dispatch step added at 0.32.0). NOT covered: whether an id is a real `ci.yml` run, or the run \
                 was green -- that is the record's table",
                c.records - c.below_floor.len(),
                c.floor,
                c.naming_both,
                c.exempt.len(),
                c.exempt
                    .iter()
                    .map(|(v, why)| format!("{v} ({why})"))
                    .collect::<Vec<_>>()
                    .join("; "),
                c.below_floor.len(),
                c.below_floor.last().map(String::as_str).unwrap_or("?"),
            );
            println!(
                "{NAME}: exit criteria -- the cycle document lists {} criteria; of the {} records at or above the derived floor {} (the first to carry every \
                 row with an evidence cell), {} carry the whole table and {} are exempt by name: {}; the {} below it are not asked. NOT covered: that an \
                 evidence cell is true or is real command output, or that a row's command was run -- a machine can see an empty cell, not a made-up one",
                e.criteria,
                e.records - e.below_floor,
                e.floor,
                e.carrying,
                e.exempt.len(),
                e.exempt
                    .iter()
                    .map(|(v, why)| format!("{v} ({why})"))
                    .collect::<Vec<_>>()
                    .join("; "),
                e.below_floor,
            );
            println!(
                "{NAME}: closes claims -- {} `closes E-nnn` references read in {} of {} records, each resolving to a CLOSED entry in the register; {} possessive \
                 (partial) references, e.g. `E-037's consolidation survivor`, read and not judged. NOT covered: a record that closed an erratum without saying \
                 `closes` (the other direction), and whether a CLOSED entry's closure is itself true",
                k.references, k.records_with_claims, k.records, k.partial
            );
            println!(
                "{NAME}: cut review -- of the {} records, {} are at or above the WRITTEN floor {} (not derived: a floor derived as \"the first record to carry the field\" is \
                 satisfied by nobody ever carrying it) and each of those names a review path ({}) or says `none` with the owner's accepted-risk statement naming the field ({}); \
                 the {} below it, `0.42.0`-`0.54.0` among them, are not asked and are not back-filled. RESOLUTION, a second and later floor {}: of the {} path-naming records, \
                 {} are below it and carry the field without being asked to resolve it (a released record is not edited); of the {} asked, {} name a path that RESOLVES in the checked-in tree \
                 and {} name one that does not and STATE SO and why (`{}`). {}NOT covered: that the review found anything, that the named party \
                 is independent of whoever produced the candidate (an author who names a confederate's path passes), that a path that resolves holds a review \
                 and not a file of that name, that a stated reason is true, or that a `none` carries the owner's own signature",
                w.records,
                w.asked,
                cut_review::FLOOR,
                w.paths,
                w.none,
                w.below_floor,
                cut_review::RESOLVE_FLOOR,
                w.paths,
                w.not_asked_to_resolve,
                w.resolved + w.stated_absent,
                w.resolved,
                w.stated_absent,
                cut_review::NOT_IN_TREE_FIELD,
                if w.resolved + w.stated_absent == 0 {
                    "NOTHING WAS ASKED TO RESOLVE in this tree -- no record is yet at or above that floor, so this part passed by looking at nothing; the control is the unit tests that run the same judgement on a constructed record. "
                } else {
                    ""
                }
            );
            println!(
                "{NAME}: required evidence -- release-handoff.md section 4 lists {} items, numbered 1-{}, READ FROM THAT DOCUMENT (a parse that finds none, or numbers them with a gap, refuses); of the {} records, \
                 {} are at or above the WRITTEN floor {} (not derived: a floor derived as \"the first record to carry every anchor\" is satisfied by nobody ever carrying it) and {} of those anchor all {} \
                 in a `{}` table and {} are exempt by name: {}; the {} below it, `0.21.3`-`0.55.0` among them, are not asked and are not back-filled. {}NOT covered: that an anchor is true -- a record satisfies \
                 this by writing the words, and a clean clone that was never run can be anchored; this removes the silent omission, which is what nine records did -- whether section 4's items are the right ones -- \
                 and that the margin rule is this project's READING of how the published page renders, not the renderer itself: after the first item every non-blank line must be `N. ` at the margin (with exactly one space after the dot) or be indented to at least the open item's content column, whatever it looks like, so no list of spellings is consulted; a list a reader counts differently from this reading would need a renderer this reading does not model. Four false refusals are accepted by design (`---`, a fenced block, a note written between two items, and a wrapped line indented short of its item) and each says where the line goes",
                q.items,
                q.items,
                q.records,
                q.records - q.below_floor,
                q.floor,
                q.carrying,
                q.items,
                required_evidence::RECORD_SECTION,
                q.exempt.len(),
                if q.exempt.is_empty() {
                    "none".to_string()
                } else {
                    q.exempt
                        .iter()
                        .map(|(v, items, why)| format!("{v} items {items:?} ({why})"))
                        .collect::<Vec<_>>()
                        .join("; ")
                },
                q.below_floor,
                if q.records == q.below_floor {
                    "NOTHING WAS ASKED in this tree -- no record is yet at or above that floor, so this part passed by looking at nothing; the control is the unit tests that run the same judgement on a constructed record, and the parse of section 4 above is the one thing it did read. "
                } else {
                    ""
                }
            );
            ExitCode::SUCCESS
        }
        r => {
            eprintln!("{NAME}: FAIL");
            if let Err(problems) = r {
                for p in &problems {
                    eprintln!("  {p}");
                }
            }
            if let Err(problems) = &c9 {
                for p in problems {
                    eprintln!("  criterion 9: {p}");
                }
            }
            if let Err(problems) = &ec {
                for p in problems {
                    eprintln!("  exit criteria: {p}");
                }
            }
            if let Err(problems) = &cl {
                for p in problems {
                    eprintln!("  closes claims: {p}");
                }
            }
            if let Err(problems) = &cr {
                for p in problems {
                    eprintln!("  cut review: {p}");
                }
            }
            if let Err(problems) = &re {
                for p in problems {
                    eprintln!("  required evidence: {p}");
                }
            }
            ExitCode::FAILURE
        }
    }
}

/// Whether `rel` is in the tree a record is **published** in: a non-empty regular file under `root` that git does not ignore. The second half is
/// the point -- `.git-exclude/reviewed/<x>.md` exists on the machine that wrote the record and is absent from every clone, so existence alone
/// would pass the citation that fails where it is read.
///
/// **Git decides it** (`git check-ignore -q`: 0 ignored, 1 not ignored, anything else *cannot say*), so every `.gitignore` rule is honoured --
/// globs, negations, nested files, `info/exclude`. An earlier form here read a subset of `.gitignore` by hand and answered "not ignored" for the
/// lines it could not read, which turned `releases/reviews/*-draft.md` into a *published* path: the defect this check exists to remove, with the
/// gate green. The suite already needs a git tree (`evidence` asks `git merge-base --is-ancestor`, `security-advisories` runs `git tag --list`), so
/// there was no portability to protect. A file that exists and whose ignore status git **cannot give** is an `Err`, which fails the record.
fn published_in(root: &std::path::Path, rel: &str) -> Result<bool, String> {
    let dir = if root.as_os_str().is_empty() {
        std::path::Path::new(".")
    } else {
        root
    };
    if !std::fs::metadata(dir.join(rel)).is_ok_and(|m| m.is_file() && m.len() > 0) {
        return Ok(false);
    }
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["check-ignore", "-q", "--", rel])
        .output()
        .map_err(|e| format!("`git` could not be run ({e})"))?;
    match out.status.code() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(format!(
            "`git check-ignore` did not answer ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

/// **Records at or above the derived floor that do not name both runs, by version and reason.** The shape of `unsafe-audit`'s
/// exemptions: hand-written, a reason each, and a stale entry fails (the record now names both, or is below the floor, or
/// does not exist). Released records are not rewritten, so the one record that predates the rule is named here, not edited.
const CRITERION_9_EXEMPTIONS: &[Exemption<'static>] = &[Exemption {
    version: "0.49.0",
    reason: "its criterion-9 section records one run -- push 45843432462, \"the tagged commit's own run, not a dispatch\" -- and names no dispatch run, \
             so `fuzz-run` and `miri` (skipped on push) were not read for the release commit, or were read and left out of the record; the tree \
             cannot distinguish them. A released record is not rewritten: the gap is E-137 (CLOSED as a record), and this \
             exemption goes stale -- and the gate fails -- the day the record names both runs",
}];

/// **Records at or above the derived floor that do not carry the exit-criteria table, by version and reason** (0.51 small item B). The
/// same shape as `CRITERION_9_EXEMPTIONS`: hand-written, a reason each, a stale entry fails. Released records are not rewritten, so the
/// two that dropped the table are named here and not back-filled -- figures reconstructed afterwards are the opposite of the rule's
/// purpose. **E-140 records this** (filed at the 0.51 stage-1 review, and cited here only once it existed: a gate must not assert a
/// register entry that is not in the register).
const EXIT_CRITERIA_EXEMPTIONS: &[TableExemption<'static>] = &[
    TableExemption {
        version: "0.49.0",
        reason: "its `## Exit criteria` section is prose naming three criteria and carries no table (E-140); a released record is not rewritten and a \
                 table reconstructed afterwards is the opposite of what the rule is for. Goes stale -- and the gate fails -- the day the record carries the table",
    },
    TableExemption {
        version: "0.50.0",
        reason: "its `## Exit criteria` section is prose beginning \"All twelve are met. The ones worth naming:\" and naming three, and carries no table \
                 -- the project's word for twelve and the evidence for three, one of the nine unshown (criterion 3) not met (E-139, E-140). A released \
                 record is not rewritten. Goes stale -- and the gate fails -- the day the record carries the table",
    },
];

/// **Records at or above the written floor that do not anchor a §4 item, by version, items and reason** (RFC-0.56-003 D4). The shape of
/// `CRITERION_9_EXEMPTIONS` -- hand-written, a reason each, a stale entry fails -- plus the items each one covers, so an exempt record cannot
/// also hide an item added to §4 later. **Empty, and it stays empty to make today's tree green: the floor is above every released record, so
/// nothing needs one.** An entry is for a record at or above `0.56.0` that really omits an item and says why.
const REQUIRED_EVIDENCE_EXEMPTIONS: &[AnchorExemption<'static>] = &[];

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn real_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// The version of the scratch record: a **fixed fictitious** one at or above the written floor, never the live workspace version. An earlier
    /// form of this builder looked up `releases/<workspace version>.md` and its CHANGELOG section, so it passed on every tree but the one
    /// where the version had been bumped and the record not yet written -- which is exactly where a cut stands -- and would have run
    /// against a duplicate of the real record once it existed. The source of the scratch record is `0.54.0`, a released record that stays.
    const V: &str = "0.99.0";
    const SOURCE: &str = "0.54.0";

    /// A scratch copy of exactly the files `release-records` reads, with a record at [`V`] added: the [`SOURCE`] record renamed, a CHANGELOG
    /// section for [`V`] added above the first section, the workspace version moved to [`V`], and `field` (and optionally a section)
    /// inserted into its header.
    fn scratch(tag: &str, field: &str, extra_section: &str) -> std::path::PathBuf {
        scratch_anchors(tag, field, extra_section, Some(&anchor_rows(&[])))
    }

    /// A `## Required evidence` section anchoring every item of the scratch tree's own `release-handoff.md` section 4 **except** `leave_out`.
    fn anchor_rows(leave_out: &[u32]) -> String {
        let h =
            fs::read_to_string(real_root().join("docs/src/releasing/release-handoff.md")).unwrap();
        let mut s = String::from(
            "\n## Required evidence\n\n| # | Item | Where in this record |\n|---|---|---|\n",
        );
        for n in fjell_consistency_check::required_evidence::items_of_handoff(&h)
            .unwrap()
            .keys()
        {
            if !leave_out.contains(n) {
                s.push_str(&format!("| {n} | item | `## Somewhere {n}` |\n"));
            }
        }
        s
    }

    /// [`scratch`], with the record's `## Required evidence` section given (`None`: the record has none).
    fn scratch_anchors(
        tag: &str,
        field: &str,
        extra_section: &str,
        anchors: Option<&str>,
    ) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fjell-release-records-{tag}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let real = real_root();
        for d in [
            ".github/workflows",
            "docs/src/releasing",
            "rfcs",
            "releases",
        ] {
            fs::create_dir_all(root.join(d)).unwrap();
        }
        for f in [
            ".gitignore",
            "CHANGELOG.md",
            "Cargo.toml",
            ".github/workflows/release.yml",
            "docs/src/releasing/v0-release-cycle.md",
            "docs/src/releasing/release-handoff.md",
            "rfcs/ERRATA.md",
        ] {
            fs::copy(real.join(f), root.join(f)).unwrap();
        }
        // Only records **below the floor** are copied, and only their CHANGELOG sections kept. The test is about the record it adds; a real
        // record at or above the floor (the cut's own, once written) would be asked for its cut review in every case below, so the
        // suite's verdict would depend on whether the candidate's record yet carries the line -- which is red *by design* until the cut
        // fills it (release-handoff.md section 4 item 13), and would put the host tiers red beside Gate 12.
        let floor = cut_review::FLOOR;
        let below = |v: &str| {
            fjell_consistency_check::release_records::version_key(v)
                < fjell_consistency_check::release_records::version_key(floor)
        };
        for e in fs::read_dir(real.join("releases")).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(v) = name.strip_suffix(".md")
                && (!is_bare_tag(v) || below(v))
            {
                fs::copy(e.path(), root.join("releases").join(&name)).unwrap();
            }
        }
        let cargo = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        let ws = workspace_version(&cargo).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            cargo.replacen(
                &format!("version = \"{ws}\""),
                &format!("version = \"{V}\""),
                1,
            ),
        )
        .unwrap();
        // drop the sections of versions at or above the floor, as their records were not copied -- in `CHANGELOG.md` and on the history pages,
        // which hold the retired ones (RFC-0.57-004): the real tree's sections below the floor now live there.
        let drop_from_floor = |text: &str| {
            let mut kept = String::new();
            let mut keep = true;
            for line in text.split_inclusive('\n') {
                if let Some(rest) = line.strip_prefix("## [") {
                    let v = rest.split(']').next().unwrap_or("");
                    keep = !is_bare_tag(v) || below(v);
                }
                if keep {
                    kept.push_str(line);
                }
            }
            kept
        };
        fs::create_dir_all(root.join(fjell_consistency_check::changelog::HISTORY_DIR)).unwrap();
        for e in fs::read_dir(real.join(fjell_consistency_check::changelog::HISTORY_DIR))
            .unwrap()
            .flatten()
        {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("changelog-") && name.ends_with(".md") {
                let text = fs::read_to_string(e.path()).unwrap();
                fs::write(
                    root.join(fjell_consistency_check::changelog::HISTORY_DIR)
                        .join(&name),
                    drop_from_floor(&text),
                )
                .unwrap();
            }
        }
        let ch = drop_from_floor(&fs::read_to_string(root.join("CHANGELOG.md")).unwrap());
        let at = ch.find("\n## [").unwrap() + 1;
        fs::write(
            root.join("CHANGELOG.md"),
            format!(
                "{}## [{V}] — 2026-12-20\n\nscratch section.\n\n{}",
                &ch[..at],
                &ch[at..]
            ),
        )
        .unwrap();
        let rec = fs::read_to_string(real.join(format!("releases/{SOURCE}.md")))
            .unwrap()
            .replace(SOURCE, V);
        let i = rec.find("\n## ").unwrap();
        let mut out = rec[..i].trim_end_matches('\n').to_string();
        if !field.is_empty() {
            out.push('\n');
            out.push_str(field);
        }
        out.push('\n');
        out.push_str(&rec[i..]);
        out.push_str(extra_section);
        if let Some(a) = anchors {
            out.push_str(a);
        }
        fs::write(root.join(format!("releases/{V}.md")), out).unwrap();
        // The tree is a git tree, as the real one is: resolution asks `git check-ignore`, which needs a repository to read `.gitignore` in.
        assert!(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        root
    }

    /// RFC-0.55-005 D-R5, as tests on the subcheck's own reading half. The baseline matters: with the field written, **every other
    /// sub-assertion passes on the scratch record**, so each FAIL below is the cut-review assertion's and not something else's.
    #[test]
    fn release_records_asks_a_record_at_the_floor_for_its_cut_review() {
        // A FIXTURE, not an artefact: a well-formed path to a review record that does not exist (RFC-0.55-005 D-R10). The name is
        // deliberately one no real review record would carry; the shape is a valid path, which is what the tests assert.
        let review = "**Cut review:** test-fixture-only/not-a-real-review-record.md";
        let none = "**Cut review:** none — fixture";
        let risk = "\n## Accepted risk\n\nTEST FIXTURE ONLY: the `Cut review` field.\n";
        // From `RESOLVE_FLOOR` (RFC-0.56-002 D3) a path the tree does not contain needs its stated reason; the fixture path does not exist.
        let stated = format!(
            "{review}\n**Cut review not in this tree:** fixture -- the review is held by the owner and not published"
        );
        let cases: [(&str, &str, &str, ExitCode); 9] = [
            ("path-absent-no-reason", review, "", ExitCode::FAILURE),
            ("path-absent-stated", &stated, "", ExitCode::SUCCESS),
            ("none-with-statement", none, risk, ExitCode::SUCCESS),
            ("field-absent", "", "", ExitCode::FAILURE),
            ("none-without-statement", none, "", ExitCode::FAILURE),
            (
                "own-section",
                &format!("**Cut review:** releases/{V}.md#the-architects-own-findings"),
                "",
                ExitCode::FAILURE,
            ),
            (
                "own-file",
                &format!("**Cut review:** releases/{V}.md"),
                "",
                ExitCode::FAILURE,
            ),
            // RFC-0.55-005 D-R7: two further spellings of the same file, which passed before the shape rule
            (
                "own-file-double-slash",
                &format!("**Cut review:** releases//{V}.md"),
                "",
                ExitCode::FAILURE,
            ),
            (
                "own-file-dotdot",
                &format!("**Cut review:** releases/x/../{V}.md"),
                "",
                ExitCode::FAILURE,
            ),
        ];
        for (tag, field, section, want) in cases {
            let root = scratch(tag, field, section);
            assert_eq!(check_in(&root), want, "{tag}");
            let _ = fs::remove_dir_all(&root);
        }
    }

    /// RFC-0.56-002 D3, at the reading half, on a scratch tree where the cited file really is a file:
    ///
    /// * under `releases/reviews/` it **resolves** (D2's location) and the record passes;
    /// * under `.git-exclude/` it **exists in the scratch tree too** -- exactly as on the cutter's machine -- and the record still FAILS,
    ///   because `.gitignore` says a clone does not contain it. This is the case a plain existence test passes and the clean clone does not;
    /// * **under a `.gitignore` line with a glob** (`releases/reviews/*-draft.md`, round 2 of this line) the record FAILS, with `git check-ignore -v`
    ///   as the control that git itself ignores it -- and the sibling `-final.md`, which the glob does not match, passes. A hand-read subset of
    ///   `.gitignore` answered "published" for the first: the defect this line exists to remove, with the gate green.
    #[test]
    fn a_path_resolves_in_the_published_tree_and_an_ignored_file_that_exists_does_not() {
        for (tag, rel, want) in [
            (
                "reviews",
                "releases/reviews/0.99.0-acceptance.md",
                ExitCode::SUCCESS,
            ),
            (
                "ignored",
                ".git-exclude/reviewed/review-record-0.99.0.md",
                ExitCode::FAILURE,
            ),
            (
                "glob-ignored",
                "releases/reviews/0.99.0-draft.md",
                ExitCode::FAILURE,
            ),
            (
                "glob-sibling",
                "releases/reviews/0.99.0-final.md",
                ExitCode::SUCCESS,
            ),
        ] {
            let field = format!("**Cut review:** {rel}");
            let root = scratch(tag, &field, "");
            let gi = fs::read_to_string(root.join(".gitignore")).unwrap();
            fs::write(
                root.join(".gitignore"),
                format!("{gi}\nreleases/reviews/*-draft.md\n"),
            )
            .unwrap();
            let file = root.join(rel);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, "# a review\n\nreal text\n").unwrap();
            assert!(
                file.is_file(),
                "{tag}: the control: the file exists in the scratch tree"
            );
            // the control: git's own answer, which the gate's answer must equal
            let git_ignores = std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["check-ignore", "-q", "--", rel])
                .status()
                .unwrap()
                .success();
            assert_eq!(
                git_ignores,
                want == ExitCode::FAILURE,
                "{tag}: git's answer"
            );
            assert_eq!(check_in(&root), want, "{tag}");
            let _ = fs::remove_dir_all(&root);
        }
    }

    /// `published_in` decides by git, and **cannot decide without it**: in a directory that is not a git tree the answer is an `Err`, not
    /// `Ok(true)`. An absent file is `Ok(false)` without asking.
    #[test]
    fn published_in_asks_git_and_does_not_guess_when_git_cannot_answer() {
        let root = std::env::temp_dir().join(format!("fjell-published-in-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("releases/reviews")).unwrap();
        fs::write(root.join("releases/reviews/x.md"), "text\n").unwrap();
        let e = published_in(&root, "releases/reviews/x.md").unwrap_err();
        assert!(e.contains("git check-ignore"), "{e}");
        assert_eq!(published_in(&root, "releases/reviews/gone.md"), Ok(false));
        let _ = fs::remove_dir_all(&root);
    }

    /// RFC-0.56-003 Item A, at the reading half, on a scratch tree: demonstrations 1-4 as tests on `check_in`.
    ///
    /// * a record at `0.99.0` (at or above the floor) with every anchor passes; **missing item 9's** it FAILS -- the baseline matters: with the
    ///   anchors written every other sub-assertion passes on the scratch record, so the red is this part's;
    /// * **a fourteenth item** added to the scratch tree's own section 4 turns the thirteen-anchor record red, and removing it turns it green;
    /// * a section 4 that cannot be parsed makes the part **refuse**, even with a record that would otherwise pass;
    /// * a record **below** the floor missing every anchor is not asked (`0.99.0` is replaced by a below-floor version in the copied tree).
    #[test]
    fn release_records_asks_a_record_at_the_floor_for_every_item_of_section_four() {
        for (tag, leave_out, want) in [
            ("anchors-all", vec![], ExitCode::SUCCESS),
            ("anchors-no-9", vec![9], ExitCode::FAILURE),
            ("anchors-no-1-and-13", vec![1, 13], ExitCode::FAILURE),
        ] {
            let root = scratch_anchors(
                tag,
                "**Cut review:** none \u{2014} fixture",
                &risk_section(),
                Some(&anchor_rows(&leave_out)),
            );
            assert_eq!(check_in(&root), want, "{tag}");
            let _ = fs::remove_dir_all(&root);
        }
        // no section at all
        let root = scratch_anchors(
            "anchors-none",
            "**Cut review:** none \u{2014} fixture",
            &risk_section(),
            None,
        );
        assert_eq!(check_in(&root), ExitCode::FAILURE, "no section");
        let _ = fs::remove_dir_all(&root);

        // acceptance 3: a fourteenth item in the tree's own handoff
        let root = scratch_anchors(
            "fourteenth",
            "**Cut review:** none \u{2014} fixture",
            &risk_section(),
            Some(&anchor_rows(&[])),
        );
        assert_eq!(
            check_in(&root),
            ExitCode::SUCCESS,
            "baseline: thirteen anchors, thirteen items"
        );
        let hp = root.join("docs/src/releasing/release-handoff.md");
        let original = fs::read_to_string(&hp).unwrap();
        // the end of the list is where `## 4.1` begins (RFC-0.57-003 D4): the item goes in front of that heading, still inside section 4
        let marker = "\n## 4.1 How a record anchors them";
        assert!(
            original.contains(marker),
            "the anchor point for the scratch edit exists"
        );
        fs::write(
            &hp,
            original.replacen(
                marker,
                &format!("\n14. A fourteenth item, added in a scratch tree.\n{marker}"),
                1,
            ),
        )
        .unwrap();
        assert_eq!(
            check_in(&root),
            ExitCode::FAILURE,
            "a fourteenth item turns the record red"
        );
        fs::write(&hp, &original).unwrap();
        assert_eq!(
            check_in(&root),
            ExitCode::SUCCESS,
            "put back, green again: the redness was the population's"
        );

        // a section 4 that cannot be read refuses
        for (what, broken) in [
            (
                "no section",
                original.replace("## 4. Required evidence", "## 4. Something else"),
            ),
            (
                "a gap",
                original.replacen("\n3. The **full", "\n4. The **full", 1),
            ),
        ] {
            assert_ne!(broken, original, "{what}: the scratch edit applied");
            fs::write(&hp, broken).unwrap();
            assert_eq!(check_in(&root), ExitCode::FAILURE, "{what}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    fn risk_section() -> String {
        "\n## Accepted risk\n\nTEST FIXTURE ONLY: the `Cut review` field.\n".to_string()
    }
}
