//! RFC-0.57-011: the `normative-text` subcheck's file-reading and printing half, and the command that writes the snapshot. The judgement is in the library
//! (`fjell_consistency_check::normative_text`, `normative_rows`), where its tests are.
//!
//! **The check only reads.** `fjell-consistency-check normative-accept --decision <D> <ID>…` (run as `cargo xtask normative-accept`) is the one way the file is
//! written after the first.

use fjell_consistency_check::normative_rows::{self, Tree};
use fjell_consistency_check::normative_text::{self, Decisions, HEADER, SNAPSHOT, Snapshot};
use fjell_consistency_check::page_stamps::{VERDICT_LIST, normative_pages};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub const NAME: &str = "normative-text";
const BOOK_SRC: &str = "docs/src";
const MAIN_RS: &str = "crates/fjell-tools/src/main.rs";
const PROFILES: &str = "tests/qemu/profiles";

/// The decisions of the repository: an RFC in any folder of `rfcs/`, an ADR in `docs/src/adr/`.
pub struct FsDecisions {
    root: PathBuf,
}

impl FsDecisions {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    /// The file a name stands for: `RFC-0.57-004` is `rfcs/<folder>/RFC-0.57-004-….md`, `RFC-061` is `rfcs/done/061-….md`, `ADR-0.57-001` is
    /// `docs/src/adr/ADR-0.57-001-….md` and `ADR-0010` is `docs/src/adr/0010-….md`. The name is followed by `-` in the file's, so `0.5-001` is not `0.57-001`.
    fn find(&self, name: &str) -> Result<PathBuf, String> {
        let (dirs, token): (&[&str], &str) = if let Some(t) = name.strip_prefix("RFC-") {
            (
                &[
                    "rfcs/proposed",
                    "rfcs/accepted",
                    "rfcs/done",
                    "rfcs/archive",
                ],
                t,
            )
        } else if let Some(t) = name.strip_prefix("ADR-") {
            (&["docs/src/adr"], t)
        } else {
            return Err("a decision is named `RFC-…` or `ADR-…`".to_string());
        };
        if token.is_empty()
            || !token
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        {
            return Err(format!("`{name}` is not the name of a decision"));
        }
        let prefixes = [format!("{}-{token}-", &name[..3]), format!("{token}-")];
        for dir in dirs {
            let Ok(rd) = std::fs::read_dir(self.root.join(dir)) else {
                continue;
            };
            for e in rd.flatten() {
                let f = e.file_name().to_string_lossy().to_string();
                let stem = f.strip_suffix(".md").unwrap_or(&f);
                let is = f.ends_with(".md")
                    && (stem == format!("{}-{token}", &name[..3])
                        || stem == token
                        || prefixes.iter().any(|p| f.starts_with(p.as_str())));
                if is {
                    return Ok(e.path());
                }
            }
        }
        Err(format!("no file of `{}` is `{name}`", dirs.join("`, `")))
    }
}

impl Decisions for FsDecisions {
    fn text(&self, name: &str) -> Result<String, String> {
        let p = self.find(name)?;
        std::fs::read_to_string(&p).map_err(|e| format!("cannot read {}: {e}", p.display()))
    }
}

/// `(path under docs/src with `/`, text)` of every `.md` under `<root>/docs/src`, sorted by path.
pub fn read_pages(root: &Path) -> Result<Vec<(String, String)>, String> {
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

/// What exists in the tree: the files git knows (tracked, and untracked that it does not ignore), the names the Rust sources declare, the crates, the test profiles, the commands.
fn read_tree(root: &Path) -> Result<Tree, String> {
    let mut tree = Tree::default();
    let files = fjell_repo_scope::files(root, fjell_repo_scope::Scope::Working)
        .map_err(|e| format!("cannot list the repository's files: {e}"))?;
    for f in files {
        let Ok(rel) = f.strip_prefix(root) else {
            continue;
        };
        let rel = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join("/");
        tree.add_path(&rel);
        if rel.ends_with(".rs") {
            if let Ok(text) = std::fs::read_to_string(&f) {
                tree.add_rust(&text);
            }
        } else if rel.ends_with("Cargo.toml") {
            if let Ok(text) = std::fs::read_to_string(&f) {
                let mut in_package = false;
                for l in text.lines() {
                    let l = l.trim();
                    if l.starts_with('[') {
                        in_package = l == "[package]";
                    } else if in_package {
                        if let Some(v) = l
                            .strip_prefix("name")
                            .and_then(|v| v.trim_start().strip_prefix('='))
                        {
                            let name = v.trim().trim_matches('"').to_string();
                            if let Some(short) = name.strip_prefix("fjell-") {
                                tree.crates.insert(short.to_string());
                            }
                            tree.crates.insert(name);
                            break;
                        }
                    }
                }
            }
        } else if let Some(profile) = rel.strip_prefix(&format!("{PROFILES}/")) {
            if let Some(name) = profile.strip_suffix(".toml") {
                tree.tiers.insert(name.to_string());
                if let Ok(text) = std::fs::read_to_string(&f) {
                    tree.profile_text.push_str(&text);
                    tree.profile_text.push('\n');
                }
            }
        }
    }
    for n in fjell_consistency_check::SUBCHECK_NAMES {
        tree.subchecks.insert((*n).to_string());
    }
    let main_rs = std::fs::read_to_string(root.join(MAIN_RS))
        .map_err(|e| format!("cannot read {MAIN_RS}: {e}"))?;
    let commands = fjell_consistency_check::xtask_commands::read_commands(&main_rs)
        .map_err(|e| format!("{MAIN_RS}: {e}"))?;
    tree.commands.extend(commands.dispatched);
    Ok(tree)
}

/// What the check reads, once.
struct World {
    pages: Vec<(String, String)>,
    normative: Vec<String>,
    snapshot: Snapshot,
    snapshot_problems: Vec<String>,
    pop: Result<normative_text::Population, Vec<String>>,
}

fn load(root: &Path) -> Result<World, String> {
    let list = std::fs::read_to_string(root.join(VERDICT_LIST))
        .map_err(|e| format!("cannot read the verdict list {VERDICT_LIST}: {e}"))?;
    let pages = read_pages(root)?;
    let normative = normative_pages(&list);
    if normative.is_empty() {
        return Err(format!(
            "{VERDICT_LIST} names no page with the verdict `normative`: there is nothing to read, and a check that reads nothing passes everything"
        ));
    }
    let text = std::fs::read_to_string(root.join(SNAPSHOT))
        .map_err(|e| format!("cannot read {SNAPSHOT}: {e}"))?;
    let (snapshot, snapshot_problems) = normative_text::parse_snapshot(&text);
    let pop = normative_text::population(&pages, &normative);
    Ok(World {
        pages,
        normative,
        snapshot,
        snapshot_problems,
        pop,
    })
}

pub fn check() -> ExitCode {
    check_in(Path::new("."))
}

pub fn check_in(root: &Path) -> ExitCode {
    let started = std::time::Instant::now();
    /// Every line names one identifier. A tree with an empty snapshot would print hundreds, so the first [`SHOWN`] are printed and the rest counted:
    /// fix those, and the next run prints the next.
    const SHOWN: usize = 60;
    let fail = |lines: &[String]| {
        for l in lines.iter().take(SHOWN) {
            eprintln!("{NAME}: FAIL — {l}");
        }
        if lines.len() > SHOWN {
            eprintln!(
                "{NAME}: FAIL — … and {} more, in the order of the pages",
                lines.len() - SHOWN
            );
        }
        ExitCode::FAILURE
    };
    let world = match load(root) {
        Ok(w) => w,
        Err(e) => return fail(&[e]),
    };
    let mut problems = world.snapshot_problems.clone();
    let pop = match &world.pop {
        Ok(p) => p,
        Err(e) => {
            problems.extend(e.iter().cloned());
            return fail(&problems);
        }
    };
    let decisions = FsDecisions::new(root);
    let mut verdict = None;
    match normative_text::judge(pop, &world.snapshot, &decisions) {
        Ok(v) => verdict = Some(v),
        Err(e) => problems.extend(e),
    }
    let mut status_line = String::new();
    match normative_rows::statuses(pop, &world.pages) {
        Err(e) => problems.extend(e),
        Ok((rows, count)) => match read_tree(root) {
            Err(e) => problems.push(e),
            Ok(tree) => match normative_rows::resolve(&rows, &tree, &decisions) {
                Err(e) => problems.extend(e),
                Ok(r) => {
                    let words: Vec<String> =
                        count.iter().map(|(w, n)| format!("{w} {n}")).collect();
                    let kinds: Vec<String> =
                        r.by_kind.iter().map(|(k, n)| format!("{n} {k}")).collect();
                    status_line = format!(
                        "statuses: {} identifiers carry a word of the page that defines it ({}); {} *Held* or *Met* rows, {} of them with at least one name that is found, resolved {} references ({}), and {} single words that are found nowhere were not judged by themselves; {} rows that say what is missing have it; {} *Replaced* rows name a decision that exists; {} rows owe nothing",
                        rows.len(),
                        words.join(", "),
                        r.held_rows,
                        r.found_rows,
                        r.by_kind.values().sum::<usize>(),
                        kinds.join(", "),
                        r.soft_unresolved,
                        r.lacking_rows,
                        r.replaced_rows,
                        r.nothing_rows
                    );
                }
            },
        },
    }
    if !problems.is_empty() {
        return fail(&problems);
    }
    let Some(v) = verdict else {
        return ExitCode::FAILURE;
    };
    for (page, n, kinds, uncovered) in &v.per_page {
        let by: Vec<String> = kinds
            .iter()
            .map(|(k, c)| format!("{c} {}", k.label()))
            .collect();
        println!(
            "  {page}: {n} ({}); {uncovered} lines under no identifier",
            by.join(", ")
        );
    }
    let by: Vec<String> = v
        .by_kind
        .iter()
        .map(|(k, c)| format!("{c} {}", k.label()))
        .collect();
    println!(
        "{NAME}: PASS — {} identifiers on {} normative pages ({}), each as recorded in {SNAPSHOT}: {} entries ({} retired, {} from the first file), {} decisions named by the entries, each a file that exists; for an entry after the first file it also names the identifier. {status_line}. Read in {} ms. \
         This compares words and resolves names; it does NOT judge whether a row is true, and a row can name a test that exists and tests something else.",
        v.identifiers,
        world.normative.len(),
        by.join(", "),
        v.recorded,
        v.retired,
        v.first,
        v.decisions,
        started.elapsed().as_millis()
    );
    ExitCode::SUCCESS
}

/// `normative-accept --decision <D> <ID>…`: write those entries, and only those. Refuses as a whole.
pub fn accept(args: &[String]) -> ExitCode {
    accept_in(Path::new("."), args)
}

pub fn accept_in(root: &Path, args: &[String]) -> ExitCode {
    let mut decision = None;
    let mut ids = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--decision" => decision = it.next().cloned(),
            f if f.starts_with("--") => {
                eprintln!(
                    "normative-accept: unknown flag `{f}`: it takes `--decision <RFC-… or ADR-…>` and the identifiers to accept"
                );
                return ExitCode::from(2);
            }
            id => ids.push(id.to_string()),
        }
    }
    let Some(decision) = decision else {
        eprintln!(
            "normative-accept: no decision. Usage: normative-accept --decision <RFC-… or ADR-…> <identifier>…   (there is no way to accept everything)"
        );
        return ExitCode::from(2);
    };
    let world = match load(root) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("normative-accept: {e}");
            return ExitCode::FAILURE;
        }
    };
    if !world.snapshot_problems.is_empty() {
        for p in &world.snapshot_problems {
            eprintln!("normative-accept: the snapshot cannot be read: {p}");
        }
        return ExitCode::FAILURE;
    }
    let pop = match &world.pop {
        Ok(p) => p,
        Err(e) => {
            for p in e {
                eprintln!("normative-accept: the pages cannot be read: {p}");
            }
            return ExitCode::FAILURE;
        }
    };
    match normative_text::accept(
        pop,
        &world.snapshot,
        &ids,
        &decision,
        &FsDecisions::new(root),
    ) {
        Err(e) => {
            for p in e {
                eprintln!("normative-accept: refused — {p}");
            }
            eprintln!("normative-accept: nothing was written");
            ExitCode::FAILURE
        }
        Ok(a) => {
            let text = normative_text::render(&a.snapshot, HEADER);
            if let Err(e) = std::fs::write(root.join(SNAPSHOT), text) {
                eprintln!("normative-accept: cannot write {SNAPSHOT}: {e}");
                return ExitCode::FAILURE;
            }
            println!(
                "normative-accept: wrote {} entr{} to {SNAPSHOT}, decided in {decision}:",
                a.written.len(),
                if a.written.len() == 1 { "y" } else { "ies" }
            );
            for w in &a.written {
                println!("  {w}");
            }
            if a.still_differs.is_empty() {
                println!("normative-accept: nothing else differs");
            } else {
                println!(
                    "normative-accept: {} other statement(s) still differ and were NOT accepted:",
                    a.still_differs.len()
                );
                for s in &a.still_differs {
                    println!("  {s}");
                }
            }
            ExitCode::SUCCESS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fjell_consistency_check::normative_text::{FOUNDING, Recorded, seal_of};

    const PAGE: &str = "# Page\n\n**Status:** Normative\n\n**Read against the tree at:** 0.57\n\n| Rule | What must be true | Today | Held by, or what is missing |\n|---|---|---|---|\n| AUD-012 | A refusal is *recorded*. | **Held** | `t` |\n| AUD-013 | Every grant has a reason | **Unchecked** | x |\n";
    const VERDICTS: &str = "| Page | Verdict | What it is |\n|---|---|---|\n| `design-rules/p.md` | normative | rules |\n";

    /// A small tree: one normative page, its first snapshot file, and two decisions. The second decision names `AUD-013` and the first does not.
    fn scratch(tag: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("fjell-normative-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in [
            "docs/src/assurance",
            "docs/src/design-rules",
            "rfcs/accepted",
        ] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("docs/src/assurance/page-verdicts.md"), VERDICTS).unwrap();
        std::fs::write(root.join("docs/src/design-rules/p.md"), PAGE).unwrap();
        std::fs::write(
            root.join("rfcs/accepted/RFC-0.58-001-grants.md"),
            "Decides AUD-013.\n",
        )
        .unwrap();
        std::fs::write(
            root.join("rfcs/accepted/RFC-0.58-002-other.md"),
            "Decides nothing about grants.\n",
        )
        .unwrap();
        let pages = read_pages(&root).unwrap();
        let pop = normative_text::population(&pages, &normative_pages(VERDICTS)).unwrap();
        let mut s = Snapshot::default();
        for e in pop.entries {
            s.entries.insert(
                e.id,
                Recorded {
                    digest: e.digest,
                    decision: FOUNDING.into(),
                    first: true,
                    retired: false,
                },
            );
        }
        s.seal = Some(seal_of(&s.entries));
        std::fs::write(root.join(SNAPSHOT), normative_text::render(&s, HEADER)).unwrap();
        root
    }

    fn words(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    fn snapshot_text(root: &Path) -> String {
        std::fs::read_to_string(root.join(SNAPSHOT)).unwrap()
    }

    #[test]
    fn the_command_on_a_real_file_writes_the_entry_it_is_given_and_no_other() {
        let root = scratch("one");
        let page = root.join("docs/src/design-rules/p.md");
        // Two rules reworded; one is accepted.
        let changed = PAGE
            .replace("Every grant has a reason", "Every grant has a lease")
            .replace("A refusal is *recorded*.", "A refusal is written down.");
        std::fs::write(&page, &changed).unwrap();
        let before = snapshot_text(&root);
        assert_eq!(
            accept_in(&root, &words(&["--decision", "RFC-0.58-001", "AUD-013"])),
            ExitCode::SUCCESS
        );
        let after = snapshot_text(&root);
        assert_ne!(before, after);
        let (snap, problems) = normative_text::parse_snapshot(&after);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(snap.entries["AUD-013"].decision, "RFC-0.58-001");
        assert!(!snap.entries["AUD-013"].first);
        // The other is exactly as it was written.
        let (old, _) = normative_text::parse_snapshot(&before);
        assert_eq!(snap.entries["AUD-012"], old.entries["AUD-012"]);
        // The check still refuses that one, by name.
        let w = load(&root).unwrap();
        let e = normative_text::judge(
            w.pop.as_ref().unwrap(),
            &w.snapshot,
            &FsDecisions::new(&root),
        )
        .unwrap_err();
        assert!(
            e.iter().any(|l| l.contains("AUD-012")) && !e.iter().any(|l| l.contains("AUD-013")),
            "{e:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Amendment 1, point 4: the command writes nothing into a file whose seal is not right, even for a change it would have accepted.
    #[test]
    fn the_command_writes_nothing_into_a_file_that_was_changed_by_hand() {
        let root = scratch("seal");
        let page = root.join("docs/src/design-rules/p.md");
        std::fs::write(
            &page,
            PAGE.replace("Every grant has a reason", "Every grant has a lease"),
        )
        .unwrap();
        // Somebody changes a decision in the file by hand, and leaves the seal as it was.
        let text = snapshot_text(&root);
        let by_hand = text.replacen("decision = \"founding\"", "decision = \"RFC-0.58-001\"", 1);
        assert_ne!(text, by_hand);
        std::fs::write(root.join(SNAPSHOT), &by_hand).unwrap();
        assert_ne!(
            accept_in(&root, &words(&["--decision", "RFC-0.58-001", "AUD-013"])),
            ExitCode::SUCCESS
        );
        assert_eq!(snapshot_text(&root), by_hand, "the command wrote");
        // The check refuses it as well, for its seal (and for no other reason: the words are as the file has them).
        let w = load(&root).unwrap();
        let e = normative_text::judge(
            w.pop.as_ref().unwrap(),
            &w.snapshot,
            &FsDecisions::new(&root),
        )
        .unwrap_err();
        assert!(e.iter().any(|l| l.contains("`seal`")), "{e:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_refused_command_leaves_the_file_as_it_was() {
        let root = scratch("refuse");
        let page = root.join("docs/src/design-rules/p.md");
        std::fs::write(
            &page,
            PAGE.replace("Every grant has a reason", "Every grant has a lease"),
        )
        .unwrap();
        let before = snapshot_text(&root);
        for args in [
            // A decision that does not exist; one that does not name the rule; `founding`; nothing to accept; a flag it does not know.
            &["--decision", "RFC-9.9-999", "AUD-013"][..],
            &["--decision", "RFC-0.58-002", "AUD-013"][..],
            &["--decision", "founding", "AUD-013"][..],
            &["--decision", "RFC-0.58-001"][..],
            &["--all", "--decision", "RFC-0.58-001"][..],
            &["AUD-013"][..],
        ] {
            assert_ne!(
                accept_in(&root, &words(args)),
                ExitCode::SUCCESS,
                "{args:?}"
            );
            assert_eq!(snapshot_text(&root), before, "{args:?} wrote");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_tree_whose_verdict_list_names_no_normative_page_is_refused_not_passed() {
        let root = scratch("empty");
        std::fs::write(
            root.join("docs/src/assurance/page-verdicts.md"),
            "| Page | Verdict | What it is |\n|---|---|---|\n| `design-rules/p.md` | claims | x |\n",
        )
        .unwrap();
        assert!(
            load(&root)
                .err()
                .is_some_and(|e| e.contains("nothing to read"))
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The command writes the file with `render`. If `render` did not give the committed file back from what it reads, the first use of the command would
    /// rewrite all of it, and the diff of one accepted entry would be the whole file.
    #[test]
    fn the_committed_file_is_what_the_command_would_write_from_it() {
        let text = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../")
                .join(SNAPSHOT),
        )
        .expect("the snapshot file");
        let (snap, problems) = normative_text::parse_snapshot(&text);
        assert!(problems.is_empty(), "{problems:?}");
        assert!(text == normative_text::render(&snap, HEADER));
    }

    #[test]
    fn a_decision_is_found_by_name_and_only_by_its_own() {
        let root = scratch("names");
        let d = FsDecisions::new(&root);
        assert!(d.text("RFC-0.58-001").unwrap().contains("AUD-013"));
        assert!(d.text("RFC-0.58-00").is_err(), "a prefix is not the name");
        assert!(d.text("RFC-0.58-999").is_err());
        assert!(d.text("../secret").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
