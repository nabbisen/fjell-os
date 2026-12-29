//! RFC-0.57-009 D5/A5: the `process-by-name` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::process_by_name::judge`, in the library, where its tests are.

use fjell_consistency_check::process_by_name::{ROOTS, is_read, judge};
use fjell_repo_scope::Scope;
use std::path::Path;
use std::process::ExitCode;

const NAME: &str = "process-by-name";

pub fn check() -> ExitCode {
    let root = Path::new(".");
    let tracked = match fjell_repo_scope::files(root, Scope::Tracked) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("{NAME}: FAIL — cannot list the tracked files: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut files: Vec<(String, String)> = Vec::new();
    for f in &tracked {
        let rel = f
            .strip_prefix(root)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        if !is_read(&rel) {
            continue;
        }
        // A file that is not UTF-8 is a binary, and holds no source to read.
        if let Ok(text) = std::fs::read_to_string(f) {
            files.push((rel, text));
        }
    }
    let rs = files.iter().filter(|(p, _)| p.ends_with(".rs")).count();
    if rs == 0 {
        eprintln!(
            "{NAME}: FAIL — no tracked Rust source was read under {}: a check over nothing is not a pass",
            ROOTS.join(", ")
        );
        return ExitCode::FAILURE;
    }
    let v = judge(&files);
    if v.hits.is_empty() && v.stale.is_empty() {
        println!(
            "{NAME}: PASS ({} tracked source files read under {} ({rs} Rust), none finds or stops a process by name. NOT covered: any way \
             this check does not know -- a library, a walk of /proc by another route, a command built at run time; the rule itself is carried \
             by review)",
            v.scanned,
            ROOTS.join(", ")
        );
        ExitCode::SUCCESS
    } else {
        eprintln!("{NAME}: FAIL");
        for h in &v.hits {
            eprintln!(
                "  {}:{}: {}. A tool stops what it started, by the handle it got when it started it, and nothing else (RFC-0.57-009 D5): \
                 the owner's virtual machines run here too",
                h.path, h.line, h.what
            );
        }
        for s in &v.stale {
            eprintln!("  {s}");
        }
        ExitCode::FAILURE
    }
}
