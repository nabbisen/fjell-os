//! RFC-0.57-011 D1 and D2: **what must be true is written down with its words, and the words cannot change unseen.**
//!
//! The book holds every requirement, invariant, non-goal and design rule. It held them because one person read everything once: a rule disappeared when
//! a page was rewritten (328 of them, unnoticed for seven months), a requirement was reworded until it fitted the code, an invariant lost a word. This
//! module makes each of those a failing check, **by name**, like the ABI snapshot does for the interface.
//!
//! ## What is an entry (D2): derived from the pages, not listed here
//!
//! Every page whose verdict is `normative` is scanned. An **entry** is
//!
//! * a **heading** that starts with an identifier (`#### FR-KRN-001: …`, `## N3 — …`): its text is the heading and what follows it, up to the next heading of the
//!   same or a higher level, *less* what belongs to an entry inside it (an identifier cannot be counted in two places);
//! * a **numbered section** (`### 2.4 …`, `## 5. …`): `§2.4`, `§5`, with its own text in the same sense;
//! * a **row of a table** whose first cell starts with an identifier (`MM-PHY-001`, `I2`, `S4`, `**N21**`): what the first cell says after the number, and
//!   each cell of a column that is not about *today*, with the title of its column; a first cell with a range (`X-001 to X-005`) is five entries with one text;
//! * on the direction page ([`DIRECTION_PAGE`], because half of what it says has no number) and on **any page on which nothing is numbered**, each section
//!   under its heading (`<page> § <heading>`), with what the identified rows and the tables' scaffolding do not cover. *Today* is free there: a paragraph
//!   that begins with `*Today:*`, and a section whose heading says *today*.
//!
//! **No page is excused.** A page whose verdict is `normative` and that has neither a number nor a section fails. HTML outside code is refused except
//! `<a id="…">`, `</a>` and `<br>` (a `<del>` or a comment can hide words).
//!
//! ## What is a word (D1)
//!
//! White space, line breaks, emphasis (`*`, and `_` at the edge of a word), the target of a link and a hyphen-or-asterisk list mark are not words. **Strike-through is**:
//! it takes back what it covers. The digest is SHA-256 of the text so read; the snapshot holds the digest and not the text (*a second copy of the
//! text would be a second home for it*).
//!
//! ## The snapshot, and who may write it
//!
//! The check only reads `docs/normative-snapshot.toml`. `cargo xtask normative-accept --decision <D> <ID>…` writes the entries it is given and no others
//! ([`accept`]). The first file was written by another way, which is gone; its entries carry `first = true`, and a seal over every entry with all its fields shows a change
//! by hand. **What a seal cannot do:** someone who edits the seal together with the entry has gone round the command on purpose; the diff
//! of the file is what a reviewer reads, and it shows that.

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

/// The snapshot, relative to the root of the repository.
pub const SNAPSHOT: &str = "docs/normative-snapshot.toml";
/// The decision word the first file may use, and nothing after it.
pub const FOUNDING: &str = "founding";
/// The direction page is read by its sections although it has numbers (its rows), because half of what it says has none. Every other page is read by its
/// sections when nothing on it is numbered ([`scan`]); there is no list of pages, and no page is excused.
pub const DIRECTION_PAGE: &str = "identity/v1-direction.md";
/// A line that says when a page was read against the tree: a stamp is not a word of what must be true.
const STAMP_PREFIX: &str = "**Read against the tree at:**";
/// A column whose header has one of these words (in lower case) says how things stand, and changes freely; it is not part of the words of an entry.
/// **A column whose header is on no list counts as words**: a new column is guarded until somebody decides otherwise, so this list fails safe.
const FREE_COLUMNS: &[&str] = &[
    "today",
    "held by",
    "what is there",
    "where it stands",
    "what holds",
    "what is missing",
    "in the plan",
    "what notices",
];

/// One statement of what must be true, as found on a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    /// Path under `docs/src`.
    pub page: String,
    /// 1-based line of the heading or the row.
    pub line: usize,
    pub kind: Kind,
    /// SHA-256 (hex) of the words.
    pub digest: String,
    /// Whether the words contain a strike-through (`~~`): said in the message, because it is a way of taking a statement back.
    pub struck: bool,
}

/// How an identifier was found; the printed count is by kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Heading,
    NumberedSection,
    TableRow,
    /// A section of a page that is read by its sections, under its heading.
    Section,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Heading => "heading",
            Kind::NumberedSection => "numbered section",
            Kind::TableRow => "table row",
            Kind::Section => "section of a page read by its sections",
        }
    }
}

/// A row of a table whose first cell starts with an identifier: what the status judgement needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub ids: Vec<String>,
    pub page: String,
    pub line: usize,
    /// The header cells of its table, trimmed.
    pub header: Vec<String>,
    /// The cells of the row as written (Markdown), trimmed.
    pub cells: Vec<String>,
}

/// What one page holds.
#[derive(Debug, Default)]
pub struct Scanned {
    pub entries: Vec<Entry>,
    pub rows: Vec<Row>,
    /// Non-blank lines under no entry (the title, the status line and the text outside every identifier).
    pub uncovered: usize,
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// Reading a page
// ---------------------------------------------------------------------------------------------------------------------------------------

/// An identifier at the start of `s`, and the rest after it. `FR-KRN-001`, `MM-PHY-001`, `N21`, `I2`. An identifier followed by a comma is one of
/// several in a heading and is not taken (`N21, N22, N23`: the rows have them).
pub fn id_prefix(s: &str) -> Option<(String, &str)> {
    let run: String = s
        .chars()
        .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '-')
        .collect();
    let first = run.chars().next()?;
    if !first.is_ascii_uppercase() {
        return None;
    }
    let rest_of = |n: usize| &s[n..];
    // Long: segments of capitals and digits, the last of exactly three digits (`FR-KRN-001`, `K-M8-001`).
    let segments: Vec<&str> = run.split('-').collect();
    if segments.len() >= 2 {
        let last = segments[segments.len() - 1];
        let body_ok = segments[..segments.len() - 1].iter().all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        });
        if body_ok && last.len() == 3 && last.chars().all(|c| c.is_ascii_digit()) {
            return Some((run.clone(), rest_of(run.len())));
        }
        // `AUD-013-` or `X-001-002`: not an identifier.
        return None;
    }
    // Short: one capital and one to three digits (`N21`, `I2`), not followed by a letter, a digit or a hyphen.
    let digits = run.len() - 1;
    if (1..=3).contains(&digits) && run[1..].chars().all(|c| c.is_ascii_digit()) {
        let rest = rest_of(run.len());
        if !rest.starts_with(|c: char| c.is_alphanumeric() || c == '-' || c == '_') {
            return Some((run.clone(), rest));
        }
    }
    None
}

/// The identifiers a first cell names: the first one, and the rest of a range (`X-001 to X-005`). A cell that starts with no identifier names none;
/// a later number (`(LEASE-INV-001; founding LEASE-002)`) is never a name of this row.
pub fn ids_of_cell(cell: &str) -> Vec<String> {
    let plain = strip_cell(cell);
    let Some((first, rest)) = id_prefix(&plain) else {
        return Vec::new();
    };
    if let Some(after_to) = rest.strip_prefix(" to ") {
        if let Some((last, _)) = id_prefix(after_to) {
            if let (Some((p1, n1)), Some((p2, n2))) =
                (first.rsplit_once('-'), last.rsplit_once('-'))
            {
                if p1 == p2 {
                    if let (Ok(a), Ok(b)) = (n1.parse::<u32>(), n2.parse::<u32>()) {
                        if a < b {
                            return (a..=b).map(|n| format!("{p1}-{n:03}")).collect();
                        }
                    }
                }
            }
        }
    }
    vec![first]
}

/// A cell with what is not its words taken off the front: HTML anchors, emphasis, code marks.
fn strip_cell(cell: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in cell.trim().chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if in_tag => {}
            '*' | '`' => {}
            _ => out.push(c),
        }
    }
    out.trim().to_string()
}

/// `§2.4`, `§5`: the identifier of a numbered heading, if the text starts with a section number.
fn section_id(heading: &str) -> Option<String> {
    let number: String = heading
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    if number.is_empty() || !number.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let rest = &heading[number.len()..];
    if !rest.starts_with(' ') {
        return None;
    }
    let number = number.trim_end_matches('.');
    if number.is_empty() || number.contains("..") {
        return None;
    }
    Some(format!("§{number}"))
}

/// The cells of a table row, split at the bars that are not escaped (`\|`), trimmed, with `\|` made `|`.
pub fn cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'|') {
            cur.push('|');
            chars.next();
        } else if c == '|' {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn is_separator(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) && t.contains('-')
}

/// A table of a page: the line of its header (0-based), its header, and its rows as `(0-based line, cells)`.
#[derive(Debug, Clone)]
pub struct Table {
    pub header_line: usize,
    pub header: Vec<String>,
    pub rows: Vec<(usize, Vec<String>)>,
}

/// The tables of a page outside code fences: a run of lines that start with `|`, a separator below the first.
pub fn tables(text: &str) -> Vec<Table> {
    let lines: Vec<&str> = text.lines().collect();
    let fenced = fenced_lines(&lines);
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if fenced[i] || !lines[i].trim_start().starts_with('|') {
            i += 1;
            continue;
        }
        let start = i;
        while i < lines.len() && !fenced[i] && lines[i].trim_start().starts_with('|') {
            i += 1;
        }
        // A table needs its separator as the second line; a run without one is not read as a table (it has no header to name its columns).
        if i - start >= 2 && is_separator(lines[start + 1]) {
            out.push(Table {
                header_line: start,
                header: cells(lines[start]),
                rows: (start + 2..i).map(|k| (k, cells(lines[k]))).collect(),
            });
        }
    }
    out
}

/// For each line: is it inside a fenced code block, or a fence line.
fn fenced_lines(lines: &[&str]) -> Vec<bool> {
    let mut out = vec![false; lines.len()];
    let mut open: Option<(char, usize)> = None;
    for (i, l) in lines.iter().enumerate() {
        match (open, crate::book_anchors::fence_marker(l)) {
            (None, Some((c, run, _))) => {
                open = Some((c, run));
                out[i] = true;
            }
            (Some((oc, orun)), Some((c, run, rest)))
                if c == oc && run >= orun && rest.trim().is_empty() =>
            {
                open = None;
                out[i] = true;
            }
            (Some(_), _) => out[i] = true,
            _ => {}
        }
    }
    out
}

struct Head {
    line: usize,
    level: usize,
    text: String,
}

fn headings(lines: &[&str], fenced: &[bool]) -> Vec<Head> {
    lines
        .iter()
        .enumerate()
        .filter(|(i, _)| !fenced[*i])
        .filter_map(|(i, l)| {
            let text = crate::book_anchors::atx_heading(l)?;
            let t = l.trim_start();
            let level = t.chars().take_while(|&c| c == '#').count();
            Some(Head {
                line: i,
                level,
                text: text.to_string(),
            })
        })
        .collect()
}

/// The words of a row: what its first cell says **after the number** (`(withdrawn, optional)`, the older names of the rule), and each guarded cell
/// **with the title of its column**: a rule whose column *What must be true* is retitled *What would be good* is a rule whose words changed.
fn row_words(first: &str, header: &[String], cells: &[String]) -> String {
    let plain = strip_cell(first);
    let after = id_prefix(&plain).map_or("", |(_, rest)| rest);
    let mut parts = vec![after.trim().to_string()];
    for (i, c) in cells.iter().enumerate().skip(1) {
        let title = header.get(i).map_or("", String::as_str);
        if is_free_column(title) {
            continue;
        }
        parts.push(format!("{title}: {c}"));
    }
    parts.join(" | ")
}

/// Whether a column of this header says how things stand today, and is not words (see [`FREE_COLUMNS`]).
fn is_free_column(header: &str) -> bool {
    let h = header.to_lowercase();
    FREE_COLUMNS.iter().any(|w| h.contains(w))
}

/// Scan one page (`page` is its path under `docs/src`).
///
/// A page is read by its **numbers**: the headings, numbered sections and rows that [`id_prefix`] and [`section_id`] find. The direction page is read by its
/// **sections** too, and so is any page on which nothing is numbered: each section (a heading of level 1 or 2, up to the next one) is an entry, named
/// `<page> § <heading>`. *Today* is free there, as the *Today* column is in a table: a paragraph that begins with `*Today:*`, and a section whose heading has
/// the word. **No page is excused**: a page that has neither a number nor a section fails.
pub fn scan(page: &str, text: &str) -> Result<Scanned, Vec<String>> {
    let by_numbers = scan_with(page, text, page == DIRECTION_PAGE)?;
    if !by_numbers.entries.is_empty() || page == DIRECTION_PAGE {
        return Ok(by_numbers);
    }
    let by_sections = scan_with(page, text, true)?;
    if by_sections.entries.is_empty() {
        return Err(vec![format!(
            "{page} has the verdict `normative` and nothing on it is numbered, and it has no section: the check has nothing to hold its words by"
        )]);
    }
    Ok(by_sections)
}

/// The page name of a section's identifier: the file name, and for a `README` the folder too, so that two pages never give one identifier.
fn stem_of(page: &str) -> String {
    let name = page.rsplit('/').next().unwrap_or(page);
    let stem = name.trim_end_matches(".md");
    if stem == "README" {
        page.trim_end_matches(".md").to_string()
    } else {
        stem.to_string()
    }
}

/// Whether the text of a heading has the word *today*.
fn heading_says_today(h: &str) -> bool {
    h.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "today")
}

/// Whether a line begins a paragraph that says how things stand today: `*Today:*`.
fn begins_today(line: &str) -> bool {
    line.trim_start()
        .trim_start_matches(['*', '_'])
        .starts_with("Today:")
        && line.trim_start().starts_with(['*', '_'])
}

/// HTML on a normative page, outside code: **a list of what is allowed**, and not of what is refused. `<a id="…">`, `</a>` and `<br>` are read (the
/// words are the same with or without them); anything else, and every comment, can hide words and fails, with the page and the line.
fn html_problems(page: &str, lines: &[&str], fenced: &[bool]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, raw) in lines.iter().enumerate() {
        if fenced[i] {
            continue;
        }
        let line = without_code_spans(raw);
        let chars: Vec<char> = line.chars().collect();
        let mut j = 0;
        while j < chars.len() {
            let tag_start = chars[j] == '<'
                && chars
                    .get(j + 1)
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == '/' || *c == '!');
            if !tag_start {
                j += 1;
                continue;
            }
            let end = chars[j..].iter().position(|&c| c == '>').map(|p| j + p);
            let tag: String = chars[j..end.map_or(chars.len(), |e| e + 1)]
                .iter()
                .collect();
            if end.is_none() || !allowed_tag(&tag) {
                out.push(format!(
                    "{page}:{}: `{}` is HTML that a normative page does not allow: only `<a id=\"…\">`, `</a>` and `<br>` are read, and anything else (a `<del>`, a comment) can hide words",
                    i + 1,
                    tag.chars().take(40).collect::<String>()
                ));
            }
            j = end.map_or(chars.len(), |e| e + 1);
        }
    }
    out
}

fn allowed_tag(tag: &str) -> bool {
    if matches!(tag, "</a>" | "<br>" | "<br/>" | "<br />") {
        return true;
    }
    // `<a id="…">`: one attribute, and it is `id`.
    tag.strip_prefix("<a id=\"")
        .and_then(|r| r.strip_suffix("\">"))
        .is_some_and(|v| !v.contains(['"', '<', '>']))
}

/// A line with its code spans taken out (their content is code, and is read as it is).
fn without_code_spans(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '`' {
            let run = chars[i..].iter().take_while(|&&c| c == '`').count();
            let mut j = i + run;
            let mut close = None;
            while j < chars.len() {
                if chars[j] == '`' {
                    let r = chars[j..].iter().take_while(|&&c| c == '`').count();
                    if r == run {
                        close = Some(j + run);
                        break;
                    }
                    j += r;
                } else {
                    j += 1;
                }
            }
            match close {
                Some(c) => i = c,
                None => {
                    i += run;
                }
            }
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn scan_with(page: &str, text: &str, sectioned: bool) -> Result<Scanned, Vec<String>> {
    let lines: Vec<&str> = text.lines().collect();
    let fenced = fenced_lines(&lines);
    let heads = headings(&lines, &fenced);
    let mut problems = html_problems(page, &lines, &fenced);

    struct Pending {
        id: String,
        kind: Kind,
        line: usize,
        /// `Some(cells)` for a row, whose text is those cells; `None` for a span of lines.
        row_text: Option<String>,
    }
    let mut pending: Vec<Pending> = Vec::new();
    // Which pending entry owns a line: the innermost one.
    let mut owner: Vec<Option<usize>> = vec![None; lines.len()];

    // Headings: an identifier, or a section number.
    for (k, h) in heads.iter().enumerate() {
        let (id, kind) = if let Some((id, rest)) = id_prefix(&h.text) {
            if rest.starts_with(',') {
                continue;
            }
            (id, Kind::Heading)
        } else if let Some(id) = section_id(&h.text) {
            (id, Kind::NumberedSection)
        } else {
            continue;
        };
        let end = heads[k + 1..]
            .iter()
            .find(|n| n.level <= h.level)
            .map_or(lines.len(), |n| n.line);
        let idx = pending.len();
        pending.push(Pending {
            id,
            kind,
            line: h.line,
            row_text: None,
        });
        for o in owner.iter_mut().take(end).skip(h.line) {
            *o = Some(idx);
        }
    }

    // Sections of a page read by its sections: where no other entry has the line. *Today* is free.
    let mut free: BTreeSet<usize> = BTreeSet::new();
    if sectioned {
        let stem = stem_of(page);
        for (i, l) in lines.iter().enumerate() {
            if !fenced[i] && begins_today(l) {
                let mut k = i;
                while k < lines.len() && !lines[k].trim().is_empty() {
                    free.insert(k);
                    k += 1;
                }
            }
        }
        for (k, h) in heads.iter().enumerate().filter(|(_, h)| h.level <= 2) {
            let end = heads[k + 1..]
                .iter()
                .find(|n| n.level <= 2)
                .map_or(lines.len(), |n| n.line);
            if heading_says_today(&h.text) {
                free.extend(h.line..end);
                continue;
            }
            let idx = pending.len();
            pending.push(Pending {
                id: format!("{stem} § {}", h.text),
                kind: Kind::Section,
                line: h.line,
                row_text: None,
            });
            for (l, o) in owner.iter_mut().enumerate().take(end).skip(h.line) {
                if o.is_none() && !free.contains(&l) {
                    *o = Some(idx);
                }
            }
        }
    }

    // Rows of tables; a table with an identified row has its header and separator taken out of every text (they are scaffolding).
    let mut rows = Vec::new();
    let mut scaffold: BTreeSet<usize> = BTreeSet::new();
    for t in tables(text) {
        let mut any = false;
        for (line, cs) in &t.rows {
            let Some(first) = cs.first() else { continue };
            let ids = ids_of_cell(first);
            if ids.is_empty() {
                continue;
            }
            any = true;
            let row_text = row_words(first, &t.header, cs);
            for id in &ids {
                let idx = pending.len();
                pending.push(Pending {
                    id: id.clone(),
                    kind: Kind::TableRow,
                    line: *line,
                    row_text: Some(row_text.clone()),
                });
                owner[*line] = Some(idx);
            }
            rows.push(Row {
                ids,
                page: page.to_string(),
                line: *line + 1,
                header: t.header.clone(),
                cells: cs.clone(),
            });
        }
        if any {
            scaffold.insert(t.header_line);
            scaffold.insert(t.header_line + 1);
        }
    }
    for &l in &scaffold {
        owner[l] = None;
    }
    // The stamp is not words.
    for (i, l) in lines.iter().enumerate() {
        if l.trim_start().starts_with(STAMP_PREFIX) {
            owner[i] = None;
        }
    }

    // Each entry's words.
    let mut by_owner: Vec<Vec<&str>> = vec![Vec::new(); pending.len()];
    for (i, o) in owner.iter().enumerate() {
        if let Some(idx) = o {
            if pending[*idx].row_text.is_none() && !is_separator(lines[i]) {
                by_owner[*idx].push(lines[i]);
            }
        }
    }
    let mut entries = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (idx, p) in pending.iter().enumerate() {
        let words = match &p.row_text {
            Some(t) => normalise(t),
            None => normalise(&by_owner[idx].join("\n")),
        };
        if let Some(first) = seen.insert(p.id.clone(), p.line + 1) {
            problems.push(format!(
                "{page}:{}: `{}` is an identifier of another statement too, at line {first}: an identifier names one statement",
                p.line + 1,
                p.id
            ));
            continue;
        }
        entries.push(Entry {
            id: p.id.clone(),
            page: page.to_string(),
            line: p.line + 1,
            kind: p.kind,
            digest: digest(&words),
            struck: words.contains("~~"),
        });
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let uncovered = lines
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            !l.trim().is_empty()
                && owner[*i].is_none()
                && !free.contains(i)
                && !scaffold.contains(i)
                && !l.trim_start().starts_with("**Status")
                && !l.trim_start().starts_with(STAMP_PREFIX)
                && !fenced[*i]
                && !heads.iter().any(|h| h.line == *i && h.level == 1)
        })
        .count();
    Ok(Scanned {
        entries,
        rows,
        uncovered,
    })
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// Words
// ---------------------------------------------------------------------------------------------------------------------------------------

/// The words of `src`, Markdown taken off: what [`digest`] is made of.
///
/// Off: heading marks, quote marks, list marks, table separator lines, HTML tags (`<a id="n21"></a>`), the target of a link (`[text](target)` is `text`),
/// `*`, `_` at the edge of a word, and all white space (runs become one space). **Kept:** code (inside a code span everything, backticks included),
/// `~~`, and every other character: a changed number, a dropped *initially* or a new *not* is a changed word.
pub fn normalise(src: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for raw in src.lines() {
        if is_separator(raw) {
            continue;
        }
        let mut l = raw.trim();
        while let Some(r) = l.strip_prefix('>') {
            l = r.trim_start();
        }
        let hashes = l.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) && l[hashes..].starts_with(' ') {
            l = l[hashes..].trim_start();
        }
        for mark in ["- ", "* ", "+ "] {
            if let Some(r) = l.strip_prefix(mark) {
                l = r.trim_start();
                break;
            }
        }
        lines.push(inline(l));
    }
    lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn inline(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '`' => {
                let run = chars[i..].iter().take_while(|&&x| x == '`').count();
                let mut j = i + run;
                let mut close = None;
                while j < chars.len() {
                    if chars[j] == '`' {
                        let r = chars[j..].iter().take_while(|&&x| x == '`').count();
                        if r == run {
                            close = Some(j);
                            break;
                        }
                        j += r;
                    } else {
                        j += 1;
                    }
                }
                let end = close.map_or(i + run, |c| c + run);
                out.extend(&chars[i..end]);
                i = end;
            }
            '[' => {
                // `[text](target)` and `![alt](target)`: the text; the target is not words.
                if let Some(close) = matching(&chars, i, '[', ']') {
                    if chars.get(close + 1) == Some(&'(') {
                        if let Some(end) = matching(&chars, close + 1, '(', ')') {
                            let label: String = chars[i + 1..close].iter().collect();
                            out.push_str(&inline(&label));
                            i = end + 1;
                            continue;
                        }
                    }
                }
                out.push('[');
                i += 1;
            }
            '!' if chars.get(i + 1) == Some(&'[') => i += 1,
            '<' => {
                let end = chars[i + 1..]
                    .iter()
                    .position(|&x| x == '>')
                    .map(|p| i + 1 + p);
                let tag = chars
                    .get(i + 1)
                    .is_some_and(|n| n.is_ascii_alphabetic() || *n == '/');
                match (end, tag) {
                    (Some(e), true) => {
                        let name: String = chars[i + 1..e]
                            .iter()
                            .take_while(|c| c.is_ascii_alphabetic() || **c == '/')
                            .collect();
                        if name == "br" {
                            out.push(' ');
                        }
                        i = e + 1;
                    }
                    _ => {
                        out.push('<');
                        i += 1;
                    }
                }
            }
            '*' => i += 1,
            '_' => {
                let prev = i.checked_sub(1).map(|p| chars[p]);
                let next = chars.get(i + 1).copied();
                let opening = !prev.is_some_and(|p| p.is_alphanumeric())
                    && next.is_some_and(|n| !n.is_whitespace());
                let closing = !next.is_some_and(|n| n.is_alphanumeric())
                    && prev.is_some_and(|p| !p.is_whitespace());
                if !(opening || closing) {
                    out.push('_');
                }
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

fn matching(chars: &[char], open: usize, o: char, c: char) -> Option<usize> {
    let mut depth = 0usize;
    for (j, &x) in chars.iter().enumerate().skip(open) {
        if x == o {
            depth += 1;
        } else if x == c {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(j);
            }
        }
    }
    None
}

/// SHA-256 of the words, as 64 lower-case hex digits.
pub fn digest(words: &str) -> String {
    let mut h = Sha256::new();
    h.update(words.as_bytes());
    format!("{:x}", h.finalize())
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The population of a tree
// ---------------------------------------------------------------------------------------------------------------------------------------

/// Every entry of the pages, and how many each page gave.
#[derive(Debug, Default)]
pub struct Population {
    pub entries: Vec<Entry>,
    pub rows: Vec<Row>,
    /// `(page, entries, by kind, lines under no entry)`, in path order.
    pub per_page: Vec<(String, usize, BTreeMap<Kind, usize>, usize)>,
}

/// Scan every page in `normative` (paths under `docs/src`, from the verdict list) that is in `pages`. A normative page with no row in `pages` is an error of its
/// own, and so is an identifier used on two pages. **No page is excused**: one that gives no entry fails in [`scan`].
pub fn population(
    pages: &[(String, String)],
    normative: &[String],
) -> Result<Population, Vec<String>> {
    let mut pop = Population::default();
    let mut problems = Vec::new();
    let mut at: BTreeMap<String, String> = BTreeMap::new();
    for path in normative {
        let Some((_, text)) = pages.iter().find(|(p, _)| p == path) else {
            problems.push(format!(
                "{path} has the verdict `normative` and is not a page of the book: the verdict list names a page that is not there"
            ));
            continue;
        };
        match scan(path, text) {
            Err(e) => problems.extend(e),
            Ok(s) => {
                let mut kinds: BTreeMap<Kind, usize> = BTreeMap::new();
                for e in &s.entries {
                    *kinds.entry(e.kind).or_default() += 1;
                    if let Some(other) = at.insert(e.id.clone(), path.clone()) {
                        problems.push(format!(
                            "{path}:{}: `{}` is also an identifier on {other}: an identifier names one statement",
                            e.line, e.id
                        ));
                    }
                }
                pop.per_page
                    .push((path.clone(), s.entries.len(), kinds, s.uncovered));
                pop.entries.extend(s.entries);
                pop.rows.extend(s.rows);
            }
        }
    }
    if problems.is_empty() {
        Ok(pop)
    } else {
        Err(problems)
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The snapshot
// ---------------------------------------------------------------------------------------------------------------------------------------

/// One entry of the snapshot file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded {
    pub digest: String,
    pub decision: String,
    /// From the first file, written before the command existed: its decision may be `founding`, and need not name the identifier.
    pub first: bool,
    /// The statement was taken away; the number is not used again.
    pub retired: bool,
}

/// The snapshot file, read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// SHA-256 over every entry with all its fields ([`seal_of`]).
    pub seal: Option<String>,
    pub entries: BTreeMap<String, Recorded>,
}

/// The seal: SHA-256 over **every entry with all its fields**, the retired ones too, one to a line in the order of the identifiers. A digest, a decision,
/// `first` and `retired` that are changed by hand, an entry that is added and one that is taken out, each make another seal. **What it is:** it shows that
/// the file was changed by a hand that is not the command's. Whoever wants to get round it can, by writing the seal too, and the seal is then the line of the
/// diff that says so.
pub fn seal_of(entries: &BTreeMap<String, Recorded>) -> String {
    let lines: Vec<String> = entries
        .iter()
        .map(|(id, r)| {
            format!(
                "{id}\t{}\t{}\t{}\t{}",
                r.digest, r.decision, r.first, r.retired
            )
        })
        .collect();
    digest(&lines.join("\n"))
}

fn unquote(key: &str) -> Option<String> {
    match key.strip_prefix('"') {
        Some(rest) => rest
            .strip_suffix('"')
            .map(|s| s.replace("\\\"", "\"").replace("\\\\", "\\")),
        None => Some(key.to_string()),
    }
}

/// Parse the snapshot. Every line that is not a comment, a blank, a section header or an entry is a problem: **a line that is not read is a statement that is not guarded.**
pub fn parse_snapshot(text: &str) -> (Snapshot, Vec<String>) {
    let mut snap = Snapshot::default();
    let mut problems = Vec::new();
    let mut section = "";
    let mut at: BTreeMap<String, usize> = BTreeMap::new();
    for (n, raw) in text.lines().enumerate() {
        let n = n + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(h) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = match h {
                "entries" => "entries",
                other => {
                    problems.push(format!(
                        "{SNAPSHOT}:{n}: a section `[{other}]` that this file does not have"
                    ));
                    ""
                }
            };
            continue;
        }
        if section.is_empty() {
            if let Some(v) = line.strip_prefix("seal") {
                match v
                    .trim()
                    .strip_prefix('=')
                    .map(str::trim)
                    .and_then(|v| v.strip_prefix('"'))
                    .and_then(|v| v.strip_suffix('"'))
                {
                    Some(s) if s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit()) => {
                        snap.seal = Some(s.to_string())
                    }
                    _ => problems.push(format!(
                        "{SNAPSHOT}:{n}: `seal` is not 64 hex digits in quotes"
                    )),
                }
                continue;
            }
            problems.push(format!(
                "{SNAPSHOT}:{n}: `{line}` is outside every section and is not the seal"
            ));
            continue;
        }
        let Some((key, value)) = split_key(line) else {
            problems.push(format!(
                "{SNAPSHOT}:{n}: `{}` is not `identifier = value`: an entry without an identifier guards nothing",
                line.chars().take(60).collect::<String>()
            ));
            continue;
        };
        let Some(id) = unquote(key).filter(|k| !k.trim().is_empty()) else {
            problems.push(format!(
                "{SNAPSHOT}:{n}: an entry without an identifier (`{}`)",
                line.chars().take(60).collect::<String>()
            ));
            continue;
        };
        if let Some(first) = at.insert(format!("{section}:{id}"), n) {
            problems.push(format!("{SNAPSHOT}:{n}: `{id}` occurs twice (lines {first} and {n}): an identifier has one entry"));
            continue;
        }
        match parse_entry(value) {
            Ok(r) => {
                snap.entries.insert(id, r);
            }
            Err(e) => problems.push(format!("{SNAPSHOT}:{n}: `{id}`: {e}")),
        }
    }
    (snap, problems)
}

/// `key = value` with the key bare or quoted (a quoted key may hold ` = `).
fn split_key(line: &str) -> Option<(&str, &str)> {
    if let Some(rest) = line.strip_prefix('"') {
        let mut esc = false;
        for (i, c) in rest.char_indices() {
            match c {
                '\\' if !esc => esc = true,
                '"' if !esc => {
                    let key = &line[..i + 2];
                    let value = rest[i + 1..].trim().strip_prefix('=')?.trim();
                    return Some((key, value));
                }
                _ => esc = false,
            }
        }
        return None;
    }
    let (k, v) = line.split_once('=')?;
    Some((k.trim(), v.trim()))
}

fn parse_entry(value: &str) -> Result<Recorded, String> {
    let body = value
        .strip_prefix('{')
        .and_then(|v| v.strip_suffix('}'))
        .ok_or("the value is not `{ digest = \"…\", decision = \"…\" }`")?;
    let (mut digest_v, mut decision, mut first, mut retired) = (None, None, false, false);
    for part in split_fields(body) {
        let (k, v) = part.split_once('=').ok_or("a field without `=`")?;
        let (k, v) = (k.trim(), v.trim());
        match k {
            "digest" => {
                digest_v = v
                    .strip_prefix('"')
                    .and_then(|v| v.strip_suffix('"'))
                    .map(str::to_string)
            }
            "decision" => {
                decision = v
                    .strip_prefix('"')
                    .and_then(|v| v.strip_suffix('"'))
                    .map(str::to_string)
            }
            "first" => first = v == "true",
            "retired" => retired = v == "true",
            other => return Err(format!("a field `{other}` that an entry does not have")),
        }
    }
    let digest_v = digest_v
        .filter(|d| d.len() == 64 && d.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or("`digest` is not 64 hex digits in quotes")?;
    let decision = decision
        .filter(|d| !d.trim().is_empty())
        .ok_or("an entry has a `decision`: what it rests on")?;
    Ok(Recorded {
        digest: digest_v,
        decision,
        first,
        retired,
    })
}

/// The fields of an inline table, split at the commas outside quotes.
fn split_fields(body: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut quoted) = (0, false);
    for (i, c) in body.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => {
                out.push(&body[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if !body[start..].trim().is_empty() {
        out.push(&body[start..]);
    }
    out
}

/// The file, rendered: one entry to a line, sorted by identifier. `header` is the comment block that opens it.
pub fn render(snap: &Snapshot, header: &str) -> String {
    let mut out = String::from(header);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&format!("\nseal = \"{}\"\n", seal_of(&snap.entries)));
    out.push_str("\n[entries]\n");
    for (id, r) in &snap.entries {
        let mut fields = format!("digest = \"{}\", decision = \"{}\"", r.digest, r.decision);
        if r.first {
            fields.push_str(", first = true");
        }
        if r.retired {
            fields.push_str(", retired = true");
        }
        out.push_str(&format!("{} = {{ {fields} }}\n", quote_key(id)));
    }
    out
}

fn quote_key(k: &str) -> String {
    if !k.is_empty()
        && k.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        k.to_string()
    } else {
        format!("\"{}\"", k.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

/// The header of the file the command writes. The text is the RFC's: who may change the file, and how.
pub const HEADER: &str = "# The words of what must be true (RFC-0.57-011).\n\
#\n\
# One entry for each identifier of a normative page: the SHA-256 of its words, and the decision it rests on. `normative-text` reads this file\n\
# and fails, by name, for an identifier that is gone, new or reworded. It does not write it.\n\
#\n\
# Only `cargo xtask normative-accept --decision <RFC-… or ADR-…> <identifier>…` changes an entry, and only those it is given. The decision is a\n\
# file that exists and that names the identifier (for a section of a page without numbers: the page and the heading). There is no way to accept\n\
# everything. A statement that is taken away stays here as `retired`, and its number is not used again. `first = true` marks what the first file\n\
# held, which was written before the command existed: its decision may be `founding`, or a list. No later entry can say so.\n\
# `seal` covers every entry with all its fields: it shows a change by hand. Whoever writes it by hand too has gone round the command, and the diff says so.\n\
# The words of a row are what its first cell says after the number, and each cell of a column that is not about *today*, with the title of its column.\n\
# White space, line breaks, emphasis and the target of a link are not words. Strike-through is.";

// ---------------------------------------------------------------------------------------------------------------------------------------
// Decisions
// ---------------------------------------------------------------------------------------------------------------------------------------

/// What decides: the text of an RFC or an ADR.
pub trait Decisions {
    /// The text of the decision named `name` (`RFC-0.58-001`, `ADR-0.57-001`, `RFC-061`), or why there is none.
    fn text(&self, name: &str) -> Result<String, String>;
}

/// What a decision has to name: the identifier; and for a section of a page read by its sections **the page and the heading**, because a heading alone
/// (*The contract*) can stand in any text.
pub fn needles(id: &str) -> Vec<&str> {
    match id.split_once(" § ") {
        Some((page, heading)) => vec![page, heading],
        None => vec![id],
    }
}

/// What the message says a decision has to name.
fn needed(id: &str) -> String {
    needles(id)
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(" and ")
}

/// Whether `text` names what a decision has to name for `id` ([`needles`]): the identifier; or the page **and** the heading in one paragraph.
pub fn decision_names(text: &str, id: &str) -> bool {
    let n = needles(id);
    if n.len() == 1 {
        return names(text, n[0]);
    }
    text.split("\n\n")
        .any(|para| n.iter().all(|x| names(para, x)))
}

/// Whether `text` names `needle` as a word of its own: not inside a longer identifier (`AUD-01` is not `AUD-013`, `I2` is not `I2C`).
pub fn names(text: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let mut from = 0;
    while let Some(p) = text[from..].find(needle) {
        let at = from + p;
        let before = text[..at].chars().next_back();
        let after = &text[at + needle.len()..];
        let before_ok = !before.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_');
        let mut a = after.chars();
        let after_ok = match a.next() {
            None => true,
            Some(c) if c.is_alphanumeric() || c == '_' => false,
            Some('-') => !a.next().is_some_and(|d| d.is_alphanumeric()),
            Some('.') => !a.next().is_some_and(|d| d.is_ascii_digit()),
            Some(_) => true,
        };
        let starts_word = !needle.starts_with(|c: char| c.is_alphanumeric()) || before_ok;
        if starts_word && after_ok {
            return true;
        }
        from = at + needle.len().max(1);
        while !text.is_char_boundary(from) {
            from += 1;
        }
    }
    false
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// Judging
// ---------------------------------------------------------------------------------------------------------------------------------------

/// Why the seal of the file is not right, or `None`. The check and the command both ask: a file whose seal is not right was changed by a hand that is not
/// the command's, and the command writes nothing into it.
pub fn seal_problem(snap: &Snapshot) -> Option<String> {
    match &snap.seal {
        None => Some(format!("{SNAPSHOT}: has no `seal`")),
        Some(seal) if *seal != seal_of(&snap.entries) => Some(format!(
            "{SNAPSHOT}: its `seal` is not the seal of its entries: a digest, a decision or a mark of an entry, or an entry, was changed by hand. `normative-accept` writes the entries and the seal together, and nothing else does"
        )),
        Some(_) => None,
    }
}

/// What a passing check says about the words.
#[derive(Debug)]
pub struct Verdict {
    pub identifiers: usize,
    pub by_kind: BTreeMap<Kind, usize>,
    pub per_page: Vec<(String, usize, BTreeMap<Kind, usize>, usize)>,
    pub recorded: usize,
    pub retired: usize,
    pub first: usize,
    pub decisions: usize,
}

/// Compare the pages with the snapshot, and the snapshot with itself: every line of the result is one thing wrong, and names the identifier.
pub fn judge(
    pop: &Population,
    snap: &Snapshot,
    decisions: &dyn Decisions,
) -> Result<Verdict, Vec<String>> {
    let mut problems = Vec::new();
    if let Some(why) = seal_problem(snap) {
        problems.push(why);
    }
    // Each entry's decision.
    let mut cache: BTreeMap<String, Result<String, String>> = BTreeMap::new();
    let mut decided = BTreeSet::new();
    for (id, r) in &snap.entries {
        if r.decision == FOUNDING {
            if !r.first {
                problems.push(format!(
                    "{SNAPSHOT}: `{id}` says `founding`, which only the first file may say: a new entry rests on an RFC or an ADR that names it"
                ));
            }
            continue;
        }
        // The first file may name several decisions (`RFC-a, RFC-b`) where the page does not say which of them the statement rests on; a later entry names one.
        let parts: Vec<&str> = r.decision.split(", ").collect();
        if parts.len() > 1 && !r.first {
            problems.push(format!("{SNAPSHOT}: `{id}` rests on `{}`: an entry after the first file rests on one decision", r.decision));
            continue;
        }
        for part in parts {
            decided.insert(part.to_string());
            let text = cache
                .entry(part.to_string())
                .or_insert_with(|| decisions.text(part));
            match text {
                Err(why) => problems.push(format!(
                    "{SNAPSHOT}: `{id}` rests on `{part}`, which is not a decision that exists: {why}"
                )),
                Ok(t) => {
                    if !r.first && !decision_names(t, id) {
                        problems.push(format!(
                            "{SNAPSHOT}: `{id}` rests on `{part}`, which does not name {}: a decision that says nothing about the statement is no reason for it",
                            needed(id)
                        ));
                    }
                }
            }
        }
    }
    // The pages against the entries.
    let mut by_kind: BTreeMap<Kind, usize> = BTreeMap::new();
    let mut found: BTreeSet<&str> = BTreeSet::new();
    for e in &pop.entries {
        *by_kind.entry(e.kind).or_default() += 1;
        found.insert(&e.id);
        let at = format!("{}:{}", e.page, e.line);
        match snap.entries.get(&e.id) {
            None => problems.push(format!(
                "{at}: `{}` is new: nothing records it. Accept it with `cargo xtask normative-accept --decision <the RFC or ADR that decided it> \"{}\"`",
                e.id, e.id
            )),
            Some(r) if r.retired => problems.push(format!(
                "{at}: `{}` is used again, and its number was retired by `{}`: a number that is used again gives an old reference a new meaning",
                e.id, r.decision
            )),
            Some(r) if r.digest != e.digest => problems.push(format!(
                "{at}: `{}` is reworded{}: its words were {}…, they are {}… now. If a decision changed it, accept it with `cargo xtask normative-accept --decision <the RFC or ADR> \"{}\"`; if not, put the words back",
                e.id,
                if e.struck { " (and now carries a strike-through, which takes back what it covers)" } else { "" },
                &r.digest[..12],
                &e.digest[..12],
                e.id
            )),
            Some(_) => {}
        }
    }
    for (id, r) in &snap.entries {
        if !r.retired && !found.contains(id.as_str()) {
            problems.push(format!(
                "`{id}` is gone: the snapshot has it (decision `{}`) and no normative page has it. If a decision took it away, record that with `cargo xtask normative-accept --decision <the RFC or ADR> \"{id}\"`; its number is then retired",
                r.decision
            ));
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(Verdict {
        identifiers: pop.entries.len(),
        by_kind,
        per_page: pop.per_page.clone(),
        recorded: snap.entries.len(),
        retired: snap.entries.values().filter(|r| r.retired).count(),
        first: snap.entries.values().filter(|r| r.first).count(),
        decisions: decided.len(),
    })
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// Writing: the command
// ---------------------------------------------------------------------------------------------------------------------------------------

/// What `normative-accept` did, or why it refused.
#[derive(Debug)]
pub struct Accepted {
    pub snapshot: Snapshot,
    /// One line for each entry written.
    pub written: Vec<String>,
    /// One line for each other identifier that still differs and was not accepted.
    pub still_differs: Vec<String>,
}

/// Accept `ids`, decided in `decision`: write those entries and no others. **Atomic:** one refused identifier refuses the command, and nothing is written.
///
/// * a new identifier is recorded, and one that was reworded is recorded with its new digest;
/// * an identifier in the snapshot that no page has is *retired*;
/// * an identifier that is retired and is on a page again, one that is as recorded, one that is in neither, a decision that does not exist, one that does not
///   name the identifier, and `founding` are refused.
pub fn accept(
    pop: &Population,
    snap: &Snapshot,
    ids: &[String],
    decision: &str,
    decisions: &dyn Decisions,
) -> Result<Accepted, Vec<String>> {
    let mut problems = Vec::new();
    if let Some(why) = seal_problem(snap) {
        return Err(vec![why]);
    }
    if ids.is_empty() {
        return Err(vec![
            "no identifier was given: the command accepts the identifiers it is told and no others, and there is no way to accept everything".to_string(),
        ]);
    }
    if decision == FOUNDING {
        return Err(vec![
            "`founding` is for the first file only: name the RFC or ADR that decided it"
                .to_string(),
        ]);
    }
    let text = match decisions.text(decision) {
        Ok(t) => Some(t),
        Err(why) => {
            problems.push(format!("`{decision}` is not a decision that exists: {why}"));
            None
        }
    };
    let mut seen = BTreeSet::new();
    let mut next = snap.entries.clone();
    let mut written = Vec::new();
    for id in ids {
        if !seen.insert(id.clone()) {
            problems.push(format!("`{id}` is given twice"));
            continue;
        }
        if let Some(t) = &text {
            if !decision_names(t, id) {
                problems.push(format!(
                    "`{decision}` does not name {}: a decision that says nothing about the statement is no reason for it",
                    needed(id)
                ));
                continue;
            }
        }
        let on_page = pop.entries.iter().find(|e| e.id == *id);
        match (on_page, snap.entries.get(id)) {
            (None, None) => problems.push(format!("`{id}` is on no normative page and not in the snapshot: there is nothing to accept")),
            (Some(e), None) => {
                written.push(format!("{id}: new ({}:{}), digest {}", e.page, e.line, e.digest));
                next.insert(id.clone(), Recorded { digest: e.digest.clone(), decision: decision.to_string(), first: false, retired: false });
            }
            (Some(_), Some(r)) if r.retired => problems.push(format!(
                "`{id}` is on a page again and its number was retired by `{}`: a number that is used again gives an old reference a new meaning; give the statement a number of its own",
                r.decision
            )),
            (Some(e), Some(r)) if r.digest == e.digest && r.first => {
                // The first file held the statement under `founding` or under a list of decisions; this records the one it rests on.
                written.push(format!("{id}: unchanged ({}…), its decision `{}` is now `{decision}`", &e.digest[..12], r.decision));
                next.insert(id.clone(), Recorded { digest: e.digest.clone(), decision: decision.to_string(), first: false, retired: false });
            }
            (Some(e), Some(r)) if r.digest == e.digest => {
                let _ = e;
                problems.push(format!("`{id}` is as recorded: there is nothing to accept"));
            }
            (Some(e), Some(r)) => {
                written.push(format!("{id}: {} → {} ({}:{})", &r.digest[..12], &e.digest[..12], e.page, e.line));
                next.insert(id.clone(), Recorded { digest: e.digest.clone(), decision: decision.to_string(), first: false, retired: false });
            }
            (None, Some(r)) if r.retired => problems.push(format!("`{id}` is retired already, by `{}`", r.decision)),
            (None, Some(r)) => {
                written.push(format!("{id}: retired (no page has it; it was {}…)", &r.digest[..12]));
                next.insert(id.clone(), Recorded { digest: r.digest.clone(), decision: decision.to_string(), first: false, retired: true });
            }
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    // What else differs, and was not accepted.
    let mut still = Vec::new();
    for e in &pop.entries {
        if seen.contains(&e.id) {
            continue;
        }
        match snap.entries.get(&e.id) {
            None => still.push(format!(
                "{}:{}: `{}` is new and is not accepted",
                e.page, e.line, e.id
            )),
            Some(r) if r.retired => still.push(format!(
                "{}:{}: `{}` is a retired number used again",
                e.page, e.line, e.id
            )),
            Some(r) if r.digest != e.digest => still.push(format!(
                "{}:{}: `{}` is reworded and is not accepted",
                e.page, e.line, e.id
            )),
            Some(_) => {}
        }
    }
    let on_pages: BTreeSet<&str> = pop.entries.iter().map(|e| e.id.as_str()).collect();
    for (id, r) in &snap.entries {
        if !r.retired && !on_pages.contains(id.as_str()) && !seen.contains(id) {
            still.push(format!("`{id}` is gone from the pages and is not accepted"));
        }
    }
    let snapshot = Snapshot {
        seal: Some(seal_of(&next)),
        entries: next,
    };
    Ok(Accepted {
        snapshot,
        written,
        still_differs: still,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Decided(BTreeMap<&'static str, &'static str>);
    impl Decisions for Decided {
        fn text(&self, name: &str) -> Result<String, String> {
            self.0
                .get(name)
                .map(|t| t.to_string())
                .ok_or_else(|| format!("no file `{name}`"))
        }
    }
    fn decided() -> Decided {
        Decided(BTreeMap::from([
            (
                "RFC-0.58-001",
                "Decides AUD-013 and retires AUD-014. Not the other.",
            ),
            ("RFC-0.58-002", "Says nothing about any rule."),
            ("RFC-0.58-003", "Names AUD-013 and AUD-012."),
        ]))
    }

    const PAGE: &str = "# Page\n\n**Status:** Normative\n\n**Read against the tree at:** 0.57\n\n| Rule | What must be true | Today | Held by, or what is missing |\n|---|---|---|---|\n| AUD-012 | A refusal is *recorded*. | **Held** | `t` |\n| AUD-013 | Every grant has a reason | **Unchecked** | x |\n| AUD-014 | Nothing else | **Not built** | |\n";

    fn pop(text: &str) -> Population {
        population(
            &[("p.md".to_string(), text.to_string())],
            &["p.md".to_string()],
        )
        .expect("a population")
    }

    /// A snapshot of `text` as the first file would have written it.
    fn first_file(text: &str) -> Snapshot {
        let mut s = Snapshot::default();
        for e in pop(text).entries {
            s.entries.insert(
                e.id,
                Recorded {
                    digest: e.digest,
                    decision: FOUNDING.to_string(),
                    first: true,
                    retired: false,
                },
            );
        }
        s.seal = Some(seal_of(&s.entries));
        s
    }

    fn fails_naming(text: &str, snap: &Snapshot, id: &str) -> String {
        let p = pop(text);
        let e = judge(&p, snap, &decided()).expect_err("must fail");
        let joined = e.join("\n");
        assert!(
            e.iter().any(|l| l.contains(id)),
            "the message names `{id}`: {joined}"
        );
        joined
    }

    #[test]
    fn the_control_the_pages_as_recorded_pass() {
        let v = judge(&pop(PAGE), &first_file(PAGE), &decided()).expect("passes");
        assert_eq!(v.identifiers, 3);
        assert_eq!(v.first, 3);
    }

    // ----- criterion 1: each of these fails with the identifier in the message -------------------------------------------------------

    #[test]
    fn a_rule_that_is_gone_fails_by_name() {
        let snap = first_file(PAGE);
        let gone = PAGE.replace("| AUD-014 | Nothing else | **Not built** | |\n", "");
        let m = fails_naming(&gone, &snap, "AUD-014");
        assert!(m.contains("is gone"), "{m}");
    }

    #[test]
    fn a_rule_that_is_new_fails_by_name() {
        let snap = first_file(PAGE);
        let added = format!("{PAGE}| AUD-015 | A new promise | **Held** | `t` |\n");
        let m = fails_naming(&added, &snap, "AUD-015");
        assert!(m.contains("is new"), "{m}");
    }

    #[test]
    fn a_rule_that_is_reworded_fails_by_name_and_only_that_rule() {
        let snap = first_file(PAGE);
        let reworded = PAGE.replace("Every grant has a reason", "Every grant has a lease");
        let m = fails_naming(&reworded, &snap, "AUD-013");
        assert!(
            m.contains("is reworded") && !m.contains("AUD-012") && !m.contains("AUD-014"),
            "{m}"
        );
    }

    #[test]
    fn a_dropped_word_is_a_reworded_rule() {
        // E-199 and the two invariants that lost a word: *reason*, *before it is committed*.
        let snap = first_file(PAGE);
        fails_naming(
            &PAGE.replace("Every grant has a reason", "Every grant has"),
            &snap,
            "AUD-013",
        );
    }

    #[test]
    fn a_strike_through_is_a_changed_word_and_the_message_says_so() {
        let snap = first_file(PAGE);
        let m = fails_naming(
            &PAGE.replace("A refusal is *recorded*.", "A refusal is ~~recorded~~."),
            &snap,
            "AUD-012",
        );
        assert!(m.contains("strike-through"), "{m}");
    }

    #[test]
    fn white_space_emphasis_and_the_target_of_a_link_are_not_words() {
        let snap = first_file(PAGE);
        for same in [
            PAGE.replace("A refusal is *recorded*.", "A   refusal is   recorded."),
            PAGE.replace("A refusal is *recorded*.", "A refusal is **recorded**."),
            PAGE.replace("A refusal is *recorded*.", "A refusal is _recorded_."),
            PAGE.replace(
                "Every grant has a reason",
                "Every [grant](a.md#x) has a [reason](../b.md)",
            )
            .replace("[grant](a.md#x)", "grant")
            .replace("[reason](../b.md)", "reason"),
        ] {
            judge(&pop(&same), &snap, &decided())
                .unwrap_or_else(|e| panic!("{}\n{same}", e.join("\n")));
        }
        // A link's text is words and its target is not.
        let with_link = PAGE.replace(
            "Every grant has a reason",
            "Every grant has a [reason](x.md)",
        );
        judge(&pop(&with_link), &snap, &decided()).expect("the same words with a link");
        let other_target = with_link.replace("x.md", "y.md#z");
        judge(&pop(&other_target), &first_file(&with_link), &decided())
            .expect("the target changed, the words did not");
        // The column that says how things stand is not words either: `Today` and `Held by` change freely.
        let moved = PAGE.replace("**Unchecked** | x", "**Held** | `a_test`");
        judge(&pop(&moved), &snap, &decided())
            .expect("Today and Held by are not the words of the rule");
    }

    /// A line break inside a paragraph, and another white-space layout, are not words (a table row is one line; a heading's text is not).
    #[test]
    fn a_line_break_in_a_paragraph_is_not_a_word() {
        let page = "# P\n\n#### FR-KRN-001: Minimal Microkernel\n\nThe kernel shall do the ten duties\nand nothing else.\n";
        let a = scan("r.md", page).unwrap();
        let b = scan(
            "r.md",
            &page
                .replace("duties\nand", "duties and")
                .replace("\n\nThe", "\n\n\nThe"),
        )
        .unwrap();
        assert_eq!(a.entries[0].digest, b.entries[0].digest);
        let c = scan("r.md", &page.replace("shall", "should")).unwrap();
        assert_ne!(a.entries[0].digest, c.entries[0].digest);
    }

    #[test]
    fn a_decision_that_does_not_exist_or_does_not_name_the_identifier_fails_by_name() {
        let mut snap = first_file(PAGE);
        let r = snap.entries.get_mut("AUD-013").unwrap();
        *r = Recorded {
            digest: r.digest.clone(),
            decision: "RFC-9.9-999".into(),
            first: false,
            retired: false,
        };
        snap.seal = Some(seal_of(&snap.entries));
        let m = fails_naming(PAGE, &snap, "AUD-013");
        assert!(m.contains("not a decision that exists"), "{m}");
        snap.entries.get_mut("AUD-013").unwrap().decision = "RFC-0.58-002".into();
        let m = fails_naming(PAGE, &snap, "AUD-013");
        assert!(m.contains("does not name `AUD-013`"), "{m}");
        // An entry of the first file need not name it; that is the one exception.
        snap.entries.get_mut("AUD-013").unwrap().first = true;
        snap.seal = Some(seal_of(&snap.entries));
        judge(&pop(PAGE), &snap, &decided()).expect("the first file is the exception");
    }

    #[test]
    fn founding_is_for_the_first_file_and_a_later_entry_cannot_claim_to_be_in_it() {
        let mut snap = first_file(PAGE);
        snap.entries.get_mut("AUD-013").unwrap().first = false; // a new entry saying `founding`
        snap.seal = Some(seal_of(&snap.entries));
        let m = fails_naming(PAGE, &snap, "AUD-013");
        assert!(m.contains("only the first file may say"), "{m}");
        // Adding an entry that says `first = true`, without the seal's knowing.
        let mut forged = first_file(PAGE);
        forged.entries.insert(
            "AUD-099".into(),
            Recorded {
                digest: digest("x"),
                decision: FOUNDING.into(),
                first: true,
                retired: false,
            },
        );
        let e = judge(&pop(PAGE), &forged, &decided()).expect_err("forged");
        assert!(e.iter().any(|l| l.contains("`seal`")), "{e:?}");
    }

    #[test]
    fn an_entry_without_an_identifier_and_an_identifier_twice_are_refused() {
        let good = "seal = \"0000000000000000000000000000000000000000000000000000000000000000\"\n[entries]\n";
        let d = digest("x");
        let (_, p) = parse_snapshot(&format!(
            "{good}\"\" = {{ digest = \"{d}\", decision = \"founding\" }}\n"
        ));
        assert!(
            p.iter().any(|l| l.contains("without an identifier")),
            "{p:?}"
        );
        let (_, p) = parse_snapshot(&format!(
            "{good}= {{ digest = \"{d}\", decision = \"founding\" }}\n"
        ));
        assert!(
            p.iter().any(|l| l.contains("without an identifier")),
            "{p:?}"
        );
        let (_, p) = parse_snapshot(&format!(
            "{good}AUD-013 = {{ digest = \"{d}\", decision = \"RFC-0.58-001\" }}\nAUD-013 = {{ digest = \"{d}\", decision = \"RFC-0.58-001\" }}\n"
        ));
        assert!(
            p.iter()
                .any(|l| l.contains("AUD-013") && l.contains("occurs twice")),
            "{p:?}"
        );
        // And on the pages.
        let twice = format!(
            "{PAGE}| AUD-012 | A second statement under the same number | **Held** | `t` |\n"
        );
        let e = population(&[("p.md".into(), twice)], &["p.md".into()]).unwrap_err();
        assert!(e.iter().any(|l| l.contains("AUD-012")), "{e:?}");
    }

    #[test]
    fn a_retired_number_used_again_fails_by_name() {
        let mut snap = first_file(PAGE);
        let r = snap.entries.get_mut("AUD-014").unwrap();
        *r = Recorded {
            digest: r.digest.clone(),
            decision: "RFC-0.58-001".into(),
            first: false,
            retired: true,
        };
        snap.seal = Some(seal_of(&snap.entries));
        let m = fails_naming(PAGE, &snap, "AUD-014");
        assert!(m.contains("is used again"), "{m}");
        // Retired and gone from the pages: passes.
        let without = PAGE.replace("| AUD-014 | Nothing else | **Not built** | |\n", "");
        let v = judge(&pop(&without), &snap, &decided())
            .expect("a retired number that is not used passes");
        assert_eq!(v.retired, 1);
    }

    // ----- the command ---------------------------------------------------------------------------------------------------------------

    #[test]
    fn two_changed_rules_one_accepted_writes_one_entry_and_the_message_names_the_other() {
        let snap = first_file(PAGE);
        let changed = PAGE
            .replace("Every grant has a reason", "Every grant has a lease")
            .replace("A refusal is *recorded*.", "A refusal is logged.");
        let p = pop(&changed);
        let a = accept(
            &p,
            &snap,
            &["AUD-013".to_string()],
            "RFC-0.58-001",
            &decided(),
        )
        .expect("accepted");
        assert_eq!(a.written.len(), 1, "{:?}", a.written);
        assert!(a.written[0].starts_with("AUD-013"), "{:?}", a.written);
        assert!(
            a.still_differs.len() == 1 && a.still_differs[0].contains("AUD-012"),
            "{:?}",
            a.still_differs
        );
        // Only that entry changed, and it is no longer `first`.
        assert_eq!(a.snapshot.entries["AUD-012"], snap.entries["AUD-012"]);
        assert_eq!(a.snapshot.entries["AUD-013"].decision, "RFC-0.58-001");
        assert!(!a.snapshot.entries["AUD-013"].first);
        assert_eq!(a.snapshot.seal, Some(seal_of(&a.snapshot.entries)));
        // The other is still refused by the check.
        let e = judge(&p, &a.snapshot, &decided()).unwrap_err();
        assert!(
            e.iter().any(|l| l.contains("AUD-012")) && !e.iter().any(|l| l.contains("AUD-013")),
            "{e:?}"
        );
    }

    #[test]
    fn the_command_refuses_what_it_must_and_writes_nothing() {
        let snap = first_file(PAGE);
        let changed = PAGE.replace("Every grant has a reason", "Every grant has a lease");
        let p = pop(&changed);
        let refuse = |ids: &[&str], d: &str| {
            accept(
                &p,
                &snap,
                &ids.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                d,
                &decided(),
            )
            .unwrap_err()
            .join("\n")
        };
        assert!(refuse(&["AUD-013"], "founding").contains("first file only"));
        assert!(refuse(&["AUD-013"], "RFC-9.9-999").contains("not a decision that exists"));
        assert!(refuse(&["AUD-013"], "RFC-0.58-002").contains("does not name `AUD-013`"));
        assert!(refuse(&[], "RFC-0.58-001").contains("no way to accept everything"));
        // After the first file, an entry that has not changed is refused: a decision is recorded for what it changed. (In the first file it may be re-decided.)
        let mut later = snap.clone();
        for e in later.entries.values_mut() {
            e.first = false;
        }
        later.seal = Some(seal_of(&later.entries));
        let e = accept(
            &p,
            &later,
            &["AUD-012".to_string()],
            "RFC-0.58-003",
            &decided(),
        )
        .unwrap_err()
        .join("\n");
        assert!(e.contains("as recorded"), "{e}");
        assert!(
            refuse(&["AUD-999"], "RFC-0.58-001").contains("nothing to accept")
                || refuse(&["AUD-999"], "RFC-0.58-001").contains("does not name")
        );
        assert!(refuse(&["AUD-013", "AUD-013"], "RFC-0.58-001").contains("twice"));
        // One refused identifier refuses all of them.
        assert!(refuse(&["AUD-013", "AUD-012"], "RFC-0.58-001").contains("AUD-012"));
    }

    #[test]
    fn a_rule_taken_away_is_retired_by_the_command_and_its_number_is_then_refused() {
        let snap = first_file(PAGE);
        let gone = PAGE.replace("| AUD-014 | Nothing else | **Not built** | |\n", "");
        let p = pop(&gone);
        let a = accept(
            &p,
            &snap,
            &["AUD-014".to_string()],
            "RFC-0.58-001",
            &decided(),
        )
        .expect("retired");
        assert!(a.written[0].contains("retired"), "{:?}", a.written);
        assert!(a.snapshot.entries["AUD-014"].retired);
        judge(&p, &a.snapshot, &decided()).expect("passes now");
        // The number on a page again: the check and the command both refuse it.
        let again = pop(PAGE);
        let e = judge(&again, &a.snapshot, &decided())
            .unwrap_err()
            .join("\n");
        assert!(e.contains("AUD-014") && e.contains("is used again"), "{e}");
        let e = accept(
            &again,
            &a.snapshot,
            &["AUD-014".to_string()],
            "RFC-0.58-001",
            &decided(),
        )
        .unwrap_err()
        .join("\n");
        assert!(e.contains("was retired"), "{e}");
    }

    #[test]
    fn the_file_is_written_one_entry_to_a_line_and_read_back_equal() {
        let mut snap = first_file(PAGE);
        snap.entries.insert(
            "§2.4".into(),
            Recorded {
                digest: digest("q"),
                decision: "RFC-0.58-001".into(),
                first: false,
                retired: true,
            },
        );
        snap.seal = Some(seal_of(&snap.entries));
        let text = render(&snap, HEADER);
        let (back, problems) = parse_snapshot(&text);
        assert!(problems.is_empty(), "{problems:?}\n{text}");
        assert_eq!(back, snap);
        let entry_lines = text.lines().filter(|l| l.contains("digest =")).count();
        assert_eq!(entry_lines, snap.entries.len(), "one entry to a line");
    }

    // ----- reading the pages ---------------------------------------------------------------------------------------------------------

    #[test]
    fn a_requirement_heading_and_a_numbered_section_own_their_own_text_and_nothing_twice() {
        let page = "# R\n\n## 5. Functional\n\nintro five\n\n### 5.1 Kernel\n\nkernel intro\n\n#### FR-KRN-001: Micro\n\nthe requirement\n\n#### FR-KRN-002: Isolation\n\nsecond\n\n### 5.2 Boot\n\nboot text\n";
        let s = scan("r.md", page).unwrap();
        let ids: Vec<&str> = s.entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["§5", "§5.1", "FR-KRN-001", "FR-KRN-002", "§5.2"]);
        // Rewording a requirement changes that requirement only, and not the section that holds it.
        let changed = page.replace("the requirement", "the requirement is another");
        let t = scan("r.md", &changed).unwrap();
        let differing: Vec<&str> = s
            .entries
            .iter()
            .zip(&t.entries)
            .filter(|(a, b)| a.digest != b.digest)
            .map(|(a, _)| a.id.as_str())
            .collect();
        assert_eq!(differing, ["FR-KRN-001"]);
        // And the text of an unnumbered heading under a numbered one stays in that one.
        let kept = "# R\n\n### 2.1 A\n\ntext\n\n#### Unnumbered inside\n\nmore text\n";
        let a = scan("r.md", kept).unwrap();
        let b = scan("r.md", &kept.replace("more text", "other text")).unwrap();
        assert_ne!(
            a.entries[0].digest, b.entries[0].digest,
            "a change under an unnumbered heading is a change of §2.1"
        );
    }

    #[test]
    fn a_range_is_several_identifiers_and_a_later_number_is_not_a_name() {
        assert_eq!(ids_of_cell("X-001 to X-003"), ["X-001", "X-002", "X-003"]);
        assert_eq!(
            ids_of_cell("LEASE-001 (LEASE-INV-001; founding LEASE-002)"),
            ["LEASE-001"]
        );
        assert_eq!(
            ids_of_cell("VERIFY-001 (VERIFY-INV-001, decision SEC-03 of 0.21.2)"),
            ["VERIFY-001"]
        );
        assert_eq!(ids_of_cell("<a id=\"n21\"></a>**N21**"), ["N21"]);
        assert_eq!(ids_of_cell("**A1**"), ["A1"]);
        assert!(ids_of_cell("A capability is given").is_empty());
        assert!(ids_of_cell("I2C bus").is_empty());
        assert!(ids_of_cell("Rule").is_empty());
    }

    #[test]
    fn the_direction_page_is_read_by_section_and_a_reworded_invariant_is_named_with_its_section() {
        let page = "# Direction\n\n**Status:** Normative\n\n**Read against the tree at:** 0.57\n\nOpening words.\n\n## Who it is for\n\nFour nodes.\n\n| | Node | What it needs |\n|---|---|---|\n| **A1** | Gateway | Years |\n\n## Permanent invariants\n\nThe promise.\n\n| # | Invariant | Held today? |\n|---|-----------|-------------|\n| I1 | Authority is by capability | **Mostly.** two calls |\n| I2 | Every grant has a reason traceable | **No.** tables |\n";
        let s = scan("identity/v1-direction.md", page).unwrap();
        let ids: Vec<&str> = s.entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "v1-direction § Direction",
                "v1-direction § Who it is for",
                "v1-direction § Permanent invariants",
                "A1",
                "I1",
                "I2"
            ]
        );
        // The opening counts as a section, without the stamp; the rows' own columns are not part of any section.
        let reworded = page.replace("Four nodes.", "Five nodes.");
        let t = scan("identity/v1-direction.md", &reworded).unwrap();
        let differing: Vec<&str> = s
            .entries
            .iter()
            .zip(&t.entries)
            .filter(|(a, b)| a.digest != b.digest)
            .map(|(a, _)| a.id.as_str())
            .collect();
        assert_eq!(differing, ["v1-direction § Who it is for"]);
        let restamped = page
            .replace(
                "Read against the tree at:** 0.57",
                "Read against the tree at:** 0.58",
            )
            .replace("**Mostly.** two calls", "**No.** none");
        let u = scan("identity/v1-direction.md", &restamped).unwrap();
        assert!(
            s.entries
                .iter()
                .zip(&u.entries)
                .all(|(a, b)| a.digest == b.digest),
            "the stamp and the *Held today?* column are not words"
        );
        let dropped = page.replace(
            "Every grant has a reason traceable",
            "Every grant is traceable",
        );
        let v = scan("identity/v1-direction.md", &dropped).unwrap();
        let differing: Vec<&str> = s
            .entries
            .iter()
            .zip(&v.entries)
            .filter(|(a, b)| a.digest != b.digest)
            .map(|(a, _)| a.id.as_str())
            .collect();
        assert_eq!(
            differing,
            ["I2"],
            "a row is its own entry, and its section is not also changed"
        );
    }

    #[test]
    fn the_seal_is_the_same_whatever_the_order_of_insertion_and_covers_every_field_of_every_entry()
    {
        let r = |first| Recorded {
            digest: digest("x"),
            decision: "founding".into(),
            first,
            retired: false,
        };
        let mut a = BTreeMap::new();
        let mut b = BTreeMap::new();
        a.insert("B".to_string(), r(true));
        a.insert("A".to_string(), r(true));
        b.insert("A".to_string(), r(true));
        b.insert("B".to_string(), r(true));
        assert_eq!(seal_of(&a), seal_of(&b));
        // Each way of changing the file by hand makes another seal: an entry added, taken out, a digest, a decision, and either mark; a retired entry too.
        let base = seal_of(&a);
        let mut c = a.clone();
        c.insert("C".to_string(), r(false));
        assert_ne!(base, seal_of(&c), "an entry added");
        let mut c = a.clone();
        c.remove("A");
        assert_ne!(base, seal_of(&c), "an entry taken out");
        let mut c = a.clone();
        c.get_mut("A").unwrap().digest = digest("y");
        assert_ne!(base, seal_of(&c), "a digest");
        let mut c = a.clone();
        c.get_mut("A").unwrap().decision = "RFC-0.58-001".into();
        assert_ne!(base, seal_of(&c), "a decision");
        let mut c = a.clone();
        c.get_mut("A").unwrap().first = false;
        assert_ne!(base, seal_of(&c), "the first mark");
        let mut c = a.clone();
        c.get_mut("A").unwrap().retired = true;
        assert_ne!(base, seal_of(&c), "the retired mark");
        // A retired entry is in the seal: taking its line out is seen.
        let mut d = a.clone();
        d.insert(
            "R".to_string(),
            Recorded {
                digest: digest("z"),
                decision: "RFC-0.58-001".into(),
                first: false,
                retired: true,
            },
        );
        let with = seal_of(&d);
        d.remove("R");
        assert_ne!(with, seal_of(&d), "a retired entry taken out by hand");
    }

    // ----- Amendment 1 (2027-01-02) ---------------------------------------------------------------------------------------------

    const PHILOSOPHY: &str = "# Philosophy\n\n**Status:** Normative\n\nSix principles.\n\n## Small core\n\nThe kernel is small and does ten things.\nIt holds nothing else.\n\n*Today:* it holds, with one addition.\nThe addition is the audit ring.\n\n## Explicit boundary\n\nA boundary is a capability.\n\n## What holds today\n\nA table of how far.\n";

    /// Point 1: no page is excused. A page with no number is read by its sections, and a changed word in one of them is a changed statement.
    #[test]
    fn a_page_without_numbers_is_read_by_its_sections_and_a_line_taken_out_is_seen() {
        let a = scan("internals/philosophy.md", PHILOSOPHY).unwrap();
        let ids: Vec<&str> = a.entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "philosophy § Philosophy",
                "philosophy § Small core",
                "philosophy § Explicit boundary"
            ],
            "the section whose heading says *today* is free"
        );
        let digest_of = |text: &str, id: &str| {
            scan("internals/philosophy.md", text)
                .unwrap()
                .entries
                .into_iter()
                .find(|e| e.id == id)
                .map(|e| e.digest)
        };
        let base = digest_of(PHILOSOPHY, "philosophy § Small core");
        // The longest line taken out: the case of the review.
        let cut = PHILOSOPHY.replace("It holds nothing else.\n", "");
        assert_ne!(base, digest_of(&cut, "philosophy § Small core"));
        // The intro of the page is a section too.
        let cut = PHILOSOPHY.replace("Six principles.", "Five principles.");
        assert_ne!(
            digest_of(PHILOSOPHY, "philosophy § Philosophy"),
            digest_of(&cut, "philosophy § Philosophy")
        );
        // The control: a paragraph that begins with *Today:* is free, and so is a section whose heading says *today*.
        let today = PHILOSOPHY
            .replace("The addition is the audit ring.", "The addition is gone.")
            .replace("A table of how far.", "Another table.");
        assert_eq!(base, digest_of(&today, "philosophy § Small core"));
        assert_eq!(
            digest_of(PHILOSOPHY, "philosophy § Explicit boundary"),
            digest_of(&today, "philosophy § Explicit boundary")
        );
    }

    #[test]
    fn a_normative_page_with_neither_a_number_nor_a_section_fails_and_no_page_is_named_to_excuse_it()
     {
        let e = scan("p.md", "no heading at all, and no number\n").unwrap_err();
        assert!(e.join("\n").contains("nothing on it is numbered"), "{e:?}");
        // Through the population: the page is named in the error, and there is no list that can excuse it.
        let e = population(&[("p.md".into(), "text only\n".into())], &["p.md".into()]).unwrap_err();
        assert!(e.iter().any(|l| l.contains("p.md")), "{e:?}");
    }

    /// A decision for a section has to name the page and the heading, in one paragraph: a heading alone (*The contract*) can stand in any text.
    #[test]
    fn a_decision_for_a_section_names_the_page_and_the_heading() {
        let id = "ipc-register-layout § The contract";
        assert!(!decision_names(
            "Changes The contract of something else.",
            id
        ));
        assert!(!decision_names("It changes ipc-register-layout.", id));
        assert!(!decision_names(
            "It changes ipc-register-layout.\n\nElsewhere: The contract.",
            id
        ));
        assert!(decision_names(
            "It changes ipc-register-layout, section The contract.",
            id
        ));
        assert!(decision_names("AUD-013 is decided here.", "AUD-013"));
    }

    /// Point 2: the words of a row are what its first cell says after the number, and each guarded cell with the title of its column.
    #[test]
    fn a_rule_withdrawn_in_its_first_cell_or_retitled_in_its_column_is_a_changed_rule() {
        let words = |text: &str| {
            pop(text)
                .entries
                .into_iter()
                .find(|e| e.id == "AUD-013")
                .unwrap()
                .digest
        };
        let base = words(PAGE);
        let withdrawn = PAGE.replace("| AUD-013 |", "| AUD-013 (withdrawn, optional) |");
        assert_ne!(base, words(&withdrawn), "the first cell after the number");
        let older_name = PAGE.replace("| AUD-013 |", "| AUD-013 (AUD-INV-009) |");
        assert_ne!(base, words(&older_name), "an older name of the rule");
        let retitled = PAGE.replace("What must be true", "What would be good");
        assert_ne!(base, words(&retitled), "the title of a guarded column");
        // The controls: a free column may be retitled or changed, and the number itself is not a word.
        let free = PAGE
            .replace("Held by, or what is missing", "What holds")
            .replace("| x |", "| y |");
        assert_eq!(base, words(&free));
    }

    /// Point 3: HTML outside code is a list of what is allowed.
    #[test]
    fn html_on_a_normative_page_is_refused_except_an_anchor_and_a_line_break() {
        let page = |cell: &str| {
            format!(
                "# P\n\n| Rule | What must be true | Today | Held by |\n|---|---|---|---|\n| AUD-013 | {cell} | **Held** | `t` |\n"
            )
        };
        for bad in [
            "a <del>rule</del>",
            "a <!-- hidden -->rule",
            "a <div>rule</div>",
            "a <span class=\"x\">rule</span>",
            "a <a href=\"x\">rule</a>",
            "an <https://example.org> link",
        ] {
            let e = scan("p.md", &page(bad)).unwrap_err().join("\n");
            assert!(
                e.contains("p.md:5") && e.contains("does not allow"),
                "{bad}: {e}"
            );
        }
        // A whole table in a comment is refused at the line of its opening.
        let e = scan("p.md", "# P\n\n<!--\n| Rule | What must be true | Today | Held by |\n|---|---|---|---|\n| AUD-013 | a | **Held** | `t` |\n-->\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("p.md:3"), "{e}");
        // Allowed, and the words are the same with them or without.
        let plain = scan("p.md", &page("a rule")).unwrap();
        for ok in [
            "a <a id=\"n21\"></a>rule",
            "a<br>rule",
            "a <br/> rule",
            "a <br /> rule",
            "a rule <a id=\"x\">",
        ] {
            let s = scan("p.md", &page(ok)).unwrap_or_else(|e| panic!("{ok}: {e:?}"));
            if ok != "a rule <a id=\"x\">" {
                assert_eq!(plain.entries[0].digest, s.entries[0].digest, "{ok}");
            }
        }
        // In code, in a span and in a fence, it is words and not HTML. A bare `<` in a sentence is no tag.
        scan("p.md", &page("a `<del>` in code and 1 < 2 and a <3")).unwrap();
        scan("p.md", "# P\n\n```html\n<div>x</div>\n```\n\n| Rule | What must be true | Today | Held by |\n|---|---|---|---|\n| AUD-013 | a | **Held** | `t` |\n").unwrap();
    }

    /// Point 4: each way of changing the file by hand is refused, and the command refuses to write into a file whose seal is not right.
    #[test]
    fn a_file_changed_by_hand_is_refused_by_the_check_and_by_the_command() {
        let snap = first_file(PAGE);
        assert!(seal_problem(&snap).is_none());
        let by_hand: Vec<(&str, Snapshot)> = {
            let mut v = Vec::new();
            let mut s = snap.clone();
            s.entries.get_mut("AUD-013").unwrap().digest = digest("what it was changed to");
            v.push(("a digest written by hand", s));
            let mut s = snap.clone();
            s.entries.get_mut("AUD-013").unwrap().decision = "RFC-0.58-001".into();
            v.push(("a decision written by hand", s));
            let mut s = snap.clone();
            s.entries.remove("AUD-014");
            v.push(("a line taken out", s));
            let mut s = snap.clone();
            s.entries.insert(
                "AUD-098".into(),
                Recorded {
                    digest: digest("x"),
                    decision: FOUNDING.into(),
                    first: true,
                    retired: false,
                },
            );
            v.push(("an entry added as `founding`", s));
            v
        };
        for (what, s) in by_hand {
            let e = judge(&pop(PAGE), &s, &decided()).unwrap_err().join("\n");
            assert!(e.contains("`seal`"), "{what}: {e}");
            // The command: a rule that has changed and a decision that names it, and a file that was changed by hand. Nothing is accepted.
            let changed = PAGE.replace("Every grant has a reason", "Every grant has a lease");
            let e = accept(
                &pop(&changed),
                &s,
                &["AUD-013".to_string()],
                "RFC-0.58-001",
                &decided(),
            )
            .unwrap_err()
            .join("\n");
            assert!(e.contains("`seal`"), "{what}: {e}");
        }
        // A retired rule taken out by hand.
        let gone = PAGE.replace("| AUD-014 | Nothing else | **Not built** | |\n", "");
        let a = accept(
            &pop(&gone),
            &snap,
            &["AUD-014".to_string()],
            "RFC-0.58-001",
            &decided(),
        )
        .unwrap();
        assert!(seal_problem(&a.snapshot).is_none());
        let mut tampered = a.snapshot.clone();
        tampered.entries.remove("AUD-014");
        assert!(seal_problem(&tampered).is_some());
    }

    #[test]
    fn names_is_a_word_match_and_not_a_substring() {
        assert!(names("it decides AUD-013.", "AUD-013"));
        assert!(names("AUD-013", "AUD-013"));
        assert!(!names("it decides AUD-0130", "AUD-013"));
        assert!(!names("it decides XAUD-013", "AUD-013"));
        assert!(!names("it decides AUD-013-b", "AUD-013"));
        assert!(!names("it decides AUD-01", "AUD-013"));
        assert!(names("see §2.4 for", "§2.4"));
        assert!(!names("see §2.41 for", "§2.4"));
        assert!(names("rule I2, and", "I2") && !names("the I2C bus", "I2"));
        assert!(names("the section *Who it is for* says", "Who it is for"));
    }
}
