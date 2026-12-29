# RFC-0.57-008: A message carries what was sent and nothing else

**Status:** Accepted — accepted 2026-12-29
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

## Amendment 1 — 2026-12-29

The owner accepted this RFC and asked that it be checked against the project's philosophy. The check found that it kept workarounds. Where this amendment and the text above differ, this amendment holds.

**A1 — the kernel holds the boundary for a reply, not the service's library.** D1 made each reply function send zeros. The kernel would still have copied four registers whatever the replier did, so the rule would
have rested on every service using the right function. A reply's tag now carries a word count, as a send's does. The kernel copies that many words and writes zero in the rest. D1 stays as a second layer.

**A2 — a reply the kernel refuses leaves the caller answerable.** A reply tag that is not valid returns `MsgTooLong`, and is checked **before** the reply edge is taken, so the server can still answer. Without this a wrong
tag would leave the caller waiting for ever.

**A3 — a label is 16 bits, and the type says so.** Services today reply with `usize::MAX`, with a lease id or an epoch mixed into the label, and with a length shifted into it. Under A1 the high bits are a word count, so
`usize::MAX` would be refused. In every IPC wrapper of `fjell-syscall` the label becomes a `u16`, both sent and returned, and the wrapper adds the count. The compiler then finds each of these places.
A refusal gets a named label. A value such as a lease id or an epoch travels in a word.

**A4 — a wrapper returns what its name says.** `sys_ipc_recv` and `sys_ipc_try_recv` return the packed tag where their signature promises a label. `sys_ipc_call` documents the reply's tag and returns the
status, which is always zero on success. All of them return the label.

**A5 — a tag that claims a capability is refused.** The kernel accepts a count of one, transfers nothing, and tells the receiver that one came. The limit becomes zero until a transfer exists.

**A6 — there is one definition of a message's size.** `fjell-ipc` has two, and `IpcBuffer`, which nothing uses, holds the second. It is removed.

**A7 — replies are issued in one place.** The four hand-written reply blocks (`measuredd`, `recoveryd`, `semantic-stream`, `fjell-service-api`) become calls to the wrapper, and the audit's exceptions for replies go. Two of the
four also leave `a5` unset. This matters more under A1: a hand-written reply that forgot the count would silently lose its words, which is what E-010 was.

**A8 — what the survey of other system calls finds is fixed here**, not only reported.

**Criteria added**

7. A reply issued by hand with a count of zero and values in all four registers gives the caller four zeros. This tests the kernel, with the library out of the way.
8. A reply tag with a bad count is refused, and a correct reply after it reaches the same caller.
9. A tag claiming one capability is refused on send, call and reply.
10. No label is built from a value anywhere in the tree. The request lists each place that did and where the value travels now.
11. Every changed item of the public interface is in the ABI snapshot, in the commit that changes it.

**Added at the review, 2026-12-29**

12. A tag with any of bits 32 to 63 set is refused with `MsgTooLong` on a send, a call and a reply. They are reserved: if one is ever given a meaning, no program that sets it by accident may already exist.
13. No service answers with a bare label `0`. A request it does not know is refused, a success has a named label, and a call that failed is not a label at all.

Noted at the review: **E-187**, `init` printed that the capability broker was enforcing without reading its answer. Found and closed here. **E-188**, a failed receive read as a message, likewise.
