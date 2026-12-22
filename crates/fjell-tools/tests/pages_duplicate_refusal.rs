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

/// **B3 (round 3) and B4 (round 4): the guard walks every link of the chain the decision reads, `.workflow_run.id`, and what an unreadable artifact
/// does depends on whether a duplicate is already in hand.**
///
/// One artifact's `workflow_run` is varied through its states, in two listings:
///
/// * **beside a real duplicate** (`two-unexpired.json`, the third artifact varied): two artifacts that positively satisfy every field ARE two artifacts,
///   so the step **refuses** whatever a third entry is missing; where the third is unreadable it adds the note that part of the listing could not be read;
/// * **beside one artifact of this run** (`one-artifact.json`, the second varied): an unreadable entry might have been the second match, so the absence
///   cannot be shown and the step **cannot answer** -- B3's hole stays shut. `null` and an `id` are readable and are answered `ok:`.
///
/// | `workflow_run` of the varied artifact | beside a duplicate | beside one |
/// |---|---|---|
/// | absent | 1, refuses, with the note | 0, cannot answer (no key) |
/// | `null` | 1, no note | 0, `ok:` |
/// | an object **without `id`** | 1, with the note | 0, cannot answer (no id) |
/// | a string | 1, with the note | 0, cannot answer (neither null nor object) |
/// | an object with an `id` (another run's) | 1, no note | 0, `ok:` |
///
/// Built with `jq` from the checked-in fixtures, so the next field the script reads can be added to this table.
#[test]
fn the_guard_walks_every_link_and_an_unreadable_neighbour_never_unrefuses_a_duplicate() {
    let dir = std::env::temp_dir().join(format!("fjell-pages-chain-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let variant = |tag: &str, base: &str, filter: &str| -> String {
        let o = Command::new("jq")
            .arg(filter)
            .arg(fixture(base))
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
    const NOTE: &str = "part of the listing could not be read";
    // (state, jq edit of `.artifacts[N].workflow_run`, says-when-unreadable)
    let states = [
        (
            "absent",
            "del(.artifacts[N].workflow_run)",
            Some("an artifact has no workflow_run key"),
        ),
        ("null", ".artifacts[N].workflow_run = null", None),
        (
            "no-id",
            ".artifacts[N].workflow_run = {\"head_branch\": \"main\"}",
            Some("a workflow_run object with no id"),
        ),
        (
            "string",
            ".artifacts[N].workflow_run = \"x\"",
            Some("neither null nor an object"),
        ),
        (
            "with-id",
            ".artifacts[N].workflow_run.id = 47700000001",
            None,
        ),
    ];
    for (state, edit, unreadable) in states {
        // beside a real duplicate: always refuses; the note appears exactly when the varied artifact is unreadable
        let f = variant(
            &format!("dup-{state}"),
            "two-unexpired.json",
            &edit.replace('N', "2"),
        );
        let o = run(&format!("chain-dup-{state}"), "file", Some(&f), Some(RUN));
        assert_eq!(o.code, 1, "beside a duplicate / {state}: {}", o.text);
        assert!(
            o.text.contains("16027393536")
                && o.text.contains("16025318186")
                && !o.text.contains("could NOT answer"),
            "{state}: {}",
            o.text
        );
        match unreadable {
            Some(_) => assert!(o.text.contains(NOTE), "{state}: no note:\n{}", o.text),
            None => assert!(
                !o.text.contains(NOTE),
                "{state}: a spurious note:\n{}",
                o.text
            ),
        }
        // beside one artifact: an unreadable entry might have been the second match, so the absence cannot be shown
        let f = variant(
            &format!("one-{state}"),
            "one-artifact.json",
            &edit.replace('N', "1"),
        );
        let o = run(&format!("chain-one-{state}"), "file", Some(&f), Some(RUN));
        assert_eq!(o.code, 0, "beside one / {state}: {}", o.text);
        match unreadable {
            Some(m) => {
                assert!(
                    o.text.contains("could NOT answer") && o.text.contains(m),
                    "{state}: lacks {m:?}:\n{}",
                    o.text
                );
                assert!(
                    !o.text.contains("Not a duplicate"),
                    "{state}: it reassured:\n{}",
                    o.text
                );
            }
            None => assert!(
                o.text.contains("ok: 1 unexpired") && !o.text.contains("could NOT answer"),
                "{state}: {}",
                o.text
            ),
        }
    }
    // the named fixtures for the same two cases, the point of round 4
    let o = run(
        "dup-unreadable-third",
        "file",
        Some("duplicate-with-unreadable-third.json"),
        Some(RUN),
    );
    assert_eq!(o.code, 1, "{}", o.text);
    assert!(
        o.text.contains(NOTE)
            && o.text
                .contains("so there may be more than these; it does not change what is seen above"),
        "{}",
        o.text
    );
    let o = run(
        "nodup-unreadable-third",
        "file",
        Some("no-duplicate-with-unreadable-third.json"),
        Some(RUN),
    );
    assert_eq!(o.code, 0, "{}", o.text);
    assert!(
        o.text.contains("could NOT answer") && !o.text.contains("Not a duplicate"),
        "{}",
        o.text
    );
    // and the round-3 fixture, the two of THIS run unreadable: nothing positive is in hand, so it cannot answer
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

/// **B5 (round 5): the count is read from the data, not from the script's own display.** ONE artifact of this run whose `created_at` holds a newline and
/// a plausible second display line: the old count (`wc -l` over the formatted lines) said two and refused; the count from the data says one.
#[test]
fn one_artifact_is_one_however_its_fields_render() {
    let o = run(
        "newline",
        "file",
        Some("one-artifact-newline-in-created-at.json"),
        Some(RUN),
    );
    assert_eq!(o.code, 0, "{}", o.text);
    assert!(
        o.text.contains("ok: 1 unexpired") && !o.text.contains("::error::"),
        "{}",
        o.text
    );
}

/// **B6 (round 6): the ids a refusal tells the cutter to delete come from the data, not from the display.** One of the two real duplicates has a newline
/// in `created_at` shaped like a third listing line. The verdict is still a refusal, and the ids named -- the argument list of a `DELETE` -- are exactly the
/// two in the listing: the phantom `16025318999` is not among them.
#[test]
fn the_ids_a_refusal_names_are_the_ids_in_the_listing() {
    let o = run(
        "idsnl",
        "file",
        Some("duplicate-newline-in-created-at.json"),
        Some(RUN),
    );
    assert_eq!(o.code, 1, "{}", o.text);
    assert!(
        o.text
            .contains("has 2 unexpired artifacts named github-pages (ids 16027393536,16025318186)"),
        "the ids are not exactly the two in the listing:\n{}",
        o.text
    );
    let named = o.text.lines().find(|l| l.starts_with("::error::")).unwrap();
    assert!(
        !named.contains("16025318999"),
        "a phantom id in the instruction: {named}"
    );
}
