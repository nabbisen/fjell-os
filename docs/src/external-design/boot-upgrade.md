# External Design — Boot & Upgrade

**Read against the tree at:** 0.57

**A node boots and cannot be updated.** The record of which system to start is built and works. The parts that would write, verify and start a second
system are not (row 42 of [Known Limitations](../releasing/v1-limitations.md#row-42)).

| | |
|---|---|
| Requirements | FR-BOOT-001 to 003, NFR-REL-003, FR-SEC-004 ([how far each is met](../requirements/requirements-status.md)) |
| Decided in | [ADR-0009](../adr/0009-ab-boot-control-health-confirmation.md), [ADR-0008](../adr/0008-verified-immutable-rootfs.md) |
| Design rules | [Storage and upgrade](../design-rules/storage.md), [Trust and recovery](../design-rules/trust-and-recovery.md), `HEALTH` in [Services](../design-rules/services.md) |
| Code | `crates/formats/fjell-upgrade-format`, `crates/services/fjell-bootctl`, `crates/services/fjell-init`, `crates/fjell-bootctl-model` |

## 1. What a boot does

1. The firmware loads one file. It holds the kernel and all the service images.
2. The kernel sets up memory and traps, and takes the SHA-256 digest of the service images. It puts the digest on a read-only page for `init`.
3. The kernel starts `init`, which starts the other services one after another, in an order written in its source.
4. `init` starts the configuration service, the broker, the audit service, `service-manager`, the semantic stream and the presentations. From here a
   presentation can show how the boot is going.
5. `init` starts `storaged`, reads the disk, and **judges the store and the boot-control block before anything writes** ([Storage](./storage.md)). A disk that
   it does not understand stops the boot, and a presentation says so.
6. `init` hands the boot-control block to `bootctl`, and starts the remaining services.
7. `service-manager` reports to `bootctl` whether the services it watches are healthy. `bootctl` decides what that means for the slot.

Nothing in this order checks a signature. The digest of step 2 is recorded and shown, and is compared with nothing (row 14). The order is fixed, and the set
is not minimal: every boot starts every service (row 48).

## 2. Slots

The design has two **slots**, A and B, each for a whole system. One runs, the other can be written. **Today a slot is a record on the disk, and no system
stands behind it.** There is one kernel file.

| State of a slot | Meaning |
|---|---|
| `Empty` | Nothing was ever written |
| `Bootable` | It can be started |
| `Candidate` | A new system that has not proved itself yet |
| `Confirmed` | It reached a healthy boot |
| `Failed` | Its health check failed, or it used up its tries |

The **boot-control block** holds the state of both slots, the running slot, the last confirmed slot, the candidate, and the tries of each slot (three at
the start). Each boot of a slot spends a try, and a healthy boot gives all of them back.

| What happens | What the block does |
|---|---|
| The health check passes | The running slot is confirmed |
| It fails, or the tries are used up, and another slot was confirmed before | The running slot is marked `Failed`, and the last confirmed slot is chosen again. `bootctl` restarts the machine, **but only when that decision is on the disk** |
| It fails on the last confirmed slot itself | Nothing to go back to. It is reported, and the machine is not restarted |
| Somebody wants to write the running slot | Refused |

The state machine is in `fjell-upgrade-format`. A model of it, `fjell-bootctl-model`, checks it with random histories.

## 3. An interrupted write

The block is stored twice. **At any moment at least one copy is whole.** When the block changes, the copy that is *not* the newest is written first, and then the
other.

At the next boot:

- the valid copy with the higher generation counts, and A counts when they are equal;
- a new block is made only when both copies are damaged;
- a copy that this version does not understand, or that could not be read, is never written over. The node then decides as usual and writes nothing back
  (row 40).

These statements are proved with Verus, for a write that stops or is torn at any point, and a release needs the proof
([Proof Policy](../assurance/proofs/proof-gate-policy.md)). The proof is about the decision and the order of the writes. The checksum and the layout are
tested. [Reading a node's image](../operations/reading-a-node-image.md) explains how to see the block of a node.

## 4. How an upgrade is meant to work

This is the design. **No step of it is built.**

1. The new system is fetched and checked: its signature, its signer, its board, its generation, its age.
2. It is written to the slot that is not running. It is read back and compared.
3. That slot becomes the candidate, and the machine restarts into it.
4. When it is healthy, it is confirmed. When it is not, the last confirmed system is started again.
5. A failure at any point leaves the running system as it was, and leaves a record.

**Not decided:** when a node may run an older release again. The decisions [do not agree](../design-rules/trust-and-recovery.md#not-decided-when-a-node-may-run-an-older-release-again).

What exists towards it: signing and checking a bundle on the host, the rule that refuses an older release (`check_rollback`, run by host tests), and
sections 2 and 3. `upgraded` asks for an update index, says that it got none, and exits.

## 5. Limits today

| Limit | Row |
|---|---|
| A node cannot be updated | 42 |
| Nothing is verified at boot: not the kernel, not the services, not the configuration | 14, 50 |
| Every boot starts every service | 48 |
| On a node that cannot write its block, a candidate that hangs is never given up on | 41 |
| No real hardware has booted this. The VisionFive 2 profile is provisional | 1 |
