//! RFC-0.57-002 Amendment 1 (A2): the `xtask-commands` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::xtask_commands::judge`, in the library, where its tests are.
//!
//! The pages it reads are every `.md` under `docs/src` except `docs/src/history/` (the records of the moves, which the audit does not
//! read for claims), and `README.md` and `crates/fjell-os/README.md`.

use fjell_consistency_check::xtask_commands::judge;
use std::path::Path;
use std::process::ExitCode;

pub const NAME: &str = "xtask-commands";
const MAIN_RS: &str = "crates/fjell-tools/src/main.rs";
const BOOK_SRC: &str = "docs/src";
const NOT_READ: &str = "history";
const READMES: [&str; 2] = ["README.md", "crates/fjell-os/README.md"];

/// `(path from the root with `/`, text)`: the book's pages outside `history/`, then the READMEs, sorted by path.
fn read_pages(root: &Path) -> Result<Vec<(String, String)>, String> {
    fn walk(
        dir: &Path,
        base: &Path,
        root: &Path,
        out: &mut Vec<(String, String)>,
    ) -> Result<(), String> {
        let rd =
            std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.strip_prefix(base).is_ok_and(|r| r == Path::new(NOT_READ)) {
                    continue;
                }
                walk(&p, base, root, out)?;
            } else if p.extension().is_some_and(|x| x == "md") {
                let text = std::fs::read_to_string(&p)
                    .map_err(|e| format!("cannot read {}: {e}", p.display()))?;
                out.push((rel(&p, root)?, text));
            }
        }
        Ok(())
    }
    fn rel(p: &Path, root: &Path) -> Result<String, String> {
        Ok(p.strip_prefix(root)
            .map_err(|e| e.to_string())?
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join("/"))
    }
    let mut out = Vec::new();
    walk(&root.join(BOOK_SRC), &root.join(BOOK_SRC), root, &mut out)?;
    for r in READMES {
        let p = root.join(r);
        let text = std::fs::read_to_string(&p).map_err(|e| format!("cannot read {r}: {e}"))?;
        out.push((r.to_string(), text));
    }
    out.sort();
    Ok(out)
}

pub fn check() -> ExitCode {
    check_in(Path::new("."))
}

pub fn check_in(root: &Path) -> ExitCode {
    let fail = |m: String| {
        eprintln!("{NAME}: FAIL — {m}");
        ExitCode::FAILURE
    };
    let main_rs = match std::fs::read_to_string(root.join(MAIN_RS)) {
        Ok(t) => t,
        Err(e) => return fail(format!("cannot read the dispatch {MAIN_RS}: {e}")),
    };
    let pages = match read_pages(root) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    match judge(&main_rs, &pages) {
        Ok(line) => {
            println!("{line}");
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

    const MAIN: &str = "match a {\n        Some(\"build\") => b(),\n        Some(\"key\") => k(),\n}\n\nfn usage() {\n    eprintln!(\n        \"Usage\n\nBuild:\n  build\n  key <gen|show>\n\"\n    );\n}\n";

    fn tree(tag: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("fjell-xtask-commands-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates/fjell-tools/src")).unwrap();
        fs::create_dir_all(root.join("crates/fjell-os")).unwrap();
        fs::create_dir_all(root.join("docs/src/history")).unwrap();
        fs::create_dir_all(root.join("docs/src/ops")).unwrap();
        fs::write(root.join(MAIN_RS), MAIN).unwrap();
        fs::write(root.join("README.md"), "Run `cargo xtask build`.\n").unwrap();
        fs::write(root.join("crates/fjell-os/README.md"), "No commands.\n").unwrap();
        fs::write(
            root.join("docs/src/ops/g.md"),
            "```\ncargo xtask key gen\n```\n",
        )
        .unwrap();
        root
    }

    /// A scratch tree with its own text (E-169): green, then each condition that matters turns it red, and history/ is not read.
    #[test]
    fn a_scratch_tree_is_green_and_each_change_that_matters_makes_it_red() {
        let root = tree("a");
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        // a command renamed in a page
        fs::write(
            root.join("docs/src/ops/g.md"),
            "```\ncargo xtask fleet status\n```\n",
        )
        .unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        // a subcommand that does not exist, in a README
        fs::write(
            root.join("docs/src/ops/g.md"),
            "```\ncargo xtask key gen\n```\n",
        )
        .unwrap();
        fs::write(root.join("README.md"), "`cargo xtask key revoke`\n").unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        fs::write(root.join("README.md"), "Run `cargo xtask build`.\n").unwrap();
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        // history/ is not read: the same wrong command there is not found
        fs::write(
            root.join("docs/src/history/h.md"),
            "cargo xtask fleet status\n",
        )
        .unwrap();
        assert_eq!(check_in(&root), ExitCode::SUCCESS);
        // an unreadable command list
        fs::write(root.join(MAIN_RS), "nothing\n").unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        fs::remove_file(root.join(MAIN_RS)).unwrap();
        assert_eq!(check_in(&root), ExitCode::FAILURE);
        let _ = fs::remove_dir_all(&root);
    }
}
