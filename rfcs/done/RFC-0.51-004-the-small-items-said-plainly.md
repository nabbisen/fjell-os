# RFC-0.51-004: The small items said plainly — criterion 3 in the runner, a runner that says what it leaves out, the CI census, and a release record that carries its table

**Status:** Implemented (0.51.0) — accepted 2026-11-30
**Evidence:** file:tools/fjell-consistency-check/src/ci_census.rs, file:tools/fjell-consistency-check/src/exit_criteria.rs, file:crates/fjell-tools/src/release_rehearsal.rs, test:tools/fjell-consistency-check/src/exit_criteria.rs::the_criteria_are_the_cycle_documents_table_and_nothing_after_it
**Milestone:** 0.51
**Tracks.** Handoff small items **A** (E-139's remedy), **B** (the release record's exit-criteria table), **C** (`Scheduler`'s tests — RFC-0.51-001 D14), **D** (`DmaRevoke`, adoption as a rule — not 0.51).
**Errata:** **E-139** is item A's subject (its remedy). **Item B's erratum is the architect's and, at the time of writing, is not in the register** (`grep '^## E-140' rfcs/ERRATA.md` finds nothing; the handoff names it E-140). **The gate therefore does not cite it**: a check must not assert a register entry that is not there (the architect's own rule at the 0.50 pre-cut). The exemptions say what the gap is, and the one-line change to name the erratum is mine once the number exists.
**Touches.** A: `crates/fjell-tools/src/release_rehearsal.rs`; `docs/src/releasing/v0-release-cycle.md` (the runner column, the preamble, the census); `tools/fjell-consistency-check/src/{ci_census.rs, ci_census_gate.rs}`. B: `tools/fjell-consistency-check/src/{exit_criteria.rs, release_records_gate.rs}`. Both: `tools/fjell-consistency-check/src/{lib.rs, main.rs}`.
**Not in this RFC:** a back-fill of `0.49.0`'s or `0.50.0`'s record (released records are not rewritten); folding `ci-check` or `ci-arm64-check` into the runner (listed, with the reason, below); item D's definition and figure.

---

## A. Criterion 3 into the runner, a runner that says what it leaves out, and the census behind it

### What changed

* **Gate 13 — `cargo fmt --all --check`** (exit criterion 3), and **Gate 14 — `cd docs && mdbook build`** (`ci-docs`'s one command). Neither has a hand-copied command list, which is why these two and not `ci-check`: **`ci-check`'s `-p` list is hand-written in `ci.yml` and a second copy in the runner is exactly the shape Gate 1 once had** (the 0.45.0 cut: a gate that held its own copy of a command it claimed to share went red alone). Folding `ci-check` in therefore needs a *derived* list — a design change, listed below as an open item and not done. **A missing `mdbook` is a FAIL, not a skip**: a gate that silently does not run reads as a pass.
* **`COVERS`** — the one place that says which exit criteria the runner runs, written beside the gates. **A test holds it equal to the cycle document's *Runner* column in both directions** (a criterion the column says the runner runs and the code does not, or the reverse, fails; `partly` must agree). A second test requires **every gate `COVERS` names to be run through `run_gate`**.
* **The runner prints what it does not cover**, beside its matrix and **on both outcomes** (*"What this run covers"*): the criteria it ran, and **every criterion it did not, by number and name, derived from the cycle document at run time** — so a thirteenth criterion appears in the block with no edit to the runner (tested). If the document's table cannot be read the run **fails**: a runner that cannot say what it leaves out does not get to print a green line. Its closing line is now *"ALL MECHANICAL GATES PASS -- NOT THE CUT VERIFIED"*. The real runner's output at this stage:

```
  This runner ran 3 of the cycle's 12 exit criteria: 3 Formatting (by Gate 13 (…)); 4 Host tiers (PARTLY, by Gates 1, 2 and 3; NOT run: the host-bins, proptest and repro-check tiers (…)); 6 Mechanical gates (by this runner).
  It did NOT run, and a green matrix says nothing about: 1 Workspace resolves; 2 Build clean; 5 QEMU tiers; 7 CHANGELOG entry; 8 Docs match reality; 9 The release commit's CI runs read; 10 Toolchain currency; 11 Advisories read; 12 Action currency read.
```

* **The cycle document no longer types a count.** Its preamble said *"three of twelve"* — a figure a person typed, and (below) already wrong. It now states the rule and points at the derived output.

### What I found that the handoff did not say

**1. Criterion 4 is covered *partly*, not "in full" — the E-139 text over-claimed.** Its evidence is `cargo xtask test-all --no-qemu`, which runs **six** tiers (`test_all::FIXED_TIER_IDS`: `01-host-lib`, `01b-host-bins`, `02-proptest`, `03-unsafe-audit`, `03c-mmio-audit`, `03b-repro-check`). The runner's Gates 1, 2 and 3 run **three** of them (host-lib, unsafe-audit, mmio-audit). **The host-bins (1834 tests), proptest and repro-check tiers are not run by the runner.** That is the same shape as E-139 — a table reading as coverage — in the row *above* the one that bit. It is now stated per row (`partly`), printed by the runner, and a test pins the six against `FIXED_TIER_IDS` so the claim cannot drift when a tier is added. *Whether the runner should simply run `test-all --no-qemu` (a few minutes, and it would double-run the host-lib tier) is the architect's call; I did not widen it.*

**2. My own new files were `rustfmt`-red when I ran criterion 3.** `cargo fmt --all --check` exited 1 after I wrote `exit_criteria.rs` — **E-139's exact shape, in the first hour of the milestone that fixes it**, caught only because I ran the command by hand. This is the argument for Gate 13 in one observation, and I record it as such rather than as a footnote.

**3. A mutation of my own test was GREEN, and the cause is the milestone's lesson.** `every_gate_a_cover_names_is_run_by_the_runner` first accepted either `run_gate("N"` **or** the text `Gate N ` — and `COVERS`'s own `by: "Gate 13 (…)"` string, in the same non-test code the test scans, contains `Gate 13 `. Renaming the gate away left the test green. *The claim supplied its own evidence* (the three-instance lesson of RFC-0.50-004, now four). Fixed by accepting only `run_gate("N"`, and the mutation is RED by name.

### The census — every `ci.yml` job against the local set

**Method:** the 21 jobs under `jobs:` in `.github/workflows/ci.yml`, each classified in a table in the cycle document and **held equal to `ci.yml` by a new subcheck, `ci-census`**: a job added to `ci.yml` and not classified fails Gate 12, so *a gap between what CI runs and what a cut runs is a stated boundary and not a discovery at the next cut.* A `gate`/`tier` counterpart is **verified against the runners' sources** (a `Gate N` the runner defines, a tier id `test_all.rs` defines, or one of two group names); a counterpart the check does not recognise is a failure, so the vocabulary is extended by a deliberate edit. Classes: `gate` (3), `tier` (9), `by hand, local` (2), `can be local` (2), `criterion 9` (5).

| Class | Jobs |
|---|---|
| `gate` | `ci-format` (Gate 13), `ci-docs` (Gate 14), `ci-verus` (Gate 10) |
| `tier` | `ci-test-lib`, `ci-host-bins`, `ci-proptest`, `ci-unsafe-audit`, `ci-repro-check`, `ci-qemu-smoke`, `ci-qemu-v07`, `ci-negative-matrix`, `ci-qemu-negative` |
| `by hand, local` | `ci-cross-check`, `ci-cross-check-services` (`cargo xtask build`, criterion 2) |
| **`can be local`, not folded** | **`ci-check`** — a hand-written 22-crate `-p` list (three bare-metal crates checked for the host); a gate must *derive* it. **`ci-arm64-check`** — `aarch64-unknown-none` is **not installed** by `rust-toolchain.toml` (`targets` lists only `riscv64gc-unknown-none-elf`) |
| `criterion 9` (cannot run locally) | `ci-dependency-advisories` (network), `ci-pages` (publishes), `ci-fuzz-build`, `ci-fuzz-run`, `ci-miri` (nightly toolchain; the last two also minutes of budget) |

*Measured at this stage* (warm cache, so a lower bound on a cold one): the `ci-check` equivalent 0.4 s, `mdbook build` 0.3 s, `cargo fmt --check` 0.4 s. **The `can be local` jobs are listed by the check on every run** (*"2 CAN be local and are NOT: ci-check, ci-arm64-check"*) — **an open item, never a silent pass.**

### Evidence (A)

* **Red first:** `ci-census` against the tree *before* the cycle document had the section: `FAIL — the '### CI jobs' section was not found`. With the section in and an unclassified job added to the **real** `ci.yml`: `FAIL — ci.yml has the job 'ci-newjob' and the census does not classify it` (restored sha-exact).
* **The check found two flaws in itself the first time it ran on the real tree:** it treated explanatory backticked commands (`cargo fmt --all --check`) as counterpart claims, and it did not recognise Gates 10–12, which the runner prints inline rather than through `run_gate`. Both fixed (a span *claims* a counterpart only if it is a `Gate N`, a tier id or a group name; an inline gate is recognised by its printed `Gate N ` text) — **in the census check, where an inline gate's text is not self-supplying, unlike the `COVERS` test above**.
* **Mutations, each RED by a named test** (backups checked, restored sha-exact): `C1` a counterpart never looked up; `C2` an unclassified `ci.yml` job not reported; `C3` a ghost row not reported; `C4` an unknown class accepted; `R1` Gate 13 renamed away while still claimed; `R2` criterion 3 dropped from `COVERS`; `R3` criterion 4 claimed in full. **One `C4` attempt was a compile error and is INVALID**, recorded as such and redone in a form that compiles.
* **A process failure of mine, recorded:** my first mutation harness for `exit_criteria.rs` used a backup directory that did not exist, so the `cp` failed and **four mutations accumulated on one file** with no backup. Those results were invalid; I reversed each edit exactly, re-ran the tests to confirm the file was clean (9/9), and redid all four with a verified backup (`cmp` + `sha256sum`). The lesson is the existing one — *a backup is checked before the mutation, not after* — and I did not check.

---

## B. The release record carries its exit-criteria table

### What changed

* **`release-records` fails a record at or above a derived floor that does not carry one evidenced row per exit criterion.** (`exit_criteria.rs`, library + gate half; shown in the same PASS output as criterion 9's.)
* **No count is typed in the checker.** The criteria are the rows of the exit-criteria table in `v0-release-cycle.md` (the contiguous `| N |` rows after its `| # | Criterion |` header). **A test shows that a thirteenth criterion in the cycle document turns the gate red until a record carries thirteen rows**, and then moves the floor up to that record.
* **A record "carries the table"** when its `## Exit criteria` section has a row for every one of those numbers, each with a **non-empty evidence cell** (the third cell). *"With real command output for each row"* is the rule's own wording; **whether a cell is real output is not a machine's question and the PASS line says so** — it fails an empty cell, a lone dash, `n/a` and `TBD`.
* **The floor is derived**: the lowest-version record that carries the whole table — **`0.43.0`**. `0.40.0`–`0.42.0` carry eleven rows (criterion 12 did not exist); the records before them carry fewer or none. Below the floor a record is not asked.

### The census of the records, run, not quoted

All 30 records' `## Exit criteria` rows, extracted by the handoff's own script (verbatim) and then by the checker: `0.21.3`–`0.23.0` carry the heading and **no rows**; `0.24.0`–`0.28.0` rows 1–8; `0.29.0`/`0.30.0` rows {1,2,3,6,7,8}; `0.31.0` rows 1–10; `0.32.0`–`0.42.0` rows 1–11; **`0.43.0`–`0.48.0` rows 1–12**; **`0.49.0` and `0.50.0`: none**. The handoff's table is right, and the older shapes show why the floor is *derived from the current criteria* and not from the first record with any table.

### Evidence (B)

* **The red run — the item's evidence — captured before any exemption existed:** `release-records: FAIL` naming **exactly `0.49.0` and `0.50.0`** (*"its `## Exit criteria` section does not carry the whole table — missing or without evidence: criteria 1, 2, 3, … 12"*), and nothing else. The unit test `the_real_records_are_red_on_0_49_0_and_0_50_0_and_the_floor_is_0_43_0` holds the same on the real files and the real cycle document, with **no record below `0.49.0` red**.
* **The two named exemptions** (`0.49.0`, `0.50.0`) carry their reasons in the gate's source; **each goes stale — and the gate fails — the day its record carries the table**, and an exemption below the floor, for a missing record, or without a reason is red too. They name the gap and **do not cite an erratum** (see the header).
* **Mutations, each RED by a named test:** `E1` the evidence cell never checked; `E2` the criteria typed as `1..=12` (red by **three** tests, including the thirteenth-criterion one — which is the point of deriving them); `E3` a missing row never counted; `E4` a stale exemption not reported.
* **`0.50.0.md`'s claim, stated once more because it is the reason this item is not bookkeeping:** *"All twelve are met. The ones worth naming:"* followed by three — the project's word for twelve and the evidence for three, **one of the nine unshown not met** (E-139). The check cannot make a future record honest; it can make **an absent table visible at Gate 12**, which is the thing that was missing when two records dropped it unnoticed.

### What B does not do, and what the architect still owes it

It does not restore the table to `0.49.0`/`0.50.0` (forbidden), and **it does not write the next record's table** — *the format restored at this cut* is the architect's act at the cut, and the check will fail the cut's own record at Gate 12 until it is. That is the intended use: the first thing the check will ever judge going forward is `0.51.0.md`.

---

## C. `Scheduler`'s tests — folded into RFC-0.51-001 (D14)

Listed only to say where it went: `destroy` and a restart loop both drive `forget` and `choose_next`, so testing them is that line's safety case. Nothing is done here.

## D. `DmaRevoke`, and whether adoption becomes a rule — untouched, as the handoff says (*not 0.51*)

The handoff's own observation stands and I add one: **I did not reproduce its census either, and the reason it gives — that the definition must come first — is right.** Neither the request's *"nine wrappers"* nor the handoff's *"45 / 7 / 1"* should be quoted until the definition (*direct textual call* vs *reachable through another wrapper*; *wrapper* vs *syscall*; `neg-test` as non-production) is written down and run. RFC-0.50-003's census listed `sys_task_spawn_leased` as caller-less while `sys_task_spawn` calls it — **the definitional error the handoff names, in my own table**; it is corrected here by being named, and the figure should be re-derived under a definition before the item is scheduled.

---

## Reproduce

```
cargo run -q -p fjell-tools -- release-rehearsal 2>&1 | sed -n '/What this run covers/,$p'      # the coverage block, on a real run
cargo run -q -p fjell-consistency-check -- ci-census                                            # 21 jobs; "2 CAN be local and are NOT"
cargo run -q -p fjell-consistency-check -- release-records 2>&1 | /usr/bin/grep "exit criteria"
python3 -I -c "…the handoff's per-record row census, verbatim…"
/usr/bin/grep -n '^## E-140' rfcs/ERRATA.md                                                       # nothing: not filed
cargo fmt --all --check ; echo $?                                                                  # criterion 3, by hand, as the runner now does
```
