use super::*;
use std::path::PathBuf;

/// A blank image as the runner makes one, gone again when the test ends.
pub(crate) struct Blank(pub PathBuf);

impl Blank {
    pub(crate) fn new(tag: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("fjell-staged-{}-{tag}.img", std::process::id()));
        File::create(&path)
            .and_then(|f| f.set_len(256 * SECTOR_BYTES as u64))
            .expect("a scratch image");
        Blank(path)
    }
}

impl Drop for Blank {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn each_case_stages_and_reads_back_as_it_declares() {
    for case in CASES {
        let image = Blank::new(case.name);
        let record = stage(&image.0, case.name).unwrap_or_else(|e| panic!("{}: {e}", case.name));
        assert!(record.contains(&format!(
            "read back from the image = {}",
            case.verdict.name()
        )));
        assert_eq!(record.matches("sha256 of sector ").count(), 3, "{record}");
    }
}

/// The pre-check is able to say no: to an image nothing was written into, and to one holding another case's state.
#[test]
fn an_image_that_is_not_what_the_case_declares_is_refused() {
    for case in CASES {
        let image = Blank::new(&format!("unstaged-{}", case.name));
        let why = prove(&image.0, case).expect_err("a blank image is no case's");
        assert!(why.contains("reads NOTHING-TO-KEEP"), "{why}");
        for other in CASES.iter().filter(|o| o.name != case.name) {
            write(&image.0, other).unwrap();
            let why = prove(&image.0, case).expect_err(other.name);
            assert!(why.contains(other.verdict.name()), "{why}");
        }
    }
}

#[test]
fn an_unknown_case_or_a_missing_image_is_refused() {
    let image = Blank::new("unknown");
    let why = stage(&image.0, "uncommited-tail").expect_err("misspelt");
    assert!(
        why.contains("the cases are: rejected-mirror-corrupt-record"),
        "{why}"
    );
    let absent = image.0.with_extension("absent");
    assert!(stage(&absent, CASES[0].name).is_err());
    assert!(!absent.exists(), "staging does not create an image");
}

/// The record is committed with the profile's other summary files, so it may not change from run to run.
#[test]
fn the_record_of_a_case_is_the_same_every_time() {
    let (a, b) = (Blank::new("same-a"), Blank::new("same-b"));
    assert_eq!(stage(&a.0, CASES[0].name), stage(&b.0, CASES[0].name));
}
