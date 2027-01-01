//! The restart policy -- budget, cooldown, and **which limit refused** (RFC-0.51-001 D10, D12). Pure, so a gate runs it.
//!
//! `service-manager` restarts a faulted service that is on the manifest ([`fjell_abi::spawn::RESTARTABLE`]); *whether it may*, *when*, and
//! *why not* are decided here and nowhere else, so the console line, the report to `bootctl` and the host tests read one definition.
//!
//! # Five limits, five values
//!
//! A restart that does not happen has **five** reasons, in two planes, and they must not be mistakable for one another -- the defect
//! this exists to prevent is *two limits answering with the same value* (the mapping table's `NoMemory` for "table full", "over your
//! share" and "out of frames" was exactly that, E-138):
//!
//! | limit | plane | value | retryable |
//! |---|---|---|---|
//! | restart **budget** spent | policy (here) | [`RestartRefusal::BudgetSpent`] | no -- abandoned; an operator must act |
//! | **cooldown** not elapsed | policy (here) | [`RestartRefusal::CooldownPending`] | yes, after `remaining_ns` |
//! | spawn **quota** reached | kernel | `SysError::TaskQuotaExceeded` (-47) | yes, after a child exits |
//! | **task table** full | kernel | `SysError::TaskTableFull` (-35) | no, not by this caller |
//! | **out of memory** | kernel | `SysError::NoMemory` (-30) | no |
//!
//! # Time is nanoseconds from the clock, not yield counts
//!
//! A yield count is a number of scheduler turns, not a duration, and `service-manager`'s own module doc records that its yield-driven
//! polling interacts with emulated throughput badly enough to stall an unrelated service. The cooldown is read from the `Clock`
//! capability (`CLOCK_READ`, granted to `service-manager` by name).

use fjell_abi::error::SysError;
use fjell_abi::service::TaskLifecycle;

/// What `sys_task_status` says about a service `service-manager` is watching, **in the terms a restart cares about** (RFC-0.51-001 D7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskVerdict {
    /// Running, runnable, blocked, or not yet started: nothing to do.
    Alive,
    /// `TaskLifecycle::Faulted`: the **only** verdict a restart answers.
    Faulted,
    /// `Exited`: drivers and `init` exit **by design**; an exit is not a crash and is never restarted.
    Exited,
    /// The handle names **nothing**, and `service-manager` has not destroyed the task itself: *someone else* ended it, on purpose (the
    /// operator-kill case). Recorded and **left** -- restarting a task an operator killed would undo the operator.
    GoneUnexpectedly,
    /// The status call failed for another reason: not evidence of anything.
    Unknown,
}

/// Classify `sys_task_status`'s answer for a handle `service-manager` has **not** itself destroyed.
pub fn task_verdict(status: Result<u8, SysError>) -> TaskVerdict {
    match status {
        Ok(lc) if lc == TaskLifecycle::Faulted as u8 => TaskVerdict::Faulted,
        Ok(lc) if lc == TaskLifecycle::Exited as u8 => TaskVerdict::Exited,
        Ok(_) => TaskVerdict::Alive,
        // A destroyed task's handle answers `InvalidCap` (RFC-0.49-001 D1) -- and a handle `service-manager` still holds was never
        // destroyed by it (it zeroes the handle when it does), so this is someone else's doing.
        Err(SysError::InvalidCap) => TaskVerdict::GoneUnexpectedly,
        Err(_) => TaskVerdict::Unknown,
    }
}

/// What `service-manager` does about one watched entry, given the verdict on its task (0.53, line 2). **A pure function of the verdict and
/// the entry's state**, so the decision that *a task someone else ended is not restarted* has a host test that fails when it is
/// broken: it sat inside a `no_std` service binary, where it could neither be mutated nor reached at a boot (the kill right and the
/// handle are held by disjoint principals, by design -- RFC-0.49-001 D2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Response {
    /// Nothing to answer: the task is running, or exited by design, or the call proved nothing.
    Leave,
    /// A fault: report it, destroy the task, and (see [`restarts_after_fault`]) maybe bring it back.
    Fault,
    /// Someone else ended the task on purpose. **Never restarted.** Forget the handle; say so once (`say`), and the caller records that
    /// it did.
    Gone { say: bool },
}

/// The one place that decides what a verdict means for an entry. `restartable`: the entry is on the manifest
/// ([`fjell_abi::spawn::RESTARTABLE`]); `gone_noted`: the sentence has already been said for it.
pub const fn respond(verdict: TaskVerdict, restartable: bool, gone_noted: bool) -> Response {
    match verdict {
        TaskVerdict::Faulted => Response::Fault,
        TaskVerdict::GoneUnexpectedly => Response::Gone {
            say: restartable && !gone_noted,
        },
        TaskVerdict::Alive | TaskVerdict::Exited | TaskVerdict::Unknown => Response::Leave,
    }
}

/// After a fault was reported and the task destroyed: does `service-manager` try to bring the entry back? Only an entry on the manifest,
/// and only until it is abandoned.
pub const fn restarts_after_fault(restartable: bool, abandoned: bool) -> bool {
    restartable && !abandoned
}

/// Restarts allowed per manifest entry before it is abandoned. A constant with its reason: three is enough to ride out a transient fault
/// and few enough that a service that cannot stay up is *reported* within a profile's timeout, not retried for ever.
pub const DEFAULT_BUDGET: u32 = 3;
/// Minimum time between two restarts of one service. Long enough that a service faulting at once does not spin the supervisor; short
/// enough to be observed inside a boot.
pub const DEFAULT_COOLDOWN_NS: u64 = 10_000_000; // 10 ms
/// A service that **stays up this long** is healthy again: its restart count and cooldown reset. Without it a service that crashes once a
/// day is abandoned in a few days (`DEFAULT_BUDGET`).
pub const DEFAULT_STABLE_RESET_NS: u64 = 30_000_000_000; // 30 s

/// Why a restart did not happen -- **one enum, stable numeric values**, so the console line and `bootctl`'s report cannot disagree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestartRefusal {
    /// The restart budget is spent: the service could not be kept healthy. Not retryable.
    BudgetSpent,
    /// The cooldown has not elapsed. Retryable after `remaining_ns`.
    CooldownPending { remaining_ns: u64 },
    /// The kernel's spawn quota for this spawner is reached (`SysError::TaskQuotaExceeded`). Retryable after a child exits.
    TaskQuotaExceeded,
    /// The task table has no free slot (`SysError::TaskTableFull`). Not retryable by this caller.
    TaskTableFull,
    /// The frame allocator is out (`SysError::NoMemory`). Not retryable.
    NoMemory,
}

impl RestartRefusal {
    /// Stable numeric value (the report's word). Never reused or renumbered.
    pub const fn code(self) -> u16 {
        match self {
            RestartRefusal::BudgetSpent => 1,
            RestartRefusal::CooldownPending { .. } => 2,
            RestartRefusal::TaskQuotaExceeded => 3,
            RestartRefusal::TaskTableFull => 4,
            RestartRefusal::NoMemory => 5,
        }
    }

    /// Whether trying again later can succeed without anyone else acting.
    pub const fn retryable(self) -> bool {
        matches!(
            self,
            RestartRefusal::CooldownPending { .. } | RestartRefusal::TaskQuotaExceeded
        )
    }

    /// What a person reads. One sentence per limit, **no two alike**.
    pub const fn message(self) -> &'static str {
        match self {
            RestartRefusal::BudgetSpent => {
                "the restart budget is spent (the service could not be kept healthy)"
            }
            RestartRefusal::CooldownPending { .. } => "the cooldown has not elapsed",
            RestartRefusal::TaskQuotaExceeded => {
                "the supervisor is at its share of live children (retry after one exits)"
            }
            RestartRefusal::TaskTableFull => "the task table is full",
            RestartRefusal::NoMemory => "out of memory",
        }
    }

    /// The refusal a kernel spawn error means, for the three kernel rows; `None` for any other error (not a *limit*: a bad image, a
    /// missing capability -- a different kind of failure, said as such).
    pub const fn from_spawn_error(e: SysError) -> Option<Self> {
        match e {
            SysError::TaskQuotaExceeded => Some(RestartRefusal::TaskQuotaExceeded),
            SysError::TaskTableFull => Some(RestartRefusal::TaskTableFull),
            SysError::NoMemory => Some(RestartRefusal::NoMemory),
            _ => None,
        }
    }
}

/// Per-service restart policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestartPolicy {
    pub budget: u32,
    pub cooldown_ns: u64,
    pub stable_reset_ns: u64,
}

impl RestartPolicy {
    pub const DEFAULT: RestartPolicy = RestartPolicy {
        budget: DEFAULT_BUDGET,
        cooldown_ns: DEFAULT_COOLDOWN_NS,
        stable_reset_ns: DEFAULT_STABLE_RESET_NS,
    };
}

/// What `service-manager` remembers about one service's restarts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct RestartState {
    /// Restarts performed in the current window.
    pub restarts: u32,
    /// When the most recent restart happened (clock nanoseconds); `None` before the first.
    pub last_restart_ns: Option<u64>,
}

impl RestartState {
    /// The state as it applies at `now_ns`: a service that has **stayed up for `stable_reset_ns`** since its last restart is healthy
    /// again -- its count is zero and no cooldown is pending.
    fn effective(&self, policy: &RestartPolicy, now_ns: u64) -> RestartState {
        match self.last_restart_ns {
            Some(last) if now_ns.saturating_sub(last) >= policy.stable_reset_ns => {
                RestartState::default()
            }
            _ => *self,
        }
    }

    /// May the service be restarted at `now_ns`? `Ok` or the policy's refusal (budget first: a spent budget is not made retryable by
    /// waiting out a cooldown).
    pub fn decide(&self, policy: &RestartPolicy, now_ns: u64) -> Result<(), RestartRefusal> {
        let st = self.effective(policy, now_ns);
        if st.restarts >= policy.budget {
            return Err(RestartRefusal::BudgetSpent);
        }
        if let Some(last) = st.last_restart_ns {
            let since = now_ns.saturating_sub(last);
            if since < policy.cooldown_ns {
                return Err(RestartRefusal::CooldownPending {
                    remaining_ns: policy.cooldown_ns - since,
                });
            }
        }
        Ok(())
    }

    /// Record a restart performed at `now_ns` (applies the stable-period reset first).
    pub fn record(&mut self, policy: &RestartPolicy, now_ns: u64) {
        let mut st = self.effective(policy, now_ns);
        st.restarts += 1;
        st.last_restart_ns = Some(now_ns);
        *self = st;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: RestartPolicy = RestartPolicy {
        budget: 3,
        cooldown_ns: 100,
        stable_reset_ns: 10_000,
    };

    const VERDICTS: [TaskVerdict; 5] = [
        TaskVerdict::Alive,
        TaskVerdict::Faulted,
        TaskVerdict::Exited,
        TaskVerdict::GoneUnexpectedly,
        TaskVerdict::Unknown,
    ];

    /// **The decision that had no RED.** A task someone else ended on purpose is *never* answered like a fault -- not restarted, not
    /// destroyed, not reported to `bootctl` -- whatever the entry's state. Every state, every verdict.
    #[test]
    fn a_task_someone_else_ended_is_never_answered_like_a_fault() {
        for restartable in [false, true] {
            for noted in [false, true] {
                let r = respond(TaskVerdict::GoneUnexpectedly, restartable, noted);
                assert!(
                    matches!(r, Response::Gone { .. }),
                    "restartable={restartable} noted={noted}: {r:?} -- an operator-killed service must not be restarted"
                );
            }
        }
    }

    /// Only a fault is answered as one; an exit is by design, a live task needs nothing, an unknown status proves nothing.
    #[test]
    fn only_a_fault_is_answered_as_a_fault() {
        for v in VERDICTS {
            for restartable in [false, true] {
                for noted in [false, true] {
                    let is_fault = respond(v, restartable, noted) == Response::Fault;
                    assert_eq!(is_fault, v == TaskVerdict::Faulted, "{v:?}");
                }
            }
        }
        for v in [
            TaskVerdict::Alive,
            TaskVerdict::Exited,
            TaskVerdict::Unknown,
        ] {
            assert_eq!(respond(v, true, false), Response::Leave, "{v:?}");
        }
    }

    /// The sentence is said **once**, and only for an entry that could have been restarted (a driver that is gone is not news).
    #[test]
    fn the_operator_kill_sentence_is_said_once_and_only_for_a_restartable_entry() {
        let g = TaskVerdict::GoneUnexpectedly;
        assert_eq!(respond(g, true, false), Response::Gone { say: true });
        assert_eq!(respond(g, true, true), Response::Gone { say: false });
        assert_eq!(respond(g, false, false), Response::Gone { say: false });
        assert_eq!(respond(g, false, true), Response::Gone { say: false });
    }

    #[test]
    fn a_fault_restarts_only_a_manifest_entry_that_is_not_abandoned() {
        assert!(restarts_after_fault(true, false));
        assert!(
            !restarts_after_fault(true, true),
            "an abandoned entry is not retried"
        );
        assert!(
            !restarts_after_fault(false, false),
            "an image off the manifest is destroyed and left"
        );
        assert!(!restarts_after_fault(false, true));
    }

    fn all() -> [RestartRefusal; 5] {
        [
            RestartRefusal::BudgetSpent,
            RestartRefusal::CooldownPending { remaining_ns: 7 },
            RestartRefusal::TaskQuotaExceeded,
            RestartRefusal::TaskTableFull,
            RestartRefusal::NoMemory,
        ]
    }

    /// RFC-0.51-001 D12: the defect is *two limits answering with the same value*. Five values, five messages, none equal.
    #[test]
    fn five_limits_have_five_distinct_codes_and_five_distinct_messages() {
        let a = all();
        for (i, x) in a.iter().enumerate() {
            assert_ne!(x.code(), 0);
            assert!(!x.message().is_empty());
            for y in &a[i + 1..] {
                assert_ne!(x.code(), y.code(), "{x:?} and {y:?} share a code");
                assert_ne!(x.message(), y.message(), "{x:?} and {y:?} share a message");
            }
        }
        // the codes are a published, stable report word: pin them
        assert_eq!(
            a.map(RestartRefusal::code),
            [1, 2, 3, 4, 5],
            "a code is never reused or renumbered"
        );
    }

    /// RFC-0.51-001 D7/N5: a restart answers a **fault** and nothing else -- not an exit (drivers exit by design), and not a task someone
    /// else destroyed (that is recorded and left).
    #[test]
    fn only_a_fault_is_restarted_an_exit_is_not_and_an_operators_kill_is_left_alone() {
        use fjell_abi::service::TaskLifecycle as L;
        assert_eq!(task_verdict(Ok(L::Faulted as u8)), TaskVerdict::Faulted);
        assert_eq!(task_verdict(Ok(L::Exited as u8)), TaskVerdict::Exited);
        for alive in [L::Running as u8, L::Runnable as u8, L::Blocked as u8] {
            assert_eq!(task_verdict(Ok(alive)), TaskVerdict::Alive);
        }
        assert_eq!(
            task_verdict(Err(SysError::InvalidCap)),
            TaskVerdict::GoneUnexpectedly,
            "a handle that names nothing, which service-manager did not destroy"
        );
        assert_eq!(
            task_verdict(Err(SysError::PermissionDenied)),
            TaskVerdict::Unknown
        );
    }

    #[test]
    fn only_the_cooldown_and_the_quota_are_retryable() {
        let r: [bool; 5] = all().map(RestartRefusal::retryable);
        assert_eq!(r, [false, true, true, false, false]);
    }

    #[test]
    fn the_three_kernel_rows_map_and_every_other_error_is_not_a_limit() {
        assert_eq!(
            RestartRefusal::from_spawn_error(SysError::TaskQuotaExceeded),
            Some(RestartRefusal::TaskQuotaExceeded)
        );
        assert_eq!(
            RestartRefusal::from_spawn_error(SysError::TaskTableFull),
            Some(RestartRefusal::TaskTableFull)
        );
        assert_eq!(
            RestartRefusal::from_spawn_error(SysError::NoMemory),
            Some(RestartRefusal::NoMemory)
        );
        for e in [
            SysError::PermissionDenied,
            SysError::InvalidCap,
            SysError::InternalError,
        ] {
            assert_eq!(RestartRefusal::from_spawn_error(e), None, "{e:?}");
        }
    }

    #[test]
    fn the_first_restart_is_allowed_then_the_cooldown_holds_then_the_budget_is_spent() {
        let mut st = RestartState::default();
        assert_eq!(st.decide(&P, 0), Ok(()), "never restarted: no cooldown");
        st.record(&P, 1_000);
        // 40 ns later: still cooling, 60 left
        assert_eq!(
            st.decide(&P, 1_040),
            Err(RestartRefusal::CooldownPending { remaining_ns: 60 })
        );
        assert_eq!(
            st.decide(&P, 1_100),
            Ok(()),
            "exactly at the cooldown: allowed"
        );
        st.record(&P, 1_100);
        st.record(&P, 1_300);
        assert_eq!(st.restarts, 3);
        // budget spent -- and waiting does not help (budget is judged before the cooldown)
        assert_eq!(st.decide(&P, 1_301), Err(RestartRefusal::BudgetSpent));
        assert_eq!(st.decide(&P, 5_000), Err(RestartRefusal::BudgetSpent));
    }

    /// A service that stays up for the stable period is healthy again; one that does not is not forgiven.
    #[test]
    fn a_stable_period_resets_the_budget_and_a_shorter_one_does_not() {
        let mut st = RestartState::default();
        st.record(&P, 0);
        st.record(&P, 100);
        st.record(&P, 200);
        assert_eq!(
            st.decide(&P, 9_999),
            Err(RestartRefusal::BudgetSpent),
            "one ns short of the stable period"
        );
        assert_eq!(
            st.decide(&P, 10_200),
            Ok(()),
            "stayed up for the whole period since the last restart"
        );
        st.record(&P, 10_200);
        assert_eq!(
            st.restarts, 1,
            "the window restarted: this is the first of the new one"
        );
    }

    #[test]
    fn a_clock_that_reads_earlier_than_the_last_restart_does_not_underflow() {
        let mut st = RestartState::default();
        st.record(&P, 1_000);
        // saturating: since = 0, so the cooldown is fully pending rather than a panic or a wrap
        assert_eq!(
            st.decide(&P, 500),
            Err(RestartRefusal::CooldownPending { remaining_ns: 100 })
        );
    }
}
