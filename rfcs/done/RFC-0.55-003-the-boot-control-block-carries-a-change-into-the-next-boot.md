# RFC-0.55-003: The boot-control block carries a change into the next boot, and the sector a service may write is decided by the disk's owner

**Status:** Implemented-with-Errata (0.56.0) — accepted 2026-12-05; re-marked 2026-12-27: D7 argues that mirror A then mirror B is always recoverable, and two interrupted writes in a row can destroy both copies (**E-175**); and its write-back overwrites a copy it does not understand, which RFC-0.55-001 forbids (**E-176**). And a rollback resets the machine even when it could not be recorded (**E-177**). All three tracked by RFC-0.57-005
**Milestone:** **0.56, its first line — DECIDED BY THE OWNER, 2026-12-05.** Written in the 0.55 line and
deliberately not in the 0.55 cut — so this RFC is **not promoted at the 0.55 cut**, though its filename
matches that milestone's number (E-163). **D1-D9 were accepted as written by the owner on 2026-12-05**, the
same day the scheduling was ruled; line 3 carries the date in the mechanical form the cut tool reads.
**Ships in:** 0.56
**Author:** architect
**Errata:** closes nothing on its own. **E-160** is not a prerequisite of this line, it is its foundation (D2).
**Evidence:** file:crates/services/fjell-storaged/src/lib.rs, file:crates/services/fjell-bootctl/src/write_back.rs, file:crates/fjell-tools/src/staged_disk.rs, test:crates/services/fjell-storaged/src/lib.rs::a_second_clients_begin_does_not_redirect_the_first_clients_write, test:crates/services/fjell-storaged/src/lib.rs::bootctl_may_write_lba_1_and_33_and_no_other, test:crates/services/fjell-storaged/src/lib.rs::the_policy_table_is_read_at_one_place, test:crates/services/fjell-bootctl/src/tests_write_back.rs::a_write_back_writes_the_other_mirror_first_and_then_the_newest_at_the_next_generation, test:crates/services/fjell-bootctl/src/tests_write_back.rs::an_interruption_between_the_mirrors_is_resolved_to_the_completed_one, test:crates/services/fjell-bootctl/src/tests_health.rs::a_verdict_before_the_handover_is_held_and_then_applied, test:crates/services/fjell-bootctl/src/tests_health.rs::a_rollback_is_written_as_the_rolled_back_block, test:crates/services/fjell-bootctl/src/tests_health.rs::a_restart_report_is_answered_recorded_or_refused, evidence:RFC-0.55-003/boot-control-interrupted-during:boot-control: mirror A: checksum mismatch, evidence:RFC-0.55-003/boot-control-interrupted-during:M6: boot-control: only mirror B was usable; selected it (generation 9), evidence:RFC-0.55-003/boot-control-interrupted-between:M6: boot-control: selected mirror A (generation 8)
**Evidence note (E-170).** The three marker citations are chosen to resist the failure that falsified
RFC-0.55-001's: each names a generation the **staged disk** fixes (8 and 9) or no generation at all, so it
moves only if the staged case changes, not when a later line changes how many times a boot writes back. The
write-back lines of the same tiers (`generation 9`, `10`, `11`) are deliberately **not** cited for that
reason. This is a mitigation, not the remedy E-170 is open for.

RFC-0.55-001 made the boot-control region survive a boot. It deliberately did not make it carry a change
(its A1-2). This RFC is the other half: a try consumed, a confirmation, a rollback decision reaching the
next boot's block — and the confinement that makes writing it safe.

## What is true now, measured

Every statement here was read at the file before this document was written, because the last two lines of
this milestone each shipped requirements written from the shape their author expected (**E-158**,
**E-162**).

1. **`init` does not survive the boot.** `service_main` ends `sys_exit(0)`
   (`crates/services/fjell-init/src/main.rs`, final line). So the only task that holds the `storaged`
   endpoint today is gone before the first health verdict is sent. **Any design in which `init` persists a
   later change is impossible**, including the sketch this RFC was deferred from (RFC-0.55-001 A1-2's
   option C said *"`bootctl` asks a holder of the disk"*, and the holder it meant has exited).
2. **`storaged` applies no authorisation to any sector.** `WRITE_BEGIN` takes an LBA into `self.lba`
   (`fjell-storaged/src/lib.rs:67`) and `WRITE_COMMIT` calls `dev.write_sector(self.lba, &self.buf)`
   (`:83`). **Any holder of its endpoint writes any sector on the device.**
3. **`storaged` keeps one `Session` for every caller and discards the sender** (**E-160**): one
   `Session::new()` outside the loop (`main.rs:627`), and `recv_call` binds the sender to `_sender`
   (`:436-443`).
4. **The kernel already attests the sender's image to userspace, and does not deliver the badge.**
   `tf.gpr[16] = sender_tid | (sender_image_id << 16)` (`cap/syscall.rs:650`), read from the kernel's own
   task table by the sender's index (`:412-417`), returned as `sys_ipc_recv_msg`'s sixth value. Every badge
   granted at bootstrap is `0`, and `sender_badge` reaches no userspace register. **So an image-keyed
   policy needs no new kernel machinery and a badge-keyed one does.**
5. **The health verdict is one-way, discarded and latched.** `service-manager` sends it
   `let _ = sys_ipc_send(BOOTCTL_HEALTH_SEND_SLOT, tags::BOOT_HEALTH_FAILED)`
   (`fjell-service-manager/src/main.rs:164`), its capability is `SEND` only (`spawn.rs:446`), and one
   verdict is sent and latched. **It cannot learn that `bootctl` refused it, and never retries.**
6. **`bootctl` holds nothing on `storaged`.** `ImageId::BOOTCTL` occurs twice in all of `spawn.rs`: its own
   endpoint (`:356`) and a `Reboot` capability (`:593`).
7. **R9's two-boot tier asserts the generation does not change.** `boot-control`'s expected markers carry
   `selected mirror A (generation 1)` for boot 2 against boot 1's `new block written (generation 1)`.
8. **Selection resolves a disagreement by taking the higher generation**
   (`fjell-upgrade-format/src/lib.rs:472`), and `BothValidSameGeneration` is a distinct outcome.

## What this unblocks, and why it is now three things rather than one

* **RFC-0.55-001 A2-3.** A health verdict arriving before `init`'s handover is refused and lost. Today that
  costs nothing durable, *because* nothing writes back. The moment this line lands it becomes a healthy
  node whose try is never confirmed — a silent rollback.
* **ADR-0.55-001 prerequisite 2.** *A record of a consequential event* in a structure outside the store's
  span. Prerequisite 1 was met at 0.55; 2 cannot begin while nothing can write there.
* **RFC-0.55-002 B-D1.** A node booted fifty times reports the counts of one booted once, so the
  read-only inspector cannot answer the question it exists for.

## The decisions

**D1 — The sector a service may write is decided by the disk's owner, keyed on the kernel-attested image
id.** `storaged` reads the sender it currently discards and enforces which LBAs each image may write:
`bootctl` may write **LBA 1 and LBA 33 and nothing else**. Three reasons, in order. The authority to write
*any* LBA is exactly what ADR-0.55-001 refuses to hand a service that takes input on an endpoint. The
enforcement point that cannot be bypassed is the one that owns the device, not the one that asks. And
`sender_image_id` comes from the kernel's task table, so a caller cannot forge it (fact 4) — which is the
same mechanism `bootctl` already uses to accept a handover only from `init`.

**D2 — E-160's fix is this line's foundation, not its prerequisite.** Per-sender sessions and the LBA
policy are **one change**: both are things `storaged` can only do by reading the sender it throws away, at
the same call site. Scheduling them apart would edit the same five lines twice and leave a window in which
`storaged` has two clients and no per-sender state. E-160 closes as part of this line.

**D3 — `bootctl` is the writer.** It is long-lived — its only `sys_exit` is on an explicit `BOOT_SHUTDOWN`
after replying (RFC-0.55-001 A2-2) — `init` is not (fact 1), and the A/B policy is already bootctl's. It
gains a `CALL` on `storaged`, which D1 confines to two sectors. **This is not RFC-0.55-001's refused option
B**: that option gave `bootctl` the authority to write any LBA, and the refusal was of the authority, not
of the writer.

**D4 — The generation increases on every write-back, and R9's assertion is restated rather than kept.** A
torn mirror pair — A written, B not — is resolvable **only** by generation (fact 8). If a write-back left
the generation equal, an interrupted write would be indistinguishable from a healthy pair, which is the one
thing generation exists to prevent. R9's purpose was *survival*; *"the same generation"* was a proxy that
held only while nothing wrote. It becomes **boot 2 selects the block boot 1 wrote**, asserted by the
block's content rather than by the number being unchanged.

**D5 — The health verdict becomes acknowledged.** Its grant changes from `SEND` to `CALL`,
`service-manager` reads the reply, and a refusal is retried or reported rather than discarded. Fact 5 is
why: a latched one-way send whose result is thrown away cannot discover that `bootctl` had no block yet.
**This is the requirement A2-3 said this RFC would owe**, and it may not be met by assuming the present
spawn order — `service-manager` starts at `fjell-init/src/main.rs:627` and `bootctl` only at `:722`.

**D6 — `bootctl` composes the whole block; `storaged` enforces only where it lands.** The service that owns
the format owns its invariants, and the service that owns the device owns its geography. `storaged` gains
no knowledge of the upgrade format, so it cannot be the place a format bug becomes a disk bug.

**D7 — Mirror A then mirror B, both at the new generation, and that order is the safety argument.** An
interruption leaves A at *N* and B at *N-1*: selection takes the higher, which is the completed one. An
interruption *during* A leaves A with a bad CRC — `Damaged` — and B valid at *N-1*, so the previous block
survives intact. This is the store's own discipline (ADR-0007) and the reason D4 is not negotiable.

**D8 — No new service, and no new capability kind.** Both were considered and refused: a service would need
`storaged`'s endpoint and so meet D1 anyway, and a badge-keyed capability would need the kernel to deliver
a badge it does not (fact 4). The cheapest correct thing is already installed.

**D9 — The destruction record is still out of scope.** This line makes prerequisite 2 *possible*; it does
not write one. Prerequisites 2-4 of ADR-0.55-001 remain unscheduled and still need the ADR that replaces it.

## Requirements

**R1.** `storaged` holds one session **per sender**, keyed on the kernel-attested image id, and refuses a
`WRITE_CHUNK` or `WRITE_COMMIT` whose sender is not the one that sent `WRITE_BEGIN`. **E-160's negative
case is a test, not a comment:** two interleaved clients, where the first's bytes land at the first's LBA.

**R2.** `storaged` refuses a `WRITE_BEGIN` naming an LBA its sender's image may not write, **by a table
read at one place**, and the refusal is a distinct reply the caller can act on. `bootctl`'s entry is LBA 1
and LBA 33.

**R3.** `bootctl` persists a change by composing a whole block, raising the generation, and writing mirror A
then mirror B (D4, D6, D7). It writes through the confined capability and has no other.

**R4.** An interrupted write-back is recovered by the next boot **without operator action**, demonstrated
for both interruption points: between the mirrors, and during the first.

**R5.** The health verdict is a `CALL`; `service-manager` reads the reply; a refusal is not discarded. A
verdict sent before `bootctl` has a block is **not lost** (A2-3).

**R6.** R9's two-boot assertion is restated to survival-by-content and its expected markers re-recorded.
**No tier asserts a generation that a write-back makes stale.**

**R7.** A node booted *n* times shows *n* in what the read-only inspector reports, closing RFC-0.55-002
B-D1's half-met reason.

**R8.** `select_bcb_mirror` is still the only thing that decides between two blocks, and this line adds no
second comparison. If RFC-0.55-002 item C has landed, that holds by construction.

## Negative cases — each a named RED

1. `bootctl` writing any LBA other than 1 or 33: **refused by `storaged`**, by name.
2. A second client's `WRITE_BEGIN` between another's `BEGIN` and `COMMIT`: the first client's bytes land at
   the first client's LBA (E-160's own case).
3. The LBA policy table consulted at two places, or defaulting to *permit* for an unlisted image:
   **RED** — an unlisted image writes nothing.
4. A write-back that leaves the generation equal: **RED**, by R4's torn-pair recovery.
5. Mirror B written before mirror A: **RED** by R4.
6. The health verdict's reply discarded: **RED** by R5's before-the-handover case.
7. A try consumed but not persisted: **RED** by R7.

## Size and scheduling

**This is larger than RFC-0.55-001 and is not proposed for the 0.55 cut.** It changes `storaged` (sessions
and policy), the kernel (one grant added, one grant's rights changed), `bootctl` (the writer),
`service-manager` (reading a reply it has always discarded), and it re-records a QEMU tier's expected
markers. It also closes **E-160**, which is a register entry with a limitations row.

**Machine cost, stated because it is a budget:** the six boot-control tiers and the two-boot tier must be
re-recorded, `health-fail` and `upgrade` are affected by D5, and R4 needs two new interruption cases. That
is the largest QEMU bill of the 0.55 line's documents, and it is the reason to cut 0.55 first.

~~The architect's recommendation: schedule this as 0.56's first line~~ — **ACCEPTED BY THE OWNER,
2026-12-05.** This is 0.56's first line, ahead of the destruction record it unblocks. Three separate things
are now bounded by its absence and each was discovered rather than predicted, which was the argument for
doing it next rather than later. **The design is ruled too: D1-D9 are ACCEPTED AS WRITTEN by the owner, 2026-12-05**, and this document
moved to `accepted/`. That does not make them right — on this milestone's record, four of the architect's
requirements per line have been found wrong by the implementer, in both RFC-0.55-001 (**E-158**) and
RFC-0.55-002 (**E-162**), and in each case stopping to show the measurement was the correct response.
**An escalation against a requirement here is expected, not a failure**, and the acceptance of D1-D9 is
not a reason to build something that cannot be built.

## Reproduce

Every command below was run at `14455af` before this document was written.

```sh
# fact 1: init exits
tail -3 crates/services/fjell-init/src/main.rs

# fact 2: no LBA authorisation
sed -n '62,84p' crates/services/fjell-storaged/src/lib.rs

# fact 4: the image id is delivered, the badge is not
sed -n '645,651p' crates/fjell-kernel/src/cap/syscall.rs
/usr/bin/grep -rn 'badge: [^0]' --include='*.rs' crates/fjell-kernel/src/

# fact 5: one-way, discarded, latched; SEND only
/usr/bin/grep -n 'BOOT_HEALTH_FAILED' crates/services/fjell-service-manager/src/main.rs
/usr/bin/grep -n 'BOOTCTL_HEALTH_SEND_SLOT as usize' -A 8 crates/fjell-kernel/src/task/spawn.rs

# fact 7: the tier asserts the generation does not change
/usr/bin/grep -n generation tests/qemu/artifacts/boot-control/expected-markers.txt

# fact 8: the higher generation wins
sed -n '470,477p' crates/formats/fjell-upgrade-format/src/lib.rs
```

---

## Amendment 1 — 2026-12-12, at the RFC-0.56-002 review: three cited markers now name logs that cannot move

*Appended and dated. No decision, round-1 or round-2 ruling of this RFC is withdrawn or widened.*

**A1-1. What changed in the header.** Three citations, the three naming this line's own new tiers:

| was | now |
|---|---|
| `marker:boot-control-interrupted-during:boot-control: mirror A: checksum mismatch` | `evidence:RFC-0.55-003/boot-control-interrupted-during:` *(same line)* |
| `marker:boot-control-interrupted-during:M6: … selected it (generation 9)` | `evidence:RFC-0.55-003/boot-control-interrupted-during:` *(same line)* |
| `marker:boot-control-interrupted-between:M6: … selected mirror A (generation 8)` | `evidence:RFC-0.55-003/boot-control-interrupted-between:` *(same line)* |

The cited text is unchanged in all three. They now resolve against
`tests/evidence/RFC-0.55-003/boot-control-interrupted-{during,between}.log`, promoted by
`cargo xtask evidence promote` with a provenance file each, instead of against
`expected-markers.txt` files the next `test-all` rewrites.

**A1-2. Why this RFC and not the rest.** **RFC-0.56-002 D6** repoints the citations of the two RFCs *this
milestone's own work falsified and mitigated*. This line created the two interrupted tiers, and
RFC-0.55-001's single `boot-control` citation had already been moved once (its Amendment 3) for the same
reason. The other 45 historical `marker:` citations are **E-170**'s, still OPEN, and were not swept.

**A1-3. What this does not change.** No behaviour, no ABI, no tier. The two profiles remain
`release_gated = true`. This RFC's status line is untouched; it becomes `Implemented` at a cut, as before.

---

## Amendment 2 — 2026-12-28, at the RFC-0.57-005 review: the order in R3 and D7 is replaced

*Appended and dated. The text above is kept as it was accepted.*

R3 and D7 say *mirror A then mirror B*. **RFC-0.57-005 replaced that order**, because it could destroy both copies
(**E-175**): the mirror that is not the newest is written first. The test that asserted the old order was deleted with it,
so the citation in the header now names its replacement, in the same file:
`a_write_back_writes_the_other_mirror_first_and_then_the_newest_at_the_next_generation`. It is evidence for the part of R3
that still holds, a whole block at a raised generation in both mirrors. **It is not evidence for the old order, and
nothing is.**
