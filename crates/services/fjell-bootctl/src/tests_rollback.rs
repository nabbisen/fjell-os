//! RFC-0.57-005 Amendment 2, D6 (E-177): **the machine resets for a rollback only when the rollback is on the disk.**
//!
//! A node that has booted a candidate which then fails its health check decides a rollback. If that decision cannot be recorded -- the other
//! copy is not to be written (D4), or the disk refuses every write -- the next boot starts the same candidate, decides the same rollback, and
//! resets again: for ever. These tests run **several boots in a row** over one disk, through the real `storaged`, because one boot cannot show a
//! loop; each boot is `init`'s selection from the disk, handed over, the try consumed and written back, and the health report.

use super::*;
use crate::tests_write_back::{Disk, Service};
use fjell_upgrade_format::{BcbDiskSelection, OtherCopy, SlotId, SlotState};
use std::string::String;

/// A node that booted a candidate: slot B was staged and is active, slot A is the last confirmed one.
fn candidate() -> BootControlBlock {
    let mut b = BootControlBlock::new(1);
    b.set_candidate(SlotId::B, 2).unwrap();
    assert_eq!(b.reboot(), Ok(SlotId::B));
    b.seal();
    b
}

/// Whether what `decide` said is a request to reset the machine.
fn reset_asked(decision: &Decision) -> bool {
    matches!(decision, Decision::RollBack)
}

/// What `init` hands over for `disk`, with `other` as what it found the other mirror to be. (A disk that cannot be read is handed over as the
/// block it holds; the fact about the neighbour is the whole point, and `init`'s own tests hold how it is reached.)
fn handover_for(disk: &Disk, other: OtherCopy) -> BootHandover {
    match disk.selection() {
        BcbDiskSelection::BothDecoded { mirror, block }
        | BcbDiskSelection::OnlyDecoded { mirror, block, .. } => BootHandover::Selected {
            mirror,
            block,
            other,
        },
        other => panic!("a usable copy was expected, not {other:?}"),
    }
}

/// One boot, to the health report: the handover, the try consumed and written back, then a failing health report. Returns the owner, what
/// `decide` said, and what was said.
fn boot_and_fail(disk: &mut Disk, other: OtherCopy) -> (Owner, Decision, String) {
    let mut svc = Service::new();
    let mut owner = Owner::new();
    let (bytes, n) = handover_for(disk, other).encode();
    let (reply, mut out) = crate::tests::send_bytes(&mut owner, ImageId::INIT.0, &bytes[..n]);
    assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
    let mut call = svc.call(disk, ImageId::BOOTCTL);
    owner.settle(&mut call, &mut out);
    let decision = owner.decide(false, &mut call, &mut out);
    drop(call);
    (owner, decision, out)
}

/// **Criterion 9, three ways the rollback cannot be recorded.** Six boots over a disk that holds a failing candidate: no boot asks for a
/// reset, and the slot `bootctl` answers about is the one that is running -- the candidate, marked failed -- not the slot it would have rolled
/// back to.
#[test]
fn a_rollback_that_cannot_be_recorded_does_not_reset_the_machine() {
    type Arrange = fn(&mut Disk);
    let cases: [(&str, OtherCopy, Arrange); 3] = [
        ("a copy not understood", OtherCopy::NotUnderstood, |_| {}),
        ("a copy not read", OtherCopy::NotRead, |_| {}),
        (
            "a disk that refuses every write",
            OtherCopy::MayBeWritten,
            |d| d.refuse_all = true,
        ),
    ];
    let mut failures: std::vec::Vec<String> = std::vec::Vec::new();
    for (what, other, arrange) in cases {
        let mut disk = Disk::seeded(&candidate());
        arrange(&mut disk);
        let mut resets = 0;
        let mut wrong_slot = 0;
        for _ in 1..=6 {
            let (mut owner, decision, _) = boot_and_fail(&mut disk, other);
            resets += usize::from(reset_asked(&decision));
            let block = owner.block().expect("told");
            wrong_slot += usize::from(
                block.active() != Ok(SlotId::B) || block.slot(SlotId::B).state != SlotState::Failed,
            );
        }
        if resets > 0 || wrong_slot > 0 {
            failures.push(std::format!(
                "{what}: over 6 boots the machine was asked to reset {resets} times (the next boot starts the same candidate), and the slot answered about was not the running candidate {wrong_slot} times"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **Criterion 9, the other half: one completed write is enough.** The first write completes and the second is refused; the machine resets, and
/// the next boot selects the rollback and runs the last confirmed slot. Both completed: the same.
#[test]
fn a_rollback_that_reached_the_disk_resets_and_the_next_boot_runs_the_last_confirmed_slot() {
    // The writes of boot 1: the try consumed (two writes), then the rollback (two). Refusing the fourth leaves the rollback's first write done.
    for (what, fail) in [
        ("both writes completed", None),
        ("the first completed, the second refused", Some(3)),
    ] {
        let mut disk = Disk::seeded(&candidate());
        disk.fail = fail;
        let (_, decision, out) = boot_and_fail(&mut disk, OtherCopy::MayBeWritten);
        assert!(reset_asked(&decision), "{what}:\n{out}");
        disk.fail = None;
        let mut owner = Owner::new();
        let (bytes, n) = handover_for(&disk, OtherCopy::MayBeWritten).encode();
        let (reply, out) = crate::tests::send_bytes(&mut owner, ImageId::INIT.0, &bytes[..n]);
        assert_eq!(reply, tags::BOOT_HANDOVER_ACCEPTED, "{out}");
        let block = owner.block().expect("told");
        assert_eq!(
            block.active(),
            Ok(SlotId::A),
            "{what}: the last confirmed slot"
        );
        assert_eq!(block.slot(SlotId::B).state, SlotState::Failed, "{what}");
    }
}

/// **The decision names why, and says it.** A rollback that could not be recorded is answered by the reason, and the console has the line that
/// says the health check failed and that nothing was reset -- the line `main` does not have to compose, because a host test can see it. The
/// reason is the one that applies: not understood, not read, or the write that failed.
#[test]
fn a_rollback_that_could_not_be_recorded_says_why_and_says_it_is_not_resetting() {
    use crate::write_back::{NotWritten, Unwritable};
    use fjell_service_api::storaged::WriteFault;
    use fjell_upgrade_format::BcbMirror::B;
    for (other, why, said) in [
        (
            OtherCopy::NotUnderstood,
            Unwritable::NotUnderstood,
            "mirror B was not understood, so neither mirror is written",
        ),
        (
            OtherCopy::NotRead,
            Unwritable::NotRead,
            "mirror B could not be read, so neither mirror is written",
        ),
    ] {
        let mut disk = Disk::seeded(&candidate());
        let (_, decision, out) = boot_and_fail(&mut disk, other);
        assert_eq!(
            decision,
            Decision::RollBackNotRecorded(NotWritten::Withheld { kept: B, why })
        );
        assert!(
            out.contains(&std::format!(
                "health FAILED; the rollback could not be recorded ({said}), so the machine is not reset"
            )),
            "{out}"
        );
        // The other reason's words are not on the console.
        let wrong = if why == Unwritable::NotRead {
            "was not understood"
        } else {
            "could not be read"
        };
        assert!(!out.contains(wrong), "{out}");
    }
    let mut disk = Disk::seeded(&candidate());
    disk.refuse_all = true;
    let (_, decision, out) = boot_and_fail(&mut disk, OtherCopy::MayBeWritten);
    assert_eq!(
        decision,
        Decision::RollBackNotRecorded(NotWritten::Failed(B, WriteFault::Device))
    );
    assert!(
        out.contains("the write to mirror B failed (Device)"),
        "{out}"
    );
}

/// **A generation once raised stays raised.** The rollback's first write is refused *and lands late*: the disk holds a block at the generation the
/// write-back raised. The block `bootctl` keeps is the running candidate, but at that generation, so the next write-back is above what landed and
/// overtakes it, rather than equalling it.
#[test]
fn a_refused_write_that_lands_late_is_overtaken_by_the_next_write_back() {
    use crate::tests_interruptions::number;
    let mut disk = Disk::seeded(&candidate());
    // The try consumed takes writes 0 and 1; the rollback's first write is 2.
    disk.late = Some(2);
    let (mut owner, decision, out) = boot_and_fail(&mut disk, OtherCopy::MayBeWritten);
    assert!(!reset_asked(&decision), "{out}");
    let landed = match disk.selection() {
        BcbDiskSelection::BothDecoded { block, .. }
        | BcbDiskSelection::OnlyDecoded { block, .. } => number(block.generation),
        other => panic!("{other:?}"),
    };
    let held = number(owner.block().expect("told").generation);
    assert_eq!(
        held, landed,
        "the generation raised for the refused write is kept"
    );
    assert_eq!(
        owner.block().unwrap().active(),
        Ok(SlotId::B),
        "still the candidate"
    );
    // The next write-back, from the running candidate, is above what landed.
    let mut svc = Service::new();
    let mut out = String::new();
    owner.persist(&mut svc.call(&mut disk, ImageId::BOOTCTL), &mut out);
    match disk.selection() {
        BcbDiskSelection::BothDecoded { block, .. } => {
            assert_eq!(number(block.generation), landed + 1)
        }
        other => panic!("{other:?}"),
    }
}
