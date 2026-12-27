# RFC-0.57-005: The copy being written is never the one the node would need

**Status:** Proposed
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-27, after `0.56.0`, at `ed63ac8`
**Author:** architect
**Errata:** closes **E-175**, which Gate 7 refuses a tag over while it is open.

**Occasion.** The owner accepted that the boot-control proof should block a release, and asked that it be checked
against the project's philosophy. Asking what the proof would have to say about an interrupted write found that the
shipped write order is wrong.

## What is true now, measured

1. **`bootctl` writes mirror A first, always.** `write_back.rs`'s `WRITE_ORDER` is a constant, whichever mirror the boot
   selected.
2. **Two interrupted writes in a row can destroy both copies.** Run with the shipped `write_back`, the real `storaged`
   and the shipped selection, on a pair at generation 4:

   | First write-back | Next boot's write-back | What the disk then holds |
   |---|---|---|
   | B torn | A torn | **no usable copy**; `init` creates a new block at generation 1 |
   | stopped before B | A torn | B at generation 4: one completed change is lost |

   After the first interruption A is the only good copy, or the only new one, and the next boot writes over it first.
3. **The rule in D1 removes both outcomes.** Every sequence of six write-backs was run, each one completing, stopping or
   tearing at any point: 15,625 sequences. With the shipped order 4,121 end with no usable copy and 2,577 go back to an
   earlier generation. With D1's order both counts are **0**.
4. **The consequence today is small.** No node stages a second slot, so what is lost is a try count and a confirmation,
   and the node boots. Once a second slot exists, what is lost is a rollback or a slot marked failed, and a node could
   boot the image it had rejected.
5. **Why no tier saw it.** Both interruption tiers start from a healthy pair and interrupt once. RFC-0.55-003 D7 argued
   its order for that case only.

## The decisions

**D1 — write the other copy first.** `bootctl` knows which mirror holds the newest complete block: the one `init`
selected, and after that the one it last wrote completely. A write-back writes the **other** mirror first, and turns to
this one only when that write has succeeded. So a write is never in flight over the only good copy. When both copies are
equal, either order is safe, and the same rule still applies.

**D2 — the order is not a constant anywhere.** `WRITE_ORDER` goes. The held state is one value, *which mirror is newest*,
updated on each completed write. A failed first write leaves it unchanged, and a failed second write leaves it naming the
mirror just written.

**D3 — the console line says what was done.** `mirror A then mirror B` becomes the order actually used.

## Considered and rejected

- **Repair at boot:** have `init` rewrite the damaged mirror before anything else. It adds a second writer and a second
  write order, and that write can be interrupted too.
- **Write once per boot instead of twice.** Fewer writes make the window rarer. They do not remove it.

## Acceptance criteria

1. An exhaustive host test through the real `write_back` and the real `storaged`: every sequence of six write-backs, each
   completing, stopping or tearing at every point. It never ends with no usable copy and never goes back a generation.
   Restoring the constant order turns it **RED**, naming the sequence.
2. The same holds for two write-backs within one boot when the first of them failed.
3. `boot-control-only-a` shows mirror B written first, and `boot-control-only-b` shows mirror A written first, each by its
   console line.
4. The eight boot-control tiers pass on QEMU, with their markers re-recorded and the reason stated.
5. `write_back.rs`'s module comment, ADR-0009, `docs/src/operations/reading-a-node-image.md` and the row of
   `v1-limitations.md` that E-175 opened say what the code does.
6. `cargo xtask consistency-check --all` passes, and any prebuilt that moves has its repro baseline re-recorded in the
   same commit.

## What this does not do

It does not measure a write issued while an earlier, timed-out request is still outstanding (`v1-limitations.md` row 19).
It does not stage a second slot.
