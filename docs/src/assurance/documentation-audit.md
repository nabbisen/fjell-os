# Documentation audit

How this project's documentation is kept organised, how it is kept true, and what no instrument can promise about either. It
replaces the audit of 2026-09-16, which is kept as [a historical record](../history/documentation-structure-audit.md): that page
measured the tree on one day, went stale in the directory it described, and was wrong about the corpus for months while four
green subchecks sat beside it. **This page states no count of pages.** A count is printed by the subcheck that holds it.

## The shape

Every page is under `docs/src/`, and every page there is reachable from [`SUMMARY.md`](../SUMMARY.md). Nothing in `docs/` outside
`docs/src/` is a Markdown page. The four files a visitor to the repository meets first stay at the repository root, outside the
book, and are declared by name in `book_structure.rs` (`ROOT_PAGES`). The build output, `docs/book/`, is ignored by `.gitignore`.

| What it holds | Where it lives |
|---|---|
| decisions | `adr/`; a replaced decision is under `adr/superseded/` |
| a record of one moment | `history/` (and, by the same rule, `adr/superseded/`) |
| a procedure or a reference | the chapter it belongs to |
| the RFC corpus, errata and answers | `rfcs/`, outside the book |
| release records and data a tool reads | `releases/`, outside the book |

A page under `history/` or `adr/superseded/` carries a `**Status:**` line in its first lines, saying that it is kept for the record.

## What holds it, by name

Each of these is a subcheck of `cargo xtask consistency-check`, and each prints its own figures when it runs:

- `summary-completeness`: every page is listed in `SUMMARY.md`, and every entry there resolves.
- `prose-in-the-book`: no Markdown page lives in `docs/` outside `docs/src/`, other than the declared root pages.
- `no-stub-pages`: a page whose body only points at a file outside the book is either the real document or is not a page.
- `unique-doc-directory-names`: no two directories under `docs/`, and none against a repository-root directory, share a name.
- `historical-status-lines`: a page in a historical directory says so.
- `doc-links`: a relative link resolves.
- `doc-counts`, `version-currency`, `standards-mapping`, `readiness-summary`, `closed-erratum-prose`: the figures, versions, rows
  and statements about errata that each of them reads out of an exact place in a page.

## What none of them reads, and what is done about it

**No instrument reads whether a page is true.** `doc-counts` says why a general check of every asserted number cannot be built: most
numbers in the documentation are measurements, examples or history, with no single source of truth to derive them from. A path
that resolves is not a row that is still true.

So the project does two things instead, and says how far they reach.

**1. A verdict for every page.** [Page verdicts](./page-verdicts.md) lists every page under `docs/src/` with one of two verdicts and the
reason for it:

- **claim-bearing**: the page says how a mechanism behaves, or states a figure about the tree, a name, a path or a command. It is read
  against the code, a test or a command that was run.
- **not**: the page is a record of its moment, an index, a template or a glossary, and states no behaviour of its own. Such a page is
  read for its pointers only.

The population is read from the tree; the verdict is a reader's judgement. **That is the bound of this pass: a page wrongly called
*not* is dropped silently and looks the same as one that was read.** A page wrongly called *claim-bearing* costs reading time and
nothing else, so the exclusions are the part that gets a second reader.

**2. A stamp on every claim-bearing page.** A claim-bearing page carries one line,

    **Read against the tree at:** <milestone>

meaning that someone compared its statements with the tree of that milestone. The `page-stamps` subcheck holds that the line is present
on every claim-bearing page, once, with a version in it, and absent from every page that is not; that every page has exactly one
verdict and every verdict a page; and it prints how many claim-bearing pages were last read before the newest release, and which is
the oldest. **It reads a date. It does not judge whether the page beneath the date is true**, and a stamp can be present on a page
that is wrong. What it closes is the unknown: the difference between *nobody can tell when this was last true* and *this was read at
that milestone*.

## What this does not do

- It does not make a page true, and a page can go stale the day after it is stamped; the stamp makes visible how long ago that was.
- It does not read `rfcs/`, `CHANGELOG.md` or `releases/`, which are records.
- It does not judge whether a page is well written.
- Exit criterion 8 of [the release cycle](../releasing/v0-release-cycle.md) is not widened by it: the stamps give a cut a list of pages
  last read before the current milestone, derived and not typed.
