# RFC-0.57-011: A requirement cannot be lost or reworded without being seen

**Status:** Proposed
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-31, at the audit of the documentation
**Author:** architect
**Tracks:** what E-199 showed, and what RFC-0.57-002 Amendment 9 does not hold

## The problem

The book now holds every requirement, every invariant, every non-goal and every design rule, each with whether it is met. **That is true today because one person read everything once.** Nothing keeps it true:

- A rule can disappear when a page is rewritten. That happened to 328 rules, and nobody noticed for seven months.
- A requirement can be reworded until it fits the code. That happened to one, six months after it was written, in good faith.
- A row can say *Held* and name a test that no longer exists.
- A promise can lose a word. Of the eight permanent invariants, two had lost one since 0.10: that every grant has a *reason*, and that an update is confirmed *before it is committed*. Two non-goals that were decided in 2026-05 had never reached their page. **And the architect's own
  rewrite of the direction page, in the first part of this audit, dropped the list of machines that Fjell OS is not aimed at.** It was found only by comparing old and new sentence by sentence.
- A link to a section (`page.md#section`) can lead to the top of the page instead. 166 links in the book are of this kind.

## Requirements

1. A statement of what must be true cannot leave the book, or change its words, unless a decision that is named says so.
2. A row that says that something holds names what holds it, and that thing exists.
3. A reader who follows a link arrives where the link says.

## Decisions

**D1 — the words of what must be true are recorded, like the ABI.** A file in the repository, `docs/normative-snapshot.toml`, has one entry for each identifier: the digest of its text, and the decision that it rests on (an RFC, an ADR, or `founding`). The check
`normative-text` compares. It fails, by name, for an identifier that is gone, for one that is new, and for one whose words changed. **The entry can be changed, and that is the point:** whoever changes a requirement has to write down who decided it, in the
same commit, where a reviewer sees it. The decision must be a file that exists. White space and line breaks do not count as words.

*Why a digest and not the text:* a second copy of the text would be a second home for it.

**D2 — the population is derived, and is not a list in the tool.** Requirements are the headings `FR-…`, `NFR-…`, `C-…` and `AC-…` in `requirements-definition.md`, and its numbered sections. Invariants, non-goals and rules are the identifiers in the first column of their
tables, or in their headings. **On `identity/v1-direction.md` every section is an entry too, under its heading,** because only an RFC about the identity of the project may change that page, and because half of what it says has no number. The tool prints how many it found on each page, and fails for a
page of the verdict `normative` in which it finds none, unless the page is named with a reason.

**D3 — each identifier has exactly one status.** Requirements have it in `requirements-status.md`, rules in their own row. Where all rules of a table have the same status, it stands once, in the paragraph above that table. The word is one of the words that the page defines. For the rules
these are *Held*, *Unchecked*, *Partly held*, *Not held*, *Not built* and *Replaced*. **The check prints how many carry each word,** so that a change is seen in its output.

**D4 — a row that says *Held* or *Met* names at least one thing that exists:** a test, a file, a function, a subcheck, a test tier, a test marker that a profile requires, or another rule that is itself *Held*. Each of these is resolved. *Partly held*, *Not held*, *Partly met* and *Not met* say what
is missing, and an empty cell fails. *Replaced* names the decision. *Unchecked* needs nothing: it says itself that nothing holds it.

**D5 — `doc-links` follows a link to its section.** It derives the anchors of a page as mdBook does, and also reads `<a id="…">`. A link to a section that is not there is dead.

## What this does not do

- **It cannot tell whether a row is true.** A row can name a test that exists and tests something else. That stays with the review.
- It does not hold prose without an identifier, except on the direction page. The rules without a number in the founding design have one now.
- It makes no rule about code comments. A comment that names a rule which does not exist is a good next step, and is not in this RFC.
- It does not decide which requirements version 1.0 has to meet. That is the owner's decision.

## Alternatives that were rejected

- **A copy of the founding text in the repository, and a comparison with it.** Requirements are allowed to change. This would say only that they did.
- **A rule for the reviewer.** The rule existed: a requirement changes by a decision. It was broken by careful people who followed another instruction.
- **Asking for an RFC number in the commit message.** Nobody reads old commit messages when a page is wrong.

## Acceptance criteria

1. The six cases of D1 fail with the identifier in the message: removed, added, reworded, a decision that does not exist, an entry without an identifier, and an identifier that occurs twice. Changing only white space passes.
2. The check is run on the pages as they were before 2026-12-31 (`git show 826a53fe:docs/src/requirements/requirements-definition.md`), with the snapshot of the founding text, and names §2.4. The same with `git show 1692dbe0:docs/src/identity/v1-direction.md`, and it names I2, I5 and the section *Who it is for*. **These are the real cases. A check that would not have caught
   them is not accepted.**
3. A *Held* row that names a test which does not exist fails. So does a *Held* row that names nothing, one that refers to a rule which is not *Held*, and a *Partly held* row with an empty last cell. The check prints how many rows it resolved, by kind.
4. A link to a section that does not exist fails, for a heading and for an `id`. The derivation of anchors is tested against the built book, and not only against itself.
5. All of it runs in `consistency-check --all`, on Linux and in CI, without the network, and in less than a second.
6. `assurance/documentation-audit.md` moves these points from *What nothing checks* to *What a program checks*.

*Three prototypes in Python were used for the audit, and found real faults. They are not a part of the repository. The dev team gets them with the handoff, as a source of cases and not of code.*
