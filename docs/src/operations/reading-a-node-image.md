# Reading a Node's Image

**Read against the tree at:** 0.57

```bash
cargo xtask disk explain <image>
```

This says what is on the disk of a node, without starting the node. It uses the code that runs at a start, so a line means here what it means on the serial console.

**It takes a file.** Stop the node, copy its disk to a file, and give it that.

```text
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

That is a node after an ordinary start.

## Reading the store lines

The verdict says how much can be used, and what a start would do. [Storage](../external-design/storage.md#3-what-a-boot-does-with-the-store) lists the five verdicts, and the [Recovery Guide](./recovery-guide.md#38-the-store-is-refused-or-damaged) says what to do about the two bad ones.

On a node that starts, these lines come before anything is done. Where one says that formatting is permitted, or that a new block may be written, the start then does it. **This command never does.**

## Reading the boot-control lines

This block says which of the two slots is started, and how the last starts went. A healthy start writes it twice: when it takes one of the tries, and when it confirms the slot and gives the tries back.

| What you see | What it means |
|---|---|
| All tries left, and confirmed | The last start became healthy |
| Fewer tries left | The last start was cut short, or was not healthy, or its result could not be written. The serial log says which |
| No tries left | **It does not stop the node.** The next healthy start gives the tries back. If a new version is on trial, the restart after this one goes back to the old one |
| The two copies have different generations, or one is damaged | A write was interrupted. The next start chooses the good one and writes both. Nothing has to be repaired |
| Both copies are damaged | The next start makes a new block. The tries and the confirmation start again |

### A copy that is not understood, or cannot be read

Then a start uses the good copy and **writes neither**, because the other may hold what a newer version decided. The tries stay as they are, and the serial log says why:

| The line | What it means | What to do |
|---|---|---|
| `bootctl: boot-control NOT written back: mirror B was not understood` | The software is older than the disk | Use the version that wrote the disk |
| … `mirror B could not be read` | The disk may be failing | Copy the disk |

**Never put a new version on trial on such a node.** If it fails, the node cannot note that it has to go back. It then says so, and keeps running the new version, because a restart would only start the same version again. Today nothing puts a version on trial.

## What this command is not

- **It repairs nothing, and it gives no permission to.** No supported procedure destroys a store ([ADR-0.55-001](../adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md)).
- **It gives no advice.** It says what a start would decide.
- **It refuses a block device,** which is a disk that is attached to the machine, and it does so on purpose. A file has a known size, holds the same on a second reading, and nothing else uses it. A disk may be in use at that moment.

It ends with 0 whatever it finds, also for a damaged image or one full of rubbish. Any other number means that there is no report: the file cannot be opened, is not an ordinary file, has a size that is not a whole number of 512-byte sectors, or is shorter than 99,328 bytes.
