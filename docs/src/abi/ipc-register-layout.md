# Fjell OS — IPC Register Layout

*Normative reference for all IPC syscall register usage.*
*ABI fix recorded as E-010; see `rfcs/ERRATA.md`.*

**Read against the tree at:** 0.57

---

## Overview

Fjell IPC is a synchronous rendezvous model: a caller blocks in
`sys_ipc_call`, a server recv-blocks in `sys_ipc_recv`/`sys_ipc_recv_msg`,
the kernel delivers the message, and the server replies via `sys_ipc_reply`.

All IPC syscalls use the RISC-V ecall convention.

---

## Register contract (all IPC paths)

**A word that was not sent is zero.** That is the whole of it, and it holds in both directions: what a receiver is given, and what a caller is given by a reply.

| Register | Direction | Field | Notes |
|----------|-----------|-------|-------|
| a0 | in | endpoint cap handle (u32) | For call/send: the endpoint to call/send to. For recv: the endpoint to listen on. A reply ignores it. |
| a0 | out | status (0 = Ok, negative = SysError) | Set by the kernel on return from ecall. |
| a1 | in (send, call, **reply**) | packed tag (usize) | `label \| (words << 16) \| (caps << 24)`: the label is the low 16 bits, the word count bits 16–23, the capability count bits 24–31. **A tag naming more than four words, or any capability, or setting any of bits 32–63 (reserved, and zero), is refused with `MsgTooLong`.** A reserved bit is refused rather than ignored: if one is ever given a meaning, a program that set it by accident must not already exist. The count is the number of words that follow in a2..a5, and the kernel copies exactly that many. |
| a1 | out (recv, call) | packed tag (usize) | The tag as the sender packed it. A call's out value is the reply's. |
| a2..a5 | in (send, call, reply) | message words w0..w3 | Only the first `count` are read. A register beyond the count is **not read**: whatever it holds does not travel. |
| a2..a5 | out (recv, call) | message words w0..w3 | **All four are written**: the first `count` as sent, and **zero** in the rest. |
| a6 | out (recv) | kernel-attested sender identity | `(sender_tid as u16) \| ((sender_image_id as u16) << 16)`. Written by `deliver()`; cannot be forged by the sender. |
| a7 | in | syscall number | `SyscallNumber::IpcCall`, `IpcRecv`, `IpcReply`, `IpcSend`, `IpcTryRecv`. |

The limits are the registers there are: four words, and no capability, because no transfer exists to carry one (`IPC_WORDS` and `IPC_CAPS` in `fjell-ipc`). A message larger than four words is not a larger count; it is a design for later.

**A label is a label.** The 16 bits name the message; a value (a length, a lease id, an epoch, a byte) is a word. The library wrappers take and return a `u16` label and add the word count themselves, so a value cannot be built into a label by accident.

---

## Syscall details

### `sys_ipc_call(ep_handle, label) → Result<reply_label, SysError>`

Synchronous call with no data word. Blocks until the server replies.

```
send:  a0 = ep_handle, a1 = label (word count 0), a7 = IpcCall
recv:  a0 = status, a1 = reply tag, a2..a5 = the reply's words (not returned by this wrapper)
```

For word-carrying calls use `sys_ipc_call_words` (three words in, the reply label out) or `sys_ipc_call4` (four in, the reply label and four words out).

### `sys_ipc_call_words(ep, label, w0, w1, w2) → Result<reply_label, SysError>`

```
send:  a0 = ep, a1 = label | (3 << 16), a2 = w0, a3 = w1, a4 = w2, a7 = IpcCall
recv:  a0 = status, a1 = reply tag
```

The wrapper packs the count (3); the fourth word is not sent.

### `sys_ipc_call4(ep, label, [w0, w1, w2, w3]) → Result<(reply_label, [w0, w1, w2, w3]), SysError>`

```
send:  a0 = ep, a1 = label | (4 << 16), a2..a5 = w0..w3, a7 = IpcCall
recv:  a0 = status, a1 = reply tag, a2..a5 = reply words
```

### `sys_ipc_recv(ep_handle) → Result<label, SysError>` and `sys_ipc_recv_msg(ep_handle) → Result<(label, w0, w1, w2, w3, identity), SysError>`

Block on `ep_handle`. Both return the **label**, not the packed tag; `sys_ipc_recv_msg` also returns the four words and the kernel-attested identity.

```
send:  a0 = ep_handle, a7 = IpcRecv
recv:  a0 = status, a1 = packed tag, a2..a5 = words, a6 = identity
```

### `sys_ipc_reply(label)` and `sys_ipc_reply4(label, [w0, w1, w2, w3])` → `Result<(), SysError>`

Reply to the pending reply edge. Non-blocking. `sys_ipc_reply` carries no word (count 0, and all four registers zero); `sys_ipc_reply4` carries four.

```
send:  a0 = 0 (unused), a1 = label | (count << 16), a2..a5 = reply words, a7 = IpcReply
recv:  a0 = status
       MsgTooLong   → the tag names more than four words or claims a capability. Refused **before** the reply edge is taken: the call is still the server's to answer
       BadState     → there is no pending reply edge: none was received, it was already used, or it was cancelled (e.g. by lease revoke)
       LeaseRevoked → defense-in-depth check: edge's lease was revoked
```

The caller is given the tag, the first `count` words, and zero in the rest. A reply to a caller that is no longer blocked is dropped, and the reply still returns `Ok`.

### `sys_ipc_send(ep_handle, label) → Result<(), SysError>`

One-way **rendezvous** send (no reply expected) — not a buffered post.
`sendq`/`recvq` are waiter queues, not message buffers: if a receiver is
already waiting, the message delivers immediately and this call returns;
**if no receiver is waiting, this call blocks the caller** until one
arrives and takes the message. A full *waiter* queue (blocked senders) is
`QueueFull`; `WouldBlock` is what `sys_ipc_try_recv` returns when nothing is waiting. RFC-
0.27-002 (closes E-022) renamed this from `sys_ipc_try_send`, which
documented a non-blocking contract the kernel never implemented — a caller
announcing into an endpoint only it will ever receive on deadlocks here,
permanently.

```
send:  a0 = ep_handle, a1 = label, a7 = IpcSend
recv:  a0 = status
```

`sys_ipc_send_words(ep, label, w0, w1)` sends the same way with two words (`label | (2 << 16)` in a1, the words in a2 and a3).

### `sys_ipc_try_recv(ep_handle) → Result<(label, [w0, w1, w2, w3]), SysError>`

The non-blocking receive: it takes a message if a sender is waiting, with the delivery above, and otherwise returns `WouldBlock` at once.

---

## Identity field (a6)

On delivery, a6 = `(sender_tid as u16) | ((sender_image_id as u16) << 16)`.

This field is written by the kernel's `deliver()` and reflects the actual
sending task's identity as recorded in the kernel task table. It cannot
be forged by the sender. Receivers that need to validate the sender's
authority (e.g. the cap-broker's policy dispatch) should use a6 rather
than any self-reported identity word in the message payload.

The identity encoding matches the RFC 055 contract.

---

## Lease-bound IPC

When a cap has a lease bound via `sys_cap_bind_lease`, the kernel records the
lease binding in both the pending message and the server-side reply edge.
On lease revocation:

1. Any sender or receiver blocked on an endpoint with a lease-bound cap is cancelled
   and woken with `Err(LeaseRevoked)`.
2. Any reply edge with a matching lease is cleared via
   `cancel_replies_for_lease`, and the blocked caller is woken with
   `Err(LeaseRevoked)`.

`sys_ipc_reply` checks the reply edge's lease binding (defense-in-depth):
if the lease is revoked, it returns `Err(LeaseRevoked)` rather than delivering
the reply. This ensures correct behavior even if the revocation notification
is delayed or raced.

---

## Historical note — E-010

Prior to v0.20.0, this ABI was broken in two independent ways:

```
Defect A (sender): sys_ipc_call_words did not pack the word count
  → tag.words == 0 → build_msg copied 0 words → all payload lost

Defect B (receiver): deliver() wrote badge to a2, words to a3..a6
  → receiver read badge (always 0) as w0
  → word 3 was overwritten by the identity write at a6
```

Both defects were introduced with the IPC protocol and survived undetected
until v0.20.0, when the fail-closed negative-test harness (RB-01) exposed
that the ipc lease-revocation scenarios had been exercising an instant-failure
path rather than the real blocking protocol.

See `rfcs/ERRATA.md` §E-010 for the full errata record.

---

## ABI stability

The IPC register layout is covered by the ABI stability policy in
RFC-v0.10-002 (see [ABI Stability Policy](./policy.md)); that policy, not this page, says what is frozen and when. v1.0 is not in view.

