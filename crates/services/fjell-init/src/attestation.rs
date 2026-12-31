//! What `init` says about the attestation record `attestd` made (RFC-0.57-002 Amendment 7, criterion 25; ADR-0.57-002).
//!
//! The record is signed with a **development key** that is published in this project's source, and checked with the same key. That check is real, and it
//! shows one thing: the record was not damaged between being signed and being checked. It shows nothing about who made it -- anyone can make the same
//! signature -- so nothing `init` says may read as *this node has proved that it is authentic*. Until hardware-backed trust is delivered (ADR-0.57-002),
//! the words say what was checked and with what key. They are here, and not inline in `main.rs`, so a host test holds that they say it and that the
//! display's line fits what the display carries.

/// The console line after `attestd` answered that the record it made checks out.
pub const CONSOLE_CHECKED: &str = "M8: attestation record checked with a public development key: it was not damaged since it was made; \
this does not show who made it";

/// `attestd` did not answer that the record checks out (it answered something else, or nobody answered). Said, because this used to print nothing.
pub const CONSOLE_NOT_CHECKED: &str =
    "M8: attestation record NOT checked: attestd did not answer that the record checks out";

/// Printed in place of the M8 marker when the attestation record was not made and checked.
pub const M8_NOT_REACHED: &str = "M8: not reached: the attestation record was not made and checked";

/// After the image-set measurement was appended to the chain (the chain is read back at the next line of `init`).
pub const IMAGE_SET_RECORDED: &str = "M8: image-set measurement recorded";

/// The display's summary for the same fact. A `TextToken` holds [`MAX_TEXT_BYTES`] bytes and cuts what is longer, silently.
pub const DISPLAY_SUMMARY: &str =
    "Record checked with a public development key: undamaged; this does not show who made it";

#[cfg(test)]
mod tests {
    use super::*;
    use fjell_semantic_format::MAX_TEXT_BYTES;

    const LINES: [&str; 2] = [CONSOLE_CHECKED, DISPLAY_SUMMARY];

    #[test]
    fn what_is_said_when_the_record_was_not_checked_does_not_say_it_was() {
        for line in [CONSOLE_NOT_CHECKED, M8_NOT_REACHED] {
            assert!(line.contains("not") || line.contains("NOT"), "{line}");
            assert!(!line.contains("checked with"), "{line}");
        }
        // A line that stands in for the marker must not contain it: a tier that matches the marker as a substring would take the stand-in for it.
        for line in [CONSOLE_NOT_CHECKED, M8_NOT_REACHED] {
            assert!(!line.contains("TEST:"), "{line}");
        }
    }

    #[test]
    fn each_line_names_the_key_and_what_the_check_does_not_show() {
        for line in LINES {
            assert!(line.contains("development key"), "{line}");
            assert!(line.contains("not show who made it"), "{line}");
        }
    }

    #[test]
    fn no_line_says_a_node_is_authentic_or_attested() {
        for line in LINES {
            let l = line.to_ascii_lowercase();
            for claim in ["authentic", "trusted", "attested", "attestation verified"] {
                assert!(!l.contains(claim), "{line} says {claim}");
            }
        }
    }

    #[test]
    fn the_display_summary_is_not_cut() {
        assert!(
            DISPLAY_SUMMARY.len() <= MAX_TEXT_BYTES,
            "{}",
            DISPLAY_SUMMARY.len()
        );
    }
}
