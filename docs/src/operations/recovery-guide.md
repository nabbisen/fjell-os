# Fjell OS — Operator Recovery Guide

*Governed by RFC-v0.15-004.*

**Read against the tree at:** 0.57

This guide holds what an operator can do today. Every command in it exists and was run, and every line it quotes from a node is in the
code that prints it. It is short because that is how much there is: an earlier version of this page described recovery by a fleet
coordinator and key revocation, with `cargo xtask fleet …` and `cargo xtask key revoke` commands, and neither command exists. That text was
removed in RFC-0.57-002 (errata E-178 and E-179); [v1.0 Known Limitations](../releasing/v1-limitations.md) says what is not built. The
numbering of the one remaining section is kept, because other pages cite it.

---

## Quick-start triage

```
A node refuses its store        → §3.8  State store refused or degraded
Anything else                   → §4    General diagnostic flow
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

---

## §4 General diagnostic flow

1. **Collect:** `cargo xtask trust-report --dry-run` prints the report without writing it.
2. **Read §6** (CI evidence): it names the `test-all` run it cites, or says that none was found.
3. **Read §5** (unsafe inventory): `missing comment` should read `0`.
4. **Read §1** (capability inventory): are the capabilities as expected?

---

## Failure modes catalogue

| Symptom | Section | Severity | Est. MTTR |
|---------|---------|----------|-----------|
| `M6: store UNREADABLE` | §3.8 | High | manual |
| `M6: existing store kept: DEGRADED` | §3.8 | Medium | no repair path |
