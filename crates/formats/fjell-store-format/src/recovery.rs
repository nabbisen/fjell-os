//! **Reading the store back, and deciding what to trust** (0.53). Pure: bytes in, a [`Recovery`] out. Nothing here writes, because
//! nothing here *can* -- see the crate documentation for who validates the store and why that is safe.
//!
//! # What the format says, made exact
//!
//! The layout is `ADR-0007`'s: two superblock mirrors (LBA 65 and 129) and an append-only log from LBA 193. Reading it back needs three
//! facts the ADR implies and the writer never had to state, so they are stated here and tested:
//!
//! * **The superblock's `log_tail_seq` is the commit point**: the sequence number of the last record the superblock vouches for. `init`
//!   appends a record and *then* writes the superblock that names it, so a record past the commit point is one whose commit never
//!   happened. (`init` does exactly this today: record 1, then a superblock with `log_tail_seq = 1`.)
//! * **Records are contiguous from `log_start_lba`, sequence numbers start at 1 and rise by 1**, each `total_len` bytes, header first,
//!   across sector boundaries, with no padding. A record's checksum covers its header (before the checksum field) and its payload.
//! * **Recovery chooses the mirror with the higher valid generation** (ADR-0007). A mirror that is not valid is never chosen, whatever
//!   generation it claims.
//!
//! # The four properties, as the policy decides them
//!
//! | Property | What the policy does |
//! |---|---|
//! | **A corrupt record is rejected** | A record at or before the commit point that fails any check ([`RecordFault`]) ends the usable prefix. It is **named** (sequence, byte offset, fault); it and everything after it is *kept*, not used. |
//! | **A partial tail is ignored** | Bytes after the commit point that are not a committed record -- torn, or complete but never committed -- are **not part of the recovered state**, are reported with where they start, and are kept. |
//! | **A bad superblock mirror is rejected** | A mirror that fails [`StoreSuperblock::decode`] is never chosen, is reported with the fault, and is left as found. A valid mirror with an older generation is *stale*: not chosen, reported, not damage. |
//! | **The valid prefix is recovered** | Records `1..n` that checked out are the recovered state; [`LogScan::prefix_bytes`] is where they end. |
//!
//! # What it never does
//!
//! It never reports a store with something to lose as formattable. [`Verdict::NothingToKeep`] -- the only verdict for which
//! [`Verdict::may_format`] is true -- requires that **no mirror is valid, no mirror declares a version or layout this reader does not
//! use, no read failed, and the log's first sector is entirely zero** (RFC-0.54-001 D10, D12). That covers a disk never written and a
//! first format cut short before its log; it does not cover blank or damaged mirrors over a log that holds anything, a superblock
//! written for another version or geometry (whose log is not where this reader looks), nor any sector the device refused: those are
//! [`Verdict::Unrecoverable`].
//! And every rejection and every ignored region is a line in [`Recovery::report`]: a healthy store and a damaged one do not look alike.

use crate::{
    Crc32, LBA_LOG_START, LBA_SUPERBLOCK_A, LBA_SUPERBLOCK_B, RECORD_HEADER_BYTES, RecordFault,
    RecordHeader, SECTOR_BYTES, StoreSuperblock, SuperblockFault,
};
use core::fmt;

/// Where the sectors come from. A device (through whatever service owns it), or a buffer in a test. **Reads only**: there is no
/// method here that could change a sector.
pub trait SectorSource {
    fn read_sector(&mut self, lba: u64, out: &mut [u8; SECTOR_BYTES]) -> Result<(), ReadFailed>;
}

/// The device refused a read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadFailed;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    A,
    B,
}

impl Which {
    pub fn lba(self) -> u64 {
        match self {
            Which::A => LBA_SUPERBLOCK_A,
            Which::B => LBA_SUPERBLOCK_B,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Which::A => "A",
            Which::B => "B",
        }
    }
}

/// What one mirror sector holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MirrorState {
    Valid(StoreSuperblock),
    /// Every byte of the sector is zero.
    Blank,
    /// Bytes are there and they are not a valid superblock.
    Rejected(SuperblockFault),
    /// The device refused the read.
    Unreadable,
}

/// How the chosen mirror relates to the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agreement {
    /// The other mirror is not valid (blank, rejected or unreadable).
    OnlyValid,
    /// Both valid; this one has the higher generation.
    HigherGeneration,
    /// Both valid with the same generation. `identical`: their bytes are the same too.
    SameGeneration { identical: bool },
}

/// This reader's first log sector, looked at only when **no mirror is valid**. It says nothing about a log at another geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogHead {
    /// Every byte of it is zero.
    Empty,
    NotEmpty,
    /// The device refused the read. Not [`LogHead::Empty`].
    Unreadable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Use {
        which: Which,
        sb: StoreSuperblock,
        agreement: Agreement,
    },
    /// No mirror is valid or declares another version or layout, no read failed, and the log's first sector is entirely zero.
    NothingToKeep,
    /// No mirror is valid, and formatting is not permitted: another version or layout is declared, a read failed, or the log's first
    /// sector holds something.
    Unrecoverable,
}

/// What a scan of the log found at its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogEnd {
    /// Exactly the committed records, and nothing after them.
    Clean,
    /// **A record the superblock vouches for is not usable.** The prefix before it is.
    CommittedRecordLost {
        seq: u64,
        at_byte: u64,
        fault: RecordFault,
    },
    /// Something follows the commit point that is not a committed record.
    UncommittedTail { at_byte: u64, what: Tail },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tail {
    /// Not a whole, valid record (an append the crash cut short).
    Torn(RecordFault),
    /// A whole, valid record whose commit never happened.
    CompleteNotCommitted { seq: u64 },
}

/// The usable part of the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogScan {
    /// Committed records that checked out: sequence numbers `1..=records`.
    pub records: u64,
    /// Where they end, in bytes from the start of the log. **Everything from here on is untouched by recovery.**
    pub prefix_bytes: u64,
    /// The commit point the superblock names.
    pub committed: u64,
    pub end: LogEnd,
}

/// What recovery makes of the store as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Both mirrors agree (or one is blank), the whole committed log checks out, nothing follows it.
    Healthy,
    /// Usable, and nothing committed was lost, but something was ignored: an uncommitted tail, or a stale mirror.
    Recovered,
    /// Usable, but something is wrong an operator should act on: a mirror rejected, mirrors that disagree, or a committed record lost.
    Degraded,
    /// No valid superblock and none declaring another version or layout, every needed sector was read, and the log's first sector is
    /// entirely zero. **The only verdict that permits formatting.**
    NothingToKeep,
    /// No valid superblock; and another layout declared, something to lose, or a sector unread. **Nothing is to be overwritten.**
    Unrecoverable,
}

impl Verdict {
    /// Whether a caller may write a fresh store over what is there. True only for [`Verdict::NothingToKeep`].
    pub fn may_format(self) -> bool {
        self == Verdict::NothingToKeep
    }
    pub fn name(self) -> &'static str {
        match self {
            Verdict::Healthy => "HEALTHY",
            Verdict::Recovered => "RECOVERED",
            Verdict::Degraded => "DEGRADED",
            Verdict::NothingToKeep => "NOTHING-TO-KEEP",
            Verdict::Unrecoverable => "UNRECOVERABLE",
        }
    }
}

/// Everything recovery found, and nothing it did: it did nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recovery {
    pub a: MirrorState,
    pub b: MirrorState,
    pub selection: Selection,
    /// `None` when no superblock was chosen, so there is no log to scan.
    pub log: Option<LogScan>,
    /// `Some` exactly when no mirror is valid: what the log's first sector held.
    pub log_head: Option<LogHead>,
}

/// Read both mirrors, choose one, scan the log it vouches for -- or, where neither is valid, look at whether the log holds anything.
pub fn recover<S: SectorSource>(src: &mut S) -> Recovery {
    let a = read_mirror(src, Which::A);
    let b = read_mirror(src, Which::B);
    let none_valid = !matches!(a, MirrorState::Valid(_)) && !matches!(b, MirrorState::Valid(_));
    let log_head = none_valid.then(|| read_log_head(src));
    let selection = select(&a, &b, log_head);
    let log = match selection {
        Selection::Use { sb, .. } => Some(scan_log(src, &sb)),
        _ => None,
    };
    Recovery {
        a,
        b,
        selection,
        log,
        log_head,
    }
}

fn read_log_head<S: SectorSource>(src: &mut S) -> LogHead {
    let mut sec = [0u8; SECTOR_BYTES];
    if src.read_sector(LBA_LOG_START, &mut sec).is_err() {
        return LogHead::Unreadable;
    }
    if sec.iter().all(|&b| b == 0) {
        LogHead::Empty
    } else {
        LogHead::NotEmpty
    }
}

fn read_mirror<S: SectorSource>(src: &mut S, which: Which) -> MirrorState {
    let mut sec = [0u8; SECTOR_BYTES];
    if src.read_sector(which.lba(), &mut sec).is_err() {
        return MirrorState::Unreadable;
    }
    if sec.iter().all(|&b| b == 0) {
        return MirrorState::Blank;
    }
    match StoreSuperblock::decode(&sec) {
        Ok(sb) => MirrorState::Valid(sb),
        Err(f) => MirrorState::Rejected(f),
    }
}

/// **D12 (RFC-0.54-001 R17).** Whether a mirror declares a store version or layout this reader does not use. Where one does, that
/// store's log is not known to be where this reader looks, so finding this reader's log sector empty says nothing about what it holds.
///
/// **What holds this** (R17, R19). While neither match has a catch-all arm, the compiler refuses a fault or a state added later until
/// it is decided here. The compiler does not stop a catch-all being written, and one that repeats today's answers passes every test of
/// behaviour -- answering `false`, it would let the next variant be formatted over. So the test
/// `the_layout_decision_has_no_catch_all_arm` reads this function's source and refuses one by name. **It holds the function's shape**
/// too, two matches of two arms: a change of shape fails there and is made in both places.
fn declares_another_layout(m: &MirrorState) -> bool {
    match m {
        MirrorState::Rejected(f) => match f {
            // The project's magic with another version; or a block whose checksum holds and which names another geometry.
            SuperblockFault::BadVersion { .. } | SuperblockFault::BadGeometry => true,
            // Not a store superblock at all, or this reader's own magic and version, damaged.
            SuperblockFault::Short | SuperblockFault::BadMagic | SuperblockFault::BadCrc => false,
        },
        // An unreadable mirror declares nothing that was seen; [`select`] never permits a format over one.
        MirrorState::Valid(_) | MirrorState::Blank | MirrorState::Unreadable => false,
    }
}

/// Which mirror to trust. **Only a valid mirror is ever chosen**; of two valid ones the higher generation wins, and a tie goes to A.
/// With none valid, `log_head` decides whether there is anything to keep.
pub fn select(a: &MirrorState, b: &MirrorState, log_head: Option<LogHead>) -> Selection {
    use MirrorState::*;
    match (a, b) {
        (Valid(x), Valid(y)) => {
            if x.generation > y.generation {
                Selection::Use {
                    which: Which::A,
                    sb: *x,
                    agreement: Agreement::HigherGeneration,
                }
            } else if y.generation > x.generation {
                Selection::Use {
                    which: Which::B,
                    sb: *y,
                    agreement: Agreement::HigherGeneration,
                }
            } else {
                Selection::Use {
                    which: Which::A,
                    sb: *x,
                    agreement: Agreement::SameGeneration {
                        identical: x.encode() == y.encode(),
                    },
                }
            }
        }
        (Valid(x), _) => Selection::Use {
            which: Which::A,
            sb: *x,
            agreement: Agreement::OnlyValid,
        },
        (_, Valid(y)) => Selection::Use {
            which: Which::B,
            sb: *y,
            agreement: Agreement::OnlyValid,
        },
        // **The whole permission to format is this arm** (RFC-0.54-001 D10 and D12, E-153): no mirror valid (the arms above), neither
        // mirror refused its read or declares another layout, and the log's first sector was read and is entirely zero.
        (Blank | Rejected(_), Blank | Rejected(_))
            if !declares_another_layout(a)
                && !declares_another_layout(b)
                && log_head == Some(LogHead::Empty) =>
        {
            Selection::NothingToKeep
        }
        _ => Selection::Unrecoverable,
    }
}

/// A byte cursor over consecutive sectors: one sector buffered, read on demand.
struct Cursor<'a, S> {
    src: &'a mut S,
    lba: u64,
    buf: [u8; SECTOR_BYTES],
    off: usize,
}

impl<S: SectorSource> Cursor<'_, S> {
    fn read(&mut self, out: &mut [u8]) -> Result<(), ReadFailed> {
        let mut done = 0;
        while done < out.len() {
            if self.off == SECTOR_BYTES {
                self.src.read_sector(self.lba, &mut self.buf)?;
                self.lba = self.lba.saturating_add(1);
                self.off = 0;
            }
            let n = (out.len() - done).min(SECTOR_BYTES - self.off);
            out[done..done + n].copy_from_slice(&self.buf[self.off..self.off + n]);
            self.off += n;
            done += n;
        }
        Ok(())
    }
}

enum Next {
    /// A whole record whose header and payload check out; its length in bytes.
    Record(u64),
    /// The header's bytes are all zero: nothing was ever written here.
    Empty,
    Fault(RecordFault),
}

/// Read one record at the cursor and judge it as the record numbered `expected`.
fn next_record<S: SectorSource>(cur: &mut Cursor<'_, S>, expected: u64) -> Next {
    let mut hb = [0u8; RECORD_HEADER_BYTES];
    if cur.read(&mut hb).is_err() {
        return Next::Fault(RecordFault::Unreadable);
    }
    if hb.iter().all(|&b| b == 0) {
        return Next::Empty;
    }
    let h = match RecordHeader::decode(&hb) {
        Ok(h) => h,
        Err(f) => return Next::Fault(f),
    };
    if h.seq != expected {
        return Next::Fault(RecordFault::BadSeq {
            expected,
            found: h.seq,
        });
    }
    let mut crc: Crc32 = h.checksum_start();
    let mut left = h.total_len as usize - RECORD_HEADER_BYTES;
    let mut chunk = [0u8; 64];
    while left > 0 {
        let n = left.min(chunk.len());
        if cur.read(&mut chunk[..n]).is_err() {
            return Next::Fault(RecordFault::Unreadable);
        }
        crc.update(&chunk[..n]);
        left -= n;
    }
    if crc.finish() != h.crc32 {
        return Next::Fault(RecordFault::BadCrc);
    }
    Next::Record(h.total_len as u64)
}

/// Walk the log the superblock `sb` vouches for. **Bounded: it reads the committed records and at most one record past them.**
pub fn scan_log<S: SectorSource>(src: &mut S, sb: &StoreSuperblock) -> LogScan {
    let committed = sb.log_tail_seq;
    let mut cur = Cursor {
        src,
        lba: sb.log_start_lba,
        buf: [0u8; SECTOR_BYTES],
        off: SECTOR_BYTES,
    };
    let (mut records, mut bytes) = (0u64, 0u64);
    while records < committed {
        let seq = records + 1;
        match next_record(&mut cur, seq) {
            Next::Record(len) => {
                records += 1;
                bytes += len;
            }
            // A record the superblock vouches for has nothing in it: it is lost, not "the end".
            Next::Empty => {
                return lost(records, bytes, committed, seq, RecordFault::BadMagic);
            }
            Next::Fault(f) => return lost(records, bytes, committed, seq, f),
        }
    }
    let end = match next_record(&mut cur, committed.saturating_add(1)) {
        Next::Empty => LogEnd::Clean,
        Next::Record(_) => LogEnd::UncommittedTail {
            at_byte: bytes,
            what: Tail::CompleteNotCommitted {
                seq: committed.saturating_add(1),
            },
        },
        Next::Fault(f) => LogEnd::UncommittedTail {
            at_byte: bytes,
            what: Tail::Torn(f),
        },
    };
    LogScan {
        records,
        prefix_bytes: bytes,
        committed,
        end,
    }
}

fn lost(records: u64, bytes: u64, committed: u64, seq: u64, fault: RecordFault) -> LogScan {
    LogScan {
        records,
        prefix_bytes: bytes,
        committed,
        end: LogEnd::CommittedRecordLost {
            seq,
            at_byte: bytes,
            fault,
        },
    }
}

impl Recovery {
    pub fn verdict(&self) -> Verdict {
        match self.selection {
            Selection::NothingToKeep => Verdict::NothingToKeep,
            Selection::Unrecoverable => Verdict::Unrecoverable,
            Selection::Use {
                which, agreement, ..
            } => {
                let other = match which {
                    Which::A => &self.b,
                    Which::B => &self.a,
                };
                let mut v = Verdict::Healthy;
                // A mirror that holds bytes and cannot be read as a superblock, or that disagrees with the chosen one, is damage.
                if matches!(other, MirrorState::Rejected(_) | MirrorState::Unreadable)
                    || agreement == (Agreement::SameGeneration { identical: false })
                {
                    v = Verdict::Degraded;
                }
                // A valid mirror that is merely older: not damage, but not nothing.
                if v == Verdict::Healthy && agreement == Agreement::HigherGeneration {
                    v = Verdict::Recovered;
                }
                if let Some(log) = &self.log {
                    match log.end {
                        LogEnd::Clean => {}
                        LogEnd::CommittedRecordLost { .. } => v = Verdict::Degraded,
                        LogEnd::UncommittedTail { .. } if v == Verdict::Healthy => {
                            v = Verdict::Recovered
                        }
                        LogEnd::UncommittedTail { .. } => {}
                    }
                }
                v
            }
        }
    }

    /// Say what was found -- **every rejection and every ignored region, each with what it was and where** -- one line each, ending in
    /// the verdict. These lines are the operator's only way to tell a healthy store from a damaged one; they are not debug output.
    pub fn report<W: fmt::Write>(&self, w: &mut W) -> fmt::Result {
        let chosen = match self.selection {
            Selection::Use { which, sb, .. } => Some((which, sb.generation)),
            _ => None,
        };
        for (which, m) in [(Which::A, &self.a), (Which::B, &self.b)] {
            let n = which.name();
            match m {
                MirrorState::Valid(sb) => match chosen {
                    Some((c, g)) if c == which => {
                        writeln!(w, "store: superblock {n}: valid, generation {g}, selected")?
                    }
                    Some((c, g)) if sb.generation == g => writeln!(
                        w,
                        "store: superblock {n}: valid, generation {g}, same as {} ({}); not used",
                        c.name(),
                        match self.selection {
                            Selection::Use {
                                agreement: Agreement::SameGeneration { identical: true },
                                ..
                            } => "identical",
                            _ => "BYTES DIFFER",
                        }
                    )?,
                    Some((c, g)) => writeln!(
                        w,
                        "store: superblock {n}: valid but STALE, generation {} is older than {}'s {g}; not used",
                        sb.generation,
                        c.name()
                    )?,
                    None => writeln!(w, "store: superblock {n}: valid")?,
                },
                MirrorState::Blank => writeln!(w, "store: superblock {n}: blank (all zero)")?,
                // Where formatting is permitted a caller may write over it, so "left as found" is not this report's to say.
                MirrorState::Rejected(f) if self.selection == Selection::NothingToKeep => {
                    writeln!(w, "store: superblock {n}: REJECTED, {f}; not used")?
                }
                MirrorState::Rejected(f) => writeln!(
                    w,
                    "store: superblock {n}: REJECTED, {f}; left as found, not used"
                )?,
                MirrorState::Unreadable => writeln!(
                    w,
                    "store: superblock {n}: REJECTED, the device refused the read; not used"
                )?,
            }
        }
        match self.selection {
            // **What was checked, and no more** (RFC-0.54-001 R18). That the disk is empty was not established -- only the two
            // mirrors and one sector of log were read -- and this line is what justifies writing over it.
            Selection::NothingToKeep => writeln!(
                w,
                "store: no superblock is usable or declares another layout, and the log's first sector is empty: no store can be recovered from what was read, formatting is permitted"
            )?,
            Selection::Unrecoverable => {
                let why = if matches!(self.a, MirrorState::Unreadable)
                    || matches!(self.b, MirrorState::Unreadable)
                {
                    "a superblock sector could not be read"
                } else if declares_another_layout(&self.a) || declares_another_layout(&self.b) {
                    "one declares a version or layout this reader does not use"
                } else if self.log_head == Some(LogHead::Unreadable) {
                    "the log's first sector could not be read"
                } else {
                    "the log's first sector is NOT empty, so there is something here to lose"
                };
                writeln!(
                    w,
                    "store: no superblock is valid and {why}: nothing was modified, and formatting is NOT permitted"
                )?
            }
            Selection::Use { .. } => {}
        }
        if let Some(log) = &self.log {
            let n = log.records;
            let span = Span(n);
            match log.end {
                LogEnd::Clean => writeln!(
                    w,
                    "store: log: {n} record(s) recovered (seq {span}, {} bytes); nothing follows them",
                    log.prefix_bytes
                )?,
                LogEnd::CommittedRecordLost {
                    seq,
                    at_byte,
                    fault,
                } => writeln!(
                    w,
                    "store: log: {n} valid record(s) recovered (seq {span}); record {seq} (committed) REJECTED at byte {at_byte}, {fault}; it and all that follows are left as found, not used"
                )?,
                LogEnd::UncommittedTail { at_byte, what } => match what {
                    Tail::Torn(f) => writeln!(
                        w,
                        "store: log: {n} record(s) recovered (seq {span}); after the commit point (seq {}) the bytes at {at_byte} are not a record, {f}: ignored, left as found",
                        log.committed
                    )?,
                    Tail::CompleteNotCommitted { seq } => writeln!(
                        w,
                        "store: log: {n} record(s) recovered (seq {span}); record {seq} at byte {at_byte} is whole but was never committed (the commit point is seq {}): not used, left as found",
                        log.committed
                    )?,
                },
            }
        }
        writeln!(w, "store: verdict: {}", self.verdict().name())
    }
}

/// `1..=n`, printed; `none` for an empty prefix.
struct Span(u64);
impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            0 => write!(f, "none"),
            n => write!(f, "1..{n}"),
        }
    }
}

impl fmt::Display for SuperblockFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SuperblockFault::Short => write!(f, "shorter than a superblock"),
            SuperblockFault::BadMagic => write!(f, "bad magic (not a store superblock)"),
            SuperblockFault::BadVersion { found } => write!(f, "unsupported version {found}"),
            SuperblockFault::BadCrc => write!(f, "checksum mismatch"),
            SuperblockFault::BadGeometry => {
                write!(
                    f,
                    "a layout this reader does not use (sector size or log start)"
                )
            }
        }
    }
}

impl fmt::Display for RecordFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordFault::Short => write!(f, "shorter than a record header"),
            RecordFault::BadMagic => write!(f, "bad magic (no record starts here)"),
            RecordFault::BadVersion { found } => write!(f, "unsupported record version {found}"),
            RecordFault::BadKind { found } => write!(f, "unknown record kind {found}"),
            RecordFault::BadLength { found } => write!(f, "length {found} is not a record's"),
            RecordFault::BadSeq { expected, found } => {
                write!(f, "sequence {found} where {expected} was expected")
            }
            RecordFault::BadCrc => write!(f, "checksum mismatch"),
            RecordFault::Unreadable => write!(f, "the device refused a read"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RecordKind, STORE_SUPERBLOCK_VERSION};
    use std::string::String;
    use std::vec::Vec;

    /// A disk in memory. Counts reads so the bound on a scan is a fact the tests check, and can refuse one sector.
    struct Disk {
        sectors: Vec<[u8; SECTOR_BYTES]>,
        reads: u64,
        refuse: Option<u64>,
    }

    impl Disk {
        fn blank() -> Self {
            Disk {
                sectors: std::vec![[0u8; SECTOR_BYTES]; 400],
                reads: 0,
                refuse: None,
            }
        }
        /// Write `bytes` from the start of sector `lba`, across as many sectors as they need.
        fn put(&mut self, lba: u64, bytes: &[u8]) {
            for (i, chunk) in bytes.chunks(SECTOR_BYTES).enumerate() {
                self.sectors[lba as usize + i][..chunk.len()].copy_from_slice(chunk);
            }
        }
        fn poke(&mut self, byte_in_log: u64, f: impl Fn(u8) -> u8) {
            let (s, o) = (
                byte_in_log as usize / SECTOR_BYTES,
                byte_in_log as usize % SECTOR_BYTES,
            );
            let b = &mut self.sectors[LBA_LOG_START as usize + s][o];
            *b = f(*b);
        }
        fn snapshot(&self) -> Vec<[u8; SECTOR_BYTES]> {
            self.sectors.clone()
        }
    }

    impl SectorSource for Disk {
        fn read_sector(
            &mut self,
            lba: u64,
            out: &mut [u8; SECTOR_BYTES],
        ) -> Result<(), ReadFailed> {
            self.reads += 1;
            if self.refuse == Some(lba) {
                return Err(ReadFailed);
            }
            *out = *self.sectors.get(lba as usize).ok_or(ReadFailed)?;
            Ok(())
        }
    }

    fn sb(generation: u64, tail: u64) -> StoreSuperblock {
        let mut s = StoreSuperblock::new(generation);
        s.log_tail_seq = tail;
        s.active_checkpoint_seq = tail;
        s.seal();
        s
    }

    fn record(kind: RecordKind, seq: u64, payload: &[u8]) -> Vec<u8> {
        let mut h = RecordHeader::new(kind, seq, payload.len());
        h.seal(payload);
        let mut v = h.encode().to_vec();
        v.extend_from_slice(payload);
        v
    }

    /// Payload lengths chosen to straddle sector boundaries: a record that starts mid-sector and ends two sectors later is the case a
    /// naive "one record per sector" reader gets wrong.
    const LENS: [usize; 5] = [0, 100, 600, 40, 1000];

    fn payload(i: usize, len: usize) -> Vec<u8> {
        (0..len).map(|j| (i * 31 + j) as u8 ^ 0x5A).collect()
    }

    /// The log bytes for the first `n` records of `LENS`.
    fn log(n: usize) -> Vec<u8> {
        let mut v = Vec::new();
        for (i, &len) in LENS.iter().take(n).enumerate() {
            v.extend(record(
                RecordKind::ServiceState,
                i as u64 + 1,
                &payload(i, len),
            ));
        }
        v
    }

    /// A formatted store: both mirrors at `generation`, the first `n` records, committed.
    fn store(n: usize) -> Disk {
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &sb(2, n as u64).encode());
        d.put(LBA_SUPERBLOCK_B, &sb(2, n as u64).encode());
        d.put(LBA_LOG_START, &log(n));
        d
    }

    fn text(r: &Recovery) -> String {
        let mut s = String::new();
        r.report(&mut s).unwrap();
        s
    }

    // ── decode ────────────────────────────────────────────────────────────────

    #[test]
    fn a_sealed_superblock_reads_back_as_the_one_that_was_written() {
        let s = sb(9, 3);
        assert_eq!(StoreSuperblock::decode(&s.encode()), Ok(s));
        // a whole sector, as it comes off the disk
        let mut sec = [0u8; SECTOR_BYTES];
        sec[..crate::SUPERBLOCK_BYTES].copy_from_slice(&s.encode());
        assert_eq!(StoreSuperblock::decode(&sec), Ok(s));
    }

    /// **No byte of the block can change without being noticed** -- not "the CRC catches a flipped field", but every one of the 50
    /// bytes, flipped in turn, is refused.
    #[test]
    fn no_byte_of_a_superblock_can_change_unnoticed() {
        let good = sb(9, 3).encode();
        for i in 0..good.len() {
            let mut b = good;
            b[i] ^= 0x01;
            assert!(
                StoreSuperblock::decode(&b).is_err(),
                "byte {i} changed and the block was still accepted"
            );
        }
    }

    #[test]
    fn a_superblock_is_refused_for_the_right_reason() {
        let good = sb(9, 3).encode();
        assert_eq!(
            StoreSuperblock::decode(&good[..49]),
            Err(SuperblockFault::Short)
        );
        let mut b = good;
        b[0] ^= 1;
        assert_eq!(StoreSuperblock::decode(&b), Err(SuperblockFault::BadMagic));
        let mut s = sb(9, 3);
        s.version = 2;
        s.seal();
        assert_eq!(
            StoreSuperblock::decode(&s.encode()),
            Err(SuperblockFault::BadVersion { found: 2 })
        );
        let mut b = good;
        b[12] ^= 1; // generation
        assert_eq!(StoreSuperblock::decode(&b), Err(SuperblockFault::BadCrc));
        // well-formed (the CRC holds) but a layout this reader does not use
        let mut s = sb(9, 3);
        s.sector_size = 4096;
        s.seal();
        assert_eq!(
            StoreSuperblock::decode(&s.encode()),
            Err(SuperblockFault::BadGeometry)
        );
        let mut s = sb(9, 3);
        s.log_start_lba = 500;
        s.seal();
        assert_eq!(
            StoreSuperblock::decode(&s.encode()),
            Err(SuperblockFault::BadGeometry)
        );
    }

    #[test]
    fn a_record_reads_back_and_a_version_one_record_is_not_one() {
        let rec = record(RecordKind::AuditEvent, 4, b"hello");
        let h = RecordHeader::decode(&rec).unwrap();
        assert_eq!((h.seq, h.total_len), (4, 24 + 5));
        assert_ne!(h.crc32, 0, "version 2 computes the checksum");
        let mut v1 = RecordHeader::new(RecordKind::AuditEvent, 4, 0);
        v1.version = 1;
        assert_eq!(
            RecordHeader::decode(&v1.encode()),
            Err(RecordFault::BadVersion { found: 1 })
        );
        assert_eq!(RecordHeader::decode(&rec[..23]), Err(RecordFault::Short));
    }

    #[test]
    fn a_record_header_is_refused_for_the_right_reason() {
        let mut h = RecordHeader::new(RecordKind::AuditEvent, 1, 4);
        h.seal(b"abcd");
        let mut kind = h;
        kind.kind = 99;
        assert_eq!(
            RecordHeader::decode(&kind.encode()),
            Err(RecordFault::BadKind { found: 99 })
        );
        for len in [0u32, 23, (crate::MAX_RECORD_BYTES + 1) as u32] {
            let mut l = h;
            l.total_len = len;
            assert_eq!(
                RecordHeader::decode(&l.encode()),
                Err(RecordFault::BadLength { found: len })
            );
        }
        let mut m = h;
        m.magic ^= 1;
        assert_eq!(
            RecordHeader::decode(&m.encode()),
            Err(RecordFault::BadMagic)
        );
    }

    // ── a healthy store ───────────────────────────────────────────────────────

    #[test]
    fn a_healthy_store_is_recovered_whole_and_says_so_in_one_clean_report() {
        let mut d = store(5);
        let r = recover(&mut d);
        assert_eq!(r.verdict(), Verdict::Healthy);
        let scan = r.log.unwrap();
        assert_eq!((scan.records, scan.end), (5, LogEnd::Clean));
        assert_eq!(scan.prefix_bytes as usize, log(5).len());
        let t = text(&r);
        assert!(
            t.contains("store: superblock A: valid, generation 2, selected"),
            "{t}"
        );
        assert!(
            t.contains("store: superblock B: valid, generation 2, same as A (identical); not used"),
            "{t}"
        );
        assert!(
            t.contains("store: log: 5 record(s) recovered (seq 1..5,"),
            "{t}"
        );
        assert!(t.ends_with("store: verdict: HEALTHY\n"), "{t}");
        assert!(
            !t.contains("REJECTED") && !t.contains("ignored"),
            "a healthy report names no rejection:\n{t}"
        );
    }

    // ── property 1: a corrupt record is rejected ─────────────────────────────

    /// **Every byte of every committed record is covered.** Flip each in turn: the store is never reported healthy with all five
    /// records, and the lost record is exactly the one the byte belongs to. This is the property -- not that a CRC exists.
    #[test]
    fn no_byte_of_a_committed_record_can_change_unnoticed() {
        let total = log(5).len() as u64;
        let mut starts = Vec::new();
        let mut at = 0u64;
        for (i, &len) in LENS.iter().enumerate() {
            starts.push((at, i as u64 + 1));
            at += 24 + len as u64;
        }
        assert_eq!(at, total);
        for byte in 0..total {
            let mut d = store(5);
            d.poke(byte, |b| b ^ 0x01);
            let r = recover(&mut d);
            let owner = starts.iter().rev().find(|(s, _)| *s <= byte).unwrap();
            let log = r.log.unwrap();
            assert_eq!(
                r.verdict(),
                Verdict::Degraded,
                "byte {byte} changed and the store was not reported degraded"
            );
            assert_eq!(
                log.records,
                owner.1 - 1,
                "byte {byte} belongs to record {}",
                owner.1
            );
            match log.end {
                LogEnd::CommittedRecordLost { seq, at_byte, .. } => {
                    assert_eq!((seq, at_byte), (owner.1, owner.0), "byte {byte}");
                }
                other => panic!("byte {byte}: {other:?}"),
            }
        }
    }

    #[test]
    fn a_corrupt_record_is_named_and_its_remainder_is_kept_not_used() {
        let mut d = store(5);
        let before = d.snapshot();
        d.poke(24 + 24 + 7, |b| b ^ 0xFF); // record 1 is 24 bytes; record 2's header is the next 24; this is inside its payload
        let tampered = d.snapshot();
        let r = recover(&mut d);
        assert_eq!(d.snapshot(), tampered, "recovery changed a sector");
        let log = r.log.unwrap();
        assert_eq!(log.records, 1);
        assert_eq!(
            log.prefix_bytes, 24,
            "the prefix ends where record 2 begins"
        );
        assert_eq!(
            log.end,
            LogEnd::CommittedRecordLost {
                seq: 2,
                at_byte: 24,
                fault: RecordFault::BadCrc
            }
        );
        assert_eq!(r.verdict(), Verdict::Degraded);
        let t = text(&r);
        assert!(
            t.contains("record 2 (committed) REJECTED at byte 24, checksum mismatch; it and all that follows are left as found, not used"),
            "{t}"
        );
        assert_ne!(before, tampered);
    }

    #[test]
    fn a_committed_record_that_is_missing_is_lost_not_the_end() {
        // The superblock vouches for 5; only 3 are there. That is not "a log of three": two committed records are gone.
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &sb(2, 5).encode());
        d.put(LBA_LOG_START, &log(3));
        let r = recover(&mut d);
        let log = r.log.unwrap();
        assert_eq!(log.records, 3);
        assert_eq!(
            log.end,
            LogEnd::CommittedRecordLost {
                seq: 4,
                at_byte: log.prefix_bytes,
                fault: RecordFault::BadMagic
            }
        );
        assert_eq!(r.verdict(), Verdict::Degraded);
    }

    #[test]
    fn records_out_of_sequence_are_refused() {
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &sb(2, 2).encode());
        let mut v = record(RecordKind::AuditEvent, 1, b"one");
        v.extend(record(RecordKind::AuditEvent, 3, b"three")); // 2 is missing
        d.put(LBA_LOG_START, &v);
        let r = recover(&mut d);
        assert_eq!(
            r.log.unwrap().end,
            LogEnd::CommittedRecordLost {
                seq: 2,
                at_byte: 27,
                fault: RecordFault::BadSeq {
                    expected: 2,
                    found: 3
                }
            }
        );
    }

    #[test]
    fn a_version_one_record_in_the_log_is_not_trusted() {
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &sb(2, 1).encode());
        let mut h = RecordHeader::new(RecordKind::ServiceState, 1, 0);
        h.version = 1; // what `init` wrote before 0.53: crc32 = 0
        d.put(LBA_LOG_START, &h.encode());
        let r = recover(&mut d);
        assert_eq!(
            r.log.unwrap().end,
            LogEnd::CommittedRecordLost {
                seq: 1,
                at_byte: 0,
                fault: RecordFault::BadVersion { found: 1 }
            }
        );
    }

    // ── property 2: a partial tail is ignored ────────────────────────────────

    #[test]
    fn a_torn_append_after_the_commit_point_is_ignored_kept_and_reported() {
        // 3 committed; a 4th append was cut short: its header and half its payload landed, the rest is zero.
        let full = record(RecordKind::ServiceState, 4, &payload(3, 40));
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &sb(2, 3).encode());
        d.put(LBA_LOG_START, &log(3));
        let at = log(3).len() as u64;
        d.put(LBA_LOG_START, &{
            let mut v = log(3);
            v.extend_from_slice(&full[..full.len() - 20]);
            v
        });
        let tampered = d.snapshot();
        let r = recover(&mut d);
        assert_eq!(d.snapshot(), tampered, "recovery changed a sector");
        let log = r.log.unwrap();
        assert_eq!(log.records, 3, "the committed prefix is all of it");
        assert_eq!(
            log.end,
            LogEnd::UncommittedTail {
                at_byte: at,
                what: Tail::Torn(RecordFault::BadCrc)
            }
        );
        assert_eq!(
            r.verdict(),
            Verdict::Recovered,
            "nothing committed was lost"
        );
        let t = text(&r);
        assert!(
            t.contains(&std::format!("after the commit point (seq 3) the bytes at {at} are not a record, checksum mismatch: ignored, left as found")),
            "{t}"
        );
    }

    #[test]
    fn every_way_to_be_cut_short_is_a_partial_tail_and_never_a_lost_record() {
        let full = record(RecordKind::ServiceState, 4, &payload(3, 40));
        for keep in 1..full.len() {
            let mut d = Disk::blank();
            d.put(LBA_SUPERBLOCK_A, &sb(2, 3).encode());
            let mut v = log(3);
            v.extend_from_slice(&full[..keep]);
            d.put(LBA_LOG_START, &v);
            let r = recover(&mut d);
            let log = r.log.unwrap();
            assert_eq!(log.records, 3, "keep {keep}");
            assert!(
                matches!(
                    log.end,
                    LogEnd::UncommittedTail {
                        what: Tail::Torn(_),
                        ..
                    }
                ),
                "keep {keep}: {:?}",
                log.end
            );
            assert_eq!(r.verdict(), Verdict::Recovered, "keep {keep}");
        }
    }

    #[test]
    fn a_whole_record_that_was_never_committed_is_not_used() {
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &sb(2, 3).encode());
        d.put(LBA_LOG_START, &log(4)); // record 4 is complete, but the superblock says 3
        let r = recover(&mut d);
        let log = r.log.unwrap();
        assert_eq!(log.records, 3);
        assert!(matches!(
            log.end,
            LogEnd::UncommittedTail {
                what: Tail::CompleteNotCommitted { seq: 4 },
                ..
            }
        ));
        assert_eq!(r.verdict(), Verdict::Recovered);
        assert!(text(&r).contains("record 4 at byte"), "{}", text(&r));
    }

    #[test]
    fn the_scan_is_bounded_by_the_commit_point_plus_one_record() {
        let mut d = store(3);
        // Write a great deal of valid-looking log past the tail: a scan that follows it would read far more.
        d.put(LBA_LOG_START + 10, &[0xAB; 3000]);
        let before = d.reads;
        recover(&mut d);
        let used = d.reads - before;
        let log_sectors = (log(3).len() as u64).div_ceil(SECTOR_BYTES as u64);
        assert!(
            used <= 2 + log_sectors + 1,
            "a scan of 3 committed records read {used} sectors"
        );
    }

    // ── property 3: a bad superblock mirror is rejected ──────────────────────

    #[test]
    fn a_bad_mirror_is_never_chosen_even_when_it_claims_the_higher_generation() {
        let mut d = store(2);
        let mut hi = sb(9, 2);
        hi.crc32 ^= 1; // generation 9, checksum wrong
        d.put(LBA_SUPERBLOCK_B, &hi.encode());
        let r = recover(&mut d);
        assert!(
            matches!(
                r.selection,
                Selection::Use {
                    which: Which::A,
                    ..
                }
            ),
            "{:?}",
            r.selection
        );
        assert_eq!(r.b, MirrorState::Rejected(SuperblockFault::BadCrc));
        assert_eq!(r.verdict(), Verdict::Degraded);
        let t = text(&r);
        assert!(
            t.contains("store: superblock B: REJECTED, checksum mismatch; left as found, not used"),
            "{t}"
        );
    }

    #[test]
    fn the_higher_valid_generation_wins_and_the_stale_mirror_is_reported() {
        for (ga, gb, want) in [(5u64, 3u64, Which::A), (3, 5, Which::B)] {
            let mut d = Disk::blank();
            d.put(LBA_SUPERBLOCK_A, &sb(ga, 0).encode());
            d.put(LBA_SUPERBLOCK_B, &sb(gb, 0).encode());
            let r = recover(&mut d);
            let Selection::Use {
                which,
                sb: chosen,
                agreement,
            } = r.selection
            else {
                panic!("{:?}", r.selection)
            };
            assert_eq!((which, agreement), (want, Agreement::HigherGeneration));
            assert_eq!(chosen.generation, ga.max(gb));
            assert_eq!(r.verdict(), Verdict::Recovered, "stale is not damage");
            let stale = if want == Which::A { "B" } else { "A" };
            let t = text(&r);
            assert!(
                t.contains(&std::format!(
                    "store: superblock {stale}: valid but STALE, generation {} is older than",
                    ga.min(gb)
                )),
                "{t}"
            );
        }
    }

    #[test]
    fn mirrors_with_the_same_generation_and_different_bytes_are_degraded() {
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &sb(4, 0).encode());
        let mut other = sb(4, 0);
        other.active_checkpoint_seq = 7;
        other.seal();
        d.put(LBA_SUPERBLOCK_B, &other.encode());
        let r = recover(&mut d);
        assert!(matches!(
            r.selection,
            Selection::Use {
                which: Which::A,
                agreement: Agreement::SameGeneration { identical: false },
                ..
            }
        ));
        assert_eq!(r.verdict(), Verdict::Degraded);
        assert!(text(&r).contains("BYTES DIFFER"), "{}", text(&r));
    }

    #[test]
    fn a_mirror_never_written_is_a_note_and_not_damage() {
        // `init` writes mirror A, then B: a write cut between the two leaves exactly this store.
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &sb(2, 0).encode());
        let r = recover(&mut d);
        assert_eq!(r.verdict(), Verdict::Healthy);
        assert!(
            text(&r).contains("store: superblock B: blank (all zero)"),
            "{}",
            text(&r)
        );
    }

    #[test]
    fn an_unreadable_mirror_is_rejected_not_taken_for_blank() {
        let mut d = store(1);
        d.refuse = Some(LBA_SUPERBLOCK_B);
        let r = recover(&mut d);
        assert_eq!(r.b, MirrorState::Unreadable);
        assert_eq!(r.verdict(), Verdict::Degraded);
    }

    // ── property 4: the valid prefix is recovered ────────────────────────────

    #[test]
    fn the_valid_prefix_is_the_recovered_state_and_says_where_it_ends() {
        let mut d = store(5);
        d.poke(24 + 100 + 24 + 600 + 5, |b| !b); // record 3
        let r = recover(&mut d);
        let log = r.log.unwrap();
        assert_eq!(log.records, 2);
        assert_eq!(log.prefix_bytes, 24 + (24 + 100));
        let t = text(&r);
        assert!(
            t.contains("store: log: 2 valid record(s) recovered (seq 1..2);"),
            "{t}"
        );
        assert!(t.ends_with("store: verdict: DEGRADED\n"), "{t}");
    }

    // ── what it never does ───────────────────────────────────────────────────

    /// A disk with anything in the log's first sector: what every store that has been formatted leaves there.
    fn with_a_log_head() -> Disk {
        let mut d = Disk::blank();
        d.put(LBA_LOG_START, &log(1));
        d
    }

    #[test]
    fn a_disk_with_nothing_on_it_may_be_formatted() {
        let r = recover(&mut Disk::blank());
        assert_eq!(r.verdict(), Verdict::NothingToKeep);
        assert!(r.verdict().may_format());
        assert!(r.log.is_none());
        assert_eq!(r.log_head, Some(LogHead::Empty));
    }

    /// **E-153.** Blank mirrors over a log that holds anything are not a blank disk. Every byte position of the log's first sector.
    #[test]
    fn blank_mirrors_over_a_log_that_holds_anything_may_not_be_formatted() {
        for off in 0..SECTOR_BYTES {
            let mut d = Disk::blank();
            d.sectors[LBA_LOG_START as usize][off] = 0x01;
            let before = d.snapshot();
            let r = recover(&mut d);
            assert_eq!(r.verdict(), Verdict::Unrecoverable, "log byte {off}");
            assert!(!r.verdict().may_format());
            assert_eq!(d.snapshot(), before);
        }
    }

    /// **The other half of D10: it permits.** A first format cut short before its log -- a torn mirror A, B never written -- holds
    /// nothing anyone could want back, and refusing it would be refusing for ever.
    ///
    /// **Except two cuts (D12).** The magic ends in a zero byte, so keeping 7 or 8 bytes leaves the whole magic and a version of 0,
    /// which is a version this reader does not use. The format has no meaning for "version 0" and none is invented here. (A sector
    /// write is atomic at this device, so neither is a state a torn format produces.)
    #[test]
    fn a_first_format_cut_short_before_its_log_may_be_formatted() {
        let whole = sb(1, 0).encode();
        for keep in 1..whole.len() {
            let mut d = Disk::blank();
            d.put(LBA_SUPERBLOCK_A, &whole[..keep]);
            let r = recover(&mut d);
            let (fault, verdict) = match keep {
                1..=6 => (SuperblockFault::BadMagic, Verdict::NothingToKeep),
                7..=8 => (
                    SuperblockFault::BadVersion { found: 0 },
                    Verdict::Unrecoverable,
                ),
                _ => (SuperblockFault::BadCrc, Verdict::NothingToKeep),
            };
            assert_eq!(r.a, MirrorState::Rejected(fault), "keep {keep}");
            assert_eq!(r.verdict(), verdict, "keep {keep}: {r:?}");
        }
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_A, &whole[..20]);
        let t = text(&recover(&mut d));
        assert!(t.contains("superblock A: REJECTED"), "{t}");
        assert!(
            !t.contains("left as found"),
            "it may be written over, so the report does not promise otherwise:\n{t}"
        );
    }

    /// Mirrors written for another layout, in A, in B, in both, and beside a damaged mirror of this reader's own -- over a log head
    /// that is empty, which is the whole point: their logs are somewhere else.
    fn refused_whatever_the_other_mirror_holds(foreign: StoreSuperblock) {
        let foreign = foreign.encode();
        let mut damaged = sb(1, 0).encode();
        damaged[20] ^= 0xFF;
        let blank: &[u8] = &[];
        for (a, b) in [
            (&foreign[..], blank),
            (blank, &foreign[..]),
            (&foreign[..], &foreign[..]),
            (&foreign[..], &damaged[..]),
            (&damaged[..], &foreign[..]),
        ] {
            let mut d = Disk::blank();
            d.put(LBA_SUPERBLOCK_A, a);
            d.put(LBA_SUPERBLOCK_B, b);
            let r = recover(&mut d);
            assert_eq!(r.log_head, Some(LogHead::Empty));
            assert_eq!(r.verdict(), Verdict::Unrecoverable, "{r:?}");
            assert!(!r.verdict().may_format());
            let t = text(&r);
            assert!(
                t.contains("one declares a version or layout this reader does not use: nothing was modified, and formatting is NOT permitted"),
                "{t}"
            );
            assert!(!t.contains("NOT empty"), "the log head is empty:\n{t}");
        }
    }

    /// **E-153, its second instance (D12).** A superblock whose checksum holds and which names another sector size or another log
    /// start is a store, and this reader's empty log sector says nothing about it.
    #[test]
    fn another_geometry_over_an_empty_log_head_is_not_formatted() {
        let mut elsewhere = sb(5, 9);
        elsewhere.log_start_lba = 300;
        elsewhere.seal();
        let mut larger = sb(5, 9);
        larger.sector_size = 4096;
        larger.seal();
        for foreign in [elsewhere, larger] {
            assert_eq!(
                StoreSuperblock::decode(&foreign.encode()),
                Err(SuperblockFault::BadGeometry)
            );
            refused_whatever_the_other_mirror_holds(foreign);
        }
    }

    /// **D12.** The same for this project's magic at a version this reader does not use, older or newer.
    #[test]
    fn another_version_over_an_empty_log_head_is_not_formatted() {
        for version in [STORE_SUPERBLOCK_VERSION - 1, STORE_SUPERBLOCK_VERSION + 1] {
            let mut foreign = sb(5, 9);
            foreign.version = version;
            foreign.seal();
            assert_eq!(
                StoreSuperblock::decode(&foreign.encode()),
                Err(SuperblockFault::BadVersion { found: version })
            );
            refused_whatever_the_other_mirror_holds(foreign);
        }
    }

    /// **D12's table.** Through [`select`] itself, because `Short` cannot come out of a whole sector.
    #[test]
    fn each_superblock_fault_either_claims_a_layout_or_does_not() {
        for (fault, expected) in [
            (SuperblockFault::Short, Selection::NothingToKeep),
            (SuperblockFault::BadMagic, Selection::NothingToKeep),
            (SuperblockFault::BadCrc, Selection::NothingToKeep),
            (
                SuperblockFault::BadVersion { found: 9 },
                Selection::Unrecoverable,
            ),
            (SuperblockFault::BadGeometry, Selection::Unrecoverable),
        ] {
            let m = MirrorState::Rejected(fault);
            for (a, b) in [(m, MirrorState::Blank), (MirrorState::Blank, m)] {
                assert_eq!(select(&a, &b, Some(LogHead::Empty)), expected, "{fault:?}");
            }
        }
    }

    /// The inside of the braces `s` opens with, and what follows them.
    fn braced(s: &str) -> (&str, &str) {
        assert!(s.starts_with('{'), "expected a block at: {s}");
        let mut depth = 0;
        for (i, c) in s.char_indices() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return (&s[1..i], &s[i + 1..]);
            }
        }
        panic!("an unclosed block: {s}");
    }

    /// `s` cut wherever `separator` appears outside every bracket.
    fn split_outside_brackets<'a>(s: &'a str, separator: &str) -> Vec<&'a str> {
        let (mut parts, mut depth, mut from) = (Vec::new(), 0, 0);
        for (i, c) in s.char_indices() {
            match c {
                '(' | '{' | '[' => depth += 1,
                ')' | '}' | ']' => depth -= 1,
                _ if depth == 0 && i >= from && s[i..].starts_with(separator) => {
                    parts.push(&s[from..i]);
                    from = i + separator.len();
                }
                _ => {}
            }
        }
        parts.push(&s[from..]);
        parts
    }

    /// Check the `match` that `expr` is, and any match that is the whole value of one of its arms. Each is noted in `seen` as the name
    /// it matches on and its number of arms.
    fn every_arm_names_a_variant(expr: &str, seen: &mut Vec<(String, usize)>) {
        let rest = expr
            .strip_prefix("match ")
            .expect("the control: expected a `match`");
        let open = rest.find('{').expect("a match has a block");
        let on = rest[..open].trim();
        let variant_of = match on {
            "m" => "MirrorState::",
            "f" => "SuperblockFault::",
            other => panic!("a match on `{other}`, which this check does not know"),
        };
        let (inside, after) = braced(&rest[open..]);
        assert!(
            after.trim().is_empty(),
            "something follows `match {on}`: {after}"
        );
        let arms: Vec<&str> = split_outside_brackets(inside, ",")
            .into_iter()
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .collect();
        seen.push((on.into(), arms.len()));
        for arm in arms {
            let sides = split_outside_brackets(arm, "=>");
            assert_eq!(sides.len(), 2, "not one arm: {arm}");
            let pattern = sides[0].split(" if ").next().unwrap_or("");
            for alternative in split_outside_brackets(pattern, "|") {
                let alternative = alternative.trim();
                assert!(
                    alternative.is_empty() || alternative.starts_with(variant_of),
                    "`{alternative}` in `match {on}` does not name a variant of `{variant_of}`: a catch-all decides the next one added by itself"
                );
            }
            let value = sides[1].trim();
            if value.starts_with("match ") {
                every_arm_names_a_variant(value, seen);
            }
        }
    }

    /// **R19.** The compiler refuses a new variant only while neither match in [`declares_another_layout`] has a catch-all, and a
    /// catch-all that repeats today's answers passes every test of behaviour. So the function's own source is read.
    #[test]
    fn the_layout_decision_has_no_catch_all_arm() {
        let source = include_str!("recovery.rs");
        // Cut at the test module, so that nothing written below can be what is found.
        let end = source
            .find("#[cfg(test)]\nmod tests {")
            .expect("the control: the test module was found");
        let code: Vec<&str> = source[..end]
            .lines()
            .map(|l| l.split("//").next().unwrap_or(""))
            .collect();
        let code = code.join("\n");
        let head = "fn declares_another_layout(m: &MirrorState) -> bool {";
        assert_eq!(
            code.matches(head).count(),
            1,
            "the control: `{head}` was not found exactly once, so nothing was checked"
        );
        let at = code.find(head).expect("counted above") + head.len() - 1;
        let (body, _) = braced(&code[at..]);
        let mut seen = Vec::new();
        // The whole body is the match: an early return beside it would be a catch-all by another name.
        every_arm_names_a_variant(body.trim(), &mut seen);
        assert_eq!(
            seen,
            [(String::from("m"), 2), (String::from("f"), 2)],
            "the control: the function is no longer the two matches of two arms this check was written for"
        );
    }

    /// One stray byte in a mirror: with a log behind it, nothing may be written; with none, it may be formatted. All 1,024 mirror
    /// offsets, both ways.
    #[test]
    fn a_stray_byte_in_a_mirror_never_gets_a_log_formatted() {
        for lba in [LBA_SUPERBLOCK_A, LBA_SUPERBLOCK_B] {
            for off in 0..SECTOR_BYTES {
                let mut d = with_a_log_head();
                d.sectors[lba as usize][off] = 0x01;
                let v = recover(&mut d).verdict();
                assert_eq!(v, Verdict::Unrecoverable, "lba {lba} byte {off}");
                let mut d = Disk::blank();
                d.sectors[lba as usize][off] = 0x01;
                let v = recover(&mut d).verdict();
                assert_eq!(v, Verdict::NothingToKeep, "lba {lba} byte {off}");
            }
        }
    }

    /// A sector the device would not read is not an empty sector -- whichever of the three it is.
    #[test]
    fn a_refused_read_is_never_taken_for_emptiness() {
        for (lba, says) in [
            (LBA_SUPERBLOCK_A, "a superblock sector could not be read"),
            (LBA_SUPERBLOCK_B, "a superblock sector could not be read"),
            (LBA_LOG_START, "the log's first sector could not be read"),
        ] {
            let mut d = Disk::blank();
            d.refuse = Some(lba);
            let r = recover(&mut d);
            assert_eq!(r.verdict(), Verdict::Unrecoverable, "refused lba {lba}");
            let t = text(&r);
            assert!(t.contains(says), "{t}");
            assert!(t.contains("formatting is NOT permitted"), "{t}");
        }
    }

    /// **R12 and R18.** The two states with no valid mirror are told apart in words, each says what happens next, and the line that
    /// permits writing claims what was checked: not that there is nothing on the disk.
    #[test]
    fn the_report_says_what_was_checked_before_it_permits_or_refuses() {
        let empty = text(&recover(&mut Disk::blank()));
        let held = text(&recover(&mut with_a_log_head()));
        let nothing = "store: no superblock is usable or declares another layout, and the log's first sector is empty: no store can be recovered from what was read, formatting is permitted\n";
        let something = "the log's first sector is NOT empty, so there is something here to lose: nothing was modified, and formatting is NOT permitted";
        assert!(
            empty.contains(nothing) && !empty.contains("NOT permitted"),
            "{empty}"
        );
        for overstated in ["nothing here", "nothing to keep", "blank disk"] {
            assert!(!empty.contains(overstated), "`{overstated}` in:\n{empty}");
        }
        assert!(
            held.contains(something) && !held.contains(nothing),
            "{held}"
        );
        assert!(
            empty.ends_with("store: verdict: NOTHING-TO-KEEP\n"),
            "{empty}"
        );
        assert!(held.ends_with("store: verdict: UNRECOVERABLE\n"), "{held}");
    }

    /// A store with a valid mirror is judged by that mirror: the log's head is not consulted for permission.
    #[test]
    fn the_log_head_is_looked_at_only_when_no_mirror_is_valid() {
        let mut d = store(1);
        assert_eq!(recover(&mut d).log_head, None);
        let mut d = Disk::blank();
        d.put(LBA_SUPERBLOCK_B, &sb(2, 0).encode());
        let r = recover(&mut d);
        assert_eq!((r.log_head, r.verdict()), (None, Verdict::Healthy));
    }

    #[test]
    fn no_other_verdict_permits_formatting() {
        for v in [
            Verdict::Healthy,
            Verdict::Recovered,
            Verdict::Degraded,
            Verdict::Unrecoverable,
        ] {
            assert!(!v.may_format(), "{v:?}");
        }
    }

    #[test]
    fn every_rejection_in_the_report_says_what_and_where() {
        // A store with two separate things wrong: B rejected, record 3 corrupt (the rest after it kept).
        let mut d = store(5);
        d.sectors[LBA_SUPERBLOCK_B as usize][20] ^= 0x10;
        d.poke(24 + 100 + 24 + 600 + 5, |b| !b);
        let t = text(&recover(&mut d));
        for want in [
            "store: superblock A: valid, generation 2, selected",
            "store: superblock B: REJECTED, checksum mismatch; left as found, not used",
            "record 3 (committed) REJECTED at byte",
            "left as found, not used",
            "store: verdict: DEGRADED",
        ] {
            assert!(t.contains(want), "missing `{want}` in:\n{t}");
        }
    }
}
