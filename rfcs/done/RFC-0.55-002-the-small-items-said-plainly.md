# RFC-0.55-002: The small items said plainly — one function decides what an existing Release means, a node's image can be read without being touched, and a second mirror selection becomes unwritable

**Status:** Implemented (0.55.0) — accepted 2026-12-05
**Milestone:** 0.55
**Ships in:** 0.55
**Evidence:** file:crates/fjell-tools/src/release_preflight.rs, file:crates/fjell-tools/src/disk_explain.rs, file:crates/formats/fjell-upgrade-format/src/report.rs, file:crates/formats/fjell-upgrade-format/tests/bcb_generation.rs, test:crates/fjell-tools/tests/release_preflight_cli.rs::an_existing_release_is_nothing_to_do_on_both_triggers_in_the_same_words, test:crates/fjell-tools/tests/disk_explain_cli.rs::one_damaged_boot_control_mirror_names_the_mirror_selected, test:crates/formats/fjell-upgrade-format/tests/bcb_generation.rs::the_type_has_no_accessor_constructor_or_public_field
**Tracks.** Scope `.git-exclude/handoff/scope-0.55.md`, items 6 and 8. Both were put to the owner with the evidence below and **both were accepted on 2026-12-05**; neither is a recommendation this RFC is still asking for. Item 7 (the ADR) is **not** in this RFC — see *Not in this RFC*.
**Errata:** closes **E-152** if item A's requirements are met. Nothing else.
**Touches (proposed):** A — `crates/fjell-tools/src/release_preflight.rs`; `docs/src/releasing/v1-limitations.md` (row 36). B — a new read-only command in `crates/fjell-tools`; `crates/formats/fjell-upgrade-format/src/lib.rs` (a read-only source shape, if `decode`'s landing did not already give one); one documentation page.
**Not in this RFC:** the ADR recording that in-image authority to destroy a store is deliberately absent — *written 2026-12-05 as [ADR-0.55-001](../../docs/src/adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md), standalone, as this line said it would be. Its id continues the milestone numbering every RFC uses; the previous scheme stopped at `ADR-v0.7-004` and no ADR had been added since 2026-06-06 (`45f4157`), so the form was a choice and is recorded as one.* Also not here: any authority to format a store (RFC-0.55-001 D8), any change to `release.yml`'s triggers, and any back-fill of a released record.

---

# A. One function decides what an existing Release means

## What is true now

Measured in `crates/fjell-tools/src/release_preflight.rs` at `73e3b1f`, and recorded in **E-152**'s body as a dated event on 2026-12-05.

| Fact | Measured |
|---|---|
| `release_exists` is **tag-scoped** | it is `gh release view <tag> --json tagName` (`:338-343`, the argument list at `:341`). `Exists::Yes` can only mean *a Release for **this** tag exists*, and a tag names one commit |
| **So E-152's own filed remedy asks for a state that cannot arise** | that remedy says *"a Release for this tag at a **different** commit keeps today's refusal"*. There is no other commit for this tag to be at. Deciding *by commit* is machinery for a distinction the fact does not carry |
| The safety is **not** in the exit status | the `--resolve` escape at `:489` returns `ExitCode::SUCCESS` **and** `write_output("ready", "false")`. `Outcome::Refused` writes **the same** `ready=false` and differs only in the exit code. `publish` trusts `ready` |
| The outcome class **already exists** | `Outcome::Deferred` is *nothing refuses, publish nothing now, exit 0* — not ready and not a failure |
| **The defect is one decision in two places** | `judge`'s doc comment reads *"The one place readiness is decided"* (`:156`) and **it is false**: the `--resolve` branch at `:489` returns before `judge` is ever called. That is exactly why the two paths disagree |
| One `Exists` value **must keep** refusing | `Exists::Unknown(e)` → *"6: could not tell whether a Release exists ({e}); refusing rather than risking a duplicate"* (`:129`), and `5: withdrawn` sits two lines above it at `:125`. Not knowing is not the same as knowing it is done |
| There is a precedent for retiring a precondition number | `// 5: withdrawn (see the module comment). The numbers on either side are kept.` Numbers are **retired, not reassigned** — the rule that governs syscall 120 and the retired `0x307`–`0x309` opcodes |

## The decisions

**A-D1 — `judge` gains a fourth outcome and the `--resolve` bypass is deleted. DECIDED BY THE OWNER, 2026-12-05.** Both triggers reach the decision *through `judge`*, which is then the one place readiness is decided for the first time since that comment was written. **Adding a second `if` to the tag path is refused**: it would make the decision three places, and one computation with two callers is E-146's family — the register's longest.

**A-D2 — No commit discriminator.** E-152's filed remedy is **superseded** on the measured ground that `release_exists` is tag-scoped. The entry's body records this as a dated event rather than being rewritten.

**A-D3 — Both triggers stay.** 0.54.0 exercised the tag-push order and 0.53.0 the `workflow_run` order; each covers an order the other does not. Removing one to remove the race would remove a path that works. `release.yml` is untouched.

**A-D4 — `ready` stays the gate, and the exit code never becomes the safety property.** The new outcome writes `ready=false`. If a future change makes a publish depend on an exit status, this erratum's lesson is lost.

**A-D5 — `Exists::Unknown` keeps refusing.** Only `Exists::Yes` moves. A tool that cannot tell whether a Release exists must not report *nothing to do*.

**A-D6 — Precondition 6 is retired, not reassigned**, if it ceases to produce a refusal for `Exists::Yes`. Its number is kept dead beside 5's.

## Requirements

**A-R1.** `judge` returns a distinct outcome for *a Release for this tag already exists*. The pre-`judge` branch at `:489` is **deleted**. Both `--resolve <sha>` and `<tag>` reach it through `judge`.

**A-R2.** That outcome writes `ready=false`, exits `0`, and prints a line that **cannot be read as "published now"** — it says the Release already exists and that this run published nothing.

**A-R3.** The existing precondition-mutation test for `6` (`:607`, `|f| f.release_exists = Exists::Yes`) now expects the new outcome, and a test asserts the **two argument shapes agree**: with `release_exists = Yes`, `--resolve`'s facts and a tag's facts yield the same outcome from `judge`.

**A-R4.** `Exists::Unknown` still yields `Refused` with its present text, and a test pins that the two `Exists` values do **not** share an outcome (A-D5).

**A-R5.** `Outcome::Refused` still exits non-zero. A refusal and a nothing-to-do are distinguishable by exit code in the direction that matters.

**A-R6.** `v1-limitations.md` **row 36** is retired of its claim, with the measured facts above, and **E-152 closes**. The row is not deleted — it records what was true.

## Negative cases — each a named RED

1. **Make the new outcome write `ready=true`** → a named RED. This is the mutation that matters most: `ready` is the whole safety property.
2. **Restore the `--resolve` pre-`judge` branch** → a named RED, proving both paths now come through `judge` rather than appearing to.
3. **Give `Exists::Unknown` the new outcome** → a named RED (A-D5). Not knowing must not read as done.
4. **Make `Outcome::Refused` exit `0`** → a named RED.
5. **Re-add a commit comparison** → no test is owed; there is nothing to compare. If one is written anyway, it is a finding to escalate, not a requirement to meet.

---

# B. A node's image can be read without being touched

## What is true now

| Fact | Measured |
|---|---|
| **The read already exists, inside a test fixture** | `staged_disk::prove` (`crates/fjell-tools/src/staged_disk.rs:143`) opens the image file, calls `recover(&mut img)`, calls `found.report(&mut report)` — **the same report the boot prints, from the same crate** — and prints the verdict plus a SHA-256 per staged sector |
| It is not reachable, and it is not general | `prove` is a private `fn`; it takes a `Case` and compares against that case's declared verdict; and it only ever runs on an image the harness **just wrote itself** |
| The boot's report has one producer | `Recovery::report`, in `fjell_store_format::recovery`. There is no second rendering of a store's state anywhere |
| The boot-control half does not exist yet | `BootControlBlock` has no `decode`; **RFC-0.55-001 stage 1 writes it and stage 5 builds the host-side proof over it.** Before that, a host-side inspector can report on **one** of the two structures the boot reads |

## The decisions

**B-D1 — One command over both on-disk structures, sequenced after RFC-0.55-001 stage 5. DECIDED BY THE OWNER, 2026-12-05.** Not a store tool and a boot-control tool. **The reason is not convenience:** a node that will not boot is explained by *which slot was tried and how many tries remain* at least as often as by the store's verdict, and an instrument that reports half of what the boot reads teaches an operator to draw conclusions from half the evidence. A tool that then grows its second half is how a tool stops having one purpose. **The right time to expose an instrument is when its report is complete.**

**B-D2 — Read-only by construction, not by discipline.** The command is written against the read-only source type the policy already requires (`SectorSource`, which has one method and no write of any kind — RFC-0.54-001 D3), and the boot-control side is given the same shape. **A write is then a compile error rather than a rule in a comment**, which is the form this project already chose for `FormatPermit` and for `ReadOnly`. It shares no code path with `staged_disk`'s writer.

**B-D3 — It prints the boot's own report, from the same crate.** No second rendering. When the boot's text changes the tool's changes with it, because there is one producer. A tool with its own words for the same state is two accounts of one fact, which is how `M6: boot confirmation simulated` was removed at 0.33.

**B-D4 — The name says *read*.** `disk explain` is the architect's proposal. **Refused:** any name containing `fix`, `repair`, `recover`, `check`, `format` or `init`. `recover` is the worst available name, precisely because it is the policy's name and the policy recovers nothing — it reports.

**B-D5 — It makes no judgement the boot does not, and prints no advice.** It reports a verdict, a selection and what it read, and stops. It must not say *this store should be reformatted*: an operator acting on a tool's recommendation to destroy a store is the path RFC-0.55-001 D8 refuses to build, and a tool that recommends it has built the human half of it.

**B-D6 — It confers no authority and is not a documented recovery step**, because the project documents no supported recovery procedure that destroys a store, by D8. It is a forensic instrument: it tells you what is there.

## Requirements

**B-R1.** One command, taking a path to a node image, opening it **read-only**.

**B-R2.** It reports, for the **store**: the recovery verdict and the policy's own report text. For the **boot-control block**: each mirror's decode outcome and the selection — **naming which mirror**, not *a mirror* (RFC-0.55-001 R8's rule, on the host side).

**B-R3.** The rendering is the function the boot uses. A test holds the command's output and the boot's report **equal** for one staged image.

**B-R4.** The command's reachable code has **no writer**: it is parameterised over the read-only source type, so a write does not compile (B-D2). Not a check that greps for one.

**B-R5.** It works on an image **it did not create** — including one with garbage in both structures, and one with a `version` this reader does not implement — and **reports** rather than fails.

**B-R6.** It prints no recommendation and no imperative.

**B-R7.** `xtask-help` lists it, and one documentation page says what it is **and what it is not** — read-only, no authority, not a repair step.

## Negative cases — each a named RED

1. **Both superblock mirrors damaged over a log that holds a record** → reports `Unrecoverable` and exits **0**. *Reporting is not failing*, and a tool that exits non-zero on a damaged disk cannot be used on a damaged disk.
2. **A truncated file, a missing file, a file of the wrong size** → a named refusal, not a panic and not a verdict.
3. **One boot-control mirror damaged** → names the mirror it selected. A line reading only *a mirror was selected* fails B-R2.
4. **Make the command render its own text instead of calling the policy's report** → a named RED (B-R3).
5. **A superblock with this project's magic and a version this reader does not implement** → reported as such, never as blank. RFC-0.54-001 Amendment 2's rule, which the host side inherits rather than re-derives.

---

## Reproduce

```sh
# A: release_exists is tag-scoped
sed -n '337,343p' crates/fjell-tools/src/release_preflight.rs

# A: the bypass that returns before judge, with ready=false and SUCCESS
sed -n '486,494p' crates/fjell-tools/src/release_preflight.rs

# A: the same ready=false on a refusal -- the exit code is the only difference
sed -n '522,529p' crates/fjell-tools/src/release_preflight.rs

# A: judge's claim about itself
sed -n '156,158p' crates/fjell-tools/src/release_preflight.rs

# A: the Exists value that must keep refusing, and the retired number beside it
sed -n '125,131p' crates/fjell-tools/src/release_preflight.rs

# B: the read that already exists, private, and only on images the harness wrote
sed -n '143,152p' crates/fjell-tools/src/staged_disk.rs

# B: the one producer of a store's report
/usr/bin/grep -rn 'fn report' crates/formats/fjell-store-format/src/recovery.rs
```

# C. A second mirror selection becomes unwritable, and the heuristic that guarded the rule is retired

*Added 2026-12-05 at RFC-0.55-001's round-2 review, then **rewritten the same day** after the owner asked
whether it met the project's design bar. It did not. The first version hardened `BCB-CALLSITE-001` from a
WARN into a FAIL with a guard-owned allowlist; what is written below replaces that approach rather than
amending it. The superseded text and why it failed are in the subsection at the end, kept because the
reasoning is the point.*

## What is true now

RFC 023's rule is that `select_bcb_mirror` — conformance-tested, property-tested and Verus-lemma-checked —
is **called** and never re-implemented. The rule has only ever been held by `BCB-CALLSITE-001`, a text
pattern over source, and the evidence on that instrument is now substantial and bad:

* Its scan roots silently skipped three of four directories for an unknown number of releases (**E-159**).
* Its pattern wanted `.valid` where the API is `is_valid()`/`decode`, so it could not have matched a real
  duplicate even in the one root it read (**E-159**).
* `.generation` is one of the most overloaded field names in this tree — capability slots in `fjell-cap`,
  handles in `fjell-trust-provider`, records in `fjell-recovery-format` — so the pattern avoids a flood of
  false positives only because its roots are narrow.
* It now WARNs on `fjell-bootctl/src/lib.rs`, whose only `.generation` is inside the `writeln!` reporting
  what `bootctl` decided with, and which contains **no generation comparison at all** — a true positive for
  the pattern and a false positive for the rule.
* A **faithful** duplicate leaves every host test green and raises only that WARN (RFC-0.55-001 mutation
  2b), and a duplicate spelled without the literal `.generation` would not match at all.

**And the measured fact that changes the answer.** Across the whole tree there is exactly **one** ordering
comparison of a boot-control generation: `a.generation.cmp(&b.generation)` in `select_bcb_mirror`
(`fjell-upgrade-format/src/lib.rs:472`). Outside that crate the field is read in exactly two production
places, `fjell-bootctl/src/lib.rs:190` and `fjell-init/src/boot_control.rs:134`, and **both only print it**.
The remaining uses are tests asserting equality against a literal.

## The decisions

**C-D1. The rule is enforced by construction, not by detection.** `BootControlBlock::generation` becomes a
newtype whose inner value is private and which exposes **no public ordering**. `select_bcb_mirror`, inside
the crate, keeps the one comparison. Outside the crate a generation can be displayed and compared for
equality and **cannot be ordered**, so a second generation-based selection is not a thing a reviewer must
notice — it is a thing that does not compile.

**C-D2. The wire format does not move, and the layout does not move.** `generation` is written
`c.u64("generation", …)` and read `r.u64()`, both inside the crate; a `#[repr(transparent)]` newtype over
`u64` keeps every serialised byte and the `#[repr(C)]` layout identical. This is a Rust-surface change
only. It is to be **shown, not asserted** — the frozen schema untouched and `BCB_BYTES` unchanged.

**C-D3. `BCB-CALLSITE-001` is retired, not hardened.** Once the property holds by construction the
heuristic has no residual value: it cannot see a byte-level hand-rolled comparison (it never could), and
in-crate code is the rule's authoritative home. Retiring it removes the standing WARN at its root, removes
a hand-maintained list before it exists, and removes an instrument whose population and pattern have each
already been wrong once.

**C-D4. The retirement is recorded, with its reason, where a later reader will meet it.** A deleted check
read as lost assurance is its own defect. `cmd_callsite_audit`'s doc comment, the gate's own description in
`release-rehearsal`, and the register all say the rule moved from a heuristic to the type system and name
the function that now holds it.

**C-D5. No allowlist is introduced.** This is the decision the first version got wrong and it is recorded
so it is not re-proposed. `SYSCALL-CALLSITE-001`'s allowlist enumerates **deliberate exceptions to a
prohibition** — the list is the policy. `bootctl` printing a generation is not an exception to RFC 023's
rule; it is a false positive. A list of *this is not actually a violation* entries teaches a reader to add
entries instead of thinking, and it drifts, which is why the first version needed a second rule to detect
its own list going stale. A workaround that needs a workaround is the shape this project's design bar
refuses.

**C-D6. `SlotInfo.image_generation` is out of scope.** It is a different field with different readers and
no part of mirror selection. Naming it here would be specifying against a mechanism nobody has read, which
is **E-158**'s cause.

## Requirements

**C-R1.** `BootControlBlock::generation` is a newtype with a private inner value, `#[repr(transparent)]`
over `u64`, deriving no `PartialOrd` or `Ord` and exposing none publicly. `Display` is implemented, since
the two production readers print it.

**C-R2.** `select_bcb_mirror` is the only site in the workspace that orders two generations, and that is
true **by compilation** rather than by a scan: the ordering capability is crate-private.

**C-R3.** The serialised block is byte-identical and `BCB_BYTES` is unchanged, shown by the round-trip and
conformance tests passing untouched and by the frozen schema being unmodified.

**C-R4.** `BCB-CALLSITE-001` is removed from `callsite_audit`, with its scan roots, pattern, tests and
Gate 11 description. `callsite-audit` prints **no WARN in a passing run** — the condition that prompted
this item.

**C-R5.** The retirement is recorded per C-D4. In the register this is a **dated event appended to E-159's
body**, not a new entry — retiring a check is not a defect, and E-159 is already the entry that describes
this check. **That amendment is the architect's**, as every register edit is; the implementer's half of
C-R5 is the doc comment, the Gate 11 description, and re-measuring any prose that states how many callsite
checks there are.

**C-R6.** Prebuilt digests are re-measured. A `#[repr(transparent)]` newtype should produce identical
codegen; **should is not measured**, so `repro-check` decides, and any changed prebuilt is re-recorded in
the same commit as the change that moved it.

## Negative cases — each a named RED

1. A second generation-based selection written in a service, faithful or not: **does not compile.** This is
   mutation 2b, which was green on host before, and the result is now a compile error rather than a WARN —
   so the mutation harness must record it as such and not as a RED test.
2. A public `PartialOrd`, `Ord` or inner-value accessor added to the newtype: **RED** by a test over the
   type's public surface, since that single addition restores the whole hazard.
3. The serialised bytes changed: **RED** by the round-trip and conformance tests, and visible as a changed
   frozen schema.
4. `callsite-audit` emitting any WARN in a passing run: **RED** by C-R4's own check.

## What the first version of this item said, and why it was wrong

It proposed making a `BCB-CALLSITE-001` match a `[FAIL]` with a guard-owned allowlist of
`(file, function)` pairs, plus a rule that an allowlist entry naming a site that no longer matches is
itself a failure. Two things were wrong with it.

**It kept a workaround in the architecture.** The allowlist existed because the pattern cannot express the
rule — it cannot tell *reads the generation to report it* from *reads it to decide* — so the list was a
crutch for a weak detector rather than a statement of policy, and the staleness rule was a workaround for
the workaround.

**It contradicted a ruling made one document earlier.** RFC-0.55-001 A2-4 holds that a text match over
source is a tripwire and not a proof, and names the QEMU tier as the instrument of record for a
closely related property. Promoting the same kind of text match into a build-blocking gate would have given
it an authority that ruling denies it. **A FAIL that can be spelled around is worse than a WARN that can,
because it looks like a guarantee** — which fails the bar about output a reader cannot misread, on the
project's own maintainers.

Both faults have one cause, and it is the cause **E-158** records: a shape was copied from
`SYSCALL-CALLSITE-001` without checking whether the thing being listed was the same kind of thing.

## Order

**A may land at any time** — it is host-only, touches no prebuilt and no boot, and depends on nothing in RFC-0.55-001.

**C is recommended to the owner as required before the 0.55 cut** (RFC-0.55-001 A2-5), a change from *any time* when this item was added, and the recommendation survives the item's rewrite because the reason for it was never the remedy. `BCB-CALLSITE-001` WARNs on `fjell-bootctl/src/lib.rs` on every run, correctly by its pattern and wrongly by its rule, while `callsite-audit` exits PASS and Gate 11 reports green: **a gate that prints an expected warning teaches a reader to ignore the real one**, and that is worse than no check. C is no longer the smallest of the three — it changes a type in a format crate, touches two services and their tests, retires a gate, and may move prebuilt digests (C-R6). It is still host-only in the sense that no boot behaviour changes, and it depends on nothing but `ec90341`. **Both calls were the owner's and both are DECIDED, 2026-12-05: authorized.** C gates the 0.55 cut at this larger size, and retiring `BCB-CALLSITE-001` is accepted where the property it guarded moves into the type system (C-D3, C-D4). The weaker fallback — leaving the check in place and making its output say plainly that it is a heuristic — is **not** taken and is recorded here only so that nobody revives it as a shortcut when C turns out to be larger than it looks.

**B lands after RFC-0.55-001 stage 5**, which is what makes its report complete (B-D1). Attempting it earlier yields a store-only instrument, which is the thing B-D1 refuses.

**This RFC discharges RFC-0.55-001's R13.** That requirement said E-152's row is settled *with whichever disposition the owner rules*; the ruling is A-D1 and A-D2, and the work is item A here. **0.55-001's implementer no longer holds R13** and is not choosing anything.

# Amendment 1 — 2026-12-05, at the round-1 review: C's five edits authorized, C-R2 narrowed, A's two contradictions settled

*Appended and dated. The owner's rulings of 2026-12-05 stand unchanged. Four of this RFC's requirements
were again written against mechanisms their author had not read; that is filed as **E-162**, a recurrence
of **E-158**'s cause after E-158 closed.*

## C

**C-1. C-R1 and C-R3 could not both hold, and C-R3 was the wrong one.** C-R3 asked for the conformance and
round-trip tests to pass **untouched**, and the handoff's §0.1(4) called an edit to a conformance test *the
signal that the format moved*. Rust converts nothing on assignment, so changing a field's **type**
necessarily touches every site that assigns or constructs it. The requirement was unsatisfiable and the
signal was a **false** signal that would have stopped the implementer from doing the correct thing.

**C-2. The five edits are authorized**, each on its own ground, not as a blanket exemption:

| Site | Authorized because |
|---|---|
| `mirror_conformance.rs:13`, `verus_lemma_properties.rs:122` — `b.generation = generation;` deleted | the line above is `BootControlBlock::new(generation)`, which already sets it. **Dead code removed, not an accommodation** — verified at both files |
| `tests_decode.rs:10` — struct literal takes `BcbGeneration(generation)` | in-crate, where the constructor is reachable; a literal must name the field's type |
| `lib.rs` — `b.generation.0 ^= 0xFF` | in-crate mutation of the inner value, which is what *in-crate* is for |
| `fjell-bootctl/src/tests.rs:148` — the comparison moved inside `map` | out-of-crate, and it uses `PartialEq<u64>` rather than widening the type. The better of the two available fixes |

**What C-R3 now requires**, replacing *untouched*: the **encoded bytes** are identical before and after over
a set of blocks that includes a fresh one, a sealed one at a high generation and a corrupt one;
`BCB_BYTES`, `size_of` and alignment unchanged; the frozen schema unmodified; and **no edit to a
conformance assertion** — editing a *construction* site is expected, editing an *expected value* is the
signal the format moved. That is the distinction §0.1(4) should have drawn.

**C-3. C-R2's "by compilation" was false, and is narrowed.** Two paths order two generations without the
newtype's help, and the implementer found both:

* **`encode()[10..18]`.** Public, and the offset is stable. C-D3 already accepted byte-level readers.
* **`write_canonical(&mut dyn Canon)`.** `Canon` is a public trait in `fjell-canon` with
  `fn u64(&mut self, name, v: u64)`, and `BootControlBlock::write_canonical` is `pub`, so any implementor
  receives `("generation", <the raw u64>)`. **This cannot be sealed**: `fjell-schema/src/registry.rs:177`
  calls it to record the frozen schema. **The mechanism that proves the format frozen is the mechanism that
  hands out the field's value, and the project cannot have one without the other.** Reported from the
  source and not tried; the architect confirmed it at both files.

So **C-R2 now reads:** `select_bcb_mirror` is the only site that orders two generations **through the
type**, and that much is true by compilation — a service cannot construct a `BcbGeneration` at all, since
the inner field is private, and cannot order two it is given. The byte path and the `Canon` path are **open,
named, and not claimed closed**; no instrument ever covered either. A requirement that said *by
compilation* while a bypass compiled would be the same false guarantee this item was rewritten to avoid.

**C-4. Negative case 2 is split, because half of it is not compile-testable.** Absence of `PartialOrd` and
`Ord` is checkable mechanically and must be. An **inherent** accessor — a `get()`, an `as_u64()`, a `pub`
on the inner field — is reachable only by reading the source, so that half is a **source tripwire,
declared as one** (RFC-0.55-001 A2-4's standard: a check that names what it does not cover is bounded; one
that does not is misleading). Both go in the commit that adds the type, not after it.

**C-5. C-D2's expectation of identical codegen was wrong, and C-R6 already governed it.** The format and
the layout did not move — encodings byte-identical, size 88, alignment 8 — which is what C-D2's claim was
about. Two prebuilts did move, `fjell-init` by 24 bytes and `fjell-bootctl` at the same size, and C-R6 says
`repro-check` decides and a moved prebuilt is re-recorded in the same commit. **Nothing is owed here except
the re-record**; the measurement replaces the expectation, and C-D2's *"a Rust-surface change only"* is
corrected to *the serialised format and the layout are unchanged; a compiler free to inline differently may
still move a binary*.

**C-6. C still gates the cut.** None of the above touches the reason: `callsite-audit` prints a WARN on
every run that nobody is meant to act on, inside a green Gate 11. The accidental duplicate — the realistic
failure, and the one mutation 2b was written as — does not compile. The two remaining paths require
deliberate effort and were never covered by anything.

## A

**A-7. A refusal wins over *already published*, and *already published* wins over a pending CI.**
Accepted, and the RFC should have ordered them. The ground is E-152's own lesson: the deleted bypass
reported SUCCESS while refusing, and a precedence that let *already published* mask a failed precondition
would rebuild that bypass with extra steps. In the other direction, refusing a completed release because
CI is still pending is E-152's defect exactly.

**A-8. A-D6 and A-R4 contradicted each other, and A-D6 was wrong. Precondition 6 is retained with a
narrowed meaning, not retired.** A-D6 said its number is *kept dead beside 5's* **if** it ceases to refuse
for `Exists::Yes`; A-R4 said `Exists::Unknown` keeps its present text, which begins `6:`. The error is in
A-D6's premise: ceasing to refuse for one `Exists` value is not ceasing to exist. **Precondition 6 still
fires, for `Exists::Unknown`**, so marking it dead would make the module table false. The implementer kept
the text and made row 6 read *whether a Release exists can be told* — **right, and for the better reason**:
the number is live. The invariant A-D6 was protecting is untouched — nothing is renumbered, and no number
is reused — and that invariant, not deadness, is what `release_preflight.rs:125` records.

**A-9. A-D3's *`release.yml` is untouched* means its triggers and its concurrency group, not its
comments.** The comment at `.github/workflows/release.yml:47` now describes behaviour this item changed:
after A, *nothing to do* reaches both triggers through `judge` and precondition 6 no longer handles the
already-made case. **The implementer's proposed replacement is authorized** — *"(nothing to do, on either
trigger)"* — and leaving a false comment in the release workflow is precisely what misleads the next
operator reading a red run. A-D3 is clarified rather than overridden.

**A-10. A-R6 is the architect's and is done in this round's commit**, not the implementer's: `v1-limitations.md`
row 36 retired of its claim, **E-152 closed**, and row 32's citation of E-152 checked at the same time.

## B

**B-11. The new report producer, the per-mirror lines and the two slot lines are accepted.** Putting
`BcbDiskSelection::report` in `fjell-upgrade-format` is better than B-R3 asked for: the boot and the host
tool read one producer in the crate that owns the format, so divergence is not a thing to police. The two
slot lines exceed B-R2 and serve B-D1's stated reason — which slot, how many tries — so they stay.

**B-12. B-D1's reason being half met is correctly reported and is A1-2's consequence, not a shortfall of
item B.** Nothing writes a try back, so a node booted many times shows the counts of one booted once. The
page says so, which is the right place. **Third time write-back's absence has bounded something in this
milestone** — after A2-3's ordering limit and ADR-0.55-001's prerequisite 2 — and that accumulation is the
argument for scheduling it, recorded here rather than argued again each time.

**B-13. The oddly-reading line is a real defect and is owed work on B.** *"this boot can recover nothing,
formatting is permitted"*, printed by a host tool against an image file, asserts something about a boot
that is not happening. **Reword the one producer to be subject-neutral** so it is true for both readers —
`fjell-store-format/src/recovery.rs:537` — rather than adding a caption at the tool, which would make the
command a second voice and defeat the test that proves it adds no line. Priced before requiring it: the
sentence is in **no** `expected-markers.txt`, so no QEMU tier asserts it; the cost is the host tests that
pin it and a prebuilt re-record in the same commit. It predates item B, which only exposed it.

**B-14. Refusing a block device is accepted as a deliberate v1.0 refusal, and must say so.** For a
read-only instrument under ADR-0.55-001 it is the conservative default, and *"wrong size"* being undefined
was this RFC's gap, not the implementer's. The 99328-byte floor is 194 sectors through the log's first
sector and is correct. **Record the refusal and its reason** on the operations page, so a later reader does
not read it as an oversight and widen it casually.

# Amendment 2 — 2026-12-05, at the round-2 review: items A, B and C are all built

*Appended and dated. Numbering continues Amendment 1's single run, which ended at B-14. **No erratum is
filed by this round** — the only defect found was in a mutation harness and the implementer found and fixed
it themselves. **E-159 gains the dated amendment C-D4 and C-R5 asked for**, and it is the architect's.*

**C-15. Item C is accepted, verified at the tree.** `BcbGeneration(u64)` has a private inner value,
`#[repr(transparent)]`, derives exactly `Clone, Copy, Debug, PartialEq, Eq`, and carries **no inherent
`impl` block at all** — so outside the crate a generation can be displayed and compared to a literal, and
cannot be ordered, converted or **constructed**. That last is stronger than C-R1 asked for and the type's
doc comment says so. `BCB-CALLSITE-001`, its roots, its pattern and its tests are gone; Gate 11's
description names the retirement and points at the file; and `callsite-audit` prints four `[PASS]` lines
and **no warning**, which is the condition this item existed to remove.

**C-16. Mutation C11 — the byte path GREEN — is the correct result, and reporting it was the right call.**
A service that orders two generations out of `encode()`'s bytes compiles and passes everything, and now
meets no check at all. **That is not a regression**: the retired check's pattern needed `.generation` and
could not have seen it either, which C-D3 said before the work started. It is recorded in E-159 rather than
left in a review request, and in `BcbGeneration`'s own doc comment, which is where a reader will be.

**The way that GREEN was obtained is the reason to trust it, and deserves naming.** The first attempt at
the bypass was caught — but by `the_service_constructs_no_block_of_its_own`, and only because the
mutation's own text contained `BootControlBlock {`. **That is a text match on the probe, not on the thing
probed**, and a less careful implementer would have filed a RED and concluded the bypass was covered. It
was redone with a type alias. This is the self-supplying-evidence family, found inside a mutation harness
rather than in the code under test.

**C-17. The compile-checked half must say what its failure looks like, and now does.** The ambiguity trick
surfaces as `E0283: type annotations needed`, which says nothing about ordering. A developer who adds
`#[derive(PartialOrd)]` would meet an inference error in a test file and could reasonably "fix" it by
annotating a type — removing the property without ever seeing what it was. **A build failure whose message
points at the wrong problem is one a reader will fix wrongly**, so the macro now carries a note saying the
failure is the assertion firing, that the `assert_not!` line names the bound, and that the fix is to remove
the impl and never to annotate. The technique is accepted; the message was the defect.

**C-18. The control's placement outside the test suite is forced, and correct.** `assert_not!(u64:
PartialOrd)` **cannot** be a passing test — it fails the build by design, which is the whole point — so the
proof that silence is informative can only live in the mutation record. The implementer's reason, *"a test
that supplies its own evidence proves nothing"*, is this project's own rule applied without being told.

**C-19. Checks 4 and 5 keeping their numbers is right, and the reasoning transferred correctly.** A
retired check's number is kept dead rather than reused, exactly as a withdrawn precondition's is
(`release_preflight.rs:125`, and Amendment 1's A-8 for precondition 6). The doc says so at the site.

**C-20. Removing the stale count rather than updating it is the better fix.** The module doc said *three*
and had been wrong since checks 4 and 5 were added; it now states no count and `callsite-audit` reports its
own. A derived figure that nothing re-measures is E-136's family, and deleting it removes the whole class.

**B-21. B-13 is accepted.** *"no store can be recovered from what was read, formatting is permitted"* is
true read from the boot and from a host tool, it is in the one producer, and the wording stayed clear of
the three phrases the existing test pins. Updating ADR-0007's description of the line while leaving the
`CHANGELOG` and `releases/0.54.0.md` quoting the old words is the cut-time/line-time rule applied
correctly: a released record is not edited to match a later tree.

**B-22. The sentence the implementer was unsure of stays, and the boundary it sits on is worth stating
once.** Telling a reader to copy a node's disk to a file is **instructions for using this instrument**,
which the page must give, because the command refuses a block device (B-14) and without that sentence the
refusal is a dead end. B-D6 forbids something else: **advice about what to do about the node's problem.**
The test is whether the sentence would still be needed if the node were healthy — this one would. *"Then
format and restore"* would not be, and is still refused.

**B-23. A block device being refused is accepted and its reason is recorded**, which is all B-14 asked.
The 99328-byte floor is 194 sectors, through the log's first sector, and is right.

**24. `docs/src/assurance/instrument-audit.md`'s *18/18* row: not *left alone*, extended.** The
implementer was right that it is a dated record — `closed-erratum-prose`'s own
`EXCLUDED_DOC_DIRS = ["history", "audit", "assurance"]` classifies that folder as *dated records of what
was true then*, so the figure is not to be restated. But the row's established convention when this gate's
composition changes is a **dated citation extension**, which it already carries once for the two
`SYSCALL-CALLSITE` checks 0.28 added. It now carries a second, naming the retirement and E-159, and saying
the demonstration is not re-run for a check that no longer exists. Done by the architect in this round's
commit.

**25. Items A, B and C are all built; RFC-0.55-002 is complete.** It stays `Accepted` in `accepted/` until
0.55 ships, which is what that folder is for. Nothing on this line is owed to the implementer.
