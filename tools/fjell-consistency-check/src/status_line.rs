//! RFC-0.57-002 Amendment 2: **the one rule for "this page says on its own face that it is a record"**.
//!
//! `historical-status-lines` applies it to every page of two directories; `page-stamps` applies it to every page the verdict list calls a
//! `record`. Two copies of the rule would be two places for a page to be "historical" in one check and not in the other, so there is one
//! function, here, and both ask it.

/// The words a status line may use to say "not maintained". A closed vocabulary, so the line cannot drift into saying nothing.
pub const HISTORICAL_WORDS: &[&str] = &["Historical", "Superseded", "Frozen", "Archived"];

/// How far into a page the line must appear: it is for a reader who has just arrived, so it has to be visible before the first section.
pub const STATUS_WITHIN_LINES: usize = 20;

/// Why a page does not say it is a record.
#[derive(Debug, PartialEq, Eq)]
pub enum Fault {
    /// No line starting `**Status` in the first [`STATUS_WITHIN_LINES`] lines.
    NoStatusLine,
    /// A status line, but it says none of [`HISTORICAL_WORDS`]. Carries the line, trimmed.
    SaysNothingHistorical(String),
}

/// `Ok` when `content` has a `**Status` line within the first [`STATUS_WITHIN_LINES`] lines that contains one of [`HISTORICAL_WORDS`].
pub fn historical(content: &str) -> Result<(), Fault> {
    let status = content
        .lines()
        .take(STATUS_WITHIN_LINES)
        .find(|l| l.trim_start().starts_with("**Status"));
    match status {
        None => Err(Fault::NoStatusLine),
        Some(line) if !HISTORICAL_WORDS.iter().any(|w| line.contains(w)) => {
            Err(Fault::SaysNothingHistorical(line.trim().to_string()))
        }
        Some(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule_is_a_status_line_near_the_top_saying_one_of_the_words() {
        assert_eq!(historical("# T\n\n**Status:** Historical — x\n"), Ok(()));
        assert_eq!(historical("# T\n\n**Status:** Frozen at v0.1.0\n"), Ok(()));
        assert_eq!(historical("# T\n\nbody\n"), Err(Fault::NoStatusLine));
        assert_eq!(
            historical("# T\n\n**Status:** Accepted\n"),
            Err(Fault::SaysNothingHistorical("**Status:** Accepted".into()))
        );
        let buried = format!("# T\n{}\n**Status:** Historical\n", "\nfiller".repeat(30));
        assert_eq!(historical(&buried), Err(Fault::NoStatusLine));
    }
}
