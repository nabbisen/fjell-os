# IPC Register Layout

**Status:** Normative — changed only by an RFC.

**Read against the tree at:** 0.57

Which register carries which part of a message. [System Calls](../api/syscalls.md) lists the calls, and [IPC](../external-design/ipc.md) explains how services
use them.

## The contract

**A word that was not sent is zero.** That holds in both directions: for what a receiver is given, and for what a caller is given by a reply.

| Register | Direction | Holds | Notes |
|---|---|---|---|
| `a7` | in | The number of the call | `IpcCall`, `IpcRecv`, `IpcReply`, `IpcSend` or `IpcTryRecv` |
| `a0` | in | The handle of the endpoint capability | A reply ignores it |
| `a0` | out | The status: 0, or a negative error | |
| `a1` | in (send, call, reply) | The tag: `label \| (words << 16) \| (caps << 24)` | The label is the low 16 bits, the word count bits 16–23, the capability count bits 24–31 |
| `a1` | out (receive, call) | The tag as it was sent | For a call: the tag of the reply |
| `a2`–`a5` | in (send, call, reply) | The words | Only the first `words` are read. **A register beyond the count is not read**: whatever it holds does not travel |
| `a2`–`a5` | out (receive, call) | The words | **All four are written**: the first `words` as sent, and zero in the rest |
| `a6` | out (receive) | Who sent it: `(task as u16) \| ((image as u16) << 16)` | Written by the kernel from its own task table. The sender cannot forge it |

**A tag is refused with `MsgTooLong`** when it names more than four words, or any capability, or sets one of the bits 32–63. Those bits are reserved. They are refused and
not ignored, so that no program can come to depend on one before it has a meaning.

The limits are the registers there are: four words (`IPC_WORDS`), and no capability (`IPC_CAPS`), because nothing transfers one in a message.

**A label names the message and carries no value.** A length, a lease id or a byte is a word. The wrappers take and return a `u16` label and add the
word count themselves, so a value cannot get into a label by accident.

**A receiver that must know who is asking uses `a6`**, and never a name in the message (RFC 055).

## The calls

### Calling

| Wrapper | Sends | Returns |
|---|---|---|
| `sys_ipc_call(ep, label)` | No word | The label of the reply. Its words are not returned |
| `sys_ipc_call_words(ep, label, w0, w1, w2)` | Three words | The label of the reply |
| `sys_ipc_call4(ep, label, [w0, w1, w2, w3])` | Four words | The label and the four words of the reply |

The caller waits until the server replies.

### Receiving

| Wrapper | Returns |
|---|---|
| `sys_ipc_recv(ep)` | The label |
| `sys_ipc_recv_msg(ep)` | The label, the four words, and who sent it |
| `sys_ipc_try_recv(ep)` | The label and the four words, or `WouldBlock` at once if nobody is sending |

The wrappers return the **label** and not the tag.

### Replying

| Wrapper | Sends |
|---|---|
| `sys_ipc_reply(label)` | No word |
| `sys_ipc_reply4(label, [w0, w1, w2, w3])` | Four words |

A reply does not wait. It answers the call that the server received last and has not answered. **The kernel keeps one such call for each server.** A server that receives
another call before it has answered loses the first, and that caller waits for ever (row 55 of [Known Limitations](../releasing/v1-limitations.md#row-55)).

| Error | When |
|---|---|
| `MsgTooLong` | The tag is refused. The call is still the server's to answer |
| `BadState` | There is no call to answer: none was received, it was answered already, or it was cancelled |
| `LeaseRevoked` | The lease under which the call was made was revoked |

A reply to a caller that no longer waits is dropped, and the reply returns `Ok`.

### Sending without a reply

`sys_ipc_send(ep, label)` sends no word, `sys_ipc_send_words(ep, label, w0, w1)` sends two.

**This is a meeting and not a mailbox.** If a receiver waits, it gets the message and the call returns. If none waits, **the sender waits** until one comes. An endpoint
holds waiting tasks, not messages, so a program that sends to an endpoint that only itself receives from waits for ever. `QueueFull` means that too many senders
wait already.

## When a lease is revoked

The kernel remembers the lease with the waiting message and with the reply that is owed. When that lease is revoked:

1. A task that waits on an endpoint under that lease wakes with `LeaseRevoked`.
2. A reply that is owed under it is cancelled, and the caller that waits for it wakes with `LeaseRevoked`.

`sys_ipc_reply` checks the lease once more, so a late reply cannot be delivered.

## How stable it is

This layout is part of the system-call surface (S1 in [Interface Stability](./policy.md)). A test compares it on both sides, in `crates/fjell-ipc` and in the kernel's
negative tests (`cargo xtask qemu-negative ipc`).
