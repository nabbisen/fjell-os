# RFC-0.55-004: What ships is decided by the record, not by the filename — and one parser owns an RFC's status line

**Status:** Proposed
**Milestone:** 0.55
**Author:** architect
**Errata:** closes **E-163** and **E-164** if its requirements are met. Both are OPEN and tracked by `0.55`, so
**Gate 7 refuses the 0.55 tag until this lands.** Nothing else.
**Touches (proposed):** `crates/fjell-tools/src/rfc_promote.rs` (selection, and the status-line parse it owns
today); `tools/fjell-consistency-check/src/rfc_status_folder.rs` (the form, and one test's polarity);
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
13. At the tip, Gate 7 prints `[FAIL] Gate 7 ERRATA register (0 OPEN) — 2 OPEN errata` and
    `release-rehearsal` ends `ONE OR MORE GATES FAILED`.

---

## Item A — promotion selects on the milestone the record declares

**A-D1.** An RFC's **number** names the line it was **written in**. The milestone it **ships in** is a
different fact. Both are in the record; only the second is a shipping claim, and fact 12 shows they have
already diverged in the other direction.

**A-D2. The filename keeps a job, and it is not this one.** The name pattern answers *what is an RFC* —
needed, because `rfcs/accepted/README.md` is a keeper file with no field to read (fact 6). Selection becomes
two steps with distinct questions: *is this an RFC?* from the name, *does it ship now?* from the record. The
filename number must stop being compared to the version at all.

**A-D3. Fail-closed, never fall back.** An accepted file that matches the name pattern and whose milestone
cannot be read must make the tool **refuse and name it**. A fallback to the filename when the field is
missing would restore E-163 exactly, in the one case where nobody is looking.

**A-D4. The field needs a stated grammar, because the record already breaks the obvious one.** Fact 4 is
bold, prose-tailed and line-wrapped. A requirement written from fact 5 alone would be unsatisfiable against
the tree it governs — which is the failure this milestone has filed twice (**E-158**, **E-162**).

**A-D5. No flag.** An `--exclude`, `--only` or `--force` would be a workaround kept in the architecture: it
moves the knowledge *that RFC-0.55-003 does not ship in 0.55* into the operator's head at the moment of the
command, which is precisely where this project has repeatedly found it is not. The field is already written,
already reviewed, and already part of the record.

**A-D6. `done/` is out of scope and is not back-filled.** The tool reads `accepted/`. Fact 7's 139 files are
released records, and this project does not rewrite those.

### Requirements

**A-R1.** Selection is: files in `rfcs/accepted/` whose name matches the RFC pattern, **then** those whose
**declared milestone** equals the release's milestone. The release's milestone is the version with its patch
component removed — `0.55.0` and a later `0.55.1` both mean `0.55`. The filename's number participates in
neither comparison.

**A-R2.** The declared milestone is read as: the **first** line beginning `**Milestone:**`; its remainder
with `**` removed and trimmed; **its first whitespace-delimited token**, with any trailing `.`, `,`, `;` or
`:` stripped. The result must parse as a bare milestone by the same grammar `classify_tracking` applies
(fact 10); anything else is a refusal under A-D3.

> **This grammar was run against every live record before this RFC was filed**, and yields `0.55` for
> RFC-0.55-001, -002 and -004, `0.56` for RFC-0.55-003's awkward line (fact 4), and nothing for
> `rfcs/accepted/README.md` (fact 6), which A-D2 excludes by name anyway.
>
> **The trap, recorded so nobody re-introduces it:** the first grammar written here truncated the value at
> the first `,`, `—` **or `.`**, which looks reasonable and returns **`0`** for every file in the tree,
> because the separator is inside the version. It was caught by running it, not by reading it. **Do not
> "simplify" this to a delimiter split.**

**A-R3.** The milestone grammar has **one** implementation. Per fact 11 the shared item lives in
`fjell-consistency-check` and `rfc_promote.rs` calls it; it cannot live in `fjell-tools`, because nothing in
the other crate could reach it. Do not write a second parser.

**A-R4.** A test using **fact 4's line verbatim** — bold, prose tail and continuation — asserts the file is
**not** selected for `0.55.0` and **is** selected for `0.56.0`.

**A-R5.** A test asserts that an accepted RFC matching the name pattern with no `**Milestone:**` line, and
one with an unparseable value, each make the tool refuse and name the file.

**A-R6.** Evidence: `cargo xtask rfc promote 0.55.0 --dry-run` names **RFC-0.55-001 and RFC-0.55-002 and not
RFC-0.55-003**. **It will still refuse, and that is correct and not this item's business**: 001 and 002 have
no `**Evidence:**` line, which `rfc-evidence` requires of anything becoming `Implemented` from 0.45 on, and
supplying those from real markers is the cut's own work. **The requirement is on the selected set, not on
the exit status** — read the printed list, not the return code.

**A-R7.** `v0-release-cycle.md`'s task 1 says *move `rfcs/accepted/RFC-<ver>-*.md`*; correct it to say
selection is by the declared milestone, with fact 12 named so the reason survives. `release-handoff.md`
§0.1.1 currently tells the implementer to check the dry-run **by hand because the tool cannot**; once the
tool reads the field that instruction changes meaning, so rewrite it rather than leave it: the tool reads
the field, and a dry-run list that surprises you means **the field is wrong** — stop and escalate.

---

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

1. A fallback to the filename when the `**Milestone:**` field is missing or unparseable (A-D3).
2. Any new flag that lets an operator include or exclude a file by hand (A-D5).
3. Writing `**Milestone:**` lines into `rfcs/done/`'s 139 files (A-D6).
4. Editing the loose-form fixture into the canonical form and leaving it passing (B-R3).
5. Supplying an `**Evidence:**` line or a handoff directory for **RFC-0.55-003** in order to clear a
   refusal. Nothing has been built; both absences are honest, and this RFC exists so that the tool stops
   asking.
6. Relaxing `rfc_promote.rs:491` to accept the loose form instead of tightening the gate (B-D3).
7. Changing E-163's or E-164's date to get the cut out (`release-handoff.md` §5).
8. Treating A-R6's continued refusal as a failure of item A, or its disappearance as success, without
   reading the printed list.

## Size and scheduling

**Small, and it blocks the 0.55 cut.** Two tools, one shared parser moved or added in
`fjell-consistency-check`, one test's polarity reversed, two documentation corrections. No kernel, service,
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
cargo test -p fjell-consistency-check rfc_status_folder        # the loose form passes today
./target/debug/fjell-tools release-rehearsal | grep 'Gate 7'   # 2 OPEN errata
```
