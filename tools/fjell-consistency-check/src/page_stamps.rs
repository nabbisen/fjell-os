//! RFC-0.57-002 D1 and D5: **every page of the book has one written verdict, and every page that bears a claim says when it was last read.**
//!
//! The population is the tree's: every `.md` under `docs/src`. The classification is a recorded judgement, one row per page in the
//! verdict list ([`VERDICT_LIST`]); this module names **no page** of the population. What it holds, each failure with its own message:
//!
//! * a page has no row; a row has no page; a page has two rows; a verdict is neither word; a line of the list's table is not a row;
//! * the list cannot be found, or yields no row;
//! * a **claim-bearing** page has no `**Read against the tree at:** <version>` line, has two, or has one that is not a version;
//! * a page that is **not** claim-bearing carries one.
//!
//! **What it does not do, and its PASS line says so:** it reads a date. A stamp can be present on a page that is wrong; no instrument
//! reads whether a page is true (`doc_counts`' scope note gives the reason). What the stamp closes is the *unknown* -- the difference
//! between "nobody can tell when this was last true" and "this was read at that milestone".
//!
//! **Information, not failure (D6):** how many claim-bearing pages were last read before the newest release, and which is the oldest.
//!
//! **Not registered in `--all` until the pages have been read** (RFC-0.57-002 round 3). At the end of round 1 no page has been read, so
//! the check cannot be green honestly, and a stamp written to make it green would be the failure it exists to expose. It is runnable by
//! name (`consistency-check page-stamps`), and its tests run with the crate's.

use std::collections::BTreeMap;

/// The page that holds the verdicts: the one place this module names. The path is the list's, not a page of the population being judged.
pub const VERDICT_LIST: &str = "docs/src/assurance/page-verdicts.md";

/// A stamp line starts, at column 0 and outside a code fence, with this.
pub const STAMP_PREFIX: &str = "**Read against the tree at:**";

const CLAIM_BEARING: &str = "claim-bearing";
const NOT: &str = "not";

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub pages: usize,
    pub claim_bearing: usize,
    pub not_claim_bearing: usize,
    /// Claim-bearing pages whose stamp is older than the newest release's milestone.
    pub read_before_newest: usize,
    /// The oldest stamp: `(page, stamp)`.
    pub oldest: Option<(String, String)>,
}

/// `(major, minor)` of a stamp: `MAJOR.MINOR` or `MAJOR.MINOR.PATCH`, all digits.
pub fn milestone_of(value: &str) -> Option<(u64, u64)> {
    let parts: Vec<&str> = value.split('.').collect();
    if !(parts.len() == 2 || parts.len() == 3) {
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

/// Judge `pages` (`(path under docs/src, text)`) against `list` (the verdict list's text). `newest_release` is the `(major, minor)` of the
/// newest release record, for the information line only.
pub fn evaluate(
    pages: &[(String, String)],
    list: &str,
    newest_release: Option<(u64, u64)>,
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
            if r.1 != CLAIM_BEARING && r.1 != NOT {
                problems.push(format!(
                    "{VERDICT_LIST}: the verdict of `{path}` is `{}`, which is neither `{CLAIM_BEARING}` nor `{NOT}`",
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
    let (mut claim, mut not) = (0, 0);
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
            CLAIM_BEARING => {
                claim += 1;
                match stamps.as_slice() {
                    [] => problems.push(format!(
                        "{path} is claim-bearing and has no `{STAMP_PREFIX} <version>` line"
                    )),
                    [one] => match milestone_of(one) {
                        None => problems.push(format!(
                            "{path}: its `{STAMP_PREFIX}` value `{one}` is not a version (MAJOR.MINOR or MAJOR.MINOR.PATCH)"
                        )),
                        Some(k) => {
                            if newest_release.is_some_and(|n| k < n) {
                                older += 1;
                            }
                            if oldest.as_ref().is_none_or(|o| k < o.0) {
                                oldest = Some((k, path.to_string(), one.clone()));
                            }
                        }
                    },
                    many => problems.push(format!(
                        "{path} carries {} `{STAMP_PREFIX}` lines; it has exactly one",
                        many.len()
                    )),
                }
            }
            NOT => {
                not += 1;
                if !stamps.is_empty() {
                    problems.push(format!(
                        "{path} is not claim-bearing by its verdict but carries a `{STAMP_PREFIX}` line: a stamp says it was read, and this page is not read for claims"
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
            not_claim_bearing: not,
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

    fn pg(p: &str, stamp: Option<&str>) -> (String, String) {
        let t = match stamp {
            Some(s) => format!("# T\n\n**Read against the tree at:** {s}\n\nbody\n"),
            None => "# T\n\nbody\n".to_string(),
        };
        (p.to_string(), t)
    }
    fn list(rows: &[(&str, &str)]) -> String {
        let mut s = String::from("prose\n\n| Page | Verdict | Reason |\n|---|---|---|\n");
        for (p, v) in rows {
            s.push_str(&format!("| `{p}` | {v} | because |\n"));
        }
        s
    }
    fn control() -> (Vec<(String, String)>, String) {
        (
            vec![
                pg("a.md", Some("0.57")),
                pg("b/c.md", Some("0.56.0")),
                pg("d.md", None),
            ],
            list(&[
                ("a.md", "claim-bearing"),
                ("b/c.md", "claim-bearing"),
                ("d.md", "not"),
            ]),
        )
    }
    fn problems(pages: &[(String, String)], l: &str) -> Vec<String> {
        evaluate(pages, l, Some((0, 57))).unwrap_err()
    }

    #[test]
    fn the_control_is_green_and_reports_what_is_older_than_the_newest_release() {
        let (p, l) = control();
        let r = evaluate(&p, &l, Some((0, 57))).unwrap();
        assert_eq!((r.pages, r.claim_bearing, r.not_claim_bearing), (3, 2, 1));
        assert_eq!(r.read_before_newest, 1, "0.56.0 is before 0.57");
        assert_eq!(r.oldest, Some(("b/c.md".to_string(), "0.56.0".to_string())));
        // information, not a failure: with no newest release known it is still green
        assert!(evaluate(&p, &l, None).is_ok());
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
        let l = format!("{l}| `gone.md` | not | because |\n");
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
        let l = format!("{l}| `d.md` | not | again |\n");
        let e = problems(&p, &l);
        assert!(e.iter().any(|m| m.contains("`d.md` has 2 rows")), "{e:?}");
    }

    #[test]
    fn a_verdict_that_is_neither_word_is_red() {
        let (p, l) = control();
        let e = problems(&p, &l.replace("| not |", "| maybe |"));
        assert!(
            e.iter()
                .any(|m| m.contains("`maybe`") && m.contains("neither")),
            "{e:?}"
        );
        let e = problems(&p, &l.replace("| not |", "| Claim-Bearing |"));
        assert!(
            e.iter().any(|m| m.contains("neither")),
            "the words are exact: {e:?}"
        );
    }

    #[test]
    fn a_claim_bearing_page_with_no_stamp_two_stamps_or_a_stamp_that_is_not_a_version_is_red() {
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
            "0.57.0.1",
            "<milestone>",
            "",
        ] {
            let (mut p, l) = control();
            p[0] = pg("a.md", Some(bad));
            let e = problems(&p, &l);
            assert!(
                e.iter()
                    .any(|m| m.contains("a.md:") && m.contains("not a version")),
                "{bad}: {e:?}"
            );
        }
    }

    #[test]
    fn an_excluded_page_that_carries_a_stamp_is_red() {
        let (mut p, l) = control();
        p[2] = pg("d.md", Some("0.57"));
        let e = problems(&p, &l);
        assert!(
            e.iter()
                .any(|m| m.contains("d.md is not claim-bearing") && m.contains("carries")),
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
            "| d.md | not | no backticks |",
            "| `d.md` | not |",
            "| `` | not | empty |",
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
    fn a_stamp_is_a_milestone_or_a_version() {
        assert_eq!(milestone_of("0.57"), Some((0, 57)));
        assert_eq!(milestone_of("0.57.0"), Some((0, 57)));
        assert_eq!(milestone_of("1.2.3"), Some((1, 2)));
        for bad in [
            "", "0", "0.x", "0..1", "v0.57", "0.57.", "0.57.0.1", " 0.57",
        ] {
            assert_eq!(milestone_of(bad), None, "{bad:?}");
        }
    }
}
