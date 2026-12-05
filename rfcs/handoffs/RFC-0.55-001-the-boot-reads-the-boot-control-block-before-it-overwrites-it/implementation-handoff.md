# Developer Handoff — RFC-0.55-001

**Governing RFC:** [RFC-0.55-001](../../accepted/RFC-0.55-001-the-boot-reads-the-boot-control-block-before-it-overwrites-it.md)
**Milestone:** 0.55
**Status:** inherited from the governing RFC (Accepted — by the owner, 2026-12-05)
**Audience:** implementation model

This handoff directs execution. It does not redefine the RFC. If you find a
design conflict, **stop and escalate** — do not resolve it in code.

## This is the milestone's entry point — everything else is reachable from here

| Document | What it is | Yours? |
|---|---|---|
| [RFC-0.55-001](../../accepted/RFC-0.55-001-the-boot-reads-the-boot-control-block-before-it-overwrites-it.md) | the governing RFC: D1-D10, R1-R13, negative cases, *Reproduce* | **yes — this handoff executes it** |
| **This file** | order, traps, demonstrations, prohibitions, required evidence | **yes — start here** |
| [ADR-0.55-001](../../../docs/src/adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md) | why in-image authority to destroy a store is deliberately absent, with eight refused shortcuts and the four prerequisites | **read §4's reason here before escalating** |
| [RFC-0.55-002](../../accepted/RFC-0.55-002-the-small-items-said-plainly.md) | the milestone's other RFC. **Item A** (E-152, host-only, `release_preflight.rs`) can start any time and **is not in this handoff**. **Item B** (a read-only image inspector) is sequenced **after this line's stage 5** | **yes, separately** — it has no handoff of its own yet; ask for one if you want it |
| `rfcs/ERRATA.md` → **E-157** | the defect this line closes, filed OPEN against RFC-0.55-001 | read it; Gate 7 is red until it closes |
| `.git-exclude/handoff/scope-0.55.md` | the architect's scope and the owner's rulings, **untracked working material** | context only |

**Two RFCs, two independent lines.** Nothing in this handoff's five stages depends on [RFC-0.55-002](../../accepted/RFC-0.55-002-the-small-items-said-plainly.md), and
nothing there depends on these. If one person takes both, take item A first or last — not interleaved
with a boot stage, because a mutation campaign over a half-landed line cannot tell you which half it
proved.

---

## 0. What makes this line different from 0.54

0.54 taught the **store** to read before it writes. This line does the same for the **boot-control
block** — the other on-disk structure, in the same function, eight lines away. So the shape will feel
familiar and **three things about it are not**:

* **There is no policy crate to call.** 0.54 had `fjell_store_format::recovery` — a finished, pure,
  write-free policy waiting for a caller. Here the selection exists (`select_bcb_mirror`, RFC 023) but
  **the decode it needs does not**: `BootControlBlock` has `encode`, `seal` and `is_valid` and **no
  `decode` at all**. You are writing the missing half of a format, and §0.1's first trap is how that
  goes wrong.
* ~~**One requirement is blocked on the owner and is not yours to unblock.** **R13** (E-152's
  disposition) waits on a ruling the architect has asked for and not received.~~ **Resolved
  2026-12-05, before this line started: R13 is gone from your scope.** The owner ruled; the work moved
  to **item A of [RFC-0.55-002](../../accepted/RFC-0.55-002-the-small-items-said-plainly.md)**, which has its own requirements. **Do not touch E-152, the release
  preflight or `release.yml` on this line** — §4 lists it. Nothing in your five stages depends on it.
* **The authority question is deliberately absent, and the RFC names it so it is declined once.** You
  are not adding any way to format a store, in the image or out of it. If a stage seems to need one,
  that is the escalation, not the design.

## 0.1 The four things most likely to go wrong

1. **Writing `decode` as a view of the struct's memory.** `BCB_BYTES` is **49** named little-endian
   bytes; `size_of::<BootControlBlock>()` is larger, and `SlotInfo` *"alone carries twelve bytes"* of
   padding whose value nothing defines (the crate says so). Reinterpreting the struct as bytes is
   **E-046**, filed for exactly this in exactly this structure — *"the boot-control and
   store-superblock checksums read padding"*. `decode` reads the **stream `write_covered` defines**,
   field by field, in declaration order. `StoreSuperblock::decode` is the worked example; copy its
   discipline, not its fields.
2. **Synthesising a sentinel "invalid" block so `select_bcb_mirror` can be called.** This is the trap
   the RFC's D4 and D5 together forbid and it is not obvious, so read it twice.
   `select_bcb_mirror(a: &BootControlBlock, b: &BootControlBlock)` takes **decoded blocks**. If
   `decode` returns `Option` and you map `None` to a zeroed block because `is_valid()` is false for
   one, **you have decided "this mirror is invalid" at the call site** — a second computation of the
   one decision, which is E-146's family and what D4 exists to prevent. Worse, if `decode` returns
   `Some` only for blocks that pass magic and CRC, then `is_valid()` is **always true** for a decoded
   block and the selection's `NoneValid` arm becomes **unreachable** — the arm the whole creation path
   hangs off. **The resolution, which follows from D5 and is not a new decision:** the `Option`-taking
   form lives in `fjell-upgrade-format`, beside `select_bcb_mirror`, as the one definition of what
   two undecodable sectors mean. One function, one home, `BCB-CALLSITE-001` still satisfied.
3. **Assuming a profile can be handed a damaged boot-control region.** It cannot, for the same reason
   as 0.54: the runner **deletes the image and recreates it zero-filled on every run**. Staging is
   `staged_disk`'s, host-side, before QEMU starts — and see §2's note, because its present shape is
   store-specific in two ways that will bite you.
4. **Leaving `M6: boot-control mirror valid` in place because the writes still happen.** The text is
   the defect (**E-157**). After this line nothing prints *valid* unless a decode and a CRC said so,
   and **a profile asserts the new texts** — an unasserted marker is how the old one survived.

## 0.2 Design decisions settled — do not re-open

| | Settled | By |
|---|---|---|
| 0.55 begins at the boot-control block, not at a new durable record | **the owner's ruling, 2026-12-05** | D1 |
| The block on disk and the block `bootctl` decides with are one block | architect | D2 |
| `decode` on `StoreSuperblock::decode`'s discipline, inheriting Amendment 2's *"another version is not nothing"* | architect | D3 |
| Creation is permitted by the selection's own `NoneValid`, via an unforgeable token | architect | D4 |
| `select_bcb_mirror` is called, never re-implemented | architect | D5 |
| Marker text differs per outcome, and a profile asserts it | architect | D6 |
| Nothing is added to the on-disk layout | architect | D7 |
| The destruction record, the format authority, the signed grant and the recovery slot are **out** | architect | D8 |
| `errata-tracking` derives its population from record filenames | architect | D9 |
| E-152's disposition — **open, the owner's, blocked** | — | D10 |

**D1 is the owner's.** The architect proposed a different first piece, found the evidence against it
while verifying it, and put the reordering up with that evidence. Do not reopen the ordering on the
grounds that a durable record would be more useful — that is the argument that was made and answered.

## 1. Order

Five stages. **Each shows its own evidence before the next starts.**

| Stage | What lands | Why it is here | Prebuilt? |
|---|---|---|---|
| **1** | **R1, R2** — `BootControlBlock::decode`, plus the `Option`-taking selection form of §0.1(2), with round-trip and single-bit-flip properties | Pure, host-testable, and nothing else can be written honestly without it | no |
| **2** | **R3–R5** — the boot reads LBA 1 and LBA 33 through `store_boot::read_sector`, the selection decides, creation only on `NoneValid` through the token | The milestone | **yes** — `init` |
| **3** | **R6, R7** — the selected block is what `bootctl` reasons about; `init` and `bootctl` stop each constructing one; generation, confirmation and tries survive a reboot | Needs stage 2's selected block to exist | **yes** — `init`, `bootctl` |
| **4** | **R8** — marker text per outcome | Needs stage 2's outcomes to exist to name | **yes** — `init` |
| **5** | **R9, R10** — the two-boot profile and `staged_disk`'s boot-control cases | Needs stages 2–4 to have something to assert | no (TOML + harness) |

**Stage 1 before stage 2 is a correctness ordering.** A `decode` written to fit a call site already
written is how a format acquires a second reader. **Stage 3 after stage 2, not merged with it:** stage
2 proves the boot reads; stage 3 changes who owns the result. Merged, a failure cannot be attributed.

**R11 (`abi-snapshot`) is not a stage.** Check it at every stage tip. It **will** move at stage 1 —
`decode` is a new public item — and that move is **reviewed, not asserted to be absent**. No field of
`BootControlBlock`, `SlotInfo`, `SlotState` or `SlotId` may change; if one does, stop.

**R12 (`errata-tracking`'s population)** is host-only and may land at any point; it touches no
prebuilt and no boot. **R13 is not yours** — see §0. Note what R12 is worth once E-152's tracking names
an RFC rather than the shipped `0.54`: the restored population then has a real decision to be green on,
so R12's value does not depend on R13 landing first, in either order.

## 2. Per-requirement notes

**R1/R3 — the version rule is not optional and not yours to soften.** D3 inherits RFC-0.54-001
Amendment 2: a block carrying this project's magic with a `version` this reader does not implement, or
a `SlotState`/`SlotId` byte it does not define, **is not nothing**. It must not be treated as a blank
disk and overwritten, and it must not be acted on. That question took three rounds of review on the
superblock; it is settled, and the superblock's answer is the one to copy.

**R6 — "writes nothing" means nothing, including a no-op rewrite of identical bytes.** The present
code's defect is that a write happens unconditionally. A rewrite that happens to produce the same
sector is still a write, still destroys a mirror if it is cut short, and still makes the marker's
claim depend on a write rather than a read.

**R10 — `staged_disk` is store-shaped in two ways and both must give.** Read
`crates/fjell-tools/src/staged_disk.rs` before planning this:
* `Case.sectors` is `fn() -> [(u64, Sector); 3]` — **exactly three sectors**. A boot-control case
  needs two (LBA 1, LBA 33), and padding with a third is how a fixture starts lying.
* `Case.verdict` is a **store** `Verdict`, proved by `recover`. A boot-control case's proof is
  `decode` + the selection, not `recover`.
  **R14's property is the one that must not give:** *"the staging is proved before the boot"* — the
  sectors are read back **from the image file**, through the policy that owns them, and the run is
  refused unless the outcome is the one the case declares. Generalise the case so each declares *its
  own* policy's expected outcome. Do not add a second staging mechanism beside it.

**R12 — derive, do not require.** The population comes from the **filenames** under `releases/`, so it
cannot be emptied by an omission inside a file. A `**Version:**` line that **disagrees** with its
filename is a failure, so the field keeps its meaning where it exists. **No released record is
back-filled** — 13 of them lack the field and stay that way. And the check must **fail on an empty
population**: that is demonstration 8, and it is the defect, not the symptom.

## 3. Required demonstrations

Eight mutations, each a **named RED**. A compile error is an **INVALID** result, not a red one — if a
mutation does not build, change the mutation, not the standard. A **GREEN** row is information and
must be reported, not hidden.

| # | Mutation | Must go RED naming |
|---|---|---|
| 1 | Remove the read (R3) | boot 2 emits the created-because-nothing-valid marker **and** the same-generation assertion fails |
| 2 | Re-implement the selection at the call site | `BCB-CALLSITE-001` **and** a named host test — a WARN alone is not a gate |
| 3 | Make the creation token constructible outside `NoneValid` | a named host test |
| 4 | Flip one bit in mirror A on a staged disk | the boot selects **B** and says so **by name** — a marker reading only *a mirror was selected* fails R8 |
| 5 | Flip one bit in **both** mirrors | `NoneValid`, a fresh block, and the same-generation assertion **must fail** |
| 6 | Accept a `version` the reader does not implement | a named host test (D3) |
| 7 | Drop the filename-versus-`**Version:**` agreement check | a named host test |
| 8 | Empty the record population | `errata-tracking` **FAILS** |

**Mutation 5 is the line's control and the first thing the architect will look for.** With nothing
valid, creating a block is correct — so a profile that satisfies mutation 1 by always creating is
proved not to. **Mutation 8 is the control for R12**: the dark gate passed with zero records; the
repaired one must not.

**Mutation 2's two halves are both required** because `BCB-CALLSITE-001` is a static heuristic. It has
guarded nothing since RFC 023 and has never been shown to fire on a real duplicate. Showing it fire is
part of the value of this line.

## 4. Prohibited shortcuts

* A **sentinel invalid block** at the call site to feed the selection — §0.1(2), D4/D5.
* A **`decode` that reinterprets the struct's memory**, or that reads `size_of::<…>()` bytes — E-046.
* A **blankness test** at the call site, in any form, including `== [0u8; 512]` — D4.
* A **new on-disk region**, a second structure in the boot-control region, or any move of
  `LBA_LOG_START` — D7.
* **Any** authority to format a store, any boot flag, `--force`, second `FormatPermit` constructor,
  auto-format or console prompt — D8, and since 2026-12-05
  [**ADR-0.55-001**](../../../docs/src/adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md),
  which gives each refusal its reason. **If one of these seems necessary, read that ADR's four
  prerequisites before escalating** — the answer is probably that you have found prerequisite 1's
  purpose, which is this line.
* **Writing an audit payload into the boot-control region.** It survives a format, which is why it
  will eventually hold one. Not this line — D8.
* **Back-filling a `**Version:**` line into a released record** — D9. Released records are not
  rewritten, by the rule that forbids moving a tag.
* **Touching E-152, `release_preflight.rs` or `release.yml`** — that work is [RFC-0.55-002](../../accepted/RFC-0.55-002-the-small-items-said-plainly.md) item A and
  is not on this line. (The previous text here forbade *choosing E-152's disposition*; the owner has
  since ruled, so the prohibition is now simply that the work is elsewhere.)
* Renaming or editing `M6:` markers in historical evidence logs under `tests/qemu/artifacts/`.
  **Those are records.**

## 5. Required evidence

The review request must carry, as output rather than assertion:

1. **Host tests** — the count before and after, and the new tests named.
2. **The mutation table** — all eight rows, each with the test or gate that failed and the message it
   printed. GREEN rows included and explained.
3. **The boot-control tier's run** — the artefact directory under `tests/qemu/artifacts/`, with
   `boots.txt` showing the observed boot count and the markers for each outcome reached.
4. **`repro-check --skip-build`** at each prebuilt stage tip, with the **baseline re-recorded in the
   same commit** as the rebuild. Stages 2, 3 and 4 each touch a prebuilt. If `test-all` is green while
   `repro-check --skip-build` is red, the baseline was not re-recorded.
5. **`consistency-check`** — 36 subchecks — and **`abi-snapshot`'s diff for stage 1, shown and
   explained**, not claimed empty.
6. **Gate 7's state.** It is **red on purpose** right now: E-157 is OPEN against this RFC. When the
   line lands and E-157 closes, Gate 7 goes green — **that transition is evidence and belongs in the
   review request.**
7. **Machine cost** — which profiles ran and how often. The cost policy lives at
   `.git-exclude/handoff/run-cost-policy.md` (**untracked working material**, so its rules are
   restated here rather than only cited): **rule 5 — a boot mutation runs one profile, never the
   suite**; **rule 3 — no kernel, service, driver or prebuilt source changed means the QEMU tiers do
   not run at all**; **rule 6 — prefer a host-level mutation whenever the claim is host-level.**
   Mutations 2, 3, 6, 7 and 8 are all host-level; only 1, 4 and 5 are boots. One full suite at the
   line's tip, not at each stage.

## 6. Review request

When the line is complete, hand the architect **one path**: the review request document, with
everything above linked from inside it. Not a list of files.

If any stage cannot meet its evidence, say so in the review request with the output that shows it. **A
stage honestly reported as incomplete is worth more than five stages asserted as done.** On this line
the thing most worth reporting honestly is mutation 5: if the tier passes with both mirrors damaged
and nothing staged alike, it is asserting something every boot emits, and the tier proves nothing.

---

## Round 2 — 2026-12-05, the architect's review of `6a65233`…`dd08163`

**Accepted: stages 1, 2, 4, 5 and R12.** I verified the escalation and every claim it rests on against the
tree rather than taking the request's word for them, and re-ran the gates at your tip myself:
`consistency-check` 36 PASS, `callsite-audit` PASS naming its four roots, `abi-snapshot` PASS, and
`release-rehearsal` red at Gate 7 alone on `1 OPEN errata`. **Nothing in the request was overstated.**

**Four of the things you escalated were defects in my text, not yours.** They are filed as **E-158**, and
the instrument you repaired is **E-159**. The register also carries **E-160** for the `storaged` session
fact you reported in passing — it turned out to be the deciding argument on the escalation, so it is a
register entry with a limitations row (**row 38**), not a footnote. **Three of your four corrections are
now the specification**; the rulings are RFC-0.55-001 **Amendment 1**, A1-1 through A1-10, which is the
document to work from. This section is the order, not the reasoning.

### Rulings, in one line each

| | Ruling | Where |
|---|---|---|
| **R7** | **Option A**, your recommendation, with two additions — the message carries the **outcome**, and `bootctl` **refuses to serve** until told | A1-1 |
| Write-back | **Not this line.** Its own RFC. The `generation` question goes with it, deliberately | A1-2 |
| Option B | **Refused, and blocked** — E-160 makes it unavailable, independently of the authority judgement | A1-3 |
| **R11** | **Withdrawn.** Your substitute is what the line requires | A1-4 |
| **R1** | **Widened** — and the refusal is `Foreign`, never `Damaged` | A1-5 |
| **(a)** no usable mirror | **Write nothing, say so, go on.** Your choice confirmed, on grounds that are not the store's | A1-6 |
| **(b)** unreadable forbids creating | **Confirmed** | A1-7 |
| §0.1(2) | **My error.** Your `select_bcb_sectors` is the correct shape | A1-8 |
| Stage order, six profiles | **Both accepted. Keep all six tiers**; the cost is the owner's to overrule, not yours to pre-empt | A1-9 |
| D5's WARN | **Not a gate** — moved to RFC-0.55-002 **item C**, so it is not yours on this line | A1-10 |

### What is owed on this line — two things, and nothing else

**Stage 3 (R7), per A1-1.** Read it there in full; the four parts are the kernel grant, the outcome in the
message, the sender check, and `bootctl` refusing to serve on *no usable mirror*. The fourth is the one
that matters most and is easiest to skip: **a boot that goes on while `bootctl` invents a block from
`new(INITIAL_GENERATION)` is E-157's false claim moved one service to the right**, and it would pass every
test you have. Demonstrate it with a mutation: make `bootctl` fall back to a constructed block on the
unusable path and show a named tier go RED.

**R1's widening, per A1-5.** `confirmed` outside {0, 1}, or `remaining_tries` above `tries_allowed`, is
`BcbFault::Foreign`. **Not `Damaged`** — `Damaged` is what permits creating, so the mistake here licenses
overwriting a block, which is the defect this line exists to remove. A property test is the natural
instrument: no block the writer can produce is refused, and both impossible shapes are.

### Three notes on how this round went, for the next one

**Your correction of §0.1(2) is the most valuable thing in the request.** A prescriptive paragraph in a
handoff is the hardest thing for an implementer to push back on, and that one would have reintroduced the
defect the line exists to remove. You read it against Amendment 2's rule instead of against my authority.
Do that again.

**Mutation 2b is a result, not a failure to find one.** "Every host test GREEN" for a faithful duplicate is
information: it establishes that no behaviour test *can* hold D5, which is what justifies item C. Reporting
a GREEN row that bounds what the tests prove is worth more than another RED.

**You reported `storaged`'s session as context and it decided the escalation.** It is also the one finding
in the request with live security consequence. When a fact like that turns up beside the work, say so as
plainly as you did — and it is now a precondition on the register, so the next person proposing a second
`storaged` client meets it rather than rediscovers it.

### Evidence for round 2

~~The two stage-3 mutations above~~ — *corrected 2026-12-05 (A2-6): the section above described **one**, the `bootctl`-invents-a-block mutation; the second intended was the sender check. Both were run, with seven more.* The stage-3 mutations, R1's property test, and the full suite once at the tip — not per stage,
since the boot-control tiers are unchanged by either item. Gate 7 stays red: **E-157 and E-158 are both
OPEN and both track this line**, so it goes green only when stage 3 and R1 are in and I close them. Do not
file or close either; they are mine.

## Round 3 — 2026-12-05, the architect's review of `6ae1168`…`bb684e1`

**Accepted. RFC-0.55-001 is complete and nothing on this line is owed.** **E-157 and E-158 are closed**,
Gate 7 goes green, and the register carries 0 OPEN. The rulings are **Amendment 2** (A2-1…A2-7); read that,
not this.

I verified at the tree rather than from the request, and the two things you flagged as *your reading, not
demonstrated* both hold:

| You asked | Verdict | Where |
|---|---|---|
| 1. Request before handover refused, not held | **Accepted** — and a reordering is *not available*: `service-manager` spawns at `main.rs:627`, the disk only at `:685`, `bootctl` at `:722`. Bound to the write-back RFC as a prerequisite | A2-3 |
| 2. `bootctl` stays rather than exits | **Right, and required.** Your rendezvous reading is correct and the kernel says so outright: `Queued` → `block(…)`, and *"a receiver that does not wake it strands it for good"*. An exited `bootctl` would strand `service-manager` permanently, not delay it | A2-2 |
| 3. S4b GREEN bounds the evidence | **Correct call.** The boot tier is the instrument of record; I made the source test's doc comment say so, so you do not inherit a tripwire that reads like a proof | A2-4 |
| 4. Framing defect — erratum? | **Yes: E-161**, CLOSED by `5a3e8e5`. Not a near miss — see below | — |
| 5. The new WARN | **Not yours to fix, and more urgent than it looks.** Item C is now recommended as *required before the cut*, with your file as its first allowlist entry | A2-5 |
| 6. My "two mutations" | **My error.** Corrected in place above, struck rather than quietly rewritten | A2-6 |

### Three things worth saying plainly

**E-161 is the most consequential find of the round, and it is not the one you led with.** You reported it
fourth, as something met on the way. The old `chunk()` did not merely drop bytes: `reset()` never clears
`buf`, so `commit()` returned **the previous message's bytes** in the tail and reported success — on a
shared endpoint, across senders. That is a disclosure shape, not only a corruption one. And the reason no
node was affected is that all three existing callers size their buffer `div_ceil(32) * 32` to match chunk
granularity, which dodges it **by accident**; the first caller to declare an exact size hit it on its first
message. A latent defect the next natural use triggers is not a near miss, and the register says so.

**You applied E-160's lesson to new code without being asked.** `handover` checks the sender *before it
touches any state*, with a comment naming the fault it is avoiding. That is the right reading of a
register entry — not as a thing to cite, as a thing not to repeat.

**Two design details you got right that no requirement asked for.** R1's range checks sit **after** the
CRC, so corruption stays `Damaged` and only a whole block is ever judged impossible — had they come first,
a flipped bit would have been misread as a foreign writer's intent, and nothing in A1-5 told you the order.
And the staged tiers showing `tries left 1` where a constructed block would say `2` proves the *count* came
off the disk, which is a stronger assertion than the marker text.

### What is not owed to you, so you do not pick it up

Write-back and its ordering prerequisite (A2-3), item C (A2-5), whether other endpoint-owning services
honour the no-exit rule (A2-2, **named as work, not audited** — do not treat my naming it as a finding),
`storaged`'s session (E-160), and a boot tier for a handover from a sender other than `init`, which A2-7
leaves to whoever next touches `neg-test`. **Do not file or close any erratum**; the register is mine.

RFC-0.55-002 still has no handoff, and now has three items. If the owner releases A or C to you, say so and
I will write one.
