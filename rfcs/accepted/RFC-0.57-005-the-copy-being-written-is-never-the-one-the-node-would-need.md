# RFC-0.57-005: The copy being written is never the one the node would need

**Status:** Accepted — accepted 2026-12-27
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-27, after `0.56.0`, at `ed63ac8`
**Author:** architect
**Errata:** closes **E-175** and **E-176** (Amendment 1) and **E-177** (Amendment 2). Gate 7 refuses a tag over an open one.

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

## Amendment 1 — 2026-12-27, before the handoff

Writing the handoff showed that D1 alone would make a second defect worse. **Where this section and the text above
disagree, this section holds.**

**What is true now.** RFC-0.55-001 ruled that a copy this version does not understand (*foreign*), or could not read, is
never written over: it may hold a newer version's decision. `init` still keeps that rule, with tests. But when the
**other** copy is good, `init` hands `bootctl` the good one and says nothing of its neighbour, and `bootctl` writes both.
The `boot-control-only-a` tier stages exactly this, mirror B at format version 4, and lists the overwrite among its
**expected** lines. RFC-0.55-003 does not contain the word *foreign*. This is **E-176**. No newer format exists, so
nothing has been lost. It would bite when a node goes back to an older image, which is what this region is for.

**D4 — nothing is written over a copy that was not understood or not read.** When the boot selected one copy and the
other was foreign or unreadable, `bootctl` writes **neither** for that boot. It decides in memory, as every node did at
0.55, and says so on the console, naming the mirror and the reason. Writing only its own copy is rejected, because that
is a write over the only good one, which D1 forbids.

**D5 — the handover says what the other copy was.** `BootHandover::Selected` carries whether the other copy may be
written. `bootctl` does not read the disk and does not guess. A message without that fact is not understood and is
refused.

**What D4 costs, said plainly.** A node with a foreign or unreadable copy does not record its tries or its confirmation
until that copy is dealt with. With an unreadable copy D1 alone would give nearly the same result, since the first write
goes to the copy that cannot be read.

**Acceptance criteria, changed and added:**

- **3 becomes:** `boot-control-only-a` shows **nothing** written back and says why. `boot-control-only-b`, whose mirror A
  is damaged, shows mirror A written first. **One new tier, `boot-control-interrupted-second`**, stages mirror A whole
  and mirror B torn, which is what E-175's first interruption leaves, and shows mirror B written first.
- **4 becomes:** the nine boot-control tiers pass.
- **7.** After a boot, write-backs included, over a foreign copy and over one that could not be read, in either mirror,
  both sectors are byte-identical to what they were. It is a host test through `init`, the handover and `bootctl`
  together, because each half already passes alone.
- **8.** The same test is **RED** when the handover drops the fact in D5.

## Amendment 2 — 2026-12-28, at the review of the first round

D1 to D5 are implemented and accepted, except for the reason on D4's console line. The implementation model asked what
happens to a **rollback** under D4, which Amendment 1 did not say. **Where this section and the text above disagree, this
section holds.**

**What is true now, measured.** `bootctl` resets the machine after it decides a rollback, whether or not the rollback
reached the disk. Run over six boots with the shipped `Owner`, a candidate that fails its health check, and a disk
nothing is recorded on, every boot starts the same candidate, decides the same rollback and resets. **It never ends.**
Two things cause it: a copy that must not be written over (D4), and a disk that refuses the writes. The second is in
`0.56.0`. This is **E-177**. No node reaches it today, because nothing stages a second slot.

**D6 — the machine resets for a rollback only when the rollback is on the disk.** On the disk means that at least one
mirror's write completed, so the next boot selects it. Otherwise `bootctl` does not reset. It says that the health check
failed, that the rollback could not be recorded, and why. This is the rule the code already has for `NoFallback`: a reset
that would change nothing is not made. After it, what `bootctl` answers about the active slot is the slot that is running.

**D7 — the handover says which of the two reasons it was.** D4 asks for the mirror and the reason, and a type with two
cases cannot give the reason. A copy that was not understood means the node's software is older than its disk; one that
could not be read may mean the disk is failing. An operator acts differently on each, so the line names the one it was.

**What this does not settle, for whoever stages a second slot.** On a node that records nothing, tries are never spent on
the disk, so a candidate that hangs without reporting is never given up on. **A candidate must not be staged on a node
that cannot record what becomes of it.** Nothing stages one today, so there is no code to hold this yet.

**Acceptance criteria, added:**

- **9.** A host test over several boots, with a failing candidate: with a copy not understood, with one not read, and with
  every write refused, `bootctl` does not ask for a reset. With the first write completed and the second refused it does,
  and the next boot runs the last confirmed slot. With both completed, the same.
- **10.** Asking for the reset regardless turns that test **RED**.
- **11.** The console line gives the one reason that applies. `boot-control-only-a` shows *not understood*, and the unread
  case is held by the host test of criterion 7.
