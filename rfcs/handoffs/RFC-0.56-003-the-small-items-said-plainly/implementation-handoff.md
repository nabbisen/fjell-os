# Developer Handoff — RFC-0.56-003 Item A

**Governing RFC:** [RFC-0.56-003](../../accepted/RFC-0.56-003-the-small-items-said-plainly.md)
**Milestone:** 0.56
**Status:** inherited from the governing RFC (Accepted, 0.56)
**Audience:** implementation model

| | |
|---|---|
| **Line** | 3 of 4 in milestone 0.56 |
| **Scope** | **Item A only — D1, D2, D3, D4**, and Item A's four acceptance criteria |
| **Depends on** | lines 1 and 2, both **complete and pushed** (RFC-0.56-001 at `06576c8`, RFC-0.56-002 at `7625149`). Item A is independent of both and its files are disjoint from theirs |
| **Not yours** | **Item B (D5-D8)** — the Pages remedy. It is line 4 and is **gated on the owner filing the Pages defect**, which has not happened. Do not touch `.github/workflows/`, `v1-limitations.md`'s Pages row, or anything in Item B's decisions |
| **Not yours** | released records `0.21.3`-`0.55.0` — not back-filled, not rewritten (D3); the register; whether §4's thirteen items are the right thirteen (the RFC says so) |

**On the RFC's shape.** RFC-0.56-003 carries two unrelated items under one number, and whether it splits —
Item B becoming `RFC-0.56-005` — is an open question for the owner. **It does not affect you.** This handoff
is Item A's, the schedule already treats the items as separate lines, and a split would rename Item B's
future RFC without touching anything here.

## §0 What makes this line different

**The instrument you build will bind the next release record, which the architect writes.** Its floor is
`0.56.0` (D3), so it governs the very cut it ships in. That is deliberate pressure, not an accident of
scheduling — and it means a shortcut here is a shortcut the architect pays for first.

**It is also the fourth instance of a pattern this project has run three times.** `release-records` already
prints five parts; you are adding a sixth, and two of the five (criterion 9, exit criteria) were each built
*after* a record omitted something. Read all five before writing one: the house style — a floor, named
exemptions that go stale, and a PASS line that states what it does not cover — is not advice, it is what
the existing parts do, and acceptance 1 requires yours to do it too.

## §0.1 Figures, re-measured at `6dee33a` before this was written

The RFC measured on 2026-12-07. I re-ran every measurement; **all of Item A's figures hold.**

| RFC's figure | At the tip |
|---|---|
| §4 item 9 at `release-handoff.md:419-420` | **still `:419`** — I edited that file last round, but downstream of §4 |
| §4's numbered items are the population | **13**, numbered `1.`-`13.` with no gaps, each matching `^[0-9]+\. ` |
| nine records score 0 on both probes | **confirmed exactly**: `0.42.0`, `0.43.0`, `0.44.0`, `0.49.0`-`0.54.0` |
| six of them consecutive | **confirmed**: `0.49.0`-`0.54.0` |
| controls `0.33.0`-`0.41.0` ≥ 1, `0.45.0` = 6, `0.55.0` = 9 | **all confirmed** |
| `release-records` prints five parts | **five**: structure, criterion 9, exit criteria, closes claims, cut review |
| nothing in the tree mentions the clean clone | **still nothing** that reads it; see trap 1 |

**One figure of mine you may see elsewhere and should not reuse.** The schedule says *"18 of the 35 release
records carry no clean-clone result"*. That is the count over **all** records; the RFC's **nine** is the
count **since the requirement entered the document** (2026-09-16). Both are true of different populations.
Item A is about the nine. If you quote a figure, say which population it is over.

## §0.2 Traps

**1. You are writing the first parser of `release-handoff.md`, and a parser that finds nothing passes
everything.** Three modules name that file — `cut_review.rs:23`, `release_records.rs:7`,
`release_records_gate.rs:301` — and **all three only mention it in a comment. No instrument reads it.** So
if your §4 parse returns an empty list, every record trivially carries an anchor for every one of zero
items and the part is green while checking nothing. **The PASS line must name the count it read** (acceptance
1 requires this), and a parse that yields an implausible count should **refuse**, not proceed. This is the
*check that passes on evidence it supplies itself* shape, and it is the one way this line fails silently.

**2. Acceptance 3 is the control that D2 is real, and it is not optional.** Adding a fourteenth item to §4
in a scratch tree must turn the check red for `0.56.0`. If it does not, the population is not derived
however the code is written. Run it, record it, and keep the scratch tree out of the repository.

**3. A written floor, with the written reason.** D3 is explicit, and `cut_review.rs` is the precedent: its
PASS line says *"the WRITTEN floor 0.55.0 (not derived: a floor derived as 'the first record to carry the
field' is satisfied by nobody ever carrying it)"*. Do not derive this one. Criterion 9 and exit criteria
derive theirs because a record already satisfied them; **nothing satisfies this one yet, which is exactly
why deriving it would make it unsatisfiable.**

**4. Nothing is at or above `0.56.0`, so your part will pass by looking at nothing — say so.** Line 2 hit
this and answered it well; copy the shape. Its cut-review part prints *"NOTHING WAS ASKED TO RESOLVE in
this tree -- no record is yet at or above that floor, so this part passed by looking at nothing; the
control is the unit tests that run the same judgement on a constructed record."* A green that means
"nobody asked" must not read as a green that means "everybody complied".

**5. Presence is not truth, and the PASS line must concede it.** D1 is presence of an anchor, not a
judgement of content: **a record satisfies it by writing the words.** The RFC says this cannot be fixed and
requires the PASS line to admit it. What the part removes is the *silent* omission. Every existing part
concedes its own limit in the same place — read their `NOT covered:` clauses and write yours as plainly.

**6. The anchor's form is yours to design, and to state.** The RFC asks for *"a nameable anchor for every
one of §4's enumerated items"* in *"the shape `exit_criteria` already uses for an evidence cell"*, and does
not fix the form. Choose one, make it work for all thirteen items rather than only the easy ones, and
**state it in the review request as a decision I can reverse** — the way line 2's implementer did with
`**Cut review not in this tree:**`. A form that works for item 9 and is unusable for item 3 is not a form.

**7. Do not touch a released record to make your own check green.** If a record at or above the floor ever
lacks an anchor, that is D4's exemption with a reason, not an edit. `0.55.0` is below the floor and is not
asked at all.

## §0.3 Settled, do not re-litigate

- The floor is `0.56.0` and is written (D3). Records below it are not asked and not back-filled.
- The population is §4's numbered items, read from the document (D2). A count typed into the checker is the
  **E-125** shape and is refused.
- An omission is an exemption with a reason that goes stale (D4), in `CRITERION_9_EXEMPTIONS`' exact shape
  (`release_records_gate.rs`): hand-written, a reason each, and red once no longer true.
- The part does not verify a clean clone was run, and does not judge whether §4's thirteen are the right
  thirteen.

## §1 Order

Run the host tiers (`cargo xtask test-all --no-qemu`) between stages. **One full `test-all` is bought for
the tip; no QEMU run is needed** — nothing here touches a tier, a prebuilt or a promoted log. Say so rather
than running one.

1. **The §4 parse**, with the count it read exposed, and a test holding it to the current document (13
   items, numbered without gaps). Make the implausible-count refusal part of this stage, not an
   afterthought.
2. **The anchor form** and the presence judgement over a record's text, as a pure function with the floor
   injected, the way `cut_review::evaluate` takes `published` — so a test can state what a constructed
   record contains.
3. **The sixth part of `release-records`**: the floor, the item count, the exemptions, and the
   `NOT covered:` clause.
4. **D4's exemption list**, empty today, with a test that a stale entry fails.

## §2 Required demonstrations, each with a control

| # | Show | Control |
|---|---|---|
| 1 | a constructed `0.56.0` record missing item 9's anchor is **red**, failure text quoted | the same record with the anchor **passes**, and the PASS line says which items it read |
| 2 | a fourteenth item added to §4 in a scratch tree turns the check **red** for `0.56.0` (acceptance 3) | removing it again turns it green, so the redness came from the population and not from the edit |
| 3 | the PASS line names the item count **read from the document** | a scratch `release-handoff.md` whose §4 is unparseable makes the part **refuse**, not pass |
| 4 | `0.55.0` and every earlier record are **unchanged** and not asked | a constructed `0.55.0` record missing every anchor still passes, because it is below the floor |
| 5 | a D4 exemption that is no longer true **fails** | the same exemption while still true passes |

## §3 Prohibited

- Editing any file under `releases/`, `rfcs/ERRATA.md`, `docs/src/releasing/v1-limitations.md`,
  `crates/fjell-os/README.md`, or `.github/workflows/`.
- Anything in Item B's scope (D5-D8).
- A count of §4's items typed into the checker, or a hardcoded list of item titles.
- An exemption list used to make today's tree green.
- A text scan of a source file as a guard — line 1 removed one for cause (E-014's shape).

## §4 Required evidence in the review request

1. `consistency-check --all`, `cargo fmt --all --check`, `test-all` (full, at the tip), `test-all
   --no-qemu`, `repro-check --skip-build`, `abi-snapshot --verify`.
2. The five demonstrations with their controls, as transcripts.
3. A mutation table: a named RED test per row, **GREEN rows reported as GREEN**, and a compile error
   recorded as **INVALID** and re-run rather than counted. Both previous lines did this correctly.
4. **The anchor form you chose, stated as a decision I can reverse**, with what it does for the awkward
   items (1, 3-8, 11, 12), not only item 9.
5. The full `release-records` output at the tip, so I can read the sixth part beside the other five.
6. What you consider still open.
7. **Anything in this handoff you found to be wrong.** Line 1's implementer corrected a figure I had
   measured with the instrument the line was commissioned to replace; line 2's corrected a premise I had
   asserted about a subcheck without reading it. Both were right to.

## §5 When done

Write `.git-exclude/review-requests/review-request-0.56-003.md`, hand the owner that one path, and do not
push. The review is the gate on the shared branch.

---

## Round 2 — 2026-12-16, after reviewing `bcb1c6f..9975166`

**Verdict: ACCEPTED with one correction.** Record: `.git-exclude/reviewed/review-record-0.56-003.md`.
The anchor form is **ratified**, both of your reversible decisions stand, and D2 is real rather than
asserted — `release_records_gate.rs:72` reads the handoff from disk and no item list, count or title
appears anywhere in the checker.

### A1 — the A5 class survives in three other spellings

Your own refusal message for an `N)` item states the principle: *"a style this parse does not read, so those
items would be silently left out of the population and every record held to fewer"*.
`numbered_at_margin` requires `". "` exactly and `other_numbering` requires `") "` exactly, so a fourteenth
item written any other way is **neither read nor refused**. Run against the real `items_of_handoff`, on a
§4 of thirteen good items plus one more:

| Fourteenth item written as | Result |
|---|---|
| `14.A fourteenth item.` (no space after the dot) | **`Ok`, 13 items** — the document has 14 |
| `- A fourteenth item.` | **`Ok`, 13 items** |
| `**14.** A fourteenth item.` | **`Ok`, 13 items** |

This is **A5 in a different spelling**: a non-final item in an unread style trips the contiguity check, and
a **final** one does not. Your own diagnosis of A5 — that the gap check was answering for the `)` check —
is exactly right, and this is its unfinished half. It defeats D2 for those inputs: the point of reading the
population from the document is that adding an item turns records red, and added as a dash bullet it does
not.

**Remedy: close the rule at the left margin rather than enumerate spellings.** Within §4, refuse a
left-margin line that begins with a digit but does not parse as `N. `, and refuse a left-margin list marker
(`- `, `* `, `+ `). **I measured that this is green on today's §4**: of its 66 non-blank lines, 22 are at
the left margin — one intro sentence beginning *"The release record at …"*, the thirteen items, and the
closing prose — and 44 are indented continuations, which the rule does not touch. No dash bullets, no
bold-numbered items. So it is not an exemption list on an honest tree.

**Required evidence:** each of the three spellings above refusing, a control that the house style still
parses to 13, and `consistency-check --all` green. **No full `test-all`, no QEMU run** — nothing here
touches a tier, a prebuilt or a promoted log. Note that `docs/src/releasing/release-handoff.md` changed
under B1 below, so re-read §4 rather than working from a cached copy.

### A2 — ratified, do not revisit

The anchor form (the `## Required evidence` table keyed by item number, `is_evidence` reused); pricing item
7's conditionality as `n/a -- <why>` so **the reason is the anchor**; naming the header line for item 13
rather than assuming every item has a heading; and `Exemption { version, items, reason }`, whose per-item
staleness is stricter than `CRITERION_9_EXEMPTIONS` and right for the reason you gave. **Your "not done and
reversible" — the cell is not resolved against the record — stands as you left it**: resolving it is a
judgement of content beyond D1, and it would need a per-item exemption by form, which is the shape this
line exists to avoid. Not wanted.

### B1 — done, and your parenthetical was the sharp part

§4 now documents the form, as you said it must, because a cutter reads §4 and the table was described only
in a module doc and a PASS line. **Your warning that the sentence must not begin `N. ` at the left margin —
a document explaining the rule can break it — is the detail that made it worth doing carefully.** It is
left-margin prose (also safe under A1's remedy, which would refuse a list marker there), and I verified
after writing it that the part still reads **13 items, numbered 1-13**.

### B2 — my handoff contradicted itself, and you read it the sensible way

§1 said *"One full `test-all` is bought for the tip; no QEMU run is needed"* while §4.1 asked for
`test-all (full, at the tip)` — **and a full `test-all` runs the QEMU tiers.** I meant "no additional
per-profile `qemu-run`" and wrote something that cannot be read that way with certainty. The wording was
mine and it was wrong; your one full run was the right call. §0.1's "five parts" reading six is your own
change, not an error.

---

## Round 3 — 2026-12-16, after reviewing `c8e911a..b547b45`

**Verdict: ACCEPTED. A1 is closed. One clause remains (A2), and it is the last thing asked of this line.**
Record: `.git-exclude/reviewed/review-record-0.56-003-round-2.md`.

Verified against the real `items_of_handoff`: all three spellings **refuse**, the house-style control reads
**14 items** — so the refusal comes from the spelling and not from the addition — and the repository's real
§4, re-read after my B1 edit, reads **13, numbered 1-13**. You added the bold-number class because my own
table listed it and it begins with neither a digit nor a marker: correct, and I had named a remedy that
would not have covered one of my own examples.

**B4's GREEN was handled the right way.** You established the margin guard was redundant, deleted it, and
re-posed the mutation against the property instead of recording a GREEN row. Third time you have turned a
GREEN into information.

### A2 — disclose the bound in the PASS line

The part reads *"READ FROM THAT DOCUMENT (a parse that finds none, or numbers them with a gap, refuses)"*,
and its `NOT covered:` clause names presence-versus-truth and whether §4's items are the right ones.
**Neither mentions the look-alike rule or its limit**, so a reader takes the population to be reliably the
document's. Add one clause naming that the look-alike rule is a **closed list** and that an unrecognised
spelling of a **final** item would be unread. Every other part states its own limit in its PASS line; this
one states two of its refusals and is silent about its weakest point.

**Required evidence: the amended line, `consistency-check --all`, `fmt`.** Nothing else — no test, no
mutation, no `test-all`.

### Your open question, ruled: keep the closed list; do not build the stronger rule

I found the four spellings that still escape — `(14) …`, `#14 …`, `| 14 | … |`, `Item 14: …`, each unread as
a final item — so your disclosure is accurate and I add one to it. **But "refuse all non-letter starts" is
red on an honest tree today.** §4 holds five left-margin lines beginning with neither an item nor a letter:
three are **mine**, from the B1 prose I wrote last round (a wrapped line starting `` ` ``, one starting `(`,
one starting `**from`), and two predate it (the `[releases/](…)` link line and the `*(This named …` italic
note). The stronger rule would need an exemption list on a tree where nothing is wrong.

I also considered requiring every left-margin line after item 1 to be an item: that catches all four
escapes and is also red today, because three prose paragraphs legitimately follow item 13. **There is no
complete rule available that is green on an honest §4.** The bound cannot be closed by pattern-matching,
which is exactly why A2 asks you to state it rather than chase it. **Do not widen the rule.**

---

# Round 4 — A2 accepted but for its last clause (A3)

`140f3c3` is one string in one file, three lines, no behaviour change — the scope asked for. The clause's
**enumeration is true**, and I measured it rather than taking the transcript: on the real §4 with the real
binary, a final item written `(14) …`, `#14 …`, `| 14 | … | x |` or `Item 14: …` each leaves
`section 4 lists 13 items, numbered 1-13`, and the house-style control `14. …` reads **14** — so the probe
inserts where the parse looks. Tree restored clean after each. Gates at the tip reproduce: `fmt` clean,
`consistency-check --all` PASS (37), crate tests **293 lib + 333 bin**, 0 failures.

## A3 — the final clause claims an impossibility that is not there, and the claim is mine

The line ends *"and no pattern green on an honest section 4 can close it"*, sitting immediately after four
named spellings. A reader takes that to mean **those four cannot be caught**. They can:

| A narrow rule for the named spelling | Colliding left-margin lines in §4's 77 lines |
|---|---:|
| `^\(\d` — `(14) …` | **0** |
| `^#\d` — `#14 …` | **0** |
| `^\|\s*\d+\s*\|` — a table row | **0** |
| `^Item \d+:` — `Item 14: …` | **0** |

§4 holds **zero** left-margin table rows and no line matching any of the four. Each could be added to the
closed list today without going red on an honest §4. **The overclaim originates in my round-2 ruling**, not
in your implementation: I wrote *"the bound cannot be closed by pattern-matching … do not widen the rule"*,
and my evidence was that the two **complete** rules are red on §4 — the five non-letter margin lines, three
of them my own B1 prose. I never tested a narrow per-spelling pattern, so *"do not widen"* rested on a
premise I had not measured. You implemented my words faithfully and they were too strong.

**What is true**, and all the line should say: a list of spellings can always be extended and is never
finished. Replace the final clause with that — the enumeration and `CLOSED LIST` stay as they are:

> `… and the records are held to one item fewer. Each spelling named here could be added to the list, and section 4 as it stands collides with none of them; what no list reaches is completeness, so the limit is stated and not chased.`

**Still do not widen the rule** — but for the corrected reason. Four more patterns would catch four more
spellings and leave the population still inferred from prose, and each pattern is a guess that goes red the
day someone writes `(1) …` or a table at §4's margin, refusing honest prose with a confusing message. Four
guesses are not worth that, and they are not the fix.

**The fix is not yours and not this line's.** §4's items are *inferred from prose*; the record's are
*declared in a table* your `rows_of_record` already reads. A fourteenth item "in another spelling" can only
exist because one side of one rule reads prose — the same shape `**Ships in:**` replaced with a
purpose-made field (RFC-0.55-004 / E-163). Making §4's items a declared table is the structural answer, §4
collides with nothing (0 margin table rows), and it is **going to the owner as a 0.57 item**, not into this
RFC: this one is *the small items said plainly*, 0.56.0's cut is next, and the record needs §4 as it stands.

**Required evidence: the amended line, `consistency-check --all`, `fmt`.** Nothing else — no test, no
mutation, no `test-all`, no QEMU. Item A closes with it.

## Your two notes, answered

- **§1 vs §4.1 on `test-all`** — your reading was right and the handoff was ambiguous; I corrected that at
  round 3. One full run, no additional per-profile runs. The 48/48 run at `9975166` was needed and is the
  QEMU for this item.
- **"`release-records` prints five parts" is now six** — correct, and it is Item A that made it six. The
  figure was right when written and your line is the one that changed it.

---

# Round 5 — Item A closes

**Reviewed:** `c226b77`, one file, one line of one string. **ACCEPTED.** Nothing further is asked of Item A.

**Verified against the printed line, not the diff.** The ruled sentence is in what `release-records` prints,
word for word; *"no pattern green on an honest section 4 can close it"* is absent from it and from every file
under `tools/` and `crates/`; `CLOSED LIST` and the four-spelling enumeration are unchanged, as ruled. Gates
re-run here: `consistency-check --all` PASS (37), `fmt` clean, **293 lib + 333 bin, 0 failures** — the same
counts as round 2, which is the control for a wording-only change.

**What remains of RFC-0.56-003 is Item B, and it is now yours.** Its defect was filed as **E-172** on
2026-12-22 at `OPEN`, which re-blocks a tag through Gate 7 until Item B lands. **The filing was the gate**,
and it is released; the status word (`OPEN` as filed, or `ACCEPTED`) stays the owner's and does not hold the
line up. Item B's handoff is **the last section of this document** — written 2026-12-22, below round 5.
*(This paragraph first said Item B would get its own entry point when scheduled. Every handoff directory in
this repository holds exactly one `implementation-handoff.md`, and `rfc promote` reads that name, so a second
file would have invented a convention for one RFC. One document, two parts.)*

**What is cut work and not yours:** the RFC's `**Evidence:**` header line and this handoff directory's
inheritance at promotion. `cargo xtask rfc promote 0.56.0 --dry-run` refuses for that one reason, correctly,
and it is the architect's at the cut.

**The bound your round-2 note raised is now tracked.** You wrote that *"a fourth spelling I did not think of
is still silently unread if it is the final item"*, and stopped at the remedy you were given rather than
widening the rule. That was the right call twice over: the rule should not widen, and the gap is real. It is
**E-171** (filed 2026-12-22), with **RFC-0.57-003** proposed as the remedy — a reserved margin rather than
four more patterns, with the declared table recorded there as considered and rejected. Neither is Item A's
work, and the architect's round-2 ruling that produced the overclaim is retracted in E-171 by name.

---

# Developer Handoff — RFC-0.56-003 Item B

**Governing RFC:** [RFC-0.56-003](../../accepted/RFC-0.56-003-the-small-items-said-plainly.md) (Item B, D5-D8)
**Written:** 2026-12-22, after Item A closed at `c226b77`
**Audience:** implementation model

| | |
|---|---|
| **Line** | 4 of 4 in milestone 0.56 — **the last** |
| **Scope** | **Item B only — D5, D6, D7, D8.** Item A is closed; do not reopen it |
| **Depends on** | nothing. Lines 1, 2 and 3 are complete and pushed; Item B shares no file with any of them |
| **Gate** | **released.** The line was gated on the owner filing the Pages defect. It is filed: **E-172**, 2026-12-22, at `OPEN` |
| **Not yours** | **E-172's status word.** `OPEN` as filed re-blocks a tag through Gate 7 until this line lands; moving it to `ACCEPTED` is the owner's alone. Do not touch the register |
| **Not yours** | **the live CI evidence.** D6's refusal can only be seen firing on a dispatched or pushed run, and you make no API call naming this repository. §5 says exactly where the line falls |
| **Not yours** | `permissions:` (D7 forbids widening it), the E-133 probe steps (D6 forbids touching them), released records, and `crates/fjell-os/README.md` |

## §0 What makes this line different

**You are correcting an instruction, not only adding a check.** D5 rewrites a row of
`docs/src/releasing/v1-limitations.md` that tells a cutter what to do when a Pages deploy fails. The present
sentence — *"a cut that hits this must re-run the job and record that it did"* — is **measured not to
work**, and the architect followed it at the `0.55.0` cut and caused a second failure. The words you write
there matter more than the YAML: the next person to read them will be mid-cut with a red gate.

**It is the only line in this milestone that touches `.github/workflows/ci.yml`,** and a workflow change
cannot be shown green on your machine. That is not a reason to show less; it is a reason to put the decision
somewhere a local test can reach it (§2, D6).

**It is the last line, and E-172 is `OPEN`.** Nothing else stands between the milestone and its cut.

## §1 Figures, re-measured at `b0649ec` before this was written

The RFC measured Item B on 2026-12-07 from run `47737872383`'s own logs. I re-measured **everything that is
in the tree**; the log-derived figures stand on the RFC and on `releases/0.55.0.md`, and I did not re-read
the API to confirm history I would not act on.

| RFC's figure | At this tip |
|---|---|
| the guard `github.event_name != 'workflow_dispatch'` at `ci.yml:242` | **still `:242`**, unchanged |
| `actions: read` already held, `ci.yml:248` | **still `:248`** |
| the probe is read-only, `continue-on-error`, exits 0 whatever happens | **confirmed** at `ci.yml:294` and `:304` and in the script's own header; `set +e`, and the block's comment says *"They are not a fix and do not try to be"* |
| the published remedy sentence | **still live**, `v1-limitations.md:1834-1849`, ending *"a failed `deploy-pages` writes nothing."* The wrong instruction is at `:1846-1848` |
| the repository-wide query is the only one that sees both artifacts | **the probe already makes it** — `GET /actions/artifacts?name=github-pages`, `pages-artifact-probe.sh:30` onward. The query exists; nothing acts on it |
| `upload-pages-artifact` at `ci.yml:280` (`id: upload`), `deploy-pages` at `:297` (`id: deploy`) | **confirmed** — so D6's step goes **between `:294` and `:297`** |

**What this means for your work:** every input D6 needs is already in the job. The permission is held, the
query is written, the step order has a gap in the right place. What is missing is a step that *decides*.

## §2 The work

### D6 — the refusal, and where its logic lives

**Put the decision in a script, not in the YAML.** `.github/scripts/` already holds the probe; add a sibling
— the name is yours — whose job is to answer one question and exit non-zero when the answer is yes. Inline
`run:` logic would be untestable on your machine, and this is the one line of the milestone where that
matters.

**Make the API call injectable.** The script should take the artifact listing from an overridable command or
a file, so the *decision* can be exercised locally against captured JSON while the *call* is exercised only
in CI. A fixture per case, checked in beside the script, is what makes §4's evidence possible at all.

**The condition, exactly:** more than one **unexpired** artifact named `github-pages` carrying **this run's
id**. Measured in E-172: at attempt 2 both artifacts reported `run=47737872383`, and the run-scoped endpoint
listed only one of them — so the repository-wide query is not an optimisation, it is the only query that can
answer. `expired` matters: a retained artifact from an earlier attempt is the whole condition, and an expired
one is not it.

**The message is the deliverable.** It names the artifact ids it found, which run they belong to, and the
remedy that works — delete the run's retained `github-pages` artifacts, then re-run the job. A refusal that
says only *"duplicate artifact"* leaves the cutter where the old sentence left them.

**Ruling you do not have to make, because it is made here: fail open when the API cannot be reached.** Refuse
only on a positive observation of the duplicate. An unreachable API is not the condition D6 names, and
treating it as one is worse than it looks: attempt 1 has already uploaded, so a refusal that is not the
condition sends the cutter to a re-run, which uploads a second artifact and then refuses *correctly* —
converting a GitHub outage into a deadlock whose only exit is the manual deletion. Print loudly that the
check could not answer, and let `deploy-pages` do what it would have done. **The residue is named and
accepted:** a duplicate that exists while the API is unreachable is not caught; that case stays the probe's
territory, which is what the probe is for. Say so in the step's own output. If you think this is wrong, say
why in the review request rather than implementing the other rule silently — it is a judgement, not a fact.

**Pagination is part of the condition, not a detail, and the bound is measured.** The probe's own
repository-wide call is `?name=github-pages&per_page=5` (`pages-artifact-probe.sh:31`) — **five**, newest
first, repository-wide. So the probe's listing at attempt 2 happening to show both of this run's artifacts
was timing, not a guarantee, and your refusal must not inherit that bound by copying the line. Decide what
happens when this run's artifacts could lie beyond the page you read, and make the answer the same as the
unreachable case: if the listing cannot be shown complete, say so and do not refuse. State the bound you
chose and why, and do not raise the probe's — that step is not yours (D6).

**Do not touch the two probe steps.** D6 is explicit: evidence-gathering and refusal are two roles with two
steps. The probe stays read-only, `continue-on-error`, exit 0.

### D7 — `permissions:` is not widened

`actions: read` is already there (`:248`) and is all the refusal needs. **Deleting** the stale artifact
automatically would need `actions: write`, and the RFC rejects it in its own words: it *"buys convenience at
a cut in exchange for a workflow that can destroy evidence"*. The deletion stays a human act that gets
recorded. If you find yourself wanting `actions: write`, stop and ask.

### D5 — the row is replaced, not annotated

Rewrite `v1-limitations.md:1834-1849` so it names, in this order and in plain words:

1. **Two signatures, not one** — E-133's `Found 0 artifact(s)`, unexplained; **and** *artifact found,
   deployment created, `Deployment failed, try again later.`* six seconds later, which is a different thing.
2. **The verified mechanism** — a job re-run and a *Re-run all jobs* are both new attempts of the **same
   run**, so each meets `Multiple artifacts named "github-pages" were unexpectedly found` while the prior
   attempt's artifact is retained.
3. **The retention measurement** — an artifact created `2026-12-06T15:03:37Z` was still `expired=false` at
   `2026-12-07T03:58:00Z`: **at least 12 h 54 m**, longer than a working session.
4. **A re-dispatch does not deploy at all** — `ci.yml:242`'s guard, so dispatching makes the run green
   without deploying the documentation. Green for the wrong reason.
5. **The remedy that works** — delete the run's retained `github-pages` artifacts, then re-run the job.
6. **E-172**, by id, as the register entry for this. The row currently cites only E-133; both belong, and
   the row must say which is which. **If the owner moves E-172 to `ACCEPTED`, `errata-limitations` requires
   it to be referenced on this page — write the reference now and that requirement is satisfied whichever
   way the status goes.**

**Fix forward: the wrong sentence is replaced, not struck through and not footnoted.** It is an instruction,
and a reader mid-cut follows the first thing that looks like one.

**Sweep for a second copy anyway, and here is what mine found.** RFC-0.56-004's first measured item is a
prediction that stood in **two** documents for seven releases, where the second copy was found only by
sweeping after the first was fixed. I swept: the one other live *"re-run the job"* instruction is
`v0-release-cycle.md:414`, and it is **a different job** — `release.yml`'s `verify`, where a re-run is
genuinely safe because a tag with a Release is never ready. **It needs no change.** Re-run the sweep at your
tip and say what you found; a sweep whose result you inherited from me is not a sweep.

### D8 — the architect's own error, where the next cutter reads it

The row says that the published remedy was wrong, that **following it produced the second failure**, and on
what date (2026-12-07, the `0.55.0` cut). Not in a release record only — on the page a cutter reads. Write it
plainly; it is not your error to soften.

## §3 Prohibited

- **No `actions: write`** anywhere in this job, and no automatic deletion of any artifact (D7).
- **No change to the two probe steps or to `pages-artifact-probe.sh`** (D6).
- **No change to the `workflow_dispatch` guard** at `:242`. It has a recorded reason and criterion 9 depends
  on it; the RFC says so in its own non-goals.
- **No mechanism claimed for attempt 1's signature.** `Deployment failed, try again later.` on a created
  deployment with a resolved artifact has no explanation here, and E-133's lesson is that two offered
  explanations were each refuted by the next run. D6 refuses a **known** condition; do not write a third
  theory into a comment.
- **No edit to the register, to `releases/0.55.0.md`, or to any released record.**
- **No new `ci.yml` job.** `ci-census` holds that every job is classified in the cycle document's census;
  a *step* adds nothing to that count, a job would. Check the census line is still green and say so.

## §4 Evidence asked

Hand over a review request with:

1. **The refusal firing on fixtures, locally, with the real script**: two unexpired artifacts carrying this
   run's id → non-zero exit, with the printed message quoted in full; **and three controls** — one artifact
   → zero; two where the earlier is `expired: true` → zero; a listing that cannot be read or completed →
   zero, with the loud line. Each from the checked-in fixture, each run and pasted, not described.
2. **The step is in the right place**: the `ci.yml` diff, showing it between the before-deploy probe and
   `deploy-pages`, and that the probe steps are byte-identical.
3. **The row, as a diff**, with the six elements of D5 pointed at by line, and the old remedy sentence shown
   gone. **The probe, with its control, because I got this wrong writing it:** `grep -n "must re-run the
   job" docs/` returns **nothing today** — the published sentence wraps across `:1847-1848`, so the phrase
   never appears on one line and a zero result would prove only that I chose a bad pattern. What matches
   now is `grep -n "must re-run" docs/src/releasing/v1-limitations.md` → `1847`. Run that before your edit
   and after it: **1 hit, then 0.** A probe whose before-state you have not seen is not evidence.
4. **Gates:** `cargo xtask consistency-check --all` PASS with the subcheck count, `cargo fmt --all --check`,
   and the `ci-census` line quoted. **No `test-all` and no QEMU run** — nothing here touches a tier, a
   prebuilt or a promoted log. If you believe something does, say so instead of running one.
5. **A YAML sanity check of `ci.yml`** by whatever means you have locally, named. A workflow that does not
   parse fails every job on push, and this is a cut-adjacent change.
6. **What you could not show**, in your own words, with the reason — the live refusal, and anything the
   fixtures cannot reach.

## §5 Where the line falls between you and the architect

**You show the decision; the architect shows the deployment.** The refusal's logic, its message, its
controls and the row's words are all yours and all demonstrable on your machine with fixtures. What you
cannot do is cause a real duplicate artifact on a real run — that needs an API call naming this repository,
which is the architect's, and it is obtained **once, at the cut rehearsal**, where a dispatched run is being
made anyway. Do not simulate it, do not ask for a token, and do not leave the condition untested on the
ground that it is CI-only: fixtures are the answer, and §4.1 is how it is shown.

**If the refusal is wrong in CI it will be wrong loudly**, in the one job whose failure blocks no tier and
no gate but the documentation deploy — which is the cheapest place in this repository for a new refusal to
be wrong.

## Item B — Round 2 (B1, B2)

**Reviewed:** `663b204..5387e92`, three commits, 13 files, +846 −16. **ACCEPTED with two corrections.** The
script, its placement, its fixtures and the row are all sound; both corrections are about a reply that is not
shaped the way the decision assumes.

### Your two questions, answered first

**1. Editing `.github/workflows/ci.yml` was authorised, and you were right to flag it rather than resolve it
silently.** The handoff scoped Item B as *"the only line in this milestone that touches `ci.yml`"*, and D6
cannot be built anywhere else. **The fault is mine for not writing the override explicitly** — a handoff that
hands you a file your standing rules forbid should say so in as many words, and future ones will. Treat a
scope line that names a file as authorisation for that file and nothing more; when it is silent, your
standing rule wins and you ask.

**2. Your narrower reading is right and my letter was wrong.** I wrote that where the listing cannot be shown
complete you should *"say so and do not refuse"*, and in the same ruling that you should *"refuse only on a
positive observation"*. Those conflict exactly where a duplicate **is** seen in a partial listing, and your
resolution is the correct one: **an incomplete listing can prove existence and cannot prove absence.** Only
the absence is unprovable, so only the absence fails open. The deadlock I was guarding against comes from
refusing *without* the condition, and it does not arise here — after deleting the ids it named, a re-run
carries one artifact and passes. `incomplete-with-duplicate.json` and S11 are kept. Do not change this.

### What I verified independently

- **Your three claims about the call, re-run here, not read from your transcript.** The step parses: PyYAML
  reads 21 jobs, and `ci-pages`'s steps are `upload-pages-artifact` → before-probe → **Refuse a duplicate…**
  → `deploy-pages` → after-probe, with `permissions` still `{pages: write, id-token: write, actions: read}`
  and `grep "actions: write"` at **0**. The tests assert one `gh` call, exactly
  `api repos/owner/repo/actions/artifacts?name=github-pages&per_page=100`, never `DELETE`/`-X`/`--method`,
  never `/runs/`.
- **Gates.** `consistency-check --all` PASS (37), `fmt` clean, `ci-census` PASS (21 jobs — a step, not a job,
  as you said), `cargo test -p fjell-tools` 388 + 1 + 5 + **6** + 4, 0 failures.
- **Your probes.** `grep -n "must re-run" docs/src/releasing/v1-limitations.md` → **0** now (it was 1);
  `git ls-files docs/book` → **0**, so the generated matches are correctly excluded.
- **The sentence you dropped survives nowhere else.** I swept for it independently: no live document carries
  *"never left half-deployed"* or that claim in any other wording. Dropping it removed it, which is what B2
  is about.

### B1 — the reply's shape is asserted, or the step cannot answer

**The fail-open is silent in the one family you named as unshown, and it prints a reassurance.** Run with my
own stand-in `gh` against three listings your eight fixtures do not reach, all plausible as the API changes:

| Listing | What it does now |
|---|---|
| two unexpired of this run, **`expired` key absent** | exit 0, `ok: 0 unexpired github-pages artifact(s) … Not a duplicate.` |
| two unexpired of this run, **`workflow_run` key absent** | exit 0, the same line |
| one artifact, **`total_count` not a number** | exit 0, `ok: 1 … listing complete (1 of many). Not a duplicate.` |

The request says *"if a field is absent the script fails open and says so"*. It fails open; **it does not say
so** — it says *"Not a duplicate"*, and in the third case it asserts the listing is **complete** while
comparing against a string (`[ "$total" -gt "$listed" ]` fails, `2>/dev/null` swallows it, `complete` stays
`yes`). A step that prints `Not a duplicate` is read as evidence by the next cutter. This is the family the
register calls *a check that passes on evidence it supplies itself*: if GitHub ever drops or renames one of
these fields, this step is green and blind forever and nothing says otherwise.

**The fix, in your own idiom:** assert the shape the decision needs before deciding, and send a failure to
`cannot_answer`. **I ran this guard before writing it here** — it passes your `two-unexpired.json` and
refuses all three cases above:

```
(.total_count|type=="number") and (.artifacts|type=="array")
  and all(.artifacts[]; (.name|type=="string") and has("expired") and (.expired|type=="boolean") and has("workflow_run"))
```

**`has("workflow_run")`, not a type check, is deliberate and is the part to get right.** GitHub returns
`workflow_run: null` for an artifact whose run was deleted — an honest reply that must **not** trip the
guard. I built that case and confirmed the guard passes it. **Add it as a negative control**, or the guard
can be written too strictly and nothing will tell you.

**Asked:** the guard, the three cases as fixtures with the exit status and the `::warning::` line each
produces, the `workflow_run: null` control passing, and **one mutation** — guard removed → RED by a named
test. The wording of `cannot_answer` is yours; it already says the right things.

### B2 — one sentence on what a failed deploy leaves

Dropping *"The site itself is never left half-deployed — a failed `deploy-pages` writes nothing"* was
**right**: for signature 2 a deployment **was** created before the failure, so the reassurance was never
established for that path, and I do not have the measurement either. But the row now says nothing at all
about the site's state, and that is the question a cutter asks next. State the absence rather than leaving
it: **what a failed deploy leaves is not measured; this row asserted until 2026-12-22 that a failed
`deploy-pages` writes nothing; for signature 2 a deployment was created before the failure, so that
reassurance is withdrawn rather than repeated.** Claim nothing beyond those three facts.

### Noted, no work asked

- **Your commit table says *seven fixtures*; the tree has eight**, all eight added in `93db904`. The
  fixtures' own README lists all eight and asserts no count, which is the right place for it to be right.
- **The step's position and presence in `ci.yml` are held by no gate**, as you said, and your reason for not
  testing it as text is sound. `release_records_gate` does make a text-level structural check of
  `release.yml`, so the precedent and its cost are both known — and the checker has **no third-party
  dependency**, so a YAML-parsing subcheck is not free. It is a candidate 0.57 item, not yours, and it is
  recorded here so it is not re-litigated at the cut.
- The one command in the row that cannot be rehearsed is the `DELETE`. That is inherent and the row already
  says the deletion is a deliberate act.

## Item B — Round 3 (B3)

**Reviewed:** `868a6b1..ee854ca`, two commits, tree clean, `ci.yml` untouched. **ACCEPTED with one
correction, and the correction is in a clause I wrote.** B1 and B2 are both done as ruled.

### Verified here, with my own fixtures from round 2 re-run against the new script

| Reply | Round 1 (`5387e92`) | Now |
|---|---|---|
| `expired` key absent | `ok: 0 unexpired … Not a duplicate.` | `::warning::… could NOT answer`, exit 0 |
| `workflow_run` key absent | the same `ok:` line | `::warning::… no workflow_run key (null is fine; absent is not)` |
| `total_count` not a number | `ok: 1 … listing complete (1 of many).` | `::warning::… not the artifact listing` |
| **my own `name`-absent case**, built here | — | `::warning::… could NOT answer`, exit 0 (your G3 fix holds against a fixture that is not yours) |
| **`workflow_run: null` beside a real duplicate**, my round-2 control | exit 1 | **exit 1** — the null does not block a refusal, which your own null fixture (null beside *one* artifact) cannot show |
| the real duplicate · one artifact | 1 · 0 | **1 · 0**, unchanged |

Gates re-run: `consistency-check --all` PASS (37), `fmt` clean, the refusal's own test file **7 passed**.
B2's sentence is at `v1-limitations.md:1877-1880`, your three facts and nothing more, and a sweep for
`writes nothing` across live sources returns **only that sentence** for any Pages claim.

**G3 is the find of this round and it is yours.** A GREEN mutation on the `name` check, because no fixture
lacked a `name` — the same blindness in a fourth field, caught by posing the mutation honestly rather than
by anything I asked for.

### B3 — `has("workflow_run")` is a neighbour of the field the decision reads

The decision reads `.workflow_run.id`. The guard asserts that `workflow_run` **exists**. An artifact whose
`workflow_run` is an **object without `id`** passes the guard, selects nothing, and reproduces round 1
exactly — measured here, with the two artifacts of run `47737872383` carrying
`workflow_run: {"head_branch": "main"}`:

```
exit=0    ok: 0 unexpired github-pages artifact(s) for run 47737872383; listing complete (3 of 3). Not a duplicate.
```

**That clause is mine.** I wrote *"`has("workflow_run")`, not a type test, is deliberate and is the part to
get right"*, to keep a legitimate `workflow_run: null` from tripping the guard, and stopped there — so the
guard allows `{}` as readily as `null`. You implemented what I handed you. **The lesson is G3's, one level
down: a guard must assert every link of the chain the decision walks, not the first link.**

**The clause, which I ran against four cases before writing it here:**

```
all(.artifacts[]; (.workflow_run == null) or ((.workflow_run|type == "object") and (.workflow_run.id != null)))
```

| Reply | With the clause |
|---|---|
| `two-unexpired.json` (real) | passes the guard, still refuses |
| `workflow-run-null.json` (yours) | passes — `null` is still fine |
| my null-beside-a-duplicate control | passes, still refuses |
| `workflow_run` an object without `id` | **cannot answer** |

**Asked, and nothing else:**

1. The clause folded into the existing `workflow_run` check, its message naming what it saw — *absent*,
   *null is fine*, and *present but with no id* are three different sentences to a reader mid-cut.
2. A fixture for the object-without-`id` case, and **the `null` control kept green beside it** — the clause
   can be written to reject `null` and only that control says so (your G6's lesson).
3. **One mutation:** the `id != null` half removed → RED by a named test.
4. A test that walks the chain the decision reads — `.workflow_run` absent · `null` · object without `id` ·
   `id` present — so the next field this script reads gets the same treatment without being asked.
5. Gates: `consistency-check --all`, `fmt`, the test file's count. **No `test-all`, no QEMU, no `ci.yml`.**

**Checked and deliberately not asked for:** `.id`, `.created_at` and `.size_in_bytes` are read **only in the
refusal message**, on a path that has already decided to refuse, so a missing one degrades a line of output
and cannot cause a silent pass. Do not guard them — a guard there could turn a correct refusal into a
*cannot answer*, which is the one direction that costs something.

**Item B closes on B3.** Nothing else is outstanding, and the live refusal remains the cut rehearsal's.

## Item B — Round 4 (B4)

**Reviewed:** `1079327..55c7a24`, one commit, `ci.yml` untouched, tree clean. B3 is done — the chain is
walked in three named links with three distinct sentences, the string case is separated so the next jq
expression's error is not swallowed into someone else's reason, and H3 applies G6's lesson to the new link.
Verified here: the hole case says it cannot answer; `workflow-run-null.json` and my null-beside-a-duplicate
control are unchanged at `ok:` and exit 1; the test file is **8 passed**; `consistency-check --all` PASS
(37); 14 fixtures.

**The consequence you flagged is a defect, you were right to flag it, and you were right not to soften it.**
I reproduced it with a fixture of my own — the real duplicate fully readable, an **unrelated third** artifact
carrying `workflow_run: {"head_branch": "main"}`:

```
exit=0   ::warning::pages duplicate-artifact check could NOT answer (… a workflow_run object with no id …)
```

A step that can see two unexpired `github-pages` artifacts of this run, and says it cannot answer because a
third artifact of somebody else's run is malformed, has stopped doing its job in the direction that costs a
cut. **This is the second time in this line that your flag found a defect in my ruling rather than in your
own work.**

### B4 — the rule is yours, from round 1, one layer down

You taught me in round 1 that **an incomplete listing can prove existence and cannot prove absence**, so
only the absence fails open. **A malformed artifact is a locally incomplete listing** — and the same
asymmetry governs it:

* two artifacts that positively satisfy all four fields **are** two artifacts. Nothing a *third* entry is
  missing can un-match them; the condition is observed and the step refuses.
* none seen cannot mean none exist when an entry could not be read — it might have been the second match.
  That is the absence, and it cannot answer.

The script already encodes exactly this for `total_count`: the refusal is decided **before** `complete=no`
is reported, and incompleteness becomes a *note on the refusal* rather than a veto over it. B3's per-artifact
checks were placed **before** the decision, which breaks that ordering for the same reason in a different
field. **Put them where the completeness test already is**, and the two degradations behave identically.

**The fix, which I ran against eleven cases on a copy of your own script before writing it here:**

1. **Fatal, and stay before the decision:** `total_count` is a number and `artifacts` is an array. Without
   those there is no listing to decide anything on.
2. **The four per-artifact checks move after the count**, yielding a reason string rather than exiting.
3. **The order of judgement becomes:** `count >= 2` → **refuse**, adding a note that names what could not be
   read (*"part of the listing could not be read — … — so there may be more than these; it does not change
   what is seen above"*) → else something unreadable → **cannot answer** → else `complete = no` → the
   existing warning → else `ok:`.

| Case | Now (`55c7a24`) | With the reordering |
|---|---|---|
| the seven round-1/2 fixtures (`two-unexpired`, `one-artifact`, `workflow-run-null`, `shape-workflow-run-no-id`, `incomplete-with-duplicate`, `incomplete-no-duplicate`, `not-the-listing`) | 1 · 0 · 0 · ca · 1 · 0 loud · ca | **identical** |
| **duplicate + unrelated malformed third** (mine) | **0, cannot answer** | **1, refuses**, with the note |
| **no duplicate + malformed third** (mine) | 0, cannot answer | **0, cannot answer** — the B3 hole stays shut |
| `workflow_run: null` beside a real duplicate (mine) | 1 | 1 |
| `expired` absent, no duplicate | ca | ca |

**Your alternative is rejected, and your reason for rejecting it is right.** Scoping the guard to artifacts
that *could* be this run's would let a malformed `workflow_run` hide the artifact it describes — the hole B3
closed. The reordering keeps it closed: that case is the second row above, and it still cannot answer. Do
not scope the guard.

**Asked:**

1. The reordering above, with the refusal's note.
2. Two fixtures: the duplicate with an unrelated malformed third artifact, and the same listing with no
   duplicate. Both are the point of this round and neither exists yet.
3. **One mutation:** the per-artifact probe moved back ahead of the count → RED by the test that owns the
   first of those two fixtures.
4. The eleven-case matrix above, re-run, with the seven existing fixtures shown unchanged — that table is
   the evidence for "identical", and it is the half that a reordering can break silently.
5. Gates: `consistency-check --all`, `fmt`, the test file's count. **No `test-all`, no QEMU, no `ci.yml`.**

**Item B closes on B4**, and the closing argument is the one the script has held since round 1: a positive
observation is never invalidated by what the rest of the listing failed to say.

## Item B — Round 5 (B5, the last)

**Reviewed:** `19df3e3..710d1b8`, one commit, 5 files, `ci.yml` untouched, tree clean. **B4 is done.** The
ordering is right, the note is on the refusal, the guard is not scoped, and the fixtures' README lists all
**16** JSON files — I checked each file against the table by name rather than counting rows.

**The matrix, re-run here on your script with your eight fixtures and six of mine:**

| Case | Result |
|---|---|
| `two-unexpired` · `incomplete-with-duplicate` | 1, **no note** — nothing was unreadable |
| `one-artifact` · `workflow-run-null` | `ok:` |
| `shape-workflow-run-no-id` · `not-the-listing` · `no-duplicate-with-unreadable-third` | cannot answer |
| `incomplete-no-duplicate` | 0, loud |
| `duplicate-with-unreadable-third` | 1 **+ the note** |
| my `workflow_run: null` beside a duplicate | 1, **no note** — `null` is readable |
| my object-without-`id` beside a duplicate · my **string** beside a duplicate · my bare `42` element | 1 **+ the note**, all three |
| my `expired`-absent · my one-of-this-run-plus-malformed | cannot answer |

The note appears on exactly the four refusals where something could not be read and on none of the other
three. That precision is worth more than the exit status: a cutter reading `::error::` with no note knows the
listing was clean.

**You found something my fix needed that I did not list, and you were right to say so.** The selection read
`.workflow_run.id`, which errors on a string, and that error aborted to *"the artifact listing could not be
read"* **before** the decision — so the reordering alone would not have refused beside a string-valued third
artifact. I confirmed it against my own prototype rather than taking your word: with a string `workflow_run`
on a third artifact beside the real duplicate, **my prototype exits 0, *"the artifact listing could not be
read"***, and your script exits 1. My eleven-case matrix tested an object without `id` and not a string, so
the error path never fired. **That is the fourth defect you have found unprompted and the second inside an
instrument of mine.**

### B5 — the count is parsed from the script's own output

`count` is `wc -l` over the formatted display lines. **The decision therefore reads its own rendering rather
than the data.** Measured here, not reasoned about — **one** artifact of this run whose `created_at` carries
a newline and a plausible continuation:

```
exit=1   ::error::This run (47737872383) has 2 unexpired artifacts named github-pages (ids …)
```

**State what this is and is not.** It is **not** in the B1-B4 class: the direction is fail-**closed**, the
message lists the ids so a cutter sees the phantom beside the probe's own listing, and **no reply GitHub
documents puts a newline in a timestamp** — I am not calling that input reachable. The reason to fix it is
structural, and it is the reason the project fixes this shape elsewhere: `id`, `created_at`,
`size_in_bytes` and `workflow_run.id` are exactly the four interpolated fields the guard does **not**
type-check, and the count is taken from text built out of them. Counting from the data closes the class
rather than the one input.

**The fix, run against all fifteen cases above before it was written here** — only the newline case changes,
from a false refusal to `ok: 1`:

```
count="$(printf '%s' "$reply" | jq -r --arg run "$run" '
  [.artifacts[] | objects
   | select(.name == "github-pages" and .expired == false and ((((.workflow_run | objects | .id) // "none")) | tostring) == $run)] | length' 2>/dev/null)"
[ $? -eq 0 ] && [ -n "$count" ] || cannot_answer "the artifacts of this run could not be counted"
```

`mine` stays exactly as it is and becomes **display only** — it is a good display and nothing about it
changes.

**Asked, and this is the whole of it:**

1. The count read from the data, `mine` kept for the message.
2. One fixture: a single artifact of this run with a newline inside `created_at`, asserted `ok:` and exit 0.
3. **One mutation:** the count taken from `mine` again → RED by that fixture's test.
4. The matrix re-run, the other fifteen rows shown unchanged.
5. Gates: `consistency-check --all`, `fmt`, the test file's count. **No `test-all`, no QEMU, no `ci.yml`.**

**After B5 Item B closes and nothing is outstanding.** The live refusal stays the cut rehearsal's, the
`.id`/`.created_at`/`.size_in_bytes` exemption of round 3 stands for the *message*, and B5 is the reason it
can stand: once the count comes from the data, those three fields are display and nothing else reads them.

## Item B — Round 6 (B6, and Item B closes on it)

**Reviewed:** `9aca1e4..ce7a345`, one commit, tree clean, `ci.yml` untouched. **B5 is done**, and holding the
selection once in `sel` so the count and the display cannot disagree about what *"of this run"* means is
better than what I asked for. Verified here: **17** JSON fixtures, each found in the README by name, file by
file; the refusal's test file **9 passed**; `consistency-check --all` PASS (37); `fmt` clean.

### B6 — the `ids` line is not display

**You named this residue and scoped it as the message. It is a correction, and the reason is one word in my
own round-5 ruling that I got wrong.** I wrote that `mine` *"stays exactly as it is and becomes display
only"*. That is right about the human-readable listing and wrong about `ids`, which is derived from it:
`ids` is the **argument list for a `DELETE`**, in a message that says *"once per id above"*, beside a row
that says the same. It is the one place in this line where output becomes a destructive act.

**Measured, with a newline inside the `created_at` of one of two real duplicates:**

```
::error::This run (47737872383) has 2 unexpired artifacts named github-pages (ids 16027393536,16025318999,16025318186)
```

The ids in the listing are `16027393536` and `16025318186`. So the message **says two and names three**, and
the third does not exist — a self-contradicting instruction to delete something that is not there. Either
half of that fails the bar about output that cannot mislead; together they fail it in a command.

**And after B5 the script holds two idioms for one question.** The count reads the data; the ids read the
rendering of the data. Two mechanisms for one fact is the register's E-114 family, and that argument does
not depend on any input being reachable — it is about what the script would teach the next person who reads
it.

**The fix is the jq call you offered, using the `sel` you already extracted** — run here, and it also
removes `paste` and `sed` from the tools this script needs on the runner, leaving `jq`, `timeout` and
`mktemp`. That shrinks the residue you named in round 1, where a missing `paste` already degraded this exact
line in silence:

```
  ids="$(printf '%s' "$reply" | jq -r --arg run "$run" "[.artifacts[] | objects | select($sel) | .id] | join(\",\")" 2>/dev/null)"
```

**Evidence I ran before writing this:** all **28** cases — your 17 checked-in fixtures and 11 of mine — with
the current script and the prototype side by side, comparing **exit status and the whole output**, not just
the verdict. Twenty-seven are byte-identical. The twenty-eighth is the newline-in-a-real-duplicate case,
whose exit stays **1** and whose ids go from three to the two that exist.

**Asked, and Item B closes on it:**

1. The `ids` line read from the data through `sel`.
2. One fixture: two real duplicates, one carrying a newline in `created_at` shaped like a listing line.
   Assert the exit status **and** that the ids named are exactly the two in the listing.
3. **One mutation:** `ids` taken from `mine` again → RED by that fixture's test.
4. The 28-case comparison re-run, output compared whole, with the 27 shown unchanged.
5. Gates: `consistency-check --all`, `fmt`, the test file's count. **No `test-all`, no QEMU, no `ci.yml`.**

**Then Item B is finished and RFC-0.56-003 is complete.** What remains on this RFC is mine and not yours:
the `0.56.0` release record with its 13-anchor `## Required evidence` table, the RFC's `**Evidence:**` line,
and `cargo xtask rfc promote 0.56.0`. The live refusal stays the cut rehearsal's, as it has been since
round 1.

## Item B — Round 7: ACCEPTED, and Item B is closed

**Reviewed:** `4cca82b..a3656b7`, one commit, tree clean, `ci.yml` untouched. **No corrections. D5-D8 are
complete and Item B is finished.**

**Verified here:** the ids a refusal names come from the data through the one `sel`; my own
newline-in-a-real-duplicate fixture now reports exactly `(ids 16027393536,16025318186)`; **18** JSON
fixtures, each found in the README by name, file by file; the test file **10 passed**;
`consistency-check --all` PASS (37); `fmt` clean. Your claim that `sed` and `paste` are gone holds — the
four `grep` hits are the words *used*, *refused* and *exercised* in the comment header, which I checked
rather than reporting as a discrepancy.

**The whole-output comparison, run here, 31 cases** — your 18 fixtures and 13 of mine, `ce7a345`'s script
from `git show` against the tip, comparing exit status and every line: **28 identical, 3 differ**, all three
of this class and all three keeping exit **1** with only the ids line changing. The three are your
`duplicate-newline-in-created-at`, my `L`, and my own version of the case **you** found.

**Your `size_in_bytes` find is the better example and it is yours.** Reproduced here against `ce7a345`:

```
(ids 16027393536,y expired=false run=47737872383,16025318186)
```

A fragment of display text, offered to a cutter as an artifact id to `DELETE`. That is worse than a phantom
number, you found it after the ruling was written, and it is the clearest single demonstration of why the
instruction could not be derived from the rendering.

### The display residue is deliberate. Do not fix it.

The listing under the `::error::` line still prints each artifact's fields as the API returned them, so a
newline in one of them still shows as an extra *line* there. **That is correct and it should stay:**

1. Nothing decides or instructs from it any more — the count and the ids both read the data.
2. Printing the reply verbatim is the one place in this step where a strange reply becomes **visible to a
   human**. Escaping or reformatting it would hide exactly the anomaly a cutter needs to see.
3. Round 3 settled the principle for message fields: guarding there can turn a correct refusal into a
   *cannot answer*, which is the one direction that costs a cut.

Recorded here so it is not re-opened at the cut: the display is verbatim **by design**, and the comment you
corrected now says so.

**Item B is closed. RFC-0.56-003's implementation is complete** — D1-D4 in Item A, D5-D8 in Item B, across
seven rounds. Nothing further is asked of the implementation side on this RFC. What remains is the
architect's: the `0.56.0` record with its 13-anchor `## Required evidence` table, the RFC's `**Evidence:**`
line, and `cargo xtask rfc promote 0.56.0`. The live refusal is the cut rehearsal's, as it has been since
round 1.
