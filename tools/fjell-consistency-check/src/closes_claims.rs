//! 0.52 small item A (E-142's remedy): **a release record may not claim to close what the register still describes as live.**
//!
//! `releases/0.50.0.md:130` headed a section *"(closes E-134)"* while `rfcs/ERRATA.md` said **ACCEPTED**, and `v1-limitations.md` row 29
//! was false in every clause for four days (E-142). Nothing compared the two. This does, **in the direction that failed**: every
//! `closes E-nnn` in a release record must resolve to an entry the register's `## Summary` table says is **CLOSED**.
//!
//! # What counts as a claim, and what does not
//!
//! The wording across the records is not uniform (`Closes **E-016**, **E-023**`, `(closes E-134)`, `closes (E-034, E-059, E-060`), so the
//! reading is **structural, not a phrase list**: the word `closes` (any case, a whole word), then every `E-nnn` identifier in the same
//! clause -- up to a sentence end (`. `), a semicolon, or a dash. Two things are deliberately **not** claims:
//!
//! * **A possessive reference** -- `E-037's consolidation survivor`, `E-065's first survivor`. The record is saying it closed *part* of
//!   an erratum, and the register may still (correctly) describe the rest as live. Counting it would make a true record fail; it is
//!   **counted and reported** as skipped, not silently dropped, so a reader sees how many partial claims exist.
//! * Anything not in the same clause as the word `closes` (`resolves`, `addresses`, `references`): those words do not assert closure.
//!
//! # What it does not do
//!
//! It judges the **register against the record**, not the record's truth: a record that never says `closes` while the work closed an
//! erratum is not seen (that is the other direction, and nothing here claims to catch it); and an erratum the record names that the
//! register calls CLOSED is taken at the register's word. It reports **how many references it read**, because a check that read none
//! would also pass.

use crate::errata::{is_closed, parse_summary_rows};

/// One `closes E-nnn` reference found in a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// 1-based line of the record.
    pub line: usize,
    /// `E-nnn` as written (digits only after the dash).
    pub id: String,
    /// `E-nnn's ...`: a partial claim, not judged.
    pub partial: bool,
}

/// What a clean evaluation read.
#[derive(Debug, PartialEq, Eq)]
pub struct ClosesReport {
    pub records: usize,
    /// Records that contain at least one non-partial claim.
    pub records_with_claims: usize,
    /// Non-partial `closes E-nnn` references judged, each against the register.
    pub references: usize,
    /// Possessive (partial) references, read and not judged.
    pub partial: usize,
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The end (byte offset into `s`) of the clause that starts at `s`'s beginning: the first `. `, `; `, ` — ` or ` -- `, else the end.
fn clause_end(s: &str) -> usize {
    ["; ", ". ", " — ", " -- "]
        .iter()
        .filter_map(|m| s.find(m))
        .min()
        .unwrap_or(s.len())
}

/// Every `closes E-nnn` reference in `record`, in order.
pub fn references(record: &str) -> Vec<Reference> {
    let mut out = Vec::new();
    for (idx, line) in record.lines().enumerate() {
        let lower = line.to_lowercase();
        let mut from = 0;
        while let Some(rel) = lower[from..].find("closes") {
            let start = from + rel;
            let end = start + "closes".len();
            from = end;
            let before_ok = line[..start]
                .chars()
                .next_back()
                .is_none_or(|c| !is_word_char(c));
            let after_ok = line[end..].chars().next().is_none_or(|c| !is_word_char(c));
            if !before_ok || !after_ok {
                continue; // `discloses`, `closest`
            }
            let rest = &line[end..];
            let clause = &rest[..clause_end(rest)];
            let bytes = clause.as_bytes();
            let mut i = 0;
            while i + 2 < bytes.len() {
                if bytes[i] == b'E'
                    && bytes[i + 1] == b'-'
                    && (i == 0 || !is_word_char(clause[..i].chars().next_back().unwrap_or(' ')))
                {
                    let digits: String = clause[i + 2..]
                        .chars()
                        .take_while(|c| c.is_ascii_digit())
                        .collect();
                    if digits.len() >= 3 {
                        let after = &clause[i + 2 + digits.len()..];
                        let after = after.trim_start_matches('*');
                        let partial = after.starts_with("'s") || after.starts_with("\u{2019}s");
                        out.push(Reference {
                            line: idx + 1,
                            id: format!("E-{digits}"),
                            partial,
                        });
                        i += 2 + digits.len();
                        continue;
                    }
                }
                i += 1;
            }
        }
    }
    out
}

/// Judge every record's claims against the register's `## Summary` table in `errata`.
pub fn evaluate(records: &[(String, String)], errata: &str) -> Result<ClosesReport, Vec<String>> {
    let rows = parse_summary_rows(errata);
    if rows.is_empty() {
        return Err(vec![
            "the register has no readable `## Summary` rows to judge a `closes` claim against: a check that finds nothing to compare has compared nothing".into(),
        ]);
    }
    let mut problems = Vec::new();
    let (mut judged, mut partial, mut with_claims) = (0, 0, 0);
    for (version, text) in records {
        let mut had = false;
        for r in references(text) {
            if r.partial {
                partial += 1;
                continue;
            }
            had = true;
            judged += 1;
            match rows.iter().find(|row| row.id == r.id) {
                None => problems.push(format!(
                    "releases/{version}.md line {}: closes {}, which the register's Summary table has no entry for",
                    r.line, r.id
                )),
                Some(row) if !is_closed(&row.status) => problems.push(format!(
                    "releases/{version}.md line {}: closes {}, but the register says `{}` -- a record may not claim to close what the register still describes as live (E-142)",
                    r.line,
                    r.id,
                    row.status.trim()
                )),
                Some(_) => {}
            }
        }
        if had {
            with_claims += 1;
        }
    }
    if problems.is_empty() {
        Ok(ClosesReport {
            records: records.len(),
            records_with_claims: with_claims,
            references: judged,
            partial,
        })
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTER: &str = "# Errata\n\n## Summary\n\n| Erratum | Tracking RFC | Status |\n|---|---|---|\n\
        | E-9001 a | RFC-1 | ACCEPTED (v1.0 limitation) |\n| E-9002 b | RFC-2 | CLOSED |\n| E-9003 c | RFC-3 | CLOSED (fixed) |\n\
        | E-9004 d | RFC-4 | OPEN |\n";

    fn rec(v: &str, t: &str) -> Vec<(String, String)> {
        vec![(v.to_string(), t.to_string())]
    }

    fn ids(t: &str) -> Vec<(String, bool)> {
        references(t)
            .into_iter()
            .map(|r| (r.id, r.partial))
            .collect()
    }

    #[test]
    fn the_wording_variants_across_the_real_records_are_all_read() {
        assert_eq!(
            ids("Closes **E-016**, **E-023**"),
            [("E-016".into(), false), ("E-023".into(), false)]
        );
        assert_eq!(
            ids("### Something (closes E-9001)"),
            [("E-9001".into(), false)]
        );
        assert_eq!(
            ids("closes (E-034, E-059, E-060"),
            [
                ("E-034".into(), false),
                ("E-059".into(), false),
                ("E-060".into(), false)
            ]
        );
        assert_eq!(
            ids("Closes **E-035** and **E-038**"),
            [("E-035".into(), false), ("E-038".into(), false)]
        );
    }

    #[test]
    fn a_possessive_reference_is_a_partial_claim_counted_and_not_judged() {
        let r = ids("Closes **E-041** and **E-037**'s consolidation survivor");
        assert_eq!(r, [("E-041".into(), false), ("E-037".into(), true)]);
        // and it is not judged even though E-9001 is ACCEPTED
        let ok = evaluate(
            &rec("0.99.0", "Closes E-9002 and E-9001's first survivor"),
            REGISTER,
        )
        .unwrap();
        assert_eq!((ok.references, ok.partial), (1, 1));
    }

    #[test]
    fn only_the_clause_after_closes_counts_and_other_verbs_are_not_claims() {
        assert!(ids("resolves E-9001 and addresses E-9004").is_empty());
        // a different clause on the same line is not the claim's: `E-9004` follows a sentence end
        assert_eq!(
            ids("Closes E-9002. See also E-9004 for the rest."),
            [("E-9002".into(), false)]
        );
        // a whole word only
        assert!(ids("a disclosure that discloses E-9001 and a closest E-9004").is_empty());
    }

    /// **The failure E-142 recorded**, as a fixture: a section headed *(closes E-9001)* while the fixture register describes that entry as
    /// still live (the fixture's own entry, not a real one). Red, naming the record, the
    /// line and the erratum -- and the register's own status word.
    #[test]
    fn a_claim_to_close_an_accepted_erratum_is_red_naming_the_record_and_the_erratum() {
        let e = evaluate(
            &rec("0.50.0", "intro\n### The fix (closes E-9001)\nbody\n"),
            REGISTER,
        )
        .unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].contains("releases/0.50.0.md line 2")
                && e[0].contains("closes E-9001")
                && e[0].contains("ACCEPTED (v1.0 limitation)")
                && e[0].contains("E-142"),
            "{e:?}"
        );
    }

    #[test]
    fn an_open_erratum_and_an_unknown_one_are_red_and_a_closed_one_passes() {
        assert!(
            evaluate(&rec("0.1.0", "closes E-9004"), REGISTER).unwrap_err()[0].contains("OPEN")
        );
        assert!(
            evaluate(&rec("0.1.0", "closes E-9999"), REGISTER).unwrap_err()[0].contains("no entry")
        );
        let ok = evaluate(&rec("0.1.0", "closes E-9002 and E-9003"), REGISTER).unwrap();
        assert_eq!(
            (ok.records, ok.records_with_claims, ok.references),
            (1, 1, 2)
        );
    }

    /// A check that read nothing would also pass, so the report counts what it read and a register it cannot read is a failure.
    #[test]
    fn it_reports_how_many_references_it_read_and_an_unreadable_register_fails() {
        let r = evaluate(&rec("0.1.0", "no claims here"), REGISTER).unwrap();
        assert_eq!((r.references, r.records_with_claims), (0, 0));
        assert!(
            evaluate(&rec("0.1.0", "closes E-9002"), "# no summary here").unwrap_err()[0]
                .contains("compared nothing")
        );
    }

    /// The real register and the real records, today.
    #[test]
    fn the_real_records_agree_with_the_real_register() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let errata = std::fs::read_to_string(root.join("rfcs/ERRATA.md")).unwrap();
        let mut records = Vec::new();
        for e in std::fs::read_dir(root.join("releases")).unwrap().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if let Some(v) = n.strip_suffix(".md") {
                records.push((v.to_string(), std::fs::read_to_string(e.path()).unwrap()));
            }
        }
        let r = evaluate(&records, &errata).unwrap_or_else(|p| panic!("{p:#?}"));
        assert!(
            r.references > 50,
            "the records make many claims; it read {} -- a reader that finds none is broken",
            r.references
        );
        assert!(
            r.partial >= 1,
            "the possessive form exists in the records and must be seen"
        );
    }
}
