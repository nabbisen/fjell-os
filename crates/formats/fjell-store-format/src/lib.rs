//! Persistent append-only state store format for Fjell OS M6 -- **and, since 0.53, the one place that reads it back.**
//!
//! # Who validates the store, and with what authority (0.53, decided before any validator code)
//!
//! **This crate does, and it has none.** [`recovery`] is a pure function of the bytes it is handed: it holds no capability, owns no device,
//! and **has no write path at all** -- its result is a [`recovery::Recovery`] value and a printable report, never an action. Three
//! reasons, each of which is a property of the design and not a caveat:
//!
//! 1. **A driver must not parse what it transports.** `storaged` moves blocks; a driver that understands the store's structure has been
//!    given a reason to, and the capability model is meant to mean that the thing holding the device is not the thing deciding what the
//!    bytes *say*. The validator therefore lives where the format lives, and `storaged` stays ignorant of it.
//! 2. **Reading is not a new authority.** Whoever calls `storaged` already holds the one endpoint capability that lets it read a sector
//!    (today `init`; `bootctl` holds one too, confined to the two boot-control sectors); validating the sectors it received is computation over bytes it already has. No grant is added.
//! 3. **A recovery that cannot write cannot destroy.** The unrecoverable worst case -- discarding bytes that could not be parsed -- is
//!    not *forbidden* here, it is *unexpressible*: the API returns where the usable prefix ends and where the rest begins, and the
//!    only variant of [`recovery::Verdict`] that permits formatting is `NothingToKeep`: **no mirror valid or declaring another version
//!    or layout, no read failed, and every byte of the log's first sector zero**. A damaged store with anything in that sector is
//!    `Unrecoverable`, as is one written for another version or layout, and the caller is told so.
//!
//! The service that *drives* it (today `init` and, for the boot-control sectors only, `bootctl` are its clients) is a later choice; this crate is the same either way.
#![no_std]
#[cfg(test)]
extern crate std;

pub mod recovery;

use fjell_canon::{BufSink, Canon};

// ── CRC32 (RFC 008) ───────────────────────────────────────────────────────────
/// Compute CRC-32/ISO-HDLC: the CRC-32 of IEEE 802.3, zlib and PNG (polynomial 0x04C11DB7, reflected 0xEDB88320; check value `crc32(b"123456789") == 0xCBF43926`).
/// **Not Castagnoli** (CRC-32C, reflected 0x82F63B78), which an earlier comment here said.
pub fn crc32(data: &[u8]) -> u32 {
    let mut c = Crc32::new();
    c.update(data);
    c.finish()
}

/// CRC32 as a running state, for a checksum over bytes that arrive in pieces (a record's header, then its payload sector by sector).
/// [`crc32`] is this over one piece -- one computation, so the two cannot disagree.
#[derive(Clone, Copy, Debug)]
pub struct Crc32(u32);

impl Crc32 {
    pub const fn new() -> Self {
        Crc32(0xFFFF_FFFF)
    }
    pub fn update(&mut self, data: &[u8]) {
        let mut crc = self.0;
        for &b in data {
            crc ^= b as u32;
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
        self.0 = crc;
    }
    pub fn finish(self) -> u32 {
        !self.0
    }
}

impl Default for Crc32 {
    fn default() -> Self {
        Self::new()
    }
}

/// Bytes in a sector: the unit the store is read and written in.
pub const SECTOR_BYTES: usize = 512;

/// The largest record (header and payload) a reader will accept. A length above this is not a record's: it is read as damage, and the
/// scan stops rather than trusting it to size a read. **Chosen at 0.53**; no writer produces anything near it today.
pub const MAX_RECORD_BYTES: usize = 64 * 1024;

pub const STORE_MAGIC: [u8; 8] = *b"FJSTORE\0";
pub const RECORD_MAGIC: u32 = 0x464A_4C52; // "FJLR"

/// On-disk version of `StoreSuperblock`.
///
/// 2 (RFC-0.32-002): the CRC is computed over an explicit field serialisation
/// rather than over the struct's memory, so the checksum bytes differ from
/// version 1's for an otherwise identical block.
///
/// 3 (RFC-0.33-003 D5, E-055): **the bytes written to the sector are that same
/// serialisation**, not a view of the struct's memory. Through version 2 `init`
/// wrote `size_of::<StoreSuperblock>()` bytes — 64 — of which 14 were compiler
/// padding whose value nothing defined; the block is now 50 named,
/// little-endian bytes (`SUPERBLOCK_BYTES`) and the rest of the sector is zero.
/// Nothing reads a superblock back from disk, so no data is migrated.
///
/// 0.53: something does now -- [`StoreSuperblock::decode`] -- and the version did not move, because no byte did.
pub const STORE_SUPERBLOCK_VERSION: u16 = 3;

pub const LBA_BOOT_CTL_A_START: u64 = 1;
pub const LBA_BOOT_CTL_A_END: u64 = 32;
pub const LBA_BOOT_CTL_B_START: u64 = 33;
pub const LBA_BOOT_CTL_B_END: u64 = 64;
pub const LBA_SUPERBLOCK_A: u64 = 65;
pub const LBA_SUPERBLOCK_B: u64 = 129;
pub const LBA_LOG_START: u64 = 193;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoreSuperblock {
    pub magic: [u8; 8],
    pub version: u16,
    pub generation: u64,
    pub sector_size: u32,
    pub log_start_lba: u64,
    pub log_tail_seq: u64,
    pub active_checkpoint_seq: u64,
    pub crc32: u32,
}

/// Width of `StoreSuperblock`'s checksum serialisation: every field except
/// `crc32`, summed by hand so a field added without a line in
/// `write_covered` fails the `assert_eq!` in the tests.
const SUPERBLOCK_CHECKSUM_BYTES: usize = 8 + 2 + 8 + 4 + 8 + 8 + 8;

/// Width of a serialised `StoreSuperblock`: the checksummed fields and `crc32`.
pub const SUPERBLOCK_BYTES: usize = SUPERBLOCK_CHECKSUM_BYTES + 4;

impl StoreSuperblock {
    pub fn new(generation: u64) -> Self {
        StoreSuperblock {
            magic: STORE_MAGIC,
            version: STORE_SUPERBLOCK_VERSION,
            generation,
            sector_size: 512,
            log_start_lba: LBA_LOG_START,
            log_tail_seq: 0,
            active_checkpoint_seq: 0,
            crc32: 0,
        }
    }

    /// Every field the CRC covers, named, little-endian, in declaration order,
    /// with `crc32` itself excluded.
    ///
    /// This is the serialisation, not a view of the struct's memory. It
    /// contains no padding, so it does not depend on the layout the compiler
    /// chose, and `seal` and `is_valid` cannot disagree about what it holds.
    pub fn write_covered(&self, c: &mut dyn Canon) {
        c.bytes("magic", &self.magic);
        c.u16("version", self.version);
        c.u64("generation", self.generation);
        c.u32("sector_size", self.sector_size);
        c.u64("log_start_lba", self.log_start_lba);
        c.u64("log_tail_seq", self.log_tail_seq);
        c.u64("active_checkpoint_seq", self.active_checkpoint_seq);
    }

    /// The whole on-disk block: [`Self::write_covered`], then `crc32`. **This is
    /// the function the sector is written from and the frozen schema is
    /// generated from** — one description, read two ways.
    pub fn write_canonical(&self, c: &mut dyn Canon) {
        self.write_covered(c);
        c.u32("crc32", self.crc32);
    }

    /// The bytes to put on disk: every field, named, no padding. The caller
    /// zero-fills the rest of the sector explicitly.
    pub fn encode(&self) -> [u8; SUPERBLOCK_BYTES] {
        let mut sink = BufSink::<SUPERBLOCK_BYTES>::new();
        self.write_canonical(&mut sink);
        debug_assert_eq!(sink.len(), SUPERBLOCK_BYTES);
        *sink
            .bytes()
            .first_chunk::<SUPERBLOCK_BYTES>()
            .expect("full")
    }

    /// The bytes the CRC is computed over.
    fn checksum_input(&self) -> [u8; SUPERBLOCK_CHECKSUM_BYTES] {
        let mut sink = BufSink::<SUPERBLOCK_CHECKSUM_BYTES>::new();
        self.write_covered(&mut sink);
        debug_assert_eq!(sink.len(), SUPERBLOCK_CHECKSUM_BYTES);
        *sink
            .bytes()
            .first_chunk::<SUPERBLOCK_CHECKSUM_BYTES>()
            .expect("full")
    }

    /// Compute and store CRC32 (RFC 008).  Call before writing to disk.
    pub fn seal(&mut self) {
        self.crc32 = crc32(&self.checksum_input());
    }

    /// Returns true if magic is correct AND CRC32 matches (RFC 008).
    pub fn is_valid(&self) -> bool {
        self.magic == STORE_MAGIC && crc32(&self.checksum_input()) == self.crc32
    }

    /// **The parse direction** (0.53): the superblock `bytes` hold, or **the first reason they are not one**. The inverse of
    /// [`Self::encode`] -- the same fields, in the same order, little-endian -- plus the checks a reader needs and a writer does not:
    /// the magic, the version, the CRC over the covered fields, and the geometry this reader can honour.
    ///
    /// Checked in that order, so a block from another format version reports `BadVersion` and not a CRC that was never going to match,
    /// and the CRC is checked **before** the geometry, so a field is not interpreted until the block that carries it is known whole.
    /// `bytes` may be a whole sector: only the first [`SUPERBLOCK_BYTES`] are read.
    pub fn decode(bytes: &[u8]) -> Result<Self, SuperblockFault> {
        let b = bytes
            .first_chunk::<SUPERBLOCK_BYTES>()
            .ok_or(SuperblockFault::Short)?;
        let mut r = Reader(b, 0);
        let sb = StoreSuperblock {
            magic: r.array(),
            version: r.u16(),
            generation: r.u64(),
            sector_size: r.u32(),
            log_start_lba: r.u64(),
            log_tail_seq: r.u64(),
            active_checkpoint_seq: r.u64(),
            crc32: r.u32(),
        };
        if sb.magic != STORE_MAGIC {
            return Err(SuperblockFault::BadMagic);
        }
        if sb.version != STORE_SUPERBLOCK_VERSION {
            return Err(SuperblockFault::BadVersion { found: sb.version });
        }
        if crc32(&sb.checksum_input()) != sb.crc32 {
            return Err(SuperblockFault::BadCrc);
        }
        if sb.sector_size as usize != SECTOR_BYTES || sb.log_start_lba != LBA_LOG_START {
            return Err(SuperblockFault::BadGeometry);
        }
        Ok(sb)
    }
}

/// Why a block is not a usable superblock. One reason, the first the checks in [`StoreSuperblock::decode`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuperblockFault {
    /// Fewer than [`SUPERBLOCK_BYTES`] bytes.
    Short,
    BadMagic,
    BadVersion {
        found: u16,
    },
    BadCrc,
    /// A well-formed block (the CRC holds) that describes a layout this reader does not use: another sector size, or a log that
    /// starts elsewhere.
    BadGeometry,
}

/// A little-endian cursor over a fixed byte array. Private: the format's fields are read through `decode`, not through this.
struct Reader<'a, const N: usize>(&'a [u8; N], usize);

impl<const N: usize> Reader<'_, N> {
    fn array<const K: usize>(&mut self) -> [u8; K] {
        let out = *self.0[self.1..].first_chunk::<K>().expect("sized by N");
        self.1 += K;
        out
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
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordHeader {
    pub magic: u32,
    pub version: u16,
    pub kind: u16,
    pub seq: u64,
    pub total_len: u32,
    pub crc32: u32,
}

/// Width of a serialised `RecordHeader`: 4 + 2 + 2 + 8 + 4 + 4. It has no
/// padding, so this equals `size_of::<RecordHeader>()` — a test says so with the
/// field offsets rather than assuming it.
pub const RECORD_HEADER_BYTES: usize = 4 + 2 + 2 + 8 + 4 + 4;

/// The header bytes the record checksum covers: every field before `crc32`, which is last.
pub const RECORD_HEADER_COVERED_BYTES: usize = RECORD_HEADER_BYTES - 4;

/// On-disk version of `RecordHeader`. **Unchanged by RFC-0.33-003**: unlike
/// `StoreSuperblock` this header has no padding, so the bytes the serialiser
/// writes are the bytes the old struct view wrote (checked in the tests by field
/// offset), and D4's "version moves where bytes moved" does not apply.
///
/// **2 (0.53): the `crc32` field is computed.** Through version 1 it was written as `0` and nothing computed or checked it, while the
/// ADR and the format inventory both said *"CRC32 per record"* -- a record could not be told from a corrupted one. The layout did not
/// change; the **meaning of four bytes did**, which is what a version is for. A version-1 record is read as `BadVersion`, not as a
/// record whose checksum happens to be zero. Nothing read one back, so no data is migrated (the 0.33 precedent for the superblock).
pub const RECORD_HEADER_VERSION: u16 = 2;

impl RecordHeader {
    pub fn new(kind: RecordKind, seq: u64, payload_len: usize) -> Self {
        RecordHeader {
            magic: RECORD_MAGIC,
            version: RECORD_HEADER_VERSION,
            kind: kind as u16,
            seq,
            total_len: (RECORD_HEADER_BYTES + payload_len) as u32,
            crc32: 0,
        }
    }
    /// The magic only. **This is not "the record is intact"**: the checksum covers the payload too, so only
    /// [`recovery`] -- which has the payload -- can say that.
    pub fn is_valid(&self) -> bool {
        self.magic == RECORD_MAGIC
    }

    /// The running checksum after this header's own covered bytes -- every field before `crc32`, as [`Self::encode`] writes them. A record's
    /// checksum is this, then the payload.
    pub fn checksum_start(&self) -> Crc32 {
        let mut c = Crc32::new();
        c.update(&self.encode()[..RECORD_HEADER_COVERED_BYTES]);
        c
    }

    /// Compute and store the record's checksum: the header's covered bytes, then `payload`. Call after [`Self::new`] and before
    /// writing. `payload.len()` must be the length `new` was given.
    pub fn seal(&mut self, payload: &[u8]) {
        debug_assert_eq!(
            self.total_len as usize,
            RECORD_HEADER_BYTES + payload.len(),
            "sealed with a different payload than the header was made for"
        );
        let mut c = self.checksum_start();
        c.update(payload);
        self.crc32 = c.finish();
    }

    /// **The parse direction** for a header: the header `bytes` hold, or the first reason they are not one. Checks the magic, the
    /// version, that `kind` is one this reader knows, and that `total_len` is a plausible record length. It cannot check the checksum
    /// (that needs the payload) nor the sequence number (that needs the previous record): [`recovery`] does both.
    pub fn decode(bytes: &[u8]) -> Result<Self, RecordFault> {
        let b = bytes
            .first_chunk::<RECORD_HEADER_BYTES>()
            .ok_or(RecordFault::Short)?;
        let mut r = Reader(b, 0);
        let h = RecordHeader {
            magic: r.u32(),
            version: r.u16(),
            kind: r.u16(),
            seq: r.u64(),
            total_len: r.u32(),
            crc32: r.u32(),
        };
        if h.magic != RECORD_MAGIC {
            return Err(RecordFault::BadMagic);
        }
        if h.version != RECORD_HEADER_VERSION {
            return Err(RecordFault::BadVersion { found: h.version });
        }
        if RecordKind::from_u16(h.kind).is_none() {
            return Err(RecordFault::BadKind { found: h.kind });
        }
        if (h.total_len as usize) < RECORD_HEADER_BYTES || h.total_len as usize > MAX_RECORD_BYTES {
            return Err(RecordFault::BadLength { found: h.total_len });
        }
        Ok(h)
    }

    /// Every field, named, little-endian, in declaration order. **The function
    /// the header is written from and its frozen schema is generated from.**
    ///
    /// `crc32` is written as it stands: `0` until [`Self::seal`] computes it (version 2).
    pub fn write_canonical(&self, c: &mut dyn Canon) {
        c.u32("magic", self.magic);
        c.u16("version", self.version);
        c.u16("kind", self.kind);
        c.u64("seq", self.seq);
        c.u32("total_len", self.total_len);
        c.u32("crc32", self.crc32);
    }

    /// The bytes to put on disk: every field, named, no padding.
    pub fn encode(&self) -> [u8; RECORD_HEADER_BYTES] {
        let mut sink = BufSink::<RECORD_HEADER_BYTES>::new();
        self.write_canonical(&mut sink);
        debug_assert_eq!(sink.len(), RECORD_HEADER_BYTES);
        *sink
            .bytes()
            .first_chunk::<RECORD_HEADER_BYTES>()
            .expect("full")
    }
}

#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordKind {
    AuditEvent = 1,
    ConfigSnapshot = 2,
    ServiceState = 3,
    DeviceInventory = 4,
    StoreCheckpoint = 5,
    UpgradeTransaction = 6,
    BootControlEvent = 7,
    PowerTelemetry = 8,
}

impl RecordKind {
    /// The kind a stored `u16` names, or `None` for a number no writer uses.
    pub fn from_u16(v: u16) -> Option<Self> {
        Some(match v {
            1 => RecordKind::AuditEvent,
            2 => RecordKind::ConfigSnapshot,
            3 => RecordKind::ServiceState,
            4 => RecordKind::DeviceInventory,
            5 => RecordKind::StoreCheckpoint,
            6 => RecordKind::UpgradeTransaction,
            7 => RecordKind::BootControlEvent,
            8 => RecordKind::PowerTelemetry,
            _ => return None,
        })
    }
}

/// Why a header (or the record it heads) is not usable. The first thing found wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordFault {
    /// Fewer than [`RECORD_HEADER_BYTES`] bytes.
    Short,
    BadMagic,
    BadVersion {
        found: u16,
    },
    BadKind {
        found: u16,
    },
    /// `total_len` is below the header's own size or above [`MAX_RECORD_BYTES`].
    BadLength {
        found: u32,
    },
    /// A readable header, but not the next in the sequence.
    BadSeq {
        expected: u64,
        found: u64,
    },
    /// The checksum over the header and payload does not match the one stored.
    BadCrc,
    /// The device refused a read the record needed.
    Unreadable,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The seeds of `fuzz/corpora/store_recover` (RFC-0.57-012 Part 2, CHECK-022), in the layout the target reads: superblock A, superblock B, then the log.
    /// They are written from the real encoders, so a change to the format fails here until they are written again:
    /// `FJELL_WRITE_SEEDS=1 cargo test -p fjell-store-format the_fuzz_seeds`.
    #[test]
    #[cfg_attr(
        miri,
        ignore = "reads the seed files, and Miri opens no file; every ordinary run does it"
    )]
    fn the_fuzz_seeds_are_a_store_that_recovers_a_store_with_a_damaged_record_and_a_blank_one() {
        fn sector(bytes: &[u8]) -> std::vec::Vec<u8> {
            let mut v = std::vec![0u8; SECTOR_BYTES];
            v[..bytes.len()].copy_from_slice(bytes);
            v
        }
        let mut log = std::vec::Vec::new();
        for seq in 1..=3u64 {
            let payload: std::vec::Vec<u8> = (0..40 + 20 * seq as usize)
                .map(|i| (i as u8) ^ 0x5A)
                .collect();
            let mut h = RecordHeader::new(RecordKind::ServiceState, seq, payload.len());
            h.seal(&payload);
            log.extend_from_slice(&h.encode());
            log.extend_from_slice(&payload);
        }
        log.resize(log.len().div_ceil(SECTOR_BYTES) * SECTOR_BYTES, 0);
        let superblock = |generation: u64| {
            let mut sb = StoreSuperblock::new(generation);
            sb.log_tail_seq = 3;
            sb.active_checkpoint_seq = 3;
            sb.seal();
            sector(&sb.encode())
        };
        let disk =
            |a: std::vec::Vec<u8>, b: std::vec::Vec<u8>, log: &[u8]| [a, b, log.to_vec()].concat();
        let clean = disk(superblock(2), superblock(2), &log);
        let mut damaged_log = log.clone();
        damaged_log[RECORD_HEADER_BYTES + 90] ^= 0x01; // inside the second record's payload
        let damaged = disk(superblock(2), superblock(1), &damaged_log);
        let blank = std::vec![0u8; 2 * SECTOR_BYTES];
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fuzz/corpora/store_recover");
        for (name, want) in [
            ("clean-store", &clean),
            ("damaged-record", &damaged),
            ("blank-disk", &blank),
        ] {
            let path = dir.join(name);
            if std::env::var_os("FJELL_WRITE_SEEDS").is_some() {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(&path, want).unwrap();
            }
            let got = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(
                &got,
                want,
                "{} is not what the encoders write",
                path.display()
            );
        }
        assert_ne!(clean, damaged);
    }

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

    /// The running state over pieces is the checksum over the whole (the record's header, then its payload sector by sector).
    #[test]
    fn crc32_in_pieces_is_crc32_of_the_whole() {
        let mut c = Crc32::new();
        c.update(b"1234");
        c.update(b"");
        c.update(b"56789");
        assert_eq!(c.finish(), 0xCBF4_3926);
    }

    /// §C, second test: a block sealed by this code validates under this code.
    #[test]
    fn sealed_superblock_is_valid() {
        let mut sb = StoreSuperblock::new(7);
        sb.seal();
        assert!(sb.is_valid(), "a sealed superblock must pass is_valid");
        assert_eq!(sb.version, STORE_SUPERBLOCK_VERSION);
    }

    /// §C, first test: seal, flip one field, and is_valid rejects it. Every
    /// field in the serialisation is flipped in turn, so a field left out of
    /// `checksum_input` is a failure here rather than a silent hole.
    #[test]
    fn one_flipped_field_fails_the_crc() {
        let base = {
            let mut sb = StoreSuperblock::new(7);
            sb.seal();
            sb
        };
        assert!(base.is_valid());

        let flips: [fn(&mut StoreSuperblock); 6] = [
            |sb| sb.version ^= 0xFF,
            |sb| sb.generation ^= 0xFF,
            |sb| sb.sector_size ^= 0xFF,
            |sb| sb.log_start_lba ^= 0xFF,
            |sb| sb.log_tail_seq ^= 0xFF,
            |sb| sb.active_checkpoint_seq ^= 0xFF,
        ];
        for (i, flip) in flips.iter().enumerate() {
            let mut sb = base;
            flip(&mut sb);
            assert!(!sb.is_valid(), "flip {i} was not caught by the CRC");
        }

        // The magic is rejected by its own check, not by the CRC.
        let mut sb = base;
        sb.magic = [0u8; 8];
        assert!(!sb.is_valid());
    }

    /// §C, third test: the old defect's exact shape. `is_valid` used to
    /// checksum `let mut copy = *self` — a struct copy, which is not
    /// required to reproduce the padding bytes `seal` saw, so a structurally
    /// identical block could fail its own CRC. A copy is now indistinguishable
    /// from its original, because neither one's padding is read.
    #[test]
    fn a_copy_of_a_sealed_block_validates() {
        let mut sb = StoreSuperblock::new(11);
        sb.seal();
        let copy = sb;
        assert!(copy.is_valid());
        assert_eq!(copy.checksum_input(), sb.checksum_input());
        assert_eq!(crc32(&copy.checksum_input()), sb.crc32);
    }

    /// The checksum input carries no padding: its width is the sum of the
    /// named fields, which is smaller than the struct it came from.
    #[test]
    fn checksum_input_is_smaller_than_the_struct() {
        assert_eq!(SUPERBLOCK_CHECKSUM_BYTES, 46);
        assert!(SUPERBLOCK_CHECKSUM_BYTES < core::mem::size_of::<StoreSuperblock>());
    }

    // ── RFC-0.33-003 D5 / E-055: the bytes on disk ─────────────────────────────

    /// **No byte of the block is indeterminate.** Not "it round-trips": the same
    /// serialiser is run into a buffer pre-filled with `0x00` and into one
    /// pre-filled with `0xFF`, and the two outputs must agree everywhere. A byte
    /// that no named field wrote — which is what padding copied out of a struct
    /// is — would show the fill and make them differ (`fjell-canon` has the
    /// control that proves that).
    #[test]
    fn no_byte_of_the_superblock_is_indeterminate() {
        let mut sb = StoreSuperblock::new(0x0102_0304_0506_0708);
        sb.log_tail_seq = 0x1112_1314_1516_1718;
        sb.active_checkpoint_seq = 0x2122_2324_2526_2728;
        sb.seal();
        let (mut a, mut b) = (
            BufSink::<SUPERBLOCK_BYTES>::filled(0x00),
            BufSink::<SUPERBLOCK_BYTES>::filled(0xFF),
        );
        sb.write_canonical(&mut a);
        sb.write_canonical(&mut b);
        assert_eq!(
            a.bytes().len(),
            SUPERBLOCK_BYTES,
            "every byte of the block is written"
        );
        assert_eq!(a.bytes(), b.bytes());
    }

    #[test]
    fn no_byte_of_the_record_header_is_indeterminate() {
        let h = RecordHeader::new(RecordKind::ServiceState, 0x0102_0304_0506_0708, 9);
        let (mut a, mut b) = (
            BufSink::<RECORD_HEADER_BYTES>::filled(0x00),
            BufSink::<RECORD_HEADER_BYTES>::filled(0xFF),
        );
        h.write_canonical(&mut a);
        h.write_canonical(&mut b);
        assert_eq!(a.bytes().len(), RECORD_HEADER_BYTES);
        assert_eq!(a.bytes(), b.bytes());
    }

    /// What E-055 was: the struct HAS padding, and the old write copied it.
    /// Fourteen of the superblock's 64 in-memory bytes are padding; the
    /// serialisation is the 50 that are fields.
    #[test]
    fn the_struct_has_padding_the_serialisation_does_not() {
        assert_eq!(core::mem::size_of::<StoreSuperblock>(), 64);
        assert_eq!(SUPERBLOCK_BYTES, 50);
        assert_eq!(
            core::mem::size_of::<StoreSuperblock>() - SUPERBLOCK_BYTES,
            14
        );
        // The padding is where it always was: `generation` does not start at 10.
        assert_eq!(core::mem::offset_of!(StoreSuperblock, generation), 16);
    }

    /// `RecordHeader` has none, which is why its version did not move: the bytes
    /// the serialiser writes are the offsets the struct always had.
    #[test]
    fn the_record_header_has_no_padding_so_its_bytes_did_not_change() {
        assert_eq!(core::mem::size_of::<RecordHeader>(), RECORD_HEADER_BYTES);
        assert_eq!(core::mem::offset_of!(RecordHeader, magic), 0);
        assert_eq!(core::mem::offset_of!(RecordHeader, version), 4);
        assert_eq!(core::mem::offset_of!(RecordHeader, kind), 6);
        assert_eq!(core::mem::offset_of!(RecordHeader, seq), 8);
        assert_eq!(core::mem::offset_of!(RecordHeader, total_len), 16);
        assert_eq!(core::mem::offset_of!(RecordHeader, crc32), 20);
        let h = RecordHeader::new(RecordKind::AuditEvent, 5, 0);
        let e = h.encode();
        assert_eq!(&e[0..4], &RECORD_MAGIC.to_le_bytes());
        assert_eq!(&e[8..16], &5u64.to_le_bytes());
        assert_eq!(&e[16..20], &(RECORD_HEADER_BYTES as u32).to_le_bytes());
    }

    /// The CRC covers exactly the serialised bytes before `crc32`, and `crc32`
    /// is the last four bytes: the checksum and the sector cannot disagree
    /// about what a block contains, because they are one function.
    #[test]
    fn the_crc_covers_exactly_the_bytes_written_before_it() {
        let mut sb = StoreSuperblock::new(9);
        sb.seal();
        let e = sb.encode();
        assert_eq!(&e[..SUPERBLOCK_CHECKSUM_BYTES], &sb.checksum_input());
        assert_eq!(&e[SUPERBLOCK_CHECKSUM_BYTES..], &sb.crc32.to_le_bytes());
        assert_eq!(crc32(&e[..SUPERBLOCK_CHECKSUM_BYTES]), sb.crc32);
    }

    /// The version moved because the bytes moved.
    #[test]
    fn the_superblock_version_moved_with_its_bytes() {
        assert_eq!(STORE_SUPERBLOCK_VERSION, 3);
        assert_eq!(StoreSuperblock::new(1).version, 3);
        assert_eq!(
            RecordHeader::new(RecordKind::AuditEvent, 1, 0).version,
            RECORD_HEADER_VERSION
        );
    }
}
