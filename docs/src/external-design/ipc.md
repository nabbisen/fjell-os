# External Design — IPC

**Read against the tree at:** 0.57

*Subsystem 3 of 9. Anchored to FR-KRN-004, NFR-PERF-001 and `fjell-ipc` +
`fjell-kernel/src/trap/syscall.rs`.*

## 1. Responsibility

IPC is the only general communication primitive in Fjell (there is no POSIX
surface). It provides safe, capability-checked, typed message passing between
user-space services and is the substrate for the entire service plane.

## 2. External surface

### Model

Synchronous rendezvous. A caller blocks in `sys_ipc_call`; a server blocks in
`sys_ipc_recv` / `sys_ipc_recv_msg`; the kernel delivers the message; the server
replies via `sys_ipc_reply`. One-way `sys_ipc_send` is the same rendezvous
primitive without a reply: it blocks the caller until a receiver takes the
message, not a buffered post (RFC-0.27-002, closes E-022 — this call was
named `sys_ipc_try_send` and documented as non-blocking until then, which
the kernel never implemented). A genuinely non-blocking receive exists
(`sys_ipc_try_recv`, a distinct syscall number); no non-blocking send does.

### Register ABI (normative)

The full contract is in [IPC Register Layout](../abi/ipc-register-layout.md).
Summary:

| Register | Meaning |
|---|---|
| a0 | endpoint cap handle (in) / status (out) |
| a1 | packed tag: `label \| (word_count << 16) \| (caps << 24)` |
| a2..a5 | message words w0..w3 |
| a6 | kernel-attested sender identity (out, on recv) |
| a7 | syscall number |

The library wrappers pack the word count into tag bits 16–23; a message carries up to four words and no capability, and `deliver()`
writes all four word registers (zero beyond what was sent) and the sender identity to a6. The identity is written by
the kernel and cannot be forged by the sender — a service validating a caller's
authority uses a6, not any self-reported payload word.

## 3. Requirements coverage

| Requirement | Design response | As-built evidence |
|---|---|---|
| FR-KRN-004 Capability-checked send/receive | Endpoint cap with `SEND`/`RECV`/`CALL`/`REPLY` right required | `require_cap_on_ct` on send (`SEND`), recv and try_recv (`RECV`) and call (`CALL`). `ipc_reply` is authorised by the pending reply edge, not a capability; the `REPLY` right is checked by nothing |
| FR-KRN-004 Clear message boundaries | Fixed 4-word payload + packed tag; no streaming ambiguity | register ABI |
| FR-KRN-004 Typed messages | Tag `label` carries the message type; services define catalogs | per-service protocol constants |
| FR-KRN-004 Low-copy communication | Register-passed words for small messages; shared regions via caps for bulk | **Partly met.** Register-passed words (4). No bulk or shared-region transport exists: larger payloads go in 32-byte chunked round trips (§7) |
| FR-KRN-004 Verifiable structure | Rendezvous + reply-edge model; lease-cancellation proven bounded | The Verus lease target proves epoch revocation, bounded epoch advance and slot reuse; the cancellation of blocked waiters and reply edges (`lease/mod.rs`) is exercised by tests and not proved |
| NFR-PERF-001 Low-overhead IPC | Register-passing for the common small-message path | `sys_ipc_call_words` |

## 4. Kernel-attested identity (external contract)

On delivery, a6 = `(sender_tid as u16) | ((sender_image_id as u16) << 16)`. This
is the trust anchor for server-side authorization: because the kernel writes it
from the live task table, a caller cannot impersonate another task. This backs
FR-SEC-002 (explicit delegation) at the IPC layer.

## 5. Lease-bound IPC

When a capability is lease-bound (`sys_cap_bind_lease`), the kernel carries the
binding in the pending message (not in the tag) and, when a server receives a call, in the
server-side reply edge. Revoking the lease cancels blocked senders, blocked receivers and pending reply
edges (see [Capability & Lease](./capability-lease.md) §2, `cap_bind_lease`, and §6). This is the mechanism that
makes authority revocation propagate into in-flight communication.

## 6. Historical note

Prior to v0.20.0 the IPC words ABI was defective (word count not packed; badge
collided with payload/identity). This was found when the negative-test harness
became fail-closed, fixed as errata E-010, and the register layout was made
normative. The lesson recorded in the design: formally verifying adjacent pure
logic does not prove the runtime protocol plumbing — the plumbing needs
fail-closed runtime tests.

## 7. As-built scope limits & gaps

- Payload is bounded to 4 words inline; bulk transfer uses a shared region
  granted by capability rather than large in-band messages.

  **Correction (RFC-v0.23-001; revised at 0.49, RFC-0.49-002 D6):** there is no shared-region
  mechanism, and the sentence above is the design intent, not the as-built state. The syscall this
  section used to name, `DmaShare` (111), was declared and never dispatched, and it was **retired
  at 0.49** (the number is not reused, as `Reboot` (120) was not). It was mis-specified: it routed
  *inter-service messaging* through *device DMA memory*, and a `SemanticEnvelope` passed between
  two services has nothing to do with DMA. RFC-v0.23-001 needed to transfer kilobyte-scale
  `SemanticEnvelope` values (`fjell-semantic-format`) between services and used chunked byte
  transfer instead -- the same shape as `storaged`'s `WRITE_BEGIN`/`WRITE_CHUNK`/`WRITE_COMMIT`
  protocol, 32 bytes (4 inline words) per round trip (`fjell-service-api::chunked`). This is a
  demonstration-scale workaround, not a designed transport.

  **What it costs, measured at 0.49.** The widest envelope the wire format can carry is
  `MAX_WIRE_BYTES` = 4624 bytes (`fjell-semantic-format::wire`), so one chunked transfer is at
  most `ceil(4624 / 32)` = 145 chunks: `BEGIN` + 145 `CHUNK` + `COMMIT` = **147 round trips**, and
  the full path -- one emission plus one forward hop -- is **294**. These are upper bounds; a
  smaller envelope costs `ceil(bytes / 32) + 2` per hop. (This paragraph used to say 157 and 314.
  Those were computed from `size_of::<SemanticEnvelope>()` = 4936 bytes, the struct's in-memory
  size, which stopped being what is sent when the sender began encoding the wire format
  (RFC-0.32-002).)

  **The requirement is open, and named.** Bulk transfer between services has no designed
  transport. What would be one is a capability-granted, revocable, **single-holder** transfer
  region, bounded by the reclamation discipline 0.48 and 0.49 built (everything a task holds, the
  system can take back when it dies) -- not a second shared-mapping hole, and not `DmaShare`. It
  is future work: no design, no number and no milestone are promised here.
- No zero-copy page-remap fast path yet (FR-KRN-004 allows "room for" it; not
  built at v1.0). Small-message register passing is the implemented low-copy
  form.
