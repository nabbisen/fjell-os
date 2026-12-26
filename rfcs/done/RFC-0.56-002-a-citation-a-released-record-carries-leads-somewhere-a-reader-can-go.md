# RFC-0.56-002: A citation a released record carries leads somewhere a reader can go

**Status:** Implemented (0.56.0) — accepted 2026-12-08
**Milestone:** 0.56
**Ships in:** 0.56
**Written:** 2026-12-07, in the 0.55 line, at `3f968f5`
**Author:** architect
**Errata:** **E-170** is tracked by this RFC from 2026-12-08 (Amendment 1, D6). Its register status stays
OPEN and the register's Summary table is where it moves.
**Evidence:** file:tools/fjell-consistency-check/src/cut_review.rs, file:crates/fjell-tools/src/run_info.rs, test:tools/fjell-consistency-check/src/cut_review.rs::a_record_naming_a_path_the_tree_lacks_with_no_stated_reason_fails_and_names_the_path, test:tools/fjell-consistency-check/src/cut_review.rs::the_floor_for_carrying_and_the_floor_for_resolving_are_different_and_ordered, test:tools/fjell-consistency-check/src/release_records_gate.rs::a_path_resolves_in_the_published_tree_and_an_ignored_file_that_exists_does_not, test:tools/fjell-consistency-check/src/release_records_gate.rs::published_in_asks_git_and_does_not_guess_when_git_cannot_answer, test:crates/fjell-tools/src/evidence.rs::promotion_refuses_a_run_directory_with_no_run_info_and_promotes_the_same_one_with_it, test:crates/fjell-tools/src/evidence.rs::the_command_the_report_prints_has_the_tools_shape_and_cannot_assert_an_answer_nobody_chose

**Context, not a claim.** **E-026** — *no QEMU evidence this project cites has ever been committed with
the document citing it* — is the **same class**: found 2026-08 and settled by RFC-0.27-004, it has
reappeared twice in the release machinery since. This line may warrant its own filing; **whether it is
filed, and at what status, is the owner's.** The architect does not file an erratum against a field the
architect introduced one day earlier without the owner seeing the finding first.

`0.55.0` introduced `**Cut review:**` so that a release record names who reviewed its cut. The field works
and the check is honest about its limits. The **record** is not yet: the one new provenance field in the
project's most carefully written document names a file that does not exist in the tree the record is
published in, and the trust report does the same thing one artefact over.

## What is true now, measured

Read at the file on 2026-12-07 at `3f968f5`, before this document was written.

1. **The field's value is checked for shape and never resolved.**
   `tools/fjell-consistency-check/src/cut_review.rs`: `FLOOR = "0.55.0"` (`:43`), `FIELD = "**Cut
   review:**"` (`:46`). Its module doc says so itself (`:33-36`): it *"checks that a record **names a
   reviewer**, never that the review found anything"*, it *"**cannot verify that the named party is
   independent**"*, and *"it cannot read the path, which is normally under the ignored `.git-exclude/` and
   so absent from a fresh clone"*. **The instrument is not the defect. It is the only honest party here.**
2. **The published value names a path outside the published tree.** `releases/0.55.0.md:11` is
   `**Cut review:** .git-exclude/reviewed/review-record-0.55.0-candidate.md`. `.gitignore:63` is
   `/.git-exclude/` — the whole directory, under the comment `# Custom` at `:62`.
3. **So nothing distinguishes a real citation from a typo.** Both pass. A reader who follows the path
   finds nothing; a reader who cannot follow it has been shown something shaped exactly like evidence.
4. **The cited record holds nothing that needs to be private.** 151 lines. Its header names the reviewer,
   the date, the two reviewed commits, the producer, the review request and the verdict; its body is a
   table of claims, each with the command or the file that settled it. The project already publishes this
   kind of material: `releases/0.55.0.md` carries a section headed *What the architect got wrong, and who
   caught it*.
5. **It is outside the tree by inheritance, not by a recorded decision.** `.git-exclude/` holds the role
   source and the review requests — working material belonging to a party — and review records were put
   beside them. No document in the tree states a reason for review records specifically; the cycle
   document and the handoff describe the field's *shape* (`v0-release-cycle.md:801`,
   `release-handoff.md:454`) and never say the target is unpublishable.
6. **The review it names happened in the tree, and the record already cites it reachably.**
   `releases/0.55.0.md:15-16` names the candidate `067a26a`, the review `d342a97`, the corrections
   `1abf437` and the acceptance `7fa43fb` — four citations any reader can resolve with `git show`. **The
   field names the one artefact of the five that a reader cannot open.**
7. **The reviewer who wrote it said so at the time.** The cited record's own header: *"the path
   `releases/0.55.0.md` will carry is one a reader of the published tree cannot open; the record should
   say so in a sentence beside the field, since the field itself admits nothing but a path."* That sentence
   was not written into the record. **That omission is the architect's, at this cut.**
8. **The second instance, in a tracked and published file.** `releases/trust-report.txt:91` reads `Latest
   full test-all run: 20261206-152218` and `:92` gives that run's coverage. The run is a directory under
   `tests/runs/`, gitignored at `.gitignore:57` — whose own comment reads *"tests/evidence/ is the place a
   run's output is kept deliberately (RFC-0.27-004); tests/runs/ is not, and never was."* Line `:97` then
   reads `QEMU smoke   : see last test-all run for live verdicts` — an instruction to open something the
   tree does not contain.
9. **This class has been found, named and closed once already.** **E-026**, CLOSED by RFC-0.27-004, which
   created `tests/evidence/` — *"the one place in this project's tree where a QEMU serial log is
   deliberately committed — because a document cited it, not because a run happened to produce it"* — and
   `cargo xtask evidence promote`, *"a deliberate act with required arguments… no code path from
   `test-all` or `release-rehearsal` that populates this directory as a side effect"*
   (`tests/evidence/README.md`). **The precedent and a working tool shape both exist**; fifteen files are
   published that way today.
10. **Cut reviews are a small, separable population.** `.git-exclude/reviewed/` holds **186** files,
    almost all reviews of *implementation* work within a line. Those about a cut are **seventeen**: fifteen
    files for the twelve cuts `0.30.0`–`0.41.0` (`0.40.0` and `0.41.0` each carry an extra round), one
    `0.50-pre-cut`, and this cut's candidate record. `v1-limitations.md:1281` already records the
    `0.30.0`–`0.41.0` / `0.42.0`–`0.54.0` split.

## Why this fails the project's design bar

*APIs and UI/UX for users not to be confused or misunderstand.* A bare path in a provenance block is a
citation; a reader is entitled to read it as one. The field was introduced to make the state of a cut
**legible**, and in its first exercise it is legible only to the two people who already know the answer.
That is the failure mode the field exists to prevent, one level up.

And the long-run clause: the honest alternative is cheap *now* — twelve historical records, one per cut,
and a review whose content is already of a kind this project publishes. It gets more expensive every cut
that adds a record pointing somewhere a reader cannot go.

## The decisions

**D1 — The rule, one sentence, two instances.** *A provenance citation in a released document resolves in
the tree that document is published in — or the document states, in the same place, that it does not and
why.* Everything below is that rule applied.

**D2 — Cut review records are published in the tree.** They move to `releases/reviews/<version>-<round>.md`
(the round names the candidate, corrections or acceptance pass, as this cut's three rounds did) and are
committed at the cut, by the reviewer, in the cut's own commits. **Role instructions and review *requests*
stay in `.git-exclude/`**: a request is working material addressed to a party, a cut review is evidence
about a release. The other ~169 files, reviews of work within a line, are unaffected and stay where they are.

*Recommended, and the owner's to overrule.* Two alternatives were weighed. **(a) A digest instead of a
path**: the field carries the review's SHA-256, so a typo cannot pass and the cited text cannot be edited
after the fact. It is strictly better than today and still leaves the reader unable to read the review —
verifiable by the owner alone. **(b) Say it plainly and change nothing else**: the record states that cut
reviews are private and the field is an internal pointer. Honest, and it keeps a workaround in the
architecture by writing it down, which this project's bar rejects. D2 removes the defect at its cause; if
the owner rules that cut reviews stay private, **(b) is the correct fallback and D3 still applies**.

**D3 — `cut-review` resolves the value, and reports rather than guesses.** When the path is in the tree, the
check resolves it and says so. When the value names a path the tree does not contain, the check does **not**
fail for absence — it requires the record to carry a stated reason beside the field, and **fails the record
that carries none**. A clean clone then passes because the citation resolves, not because nothing looked.

**D4 — `releases/trust-report.txt` §6 cites what it publishes.** The summary of the run §6 names is
promoted into the tree at the cut, in RFC-0.27-004's shape — a deliberate act, a provenance file beside it,
no automatic path from `test-all` — so the figures §6 prints can be recomputed by a reader. The
`see last test-all run for live verdicts` line either prints the verdicts or says they are not published.
This is also what makes RFC-0.56-001's D4 comparison checkable from outside.

**D5 — Forward only, and nothing released is rewritten.** `0.55.0` is published; it is not edited and its
field is not retargeted. The floor for D2–D4 is `0.56.0`. Whether the twelve historical cut reviews are
published as history is a separate question and **not** part of this line.

## What this does not do, so a green is not over-read

* **It does not make a review independent.** `cut_review.rs:34` already says the check cannot verify that,
  and publishing the review does not change it. What publication buys is that a reader can judge whether
  the review *did anything* — which is the thing `0.42.0`–`0.54.0` could not be judged on.
* **It does not publish `tests/runs/`.** 370 summaries, and the gitignore's stated reason stands. D4
  promotes the one run a release cites, exactly as `tests/evidence/` promotes the one log a document cites.
* **It does not stop a cutter inventing a path.** D3 makes an unresolvable path cost a written reason; it
  is not a proof, for the same reason `none` is priced rather than forbidden (RFC-0.55-005 D-R3).

## Acceptance criteria

1. The `0.56.0` record's `**Cut review:**` value resolves **in the clean clone of §1 step 16** — the file
   opened in that clone, and the opening recorded as item 9's evidence.
2. A record whose field names a path absent from the tree and carries no stated reason **fails**
   `cut-review`, demonstrated against a constructed record, with the failure text quoted.
3. A record whose field names such a path *and* carries the stated reason passes, and the PASS line says
   which of the two cases it saw.
4. `cargo xtask consistency-check --all` green, and the clean clone green — with the control that the
   pass is now *resolution*, not *shape*, shown by test 2 failing where today's check passes.
5. §6's cited run summary is in the tree, parses, and its figures equal the line §6 prints.
6. `0.55.0.md` is unchanged.

---

## Amendment 1 — 2026-12-08, at the owner's instruction to verify the 0.56 schedule against the design bar: D6, and what D1 did not see

*Appended and dated. D1-D5 are unchanged and nothing accepted on 2026-12-08 is withdrawn or narrowed. This
amendment adds **D6**, which applies decisions the project has already taken; it is the architect's and the
owner may overrule it.*

**A1-1. D1 was written without its largest instance in view.** D1's rule is *"a provenance citation in a
released document resolves in the published tree, or the document says in the same place that it does not
and why."* It was written about `.git-exclude` paths — a citation a reader cannot reach. **E-170**, filed
2026-12-08, is the same rule's other failure: a citation a reader *can* reach that has stopped being true.
RFC-0.55-001 cited a `boot-control` marker at `(generation 1)`; RFC-0.55-003's per-boot write-backs made the
tier print `(generation 3)`, and a released document's evidence became false through no fault of its own.

**A1-2. The project decided this at 0.27 and the instrument added at 0.45 did not honour the decision.**
`tests/evidence/README.md`: *"The one place in this project's tree where a QEMU serial log is deliberately
committed — **because a document cited it**, not because a run happened to produce it … 
`tests/qemu/artifacts/<profile>/serial.log` is overwritten by the next run of that profile."* **RFC-0.27-004**
built `cargo xtask evidence promote` for exactly this. Measured at `e6ed7ef`: promoted logs exist for **six**
RFCs, all from 0.27 and 0.28 and **none since**; **no `**Evidence:**` field cites `tests/evidence/`**; and
`rfc-evidence` resolves **49** `marker:` citations against the overwritable file. Two mechanisms for one
purpose, with the gate reading the fragile one, for eleven milestones.

**D6 — A marker citation of an RFC that is or becomes `Implemented` resolves against a promoted log, not a
live marker file.** `Accepted` RFCs may keep citing `tests/qemu/artifacts/<profile>/expected-markers.txt`,
which is about to change by definition; an RFC the cut is about to mark `Implemented` cites a log under
`tests/evidence/<rfc-id>/` that `evidence promote` committed with its provenance. **The citation keeps its
line.** A bare `file:` citation to a log would assert only that the file is non-empty — weaker than the
marker it replaced — so the kind carries both the immutable target and the line, in the shape
`evidence:<rfc-id>/<name>:<line>`, or `marker:` taught to resolve that way once an RFC is promoted. The
promotion is the cut's deliberate act, as RFC-0.27-004 requires, with no path to it from `test-all`.

**What D6 does not do.** It does not rewrite `0.55.0` (D5 still holds), does not retire the `marker:` kind
for `Accepted` RFCs, and does not promote the historical 49 citations — those are named by E-170 and are
not this line's to sweep. It does repoint RFC-0.55-001's and RFC-0.55-003's boot-control citations, because
those are the two this milestone's own work falsified and mitigated.

**Acceptance, in addition to the five above.** A mutation that rewrites a live `expected-markers.txt` line
leaves a promoted citation resolving — and the same mutation is still RED for an `Accepted` RFC citing the
live file, so the distinction is shown and not asserted.

---

## Amendment 2 — 2026-12-22, at the owner's instruction to verify the open items against the design bar: this RFC never named the module that already answers its title

*Appended and dated. D1-D6 are unchanged and nothing is withdrawn or narrowed. This amendment names a
constraint on the implementation; it is the architect's and the owner may overrule it.*

**A2-1. There is already one definition of what a citation in a document may look like, and this RFC does
not mention it.** `tools/fjell-consistency-check/src/citation.rs` was written for **RFC-0.33-004 D4**
(**E-052**) and its own documentation states its purpose: *"Two subchecks, each its own instrument, share
this one small function rather than each carrying a copy of the rule."* `standards-mapping` and `evidence`
resolve through it today. Measured 2026-12-22, **on the text above this amendment**: this RFC — titled *a
citation a released record carries leads somewhere a reader can go* — carried **zero** mentions of
`citation.rs`, `citation::`, `E-052` or RFC-0.33-004, and RFC-0.56-004 carried none either, while its D2
defined locator kinds of its own. (This amendment is itself the first mention, so the figure is of the text
it was taken from and not of the file as it now stands.)

**A2-2. The milestone was on course to hold three resolvers for one question.** `citation.rs` answers *does
this path exist on disk*. D3's published-tree rule needs a stricter answer — a `.gitignore`d file exists on
disk and is not in the published tree — and `published_in` answers it by asking git. Those two are a genuine
strengthening and not a duplicate, **but nothing reconciles them**: a `standards-mapping` citation to an
ignored path still passes the weaker test. Add RFC-0.56-004's D2 vocabulary and the count is three. The 0.56
schedule document raised this family risk on 2026-12-08 — *"solving it in three vehicles across two
milestones is what E-030 and E-037 warn against"* — and left it as a note for the owner instead of resolving
it, which is the defect this amendment corrects.

**A2-3. The constraint on this line's implementation.** D1, D3 and D6 resolve a citation **through
`citation.rs`**, extending that module where a new kind is needed, and the published-tree test becomes part
of what it offers rather than a second resolver beside it — so the stricter answer is available to every
subcheck that resolves a citation, not only to the one that asked for it. No new module parses a citation,
and the handoff for this line states which function each decision calls. RFC-0.56-004's D2 was revised the
same day to name the same module.

**A2-4. What this amendment does not claim.** It does not say the two existing resolvers disagree today on
any live citation; that was not measured, and a sweep for an ignored path cited by `standards-mapping` is
the implementation's first task, not this amendment's. It settles which module the work extends, which is
all a handoff needs to stop a third from appearing.
