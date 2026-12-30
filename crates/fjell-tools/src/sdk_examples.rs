//! `cargo xtask sdk-examples` -- build, for RISC-V, the services that the SDK's pages include (RFC-0.57-002 Amendment 3 A1).
//!
//! The guide to writing a service shows a service, and the page does not hold a copy of it: it includes `crates/services/fjell-example-service`.
//! A service is not host code (it is `no_main`, and its entry is RISC-V assembly), so the host test build cannot compile it; this is the build
//! that does, for the target the service is written for, **linked** (`cargo build`, not `check`, so a link script or a runtime that does not
//! fit stops it too).
//!
//! **The list is the pages'**: the crates under `crates/services/` that a page of `docs/src/sdk/` includes a file of
//! (`fjell_consistency_check::sdk_examples::service_crates`), so a service a page shows cannot be left out of the build and there is no second
//! list to fall out of step. The `sdk-examples` subcheck holds the other half: a page may include nothing but a file a gate compiles.
//!
//! **Not embedded.** The example is built and nothing more: no flat image is written to `prebuilt/`, the kernel does not `include_bytes!` it, and
//! the reproducibility baseline does not list it.

use std::path::Path;
use std::process::{Command, ExitCode};

/// The target a service is written for.
pub const TARGET: &str = "riscv64gc-unknown-none-elf";

/// The crates to build: those the pages include. An empty list is an error -- a check over nothing is not a pass.
pub fn example_crates(root: &Path) -> Result<Vec<String>, String> {
    let pages = fjell_consistency_check::sdk_examples::read_pages(root)?;
    let crates = fjell_consistency_check::sdk_examples::service_crates(&pages);
    if crates.is_empty() {
        return Err(format!(
            "no page under {} includes a service, so there is nothing to build: the guide shows a service, and it is a file",
            fjell_consistency_check::sdk_examples::PAGES_DIR
        ));
    }
    Ok(crates)
}

/// The one `cargo build` for `crates`. `-Z build-std` needs `RUSTC_BOOTSTRAP=1` on a stable toolchain, which the caller sets, as `build_services` does.
pub fn build_argv(crates: &[String]) -> Vec<String> {
    let mut argv: Vec<String> = [
        "cargo",
        "build",
        "--release",
        "--target",
        TARGET,
        "-Z",
        "build-std=core,compiler_builtins",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for c in crates {
        argv.push("-p".into());
        argv.push(c.clone());
    }
    argv
}

pub fn cmd_sdk_examples() -> ExitCode {
    let crates = match example_crates(Path::new(".")) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[xtask] sdk-examples: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "[xtask] sdk-examples: building {} for {TARGET} (the services the SDK's pages include)",
        crates.join(", ")
    );
    let argv = build_argv(&crates);
    match Command::new(&argv[0])
        .args(&argv[1..])
        .env("RUSTC_BOOTSTRAP", "1")
        .status()
    {
        Ok(s) if s.success() => {
            println!("[xtask] sdk-examples: built, not embedded");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!(
                "[xtask] sdk-examples: FAILED -- a service the SDK's guide shows does not build for {TARGET}"
            );
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn the_argv_builds_each_named_crate_for_riscv_with_build_std() {
        let argv = build_argv(&["a".into(), "b".into()]);
        assert_eq!(&argv[..2], ["cargo", "build"]);
        assert!(argv.windows(2).any(|w| w == ["--target", TARGET]));
        assert!(
            argv.windows(2)
                .any(|w| w == ["-Z", "build-std=core,compiler_builtins"])
        );
        assert!(argv.windows(2).any(|w| w == ["-p", "a"]));
        assert!(argv.windows(2).any(|w| w == ["-p", "b"]));
    }

    /// The list is the pages', and on this tree it is the guide's service: derived, and each name is a crate whose package name is its directory's
    /// (the build says `-p <name>`, the pages say `crates/services/<name>/`).
    #[test]
    fn the_guides_service_is_in_the_list_and_is_a_crate_of_that_name() {
        let crates = example_crates(&root()).expect("the pages include a service");
        assert!(
            crates.contains(&"fjell-example-service".to_string()),
            "{crates:?}"
        );
        for c in crates {
            let manifest =
                std::fs::read_to_string(root().join("crates/services").join(&c).join("Cargo.toml"))
                    .unwrap_or_else(|e| panic!("{c} has no manifest: {e}"));
            assert!(
                manifest.contains(&format!("name = \"{c}\"")),
                "{c}: the package's name is not its directory's"
            );
        }
    }

    /// RFC-0.57-002 Amendment 3 A2 (criterion 14): the guide's service depends on `fjell-sdk` and on no other Fjell crate.
    #[test]
    fn the_guides_service_depends_on_fjell_sdk_alone() {
        for c in example_crates(&root()).expect("a service") {
            let manifest =
                std::fs::read_to_string(root().join("crates/services").join(&c).join("Cargo.toml"))
                    .expect("manifest");
            let deps: Vec<&str> = manifest
                .lines()
                .skip_while(|l| l.trim() != "[dependencies]")
                .skip(1)
                .take_while(|l| !l.trim_start().starts_with('['))
                .filter(|l| l.contains("fjell-"))
                .collect();
            assert_eq!(deps.len(), 1, "{c}: {deps:?}");
            assert!(
                deps[0].trim_start().starts_with("fjell-sdk"),
                "{c}: {deps:?}"
            );
        }
    }
}
