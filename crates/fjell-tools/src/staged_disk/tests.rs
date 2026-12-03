use super::*;
use crate::qemu_run::load_profile;
use fjell_init::store_boot::{Storaged, boot_store, marker};
use fjell_storaged::{BlockDevice, Session};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A blank image as the runner makes one, gone again when the test ends.
struct Blank(PathBuf);

impl Blank {
    fn new(tag: &str) -> Self {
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

/// A staged image in memory, behind `storaged`'s own session.
struct Node {
    session: Session,
    disk: Ram,
}

struct Ram(Vec<Sector>);

impl BlockDevice for Ram {
    fn write_sector(&mut self, lba: u64, data: &Sector) -> bool {
        self.0[lba as usize] = *data;
        true
    }
    fn read_sector(&mut self, lba: u64, out: &mut Sector) -> bool {
        *out = self.0[lba as usize];
        true
    }
}

impl Storaged for Node {
    fn call(&mut self, label: usize, w: [usize; 4]) -> Option<(usize, [usize; 4])> {
        let r = self
            .session
            .handle((label | (4 << 16), w[0], w[1], w[2], w[3]), &mut self.disk);
        Some((r.tag, r.words))
    }
}

/// What `init`'s store logic prints over the image a case stages.
fn printed_over(case: &str) -> String {
    let image = Blank::new(&format!("boot-{case}"));
    stage(&image.0, case).unwrap();
    let bytes = std::fs::read(&image.0).unwrap();
    let sectors = bytes
        .chunks_exact(SECTOR_BYTES)
        .map(|c| c.try_into().unwrap())
        .collect();
    let mut node = Node {
        session: Session::new(),
        disk: Ram(sectors),
    };
    let mut out = String::new();
    boot_store(&mut node, &mut out);
    out
}

/// **R15.** Every staged profile is gated and asserts exactly the `NEG:STORE` markers its own disk earns, and between them they assert
/// all five. A profile that listed fewer would let a marker go missing unnoticed; one that listed another's could not pass.
#[test]
fn each_staged_profile_asserts_exactly_what_its_disk_earns_and_together_all_five() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut asserted = BTreeSet::new();
    let mut staged = Vec::new();
    for entry in std::fs::read_dir(root.join("tests/qemu/profiles")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let p = load_profile(&root, &name).unwrap();
        let Some(case) = &p.staged_disk else {
            continue;
        };
        assert!(p.release_gated, "{name} is staged and not gated");
        let out = printed_over(case);
        let earned: BTreeSet<&str> = out
            .lines()
            .filter(|l| l.starts_with("NEG:STORE:"))
            .collect();
        let listed: BTreeSet<&str> = p
            .expected_markers
            .iter()
            .map(String::as_str)
            .filter(|m| m.starts_with("NEG:STORE:"))
            .collect();
        assert_eq!(listed, earned, "{name} (case {case}):\n{out}");
        for m in &p.expected_markers {
            if m.starts_with("M6: existing store") || m.starts_with("M6: store ") {
                assert!(out.lines().any(|l| l == m), "{name} asserts `{m}`:\n{out}");
            }
        }
        asserted.extend(listed.into_iter().map(String::from));
        staged.push(name);
    }
    let all: BTreeSet<String> = [
        marker::BAD_SUPERBLOCK_MIRROR_REJECTED,
        marker::CORRUPT_RECORD_REJECTED,
        marker::PARTIAL_TAIL_IGNORED,
        marker::VALID_PREFIX_RECOVERED,
        marker::UNRECOVERABLE_REFUSED,
    ]
    .map(String::from)
    .into();
    assert_eq!(asserted, all, "from {staged:?}");
}
