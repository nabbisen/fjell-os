//! RFC-0.56-003 Item B, D6 (E-172): `.github/scripts/pages-duplicate-refusal.sh`, run as `ci-pages` runs it, against checked-in fixtures of the
//! artifact listing and a stand-in `gh`. What is asserted is what the workflow reads -- the exit status -- and what the cutter reads -- the message.
//!
//! **The decision is shown here; the deployment is not.** Only a real run can show the real API returning this listing for a real duplicate,
//! and that is the cut rehearsal's (handoff section 5). These need `bash`, `jq` and a POSIX shell. **A missing one fails the test**: a skipped test
//! would read as a pass, and the script itself, finding no `jq`, would exit 0 on every fixture.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const RUN: &str = "47737872383";

/// A `gh` that answers the one request the script makes from `FAKE_GH_MODE`: `file` prints `$FAKE_GH_FILE`, `file-with-notice` also prints a notice on stderr, `fail` exits 1 with an error, `garbage`
/// prints something that is not JSON. Every call is logged, one line of arguments each, so the **shape of the call** and its **count** are asserted.
const FAKE_GH: &str = r#"#!/bin/sh
echo "$*" >> "$FAKE_GH_LOG"
case "$FAKE_GH_MODE" in
  file) cat "$FAKE_GH_FILE" ;;
  file-with-notice) echo "A new release of gh is available: 2.99 -> 3.0" >&2; cat "$FAKE_GH_FILE" ;;
  fail) echo "error connecting to api.github.com" >&2; exit 1 ;;
  garbage) echo "<html>502 Bad Gateway</html>" ;;
  *) exit 2 ;;
esac
"#;

struct Out {
    code: i32,
    text: String,
    gh_calls: Vec<String>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> PathBuf {
    root()
        .join(".github/scripts/fixtures/pages-duplicate-refusal")
        .join(name)
}

fn run(tag: &str, mode: &str, file: Option<&str>, env_run: Option<&str>) -> Out {
    let dir =
        std::env::temp_dir().join(format!("fjell-pages-refusal-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    let gh = dir.join("bin/gh");
    std::fs::write(&gh, FAKE_GH).unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    let log = dir.join("gh.log");
    std::fs::write(&log, "").unwrap();
    // Our `gh` first; the real PATH after it so `jq`, `timeout`, `sed`, `paste` are found. A missing `jq` is a failure of THIS test.
    assert!(
        Command::new("jq").arg("--version").output().is_ok(),
        "jq is required to run these tests"
    );
    let path = format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap()
    );
    let mut c = Command::new("bash");
    c.arg(root().join(".github/scripts/pages-duplicate-refusal.sh"))
        .env("PATH", path)
        .env("GITHUB_REPOSITORY", "owner/repo")
        .env("GH_TOKEN", "unused")
        .env("FAKE_GH_MODE", mode)
        .env("FAKE_GH_LOG", &log)
        .env_remove("GITHUB_RUN_ID");
    if let Some(r) = env_run {
        c.env("GITHUB_RUN_ID", r);
    }
    if let Some(f) = file {
        // a bare name is a checked-in fixture; an absolute path is a variant the test built
        c.env(
            "FAKE_GH_FILE",
            if f.starts_with('/') {
                PathBuf::from(f)
            } else {
                fixture(f)
            },
        );
    }
    let o = c.output().expect("bash runs");
    let calls = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let _ = std::fs::remove_dir_all(&dir);
    Out {
        code: o.status.code().unwrap_or(-1),
        text: format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
        gh_calls: calls,
    }
}

/// The refusal, on the real condition: two unexpired artifacts carrying this run's id. The message is the deliverable: it names the ids, the
/// run, and the remedy that works -- and says what does not.
#[test]
fn two_unexpired_artifacts_of_this_run_are_refused_with_the_ids_and_the_remedy() {
    let o = run("two", "file", Some("two-unexpired.json"), Some(RUN));
    assert_eq!(o.code, 1, "{}", o.text);
    for must in [
        "16027393536",
        "16025318186",
        RUN,
        "2 unexpired artifacts named github-pages",
        "Delete them, then re-run THIS job",
        "dispatching the workflow again deploys nothing",
        "DELETE repos/owner/repo/actions/artifacts/<id>",
        "E-172",
    ] {
        assert!(o.text.contains(must), "message lacks {must:?}:\n{}", o.text);
    }
    // the artifact of ANOTHER run, listed in the same reply, is not named as this run's
    assert!(!o.text.contains("16001000001"), "{}", o.text);
}

/// The three controls D6 asks for, and the two this implementation adds, each from its checked-in fixture. Every one exits 0, so the red above
/// is the condition's and not the step failing always (acceptance 7's concern, shown locally).
#[test]
fn everything_that_is_not_the_observed_condition_passes() {
    // one artifact
    let o = run("one", "file", Some("one-artifact.json"), Some(RUN));
    assert_eq!(o.code, 0, "{}", o.text);
    assert!(
        o.text.contains("ok: 1 unexpired github-pages artifact(s)")
            && o.text.contains("listing complete (2 of 2)"),
        "{}",
        o.text
    );
    // two, the earlier one expired: an expired artifact is not the condition
    let o = run("expired", "file", Some("earlier-expired.json"), Some(RUN));
    assert_eq!(o.code, 0, "{}", o.text);
    assert!(o.text.contains("ok: 1 unexpired"), "{}", o.text);
    // two unexpired of this run, but only one is named `github-pages`: the name is part of the condition (the query filters by it, and so does the decision)
    let o = run(
        "name",
        "file",
        Some("two-differently-named.json"),
        Some(RUN),
    );
    assert_eq!(o.code, 0, "{}", o.text);
    assert!(o.text.contains("ok: 1 unexpired"), "{}", o.text);
    // two unexpired, but one belongs to another run: matching on THIS run's id is what makes it a duplicate
    let o = run("other", "file", Some("two-of-other-runs.json"), Some(RUN));
    assert_eq!(o.code, 0, "{}", o.text);
    assert!(o.text.contains("ok: 1 unexpired"), "{}", o.text);
}

/// A listing that cannot be shown complete, a reply that cannot be read, an API that cannot be reached and a missing run id: each **fails open
/// and says so**, never silently and never as a refusal.
#[test]
fn what_cannot_be_answered_fails_open_loudly() {
    let cases = [
        (
            "incomplete",
            "file",
            Some("incomplete-no-duplicate.json"),
            Some(RUN),
            "the listing is NOT complete (total_count=120, listed=2)",
        ),
        (
            "notlisting",
            "file",
            Some("not-the-listing.json"),
            Some(RUN),
            "could NOT answer (the reply is not shaped as this decision needs: no numeric total_count",
        ),
        (
            "garbage",
            "garbage",
            None,
            Some(RUN),
            "could NOT answer (the reply is not shaped as this decision needs: no numeric total_count",
        ),
        (
            "unreachable",
            "fail",
            None,
            Some(RUN),
            "could NOT answer (gh api exited 1: error connecting to api.github.com",
        ),
        (
            "norun",
            "file",
            Some("one-artifact.json"),
            None,
            "could NOT answer (GITHUB_RUN_ID or GITHUB_REPOSITORY is not set",
        ),
    ];
    for (tag, mode, file, env_run, says) in cases {
        let o = run(tag, mode, file, env_run);
        assert_eq!(o.code, 0, "{tag}: {}", o.text);
        assert!(
            o.text.contains("::warning::"),
            "{tag}: not loud:\n{}",
            o.text
        );
        assert!(o.text.contains(says), "{tag}: lacks {says:?}:\n{}", o.text);
        assert!(!o.text.contains("::error::"), "{tag}: {}", o.text);
    }
}

/// **B1 (round 2): the reply's shape is asserted, or the step cannot answer -- and says so.** Three replies that used to exit 0 with
/// `ok: ... Not a duplicate.` (one of them asserting the listing complete while comparing against a string), each naming what is missing; and the
/// negative control without which the guard could be written too strictly unnoticed: `workflow_run: null`, which GitHub returns for an artifact
/// whose run was deleted, must still be answered.
#[test]
fn a_reply_missing_a_field_the_decision_reads_says_so_instead_of_reassuring() {
    let cases = [
        (
            "expired",
            "shape-expired-absent.json",
            "an artifact has no boolean expired",
        ),
        (
            "name",
            "shape-name-absent.json",
            "an artifact has no string name",
        ),
        (
            "wrun",
            "shape-workflow-run-absent.json",
            "an artifact has no workflow_run key",
        ),
        (
            "total",
            "shape-total-count-not-a-number.json",
            "no numeric total_count",
        ),
    ];
    for (tag, file, says) in cases {
        let o = run(&format!("shape-{tag}"), "file", Some(file), Some(RUN));
        assert_eq!(o.code, 0, "{tag}: {}", o.text);
        assert!(
            o.text.contains("::warning::") && o.text.contains("could NOT answer"),
            "{tag}: not loud:\n{}",
            o.text
        );
        assert!(o.text.contains(says), "{tag}: lacks {says:?}:\n{}", o.text);
        assert!(
            !o.text.contains("Not a duplicate") && !o.text.contains("ok:"),
            "{tag}: it reassured:\n{}",
            o.text
        );
    }
    // the control: an honest reply with `workflow_run: null` passes the guard and is decided (one of this run's: not a duplicate)
    let o = run(
        "wrun-null",
        "file",
        Some("workflow-run-null.json"),
        Some(RUN),
    );
    assert_eq!(o.code, 0, "{}", o.text);
    assert!(
        o.text.contains("ok: 1 unexpired") && !o.text.contains("could NOT answer"),
        "{}",
        o.text
    );
}

/// The residue of a page bound, stated and decided: a duplicate **seen** in an incomplete listing is still a duplicate, and refuses -- a positive
/// observation does not need the rest of the list. Only the *absence* of one is unprovable there.
#[test]
fn a_duplicate_seen_in_an_incomplete_listing_still_refuses_and_says_it_may_be_more() {
    let o = run(
        "incdup",
        "file",
        Some("incomplete-with-duplicate.json"),
        Some(RUN),
    );
    assert_eq!(o.code, 1, "{}", o.text);
    assert!(
        o.text.contains("total_count=120, listed=3")
            && o.text.contains("there may be more than these"),
        "{}",
        o.text
    );
}

/// The call is one repository-wide listing, read-only, 100 to a page -- not the run-scoped endpoint (which cannot see the second artifact) and
/// not the probe's `per_page=5` -- and **nothing is ever deleted** (D7): across every case the script makes at most one `gh` call, and never a
/// `DELETE`.
#[test]
fn the_call_is_one_repository_wide_read_and_never_a_write() {
    for (tag, mode, file) in [
        ("a", "file", Some("two-unexpired.json")),
        ("b", "file", Some("one-artifact.json")),
        ("c", "fail", None),
    ] {
        let o = run(&format!("call-{tag}"), mode, file, Some(RUN));
        assert_eq!(o.gh_calls.len(), 1, "{tag}: {:?}", o.gh_calls);
        let call = &o.gh_calls[0];
        assert_eq!(
            call, "api repos/owner/repo/actions/artifacts?name=github-pages&per_page=100",
            "{tag}"
        );
        assert!(
            !call.contains("DELETE") && !call.contains("-X") && !call.contains("--method"),
            "{tag}: {call}"
        );
        assert!(
            !call.contains("/runs/"),
            "{tag}: the run-scoped endpoint cannot see the second artifact: {call}"
        );
    }
}

/// A notice on `gh`'s stderr beside a valid listing must not hide a duplicate: stderr is kept apart from the reply. (An earlier form merged them
/// and a stderr hint turned a valid listing into "cannot be read" -- a fail-open on exactly the case the step exists for.)
#[test]
fn a_stderr_notice_from_gh_does_not_hide_a_duplicate() {
    let o = run(
        "notice",
        "file-with-notice",
        Some("two-unexpired.json"),
        Some(RUN),
    );
    assert_eq!(o.code, 1, "{}", o.text);
    assert!(o.text.contains("16027393536"), "{}", o.text);
}

/// **B3 (round 3): the guard walks every link of the chain the decision reads, `.workflow_run.id`** -- not only the first. The same reply with
/// ONE artifact's `workflow_run` varied through its four states, the artifact being a third one beside the real duplicate so that what the
/// state does to the *decision* is visible:
///
/// | `workflow_run` of the third artifact | answer |
/// |---|---|
/// | absent | cannot answer (no key) |
/// | `null` | **answered**: the duplicate is refused, the null does not block it |
/// | an object **without `id`** | cannot answer (no id) -- round 2's hole: the object passed `has(..)`, selected nothing, and printed `Not a duplicate` |
/// | an object with an `id` (another run's) | answered: the duplicate is refused |
///
/// Built with `jq` from the checked-in fixture, so the next field the script reads can be added to this table and get the same treatment.
#[test]
fn the_guard_walks_every_link_of_the_chain_the_decision_reads() {
    let dir = std::env::temp_dir().join(format!("fjell-pages-chain-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let variant = |tag: &str, filter: &str| -> String {
        let o = Command::new("jq")
            .arg(filter)
            .arg(fixture("two-unexpired.json"))
            .output()
            .expect("jq runs");
        assert!(
            o.status.success(),
            "{tag}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let p = dir.join(format!("{tag}.json"));
        std::fs::write(&p, o.stdout).unwrap();
        p.to_string_lossy().to_string()
    };
    // artifacts[2] is the other run's; the real duplicate is [0] and [1]
    let cases = [
        (
            "absent",
            "del(.artifacts[2].workflow_run)",
            0,
            Some("an artifact has no workflow_run key"),
        ),
        ("null", ".artifacts[2].workflow_run = null", 1, None),
        (
            "no-id",
            ".artifacts[2].workflow_run = {\"head_branch\": \"main\"}",
            0,
            Some("a workflow_run object with no id"),
        ),
        (
            "string",
            ".artifacts[2].workflow_run = \"x\"",
            0,
            Some("neither null nor an object"),
        ),
        (
            "with-id",
            ".artifacts[2].workflow_run.id = 47700000001",
            1,
            None,
        ),
    ];
    for (tag, filter, want, says) in cases {
        let f = variant(tag, filter);
        let o = run(&format!("chain-{tag}"), "file", Some(&f), Some(RUN));
        assert_eq!(o.code, want, "{tag}: {}", o.text);
        match says {
            Some(m) => {
                assert!(
                    o.text.contains("could NOT answer") && o.text.contains(m),
                    "{tag}: lacks {m:?}:\n{}",
                    o.text
                );
                assert!(
                    !o.text.contains("Not a duplicate"),
                    "{tag}: it reassured:\n{}",
                    o.text
                );
            }
            None => assert!(
                o.text.contains("16027393536") && !o.text.contains("could NOT answer"),
                "{tag}: {}",
                o.text
            ),
        }
    }
    // the named fixture for the same hole, on the artifacts that matter: the two of this run carry an object with no id
    let o = run(
        "chain-fixture",
        "file",
        Some("shape-workflow-run-no-id.json"),
        Some(RUN),
    );
    assert_eq!(o.code, 0, "{}", o.text);
    assert!(
        o.text.contains("a workflow_run object with no id") && !o.text.contains("Not a duplicate"),
        "{}",
        o.text
    );
    let _ = std::fs::remove_dir_all(&dir);
}
