//! A refusal that repeats is counted, and not written each time (RFC-0.57-012 D5, E-206).
//!
//! A service whose capability is gone tries again for ever, and each try is refused. Written each time, the refusals would push
//! everything else out of the trail (the ring holds 256 records and drops the newest when it is full). So the kernel keeps, **for
//! each place in the task table**, the last refusal and how often it came:
//!
//! * the first refusal is written in full;
//! * the same refusal again -- the same kind, the same arguments, the same error -- is written only the 2nd, 4th, 8th time and so on,
//!   as `refused.again` with the number so far: **a thousand equal refusals leave ten records**, the last of which says 512;
//! * a refusal that differs from the last one is **always written in full**, and starts the count again;
//! * a success changes nothing (it does not pass through here);
//! * [`Repeat::forget`] clears the place for the next task that gets it, so a new task's first refusal is written in full.
//!
//! This is the deciding function and nothing else. It knows nothing of the ring, so that the host tests it; the kernel asks it before
//! it writes any refusal.

/// One refusal, as far as repetition goes: what it was and what it was told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The kind of record that the refusal is written as (`AuditKind` as `u16`).
    pub kind: u16,
    pub arg0: usize,
    pub arg1: usize,
    /// The error that the program was given (`SysError` as `isize`).
    pub result: isize,
}

/// What to write for a refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The refusal itself, in full.
    Write,
    /// `refused.again`: the same refusal, for the `times`-th time.
    WriteAgain { times: u32 },
    /// Nothing: it is counted, and a power of two will say how many.
    Skip,
}

/// The memory of one place in the task table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Repeat {
    last: Option<Refusal>,
    times: u32,
}

impl Repeat {
    pub const fn new() -> Self {
        Repeat {
            last: None,
            times: 0,
        }
    }

    /// Decide for the next refusal of this place.
    pub fn refused(&mut self, r: Refusal) -> Verdict {
        if self.last == Some(r) {
            // Saturating: at `u32::MAX` it says nothing more, and does not wrap round to `Write` or to a small power of two.
            self.times = self.times.saturating_add(1);
            if self.times.is_power_of_two() {
                Verdict::WriteAgain { times: self.times }
            } else {
                Verdict::Skip
            }
        } else {
            self.last = Some(r);
            self.times = 1;
            Verdict::Write
        }
    }

    /// The task in this place is gone: the next one starts with nothing remembered.
    pub fn forget(&mut self) {
        *self = Repeat::new();
    }
}

impl Default for Repeat {
    fn default() -> Self {
        Repeat::new()
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    fn refusal(arg0: usize) -> Refusal {
        Refusal {
            kind: 24,
            arg0,
            arg1: 21,
            result: -10,
        }
    }

    /// What a run of refusals writes: `Some(times)` for a `refused.again` and `None` for a full record.
    fn written(rep: &mut Repeat, n: usize, r: Refusal) -> Vec<Option<u32>> {
        (0..n)
            .filter_map(|_| match rep.refused(r) {
                Verdict::Write => Some(None),
                Verdict::WriteAgain { times } => Some(Some(times)),
                Verdict::Skip => None,
            })
            .collect()
    }

    #[test]
    fn a_thousand_equal_refusals_leave_ten_records_and_the_last_says_512() {
        let mut rep = Repeat::new();
        let got = written(&mut rep, 1000, refusal(3));
        assert_eq!(got.len(), 10, "{got:?}");
        assert_eq!(got[0], None, "the first is written in full");
        assert_eq!(
            &got[1..],
            &[
                Some(2),
                Some(4),
                Some(8),
                Some(16),
                Some(32),
                Some(64),
                Some(128),
                Some(256),
                Some(512)
            ]
        );
        assert_eq!(got.last(), Some(&Some(512)));
    }

    #[test]
    fn a_refusal_that_differs_is_always_written_in_full_and_starts_the_count_again() {
        let mut rep = Repeat::new();
        assert_eq!(rep.refused(refusal(3)), Verdict::Write);
        for _ in 0..5 {
            let _ = rep.refused(refusal(3));
        }
        // a different slot, then a different error, then a different call: each written in full
        assert_eq!(rep.refused(refusal(4)), Verdict::Write);
        let other_error = Refusal {
            result: -3,
            ..refusal(4)
        };
        assert_eq!(rep.refused(other_error), Verdict::Write);
        let other_kind = Refusal {
            kind: 8,
            ..other_error
        };
        assert_eq!(rep.refused(other_kind), Verdict::Write);
        // and the count started again at 1: the next equal one is the 2nd
        assert_eq!(rep.refused(other_kind), Verdict::WriteAgain { times: 2 });
        // going back to the first one is a difference as well
        assert_eq!(rep.refused(refusal(3)), Verdict::Write);
    }

    #[test]
    fn a_refusal_in_between_ends_the_run_of_the_one_before() {
        // A A A, B, A A A A: nothing is carried across B
        let mut rep = Repeat::new();
        let mut got = written(&mut rep, 3, refusal(1)); // W, again(2), skip
        got.extend(written(&mut rep, 1, refusal(2))); // W
        got.extend(written(&mut rep, 4, refusal(1))); // W, again(2), skip, again(4)
        assert_eq!(got, [None, Some(2), None, None, Some(2), Some(4)]);
    }

    #[test]
    fn the_next_task_in_a_place_starts_with_nothing_remembered() {
        let mut rep = Repeat::new();
        let _ = written(&mut rep, 100, refusal(7));
        rep.forget();
        assert_eq!(
            rep.refused(refusal(7)),
            Verdict::Write,
            "the first refusal of the next task is written in full, though it equals the last"
        );
    }

    #[test]
    fn counting_does_not_wrap_at_the_end_of_a_u32() {
        let mut rep = Repeat {
            last: Some(refusal(1)),
            times: u32::MAX - 1,
        };
        assert_eq!(
            rep.refused(refusal(1)),
            Verdict::Skip,
            "u32::MAX is not a power of two"
        );
        assert_eq!(
            rep.refused(refusal(1)),
            Verdict::Skip,
            "and it stays there: it must not wrap to a small power of two"
        );
        assert_eq!(rep.times, u32::MAX);
    }
}
