# RFC-0.57-006: The proof that blocks a release is of the decision the boot makes

**Status:** Accepted — accepted 2026-12-27
**Milestone:** 0.57
**Ships in:** 0.57
**Order:** after RFC-0.57-005
**Written:** 2026-12-27, after `0.56.0`, at `ed63ac8`
**Author:** architect
**Errata:** closes **E-174**, which Gate 7 refuses a tag over while it is open.

**What the owner ruled, 2026-12-27.** A failing `boot-control` proof blocks a release. The owner asked that the ruling be
checked against the project's philosophy. **The ruling stands. Changing the flag alone does not carry it out**, for the
reasons measured below, so the flag is this RFC's last step and not its first.

## What is true now, measured

1. **The proof is of a function the boot reaches in one case only.** It models `select_bcb_mirror`. A boot calls
   `select_bcb_sectors`, which decides what an unreadable, damaged or foreign copy means, and asks `select_bcb_mirror`
   only when both copies are good.
2. **The rule that protects a node's data is unproven.** *A new block is created only when both copies were read and both
   are damaged* lives in `select_bcb_sectors`, and no proof mentions it.
3. **Nor does the proof cover writing.** Its assumption A2, that a higher generation is newer, became a property of our
   own code when 0.56 began to write the block. E-175 is what went unproven there.
4. **The model's generation has no upper limit and the code's is a `u64`.** The code refuses at the top; the model cannot
   say so. The `lease` proof had to model its limit before it was promoted.
5. **Two paths in the target's entry do not exist.** `verus-targets.toml` names `crates/fjell-upgrade-format/…`; the crate
   is under `crates/formats/`. Nothing reads those paths.
6. **CI's `verus` job has proved nothing since `0.43.0`, and is green (E-174).** It installs `0.2026.05.24`, the lock pins
   `0.2026.11.02`, `verus-check` refuses, and the job hides the refusal twice: a pipe into `tee` drops the exit status,
   and the job is `continue-on-error`.
7. **Gate 10 is sound.** It runs locally against the pinned prover, and `capability` and `lease` were proved at every cut.

## The decisions

**D1 — the decision becomes one small pure function, and the boot calls it.** Each copy is read as one of four things: a
block with its generation, damaged, foreign or unreadable. The function answers with one of four: use A, use B, create,
or write nothing. `select_bcb_sectors` calls it. `select_bcb_mirror`, then called by nothing that ships, is removed with
its result type, and so is the `unreachable!` on the boot path that existed to reconcile the two.

**D2 — the proof is of that function**, over the code's own `u64`:

- creation is permitted only when both copies are damaged, so never over a foreign or unread one;
- a lone good copy is used, and between two the higher generation wins, with A on a tie;
- under RFC-0.57-005's order, a write-back stopped or torn at any point leaves a usable copy no older than the last
  completed one, and this holds from any state such an interruption leaves;
- a write-back is permitted only when the other copy is good or damaged, so never over a foreign or unread one
  (RFC-0.57-005 D4; added 2026-12-27, before the handoff);
- at the top of the range the generation is refused, not wrapped.

**D3 — the test that ties the proof to the code is exhaustive.** The function's inputs are four kinds of copy on each
side and three orderings of two generations. The conformance test covers every combination, plus both ends of the `u64`
range, against a table written from the specification.

**D4 — CI's `verus` job reads the prover from the lock.** Release, toolchain and solver come from `TOOLCHAIN.lock`, which
gains the download's sha256, checked before it is unpacked. No version is typed in `ci.yml`. A refusal, a failed proof or
a missing marker fails the job, and `continue-on-error` is removed: a job that cannot fail is not evidence.

**D5 — a target's paths are checked.** `verus-check` refuses a target whose proof, conformance test or mapped file does
not exist.

**D6 — then the flag.** `boot-control` becomes tier 3 and `release_required = true`, with a review record that covers the
promotion checklist in `proof-gate-policy.md`.

## Considered and rejected

- **Change the flag now.** It costs one line and passes today. It would publish *"the boot's choice is proved"* about a
  function the boot mostly does not use, and that claim would then block releases with full authority.
- **Prove `select_bcb_sectors` as it stands, decoding included.** The checksum and byte layout are not what this prover is
  good for, and property tests cover them.
- **Move CI's version string to the current pin.** That is how it went stale: the lock moved and the copy did not.

## Acceptance criteria

1. One function decides, `select_bcb_sectors` calls it, and no second comparison of generations exists in shipped code.
2. Each of these mutations is **RED**, with the failure named: creation permitted over a foreign copy; over an unreadable
   copy; the lower generation chosen; the tie given to B. Each is made once in the specification, where the prover
   fails, and once in the Rust, where the conformance test fails. A compile error is not a RED.
3. The proof of interrupted writing fails under the fixed A-then-B order.
4. CI's `verus` job shows three `MACHINE-CHECKED-PASS` lines under the lock's versions. With the lock altered on a scratch
   branch the job is **red**.
5. A target naming a missing file is refused by name.
6. `verus-check --release-required` runs three targets, and Gate 10 fails when `boot-control`'s proof is broken.
7. `proof-gate-policy.md`, `verification/verus/README.md`, `TOOLCHAIN.md`, `verus-setup.md` and the cycle document's
   census row describe the new state. `TOOLCHAIN.lock`'s `[result]` figures are re-read from a run or removed: `lease`
   reads 5 there and 11 at the `0.56.0` cut.

**Not measured:** whether the solver inside the pinned Linux download is the 4.16.0 the lock requires. If it is not,
`verus-check` refuses and criterion 4 fails, which is the right place to learn it.
