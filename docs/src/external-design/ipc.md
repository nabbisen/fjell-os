# External Design — IPC

**Read against the tree at:** 0.57

Two tasks can reach each other only by a message through the kernel. They share no memory, no files and no signals.

| | |
|---|---|
| Requirements | FR-KRN-004, NFR-PERF-001 ([how far each is met](../requirements/requirements-status.md)) |
| Decided in | [ADR-0002](../adr/0002-capability-based-ipc.md) |
| Design rules | [Authority and messages](../design-rules/authority.md), the families `CALL`, `SCHED-IPC` and `IPC-INV` |
| Registers | [IPC Register Layout](../abi/ipc-register-layout.md), which is the contract |
| Code | `crates/fjell-ipc`, `crates/fjell-kernel/src/cap/syscall.rs`, `crates/fjell-service-api` |

## 1. The model

Tasks meet at an **endpoint**. An endpoint holds *waiting tasks*, never messages: a message moves when both sides are there.

| Call | Does the caller wait? |
|---|---|
| `ipc_call` | Yes, until the server answers |
| `ipc_send` | Yes, until a receiver takes the message. **It is not a buffered post**, and no call sends without waiting |
| `ipc_recv` | Yes, until a sender comes |
| `ipc_try_recv` | No. It answers `WouldBlock` when nobody is waiting |
| `ipc_reply` | No |

Each needs a capability on the endpoint with the right for it: `CALL`, `SEND` or `RECV`. A reply needs none. The kernel knows which call the task has
received and not yet answered, and gives the answer to that caller.

There are 32 endpoints. Up to 32 senders and 32 receivers can wait at each; the next one is refused with `QueueFull`.

## 2. A message

| Part | Size |
|---|---|
| Label: what kind of message this is | 16 bits |
| Words | None to four, of 64 bits each |
| Who sent it | Written by the kernel |

A message carries **no capability and no memory**. The receiver gets exactly the words that were sent, and zero in the others.

**Who sent it is the kernel's word.** The kernel writes the task and the image of the sender from its own table, so a sender cannot pretend to be
another. A service that decides what a caller may do uses this, and never a value in the message.

**A service must answer every call, and must do so before it receives again.** The kernel keeps one unanswered call for each service. The next call replaces it, and the
first caller then waits for ever. A request that the service does not know is answered with `REFUSED`.

## 3. Messages and leases

A message carries the lease of the capability it was sent with. Revoking the lease wakes everyone who waits because of it:
[Capability & Lease](./capability-lease.md), section 5.

## 4. Larger data

A message holds at most 32 bytes. More goes in several calls: one to begin, one for each 32 bytes, one to finish (`fjell_service_api::chunked`, and the
same shape in `storaged`). The largest semantic message, 4,624 bytes, needs 147 calls to reach the stream, and 147 more to reach a
presentation.

**This is a stopgap and not a design** (row 28 of [Known Limitations](../releasing/v1-limitations.md#row-28)). A designed transport would be a region of
memory that one task holds at a time, that is given by a capability, that can be revoked, and that the kernel takes back when its holder ends
(RFC-0.49-002). FR-KRN-004 also leaves room for moving a page from one task to another. Neither exists.

## 5. Limits today

| Limit | Row |
|---|---|
| Larger data moves 32 bytes at a time | 28 |
| A caller waits for ever when the service has exited or faulted, or has taken another call before it answered | 55 |
| A sender always waits until its message is taken. Services need a way to leave one and go on (RFC-0.27-002), and none was designed | [Not built](../requirements/designs-not-built.md#promises-that-no-later-rfc-took-up) |
| The cost of a message has never been measured on a node | — |
| The protocol is tested. The proofs cover capabilities and leases, and not the delivery of messages | — |
