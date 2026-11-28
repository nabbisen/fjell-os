//! Fixed-priority round-robin scheduler -- extracted into a crate a gate can run (RFC-0.51-001 D14, E-134's pattern).
//!
//! `destroy` calls [`Scheduler::forget`], and a restart loop drives `forget` and `choose_next` harder than any boot: a destroyed task
//! must never be handed the CPU, and a restarted slot must never appear twice. **None of this had a test** -- `forget`, `choose_next`
//! and `tick` were exercised only by booting, which is how `ReadyQueue::remove` hung the machine at 0.49 (RFC-0.50-001).
//!
//! Invariants (SCHED-*):
//!   SCHED-001  The same TaskId never appears twice in the ready queue.
//!   SCHED-002  The running task is not in the ready queue.
//!   SCHED-003  Faulted/Exited tasks are never enqueued.
//!   SCHED-004  `choose_next` returns only Runnable or idle tasks.
//!   SCHED-005  The idle task never reaches Exited.
//!
//! SCHED-003 and SCHED-004 are about *task state*, which this type does not see (the kernel's callers hold the table); what is tested
//! here is what the type itself can hold: 001, 002 as far as `tick`/`on_yield` keep it, and 005's panic.

use crate::ready_queue::ReadyQueue;
use fjell_abi::task::TaskId;

// ── SchedError ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedError {
    QueueFull,
    AlreadyEnqueued,
}

// ── Scheduler ────────────────────────────────────────────────────────────────

/// Kernel scheduler state.
pub struct Scheduler {
    ready: ReadyQueue,
    current: Option<TaskId>,
    idle_task_id: Option<TaskId>,
    tick: u64,
}

impl Scheduler {
    pub const fn new() -> Self {
        Scheduler {
            ready: ReadyQueue::new(),
            current: None,
            idle_task_id: None,
            tick: 0,
        }
    }

    pub fn set_idle(&mut self, id: TaskId) {
        self.idle_task_id = Some(id);
    }

    /// Forget `id` entirely: it is not in the ready queue afterwards, and it is not the current task (RFC-0.49-001 D5).
    pub fn forget(&mut self, id: TaskId) {
        self.ready.remove(id);
        if self.current == Some(id) {
            self.current = None;
        }
    }

    /// Enqueue a runnable task.
    pub fn enqueue_runnable(&mut self, id: TaskId, priority: u8) {
        self.ready.enqueue(id, priority);
    }

    /// Choose the next task to run (or idle if nothing is ready).
    pub fn choose_next(&mut self) -> TaskId {
        self.ready
            .dequeue_next()
            .or(self.idle_task_id)
            .expect("idle task must always be set (SCHED-005)")
    }

    /// Handle `sys_yield`: re-enqueue current at its priority, clear current.
    ///
    /// Does NOT choose the next task — `schedule_next` calls `choose_next`.
    pub fn on_yield(&mut self, current: TaskId, priority: u8) {
        self.ready.enqueue(current, priority);
        self.current = None;
        // Note: schedule_next in the trap dispatcher calls choose_next()
        // after this returns; we must NOT call it here too or the next
        // task would be dequeued and discarded.
    }

    /// Suspend the running task (e.g. IPC block): clear `current` without
    /// popping anything from the ready queue.
    ///
    /// The task's state must already have been changed to `Blocked` by the
    /// caller.  `schedule_next` in the trap dispatcher will call `choose_next`
    /// to pick the actual successor.
    pub fn suspend_current(&mut self) {
        self.current = None;
    }

    /// Handle `sys_exit` or task completion: clear current.
    ///
    /// Does NOT choose the next task — `schedule_next` calls `choose_next`.
    pub fn on_exit(&mut self) {
        self.current = None;
    }

    /// Handle a user fault: task is already marked Faulted; clear current.
    ///
    /// Does NOT choose the next task — `schedule_next` calls `choose_next`.
    pub fn on_fault(&mut self) {
        self.current = None;
    }

    /// Timer tick: optionally preempt current task.
    pub fn tick(&mut self, current: TaskId, priority: u8) -> Option<TaskId> {
        self.tick += 1;
        // Simple policy: preempt every tick to give other tasks a chance.
        // In M2 with only a few tasks this is fine.
        self.ready.enqueue(current, priority);
        self.current = None;
        Some(self.choose_next())
    }

    /// Record `id` as the task that has the CPU.
    ///
    /// **Pure**: it does not tell the audit ring (RFC-0.41-006 R1 -- the ring cannot ask who is running). That is the one thing this
    /// type did that needed the kernel, and it is the seam of the extraction (RFC-0.51-001 D14): the kernel's `dispatch_to` calls this
    /// and then notes the audit ring, at the two places a task is given the CPU.
    pub fn set_current(&mut self, id: TaskId) {
        self.current = Some(id);
    }

    pub fn current(&self) -> Option<TaskId> {
        self.current
    }

    pub fn ticks(&self) -> u64 {
        self.tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ready_queue::{PRIORITY_IDLE, PRIORITY_USER};
    use std::vec::Vec;

    fn id(i: u16) -> TaskId {
        TaskId::new(i, 0)
    }
    fn sched_with_idle() -> Scheduler {
        let mut s = Scheduler::new();
        s.set_idle(id(0));
        s
    }

    #[test]
    fn forget_removes_a_queued_task_and_clears_current_only_if_it_is_current() {
        let mut s = sched_with_idle();
        s.enqueue_runnable(id(1), PRIORITY_USER);
        s.enqueue_runnable(id(2), PRIORITY_USER);
        s.set_current(id(3));
        // forgetting a queued task: it is never chosen, and `current` is untouched
        s.forget(id(1));
        assert_eq!(s.current(), Some(id(3)));
        assert_eq!(s.choose_next(), id(2));
        assert_eq!(
            s.choose_next(),
            id(0),
            "queue empty: idle, not the forgotten task"
        );
        // forgetting the current task clears it; forgetting a different one does not
        s.set_current(id(3));
        s.forget(id(9));
        assert_eq!(s.current(), Some(id(3)));
        s.forget(id(3));
        assert_eq!(s.current(), None);
    }

    #[test]
    fn choose_next_falls_to_idle_when_nothing_is_ready() {
        let mut s = sched_with_idle();
        assert_eq!(s.choose_next(), id(0));
        assert_eq!(s.choose_next(), id(0), "idle is not consumed");
        s.enqueue_runnable(id(5), PRIORITY_USER);
        assert_eq!(s.choose_next(), id(5));
        assert_eq!(s.choose_next(), id(0));
    }

    #[test]
    #[should_panic(expected = "SCHED-005")]
    fn choose_next_with_no_idle_task_panics_with_the_invariants_name() {
        let mut s = Scheduler::new();
        s.choose_next();
    }

    #[test]
    fn a_higher_priority_task_is_chosen_before_a_lower_one() {
        let mut s = sched_with_idle();
        s.enqueue_runnable(id(1), PRIORITY_IDLE + 1);
        s.enqueue_runnable(id(2), PRIORITY_USER);
        assert_eq!(s.choose_next(), id(2));
        assert_eq!(s.choose_next(), id(1));
    }

    #[test]
    fn tick_requeues_the_current_task_at_its_priority_and_returns_the_next() {
        let mut s = sched_with_idle();
        s.enqueue_runnable(id(2), PRIORITY_USER);
        s.set_current(id(1));
        assert_eq!(s.tick(id(1), PRIORITY_USER), Some(id(2)));
        assert_eq!(
            s.current(),
            None,
            "tick clears current; the caller sets the successor"
        );
        assert_eq!(s.ticks(), 1);
        // the preempted task is back in the queue and comes round again
        assert_eq!(s.choose_next(), id(1));
    }

    #[test]
    fn yield_exit_fault_and_suspend_clear_current_and_pop_nothing() {
        for which in 0..4 {
            let mut s = sched_with_idle();
            s.enqueue_runnable(id(7), PRIORITY_USER);
            s.set_current(id(1));
            match which {
                0 => s.on_yield(id(1), PRIORITY_USER),
                1 => s.on_exit(),
                2 => s.on_fault(),
                _ => s.suspend_current(),
            }
            assert_eq!(s.current(), None, "case {which}");
            // nothing was popped: id(7) is still first in line (and, for a yield, id(1) joined behind it)
            assert_eq!(s.choose_next(), id(7), "case {which}");
            if which == 0 {
                assert_eq!(s.choose_next(), id(1));
            }
        }
    }

    #[test]
    fn a_task_enqueued_twice_is_queued_once() {
        let mut s = sched_with_idle();
        s.enqueue_runnable(id(1), PRIORITY_USER);
        s.enqueue_runnable(id(1), PRIORITY_USER);
        assert_eq!(s.choose_next(), id(1));
        assert_eq!(s.choose_next(), id(0), "SCHED-001: there was only one");
    }

    /// RFC-0.51-001 D14: a **restart-shaped** sequence. Enqueue N tasks, destroy one, tick M times, destroy the one that is running,
    /// reuse a slot (same index, newer generation): the scheduler never yields a forgotten id and never yields one id twice in a row of
    /// distinct picks (SCHED-001) -- the property a restart loop leans on at every cycle.
    #[test]
    fn a_restart_shaped_sequence_never_yields_a_forgotten_id_or_a_duplicate() {
        let mut s = sched_with_idle();
        let n = 6u16;
        for i in 1..=n {
            s.enqueue_runnable(id(i), PRIORITY_USER);
        }
        let mut forgotten: Vec<TaskId> = Vec::new();
        // destroy a queued task (task 3)
        s.forget(id(3));
        forgotten.push(id(3));
        // run: tick M times, always giving the CPU to what `tick` returned
        let mut cur = s.choose_next();
        s.set_current(cur);
        for step in 0..40 {
            assert!(
                !forgotten.contains(&cur),
                "step {step}: handed the CPU to a destroyed task {cur:?}"
            );
            if step == 10 {
                // destroy the task that is running right now (a kill of the current): `forget` clears it
                s.forget(cur);
                forgotten.push(cur);
                assert_eq!(s.current(), None);
                cur = s.choose_next();
                s.set_current(cur);
                continue;
            }
            if step == 20 {
                // the slot of the first destroyed task is reused: same index, NEXT generation. The old id stays forgotten.
                let reborn = TaskId::new(3, 1);
                s.enqueue_runnable(reborn, PRIORITY_USER);
            }
            if cur == id(0) {
                // idle ran because nothing else was ready: nothing to tick (idle is not requeued)
                cur = s.choose_next();
                s.set_current(cur);
                continue;
            }
            let next = s.tick(cur, PRIORITY_USER).unwrap();
            // SCHED-001: the task `tick` re-queued and the one it returned are never the same id unless it is the only one left
            s.set_current(next);
            cur = next;
        }
        // drain: every remaining pick is a live task, each at most once, never a forgotten one
        let mut seen: Vec<TaskId> = Vec::new();
        s.on_exit();
        loop {
            let t = s.choose_next();
            if t == id(0) {
                break;
            }
            assert!(!forgotten.contains(&t), "drain handed out destroyed {t:?}");
            assert!(
                !seen.contains(&t),
                "drain handed out {t:?} twice (SCHED-001)"
            );
            seen.push(t);
        }
        assert!(
            seen.contains(&TaskId::new(3, 1)),
            "the reused slot's new occupant is schedulable"
        );
    }
}
