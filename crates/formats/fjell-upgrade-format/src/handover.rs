//! **What the boot tells the owner of the block** (RFC-0.55-001 R7, Amendment 1 A1-1).
//!
//! `init` reads the disk and `bootctl` decides about slots; neither can do the other's part. So one message passes, and it carries
//! the **outcome**, not only a block: a message that could carry only a block could not say that there is none to reason about.
//!
//! This is the message's content, in [`HANDOVER_BYTES`] at most: one byte for the outcome and, where there is a block, the block as
//! [`BootControlBlock::encode`] writes it -- read back by [`BootControlBlock::decode`], so what the receiver accepts is what the
//! boot would accept off a disk. How the bytes are carried between the two tasks is theirs.
//!
//! **A block read from one mirror also says what the other mirror was** (RFC-0.57-005 D5, D7): whether it may be written and, if not, which of
//! the two reasons it was, as an [`OtherCopy`], in a byte between the outcome and the block. `bootctl` does not read the disk and cannot know,
//! and a copy this version did not understand or could not read may hold a decision a newer one made. A message without that byte is not
//! understood.

use crate::{BCB_BYTES, BcbFault, BcbMirror, BootControlBlock};

/// The longest message: the outcome byte, what the other mirror was, and a block.
pub const HANDOVER_BYTES: usize = 2 + BCB_BYTES;

// No outcome is zero, so a buffer of zeroes is no message.
const CREATED: u8 = 1;
const SELECTED_A: u8 = 2;
const SELECTED_B: u8 = 3;
const NO_USABLE_MIRROR: u8 = 4;

// What the other mirror was. No value is zero, so a byte of zero says nothing.
const OTHER_MAY_BE_WRITTEN: u8 = 1;
const OTHER_NOT_UNDERSTOOD: u8 = 2;
const OTHER_NOT_READ: u8 = 3;

/// **What the mirror a block was not read from was, to whoever would write it** (RFC-0.57-005 D5, D7): three cases, named, and no `bool` that
/// a caller could read the wrong way round. The two that must not be written are told apart because an operator acts differently on each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OtherCopy {
    /// It holds nothing to keep: it was read and is damaged (a torn write, a blank sector), or it decodes and is the same block's
    /// older or equal twin.
    MayBeWritten,
    /// It was read and is of a format this reader does not implement: **the node's software is older than its disk.** It may hold what a newer
    /// version decided, and it is not written over -- by anything.
    NotUnderstood,
    /// It could not be read, so what it holds is not known: **the disk may be failing.** It is not written over either.
    NotRead,
}

impl OtherCopy {
    fn byte(self) -> u8 {
        match self {
            OtherCopy::MayBeWritten => OTHER_MAY_BE_WRITTEN,
            OtherCopy::NotUnderstood => OTHER_NOT_UNDERSTOOD,
            OtherCopy::NotRead => OTHER_NOT_READ,
        }
    }

    /// Whether the copy may be written.
    pub const fn may_be_written(self) -> bool {
        matches!(self, OtherCopy::MayBeWritten)
    }

    fn from_byte(byte: u8) -> Result<Self, HandoverFault> {
        match byte {
            OTHER_MAY_BE_WRITTEN => Ok(OtherCopy::MayBeWritten),
            OTHER_NOT_UNDERSTOOD => Ok(OtherCopy::NotUnderstood),
            OTHER_NOT_READ => Ok(OtherCopy::NotRead),
            _ => Err(HandoverFault::UnknownOtherCopy),
        }
    }
}

/// What the boot found, or made, in the boot-control region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BootHandover {
    /// Neither mirror held anything to keep, and this block is the one written.
    Created(BootControlBlock),
    /// This block was read from `mirror` and is the one selected. Its CRC is the stored one. `other` is what the other mirror was.
    Selected {
        mirror: BcbMirror,
        block: BootControlBlock,
        other: OtherCopy,
    },
    /// There is no block to reason about.
    NoUsableMirror,
}

/// Why bytes are not a handover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandoverFault {
    /// No bytes, or an outcome byte with no meaning.
    UnknownOutcome,
    /// The byte that says what the other mirror was has no meaning.
    UnknownOtherCopy,
    /// The length does not fit the outcome: a block missing or cut short, or bytes beyond the message.
    Length,
    /// The outcome promises a block and these bytes are not one.
    Block(BcbFault),
}

impl BootHandover {
    /// The message, and how many of the bytes are it.
    pub fn encode(&self) -> ([u8; HANDOVER_BYTES], usize) {
        let (outcome, other, block) = match self {
            BootHandover::Created(block) => (CREATED, None, Some(block)),
            BootHandover::Selected {
                mirror: BcbMirror::A,
                block,
                other,
            } => (SELECTED_A, Some(*other), Some(block)),
            BootHandover::Selected {
                mirror: BcbMirror::B,
                block,
                other,
            } => (SELECTED_B, Some(*other), Some(block)),
            BootHandover::NoUsableMirror => (NO_USABLE_MIRROR, None, None),
        };
        let mut out = [0u8; HANDOVER_BYTES];
        out[0] = outcome;
        let mut at = 1;
        if let Some(other) = other {
            out[at] = other.byte();
            at += 1;
        }
        match block {
            Some(block) => {
                out[at..at + BCB_BYTES].copy_from_slice(&block.encode());
                (out, at + BCB_BYTES)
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
        // A block read from a mirror says what the other one was; a block that was made does not (there is no other).
        let (other, rest) = match mirror {
            None => (None, rest),
            Some(_) => {
                let (&byte, rest) = rest.split_first().ok_or(HandoverFault::Length)?;
                (Some(byte), rest)
            }
        };
        // The length is judged before the byte's meaning: a message too short for its block is `Length` whatever the byte, and a whole
        // message whose byte means nothing is `UnknownOtherCopy`.
        if rest.len() != BCB_BYTES {
            return Err(HandoverFault::Length);
        }
        let other = other.map(OtherCopy::from_byte).transpose()?;
        let block = BootControlBlock::decode(rest).map_err(HandoverFault::Block)?;
        Ok(match mirror.zip(other) {
            Some((mirror, other)) => BootHandover::Selected {
                mirror,
                block,
                other,
            },
            None => BootHandover::Created(block),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BcbDamage, SlotState};
    extern crate std;

    fn block() -> BootControlBlock {
        let mut b = BootControlBlock::new(7);
        b.slot_a.state = SlotState::Confirmed;
        b.slot_a.remaining_tries = 1;
        b.seal();
        b
    }

    #[test]
    fn every_outcome_arrives_as_it_was_sent() {
        let mut sent = std::vec![BootHandover::Created(block()), BootHandover::NoUsableMirror];
        for mirror in [BcbMirror::A, BcbMirror::B] {
            for other in [
                OtherCopy::MayBeWritten,
                OtherCopy::NotUnderstood,
                OtherCopy::NotRead,
            ] {
                sent.push(BootHandover::Selected {
                    mirror,
                    block: block(),
                    other,
                });
            }
        }
        for sent in sent {
            let (bytes, n) = sent.encode();
            assert_eq!(BootHandover::decode(&bytes[..n]), Ok(sent));
        }
    }

    /// **D5: the fact is in the message.** The two cases arrive as two different messages, and neither is the other.
    #[test]
    fn what_the_other_mirror_was_is_carried_and_not_lost() {
        let selected = |other| BootHandover::Selected {
            mirror: BcbMirror::B,
            block: block(),
            other,
        };
        let cases = [
            OtherCopy::MayBeWritten,
            OtherCopy::NotUnderstood,
            OtherCopy::NotRead,
        ];
        for (i, a) in cases.into_iter().enumerate() {
            let (bytes, n) = selected(a).encode();
            assert_eq!(BootHandover::decode(&bytes[..n]), Ok(selected(a)), "{a:?}");
            for b in cases.into_iter().skip(i + 1) {
                let (other, m) = selected(b).encode();
                assert_ne!(bytes[..n], other[..m], "{a:?} and {b:?} are one message");
            }
        }
    }

    #[test]
    fn what_is_not_a_message_is_refused_and_says_why() {
        use HandoverFault::{Block, Length, UnknownOtherCopy, UnknownOutcome};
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
        // **A block read from a mirror, without the fact about the other one, is not understood** -- the old layout among them. It is
        // refused for its length, not read as if the block's first byte were the fact.
        let (with, n) = BootHandover::Selected {
            mirror: BcbMirror::A,
            block: block(),
            other: OtherCopy::MayBeWritten,
        }
        .encode();
        let mut without = std::vec![SELECTED_A];
        without.extend_from_slice(&with[2..n]);
        assert_eq!(without.len(), 1 + BCB_BYTES, "the old layout");
        assert_eq!(BootHandover::decode(&without), Err(Length));
        assert_eq!(BootHandover::decode(&with[..1]), Err(Length));
        assert_eq!(BootHandover::decode(&with[..2]), Err(Length));
        assert_eq!(BootHandover::decode(&with[..n - 1]), Err(Length));
        // A byte that means nothing, in a message that is whole: refused, and not taken for either case.
        for byte in [0u8, 4, 0x7F, 0xFF] {
            let mut odd = with;
            odd[1] = byte;
            assert_eq!(
                BootHandover::decode(&odd[..n]),
                Err(UnknownOtherCopy),
                "{byte}"
            );
        }
        // A made block has no other mirror: a byte for one is a length that does not fit.
        let mut extra = std::vec![CREATED, OTHER_MAY_BE_WRITTEN];
        extra.extend_from_slice(&good[1..n]);
        assert_eq!(BootHandover::decode(&extra), Err(Length));
    }
}
