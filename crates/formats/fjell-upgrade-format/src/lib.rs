//! A/B upgrade and boot-control block types for Fjell OS M6.
#![no_std]

use fjell_canon::{BufSink, Canon};

pub mod boot_state;
pub mod handover;
pub mod release_metadata;
mod report;
pub mod rollback_record;

pub use boot_state::{BootError, GenerationExhausted, HealthOutcome, HealthVerdict};
pub use handover::{BootHandover, HANDOVER_BYTES, HandoverFault, OtherCopy};
pub use release_metadata::{
    Provenance, RELEASE_METADATA_DOMAIN, RELEASE_METADATA_VERSION, ReleaseMetadata,
};
pub use rollback_record::{
    AdvanceSource, ROLLBACK_RECORD_DOMAIN, ROLLBACK_RECORD_VERSION, RollbackCheckResult,
    RollbackRecord, advance_min_counter, check_rollback,
};

// ── CRC-32/ISO-HDLC (IEEE 802.3, zlib) — no lookup table, no_std safe ────────

/// Compute CRC-32/ISO-HDLC over `data`: the CRC-32 of IEEE 802.3, zlib and PNG (reflected polynomial 0xEDB88320; `crc32(b"123456789") == 0xCBF43926`).
/// **Not Castagnoli** (CRC-32C, reflected 0x82F63B78), which an earlier comment here said.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

pub const BOOT_CTL_MAGIC: [u8; 8] = *b"FJBOOT\0\0";

/// On-disk version of `BootControlBlock`.
///
/// 2 (RFC-0.32-002): the CRC is computed over an explicit field serialisation
/// rather than over the struct's memory, so the checksum bytes differ from
/// version 1's for an otherwise identical block.
///
/// 3 (RFC-0.33-003 D5, E-055): **the bytes written to the sector are that same
/// serialisation**, not a view of the struct's memory. Through version 2 `init`
/// wrote `size_of::<BootControlBlock>()` bytes, of which the padding — twelve in
/// each `SlotInfo` and more between the block's own fields — was whatever the
/// compiler left; the block is now 49 named, little-endian bytes
/// (`BCB_BYTES`) and the rest of the sector is zero. Nothing read a boot-control
/// block back from disk before 0.55 (RFC-0.33-001 §A), so no data was migrated;
/// `decode` refuses an earlier version as one it does not implement
/// (RFC-0.55-001 D3).
pub const BOOT_CONTROL_VERSION: u16 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotId {
    A = 0,
    B = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SlotState {
    Empty = 0,
    Bootable = 1,
    Candidate = 2,
    Confirmed = 3,
    Failed = 4,
}

impl SlotState {
    /// The state a stored byte names, if it names one: the inverse of
    /// [`Self::as_u8`].
    const fn from_u8(v: u8) -> Option<SlotState> {
        match v {
            0 => Some(SlotState::Empty),
            1 => Some(SlotState::Bootable),
            2 => Some(SlotState::Candidate),
            3 => Some(SlotState::Confirmed),
            4 => Some(SlotState::Failed),
            _ => None,
        }
    }

    /// The byte this state is written as. The match is exhaustive, so a new
    /// state is a compile error here rather than a value with no encoding.
    pub const fn as_u8(self) -> u8 {
        match self {
            SlotState::Empty => 0,
            SlotState::Bootable => 1,
            SlotState::Candidate => 2,
            SlotState::Confirmed => 3,
            SlotState::Failed => 4,
        }
    }
}

/// Width of `SlotInfo`'s checksum serialisation.
const SLOT_INFO_CHECKSUM_BYTES: usize = 1 + 8 + 1 + 1 + 1;

/// Width of `BootControlBlock`'s checksum serialisation: every field except
/// `crc32`, summed by hand so a field added without a line in
/// `write_covered` fails the `debug_assert_eq!` there.
const BCB_CHECKSUM_BYTES: usize = 8 + 2 + 8 + 1 + 1 + 1 + SLOT_INFO_CHECKSUM_BYTES * 2;

/// Width of a serialised `BootControlBlock`: the checksummed fields and `crc32`.
pub const BCB_BYTES: usize = BCB_CHECKSUM_BYTES + 4;

/// The names of one slot's five fields inside the block's stream.
const SLOT_A_FIELDS: [&str; 5] = [
    "slot_a.state",
    "slot_a.image_generation",
    "slot_a.confirmed",
    "slot_a.tries_allowed",
    "slot_a.remaining_tries",
];
const SLOT_B_FIELDS: [&str; 5] = [
    "slot_b.state",
    "slot_b.image_generation",
    "slot_b.confirmed",
    "slot_b.tries_allowed",
    "slot_b.remaining_tries",
];

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotInfo {
    pub state: SlotState,
    pub image_generation: u64,
    pub confirmed: u8,
    pub tries_allowed: u8,
    pub remaining_tries: u8,
}

impl SlotInfo {
    pub const fn empty() -> Self {
        SlotInfo {
            state: SlotState::Empty,
            image_generation: 0,
            confirmed: 0,
            tries_allowed: 3,
            remaining_tries: 3,
        }
    }
    /// This slot's fields, named `names[0..5]`, little-endian, in declaration
    /// order. The names are the caller's because one block holds two slots.
    fn write_named(&self, c: &mut dyn Canon, names: &[&'static str; 5]) {
        c.u8(names[0], self.state.as_u8());
        c.u64(names[1], self.image_generation);
        c.u8(names[2], self.confirmed);
        c.u8(names[3], self.tries_allowed);
        c.u8(names[4], self.remaining_tries);
    }

    pub const fn bootable(image_gen: u64) -> Self {
        SlotInfo {
            state: SlotState::Bootable,
            image_generation: image_gen,
            confirmed: 1,
            tries_allowed: 3,
            remaining_tries: 3,
        }
    }
}

/// A boot-control block's generation: **what mirror selection orders, and nothing outside this crate can order** (RFC-0.55-002 item C).
///
/// RFC 023's rule is that [`decide_bcb`] is *called* and never re-implemented. It was once held by a text scan of source; it is
/// held here by the type:
///
/// * **No ordering.** There is no `PartialOrd`, `Ord`, or `PartialOrd<u64>`, and no function that returns the number. A service can show a
///   generation ([`Display`](core::fmt::Display)) and ask whether it equals a literal (`PartialEq<u64>`), which is not the hazard.
/// * **No public constructor, because the inner field is private.** A service cannot make two generations to compare, which is stronger
///   than having no `PartialOrd`: **adding `pub` to the field would remove this property without a test of behaviour noticing**, and is what
///   `tests/bcb_generation.rs` reads the source to refuse.
/// * `#[repr(transparent)]`: the serialised bytes and the layout of the block are those of the `u64` it replaced.
///
/// **What this does not close, and does not claim to:** a reader of [`BootControlBlock::encode`]'s bytes, and the `Canon` stream
/// [`BootControlBlock::write_canonical`] hands to any implementer, which `fjell-schema` needs to record the frozen schema and which
/// therefore cannot be sealed.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BcbGeneration(u64);

impl core::fmt::Display for BcbGeneration {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

impl PartialEq<u64> for BcbGeneration {
    fn eq(&self, other: &u64) -> bool {
        self.0 == *other
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BootControlBlock {
    pub magic: [u8; 8],
    pub version: u16,
    pub generation: BcbGeneration,
    pub active_slot: u8, // SlotId
    pub last_confirmed_slot: u8,
    pub candidate_slot: u8, // 0xFF = none
    pub slot_a: SlotInfo,
    pub slot_b: SlotInfo,
    pub crc32: u32,
}

pub const NO_CANDIDATE: u8 = 0xFF;

impl BootControlBlock {
    pub fn new(image_gen: u64) -> Self {
        BootControlBlock {
            magic: BOOT_CTL_MAGIC,
            version: BOOT_CONTROL_VERSION,
            generation: BcbGeneration(image_gen),
            active_slot: SlotId::A as u8,
            last_confirmed_slot: SlotId::A as u8,
            candidate_slot: NO_CANDIDATE,
            slot_a: SlotInfo::bootable(image_gen),
            slot_b: SlotInfo::empty(),
            crc32: 0,
        }
    }

    /// Every field the CRC covers, named, little-endian, in declaration order,
    /// with `crc32` itself excluded.
    ///
    /// This is the serialisation, not a view of the struct's memory. It
    /// contains no padding — `SlotInfo` alone carries twelve bytes of it — so
    /// it does not depend on the layout the compiler chose, and `seal` and
    /// `is_valid` cannot disagree about what it holds.
    pub fn write_covered(&self, c: &mut dyn Canon) {
        c.bytes("magic", &self.magic);
        c.u16("version", self.version);
        c.u64("generation", self.generation.0);
        c.u8("active_slot", self.active_slot);
        c.u8("last_confirmed_slot", self.last_confirmed_slot);
        c.u8("candidate_slot", self.candidate_slot);
        self.slot_a.write_named(c, &SLOT_A_FIELDS);
        self.slot_b.write_named(c, &SLOT_B_FIELDS);
    }

    /// The whole on-disk block: [`Self::write_covered`], then `crc32`. **The
    /// function the sector is written from and the frozen schema is generated
    /// from** — one description, read two ways.
    pub fn write_canonical(&self, c: &mut dyn Canon) {
        self.write_covered(c);
        c.u32("crc32", self.crc32);
    }

    /// The bytes to put on disk: every field, named, no padding. The caller
    /// zero-fills the rest of the sector explicitly.
    pub fn encode(&self) -> [u8; BCB_BYTES] {
        let mut sink = BufSink::<BCB_BYTES>::new();
        self.write_canonical(&mut sink);
        debug_assert_eq!(sink.len(), BCB_BYTES);
        *sink.bytes().first_chunk::<BCB_BYTES>().expect("full")
    }

    /// **The parse direction** (RFC-0.55-001 D3, R1): the block `bytes` hold,
    /// or the first reason they are not one. The inverse of [`Self::encode`]:
    /// the same fields, in the same order, little-endian, **read from the
    /// stream and never from the struct's memory** (E-046).
    ///
    /// Checked in this order: the magic; the version, so that a block of
    /// another version is reported as that and not as a checksum that was
    /// never going to match; the CRC; and only then what the fields mean, so a
    /// field is not interpreted until the block that carries it is known whole:
    /// each slot's state, then its `confirmed` and try counts, then the bytes
    /// that name a slot. `bytes` may be a whole sector: only the first
    /// [`BCB_BYTES`] are read.
    ///
    /// **A whole block that no writer of this version could have produced is
    /// refused as [`BcbFault::Foreign`]** (Amendment 1, A1-5): the CRC proves the
    /// bytes arrived intact, not that this version wrote them. `tries_allowed`
    /// itself may be any value.
    pub fn decode(bytes: &[u8]) -> Result<Self, BcbFault> {
        use BcbDamage::{BadCrc, BadMagic, Short};
        let b = bytes
            .first_chunk::<BCB_BYTES>()
            .ok_or(BcbFault::Damaged(Short))?;
        let mut r = Reader(b, 0);
        let magic: [u8; 8] = r.array();
        if magic != BOOT_CTL_MAGIC {
            return Err(BcbFault::Damaged(BadMagic));
        }
        let version = r.u16();
        if version != BOOT_CONTROL_VERSION {
            return Err(BcbFault::Foreign(BcbForeign::Version { found: version }));
        }
        let generation = BcbGeneration(r.u64());
        let [active_slot, last_confirmed_slot, candidate_slot] = r.array();
        let slot_a = r.slot();
        let slot_b = r.slot();
        let crc = r.u32();
        // The covered stream is every byte before `crc32` (`write_canonical`).
        let covered = b
            .first_chunk::<BCB_CHECKSUM_BYTES>()
            .expect("shorter than the block");
        if crc32(covered) != crc {
            return Err(BcbFault::Damaged(BadCrc));
        }
        // The block is whole, so a value this reader has no meaning for was
        // written on purpose, by a writer it does not know.
        let slot = |s: RawSlot| {
            let foreign = |why| Err(BcbFault::Foreign(why));
            let Some(state) = SlotState::from_u8(s.state) else {
                return foreign(BcbForeign::SlotState { found: s.state });
            };
            if s.confirmed > 1 {
                return foreign(BcbForeign::Confirmed { found: s.confirmed });
            }
            if s.remaining_tries > s.tries_allowed {
                return foreign(BcbForeign::Tries {
                    remaining: s.remaining_tries,
                    allowed: s.tries_allowed,
                });
            }
            Ok(SlotInfo {
                state,
                image_generation: s.image_generation,
                confirmed: s.confirmed,
                tries_allowed: s.tries_allowed,
                remaining_tries: s.remaining_tries,
            })
        };
        let slot_a = slot(slot_a)?;
        let slot_b = slot(slot_b)?;
        let named = |found: u8| match SlotId::from_u8(found) {
            Some(_) => Ok(()),
            None => Err(BcbFault::Foreign(BcbForeign::SlotId { found })),
        };
        named(active_slot)?;
        named(last_confirmed_slot)?;
        if candidate_slot != NO_CANDIDATE {
            named(candidate_slot)?;
        }
        Ok(BootControlBlock {
            magic,
            version,
            generation,
            active_slot,
            last_confirmed_slot,
            candidate_slot,
            slot_a,
            slot_b,
            crc32: crc,
        })
    }

    /// The bytes the CRC is computed over.
    fn checksum_input(&self) -> [u8; BCB_CHECKSUM_BYTES] {
        let mut sink = BufSink::<BCB_CHECKSUM_BYTES>::new();
        self.write_covered(&mut sink);
        debug_assert_eq!(sink.len(), BCB_CHECKSUM_BYTES);
        *sink
            .bytes()
            .first_chunk::<BCB_CHECKSUM_BYTES>()
            .expect("full")
    }

    /// Compute and store CRC32 (RFC 008).  Call before writing to disk.
    pub fn seal(&mut self) {
        self.crc32 = crc32(&self.checksum_input());
    }

    /// Returns true if magic is correct AND CRC32 matches (RFC 008).
    pub fn is_valid(&self) -> bool {
        self.magic == BOOT_CTL_MAGIC && crc32(&self.checksum_input()) == self.crc32
    }
}

// ── RFC-0.55-001: the parse direction ────────────────────────────────────────

/// Why bytes are not a usable boot-control block.
///
/// **Which of the two a reason is decides whether the block may be overwritten**,
/// so it is part of the reason itself and not a list kept somewhere else: a
/// reason added later is put under one or the other where it is declared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BcbFault {
    /// Nothing says a block is here: there is nothing to keep.
    Damaged(BcbDamage),
    /// **A block this reader does not implement.** It is not nothing
    /// (RFC-0.54-001 Amendment 2's rule): not to be overwritten, not to be
    /// acted on.
    Foreign(BcbForeign),
}

/// See [`BcbFault::Damaged`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BcbDamage {
    /// Fewer than [`BCB_BYTES`] bytes.
    Short,
    /// Not this project's magic; a blank sector reads this.
    BadMagic,
    /// The magic and version are ours and the checksum does not match.
    BadCrc,
}

/// See [`BcbFault::Foreign`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BcbForeign {
    /// This project's magic with another version. Checked before the CRC, whose
    /// coverage belongs to a version.
    Version { found: u16 },
    /// A whole block holding a slot-state byte this reader does not define.
    SlotState { found: u8 },
    /// A whole block naming a slot this reader does not define.
    SlotId { found: u8 },
    /// A whole block whose slot is neither confirmed (1) nor not (0).
    Confirmed { found: u8 },
    /// A whole block whose slot has more tries left than it is allowed.
    Tries { remaining: u8, allowed: u8 },
}

/// One slot's fields as stored, before its state byte is given a meaning.
struct RawSlot {
    state: u8,
    image_generation: u64,
    confirmed: u8,
    tries_allowed: u8,
    remaining_tries: u8,
}

/// A little-endian cursor over the block's bytes. Private: the fields are read
/// through `decode`, not through this.
struct Reader<'a>(&'a [u8; BCB_BYTES], usize);

impl Reader<'_> {
    fn array<const K: usize>(&mut self) -> [u8; K] {
        let out = *self.0[self.1..]
            .first_chunk::<K>()
            .expect("sized by BCB_BYTES");
        self.1 += K;
        out
    }
    fn u8(&mut self) -> u8 {
        let [b] = self.array();
        b
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.array())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.array())
    }
    fn u64(&mut self) -> u64 {
        u64::from_le_bytes(self.array())
    }
    fn slot(&mut self) -> RawSlot {
        RawSlot {
            state: self.u8(),
            image_generation: self.u64(),
            confirmed: self.u8(),
            tries_allowed: self.u8(),
            remaining_tries: self.u8(),
        }
    }
}

// ── RFC 023, RFC-0.57-006 D1: the one decision over two copies ──────────────

// ── RFC-0.55-001 D5: the selection over two sectors as read ──────────────────

/// Which of the two on-disk copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BcbMirror {
    A,
    B,
}

/// Why one mirror gave no block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BcbSectorFault {
    /// The sector could not be read, so what it holds is not known.
    Unreadable,
    /// It was read and is not a usable block.
    Undecodable(BcbFault),
}

impl BcbSectorFault {
    /// **What a mirror that gave no block is, to whoever would write it** (RFC-0.57-005 D5, D7, E-176): *damaged* holds nothing to keep, and
    /// may be written; one that is a block this reader does not implement, or could not be read, **is not nothing** -- it may hold what a
    /// newer version decided -- and is not, and which of the two it was is kept. The one place this is said, beside [`select_bcb_sectors`],
    /// which says what a sector means.
    pub const fn other_copy(self) -> OtherCopy {
        match self {
            BcbSectorFault::Undecodable(BcbFault::Damaged(_)) => OtherCopy::MayBeWritten,
            BcbSectorFault::Undecodable(BcbFault::Foreign(_)) => OtherCopy::NotUnderstood,
            BcbSectorFault::Unreadable => OtherCopy::NotRead,
        }
    }
}

/// What the two boot-control sectors amount to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BcbDiskSelection {
    /// Both mirrors decoded, and [`decide_bcb`] chose: the higher generation, and A on a tie.
    BothDecoded {
        mirror: BcbMirror,
        block: BootControlBlock,
    },
    /// Exactly one mirror decoded.
    OnlyDecoded {
        mirror: BcbMirror,
        block: BootControlBlock,
        other: BcbSectorFault,
    },
    /// Both were read and neither holds anything to keep. **The one answer that
    /// permits writing a new block** (D4). Its fields can only say *damaged*: a
    /// foreign or unread mirror cannot be part of it.
    NoneValid { a: BcbDamage, b: BcbDamage },
    /// No block to use, and no permission to write one: at least one mirror
    /// could not be read, or is a block this reader does not implement.
    Unusable {
        a: BcbSectorFault,
        b: BcbSectorFault,
    },
}

/// What one mirror gave: **a block** (one `decode` returned, so its magic and checksum hold), or why it gave none.
pub type BcbCopy = Result<BootControlBlock, BcbSectorFault>;

/// **The decision the boot makes over the two copies, and the only one** (RFC-0.57-006 D1): four kinds of copy on each side -- a block with
/// its generation, damaged, foreign, unreadable -- and four answers: *use A*, *use B* (`BothDecoded` and `OnlyDecoded`), *create*
/// (`NoneValid`) and *write nothing* (`Unusable`).
///
/// * **A new block is created only when both copies were read and both are damaged.** A foreign or unreadable copy is never part of
///   [`BcbDiskSelection::NoneValid`]: its fields cannot say anything else than *damaged*.
/// * **A lone block is used**, beside a copy of any of the other three kinds, whatever that copy would have said.
/// * **Between two blocks the higher generation wins, and A wins a tie.** This is the one comparison of generations in shipped code
///   (`BcbGeneration` has no order outside this crate).
/// * **Every arm answers with what it was given.** Nothing is matched a second time after the fact, so there is no arm that cannot happen.
///
/// Pure and total. The proof is `verification/verus/boot-control/boot_decision.rs`; its conformance test is
/// `tests/mirror_conformance.rs`, which drives every combination against a table written from the specification.
pub fn decide_bcb(a: BcbCopy, b: BcbCopy) -> BcbDiskSelection {
    use BcbFault::Damaged;
    use BcbSectorFault::Undecodable;
    match (a, b) {
        (Ok(a), Ok(b)) => {
            let (mirror, block) = if b.generation.0 > a.generation.0 {
                (BcbMirror::B, b)
            } else {
                (BcbMirror::A, a)
            };
            BcbDiskSelection::BothDecoded { mirror, block }
        }
        (Ok(block), Err(other)) => BcbDiskSelection::OnlyDecoded {
            mirror: BcbMirror::A,
            block,
            other,
        },
        (Err(other), Ok(block)) => BcbDiskSelection::OnlyDecoded {
            mirror: BcbMirror::B,
            block,
            other,
        },
        (Err(Undecodable(Damaged(a))), Err(Undecodable(Damaged(b)))) => {
            BcbDiskSelection::NoneValid { a, b }
        }
        (Err(a), Err(b)) => BcbDiskSelection::Unusable { a, b },
    }
}

/// **What two boot-control sectors mean** (D5): `None` is a sector that could not be read; only the first [`BCB_BYTES`] of one that could
/// are looked at. Each is decoded, and [`decide_bcb`] decides; nothing is compared here, and a caller needs no stand-in block, no blankness
/// test and no comparison of its own.
pub fn select_bcb_sectors(a: Option<&[u8]>, b: Option<&[u8]>) -> BcbDiskSelection {
    let decode = |sector: Option<&[u8]>| match sector {
        None => Err(BcbSectorFault::Unreadable),
        Some(s) => BootControlBlock::decode(s).map_err(BcbSectorFault::Undecodable),
    };
    decide_bcb(decode(a), decode(b))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpgradeState {
    Created,
    Verified,
    Staging,
    Staged,
    CandidateSet,
    Confirmed,
    Aborted,
    Failed,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC-0.57-012 Part 2 (CHECK-003): **values from outside.** Every other test of the checksum computes it with this same function, so a wrong
    /// polynomial would seal and verify itself. These are the published CRC-32 check values (CRC-32/ISO-HDLC, the CRC of IEEE 802.3, zlib and PNG):
    /// `crc32("123456789")` is `0xCBF43926` (the catalogue's check value). **This is not Castagnoli** (CRC-32C, polynomial 0x1EDC6F41, reflected 0x82F63B78):
    /// two comments here called it so.
    #[test]
    fn crc32_gives_the_published_values() {
        for (input, want) in [
            (&b""[..], 0x0000_0000u32),
            (b"a", 0xE8B7_BE43),
            (b"abc", 0x3524_41C2),
            (b"123456789", 0xCBF4_3926),
            (b"The quick brown fox jumps over the lazy dog", 0x414F_A339),
        ] {
            assert_eq!(crc32(input), want, "{:?}", core::str::from_utf8(input));
        }
    }

    #[test]
    fn boot_control_block_initial_slot_b_is_empty() {
        let bcb = BootControlBlock::new(1);
        assert_eq!(
            bcb.slot_b.state,
            SlotState::Empty,
            "slot B must start as Empty; it has no staged image"
        );
        assert_eq!(bcb.slot_b.image_generation, 0);
        assert_eq!(bcb.slot_b.confirmed, 0);
    }

    #[test]
    fn boot_control_block_initial_slot_a_is_bootable() {
        let bcb = BootControlBlock::new(42);
        assert_eq!(bcb.slot_a.state, SlotState::Bootable);
        assert_eq!(bcb.slot_a.image_generation, 42);
        assert_eq!(bcb.slot_a.confirmed, 1);
    }

    #[test]
    fn boot_control_block_is_valid() {
        let mut bcb = BootControlBlock::new(1);
        bcb.seal(); // is_valid() now checks CRC32 (RFC 008)
        assert!(bcb.is_valid(), "sealed BCB must pass is_valid");
    }
}

/// RFC-0.57-005 D5: what each way a mirror can give no block says about writing it. *Damaged* is nothing to keep; a block of another version
/// and a sector that could not be read are not nothing.
#[test]
fn only_a_damaged_mirror_may_be_written() {
    use BcbSectorFault::{Undecodable, Unreadable};
    for d in [BcbDamage::Short, BcbDamage::BadMagic, BcbDamage::BadCrc] {
        assert_eq!(
            Undecodable(BcbFault::Damaged(d)).other_copy(),
            OtherCopy::MayBeWritten,
            "{d:?}"
        );
    }
    for f in [
        BcbForeign::Version { found: 4 },
        BcbForeign::SlotState { found: 9 },
        BcbForeign::SlotId { found: 9 },
        BcbForeign::Confirmed { found: 2 },
        BcbForeign::Tries {
            remaining: 4,
            allowed: 3,
        },
    ] {
        assert_eq!(
            Undecodable(BcbFault::Foreign(f)).other_copy(),
            OtherCopy::NotUnderstood,
            "{f:?}"
        );
    }
    assert_eq!(Unreadable.other_copy(), OtherCopy::NotRead);
}

#[test]
fn bcb_seal_produces_valid_crc() {
    let mut bcb = BootControlBlock::new(1);
    bcb.seal();
    assert!(bcb.is_valid(), "sealed BCB must pass is_valid");
}

#[test]
fn bcb_corrupt_byte_fails_crc() {
    let mut bcb = BootControlBlock::new(1);
    bcb.seal();
    bcb.version ^= 0xFF; // corrupt one byte
    assert!(!bcb.is_valid(), "corrupted BCB must fail is_valid");
}

/// §C, first test, widened: nine of the fifteen non-magic fields are flipped in
/// turn (`tests_decode` flips every bit of the 49 bytes), so one of these left out of
/// `checksum_input` is a failure here rather than a silent hole. `version` above is
/// one of these; the others, including both slots, were unchecked before RFC-0.32-002.
#[test]
fn every_flipped_field_fails_the_crc() {
    let base = {
        let mut bcb = BootControlBlock::new(1);
        bcb.seal();
        bcb
    };
    assert!(base.is_valid());

    let flips: [fn(&mut BootControlBlock); 9] = [
        |b| b.version ^= 0xFF,
        |b| b.generation.0 ^= 0xFF,
        |b| b.active_slot ^= 0xFF,
        |b| b.last_confirmed_slot ^= 0xFF,
        |b| b.candidate_slot ^= 0xFF,
        |b| b.slot_a.state = SlotState::Failed,
        |b| b.slot_a.image_generation ^= 0xFF,
        |b| b.slot_b.remaining_tries ^= 0xFF,
        |b| b.slot_b.tries_allowed ^= 0xFF,
    ];
    for (i, flip) in flips.iter().enumerate() {
        let mut bcb = base;
        flip(&mut bcb);
        assert!(!bcb.is_valid(), "flip {i} was not caught by the CRC");
    }

    // The magic is in the CRC input too, and is not re-sealed here: either check fails this block.
    let mut bcb = base;
    bcb.magic = [0u8; 8];
    assert!(!bcb.is_valid());
}

/// §C, second test: a block sealed by this code validates under this code,
/// and carries the version the bytes belong to.
#[test]
fn bcb_sealed_by_new_code_validates_and_states_its_version() {
    let mut bcb = BootControlBlock::new(9);
    bcb.seal();
    assert!(bcb.is_valid());
    assert_eq!(bcb.version, BOOT_CONTROL_VERSION);
    assert_eq!(BOOT_CONTROL_VERSION, 3);
}

/// §C, third test: the old defect's exact shape. `is_valid` used to checksum
/// `let mut copy = *self` — a struct copy, which is not required to reproduce
/// the padding bytes `seal` saw, so a structurally identical block could fail
/// its own CRC. A copy is now indistinguishable from its original, because
/// neither one's padding is read.
#[test]
fn a_copy_of_a_sealed_block_validates() {
    let mut bcb = BootControlBlock::new(11);
    bcb.seal();
    let copy = bcb;
    assert!(copy.is_valid());
    assert_eq!(copy.checksum_input(), bcb.checksum_input());
    assert_eq!(crc32(&copy.checksum_input()), bcb.crc32);
}

/// The checksum input carries no padding: it is the sum of the named fields,
/// well under the 88 bytes the struct occupies.
#[test]
fn bcb_checksum_input_is_smaller_than_the_struct() {
    assert_eq!(BCB_CHECKSUM_BYTES, 45);
    assert_eq!(core::mem::size_of::<BootControlBlock>(), 88);
}

// ── RFC 023, RFC-0.57-006: the decision's own tests (the exhaustive ones are `tests/mirror_conformance.rs`) ──

#[cfg(test)]
fn sealed(generation: u64) -> BootControlBlock {
    let mut b = BootControlBlock::new(generation);
    b.seal();
    b
}

#[cfg(test)]
fn damaged() -> BcbCopy {
    Err(BcbSectorFault::Undecodable(BcbFault::Damaged(
        BcbDamage::BadCrc,
    )))
}

#[test]
fn decide_bcb_none_valid_when_both_damaged() {
    assert!(matches!(
        decide_bcb(damaged(), damaged()),
        BcbDiskSelection::NoneValid { .. }
    ));
}

#[test]
fn decide_bcb_prefers_only_valid() {
    let good = sealed(1);
    assert!(matches!(
        decide_bcb(Ok(good), damaged()),
        BcbDiskSelection::OnlyDecoded {
            mirror: BcbMirror::A,
            ..
        }
    ));
    assert!(matches!(
        decide_bcb(damaged(), Ok(good)),
        BcbDiskSelection::OnlyDecoded {
            mirror: BcbMirror::B,
            ..
        }
    ));
}

#[test]
fn decide_bcb_higher_generation_wins() {
    let (low, high) = (sealed(2), sealed(5));
    assert!(matches!(
        decide_bcb(Ok(low), Ok(high)),
        BcbDiskSelection::BothDecoded {
            mirror: BcbMirror::B,
            ..
        }
    ));
    assert!(matches!(
        decide_bcb(Ok(high), Ok(low)),
        BcbDiskSelection::BothDecoded {
            mirror: BcbMirror::A,
            ..
        }
    ));
}

#[test]
fn decide_bcb_equal_generation_selects_a() {
    assert!(matches!(
        decide_bcb(Ok(sealed(3)), Ok(sealed(3))),
        BcbDiskSelection::BothDecoded {
            mirror: BcbMirror::A,
            ..
        }
    ));
}

#[cfg(test)]
mod tests_v03;

#[cfg(test)]
mod tests_decode;

#[cfg(test)]
mod disk_bytes_tests {
    //! RFC-0.33-003 D5 / E-055: the bytes `init` writes for a boot-control block.
    use super::*;

    /// **No byte of the block is indeterminate**: the same serialiser run into a
    /// buffer pre-filled with `0x00` and one pre-filled with `0xFF` must agree
    /// everywhere. A byte no named field wrote — struct padding — would show the
    /// fill and make them differ.
    #[test]
    fn no_byte_of_the_boot_control_block_is_indeterminate() {
        let mut bcb = BootControlBlock::new(0x0102_0304_0506_0708);
        bcb.slot_b = SlotInfo {
            state: SlotState::Candidate,
            image_generation: 0x1112_1314_1516_1718,
            confirmed: 1,
            tries_allowed: 5,
            remaining_tries: 4,
        };
        bcb.candidate_slot = 1;
        bcb.seal();
        let (mut a, mut b) = (
            BufSink::<BCB_BYTES>::filled(0x00),
            BufSink::<BCB_BYTES>::filled(0xFF),
        );
        bcb.write_canonical(&mut a);
        bcb.write_canonical(&mut b);
        assert_eq!(
            a.bytes().len(),
            BCB_BYTES,
            "every byte of the block is written"
        );
        assert_eq!(a.bytes(), b.bytes());
    }

    /// What E-055 was, for this structure: the struct is larger than its fields.
    #[test]
    fn the_struct_has_padding_the_serialisation_does_not() {
        assert_eq!(BCB_BYTES, 49);
        assert!(core::mem::size_of::<BootControlBlock>() > BCB_BYTES);
        // `SlotInfo` alone: 12 field bytes in a 24-byte struct.
        assert_eq!(SLOT_INFO_CHECKSUM_BYTES, 12);
        assert!(core::mem::size_of::<SlotInfo>() > SLOT_INFO_CHECKSUM_BYTES);
    }

    /// The CRC covers exactly the bytes written before it, and `crc32` is the
    /// last four: the checksum and the sector are one function.
    #[test]
    fn the_crc_covers_exactly_the_bytes_written_before_it() {
        let mut bcb = BootControlBlock::new(3);
        bcb.seal();
        let e = bcb.encode();
        assert_eq!(&e[..BCB_CHECKSUM_BYTES], &bcb.checksum_input());
        assert_eq!(&e[BCB_CHECKSUM_BYTES..], &bcb.crc32.to_le_bytes());
        assert_eq!(crc32(&e[..BCB_CHECKSUM_BYTES]), bcb.crc32);
    }

    #[test]
    fn the_version_moved_with_the_bytes() {
        assert_eq!(BootControlBlock::new(1).version, 3);
        assert_eq!(
            &BootControlBlock::new(1).encode()[8..10],
            &3u16.to_le_bytes()
        );
    }
}
