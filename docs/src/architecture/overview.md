# Architecture Overview

**Read against the tree at:** 0.57

Fjell is a capability-based microkernel system: a small RISC-V supervisor
kernel plus user-mode services that communicate only over kernel-mediated
IPC, with every grant of authority represented as a typed capability.

## Layers

```text
┌────────────────────────────────────────────────────────┐
│ Services (user mode, no_std Rust, one binary each)     │
│  init · configd · cap-broker · auditd · service-manager│
│  devmgr · driver-virtio-blk · storaged · bootctl …     │
├────────────────────────────────────────────────────────┤
│ IPC + capability layer (endpoints, CSpaces, leases)    │
├────────────────────────────────────────────────────────┤
│ Kernel (S-mode, RISC-V Sv39, single-hart at v1.0)      │
│  mm (boot/frame alloc, page tables) · trap · task ·    │
│  lease table · spawn · console                         │
└────────────────────────────────────────────────────────┘
```

## The capability model

A service holds capabilities in its CSpace; a capability names an object
(typically an IPC endpoint) and carries a rights mask. Two invariants are
formally proved in Verus and machine-checked as a release gate:

- **Non-amplification** (`capability`): minting a child capability can never
  add rights the parent lacks (`child & !parent == 0`).
- **Lease epoch revocation** (`lease`): a binding issued at epoch *e* is dead
  after revoke advances the epoch — and the epoch never wraps
  (retire-before-wrap at `u32::MAX`).

See `verification/verus/` and the
[proof gate policy](../assurance/proofs/proof-gate-policy.md) for the proof layer.

## Boot and updates

Boot control is A/B: two boot-control blocks carry generation counters and
validity, and the selection rule (highest valid generation, deterministic
tiebreak) is the third Verus-proved module. `init` reads both mirrors at boot,
selects between them, and writes a new block only when both were read and neither holds anything to keep; a mirror it could not read, or one in a format it does not implement, is never written over. `bootctl`
decides health with the block `init` hands it, and with none gives no A/B
answer. It writes the block back when a boot spends a try and when a slot is
confirmed: the mirror that is not the newest first, then the newest, so a write is
never in flight over the only good copy; and neither, when the other copy is of a
version it does not implement or could not be read.

**No update path exists.** Bundles are signed and checked by host tools. On the
node, `upgraded` asks `secure-transportd` for the update index, says whether it
got one, and exits: it runs no anti-rollback rule and holds no record (the rule is
held by host tests). Nothing writes a second image, the disk has no region
for one, and nothing starts the kernel from a slot
([limitations](../releasing/v1-limitations.md), row 42).

## Evidence

The kernel appends typed audit records to a ring, and `auditd` prints them on the
console. They are not signed and none survives a power cycle, and most capability
denials leave none (limitations, rows 11 and 37). Each release also ships a Trust Report. The host
tools build it from the source tree and a test run, not from a node's records.

## Verification tiers

1. Host library tests and conformance tests (`cargo test`)
2. Property tests (`fjell-proptest`)
3. Unsafe-site and MMIO-ordering audits (zero-gap gates)
4. Reproducible-build gate (SHA-256, two-build comparison)
5. QEMU smoke (m7, m8 + feature profiles) and negative tests
6. Verus formal proofs (release-required for capability, lease and boot-control)

`cargo xtask test-all` runs tiers 1–5 locally; `cargo xtask
release-rehearsal` runs the full release gate matrix including the proofs.

Fuzzing is CI-only, not a local tier: every push builds each fuzz target and
replays its committed seeds (`fuzz-build`), and each of the six decoder targets
is fuzzed for 300 seconds weekly and on demand (`fuzz-run`, RFC-0.32-001).
