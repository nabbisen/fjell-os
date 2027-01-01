//! The tool's exit status, asked of the binary itself (RFC-0.57-012 Part 2, CHECK-010): 0 consistent, 1 violations, 2 bad arguments.
//! The documented status 2 could not occur before: a value that did not parse was replaced by a default, and an unknown argument was ignored.

use std::process::Command;

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_fjell-summary-check"))
        .args(args)
        .output()
        .expect("runs the binary");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn a_consistent_summary_is_0_an_inconsistent_one_is_1_and_a_bad_argument_is_2() {
    // seq 2 after seq 1, same epoch and boot, lifecycle 4 after 3, a bundle that is known: consistent
    let known = "ab".repeat(32);
    let ok = run(&[
        "--seq",
        "2",
        "--prev-seq",
        "1",
        "--prev-epoch",
        "1",
        "--prev-boot",
        "1",
        "--prev-lifecycle",
        "3",
        "--bundle-digest",
        &known,
        "--known-bundle",
        &known,
    ]);
    assert_eq!(ok.0, Some(0), "{ok:?}");
    assert!(ok.1.contains("summary-check: PASS"));
    // a sequence number that went backwards
    let bad = run(&[
        "--seq",
        "1",
        "--prev-seq",
        "5",
        "--prev-epoch",
        "1",
        "--prev-boot",
        "1",
        "--prev-lifecycle",
        "3",
        "--bundle-digest",
        &known,
        "--known-bundle",
        &known,
    ]);
    assert_eq!(bad.0, Some(1), "{bad:?}");
    assert!(bad.2.contains("FAIL"));
    // arguments that are not the tool's
    for args in [
        &["--sequence", "5"][..],
        &["--seq", "abc"],
        &["--seq"],
        &["--bundle-digest", "abcd"],
    ] {
        let r = run(args);
        assert_eq!(r.0, Some(2), "{args:?}: {r:?}");
        assert!(r.1.is_empty(), "it must not say PASS: {r:?}");
        assert!(r.2.starts_with("summary-check: "), "{r:?}");
    }
    assert_eq!(run(&["--help"]).0, Some(0));
}
