//! Property tests of **`fjell_store_format::recovery::recover`** — the function that `init` calls, and not a model of it (RFC-0.57-012 D6, E-209).
//!
//! `crates/fjell-store-model` held six properties of an invented log for 0.6 to 0.57. One of them (S4) wanted the records after a damaged one to be *used*,
//! which STORE-004 forbids and the code that ships does not do; nothing compared the model with the code, so it held. These are the properties that STORE-004
//! and RFC-0.54-001 state, asked of `recover`:
//!
//! 1. **For any log with any damage, the records that are used are exactly those before the first damaged one**, and the report names that record. *Damage*
//!    is a flipped byte **and a whole, valid record from another place** (a record that checks out on its own and whose sequence number is not the one
//!    this place expects -- a transplant, a replay, a stale copy): the oracle counts it as damaged, and `next_record`'s check of the sequence number is what
//!    refuses it. Without that kind, the generator never put one where another belongs, and the property held with the check removed (RFC-0.57-012, review).
//! 2. **No sector is changed.**
//! 3. **A disk that holds something may never be formatted**; and one that holds nothing may.
//!
//! The oracle for 1 is a plain search: the test knows where it put each record and where it damaged a byte, and the first record whose bytes contain a damaged
//! one is the first damaged record. It does not walk the log the way `recover` does.

use fjell_store_format::recovery::{
    LogEnd, MirrorState, ReadFailed, SectorSource, Selection, Verdict, recover,
};
use fjell_store_format::{
    LBA_LOG_START, LBA_SUPERBLOCK_A, LBA_SUPERBLOCK_B, RecordHeader, RecordKind, SECTOR_BYTES,
    StoreSuperblock,
};
use proptest::prelude::*;

const SECTORS: usize = 400;

/// A disk in memory. It can refuse to read one sector. It has **no way to write** through `SectorSource`, so what `recover` leaves behind is the test's to compare.
#[derive(Clone)]
struct Disk {
    sectors: Vec<[u8; SECTOR_BYTES]>,
    refuse: Option<u64>,
}

impl Disk {
    fn blank() -> Self {
        Disk {
            sectors: vec![[0u8; SECTOR_BYTES]; SECTORS],
            refuse: None,
        }
    }
    fn put(&mut self, lba: u64, bytes: &[u8]) {
        for (i, chunk) in bytes.chunks(SECTOR_BYTES).enumerate() {
            self.sectors[lba as usize + i][..chunk.len()].copy_from_slice(chunk);
        }
    }
    /// Write bytes into the log at a byte offset (a record does not begin at a sector).
    fn overwrite(&mut self, byte_in_log: usize, bytes: &[u8]) {
        for (k, b) in bytes.iter().enumerate() {
            let at = byte_in_log + k;
            self.sectors[LBA_LOG_START as usize + at / SECTOR_BYTES][at % SECTOR_BYTES] = *b;
        }
    }
    fn flip(&mut self, byte_in_log: usize, mask: u8) {
        let (s, o) = (byte_in_log / SECTOR_BYTES, byte_in_log % SECTOR_BYTES);
        self.sectors[LBA_LOG_START as usize + s][o] ^= mask;
    }
}

impl SectorSource for Disk {
    fn read_sector(&mut self, lba: u64, out: &mut [u8; SECTOR_BYTES]) -> Result<(), ReadFailed> {
        if self.refuse == Some(lba) {
            return Err(ReadFailed);
        }
        *out = *self.sectors.get(lba as usize).ok_or(ReadFailed)?;
        Ok(())
    }
}

fn superblock(generation: u64, tail: u64) -> StoreSuperblock {
    let mut s = StoreSuperblock::new(generation);
    s.log_tail_seq = tail;
    s.active_checkpoint_seq = tail;
    s.seal();
    s
}

fn record(seq: u64, payload: &[u8]) -> Vec<u8> {
    let mut h = RecordHeader::new(RecordKind::ServiceState, seq, payload.len());
    h.seal(payload);
    let mut v = h.encode().to_vec();
    v.extend_from_slice(payload);
    v
}

fn payload(i: usize, len: usize) -> Vec<u8> {
    (0..len).map(|j| ((i * 31 + j) as u8) ^ 0x5A).collect()
}

/// A formatted, committed store of records with payloads of the given lengths, and the byte span of each record in the log.
fn store(lens: &[usize]) -> (Disk, Vec<(usize, usize)>) {
    let mut d = Disk::blank();
    let mut log = Vec::new();
    let mut spans = Vec::new();
    for (i, &len) in lens.iter().enumerate() {
        let r = record(i as u64 + 1, &payload(i, len));
        spans.push((log.len(), log.len() + r.len()));
        log.extend(r);
    }
    d.put(LBA_SUPERBLOCK_A, &superblock(2, lens.len() as u64).encode());
    d.put(LBA_SUPERBLOCK_B, &superblock(2, lens.len() as u64).encode());
    d.put(LBA_LOG_START, &log);
    (d, spans)
}

/// Payload lengths that straddle sector boundaries: a record that starts mid-sector and ends two sectors later.
fn arb_lens() -> impl Strategy<Value = Vec<usize>> {
    prop::collection::vec(
        prop_oneof![Just(0usize), 1usize..200, 400usize..1300],
        1..=6,
    )
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1_000, ..ProptestConfig::default() })]

    /// **1.** Any damage, anywhere in the committed log: the usable records are those before the first damaged one. A valid record *after* it is not used.
    #[test]
    fn the_records_that_are_used_are_exactly_those_before_the_first_damaged_one(
        lens in arb_lens(),
        // Bytes flipped: none to four. (With a transplant below, none is allowed; without, at least one.)
        damage in prop::collection::vec((any::<prop::sample::Index>(), 1u8..=255), 0..=4),
        // A whole, valid record, with a sequence number that is not the one its place expects, written over the record of that place.
        transplant in prop::option::of((any::<prop::sample::Index>(), prop_oneof![Just(0u64), 1u64..=12, Just(u64::MAX)])),
    ) {
        prop_assume!(!damage.is_empty() || transplant.is_some());
        let (mut d, spans) = store(&lens);
        let total = spans.last().unwrap().1;
        let at: Vec<(usize, u8)> = damage.iter().map(|(ix, m)| (ix.index(total), *m)).collect();
        for (pos, mask) in &at {
            d.flip(*pos, *mask);
        }
        // The record that is written over: it keeps its length and its payload, so every other record stays where it was, and it checks out on its own.
        let mut moved: Option<usize> = None;
        if let Some((ix, seq)) = transplant {
            let i = ix.index(lens.len());
            prop_assume!(seq != i as u64 + 1);
            d.overwrite(spans[i].0, &record(seq, &payload(i, lens[i])));
            moved = Some(i);
        }
        // The plain search: the first record that holds a damaged byte, or that is not the record of its place.
        let first = spans
            .iter()
            .enumerate()
            .position(|(i, &(a, b))| moved == Some(i) || at.iter().any(|(p, _)| *p >= a && *p < b))
            .unwrap();
        let r = recover(&mut d);
        prop_assert!(matches!(r.selection, Selection::Use { .. }), "the superblocks were not touched: {:?}", r.selection);
        let log = r.log.expect("a chosen superblock has a log scan");
        prop_assert_eq!(log.records, first as u64, "records used (the first damaged one is #{})", first + 1);
        prop_assert_eq!(log.prefix_bytes, spans[first].0 as u64);
        match log.end {
            LogEnd::CommittedRecordLost { seq, at_byte, .. } => {
                prop_assert_eq!(seq, first as u64 + 1);
                prop_assert_eq!(at_byte, spans[first].0 as u64);
            }
            other => prop_assert!(false, "a committed record was damaged and the scan ended {:?}", other),
        }
        prop_assert_eq!(r.verdict(), Verdict::Degraded);
    }

    /// The control of 1: with no damage every committed record is used and the store is healthy, so the property above is not one that holds of a reader
    /// that uses nothing.
    #[test]
    fn an_undamaged_log_is_used_whole(lens in arb_lens()) {
        let (mut d, spans) = store(&lens);
        let r = recover(&mut d);
        let log = r.log.expect("a log scan");
        prop_assert_eq!(log.records, lens.len() as u64);
        prop_assert_eq!(log.prefix_bytes, spans.last().unwrap().1 as u64);
        prop_assert_eq!(log.end, LogEnd::Clean);
        prop_assert_eq!(r.verdict(), Verdict::Healthy);
    }

    /// **2.** Recovery changes no sector, whatever the damage, and however many times it runs.
    #[test]
    fn recovery_changes_no_sector(
        lens in arb_lens(),
        damage in prop::collection::vec((any::<prop::sample::Index>(), 1u8..=255), 0..=4),
        mirror_damage in prop::option::of((0usize..50, 1u8..=255, any::<bool>())),
    ) {
        let (mut d, spans) = store(&lens);
        let total = spans.last().unwrap().1;
        for (ix, m) in &damage {
            d.flip(ix.index(total), *m);
        }
        if let Some((off, mask, a)) = mirror_damage {
            let lba = if a { LBA_SUPERBLOCK_A } else { LBA_SUPERBLOCK_B };
            d.sectors[lba as usize][off] ^= mask;
        }
        let before = d.sectors.clone();
        let _ = recover(&mut d);
        let _ = recover(&mut d);
        prop_assert!(d.sectors == before, "a sector changed");
    }
}

// ── 3. A disk that holds something is never formatted ─────────────────────────────

#[derive(Clone, Copy, Debug)]
enum Mirror {
    Blank,
    Valid(u64),
    /// Bytes that are not a superblock of this project (another magic).
    Noise(u8),
    /// A superblock whose checksum holds and which declares another version: its log may be elsewhere.
    AnotherVersion,
}

fn mirror_sector(m: Mirror) -> Vec<u8> {
    match m {
        Mirror::Blank => vec![0u8; SECTOR_BYTES],
        Mirror::Valid(g) => superblock(g, 0).encode().to_vec(),
        Mirror::Noise(b) => vec![b | 1; 64],
        Mirror::AnotherVersion => {
            let mut s = superblock(3, 0);
            s.version = 9;
            s.seal();
            s.encode().to_vec()
        }
    }
}

fn arb_mirror() -> impl Strategy<Value = Mirror> {
    prop_oneof![
        Just(Mirror::Blank),
        (1u64..5).prop_map(Mirror::Valid),
        any::<u8>().prop_map(Mirror::Noise),
        Just(Mirror::AnotherVersion),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2_000, ..ProptestConfig::default() })]

    /// **3.** `may_format` is true **exactly when** no mirror is valid, none declares another version, no sector needed was refused, and the log's first sector is
    /// entirely zero. The right-hand side is worked out from what the test wrote, and not from `recover`.
    #[test]
    fn a_disk_that_holds_something_is_never_formatted(
        a in arb_mirror(),
        b in arb_mirror(),
        head in prop_oneof![Just(None), (0usize..SECTOR_BYTES, 1u8..=255).prop_map(Some)],
        refuse in prop::option::of(prop_oneof![Just(LBA_SUPERBLOCK_A), Just(LBA_SUPERBLOCK_B), Just(LBA_LOG_START)]),
    ) {
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &mirror_sector(a));
        d.put(LBA_SUPERBLOCK_B, &mirror_sector(b));
        if let Some((off, byte)) = head {
            d.sectors[LBA_LOG_START as usize][off] = byte;
        }
        d.refuse = refuse;
        let r = recover(&mut d);
        let holds_something = |m: Mirror, lba: u64| {
            d.refuse == Some(lba) || matches!(m, Mirror::Valid(_) | Mirror::AnotherVersion)
        };
        let may = !holds_something(a, LBA_SUPERBLOCK_A)
            && !holds_something(b, LBA_SUPERBLOCK_B)
            && head.is_none()
            && d.refuse != Some(LBA_LOG_START);
        prop_assert_eq!(r.verdict().may_format(), may, "a={:?} b={:?} head={:?} refuse={:?} -> {:?}", a, b, head, refuse, r.verdict());
        if !may {
            prop_assert!(r.verdict() != Verdict::NothingToKeep);
        }
        // A disk with a valid mirror is never `NothingToKeep` whatever is in the log.
        if matches!(r.a, MirrorState::Valid(_)) || matches!(r.b, MirrorState::Valid(_)) {
            prop_assert!(!r.verdict().may_format());
        }
    }
}

/// Both mirrors blank and a log that was never written: the one disk that may be formatted. Without this, the property above could hold of a `recover` that
/// never permits it.
#[test]
fn a_disk_never_written_may_be_formatted() {
    let mut d = Disk::blank();
    assert!(recover(&mut d).verdict().may_format());
}
