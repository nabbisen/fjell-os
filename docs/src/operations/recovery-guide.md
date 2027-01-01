# Recovery Guide

**Read against the tree at:** 0.57

A node does not start, or does not do what it should.

## Do this first

1. **Do not restart the node.** A start that is not refused writes to its disk.
2. **Save the output of the serial console.** The node keeps none of it, and it is gone after a restart.
3. **Stop the node, and copy its disk to a file.** In QEMU, Ctrl-A and then X stops it, and the disk is a file already: `cp fjell-disk.img copy.img`, then `cmp fjell-disk.img copy.img`, which says nothing when both are the same. Work only with the copy. It shows the disk as the last start left it.
4. **Read the copy,** in a folder with the source of Fjell OS: `cargo xtask disk explain copy.img`. It changes nothing. [Reading a Node's Image](./reading-a-node-image.md) explains each line.
5. **Look in the saved output** for these lines. More than one can be there. Begin with the first one in the table that is:

| The line | What happened | What to do |
|---|---|---|
| `M6: store UNREADABLE: not formatted, boot halted` | The node refused its own store, and stopped to protect it | [§3.8](#38-the-store-is-refused-or-damaged) |
| `M6: existing store kept: DEGRADED` | The node runs, and a part of its store is damaged | [§3.8](#38-the-store-is-refused-or-damaged) |
| `bootctl: boot-control NOT written back:` | The node runs, and cannot note how its starts go | [What the line says](./reading-a-node-image.md#reading-the-boot-control-lines) |
| `bootctl: health FAILED` | A service that must run failed. The node goes on without it | [§4](#4-anything-else) |
| `fault(`, after a name in brackets | The service of that name failed. It stays down until the next start. **If the name is `svc-fault` or `neg-test`, it is a test** that every start makes, and no failure | [§4](#4-anything-else) |
| `[KERNEL PANIC]` | The kernel failed, and everything stopped. Nothing starts the node again by itself | [§4](#4-anything-else) |
| `bootctl: health passed; active slot confirmed` | The services that must run did start. With `DEGRADED` above it, the store is still damaged | [§4](#4-anything-else) |

A line that ends in `[cont]` goes on in the next one from the same program. `[cut]` means that the rest was never written. Lines of other programs can stand between two lines that belong together.

**What nobody can do yet:** repair a store, go back to an older version, reach a node from far away, or replace a key ([Known Limitations](../releasing/v1-limitations.md)).

## 3.8 The store is refused or damaged

At each start, `init` reads the store, and says what it found in lines that begin with `store:`. The last of them is the verdict.

### Refused

```text
store: verdict: UNRECOVERABLE
M6: store UNREADABLE: not formatted, boot halted
```

- **Nothing was written to the store.** There is something on the disk that could be lost, so the node stops and leaves it to you. Another start of the same node is refused in the same way.
- The `store:` lines before the verdict give the reason. **If both superblocks say `REJECTED, checksum mismatch`, the head of the store is damaged.** If a line says *one declares a version or layout this reader does not use*, another version of Fjell OS wrote the disk, and this one neither reads nor writes it. Use the version that wrote it.
- **Other lines can follow, some with `:PASS`.** They do not mean that the node is well. Only `init` stops, and the services that it had started go on. `bootctl` was never started, so none of its lines are there.

Nothing in Fjell repairs a store. A node returns to service only on a disk it may format, which loses the old store: a blank disk is one. For QEMU, `truncate -s 16M new.img` makes it, and `disk explain new.img` then says *formatting is permitted*. **Keep the old disk, or its copy.** What is on it is the only record of what happened.

### Damaged, and running

```text
M6: existing store kept: DEGRADED
```

The node works with what it can read. The `store:` lines say what is damaged:

| The line | What is damaged | What it means |
|---|---|---|
| `store: superblock A: REJECTED`, or `B`, or `BYTES DIFFER` | One of the two copies of the head of the store | Nothing is lost. **If the other copy fails too, the next start is refused** |
| `store: log:` … `(committed) REJECTED at byte` … | A record | **That record, and all that come after it, are not used.** They are still on the disk. Nothing counts them |

Nothing repairs either of them, so every start says the same. **Have a copy of the disk before the node starts again:** one more damage to the head of the store, and the next start is refused.

## 4 Anything else

There is no procedure for other failures. What helps is to find out what the start decided:

| Look at | It tells you |
|---|---|
| The `store:` lines | What was on the disk |
| The `boot-control:` and `M6: boot-control:` lines | Which slot was chosen, and why |
| The `bootctl:` lines | Whether the start was healthy, and what was noted |
| The `service-manager:` lines | Which service was started again, and when it was given up |
| The lines in `{…}` | The [audit trail](../external-design/audit-observability.md): what the kernel did, in order |

**The status display helps only for the start itself.** It says how the start went, and nothing that happens after its line *Boot report complete*. Do not trust the display of a node older than 0.57: it reported checks that were never made.

`cargo xtask trust-report` says nothing about a node. It describes the source code.

If it looks like an error in Fjell OS, open an issue with the saved output. If it looks like a break-in, or like a hole that one could use, [report it in private](../security/advisory-process.md).
