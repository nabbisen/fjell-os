# RFC-0.54-001: The boot reads the store before it formats it — and a store it cannot read is not formatted at all

**Status:** Implemented (0.54.0) — accepted 2026-12-03
**Evidence:** file:crates/formats/fjell-store-format/src/lib.rs, file:crates/services/fjell-init/src/main.rs, file:crates/services/fjell-storaged/src/main.rs, file:tests/qemu/profiles/store.toml, evidence:RFC-0.54-001/store:NEG:STORE:VALID_PREFIX_RECOVERED:PASS
**Milestone:** 0.54
**Tracks.** Scope `.git-exclude/handoff/scope-0.54.md` line 1 (a)–(e), authorised 2026-12-03. Closes **E-149** and **E-150**, both ACCEPTED at 0.53 as rows 34 and 35 of `v1-limitations.md`. **D1 is the owner's ruling, made 2026-12-03**, not a recommendation this RFC is still asking for.
**Errata:** closes E-149, E-150 and E-153 if its requirements are met.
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

---

## Amendment 1 — the tier's disk is staged by the runner, and the permission to format is narrowed

**Added 2026-12-03 by the architect, at this line's implementation review (stages 1–4,
`b9d1439`…`db01856`). Stages 1–4 are accepted. Stage 5 is not: `R8 as I wrote it cannot be
satisfied`, and the implementer was right to stop at it and escalate rather than build something that
appeared to meet it. Of what follows, §1–§3 are consequences of requirements and decisions I wrote;
§4 is a defect in 0.53's rule (E-153); nothing here is a defect in the implementation under review.**

### 1. R8 cannot be satisfied by any number of boots of one disk — the arithmetic

One powered-on disk yields **one `Selection` and one `LogEnd`**, and the five markers do not fit in
one of those:

* `UNRECOVERABLE_REFUSED` requires that **no** superblock was selected; the other four require that
  one was. It excludes all four, and the boot that prints it **halts**, so it cannot be followed by
  another staging step inside the same run.
* `CORRUPT_RECORD_REJECTED` is `LogEnd::CommittedRecordLost`; `PARTIAL_TAIL_IGNORED` is
  `LogEnd::UncommittedTail`. A scan ends once, so they are mutually exclusive.
* `VALID_PREFIX_RECOVERED` requires one of those two, plus a recovered record in front of it.

So the most any single boot can print is **three** (bad mirror + one of the two log ends + valid
prefix). `store_boot::tests::each_disk_state_says_its_own_outcome_and_only_the_markers_it_earned`
asserts the exact marker set of eight disk states and is the measurement of this, not an argument
about it. **R8's "two boots, all five markers" was never reachable.** I wrote it without doing this
arithmetic, having just established that the state (c) exists for is only reachable across a reset.

### 2. D7 is overturned: staging the disk is the runner's work, not a guest's

D7 said boot 1 stages a damaged store and boot 2 powers on into it, and refused a profile field
because *"two existing fields already say it"*. That weighed the wrong cost. What the two-boot shape
actually requires is **something inside the guest with the authority to damage the store on command**
— and the implementer's escalation names the choice I left unmade: `init` holds the `storaged`
endpoint and no `Reboot` capability, `neg-test` holds `Reboot` (kernel slot 16, RFC-0.33-001 D15).
Either answer is worse than the field:

* **A console byte that makes production `init` damage the store** puts a store-destroying trigger in
  the shipped image, reachable from the serial line. That is the permanent structural cost the design
  bar weighs against a smaller diff, and it is the kind of trigger whose worst case is unrecoverable.
* **Giving `neg-test` store-write authority** puts it in the same image (`init` spawns `NEG_TEST`
  unconditionally at M4) and widens a service that already holds `Reboot` and `LEASE_REVOKE_ANY`.

A harness that writes bytes into a disk file **before QEMU starts** creates no authority anywhere.
`pre_blk_args` is the precedent and it is mine: at RFC-0.50-003 D5 I ruled that when the runner
genuinely cannot express a machine state, an **additive** profile field plus a test that every
existing command line stays byte-identical is the shape to use. This is that case. The staged disk is
also the *stronger* evidence: the machine powers on with a store already damaged, which is exactly
the state (c) exists for, instead of inheriting one from a boot of its own.

**D9 — the runner stages the disk.** The profile declares which disk state it wants by name; the
runner writes those sectors into the image it already creates, before QEMU starts. Profiles stay
**single-boot**; `expect_boots` is not used for this. `seed_disk`'s refusal in "What this RFC does not
do" is **withdrawn**, and so is the sentence I added to `Profile::disk`'s doc comment at `1af5a40`
claiming an earlier boot of the same run is *"the only way a disk state survives to be read at
power-on"* — it was true of the runner as it stood and false as a general claim, which is the kind of
sentence that outlives the code it describes.

**D9's own control is free.** Each profile asserts the markers its state earns and no others; if the
staging silently does nothing, every one of them fails for want of its markers. No extra profile, and
no profile-level `forbidden_markers` (E-111 refused that, and it stays refused).

### 3. What R3's "halts" means — the question the implementer was right not to answer alone

**D11 — "halts" is `init` stopping, and not the machine stopping.** `init` prints the report and the
refusal marker, writes nothing, spawns nothing further, and blocks. Services started **before** M6
keep running and keep printing, and the kernel re-prints earlier milestone `…:PASS` lines on every
task exit (`check_smoke_pass`, `trap/dispatch.rs:560`) — on a refused boot as on a healthy one. **The
signature of a refused node is therefore the refusal line plus the absence of
`M6: persistent store and upgrade foundation ready` and of any `TEST:M7:*` line at all**, and that
has to be written down where an operator looks, because the last line of the log is not the verdict.

Both ways of stopping the machine are **refused**, and for reasons, not for scope:

* **A `Reboot` capability for `init`** — `PlatformReboot` is a *reset*. A node whose store is
  unreadable would reset into the same unreadable store for ever, erasing the console evidence D1
  exists to preserve. The worst case of that trigger is unrecoverable.
* **`sys_exit`** — the kernel then prints `TEST:M7:FAIL (init did not exit cleanly)`
  (`trap/dispatch.rs:585`). A deliberate, reported refusal described as an unclean exit is a
  wrong-but-passing message, which this project counts as a defect rather than a cosmetic.

What the blocking recv **does** give, and what the implementer said was unmeasured: an empty receive
reaches `block(tasks, sched, cur_id)` (`cap/syscall.rs:784`), so the task is descheduled and a refused
node burns no CPU. That is answered by the mechanism, not by a measurement. The one gap is its error
arm — `Err` returns immediately, and a `loop` around it would spin hot, which is the failure the
comment beside it says it avoids (R16).

### 4. D10 — formatting is permitted when there is nothing to keep, not when both mirrors are zero

This is **E-153**, 0.53's rule and not this implementation's: `may_format()` is true for a disk whose
log the policy never read, and the implementer measured it destroying eight bytes of a real log at a
real boot. The same rule refuses, for ever, a first format interrupted before it completed — a disk
with nothing parseable on it at all.

**The permission becomes one condition with one reading: no mirror is valid, no read failed, and the
log's first sector is entirely zero.** *Nothing here to keep.* It refuses the zero-mirror disk whose
log is not empty, and permits the interrupted first format. Because a format writes **both** mirrors
before it writes the log (R4), no state a 0.54 format can leave — completed or cut short — is newly
refused by it; and every store written before 0.54 has a non-blank log head, so a legacy store with a
damaged superblock still refuses, which is correct.

It stays **one** computation in **one** place (D2 is unchanged: no blankness test at the call site,
and the boot still asks the verdict). The policy stays read-only (D3 unchanged).

### 5. The requirements this adds

**R10.** `recovery` reads the log's first sector whenever **no mirror is valid**, and `may_format()`
is true only when no mirror is valid, **no read failed**, and that sector is entirely zero. The
condition exists once; the call site gains no test of its own.

**R11.** The verdict's name, and the outcome text, are **true of every state they cover**.
`NeverFormatted` is not, once the verdict also covers an interrupted first format — rename it, and
`said::FORMATTED`'s *"store was blank"* with it. Sweep every document, comment and marker list that
names the old word; a claim retracted in four places and left in a fifth is this project's own
recorded mistake.

**R12.** The report distinguishes the two no-valid-mirror states in words: the log's first sector
empty (nothing to keep, formatting) from not empty (something here to lose, refusing). R5's "one text
per outcome" extends to this.

**R13.** The `store` tier's disk is staged by the **runner**, before QEMU starts, from a case the
profile names. Single-boot profiles; `expect_boots` unused here; `Profile::disk`'s doc comment
corrected to describe what the runner does rather than what is possible.

**R14.** **The staging is proved, not assumed.** Before QEMU starts, the runner reads the staged image
back through `fjell_store_format::recovery` and refuses to start unless the verdict is the one the
profile's case names; the staged sectors' digests and that verdict are written into the run's artefact
directory. A staging bug then fails before the boot, by name, instead of arriving as a missing marker.

**R15.** Staged profiles cover **all five markers** between them, each asserting exactly the markers
its own disk state earns, each `release_gated = true` with `not_gated_reason` removed. Three states
suffice — rejected mirror with a corrupt second record; a tail after the commit point; both mirrors
rejected — and the implementer's names (`store`, `store-tail`, `store-refused`) are good ones. **The
cost is stated and accepted:** three profiles that wait out their timeout in place of today's one,
about two minutes added to a `test-all` that takes thirty-five.

**R16.** The refusal's halt cannot spin: if the receive `init` blocks on returns an error, `init`
stops rather than retrying it in a loop.

**Negative cases, replacing case 4.** Case 4 ("remove boot 1's damage staging") becomes **remove the
runner's staging step** → every staged profile loses its markers together. And **case 1 is now owed at
the tier, not only on the host**: breaking `may_format()`'s gate must make a **gated** profile lose
`UNRECOVERABLE_REFUSED`. That is what *"the tier is not done until at least one disk state makes a
marker absent when the policy is broken"* asks for, and until D9 it was not askable.

### 6. Findings accepted with no change required

* **A kept store prints no `M6: block write ok`** — correct, and D6's *"the operator's only positive
  confirmation of the block path"* is true only of a first boot. On every later boot
  `M6: boot-control mirror valid` is what shows the block path works. Record that where D6 is read.
* **Nothing repairs a `Degraded` store**, and a second mirror failure then refuses the boot. Out of
  scope, and it must be **said**: a node can run Degraded indefinitely with no repair path, which is a
  failure mode invisible to whoever operates it.
* **The boot-control block is written every boot and read by nothing** — already recorded, dated, in
  ADR-0009's own correction block (*"and nothing reads one back"*). Not re-filed here, and not in this
  RFC's scope.
* **Choices made where this RFC was silent** — nothing of a kept store written; `VALID_PREFIX_RECOVERED`
  only where a prefix survived something that did not; a blank mirror B is not a rejected one; markers
  printed by the arm that kept or refused rather than from the verdict beforehand. All four are right,
  and the last is the one that matters most: a marker printed before the decision would be printed by a
  boot that then formatted over the damage it named.

### 7. What this amendment does not do

* **It does not reopen D1.** The owner ruled; refuse-and-report stands, and D11 only says what
  "halts" means.
* **No `seed_disk`-shaped field that takes a path to a disk image.** The profile names a **case**; a
  committed 16 MiB image, or a hex blob nobody reads, is not evidence of anything.
* **No store-write authority anywhere in the guest**, for a test or otherwise.
* **No repair of a `Degraded` store**, and no log replay. Both are later work, and §6 says so out loud.

### 8. When E-149, E-150 and E-153 close

Not before R10–R16. E-149's own remedy text and `v1-limitations.md` row 34 both name the `store`
tier's inability to fail as part of the limitation, so the tier is not beside the fix — it is half of
it. E-153 is 0.53's rule, found here, and closes with D10.

---

## Amendment 2 — a superblock this reader does not understand is not nothing

**Added 2026-12-04 by the architect, at the round-2 review (`890a69b`…`82ec290`). Stages 6–10 are
accepted. This is a defect in D10, which I wrote: the implementation obeys it exactly.**

D10 said *no mirror valid, no read failed, and the log's first sector entirely zero*. "No mirror
valid" is implemented, correctly, as `(Blank | Rejected(_), Blank | Rejected(_))` — and
`Rejected(_)` includes the two faults that mean **this sector is a store written by something whose
layout I do not use**:

* **`BadGeometry`** is reached *after* the CRC check (`lib.rs:221–226`), so it is a **CRC-valid
  superblock** that declares another sector size or another `log_start_lba`. Its log is not at this
  reader's LBA 193, so sector 193 being zero says **nothing at all** about what that store holds.
* **`BadVersion`** is reached after the magic check: `FJSTORE\0` is there and the version is not
  this reader's. Something that writes this project's magic wrote that sector.

So D10 permits formatting a newer format's store whenever this reader's log sector happens to be
zero — which is the same defect as **E-153**, one layer up: *the permission is granted over bytes
nothing read.* The implementer found it, stated it, left the code as D10 says, and wrote the present
behaviour into the threat model. That is the right handling of a decision that is not theirs.

**D12 — the question is whether a layout claim this reader cannot use is present.**

| Mirror state | Does it claim a layout this reader cannot use? | Counts towards `NothingToKeep` |
|---|---|---|
| `Blank` | no — nothing is there | **yes** |
| `Rejected(Short)`, `Rejected(BadMagic)` | no — not a store superblock at all | **yes** |
| `Rejected(BadCrc)` | no — this reader's own magic and version, damaged | **yes** |
| `Rejected(BadVersion)`, `Rejected(BadGeometry)` | **yes** | **no — `Unrecoverable`** |
| `Unreadable` | unknown, which is not no | no (already so) |

The log-head test is evidence **only at this reader's geometry**. Where a mirror declares another
one, the only honest verdict is that there may be something here and this boot cannot find it.

**Measured, so the cost is known and not guessed.** `SUPERBLOCK_BYTES` is **50**. Decoding every
truncation of a **sealed** superblock into a zero sector: keeps 1–6 give `BadMagic`, **keeps 7–8 give
`BadVersion(0)`** (the magic's eighth byte is `\0`, so it matches early), keeps 9–49 give `BadCrc`,
and keep 50 is the whole block and valid. So D12 moves exactly **two of the forty-nine rejected
truncations** from `NothingToKeep` to `Unrecoverable`, and
`a_first_format_cut_short_before_its_log_may_be_formatted` must be **narrowed to say so**, not
relaxed. A 512-byte sector write is atomic at this device, so a 7-byte superblock is not a state the
stack can produce; the reachable `BadVersion` is a store written by another version of Fjell, which
is precisely what must not be destroyed. **`version == 0` is not treated as "no claim":** the format
defines no such sentinel, and inventing one here would be a fiction in the one decision that
destroys data.

**No staged case changes.** All three damage a superblock at byte 20, inside the checksummed region
with magic and version intact, so every one of them is `BadCrc` and every profile's markers stand.

### The requirements this adds

**R17.** `Verdict::NothingToKeep` additionally requires that **no mirror declares a layout this
reader does not use**. The decision is a `match` on `SuperblockFault` with **no wildcard arm**, so a
fault variant added later is a compile error rather than a silent `may_format`.

> **Corrected 2026-12-04, at the round-4 review, by the implementer.** The second clause claims more
> than the compiler can hold, and I had the direction backwards besides. A catch-all written in place
> of the **permitting** group (`Short | BadMagic | BadCrc => false`) repeats today's answers exactly:
> **43 + 17 tests pass with no warning**, and a fault variant added afterwards is then classified as
> declaring no foreign layout, so a disk carrying it is `NothingToKeep` over an empty log head and
> **gets formatted over**. Reproduced on the architect's own tree from the implementer's script
> (`wildcard.py`), which restores the tree. So the compile error holds only while the matches stay
> exhaustive, and the unheld direction is **not** the safe one. The implementer declined to write the
> sentence R4.2 asked for, which was the right call: it would have put a false safety claim in a
> comment beside the decision that destroys data. **R19** replaces the claim with a check.

**R19 (added 2026-12-04).** A host test in `fjell-store-format` reads `declares_another_layout`'s own
source and requires **every arm of both matches to name a variant** — the shape
`storaged_declares_no_protocol_opcode_of_its_own` already uses in this tree, which is why it needs no
new gate and no clippy. It carries its own controls: the function must be found, the arm count must be
the expected one, and the text scanned must exclude the test module. A catch-all written in either
match then fails **by name**, which is what R17 claimed the compiler did. The implementer recommended
this and built neither it nor the alternative, correctly, because choosing between a check and a
review obligation is not theirs to choose.

**R18.** The report's permitting line says **what was actually checked** and no more. *"nothing here
to keep"* reads as *the disk is empty*; what was established is that no mirror is usable, none claims
a foreign layout, and this reader's log head is empty — from which it follows that **this boot can
recover nothing**, not that nothing is there. The line that justifies destroying data is the one
sentence in this system that must not overstate.

### Accepted with no change

* **R16's error arm is `sys_exit(1)`**, preceded by a line naming the cause. Correct: there is no
  sleep or suspend to fall back on, and in that arm the exit genuinely *is* unclean, so the kernel's
  `TEST:M7:FAIL (init did not exit cleanly)` is true of it. D11's *"no `TEST:M7` line"* describes the
  refusal that works, and `store-refused`'s `expect_absent` makes the pathological case **fail the
  tier** rather than pass quietly. Extracting `halt` as a function over a closure is what made R16
  testable at all.
* **`store-refused` carrying D11's signature in `expect_absent`** — the right field, already in the
  tree, and not the `forbidden_markers` E-111 refused.
* **`§3.8` of the operator recovery guide.** No change to RFC-v0.15-004 is needed and none should be
  made: that RFC's triage block lists the sections it specified, and a guide that grows a section does
  not falsify it. *"The last line of the log is not the verdict"* is the sentence D11 asked for.
* **The four dated notes added to records that are mine** (`v1-limitations.md` rows 17 and 34, the
  0.35 store-coverage block, `v1.0-release-notes.md`). Each was false after stage 9 and each is now
  additive, dated and headline-preserving. Kept as written.
* **`fjell-store-format` as a dependency of `fjell-tools`, and the two service libraries as
  dev-dependencies.** The staging writes the store's own format and reads it back through its own
  policy; the test that holds a profile's markers to what the boot prints needs both ends. It is the
  one place they meet.

**Corrected 2026-12-04, at the round-3 review.** This paragraph first read *"keeps 9–50 give
`BadCrc`"* and *"two of the fifty-one truncations"*. The probe I measured it with built the superblock
with `StoreSuperblock::new(1).encode()` and **never called `seal()`**, so its checksum field was never
computed and even the whole block failed the CRC — which moved the top of the range by one and
invented a fifty-first cut. The implementer caught it. Re-measured with `seal()`: the figures above.
**The ruling does not move**: the version check precedes the CRC check, so keeps 7–8 are
`BadVersion(0)` either way, and the two cuts that change are the same two.

### When E-153 closes

With R17 and R18. Its entry carries this second instance, so the register records both halves of one
rule rather than closing on the half that was found first.

**Superseded 2026-12-04, at the round-5 review: with R17, R18 *and R19*.** R17 as written was the
claim R19 replaces, so closing on R17 alone would have closed this entry on a sentence the
implementer had already measured false. The condition is the check, not the wording.

## Requirements met — closed 2026-12-04, at the round-5 review

Every requirement of this RFC and of both amendments is met in the tree, and **E-149**, **E-150** and
**E-153** are **CLOSED** in `rfcs/ERRATA.md`, each with the measurement that closed it. The record of
what was verified, round by round, is the handoff; what a reader should expect of the shipped system
is `v1-limitations.md` rows 34 and 35, rewritten to the three bounds that remain: nothing but the boot
writes a record, a node that cannot read its store does not boot and the image carries no authority to
clear it, and only a formatting boot proves the block path.

**What this RFC does not claim.** The status line above still reads **Accepted**; it moves to
*Implemented* at the cut, by `cargo xtask rfc promote`, which is also where the release record,
`v1-readiness.md`'s next re-taking and the CHANGELOG entry are written — each from instruments re-run
at that commit rather than from this review's figures.

---

## Amendment 3 — 2026-12-23, RFC-0.56-006 stage 1: 1 evidence citation moved to a promoted log

*Appended and dated. Nothing above is rewritten. This amendment changes exactly one line of this
document — the `**Evidence:**` field — and records what that line read before.*

**A3-1. What changed.** 1 citation, from `marker:<profile>:<line>` to
`evidence:RFC-0.54-001/<profile>:<line>`. **The cited text is byte-identical in every case**; only the file a
reader opens has changed, so what this RFC claimed at its release is unaltered.

| Profile | Cited line, unchanged | Promoted from run |
|---|---|---|
| `store` | `NEG:STORE:VALID_PREFIX_RECOVERED:PASS` | `20261214-003519` |

**A3-2. Why.** **RFC-0.56-006 D1**: an `Implemented` RFC's evidence must not be rewritable by the
run it attests. A `marker:` citation resolves by exact full-line match against
`tests/qemu/artifacts/<profile>/expected-markers.txt` — a tracked **derived** artefact that
`test-all` rewrites in place — so any line that legitimately changes what the tier prints falsifies
the citation, and the only repair is to edit a released document. That is **E-170**, and it happened
once already to RFC-0.55-001. The repair is made once, here, so that it need not be made again.

**A3-3. The logs were promoted, not manufactured.** Each came from a run **already on disk**, at
commit `9975166` with `tree_dirty_at_run_time = false` and `instrumented = none`, committed by
`cargo xtask evidence promote` with its `.provenance.txt` naming the run, the commit, the emulator
and the toolchain. No run was produced in order to be cited — `tests/evidence/README.md` calls
re-manufacturing a lost log a forgery, and none of these was lost.
