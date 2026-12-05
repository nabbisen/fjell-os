//! **What the boot tells the owner of the block** (RFC-0.55-001 R7, Amendment 1 A1-1).
//!
//! `init` reads the disk and `bootctl` decides about slots; neither can do the other's part. So one message passes, and it carries
//! the **outcome**, not only a block: a message that could carry only a block could not say that there is none to reason about.
//!
//! This is the message's content, in [`HANDOVER_BYTES`] at most: one byte for the outcome and, where there is a block, the block as
//! [`BootControlBlock::encode`] writes it -- read back by [`BootControlBlock::decode`], so what the receiver accepts is what the
//! boot would accept off a disk. How the bytes are carried between the two tasks is theirs.

use crate::{BCB_BYTES, BcbFault, BcbMirror, BootControlBlock};

/// The longest message: the outcome byte and a block.
pub const HANDOVER_BYTES: usize = 1 + BCB_BYTES;

// No outcome is zero, so a buffer of zeroes is no message.
const CREATED: u8 = 1;
const SELECTED_A: u8 = 2;
const SELECTED_B: u8 = 3;
const NO_USABLE_MIRROR: u8 = 4;

/// What the boot found, or made, in the boot-control region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BootHandover {
    /// Neither mirror held anything to keep, and this block is the one written.
    Created(BootControlBlock),
    /// This block was read from `mirror` and is the one selected. Its CRC is the stored one.
    Selected {
        mirror: BcbMirror,
        block: BootControlBlock,
    },
    /// There is no block to reason about.
    NoUsableMirror,
}

/// Why bytes are not a handover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandoverFault {
    /// No bytes, or an outcome byte with no meaning.
    UnknownOutcome,
    /// The length does not fit the outcome: a block missing or cut short, or bytes beyond the message.
    Length,
    /// The outcome promises a block and these bytes are not one.
    Block(BcbFault),
}

impl BootHandover {
    /// The message, and how many of the bytes are it.
    pub fn encode(&self) -> ([u8; HANDOVER_BYTES], usize) {
        let (outcome, block) = match self {
            BootHandover::Created(block) => (CREATED, Some(block)),
            BootHandover::Selected {
                mirror: BcbMirror::A,
                block,
            } => (SELECTED_A, Some(block)),
            BootHandover::Selected {
                mirror: BcbMirror::B,
                block,
            } => (SELECTED_B, Some(block)),
            BootHandover::NoUsableMirror => (NO_USABLE_MIRROR, None),
        };
        let mut out = [0u8; HANDOVER_BYTES];
        out[0] = outcome;
        match block {
            Some(block) => {
                out[1..].copy_from_slice(&block.encode());
                (out, HANDOVER_BYTES)
            }
            None => (out, 1),
        }
    }

    /// The inverse of [`Self::encode`]. `bytes` is the message and nothing else.
    pub fn decode(bytes: &[u8]) -> Result<Self, HandoverFault> {
        let (&outcome, rest) = bytes.split_first().ok_or(HandoverFault::UnknownOutcome)?;
        let mirror = match outcome {
            CREATED => None,
            SELECTED_A => Some(BcbMirror::A),
            SELECTED_B => Some(BcbMirror::B),
            NO_USABLE_MIRROR if rest.is_empty() => return Ok(BootHandover::NoUsableMirror),
            NO_USABLE_MIRROR => return Err(HandoverFault::Length),
            _ => return Err(HandoverFault::UnknownOutcome),
        };
        if rest.len() != BCB_BYTES {
            return Err(HandoverFault::Length);
        }
        let block = BootControlBlock::decode(rest).map_err(HandoverFault::Block)?;
        Ok(match mirror {
            None => BootHandover::Created(block),
            Some(mirror) => BootHandover::Selected { mirror, block },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BcbDamage, SlotState};

    fn block() -> BootControlBlock {
        let mut b = BootControlBlock::new(7);
        b.slot_a.state = SlotState::Confirmed;
        b.slot_a.remaining_tries = 1;
        b.seal();
        b
    }

    #[test]
    fn every_outcome_arrives_as_it_was_sent() {
        for sent in [
            BootHandover::Created(block()),
            BootHandover::Selected {
                mirror: BcbMirror::A,
                block: block(),
            },
            BootHandover::Selected {
                mirror: BcbMirror::B,
                block: block(),
            },
            BootHandover::NoUsableMirror,
        ] {
            let (bytes, n) = sent.encode();
            assert_eq!(BootHandover::decode(&bytes[..n]), Ok(sent));
        }
    }

    #[test]
    fn what_is_not_a_message_is_refused_and_says_why() {
        use HandoverFault::{Block, Length, UnknownOutcome};
        let (good, n) = BootHandover::Created(block()).encode();
        assert_eq!(BootHandover::decode(&[]), Err(UnknownOutcome));
        assert_eq!(
            BootHandover::decode(&[0; HANDOVER_BYTES]),
            Err(UnknownOutcome)
        );
        assert_eq!(BootHandover::decode(&[5]), Err(UnknownOutcome));
        assert_eq!(BootHandover::decode(&good[..n - 1]), Err(Length));
        assert_eq!(BootHandover::decode(&good[..1]), Err(Length));
        assert_eq!(BootHandover::decode(&[NO_USABLE_MIRROR, 0]), Err(Length));
        // A block damaged on the way is not acted on.
        let mut bad = good;
        bad[12] ^= 1;
        assert_eq!(
            BootHandover::decode(&bad[..n]),
            Err(Block(BcbFault::Damaged(BcbDamage::BadCrc)))
        );
    }
}
