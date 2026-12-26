# RFC-0.56-001: One definition of a run's summary, and a run that declares what it ran against

**Status:** Implemented (0.56.0) — accepted 2026-12-08
**Milestone:** 0.56
**Ships in:** 0.56
**Written:** 2026-12-07, in the 0.55 line, at `3f968f5`
**Author:** architect
**Errata:** this RFC resolves no register entry on its own.
**Evidence:** file:crates/fjell-tools/src/run_summary.rs, test:crates/fjell-tools/src/run_summary.rs::the_json_is_one_object_with_the_schema_first, test:crates/fjell-tools/src/run_summary.rs::a_truncated_summary_is_refused_as_not_json, test:crates/fjell-tools/src/run_summary.rs::an_unknown_schema_version_is_refused_naming_both, test:crates/fjell-tools/src/run_summary.rs::an_internally_consistent_run_of_eighteen_tiers_is_not_the_trees_forty_eight, test:crates/fjell-tools/src/trust_report.rs::the_verdict_moves_with_the_trees_plan, test:crates/fjell-tools/src/trust_report.rs::a_stale_full_run_is_named_even_behind_a_newer_partial_one

**Context, not a claim.** **E-168**'s remedy shipped in `0.55.0` and its register status is final; this
line is about what that remedy could not reach, which the `0.55.0` record carries as a residue. **E-014**
— *instruments deciding by fixed-string match*, ACCEPTED, tracked to RFC-0.29-002 — is the class this
belongs to.

E-168 was *the trust report names a run by directory name, so a `--no-qemu` run can become a release's test
evidence*. Its fix made the reader stricter: a run whose summary carries a skipped row is refused, and §6
prints what it read. That is better, and it is still a **proxy**. The question a release needs answered is
*did this run cover the tiers this tree has*, and nothing in the tree can answer it, because the summary
does not say what it ran against and no two parties agree on what the summary is.

## What is true now, measured

Every statement below was read at the file or produced by running the thing named, on 2026-12-07 at
`3f968f5`, before this document was written — the standard RFC-0.55-003 set after **E-158** and **E-162**
each shipped a requirement written from the shape its author expected.

1. **The format has one writer and the writer is private.** `fn format_summary_json(results:
   &[TierResult]) -> String` — `crates/fjell-tools/src/test_all.rs:639`, no `pub`. One production call
   site, `:348`. There is no type for the serialized form: each row is built with `format!` and `{:?}`
   (`:650-657`).
2. **The reader does not parse it; it matches substrings.** `crates/fjell-tools/src/trust_report.rs`:
   `line.contains(",\"skip_note\":")` (`:420`), `",\"not_gated_reason\":"` (`:423`),
   `"\"passed\":true"` (`:425`), `"\"passed\":false"` (`:427`). Row shape is judged by
   `starts_with('{')` and `ends_with('}')`/`ends_with("},")` (`:418`).
3. **The coupling between the two is recorded in prose, nowhere else.** `trust_report.rs:402` names
   `test_all::format_summary_json` in a comment and argues the reader's correctness from it — *"A label is
   written with `{:?}`, so a quote inside one is escaped and cannot spell `,\"skip_note\":`"*. Comments at
   `:655` and `:740` say the same of the fixtures. **Nothing in the type system connects writer to
   reader**, so the argument is re-derived by a person each time either side is edited.
4. **A third copy of the shape lives in the reader's tests.** `trust_report.rs:655` onward builds rows by
   hand, `:740` reproduces the `{:?}` escaping by hand. Three places know one format; none owns it.
5. **The writer emits Rust debug escapes, not JSON escapes.** Measured, by running it:
   `format!("{:?}", "tier\u{1f}label")` prints `"tier\u{1f}label"`, which is not JSON — JSON spells that
   escape `\u001f`. **Latent, not live:** every tier id, label and log path on this tree is
   ASCII-printable. It is latent only because no label has ever contained a control character.
6. **The test that says the output is valid does not check validity.**
   `format_summary_json_is_valid_array` (`test_all.rs:741`) asserts three things: the text starts with
   `[`, the trimmed text ends with `]`, and the text contains `"passed":true`. It parses no JSON and
   examines no array. The output in item 5 passes it.
7. **The reader's own guarantee is a tautology.** `coverage_of_summary`'s doc (`trust_report.rs:396`):
   *"`Some` only for a run in which **every tier its own summary defines was gated**"*. A summary defines
   exactly the rows it carries, so the condition is satisfied by construction for any run with no skip
   row — including a run of eighteen tiers.
8. **And that is not a hypothetical.** Running the rule as written over every summary in `tests/runs` at
   this tip: **370 summaries, 260 accepted, 110 refused; of the 260 accepted, 254 carry fewer than 46
   rows.** Accepted row counts run 18 to 46, and **only 6 of the 260 carry 46**. The commonest accepted
   shape is 33 rows (82 of them). So acceptance by this rule says nothing about coverage; today's
   correctness rests entirely on `latest_full_run` taking the newest directory name (`:444`) and on the
   tier set having only ever grown.
9. **The oracle already exists, in the same crate, and the reader does not call it.**
   `test_all::planned_tier_count(root)` (`test_all.rs:80-88`) returns `FIXED_TIER_IDS.len() +
   SMOKE_PROFILES.len() + negatives` — 6 + 4 + 36 = 46 on this tree — and its own doc says it is
   ***"Not** a count of what a particular run produced"*. `FIXED_TIER_IDS` (`:70`) names the six fixed
   tiers. The question *"does this run cover the tier set"* is one function call away from the reader and
   is not asked.
10. **`serde`/`serde_json` are already in `Cargo.lock`** — `serde_json 1.0.150` at `Cargo.lock:1886`,
    reached from `criterion`, `wit-component` and `wit-parser` — and `fjell-tools` is `publish = false`
    and host-only (`crates/fjell-tools/Cargo.toml`). The cycle document's dependency statement is about
    **published** crates: *"the published crates and the kernel have no third-party dependencies at all"*
    (`docs/src/releasing/v1-limitations.md:1151`), and a gate checks that before printing it.

## Why this fails the project's design bar

The bar is *finally clean, safe and secure, and robust and sophisticated*, and *APIs and UI/UX for users
not to be confused or misunderstand*. Three readings of one file, a correctness argument that lives in a
comment, a test named for a property it does not test, and a guarantee that is true by construction are
each a workaround kept in the architecture. The cost is not hypothetical: **E-168 existed because a
`--no-qemu` run could become a release's evidence**, and the fix closed the one path found rather than the
question. A reader of `releases/trust-report.txt` §6 sees *"all 46 tiers gated"* and reasonably concludes
the release was tested against this tree's tier set. That conclusion is not what the line means.

This is also the shape RFC-0.55-004 settled and the owner accepted — *what ships is decided by the record,
not the filename*, with **one parser both tools read** (`status::accepted_line_date`, after **E-164** found
two instruments disagreeing about line 3). The same remedy, one artefact over.

## The decisions

**D1 — One declared type, one serializer, one parser.** The summary's serialized form becomes a type in a
module both `test_all` and `trust_report` depend on: the run's identity, the schema version, the planned
tier set, and one row per tier. `test_all` writes it by serializing that type; `trust_report` reads it by
deserializing that type. **No substring match on a row survives this line.**

**D2 — The serializer is `serde_json`, not a hand-written escape table.** A JSON file is written by a JSON
writer. It adds **no package to `Cargo.lock`** (item 10) and touches no published crate. The implementer
verifies with `cargo tree` before and after that the resolved graph gains an edge and not a package, and
records the before/after in the handoff. *Alternative considered and rejected:* keep the hand-rolled writer
and add an escape table plus a round-trip test. It is cheaper today and leaves one more thing this project
maintains itself for no gain in safety.

**D3 — The summary declares the tier set it ran against.** At write time the run records the **planned tier
ids** from the tree it ran on, not just the rows it produced — `planned_tier_count`'s inputs
(`FIXED_TIER_IDS`, `SMOKE_PROFILES`, the discovered negative categories) become a planned **set**, and the
count becomes its length. A row whose id is not in the planned set, and a planned id with no row, are both
nameable.

**D4 — The reader compares sets, and says which comparison it made.** A run is full evidence if and only if
its declared planned set equals the set of ids its rows carry **and** every row is gated. §6 prints the
comparison it performed, not a count — a count is what a reader cannot check.

**D5 — Stale evidence is named as stale, not silently cited.** The reader also compares the summary's
declared planned set with the planned set of the tree being released. A run that predates a new tier is
reported as *evidence from an older tier set, naming the difference*, and is not cited as full coverage.
This is the case `latest_full_run`'s "newest name wins" cannot see today, and the one that will bite the
first time a tier is removed rather than added.

**D6 — The schema carries a version and the parser refuses an unknown one by name.** Not "ignores an
unknown field": refuses, naming the version it read and the versions it knows. A reader that guesses is how
item 2 came to exist.

**D7 — The test that claims validity parses.** `format_summary_json_is_valid_array` is replaced by a
round-trip test over the real type, plus a case whose label contains a control character — the input that
breaks the current writer (item 5) and passes the current test.

**D8 — Forward only, and a legacy summary is never full evidence.** Existing run directories are not
migrated and not deleted. The parser may read the legacy shape so §6 can still describe an old run, but a
legacy summary **cannot declare a planned set**, so it is never cited as full coverage — it is reported as
*pre-schema evidence*. The practical consequence is that the first cut after this line must run
`cargo xtask test-all` on the new writer, which every cut does anyway.

## What this does not do, so a green is not over-read

* It does not make a passing tier mean the thing it tests works. Coverage is a set comparison, nothing more.
* It does not verify that a planned tier is a *useful* tier: `planned_tier_count` derives the set from the
  tree, so a tier deleted from the tree disappears from both sides of D4's comparison and the run still
  reads complete. D5 catches the version of this that matters to a release — evidence older than the
  change — and nothing here catches a tier removed and a run taken on the same commit.
* It does not touch `tests/runs/` being absent from a clone, so §6 still cites a directory a reader cannot
  open. **That is RFC-0.56-002's subject, not this one's.**

## Acceptance criteria

1. One module defines the summary type; `grep` finds no `line.contains(",\"` in `trust_report.rs`.
2. `cargo xtask test-all` writes a summary that round-trips through the parser.
3. A summary whose label contains `\u{1f}` round-trips, and the pre-line writer's output for the same
   label is demonstrated to be rejected by a JSON parser — the control, run and recorded.
4. A run missing one planned tier is **refused and named** (the tier, not a count), demonstrated against a
   constructed summary.
5. A run whose declared planned set is smaller than the tree's is reported as stale, naming the difference.
6. An unknown schema version is refused, naming both versions.
7. §6 of `releases/trust-report.txt` states the comparison it performed.
8. `cargo xtask consistency-check --all` stays green, and the subcheck count is unchanged by this line
   unless D4's comparison gets one of its own — which this RFC does not propose.
