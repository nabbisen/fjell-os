# RFC-0.57-008: A message carries what was sent and nothing else

**Status:** Proposed — written 2026-12-29
**Milestone:** 0.57
**Ships in:** 0.57
**Order:** before the `0.57.0` candidate; independent of RFC-0.57-001 and -002
**Author:** architect
**Errata:** closes **E-183**, which Gate 7 refuses a tag over while it is open.

## Why

When a service replies, the kernel copies four registers to the caller. The usual reply function sets two of them. The other two hold whatever the service
last used them for, and the caller gets that. In the image we ship it can be seen: the capability broker's refusal carries an address from its own
memory. Today the value is harmless. Nobody chose it, no check looks at it, and the next compiler may choose another.

A kernel whose purpose is to separate services should not pass one service's leftovers to another. E-183 has the details and three smaller gaps of the same kind.

## The decisions

**D1 — a reply sets every register the kernel reads.** `sys_ipc_reply` sends four zero words. A service that writes its own reply in assembly declares all four.

**D2 — a call declares every register the kernel writes.** `sys_ipc_call` stops using the general wrapper and declares `a1` to `a5` as overwritten.

**D3 — the kernel writes every word of a delivered message.** A word that was not sent arrives as zero. This is the kernel's to do: a receiver cannot know what a sender left out.

**D4 — a tag that names more words than a message can carry is refused.** The limit becomes four, the number of registers there are. Five to eight are `MsgTooLong`, as nine is today. Nothing in the tree sends
them. Larger messages are step 2 of the forward plan and will not come this way.

**D5 — the callsite audit holds D1 and D2.** It fails for a reply that does not set `a2` to `a5`, and for an `IpcCall` or `IpcReply` made through the general wrapper. The source comment that calls this
case exempt goes.

**D6 — the ABI page returns to a simple promise:** a word that was not sent is zero.

## What this does not do

It does not hide what a service chooses to send. It does not look at registers after system calls other than IPC, beyond this: the dev team reports for each of the others whether the kernel writes a register its
wrapper does not declare.

## Acceptance criteria

1. No image we ship contains a reply that leaves `a2` to `a5` unset. This is shown on the built images, not only on the source.
2. A test service puts known values in its registers and replies; the caller receives zeros. A tier holds it. The old wrapper makes it RED.
3. A message sent with fewer than four words arrives with the rest zero, over send and call, whether the receiver was already waiting or came later. Removing D3 makes a named test RED.
4. A tag naming five words is refused, and four is accepted.
5. The audit is RED for each shape D5 names, with a control that passes.
6. The rebuilt images and the reproducibility baseline are in the same commit. One full `test-all` passes at the tip.
