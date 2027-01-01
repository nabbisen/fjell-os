//! RFC-0.57-009 D5/A5: **no tool of this repository stops a process it did not start, and none finds a process by name.**
//!
//! the three-node demo's `down` command ran `pkill -f qemu-system-riscv64`, which stops every QEMU on the machine -- the owner's virtual machines
//! included. The rule that replaced it is that a tool stops what it started, by the handle it got when it started it, and nothing in
//! `crates/`, `tools/`, `scripts/`, `xtask/` or `.github/` looks a process up by name. This is the check that holds the rule.
//!
//! **What it reads:** every tracked source file under those folders (not Markdown), skipping comment lines, for the ways this
//! repository's languages offer to find or stop a process by name -- the commands [`COMMANDS`], the process-table queries
//! [`PROCESS_TABLE`], and a read of `/proc/<pid>/cmdline` or `comm`.
//!
//! **What it cannot do, and says so:** prove that no *other* way exists. A process can be found by name through a library this list does
//! not know, by walking `/proc` some other way, or by building the command at run time from pieces; a text scan sees none of those. The
//! check holds the *known* ways shut, and the rule itself is carried by review. A check that claimed more would be a green nobody had
//! earned.
//!
//! **One exemption:** this file holds the names (it has to), and is exempt **by path, with that reason**; an exemption for a file that
//! does not exist, or no longer names anything, fails.

/// Commands that find or stop a process by name. A whole word, so `pkill` is a hit and `skill_name` is not.
pub const COMMANDS: &[&str] = &[
    "pkill",
    "killall",
    "killall5",
    "pgrep",
    "pidof",
    "taskkill",
    "fuser",
    "processes_by_name",
    "processes_by_exact_name",
];

/// Process-table queries, as the text they begin with, at the start of a word. `ps -e` covers `-ef` and `-eo`; `ps -C` selects by name.
/// `ps -p <pid>` is not here: it asks about a process whose id is already known.
pub const PROCESS_TABLE: &[&str] = &[
    "ps aux",
    "ps ax",
    "ps -e",
    "ps -A",
    "ps -C",
    "Command::new(\"ps\")",
];

/// The folders whose files are read.
pub const ROOTS: &[&str] = &["crates/", "tools/", "scripts/", "xtask/", ".github/"];

/// Source extensions read. Markdown is not source: a page may name `pkill` to say what a tool no longer does.
pub const EXTENSIONS: &[&str] = &["rs", "sh", "bash", "zsh", "py", "yml", "yaml", "toml"];

/// The file that holds the names because it is the check, with the reason. Compared as repository-relative paths.
pub const EXEMPT: &[(&str, &str)] = &[(
    "tools/fjell-consistency-check/src/process_by_name.rs",
    "this file lists the names it looks for, and its tests contain samples",
)];

#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    pub path: String,
    pub line: usize,
    pub what: String,
}

/// Whether `rel` is a file this check reads: under a root, with a source extension.
pub fn is_read(rel: &str) -> bool {
    ROOTS.iter().any(|r| rel.starts_with(r))
        && rel
            .rsplit_once('.')
            .is_some_and(|(_, e)| EXTENSIONS.contains(&e))
}

/// Whether `line` is only a comment, in the language `rel` is written in (`//` for Rust, `#` for the rest).
fn is_comment(rel: &str, line: &str) -> bool {
    let t = line.trim_start();
    if rel.ends_with(".rs") {
        t.starts_with("//")
    } else {
        t.starts_with('#')
    }
}

/// `word` occurs in `line` as a whole word: not preceded or followed by a letter, digit or underscore.
fn has_word(line: &str, word: &str) -> bool {
    let b = line.as_bytes();
    let is_w = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    line.match_indices(word).any(|(i, _)| {
        let before = i == 0 || !is_w(b[i - 1]);
        let after = i + word.len() >= b.len() || !is_w(b[i + word.len()]);
        before && after
    })
}

/// `text` occurs in `line` at the start of a word: `ps -e` is in `ps -eo comm` and not in `steps -e`.
fn starts_word(line: &str, text: &str) -> bool {
    let b = line.as_bytes();
    line.match_indices(text)
        .any(|(i, _)| i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
}

/// Every known way to find or stop a process by name that `text` (the file `path`) uses outside a comment.
pub fn scan(path: &str, text: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if is_comment(path, line) {
            continue;
        }
        let mut say = |what: String| {
            hits.push(Hit {
                path: path.to_string(),
                line: n + 1,
                what,
            })
        };
        for c in COMMANDS {
            if has_word(line, c) {
                say(format!("`{c}` finds or stops a process by name"));
            }
        }
        for q in PROCESS_TABLE {
            if starts_word(line, q) {
                say(format!(
                    "`{}` lists the process table, to find a process by name",
                    q.trim()
                ));
            }
        }
        if line.contains("/proc")
            && (line.contains("cmdline") || line.contains("/comm") || line.contains("\"comm\""))
        {
            say("reads a process's name from /proc".to_string());
        }
    }
    hits
}

/// What the check found: every hit outside the exempt files, and every exemption that is stale.
pub struct Verdict {
    pub scanned: usize,
    pub hits: Vec<Hit>,
    pub stale: Vec<String>,
}

/// `files`: `(repository-relative path, text)` for every tracked file this check reads ([`is_read`]); a file that is not UTF-8 is not passed.
pub fn judge(files: &[(String, String)]) -> Verdict {
    let mut hits = Vec::new();
    for (p, t) in files {
        if EXEMPT.iter().any(|(e, _)| e == p) {
            continue;
        }
        hits.extend(scan(p, t));
    }
    let mut stale = Vec::new();
    for (e, why) in EXEMPT {
        match files.iter().find(|(p, _)| p == e) {
            None => stale.push(format!("stale exemption `{e}` ({why}): no such tracked file is read")),
            Some((p, t)) if scan(p, t).is_empty() => stale.push(format!(
                "stale exemption `{e}` ({why}): the file names none of the known ways, so there is nothing to exempt"
            )),
            Some(_) => {}
        }
    }
    Verdict {
        scanned: files.len(),
        hits,
        stale,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(p: &str, t: &str) -> (String, String) {
        (p.to_string(), t.to_string())
    }

    /// A sample's command name, as a `String`. The names are written out in full in this file, which `EXEMPT` excludes by path.
    fn cmd(name: &str) -> String {
        name.to_string()
    }

    #[test]
    fn each_known_way_is_a_hit_in_code() {
        for c in COMMANDS {
            let rs = format!("    Command::new(\"{}\").args([\"-f\", \"x\"]);\n", cmd(c));
            assert_eq!(scan("crates/a/src/x.rs", &rs).len(), 1, "{c}");
            let sh = format!("{c} -f qemu-system-riscv64\n");
            assert_eq!(scan(".github/scripts/x.sh", &sh).len(), 1, "{c}");
        }
        for by_name in ["ps -C qemu -o pid=", "ps -eo pid,comm", "ps -A"] {
            assert_eq!(scan(".github/scripts/x.sh", by_name).len(), 1, "{by_name}");
        }
        for q in PROCESS_TABLE {
            assert_eq!(
                scan("tools/t/src/x.rs", &format!("run(\"{q}\")\n")).len(),
                1,
                "{q}"
            );
        }
        assert_eq!(
            scan(
                "tools/t/src/x.rs",
                "let n = fs::read_to_string(format!(\"/proc/{pid}/cmdline\"));\n"
            )
            .len(),
            1
        );
        assert_eq!(
            scan(
                "tools/t/src/x.rs",
                "let n = fs::read_to_string(format!(\"/proc/{pid}/comm\"));\n"
            )
            .len(),
            1
        );
    }

    #[test]
    fn a_comment_is_not_code_and_a_longer_word_is_not_a_hit() {
        let kill = cmd("pkill");
        assert!(
            scan(
                "crates/a/src/x.rs",
                &format!("// we used to call {kill} here\n/// {kill}\n")
            )
            .is_empty()
        );
        assert!(scan(".github/scripts/x.sh", &format!("# {kill}\n")).is_empty());
        // a Rust attribute starts with `#` and is code, not a comment
        assert_eq!(
            scan("crates/a/src/x.rs", &format!("#[doc = \"{kill}\"]\n")).len(),
            1
        );
        for fine in [
            "let skill_name = 1;",
            "let my_pgrepx = 2;",
            "fn killall_the_things() {}",
            "process_id",
            "ps -p 123 -o stat=",
            "steps -e",
        ] {
            assert!(scan("crates/a/src/x.rs", fine).is_empty(), "{fine}");
        }
    }

    #[test]
    fn only_source_under_the_roots_is_read() {
        assert!(is_read("crates/fjell-tools/src/qemu.rs"));
        assert!(is_read(".github/scripts/dependency-advisories.sh"));
        assert!(is_read("tools/x/Cargo.toml"));
        assert!(!is_read("docs/src/dev/modes.md"));
        assert!(!is_read("crates/x/README.md"));
        assert!(!is_read("rfcs/accepted/x.rs"));
        assert!(!is_read("crates/fjell-kernel/prebuilt/init.bin"));
    }

    /// The mutation, in small: a file that calls one of the ways makes the verdict RED naming the file and the line; a clean set is green.
    #[test]
    fn a_put_back_call_is_named_by_file_and_line() {
        let clean = [f("crates/a/src/x.rs", "fn main() {}\n")];
        let v = judge(&[
            clean[0].clone(),
            f(EXEMPT[0].0, &format!("{}\n", COMMANDS[0])),
        ]);
        assert!(
            v.hits.is_empty() && v.stale.is_empty(),
            "{:?} {:?}",
            v.hits,
            v.stale
        );
        let dirty = format!(
            "fn main() {{}}\nfn stop() {{ Command::new(\"{}\"); }}\n",
            COMMANDS[0]
        );
        let v = judge(&[
            f("crates/a/src/x.rs", &dirty),
            f(EXEMPT[0].0, &format!("{}\n", COMMANDS[0])),
        ]);
        assert_eq!(v.hits.len(), 1);
        assert_eq!(
            (v.hits[0].path.as_str(), v.hits[0].line),
            ("crates/a/src/x.rs", 2)
        );
    }

    #[test]
    fn a_stale_exemption_fails() {
        // the exempt file is missing from what was read
        let v = judge(&[f("crates/a/src/x.rs", "fn main() {}\n")]);
        assert_eq!(v.stale.len(), 1, "{:?}", v.stale);
        // the exempt file is there and names nothing
        let v = judge(&[f(EXEMPT[0].0, "nothing\n")]);
        assert_eq!(v.stale.len(), 1);
        assert!(v.stale[0].contains(EXEMPT[0].0));
    }
}
