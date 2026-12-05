//! RFC-0.55-004 item A (E-163): **what ships is decided by a field made for the purpose.**
//!
//! An RFC's *number* names the line it was written in; the milestone it **ships in** is a different
//! fact, and the two have diverged in both directions (RFC-0.34-001/-002/-003 shipped in 0.33.0;
//! RFC-0.55-003 was written in 0.55 and ships in 0.56). `cargo xtask rfc promote` used to decide from
//! the filename. It now reads `**Ships in:** <milestone>` — and nothing else.
//!
//! **The value has exactly one legal form: a bare milestone, and nothing on the line after it.** No
//! prose is parsed, ever (A-D3 measured a first-token grammar over a prose field reading
//! `0.55 line; ships in 0.56` as `0.55`, silently, which is E-163 reproduced through its own fix). So
//! this module does not tolerate, trim, strip or guess: a line that is not exactly
//! `**Ships in:** <milestone>` is a [`ShipsInProblem`], and both the `ships-in` subcheck and
//! `rfc promote` read the field through [`declared`], so they cannot disagree.
//!
//! The milestone grammar is [`crate::errata::classify_tracking`]'s (`Tracking::Milestone`): reused,
//! not restated. `**Milestone:**` is not read here or anywhere (A-D5).

use crate::errata::{Tracking, classify_tracking};
use crate::rfc_evidence::header_block;

/// The header field's exact label.
pub const FIELD: &str = "**Ships in:**";

/// The one legal line shape, for messages: the label, one space, a bare milestone.
pub const FORM: &str = "**Ships in:** <milestone>, e.g. `**Ships in:** 0.56`";

/// Why a header block does not carry a usable `**Ships in:**` declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShipsInProblem {
    /// No header-block line begins `**Ships in:**`.
    Absent,
    /// More than one header-block line begins `**Ships in:**`.
    Repeated(usize),
    /// The line is there, but is not exactly the label, one space and a bare milestone.
    Malformed(String),
}

impl std::fmt::Display for ShipsInProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShipsInProblem::Absent => write!(
                f,
                "the header block has no `{FIELD}` line; an RFC in proposed/ or accepted/ must \
                declare the milestone it ships in, as {FORM}"
            ),
            ShipsInProblem::Repeated(n) => write!(
                f,
                "the header block carries {n} `{FIELD}` lines; there must be exactly one"
            ),
            ShipsInProblem::Malformed(line) => write!(
                f,
                "the `{FIELD}` line is {line:?}, which is not exactly {FORM} (the value is a bare \
                milestone and nothing else on the line; prose is not parsed)"
            ),
        }
    }
}

/// The milestone `src` declares it ships in, from its header block (the lines before the first `---`
/// or `## ` heading — the block `**Evidence:**` is read from, and for the same reason).
///
/// **The only reader of this field.** Pure.
pub fn declared(src: &str) -> Result<String, ShipsInProblem> {
    let lines: Vec<&str> = header_block(src)
        .into_iter()
        .filter(|l| l.trim_start().starts_with(FIELD))
        .collect();
    let line = match lines.as_slice() {
        [] => return Err(ShipsInProblem::Absent),
        [one] => *one,
        many => return Err(ShipsInProblem::Repeated(many.len())),
    };
    // Exactly: the label at column 0, one space, then the milestone to the end of the line.
    let Some(value) = line.strip_prefix(FIELD).and_then(|v| v.strip_prefix(' ')) else {
        return Err(ShipsInProblem::Malformed(line.to_string()));
    };
    match classify_tracking(value) {
        // `classify_tracking` trims, so the untrimmed `value` must equal what it classified.
        Tracking::Milestone(m) if m == value => Ok(m),
        _ => Err(ShipsInProblem::Malformed(line.to_string())),
    }
}

/// RFC-0.55-004 A-D3's table, every row that is prose, as the *whole value* of the field —
/// the fixture both this module's tests and `rfc promote`'s pin (A-R6). It is data for tests. Each parses to a
/// milestone under a first-token grammar, and each is wrong or unreadable; none may be accepted.
pub const A_D3_PROSE_ROWS: &[&str] = &[
    "**0.56, its first line — DECIDED BY THE OWNER, 2026-12-05.** Written in the 0.55 line and",
    "0.55 line; ships in 0.56",
    "0.55 line, deferred to 0.56",
    "0.55 (written), 0.56 (ships)",
    "written in 0.55, ships 0.56",
];

/// The `ships-in` subcheck's judgement: every `(path, text)` is an RFC from `proposed/` or
/// `accepted/` (the caller excludes the folders' keeper files). One message per file that fails.
pub fn problems(files: &[(&str, &str)]) -> Vec<String> {
    files
        .iter()
        .filter_map(|(path, text)| declared(text).err().map(|e| format!("{path}: {e}")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rfc(field: &str) -> String {
        format!(
            "# RFC-0.55-009: x\n\n**Status:** Accepted — accepted 2026-12-05\n{field}\n**Author:** a\n\n---\nbody\n"
        )
    }

    #[test]
    fn a_bare_milestone_is_read() {
        assert_eq!(declared(&rfc("**Ships in:** 0.55")).as_deref(), Ok("0.55"));
        assert_eq!(declared(&rfc("**Ships in:** 0.56")).as_deref(), Ok("0.56"));
        assert_eq!(declared(&rfc("**Ships in:** 1.0")).as_deref(), Ok("1.0"));
    }

    #[test]
    fn every_prose_row_of_a_d3s_table_is_rejected_not_parsed() {
        for value in A_D3_PROSE_ROWS {
            let src = rfc(&format!("**Ships in:** {value}"));
            assert!(
                matches!(declared(&src), Err(ShipsInProblem::Malformed(_))),
                "{value:?} must be Malformed, got {:?}",
                declared(&src)
            );
            let msgs = problems(&[("rfcs/accepted/X.md", src.as_str())]);
            assert_eq!(msgs.len(), 1, "{value:?}");
            assert!(msgs[0].starts_with("rfcs/accepted/X.md: "), "{msgs:?}");
        }
    }

    #[test]
    fn anything_but_a_bare_milestone_is_malformed() {
        for value in [
            "",
            " ",
            " 0.55",
            "0.55 ",
            "0.55\t",
            "0.55.0",
            "v0.55",
            "0",
            "0.",
            ".55",
            "0.5x",
            "0.55.",
            "**0.55**",
            "`0.55`",
            "0.55 — ships here",
            "unscheduled",
            "RFC-0.55-001",
            "0,55",
        ] {
            let src = rfc(&format!("**Ships in:** {value}"));
            assert!(
                matches!(declared(&src), Err(ShipsInProblem::Malformed(_))),
                "{value:?} -> {:?}",
                declared(&src)
            );
        }
        // no space after the label, and a label that is not at column 0
        for line in ["**Ships in:**0.55", "  **Ships in:** 0.55", "**Ships in:**"] {
            assert!(
                matches!(declared(&rfc(line)), Err(ShipsInProblem::Malformed(_))),
                "{line:?}"
            );
        }
    }

    #[test]
    fn an_absent_field_is_absent_and_the_message_names_the_form() {
        let src = "# x\n\n**Status:** Accepted — accepted 2026-12-05\n**Milestone:** 0.55\n";
        assert_eq!(declared(src), Err(ShipsInProblem::Absent));
        let msg = problems(&[("rfcs/proposed/Y.md", src)]).remove(0);
        assert!(msg.contains("rfcs/proposed/Y.md") && msg.contains("**Ships in:** <milestone>"));
    }

    /// `**Milestone:**` is not a fallback and is not read (A-D5), however clean its value.
    #[test]
    fn milestone_is_never_consulted() {
        for m in ["0.55", "0.56", "**0.56, its first line**"] {
            let src =
                format!("# x\n\n**Status:** Accepted — accepted 2026-12-05\n**Milestone:** {m}\n");
            assert_eq!(declared(&src), Err(ShipsInProblem::Absent), "{m}");
        }
    }

    #[test]
    fn two_declarations_are_refused() {
        let src = rfc("**Ships in:** 0.55\n**Ships in:** 0.56");
        assert_eq!(declared(&src), Err(ShipsInProblem::Repeated(2)));
    }

    /// Only the header block is read (as for `**Evidence:**`): a body line does not count, in either
    /// direction.
    #[test]
    fn only_the_header_block_is_read() {
        let in_body =
            "# x\n\n**Status:** Accepted — accepted 2026-12-05\n\n---\n\n**Ships in:** 0.55\n";
        assert_eq!(declared(in_body), Err(ShipsInProblem::Absent));
        let bad_in_body = format!(
            "{}\n---\n**Ships in:** nonsense\n",
            rfc("**Ships in:** 0.55")
        );
        assert_eq!(declared(&bad_in_body).as_deref(), Ok("0.55"));
    }

    #[test]
    fn crlf_line_endings_are_read_like_lf() {
        let src = rfc("**Ships in:** 0.56").replace('\n', "\r\n");
        assert_eq!(declared(&src).as_deref(), Ok("0.56"));
    }

    #[test]
    fn problems_names_each_failing_file_and_passes_the_good_ones() {
        let good = rfc("**Ships in:** 0.55");
        let bad = rfc("**Ships in:** 0.55 line; ships in 0.56");
        let msgs = problems(&[("a.md", good.as_str()), ("b.md", bad.as_str())]);
        assert_eq!(msgs.len(), 1);
        assert!(msgs[0].starts_with("b.md: "));
    }
}
