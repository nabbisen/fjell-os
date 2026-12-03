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
