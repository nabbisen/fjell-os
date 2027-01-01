# External Design — Audit & Observability

**Read against the tree at:** 0.57

What a node records about itself, and how somebody can read it. Auditing is a requirement of the system and not a feature that can be switched off.

| | |
|---|---|
| Requirements | FR-AUD-001 to 005, NFR-SEC-003 and 004 ([how far each is met](../requirements/requirements-status.md)) |
| Design rules | [Audit](../design-rules/audit.md), with the table of [what must be visible, and where](../design-rules/audit.md#what-must-be-visible-and-where) |
| Code | `crates/fjell-kernel/src/audit/`, `crates/formats/fjell-audit-format`, `crates/services/fjell-auditd` |

**Today the trail is printed on the node's console, and it is gone when the power is** (row 37 of [Known Limitations](../releasing/v1-limitations.md#row-37)).

## 1. The trail

The kernel writes every record, into a ring of 256 records in its own memory. No service can write one, and none can change one.

`auditd` reads the ring with `audit_drain` and waits for more with `audit_wait`. Both need an `AuditDrain` capability. It prints each record as one line of JSON:

```json
{"seq":7,"kind":"cap.mint","arg0":3,"arg1":9,"result":0,"task":4,"tick":812}
```

| Field | Meaning |
|---|---|
| `seq` | The number of the record. It rises by one and never repeats |
| `kind` | What happened |
| `arg0`, `arg1` | Details, by kind |
| `result` | 0 when it succeeded, otherwise the negative value of the `SysError` |
| `task` | The slot of the task that was running, or `null` |
| `tick` | How many traps the kernel had taken. **It orders the records, and it is not a time** |

The binary form that `audit_drain` hands out is `AuditRecordBin`, 32 bytes, in `fjell-audit-format`.

## 2. What is recorded

| Subject | Recorded | Not recorded |
|---|---|---|
| Capabilities | Copying, minting, deleting, dropping, revoking. Installing, and a refused install | The capabilities that a task is created with (row 45) |
| Leases | Revoking. Binding, as `lease.bound`. A refused binding, and a refused revocation | Creating one |
| Messages | Send, receive, call and reply. **Every refusal**, as `ipc.denied`, with the slot, the number of the call and the error. A task that a revocation woke, with the slot and the call that it waited in | That nothing was waiting (`WouldBlock`), which is an answer and not a refusal |
| Tasks | The start of the kernel, exit and fault, and the creation of `init` | The creation of any other task |
| Calls | An unknown call. A refused message, and a refused change of a capability or a lease binding | Other refusals (row 11) |
| Privileged operations | — | Mapping a device, DMA, binding an interrupt, restarting the machine (row 45) |

The format also has kinds for a memory mapping, a page fault, a system call, a change of task, and a task that used up its time. The kernel writes none of these.
A change of task is left out on purpose: there would be so many that they would push out what matters. **Messages are not left out, and they can do exactly that** (row 66).

**What an `ipc.denied` says.** `arg0` is the slot of the handle the call was made with (`0xFFFF` for a reply, which names none), `arg1` is the number of the call (send 20,
receive 21, call 22, reply 23, try-receive 24), and `result` is the error. A task that was **woken** because its lease was revoked has a record of its own,
about that task, with the slot and the call that it waited in and `LeaseRevoked`. A revocation that nobody waited on leaves `lease.revoked` and nothing else.
(Before 0.57 the kernel wrote an `ipc.denied` beside every revocation, with the lease and the epoch where the slot and the call belong and a `result` of 0: 283 of the 284 in a boot.)

**A refusal that repeats is counted.** The first is written in full. The same one again, by the same task, is written the 2nd, 4th, 8th time and so on, as `refused.again`: `arg0` is the
number of the kind that was refused (24 for `ipc.denied`), `arg1` how many times it has been refused, `result` the error. A different refusal in between starts the count again.
A program that asks a thousand times after its lease is gone leaves ten records, the last of them saying 512: the trail does not say 1000, because the next record would be the 1024th.
What is kept is for each place in the task table, and it is cleared when the place is freed.

**A `cap.copy`, `cap.mint` or `cap.drop` says whether it was done.** `result` is 0 when it was, and the error when it was not (the slot was taken, the right was missing, the source had less
than was asked for). `arg0` is the handle of the source with its generation, and `arg1` the destination slot (for `cap.drop`, the handle that was dropped and `0`). A binding is `lease.bound`: the lease in `arg0` and the slot in `arg1`. A refused install, binding and revocation (`cap.install_rejected`,
`lease.bind_rejected`, `lease.revoke_rejected`) are counted in the same way. The numbers: `refused.again` is `25` and `lease.bound` is `0x0603`; `12` was `cap.delete` (removed with the call, RFC-0.57-012 D13) and is not used again, as `13` is not.

## 3. Nothing is lost in silence

When the ring is full, the **newest** record is dropped and counted. Records that are already there stay. The next drain says how many were dropped, and `auditd`
prints a notice at the place in the trail where they are missing:

```json
{"gap":{"dropped":12,"after_seq":341}}
```

A dropped record gets no number, so the notice is the only sign of the gap.

## 4. What the design still asks for

| Part | State |
|---|---|
| **A trail that survives a power cut**, and shows tampering | Not built. `fjell-audit-format` defines a record and a segment header for the disk (RFC 041), and nothing writes or reads them |
| **Asking for the state of the node**: services, tasks, capabilities, memory, connections, devices, configuration, power, image | Not built (row 51) |
| **Exporting state** as TOML, JSON Lines, CSV or Markdown | Not built (row 51). `diagnosticsd` builds a binary bundle in memory, and it cannot leave the node |
| **Recording what a service decides**: a policy refusal, a confirmation, a rollback, a change of configuration | Not built. A service prints a line on the console, which is not a record (row 11) |

A presentation shows the state of the boot ([Semantic Streams & ABDD](./abdd-semantic.md)). That stream tells people what is happening. It does not stand in
for the trail.

## 5. Limits today

| Limit | Row |
|---|---|
| No record survives a power cut | 37 |
| Most refusals leave no record | 11 |
| Several privileged operations that succeed leave no record | 45 |
| A program that sends many messages can push important records out of the ring | 66 |
| State cannot be asked for, and cannot be exported | 51 |
| Anyone who can read the console can read the trail. No record is signed | 50 |
