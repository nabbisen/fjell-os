//! RFC-0.56-003 Item A (D1-D4): **a release record is held to the evidence its own handoff requires.**
//!
//! `docs/src/releasing/release-handoff.md` section 4 lists what a record carries -- thirteen numbered items. Three had an instrument
//! (item 2 the exit-criteria table, item 10 criterion 9's two run ids, item 13 the cut review). **Item 9, the clean-clone check, had none,** and nine
//! records since it entered the document (`0.42.0`-`0.44.0`, `0.49.0`-`0.54.0`) carry no trace of it; four of those were the architect's own cuts.
//! This is the part that reads the rest.
//!
//! **What it judges, and where each figure comes from -- none is typed here:**
//!
//! * **The population is section 4's numbered items, read from the document** (D2). The items are the lines of that section that begin
//!   `N. ` at the left margin. A fourteenth item makes every record at or above the floor red until it anchors fourteen -- shown by a test on a
//!   scratch handoff, because a count typed into a checker is the E-125 shape. No title is typed either: the failure text quotes the item's own first line.
//! * **The criterion the parse is held to (RFC-0.57-003 D1): the items it reads are exactly the lines a reader of the published page counts as numbered
//!   items.** Three clauses serve it, and none is a list of spellings, because a list of spellings is never finished:
//!   1. *One comparison, no shape.* From the first `N. ` line to the end of the section (the heading `## 4.1` ends it) every non-blank line is **either**
//!      `N. ` at column 0 **or** indented to at least the open item's content column. Anything else is refused, whatever it looks like (RFC-0.57-003
//!      D3b). The margin is the case where the indent is 0. The intro before the first item, and the notes under `## 4.1`, are outside the region.
//!   2. *The column is carried, never typed.* The parse keeps one integer, the width of the open item's own marker (3 for items 1-9, 4 for 10-13).
//!      **An item's marker is followed by exactly one space** and a second is refused, so `digits + 2` is the renderer's column exactly and nothing
//!      has to be computed around it. A line indented at or beyond the column is the item's own continuation or nested list: the renderer and the parse agree.
//!   3. *There is no standalone rule for `N) ` and no shape test.* A `12) x` is refused at the margin because anything is, and judged by its column when indented -- as the
//!      real document's `    12).** At the cut, by` requires.
//!
//!   Four **false refusals** are accepted by design -- a thematic break (`---`), a fenced code block, a note written between two items at the margin, and a
//!   wrapped line indented short of its item with no blank line before it (which the renderer would join to the item) -- and the refusal says where each goes.
//!   **Not covered:** that this is how the renderer reads the page (it is this project's reading, with no Markdown
//!   parser behind it: the checker has no third-party dependency), and that the items are the right ones.
//! * **A parse that finds nothing refuses.** This is the first parser of `release-handoff.md`; one that returned an empty list would hold every
//!   record to zero items and pass. So the parse **fails** -- with the reason -- when the section is absent or appears twice, has no numbered item,
//!   numbers them with a gap or a repeat, or contains, after its first item, a line at the margin that is not an item.
//! * **An anchor is a row of the record's `## Required evidence` section** -- the shape `exit_criteria` uses for an evidence cell:
//!   `| # | Item | Where in this record |`, one row per item number, whose third cell is non-empty and not a placeholder. The cell says *where* in the
//!   record the item's evidence is (a heading, a header line, a table), or *why there is none* (item 7 is "if and only if"; "none -- no gate was
//!   red" is an anchor, a bare `n/a` is not).
//! * **The floor is written, not derived** (D3), and injected into [`evaluate`] so a test states what a constructed record contains. A floor
//!   derived as "the first record to carry every anchor" is undefined until one does, and so is satisfied by none ever doing -- when the
//!   floor was written nothing satisfied this requirement, which is exactly why deriving it would have made it unsatisfiable. Records below it are not asked and not back-filled.
//! * **An omission is an exemption with a reason, and it goes stale** (D4): hand-written, one reason each, **naming the items** it covers (a
//!   record exempt "as a whole" would also hide an item added to section 4 later), and red once it is no longer true -- the record now anchors
//!   them, or is below the floor, or does not exist, or the exemption names an item the handoff does not have.
//!
//! **Not covered, and said in the PASS line:** that the anchor is *true* -- a record satisfies this by writing the words, and a clean clone that was
//! never run can be anchored. What it removes is the *silent* omission. Nor whether section 4's items are the right ones.

use crate::exit_criteria::{cells, is_evidence};
use crate::release_records::version_key;
use std::collections::{BTreeMap, BTreeSet};

/// The written floor (D3). Not derived; see the module docs.
pub const FLOOR: &str = "0.56.0";

/// The heading, in a release record, of the table that anchors section 4's items.
pub const RECORD_SECTION: &str = "## Required evidence";

/// One exemption: a record at or above the floor that does not anchor `items`, with the reason.
pub struct Exemption<'a> {
    pub version: &'a str,
    pub items: &'a [u32],
    pub reason: &'a str,
}

/// Section 4 of `release-handoff.md`: `item number -> the item's first line` (the quoted text of a failure). `Err` -- never an empty `Ok` -- when
/// the section cannot be read as a numbered list; see the module docs.
pub fn items_of_handoff(handoff: &str) -> Result<BTreeMap<u32, String>, String> {
    let headings: Vec<usize> = handoff
        .lines()
        .enumerate()
        .filter(|(_, l)| l.starts_with("## ") && l.contains("Required evidence"))
        .map(|(i, _)| i)
        .collect();
    let start = match headings.as_slice() {
        [one] => *one,
        [] => return Err("release-handoff.md has no `## ... Required evidence` heading, so section 4 was not found and there is nothing to hold a record to: a renamed section is a failure, not a pass over nothing".into()),
        many => return Err(format!("release-handoff.md has {} headings containing `Required evidence` (lines {}); which one is section 4 is ambiguous, and guessing would hold records to the wrong list", many.len(), many.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join(", "))),
    };
    let mut items = BTreeMap::new();
    let mut seen = Vec::new();
    // The open item's content column: the width of its own marker (`N. `), carried, never a constant -- items 1-9 have 3, items 10-13 have 4.
    let mut column = 0usize;
    for line in handoff.lines().skip(start + 1) {
        if line.starts_with("## ") {
            break;
        }
        if let Some((n, rest)) = numbered_at_margin(line) {
            // exactly one space after the dot (D3b): then `digits + 2` IS the renderer's content column, and nothing has to be computed
            if rest.starts_with(char::is_whitespace) {
                return Err(spacing_refusal(line));
            }
            seen.push(n);
            column = line.len() - rest.len();
            items.entry(n).or_insert_with(|| first_line(rest));
        } else if seen.is_empty() || line.trim().is_empty() {
            // the intro, before the first item, is outside the region; a blank line separates paragraphs and is not content
        } else if indent_width(line) < column {
            // D3b, the whole rule: after the first item every non-blank line is `N. ` at column 0 or is indented to the open item's content column.
            // No shape of the line is consulted, so there is no list of spellings to finish. The margin is the case where the indent is 0.
            let open = *seen.last().expect("an item is open");
            return Err(if indent_width(line) == 0 {
                margin_refusal(line, seen.len() as u32 + 1)
            } else {
                column_refusal(line, open, column)
            });
        }
    }
    if seen.is_empty() {
        return Err("release-handoff.md section 4 has no numbered item (`N. ` at the left margin), so the population is empty and every record would trivially anchor every one of zero items: refused, not passed".into());
    }
    let want: Vec<u32> = (1..=seen.len() as u32).collect();
    if seen != want {
        return Err(format!(
            "release-handoff.md section 4's items are numbered {seen:?}, not 1..={} in order without a gap or a repeat, so the population cannot be trusted to be the whole list",
            seen.len()
        ));
    }
    Ok(items)
}

fn numbered_at_margin(line: &str) -> Option<(u32, &str)> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = line[digits..].strip_prefix(". ")?;
    Some((line[..digits].parse().ok()?, rest))
}

/// The width of a line's leading whitespace in columns, a tab advancing to the next multiple of four (how the renderer reads it).
/// Spaces and tabs only: no other whitespace indents on the page.
fn indent_width(line: &str) -> usize {
    let mut w = 0;
    for c in line.chars() {
        match c {
            ' ' => w += 1,
            '\t' => w = (w / 4 + 1) * 4,
            _ => break,
        }
    }
    w
}

/// The refusal of D3b for an indented line: indented *below* the open item's content column. The renderer puts it outside that item, so the page shows it
/// beside the list, and whether a reader then counts it as one more item cannot be known from the line.
fn column_refusal(line: &str, item: u32, column: usize) -> String {
    format!(
        "release-handoff.md section 4 has a line indented {} column(s) ({:?}), below item {item}'s content column {column} -- after the first item every line is `N. ` at the margin or is indented to the open item's content column, \
         because the renderer puts a line short of it outside item {item}, and whether a reader of the published page counts it as one more item cannot be known from the line, so an item written so would be silently left out of the population and every record held to fewer. \
         Write it `N. ` at the margin if it is an item, indent it to column {column} or beyond if it is part of item {item}, or put it below the list under the `## 4.1` heading if it is a note. \
         (This also refuses, by design, a wrapped line indented short of its item with no blank line before it, which the renderer would join to the item: indent it.)",
        indent_width(line),
        line.trim_start().chars().take(60).collect::<String>()
    )
}

/// The refusal of a marker followed by more than one space (D3b): `1.  text` has a content column the page measures from the text, not from the marker, so the
/// one form allowed is the one where the marker's width is the column.
fn spacing_refusal(line: &str) -> String {
    format!(
        "release-handoff.md section 4 has an item whose marker is followed by more than one space ({:?}) -- write exactly one space after the dot (`N. text`): the renderer measures a \
         line's content column from the first character of the text, so with two spaces a sub-bullet indented to the marker's width would sit outside the item on the page and inside it for this parse",
        line.chars().take(60).collect::<String>()
    )
}

/// The refusal of D2: after the first `N. ` item, **anything** at the left margin that is not `N. ` -- not a list of spellings. The page renders such a
/// line outside the list or as a new block, and whether a reader then counts it as one more item cannot be known from the line.
fn margin_refusal(line: &str, next: u32) -> String {
    format!(
        "release-handoff.md section 4 has a line at the left margin, after the first item, that is not `N. ` ({:?}) -- from the first item to the end of the section the left margin is reserved for the numbered items, because \
         whether a reader of the published page counts this line as item {next} cannot be known from the line, and an item written so would be silently left out of the population and every record held to fewer. \
         Write it `N. ` at the margin if it is an item, indent it into the item it belongs to if it is part of one, or put it below the list under the `## 4.1` heading if it is a note. \
         (This also refuses, by design, a thematic break `---`, a fenced code block and a note written between two items at the margin: each is indented into its item, or placed under `## 4.1`.)",
        line.chars().take(60).collect::<String>()
    )
}

fn first_line(rest: &str) -> String {
    let t: String = rest.trim().chars().take(90).collect();
    t
}

/// A record's anchors: `item number -> the row carries a non-placeholder third cell`. `None` when the record has no `## Required evidence`
/// section. Rows are those of the contiguous `| N | ... |` lines under it, up to the next `## ` heading.
pub fn rows_of_record(record: &str) -> Option<Vec<(u32, bool)>> {
    let mut in_section = false;
    let mut found = false;
    let mut out = Vec::new();
    for line in record.lines() {
        if line.starts_with("## ") {
            if in_section {
                break;
            }
            in_section = line.starts_with(RECORD_SECTION);
            found |= in_section;
            continue;
        }
        if !in_section || !line.trim_start().starts_with('|') {
            continue;
        }
        let c = cells(line);
        let Some(n) = c.first().and_then(|x| x.parse::<u32>().ok()) else {
            continue;
        };
        out.push((n, is_evidence(c.get(2).map(String::as_str).unwrap_or(""))));
    }
    found.then_some(out)
}

/// Which of `items` the record does not anchor (no row, or a row with a placeholder), in order.
pub fn missing(record: &str, items: &BTreeSet<u32>) -> Vec<u32> {
    let rows = rows_of_record(record).unwrap_or_default();
    items
        .iter()
        .copied()
        .filter(|n| !rows.iter().any(|(m, ok)| m == n && *ok))
        .collect()
}

#[derive(Debug)]
pub struct Report {
    /// The items read from the handoff -- the number the PASS line prints.
    pub items: usize,
    pub records: usize,
    pub floor: String,
    pub below_floor: usize,
    /// At or above the floor and anchoring every item.
    pub carrying: usize,
    /// `(version, items, reason)`.
    pub exempt: Vec<(String, Vec<u32>, String)>,
}

/// Judge every record. `records` is `(version, text)`; `handoff` is `release-handoff.md`; `floor` is a bare tag (the caller passes [`FLOOR`]).
pub fn evaluate(
    records: &[(String, String)],
    handoff: &str,
    exemptions: &[Exemption<'_>],
    floor: &str,
) -> Result<Report, Vec<String>> {
    let floor_key = version_key(floor).expect("the floor is a bare tag");
    let titles = items_of_handoff(handoff).map_err(|e| vec![e])?;
    let items: BTreeSet<u32> = titles.keys().copied().collect();
    let mut problems = Vec::new();
    let (mut records_n, mut below, mut carrying) = (0usize, 0usize, 0usize);
    let mut exempt_used = Vec::new();
    for (v, text) in records {
        let Some(k) = version_key(v) else { continue };
        records_n += 1;
        if k < floor_key {
            below += 1;
            continue;
        }
        let miss = missing(text, &items);
        let ex = exemptions.iter().find(|e| e.version == v);
        if miss.is_empty() {
            carrying += 1;
            if let Some(e) = ex {
                problems.push(format!("stale exemption for {v}: it now anchors every item of section 4, so the exemption (\"{}\") is retired", e.reason));
            }
            continue;
        }
        let quoted = miss
            .iter()
            .map(|n| format!("item {n} (\"{}\")", titles[n]))
            .collect::<Vec<_>>()
            .join("; ");
        match ex {
            None => problems.push(format!(
                "release record {v}: its `{RECORD_SECTION}` section {} -- no anchor for {quoted}. release-handoff.md section 4 says a record carries each; from {floor} a record has a row for each, naming where in the record it is (or why there is none), or an exemption with a reason is written for it",
                if rows_of_record(text).is_none() { "does not exist" } else { "does not anchor every item" },
            )),
            Some(e) => {
                let unlisted: Vec<u32> = miss.iter().copied().filter(|n| !e.items.contains(n)).collect();
                let now_anchored: Vec<u32> = e.items.iter().copied().filter(|n| !miss.contains(n)).collect();
                if !unlisted.is_empty() {
                    problems.push(format!("release record {v}: no anchor for {quoted}; its exemption covers only item(s) {:?}, so {unlisted:?} is red", e.items));
                }
                if !now_anchored.is_empty() {
                    problems.push(format!("stale exemption for {v}: item(s) {now_anchored:?} are anchored now, so that part of the exemption (\"{}\") is retired", e.reason));
                }
                if unlisted.is_empty() && now_anchored.is_empty() {
                    exempt_used.push((v.to_string(), e.items.to_vec(), e.reason.to_string()));
                }
            }
        }
    }
    let mut named = BTreeSet::new();
    for e in exemptions {
        if !named.insert(e.version) {
            problems.push(format!(
                "two exemptions for {}: one entry per record, listing its items",
                e.version
            ));
        }
        match records.iter().find(|(v, _)| v == e.version).and_then(|(v, _)| version_key(v)) {
            None => problems.push(format!("stale exemption for {}: there is no such release record", e.version)),
            Some(k) if k < floor_key => problems.push(format!("stale exemption for {}: it is below the floor {floor}, which is not asked for anchors", e.version)),
            Some(_) => {}
        }
        if e.reason.trim().is_empty() {
            problems.push(format!("exemption for {} has no reason: an exemption without one is a record, not an exception", e.version));
        }
        if e.items.is_empty() {
            problems.push(format!(
                "exemption for {} names no item: it must say which anchors are omitted",
                e.version
            ));
        }
        for n in e.items {
            if !items.contains(n) {
                problems.push(format!(
                    "stale exemption for {}: section 4 has no item {n}",
                    e.version
                ));
            }
        }
    }
    if problems.is_empty() {
        Ok(Report {
            items: items.len(),
            records: records_n,
            floor: floor.to_string(),
            below_floor: below,
            carrying,
            exempt: exempt_used,
        })
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A constructed `release-handoff.md`: `n` numbered items in section 4, a trailing note **under `## 4.1`** (where D4 puts a section 4 note -- never at
    /// the margin of the list, which D2 reserves), an item-shaped line in the next section that must not count, and a numbered line *before* section 4
    /// that must not either.
    fn handoff(n: u32) -> String {
        handoff_with(n, "")
    }

    /// One fixture item: its first line and a continuation **indented to the item's own content column** (3 for items 1-9, 4 for 10-13 -- derived from the
    /// marker's width, never typed). The fixture used to indent every continuation three spaces, which is short of the column for items 10-13 (RFC-0.57-003
    /// Amendment 1: the fixture was wrong, not the rule).
    fn item_text(i: u32) -> String {
        let pad = " ".repeat(i.to_string().len() + 2);
        format!("{i}. The **item {i}** text\n{pad}continued, indented.\n")
    }

    /// The same, with `after_items` spliced in immediately after the last item and still inside section 4's list region.
    fn handoff_with(n: u32, after_items: &str) -> String {
        let mut s = String::from(
            "# h\n\n1. not section four\n\n## 4. Required evidence\n\nThe record carries:\n\n",
        );
        for i in 1..=n {
            s.push_str(&item_text(i));
        }
        s.push_str(after_items);
        s.push_str("\n## 4.1 How a record anchors them\n\nprose\n\n## 5. Prohibited\n\n1. also not section four\n");
        s
    }

    /// A constructed record carrying a `## Required evidence` row for each of `rows`.
    fn record(rows: &[u32]) -> String {
        let mut s = String::from(
            "# r\n\n## Required evidence\n\n| # | Item | Where in this record |\n|---|---|---|\n",
        );
        for i in rows {
            s.push_str(&format!("| {i} | item | `## Somewhere {i}` |\n"));
        }
        s.push_str("\n## Next\n\n| 99 | not | this |\n");
        s
    }
    fn full(n: u32) -> Vec<u32> {
        (1..=n).collect()
    }
    fn rec(v: &str, t: String) -> (String, String) {
        (v.to_string(), t)
    }
    const F: &str = "0.56.0";

    #[test]
    fn the_population_is_section_four_and_nothing_before_or_after_it() {
        let items = items_of_handoff(&handoff(13)).unwrap();
        assert_eq!(items.keys().copied().collect::<Vec<_>>(), full(13));
        assert!(
            items[&9].contains("item 9"),
            "the quoted text is the item's own first line"
        );
    }

    /// The parse is held to the **real** document: thirteen items, numbered `1..=13`. (The count is typed here, in the test that holds the parse
    /// to the document, and nowhere in the checker -- when section 4 grows this test is the one that says so.)
    #[test]
    fn the_parse_reads_the_current_release_handoff() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/src/releasing/release-handoff.md");
        let items = items_of_handoff(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(items.keys().copied().collect::<Vec<_>>(), full(13));
        assert!(
            items[&9].contains("clean-clone check"),
            "item 9 is the one nine records omitted: {:?}",
            items[&9]
        );
    }

    /// **Restated by D3 (criterion 5); the name is kept.** The reserved margin does not reach an indented continuation: a line that looks like an item
    /// (a list marker, a digit, a bold number, even `3)`) but is indented **to its open item's content column or beyond** is the item's own prose or
    /// nested list -- the renderer puts it inside the item, the parse reads it inside the item, and the two agree. Each item gets the lines at *its own*
    /// column, which is its marker's width (3 for items 1-9, 4 for 10-13). Section 4 has such lines: the numbered list inside item 10, `    1. ` to `    4. `.
    /// What D3 narrowed is the other direction, which `a_three_space_sub_bullet_is_inside_item_nine_and_outside_item_thirteen` carries.
    #[test]
    fn indented_continuations_that_look_like_items_are_left_alone() {
        let mut h = String::from("# h\n\n## 4. Required evidence\n\nThe record carries:\n\n");
        for i in 1..=13u32 {
            let pad = " ".repeat(i.to_string().len() + 2);
            h.push_str(&format!(
                "{i}. The **item {i}** text\n{pad}continued, indented.\n{pad}- a sub-bullet\n{pad}2026 was the year\n{pad}**14.** bold, indented\n{pad}3) not an item\n{pad}  - deeper still\n"
            ));
        }
        h.push_str("\n## 4.1 How a record anchors them\n\nprose\n");
        assert_eq!(items_of_handoff(&h).unwrap().len(), 13);
    }

    /// **Criterion 4, D3's two halves against one line.** `   - a sub-bullet` (three spaces) is GREEN under item 9, whose content column is 3, and RED
    /// under item 13, whose content column is 4, with the parse still reading 13 in the green case. A constant threshold passes in one direction only, so this
    /// is the criterion rather than a restatement of D3. The refusal says which item, which column and how far short the line is.
    #[test]
    fn a_three_space_sub_bullet_is_inside_item_nine_and_outside_item_thirteen() {
        let line = "   - a sub-bullet\n";
        let under_9 = handoff(13).replace(&item_text(9), &format!("{}{line}", item_text(9)));
        assert_ne!(under_9, handoff(13), "the line was placed");
        assert_eq!(
            items_of_handoff(&under_9).unwrap().len(),
            13,
            "green under item 9"
        );
        let e = items_of_handoff(&handoff_with(13, line)).unwrap_err();
        assert!(
            e.contains("- a sub-bullet") && e.contains("item 13") && e.contains("content column 4"),
            "red under item 13: {e}"
        );
        // and the same line under item 10, 11, 12 -- the other two-digit markers -- is red there too
        for n in [10, 11, 12] {
            let under = handoff(13).replace(&item_text(n), &format!("{}{line}", item_text(n)));
            let e = items_of_handoff(&under).unwrap_err();
            assert!(e.contains(&format!("item {n}")), "item {n}: {e}");
        }
    }

    /// The column is the **open item's** marker width, derived for every item and never typed as a number: one space short of it is refused, at it is
    /// not. Nothing here is the constant 3 or 4.
    #[test]
    fn the_content_column_is_the_open_items_own_marker_width_for_every_item() {
        for item in 1..=13u32 {
            let column = item.to_string().len() + 2;
            for (indent, ok) in [(column - 1, false), (column, true), (column + 1, true)] {
                let line = format!("{}- a sub-bullet\n", " ".repeat(indent));
                let marker = item_text(item);
                let h = handoff(13).replace(&marker, &format!("{marker}{line}"));
                let r = items_of_handoff(&h);
                assert_eq!(
                    r.is_ok(),
                    ok,
                    "item {item}, content column {column}, line indented {indent}: {r:?}"
                );
            }
        }
    }

    /// The region starts at the first `N. ` line, so a FIRST item written in another spelling cannot start it silently: item 1 is then missing and the
    /// numbering check refuses (`[2, 3, ..]`, not `1..=n`), where the standalone `N) ` rule this replaced used to refuse it by shape. Shown for the spellings
    /// the RFC measured, with the control that the same document with `1. ` parses.
    #[test]
    fn a_first_item_in_another_spelling_is_a_gap_and_not_a_silent_start() {
        for first in [
            "1) The **item 1** text",
            "(1) The **item 1** text",
            "#1 The **item 1** text",
            "Item 1: The **item 1** text",
            "- The **item 1** text",
        ] {
            let h = handoff(13).replace("1. The **item 1** text", first);
            assert_ne!(h, handoff(13), "{first:?} was placed");
            let e = items_of_handoff(&h).unwrap_err();
            assert!(e.contains("numbered [2, 3,"), "{first:?}: {e}");
        }
        assert_eq!(items_of_handoff(&handoff(13)).unwrap().len(), 13);
    }

    /// A tab in the indent advances to the next multiple of four, as the renderer reads it -- so a tab-indented sub-bullet is at item 13's column (4) and
    /// inside it, and a tab after two spaces does not overshoot.
    #[test]
    fn a_tab_in_the_indent_advances_to_the_next_multiple_of_four() {
        for (line, w) in [
            ("\t- x", 4),
            (" \t- x", 4),
            ("  \t- x", 4),
            ("    \t- x", 8),
            ("   - x", 3),
            ("- x", 0),
        ] {
            assert_eq!(indent_width(line), w, "{line:?}");
        }
        assert_eq!(
            items_of_handoff(&handoff_with(13, "\t- a tab-indented sub-bullet\n"))
                .unwrap()
                .len(),
            13
        );
    }

    /// Only a space and a tab indent on the page. A line led by any other whitespace (a non-breaking space, U+3000 from a Japanese input method) looks
    /// indented in an editor and stands at the margin when rendered, so it is refused however many it has. Found at the round-2 review.
    #[test]
    fn whitespace_that_is_not_a_space_or_a_tab_does_not_indent() {
        for lead in ['\u{00a0}', '\u{3000}', '\u{2003}'] {
            let line = format!("{}(14) A fourteenth item.\n", lead.to_string().repeat(8));
            assert_eq!(indent_width(&line), 0, "{lead:?}");
            assert!(
                items_of_handoff(&handoff_with(13, &line)).is_err(),
                "{lead:?}"
            );
        }
    }

    /// **Criterion 8, D3a both ways.** `12) x` at the margin inside the region is RED (the margin refuses anything); `    12) x` indented to item 13's
    /// content column is GREEN (the renderer nests it in the item); one column short of it is RED (D3). The real document has item-shaped lines like this: the
    /// numbered list inside item 10, `    1. ` to `    4. `. It must still parse to thirteen, and a parse that trusted the shape would read four more.
    #[test]
    fn a_bracketed_number_is_judged_by_its_column_like_every_other_item_shaped_line() {
        assert!(
            items_of_handoff(&handoff_with(13, "12) x\n")).is_err(),
            "at the margin"
        );
        assert_eq!(
            items_of_handoff(&handoff_with(13, "    12) x\n"))
                .unwrap()
                .len(),
            13,
            "indented to item 13's column"
        );
        assert!(
            items_of_handoff(&handoff_with(13, "   12) x\n")).is_err(),
            "one column short of it"
        );
        let doc = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../docs/src/releasing/release-handoff.md"),
        )
        .unwrap();
        for n in 1..=4 {
            assert!(
                doc.contains(&format!("\n    {n}. ")),
                "the regression case moved: item 10's own numbered list, line {n}. If section 4 was reflowed, re-point this test at the item-shaped indented lines that are there; do not delete it"
            );
        }
        assert_eq!(items_of_handoff(&doc).unwrap().len(), 13);
    }

    #[test]
    fn a_parse_that_would_find_nothing_or_the_wrong_thing_refuses() {
        let cases: [(&str, String); 9] = [
            ("no section", "# h\n\n## 4. Evidence\n\n1. x\n".into()),
            (
                "section but no item",
                "# h\n\n## 4. Required evidence\n\nprose only\n\n## 5. Next\n".into(),
            ),
            (
                "a gap",
                handoff(13).replace("\n7. The **item 7**", "\n8. The **item 7**"),
            ),
            (
                "a repeat",
                handoff(3).replace("\n3. The **item 3**", "\n2. The **item 3**"),
            ),
            (
                "no space after the dot (final item)",
                handoff(13).replace("\n13. The **item 13**", "\n13.The **item 13**"),
            ),
            (
                "a dash bullet as a fourteenth item",
                handoff_with(13, "- A fourteenth item.\n"),
            ),
            (
                "a bold-numbered fourteenth item",
                handoff_with(13, "**14.** A fourteenth item.\n"),
            ),
            (
                "another numbering style",
                // the LAST item, so the numbers read stay 1..=2; a `3) ` line at the margin is refused by the margin rule like any line that is not `N. `
                handoff(3).replace("\n3. The", "\n3) The"),
            ),
            (
                "two sections",
                format!("{}\n## 6. Required evidence again\n\n1. y\n", handoff(3)),
            ),
        ];
        for (what, h) in cases {
            let e = items_of_handoff(&h).unwrap_err();
            assert!(!e.is_empty(), "{what}");
            // and through `evaluate`: a refusal is a FAIL with the reason, never an Ok over an empty list
            let r = evaluate(&[rec("0.56.0", record(&[1]))], &h, &[], F).unwrap_err();
            assert_eq!(r, vec![e], "{what}");
        }
        // the control: the same shapes, well-formed, parse
        assert!(items_of_handoff(&handoff(3)).is_ok());
        assert!(items_of_handoff(&handoff(13)).is_ok());
    }

    /// **Criterion 1 and 10 (D3b): one comparison, no shape.** After the first item every non-blank line is `N. ` at column 0 or is indented to the open
    /// item's content column; anything else is refused *whatever it looks like*. One row per spelling the RFC measured -- `(14) ...`, `#14 ...`, a table row,
    /// `Item 14: ...` (green under the enumerations this replaced), `---`, a plain note -- each at **margin, one space and three spaces**, with and without a
    /// blank line before it (the real document's shape is with), each refusal quoting the line and naming the remedies. Item 13's column is 4, so
    /// each at **column 4** is GREEN and the document still parses to 13. The rows left unrefused are collected and named, so a red run says which.
    #[test]
    fn a_line_short_of_the_open_items_column_is_refused_whatever_it_looks_like() {
        let lines = [
            ("parenthesised number", "(14) A fourteenth item."),
            ("hash number", "#14 A fourteenth item."),
            ("table row", "| 14 | A fourteenth item. |"),
            ("`Item N:` label", "Item 14: A fourteenth item."),
            ("thematic break", "---"),
            ("a plain note", "A note that belongs under 4.1."),
            // D3a: `N) ` is refused at the margin because *anything* is, not because of a rule about `)` (criterion 8)
            ("`N) `", "12) A twelfth, written with a bracket."),
            ("a sub-bullet", "- a sub-bullet"),
        ];
        let mut not_refused = Vec::new();
        let mut asked = 0;
        for (what, line) in lines {
            for indent in [0usize, 1, 3] {
                for blank_before in [true, false] {
                    asked += 1;
                    let placed = format!(
                        "{}{}{line}\n",
                        if blank_before { "\n" } else { "" },
                        " ".repeat(indent)
                    );
                    match items_of_handoff(&handoff_with(13, &placed)) {
                        Err(e) => {
                            assert!(
                                e.contains(line),
                                "{what} at {indent}: the refusal must quote the offending line: {e}"
                            );
                            for remedy in ["Write it `N. ` at the margin", "indent it", "below the list under the `## 4.1` heading"] {
                                assert!(e.contains(remedy), "{what} at {indent}: the refusal must name the remedy {remedy:?}: {e}");
                            }
                        }
                        Ok(items) => not_refused.push(format!("{what} at {indent} space(s), blank before: {blank_before} -> parsed as {} items", items.len())),
                    }
                }
            }
            // at item 13's own content column it is the item's own line
            let at_column = format!("\n{}{line}\n", " ".repeat(4));
            assert_eq!(
                items_of_handoff(&handoff_with(13, &at_column))
                    .unwrap()
                    .len(),
                13,
                "{what} at column 4 is inside item 13"
            );
        }
        assert!(
            not_refused.is_empty(),
            "left unread ({} of {asked} placements): {not_refused:#?}",
            not_refused.len()
        );
        // the control: the identical document without the line parses
        assert_eq!(items_of_handoff(&handoff_with(13, "")).unwrap().len(), 13);
    }

    /// **D3b, the second half: exactly one space after the dot.** `9.  text` has a content column the page measures from the text (4), not from the marker
    /// (3), so a bullet at indent 3 under it would sit outside item 9 on the page and inside it for a parse that trusts the marker. The second space is
    /// refused, the message says so, and the control -- one space -- parses.
    #[test]
    fn a_marker_followed_by_two_spaces_is_refused_and_the_message_says_so() {
        for item in [1u32, 9, 10, 13] {
            let two = item_text(item).replacen(&format!("{item}. "), &format!("{item}.  "), 1);
            assert_ne!(two, item_text(item));
            let h = handoff(13).replace(&item_text(item), &two);
            let e = items_of_handoff(&h).unwrap_err();
            assert!(
                e.contains("more than one space") && e.contains("exactly one space"),
                "item {item}: {e}"
            );
            assert!(
                e.contains(&format!("{item}.  The **item {item}** text")),
                "the refusal quotes the line: {e}"
            );
        }
        // the worked case: the bullet that passed before the amendment
        let h = handoff(13).replace(
            &item_text(9),
            "9.  The **item 9** text\n   - a bullet at indent 3\n",
        );
        assert!(items_of_handoff(&h).is_err());
        assert_eq!(items_of_handoff(&handoff(13)).unwrap().len(), 13);
    }

    /// The fourth accepted false refusal, **pinned so it is a decision and not an accident**: a wrapped line indented short of its item with *no blank line
    /// before it*, which the renderer would join to the item as a lazy continuation. Refused, the message tells the writer to indent it; indented, green.
    #[test]
    fn a_wrapped_line_indented_short_of_its_item_is_refused_and_says_to_indent_it() {
        let h = handoff(13).replace(
            &item_text(13),
            "13. The **item 13** text\n  wrapped, two spaces in\n",
        );
        let e = items_of_handoff(&h).unwrap_err();
        assert!(
            e.contains("wrapped, two spaces in")
                && e.contains("indent it")
                && e.contains("wrapped line indented short of its item"),
            "{e}"
        );
        let h = handoff(13).replace(
            &item_text(13),
            "13. The **item 13** text\n    wrapped, at the column\n",
        );
        assert_eq!(items_of_handoff(&h).unwrap().len(), 13);
    }

    /// D2's region is *from the first item to the end of the section*: the intro paragraph before it and a note below the list under `## 4.1` are outside it
    /// and are untouched, whatever they begin with. (The enumeration this replaced refused a digit, a list marker or a bold number at the margin
    /// *anywhere* in the section, intro included.)
    #[test]
    fn the_intro_before_the_first_item_and_the_notes_under_4_1_are_not_in_the_reserved_region() {
        let h = handoff(13)
            .replace(
                "The record carries:\n",
                "The record carries:\n- a bullet in the intro\n2026 was the year\n",
            )
            .replace(
                "prose\n",
                "14 items, and **14.** bold, and - a dash\n---\n(14) all fine below the list\n",
            );
        assert_eq!(items_of_handoff(&h).unwrap().len(), 13);
    }

    #[test]
    fn a_record_missing_item_nine_is_red_naming_it_and_the_same_record_with_the_anchor_passes() {
        let h = handoff(13);
        let without_9: Vec<u32> = full(13).into_iter().filter(|n| *n != 9).collect();
        let e = evaluate(&[rec("0.56.0", record(&without_9))], &h, &[], F).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].contains("item 9 (\"The **item 9** text\")")
                && e[0].contains("0.56.0")
                && !e[0].contains("item 8"),
            "{}",
            e[0]
        );
        let r = evaluate(&[rec("0.56.0", record(&full(13)))], &h, &[], F).unwrap();
        assert_eq!(
            (r.items, r.carrying, r.records, r.below_floor),
            (13, 1, 1, 0)
        );
    }

    #[test]
    fn a_record_with_no_section_is_red_and_says_the_section_does_not_exist() {
        let e = evaluate(
            &[rec("0.56.0", "# r\n\n## Exit criteria\n".into())],
            &handoff(13),
            &[],
            F,
        )
        .unwrap_err();
        assert!(
            e[0].contains("does not exist")
                && e[0].contains("item 1 ")
                && e[0].contains("item 13 "),
            "{}",
            e[0]
        );
    }

    /// RFC-0.56-003 acceptance 3: the population is derived. A fourteenth item turns a record that anchored thirteen red; taking it away again
    /// turns it green, so the redness was the population's and not the edit's.
    #[test]
    fn a_fourteenth_item_turns_a_thirteen_row_record_red_and_removing_it_turns_it_green() {
        let rec13 = [rec("0.56.0", record(&full(13)))];
        assert!(evaluate(&rec13, &handoff(13), &[], F).is_ok());
        let e = evaluate(&rec13, &handoff(14), &[], F).unwrap_err();
        assert!(
            e[0].contains("item 14 ") && !e[0].contains("item 13 "),
            "{}",
            e[0]
        );
        assert!(evaluate(&rec13, &handoff(13), &[], F).is_ok());
        assert_eq!(
            evaluate(&[rec("0.56.0", record(&full(14)))], &handoff(14), &[], F)
                .unwrap()
                .items,
            14
        );
    }

    #[test]
    fn a_record_below_the_floor_is_not_asked_whatever_it_lacks() {
        let recs = [
            rec("0.55.0", "# r\n\nnothing at all\n".into()),
            rec("0.42.0", record(&[])),
        ];
        let r = evaluate(&recs, &handoff(13), &[], F).unwrap();
        assert_eq!((r.records, r.below_floor, r.carrying), (2, 2, 0));
        // the control: the identical text at the floor is red
        assert!(
            evaluate(
                &[rec("0.56.0", "# r\n\nnothing at all\n".into())],
                &handoff(13),
                &[],
                F
            )
            .is_err()
        );
    }

    #[test]
    fn a_placeholder_prose_or_a_row_in_another_section_is_not_an_anchor() {
        let items: BTreeSet<u32> = [1].into();
        for cell in ["", "-", "—", "n/a", "TBD", "**TODO**"] {
            let r = format!(
                "## Required evidence\n\n| # | Item | Where |\n|---|---|---|\n| 1 | x | {cell} |\n"
            );
            assert_eq!(missing(&r, &items), [1], "cell {cell:?}");
        }
        for ok in [
            "`## Somewhere`",
            "none -- no gate was red",
            "n/a -- the header line `**Cut review:**`",
        ] {
            let r = format!(
                "## Required evidence\n\n| # | Item | Where |\n|---|---|---|\n| 1 | x | {ok} |\n"
            );
            assert!(missing(&r, &items).is_empty(), "cell {ok:?}");
        }
        assert_eq!(
            missing(
                "## Required evidence\n\nAll thirteen are present.\n",
                &items
            ),
            [1]
        );
        assert_eq!(
            missing("## Other\n\n| 1 | x | `y` |\n", &items),
            [1],
            "a row under another heading"
        );
        let two: BTreeSet<u32> = [1, 2].into();
        assert_eq!(
            missing(
                "## Required evidence\n\n| 1 | x | `y` |\n\n## Next\n\n| 2 | x | `y` |\n",
                &two
            ),
            [2],
            "a row after the section's end is not its anchor"
        );
        assert_eq!(
            missing(
                "# r\n\n| 2 | x | `y` |\n\n## Required evidence\n\n| 1 | x | `y` |\n",
                &two
            ),
            [2],
            "a row before the section begins is not its anchor"
        );
        assert_eq!(
            missing("## Required evidence\n\n| 1 | x |\n", &items),
            [1],
            "a row with no third cell"
        );
    }

    #[test]
    fn an_exemption_that_is_still_true_passes_and_one_that_is_not_fails() {
        let h = handoff(13);
        let only_9_missing: Vec<u32> = full(13).into_iter().filter(|n| *n != 9).collect();
        let ex = |items: &'static [u32], reason: &'static str| {
            [Exemption {
                version: "0.56.0",
                items,
                reason,
            }]
        };
        // true: the record omits 9, and the exemption says 9 and why
        let r = evaluate(
            &[rec("0.56.0", record(&only_9_missing))],
            &h,
            &ex(&[9], "fixture"),
            F,
        )
        .unwrap();
        assert_eq!((r.carrying, r.exempt.len()), (0, 1));
        assert_eq!(r.exempt[0].1, [9]);
        // stale: the record now anchors 9 -> red, naming the exemption
        let e = evaluate(
            &[rec("0.56.0", record(&full(13)))],
            &h,
            &ex(&[9], "fixture"),
            F,
        )
        .unwrap_err();
        assert!(e[0].contains("stale exemption for 0.56.0"), "{e:?}");
        // stale in part: omits 9 only but the exemption also claims 3
        let e = evaluate(
            &[rec("0.56.0", record(&only_9_missing))],
            &h,
            &ex(&[3, 9], "fixture"),
            F,
        )
        .unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("stale exemption") && p.contains("[3]")),
            "{e:?}"
        );
        // an exemption for 9 does not cover a record that also omits 3
        let omits_3_and_9: Vec<u32> = full(13)
            .into_iter()
            .filter(|n| *n != 9 && *n != 3)
            .collect();
        let e = evaluate(
            &[rec("0.56.0", record(&omits_3_and_9))],
            &h,
            &ex(&[9], "fixture"),
            F,
        )
        .unwrap_err();
        assert!(
            e[0].contains("covers only item(s) [9]") && e[0].contains("[3]"),
            "{e:?}"
        );
        // stale: no such record, or below the floor, or no reason, or no items, or an item section 4 does not have
        //
        // RFC-0.57-012 Part 2 (CHECK-002): each case has to be refused **for its own reason**. The test asked only for *an* error, and in four of the five
        // the record that was there (it omits item 9, and the exemption may not cover it) was an error already.
        for (what, v, items, reason, says) in [
            (
                "no such record",
                "0.77.0",
                &[9u32][..],
                "fixture",
                "there is no such release record",
            ),
            (
                "below the floor",
                "0.55.0",
                &[9][..],
                "fixture",
                "it is below the floor",
            ),
            ("no reason", "0.56.0", &[9][..], "  ", "has no reason"),
            ("no items", "0.56.0", &[][..], "fixture", "names no item"),
            (
                "an item the handoff lacks",
                "0.56.0",
                &[40][..],
                "fixture",
                "section 4 has no item 40",
            ),
        ] {
            let recs = [
                rec("0.55.0", "# r\n".into()),
                rec("0.56.0", record(&only_9_missing)),
            ];
            let e = evaluate(
                &recs,
                &h,
                &[Exemption {
                    version: v,
                    items,
                    reason,
                }],
                F,
            );
            let e = e.expect_err(what);
            assert!(
                e.iter().any(|p| p.contains(says)),
                "{what}: none of the problems says {says:?}: {e:?}"
            );
        }
    }

    #[test]
    fn the_floor_is_injected() {
        let recs = [rec("0.60.0", "# r\n".into())];
        assert!(
            evaluate(&recs, &handoff(13), &[], "0.61.0").is_ok(),
            "below an injected floor it is not asked"
        );
        assert!(
            evaluate(&recs, &handoff(13), &[], "0.60.0").is_err(),
            "at it, it is"
        );
        assert_eq!(FLOOR, "0.56.0", "the written floor (D3)");
    }
}
