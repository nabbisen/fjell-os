# RFC-0.56-004: A procedure document does not get to assert what happened

**Status:** Implemented (0.56.0) — accepted 2026-12-23
**Milestone:** 0.56
**Ships in:** 0.56
**Written:** 2026-12-08, after the 0.55.0 tag and publish
**Author:** architect
**Evidence:** file:tools/fjell-consistency-check/src/procedure_exercised.rs, file:docs/src/releasing/release-checklist.md, test:tools/fjell-consistency-check/src/procedure_exercised.rs::a_step_added_to_the_checklist_is_red_until_it_is_answered, test:tools/fjell-consistency-check/src/procedure_exercised.rs::a_locator_that_does_not_resolve_is_red_naming_the_row_and_the_locator, test:tools/fjell-consistency-check/src/procedure_exercised.rs::the_real_table_is_satisfied_and_the_archive_attach_reads_never_with_its_reason, test:tools/fjell-consistency-check/src/procedure_exercised.rs::a_row_naming_a_release_below_the_floor_is_red_even_with_the_right_heading, test:tools/fjell-consistency-check/src/procedure_exercised.rs::a_row_naming_a_release_must_cite_a_heading_carrying_its_step_id, test:tools/fjell-consistency-check/src/procedure_exercised.rs::the_reconstructed_0_48_0_row_is_red_against_the_real_record, test:tools/fjell-consistency-check/src/procedure_exercised.rs::a_locator_into_a_different_releases_record_is_red_naming_both, test:tools/fjell-consistency-check/src/procedure_exercised.rs::the_pass_line_states_what_it_does_not_cover, test:tools/fjell-consistency-check/src/procedure_exercised.rs::the_real_checklists_steps_are_all_derived

**Errata:** this RFC resolves no register entry. **Accepted 2026-12-23**, into **0.56** as revised that day, with the
D1 rule that a row naming a release must cite evidence inside that release's own record, and with **D6**
as written — **the `run-verified` tag stops asserting what nothing reads, by being removed from every block
no instrument runs**, which is the path D6 recommends. The owner may still overrule that half: if the
runner is to be built instead, D6's first path replaces the second and acceptance criterion 9 is answered
the other way. Nothing else in D1-D5 was renegotiated.

**Context, not a claim.** **E-014** — *instruments deciding by fixed-string match*, ACCEPTED, tracked to
RFC-0.29-002 — is both the family this belongs to **and the trap this design must avoid**: the obvious
remedy here is a grep for stale phrasing, which would be a new instance of the very defect. **E-130** and
**E-136** are the register's nearest neighbours.

Split out of RFC-0.56-003 rather than added to it. That RFC is titled *the small items said plainly*, and
its two items are each one rule read by one instrument. This is neither small nor one rule, and putting it
there would have misdescribed its size — which is the kind of thing this RFC is about.

## What is true now, measured

Items 1 and 2 were measured at the `0.55.0` cut on 2026-12-07 and corrected at `56a0148`. The rest were read
at the file on 2026-12-08.

1. **A prediction stood in two documents for seven releases and read as a record.**
   `release-checklist.md` and `v0-release-cycle.md` each said the archive attach *"is exercised for the
   first time at the 0.48.0 cut, and the release record says what happened"*. Measured against the live
   Releases: **`0.48.0` through `0.54.0` each carry 0 assets**, so it was never exercised at any cut. The
   second copy was found only by sweeping for the sentence after the first was corrected.
2. **The record was honest where the procedure was not.** `releases/0.54.0.md` states *"0 assets"* plainly.
   So the project's cut-time records were right and its line-time procedure was wrong — the opposite of the
   direction the register usually catches.
3. **It has happened before, and both documents record their own corrections.**
   `v0-release-cycle.md`'s logo-URL section says a sentence of its own *"had been untrue for four
   releases"* (corrected 2026-09-13), and `release-handoff.md` §4 ends with a parenthetical saying it
   *"named `0.29.0.md` as 'the most recent' through two later cuts"*. Each was caught by a person reading.
4. **The published Pages remedy is the same class with a sharper edge** — an instruction that cannot work
   (RFC-0.56-003 Item B), which the architect followed at this cut and which failed.
5. **§4 item 9 is the same class from the other side** — a requirement nine records omitted with no
   instrument reading for it (RFC-0.56-003 Item A).
6. **What the 37 subchecks actually hold in these documents is counts, not assertions.** `landing-page`
   compares the crates.io page's errata figures with the register and the root `README.md`'s counts with
   the matrix; `doc-counts` compares the RFC folders; `the_readme_tier_count_is_the_derived_one` holds one
   derived integer. **A sentence about what a cut did is read by nothing.** `doc-links` resolves links,
   `no-stub-pages` and `prose-in-the-book` judge presence and placement — none of them judges a claim.

7. **The project already has a per-step truth-bond in these very documents, and nothing enforces it.**
   A fenced block tagged **`run-verified`** is RFC-v0.10-006's mechanism, and RFC-v0.15-004's acceptance
   criterion 5 reads *"All `bash run-verified` blocks pass `cargo xtask docs build`."* Measured 2026-12-23 at
   `749b84e`: there are **17** such blocks — **15 in `release-checklist.md`** and 2 in `docs/src/sdk/cookbook.md`
   — **`cargo xtask docs build` does not exist** (the dispatch has no `docs` subcommand at all), no workflow
   names the tag, and the only Rust source that contains the string is a *test fixture* in
   `toolchain_declarations.rs`. So the tag asserts that a command was run and produced its documented output,
   and **no instrument has ever read it**.
8. **And two of those 15 blocks are wrong, in the two ways this RFC is about.** `release-checklist.md`
   Step 7 ran `grep "OPEN" docs/src/releasing/v1-readiness.md` with *"Expected: empty output"* — which
   **cannot ever be satisfied**, because the matrix states its own summary (`… / OPEN 0`) and the words
   *"Zero OPEN cells"*, so the grep matched **28** of that document's own lines while `cargo xtask
   readiness-check` reports **0 OPEN**. Step 7b ran `grep -E "\| (OPEN) \|" rfcs/ERRATA.md`, which returns
   **0** for a row reading `OPEN (blocked on the owner)` where the status column reads **1** — the **E-014**
   defect RFC-0.29-002 fixed *inside Gate 7* and left live here. Both corrected at this RFC's revision;
   neither was caught by anything, for the reason in item 7.
9. **The checklist's header makes this a contradiction, not an untidiness.** It states *"Every command must
   produce the documented output or the step is FAIL."* Step 7 could not, for as long as the readiness
   document has carried its own summary.

## Why this fails the project's design bar

These documents are the ones a cutter *follows*. A stale count on a published page misinforms a reader; a
stale assertion in the checklist **changes what the next cut does** — item 4 is the proof, and it cost this
cut a second failed deployment. Under *"finally clean… robust"*, the long-run answer is not to read more
carefully; it is that the class of statement which keeps going stale stops being prose.

The pattern the project already accepts is to **derive the claim**: `landing-page` from the register,
`rfc promote` from a declared field (RFC-0.55-004), the tier count from `planned_tier_count`. This applies
that to the one remaining kind of claim in the release documents that is still hand-maintained.

## The decisions

**D1 — One table, keyed by release, for what the procedure asserts has been exercised.** Each numbered step
of the release checklist gets a row: the release at which it was last exercised, or **`never`**, and an
**in-tree locator**. The prose links to the table and stops restating it. A step never run has a row that
says so, and so cannot quietly become a past-tense claim.

*Revised 2026-12-23, at the owner's instruction to verify this RFC against the design bar. D1 as first
written gave each row **two** cells for one fact — "the release at which it was last exercised" **and** a
locator — and where the locator is a release record the release is already inside it. Two statements of one
fact with nothing comparing them is the **E-114** shape, and it is why D1 as written **would not have caught
the case that produced this RFC**: a row reading `0.48.0` beside a locator into `releases/0.48.0.md` resolves,
the gate is green, and the 0.48.0 record still says 0 assets. Criterion 3 only recorded the corrected answer.
**So a row that names a release must cite evidence inside that release's own record** — then the archive-attach
row cannot say `0.48.0`, because no heading in `releases/0.48.0.md` records an attach, and the gate is the
thing that says so rather than the next person to read carefully.*

**D2 — Locators are only the kinds a gate can resolve offline, and each kind resolves through the
definition the project already has.** A release record path plus a heading in it; a file path; an errata id.
**No network and no phrase matching** — the Releases' asset counts that caught item 1 came from an
authenticated API call, which a Gate-12 subcheck must not depend on, so what the gate verifies is that the
cited evidence exists in the tree, not that GitHub agrees. **The path half of a locator resolves through
`citation.rs`** — RFC-0.33-004 D4, E-052, whose own documentation calls it the one definition of *"what a
citation in a document may look like"* and which `standards-mapping` and `evidence` already share — and an
errata id resolves through `errata::parse_summary_rows`, the single live-status parser the register's own
header names. Only the heading half is this line's own work: a read of the file the path resolved to.

*Revised 2026-12-22, at the owner's instruction to verify the open items against the design bar. D2 as first
written named its locator kinds and named neither module, which would have given the tree a **third**
resolver for one question — what E-030 and E-037 warn against, and a risk the 0.56 schedule document raised
about this RFC's family and then left as a note rather than resolving. Neither this RFC nor RFC-0.56-002
mentioned `citation.rs` once. The decision D2 serves is unchanged; what changed is that it now says which
existing definition it uses.*

**D3 — The population is derived, not typed.** The rows are the checklist's own numbered steps, so adding a
step adds a row with no answer and the subcheck is **red until it is answered**. This is `exit_criteria`'s
shape — its criteria come from the cycle document's table — and the reason is E-125's: a count typed into a
checker is a checker of nothing.

**D4 — No fixed-string predicate anywhere in this line.** Stated as a decision because it is the obvious
shortcut and it is forbidden: a grep for *"is exercised"*, *"will be"* or any phrase list would be a fresh
instance of E-014, inside the line that cites E-014. The mechanism is derivation and resolution only.

**D5 — Forward only, with a written floor.** The table is populated for the steps as they stand when this
lands; nothing is reconstructed for past cuts beyond what records already say, and released records are not
rewritten. The floor is written rather than derived, for RFC-0.55-005 D-R4's recorded reason.

*Revised 2026-12-23, in review. D5 named a floor and not what it floors, and the first implementation
reported — correctly — that it had nothing to attach to: the table is one document, not one per release, so a
constant exempting nothing would be an assertion no instrument reads, the thing this RFC removes. **The floor
is on which release a row may name, and it is `1.0.0`.** The table's own preface says "Running the same
command inside the v0 cycle's own procedure is not this checklist's step performed", this checklist is scoped
to `v1.0.0`, and **no record that exists may therefore be named at all** — yet the gate accepted
`releases/0.48.0.md`, so that sentence was a rule enforced by nothing, in the preface of the table this RFC
built. D-R4's reason transfers unchanged: derived here would be "the first release whose record says it
followed this checklist", undefined until one does and so satisfied by nobody ever doing it. Write the
constant, with the reason in the source.*

**D5a — A row naming a release must cite a heading that carries that row's step id.** The floor refuses every
record that exists; it does not keep the **first** post-floor green honest, because any real heading of the
named record would still resolve. The cited heading must itself carry the step id, parsed by the same
`Step <id>` parse the population derivation already uses — structure against structure, with the heading text
already in hand where the own-record rule is decided. `Step ` is a structural key and not a fragment of
anyone's prose, so **D4 is not breached**. This binds only rows that name a release: a `never` row makes no
positive claim and its reason-citation is unaffected. *Added 2026-12-23, in review.*

**D6 — The per-step claim this line derives is the one the documents already make, not a second one beside
it.** Item 7 measures an existing per-step assertion — `run-verified`, one per fenced block, in exactly the
documents D1 enumerates — whose runner was named in a released RFC and never built. Adding a *"last
exercised"* column next to an unenforced *"was run and produced this output"* tag would give these documents
**two** per-step truth claims, one checked and one not: **E-030**/**E-037**, and the same error D2's own
2026-12-22 revision was made to correct. So the two are one line's work, and the tag must stop asserting what
nothing reads. **Either** the missing runner is built, and the tag becomes a real bond; **or** the tag is
removed from every block no instrument runs, and D1's table carries the claim with a locator a gate resolves.
*The architect recommends the second: executing the blocks would mean a gate running `mdbook build` and
`cargo test`, which is heavier than the defect and puts arbitrary documented commands inside Gate 12. The
owner may overrule; what is not open is leaving 17 blocks asserting a verification nothing performs.*

## What this does not do, so a green is not over-read

* **It cannot tell that a row's answer is true.** It resolves a locator. A cutter can write `0.55.0` beside
  a step they did not perform, and the PASS line must say so — the honest claim is *the procedure's
  assertions are enumerated and each cites something that exists*, nothing stronger.
* It does not reach prose outside the enumerated steps, and it does not judge whether a step is worth
  having.
* It does not check the GitHub-side facts that found item 1. Those stay a cut-time reading by a person,
  which is why item 1 was found at a cut and not by a gate.
* **Until `1.0.0`, no real row can name a release at all**, so the release-naming half of the gate — D5's
  floor, D5a's step-id rule, the own-record rule — is held by tests and by the controls on the real
  checklist, and by no live row. *Recorded 2026-12-23 at the implementation's own observation, as a property
  and not a defect: the alternative is rows naming v0 cuts, which the preface refuses because a cut that
  followed a different procedure cannot record a step of this one. **The `v1.0.0` cut is what exercises that
  half**, and it is the cut this checklist exists for.*

## Acceptance criteria

1. The table exists, its rows are derived from the checklist's numbered steps, and a test shows a step
   added in a scratch tree turning the subcheck red.
2. A row whose locator does not resolve is **red**, naming the row and the locator.
3. The archive-attach step's row reads `never`, with the reason — the case that produced this RFC.
4. `grep` finds no phrase predicate in the new code: the check names no sentence fragment of any document.
5. The PASS line states what it does not cover, in the words of *What this does not do* above.
6. `cargo xtask consistency-check --all` green. *(The clean clone is a **cut step**, performed by the
   architect at §1 step 16, not by the implementation model — the same boundary RFC-0.56-002's criterion 1
   draws. Noted 2026-12-23 so the handoff does not ask for it.)*
7. **The case that produced this RFC is reconstructed and is RED**: a row naming `0.48.0` for the
   archive-attach step, with a locator into `releases/0.48.0.md`, is refused **because that release's cut did
   not follow this procedure** — it is below D5's floor. A criterion that only asserts the corrected answer
   (`never`) would not show the gate works. *Corrected 2026-12-23, in review: as first written this criterion
   said the row fails "because that record carries no heading recording an attach", which **no gate can know**
   — reading what a heading records is the phrase predicate D4 forbids, and the first implementation said so
   and demonstrated it (a row citing a real but unrelated heading of that record passed, exit 0). The red is
   now for a reason that can be stated truthfully.*
8. **A row naming a release whose locator resolves into a *different* release's record is RED**, naming both
   — the D1 revision's rule, shown rather than stated.
9. **The `run-verified` tag no longer asserts anything unread**: either every tagged block is executed by a
   named command and compared with its documented output, or no block carries the tag that is not. State
   which of D6's two paths was taken, and the count of blocks before and after.
10. **A row naming a release whose locator carries no step id is RED** (D5a), and **one control tells the two
   rules apart**: a row naming `0.48.0` whose locator *does* carry the step id is still red at the floor,
   while the same heading under a constructed `1.0.0` record passes. Without that control, D5's floor and
   D5a's rule cannot be distinguished in evidence. *Added 2026-12-23, in review.*
