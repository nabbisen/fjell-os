//! IPC message tag and the limits of a message.

/// Maximum number of data words in one IPC message: **four, the number of registers a message travels in** (`a2`..`a5`).
/// A tag that names more is refused (RFC-0.57-008 D4). Larger messages are not a larger count here (step 2 of the forward plan).
pub const IPC_WORDS: usize = 4;

/// Maximum number of capabilities transferred in one IPC message: **none**. No transfer exists, so a tag that claims one is refused rather
/// than delivered as if one had come (RFC-0.57-008 A5). The limit rises when a transfer is built.
pub const IPC_CAPS: usize = 0;

/// Compact message header passed in registers.
///
/// `label`  — application-defined discriminant (e.g. method selector)
/// `words`  — number of data words in the message (0..=IPC_WORDS)
/// `caps`   — number of capabilities transferred (0..=IPC_CAPS, so 0)
/// `flags`  — reserved for future use (must be 0 in M3)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct MessageTag {
    pub label: u16,
    pub words: u8,
    pub caps: u8,
    pub flags: u16,
    pub _pad: u16,
}

impl MessageTag {
    pub const fn new(label: u16, words: u8, caps: u8) -> Self {
        MessageTag {
            label,
            words,
            caps,
            flags: 0,
            _pad: 0,
        }
    }

    /// Is this a valid tag? (word/cap counts within limits)
    pub fn is_valid(self) -> bool {
        self.words as usize <= IPC_WORDS && self.caps as usize <= IPC_CAPS
    }

    /// The tag a send, a call or a reply puts in `a1`: the label in bits 0-15, the number of data words in bits 16-23 and the number of
    /// capabilities in bits 24-31. **A tag that names more words than a message carries, or any capability, or sets a bit above 31, is
    /// refused (`None`)** (RFC-0.57-008 D4, A5, R5). One reading for the three syscalls, so they cannot disagree about what a tag may say.
    ///
    /// Bits 32-63 are reserved and must be zero. The kernel used to read the low half and ignore the rest, so a tag could say something
    /// that was accepted and dropped; if those bits are ever given a meaning, programs that set them by accident would already exist.
    pub fn from_register(raw: u64) -> Option<Self> {
        if raw >> 32 != 0 {
            return None;
        }
        let tag = MessageTag::new(
            (raw & 0xFFFF) as u16,
            ((raw >> 16) & 0xFF) as u8,
            ((raw >> 24) & 0xFF) as u8,
        );
        tag.is_valid().then_some(tag)
    }

    /// The tag as `a1` carries it: the inverse of [`Self::from_register`].
    pub fn to_register(self) -> usize {
        (self.label as usize) | ((self.words as usize) << 16) | ((self.caps as usize) << 24)
    }

    /// **The words a receiver is given** (RFC-0.57-008 D3, A1): the first `words` as sent, and zero in every other. A register a message
    /// did not fill is not whatever the receiver, or the replier, left in it.
    pub fn delivered(self, sent: &[u64; IPC_WORDS]) -> [u64; IPC_WORDS] {
        let mut out = [0u64; IPC_WORDS];
        for (i, w) in out.iter_mut().enumerate().take(self.words as usize) {
            *w = sent[i];
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Distinct, non-zero, and as many as a message can carry -- so a limit that grows does not stop this compiling: it makes a test fail.
    fn dirty() -> [u64; IPC_WORDS] {
        core::array::from_fn(|i| 0xD1 + i as u64)
    }

    /// **A word that was not sent is zero** (RFC-0.57-008 D3, A1; criterion 3). The kernel writes what this returns into every word
    /// register of the receiver, so the registers it did not fill hold nothing the receiver or the replier left there.
    #[test]
    fn a_word_that_was_not_sent_arrives_as_zero() {
        for n in 0..=IPC_WORDS as u8 {
            let dirty = dirty();
            let got = MessageTag::new(7, n, 0).delivered(&dirty);
            for (i, w) in got.iter().enumerate() {
                let want = if i < n as usize { dirty[i] } else { 0 };
                assert_eq!(*w, want, "count {n}, word {i}");
            }
        }
    }

    /// Criterion 4: a tag naming five words is refused; four is accepted. Five to eight, and a count the register can hold but no message can.
    #[test]
    fn a_tag_naming_more_than_four_words_is_refused() {
        assert!(MessageTag::from_register(7 | (4 << 16)).is_some());
        for n in 5u64..=255 {
            assert_eq!(MessageTag::from_register(7 | (n << 16)), None, "{n} words");
        }
    }

    /// Criterion 9: a tag claiming a capability is refused; no transfer exists to carry one.
    #[test]
    fn a_tag_claiming_a_capability_is_refused() {
        assert_eq!(MessageTag::from_register(7 | (1 << 24)), None);
        assert_eq!(MessageTag::from_register(7 | (2 << 16) | (1 << 24)), None);
        assert!(MessageTag::from_register(7 | (2 << 16)).is_some());
    }

    /// R5: a tag with any of bits 32-63 set is refused -- each bit alone, and with an otherwise valid tag.
    #[test]
    fn a_tag_with_a_bit_above_31_is_refused() {
        let valid = MessageTag::new(7, 2, 0).to_register() as u64;
        assert!(MessageTag::from_register(valid).is_some(), "the control");
        for bit in 32..64 {
            assert_eq!(
                MessageTag::from_register(valid | (1 << bit)),
                None,
                "bit {bit}"
            );
            assert_eq!(MessageTag::from_register(1 << bit), None, "bit {bit} alone");
        }
    }

    #[test]
    fn a_tag_reads_back_as_it_was_written() {
        let t = MessageTag::new(0xABCD, 3, 0);
        assert_eq!(MessageTag::from_register(t.to_register() as u64), Some(t));
    }
}
