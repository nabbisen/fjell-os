//! RFC-0.57-002 Amendment 3 A1: the `sdk-examples` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::sdk_examples::judge`, in the library, where its tests are.

use fjell_consistency_check::sdk_examples::{FsTree, NAME, PAGES_DIR, judge, read_pages};
use std::path::Path;
use std::process::ExitCode;

pub fn check() -> ExitCode {
    let root = Path::new(".");
    let pages = match read_pages(root) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{NAME}: FAIL — {e}");
            return ExitCode::FAILURE;
        }
    };
    let v = judge(&pages, &FsTree(root));
    if v.failures.is_empty() {
        println!(
            "{NAME}: PASS ({} pages under {PAGES_DIR}, {} Rust or TOML blocks, each one `{{{{#include}}}}` of a file that exists and that a gate \
             compiles or lints. NOT covered: that the file says what the page around it says, and any example written in a fence of another \
             language; the compile or lint itself is `cargo xtask sdk-examples`, the host test build and `fjell-tools`' manifest test)",
            pages.len(),
            v.blocks
        );
        ExitCode::SUCCESS
    } else {
        eprintln!("{NAME}: FAIL");
        for f in &v.failures {
            eprintln!("  {f}");
        }
        ExitCode::FAILURE
    }
}
