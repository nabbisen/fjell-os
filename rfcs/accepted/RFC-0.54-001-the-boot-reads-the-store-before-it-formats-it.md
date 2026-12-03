# RFC-0.54-001: The boot reads the store before it formats it — and a store it cannot read is not formatted at all

**Status:** Accepted — accepted 2026-12-03
**Evidence:** file:crates/formats/fjell-store-format/src/lib.rs, file:crates/services/fjell-init/src/main.rs, file:crates/services/fjell-storaged/src/main.rs, file:tests/qemu/profiles/store.toml, marker:store:NEG:STORE:VALID_PREFIX_RECOVERED:PASS
**Milestone:** 0.54
**Tracks.** Scope `.git-exclude/handoff/scope-0.54.md` line 1 (a)–(e), authorised 2026-12-03. Closes **E-149** and **E-150**, both ACCEPTED at 0.53 as rows 34 and 35 of `v1-limitations.md`. **D1 is the owner's ruling, made 2026-12-03**, not a recommendation this RFC is still asking for.
**Errata:** closes E-149 and E-150 if its requirements are met.
**Touches (proposed):** `crates/services/fjell-init/src/main.rs` (the store block, ~lines 714–800); `crates/services/fjell-storaged/src/main.rs` (the read reply path, and the thirteen duplicated opcodes at 82–94); `tests/qemu/profiles/store.toml` (markers, `expect_boots`, `release_gated`); a new boot scenario. **No ABI item changes** — `abi-snapshot` must not move, and it is the control.
**Not in this RFC:** a `seed_disk` profile field; a write method on `SectorSource`; any new named rights set; E-144's remaining publish order; narrowing the slot-0 grant.

---

## What is true now

Measured at `1af5a40`, after the 0.53.0 cut and the authorisation audit. **Three of these facts were found by the audit and contradict the scope's first draft**; they are marked.

| Fact | Measured |
|---|---|
| A recovery policy exists and is pure | `fjell-store-format::recovery` — input is a `SectorSource` with one method, `read_sector`, and **no write of any kind**; chooses between mirrors by generation, verifies a per-record CRC32, ignores a partial tail, recovers the valid prefix |
| The boot calls none of it | `init` writes superblock A and the log's first sector **unconditionally, every boot, without reading** (**E-149**) |
| Mirror B has never been written | the second write in the store block targets `LBA_SUPERBLOCK_A` again; the correct two-mirror shape is already in the same function, eight lines below, for the boot-control block |
| The marker names an impossible outcome | `M6: store formatted or recovered` (`fjell-init/src/main.rs:741`) — the code can only format |
| A smoke write aims at the log head | a 512-byte ramp to **LBA 193**, spelled as a literal, where `LBA_LOG_START = 193` and the log's first record is written three statements later (**E-150**) |
| **The smoke write owns the only positive block-path marker** *(audit)* | it prints **`M6: block write ok`** (`:723`); every real write prints only `M6: block I/O error`, on failure. **No profile asserts it** — checked across `tests/qemu/profiles/` |
| `storaged` replies `READ_OK` and returns nothing | `READ_COMMIT` (`:657`) reaches the disk and copies the sector into **storaged's own buffer**, then `reply(READ_OK)` (`:668`); `READ_CHUNK` (`:673`) is `reply(READ_CHUNK); // placeholder; READ not used in M7`. **A caller is told the read succeeded and receives no bytes** |
| **The duplication is total, not read-only** *(audit)* | `fjell-storaged/src/main.rs:82–94` hand-declares **all thirteen** opcodes `0x201`–`0x20D` that `fjell-service-api::storaged` already defines and `init` already consumes as `storaged_proto`. The values **agree today** and nothing holds them equal — a latent **E-105** no instrument watches. `fjell-storaged` **already depends on `fjell-service-api`**; there is no cycle |
| **Every profile powers on with a blank disk** *(audit)* | `qemu_run.rs:691–694` **deletes the image if it exists and recreates it zero-filled** (16 MiB) on every run. No disk state can be staged from outside the runner |
| Two boots over one disk are already expressible | `expect_boots` + `boot_banner` + `per_boot_markers` (RFC-0.33-001 D21/D23); the disk file is created **once, before QEMU starts**, so it survives a guest reset within a run. Precedent: `tests/qemu/profiles/reboot-again.toml` (`expect_boots = 2`, `boot_banner = "sched: started"`) |
| The `store` tier cannot fail | `store.toml` specifies four `NEG:STORE:*:PASS` markers, **nothing emits them**, and `release_gated = false` with the reason recorded. Its prose claimed the opposite until **E-148** corrected it at 0.53 |
| A refusing node is judged by markers, not by exit status | the wrapper's exit code is recorded always and **judged only under `expect_shutdown`** (`qemu_run.rs:934–951`). For a profile without it, `timeout`'s **124 is normal** and the markers decide |

### What that last row means, because it decides D1's shape

A node that refuses and then stops is **indistinguishable by exit status from a node that hung** — both end as 124, and the store tier does not use `expect_shutdown`. So the marker printed **before** the stop is the *only* evidence the refusal was deliberate. That is why D4's fifth marker is load-bearing and not decoration, and why D1 requires the report to precede the halt rather than accompany it.

---

## The decisions this RFC asks for

**D1 — What a node does when the verdict is `Unrecoverable`: it refuses and reports. DECIDED BY THE OWNER, 2026-12-03.** The architect recommended refuse-and-report; the owner accepted it in those words. This RFC records it as settled, and **the implementer does not revisit it.** Concretely: the boot prints the verdict **and the reason it could not be read**, does **not** format, does **not** continue to the append and checkpoint steps, and halts. The alternative — format and continue — was refused because it destroys the only copy of the evidence at exactly the moment someone needs it. **The operational cost is accepted and named:** a node in the field with an unreadable store will not come up by itself and needs attention. That is the trade the owner made, and the report is what makes it actionable rather than mysterious.

**D2 — `may_format()` is the only authority.** The boot asks the verdict whether formatting is permitted; it does **not** re-derive "is this blank" at the call site. Two computations of one decision is how the register's longest family starts (**E-146**, *one computation, two callers*).

**D3 — `SectorSource` stays read-only.** (c) calls the policy through the existing read-only source and **must not** grow a write method to make formatting convenient. If formatting needs a writer it is a *separate* object that the verdict gates. What 0.53 made unexpressible stays unexpressible — *"never destroy what you cannot parse"* is a property of the type, not a rule in a comment.

**D4 — The markers name the verdict, and the specification gains a fifth.** `M6: store formatted or recovered` becomes text that **differs per outcome**, so that a boot which formatted cannot satisfy an assertion that it recovered. The `store` profile's four markers — `CORRUPT_RECORD_REJECTED`, `PARTIAL_TAIL_IGNORED`, `BAD_SUPERBLOCK_MIRROR_REJECTED`, `VALID_PREFIX_RECOVERED` — have **no slot for a node that refused**, so a **fifth** is specified here: `NEG:STORE:UNRECOVERABLE_REFUSED:PASS`. It is named in this RFC and not improvised in a TOML, because these four were a specification E-148 had to correct one cut ago.

**D5 — The protocol has one definition.** `storaged` **deletes its thirteen duplicated constants** and uses `fjell_service_api::storaged`, the module `init` already consumes. Then `READ_CHUNK`/`READ_DATA` hands the sector back across the IPC boundary. *Adding a third hand-written end to this protocol would be E-105 again, in the same file* — and the audit found this costs nothing to avoid: the shared home and the dependency both already exist, so this is a **deletion**, not a design.

**D6 — The smoke write is deleted, and its marker moves to a real write.** `storaged_write` already returns a status `init` checks and exits on three times in the next twenty lines, so a write whose purpose is to discover whether writes work is a test the real writes already perform. **But deletion is not free:** `M6: block write ok` is the operator's only positive confirmation of the block path, so it **moves to after the superblock-A write**, where it means *a real write succeeded* rather than *a rehearsal did*. Relocating the ramp to a sector the store does not own is **refused**: it needs a reserved scratch LBA, which is permanent structure bought to keep a redundant mechanism.

**D7 — The tier gets two boots over one disk, not a seeded disk.** Because every profile powers on blank, the state (c) exists for — a store **already damaged when the machine powered on** — is unreachable from outside the runner. The `store` profile therefore becomes a **two-boot** profile: **boot 1 stages a damaged store and resets; boot 2 powers on into it** and must read before it formats. `expect_boots`, `boot_banner` and `per_boot_markers` already express exactly this and `reboot-again.toml` is the precedent. **A `seed_disk` profile field is refused** — permanent harness structure for something two existing fields already say. A single-boot scenario that writes damage and immediately calls the policy is **not sufficient**: it proves the wiring and leaves the boot path unproven, which is *run the failure case, not only absence*.

**D8 — The order is load-bearing, and it is a requirement rather than advice.** D6 and D5 land **before** D1–D4's boot change. Doing the boot change first produces a node that correctly refuses to boot from a smoke test's leftovers — E-150's whole point, and the reason E-149 and E-150 are one change in one order rather than two items.

---

## Requirements

**R1.** `init` reads both superblock mirrors and the log through a `SectorSource` implemented over storaged's read path **before** it writes anything of the store's.

**R2.** Formatting happens **only** when the verdict's own `may_format()` is true. No blankness test exists at the call site.

**R3.** A verdict of `Unrecoverable` results in: the report printed, **no format**, no append, no checkpoint, and a halt — in that order, with the marker emitted **before** the halt (D1, and the exit-status row above).

**R4.** Both mirrors are written on each checkpoint, so ADR-0007's *"both mirrors are written identically on each checkpoint"* becomes true for the first time.

**R5.** The report distinguishes every outcome: recovered, formatted-because-blank, and refused-because-unreadable. No marker text is satisfiable by more than one of them.

**R6.** `fjell-storaged` declares **no** opcode constant of its own, and the read reply delivers the sector's bytes to the caller.

**R7.** The ramp write to LBA 193 is gone, and `M6: block write ok` is emitted by a real write.

**R8.** The `store` profile runs **two boots**, emits all five markers, and `release_gated = true` with `not_gated_reason` removed.

**R9.** `abi-snapshot` does not move.

---

## Negative cases — what I will show

Each is a **named RED**, not an absence. A compile error is an invalid result, not a red one.

1. **Break `may_format()`'s gate** so formatting proceeds on an unreadable store → a named test fails, and the `store` tier loses `UNRECOVERABLE_REFUSED`.
2. **Break the mirror-B write** → a named RED; `BAD_SUPERBLOCK_MIRROR_REJECTED` cannot pass on a single-mirror store.
3. **Break (D5)'s decode** → a named RED, proving the bytes crossing the boundary are the bytes read.
4. **Remove boot 1's damage staging** → `expect_boots` and the recovery markers fail together. This is the control for D7: with nothing staged, boot 2 finds zeros, formats legitimately, and **must not** be able to satisfy a recovery marker.
5. **Re-introduce a duplicated opcode constant in `storaged`** → a named RED, so D5 does not quietly regrow.

**The tier is not done until at least one disk state makes a marker absent when the policy is broken.** A `store` profile that passes because its scenario only ever boots a blank disk is row 17's defect wearing this milestone's name.

---

## What this RFC does not do, and why

* **A write method on `SectorSource`** — D3. The property is the type's, not a comment's.
* **A `seed_disk` profile field** — D7. Two existing fields already say it.
* **A reserved scratch sector for the block-path proof** — D6. Structure bought to keep a redundant mechanism.
* **A named default rights set, or any new right** — out of scope, and RFC-0.51-003 D1 settled the principle.
* **E-144's remaining publish order** — refused a third time: it needs a real tag and a real publish to exercise a convenience, and a crates.io version can be yanked but never deleted. Row 32 records it; the 0.53.0 cut added a structural reason it is barely reachable at all.
* **E-152** — the release tool's won-race report. Same milestone, different subsystem; it shares no code with this RFC and must not be bundled into its review.

---

## Reproduce

Every measured fact above, as commands rather than claims:

```sh
# the boot writes before it reads, and the mirror targets A twice
sed -n '710,800p' crates/services/fjell-init/src/main.rs

# the only positive block-path marker, and who asserts it (nobody)
grep -n 'M6: block write ok' crates/services/fjell-init/src/main.rs
grep -rn 'block write ok' tests/qemu/profiles/ ; echo "exit $? (1 = no profile asserts it)"

# READ_OK is replied and no bytes cross; READ_CHUNK is a placeholder
grep -n 'READ_COMMIT\|READ_CHUNK\|READ_OK' crates/services/fjell-storaged/src/main.rs

# thirteen opcodes declared twice, values equal, dependency already present
awk '/pub mod storaged/,/^}/' crates/fjell-service-api/src/lib.rs | grep 'pub const'
sed -n '82,94p' crates/services/fjell-storaged/src/main.rs | grep const
grep -A6 '^\[dependencies\]' crates/services/fjell-storaged/Cargo.toml

# every profile powers on blank
sed -n '689,695p' crates/fjell-tools/src/qemu_run.rs

# two boots over one disk, already expressible — and the precedent
grep -n 'expect_boots\|boot_banner\|per_boot_markers' tests/qemu/profiles/reboot-again.toml

# the exit code is judged only under expect_shutdown
sed -n '930,955p' crates/fjell-tools/src/qemu_run.rs
```
