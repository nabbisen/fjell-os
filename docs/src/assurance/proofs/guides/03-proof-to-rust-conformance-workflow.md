# Proof-to-Rust Conformance Workflow

**Read against the tree at:** 0.57

## 1. Purpose

Verus proves a model. Fjell ships Rust. The bridge between them is conformance.

A proof without conformance is not sufficient.

## 2. Workflow

```text
1. Define the invariant in Verus.
2. Define model transition functions.
3. Prove model invariants.
4. Define conformance cases.
5. Add Rust tests using the same cases.
6. Gate both proof and conformance in CI.
```

## 3. Conformance artifacts

Each target should produce or maintain one of:

```text
- JSON test vectors
- hand-written Rust test cases
- generated Rust test module
- corpus files for fuzz/property tests
```

## 4. Example: boot-control, the decision over two copies

Verus proves (`verification/verus/boot-control/boot_decision.rs`, the `decide_bcb` decision and the write-back that follows):

```text
- a usable copy beats an unusable one
- higher generation wins
- same generation: A wins
- a new block is created only when both copies are damaged
- no write over a copy this version does not understand or could not read
- the generation is refused at the top of its range
- a write-back stopped or torn at any point leaves a usable copy
```

Rust conformance tests must include:

```text
- A valid, B invalid -> A
- A invalid, B valid -> B
- both valid, A newer -> A
- both valid, B newer -> B
- both valid, same generation -> deterministic tie-break
- both damaged -> NoneValid (a new block may be created)
- any other pair with no usable block, foreign or unreadable -> Unusable (write nothing)
```

## 5. Drift detection

A Rust implementation change to a proof-modeled module must update at least one of:

```text
- Verus model
- conformance test
- documentation explaining why proof remains valid
```

If none changes, the reviewer must explicitly confirm that the behavior is unchanged.

## 6. CI rule

For proof-gated targets:

```text
cargo xtask verus-check <target>
the target's `conformance_cmd` (verification/verus/verus-targets.toml),
  e.g. cargo test -p fjell-cap --test verus_conformance
```

Both must pass.
