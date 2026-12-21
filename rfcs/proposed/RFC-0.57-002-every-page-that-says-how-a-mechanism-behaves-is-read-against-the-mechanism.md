# RFC-0.57-002: Every page that says how a mechanism behaves is read against the mechanism

**Status:** Proposed
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-22, in the 0.56 line, before the 0.56.0 cut
**Author:** architect

**Errata:** this RFC resolves no register entry and is expected to **file** several. Its structural
ancestor is **E-050** (pages in no book), which RFC-0.32-003 tracks and answered with the four
`book_structure` subchecks; what this RFC reaches is the half those remedies could not.

**Occasion.** The owner asked, on 2026-12-16: *"Audit the whole documentation. Are they modular and
organized? Does it reflect the latest situation? Are they kept without any stale, old, or wrong
statements?"* — and, on method, ruled for reading the claim-bearing pages first rather than one flat pass
or a widening of the cut's by-hand list.

## What is true now, measured

Measured at `12cc7a0` on 2026-12-22.

1. **The structural half of the question is already answered, by instruments, and it is green.**
   `book_structure` holds four subchecks — `summary-completeness`, `prose-in-the-book`, `no-stub-pages`,
   `unique-doc-directory-names`. At the tip: `docs/src` holds **177** `.md` files (176 pages plus
   `SUMMARY.md`), `SUMMARY.md` lists **176**, and **0** `.md` files live under `docs/` outside `src/`.
   *"Modular and organized"* is not an open question; it is a gated one.
2. **The content half has no instrument, and the project has written down why it cannot have a general
   one.** `doc_counts`' scope note: *"A general 'verify every asserted number' check is not buildable —
   most numbers in this project's documentation are measurements, illustrative examples, or historical
   figures with no single mechanically-derivable source of truth"*, and a tree-wide sweep is *"'verify
   every number in every document' wearing a different name"*. `version-currency` records the sibling
   finding for version strings.
3. **At the cut, this is discharged by hand over exactly two documents.** Exit criterion 8 (*"Docs match
   reality"*) names `docs/src/releasing/v1-limitations.md` and
   `docs/src/compliance/standards-mapping.md`, *"plus any newly-promoted evidence log"*, and says why:
   `standards-mapping`'s subcheck *"does not confirm the cited artifact still supports the row's claim …
   A path that resolves is not the same thing as a row that is still true."* Two documents of 177.
4. **The corpus is 23,365 lines over 177 pages**, with 434 further `.md` files under `rfcs/` that are
   historical by design and are not this RFC's subject.
5. **The project's own documentation audit is itself stale, and is the proof of the gap.**
   `docs/src/assurance/documentation-structure-audit.md` is dated **2026-09-16** and last touched at
   `02a0177`. Its corpus table reads **135** files under `docs/src`, **59** listed in `SUMMARY.md`, and
   **75 pages published nowhere**. The tree reads **177 / 176 / 0**. A page asserting the shape of the
   documentation has been wrong about it for three months and twenty-three releases, inside the directory
   it audits, and four green subchecks sit beside it saying nothing — because none of them reads what a
   page *says*.

## Why this fails the project's design bar

Item 5 is the whole argument. The project built four instruments to answer *"is the documentation
organised"*, and they work; the document that answers *"is the documentation true"* is the one that went
wrong, undetected, in the very directory it describes. A reader who opens the audit to learn the corpus's
shape is told 135/59/75 by a page that is itself a counter-example to its own method.

This is the defect family the 0.56 line closed three times over in checkers and procedure documents — a
statement that reads as a record and is not — reaching the one surface where the project talks to people
who cannot check it: its own documentation. *"APIs and UI/UX for users not to be confused or
misunderstand are also very important."* A page is UI.

## The decisions

**D1 — the population is derived; the classification is a recorded judgement.** The pages to consider are
every `.md` under `docs/src` — read from the tree, never a typed list, and the same population
`summary-completeness` already walks. Each page gets a **written verdict**: *claim-bearing* (it asserts how
a mechanism behaves, or states a figure about the tree) or *not* (narrative, history, or an index), **with
its reason**. No page is passed over silently. Completeness is therefore checkable — 177 pages, 177
verdicts — even though no instrument can make the per-page judgement. **This is the bound, and the pass
states it**: the judgement of *which* pages bear claims is a reader's, and a wrong verdict leaves a page
unread.

**D2 — a finding is corrected where the tree determines the correction, and filed where it does not.** The
owner's standing instruction is to fix defects found in passing rather than flag them, and it holds here:
where the true statement is determinable from the tree — a stale figure, a renamed path, a removed flag —
the page is corrected in the pass. Where the correction needs a decision, touches code, or would change
what a released record says, an erratum is filed **and says why it was not fixed**. Register statuses stay
the owner's, as with the Pages defect.

**D3 — reading order follows citation, not the filesystem.** A page cited by others is read before its
citers, so a correction is made once rather than chased through its copies — the shape of the retraction
sweep this project has needed twice (a correction *"in four documents"* that had missed a fifth, published
two days).

**D4 — the audit document is re-measured or superseded as the pass's first act**, not its last. It is
currently the most-wrong page in the corpus about the corpus, and every later verdict is easier to trust
once the page describing the shape agrees with the shape.

**D5 — nothing here becomes a standing guarantee.** This is a dated pass by a reader, not an instrument.
Its record states its date, its population, its verdicts and its bound, and says plainly that a page can
go stale the day after. Exit criterion 8 is **not** widened by this RFC: the owner ruled for the
claim-bearing pass over widening the by-hand list, and a criterion naming 177 pages would be one no cutter
could honestly discharge — the exact shape this project withdrew when it stopped reciting *"three of
twelve"*.

## What this does not do, so a green is not over-read

- It builds no instrument and makes no gate stronger. A completed sweep is a measurement of one day.
- It does not read `rfcs/` (434 files), which are historical by design, nor `CHANGELOG.md` or
  `releases/`, which are records of their moment.
- It does not re-litigate narrative or history pages; those are read for their **pointers** only, per the
  owner's ruling.
- It cannot be re-run cheaply, and nothing in it promises a second pass.
- It does not answer whether the documentation is *well written*, only whether it is *true*.

## Acceptance criteria

1. Every `.md` under `docs/src` carries a written verdict with its reason, the population read from the
   tree; the verdict count equals the file count, and that equality is shown by command, not asserted.
2. Every page verdicted claim-bearing has been read against the mechanism it names, with either a finding
   or an explicit *no finding* recorded against it.
3. Corrections made in the pass where the tree determines them (D2), each shown as a diff against the
   statement it replaces; errata filed where it does not, each naming why it was not fixed.
4. `docs/src/assurance/documentation-structure-audit.md` agrees with the tree, or is superseded by a page
   that does, with its stale figures removed rather than annotated.
5. The pass's record states its date, population, per-page verdicts, and the D1 bound — that a wrong
   verdict leaves a page unread — in the record itself, not only in this RFC.
6. `consistency-check --all` passes; `cargo fmt --all --check` clean; no change to the subcheck count.
