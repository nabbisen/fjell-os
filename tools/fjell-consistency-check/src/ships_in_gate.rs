//! RFC-0.55-004 item A (E-163): the `ships-in` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::ships_in::problems`, in the library, where its tests are.
//!
//! Every RFC in `rfcs/proposed/` and `rfcs/accepted/` declares `**Ships in:** <milestone>`, and nothing
//! else on the line. Refusing a malformed value **here, on every commit**, is the point: the author is told
//! when they write it, not at a cut, by a tool nobody runs until then. `rfcs/done/` is not read (A-D8: RFC
//! 000 says earlier RFCs are not retro-applied).

use fjell_consistency_check::readme_counts::NON_RFC_FILES;
use fjell_consistency_check::ships_in::problems;
use std::process::ExitCode;

const NAME: &str = "ships-in";

pub fn check() -> ExitCode {
    let mut files: Vec<(String, String)> = Vec::new();
    for dir in ["rfcs/proposed", "rfcs/accepted"] {
        let Some(entries) = crate::read_dir_named(NAME, dir) else {
            return ExitCode::FAILURE;
        };
        let mut paths: Vec<_> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "md"))
            .filter(|p| {
                !p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| NON_RFC_FILES.contains(&n))
            })
            .collect();
        paths.sort();
        for p in paths {
            let path = p.to_string_lossy().to_string();
            let Some(text) = crate::read_file(NAME, &path) else {
                return ExitCode::FAILURE;
            };
            files.push((path, text));
        }
    }
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let found = problems(&refs);
    if found.is_empty() {
        println!(
            "{NAME}: PASS ({} RFCs in proposed/ and accepted/ each declare a bare milestone they ship in)",
            refs.len()
        );
        ExitCode::SUCCESS
    } else {
        eprintln!("{NAME}: FAIL");
        for p in &found {
            eprintln!("  {p}");
        }
        ExitCode::FAILURE
    }
}
