//! **A change to the block reaches the disk** (RFC-0.55-003 R3, D3, D4, D6, D7).
//!
//! `bootctl` composes the whole block, raises its generation, seals it, and writes **mirror A, then mirror B**, both at the new generation,
//! through the one capability it holds on `storaged` -- which refuses every sector but these two (D1). `storaged` learns nothing of the
//! block's format (D6): this is the only place that does.
//!
//! **The order is the safety argument, not a preference** (D7). An interruption after A leaves A at *N* and B at *N-1*: selection takes the
//! higher, which is the completed one. An interruption *during* A leaves A with a bad checksum -- damaged -- and B valid at *N-1*, so the
//! previous block survives intact and the next boot selects it. Written the other way, an interruption during B would damage the mirror
//! that tie-breaks, and one after B would leave the pair in the order selection's own tie-break assumes it is not.
//!
//! **The generation is raised on every write** (D4), because a torn pair is resolvable *only* by generation: a write-back that left it equal
//! would make an interrupted write indistinguishable from a healthy pair.
use core::fmt::Write;
use fjell_service_api::storaged::{WriteFault, write_sector};
use fjell_store_format::{LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START};
use fjell_upgrade_format::{BCB_BYTES, BcbMirror, BootControlBlock, GenerationExhausted};

/// Bytes in a sector.
const SECTOR_BYTES: usize = 512;

/// The two mirrors, **in the order they are written**. The one definition of both which sector each is and which goes first.
pub const WRITE_ORDER: [(BcbMirror, u64); 2] = [
    (BcbMirror::A, LBA_BOOT_CTL_A_START),
    (BcbMirror::B, LBA_BOOT_CTL_B_START),
];

/// Why a write-back stopped, and what it left on the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteBackFault {
    /// The generation could not be raised. Nothing was written.
    Exhausted,
    /// Writing this mirror failed. A mirror written before it holds the new block; this one and the one after it hold what they held, or -- if
    /// the write was torn -- a block that fails its checksum, which selection reads as *damaged*.
    Mirror(BcbMirror, WriteFault),
}

impl From<GenerationExhausted> for WriteBackFault {
    fn from(_: GenerationExhausted) -> Self {
        WriteBackFault::Exhausted
    }
}

/// Write `block` to disk: raise its generation, seal it, write A and then B through `call` (one call to `storaged`).
///
/// **The block in memory is the new one whatever happens after**: it is what `bootctl` decided, and a failed write does not un-decide it.
/// A later write-back raises the generation again, so a mirror left behind is always overtaken, never equalled.
pub fn write_back(
    block: &mut BootControlBlock,
    call: &mut dyn FnMut(usize, [usize; 4]) -> Option<(usize, [usize; 4])>,
) -> Result<(), WriteBackFault> {
    block.raise_generation()?;
    block.seal();
    let bytes = block.encode();
    let mut sector = [0u8; SECTOR_BYTES];
    sector[..BCB_BYTES].copy_from_slice(&bytes);
    for (mirror, lba) in WRITE_ORDER {
        write_sector(call, lba, &sector).map_err(|fault| WriteBackFault::Mirror(mirror, fault))?;
    }
    Ok(())
}

/// [`write_back`], and what it did said on the console. Returns whether both mirrors now hold the block.
pub fn persist(
    block: &mut BootControlBlock,
    call: &mut dyn FnMut(usize, [usize; 4]) -> Option<(usize, [usize; 4])>,
    out: &mut dyn Write,
) -> bool {
    match write_back(block, call) {
        Ok(()) => {
            let _ = writeln!(
                out,
                "bootctl: boot-control written back: generation {}, mirror A then mirror B",
                block.generation
            );
            true
        }
        Err(WriteBackFault::Exhausted) => {
            let _ = writeln!(
                out,
                "bootctl: boot-control write-back refused: the generation cannot be raised; nothing written"
            );
            false
        }
        Err(WriteBackFault::Mirror(mirror, fault)) => {
            let _ = writeln!(
                out,
                "bootctl: boot-control write-back FAILED at mirror {mirror:?} ({fault:?}); the next boot selects what the disk holds"
            );
            false
        }
    }
}
