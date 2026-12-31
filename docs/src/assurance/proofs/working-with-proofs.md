# Working with Proofs

**Read against the tree at:** 0.57

How to change code that a proof is about, how to add a proof, and how to review one. What a proof blocks, and when, is in the
[Proof Policy](./proof-gate-policy.md).

## Does this concern you?

| You change | Do |
|---|---|
| Something that no proof is about | Nothing. Work as usual |
| A file or an item that `maps_to` in `verification/verus/verus-targets.toml` names | Run the proof and the conformance test of that target (below), and see [When the code changes](#when-the-code-changes) |
| Logic that you think deserves a proof | Read [Is a proof worth it?](#is-a-proof-worth-it) first |

```sh
cargo xtask verus-check <target>              # one target
cargo xtask verus-check --all-pilot           # all of them
cargo xtask verus-check --release-required    # what Gate 10 runs at a release
cargo xtask verus-check --candidate           # when the prover is upgraded. It certifies nothing
cargo test -p fjell-cap --test verus_conformance   # the conformance test: `conformance_cmd` of the target
```

Without `verus` installed, `verus-check` runs the conformance tests only, and says so. That is enough to work on Fjell. It is not enough to release it.

**To install Verus** follow
[`verification/verus/TOOLCHAIN.md`](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.md). It has the pinned version, the recipe and the
way to upgrade. The tool refuses any other version.

## Is a proof worth it?

| Yes, when the logic is | No, when |
|---|---|
| small, and has settled | it still changes every few weeks. Test it until it settles |
| pure: a decision over values | it is mostly an effect on hardware: registers, DMA, trap entry, page tables, interrupts |
| something that the security of the node rests on | it is a tool, a parser of arguments, a formatter or a benchmark |
| connected to the shipped code by a test | nothing could connect the two |

Never add a proof so that the project can say that it has one. A proof that does not match the code is worse than none.

## Adding a proof

1. **Write the invariant in plain English.** *`cap_mint` never creates a capability with a right that its source lacks.*
2. **Put the decision into a small pure function**, if it is not in one. Do not move a large module to Verus, and do not change a public interface for the proof.
3. **Model it** in `verification/verus/<target>/`: the data, the transition, the invariant, and the proof that the transition keeps the invariant.
   `verification/verus/templates/` has a module and a test to start from.
4. **Write the conformance test** in Rust, over the same cases. Every combination is best, then generated cases, then a table by hand. Include the cases that must be refused.
5. **Register it** in `verus-targets.toml` with `release_required = false`. The register refuses a target without a conformance test, and a path or an item that
   does not exist.
6. **Have it reviewed**, and write the [review record](#the-review-record).
7. **Promote it** when the [policy](./proof-gate-policy.md#before-a-target-becomes-release-required) allows.

The header of the proof file says what is proved, which Rust code must conform, which kind of defect it prevents, and what it assumes.

| Prefer | Avoid |
|---|---|
| Small pure functions and finite transitions | A proof over many modules |
| Explicit conditions before and after | A model of what hardware does |
| Names from the Rust code: `mint_never_amplifies`, `a_wins_a_tie` | `theorem_1`, `safe_state` |
| Something that a second person understands | A clever encoding |

An example of the two halves: for the two boot-control copies, Verus proves that a usable copy beats an unusable one, that the higher generation wins, that A
wins a tie, and that nothing is written over a copy that was not understood. The conformance test runs the Rust function over every pair of states and compares the
answer with a table written from the specification.

## When the code changes

A change to code that a proof models updates at least one of these: the model, the conformance test, or a written reason why the proof still holds. **If it
updates none, the reviewer confirms in writing that the behaviour is the same.**

- [ ] Is the changed item named in `verus-targets.toml`?
- [ ] Does the change alter a behaviour that is modelled? If so, is the model updated?
- [ ] Were the conformance tests run again, with new edge cases if there are any?

If the behaviour is outside the model on purpose, write that down. If it is inside and the model is not updated, the change does not go in.

## Reviewing a proof

Read it as a security design.

- [ ] It states the real invariant, and leaves nothing important out.
- [ ] The model still behaves like the Rust code, and a conformance test shows it.
- [ ] Every assumption is written down.
- [ ] It is small enough to keep.
- [ ] It removes or weakens no negative test, and brings nothing into the normal build.

The outcome is one of four: **approved**, **approved with follow-up**, **deferred** (valuable later), or **rejected** (not worth its cost).

## The review record

One file for each review, in `docs/src/assurance/proofs/review-records/`:

```text
Target, date, reviewer, outcome
Invariant    — is it the intended one? Does it leave out something important?
Conformance  — are there tests for what must pass and for what must be refused?
Assumptions  — each one
Follow-up    — what must still be done
```

## Before a release

- [ ] `cargo xtask verus-check --release-required` passes. A release cannot be made without it.
- [ ] The conformance tests pass. Gate 10 runs the prover only, and these run with the host tests.
- [ ] The `ci-verus` run for the release commit is green, and its number is recorded.
- [ ] No target has drifted without a written reason, and a demotion has one.
