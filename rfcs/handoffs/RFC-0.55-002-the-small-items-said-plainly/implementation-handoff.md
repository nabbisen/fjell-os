# Developer Handoff — RFC-0.55-002

**Governing RFC:** [RFC-0.55-002](../../accepted/RFC-0.55-002-the-small-items-said-plainly.md)
**Milestone:** 0.55
**Status:** inherited from the governing RFC (Accepted — by the owner, 2026-12-05)
**Audience:** implementation model

This handoff directs execution. It does not redefine the RFC. If you find a
design conflict, **stop and escalate** — do not resolve it in code. The last line
escalated correctly four times and three of those were defects in the
architect's text, so escalating is the expected behaviour and not a failure.

## This is the entry point — everything else is reachable from here

| Document | What it is | Yours? |
|---|---|---|
| [RFC-0.55-002](../../accepted/RFC-0.55-002-the-small-items-said-plainly.md) | the governing RFC: items **A**, **B**, **C**, each with decisions, requirements and negative cases, plus a *Reproduce* section whose commands were all run | **yes — this handoff executes it** |
| **This file** | order, traps, prohibitions, required evidence | **yes — start here** |
| [RFC-0.55-001](../../accepted/RFC-0.55-001-the-boot-reads-the-boot-control-block-before-it-overwrites-it.md) | the line just finished, and the source of item C. **Amendment 2 A2-4 and A2-5** are the reasoning behind C | read A2-4 and A2-5 before touching C |
| [ADR-0.55-001](../../../docs/src/adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md) | why there is no in-image authority to destroy the store; item **B** is the read-only instrument that decision permits | read before designing B's surface |
| `rfcs/ERRATA.md` → **E-152** | item A's subject, ACCEPTED, superseded remedy | read it; A closes it |
| `rfcs/ERRATA.md` → **E-159** | item C's subject: the check being retired, and why it was already unreliable | read it |
| `rfcs/ERRATA.md` → **E-158** | the architect's four specification defects on the last line. **Read the cause, not the list** | read it; it is the reason this handoff states what it has not checked |

**Gate 7 is green and must stay green.** The register carries 0 OPEN for the
first time in this milestone. Nothing here is expected to turn it red.

## 0. Order, and why

**C first. It gates the 0.55 cut** (owner, 2026-12-05). The reason is not its
size but that `callsite-audit` currently prints a WARN on every run that nobody
is meant to act on, while Gate 11 reports green — a gate that prints an expected
warning teaches a reader to ignore the real one. **C is no longer the smallest of
the three**; it changes a type in a format crate, touches two services and their
tests, retires a gate, and may move prebuilt digests.

**A at any time.** Host-only, touches no prebuilt and no boot, depends on nothing
in RFC-0.55-001. Take it whenever C is blocked on something.

**B last.** It waited on RFC-0.55-001 stage 5, which is now complete, so it is
unblocked — but it is the largest design surface of the three and the one where a
wrong API is hardest to withdraw later.

## 0.1 The five things most likely to go wrong

**1. One line restores the whole hazard C removes.** C-R1's newtype is only worth
anything while it has **no public ordering**. A `pub fn get(&self) -> u64`, a
`pub` inner field, a later `#[derive(PartialOrd)]` added by habit, or an
`as`-cast accessor each give a caller back the ability to order two generations,
and the property is gone with no test failing unless you write the one in
negative case 2. Write that test in the same commit as the type.

**2. Your tests will want `== 1`, and that is fine — ordering is not.**
Equality is not the hazard; `PartialEq<u64>` for the newtype is permitted and
keeps the existing assertions readable. **`PartialOrd<u64>` is not permitted** and
neither is `Ord`. If an assertion needs *greater than*, that assertion belongs
inside the format crate.

**3. Negative case 1 is a compile error, and the mutation harness calls those
INVALID.** This is the one place where that rule does not apply, and you must not
record a GREEN, a RED or an INVALID for it. The harness treats a compile error as
INVALID because a mutation that does not build usually failed by accident. Here
**the compile error is the result** — the property is enforced by the type system,
so "the duplicate cannot be written" is exactly what success looks like. Record it
as its own outcome with the compiler's message quoted, naming the missing trait.
A RED needs a named failure; the compiler's error *is* a named failure. Do not
quietly drop the row because it will not fit the table.

**4. The wire format must be shown unchanged, not reasoned to be unchanged.**
`generation` is written `c.u64("generation", …)` and read `r.u64()`, both inside
the crate, so a `#[repr(transparent)]` newtype over `u64` should be
byte-identical and layout-identical. **Should is not measured.** `BCB_BYTES`
unchanged, the frozen schema unmodified, and the round-trip and conformance tests
passing **untouched** are the evidence. If you find yourself editing a
conformance test to accommodate the newtype, stop — that is the signal that the
format moved.

**5. Prebuilts may move, and three documents about the past must not.**
`repro-check` decides whether any prebuilt digest changed; if one did, re-record
the baseline **in the same commit as the change that moved it**, never in a
follow-up. And when you retire the check, `docs/src/history/handoff-v0.19-v0.20.md`
mentions `BCB-CALLSITE-001` three times (`:42`, `:265`, `:301`). **Leave all
three alone.** `history/` is a dated record of what was true then; correcting it
would be falsifying a record, not fixing staleness.

## 1. Item C — what to touch

* `crates/formats/fjell-upgrade-format/src/lib.rs` — the newtype, `Display`, the
  one in-crate ordering in `select_bcb_mirror` (`:472` today), `encode`/`decode`.
* `crates/services/fjell-bootctl/src/lib.rs:190` and
  `crates/services/fjell-init/src/boot_control.rs:134` — the two production
  readers. **Both only print.** If either needs more than `Display`, escalate
  rather than widen the type.
* `crates/fjell-tools/src/callsite_audit.rs` — remove Check 3 entirely:
  `BCB_SCAN_ROOTS`, `bcb_duplicates`, `bcb_pattern_present`, their three tests,
  and the module doc comment's description of it. What replaces the doc comment is
  C-D4: say the rule moved from a heuristic into the type system and **name
  `select_bcb_mirror`**, so a reader meeting the absence is not left to guess.
* `crates/fjell-tools/src/release_rehearsal.rs:460` — Gate 11's description
  string, which lists the checks by name.
* **Any prose stating how many callsite checks there are: re-measure it, do not
  edit it from memory.** This project has three errata about figures copied from
  prose (E-136, E-154, E-155).

**Not yours:** the register. E-159 gains a dated amendment recording the
retirement, and that is the architect's, as every register edit is (C-R5).

## 2. Items A and B

The RFC states both completely; these are the two places to be careful.

**A.** Deleting the `--resolve` bypass (`release_preflight.rs:489` today, SUCCESS
with `ready=false`) must not change what a refusal *means*. `ready` stays the
gate (A-D4), `Exists::Unknown` keeps refusing (A-D5), and precondition 6 is
**retired, not reassigned** (A-D6) — the comment at `:125` already says the
numbers on either side are kept, and that rule is why.

**B.** Read-only **by construction**, not by convention (B-D2): the instrument
takes a `SectorSource` and has no path to a write. One producer for the report
(B-D3), because two would be E-146's family. The name says *read* (B-D4). No
advice and no authority (B-D5, B-D6) — ADR-0.55-001 is what that follows from.

## 3. Prohibited shortcuts

* **No allowlist for `BCB-CALLSITE-001`.** C-D5 refuses it with reasons, and the
  first version of item C proposed exactly that and was withdrawn for it. If C
  turns out harder than it looks, escalate — do not reach for the list.
* **Do not leave the check in place "for now".** The WARN is the defect C exists
  to remove; a retained check with a narrowed pattern is the fallback the owner
  explicitly did not take.
* **Do not widen the newtype to make a test compile.** Move the test, or escalate.
* **Do not file or close any erratum.** Report what you find; the register is the
  architect's.

## 4. Required evidence

* **C:** negative cases 1-4, with case 1 recorded as described in §0.1(3);
  `BCB_BYTES` and the frozen schema shown unchanged; conformance and round-trip
  tests passing untouched; `callsite-audit` printing **no WARN** in a passing run;
  `repro-check` with any moved prebuilt re-recorded in the same commit.
* **A:** the five negative cases in the RFC, and both triggers still reaching
  `judge`.
* **B:** the five negative cases, and a demonstration that the instrument cannot
  write — by construction, shown at the type, not by a test that happens not to.
* **At the tip of whatever you finish:** `consistency-check`, `cargo fmt --check`,
  `abi-snapshot`, `repro-check`, `test-all`, and `release-rehearsal` with **Gate 7
  still green**. Say which of these you ran and which you did not.

**Machine cost is a real budget here.** C changes no boot behaviour, so a full
QEMU suite is needed once at the tip and not per commit. Say what you ran.

## 5. Review request

One path, as before:

```
.git-exclude/review-requests/review-request-0.55-002.md
```

State plainly what you did not do and what you are unsure of. On the last line
the most valuable things in both requests were a correction to the architect's
own prescribed design and a GREEN that bounded what the tests prove. Neither was
a completed requirement.

## Round 2 — 2026-12-05, the architect's review of `1660a89`…`8395cc1`

**A and B accepted. C is unblocked: your five edits are authorized and C-R3 was the requirement at fault,
not your patch.** The rulings are **Amendment 1** of the RFC — read that, not this. **E-152 is closed** and
**E-162** records the four defects in my text that you found; both are mine and already committed.

### Rulings, one line each

| You asked | Verdict | Where |
|---|---|---|
| May the five edits change? | **Yes, each on its own ground.** Two are dead code you removed, not accommodations | C-2 |
| C-R1 vs C-R3 | **C-R3 was wrong and is replaced.** Editing a *construction* site is expected; editing an *expected value* is the signal the format moved. §0.1(4) drew the line in the wrong place | C-1 |
| Byte path and `Canon` path | **Both accepted and named. C-R2 no longer says "by compilation" absolutely** — it was a false guarantee, which is what item C was rewritten to avoid | C-3 |
| Negative case 2 | **Split.** Trait absence is compile-checked; an inherent accessor is a **declared** source tripwire | C-4 |
| Two prebuilts moved | **Expected; C-R6 already governed it.** Re-record in the same commit. C-D2's "identical codegen" is corrected to the format and layout | C-5 |
| A: precedence | **Both orders right**, and the RFC should have stated them | A-7 |
| A-D6 vs A-R4 | **A-D6 was wrong.** Precondition 6 is retained with a narrowed meaning; your reading was right and for a better reason — the number is still live | A-8 |
| `release.yml:47` | **Authorized, and I applied it** — A-D3 means the triggers and the concurrency group, not the comments | A-9 |
| B: new producer, extra lines | **Accepted, and better than B-R3 asked for** | B-11 |
| B-D1 half met | **Correctly reported.** A1-2's consequence, not your shortfall | B-12 |
| The oddly-reading line | **A real defect. Reword the producer** — priced first: no `expected-markers.txt` holds it | B-13 |
| Block device refused | **Accepted as deliberate. Record the reason** | B-14 |

### What is owed

**1. Land C.** The patch is the design; C-R2, C-R3, C-D2 and negative case 2 now say what they should have
said. Two things to get right that the first pass could not have known:

* **Negative case 1 is still a compile error and still not a RED** — §0.1(3) stands.
* **The newtype has no public constructor**, because the inner field is private, so a service cannot even
  build two generations to compare. Say that in the type's doc comment: it is a stronger property than
  "no `PartialOrd`" and a later reader who adds `pub` to the field would be removing it without noticing.

**2. B-13.** Reword `fjell-store-format/src/recovery.rs:537` so it is true for both readers — a host tool
saying *"this boot can recover nothing"* about an image file asserts something about a boot that is not
happening. **Do not add a caption at the command**: that would make it a second voice and defeat your own
test that proves it adds no line. The sentence is in no `expected-markers.txt`, so no QEMU tier asserts it;
the cost is the host tests that pin it and a prebuilt re-record in the same commit.

**3. B-14.** Record on `docs/src/operations/reading-a-node-image.md` that a block device is refused and
why, so the refusal reads as a decision rather than an oversight.

### Two notes

**You priced nothing and measured everything, and that is the difference from round 1 of the last line.**
You built C on the tree, measured the encodings, measured the prebuilts, tried the byte bypass, then
reverted and asked. The one thing you reported from the source without trying — the `Canon` leak — you
labelled as such, and it turned out to be the most consequential finding in the request: it **cannot** be
closed, because `fjell-schema/src/registry.rs:177` needs that method to freeze the schema. The mechanism
that proves the format frozen is the mechanism that hands out the field's value.

**Four of my requirements were wrong again, one day after E-158 closed and in the item that replaced the
design E-158 was filed against.** That is E-162, and it is filed as a separate entry rather than an
amendment specifically to record that filing the first one changed nothing. You are not expected to
absorb the cost of it: when a requirement cannot be met, stopping and showing the measurement — as you did
— is the correct response, and it was the right call three times out of four this round.

## Round 3 — 2026-12-05, the architect's review of `8395cc1`…`19b2c20`

**Accepted. Items A, B and C are all built and RFC-0.55-002 is complete.** Nothing on this line is owed to
you. The rulings are **Amendment 2** (C-15…25). **No erratum was filed this round** — the only defect found
was in a mutation harness, and you found and fixed it yourself.

| You asked | Verdict | Where |
|---|---|---|
| 1. The byte path is GREEN | **Correct result, right call to report it. Not a regression** — the retired check's pattern needed `.generation` and could not see it either | C-16 |
| 2. Negative case 1 is its own outcome | **Yes**, as §0.1(3) said | — |
| 3. `E0283` does not name the trait | **Technique accepted; the message was the defect.** I added the note at the macro — see below | C-17 |
| 4. The accessor half is a declared tripwire | **Correct**, and your file header already met A2-4's standard without being shown it | — |
| 5. C-R3's new form | **Met.** Expected values recorded at `1660a89`, no conformance assertion edited, schema unmodified | C-15 |
| 6. B-13's wording is yours | **Accepted.** True from both readers, in the one producer, and you kept clear of the three phrases the test pins | B-21 |
| 7. B-14's sentence may overreach | **It stays.** The boundary is below | B-22 |
| `instrument-audit.md`'s 18/18 | **You were right that it is a dated record** — `EXCLUDED_DOC_DIRS` says so — **but the row's convention is to extend the citation**, which I did | 24 |

### The thing most worth saying

**Your first bypass mutation was caught by a text match on the mutation, not on the bypass.** The
`BootControlBlock {` in its own signature tripped `the_service_constructs_no_block_of_its_own`. A less
careful implementer files that RED, concludes the byte path is covered, and ships a false claim of
coverage — and nothing downstream would have caught it, because the check that would have is the one being
retired. You noticed the instrument had detected the shape of your probe rather than the thing probed,
redid it with a type alias, and reported the real GREEN. That is the self-supplying-evidence failure found
**inside a harness** rather than in the code under test, and it is recorded in E-159 for that reason.

### Two notes on what I changed in your files

**The `assert_not!` macro now says what its failure looks like.** `E0283: type annotations needed` says
nothing about ordering, so someone who adds `#[derive(PartialOrd)]` meets an inference error in a test file
and could reasonably "fix" it by annotating a type — removing the property without ever seeing what it was.
The note says the failure is the assertion firing, that the `assert_not!` line names the bound, and that
the fix is to remove the impl. Your technique was right; only the message needed help.

**B-14's boundary, stated once so it is reusable.** *Copy the disk to a file first* is instructions for
using the instrument, which the page must give — the command refuses a block device, so without it the
refusal is a dead end. B-D6 forbids advice about what to do about the node's **problem**. The test:
**would the sentence still be needed if the node were healthy?** Yours would. *"Then format and restore"*
would not be, and stays refused.

### What happens next, and what is not yours

RFC-0.55-002 stays `Accepted` in `accepted/` until 0.55 ships — that is what the folder is for, so do not
move it. **RFC-0.55-003** is 0.56's first line and its design was **accepted by the owner on 2026-12-05**
(superseding this paragraph's earlier statement, written hours before). It will get its own handoff; **it
still does not start before 0.55 is cut**, which is what *0.56's first line* means. The register, E-159's amendment and the assurance-page
citation were mine and are done.
