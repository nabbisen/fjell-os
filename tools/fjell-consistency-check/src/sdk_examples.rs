//! RFC-0.57-002 Amendment 3 A1: **an example in `docs/src/sdk/` is a file that the build compiles**, and the page includes the file.
//!
//! Four of the cookbook's seven recipes could not compile, and one manifest was refused by the tool the page named; all had been published as
//! *verified*. A block of Rust typed into a page is checked by nobody. The rule that closes it is about where the example lives:
//!
//! * a ```` ```rust ```` or ```` ```toml ```` block in a page of `docs/src/sdk/` **holds nothing but one `{{#include <file>}}` line** (an anchor,
//!   `{{#include <file>:<name>}}`, is allowed, and the file must carry that anchor). A block with anything else in it is code typed into the
//!   page, and it is RED, naming the page and the line;
//! * the file it includes **exists**, and is one of three kinds, each of which a gate already runs:
//!   - a Rust file or `Cargo.toml` of a crate under `crates/services/<crate>/` -- built for RISC-V by `cargo xtask sdk-examples`
//!     ([`service_crates`] is the list it builds: the crates the pages include, so there is no second list to fall out of step);
//!   - a Rust file under `examples/` that **a test under `crates/*/tests/` names** (`#[path = "..."]`), so the host test build compiles it;
//!   - a TOML file under `examples/`, which a host test in `fjell-tools` lints, every one of them, with the command the pages tell a reader to run.
//!
//! **What it does not do, and its PASS line says so:** it does not compile anything, and it does not judge that an included example says what
//! the page around it says. It closes the way an unchecked example got onto a page: by being typed there. A fence of another language
//! (`bash`, `text`, none) is not read: a shell line is checked by `xtask-commands`, and prose is the reader's.

/// The pages this reads: every `.md` under this directory.
pub const PAGES_DIR: &str = "docs/src/sdk";

/// The name `consistency-check` runs it by.
pub const NAME: &str = "sdk-examples";

/// A fenced block of a language this check reads.
#[derive(Debug, PartialEq, Eq)]
pub struct Block {
    pub page: String,
    /// The line of the opening fence, from 1.
    pub line: usize,
    /// `rust` or `toml`.
    pub lang: String,
    /// The block's body with blank lines removed, each line trimmed.
    pub body: Vec<String>,
}

/// An include a page makes: where, and what it names, as a path from the repository root.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Include {
    pub page: String,
    pub line: usize,
    pub path: String,
    pub anchor: Option<String>,
}

/// The first word of a fence's info string, lower-cased (`rust,ignore` and `rust no_run` are `rust`).
fn lang_of(info: &str) -> String {
    info.trim()
        .split(|c: char| c == ',' || c.is_whitespace())
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// Is `lang` one this check reads.
fn watched(lang: &str) -> bool {
    matches!(lang, "rust" | "rs" | "toml")
}

/// Every fenced block of a watched language in `text`.
pub fn blocks(page: &str, text: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut open: Option<(usize, String, Vec<String>, String)> = None;
    for (i, raw) in text.lines().enumerate() {
        let t = raw.trim_start();
        // A fence is three or more backticks (or tildes); the closing one is at least as long and has no info string.
        let fence_len = t.chars().take_while(|&c| c == '`').count();
        let fence_len = if fence_len >= 3 { fence_len } else { 0 };
        match &mut open {
            None => {
                if fence_len >= 3 {
                    let marker = "`".repeat(fence_len);
                    let lang = lang_of(&t[fence_len..]);
                    open = Some((i + 1, lang, Vec::new(), marker));
                }
            }
            Some((_, _, body, marker)) => {
                if fence_len >= marker.len() && t[fence_len..].trim().is_empty() {
                    let (line, lang, body, _) = open.take().expect("open");
                    if watched(&lang) {
                        out.push(Block {
                            page: page.to_string(),
                            line,
                            lang,
                            body,
                        });
                    }
                } else if !raw.trim().is_empty() {
                    body.push(raw.trim().to_string());
                }
            }
        }
    }
    // A fence never closed is a block, too: its body is whatever follows.
    if let Some((line, lang, body, _)) = open {
        if watched(&lang) {
            out.push(Block {
                page: page.to_string(),
                line,
                lang,
                body,
            });
        }
    }
    out
}

/// `{{#include path}}` or `{{#include path:anchor}}`, and nothing else on the line.
fn parse_include(line: &str) -> Option<(String, Option<String>)> {
    let inner = line
        .trim()
        .strip_prefix("{{#include")?
        .strip_suffix("}}")?
        .trim();
    if inner.is_empty() || inner.contains(char::is_whitespace) || inner.contains("{{") {
        return None;
    }
    // A path may not hold a colon of its own here (a Windows drive is not a thing in this repository), so the last colon is the anchor's.
    match inner.rsplit_once(':') {
        Some((p, a)) if !p.is_empty() && !a.is_empty() && !a.contains('/') => {
            Some((p.to_string(), Some(a.to_string())))
        }
        Some(_) => None,
        None => Some((inner.to_string(), None)),
    }
}

/// `dir` joined with `rel`, with `.` and `..` resolved, `/`-separated. `None` if it leaves the root.
pub fn resolve(dir: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for seg in rel.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            s => parts.push(s),
        }
    }
    Some(parts.join("/"))
}

fn dir_of(page: &str) -> &str {
    page.rsplit_once('/').map_or("", |(d, _)| d)
}

/// The includes of every page, and the blocks that are not exactly one include. `pages` is `(path from the repository root, text)`.
pub fn includes_and_loose_blocks(pages: &[(String, String)]) -> (Vec<Include>, Vec<Block>) {
    let mut includes = Vec::new();
    let mut loose = Vec::new();
    for (page, text) in pages {
        for b in blocks(page, text) {
            let single = match b.body.as_slice() {
                [only] => parse_include(only),
                _ => None,
            };
            match single {
                Some((rel, anchor)) => match resolve(dir_of(page), &rel) {
                    Some(path) => includes.push(Include {
                        page: page.clone(),
                        line: b.line,
                        path,
                        anchor,
                    }),
                    None => loose.push(b),
                },
                None => loose.push(b),
            }
        }
    }
    (includes, loose)
}

/// The crates under `crates/services/` that the pages include a file of: **what `cargo xtask sdk-examples` builds for RISC-V**.
pub fn service_crates(pages: &[(String, String)]) -> Vec<String> {
    let (includes, _) = includes_and_loose_blocks(pages);
    let mut names: Vec<String> = includes
        .iter()
        .filter_map(|i| i.path.strip_prefix("crates/services/"))
        .filter_map(|rest| rest.split('/').next())
        .map(str::to_string)
        .collect();
    names.sort();
    names.dedup();
    names
}

/// What the judgement needs to know about the tree.
pub trait Tree {
    /// The text of a file, by path from the repository root; `None` if there is none.
    fn read(&self, path: &str) -> Option<String>;
    /// Every Rust file under `crates/*/tests/`, as `(path, text)`.
    fn test_sources(&self) -> Vec<(String, String)>;
}

#[derive(Debug, PartialEq, Eq)]
pub struct Verdict {
    /// One message per failure, each naming the page and the line.
    pub failures: Vec<String>,
    /// How many includes were read and found well formed (the figure the PASS line prints).
    pub includes: usize,
    /// How many blocks, in all.
    pub blocks: usize,
}

/// Judge `pages` against `tree`. Each failure has its own message.
pub fn judge(pages: &[(String, String)], tree: &dyn Tree) -> Verdict {
    let (includes, loose) = includes_and_loose_blocks(pages);
    let mut failures = Vec::new();
    if pages.is_empty() {
        failures.push(format!(
            "no page was read under {PAGES_DIR}: a check over nothing is not a pass"
        ));
    }
    for b in &loose {
        failures.push(format!(
            "{}:{}: a ```{} block holds code typed into the page. An example here is a file the build compiles, included with one \
             `{{{{#include <file>}}}}` line (RFC-0.57-002 Amendment 3 A1)",
            b.page, b.line, b.lang
        ));
    }
    let tests = tree.test_sources();
    for inc in &includes {
        let at = format!("{}:{}", inc.page, inc.line);
        let Some(text) = tree.read(&inc.path) else {
            failures.push(format!("{at}: includes {}, which does not exist", inc.path));
            continue;
        };
        if let Some(a) = &inc.anchor {
            if !text.contains(&format!("ANCHOR: {a}")) {
                failures.push(format!(
                    "{at}: includes {} at anchor `{a}`, which the file does not have",
                    inc.path
                ));
            }
        }
        let is_rs = inc.path.ends_with(".rs");
        let is_toml = inc.path.ends_with(".toml");
        let in_service = inc.path.starts_with("crates/services/")
            && inc.path.splitn(4, '/').count() >= 4
            && (is_rs || inc.path.ends_with("/Cargo.toml"));
        let in_examples_rs = inc.path.starts_with("examples/") && is_rs;
        let in_examples_toml = inc.path.starts_with("examples/") && is_toml;
        if in_service || in_examples_toml {
            continue;
        }
        if in_examples_rs {
            if !tests.iter().any(|(_, t)| t.contains(inc.path.as_str())) {
                failures.push(format!(
                    "{at}: includes {}, which no test under crates/*/tests/ names, so no host build compiles it",
                    inc.path
                ));
            }
            continue;
        }
        failures.push(format!(
            "{at}: includes {}, which is not a file any gate compiles or lints: it must be a Rust file or Cargo.toml under \
             crates/services/<crate>/, a Rust file under examples/ that a test names, or a TOML file under examples/",
            inc.path
        ));
    }
    Verdict {
        failures,
        includes: includes.len(),
        blocks: includes.len() + loose.len(),
    }
}

/// The pages: `(path from the repository root, text)` of every `.md` under [`PAGES_DIR`], by the shared scope (`fjell-repo-scope`, working
/// copy: a page not yet committed is read too).
pub fn read_pages(root: &std::path::Path) -> Result<Vec<(String, String)>, String> {
    use fjell_repo_scope::Scope;
    let files = fjell_repo_scope::files_with_extension(root, Scope::Working, "md")
        .map_err(|e| format!("cannot list the repository's files: {e}"))?;
    let mut out = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(root)
            .unwrap_or(&f)
            .to_string_lossy()
            .replace('\\', "/");
        if rel.starts_with(&format!("{PAGES_DIR}/")) {
            let text = std::fs::read_to_string(&f)
                .map_err(|e| format!("cannot read {}: {e}", f.display()))?;
            out.push((rel, text));
        }
    }
    out.sort();
    Ok(out)
}

/// The real tree, read from `root`.
pub struct FsTree<'a>(pub &'a std::path::Path);

impl Tree for FsTree<'_> {
    fn read(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(path)).ok()
    }
    fn test_sources(&self) -> Vec<(String, String)> {
        use fjell_repo_scope::Scope;
        let Ok(files) = fjell_repo_scope::files_with_extension(self.0, Scope::Working, "rs") else {
            return Vec::new();
        };
        files
            .into_iter()
            .filter_map(|f| {
                let rel = f
                    .strip_prefix(self.0)
                    .unwrap_or(&f)
                    .to_string_lossy()
                    .replace('\\', "/");
                let parts: Vec<&str> = rel.split('/').collect();
                // crates/<crate>/tests/<file>.rs, and crates/<group>/<crate>/tests/<file>.rs
                let is_test = parts.first() == Some(&"crates") && parts.contains(&"tests");
                if !is_test {
                    return None;
                }
                let text = std::fs::read_to_string(&f).ok()?;
                Some((rel, text))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct Fake {
        files: BTreeMap<String, String>,
        tests: Vec<(String, String)>,
    }
    impl Tree for Fake {
        fn read(&self, p: &str) -> Option<String> {
            self.files.get(p).cloned()
        }
        fn test_sources(&self) -> Vec<(String, String)> {
            self.tests.clone()
        }
    }

    fn page(text: &str) -> Vec<(String, String)> {
        vec![("docs/src/sdk/p.md".to_string(), text.to_string())]
    }

    fn tree() -> Fake {
        let mut files = BTreeMap::new();
        files.insert(
            "crates/services/fjell-example-service/src/main.rs".to_string(),
            "// ANCHOR: serve\nfn x() {}\n// ANCHOR_END: serve\n".to_string(),
        );
        files.insert(
            "crates/services/fjell-example-service/Cargo.toml".to_string(),
            "[package]\n".to_string(),
        );
        files.insert("examples/sdk/recipes.rs".to_string(), "fn r() {}\n".into());
        files.insert("examples/sdk/orphan.rs".to_string(), "fn r() {}\n".into());
        files.insert("examples/cap-manifest.toml".to_string(), "a = 1\n".into());
        files.insert("docs/notes.txt".to_string(), "x\n".into());
        Fake {
            files,
            tests: vec![(
                "crates/fjell-sdk/tests/cookbook.rs".to_string(),
                "#[path = \"../../../examples/sdk/recipes.rs\"]\nmod recipes;\n".to_string(),
            )],
        }
    }

    const GOOD: &str = "# P\n\n```rust\n{{#include ../../../crates/services/fjell-example-service/src/main.rs:serve}}\n```\n\n```toml\n{{#include ../../../examples/cap-manifest.toml}}\n```\n\n```rust\n{{#include ../../../examples/sdk/recipes.rs}}\n```\n\n```toml\n{{#include ../../../crates/services/fjell-example-service/Cargo.toml}}\n```\n";

    #[test]
    fn a_page_of_includes_passes() {
        let v = judge(&page(GOOD), &tree());
        assert_eq!(v.failures, Vec::<String>::new());
        assert_eq!((v.includes, v.blocks), (4, 4));
    }

    #[test]
    fn code_typed_into_a_page_is_refused_naming_the_page_and_the_line() {
        let text = format!("{GOOD}\n```rust\nlet x = 1;\n```\n");
        let v = judge(&page(&text), &tree());
        assert_eq!(v.failures.len(), 1, "{:?}", v.failures);
        assert!(
            v.failures[0].starts_with(
                "docs/src/sdk/p.md:19: a ```rust block holds code typed into the page"
            ),
            "{}",
            v.failures[0]
        );
    }

    #[test]
    fn a_toml_block_typed_into_a_page_is_refused() {
        let v = judge(&page("```toml\nservice = \"x\"\n```\n"), &tree());
        assert!(v.failures[0].contains("docs/src/sdk/p.md:1: a ```toml block"));
    }

    #[test]
    fn the_info_string_does_not_hide_the_language() {
        for info in ["rust,ignore", "rust no_run", "Rust", "toml,edition2021"] {
            let v = judge(&page(&format!("```{info}\nlet x = 1;\n```\n")), &tree());
            assert!(
                v.failures.iter().any(|f| f.contains("typed into the page")),
                "{info}: {:?}",
                v.failures
            );
        }
    }

    #[test]
    fn an_include_with_code_beside_it_is_refused() {
        let text = "```rust\nuse x;\n{{#include ../../../examples/sdk/recipes.rs}}\n```\n";
        let v = judge(&page(text), &tree());
        assert!(
            v.failures[0].contains("typed into the page"),
            "{:?}",
            v.failures
        );
    }

    #[test]
    fn a_fence_of_another_language_is_not_read() {
        let text = "```bash\ncargo xtask build\n```\n\n```\nplain\n```\n\n```text\nx\n```\n\n```rust\n{{#include ../../../examples/sdk/recipes.rs}}\n```\n";
        let v = judge(&page(text), &tree());
        assert_eq!(v.failures, Vec::<String>::new());
    }

    #[test]
    fn a_missing_file_is_refused() {
        let text = "```rust\n{{#include ../../../examples/sdk/gone.rs}}\n```\n";
        let v = judge(&page(text), &tree());
        assert!(
            v.failures[0].contains(
                "docs/src/sdk/p.md:1: includes examples/sdk/gone.rs, which does not exist"
            )
        );
    }

    #[test]
    fn a_missing_anchor_is_refused() {
        let text = "```rust\n{{#include ../../../crates/services/fjell-example-service/src/main.rs:nope}}\n```\n";
        let v = judge(&page(text), &tree());
        assert!(v.failures[0].contains("anchor `nope`"), "{:?}", v.failures);
    }

    #[test]
    fn an_example_no_test_names_is_refused() {
        let text = "```rust\n{{#include ../../../examples/sdk/orphan.rs}}\n```\n";
        let v = judge(&page(text), &tree());
        assert!(
            v.failures[0].contains("no test under crates/*/tests/ names"),
            "{:?}",
            v.failures
        );
    }

    #[test]
    fn a_file_no_gate_compiles_is_refused() {
        let text = "```rust\n{{#include ../../../docs/notes.txt}}\n```\n";
        let v = judge(&page(text), &tree());
        assert!(
            v.failures[0].contains("not a file any gate compiles or lints"),
            "{:?}",
            v.failures
        );
    }

    #[test]
    fn no_pages_is_not_a_pass() {
        let v = judge(&[], &tree());
        assert!(v.failures[0].contains("a check over nothing is not a pass"));
    }

    #[test]
    fn the_service_crates_are_the_ones_the_pages_include() {
        assert_eq!(
            service_crates(&page(GOOD)),
            vec!["fjell-example-service".to_string()]
        );
        assert!(service_crates(&page("```rust\nlet x = 1;\n```\n")).is_empty());
    }

    #[test]
    fn a_path_is_resolved_from_the_page() {
        assert_eq!(
            resolve("docs/src/sdk", "../../../examples/a.rs").as_deref(),
            Some("examples/a.rs")
        );
        assert_eq!(resolve("docs", "../../x"), None);
    }

    #[test]
    fn a_four_backtick_fence_is_closed_by_four() {
        let text = "````rust\nlet a = 1;\n```\nlet b = 2;\n````\n";
        let b = blocks("p.md", text);
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].body.len(), 3);
    }
}
