//! `fjell-unsafe-audit` — unsafe boundary inventory scanner (RFC v0.6-004).
//!
//! Usage:
//!   fjell-unsafe-audit [--root <path>] [--json] [--check] [--print-exemptions]
//!   fjell-unsafe-audit --help | -h
//!
//! With `--check`: exits 0 if every unsafe site has its own `// SAFETY: category=<tag>` comment within 12 lines (`WINDOW`), and the other rules hold;
//! exits 1 if any unsafe site fails the check. Without `--check` it prints the problems and exits 0. Exits 2 for a bad argument or a scan that cannot run.
//! With `--json`, prints a JSON-lines inventory to stdout.
//!
//! RFC-0.35-003 (E-071's sweep, R4): an unrecognised argument used to be
//! silently discarded (`_ => {}` in the argument loop) and the scan ran
//! anyway — the same "ignores the unrecognised" shape named for
//! `fjell-repro-check`, found by sweeping this directory for it. An
//! unrecognised argument now exits 2 with the usage; `--help`/`-h` prints
//! it and exits 0.

use fjell_unsafe_audit::audit::{Analysis, Category};
use std::{env, path::PathBuf, process};

// ── Main ──────────────────────────────────────────────────────────────────────

const USAGE: &str = "Usage: fjell-unsafe-audit [--root <path>] [--json] [--check] [--print-exemptions]\n       fjell-unsafe-audit --help | -h";

/// What a green means, and does not. **Pinned by a test**: the overstatement this line exists to remove must not be editable back in.
pub fn pass_line(a: &Analysis) -> String {
    let permanent = a.exemptions_total - a.seeded;
    format!(
        "unsafe-audit: PASS ({} sites; every one has its own SAFETY comment and a category its body or its callees support -- {} judged against a shape, {} with no body to judge (impl, trait, extern block, attribute) judged only on having a comment and a valid tag; \
         {} exempted, of which {} are seeded awaiting a sweep and {} permanent -- an exempted site is UNJUDGED. This does NOT check that any comment's prose is true: a green means a tag is not contradicted, not that a justification is correct)",
        a.sites.len(),
        a.judged,
        a.bodyless,
        a.exemptions_total,
        a.seeded,
        permanent
    )
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return;
    }

    let mut root = PathBuf::from(".");
    let mut json = false;
    let mut check = false;
    let mut print_ex = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                i += 1;
                if i < args.len() {
                    root = PathBuf::from(&args[i]);
                }
            }
            "--json" => json = true,
            "--check" => check = true,
            "--print-exemptions" => print_ex = true,
            other => {
                eprintln!("fjell-unsafe-audit: unrecognised argument: {other}");
                eprintln!("{USAGE}");
                process::exit(2);
            }
        }
        i += 1;
    }

    // The scan is the library's -- one computation, two callers (`landing-page` asks `fjell_unsafe_audit::total_sites`).
    let a = match fjell_unsafe_audit::scan(&root) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("fjell-unsafe-audit: {e}");
            process::exit(2);
        }
    };

    let total = a.sites.len();
    let missing = a.sites.iter().filter(|s| s.comment.is_none()).count();
    let covered = total - missing;
    let valid_cats = a
        .sites
        .iter()
        .filter(|s| s.comment.is_some() && s.has_category && s.unknown_tags.is_empty())
        .count();
    let missing_cats = a
        .sites
        .iter()
        .filter(|s| s.comment.is_some() && (!s.has_category || !s.unknown_tags.is_empty()))
        .count();

    if print_ex {
        // The unsupported, un-exempted sites as `Exemption` literals, to seed the list. A seeded entry is a debt, not a finding settled.
        for s in a
            .sites
            .iter()
            .filter(|s| !s.unsupported.is_empty() && s.exempt.is_none())
        {
            println!(
                "    Exemption {{ file: \"{}\", scope: \"{}\", n: {}, kind: SEEDED, reason: \"awaiting RFC-0.48-001's sweep: tagged {} on a body showing {}\" }},",
                s.file,
                s.scope,
                s.n,
                s.unsupported
                    .iter()
                    .map(|c| c.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
                s.kind.as_str()
            );
        }
        return;
    }

    if json {
        for s in &a.sites {
            let text = s.comment.clone().unwrap_or_default();
            println!(
                r#"{{"file":"{f}","line":{l},"kind":"{k}","has_safety":{h},"category":"{cat}","category_valid":{cv},"supported":{sup},"exempt":{ex},"safety_text":"{t}"}}"#,
                f = s.file.replace('\\', "/"),
                l = s.line,
                k = s.kind.as_str(),
                h = s.comment.is_some(),
                cat = s
                    .tags
                    .iter()
                    .map(|c| c.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
                cv = s.comment.is_some() && s.has_category && s.unknown_tags.is_empty(),
                sup = s.unsupported.is_empty(),
                ex = s.exempt.is_some(),
                t = text.replace('"', "\\\""),
            );
        }
    } else {
        println!("fjell-unsafe-audit  root={}", root.display());
        println!("  total unsafe sites : {total}");
        println!("  with SAFETY comment: {covered}");
        println!("  with valid category tag: {valid_cats}");
        if missing_cats > 0 {
            println!("  MISSING/UNKNOWN category: {missing_cats}");
        }
        println!("  missing comment    : {missing}");
        println!(
            "  exempted           : {} (seeded {}, permanent {})",
            a.exemptions_total,
            a.seeded,
            a.exemptions_total - a.seeded
        );
        if !a.problems.is_empty() {
            println!();
            println!("PROBLEMS ({}):", a.problems.len());
            for p in &a.problems {
                println!("  {p}");
            }
        } else {
            println!();
            println!("{}", pass_line(&a));
        }
    }

    if check && !a.problems.is_empty() {
        process::exit(1);
    }
    let _ = Category::CsrAsm; // keep the public enum referenced from main for the JSON writer's sake
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sentence that says what a green is not. **Pinned**: the overstatement RFC-0.48-002 exists to remove -- "N sites, all
    /// annotated" read as "every justification is true" -- must not be editable back in.
    #[test]
    fn the_pass_line_says_it_does_not_check_the_prose_and_counts_exemptions_apart() {
        let a = Analysis {
            exemptions_total: 5,
            seeded: 2,
            judged: 10,
            bodyless: 3,
            ..Default::default()
        };
        let l = pass_line(&a);
        assert!(
            l.contains("does NOT check that any comment's prose is true"),
            "{l}"
        );
        assert!(l.contains("an exempted site is UNJUDGED"), "{l}");
        assert!(
            l.contains("of which 2 are seeded awaiting a sweep and 3 permanent"),
            "{l}"
        );
        assert!(
            l.contains("not a justification is correct")
                || l.contains("not that a justification is correct"),
            "{l}"
        );
    }
}
