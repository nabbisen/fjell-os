# Developer Handoff — RFC-0.56-005

**Governing RFC:** [RFC-0.56-005](../../accepted/RFC-0.56-005-the-published-pages-remedy-cannot-work.md)
**Milestone:** 0.56
**Status:** inherited from the governing RFC (Accepted, 0.56)
**Audience:** implementation model

## The work is done, and its record is one document away

D5-D8 were specified, implemented and reviewed between 2026-12-22 and 2026-12-22 as **Item B of
RFC-0.56-003**, which is what this RFC was until the owner split it out on 2026-12-22. **The handoff, the
seven review rounds and the six corrections are in
[RFC-0.56-003's handoff](../RFC-0.56-003-the-small-items-said-plainly/implementation-handoff.md)**, from the
section headed *Item B* to the section headed *Item B — Round 7*.

**It is linked, never copied.** Two drifting copies of one record is the E-114 family, and the cycle document
says so of release records in as many words. Nothing in that handoff is restated here, and nothing in it was
rewritten when this RFC was created: it is the record of the work as it was done, under the name it was done
through.

## What shipped, with the one path for each

| Decision | Where it lives |
|---|---|
| **D5**, **D8** | the Pages row of [`docs/src/releasing/v1-limitations.md`](../../../docs/src/releasing/v1-limitations.md) — two signatures, the verified mechanism, the retention figure, the re-dispatch, the remedy that works, the retraction, and what is **not** measured about the site after a failed deploy |
| **D6** (the decision) | [`.github/scripts/pages-duplicate-refusal.sh`](../../../.github/scripts/pages-duplicate-refusal.sh), with 18 fixtures and 10 tests in [`crates/fjell-tools/tests/pages_duplicate_refusal.rs`](../../../crates/fjell-tools/tests/pages_duplicate_refusal.rs) |
| **D6** (the place) | one step in `.github/workflows/ci.yml`, between the before-deploy probe and `deploy-pages` |
| **D7** | nothing widened: `ci-pages` still holds `pages: write, id-token: write, actions: read`, and the tests assert the step makes one read and never a write |

## What is still open, and whose it is

* **Acceptance criteria 6 and 7 are the cut rehearsal's, not the implementation model's.** The refusal is
  demonstrated red and green on checked-in fixtures; a **live** refusal needs a real run with a real
  duplicate and a real token, which is the rehearsal's to produce and the architect's to record. This was
  the split agreed in the Item B handoff's section 5 and it has not moved.
* **E-172's status word.** The row and the register both say `OPEN`. Moving it to `ACCEPTED` is the owner's
  alone, and the row will need the same word when they do.

**Nothing is asked of the implementation model on this RFC.** It is here so the RFC has the handoff every
promoted RFC must have, and so the next reader finds the record rather than wondering where it went.
