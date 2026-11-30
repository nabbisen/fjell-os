//! 0.48 small item A (E-130): **the crates.io landing page's errata figures are derived from the register,
//! not maintained by hand.**
//!
//! `crates/fjell-os/README.md` is the page an outsider sees first, and it states one figure about the
//! register: *"That register currently carries **N accepted limitations and M open**"*. It was
//! hand-maintained, and it was wrong at the 0.47.0 cut (it said 7 where the register said 6, because E-012
//! closed in that milestone) and then wrong the other way within the hour -- **7 -> 6 -> 7** -- when E-130
//! was filed. 0.47 small item C had just made the same page's *tier* count derived and gated; this is the
//! next figure of the same family (E-015 / E-025 / E-125 / E-130).
//!
//! **What is judged, and against what.** The register's `## Summary` table is the one place a disposition
//! lives (E-114), so the figures are counted from it through the shared parser (`errata::parse_summary_rows`,
//! `is_accepted`, `is_open`). Nothing here lists an erratum id.
//!
//! * **`accepted`** must equal the register's `ACCEPTED` count, **always**.
//! * **`open`** must equal the register's `OPEN` count **when that count is zero** -- the only state in which
//!   the page may be published, because Gate 7 refuses a release with an `OPEN` erratum. While the register
//!   *has* `OPEN` entries (a milestone in progress files them `OPEN` on purpose) the sentence "0 open" is
//!   false of the working tree, and this check **says so in its output without failing**: failing here would
//!   keep Gate 12 red for most of every milestone, which teaches people to ignore Gate 12, and the release is
//!   already blocked by Gate 7. A page that states a *nonzero* open figure must state the register's.
//!
//! **Fails closed.** A page with no such sentence, or one whose figures cannot be read, is a failure: a check
//! that finds nothing to compare has not compared anything.
//!
//! **What this does not do:** it does not judge the sentence's *prose* (that the limitations are "found by
//! auditing the verification tooling", the adjacent claim about hardware), only its two figures. The page's
//! other hand-maintained claims -- *"eleven mechanical gates, one manual check"* -- are not gated here (see
//! the 0.48 review request).

use crate::errata::{is_accepted, is_open, parse_summary_rows};

pub const LANDING_PAGE: &str = "crates/fjell-os/README.md";
pub const ERRATA_PATH: &str = "rfcs/ERRATA.md";

/// What the page says, parsed.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Stated {
    pub accepted: usize,
    pub open: usize,
}

/// What the register holds.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Held {
    pub accepted: usize,
    pub open: usize,
}

/// The two figures in `carries **N accepted limitations and M open**` (emphasis optional, wording otherwise
/// exact). `None` when the sentence is absent or a figure is not a number.
pub fn parse_stated(page: &str) -> Option<Stated> {
    let flat: String = page.chars().filter(|c| *c != '*').collect();
    let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    let i = flat.find(" accepted limitation")?;
    let accepted = number_before(&flat[..i])?;
    let rest = &flat[i..];
    let j = rest.find(" and ")?;
    let after = &rest[j + " and ".len()..];
    let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    let tail = &after[digits.len()..];
    if digits.is_empty() || !tail.trim_start().starts_with("open") {
        return None;
    }
    Some(Stated {
        accepted,
        open: digits.parse().ok()?,
    })
}

fn number_before(s: &str) -> Option<usize> {
    let digits: String = s
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse().ok()
}

/// Count the register's `ACCEPTED` and `OPEN` rows from its Summary table.
pub fn held(errata: &str) -> Held {
    let rows = parse_summary_rows(errata);
    Held {
        accepted: rows.iter().filter(|r| is_accepted(&r.status)).count(),
        open: rows.iter().filter(|r| is_open(&r.status)).count(),
    }
}

/// The verdict: `Ok` carries a line to print (it may carry a note); `Err` carries every problem.
pub fn judge(page: &str, errata: &str) -> Result<String, Vec<String>> {
    let Some(s) = parse_stated(page) else {
        return Err(vec![format!(
            "{LANDING_PAGE} states no `N accepted limitations and M open` sentence the check can read -- the \
             page's one errata figure is ungated, and an absent claim is not a passing one"
        )]);
    };
    let h = held(errata);
    if h.accepted == 0 && h.open == 0 {
        return Err(vec![format!(
            "{ERRATA_PATH} has no ACCEPTED or OPEN rows in its Summary table -- the register could not be read"
        )]);
    }
    let mut problems = Vec::new();
    if s.accepted != h.accepted {
        problems.push(format!(
            "{LANDING_PAGE} says {} accepted limitations, but the register's Summary table has {} ACCEPTED \
             rows -- correct the page (it is what crates.io shows, and `cargo publish` packages the working tree)",
            s.accepted, h.accepted
        ));
    }
    let mut note = String::new();
    if h.open == 0 {
        if s.open != 0 {
            problems.push(format!(
                "{LANDING_PAGE} says {} open, but the register has no OPEN rows",
                s.open
            ));
        }
    } else if s.open != 0 && s.open != h.open {
        problems.push(format!(
            "{LANDING_PAGE} says {} open, but the register has {} OPEN rows (a page that states a nonzero \
             figure must state the register's)",
            s.open, h.open
        ));
    } else if s.open == 0 {
        note = format!(
            "; NOTE the register has {} OPEN row(s) so \"0 open\" is not yet true of this tree -- Gate 7 \
             blocks the release until it is",
            h.open
        );
    }
    if problems.is_empty() {
        Ok(format!(
            "landing-page: PASS (the page says {} accepted limitations and {} open; the register's Summary \
             table has {} ACCEPTED and {} OPEN{note}. This judges those two figures, not the sentence's prose)",
            s.accepted, s.open, h.accepted, h.open
        ))
    } else {
        Err(problems)
    }
}

// ── the extension (0.48 stage-1 review): the root README's figures, and no gate count on the page ───────────

pub const ROOT_README: &str = "README.md";
pub const READINESS_PATH: &str = "docs/src/releasing/v1-readiness.md";

/// The four counts after the readiness link: `... v1-readiness.md](...) — N DONE, M IN PROGRESS, K DEFERRED, J OPEN`.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Readiness {
    pub done: usize,
    pub in_progress: usize,
    pub deferred: usize,
    pub open: usize,
}

fn leading_number(s: &str) -> Option<(usize, &str)> {
    let t = s.trim_start();
    let digits: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    Some((digits.parse().ok()?, &t[digits.len()..]))
}

/// The readiness figures the root README states, from the line that links the matrix.
pub fn parse_root_readiness(readme: &str) -> Option<Readiness> {
    let line = readme.lines().find(|l| l.contains("v1-readiness.md"))?;
    let after = &line[line.find("v1-readiness.md")?..];
    let after = &after[after.find(" — ")? + " — ".len()..];
    let mut rest = after;
    let mut out = [0usize; 4];
    for (i, label) in ["DONE", "IN PROGRESS", "DEFERRED", "OPEN"]
        .iter()
        .enumerate()
    {
        let (n, r) = leading_number(rest)?;
        let r = r.trim_start();
        let r = r.strip_prefix(label)?;
        out[i] = n;
        rest = r.trim_start_matches([',', ' ']);
    }
    Some(Readiness {
        done: out[0],
        in_progress: out[1],
        deferred: out[2],
        open: out[3],
    })
}

/// The matrix's own `## Summary at <v>` table (`readiness-summary` holds it equal to the rows).
pub fn parse_matrix_summary(matrix: &str) -> Option<Readiness> {
    let mut in_summary = false;
    let mut got = [None::<usize>; 4];
    for line in matrix.lines() {
        let t = line.trim();
        if t.starts_with("## Summary at") {
            in_summary = true;
            continue;
        }
        if in_summary && t.starts_with("## ") {
            break;
        }
        if !in_summary || !t.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = t.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() < 2 {
            continue;
        }
        let idx = match cells[0] {
            "DONE" => 0,
            "IN PROGRESS" => 1,
            "DEFERRED" => 2,
            "OPEN" => 3,
            _ => continue,
        };
        got[idx] = cells[1].parse().ok();
    }
    Some(Readiness {
        done: got[0]?,
        in_progress: got[1]?,
        deferred: got[2]?,
        open: got[3]?,
    })
}

/// `N files in \`done/\`` as the root README states it.
pub fn parse_root_done_files(readme: &str) -> Option<usize> {
    let i = readme.find(" files in `done/`")?;
    let digits: String = readme[..i]
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse().ok()
}

const NUMBER_WORDS: &[&str] = &[
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
];

/// A count of gates on a published page (*"eleven mechanical gates"*): a third hand-maintained figure that went stale
/// with the others. The page states **no** such number; the gates are in the rehearsal table.
pub fn gate_count_claims(page: &str) -> Vec<String> {
    let flat = page.split_whitespace().collect::<Vec<_>>().join(" ");
    let lower = flat.to_lowercase();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = lower[from..].find(" mechanical gates") {
        let at = from + i;
        let word = lower[..at].rsplit(' ').next().unwrap_or("");
        if word.chars().all(|c| c.is_ascii_digit()) && !word.is_empty()
            || NUMBER_WORDS.contains(&word)
        {
            out.push(format!("`{word} mechanical gates`"));
        }
        from = at + 1;
    }
    out
}

/// The root README's figures against their sources. `done_files` is the folder's real count.
/// The threat-model and ADR paths the root `README.md` states figures about.
pub const THREAT_MODEL_PATH: &str = "docs/src/security/threat-model-v1.md";
/// The directory whose `.md` files the root README counts as architecture decision records.
pub const ADR_DIR: &str = "docs/src/adr";

/// The figure in `… threat-model-v1.md) — N in-scope threats`, from the line that links it.
pub fn parse_root_threats(readme: &str) -> Option<usize> {
    let line = readme.lines().find(|l| l.contains("threat-model-v1.md"))?;
    let i = line.find(" in-scope threat")?;
    line[..i]
        .rsplit(|c: char| !c.is_ascii_digit())
        .find(|t| !t.is_empty())?
        .parse()
        .ok()
}

/// The figure in `… including all N architecture decision records`.
pub fn parse_root_adrs(readme: &str) -> Option<usize> {
    let line = readme
        .lines()
        .find(|l| l.contains("architecture decision record"))?;
    let i = line.find("architecture decision record")?;
    line[..i]
        .rsplit(|c: char| !c.is_ascii_digit())
        .find(|t| !t.is_empty())?
        .parse()
        .ok()
}

/// The figure in the root README's prose: `forbid(unsafe_code)` except at **N** audited, classified boundaries.
pub fn parse_root_unsafe_prose(readme: &str) -> Option<usize> {
    let flat = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    let i = flat.find(" audited")?;
    flat[..i]
        .rsplit(|c: char| !c.is_ascii_digit())
        .find(|t| !t.is_empty())?
        .parse()
        .ok()
}

/// The figure in the root README's table row `| Unsafe discipline | N classified sites, … |`.
pub fn parse_root_unsafe_row(readme: &str) -> Option<usize> {
    let line = readme
        .lines()
        .find(|l| l.trim_start().starts_with("| Unsafe discipline"))?;
    let i = line.find(" classified sites")?;
    line[..i]
        .rsplit(|c: char| !c.is_ascii_digit())
        .find(|t| !t.is_empty())?
        .parse()
        .ok()
}

/// The figure in the root README's table row `| MMIO discipline | N sites, … |`.
pub fn parse_root_mmio_row(readme: &str) -> Option<usize> {
    let line = readme
        .lines()
        .find(|l| l.trim_start().starts_with("| MMIO discipline"))?;
    let i = line.find(" sites")?;
    line[..i]
        .rsplit(|c: char| !c.is_ascii_digit())
        .find(|t| !t.is_empty())?
        .parse()
        .ok()
}

/// The four counts the root README states that this check **derives**, each from the one document or tool that owns it. The two
/// site counts come from the audit tools' **libraries** (E-146: `fjell_unsafe_audit::total_sites`, `fjell_mmio_audit::total_sites`) --
/// the same function the tool's binary calls, so there is one computation and no second parser here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Derived {
    pub threats: usize,
    pub adrs: usize,
    pub unsafe_sites: usize,
    pub mmio_sites: usize,
}

/// Judge the root-README figures this check **derives**, against counts the caller took from the documents and tools that own them.
///
/// **All six figures on the page that state a count are derived now** (E-146): the threats, the ADRs, the `unsafe` site count --
/// **stated twice, and judged at each place separately, so a mutation of one is named as that one** -- and the MMIO site count, beside
/// the readiness figures and the `done/` file count that [`judge_root`] holds. Until E-146 the `unsafe` and MMIO counts were *reported
/// as ungated on every run*, because the tools that own them were `[[bin]]`-only and re-implementing their scans here would have been
/// a second parser for a figure another tool owns. They have libraries now, and the caller asks them.
///
/// *Added 2026-11-30, after the owner asked whether the new-user guides were kind enough and reading
/// them found **five wrong figures on the first-contact page** — the `unsafe` count twice (286 against
/// 362, understating the audited surface by 76 on a page that cites the command disproving it), the
/// MMIO count (32 against 43), the ADR count (41 against 43) and the threat count (20 against 23). The
/// only two figures on that page that were **right** were the two this check already derived. That is
/// the whole argument for deriving the rest: not an opinion about documentation, a measured result.*
pub fn judge_root_derived(readme: &str, d: &Derived) -> Result<String, Vec<String>> {
    let (threats_actual, adrs_actual) = (d.threats, d.adrs);
    let mut problems = Vec::new();
    match parse_root_threats(readme) {
        None => problems.push(format!(
            "{ROOT_README} states no `N in-scope threats` figure on the line linking \
             {THREAT_MODEL_PATH}; this check reads that line, so a reworded one must be taught to it \
             rather than left unread"
        )),
        Some(n) if n != threats_actual => problems.push(format!(
            "{ROOT_README} says {n} in-scope threats, but {THREAT_MODEL_PATH} defines \
             {threats_actual} (`threat-model` counts the same sections)"
        )),
        Some(_) => {}
    }
    match parse_root_adrs(readme) {
        None => problems.push(format!(
            "{ROOT_README} states no `N architecture decision records` figure; this check reads that \
             phrase"
        )),
        Some(n) if n != adrs_actual => problems.push(format!(
            "{ROOT_README} says {n} architecture decision records, but {ADR_DIR} holds {adrs_actual}"
        )),
        Some(_) => {}
    }
    for (what, parsed, actual, owner) in [
        (
            "its prose (`… except at N audited, classified boundaries`)",
            parse_root_unsafe_prose(readme),
            d.unsafe_sites,
            "`fjell-unsafe-audit`",
        ),
        (
            "its table (`| Unsafe discipline | N classified sites …`)",
            parse_root_unsafe_row(readme),
            d.unsafe_sites,
            "`fjell-unsafe-audit`",
        ),
    ] {
        match parsed {
            None => problems.push(format!(
                "{ROOT_README} states no `unsafe` site count in {what} this check can read; it reads that wording, so a reworded one must be taught to it rather than left unread"
            )),
            Some(n) if n != actual => problems.push(format!(
                "{ROOT_README} says {n} audited `unsafe` sites in {what}, but {owner} counts {actual}"
            )),
            Some(_) => {}
        }
    }
    match parse_root_mmio_row(readme) {
        None => problems.push(format!(
            "{ROOT_README} states no MMIO site count in its table (`| MMIO discipline | N sites …`) this check can read; it reads that wording"
        )),
        Some(n) if n != d.mmio_sites => problems.push(format!(
            "{ROOT_README} says {n} MMIO sites in its table, but `fjell-mmio-audit` counts {}",
            d.mmio_sites
        )),
        Some(_) => {}
    }
    if problems.is_empty() {
        Ok(format!(
            "{ROOT_README}: {threats_actual} in-scope threats, {adrs_actual} architecture decision records, {} `unsafe` sites (stated twice) \
             and {} MMIO sites -- all derived (the two site counts from the audit tools' libraries, the function their binaries call); \
             none is left ungated",
            d.unsafe_sites, d.mmio_sites
        ))
    } else {
        Err(problems)
    }
}

pub fn judge_root(
    root_readme: &str,
    matrix: &str,
    done_files: usize,
) -> Result<String, Vec<String>> {
    let mut problems = Vec::new();
    let stated = parse_root_readiness(root_readme);
    let held = parse_matrix_summary(matrix);
    match (stated, held) {
        (None, _) => problems.push(format!(
            "{ROOT_README} states no `N DONE, M IN PROGRESS, K DEFERRED, J OPEN` after its readiness-matrix link the check can read"
        )),
        (_, None) => problems.push(format!("{READINESS_PATH} has no readable `## Summary at` table")),
        (Some(a), Some(b)) if a != b => problems.push(format!(
            "{ROOT_README} says {} DONE / {} IN PROGRESS / {} DEFERRED / {} OPEN, but {READINESS_PATH}'s summary table says \
             {} / {} / {} / {}",
            a.done, a.in_progress, a.deferred, a.open, b.done, b.in_progress, b.deferred, b.open
        )),
        _ => {}
    }
    match parse_root_done_files(root_readme) {
        None => problems.push(format!(
            "{ROOT_README} states no `N files in `done/`` the check can read"
        )),
        Some(n) if n != done_files => problems.push(format!(
            "{ROOT_README} says {n} files in `done/`, but the folder holds {done_files}"
        )),
        _ => {}
    }
    if problems.is_empty() {
        Ok(format!(
            "{ROOT_README}: readiness {:?} equals the matrix's summary; {done_files} files in done/ equals the folder",
            stated.unwrap()
        ))
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTER: &str = "# R\n\n## Summary\n\n| Errata | Tracking RFC | Status |\n|---|---|---|\n\
        | E-9001 a | RFC-1 | CLOSED |\n| E-9002 b | RFC-2 | ACCEPTED (v1.0 limitation) |\n\
        | E-9003 c | RFC-3 | ACCEPTED |\n| E-9004 d | RFC-4 | CLOSED |\n";

    fn page(a: usize, o: usize) -> String {
        format!(
            "x\n\nThat register currently carries **{a} accepted limitations and {o} open** — including\nmore.\n"
        )
    }

    fn with_open(n: usize) -> String {
        let mut r = REGISTER.to_string();
        for i in 0..n {
            r.push_str(&format!("| E-909{i} z | RFC-9 | OPEN |\n"));
        }
        r
    }

    #[test]
    fn parses_the_sentence_with_or_without_emphasis_and_across_a_line_break() {
        assert_eq!(
            parse_stated(&page(7, 0)),
            Some(Stated {
                accepted: 7,
                open: 0
            })
        );
        assert_eq!(
            parse_stated("carries 12 accepted limitations and 3 open — x"),
            Some(Stated {
                accepted: 12,
                open: 3
            })
        );
        assert_eq!(
            parse_stated("carries **1 accepted\nlimitation and 0 open**"),
            Some(Stated {
                accepted: 1,
                open: 0
            })
        );
    }

    #[test]
    fn a_page_with_no_readable_sentence_is_an_error_not_a_pass() {
        for bad in [
            "nothing here",
            "carries many accepted limitations and none open",
            "carries 7 accepted limitations",
        ] {
            let e = judge(bad, REGISTER).unwrap_err();
            assert!(e[0].contains("states no"), "{bad}: {e:?}");
        }
    }

    #[test]
    fn the_control_is_green() {
        assert!(judge(&page(2, 0), REGISTER).is_ok());
    }

    #[test]
    fn a_stale_accepted_count_is_red_in_both_directions_and_names_both_figures() {
        for stated in [1usize, 3, 7] {
            let e = judge(&page(stated, 0), REGISTER).unwrap_err();
            assert!(
                e.iter()
                    .any(|p| p.contains(&format!("says {stated} accepted"))
                        && p.contains("has 2 ACCEPTED")),
                "{stated}: {e:?}"
            );
        }
    }

    /// The 0.47.0 sequence: the register went 7 -> 6 -> 7 inside an hour and the page was right for none of it.
    #[test]
    fn it_follows_the_register_as_the_register_moves() {
        let seven = REGISTER.replace(
            "| E-9004 d | RFC-4 | CLOSED |",
            "| E-9004 d | RFC-4 | ACCEPTED |",
        );
        assert!(judge(&page(3, 0), &seven).is_ok());
        assert!(judge(&page(2, 0), &seven).is_err());
        let six = REGISTER.replace(
            "| E-9002 b | RFC-2 | ACCEPTED (v1.0 limitation) |",
            "| E-9002 b | RFC-2 | CLOSED |",
        );
        assert!(judge(&page(1, 0), &six).is_ok());
        assert!(judge(&page(2, 0), &six).is_err());
    }

    #[test]
    fn open_is_exact_when_the_register_has_none() {
        let e = judge(&page(2, 2), REGISTER).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("says 2 open") && p.contains("no OPEN rows")),
            "{e:?}"
        );
    }

    #[test]
    fn a_milestone_in_progress_is_a_note_not_a_failure_and_a_wrong_nonzero_figure_is_red() {
        let r = with_open(2);
        let ok = judge(&page(2, 0), &r).unwrap();
        assert!(ok.contains("NOTE") && ok.contains("Gate 7"), "{ok}");
        assert!(judge(&page(2, 2), &r).is_ok());
        let e = judge(&page(2, 5), &r).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("says 5 open") && p.contains("has 2 OPEN")),
            "{e:?}"
        );
    }

    #[test]
    fn an_unreadable_register_is_an_error() {
        assert!(judge(&page(0, 0), "# R\n\nno table\n").is_err());
    }

    // ── the extension ─────────────────────────────────────────────────────────────────────────────
    const ROOT: &str = "- [v1.0 Readiness Matrix](docs/src/releasing/v1-readiness.md) — 56 DONE, 2 IN PROGRESS, 3 DEFERRED, 0 OPEN\n- [RFC Process](rfcs/README.md) — 238 files in `done/`\n";
    const MATRIX: &str = "## Summary at 0.48.0\n\n| Status | Count |\n|--------|-------|\n| DONE | 56 |\n| IN PROGRESS | 2 |\n| DEFERRED | 3 |\n| OPEN | 0 |\n\n## Next\n";

    #[test]
    fn the_root_readmes_figures_parse_and_the_control_is_green() {
        assert_eq!(
            parse_root_readiness(ROOT),
            Some(Readiness {
                done: 56,
                in_progress: 2,
                deferred: 3,
                open: 0
            })
        );
        assert_eq!(parse_matrix_summary(MATRIX), parse_root_readiness(ROOT));
        assert_eq!(parse_root_done_files(ROOT), Some(238));
        assert!(judge_root(ROOT, MATRIX, 238).is_ok());
    }

    #[test]
    fn each_root_figure_is_red_when_it_drifts_and_names_both_sides() {
        let e = judge_root(&ROOT.replace("56 DONE", "55 DONE"), MATRIX, 238).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("says 55 DONE") && p.contains("table says 56")),
            "{e:?}"
        );
        let e =
            judge_root(&ROOT.replace("2 IN PROGRESS", "0 IN PROGRESS"), MATRIX, 238).unwrap_err();
        assert!(e.iter().any(|p| p.contains("IN PROGRESS")), "{e:?}");
        let e = judge_root(ROOT, MATRIX, 241).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("says 238 files in `done/`") && p.contains("holds 241")),
            "{e:?}"
        );
    }

    #[test]
    fn an_absent_root_claim_is_a_failure_not_a_pass() {
        assert!(judge_root("nothing", MATRIX, 238).unwrap_err().len() >= 2);
        assert!(judge_root(ROOT, "no table", 238).is_err());
    }

    #[test]
    fn a_gate_count_on_a_published_page_is_found_and_prose_without_one_is_not() {
        assert_eq!(
            gate_count_claims("Releases are gated on eleven mechanical gates, and more").len(),
            1
        );
        assert_eq!(gate_count_claims("gated on 11 mechanical gates").len(), 1);
        assert!(
            gate_count_claims("Releases are gated on mechanical gates and a manual review")
                .is_empty()
        );
        assert!(gate_count_claims("the mechanical gates are listed in the rehearsal").is_empty());
    }

    #[test]
    fn the_real_root_readme_and_the_crates_page_state_what_the_register_and_matrix_hold() {
        let counts = crate::readme_counts::count_folders(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        )
        .expect("folders");
        let r = judge_root(&real(ROOT_README), &real(READINESS_PATH), counts.done_total);
        assert!(r.is_ok(), "{r:?}");
        let g = gate_count_claims(&real(LANDING_PAGE));
        assert!(
            g.is_empty(),
            "the crates.io page must state no gate count: {g:?}"
        );
    }

    fn real(path: &str) -> String {
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(path),
        )
        .expect(path)
    }

    /// On the real tree: the page states the sentence (so the gate is not vacuous) and the figures hold.
    #[test]
    fn the_real_landing_page_states_the_figures_and_they_match_the_register() {
        let page = real(LANDING_PAGE);
        assert!(
            parse_stated(&page).is_some(),
            "the real landing page must carry the sentence the gate reads"
        );
        let r = judge(&page, &real(ERRATA_PATH));
        assert!(r.is_ok(), "{r:?}");
    }
}

/// Every `.md` page under `docs/src/adr`, **at any depth**, except each directory's own `README.md`
/// index. That is the set `SUMMARY.md` lists, which is what the root README's sentence counts.
///
/// **This function exists because its rule is where the mistake was made.** Asked how many
/// architecture decision records the tree holds, four methods gave four answers: a top-level
/// `ls *.md` said 32, the same minus `README.md` said 31, `git ls-files 'docs/src/adr/*.md'` said 43
/// (git's pathspec glob crosses `/`, so it swept `superseded/` **and** counted both `README.md`
/// indexes), and the page said 41. 41 was right. A reviewer — me — reported the page wrong on the
/// strength of the 43, which is the project's own recorded lesson that *a text match is a hypothesis,
/// not a finding*: `git ls-files` with a glob is not the instrument that owns this question. The
/// counting rule therefore lives here, with a test that pins the nested-`README.md` case, rather than
/// in the gate's untested file-reading half where I first wrote it.
pub fn adr_pages(dir: &std::path::Path) -> std::io::Result<usize> {
    let mut n = 0;
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            n += adr_pages(&p)?;
        } else if p.extension().and_then(|x| x.to_str()) == Some("md")
            && p.file_name() != Some(std::ffi::OsStr::new("README.md"))
        {
            n += 1;
        }
    }
    Ok(n)
}

#[cfg(test)]
mod root_derived_tests {
    use super::*;

    const THREAT_LINE: &str =
        "- [Threat Model](docs/src/security/threat-model-v1.md) — 23 in-scope threats";
    const ADR_LINE: &str =
        "page, including all 41 architecture decision records (31 current and 10";

    const UNSAFE_PROSE: &str = "Written in Rust 2024 edition — `forbid(unsafe_code)` except at 362 audited,\nclassified boundaries (`cargo run -p fjell-unsafe-audit`).";
    const UNSAFE_ROW: &str = "| Unsafe discipline | 362 classified sites, zero missing SAFETY comments, all with a valid category tag |";
    const MMIO_ROW: &str = "| MMIO discipline | 43 sites, all classified and annotated |";

    fn readme() -> String {
        format!(
            "# Fjell OS\n\n{UNSAFE_PROSE}\n\n{ADR_LINE}\n{THREAT_LINE}\n\n{UNSAFE_ROW}\n{MMIO_ROW}\n"
        )
    }

    fn d(threats: usize, adrs: usize) -> Derived {
        Derived {
            threats,
            adrs,
            unsafe_sites: 362,
            mmio_sites: 43,
        }
    }

    #[test]
    fn reads_both_figures() {
        assert_eq!(parse_root_threats(&readme()), Some(23));
        assert_eq!(parse_root_adrs(&readme()), Some(41));
    }

    #[test]
    fn agreeing_figures_pass() {
        assert!(judge_root_derived(&readme(), &d(23, 41)).is_ok());
    }

    #[test]
    fn a_wrong_threat_count_is_caught_and_named() {
        let e = judge_root_derived(&readme(), &d(20, 41)).unwrap_err();
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("says 23 in-scope threats"), "{:?}", e);
        assert!(e[0].contains("defines 20"), "{:?}", e);
    }

    #[test]
    fn a_wrong_adr_count_is_caught() {
        let e = judge_root_derived(&readme(), &d(23, 42)).unwrap_err();
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("architecture decision records"), "{:?}", e);
    }

    #[test]
    fn both_wrong_are_both_reported() {
        assert_eq!(
            judge_root_derived(&readme(), &d(1, 2)).unwrap_err().len(),
            2
        );
    }

    #[test]
    fn a_page_that_dropped_a_figure_fails_rather_than_passing_vacuously() {
        // The figure's absence must not read as agreement -- a check that passes when the claim is
        // gone is the "assertion whose evidence it supplies itself" shape this project tracks.
        let no_threats = format!("# Fjell OS\n\n{ADR_LINE}\n");
        let e = judge_root_derived(&no_threats, &d(23, 41)).unwrap_err();
        assert!(
            e[0].contains("states no `N in-scope threats` figure"),
            "{:?}",
            e
        );
        let no_adrs = format!("# Fjell OS\n\n{THREAT_LINE}\n");
        let e = judge_root_derived(&no_adrs, &d(23, 41)).unwrap_err();
        assert!(e[0].contains("architecture decision records"), "{:?}", e);
    }

    // ── E-146: the `unsafe` count (stated twice) and the MMIO count are derived, each judged where it is stated ──────────────

    #[test]
    fn the_site_figures_are_read_from_the_places_the_page_states_them() {
        assert_eq!(parse_root_unsafe_prose(&readme()), Some(362));
        assert_eq!(parse_root_unsafe_row(&readme()), Some(362));
        assert_eq!(parse_root_mmio_row(&readme()), Some(43));
    }

    /// The two statements of the `unsafe` count are judged **separately**: mutating one is named as that one, and the other still passes.
    #[test]
    fn a_wrong_unsafe_count_is_named_at_the_place_that_is_wrong_and_only_there() {
        let prose_wrong = readme().replace("except at 362 audited", "except at 286 audited");
        let e = judge_root_derived(&prose_wrong, &d(23, 41)).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].contains("says 286 audited `unsafe` sites in its prose")
                && e[0].contains("counts 362"),
            "{e:?}"
        );
        let row_wrong = readme().replace("| 362 classified sites", "| 286 classified sites");
        let e = judge_root_derived(&row_wrong, &d(23, 41)).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].contains("says 286 audited `unsafe` sites in its table"),
            "{e:?}"
        );
        // both wrong: two problems, one per place
        let both = prose_wrong.replace("| 362 classified sites", "| 286 classified sites");
        assert_eq!(judge_root_derived(&both, &d(23, 41)).unwrap_err().len(), 2);
    }

    #[test]
    fn a_wrong_mmio_count_is_named() {
        let wrong = readme().replace("| 43 sites", "| 32 sites");
        let e = judge_root_derived(&wrong, &d(23, 41)).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(
            e[0].contains("says 32 MMIO sites") && e[0].contains("`fjell-mmio-audit` counts 43"),
            "{e:?}"
        );
    }

    /// The tools' counts moving is the other direction of the same mutation: the page is right about the OLD tree.
    #[test]
    fn a_count_that_moved_in_the_tree_is_a_failure_for_a_page_that_did_not() {
        let e = judge_root_derived(
            &readme(),
            &Derived {
                threats: 23,
                adrs: 41,
                unsafe_sites: 363,
                mmio_sites: 43,
            },
        )
        .unwrap_err();
        assert_eq!(e.len(), 2, "both statements of the unsafe count: {e:?}");
        assert!(e.iter().all(|p| p.contains("counts 363")));
    }

    #[test]
    fn a_page_that_dropped_a_site_figure_fails_rather_than_passing_vacuously() {
        for (cut, what) in [
            ("except at 362 audited", "in its prose"),
            ("| Unsafe discipline |", "in its table"),
            ("| MMIO discipline |", "MMIO site count"),
        ] {
            let page = readme().replace(cut, "xx");
            let e = judge_root_derived(&page, &d(23, 41)).unwrap_err();
            assert!(
                e.iter()
                    .any(|p| p.contains("states no") && p.contains(what)),
                "{cut}: {e:?}"
            );
        }
    }

    #[test]
    fn an_agreeing_page_says_none_is_left_ungated() {
        let l = judge_root_derived(&readme(), &d(23, 41)).unwrap();
        assert!(
            l.contains("none is left ungated") && !l.contains("NOT derived"),
            "{l}"
        );
    }

    #[test]
    fn adr_pages_skips_a_nested_readme_index() {
        // This is the exact error the reviewer made: a glob that counted `superseded/README.md`
        // as a record and reported the page wrong.
        let root = std::env::temp_dir().join(format!("fjell-adr-{}", std::process::id()));
        let sup = root.join("superseded");
        std::fs::create_dir_all(&sup).unwrap();
        for f in ["README.md", "0001-a.md", "0002-b.md", "notes.txt"] {
            std::fs::write(root.join(f), "x").unwrap();
        }
        for f in ["README.md", "0003-old.md"] {
            std::fs::write(sup.join(f), "x").unwrap();
        }
        // 0001, 0002, 0003 -- both README.md indexes and the .txt excluded.
        assert_eq!(adr_pages(&root).unwrap(), 3);
        std::fs::remove_dir_all(&root).ok();
    }
}
