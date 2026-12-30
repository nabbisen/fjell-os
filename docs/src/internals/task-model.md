# Task Model

**Read against the tree at:** 0.57

The task and the scheduler as built: `crates/fjell-task/src/` (`tcb.rs`, `scheduler.rs`, `ready_queue.rs`, host-testable) and `crates/fjell-kernel/src/task/` and `trap/dispatch.rs` (the kernel's use of them).

## Task Control Block (TCB)

A `Task` holds two register save areas:

- **`TrapFrame`** — all 32 GPRs plus `sstatus`, `sepc`, `scause`, `stval`.
  Saved and restored on every kernel entry and `sret`.
- **`KernelContext`** — callee-saved registers (`s0–s11`, `ra`, `sp`), with a
  `context_switch` routine in `task/context.rs`. **Nothing calls it:** the kernel
  never switches between kernel contexts, and nothing reads a task's
  `kernel_context` outside its constructor. A switch between tasks is a return
  from `trap_dispatch` with another task's `TrapFrame` ([Trap and syscall](trap-syscall.md)).

## Task states

```
Empty → Created → Runnable ⇄ Running → Exited(i32)
                     ⇅                → Faulted(FaultInfo)
                  Blocked(reason) ←── Running
```

| Transition | Trigger |
|---|---|
| `Created → Runnable` | `sys_task_start` (`TaskStart`), which enqueues the task |
| `Runnable → Running` | Scheduler picks this task |
| `Running → Runnable` | `sys_yield` or the timer interrupt |
| `Running → Blocked` | IPC wait (`BlockReason::ReservedForIpc`, set in `cap/syscall.rs`), `sys_irq_wait` (`Irq`), `sys_audit_wait` (`AuditRing`) |
| `Running → Faulted` | A user page fault, an illegal instruction, or any other trap cause from user mode. **An unknown syscall number does not fault the task**: it returns `UnknownSyscall` |
| `Running → Exited` | `sys_exit` |
| `Blocked → Runnable` | The IPC delivered, the interrupt arrived, the audit ring received a record |

`Faulted` and `Exited` are terminal: the scheduler never re-enqueues them. The slot and the task's status stay until a `TASK_KILL` holder destroys it, and then the slot is free for another task.

## Scheduler

Single-hart fixed-priority round-robin. The ready queue (`ReadyQueue`) has 8 buckets, `priority * 8 / 256`; within a bucket tasks run in the order they were enqueued, and the highest non-empty bucket runs first.

- Every task a service or the kernel creates runs at `PRIORITY_USER = 32`, which is bucket 1. In practice the queue has two buckets in use: user tasks and idle.
- The idle task has `PRIORITY_IDLE = 0` (bucket 0); when it is chosen, `schedule_next` executes `wfi` until the next interrupt.
- `PRIORITY_KERNEL_SERVICE = 64` is defined; no task is created at it.
- Preemption is by the CLINT timer: each tick re-arms the timer and the running task goes to the back of its bucket. `sys_yield` does the same voluntarily.

## Invariants

| ID | Invariant | Where it holds |
|---|---|---|
| TASK-003 | At most one task is in `Running` state at any time. | Single hart; `Scheduler::set_current` holds one id. Not asserted |
| TASK-004 | Only `Runnable` tasks appear in the ready queue. | By the callers of `enqueue_runnable`; not asserted |
| TASK-005 | `Faulted` and `Exited` tasks are never re-enqueued. | `schedule_next` enqueues only on the yield and preemption paths, and refuses to dispatch an ended task (`[sched] BUG: dispatched dead task`) |
| TASK-006 | Each task owns exactly one `AddressSpace`. | `Task` has one `satp_root_pfn` |
| SCHED-001 | The same `TaskId` never appears twice in the ready queue. | `ReadyQueue::enqueue` refuses a duplicate **within its bucket**; tests in `fjell-task` |
| SCHED-005 | The idle task never reaches `Exited`. | `choose_next` panics if no idle task is set; tests in `fjell-task` |
