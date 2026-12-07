use super::*;
use crate::staged_disk::tests::{Blank, Node, Ram};
use crate::staged_disk::{CASES, stage};
use fjell_init::boot_control::boot_control;
use fjell_init::store_boot::boot_store;
use fjell_storaged::Storaged as Service;

fn command_says(image: &Path) -> String {
    let mut out = String::new();
    explain(&mut Image::open(image).expect("an image"), &mut out).unwrap();
    out
}

/// The lines of a report: what the boot's own logic prints over the same sectors, in the order it prints them.
fn boot_reports(image: &Path) -> String {
    let sectors = std::fs::read(image)
        .unwrap()
        .chunks_exact(SECTOR_BYTES)
        .map(|c| c.try_into().unwrap())
        .collect();
    let mut node = Node {
        session: Service::new(),
        disk: Ram(sectors),
    };
    let mut out = String::new();
    boot_store(&mut node, &mut out);
    boot_control(&mut node, &mut out);
    out.lines()
        .filter(|l| l.starts_with("store: ") || l.starts_with("boot-control: "))
        .map(|l| format!("{l}\n"))
        .collect()
}

/// **B-R3, and B-D5 and B-R6 with it.** Over every staged disk and a blank one, the command says what the boot says, line for line: no
/// line of its own, so no judgement and no advice of its own.
#[test]
fn the_command_prints_the_boots_own_report_over_every_staged_disk() {
    let blank = Blank::new("explain-blank");
    assert_eq!(command_says(&blank.0), boot_reports(&blank.0));
    for case in CASES {
        let image = Blank::new(&format!("explain-{}", case.name));
        stage(&image.0, case.name).unwrap();
        let said = command_says(&image.0);
        assert_eq!(said, boot_reports(&image.0), "{}", case.name);
        assert!(said.contains("store: verdict: "), "{said}");
        assert!(said.contains("boot-control: selection: "), "{said}");
    }
}
