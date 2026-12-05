# Reading a node's image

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
* **Not a reader of a device.** It takes an image file.

## An example

The image of a node after an ordinary boot:

```
store: superblock A: valid, generation 2, selected
store: superblock B: valid, generation 2, same as A (identical); not used
store: log: 1 record(s) recovered (seq 1..1, 24 bytes); nothing follows them
store: verdict: HEALTHY
boot-control: mirror A: decodes
boot-control: mirror B: decodes
boot-control: selection: mirror A: generation 1, active slot A, last confirmed slot A, candidate slot none
boot-control: slot A as read: Bootable, confirmed yes, tries left 3 of 3, image generation 1
boot-control: slot B as read: Empty, confirmed no, tries left 3 of 3, image generation 0
```

## Reading the boot-control lines

**The tries and the confirmation are what is on the disk, and nothing writes them back yet.** `bootctl` spends a try and confirms a
slot in memory only, so a node that has booted many times shows the same counts as one that has booted once. Do not read them as a
history of boots.

On a booting node these lines come before the boot does anything about them. Where they say a new block is permitted, the boot goes on to
write one and says so on its next line; this command writes nothing.
