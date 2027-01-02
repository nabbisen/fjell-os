//! RFC-0.57-011 D3 and D4: **each identifier has one status, in its own row, and a row that says *Held* names something that exists.**
//!
//! *D3.* A rule's status is the word in the column `Today` of its own row (a table whose first header cell is `Rule`); a requirement's is the word in its row
//! of `requirements-status.md`. The words are the words **the page defines** (its table `| Word | Meaning |`), and each of them has to be one this module
//! can classify, so a new word cannot pass as a kind of *Held*. The check prints how many carry each word.
//!
//! *D4.* What the classes owe:
//!
//! | Class | Words | The row must |
//! |---|---|---|
//! | holds | *Held*, *Met* | name at least one thing that exists, and **each thing it names has to exist** |
//! | lacks | *Partly held*, *Not held*, *Partly met*, *Not met* | say what is missing: the cell is not empty |
//! | replaced | *Replaced* | name the decision (an RFC or an ADR that exists) |
//! | nothing | *Unchecked*, *Not built*, *Not shown* | nothing: it says itself that nothing holds it |
//!
//! ## What a row can name, and how each is resolved
//!
//! In a **Held** row, a *reference* is a code span, a link to a file, or an identifier written bare that is a rule of the book. By its shape:
//!
//! | Shape | Kind | Resolved when |
//! |---|---|---|
//! | `path/with/slash`, `x.rs`, `x.toml`, `x.md` | file | it is a tracked or working-tree file, or a directory holding one |
//! | `NEG:…` | marker | a test profile under `tests/qemu/profiles/` contains it (a name ending `…` is a prefix) |
//! | `FR-KRN-001`, `MM-PHY-001` | rule | that rule's own row says *Held* or *Met* |
//! | `snake_case`, `module::name` | test, function | a `fn` of that name is in a Rust source (a `#[test]` one is counted as a test) |
//! | `CamelCase`, `UPPER_CASE` | item | a `struct`, `enum`, `trait`, `type`, `const`, `static`, `mod` or `macro_rules!` of that name is in a Rust source |
//! | `kebab-case` | subcheck, tier, crate, command | it is a `consistency-check` subcheck, a test profile, a crate or program, or a `cargo xtask` command |
//! | `cargo xtask <command>` | command | the command is dispatched |
//!
//! A code span of any other shape (a quoted line, a number, a command line that is not `cargo xtask`) is **not a reference**, and is not counted either way.
//! **What this cannot do:** a row can name a test that exists and tests something else. That stays with the review (RFC-0.57-011, *What this does not do*).

use crate::normative_text::{Decisions, Population, Row, cells, id_prefix, ids_of_cell};
use std::collections::{BTreeMap, BTreeSet};

/// The page where a requirement's status is.
pub const REQUIREMENTS_STATUS: &str = "requirements/requirements-status.md";
/// The page that defines the words of the rules' `Today` column.
pub const RULE_WORDS_PAGE: &str = "design-rules/README.md";
/// D2: the prefixes of a requirement's identifier. Named by the RFC; a heading that starts with one of them is a requirement.
const REQUIREMENT_PREFIXES: &[&str] = &["FR-", "NFR-", "C-", "AC-"];

/// What a word obliges the row to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Holds,
    Lacks,
    Replaced,
    Nothing,
}

/// How a message says what a row's status cell holds: the word, or that it holds none.
fn said(word: &str) -> String {
    if word.trim().is_empty() {
        "has no status: its status cell is empty".to_string()
    } else {
        format!("has the status `{word}`")
    }
}

/// The class of a word, or `None` for a word this module has no class for.
pub fn class_of(word: &str) -> Option<Class> {
    match word {
        "Held" | "Met" => Some(Class::Holds),
        "Partly held" | "Not held" | "Partly met" | "Not met" => Some(Class::Lacks),
        "Replaced" => Some(Class::Replaced),
        "Unchecked" | "Not built" | "Not shown" => Some(Class::Nothing),
        _ => None,
    }
}

/// The words a page defines in its `| Word | Meaning |` table.
pub fn vocabulary(page: &str) -> Vec<String> {
    crate::normative_text::tables(page)
        .into_iter()
        .filter(|t| t.header.len() == 2 && t.header[0] == "Word" && t.header[1] == "Meaning")
        .flat_map(|t| {
            t.rows
                .into_iter()
                .filter_map(|(_, c)| c.first().map(|w| bare(w)))
        })
        .collect()
}

/// A cell without emphasis and code marks.
fn bare(cell: &str) -> String {
    cell.replace(['*', '`'], "").trim().to_string()
}

/// A status row: one identifier, its word, and the cells the word obliges.
#[derive(Debug, Clone)]
pub struct Statused {
    pub id: String,
    pub page: String,
    pub line: usize,
    pub word: String,
    pub class: Class,
    /// The cell that names what holds it (`Held by, or what is missing`, `What is there`, `What holds`).
    pub evidence: String,
    /// The cell that says what is missing.
    pub missing: String,
}

/// Whether an entry is a requirement, which needs a status. `FR-…`, `NFR-…`, `C-…` and `AC-…` headings are. A numbered section is one when the status page has a
/// row for a section of the same parent (`§2.4` is, because `§2.1` has its row): the sections that only introduce a part of the page (`§1 Project Overview`,
/// `§4.3 Do Not Adopt a Monolithic Kernel`) are words to be kept and no requirement to be met. Derived from the status page, so a row taken out of a group that
/// has rows is found.
fn is_requirement(id: &str, kind: crate::normative_text::Kind, parents: &BTreeSet<String>) -> bool {
    use crate::normative_text::Kind;
    match kind {
        Kind::NumberedSection => id
            .rsplit_once('.')
            .is_some_and(|(parent, _)| parents.contains(parent)),
        Kind::Heading => REQUIREMENT_PREFIXES.iter().any(|p| id.starts_with(p)),
        _ => false,
    }
}

/// The identifier a row of the status page opens with: `[§2.1](…) Title`, `[FR-KRN-001](…) Title`.
fn requirement_of_cell(cell: &str) -> Option<String> {
    let label = match cell.strip_prefix('[') {
        Some(rest) => rest.split_once(']')?.0,
        None => cell,
    };
    let label = label.trim();
    if label.starts_with('§') {
        let number: String = label
            .chars()
            .skip(1)
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        return (!number.is_empty()).then(|| format!("§{}", number.trim_end_matches('.')));
    }
    ids_of_cell(label).into_iter().next()
}

/// Whether an identifier is of the long kind (`AUD-013`, `FR-KRN-001`, `K-M8-001`): a rule or a requirement. `N21`, `I2` and `§2.4` are not.
fn is_long_id(id: &str) -> bool {
    id.contains('-') && !id.starts_with('§')
}

/// D3: the status of each identifier that has one, from its own row. Every line of the result is one thing wrong.
pub fn statuses(
    pop: &Population,
    pages: &[(String, String)],
) -> Result<(Vec<Statused>, BTreeMap<String, usize>), Vec<String>> {
    let mut problems = Vec::new();
    let mut out: Vec<Statused> = Vec::new();

    // The words each page defines.
    let page_text = |p: &str| pages.iter().find(|(q, _)| q == p).map(|(_, t)| t.as_str());
    let rule_words = page_text(RULE_WORDS_PAGE)
        .map(vocabulary)
        .unwrap_or_default();
    if rule_words.is_empty() {
        problems.push(format!("{RULE_WORDS_PAGE} defines no word in a `| Word | Meaning |` table: the status of a rule has no vocabulary to be one of"));
    }
    let req_words = page_text(REQUIREMENTS_STATUS)
        .map(vocabulary)
        .unwrap_or_default();
    if req_words.is_empty() {
        problems.push(format!("{REQUIREMENTS_STATUS} defines no word in a `| Word | Meaning |` table: the status of a requirement has no vocabulary to be one of"));
    }
    for w in rule_words.iter().chain(req_words.iter()) {
        if class_of(w).is_none() {
            problems.push(format!("the word `{w}` is defined by the book, and `normative-rows` has no class for it: say what a row that uses it owes (RFC-0.57-011 D4) before the word is used"));
        }
    }

    // A number of the long kind (`X-001`) is a rule, and a rule stands in a table of rules: its first title is `Rule` and it has a column `Today`. In any
    // other table it would have no status, and the check would say nothing about it.
    for row in pop
        .rows
        .iter()
        .filter(|r| r.header.first().map(String::as_str) != Some("Rule"))
    {
        for id in row.ids.iter().filter(|id| is_long_id(id)) {
            problems.push(format!(
                "{}:{}: `{id}` has the number of a rule and stands in a table whose first title is `{}`, not `Rule`: a table of rules begins with `Rule` and has a column `Today`, and this row would have no status",
                row.page,
                row.line,
                row.header.first().map(String::as_str).unwrap_or("")
            ));
        }
    }

    // Rules: the `Today` column of the row.
    for row in pop
        .rows
        .iter()
        .filter(|r| r.header.first().map(String::as_str) == Some("Rule"))
    {
        let Some(today) = row.header.iter().position(|h| h == "Today") else {
            for id in &row.ids {
                problems.push(format!(
                    "{}:{}: `{id}` is in a table of rules with no column `Today`: it has no status",
                    row.page, row.line
                ));
            }
            continue;
        };
        let word = row.cells.get(today).map(|c| bare(c)).unwrap_or_default();
        let evidence = row.cells.last().cloned().unwrap_or_default();
        push_rule_row(
            &mut out,
            &mut problems,
            row,
            &word,
            &rule_words,
            evidence.clone(),
            evidence,
        );
    }

    // Requirements: the row of the status page.
    let mut rows_of: BTreeMap<String, Vec<(usize, Vec<String>, Vec<String>)>> = BTreeMap::new();
    if let Some(text) = page_text(REQUIREMENTS_STATUS) {
        for t in crate::normative_text::tables(text) {
            if t.header.first().map(String::as_str) != Some("Requirement") {
                continue;
            }
            for (line, cs) in t.rows {
                match cs.first().and_then(|c| requirement_of_cell(c)) {
                    Some(id) => rows_of.entry(id).or_default().push((line + 1, cs, t.header.clone())),
                    None => problems.push(format!(
                        "{REQUIREMENTS_STATUS}:{}: a row whose first cell opens with no requirement (`{}`): it gives no requirement a status",
                        line + 1,
                        cs.first().map(|c| c.chars().take(40).collect::<String>()).unwrap_or_default()
                    )),
                }
            }
        }
    }
    let parents: BTreeSet<String> = rows_of
        .keys()
        .filter(|k| k.starts_with('§'))
        .filter_map(|k| k.rsplit_once('.').map(|(p, _)| p.to_string()))
        .collect();
    let requirements: BTreeSet<&str> = pop
        .entries
        .iter()
        .filter(|e| is_requirement(&e.id, e.kind, &parents))
        .map(|e| e.id.as_str())
        .collect();
    for e in pop
        .entries
        .iter()
        .filter(|e| is_requirement(&e.id, e.kind, &parents))
    {
        match rows_of.get(&e.id).map(Vec::as_slice) {
            None | Some([]) => problems.push(format!(
                "{}:{}: `{}` has no row in {REQUIREMENTS_STATUS}: it has no status",
                e.page, e.line, e.id
            )),
            Some([(line, cs, header)]) => {
                let col = |name: &str| header.iter().position(|h| h == name).and_then(|i| cs.get(i)).cloned().unwrap_or_default();
                let word = bare(&col("Today"));
                if !req_words.iter().any(|w| *w == word) {
                    problems.push(format!(
                        "{REQUIREMENTS_STATUS}:{line}: `{}` {}, which is none of the words the page defines ({})",
                        e.id,
                        said(&word),
                        req_words.join(", ")
                    ));
                    continue;
                }
                let Some(class) = class_of(&word) else { continue };
                out.push(Statused {
                    id: e.id.clone(),
                    page: REQUIREMENTS_STATUS.to_string(),
                    line: *line,
                    word,
                    class,
                    evidence: col("What holds"),
                    missing: col("What is missing"),
                });
            }
            Some(many) => problems.push(format!(
                "{REQUIREMENTS_STATUS}:{}: `{}` has {} rows (lines {}): one identifier has one status",
                many[0].0,
                e.id,
                many.len(),
                many.iter().map(|m| m.0.to_string()).collect::<Vec<_>>().join(", ")
            )),
        }
    }
    for (id, rows) in &rows_of {
        if !requirements.contains(id.as_str()) {
            problems.push(format!(
                "{REQUIREMENTS_STATUS}:{}: a row for `{id}`, which is no requirement of the book: a status of nothing",
                rows[0].0
            ));
        }
    }

    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for s in &out {
        *count.entry(s.word.clone()).or_default() += 1;
    }
    if problems.is_empty() {
        Ok((out, count))
    } else {
        Err(problems)
    }
}

fn push_rule_row(
    out: &mut Vec<Statused>,
    problems: &mut Vec<String>,
    row: &Row,
    word: &str,
    words: &[String],
    evidence: String,
    missing: String,
) {
    if !words.iter().any(|w| w == word) {
        for id in &row.ids {
            problems.push(format!(
                "{}:{}: `{id}` {}, which is none of the words the design rules define ({})",
                row.page,
                row.line,
                said(word),
                words.join(", ")
            ));
        }
        return;
    }
    let Some(class) = class_of(word) else { return };
    for id in &row.ids {
        out.push(Statused {
            id: id.clone(),
            page: row.page.clone(),
            line: row.line,
            word: word.to_string(),
            class,
            evidence: evidence.clone(),
            missing: missing.clone(),
        });
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// D4: what a row names
// ---------------------------------------------------------------------------------------------------------------------------------------

/// What exists in the tree, as the kinds of reference need it. Built by the gate from the files; built by hand in the tests.
#[derive(Debug, Default)]
pub struct Tree {
    /// Names of `#[test]` functions (and proof and property functions marked as tests).
    pub tests: BTreeSet<String>,
    /// Names of every `fn`.
    pub functions: BTreeSet<String>,
    /// Names of types, constants, statics, modules, traits and macros.
    pub items: BTreeSet<String>,
    /// Names of fields (and parameters) written `name: Type`.
    pub fields: BTreeSet<String>,
    /// Every file, relative to the root, with `/`.
    pub paths: BTreeSet<String>,
    /// Every directory that holds a file.
    pub dirs: BTreeSet<String>,
    pub subchecks: BTreeSet<String>,
    /// The test profiles (`tests/qemu/profiles/<name>.toml`).
    pub tiers: BTreeSet<String>,
    /// Crates and programs, with and without the `fjell-` prefix.
    pub crates: BTreeSet<String>,
    /// The `cargo xtask` commands that are dispatched.
    pub commands: BTreeSet<String>,
    /// The text of the test profiles, for the markers they require.
    pub profile_text: String,
}

impl Tree {
    pub fn add_path(&mut self, path: &str) {
        self.paths.insert(path.to_string());
        let mut p = path;
        while let Some((dir, _)) = p.rsplit_once('/') {
            self.dirs.insert(dir.to_string());
            p = dir;
        }
    }

    /// Read the names a Rust source declares.
    pub fn add_rust(&mut self, src: &str) {
        let bytes = src.as_bytes();
        let mut from = 0;
        while let Some(p) = src[from..].find("fn ") {
            let at = from + p;
            from = at + 3;
            if (at > 0 && (bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_'))
                || in_line_comment(src, at)
            {
                continue;
            }
            let name: String = src[at + 3..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if name.is_empty() {
                continue;
            }
            if is_test_attribute_above(src, at) {
                self.tests.insert(name.clone());
            }
            self.functions.insert(name);
        }
        // A field: a name at the start of a line, then `:` and not `::` (`pub expect_echoed: Vec<String>,`). Parameters that look the same are read too;
        // a field is named in a row only to say that it is there.
        for line in src.lines() {
            let t = line.trim_start();
            let t = t
                .strip_prefix("pub(crate) ")
                .or_else(|| t.strip_prefix("pub "))
                .unwrap_or(t);
            let name: String = t
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let rest = &t[name.len()..];
            if !name.is_empty()
                && rest.starts_with(':')
                && !rest.starts_with("::")
                && name.starts_with(|c: char| c.is_lowercase() || c == '_')
            {
                self.fields.insert(name);
            }
        }
        for kw in [
            "struct ",
            "enum ",
            "trait ",
            "type ",
            "const ",
            "static ",
            "mod ",
            "union ",
            "macro_rules! ",
        ] {
            let mut from = 0;
            while let Some(p) = src[from..].find(kw) {
                let at = from + p;
                from = at + kw.len();
                if (at > 0 && (bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_'))
                    || in_line_comment(src, at)
                {
                    continue;
                }
                let rest = src[at + kw.len()..].trim_start_matches("mut ");
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    self.items.insert(name);
                }
            }
        }
    }
}

/// Whether one of the attribute lines directly above the `fn` at `at` makes it a test: the lines above it that are attributes or comments, up to the first that is not.
fn is_test_attribute_above(src: &str, at: usize) -> bool {
    let line_start = src[..at].rfind('\n').map_or(0, |p| p + 1);
    src[..line_start]
        .lines()
        .rev()
        .take(12)
        .map(str::trim)
        .take_while(|l| {
            l.starts_with("#[")
                || l.starts_with("//")
                || l.starts_with(")]")
                || l.starts_with("#![")
        })
        .any(is_test_attr)
}

fn is_test_attr(line: &str) -> bool {
    line.starts_with("#[test]")
        || line.starts_with("#[tokio::test")
        || line.starts_with("#[kani::proof")
        || (line.starts_with("#[cfg_attr") && line.contains("test"))
}

/// Whether the text before `at` on its line is a comment.
fn in_line_comment(src: &str, at: usize) -> bool {
    let line_start = src[..at].rfind('\n').map_or(0, |p| p + 1);
    src[line_start..at].contains("//")
}

/// A reference found in a cell, and what shape it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    File(String),
    Marker(String),
    Rule(String),
    Name(String),
    /// One word with no `_`, `-` or `::` (`InvalidAddress`, `parent`, `audit`): a type, a variant, a field, a crate or just a word. Counted when it resolves, **not judged when it does not**.
    Soft(String),
    Kebab(String),
    Command(String),
}

/// The references of a cell of the page `page` (path under `docs/src`), given the identifiers that are rules of the book.
pub fn references(cell: &str, page: &str, rule_ids: &BTreeSet<String>) -> Vec<Reference> {
    let mut out = Vec::new();
    let chars: Vec<char> = cell.chars().collect();
    let mut i = 0;
    let mut plain = String::new();
    while i < chars.len() {
        match chars[i] {
            '`' => {
                let run = chars[i..].iter().take_while(|&&c| c == '`').count();
                let mut j = i + run;
                let mut close = None;
                while j < chars.len() {
                    if chars[j] == '`' {
                        let r = chars[j..].iter().take_while(|&&c| c == '`').count();
                        if r == run {
                            close = Some(j);
                            break;
                        }
                        j += r;
                    } else {
                        j += 1;
                    }
                }
                match close {
                    Some(end) => {
                        let token: String = chars[i + run..end].iter().collect();
                        if let Some(r) = classify(token.trim()) {
                            out.push(r);
                        }
                        i = end + run;
                    }
                    None => i += run,
                }
                plain.push(' ');
            }
            '[' => {
                // A link: its target, when it is a relative file, is a reference to a file.
                let close = chars[i..].iter().position(|&c| c == ']').map(|p| i + p);
                if let Some(c) = close {
                    if chars.get(c + 1) == Some(&'(') {
                        if let Some(e) = chars[c + 1..]
                            .iter()
                            .position(|&x| x == ')')
                            .map(|p| c + 1 + p)
                        {
                            let target: String = chars[c + 2..e].iter().collect();
                            let target = target.split_whitespace().next().unwrap_or("");
                            let target = target.split('#').next().unwrap_or("");
                            let label: String = chars[i + 1..c].iter().collect();
                            if !target.is_empty()
                                && !target.contains("://")
                                && !target.starts_with("mailto:")
                            {
                                out.push(Reference::File(resolve_link(page, target)));
                            }
                            plain.push(' ');
                            plain.push_str(&label);
                            plain.push(' ');
                            i = e + 1;
                            continue;
                        }
                    }
                }
                plain.push('[');
                i += 1;
            }
            c => {
                plain.push(c);
                i += 1;
            }
        }
    }
    // A bare identifier of a rule of the book (`see KEY-003`) is a reference to that rule.
    let mut rest = plain.as_str();
    while let Some((start, ch)) = rest.char_indices().find(|(_, c)| c.is_ascii_uppercase()) {
        let _ = ch;
        let tail = &rest[start..];
        let preceded = rest[..start]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_');
        if !preceded {
            if let Some((id, after)) = id_prefix(tail) {
                if rule_ids.contains(&id) {
                    out.push(Reference::Rule(id));
                }
                rest = after;
                continue;
            }
        }
        rest = &tail[1..];
    }
    out
}

/// The path, under the repository root, that a link of a page of the book names.
fn resolve_link(page: &str, target: &str) -> String {
    let mut parts: Vec<&str> = vec!["docs", "src"];
    parts.extend(
        page.split('/')
            .take(page.split('/').count().saturating_sub(1)),
    );
    for seg in target.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

/// The shape of a code span, and so what kind of thing it says it names; `None` when it names none (a quoted line, a number, a command that is not `cargo xtask`).
fn classify(t: &str) -> Option<Reference> {
    if t.is_empty() {
        return None;
    }
    if let Some(rest) = t.strip_prefix("cargo xtask ") {
        let cmd = rest.split_whitespace().next()?;
        return cmd
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '-')
            .then(|| Reference::Command(cmd.to_string()));
    }
    if t.contains(' ') {
        return None;
    }
    if t.starts_with("NEG:") {
        return Some(Reference::Marker(t.to_string()));
    }
    let file_ext = [".rs", ".toml", ".md", ".txt", ".yml", ".json", ".sh"];
    if t.contains('/') || file_ext.iter().any(|e| t.ends_with(e)) {
        return Some(Reference::File(t.to_string()));
    }
    if let Some((id, rest)) = id_prefix(t) {
        if rest.is_empty() && id.contains('-') {
            return Some(Reference::Rule(id));
        }
    }
    let ident = |s: &str| {
        !s.is_empty()
            && s.chars().all(|c| c.is_alphanumeric() || c == '_')
            && !s.starts_with(|c: char| c.is_ascii_digit())
    };
    if t.split("::").all(ident) {
        return Some(if t.contains('_') || t.contains("::") {
            Reference::Name(t.to_string())
        } else {
            Reference::Soft(t.to_string())
        });
    }
    if t.contains('-')
        && t.split('-').all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
    {
        return Some(Reference::Kebab(t.to_string()));
    }
    None
}

/// What resolving found, by kind, for the printed line.
#[derive(Debug, Default)]
pub struct Resolved {
    pub by_kind: BTreeMap<&'static str, usize>,
    /// Single words that named no test, function, item, crate, profile, subcheck or command: not judged (they may be a variant, a field, or a word of the sentence).
    pub soft_unresolved: usize,
    pub held_rows: usize,
    /// Of those, the rows with at least one name that is found (Amendment 1, point 5). A passing run has all of them.
    pub found_rows: usize,
    pub lacking_rows: usize,
    pub replaced_rows: usize,
    pub nothing_rows: usize,
}

/// D4: each row of the class it is, against the tree. Every line of the result is one row, with what is wrong with it.
pub fn resolve(
    rows: &[Statused],
    tree: &Tree,
    decisions: &dyn Decisions,
) -> Result<Resolved, Vec<String>> {
    let mut problems = Vec::new();
    let mut done = Resolved::default();
    let held: BTreeMap<&str, bool> = rows
        .iter()
        .map(|r| (r.id.as_str(), r.class == Class::Holds))
        .collect();
    let rule_ids: BTreeSet<String> = rows.iter().map(|r| r.id.clone()).collect();
    for r in rows {
        let at = format!("{}:{}", r.page, r.line);
        match r.class {
            Class::Nothing => done.nothing_rows += 1,
            Class::Lacks => {
                done.lacking_rows += 1;
                let m = r.missing.trim();
                if m.is_empty() || m == "—" || m == "-" || m == "–" {
                    problems.push(format!("{at}: `{}` is `{}` and its row does not say what is missing: the last cell is empty", r.id, r.word));
                }
            }
            Class::Replaced => {
                done.replaced_rows += 1;
                let named = decision_names(&r.evidence);
                if named.is_empty() {
                    problems.push(format!(
                        "{at}: `{}` is `Replaced` and its row names no decision (an RFC or an ADR)",
                        r.id
                    ));
                }
                for d in named {
                    if let Err(why) = decisions.text(&d) {
                        problems.push(format!("{at}: `{}` is `Replaced` by `{d}`, which is not a decision that exists: {why}", r.id));
                    }
                }
            }
            Class::Holds => {
                done.held_rows += 1;
                // The page the row is on decides what a link in it means.
                let page = r.page.as_str();
                let refs = references(&r.evidence, page, &rule_ids);
                let mut resolved_here = 0;
                let mut unfound: Vec<&str> = Vec::new();
                let problems_before = problems.len();
                for x in &refs {
                    if let Reference::Soft(w) = x {
                        match resolve_one(&Reference::Name(w.clone()), tree, &held, &r.id) {
                            Ok(kind) => {
                                resolved_here += 1;
                                *done.by_kind.entry(kind).or_default() += 1;
                            }
                            Err(_) => {
                                done.soft_unresolved += 1;
                                unfound.push(w);
                            }
                        }
                        continue;
                    }
                    match resolve_one(x, tree, &held, &r.id) {
                        Ok(kind) => {
                            resolved_here += 1;
                            *done.by_kind.entry(kind).or_default() += 1;
                        }
                        Err(why) => problems
                            .push(format!("{at}: `{}` is `{}` and names {why}", r.id, r.word)),
                    }
                }
                if refs.is_empty() {
                    problems.push(format!(
                        "{at}: `{}` is `{}` and its row names nothing that exists: no test, file, function, subcheck, test tier, marker or other rule that is itself *Held* (a code span, a link to a file, or a rule number)",
                        r.id, r.word
                    ));
                }
                // A single word that is not found is not judged by itself (it may be a word of the sentence); but a row **has something that holds it only
                // when at least one of its names is found**. `TRAP-002` was *Held*, and its one word in code font named nothing.
                if resolved_here > 0 {
                    done.found_rows += 1;
                }
                if !refs.is_empty() && resolved_here == 0 && problems.len() == problems_before {
                    problems.push(format!(
                        "{at}: `{}` is `{}` and none of its names is found ({}): no test, file, function, subcheck, test tier, marker or other rule that is itself *Held*",
                        r.id,
                        r.word,
                        unfound.iter().map(|w| format!("`{w}`")).collect::<Vec<_>>().join(", ")
                    ));
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(done)
    } else {
        Err(problems)
    }
}

/// The RFCs and ADRs a cell names, as decision names.
fn decision_names(cell: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in cell
        .replace(['(', ')', ',', ';', '`', '*'], " ")
        .split_whitespace()
    {
        let w = word.trim_end_matches(['.', ':']);
        if (w.starts_with("RFC-") || w.starts_with("ADR-"))
            && w.len() > 4
            && w[4..].starts_with(|c: char| c.is_ascii_digit() || c == 'v')
        {
            out.push(w.to_string());
        }
    }
    out.sort();
    out.dedup();
    out
}

fn resolve_one(
    x: &Reference,
    tree: &Tree,
    held: &BTreeMap<&str, bool>,
    own: &str,
) -> Result<&'static str, String> {
    match x {
        Reference::File(p) => {
            let p = p.trim_end_matches('/');
            if tree.paths.contains(p) || tree.dirs.contains(p) {
                Ok("file")
            } else {
                Err(format!("the file `{p}`, which does not exist"))
            }
        }
        Reference::Marker(m) => {
            let needle = m.trim_end_matches('…');
            if tree.profile_text.contains(needle) {
                Ok("marker")
            } else {
                Err(format!("the marker `{m}`, which no test profile requires"))
            }
        }
        Reference::Rule(id) => match held.get(id.as_str()) {
            Some(true) if id != own => Ok("rule"),
            Some(true) => Err(format!(
                "its own number `{id}`: a rule is not held by itself"
            )),
            Some(false) => Err(format!("the rule `{id}`, which is not itself *Held*")),
            None => Err(format!("`{id}`, which is no rule of the book")),
        },
        Reference::Soft(_) => unreachable!("a soft name is resolved as a name, and not judged"),
        Reference::Name(n) => {
            let last = n.rsplit("::").next().unwrap_or(n);
            if tree.tests.contains(last) {
                Ok("test")
            } else if tree.functions.contains(last) {
                Ok("function")
            } else if tree.items.contains(last) {
                Ok("item")
            } else if tree.fields.contains(last) {
                Ok("field")
            } else if let Ok(kind) = resolve_one(&Reference::Kebab(n.clone()), tree, held, own) {
                // One lower-case word is also a subcheck, a test profile, a crate or program, or a command (`audit`, `storaged`, `build`).
                Ok(kind)
            } else {
                Err(format!(
                    "`{n}`, which is no test, function or item of any Rust source"
                ))
            }
        }
        Reference::Kebab(k) => {
            if tree.subchecks.contains(k) {
                Ok("subcheck")
            } else if tree.tiers.contains(k) {
                Ok("tier")
            } else if tree.crates.contains(k) {
                Ok("crate")
            } else if tree.commands.contains(k) {
                Ok("command")
            } else {
                Err(format!(
                    "`{k}`, which is no subcheck, test profile, crate, program or command"
                ))
            }
        }
        Reference::Command(c) => {
            if tree.commands.contains(c) {
                Ok("command")
            } else {
                Err(format!(
                    "`cargo xtask {c}`, which is not a command that is dispatched"
                ))
            }
        }
    }
}

/// The cells of a row of a table, for a caller that only has its line.
pub fn row_cells(line: &str) -> Vec<String> {
    cells(line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::normative_text::{Kind, population};

    struct None_;
    impl Decisions for None_ {
        fn text(&self, name: &str) -> Result<String, String> {
            if name == "RFC-0.32-002" || name == "ADR-0.57-001" {
                Ok(String::new())
            } else {
                Err(format!("no file `{name}`"))
            }
        }
    }

    fn tree() -> Tree {
        let mut t = Tree::default();
        t.add_rust("#[test]\nfn a_real_test() {}\nfn a_function() {}\nstruct FrameAllocator;\nconst MAX_TASKS: usize = 1;\n");
        t.add_path("crates/x/src/lib.rs");
        t.subchecks.insert("doc-links".into());
        t.tiers.insert("audit".into());
        t.crates.insert("svc-fault".into());
        t.commands.insert("abi-snapshot".into());
        t.profile_text = "marker = \"NEG:CAP:DELETE_NUMBER_RETIRED:PASS\"".into();
        t
    }

    const RULES_README: &str = "# Rules\n\n| Word | Meaning |\n|---|---|\n| **Held** | True |\n| **Unchecked** | x |\n| **Partly held** | x |\n| **Not held** | x |\n| **Not built** | x |\n| **Replaced** | x |\n";
    const STATUS: &str = "# Status\n\n| Word | Meaning |\n|---|---|\n| **Met** | x |\n| **Partly met** | x |\n| **Not met** | x |\n| **Not shown** | x |\n";

    fn page(rows: &str) -> String {
        format!(
            "# P\n\n| Rule | What must be true | Today | Held by, or what is missing |\n|---|---|---|---|\n{rows}"
        )
    }

    fn judge_rows(rows: &str) -> Result<Resolved, Vec<String>> {
        let text = page(rows);
        let pages = vec![
            ("p.md".to_string(), text),
            (RULE_WORDS_PAGE.to_string(), RULES_README.to_string()),
            (REQUIREMENTS_STATUS.to_string(), STATUS.to_string()),
        ];
        let pop = population(&pages, &["p.md".to_string()]).unwrap();
        let (st, _) = statuses(&pop, &pages)?;
        resolve(&st, &tree(), &None_)
    }

    #[test]
    fn the_control_a_held_row_that_names_things_that_exist_passes() {
        let r = judge_rows("| X-001 | a | **Held** | `a_real_test`, `a_function`, `FrameAllocator`, `crates/x/src/lib.rs`, `NEG:CAP:DELETE_NUMBER_RETIRED:PASS`, `doc-links`, `audit`, `svc-fault`, `cargo xtask abi-snapshot` |\n").expect("passes");
        assert_eq!(r.held_rows, 1);
        for kind in [
            "test", "function", "item", "file", "marker", "subcheck", "tier", "crate", "command",
        ] {
            assert_eq!(r.by_kind.get(kind), Some(&1), "{kind}: {:?}", r.by_kind);
        }
    }

    // ----- criterion 3 ------------------------------------------------------------------------------------------------------------

    #[test]
    fn an_identifier_with_no_status_fails_and_so_does_a_word_the_page_does_not_define() {
        let e = judge_rows("| X-001 | a | | `a_function` |\n")
            .unwrap_err()
            .join("\n");
        assert!(
            e.contains("X-001") && e.contains("none of the words"),
            "{e}"
        );
        let e = judge_rows("| X-001 | a | **Mostly** | `a_function` |\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("X-001") && e.contains("Mostly"), "{e}");
        let text = "# P\n\n| Rule | What must be true | Held by |\n|---|---|---|\n| X-001 | a | `a_function` |\n";
        let pages = vec![
            ("p.md".to_string(), text.to_string()),
            (RULE_WORDS_PAGE.to_string(), RULES_README.to_string()),
            (REQUIREMENTS_STATUS.to_string(), STATUS.to_string()),
        ];
        let pop = population(&pages, &["p.md".to_string()]).unwrap();
        let e = statuses(&pop, &pages).unwrap_err().join("\n");
        assert!(
            e.contains("X-001") && e.contains("no column `Today`"),
            "{e}"
        );
    }

    #[test]
    fn a_held_row_naming_a_test_that_does_not_exist_fails_by_name() {
        let e = judge_rows("| X-001 | a | **Held** | `a_function`, `a_test_that_was_renamed` |\n")
            .unwrap_err()
            .join("\n");
        assert!(
            e.contains("X-001") && e.contains("a_test_that_was_renamed"),
            "{e}"
        );
        let e = judge_rows("| X-001 | a | **Held** | `crates/x/src/gone.rs` |\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("gone.rs"), "{e}");
        let e = judge_rows("| X-001 | a | **Held** | `NEG:NOT:IN_A_PROFILE` |\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("no test profile requires"), "{e}");
        let e = judge_rows("| X-001 | a | **Held** | `nothing-called-this` |\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("nothing-called-this"), "{e}");
    }

    /// RFC-0.57-011, Amendment 1, point 5: a row says what holds it when **at least one** of its names is found. `TRAP-002` was *Held* and its one
    /// word in code font named nothing.
    #[test]
    fn a_held_row_none_of_whose_names_is_found_fails_and_one_found_name_is_enough() {
        let e = judge_rows("| X-001 | a | **Held** | `nowhere` |\n")
            .unwrap_err()
            .join("\n");
        assert!(
            e.contains("X-001")
                && e.contains("none of its names is found")
                && e.contains("nowhere"),
            "{e}"
        );
        // The control: the same row with a name that is found passes, and the unfound word is still not judged by itself.
        let r = judge_rows("| X-001 | a | **Held** | `nowhere`, `a_function` |\n").expect("passes");
        assert_eq!(r.held_rows, 1);
        assert_eq!(r.soft_unresolved, 1);
    }

    /// Point 6: a number of the long kind stands in a table of rules.
    #[test]
    fn a_rule_number_in_a_table_that_is_not_a_table_of_rules_fails() {
        let text = "# P\n\n| Item | What must be true | Today | Held by |\n|---|---|---|---|\n| X-001 | a | **Held** | `a_function` |\n";
        let pages = vec![
            ("p.md".to_string(), text.to_string()),
            (RULE_WORDS_PAGE.to_string(), RULES_README.to_string()),
            (REQUIREMENTS_STATUS.to_string(), STATUS.to_string()),
        ];
        let pop = population(&pages, &["p.md".to_string()]).unwrap();
        let e = statuses(&pop, &pages).unwrap_err().join("\n");
        assert!(
            e.contains("X-001") && e.contains("first title is `Item`"),
            "{e}"
        );
        // A short number (`N21`, `I2`) is no rule number and stands in any table.
        let text = "# P\n\n| # | Statement |\n|---|---|\n| I2 | a |\n";
        let pages = vec![
            ("p.md".to_string(), text.to_string()),
            (RULE_WORDS_PAGE.to_string(), RULES_README.to_string()),
            (REQUIREMENTS_STATUS.to_string(), STATUS.to_string()),
        ];
        let pop = population(&pages, &["p.md".to_string()]).unwrap();
        statuses(&pop, &pages).expect("a short number needs no status");
    }

    #[test]
    fn a_held_row_naming_nothing_fails() {
        let e = judge_rows("| X-001 | a | **Held** | It is written that way |\n")
            .unwrap_err()
            .join("\n");
        assert!(
            e.contains("X-001") && e.contains("names nothing that exists"),
            "{e}"
        );
        let e = judge_rows("| X-001 | a | **Held** | `0x0603` and `a line of output` |\n")
            .unwrap_err()
            .join("\n");
        assert!(
            e.contains("names nothing"),
            "a quoted line or a number is not a reference: {e}"
        );
    }

    #[test]
    fn a_held_row_that_refers_to_a_rule_that_is_not_held_fails_and_one_that_is_held_passes() {
        let e =
            judge_rows("| X-001 | a | **Unchecked** | x |\n| X-002 | b | **Held** | `X-001` |\n")
                .unwrap_err()
                .join("\n");
        assert!(
            e.contains("X-002") && e.contains("X-001") && e.contains("not itself *Held*"),
            "{e}"
        );
        let r = judge_rows(
            "| X-001 | a | **Held** | `a_function` |\n| X-002 | b | **Held** | X-001 holds it |\n",
        )
        .expect("a rule that is Held holds another");
        assert_eq!(r.by_kind.get("rule"), Some(&1));
        let e = judge_rows("| X-001 | a | **Held** | `X-001` |\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("not held by itself"), "{e}");
    }

    #[test]
    fn a_partly_held_row_with_an_empty_last_cell_fails_and_a_replaced_row_must_name_its_decision() {
        let e = judge_rows("| X-001 | a | **Partly held** | |\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("X-001") && e.contains("what is missing"), "{e}");
        let e = judge_rows("| X-001 | a | **Not held** | — |\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("X-001"), "{e}");
        judge_rows("| X-001 | a | **Partly held** | The second half |\n")
            .expect("says what is missing");
        let e = judge_rows("| X-001 | a | **Replaced** | By something |\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("names no decision"), "{e}");
        let e = judge_rows("| X-001 | a | **Replaced** | By RFC-9.9-999 |\n")
            .unwrap_err()
            .join("\n");
        assert!(e.contains("RFC-9.9-999"), "{e}");
        judge_rows("| X-001 | a | **Replaced** | By RFC-0.32-002 |\n")
            .expect("a decision that exists");
        judge_rows("| X-001 | a | **Unchecked** | |\n| X-002 | a | **Not built** | |\n")
            .expect("these two owe nothing");
    }

    #[test]
    fn a_word_the_book_defines_and_the_module_cannot_class_is_refused() {
        let text = page("| X-001 | a | **Mostly** | x |\n");
        let readme = RULES_README.replace("| **Replaced** | x |", "| **Mostly** | x |");
        let pages = vec![
            ("p.md".to_string(), text),
            (RULE_WORDS_PAGE.to_string(), readme),
            (REQUIREMENTS_STATUS.to_string(), STATUS.to_string()),
        ];
        let pop = population(&pages, &["p.md".to_string()]).unwrap();
        let e = statuses(&pop, &pages).unwrap_err().join("\n");
        assert!(e.contains("Mostly") && e.contains("has no class"), "{e}");
    }

    #[test]
    fn a_requirement_takes_its_status_from_the_status_page() {
        let defs = "# D\n\n## 2. Principles\n\n### 2.1 Safe\n\ntext\n\n### 2.2 Small\n\ntext\n\n#### FR-KRN-001: Micro\n\ntext\n";
        let status = format!(
            "{STATUS}\n| Requirement | Today | What holds | What is missing | In the plan |\n|---|---|---|---|---|\n| [§2.1](./d.md#21-safe) Safe | **Met** | `a_function` | — | — |\n| [§2.2](./d.md#22-small) Small | **Not shown** | — | — | — |\n| [FR-KRN-001](./d.md#fr-krn-001-micro) Micro | **Partly met** | x | The rest | step 2 |\n"
        );
        let pages = vec![
            ("d.md".to_string(), defs.to_string()),
            (RULE_WORDS_PAGE.to_string(), RULES_README.to_string()),
            (REQUIREMENTS_STATUS.to_string(), status.clone()),
        ];
        let pop = population(&pages, &["d.md".to_string()]).unwrap();
        let (st, count) = statuses(&pop, &pages).expect("each has a row");
        assert_eq!(st.len(), 3, "{st:?}");
        assert_eq!(count.get("Met"), Some(&1));
        resolve(&st, &tree(), &None_).expect("resolves");
        // A requirement with no row, a row of nothing, and two rows.
        let without = status.replace(
            "| [§2.2](./d.md#22-small) Small | **Not shown** | — | — | — |\n",
            "",
        );
        let pages2 = vec![
            ("d.md".to_string(), defs.to_string()),
            (RULE_WORDS_PAGE.to_string(), RULES_README.to_string()),
            (REQUIREMENTS_STATUS.to_string(), without),
        ];
        let e = statuses(&pop, &pages2).unwrap_err().join("\n");
        assert!(e.contains("§2.2") && e.contains("no row"), "{e}");
        let stale = format!("{status}| [FR-KRN-099](x) Gone | **Met** | `a_function` | — | — |\n");
        let pages3 = vec![
            ("d.md".to_string(), defs.to_string()),
            (RULE_WORDS_PAGE.to_string(), RULES_README.to_string()),
            (REQUIREMENTS_STATUS.to_string(), stale),
        ];
        let e = statuses(&pop, &pages3).unwrap_err().join("\n");
        assert!(
            e.contains("FR-KRN-099") && e.contains("no requirement of the book"),
            "{e}"
        );
        let twice = format!("{status}| [FR-KRN-001](x) Again | **Met** | `a_function` | — | — |\n");
        let pages4 = vec![
            ("d.md".to_string(), defs.to_string()),
            (RULE_WORDS_PAGE.to_string(), RULES_README.to_string()),
            (REQUIREMENTS_STATUS.to_string(), twice),
        ];
        let e = statuses(&pop, &pages4).unwrap_err().join("\n");
        assert!(e.contains("FR-KRN-001") && e.contains("2 rows"), "{e}");
        let _ = Kind::Heading;
    }

    #[test]
    fn the_names_of_a_tree_are_read_from_its_sources() {
        let mut t = Tree::default();
        t.add_rust("mod tests {\n    #[test]\n    fn inside() {}\n    #[test]\n    #[should_panic]\n    fn panics() {}\n    fn helper() {}\n}\npub(crate) fn not_a_test() {}\nfn r#fn() {}\nlet x = 1; // fn in_a_comment\n");
        assert!(
            t.tests.contains("inside") && t.tests.contains("panics"),
            "{:?}",
            t.tests
        );
        assert!(
            !t.tests.contains("helper") && !t.tests.contains("not_a_test"),
            "{:?}",
            t.tests
        );
        assert!(t.functions.contains("helper") && t.functions.contains("not_a_test"));
        assert!(t.items.contains("tests"));
    }
}
