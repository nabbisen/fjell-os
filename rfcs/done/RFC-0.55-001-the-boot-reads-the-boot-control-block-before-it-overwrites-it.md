# RFC-0.55-001: The boot reads the boot-control block before it overwrites it — and the most-verified function in the upgrade plane finally runs on a disk

**Status:** Implemented (0.55.0) — accepted 2026-12-05
**Milestone:** 0.55
**Ships in:** 0.55
**Evidence:** file:crates/formats/fjell-upgrade-format/src/lib.rs, file:crates/services/fjell-init/src/boot_control.rs, file:crates/services/fjell-bootctl/src/lib.rs, test:crates/services/fjell-init/src/boot_control/tests.rs::the_next_boot_reads_the_block_and_writes_nothing, test:crates/services/fjell-init/src/boot_control/tests.rs::what_a_block_holds_survives_the_boot, evidence:RFC-0.55-001/boot-control:M6: boot-control: selected mirror A (generation 3), evidence:RFC-0.55-001/boot-control-damaged:M6: boot-control: neither mirror was usable; new block written (generation 1), evidence:RFC-0.55-001/boot-control-only-a:M6: boot-control: only mirror A was usable; selected it (generation 7), evidence:RFC-0.55-001/boot-control-only-b:M6: boot-control: only mirror B was usable; selected it (generation 7), evidence:RFC-0.55-001/boot-control-stale:M6: boot-control: selected mirror B (generation 7), evidence:RFC-0.55-001/boot-control-unusable:M6: boot-control: NO usable mirror; nothing written
**Tracks.** Scope `.git-exclude/handoff/scope-0.55.md`, items 1-3, 5 and 6 (items 4, 7 and 8 are companion work, not this RFC). The owner authorised proceeding on 2026-12-05 and **accepted this RFC the same day**. Scope item 4 — the audit-persistence correction — landed with the filing of **E-156** before acceptance; items 7 (the ADR) and 8 (host-side read-only inspection) are **not yet ruled on** and are not this RFC's.
**Errata:** closes **E-157** — the boot-control write-before-read and its false marker, filed OPEN against this RFC — if its requirements are met. (D10 settles one other entry's disposition and the final section names one this RFC deliberately leaves standing; neither is claimed here.)
**Touches (proposed):** `crates/formats/fjell-upgrade-format/src/lib.rs` (a `decode`, and nothing else of the format); `crates/services/fjell-init/src/main.rs` (the boot-control block, lines 728-744); `crates/services/fjell-bootctl/src/main.rs` (where its block comes from, line 87); a boot-control module beside `fjell-init/src/store_boot.rs`; `tests/qemu/profiles/` (one new profile); `crates/fjell-tools/src/staged_disk.rs` (a boot-control case); `tools/fjell-consistency-check/src/errata_tracking.rs` (the population).
**Not in this RFC:** any authority to format a store, in the image or out of it; any audit payload in the boot-control region; a new on-disk region; any change to `LBA_LOG_START` or to `StoreSuperblock`; an implementation of RFC 041's audit persistence; any back-fill of a released record.

---

## What is true now

Measured at `73e3b1f`, the tip, after the 0.54.0 cut. **Seven of these were found while verifying a
different proposal and are what reordered the milestone**; they are marked.

| Fact | Measured |
|---|---|
| **The boot writes the boot-control block without reading it** *(found)* | `fjell-init/src/main.rs:730-744`: `BootControlBlock::new(1)`, `seal()`, `encode()`, then `storaged_write` to `LBA_BOOT_CTL_A_START` and to `LBA_BOOT_CTL_B_START`. **No read precedes either.** Every boot replaces whatever was there with a constant |
| **This is E-149's defect in the structure E-149 called the correct shape** *(found)* | `rfcs/ERRATA.md:10663` — *"The correct shape is already in the same function. Eight lines further down, the boot-control block *is* written to both `LBA_BOOT_CTL_A_START` and `LBA_BOOT_CTL_B_START`, and prints `M6: boot-control mirror valid`. The remedy for the store is a copy of its neighbour, not a design."* Correct about the two mirrors; the neighbour had the same read gap, and 0.54 copied the mirroring and not the lack |
| **There is no way to read a boot-control block back** *(found)* | `fn decode` appears **0 times** in `crates/formats/fjell-upgrade-format/src/lib.rs`. `encode`, `seal` and `is_valid` exist. The crate says so itself at `:47-48` — *"Nothing reads a boot-control block back from disk (RFC-0.33-001 §A), so no data is migrated"* |
| **The mirror selection is verified and called by nothing** *(found)* | `select_bcb_mirror` (RFC 023) has a conformance test (`fjell-upgrade-format/tests/mirror_conformance.rs`), property tests and a Verus lemma check (`fjell-proptest/tests/verus_lemma_properties.rs:133-165`). Callers outside its own crate: **tests, and `callsite_audit`'s prose. No service.** It has never been given a byte that came off a disk |
| **`init` and `bootctl` hold two blocks that never meet** *(found)* | `bootctl/src/main.rs:87` constructs `BootControlBlock::new(INITIAL_GENERATION)` **in memory**, and `bootctl` holds no storaged capability; `init` writes a separately constructed one to disk and no one reads it. Two objects, one fact |
| **So a try is never consumed across boots** *(found)* | `bootctl`'s own comment: *"Every boot is a trial of the active slot: it consumes a try until the health report confirms it."* The counter is rebuilt from `INITIAL_GENERATION` on every boot. `v1-limitations.md`'s A/B row already records *"nothing durable"*; this is the mechanism |
| **`M6: boot-control mirror valid` claims a validity nothing read** *(found)* | printed at `main.rs:744`, immediately after the two blind writes. **No profile asserts it** — `grep -rn 'boot-control mirror valid' tests/qemu/profiles/` is empty; it appears only in retained serial logs. This is `M6: store formatted or recovered` (D4) and `M6: block write ok` (D6) again, one milestone later |
| A format does not touch the boot-control region | `store_boot::format` writes `LBA_SUPERBLOCK_A` (65), `LBA_SUPERBLOCK_B` (129) and `LBA_LOG_START` (193) and nothing else. The region at 1..64 survives a format — which is **why this structure, and not a new one, is where a surviving record will eventually go** |
| The read this needs was built last milestone | `store_boot::read_sector` is LBA-generic over the `Storaged` trait and exists only because `storaged`'s `READ_CHUNK` began returning the sector's bytes at 0.54 (D5, R6). Before 0.54 a sector could not be read at all |
| No new region can be carved out of the store's span | `fjell-store-format/src/lib.rs:225` refuses a superblock whose `log_start_lba != LBA_LOG_START` (Amendment 2, D12), so moving the log makes every existing store `Unrecoverable`. And ADR-0007:23-27 assigns **all** of 65..128 to superblock A and 129..192 to B: those gaps are the superblocks' reserve, not free space |
| `errata-tracking`'s rule 2 has been dark since 0.42 | 13 consecutive records, 0.42.0 through 0.54.0, carry no `**Version:**` line, which `parse_record_milestone` (`errata_tracking.rs:102-114`) requires. The shipped set is empty, so `Tracking::Milestone(m)` never matches. **Controlled at the tip** — see *Reproduce* |

### What the last row hid, because it decides R12's shape

With the population restored on a scratch copy, the check finds exactly one thing:

```
E-152: tracking names milestone 0.54, which has already shipped, but status is "ACCEPTED (v1.0 limitation)" (not CLOSED)
```

A promise made for 0.54 that 0.54 did not keep, invisible for thirteen cuts. **The remedy is not to
add the field back.** A check whose population can be emptied by omitting an optional field passes on
evidence it supplies itself. The population must come from something that cannot go missing.

---

## The decisions this RFC asks for

**D1 — 0.55 begins at the boot-control block, not at a new durable record. DECIDED BY THE OWNER, 2026-12-05.**
The architect put the reordering below to the owner with the evidence for it; the owner accepted this RFC
in those terms. It is recorded here as settled, and **the implementer does not revisit it.**
The architect proposed beginning with *a durable record of consequential events outside the state
store*, on the finding that the record of a store's destruction cannot live in the store being
destroyed. **That finding stands and this RFC does not touch it.** What changed is where it leads: the
only structure that survives a format is overwritten with a constant on every boot and cannot be read
back at all, so a record placed there today is erased by the next boot. The sink is built by making
the structure durable first. This is also the smaller claim, **which is not the reason** — the reason
is that nothing placed in a structure that does not read itself can be relied on, and the defect is
live today whatever the end state turns out to be.

**D2 — The block on disk and the block `bootctl` decides with are the same block.** Not two. Today
`init` writes one and `bootctl` reasons about another, and the A/B plane's whole purpose — carrying a
decision across a reboot — is defeated by that alone, independently of the missing read.

**D3 — `decode` is written the way `StoreSuperblock::decode` was, and inherits Amendment 2's rule.**
Named fields, little-endian, exactly `BCB_BYTES`, no padding read, magic and CRC verified — and **a
version or a slot-state byte this reader does not define is not "nothing"**: it is a block this reader
must not act on. RFC-0.54-001 Amendment 2 settled that question for the superblock after three rounds
of review; it is applied here, not re-derived.

**D4 — The permission to create a fresh block is the selection's own verdict.** `select_bcb_mirror`
already returns `NoneValid`; that value, and nothing else, permits writing a new block. It is carried
by an unforgeable token constructed only from the selection, on `FormatPermit`'s pattern
(RFC-0.54-001 D2). **No blankness test exists at the call site** — two computations of one decision is
how E-146's family starts, and the store's version of this question is settled.

**D5 — `select_bcb_mirror` is called, never re-implemented.** BCB-CALLSITE-001 has forbidden a second
mirror selection since RFC 023 and has had nothing to protect. This is its first real caller.

**D6 — The marker names the outcome, and a profile asserts it.** `M6: boot-control mirror valid`
becomes text that **differs per outcome**, so a boot that created a block cannot satisfy an assertion
that it selected one. Nothing prints *valid* unless a decode and a CRC said so. An unasserted marker
is what let the old text survive; the new ones are asserted.

**D7 — Nothing is added to the on-disk layout.** No new region, no move of `LBA_LOG_START`, no second
structure in the boot-control region. ADR-0007 defers a partition table to *"M8+ when a signed layout
manifest is introduced"*, and that is still the right home for a new region. This RFC makes the
existing one work.

**D8 — The destruction record is not in this RFC, and is named so it is declined once.** Nor is any
authority to format a store, in the image or out of it; nor a signed authorisation; nor an attested
recovery slot. Those are steps 2-5 of the end state in the scope document, and each needs the one
before it. ***Recorded 2026-12-05 as [ADR-0.55-001](../../docs/src/adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md).**
The ADR holds the eight refused shortcuts with a reason each, and names this RFC as prerequisite 1 of
the four that would lift the absence. The handoff's §4 prohibitions now rest on a decision record
rather than on a handoff that closes with this line.*

**D9 — `errata-tracking` derives its own population from the record filenames.** `releases/0.54.0.md`
names its own version; a directory listing cannot be emptied by an omission inside a file. A
`**Version:**` line that **disagrees** with its filename is a failure, so the field keeps its meaning
where it exists. **No released record is back-filled** — that is the same rule that forbids moving a
tag, and E-155 is the entry that explains why a record's figures are left as published. `repo-scope`
is the precedent: it *"derives its own population, fails on an unclassified walker"*.

**D10 — E-152 is settled in this milestone**, because D9 turns it red. Either the remedy lands — decide
on the tag's commit, so the same commit is *nothing to do* and a different commit keeps the refusal —
or its tracking stops naming a milestone that has shipped. **Which of those is the owner's call and is
still open at acceptance**, and the architect recommends the remedy: the measured race window is about a
minute wide, and a completed release that reports as a failure is an instrument lying about an outcome,
which is this milestone's subject. **The implementer does not choose this one** — R13 is blocked on the
ruling and nothing else in the RFC depends on it.

---

## Requirements

**R1.** `BootControlBlock::decode` exists, reads exactly `BCB_BYTES` of named little-endian fields,
verifies the magic and the CRC over the same serialisation `write_covered` defines, and **refuses** a
`version` it does not implement and any `SlotState` or `SlotId` byte it does not define (D3).

**R2.** `decode(encode(b))` returns `b` for every block the writer can produce, and a single flipped
bit anywhere in the covered span is refused. Property-tested beside the existing BCB lemmas.

**R3.** The boot reads **LBA 1 and LBA 33** through the existing read path before it writes anything in
the boot-control region.

**R4.** Both decoded mirrors are handed to `select_bcb_mirror` and its result decides. No second
selection exists anywhere; `BCB-CALLSITE-001` still passes (D5).

**R5.** A fresh block is written **only** when the selection is `NoneValid`, through a token
constructible from that selection alone. No blankness test at the call site (D4).

**R6.** On any other selection the boot **writes nothing of the boot-control region's**. A slot's
generation, confirmation and remaining tries **survive a reboot** and are the values the next boot
reasons about.

**R7.** `bootctl` reasons about the selected block, not one it constructed (D2). `init` and `bootctl`
do not each build a `BootControlBlock::new(…)`.

**R8.** The marker text distinguishes every outcome — created-because-nothing-valid, selected A,
selected B, selected the only valid mirror — and a profile asserts each one it can reach. No text says
*valid* after a write (D6).

**R9.** A **two-boot** profile asserts survival: boot 1 establishes the block, boot 2 selects it and
reports the **same generation**. `expect_boots`, `boot_banner` and `per_boot_markers` already express
this; `store.toml` at 0.54 and `reboot-again.toml` are the precedents.

**R10.** `staged_disk` gains boot-control cases and stages them host-side under its existing discipline
— *the staging is proved before the boot*, read back through the same selection and refused unless the
outcome matches the declared case. At least: one corrupt mirror, both corrupt, and a stale generation
on one mirror.

**R11.** `abi-snapshot` moves **only** by the addition of `decode`. No field of `BootControlBlock`,
`SlotInfo`, `SlotState` or `SlotId` changes. The diff is reviewed, not asserted to be empty.

**R12.** `errata-tracking` derives its shipped set from the record filenames under `releases/`; a
`**Version:**` line disagreeing with its own filename fails; and the check **fails on an empty
population** rather than passing with nothing to compare (D9).

**R13.** E-152's register row is settled, with whichever disposition the owner rules (D10), and the
check is green on the decision rather than on the absence of one. ***Discharged 2026-12-05 — moved, not
dropped.** The owner ruled the same day this RFC was accepted, and the work is **item A of
RFC-0.55-002**, whose A-D1/A-D2 record the ruling and whose A-R1-A-R6 are the requirements. E-152's
tracking now names that RFC rather than the shipped milestone `0.54`, so **D9's restored population has
a decision to be green on**. **This RFC's implementer no longer holds R13** and is not choosing between
the two dispositions; the superseding remedy, with the measured reason the filed one was wrong, is in
E-152's body as a dated event.*

---

## Negative cases — what the implementer will show

Each is a **named RED**, not an absence. A compile error is an invalid result, not a red one, and a
GREEN row is information.

1. **Remove the read** (R3) → boot 2 emits the created-because-nothing-valid marker and the
   same-generation assertion fails. This is the defect the milestone exists for; it must be visible.
2. **Replace `select_bcb_mirror` with a comparison written at the call site** → `BCB-CALLSITE-001`
   WARNs **and** a named test fails. One of the two is not enough: a WARN is not a gate.
3. **Make the creation token constructible outside `NoneValid`** → a named RED, so D4's guard cannot
   be bypassed the way a blankness test would have allowed.
4. **Flip one bit in mirror A on a staged disk** → the boot must select **B** and say so by name. A
   marker that only says *a mirror was selected* cannot distinguish this from case 5 and does not
   satisfy R8.
5. **Flip one bit in both mirrors** → `NoneValid`, a fresh block, and the same-generation assertion
   **must fail**. This is the **control for case 1**: with nothing valid, creating a block is correct,
   so a profile that passes case 1 by always creating is proved not to.
6. **Accept a `version` the reader does not implement** → a named RED (D3, Amendment 2's rule).
7. **Drop the filename-versus-`**Version:**` agreement check** → a named RED.
8. **Empty the record population** → `errata-tracking` must FAIL. The dark gate passed with zero
   records; the repaired one must not.

**The profile is not done until a damaged boot-control region makes a named marker absent.** A
boot-control tier that passes because every run starts from a block this boot just wrote is row 17's
defect wearing this milestone's name.

---

## What this RFC does not do, and why

- **It does not give anything the authority to format a store.** Not the image, not a host tool, not a
  signed grant. That authority needs a durable account of its use, an authorisation that cannot be
  replayed, and somewhere to hold it that is not the image that failed — in that order (scope
  document, *The end state*). Building any of it before a structure that reads itself would be the
  second storey first.
- **It does not put an audit payload in the boot-control region.** The region survives a format, which
  makes it the eventual candidate; it is not a candidate while it cannot be read.
- **It does not implement RFC 041's audit persistence.** `AuditPersistRecord` and `AuditLogHeader` have
  existed since v0.2 with zero producers and zero consumers. Correcting the documents that call them
  *as-built* is companion work in this milestone (scope item 4); wiring them is not, and when it
  happens `dropped_at_open` is the field that must not be dropped.
- **It does not add a region or move the store's layout** (D7), and **does not back-fill a released
  record** (D9).
- **It does not narrow `init`'s slot-0 grant**, touch `StoreSuperblock`, or revisit any of
  RFC-0.54-001's rulings.

---

## Reproduce

Every figure above, in the order it is claimed. Run from the repository root.

```sh
# the boot writes the boot-control block without reading it
sed -n '728,745p' crates/services/fjell-init/src/main.rs

# there is no decode (expect 0), and the crate says so
/usr/bin/grep -c 'fn decode' crates/formats/fjell-upgrade-format/src/lib.rs
sed -n '46,50p' crates/formats/fjell-upgrade-format/src/lib.rs

# the verified selection has no caller in any service
/usr/bin/grep -rn 'select_bcb_mirror' --include='*.rs' crates/ tools/ \
  | grep -v 'fjell-upgrade-format/src/lib.rs'

# two blocks that never meet: bootctl builds its own, in memory
sed -n '85,92p' crates/services/fjell-bootctl/src/main.rs

# nothing asserts the marker (expect no output)
/usr/bin/grep -rn 'boot-control mirror valid' tests/qemu/profiles/

# a format does not touch 1..64
sed -n '164,202p' crates/services/fjell-init/src/store_boot.rs

# the store's layout is pinned by its reader, and ADR-0007 owns the gaps
sed -n '225p' crates/formats/fjell-store-format/src/lib.rs
sed -n '20,30p' docs/src/adr/0007-append-only-state-store.md

# thirteen records carry no Version field
for f in releases/*.md; do \
  /usr/bin/grep -q '^\*\*Version:\*\*' "$f" || echo "MISS $f"; done
```

**The dark gate, controlled.** On a copy, so no released record is touched:

```sh
REPO=$PWD
cargo build -p fjell-consistency-check
S=<scratchpad>/dark-gate-control
rm -rf "$S" && mkdir -p "$S" && cp -r rfcs releases "$S"/

# baseline: the population is empty, so rule 2 compares nothing
cd "$S" && "$REPO"/target/debug/fjell-consistency-check errata-tracking
#   → errata-tracking: PASS (154 entries checked)

# one line restores the population, on the copy only
sed -i '3i **Version:** `0.54.0`' releases/0.54.0.md
"$REPO"/target/debug/fjell-consistency-check errata-tracking
#   → errata-tracking: FAIL
#     E-152: tracking names milestone 0.54, which has already shipped,
#            but status is "ACCEPTED (v1.0 limitation)" (not CLOSED)
```

---

## Why this is the first piece, in long-run terms

The owner's instruction was to choose for the long run and not for the initial cost, against a bar of
*finally clean, safe and secure, and robust and sophisticated design*, with APIs and UX that cannot
mislead. Each item was put to one question:

> **Would this still be in the system at v1.0, unchanged — and would its presence be a decision we
> would defend, rather than inherit?**

Reading a structure before overwriting it, and a `decode` for a format that has an `encode`, are
permanently correct: there is no version of this system in which the A/B boot plane should rebuild its
state from a constant on every boot. Calling a function that has a conformance test, property tests
and a Verus lemma, instead of leaving it unwired, is not a cost at all — the verification is already
paid for and currently buys nothing. A marker that names the outcome is the UX half of the bar: *valid*
printed after a blind write is a line that misleads the one person who is reading it because something
has gone wrong.

The proposal this replaced contained a host-side `blank` command, and it **failed that question** —
fitting a blank disk already does the same thing, so it bought only convenience, and a convenience in
the recovery path is exactly the thing that becomes the permanent answer. It is withdrawn.

And the structural finding that started it is unchanged and is the reason the order matters: **the
record of a destruction cannot live in the thing being destroyed.** The region that survives a format
is at LBA 1..64. This RFC is what makes that region able to hold anything at all.

## Amendment 1 — 2026-12-05, at the round-1 review: R7's path, R11's withdrawal, R1's widening, and the two behaviours ruled

*Appended and dated. D1-D10 are unchanged. Four of this document's requirements were written against
mechanisms their author had not read; that is filed as **E-158**, and the implementer's repair of the
instrument that was supposed to guard D5 is filed as **E-159**. What follows is what each requirement now
says.*

**A1-1. R7 is met by option A, and R7 as written had no path.** `init` holds no capability on
`BOOTCTL_EP_OBJECT` and `bootctl` holds none on `storaged`, so the original requirement asked two parties
to converse through a channel neither could open. The ruling, on the implementer's analysis:

- `init` is granted **`CALL` on `BOOTCTL_EP_OBJECT`** at a named slot. This is an installed, reviewed
  shape: `neg-test` already holds exactly this capability at slot 18 (RFC-0.35-001 R7, `spawn.rs:760`).
  It grants `init` no new disk authority — it already holds the `storaged` endpoint.
- **What is sent is the outcome, not a block.** `bootctl` is told which mirror was selected and the
  selected block's fields, *or* that no mirror was usable. This is the load-bearing half: a message
  carrying only a block cannot say *there is nothing to reason about*.
- **`bootctl` refuses to serve until it has been told, and refuses the message from anyone but `init`.**
  It reads the sender identity `sys_ipc_recv_msg` returns — the thing `storaged` discards, which is
  **E-160** — and accepts the block only from `init`'s image id. "Before it serves" means before its
  first reply on its own endpoint, so no caller can see a block `bootctl` invented.
- **On *no usable mirror*, `bootctl` must refuse its A/B answers rather than fall back to
  `BootControlBlock::new(INITIAL_GENERATION)`.** Without this the line fixes a false console claim in
  `init` and leaves the same false claim one service to the right: a healthy A/B state, built from a
  constant, reported for a node whose on-disk block is unusable. That is E-157's defect, moved.

**A1-2. Write-back is not in this line, and is owed its own RFC.** Nothing here carries a consumed try or a
confirmation into the next boot's block; R6 forbids the write and no requirement grants anyone a later one.
**E-157's closure must say this plainly** rather than let *the boot reads the block* be read as *the A/B
state is now durable*. The question the implementer raised with it — what `generation` does on a write-back,
given that selection takes the higher and R9 asserts the same one — is **deferred to that RFC, deliberately
and for a stated reason**: deciding it now, without the write-back's shape in front of me, would be
deciding it from the shape I expect the tree to have, which is exactly E-158's cause.

**A1-3. Option B is refused, and is blocked rather than merely disfavoured.** Giving `bootctl` `CALL` on
`storaged` hands a service that takes input on an endpoint the authority to write **any** LBA, against
ADR-0.55-001's whole grain. Independently of that judgement, option B's *first effect* is to give
`storaged` a second client, and `storaged` keeps one staged-transfer session for all callers and discards
the sender (**E-160**): the second client can redirect the first's write in flight. Option B is therefore
not available until that is fixed, whoever likes its single-owner shape.

**A1-4. R11 is withdrawn.** It required `abi-snapshot` to move only by `decode`'s addition.
`STABLE_CRATES` does not hold `fjell-upgrade-format`, so the tool reads 635 items before and after and
**cannot** move for any change to these types: an implementation that rewrote every field would have
satisfied the requirement as written. What stands in its place, and is satisfied: the four types are shown
identical, the frozen schemas are untouched, and the added public items are listed by name — more than
`decode`, since the fault and selection types are public too. **No gate holds *no field changes* for these
types beyond the schema registry**; that is stated rather than papered over.

**A1-5. R1 is widened.** R1 range-checks `version`, `SlotState` and `SlotId` and leaves `confirmed`,
`tries_allowed` and `remaining_tries` as raw `u8`, so `decode` accepts a block bearing this version's
number that **no writer of this version could have produced**. `decode` must also refuse `confirmed`
outside {0, 1} and `remaining_tries` greater than `tries_allowed`. **The refusal is `BcbFault::Foreign`,
never `BcbFault::Damaged`** — `Damaged` means *nothing is here to keep*, which is what permits creating, so
classifying an internally impossible block as damaged would license overwriting it. The CRC proves the
bytes arrived intact; it does not prove the block is one this version wrote, which is the whole reason R1
made the other three fields into checks.

**A1-6. Ruling: no usable mirror writes nothing, says so, and the boot goes on.** The store's equivalent
halts, and the implementer was right not to copy an owner's ruling into a different structure. They are not
the same structure. The store's halt protects **data that would otherwise be destroyed**; here nothing is
destroyed either way, because the permit already refuses to write over a block it could not read or does
not implement — so a halt would buy no safety at all. What it would cost is the thing ADR-0.55-001 exists to
record: a node that halts on a structure governing *future* boots is a node needing physical attention,
which widens the one hole in the recovery guide. A node that continues, runs its service plane and says
plainly that its boot-control state is unusable is a node the fleet can still see. **Conditions:** the
saying-so is gated by its own profile (`boot-control-unusable`), and `bootctl` is told, per A1-1 — a boot
that goes on while `bootctl` invents a block is the one version of this ruling that is wrong.

**A1-7. Ruling: a mirror that could not be read forbids creating.** Confirmed, as D10 has it for the store.
A read that failed is not evidence of an empty sector. Built this way already: `Unreadable` and `Foreign`
both reach `Unusable`, and only `(Damaged, Damaged)` reaches `NoneValid`.

**A1-8. The handoff's §0.1(2) was wrong and is corrected in the implementation.** It prescribed `Option`s of
blocks. A bare `None` collapses *a damaged sector, which may be overwritten* into *a block of another
version, which may not* — the distinction Amendment 2 of RFC-0.54-001 exists to draw. `select_bcb_sectors`
taking the two sectors **as read**, with `decode` returning `Damaged(..)` or `Foreign(..)`, is the correct
shape and is what is built.

**A1-9. Stage order, and the six profiles.** Stages 2 and 4 in one commit is accepted and was the right
call: a stage-2 tip keeping the old marker would have printed *mirror valid* after selecting nothing —
shipping E-157's exact false claim at an intermediate commit. Stage 5 ahead of stage 3 is accepted; it
depends on nothing stage 3 provides. **All six new profiles are kept**, at about six minutes of emulation
per full suite: `boot-control-unusable` is the tier that gates A1-6, and dropping it would leave a ruling
of this amendment ungated, while `only-a` and `only-b` are a pair and mutation 4 is meaningful only against
both. The cost is real and is the owner's to overrule; the architect's recommendation is to pay it.

**A1-10. D5 is not yet gated, and the gap is named.** Mutation 2b — a **faithful** duplicate of the
selection, same behaviour, separate code — leaves every host test green and raises only
`BCB-CALLSITE-001`'s WARN. No behaviour test can see it, which is correct and not a test gap: the two
behave identically until `select_bcb_mirror` changes. **A WARN is not a gate**, so D5 rests on a person
reading output today. The answer is in the same file: `SYSCALL-CALLSITE-001`'s guard-owned allowlist, where
a match is a `[FAIL]` unless the `(file, function)` is named in the guard. That is a small, precedented
change and it is **not** this line's — it is added to RFC-0.55-002's items, so this line's remaining work
stays R7 and R1.

## Amendment 2 — 2026-12-05, at the round-2 review: the line is complete, and what it deliberately does not do

*Appended and dated. D1-D10 and Amendment 1 are unchanged. **E-157 and E-158 are closed by this round**;
**E-161** records a defect in shared framing infrastructure that this line's first message found.*

**A2-1. Stage 3 and R1's widening are accepted, verified at the tree.** The `CALL` grant is at
`INIT_BOOTCTL_CALL_SLOT` (11, unused before), `CALL` only, to `BOOTCTL_EP_OBJECT`, adding no disk authority.
`bootctl`'s `Owner` holds the block privately and `Owner::block()` is the only way to one; the service
constructs none. The sender is checked **first, before any state is touched**, which is the inverse of the
fault E-160 records — and it is checked against `sender_image`, which the kernel reads from its own task
table by the sender's index (`cap/syscall.rs:412-417`) and so cannot be forged by a caller; an unknown
index yields `0xFFFF`, which matches no image. R1's two new refusals are `Foreign`, through one closure
applied to both slots, placed **after** the CRC — so corruption remains `Damaged` and only a whole block is
ever judged impossible. That ordering was not specified and is correct.

**A2-2. `bootctl` staying rather than exiting when the block refuses the boot is right, and the reason is
now demonstrated rather than read.** The implementer flagged their justification as undemonstrated. It
holds, and the kernel states it: `sys_ipc_send` answering `SendResult::Queued` calls
`block(tasks, sched, cur_id)` (`cap/syscall.rs:694-697`), and the shared receive path's own comment reads
*"`sys_ipc_send` blocks its caller when it queues with no receiver waiting, so a receiver that does not
wake it strands it for good"* (`:710-713`). So an exited `bootctl` would not delay `service-manager`'s
health send — it would **strand `service-manager` permanently**, taking the service-management plane with
it. The change is therefore not merely defensible, it is required, and it is wider than this line: **a
service holding the only `RECV` on an endpoint others hold `SEND` on must not exit.** `bootctl`'s single
remaining `sys_exit` is on an explicit `BOOT_SHUTDOWN`, after replying, which is the correct shape. Whether
other endpoint-owning services honour that rule is **not** audited here and is named as work, not claimed.

**A2-3. A request arriving before the handover is refused and not held — accepted, and bound to
write-back.** The implementer is right that nothing structural orders them: `service-manager` is spawned at
`fjell-init/src/main.rs:627`, the disk is not reachable until `storaged` at `:685`, `bootctl` exists only
from `:722`, and the handover follows it — all in one linear `service_main`. **The handover cannot be moved
earlier**, so the reordering that would make the order structural is not available to this line; the order
holds because the health verdict follows the M8 services two hundred lines later, which is a timing fact
and not an invariant. A held request was considered and is refused: holding a health verdict and applying
it to a block that arrives afterwards gives `bootctl` state across callers — the shape E-160 punishes — and
a verdict about a boot whose block it did not have. **The reason it is not yet a safety defect is A1-2:**
nothing writes the block back, so a lost health report costs nothing durable. It becomes a real defect the
moment write-back lands, so it is a **named prerequisite of the write-back RFC**: that RFC must say how a
verdict arriving before the handover is not lost, and may not assume this ordering.

**A2-4. The source test for *constructs no block* is a tripwire, not a proof, and must say so.** Mutation
S4b — a fallback spelled `<BootControlBlock>::new(1)` — passes every host test and is caught only by the
`boot-control-unusable` tier. That is not a hole to plug by adding a fourth string: any text match can be
spelled around, which is the `str::contains` weakness RFC-v0.22-001 already named for `callsite_audit`.
**The boot tier is the instrument of record for this property.** The source test keeps its place — it is
cheap, it has a positive control, and it catches the obvious spelling — and its doc comment must state that
it is defeatable and name the tier that is not, on the same *declared, not hidden* standard `service-table`
is held to. Reporting that GREEN was the right call and is the kind of result worth more than another RED.

**A2-5. The standing WARN is a defect in its own right, and item C's schedule changes.**
`BCB-CALLSITE-001` now WARNs on `crates/services/fjell-bootctl/src/lib.rs`, correctly by its pattern and
wrongly by its rule: the file's only `.generation` is at `:190`, inside the `writeln!` that reports what
`bootctl` decided with, and **the file contains no generation comparison at all**. So the project now ships
a gate that prints an expected warning on every run while `callsite-audit` exits PASS and Gate 11 reports
green. **An expected WARN trains a reader to ignore the next one**, which fails the bar about output a
person cannot misread, and it is worse than having no check. The pattern is not to be narrowed — telling
*reads the generation to report it* from *reads it to decide* in text is exactly what cannot be done
reliably. **RFC-0.55-002 item C is therefore recommended to the owner as required before the 0.55 cut**,
with `(crates/services/fjell-bootctl/src/lib.rs, take)` as its first allowlist entry and that reason
recorded beside it. Scheduling is the owner's; the architect's recommendation is that a green gate printing
a warning nobody is meant to act on should not be cut into a release.

**A2-6. One correction to Round 2 of the handoff.** It asked for *"the two stage-3 mutations above"* and
described one. The implementer reported the discrepancy rather than guessing at the second; b1, b2, b3, S1
and S2-S6 are more than the section asked for, and the fallback and sender-check mutations are the two that
matter. The handoff text is corrected.

**A2-7. What remains open on 0.55-001: nothing.** Stages 1-5, R1-R12 as amended, and R13 discharged to
RFC-0.55-002. The line's limits are recorded, not left to be rediscovered: write-back and its ordering
prerequisite (A1-2, A2-3), the ungated faithful duplicate (A1-10, item C), the un-audited exit rule
(A2-2), and `storaged`'s session (E-160). **`init` is still the only sender any tier exercises**, while
`neg-test` holds a `CALL` on `bootctl` and could send a handover; the host test `only_init_is_believed`
holds the refusal and no boot tier does. That is a gap in tier coverage, named here, and small enough to
belong to whoever next touches `neg-test` rather than to this line.

---

## Amendment 3 — 2026-12-08, at the RFC-0.55-003 review: one cited marker moved, and this is why

*Appended and dated. D1-D10 and Amendments 1-2 are unchanged. No claim of this RFC is withdrawn or
widened, and no prose about what 0.55.0 did is altered.*

**A3-1. The `boot-control` marker this RFC cites reads `(generation 3)` from 0.56, and read
`(generation 1)` when this RFC shipped.** The `**Evidence:**` field's
`marker:boot-control:M6: boot-control: selected mirror A (generation ...)` was updated from `1` to `3` in
the review of **RFC-0.55-003**, which makes `bootctl` write the block back on every boot (a try consumed
at the handover, then its confirmation). The `boot-control` tier's second boot therefore selects mirror A
at generation 3, and `(generation 1)` is no longer a line of
`tests/qemu/artifacts/boot-control/expected-markers.txt`. `consistency-check`'s `rfc-evidence` subcheck
read the stale citation as a failure, correctly, from commit `e35d67a`.

**A3-2. What the citation evidences is unchanged.** The claim is that the boot *reads* the block before it
overwrites it; the marker evidences that the second boot **selected** an existing mirror instead of
writing a new block. That is as true at generation 3 as at generation 1 — the number is a count of
write-backs, not part of the property. Only the pointer moved. The implementer who hit the failure
declined to edit a released RFC's evidence and escalated it, which was right: this amendment, not a
silent substitution, is the record of the change.

**A3-3. The brittleness is not repaired by this amendment, and is filed as E-170.** A `marker:` citation
must match a line of a tracked, re-recordable artefact exactly, so any later line that re-records a tier's
expected markers invalidates every citation naming a changed line. `rfc-evidence` resolves **46** marker
citations across the RFCs it evidences (its own count, `cargo xtask consistency-check rfc-evidence`), and
each is exposed to this. A future line that changes how many write-backs a boot performs will move this
citation again. The class, and the remedy, belong to **E-170** and to RFC-0.56-002's subject matter, not
here.

---

## Amendment 4 — 2026-12-12, at the RFC-0.56-002 review: the moved citation now names a log that cannot move

*Appended and dated. D1-D10 and Amendments 1-3 are unchanged. No claim of this RFC is withdrawn or
widened, and no prose about what 0.55.0 did is altered.*

**A4-1. What changed in the header.** One citation, the one Amendment 3 moved:

| | |
|---|---|
| was | `marker:boot-control:M6: boot-control: selected mirror A (generation 3)` |
| now | `evidence:RFC-0.55-001/boot-control:M6: boot-control: selected mirror A (generation 3)` |

The line of text cited is **identical**. What changed is the file it resolves against:
`tests/qemu/artifacts/boot-control/expected-markers.txt`, which the next `test-all` rewrites, has become
`tests/evidence/RFC-0.55-001/boot-control.log`, a serial log committed by `cargo xtask evidence promote`
with `boot-control.provenance.txt` beside it naming the run, the commit (`bfa77df`), the emulator, the
toolchain and `tree_dirty_at_run_time = false`.

**A4-2. Why, in one sentence.** Amendment 3 moved this citation because the project's own later work
falsified it; a citation that a later line can falsify by changing a file it does not read is not
provenance, and **RFC-0.56-002 D6** is the rule that removes the class rather than the instance.

**A4-3. The five sister citations are deliberately untouched.** `boot-control-damaged`,
`boot-control-only-a`, `boot-control-only-b`, `boot-control-stale` and `boot-control-unusable` still cite
the live `expected-markers.txt`. They resolve, nothing has falsified them, and D6 explicitly leaves
`Accepted`-RFC marker citations alone. The historical sweep is **E-170**'s and is not RFC-0.56-002's.

**A4-4. The distinction was demonstrated, not asserted.** At the review the live `boot-control`
`expected-markers.txt` M6 line was rewritten to `(generation 4)`: `rfc-evidence` **PASSed**, this
citation resolving against the promoted bytes. The same line, with this one citation reverted to the
`marker:` kind, gave `rfc-evidence: FAIL` naming the line and the live file. Both files were restored
byte-identical.

---

## Amendment 5 — 2026-12-23, completing RFC-0.56-002 D6: the five sister citations moved, and A4-3's reason for leaving them was wrong

*Appended and dated. Nothing above is rewritten. This amendment changes one line of the header — the
`**Evidence:**` field — and records what it read before, as Amendment 3 did for the citation it moved.*

**A5-1. What changed in the header.** Five citations, from the live marker file to a promoted log. The cited
**lines are byte-identical**; only the file a reader opens has changed:

| Profile | Cited line, unchanged | Was | Is |
|---|---|---|---|
| `boot-control-damaged` | `M6: boot-control: neither mirror was usable; new block written (generation 1)` | `marker:` | `evidence:RFC-0.55-001/…` |
| `boot-control-only-a` | `M6: boot-control: only mirror A was usable; selected it (generation 7)` | `marker:` | `evidence:RFC-0.55-001/…` |
| `boot-control-only-b` | `M6: boot-control: only mirror B was usable; selected it (generation 7)` | `marker:` | `evidence:RFC-0.55-001/…` |
| `boot-control-stale` | `M6: boot-control: selected mirror B (generation 7)` | `marker:` | `evidence:RFC-0.55-001/…` |
| `boot-control-unusable` | `M6: boot-control: NO usable mirror; nothing written` | `marker:` | `evidence:RFC-0.55-001/…` |

So **what this RFC claimed at 0.55.0 is unaltered.** No generation, no wording and no claim moved; a reader
checking what was shown at 0.55.0 reads the same five lines. What changed is that they are now read from
bytes committed with provenance instead of from a file `test-all` rewrites.

**A5-2. A4-3's stated reason does not hold, and is corrected here.** Amendment 4 left these five untouched on
the ground that *"D6 explicitly leaves `Accepted`-RFC marker citations alone"*. **This RFC is
`Implemented (0.55.0)`, not `Accepted`** — so that clause never covered them. D6's rule is written for *"an
RFC that is or becomes `Implemented`"*, and D6 says in as many words that it *"does repoint RFC-0.55-001's
and RFC-0.55-003's boot-control citations, because those are the two this milestone's own work falsified and
mitigated."* The five were in D6's scope from the day it was accepted and were missed. A4-3's other
sentence — that the historical sweep is **E-170**'s and not RFC-0.56-002's — stands and is untouched; it is
about *other* RFCs' citations, not this one's.

**A5-3. The logs were promoted, not manufactured.** Each came from a run already on disk, at commit
`9975166`, with `tree_dirty_at_run_time = false` and `instrumented = none`: run ids `20261214-000820`
(damaged), `-001120` (only-a), `-001220` (only-b), `-001320` (stale), `-001420` (unusable). No run was
produced for the purpose of being cited — `tests/evidence/README.md` D4 calls re-manufacturing a lost log a
forgery, and nothing here was lost. Each cited line was verified present as an exact full line of its
promoted log before the citation moved. `rfc-evidence` PASS; by kind `marker:` 45 → 40, `evidence:` 4 → 9.

**A5-5. The move was demonstrated, not asserted** — the control Amendment 4 ran, on one of these five. The
live `boot-control-stale` `expected-markers.txt` M6 line was rewritten to `(generation 99)`:
`rfc-evidence` **PASSed**, the citation resolving against the promoted bytes. With the file still mutated and
that one citation alone reverted to the `marker:` kind, `rfc-evidence` **FAILed**, naming the citation and
the live file. Both files were then restored byte-identically (`git diff` empty).

**A5-4. What this does not do.** It does not close **E-170**. Measured the same day, **14 `Implemented` RFCs
still carry 33 `marker:` citations** resolving against the live `expected-markers.txt`, and `rfc-evidence`
passes on all of them because the marker arm consults no status — so D6's rule is enforced by nothing. This
RFC's own header is now clean; the class is not. That is recorded in E-170 and is the owner's to scope.
