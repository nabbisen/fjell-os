# Fjell Verus Proofs

Selective formal verification for small, stable, security-critical logic.
What a proof blocks is in the [Proof Policy](../../docs/src/assurance/proofs/proof-gate-policy.md). How to change, add and
review one is in [Working with Proofs](../../docs/src/assurance/proofs/working-with-proofs.md).

## Layout

```
verus-targets.toml                 the targets: which code each proof is about (read by xtask)
TOOLCHAIN.lock                     the pinned prover and solver (read by xtask and CI)
TOOLCHAIN.md                       how to install and upgrade them
capability/rights_lattice.rs       CAP-RIGHTS: deriving a capability never adds a right
lease/lease_epoch.rs               LEASE-VERUS: a revoked lease stays revoked
boot-control/boot_decision.rs      BCB-VERUS: the decision over two copies, and the write-back
templates/                         a proof module and a conformance test to start from
```

## Each proof maps to shipped Rust

| Proof | Shipped code | Conformance test |
|-------|--------------|------------------|
| capability | `CapRights::is_subset_of` | `fjell-cap/tests/verus_conformance.rs` |
| lease | kernel lease table + `fjell_abi::lease` | `fjell-cap/tests/lease_conformance.rs` |
| boot-control | `decide_bcb` (what two copies mean; `select_bcb_sectors` decodes and calls it), `BcbSectorFault::other_copy`, `raise_generation`, and the order of `bootctl`'s `write_back` | `formats/fjell-upgrade-format/tests/mirror_conformance.rs` (every combination, against a table written from the specification) and `bootctl`'s `tests_interruptions.rs` (15,625 interrupted sequences) |

## What the instrument refuses

`verus-check` reads `verus-targets.toml` strictly (RFC-0.57-006 D5). It **refuses**, naming the target: a proof, a conformance test
or any file `maps_to` names (`+` joins several; all of them are read) that does not exist, an item `maps_to` names that no longer appears in
its file, a value it cannot read (`release_required` is `true` or `false`; a misspelling is not `false`), and an unknown, repeated or
missing key. Every key of a `[[target]]` is required, because a default is how a gate quietly turns off.

## CI

CI's `verus` job installs the prover **the lock pins**: `release`, `asset`, `sha256` and the toolchain are read from `TOOLCHAIN.lock`, the
archive's digest is checked before it is unpacked, and the job is red unless every target in `verus-targets.toml` has exactly one
`MACHINE-CHECKED-PASS`. It has no `continue-on-error`. It is the per-push record; Gate 10 is the gate at a cut.

## Status

Machine-checked by Gate 10 of `cargo xtask release-rehearsal` at each cut, under the
prover pinned in `TOOLCHAIN.lock`. `cargo xtask verus-count` prints the number of verified
items, each figure beside its definition. The Rust conformance and property tests also run
in ordinary `cargo test`; they are evidence and not proof.

Current gate levels: all three targets are `release_required = true` (tier 3):
`capability` and `lease` since v0.18.0 (RFC-v0.18-001), `boot-control` since 0.57
(RFC-0.57-006 D6, on the owner's ruling of 2026-12-27; record:
`docs/src/assurance/proofs/review-records/v0.57-boot-control-promotion.md`).
