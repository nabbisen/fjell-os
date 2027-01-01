# External Design — Capability & Lease

**Read against the tree at:** 0.57

This is the authority model. There is no `root`: a task can act on something only by a capability that it holds.

| | |
|---|---|
| Requirements | FR-KRN-003, FR-SEC-001 to 004, FR-AUD-003, NFR-SEC-001 ([how far each is met](../requirements/requirements-status.md)) |
| Decided in | [ADR-0.57-001](../adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md): how authority is given, named and ended |
| Design rules | [Authority and messages](../design-rules/authority.md) |
| Code | `crates/fjell-cap`, `crates/fjell-lease`, `crates/fjell-kernel/src/cap/`, `crates/fjell-kernel/src/lease/`, `crates/services/fjell-cap-broker` |

## 1. The model

- A **capability** is an object inside the kernel. It names one resource, a set of **rights** on it, and the lease it is bound to.
- A task holds a **handle**: 32 bits, with the number of a slot in its own table in the low half and the slot's generation in the high half. It cannot make one
  that works. When a slot is used again its generation rises, so an old handle names nothing. `u32::MAX` is never a handle.
- A **lease** is what makes authority end. A capability that is bound to a revoked lease fails at its next use, wherever it was copied to. A lease has
  an owner, the task that created it. **It does not expire with time.**

Every check is made in one place, `crates/fjell-cap/src/enforcement.rs`, and in this order: is there such a slot, does the generation match, does the slot
still hold something, the kind, the rights, the scope, the lease. The first that fails is the answer. The lease comes last, so a task that has no right to an object is never told that its lease was revoked.

## 2. Kinds and rights

| Kinds that a call checks today | |
|---|---|
| `Endpoint` | Messages |
| `TaskCreate`, `TaskControl` | Creating a task; starting, watching and ending one |
| `LeaseAdmin` | Creating, inspecting and revoking leases, and binding a capability to one |
| `MmioRegion`, `DmaRegion`, `Interrupt` | Devices |
| `AuditDrain` | Reading the audit ring |
| `Reboot`, `Clock` | Restarting the machine; reading the clock |
| `CapInstall` | Giving a capability to the task that is being served |

`crates/fjell-cap/src/rights.rs` lists all the kinds and the 33 rights. The other kinds are for parts of the system that do not exist yet: no call
checks one. The same is true of eight rights (`READ`, `WRITE`, `EXECUTE`, `REPLY`, `DROP`, `DMA_USE`, `BOOT_READ` and `IRQ_UNBIND`), which the
`capability-topology` check lists. Holding one gives nothing.

## 3. How a task gets a capability

| Way | What happens |
|---|---|
| **When it is created** | The kernel gives it the set written for its image in `task/spawn.rs`. All of it is bound to one **boot lease**, owned by the task that created it. `init` has none, and two test uses are left out by name: the `bootstrap-leases` check holds the list |
| **By `cap_copy` or `cap_mint`** | It copies one of its own, or makes one with fewer rights, for itself |
| **From the broker** | It asks `cap-broker`, which answers by its policy and installs a capability while it serves the request |

There is no other way. **No message carries a capability**, and no call names a task to give one to.

An installed capability is always of kind `Endpoint`. It is made from one that the broker holds, with no right the broker lacks, and is bound to a
lease that the broker owns. The kernel records every installation and every refusal. A requester can hold at most four grants.

## 4. How authority ends

| Act | Effect |
|---|---|
| `cap_drop` | The holder gives the capability up. It is the one way to do so: `cap_delete` was removed at 0.57 (RFC-0.57-012 D13) |
| `lease_revoke` | Every capability bound to the lease stops working, in every task. Only the owner of the lease can do it. One right, `LEASE_REVOKE_ANY`, goes round that, and only a test service holds it |
| A task ends | The kernel revokes its boot lease. **If the owner ends first, the lease stays**, so `init` can exit without taking authority from the services it started |

**There is no third way.** A capability does not know what it was derived from, and no call ends what was derived from it. A holder gives up each capability that it made with `cap_drop`: it chose the slots itself, and knows them. The owner of a lease ends everything that hangs on it at once, whatever was copied or narrowed from it. *Where a capability came from* is in the audit trail: each copy and each narrowing is recorded with its source and its target. (A call named `cap_revoke` did the first of these badly until 0.57, and was removed: **E-214**. Its number, 13, is not used again.)

`cap_bind_lease` binds a capability to a lease once, and never again, not even to the same lease. The caller must own the lease, and must hold
`LEASE_CREATE` and `LEASE_BIND`.

**What revoking does not undo:** memory that is already mapped. With a revoked `MmioRegion` or `DmaRegion` a task can map nothing more, but a window onto a
device, or a DMA page, that it already has stays until the task ends. It can no longer give the window back itself, because that call needs the capability too.

## 5. Revoking a lease during a message

Revoking is one step for every message in flight:

1. The epoch of the lease moves on. From here every capability bound to it fails.
2. A task that is waiting to send, or to receive, by such a capability is woken with `LeaseRevoked`.
3. A call that such a capability made, and that a server has already received, is cancelled. The caller is woken with `LeaseRevoked`.
4. If the server answers it afterwards, its reply is refused.

So authority that was withdrawn never leaves a task waiting. **The death of a service is not covered by this** (row 55 of
[Known Limitations](../releasing/v1-limitations.md)).

## 6. What is proved

Two properties are proved with Verus, and a release needs both proofs ([Proof Policy](../assurance/proofs/proof-gate-policy.md)):

- **Deriving never adds a right.** The rights of a child are always a subset of its parent's.
- **A revoked binding never works again**, not even after the slot of its lease is used for a new one. The epoch only rises, and a lease whose epoch
  cannot rise is retired.

The proofs are about these rules, written as a model beside the code. The system calls that use them are tested and not proved.

## 7. Limits today

| Limit | Row |
|---|---|
| The capabilities a task is created with are not recorded in the audit trail | 45 |
| When `init` has exited, nobody can withdraw a real service's start-up capabilities: `init` owned the leases, and no real service holds `LEASE_REVOKE_ANY` | 12 |
| Two calls need no capability | 54 |
| Some services hold more than they use, and nothing compares the two | 58 |
| Only `Endpoint` capabilities can be given to a running task | — |
| A capability does not survive a restart of the machine. Each boot gives them again | — |
