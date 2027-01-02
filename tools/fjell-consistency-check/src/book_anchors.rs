//! RFC-0.57-011 D5: **the anchors of a page, as the published book has them.**
//!
//! `doc-links` used to cut the fragment off a link (`page.md#section`) and ask whether the page exists. A fragment that leads nowhere sends the
//! reader to the top of the page, and nothing said so: 166 links of the book were of that kind in 2026-12. This module answers the other half: which
//! fragments a page has.
//!
//! ## The rule is mdBook's, not GitHub's
//!
//! The book is what readers follow these links in, so the derivation is the one of the pinned mdBook (`docs/MDBOOK.lock`). It is **not** the rule that
//! `procedure_exercised::slug` applies (GitHub's), which differs on what it keeps: there `é` survives and `—` does not, and so on, and a second heading
//! of the same text gets `-1` only on GitHub's own site. The rule below was read off a real build of the cases in `tests/doc-links/anchor-cases.md`
//! (a heading with a dash, a slash, a code word, an umlaut, a repeated heading, smart punctuation…) and is held equal to it by the tests:
//!
//! 1. The text of the heading is what a reader sees: code spans give their content, emphasis, links and HTML tags give their text, entities are decoded.
//! 2. Smart punctuation is on: `---` and `--` and `...` are one dash or ellipsis each, and all three are dropped in step 3.
//! 3. A character that is alphanumeric (in any script), `-` or `_` is kept, in lower case (`Ü` is `ü`). **Each white-space character is a `-`.**
//!    Everything else is dropped. So `Step 5 — x` is `step-5--x`.
//! 4. An id that is already taken, by an earlier heading **of any text**, gets `-1`, then `-2`, and so on, the first that is free: `New crates (4)` is
//!    `new-crates-4`, so the fifth plain `New crates` after it is `new-crates-5` and not `-4`. (The real build showed this on `history/changelog-0.0x.md`.)
//!
//! Besides headings, any element with an `id="…"` and any `<a name="…">` is an anchor (`<a id="n21"></a>` in the non-goals page).
//!
//! Headings are read outside code fences. A **setext** heading (a line of text over `===` or `---`) is not read: there is none in the book, and a page
//! that had one is refused by name, so the rule is never silently wrong about it.

use std::collections::BTreeSet;

/// The anchors of `md`, or why they cannot be derived.
pub fn anchors(md: &str) -> Result<BTreeSet<String>, String> {
    let mut out = BTreeSet::new();
    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut fence: Option<(char, usize)> = None;
    let mut previous: Option<&str> = None;
    for (n, line) in md.lines().enumerate() {
        if let Some((c, run, rest)) = fence_marker(line) {
            match fence {
                None => {
                    fence = Some((c, run));
                    previous = None;
                    continue;
                }
                Some((oc, orun)) if c == oc && run >= orun && rest.trim().is_empty() => {
                    fence = None;
                    previous = None;
                    continue;
                }
                _ => {}
            }
        }
        if fence.is_some() {
            continue;
        }
        if let Some(text) = atx_heading(unquote(line)) {
            let base = id_of(&plain_text(text));
            let mut id = base.clone();
            let mut counter = 1;
            while used.contains(&id) {
                id = format!("{base}-{counter}");
                counter += 1;
            }
            used.insert(id.clone());
            out.insert(id);
        } else if is_setext_underline(line) && previous.is_some_and(is_paragraph_line) {
            return Err(format!(
                "line {} underlines `{}` as a setext heading, whose anchor this check does not derive: write it with `#`",
                n + 1,
                previous.unwrap_or("").trim()
            ));
        }
        for a in html_anchors(line) {
            out.insert(a);
        }
        previous = Some(line);
    }
    Ok(out)
}

/// `(char, run, rest)` of an opening or closing fence line (CommonMark: up to three spaces, at least three of `` ` `` or `~`).
pub(crate) fn fence_marker(line: &str) -> Option<(char, usize, &str)> {
    let t = line.trim_start_matches(' ');
    if line.len() - t.len() > 3 {
        return None;
    }
    let c = t.chars().next()?;
    if c != '`' && c != '~' {
        return None;
    }
    let run = t.chars().take_while(|&x| x == c).count();
    if run < 3 {
        return None;
    }
    let rest = &t[run..];
    if c == '`' && rest.contains('`') {
        return None;
    }
    Some((c, run, rest))
}

/// A line without the block-quote marks in front of it (`> ## Heading` is a heading inside a quote, and has an id).
fn unquote(mut line: &str) -> &str {
    loop {
        let t = line.trim_start_matches(' ');
        match t.strip_prefix('>') {
            Some(rest) => line = rest.strip_prefix(' ').unwrap_or(rest),
            None => return line,
        }
    }
}

/// The text of an ATX heading line (`## text ##`), without the marks.
pub(crate) fn atx_heading(line: &str) -> Option<&str> {
    let t = line.trim_start_matches(' ');
    if line.len() - t.len() > 3 {
        return None;
    }
    let hashes = t.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &t[hashes..];
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    let rest = rest.trim();
    // A closing run of `#` (`## text ##`) is not part of the text.
    let without_close = rest.trim_end_matches('#');
    if without_close.len() != rest.len()
        && (without_close.is_empty() || without_close.ends_with([' ', '\t']))
    {
        return Some(without_close.trim());
    }
    Some(rest)
}

fn is_setext_underline(line: &str) -> bool {
    let t = line.trim();
    !t.is_empty() && (t.chars().all(|c| c == '=') || (t.len() >= 2 && t.chars().all(|c| c == '-')))
}

/// A line that a setext underline below it would turn into a heading: text, and not a table row, a list item, a quote, a heading or HTML.
fn is_paragraph_line(line: &str) -> bool {
    let t = line.trim_start();
    !t.is_empty()
        && !t.starts_with(['|', '>', '#', '<', '-', '*', '+'])
        && !t.chars().next().is_some_and(|c| c.is_ascii_digit())
}

/// What a reader sees of an inline Markdown text: the step every heading goes through before its id is made.
pub fn plain_text(src: &str) -> String {
    // (character, literal): a literal character is never emphasis, and is not smart punctuation.
    let chars: Vec<char> = src.chars().collect();
    let mut out: Vec<(char, bool)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' if chars.get(i + 1).is_some_and(|n| n.is_ascii_punctuation()) => {
                out.push((chars[i + 1], true));
                i += 2;
            }
            '`' => {
                let run = chars[i..].iter().take_while(|&&x| x == '`').count();
                let mut j = i + run;
                let mut found = None;
                while j < chars.len() {
                    if chars[j] == '`' {
                        let r = chars[j..].iter().take_while(|&&x| x == '`').count();
                        if r == run {
                            found = Some(j);
                            break;
                        }
                        j += r;
                    } else {
                        j += 1;
                    }
                }
                match found {
                    Some(end) => {
                        let body: String = chars[i + run..end].iter().collect();
                        let body = body.replace('\n', " ");
                        let body = if body.len() > 2
                            && body.starts_with(' ')
                            && body.ends_with(' ')
                            && body.trim() != ""
                        {
                            body[1..body.len() - 1].to_string()
                        } else {
                            body
                        };
                        out.extend(body.chars().map(|x| (x, true)));
                        i = end + run;
                    }
                    None => {
                        out.extend(std::iter::repeat_n(('`', true), run));
                        i += run;
                    }
                }
            }
            '!' if chars.get(i + 1) == Some(&'[') => {
                // An image: its alternative text is what a reader gets as text.
                i += 1;
            }
            '[' => {
                // A link `[label](target)`: the label stays, the target goes.
                if let Some(close) = matching_bracket(&chars, i) {
                    if chars.get(close + 1) == Some(&'(') {
                        if let Some(end) = matching_paren(&chars, close + 1) {
                            let label: String = chars[i + 1..close].iter().collect();
                            out.extend(plain_text(&label).chars().map(|x| (x, true)));
                            i = end + 1;
                            continue;
                        }
                    }
                }
                out.push(('[', false));
                i += 1;
            }
            '<' => {
                // An HTML tag (`<b>`, `</a>`, `<a id="x">`) is markup and has no text. `<` that starts no tag is a character.
                let tag_end = chars[i + 1..]
                    .iter()
                    .position(|&x| x == '>')
                    .map(|p| i + 1 + p);
                let starts_tag = chars
                    .get(i + 1)
                    .is_some_and(|n| n.is_ascii_alphabetic() || *n == '/' || *n == '!');
                match (tag_end, starts_tag) {
                    (Some(end), true) => i = end + 1,
                    _ => {
                        out.push(('<', false));
                        i += 1;
                    }
                }
            }
            '&' => {
                if let Some(semi) = chars[i..].iter().take(12).position(|&x| x == ';') {
                    let name: String = chars[i + 1..i + semi].iter().collect();
                    if let Some(d) = decode_entity(&name) {
                        out.push((d, true));
                        i += semi + 1;
                        continue;
                    }
                }
                out.push(('&', false));
                i += 1;
            }
            _ => {
                out.push((c, false));
                i += 1;
            }
        }
    }
    // Emphasis: `*` is always a delimiter; `_` is one only at the edge of a word (`snake_case` keeps its marks).
    let mut kept: Vec<(char, bool)> = Vec::new();
    for (k, &(c, literal)) in out.iter().enumerate() {
        if !literal && c == '*' {
            continue;
        }
        if !literal && c == '_' {
            let prev = k.checked_sub(1).map(|p| out[p].0);
            let next = out.get(k + 1).map(|n| n.0);
            let opening = !prev.is_some_and(|p| p.is_alphanumeric())
                && next.is_some_and(|n| !n.is_whitespace());
            let closing = !next.is_some_and(|n| n.is_alphanumeric())
                && prev.is_some_and(|p| !p.is_whitespace());
            if opening || closing {
                continue;
            }
        }
        kept.push((c, literal));
    }
    // Smart punctuation: a run of hyphens is dashes, and `...` is an ellipsis; none of them survives into an id, and a single `-` does.
    let mut text = String::new();
    let mut k = 0;
    while k < kept.len() {
        let (c, literal) = kept[k];
        if !literal && c == '-' {
            let run = kept[k..]
                .iter()
                .take_while(|&&(x, l)| x == '-' && !l)
                .count();
            // A run of two or more is dashes (`---` em, `--` en, and a mix for the other lengths), all of them dropped; one stays a hyphen.
            if run == 1 {
                text.push('-');
            }
            k += run;
            continue;
        }
        if !literal
            && c == '.'
            && kept[k..].len() >= 3
            && kept[k..k + 3].iter().all(|&(x, l)| x == '.' && !l)
        {
            k += 3;
            continue;
        }
        text.push(c);
        k += 1;
    }
    text
}

fn matching_bracket(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (j, &c) in chars.iter().enumerate().skip(open) {
        match c {
            '\\' => {}
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
    }
    None
}

fn matching_paren(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (j, &c) in chars.iter().enumerate().skip(open) {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
    }
    None
}

fn decode_entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        _ => {
            let n = name.strip_prefix('#')?;
            let code = match n.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok()?,
                None => n.parse().ok()?,
            };
            char::from_u32(code)
        }
    }
}

/// The id mdBook gives a heading of this text (before repeats are numbered).
pub fn id_of(text: &str) -> String {
    let mut id = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' || c == '-' {
            id.extend(c.to_lowercase());
        } else if c.is_whitespace() {
            id.push('-');
        }
    }
    id
}

/// The anchors an HTML element of this line makes: `id="…"` on any element, and `name="…"` on an `<a>`.
fn html_anchors(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(lt) = rest.find('<') {
        let after = &rest[lt + 1..];
        let Some(gt) = after.find('>') else { break };
        let tag = &after[..gt];
        if tag.starts_with(|c: char| c.is_ascii_alphabetic()) {
            let is_a = tag.starts_with("a ") || tag.starts_with("a\t");
            for attr in ["id", "name"] {
                if attr == "name" && !is_a {
                    continue;
                }
                if let Some(v) = attribute(tag, attr) {
                    out.push(v);
                }
            }
        }
        rest = &after[gt + 1..];
    }
    out
}

/// The value of `attr="…"` (or `'…'`) in the text of a tag, when it is an attribute of its own and not the end of another name.
fn attribute(tag: &str, attr: &str) -> Option<String> {
    let mut from = 0;
    while let Some(p) = tag[from..].find(attr) {
        let at = from + p;
        let before_ok = at == 0 || tag[..at].ends_with([' ', '\t', '\n']);
        let rest = &tag[at + attr.len()..];
        let rest = rest.trim_start();
        if before_ok {
            if let Some(eq) = rest.strip_prefix('=') {
                let eq = eq.trim_start();
                let quote = eq.chars().next()?;
                if quote == '"' || quote == '\'' {
                    let body = &eq[1..];
                    let end = body.find(quote)?;
                    return Some(body[..end].to_string());
                }
            }
        }
        from = at + attr.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASES: &str = include_str!("../../../tests/doc-links/anchor-cases.md");
    const BUILT: &str = include_str!("../../../tests/doc-links/anchor-cases.ids");

    /// The ids of the real build, recorded by `tests/doc-links/README.md`'s command: one per line, in the order of the page, headings first
    /// (a line `heading<TAB>id`), then the other anchors (`element<TAB>id`).
    fn recorded() -> (Vec<String>, Vec<String>) {
        let (mut headings, mut others) = (Vec::new(), Vec::new());
        for l in BUILT
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        {
            let (kind, id) = l
                .split_once('\t')
                .expect("a recorded line is `kind<TAB>id`");
            match kind {
                "heading" => headings.push(id.to_string()),
                _ => others.push(id.to_string()),
            }
        }
        (headings, others)
    }

    /// **The derivation is held to the built book, not to itself** (RFC-0.57-011 criterion 4). The ids in `anchor-cases.ids` were read from the HTML
    /// that `mdbook build` wrote for `anchor-cases.md`; this test derives them again from the Markdown and compares them, heading by heading.
    #[test]
    fn the_derivation_gives_the_ids_of_the_built_book() {
        let (headings, others) = recorded();
        let derived = anchors(CASES).expect("the cases page has no setext heading");
        for id in headings.iter().chain(others.iter()) {
            assert!(
                derived.contains(id),
                "the built book has `{id}` and the derivation does not: {derived:?}"
            );
        }
        // And the other way: nothing is derived that the book does not have, so a link to it cannot pass while being dead.
        let built: BTreeSet<&String> = headings.iter().chain(others.iter()).collect();
        for id in &derived {
            assert!(
                built.contains(id),
                "the derivation gives `{id}` and the built book does not have it"
            );
        }
    }

    /// The four headings the RFC names, each with its id as the book has it: a dash, a slash, a code word and an umlaut.
    #[test]
    fn a_dash_a_slash_a_code_word_and_an_umlaut() {
        let a = anchors("## Step 5 — the dash\n## Read/write and a-b\n## The `fjell-abi` crate and `code_word`\n## Über Straße\n").unwrap();
        for id in [
            "step-5--the-dash",
            "readwrite-and-a-b",
            "the-fjell-abi-crate-and-code_word",
            "über-straße",
        ] {
            assert!(a.contains(id), "{id} is not derived: {a:?}");
        }
    }

    /// GitHub's rule is not the book's: it would keep the dash out of `--` and number a repeat differently. A link written for GitHub fails here.
    #[test]
    fn the_rule_is_the_books_and_not_githubs() {
        let a = anchors("## Step 5 — the dash\n").unwrap();
        assert!(
            !a.contains("step-5-the-dash"),
            "GitHub's form must not pass: {a:?}"
        );
    }

    /// Found on the real book (`history/changelog-0.0x.md`): an id that an earlier heading already has, **by its own text**, is skipped.
    #[test]
    fn a_number_that_is_taken_by_another_heading_is_skipped() {
        let a = anchors("### New crates (2)\n### New crates\n### New crates\n### New crates\n")
            .unwrap();
        assert_eq!(
            a.iter().map(String::as_str).collect::<Vec<_>>(),
            ["new-crates", "new-crates-1", "new-crates-2", "new-crates-3"]
        );
    }

    #[test]
    fn a_repeated_heading_is_numbered_from_one() {
        let a = anchors("## Same\n## Same\n## Same\n").unwrap();
        assert_eq!(
            a.iter().map(String::as_str).collect::<Vec<_>>(),
            ["same", "same-1", "same-2"]
        );
    }

    #[test]
    fn a_heading_in_a_code_fence_is_not_an_anchor() {
        let a = anchors("```\n## Not a heading\n```\n## Real\n").unwrap();
        assert!(a.contains("real") && !a.contains("not-a-heading"), "{a:?}");
    }

    #[test]
    fn an_id_and_an_anchor_name_are_anchors_and_a_name_on_another_element_is_not() {
        let a = anchors("<a id=\"n21\"></a> text <a name='old'></a>\n<div id=\"d\"></div>\n<span name=\"no\"></span>\n").unwrap();
        assert!(
            a.contains("n21") && a.contains("old") && a.contains("d") && !a.contains("no"),
            "{a:?}"
        );
    }

    #[test]
    fn a_setext_heading_is_refused_by_name_and_a_rule_under_a_blank_line_is_not() {
        let e = anchors("Title\n=====\n").unwrap_err();
        assert!(e.contains("setext") && e.contains("Title"), "{e}");
        assert!(anchors("text\n\n---\n\n## H\n").is_ok());
        assert!(anchors("| a | b |\n|---|---|\n").is_ok());
        assert!(anchors("- item\n---\n").is_ok());
    }

    #[test]
    fn a_closing_run_of_hashes_is_not_part_of_the_id() {
        let a = anchors("## Closed ##\n").unwrap();
        assert!(a.contains("closed"), "{a:?}");
    }

    /// With `mdbook` on the PATH the recorded ids are re-read from a fresh build, so the record cannot drift from the tool that is pinned. Where
    /// `mdbook` is not installed the test says so and does not stand in for the recorded comparison above, which always runs.
    #[test]
    fn the_recorded_ids_are_those_of_a_fresh_build_when_mdbook_is_present() {
        let version = std::process::Command::new("mdbook")
            .arg("--version")
            .output();
        let Ok(v) = version else {
            eprintln!(
                "mdbook is not installed: the recorded ids of the built book were compared, a fresh build was not made"
            );
            return;
        };
        let v = String::from_utf8_lossy(&v.stdout).to_string();
        let dir = std::env::temp_dir().join(format!("fjell-anchors-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("book.toml"),
            "[book]\ntitle = \"t\"\nsrc = \"src\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/SUMMARY.md"), "# T\n\n- [A](a.md)\n").unwrap();
        std::fs::write(dir.join("src/a.md"), CASES).unwrap();
        let built = std::process::Command::new("mdbook")
            .arg("build")
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(
            built.status.success(),
            "mdbook build failed: {}",
            String::from_utf8_lossy(&built.stderr)
        );
        let html = std::fs::read_to_string(dir.join("book/a.html")).unwrap();
        let mut ids: Vec<String> = Vec::new();
        for part in html.split("<h").skip(1) {
            if let Some(p) = part.find(" id=\"") {
                let rest = &part[p + 5..];
                if part[..p].len() <= 1 {
                    if let Some(end) = rest.find('"') {
                        ids.push(rest[..end].to_string());
                    }
                }
            }
        }
        let (headings, _) = recorded();
        assert_eq!(
            ids,
            headings,
            "the recorded heading ids differ from what {} builds now",
            v.trim()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// **Every page of the real book.** For each `docs/src/**/*.md` the anchors derived here are compared with the ids of the page that `mdbook build`
    /// wrote in `docs/book/`: each heading id the build has, the derivation has, and nothing else is derived. It reads a build, so it is run by hand
    /// after one (`cd docs && mdbook build`, then `cargo test -p fjell-consistency-check --lib -- --ignored every_page`); it is what the RFC's
    /// "heading with a dash, a slash, a code word and an umlaut" was read from, on the 208 pages and not on four.
    #[test]
    #[ignore = "needs docs/book from a fresh `mdbook build`"]
    fn every_page_of_the_real_book_has_the_anchors_the_derivation_gives() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "md") {
                    out.push(p);
                }
            }
        }
        let root = std::path::Path::new("../..");
        let mut pages = Vec::new();
        walk(&root.join("docs/src"), &mut pages);
        let (mut checked, mut headings) = (0, 0);
        for md in pages {
            let rel = md
                .strip_prefix(root.join("docs/src"))
                .unwrap()
                .to_string_lossy()
                .to_string();
            if rel == "SUMMARY.md" {
                continue;
            }
            let html_rel = match rel.strip_suffix("README.md") {
                Some(dir) => format!("{dir}index.html"),
                None => format!("{}.html", rel.strip_suffix(".md").unwrap()),
            };
            let html = std::fs::read_to_string(root.join("docs/book").join(&html_rel))
                .unwrap_or_else(|e| panic!("no built page {html_rel}: {e}"));
            let mut built: BTreeSet<String> = BTreeSet::new();
            for part in html.split("<h").skip(1) {
                let head: String = part.chars().take(120).collect();
                if head.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                    if let Some(p) = head.find(" id=\"") {
                        let rest = &head[p + 5..];
                        if let Some(end) = rest.find('"') {
                            built.insert(rest[..end].to_string());
                        }
                    }
                }
            }
            let text = std::fs::read_to_string(&md).unwrap();
            let derived = anchors(&text).unwrap_or_else(|e| panic!("{rel}: {e}"));
            for id in &built {
                assert!(
                    derived.contains(id),
                    "{rel}: the built page has the heading id `{id}` and the derivation does not"
                );
            }
            headings += built.len();
            // A derived id must be a heading or an element id of the built page; anything else is a link that would pass and be dead.
            for id in &derived {
                let as_heading = built.contains(id);
                let as_attr = html.contains(&format!("id=\"{id}\""))
                    || html.contains(&format!("name=\"{id}\""));
                assert!(
                    as_heading || as_attr,
                    "{rel}: the derivation gives `{id}` and the built page has no such id"
                );
            }
            checked += 1;
        }
        eprintln!("{checked} pages, {headings} heading ids, each equal");
        assert!(
            checked > 150,
            "only {checked} pages were found: the test read the wrong place"
        );
    }
}
