# RFC-0.56-004: A procedure document does not get to assert what happened

**Status:** Proposed
**Milestone:** 0.56
**Ships in:** 0.56
**Written:** 2026-12-08, after the 0.55.0 tag and publish
**Author:** architect

**Errata:** this RFC resolves no register entry.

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

## What this does not do, so a green is not over-read

* **It cannot tell that a row's answer is true.** It resolves a locator. A cutter can write `0.55.0` beside
  a step they did not perform, and the PASS line must say so — the honest claim is *the procedure's
  assertions are enumerated and each cites something that exists*, nothing stronger.
* It does not reach prose outside the enumerated steps, and it does not judge whether a step is worth
  having.
* It does not check the GitHub-side facts that found item 1. Those stay a cut-time reading by a person,
  which is why item 1 was found at a cut and not by a gate.

## Acceptance criteria

1. The table exists, its rows are derived from the checklist's numbered steps, and a test shows a step
   added in a scratch tree turning the subcheck red.
2. A row whose locator does not resolve is **red**, naming the row and the locator.
3. The archive-attach step's row reads `never`, with the reason — the case that produced this RFC.
4. `grep` finds no phrase predicate in the new code: the check names no sentence fragment of any document.
5. The PASS line states what it does not cover, in the words of *What this does not do* above.
6. `cargo xtask consistency-check --all` green, and the clean clone green.
