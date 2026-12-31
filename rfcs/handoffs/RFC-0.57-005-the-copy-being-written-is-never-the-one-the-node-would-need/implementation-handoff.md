# Developer Handoff — RFC-0.57-005

**Governing RFC:** [RFC-0.57-005](../../accepted/RFC-0.57-005-the-copy-being-written-is-never-the-one-the-node-would-need.md)
**Milestone:** 0.57 — the first line
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-28. What follows is the order as it was given, and no task any more.

This handoff directs execution. It does not redefine the RFC. **Read Amendment 1 first: it overrides parts of the text
above it.** If you find a design conflict, stop and report it; do not settle it in a commit.

| | |
|---|---|
| **Yours** | The code, tests, profiles, prebuilts and repro baseline, and the pages named in §4 |
| **Not yours** | `rfcs/ERRATA.md`, `docs/src/releasing/v1-limitations.md`, and anything in `rfcs/done/` or `releases/`. If a gate can only go green by editing one, report it |
| **Not in this line** | The pure decision function, the proof and the CI `verus` job. They are RFC-0.57-006, which comes next |

## §1 The two defects

1. **E-175.** `write_back.rs` always writes mirror A first. If the last boot's write of B was torn, A is the only good
   copy, and this boot writes over it. Torn again, both are gone.
2. **E-176.** `bootctl` writes over a copy this version does not understand, or that could not be read. It cannot know
   better: `BootHandover::Selected` does not tell it.

**One rule covers both: a write never goes over something the node might need.**

## §2 Order of work

**Stage 1 — make both defects red.** Add the two tests before changing any behaviour, and keep their failing output.

- *Interruptions.* Every sequence of six write-backs, each completing, stopping before a write, or tearing during one,
  through the real `write_back` and the real `storaged`, with the existing `Disk`. After each step there is a usable copy,
  and its generation is not lower than before. In my probe the shipped order failed 6,698 of 15,625 sequences, 4,121 of
  them with no usable copy. **Your figures may differ, because you may cut the steps differently. Explain a difference;
  do not adjust the test to match mine.** The probe took 3.5 s in a debug build.
- *Foreign and unread copies.* `init`, then the handover, then `bootctl`, over one disk, with the odd copy in each mirror
  in turn. Both sectors end byte-identical. It has to cross all three parts: each half passes alone today.

**Stage 2 — the handover (D5).** `Selected` says whether the other copy may be written. Use a type that names the two
cases, not a bare `bool`. Bytes that lack the fact, or carry a value with no meaning, are refused, as the existing
faults are. The message is internal to one image, so no compatibility with the old layout is wanted.

**Stage 3 — the order (D1, D2, D4).** `Owner` holds which mirror is newest beside the block, so the two cannot
disagree. A write-back writes the other one first, then this one. `WRITE_ORDER` is deleted. The state changes only on a
completed write:

| What happened | Newest afterwards |
|---|---|
| first write failed | unchanged |
| first completed, second failed | the one just written |
| both completed | either; both hold the same block |

After a block `init` created, both mirrors are equal, so either may be named newest.

**Stage 4 — the console line and the tiers (D3).** The line states the order actually used. Seven profiles that expect
`mirror A then mirror B` change, each to what the rule gives. **Work each one out from the staged disk before you run
it, then compare.** `boot-control-only-a` instead expects nothing written, with the reason. Add
`boot-control-interrupted-second`: A whole, B torn. In `staged_disk.rs`, the comments that say a write-back goes A then B
are now wrong.

## §3 Three traps

1. **RFC-0.55-003 cites a test by name** that this line makes false:
   `a_write_back_writes_mirror_a_then_mirror_b_at_the_next_generation`. Deleting or renaming it turns `rfc-evidence` red,
   and the RFC is not yours to edit. Write the replacement, and tell me its name and that the old one is ready to go. I
   will move the citation; the two changes land together.
2. **A failed write may still have happened.** After a timeout the new block can reach the disk late. The rule tolerates
   this, because the next write-back goes to the same mirror again. Do not "improve" a failure into a change of newest.
3. **Prebuilts will move**, and the repro baseline is re-recorded in the same commit. Rebuild first, then record.

## §4 Pages that state the old order

`crates/services/fjell-bootctl/src/{lib,main,write_back}.rs` in their comments, `docs/src/adr/0007-append-only-state-store.md`,
`docs/src/adr/0009-ab-boot-control-health-confirmation.md`, `docs/src/operations/reading-a-node-image.md`, and
`docs/src/internals/negative-tests.md` for the new tier. Search for the sentence as well: this list is my reading, not a
proof. ADRs take a dated amendment and keep their text. For `v1-limitations.md` rows 19, 35, 39 and 40, send me
the wording you think is right.

## §5 What to run

The nine boot-control tiers, `store`, `reboot`, `reboot-again`, `health-fail` and `upgrade`; `cargo xtask host-lib-tests`
and `cargo xtask test-all --no-qemu`; `cargo xtask consistency-check --all`; `cargo fmt --all --check`. **No full
`test-all`**: the cut runs one.

Mutations, each with the failing test named. A compile error is not a RED:

- the order fixed at A then B;
- the order fixed at B then A;
- newest updated on a failed first write;
- the handover reporting a foreign copy as writable;
- the same for an unreadable copy.

If a mutation stays green, say so. That is a finding, not an embarrassment.

## §6 Review request

One file, `.git-exclude/review-requests/review-request-0.57-005.md`: each acceptance criterion with its evidence, the
stage 1 failing output, the mutation table, which prebuilts moved, and anything you are unsure of. Do not push; I review
first.
