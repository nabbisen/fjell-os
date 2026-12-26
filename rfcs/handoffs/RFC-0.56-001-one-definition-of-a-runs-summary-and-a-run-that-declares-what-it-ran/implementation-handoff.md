# Developer Handoff — RFC-0.56-001

**Governing RFC:** [RFC-0.56-001](../../done/RFC-0.56-001-one-definition-of-a-runs-summary-and-a-run-that-declares-what-it-ran.md)
**Milestone:** 0.56
**Status:** inherited from the governing RFC (Implemented, 0.56.0)
**Audience:** implementation model

---

## This is the milestone's entry point — everything else is reachable from here

0.56 is four lines. **This is line 1 and it is yours.** The order was authorised by the owner on 2026-12-08.

| | Line | Yours? |
|---|---|---|
| 1 | **RFC-0.56-001** — one definition of a run's summary | **Yes. This document.** |
| 2 | RFC-0.56-002 — a citation leads somewhere a reader can go (D1–D6) | Not yet. Depends on this line: its **D4** publishes the summary **this** line defines |
| 3 | RFC-0.56-003 Item A — a record held to its own evidence list | Not yet |
| 4 | RFC-0.56-003 Item B — the Pages remedy | Not yet, and gated on a ruling that is the owner's |

**Do not touch lines 2–4's subjects.** In particular: do not promote anything into `tests/evidence/`, do not
edit `releases/trust-report.txt` (see trap 6), and do not touch `.github/workflows/`.

RFC-0.55-003 shipped before you and is done; its handoff is a sibling directory and is not your business.

## 0. What makes this line different

**Nothing you write here runs on the target.** This is `fjell-tools`, host-only, `publish = false`
(`crates/fjell-tools/Cargo.toml:7`). There is no kernel, no capability, no ABI surface, no new service and no
QEMU profile in this line. That makes it the cheapest line of the milestone **and the most dangerous in one
specific way**: you are rebuilding the instrument that decides whether a release's test evidence is real. A
mistake here does not crash a node; it makes a gate say yes when it should say no.

**You are repairing a measuring instrument, so you cannot measure your way out of a mistake with it.** Every
demonstration in §2 must come from something other than the thing you changed.

## 0.1 Figures re-measured at the tip — use these, not the RFC's

The RFC's "What is true now" was measured on 2026-12-07 at `3f968f5`. Two new tiers have shipped since
(RFC-0.55-003's interruption profiles), so some figures moved. **Re-measured at `eed97e0` by the architect:**

| RFC said | At the tip |
|---|---|
| `format_summary_json` at `test_all.rs:639`, private, one production call site `:348` | **unchanged at `:639`**, still no `pub` |
| `format_summary_json_is_valid_array` at `test_all.rs:741` | **`:742`** |
| row-shape judgement at `trust_report.rs:418` | **`:416`** |
| the four substring reads at `trust_report.rs:420, :423, :425, :427` | **unchanged** |
| `coverage_of_summary` doc at `:396` | fn at **`:406`** |
| `planned_tier_count` at `test_all.rs:80-88` | **`:85`**, `pub`, and it returns **48** (6 fixed + 4 smoke + 38 negatives) |
| `serde_json 1.0.150` at `Cargo.lock:1886` | **`:1889`**, same version |
| 370 summaries, 260 accepted, 110 refused; 254 of 260 under 46 rows; 6 at 46 | **383 summaries, 261 accepted, 122 refused; 260 of the 261 accepted carry fewer than 48 rows and exactly 1 carries 48.** Commonest accepted shape is 33 rows (82 of them) |

**That last row is the whole case for this line, and it got worse, not better.** At 46 tiers, 6 of 260
accepted summaries were complete. At 48 tiers, **one**. The rule the reader applies today accepts 261 run
summaries as coverage-complete and 260 of them are not.

`planned_tier_count` has exactly two callers, `test_all.rs:315` and `:805`. **`trust_report.rs` calls it
zero times** — the oracle is `pub`, in the same crate, and the reader does not ask it.

## 0.2 The six things most likely to go wrong

1. **A validity test that still does not validate.** The test being replaced (`:742`) asserts the text starts
   with `[`, ends with `]`, and contains `"passed":true`. **It passes on output that is not JSON.** D7 says
   the replacement parses. If your new test checks a longer list of substrings, you have rebuilt the defect
   with more steps. The mutation in §2.1 must be RED.
2. **A parser with a substring fallback is not a parser.** If `coverage_of_summary` parses and, on a parse
   error, falls back to `contains()` or returns `None` silently, every one of today's 383 legacy summaries
   takes the fallback and nothing has changed. **A parse failure is a named refusal** that says which file
   and why.
3. **The tautology is easy to rebuild.** Today's guarantee — *"`Some` only for a run in which every tier its
   own summary defines was gated"* — is satisfied by construction, because a summary defines exactly the rows
   it carries. If your comparison is between the summary's rows and a count **the summary also supplied**, it
   is the same tautology in a new shape. **The planned set must come from somewhere the summary did not
   supply it**, and D3/D4 are explicit that the comparison is against the tier set, with the reader saying
   which comparison it made.
4. **Do not re-derive the tier set.** `planned_tier_count` exists and is the oracle. A second derivation is a
   second definition of the same fact, which is what **E-030** and **E-037** warn against. Call it.
5. **Legacy summaries must be refused *by name*, not grandfathered and not silently dropped.** D8 is forward
   only: a summary with no schema version is **never** full evidence. 383 of them exist and they are
   gitignored (`.gitignore:57`, `tests/runs/`), so you cannot migrate them and must not try.
6. **`releases/trust-report.txt` is tracked, and it is a release artefact.** `git ls-files` confirms it, and
   **four** modules read or write it, two of them `consistency-check` subchecks (`errata_tracking.rs`,
   `toolchain.rs`). If your change alters what the report prints, **do not commit the regenerated file.**
   Revert it mid-line and let the cut regenerate it; a release artefact is committed at the cut, not in the
   middle of a line. If a gate goes red because the committed report disagrees with the new reader, say so in
   the review request and leave it red rather than regenerating to make it green.

## 0.3 Settled — do not re-open

- **D2: `serde_json`, not a hand-written escape table.** It is already in `Cargo.lock` (`:1889`) and this
  crate is host-only and unpublished. The published-crates-have-no-dependencies statement
  (`v1-limitations.md:1151`) is about **published** crates and a gate checks it before printing it, so this
  does not touch it. Do not argue for hand-rolled escaping on dependency grounds.
- **D6: an unknown schema version is refused by name**, not ignored and not best-effort parsed.
- **D8: forward only.** No migration of existing run directories.
- The `{:?}` bug (item 5 of the RFC: `format!("{:?}", "tier\u{1f}label")` is not JSON) is **latent, not
  live** — every current tier id and label is ASCII-printable. Fix it by construction via D1/D2; you do not
  need to hunt for a live occurrence, and you must not claim one.

## 1. Order

Four stages. Stop at each and run the host tiers; the full `test-all` is owed once, at the tip (§4).

1. **The type and the serializer** (D1, D2). One declared type for the serialized form, one serializer,
   `serde_json`. Delete the `format!`/`{:?}` row construction. The third copy of the shape in the reader's
   tests (`trust_report.rs:711` onward builds rows by hand) comes to the one type too — three places knowing
   one format is the defect, so leaving the test copy is leaving a third of it.
2. **The parser** (D1, D6). One parser, used by the reader. Schema version refused by name. No fallback.
3. **The declaration and the comparison** (D3, D4, D5). The summary records the planned tier set at write
   time; the reader compares sets, says which comparison it made, and names stale evidence as stale.
4. **The tests that mean what they say** (D7). `format_summary_json_is_valid_array` is replaced by a test
   that parses. Keep a test that fails on the `\u{1f}` case.

## 2. Required demonstrations — each with its control

A green is not evidence that the instrument improved; these are.

**2.1 The validity test actually validates.** Make the serializer emit a label containing `\u{1f}`. The new
test is **RED**. *Control:* the old assertions (starts with `[`, ends with `]`, contains `"passed":true`) all
still hold on that same output — show that, so it is visible that the old test could not have caught it.

**2.2 The reader refuses what it cannot parse.** Hand it a truncated summary and a summary with an unknown
schema version. Two **named** refusals, two different messages. *Control:* a well-formed current-schema
summary is accepted by the same code path.

**2.3 The tautology is gone.** Build a summary that is internally consistent — every row gated, no skip rows
— but covers **18** tiers. Today's rule accepts it (this is not hypothetical: 10 such summaries are in
`tests/runs` right now). The new reader must **refuse** it, and say that 18 ≠ 48. *Control:* a 48-row summary
of the same shape is accepted.

**2.4 The oracle is called, not copied.** Mutate `FIXED_TIER_IDS` or `SMOKE_PROFILES` by one entry. The
reader's verdict must move, which shows it is reading the derivation and not a number of its own.

**2.5 Stale evidence is named.** A summary whose declared planned set does not match the tier set at read
time is reported as stale, by name, and is not full evidence.

## 3. Prohibited

- No change to `.github/workflows/`, `releases/` (see trap 6), `tests/evidence/`, any RFC, the register, the
  CHANGELOG, `v1-limitations.md`, or the readiness record. If you believe one of those needs a change, say so
  in the review request and leave it alone.
- No push, tag or cut. **You cannot finish a cut** and that is deliberate: steps 13–15 read the CI run of a
  *pushed* release commit and you may push only reviewed work.
- No new dependency beyond `serde`/`serde_json`, which are already in the lock.
- No migration, back-fill or rewrite of existing run directories.
- No second derivation of the tier set.
- Do not make a gate green by regenerating the artefact it reads.

## 4. Required evidence

- `cargo xtask consistency-check --all` — **PASS (37 subchecks)**, or a named FAIL you explain and leave.
- `cargo fmt --all --check` clean.
- `cargo xtask test-all` — **one full run, at the tip.** This line changes the runner itself, so a host-only
  argument does not cover it: the thing that produces the evidence is the thing you edited. Expect **48
  tiers**. Between stages run `test-all --no-qemu` only; QEMU was **99.8%** of the last full run's wall time
  (2688s of 2694s, measured at `tests/runs/20261207-225923/summary.txt`), and the machine-cost policy does not
  buy more than one.
- The five demonstrations of §2, each with its control, as transcripts in
  `.git-exclude/review-requests/review-request-0.56-001-evidence/`.
- A mutation table. **A compile error is `INVALID`, not `RED`** — that rule held for the last line and holds
  here. A row that comes back GREEN is information: report it and say what it shows.
- `repro-check --skip-build` — expected PASS and **unchanged**; no prebuilt should move in this line. If one
  moves, stop and say why before continuing.

## 5. Review request

One file, one entry point: `.git-exclude/review-requests/review-request-0.56-001.md`. Put every reference
inside it as a relative link. Name, explicitly:

- anything you decided that the architect may reverse, with your reasoning — the last line's §8 was the most
  useful part of its request;
- anything you left alone because it was not yours;
- every figure in §0.1 you found to have moved again, with what you measured.

**Report a correct refusal as a result.** A gate that refuses your work for a reason you can name is worth
more than a green you cannot explain. And if a figure in this handoff is wrong, say so and show the
measurement — the last line's implementer disproved a premise of the architect's review that way, and was
right to.
