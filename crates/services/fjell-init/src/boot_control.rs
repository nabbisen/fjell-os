//! **The boot reads the boot-control block before it writes any of it** (RFC-0.55-001 D4-D6, E-157).
//!
//! What two sectors mean is [`fjell_upgrade_format::select_bcb_sectors`]'s to say and is not repeated here, and what was found is
//! said in the words of its [`report`](BcbDiskSelection::report). This module reads the two mirrors, hands them over, and is the one
//! place that writes a block, which cannot be entered without that answer's permission.
//!
//! | the selection | what the boot does |
//! |---|---|
//! | `NoneValid` -- both sectors read, neither holding anything to keep | writes a new block to **both** mirrors |
//! | `BothDecoded`, `OnlyDecoded` | **writes nothing of the region's.** A damaged other mirror stays as it was found |
//! | `Unusable` -- no block, and a mirror that was not read or is of a format this reader lacks | **writes nothing**, says so, and the boot goes on |
//!
//! What was found then goes to `bootctl` ([`handover`], [`tell`]; R7), which decides about slots and cannot read a disk.
//!
//! **What this does not do:** nothing here carries a change to the block back to disk. That is `bootctl`'s: a try consumed or a slot
//! confirmed after this point is written back by it (`fjell-bootctl`'s `write_back`, RFC-0.55-003; RFC-0.57-005).

use crate::store_boot::{Storaged, read_sector, write_sector};
use core::fmt::Write;
use fjell_service_api::chunked::send_with;
use fjell_service_api::tags;
use fjell_store_format::{LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START, SECTOR_BYTES};
use fjell_upgrade_format::{
    BcbDiskSelection, BcbMirror, BootControlBlock, BootHandover, OtherCopy, select_bcb_sectors,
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
        /// What the other mirror was, to anything that would write it (RFC-0.57-005 D5): `bootctl` does not read the disk.
        other: OtherCopy,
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
    /// The end of M6, when `bootctl` accepted what the boot found.
    pub const REACHED: &str =
        "M6: reached; the store was read and boot control was handed over to bootctl";
    /// The end of M6, when it did not. Neither contains the other, so a tier that waits for [`REACHED`] cannot be satisfied by this one.
    pub const REACHED_NOT_HANDED_OVER: &str =
        "M6: the store was read; bootctl did NOT accept boot control";
}

/// The line `init` prints when the M6 section is done (RFC-0.57-007 D9; Amendment 8, criterion 28): **how far the boot got, and what `init` knows** -- the
/// store was read (or formatted, after it was read), and `bootctl` was told what the boot found. It used to say *persistent store and upgrade
/// foundation ready*, which said that something existed that does not. If `bootctl` did not accept, the line does not say that it did, and says what
/// did not happen: a person and `boot-loop` can tell the two apart.
pub fn reached(bootctl_accepted: bool) -> &'static str {
    if bootctl_accepted {
        said::REACHED
    } else {
        said::REACHED_NOT_HANDED_OVER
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
    // What was found, before anything is done about it: the operator's only account of a damaged mirror.
    let _ = selection.report(out);
    if let Some(permit) = CreatePermit::from_selection(&selection) {
        return create(s, permit, out);
    }
    let (mirror, only, block, other) = match selection {
        // Both decoded: the other is a whole block, older or equal, and is written over by the next write-back.
        BcbDiskSelection::BothDecoded { mirror, block } => {
            (mirror, false, block, OtherCopy::MayBeWritten)
        }
        BcbDiskSelection::OnlyDecoded {
            mirror,
            block,
            other,
        } => (mirror, true, block, other.other_copy()),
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
        other,
    }
}

/// What `bootctl` is to be told of `outcome` (R7, A1-1). `None` after a failed write: nothing true can be said of the region, and
/// `bootctl`, told nothing, gives no answer.
pub fn handover(outcome: &Outcome) -> Option<BootHandover> {
    match *outcome {
        Outcome::Created(block) => Some(BootHandover::Created(block)),
        Outcome::Selected {
            mirror,
            block,
            other,
            ..
        } => Some(BootHandover::Selected {
            mirror,
            block,
            other,
        }),
        Outcome::NotUsable => Some(BootHandover::NoUsableMirror),
        Outcome::WriteFailed => None,
    }
}

/// Tell `bootctl`, over `call`: one four-word call to it, returning its reply tag (`None` when the call failed and nobody answered). True if it accepted.
pub fn tell(call: impl FnMut(u16, [usize; 4]) -> Option<u16>, told: &BootHandover) -> bool {
    let (bytes, n) = told.encode();
    send_with(
        call,
        tags::BOOT_HANDOVER_BEGIN,
        tags::BOOT_HANDOVER_CHUNK,
        tags::BOOT_HANDOVER_COMMIT,
        &bytes[..n],
    ) == Some(tags::BOOT_HANDOVER_ACCEPTED)
}

#[cfg(test)]
mod tests;
