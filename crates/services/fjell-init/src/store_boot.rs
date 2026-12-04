//! **The boot reads the store before it writes any of it** (RFC-0.54-001 D1-D4, E-149).
//!
//! The policy is [`fjell_store_format::recovery`]'s and is not repeated here. This module is what stands between it and the disk: a
//! **read-only** view of `storaged`'s read protocol for the policy to look through (D3), and the one place that writes a store, which
//! cannot be entered without the verdict's permission (D2).
//!
//! | verdict | what the boot does |
//! |---|---|
//! | `NothingToKeep` -- the only one whose `may_format()` is true | formats: **both** mirrors, the first record, both mirrors again |
//! | `Healthy`, `Recovered`, `Degraded` | **writes nothing of the store's.** What is there, including anything damaged, stays |
//! | `Unrecoverable` | **refuses** (D1, the owner's ruling): no format, no append, no checkpoint. The caller halts |
//!
//! The first record and the checkpoint belong to *creating* a store. On a store that already exists nothing is appended: the only record
//! this boot knows how to write carries sequence 1 at the log's head, which would overwrite what is there.

use core::fmt::Write;
use fjell_service_api::storaged::{
    READ_ACK, READ_BEGIN, READ_CHUNK, READ_COMMIT, READ_DATA, READ_OK, WRITE_ACK, WRITE_BEGIN,
    WRITE_CHUNK, WRITE_COMMIT, WRITE_OK, begin_words, chunk_words, decode_chunk,
};
use fjell_store_format::recovery::{
    LogEnd, MirrorState, ReadFailed, Recovery, SectorSource, Selection, Verdict, Which, recover,
};
use fjell_store_format::{
    LBA_LOG_START, LBA_SUPERBLOCK_A, LBA_SUPERBLOCK_B, RecordHeader, RecordKind, SECTOR_BYTES,
    StoreSuperblock,
};

/// One call to `storaged`: a label and four words out, a label and four words back. `None` if the call itself failed.
pub trait Storaged {
    fn call(&mut self, label: usize, words: [usize; 4]) -> Option<(usize, [usize; 4])>;
}

fn label_of<S: Storaged>(s: &mut S, label: usize, words: [usize; 4]) -> Option<usize> {
    s.call(label, words).map(|r| r.0)
}

/// Write a sector. **Every reply is checked** (RFC-0.42-003 R4, E-105): a message that is not acknowledged fails the write, and the words
/// are encoded by the functions `storaged` decodes with.
pub fn write_sector<S: Storaged>(s: &mut S, lba: u64, data: &[u8; SECTOR_BYTES]) -> bool {
    if label_of(s, WRITE_BEGIN, begin_words(lba)) != Some(WRITE_ACK) {
        return false;
    }
    for chunk in data.chunks_exact(32) {
        let mut bytes = [0u8; 32];
        bytes.copy_from_slice(chunk);
        if label_of(s, WRITE_CHUNK, chunk_words(&bytes)) != Some(WRITE_ACK) {
            return false;
        }
    }
    label_of(s, WRITE_COMMIT, [0; 4]) == Some(WRITE_OK)
}

/// Read a sector. Any reply other than the expected one is a failed read: a partly filled buffer is never reported as a sector.
pub fn read_sector<S: Storaged>(
    s: &mut S,
    lba: u64,
    out: &mut [u8; SECTOR_BYTES],
) -> Result<(), ReadFailed> {
    if label_of(s, READ_BEGIN, begin_words(lba)) != Some(READ_ACK)
        || label_of(s, READ_COMMIT, [0; 4]) != Some(READ_OK)
    {
        return Err(ReadFailed);
    }
    for chunk in out.chunks_exact_mut(32) {
        let (label, w) = s.call(READ_CHUNK, [0; 4]).ok_or(ReadFailed)?;
        if label != READ_DATA {
            return Err(ReadFailed);
        }
        chunk.copy_from_slice(&decode_chunk((label, w[0], w[1], w[2], w[3])));
    }
    Ok(())
}

/// What the recovery policy is given: `storaged`, **able to read and nothing else** (D3). The policy's type has no way to write, and this
/// adapter implements only that type.
struct ReadOnly<'a, S>(&'a mut S);

impl<S: Storaged> SectorSource for ReadOnly<'_, S> {
    fn read_sector(&mut self, lba: u64, out: &mut [u8; SECTOR_BYTES]) -> Result<(), ReadFailed> {
        read_sector(self.0, lba, out)
    }
}

/// Permission to write a fresh store over what is on the disk. It can be made in one way: from a recovery whose **own verdict** says
/// formatting is permitted (D2). No blankness test exists here.
pub struct FormatPermit(());

impl FormatPermit {
    pub fn from_recovery(r: &Recovery) -> Option<Self> {
        r.verdict().may_format().then_some(FormatPermit(()))
    }
}

/// How the boot left the store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Formatting was permitted, and it now holds a store.
    Formatted,
    /// A store was there; nothing of it was written. The verdict says what state it is in.
    Kept(Verdict),
    /// Unreadable: nothing was written. **The caller halts.**
    Refused,
    /// Formatting started and a write failed.
    WriteFailed,
}

/// What the console says the boot did to the store (RFC-0.54-001 D4, R5): **one text per outcome**, none contained in another, so a boot
/// that formatted cannot satisfy an assertion that it recovered.
pub mod said {
    pub const FORMATTED: &str = "M6: nothing recoverable; formatted";
    pub const KEPT_HEALTHY: &str = "M6: existing store kept: healthy";
    pub const KEPT_RECOVERED: &str = "M6: existing store kept: recovered";
    pub const KEPT_DEGRADED: &str = "M6: existing store kept: DEGRADED";
    pub const REFUSED: &str = "M6: store UNREADABLE: not formatted, boot halted";
}

/// The `store` profile's marker specification (RFC 026; the fifth is RFC-0.54-001 D4's). Each states something recovery **found**.
pub mod marker {
    pub const CORRUPT_RECORD_REJECTED: &str = "NEG:STORE:CORRUPT_RECORD_REJECTED:PASS";
    pub const PARTIAL_TAIL_IGNORED: &str = "NEG:STORE:PARTIAL_TAIL_IGNORED:PASS";
    pub const BAD_SUPERBLOCK_MIRROR_REJECTED: &str =
        "NEG:STORE:BAD_SUPERBLOCK_MIRROR_REJECTED:PASS";
    pub const VALID_PREFIX_RECOVERED: &str = "NEG:STORE:VALID_PREFIX_RECOVERED:PASS";
    pub const UNRECOVERABLE_REFUSED: &str = "NEG:STORE:UNRECOVERABLE_REFUSED:PASS";
}

/// The markers for what a **kept** store holds that was not used. A healthy store earns none.
///
/// These and `UNRECOVERABLE_REFUSED` are printed only by the arm of [`boot_store`] that **did** keep or refuse, never from the verdict
/// alone: a marker printed before the decision would still be printed by a boot that then formatted over the damage it names.
fn found_in_a_kept_store(r: &Recovery) -> impl Iterator<Item = &'static str> {
    let bad_mirror = match r.selection {
        Selection::Use { which, .. } => {
            let other = match which {
                Which::A => &r.b,
                Which::B => &r.a,
            };
            matches!(other, MirrorState::Rejected(_) | MirrorState::Unreadable)
        }
        _ => false,
    };
    let end = r.log.map(|l| l.end);
    let corrupt = matches!(end, Some(LogEnd::CommittedRecordLost { .. }));
    let tail = matches!(end, Some(LogEnd::UncommittedTail { .. }));
    // A prefix was *recovered* only where something after it was not: a whole, clean log is just a log.
    let prefix = r.log.is_some_and(|l| l.records > 0) && (corrupt || tail);
    [
        (bad_mirror, marker::BAD_SUPERBLOCK_MIRROR_REJECTED),
        (corrupt, marker::CORRUPT_RECORD_REJECTED),
        (tail, marker::PARTIAL_TAIL_IGNORED),
        (prefix, marker::VALID_PREFIX_RECOVERED),
    ]
    .into_iter()
    .filter_map(|(found, m)| found.then_some(m))
}

fn sector_of(bytes: &[u8]) -> [u8; SECTOR_BYTES] {
    let mut s = [0u8; SECTOR_BYTES];
    s[..bytes.len()].copy_from_slice(bytes);
    s
}

/// Write both superblock mirrors, A first (R4: ADR-0007's *"both mirrors are written identically on each checkpoint"*). `first` runs
/// after mirror A has landed.
fn write_mirrors<S: Storaged>(s: &mut S, sb: &StoreSuperblock, first: impl FnOnce()) -> bool {
    let sector = sector_of(&sb.encode());
    if !write_sector(s, LBA_SUPERBLOCK_A, &sector) {
        return false;
    }
    first();
    write_sector(s, LBA_SUPERBLOCK_B, &sector)
}

/// Create a store: superblock, the first record, then the superblock that commits it.
fn format<S: Storaged>(s: &mut S, _permit: FormatPermit, out: &mut dyn Write) -> bool {
    let mut sb = StoreSuperblock::new(1);
    sb.seal();
    // `M6: block write ok` means a real write succeeded: the first one (D6, R7).
    if !write_mirrors(s, &sb, || {
        let _ = writeln!(out, "M6: block write ok");
    }) {
        return false;
    }
    let mut rec = RecordHeader::new(RecordKind::ServiceState, 1, 0);
    rec.seal(&[]);
    if !write_sector(s, LBA_LOG_START, &sector_of(&rec.encode())) {
        return false;
    }
    let _ = writeln!(out, "M6: store append ok");

    let mut sb = StoreSuperblock::new(2);
    sb.log_tail_seq = 1;
    sb.active_checkpoint_seq = 1;
    sb.seal();
    if !write_mirrors(s, &sb, || {}) {
        return false;
    }
    let _ = writeln!(out, "M6: checkpoint created");
    // Said only once it is true: a format that fails part-way never claims to have formatted.
    let _ = writeln!(out, "{}", said::FORMATTED);
    true
}

/// **The halt after a refusal** (D11, R16): block on `recv` for as long as it answers, and return the first time it does not.
///
/// `init` stops; the machine does not. A receive with nothing to take deschedules the task, so waiting costs nothing. A receive that
/// **fails** returns at once, and asking again would spin: the error is handed to the caller, which must not call this again.
pub fn halt<M, E>(mut recv: impl FnMut() -> Result<M, E>) -> E {
    loop {
        if let Err(e) = recv() {
            return e;
        }
    }
}

/// Read the store, say what was found, and format it only if the verdict permits.
pub fn boot_store<S: Storaged>(s: &mut S, out: &mut dyn Write) -> Outcome {
    let recovery = recover(&mut ReadOnly(s));
    // The operator's only way to tell a healthy store from a damaged one (0.53): before anything is done about it.
    let _ = recovery.report(&mut Out(out));
    if let Some(permit) = FormatPermit::from_recovery(&recovery) {
        return if format(s, permit, out) {
            Outcome::Formatted
        } else {
            Outcome::WriteFailed
        };
    }
    match recovery.verdict() {
        v @ (Verdict::Healthy | Verdict::Recovered | Verdict::Degraded) => {
            for m in found_in_a_kept_store(&recovery) {
                let _ = writeln!(out, "{m}");
            }
            let line = match v {
                Verdict::Healthy => said::KEPT_HEALTHY,
                Verdict::Recovered => said::KEPT_RECOVERED,
                _ => said::KEPT_DEGRADED,
            };
            let _ = writeln!(out, "{line}");
            Outcome::Kept(v)
        }
        // `NothingToKeep` carries its permit and never reaches here; if that ever stops being true, refusing is the safe answer.
        Verdict::Unrecoverable | Verdict::NothingToKeep => {
            // Out before the caller halts: it is the only evidence the halt was deliberate (R3 -- a refusing node and a hung one look
            // the same from outside).
            let _ = writeln!(out, "{}", marker::UNRECOVERABLE_REFUSED);
            let _ = writeln!(out, "{}", said::REFUSED);
            Outcome::Refused
        }
    }
}

/// `report` is generic over a sized writer; the console here is a `dyn Write`.
struct Out<'a>(&'a mut dyn Write);

impl Write for Out<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0.write_str(s)
    }
}

#[cfg(test)]
mod tests;
