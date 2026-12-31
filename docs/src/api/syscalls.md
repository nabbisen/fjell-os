# System Calls

**Read against the tree at:** 0.57

How a program asks the kernel for something. A service does not write these registers itself: `fjell-syscall` has a wrapper for each call, and `fjell-sdk` hands on
the ones that a service needs. The `syscall-doc` check compares the numbers, names, wrappers and error values on this page with the code.
The other columns are kept by hand.

## How a call is made

The program puts the number of the call in `a7`, the arguments in `a0` to `a5`, and executes `ecall`.

| Register, afterwards | Holds |
|---|---|
| `a0` | `0` when it succeeded, otherwise a negative error code |
| `a1` to `a6` | What the call returns, if it returns something. For messages see the [IPC Register Layout](../abi/ipc-register-layout.md) |

The program continues at the instruction after the `ecall`. The numbers are defined in `crates/fjell-abi/src/syscall.rs`, the errors in
`crates/fjell-abi/src/error.rs`.

## The calls

*Needs* names the kind of capability, and the right that it must carry. The first argument is the handle of that capability.

| # | Name | `fjell-syscall` wrapper | What it does | Needs |
|---|---|---|---|---|
| 0 | `Yield` | `sys_yield` | Lets other tasks run | — |
| 1 | `Exit` | `sys_exit` | Ends the calling task, with a code | — |
| 2 | `DebugWrite` | `sys_debug_write_byte` (also reached via `sys_debug_write`, `sys_debug_writeln`) | Adds one byte to the console line of the task. The line is printed at a newline, or when it is full | — |
| 10 | `CapCopy` | `sys_cap_copy` | Copies a capability into another slot of the caller | `COPY` on that capability |
| 11 | `CapMint` | `sys_cap_mint` | Makes one with fewer rights from it | `MINT` on that capability |
| 12 | `CapDelete` | `sys_cap_delete` | The same as `CapDrop` | To hold it |
| 13 | `CapRevoke` | `sys_cap_revoke` | **Do not use it** (E-214). It is meant to remove what the caller derived from it with `cap_mint`, and leaves a part of that usable. Drop each one with `sys_cap_drop`. Whoever owns the lease ends all of it with `sys_lease_revoke` | `REVOKE` on that capability |
| 14 | `CapInspect` | `sys_cap_inspect` | Returns its kind, its rights and its badge, by name (`sys_cap_inspect` gives a `CapInfo`). The number that the kernel answers for a kind is the one that `CapKind::from_u8` reads back. A number that no kind has is `NotSupported`, and is never taken for a kind | `INSPECT` on that capability |
| 15 | `CapDrop` | `sys_cap_drop` | Empties the slot. Works for a capability whose lease is revoked, too | To hold it |
| 16 | `CapBindLease` | `sys_cap_bind_lease` | Binds a capability to a lease of the caller, once and for ever | `LeaseAdmin` with `LEASE_CREATE` and `LEASE_BIND` |
| 17 | `CapInstall` | `sys_cap_install` | Gives an `Endpoint` capability to the task whose request the caller is answering | `CapInstall` with `CAP_INSTALL`, and the capability it is made from |
| 18 | `PlatformReboot` | `sys_reboot` | Restarts the machine | `Reboot` with `REBOOT` |
| 20 | `IpcSend` | `sys_ipc_send` (also reached via `sys_ipc_send_words`) | Sends a message. **It waits until a receiver takes it** | `Endpoint` with `SEND` |
| 21 | `IpcRecv` | `sys_ipc_recv` (also reached via `sys_ipc_recv_msg`) | Waits for a message | `Endpoint` with `RECV` |
| 22 | `IpcCall` | `sys_ipc_call` (also reached via `sys_ipc_call_words`, `sys_ipc_call4`) | Sends a message and waits for the answer | `Endpoint` with `CALL` |
| 23 | `IpcReply` | `sys_ipc_reply` (also reached via `sys_ipc_reply4`) | Answers the call that the caller received | A call that waits for the answer |
| 24 | `IpcTryRecv` | `sys_ipc_try_recv` | Takes a message if one is waiting, and does not wait | `Endpoint` with `RECV` |
| 40 | `TaskSpawn` | `sys_task_spawn` (also reached via `sys_task_spawn_leased`) | Creates a task from an image, and gives it its first capabilities. It does not run yet | `TaskCreate` with `TASK_CREATE`, for that image |
| 41 | `TaskStart` | `sys_task_start` | Lets a created task run | `TaskControl` with `TASK_START` |
| 42 | `TaskStatus` | `sys_task_status` | Returns the state of a task | `TaskControl` with `TASK_STATUS` |
| 43 | `TaskKill` | `sys_task_kill` | Destroys a task, and frees what the kernel held for it | `TaskControl` with `TASK_KILL` |
| 50 | `LeaseCreate` | `sys_lease_create` | Creates a lease that the caller owns | `LeaseAdmin` with `LEASE_CREATE` |
| 51 | `LeaseRevoke` | `sys_lease_revoke` | Ends a lease that the caller owns | `LeaseAdmin` with `LEASE_REVOKE` |
| 52 | `LeaseInspect` | `sys_lease_inspect` | Returns the epoch of a lease | `LeaseAdmin` with `LEASE_INSPECT` |
| 60 | `AuditDrain` | `sys_audit_drain` | Takes records out of the audit ring, and says how many were lost | `AuditDrain` with `AUDIT_DRAIN` |
| 61 | `AuditWait` | `sys_audit_wait` | Waits until the ring holds a record. Says whether it had to wait (1) or not (0). One task can wait at a time: the next one gets `BadState` | `AuditDrain` with `AUDIT_DRAIN` |
| 80 | `PlatformInfoGet` | `sys_platform_info_get` | Returns the physical address of the virtio devices | — |
| 90 | `MmioMap` | `sys_mmio_map` | Maps a window onto the registers of a device | `MmioRegion` with `MMIO_MAP` |
| 91 | `MmioUnmap` | `sys_mmio_unmap` | Gives a whole window back | The same, for the same region |
| 100 | `IrqBind` | `sys_irq_bind` | Takes an interrupt line | `Interrupt` with `IRQ_BIND` |
| 101 | `IrqAck` | `sys_irq_ack` | Says that the interrupt has been handled | `Interrupt` with `IRQ_ACK` |
| 102 | `IrqWait` | `sys_irq_wait` | Waits for the interrupt | `Interrupt` with `IRQ_BIND` |
| 110 | `DmaAlloc` | `sys_dma_alloc` | Gets one page that a device can use | `DmaRegion` with `DMA_ALLOC` |
| 112 | `DmaRevoke` | `sys_dma_revoke` | Gives that page back | `DmaRegion` with `DMA_REVOKE` |
| 113 | `ClockNow` | `sys_clock_now_ns` | Returns a count of nanoseconds that only rises. Its zero is not defined, so only a difference means something. Nothing can wait for a time | `Clock` with `CLOCK_READ` |

**`DebugWrite` and `PlatformInfoGet` reach something outside the caller and need no capability.** That is a gap and not the design (row 54 of
[Known Limitations](../releasing/v1-limitations.md)).

Every call that is declared is answered, or it is retired (RFC-0.49-002). The numbers 111 (`DmaShare`) and 120 (`Reboot`) are retired and are never used again.

## The errors

A capability is checked in a fixed order: the slot, its generation, whether it still holds something, the kind, the rights, the scope, the lease. The first check that fails is the answer.

| Value | Name | Meaning |
|---|---|---|
| 0 | `Ok` | Success |
| -1 | `UnknownSyscall` | There is no call with this number |
| -2 | `InvalidArg` | An argument is out of range or malformed |
| -3 | `PermissionDenied` | The capability lacks the right, or is for another object |
| -4 | `BadState` | The object is not in a state that allows this |
| -5 | `InternalError` | An error inside the kernel |
| -10 | `InvalidCap` | The handle names nothing |
| -11 | `WrongType` | The capability is of another kind |
| -12 | `SlotEmpty` | The slot is empty |
| -13 | `SlotOccupied` | The slot to write to is not empty |
| -14 | `RightsExceed` | The new capability would have a right that its source lacks |
| -15 | `CapTransferDenied` | Not used: the kernel never returns it |
| -20 | `WouldBlock` | Nothing is waiting, and the call does not wait |
| -21 | `QueueFull` | The queue of the endpoint is full |
| -22 | `MsgTooLong` | The message claims more than four words, or a capability |
| -23 | `Canceled` | What the caller was waiting for was cancelled |
| -30 | `NoMemory` | There is no free memory frame |
| -31 | `AlreadyMapped` | The address is mapped already |
| -32 | `NotMapped` | Not used: the kernel never returns it |
| -33 | `InvalidAddress` | Not used today: the kernel never returns it. Meant for an address that the task may not use, where `audit_drain` says *Ok, no records* (E-213) |
| -34 | `NotSupported` | Not used: the kernel never returns it |
| -35 | `TaskTableFull` | There is no room for another task |
| -40 | `LeaseRevoked` | The lease of the capability was revoked |
| -41 | `LeaseExpired` | Not used: the kernel never returns it. A lease does not expire with time |
| -42 | `GenerationMismatch` | The slot has been used again since the handle was made |
| -43 | `LeaseTableFull` | There is no room for another lease |
| -44 | `LeaseQuotaExceeded` | The caller owns as many leases as one task may |
| -45 | `MmioQuotaExceeded` | The caller has as many device windows as one task may |
| -46 | `MmioTableFull` | There is no room for another device window |
| -47 | `TaskQuotaExceeded` | The caller has as many living children as its image may |

**`…TableFull` means that the system is out**, and the caller can do nothing about it. **`…QuotaExceeded` means that the caller is at its own limit**, and can try again
after it has given one back.

## What `init` is given

The kernel passes one page to the first task and to no other, with its address in `a1`. The page is read-only. It holds a `BootInfo` record
(`crates/fjell-abi/src/boot.rs`, version 2): how much memory the machine has, how many service images there are, and the digest of all of them. Five
more fields, for capability slots, are defined and have never been filled: they hold `BootInfo::ABSENT`, and `init` finds its capabilities by the constants in
`crates/fjell-abi/src/service.rs`.

The contract is the byte form, `BootInfo::to_bytes`: little-endian, without padding. A new field goes at the end, and raises the version.

## What else a service and the system agree on

| What | Where it is defined |
|---|---|
| The number of each service image | `ImageId` in `crates/fjell-abi/src/service.rs` |
| The label of each message, and what its words mean | `crates/fjell-service-api` |
| What is stored or sent | One crate for each format, in `crates/formats/` |
| What a service may say to a person | [Semantic Catalog](./semantic-catalog.md) |
| Which of these stays the same between versions | [Interface Stability](../abi/policy.md) |
