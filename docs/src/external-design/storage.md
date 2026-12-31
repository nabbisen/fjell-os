# External Design — Storage

**Read against the tree at:** 0.57

What a node keeps on its disk, who may write it, and what a boot does with what it finds there.

| | |
|---|---|
| Requirements | FR-SVC-003, FR-SVC-004, NFR-SEC-003, FR-SEC-004 ([how far each is met](../requirements/requirements-status.md)) |
| Decided in | [ADR-0007](../adr/0007-append-only-state-store.md), [ADR-0.55-001](../adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md) |
| Design rules | [Storage and upgrade](../design-rules/storage.md) |
| Code | `crates/formats/fjell-store-format`, `crates/formats/fjell-upgrade-format`, `crates/services/fjell-storaged`, `crates/services/fjell-init` |

## 1. Layout of the disk

Sectors are 512 bytes. The layout is fixed, and there is no partition table.

| Sectors | Holds | Used today |
|---|---|---|
| 0 | Reserved | — |
| 1–32 | Boot-control block, copy A | Sector 1 |
| 33–64 | Boot-control block, copy B | Sector 33 |
| 65–128 | Store superblock, copy A | Sector 65 |
| 129–192 | Store superblock, copy B | Sector 129 |
| 193 and up | The log: records, one after another | One record, in sector 193 |

Every structure has a magic number, a version and a CRC32. Fields are written one by one in little-endian order, never as the memory of a struct. The
checksum finds damage. **It does not find tampering**, because anyone who can write the disk can compute it (row 50 of
[Known Limitations](../releasing/v1-limitations.md)).

The boot-control block is described in [Boot & Upgrade](./boot-upgrade.md). It is apart from the log so that it can be read without reading the log.

## 2. The state store

The store is a log that only grows.

- Records are numbered from 1, without a gap.
- A record is written first, and then the superblock that names it as the last one. **So the superblock is the commit**: a record after the last one it
  names was never committed.
- A record that was committed is never changed.

**Today the log holds one record, written when the disk is formatted.** Nothing adds a second one: no audit record, no configuration and no history is
stored (row 37).

Two things are open until something writes to the log regularly. The superblock does not say where the log ends, and nothing removes old records or
writes a checkpoint. The founding layout reserved the space after the log for checkpoints.

## 3. What a boot does with the store

The boot reads first, and decides before it writes. The code that decides has no way to write (`fjell_store_format::recovery`).

| Verdict | Meaning | What the boot does |
|---|---|---|
| `HEALTHY` | Everything that was committed is good | Keeps the store, and writes nothing to it |
| `RECOVERED` | Nothing that was committed is lost. Something after it was ignored | The same |
| `DEGRADED` | Usable, but a copy of the superblock or a committed record is damaged | The same. Nothing repairs it |
| `NOTHING-TO-KEEP` | No superblock, no sign of another version, every sector could be read, and the first sector of the log is empty | Formats the disk |
| `UNRECOVERABLE` | Anything else | **Writes nothing and stops**, and says so |

**No service can be made to format a disk that holds something**, by any input. A node that has stopped for this reason needs a person and another disk.

## 4. The block service

`storaged` is the only service that uses the disk. It moves whole sectors and does not know what is in them.

- A sector is written or read in steps: begin, sixteen parts of 32 bytes, commit.
- **Who may write which sector is one table**, `WRITE_POLICY`, by the image that the kernel says is asking. `init` may write the first sector of each
  region. `bootctl` may write the two boot-control sectors. Every other image is refused, for reading too.
- Each image in the table has its own transfer, so two of them cannot mix their data.
- One request is with the device at a time. `storaged` asks the device again and again until it is done, and gives up after 500,000 rounds.

`driver-virtio-blk` was meant to be the driver. It does nothing, and the driver is a part of `storaged`.

## 5. When a write is on the disk

A write counts as done when the device says so. `storaged` does not ask whether the device has a write cache, and never sends a flush. QEMU's device, as
the tests use it, makes a finished write durable. **On another device that must be checked first** (row 60).

## 6. Limits today

| Limit | Row |
|---|---|
| No audit record and no history is stored | 37 |
| Damage is detected, and tampering is not | 50 |
| A write is durable only if the device makes it so | 60 |
| A disk that is only slow can fail a boot | 19 |
| No system area, no temporary area and no configuration area | 48 |
