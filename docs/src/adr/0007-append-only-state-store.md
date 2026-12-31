# ADR-0007 — Append-Only State Store


**Status:** Accepted  
**Date:** 2026-05-12  
**Milestone:** M6

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** the layout, the superblock and record formats, the CRC rule, recovery as a pure function of the bytes, the boot's read-before-write, and the amendments below, which carry the present.
> - **Never built:** any record but one: the store holds the single empty `ServiceState` record written at format. Nothing appends audit, configuration, inventory or upgrade records, and the audit projection through `storaged` (RFC 041) is not wired.
> - **Changed since:** `storaged` is the real I/O service and `init` reads and writes through it; the sentences here that call it a stub, and *"see ADR 0010"*, are the M6 text (ADR-0010 is now Local Evidence and Recovery; the inline-init decision is [superseded](superseded/0010-inline-init-workaround.md)). Recovery is real and held by tiers. `storaged` writes only the sectors its `WRITE_POLICY` allows the calling image.
> - **Current:** [Storage](../external-design/storage.md), [Known Limitations](../releasing/v1-limitations.md#row-37) (row 37).

---

## Context

Fjell OS requires a persistent state store for audit events, configuration snapshots,
device inventory, boot-control metadata, and upgrade transaction records.  The design
mandates an append-only model to simplify recovery and maintain auditability.

---

## Decision

### Physical layout (fixed LBA, no partition table)

```
LBA   1..32    boot-control mirror A (BootControlBlock)
LBA  33..64    boot-control mirror B
LBA  65..128   superblock A (StoreSuperblock)
LBA 129..192   superblock B
LBA 193..end   append-only log segments
```

A partition table is deferred to M8+ when a signed layout manifest is introduced.

### StoreSuperblock

`StoreSuperblock` is a fixed-size `#[repr(C)]` struct written to LBA 65 (A) and
LBA 129 (B).  Fields include magic (`FJSTORE\0`), version, generation, `log_start_lba`,
`log_tail_seq`, `active_checkpoint_seq`, and `crc32`.

**RFC 008:** `seal()` computes CRC32 before every write; `is_valid()` verifies magic
and CRC32 on read.  Recovery chooses the mirror with the higher valid generation.

### RecordHeader

Each append-only record starts with a `RecordHeader` (`#[repr(C)]`): magic
(`0x464A4C52`), version, kind (`RecordKind` enum), sequence number, total length, and
`crc32`.

**M7.1 state:** CRC32 is computed on write but not yet verified on recovery scan
(recovery scanner is a stub in M7).

### BootControlBlock (separate from log)

The boot-control block is separated from the append-only log so that the bootloader /
early kernel can read it without parsing a variable-length log.  It carries slot A/B
state (`SlotInfo`), confirmation status, remaining tries, and candidate slot.

**RFC 002:** slot B is initialised as `SlotInfo::empty()` (not `bootable`).  
**RFC 008:** CRC32 `seal()` / `is_valid()` enforced.

### storaged service

The `fjell-storaged` binary is a stub in M6/M7; all block I/O is driven inline from
`fjell-init`.  This is a deliberate simplification (see the superseded [ADR-0010 Inline Init Workaround](superseded/0010-inline-init-workaround.md)).

---

## Consequences

- The store format is stable within v0.1.0; migration between versions requires a new
  superblock generation.
- Recovery scan correctness is not yet verified in the smoke test (deferred to M8).
- The dual-superblock mirror model is defined but the mirror selection (higher valid
  generation) is not yet exercised — both mirrors are written identically on each
  checkpoint.

---

## Security Boundary Impact

Store corruption detection (CRC32 per record) is part of the v0.1.x
positive security surface. The audit projection through storaged is
not yet wired (v0.2: RFC 041). An attacker with write access to the
store can corrupt records; CRC32 rejection limits replay of corrupt state.

## Deferred Work

- auditd persistence through storaged: v0.2, RFC 041.
- Store capability-bound IPC enforcement: v0.2, RFC 031 + 038.
- Partition-table-backed layout: v0.3+.
- Encrypted at-rest storage: no current milestone.

## Related RFCs

- RFC 008 (BCB CRC32), RFC 023 (BCB Mirror Selection Tests)
- RFC 041 (Persistent Evidence Hardening, v0.2)
- RFC 044 (Evidence Export Audit, v0.1.3)

---

## Amended at 0.53 — reading the store back

*Appended and dated; nothing above was changed, because it records what was decided and believed at the time. Four of its statements are not what the tree does, and the amendment says which.*

* **"CRC32 is computed on write" was not true of records.** `RecordHeader::crc32` was written as `0` and nothing computed or checked it (a comment in the format crate said so). From `RECORD_HEADER_VERSION` **2** it is computed — over the header's fields before it, then the payload — and a version-1 record reads as `BadVersion`, never as a record whose checksum happens to be zero.
* **The recovery scanner is no longer a stub.** `fjell_store_format::recovery` reads both mirrors, chooses the valid one with the higher generation, and walks the log. It is a **pure function of the bytes it is handed and has no write path**: a damaged store comes back as a verdict and a report, and the only verdict that permits formatting (`NeverFormatted`) requires both mirror sectors to be entirely zero. The semantics the ADR implied and the writer never had to state are now exact: the superblock's `log_tail_seq` is the **commit point**; records are contiguous from the log start with sequence numbers from 1; a rejected committed record, a torn or uncommitted tail, a rejected mirror and a stale mirror are each named in the report and each left on disk as found.
* **"Both mirrors are written identically on each checkpoint" has never been true of the writer.** `init` writes mirror A only; mirror B stays blank. Recovery reads a blank mirror as a note, not as damage.
* **Nothing calls the recovery path at a boot yet.** `init` still **formats unconditionally on every boot** — it overwrites superblock A, the first log sector and superblock A again without reading any of them. Until the boot path reads first and formats only on a `NeverFormatted` verdict, the property *recovery never destroys what it cannot parse* holds of the recovery code and **not of the boot**. That is the remaining half of `v1-limitations.md` row 17.

---

## Amended at 0.54 (RFC-0.54-001) — the boot reads the store before it writes it

*Appended and dated. The 0.53 amendment above described the boot as it then was; its last two bullets are no longer true.*

* **`init` reads both mirrors and the log before writing anything of the store's** (`fjell_init::store_boot`, over `storaged`'s read protocol), prints the recovery report, and formats **only** on the verdict whose `may_format()` is true. On a `Healthy`, `Recovered` or `Degraded` store it writes **nothing of the store's**; the first record and the checkpoint belong to creating one. On `Unrecoverable` it refuses: nothing is written and the boot halts (the owner's ruling, RFC-0.54-001 D1).
* **Both mirrors are now written** at each checkpoint of a format.
* The read goes through `fjell-storaged`, whose `READ_CHUNK` now returns the sector's bytes.

---

## Amended at 0.54, second round (RFC-0.54-001 Amendment 1) — when a store may be formatted

*Appended and dated. It replaces the permission rule and the verdict name that the 0.53 amendment above states.*

* **The permission is "nothing here to keep"** (verdict `NothingToKeep`, formerly `NeverFormatted`): no mirror is valid, no read failed, and the log's first sector is entirely zero. Blank mirrors over a log that holds anything are refused (E-153); a first format cut short before its log is finished by the next boot.
* **A refusal stops `init`, not the machine** (D11). Its signature is the line `M6: store UNREADABLE: not formatted, boot halted`, with no `M6: reached; the store was read and boot control was handed over to bootctl` and no `TEST:M7` line.
* **Nothing repairs a `Degraded` store.** Both mirrors are written at a format and at no other time.
* **A kept store prints no `M6: block write ok`**, which follows a store's first write. On every boot after the first, `M6: boot-control mirror valid` is what shows that block writes work.

---

## Amended at 0.54, third round (RFC-0.54-001 Amendment 2) — another version or layout is not nothing

*Appended and dated. It narrows the permission the second-round amendment above states.*

* **`NothingToKeep` also requires that no mirror declares a version or layout this reader does not use** (D12). Such a store's log is not known to start where this reader looks, so an empty sector there says nothing about it. A superblock with this project's magic and another version, or with a good checksum and another geometry, is `Unrecoverable`. A blank sector, a sector without the magic, and this reader's own superblock with a failed checksum declare nothing.
* **The magic ends in a zero byte**, so a superblock cut after 7 or 8 bytes reads as version 0 and is refused. The format gives version 0 no meaning. A sector write is atomic at this device.
* **The permitting line claims what was checked:** no store can be recovered from what was read (worded so that it is true of the boot and of a host tool reading an image alike, RFC-0.55-002 B-13). It does not claim the disk is empty.


---

## Amended at 0.55 (RFC-0.55-001) — the boot-control region is read before it is written

*Appended and dated. It replaces the last bullet of the 0.54 amendment above.*

* `init` reads **LBA 1 and LBA 33** before it writes anything in the region, and writes a new block to both only when both were read and neither holds anything to keep. A block of another version, or naming a slot or slot state the reader does not define, is something to keep.
* **A boot that keeps its store and selects a block writes nothing to the disk.** No console line on such a boot shows that block writes work; `M6: boot-control mirror valid` is gone.
* **Nothing repairs a damaged mirror.** Both are written when a block is created and at no other time.
* **`bootctl` decides with the block `init` read or wrote** and constructs none. `init` calls it with the outcome (a `CALL` capability the kernel grants it for that); told there is no usable mirror, or not yet told, `bootctl` refuses every A/B request.
* **No change to the block is carried back to disk.** A try consumed, a confirmation or a rollback is in `bootctl`'s memory and is gone at the next reset.

---

## Amended at 0.56 (RFC-0.55-003) — a change to the boot-control block is written back

*Appended and dated. It replaces three bullets of the 0.55 amendment above: that a boot which keeps its store and selects a block writes nothing to the disk, that both mirrors are written only when a block is created, and that no change to the block is carried back.*

* **`bootctl` writes the whole block back**, at a generation raised by one, mirror A and then mirror B, when a boot spends a try, when a slot is confirmed, and when a rollback is decided. A healthy boot with a usable block therefore writes twice. The console line is `bootctl: boot-control written back: generation N, mirror A then mirror B`.
* **A damaged mirror is overwritten by the next write-back**, as a consequence and not as a repair: selection has already chosen the intact one.
* **The writes go through `storaged`**, which allows `bootctl` LBA 1 and LBA 33 and refuses it every other sector. The state store's sectors are not among them.
* **A node with no usable mirror still writes nothing** in the region.

---

## Amended at 0.57 (RFC-0.57-005) — the order of the write-back is not a constant, and a copy not understood is not written

*Appended and dated. It replaces the order the 0.56 amendment above states (mirror A, then mirror B) and its second bullet's reading of a damaged mirror; the rest of that amendment stands.*

* **The mirror that is not the newest is written first, then the newest.** `bootctl` holds which mirror is the newest complete copy — the one `init` selected, and after that the one it last wrote — beside the block, and a write is never in flight over the only good copy. With A written always first, as at 0.56.0, two interrupted write-backs in a row could destroy both copies (**E-175**). The console line is `bootctl: boot-control written back: generation N, mirror X then mirror Y`, in the order used.
* **A copy this version does not understand, or that could not be read, is written over by nothing** (**E-176**). `init` says, in the handover, whether the other copy may be written; when it may not, `bootctl` writes neither mirror for that boot, decides in memory as every node did at 0.55, and says which mirror and which of two reasons (*not understood*, *not read*). The cost: such a node does not record its tries or its confirmation until that copy is dealt with, **and a rollback it decides is not recorded either, so it does not reset the machine** (**E-177**: a reset on a rollback that is not on the disk starts the same candidate again, for ever, as 0.56.0 would on a disk that refused the writes). The machine resets for a rollback only when at least one mirror holds it.
* **A damaged mirror is still overwritten**, as before: it holds nothing to keep.
