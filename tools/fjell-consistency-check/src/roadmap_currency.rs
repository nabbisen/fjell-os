//! RFC-0.57-001 (with Amendment 1): the `roadmap-currency` subcheck's judgement. `ROADMAP.md` says where the project is going; **this holds two things about
//! it, and only two: that its table of releases is the changelog's, and the age of the line the owner answers.**
//!
//! 1. **The table of releases** (`## What has been released`). One row per release record, newest first. The releases are the **names of the files** in
//!    `releases/` -- [`crate::release_records::record_version`], the derivation `errata-tracking` uses for its shipped set (a file name cannot be left out). Each
//!    row's date and subject are the **changelog heading's**, read by [`crate::changelog::date_and_subject`] from `CHANGELOG.md` or the history page the
//!    section was retired to, and the version links `releases/<version>.md`. A typed table is a second copy of what the heading says (D1 forbids that), so a
//!    row that differs from its heading is red, and the message prints the correct row (A4).
//! 2. **The affirmation line** (`**Forward plan affirmed by the owner:** <version>, <YYYY-MM-DD>`). Present once, readable, **not older than the newest
//!    release record, and not newer than the workspace version** (A3: the owner answers before the cut, so the line may name the release being made before its
//!    record exists, and never one beyond it).
//!
//! **No version and no count is written here.** Everything is derived from the tree's own files; the fixtures in the tests hold their own text and are never
//! read from the live files (E-169). It **fails closed**: a table, a line, a record or a heading it cannot find or read is a disagreement, not a skip.
//!
//! # What it does not judge, so a green is not over-read
//!
//! * **Whether the plan is good, right, or followed.** It holds the plan's *age*. The plan's prose is not read: a word changed in it leaves this green.
//! * **Whether a row's subject is true.** It holds the subject equal to the heading's; the heading is the changelog's own.
//! * **Who wrote the affirmation.** The line says the owner; the check cannot know who typed it. Only the owner's answer moves it (`v0-release-cycle.md`).
//! * That the links resolve to a record that says what the row says: it holds the *target* to the version's own record, not the record to the row.

use crate::changelog::{blocks, date_and_subject};
use crate::release_records::{record_version, version_key, workspace_version};

/// The subcheck's name.
pub const NAME: &str = "roadmap-currency";
/// The heading of the section the table is in.
pub const TABLE_HEADING: &str = "## What has been released";
/// The table's header cells.
pub const TABLE_HEADER: [&str; 3] = ["Version", "Date", "What it was about"];
/// What the affirmation line begins with.
pub const AFFIRMATION_LABEL: &str = "**Forward plan affirmed by the owner:**";

/// What the check reads, as text (the file-reading half is the gate's).
pub struct Inputs<'a> {
    /// `ROADMAP.md`.
    pub roadmap: &'a str,
    /// The file names directly under `releases/`.
    pub record_names: &'a [String],
    /// `CHANGELOG.md`.
    pub changelog: &'a str,
    /// `(path, text)` of each history changelog page.
    pub history_pages: &'a [(String, String)],
    /// The root `Cargo.toml`.
    pub cargo_toml: &'a str,
}

/// One row of the table: a release, its date and its subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub version: String,
    pub date: String,
    pub subject: String,
}

impl Row {
    /// The row as the table holds it: the version links its record; the date and the subject are the heading's, unchanged.
    pub fn render(&self) -> String {
        format!(
            "| [{v}](releases/{v}.md) | {} | {} |",
            self.date,
            self.subject.replace('|', "\\|"),
            v = self.version
        )
    }
}

/// What a pass found, for the PASS line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub rows: usize,
    pub newest: String,
    pub affirmed: String,
    pub affirmed_on: String,
    pub workspace: String,
}

/// `YYYY-MM-DD`, in shape (the changelog's own reading of a date).
fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// The rows the table must hold, **newest first**: one per release record, each from its changelog heading. Every record that cannot be given a row is a
/// problem of its own.
pub fn expected_rows(i: &Inputs<'_>) -> Result<Vec<Row>, Vec<String>> {
    let mut problems = Vec::new();
    let mut versions: Vec<&str> = Vec::new();
    for name in i.record_names.iter().filter(|n| n.ends_with(".md")) {
        match record_version(name) {
            Some((v, _)) => versions.push(v),
            None => problems.push(format!(
                "releases/{name}: not named `<major>.<minor>.<patch>.md`, so it names no release"
            )),
        }
    }
    if versions.is_empty() {
        problems.push(
            "releases/ yielded no release record: there is nothing to hold the table against"
                .to_string(),
        );
    }
    let mut headings: Vec<(String, String)> = Vec::new(); // (version, heading)
    for b in blocks(i.changelog) {
        if let Some(v) = b.version {
            headings.push((v, b.heading));
        }
    }
    for (_, text) in i.history_pages {
        for b in blocks(text) {
            if let Some(v) = b.version {
                headings.push((v, b.heading));
            }
        }
    }
    let mut rows = Vec::new();
    for v in versions {
        let found: Vec<&String> = headings
            .iter()
            .filter(|(hv, _)| hv == v)
            .map(|(_, h)| h)
            .collect();
        match found.as_slice() {
            [] => problems.push(format!(
                "releases/{v}.md is a record, and no heading `## [{v}] — <date> — <subject>` is in CHANGELOG.md or a history page: the row cannot be made"
            )),
            [h] => match date_and_subject(h) {
                Some((date, subject)) => rows.push(Row {
                    version: v.to_string(),
                    date: date.to_string(),
                    subject: subject.to_string(),
                }),
                None => problems.push(format!(
                    "the heading of {v} has no date or no subject, so the row cannot be made: {h}"
                )),
            },
            many => problems.push(format!(
                "`## [{v}] — ` is a heading {} times; the row cannot say which is its own",
                many.len()
            )),
        }
    }
    if problems.is_empty() {
        rows.sort_by_key(|r| std::cmp::Reverse(version_key(&r.version)));
        Ok(rows)
    } else {
        Err(problems)
    }
}

/// The cells of a table line: the text between the pipes, trimmed, with `\|` read as a pipe in a cell.
fn cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cur.push('|');
                chars.next();
            }
            '|' => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|c| c.trim().to_string()).collect()
}

/// The table's rows as `(line number, cells)`: the table under [`TABLE_HEADING`], after its header and separator, up to the first line that is not a table line.
fn table_rows(roadmap: &str) -> Result<Vec<(usize, Vec<String>)>, String> {
    let lines: Vec<&str> = roadmap.lines().collect();
    let heads: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.trim_end() == TABLE_HEADING)
        .map(|(n, _)| n)
        .collect();
    let start = match heads.as_slice() {
        [] => {
            return Err(format!(
                "ROADMAP.md has no `{TABLE_HEADING}` section: the table of releases cannot be found"
            ));
        }
        [n] => *n,
        _ => {
            return Err(format!(
                "ROADMAP.md has `{TABLE_HEADING}` more than once: which is the table?"
            ));
        }
    };
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.starts_with("## "))
        .map_or(lines.len(), |p| start + 1 + p);
    let section = &lines[start + 1..end];
    let header_at = section
        .iter()
        .position(|l| l.trim_start().starts_with('|') && cells(l) == TABLE_HEADER)
        .ok_or_else(|| {
            format!(
                "the `{TABLE_HEADING}` section has no table headed `| {} |`: the table of releases cannot be found",
                TABLE_HEADER.join(" | ")
            )
        })?;
    let sep = section
        .get(header_at + 1)
        .ok_or("the table has a header and nothing after it")?;
    let sep_cells = cells(sep);
    let is_sep = sep.trim_start().starts_with('|')
        && sep_cells.len() == TABLE_HEADER.len()
        && sep_cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'));
    if !is_sep {
        return Err(
            "the table's header is not followed by a separator row (`|---|---|---|`)".to_string(),
        );
    }
    let mut out = Vec::new();
    for (k, l) in section[header_at + 2..].iter().enumerate() {
        if !l.trim_start().starts_with('|') {
            break;
        }
        out.push((start + 1 + header_at + 2 + k + 1, cells(l)));
    }
    Ok(out)
}

/// Hold the table to the rows it must have. Each disagreement is its own message, with the correct row.
fn judge_table(roadmap: &str, expected: &[Row]) -> Vec<String> {
    let rows = match table_rows(roadmap) {
        Ok(r) => r,
        Err(e) => return vec![e],
    };
    let mut problems = Vec::new();
    let mut seen: Vec<String> = Vec::new(); // versions of rows that could be read, in table order
    for (line, c) in &rows {
        if c.len() != TABLE_HEADER.len() {
            problems.push(format!(
                "ROADMAP.md:{line}: a row of the table of releases has {} cells and the table has {}",
                c.len(),
                TABLE_HEADER.len()
            ));
            continue;
        }
        // `[<version>](<target>)`
        let link = c[0]
            .strip_prefix('[')
            .and_then(|r| r.split_once("]("))
            .and_then(|(label, rest)| rest.strip_suffix(')').map(|t| (label, t)));
        let Some((label, target)) = link else {
            problems.push(format!(
                "ROADMAP.md:{line}: the first cell `{}` is not a link `[<version>](releases/<version>.md)`",
                c[0]
            ));
            continue;
        };
        if seen.iter().any(|v| v == label) {
            problems.push(format!(
                "ROADMAP.md:{line}: the row for {label} is there twice"
            ));
            continue;
        }
        seen.push(label.to_string());
        let Some(want) = expected.iter().find(|r| r.version == label) else {
            problems.push(format!(
                "ROADMAP.md:{line}: a row for {label}, which has no record in releases/ (a release that has not been recorded is not in the table)"
            ));
            continue;
        };
        let correct = want.render();
        let own = format!("releases/{label}.md");
        if target != own {
            problems.push(format!(
                "ROADMAP.md:{line}: the row for {label} links `{target}`, not its own record `{own}`. The row is: {correct}"
            ));
        }
        if c[1] != want.date {
            problems.push(format!(
                "ROADMAP.md:{line}: the row for {label} says the date is {}, and its changelog heading says {}. The row is: {correct}",
                c[1], want.date
            ));
        }
        if c[2] != want.subject {
            problems.push(format!(
                "ROADMAP.md:{line}: the row for {label} says the subject is `{}`, and its changelog heading says `{}`. The row is: {correct}",
                c[2], want.subject
            ));
        }
    }
    for want in expected {
        if !seen.contains(&want.version) {
            problems.push(format!(
                "ROADMAP.md: the table has no row for {}, which has a record. The row is: {}",
                want.version,
                want.render()
            ));
        }
    }
    // Newest first: the rows that could be read, in the order the table has them, against the order they sort to.
    let mut sorted = seen.clone();
    sorted.sort_by_key(|v| std::cmp::Reverse(version_key(v)));
    if sorted != seen {
        problems.push(format!(
            "ROADMAP.md: the rows are not newest first: the table has {}; the order is {}",
            seen.join(", "),
            sorted.join(", ")
        ));
    }
    problems
}

/// The affirmation line: `(version, date)`, or what is wrong with it.
fn read_affirmation(roadmap: &str) -> Result<(String, String), String> {
    let lines: Vec<&str> = roadmap
        .lines()
        .filter(|l| l.trim_start().starts_with(AFFIRMATION_LABEL))
        .collect();
    let line = match lines.as_slice() {
        [] => {
            return Err(format!(
                "ROADMAP.md has no line `{AFFIRMATION_LABEL} <version>, <YYYY-MM-DD>`: the plan has no affirmation to read"
            ));
        }
        [l] => l.trim_start(),
        many => {
            return Err(format!(
                "ROADMAP.md has the affirmation line {} times; the plan is affirmed once, and a second line says something the first does not",
                many.len()
            ));
        }
    };
    let rest = line
        .strip_prefix(AFFIRMATION_LABEL)
        .unwrap_or_default()
        .trim();
    let unreadable = || {
        format!(
            "the affirmation line cannot be read: `{line}` (it is `{AFFIRMATION_LABEL} <MAJOR.MINOR.PATCH>, <YYYY-MM-DD>`)"
        )
    };
    let (version, date) = rest.split_once(", ").ok_or_else(unreadable)?;
    if version_key(version).is_none() || !is_date(date.trim()) {
        return Err(unreadable());
    }
    Ok((version.to_string(), date.trim().to_string()))
}

/// The judgement: `Ok` with what it found, or every disagreement.
pub fn evaluate(i: &Inputs<'_>) -> Result<Report, Vec<String>> {
    let mut problems = Vec::new();
    let rows = match expected_rows(i) {
        Ok(r) => {
            problems.extend(judge_table(i.roadmap, &r));
            r
        }
        Err(p) => {
            problems.extend(p);
            Vec::new()
        }
    };
    let workspace = match workspace_version(i.cargo_toml) {
        Some(v) if version_key(&v).is_some() => Some(v),
        _ => {
            problems.push(
                "the workspace version cannot be read from Cargo.toml's [workspace.package]"
                    .to_string(),
            );
            None
        }
    };
    let affirmed = match read_affirmation(i.roadmap) {
        Ok(a) => Some(a),
        Err(e) => {
            problems.push(e);
            None
        }
    };
    if let (Some((v, _)), Some(newest)) = (&affirmed, rows.first()) {
        if version_key(v) < version_key(&newest.version) {
            problems.push(format!(
                "the plan was last affirmed at {v}, and the newest release record is {}: the plan is older than the latest release. The owner is asked at the request to start a cut",
                newest.version
            ));
        }
    }
    if let (Some((v, _)), Some(w)) = (&affirmed, &workspace) {
        if version_key(v) > version_key(w) {
            problems.push(format!(
                "the plan is affirmed at {v}, which is newer than the workspace version {w}: the line can name the release being made, and never one beyond it"
            ));
        }
    }
    match (problems.is_empty(), rows.first(), affirmed, workspace) {
        (true, Some(newest), Some((av, ad)), Some(w)) => Ok(Report {
            rows: rows.len(),
            newest: newest.version.clone(),
            affirmed: av,
            affirmed_on: ad,
            workspace: w,
        }),
        _ => Err(problems),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Fixtures hold their own text and are never read from the live files (E-169).

    const CARGO: &str = "[workspace.package]\nversion = \"3.2.0\"\n";
    const CHANGELOG: &str = "# Changelog\n\n## [3.2.0] — 2031-03-03 — Third, with a — dash in it\n\n### Added\n- x\n\n## [3.1.0] — 2031-02-02 — Second\n\n### Added\n- y\n";
    const PAGE: &str = "# Older\n\n## [3.0.0] — 2031-01-01 — First\n\n### Added\n- z\n";

    fn roadmap(rows: &[&str], aff: &str) -> String {
        format!(
            "# Where it is going\n\n{aff}\n\n## What we are building\n\nProse that the check does not read.\n\n## How this plan is kept\n\nAt each release the owner is asked.\n\n{TABLE_HEADING}\n\nOne sentence.\n\n| Version | Date | What it was about |\n|---|---|---|\n{}\n\nLinks to history.\n",
            rows.join("\n")
        )
    }
    const R320: &str = "| [3.2.0](releases/3.2.0.md) | 2031-03-03 | Third, with a — dash in it |";
    const R310: &str = "| [3.1.0](releases/3.1.0.md) | 2031-02-02 | Second |";
    const R300: &str = "| [3.0.0](releases/3.0.0.md) | 2031-01-01 | First |";
    const AFF: &str = "**Forward plan affirmed by the owner:** 3.2.0, 2031-03-04";

    fn names() -> Vec<String> {
        [
            "3.0.0.md",
            "3.1.0.md",
            "3.2.0.md",
            "reviews",
            "trust-report.txt",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }
    fn run(road: &str) -> Result<Report, Vec<String>> {
        run_with(road, &names(), CARGO)
    }
    fn run_with(road: &str, names: &[String], cargo: &str) -> Result<Report, Vec<String>> {
        let pages = vec![(
            "docs/src/history/changelog-3.0x.md".to_string(),
            PAGE.to_string(),
        )];
        evaluate(&Inputs {
            roadmap: road,
            record_names: names,
            changelog: CHANGELOG,
            history_pages: &pages,
            cargo_toml: cargo,
        })
    }
    fn good() -> String {
        roadmap(&[R320, R310, R300], AFF)
    }
    fn red(road: &str, needle: &str) {
        let e = run(road).expect_err("must be red");
        assert!(
            e.iter().any(|m| m.contains(needle)),
            "no message contains {needle:?}: {e:#?}"
        );
    }

    #[test]
    fn the_control_is_green_and_says_what_it_found() {
        let r = run(&good()).unwrap();
        assert_eq!(
            (
                r.rows,
                r.newest.as_str(),
                r.affirmed.as_str(),
                r.workspace.as_str()
            ),
            (3, "3.2.0", "3.2.0", "3.2.0")
        );
    }

    #[test]
    fn a_row_removed_is_red_and_the_missing_row_is_printed() {
        red(
            &roadmap(&[R320, R300], AFF),
            "the table has no row for 3.1.0",
        );
        red(&roadmap(&[R320, R300], AFF), R310);
    }

    #[test]
    fn a_changed_date_is_red_with_its_own_message_and_the_correct_row() {
        let bad = "| [3.1.0](releases/3.1.0.md) | 2031-02-03 | Second |";
        let road = roadmap(&[R320, bad, R300], AFF);
        red(
            &road,
            "says the date is 2031-02-03, and its changelog heading says 2031-02-02",
        );
        red(&road, R310);
    }

    #[test]
    fn one_word_of_a_subject_changed_is_red() {
        let bad = "| [3.1.0](releases/3.1.0.md) | 2031-02-02 | Secondary |";
        red(
            &roadmap(&[R320, bad, R300], AFF),
            "says the subject is `Secondary`, and its changelog heading says `Second`",
        );
    }

    #[test]
    fn a_link_to_another_versions_record_is_red() {
        let bad = "| [3.1.0](releases/3.0.0.md) | 2031-02-02 | Second |";
        red(
            &roadmap(&[R320, bad, R300], AFF),
            "links `releases/3.0.0.md`, not its own record `releases/3.1.0.md`",
        );
    }

    #[test]
    fn two_rows_swapped_is_red() {
        red(
            &roadmap(&[R310, R320, R300], AFF),
            "the rows are not newest first",
        );
    }

    #[test]
    fn a_row_for_a_version_with_no_record_is_red() {
        let extra = "| [3.3.0](releases/3.3.0.md) | 2031-04-04 | Fourth |";
        red(
            &roadmap(&[extra, R320, R310, R300], AFF),
            "a row for 3.3.0, which has no record in releases/",
        );
    }

    #[test]
    fn a_row_twice_is_red() {
        red(
            &roadmap(&[R320, R310, R310, R300], AFF),
            "the row for 3.1.0 is there twice",
        );
    }

    #[test]
    fn a_table_that_cannot_be_found_is_red_not_a_skip() {
        // the section removed
        let no_section = good().replace(TABLE_HEADING, "## Something else");
        red(&no_section, "has no `## What has been released` section");
        // the section there and the table gone
        let no_table = format!("# R\n\n{AFF}\n\n{TABLE_HEADING}\n\nOnly a sentence.\n");
        red(
            &no_table,
            "has no table headed `| Version | Date | What it was about |`",
        );
        // a table whose header is not ours
        let other = good().replace(
            "| Version | Date | What it was about |",
            "| Release | When |",
        );
        red(&other, "cannot be found");
        // a row that cannot be read
        let broken = roadmap(&[R320, "| 3.1.0 | 2031-02-02 | Second |", R300], AFF);
        red(
            &broken,
            "is not a link `[<version>](releases/<version>.md)`",
        );
        let short = roadmap(
            &[R320, "| [3.1.0](releases/3.1.0.md) | 2031-02-02 |", R300],
            AFF,
        );
        red(&short, "has 2 cells and the table has 3");
    }

    #[test]
    fn the_affirmation_missing_doubled_or_unreadable_is_red() {
        red(
            &roadmap(&[R320, R310, R300], "No line here."),
            "has no line `**Forward plan affirmed by the owner:**",
        );
        red(
            &roadmap(&[R320, R310, R300], &format!("{AFF}\n{AFF}")),
            "the affirmation line 2 times",
        );
        for bad in [
            "**Forward plan affirmed by the owner:** 3.2.0",
            "**Forward plan affirmed by the owner:** soon, 2031-03-04",
            "**Forward plan affirmed by the owner:** 3.2.0, March",
            "**Forward plan affirmed by the owner:** v3.2.0, 2031-03-04",
        ] {
            red(
                &roadmap(&[R320, R310, R300], bad),
                "the affirmation line cannot be read",
            );
        }
    }

    #[test]
    fn an_affirmation_older_than_the_newest_record_is_red_and_the_newest_is_green() {
        red(
            &roadmap(
                &[R320, R310, R300],
                "**Forward plan affirmed by the owner:** 3.1.0, 2031-02-03",
            ),
            "the plan was last affirmed at 3.1.0, and the newest release record is 3.2.0",
        );
        assert!(run(&good()).is_ok());
    }

    #[test]
    fn an_affirmation_newer_than_the_workspace_version_is_red() {
        red(
            &roadmap(
                &[R320, R310, R300],
                "**Forward plan affirmed by the owner:** 3.3.0, 2031-03-05",
            ),
            "newer than the workspace version 3.2.0",
        );
    }

    /// The control that the check judges presence and age, not content: a word changed anywhere in the plan's prose leaves it green.
    #[test]
    fn a_word_changed_in_the_plans_prose_stays_green() {
        let changed = good().replace(
            "Prose that the check does not read.",
            "Different prose, and a different plan entirely.",
        );
        assert_ne!(changed, good());
        assert!(run(&changed).is_ok());
        // ...in the sentence under the table, too
        assert!(run(&good().replace("Links to history.", "Other words.")).is_ok());
    }

    /// The control for A3: the owner answers before the cut, so the line may name the version being made before its record exists.
    #[test]
    fn the_affirmation_naming_the_workspace_version_before_its_record_exists_stays_green() {
        // 3.2.0 is the workspace version and has no record yet: its row is not there, its heading is not there.
        let cargo = "[workspace.package]\nversion = \"3.2.0\"\n";
        let old_names: Vec<String> = ["3.0.0.md", "3.1.0.md"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let pages = vec![(
            "docs/src/history/changelog-3.0x.md".to_string(),
            PAGE.to_string(),
        )];
        let changelog = "# Changelog\n\n## [3.1.0] — 2031-02-02 — Second\n\n### Added\n- y\n";
        let road = roadmap(&[R310, R300], AFF);
        let r = evaluate(&Inputs {
            roadmap: &road,
            record_names: &old_names,
            changelog,
            history_pages: &pages,
            cargo_toml: cargo,
        })
        .unwrap();
        assert_eq!(
            (r.newest.as_str(), r.affirmed.as_str(), r.workspace.as_str()),
            ("3.1.0", "3.2.0", "3.2.0")
        );
    }

    #[test]
    fn what_it_cannot_derive_is_red_not_a_skip() {
        // a record with no heading anywhere
        let mut n = names();
        n.push("3.4.0.md".to_string());
        let e = run_with(&good(), &n, CARGO).unwrap_err();
        assert!(
            e.iter()
                .any(|m| m.contains("releases/3.4.0.md is a record, and no heading")),
            "{e:?}"
        );
        // no records at all
        let e = run_with(&good(), &["reviews".to_string()], CARGO).unwrap_err();
        assert!(
            e.iter().any(|m| m.contains("yielded no release record")),
            "{e:?}"
        );
        // a badly named record
        let mut n = names();
        n.push("notes.md".to_string());
        let e = run_with(&good(), &n, CARGO).unwrap_err();
        assert!(
            e.iter().any(|m| m.contains("releases/notes.md: not named")),
            "{e:?}"
        );
        // no workspace version
        let e = run_with(&good(), &names(), "[workspace.package]\n").unwrap_err();
        assert!(
            e.iter()
                .any(|m| m.contains("workspace version cannot be read")),
            "{e:?}"
        );
    }

    #[test]
    fn a_heading_without_a_date_or_a_subject_is_not_a_row() {
        assert_eq!(
            date_and_subject("## [3.0.0] — 2031-01-01 — First"),
            Some(("2031-01-01", "First"))
        );
        assert_eq!(date_and_subject("## [3.0.0] — Architect review"), None);
        assert_eq!(date_and_subject("## [3.0.0] — 2031-01-01"), None);
        assert_eq!(date_and_subject("## [3.0.0] — 2031-01-01 — "), None);
        assert_eq!(date_and_subject("## [3.0.0] — 2031-1-1 — x"), None);
        assert_eq!(
            date_and_subject("## [3.0.0] — 2031-01-01 — a — b"),
            Some(("2031-01-01", "a — b"))
        );
    }

    #[test]
    fn a_pipe_in_a_subject_is_escaped_in_the_row_and_read_back() {
        let row = Row {
            version: "3.0.0".into(),
            date: "2031-01-01".into(),
            subject: "a | b".into(),
        };
        let line = row.render();
        assert_eq!(
            line,
            "| [3.0.0](releases/3.0.0.md) | 2031-01-01 | a \\| b |"
        );
        assert_eq!(cells(&line)[2], "a | b");
    }

    #[test]
    fn this_source_names_no_version_and_holds_no_count() {
        // The module's own text, without this test module, names no `0.NN` release: the population is derived, never typed (E-125's shape).
        let src = include_str!("roadmap_currency.rs");
        let code = &src[..src.find("#[cfg(test)]").unwrap()];
        let bytes = code.as_bytes();
        for (i, w) in bytes.windows(4).enumerate() {
            if w[0] == b'0' && w[1] == b'.' && w[2].is_ascii_digit() && w[3].is_ascii_digit() {
                let before = if i == 0 { b' ' } else { bytes[i - 1] };
                assert!(
                    before.is_ascii_alphanumeric() || before == b'.' || before == b'-',
                    "a version string in the check's source: {}",
                    &code[i.saturating_sub(20)..(i + 20).min(code.len())]
                );
            }
        }
    }
}
