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
| `Running → Runnable` | `sys_yield`. Nothing else: the timer interrupt is off (below) |
| `Running → Blocked` | IPC wait (`BlockReason::Ipc { call, slot }`, set in `cap/syscall.rs`: the call and the slot it waits in), `sys_irq_wait` (`Irq`), `sys_audit_wait` (`AuditRing`) |
| `Running → Faulted` | A user page fault, an illegal instruction, or any other trap cause from user mode. **An unknown syscall number does not fault the task**: it returns `UnknownSyscall` |
| `Running → Exited` | `sys_exit` |
| `Blocked → Runnable` | The IPC delivered, the interrupt arrived, the audit ring received a record |

`Faulted` and `Exited` are terminal: the scheduler never re-enqueues them. The slot and the task's status stay until a `TASK_KILL` holder destroys it, and then the slot is free for another task.

## Scheduler

Single-hart fixed-priority round-robin. The ready queue (`ReadyQueue`) has 8 buckets, `priority * 8 / 256`; within a bucket tasks run in the order they were enqueued, and the highest non-empty bucket runs first.

- Every task a service or the kernel creates runs at `PRIORITY_USER = 32`, which is bucket 1. In practice the queue has two buckets in use: user tasks and idle.
- The idle task has `PRIORITY_IDLE = 0` (bucket 0). **When it is chosen, the kernel stays in the kernel** (rule TASK-005, E-204): `schedule_next` waits until an interrupt is pending *and* enabled (`sip & sie`, for the two sources the kernel takes, the external one and the timer), takes it there, and chooses again. It leaves with one thing only, a task that it has just marked as running: it takes no frame from its caller to fall back to, and an id that names no task, and a task that has ended, are chosen past. `wfi` is a hint inside that loop: the RISC-V specification lets it return for no reason, and then the loop asks again. What counts as a reason is `fjell_task::interrupt_wait::awaited`, with host tests. **The branch is reached in the tiers that end their own programs.** `fjell-service-manager` is not what keeps a task ready: it calls `sys_yield` once and then blocks in `recv`. The program that yielded for ever was `svc-timeout`, which `neg-test` starts in every boot; it ends now, when its probe has an answer, so that `ipc`, `uart-rx`, `task-lifecycle` and the other tiers reach the wait. The kernel says so once (*nothing is ready to run; waiting for an interrupt*), and the tier `uart-rx-idle` types its byte after that line.
- `PRIORITY_KERNEL_SERVICE = 64` is defined; no task is created at it.
- **Nothing interrupts a running task.** The code for a timer tick is there: it re-arms the timer, counts a task that used its whole time slice, and moves
  it to the back of its bucket. It never runs, because nothing enables the timer interrupt. A task gives the processor back only by a system call that
  yields or waits, by exiting or by faulting. **One that does none of these stops the node** (rule
  [SCHED-006](../design-rules/kernel.md#scheduler); row 52 of [Known Limitations](../releasing/v1-limitations.md#row-52)).

## The rules

What must always be true of tasks and the scheduler, and what keeps it true: [Design Rules: Kernel](../design-rules/kernel.md), `TASK` and `SCHED`.
