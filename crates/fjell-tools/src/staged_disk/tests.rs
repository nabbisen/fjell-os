use super::*;
use crate::qemu_run::load_profile;
use fjell_abi::service::ImageId;
use fjell_bootctl::Owner;
use fjell_init::boot_control::{boot_control, handover, said, tell};
use fjell_init::store_boot::{Storaged, boot_store, marker};
use fjell_storaged::{BlockDevice, Storaged as Service, sender_identity};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A blank image as the runner makes one, gone again when the test ends.
pub(crate) struct Blank(pub(crate) PathBuf);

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
            case.declared.text()
        )));
        assert_eq!(
            record.matches("sha256 of sector ").count(),
            (case.sectors)().len(),
            "{record}"
        );
    }
}

/// What each family's policy reads on an image nothing was written into.
fn on_a_blank_image(declared: Declared) -> &'static str {
    match declared {
        Declared::Store(_) => "NOTHING-TO-KEEP",
        Declared::BootControl(_) => "none valid; A: BadMagic; B: BadMagic",
    }
}

/// The pre-check is able to say no: to an image nothing was written into, and to one holding another case's state.
#[test]
fn an_image_that_is_not_what_the_case_declares_is_refused() {
    for case in CASES {
        let image = Blank::new(&format!("unstaged-{}", case.name));
        let why = prove(&image.0, case).expect_err("a blank image is no case's");
        let blank = on_a_blank_image(case.declared);
        assert!(why.contains(&format!("reads {blank}")), "{why}");
        for other in CASES.iter().filter(|o| o.name != case.name) {
            let image = Blank::new(&format!("{}-over-{}", other.name, case.name));
            write(&image.0, other).unwrap();
            let why = prove(&image.0, case).expect_err(other.name);
            // Another family's case leaves this family's sectors blank.
            let reads = match (case.declared, other.declared) {
                (Declared::Store(_), Declared::Store(v)) => v.name(),
                (Declared::BootControl(_), Declared::BootControl(r)) => r,
                _ => blank,
            };
            assert!(why.contains(&format!("reads {reads}")), "{why}");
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
pub(crate) struct Node {
    pub(crate) session: Service,
    pub(crate) disk: Ram,
}

pub(crate) struct Ram(pub(crate) Vec<Sector>);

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
        // This node is `init`'s end: the policy is asked about the image the kernel would attest.
        let r = self.session.handle(
            sender_identity(ImageId::INIT, 1),
            (label | (4 << 16), w[0], w[1], w[2], w[3]),
            &mut self.disk,
        );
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
        session: Service::new(),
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

/// What `init`'s boot-control logic prints over the image a case stages (`None`: a blank one), at each of `boots` power-ons.
fn boot_control_printed(case: Option<&str>, boots: u32) -> String {
    boots_of(case, boots, true).0
}

/// The same, with the health report of each boot said to arrive (`confirm`) or never to (a node whose boots are never confirmed), and the
/// disk it leaves.
fn boots_of(case: Option<&str>, boots: u32, confirm: bool) -> (String, Ram) {
    let image = Blank::new(&format!("bcb-{}-{boots}", case.unwrap_or("blank")));
    if let Some(case) = case {
        stage(&image.0, case).unwrap();
    }
    let bytes = std::fs::read(&image.0).unwrap();
    let sectors = bytes
        .chunks_exact(SECTOR_BYTES)
        .map(|c| c.try_into().unwrap())
        .collect();
    let mut disk = Ram(sectors);
    let mut out = String::new();
    for _ in 0..boots {
        let mut node = Node {
            session: Service::new(),
            disk,
        };
        let found = boot_control(&mut node, &mut out);
        // ...and what it then tells `bootctl`, which says what it makes of it.
        let told = handover(&found).expect("nothing failed to write");
        let mut owner = Owner::new();
        let accepted = tell(
            |tag, words| owner.handover(ImageId::INIT.0, tag, words, &mut out),
            &told,
        );
        assert!(accepted, "{out}");
        // `bootctl` writes what it decided back, as the image does: through the real `storaged` service, as `bootctl`, over the same
        // disk, by the two functions its `main` calls -- `Owner::settle` once the handover is accepted (the try this boot consumed, and
        // the verdicts held before it) and `Owner::decide` for the health report. **The order is `bootctl`'s main, restated**: the
        // health report arrives after the handover here. The QEMU tier is the instrument of record for the boot's own order.
        {
            let Node { session, disk: ram } = &mut node;
            let mut call = |label: usize, w: [usize; 4]| {
                let r = session.handle(
                    sender_identity(ImageId::BOOTCTL, 2),
                    (label | (4 << 16), w[0], w[1], w[2], w[3]),
                    ram,
                );
                Some((r.tag, r.words))
            };
            let waiting = owner.settle(&mut call, &mut out);
            for healthy in waiting.into_iter().flatten().chain(confirm.then_some(true)) {
                owner.decide(healthy, &mut call, &mut out);
            }
        }
        // The two A/B requests every boot makes: they are refused aloud without a block.
        if let Err(none) = owner.block() {
            none.refuse("health report", &mut out);
            none.refuse("candidate-set probe", &mut out);
        }
        disk = node.disk;
    }
    (out, disk)
}

/// **R8, R9, R10.** Every `boot-control*` profile is gated and asserts only lines init prints, whole, over its own disk; each asserts
/// the line that says what the boot did; and between them they assert every outcome that can be staged.
#[test]
fn each_boot_control_profile_asserts_what_init_prints_over_its_own_disk() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut asserted = BTreeSet::new();
    let mut staged = BTreeSet::new();
    for entry in std::fs::read_dir(root.join("tests/qemu/profiles")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        if !name.starts_with("boot-control") {
            continue;
        }
        let p = load_profile(&root, &name).unwrap();
        assert!(p.release_gated, "{name} is not gated");
        staged.extend(p.staged_disk.clone());
        let out = boot_control_printed(p.staged_disk.as_deref(), p.expect_boots.unwrap_or(1));
        let ours: Vec<&String> = p
            .expected_markers
            .iter()
            .filter(|m| m.contains("boot-control") || m.starts_with("bootctl: deciding"))
            .collect();
        // R7: every profile also asserts what `bootctl` made of what it was told.
        assert!(
            ours.iter().any(|m| m.starts_with("bootctl: ")),
            "{name} asserts nothing `bootctl` says"
        );
        for m in &ours {
            assert!(out.lines().any(|l| l == *m), "{name} asserts `{m}`:\n{out}");
        }
        for text in &p.expect_absent {
            assert!(
                !out.contains(text.as_str()),
                "{name} forbids `{text}`:\n{out}"
            );
        }
        let claimed: Vec<&str> = out
            .lines()
            .filter(|l| l.starts_with("M6: boot-control: ") || l.starts_with("bootctl: "))
            .collect();
        for line in &claimed {
            assert!(
                ours.iter().any(|m| m == line),
                "{name} does not assert `{line}`"
            );
            if line.starts_with("M6: ") {
                asserted.insert(line.split(" (generation").next().unwrap().to_string());
            }
        }
        assert!(!claimed.is_empty(), "{name}:\n{out}");
    }
    let every: BTreeSet<String> = [
        said::CREATED,
        said::SELECTED_A,
        said::SELECTED_B,
        said::ONLY_A,
        said::ONLY_B,
        said::NOT_USABLE,
    ]
    .map(String::from)
    .into();
    assert_eq!(asserted, every);
    let cases: BTreeSet<String> = CASES
        .iter()
        .filter(|c| matches!(c.declared, Declared::BootControl(_)))
        .map(|c| c.name.to_string())
        .collect();
    assert_eq!(staged, cases, "every boot-control case has a profile");
}

/// **R7, and negative case 7.** A node booted *n* times reports *n* in what the read-only inspector prints -- which is `disk explain`'s own
/// report over the image, from the one producer the boot reads -- and a try that was consumed but **not persisted** reports 0.
///
/// A node whose health report never arrives spends a try per boot: after *n* boots the block holds generation *n + 1* (the first boot's
/// block is generation 1, and each boot's write-back raises it once) and *3 - n* tries left of 3. Before this line the same node showed
/// the counts of one booted once, whatever *n* was (RFC-0.55-002 B-D1's half-met reason).
#[test]
fn a_node_booted_n_times_reports_n_in_the_inspector() {
    for n in 1..=3u32 {
        let (_, disk) = boots_of(None, n, false);
        let image = Blank::new(&format!("r7-{n}"));
        let bytes: Vec<u8> = disk.0.iter().flatten().copied().collect();
        std::fs::write(&image.0, bytes).unwrap();
        let mut said = String::new();
        crate::disk_explain::explain(&mut Image::open(&image.0).unwrap(), &mut said).unwrap();
        assert!(
            said.contains(&format!("generation {}, active slot A", n + 1)),
            "after {n} boot(s): {said}"
        );
        assert!(
            said.contains(&format!("tries left {} of 3", 3 - n)),
            "after {n} boot(s): {said}"
        );
    }
}
