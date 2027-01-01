# Design Rules: Audit

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

The kernel writes every audit record, and no service can add one. The founding design let services write records too. **Every rule below that asks
for a record of something a service decided waits for that**, or for another way to record it (row 11). How it works today is in
[Audit & Observability](../external-design/audit-observability.md).

## The trail

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| AUD-001 | The numbers of the records rise, and never repeat | **Held** | The ring gives each record the next number. The `audit` test tier compares them with what was printed and what was reported lost |
| AUD-002 | A record of the kernel and a record of a service can be told apart | **Not built** | Only the kernel writes records |
| AUD-003 | When records were lost, the export says how many | **Held** | `auditd` prints the count at the place where they are missing; `printed_plus_lost_equals_issued_passes` |
| AUD-004 | A failure of `auditd` never stops the kernel | **Held** | It is an ordinary task (TRAP-003). When nobody reads the ring it fills, and then each new record is dropped and counted |
| AUD-005 (AUD-INV-001, AUD-INV-002) | Every grant, refusal and revocation of a capability is recorded | **Partly held** | Grants and revocations while running are. The capabilities a task is created with are not (row 45). A refused message, install, copy, mint, delete, binding and lease revocation is, with the error (AUD-021). Other refusals are not (row 11) |
| AUD-006 (AUD-INV-003) | The end of start-up authority is recorded | **Held** | `init` gives it up by exiting, and the exit is recorded |
| AUD-011 | Asking for records or for state is an interface of its own, and it can change nothing (founding architecture) | **Partly held** | `audit_drain` hands the records to one reader and takes them out of the ring. There is no other way to ask (row 51) |
| AUD-012 | Each stored record holds the digest of the one before it, so that a change shows (founding architecture) | **Not built** | No record is stored (row 37). The format that waits for it has a checksum, which shows damage and not tampering (row 50) |
| AUD-013 | A kind of record that can come without limit does not push out the others (RFC-0.41-001) | **Partly held** | Changes of the running task are left out for this reason. **A refusal that repeats is counted** (AUD-022). **A message that succeeds is not**: a program that sends many fills the ring, and what comes next is dropped, a revocation too (row 66) |
| AUD-014 | `auditd` cannot sleep through a record (RFC-0.41-001) | **Held** | The `audit` test tier tries 120 moments at which it could |
| AUD-015 | A reader can name every kind of record that the kernel writes (RFC-0.40-002) | **Held** | The kernel records the kinds of `fjell-audit-format` and has no list of its own (E-216). `every_kind_reads_back_as_itself` and `every_kind_has_its_own_label` go through all of them |
| AUD-019 | Only a program with the right to do so takes records out of the trail, or waits for them (RFC 054) | **Partly held** | Both calls ask `require_cap` for it. `neg-test` tries each without it, three ways: an empty slot (`SlotEmpty`), a capability of another kind (`WrongType`), and an `AuditDrain` that holds no right (`PermissionDenied`, a fixture in slot 51); the `audit` tier requires `NEG:AUDIT:DRAIN_REFUSED` and `NEG:AUDIT:WAIT_REFUSED`. **Not tried: a capability whose lease was revoked** (the drain capability of `neg-test` cannot be copied, so none can be bound to one) |
| AUD-020 | A record leaves the ring only when its reader has it. A reader that gives a wrong buffer destroys nothing (RFC 053) | **Partly held** | `audit_drain` looks at the part of the buffer that it may write **before** it reads a record, and a call that is refused takes nothing out of the ring: in the `user-copy` tier the newest record is still in the ring after each of four refused buffers. Then it looks at a record, copies it, and moves on by the number that it copied. **No test breaks a copy off in the middle**, which after the look is a fault of the kernel, and is answered `InternalError` with nothing moved on |
| AUD-021 | A record says what happened: its kind names the act, and its result is 0 only when the act succeeded (RFC-0.38-004) | **Held** | One function ends each message call and one each capability call, and turns the result into both the answer and the record (`conclude_ipc`, `conclude_cap`), so a branch cannot write one without the other. A binding is `lease.bound` (`0x0603`). A task woken by a revocation has a record of its own. The `audit` test tier requires each of these from `auditd`'s own output, with the number of the call and the error: a refused send, receive, try-receive, call and reply, a copy into a taken slot, a copy and a mint that ask for more than is held, a delete of an empty slot (`expect_echoed`); a woken receive and a woken call (`expect_observed`); and that a revocation nobody waited on leaves no `ipc.denied` (`expect_between`) |
| AUD-022 | A program that is refused again and again cannot fill the trail. The first refusal is recorded in full, and a repeat of it is counted (RFC-0.57-012) | **Partly held** | `Repeat` in `fjell-audit-format`, with host tests: a thousand equal refusals leave ten records. The `audit` test tier requires the record that says 512, and no notice of a gap. **A program that takes turns between two refusals is not counted,** and each one is written in full |

## What must be visible, and where

From RFC 041. One table keeps the four places in step: without it, a change to one of them lets the others fall behind. **A decision that adds an important event adds its row here.**

- *Trail*: the kernel's audit trail. *Store*: the trail, kept on the disk. *Snapshot*: the record of the node at one moment. *Stream*: the semantic stream, which the presentations show.
- **Nothing is stored yet (row 37), and no snapshot is made (row 48). So no row is met in full today.**

| Event | Trail | Store | Snapshot | Stream | Where it can be seen today |
|---|---|---|---|---|---|
| A capability is given | yes | yes | — | yes | Trail, when it is installed, copied or narrowed. Not when a task is created (row 45) |
| A capability is refused | yes | yes | a count | yes | Trail, for most calls that use a capability to send, install, copy or bind. Not for devices, DMA, tasks and the rest of row 11 |
| A capability or a lease is revoked | yes | yes | — | yes | Trail |
| A message is refused | yes | yes | — | yes | Trail, as `ipc.denied`: the slot, the number of the call and the error. A repeat of the same refusal is counted (AUD-013). A task woken by a revocation has one of its own |
| A device mapping is refused | yes | yes | — | yes | Nowhere. The caller gets an error |
| DMA memory is taken back, or kept out of use | yes | yes | a count | yes | Nowhere |
| The store is damaged; its recovery is complete | yes | yes | yes | yes | Stream, in *Boot status*, and the console |
| A health check fails | yes | yes | yes | yes | Stream, during the boot, and the console |
| A rollback is chosen | yes | yes | yes | yes | Console |
| An attestation record is made | yes | yes | — | yes | Stream, in *Attestation status* |
| A snapshot is made | yes | yes | — | yes | Not built |
| A system image has another digest than it should | yes | yes | yes | yes | Not built |
| A release, a policy or an old bundle is refused | yes | yes | — | yes | Not built |

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| AUD-016 | Each event of the table above reaches at least the places that the table names | **Not held** | As the last column says |
| AUD-017 | The stream shows when audit records were lost, when many capabilities are refused, when DMA memory stays out of use too long, when the store is damaged, and when a rollback was made | **Partly held** | Damage to the store. The number of lost records is on the console only |
| AUD-018 | A snapshot holds the last audit number and how many records were lost, the last recovery and the last rollback, the last refused capability, and the last DMA memory that stayed out of use too long | **Not built** | The format has the first two |

## What must leave a record

| Rule | What must be recorded | Today | Held by, or what is missing |
|---|---|---|---|
| AUD-M6-001 | A device capability that is given | **Not held** | It is given when the driver is created (row 45) |
| AUD-M6-002 | A change of the boot-control block | **Not held** | A line on the console |
| AUD-M6-003 | A step of an upgrade | **Not built** | There is no upgrade (row 42) |
| AUD-M6-004 | Damage to the state store, which the export also shows | **Partly held** | It is on the console and in the *Boot status* node. No record and no export |
| AUD-M6-005 (AUD-M7-003) | A decision to roll back | **Not held** | A line on the console |
| AUD-M7-001 | A decision that something is verified | **Not built** | Nothing is verified (row 42) |
| AUD-M7-002 | The confirmation of a slot | **Not held** | A line on the console |
| AUD-M7-004 | The making of a snapshot | **Not built** | `snapshotd` does nothing yet (row 48) |
| AUD-M7-005 | The loading of a policy, with the result of its verification | **Not built** | The policy is part of the broker's code |
| AUD-M8-001 | A bundle refused because it is too old or not yet valid | **Not built** | No node receives a bundle |
| AUD-M8-002 | A bundle refused because of an older generation | **Not built** | As above |
| AUD-M8-003 | The making of an attestation record | **Not held** | A line on the console |
| AUD-M8-004 | A person's request to roll back | **Not built** | `recoveryd` refuses every request |
| AUD-M8-005 | Entering recovery | **Not built** | There is no recovery mode |
| AUD-007 | What happens to a device: it is found; its driver is ready, or faults; its memory is mapped; its interrupt is bound; DMA memory is given and taken back (design of M6) | **Partly held** | A fault of any task is recorded. The rest is not (row 45) |
| AUD-008 | What happens to the state store: it is formatted, it is recovered, a checkpoint is made (design of M6) | **Not held** | A line on the console. There are no checkpoints |
| AUD-009 | What happens to a new system: it is started, and its health check passes or fails (design of M7) | **Not held** | A line on the console, and an event for the presentations |
| AUD-010 | Each export: of the state, of an attestation record, of the diagnostics (design of M5 and M8) | **Not built** | There is no export (row 51) |

## The audit trail and the other trails

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| AUD-M8-006 (MEASURE-006) | The audit trail does not stand in for the measurement chain, nor the chain for the trail | **Unchecked** | They are separate, and neither is made from the other |
| AUD-SEM-INV-003 | The semantic stream shows people what is happening. It does not stand in for the audit trail | **Held** | `auditd` reads the kernel's ring and not the stream |
