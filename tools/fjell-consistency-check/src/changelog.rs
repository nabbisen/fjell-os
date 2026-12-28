//! RFC-0.57-004: **the one reader of the changelog's sections**, and what is built on it.
//!
//! A section is the lines from a second-level heading (`## `) up to, **not including**, the next second-level heading *of any
//! kind*. Until this module the reader (`extract_changelog_section`) stopped only at the next `## [`, so the last version
//! section carried `## Previous releases` and everything after it with it -- into a Release body, and into any retirement of
//! that section. The closing matter and the link definitions at the foot of the file belong to no version section.
//!
//! Every question about where a section is, and what it says, is asked of [`blocks`]; no second parse of a heading exists.

/// One second-level block of a Markdown file: a heading line and everything up to the next heading of the same level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The heading line, without its line ending.
    pub heading: String,
    /// `Some(version)` when the heading is `## [<MAJOR.MINOR.PATCH>] — ...`; `None` for any other second-level heading.
    pub version: Option<String>,
    /// Byte offset of the heading line's first byte.
    pub start: usize,
    /// Byte offset of the first byte of the **next** second-level heading, or the length of the text.
    pub end: usize,
    /// Byte offset of the first byte after the heading line (and its line ending).
    pub body_start: usize,
}

/// `Some(version)` for `## [<version>] — ` where `<version>` is three all-digit components.
pub fn version_of_heading(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("## [")?;
    let end = rest.find("] — ")?;
    let v = &rest[..end];
    crate::release_records::is_bare_tag(v).then_some(v)
}

/// Every second-level block of `text`, in file order. Headings inside a fenced code block are not headings. Text before the first
/// heading belongs to no block.
pub fn blocks(text: &str) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let mut fence: Option<&str> = None;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        let t = bare.trim_start();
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
                } else if bare.starts_with("## ") {
                    if let Some(last) = out.last_mut() {
                        last.end = offset;
                    }
                    out.push(Block {
                        heading: bare.to_string(),
                        version: version_of_heading(bare).map(str::to_string),
                        start: offset,
                        end: text.len(),
                        body_start: offset + line.len(),
                    });
                }
            }
        }
        offset += line.len();
    }
    out
}

/// The body of `block` in `text` as the Release page and the gate have always read it: the lines under the heading, to the next
/// second-level heading, joined with `\n` and trimmed.
pub fn body(text: &str, block: &Block) -> String {
    text[block.body_start..block.end]
        .lines()
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// `(version, body)` of the **first** section for `version` -- `Err` says whether the heading is absent or its body empty. A heading
/// with nothing under it satisfies "a section exists" and would publish a blank Release, so emptiness is its own failure.
pub fn section(text: &str, version: &str, file: &str) -> Result<String, String> {
    let head = format!("## [{version}] — ");
    let Some(b) = blocks(text)
        .into_iter()
        .find(|b| b.version.as_deref() == Some(version))
    else {
        return Err(format!("{file} has no `{head}` section"));
    };
    let text = body(text, &b);
    if text.is_empty() {
        return Err(format!("{file}'s `{head}` section is empty"));
    }
    Ok(text)
}

// ── stage 2: where a section is ──────────────────────────────────────────────────────────────────────────────────

/// Where retired sections live: one page per era, named by the version.
pub const HISTORY_DIR: &str = "docs/src/history";

/// **The one history page a version's retired section belongs on** (A3): `0.46.0` -> `docs/src/history/changelog-0.4x.md`, `0.9.1` ->
/// `changelog-0.0x.md`, `1.23.0` -> `changelog-1.2x.md`. A page cannot grow without limit (a decade of minor versions at most), and the
/// lookup knows the one place to look. `None` for anything that is not a bare tag.
pub fn history_page(version: &str) -> Option<String> {
    let (major, minor, _) = crate::release_records::version_key(version)?;
    Some(format!(
        "{HISTORY_DIR}/changelog-{major}.{}x.md",
        minor / 10
    ))
}

/// Where a section was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// `CHANGELOG.md`.
    Changelog,
    /// This history page.
    History(String),
}

impl core::fmt::Display for Place {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Place::Changelog => f.write_str("CHANGELOG.md"),
            Place::History(p) => f.write_str(p),
        }
    }
}

/// Every version section in `changelog` and in the history `pages` (`(path, text)`), as `(version, place)`, in the order read.
pub fn all_sections(changelog: &str, pages: &[(String, String)]) -> Vec<(String, Place)> {
    let mut out = Vec::new();
    for b in blocks(changelog) {
        if let Some(v) = b.version {
            out.push((v, Place::Changelog));
        }
    }
    for (path, text) in pages {
        for b in blocks(text) {
            if let Some(v) = b.version {
                out.push((v, Place::History(path.clone())));
            }
        }
    }
    out
}

/// **The one lookup**: given a version, its section's body and where it is -- in `CHANGELOG.md`, or on the one history page [`history_page`]
/// names. `Err` when it is in neither, **when it is in more than one place** (two copies of one section are the drift this project's
/// rule against copying exists for, so it is an error and not a preference), when it appears twice in one place, when it is on a history
/// page that is not its own, and when its body is empty.
pub fn locate(
    version: &str,
    changelog: &str,
    pages: &[(String, String)],
) -> Result<(Place, String), String> {
    let found: Vec<Place> = all_sections(changelog, pages)
        .into_iter()
        .filter(|(v, _)| v == version)
        .map(|(_, p)| p)
        .collect();
    match found.as_slice() {
        [] => Err(format!(
            "`## [{version}] — ` is in neither CHANGELOG.md nor {} (the page its version belongs on)",
            history_page(version).unwrap_or_else(|| "a history page".into())
        )),
        [only] => {
            let text = match only {
                Place::Changelog => changelog,
                Place::History(path) => {
                    let own = history_page(version);
                    if own.as_deref() != Some(path.as_str()) {
                        return Err(format!(
                            "`## [{version}] — ` is on {path}, which is not its page ({})",
                            own.unwrap_or_default()
                        ));
                    }
                    &pages
                        .iter()
                        .find(|(p, _)| p == path)
                        .expect("it was found there")
                        .1
                }
            };
            section(text, version, &only.to_string()).map(|body| (only.clone(), body))
        }
        many => Err(format!(
            "`## [{version}] — ` is in {} places: {} -- a section lives in exactly one",
            many.len(),
            many.iter()
                .map(|p| p.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CL: &str = "# Changelog\n\nintro\n\n---\n\n## [0.2.0] — d — t\n\nbody 2\n\n```sh\n## not a heading\n```\n\nmore\n\n\
                      ## [0.1.0] — d — t\n\nbody 1\n\n---\n\n## Previous releases\n\nSee here.\n\n[0.2.0]: releases/0.2.0.md\n";

    #[test]
    fn a_section_ends_at_the_next_second_level_heading_of_any_kind() {
        let b = blocks(CL);
        let heads: Vec<_> = b.iter().map(|b| b.heading.as_str()).collect();
        assert_eq!(
            heads,
            [
                "## [0.2.0] — d — t",
                "## [0.1.0] — d — t",
                "## Previous releases"
            ]
        );
        assert_eq!(b[0].version.as_deref(), Some("0.2.0"));
        assert_eq!(b[2].version, None);
        // The blocks tile the text from the first heading to the end: nothing is in two, nothing is in none.
        assert_eq!(b[0].start, CL.find("## [0.2.0]").unwrap());
        assert_eq!(b[0].end, b[1].start);
        assert_eq!(b[1].end, b[2].start);
        assert_eq!(b[2].end, CL.len());
        assert_eq!(body(CL, &b[1]), "body 1\n\n---");
        assert!(body(CL, &b[2]).contains("[0.2.0]: releases/0.2.0.md"));
    }

    #[test]
    fn a_heading_inside_a_fence_is_not_a_heading() {
        let b = blocks(CL);
        assert!(body(CL, &b[0]).contains("## not a heading"));
        assert_eq!(b.len(), 3);
    }

    #[test]
    fn a_version_heading_is_exactly_the_bracketed_bare_tag_and_the_dash() {
        for (line, want) in [
            ("## [0.56.0] — 2026-12-27 — t", Some("0.56.0")),
            ("## [0.56] — x", None),
            ("## [Unreleased] — x", None),
            ("## [0.56.0] - x", None),
            ("## 0.56.0 — x", None),
            ("### [0.56.0] — x", None),
        ] {
            assert_eq!(version_of_heading(line), want, "{line}");
        }
    }

    #[test]
    fn a_section_that_is_absent_or_empty_is_said_so() {
        assert!(
            section(CL, "0.9.0", "CHANGELOG.md")
                .unwrap_err()
                .contains("no `## [0.9.0] — ` section")
        );
        assert!(
            section("## [0.9.0] — t\n\n\n## [0.8.0] — t\nx\n", "0.9.0", "F")
                .unwrap_err()
                .contains("is empty")
        );
        assert_eq!(section(CL, "0.1.0", "F").unwrap(), "body 1\n\n---");
    }

    #[test]
    fn crlf_and_a_missing_final_newline_are_read_the_same() {
        let a = "## [0.1.0] — t\r\n\r\nbody\r\n";
        let b = blocks(a);
        assert_eq!(b.len(), 1);
        assert_eq!(body(a, &b[0]), "body");
        assert_eq!(
            section("## [0.1.0] — t\nbody", "0.1.0", "F").unwrap(),
            "body"
        );
    }

    fn page(v: &str) -> (String, String) {
        (
            history_page(v).unwrap(),
            format!("# page\n\n## [{v}] — d — t\n\nretired body\n"),
        )
    }

    #[test]
    fn a_versions_history_page_is_named_by_its_version() {
        for (v, want) in [
            ("0.46.0", "docs/src/history/changelog-0.4x.md"),
            ("0.9.1", "docs/src/history/changelog-0.0x.md"),
            ("0.21.3", "docs/src/history/changelog-0.2x.md"),
            ("0.18.3", "docs/src/history/changelog-0.1x.md"),
            ("1.23.0", "docs/src/history/changelog-1.2x.md"),
        ] {
            assert_eq!(history_page(v).as_deref(), Some(want), "{v}");
        }
        assert_eq!(history_page("v0.46.0"), None);
    }

    #[test]
    fn a_section_is_found_where_it_is_and_in_exactly_one_place() {
        let p = vec![page("0.46.0")];
        let (at, body) = locate("0.2.0", CL, &p).unwrap();
        assert_eq!((at, body.starts_with("body 2")), (Place::Changelog, true));
        let (at, body) = locate("0.46.0", CL, &p).unwrap();
        assert_eq!(
            (at, body.as_str()),
            (
                Place::History("docs/src/history/changelog-0.4x.md".into()),
                "retired body"
            )
        );
        // in neither
        let e = locate("0.45.0", CL, &p).unwrap_err();
        assert!(
            e.contains("in neither") && e.contains("changelog-0.4x.md"),
            "{e}"
        );
        // in both: an error, not a preference
        let both = format!("{CL}\n## [0.46.0] — d — t\n\nstill here\n");
        let e = locate("0.46.0", &both, &p).unwrap_err();
        assert!(
            e.contains("2 places") && e.contains("CHANGELOG.md") && e.contains("changelog-0.4x.md"),
            "{e}"
        );
        // twice in one place
        let twice = format!("{CL}\n## [0.2.0] — d — t\n\nagain\n");
        assert!(
            locate("0.2.0", &twice, &[])
                .unwrap_err()
                .contains("2 places")
        );
    }

    #[test]
    fn a_section_on_another_versions_page_is_an_error_naming_both() {
        let wrong = vec![(
            "docs/src/history/changelog-0.3x.md".to_string(),
            "## [0.46.0] — d — t\n\nx\n".to_string(),
        )];
        let e = locate("0.46.0", "", &wrong).unwrap_err();
        assert!(
            e.contains("changelog-0.3x.md")
                && e.contains("not its page")
                && e.contains("changelog-0.4x.md"),
            "{e}"
        );
    }
}
