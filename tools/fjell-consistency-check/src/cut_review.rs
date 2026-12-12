//! RFC-0.55-005 Item D (E-166): **a release record names who reviewed its cut -- or says, in a form that costs the owner a
//! signature, that nobody did.**
//!
//! `v1-limitations.md` published *"the cut is now reviewed"* while the last thirteen cuts (`0.42.0`-`0.54.0`) carried no cut review
//! record at all, and the only substitute was the cutter recording their own findings in the release record: evidence the
//! cutter supplies about themself. Nothing in the tree could say so, because `release-records` checked a record's structure and
//! not who looked at it.
//!
//! **Every record from [`FLOOR`] carries one header line, `**Cut review:** <value>`**, whose value has exactly **two** forms:
//!
//! * **a bare path** to the review record of this cut -- `[A-Za-z0-9_./-]+` ending `.md`, nothing else on the line -- written by a
//!   party that did not produce the candidate; or
//! * **`none`**, followed by the reason.
//!
//! **There is no third form, and self-review is not a path.** A section of the same record, written by the same author, is not a
//! path: an anchor (`#...`) is not in the path alphabet, prose is not, and the record's **own file** (`releases/<v>.md`, however
//! spelled) is refused by name. If that is what happened, the field says `none`, because the field exists to make the state legible,
//! not to be satisfiable.
//!
//! **`none` is priced, not forbidden (D-R3).** The record must then carry the owner's accepted-risk statement -- a section headed
//! `Accepted risk` / `Accepted-risk ...`, the rule the cycle document already has for a block the owner chooses to accept ("never
//! written unilaterally to paper over a red gate") -- and that statement must **name this field**. A standing practice of unreviewed
//! cuts therefore costs the owner an explicit signature every release, which is the honest price, and `release-handoff.md`
//! forbids the dev team to write such a statement.
//!
//! **The floor is written, not derived (D-R4), and this is the reason, kept here so nobody "simplifies" it.** The two floors beside
//! this one (`criterion9`, `exit_criteria`) are *derived* -- "the first record to name both runs", "the first to carry every row" --
//! because they date conventions that predate them. A derived floor here would be "the first record to carry the field": undefined
//! until someone carries it, so **satisfied by nobody ever carrying it**. That is `v0-release-cycle.md`'s own recorded failure mode
//! ("a wholly skipped move" is the one case no gate catches, because a scope derived from what exists is satisfied by nothing
//! existing), inside the one requirement written to prevent an omission. So the floor is a literal.
//!
//! **What this does not do, and says in the PASS line:** it checks that a record **names a reviewer**, never that the review found
//! anything; it **cannot verify that the named party is independent** (an author who names a confederate's path passes -- the price
//! in D-R3 is what makes the honest answer cheaper than the dishonest one, not a proof); it cannot read the path **below [`RESOLVE_FLOOR`]**
//! (`0.55.0`'s is under the ignored `.git-exclude/` and so absent from a fresh clone -- see the next paragraph); and it cannot tell that a `none` statement carries the
//! owner's signature rather than someone else's. Released records `0.42.0`-`0.54.0` are not back-filled; the floor is why nothing
//! asks them.
//!
//! **RFC-0.56-002 D3: from [`RESOLVE_FLOOR`] the path is resolved, and the check reports rather than guesses.** A record's path that is in the
//! *published* tree (a file the checked-in tree contains: **not** one that merely exists here and is ignored, which is what `.git-exclude/`
//! is) is the *resolved* case. A path the tree does not contain is not a failure for being absent: it fails when the record **says nothing
//! about it**, and passes when the header carries a [`NOT_IN_TREE_FIELD`] line giving the reason -- the *stated* case. The report counts the
//! two apart so the PASS line says which it saw. This is not a proof: a stated reason can be untrue, and an author can still name a file
//! of the right name that holds no review. What it removes is the third state, a path that is neither there nor said to be absent, which
//! a typo and a real citation shared. **Two floors, deliberately** ([`FLOOR`] carries, [`RESOLVE_FLOOR`] resolves): `releases/0.55.0.md` is
//! published and names a `.git-exclude/` path, and is not edited (D5).

use crate::release_records::version_key;

/// The first release asked to carry the field. **Written, not derived** -- see the module doc.
pub const FLOOR: &str = "0.55.0";

/// The header field's label.
pub const FIELD: &str = "**Cut review:**";

/// RFC-0.56-002 D3/D5: the first release asked to **resolve** the path its field names. **Not [`FLOOR`], and the two must not be merged.**
///
/// [`FLOOR`] governs *carrying* the field and is `0.55.0`. `releases/0.55.0.md` is published, carries `.git-exclude/reviewed/...`, and
/// is not edited (D5, acceptance 6): requiring resolution from `0.55.0` would fail a released record, and "simplifying" the two into one
/// constant would do exactly that. A record below this floor is asked to carry the field and is **not** asked to resolve it.
pub const RESOLVE_FLOOR: &str = "0.56.0";

/// RFC-0.56-002 D3: the header line that states, beside [`FIELD`], that its path is not in the tree this record is published in, and why.
/// Without it a path the tree does not contain **fails**; with it the record passes and the PASS line says it was the stated case.
pub const NOT_IN_TREE_FIELD: &str = "**Cut review not in this tree:**";

/// What a record's field says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cut {
    /// A bare path to the review record of this cut.
    Path(String),
    /// `none`, with the reason given.
    None(String),
}

/// The record's header: the lines before its first `## ` heading.
fn header(record: &str) -> Vec<&str> {
    record
        .lines()
        .take_while(|l| !l.starts_with("## "))
        .collect()
}

fn is_path_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '-')
}

/// Whether `path` names the record `version` itself: `releases/<version>.md` or `<version>.md`, with any `./` in front.
/// A review of the cut that **is** the record is the cutter reviewing themself.
///
/// **Precondition (RFC-0.55-005 D-R7): [`shape_problem`] has already refused the value**, so it has no empty segment and no `..`
/// segment, and a `.` segment is all that is left to ignore. Nothing here resolves a path, because nothing here has to: an earlier
/// version of this function *filtered* `.` and `..` out and compared the last two components, which was right on `docs/../releases/<v>.md`
/// and wrong on `releases/x/../<v>.md` and `releases//<v>.md` -- two spellings of the record's own file that passed.
fn names_own_record(path: &str, version: &str) -> bool {
    let want = format!("{version}.md");
    let parts: Vec<&str> = path.split('/').filter(|p| *p != ".").collect();
    match parts.as_slice() {
        [only] => *only == want,
        [.., dir, last] => *dir == "releases" && *last == want,
        [] => false,
    }
}

/// D-R7: a review record's path has no legitimate need of an empty segment (`a//b`) or a `..` segment, so a value carrying either is
/// **refused as a shape**, not normalised: there is then no normaliser to get wrong and nothing to resolve. A `.` segment stays allowed
/// (and ignored), so `./releases/<v>.md` still reaches [`names_own_record`]'s precise message.
fn shape_problem(value: &str) -> Option<&'static str> {
    let mut segs = value.split('/');
    if segs.clone().any(str::is_empty) {
        return Some("an empty path segment (`//`)");
    }
    if segs.any(|s| s == "..") {
        return Some("a `..` segment");
    }
    None
}

/// Read the field of `record` (version `version`). Pure.
///
/// `Err` names what is wrong, in the words the author needs; it never says *how to satisfy it without a review*, because there
/// is no such way except `none` and its price.
pub fn field_of(record: &str, version: &str) -> Result<Cut, String> {
    let lines: Vec<&str> = header(record)
        .into_iter()
        .filter(|l| l.trim_start().starts_with(FIELD))
        .collect();
    let line = match lines.as_slice() {
        [] => {
            return Err(format!(
                "its header has no `{FIELD}` line; from {FLOOR} a release record names the path of its cut's review record, written by a \
                 party that did not produce the candidate, or says `none` with the reason (and then carries the owner's accepted-risk \
                 statement naming this field)"
            ));
        }
        [one] => *one,
        many => {
            return Err(format!(
                "its header carries {} `{FIELD}` lines; there must be exactly one",
                many.len()
            ));
        }
    };
    let Some(value) = line.strip_prefix(FIELD).and_then(|v| v.strip_prefix(' ')) else {
        return Err(format!(
            "the `{FIELD}` line is {line:?}, which is not the label at the start of the line, one space, and a value"
        ));
    };
    // `none`, then a separator, then a reason.
    if let Some(rest) = value.strip_prefix("none")
        && !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '/' || c == '.')
    {
        let reason = rest.trim_start_matches(|c: char| {
            c.is_whitespace() || matches!(c, '—' | '–' | '-' | ':' | ',' | ';' | '.')
        });
        return if reason.trim().is_empty() {
            Err(format!(
                "`{FIELD} none` gives no reason; `none` is followed by the reason, because it is the owner's to accept and the record must say what was accepted"
            ))
        } else {
            Ok(Cut::None(reason.trim().to_string()))
        };
    }
    // A bare path: nothing else on the line.
    if value.is_empty()
        || !value.chars().all(is_path_char)
        || !value.ends_with(".md")
        || value.starts_with('/')
    {
        return Err(format!(
            "the `{FIELD}` value is {value:?}, which is neither `none` with a reason nor a bare relative path to a review record (`[A-Za-z0-9_./-]+`, ending `.md`, nothing else on the line). \
             A section of this record, an anchor, or prose is not a path: if the cut was reviewed by the party who produced it, the field says `none`"
        ));
    }
    if let Some(what) = shape_problem(value) {
        return Err(format!(
            "the `{FIELD}` value {value:?} carries {what}: a review record's path needs neither, and the check refuses the shape rather than resolving it, \
             because a path that can be spelled round the record's own file is a way to satisfy the field with the cutter's own findings. If the cut was reviewed by the party who produced it, the field says `none`"
        ));
    }
    if names_own_record(value, version) {
        return Err(format!(
            "the `{FIELD}` value {value:?} is this record's own file: the cutter's own findings are not a review by a party that did not produce the candidate. If that is what happened, the field says `none`"
        ));
    }
    Ok(Cut::Path(value.to_string()))
}

fn heading_level(line: &str) -> Option<usize> {
    let n = line.chars().take_while(|c| *c == '#').count();
    (n > 0 && line[n..].starts_with(' ')).then_some(n)
}

/// The body of the record's accepted-risk statement: the section whose heading **begins** `Accepted risk` or `Accepted-risk`
/// (so a section *about* why something did not become an accepted risk is not one), to the next heading of the same or a higher
/// level. `None` when there is none.
pub fn accepted_risk_statement(record: &str) -> Option<String> {
    let lines: Vec<&str> = record.lines().collect();
    for (i, l) in lines.iter().enumerate() {
        let Some(level) = heading_level(l) else {
            continue;
        };
        let title = l[level..].trim_start().to_ascii_lowercase();
        if title.starts_with("accepted risk") || title.starts_with("accepted-risk") {
            let mut out = String::new();
            for next in &lines[i + 1..] {
                if heading_level(next).is_some_and(|lv| lv <= level) {
                    break;
                }
                out.push_str(next);
                out.push('\n');
            }
            return Some(out);
        }
    }
    None
}

/// What was found over all records.
#[derive(Debug)]
pub struct Report {
    pub records: usize,
    /// At or above [`FLOOR`] -- the records asked.
    pub asked: usize,
    pub below_floor: usize,
    pub paths: usize,
    pub none: usize,
    /// Of the asked records at or above [`RESOLVE_FLOOR`]: the path named is in the published tree (D3, the case the check read).
    pub resolved: usize,
    /// Of the same: the path is not in the tree and the record **states so and why** ([`NOT_IN_TREE_FIELD`]) -- the other case.
    pub stated_absent: usize,
    /// Records with a path that are below [`RESOLVE_FLOOR`] -- carried the field, were not asked to resolve it (`0.55.0`).
    pub not_asked_to_resolve: usize,
}

/// The stated reason beside the field, if the header carries one. `Ok(None)` when it carries none; `Err` when it is malformed (twice, or empty).
pub fn not_in_tree_reason(record: &str) -> Result<Option<String>, String> {
    let lines: Vec<&str> = header(record)
        .into_iter()
        .filter(|l| l.trim_start().starts_with(NOT_IN_TREE_FIELD))
        .collect();
    match lines.as_slice() {
        [] => Ok(None),
        [one] => {
            let reason = one
                .strip_prefix(NOT_IN_TREE_FIELD)
                .and_then(|v| v.strip_prefix(' '))
                .map(str::trim)
                .unwrap_or("");
            if reason.is_empty() {
                Err(format!(
                    "the `{NOT_IN_TREE_FIELD}` line gives no reason: it exists to say *why* the path is not in this tree, and a bare label is the shape of a reason without one"
                ))
            } else {
                Ok(Some(reason.to_string()))
            }
        }
        many => Err(format!(
            "its header carries {} `{NOT_IN_TREE_FIELD}` lines; there must be at most one",
            many.len()
        )),
    }
}

/// Whether `path`, which the published tree is read for, is **ignored by the repository's own `.gitignore`**, so that a clone does not
/// contain it however plainly it exists on the machine that wrote the record.
///
/// This is the half of "resolves" that a plain existence test gets wrong: on the cutter's machine `.git-exclude/reviewed/<x>.md` **exists**,
/// and a check that opened it would pass the very citation that fails in the clean clone -- passing because of the working directory, not
/// because of what is published. (It is *not* `git check-ignore`: no subcheck shells out to git except `evidence`, for a question with no
/// git-free answer, and this one has one.)
///
/// **A subset, said so.** A line with a glob character (`*`, `?`, `[`) or a negation (`!`) is not read, and a path ignored only by one is
/// reported as not ignored -- the false-resolve direction. The repository's `.gitignore` carries two such lines (`**/lib*.rlib`,
/// `*.local.json`), neither of which can match a `.md` file under `releases/`; [`Report`]-level callers say what the subset is.
pub fn ignored_by(gitignore: &str, path: &str) -> bool {
    let path = path.trim_start_matches("./");
    for raw in gitignore.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        if line.contains(['*', '?', '[']) {
            continue;
        }
        let dir_only = line.ends_with('/');
        let pat = line.trim_end_matches('/');
        // A pattern with a `/` at the start or in the middle is anchored to the repository root; one without matches a name at any depth.
        let anchored = pat.starts_with('/') || pat.contains('/');
        let pat = pat.trim_start_matches('/');
        if pat.is_empty() {
            continue;
        }
        if anchored {
            let hit = path == pat || path.starts_with(&format!("{pat}/"));
            // `path == pat` is the entry itself: a directory pattern ignores what is *under* it, and a bare file path cannot equal one.
            if hit && !(dir_only && path == pat) {
                return true;
            }
        } else {
            let segs: Vec<&str> = path.split('/').collect();
            let n = segs.len();
            // a name pattern matches a directory segment (anything under it) or, if not dir-only, the final file name
            if segs[..n - 1].contains(&pat) || (!dir_only && segs[n - 1] == pat) {
                return true;
            }
        }
    }
    false
}

/// Judge every record. `records` is `(version, text)`. A record below [`FLOOR`] is not asked (so the same text that fails at the floor
/// is green below it -- the control that shows the floor is doing the work).
///
/// `published(path)` answers **"is this repository-relative path in the tree the record is published in"** and is the only thing here that
/// is not text: it is injected so the judgement stays pure and a test can say what a clean clone would contain. From [`RESOLVE_FLOOR`] a
/// record naming a path is judged by it (RFC-0.56-002 D3):
///
/// * the path **resolves** -> pass, counted as `resolved`; a stated reason beside it is then **false** and fails (it would make the PASS
///   line unable to say which case it saw);
/// * the path is **not in the tree** and the record carries [`NOT_IN_TREE_FIELD`] with a reason -> pass, counted as `stated_absent`;
/// * the path is not in the tree and there is **no reason** -> **fail**, naming the path. Absence alone is not what fails -- the missing
///   *statement* is -- so a clean clone passes because the citation resolves or says why it does not, never because nothing looked.
pub fn evaluate(
    records: &[(String, String)],
    published: &dyn Fn(&str) -> bool,
) -> Result<Report, Vec<String>> {
    let floor = version_key(FLOOR).expect("the floor is a bare tag");
    let resolve_floor = version_key(RESOLVE_FLOOR).expect("the resolve floor is a bare tag");
    let mut problems = Vec::new();
    let mut r = Report {
        records: 0,
        asked: 0,
        below_floor: 0,
        paths: 0,
        none: 0,
        resolved: 0,
        stated_absent: 0,
        not_asked_to_resolve: 0,
    };
    for (v, text) in records {
        let Some(k) = version_key(v) else { continue };
        r.records += 1;
        if k < floor {
            r.below_floor += 1;
            continue;
        }
        r.asked += 1;
        match field_of(text, v) {
            Err(e) => problems.push(format!("releases/{v}.md: {e}")),
            Ok(Cut::Path(path)) => {
                r.paths += 1;
                if k < resolve_floor {
                    r.not_asked_to_resolve += 1;
                    continue;
                }
                let reason = match not_in_tree_reason(text) {
                    Ok(x) => x,
                    Err(e) => {
                        problems.push(format!("releases/{v}.md: {e}"));
                        continue;
                    }
                };
                match (published(&path), reason) {
                    (true, None) => r.resolved += 1,
                    (false, Some(_)) => r.stated_absent += 1,
                    (false, None) => problems.push(format!(
                        "releases/{v}.md: the `{FIELD}` path {path:?} is not in the tree this record is published in, and the record states no reason. From {RESOLVE_FLOOR} a cut review's path resolves in the published tree (it is committed under `releases/reviews/`), or the header says, in a `{NOT_IN_TREE_FIELD}` line, that it does not and why. Absence is not the failure -- saying nothing about it is"
                    )),
                    (true, Some(_)) => problems.push(format!(
                        "releases/{v}.md: the header states, in `{NOT_IN_TREE_FIELD}`, that {path:?} is not in this tree, but it is. A reason for an absence that is not there is false, and it would leave the PASS line unable to say which of the two cases it saw -- remove the line"
                    )),
                }
            }
            Ok(Cut::None(_)) => {
                r.none += 1;
                if matches!(not_in_tree_reason(text), Ok(Some(_))) {
                    problems.push(format!(
                        "releases/{v}.md: `{NOT_IN_TREE_FIELD}` states why a *path* is absent, and this record's `{FIELD}` is `none`, which names none"
                    ));
                }
                // D-R3: `none` is the owner's to accept, and the record says so beside this field.
                match accepted_risk_statement(text) {
                    None => problems.push(format!(
                        "releases/{v}.md: `{FIELD} none` requires the owner's accepted-risk statement in the same record (a section headed `Accepted risk`), and it has none. An unreviewed cut is a block the owner may accept and nobody else may wave through"
                    )),
                    Some(body) if !body.contains("Cut review") => problems.push(format!(
                        "releases/{v}.md: its accepted-risk statement does not name the `Cut review` field: a statement that accepts something else is not the owner accepting this"
                    )),
                    Some(_) => {}
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(r)
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pre-0.56 judgement, for the tests that are about carrying the field: nothing is published, which is irrelevant below
    /// [`RESOLVE_FLOOR`] and is what makes a `0.56.0` test here say so explicitly. Tests about resolution call [`evaluate`] with
    /// their own tree.
    fn ev(records: &[(String, String)]) -> Result<Report, Vec<String>> {
        evaluate(records, &|_| false)
    }

    /// A record at `v` with the given header field line and optional extra body.
    fn rec(field: &str, body: &str) -> String {
        format!(
            "# 0.55.0 — x\n\n**Release commit** `abc`.\n{field}\n\n## What this release is\n\nprose\n\n{body}"
        )
    }

    fn one(v: &str, text: String) -> Vec<(String, String)> {
        vec![(v.to_string(), text)]
    }

    // A FIXTURE, not an artefact: a well-formed path to a review record that does not exist (RFC-0.55-005 D-R10). The name is
    // deliberately one no real review record would carry; the shape is a valid path, which is what the tests assert.
    const REVIEW: &str = "**Cut review:** test-fixture-only/not-a-real-review-record.md";
    /// A **test fixture**, not a statement: the shape the check looks for, in words nobody has said.
    const RISK: &str = "## Accepted risk\n\nTEST FIXTURE ONLY. A real statement is the owner's, in the owner's words, about the `Cut review` field.\n";

    // ── D-R5, the three demonstrations ──────────────────────────────────────

    /// 1. field absent -> FAIL naming the file.
    #[test]
    fn a_record_at_the_floor_with_no_field_fails_naming_the_file() {
        let e = ev(&one("0.55.0", rec("", ""))).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].starts_with("releases/0.55.0.md: ") && e[0].contains("no `**Cut review:**` line"),
            "{e:?}"
        );
    }

    /// 2. `none` with no accepted-risk statement -> FAIL (and one that names a different field is no better).
    #[test]
    fn none_without_the_owners_accepted_risk_statement_fails() {
        let f = "**Cut review:** none — the architect produced and cut it and nobody reviewed";
        let e = ev(&one("0.55.0", rec(f, ""))).unwrap_err();
        assert!(
            e.len() == 1 && e[0].contains("requires the owner's accepted-risk statement"),
            "{e:?}"
        );
        // a statement that accepts something else
        let other = "## Accepted risk\n\nThe owner accepted a red gate 7.\n";
        let e = ev(&one("0.55.0", rec(f, other))).unwrap_err();
        assert!(
            e[0].contains("does not name the `Cut review` field"),
            "{e:?}"
        );
        // a section *about* an accepted risk is not the statement
        let about = "## Criterion 9 — the red run, and why it did not become an accepted risk\n\nCut review\n";
        let e = ev(&one("0.55.0", rec(f, about))).unwrap_err();
        assert!(
            e[0].contains("requires the owner's accepted-risk statement"),
            "{e:?}"
        );
    }

    /// 3. both present -> PASS; and a path alone -> PASS.
    #[test]
    fn a_path_passes_and_none_with_the_statement_naming_the_field_passes() {
        let r = ev(&one("0.55.0", rec(REVIEW, ""))).unwrap();
        assert_eq!((r.asked, r.paths, r.none), (1, 1, 0));
        let f = "**Cut review:** none — the architect produced and cut it and nobody reviewed";
        let r = ev(&one("0.55.0", rec(f, RISK))).unwrap();
        assert_eq!((r.asked, r.paths, r.none), (1, 0, 1));
    }

    /// Control: the floor is doing the work. The **same text**, with no field, is green one release below
    /// the floor and red at it -- so the FAIL above is not the field's mere absence.
    #[test]
    fn the_same_record_without_the_field_is_green_below_the_floor_and_red_at_it() {
        let text = rec("", "");
        let below = ev(&one("0.54.0", text.clone())).unwrap();
        assert_eq!((below.asked, below.below_floor), (0, 1));
        assert!(ev(&one("0.55.0", text.clone())).is_err());
        assert!(ev(&one("0.55.1", text.clone())).is_err());
        assert!(ev(&one("0.56.0", text)).is_err());
        // and every released record's version, back to the first, is below it
        for v in ["0.21.3", "0.30.0", "0.42.0", "0.54.0"] {
            assert!(ev(&one(v, rec("", ""))).is_ok(), "{v}");
        }
    }

    // ── the self-review probe (D-R1): the field cannot be satisfied by the cutter's own words ──

    #[test]
    fn pointing_the_field_at_the_cutters_own_record_or_a_section_of_it_fails() {
        for value in [
            "releases/0.55.0.md",
            "./releases/0.55.0.md",
            "../releases/0.55.0.md",
            "0.55.0.md",
            "releases//0.55.0.md",
            "releases/x/../0.55.0.md",
            "docs/../releases/0.55.0.md",
            "releases/../releases/0.55.0.md",
            "../0.55.0.md",
            "releases/./0.55.0.md",
            "releases/0.55.0.md#the-architects-own-findings-this-cut-recorded",
            "#the-architects-own-findings-this-cut-recorded",
            "the section \"The architect's own findings this cut, recorded\" below",
            "see the architect's own findings",
            "[the findings](releases/0.55.0.md)",
            "`releases/0.55.0.md`",
            "/home/x/review.md",
            "review.txt",
            "",
        ] {
            let f = format!("**Cut review:** {value}");
            assert!(
                ev(&one("0.55.0", rec(&f, RISK))).is_err(),
                "{value:?} must not satisfy the field, even with an accepted-risk statement beside it"
            );
        }
        // D-R7: the shape is refused (not normalised), and a `.` segment alone is not a shape problem
        for (v, shape) in [
            ("releases//0.55.0.md", true),
            ("releases/x/../0.55.0.md", true),
            ("docs/../releases/0.55.0.md", true),
            ("../reviews/r.md", true),
            ("reviews//r.md", true),
            ("reviews/./r.md", false),
            ("./reviews/r.md", false),
        ] {
            let e = field_of(&format!("# t\n**Cut review:** {v}\n"), "0.55.0");
            assert_eq!(e.is_err(), shape, "{v}: {e:?}");
            if shape {
                assert!(e.unwrap_err().contains("refuses the shape"), "{v}");
            }
        }
        // and `.` is still ignored for the precise own-record message
        let e = field_of("# t\n**Cut review:** ./releases/0.55.0.md\n", "0.55.0").unwrap_err();
        assert!(e.contains("this record's own file"), "{e}");
        // another record's file is not the cutter's own file here (the check cannot judge independence; D-R2)
        let f = "**Cut review:** releases/0.54.0.md";
        assert!(ev(&one("0.55.0", rec(f, ""))).is_ok());
    }

    #[test]
    fn none_needs_a_reason_and_is_not_a_path_that_begins_with_none() {
        for bad in ["none", "none.", "none —", "none:  ", "none -"] {
            let f = format!("**Cut review:** {bad}");
            assert!(ev(&one("0.55.0", rec(&f, RISK))).is_err(), "{bad:?}");
        }
        // `none` is a word, not a prefix: a path that merely begins with it is judged as a path
        assert_eq!(
            field_of("# t\n**Cut review:** nonexistent/review.md\n", "0.55.0"),
            Ok(Cut::Path("nonexistent/review.md".into()))
        );
    }

    #[test]
    fn the_field_is_read_from_the_header_only_and_once() {
        // in the body, after the first `## ` heading, it does not count
        let in_body = "# t\n\n## s\n\n**Cut review:** x/review.md\n";
        assert!(
            field_of(in_body, "0.55.0")
                .unwrap_err()
                .contains("no `**Cut review:**` line")
        );
        let twice = "# t\n**Cut review:** a/review.md\n**Cut review:** b/review.md\n\n## s\n";
        assert!(
            field_of(twice, "0.55.0")
                .unwrap_err()
                .contains("2 `**Cut review:**` lines")
        );
        for bad in [
            "**Cut review:**a/review.md",
            "  **Cut review:** a/review.md",
            "**Cut review:**",
        ] {
            assert!(
                field_of(&format!("# t\n{bad}\n"), "0.55.0").is_err(),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn every_problem_is_reported_not_only_the_first() {
        let recs = vec![
            ("0.55.0".to_string(), rec("", "")),
            ("0.56.0".to_string(), rec("**Cut review:** none — x", "")),
            ("0.54.0".to_string(), rec("", "")),
        ];
        let e = ev(&recs).unwrap_err();
        assert_eq!(e.len(), 2, "{e:?}");
        assert!(e[0].contains("0.55.0") && e[1].contains("0.56.0"));
    }

    /// The accepted-risk section is cut at the next heading of its own level, so a later section's words are not its body.
    #[test]
    fn the_statement_is_its_own_section_only() {
        let text =
            "# t\n\n## Accepted-risk statement\n\nsomething else\n\n## Later\n\nCut review\n";
        let body = accepted_risk_statement(text).unwrap();
        assert!(body.contains("something else") && !body.contains("Cut review"));
        assert!(accepted_risk_statement("# t\n\n## Other\n").is_none());
    }

    /// The real tree, at its tip: no record is at or above the written floor yet, so nothing is asked -- said here so the line the
    /// subcheck prints ("0 asked") is not mistaken for a pass that looked at something.
    #[test]
    fn the_floor_is_a_literal_and_the_real_released_records_are_all_below_it() {
        assert_eq!(FLOOR, "0.55.0");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../releases");
        let mut n = 0;
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(v) = name.strip_suffix(".md")
                && let Some(k) = version_key(v)
                && k < version_key(FLOOR).unwrap()
            {
                n += 1;
                let text = std::fs::read_to_string(e.path()).unwrap();
                assert!(
                    field_of(&text, v).is_err(),
                    "{v}: a released record carries no field, which is why the floor exists"
                );
            }
        }
        assert!(n >= 30, "the control read the real records: {n}");
    }

    // ── RFC-0.56-002 D3/D5: the value is resolved, from a later floor, and the pass says which case it saw ──────────────────────────

    const NOT_THERE: &str = "**Cut review:** releases/reviews/0.56.0-acceptance.md";
    const STATED: &str = "**Cut review not in this tree:** the cut review is held by the owner and is not published; the cut says so here";

    fn nothing(_: &str) -> bool {
        false
    }
    fn only(paths: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |p| paths.contains(&p)
    }

    /// Demonstration 1, acceptance 2: **a record naming a path the tree does not contain, with no stated reason, FAILS** -- and the
    /// failure names the path and says what would satisfy it. This is the test the line is *for*: shape-only passed it.
    #[test]
    fn a_record_naming_a_path_the_tree_lacks_with_no_stated_reason_fails_and_names_the_path() {
        let e = evaluate(&one("0.56.0", rec(NOT_THERE, "")), &nothing).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].starts_with("releases/0.56.0.md: ")
                && e[0].contains("\"releases/reviews/0.56.0-acceptance.md\"")
                && e[0].contains("is not in the tree this record is published in")
                && e[0].contains("states no reason")
                && e[0].contains(NOT_IN_TREE_FIELD),
            "{e:?}"
        );
    }

    /// Demonstration 1's control, acceptance 3: **the same record with the reason added passes, and the report says it was the stated case**.
    #[test]
    fn the_same_record_with_the_stated_reason_passes_and_says_it_was_the_stated_case() {
        let r = evaluate(
            &one("0.56.0", rec(&format!("{NOT_THERE}\n{STATED}"), "")),
            &nothing,
        )
        .unwrap();
        assert_eq!(
            (r.resolved, r.stated_absent, r.not_asked_to_resolve),
            (0, 1, 0)
        );
    }

    /// The other case: the path is in the tree. It passes, as the resolved case -- and **a reason beside a path that is there is false** and fails.
    #[test]
    fn a_path_in_the_tree_passes_as_resolved_and_a_reason_beside_it_is_false() {
        let tree = only(&["releases/reviews/0.56.0-acceptance.md"]);
        let r = evaluate(&one("0.56.0", rec(NOT_THERE, "")), &tree).unwrap();
        assert_eq!((r.resolved, r.stated_absent), (1, 0));
        let both = rec(&format!("{NOT_THERE}\n{STATED}"), "");
        let e = evaluate(&one("0.56.0", both), &tree).unwrap_err();
        assert!(
            e[0].contains("but it is") && e[0].contains("remove the line"),
            "{e:?}"
        );
    }

    /// A reason with no words, two of them, or one beside `none` (which names no path) are each refused.
    #[test]
    fn a_stated_reason_must_say_something_and_belongs_to_a_path() {
        let bare = format!("{NOT_THERE}\n{NOT_IN_TREE_FIELD}");
        let e = evaluate(&one("0.56.0", rec(&bare, "")), &nothing).unwrap_err();
        assert!(e[0].contains("gives no reason"), "{e:?}");
        let twice = format!("{NOT_THERE}\n{STATED}\n{STATED}");
        let e = evaluate(&one("0.56.0", rec(&twice, "")), &nothing).unwrap_err();
        assert!(
            e[0].contains("2 `**Cut review not in this tree:**` lines"),
            "{e:?}"
        );
        let none = format!("**Cut review:** none — x\n{STATED}");
        let e = evaluate(&one("0.56.0", rec(&none, RISK)), &nothing).unwrap_err();
        assert!(e.iter().any(|m| m.contains("which names none")), "{e:?}");
        // the reason is read from the header only, as the field is: one in the body does not count
        let in_body = rec(NOT_THERE, &format!("{STATED}\n"));
        assert!(evaluate(&one("0.56.0", in_body), &nothing).is_err());
    }

    /// **The two floors are two constants.** A merge would make `releases/0.55.0.md` -- published, edited by nobody -- fail; this fails the
    /// day someone "simplifies" them, naming the reason.
    #[test]
    fn the_floor_for_carrying_and_the_floor_for_resolving_are_different_and_ordered() {
        let (carry, resolve) = (
            version_key(FLOOR).unwrap(),
            version_key(RESOLVE_FLOOR).unwrap(),
        );
        assert_eq!(FLOOR, "0.55.0");
        assert_eq!(RESOLVE_FLOOR, "0.56.0");
        assert!(
            carry < resolve,
            "resolution is asked of a later release than carrying is: `releases/0.55.0.md` names a `.git-exclude/` path and is not edited"
        );
    }

    /// Demonstration 3, acceptance 6: **the real, published `0.55.0` record still passes**, with nothing published at all -- the control that
    /// shows it passes because resolution is not asked of it, not because its path happens to be in the tree.
    #[test]
    fn the_published_0_55_0_record_still_passes_with_nothing_in_the_tree() {
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../releases/0.55.0.md"),
        )
        .unwrap();
        let r = evaluate(&one("0.55.0", text.clone()), &nothing).unwrap();
        assert_eq!((r.paths, r.not_asked_to_resolve, r.resolved), (1, 1, 0));
        // and the same text read as a record of the resolving release is the one that fails
        let e = evaluate(&one("0.56.0", text), &nothing).unwrap_err();
        assert!(
            e[0].contains("is not in the tree this record is published in"),
            "{e:?}"
        );
    }

    /// Demonstration 3: mutate `0.55.0`'s value to a typo'd `.git-exclude/` path -- still passes the *carrying* floor (nobody asks it to resolve),
    /// and a `0.56.0` record with the same value fails.
    #[test]
    fn a_typod_git_exclude_path_passes_at_0_55_0_and_fails_at_0_56_0() {
        let typo = "**Cut review:** .git-exclude/reviewed/review-record-0.55.0-candidat.md";
        assert!(evaluate(&one("0.55.0", rec(typo, "")), &nothing).is_ok());
        assert!(evaluate(&one("0.55.1", rec(typo, "")), &nothing).is_ok());
        let e = evaluate(&one("0.56.0", rec(typo, "")), &nothing).unwrap_err();
        assert!(e[0].contains("review-record-0.55.0-candidat.md"), "{e:?}");
    }

    /// `ignored_by` against the repository's real `.gitignore`: the paths a record could cite, and are or are not in a clone.
    #[test]
    fn the_real_gitignore_says_which_citable_paths_a_clone_does_not_contain() {
        let gi = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.gitignore"),
        )
        .unwrap();
        for (path, ignored) in [
            (
                ".git-exclude/reviewed/review-record-0.55.0-candidate.md",
                true,
            ),
            ("./.git-exclude/reviewed/x.md", true),
            ("tests/runs/20261208-143446/summary.json", true),
            ("docs/book/index.html", true),
            ("releases/reviews/0.56.0-acceptance.md", false),
            ("releases/0.55.0.md", false),
            (
                "tests/evidence/RFC-0.28-001/svc-ready-accepted-unauthorized-rejected.log",
                false,
            ),
            ("docs/src/releasing/v1-limitations.md", false),
            // a name that merely *starts* like an ignored directory is not under it
            (".git-exclude-notes/x.md", false),
            ("a/.git-exclude/x.md", false),
        ] {
            assert_eq!(ignored_by(&gi, path), ignored, "{path}");
        }
    }

    /// The shapes of pattern the function reads, on a small text of its own -- including that a directory pattern ignores what is under it,
    /// an unanchored name matches at any depth, and a glob or a negation line is *not read* (so it never ignores anything here).
    #[test]
    fn ignored_by_reads_anchored_and_unanchored_names_and_skips_globs_and_negations() {
        let gi = "# c\n/a/\nb/c/\nname\n*.x\n!/a/keep.md\n\n";
        assert!(ignored_by(gi, "a/z.md") && ignored_by(gi, "a/d/z.md"));
        assert!(
            !ignored_by(gi, "a"),
            "a bare file `a` is not under the directory `a/`"
        );
        assert!(ignored_by(gi, "b/c/q.md") && !ignored_by(gi, "x/b/c/q.md"));
        assert!(
            ignored_by(gi, "p/name") && ignored_by(gi, "name/q.md") && !ignored_by(gi, "p/names")
        );
        assert!(
            !ignored_by(gi, "z.x"),
            "a glob line is not read, and the subset says so"
        );
        assert!(
            ignored_by(gi, "a/keep.md"),
            "a negation line is not read either"
        );
    }
}
