# Design Rules

**Status:** Normative — a rule changes only by a decision ([ADR](../adr/) or RFC), never to match the code.

**Read against the tree at:** 0.57

A [requirement](../requirements/requirements-definition.md) says what the system must do. A **design rule** says what must always be true
inside it for that to work. Each rule has a permanent number, and code comments, tests and RFCs cite it.

**When a rule and the code differ, decide first which one is wrong.** Usually it is the code.

## The pages

| Page | What its rules are about | Rule numbers |
|---|---|---|
| [Kernel](./kernel.md) | Memory, tasks, the scheduler, traps, what the kernel leaves to others | `MM-PHY` `MM-VM` `TASK` `SCHED` `TRAP` `KBOOT` `K-M8` `DMA` |
| [Authority and messages](./authority.md) | Capabilities, leases, the broker, message delivery | `CAP` `CS` `CAP-RIGHTS` `LEASE` `BROKER` `BOOT-INV` `CALL` `SCHED-IPC` `IPC-INV` |
| [Services](./services.md) | Starting, restarting, health, configuration, drivers, power | `SVC` `HEALTH` `CFG` `DEV` `PWR` |
| [Audit](./audit.md) | What is recorded, and by whom | `AUD` |
| [Semantic streams](./semantic.md) | Nodes, actions, presentations | `INTENT` `STATE` `EVENT` `SEM` `CHUNK` `ACTION` `PROXY` `POLICY` `EXPORT` |
| [Storage and upgrade](./storage.md) | Block writes, the state store, boot control, installing a system | `BLK` `STORE` `BOOTCTL` `BCB-VERUS` `UPG` |
| [Trust and recovery](./trust-and-recovery.md) | Verification, keys, the system image, snapshots, measurement, attestation, recovery | `VERIFY` `KEY` `REL` `ROOTFS` `SNAP` `FRESH` `PROV` `MEASURE` `ATTEST` `REC` `SYNC-EXT` |

## The *Today* column

| Word | Meaning |
|---|---|
| **Held** | True, and something keeps it true: a test, a check, or the shape of the code. The row names it |
| **Unchecked** | True today, because the code is written that way. Nothing would notice if it stopped |
| **Partly held** | True in some cases. The row says which are missing |
| **Not held** | False today |
| **Not built** | The part of the system the rule is about does not exist yet. The rule waits for it |
| **Replaced** | A decision put another rule in its place. The row names the decision |

*Row 52* means row 52 of [Known Limitations](../releasing/v1-limitations.md#row-52). `NEG:…` is a line that a test boot prints and a test tier requires.

## Where the rules come from

Most are from the internal design of 0.1.0, written milestone by milestone (M2 to M8) in 2026-05. Those documents are in Japanese and are not in this
repository. Until 2026-12-31 the repository held 44 of their 372 rules, and nothing said that the others existed. All of them are here now. Where a
design document states one rule twice, the second number is in brackets after the first. Those documents also state things without a number. Such a rule says *design of
M5*, or *founding architecture*, and got its number here.

The other rules come from RFCs, which each row names. A new rule gets the next free number of its family, here, in the same change as its decision.
