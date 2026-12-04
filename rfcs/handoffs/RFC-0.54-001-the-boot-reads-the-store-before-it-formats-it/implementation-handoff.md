# Developer Handoff — RFC-0.54-001

**Governing RFC:** [RFC-0.54-001](../../accepted/RFC-0.54-001-the-boot-reads-the-store-before-it-formats-it.md)
**Milestone:** 0.54
**Status:** inherited from the governing RFC (Accepted, 2026-12-03)
**Audience:** implementation model

This handoff directs execution. It does not redefine the RFC. If you find a
design conflict, **stop and escalate** — do not resolve it in code.

---

## 0. What makes this line different from the last two milestones

0.52 and 0.53 were largely instrument work. **This one changes a boot path the system depends on**, and it ends in a test tier that has **never been able to fail**. Two consequences for how you work:

* **The parts have one correct order and it is not negotiable** (§1). Landing the boot change first produces a node that correctly refuses to boot from a smoke test's leftovers. That is not a bug you would be introducing — it is **E-150**, already filed, and the order is what avoids it.
* **Four of the five parts touch a prebuilt.** Every stage tip needs a rebuild **and** a repro-baseline re-record **in the same commit**. A version bump counts. If `test-all` is green while `repro-check --skip-build` is red, the baseline was not re-recorded.

## 0.1 The three things most likely to go wrong

1. **Reaching for a write method on `SectorSource`** when formatting needs one. Forbidden by **D3**. 0.53's whole achievement is that *"never destroy what you cannot parse"* is **unexpressible** in that type, not merely forbidden by a comment. If formatting needs a writer, it is a **separate object the verdict gates**.
2. **Assuming a profile can be handed a damaged disk.** It cannot. `qemu_run.rs:691–694` **deletes the image and recreates it zero-filled on every run**, so the only state a boot can find from outside is zeros — where `may_format()` is legitimately true. This is why **D7** is two boots, and why a single-boot scenario is not sufficient evidence (§3).
3. **Re-deriving "is this blank" at the call site** because it is two lines and right there. **D2** forbids it. One decision, two computations is how the register's longest family began (**E-146**).

## 0.2 Design decisions settled — do not re-open

| | Settled | By |
|---|---|---|
| `Unrecoverable` ⇒ **refuse and report, never format** | **the owner's ruling, 2026-12-03** | D1 |
| `may_format()` is the only authority | architect | D2 |
| `SectorSource` stays read-only | architect | D3 |
| A **fifth** marker, `NEG:STORE:UNRECOVERABLE_REFUSED:PASS` | architect | D4 |
| No opcode constant of `storaged`'s own | architect | D5 |
| The ramp write goes; its marker moves to a real write | architect | D6 |
| Two boots, **no** `seed_disk` profile field | architect | D7 |

**D1 is the owner's, not the architect's.** It was reserved for them, asked, and answered. The operational cost — a node with an unreadable store does not come up by itself — is **accepted and named in the RFC**. Do not soften it with a "recover anyway" path, a retry that formats on the second attempt, or a flag.

## 1. Order

Five stages. **Each must show its own evidence before the next starts** — not because the tree would break, but because a mutation campaign over a half-landed line cannot tell you which half it proved.

| Stage | What lands | Why it is here | Prebuilt? |
|---|---|---|---|
| **1** | **D6** — ramp write deleted; `M6: block write ok` moved to after the superblock-A write | Must precede stage 3, or E-150 becomes a real unbootable node | **yes** — `init` |
| **2** | **D5** — `storaged`'s thirteen local opcodes deleted, `use fjell_service_api::storaged`; `READ_CHUNK`/`READ_DATA` returns the sector's bytes | Stage 3 needs a read that delivers bytes; a `SectorSource` over a reply that returns nothing cannot be written honestly | **yes** — `storaged` |
| **3** | **D1–D3** — `SectorSource` over stage 2; policy called on both mirrors and the log; format only on `may_format()`; **both** mirrors written | The milestone | **yes** — `init` |
| **4** | **D4** — marker text per verdict, plus the fifth marker | Needs stage 3's verdict to exist to name | **yes** — `init` |
| **5** | **D7** — `store` becomes a two-boot profile; `release_gated = true`; `not_gated_reason` removed | Needs stages 3 and 4 to have something to assert | no (TOML + scenario) |

**Stage 2 before stage 3 is a correctness ordering, not a tidiness one.** Today `READ_COMMIT` replies `READ_OK` having copied the sector into *storaged's own* buffer. A `SectorSource` built on that reply would return a buffer of zeros and the recovery policy would read a blank store — **a read path that lies, feeding a policy that trusts it.**

## 2. Per-requirement notes

* **R1 — read before write.** The `SectorSource` implementation is **host-testable against a fake storaged**; do that before any boot. The verdict→action mapping is a pure function and should be one.
* **R2 — `may_format()` only.** The call site asks; it does not decide.
* **R3 — the refusal's observable order: report, *then* halt.** This one has a trap. The runner records the wrapper's exit code but **judges it only under `expect_shutdown`** (`qemu_run.rs:934–951`), which the `store` profile does not use — so `timeout`'s **124 is normal** and the markers alone decide. The consequence: **a refusing node and a hung node are indistinguishable by exit status.** The marker printed *before* the halt is the only evidence the refusal was deliberate. Print it, flush it, then stop.
* **R4 — both mirrors.** The shape you need is already in the same function: the boot-control block writes `LBA_BOOT_CTL_A_START` **and** `_B_START` about eight lines below the store block. The store block's second write currently targets **A again**, which is why mirror B has never existed.
* **R5 — one outcome, one text.** No marker string may be satisfiable by two different outcomes. A boot that formatted must not be able to satisfy an assertion that it recovered; that property is what makes stage 5 able to fail.
* **R6 — no local opcodes.** Delete all thirteen (`fjell-storaged/src/main.rs:82–94`). The shared module `fjell-service-api::storaged` already defines them, `init` already consumes it as `storaged_proto`, and `fjell-storaged`'s `Cargo.toml` **already depends on it** — there is no cycle and nothing to design. The values agree today, which is luck, not a mechanism.
* **R7 — the moved marker.** `M6: block write ok` must still appear, emitted by a real write. Do not delete it silently: it is the operator's only positive confirmation that the block path works, and no profile asserts it, so nothing would have told you.
* **R8 — the tier.** Two boots over one disk file (created once, before QEMU, so it survives a guest reset within the run). `tests/qemu/profiles/reboot-again.toml` is the working precedent for `expect_boots` / `boot_banner` / `per_boot_markers`. **Do not rename the four existing markers** — E-148 corrected their surrounding prose one cut ago; add the fifth.
* **R9 — `abi-snapshot` must not move.** It is the control for "no ABI item changed". If it moves, stop and escalate.

## 3. Required demonstrations

Five mutations, each a **named RED**. A compile error is an **INVALID** result, not a red one — if a mutation does not build, change the mutation, not the standard. A **GREEN** row is information and must be reported, not hidden.

| # | Mutation | Must go RED naming |
|---|---|---|
| 1 | Make formatting proceed on an unreadable store (break `may_format()`'s gate) | a host test, **and** the `store` tier losing `UNRECOVERABLE_REFUSED` |
| 2 | Break the mirror-B write | a host test; `BAD_SUPERBLOCK_MIRROR_REJECTED` cannot pass on a single-mirror store |
| 3 | Break stage 2's decode | a host test proving the bytes that cross the boundary are the bytes read |
| 4 | Re-introduce a duplicated opcode constant in `storaged` | a named check, so D5 cannot quietly regrow |
| 5 | Remove boot 1's damage staging | `expect_boots` **and** the recovery markers, together |

**Mutation 5 is also the line's control, and it is the one I will look for first.** With nothing staged, boot 2 finds zeros, formats legitimately, and **must not be able to satisfy any recovery marker**. If the tier still passes with the staging removed, the tier is asserting something a blank boot emits — row 17's defect wearing this milestone's name, and the exact failure this line exists to remove.

## 4. Prohibited shortcuts

* A **write method** on `SectorSource` — D3.
* A **`seed_disk`** profile field, or any other new harness mechanism for staging disk state — D7.
* A **reserved scratch LBA** to keep the block-path proof alive — D6.
* A **second copy** of the storaged opcodes, anywhere, in any direction — D5.
* A blankness test **at the call site** — D2.
* **Renaming** the four existing `NEG:STORE:*` markers.
* Making the tier pass by asserting only markers a blank boot already emits.
* Touching **E-152** in this line. It is a release-tool item with its own small-item scope and shares nothing with this work but the milestone number.
* Rewriting `M6:` markers in historical evidence logs under `tests/qemu/artifacts/`. **Those are records.**

## 5. Required evidence

The review request must carry, as output rather than assertion:

1. **Host tests** — the count before and after, and the new tests named.
2. **The mutation table** — all five rows, each with the test name that failed and the message it printed. GREEN rows included and explained.
3. **The `store` tier's run** — the artefact directory under `tests/qemu/artifacts/`, with `boots.txt` showing the observed boot count, and the five markers.
4. **`repro-check --skip-build`** at each prebuilt stage tip, with the **baseline re-recorded in the same commit** as the rebuild.
5. **`consistency-check`** — 36 subchecks, and `abi-snapshot` unmoved.
6. **Machine cost** — which profiles ran and how often. `run-cost-policy.md` applies: **rule 5, one profile per boot mutation, never the suite**; rule 3, no QEMU for host-only changes; rule 7's cheap-first chain before any boot. One full suite at the line's tip, not at each stage.

## 6. Review request

When the line is complete, hand the architect **one path**: the review request document, with everything above linked from inside it. Not a list of files.

If any stage cannot meet its evidence, say so in the review request with the output that shows it. **A stage honestly reported as incomplete is worth more than five stages asserted as done** — and on this line, an unproven boot path is the one thing the milestone cannot ship.

---

# Round 2 — added 2026-12-03 by the architect, after reviewing stages 1–4

**Read [Amendment 1](../../accepted/RFC-0.54-001-the-boot-reads-the-store-before-it-formats-it.md#amendment-1--the-tiers-disk-is-staged-by-the-runner-and-the-permission-to-format-is-narrowed) in the RFC first.** It holds the decisions; this section holds the work. Where they differ, the RFC wins.

## R2.0 What was reviewed, and what stands

**Stages 1–4 are accepted as implemented.** Verified independently at `db01856`, by running the instruments rather than reading the report: host lib **1257** in 64 targets and bins **1972** (your figures exactly, and the 13 `store_boot::tests` plus `a_refused_store_is_a_fail_not_a_hang` all present in the run log); `consistency-check` **36 subchecks PASS**; `abi-snapshot` **635 items, 0 moved** (R9); `cargo fmt --all --check` clean; `repro-check --skip-build` PASS, 33 identical; every stage that rebuilt a prebuilt re-recorded its baseline in the same commit. The five commits are **not pushed**, and I have not pushed them.

Four things in this work are better than what I asked for, and they should not be undone while you change the code around them:

* The far end of `store_boot`'s tests is **`storaged`'s own `Session`**, not a fake of it.
* `storaged_declares_no_protocol_opcode_of_its_own` catches a duplicate **by value as well as by name**, carries two controls, and excludes its own test module from the text it scans.
* `a_refused_store_is_a_fail_not_a_hang` ties the classifier's literal to `init`'s source across crates. That is the E-105 shape closed before it opened.
* `each_disk_state_says_its_own_outcome_and_only_the_markers_it_earned` asserts the **exact** marker set of eight disk states, so it is a negative test in both directions.

**You were right to stop at R8 and right not to choose who stages.** Both are in Amendment 1 as decisions; neither was yours to make.

## R2.1 The escalation, answered

R8 was unsatisfiable. **D7 is overturned: the runner stages the disk, before QEMU starts** (D9). Profiles stay single-boot. Nothing in the guest gains authority to damage a store — which is the whole reason the field is now preferred to the two-boot shape, and the answer to the question you left open.

Your recommendation (three two-boot profiles) was the right shape with the wrong stager, and your own `boot_disk.py` / `damage.py` were already the right one. **Your profile names are kept:** `store`, `store-tail`, `store-refused`.

## R2.2 The order for this round

| # | What | Requirements | Prebuilt |
|---|---|---|---|
| 6 | The permission: *nothing here to keep* — read the log's first sector when no mirror is valid; rename the verdict and the formatted text so both are true of every state they cover; the report says which of the two states it found | R10, R11, R12, E-153 | `fjell-init.bin` (policy is a host crate, but the boot's text changes) |
| 7 | The halt cannot spin | R16 | `fjell-init.bin` |
| 8 | The runner stages the disk, and proves it did | R13, R14 | none — host tool only |
| 9 | Three gated profiles, five markers | R15 | none |
| 10 | Documents catch up: the threat model's own wording of what the permission now requires; the `Degraded`-is-never-repaired disclosure; ADR-0007/0009 where D6's "only positive confirmation" is read | R11's sweep | none |

Stage 6 before 8: a profile whose expected verdict comes from the old rule would have to be written twice.

## R2.3 Traps in this round

1. **The verdict rename is a sweep, not an edit.** `NEVER-FORMATTED` is in prose, in comments, in `v1-limitations.md`, in your own evidence summaries, and in the threat model. Historical serial logs under `tests/qemu/artifacts/` are **records: do not rewrite them.** Everything else that *asserts* the old word must change. This project has already shipped a retraction that missed its fifth instance.
2. **`may_format()` must not grow a second reader.** The condition is one expression in `recovery`. If the boot ends up asking "is the log head blank?" anywhere, D2 is broken and E-146's family has a new member.
3. **The staged image must not be built by the thing it tests.** R14 exists so a staging bug fails *before* QEMU with a name. Write the sectors, read them back through `recovery`, compare the verdict to the one the profile's case declares, and record both the sector digests and the verdict in the artefact directory. If the pre-check and the boot can only ever agree, you have built a mirror, not a test — the thing that must still be able to disagree is the **boot**, which is why mutation 1 is now owed at the tier.
4. **One QEMU command line, unchanged.** Staging writes to the image file; it adds no QEMU argument. The committed `qemu-command.txt` of every existing profile must stay byte-identical, and the new profiles' must contain nothing new but their own names.
5. **A refusing profile never prints `M6: persistent store and upgrade foundation ready`** and never produces a `TEST:M7:*` line. It will run to its timeout and the wrapper will exit 124. That is normal for a profile without `expect_shutdown` — do not add one, and do not treat 124 as the failure.

## R2.4 Mutations owed this round

Host rows, each a named RED with its message, as last round:

1. `may_format()` accepts a zero-mirror disk whose log head is **not** zero → the test that measures E-153's own case goes red.
2. `may_format()` refuses the **interrupted first format** (mirror A rejected, B blank, log head zero) → red. This is the half of D10 that *permits* rather than refuses, and it needs its own test or D10 is only half built.
3. A read failure treated as a blank sector → red. Unreadable is not zero, and that must not be reachable by one changed condition.
4. The report's two no-valid-mirror texts collapsed into one → red (R12).
5. The staging step removed from the runner → **all three profiles lose their markers together** (the replacement for case 4).
6. `may_format()`'s gate broken at the call → **a gated profile loses `UNRECOVERABLE_REFUSED`** (case 1, now owed at the tier and not only on the host). Run the one profile, not the suite — `run-cost-policy.md` rule 5.
7. The halt's error arm made to retry → red, or state plainly that it cannot be reached from a host test and show instead that the code has no retry.

A compile error is **INVALID**, not RED. A GREEN row is information: report it.

## R2.5 Also fixed in passing, please

* **`storaged_declares_no_protocol_opcode_of_its_own` scans two hard-coded files**, `main.rs` and `lib.rs`, in a crate that has three (`mod rt;`). An opcode declared in `rt.rs`, or in a module added later, passes. Enumerate the crate's own sources instead, with a control on the count found. An explicit list that drifts from the tree is E-025's and E-125's family, and this one is one file short already.

## R2.6 What I have already done, so you do not

* **E-153** is filed (OPEN, tracked to this RFC), with your `zero-mirrors` boot as its measurement.
* `v1-limitations.md` rows **34** and **35** now say what landed at 0.54 and what remains; row 34's headline claim is corrected to what 0.53 actually built.
* `rfcs/README.md`'s 0.54 narrative and Accepted row, and the landing page's open-errata count (**8 accepted, 1 open** — `landing-page` checks this figure against the register).
* `consistency-check` **36 subchecks PASS** and `doc-links` **974 links** after all of it.

**ERRATA, the CHANGELOG and the RFC's status at the cut remain mine.** E-149, E-150 and E-153 close when R10–R16 are met, not before.

## R2.7 The review request for this round

Same rule: **one path**, everything linked from inside it. Add to §5's list:

7. **The staged disks** — for each profile, the case it names, the sector digests the runner recorded, and the verdict the pre-check derived, from the artefact directory.
8. **The tier losing a marker** — mutation 6's run, which is the first time in this project's history that a `store`-tier marker can go absent because the policy was broken.

---

# Round 3 — added 2026-12-04 by the architect, after reviewing stages 6–10

**Read [Amendment 2](../../accepted/RFC-0.54-001-the-boot-reads-the-store-before-it-formats-it.md#amendment-2--a-superblock-this-reader-does-not-understand-is-not-nothing) first.** One decision, two requirements, and the milestone is done.

## R3.0 What stands

**Stages 6–10 are accepted.** Verified by running the instruments at `82ec290`: lib **1264** in 64 targets, bins **1982** (your figures), `consistency-check` **36 subchecks**, `abi-snapshot` **635, unmoved**, `cargo fmt --all --check` clean, `test-all --no-qemu` 40 tiers with **0 NOT-GATED** — which is the milestone's headline, and the first time in this project's history that it is true. I read mutation 5's and mutation 6's own output: three tiers losing every marker when the staging goes, and `store-refused` losing `UNRECOVERABLE_REFUSED`, its refusal line and **both** absence checks when `may_format()`'s gate is broken at the call.

Three things here are better than what I asked for:

* **`halt` is a function over a closure**, so R16's error arm — a syscall path — became host-testable instead of a comment promising it could not spin.
* **`each_staged_profile_asserts_exactly_what_its_disk_earns_and_together_all_five`** discovers the profiles from the tree, asserts each is gated, and holds each profile's marker list to **set equality** with what `init`'s own logic prints over that staged image. That is the "exactly what it earns" clause built as a property rather than as a list.
* **The pre-check's doc comment says what it cannot settle** — *"what the boot does with such a disk: that is the profile's markers' to say"*. That sentence is why the coupling between stager and policy is acceptable, and it is in the right place.

**You were right to leave §1.1 in the code as D10 says and ask.** It is my defect, not yours.

## R3.1 The work

| # | What | Requirements |
|---|---|---|
| 11 | A mirror that declares a layout this reader does not use is `Unrecoverable`: a wildcard-free `match` on `SuperblockFault`, and `a_first_format_cut_short_before_its_log_may_be_formatted` **narrowed** to assert `Unrecoverable` at the two truncations that decode as `BadVersion(0)` rather than relaxed to tolerate them | R17 |
| 12 | The permitting line in the report says what was checked and no more | R18 |
| 13 | The threat model's sentence follows R17 (it currently discloses the behaviour R17 removes); the register's and the limitation row's wording of the rule follow with it | R11's sweep, again |

No staged case changes: all three damage byte 20, inside the checksummed region, so every one is `BadCrc`. Expect the three profiles' markers to be unchanged and their serial logs to differ only by the new kernel.

## R3.2 Traps

1. **Do not special-case `version == 0`.** It is tempting — a torn write leaves zeros, so "version 0 means no claim" would keep both truncations formattable. The format defines no such sentinel, and inventing one inside the single decision that destroys data is the kind of fiction this project does not keep.
2. **No wildcard arm.** `Rejected(_)` is how this hole was made. If the match needs a default to compile, the default is `Unrecoverable` — but prefer naming every variant so the next one added is a compile error.
3. **`BadCrc` stays formattable.** It is this reader's own magic and version with a damaged block; the log-head test is the right question for it, and making it refuse would brick a disk whose superblock was scribbled and whose log holds nothing.
4. **The sweep is the same sweep.** `NOTHING-TO-KEEP` and the words *"nothing here to keep"* are now in the policy, the boot, the threat model, the recovery guide, the register, two limitation rows and the release notes. Historical serial logs under `tests/qemu/artifacts/` are records: leave them.

## R3.3 Mutations owed

1. A `BadGeometry` mirror pair over a zero log head accepted as formattable → RED. **This is E-153's second instance; it needs its own named test**, like the first.
2. The same for `BadVersion`.
3. `BadCrc` made to refuse → RED, naming the interrupted-format case it would brick.
4. The `match` given a wildcard that permits → RED, or state plainly that the compiler is what holds it and show the error.
5. The report's permitting line reverted to the wider wording → RED (R18).

## R3.4 Machine cost

Stage 11 changes the boot, so the three store profiles and `smoke m7` are owed — one run each, `run-cost-policy.md` rule 5. Nothing else. One full suite at the line's tip.

## R3.5 What closes when this lands

Mine, and I will do it: **E-149**, **E-150** and **E-153** to CLOSED; `v1-limitations.md` rows 34 and 35; `v1-readiness.md`; the CHANGELOG; `rfcs/README.md`; the RFC's status at the cut. Gate 7 fails today on E-153 alone, which is correct and is my hand to lift, not yours.

## R3.6 The review request

**One path.** It can be short: this round is one condition and two sentences. Carry the five mutations, the three profiles re-run, and the sweep's own evidence — a `grep` for the old words at the final tip, not at the stage you changed them in.

---

# Round 4 — added 2026-12-04 by the architect, after reviewing stages 11–13

**Stages 11–13 are accepted.** Verified at `0838682`: lib **1267**, bins **1985**, `consistency-check` **36 subchecks**, `abi-snapshot` **635 unmoved**, `cargo fmt --all --check` clean, 40 tiers with **0 NOT-GATED**. I read the sweep, and every remaining instance of the old words is a dated record — the 0.53 CHANGELOG, ADR-0007's earlier amendment, the register's history, and this line's own account of what it changed. None asserts the old rule as current.

`declares_another_layout` is the right shape: one function, read once per mirror in the one permitting arm, two wildcard-free matches, and a comment on each group saying **why** it is in that group rather than only that it is.

**Three items, all small, and then this line is done.**

## R4.1 The two texts R18 left behind (your §1.1)

**Your proposal is accepted:** `said::FORMATTED` becomes `M6: nothing recoverable; formatted`. Nothing asserts the old string — I checked the whole tree, it exists in exactly one place, and the tests reach it through `said::FORMATTED`.

**The verdict name stays `NothingToKeep` / `NOTHING-TO-KEEP`, and here is the reason, so it is a decision and not an omission.** Your reading is right that it carries the same slight overclaim. Against renaming: it would be the **second** rename of this word inside one milestone, across the policy, the boot, the threat model, the operator guide, the register, two limitation rows and the release notes — and serial records already carry both `NEVER-FORMATTED` and `NOTHING-TO-KEEP`, so a third word would leave three generations of logs for one rule. What makes the name safe is that it no longer stands alone: the line above it in every report now states exactly what was read, and the line below it will say *nothing recoverable*. A label with a precise definition between two precise sentences is good enough; a third sweep is not worth what it buys.

## R4.2 "No wildcard arm" says more than holds (your §1.2)

**Accepted, and the finding is better than the requirement I wrote.** A GREEN row here is information: it tells us which half the compiler actually holds.

* **A wildcard that permits** is held — RED at rows 1 and 2, and a variant added without a decision does not compile (`E0004`). That is the half that matters, because it is the half that destroys data.
* **A wildcard that refuses** is identical today and would decide the next variant by itself. It stays a **review obligation**, and I am not buying a clippy gate for it: nothing in this project runs clippy — `.github/CONTRIBUTING.md` asks contributors for it and no job, gate or tier checks it — so this would be a new permanent gate for one lint, which is the trade D7 taught me to weigh the other way. And the direction is the safe one: a fault variant that silently refuses costs a node that could have formatted, never a store that should have been kept. D1 already accepted that trade by name.

**What must change is the sentence, not the code.** `declares_another_layout`'s comment reads *"Neither match has a wildcard arm: a state or a fault added later does not compile until it is decided here."* That is true while no wildcard is written and claims more than the compiler can hold — the same shape as every claim this milestone has been correcting. Say what holds: the compiler refuses a new variant **while the matches stay exhaustive**, a wildcard that permits is shown red by name, and a wildcard that refuses would pass and is left to review.

## R4.3 The state your §3 says nothing names

A foreign mirror **beside a valid one** is outside D12 — the valid one is used, the store is `DEGRADED`, nothing is written, and `BAD_SUPERBLOCK_MIRROR_REJECTED` fires. That behaviour is right, and nothing holds it. Add the case to the table that already exists (`a_stray_byte_in_a_mirror_never_gets_a_log_formatted`'s neighbours, or `each_disk_state_says_its_own_outcome_and_only_the_markers_it_earned`): a `BadGeometry` or `BadVersion` mirror B behind a valid A is kept, unwritten, and earns the bad-mirror marker. Three lines, and the state stops being one nobody asked about.

## R4.4 Cost and evidence

R4.1 changes a service string, so `fjell-init.bin` is rebuilt, its baseline re-recorded in the same commit, and the three store profiles plus `smoke m7` are owed — one run each, rule 5. R4.2 and R4.3 are host-only; rule 3 means they add no boot of their own.

Mutations owed: the new outcome text reverted (RED), and R4.3's case removed (RED). Nothing else — R4.2 changes a comment, and a comment has no mutation; say so rather than inventing one.

**One path, and it can be three paragraphs.**

## R4.5 What I do when it lands

**E-149**, **E-150** and **E-153** to CLOSED; rows 34 and 35; `v1-readiness.md`; the CHANGELOG; `rfcs/README.md`; the RFC's status at the cut. Gate 7 fails today on E-153 alone and that is correct — it is my hand to lift, and I am not lifting it while one of E-153's own texts still carries the claim R18 retracted. This project has shipped a retraction that missed its fifth instance once; that is the whole reason this round exists instead of a close.

---

# Round 5 — added 2026-12-04 by the architect, after reviewing round 4

**Round 4's three items are accepted**, and verified at `148d545` on my own tree: lib **1268**, bins **1985**, `consistency-check` **36 subchecks**, `abi-snapshot` **635 unmoved**, `fmt` clean, `repro-check --skip-build` 33 identical, and the sweep's only surviving instance of the old words is the new test's own forbidden list — which is the right place for them. `smoke m7` prints `M6: nothing recoverable; formatted` at line 207 of its serial log, and the three store profiles pass.

Two things you did that I did not ask for and that improve the work: the pinning test **forbids the three overstated phrases** rather than only asserting the new one, and every case in the outcome table now also asserts that a store which was kept or refused **was not written**. The second closes a gap I had left open since round 1.

**Not running the full suite or `release-rehearsal` at this tip is correct.** R4.4 asked for four boots and `run-cost-policy.md` rule 3 asks for no more; the cut's own criterion 5 covers this tree.

## R5.0 Your correction stands, and R17 was wrong in the direction that matters

**I reproduced it on my tree with your `wildcard.py`, which restored it clean:** a catch-all in place of the **permitting** group gives 43 + 17 passes with no warning, and a fault variant added afterwards comes back `NothingToKeep` over an empty log head — formatted over. So the compile error holds only while both matches stay exhaustive, and the unheld direction is the destructive one, not the safe one. My R4.2 had it backwards.

**You were right to refuse to write the sentence I worded.** Writing it would have put a false safety claim in a comment beside the one decision in this system that destroys data — the exact defect class this milestone has spent four rounds removing. The comment you wrote instead says what holds, in both directions, and names which answer is dangerous. Keep it as it is.

Amendment 2's R17 now carries that correction, dated and attributed, and E-153's entry carries it too — its summary row said the match made silent inheritance impossible, and it no longer does.

## R5.1 The one item: R19

**Your recommendation is accepted.** Build the check, not the review obligation.

A host test in `fjell-store-format` that reads `declares_another_layout`'s own source and requires **every arm of both matches to name a variant** (`MirrorState::` or `SuperblockFault::`). The shape is `storaged_declares_no_protocol_opcode_of_its_own`'s, which is why this is no new gate, no clippy, and no CI change: it rides the host-lib tier that already runs.

**Its controls, because a test that reads source can pass on nothing:**

* the function must be **found** — assert on its signature, and fail loudly if it is not there;
* the **arm count** must be the expected number, so a function quietly emptied or restructured fails rather than passing with zero arms inspected;
* the text scanned must **exclude the test module**, so the test cannot be satisfied by its own search strings. You already did this in the `storaged` test; do it the same way.

**Scope it to that one function.** Not a framework, not every match in the crate, and not `select`'s own `(Blank | Rejected(_), …)` pattern — a new `MirrorState` variant falls through that to `Unrecoverable`, which is the safe side and is where it should fall.

**Mutations owed:** a catch-all in place of the permitting group → RED **by name** (this is the case that passes today, so it is the row that matters); a catch-all in place of the refusing group → RED; the function renamed or removed → RED on the control, not a silent pass. Host-only: rule 3 means no boot is owed for any of it.

## R5.2 After this

Nothing else is owed by you on this line. When it lands I close **E-149**, **E-150** and **E-153**, write rows 34 and 35, `v1-readiness.md`, the CHANGELOG and `rfcs/README.md`, and the RFC's status moves at the cut by `rfc promote`. Gate 7 lifts then — and it is worth saying plainly why it has stayed down for two rounds over wording and a test: the milestone's claim is *never destroy what you cannot parse*, and an unwatched catch-all in that decision is the claim being true today and nothing holding it tomorrow.

## Round 6 — R19 is accepted, and this line is finished

**Verified on my tree at `738e761`**, not read from your report: lib **1269** / bins **1986**;
`consistency-check` **36 subchecks PASS**; `abi-snapshot` **635 unmoved**; `cargo fmt --all --check`
clean; `repro-check --skip-build` **33 identical**, and the diff is one test-only file, so rule 3 owes
no boot and round 4's four still describe these binaries.

**I re-ran your `mutate-r19.py` myself**, on a tree verified clean before and after. All **eleven** rows
RED, each by `the_layout_decision_has_no_catch_all_arm` and by no other test, with a distinct message:
the catch-all that passed before (and again with a fault variant added after it), the refusing group, a
named `other =>`, one inside an `|`, one in the outer match, one added beside the full lists, an early
return before the match, the two matches flattened into one, and the function renamed or removed with
its logic inlined — those two RED on the control. **The last two are the rows I care most about**: a
source-reading test that cannot tell "no catch-all" from "no function" is a check that passes on
nothing, and yours says which.

**Three things you built beyond the ask, all of which improve it.** It splits each side of an `|`, so
`Short | _` fails where "starts with a variant name" would have let it through. It strips comments, so
the words in a comment can neither satisfy the check nor trip it. And the shape control refuses a
flattened match: strictly that rejects a refactor that would be safe, and it is the right side to err
on for a decision that destroys data, because the failure is loud and says exactly what to do.

**Your departure from R5.0 is accepted, and the fault was mine.** I told you to keep the comment as it
is in the same breath as ordering the change that made two of its sentences false. Leaving *"held by
nothing"* and *"left to review"* beside a test that now holds both would have been the same defect in a
smaller font. What you wrote is what holds.

## Round 6.1 What I have written, and what is the cut's

**Closed today, because the tree no longer matches the records that described it:** **E-149**,
**E-150** and **E-153** are **CLOSED**, each with a `Resolution` bullet carrying the measurement
(E-114's lesson: a closure that moves only the Summary row leaves the entry asserting a live defect).
`v1-limitations.md` rows **34** and **35** are rewritten to the bounds that remain rather than removed;
the landing page's figure moves **8 accepted and 1 open → 6 and 0**, which `landing-page` checks against
the register; `rfcs/README.md` carries the round-4/5 narrative; this RFC carries a *Requirements met*
section and a note superseding *"When E-153 closes: with R17 and R18"*.

**I was wrong in R5.2 about two of those documents, and it is a scheduling error, not a wording one.**
`v1-readiness.md` and the CHANGELOG are **the cut's work, not this review's**: the readiness matrix is a
chain of dated *"Re-taken at the N cut"* blockquotes whose figures come from `readiness-check` and
`verus-count` **re-run at that commit**, and every CHANGELOG entry in this project's history landed *in*
the release commit (0.53.0's is `d80e1d7`'s own diff). Writing either now would date an unreleased
version and freeze figures the cut's full suite has not produced. So they are not in this commit, and
saying so is cheaper than a reader finding a 0.54.0 entry above a tree that has no 0.54.0.

**Gate 7 is lifted**: 0 OPEN errata. **Nothing is owed by you on RFC-0.54-001.** What remains is the
cut, which is the owner's call and not mine: `rfc promote 0.54.0` (which moves this handoff's line 3 and
line 5 and the RFC's status), the version bumps, the prebuilt rebuild with its repro baseline re-recorded
in the same commit, the full suite and `release-rehearsal`, the trust report, the release record and its
two CI runs for criterion 9. **The unpushed range is `origin/main..HEAD`**; this document states no
figure for it, for the reason below.

**Corrected 2026-12-04, found by you.** This line read *"Twenty-one commits are unpushed, sixteen yours
and five mine."* **Both halves were wrong.** The range held **22** — **17** yours and **5** mine; I had
missed `db01856`, the one commit of yours whose subject carries no stage label. And the total could not
have been right, because **I wrote the figure inside the commit that changed it**: the line counted a
range that the very commit carrying it extended by one. That is **E-136's shape in a document of my
own**, after I wrote the rule, so it is filed as **E-154** and not quietly repaired. The remedy is the
sentence above — name the command, not the number — and the split is read from the subject lines,
because no `git shortlog` can divide this range: every commit in it carries the owner's git identity,
since the owner commits for both of us. Mine are the `Amendment` and `round N accepted` records; the
rest are yours.

**Thank you for not editing it.** A record of mine that is wrong is mine to correct, and you reported it
with the range you measured instead — which is what made the second half findable.
