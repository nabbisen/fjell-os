//! Fixed-priority round-robin scheduler. **The type lives in `fjell-task`** (RFC-0.51-001 D14: `forget`, `choose_next` and `tick` had no
//! test and a restart loop drives them harder than any boot); this file keeps the one thing that needs the kernel -- telling the audit ring
//! who has the CPU -- and re-exports the rest so every `task::scheduler::...` path is unchanged.

use super::id::TaskId;

pub use fjell_task::ready_queue::{PRIORITY_IDLE, PRIORITY_USER};
pub use fjell_task::scheduler::Scheduler;

/// Give `id` the CPU: record it as current **and** say so to the audit ring, which cannot ask (RFC-0.41-006 R1).
///
/// The seam of the extraction: `Scheduler::set_current` is pure, so this is the one place the two happen together. It is called where a
/// task is given the CPU -- `trap::dispatch` after `choose_next`, and `main`'s first dispatch. **Calling `sched.set_current` directly at a
/// new site would silently skip the audit note**, which is why the method is not used by name anywhere else.
pub fn dispatch_to(sched: &mut Scheduler, id: TaskId) {
    sched.set_current(id);
    crate::audit::ring::AUDIT.note_running(id.index);
}
