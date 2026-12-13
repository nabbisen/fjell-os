//! 0.51 small item B: **a release record carries one evidenced row per exit criterion.**
//!
//! The cycle's *Required artifacts* says a record contains *"the exit-criteria table above, with real command output for each row"*.
//! Six consecutive records (`0.43.0`-`0.48.0`) followed it, with twelve rows. `0.49.0` and `0.50.0` carry **none**: prose naming three
//! criteria, under *"All twelve are met. The ones worth naming:"* -- the project's word for twelve and the evidence for three, and in
//! `0.50.0`'s case one of the nine unshown (criterion 3, `cargo fmt --all --check`) was not met. A twelve-row table demanding output for
//! row 3 could not have left it silently unrun. Nothing in the tree could say the table had gone, because `release-records` checked
//! structure and (since 0.50) criterion 9's two run ids, and not this.
//!
//! **What it judges, and where each figure comes from -- none is typed here:**
//!
//! * **The criteria** are the rows of the exit-criteria table in `docs/src/releasing/v0-release-cycle.md` (the contiguous `| N | ... |`
//!   rows after its `| # | Criterion |` header). When that table gains a thirteenth criterion, every record at or above the floor is
//!   red until it has thirteen rows -- shown by a test, because a count typed into a checker is the E-125 shape.
//! * **A record carries the table** when its `## Exit criteria` section has a row for every one of those numbers, each with a
//!   non-empty evidence cell (the third cell). *"With real command output"* is the rule's own wording; **whether a cell is real output is
//!   not checkable by a machine and this does not claim it** -- it fails an empty cell, a lone dash, and `TBD`.
//! * **The floor is derived**: the lowest-version record that carries the whole table (`0.43.0` today; `0.40.0`-`0.42.0` carry eleven
//!   because criterion 12 did not exist, and the records before them predate the table or carry fewer). Below it a record is not asked.
//!   At or above it a record without the table is red, unless it is a **named exemption with a reason** -- and an exemption that is stale
//!   (the record now carries the table, or is below the floor, or does not exist) is red too. The `criterion9` shape.
//!
//! **Not covered, and said in the PASS line:** that an evidence cell is true, that a row's command was run, or that the *Criterion* column
//! says what the cycle document says.

use crate::release_records::version_key;
use std::collections::BTreeSet;

/// One exemption: a record at or above the floor that does not carry the table, with the reason.
pub struct Exemption<'a> {
    pub version: &'a str,
    pub reason: &'a str,
}

/// The criterion numbers the cycle document lists: the contiguous `| N | ... |` rows after its `| # | Criterion |` header, inside
/// `## Exit criteria`. `None` when the table cannot be found (a renamed header is a failure, not a pass over nothing).
pub fn criteria_of_cycle(cycle: &str) -> Option<BTreeSet<u32>> {
    let mut in_section = false;
    let mut in_table = false;
    let mut out = BTreeSet::new();
    for line in cycle.lines() {
        if line.starts_with("## ") {
            if in_section {
                break;
            }
            in_section = line.starts_with("## Exit criteria");
            continue;
        }
        if !in_section {
            continue;
        }
        let t = line.trim_start();
        if !in_table {
            if t.starts_with('|')
                && cells(t).first().map(String::as_str) == Some("#")
                && cells(t).get(1).map(String::as_str) == Some("Criterion")
            {
                in_table = true;
            }
            continue;
        }
        if !t.starts_with('|') {
            break; // the table ended
        }
        if let Some(n) = cells(t).first().and_then(|c| c.parse::<u32>().ok()) {
            out.insert(n);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// One row of the cycle document's table: `(number, criterion name, runner cell)`. The runner cell is the **last** cell, so a `|` inside an
/// earlier cell's code span cannot shift it. `None` when the table cannot be found.
pub fn criteria_table(cycle: &str) -> Option<Vec<(u32, String, String)>> {
    let mut in_section = false;
    let mut in_table = false;
    let mut out = Vec::new();
    for line in cycle.lines() {
        if line.starts_with("## ") {
            if in_section {
                break;
            }
            in_section = line.starts_with("## Exit criteria");
            continue;
        }
        if !in_section {
            continue;
        }
        let t = line.trim_start();
        if !in_table {
            let c = cells(t);
            if t.starts_with('|')
                && c.first().map(String::as_str) == Some("#")
                && c.get(1).map(String::as_str) == Some("Criterion")
            {
                in_table = true;
            }
            continue;
        }
        if !t.starts_with('|') {
            break;
        }
        let c = cells(t);
        if let (Some(n), Some(name), Some(runner)) = (
            c.first().and_then(|x| x.parse::<u32>().ok()),
            c.get(1),
            c.last(),
        ) {
            out.push((n, name.clone(), runner.clone()));
        }
    }
    (!out.is_empty()).then_some(out)
}

pub(crate) fn cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

/// The evidenced rows of a record's `## Exit criteria` section: `criterion number -> evidence cell present and not a placeholder`.
/// `None` when the record has no such section.
pub fn rows_of_record(record: &str) -> Option<Vec<(u32, bool)>> {
    let mut in_section = false;
    let mut found = false;
    let mut out = Vec::new();
    for line in record.lines() {
        if line.starts_with("## ") {
            if in_section {
                break;
            }
            in_section = line.starts_with("## Exit criteria");
            found |= in_section;
            continue;
        }
        if !in_section || !line.trim_start().starts_with('|') {
            continue;
        }
        let c = cells(line);
        let Some(n) = c.first().and_then(|x| x.parse::<u32>().ok()) else {
            continue;
        };
        // the evidence is the third cell (`| # | Criterion | Evidence |`); a fourth (`Runner`) may follow
        let evidence = c.get(2).map(String::as_str).unwrap_or("");
        out.push((n, is_evidence(evidence)));
    }
    found.then_some(out)
}

/// A non-empty cell that is not a placeholder. Whether it is *real* is not a machine's question.
pub(crate) fn is_evidence(cell: &str) -> bool {
    let t = cell.trim().trim_matches('*').trim();
    !(t.is_empty()
        || matches!(
            t,
            "-" | "--" | "—" | "–" | "n/a" | "N/A" | "TBD" | "tbd" | "TODO"
        ))
}

/// Which of `criteria` the record's table lacks (no row, or a row with no evidence), in order.
pub fn missing(record: &str, criteria: &BTreeSet<u32>) -> Vec<u32> {
    let rows = rows_of_record(record).unwrap_or_default();
    criteria
        .iter()
        .copied()
        .filter(|n| !rows.iter().any(|(m, ok)| m == n && *ok))
        .collect()
}

#[derive(Debug)]
pub struct Report {
    pub criteria: usize,
    pub records: usize,
    pub floor: String,
    pub below_floor: usize,
    pub carrying: usize,
    pub exempt: Vec<(String, String)>,
}

/// Judge every record. `records` is `(version, text)`; `cycle` is `v0-release-cycle.md`.
pub fn evaluate(
    records: &[(String, String)],
    cycle: &str,
    exemptions: &[Exemption<'_>],
) -> Result<Report, Vec<String>> {
    let Some(criteria) = criteria_of_cycle(cycle) else {
        return Err(vec!["docs/src/releasing/v0-release-cycle.md: the exit-criteria table (`| # | Criterion |` under `## Exit criteria`) was not found, so there is nothing to hold a record to: a renamed table is a failure, not a pass over nothing".into()]);
    };
    let mut keyed: Vec<(&str, (u64, u64, u64), &str)> = records
        .iter()
        .filter_map(|(v, t)| version_key(v).map(|k| (v.as_str(), k, t.as_str())))
        .collect();
    keyed.sort_by_key(|(_, k, _)| *k);
    let Some(floor) = keyed
        .iter()
        .find(|(_, _, t)| missing(t, &criteria).is_empty())
        .map(|(v, k, _)| (*v, *k))
    else {
        return Err(vec![format!(
            "the cycle document lists {} exit criteria and no release record carries all {} rows with evidence, so no floor can be derived. If the cycle document just gained a criterion, this is expected until the record of the release that introduces it carries the whole table (the floor then moves up to that record, and an exemption below it goes stale and is deleted); otherwise the records changed shape or this check's reading of them no longer matches",
            criteria.len(),
            criteria.len()
        )]);
    };
    let mut problems = Vec::new();
    let (mut below, mut carrying) = (0usize, 0usize);
    let mut exempt_used = Vec::new();
    for (v, k, t) in &keyed {
        if *k < floor.1 {
            below += 1;
            continue;
        }
        let miss = missing(t, &criteria);
        let ex = exemptions.iter().find(|e| e.version == *v);
        if miss.is_empty() {
            carrying += 1;
            if let Some(e) = ex {
                problems.push(format!(
                    "stale exemption for {v}: its exit-criteria table carries all {} rows with evidence now, so the exemption (\"{}\") is retired",
                    criteria.len(),
                    e.reason
                ));
            }
            continue;
        }
        match ex {
            Some(e) => exempt_used.push((v.to_string(), e.reason.to_string())),
            None => problems.push(format!(
                "release record {v}: its `## Exit criteria` section {} -- missing or without evidence: criteri{} {}. The cycle's Required artifacts says a record carries the exit-criteria table \"with real command output for each row\"; prose naming some of them gives a reader the project's word for all and the evidence for a few",
                if rows_of_record(t).is_none() { "does not exist" } else { "does not carry the whole table" },
                if miss.len() == 1 { "on" } else { "a" },
                miss.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")
            )),
        }
    }
    for e in exemptions {
        match keyed.iter().find(|(v, _, _)| *v == e.version) {
            None => problems.push(format!("stale exemption for {}: there is no such release record", e.version)),
            Some((_, k, _)) if *k < floor.1 => problems.push(format!(
                "stale exemption for {}: it is below the derived floor {}, which is not asked for the table",
                e.version, floor.0
            )),
            Some(_) => {}
        }
        if e.reason.trim().is_empty() {
            problems.push(format!("exemption for {} has no reason: an exemption without one is a record, not an exception", e.version));
        }
    }
    if problems.is_empty() {
        Ok(Report {
            criteria: criteria.len(),
            records: keyed.len(),
            floor: floor.0.to_string(),
            below_floor: below,
            carrying,
            exempt: exempt_used,
        })
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cycle(n: u32) -> String {
        let mut s = String::from(
            "# c\n\n## Exit criteria — all required\n\nprose\n\n| # | Criterion | Evidence | Runner |\n|---|---|---|---|\n",
        );
        for i in 1..=n {
            s.push_str(&format!("| {i} | crit {i} | `cmd {i}` | by hand |\n"));
        }
        s.push_str("\nafter the table\n\n## After the tag\n\n| 1 | not | this | one |\n");
        s
    }
    fn record(rows: &[u32]) -> String {
        let mut s = String::from(
            "# r\n\n## Exit criteria\n\n| # | Criterion | Evidence |\n|---|---|---|\n",
        );
        for i in rows {
            s.push_str(&format!("| {i} | crit | exit **0**, output pasted |\n"));
        }
        s.push_str("\n## Next\n\n| 99 | not | this |\n");
        s
    }
    fn prose() -> String {
        "# r\n\n## Exit criteria\n\nAll twelve are met. The ones worth naming:\n\n* **Criterion 9** — see below.\n\n## Next\n".into()
    }
    fn full(n: u32) -> Vec<u32> {
        (1..=n).collect()
    }
    fn rec(v: &str, t: String) -> (String, String) {
        (v.to_string(), t)
    }

    #[test]
    fn the_criteria_are_the_cycle_documents_table_and_nothing_after_it() {
        let c = criteria_of_cycle(&cycle(12)).unwrap();
        assert_eq!(c.len(), 12);
        assert!(c.contains(&1) && c.contains(&12));
        assert!(criteria_of_cycle("## Exit criteria\n\nno table\n").is_none());
        assert!(
            criteria_of_cycle(&cycle(12).replace("| # | Criterion |", "| No | Name |")).is_none(),
            "a renamed header is not found"
        );
    }

    #[test]
    fn a_record_with_every_row_and_evidence_carries_the_table() {
        let c = criteria_of_cycle(&cycle(12)).unwrap();
        assert!(missing(&record(&full(12)), &c).is_empty());
        assert_eq!(
            missing(&record(&[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12]), &c),
            [3],
            "row 3 -- the one E-139 left unrun -- is named"
        );
        assert_eq!(
            missing(&prose(), &c).len(),
            12,
            "prose naming three is not the table"
        );
        assert!(
            !rows_of_record(&record(&[1]))
                .unwrap()
                .iter()
                .any(|(n, _)| *n == 99),
            "rows after the next heading are not its table"
        );
    }

    #[test]
    fn a_row_with_no_evidence_is_not_a_row() {
        let c = criteria_of_cycle(&cycle(3)).unwrap();
        for blank in ["", "—", "**TBD**", "n/a", "-"] {
            let r = format!(
                "## Exit criteria\n\n| 1 | a | ok |\n| 2 | b | {blank} |\n| 3 | c | ok |\n"
            );
            assert_eq!(missing(&r, &c), [2], "{blank:?}");
        }
    }

    fn set() -> Vec<(String, String)> {
        vec![
            rec("0.42.0", record(&full(11))),
            rec("0.43.0", record(&full(12))),
            rec("0.48.0", record(&full(12))),
            rec("0.49.0", prose()),
        ]
    }

    #[test]
    fn the_floor_is_the_first_record_with_the_whole_table_and_those_below_it_are_not_asked() {
        let ex = [Exemption {
            version: "0.49.0",
            reason: "x",
        }];
        let r = evaluate(&set(), &cycle(12), &ex).unwrap();
        assert_eq!(
            (r.floor.as_str(), r.below_floor, r.carrying, r.criteria),
            ("0.43.0", 1, 2, 12)
        );
    }

    #[test]
    fn a_record_above_the_floor_without_the_table_is_red_and_says_what_is_missing() {
        let err = evaluate(&set(), &cycle(12), &[]).unwrap_err();
        assert_eq!(err.len(), 1);
        assert!(
            err[0].contains("release record 0.49.0")
                && err[0].contains("does not carry the whole table")
                && err[0].contains("1, 2, 3"),
            "{err:?}"
        );
        let mut s = set();
        s.push(rec("0.50.0", record(&[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12])));
        let err = evaluate(
            &s,
            &cycle(12),
            &[Exemption {
                version: "0.49.0",
                reason: "x",
            }],
        )
        .unwrap_err();
        assert!(
            err.iter()
                .any(|e| e.contains("0.50.0") && e.contains("criterion 3")
                    || e.contains("0.50.0") && e.contains(": 3")),
            "{err:?}"
        );
    }

    /// The count is the cycle document's, not typed. A thirteenth criterion: until a record carries it there is no floor and the gate is red
    /// *by name*; once one does, the floor moves up to it, the twelve-row records below are not asked for a row that did not exist, and an
    /// exemption that is now below the floor is stale and must be deleted -- a visible edit, not a silent pass.
    #[test]
    fn a_thirteenth_criterion_has_no_floor_until_a_record_carries_it_and_then_the_floor_moves_up() {
        let ex = [Exemption {
            version: "0.49.0",
            reason: "x",
        }];
        assert!(evaluate(&set(), &cycle(12), &ex).is_ok());
        let err = evaluate(&set(), &cycle(13), &ex).unwrap_err();
        assert!(
            err[0].contains("13 exit criteria")
                && err[0].contains("no release record carries all 13"),
            "{err:?}"
        );
        let mut s = set();
        s.push(rec("0.51.0", record(&full(13))));
        let err = evaluate(&s, &cycle(13), &ex).unwrap_err();
        assert!(
            err.iter().any(|e| e.contains("stale exemption for 0.49.0")
                && e.contains("below the derived floor 0.51.0")),
            "{err:?}"
        );
        let r = evaluate(&s, &cycle(13), &[]).unwrap();
        assert_eq!(
            (r.floor.as_str(), r.below_floor, r.carrying),
            ("0.51.0", 4, 1)
        );
    }

    #[test]
    fn exemptions_are_named_with_a_reason_and_go_stale() {
        let ex = [Exemption {
            version: "0.49.0",
            reason: "the gap itself",
        }];
        let r = evaluate(&set(), &cycle(12), &ex).unwrap();
        assert_eq!(
            r.exempt,
            [("0.49.0".to_string(), "the gap itself".to_string())]
        );
        // the record gains its table: the exemption is retired
        let mut s = set();
        s[3] = rec("0.49.0", record(&full(12)));
        assert!(
            evaluate(&s, &cycle(12), &ex)
                .unwrap_err()
                .iter()
                .any(|e| e.contains("stale exemption for 0.49.0"))
        );
        // nothing / below the floor / no reason
        let err = evaluate(
            &set(),
            &cycle(12),
            &[
                Exemption {
                    version: "9.9.9",
                    reason: "x",
                },
                Exemption {
                    version: "0.42.0",
                    reason: "x",
                },
                Exemption {
                    version: "0.49.0",
                    reason: " ",
                },
            ],
        )
        .unwrap_err();
        assert!(err.iter().any(|e| e.contains("no such release record")));
        assert!(err.iter().any(|e| e.contains("below the derived floor")));
        assert!(err.iter().any(|e| e.contains("has no reason")));
    }

    #[test]
    fn if_no_record_carries_the_table_there_is_no_floor_and_that_is_an_error() {
        assert!(evaluate(&[rec("0.49.0", prose())], &cycle(12), &[]).is_err());
        assert!(evaluate(&set(), "no table here", &[]).is_err());
    }

    // ── the real records ────────────────────────────────────────────────────────
    fn real(rel: &str) -> String {
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(rel),
        )
        .unwrap()
    }
    fn real_records() -> Vec<(String, String)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../releases");
        let mut v = Vec::new();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if let Some(ver) = n.strip_suffix(".md")
                && crate::release_records::is_bare_tag(ver)
            {
                v.push((ver.to_string(), std::fs::read_to_string(e.path()).unwrap()));
            }
        }
        v
    }

    /// **The red run the item's evidence rests on:** against the real records and the real cycle document, with no exemption, the floor
    /// is `0.43.0` and the records red are exactly `0.49.0` and `0.50.0` (any later record that also lacks the table would be too).
    #[test]
    fn the_real_records_are_red_on_0_49_0_and_0_50_0_and_the_floor_is_0_43_0() {
        let cycle = real("docs/src/releasing/v0-release-cycle.md");
        let recs = real_records();
        let err = evaluate(&recs, &cycle, &[]).unwrap_err();
        let reds: Vec<&str> = ["0.49.0", "0.50.0"]
            .into_iter()
            .filter(|v| {
                err.iter()
                    .any(|e| e.contains(&format!("release record {v}:")))
            })
            .collect();
        assert_eq!(reds, ["0.49.0", "0.50.0"], "{err:?}");
        // and no record BELOW 0.49.0 is red (a later record without the table would be red too, rightly, and this test does not own that)
        assert!(
            !err.iter()
                .any(|e| e.contains("release record 0.4") && !e.contains("release record 0.49.0")),
            "{err:?}"
        );
        let ex = [
            Exemption {
                version: "0.49.0",
                reason: "x",
            },
            Exemption {
                version: "0.50.0",
                reason: "x",
            },
        ];
        let r = evaluate(&recs, &cycle, &ex).unwrap();
        // **Not a literal for `carrying`.** `6` stood here (0.43.0–0.48.0) until the 0.51.0 cut, where
        // it went red at `7`: **every record from now on carries the table**, so a count of them grows
        // by one every milestone. That is the figure-a-person-maintains class E-125 records, and it is
        // the second of these in this pair of checks — `criterion9`'s `naming_both` was the first, red
        // at the same cut. Assert the **partition**, which holds for any number of records: at or above
        // the floor, a record either carries the table or is exempt by name.
        assert_eq!((r.floor.as_str(), r.criteria), ("0.43.0", 12));
        assert_eq!(
            r.carrying + ex.len(),
            r.records - r.below_floor,
            "at or above the floor, a record either carries the table or is exempt: \
             carrying={} exempt={} records={} below={}",
            r.carrying,
            ex.len(),
            r.records,
            r.below_floor
        );
    }
}
