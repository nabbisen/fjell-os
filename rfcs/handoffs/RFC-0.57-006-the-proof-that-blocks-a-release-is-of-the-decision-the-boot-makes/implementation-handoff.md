# Developer Handoff — RFC-0.57-006

**Governing RFC:** [RFC-0.57-006](../../accepted/RFC-0.57-006-the-proof-that-blocks-a-release-is-of-the-decision-the-boot-makes.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-28. What follows is the order as it was given, and no task any more.

RFC-0.57-005 round 2 is accepted and pushed, and E-177 is closed. **Start from the current `main`.** This handoff directs
execution and does not redefine the RFC. If you find a design conflict, stop and report it.

| | |
|---|---|
| **Yours** | The code, the proof, the tests, `verus-targets.toml`, `TOOLCHAIN.lock`, `ci.yml`'s `verus` job, prebuilts and repro baseline, and the pages in §5 |
| **Not yours** | `rfcs/ERRATA.md`, `v1-limitations.md`, `v1-readiness.md`, `rfcs/done/`, `releases/`. Send me wording where one must change |

## §1 What this line is for

The owner ruled that a failing `boot-control` proof blocks a release. Today that proof is of `select_bcb_mirror`, which the
boot reaches only when both copies are good. The rules that protect a node's data (when a new block may be created, when
nothing may be written, what an interrupted write leaves) are in no proof. **First make the proof be about what the boot
does. The flag comes last.**

## §2 Order of work

**Stage 1 — one pure function (D1).** It takes two copies, each a block's generation, damaged, foreign or unreadable, and
answers use A, use B, create, or write nothing. `select_bcb_sectors` calls it. `select_bcb_mirror`, `BcbMirrorSelection`
and the `unreachable!` go.

- **Do not move the `unreachable!` somewhere else.** `NoneValid` carries two `BcbDamage` values, and `OnlyDecoded` carries a
  block, so a bare answer has to be matched with the decoded copies again, and that match has arms that cannot happen.
  Prefer a function that carries what it was given into its answer. If you find that too heavy for the prover or the
  reader, tell me what you chose. An arm that cannot happen may write nothing; it may never panic or permit creation.
- `NoneValid` keeps its property that its fields can only say *damaged*.
- `BcbGeneration` keeps having no public order. The one comparison stays in that crate.
- **No console line changes.** The boot's behaviour is the same, so if a tier's markers move, something is wrong.
- Tests of the removed function are rewritten against the new one or `select_bcb_sectors`, not dropped. They are in
  `src/lib.rs`, `src/tests_decode.rs`, `tests/mirror_conformance.rs` and `fjell-proptest/tests/verus_lemma_properties.rs`.
  `prop_sector_selection_is_the_mirror_selection` would then compare a thing with itself, so give it an expectation that
  comes from the inputs.

**Stage 2 — the exhaustive conformance test (D3).** Four kinds on each side, three orders where both are blocks, and both
ends of the `u64` range. The expected answers are a table **written from the specification**, not computed by code that
resembles the function. Test the write permission the same way: `BcbSectorFault::other_copy`, for every fault.

**Stage 3 — the proof (D2).** Over `u64`, not `nat`. The write-back model has two mirrors, the newest, and a write that
completes, is stopped or is torn. Prove one step from **any** state an interruption can leave, not from a healthy pair:
that assumption is how E-175 passed. The order in the model is what `write_back` does, *the mirror that is not the newest,
then the newest*. Its tie to the code is the 15,625-sequence test in `fjell-bootctl`; name that test in the proof's header.
A write that lands late is outside the model. Say so among the assumptions.

**Stage 4 — the instrument (D5).** `verus-check` refuses a target whose proof, conformance test or mapped file is missing.
Two of the paths in `verus-targets.toml` are wrong today, so show the refusal on those before you fix them. `lease`'s
`maps_to` names two things joined by `+`; read all of it. While you are in `load_targets`, note that a value it cannot read
becomes a default (`tier` becomes 0). **A misspelt `release_required` must not quietly mean *false***: refuse it.

**Stage 5 — CI (D4).** The job reads the release, asset, toolchain and sha256 from `TOOLCHAIN.lock`.

- The digest is of `verus-0.2026.11.02.8bf68ee-x86-linux.zip`. GitHub reports
  `f3a0119292df8855e4435da8130bee1873b0e6a60c306accf81a08ea687bba3c`. **Download it and compute your own; do not copy mine.**
  If they differ, stop and tell me. Check it before unpacking.
- `curl -sL` succeeds on a 404. Make it fail.
- The pipe into `tee` drops the exit status, and `|| true` after `chmod` and `grep` hides two more failures. Remove
  `continue-on-error`.
- The job itself checks for one `MACHINE-CHECKED-PASS` per target in `verus-targets.toml`. A step that finds none is red.
- `ci-census` has a row for this job; keep it true.
- **You cannot push, so you cannot show criterion 4.** Run the job's steps locally as far as they go and say what you could
  not run. I will do the green run and the red run on a scratch branch at review.

**Stage 6 — the flag (D6), last, in its own commit.** `tier = 3`, `release_required = true`, and a review record in
`docs/src/assurance/proofs/review-records/` that answers each item of the promotion checklist. **One item cannot be met, and
the record must say so:** the policy asks for a pass in CI at two milestones, and this proof is new, while CI proved nothing
from `0.43.0` to `0.56.0`. The promotion rests on the owner's ruling of 2026-12-27, as a stated exception. The policy's
criterion stays as it is for every later target.

## §3 Carried from RFC-0.57-005, in a commit of its own

`bootctl` is rebuilt here anyway, so these did not need a third round:

1. `Decision::RollBackNotRecorded` prints `UPGRADE_HEALTH_FAILURE_NOT_CONFIRMED` too. The marker says that a failed health
   check never confirms the slot. That is as true there as in the other two arms, and a reader should not have to wonder.
2. `Persisted::recorded` and `OtherCopy::may_be_written` are called by nothing. `decide` answers the first question with its
   own match. Use each in the one place that asks, or delete it.

Your other questions: `DECIDED` stays the reply when a rollback was not recorded, because `service-manager` would do nothing
different and the console says it. A confirmation that cannot be recorded stays as it is, and limitation row 40 states it.

## §4 Mutations

Each with the failing test or lemma named. A compile error is not a RED, **and for the prover neither is a syntax error**:
show the `verification results::` line with its error count.

| Mutation | In the Rust | In the specification |
|---|---|---|
| creation permitted over a foreign copy | conformance test | prover |
| over an unreadable copy | conformance test | prover |
| the lower generation chosen | conformance test | prover |
| the tie given to B | conformance test | prover |
| the write order fixed at A then B | the 15,625-sequence test | prover |
| a write-back permitted over a foreign or unread copy | conformance test | prover |

Then break the `boot-control` proof and show `verus-check --release-required` fails. A mutation of the specification alone
must also be caught by something: say what, and if nothing catches it, say that.

## §5 Pages

`proof-gate-policy.md` (its callsite-audit paragraph names `select_bcb_mirror`), `verification/verus/README.md`,
`TOOLCHAIN.md`, `verus-setup.md`, the cycle document's census row, `external-design/boot-upgrade.md` §4 (it says the proof
is *not release-gated*), and the comments in `boot_state.rs` and `callsite_audit.rs`. ADR-0009's 0.55 note names the function:
amend by date, keep the text. Review records and `docs/src/history/` are not touched. `TOOLCHAIN.lock`'s `[result]` figures
are read from a run or removed. For `v1-readiness.md`'s Verus row, send me the wording. My list is a reading, so search too.

## §6 What to run

The nine boot-control tiers, `health-fail` and `upgrade`; `cargo xtask host-lib-tests`; `cargo xtask test-all --no-qemu`;
`cargo xtask verus-check --all-pilot` and `--release-required`; `cargo xtask consistency-check --all`;
`cargo fmt --all --check`. Rebuild, then re-record the baseline in the same commit. No full `test-all`.

## §7 Review request

One file, `.git-exclude/review-requests/review-request-0.57-006.md`: each criterion with its evidence, the mutation table,
what you could not run, and anything you are unsure of. Do not push; I review first.
