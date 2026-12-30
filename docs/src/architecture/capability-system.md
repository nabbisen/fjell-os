# Capability System

**Read against the tree at:** 0.57

*References RFC 031 (require_cap), RFC 048 (handle-based), RFC 049 (rights).*

Authority is held as opaque handles in a per-task `CSpace`. A syscall that reaches a resource names a handle, and the kernel checks (`require_cap`) that it is live, that it is of the kind the call needs, that it carries the rights the call needs, that its scope covers the object, and that its lease, if it has one, is still active ([Leases](./leases.md)).

**Four syscalls take no handle:** `Yield`, `Exit`, `DebugWrite` (a byte onto the calling task's own console line; the [syscall reference](../api/syscalls.md) lists it as *dev only*) and `PlatformInfoGet` (the physical address of the virtio-blk device, which is informational). Every other syscall names a capability. A capability can be copied, or minted with **fewer** rights, and never with more (`RightsExceed`; the rule is proved in Verus, see the [overview](./overview.md)).

There are no file descriptors and no `setuid`: a task has what its CSpace holds, plus those four calls.
