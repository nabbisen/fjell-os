# Design Philosophy

**Read against the tree at:** 0.57

Fjell OS is guided by six principles that apply at every layer of the system.

## Small core

The kernel does five things: address-space isolation, task management, IPC,
capability enforcement, and interrupt handling — and the mechanism each of those
needs (leases, the audit ring, device mapping and DMA, the clock). Nothing else
belongs inside the trust boundary.  Every kilobyte added to the kernel is a kilobyte
that must be formally reasoned about.

## Explicit boundary

There is almost no ambient authority.  A service cannot read a file, send an IPC
message, or access a device register unless it holds a capability that
explicitly grants that right.  The kernel records capability operations in the
audit ring. Two calls check no capability and reach beyond the caller: any task may
write a byte to the console, and any task may read the address of the virtio device
region ([v1.0 direction](../identity/v1-direction.md), invariant I1).

## No ambient authority

Root does not exist.  Privilege escalation through a SUID binary, a kernel
module, or an LD_PRELOAD is structurally impossible — there is no privilege
level to escalate to.  Authority is held as capabilities derived from one
another, and a holder can pass on no more than it has (`cap_mint` refuses rights
beyond the source's, with `RightsExceed`); the kernel issues the first ones at boot.

## Readable state

The kernel records its transitions in an append-only audit ring: boot, task
creation, switch, exit and fault, capability copy, mint, drop, delete, revoke and
install, IPC send, receive, call, reply and denial, lease revocation, an unknown
syscall. **Not every kind the format names is recorded**: nothing appends `VmMap`
or the general `Syscall` kind. `auditd` drains the ring and writes each record as a
JSON Lines entry to the console; **nothing persists the log**
([row 37 of the known limitations](../releasing/v1-limitations.md), E-156).

## Semantic interface (ABDD)

Applications emit structured *intent* — a description of what they want the
user to understand or decide — rather than pixel coordinates.  A Presentation
Proxy translates that intent into the modality the user needs.  Two proxies
are built, `fjell-proxy-text` and `fjell-proxy-braille`; speech and a machine-readable
form are not.  The OS never hard-codes presentation logic in a service.

## Recoverable system

**The design** is that an update is an A/B image swap, that configurations are
declarative TOML checked before application, and that a failed update falls back
to the last confirmed slot.

**What is built** is the boot-control block that holds the two slots and the rule
for moving between them (its handling of interrupted writes is proved), and the
signing and checking of bundles on the host. **What is not built** is the swap:
nothing on a node writes a second system image or starts the kernel from a slot,
so no update can be applied and no fallback can happen
([v1.0 Known Limitations](../releasing/v1-limitations.md), row 42). The previous
state is not always reachable either: a node whose state store the boot cannot
read halts rather than start over, and returns to service only on a disk it may
format ([Operator Recovery Guide](../operations/recovery-guide.md), §3.8).

---

## What Fjell OS deliberately is not

| Temptation | Why we refuse it |
|---|---|
| Monolithic kernel with "fast paths" | Every line in the kernel expands the verification surface |
| POSIX compatibility shim | Compatibility constraints would require ambient authority |
| GUI stack in the kernel | Pixels are not semantics; rendering belongs in user space |
| AI-native kernel | AI is a proxy concern, not a scheduling primitive |
| Root-based privilege | Root is ambient authority by another name |
