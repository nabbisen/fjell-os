# Developer Handoff — RFC-0.57-005, round 2

**Governing RFC:** [RFC-0.57-005](../../accepted/RFC-0.57-005-the-copy-being-written-is-never-the-one-the-node-would-need.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-28. What follows is the order as it was given, and no task any more.

**Your four commits are accepted and pushed.** Start from the current `main`. The citation is moved, E-175 and E-176 are
closed, and the four limitation rows are written. This round is **Amendment 2** of the RFC; read it first. As before, if
you find a design conflict, stop and report it. `rfcs/ERRATA.md`, `v1-limitations.md`, `rfcs/done/` and `releases/` are
not yours.

## §1 Your questions, answered

| Your item | Ruling |
|---|---|
| §3, the citation | Moved, with a dated note in RFC-0.55-003 that the replacement is not evidence for the old order |
| §6.1, the rollback | **You found a defect: E-177.** I ran it over six boots. The node resets for ever, and a disk that refuses writes does the same in `0.56.0`. D6 fixes both |
| §6.2, the reason | D4 asks for it, so the type gets its third case (D7). The two cases were my handoff's mistake, not yours |
| §6.3 and §6.4, no alternation, `Created` names A | Accepted. The rule is about what the disk holds, and alternation adds nothing to it |
| §6.5, the crate README sentence | Softened to *"a write-back never starts with the only good copy"*, because row 19's overlapping writes are unmeasured |
| §6.6, late writes kept out of the counts | Accepted, for the reason you gave |
| §6.8, the rows | Used, with edits. Row 40 is now a stated behaviour, not a fixed defect; row 41 is new |

## §2 Order of work

**Stage 1 — red first.** The test of criterion 9, over several boots, before any behaviour changes. Keep its output.

**Stage 2 — D6.** Three things to get right:

1. **The decision to reset belongs in the library**, where a host test sees it. `main.rs` has no tests, so it must only act
   on what it is told. Do not leave it matching on `MustRollBack` and asking a second question beside it.
2. **One completed write is enough.** `persist` returns *both mirrors hold it*, which is not the question. After a completed
   first write and a refused second, the next boot selects the rollback, so the reset is right.
3. **When there is no reset, the running slot is still the candidate.** Today the block in memory has already been rolled
   back, so `bootctl` would answer that the other slot is active. It must not. A generation once raised stays raised, so
   that a refused write which lands late is still overtaken.

`health FAILED; rolling back` must not be printed when nothing is rolled back. Give that case its own line.

**Stage 3 — D7.** Three named cases in `OtherCopy`, both ways through the handover, and one reason on the line. A byte with
no meaning is still refused.

**Stage 4 — what the review found besides:**

- `main.rs`, above `health()`: the comment says `DECIDED` *"means the block on the disk says so"*. That is false whenever a
  write is refused or withheld, `boot-control-only-a` included. Say what it does mean.
- `tests_interruptions.rs`, `the_explorer_counts_a_ruined_disk_and_a_step_back`: it never runs the explorer's counting. Its
  first two cases are the same disk, and no case steps back. Make it do what its name says.
- `boot-control-interrupted-second.toml`: the comment explains the disk twice, once in brackets inside the other. Say it once.
- `reading-a-node-image.md`, both ADR notes and `negative-tests.md`: bring them to D6 and D7. The ADR notes say a rollback
  would not be recorded; add that the node then does not reset.

## §3 What to run

The nine boot-control tiers and `health-fail`; `cargo xtask host-lib-tests`; `cargo xtask test-all --no-qemu`;
`cargo xtask consistency-check --all`; `cargo fmt --all --check`. Prebuilts will move: rebuild, then re-record the
baseline in the same commit. No full `test-all`.

Mutations, each with the failing test named:

- the reset asked for regardless;
- the reset asked for only when both writes completed;
- the block in memory rolled back when nothing was recorded;
- the two reasons swapped.

**No tier can show a rollback**, because nothing stages a second slot. Say so where you describe the evidence, and do not
build a tier that imitates one.

## §4 Review request

One file, `.git-exclude/review-requests/review-request-0.57-005-round-2.md`, in the shape of the first. Do not push; I
review first.
