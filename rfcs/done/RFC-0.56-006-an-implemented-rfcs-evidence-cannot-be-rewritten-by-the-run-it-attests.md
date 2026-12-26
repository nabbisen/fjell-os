# RFC-0.56-006: An implemented RFC's evidence cannot be rewritten by the run that attests it

**Status:** Implemented (0.56.0) — accepted 2026-12-23
**Milestone:** 0.56
**Ships in:** 0.56
**Written:** 2026-12-23, in the 0.56 line, before the 0.56.0 cut, at `fb57a22`
**Author:** architect
**Evidence:** file:tools/fjell-consistency-check/src/rfc_evidence.rs, file:tools/fjell-consistency-check/src/qemu_records.rs, test:tools/fjell-consistency-check/src/rfc_evidence.rs::the_same_marker_citation_is_red_when_implemented_and_green_when_accepted, test:tools/fjell-consistency-check/src/rfc_evidence.rs::promotion_refuses_each_marker_citation_by_name_with_the_command_that_fixes_it, test:tools/fjell-consistency-check/src/rfc_evidence.rs::a_marker_reintroduced_into_a_released_rfc_turns_the_gate_red_and_an_accepted_one_does_not, test:tools/fjell-consistency-check/src/rfc_evidence.rs::a_citation_of_a_log_whose_profile_is_gone_is_red_naming_it, test:tools/fjell-consistency-check/src/rfc_evidence.rs::deleting_a_profile_turns_its_promoted_citation_red_through_the_real_world, test:tools/fjell-consistency-check/src/rfc_evidence.rs::every_evidence_citation_in_the_real_tree_names_a_live_profile
**Errata:** this RFC becomes the tracking RFC of **E-170**, re-tracked from **RFC-0.56-002** on 2026-12-23.
D6 of that RFC is unchanged and nothing it shipped is withdrawn: what moves here is the remainder D6
declined by name and E-170's own closing condition never asked for. The register's Summary table is where
the status moves, and it stays `OPEN` until the code lands.

**Why this ships in 0.56 and not 0.57.** Gate 7 refuses a tag while any erratum is `OPEN`. A remedy
scheduled for 0.57 would therefore mean `0.56.0` ships only after `0.57`, which is incoherent — so the
remedy for a tag-blocking erratum ships in the milestone whose tag it blocks, or the erratum is moved to
`ACCEPTED` and published as a deliberate v1.0 limitation. **The owner chose the former on 2026-12-23**, and
the 0.56.0 tag is held until this lands.

## What is true now, measured at `fb57a22`

1. **14 `Implemented` RFCs carry 33 `marker:` citations** that resolve against
   `tests/qemu/artifacts/<profile>/expected-markers.txt` — a tracked **derived** artefact that `test-all`
   rewrites in place (E-170). They are spread over ten profiles: `policy` (9), `mmio` (6), `capability` (5),
   `svc` (3), `health-fail` (3), `transport-order` (2), `task-lifecycle` (2), `store`, `net-absent`,
   `mmio-unmap` (1 each).
2. **`rfc-evidence` passes on every one of them**, because `Citation::Marker`'s resolution arm consults no
   status at all: it reads the live marker file and compares full lines. Nothing in the resolution path
   knows whether the citing RFC is `Accepted` or `Implemented`.
3. **RFC-0.56-002 D6 states the rule that would forbid this** — *"a marker citation of an RFC that is or
   becomes `Implemented` resolves against a promoted log, not a live marker file"* — **and no instrument
   reads it.** The mechanism D6 built (the `evidence:` kind) exists and is in use; the rule is prose.
4. **`rfc promote` already has the hook and does not ask this question.**
   `rfc_evidence::promotion_problems` is documented as *"what `rfc promote` asks of an RFC about to become
   `Implemented` in `done/`"*, and it refuses in practice — on 2026-12-23 it refused RFC-0.57-003 for a
   missing `**Evidence:**` line. It does not ask whether the citations are durable.
5. **Every one of the ten profiles can be promoted from a run already on disk.** Each has a newest run
   directory with `run-info.txt`, `tree_dirty_at_run_time = false`, commit `9975166`, which is an ancestor of
   `HEAD`. **No QEMU run is required by this RFC.**
6. **The class has struck once already and was repaired by hand.** RFC-0.55-001's
   `marker:boot-control:…(generation 1)` citation stopped resolving at `e35d67a` when RFC-0.55-003's
   per-boot write-backs changed what the tier prints. The repair was an edit to a **released** document
   (Amendment 3), which is what E-170 was filed about.

**One figure is deliberately not asserted.** The count above is the architect's parse — 33 across 14 RFCs,
reproduced under two split rules including the instrument's own (comma split, surrounding backticks
stripped). `rfc-evidence`'s by-kind tally reads **40**, and the 7-citation difference was **not
reconciled**. The implementation takes its population from the instrument, not from this document:
acceptance criterion 2 requires the figure to be produced by the binary and the gap explained or shown not
to exist. A count typed into a document and trusted is the **E-125** shape, and this RFC will not commit one.

## Why this fails the project's design bar

**Two mechanisms for one purpose, with the gate reading the fragile one.** That is E-170's own sentence, and
it is the **E-030**/**E-037** shape the project has warned about since 0.29. `marker:` and `evidence:` answer
one question — *where does a reader go to see that this ran?* — and the kind the gate resolves for released
RFCs is the one a routine test run overwrites.

**A rule stated in an accepted RFC and enforced by nothing is not a remedy.** D6 is correct and was accepted;
the 33 citations do not know it exists. The project's standing diagnostic applies: ask what mechanism stops
this recurring, and if the answer is "the rule says so", there is no design.

**The two documents hand the remainder to each other.** D6 says the historical citations *"are named by
E-170 and are not this line's to sweep."* E-170's closing condition names only the boot-control work and the
mutation. Both can be satisfied in full while nobody ever sweeps them — and the register would then read
`CLOSED` over drift that is live in 14 released documents. That loop was found on 2026-12-23, when the
boot-control half was completed and the entry was deliberately **not** closed.

**And the user-surface half of the bar.** The `**Evidence:**` field is the one line a reader trusts without
checking — it is the project's answer to *"show me this ran."* A citation that names a file the next
`test-all` rewrites claims a permanence it does not have. That is an API that misleads precisely the
careful reader, which this project treats as a defect and not polish.

## The decisions

**D1 — the criterion: an `Implemented` RFC's evidence must not be rewritable by the run it attests.** Every
clause below is justified by that sentence and nothing else. It is written into the module documentation as
the rule the refusal serves, so the rule and the instrument cannot drift apart again — which is the whole
subject of this RFC.

**D2 — `marker:` is legal only for an RFC that is not yet `Implemented`.** An `Accepted` RFC keeps it, for
D6's reason, restated here and not re-decided: the tier output such an RFC cites is *about to change by
definition*, and forcing a promoted log before the work lands would promote a log of the wrong build. The
kind is not retired from the grammar; it is retired from a status.

**D3 — the refusal lives at the status transition, in `promotion_problems`.** An RFC about to become
`Implemented` that carries a `marker:` citation is **refused by `rfc promote`**, with each offending
citation named and the exact `cargo xtask evidence promote --rfc <id> --name <profile> --run-dir <dir>
--instrumented <none|description>` command printed for it. This is the one moment the fact changes, the gate
already runs there, and it cannot be spelled around: there is no path to `Implemented` that does not pass
through it. No new subcheck is added.

**D4 — the migration precedes the tightening, and the order is load-bearing.** D5 reddens every unmigrated
citation the day it ships. Applied before the migration it would turn **14 released RFCs** red at once, and
the pressure would be to loosen the rule rather than finish the work. Stage 1 is the migration; stage 2 is
D3 and D5. A single commit containing both is a refusal to sequence, not an efficiency.

**D5 — after the migration, `rfc-evidence` refuses a `marker:` citation in a `done/` RFC that is
`Implemented*`.** D3 stops a new one being created at the transition; D5 stops one being reintroduced by a
hand edit afterwards. Both are needed and neither is sufficient: D3 alone leaves the file editable, D5 alone
would let `rfc promote` create exactly what the next run of the gate refuses.

**D6 — the migration's form.** For each of the ten profiles: promote the run **already on disk**, never
re-manufacture one — `tests/evidence/README.md` calls re-producing a lost log a forgery, and none of these
is lost. Before a citation moves, the cited line is verified present as an **exact full line** of the
promoted log. The cited text does not change: only the file a reader opens. Each released RFC whose header
changes carries an **amendment** recording what moved, what it read before, and why — the form
RFC-0.55-001's Amendment 5 established on 2026-12-23.

*Clarified 2026-12-23, before stage 1 was executed, because D6 as first written said "for each of the ten
profiles" and the unit is not a profile.* **A citation names `evidence:<rfc-id>/<name>`, so a promoted log
lives under the id of the RFC that cites it.** The unit of promotion is therefore the **(RFC, profile)
pair**, and there are **18** of them over the 10 runs — `policy` is cited by four RFCs, `mmio` by three. So
stage 1 promotes 18 logs from 10 runs, and one run's bytes are committed more than once. **Measured:
3,342,279 bytes (3,263 KiB) in total, against 1,879,913 for one copy of each run.** This is accepted, for
the reason in D7's fourth entry.

**D7 — considered and rejected, each with its reason.**

- **A subcheck that compares the live marker file against the promoted log.** Rejected: it adds a third
  mechanism to police a fact that should have one, which is what E-030 and E-037 exist to warn against, and
  it still leaves the fragile citation resolving.
- **Retiring `marker:` from the grammar entirely.** Rejected: it breaks D2's reason. An `Accepted` RFC has
  no durable log to cite yet, and forcing one would promote a log of a build that is about to change.
- **A waiver list naming the 33.** Rejected: a hand-written list of exemptions goes stale and names items
  rather than stating a rule — the shape RFC-0.56-003 Item A already found and the project already pays for
  elsewhere.
- **Teaching `marker:` to resolve against a promoted log once an RFC is `Implemented`** (D6's own alternative
  phrasing). Rejected: it makes one spelling mean two targets depending on a status the reader must look up,
  which fails the bar's second half. A citation should say where it points.
- **Keying promoted logs by run instead of by RFC**, so one run's log is committed once and cited by every
  RFC that needs it — the shape `tests/evidence/test-all/<run-id>.summary.json` already uses, and for the
  stated reason that a run summary *"evidences a release, so it is keyed by kind, not RFC id."* The same
  argument reaches a tier's serial log. **Rejected for this line, and the reason is not the byte count.**
  It is a redesign of a layout that shipped at 0.27 (RFC-0.27-004), is documented in
  `tests/evidence/README.md`, and was reaffirmed by RFC-0.56-002 D6 five days ago; it changes the citation
  spelling, so it would have to land *before* the migration, inverting this RFC's stages and holding the
  0.56.0 tag open longer for an improvement that fixes no defect. **The duplication it would remove cannot
  drift** — every copy is immutable, byte-identical and provenance-stamped, so it is not the **E-114** shape,
  which is about two copies that can disagree. The duplicated bytes buy a citation that names the file it
  reads with no indirection, which is the clearer surface for a reader. *Recorded here rather than left
  implicit: if the owner prefers the run-keyed layout, it is a clean separate line and this RFC's migration
  is what it would rewrite.*

  *Corrected 2026-12-23, after stage 1, on two counts.* **First, the byte figures above were the wrong
  measure.** Copies of one run's log are **byte-identical**, so git stores them as **one blob**: the 35
  promoted logs in the tree resolve to **26 distinct blobs** (`git hash-object`, measured — the four
  `policy.log` copies all hash to `003ec0f5`). The ~1.46 MB "duplication" is a working-tree figure and costs
  the repository essentially nothing, so it should never have been offered as a reason either way.
  **Second, and worse, one of the reasons given was the wrong *kind* of reason.** "Holding the 0.56.0 tag
  open longer" is a decision made on immediate cost, which this project's design bar excludes in as many
  words. The rejection stands, but it stands on **one** ground only: a citation that names the file it reads,
  with no indirection, is the clearer surface for a reader, and that is the half of the bar about not
  misleading. If the run-keyed layout is adopted later, the tag date must not be an argument against it.

## What this does not do, so a green is not over-read

- **It does not rewrite a released claim.** Every cited line stays byte-identical; only the file it is read
  from changes. A reader checking what an RFC showed at its release reads the same words.
- **It does not make a promoted log honest.** `tests/evidence/README.md` says so already: the `evidence`
  subcheck verifies structure and ancestry, not truth, and a hand-edited provenance claiming a real ancestor
  would pass. This RFC moves citations onto immutable bytes; it does not verify what those bytes mean.
- **It does not close E-026's class** — that no QEMU evidence was committed with the document citing it. It
  reduces the surface, and E-026's own history (settled once, returned twice) is the reason this one is
  enforced at a gate rather than stated as a rule.
- **It does not retire `marker:` for `Accepted` RFCs,** and does not touch the `evidence` subcheck, the
  promotion tool, or `expected-markers.txt` as a test artefact. The marker files remain what they are: the
  tier's own expectations, rewritten by the tier.
- **It does not judge whether a cited line is the right line to cite.** That was never machine-checkable and
  is not made so here.

## Acceptance criteria

1. **The refusal is shown, RED by name.** `rfc promote` refuses an RFC about to become `Implemented` that
   carries a `marker:` citation, naming **each** offending citation and printing the `evidence promote`
   command for it. Shown on a constructed RFC, and shown **not** to fire for an `Accepted` RFC carrying the
   same citation. A compile error is `INVALID`, not RED.
2. **The population comes from the binary, not from this document.** State the `marker:`-in-`Implemented`
   count as the instrument reports it, before and after. The after-figure is **0**. *(The 33-vs-40 gap this
   criterion was written to chase was* **reconciled on 2026-12-23** *— see "Stage 1, as executed" below. The
   criterion stands as written, and the reason it was right to write it is that the document's figure was the
   wrong one.)*
3. **The ten profiles are promoted from runs already on disk**, each `provenance.txt` naming a commit that
   is an ancestor of `HEAD` with `tree_dirty_at_run_time = false`, and **no QEMU run is performed**. State
   the run id used per profile.
4. **Every cited line is verified present as an exact full line of its promoted log before its citation
   moves**, and the cited text is unchanged — shown by a diff that touches only the citation kind and target.
5. **Each released RFC whose header changed carries an amendment** naming what moved and what it read
   before, following RFC-0.55-001's Amendment 5. **14 RFCs, 14 amendments** (or the instrument's figure from
   criterion 2, if it differs).
6. **The distinction is demonstrated, not asserted,** on at least one migrated profile: with the live
   `expected-markers.txt` line mutated, the promoted citation still resolves; with that one citation alone
   reverted to `marker:`, `rfc-evidence` fails naming the live file. Both files restored byte-identically,
   shown by an empty `git diff`.
7. **D5 is shown both ways:** a `done/` `Implemented` RFC carrying a `marker:` citation is RED after
   migration, and the same citation in an `accepted/` RFC is GREEN.
8. **D4's order is visible in the history** — the migration lands before D3 and D5, in separate commits, and
   the evidence says which commit is which.
9. **`cargo xtask consistency-check --all` PASS**, with the subcheck count **unchanged at 37**: this RFC adds
   no subcheck.
10. **`cargo fmt --all --check` clean** and `cargo test -p fjell-consistency-check` green, with the test
    counts before and after and the new cases named.
11. **E-170's closing condition is met as this RFC restates it** — not as the 2026-12-08 bullet stated it.
    The entry's dated note of 2026-12-23 records why that bullet was too narrow; closing the entry requires
    the count in criterion 2 to be 0 and D3 and D5 both in place.


---

## Stage 1, as executed — 2026-12-23

*Appended the day this RFC was accepted, by the architect who performed stage 1, before stage 2 was handed
over. Nothing in D1-D7 is withdrawn. Two things were found while executing it, and both change what stage 2
is asked to do.*

**S1-1. What was done.** **20** logs promoted from runs already on disk — the 18 (RFC, profile) pairs D6's
clarification names, plus `RFC-0.46-003/ipc` and `RFC-0.51-001/health-fail`, which the architect's own parse
had missed. **38 of 40** `marker:` citations repointed, across **15** released RFCs, each carrying a dated
amendment naming what moved and what it read before. `rfc-evidence` PASS throughout; by kind `marker:` 40 →
**2**, `evidence:` 9 → **47**. No QEMU run was performed.

**S1-2. The 33-vs-40 gap is reconciled, and the cause was the architect's reader.** The count written into
this RFC — 33 citations across 14 RFCs — was produced by a shell extractor that **did not strip the
`**Evidence:** ` label before splitting the field**, so every citation in *first position* was invisible to
it. Seven were. The instrument's **40** was correct from the start, and so was the decision to write
criterion 2 so that the population comes from the binary: this document's figure was the wrong one, and a
document that had been trusted instead of the tool would have under-migrated by seven citations in seven
RFCs. *This is the project's own standing rule — measure with the parser that owns the question, never with
a reader built for the occasion — and it was broken here by the person who wrote the rule into the criterion.*

**S1-3. The finding that changes stage 2: `expected-markers.txt` has a wider grammar than console lines, so
a `marker:` citation never proved an observation.** The file holds at least four shapes: full console lines,
**bare substring fragments**, **count assertions** (`<text>    [exactly 1x]`) and **absence assertions**
(`<text>    [absent: …]`). `rfc-evidence` resolves a `marker:` citation by exact full-line match **against
that file**, so what such a citation establishes is *"this string is listed among the tier's expectations"* —
not *"this line was printed by a run."* For 38 of the 40 the expectation text happened to be a full console
line, which is why repointing them at the promoted log preserved the cited text byte-for-byte. **Two are not
console lines at all** and cannot be repointed without changing what their RFC cites:

| RFC | Citation | Shape | What the run actually prints |
|---|---|---|---|
| RFC-0.45-001 | `marker:net:magic=0x74726976` | substring fragment | `driver-virtio-net: found virtio-mmio device id=1 at slot 6 magic=0x74726976` |
| RFC-0.50-003 | `marker:transport-order:kernel: MMIO unmap: 1 page(s) of region 3 at 0x70000000 from task    [exactly 1x]` | count assertion over a prefix | `kernel: MMIO unmap: 1 page(s) of region 3 at 0x70000000 from task 13; allocator free frames 30589 -> 30589 (unchanged)` |

**S1-4. What this means for criterion 2, stated and not worked around.** The after-figure of **0** is not
reachable for those two by a text-preserving move, and **moving them anyway would change what a released RFC
cites** — which D6 forbids and which stage 1 therefore did not do. They are left as `marker:`, recorded in
their own RFCs' amendments, and **E-170 stays `OPEN`** on their account alone. Three ways to settle them,
none taken here because each changes what a released document claims:

- **(a) Cite the observed console line instead.** Strictly more informative and immutable, but the cited text
  changes, and for RFC-0.50-003 the *"exactly once"* claim is no longer in the citation — it would rest on
  the tier's own verification, which is in fact where it has always rested.
- **(b) Carve assertion-shaped markers out of D2, D3 and D5 by a named rule** — a `marker:` citation whose
  target is not a console line stays legal. Honest, but it keeps the fragile kind alive for exactly the
  citations whose text a later run is *most* likely to move, and the file is still `test-all`-rewritable.
- **(c) Retire the two citations** in favour of the host tests both RFCs already carry, leaving the tier to
  gate the behaviour without a document citing its expectation file.

**This is the owner's to settle**, because every option alters what a released RFC says. Until it is settled,
stage 2 (D3 and D5) would redden these two: whichever is chosen must land with, or before, stage 2.


---

## What this does to the future, written down because a green gate will not say it — 2026-12-23

*Appended after stage 1, at the owner's instruction to judge this line from a future perspective and not
only from today's. Nothing in D1-D7 changes. Two consequences of the migration were not stated when it was
designed, and a third is a gap this RFC should close rather than leave for whoever finds it.*

**F-1. A promoted log is immune to reality, and that is the point and the cost.** The old `marker:` citation
pointed at a file the next `test-all` rewrote; that is what made it fragile, and it is also what made it
**loud** — E-170 exists because a citation went RED when the project's own later work changed a tier's
output. A promoted log is frozen, so a citation of one **can never go red again**. For a provenance field
that is correct: a reader is owed the bytes a run actually produced. But it must be said plainly that the
citation is no longer any kind of alarm. **The alarm is the tier**: `test-all` still runs each profile and
still gates on its `expected-markers.txt`, so behaviour that stops happening is still caught there, by the
mechanism whose job that is. This RFC moves provenance to immutable bytes; it does not move detection, and
it must not be read as having strengthened detection.

**F-2. Thirty-eight citations in released RFCs now attest a tree later than the one they shipped in.** Every
log promoted by stage 1 came from run-day **2026-12-14**, commit `9975166` — for RFC-0.45-001 that is nine
milestones after its release. The provenance names the run, the commit and the date, and each amendment
names the run id, so nothing is hidden; but the citation now answers *"does this mechanism run?"* and not
*"did it run at 0.45.0?"*. That was already true of the marker file, which was always the current tree — the
migration did not cause the mismatch, it **froze** it, and froze it at a visible, checkable commit instead of
a moving one. Stated here so that no future reader has to deduce it from a provenance file.

**F-3. The gap to close: nothing ties a promoted log to a profile that still exists.** Measured at
`2921cbb`: the `evidence` subcheck verifies that a citation resolves, that provenance is well-formed, and
that its `commit_sha` is a real ancestor of `HEAD`; its orphan test is **one-directional** — it catches an
evidence file *no document cites*, not a citation naming a profile that is gone. The provenance's `profile`
field is checked for **presence**, never against the live profile set. So if a profile is deleted or
renamed, a released RFC's `evidence:` citation **keeps resolving forever** against the frozen log, while the
tier it names no longer exists. Under the old `marker:` kind that was loud: the file would not be there and
the citation would go red.

**This is a defect the migration introduces, and it is narrow enough to close with it.** Stage 2 should also
require that **a cited profile names a profile the tree still has** — the profile set is already derived by
`qemu-records`, so the fact is available and nothing new needs to be invented or counted. *This is the
architect's addition to the acceptance criteria and the owner may overrule it; it is written here rather
than raised as a question, because leaving a known silent gap for a later milestone to rediscover is the
exact shape of **E-170** itself.*

**Acceptance criterion 12, added here:** a citation naming a profile the tree does not have is **RED**,
shown by deleting a profile in a fixture and naming it in the failure; and the real tree's 47 `evidence:`
citations all name live profiles, shown by the binary.


---

## The two stragglers, settled — 2026-12-23, and option (d) is withdrawn

*The owner accepted the architect's recommendation of **(a)** for RFC-0.45-001 and **(d)** — an
occurrence-counting `evidence:` citation — for RFC-0.50-003, and asked that each be verified against the
design bar before it was built. **(d) does not survive that check and is withdrawn here.** Both took (a).*

**W-1. Why (d) fails, measured.** The claim (d) was invented to preserve is declared in
`tests/qemu/profiles/transport-order.toml` as `once_markers`, and it is **enforced on every run** by
`qemu_run.rs` — *"D5: each once-marker appears exactly once (a second writer is a failure)"* — through
`count_boots` and `judge_once`, against the live console. The `[exactly 1x]` string in
`expected-markers.txt` is a **rendering** of that declaration by the same function, never its enforcement.
So the citation never carried the guarantee and (a) does not drop it. **(d) would have added a count against
an immutable log, where it can never fail** — fixed at the moment of promotion, asserting a guarantee while
checking nothing, and reading to a future maintainer as though the project still verified the once-ness
here. That is a second, frozen copy of a live assertion (**E-030**/**E-037**, which D7 rejects by name) and a
check that passes on evidence it supplies itself. It would also have added an optional token to a citation
grammar whose virtue is one form per kind — the closed-list-of-spellings shape RFC-0.57-003 exists to delete.

*The architect proposed (d) while arguing, in the same message, that the count "was never proved by the
citation". Both cannot be true. The error was reaching for a mechanism to protect a guarantee that was
already protected somewhere better.*

**W-2. What was done.** Both citations now name the console line the run actually printed; the `net` log was
promoted for RFC-0.45-001 from run `20261214-002445`. **Unlike stage 1's 38, the cited text changed in both**
— neither old text was ever a console line — and each RFC carries an Amendment 2 saying so and why.
`rfc-evidence` PASS: by kind **`marker:` 0**, `evidence:` **49**. **Acceptance criterion 2's after-figure of
0 is reached.**

**W-3. What is still open.** E-170 stays **OPEN**: its closing condition is criterion 2's count at 0 **and**
D3 and D5 in place, and D3, D5 and the new criterion 12 are stage 2, which has not been built. Stage 2 is no
longer blocked — there is nothing left for D5 to redden — so the implementation model can now take the whole
of it.


---

## Stage 2, as reviewed — 2026-12-26, and two figures corrected

**D3, D5 and criterion 12 are in place at `c3836e2`**, and the review re-ran the controls on the real tree:
a live `marker:` added to released RFC-0.47-001 is RED naming it; the same citation in an `accepted/` RFC is
GREEN (`marker 1`); renaming the `net-absent` profile turns RFC-0.45-001's citation RED. All restored.

- **Criterion 9's figure is 38**, not 37: RFC-0.56-004's subcheck landed first. This RFC adds none.
- **Criterion 12's figure is 49**, not 47: the two stragglers moved after that sentence was written.
- **The discriminator is the status alone.** D5 says "a `done/` RFC that is `Implemented*`"; the code refuses
  an `Implemented*` RFC in any folder. That is D2's own wording and is the stricter reading, so it stands.
- **Criterion 12 asks the provenance's `profile`, not the citation's `<name>`**, because a name is a free label.
- **A cost of criterion 12, stated:** retiring or renaming a profile will redden the released RFCs that cite it,
  and the repair is a dated amendment to each. That is deliberate. Removing a mechanism's only tier is an event
  its RFC's reader should be told about, unlike the routine marker re-record E-170 was filed on.
