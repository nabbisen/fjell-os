# Developer Handoff — RFC-0.56-002

**Governing RFC:** [RFC-0.56-002](../../done/RFC-0.56-002-a-citation-a-released-record-carries-leads-somewhere-a-reader-can-go.md)
**Milestone:** 0.56
**Status:** inherited from the governing RFC (Implemented, 0.56.0)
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

---

## Round 2 — 2026-12-12, after reviewing `92517ff..f07cdef`

**Verdict: ACCEPTED with two corrections.** Record:
`.git-exclude/reviewed/review-record-0.56-002.md`. The design is right and three of the four things you
flagged as unsaid in the handoff were my omissions, not yours — §1.2 above all. Two corrections follow;
C3-C5 in the record are mine and you should not touch them.

### R2-1 — Resolution must not answer "published" on a `.gitignore` line it cannot read

Your §1.2 is the best finding in this line. It is not carried all the way. `ignored_by`
(`cut_review.rs:277`) skips any line containing `*`, `?` or `[`, and any negation, then answers *not
ignored*, which `published_in` turns into *published*.

I ran it with a control. `.gitignore` line `releases/reviews/*-draft.md`, path
`releases/reviews/0.56.0-draft.md` — a glob under the very directory D2 creates:

* `ignored_by` → **false**, the path is reported **published** (probe test compiled into the crate; it passed);
* `git check-ignore -v` on the same line and path → **`.gitignore:1:releases/reviews/*-draft.md`**, git
  ignores it, it is absent from every clone.

**One `.gitignore` line and the defect this line exists to remove is back, green.** You named the
direction yourself (*"the false-resolve direction"*), which is why this is a correction and not a
disagreement.

**And the stated reason for avoiding git is wrong.** `cut_review.rs:271` says *"no subcheck shells out to
git except `evidence`"*. `security_advisories.rs:113` runs `git tag --list`, and `evidence` runs `git
merge-base --is-ancestor` — so **the suite already requires a git tree**. There is no portability argument
to protect. `doc_links.rs:16` records this project already being burned by a hand-rolled "verified
equivalent to `git ls-files`".

**Either remedy is acceptable.** (a) Decide it with `git check-ignore` — authoritative, one subprocess, all
of gitignore's semantics, and the subset and its prose note both go away. (b) Keep the subset and make it
**refuse to decide**: when a line it cannot read exists, report that it cannot answer and fail the record.
What must not survive is a silent guess in the false-resolve direction. **Show the failure case above
going the other way**, with `git check-ignore` as the control.

### R2-2 — `tree_dirty_at_run_time` joins the required-provenance list; backfill the seven

Your §5.5 leaves `REQUIRED_PROVENANCE_FIELDS` unextended because the pre-existing files would fail. **The
project decided this exact question one field earlier, and the decision is written in the file you
edited** (`tools/fjell-consistency-check/src/evidence.rs:56-61`):

> RFC-0.30-003 R2: `toolchain` added. All seven files that existed before this field were backfilled with
> an honest `unknown (predates this field; not recoverable)` value (D2 — a guessed real version would be a
> worse record than admitting it cannot be recovered), so the field is **required unconditionally rather
> than exempting pre-existing files — one rule, no legacy carve-out for the checker to special-case.**

Measured: 7 sidecars lack the field, 3 carry it. `PREDATES` (`crates/fjell-tools/src/evidence.rs:128`)
already holds the honest string and `evidence promote` already emits it. Add the field to the list and
write `tree_dirty_at_run_time = unknown (predates this field; not recoverable)` into the seven.

As it stands the tool writes a field no gate requires, so a later promotion path that omits it passes —
while §5.6 refuses a run-info without the dirty bit for *summaries*. Resolve the asymmetry in favour of
the stricter side.

### R2-3 — §6 tells the cut operator to run a command that does not work

`trust_report.rs:715` prints, as the operator's instruction when nothing is published:

```
cargo xtask evidence promote --summary --run-dir tests/runs/<run>
```

I ran it verbatim at the tip:

```
$ cargo xtask evidence promote --summary --run-dir tests/runs/20261212-134534
[xtask] evidence promote: --rfc <id> is required
```

**The artefact built to make a citation resolvable instructs its reader to run a command that fails**, and
`trust_report.rs:1641` is a test asserting the message contains that command — so the broken instruction is
held in place by a test. This is the owner's *"APIs and UI/UX for users not to be confused or
misunderstand"* clause, which decides reviews here.

**The incompleteness is a symptom, not the defect.** `trust_report.rs:601` documents the destination as
`tests/evidence/<rfc-id>/<name>.summary.json`, and a release's `test-all` summary **evidences a release,
not an RFC** — there is no honest id to print, which is why the printed command has none. `--rfc 0.56.0`
would be a false label in a flag named `--rfc`.

**Ruling: give the promoted run summary a location that does not require an RFC id**, and have §6 print the
complete command for it. The `evidence` subcheck already asks only that a file be cited by a tracked
document, and `releases/trust-report.txt` is tracked, so a release-keyed directory is not an orphan. **If
you think the minimum fix is better — keep `--rfc`/`--name` and print them in the message — argue it in the
request rather than choosing silently; what must not ship is a printed command that errors.** Either way,
run the printed command verbatim and paste the result.

### R2-4 — Ratified, do not revisit

§5.1 (the `**Cut review not in this tree:**` form, including failing when the path resolves), §5.3 (trap
3's second option; `read_run` unchanged), §5.4 (a new kind, `marker:` taught nothing), §5.8 (the
self-comparison in `--verify` — correct, and the verdict actually rests on report-vs-file, not on it),
§5.9. Your reading of D6 as exactly four citations is right, and **my "one `qemu-run`" was wrong: three
profiles.**

### R2-5 — Required evidence for round 2

The R2-1 failure case going the other way with `git check-ignore` as the control; the seven backfilled
sidecars with `evidence` green; `consistency-check --all`, `fmt`, `test-all --no-qemu`,
`repro-check --skip-build`. **No new full `test-all` and no new QEMU run** — neither correction touches a
tier, a prebuilt or a promoted log, and the machine-cost policy applies. Say so rather than running them.

---

## Round 3 — 2026-12-14, after reviewing `c42e77a..e7cd373`

**Verdict: ACCEPTED. All three corrections land.** Record:
`.git-exclude/reviewed/review-record-0.56-002-round-2.md`. I re-ran my own C1 failure case against the new
code and mutated it twice — both RED by name — ran the C2 control, and ran the whole cut sequence end to
end from §6's printed instruction through `--verify --require-published`. **C3's ruling contained a false
premise of mine and you caught it**: `repo_markdown` collects `"md"` only, so the trust report was not a
citing document and the summary would have been an orphan. Your fix is right.

**One correction remains, and it is small.**

### R3-1 — the printed command pre-answers `--instrumented`, which the README forbids on the same page

`tests/evidence/README.md:20-22` says, unchanged:

> there is **no default source, no default `--instrumented` answer**, and no code path from `test-all` or
> `release-rehearsal` that populates this directory as a side effect

`tests/evidence/README.md:36`, which you added in `0cceae9`, and §6's printed instruction both now say
`--instrumented none`. **The page states both things**, and `:51` — *"Read the `instrumented` field in the
provenance sidecar before trusting"* — is why it matters: a cutter who pastes the line asserts "none"
without having decided it.

**Your defence is partly good and I checked it.** For a `test-all` summary, instrumentation would usually
imply a dirty tree, and `tree_dirty_at_run_time` is required and recorded. But **nothing enforces that
correlation**, and instrumentation that was committed runs on a clean tree. The default rests on a
convention the tool does not check.

**Two acceptable remedies. Choose one and say which; the contradiction is what cannot stand.**

1. **Do not pre-answer it.** Print a placeholder the tool refuses, so pasting produces a message naming the
   decision instead of a sidecar asserting a fact nobody chose. You already refuse `--rfc` for a summary
   with a clear message — the same shape, and it keeps "the printed command is the accepted command" as a
   statement about *shape*.
2. **Pre-answer it and make the correlation an invariant the tool checks** — refuse `--instrumented none`
   for a summary whose `run-info.txt` records a dirty tree — then narrow the README sentence to state the
   rule you actually enforce. **This is the stronger answer**, and the one more in keeping with what the
   rest of this line did: it turns a convention into something checked.

Either way, `tests/evidence/README.md` must stop saying both things, and the test that holds the printed
command equal to the accepted command must still hold under the choice you make.

### R3-2 — required evidence

The remedy with its control (a paste that cannot assert an unchosen answer, or a dirty-tree summary
refused), the README reading one way, `consistency-check --all`, `fmt`, `test-all --no-qemu`,
`repro-check --skip-build`. **No full `test-all` and no QEMU run** — nothing touches a tier, a prebuilt or
a promoted log.

### R3-3 — C6 is done, and the cut procedure now points at your printed command

`docs/src/releasing/v0-release-cycle.md` carries the three cut steps in order — run the command §6 prints,
regenerate, then `trust-report --verify --require-published`. **The procedure deliberately does not repeat
the promote command**, because the generator and the tool already share one definition of it and a test
holds them equal; a copy in a procedure document would be a third place to go stale. It also records that
`evidence` is red between steps 1 and 2 by design, so a cutter does not revert step 1.

---

## Round 4 — 2026-12-14: the line is complete

**Verdict: ACCEPTED, no corrections. RFC-0.56-002 is implemented.** Record:
`.git-exclude/reviewed/review-record-0.56-002-round-3.md`.

Verified at `7625149`: the printed instruction pasted verbatim is refused by name, exits 1 and writes
nothing; the same line with the answer replaced promotes and records `instrumented = none`;
`git grep "instrumented none"` over `crates tools docs` and the README finds nothing left; the README reads
one way. My own precise regression — leave the refusal intact and have `promote_summary_command` print
`none` — fails **exactly one test, by name**, so the guard is targeted rather than incidental.

**You chose the remedy I did not recommend, and you were right.** Option 2 closes only half the convention,
leaves the half I had myself named (committed instrumentation runs clean) as a pre-supplied `none` nobody
checks, and forces the README into "no default, except `none` for clean summaries". **And option 2's check
would have been wrong, not merely partial:** a dirty tree does not imply instrumentation — an uncommitted
document edit makes a tree dirty — so `instrumented = none` beside `tree_dirty_at_run_time = true` is an
ordinary honest combination, and refusing it would produce false refusals in a provenance gate. **Do not
build the dirty-tree refusal, now or later.** The question is closed, not deferred.

The shell-metacharacter point is yours and it is the right call: `<none|description>` pasted into a shell
is a redirect and a pipe, and the cutter would meet the shell's error rather than the message naming the
decision.

**Your last item was a defect in my document and you were right not to edit it.**
`docs/src/releasing/v0-release-cycle.md` said a command copied from the report "is one the tool accepts",
which your fix made false, and gave no instruction to replace the placeholder. Corrected: step 1 now says
the generator and the tool share one definition of the command's **shape**, that the placeholder must be
replaced, and that pasting it unchanged is refused by name and promotes nothing — with the reason, so it
reads as design.

**Nothing further is asked of you on this line.** It is not cut, tagged or promoted to `Implemented`;
`rfc promote` does that at the cut.
