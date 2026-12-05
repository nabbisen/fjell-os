//! **What two boot-control sectors held, in words** (RFC-0.55-002 B-D3, B-R2): the boot's own account, and the account of anything else
//! that reads them. There is one producer. It states what was read and what was selected, and nothing about what has been or should be
//! done.

use crate::{
    BcbDamage, BcbDiskSelection, BcbFault, BcbForeign, BcbMirror, BcbSectorFault, NO_CANDIDATE,
    SlotId, SlotInfo,
};
use core::fmt;

/// Why a mirror gave no block.
impl fmt::Display for BcbSectorFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use BcbForeign as F;
        match *self {
            BcbSectorFault::Unreadable => f.write_str("the device refused the read"),
            BcbSectorFault::Undecodable(BcbFault::Damaged(d)) => f.write_str(match d {
                BcbDamage::Short => "too short to be a block",
                BcbDamage::BadMagic => "no boot-control magic",
                BcbDamage::BadCrc => "checksum mismatch",
            }),
            BcbSectorFault::Undecodable(BcbFault::Foreign(why)) => match why {
                F::Version { found } => {
                    write!(f, "version {found}, which this reader does not implement")
                }
                F::SlotState { found } => {
                    write!(f, "slot state {found}, which this reader does not define")
                }
                F::SlotId { found } => {
                    write!(f, "slot {found}, which this reader does not define")
                }
                F::Confirmed { found } => write!(
                    f,
                    "confirmed value {found}, which this version does not write"
                ),
                F::Tries { remaining, allowed } => write!(
                    f,
                    "{remaining} tries left of {allowed} allowed, which this version does not write"
                ),
            },
        }
    }
}

/// The slot a block's byte names. `decode` refuses a block holding any other, so the last answer is for a block made some other way.
fn named(byte: u8) -> &'static str {
    match SlotId::from_u8(byte) {
        Some(SlotId::A) => "A",
        Some(SlotId::B) => "B",
        None if byte == NO_CANDIDATE => "none",
        None => "undefined",
    }
}

impl BcbDiskSelection {
    /// A line for each mirror, then the selection: the block selected, as it was read, or why there is none.
    pub fn report<W: fmt::Write + ?Sized>(&self, w: &mut W) -> fmt::Result {
        use BcbSectorFault::Undecodable;
        let (a, b) = match *self {
            BcbDiskSelection::BothDecoded { .. } => (None, None),
            BcbDiskSelection::OnlyDecoded { mirror, other, .. } => match mirror {
                BcbMirror::A => (None, Some(other)),
                BcbMirror::B => (Some(other), None),
            },
            BcbDiskSelection::NoneValid { a, b } => (
                Some(Undecodable(BcbFault::Damaged(a))),
                Some(Undecodable(BcbFault::Damaged(b))),
            ),
            BcbDiskSelection::Unusable { a, b } => (Some(a), Some(b)),
        };
        for (mirror, fault) in [("A", a), ("B", b)] {
            match fault {
                None => writeln!(w, "boot-control: mirror {mirror}: decodes")?,
                Some(fault) => writeln!(w, "boot-control: mirror {mirror}: {fault}")?,
            }
        }
        match *self {
            BcbDiskSelection::BothDecoded { mirror, block }
            | BcbDiskSelection::OnlyDecoded { mirror, block, .. } => {
                writeln!(
                    w,
                    "boot-control: selection: mirror {mirror:?}: generation {}, active slot {}, last confirmed slot {}, candidate slot {}",
                    block.generation,
                    named(block.active_slot),
                    named(block.last_confirmed_slot),
                    named(block.candidate_slot),
                )?;
                for (slot, info) in [("A", block.slot_a), ("B", block.slot_b)] {
                    slot_line(w, slot, &info)?;
                }
                Ok(())
            }
            BcbDiskSelection::NoneValid { .. } => writeln!(
                w,
                "boot-control: selection: none; neither mirror holds anything to keep, so a new block is permitted"
            ),
            BcbDiskSelection::Unusable { .. } => {
                writeln!(
                    w,
                    "boot-control: selection: none; a new block is NOT permitted"
                )
            }
        }
    }
}

/// **As read**: before a boot of it has spent a try.
fn slot_line<W: fmt::Write + ?Sized>(w: &mut W, slot: &str, info: &SlotInfo) -> fmt::Result {
    writeln!(
        w,
        "boot-control: slot {slot} as read: {:?}, confirmed {}, tries left {} of {}, image generation {}",
        info.state,
        if info.confirmed == 1 { "yes" } else { "no" },
        info.remaining_tries,
        info.tries_allowed,
        info.image_generation,
    )
}

#[cfg(test)]
mod tests {
    use crate::*;
    extern crate std;
    use std::string::String;

    fn said(s: BcbDiskSelection) -> String {
        let mut out = String::new();
        s.report(&mut out).expect("a String takes everything");
        out
    }

    fn sector(b: &BootControlBlock) -> [u8; BCB_BYTES] {
        b.encode()
    }

    fn block(generation: u64) -> BootControlBlock {
        let mut b = BootControlBlock::new(generation);
        b.slot_a.state = SlotState::Confirmed;
        b.slot_a.remaining_tries = 1;
        b.slot_b = SlotInfo {
            state: SlotState::Candidate,
            image_generation: 9,
            confirmed: 0,
            tries_allowed: 5,
            remaining_tries: 4,
        };
        b.candidate_slot = SlotId::B as u8;
        b.seal();
        b
    }

    #[test]
    fn a_selection_is_each_mirror_then_the_block_as_read() {
        let (a, b) = (sector(&block(6)), sector(&block(7)));
        assert_eq!(
            said(select_bcb_sectors(Some(&a), Some(&b))),
            "boot-control: mirror A: decodes\n\
             boot-control: mirror B: decodes\n\
             boot-control: selection: mirror B: generation 7, active slot A, last confirmed slot A, candidate slot B\n\
             boot-control: slot A as read: Confirmed, confirmed yes, tries left 1 of 3, image generation 7\n\
             boot-control: slot B as read: Candidate, confirmed no, tries left 4 of 5, image generation 9\n"
        );
        let blank = [0u8; BCB_BYTES];
        let only = said(select_bcb_sectors(Some(&blank), Some(&b)));
        assert!(
            only.starts_with(
                "boot-control: mirror A: no boot-control magic\n\
                 boot-control: mirror B: decodes\n\
                 boot-control: selection: mirror B: generation 7,"
            ),
            "{only}"
        );
    }

    #[test]
    fn no_selection_says_whether_a_new_block_is_permitted() {
        let blank = [0u8; BCB_BYTES];
        assert_eq!(
            said(select_bcb_sectors(Some(&blank), Some(&blank))),
            "boot-control: mirror A: no boot-control magic\n\
             boot-control: mirror B: no boot-control magic\n\
             boot-control: selection: none; neither mirror holds anything to keep, so a new block is permitted\n"
        );
        assert_eq!(
            said(select_bcb_sectors(None, Some(&blank))),
            "boot-control: mirror A: the device refused the read\n\
             boot-control: mirror B: no boot-control magic\n\
             boot-control: selection: none; a new block is NOT permitted\n"
        );
    }
}
