# ADR-0.57-001 — How Authority Is Given, Named and Ended

**Status:** Accepted
**Date:** 2026-12-30 (0.57, RFC-0.57-002 Amendment 6)
**Replaces in part:** ADR-0002 (how a capability is transferred), ADR-0003 (the epoch wraps), ADR-0004 (a service is identified by
`ServiceId`), ADR-0006 (the kernel scans for the device, and `TaskCreate` gates the mapping). The rest of those four stands.
**Records decisions already taken.** Accepted RFCs made each of these changes, and no ADR said so. Reading the ADRs against the tree
found it.

**Read against the tree at:** 0.57

## Context

Four early ADRs say how a task gets authority, who a task is, and how authority ends. Each was changed later, for a safety reason, by
an RFC. The ADRs kept the first design, so a reader who trusted them would expect capabilities inside messages, a service identified
by a tag that nothing reads, a revoked lease whose epoch can come round again, and a kernel that searches the hardware.

## Decision

1. **A capability reaches another task in two ways only:** the grants the kernel makes when it creates the task, and `sys_cap_install`,
   which installs an `Endpoint` capability into the task whose request is being answered. The installer must hold the capability it
   derives from, rights only narrow, and the new capability is bound to a lease (RFC-0.45-002, RFC-0.46-002). `cap_copy` and `cap_mint`
   act inside the caller's own table. **An IPC message carries no capability** (RFC-0.57-008).
2. **A task is named by the kernel.** A service is its `ImageId`, which the kernel attaches to each message it delivers (RFC 055). No
   service believes an identity written in a payload.
3. **A revoked capability stays revoked.** A revoked lease's slot is used again under a new generation, and its epoch goes on from where it
   was. Neither number wraps: a slot that has reached the top of either is retired (RFC-0.46-001).
4. **A device is reached by a capability for that device's region.** Mapping needs an `MmioRegion` capability and DMA a `DmaRegion`
   capability. The kernel holds a fixed table of regions and does not search for devices.

## Consequences

- Every path by which authority moves is a kernel call with a check in it, so there is one place to read and to audit.
- A service cannot hand a capability to a third service. It asks the broker, which can give only what it holds. That costs a request,
  and it is the price of being able to say who may hold what.
- A lease slot is lost after it has been used again 65,535 times, the top of its generation. That is preferred to an old capability
  becoming valid again.
- A board with other devices needs a change to the kernel's table until the table comes from a board profile. No board other than
  QEMU `virt` is supported today ([v1.0 Known Limitations](../releasing/v1-limitations.md), row 1).

## Current pages

[Capability system](../architecture/capability-system.md), [leases](../architecture/leases.md), [IPC](../external-design/ipc.md),
[kernel](../external-design/kernel.md).
