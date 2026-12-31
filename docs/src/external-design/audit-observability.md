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
| `result` | 0 when it succeeded, otherwise the negative value of the `SysError`. **Some records say 0 for what was refused**, see below |
| `task` | The slot of the task that was running, or `null` |
| `tick` | How many traps the kernel had taken. **It orders the records, and it is not a time** |

The binary form that `audit_drain` hands out is `AuditRecordBin`, 32 bytes, in `fjell-audit-format`.

## 2. What is recorded

| Subject | Recorded | Not recorded |
|---|---|---|
| Capabilities | Copying, minting, deleting, dropping, revoking. Installing, and a refused install | The capabilities that a task is created with (row 45) |
| Leases | Revoking. Binding, under the name `cap.mint`. A refused binding, and a refused revocation | Creating one |
| Messages | Send, receive, call and reply. Of what was refused: a call without the right capability, and a message that an endpoint could not take | A send or a receive without the right capability |
| Tasks | The start of the kernel, exit and fault, and the creation of `init` | The creation of any other task |
| Calls | An unknown call | Most refusals (row 11) |
| Privileged operations | — | Mapping a device, DMA, binding an interrupt, restarting the machine (row 45) |

The format also has kinds for a memory mapping, a page fault, a system call, a change of task, and a task that used up its time. The kernel writes none of these.
A change of task is left out on purpose: there would be so many that they would push out what matters. **Messages are not left out, and they can do exactly that** (row 66).

**Do not count `ipc.denied` as refusals** (row 45). The kernel writes one for a refused message, with `result` 0, as if it had succeeded. It also writes
one each time that a lease is revoked, whether a message was waiting or not. In a normal boot nearly all of them are of the second kind.

**Do not take a `cap.copy`, `cap.mint`, `cap.delete` or `cap.revoke` as proof that it was done.** These records say 0 also when the call failed, for example because the slot was taken. A `cap.mint`
with a slot in `arg0` and the number of a lease in `arg1` is a binding, and no new capability. All of this is one defect (E-206).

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
| Several privileged operations that succeed leave no record. Some records say what did not happen (E-206) | 45 |
| A program that sends many messages can push important records out of the ring | 66 |
| State cannot be asked for, and cannot be exported | 51 |
| Anyone who can read the console can read the trail. No record is signed | 50 |
