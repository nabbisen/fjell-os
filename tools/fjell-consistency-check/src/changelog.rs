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

/// `(date, subject)` of a release heading `## [<version>] — <YYYY-MM-DD> — <subject>`: the date is exactly ten characters in that shape, and the subject is
/// **everything after the second ` — `**, unchanged (a subject may contain ` — ` itself). `None` for a heading that is not one, or has no date or no
/// subject (RFC-0.57-001: the one place the date and the subject are read apart; `roadmap-currency` reads them here and does not parse a heading again).
pub fn date_and_subject(heading: &str) -> Option<(&str, &str)> {
    let version = version_of_heading(heading)?;
    let rest = heading
        .strip_prefix("## [")?
        .strip_prefix(version)?
        .strip_prefix("] — ")?;
    let (date, subject) = rest.split_once(" — ")?;
    let b = date.as_bytes();
    let shaped = b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        });
    (shaped && !subject.trim().is_empty()).then_some((date, subject))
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
    // The foot: a trailing run of blank lines and link definitions at the end of the file belongs to no section (the definitions are the
    // file's, not the last section's, and a section moved elsewhere must not carry them).
    if let Some(last) = out.last_mut() {
        let foot = foot_start(text);
        if foot > last.start {
            last.end = last.end.min(foot);
        }
    }
    out
}

/// Byte offset where the file's foot begins -- the trailing run of blank lines and link definitions, if it holds at least one definition --
/// or `text.len()` when there is none.
fn foot_start(text: &str) -> usize {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut offset = text.len();
    let mut start = text.len();
    let mut seen_definition = false;
    for line in lines.iter().rev() {
        offset -= line.len();
        let bare = line.trim_end_matches(['\n', '\r']);
        if definition_line(bare).is_some() {
            seen_definition = true;
            start = offset;
        } else if bare.trim().is_empty() {
            if !seen_definition {
                continue;
            }
        } else {
            break;
        }
    }
    if seen_definition { start } else { text.len() }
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

/// `(path, text)` of every `changelog-*.md` page directly under `<root>/docs/src/history`, sorted by path. The path is the repository-relative
/// one (`docs/src/history/changelog-0.4x.md`). **The one reader of the pages** -- the subcheck, `release-records`, `release-notes` and
/// `changelog retire` all read them here. A missing directory is an error, not an empty list: a tree without the pages cannot say its
/// retired sections are in neither place by having none.
pub fn read_history_pages(root: &std::path::Path) -> Result<Vec<(String, String)>, String> {
    let dir = root.join(HISTORY_DIR);
    let rd = std::fs::read_dir(&dir).map_err(|e| format!("cannot read {HISTORY_DIR}: {e}"))?;
    let mut out = Vec::new();
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with("changelog-") && n.ends_with(".md") {
            let text = std::fs::read_to_string(e.path())
                .map_err(|e| format!("cannot read {HISTORY_DIR}/{n}: {e}"))?;
            out.push((format!("{HISTORY_DIR}/{n}"), text));
        }
    }
    out.sort();
    Ok(out)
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

/// `[workspace.package] repository = "<url>"`, without a trailing slash -- read the way `release_records::workspace_version` reads the same table.
pub fn repository_url(cargo_toml: &str) -> Option<String> {
    let mut in_table = false;
    for line in cargo_toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_table = t == "[workspace.package]";
            continue;
        }
        if in_table
            && let Some(rest) = t.strip_prefix("repository")
            && let Some(v) = rest.trim_start().strip_prefix('=')
        {
            return Some(v.trim().trim_matches('"').trim_end_matches('/').to_string());
        }
    }
    None
}

// ── stage 3: every section's bracket is a link to its record ────────────────────────────────────────────────────────

/// One link reference definition: `[label]: target`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition {
    pub label: String,
    pub target: String,
    /// Byte offset of the definition line's first byte.
    pub at: usize,
}

/// `(label, target)` when `line` is exactly a link reference definition `[label]: target`, with no title and nothing after it.
fn definition_line(line: &str) -> Option<(&str, &str)> {
    let (label, target) = line.strip_prefix('[')?.split_once("]: ")?;
    (!label.is_empty()
        && !label.contains(['[', ']'])
        && !target.is_empty()
        && !target.contains(' '))
    .then_some((label, target))
}

/// Every link reference definition in `text` (outside fenced code), in file order. A definition is a line that is exactly
/// `[label]: target` with no title and nothing after it.
pub fn definitions(text: &str) -> Vec<Definition> {
    let mut out = Vec::new();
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
                } else if let Some((label, target)) = definition_line(bare) {
                    out.push(Definition {
                        label: label.to_string(),
                        target: target.to_string(),
                        at: offset,
                    });
                }
            }
        }
        offset += line.len();
    }
    out
}

/// The definition a version's section must have, **derived from whether its record exists** and never from a list of versions: a
/// relative `releases/<v>.md` in `CHANGELOG.md` (which is outside the book, so the path resolves where it is read), the absolute repository
/// URL on a history page (the book does not contain `releases/`). `None` when there is no record: no record, no link (A4).
pub fn expected_target(
    version: &str,
    place: &Place,
    has_record: bool,
    repo_url: &str,
) -> Option<String> {
    has_record.then(|| match place {
        Place::Changelog => format!("releases/{version}.md"),
        Place::History(_) => format!("{repo_url}/blob/main/releases/{version}.md"),
    })
}

/// What the subcheck reads.
#[derive(Clone, Copy)]
pub struct Inputs<'a> {
    pub changelog: &'a str,
    /// `(repository-relative path, text)` of each history page.
    pub history: &'a [(String, String)],
    /// The versions that have a non-empty `releases/<v>.md`.
    pub records: &'a [String],
    /// `[workspace.package] repository`, without a trailing slash.
    pub repo_url: &'a str,
    /// `docs/src/releasing/v0-release-cycle.md`, where the window is stated (A2).
    pub cycle: &'a str,
}

// ── stage 4: the window ─────────────────────────────────────────────────────────────────────────────────────────

/// The words either side of the number in the sentence of `v0-release-cycle.md` that states the window. The sentence is prose a person
/// reads; the checker reads **the number out of it** and holds none of its own (E-125): a window stated in the checker and again in the
/// document would be two figures the next change moves one of.
pub const WINDOW_BEFORE: &str = "`CHANGELOG.md` holds the **";
pub const WINDOW_AFTER: &str = "** most recent version sections";

/// N, read from the cycle document's one sentence `` `CHANGELOG.md` holds the **N** most recent version sections ``. `Err` when the sentence
/// is missing, appears twice, or its number is not a positive integer: there is **no default** -- a gate that falls back to a number when
/// it cannot read the document passes on the document's absence.
pub fn window(cycle: &str) -> Result<usize, String> {
    let at: Vec<usize> = cycle.match_indices(WINDOW_BEFORE).map(|(i, _)| i).collect();
    let [i] = at.as_slice() else {
        return Err(format!(
            "docs/src/releasing/v0-release-cycle.md must state the window once, in the sentence `{WINDOW_BEFORE}N{WINDOW_AFTER}`; found it {} times",
            at.len()
        ));
    };
    let rest = &cycle[i + WINDOW_BEFORE.len()..];
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if !rest[digits.len()..].starts_with(WINDOW_AFTER) {
        return Err(format!(
            "the window sentence in docs/src/releasing/v0-release-cycle.md must read `{WINDOW_BEFORE}N{WINDOW_AFTER}` with N the number, digits only"
        ));
    }
    match digits.parse::<usize>() {
        Ok(n) if n >= 1 => Ok(n),
        _ => Err(format!(
            "the window in docs/src/releasing/v0-release-cycle.md is `{digits}`, which is not a positive integer"
        )),
    }
}

/// The command that retires the last section, named wherever the gate asks for it.
pub const RETIRE_COMMAND: &str = "cargo xtask changelog retire";

/// The window's judgement, **counted from the changelog's headings** (so it speaks in the commit that adds the section, before any record
/// exists): `CHANGELOG.md` holds at most N version sections; every one beyond the N newest is named with the page it belongs on; and a
/// section on a history page must be older than every section left in `CHANGELOG.md` (retiring takes the last one, in order).
fn judge_window(i: &Inputs<'_>, problems: &mut Vec<String>) {
    let n = match window(i.cycle) {
        Ok(n) => n,
        Err(e) => {
            problems.push(e);
            return;
        }
    };
    let heads = blocks(i.changelog);
    let mut versions: Vec<(&str, (u64, u64, u64))> = heads
        .iter()
        .filter_map(|b| b.version.as_deref())
        .filter_map(|v| crate::release_records::version_key(v).map(|k| (v, k)))
        .collect();
    versions.sort_by(|a, b| b.1.cmp(&a.1));
    let owned: Vec<String> = versions
        .iter()
        .skip(n)
        .map(|(v, _)| v.to_string())
        .collect();
    for v in &owned {
        problems.push(format!(
            "CHANGELOG.md holds {} version sections and the window is {n} ({}): the section for {v} is older than the window and belongs on {} -- run `{RETIRE_COMMAND}`",
            versions.len(),
            "docs/src/releasing/v0-release-cycle.md",
            history_page(v).unwrap_or_default()
        ));
    }
    // a retired section is older than everything left: retiring takes the last section, so the pages and the file never interleave
    if let Some((oldest, key)) = versions.last() {
        for (path, text) in i.history {
            for b in blocks(text) {
                let Some(v) = b.version.as_deref() else {
                    continue;
                };
                let Some(k) = crate::release_records::version_key(v) else {
                    continue;
                };
                if k > *key {
                    problems.push(format!(
                        "{path} holds the section for {v}, which is newer than {oldest} still in CHANGELOG.md: sections are retired oldest first, in order"
                    ));
                }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    /// Version sections in `CHANGELOG.md` and on the history pages.
    pub sections: usize,
    /// Of them, those in `CHANGELOG.md`.
    pub in_changelog: usize,
    /// Of them, those with a record, each with its definition.
    pub linked: usize,
    /// Of them, those with no record, each without one.
    pub unlinked: usize,
}

/// The definitions of one file, judged against its sections.
fn judge_links(
    file: &Place,
    text: &str,
    has_record: &dyn Fn(&str) -> bool,
    repo_url: &str,
    problems: &mut Vec<String>,
) -> (usize, usize) {
    let bs = blocks(text);
    let defs = definitions(text);
    let (mut linked, mut unlinked) = (0, 0);
    for b in bs.iter().filter(|b| b.version.is_some()) {
        let v = b.version.as_deref().unwrap();
        let mine: Vec<&Definition> = defs.iter().filter(|d| d.label == v).collect();
        match (expected_target(v, file, has_record(v), repo_url), mine.as_slice()) {
            (Some(want), [one]) if one.target == want => linked += 1,
            (Some(want), []) => problems.push(format!(
                "{file}: the section for {v} has a record but no link: `[{v}]: {want}` is missing from the foot of the file"
            )),
            (Some(want), [one]) => {
                let other = one
                    .target
                    .rsplit('/')
                    .next()
                    .and_then(|f| f.strip_suffix(".md"))
                    .filter(|o| *o != v && crate::release_records::is_bare_tag(o));
                problems.push(match other {
                    Some(o) => format!(
                        "{file}: `[{v}]` points at the record of {o} (`{}`), another version's, not its own (`{want}`)",
                        one.target
                    ),
                    None => format!(
                        "{file}: `[{v}]` points at `{}`, but its record is `{want}`",
                        one.target
                    ),
                });
            }
            (Some(_), _) => problems.push(format!(
                "{file}: `[{v}]` is defined {} times; a version has one definition",
                mine.len()
            )),
            (None, []) => unlinked += 1,
            (None, _) => problems.push(format!(
                "{file}: `[{v}]` is defined but releases/{v}.md does not exist or is empty -- no record, no link"
            )),
        }
        // a definition belongs at the foot, never inside a version's section
        for d in &mine {
            if d.at >= b.start && d.at < b.end {
                problems.push(format!(
                    "{file}: the definition `[{v}]: ...` sits inside the section of {v}; definitions belong at the foot of the file"
                ));
            }
        }
    }
    // newest first, on every page and in the file: the order the reader of a page expects, and the order retiring keeps
    let keys: Vec<(&str, (u64, u64, u64))> = bs
        .iter()
        .filter_map(|b| b.version.as_deref())
        .filter_map(|v| crate::release_records::version_key(v).map(|k| (v, k)))
        .collect();
    for w in keys.windows(2) {
        if w[0].1 <= w[1].1 {
            problems.push(format!(
                "{file}: the section for {} comes before the section for {}: sections are newest first",
                w[0].0, w[1].0
            ));
        }
    }
    // a definition of a version this file has no section for is not a link anyone reads
    for d in &defs {
        if crate::release_records::is_bare_tag(&d.label)
            && !bs
                .iter()
                .any(|b| b.version.as_deref() == Some(d.label.as_str()))
        {
            problems.push(format!(
                "{file}: `[{}]: {}` defines a version this file has no section for",
                d.label, d.target
            ));
        }
    }
    (linked, unlinked)
}

/// **The `changelog` subcheck's judgement.** Every version section's bracket is a link to its own record, and a version with no record
/// has none; **a heading parse that yields nothing is red**, not a pass over nothing (`readme_counts`' recorded reason).
pub fn evaluate(i: &Inputs<'_>) -> Result<Report, Vec<String>> {
    let mut problems = Vec::new();
    let has_record = |v: &str| i.records.iter().any(|r| r == v);
    if blocks(i.changelog).iter().all(|b| b.version.is_none()) {
        problems.push(
            "CHANGELOG.md has no `## [<version>] — ` section the reader can parse: a check that finds nothing to check has not checked".into(),
        );
    }
    let (mut sections, mut linked, mut unlinked) = (0, 0, 0);
    sections += blocks(i.changelog)
        .iter()
        .filter(|b| b.version.is_some())
        .count();
    let (l, u) = judge_links(
        &Place::Changelog,
        i.changelog,
        &has_record,
        i.repo_url,
        &mut problems,
    );
    (linked, unlinked) = (linked + l, unlinked + u);
    let in_changelog = sections;
    for (path, text) in i.history {
        sections += blocks(text).iter().filter(|b| b.version.is_some()).count();
        let (l, u) = judge_links(
            &Place::History(path.clone()),
            text,
            &has_record,
            i.repo_url,
            &mut problems,
        );
        (linked, unlinked) = (linked + l, unlinked + u);
    }
    // every section is where the one lookup finds it. `release-records` asks this only of a version with a record; the ones without are asked here.
    let mut asked: Vec<String> = Vec::new();
    for (v, _) in all_sections(i.changelog, i.history) {
        if !asked.contains(&v) {
            if let Err(e) = locate(&v, i.changelog, i.history) {
                problems.push(e);
            }
            asked.push(v);
        }
    }
    judge_window(i, &mut problems);
    if problems.is_empty() {
        Ok(Report {
            sections,
            in_changelog,
            linked,
            unlinked,
        })
    } else {
        Err(problems)
    }
}

// ── stage 5: retiring the last section ───────────────────────────────────────────────────────────────────────────

/// What `cargo xtask changelog retire` is going to do, computed before anything is written.
#[derive(Debug, PartialEq, Eq)]
pub struct RetirePlan {
    pub version: String,
    /// Repository-relative path of the destination page.
    pub page: String,
    /// The destination page as it must be after the first write.
    pub new_page: String,
    /// `CHANGELOG.md` as it must be after the second write.
    pub new_changelog: String,
    /// The moved text: the section from its heading to its last non-blank line.
    pub moved: String,
    /// The page did not exist and the command writes it: **the book's `SUMMARY.md` must list it** (the `summary-completeness` subcheck says so).
    pub created: bool,
    /// The destination already held this exact text (a re-run after an interruption between the two writes): only the second write remains.
    pub finishing: bool,
}

/// The status header a history page starts with, written once when the command creates the page. It names no version (the page's name does), so
/// it never has to be edited as sections arrive.
pub fn page_header(page: &str) -> String {
    let era = page
        .rsplit('/')
        .next()
        .and_then(|f| f.strip_prefix("changelog-"))
        .and_then(|f| f.strip_suffix(".md"))
        .unwrap_or("");
    format!(
        "# CHANGELOG — {era}\n\n**Status:** Historical — the CHANGELOG sections of the {era} releases, retired from `CHANGELOG.md` when they left its window \
         (`docs/src/releasing/v0-release-cycle.md`). Kept for the record, newest first, word for word as they were. A version that has a release record \
         links to it; a version with no release record has no link here.\n\n---\n\n"
    )
}

fn trim_blank_end(s: &str) -> &str {
    s.trim_end_matches(['\n', '\r'])
}

/// **Plan the retirement of the last version section** (A3). The section to retire is always the last one in the file. `Err` says exactly what
/// was found when the move cannot be made: nothing beyond the window, a destination that already holds that version with *different* text,
/// a destination whose sections are newer than this one, a text that would change.
pub fn plan_retire(
    changelog: &str,
    page: Option<&str>,
    has_record: &dyn Fn(&str) -> bool,
    repo_url: &str,
    window: usize,
) -> Result<RetirePlan, String> {
    let bs = blocks(changelog);
    let versions: Vec<&Block> = bs.iter().filter(|b| b.version.is_some()).collect();
    if versions.len() <= window {
        return Err(format!(
            "nothing to retire: CHANGELOG.md holds {} version sections and the window is {window}",
            versions.len()
        ));
    }
    let last = versions[versions.len() - 1];
    let v = last.version.clone().expect("filtered on it");
    let page_path = history_page(&v).ok_or_else(|| format!("`{v}` has no history page"))?;
    let section = &changelog[last.start..last.end];
    let moved = trim_blank_end(section).to_string();
    let target = expected_target(
        &v,
        &Place::History(page_path.clone()),
        has_record(&v),
        repo_url,
    );
    let definition = target.as_ref().map(|t| format!("[{v}]: {t}\n"));

    // ── the destination ──
    let mut finishing = false;
    let new_page = match page {
        Some(p) => {
            let pbs = blocks(p);
            let there: Vec<&Block> = pbs
                .iter()
                .filter(|b| b.version.as_deref() == Some(v.as_str()))
                .collect();
            if let Some(b) = there.first() {
                let held = trim_blank_end(&p[b.start..b.end]);
                if there.len() > 1 || held != moved {
                    return Err(format!(
                        "refused: {page_path} already holds `## [{v}] — ` and its text is not the text in CHANGELOG.md ({} bytes there, {} here){}; nothing was written",
                        held.len(),
                        moved.len(),
                        if there.len() > 1 {
                            format!(", and it holds it {} times", there.len())
                        } else {
                            String::new()
                        }
                    ));
                }
                if let Some(want) = &target
                    && !definitions(p)
                        .iter()
                        .any(|d| d.label == v && &d.target == want)
                {
                    return Err(format!(
                        "refused: {page_path} already holds the section for {v} but not its definition `[{v}]: {want}`; nothing was written -- add it, or remove the section from the page and run again"
                    ));
                }
                finishing = true;
                p.to_string()
            } else {
                let newest = pbs
                    .iter()
                    .filter_map(|b| b.version.as_deref())
                    .filter_map(|x| crate::release_records::version_key(x).map(|k| (x, k)))
                    .max_by_key(|(_, k)| *k);
                let mine = crate::release_records::version_key(&v);
                if let (Some((x, k)), Some(mine)) = (newest, mine)
                    && k > mine
                {
                    return Err(format!(
                        "refused: {page_path} holds the section for {x}, newer than {v}: the section to retire is the last in CHANGELOG.md and goes on top; nothing was written"
                    ));
                }
                let first = pbs.iter().find(|b| b.version.is_some());
                let mut out = p.to_string();
                // the definition first (it is later in the file), then the section
                if let Some(def) = &definition {
                    let at = definitions(&out).first().map(|d| d.at);
                    match at {
                        Some(at) => out.insert_str(at, def),
                        None => {
                            if !out.ends_with('\n') {
                                out.push('\n');
                            }
                            out.push('\n');
                            out.push_str(def);
                        }
                    }
                }
                let block = format!("{moved}\n\n");
                match first {
                    Some(b) => out.insert_str(b.start, &block),
                    None => {
                        // no version section yet: after the header; before the foot if there is one
                        let at = definitions(&out).first().map(|d| d.at).unwrap_or(out.len());
                        let (head, tail) = out.split_at(at);
                        out = format!(
                            "{}\n\n{moved}\n{}{tail}",
                            trim_blank_end(head),
                            if tail.is_empty() { "" } else { "\n" }
                        );
                    }
                }
                out
            }
        }
        None => {
            let mut out = page_header(&page_path);
            out.push_str(&moved);
            out.push('\n');
            if let Some(def) = &definition {
                out.push('\n');
                out.push_str(def);
            }
            out
        }
    };

    // ── the source, shortened by exactly the section and its definition ──
    let mut new_changelog = changelog.to_string();
    let defs = definitions(changelog);
    let mut removed = last.end - last.start;
    let mut def_range = None;
    for d in defs.iter().filter(|d| d.label == v) {
        let end = changelog[d.at..]
            .find('\n')
            .map(|i| d.at + i + 1)
            .unwrap_or(changelog.len());
        def_range = Some((d.at, end));
    }
    if let Some((a, b)) = def_range {
        new_changelog.replace_range(a..b, "");
        removed += b - a;
    }
    new_changelog.replace_range(last.start..last.end, "");
    if new_changelog.len() + removed != changelog.len() {
        return Err(
            "internal: the shortened file is not the old file minus the section and its definition"
                .into(),
        );
    }
    Ok(RetirePlan {
        version: v,
        page: page_path,
        new_page,
        new_changelog,
        moved,
        created: page.is_none(),
        finishing,
    })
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
        // The blocks tile the text from the first heading to the foot: nothing is in two, and nothing but the foot is in none.
        assert_eq!(b[0].start, CL.find("## [0.2.0]").unwrap());
        assert_eq!(b[0].end, b[1].start);
        assert_eq!(b[1].end, b[2].start);
        assert_eq!(
            b[2].end,
            CL.find("[0.2.0]: releases").unwrap(),
            "the link definitions at the foot belong to no section"
        );
        assert_eq!(body(CL, &b[1]), "body 1\n\n---");
        assert_eq!(body(CL, &b[2]), "See here.");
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

    // ── stage 3 ──

    /// A cycle document's text with the one sentence the checker reads. The tests hold their own text (E-169): a fixture read from the live file
    /// breaks on the tree a cut stands on.
    const CYCLE: &str = "intro\n\n`CHANGELOG.md` holds the **10** most recent version sections; older ones are retired.\n";
    fn cycle(n: usize) -> String {
        CYCLE.replace("**10**", &format!("**{n}**"))
    }

    fn cl_with_defs() -> String {
        "# C\n\n## [0.3.0] — d — t\n\nx\n\n## [0.2.0] — d — t\n\nx\n\n## [0.1.0] — d — t\n\nx\n\n---\n\n## Previous releases\n\nSee history.\n\n---\n\n\
         [0.3.0]: releases/0.3.0.md\n[0.2.0]: releases/0.2.0.md\n"
            .to_string()
    }
    fn recs(vs: &[&str]) -> Vec<String> {
        vs.iter().map(|s| s.to_string()).collect()
    }
    fn judge(cl: &str, hist: &[(String, String)], records: &[&str]) -> Result<Report, Vec<String>> {
        evaluate(&Inputs {
            changelog: cl,
            history: hist,
            records: &recs(records),
            repo_url: "https://example.org/o/r",
            cycle: CYCLE,
        })
    }

    #[test]
    fn every_section_with_a_record_has_its_link_and_one_without_has_none() {
        let r = judge(&cl_with_defs(), &[], &["0.3.0", "0.2.0"]).unwrap();
        assert_eq!(
            (r.sections, r.in_changelog, r.linked, r.unlinked),
            (3, 3, 2, 1)
        );
        // the two figures are derived from the same file: sections and definitions are counted, neither typed
        assert_eq!(definitions(&cl_with_defs()).len(), r.linked);
    }

    #[test]
    fn one_definition_removed_is_red_naming_the_version_and_the_expected_path() {
        let cl = cl_with_defs().replace("[0.2.0]: releases/0.2.0.md\n", "");
        let e = judge(&cl, &[], &["0.3.0", "0.2.0"]).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].contains("0.2.0") && e[0].contains("`[0.2.0]: releases/0.2.0.md` is missing"),
            "{e:?}"
        );
    }

    #[test]
    fn a_definition_at_another_versions_record_is_red_for_a_different_stated_reason() {
        let cl = cl_with_defs().replace("[0.2.0]: releases/0.2.0.md", "[0.2.0]: releases/0.3.0.md");
        let e = judge(&cl, &[], &["0.3.0", "0.2.0"]).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("`[0.2.0]` points at the record of 0.3.0")
                    && p.contains("another version's")),
            "{e:?}"
        );
        let cl = cl_with_defs().replace("[0.2.0]: releases/0.2.0.md", "[0.2.0]: elsewhere.md");
        let e = judge(&cl, &[], &["0.3.0", "0.2.0"]).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p
                    .contains("points at `elsewhere.md`, but its record is `releases/0.2.0.md`")),
            "{e:?}"
        );
    }

    #[test]
    fn no_record_no_link_derived_from_the_record_and_not_from_a_list() {
        // 0.1.0 has no record and gets none; give it one in the tree and the same text is red; give it a definition with none and it is red
        let e = judge(&cl_with_defs(), &[], &["0.3.0", "0.2.0", "0.1.0"]).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("the section for 0.1.0 has a record but no link")),
            "{e:?}"
        );
        let cl = format!("{}[0.1.0]: releases/0.1.0.md\n", cl_with_defs());
        let e = judge(&cl, &[], &["0.3.0", "0.2.0"]).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("`[0.1.0]` is defined but releases/0.1.0.md does not exist")),
            "{e:?}"
        );
    }

    #[test]
    fn a_heading_parse_that_yields_nothing_is_red() {
        let e = judge("# Changelog\n\nnothing here\n", &[], &[]).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("has no `## [<version>] — ` section the reader can parse")),
            "{e:?}"
        );
        // headings that do not parse as versions are not sections either
        let e = judge("## [Unreleased] — x\n\n## [0.5] — y\n", &[], &[]).unwrap_err();
        assert!(e.iter().any(|p| p.contains("can parse")), "{e:?}");
    }

    #[test]
    fn a_history_page_links_by_the_absolute_repository_url() {
        let page = vec![(
            "docs/src/history/changelog-0.0x.md".to_string(),
            "# p\n\n## [0.1.0] — d — t\n\nx\n\n[0.1.0]: https://example.org/o/r/blob/main/releases/0.1.0.md\n".to_string(),
        )];
        let cl = cl_with_defs().replace("## [0.1.0] — d — t\n\nx\n\n---\n\n", "");
        let r = judge(&cl, &page, &["0.3.0", "0.2.0", "0.1.0"]).unwrap();
        assert_eq!((r.sections, r.linked), (3, 3));
        // a relative definition there would not resolve in the book
        let rel = vec![(
            page[0].0.clone(),
            page[0].1.replace("https://example.org/o/r/blob/main/", ""),
        )];
        let e = judge(&cl, &rel, &["0.3.0", "0.2.0", "0.1.0"]).unwrap_err();
        assert!(e.iter().any(|p| p.contains("`[0.1.0]` points at `releases/0.1.0.md`, but its record is `https://example.org/o/r/blob/main/releases/0.1.0.md`")), "{e:?}");
    }

    #[test]
    fn a_definition_inside_a_section_or_for_no_section_is_red() {
        let cl = cl_with_defs()
            .replace(
                "## [0.2.0] — d — t\n\nx\n",
                "## [0.2.0] — d — t\n\n[0.2.0]: releases/0.2.0.md\nx\n",
            )
            .replace("\n[0.2.0]: releases/0.2.0.md\n[0.3", "\n[0.3");
        let e = judge(&cl, &[], &["0.3.0", "0.2.0"]).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("sits inside the section of 0.2.0")),
            "{e:?}"
        );
        let cl = format!("{}[0.9.0]: releases/0.9.0.md\n", cl_with_defs());
        let e = judge(&cl, &[], &["0.3.0", "0.2.0"]).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("defines a version this file has no section for")),
            "{e:?}"
        );
    }

    #[test]
    fn a_definition_in_a_fence_is_not_one() {
        assert_eq!(
            definitions("```\n[0.1.0]: releases/0.1.0.md\n```\n[0.2.0]: releases/0.2.0.md\n").len(),
            1
        );
        assert!(definitions("see [0.1.0]: not at line start\n[x]: has spaces in it\n").is_empty());
    }

    // ── stage 4 ──

    fn judge_n(
        n: usize,
        cl: &str,
        hist: &[(String, String)],
        records: &[&str],
    ) -> Result<Report, Vec<String>> {
        let c = cycle(n);
        evaluate(&Inputs {
            changelog: cl,
            history: hist,
            records: &recs(records),
            repo_url: "https://example.org/o/r",
            cycle: &c,
        })
    }

    #[test]
    fn the_window_is_read_from_the_sentence_and_nowhere_else() {
        assert_eq!(window(CYCLE), Ok(10));
        assert_eq!(window(&cycle(3)), Ok(3));
        // missing: red, no default
        let e = window("`CHANGELOG.md` holds the ten most recent version sections").unwrap_err();
        assert!(
            e.contains("must state the window once") && e.contains("found it 0 times"),
            "{e}"
        );
        // twice: two figures
        let e = window(&format!("{CYCLE}\n{CYCLE}")).unwrap_err();
        assert!(e.contains("found it 2 times"), "{e}");
        // not a number / zero / the closing words changed
        assert!(
            window("`CHANGELOG.md` holds the **many** most recent version sections")
                .unwrap_err()
                .contains("digits only")
        );
        assert!(
            window(&cycle(0))
                .unwrap_err()
                .contains("not a positive integer")
        );
        assert!(
            window("`CHANGELOG.md` holds the **10** newest sections")
                .unwrap_err()
                .contains("digits only")
        );
    }

    #[test]
    fn the_sentence_missing_or_unreadable_is_a_red_gate_with_no_default() {
        let c = "no sentence here\n";
        let e = evaluate(&Inputs {
            changelog: &cl_with_defs(),
            history: &[],
            records: &recs(&["0.3.0", "0.2.0"]),
            repo_url: "u",
            cycle: c,
        })
        .unwrap_err();
        assert!(
            e.iter().any(|p| p.contains("must state the window once")),
            "{e:?}"
        );
    }

    #[test]
    fn a_section_older_than_the_window_is_red_naming_the_version_the_page_and_the_command() {
        // N = 3, three sections: green. N = 2, same file: the oldest is beyond the window.
        assert!(judge_n(3, &cl_with_defs(), &[], &["0.3.0", "0.2.0"]).is_ok());
        let e = judge_n(2, &cl_with_defs(), &[], &["0.3.0", "0.2.0"]).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].contains("the section for 0.1.0 is older than the window")
                && e[0].contains("docs/src/history/changelog-0.0x.md")
                && e[0].contains("cargo xtask changelog retire"),
            "{e:?}"
        );
        // N = 1: two are beyond it, each named
        let e = judge_n(1, &cl_with_defs(), &[], &["0.3.0", "0.2.0"]).unwrap_err();
        assert!(
            e.iter().any(|p| p.contains("0.2.0 is older"))
                && e.iter().any(|p| p.contains("0.1.0 is older")),
            "{e:?}"
        );
    }

    #[test]
    fn an_eleventh_section_is_red_before_any_record_exists() {
        // ten sections 0.20.0..0.11.0 with no records at all, then an eleventh on top
        let mut cl = String::from("# C\n\n");
        for m in (11..=21).rev() {
            cl.push_str(&format!("## [0.{m}.0] — t\n\nx\n\n"));
        }
        cl.push_str("---\n\n## Previous releases\n\nsee history\n");
        let e = judge_n(10, &cl, &[], &[]).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].contains("the section for 0.11.0 is older than the window")
                && e[0].contains("cargo xtask changelog retire"),
            "{e:?}"
        );
        let ten = cl.replace("## [0.21.0] — t\n\nx\n\n", "");
        assert!(judge_n(10, &ten, &[], &[]).is_ok());
    }

    #[test]
    fn a_retired_section_newer_than_one_left_is_red() {
        let page = vec![(
            "docs/src/history/changelog-0.0x.md".to_string(),
            "## [0.5.0] — t\n\nx\n".to_string(),
        )];
        let e = judge_n(
            10,
            &cl_with_defs().replace("## [0.1.0] — d — t\n\nx\n\n---\n\n", ""),
            &page,
            &["0.3.0", "0.2.0"],
        )
        .unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("holds the section for 0.5.0, which is newer than 0.2.0")),
            "{e:?}"
        );
    }

    // ── stage 5 ──

    const REPO: &str = "https://example.org/o/r";
    fn big() -> String {
        "# Changelog\n\nintro\n\n---\n\n## [0.3.0] — d — t\n\nbody three\n\n---\n\n## [0.2.0] — d — t\n\nbody two\n\n**bold**\n\n---\n\n## [0.1.0] — d — t\n\nbody one\n\n---\n\n\
         ## Previous releases\n\nSee history.\n\n---\n\n[0.3.0]: releases/0.3.0.md\n[0.2.0]: releases/0.2.0.md\n[0.1.0]: releases/0.1.0.md\n"
            .to_string()
    }
    fn all(_: &str) -> bool {
        true
    }
    fn none_(_: &str) -> bool {
        false
    }

    #[test]
    fn retiring_moves_the_last_section_and_its_definition_and_takes_nothing_from_the_closing_matter()
     {
        let cl = big();
        let p = plan_retire(&cl, None, &all, REPO, 2).unwrap();
        assert_eq!(
            (p.version.as_str(), p.page.as_str()),
            ("0.1.0", "docs/src/history/changelog-0.0x.md")
        );
        assert_eq!(p.moved, "## [0.1.0] — d — t\n\nbody one\n\n---");
        // the source is the old file minus exactly the section and its definition line
        let expect = cl
            .replace("## [0.1.0] — d — t\n\nbody one\n\n---\n\n", "")
            .replace("[0.1.0]: releases/0.1.0.md\n", "");
        assert_eq!(p.new_changelog, expect);
        assert!(
            p.new_changelog
                .contains("## Previous releases\n\nSee history.\n\n---\n")
        );
        // the page: header, the text byte for byte, an absolute definition
        assert!(
            p.new_page
                .starts_with("# CHANGELOG — 0.0x\n\n**Status:** Historical")
        );
        assert!(
            p.new_page
                .contains("\n## [0.1.0] — d — t\n\nbody one\n\n---\n")
        );
        assert!(
            p.new_page
                .ends_with("\n[0.1.0]: https://example.org/o/r/blob/main/releases/0.1.0.md\n")
        );
        // and what it makes is what the gate accepts
        let page = (p.page.clone(), p.new_page.clone());
        let c = cycle(2);
        let r = evaluate(&Inputs {
            changelog: &p.new_changelog,
            history: &[page],
            records: &recs(&["0.3.0", "0.2.0", "0.1.0"]),
            repo_url: REPO,
            cycle: &c,
        });
        assert!(r.is_ok(), "{r:?}");
    }

    #[test]
    fn a_version_with_no_record_is_moved_without_a_definition() {
        let cl = big().replace("[0.1.0]: releases/0.1.0.md\n", "");
        let p = plan_retire(&cl, None, &none_, REPO, 2).unwrap();
        assert!(!p.new_page.contains("[0.1.0]:"));
        assert!(p.new_page.ends_with("body one\n\n---\n"));
        assert_eq!(
            p.new_changelog,
            cl.replace("## [0.1.0] — d — t\n\nbody one\n\n---\n\n", "")
        );
    }

    #[test]
    fn the_next_section_goes_on_top_of_the_page_with_its_definition_on_top_of_the_foot() {
        let first = plan_retire(&big(), None, &all, REPO, 2).unwrap();
        let second =
            plan_retire(&first.new_changelog, Some(&first.new_page), &all, REPO, 1).unwrap();
        assert_eq!(second.version, "0.2.0");
        let i2 = second.new_page.find("## [0.2.0]").unwrap();
        let i1 = second.new_page.find("## [0.1.0]").unwrap();
        assert!(i2 < i1, "newest first");
        let d2 = second.new_page.find("[0.2.0]: https").unwrap();
        let d1 = second.new_page.find("[0.1.0]: https").unwrap();
        assert!(i1 < d2 && d2 < d1, "definitions at the foot, newest first");
        assert!(second.moved.contains("body two\n\n**bold**"));
        // the text on the page is the text that was in the file, byte for byte -- in the page the command made, and in the one it added to
        assert!(
            first.new_page.contains(&format!("{}\n", first.moved)),
            "created page holds the moved text"
        );
        assert!(
            second.new_page.contains(&format!("{}\n\n", second.moved)),
            "the added section is the moved text, byte for byte"
        );
        assert!(
            second.new_page.contains(&format!("{}\n", first.moved)),
            "and the section already there is not touched"
        );
        let c = cycle(1);
        let r = evaluate(&Inputs {
            changelog: &second.new_changelog,
            history: &[(second.page.clone(), second.new_page.clone())],
            records: &recs(&["0.3.0", "0.2.0", "0.1.0"]),
            repo_url: REPO,
            cycle: &c,
        });
        assert!(r.is_ok(), "{r:?}");
    }

    #[test]
    fn it_refuses_when_the_destination_holds_that_version_with_different_text() {
        let first = plan_retire(&big(), None, &all, REPO, 2).unwrap();
        let altered = first.new_page.replace("body one", "body 0ne");
        let e = plan_retire(&big(), Some(&altered), &all, REPO, 2).unwrap_err();
        assert!(
            e.contains("already holds `## [0.1.0] — `") && e.contains("nothing was written"),
            "{e}"
        );
    }

    #[test]
    fn a_re_run_after_an_interruption_between_the_two_writes_finishes_the_move() {
        // the first write happened (the page holds the section), the second did not (the source still does)
        let first = plan_retire(&big(), None, &all, REPO, 2).unwrap();
        let again = plan_retire(&big(), Some(&first.new_page), &all, REPO, 2).unwrap();
        assert!(again.finishing);
        assert_eq!(
            again.new_page, first.new_page,
            "the page is not touched again"
        );
        assert_eq!(again.new_changelog, first.new_changelog);
        // ... but a page that holds the text and not the definition is said so, not guessed at
        let no_def = first.new_page.replace(
            "[0.1.0]: https://example.org/o/r/blob/main/releases/0.1.0.md\n",
            "",
        );
        let e = plan_retire(&big(), Some(&no_def), &all, REPO, 2).unwrap_err();
        assert!(e.contains("but not its definition `[0.1.0]: https://example.org/o/r/blob/main/releases/0.1.0.md`"), "{e}");
    }

    #[test]
    fn it_refuses_inside_the_window_and_when_the_page_has_newer_sections() {
        let e = plan_retire(&big(), None, &all, REPO, 3).unwrap_err();
        assert!(
            e.contains("nothing to retire") && e.contains("window is 3"),
            "{e}"
        );
        let page = "# p\n\n## [0.9.0] — t\n\nx\n".to_string();
        let e = plan_retire(&big(), Some(&page), &all, REPO, 2).unwrap_err();
        assert!(
            e.contains("holds the section for 0.9.0, newer than 0.1.0"),
            "{e}"
        );
    }

    /// `release-records` looks up only versions that have a record, so a version without one is this subcheck's to place.
    #[test]
    fn a_section_with_no_record_in_two_places_or_on_another_versions_page_is_red() {
        let cl = "## [0.30.0] — t\n\nx\n";
        let old = |p: &str| {
            (
                format!("{HISTORY_DIR}/{p}"),
                "## [0.20.1] — t\n\nold\n".to_string(),
            )
        };
        assert!(judge(cl, &[old("changelog-0.2x.md")], &[]).is_ok());
        let e = judge(cl, &[old("changelog-0.1x.md")], &[]).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("0.20.1") && p.contains("which is not its page")),
            "{e:?}"
        );
        let e = judge(
            cl,
            &[old("changelog-0.1x.md"), old("changelog-0.2x.md")],
            &[],
        )
        .unwrap_err();
        assert_eq!(
            e.iter().filter(|p| p.contains("is in 2 places")).count(),
            1,
            "said once: {e:?}"
        );
    }

    #[test]
    fn sections_out_of_order_on_a_page_or_in_the_file_are_red() {
        let swapped = big().replacen("## [0.3.0]", "## [0.0.5]", 1);
        let e = judge(&swapped, &[], &["0.3.0", "0.2.0", "0.1.0"]).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("the section for 0.0.5 comes before the section for 0.2.0")),
            "{e:?}"
        );
    }
}
