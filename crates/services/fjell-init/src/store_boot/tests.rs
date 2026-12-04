//! The other end of the protocol here is **`storaged`'s own `Session`** over a disk in memory, not a fake of it: a change to either end
//! that the other does not share fails here.

use super::*;
use fjell_storaged::{BlockDevice, Session};
use fjell_store_format::SUPERBLOCK_BYTES;
use std::string::String;
use std::vec::Vec;

type Sector = [u8; SECTOR_BYTES];

const A: u64 = LBA_SUPERBLOCK_A;
const B: u64 = LBA_SUPERBLOCK_B;
const LOG: u64 = LBA_LOG_START;

/// What the device was asked to do, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Io {
    Read(u64),
    Write(u64),
}

struct Disk {
    sectors: Vec<Sector>,
    io: Vec<Io>,
    refuse_reads: bool,
    /// Refuse the n-th write (0-based).
    refuse_write: Option<usize>,
}

impl BlockDevice for Disk {
    fn write_sector(&mut self, lba: u64, data: &Sector) -> bool {
        let n = self.io.iter().filter(|i| matches!(i, Io::Write(_))).count();
        self.io.push(Io::Write(lba));
        if self.refuse_write == Some(n) {
            return false;
        }
        self.sectors[lba as usize] = *data;
        true
    }
    fn read_sector(&mut self, lba: u64, out: &mut Sector) -> bool {
        self.io.push(Io::Read(lba));
        if self.refuse_reads {
            return false;
        }
        *out = self.sectors[lba as usize];
        true
    }
}

/// `init`'s end calling `storaged`'s end.
struct Rig {
    session: Session,
    disk: Disk,
}

impl Storaged for Rig {
    fn call(&mut self, label: usize, w: [usize; 4]) -> Option<(usize, [usize; 4])> {
        let r = self
            .session
            .handle((label | (4 << 16), w[0], w[1], w[2], w[3]), &mut self.disk);
        Some((r.tag, r.words))
    }
}

impl Rig {
    fn blank() -> Self {
        Rig {
            session: Session::new(),
            disk: Disk {
                sectors: std::vec![[0u8; SECTOR_BYTES]; 256],
                io: Vec::new(),
                refuse_reads: false,
                refuse_write: None,
            },
        }
    }

    fn boot(&mut self) -> (Outcome, String) {
        self.session = Session::new();
        self.disk.io.clear();
        let mut out = String::new();
        let o = boot_store(self, &mut out);
        (o, out)
    }

    /// A store as a first boot leaves it.
    fn formatted() -> Self {
        let mut r = Rig::blank();
        assert_eq!(r.boot().0, Outcome::Formatted);
        r
    }

    fn writes(&self) -> Vec<u64> {
        self.disk
            .io
            .iter()
            .filter_map(|i| match i {
                Io::Write(l) => Some(*l),
                Io::Read(_) => None,
            })
            .collect()
    }

    fn flip(&mut self, lba: u64, byte: usize) {
        self.disk.sectors[lba as usize][byte] ^= 0xFF;
    }
}

#[test]
fn the_bytes_read_through_the_protocol_are_the_bytes_on_the_disk() {
    let mut r = Rig::blank();
    for lba in [0u64, 65, 193, 255] {
        r.disk.sectors[lba as usize] = core::array::from_fn(|i| (i as u64 * 13 + lba * 7) as u8);
        let mut got = [0u8; SECTOR_BYTES];
        read_sector(&mut r, lba, &mut got).unwrap();
        assert_eq!(got, r.disk.sectors[lba as usize], "lba {lba}");
    }
}

#[test]
fn an_unexpected_reply_is_a_failed_read_never_a_partly_filled_sector() {
    struct Short(usize);
    impl Storaged for Short {
        fn call(&mut self, label: usize, _: [usize; 4]) -> Option<(usize, [usize; 4])> {
            Some(match label {
                READ_BEGIN => (READ_ACK, [0; 4]),
                READ_COMMIT => (READ_OK, [0; 4]),
                READ_CHUNK if self.0 > 0 => {
                    self.0 -= 1;
                    (READ_DATA, [1; 4])
                }
                _ => (0, [0; 4]),
            })
        }
    }
    let mut out = [0u8; SECTOR_BYTES];
    assert_eq!(read_sector(&mut Short(15), 1, &mut out), Err(ReadFailed));
    assert_eq!(read_sector(&mut Short(16), 1, &mut out), Ok(()));
}

#[test]
fn a_blank_disk_is_formatted_with_both_mirrors_written_each_time() {
    let mut r = Rig::blank();
    let (o, out) = r.boot();
    assert_eq!(o, Outcome::Formatted, "{out}");
    assert_eq!(r.writes(), [A, B, LOG, A, B], "{out}");
    assert_eq!(r.disk.sectors[A as usize], r.disk.sectors[B as usize]);
    let sb =
        StoreSuperblock::decode(&r.disk.sectors[B as usize]).expect("mirror B is a superblock");
    assert_eq!((sb.generation, sb.log_tail_seq), (2, 1));
    let blank = out.find("this boot can recover nothing").expect("said");
    let wrote = out.find("M6: block write ok").expect("said");
    assert!(blank < wrote, "the report comes before the writing:\n{out}");
}

/// **R18, at the outcome line too.** The tests elsewhere reach this text through `said::FORMATTED`, so its words are pinned here:
/// what a formatting boot says it found is that it could recover nothing, not that there was nothing on the disk.
#[test]
fn a_formatting_boot_claims_no_more_than_was_read() {
    let (_, out) = Rig::blank().boot();
    assert!(
        out.contains("M6: nothing recoverable; formatted\n"),
        "{out}"
    );
    for overstated in ["nothing here", "nothing to keep", "no store to keep"] {
        assert!(!out.contains(overstated), "`{overstated}` in:\n{out}");
    }
}

/// R1: both mirrors **and the log** are read before anything is written.
#[test]
fn both_mirrors_and_the_log_are_read_before_anything_is_written() {
    let mut r = Rig::blank();
    r.boot();
    let first_write = r
        .disk
        .io
        .iter()
        .position(|i| matches!(i, Io::Write(_)))
        .unwrap();
    assert_eq!(
        &r.disk.io[..first_write],
        [Io::Read(A), Io::Read(B), Io::Read(LOG)]
    );
}

#[test]
fn the_next_boot_reads_the_store_it_wrote_and_writes_nothing() {
    let mut r = Rig::formatted();
    let before = r.disk.sectors.clone();
    let (o, out) = r.boot();
    assert_eq!(o, Outcome::Kept(Verdict::Healthy), "{out}");
    assert_eq!(r.writes(), [] as [u64; 0]);
    assert_eq!(r.disk.sectors, before);
    assert!(out.contains("store: log: 1 record(s) recovered"), "{out}");
}

/// Whatever is wrong with a store that exists, the boot leaves it exactly as it found it.
#[test]
fn a_damaged_store_is_kept_exactly_as_found() {
    type Damage = (&'static str, fn(&mut Rig));
    let damage: [Damage; 4] = [
        ("a corrupt committed record", |r| r.flip(LOG, 8)),
        ("a rejected mirror B", |r| r.flip(B, 20)),
        ("a rejected mirror A", |r| r.flip(A, 20)),
        ("bytes after the commit point", |r| {
            r.disk.sectors[LOG as usize][40] = 9
        }),
    ];
    for (what, hurt) in damage {
        let mut r = Rig::formatted();
        hurt(&mut r);
        let before = r.disk.sectors.clone();
        let (o, out) = r.boot();
        assert!(matches!(o, Outcome::Kept(_)), "{what}: {o:?}\n{out}");
        assert_eq!(r.writes(), [] as [u64; 0], "{what}");
        assert_eq!(r.disk.sectors, before, "{what}");
    }
}

/// **D1.** Both mirrors unreadable: nothing is written -- not a format, not an append, not a checkpoint.
#[test]
fn an_unreadable_store_is_refused_and_nothing_is_written() {
    let mut r = Rig::formatted();
    r.flip(A, 20);
    r.flip(B, 20);
    let before = r.disk.sectors.clone();
    let (o, out) = r.boot();
    assert_eq!(o, Outcome::Refused, "{out}");
    assert_eq!(r.writes(), [] as [u64; 0], "{out}");
    assert_eq!(r.disk.sectors, before);
    let why = out
        .find("superblock A: REJECTED, checksum mismatch")
        .expect("the reason");
    let stop = out.find("not formatted, boot halted").expect("the outcome");
    assert!(why < stop, "{out}");
}

#[test]
fn a_device_that_refuses_reads_is_refused_not_formatted() {
    let mut r = Rig::formatted();
    r.disk.refuse_reads = true;
    let (o, out) = r.boot();
    assert_eq!(o, Outcome::Refused, "{out}");
    assert_eq!(r.writes(), [] as [u64; 0]);
    assert!(out.contains("the device refused the read"), "{out}");
}

/// **D2.** The permit exists for exactly the verdict that says formatting is permitted.
#[test]
fn a_format_permit_exists_only_when_the_verdict_permits_it() {
    let mut blank = Rig::blank();
    assert!(FormatPermit::from_recovery(&recover(&mut ReadOnly(&mut blank))).is_some());
    let mut healthy = Rig::formatted();
    assert!(FormatPermit::from_recovery(&recover(&mut ReadOnly(&mut healthy))).is_none());
    let mut unreadable = Rig::formatted();
    unreadable.flip(A, 3);
    unreadable.flip(B, 3);
    assert!(FormatPermit::from_recovery(&recover(&mut ReadOnly(&mut unreadable))).is_none());
}

#[test]
fn a_write_that_fails_while_formatting_is_reported_at_every_step() {
    for n in 0..5 {
        let mut r = Rig::blank();
        r.disk.refuse_write = Some(n);
        let (o, out) = r.boot();
        assert_eq!(o, Outcome::WriteFailed, "write {n}: {out}");
        assert_eq!(
            r.writes().len(),
            n + 1,
            "write {n}: nothing follows the failure"
        );
        assert!(!out.contains("M6: checkpoint created"), "write {n}: {out}");
        assert!(!out.contains(said::FORMATTED), "write {n}: {out}");
        assert_eq!(
            out.contains("M6: block write ok"),
            n >= 1,
            "write {n}: {out}"
        );
    }
}

// ── D4 / R5: one outcome, one text; each marker states something found ──────

/// The lines of `out` that are an outcome or a marker.
fn claims(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|l| l.starts_with("NEG:STORE:") || ALL_SAID.contains(l))
        .collect()
}

const ALL_SAID: [&str; 5] = [
    said::FORMATTED,
    said::KEPT_HEALTHY,
    said::KEPT_RECOVERED,
    said::KEPT_DEGRADED,
    said::REFUSED,
];

const ALL_MARKERS: [&str; 5] = [
    marker::CORRUPT_RECORD_REJECTED,
    marker::PARTIAL_TAIL_IGNORED,
    marker::BAD_SUPERBLOCK_MIRROR_REJECTED,
    marker::VALID_PREFIX_RECOVERED,
    marker::UNRECOVERABLE_REFUSED,
];

#[test]
fn no_outcome_or_marker_text_is_contained_in_another() {
    let all: Vec<&str> = ALL_SAID.iter().chain(ALL_MARKERS.iter()).copied().collect();
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate() {
            assert!(
                i == j || !a.contains(b),
                "`{b}` would be satisfied by `{a}`"
            );
        }
    }
}

/// A record written after the formatted one, committed by both mirrors, so there is a prefix to recover in front of damage.
fn two_committed_records() -> Rig {
    let mut r = Rig::formatted();
    let mut rec = RecordHeader::new(RecordKind::ServiceState, 2, 0);
    rec.seal(&[]);
    r.disk.sectors[LOG as usize][24..48].copy_from_slice(&rec.encode());
    let mut sb = StoreSuperblock::new(3);
    sb.log_tail_seq = 2;
    sb.seal();
    for lba in [A, B] {
        r.disk.sectors[lba as usize] = sector_of(&sb.encode());
    }
    r
}

#[test]
fn each_disk_state_says_its_own_outcome_and_only_the_markers_it_earned() {
    type Case = (&'static str, fn() -> Rig, &'static [&'static str]);
    let cases: [Case; 13] = [
        (
            "a superblock of another version over an empty log head",
            || {
                let mut r = Rig::blank();
                let mut sb = StoreSuperblock::new(1);
                sb.version += 1;
                sb.seal();
                r.disk.sectors[A as usize][..SUPERBLOCK_BYTES].copy_from_slice(&sb.encode());
                r
            },
            &[marker::UNRECOVERABLE_REFUSED, said::REFUSED],
        ),
        ("blank", Rig::blank, &[said::FORMATTED]),
        ("healthy", Rig::formatted, &[said::KEPT_HEALTHY]),
        (
            "second record corrupt",
            || {
                let mut r = two_committed_records();
                r.flip(LOG, 40);
                r
            },
            &[
                marker::CORRUPT_RECORD_REJECTED,
                marker::VALID_PREFIX_RECOVERED,
                said::KEPT_DEGRADED,
            ],
        ),
        (
            "only record corrupt: no prefix to claim",
            || {
                let mut r = Rig::formatted();
                r.flip(LOG, 8);
                r
            },
            &[marker::CORRUPT_RECORD_REJECTED, said::KEPT_DEGRADED],
        ),
        (
            "partial tail",
            || {
                let mut r = Rig::formatted();
                r.disk.sectors[LOG as usize][40] = 9;
                r
            },
            &[
                marker::PARTIAL_TAIL_IGNORED,
                marker::VALID_PREFIX_RECOVERED,
                said::KEPT_RECOVERED,
            ],
        ),
        (
            "bad mirror B",
            || {
                let mut r = Rig::formatted();
                r.flip(B, 20);
                r
            },
            &[marker::BAD_SUPERBLOCK_MIRROR_REJECTED, said::KEPT_DEGRADED],
        ),
        (
            "bad mirror A",
            || {
                let mut r = Rig::formatted();
                r.flip(A, 20);
                r
            },
            &[marker::BAD_SUPERBLOCK_MIRROR_REJECTED, said::KEPT_DEGRADED],
        ),
        (
            "mirrors zeroed over a log",
            || {
                let mut r = Rig::formatted();
                r.disk.sectors[A as usize] = [0; SECTOR_BYTES];
                r.disk.sectors[B as usize] = [0; SECTOR_BYTES];
                r
            },
            &[marker::UNRECOVERABLE_REFUSED, said::REFUSED],
        ),
        (
            "a first format cut short before its log",
            || {
                let mut r = Rig::blank();
                r.disk.sectors[A as usize][..8].copy_from_slice(&[7; 8]);
                r
            },
            &[said::FORMATTED],
        ),
        (
            "another version in mirror B behind a valid A",
            || {
                let mut r = Rig::formatted();
                let mut sb = StoreSuperblock::new(9);
                sb.version += 1;
                sb.seal();
                r.disk.sectors[B as usize][..SUPERBLOCK_BYTES].copy_from_slice(&sb.encode());
                r
            },
            &[marker::BAD_SUPERBLOCK_MIRROR_REJECTED, said::KEPT_DEGRADED],
        ),
        (
            "another geometry in mirror B behind a valid A",
            || {
                let mut r = Rig::formatted();
                let mut sb = StoreSuperblock::new(9);
                sb.log_start_lba += 1;
                sb.seal();
                r.disk.sectors[B as usize][..SUPERBLOCK_BYTES].copy_from_slice(&sb.encode());
                r
            },
            &[marker::BAD_SUPERBLOCK_MIRROR_REJECTED, said::KEPT_DEGRADED],
        ),
        (
            "both mirrors bad",
            || {
                let mut r = Rig::formatted();
                r.flip(A, 20);
                r.flip(B, 20);
                r
            },
            &[marker::UNRECOVERABLE_REFUSED, said::REFUSED],
        ),
    ];
    for (what, make, want) in cases {
        let mut r = make();
        let before = r.disk.sectors.clone();
        let (o, out) = r.boot();
        assert_eq!(claims(&out), want, "{what}:\n{out}");
        // A store that was kept or refused is left exactly as it was found.
        if o != Outcome::Formatted {
            assert_eq!(r.writes(), [] as [u64; 0], "{what}:\n{out}");
            assert_eq!(r.disk.sectors, before, "{what}");
        }
    }
}

/// A store never written with mirror B (every store before 0.54) is healthy, not a "bad mirror".
#[test]
fn a_blank_mirror_is_not_a_rejected_one() {
    let mut r = Rig::formatted();
    r.disk.sectors[B as usize] = [0; SECTOR_BYTES];
    let (o, out) = r.boot();
    assert_eq!(o, Outcome::Kept(Verdict::Healthy), "{out}");
    assert!(!out.contains("NEG:STORE:"), "{out}");
}

/// **E-153**, at the boot: zeroed mirrors over a log are refused, and every byte of the disk is left.
#[test]
fn mirrors_zeroed_over_a_log_are_refused_and_the_log_is_left() {
    let mut r = Rig::formatted();
    r.disk.sectors[A as usize] = [0; SECTOR_BYTES];
    r.disk.sectors[B as usize] = [0; SECTOR_BYTES];
    r.disk.sectors[LOG as usize][100..108].copy_from_slice(b"EVIDENCE");
    let before = r.disk.sectors.clone();
    let (o, out) = r.boot();
    assert_eq!(o, Outcome::Refused, "{out}");
    assert_eq!(r.writes(), [] as [u64; 0], "{out}");
    assert_eq!(r.disk.sectors, before);
}

/// A first format whose first write was torn is finished by the next boot, not refused for ever.
#[test]
fn a_first_format_cut_short_is_finished_by_the_next_boot() {
    let mut r = Rig::blank();
    r.disk.sectors[A as usize][..8].copy_from_slice(&[7; 8]);
    let (o, out) = r.boot();
    assert_eq!(o, Outcome::Formatted, "{out}");
    assert_eq!(r.boot().0, Outcome::Kept(Verdict::Healthy));
}

/// **R16.** The halt waits as long as its receive answers, and a receive that fails is asked once, never again.
#[test]
fn the_halt_never_asks_a_failed_receive_again() {
    let mut calls = 0;
    let why = halt(|| {
        calls += 1;
        match calls {
            1..=3 => Ok(()),
            4 => Err("the endpoint is gone"),
            _ => panic!("the halt asked again after an error: that loop would spin"),
        }
    });
    assert_eq!((why, calls), ("the endpoint is gone", 4));
}
