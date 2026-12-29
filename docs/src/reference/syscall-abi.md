# Syscall ABI

**Read against the tree at:** 0.57

The numbers are defined in `crates/fjell-abi/src/syscall.rs` and the error codes in `crates/fjell-abi/src/error.rs`.  Calling convention:

| Register | Role |
|---|---|
| `a7` | Syscall number |
| `a0`–`a5` | Arguments (in order) |
| `a0` (return) | `SysError` code (`0` = OK, negative = error) |
| `a1`–`a5` (return) | Optional return values on success, for the syscalls that have them (`sys_clock_now` returns the time in `a1`; the IPC calls return a tag in `a1` and words in `a2`–`a5`, and a receive also sets `a6`: see the [IPC register layout](../abi/ipc-register-layout.md)) |

`sepc` is advanced by 4 after every `ecall` before `sret`.

## M2 syscalls

*This is the **M2 subset** (three syscalls). The whole catalogue -- every declared syscall, with its number and wrappers -- is [Syscall Reference](../api/syscalls.md), which the `syscall-doc` subcheck holds equal to `SyscallNumber`.*

| Number | Name | Arguments | Returns |
|---|---|---|---|
| 0 | `sys_yield` | — | OK |
| 1 | `sys_exit` | `a0`: exit code | never |
| 2 | `sys_debug_write` | `a0`: **one byte** (the low eight bits) | OK, or InternalError if the caller has no slot in the kernel's console-line table |

`sys_debug_write` takes one byte per `ecall`: the kernel appends it to the calling task's console line and prints the line when it sees a newline
or the line fills. The helpers in `fjell-syscall` (`sys_debug_write(&str)`, `sys_debug_writeln`) loop over the bytes. **It checks no capability**: any
task may call it, and every service prints through it. The [Syscall Reference](../api/syscalls.md) marks it *Debug (dev only)*; the kernel does not
enforce that.

## Error codes

| Value | Name | Meaning |
|---|---|---|
| 0 | `Ok` | Success |
| -1 | `UnknownSyscall` | No such syscall number |
| -2 | `InvalidArg` | Argument out of range or malformed |
| -3 | `PermissionDenied` | Caller lacks required capability |
| -4 | `BadState` | Object is in wrong state for this operation |
| -5 | `InternalError` | Kernel-internal error |
| -10 | `InvalidCap` | Handle is invalid or its generation was recycled |
| -11 | `WrongType` | Capability kind mismatch |
| -12 | `SlotEmpty` | CSpace slot is empty |
| -13 | `SlotOccupied` | Destination slot already occupied |
| -14 | `RightsExceed` | `cap_mint` granted more rights than the source holds |
| -15 | `CapTransferDenied` | Transfer not permitted by the source's rights |
| -20 | `WouldBlock` | Non-blocking operation would have blocked |
| -21 | `QueueFull` | Endpoint send or receive queue is full |
| -22 | `MsgTooLong` | Message exceeds the word or capability limit |
| -23 | `Canceled` | Waiting endpoint or reply edge was cancelled |
| -30 | `NoMemory` | The frame allocator is out of physical frames |
| -31 | `AlreadyMapped` | Virtual address already mapped |
| -32 | `NotMapped` | Virtual address is not mapped |
| -33 | `InvalidAddress` | Address is canonical-invalid or in the kernel range |
| -34 | `NotSupported` | The operation is not supported |
| -35 | `TaskTableFull` | The task table has no free slot — *the table is full*, as distinct from `NoMemory` (RFC-0.34-002) |
| -40 | `LeaseRevoked` | The capability's lease has been revoked (epoch mismatch or state `Revoked`) |
| -41 | `LeaseExpired` | Lease not yet active, or epoch check invalid |
| -42 | `GenerationMismatch` | Handle generation does not match the slot's current generation |
| -43 | `LeaseTableFull` | The lease table has no free or reclaimable slot — *the system* is out (RFC-0.46-001) |
| -44 | `LeaseQuotaExceeded` | The caller already owns the maximum number of `Active` leases — *this owner* is at its share; retryable after revoking one of its own |
| -45 | `MmioQuotaExceeded` | The caller already holds the maximum number of device mappings — *this owner* is at its share; retryable after unmapping one of its own (RFC-0.51-002) |
| -46 | `MmioTableFull` | The device-mapping table has no free entry for anyone — *the system* is out; not retryable by this caller (RFC-0.51-002) |
| -47 | `TaskQuotaExceeded` | The spawner already has the maximum live children its image is allowed — *this spawner* is at its share; retryable after one of its children exits (RFC-0.51-001) |
