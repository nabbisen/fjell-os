# RFC-0.57-011: A requirement cannot be lost or reworded without being seen

**Status:** Accepted — accepted 2026-12-31
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-31, at the audit of the documentation
**Author:** architect
**Tracks:** what E-199 showed, and what RFC-0.57-002 Amendment 9 does not hold

The project owner accepted this RFC and asked that it be checked against the project's philosophy. The check changed two of the five decisions. The text below is the result, and [the last section](#what-the-check-changed) says what was different.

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
same commit, where a reviewer sees it.

- **Each change is named.** The command that writes an entry takes the identifiers and the decision: *accept AUD-013, decided in RFC-0.58-001*. It writes those and no others, and lists what else differs. Nobody can accept everything at once.
- **The decision is a file that exists, and it names the identifier.** So nobody can give an RFC as the reason that says nothing about the rule. Only the first file is written without this, because many decisions are older than the numbers. There an entry may also say `founding`. After that, both are refused.
- **A rule that is taken away leaves its entry behind,** marked *retired*, with the decision. Its number is not used again.
- White space, line breaks, emphasis and the target of a link do not count as words. A strike-through does, because it takes back what it covers.

*Why a digest and not the text:* a second copy of the text would be a second home for it.

**D2 — the population is derived, and is not a list in the tool.** Requirements are the headings `FR-…`, `NFR-…`, `C-…` and `AC-…` in `requirements-definition.md`, and its numbered sections. Invariants, non-goals and rules are the identifiers in the first column of their
tables, or in their headings. **On `identity/v1-direction.md` every section is an entry too, under its heading,** because only an RFC about the identity of the project may change that page, and because half of what it says has no number. The tool prints how many it found on each page, and fails for a
page of the verdict `normative` in which it finds none, unless the page is named with a reason.

**D3 — each identifier has exactly one status, and it stands in its own row.** For a requirement that is the row in `requirements-status.md`. The word is one of the words that the page defines. For the rules
these are *Held*, *Unchecked*, *Partly held*, *Not held*, *Not built* and *Replaced*. **The check prints how many carry each word,** so that a change is seen in its output.

**D4 — a row that says *Held* or *Met* names at least one thing that exists:** a test, a file, a function, a subcheck, a test tier, a test marker that a profile requires, or another rule that is itself *Held*. Each of these is resolved. *Partly held*, *Not held*, *Partly met* and *Not met* say what
is missing, and an empty cell fails. *Replaced* names the decision. *Unchecked* needs nothing: it says itself that nothing holds it. Neither does *Not built*: what the rule is about does not exist yet.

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

1. Each of these fails with the identifier in the message: removed, added, reworded, struck through; a decision that does not exist, or that does not name the identifier; `founding` for a new entry; an entry without an identifier; an identifier that occurs twice; a retired number that is used again. Changing only white space, emphasis or the target of a link passes.
   When two rules changed and one of them is accepted, one entry is written, and the message names the other.
2. The check is run on the pages as they were before 2026-12-31 (`git show 826a53fe:docs/src/requirements/requirements-definition.md`), with the snapshot of the founding text, and names §2.4. The same with `git show 1692dbe0:docs/src/identity/v1-direction.md`, and it names I2, I5 and the section *Who it is for*. **These are the real cases. A check that would not have caught
   them is not accepted.**
3. An identifier without a status in its row fails. A *Held* row that names a test which does not exist fails. So does a *Held* row that names nothing, one that refers to a rule which is not *Held*, and a *Partly held* row with an empty last cell. The check prints how many rows it resolved, by kind.
4. A link to a section that does not exist fails, for a heading and for an `id`. The derivation of anchors is tested against the built book, and not only against itself.
5. All of it runs in `consistency-check --all`, on Linux and in CI, without the network, and in less than a second.
6. `assurance/documentation-audit.md` moves these points from *What nothing checks* to *What a program checks*.

*Three prototypes in Python were used for the audit, and found real faults. They are not a part of the repository. The dev team gets them with the handoff, as a source of cases and not of code.*

## What the check changed

For each decision I asked what it keeps that should not be kept, and what a person could misunderstand (2026-12-31).

| Where | What it said first | Why that was not good enough |
|---|---|---|
| D1 | A command writes every entry that changed, with one decision for all | One command would have accepted a change that nobody meant to make. That is how the words were lost before |
| D1 | The decision must be a file that exists | Any file would have done |
| D1 | *Gone* was the same as *never there* | A number that is used again gives an old reference a new meaning |
| D3 | Where all rules of a table have the same status, it stands in a paragraph above it | An exception, made for six tables of my own. The first of these rules that is built would have needed a new table. They have the two columns now |

## Amendment 1 — 2027-01-02, by the architect, at the review of the work

Requirement 1 says that a statement cannot leave the book, or change its words, unseen. The first version of the check did what D1 and D2 say, and a statement could still do both. Each of these passed when I tried it. **The first two are my own exceptions, in this RFC and in its handoff.**

| What I did | Why the check was silent | Now |
|---|---|---|
| Took the longest line out of `internals/design-philosophy.md`, the page with the six principles | D2 let a page without numbers be excused by name, with a reason | **No page is excused.** On a page of the verdict `normative` without numbers, each section is an entry under its heading, as on the direction page. A paragraph that begins with *Today:*, and a section whose heading says *today*, are free, as the columns are |
| Wrote `CAP-003 (withdrawn, optional)` in the first cell | The handoff said that the text of a rule is only the cell *What must be true* | What stands in the first cell after the number is words. So are the older names of the rule |
| Changed the column title *What must be true* to *What would be good* | The titles of columns were not read | The title of a guarded column is part of the words of each of its rows |
| Put a rule in `<del>`, or a whole table in an HTML comment | HTML was taken off before the words were compared | On a normative page only `<a id="…">`, `</a>` and `<br>` are allowed outside code. Anything else in HTML fails |
| Changed a rule, and wrote its new digest into the file by hand, still as `founding` | The seal covered the numbers and not the digests | The seal covers each entry as a whole |
| Took the line of a retired rule out of the file by hand | The seal did not cover it | The same |
| Added an entry by hand as `founding`, and then accepted another rule with the command | The command wrote a new seal without looking at the old one | The command refuses a file whose seal is not right |
| Wrote *Held* beside one word in code font that names nothing | A plain word that is not found was not judged, and nobody asked whether anything else was | A row says what holds it when **at least one** of its names is found. `TRAP-002` was a real row of this kind |

**What the seal is:** it shows that a file was changed by hand. Whoever wants to get round it can, and then the difference shows the seal too.

**What is still open, and stays with the review:** a sentence above a table of rules, and a row without a number. The check prints how many such lines each page has.

## Amendment 2 — 2027-01-02, by the architect, at the review of the corrections

**What *Held* means could be changed without being seen.** The dev team found it: the table that says what the status words mean stood in `design-rules/README.md` under the heading *The Today column*, and a section whose heading says *today* is free. The meaning of a status word is no news of today. It is what every row of the rules rests on.

So the section has a heading of its own, *What the status words mean*, and is an entry of the page `design-rules/README` like the others. The rule about headings stays as it is. *What is proved today*, in the Proof Policy, stays free: it is the list of what exists, and what has to be proved before a release is in the other sections.
