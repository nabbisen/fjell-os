# Reading a node's image

**Read against the tree at:** 0.57

```
cargo xtask disk explain <image>
```

prints what a node's image holds: the **state store's** recovery verdict, then the **boot-control** selection. These are the boot's own
reports, from the same code, in the boot's order, so a line here means what the same line means on the console.

## What it is

* **Read-only.** The image is opened for reading, and the code that reports is handed it as a source of sectors with no method that
  writes.
* It works on any image, including one the project's tools did not make: damaged, filled with rubbish, or written in a version this
  reader does not implement. It says what it found and exits `0`, whatever it found. **A non-zero exit means there is no report**: the
  path cannot be opened, is not a regular file, is not a whole number of 512-byte sectors, or is too short to hold the layout's fixed
  sectors.

## What it is not

* **Not a repair step.** It changes nothing and cannot.
* **Not part of a recovery procedure, and no authority for one.** The project documents no supported procedure that destroys a store
  ([ADR-0.55-001](../adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md)). A verdict here permits nothing.
* **Not advice.** It makes no judgement the boot does not make.
* **Not a reader of a device.** It takes an image file, and **refuses a block device by design**, not by oversight. This is an
  instrument under ADR-0.55-001: its safe default is to read only what it can show was a plain file, whose size is known, whose reading
  cannot disturb anything and which is the same on the second reading as on the first. A device can be live, can be mounted, and
  holds more than one image's worth; reading one is a different instrument, to be chosen on its own reasons and not to be widened
  casually. A node's disk is read by copying it to a file first. What it refuses is named: a path that is not a regular file, a size that
  is not a whole number of 512-byte sectors, or one under 99328 bytes (194 sectors, through the log's first sector).

## An example

The image of a node after an ordinary boot:

```
store: superblock A: valid, generation 2, selected
store: superblock B: valid, generation 2, same as A (identical); not used
store: log: 1 record(s) recovered (seq 1..1, 24 bytes); nothing follows them
store: verdict: HEALTHY
boot-control: mirror A: decodes
boot-control: mirror B: decodes
boot-control: selection: mirror A: generation 3, active slot A, last confirmed slot A, candidate slot none
boot-control: slot A as read: Confirmed, confirmed yes, tries left 3 of 3, image generation 1
boot-control: slot B as read: Empty, confirmed no, tries left 3 of 3, image generation 0
```

## Reading the boot-control lines

**The tries and the confirmation are what the last boot left on the disk.** Since 0.56 `bootctl` writes the block back twice on a
healthy boot, raising the generation each time: once when the boot spends a try, and once when the slot is confirmed, which restores the
tries. So:

- **Tries left at the maximum, and confirmed:** the last boot reached its health target. It does not say how many boots there have been.
- **Tries left below the maximum:** the last boot spent a try and its confirmation did not reach the disk. It was cut short, it was not
  healthy, or that write failed. The serial log says which.
- **Tries left at 0 does not stop the node from booting.** The count stops there, and a healthy boot restores it. (On a node with a
  candidate slot, the next reboot after the count reaches 0 is the one that rolls back.)
- **The two mirrors at different generations, or one of them damaged:** a write-back was interrupted. The next boot selects the right one
  and overwrites both; there is nothing to repair by hand. **Since 0.57 it writes the other mirror first, so a second interruption, on that
  next boot, cannot damage the good copy** (E-175; **in 0.56.0 it could**). If both are damaged the boot creates a new block and goes on; the
  tries and the confirmation start again.
- **One mirror of another version, or one that could not be read, beside a good one:** the boot selects the good one and **writes nothing**
  to either (E-176). The tries and the confirmation then stay as they were, boot after boot, and the serial log says which of the two it was:
  `bootctl: boot-control NOT written back: mirror X was not understood` (**the node's software is older than its disk**: run the version that
  wrote it, or leave it) or `... mirror X could not be read` (**the disk may be failing**: the `init` lines above say what the device refused).
  Nothing is lost: a copy that was not understood may hold what a newer version decided.
- **A candidate that fails its health check on such a node does not reset the machine** (E-177). The rollback cannot be recorded, and a reset
  would start the same candidate again for ever, so `bootctl` says `health FAILED; the rollback could not be recorded (…), so the machine is not
  reset` and the node keeps running the candidate. It is the same when the disk refuses every write. A rollback that reached **one** mirror is
  enough: the machine resets and the next boot runs the last confirmed slot. **Do not stage a candidate on a node that cannot record what becomes
  of it**; nothing stages one today.

Up to 0.55 nothing was written back, so a node last booted by 0.55 or earlier shows the counts its block was created with.

On a booting node these lines come before the boot does anything about them. Where they say a new block is permitted, the boot goes on to
write one and says so on its next line; this command writes nothing.
