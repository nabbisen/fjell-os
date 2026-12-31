# Design Philosophy

**Status:** Normative — a principle changes only by a decision of the project owner, never to match the code.

**Read against the tree at:** 0.57

Six principles apply at every layer of Fjell OS. Under each one, *Today* says how far the system is. *Row 54* means row 54 of
[Known Limitations](../releasing/v1-limitations.md).

## Small core

The kernel does exactly five things: address-space isolation, task management, IPC, capability enforcement, and interrupt handling. Nothing else
belongs inside the trust boundary. Every kilobyte added to the kernel is a kilobyte that must be formally reasoned about.

*Today:* it holds, with one addition. The kernel also contains the mechanisms that the five need: leases, the audit ring, device mapping, DMA and
the clock. The addition is a policy: **which capabilities a service starts with is a table in the kernel** (`task/spawn.rs`). The founding design kept every such
decision outside the kernel, in the broker. [ADR-0.57-001](../adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md) accepted the table.

## Explicit boundary

There is no ambient authority. A service cannot read a file, send an IPC message, or access a device register unless it holds a capability that
explicitly grants that right. The source and chain of every capability is auditable.

*Today:* two calls need no capability (row 54). The capabilities that a task is created with are not recorded, so their source cannot be
audited (row 45).

## No ambient authority

Root does not exist. Privilege escalation through a SUID binary, a kernel module, or an LD_PRELOAD is structurally impossible: there is no
privilege level to escalate to. Authority flows only downward: a capability is copied or narrowed, never widened.

*Today:* it holds. A task can pass on no more than it has ([rules CAP-005 and CAP-006](../design-rules/authority.md#capabilities)).

## Readable state

Every significant kernel transition — VM mapping, task switch, syscall, capability delegation — is recorded in an append-only audit ring. The ring
can be flushed to JSON Lines and read by any tool without specialist knowledge.

*Today:* the ring records task, capability, lease and message events, and `auditd` prints them as JSON Lines. It does not record a memory mapping,
an ordinary system call, or several privileged operations, and some records say what did not happen (row 45). Nothing is stored (row 37).

## Semantic interface (ABDD)

Applications emit structured *intent* — a description of what they want the user to understand or decide — rather than pixel coordinates. A
Presentation Proxy translates that intent into whatever modality the user needs: terminal text, synthesized speech, braille, or machine-readable
JSON. The OS never hard-codes presentation logic.

*Today:* two proxies exist, for text and for braille cells. There is no speech and no JSON (row 8).

## Recoverable system

Updates are atomic A/B image swaps. Configurations are declarative TOML checked before application. A failed update or bad configuration never
produces an unbootable system; the previous state is always reachable.

*Today:* not built. A node cannot be updated (row 42) and has no configuration (row 48). What exists is the boot-control block that holds the two
slots, and its proved handling of an interrupted write.

---

## What Fjell OS deliberately is not

| Temptation | Why we refuse it |
|---|---|
| Monolithic kernel with "fast paths" | Every line in the kernel expands the verification surface |
| POSIX compatibility shim | Compatibility constraints would require ambient authority |
| GUI stack in the kernel | Pixels are not semantics; rendering belongs in user space |
| AI-native kernel | AI is a proxy concern, not a scheduling primitive |
| Root-based privilege | Root is ambient authority by another name |
