# Verus Adoption Risk Register

**Read against the tree at:** 0.57

## R1: Proof maintenance slows development

Mitigation:

```text
- keep proof targets small
- use tiers (verification/verus/verus-targets.toml)
- the proofs run in their own CI job, `ci-verus`, on every push and pull request to main; it fails unless every registered target is MACHINE-CHECKED-PASS
```

## R2: Proofs drift from Rust implementation

Mitigation:

```text
- require conformance tests
- use drift review checklist
- record modeled Rust modules
```

## R3: CI becomes fragile

Mitigation:

```text
- pin Verus toolchain (verification/verus/TOOLCHAIN.lock)
- the Verus job is its own CI job (`ci-verus`), separate from the build
- a new target may be registered with `release_required = false`, which release rehearsal Gate 10 does not block on
```

## R4: Proof theater

Mitigation:

```text
- every proof must connect to Rust tests or release gates
- reviewers may reject low-value targets
```

## R5: Developers avoid verified modules

Mitigation:

```text
- keep verified modules small
- write clear documentation
- allow demotion if proof cost becomes excessive
```

## R6: Verus toolchain limitations block important fixes

Mitigation:

```text
- retain Rust implementation as source of truth
- allow demotion of a target with architect approval (proof-gate-policy.md, Demotion criteria)
- Verus is not a kernel build dependency
```
