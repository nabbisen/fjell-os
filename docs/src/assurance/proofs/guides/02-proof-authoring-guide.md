# Verus Proof Authoring Guide

**Read against the tree at:** 0.57

## 1. Goal

The goal is to write proofs that clarify Fjell's critical invariants without turning development into proof maintenance.

## 2. Proof style

Prefer:

```text
- small pure functions
- finite state transitions
- simple inductive properties
- explicit preconditions and postconditions
- proof functions close to the model
```

Avoid:

```text
- large proofs spanning many modules
- proof code mirroring hardware effects
- proof-only abstractions nobody can map to Rust
- clever encodings that only one person understands
```

## 3. Model shape

A useful Verus model should have these parts:

```text
1. data model
2. transition function
3. invariant predicate
4. lemma/proof that transition preserves invariant
5. conformance cases for Rust tests
```

## 4. Example structure

```rust
verus! {
    pub struct ModelState { /* fields */ }

    pub open spec fn invariant(s: ModelState) -> bool {
        /* predicate */
    }

    pub open spec fn transition(s: ModelState, input: Input) -> ModelState {
        /* pure transition */
    }

    proof fn transition_preserves_invariant(s: ModelState, input: Input)
        requires invariant(s)
        ensures invariant(transition(s, input))
    {
        /* proof */
    }
}
```

## 5. Naming convention

Use names that map directly to Rust concepts.

```text
Good:
  mint_never_amplifies (verification/verus/capability/rights_lattice.rs)
  revoked_binding_not_usable (verification/verus/lease/lease_epoch.rs)
  a_wins_a_tie (verification/verus/boot-control/boot_decision.rs)

Bad:
  theorem_1
  safe_state
  abstract_monotone_property
```

## 6. Proof acceptance rules

A proof is accepted only if:

```text
- it compiles under the pinned Verus toolchain
- it has an associated Rust conformance test (the registry refuses a target without one)
- it is listed in verification/verus/verus-targets.toml
- it has a reviewer sign-off
- it is small enough to maintain
```

## 7. Documentation requirement

Every proof target states, in its proof file's header comment or its review record:

```text
- What invariant is proved?
- Which Rust module must conform?
- Which bug class is prevented?
- Which assumptions remain outside the proof?
```
