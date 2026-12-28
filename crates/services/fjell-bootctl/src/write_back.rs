//! **A change to the block reaches the disk** (RFC-0.55-003 R3, D3, D4, D6, D7; **RFC-0.57-005**, which replaced D7's order).
//!
//! `bootctl` composes the whole block, raises its generation, seals it, and writes it to **both mirrors, at the new generation**, through the one
//! capability it holds on `storaged` -- which refuses every sector but these two (D1). `storaged` learns nothing of the block's format (D6): this
//! is the only place that does.
//!
//! **The rule is one sentence: a write never goes over a copy the node might need.** It has two parts.
//!
//! **The order** (RFC-0.57-005 D1, D2). `bootctl` holds which mirror is the newest complete copy, in [`Copies`]: the one `init` selected, and after
//! that the one it last wrote completely. A write-back writes **the other mirror first**, and turns to the newest one only once that has been
//! written. So a write is never in flight over the only good copy, whichever way it is interrupted:
//!
//! | what happened | what the disk holds | newest afterwards |
//! |---|---|---|
//! | the first write failed or was torn | the newest mirror, intact; the other at its old block or damaged | unchanged |
//! | the first completed, the second failed or was torn | the other mirror at the new block; the newest mirror at its old one or damaged | the one just written |
//! | both completed | both hold the new block | the one written last |
//!
//! Selection takes the higher generation, so after an interruption the next boot reads the mirror that holds the most recent block that was whole.
//! The order the node used last time **is not what it uses next**: it is a function of what the disk holds, not a constant (D2; the previous
//! `WRITE_ORDER` was a constant, and two interrupted write-backs in a row could destroy both copies -- E-175).
//!
//! **A failed write may still have happened** (a timed-out request can reach the disk late). That does not change which mirror is newest, and the
//! rule tolerates it: the next write-back goes to the same mirror first again, and overtakes it.
//!
//! **What is not written** (D4, E-176). When the boot found the other mirror in a format this version does not implement, or could not read it,
//! [`Copies`] says so ([`OtherCopy::NotUnderstood`] or [`OtherCopy::NotRead`]) and **neither mirror is written**. The newest alone is not written either: with the other
//! unusable, that would be a write over the only good copy. The block is decided in memory, as every node did at 0.55, and each write-back says
//! so and names the mirror.
//!
//! **The generation is raised on every write** (D4 of RFC-0.55-003), because a torn pair is resolvable *only* by generation: a write-back that
//! left it equal would make an interrupted write indistinguishable from a healthy pair.
use core::fmt::Write;
use fjell_service_api::storaged::{WriteFault, write_sector};
use fjell_store_format::{LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START};
use fjell_upgrade_format::{
    BCB_BYTES, BcbMirror, BootControlBlock, GenerationExhausted, OtherCopy,
};

/// Bytes in a sector.
const SECTOR_BYTES: usize = 512;

/// The sector a mirror lives at: the one definition of which sector each is.
pub const fn lba(mirror: BcbMirror) -> u64 {
    match mirror {
        BcbMirror::A => LBA_BOOT_CTL_A_START,
        BcbMirror::B => LBA_BOOT_CTL_B_START,
    }
}

/// The other mirror.
pub const fn other_than(mirror: BcbMirror) -> BcbMirror {
    match mirror {
        BcbMirror::A => BcbMirror::B,
        BcbMirror::B => BcbMirror::A,
    }
}

/// **What `bootctl` knows of the two copies** (RFC-0.57-005 D2): which is the newest complete one, and whether the other may be written. They are
/// one value, held beside the block by [`Owner`](crate::Owner), so the order of a write cannot be a constant and cannot disagree with what the
/// disk was last known to hold. It changes only on a completed write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Copies {
    newest: BcbMirror,
    other: OtherCopy,
}

impl Copies {
    /// A pair `init` made: both mirrors hold the same block, so either is the newest. (A is named; the rule is the same for either.)
    pub const fn made() -> Self {
        Copies {
            newest: BcbMirror::A,
            other: OtherCopy::MayBeWritten,
        }
    }

    /// A block `init` read from `newest`, whose neighbour was `other`.
    pub const fn read_from(newest: BcbMirror, other: OtherCopy) -> Self {
        Copies { newest, other }
    }

    /// The mirror that holds the newest complete block.
    pub const fn newest(&self) -> BcbMirror {
        self.newest
    }

    /// Whether the other mirror may be written.
    pub const fn other(&self) -> OtherCopy {
        self.other
    }
}

/// **Why the other copy is not to be written** (RFC-0.57-005 D4, D7): the two cases of [`OtherCopy`] that are not [`OtherCopy::MayBeWritten`],
/// as a type of their own, so a reason for *not* writing cannot be the case that says it may. Its words are the console's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unwritable {
    /// The node's software is older than its disk.
    NotUnderstood,
    /// What the copy holds is not known; the disk may be failing.
    NotRead,
}

impl Unwritable {
    /// The reason, if `other` is not to be written.
    pub const fn of(other: OtherCopy) -> Option<Unwritable> {
        match other {
            OtherCopy::MayBeWritten => None,
            OtherCopy::NotUnderstood => Some(Unwritable::NotUnderstood),
            OtherCopy::NotRead => Some(Unwritable::NotRead),
        }
    }
}

impl core::fmt::Display for Unwritable {
    /// Follows the mirror's name: `mirror B <this>`.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Unwritable::NotUnderstood => "was not understood",
            Unwritable::NotRead => "could not be read",
        })
    }
}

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

/// What a write-back that did not fail did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    /// Both mirrors hold the block: `first` was written first, then the other.
    Both { first: BcbMirror },
    /// **Nothing was written, on purpose**: the boot found `kept` in a format this version does not implement, or could not read it (`why`),
    /// and a copy that was not understood or not read is not written over (D4). The block was not changed.
    Withheld { kept: BcbMirror, why: Unwritable },
}

/// Write `block` to disk: raise its generation, seal it, and write the mirror that is **not** the newest, then the newest, through `call` (one
/// call to `storaged`). `copies` is updated on each completed write and not on a failed one.
///
/// **The block in memory is the new one whatever happens after**: it is what `bootctl` decided, and a failed write does not un-decide it.
/// A later write-back raises the generation again, so a mirror left behind is always overtaken, never equalled.
pub fn write_back(
    block: &mut BootControlBlock,
    copies: &mut Copies,
    call: &mut dyn FnMut(usize, [usize; 4]) -> Option<(usize, [usize; 4])>,
) -> Result<Written, WriteBackFault> {
    let first = other_than(copies.newest);
    if let Some(why) = Unwritable::of(copies.other) {
        return Ok(Written::Withheld { kept: first, why });
    }
    block.raise_generation()?;
    block.seal();
    let bytes = block.encode();
    let mut sector = [0u8; SECTOR_BYTES];
    sector[..BCB_BYTES].copy_from_slice(&bytes);
    let second = copies.newest;
    // The other mirror first. If this fails the newest is untouched, and nothing changes.
    write_sector(call, lba(first), &sector)
        .map_err(|fault| WriteBackFault::Mirror(first, fault))?;
    copies.newest = first;
    // Then the one that was newest. If this fails, `first` holds the new block and is the newest.
    write_sector(call, lba(second), &sector)
        .map_err(|fault| WriteBackFault::Mirror(second, fault))?;
    copies.newest = second;
    Ok(Written::Both { first })
}

/// What a write-back left on the disk, for a caller that must decide what to do next (RFC-0.57-005 D6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Persisted {
    /// Both mirrors hold the block.
    Both,
    /// **One mirror holds the block**: the first write completed and the second failed. The next boot selects it, so the block *is* on the disk.
    FirstOnly,
    /// No mirror holds the block, and why.
    Not(NotWritten),
}

impl Persisted {
    /// Whether both mirrors hold the block.
    pub const fn both(self) -> bool {
        matches!(self, Persisted::Both)
    }

    /// **Whether the block is on the disk**: at least one mirror holds it, so the next boot reads it. One completed write is enough.
    pub const fn recorded(self) -> bool {
        matches!(self, Persisted::Both | Persisted::FirstOnly)
    }
}

/// Why nothing of a block reached the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotWritten {
    /// The other copy is not to be written, so neither is (D4): this is the mirror that was kept, and why.
    Withheld { kept: BcbMirror, why: Unwritable },
    /// The first write failed.
    Failed(BcbMirror, WriteFault),
    /// The generation could not be raised.
    Exhausted,
}

impl core::fmt::Display for NotWritten {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            NotWritten::Withheld { kept, why } => {
                write!(f, "mirror {kept:?} {why}, so neither mirror is written")
            }
            NotWritten::Failed(mirror, fault) => {
                write!(f, "the write to mirror {mirror:?} failed ({fault:?})")
            }
            NotWritten::Exhausted => write!(f, "the generation cannot be raised"),
        }
    }
}

/// [`write_back`], and what it did said on the console. Says what reached the disk.
pub fn persist(
    block: &mut BootControlBlock,
    copies: &mut Copies,
    call: &mut dyn FnMut(usize, [usize; 4]) -> Option<(usize, [usize; 4])>,
    out: &mut dyn Write,
) -> Persisted {
    let first_of_two = other_than(copies.newest);
    match write_back(block, copies, call) {
        Ok(Written::Both { first }) => {
            let _ = writeln!(
                out,
                "bootctl: boot-control written back: generation {}, mirror {first:?} then mirror {:?}",
                block.generation,
                other_than(first)
            );
            Persisted::Both
        }
        Ok(Written::Withheld { kept, why }) => {
            let _ = writeln!(
                out,
                "bootctl: boot-control NOT written back: mirror {kept:?} {why}, so neither mirror is written; this boot is decided in memory"
            );
            Persisted::Not(NotWritten::Withheld { kept, why })
        }
        Err(WriteBackFault::Exhausted) => {
            let _ = writeln!(
                out,
                "bootctl: boot-control write-back refused: the generation cannot be raised; nothing written"
            );
            Persisted::Not(NotWritten::Exhausted)
        }
        Err(WriteBackFault::Mirror(mirror, fault)) => {
            let _ = writeln!(
                out,
                "bootctl: boot-control write-back FAILED at mirror {mirror:?} ({fault:?}); the next boot selects what the disk holds"
            );
            // The second write failing means the first completed, and the block is on the disk in that one.
            if mirror == first_of_two {
                Persisted::Not(NotWritten::Failed(mirror, fault))
            } else {
                Persisted::FirstOnly
            }
        }
    }
}
