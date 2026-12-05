//! **The boot reads the boot-control block before it writes any of it** (RFC-0.55-001 D4-D6, E-157).
//!
//! What two sectors mean is [`fjell_upgrade_format::select_bcb_sectors`]'s to say and is not repeated here. This module reads the
//! two mirrors, hands them over, and is the one place that writes a block, which cannot be entered without that answer's permission.
//!
//! | the selection | what the boot does |
//! |---|---|
//! | `NoneValid` -- both sectors read, neither holding anything to keep | writes a new block to **both** mirrors |
//! | `BothDecoded`, `OnlyDecoded` | **writes nothing of the region's.** A damaged other mirror stays as it was found |
//! | `Unusable` -- no block, and a mirror that was not read or is of a format this reader lacks | **writes nothing**, says so, and the boot goes on |
//!
//! What was found then goes to `bootctl` ([`handover`], [`tell`]; R7), which decides about slots and cannot read a disk.
//!
//! **What this does not do:** nothing here carries a change to the block back to disk. A try consumed or a slot confirmed after this
//! point is not in the next boot's block.

use crate::store_boot::{Storaged, read_sector, write_sector};
use core::fmt::Write;
use fjell_service_api::chunked::send_with;
use fjell_service_api::tags;
use fjell_store_format::{LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START, SECTOR_BYTES};
use fjell_upgrade_format::{
    BcbDamage, BcbDiskSelection, BcbFault, BcbForeign, BcbMirror, BcbSectorFault, BootControlBlock,
    BootHandover, select_bcb_sectors,
};

/// The generation of a new block, and of the image its slot A holds.
const FIRST_GENERATION: u64 = 1;

/// Permission to write a new block over what is in the region. It can be made in one way: from a selection that says **neither mirror
/// holds anything to keep** (D4). No blankness test exists here.
pub struct CreatePermit(());

impl CreatePermit {
    pub fn from_selection(s: &BcbDiskSelection) -> Option<Self> {
        matches!(s, BcbDiskSelection::NoneValid { .. }).then_some(CreatePermit(()))
    }
}

/// How the boot left the region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// Neither mirror was usable, and this block is now in both.
    Created(BootControlBlock),
    /// A block was read and is the one to use. Nothing was written.
    Selected {
        mirror: BcbMirror,
        /// The other mirror gave no block.
        only: bool,
        block: BootControlBlock,
    },
    /// No block to use, and none written.
    NotUsable,
    /// Creating started and a write failed.
    WriteFailed,
}

/// What the console says the boot did (D6, R8): **one text per outcome**, none contained in another, so a boot that wrote a block
/// cannot satisfy an assertion that it read one. The block's generation follows each text that has a block, as `(generation N)`.
pub mod said {
    pub const CREATED: &str = "M6: boot-control: neither mirror was usable; new block written";
    pub const SELECTED_A: &str = "M6: boot-control: selected mirror A";
    pub const SELECTED_B: &str = "M6: boot-control: selected mirror B";
    pub const ONLY_A: &str = "M6: boot-control: only mirror A was usable; selected it";
    pub const ONLY_B: &str = "M6: boot-control: only mirror B was usable; selected it";
    pub const NOT_USABLE: &str = "M6: boot-control: NO usable mirror; nothing written";
}

/// Why a mirror gave no block, in words.
fn why(fault: BcbSectorFault, out: &mut dyn Write) -> core::fmt::Result {
    use BcbForeign::{Confirmed, SlotId, SlotState, Tries, Version};
    match fault {
        BcbSectorFault::Unreadable => write!(out, "the device refused the read"),
        BcbSectorFault::Undecodable(BcbFault::Damaged(d)) => damage(d, out),
        BcbSectorFault::Undecodable(BcbFault::Foreign(Version { found })) => {
            write!(out, "version {found}, which this reader does not implement")
        }
        BcbSectorFault::Undecodable(BcbFault::Foreign(SlotState { found })) => {
            write!(out, "slot state {found}, which this reader does not define")
        }
        BcbSectorFault::Undecodable(BcbFault::Foreign(SlotId { found })) => {
            write!(out, "slot {found}, which this reader does not define")
        }
        BcbSectorFault::Undecodable(BcbFault::Foreign(Confirmed { found })) => {
            write!(
                out,
                "confirmed value {found}, which this version does not write"
            )
        }
        BcbSectorFault::Undecodable(BcbFault::Foreign(Tries { remaining, allowed })) => {
            write!(
                out,
                "{remaining} tries left of {allowed} allowed, which this version does not write"
            )
        }
    }
}

fn damage(d: BcbDamage, out: &mut dyn Write) -> core::fmt::Result {
    out.write_str(match d {
        BcbDamage::Short => "too short to be a block",
        BcbDamage::BadMagic => "no boot-control magic",
        BcbDamage::BadCrc => "checksum mismatch",
    })
}

/// What was found, one line for each mirror that gave no block: the operator's only account of a damaged one, said before anything is
/// done about it.
fn report(s: &BcbDiskSelection, out: &mut dyn Write) -> core::fmt::Result {
    use BcbSectorFault::Undecodable;
    let mut line = |mirror: char, fault: BcbSectorFault| {
        write!(out, "boot-control: mirror {mirror}: ")?;
        why(fault, out)?;
        writeln!(out)
    };
    match *s {
        BcbDiskSelection::BothDecoded { .. } => Ok(()),
        BcbDiskSelection::OnlyDecoded { mirror, other, .. } => match mirror {
            BcbMirror::A => line('B', other),
            BcbMirror::B => line('A', other),
        },
        BcbDiskSelection::NoneValid { a, b } => {
            line('A', Undecodable(BcbFault::Damaged(a)))?;
            line('B', Undecodable(BcbFault::Damaged(b)))
        }
        BcbDiskSelection::Unusable { a, b } => {
            line('A', a)?;
            line('B', b)
        }
    }
}

fn said_with(out: &mut dyn Write, text: &str, block: &BootControlBlock) {
    let _ = writeln!(out, "{text} (generation {})", block.generation);
}

/// Write a new block to both mirrors, A first.
fn create<S: Storaged>(s: &mut S, _permit: CreatePermit, out: &mut dyn Write) -> Outcome {
    let mut block = BootControlBlock::new(FIRST_GENERATION);
    block.seal();
    let bytes = block.encode(); // named fields, no padding (RFC-0.33-003 D5)
    let mut sector = [0u8; SECTOR_BYTES];
    sector[..bytes.len()].copy_from_slice(&bytes);
    for lba in [LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START] {
        if !write_sector(s, lba, &sector) {
            return Outcome::WriteFailed;
        }
    }
    // Said only once it is true.
    said_with(out, said::CREATED, &block);
    Outcome::Created(block)
}

/// Read both mirrors, say what was found, and write a block only if the selection permits.
pub fn boot_control<S: Storaged>(s: &mut S, out: &mut dyn Write) -> Outcome {
    let mut a = [0u8; SECTOR_BYTES];
    let mut b = [0u8; SECTOR_BYTES];
    let a = read_sector(s, LBA_BOOT_CTL_A_START, &mut a)
        .is_ok()
        .then_some(&a[..]);
    let b = read_sector(s, LBA_BOOT_CTL_B_START, &mut b)
        .is_ok()
        .then_some(&b[..]);
    let selection = select_bcb_sectors(a, b);
    let _ = report(&selection, out);
    if let Some(permit) = CreatePermit::from_selection(&selection) {
        return create(s, permit, out);
    }
    let (mirror, only, block) = match selection {
        BcbDiskSelection::BothDecoded { mirror, block } => (mirror, false, block),
        BcbDiskSelection::OnlyDecoded { mirror, block, .. } => (mirror, true, block),
        // `NoneValid` carries its permit and never reaches here; if that ever stops being true, writing nothing is the safe answer.
        BcbDiskSelection::NoneValid { .. } | BcbDiskSelection::Unusable { .. } => {
            let _ = writeln!(out, "{}", said::NOT_USABLE);
            return Outcome::NotUsable;
        }
    };
    let text = match (mirror, only) {
        (BcbMirror::A, false) => said::SELECTED_A,
        (BcbMirror::B, false) => said::SELECTED_B,
        (BcbMirror::A, true) => said::ONLY_A,
        (BcbMirror::B, true) => said::ONLY_B,
    };
    said_with(out, text, &block);
    Outcome::Selected {
        mirror,
        only,
        block,
    }
}

/// What `bootctl` is to be told of `outcome` (R7, A1-1). `None` after a failed write: nothing true can be said of the region, and
/// `bootctl`, told nothing, gives no answer.
pub fn handover(outcome: &Outcome) -> Option<BootHandover> {
    match *outcome {
        Outcome::Created(block) => Some(BootHandover::Created(block)),
        Outcome::Selected { mirror, block, .. } => Some(BootHandover::Selected { mirror, block }),
        Outcome::NotUsable => Some(BootHandover::NoUsableMirror),
        Outcome::WriteFailed => None,
    }
}

/// Tell `bootctl`, over `call`: one four-word call to it, returning its reply tag. True if it accepted.
pub fn tell(call: impl FnMut(usize, [usize; 4]) -> usize, told: &BootHandover) -> bool {
    let (bytes, n) = told.encode();
    send_with(
        call,
        tags::BOOT_HANDOVER_BEGIN,
        tags::BOOT_HANDOVER_CHUNK,
        tags::BOOT_HANDOVER_COMMIT,
        &bytes[..n],
    ) == tags::BOOT_HANDOVER_ACCEPTED
}

#[cfg(test)]
mod tests;
