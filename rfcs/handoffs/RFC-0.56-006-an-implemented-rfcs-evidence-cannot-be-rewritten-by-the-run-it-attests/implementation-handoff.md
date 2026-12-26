# Developer Handoff — RFC-0.56-006

**Governing RFC:** [RFC-0.56-006](../../done/RFC-0.56-006-an-implemented-rfcs-evidence-cannot-be-rewritten-by-the-run-it-attests.md)
**Milestone:** 0.56
**Status:** inherited from the governing RFC (Implemented, 0.56.0)
**Audience:** implementation model

| | |
|---|---|
| **Line** | the sixth of milestone 0.56. With RFC-0.57-003 it is one of the two still open, and **both block the 0.56.0 tag** |
| **Yours** | **stage 2 only** — D3 (the refusal at the status transition) and D5 (the refusal in `done/`), plus their tests |
| **Not yours — the architect's, and done before you start** | **stage 1, the migration**: promoting the ten profiles' logs, repointing the 33 citations, and the 14 amendments to released RFCs. Promotion is a deliberate act with no path from `test-all` (RFC-0.27-004), and amending a released document is governance. **Do not promote a log and do not edit anything in `rfcs/done/`** |
| **Not yours** | `rfcs/ERRATA.md` — E-170's status moves in the register's Summary table, and that is the architect's |
| **Not yours, and not anyone's** | making a promoted log *honest*. The `evidence` subcheck checks structure and ancestry, not truth, and `tests/evidence/README.md` says so. Do not add a check that claims otherwise |

## §0 The one sentence this line exists for

**D1: an `Implemented` RFC's evidence must not be rewritable by the run it attests.**

Today it is. A `marker:` citation resolves by exact full-line match against
`tests/qemu/artifacts/<profile>/expected-markers.txt` — a tracked **derived** artefact that `test-all`
rewrites in place. So any line that legitimately changes what a tier prints falsifies every citation naming
it, **including citations in released RFCs**, and the only repair is to edit a released document. That has
already happened once, to RFC-0.55-001, and it is why E-170 exists.

**The rule you are implementing already exists in prose and is enforced by nothing.** RFC-0.56-002 D6 says
*"a marker citation of an RFC that is or becomes `Implemented` resolves against a promoted log, not a live
marker file."* `Citation::Marker`'s resolution arm consults no status at all. Your job is to make the
instrument ask the question the rule already answers.

## §1 Where the work is

- **D3 — `rfc_evidence::promotion_problems`.** Documented as *"what `rfc promote` asks of an RFC about to
  become `Implemented` in `done/`"*. It already refuses: on 2026-12-23 it refused RFC-0.57-003 for a missing
  `**Evidence:**` line. Add the question it does not ask — any `marker:` citation is a refusal — and print,
  per offending citation, the exact command that fixes it:
  `cargo xtask evidence promote --rfc <id> --name <profile> --run-dir <dir> --instrumented <none|description>`.
- **D5 — the resolution path.** After stage 1, a `marker:` citation in a `done/` RFC that is `Implemented*`
  is a failure. D3 stops one being created at the transition; D5 stops one being reintroduced by a hand
  edit. Both, or neither works.

**No new subcheck.** The count stays at **37** (criterion 9). If you find yourself adding one, re-read D7 —
a third mechanism for this fact is the **E-030**/**E-037** shape and the RFC rejects it by name.

### Updated 2026-12-23, after stage 1: all of stage 2 is yours, and nothing is blocked

Stage 1 is complete. **Every `marker:` citation in the tree is gone — `rfc-evidence` reads `marker:` 0,
`evidence:` 49** — so there is nothing left for D5 to redden and you can take D3, D5 and criterion 12
together. Read *"Stage 1, as executed"* and *"The two stragglers, settled"* in the RFC before you begin.

Two things from that history matter to your work:

- **`expected-markers.txt` holds more than console lines** — bare fragments, `[exactly 1x]` counts,
  `[absent: …]`. A `marker:` citation only ever established that *a string is listed among a tier's
  expectations*. Two citations were therefore moved onto the console line the run printed, with their **text
  changed**; both RFCs carry an Amendment 2 explaining it.
- **Do not reintroduce a count into the citation grammar.** It was recommended, then withdrawn: the
  once-marker assertion is declared in the profile TOML and enforced on **every run** by `qemu_run.rs`
  (`count_boots` / `judge_once`), so a count against a frozen log could never fail and would assert a
  guarantee while checking nothing. If a test seems to want one, re-read W-1 in the RFC.

## §2 The thing to get right, and the thing not to break

**`Accepted` RFCs keep `marker:`, and that is not a loophole.** D2's reason: an RFC that has not shipped
cites a tier output *about to change by definition*, and there is no durable log to cite yet. So the status
is the whole discriminator, and **criterion 7 tests exactly that boundary** — the same citation must be RED
in a `done/`+`Implemented` RFC and GREEN in an `accepted/` one. Write that test first; it is the design's
check on your implementation.

**Status is read, not guessed.** Use the project's existing status vocabulary rather than a substring match
on the line — `Implemented-with-Errata` is also `Implemented*` for this purpose, and a fixed-string match is
the **E-014** shape this project has already paid for.

## §3 What the evidence must show

Read the RFC's acceptance criteria; yours are **1, 2, 7, 9, 10 and 12**.

**Criterion 12 was added on 2026-12-23, after stage 1, and it is a third piece of work — read F-3 in the RFC
first.** The migration made one thing silent that used to be loud: nothing ties a promoted log to a profile
the tree still has. The `evidence` subcheck's orphan test is one-directional (it catches an evidence file no
document cites, not a citation naming a profile that is gone), and provenance's `profile` field is checked
for presence only. So a deleted or renamed profile leaves a released RFC's citation resolving forever against
a frozen log. **A citation naming a profile the tree does not have must be RED**, shown by deleting a profile
in a fixture; and all 47 real `evidence:` citations must be shown to name live profiles, by the binary. The
profile set is already derived by `qemu-records` — **read it from there, do not build a second list** (that
would be the E-030/E-037 shape this RFC rejects in D7).

Three notes on the rest:

- **Criterion 1 must be RED by name, per citation** — each offending citation named, not just "this RFC has
  marker citations", and the `evidence promote` command printed for each. Shown on a constructed RFC, and
  shown **not** to fire for an `Accepted` RFC carrying the same citation.
- **Criterion 2 is the population, from the binary.** State the `marker:`-in-`Implemented` count as
  `rfc-evidence` reports it, before and after your change; the after-figure is **0**. The architect's parse
  of the tree reads **33 across 14 RFCs** while the instrument's by-kind tally reads **40**, and that
  7-citation gap was **not reconciled** — explain it or show it does not exist. **Do not copy either number
  into code or into a test as a constant**; that is the E-125 shape and this RFC refuses it in criterion 2's
  own wording.
- **Criterion 10 wants test counts before and after,** by the same command, and the new cases named.

## §4 What closes when this lands, and what does not

**E-170 closes**, but on the condition this RFC restates, not the one its 2026-12-08 bullet stated — that
bullet was too narrow and the entry carries a dated note of 2026-12-23 saying so. Closing needs criterion 2's
count at **0** and D3 and D5 both in place. The register move is the architect's.

**The 0.56.0 tag is held until this and RFC-0.57-003 both land.** Gate 7 refuses a tag while any erratum is
`OPEN`, and that is why this RFC ships in 0.56 rather than the 0.57 line it would naturally have belonged to.

## §5 Review

Hand back through a review request as usual. Expect the `Accepted`/`Implemented` boundary (§2) and the
per-citation redness of criterion 1 to be read first, and expect the real tree — not only fixtures — to be
run against your change.
