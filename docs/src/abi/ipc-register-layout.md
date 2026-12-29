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

| Register | Direction | Field | Notes |
|----------|-----------|-------|-------|
| a0 | in | endpoint cap handle (u32) | For call/send: the endpoint to call/send to. For recv: the endpoint to listen on. |
| a0 | out | status (0 = Ok, negative = SysError) | Set by the kernel on return from ecall. |
| a1 | in (call/send) | packed tag (usize) | `label \| (words << 16) \| (caps << 24)`: the label is the low 16 bits, the word count bits 16–23, the capability count bits 24–31. The count must be set explicitly (see below). A count above 8 words or above 1 capability is refused with `MsgTooLong`. |
| a1 | out (recv) | packed tag (usize) | `label \| (words << 16) \| (caps << 24)`, as the sender packed it. |
| a2..a5 | in (call/send) | message words w0..w3 | At most four words are read, whatever the count says: the kernel copies `min(count, 4)` from a2. |
| a2..a5 | out (recv) | message words w0..w3 | Written from a2, **only as many as were sent** (at most four). **A register beyond that is not written**: it keeps what the receiver had in it, it is not zero. |
| a6 | out (recv) | kernel-attested sender identity | `(sender_tid as u16) \| ((sender_image_id as u16) << 16)`. Written by `deliver()`; cannot be forged by the sender. |
| a7 | in | syscall number | `SyscallNumber::IpcCall`, `IpcRecv`, `IpcReply`, `IpcSend`, `IpcTryRecv`. |

### What is NOT delivered

The sender badge is no longer written to any register. An earlier
implementation wrote it to a2 and shifted the words to a3..a6, causing
word 3 to collide with the identity write and w0 to always read 0 at the
receiver. The badge had no userspace consumer; it is dropped.

---

## Syscall details

### `sys_ipc_call(ep_handle, tag) → Result<reply_label, SysError>`

Synchronous call. Blocks until the server replies.

```
send:  a0 = ep_handle, a1 = tag (label only, word_count = 0), a7 = IpcCall
recv:  a0 = status, a1 = reply_label
```

For word-carrying calls use `sys_ipc_call_words` (three words in, one label out) or `sys_ipc_call4` (four in, the label and four reply words out).

### `sys_ipc_call_words(ep, tag, w0, w1, w2) → Result<reply_label, SysError>`

Synchronous call with up to 3 payload words.

```
send:  a0 = ep, a1 = tag | (3 << 16), a2 = w0, a3 = w1, a4 = w2, a7 = IpcCall
recv:  a0 = status, a1 = reply_label
```

The word count (3) is packed into tag bits 16–23 by the wrapper. The
kernel's `build_msg` reads this field to know how many words to copy.
Sending the raw label without the packed count results in `tag.words = 0`
and silently drops all payload — this was the v0.20 ABI defect.

### `sys_ipc_call4(ep, tag, [w0, w1, w2, w3]) → Result<(reply_label, [w0, w1, w2, w3]), SysError>`

Synchronous call with four payload words, returning the label and all four reply words.

```
send:  a0 = ep, a1 = (tag & 0xFFFF) | (4 << 16), a2..a5 = w0..w3, a7 = IpcCall
recv:  a0 = status, a1 = reply_label, a2..a5 = reply words
```

The wrapper returns `reply_label & 0xFFFF`.

### `sys_ipc_recv(ep_handle) → Result<packed_tag, SysError>`

Block on `ep_handle`. Returns `a1` as the kernel wrote it: **the packed tag, not the label alone.** Mask it with `0xFFFF` if the sender may have sent words.

```
send:  a0 = ep_handle, a7 = IpcRecv
recv:  a0 = status, a1 = packed tag
```

### `sys_ipc_recv_msg(ep_handle) → Result<(label, w0, w1, w2, w3, identity), SysError>`

Block on `ep_handle`. Returns label (the wrapper masks the tag) + all four words + kernel-attested identity.

```
send:  a0 = ep_handle, a7 = IpcRecv
recv:  a0 = status, a1 = packed tag, a2 = w0, a3 = w1, a4 = w2, a5 = w3, a6 = identity
```

### `sys_ipc_reply(reply_tag) → Result<(), SysError>`

Reply to the pending reply edge. Non-blocking. **The kernel copies the replier's `a2`..`a5` into the caller's frame unconditionally**, as the reply's
four words, whether or not the replier set them. `sys_ipc_reply` sets `a2` and `a3` to zero and leaves `a4` and `a5` to the compiler, so it is a reply for
a caller that reads only the label. **Those two registers still reach the caller, holding whatever the replier had in them (E-183).** A reply that carries words uses `sys_ipc_reply4(reply_tag, [w0, w1, w2, w3])`.

```
send:  a0 = 0 (unused), a1 = reply_tag, a2..a5 = reply words (reply4), a7 = IpcReply
recv:  a0 = status
       BadState     → there is no pending reply edge: none was received, it was already used, or it was cancelled (e.g. by lease revoke)
       LeaseRevoked → defense-in-depth check: edge's lease was revoked
```

The caller gets `a0 = Ok`, `a1 = reply_tag` (the whole word; `sys_ipc_call4` keeps its low 16 bits) and `a2..a5`. A reply to a caller that is no longer blocked
is dropped, and the reply still returns `Ok`.

### `sys_ipc_send(ep_handle, tag) → Result<(), SysError>`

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
send:  a0 = ep_handle, a1 = tag, a7 = IpcSend
recv:  a0 = status
```

`sys_ipc_send_words(ep, tag, w0, w1)` sends the same way with two words (`tag | (2 << 16)` in a1, the words in a2 and a3).

### `sys_ipc_try_recv(ep_handle) → Result<packed_tag, SysError>`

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

