# RFC-0.55-004: What ships is decided by the record, not by the filename — and one parser owns an RFC's status line

**Status:** Implemented (0.55.0) — accepted 2026-12-05
**Milestone:** 0.55
**Ships in:** 0.55
**Evidence:** file:tools/fjell-consistency-check/src/ships_in.rs, file:tools/fjell-consistency-check/src/ships_in_gate.rs, file:crates/fjell-tools/src/rfc_promote.rs, test:tools/fjell-consistency-check/src/ships_in.rs::every_prose_row_of_a_d3s_table_is_rejected_not_parsed, test:crates/fjell-tools/src/rfc_promote.rs::refuses_a_governing_line_that_does_not_open_with_the_label_or_is_not_line_3
**Author:** architect
**Errata:** closes **E-163** and **E-164** if its requirements are met. Both are OPEN and tracked by `0.55`, so
**Gate 7 refuses the 0.55 tag until this lands.** Nothing else.
**Touches (proposed):** `crates/fjell-tools/src/rfc_promote.rs` (selection, and the status-line parse it owns
today); `tools/fjell-consistency-check/src/rfc_status_folder.rs` (the form, and one test's polarity); a new
subcheck in `tools/fjell-consistency-check/` for the `**Ships in:**` field; the four live RFCs in
`rfcs/proposed/` and `rfcs/accepted/` (the field itself); `rfcs/ERRATA.md` (E-163's amendment, A-R9);
`tools/fjell-consistency-check/src/errata.rs` or a sibling in that crate (the shared parsers);
`docs/src/releasing/v0-release-cycle.md` (task 1's wording); `docs/src/releasing/release-handoff.md` (§0.1.1).
**Not in this RFC:** any back-fill of `rfcs/done/`; any change to what `rfc-evidence` requires or to the
`**Evidence:**` field; any change to `rfc promote`'s all-or-nothing behaviour, which is a property to keep;
any change to the Roles table or to who executes a cut; any new flag on any tool.

---

## Why this exists, in one paragraph

The 0.55 cut cannot be performed with its own first tool. `cargo xtask rfc promote 0.55.0` decides what to
mark `Implemented` from a **filename prefix**, so it selects RFC-0.55-003 — accepted by the owner on
2026-12-05 for **0.56**, with no implementation at all. The tool is all-or-nothing, which is a property worth
keeping and the reason `a130ace` cannot recur; combined with a selection that always includes that file, the
only two outcomes available are *mark an unbuilt RFC Implemented* or *refuse for ever*. Clearing that
refusal, item by item, is the dangerous path: it names two files to supply, both absent for the honest
reason that nothing was built, and supplying them passes every gate. **E-163.** Clearing the same dry-run
showed that two instruments read line 3 of every RFC by different rules, and that the one running before the
cut is *tested* to accept what the cut refuses. **E-164.**

## Measured facts — each read at the file named, 2026-12-05

1. `crates/fjell-tools/src/rfc_promote.rs:413` is `let prefix = format!("RFC-{milestone}-");` and `:431`
   selects on `name.starts_with(&prefix)`. **The variable is named `milestone` and holds a filename number.**
2. `**Milestone:**` occurs in `rfc_promote.rs` only at `:914` and `:922` — both **test fixtures**. The tool
   never reads the field in production.
3. `cargo xtask rfc promote 0.55.0 --dry-run` names **RFC-0.55-003** among its targets.
4. **The live record already defeats a naive parse.** RFC-0.55-003's field is
   `**Milestone:** **0.56, its first line — DECIDED BY THE OWNER, 2026-12-05.** Written in the 0.55 line and`
   — bold, with a prose tail, **continuing onto the next line**.
5. RFC-0.55-001 and RFC-0.55-002 both read exactly `**Milestone:** 0.55`.
6. `rfcs/accepted/README.md` is a keeper file with **no** `**Milestone:**` line.
7. **139 of 253** files in `rfcs/done/` have no `**Milestone:**` line at all. The field is not universal and
   was adopted partway through this project's life.
8. `rfc_promote.rs:491` requires line 3 to begin exactly `**Status:** Accepted — accepted `, and `:545`
   requires a handoff's line 5 to begin `**Status:** inherited from the governing RFC (Accepted, ` and end
   `)`.
9. `rfc_status_folder.rs:101-113` extracts the status **word**, checks it names a state RFC 000 defines and
   that the folder allows it, and stops — any trailing prose is accepted. Its test
   `accepted_rfc_in_accepted_passes` feeds `**Status:** Accepted — by the owner, 2026-08-03` and asserts
   `ExitCode::SUCCESS` (`:165`). **The gate is tested to accept what the cut tool refuses.**
10. `tools/fjell-consistency-check/src/errata.rs:42` is
    `pub fn classify_tracking(raw: &str) -> Tracking`, returning `Unscheduled`, `RfcId` or `Milestone` — a
    milestone grammar that already exists and is already shared.
11. `crates/fjell-tools/Cargo.toml:23` declares
    `fjell-consistency-check = { path = "../../tools/fjell-consistency-check" }`. **The reverse is not a
    dependency.** So a parser shared by both can live only in `fjell-consistency-check`.
12. RFC-0.34-001, -002 and -003 shipped in **0.33.0** (`rfcs/README.md`'s Implemented table). The same
    prefix match **under**-selected there, and that cut moved them by hand.
14. **`**Milestone:**` has no production reader.** Every occurrence in code is a test fixture:
    `tools/fjell-consistency-check/src/rfc_evidence.rs:822`, `crates/fjell-tools/src/rfc_promote.rs:914`
    and `:922`.
15. **The field is required, unenforced, and undefined as to form.**
    `rfcs/done/000-rfc-lifecycle-policy.md:126-132`, under *Required header items (advisory)*, says an RFC
    numbered **0.47-001 or later** carries the `Status`, `Milestone` and `Tracks` header lines — and says
    in the same breath **"This is advisory: no check enforces it."** It specifies **no grammar** for the
    value. The same section says *"Earlier RFCs are not retro-applied; released records are not
    rewritten"*, which is where fact 7's 139 files come from and what A-D8 rests on.
16. A first-token grammar over that field accepts `0.55 line; ships in 0.56`,
    `0.55 line, deferred to 0.56` and `0.55 (written), 0.56 (ships)` as **`0.55`** — run, not reasoned
    (A-D3's table).
13. At the tip, Gate 7 prints `[FAIL] Gate 7 ERRATA register (0 OPEN) — 2 OPEN errata` and
    `release-rehearsal` ends `ONE OR MORE GATES FAILED`.

---

## Item A — what ships is stated in a field made for the purpose, and the gate refuses anything else

**A-D1.** An RFC's **number** names the line it was **written in**. The milestone it **ships in** is a
different fact, and fact 12 shows the two have already diverged in both directions. The release record must
be built from the second.

**A-D2. The field a tool reads must be a field made for that purpose.** `**Milestone:**` is not one, and
this is the decision this item turns on:

- it is **prose in the live record** — fact 4 is bold, prose-tailed and line-wrapped;
- it is **absent from 139 of 253** released RFCs (fact 7);
- **nothing in production reads it.** Every occurrence in code is a test fixture — `rfc_evidence.rs:822`,
  `rfc_promote.rs:914`, `:922` (fact 14);
- it is **required but unenforced and ungoverned**: RFC 000 asks for the line and says in the same
  sentence that **no check enforces it**, and nowhere states what a legal value is (fact 15) — a field
  nothing validates and nothing reads is exactly how prose got in;
- and **its meaning is not uniform.** On RFC-0.55-001 it reads `0.55`, which is both where the RFC was
  written and where it shipped. On RFC-0.55-003 it was written to mean *ships in 0.56*, while that same
  line's own prose says *written in the 0.55 line*. One field, two senses, chosen per author.

Making the least-specified artifact in the repository load-bearing for *what gets marked `Implemented`*
is not a design. **A-D3 shows it is also unsafe.**

**A-D3. A prose field cannot be parsed safely, and the failure is silent — measured, not argued.** A
first-token grammar over that field was written, run against the tree, and then run against prose an author
could plausibly write in a field that is prose everywhere (fact 16):

| value | parses to | |
|---|---|---|
| `0.55` | `0.55` | correct |
| `**0.56, its first line — DECIDED BY THE OWNER…` | `0.56` | correct (fact 4's real line) |
| `0.55 line; ships in 0.56` | **`0.55`** | **wrong, and accepted** |
| `0.55 line, deferred to 0.56` | **`0.55`** | **wrong, and accepted** |
| `0.55 (written), 0.56 (ships)` | **`0.55`** | **wrong, and accepted** |
| `written in 0.55, ships 0.56` | `written` | refused |

The three middle rows are **E-163 reproduced through its own fix**: the RFC is selected, marked
`Implemented (0.55.0)`, and nothing says so. They are not contrived — RFC-0.55-003's real line contains the
words *"Written in the 0.55 line and deliberately not in the 0.55 cut"*, and an author compressing that
sentence into the field writes the third row almost exactly.

**A-D4. So the prose is not parsed at all.** A field is added whose value has **exactly one legal form**,
and the instrument that runs on every commit refuses anything else. The author is told the moment they
write it — not at a cut, by a tool nobody runs until then. A grammar tolerant enough to read prose is a
workaround kept in the architecture, which is what RFC-0.55-002's item C was rewritten to remove, one
document ago, for this reason.

**A-D5. `**Milestone:**` is left exactly as it is, and stays unread.** It keeps its loose narrative meaning,
RFC-0.55-003's explanation of *why* it waits stays where it is, and **no instrument reads it** — said here so
nobody wires a tool to it a second time. Where an RFC was written and shipped in one line the two fields
agree, which is harmless; only one of them is ever consulted.

**A-D6. The filename keeps a job, and it is not this one.** The name pattern answers *what is an RFC* —
needed, because `rfcs/accepted/README.md` is a keeper file (fact 6). The filename's number stops being
compared to the version anywhere.

**A-D7. No flag, and no fallback.** An `--exclude`, `--only` or `--force` moves the knowledge *that
RFC-0.55-003 does not ship in 0.55* into the operator's head at the moment of the command, which is exactly
where this project keeps finding it absent. A fallback to the filename when the field is missing would
restore E-163 in the one case nobody is looking at.

**A-D8. `done/` is out of scope and is not back-filled** — and this is not my judgement to make, it is
already the policy's: RFC 000's own section says *"Earlier RFCs are not retro-applied; released records are
not rewritten"* (fact 15). Fact 7's 139 files predate the 0.47 line that first asked for the header.

### Requirements

**A-R1.** A header field **`**Ships in:** <milestone>`** is added, whose **entire value is a bare
milestone** — `0.56`, nothing else on the line. It is **required of every RFC in `rfcs/proposed/` and
`rfcs/accepted/`** and is the only field any instrument consults for this question.

**A-R2.** A `consistency-check` subcheck **fails** an RFC in either folder whose `**Ships in:**` line is
absent, or whose value is not exactly a bare milestone. It runs with the other 36 on every invocation, so a
malformed value is refused **when it is written**, not when a cut starts.

**A-R3.** `rfc promote <version>` selects: files in `rfcs/accepted/` matching the RFC name pattern,
**then** those whose `**Ships in:**` equals the release's milestone — the version with its patch component
removed, so `0.55.0` and a later `0.55.1` both mean `0.55`. **No prose is parsed.** A selected file whose
field is absent or malformed makes the tool refuse and name it; A-R2 should make that unreachable, and the
two agree because A-R4 gives them one parser.

**A-R4.** The milestone grammar has **one** implementation, used by A-R2's subcheck and by `rfc promote`.
Per fact 11 it lives in `fjell-consistency-check`; it cannot live in `fjell-tools`, because nothing in the
other crate could reach it. Reuse `classify_tracking`'s grammar (fact 10) rather than writing a second.

**A-R5.** The four live RFCs get the field in the landing commit: `**Ships in:** 0.55` on RFC-0.55-001,
-002 and -004, and **`**Ships in:** 0.56` on RFC-0.55-003**.

**A-R6.** Tests: a `**Ships in:**` of `0.56` is not selected for `0.55.0` and is for `0.56.0`; an absent
field and a malformed one each fail A-R2's subcheck **and** make the tool refuse; and **every row of
A-D3's table that is prose is rejected by A-R2** rather than parsed — that table is the reason this item
has the shape it has, so it is the thing the tests must pin.

**A-R7.** Evidence: `cargo xtask rfc promote 0.55.0 --dry-run` names **RFC-0.55-001 and RFC-0.55-002 and
not RFC-0.55-003**. **It will still refuse, and that is correct and not this item's business**: 001 and 002
have no `**Evidence:**` line, which `rfc-evidence` requires of anything becoming `Implemented` from 0.45 on,
and supplying those from real markers is the cut's own work. **The requirement is on the selected set, not
the exit status** — read the printed list, not the return code.

**A-R8.** `v0-release-cycle.md`'s task 1 says *move `rfcs/accepted/RFC-<ver>-*.md`*; correct it to say
selection is by the declared `**Ships in:**` field, with fact 12 named so the reason survives.
`release-handoff.md` §0.1.1 currently tells the implementer to check the dry-run **by hand because the tool
cannot**; rewrite it rather than leave it stale — the tool reads the field, the gate holds the field, and a
dry-run list that surprises you means the field is wrong, so stop and escalate.

**A-R9.** Amend RFC 000's *Required header items (advisory)* section to name `**Ships in:**`, and to
record that **unlike the items beside it, this one is enforced** — by A-R2's subcheck, for RFCs in
`proposed/` and `accepted/`. Leaving the policy silent about a field a tool now depends on would repeat the
gap that produced E-163, and amending 000 is established practice, not a liberty: `e219a76`, `6639397`,
`4d8044a` and `0a40e77` have each done it. **Do not** restate the other advisory items as enforced, and do
not retro-apply anything.

**Not fixed here, and named so it is not mistaken for an oversight:** the rest of the header stays advisory
and unenforced. Specifying and checking `Status`, `Milestone` and `Tracks` across the corpus is a larger
change than this cut needs, and 000 itself warns that a rule nearly every document violates is a permanent
exception rather than a rule. **Report it if you disagree.**

### What this item said first, and why it was replaced

**The first version of item A selected on `**Milestone:**` directly**, with a first-token grammar and a
recorded warning not to simplify it. The owner asked for it to be re-read against the project's design
standard before acceptance, and it fails:

- **It kept a workaround in the architecture.** A grammar loose enough to read prose is the same mistake as
  the guard-owned allowlist that RFC-0.55-002's item C was rewritten to remove — **one document earlier,
  for the same reason.** Item B of this very RFC tightens a form and makes the loose fixture fail; item A
  was simultaneously writing a tolerant parser. **The document contradicted itself.**
- **It could be silently wrong**, which the first version never tested for. A-D3's table was produced by
  asking the question the owner's standard asks — *can a careful person spell around this?* — and three
  plausible values answer yes.
- **It read a field that nothing specifies, nothing else reads, and whose meaning varies by author**
  (A-D2). That it parsed today's four files correctly was the weakest possible evidence, and the first
  version offered exactly that as its proof.

**E-163's own stated remedy was wrong in the same way** — it said *"select on the `**Milestone:**` field
each record already carries"*, which is what this item was written to, and the entry is the architect's.
**It is amended in the same commit as this rewrite**, so the register does not go on recommending a remedy
that was refused on review; A-D2 and A-D3 are its reasons. Nothing about that is owed to the implementer.

## Item B — one parser owns an `Accepted` RFC's status line

**B-D1.** Two instruments read line 3 of every RFC by different rules (facts 8, 9), and only the stricter
runs **after** the cut has begun. Three RFCs and two handoffs carried a form the cut refuses through several
commits and reviews with all 36 subchecks green.

**B-D2. This is a contract to decide, not an oversight to patch.** The loose form is a **passing test
fixture** of the gate (fact 9). Someone chose it. The disagreement is only reachable by starting a cut,
which makes it **E-139's family** — and unlike E-139 there is no instrument behind it at all.

**B-D3. The strict form wins.** Line 3 is a **field two tools parse**; attribution is prose and belongs on
the `Tracks` or `Milestone` line, which is where this RFC's filing commit moved it. Relaxing `rfc promote`
instead would be the easy direction and the wrong one: it would discard the only parse that extracts a date.

**B-D4. The rule binds `Accepted` RFCs, and nothing else.** A `Proposed` RFC's line 3 (*"Proposed —
awaiting owner acceptance"*) is never parsed by a cut and stays free. Over-reaching here is the mistake
**E-162** recorded against A-D3's *"untouched"*.

**B-D5.** `rfcs/done/`'s `Implemented` lines are out of scope and are not back-filled (A-D6's reason).

### Requirements

**B-R1.** `rfc-status-folder` **fails** an RFC in `rfcs/accepted/` whose line 3 is not exactly
`**Status:** Accepted — accepted YYYY-MM-DD`.

**B-R2.** That form has **one** implementation, in `fjell-consistency-check` per fact 11, called by both
`rfc-status-folder` and `rfc_promote.rs:491`. Neither keeps a copy.

**B-R3.** `accepted_rfc_in_accepted_passes`'s loose fixture becomes a **failing** case, renamed to say what
it demonstrates, and a new passing case uses the canonical form. **Editing that fixture into the canonical
form and leaving it passing is not acceptable** — it would delete the evidence that the loose form is now
refused, which is the whole content of this item.

**B-R4. Measure before you extend — I did not.** `rfc_promote.rs:545` requires a handoff's line 5 to read
`(Accepted, …)`, and the same free form was live there too. **I did not measure whether any subcheck
enforces that line**, so this is a requirement to find out and report, not a prescribed shape: if no
instrument owns it, extend B-R1's treatment to it and say so; if one does, name it and leave it alone. Say
which you found in the review request.

---

## Negative cases — a build that does any of these has not met this RFC

1. **Parsing `**Milestone:**`, or any other prose field, for this decision** (A-D2, A-D3). A grammar that
   reads today's four files correctly is not evidence; A-D3's table is the test.
2. A fallback to the filename when `**Ships in:**` is missing or malformed (A-D7).
3. Any new flag that lets an operator include or exclude a file by hand (A-D7).
4. Writing `**Ships in:**` or `**Milestone:**` lines into `rfcs/done/`'s 139 files (A-D8).
5. Wiring any instrument to `**Milestone:**` (A-D5), or deleting RFC-0.55-003's narrative from it.
6. Editing the loose-form fixture into the canonical form and leaving it passing (B-R3).
7. Supplying an `**Evidence:**` line or a handoff directory for **RFC-0.55-003** in order to clear a
   refusal. Nothing has been built; both absences are honest, and this RFC exists so that the tool stops
   asking.
8. Relaxing `rfc_promote.rs:491` to accept the loose form instead of tightening the gate (B-D3).
9. Changing E-163's or E-164's date to get the cut out (`release-handoff.md` §5).
10. Treating A-R7's continued refusal as a failure of item A, or its disappearance as success, without
   reading the printed list.

## Size and scheduling

**Small, and it blocks the 0.55 cut.** Two tools, one shared parser in `fjell-consistency-check`, one new
subcheck, one field added to four files, one test's polarity reversed, two documentation corrections and one
erratum amendment. **The rewrite made it slightly larger** — a subcheck and a field where the first version
had a parser — and that is the point: the cost lands once, in a gate that runs every time, instead of in a
grammar that has to stay lucky. No kernel, service,
format or ABI change; no QEMU profile; nothing on the boot path. Both errata are OPEN and tracked by `0.55`,
so Gate 7 refuses the tag until they close — which is the register doing its job, not an obstacle to route
around.

**This is 0.55's third line and it precedes the cut.** It is not 0.56 work: the cut cannot start without it,
and the by-hand alternative the cycle document keeps written down is a five-task manual move with four
subchecks watching, performed under cut pressure — which is how `a130ace` committed three renames with none
of their status edits.

## Reproduce

```bash
cargo xtask rfc promote 0.55.0 --dry-run          # names RFC-0.55-003; writes nothing
grep -n 'format!("RFC-{milestone}-")' crates/fjell-tools/src/rfc_promote.rs
grep -n 'Milestone' crates/fjell-tools/src/rfc_promote.rs      # fixtures only
grep -m1 '^\*\*Milestone:\*\*' rfcs/accepted/RFC-0.55-003-*.md # bold, prose, wrapped
grep -rn 'Milestone:' --include='*.rs' tools/ crates/   # 3 hits, each inside a format! test fixture
sed -n '126,132p' rfcs/done/000-rfc-lifecycle-policy.md # required, "advisory: no check enforces it", no grammar
cargo test -p fjell-consistency-check rfc_status_folder        # the loose form passes today
./target/debug/fjell-tools release-rehearsal | grep 'Gate 7'   # 2 OPEN errata
```

# Amendment 1 — 2026-12-06, at the round-1 review: items A and B are built

*Appended and dated. **E-163 and E-164 are CLOSED** by this round; **E-165 is filed OPEN** against a third
line of E-164's class that the implementer found, reported, and correctly did not fix, and it is this
amendment's **B-R5**.*

**1. Items A and B are accepted, verified at the tree.** `**Ships in:**` is on all four RFCs with **0.56 on
RFC-0.55-003** — the value that decides everything. One reader (`ships_in::declared`,
`tools/fjell-consistency-check/src/ships_in.rs:63`) is called by the new `ships-in` subcheck and by
`crates/fjell-tools/src/rfc_promote.rs:149`. The architect's own runs: `rfc promote 0.55.0 --dry-run` names
**-001, -002 and -004 and not -003**; `0.56.0` names **-003 only**. `consistency-check` reads
`PASS (37 subchecks)` with `ships-in` among them, `cargo fmt --all --check` is clean, and the only failing
gate is **Gate 7 on the OPEN errata**, which is what it is for.

**2. B-R4 was answered the way the requirement was written — measured, with a control, at the whole gate.**
No instrument owned a handoff's line 5: loosening RFC-0.55-001's left `handoff-status` *and the entire*
`consistency-check --all` passing while the cut refused it. **Running the whole gate rather than the
subcheck the grep named is the discipline this project has had to learn twice**, and it was applied without
being told. The treatment was extended to that line, and the tool's own reading was kept neither tighter nor
looser than it was — the restraint is right: widening a parser while fixing a parser is how this class
spreads.

**3. B-R3 was met in the form that keeps the evidence.** The fixture that asserted SUCCESS on the loose
form is *kept with its polarity reversed* and renamed
`the_loose_accepted_form_the_cut_refuses_now_fails_the_gate`, asserting exactly one problem and that
problem by name. Editing it quiet was negative case 6 and the temptation was real.

**4. The mutation harness was wrong first, and saying so is the reason the table means anything.** The
first campaign printed **twelve INVALID** rows — including for a one-token change — because the harness
matched `^error:`, which `cargo test` also prints as *"error: test failed"*, and because it stopped at the
first failing binary with no `--no-fail-fast`. **An all-INVALID table looks like a result and is not.**
Both faults were found and fixed before the submitted table, which is twelve RED each by a named failing
test. This is the register's own standing rule on RED-versus-INVALID, applied by the person it would have
flattered to ignore.

**5. The `net` tier's failure is `v1-limitations.md` row 19 manifesting, and is not this change.** The
signature — `storaged: io incomplete after 500000 poll rounds`, `M6: block I/O error`, `M7:FAIL` — is
exactly row 19: *"A healthy disk that is merely slow fails the boot."* Its cause was given by
**RFC-0.41-006** and **E-104 is CLOSED**; what that RFC left unknown is what makes one request take
seconds. **Verified independently:** `git diff --stat 337a3ca HEAD -- crates ':!crates/fjell-tools'` is
empty and no prebuilt, release artefact or QEMU test moved, so no runtime code exists in this change to
have caused it.

**The handling was right, and the part that matters is what was *not* claimed.** The implementer did not
offer "I did not touch the boot path" as the answer, re-ran the tier alone twice, restored the derived
`result-summary.txt` the failing run had rewritten, declined to re-run the full suite on grounds of machine
cost, and **said plainly that the tip has no green full `test-all`** rather than presenting 45/46 as a pass.

**But two isolated passes do not satisfy exit criterion 5, and nothing here says they do.** Criterion 5 is
`cargo xtask test-all`, judged **at the release commit**, which does not yet exist. If row 19 bites there,
the answer is **not** to re-run quietly until green: record the failure *and* the re-run in the release
record, as the 0.32.0 cut recorded two failing profiles rather than inheriting 0.31.0's claim of success.
A known limitation reproducing is a fact about the release, not an inconvenience to tidy away.

**6. B-R5 — the third line of the class, which this RFC now owns.** `rfc_promote.rs` requires a handoff's
**line 3** to carry `**Governing RFC:**` and the `../../accepted/<name>` link, and rewrites that link on
promotion; `handoff-status` finds the link on **any** line and checks only that it resolves. The architect
measured it: moved to line 4, `handoff-status` reads `PASS (104 handoffs checked)` and the whole
`consistency-check --all` reads `PASS (37 subchecks)`, while the cut refuses and names the file. **Filed as
E-165**, latent today because all 104 handoffs have it on line 3.

**B-R5.** Hold the governing-RFC link's **position** through `status::`, read by the same function
`rfc_promote.rs` uses, so `handoff-status` fails a handoff whose line 3 is not that line. **Closes E-165.**
Apply it to the line the cut actually reads and no further: do not start checking other header lines'
positions, and do not touch `rfcs/done/`.

**Why this is an entry and not an amendment to E-164** — stated because the distinction keeps being the
useful one: E-164 named **two lines**, so its fix closed two lines and left a third standing *while that
fix was being built*. Naming instances instead of naming the class is the same failure **E-162** recorded
against **E-158** one milestone line ago.

**7. Two things read and deliberately left.** `rfc_file_id` takes the filename's milestone through
`classify_tracking`, so `RFC-0.055-001-…` still parses as a name — pre-existing looseness, and harmless now
that the filename decides nothing but *whether this is an RFC*, with `ships-in` failing anything that slips
through. And the unused `repo()` helper removed in `22d0c03` was a dead-code warning left by the
implementer's own RFC-0.55-002 item C commit, found in passing and fixed in passing, which is the standing
expectation rather than a favour.

# Amendment 2 — 2026-12-06, at the round-2 review: B-R5 is built and RFC-0.55-004 is complete

*Appended and dated. **E-165 is CLOSED.** All three errata this RFC tracked — **E-163, E-164, E-165** —
are closed, the register stands at **0 OPEN**, and `release-rehearsal` reports **ALL MECHANICAL GATES
PASS**. Nothing is owed to the implementer on this line.*

**8. B-R5 is accepted, verified with a before-and-after control on a handoff the implementer did not use.**
`status::accepted_handoff_governing_line_ok` is **one implementation** (`status.rs:208`) with **two call
sites** — the gate at `handoff_status.rs:129` and the cut at `rfc_promote.rs:573`, which dropped its inline
test. It binds only when the governing RFC is `Accepted`, as line 5 does; no other header line's position
is checked and `rfcs/done/` is untouched.

The control is the part that makes this a result rather than a report. **The same probe that on 2026-12-05
left `handoff-status: PASS (104 handoffs checked)` and `consistency-check: PASS (37 subchecks)` now makes
`handoff-status: FAIL` and the whole check fail**, while the cut refuses the same file — run on
RFC-0.55-002's handoff rather than RFC-0.55-001's, so the rule is not fitted to the file it was found on.
Restored; tree clean. **The gate and the cut now agree about a line they disagreed about**, which is the
whole content of E-164's class.

**9. The GREEN mutation is the most valuable thing in this round, and the way it was handled is why.**
**C5** — putting the tool back on its own loose test — came back **GREEN**. The implementer did not accept
that: the reason was that **nothing tested the cut's own line-3 reading**, because the one existing refusal
test exercised a different thing (it repointed `accepted/` to `done/`). A test was added covering the label
not opening the line, the wrong file, and the link on line 4; C5 is then RED.

**And the claim made for that test was bounded exactly right.** They wrote that it pins the tool's
**behaviour** to the gate's, **not** that there is literally one implementation — *"which only reading the
two call sites shows."* That is the correct epistemic statement about what a behavioural test can and
cannot establish, and it is the distinction this register has had to learn repeatedly (**E-159**'s text
match on a probe; a check passing on evidence it supplies itself). **The reading they said was required is
recorded in §8 above**, performed by the architect: one function, two call sites, no duplicate. The claim
and the evidence for it are now both on the record, from the two different parties who can supply them.

**10. Declining the full `test-all` re-run was correct, with the reason stated.** This round changes a
consistency gate and one line of a tool's source — no runtime code, no prebuilt — so round 1's QEMU results
stand. **The tip still has no green full `test-all`**, which the implementer said plainly rather than
leaving implied, and which **exit criterion 5 must settle at the release commit** under Amendment 1 §5's
ruling: if row 19 reproduces there, record the failure *and* the re-run.

**11. RFC-0.55-004 is complete.** It stays `Accepted` in `accepted/` until 0.55 ships, which is what the
folder is for, and its `**Ships in:** 0.55` is what will select it. **The 0.55 cut is now unblocked**: its
entry criteria hold, Gate 7 is green, and `rfc promote 0.55.0 --dry-run` selects RFC-0.55-001, -002 and
-004 and not -003. The cut is a separate piece of work under
[`docs/src/releasing/release-handoff.md`](../../docs/src/releasing/release-handoff.md), executed by the
implementer per the Roles table, with **exit criterion 8 reserved to the architect** and **§0.1.1 now
rewritten by the implementer** to say the tool reads the field and the gate holds it.
