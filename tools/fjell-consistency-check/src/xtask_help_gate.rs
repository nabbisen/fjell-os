//! The `xtask-help` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::xtask_help`, in the library, where its tests are.

use fjell_consistency_check::xtask_help::judge;
use std::process::ExitCode;

const NAME: &str = "xtask-help";
const MAIN_RS: &str = "crates/fjell-tools/src/main.rs";

pub fn check() -> ExitCode {
    let Some(src) = crate::read_file(NAME, MAIN_RS) else {
        return ExitCode::FAILURE;
    };
    match judge(&src) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for p in &problems {
                eprintln!("{NAME}: FAIL — {p}");
            }
            eprintln!("{NAME}: FAIL");
            ExitCode::FAILURE
        }
    }
}
