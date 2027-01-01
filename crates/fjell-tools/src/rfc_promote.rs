//! `cargo xtask rfc promote <version> [--dry-run]` — RFC-0.43-004 (E-116).
//!
//! Step 7 of the cut: the milestone's RFCs move from `rfcs/accepted/` to `rfcs/done/`. That is
//! **five tasks** that used to be performed by hand, and a partial hand-performance is what
//! put three renames in history without their `Status:` edits (`a130ace`, fixed by `fe30ad6`):
//!
//!   1. each `rfcs/accepted/RFC-*.md` whose `**Ships in:**` field names the release's milestone moves to
//!      `rfcs/done/` (RFC-0.55-004: selected by the declared field, **not** by the filename's number,
//!      which names the line an RFC was written in -- see `ships`);
//!   2. that file's **line 3**, `**Status:** Accepted — accepted <date>`, becomes
//!      `**Status:** Implemented (<version>) — accepted <date>`, keeping its own date;
//!   3. its handoff's **line 3** governing-RFC link, `../../accepted/` -> `../../done/`;
//!   4. its handoff's **line 5**, `... (Accepted, <x>)`, becomes `... (Implemented, <version>)`;
//!   5. `rfcs/README.md`: the row moves from the Accepted table to the Implemented table of this
//!      milestone, with `<version>` in its `Shipped` column. A milestone that has no table yet
//!      gets one at the end, under a heading of its own. The Accepted heading becomes `— none`
//!      (with its fixed two-line text) when the folder empties, and the counts move.
//!
//! **The design is the refusals.** This runs once per milestone, so it is cold every time and
//! its author will not be the person running it.
//!
//! * **Compute, then apply** ([`plan_promotion`] is pure over an in-memory [`Tree`]). If any
//!   task cannot be derived for any RFC, *nothing* is written and *every* reason is reported.
//! * **It does not touch the git index** (no `git mv`, no staging): a plain filesystem rename,
//!   then the full list of changed paths, for the caller to stage explicitly. With nothing
//!   staged early there is no state in which the index shows a rename whose edits are missing.
//! * **It does not repair a half-moved tree.** A `Status:` already `Implemented`, a handoff link
//!   already `done/`, a row already in the Implemented table: refuse, and say what is
//!   inconsistent. Guessing intent is worse than a one-commit hand fix.
//! * Applying keeps an undo log: if a write fails after a rename, everything is put back.
//!
//! **A row is finished when it is moved:** the number, the title and the release. The index says
//! where each RFC is; what it did stands in the RFC and in the release's own record (RFC-0.57-002,
//! Amendment 10). When the Accepted folder empties, the narrative paragraph in that section is
//! replaced with the fixed "nothing accepted" text — as the 0.42.0 cut did by hand — and the
//! output says how many lines that removed.
//!
//! The five counts are validated before anything is planned by
//! `fjell_consistency_check::readme_counts::disagreements` -- **the same function the
//! `doc-counts` subcheck calls** (0.44 small item D). It used to be restated here, pinned to
//! the current tree by a test; two implementations of one rule drift (E-030/E-037's hazard), so
//! there is now one. A README shape it cannot parse is a disagreement there, hence a refusal here.

use fjell_consistency_check::readme_counts::{
    ACCEPTED_DIR, DONE_DIR, FolderCounts, NON_RFC_FILES, count_folders, disagreements,
};
use fjell_consistency_check::rfc_evidence::{FsWorld, promotion_problems};
use fjell_consistency_check::ships_in;
use fjell_consistency_check::status::{
    HANDOFF_STATUS_HEAD, accepted_handoff_governing_line_ok, accepted_handoff_line_ok,
    accepted_line_date, handoff_dir_name, handoff_path,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::ExitCode;

const README_PATH: &str = "rfcs/README.md";

/// The text that replaces the Accepted section's body when the folder empties.
const EMPTY_ACCEPTED_BODY: &[&str] = &[
    "",
    "Nothing is accepted and awaiting a cut. `accepted/README.md` keeps the folder in",
    "a fresh clone.",
    "",
];

// ── The in-memory tree the pure planner reads ────────────────────────────────

/// Everything the planner reads. Nothing here touches the disk.
#[derive(Debug, Clone)]
pub struct Tree {
    /// `(file name, text)` for every `.md` in `rfcs/accepted/` except the folder index.
    pub accepted: Vec<(String, String)>,
    /// Handoff directory name (the RFC file's stem) -> the text of its
    /// `implementation-handoff.md`, for those that exist.
    pub handoffs: BTreeMap<String, String>,
    /// File names already in `rfcs/done/`.
    pub done_names: BTreeSet<String>,
    pub readme: String,
    pub counts: FolderCounts,
    /// RFC-0.45-003 R6: for each accepted RFC of the milestone being promoted, what
    /// `fjell_consistency_check::rfc_evidence::promotion_problems` says about it **as an
    /// `Implemented` RFC in `done/`** -- the gate's own function, not a second reading of the rule.
    /// An RFC absent from the map has no problem. Empty for every RFC before 0.45.
    pub evidence_problems: BTreeMap<String, Vec<String>>,
}

/// One content edit, at its final path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub path: String,
    pub before: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rename {
    pub from: String,
    pub to: String,
}

/// A complete, validated promotion: derived entirely before any write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub version: String,
    pub renames: Vec<Rename>,
    /// Edits to apply **after** the renames, at the post-rename paths.
    pub edits: Vec<Edit>,
    /// Every path the command changes (old and new, so the caller can stage deletions too).
    pub changed_paths: Vec<String>,
    /// The report body — identical for `--dry-run` and the real run.
    pub report: Vec<String>,
}

// ── Argument handling ────────────────────────────────────────────────────────

/// `X.Y.Z` -> the milestone `X.Y` that RFC ids carry. Strict: three numeric components.
fn milestone_of(version: &str) -> Result<String, String> {
    let parts: Vec<&str> = version.split('.').collect();
    let numeric = |p: &&str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    if parts.len() != 3 || !parts.iter().all(numeric) {
        return Err(format!(
            "`{version}` is not a release version of the form X.Y.Z (e.g. 0.43.0); the \
            RFCs' `Implemented (<version>)` status and the README's `Shipped` column carry \
            the full release version"
        ));
    }
    Ok(format!("{}.{}", parts[0], parts[1]))
}

// ── Which RFCs ship in this release ──────────────────────────────────────────

/// RFC-0.55-004 (E-163): what `**Ships in:**` says about one accepted RFC, against the release's
/// milestone. **The filename's number is not consulted** -- it names the line an RFC was written in, which
/// has diverged from where it ships in both directions (RFC-0.34-00x shipped in 0.33.0; RFC-0.55-003 is
/// written in 0.55 and ships in 0.56). No prose is parsed and there is no fallback: a missing or malformed
/// field is its own answer, so the caller refuses and names the file.
enum Ships {
    /// The field names this release's milestone.
    Here,
    /// The field names another milestone.
    Elsewhere,
    /// The field is absent or not a bare milestone (`ships-in` makes this unreachable on a clean tree).
    Unreadable(ships_in::ShipsInProblem),
}

fn ships(text: &str, milestone: &str) -> Ships {
    match ships_in::declared(text) {
        Ok(m) if m == milestone => Ships::Here,
        Ok(_) => Ships::Elsewhere,
        Err(e) => Ships::Unreadable(e),
    }
}

/// `RFC-<milestone>-NNN-<slug>.md` -> `("<milestone>", "NNN")`: what an RFC *file* is, by name. The number
/// is the README's id column (`0.55-003`) and nothing more -- not a release.
fn rfc_file_id(name: &str) -> Option<(&str, &str)> {
    let rest = name.strip_prefix("RFC-")?;
    if !name.ends_with(".md") {
        return None;
    }
    let (written_in, rest) = rest.split_once('-')?;
    let is_milestone = matches!(
        fjell_consistency_check::errata::classify_tracking(written_in),
        fjell_consistency_check::errata::Tracking::Milestone(_)
    );
    let nnn = rest.split('-').next()?;
    (is_milestone && nnn.len() == 3 && nnn.bytes().all(|b| b.is_ascii_digit()))
        .then_some((written_in, nnn))
}

// ── Small text helpers (line-preserving) ─────────────────────────────────────

fn lines_keep(src: &str) -> Vec<String> {
    src.split_inclusive('\n').map(str::to_string).collect()
}

/// A line's content without its terminator, and the terminator.
fn split_eol(line: &str) -> (&str, &str) {
    match line.strip_suffix('\n') {
        Some(rest) => match rest.strip_suffix('\r') {
            Some(r) => (r, "\r\n"),
            None => (rest, "\n"),
        },
        None => (line, ""),
    }
}

/// Parse a table row into exactly `n` trimmed cells.
fn row_cells(line: &str, n: usize) -> Option<Vec<String>> {
    let t = line.trim();
    let inner = t.strip_prefix('|')?.strip_suffix('|')?;
    let cells: Vec<String> = inner.split('|').map(|c| c.trim().to_string()).collect();
    (cells.len() == n).then_some(cells)
}

// ── The README, located and edited ───────────────────────────────────────────

/// Index of the first line starting with `prefix`.
fn find_line(lines: &[String], prefix: &str) -> Option<usize> {
    lines.iter().position(|l| l.starts_with(prefix))
}

/// The closing rule of the section whose heading is at `head`: the **last** `---` line before
/// the next `## ` heading (or the end of the file). Not the first `---` after the heading: the
/// Implemented section holds milestone sub-sections separated by interior rules, and ending it
/// at the first one would put new rows in the wrong table.
fn section_rule(lines: &[String], head: usize) -> Option<usize> {
    let next_heading = (head + 1..lines.len())
        .find(|&i| lines[i].starts_with("## "))
        .unwrap_or(lines.len());
    (head + 1..next_heading)
        .rev()
        .find(|&i| split_eol(&lines[i]).0 == "---")
}

struct ReadmeEdit {
    text: String,
    /// Report lines describing what changed in the README.
    report: Vec<String>,
}

/// The README half of the promotion. `moved` is `(id, file name)` in ascending id order.
fn edit_readme(
    readme: &str,
    version: &str,
    moved: &[(String, String)],
    new_done_total: usize,
    accepted_remaining: usize,
) -> Result<ReadmeEdit, Vec<String>> {
    let mut why: Vec<String> = Vec::new();
    let mut lines = lines_keep(readme);
    let mut report: Vec<String> = Vec::new();

    // ── locate the two sections ──
    let acc_head = find_line(&lines, "## Accepted (accepted/)");
    let impl_head = find_line(&lines, "## Implemented (done/)");
    let (Some(acc_head), Some(impl_head)) = (acc_head, impl_head) else {
        if acc_head.is_none() {
            why.push("rfcs/README.md has no `## Accepted (accepted/)` heading".into());
        }
        if impl_head.is_none() {
            why.push("rfcs/README.md has no `## Implemented (done/)` heading".into());
        }
        return Err(why);
    };
    let Some(acc_end) = section_rule(&lines, acc_head) else {
        return Err(vec![
            "the Accepted section of rfcs/README.md is not closed by a `---` line".into(),
        ]);
    };
    let Some(impl_end) = section_rule(&lines, impl_head) else {
        return Err(vec![
            "the Implemented section of rfcs/README.md is not closed by a `---` line".into(),
        ]);
    };
    if impl_end >= acc_head {
        return Err(vec![
            "rfcs/README.md's Implemented section does not end before the Accepted section; \
            the layout this tool reads (Implemented, then Accepted) has changed"
                .into(),
        ]);
    }

    // ── find and take each moved row out of the Accepted table ──
    let mut taken: Vec<(String, String)> = Vec::new(); // (id, title cell)
    let mut drop_lines: BTreeSet<usize> = BTreeSet::new();
    for (id, file) in moved {
        let needle = format!("(./accepted/{file})");
        let hit = (acc_head..acc_end).find(|&i| {
            let t = lines[i].trim_start();
            t.starts_with('|') && t.contains(&needle)
        });
        let Some(i) = hit else {
            why.push(format!(
                "rfcs/README.md's Accepted table has no row for {id} (looking for a row linking \
                `./accepted/{file}`)"
            ));
            continue;
        };
        let Some(cells) = row_cells(split_eol(&lines[i]).0, 3) else {
            why.push(format!(
                "the Accepted-table row for {id} is not `| id | title | ships in |` (three cells): {:?}",
                split_eol(&lines[i]).0
            ));
            continue;
        };
        if cells[0] != *id {
            why.push(format!(
                "the Accepted-table row linking `{file}` is labelled `{}`, not `{id}`",
                cells[0]
            ));
            continue;
        }
        drop_lines.insert(i);
        taken.push((id.clone(), cells[1].clone()));
    }

    // ── already listed as implemented? (a half-moved tree) ──
    for (id, file) in moved {
        let needle = format!("(./done/{file})");
        if (impl_head..impl_end).any(|i| lines[i].contains(&needle)) {
            why.push(format!(
                "{id} already has a row in the Implemented section (`./done/{file}`): the \
                tree is partly moved already; this tool does not repair that"
            ));
        }
    }

    // ── the Implemented table the rows go to: the LAST table in the section ──
    let mut last_run: Option<(usize, usize)> = None;
    let mut i = impl_head;
    while i < impl_end {
        if lines[i].trim_start().starts_with('|') {
            let start = i;
            while i < impl_end && lines[i].trim_start().starts_with('|') {
                i += 1;
            }
            last_run = Some((start, i)); // [start, i)
        } else {
            i += 1;
        }
    }
    let impl_table_end = match last_run {
        None => {
            why.push("rfcs/README.md's Implemented section holds no table".into());
            None
        }
        Some((start, end)) => {
            let header_ok = row_cells(split_eol(&lines[start]).0, 3)
                .map(|c| c[2] == "Shipped")
                .unwrap_or(false)
                && end - start >= 2
                && split_eol(&lines[start + 1])
                    .0
                    .trim_start()
                    .starts_with("|--");
            if header_ok {
                Some(end)
            } else {
                why.push(format!(
                    "the last table in the Implemented section does not have a `| … | … | \
                    Shipped |` header (found {:?}); the layout this tool reads has changed",
                    split_eol(&lines[start]).0
                ));
                None
            }
        }
    };
    if !why.is_empty() {
        return Err(why);
    }
    let impl_table_end = impl_table_end.unwrap();

    // ── build the new rows ──
    let mut new_rows: Vec<String> = Vec::new();
    for (id, _file) in moved {
        let (_, title) = taken.iter().find(|(i, _)| i == id).unwrap();
        let title = title.replace("(./accepted/", "(./done/");
        new_rows.push(format!("| {id} | {title} | {version} |\n"));
        report.push(format!(
            "  README: row {id} moved Accepted -> Implemented (Shipped = {version})"
        ));
    }
    // The last table belongs to the release whose heading stands above it. If that is another one, this
    // release gets a heading and a table of its own.
    let milestone = milestone_of(version).map_err(|e| vec![e])?;
    let under_its_own_heading = lines[impl_head..impl_table_end]
        .iter()
        .rev()
        .find(|l| l.starts_with("### "))
        .is_some_and(|l| l.split_whitespace().nth(1) == Some(milestone.as_str()));
    if !under_its_own_heading {
        let mut head = vec![
            "\n".to_string(),
            format!("### {milestone}\n"),
            "\n".to_string(),
            "| RFC | Title | Shipped |\n".to_string(),
            "|-----|-------|---------|\n".to_string(),
        ];
        head.append(&mut new_rows);
        new_rows = head;
        report.push(format!(
            "  README: a heading and a table for {milestone} added at the end of the Implemented section"
        ));
    }

    // ── apply to the line vector, bottom-up so indices stay valid ──
    // 1. the Accepted section (below the Implemented one, so edited first)
    let empties = accepted_remaining == 0;
    if empties {
        let removed = acc_end - (acc_head + 1);
        let repl: Vec<String> = EMPTY_ACCEPTED_BODY
            .iter()
            .map(|l| format!("{l}\n"))
            .collect();
        lines.splice(acc_head + 1..acc_end, repl);
        lines[acc_head] = "## Accepted (accepted/) — none\n".to_string();
        report.push(format!(
            "  README: Accepted heading -> `— none`; the section's {removed} body line(s) (the \
            milestone narrative, the table, the trailer) replaced by the fixed two-line text — \
            copy the narrative elsewhere first if it should be kept"
        ));
    } else {
        for &i in drop_lines.iter().rev() {
            lines.remove(i);
        }
        let n = accepted_remaining;
        lines[acc_head] = format!(
            "## Accepted (accepted/) — {n} RFC{}\n",
            if n == 1 { "" } else { "s" }
        );
        report.push(format!(
            "  README: Accepted heading -> `— {n} RFC{}`; the moved rows removed, the rest untouched",
            if n == 1 { "" } else { "s" }
        ));
    }
    // 2. the Implemented table: append after its last row
    for (k, row) in new_rows.iter().enumerate() {
        lines.insert(impl_table_end + k, row.clone());
    }
    // 3. the Implemented counts
    let head_old = split_eol(&lines[impl_head]).0.to_string();
    if !(head_old.starts_with("## Implemented (done/) — ") && head_old.ends_with(" files")) {
        return Err(vec![format!(
            "the Implemented heading is not `## Implemented (done/) — N files` (found {head_old:?})"
        )]);
    }
    lines[impl_head] = format!("## Implemented (done/) — {new_done_total} files\n");
    let plus = (impl_head..impl_end).find(|&i| lines[i].contains("RFCs plus"));
    let Some(plus) = plus else {
        return Err(vec![
            "the Implemented section has no \"N RFCs plus `v0.7.x-index.md`\" line".into(),
        ]);
    };
    let old = lines[plus].clone();
    let digits: String = old.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Err(vec![format!(
            "the \"RFCs plus\" line does not start with the count: {old:?}"
        )]);
    }
    lines[plus] = format!("{}{}", new_done_total - 1, &old[digits.len()..]);
    report.push(format!(
        "  README: counts -> `{new_done_total} files` and `{} RFCs plus …`",
        new_done_total - 1
    ));

    Ok(ReadmeEdit {
        text: lines.concat(),
        report,
    })
}

// ── The pure planner ─────────────────────────────────────────────────────────

/// Derive the whole promotion, or every reason it cannot be done. Pure: reads only `tree`.
pub fn plan_promotion(version: &str, tree: &Tree) -> Result<Plan, Vec<String>> {
    let milestone = milestone_of(version).map_err(|e| vec![e])?;
    let mut why: Vec<String> = Vec::new();

    // The tree must already agree with itself: building on a tree `doc-counts` rejects would
    // bury that disagreement under this tool's own edit.
    for d in disagreements(&tree.readme, &tree.counts) {
        why.push(format!(
            "rfcs/README.md already disagrees with the folders before anything is moved — {d}. \
            Fix that first (`consistency-check doc-counts` names it); this tool will not build \
            on it"
        ));
    }

    // R3 / RFC-0.55-004 A-R3: which RFCs? Files in accepted/ that are RFCs by *name*, then those whose
    // declared `**Ships in:**` is this release's milestone. The filename's number is not compared to the
    // version. A file whose field is absent or malformed is neither in nor out -- the tool cannot know --
    // so it refuses and names it (A-D7: no fallback to the filename).
    let mut matching: Vec<&(String, String)> = Vec::new();
    for entry @ (name, text) in &tree.accepted {
        if rfc_file_id(name).is_none() {
            continue;
        }
        match ships(text, &milestone) {
            Ships::Here => matching.push(entry),
            Ships::Elsewhere => {}
            Ships::Unreadable(e) => why.push(format!(
                "{ACCEPTED_DIR}/{name}: cannot tell whether it ships in {milestone}: {e}. This tool \
                does not fall back to the filename; the `ships-in` subcheck of `consistency-check` \
                names the same file"
            )),
        }
    }
    matching.sort_by(|a, b| a.0.cmp(&b.0));
    if matching.is_empty() {
        why.push(format!(
            "rfcs/accepted/ holds no RFC for milestone {milestone} (none declares \
            `{} {milestone}`); nothing to promote",
            ships_in::FIELD
        ));
        return Err(why);
    }

    let mut renames = Vec::new();
    let mut edits: Vec<Edit> = Vec::new();
    let mut report: Vec<String> = Vec::new();
    let mut moved: Vec<(String, String)> = Vec::new();

    for (name, text) in matching {
        // "RFC-0.43-001-slug" -> "0.43-001" (the README's id column). That is the line the RFC was
        // *written* in; it is not necessarily `milestone`, which is where it ships.
        let (written_in, nnn) = rfc_file_id(name).expect("selected files have an RFC name");
        let id = format!("{written_in}-{nnn}");
        let from = format!("{ACCEPTED_DIR}/{name}");
        let to = format!("{DONE_DIR}/{name}");

        if tree.done_names.contains(name) {
            why.push(format!(
                "{to} already exists: the move would overwrite it (a half-moved tree; not repaired)"
            ));
            continue;
        }

        // RFC-0.45-003 R6: refuse an RFC the `rfc-evidence` gate would reject the moment it
        // became `Implemented` -- so the requirement is met when the status becomes true, not
        // discovered red at the next `consistency-check`.
        if let Some(problems) = tree.evidence_problems.get(name) {
            for p in problems {
                why.push(format!(
                    "{from}: {p} [`rfc-evidence` (RFC-0.45-003): an RFC from 0.45 on may not become \
                    `Implemented` without evidence that resolves]"
                ));
            }
        }

        // Task 2: line 3 of the RFC.
        let mut rfc_lines = lines_keep(text);
        let mut rfc_ok = true;
        match rfc_lines.get(2).map(|l| split_eol(l).0.to_string()) {
            None => {
                why.push(format!(
                    "{from} has fewer than 3 lines: no `Status:` line to read"
                ));
                rfc_ok = false;
            }
            Some(l3) => {
                // The one parse of this line: `consistency-check`'s `rfc-status-folder` calls the same
                // function (RFC-0.55-004 B-R2), so the gate cannot accept what this refuses.
                match accepted_line_date(&l3) {
                    Some(d) => {
                        let new = format!("**Status:** Implemented ({version}) — accepted {d}");
                        let eol = split_eol(&rfc_lines[2]).1.to_string();
                        report.push(format!("  {name}\n    line 3: {l3}\n         -> {new}"));
                        rfc_lines[2] = format!("{new}{eol}");
                    }
                    None => {
                        why.push(format!(
                            "{from} line 3 is not `**Status:** Accepted — accepted YYYY-MM-DD` \
                            (found {l3:?}); only an Accepted RFC can be promoted. If it already \
                            reads Implemented, the tree is partly moved, and this tool does not \
                            repair that or guess"
                        ));
                        rfc_ok = false;
                    }
                }
            }
        }

        // Tasks 3 and 4: the handoff.
        // The one derivation (RFC-0.55-005 Item E): `handoff-status` asserts every handoff directory is the
        // name `handoff_dir_name` derives, so the gate refuses a directory this cannot find before the cut.
        let hand_path = handoff_path(name).expect("accepted/ entries are .md files");
        let hand_dir = handoff_dir_name(name).expect("accepted/ entries are .md files");
        let mut hand_edit: Option<(String, String)> = None;
        match tree.handoffs.get(hand_dir) {
            None => why.push(format!(
                "no handoff for {name}: expected {hand_path} (a missing handoff directory or \
                file); every promoted RFC's handoff inherits its status"
            )),
            Some(htext) => {
                let mut hl = lines_keep(htext);
                let mut hand_ok = true;
                // line 3: the governing-RFC link
                let want_old = format!("(../../accepted/{name})");
                match hl.get(2).map(|l| split_eol(l).0.to_string()) {
                    // The one parse of this line (`handoff-status` calls the same function: B-R5).
                    Some(l3) if accepted_handoff_governing_line_ok(&l3, name) => {
                        let new = l3.replace(&want_old, &format!("(../../done/{name})"));
                        let eol = split_eol(&hl[2]).1.to_string();
                        report.push(format!(
                            "  {hand_path}\n    line 3: {l3}\n         -> {new}"
                        ));
                        hl[2] = format!("{new}{eol}");
                    }
                    other => {
                        why.push(format!(
                            "{hand_path} line 3 is not a `**Governing RFC:**` link to \
                            `../../accepted/{name}` (found {:?})",
                            other.unwrap_or_default()
                        ));
                        hand_ok = false;
                    }
                }
                // line 5: the inherited status
                match hl.get(4).map(|l| split_eol(l).0.to_string()) {
                    // The one parse of this line (`handoff-status` calls the same function: B-R4).
                    Some(l5) if accepted_handoff_line_ok(&l5) => {
                        let new = format!("{HANDOFF_STATUS_HEAD}Implemented, {version})");
                        let eol = split_eol(&hl[4]).1.to_string();
                        report.push(format!("    line 5: {l5}\n         -> {new}"));
                        hl[4] = format!("{new}{eol}");
                    }
                    other => {
                        why.push(format!(
                            "{hand_path} line 5 is not `**Status:** inherited from the governing \
                            RFC (Accepted, …)` (found {:?})",
                            other.unwrap_or_default()
                        ));
                        hand_ok = false;
                    }
                }
                if hand_ok {
                    hand_edit = Some((hand_path.clone(), hl.concat()));
                }
            }
        }

        if rfc_ok {
            renames.push(Rename {
                from: from.clone(),
                to: to.clone(),
            });
            edits.push(Edit {
                path: to.clone(),
                before: text.clone(),
                after: rfc_lines.concat(),
            });
            moved.push((id.clone(), name.clone()));
        }
        if let Some((path, after)) = hand_edit {
            let before = tree.handoffs.get(hand_dir).cloned().unwrap_or_default();
            edits.push(Edit {
                path,
                before,
                after,
            });
        }
    }

    // Task 5: the README.
    let new_done_total = tree.counts.done_total + moved.len();
    let accepted_remaining = tree.counts.accepted_rfcs.saturating_sub(moved.len());
    let readme_edit = if why.is_empty() {
        match edit_readme(
            &tree.readme,
            version,
            &moved,
            new_done_total,
            accepted_remaining,
        ) {
            Ok(e) => Some(e),
            Err(mut w) => {
                why.append(&mut w);
                None
            }
        }
    } else {
        // Still try, so a refusal lists the README's problems alongside the others.
        match edit_readme(
            &tree.readme,
            version,
            &moved,
            new_done_total,
            accepted_remaining,
        ) {
            Ok(_) => None,
            Err(mut w) => {
                why.append(&mut w);
                None
            }
        }
    };

    if !why.is_empty() {
        return Err(why);
    }
    let readme_edit = readme_edit.expect("no refusals, so the README edit succeeded");
    report.extend(readme_edit.report);
    edits.push(Edit {
        path: README_PATH.to_string(),
        before: tree.readme.clone(),
        after: readme_edit.text,
    });

    let mut changed_paths: Vec<String> = Vec::new();
    for r in &renames {
        changed_paths.push(r.from.clone());
        changed_paths.push(r.to.clone());
    }
    for e in &edits {
        if !changed_paths.contains(&e.path) {
            changed_paths.push(e.path.clone());
        }
    }
    changed_paths.sort();

    Ok(Plan {
        version: version.to_string(),
        renames,
        edits,
        changed_paths,
        report,
    })
}

// ── Applying, with an undo log ───────────────────────────────────────────────

enum Undo {
    Rename { from: String, to: String },
    Write { path: String, before: String },
}

/// Apply `plan` to the filesystem rooted at the current directory. On any error everything
/// done so far is put back and the error is returned: all-or-nothing on disk too.
pub fn apply(plan: &Plan) -> Result<(), String> {
    apply_in(Path::new("."), plan)
}

/// [`apply`] with the plan's relative paths resolved under `root` (so tests can use a temp
/// directory without touching the process-wide working directory).
pub fn apply_in(root: &Path, plan: &Plan) -> Result<(), String> {
    let at = |p: &str| root.join(p);
    let mut undo: Vec<Undo> = Vec::new();
    let result = (|| -> Result<(), String> {
        for r in &plan.renames {
            fs::rename(at(&r.from), at(&r.to))
                .map_err(|e| format!("cannot rename {} -> {}: {e}", r.from, r.to))?;
            undo.push(Undo::Rename {
                from: r.to.clone(),
                to: r.from.clone(),
            });
        }
        for e in &plan.edits {
            fs::write(at(&e.path), e.after.as_bytes())
                .map_err(|err| format!("cannot write {}: {err}", e.path))?;
            undo.push(Undo::Write {
                path: e.path.clone(),
                before: e.before.clone(),
            });
        }
        Ok(())
    })();
    if let Err(first) = result {
        let mut failures = Vec::new();
        for u in undo.into_iter().rev() {
            let r = match u {
                Undo::Rename { from, to } => fs::rename(at(&from), at(&to))
                    .map_err(|e| format!("cannot restore {from} -> {to}: {e}")),
                Undo::Write { path, before } => fs::write(at(&path), before.as_bytes())
                    .map_err(|e| format!("cannot restore {path}: {e}")),
            };
            if let Err(f) = r {
                failures.push(f);
            }
        }
        return Err(if failures.is_empty() {
            format!("{first} — everything already done was put back; the tree is unchanged")
        } else {
            format!(
                "{first} — and rolling back FAILED ({}): inspect `git status` before doing \
                anything else",
                failures.join("; ")
            )
        });
    }
    Ok(())
}

// ── Loading the real tree ────────────────────────────────────────────────────

fn md_files(dir: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let rd = fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.path().extension().is_some_and(|x| x == "md") && e.path().is_file() {
            out.push(name);
        }
    }
    out.sort();
    Ok(out)
}

/// Read everything the planner needs for `milestone` from the current directory.
pub fn load_tree(milestone: &str) -> Result<Tree, String> {
    load_tree_in(Path::new("."), milestone)
}

/// [`load_tree`] rooted at `root`.
pub fn load_tree_in(root: &Path, milestone: &str) -> Result<Tree, String> {
    let readme = fs::read_to_string(root.join(README_PATH))
        .map_err(|e| format!("cannot read {README_PATH}: {e}"))?;
    let mut accepted = Vec::new();
    for name in md_files(&root.join(ACCEPTED_DIR))? {
        if NON_RFC_FILES.contains(&name.as_str()) {
            continue;
        }
        let text = fs::read_to_string(root.join(ACCEPTED_DIR).join(&name))
            .map_err(|e| format!("cannot read {ACCEPTED_DIR}/{name}: {e}"))?;
        accepted.push((name, text));
    }
    // The RFCs this release promotes -- the planner's own selection (`ships`), so what is loaded is
    // what is planned. One whose field is unreadable is loaded for nothing: the planner refuses it.
    let shipping: Vec<&(String, String)> = accepted
        .iter()
        .filter(|(n, t)| rfc_file_id(n).is_some() && matches!(ships(t, milestone), Ships::Here))
        .collect();
    let mut handoffs = BTreeMap::new();
    for (name, _) in &shipping {
        let dir = handoff_dir_name(name).expect("accepted/ entries are .md files");
        let p = root.join(handoff_path(name).expect("accepted/ entries are .md files"));
        if let Ok(t) = fs::read_to_string(&p) {
            handoffs.insert(dir.to_string(), t);
        }
    }
    let done_files = md_files(&root.join(DONE_DIR))?;
    let counts = count_folders(root)?; // the one rule `doc-counts` uses
    // R6: ask the `rfc-evidence` gate's own function about each RFC about to become Implemented.
    let world = FsWorld::load(root);
    let mut evidence_problems = BTreeMap::new();
    for (name, text) in &shipping {
        let problems = promotion_problems(name, text, &world);
        if !problems.is_empty() {
            evidence_problems.insert(name.clone(), problems);
        }
    }
    Ok(Tree {
        accepted,
        handoffs,
        done_names: done_files.into_iter().collect(),
        readme,
        counts,
        evidence_problems,
    })
}

// ── Command ──────────────────────────────────────────────────────────────────

fn usage() -> ExitCode {
    eprintln!(
        "usage: cargo xtask rfc promote <version> [--dry-run]\n\
         \n\
         <version> is the release version, e.g. 0.43.0: it selects the RFCs in rfcs/accepted/ whose\n\
         `**Ships in:**` field is the milestone 0.43 (not by filename), and is written into each promoted\n\
         RFC's `Implemented (<version>)` status and the README's `Shipped` column. --dry-run prints\n\
         exactly what would change and changes nothing."
    );
    ExitCode::FAILURE
}

/// `rfc <subcommand> …`
pub fn cmd_rfc(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("promote") => cmd_promote(&args[1..]),
        _ => usage(),
    }
}

/// The report, shared by `--dry-run` and the real run so a reader comparing them has nothing
/// to guess: only the first and last lines differ.
fn render(plan: &Plan, dry_run: bool) -> String {
    let mut out = String::new();
    if dry_run {
        out.push_str(&format!(
            "rfc promote {} — DRY RUN: this is what would change; nothing has been written\n",
            plan.version
        ));
    } else {
        out.push_str(&format!("rfc promote {} — changed:\n", plan.version));
    }
    for r in &plan.renames {
        out.push_str(&format!("  move  {} -> {}\n", r.from, r.to));
    }
    for l in &plan.report {
        out.push_str(l);
        out.push('\n');
    }
    out.push_str(
        "Changed paths (stage these, explicitly — this command does not touch the index):\n",
    );
    for p in &plan.changed_paths {
        out.push_str(&format!("  {p}\n"));
    }
    out.push_str(&format!("  git add -- {}\n", plan.changed_paths.join(" ")));
    if dry_run {
        out.push_str("DRY RUN: no file was written.\n");
    } else {
        out.push_str(
            "Next: stage the paths above, then run `cargo xtask consistency-check --all`.\n",
        );
    }
    out
}

fn cmd_promote(args: &[String]) -> ExitCode {
    let mut dry_run = false;
    let mut version: Option<&str> = None;
    for a in args {
        if a == "--dry-run" {
            dry_run = true;
        } else if a.starts_with("--") {
            eprintln!("rfc promote: unknown flag `{a}`");
            return usage();
        } else if version.replace(a).is_some() {
            eprintln!("rfc promote: more than one version given");
            return usage();
        }
    }
    let Some(version) = version else {
        return usage();
    };
    let milestone = match milestone_of(version) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("rfc promote: REFUSED — {e}");
            return ExitCode::FAILURE;
        }
    };
    let tree = match load_tree(&milestone) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("rfc promote: REFUSED — {e}");
            return ExitCode::FAILURE;
        }
    };
    let plan = match plan_promotion(version, &tree) {
        Ok(p) => p,
        Err(reasons) => {
            eprintln!(
                "rfc promote: REFUSED — nothing was changed. {} reason(s):",
                reasons.len()
            );
            for r in &reasons {
                eprintln!("  - {r}");
            }
            return ExitCode::FAILURE;
        }
    };
    if dry_run {
        print!("{}", render(&plan, true));
        return ExitCode::SUCCESS;
    }
    match apply(&plan) {
        Ok(()) => {
            print!("{}", render(&plan, false));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("rfc promote: FAILED — {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fjell_consistency_check::readme_counts::{ARCHIVE_DIR, PROPOSED_DIR};
    use fjell_consistency_check::status::HANDOFFS_DIR;

    const V: &str = "0.43.0";

    fn rfc(id: &str, date: &str) -> (String, String) {
        let name = format!("RFC-0.43-{id}-thing.md");
        let text = format!(
            "# RFC-0.43-{id}: A thing\n\n**Status:** Accepted — accepted {date}\n**Milestone:** 0.43\n**Ships in:** 0.43\nbody\n"
        );
        (name, text)
    }

    fn handoff(id: &str) -> (String, String) {
        let stem = format!("RFC-0.43-{id}-thing");
        let text = format!(
            "# Developer Handoff — RFC-0.43-{id}\n\n**Governing RFC:** [RFC-0.43-{id}](../../accepted/{stem}.md)\n**Milestone:** 0.43\n**Status:** inherited from the governing RFC (Accepted, 0.43)\n**Audience:** x\n"
        );
        (stem, text)
    }

    /// A README shaped like the real one: an Implemented section with interior `---` rules and
    /// two tables, an Accepted section, then the others.
    fn readme(accepted_rows: &[(&str, &str)], done: usize, accepted_n: Option<usize>) -> String {
        let mut s = String::new();
        s.push_str("# Index\n\n---\n\n");
        s.push_str(&format!("## Implemented (done/) — {done} files\n\n"));
        s.push_str(&format!(
            "{} RFCs plus `v0.7.x-index.md`, an overview page.\n\n",
            done - 1
        ));
        s.push_str("### v0.1.0 — old\n\n| ID | Title | Shipped |\n|----|-------|---------|\n| 001 | [Old](./done/001-old.md) | v0.1.0 |\n\n---\n\n");
        s.push_str("### 0.42 — last\n\n| RFC | Title | Shipped |\n|-----|-------|---------|\n| 0.42-001 | [Prev](./done/RFC-0.42-001-prev.md) — closed **E-1**; prose | 0.42.0 |\n\n---\n\n");
        match accepted_n {
            Some(n) => s.push_str(&format!("## Accepted (accepted/) — {n} RFCs\n\n0.43's line opens. Narrative paragraph.\n\n| RFC | Title | Tracks |\n|-----|-------|--------|\n")),
            None => s.push_str("## Accepted (accepted/) — none\n\n"),
        }
        for (id, tracks) in accepted_rows {
            s.push_str(&format!(
                "| 0.43-{id} | [A thing](./accepted/RFC-0.43-{id}-thing.md) | {tracks} |\n"
            ));
        }
        s.push_str("\n`accepted/README.md` keeps the folder in a fresh clone.\n\n---\n\n## Proposed (proposed/) — none\n\n---\n\n## Archive (archive/) — 2 RFCs\n");
        s
    }

    fn tree(ids: &[&str]) -> Tree {
        let rows: Vec<(&str, &str)> = ids.iter().map(|i| (*i, "E-9")).collect();
        let accepted: Vec<(String, String)> = ids.iter().map(|i| rfc(i, "2026-11-12")).collect();
        let handoffs: BTreeMap<String, String> = ids.iter().map(|i| handoff(i)).collect();
        Tree {
            accepted,
            handoffs,
            done_names: BTreeSet::new(),
            readme: readme(&rows, 10, Some(ids.len())),
            counts: FolderCounts {
                done_total: 10,
                accepted_rfcs: ids.len(),
                proposed_rfcs: 0,
                archive_rfcs: 2,
            },
            evidence_problems: BTreeMap::new(),
        }
    }

    fn refusals(t: &Tree) -> Vec<String> {
        plan_promotion(V, t).expect_err("must refuse")
    }

    #[test]
    fn milestone_comes_from_a_three_part_version() {
        assert_eq!(milestone_of("0.43.0").unwrap(), "0.43");
        assert_eq!(milestone_of("1.2.10").unwrap(), "1.2");
        for bad in ["0.43", "0.43.0.1", "v0.43.0", "0.43.x", "", "0..0"] {
            assert!(milestone_of(bad).is_err(), "{bad}");
        }
    }

    /// The five tasks, exactly as the procedure lists them.
    #[test]
    fn happy_path_performs_all_five_tasks() {
        let t = tree(&["001", "002"]);
        let p = plan_promotion(V, &t).expect("plans");
        assert_eq!(p.renames.len(), 2);
        assert_eq!(p.renames[0].from, "rfcs/accepted/RFC-0.43-001-thing.md");
        assert_eq!(p.renames[0].to, "rfcs/done/RFC-0.43-001-thing.md");
        let rfc_edit = p
            .edits
            .iter()
            .find(|e| e.path == "rfcs/done/RFC-0.43-001-thing.md")
            .unwrap();
        // task 2: line 3 only, keeping its own date
        assert!(
            rfc_edit
                .after
                .contains("**Status:** Implemented (0.43.0) — accepted 2026-11-12\n")
        );
        assert_eq!(
            rfc_edit.before.lines().count(),
            rfc_edit.after.lines().count()
        );
        let h = p
            .edits
            .iter()
            .find(|e| {
                e.path
                    .ends_with("RFC-0.43-001-thing/implementation-handoff.md")
            })
            .unwrap();
        // tasks 3 and 4
        assert!(h.after.contains("(../../done/RFC-0.43-001-thing.md)"));
        assert!(!h.after.contains("../../accepted/"));
        assert!(h.after.contains("(Implemented, 0.43.0)"));
        let r = p.edits.iter().find(|e| e.path == "rfcs/README.md").unwrap();
        // task 5: counts, heading, rows
        assert!(r.after.contains("## Implemented (done/) — 12 files"));
        assert!(r.after.contains("\n11 RFCs plus `v0.7.x-index.md`"));
        assert!(r.after.contains("## Accepted (accepted/) — none"));
        assert!(r.after.contains("Nothing is accepted and awaiting a cut."));
        assert!(
            !r.after.contains("Narrative paragraph"),
            "emptied section's body is replaced"
        );
        assert!(!r.after.contains("./accepted/RFC-0.43"));
        assert!(
            r.after
                .contains("| 0.43-001 | [A thing](./done/RFC-0.43-001-thing.md) | 0.43.0 |")
        );
        // changed paths: old AND new, so the deletion can be staged
        assert!(
            p.changed_paths
                .contains(&"rfcs/accepted/RFC-0.43-001-thing.md".to_string())
        );
        assert!(
            p.changed_paths
                .contains(&"rfcs/done/RFC-0.43-001-thing.md".to_string())
        );
        assert!(p.changed_paths.contains(&"rfcs/README.md".to_string()));
    }

    /// Rows land in the LAST Implemented table, even though the section has interior `---`
    /// rules (the first version of this tool ended the section at the first one).
    #[test]
    fn rows_go_to_the_last_table_past_interior_rules() {
        let mut t = tree(&["001"]);
        t.readme = t.readme.replace("### 0.42 — last", "### 0.43 — last");
        let p = plan_promotion(V, &t).unwrap();
        let after = &p
            .edits
            .iter()
            .find(|e| e.path == "rfcs/README.md")
            .unwrap()
            .after;
        let new_row = after.find("| 0.43-001 | [A thing](./done/").unwrap();
        let prev_row = after.find("| 0.42-001 |").unwrap();
        let old_table = after.find("| 001 | [Old]").unwrap();
        assert!(old_table < prev_row && prev_row < new_row);
        assert!(
            after[prev_row..new_row].lines().count() <= 3,
            "right after the last table's last row"
        );
        assert_eq!(after.matches("### 0.43").count(), 1, "no second heading");
    }

    /// A release that has no table yet gets a heading and a table of its own, after the last one. Before this
    /// its rows went under the heading of the release before it.
    #[test]
    fn a_release_without_a_table_gets_a_heading_and_a_table() {
        let t = tree(&["001", "002"]);
        let p = plan_promotion(V, &t).unwrap();
        let after = &p
            .edits
            .iter()
            .find(|e| e.path == "rfcs/README.md")
            .unwrap()
            .after;
        assert!(
            after.contains(
                "| 0.42.0 |\n\n### 0.43\n\n| RFC | Title | Shipped |\n|-----|-------|---------|\n\
                | 0.43-001 | [A thing](./done/RFC-0.43-001-thing.md) | 0.43.0 |\n\
                | 0.43-002 | [A thing](./done/RFC-0.43-002-thing.md) | 0.43.0 |\n"
            ),
            "{after}"
        );
    }

    fn rfc_other_milestone() -> (String, String) {
        (
            "RFC-0.44-001-thing.md".to_string(),
            "# x\n\n**Status:** Accepted — accepted 2026-11-12\n**Ships in:** 0.44\n".to_string(),
        )
    }

    #[test]
    fn a_partial_promotion_keeps_the_section_and_its_other_rows() {
        let mut t = tree(&["001", "002"]);
        t.accepted.push(rfc_other_milestone());
        t.counts.accepted_rfcs = 3;
        t.readme = readme(&[("001", "E-1"), ("002", "E-2")], 10, Some(3));
        // a 0.44 row stays in the Accepted table
        t.readme = t.readme.replace(
            "\n`accepted/README.md` keeps",
            "| 0.44-001 | [Other](./accepted/RFC-0.44-001-thing.md) | E-7 |\n\n`accepted/README.md` keeps",
        );
        let p = plan_promotion(V, &t).unwrap();
        let after = &p
            .edits
            .iter()
            .find(|e| e.path == "rfcs/README.md")
            .unwrap()
            .after;
        assert!(after.contains("## Accepted (accepted/) — 1 RFC\n"));
        assert!(
            after.contains("Narrative paragraph"),
            "prose untouched while the folder is not empty"
        );
        assert!(after.contains("| 0.44-001 | [Other](./accepted/RFC-0.44-001-thing.md)"));
    }

    // ── R3: each refusal ────────────────────────────────────────────────────────

    #[test]
    fn refuses_when_no_rfc_matches() {
        let t = tree(&["001"]);
        let e = plan_promotion("0.99.0", &t).unwrap_err();
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("no RFC for milestone 0.99"));
    }

    #[test]
    fn refuses_a_malformed_status_line_and_names_it() {
        for bad in [
            "**Status:** Accepted - accepted 2026-11-12", // hyphen
            "**Status:** Accepted — accepted 2026-1-12",  // not a date
            "**Status:** Accepted — accepted 2026-11-12 (note)",
            "Status: Accepted — accepted 2026-11-12",
            "**Status:** Proposed — accepted 2026-11-12",
            "**Status:** Implemented (0.43.0) — accepted 2026-11-12",
        ] {
            let mut t = tree(&["001"]);
            t.accepted[0].1 = t.accepted[0]
                .1
                .replace("**Status:** Accepted — accepted 2026-11-12", bad);
            let e = refusals(&t);
            assert!(
                e.iter().any(|r| r.contains("line 3 is not")),
                "{bad}: {e:?}"
            );
        }
    }

    // ── RFC-0.55-004 A-R6: what ships is the declared field, not the filename ─────────────────

    /// An RFC *written in* the 0.43 line (its name says so) that *ships in* `ships`, with its handoff.
    fn written_43_ships(id: &str, ships: &str) -> ((String, String), (String, String)) {
        let (n, t) = rfc(id, "2026-11-12");
        let t = t.replace("**Ships in:** 0.43", &format!("**Ships in:** {ships}"));
        ((n, t), handoff(id))
    }

    /// A tree of the real shape: 001 ships here, 003 is accepted for the *next* line.
    fn tree_001_here_003_next() -> Tree {
        let mut t = tree(&["001"]);
        let (r, h) = written_43_ships("003", "0.44");
        t.accepted.push(r);
        t.handoffs.insert(h.0, h.1);
        t.counts.accepted_rfcs = 2;
        t.readme = readme(&[("001", "E-9"), ("003", "E-9")], 10, Some(2));
        t
    }

    /// `**Ships in:** 0.44` is not selected for 0.43.0, and is for 0.44.0 -- and the README id keeps the
    /// number the file was *written* in (`0.43-003`), not the release it shipped in.
    #[test]
    fn a_field_naming_the_next_milestone_is_not_selected_now_and_is_next() {
        let t = tree_001_here_003_next();
        let p = plan_promotion("0.43.0", &t).expect("plans");
        let moved: Vec<&str> = p.renames.iter().map(|r| r.from.as_str()).collect();
        assert_eq!(moved, ["rfcs/accepted/RFC-0.43-001-thing.md"], "{moved:?}");
        assert!(
            p.changed_paths.iter().all(|c| !c.contains("RFC-0.43-003")),
            "003 must not be touched at 0.43.0: {:?}",
            p.changed_paths
        );
        let readme_after = &p
            .edits
            .iter()
            .find(|e| e.path == README_PATH)
            .unwrap()
            .after;
        assert!(
            readme_after.contains("| 0.43-003 | [A thing](./accepted/RFC-0.43-003-thing.md)"),
            "003's Accepted row stays"
        );
        assert!(readme_after.contains("## Accepted (accepted/) — 1 RFC\n"));

        // and the other direction: at 0.44.0 it is the only one selected, though its name says 0.43
        let p = plan_promotion("0.44.0", &t).expect("plans");
        let moved: Vec<&str> = p.renames.iter().map(|r| r.from.as_str()).collect();
        assert_eq!(moved, ["rfcs/accepted/RFC-0.43-003-thing.md"], "{moved:?}");
        let after = p
            .edits
            .iter()
            .find(|e| e.path == "rfcs/done/RFC-0.43-003-thing.md")
            .unwrap();
        assert!(
            after
                .after
                .contains("**Status:** Implemented (0.44.0) — accepted 2026-11-12\n")
        );
        let readme_after = &p
            .edits
            .iter()
            .find(|e| e.path == README_PATH)
            .unwrap()
            .after;
        assert!(
            readme_after
                .contains("| 0.43-003 | [A thing](./done/RFC-0.43-003-thing.md) | 0.44.0 |")
        );
    }

    /// The other half of E-163, at the tool: a name that matches the release's milestone is not enough.
    /// This is the live shape -- RFC-0.55-003 -- reduced to the fixture's numbers.
    #[test]
    fn a_filename_matching_the_release_is_not_selected_if_the_field_says_otherwise() {
        let mut t = tree(&["001", "002"]);
        for (_, text) in t.accepted.iter_mut() {
            *text = text.replace("**Ships in:** 0.43", "**Ships in:** 0.44");
        }
        let e = plan_promotion("0.43.0", &t).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(e[0].contains("no RFC for milestone 0.43"), "{e:?}");
    }

    /// No fallback to the filename (A-D7): an absent field refuses, naming the file -- and the same file
    /// `ships-in` fails.
    #[test]
    fn an_absent_field_refuses_and_names_the_file_and_does_not_fall_back_to_the_name() {
        let mut t = tree(&["001", "002"]);
        t.accepted[1].1 = t.accepted[1].1.replace("**Ships in:** 0.43\n", "");
        let e = refusals(&t);
        assert!(
            e.iter().any(|r| r.contains("RFC-0.43-002-thing.md")
                && r.contains("cannot tell whether it ships in 0.43")
                && r.contains("has no `**Ships in:**` line")),
            "{e:?}"
        );
        assert!(
            !e.iter().any(|r| r.contains("RFC-0.43-001-thing.md")),
            "the well-formed neighbour is not blamed: {e:?}"
        );
        // and `ships-in` fails the same file
        let msgs = ships_in::problems(&[("RFC-0.43-002-thing.md", &t.accepted[1].1)]);
        assert_eq!(msgs.len(), 1, "{msgs:?}");
    }

    /// `**Milestone:**` is no substitute for the field (A-D5): a file carrying only the old line, however
    /// clean, is refused rather than read.
    #[test]
    fn the_milestone_line_is_not_a_fallback() {
        let mut t = tree(&["001"]);
        t.accepted[0].1 = t.accepted[0].1.replace("**Ships in:** 0.43\n", "");
        assert!(t.accepted[0].1.contains("**Milestone:** 0.43"));
        let e = refusals(&t);
        assert!(
            e.iter().any(|r| r.contains("has no `**Ships in:**` line")),
            "{e:?}"
        );
    }

    /// A-D3's table: every prose value makes the tool refuse (naming the file) **and** fails the subcheck's
    /// judgement -- the two read one parser, so the one cannot accept what the other refuses.
    #[test]
    fn every_prose_row_refuses_the_tool_and_fails_the_subcheck() {
        for value in ships_in::A_D3_PROSE_ROWS
            .iter()
            .chain(["", "0.43 ", "v0.43", "0.43.0", "**0.43**", "unscheduled"].iter())
        {
            let mut t = tree(&["001"]);
            t.accepted[0].1 = t.accepted[0]
                .1
                .replace("**Ships in:** 0.43\n", &format!("**Ships in:** {value}\n"));
            let e = refusals(&t);
            assert!(
                e.iter().any(|r| r.contains("RFC-0.43-001-thing.md")
                    && r.contains("cannot tell whether it ships in 0.43")),
                "{value:?}: {e:?}"
            );
            let msgs = ships_in::problems(&[("RFC-0.43-001-thing.md", &t.accepted[0].1)]);
            assert_eq!(msgs.len(), 1, "{value:?}: {msgs:?}");
        }
    }

    /// A malformed field in a file that is *not* this release's still refuses: the tool cannot know it is
    /// not this release's, and guessing from the name is what E-163 was.
    #[test]
    fn a_malformed_field_refuses_even_when_the_name_is_another_milestone() {
        let mut t = tree(&["001"]);
        t.accepted.push((
            "RFC-0.44-001-thing.md".to_string(),
            "# x\n\n**Status:** Accepted — accepted 2026-11-12\n**Ships in:** 0.43 line; ships in 0.44\n".to_string(),
        ));
        t.counts.accepted_rfcs = 2;
        let e = refusals(&t);
        assert!(
            e.iter().any(|r| r.contains("RFC-0.44-001-thing.md")),
            "{e:?}"
        );
    }

    /// The RFC name pattern still says what an RFC *is*: the keeper README and stray files are not read.
    #[test]
    fn what_is_an_rfc_is_decided_by_name() {
        assert_eq!(rfc_file_id("RFC-0.55-003-slug.md"), Some(("0.55", "003")));
        assert_eq!(rfc_file_id("RFC-1.0-012-x.md"), Some(("1.0", "012")));
        for not in [
            "README.md",
            "RFC-0.55-03-slug.md",
            "RFC-0.55-0031-slug.md",
            "RFC-0.55-003-slug.txt",
            "RFC-v0.22-001-slug.md",
            "RFC-0.55.1-003-slug.md",
            "rfc-0.55-003-slug.md",
            "0.55-003.md",
        ] {
            assert_eq!(rfc_file_id(not), None, "{not}");
        }
    }

    #[test]
    fn refuses_a_missing_handoff() {
        let mut t = tree(&["001", "002"]);
        t.handoffs.remove("RFC-0.43-002-thing");
        let e = refusals(&t);
        assert!(
            e.iter()
                .any(|r| r.contains("no handoff for RFC-0.43-002-thing.md")),
            "{e:?}"
        );
    }

    #[test]
    fn refuses_a_handoff_whose_lines_are_not_the_expected_shape() {
        let mut t = tree(&["001"]);
        let h = t.handoffs.get_mut("RFC-0.43-001-thing").unwrap();
        *h = h.replace("(Accepted, 0.43)", "(Proposed, 0.43)");
        assert!(refusals(&t).iter().any(|r| r.contains("line 5 is not")));
        let mut t = tree(&["001"]);
        let h = t.handoffs.get_mut("RFC-0.43-001-thing").unwrap();
        *h = h.replace("../../accepted/", "../../done/"); // already repointed: half-moved
        assert!(
            refusals(&t)
                .iter()
                .any(|r| r.contains("line 3 is not a `**Governing RFC:**` link"))
        );
    }

    /// RFC-0.55-004 B-R5 (E-165): line 3 must *open* with the label and carry the `accepted/` link. A line
    /// that merely contains both, or has the link on another line, is refused -- the same lines the
    /// `handoff-status` gate now refuses, because it calls the same function.
    #[test]
    fn refuses_a_governing_line_that_does_not_open_with_the_label_or_is_not_line_3() {
        let good = "**Governing RFC:** [RFC-0.43-001](../../accepted/RFC-0.43-001-thing.md)";
        for bad in [
            "- **Governing RFC:** [RFC-0.43-001](../../accepted/RFC-0.43-001-thing.md)",
            "Governing RFC: [RFC-0.43-001](../../accepted/RFC-0.43-001-thing.md)",
            "**Governing RFC:** [RFC-0.43-001](../../accepted/RFC-0.43-001-other.md)",
        ] {
            let mut t = tree(&["001"]);
            let h = t.handoffs.get_mut("RFC-0.43-001-thing").unwrap();
            assert!(h.contains(good));
            *h = h.replace(good, bad);
            assert!(
                refusals(&t)
                    .iter()
                    .any(|r| r.contains("line 3 is not a `**Governing RFC:**` link")),
                "{bad}"
            );
        }
        // the link on line 4 (the milestone line and the link swapped)
        let mut t = tree(&["001"]);
        let h = t.handoffs.get_mut("RFC-0.43-001-thing").unwrap();
        *h = h.replace(
            &format!("{good}\n**Milestone:** 0.43\n"),
            &format!("**Milestone:** 0.43\n{good}\n"),
        );
        assert!(
            refusals(&t)
                .iter()
                .any(|r| r.contains("line 3 is not a `**Governing RFC:**` link"))
        );
    }

    #[test]
    fn refuses_a_missing_accepted_row() {
        let mut t = tree(&["001", "002"]);
        t.readme = t
            .readme
            .lines()
            .filter(|l| !l.starts_with("| 0.43-002 |"))
            .map(|l| format!("{l}\n"))
            .collect();
        let e = refusals(&t);
        assert!(e.iter().any(|r| r.contains("no row for 0.43-002")), "{e:?}");
    }

    /// A row found by its link but labelled with a different id is refused too.
    #[test]
    fn refuses_a_mislabelled_accepted_row() {
        let mut t = tree(&["001", "002"]);
        t.readme = t.readme.replace("| 0.43-002 |", "| 0.43-999 |");
        let e = refusals(&t);
        assert!(
            e.iter()
                .any(|r| r.contains("is labelled `0.43-999`, not `0.43-002`")),
            "{e:?}"
        );
    }

    #[test]
    fn refuses_when_the_implemented_table_cannot_be_located() {
        let mut t = tree(&["001"]);
        t.readme = t.readme.replace("| Shipped |", "| When |");
        assert!(
            refusals(&t)
                .iter()
                .any(|r| r.contains("does not have a `| … | … | Shipped |` header"))
        );
        let mut t = tree(&["001"]);
        t.readme = t
            .readme
            .replace("## Implemented (done/)", "## Done (done/)");
        assert!(
            refusals(&t)
                .iter()
                .any(|r| r.contains("no `## Implemented (done/)` heading"))
        );
    }

    /// RFC-0.45-003 R6. The map is built exactly as `load_tree_in` builds it -- by asking the
    /// gate's own `promotion_problems` -- so these tests hold the *refusal* to account, and the
    /// gate's own tests (in `fjell-consistency-check`) hold the predicate to account.
    mod evidence {
        use super::*;
        use fjell_consistency_check::rfc_evidence::{SyscallState, World, promotion_problems};

        /// A world with one real syscall, one real file, nothing else.
        struct W;
        impl World for W {
            fn syscall(&self, n: &str) -> SyscallState {
                if n == "CapMint" {
                    SyscallState::Dispatched
                } else {
                    SyscallState::Undeclared
                }
            }
            fn profile_markers(&self, _: &str) -> Option<String> {
                None
            }
            fn file_size(&self, rel: &str) -> Option<u64> {
                (rel == "docs/x.md").then_some(1)
            }
            fn read(&self, _: &str) -> Option<String> {
                None
            }
        }

        /// Fill `evidence_problems` the way `load_tree_in` does. The fixture tree is milestone 0.43
        /// (its README, handoff and rows are written for it), so the gate is *asked as if the RFC
        /// were `RFC-0.45-001`* -- the first milestone that must carry evidence -- and the answer
        /// is filed under the fixture's own file name, which is what the planner looks up.
        fn with_evidence(header: &str) -> Tree {
            let mut t = tree(&["001"]);
            for (name, text) in t.accepted.iter_mut() {
                // The evidence line goes in the header block, before the first `---`/`## `.
                let at = text
                    .find("\n---")
                    .or_else(|| text.find("\n## "))
                    .unwrap_or(text.len());
                text.insert_str(at, &format!("\n{header}"));
                let as_045 = name.replace("RFC-0.43-", "RFC-0.45-");
                let p = promotion_problems(&as_045, text, &W);
                if !p.is_empty() {
                    t.evidence_problems.insert(name.clone(), p);
                }
            }
            t
        }

        #[test]
        fn refuses_an_rfc_from_0_45_with_no_evidence_line_and_names_it() {
            let t = with_evidence("");
            let e = plan_promotion(V, &t).expect_err("no evidence: must refuse");
            assert!(
                e.iter().any(|r| r.contains("RFC-0.43-001")
                    && r.contains("**Evidence:**")
                    && r.contains("rfc-evidence")),
                "{e:#?}"
            );
        }

        #[test]
        fn refuses_evidence_that_does_not_resolve_with_the_gates_own_words() {
            let t = with_evidence("**Evidence:** syscall:NoSuchCall");
            let e = plan_promotion(V, &t).expect_err("unresolved: must refuse");
            assert!(
                e.iter()
                    .any(|r| r.contains("no `SyscallNumber::NoSuchCall`")),
                "{e:#?}"
            );
        }

        #[test]
        fn promotes_when_the_evidence_resolves() {
            let t = with_evidence("**Evidence:** syscall:CapMint, file:docs/x.md");
            assert!(
                t.evidence_problems.is_empty(),
                "control: the gate finds nothing"
            );
            plan_promotion(V, &t).expect("evidence resolves: may move");
        }

        #[test]
        fn a_milestone_before_0_45_is_not_asked_for_evidence() {
            // The same tree, left at 0.43: no field, no problem, and `tree()`'s own tests pass.
            let t = tree(&["001"]);
            assert!(promotion_problems(&t.accepted[0].0, &t.accepted[0].1, &W).is_empty());
            plan_promotion(V, &t).expect("0.43 needs no evidence");
        }
    }

    #[test]
    fn refuses_when_the_counts_already_disagree() {
        let mut t = tree(&["001"]);
        t.counts.done_total = 11; // README says 10
        let e = refusals(&t);
        assert!(
            e.iter()
                .any(|r| r.contains("already disagrees") && r.contains("claims 10")),
            "{e:?}"
        );
        let mut t = tree(&["001"]);
        t.counts.archive_rfcs = 5; // README says 2
        assert!(
            refusals(&t)
                .iter()
                .any(|r| r.contains("`## Archive (archive/)`"))
        );
        let mut t = tree(&["001"]);
        t.readme = t.readme.replace("RFCs plus", "RFCs and");
        assert!(refusals(&t).iter().any(|r| r.contains("could not find")));
    }

    #[test]
    fn refuses_to_overwrite_and_refuses_a_row_already_implemented() {
        let mut t = tree(&["001"]);
        t.done_names.insert("RFC-0.43-001-thing.md".to_string());
        assert!(refusals(&t).iter().any(|r| r.contains("already exists")));
        let mut t = tree(&["001"]);
        t.readme = t.readme.replace(
            "| 0.42-001 | [Prev]",
            "| 0.43-001 | [dup](./done/RFC-0.43-001-thing.md) | 0.43.0 |\n| 0.42-001 | [Prev]",
        );
        assert!(
            refusals(&t)
                .iter()
                .any(|r| r.contains("already has a row in the Implemented section"))
        );
    }

    /// R2: one bad RFC of three refuses the whole set, and the plan carries nothing to apply.
    #[test]
    fn one_bad_rfc_refuses_all_of_them() {
        let mut t = tree(&["001", "002", "003"]);
        t.accepted[1].1 = t.accepted[1].1.replace("Accepted —", "Proposed —");
        let e = refusals(&t);
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(e[0].contains("RFC-0.43-002-thing.md"));
    }

    #[test]
    fn every_reason_is_reported_not_only_the_first() {
        let mut t = tree(&["001", "002", "003"]);
        t.accepted[0].1 = t.accepted[0].1.replace("Accepted —", "Proposed —");
        t.handoffs.remove("RFC-0.43-002-thing");
        t.readme = t.readme.replace("| 0.43-003 |", "| 0.43-777 |");
        assert_eq!(refusals(&t).len(), 3);
    }

    /// `--dry-run` and the real run print the same body: only the first and last lines differ.
    #[test]
    fn dry_run_and_real_output_share_a_body() {
        let p = plan_promotion(V, &tree(&["001", "002"])).unwrap();
        let dry = render(&p, true);
        let real = render(&p, false);
        let body = |s: &str| {
            let l: Vec<&str> = s.lines().collect();
            l[1..l.len() - 1].join("\n")
        };
        assert_eq!(body(&dry), body(&real));
        assert!(dry.contains("DRY RUN") && !real.contains("DRY RUN"));
        // and it prints the full path list a caller stages
        for path in &p.changed_paths {
            assert!(real.contains(path), "{path}");
        }
    }

    // ── applying, on a real temp directory ──────────────────────────────────────

    fn write_tree(root: &Path, t: &Tree) {
        for d in [
            ACCEPTED_DIR,
            DONE_DIR,
            PROPOSED_DIR,
            ARCHIVE_DIR,
            HANDOFFS_DIR,
        ] {
            fs::create_dir_all(root.join(d)).unwrap();
        }
        fs::write(root.join(README_PATH), &t.readme).unwrap();
        for (n, text) in &t.accepted {
            fs::write(root.join(ACCEPTED_DIR).join(n), text).unwrap();
        }
        for (stem, text) in &t.handoffs {
            let d = root.join(HANDOFFS_DIR).join(stem);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("implementation-handoff.md"), text).unwrap();
        }
        // fill done/ so its count matches the README's 10
        for i in 0..10 {
            fs::write(root.join(DONE_DIR).join(format!("d{i}.md")), "x").unwrap();
        }
        for i in 0..2 {
            fs::write(root.join(ARCHIVE_DIR).join(format!("a{i}.md")), "x").unwrap();
        }
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("fjell-rfcpromote-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn dump(root: &Path) -> BTreeMap<String, String> {
        fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<String, String>) {
            for e in fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, root, out);
                } else {
                    out.insert(
                        p.strip_prefix(root).unwrap().display().to_string(),
                        fs::read_to_string(&p).unwrap(),
                    );
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(root, root, &mut out);
        out
    }

    #[test]
    fn load_plan_apply_round_trip_on_disk() {
        let root = scratch("round");
        write_tree(&root, &tree(&["001", "002"]));
        let loaded = load_tree_in(&root, "0.43").unwrap();
        assert!(disagreements(&loaded.readme, &loaded.counts).is_empty());
        let plan = plan_promotion(V, &loaded).unwrap();
        apply_in(&root, &plan).unwrap();
        let after = dump(&root);
        assert!(after.contains_key("rfcs/done/RFC-0.43-001-thing.md"));
        assert!(!after.contains_key("rfcs/accepted/RFC-0.43-001-thing.md"));
        assert!(after["rfcs/done/RFC-0.43-002-thing.md"].contains("Implemented (0.43.0)"));
        // and the result is itself consistent: the counts agree with the moved folders
        let again = load_tree_in(&root, "0.43").unwrap();
        assert!(
            disagreements(&again.readme, &again.counts).is_empty(),
            "{:?}",
            disagreements(&again.readme, &again.counts)
        );
        // promoting twice finds nothing to promote
        assert!(plan_promotion(V, &again).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    /// RFC-0.45-003 R6, on disk: `load_tree_in` fills `evidence_problems` by asking the gate's own
    /// function **with the real filesystem as the world** -- a cited file that exists resolves, one
    /// that does not is refused, and an RFC with no line at all is refused. (The pure tests above
    /// hold the refusal to account; this holds the *loading* to account.)
    #[test]
    fn load_tree_in_asks_the_gate_about_each_rfc_of_the_milestone() {
        let root = scratch("evidence-load");
        write_tree(&root, &tree(&["001"]));
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(root.join("docs/real.md"), "real").unwrap();
        let rfc = |extra: &str| {
            format!(
                "# RFC\n\n**Status:** Accepted — accepted 2026-11-12\n**Ships in:** 0.45\n{extra}\n\n---\n\n## Body\n"
            )
        };
        for (n, extra) in [
            ("RFC-0.45-001-bare.md", ""),
            ("RFC-0.45-002-good.md", "**Evidence:** file:docs/real.md"),
            (
                "RFC-0.45-003-dangling.md",
                "**Evidence:** file:docs/missing.md",
            ),
        ] {
            fs::write(root.join(ACCEPTED_DIR).join(n), rfc(extra)).unwrap();
        }
        let t = load_tree_in(&root, "0.45").unwrap();
        assert!(
            t.evidence_problems.contains_key("RFC-0.45-001-bare.md"),
            "{:#?}",
            t.evidence_problems
        );
        assert!(
            !t.evidence_problems.contains_key("RFC-0.45-002-good.md"),
            "{:#?}",
            t.evidence_problems
        );
        assert!(
            t.evidence_problems.contains_key("RFC-0.45-003-dangling.md"),
            "{:#?}",
            t.evidence_problems
        );
        // Only the milestone being promoted is asked: the 0.43 RFC from the fixture is not.
        assert!(!t.evidence_problems.contains_key("RFC-0.43-001-thing.md"));
        let _ = fs::remove_dir_all(&root);
    }

    /// A write that fails after the renames puts everything back. (Read-only target file.)
    #[test]
    fn a_failed_write_rolls_back_every_rename_and_edit() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("rollback");
        write_tree(&root, &tree(&["001", "002"]));
        let before = dump(&root);
        let plan = plan_promotion(V, &load_tree_in(&root, "0.43").unwrap()).unwrap();
        let ro = root.join("rfcs/handoffs/RFC-0.43-002-thing/implementation-handoff.md");
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o444)).unwrap();
        // running as root would bypass the permission bit; then this test proves nothing
        if fs::OpenOptions::new().write(true).open(&ro).is_ok() {
            let _ = fs::remove_dir_all(&root);
            return;
        }
        let err = apply_in(&root, &plan).unwrap_err();
        assert!(err.contains("put back"), "{err}");
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(dump(&root), before, "the tree must be exactly as it was");
        let _ = fs::remove_dir_all(&root);
    }

    // ── pinned to the real README ───────────────────────────────────────────────

    /// The count rules (`readme_counts::disagreements`, the same code `doc-counts` calls) must read the real README:
    /// the real tree's five counts agree with its folders under THIS code too.
    #[test]
    fn the_real_readme_agrees_with_the_real_folders() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .unwrap();
        let t = load_tree_in(root, "0.43").expect("real tree loads");
        assert!(
            disagreements(&t.readme, &t.counts).is_empty(),
            "{:?}",
            disagreements(&t.readme, &t.counts)
        );
    }

    #[test]
    fn section_rule_is_the_last_rule_before_the_next_heading() {
        let lines = lines_keep("## A\n\ntext\n\n---\n\nmore\n\n---\n\n## B\n");
        assert_eq!(section_rule(&lines, 0), Some(8));
        assert_eq!(section_rule(&lines_keep("## A\ntext\n## B\n"), 0), None);
    }
}
