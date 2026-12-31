# Trap and Syscall

**Read against the tree at:** 0.57

What happens between an `ecall`, a fault or an interrupt and the next instruction of a task. The code is in `crates/fjell-kernel/src/trap/`.

## Trap path (three layers)

```
1. Assembly trap entry  (`supervisor_trap_entry`, trap/entry.rs; `stvec`, direct mode)
   - CSRRW swaps `t6` with `sscratch`; the sscratch record holds the kernel
     stack pointer and the pointer to the current task's TrapFrame
   - Save x1..x31 and sstatus, sepc, scause, stval into that TrapFrame
     (a field of the task, not a slot on the kernel stack)
   - Switch to the kernel stack
   - Call Rust `trap_dispatch(tf) -> *mut TrapFrame`
   - Restore the frame `trap_dispatch` returns, which may be another task's, and `sret`

2. Rust trap dispatch  (trap/dispatch.rs)
   - Decode scause: UserEcall | SupervisorTimer | SupervisorExternal |
     InstructionPageFault | LoadPageFault | StorePageFault | IllegalInstruction | Other
   - After the handler, `schedule_next` applies the result to the current
     task (exit, fault, yield, preemption) and chooses the next one

3. Handler
   - Syscall handler    →  `handle_syscall`: every syscall; `sepc += 4`
   - Timer handler      →  arm the next tick, note the preemption, request a yield.
                           Never reached: the timer interrupt is off (rule SCHED-006)
   - External interrupt →  claim from the PLIC, wake the task bound to the source
   - Fault handler      →  `handle_user_fault`: record the FaultInfo and an audit event;
                           `schedule_next` then marks the task Faulted
```

All scheduling happens inside `trap_dispatch`: there is no run loop in Rust that returns to user mode.

How a program makes a call, what each call does and what it needs are in [System Calls](../api/syscalls.md). After the call, `sepc` is advanced by 4 before `sret`.

## Fault containment

User faults do **not** panic the kernel:

```
user page fault / illegal instruction / any other trap cause from user mode
    → FaultInfo { cause, sepc, stval }
    → audit ring: TaskFault
    → schedule_next marks the task: task.state = TaskState::Faulted(info)
      and chooses another task, or idle
```

An **unknown syscall number** is not a fault: the caller gets `SysError::UnknownSyscall` in `a0` and runs on (TRAP-002).

Kernel-mode faults are treated as unrecoverable and panic.

## The rules

What must always be true of a trap, and what keeps it true: [Design Rules: Kernel](../design-rules/kernel.md), `TRAP`.
