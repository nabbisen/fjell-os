//! `cargo xtask package-release` — produce the release archive (RFC-0.57-012 D11, E-215).
//!
//! **The archive is the commit.** Git writes it, from `HEAD`: `git archive --format=tar.gz --prefix=<name>/ HEAD`. It holds exactly the files
//! that `git ls-tree -r --name-only HEAD` names, with the content of that commit, and nothing that only lies in the folder: not a file that
//! git ignores (the old command packed `tar` over the folder with a list of eight exclusions, and a private file that was not on the
//! list went into a file that leaves the machine), and not one that git does not know. **There is no list of what to leave out**:
//! a list has to know every private file that a folder can ever hold, and says nothing when it does not.
//!
//! * The version is read from the `Cargo.toml` **of that commit**, not of the folder.
//! * A tracked file that is changed (in the tree or in the index) is **refused**, and named: the person would expect the change in the archive,
//!   and git would leave it out. A file that git does not know is not refused: it cannot get in.
//! * **Only a release is named like one.** A person who finds the file sees nothing but its name.
//!
//!   | The commit that is checked out | The name | The last line |
//!   |---|---|---|
//!   | has the tag of its version (`0.57.0`, no `v`) | `fjell-os-v{version}.tar.gz` | commit, tag |
//!   | has no tag of a version | `fjell-os-{short hash}.tar.gz` | commit, and *this is not a release* |
//!   | has only the tag of another version | none: refused, and the tag is named | |
//!
//! * The folder in the archive has the same name as the archive, without `.tar.gz`.
//!
//! The archive is written to the current directory, which is the root of the repository when invoked as `cargo xtask`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// What a run of `package-release` will write, decided before anything is written.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    /// The version in the `Cargo.toml` of the commit.
    pub version: String,
    /// The whole hash of the commit.
    pub commit: String,
    /// The tag of that version on the commit, if it has one: the only thing that makes this a release.
    pub release_tag: Option<String>,
    /// The name of the archive without `.tar.gz`, and of the one folder in it.
    pub name: String,
}

impl Plan {
    /// The file that is written.
    pub fn file_name(&self) -> String {
        format!("{}.tar.gz", self.name)
    }

    /// The last line of the run: what the commit is, and whether it is a release.
    pub fn last_line(&self) -> String {
        match &self.release_tag {
            Some(tag) => format!("package-release: commit {}, tag {tag}", self.commit),
            None => format!(
                "package-release: commit {} -- this is not a release: the commit has no tag {}",
                self.commit, self.version
            ),
        }
    }
}

/// `git <args>` in `repo`, its standard output without the final newline, or the reason that it did not run.
fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .trim_end_matches('\n')
        .to_string())
}

/// Does `tag` look like the tag of *a version* (`0.56.0`: it begins with a digit)? A tag that is not one, such as a note that somebody
/// left, says nothing about what this commit is, and does not decide the name.
fn is_version_tag(tag: &str) -> bool {
    tag.chars().next().is_some_and(|c| c.is_ascii_digit())
}

/// Decide what to write, or refuse. Reads only git: the commit that is checked out in `repo`, its `Cargo.toml`, the tags that name it, and
/// whether a tracked file is changed. Writes nothing.
pub fn plan(repo: &Path) -> Result<Plan, String> {
    let commit = git(repo, &["rev-parse", "--verify", "HEAD^{commit}"])?;

    // A changed tracked file is refused: in the tree or in the index, `git status` names it. Files that git does not know are left out of
    // this (`--untracked-files=no`): they cannot get into an archive that git writes.
    let changed = git(repo, &["status", "--porcelain", "--untracked-files=no"])?;
    if !changed.is_empty() {
        return Err(format!(
            "a tracked file is changed, and the archive is the commit, not the folder: commit or undo it first.\n{changed}"
        ));
    }

    let manifest = git(repo, &["show", "HEAD:Cargo.toml"])
        .map_err(|e| format!("the commit has no readable Cargo.toml: {e}"))?;
    let version = parse_version(&manifest)
        .ok_or("cannot parse the version from the Cargo.toml of the commit")?;

    let tags = git(repo, &["tag", "--points-at", "HEAD"])?;
    let version_tags: Vec<&str> = tags.lines().filter(|t| is_version_tag(t)).collect();
    if version_tags.iter().any(|t| *t == version) {
        return Ok(Plan {
            name: format!("fjell-os-v{version}"),
            release_tag: Some(version.clone()),
            version,
            commit,
        });
    }
    if !version_tags.is_empty() {
        return Err(format!(
            "the commit has the tag {} and the version in its Cargo.toml is {version}: it is not clear which release this is, so no archive is named. \
             Check out the commit of the tag {version}, or the tag that is meant.",
            version_tags.join(", ")
        ));
    }
    let short = git(repo, &["rev-parse", "--short=12", "HEAD"])?;
    Ok(Plan {
        name: format!("fjell-os-{short}"),
        release_tag: None,
        version,
        commit,
    })
}

/// Write the archive of `HEAD` into `out_dir`, as `plan.file_name()`, and return its path. Git writes to a file beside the destination first, and the
/// rename makes it appear whole.
pub fn write_archive(repo: &Path, plan: &Plan, out_dir: &Path) -> Result<PathBuf, String> {
    let dest = out_dir.join(plan.file_name());
    let partial = out_dir.join(format!("{}.part", plan.file_name()));
    let prefix = format!("--prefix={}/", plan.name);
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["archive", "--format=tar.gz", &prefix, "-o"])
        .arg(&partial)
        .arg(&plan.commit)
        .output()
        .map_err(|e| format!("cannot run git archive: {e}"))?;
    if !out.status.success() {
        let _ = std::fs::remove_file(&partial);
        return Err(format!(
            "`git archive` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    std::fs::rename(&partial, &dest)
        .map_err(|e| format!("cannot move the archive into place: {e}"))?;
    Ok(dest)
}

pub fn cmd_package_release() -> ExitCode {
    let here = match std::env::current_dir() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("package-release: cannot read the current directory: {e}");
            return ExitCode::FAILURE;
        }
    };
    // The repository's own root, wherever the command is run from: `git archive` of a sub-folder would hold only that folder.
    let root = match git(&here, &["rev-parse", "--show-toplevel"]) {
        Ok(r) => PathBuf::from(r),
        Err(e) => {
            eprintln!("package-release: {e}");
            return ExitCode::FAILURE;
        }
    };
    let plan = match plan(&root) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("package-release: REFUSED: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("package-release: version    = {}", plan.version);
    println!("package-release: archive    = {}", plan.file_name());
    println!("package-release: top-level  = {}/", plan.name);
    match write_archive(&root, &plan, &here) {
        Ok(path) => {
            let size = std::fs::metadata(&path)
                .map(|m| format!("{:.1} MB", m.len() as f64 / 1_048_576.0))
                .unwrap_or_else(|_| "?".into());
            println!("package-release: wrote {} ({size})", plan.file_name());
            println!("{}", plan.last_line());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("package-release: {e}");
            ExitCode::FAILURE
        }
    }
}

fn parse_version(toml: &str) -> Option<String> {
    for line in toml.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("version")
            && let Some(val) = rest
                .trim_start_matches(|c: char| c == ' ' || c == '=')
                .strip_prefix('"')
        {
            return Some(val.trim_end_matches('"').to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A repository of the test's own, in a folder of its own: **nothing here depends on what lies in yours**, your git configuration included.
    struct Fixture {
        repo: PathBuf,
        out: PathBuf,
    }

    impl Fixture {
        fn new() -> Fixture {
            static N: AtomicUsize = AtomicUsize::new(0);
            let base = std::env::temp_dir().join(format!(
                "fjell-package-release-test-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::SeqCst)
            ));
            let _ = std::fs::remove_dir_all(&base);
            let repo = base.join("repo");
            let out = base.join("out");
            std::fs::create_dir_all(&repo).unwrap();
            std::fs::create_dir_all(&out).unwrap();
            let f = Fixture { repo, out };
            f.git(&["init", "-q", "."]);
            std::fs::write(
                f.repo.join("Cargo.toml"),
                "[workspace.package]\nversion = \"9.9.9\"\n",
            )
            .unwrap();
            std::fs::write(f.repo.join("a.txt"), "tracked\n").unwrap();
            std::fs::create_dir_all(f.repo.join("sub")).unwrap();
            std::fs::write(f.repo.join("sub/b.txt"), "also tracked\n").unwrap();
            std::fs::write(f.repo.join(".gitignore"), "secret.key\n").unwrap();
            f.git(&["add", "Cargo.toml", "a.txt", "sub/b.txt", ".gitignore"]);
            f.git(&["commit", "-q", "-m", "fixture"]);
            // A file that git ignores, and one that it does not know.
            std::fs::write(f.repo.join("secret.key"), "SECRET\n").unwrap();
            std::fs::write(f.repo.join("untracked.txt"), "unknown to git\n").unwrap();
            f
        }

        /// `git` in the fixture with **no** configuration of the person who runs the test (no signing, no hooks, no templates).
        fn git(&self, args: &[&str]) -> String {
            let out = Command::new("git")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .args([
                    "-c",
                    "user.name=fixture",
                    "-c",
                    "user.email=fixture@example.invalid",
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "tag.gpgsign=false",
                    "-c",
                    "init.defaultBranch=main",
                ])
                .arg("-C")
                .arg(&self.repo)
                .args(args)
                .output()
                .expect("git runs");
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).trim_end().to_string()
        }

        /// The archive's own list of files (no directories), sorted, and a reader of one file's content.
        fn archive_files(&self, archive: &Path) -> Vec<String> {
            let out = Command::new("tar")
                .arg("-tzf")
                .arg(archive)
                .output()
                .unwrap();
            assert!(out.status.success());
            let mut v: Vec<String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| !l.ends_with('/'))
                .map(str::to_string)
                .collect();
            v.sort();
            v
        }

        fn archive_content(&self, archive: &Path, member: &str) -> Vec<u8> {
            let out = Command::new("tar")
                .arg("-xzOf")
                .arg(archive)
                .arg(member)
                .output()
                .unwrap();
            assert!(out.status.success(), "{member} is not in the archive");
            out.stdout
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(self.repo.parent().unwrap());
        }
    }

    /// **The control.** The fixture has an ignored file and an unknown one lying in the folder, and packing the folder (what the old command did)
    /// takes both. Without this, the tests below could pass on a fixture that holds neither.
    #[test]
    fn the_fixture_holds_two_files_that_packing_the_folder_would_take() {
        let f = Fixture::new();
        assert!(f.repo.join("secret.key").is_file());
        assert!(f.repo.join("untracked.txt").is_file());
        let folder_archive = f.out.join("folder.tar.gz");
        let st = Command::new("tar")
            .arg("-czf")
            .arg(&folder_archive)
            .arg("-C")
            .arg(&f.repo)
            .arg(".")
            .status()
            .unwrap();
        assert!(st.success());
        let listed = f.archive_files(&folder_archive).join("\n");
        assert!(
            listed.contains("secret.key") && listed.contains("untracked.txt"),
            "{listed}"
        );
        // And git itself does not list them as tracked.
        let tracked = f.git(&["ls-tree", "-r", "--name-only", "HEAD"]);
        assert!(!tracked.contains("secret.key") && !tracked.contains("untracked.txt"));
    }

    #[test]
    fn a_release_is_the_commit_and_nothing_that_only_lies_in_the_folder() {
        let f = Fixture::new();
        f.git(&["tag", "9.9.9"]);
        let p = plan(&f.repo).expect("the commit has the tag of its version");
        assert_eq!(p.file_name(), "fjell-os-v9.9.9.tar.gz");
        assert_eq!(p.release_tag.as_deref(), Some("9.9.9"));
        let archive = write_archive(&f.repo, &p, &f.out).unwrap();
        assert_eq!(archive, f.out.join("fjell-os-v9.9.9.tar.gz"));

        // Exactly the files that git names, under the one folder, with the content of the commit.
        let mut want: Vec<String> = f
            .git(&["ls-tree", "-r", "--name-only", "HEAD"])
            .lines()
            .map(|l| format!("fjell-os-v9.9.9/{l}"))
            .collect();
        want.sort();
        assert_eq!(f.archive_files(&archive), want);
        for member in &want {
            let file = member.strip_prefix("fjell-os-v9.9.9/").unwrap();
            let in_commit = Command::new("git")
                .arg("-C")
                .arg(&f.repo)
                .args(["show", &format!("HEAD:{file}")])
                .output()
                .unwrap()
                .stdout;
            assert_eq!(f.archive_content(&archive, member), in_commit, "{file}");
        }
        let all = f.archive_files(&archive).join("\n");
        assert!(
            !all.contains("secret.key") && !all.contains("untracked.txt"),
            "{all}"
        );
        assert_eq!(
            p.last_line(),
            format!("package-release: commit {}, tag 9.9.9", p.commit)
        );
    }

    #[test]
    fn a_tracked_file_that_is_changed_is_refused_and_named() {
        let f = Fixture::new();
        f.git(&["tag", "9.9.9"]);
        std::fs::write(f.repo.join("a.txt"), "changed after the commit\n").unwrap();
        let e = plan(&f.repo).unwrap_err();
        assert!(e.contains("a.txt"), "{e}");
        // A file staged and not committed is a change too.
        f.git(&["checkout", "--", "a.txt"]);
        std::fs::write(f.repo.join("sub/b.txt"), "staged\n").unwrap();
        f.git(&["add", "sub/b.txt"]);
        let e = plan(&f.repo).unwrap_err();
        assert!(e.contains("sub/b.txt"), "{e}");
        // The control: with nothing changed, the same fixture plans.
        f.git(&["reset", "-q", "--hard"]);
        assert!(plan(&f.repo).is_ok());
    }

    #[test]
    fn without_the_tag_of_its_version_the_name_is_not_a_releases() {
        let f = Fixture::new();
        let p = plan(&f.repo).unwrap();
        let short = f.git(&["rev-parse", "--short=12", "HEAD"]);
        assert_eq!(p.file_name(), format!("fjell-os-{short}.tar.gz"));
        assert!(!p.file_name().contains("9.9.9"), "{}", p.file_name());
        assert_eq!(p.release_tag, None);
        assert!(
            p.last_line().contains("this is not a release"),
            "{}",
            p.last_line()
        );
        // The folder in the archive has the name of the archive.
        let archive = write_archive(&f.repo, &p, &f.out).unwrap();
        for member in f.archive_files(&archive) {
            assert!(
                member.starts_with(&format!("fjell-os-{short}/")),
                "{member}"
            );
        }
        // A tag that is not a version (a note) does not make it a release, and does not refuse it.
        f.git(&["tag", "backup-before-rebase"]);
        assert_eq!(plan(&f.repo).unwrap().release_tag, None);
    }

    #[test]
    fn only_the_tag_of_another_version_is_refused_and_named() {
        let f = Fixture::new();
        f.git(&["tag", "9.9.8"]);
        let e = plan(&f.repo).unwrap_err();
        assert!(e.contains("9.9.8") && e.contains("9.9.9"), "{e}");
        // With the tag of its own version as well, it is the release.
        f.git(&["tag", "9.9.9"]);
        let p = plan(&f.repo).unwrap();
        assert_eq!(p.file_name(), "fjell-os-v9.9.9.tar.gz");
    }

    #[test]
    fn the_version_is_the_commits_not_the_folders() {
        let f = Fixture::new();
        f.git(&["tag", "9.9.9"]);
        // A folder whose Cargo.toml says another version is a changed tracked file, and is refused; the version that is read is only ever the
        // committed one.
        std::fs::write(
            f.repo.join("Cargo.toml"),
            "[workspace.package]\nversion = \"1.2.3\"\n",
        )
        .unwrap();
        assert!(plan(&f.repo).is_err());
        f.git(&["checkout", "--", "Cargo.toml"]);
        assert_eq!(plan(&f.repo).unwrap().version, "9.9.9");
    }

    #[test]
    fn the_version_is_read_from_the_manifest() {
        assert_eq!(
            parse_version("[workspace.package]\nversion = \"0.57.0\"\n").as_deref(),
            Some("0.57.0")
        );
        assert_eq!(parse_version("name = \"x\"\n"), None);
    }
}
