# Developer Handoff — RFC-0.51-002

**Governing RFC:** [RFC-0.51-002](../../done/RFC-0.51-002-no-one-task-can-take-the-mapping-table-from-everyone-else.md)
**Milestone:** 0.51 · second line
**Status:** inherited from the governing RFC (Implemented, 0.51.0)
**Audience:** implementation model

## Where this handoff came from

The milestone's instructions were one document — `.git-exclude/handoff/handoff-0.51.md`, with
`.git-exclude/handoff/scope-0.51.md` behind it — covering all three lines and the four small items
together, the convention since 0.46. This file is the per-RFC record the lifecycle requires and
carries the governing link and inherited status that `handoff-status` and `rfc promote` read.

**The scope was authorized twice:** once as written, and again after the owner asked that it be
verified against their standing design bar. That check **rewrote three of the seven items** — line 2's
subject changed from moving a test fixture to a per-owner quota, line 3's recommendation reversed from
named grant sets to per-site enumeration, and the architect's own gate output was found to read as a
claim. The scope's *"Verified against the owner's fundamental philosophy"* section is the audit.

## The architect's errors on this line, named

The convention requires each handoff to carry them, and on this milestone the implementer found four
of the eight that matter:

* The page-table work was deferred twice as *"a walker over a live structure"* — it was a **missing
  tag**, not a required walk, and the allocation sites were not the two-and-two the handoff claimed:
  `main.rs:1202` is `init`'s own root, and `sys_mmio_map` and `sys_dma_alloc` reach
  `ensure_next_level` at **runtime**. Counting `alloc_frame` occurrences instead of the callers of the
  functions containing them is the error RFC-0.49-002 records against the mapping table, quoted in the
  0.50 scope by the person who then repeated it.
* **The retained-frame figure the handoff called *"pinned by a committed artefact"* could not detect
  what it was pinning** — `frames_taken` was a spawn-time snapshot, so a runtime table was in neither
  term. The implementer found it.
* **E-140 was cited in the scope and the handoff before it was filed**; **E-141** (the reused-slot
  defect) was the architect's D4 property, and its intermittent symptom sat in the tree across two
  cuts unchased.
* *"Three dead rights"* where **seven** have no check; the `DELEGATE_ONLY` hypothesis, refuted by the
  implementer; and criterion 4 claimed in full in E-139's own text.

See the RFC's *As built* and *Stage 3* sections and the four stage records under
`.git-exclude/reviewed/review-record-0.51-*.md`.
