# Fjell Verus Proofs

Selective formal verification for small, stable, security-critical logic.
Fjell stays Rust-first; see `docs/src/assurance/proofs/proof-gate-policy.md`.

## Layout

```
verus-targets.toml                 target registry (read by xtask)
TOOLCHAIN.md                       version pin + install
capability/rights_lattice.rs       CAP-RIGHTS non-amplification
lease/lease_epoch.rs               LEASE-VERUS epoch revocation
boot-control/mirror_selection.rs   BCB-VERUS deterministic selection
```

## Each proof maps to shipped Rust

| Proof | Shipped code | Conformance test |
|-------|--------------|------------------|
| capability | `CapRights::is_subset_of` | `fjell-cap/tests/verus_conformance.rs` |
| lease | kernel lease table + `fjell_abi::lease` | `fjell-cap/tests/lease_conformance.rs` |
| boot-control | `select_bcb_mirror` | `formats/fjell-upgrade-format/tests/mirror_conformance.rs` |

## Status

Machine-checked by Gate 10 of `cargo xtask release-rehearsal` at each cut, under the
prover pinned in `TOOLCHAIN.lock`. `cargo xtask verus-count` prints the number of verified
items, each figure beside its definition. The Rust conformance and property tests also run
in ordinary `cargo test`; they are evidence and not proof.

Current gate levels: `capability` and `lease` are
`release_required = true` (promoted v0.18.0, RFC-v0.18-001); `boot-control`
is `release_required = false` (tier 2 / pilot-required; its promotion is
RFC-0.57-006, on the owner's ruling of 2026-12-27).
