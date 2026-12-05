# Developer Handoff — RFC-0.55-004: What ships is decided by the record, not by the filename

**Governing RFC:** [RFC-0.55-004](../../accepted/RFC-0.55-004-what-ships-is-decided-by-the-record-not-the-filename.md)
**Milestone:** 0.55
**Status:** inherited from the governing RFC (Accepted, 2026-12-05)
**Audience:** implementation model

---

## 0. What this is, and why it is urgent

**The 0.55 cut cannot start until this lands.** `cargo xtask rfc promote 0.55.0` selects what to mark
`Implemented` from a filename prefix, so it selects **RFC-0.55-003** — accepted for **0.56**, with nothing
built. The tool is all-or-nothing, so the only outcomes available today are *mark an unbuilt RFC
Implemented* or *refuse for ever*. **E-163.** Clearing that refusal exposed a second defect: two instruments
read line 3 of every RFC by different rules and the stricter one runs only after a cut begins. **E-164.**

Both errata are **OPEN** and tracked by this RFC, so **Gate 7 reports `2 OPEN errata` and
`release-rehearsal` ends `ONE OR MORE GATES FAILED`.** That is expected, it is the register refusing the
tag, and **it is not something you broke.** It goes green when the architect closes the errata on your
submission — **do not close them yourself, and do not touch their dates** (`release-handoff.md` §5).

Read the RFC. It carries **16 measured facts**, each with the file and line it was read at. The two that
decide the design are **fact 15** (the `**Milestone:**` field is required only *advisorily*, RFC 000 says in
the same sentence that no check enforces it, and no grammar is specified anywhere) and **A-D3's table**
(a first-token grammar over that field silently returns the *wrong* milestone for three plausible prose
values).

## 1. Order

**Item A first, then item B.** A defines the new field and brings the shared parser into
`fjell-consistency-check`; B reuses that placement. Either order compiles, but doing A first means the
parser lands once with its own tests.

A-R9 (amending RFC 000's advisory header list) goes with item A.

## 2. The traps

1. **Do not parse prose.** Not `**Milestone:**`, not any free-form field, not "just the first token". This
   is negative case 1 and the reason item A was rewritten before you saw it. **A grammar that reads today's
   four files correctly is not evidence** — A-D3's table is the test, and your tests must pin it.
2. **`**Milestone:**` stays exactly as it is and stays unread.** Do not wire an instrument to it, do not
   tidy it, and **do not delete RFC-0.55-003's narrative from it** — the explanation of why it waits is the
   record.
3. **No flag.** No `--exclude`, `--only` or `--force`. A-D7 says why: it moves the knowledge into the
   operator's head at the one moment this project keeps finding it absent.
4. **No fallback to the filename** when `**Ships in:**` is missing or malformed. Refuse and name the file.
   A fallback restores E-163 in the one case nobody is looking at.
5. **Do not supply an `**Evidence:**` line or a handoff directory for RFC-0.55-003** to make a refusal go
   away. Nothing is built; both absences are honest, and this RFC exists so the tool stops asking.
6. **`rfc promote 0.55.0 --dry-run` will still refuse after item A lands, and that is correct.**
   RFC-0.55-001 and -002 have no `**Evidence:**` line, which `rfc-evidence` requires of anything becoming
   `Implemented`; supplying those from real markers is the **cut's** work, not yours. **A-R7's requirement
   is on the printed list, not the exit status** — read the list. Treating the refusal as item A failing,
   or its disappearance as success, is negative case 10.
7. **Item B: do not edit the loose fixture into the canonical form and leave it passing.**
   `accepted_rfc_in_accepted_passes` feeds `**Status:** Accepted — by the owner, 2026-08-03` and asserts
   SUCCESS (`rfc_status_folder.rs:165`). It must become a **failing** case, renamed to say what it
   demonstrates, with a new passing case using the canonical form. Editing it quiet would delete the
   evidence that the loose form is now refused, which is the whole content of the item.
8. **Do not relax `rfc_promote.rs:491` instead of tightening the gate.** That is the easy direction and it
   discards the only parse that extracts a date.
9. **No back-fill.** Do not add `**Ships in:**` or `**Milestone:**` to `rfcs/done/`'s 139 field-less files.
   RFC 000 itself says earlier RFCs are not retro-applied and released records are not rewritten.
10. **The subcheck count moves 36 → 37.** `consistency-check` computes it, so nothing breaks — but
    `CHANGELOG.md`, `releases/0.52.0.md`, `0.53.0.md`, `0.54.0.md` and two earlier handoffs say *36*, and
    every one of those is a released record or a dated statement. **Leave all of them.** Re-measure the new
    count from the tool's output; never edit a count from memory.

## 3. Item A touch list

- A new header field `**Ships in:** <milestone>` on the **four** live RFCs (A-R5): `0.55` on RFC-0.55-001,
  -002 and **-004**, and **`0.56` on RFC-0.55-003**. Getting that last one backwards is the defect.
- A new `consistency-check` subcheck (A-R2) failing an RFC in `proposed/` or `accepted/` whose field is
  absent or is not exactly a bare milestone.
- `crates/fjell-tools/src/rfc_promote.rs` selection (A-R3): name pattern, then the field. The filename's
  number stops being compared to the version anywhere.
- One milestone parser (A-R4), in `fjell-consistency-check` — **it cannot live in `fjell-tools`**, because
  `crates/fjell-tools/Cargo.toml:23` depends on that crate and **the reverse is not a dependency**. Reuse
  `classify_tracking`'s grammar (`errata.rs:42`) rather than writing a second.
- `docs/src/releasing/v0-release-cycle.md` task 1, and `release-handoff.md` **§0.1.1** — which currently
  tells you to check the dry-run *by hand because the tool cannot*. Once the tool reads the field that
  instruction changes meaning: **rewrite it, do not leave it** (A-R8).
- `rfcs/done/000-rfc-lifecycle-policy.md`'s *Required header items (advisory)* section (A-R9): name the new
  field and record that, **unlike the items beside it, this one is enforced**. Do not restate the others as
  enforced, and do not retro-apply.

## 4. Item B touch list

- `tools/fjell-consistency-check/src/rfc_status_folder.rs` (B-R1): fail an RFC in `accepted/` whose line 3
  is not exactly `**Status:** Accepted — accepted YYYY-MM-DD`. One implementation of that form, shared with
  `rfc_promote.rs:491` (B-R2).
- The fixture's polarity (B-R3, trap 7).
- **B-R4 is a requirement to measure, not a shape.** `rfc_promote.rs:545` requires a handoff's line 5 to
  read `(Accepted, …)`, and the same free form was live there too. **The architect did not measure whether
  any subcheck enforces that line and says so rather than guessing.** Find out: if no instrument owns it,
  extend B-R1's treatment and say so; if one does, name it and leave it alone. **Say which you found in the
  review request** — that answer is wanted either way.

## 5. Prohibited shortcuts

- Do not change `rfc promote`'s all-or-nothing behaviour. It is a property worth keeping and the reason
  `a130ace` cannot recur.
- Do not change what `rfc-evidence` requires, or the `**Evidence:**` field.
- Do not promote anything, move anything into `rfcs/done/`, or begin any part of the cut. The cut is a
  separate piece of work with its own standing handoff, and it starts after this is reviewed.
- Do not start RFC-0.55-003. It is 0.56's first line and has no handoff.

## 6. Required evidence

- `cargo xtask rfc promote 0.55.0 --dry-run` output, **in full**, showing the selected list is
  RFC-0.55-001, -002 and -004 and **not** -003 — and whatever it then refuses for (A-R7).
- The same for `0.56.0`, showing **-003 selected**.
- Tests for: the `0.56` field not selected at `0.55.0`; an absent field and a malformed one failing the
  subcheck **and** making the tool refuse; and **every prose row of A-D3's table rejected rather than
  parsed**.
- `consistency-check --all` with the new count, `cargo xtask test-all`, `cargo fmt --all --check`,
  `release-rehearsal` (Gate 7 will still fail on the two OPEN errata — include it anyway and say so).
- Mutation evidence for the two load-bearing claims: that a prose value cannot be accepted, and that the
  loose status form is now refused. **A RED needs a named failure; a compile error is INVALID.**
- If a requirement here cannot be satisfied as written, **stop and say so in the review request.** Four of
  the architect's requirements per line have been wrong on this milestone (**E-158**, **E-162**), and
  item A of this very RFC was rewritten after the owner asked for it to be re-read. **An escalation is the
  expected outcome of finding one, not a failure.**

## 7. Review request

Standard format, `.git-exclude/review-requests/review-request-0.55-004.md`.

Flag for focused review: anything that looked like success and you checked anyway; B-R4's answer; any count
you re-derived and found different; and any place where you were tempted to make a parser more tolerant.
