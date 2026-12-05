//! RFC-0.55-002 C-R4: `callsite-audit` in a passing run prints **no WARN**. A gate that prints an expected warning teaches a reader to
//! ignore the real one, which is the condition that prompted retiring BCB-CALLSITE-001.

use std::process::Command;

#[test]
fn a_passing_audit_of_this_tree_prints_no_warning() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let o = Command::new(env!("CARGO_BIN_EXE_fjell-tools"))
        .current_dir(root)
        .arg("callsite-audit")
        .output()
        .expect("fjell-tools");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(o.status.success(), "{said}");
    assert!(said.contains("callsite-audit: PASS"), "{said}");
    assert!(!said.to_lowercase().contains("warn"), "{said}");
}
