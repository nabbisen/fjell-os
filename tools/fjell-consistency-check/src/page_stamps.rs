//! RFC-0.57-002 D1 and D5: **every page of the book has one written verdict, and every page that bears a claim says when it was last read.**
//!
//! The population is the tree's: every `.md` under `docs/src`. The classification is a recorded judgement, one row per page in the
//! verdict list ([`VERDICT_LIST`]); this module names **no page** of the population. What it holds, each failure with its own message:
//!
//! * a page has no row; a row has no page; a page has two rows; a verdict is none of the four words; a line of the list's table is not a row;
//! * the list cannot be found, or yields no row;
//! * a **claim-bearing** page has no `**Read against the tree at:** <milestone>` line, has two, has one that is not `MAJOR.MINOR`
//!   (a patch number is refused), or has one **later than the milestone that follows the newest release** (Amendment 2 A3: a mistyped later
//!   stamp would never be counted as old);
//! * a **normative** page does not say on its own face that it is one (a `**Status:**` line near the top with the word `Normative`), or has a
//!   stamp that is not a good one (Amendment 9);
//! * a page that is a record, or an index or template, carries a stamp;
//! * a page verdicted **`record`** does not say on its own face that it is one: a `**Status:**` line near the top, under the rule
//!   `historical-status-lines` applies to two directories -- **one function** ([`crate::status_line::historical`]) for both (Amendment 2 A2).
//!
//! **Four verdicts** (Amendment 2 A1, Amendment 9): `claim-bearing`, `normative`, `record`, `index or template`. A page is therefore read
//! against the tree, or the tree is read against it, or it tells its reader that it is only a record, or it states nothing.
//!
//! **Why `normative` exists.** Until Amendment 9 a page of requirements had to be called claim-bearing, and a claim-bearing page that differs
//! from the tree is corrected to match it. So a requirement was rewritten to say what the code does (E-199). A normative page carries no
//! stamp unless it also says how far its rules hold today; then the stamp is for that part, and is judged like any other.
//!
//! **What it does not do, and its PASS line says so:** it reads a date. A stamp can be present on a page that is wrong; no instrument
//! reads whether a page is true (`doc_counts`' scope note gives the reason). What the stamp closes is the *unknown* -- the difference
//! between "nobody can tell when this was last true" and "this was read at that milestone".
//!
//! **Information, not failure (D6):** how many claim-bearing pages were last read before the newest release, and which is the oldest.
//!
//! **Registered in `--all` since round 3** (RFC-0.57-002), not before the pages had been read. At the end of round 1 no page had been read, so
//! the check could not have been green honestly, and a stamp written to make it green would have been the failure it exists to expose. It is also runnable by
//! name (`consistency-check page-stamps`), and its tests run with the crate's.

use crate::status_line::{Fault, HISTORICAL_WORDS, NORMATIVE_WORDS, STATUS_WITHIN_LINES};
use std::collections::BTreeMap;

/// The page that holds the verdicts: the one place this module names. The path is the list's, not a page of the population being judged.
pub const VERDICT_LIST: &str = "docs/src/assurance/page-verdicts.md";

/// A stamp line starts, at column 0 and outside a code fence, with this.
pub const STAMP_PREFIX: &str = "**Read against the tree at:**";

pub const CLAIM_BEARING: &str = "claim-bearing";
pub const NORMATIVE: &str = "normative";
pub const RECORD: &str = "record";
pub const INDEX_OR_TEMPLATE: &str = "index or template";

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub pages: usize,
    pub claim_bearing: usize,
    pub normative: usize,
    pub records: usize,
    pub indexes_or_templates: usize,
    /// Stamped pages (claim-bearing, or normative with a stamp) whose stamp is older than the newest release's milestone.
    pub read_before_newest: usize,
    /// The oldest stamp: `(page, stamp)`.
    pub oldest: Option<(String, String)>,
}

/// `(major, minor)` of a stamp, which is **exactly `MAJOR.MINOR`**, all digits (a patch number is not a milestone).
pub fn milestone_of(value: &str) -> Option<(u64, u64)> {
    let parts: Vec<&str> = value.split('.').collect();
    if parts.len() != 2 {
        return None;
    }
    let mut nums = Vec::new();
    for p in &parts {
        if p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        nums.push(p.parse::<u64>().ok()?);
    }
    Some((nums[0], nums[1]))
}

/// The values of every stamp line in `text` (column 0, outside fences).
pub fn stamps_in(text: &str) -> Vec<String> {
    let mut fence: Option<&str> = None;
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        match fence {
            Some(f) => {
                if t.starts_with(f) {
                    fence = None;
                }
            }
            None => {
                if t.starts_with("```") {
                    fence = Some("```");
                } else if t.starts_with("~~~") {
                    fence = Some("~~~");
                } else if let Some(rest) = line.strip_prefix(STAMP_PREFIX) {
                    out.push(rest.trim().to_string());
                }
            }
        }
    }
    out
}

/// One row of the verdict list: `(path, verdict word as written, reason)`.
type Row = (String, String, String);

/// The rows of the list's table, or what is wrong with it. A line that starts with `|` and is neither the header, the separator nor a row of
/// three cells whose first is a backticked path is **an error, not a skip**: a row the parser did not understand is a page with no verdict.
fn parse_rows(list: &str) -> (Vec<Row>, Vec<String>) {
    let (mut rows, mut problems) = (Vec::new(), Vec::new());
    let mut fence = false;
    for (i, line) in list.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence || !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line
            .trim_matches('|')
            .splitn(3, '|')
            .map(str::trim)
            .collect();
        if cells.len() == 3 && cells[0] == "Page" && cells[1] == "Verdict" {
            continue;
        }
        if cells
            .iter()
            .all(|c| c.chars().all(|ch| ch == '-' || ch == ':') && !c.is_empty())
        {
            continue;
        }
        let path = (cells.len() == 3)
            .then(|| cells[0].strip_prefix('`').and_then(|c| c.strip_suffix('`')))
            .flatten()
            .filter(|p| !p.is_empty() && !p.contains('`'));
        match path {
            Some(p) => rows.push((p.to_string(), cells[1].to_string(), cells[2].to_string())),
            None => problems.push(format!(
                "{VERDICT_LIST}:{}: `{}` is not a row (a page path in backticks, a verdict, a reason): a row that is not read is a page with no verdict",
                i + 1,
                line.chars().take(80).collect::<String>()
            )),
        }
    }
    (rows, problems)
}

/// The pages (paths under `docs/src`) whose verdict in the list is `normative`: RFC-0.57-011 reads the statements of exactly these.
pub fn normative_pages(list: &str) -> Vec<String> {
    parse_rows(list)
        .0
        .into_iter()
        .filter(|(_, verdict, _)| verdict.trim() == NORMATIVE)
        .map(|(path, _, _)| path)
        .collect()
}

/// What the stamps of one page say, or what is wrong with them. `Ok(None)` is a page with no stamp, which is right for a normative page that
/// states no status and wrong for a claim-bearing one: the caller decides.
fn judge_stamp(
    path: &str,
    stamps: &[String],
    newest_release: (u64, u64),
) -> Result<Option<(u64, u64)>, String> {
    let due = (newest_release.0, newest_release.1 + 1);
    match stamps {
        [] => Ok(None),
        [one] => match milestone_of(one) {
            None => Err(format!(
                "{path}: its `{STAMP_PREFIX}` value `{one}` is not a milestone: exactly MAJOR.MINOR, no patch number"
            )),
            Some(k) if k > due => Err(format!(
                "{path}: its `{STAMP_PREFIX}` value `{one}` is later than {}.{}, the milestone after the newest release ({}.{}): a stamp cannot name a milestone that is not due",
                due.0, due.1, newest_release.0, newest_release.1
            )),
            Some(k) => Ok(Some(k)),
        },
        many => Err(format!(
            "{path} carries {} `{STAMP_PREFIX}` lines; it has exactly one",
            many.len()
        )),
    }
}

/// Judge `pages` (`(path under docs/src, text)`) against `list` (the verdict list's text). `newest_release` is the `(major, minor)` of the
/// newest release record: it bounds a stamp from above (the milestone after it) and counts the pages read before it.
pub fn evaluate(
    pages: &[(String, String)],
    list: &str,
    newest_release: (u64, u64),
) -> Result<Report, Vec<String>> {
    let (rows, mut problems) = parse_rows(list);
    if rows.is_empty() {
        problems.push(format!(
            "{VERDICT_LIST} yields no row: the verdict list cannot be read, so every page is without a verdict"
        ));
        return Err(problems);
    }
    let mut by_path: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    for r in &rows {
        by_path.entry(r.0.as_str()).or_default().push(r);
    }
    let on_disk: BTreeMap<&str, &str> = pages
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    for (path, rs) in &by_path {
        if !on_disk.contains_key(path) {
            problems.push(format!(
                "{VERDICT_LIST}: the row for `{path}` names a page that does not exist under docs/src"
            ));
        }
        if rs.len() > 1 {
            problems.push(format!(
                "{VERDICT_LIST}: `{path}` has {} rows; a page has exactly one verdict",
                rs.len()
            ));
        }
        for r in rs {
            if ![CLAIM_BEARING, NORMATIVE, RECORD, INDEX_OR_TEMPLATE].contains(&r.1.as_str()) {
                problems.push(format!(
                    "{VERDICT_LIST}: the verdict of `{path}` is `{}`, which is none of `{CLAIM_BEARING}`, `{NORMATIVE}`, `{RECORD}`, `{INDEX_OR_TEMPLATE}`",
                    r.1
                ));
            }
            if r.2.is_empty() {
                problems.push(format!(
                    "{VERDICT_LIST}: the row for `{path}` gives no reason"
                ));
            }
        }
    }
    let (mut claim, mut normative, mut records, mut indexes) = (0, 0, 0, 0);
    let mut oldest: Option<((u64, u64), String, String)> = None;
    let mut older = 0;
    for (path, text) in &on_disk {
        let Some(rs) = by_path.get(path) else {
            problems.push(format!(
                "{path} has no row in {VERDICT_LIST}: every page has a verdict, so it is not silently passed over"
            ));
            continue;
        };
        let stamps = stamps_in(text);
        match rs[0].1.as_str() {
            kind @ (CLAIM_BEARING | NORMATIVE) => {
                if kind == CLAIM_BEARING {
                    claim += 1;
                } else {
                    normative += 1;
                    match crate::status_line::normative(text) {
                        Ok(()) => {}
                        Err(Fault::NoStatusLine) => problems.push(format!(
                            "{path} is normative and has no `**Status:**` line in its first {STATUS_WITHIN_LINES} lines saying so: a reader who finds it differs from the tree must not correct the page"
                        )),
                        Err(Fault::SaysNoneOfTheWords(l)) => problems.push(format!(
                            "{path} is normative and its status line says none of {NORMATIVE_WORDS:?}: {l}"
                        )),
                    }
                }
                match judge_stamp(path, &stamps, newest_release) {
                    Err(p) => problems.push(p),
                    Ok(None) if kind == CLAIM_BEARING => problems.push(format!(
                        "{path} is claim-bearing and has no `{STAMP_PREFIX} <version>` line"
                    )),
                    Ok(None) => {}
                    Ok(Some(k)) => {
                        if k < newest_release {
                            older += 1;
                        }
                        if oldest.as_ref().is_none_or(|o| k < o.0) {
                            oldest = Some((k, path.to_string(), stamps[0].clone()));
                        }
                    }
                }
            }
            RECORD | INDEX_OR_TEMPLATE => {
                if rs[0].1 == RECORD {
                    records += 1;
                    match crate::status_line::historical(text) {
                        Ok(()) => {}
                        Err(Fault::NoStatusLine) => problems.push(format!(
                            "{path} is a record and has no `**Status:**` line in its first {STATUS_WITHIN_LINES} lines saying so: a record says on its own page that it is one"
                        )),
                        Err(Fault::SaysNoneOfTheWords(l)) => problems.push(format!(
                            "{path} is a record and its status line says none of {HISTORICAL_WORDS:?}: {l}"
                        )),
                    }
                } else {
                    indexes += 1;
                }
                if !stamps.is_empty() {
                    problems.push(format!(
                        "{path} is not read for claims by its verdict but carries a `{STAMP_PREFIX}` line: a stamp says it was read"
                    ));
                }
            }
            _ => {}
        }
    }
    if problems.is_empty() {
        Ok(Report {
            pages: on_disk.len(),
            claim_bearing: claim,
            normative,
            records,
            indexes_or_templates: indexes,
            read_before_newest: older,
            oldest: oldest.map(|(_, p, s)| (p, s)),
        })
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The newest release in these tests is 0.56, so the milestone being made now is 0.57.
    const NEWEST: (u64, u64) = (0, 56);

    fn pg(p: &str, stamp: Option<&str>) -> (String, String) {
        let t = match stamp {
            Some(s) => format!("# T\n\n**Read against the tree at:** {s}\n\nbody\n"),
            None => "# T\n\nbody\n".to_string(),
        };
        (p.to_string(), t)
    }
    fn record(p: &str) -> (String, String) {
        (p.to_string(), "# T\n\n**Status:** Historical — a record of x, 2026-01; the current statement is y.\n\nbody\n".to_string())
    }
    fn normative(p: &str, stamp: Option<&str>) -> (String, String) {
        let s = stamp.map_or(String::new(), |s| {
            format!("**Read against the tree at:** {s}\n\n")
        });
        (
            p.to_string(),
            format!("# T\n\n**Status:** Normative — changed only by a decision.\n\n{s}body\n"),
        )
    }
    fn list(rows: &[(&str, &str)]) -> String {
        let mut s = String::from("prose\n\n| Page | Verdict | Reason |\n|---|---|---|\n");
        for (p, v) in rows {
            s.push_str(&format!("| `{p}` | {v} | because |\n"));
        }
        s
    }
    /// a stamped claim-bearing page, an older one, a record that says so, an index, and a normative page with no stamp
    fn control() -> (Vec<(String, String)>, String) {
        (
            vec![
                pg("a.md", Some("0.57")),
                pg("b/c.md", Some("0.55")),
                record("r.md"),
                pg("d.md", None),
                normative("n.md", None),
            ],
            list(&[
                ("a.md", "claim-bearing"),
                ("b/c.md", "claim-bearing"),
                ("r.md", "record"),
                ("d.md", "index or template"),
                ("n.md", "normative"),
            ]),
        )
    }
    fn problems(pages: &[(String, String)], l: &str) -> Vec<String> {
        evaluate(pages, l, NEWEST).unwrap_err()
    }

    #[test]
    fn the_control_is_green_and_reports_what_is_older_than_the_newest_release() {
        let (p, l) = control();
        let r = evaluate(&p, &l, NEWEST).unwrap();
        assert_eq!(
            (
                r.pages,
                r.claim_bearing,
                r.normative,
                r.records,
                r.indexes_or_templates
            ),
            (5, 2, 1, 1, 1)
        );
        assert_eq!(r.read_before_newest, 1, "0.55 is before 0.56; 0.57 is not");
        assert_eq!(r.oldest, Some(("b/c.md".to_string(), "0.55".to_string())));
    }

    #[test]
    fn a_page_with_no_row_is_red_naming_it() {
        let (mut p, l) = control();
        p.push(pg("new.md", None));
        let e = problems(&p, &l);
        assert!(e.iter().any(|m| m.contains("new.md has no row")), "{e:?}");
    }

    #[test]
    fn a_row_with_no_page_is_red_naming_it() {
        let (p, l) = control();
        let l = format!("{l}| `gone.md` | record | because |\n");
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("`gone.md`") && m.contains("does not exist")),
            "{e:?}"
        );
    }

    #[test]
    fn a_page_with_two_rows_is_red() {
        let (p, l) = control();
        let l = format!("{l}| `d.md` | index or template | again |\n");
        let e = problems(&p, &l);
        assert!(e.iter().any(|m| m.contains("`d.md` has 2 rows")), "{e:?}");
    }

    #[test]
    fn a_verdict_that_is_none_of_the_four_words_is_red() {
        let (p, l) = control();
        for bad in [
            "maybe",
            "not",
            "Claim-Bearing",
            "index",
            "records",
            "Normative",
        ] {
            let e = problems(
                &p,
                &l.replace("| index or template |", &format!("| {bad} |")),
            );
            assert!(
                e.iter()
                    .any(|m| m.contains(&format!("`{bad}`")) && m.contains("none of")),
                "{bad}: {e:?}"
            );
        }
    }

    #[test]
    fn a_claim_bearing_page_with_no_stamp_two_stamps_or_a_stamp_that_is_not_a_milestone_is_red() {
        let (mut p, l) = control();
        p[0] = pg("a.md", None);
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("a.md is claim-bearing and has no")),
            "{e:?}"
        );
        let (mut p, l) = control();
        p[0].1.push_str("\n**Read against the tree at:** 0.55\n");
        let e = problems(&p, &l);
        assert!(e.iter().any(|m| m.contains("a.md carries 2")), "{e:?}");
        for bad in [
            "yesterday",
            "0",
            "0.x",
            "v0.57",
            "<milestone>",
            "",
            "0.57.",
            "0.57.0",
            "0.56.1",
        ] {
            let (mut p, l) = control();
            p[0] = pg("a.md", Some(bad));
            let e = problems(&p, &l);
            assert!(
                e.iter()
                    .any(|m| m.contains("a.md:") && m.contains("not a milestone")),
                "{bad}: {e:?}"
            );
        }
    }

    /// Amendment 2 A3: the milestone being made now is allowed (the control); one more is not, with its own message.
    #[test]
    fn a_stamp_later_than_the_milestone_after_the_newest_release_is_red_and_the_milestone_being_made_now_is_not()
     {
        for ok in ["0.57", "0.56", "0.1"] {
            let (mut p, l) = control();
            p[0] = pg("a.md", Some(ok));
            assert!(evaluate(&p, &l, NEWEST).is_ok(), "{ok}");
        }
        for late in ["0.58", "0.99", "1.0", "1.57"] {
            let (mut p, l) = control();
            p[0] = pg("a.md", Some(late));
            let e = problems(&p, &l);
            assert!(
                e.iter().any(|m| m.contains("a.md:")
                    && m.contains("later than 0.57")
                    && m.contains("not due")),
                "{late}: {e:?}"
            );
        }
    }

    #[test]
    fn a_record_without_its_status_line_is_red_naming_the_page() {
        let (mut p, l) = control();
        p[2] = ("r.md".to_string(), "# T\n\nbody\n".to_string());
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("r.md is a record and has no `**Status:**` line")),
            "{e:?}"
        );
        // a status line that does not say it is historical is not enough
        p[2] = (
            "r.md".to_string(),
            "# T\n\n**Status:** Accepted\n".to_string(),
        );
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("r.md is a record and its status line says none of")),
            "{e:?}"
        );
        // and the same line on an index is not asked for
        let (mut p, l) = control();
        p[3] = ("d.md".to_string(), "# T\n\nbody\n".to_string());
        assert!(evaluate(&p, &l, NEWEST).is_ok());
    }

    /// Amendment 9: a normative page must say so itself, or the next reader corrects it to match the code (E-199).
    #[test]
    fn a_normative_page_that_does_not_say_so_is_red_naming_it() {
        let (mut p, l) = control();
        p[4] = ("n.md".to_string(), "# T\n\nbody\n".to_string());
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("n.md is normative and has no `**Status:**` line")),
            "{e:?}"
        );
        p[4] = (
            "n.md".to_string(),
            "# T\n\n**Status:** Historical — a record\n".to_string(),
        );
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("n.md is normative and its status line says none of")),
            "{e:?}"
        );
        // and a page that says it is normative is not thereby a record
        let (mut p, l) = control();
        p[2] = normative("r.md", None);
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("r.md is a record and its status line says none of")),
            "{e:?}"
        );
    }

    /// A normative page's stamp is for the part that says how far a rule holds today. It is not asked for, and one that is there is judged.
    #[test]
    fn a_normative_page_may_carry_a_stamp_and_the_stamp_is_judged() {
        let (mut p, l) = control();
        p[4] = normative("n.md", Some("0.54"));
        let r = evaluate(&p, &l, NEWEST).unwrap();
        assert_eq!(
            r.read_before_newest, 2,
            "its stamp counts like any other: 0.54 and 0.55"
        );
        assert_eq!(r.oldest, Some(("n.md".to_string(), "0.54".to_string())));
        for (bad, says) in [("0.57.0", "not a milestone"), ("0.58", "not due")] {
            p[4] = normative("n.md", Some(bad));
            let e = problems(&p, &l);
            assert!(
                e.iter().any(|m| m.contains("n.md:") && m.contains(says)),
                "{bad}: {e:?}"
            );
        }
        p[4] = normative("n.md", Some("0.57"));
        p[4].1.push_str("\n**Read against the tree at:** 0.55\n");
        let e = problems(&p, &l);
        assert!(e.iter().any(|m| m.contains("n.md carries 2")), "{e:?}");
    }

    #[test]
    fn a_record_or_an_index_that_carries_a_stamp_is_red() {
        let (mut p, l) = control();
        p[3] = pg("d.md", Some("0.57"));
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("d.md is not read for claims") && m.contains("carries")),
            "{e:?}"
        );
        let (mut p, l) = control();
        p[2].1.push_str("\n**Read against the tree at:** 0.57\n");
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("r.md is not read for claims") && m.contains("carries")),
            "{e:?}"
        );
    }

    #[test]
    fn a_list_that_cannot_be_read_or_yields_nothing_is_red_not_a_pass() {
        let (p, _) = control();
        let e = problems(&p, "");
        assert!(e.iter().any(|m| m.contains("yields no row")), "{e:?}");
        let e = problems(&p, "just prose, no table\n");
        assert!(e.iter().any(|m| m.contains("yields no row")), "{e:?}");
    }

    #[test]
    fn a_line_of_the_table_that_is_not_a_row_is_an_error_and_not_a_skip() {
        let (p, l) = control();
        for bad in [
            "| d.md | record | no backticks |",
            "| `d.md` | record |",
            "| `` | record | empty |",
        ] {
            let e = problems(&p, &format!("{l}{bad}\n"));
            assert!(e.iter().any(|m| m.contains("is not a row")), "{bad}: {e:?}");
        }
    }

    #[test]
    fn a_stamp_in_a_fence_or_an_indented_block_or_mid_line_is_not_a_stamp() {
        let t = "```\n**Read against the tree at:** 0.1\n```\n\n    **Read against the tree at:** 0.2\n\nsee `**Read against the tree at:** 0.3` here\n\n**Read against the tree at:** 0.57\n";
        assert_eq!(stamps_in(t), vec!["0.57".to_string()]);
    }

    #[test]
    fn a_stamp_is_exactly_major_dot_minor() {
        assert_eq!(milestone_of("0.57"), Some((0, 57)));
        assert_eq!(milestone_of("1.2"), Some((1, 2)));
        for bad in [
            "", "0", "0.x", "0..1", "v0.57", "0.57.", "0.57.0", "1.2.3", "0.57.0.1", " 0.57",
        ] {
            assert_eq!(milestone_of(bad), None, "{bad:?}");
        }
    }
}
