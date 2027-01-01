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
- The idle task has `PRIORITY_IDLE = 0` (bucket 0); when it is chosen, `schedule_next` executes `wfi` once and returns to the last task's registers. An interrupt that is waiting is taken before that task runs an instruction. This relies on `wfi` returning only for an interrupt, which QEMU does and the RISC-V specification does not promise (rule TASK-005, **E-204**).
- `PRIORITY_KERNEL_SERVICE = 64` is defined; no task is created at it.
- **Nothing interrupts a running task.** The code for a timer tick is there: it re-arms the timer, counts a task that used its whole time slice, and moves
  it to the back of its bucket. It never runs, because nothing enables the timer interrupt. A task gives the processor back only by a system call that
  yields or waits, by exiting or by faulting. **One that does none of these stops the node** (rule
  [SCHED-006](../design-rules/kernel.md#scheduler); row 52 of [Known Limitations](../releasing/v1-limitations.md#row-52)).

## The rules

What must always be true of tasks and the scheduler, and what keeps it true: [Design Rules: Kernel](../design-rules/kernel.md), `TASK` and `SCHED`.
