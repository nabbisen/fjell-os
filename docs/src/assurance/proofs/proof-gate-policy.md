# Proof Policy

**Status:** Normative — decided in RFC-v0.17-005, and changed only by an RFC.

**Read against the tree at:** 0.57

What Fjell proves with [Verus](https://github.com/verus-lang/verus), what a missing proof blocks, and how a proof becomes required. How to do the work is in
[Working with Proofs](./working-with-proofs.md).

## The principles

- **Fjell stays Rust-first.** Verus is used only for small, stable logic that security depends on, where a proof is worth more than it costs to keep.
- **The kernel never needs Verus to build.** Most contributors never need to know it.
- **Every proof is tied to the code that ships**, by a conformance test. A proof of a model that nothing compares with the code is worth nothing.
- **A test is evidence and never a proof.** Where the prover did not run, no report says that something was proved.
- **A proof replaces no other check**: not a negative test, not fuzzing, not the `unsafe` audit, not a review.

## What is proved today

| Target | What is proved | Release-required since |
|---|---|---|
| `capability` | A capability that is made from another never has a right that the other lacks | 0.18.0 |
| `lease` | A revoked binding never works again, not even after the slot of its lease is used for a new one | 0.18.0 |
| `boot-control` | The decision over the two boot-control copies, and the order in which they are written back: an interruption at any point leaves a usable copy | 0.57 |

`verification/verus/verus-targets.toml` is the register, and `cargo xtask verus-check` prints what was proved. `TOOLCHAIN.lock` beside it pins the prover,
the solver and the command.

## What a missing proof blocks

| Level | In CI | At a release (Gate 10) |
|---|---|---|
| **Release-required** (`release_required = true`) | Red | **Blocks the release.** `CONFORMANCE-ONLY`, which is what the tool says without a prover, does not count |
| **Experimental** (`release_required = false`) | Red | Does not block. No target is at this level today |

RFC-v0.17-005 also has a level between them: *pilot-required*, a proof that is needed when a change touches its module. **No tool knows this level.** CI proves every
target on every push, which is stricter.

## Before a target becomes release-required

All of these must hold:

- its proof passed in CI at two milestones or more, and the code around it changed between them in the ordinary course of work. **A proof that has only passed on code that nobody touched has not shown that it lasts.**
  Only the architect can make an exception, in writing (decision D3 of the [review at 0.18](./review-records/v0.18-architect-review-decisions.md))
- a Rust conformance test exists and passes
- a review record exists
- the cost of keeping it is acceptable
- every assumption is written down in the proof file

**A target whose proof fails stays experimental, whatever its tests say** (rule R-V1). If it is release-required already, it blocks the release.

The change that promotes it leaves this behind:

1. the pinned Verus release, solver version and command, in `TOOLCHAIN.lock`
2. the record of the CI run
3. an updated review record, in `docs/src/assurance/proofs/review-records/`
4. conformance and property tests that pass at that commit
5. the assumptions, listed in the header of the proof file
6. for `lease`: the end of the epoch's range modelled as a lease that is retired before it wraps

## Demoting a target

A target may be demoted, and keeps its conformance tests, when the toolchain breaks again and again, when the proof holds back an important fix without adding
safety, when it no longer matches the code, or when the logic is being redesigned. **Demoting a release-required target needs the architect's approval.**

## What Verus is not used for

A proof covers pure logic only. These are out of scope for version 1, and adding one needs an RFC of its own:

- device drivers, and the order of register accesses (the MMIO audit covers that)
- the management of DMA memory, page tables and trap entry
- the scheduler
- a service's ordinary logic. One function is an exception: `write_back` in `bootctl`, which decides the order in which the two copies are written

**That is where Verus started, and not all that is required.** The [requirement](../../requirements/requirements-definition.md#22-verifiable-core) names six first targets. Capabilities are proved in part, and so is the trust
boundary during boot. **Memory permissions, the safety of messages and the basic rules of the scheduler have tests and no proof. Process isolation has neither** ([T26](../../security/threat-model-v1.md#t26--a-program-reaches-memory-that-is-not-its-own)). The owner has not withdrawn them, and no step of the plan
reaches them.

## What stands beside the proofs

`cargo xtask callsite-audit` (Gate 11) reads the source text for three things: an epoch that could wrap, the subset test in the path that mints a capability, and a
system call written by hand. It is a guard and not a verification.

**The prover itself is checked in CI, by the digest of its archive.** On your own machine Gate 10 compares only the version that it reports, and that of the solver. So a proof that passed on one machine alone does not count as evidence for a release: the `ci-verus` run for the release
commit does ([before a release](./working-with-proofs.md#before-a-release)).

## When each target was promoted

| Release | What happened |
|---|---|
| 0.17.0 | All three targets registered. The prover was not yet pinned, so nothing was proved |
| 0.17.1 | The first proof recorded in CI, for all three |
| 0.18.0 | The second. `capability` and `lease` became release-required (RFC-v0.18-001) |
| 0.43.0 to 0.56.0 | **CI proved nothing and showed green**: it installed a retired prover, which the tool refused (**E-174**). The releases were gated by local runs |
| 0.57 | CI reads the pinned prover, and is red unless every target is proved. `boot-control` became release-required, by a recorded exception to the rule of two milestones ([record](./review-records/v0.57-boot-control-promotion.md)) |
