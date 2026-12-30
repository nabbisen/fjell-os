//! The address the kernel loads a service at, and the top of its stack, are the ones every service's linker script says (E-197).
//!
//! `fjell_abi::service::SERVICE_BASE_VA` and `SERVICE_STACK_TOP` were constants in the kernel's `task/image.rs` with a comment that they "must match" the
//! linker scripts. Nothing held them to it: a script at another address would link every absolute address in the image to a place the kernel does not
//! map it, and the service would fault on its first jump. The scripts are found in the tree (`crates/services/*/link.ld`, `crates/drivers/*/link.ld`) and
//! read, so a service added tomorrow is held to the same constants without anyone remembering to list it.

use std::fs;
use std::path::{Path, PathBuf};

use fjell_abi::service::{SERVICE_BASE_VA, SERVICE_STACK_TOP};

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/fjell-abi has a parent")
        .to_path_buf()
}

/// Every `link.ld` of a service or a driver, and the directory it is in.
fn service_scripts() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for group in ["services", "drivers"] {
        let dir = crates_dir().join(group);
        for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.expect("a directory entry").path();
            let script = path.join("link.ld");
            if script.is_file() {
                let text = fs::read_to_string(&script).expect("a linker script is text");
                found.push((
                    format!("{group}/{}", path.file_name().unwrap().to_string_lossy()),
                    text,
                ));
            }
        }
    }
    found.sort();
    found
}

/// `0x00040000` or `0x40000`: the number a line of a script sets.
fn hex(text: &str) -> usize {
    let t = text.trim().trim_end_matches(';').trim();
    usize::from_str_radix(t.trim_start_matches("0x"), 16)
        .unwrap_or_else(|_| panic!("not a hex number: {text:?}"))
}

/// The value of `BASE_ADDRESS = <n>;`.
fn base_address(script: &str) -> Option<usize> {
    script
        .lines()
        .filter_map(|l| l.trim().strip_prefix("BASE_ADDRESS"))
        .filter_map(|rest| rest.trim().strip_prefix('='))
        .map(hex)
        .next()
}

/// The stack top the script computes: `. = <bottom>;` (a literal, not `BASE_ADDRESS`) followed by `. += <n>K;`.
fn stack_top(script: &str) -> Option<usize> {
    let mut bottom = None;
    let mut top = None;
    for line in script.lines().map(str::trim) {
        if let Some(v) = line.strip_prefix(". = 0x") {
            bottom = Some(hex(v));
        } else if let (Some(b), Some(rest)) = (bottom, line.strip_prefix(". += ")) {
            let k = rest.trim_end_matches(';').trim().trim_end_matches('K');
            top = Some(b + k.parse::<usize>().expect("a size in K") * 1024);
        }
    }
    top
}

#[test]
fn every_service_is_linked_where_the_kernel_loads_it() {
    let scripts = service_scripts();
    // A walk that found nothing would pass for the wrong reason. Thirty-three images are built from these directories.
    assert!(
        scripts.len() >= 33,
        "found {} linker scripts, expected at least 33",
        scripts.len()
    );
    for (name, script) in &scripts {
        assert_eq!(
            base_address(script),
            Some(SERVICE_BASE_VA),
            "{name}: BASE_ADDRESS"
        );
    }
}

#[test]
fn every_service_has_its_stack_where_the_kernel_maps_it() {
    for (name, script) in service_scripts() {
        assert_eq!(
            stack_top(&script),
            Some(SERVICE_STACK_TOP),
            "{name}: __stack_top"
        );
    }
}

#[test]
fn the_reading_of_a_script_finds_what_it_is_about() {
    // The two functions above are themselves read by a test: they find nothing in a script that says something else, and the right number in one that says it.
    let ok = "BASE_ADDRESS = 0x00040000;\n. = BASE_ADDRESS;\n. = 0x00080000;\n__stack_bottom = .;\n. += 64K;\n";
    assert_eq!(base_address(ok), Some(0x40000));
    assert_eq!(stack_top(ok), Some(0x90000));
    let moved = ok
        .replace("0x00040000", "0x00050000")
        .replace("0x00080000", "0x00070000");
    assert_eq!(base_address(&moved), Some(0x50000));
    assert_eq!(stack_top(&moved), Some(0x80000));
    assert_eq!(base_address("nothing here"), None);
    assert_eq!(stack_top("nothing here"), None);
}
