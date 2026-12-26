# RFC-0.56-003: The small items said plainly — an unread requirement, and a published remedy that cannot work

**Status:** Implemented (0.56.0) — accepted 2026-12-08
**Milestone:** 0.56
**Ships in:** 0.56
**Written:** 2026-12-07, in the 0.55 line, at `3f968f5`
**Author:** continuing RFC-0.55-002's shape — the architect
**Evidence:** `file:tools/fjell-consistency-check/src/required_evidence.rs`, `test:tools/fjell-consistency-check/src/required_evidence.rs::a_record_missing_item_nine_is_red_naming_it_and_the_same_record_with_the_anchor_passes`, `file:docs/src/releasing/release-handoff.md`
**Errata:** **Item B's defect is now filed as E-172** (2026-12-22, at `OPEN`), and Item B is its remedy.
`ACCEPTED` remains the owner's alone and would remove the tag-blocking pressure deliberately. *Amended
2026-12-22: this field read "Item B's defect is not filed. Whether it is, and at what status, is the
owner's." The conflict of interest it names is real — the architect caused the second occurrence by
following the published remedy — but it covers the **status word**, which `OPEN` leaves untouched, not
whether an entry exists. Extending it to filing was the architect's own invention and cost fifteen days of
a live wrong instruction with nothing in the register pointing at it; see E-172's own entry.*

**Context, not a claim.** **E-133** — whose register status is final, recorded there as *two misdiagnoses,
not a solved problem* — is adjacent and **is not this**: a different signature and a different mechanism,
both measured below.

Two items, until 2026-12-22. Each is one rule, read by an instrument or written where the next cutter
will read it, rather than remembered by a person. Both were found by the `0.55.0` cut. **Item B is now
[RFC-0.56-005](./RFC-0.56-005-the-published-pages-remedy-cannot-work.md)**, on the owner's decision of
2026-12-22 — so this RFC's title names two things and this file holds the first of them. The title and
filename are unchanged deliberately: every review record, commit message, errata entry and handoff
section written for either item cites them, and renaming the file would move the handoff directory its
own name derives. See Amendment 3.

## Item A — a release record is held to the evidence its own handoff requires

### What is true now, measured

1. **The requirement is nine releases old.** §4 item 9 of `docs/src/releasing/release-handoff.md:419-420`
   — *"The **clean-clone check** result (§1 step 16), and the post-record re-run of criterion 6 (§1 step
   12)"* — entered the document at `44b8af8`, **2026-09-16** (RFC-0.32-003), found by
   `git log -S "clean-clone check"`.
2. **Nine records since carry no trace of it.** Measured with
   `/usr/bin/grep -a -c -i "clean clone\|clean-clone"` over every record, then re-run with a five-wording
   control (`fresh clone`, `git clone`, `step 16`): **`0.42.0`, `0.43.0`, `0.44.0`, `0.49.0`, `0.50.0`,
   `0.51.0`, `0.52.0`, `0.53.0`, `0.54.0` score 0 on both probes** — six of them consecutively,
   `0.49.0`–`0.54.0`. Positive controls: every record `0.33.0`–`0.41.0` scores at least 1, `0.45.0` scores
   6, `0.55.0` scores 9. **The four most recent of the nine were the architect's own cuts.**
3. **Nothing in the tree mentions the clean clone.** `/usr/bin/grep -rn -i "clean clone\|clean-clone\|step
   16"` over all of `tools/fjell-consistency-check/src/` and `crates/fjell-tools/src/release_rehearsal.rs`
   returns **no lines**. The requirement has no instrument of any kind.
4. **Three of §4's thirteen items do have one, and the project built them for this exact reason.**
   `release-records` prints five parts (run at this tip): record structure, **criterion 9** (item 10's two
   run ids — 0.50 small item C, built because `0.49.0` named one run), **exit criteria** (item 2's table —
   0.51 small item B, built because `0.49.0` and `0.50.0` carried prose instead of a table), closes-claims,
   and **cut review** (item 13 — RFC-0.55-005). Items 1, 3–9, 11 and 12 are read by nothing.
5. **So the pattern is established and item 9 is the gap it has not reached.** Both existing parts were
   built after a record omitted something, both use a **derived floor** with **named exemptions that go
   stale**, and both state in the PASS line what they do not cover.

### Why this matters under the design bar

A clean clone is the only check in the cycle that asks *does this release work for someone who is not us*.
It is also the one a cutter is most likely to skip, because it costs minutes and always passes — until the
cut where it does not. Nine omissions out of fourteen is not a discipline problem to be solved by
remembering harder; the long-run clause says to build the instrument.

### The decisions

**D1 — A fourth part of `release-records`: each record at or above a floor carries a nameable anchor for
every one of §4's enumerated items.** Presence of an anchor, not a judgement of content — the shape
`exit_criteria` already uses for an evidence cell.

**D2 — The item list is read from `release-handoff.md` §4, not typed into the checker.** The numbered items
of that section are the population, so adding a fourteenth item makes every record at or above the floor
red until it carries one. A count typed into a checker is the **E-125** shape, and a test holds the parse
to the current document.

**D3 — The floor is written, not derived, and it is `0.56.0`.** A floor derived as *"the first record to
carry every anchor"* is undefined until one does, and therefore satisfied by none ever doing — RFC-0.55-005
D-R4's recorded reason, and `v0-release-cycle.md`'s *"a wholly skipped move"* failure mode. Released
records `0.21.3`–`0.55.0` are **not** back-filled and not rewritten.

**D4 — An omission is an exemption with a reason, and it goes stale.** The `criterion9` shape exactly: a
record below the floor is not asked; at or above it, a record missing an anchor is red unless named with a
reason, and the exemption is red once it is no longer true.

### What this does not do

* It does not verify a clean clone was run, or that what the record says about it is true. **It cannot**,
  and the PASS line must say so — a record can satisfy D1 by writing the words. What it removes is the
  *silent* omission, which is what nine records did.
* It does not judge whether §4's items are the right thirteen.

### Acceptance criteria

1. `release-records` prints a fourth part naming the item count it read **from the handoff**, the floor,
   and what it does not cover.
2. A constructed record missing item 9's anchor is **red**, with the failure text quoted.
3. Adding a fourteenth item to §4 in a scratch tree turns the check red for `0.56.0` — the control that
   D2's population is derived, run and recorded.
4. `0.55.0.md` and every earlier record are unchanged, and `consistency-check --all` is green.

## Item B — moved to RFC-0.56-005

The published Pages remedy cannot work, and a job re-run is not a re-dispatch. **Its text — the nine
measured findings, D5-D8, what it does not do, and acceptance criteria 5-8 — is now
[RFC-0.56-005](./RFC-0.56-005-the-published-pages-remedy-cannot-work.md)**, moved verbatim on 2026-12-22.
Nothing of it is restated here: one copy of a decision, not two (E-114).

Its implementation record stays where the work was done, in
[this RFC's handoff](../handoffs/RFC-0.56-003-the-small-items-said-plainly/implementation-handoff.md), from
the section headed *Item B* to *Item B — Round 7*. RFC-0.56-005's own handoff links there.

## Amendment 3 — the split, 2026-12-22

**A3-1.** The owner decided that Item B should be its own RFC. It is
[RFC-0.56-005](./RFC-0.56-005-the-published-pages-remedy-cannot-work.md), accepted — like this RFC — on
2026-12-08, which is when the owner accepted the text, not when it was re-homed.

**A3-2. The numbers are kept, not tidied.** RFC-0.56-005 carries decisions **D5-D8** and acceptance criteria
**5-8**, continuing this RFC's numbering into a document that starts at neither 1. Renumbering would be
cleaner to read once and wrong everywhere else: seven review rounds, six corrections, two errata entries and
every commit message of the line cite `D5`, `D6`, `D7`, `D8` and *acceptance 7* by those names. The cost of
the gap is one sentence of explanation in RFC-0.56-005's header; the cost of renumbering is every citation.

**A3-3. What moved with it.** **E-172** is re-tracked from this RFC to RFC-0.56-005 in the register, in both
places the register holds a tracking value. This RFC no longer tracks any erratum.

**A3-4. What did not move.** The handoff directory, this file's name, and this RFC's title. The handoff is
the record of work conducted under this name; the title's second clause — *a published remedy that cannot
work* — names the item now in RFC-0.56-005, and the note above the item list says so at the point a reader
meets it. Renaming is cheap to type and expensive to be right about, and nothing is made clearer by it that
one sentence does not make clearer.
