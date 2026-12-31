//! The boot-control boot over `storaged`'s own `Session` and a disk in memory (`crate::rig`).

use super::*;
use crate::rig::{Io, Rig};
use fjell_upgrade_format::{
    BOOT_CONTROL_VERSION, BcbDamage, BcbFault, BcbForeign, BcbSectorFault, OtherCopy, SlotState,
    crc32,
};
use std::string::String;
use std::vec::Vec;

const A: u64 = LBA_BOOT_CTL_A_START;
const B: u64 = LBA_BOOT_CTL_B_START;
/// A byte of the block's `generation`: flipping it makes a mirror whose checksum fails.
const COVERED: usize = 11;

const ALL_SAID: [&str; 6] = [
    said::CREATED,
    said::SELECTED_A,
    said::SELECTED_B,
    said::ONLY_A,
    said::ONLY_B,
    said::NOT_USABLE,
];

fn boot(r: &mut Rig) -> (Outcome, String) {
    r.power_on();
    let mut out = String::new();
    let o = boot_control(r, &mut out);
    (o, out)
}

/// A block no writer of a first boot would produce: what survives is told apart from what is made.
fn lived_in(generation: u64) -> BootControlBlock {
    let mut b = BootControlBlock::new(generation);
    b.slot_a.state = SlotState::Confirmed;
    b.slot_a.remaining_tries = 1;
    b.seal();
    b
}

fn plant(r: &mut Rig, lba: u64, b: &BootControlBlock) {
    let mut s = [0u8; SECTOR_BYTES];
    s[..b.encode().len()].copy_from_slice(&b.encode());
    r.disk.sectors[lba as usize] = s;
}

/// Both mirrors holding `lived_in(generation)`.
fn holding(generation: u64) -> Rig {
    let mut r = Rig::blank();
    plant(&mut r, A, &lived_in(generation));
    plant(&mut r, B, &lived_in(generation));
    r
}

/// The mirror's block replaced by one of another version, whole.
fn another_version(r: &mut Rig, lba: u64) {
    let mut b = lived_in(9);
    b.version = BOOT_CONTROL_VERSION + 1;
    b.seal();
    plant(r, lba, &b);
}

/// One byte of a mirror replaced and its checksum recomputed: a whole block holding that byte.
fn reseal_with(r: &mut Rig, lba: u64, at: usize, value: u8) {
    let s = &mut r.disk.sectors[lba as usize];
    s[at] = value;
    let crc = crc32(&s[..45]).to_le_bytes();
    s[45..49].copy_from_slice(&crc);
}

/// A1-5: what the console says of a block this version could not have written.
#[test]
fn an_impossible_block_is_reported_by_what_is_impossible_about_it() {
    let mut r = holding(7);
    reseal_with(&mut r, A, 30, 2);
    reseal_with(&mut r, B, 32, 4);
    let (_, out) = leaves_it(&mut r, "both impossible");
    for line in [
        "boot-control: mirror A: confirmed value 2, which this version does not write\n",
        "boot-control: mirror B: 4 tries left of 3 allowed, which this version does not write\n",
    ] {
        assert!(out.contains(line), "{out}");
    }
}

/// The lines of `out` that say what the boot did.
fn claims(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|l| ALL_SAID.iter().any(|s| l.starts_with(s)))
        .collect()
}

/// A boot that must leave the region exactly as it found it.
fn leaves_it(r: &mut Rig, what: &str) -> (Outcome, String) {
    let before = r.disk.sectors.clone();
    let (o, out) = boot(r);
    assert_eq!(r.writes(), [] as [u64; 0], "{what}:\n{out}");
    assert_eq!(r.disk.sectors, before, "{what}");
    assert_eq!(claims(&out).len(), 1, "{what}:\n{out}");
    (o, out)
}

/// R3: both mirrors are read before anything in the region is written. D4: a blank region holds nothing to keep.
#[test]
fn a_blank_region_is_read_and_then_given_a_block_in_both_mirrors() {
    let mut r = Rig::blank();
    let (o, out) = boot(&mut r);
    assert_eq!(
        r.disk.io,
        [Io::Read(A), Io::Read(B), Io::Write(A), Io::Write(B)],
        "{out}"
    );
    let mut first = BootControlBlock::new(1);
    first.seal();
    assert_eq!(o, Outcome::Created(first), "{out}");
    assert_eq!(r.disk.sectors[A as usize], r.disk.sectors[B as usize]);
    assert_eq!(
        BootControlBlock::decode(&r.disk.sectors[B as usize]),
        Ok(first)
    );
    assert_eq!(
        claims(&out),
        ["M6: boot-control: neither mirror was usable; new block written (generation 1)"],
        "{out}"
    );
    assert!(out.contains("boot-control: mirror A: no boot-control magic\n"));
}

/// E-157 itself: the second boot reads the first boot's block and writes nothing.
#[test]
fn the_next_boot_reads_the_block_and_writes_nothing() {
    let mut r = Rig::blank();
    boot(&mut r);
    let (o, out) = leaves_it(&mut r, "second boot");
    assert!(
        matches!(o, Outcome::Selected { mirror: BcbMirror::A, only: false, block, other: OtherCopy::MayBeWritten } if block.generation == 1),
        "{o:?}"
    );
    assert_eq!(
        claims(&out),
        ["M6: boot-control: selected mirror A (generation 1)"]
    );
    assert!(
        out.contains("boot-control: mirror A: decodes\nboot-control: mirror B: decodes\n"),
        "{out}"
    );
}

/// R6: generation, confirmation and tries are what the next boot gets.
#[test]
fn what_a_block_holds_survives_the_boot() {
    let mut r = holding(7);
    for _ in 0..3 {
        let (o, out) = leaves_it(&mut r, "kept");
        assert_eq!(
            o,
            Outcome::Selected {
                mirror: BcbMirror::A,
                only: false,
                block: lived_in(7),
                other: OtherCopy::MayBeWritten,
            },
            "{out}"
        );
    }
}

#[test]
fn the_higher_generation_is_selected_from_either_mirror() {
    for (newer, older, text) in [(A, B, said::SELECTED_A), (B, A, said::SELECTED_B)] {
        let mut r = Rig::blank();
        plant(&mut r, newer, &lived_in(8));
        plant(&mut r, older, &lived_in(3));
        let (o, out) = leaves_it(&mut r, text);
        assert!(
            matches!(o, Outcome::Selected { only: false, block, .. } if block.generation == 8),
            "{o:?}"
        );
        assert_eq!(claims(&out), [std::format!("{text} (generation 8)")]);
    }
}

/// R8 and the staged tier's claim: one damaged mirror, and the line names the one used. The damaged one stays damaged.
#[test]
fn a_damaged_mirror_is_passed_over_by_name_and_not_rewritten() {
    for (hurt, mirror, text, other) in [
        (A, BcbMirror::B, said::ONLY_B, 'A'),
        (B, BcbMirror::A, said::ONLY_A, 'B'),
    ] {
        let mut r = holding(7);
        r.flip(hurt, COVERED);
        let (o, out) = leaves_it(&mut r, text);
        assert_eq!(
            o,
            Outcome::Selected {
                mirror,
                only: true,
                block: lived_in(7),
                // A damaged copy holds nothing to keep.
                other: OtherCopy::MayBeWritten,
            }
        );
        assert_eq!(claims(&out), [std::format!("{text} (generation 7)")]);
        let reason = std::format!("boot-control: mirror {other}: checksum mismatch\n");
        assert!(out.contains(&reason), "{out}");
    }
}

/// The control for the survival claim: with nothing usable, a new block is right -- and is not the old one.
#[test]
fn two_damaged_mirrors_are_replaced_by_a_new_block() {
    let mut r = holding(7);
    r.flip(A, COVERED);
    r.flip(B, COVERED);
    let (o, out) = boot(&mut r);
    assert!(
        matches!(o, Outcome::Created(b) if b.generation == 1),
        "{o:?}\n{out}"
    );
    assert_eq!(r.writes(), [A, B]);
    assert!(!out.contains("generation 7"), "{out}");
}

/// D3: another version is not nothing. Nor is a sector that was not read.
#[test]
fn nothing_is_written_over_what_was_not_understood_or_not_read() {
    type Case = (&'static str, fn(&mut Rig));
    let cases: [Case; 8] = [
        ("both of another version", |r| {
            another_version(r, A);
            another_version(r, B);
        }),
        ("another version beside a blank", |r| {
            another_version(r, A);
            r.disk.sectors[B as usize] = [0; SECTOR_BYTES];
        }),
        ("another version beside a damaged one", |r| {
            r.flip(A, COVERED);
            another_version(r, B);
        }),
        ("an unknown slot state", |r| {
            for lba in [A, B] {
                reseal_with(r, lba, 21, 9); // slot A's state
            }
        }),
        ("a confirmed value no writer produces", |r| {
            for lba in [A, B] {
                reseal_with(r, lba, 30, 2); // slot A's `confirmed`
            }
        }),
        ("more tries left than allowed", |r| {
            for lba in [A, B] {
                reseal_with(r, lba, 32, 4); // slot A's `remaining_tries`, of 3
            }
        }),
        ("neither sector readable", |r| r.disk.refuse_reads = true),
        ("one unreadable beside a blank", |r| {
            r.disk.sectors[A as usize] = [0; SECTOR_BYTES];
            r.disk.bad_sector = Some(B);
        }),
    ];
    for (what, hurt) in cases {
        let mut r = holding(7);
        hurt(&mut r);
        let (o, out) = leaves_it(&mut r, what);
        assert_eq!(o, Outcome::NotUsable, "{what}:\n{out}");
        assert_eq!(claims(&out), [said::NOT_USABLE], "{what}");
        assert!(out.contains("boot-control: mirror A: "), "{what}:\n{out}");
        assert!(out.contains("boot-control: mirror B: "), "{what}:\n{out}");
    }
}

#[test]
fn a_usable_mirror_beside_one_not_understood_is_selected_and_the_other_kept() {
    let mut r = holding(7);
    another_version(&mut r, B);
    let (o, out) = leaves_it(&mut r, "one foreign");
    assert!(
        matches!(
            o,
            Outcome::Selected {
                mirror: BcbMirror::A,
                only: true,
                other: OtherCopy::NotUnderstood,
                ..
            }
        ),
        "{o:?}"
    );
    assert!(
        out.contains("mirror B: version 4, which this reader does not implement\n"),
        "{out}"
    );
    let mut r = holding(7);
    r.disk.bad_sector = Some(A);
    let (o, out) = leaves_it(&mut r, "one unreadable");
    assert!(
        matches!(
            o,
            Outcome::Selected {
                mirror: BcbMirror::B,
                only: true,
                other: OtherCopy::NotRead,
                ..
            }
        ),
        "{o:?}"
    );
    assert!(out.contains("mirror A: the device refused the read\n"));
}

#[test]
fn a_write_that_fails_while_creating_is_reported_and_claims_nothing() {
    for n in 0..2 {
        let mut r = Rig::blank();
        r.disk.refuse_write = Some(n);
        let (o, out) = boot(&mut r);
        assert_eq!(o, Outcome::WriteFailed, "write {n}: {out}");
        assert_eq!(r.writes().len(), n + 1, "nothing follows the failure");
        assert!(claims(&out).is_empty(), "{out}");
    }
}

/// D4: the permit exists for the one answer that says there is nothing to keep.
#[test]
fn a_create_permit_exists_only_for_none_valid() {
    use BcbSectorFault::{Undecodable, Unreadable};
    let damaged = Undecodable(BcbFault::Damaged(BcbDamage::BadCrc));
    let foreign = Undecodable(BcbFault::Foreign(BcbForeign::Version { found: 4 }));
    assert!(
        CreatePermit::from_selection(&BcbDiskSelection::NoneValid {
            a: BcbDamage::BadMagic,
            b: BcbDamage::BadCrc
        })
        .is_some()
    );
    let block = lived_in(1);
    for mirror in [BcbMirror::A, BcbMirror::B] {
        let refused = [
            BcbDiskSelection::BothDecoded { mirror, block },
            BcbDiskSelection::OnlyDecoded {
                mirror,
                block,
                other: damaged,
            },
        ];
        for s in refused {
            assert!(CreatePermit::from_selection(&s).is_none(), "{s:?}");
        }
    }
    for a in [damaged, foreign, Unreadable] {
        for b in [damaged, foreign, Unreadable] {
            let s = BcbDiskSelection::Unusable { a, b };
            assert!(CreatePermit::from_selection(&s).is_none(), "{s:?}");
        }
    }
}

/// R7/D2 across both services, on every way the region can be found: what `bootctl` ends up deciding with is the block on the
/// disk -- this boot's try consumed and nothing else changed -- or nothing.
#[test]
fn bootctl_decides_with_the_block_on_the_disk_or_with_none() {
    use fjell_bootctl::{NoBlock, Owner};
    type Case = (&'static str, fn(&mut Rig), Option<u64>);
    let cases: [Case; 6] = [
        ("both mirrors", |_| {}, Some(7)),
        ("only B", |r| r.flip(A, COVERED), Some(7)),
        ("only A", |r| r.flip(B, COVERED), Some(7)),
        (
            "nothing to keep",
            |r| {
                r.flip(A, COVERED);
                r.flip(B, COVERED);
            },
            Some(1),
        ),
        (
            "another version",
            |r| {
                another_version(r, A);
                another_version(r, B);
            },
            None,
        ),
        ("unreadable", |r| r.disk.refuse_reads = true, None),
    ];
    for (what, hurt, generation) in cases {
        let mut r = holding(7);
        hurt(&mut r);
        let (outcome, mut out) = boot(&mut r);
        let told = handover(&outcome).expect("a boot that wrote or read says something");
        let mut owner = Owner::new();
        let accepted = tell(
            |tag, words| {
                Some(owner.handover(fjell_abi::service::ImageId::INIT.0, tag, words, &mut out))
            },
            &told,
        );
        assert!(accepted, "{what}:\n{out}");
        match generation {
            Some(generation) => {
                let sector = if what == "only B" { B } else { A };
                let mut disk = BootControlBlock::decode(&r.disk.sectors[sector as usize])
                    .expect("the mirror the boot used");
                assert_eq!(disk.generation, generation, "{what}");
                disk.begin_boot().unwrap();
                assert_eq!(owner.block(), Ok(&mut disk), "{what}:\n{out}");
            }
            None => assert_eq!(
                owner.block(),
                Err(NoBlock::NoUsableMirror),
                "{what}:\n{out}"
            ),
        }
    }
}

#[test]
fn a_failed_write_tells_bootctl_nothing() {
    assert_eq!(handover(&Outcome::WriteFailed), None);
}

#[test]
fn a_reply_that_is_not_acceptance_is_not_taken_for_it() {
    for reply in [
        Some(0),
        Some(tags::REFUSED),
        Some(tags::BOOT_HANDOVER_REFUSED),
        Some(tags::BOOT_HANDOVER_ACK),
        // No answer at all: the call failed. It is not a label, and it is not acceptance.
        None,
    ] {
        assert!(
            !tell(|_, _| reply, &BootHandover::NoUsableMirror),
            "{reply:?}"
        );
    }
    // The control: the one label that is acceptance is taken for it.
    assert!(tell(
        |_, _| Some(tags::BOOT_HANDOVER_ACCEPTED),
        &BootHandover::NoUsableMirror
    ));
}

/// **The permit has one way in.** What the test above cannot see is a second constructor beside it, so this reads the module's source:
/// the field is private, and the value is made in `from_selection` and nowhere else.
#[test]
fn the_create_permit_is_made_in_one_place() {
    let source = include_str!("../boot_control.rs");
    let code: String = source
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(code.matches("pub struct CreatePermit(());").count(), 1);
    // The declaration, and the one construction.
    assert_eq!(code.matches("CreatePermit(").count(), 2, "{code}");
    assert_eq!(code.matches("then_some(CreatePermit(()))").count(), 1);
    assert!(!code.contains("Self("), "a constructor spelled `Self(..)`");
    // `from_selection` is the only function that returns one.
    assert_eq!(code.matches("-> Option<Self>").count(), 1);
    assert!(!code.contains("-> Self") && !code.contains("-> CreatePermit"));
}

/// R8: no outcome's text can satisfy an assertion of another's.
#[test]
fn no_outcome_text_contains_another() {
    for (i, a) in ALL_SAID.iter().enumerate() {
        for (j, b) in ALL_SAID.iter().enumerate() {
            assert!(i == j || !a.contains(b), "`{a}` contains `{b}`");
        }
        assert!(!a.contains("valid"), "`{a}`");
        assert!(
            a.len() + " (generation 18446744073709551615)".len() < 160,
            "{a}"
        );
    }
}

/// **RFC-0.57-005 Amendment 1, criterion 7 (E-176): a copy the boot did not understand or could not read is not written over -- by `init`,
/// and not by `bootctl` either.** `init` keeps its own half of this above; what `bootctl` does with the other half of the pair, when the good
/// one has been handed over and its neighbour has not, is this test's: the boot, the handover and `bootctl`'s write-backs -- the try consumed
/// at the handover, and a confirmation -- over one disk, **through the real `storaged` and its policy for each of them**. Each half passes alone
/// (`init` writes nothing; `bootctl` writes what it is told to), and the overwrite is in neither.
///
/// The control is the case that is *not* kept: a **damaged** other copy is nothing to keep, is written, and ends equal to its neighbour -- so
/// the test can see a write.
#[test]
fn a_copy_not_understood_or_not_read_is_byte_for_byte_what_it_was_after_the_whole_boot() {
    use fjell_abi::service::ImageId;
    use fjell_bootctl::Owner;
    use fjell_storaged::sender_identity;
    type Hurt = fn(&mut Rig);
    // (what is wrong with the odd copy, how it is made so, whether it is meant to survive untouched)
    let cases: [(&str, Hurt, bool); 5] = [
        (
            "mirror A of another version",
            |r| another_version(r, A),
            true,
        ),
        (
            "mirror B of another version",
            |r| another_version(r, B),
            true,
        ),
        ("mirror A unreadable", |r| r.disk.bad_sector = Some(A), true),
        ("mirror B unreadable", |r| r.disk.bad_sector = Some(B), true),
        // The control: damaged is nothing to keep.
        (
            "mirror B damaged (the control: written)",
            |r| r.flip(B, COVERED),
            false,
        ),
    ];
    let mut failures: Vec<String> = Vec::new();
    for (what, hurt, kept) in cases {
        let mut r = holding(7);
        hurt(&mut r);
        let before = (r.disk.sectors[A as usize], r.disk.sectors[B as usize]);
        let (outcome, mut out) = boot(&mut r);
        let told = handover(&outcome).expect("a boot that read says something");
        let mut owner = Owner::new();
        assert!(
            tell(
                |tag, words| Some(owner.handover(ImageId::INIT.0, tag, words, &mut out)),
                &told
            ),
            "{what}:\n{out}"
        );
        // `bootctl`'s side of the boot: the try consumed is written back, then a health report confirms the slot and that is written back.
        let session = &mut r.session;
        let disk = &mut r.disk;
        let mut call = |label: u16, w: [usize; 4]| {
            let reply = session.handle(
                sender_identity(ImageId::BOOTCTL, 2),
                (label, w[0], w[1], w[2], w[3]),
                disk,
            );
            Some((reply.tag, reply.words))
        };
        owner.settle(&mut call, &mut out);
        owner.decide(true, &mut call, &mut out);
        let after = (r.disk.sectors[A as usize], r.disk.sectors[B as usize]);
        if kept && after != before {
            let (a, b) = (after.0 != before.0, after.1 != before.1);
            failures.push(std::format!(
                "{what}: sector A changed: {a}; sector B changed: {b}. Something was written over a copy that was not understood or not read."
            ));
        }
        if kept {
            // ...and it says so, naming the mirror and **the reason that applies** (D7), once for each write-back it declined (the try
            // consumed, the confirmation).
            let (mirror, reason, not_reason) = if what.contains("unreadable") {
                (
                    if what.contains("mirror A") { 'A' } else { 'B' },
                    "could not be read",
                    "was not understood",
                )
            } else {
                (
                    if what.contains("mirror A") { 'A' } else { 'B' },
                    "was not understood",
                    "could not be read",
                )
            };
            let said = std::format!(
                "bootctl: boot-control NOT written back: mirror {mirror} {reason}, so neither mirror is written"
            );
            assert_eq!(out.matches(said.as_str()).count(), 2, "{what}:\n{out}");
            assert!(
                !out.contains(not_reason),
                "{what}: the other reason is not said:\n{out}"
            );
        }
        if !kept {
            assert_eq!(after.0, after.1, "{what}: the pair is whole again:\n{out}");
            assert_ne!(after, before, "{what}: the write was seen:\n{out}");
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} cases:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

// ── The line that ends M6 (RFC-0.57-002 Amendment 8, criterion 28) ──────────────────────────────────────────────

#[test]
fn the_end_of_m6_says_that_boot_control_was_handed_over_only_when_bootctl_accepted_it() {
    assert_eq!(reached(true), said::REACHED);
    assert_eq!(reached(false), said::REACHED_NOT_HANDED_OVER);
    assert!(!said::REACHED_NOT_HANDED_OVER.contains(said::REACHED));
    assert!(!said::REACHED.contains(said::REACHED_NOT_HANDED_OVER));
    assert!(said::REACHED_NOT_HANDED_OVER.contains("did NOT accept"));
}

#[test]
fn the_end_of_m6_claims_no_upgrade_foundation() {
    for line in [said::REACHED, said::REACHED_NOT_HANDED_OVER] {
        let l = line.to_ascii_lowercase();
        assert!(!l.contains("upgrade"), "{line}");
        assert!(!l.contains("foundation"), "{line}");
        assert!(!l.contains("ready"), "{line}");
    }
}
