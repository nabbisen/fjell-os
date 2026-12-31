//! RFC-0.57-002 Amendment 2: **the one rule for "this page says on its own face what kind of page it is"**.
//!
//! `historical-status-lines` applies it to every page of two directories; `page-stamps` applies it to every page the verdict list calls a
//! `record`, and (Amendment 9) with another word to every page it calls `normative`. Two copies of the rule would be two places for a page
//! to be "historical" in one check and not in the other, so there is one function, here, and all of them ask it.

/// The words a status line may use to say "not maintained". A closed vocabulary, so the line cannot drift into saying nothing.
pub const HISTORICAL_WORDS: &[&str] = &["Historical", "Superseded", "Frozen", "Archived"];

/// The word a status line uses to say "this page says what must be true, and the tree is read against it" (Amendment 9).
pub const NORMATIVE_WORDS: &[&str] = &["Normative"];

/// How far into a page the line must appear: it is for a reader who has just arrived, so it has to be visible before the first section.
pub const STATUS_WITHIN_LINES: usize = 20;

/// Why a page does not say what kind of page it is.
#[derive(Debug, PartialEq, Eq)]
pub enum Fault {
    /// No line starting `**Status` in the first [`STATUS_WITHIN_LINES`] lines.
    NoStatusLine,
    /// A status line, but it says none of the words asked for. Carries the line, trimmed.
    SaysNoneOfTheWords(String),
}

/// `Ok` when `content` has a `**Status` line within the first [`STATUS_WITHIN_LINES`] lines that contains one of `words`.
fn says(content: &str, words: &[&str]) -> Result<(), Fault> {
    let status = content
        .lines()
        .take(STATUS_WITHIN_LINES)
        .find(|l| l.trim_start().starts_with("**Status"));
    match status {
        None => Err(Fault::NoStatusLine),
        Some(line) if !words.iter().any(|w| line.contains(w)) => {
            Err(Fault::SaysNoneOfTheWords(line.trim().to_string()))
        }
        Some(_) => Ok(()),
    }
}

/// The page says it is a record: its status line contains one of [`HISTORICAL_WORDS`].
pub fn historical(content: &str) -> Result<(), Fault> {
    says(content, HISTORICAL_WORDS)
}

/// The page says it is normative: its status line contains one of [`NORMATIVE_WORDS`].
pub fn normative(content: &str) -> Result<(), Fault> {
    says(content, NORMATIVE_WORDS)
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
            Err(Fault::SaysNoneOfTheWords("**Status:** Accepted".into()))
        );
        let buried = format!("# T\n{}\n**Status:** Historical\n", "\nfiller".repeat(30));
        assert_eq!(historical(&buried), Err(Fault::NoStatusLine));
    }

    /// One rule, two vocabularies: a page cannot be both a record and normative by one status line's accident.
    #[test]
    fn a_normative_page_says_normative_and_a_record_does_not() {
        let n = "# T\n\n**Status:** Normative — changed only by the owner\n";
        let h = "# T\n\n**Status:** Historical — x\n";
        assert_eq!(normative(n), Ok(()));
        assert_eq!(
            normative(h),
            Err(Fault::SaysNoneOfTheWords(
                "**Status:** Historical — x".into()
            ))
        );
        assert_eq!(
            historical(n),
            Err(Fault::SaysNoneOfTheWords(
                "**Status:** Normative — changed only by the owner".into()
            ))
        );
        assert_eq!(normative("# T\n\nbody\n"), Err(Fault::NoStatusLine));
    }
}
