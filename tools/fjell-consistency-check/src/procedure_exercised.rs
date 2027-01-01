//! RFC-0.56-004 (D1-D5): **a procedure document does not get to assert what happened -- a table does, and a gate resolves what the table cites.**
//!
//! `release-checklist.md` is the document a cutter *follows*. A sentence in it about what a cut did ("exercised for the first time at the 0.48.0 cut")
//! stood for seven releases as though it were a record, and nothing read it; the Pages remedy followed at the 0.55.0 cut was the same class and
//! failed. The pattern the project already accepts is to **derive the claim** (`landing-page`, `exit-criteria`, `required-evidence`). This is that,
//! for the one kind of claim in the release documents that was still hand-maintained.
//!
//! **What it judges, and where each figure comes from -- none is typed here (D3, E-125):**
//!
//! * **The population is the checklist's own step headings.** A heading of any level (the checklist uses 2 and 3), outside a fenced block, whose text begins `Step `, is a
//!   step; its id is what follows (`1`, `3a`, `7b`, `12b` -- *not* all plain integers, so a derivation assuming `^## Step \d+$` would silently drop
//!   those with a letter). A step added to the checklist adds a row with no answer, and the subcheck is **red until it is answered**. A step heading whose id
//!   cannot be read **refuses** rather than being left out, for the same reason a parse that finds nothing refuses: a checker of an empty
//!   population passes.
//! * **The table is found by its header cells** (`Step | Last exercised at | Locator | Note`), not by a heading or a sentence; none or two refuses.
//! * **A row's answer is `never` or a release** (D1). `never` carries a reason in the *Note* cell. **A row that names a release must cite evidence
//!   inside that release's own record** (the D1 revision): a heading in `releases/<that release>.md` **that carries the row's step id** (D5a), and the
//!   release must be at or above the written floor (D5). A locator into a *different* release's record is
//!   red naming both; a release with no locator, or a record that does not exist, is red.
//! * **A locator is only a kind a gate can resolve offline (D2), and each through the definition the tree already has:** a link whose target
//!   [`crate::citation::classify`] turns into a repository path (an absolute repository URL, or a relative path -- *not* a foreign URL); an erratum id,
//!   through `errata::parse_summary_rows`, the one live-status parser. Only the heading half is this module's own: a fragment on a link to a
//!   Markdown file must be the GitHub-style slug of a heading in that file. **No network and no phrase matching** (D4): nothing here names a sentence
//!   fragment of any document -- the strings it compares against are structure (a heading marker, `Step `, `never`, the table's header cells, `releases/`).
//!
//! **Not covered, and said in the PASS line (the RFC's own words):** the gate cannot tell that a row's answer is true -- it resolves a locator, and a
//! cutter can write `0.55.0` beside a step they did not perform, citing any heading that exists. It does not reach prose outside the enumerated steps,
//! does not judge whether a step is worth having, and does not check the GitHub-side facts that found the case (a Release's asset count), which stay
//! a cut-time reading by a person.
//!
//! This is a binary-crate module, beside `evidence`, because [`crate::citation`] is (the two subchecks that already shared it live here).
//!
//! **The floor is on which release a row may name, and it is [`FLOOR`] = `1.0.0` (D5, revised in review).** The first implementation reported, correctly,
//! that a floor had nothing to attach to; it attaches here: the table's own preface says running the same command inside the v0 cycle's procedure is not
//! this checklist's step performed, so a row naming any release that exists is refused, because that release's cut did not follow this procedure. Written,
//! not derived (RFC-0.55-005 D-R4): the reason is in the constant's source.
//!
//! **D5a: a row naming a release must cite a heading that carries that row's step id** (`Step <id>`, by the same parse the population uses). The floor
//! refuses every record that exists; it does not keep the *first* post-floor green honest, because any real heading of the named record would resolve.
//! Still not a judgement of what a heading *says*: a heading `Step 12b -- anything` in the right record passes, and the PASS line says so. It binds only
//! rows that name a release -- a `never` row makes no positive claim and its reason-citation needs no step id.

use crate::citation::{Citation, classify};
use fjell_consistency_check::errata::{extract_erratum_id, parse_summary_rows};
use fjell_consistency_check::exit_criteria::{cells, is_evidence};
use fjell_consistency_check::release_records::{is_bare_tag, version_key};
use std::collections::BTreeSet;
use std::process::ExitCode;

/// The header cells that identify the table, in order.
pub const TABLE_HEADER: [&str; 4] = ["Step", "Last exercised at", "Locator", "Note"];

/// The answer for a step no record says was performed as written.
pub const NEVER: &str = "never";

/// **The floor: the lowest release a row may name (D5, revised in review).** This checklist is scoped to `v1.0.0` -- its own first lines say it does not
/// apply to any release before it, and the table's preface says running the same command inside the v0 cycle's procedure is not this checklist's step
/// performed. So **no record that exists may be named**: a row naming a release below this one is red, because that release's cut did not follow this
/// procedure. **Written, not derived, for RFC-0.55-005 D-R4's reason:** a derived floor here would be "the first release whose record says it followed
/// this checklist" -- undefined until one does, and so satisfied by nobody ever doing it.
pub const FLOOR: &str = "1.0.0";

/// Where a release's own record lives, relative to the repository root.
const RECORD_DIR: &str = "releases/";

/// The directory a relative link in the checklist resolves against.
pub const CHECKLIST_DIR: &str = "docs/src/releasing";

/// What the gate needs from the tree. A trait so tests state what a constructed tree contains.
pub trait World {
    /// The text of a file, by repository-relative path; `None` if it does not exist or is not a file.
    fn read(&self, repo_path: &str) -> Option<String>;
}

/// What a row says was last exercised.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Answer {
    Never,
    Release(String),
    /// Neither `never` nor a release: the text, so the failure can quote it.
    Unreadable(String),
}

/// One row of the table.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Row {
    pub step: String,
    pub answer: Answer,
    /// The raw locator cell.
    pub locator: String,
    pub note: String,
    /// 1-based line in the checklist, for the failure text.
    pub line: usize,
}

/// A fence opener/closer line: three or more backticks or tildes at the start (after indentation).
fn is_fence(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("```") || t.starts_with("~~~")
}

/// `(level, text)` of every ATX heading outside a fenced block, with its 1-based line.
fn headings(text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut in_fence = false;
    for (i, line) in text.lines().enumerate() {
        if is_fence(line) {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let hashes = line.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
            out.push((i + 1, hashes, line[hashes..].trim().to_string()));
        }
    }
    out
}

/// GitHub's anchor for a heading: lower-cased, spaces to hyphens, everything that is not alphanumeric, `-` or `_` dropped. (Two equal headings get a
/// `-1` suffix on the site; that form is not produced here, so a link to the second of two equal headings does not resolve -- red, loudly.)
pub fn slug(heading: &str) -> String {
    heading
        .chars()
        .filter_map(|c| {
            if c == ' ' {
                Some('-')
            } else if c.is_alphanumeric() || c == '-' || c == '_' {
                Some(c.to_lowercase().next().unwrap_or(c))
            } else {
                None
            }
        })
        .collect()
}

/// What a heading's text says about being a step: the one parse the population and the cited-heading rule share.
#[derive(Debug, PartialEq, Eq)]
enum StepHeading {
    NotAStep,
    Id(String),
    /// Begins `Step ` but the id is not digits then optional lower-case letters.
    Unreadable(String),
}

fn classify_step_heading(text: &str) -> StepHeading {
    let Some(rest) = text.strip_prefix("Step ") else {
        return StepHeading::NotAStep;
    };
    let id: String = rest.chars().take_while(|c| !c.is_whitespace()).collect();
    let digits = id.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 || !id[digits..].chars().all(|c| c.is_ascii_lowercase()) {
        return StepHeading::Unreadable(id);
    }
    StepHeading::Id(id)
}

/// The step ids of the checklist, in document order. `Err` -- never an empty `Ok` -- when none is found, when two share an id, or when a heading
/// that begins `Step ` has an id this parse cannot read (a step silently left out of the population is a row nobody is asked for).
pub fn steps_of_checklist(checklist: &str) -> Result<Vec<String>, String> {
    let mut ids: Vec<String> = Vec::new();
    for (line, _level, text) in headings(checklist) {
        let id = match classify_step_heading(&text) {
            StepHeading::NotAStep => continue,
            StepHeading::Id(id) => id,
            StepHeading::Unreadable(id) => {
                return Err(format!(
                    "line {line}: a heading begins `Step ` but its id ({id:?}) is not digits then optional lower-case letters (`3a`, `12b`), so the step would be left out of the population and no row would be asked for it; rename it or teach the parse the new form"
                ));
            }
        };
        if ids.contains(&id) {
            return Err(format!(
                "line {line}: two step headings share the id `{id}`; which one a row answers is ambiguous"
            ));
        }
        ids.push(id);
    }
    if ids.is_empty() {
        return Err("the checklist has no step heading (level 2 or 3, beginning `Step `), so the population is empty and a table would be checked against nothing: refused, not passed".into());
    }
    Ok(ids)
}

/// The rows of the one table whose header is [`TABLE_HEADER`]. `Err` when there is none, or two.
pub fn rows_of_checklist(checklist: &str) -> Result<Vec<Row>, String> {
    let lines: Vec<&str> = checklist.lines().collect();
    let mut starts = Vec::new();
    let mut in_fence = false;
    for (i, l) in lines.iter().enumerate() {
        if is_fence(l) {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence && l.trim_start().starts_with('|') && cells(l) == TABLE_HEADER {
            starts.push(i);
        }
    }
    let start = match starts.as_slice() {
        [one] => *one,
        [] => {
            return Err(format!(
                "the checklist has no table whose header is `| {} |`, so no step has a recorded answer: a renamed or removed table is a failure, not a pass over nothing",
                TABLE_HEADER.join(" | ")
            ));
        }
        many => {
            return Err(format!(
                "the checklist has {} tables headed `| {} |` (lines {}); which one answers the steps is ambiguous",
                many.len(),
                TABLE_HEADER.join(" | "),
                many.iter()
                    .map(|i| (i + 1).to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    };
    let mut rows = Vec::new();
    for (i, l) in lines.iter().enumerate().skip(start + 1) {
        let t = l.trim_start();
        if !t.starts_with('|') {
            break;
        }
        let c = cells(l);
        if c.iter()
            .all(|x| x.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
        {
            continue; // the separator row
        }
        if c.len() != TABLE_HEADER.len() {
            return Err(format!(
                "line {}: a row of the table has {} cells, not {}; a `|` inside a cell shifts every cell after it",
                i + 1,
                c.len(),
                TABLE_HEADER.len()
            ));
        }
        let answer = if c[1] == NEVER {
            Answer::Never
        } else if is_bare_tag(&c[1]) {
            Answer::Release(c[1].clone())
        } else {
            Answer::Unreadable(c[1].clone())
        };
        rows.push(Row {
            step: c[0].clone(),
            answer,
            locator: c[2].clone(),
            note: c[3].clone(),
            line: i + 1,
        });
    }
    Ok(rows)
}

/// One thing a locator cell cites.
#[derive(Debug, PartialEq, Eq)]
pub enum Locator {
    /// A repository path, and the fragment (the heading's slug) if there was one.
    Path {
        path: String,
        fragment: Option<String>,
        shown: String,
    },
    /// An erratum id.
    Erratum(String),
    /// A link this repository cannot check: a foreign URL.
    Foreign(String),
}

/// The locators in a cell: every `[text](target)` link, and every `E-nnn` token outside a link.
pub fn locators_of(cell: &str, repository_url: &str) -> Vec<Locator> {
    let mut out = Vec::new();
    let mut rest = cell;
    let mut outside = String::new();
    while let Some(open) = rest.find("](") {
        let Some(text_start) = rest[..open].rfind('[') else {
            outside.push_str(&rest[..open + 2]);
            rest = &rest[open + 2..];
            continue;
        };
        let Some(close) = rest[open + 2..].find(')') else {
            break;
        };
        outside.push_str(&rest[..text_start]);
        outside.push(' ');
        let target = &rest[open + 2..open + 2 + close];
        let (bare, fragment) = match target.split_once('#') {
            Some((b, f)) => (b, Some(f.to_string()).filter(|f| !f.is_empty())),
            None => (target, None),
        };
        match classify(bare, repository_url) {
            Citation::Repository(path) => out.push(Locator::Path {
                path,
                fragment,
                shown: target.to_string(),
            }),
            Citation::Relative(p) => out.push(Locator::Path {
                path: normalise(&format!("{CHECKLIST_DIR}/{p}")),
                fragment,
                shown: target.to_string(),
            }),
            Citation::Foreign(f) => out.push(Locator::Foreign(f.to_string())),
        }
        rest = &rest[open + 2 + close + 1..];
    }
    outside.push_str(rest);
    for word in outside.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
        if let Some(id) = extract_erratum_id(word)
            && id == word
        {
            out.push(Locator::Erratum(id));
        }
    }
    out
}

fn normalise(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for p in path.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            x => parts.push(x),
        }
    }
    parts.join("/")
}

/// `Some(version)` if `path` is a release record, `releases/<bare tag>.md`.
fn record_version(path: &str) -> Option<&str> {
    let v = path.strip_prefix(RECORD_DIR)?.strip_suffix(".md")?;
    is_bare_tag(v).then_some(v)
}

/// Every problem with the table, in the order a reader fixes them, at the written [`FLOOR`]. Empty means the table is as the RFC asks.
pub fn problems(checklist: &str, errata: &str, repository_url: &str, w: &dyn World) -> Vec<String> {
    problems_at(checklist, errata, repository_url, w, FLOOR)
}

/// [`problems`] with the floor injected, so a test states which releases a constructed table may name (the `required_evidence` shape).
pub fn problems_at(
    checklist: &str,
    errata: &str,
    repository_url: &str,
    w: &dyn World,
    floor: &str,
) -> Vec<String> {
    let steps = match steps_of_checklist(checklist) {
        Ok(s) => s,
        Err(e) => return vec![e],
    };
    let rows = match rows_of_checklist(checklist) {
        Ok(r) => r,
        Err(e) => return vec![e],
    };
    let known: BTreeSet<String> = parse_summary_rows(errata)
        .into_iter()
        .map(|r| r.id)
        .collect();
    // RFC-0.57-012 Part 2 (CHECK-011): **a register that could not be read is not a register with no erratum.** With an empty `known` every row that cites
    // an erratum is red and every row that cites none is green, so a register that was emptied, renamed or unparsable passed while the checklist named no
    // erratum -- a check that could not run said PASS.
    if known.is_empty() {
        return vec![format!(
            "the errata register has no row in its Summary table, so no erratum locator can be judged: the register is empty, or this check cannot read it (`{}` is where it looks)",
            "rfcs/ERRATA.md"
        )];
    }
    let mut out = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for r in &rows {
        if !seen.insert(r.step.as_str()) {
            out.push(format!(
                "line {}: two rows answer step `{}`",
                r.line, r.step
            ));
        }
        if !steps.contains(&r.step) {
            out.push(format!("line {}: the row for step `{}` names a step the checklist does not have (it was renamed or removed, and the answer is stale)", r.line, r.step));
        }
    }
    for s in &steps {
        if !seen.contains(s.as_str()) {
            out.push(format!("step `{s}` has a heading in the checklist and no row in the table: answer it (`never`, or a release with the heading in its record that says so)"));
        }
    }
    for r in &rows {
        let who = format!("line {}: row for step `{}`", r.line, r.step);
        let locators = locators_of(&r.locator, repository_url);
        let mut own_record_heading = false;
        for l in &locators {
            match l {
                Locator::Foreign(f) => out.push(format!("{who}: locator `{f}` is a URL this repository cannot check (only an absolute URL into this repository's default branch, a relative path, or an erratum id)")),
                Locator::Erratum(id) => {
                    if !known.contains(id) {
                        out.push(format!("{who}: locator `{id}` is not an erratum in the register's Summary table"));
                    }
                }
                Locator::Path { path, fragment, shown } => {
                    let Some(text) = w.read(path) else {
                        out.push(format!("{who}: locator `{shown}` does not resolve: `{path}` is not a file in the tree"));
                        continue;
                    };
                    let heading_ok = match fragment {
                        None => true,
                        Some(f) if path.ends_with(".md") => {
                            let ok = headings(&text).iter().any(|(_, _, h)| slug(h) == *f);
                            if !ok {
                                out.push(format!("{who}: locator `{shown}` does not resolve: `{path}` has no heading whose anchor is `#{f}`"));
                            }
                            ok
                        }
                        Some(f) => {
                            out.push(format!("{who}: locator `{shown}` has a heading anchor `#{f}` on `{path}`, which is not a Markdown file"));
                            false
                        }
                    };
                    if let (Answer::Release(v), Some(rec)) = (&r.answer, record_version(path)) {
                        if rec != v {
                            out.push(format!("{who}: names release `{v}` but cites `{path}`, the record of `{rec}` -- evidence for a release is inside that release's own record"));
                        } else if let (Some(f), true) = (fragment, heading_ok) {
                            // D5a: the cited heading must itself carry THIS row's step id -- structure against structure, the parse the population uses.
                            own_record_heading |= headings(&text).iter().any(|(_, _, h)| {
                                slug(h) == *f && classify_step_heading(h) == StepHeading::Id(r.step.clone())
                            });
                        }
                    }
                }
            }
        }
        match &r.answer {
            Answer::Unreadable(t) => out.push(format!(
                "{who}: the answer `{t}` is neither `{NEVER}` nor a release (`N.N.N`)"
            )),
            Answer::Never => {
                if !is_evidence(&r.note) {
                    out.push(format!("{who}: `{NEVER}` carries no reason in the Note cell (empty or a placeholder); a step never run must say why, so it cannot quietly become a past-tense claim"));
                }
            }
            Answer::Release(v) => {
                if let (Some(have), Some(want)) = (version_key(v), version_key(floor))
                    && have < want
                {
                    out.push(format!("{who}: names release `{v}`, below the floor `{floor}`: that release's cut did not follow this procedure (this checklist is scoped to `v1.0.0`; running the same command inside the v0 cycle's procedure is not this step performed), so no record of it can be evidence that this step was exercised"));
                }
                if w.read(&format!("{RECORD_DIR}{v}.md")).is_none() {
                    out.push(format!(
                        "{who}: names release `{v}`, which has no record at `{RECORD_DIR}{v}.md`"
                    ));
                } else if !own_record_heading {
                    out.push(format!("{who}: names release `{v}` but cites no heading inside `{RECORD_DIR}{v}.md` that resolves and carries this row's step id (a heading `Step {}`) -- a row that names a release must cite evidence in that release's own record, in the heading about this step", r.step));
                }
            }
        }
    }
    out
}

/// The PASS line: counts derived from the table, then what a green does **not** say (the RFC's own list).
pub fn render_pass(checklist: &str) -> String {
    let steps = steps_of_checklist(checklist).map(|s| s.len()).unwrap_or(0);
    let rows = rows_of_checklist(checklist).unwrap_or_default();
    let never = rows.iter().filter(|r| r.answer == Answer::Never).count();
    format!(
        "procedure-exercised: PASS ({steps} steps, each with a row: {never} `{NEVER}`, {} naming a release; every locator resolves). \
         NOT covered: whether a row's answer is TRUE -- it resolves a locator, and a cutter can write a release beside a step they did not perform; \
         prose outside the enumerated steps; whether a step is worth having; the GitHub-side facts (a Release's asset count), which stay a cut-time reading by a person",
        rows.len() - never
    )
}

const NAME: &str = "procedure-exercised";
const CHECKLIST: &str = "docs/src/releasing/release-checklist.md";
const ERRATA: &str = "rfcs/ERRATA.md";

/// The working tree, read from the repository root the subchecks run in.
struct Disk;
impl World for Disk {
    fn read(&self, repo_path: &str) -> Option<String> {
        std::fs::read_to_string(repo_path).ok()
    }
}

/// The subcheck: read the checklist, the register and the book's repository URL, judge, print.
pub fn check() -> ExitCode {
    let Some(checklist) = crate::read_file(NAME, CHECKLIST) else {
        return ExitCode::FAILURE;
    };
    let Some(errata) = crate::read_file(NAME, ERRATA) else {
        return ExitCode::FAILURE;
    };
    let repository_url = match crate::citation::repository_url() {
        Ok(u) => u,
        Err(e) => {
            eprintln!("{NAME}: FAIL — {e}");
            return ExitCode::FAILURE;
        }
    };
    let found = problems(&checklist, &errata, &repository_url, &Disk);
    if found.is_empty() {
        println!("{}", render_pass(&checklist));
        ExitCode::SUCCESS
    } else {
        eprintln!("{NAME}: FAIL ({CHECKLIST})");
        for p in &found {
            eprintln!("  {p}");
        }
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const REPO: &str = "https://example.test/org/repo";

    struct Tree(BTreeMap<String, String>);
    impl World for Tree {
        fn read(&self, p: &str) -> Option<String> {
            self.0.get(p).cloned()
        }
    }
    fn tree(files: &[(&str, &str)]) -> Tree {
        Tree(
            files
                .iter()
                .map(|(p, t)| (p.to_string(), t.to_string()))
                .collect(),
        )
    }

    const ERRATA: &str = "## Summary\n\n| Erratum | Tracking | Status |\n|---|---|---|\n| E-172 pages | RFC-0.56-003 | OPEN |\n";

    /// A checklist with the ids the real one has -- `3a`, `7b`, `12b` are not plain integers -- and the table answering them.
    fn checklist(extra_step: &str, rows: &str) -> String {
        format!(
            "# C\n\n## Pre-flight\n\n```bash\n## Step 99 — inside a fence is not a step\n```\n\n## Step 1 — a\n\n## Step 3a — b\n\n## Step 7b — c\n\n### Step 12b — d\n{extra_step}\n\n## The table\n\n| Step | Last exercised at | Locator | Note |\n|---|---|---|---|\n{rows}\n\nafter\n"
        )
    }
    const ALL_NEVER: &str = "| 1 | never | — | scoped to v1.0.0 |\n| 3a | never | — | scoped to v1.0.0 |\n| 7b | never | — | scoped to v1.0.0 |\n| 12b | never | — | scoped to v1.0.0 |";

    fn p(c: &str, files: &[(&str, &str)]) -> Vec<String> {
        problems(c, ERRATA, REPO, &tree(files))
    }

    /// CHECK-011: a register with no readable Summary row is refused, **even when the checklist cites no erratum** (then nothing else would have said so).
    #[test]
    fn a_register_that_cannot_be_read_is_refused_and_not_passed_over() {
        let c = checklist("", ALL_NEVER);
        assert!(
            problems(&c, ERRATA, REPO, &tree(&[])).is_empty(),
            "control: a readable register passes"
        );
        for broken in [
            "",
            "# Errata\n\nno table here\n",
            "## Summary\n\n| Erratum | Tracking | Status |\n|---|---|---|\n",
        ] {
            let found = problems(&c, broken, REPO, &tree(&[]));
            assert!(
                found
                    .iter()
                    .any(|f| f.contains("no row in its Summary table")),
                "{broken:?}: {found:?}"
            );
        }
    }

    #[test]
    fn the_population_is_the_step_headings_with_ids_that_are_not_plain_integers() {
        let ids = steps_of_checklist(&checklist("", ALL_NEVER)).unwrap();
        assert_eq!(
            ids,
            ["1", "3a", "7b", "12b"],
            "a fence's `## Step 99` is not a step; a level-3 `### Step 12b` is"
        );
        assert!(p(&checklist("", ALL_NEVER), &[]).is_empty());
    }

    /// Criterion 1: a step added in a scratch tree turns the subcheck red, and the failure names it.
    #[test]
    fn a_step_added_to_the_checklist_is_red_until_it_is_answered() {
        let c = checklist("\n## Step 13 — new\n", ALL_NEVER);
        let found = p(&c, &[]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("step `13` has a heading in the checklist and no row"),
            "{found:?}"
        );
        // answering it clears it
        let answered = checklist(
            "\n## Step 13 — new\n",
            &format!("{ALL_NEVER}\n| 13 | never | — | scoped |"),
        );
        assert!(p(&answered, &[]).is_empty());
    }

    #[test]
    fn a_row_for_a_step_that_is_gone_is_stale_and_red() {
        let c = checklist("", &format!("{ALL_NEVER}\n| 8 | never | — | scoped |"));
        assert!(
            p(&c, &[])
                .iter()
                .any(|m| m.contains("row for step `8` names a step the checklist does not have")),
            "{:?}",
            p(&c, &[])
        );
        let dup = checklist("", &format!("{ALL_NEVER}\n| 1 | never | — | again |"));
        assert!(
            p(&dup, &[])
                .iter()
                .any(|m| m.contains("two rows answer step `1`"))
        );
    }

    /// An unreadable population or table refuses; it never passes over nothing.
    #[test]
    fn a_parse_that_finds_nothing_or_cannot_read_refuses() {
        assert!(
            steps_of_checklist("# C\n\nno steps\n")
                .unwrap_err()
                .contains("empty")
        );
        assert!(
            steps_of_checklist("## Step Alpha — x\n")
                .unwrap_err()
                .contains("not digits then optional lower-case letters")
        );
        assert!(
            steps_of_checklist("## Step 3A — x\n")
                .unwrap_err()
                .contains("not digits")
        );
        assert!(
            steps_of_checklist("## Step 2 — x\n## Step 2 — y\n")
                .unwrap_err()
                .contains("share the id `2`")
        );
        let no_table = "## Step 1 — a\n";
        assert!(p(no_table, &[])[0].contains("no table whose header is"));
        let two = format!(
            "{}\n{}",
            checklist("", ALL_NEVER),
            "| Step | Last exercised at | Locator | Note |\n|---|---|---|---|\n"
        );
        assert!(p(&two, &[])[0].contains("2 tables"), "{:?}", p(&two, &[]));
        let ragged = checklist("", "| 1 | never | — |");
        assert!(p(&ragged, &[])[0].contains("a row of the table has 3 cells"));
    }

    /// Criterion 2: a row whose locator does not resolve is red, naming the row and the locator -- each kind.
    #[test]
    fn a_locator_that_does_not_resolve_is_red_naming_the_row_and_the_locator() {
        let rec = "# R\n\n## What happened\n";
        let files = [
            ("releases/0.55.0.md", rec),
            ("docs/x.md", "# X\n"),
            ("data.txt", "x"),
        ];
        let base = |loc: &str| {
            checklist(
                "",
                &format!(
                    "| 1 | never | {loc} | why |\n| 3a | never | — | w |\n| 7b | never | — | w |\n| 12b | never | — | w |"
                ),
            )
        };
        // resolves: a repository URL with a heading, a relative path, a file, an erratum id
        for good in [
            "[r](https://example.test/org/repo/blob/main/releases/0.55.0.md#what-happened)",
            "[x](https://example.test/org/repo/blob/main/docs/x.md)",
            "[x](../../x.md)",
            "E-172",
        ] {
            assert!(
                p(&base(good), &files).is_empty(),
                "{good}: {:?}",
                p(&base(good), &files)
            );
        }
        for (bad, says) in [
            (
                "[r](https://example.test/org/repo/blob/main/releases/0.99.0.md#h)",
                "`releases/0.99.0.md` is not a file in the tree",
            ),
            (
                "[r](https://example.test/org/repo/blob/main/releases/0.55.0.md#no-such-heading)",
                "no heading whose anchor is `#no-such-heading`",
            ),
            (
                "[r](https://example.test/org/repo/blob/main/data.txt#h)",
                "which is not a Markdown file",
            ),
            (
                "E-999",
                "`E-999` is not an erratum in the register's Summary table",
            ),
            (
                "[r](https://elsewhere.test/a)",
                "a URL this repository cannot check",
            ),
        ] {
            let found = p(&base(bad), &files);
            assert_eq!(found.len(), 1, "{bad}: {found:?}");
            assert!(
                found[0].contains("row for step `1`") && found[0].contains(says),
                "{bad}: {found:?}"
            );
        }
    }

    #[test]
    fn never_must_say_why_and_a_release_must_be_one() {
        let row = |a: &str, note: &str| {
            checklist(
                "",
                &format!(
                    "| 1 | {a} | — | {note} |\n| 3a | never | — | w |\n| 7b | never | — | w |\n| 12b | never | — | w |"
                ),
            )
        };
        for placeholder in ["", "—", "TBD", "n/a"] {
            assert!(
                p(&row("never", placeholder), &[])
                    .iter()
                    .any(|m| m.contains("carries no reason")),
                "{placeholder:?}"
            );
        }
        assert!(
            p(&row("last week", "x"), &[])
                .iter()
                .any(|m| m.contains("neither `never` nor a release"))
        );
        assert!(
            p(&row("0.55", "x"), &[])
                .iter()
                .any(|m| m.contains("neither `never` nor a release"))
        );
    }

    /// A table whose row for step `12b` -- the step the attach lives under -- names `version`; the others are `never`.
    fn release_row(version: &str, locator: &str) -> String {
        checklist(
            "",
            &format!(
                "| 1 | never | — | w |\n| 3a | never | — | w |\n| 7b | never | — | w |\n| 12b | {version} | {locator} | n |"
            ),
        )
    }
    /// A floor low enough that a constructed table may name the records below, so a test of one rule is not decided by the other.
    const LOW: &str = "0.1.0";
    fn pl(c: &str, files: &[(&str, &str)]) -> Vec<String> {
        problems_at(c, ERRATA, REPO, &tree(files), LOW)
    }
    fn at_floor(c: &str, files: &[(&str, &str)]) -> Vec<String> {
        problems(c, ERRATA, REPO, &tree(files))
    }
    const REC_048: &str = "# 0.48.0\n\n## What this release is\n\n### Step 12b — Sign the archive\n\n### The GitHub Release — the first real fire\n";
    const REC_055: &str = "# 0.55.0\n\n## Tag and publish\n\n### Step 12b was not performed\n";
    const REC_100: &str = "# 1.0.0\n\n## Tag and publish\n\n### Step 12b — Sign the archive\n\n### What this release is\n";
    const U: &str = "https://example.test/org/repo/blob/main/releases/";

    /// Criterion 7, as the amended RFC states it. The row naming `0.48.0` for the archive attach is refused **because that release's cut did not follow
    /// this procedure -- it is below D5's floor** -- and not because of what any heading records. The control that tells C1 from C2 (D-R5's shape): the
    /// SAME row citing a heading that carries the step id is still red at the floor, and the same heading under a constructed `1.0.0` record passes.
    #[test]
    fn a_row_naming_a_release_below_the_floor_is_red_even_with_the_right_heading() {
        let files = [
            ("releases/0.48.0.md", REC_048),
            ("releases/1.0.0.md", REC_100),
        ];
        let below = release_row(
            "0.48.0",
            &format!("[x]({U}0.48.0.md#step-12b--sign-the-archive)"),
        );
        let found = at_floor(&below, &files);
        assert_eq!(
            found.len(),
            1,
            "exactly the floor, and nothing about the heading: {found:?}"
        );
        assert!(
            found[0].contains("row for step `12b`")
                && found[0].contains("names release `0.48.0`, below the floor `1.0.0`")
                && found[0].contains("did not follow this procedure"),
            "{found:?}"
        );
        // the same heading, lifted from a record that exists to the first one that may be named
        let at = release_row(
            "1.0.0",
            &format!("[x]({U}1.0.0.md#step-12b--sign-the-archive)"),
        );
        assert!(at_floor(&at, &files).is_empty());
        // and the floor is a bare comparison: one release below it, one at it, one above
        for (v, red) in [
            ("0.99.9", true),
            ("1.0.0", false),
            ("1.0.1", false),
            ("2.0.0", false),
        ] {
            let rec = REC_100.replace("1.0.0", v);
            let path = format!("releases/{v}.md");
            let c = release_row(v, &format!("[x]({U}{v}.md#step-12b--sign-the-archive)"));
            let f = at_floor(&c, &[(path.as_str(), rec.as_str())]);
            assert_eq!(!f.is_empty(), red, "{v}: {f:?}");
        }
    }

    /// D5a: the criterion-7 reconstruction, with the floor lowered so the OTHER rule is the one under test. A fabricated heading is red as before; and the
    /// control F of round 1 -- a real but unrelated heading -- is now red too, because it does not carry the row's step id.
    #[test]
    fn a_row_naming_a_release_must_cite_a_heading_carrying_its_step_id() {
        let files = [("releases/0.48.0.md", REC_048)];
        let fabricated = release_row(
            "0.48.0",
            &format!("[the attach]({U}0.48.0.md#the-archive-is-attached-to-the-release)"),
        );
        let found = pl(&fabricated, &files);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found[0].contains("row for step `12b`")
                && found[0].contains(
                    "no heading whose anchor is `#the-archive-is-attached-to-the-release`"
                ),
            "{found:?}"
        );
        assert!(found[1].contains("cites no heading inside `releases/0.48.0.md` that resolves and carries this row's step id"), "{found:?}");
        // the corrected answer
        assert!(pl(&release_row("never", "—"), &files).is_empty());
        // control F: a real heading of the record that is not about this step
        let unrelated = release_row("0.48.0", &format!("[x]({U}0.48.0.md#what-this-release-is)"));
        assert!(
            pl(&unrelated, &files)
                .iter()
                .any(|m| m.contains("carries this row's step id")),
            "{:?}",
            pl(&unrelated, &files)
        );
        // a heading that carries ANOTHER step's id is not this step's
        let rec = "# R\n\n### Step 7b — x\n";
        let other_step = release_row("0.48.0", &format!("[x]({U}0.48.0.md#step-7b--x)"));
        assert!(
            pl(&other_step, &[("releases/0.48.0.md", rec)])
                .iter()
                .any(|m| m.contains("carries this row's step id"))
        );
        // the heading that carries the step id passes -- including one that says nothing: the gate parses a structural key, it does not read meaning
        assert!(
            pl(
                &release_row(
                    "0.48.0",
                    &format!("[x]({U}0.48.0.md#step-12b--sign-the-archive)")
                ),
                &files
            )
            .is_empty()
        );
        let vacuous = "# R\n\n### Step 12b — nothing at all happened\n";
        assert!(
            pl(
                &release_row(
                    "0.48.0",
                    &format!("[x]({U}0.48.0.md#step-12b--nothing-at-all-happened)")
                ),
                &[("releases/0.48.0.md", vacuous)]
            )
            .is_empty(),
            "the stated limit: a step id is structure, not truth"
        );
        // it binds ONLY a row that names a release: a `never` row's reason-citation needs no step id (row 12b of the real table cites 0.47.0's "The four small items")
        let never = checklist(
            "",
            "| 1 | never | — | w |\n| 3a | never | — | w |\n| 7b | never | — | w |\n| 12b | never | [r](https://example.test/org/repo/blob/main/releases/0.48.0.md#what-this-release-is) | w |",
        );
        assert!(
            at_floor(&never, &files).is_empty(),
            "{:?}",
            at_floor(&never, &files)
        );
    }

    /// Criterion 8: a row naming one release whose locator resolves into a *different* release's record is RED, naming both.
    #[test]
    fn a_locator_into_a_different_releases_record_is_red_naming_both() {
        let files = [
            ("releases/0.48.0.md", REC_048),
            ("releases/0.55.0.md", REC_055),
        ];
        let c = release_row(
            "0.55.0",
            &format!("[x]({U}0.48.0.md#step-12b--sign-the-archive)"),
        );
        let found = pl(&c, &files);
        assert!(
            found.iter().any(|m| m.contains(
                "names release `0.55.0` but cites `releases/0.48.0.md`, the record of `0.48.0`"
            )),
            "{found:?}"
        );
        // and it is not rescued by resolving: the own-record rule still fails
        assert!(
            found
                .iter()
                .any(|m| m.contains("cites no heading inside `releases/0.55.0.md`")),
            "{found:?}"
        );
        // the same release, its own record, a heading carrying the step id: green
        let ok = release_row(
            "0.55.0",
            &format!("[x]({U}0.55.0.md#step-12b-was-not-performed)"),
        );
        assert!(pl(&ok, &files).is_empty());
        // a second locator that is not a release record (a file, an erratum) does not stand in for the own-record heading
        let other = release_row("0.55.0", "E-172");
        assert!(
            pl(&other, &files)
                .iter()
                .any(|m| m.contains("cites no heading inside `releases/0.55.0.md`"))
        );
        // no locator, and no record, are both red
        assert!(
            pl(&release_row("0.55.0", "—"), &files)
                .iter()
                .any(|m| m.contains("cites no heading"))
        );
        assert!(
            pl(&release_row("0.60.0", "—"), &files)
                .iter()
                .any(|m| m.contains("has no record at `releases/0.60.0.md`"))
        );
    }

    #[test]
    fn the_anchor_is_github_s_slug() {
        assert_eq!(
            slug("Step 12b was not performed, and the procedure said it already had been"),
            "step-12b-was-not-performed-and-the-procedure-said-it-already-had-been"
        );
        assert_eq!(
            slug("`release-rehearsal` — all gates"),
            "release-rehearsal--all-gates"
        );
        assert_eq!(slug("The four small items"), "the-four-small-items");
        assert_eq!(slug("Unter_strich & Ünï"), "unter_strich--ünï");
    }

    #[test]
    fn a_heading_inside_a_fence_is_not_a_heading_to_cite() {
        let rec = "# R\n\n```\n## Hidden\n```\n";
        let c = release_row(
            "0.55.0",
            "[x](https://example.test/org/repo/blob/main/releases/0.55.0.md#hidden)",
        );
        assert!(
            p(&c, &[("releases/0.55.0.md", rec)])
                .iter()
                .any(|m| m.contains("no heading whose anchor is `#hidden`"))
        );
    }

    #[test]
    fn the_pass_line_states_what_it_does_not_cover() {
        let line = render_pass(&checklist("", ALL_NEVER));
        assert!(line.starts_with("procedure-exercised: PASS (4 steps, each with a row: 4 `never`, 0 naming a release;"), "{line}");
        for must in [
            "NOT covered",
            "a row's answer is TRUE",
            "prose outside the enumerated steps",
            "whether a step is worth having",
            "GitHub-side facts",
        ] {
            assert!(line.contains(must), "{must}: {line}");
        }
    }

    // ---- the real tree -------------------------------------------------------------------------------------------------------------------------

    struct Disk;
    impl World for Disk {
        fn read(&self, p: &str) -> Option<String> {
            std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../..")
                    .join(p),
            )
            .ok()
        }
    }
    fn real(p: &str) -> String {
        Disk.read(p)
            .unwrap_or_else(|| panic!("{p} is not readable"))
    }
    const REAL_REPO: &str = "https://github.com/nabbisen/fjell-os";
    const CHECKLIST: &str = "docs/src/releasing/release-checklist.md";

    /// The derivation run against the **real** page: its six steps (RFC-0.57-002 Amendment 10; it had seventeen, five of them with letters). The ids
    /// that are not integers are the regression case, and [`checklist`] keeps them (`3a`, `7b`, `12b`), so the case does not depend on this page's numbers.
    #[test]
    fn the_real_checklists_steps_are_all_derived() {
        let ids = steps_of_checklist(&real(CHECKLIST)).unwrap();
        assert_eq!(ids, ["1", "2", "3", "4", "5", "6"]);
    }

    /// The real table is satisfied, and criterion 3: the archive attach (step `6`, which was `12b`) reads `never`, with the reason, citing the record
    /// that says so.
    #[test]
    fn the_real_table_is_satisfied_and_the_archive_attach_reads_never_with_its_reason() {
        let c = real(CHECKLIST);
        let found = problems(&c, &real("rfcs/ERRATA.md"), REAL_REPO, &Disk);
        assert!(found.is_empty(), "{found:#?}");
        let row = rows_of_checklist(&c)
            .unwrap()
            .into_iter()
            .find(|r| r.step == "6")
            .expect("a row for the step that holds the attach");
        assert_eq!(row.answer, Answer::Never);
        assert!(is_evidence(&row.note), "{row:?}");
        assert!(row.locator.contains("releases/0.55.0.md#"), "{row:?}");
    }

    /// Criterion 7 against the **real** `releases/0.48.0.md`, not a fixture: the reconstructed row is red, and the reason is the floor -- that cut did not
    /// follow this procedure. Control F of round 1 (a real but unrelated heading) is red too, by the floor **and** by the step-id rule.
    #[test]
    fn the_reconstructed_0_48_0_row_is_red_against_the_real_record() {
        let before = real(CHECKLIST);
        let with = |locator: &str| -> String {
            before
                .lines()
                .map(|l| {
                    if l.starts_with("| 6 |") {
                        format!("| 6 | 0.48.0 | {locator} | the attach was exercised |")
                    } else {
                        l.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let errata = real("rfcs/ERRATA.md");
        for (what, locator, also) in [
            (
                "a fabricated attach heading",
                "[the attach](https://github.com/nabbisen/fjell-os/blob/main/releases/0.48.0.md#the-archive-is-attached-to-the-release)",
                "#the-archive-is-attached-to-the-release",
            ),
            (
                "control F, a real heading of that record",
                "[x](https://github.com/nabbisen/fjell-os/blob/main/releases/0.48.0.md#what-this-release-is)",
                "carries this row's step id",
            ),
        ] {
            let c = with(locator);
            assert_ne!(
                c,
                before.trim_end_matches('\n'),
                "the replacement must have matched the real row"
            );
            let found = problems(&c, &errata, REAL_REPO, &Disk);
            assert!(
                found.iter().any(|m| m.contains("row for step `6`")
                    && m.contains("names release `0.48.0`, below the floor `1.0.0`")
                    && m.contains("did not follow this procedure")),
                "{what}: the floor is the reason: {found:#?}"
            );
            assert!(found.iter().any(|m| m.contains(also)), "{what}: {found:#?}");
        }
    }
}
