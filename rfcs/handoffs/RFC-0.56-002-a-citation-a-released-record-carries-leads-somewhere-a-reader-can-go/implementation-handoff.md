# Developer Handoff — RFC-0.56-002

**Governing RFC:** [RFC-0.56-002](../../accepted/RFC-0.56-002-a-citation-a-released-record-carries-leads-somewhere-a-reader-can-go.md)
**Milestone:** 0.56
**Status:** inherited from the governing RFC (Accepted, 0.56)
**Audience:** implementation model

| | |
|---|---|
| **Line** | 2 of 4 in milestone 0.56 |
| **Depends on** | **line 1, RFC-0.56-001, accepted and pushed at `06576c8`.** Its `run_summary.rs` is the one definition of a summary; D4 below publishes what it writes |
| **Not yours** | the twelve historical cut reviews (D5); `releases/0.55.0.md` (acceptance 6); the 49 historical marker citations E-170 names (D6 says so explicitly); `releases/trust-report.txt`'s committed contents; closing E-170 |
| **Not yours, and not anyone's yet** | whether cut reviews stay private — D2 is *recommended and the owner's to overrule*. **Build D2 as written.** If the owner rules otherwise the fallback is the RFC's option (b) and **D3 still applies**, so D3 is load-bearing either way. That is why it is stage 1 |

## §0 What makes this line different

The other three 0.56 lines change instruments. **This one changes what a release *publishes*, and part of
it executes at a cut, which you do not run.** Keep that boundary visible:

- **You build the mechanism.** The resolution check, the directory the records will live in, the
  provenance a run records, the promotion path, the new citation kind.
- **The architect performs the acts at the cut.** Committing the review records (D2), promoting the run
  summary (D4), promoting the boot-control logs (D6) for the records of *that* cut.
- **Acceptance criterion 1 — the value resolving in the clean clone of §1 step 16 — is a cut step.** You
  cannot satisfy it. Demonstrate the mechanism on a constructed record and say that criterion 1 is the
  cut's. Do not simulate a clean clone and call it criterion 1.

## §0.1 Figures, re-measured at `06576c8` before this was written

The RFC measured at `3f968f5` on 2026-12-07. Five days and line 1 have landed since. Re-measured today:

| RFC's figure | At the tip |
|---|---|
| `cut_review.rs` `FLOOR = "0.55.0"` at `:43`, `FIELD` at `:46` | **both unchanged** |
| `releases/0.55.0.md:11` carries the `.git-exclude/` path | unchanged |
| `.gitignore:63` `/.git-exclude/`, `:57` `tests/runs/` | unchanged |
| the cited record is 151 lines | unchanged |
| `.git-exclude/reviewed/` holds 186 files, **17** about a cut | **189** files, still **17** about a cut (three line reviews added this milestone) |
| `tests/evidence/` publishes fifteen files | **15 files**, six RFC directories |
| `trust-report.txt:91` names the run, `:97` says *see last test-all run* | **the committed file still reads exactly that.** The *new* generator also still emits the `:97` line verbatim (now at `:99`) — **line 1 did not touch D4's target** |
| 370 summaries under `tests/runs` | **392** (384 pre-schema, 8 schema-1). The RFC's point is unaffected |

## §0.2 Traps

**1. There are two floors, and merging them falsifies a published record.** `cut_review.rs:43`'s
`FLOOR = "0.55.0"` governs *carrying* the field. **D5 sets the floor for *resolution* at `0.56.0`.** If you
require resolution from `0.55.0`, then `releases/0.55.0.md:11` — a `.git-exclude/` path — fails, and
acceptance 6 says that record is unchanged. **Name both constants, and write a test that the published
`0.55.0` record still passes.** This is the trap most likely to look like a simplification.

**2. D4 cannot be built as written today, and line 1's implementer found why before you.** Their review
request §6.1 flagged that the summary records no commit. It is worse than a gap: `evidence promote` takes
`--run-dir <tests/qemu/artifacts/<profile>/runs/<id>>` and reads that directory's **`run-info.txt`**, where
*"a missing field is a refusal to promote, not a guess"* (`evidence.rs:22`). A `tests/runs/<id>/` directory
**has no `run-info.txt`** — only `qemu_run.rs:873` writes one. **So the promotion tool would refuse the
very thing D4 promotes.** Hence stage 3 below.

**Ruling, from line 1's review: reuse `qemu_run.rs:873`'s shape, and carry the dirty bit.** That file
records `run_id`, `profile`, **`commit_sha`**, **`tree_dirty_at_run_time`**, `emulator`, `command`. **A
commit sha without `tree_dirty_at_run_time` is false precision** — a clean-looking sha for a tree that was
not that sha. Do not invent a second provenance shape beside the existing one.

**3. Line 1's reader refuses a summary found under another directory's name.** Its §5.3 decision, which I
upheld: *"If RFC-0.56-002 publishes summaries under other paths, it must not read them through `read_run`
unchanged."* So when D4 publishes the summary somewhere that is not `tests/runs/<run>/`, reading it back
through `read_run` **will refuse it, correctly**. Decide this deliberately and say which you chose:
preserve the run's name in the published location, or give the published copy its own reader that checks
identity against the provenance file. **Do not weaken `read_run` to make a path resolve.** That check is
what closed the copied-directory case.

**4. `releases/trust-report.txt` is not yours to regenerate, and no gate will tell you.** I verified it: the
two subchecks that mention the file use it as a *test fixture* (`errata_tracking.rs:868`) and as the
header's toolchain observation (`toolchain.rs:5`). **Nothing compares the committed report to the
generator's output.** So neither leaving it stale nor regenerating it turns a gate red — the discipline is
entirely procedural. Change the generator; leave the artefact. The cut regenerates it, after a `test-all`
on the new writer.

**5. D3 must not become a check that passes on evidence it supplies itself.** *"Reports rather than
guesses"* is one sentence away from a check that prints what it found and calls that a pass. The property
is held by **acceptance 2**: a constructed record naming an absent path with no stated reason **fails**,
with the failure text quoted. Build that record first and watch it fail, then make the real one pass.
Acceptance 4 wants the control explicit — test 2 fails where today's check passes.

**6. D6's new kind must not be weaker than what it replaces.** The RFC says it outright: a bare `file:`
citation asserts only that a file is non-empty, *"weaker than the marker it replaced"*. So
`evidence:<rfc-id>/<name>:<line>` resolves by **exact full-line match**, exactly as `marker:` does today —
no prefix form, no substring. If you instead teach `marker:` to resolve against a promoted log once an RFC
is `Implemented`, the full-line rule is unchanged and you must show which of the two paths a citation took.

**7. E-170 is OPEN, this line is its remedy, and this line does not close it.** D6 *"does not promote the
historical 49 citations — those are named by E-170 and are not this line's to sweep."* **Do not edit the
register, the limitations page or `crates/fjell-os/README.md`.** Closing an erratum moves three figures
together and that is a cut-time act by the architect. If you believe a register edit is required, say so in
the review request instead of making it.

## §0.3 Settled, do not re-litigate

- **D2 as written**, with records at `releases/reviews/<version>-<round>.md`. Review *requests* and role
  instructions stay in `.git-exclude/`: a request is working material addressed to a party, a cut review is
  evidence about a release.
- **`tests/runs/` is not published.** D4 promotes the one run a release cites, as `tests/evidence/`
  promotes the one log a document cites. The gitignore's stated reason stands.
- **`none` stays priced, not forbidden** (RFC-0.55-005 D-R3). D3 makes an unresolvable path cost a written
  reason; it is not a proof and is not meant to be.
- **Publication does not make a review independent.** `cut_review.rs:34` already says the check cannot
  verify that. Do not add a check that claims to.

## §1 Order

Run the host tiers (`cargo xtask test-all --no-qemu`) between stages. One full `test-all` is bought for the
tip; stage 5 additionally needs one `boot-control` QEMU run.

1. **D3, and the two floors.** `cut-review` resolves the value; the PASS line says which of the two cases
   it saw (acceptance 3); a record with an absent path and no reason fails (acceptance 2); the published
   `0.55.0` record still passes under the carrying floor.
2. **D2's mechanism.** `releases/reviews/<version>-<round>.md` is a location D3 resolves. **Move no
   existing record.** Demonstrate with a constructed `0.56.0` record, not by relocating the 0.55.0 one.
3. **Provenance for a `test-all` run.** `tests/runs/<id>/run-info.txt`, in `qemu_run.rs:873`'s shape,
   `commit_sha` and `tree_dirty_at_run_time` included, written by `test_all.rs`. One definition of that
   shape, two writers — not a copy.
4. **D4.** The summary is promoted in RFC-0.27-004's shape with its provenance file; §6 cites the promoted
   copy; the `see last test-all run for live verdicts` line either prints the verdicts or says they are not
   published. Resolve trap 3 here and state the choice.
5. **D6.** The citation kind, then repoint **RFC-0.55-001's and RFC-0.55-003's** boot-control citations —
   the two this milestone falsified and mitigated. Needs one `qemu-run --profile boot-control` and an
   `evidence promote`, which is a deliberate act you may perform for these two.

## §2 Required demonstrations, each with a control

| # | Show | Control |
|---|---|---|
| 1 | a record whose field names an absent path with no stated reason **fails** `cut-review`, failure text quoted | the **same record with the reason added passes**, and the PASS line names which case it saw |
| 2 | the pass is now resolution, not shape | **today's check passes the very record test 1 fails** — run the pre-line binary from git and quote it |
| 3 | `releases/0.55.0.md` still passes | mutate its field to a typo'd `.git-exclude/` path: still passes the *carrying* floor, because resolution's floor is `0.56.0` — and a `0.56.0` record with the same value fails |
| 4 | the promoted summary parses with `serde_json` **and** with Python's `json`, and its figures equal the line §6 prints | mutate one figure in the promoted copy: §6's line and the file disagree, and that is detected |
| 5 | promotion **refuses** a run directory with no `run-info.txt` | a directory with one is promoted |
| 6 | a mutation rewriting a live `expected-markers.txt` line leaves a **promoted** citation resolving | the same mutation is **still RED** for an `Accepted` RFC citing the live file |

## §3 Prohibited

- Editing `releases/0.55.0.md`, any released record, or `releases/trust-report.txt`'s contents.
- Editing `rfcs/ERRATA.md`, `docs/src/releasing/v1-limitations.md` or `crates/fjell-os/README.md`.
- Moving any existing file out of `.git-exclude/`.
- Weakening `read_run`'s identity check, or `rfc-evidence`'s full-line marker match.
- Merging the two floors into one constant.
- A text scan of a source file as a guard — line 1 removed one for cause (E-014's shape). Hold properties
  with behaviour.

## §4 Required evidence in the review request

1. `consistency-check --all`, `cargo fmt --all --check`, `test-all` (full, at the tip), `test-all
   --no-qemu`, `repro-check --skip-build`, `abi-snapshot --verify`.
2. The six demonstrations with their controls, as transcripts.
3. A mutation table: a named RED test per row, **and GREEN rows reported as GREEN.** Line 1 reported two
   and that is why its table is worth reading.
4. Which of trap 3's two options you chose for the published summary's identity, and why.
5. What you consider still open — line 1's §6 section is the model.
6. **Anything in this handoff you found to be wrong.** Line 1's implementer corrected a figure of mine that
   I had measured with the very instrument the line was commissioned to replace. Say so plainly if it
   happens again.

## §5 When done

Write `.git-exclude/review-requests/review-request-0.56-002.md`, hand the owner that one path, and do not
push. The review is the gate on the shared branch.
