//! E-135: the `qemu-records` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::qemu_records::evaluate`, in the library, where its tests are.

use fjell_consistency_check::qemu_records::{
    Inputs, ProfileInfo, evaluate, is_profile_toml, parse_profile, parse_smoke_profiles,
    recorded_dir,
};
use fjell_repo_scope::Scope;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

const NAME: &str = "qemu-records";

pub fn check() -> ExitCode {
    let root = Path::new(".");
    let tracked = match fjell_repo_scope::files(root, Scope::Tracked) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("{NAME}: FAIL — cannot list the tracked files: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut profiles: Vec<ProfileInfo> = Vec::new();
    let mut recorded: BTreeSet<String> = BTreeSet::new();
    for f in &tracked {
        let rel = f
            .strip_prefix(root)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        if let Some(d) = recorded_dir(&rel) {
            recorded.insert(d.to_string());
        } else if is_profile_toml(&rel) {
            let Some(text) = crate::read_file(NAME, &rel) else {
                return ExitCode::FAILURE;
            };
            match parse_profile(&text) {
                Ok(p) => profiles.push(p),
                Err(e) => {
                    eprintln!("{NAME}: FAIL — {rel}: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
    }
    if profiles.is_empty() {
        eprintln!(
            "{NAME}: FAIL — no tests/qemu/profiles/*.toml among the tracked files: a check over nothing is not a pass"
        );
        return ExitCode::FAILURE;
    }
    let Some(test_all) = crate::read_file(NAME, "crates/fjell-tools/src/test_all.rs") else {
        return ExitCode::FAILURE;
    };
    let smoke = match parse_smoke_profiles(&test_all) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{NAME}: FAIL — {e}");
            return ExitCode::FAILURE;
        }
    };
    match evaluate(&Inputs {
        profiles: &profiles,
        smoke: &smoke,
        recorded: &recorded,
    }) {
        Ok(r) => {
            println!(
                "{NAME}: PASS ({} profile TOMLs, {} smoke milestones run by `test-all`, {} tracked records: every release-gated profile has its \
                 record ({} gated profile(s) + {} smoke); {} not-gated profile(s) with a record ({}) and {} without ({}). NOT covered: whether a record's content is current, which `test-all` rewrites in place and `git diff` shows)",
                r.profiles,
                smoke.len(),
                r.recorded_total,
                r.gated_recorded,
                r.smoke_recorded,
                r.not_gated_recorded.len(),
                r.not_gated_recorded.join(", "),
                r.not_gated_unrecorded.len(),
                r.not_gated_unrecorded.join(", "),
            );
            ExitCode::SUCCESS
        }
        Err(problems) => {
            eprintln!("{NAME}: FAIL");
            for p in &problems {
                eprintln!("  {p}");
            }
            ExitCode::FAILURE
        }
    }
}
