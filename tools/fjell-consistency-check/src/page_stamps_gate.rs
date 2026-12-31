//! RFC-0.57-002 D5: the `page-stamps` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::page_stamps::evaluate`, in the library, where its tests are.
//!
//! **In `ALL_SUBCHECKS` since round 3** (it was runnable by name only until the pages had been read: registered earlier it would have put `--all` and Gate 12
//! red for every page, correctly, and stamping them to make it green would have been the failure it exists to expose). The pages were read in rounds 1 and 2
//! and stamped as each was; the two the architect reads whole himself (`releasing/v1-limitations.md`, `releasing/v1-readiness.md`) are stamped at his review,
//! and until then this subcheck names those two and nothing else.

use fjell_consistency_check::page_stamps::{VERDICT_LIST, evaluate};
use fjell_consistency_check::release_records::{is_bare_tag, version_key};
use std::path::Path;
use std::process::ExitCode;

pub const NAME: &str = "page-stamps";
const BOOK_SRC: &str = "docs/src";

/// `(path under docs/src with `/`, text)` of every `.md` under `<root>/docs/src`, sorted by path.
fn read_pages(root: &Path) -> Result<Vec<(String, String)>, String> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) -> Result<(), String> {
        let rd =
            std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, out)?;
            } else if p.extension().is_some_and(|x| x == "md") {
                let rel = p
                    .strip_prefix(base)
                    .map_err(|e| e.to_string())?
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join("/");
                let text = std::fs::read_to_string(&p)
                    .map_err(|e| format!("cannot read {}: {e}", p.display()))?;
                out.push((rel, text));
            }
        }
        Ok(())
    }
    let base = root.join(BOOK_SRC);
    let mut out = Vec::new();
    walk(&base, &base, &mut out)?;
    out.sort();
    Ok(out)
}

/// The newest release's `(major, minor)`: the greatest bare tag with a record under `releases/`.
fn newest_release(root: &Path) -> Result<(u64, u64), String> {
    let rd = std::fs::read_dir(root.join("releases"))
        .map_err(|e| format!("cannot read releases/: {e}"))?;
    rd.flatten()
        .filter_map(|e| {
            e.file_name()
                .to_string_lossy()
                .strip_suffix(".md")
                .map(str::to_string)
        })
        .filter(|v| is_bare_tag(v))
        .filter_map(|v| version_key(&v))
        .max()
        .map(|(a, b, _)| (a, b))
        .ok_or_else(|| "releases/ holds no record: the newest release cannot be named".to_string())
}

pub fn check() -> ExitCode {
    check_in(Path::new("."))
}

pub fn check_in(root: &Path) -> ExitCode {
    let fail = |m: String| {
        eprintln!("{NAME}: FAIL — {m}");
        ExitCode::FAILURE
    };
    let list = match std::fs::read_to_string(root.join(VERDICT_LIST)) {
        Ok(t) => t,
        Err(e) => return fail(format!("cannot read the verdict list {VERDICT_LIST}: {e}")),
    };
    let pages = match read_pages(root) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let newest = match newest_release(root) {
        Ok(n) => n,
        Err(e) => return fail(e),
    };
    match evaluate(&pages, &list, newest) {
        Ok(r) => {
            println!(
                "{NAME}: PASS — {} pages under docs/src, each with one verdict in {VERDICT_LIST} ({} claim-bearing, each with one `Read against the tree at` stamp; {} normative, each saying so on its own page; {} records, each saying so on its own page; {} indexes or templates; the last two never stamped). \
                 {} stamped pages were last read before the newest release (milestone {}.{}){}. \
                 This reads a date: it does NOT judge whether a page is true, and a stamp can sit on a page that is wrong.",
                r.pages,
                r.claim_bearing,
                r.normative,
                r.records,
                r.indexes_or_templates,
                r.read_before_newest,
                newest.0,
                newest.1,
                r.oldest
                    .as_ref()
                    .map(|(p, s)| format!("; the oldest is {p}, read at {s}"))
                    .unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for p in &problems {
                eprintln!("{NAME}: FAIL — {p}");
            }
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tree(tag: &str, pages: &[(&str, &str)], list: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("fjell-page-stamps-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("releases")).unwrap();
        fs::write(root.join("releases/0.56.0.md"), "# r\n").unwrap();
        fs::create_dir_all(root.join("docs/src/assurance")).unwrap();
        fs::write(root.join(VERDICT_LIST), list).unwrap();
        for (p, t) in pages {
            let f = root.join(BOOK_SRC).join(p);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, t).unwrap();
        }
        root
    }
    const L: &str = "| Page | Verdict | Reason |\n|---|---|---|\n| `assurance/page-verdicts.md` | index or template | the list |\n| `a.md` | claim-bearing | r |\n";

    /// A scratch tree with its **own** text (E-169): the control is green, and each of the conditions that matter is red.
    #[test]
    fn a_scratch_tree_is_green_and_each_removal_makes_it_red() {
        let ok = [
            ("a.md", "# A\n\n**Read against the tree at:** 0.57\n"),
            ("assurance/page-verdicts.md", L),
        ];
        let root = tree("ok", &ok, L);
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        // one page's stamp removed
        fs::write(root.join("docs/src/a.md"), "# A\n").unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        fs::write(
            root.join("docs/src/a.md"),
            "# A\n\n**Read against the tree at:** 0.57\n",
        )
        .unwrap();
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        // one page added with no row
        fs::write(root.join("docs/src/new.md"), "# N\n").unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        fs::remove_file(root.join("docs/src/new.md")).unwrap();
        // the list gone
        fs::remove_file(root.join(VERDICT_LIST)).unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        let _ = fs::remove_dir_all(&root);
    }
}
