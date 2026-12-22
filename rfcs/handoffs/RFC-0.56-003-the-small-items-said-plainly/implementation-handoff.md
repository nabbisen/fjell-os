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

**What remains of RFC-0.56-003 is Item B**, and it is not yours yet. Its defect was filed as **E-172** on
2026-12-22 at `OPEN`, which re-blocks a tag through Gate 7 until Item B lands; the status word is the owner's
and the line is still gated on them. **Do not start Item B from this document** — it will get its own entry
point when it is scheduled.

**What is cut work and not yours:** the RFC's `**Evidence:**` header line and this handoff directory's
inheritance at promotion. `cargo xtask rfc promote 0.56.0 --dry-run` refuses for that one reason, correctly,
and it is the architect's at the cut.

**The bound your round-2 note raised is now tracked.** You wrote that *"a fourth spelling I did not think of
is still silently unread if it is the final item"*, and stopped at the remedy you were given rather than
widening the rule. That was the right call twice over: the rule should not widen, and the gap is real. It is
**E-171** (filed 2026-12-22), with **RFC-0.57-003** proposed as the remedy — a reserved margin rather than
four more patterns, with the declared table recorded there as considered and rejected. Neither is Item A's
work, and the architect's round-2 ruling that produced the overclaim is retracted in E-171 by name.
