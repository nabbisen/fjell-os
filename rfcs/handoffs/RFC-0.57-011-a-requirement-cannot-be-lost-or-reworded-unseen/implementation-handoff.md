# Developer Handoff — RFC-0.57-011

**Governing RFC:** [RFC-0.57-011](../../accepted/RFC-0.57-011-a-requirement-cannot-be-lost-or-reworded-unseen.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Start when I have accepted your work on RFC-0.57-012.** It changes the *Today* column of many rules. The project owner accepted both RFCs on 2026-12-31. The check that they asked for changed two of the five decisions here, so read the RFC again if you know the proposal.

| | |
|---|---|
| **Yours** | The check `normative-text`, the command that writes its file, the file itself, the part of `doc-links` for sections, and what `assurance/documentation-audit.md` says about both |
| **Not yours** | The words of a requirement or of a rule. When the check shows that two pages disagree, send me both |

## What there is to read

These are the numbers of today, so that you can see whether your reader finds everything. The tool derives them, and does not contain them.

| Page | How a statement is numbered | How many |
|---|---|---|
| `requirements/requirements-definition.md` | A heading: `FR-…`, `NFR-…`, `C-…`, `AC-…`, or a section number | 60 and 43 |
| `design-rules/*.md` | The first cell of a row | 477 on 8 pages |
| `contributing/tests-and-checks.md` | The first cell of a row | 23 |
| `identity/v1-direction.md` | `I1` to `I8`, `P1` to `P4`, `A1` to `A4`, in the first cell. **And each section, by its heading** (D2) | 16, and 7 sections |
| `releasing/v1-non-goals.md` | `N1` to `N20`, `N24` and `N25` in a heading, `N21` to `N23` in a cell | 25 |
| `abi/policy.md` | `S1` to `S9` | 9 |
| `internals/design-philosophy.md`, `assurance/proofs/proof-gate-policy.md`, `abi/ipc-register-layout.md`, `design-rules/README.md` | **No numbers.** Name each with a reason, or ask me for numbers | |

## Where a simple reader goes wrong

- **One cell can hold several numbers:** `VERIFY-001 (VERIFY-INV-001, decision SEC-03 of 0.21.2)`. The first is the rule. The others are older names of the same rule, and they are unique too.
- **A number after the word *founding* is no name of this rule.** `LEASE-001 (LEASE-INV-001; founding LEASE-002)` says that the founding design used the number 002 for it. `LEASE-002` is another rule here, in the next row. The same holds for what follows *decision* and *RFC*.
- A cell can hold a range: `X-001 to X-005`.
- **The text of a rule is only the cell *What must be true*.** The columns *Today* and *Held by* change with every repair, and no decision is needed for that.
- The text of a requirement goes from its heading to the next heading of the same or a higher level. The text of a non-goal does, too.
- **The text of a section of the direction page is what no number on the page covers.** The columns *Held today?* and *Today* change with the code, and are not part of it. What stands before the first section counts as a section, without the line *Read against the tree at*.

## The file

- **The check only reads.** A command writes the file. It takes the identifiers and the decision by name, and refuses without one of them: *accept AUD-013, decided in RFC-0.58-001*. It writes those entries and no others, prints each with the old and the new digest, and lists what else differs. **There is no way to accept everything.**
- It refuses a decision that does not exist, one that does not name the identifier, and `founding`.
- A rule that goes leaves its line behind, marked *retired*, with the decision. Its number is refused for a new rule.
- One entry, one line. A person reviews the difference.
- **The first file is written once, and by another way,** which is gone afterwards. Everything from the internal designs of 0.1.0 and the founding requirements is `founding`. A rule that names an RFC or an ADR in its own text rests on that one, also when that is older than the number. For what is left, send me the list.

## The cases that have to be caught

`git show 826a53fe:docs/src/requirements/requirements-definition.md`, compared with the digests of the text as it stands now, must be refused, and the message must name §2.4. If it is refused for another section only, the check does not do what it is for.

`git show 1692dbe0:docs/src/identity/v1-direction.md`, in the same way: refused, and the message names I2, I5 and *Who it is for*. At that commit two invariants had lost a word, and the list of machines that Fjell OS is not aimed at was gone.

## Links to a section

- `procedure_exercised.rs` has a `slug` that follows GitHub's rule. **mdBook's rule is not the same.** Compare with the built book, on a heading with a dash, a slash, a code word and an umlaut.
- A page can also set its own: `<a id="row-12"></a>`.
- The audit counted 5,146 links on 208 built pages, and none was dead. If you find one, look at your reader first.

## The three prototypes

`.git-exclude/documentation-audit-2026-12-31/prototypes/`: `check_ids.py`, `check_names.py`, `anchors.py`. **They are cases, and not a design.** They look for text, know nothing about aliases after *founding*, and `check_names.py` accepts a name that occurs anywhere.

## What I need back

For each criterion, the output that shows it. The numbers of the table above as your reader counts them, and an explanation for each difference. And the list of rows that the check refused at first, with what was wrong in each.

**Next:** the release candidate of 0.57.0. The project owner has allowed you to prepare it. I send you the work order when I have accepted both RFCs.

---

# Review of `ef258fea`, 2027-01-02: one round of corrections

**The work does what the RFC and this handoff asked, and the links to sections are accepted as they are.** I then looked for a way to lose a requirement in spite of it, and found eight. Two of them come from what I had written. [Amendment 1](../../accepted/RFC-0.57-011-a-requirement-cannot-be-lost-or-reworded-unseen.md#amendment-1--2027-01-02-by-the-architect-at-the-review-of-the-work) has each of them, with what I did and what the check has to do instead.

## What to change

1. **Every normative page is guarded.** `[pages-without-identifiers]` goes, in the file and in the code. `SECTIONED` is no list any more: a page is read by its sections when it is the direction page or when it has no number. Free there: a paragraph that begins with `*Today:*`, and a section whose heading has the word *today*. A normative page with neither a number nor a section fails.
   A decision that changes such a section has to name **the page and the heading**. *The contract* alone can stand in any text.
2. **The words of a row** are: what its first cell says after the number, and each guarded cell with the title of its column.
3. **HTML on a normative page,** outside code: `<a id="…">`, `</a>` and `<br>` are allowed. Any other tag, and a comment, fails with the page and the line. It is a list of what is allowed, and not of what is refused.
4. **The seal covers every entry with all its fields,** also the retired ones. It is called `seal`. The check and the command both refuse a file whose seal is not right, and the command writes nothing then.
5. ***Held* and *Met* need at least one name that is found.** `resolved_here` is counted in `resolve` and thrown away; it is the number to ask for. I have repaired the one real row, `TRAP-002`.
6. **A row with a number of the long kind (`X-001`) stands in a table whose first title is `Rule` and that has a column *Today*.** If not, it fails. Today a table with another first title gives its rows no status, and the check says nothing about it.

**The first file is written once more.** That is allowed because it has not reached `main` on GitHub. Show that only what has to change did: the same identifiers as in `ef258fea`, the same decisions except those that the table below changes, plus the new sections, compared by a parser and not by eye. The new sections are `founding` in `internals/design-philosophy.md`; on the other three pages they rest on the decision that the status line of the page names, and are `founding` where it names none.

`assurance/documentation-audit.md` and the head of the file say what is true afterwards.

## Your questions

| Question | Answer |
|---|---|
| `CHECK-003`, `CHECK-006`, `CHECK-015` | `founding` is right. I wrote them down from the practice of the project, and no decision made them. The word says only that the rule is older than the file |
| 34 rules that name several decisions | Keep the list. Each of them is named in the words of the rule, so the list claims nothing that the page does not |
| Seven rules whose decision stands in another cell | Keep `founding`, except where the last row of this table gives a decision (`LEASE-001`, `KEY-011`). That cell says who changed or replaced the rule, and not who made it |
| The decisions of whole pages, and the 113 requirements | As you have them |
| *Met* rows with weak evidence | `NFR-VER-003` is now *Partly met*: the states are types, and a task's state is set at 19 places with nothing that says which change is allowed. `CapKind` was no state. `NFR-MNT-004` stays *Met*: the requirement asks for documents that explain the decisions, and not that they came first. `NFR-COMP-001` stays *Met*: it is a rule about a choice, and N1 is that choice. The other eight are right |
| The difference of one row | Yours is right. I counted wrongly |
| The innermost entry owns the text; the limit of 60 lines; names that are fields | Accepted |
| *(you did not ask)* A sentence above a table can name the decision of its rules | **Use it, where the rule names none itself.** There are five: in `authority.md`, *Dropping a capability* (RFC 032) and `LEASE-001` to `LEASE-006` (RFC 033); in `kernel.md`, *DMA* (RFC 036); in `audit.md`, *What must be visible, and where* (RFC 041); in `trust-and-recovery.md`, *Keys*: `KEY-011` to `KEY-014` (RFC-v0.17-001), and for the other keys the list of both RFCs that the sentence names |

One sentence of your request is not so: the column *By* of the semantic tables **is** guarded. I changed it, and the check failed. That is as it should be.

## What I need back

- The cases of the amendment's table, each on the real pages in a scratch copy: the check fails, and names the number, or the page and the line. And one change that has to pass: a *Today:* paragraph of the philosophy page.
- Criterion 2 again, because every digest is new.
- A test for each of the six points, and for each one the mutation that makes it fail.

**Next:** the release candidate of 0.57.0. I send the work order when this is accepted.

---

# Review of `8085e99a`, 2027-01-02: accepted

All six points are done. I ran my own cases again on the corrected work, with nine new ones: each way from the amendment's table fails now, with the number or the line, and a changed link target and a changed *Today:* paragraph pass. The first file holds the same 674 identifiers, and 34 decisions changed, those of my table.

**Your two questions.** The meaning of the status words must not be free: you were right to ask. I gave the section a heading of its own (Amendment 2) and recorded it with your command, as the first entry after the first file. *What is proved today* stays free.

Your readings (a decision names the page and the heading in one paragraph; a `README` is named by its path; an autolink in angle brackets is refused) are accepted.

**Next:** the release candidate of 0.57.0. The work order is a file of its own.
