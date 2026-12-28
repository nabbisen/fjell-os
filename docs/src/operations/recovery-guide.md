# Fjell OS — Operator Recovery Guide

*Governed by RFC-v0.15-004.*

**Read against the tree at:** 0.57

This guide holds what an operator can do today. Every command in it exists and was run, and every line it quotes from a node is in the
code that prints it. It is short because that is how much there is: an earlier version of this page described recovery by a fleet
coordinator and key revocation, with `fleet` and `key revoke` commands of `xtask`, and neither command exists. That text was
removed in RFC-0.57-002 (errata E-178 and E-179); [v1.0 Known Limitations](../releasing/v1-limitations.md) says what is not built. The
numbering of the one remaining section is kept, because other pages cite it.

---

## Quick-start triage

```
A node refuses its store        → §3.8  State store refused or degraded
Anything else                   → §4    What to keep, and what to read
```

---

## §3.8 State store refused or degraded (since 0.54)

At every boot `init` prints what it found, as `store:` lines ending in
`store: verdict: …`.

**A refused node** has a store it will not write over:
```
store: verdict: UNRECOVERABLE
NEG:STORE:UNRECOVERABLE_REFUSED:PASS
M6: store UNREADABLE: not formatted, boot halted
```
The `store:` line above the verdict says why. Where it reads *one declares a
version or layout this reader does not use*, the disk was written for another
version of the store: this build neither reads nor writes it.

**The last line of the log is not the verdict.** Only `init` stops: services
started before it keep running and keep printing, including lines ending
`:PASS`. The signature is the refusal line above, **with no**
`M6: persistent store and upgrade foundation ready` **and no** `TEST:M7` line.

**Recovery:** capture the serial log and take an image of the disk first. `cargo xtask disk explain <image>` reads that image, without booting it and without writing to it, and prints the store's verdict and the boot-control selection in the boot's own words ([Reading a node's image](./reading-a-node-image.md)). Nothing
in Fjell repairs a store. A node returns to service only on a disk it may
format, which loses the old store: a blank disk is one.

**A degraded node** boots normally and says
`M6: existing store kept: DEGRADED`. Nothing repairs it, and it will say so on
every boot. If its remaining superblock mirror fails, the next boot refuses.

---

## §4 Anything else: what to keep, and what to read

Fjell has no repair procedure for any other failure. This is how to keep the evidence and find out what the boot decided.

1. **Keep the serial log before you restart the node.** The node keeps no log of its own: nothing it printed survives a power cycle.
2. **Copy the disk to a file** with the node stopped, and work on the copy.
3. **Run `cargo xtask disk explain <image>`** on the copy. It prints the store's verdict and the boot-control selection.
   [Reading a node's image](./reading-a-node-image.md) says what each line means.
4. **Look for `bootctl: health passed; active slot confirmed`** in the serial log. A boot that reached its health target prints it.
   Without it, read the `bootctl:` lines for what was decided instead.

**What the status display says, and what it does not.** Since RFC-0.57-007 the display (text and braille) holds one state, *Boot status*, and says only what this boot established:
the store's verdict, and the slot and health that `bootctl` itself answered when `init` asked it (or that `bootctl` gave no answer, or that the boot stopped, and why).
It always says *This node does not verify the software it runs.* A *Slot A in use, confirmed* line is `bootctl`'s record, and on a node's first boot that record starts as confirmed (see `bootctl:` lines);
it is not a statement that a health check ran in this boot. Before 0.57 the display instead reported, on every boot and whatever state the node was in, results that nothing checked
(*all manifests verified*, *Slot B confirmed after health target success*, *candidate bundle rejected as stale*, and a *Recovery action* nobody could carry out; erratum E-180);
if you read an older node's log, ignore those lines. For the evidence itself use the `store:`, `boot-control:` and `bootctl:` lines.

`cargo xtask trust-report` is not a diagnostic for a node. It describes the source tree it is run in.

---

## Failure modes catalogue

| Symptom | Section | Severity | Est. MTTR |
|---------|---------|----------|-----------|
| `M6: store UNREADABLE` | §3.8 | High | manual |
| `M6: existing store kept: DEGRADED` | §3.8 | Medium | no repair path |
