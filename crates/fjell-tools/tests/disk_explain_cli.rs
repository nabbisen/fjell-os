//! RFC-0.55-002 item B: `disk explain` run as an operator runs it, on images this crate did not stage -- exit status, what is printed,
//! and that the image is left as it was.

use fjell_store_format::{
    LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START, LBA_LOG_START, LBA_SUPERBLOCK_A, LBA_SUPERBLOCK_B,
    RecordHeader, RecordKind, SECTOR_BYTES, StoreSuperblock,
};
use fjell_upgrade_format::BootControlBlock;
use std::path::{Path, PathBuf};
use std::process::Command;

const SECTORS: usize = 256;

struct Image(PathBuf);

impl Image {
    fn of(name: &str, bytes: &[u8]) -> Image {
        let path =
            std::env::temp_dir().join(format!("fjell-explain-{}-{name}.img", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::fs::write(&path, bytes).unwrap();
        Image(path)
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn put(image: &mut [u8], lba: u64, bytes: &[u8]) {
    let at = lba as usize * SECTOR_BYTES;
    image[at..at + bytes.len()].copy_from_slice(bytes);
}

fn blank() -> Vec<u8> {
    vec![0; SECTORS * SECTOR_BYTES]
}

fn superblock(version: Option<u16>) -> Vec<u8> {
    let mut sb = StoreSuperblock::new(2);
    sb.log_tail_seq = 1;
    sb.active_checkpoint_seq = 1;
    if let Some(version) = version {
        sb.version = version;
    }
    sb.seal();
    sb.encode().to_vec()
}

fn record() -> Vec<u8> {
    let mut h = RecordHeader::new(RecordKind::ServiceState, 1, 5);
    h.seal(b"first");
    let mut v = h.encode().to_vec();
    v.extend_from_slice(b"first");
    v
}

fn explain(path: &Path) -> (bool, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_fjell-tools"))
        .args(["disk", "explain"])
        .arg(path)
        .output()
        .expect("fjell-tools");
    (
        o.status.success(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

/// The report of `bytes`, having checked what every report owes: exit 0, nothing on stderr, the image left as it was. The image is
/// made unwritable first, so it is opened for reading or not at all.
fn reported(name: &str, bytes: &[u8]) -> String {
    let image = Image::of(name, bytes);
    let mut permissions = std::fs::metadata(&image.0).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&image.0, permissions).unwrap();
    let (ok, out, err) = explain(&image.0);
    assert!(ok && err.is_empty(), "{name}: {out}{err}");
    assert!(std::fs::read(&image.0).unwrap() == bytes, "{name} changed");
    out
}

/// The whole of one report, so that a line added by the command itself would show.
#[test]
fn a_blank_image_is_reported_in_these_lines_and_no_others() {
    assert_eq!(
        reported("blank", &blank()),
        "store: superblock A: blank (all zero)\n\
         store: superblock B: blank (all zero)\n\
         store: no superblock is usable or declares another layout, and the log's first sector is empty: no store can be recovered from what was read, formatting is permitted\n\
         store: verdict: NOTHING-TO-KEEP\n\
         boot-control: mirror A: no boot-control magic\n\
         boot-control: mirror B: no boot-control magic\n\
         boot-control: selection: none; neither mirror holds anything to keep, so a new block is permitted\n"
    );
}

/// Negative case 1: **reporting is not failing.**
#[test]
fn both_superblocks_damaged_over_a_record_is_unrecoverable_and_exit_0() {
    let mut image = blank();
    let mut damaged = superblock(None);
    damaged[20] ^= 0xFF;
    put(&mut image, LBA_SUPERBLOCK_A, &damaged);
    put(&mut image, LBA_SUPERBLOCK_B, &damaged);
    put(&mut image, LBA_LOG_START, &record());
    let out = reported("unrecoverable", &image);
    assert!(out.contains("store: verdict: UNRECOVERABLE\n"), "{out}");
}

/// Negative case 3: the mirror selected is named.
#[test]
fn one_damaged_boot_control_mirror_names_the_mirror_selected() {
    let mut block = BootControlBlock::new(7);
    block.seal();
    let good = block.encode().to_vec();
    let mut bad = good.clone();
    bad[11] ^= 0x01;
    for (damaged, intact, selected) in [
        (LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START, "B"),
        (LBA_BOOT_CTL_B_START, LBA_BOOT_CTL_A_START, "A"),
    ] {
        let mut image = blank();
        put(&mut image, damaged, &bad);
        put(&mut image, intact, &good);
        let out = reported(&format!("only-{selected}"), &image);
        let line = format!("boot-control: selection: mirror {selected}: generation 7,");
        assert!(out.contains(&line), "{out}");
    }
}

/// B-R5 and negative case 5: another version is reported as that, never as blank; and rubbish everywhere is reported too.
#[test]
fn another_version_and_rubbish_are_reported() {
    let mut image = blank();
    put(&mut image, LBA_SUPERBLOCK_A, &superblock(Some(9)));
    put(&mut image, LBA_SUPERBLOCK_B, &superblock(Some(9)));
    let mut block = BootControlBlock::new(7);
    block.version = 9;
    block.seal();
    put(&mut image, LBA_BOOT_CTL_A_START, &block.encode());
    let out = reported("another-version", &image);
    for line in [
        "store: superblock A: REJECTED, unsupported version 9; left as found, not used\n",
        "store: verdict: UNRECOVERABLE\n",
        "boot-control: mirror A: version 9, which this reader does not implement\n",
        "boot-control: selection: none; a new block is NOT permitted\n",
    ] {
        assert!(out.contains(line), "{out}");
    }
    assert!(!out.contains("superblock A: blank"), "{out}");

    let out = reported("rubbish", &vec![0xA5; SECTORS * SECTOR_BYTES]);
    assert!(out.contains("store: verdict: UNRECOVERABLE\n"), "{out}");
    assert!(
        out.contains("boot-control: mirror B: no boot-control magic\n"),
        "{out}"
    );
}

/// Negative case 2: a named refusal, on stderr, and no verdict.
#[test]
fn what_is_not_an_image_is_refused_by_name() {
    let smallest = (LBA_LOG_START as usize + 1) * SECTOR_BYTES;
    for (name, bytes, why) in [
        ("empty", 0, "is 0 bytes; an image holds at least 99328"),
        (
            "short",
            smallest - SECTOR_BYTES,
            "is 98816 bytes; an image holds at least 99328",
        ),
        (
            "ragged",
            smallest + 1,
            "is 99329 bytes, which is not a whole number of 512-byte sectors",
        ),
    ] {
        let image = Image::of(name, &vec![0; bytes]);
        refused(&image.0, why);
    }
    refused(&std::env::temp_dir(), "is not a regular file");
    let absent = std::env::temp_dir().join("fjell-explain-no-such-image");
    refused(&absent, "cannot be opened: ");
    assert!(!absent.exists());
    // The smallest image there is: reported.
    reported("smallest", &vec![0; smallest]);
}

fn refused(path: &Path, why: &str) {
    let (ok, out, err) = explain(path);
    assert!(!ok && out.is_empty(), "{out}{err}");
    let named = format!("disk explain: {} {why}", path.display());
    assert!(err.starts_with(&named), "{err}");
}
