# Developer Handoff — RFC-0.57-011

**Governing RFC:** [RFC-0.57-011](../../proposed/RFC-0.57-011-a-requirement-cannot-be-lost-or-reworded-unseen.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Proposed, 0.57)
**Audience:** implementation model

**Do not start before the status says *Accepted*.** It comes after RFC-0.57-012, which changes the *Today* column of many rules.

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
- Some tables have two columns, and one word in the paragraph above them: `CFG`, `PWR`, `SNAP`, `SYNC-EXT`, `FRESH`, `PROV`, `EXPORT`, `FLEET`, and one row each of `POL-M6` and `POL-M8`. One paragraph names an exception inside its table (`SYNC-EXT-003` is *Replaced*).

## The file

- **The check only reads.** A command writes the file, and it asks for the decision: without `--decision <RFC, ADR or founding>` it refuses. With it, it writes the entries whose words changed, and prints each with the old and the new digest.
- One entry, one line. A person reviews the difference.
- The first file: everything from the internal designs of 0.1.0 and the founding requirements is `founding`. A rule that names an RFC or an ADR in its own text rests on that one. For what is left, send me the list.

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

**Next:** the release candidate of 0.57.0, if the project owner wants the release.
