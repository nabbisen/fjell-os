//! RFC-0.57-012 Part 2 (KEY-016): `cargo xtask key gen` and what signs with the key, run as an operator runs them.
//!
//! * `key gen` does not write over a key that is there (it did, and did not ask);
//! * the new file is readable by its owner alone (it was made with the process's umask: `0644` on most machines);
//! * a key that is not encrypted signs **with a warning, every time**; an encrypted one signs without.

use std::path::PathBuf;
use std::process::{Command, Output};

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("fjell-key-cli-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn path(&self, f: &str) -> String {
        self.0.join(f).to_string_lossy().into_owned()
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn tools(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fjell-tools"))
        .args(args)
        .env_remove("FJELL_KEY_PASSPHRASE")
        .output()
        .expect("runs fjell-tools")
}
fn tools_with_passphrase(args: &[&str], passphrase: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fjell-tools"))
        .args(args)
        .env("FJELL_KEY_PASSPHRASE", passphrase)
        .output()
        .expect("runs fjell-tools")
}
fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn key_gen_does_not_write_over_a_key_and_makes_the_file_private() {
    let d = Dir::new("gen");
    let key = d.path("k.key");
    let first = tools(&["key", "gen", "--out", &key, "--insecure-plaintext"]);
    assert!(first.status.success(), "{}", err(&first));
    let before = std::fs::read(&key).unwrap();
    // the second call, with a different key that would have replaced it
    let second = tools(&["key", "gen", "--out", &key, "--insecure-plaintext"]);
    assert!(!second.status.success(), "a key was written over");
    assert!(err(&second).contains("already exists"), "{}", err(&second));
    assert_eq!(
        std::fs::read(&key).unwrap(),
        before,
        "the key that was there is changed"
    );
    // a link at the path counts as being there, even one that points at nothing
    #[cfg(unix)]
    {
        let link = d.path("link.key");
        std::os::unix::fs::symlink(d.path("nowhere"), &link).unwrap();
        let third = tools(&["key", "gen", "--out", &link, "--insecure-plaintext"]);
        assert!(!third.status.success(), "a key was written through a link");
        assert!(!std::path::Path::new(&d.path("nowhere")).exists());
    }
    // the file is private to its owner (asserted after the refusal above, so that a run against the old code shows both faults)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&key).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            mode, 0o600,
            "the key is readable by more than its owner: {mode:o}"
        );
    }
    // an encrypted key is private too
    let enc = d.path("enc.key");
    let e = tools(&[
        "key",
        "gen",
        "--out",
        &enc,
        "--passphrase",
        "a passphrase for a test",
    ]);
    assert!(e.status.success(), "{}", err(&e));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&enc).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}

#[test]
fn a_key_that_is_not_encrypted_signs_with_a_warning_each_time_and_an_encrypted_one_does_not() {
    let d = Dir::new("sign");
    let bundle = d.path("b.bin");
    std::fs::write(&bundle, b"a bundle for the test").unwrap();
    let plain = d.path("plain.key");
    let enc = d.path("enc.key");
    assert!(
        tools(&["key", "gen", "--out", &plain, "--insecure-plaintext"])
            .status
            .success()
    );
    assert!(
        tools(&[
            "key",
            "gen",
            "--out",
            &enc,
            "--passphrase",
            "a passphrase for a test"
        ])
        .status
        .success()
    );
    for round in 1..=2 {
        let out = d.path(&format!("plain-{round}.sig"));
        let s = tools(&[
            "sign-bundle",
            "--bundle",
            &bundle,
            "--key",
            &plain,
            "--out",
            &out,
        ]);
        assert!(s.status.success(), "{}", err(&s));
        assert!(
            err(&s).contains("WARNING") && err(&s).contains("unencrypted"),
            "round {round}: {}",
            err(&s)
        );
    }
    let out = d.path("enc.sig");
    let s = tools_with_passphrase(
        &[
            "sign-bundle",
            "--bundle",
            &bundle,
            "--key",
            &enc,
            "--out",
            &out,
        ],
        "a passphrase for a test",
    );
    assert!(s.status.success(), "{}", err(&s));
    assert!(
        !err(&s).contains("WARNING"),
        "an encrypted key must sign without the warning: {}",
        err(&s)
    );
}
