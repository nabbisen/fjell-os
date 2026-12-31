# How This Documentation Is Kept

**Read against the tree at:** 0.57

Who may change which page, what to do when a page and the code disagree, what is checked by a program, and what nobody checks but you.

## Four kinds of statement

| Kind | Where it lives | Who changes it | How you know it |
|---|---|---|---|
| **1. What must be true** | [Requirements](../requirements/requirements-definition.md), [Direction and Identity](../identity/v1-direction.md), [Non-Goals](../releasing/v1-non-goals.md): the owner's.<br>[Design Rules](../design-rules/), [Rules for Tests and Checks](../contributing/tests-and-checks.md), [Design Philosophy](../internals/design-philosophy.md), [Interface Stability](../abi/policy.md), [IPC Registers](../abi/ipc-register-layout.md), [Proof Policy](./proofs/proof-gate-policy.md): by an RFC or an ADR | **A decision only** | `**Status:** Normative` at the top |
| **2. How it works today** | [External Design](../external-design/), [Known Limitations](../releasing/v1-limitations.md), the guides, the *Today* columns on the pages above | Whoever changes the code, in the same commit | `**Read against the tree at:** 0.57` |
| **3. Why it is so** | [Architecture Decisions](../adr/), and `rfcs/` outside this book | Nobody. A new decision replaces an old one | `**Status:** Accepted`, or *Implemented* |
| **4. What happened** | [Records](../history/), `rfcs/ERRATA.md`, `releases/` | Nobody. A correction is added with its date | `**Status:** Historical` |

**One fact has one home.** Every other page links to it. A page that repeats a table from somewhere else is the page that will be wrong next year.

## When a page and the code disagree

**One of them is wrong. Decide which, before you change anything.**

| The page says | Then | Do |
|---|---|---|
| what **must** be true (kind 1) | The code is wrong, or the requirement is. **It is never right to change the page so that it fits the code** | Set its *Today* column to what is true. Then fix the code, or file an erratum and a row in [Known Limitations](../releasing/v1-limitations.md), or bring the change of the requirement to a decision |
| how it **is** (kind 2) | Look for the rule behind it first: is this the design that was decided? | If it is, correct the page. If it is not, the code is wrong, as above |
| what was **decided or happened** (kinds 3 and 4) | Nothing is wrong. It was so then | Leave the text. Add a dated note if a reader could be misled |

This rule exists because it was broken. Until 0.57 a page could only be *read against the tree*, so whatever differed from the code was corrected to match it. **Requirements were rewritten that way** (Errata E-199), and
nobody noticed that 328 of the 372 design rules of the first version were in no page at all.

Before a page is deleted or merged, go through it line by line and find the new home of each statement. What has none is either wrong, or about to be lost.

## What a program checks

`cargo xtask consistency-check --all` runs on every push. These parts of it read the documentation:

| What | Check |
|---|---|
| Every page is in the sidebar, once. No page is outside the book | `summary-completeness`, `prose-in-the-book`, `no-stub-pages`, `unique-doc-directory-names` |
| Every page has a kind, and says so on its own first lines | `page-stamps`, `historical-status-lines` |
| Links between pages lead somewhere, on disk and on the published site | `doc-links` |
| The system calls and errors, the services, the commands and the examples in the SDK pages are those of the code | `syscall-doc`, `service-table`, `xtask-commands`, `sdk-examples` |
| Every accepted defect has a row in Known Limitations. No page still reports one that is closed | `errata-limitations`, `closed-erratum-prose` |
| The threats, the standards table and the readiness table agree with what they cite | `threat-model`, `standards-mapping`, `readiness-summary` |
| Numbers, versions and the release history on the front pages | `landing-page`, `doc-counts`, `version-currency`, `changelog`, `roadmap-currency` |
| Status and folder of each RFC, of its handoff and of its errata | `rfc-policy`, `rfc-status-folder`, `handoff-status`, `errata-tracking` |

## What nothing checks

- **Whether a page is true.** A stamp says when somebody last compared the page with the code. It does not say that they were right, and the page can be wrong the day after.
- **Whether the kind of a page is the right one.** [Page Verdicts](./page-verdicts.md) is a list of judgements. A page that is wrongly called a record is never compared with the code.
- Links to a section of a page (`page.md#section`). Paths and names in backticks, numbers in the middle of a sentence, and the number of a step or a section that another page cites.
- **Whether every requirement and every design rule still has a home**, and whether the test that a rule names still exists. A check for this is decided, and not built yet (RFC-0.57-011).
- Comments in the code.

## Adding, changing and removing a page

1. Decide which kind it is, and which question of a reader it answers. If another page answers that question, extend that one.
2. Put it into `docs/src/SUMMARY.md` and [Page Verdicts](./page-verdicts.md).
3. Give it the line of its kind: a stamp, or a status.
4. **When a page is moved or merged**, add its old address to `[output.html.redirect]` in `docs/book.toml`. The book is public, and people link to it.
5. Build it and read it: `mdbook build docs`.

Write short sentences for somebody who has never seen the project. Say first what the page is about, put facts into tables, and leave out how the page came to be: that is in the history of the repository.
