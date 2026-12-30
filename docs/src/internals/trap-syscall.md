# Trap and Syscall

**Read against the tree at:** 0.57

The trap path and the syscall convention as they are in `crates/fjell-kernel/src/trap/`. The register roles of the IPC syscalls are in [IPC register layout](../abi/ipc-register-layout.md), and every syscall number is in `fjell_abi::syscall::SyscallNumber`.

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
   - Timer handler      →  arm the next tick, note the preemption, request a yield
   - External interrupt →  claim from the PLIC, wake the task bound to the source
   - Fault handler      →  `handle_user_fault`: record the FaultInfo and an audit event;
                           `schedule_next` then marks the task Faulted
```

All scheduling happens inside `trap_dispatch`: there is no run loop in Rust that returns to user mode.

## Syscall calling convention

| Register | Role |
|---|---|
| `a7` | Syscall number |
| `a0`–`a5` | Arguments |
| `a0` (return) | Status (`0` = OK, negative = `SysError`) |
| `a1`.. (return) | Values on success: how many is each syscall's own. `IpcRecv` returns the tag in `a1`, four words in `a2`–`a5` and the sender identity in `a6` (its wrappers hand on the label, not the tag) |

After `ecall` dispatch, `sepc` is advanced by 4 before `sret`.

## The first syscalls

| Number | Name | Description |
|---|---|---|
| 0 | `sys_yield` | Voluntarily relinquish the CPU |
| 1 | `sys_exit` | Terminate the calling task |
| 2 | `sys_debug_write` | Append one byte (`a0`) to the calling task's console line; no capability is checked ([Syscall ABI](../reference/syscall-abi.md)) |

Capability, IPC, task, lease, device and clock syscalls follow in the same enum.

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

## Invariants

| ID | Invariant | Where it holds |
|---|---|---|
| TRAP-001 | `sepc` is incremented by 4 after every `ecall`. | `handle_syscall`, `trap/syscall.rs` |
| TRAP-002 | Unknown syscall number → `SysError::UnknownSyscall`; no panic. | `handle_syscall`, `trap/syscall.rs` |
| TRAP-003 | User page fault → `TaskState::Faulted`; no panic. | `handle_user_fault`, `trap/fault.rs` |
| TRAP-004 | Kernel page fault → panic (legitimate). | `handle_user_fault`, `trap/fault.rs` |
| TRAP-005 | `sepc` on `sret` is verified to be within canonical user VA range. | **No code checks it.** `first_entry` states it as a precondition |
| TRAP-006 | `sstatus.SPP` is `User` before every `sret` to user mode. | **No code checks it.** A frame's `sstatus` is written when a task is created (`task/spawn.rs`, `main.rs`) with SPP clear, and by the trap entry |
