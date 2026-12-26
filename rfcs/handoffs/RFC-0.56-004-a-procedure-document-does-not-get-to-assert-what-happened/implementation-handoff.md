# Developer Handoff — RFC-0.56-004

**Governing RFC:** [RFC-0.56-004](../../done/RFC-0.56-004-a-procedure-document-does-not-get-to-assert-what-happened.md)
**Milestone:** 0.56
**Status:** inherited from the governing RFC (Implemented, 0.56.0)
**Audience:** implementation model

| | |
|---|---|
| **Line** | the seventh of milestone 0.56, and the third still open. All three block the `0.56.0` tag |
| **Yours** | the whole of it: D1-D6, the subcheck, and the table it reads |
| **Not yours** | the **clean clone** (criterion 6) — that is a cut step at §1 step 16, the architect's, the same boundary RFC-0.56-002's criterion 1 draws. Demonstrate on a constructed tree and say criterion 6's clone half is the cut's |
| **Not yours** | `rfcs/ERRATA.md`. This RFC resolves no register entry and files none |
| **Already done, do not redo** | `release-checklist.md` Steps 7 and 7b were corrected on 2026-12-23 (items 8 and 9 of the RFC). Step 7 now runs `cargo xtask readiness-check`; Step 7b now names Gate 7 and is deliberately untagged. **Do not revert either, and do not re-tag 7b** — the reason is written beside it |

## §0 The one sentence this line exists for

**A statement about what a cut did, sitting in a document the next cutter follows, stops being prose.**

A stale count on a published page misinforms a reader; a stale assertion in the checklist **changes what the
next cut does.** The RFC's item 4 is the proof — a published remedy that could not work, followed at the
0.55.0 cut, which produced a second failed deployment (E-172). This line is not tidiness.

## §0.1 Figures, re-measured at `28b8bce` before this was written

The RFC measured its item 7 at `749b84e`. One figure has moved since, because of the corrections named above:

| What | At `749b84e` | **Now** |
|---|---|---|
| fenced blocks tagged `run-verified` in `release-checklist.md` | 15 | **14** |
| …in `docs/src/sdk/cookbook.md` | 2 | **2** |
| **total tagged blocks** | 17 | **16** |

Measure it yourself with `grep -c '^```bash run-verified'` on each file — **not** `grep -c run-verified`,
which returns 15 for the checklist because one *prose* line now mentions the tag in the Step 7b correction.
That is the shape of mistake this whole RFC is about, and it is waiting for you on line one of your own work.

**Numbered steps: 16**, and their ids are **not plain integers** — `1, 2, 3a, 3b, 3c, 4, 5, 6, 7, 7b, 7c, 8,
9, 10, 11, 12`. D3 derives the table's rows from these, so a derivation assuming `^## Step \d+$` silently
drops five of them and the subcheck becomes a checker of nothing (E-125).

## §1 The six decisions, and where each lands

- **D1 — one table, keyed by release**, a row per numbered step: the release it was last exercised at, or
  **`never`**, and an in-tree locator. **Revised 2026-12-23: a row that names a release must cite evidence
  inside that release's own record.** Without that rule a row reading `0.48.0` beside a locator into
  `releases/0.48.0.md` resolves and the gate is green while that record says *0 assets* — i.e. the gate
  would not catch the case that produced the RFC. **Criteria 7 and 8 are that rule, shown both ways.**
- **D2 — locators are only the kinds a gate resolves offline**, and each through the definition that already
  exists: **the path half through `citation.rs`** (RFC-0.33-004 D4, E-052 — *"what a citation in a document
  may look like"*, already shared by `standards-mapping` and `evidence`), **an errata id through
  `errata::parse_summary_rows`**. Only the heading half is new work. **No network, no phrase matching.**
- **D3 — the population is derived**, so adding a step adds an unanswered row and the subcheck is **red until
  it is answered**. `exit_criteria`'s shape; read it before you start.
- **D4 — no fixed-string predicate anywhere in this line.** See §2.
- **D5 — forward only, with a written floor.** Nothing is reconstructed for past cuts beyond what records
  already say, and released records are not rewritten.
- **D6 — the `run-verified` tag stops asserting what nothing reads.** The owner accepted the recommended
  path: **remove the tag from every block no instrument runs.** See §3.

## §2 The trap this line is most likely to fall into

**The obvious remedy is a grep, and it is forbidden by D4.** A predicate over *"is exercised"*, *"will be"*
or any phrase list would be a fresh instance of **E-014** — *instruments deciding by fixed-string match* —
**inside the line that cites E-014 as its own family.** The mechanism is derivation and resolution only.
Criterion 4 is a grep of your code proving you did not do this.

Two more, both measured in this project already:

- **Do not add a third resolver.** D2 was revised on 2026-12-22 for exactly this: as first written it named
  its locator kinds and named no module, which would have given the tree a third answer to *"what may a
  citation look like"*. Use `citation.rs` and `errata::parse_summary_rows`; add nothing beside them.
- **Do not type the step list.** D3's whole point. The ids in §0.1 are the regression case.

## §3 D6, and what "removing the tag" means

**16 blocks carry `run-verified`. Nothing has ever read it.** It is RFC-v0.10-006's truth-bond, and
RFC-v0.15-004's criterion 5 says those blocks *"pass `cargo xtask docs build`"* — **that command does not
exist**; there is no `docs` subcommand anywhere in the dispatch, no workflow names the tag, and the only
Rust source containing the string is a test fixture in `toolchain_declarations.rs`.

The owner accepted D6's recommended path: **strip the tag from every block no instrument runs**, so that no
document asserts a verification nobody performs. The alternative — building the runner — was rejected
because executing these blocks means `mdbook build` and `cargo test` inside Gate 12.

Three things this must respect:

1. **Step 7 of the checklist keeps its tag**, and that is correct: its command was run on 2026-12-23 and
   produced its documented output exactly (`Result   : PASS — zero OPEN cells`). Removing the tag is for
   blocks nothing verifies, not for every block.
2. **If removing a tag leaves a block whose documented output is wrong, say so — do not quietly delete the
   expected-output comment.** A wrong expectation is a finding, not noise.
3. **State which of D6's two paths was taken and the counts before and after** — criterion 9.

*If you conclude the tag should be kept and the runner built after all, that is an argument to make in the
review, not a thing to implement; the owner ruled on the recommendation and may overrule it again.*

## §4 What this closes, and what the cut needs from you

**No erratum.** This RFC resolves no register entry and files none.

**But it still blocks the tag.** It declares `**Ships in:** 0.56`, so step 7 of the cut promotes it, and
`rfc promote` refuses an RFC becoming `Implemented` from 0.45 on that carries no `**Evidence:**` line in its
**header block** (the lines before the first `## ` heading — a field in the body is not read). **Adding that
line is yours**, citing the subcheck module and the named tests your work adds. `test:` is the weakest kind;
prefer `file:` plus named `test:` citations — this line is host-testable and needs no QEMU evidence.

## §5 Review

Hand back through a review request as usual. Expect criterion 7 — the reconstructed `0.48.0` row shown RED —
to be read first, because a criterion that only asserts the corrected answer would not show the gate works;
and expect your derivation to be run against the real checklist's sixteen step ids, not only fixtures.
