//! RFC-0.55-002 item A (E-152): the two triggers of `release.yml`, run as the workflow runs them, against a scratch repository and a stand-in
//! `gh`. What is asserted is what the workflow reads: the exit status and the `ready` output.
//!
//! These need `git` and a POSIX shell. **A missing one fails the test**: a skipped test would read as a pass.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

const TAG: &str = "0.1.0";

/// `gh`'s two questions, answered from the environment.
const FAKE_GH: &str = r#"#!/bin/sh
case "$1 $2" in
  "release view") case "$FAKE_RELEASE" in
      yes) echo '{"tagName":"0.1.0"}' ;;
      no) echo "release not found" >&2; exit 1 ;;
      *) echo "error connecting to api.github.com" >&2; exit 1 ;;
    esac ;;
  "run list") echo "$FAKE_CI" ;;
  *) exit 2 ;;
esac
"#;

struct Repo {
    base: PathBuf,
    head: String,
}

struct Run {
    exit_ok: bool,
    /// `$GITHUB_OUTPUT`'s lines.
    outputs: Vec<String>,
    said: String,
}

impl Repo {
    fn new(name: &str) -> Repo {
        let base =
            std::env::temp_dir().join(format!("fjell-preflight-cli-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("repo/releases")).unwrap();
        std::fs::create_dir_all(base.join("bin")).unwrap();
        let gh = base.join("bin/gh");
        std::fs::write(&gh, FAKE_GH).unwrap();
        std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
        for (path, text) in [
            ("Cargo.toml", "[workspace.package]\nversion = \"0.1.0\"\n"),
            ("CHANGELOG.md", "## [0.1.0] — d — first\n\nShipped.\n"),
            ("releases/0.1.0.md", "record\n"),
        ] {
            std::fs::write(base.join("repo").join(path), text).unwrap();
        }
        let mut repo = Repo {
            base,
            head: String::new(),
        };
        repo.git(&["init", "-q", "-b", "main"]);
        repo.git(&["add", "Cargo.toml", "CHANGELOG.md", "releases"]);
        repo.git(&["commit", "-q", "-m", "release"]);
        repo.git(&["tag", "-a", TAG, "-m", "m"]);
        repo.head = repo.git(&["rev-parse", "HEAD"]);
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        let o = Command::new("git")
            .current_dir(self.base.join("repo"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .output()
            .expect("git");
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    }

    fn preflight(&self, args: &[&str], release: &str, ci: &str) -> Run {
        let out = self.base.join("github-output");
        let _ = std::fs::remove_file(&out);
        let path = format!(
            "{}:{}",
            self.base.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let o = Command::new(env!("CARGO_BIN_EXE_fjell-tools"))
            .current_dir(self.base.join("repo"))
            .env("PATH", path)
            .env("GITHUB_OUTPUT", &out)
            .env_remove("GITHUB_ACTIONS")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env("FAKE_RELEASE", release)
            .env("FAKE_CI", ci)
            .arg("release-preflight")
            .args(args)
            .args(["--main", "main"])
            .output()
            .expect("fjell-tools");
        Run {
            exit_ok: o.status.success(),
            outputs: std::fs::read_to_string(&out)
                .unwrap_or_default()
                .lines()
                .map(str::to_string)
                .collect(),
            said: format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ),
        }
    }

    /// The tag push's run, then the `workflow_run`'s.
    fn both_triggers(&self, release: &str, ci: &str) -> [Run; 2] {
        [
            self.preflight(&[TAG], release, ci),
            self.preflight(&["--resolve", &self.head], release, ci),
        ]
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

fn not_ready(run: &Run) {
    assert!(
        run.outputs.contains(&"ready=false".to_string())
            && !run.outputs.contains(&"ready=true".to_string()),
        "{:?}",
        run.outputs
    );
}

/// The control for every `ready=false` below: this repository, with no Release, is ready.
#[test]
fn with_no_release_and_ci_success_both_triggers_are_ready() {
    let repo = Repo::new("ready");
    for run in repo.both_triggers("no", "completed success") {
        assert!(run.exit_ok, "{}", run.said);
        assert!(
            run.outputs.contains(&"ready=true".to_string()),
            "{:?}",
            run.outputs
        );
    }
}

#[test]
fn an_existing_release_is_nothing_to_do_on_both_triggers_in_the_same_words() {
    let repo = Repo::new("exists");
    for ci in ["completed success", "in_progress "] {
        let [tag, resolve] = repo.both_triggers("yes", ci);
        for run in [&tag, &resolve] {
            assert!(run.exit_ok, "{}", run.said);
            not_ready(run);
            assert!(
                run.outputs.contains(&format!("tag={TAG}")),
                "{:?}",
                run.outputs
            );
            assert_eq!(
                run.said.trim_end(),
                "release-preflight: NOTHING TO DO for 0.1.0 -- a GitHub Release for this tag already exists. This run published nothing"
            );
        }
        assert_eq!(tag.outputs, resolve.outputs);
    }
}

/// Neither trigger has a way round the preconditions: a Release that exists does not make a refused tag a success.
#[test]
fn a_refusal_beside_an_existing_release_refuses_on_both_triggers() {
    let repo = Repo::new("refused");
    repo.git(&["tag", "v0.1.0"]);
    for run in repo.both_triggers("yes", "completed success") {
        assert!(!run.exit_ok, "a refusal exits non-zero: {}", run.said);
        not_ready(&run);
        assert!(run.said.contains("precondition 8:"), "{}", run.said);
    }
}

#[test]
fn not_knowing_whether_a_release_exists_refuses_on_both_triggers() {
    let repo = Repo::new("unknown");
    for run in repo.both_triggers("error", "completed success") {
        assert!(!run.exit_ok, "a refusal exits non-zero: {}", run.said);
        not_ready(&run);
        assert!(
            run.said
                .contains("precondition 6: could not tell whether a Release exists"),
            "{}",
            run.said
        );
    }
}
