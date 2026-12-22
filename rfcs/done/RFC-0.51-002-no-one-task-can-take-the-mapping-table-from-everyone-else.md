# RFC-0.51-002: No one task can take the mapping table from everyone else — a per-owner quota with its own refusal

**Status:** Implemented (0.51.0) — accepted 2026-11-30
**Evidence:** evidence:RFC-0.51-002/mmio:NEG:MMIO:MAP_REFUSED_AT_OWNER_QUOTA:PASS, evidence:RFC-0.51-002/mmio:NEG:MMIO:PEER_COMPLETED_WHILE_OWNER_AT_QUOTA:PASS, file:crates/fjell-frame-alloc/src/mmio_mappings.rs, test:crates/fjell-frame-alloc/src/mmio_mappings.rs::a_holder_at_its_share_is_refused_while_entries_remain_and_another_owner_still_maps, test:crates/fjell-frame-alloc/src/mmio_mappings.rs::four_owners_at_their_shares_fill_the_table_and_a_fifth_is_refused_full_not_quota
**Milestone:** 0.51
**Tracks.** Handoff line 2 (`.git-exclude/handoff/handoff-0.51.md`); **E-138 is the subject** (ACCEPTED at 0.50, `v1-limitations.md` row 31). Whether it is ever marked resolved is the architect's, at a cut.
**Errata:** none filed by this RFC. Finding 3 below (the allocator's `NoMemory` is used for a table-full condition the kernel has a name for elsewhere) is the E-014 class in one error code; whether it is an entry is the architect's.
**Touches (proposed):** `crates/fjell-frame-alloc/src/mmio_mappings.rs` (the quota, host-tested); `crates/fjell-abi/src/error.rs` (two variants — the ABI cost, below); `crates/fjell-kernel/src/trap/syscall.rs` (`sys_mmio_map`'s refusal mapping); `crates/services/fjell-neg-test/src/main.rs` (the fixture's arm and what its markers mean); `tests/qemu/profiles/{mmio,mmio-unmap}.toml` and the profile for the demonstration; `tests/abi/snapshot.json`; the error tables in `docs/src/abi/` and `docs/src/reference/syscall-abi.md`.
**Not in this RFC:** moving the fixture's fill (the handoff's decision 4 — and the reason is below); a quota on any other table (DMA, endpoints: out of scope; the census of which tables lack one is under *What is true now*); lease-driven reclamation of MMIO (RFC-0.49-002 D5).

---

## What is true now

Re-measured at `a434ab0` with the handoff's commands (output summarised; the commands are under *Reproduce*).

| Fact | Measured |
|---|---|
| `MAX_MMIO_MAPPINGS` | **64**, and **no per-owner bound of any kind** (`mmio_mappings.rs:24`) |
| `MmioMapError` | **`Full`** and **`Duplicate`** only — no quota variant, because there is no quota |
| What `sys_mmio_map` answers when `Full` | **`SysError::NoMemory` (−30)** — the same code it gives when the *frame allocator* is out |
| The sibling table | the lease table has **both** bounds: `MAX_LEASES` = 128 and `MAX_LEASES_PER_OWNER` = 16 (`fjell-abi/src/lease.rs:165`/`:172`), refused as `LeaseTableFull` (−43) and `LeaseQuotaExceeded` (−44), and `fjell-lease`'s own words are *"so no one task can take the table from everyone else"* and, separately, *"distinct from the quota (the system is out, not this owner)"* |
| The pattern is documented and made twice | `TaskTableFull = −35`: *"Distinct from `NoMemory` … a caller must be able to tell *the table is full* from *the allocator is exhausted*"*; `LeaseTableFull`/`LeaseQuotaExceeded` *"the same split `TaskTableFull` makes against `NoMemory`"* |
| The fixture | `fjell-neg-test/src/main.rs:1889`–`:1902`: `while n < vas.len()` (`vas = [0usize; 96]`) calling `sys_mmio_map(virtio, 0, 0x1000)`, **no `sys_yield`**, matching the refusal **by name**: `Err(SysError::NoMemory) => { refused = true; break; }` (`:1896`) |
| The scheduler is consulted between every pair of those calls | `trap_dispatch` calls `schedule_next(tf)` unconditionally after every trap, `UserEcall` included (`trap/dispatch.rs:132`) — the architect's measurement, which I re-read |
| Production demand, measured at a boot (0.50, print-only patch in a scratch worktree) | `driver-virtio-net` **8** (maps every transport, **exits** inside its scan), `storaged` **1** (since 0.50), `driver-uart` **1**, `init` **1** (transient). **Peak concurrent production demand: 10** |
| Where the fixture's maps come from | the same boot: `neg-test` makes **64** maps (it fills the table by design) |

**The evidence that moved this from a bank entry to a line** is the architect's, and I have **not** verified it: `ci.yml` run `45845212495` on `b5d488d` (a documentation-only commit) failed its `qemu-negative (net, true)` job with `driver-virtio-net: cannot scan the virtio-mmio region (read 0 of 8 transports, last error code -30)` and `NEG:MMIO:MAP_REFUSED_WHEN_TABLE_FULL:PASS` in the same log — zero of eight, on unmodified code, one failure in thirteen completed runs. **This project makes no API call naming its own repository, so I did not fetch it.** What I *did* re-derive locally is the mechanism: the fill loop has no yield, the scheduler is consulted between its calls, and the local instrumented baseline reproduced `read 5 of 8 … -30` once. The race is real and the CI figure is consistent with it; the line does not depend on my having seen the run.

### Findings the handoff did not list

**1. Moving the fixture's fill would not have fixed anything, and the reason is in the numbers.** The table has 64 entries and production demand peaks at **10**. A fixture that fills 64 starves production *whenever the scheduler lets production run during the fill*; moving it to a moment when production has finished leaves the **same** starvation reachable by any task that maps aggressively (a buggy driver, a future restart loop). The defect is **a global bound with no per-owner share, where the sibling table has both**. The handoff's decision 4 (do not also move the fill) is right, and this is its arithmetic.

**2. The fixture asserts the old limit's name, so any new value breaks it for the wrong reason** (the handoff found this by running its own command). At a quota the loop would fall to `Err(_) => break` with `refused == false` and `MMIO_MAP_TABLE_FULL_REFUSED` would go red — *not because the quota failed but because the fixture asserts the old limit's name.* D3 resolves what the marker means.

**3. `NoMemory` is the wrong code for "the mapping table is full" by the kernel's own convention.** `TaskTableFull` exists *because* `NoMemory` misreports a full table. `sys_mmio_map` returns `NoMemory` for `MmioMapError::Full`. Fixing only the quota (a new code for *you are over your share*) leaves *the system is out* on the allocator's code — the split made halfway. D2 asks for both halves.

**4. With a quota of 16 the fixture can no longer fill the table alone.** 64 / 16 = **four** holders at quota are needed to reach `Full`, and `neg-test` is one task. So *"map until the system is out"* stops being reachable from one fixture, by construction — which is the point — and **the system-out path then needs a test that does not need four tasks**: it is in `fjell-frame-alloc`, host-testable, and D3 puts it there.

---

## The decisions this RFC asks for

**D1 — The quota's number: 16, per owner, counted against the owner's full `TaskId`.**
*Against the measured demand:* a scanning driver needs **8** (every transport); the peak concurrent production demand is **10**; **16** gives the scanner 2× headroom (a ninth transport, a second device class) without letting any one task reach a quarter of the table. **16 is also `MAX_LEASES_PER_OWNER`**, so the two per-owner bounds in the system are one number and a reader learns one fact. *Why not 8:* exactly the scanner's need, zero headroom — the first driver that adds a transport breaks. *Why not 32:* half the table; **two** such holders take everything, which is not "no one task can take the table from everyone else" in spirit. *The property the number must give, stated so it can be tested:* **a holder at its quota leaves `64 − 16 = 48` entries for everyone else, and 48 ≥ 10 (peak demand), so production cannot be starved by one holder at quota.** (It *can* by four — which is a different, *system-out* condition with its own code.)
*The owner is the whole `TaskId`* — index **and** generation — as the table already stores it (`MmioMapping.owner`), so a reused slot's quota is its own and not its predecessor's. (RFC-0.49-001 D5/D3, applied: the count is `mappings.filter(owner == id)`, and `release_task` already clears by whole id.)

**D2 — Two distinct refusals, one for each limit.** *Recommended:*

| Limit | Meaning | `MmioMapError` | `SysError` | Retryable? |
|---|---|---|---|---|
| This owner at its share | *you* hold 16; give some back | **`OwnerQuota`** (new) | **`MmioQuotaExceeded = −45`** (new) | **yes, after you unmap** — the caller can fix it |
| The table is full | *the system* has no entry for anyone | `Full` (renamed meaning) | **`MmioTableFull = −46`** (new) | **no, not by this caller** — others must release |
| The allocator is out of frames | a page-table frame could not be allocated | — | `NoMemory = −30` (unchanged; now means *only* this) | no |

*The ABI cost, which is real and is the point:* `SysError` is in `fjell-abi`, a `STABLE_CRATE`; **two new variants move `abi-snapshot`** (`SysError` has **27** variants by my count at `a434ab0` — `Ok` plus 26 errors, which is the handoff's "26" — and would have 29; its signature hash changes) and `SysError::from_isize` gains two arms (−45, −46). The snapshot is re-recorded **in the same commit** (the 0.49 `DmaShare` precedent: a variant is not an item, so the *item count* does not move; the enum's hash does — I will state the measured figures, not the handoff's prediction). *Naming:* `<Resource>QuotaExceeded` for *your share* and `<Resource>TableFull` for *the system is out* is the pattern the lease table already has (`LeaseQuotaExceeded`, `LeaseTableFull`); I follow it, and line 1 follows it again (`TaskQuotaExceeded`).
*Why both halves and not only the quota (finding 3):* `NoMemory` for a full table is the misreport `TaskTableFull` was added to end. Doing half would leave a caller unable to tell *the table is full* from *the allocator is exhausted* — the failure the pattern's own comment names.
*What it changes for callers:* only `fjell-neg-test`'s fixture matches `NoMemory` at a **map** site (measured: `neg-test/src/main.rs:1896`; the only other `SysError::NoMemory` arm in services or drivers, `init`'s at `:578`, is the *spawn* path and is line 1's). Production drivers treat any `Err` as unmappable (`driver-virtio-net`'s `Observation::Refused(e as isize)`; `storaged`'s `unmappable` count), so **their behaviour is unchanged and their printed error code changes** (−30 → −45/−46): the first time an operator sees `last error code -45` it names a limit, which `-30` never did.

**D3 — The fixture keeps its assertion, and what each marker means afterwards.** *Recommended:* the fixture still maps until refused and still asserts the refusal — **the bound it reaches is now the quota**, so:

* `MMIO_MAP_TABLE_FULL_REFUSED` is **renamed** `MMIO_MAP_OWNER_QUOTA_REFUSED` and asserts *exactly* `Err(MmioQuotaExceeded)` — not "any error", not the old name — **and that it is reached at exactly 16 live mappings** (`n + already_held == 16`), so a quota that fires early or late fails;
* **the system-out refusal is asserted where it can be reached by one test: a host test** (`fjell-frame-alloc`): **four** owners at 16 fill the 64 entries, and a **fifth** owner's first map is refused `Full`; and a *fourth* owner at 15 is **not** refused (the quota and the table are independent bounds). That test, not the boot, is the proof of `MmioTableFull`; **no boot marker for it is claimed** — a boot cannot reach it from one fixture, and a marker that reads as exercised when it is not is the thing this milestone removes;
* the owning profile's artefacts are **re-recorded by running it** (`qemu-run --profile mmio`; E-135's repair makes that possible), **not hand-edited**, and `qemu-records` stays green.

**D4 — Do not also move the fill** (the handoff's decision 4, agreed). With the quota the interference is gone by construction, and moving it as well would hide which change did the work. *What the quota fails to cover, which is the only reason to move it:* nothing measured. If the demonstration (D5) shows an interleaving the quota does not prevent, that is a finding and reopens this.

**D5 — The demonstration: a production `sys_mmio_map` succeeds *in the same run* while the fixture sits at its quota.** The handoff is right that *"the tier stopped flaking"* is not evidence (one failure in thirteen runs is invisible to any single run), and the two things it asks for are the host test (why it is true) and a boot (that it is). The boot is the hard half and I will not pretend it is free. **The problem:** `neg-test` is one task; "a production map" must be a *different* task mapping while `neg-test` holds 16. **Options:**

* **(P) a peer: `init` spawns a second `driver-virtio-net` while the fixture holds.** `driver-virtio-net` already maps up to 8 transports and prints a result line; images are respawnable (0.49 proved it); no new service. Cost: the fixture must *hold* its 16 until `init` has spawned and the peer has reported, which means splitting `RUN_MMIO_UNMAP`'s single scenario into *fill-and-hold* / *release*, with `init` driving both over its existing trigger-byte mechanism. The profile requires `MMIO_MAP_OWNER_QUOTA_REFUSED`, then the peer's own line (`driver-virtio-net: …`, **not** `cannot scan`), exactly once each, and `expect_absent` on `last error code -4`. **No new image, tier or prebuilt.**
* **(Q) a dedicated peer image** (`svc-mmio-peer`: map one page, print a marker, unmap, exit). Deterministic and explicit, but a **new service**: a prebuilt, a repro-baseline row, a `services.md` row (the `service-table` check will insist), `MAX_TASKS` headroom (8 spare today) and a README tier-count move for any new gated profile.
* **(R) kernel-side evidence only:** the kernel prints, at the moment it refuses `OwnerQuota`, *how many entries other owners hold* and *how many are free*, and the profile requires `free > 0`. Cheap and deterministic, **but it shows the table had room, not that another task's map succeeded** — the weaker claim, and the one the handoff said is "why it is true" and not "the demonstration".

*Recommended:* **(P)**, with **(R)'s line added** (it is one `kprintln!` and states the invariant in the log). **If (P) proves to need more than the profile and `init`'s trigger handling, fall back to (R) alone and say plainly that the boot demonstration is not made** — the handoff's own instruction for line 3 of 0.50 ("do not ship it silently unexercised"), applied here.

**D6 — Which of the two `storaged` exits on** (the handoff's decision 5, *asks the architect*). Today one code covers both and one of them is a boot it should have survived. *My recommendation, with the reasoning rather than a bare answer:* **`storaged` exits on `MmioTableFull` and `NoMemory`, and does not exit on `MmioQuotaExceeded`.** `storaged` holds **one** mapping after 0.50, so reaching *its own* quota of 16 is not a state it can be in; the case is therefore not reachable and the question is what the code should *say*. A `storaged` that sees `OwnerQuota` has a **bug** (it leaked mappings) and exiting would hide the leak as "no storage"; the right output is the existing *"not released"* line plus the code, and a hard failure only if blk is then not found. For `MmioTableFull`: *the system is out* is not retryable by `storaged`, and exiting with `storaged: no blk` is correct but should **say which limit refused**, in words: `storaged: no blk (the mapping table is full; last error code -46)`. *That is a change to what `storaged` prints, so it re-records `storaged`'s prebuilt and the repro baseline in the same commit.*

---

## Requirements

**R1** `MmioMappingTable` carries the per-owner bound in `reserve` (so it is host-tested where the table is), refusing `OwnerQuota` before `Full`, counting by whole `TaskId`. **R2** the two `SysError` variants and `from_isize` arms, the `abi-snapshot` re-recorded in the same commit with the measured delta, and the error tables in `docs/src/abi/v0.1-inventory.md` and `docs/src/reference/syscall-abi.md` updated (a `syscall-doc`-style check does not cover error tables: **named uncovered**). **R3** `sys_mmio_map` maps `OwnerQuota` → `MmioQuotaExceeded` and `Full` → `MmioTableFull`, and nothing else maps to those. **R4** D3's fixture arm and marker, profiles re-recorded by running them. **R5** D5's demonstration, or its stated absence. **R6** `repro-check` (the kernel ELF changes; `neg-test`, and `storaged` if D6 is taken, change prebuilts — each re-recorded in the same commit, the changed prebuilts **counted and named**).

## Negative cases — what I will show

* **N1 — the property, host-tested:** a holder at 16 is refused `OwnerQuota` **while 48 entries remain**; a different owner's map succeeds at the same instant; four owners at 16 fill the table and a fifth is refused `Full` (a *different* value); an owner at 15 is not refused at all.
* **N2 — the generation case:** a slot reused after `release_task` starts with a quota of 0 (the successor is not charged for its predecessor's mappings, and not credited with them either).
* **N3 — mutations, each RED by a named test:** the quota check removed; the quota counted by index instead of whole id; `OwnerQuota` and `Full` mapped to the same `SysError`; `Full` checked before `OwnerQuota` (an owner at quota *and* a full table must say *which* — the owner's share is the more actionable and is reported first).
* **N4 — the refusals read back as distinct values at a boot**, from the fixture (quota, exact count) and the host test (system out); a case producing the same value as its neighbour is the defect.
* **N5 — `driver-virtio-net` and `storaged` unchanged in behaviour** across `net`, `net-absent`, `transport-order`, `store`-shaped boots; their printed codes are the new ones where a refusal occurs, and no profile requires `-30` text for a table-full condition.

## What this RFC does not do, and why

**Does not** move the fixture (D4), add a quota to DMA/endpoint/capability tables (a census of which tables lack a per-owner bound is **not** done here — the DMA table has `MAX_DMA_REGIONS` = 16 (`main.rs:379`) and the ABI inventory records `DmaAlloc` as *"(per-task limit only)"*; widening is a line of its own), change `MAX_MMIO_MAPPINGS`, or touch `driver-virtio-net` (D6: its code path is unchanged).

## Reproduce

```
/usr/bin/grep -n "MAX_MMIO_MAPPINGS\|per_owner\|PER_OWNER" crates/fjell-frame-alloc/src/mmio_mappings.rs
/usr/bin/grep -n "enum MmioMapError" -A6 crates/fjell-frame-alloc/src/mmio_mappings.rs
/usr/bin/grep -n "MAX_LEASES_PER_OWNER" crates/fjell-abi/src/lease.rs
/usr/bin/grep -n "LeaseTableFull\|LeaseQuotaExceeded\|Distinct from" crates/fjell-abi/src/error.rs
sed -n '1888,1896p' crates/services/fjell-neg-test/src/main.rs
/usr/bin/grep -n "schedule_next(tf)" crates/fjell-kernel/src/trap/dispatch.rs
/usr/bin/grep -n "NoMemory" crates/fjell-kernel/src/trap/syscall.rs | head          # where Full is mapped
/usr/bin/grep -rn "NoMemory" crates/services crates/drivers | /usr/bin/grep -i "mmio\|map"   # who matches it by name
```

---

## As built (stage 2) — what the implementation changed in this text, and why

* **D1–D4 as proposed, and D5 as the architect ruled it: option (P) is the demonstration, (R) is corroboration only.** The quota is **16** per owner, counted on the whole `TaskId`, in `MmioMappingTable::reserve` (so it is host-tested where the table is), **checked before `Full`**. Two `SysError` values, **`MmioQuotaExceeded = −45`** and **`MmioTableFull = −46`**; `NoMemory` now means *only* the allocator is out. The bounds moved to **`fjell_abi::mmio`** (`MAX_MMIO_MAPPINGS`, `MAX_MMIO_MAPPINGS_PER_OWNER`) so services derive theirs from them — the convention `fjell_abi::lease` set — and `neg-test`'s fill array is `MAX_MMIO_MAPPINGS_PER_OWNER + 4`, not a literal.
* **The demonstration, as run.** Real `mmio`-profile boot, quoted: `kernel: MMIO map refused for task#7: this owner is at its share (error -45); it holds 16 of 16, the table has 18 of 64 in use (2 held by other tasks)` — then `NEG:MMIO:QUOTA_HELD_PEER_BEGINS`, a **peer `driver-virtio-net` (task#20, image 23) printing `no virtio-net device found (scanned 8 transports)`** — eight successful maps by a *different* task while `neg-test` held its full share — then `…PEER_ENDS`. The profile requires that line **between** the two markers (`expect_observed`; "1 observed between lines 145 and 158") and forbids `driver-virtio-net: cannot scan` everywhere. **The peer is attributable:** the boot's own `driver-virtio-net` prints the same text much later (line 213), outside the window. The peer is spawned **by `neg-test` itself** (it holds `TaskCreate`), so **`init` was not touched**; it is destroyed afterwards (`destroyed by task#7 … 6 page-table frame(s) retained` — the 0.49 leak, line 1's subject).
* **Mutations, each RED by a named failure** (backups `cmp`-checked, restored sha-exact): **Q1** the quota check removed — host: three tests; **boot: `missing marker NEG:MMIO:MAP_REFUSED_AT_OWNER_QUOTA:PASS` and the kernel's `holds 16 of 16` line**; **Q2** the quota counted by slot index, not the whole id — `a_reused_slot_starts_with_an_empty_share…`; **Q3** `Full` checked before the share — two tests; **boot: the quota refusal answered with `MmioTableFull`** — the same two named markers missing (*two limits, one value* is red by name). **Two attempts were INVALID and are recorded as such** (an anchor that did not match after `rustfmt`, so no mutation was applied and the green was not a pass); both were redone.
* **What the quota does *not* make reachable from a boot: `MmioTableFull`.** It needs four owners at their shares. **No boot marker for it exists and none is claimed**; it is proved by the host test `four_owners_at_their_shares_fill_the_table_and_a_fifth_is_refused_full_not_quota` (a fifth owner refused `Full`; an owner at its share on a full table told `OwnerQuota` first; the quota and the table independent).
* **D6, as ruled** (the architect's, overriding my reading): `storaged` **retries a quota refusal** (8 yields, then exits **naming the reason**) and **exits at once on `MmioTableFull` or `NoMemory`**, each saying which — `storaged: no blk (the device-mapping table is full; error 46)` etc. Any other refusal is one unmappable transport, as before. **Not boot-testable** (no profile can put `storaged` at its share or fill the table), so the three messages are **not demonstrated at a boot**; the decision is three match arms and says so. The 0.50 `released/refused/unmappable` line is unchanged.
* **An implemented RFC's Evidence line had to change, and I changed it.** `rfc-evidence` went red: **RFC-0.49-002 (`Implemented`) cites `marker:mmio:NEG:MMIO:MAP_REFUSED_WHEN_TABLE_FULL:PASS`**, which no longer exists *by design*. The claim it supported — *"a full table refuses the map before any PTE is written"* — is still true and still exercised (the quota refusal is at the same `reserve` step), so the citation is **re-pointed** to `MAP_REFUSED_AT_OWNER_QUOTA` **plus** the host test above. Only the Evidence line moved; the status and body are untouched. **Revert it if you prefer another resolution.**
* **Findings in passing.** **(1)** `docs/src/abi/v0.1-inventory.md` documented **20 of 29** error codes (it stopped at `-33`) and `docs/src/reference/syscall-abi.md` **6 of 29**: both tables completed, and **held to the enum by the `syscall-doc` subcheck** (value and all) — red against the old tables with **32** missing, restored; `docs/src/reference/syscall-abi.md`'s *"M2 syscalls"* section gains a pointer to the full catalogue. **(2)** `sys_mmio_map` has a **third** refusal that answers `NoMemory`: the task's *device virtual-address window* is exhausted (`end > DEVICE_VMA_END`). That is a per-task address-space bound, not the allocator; **it still says `NoMemory` and I did not change it** — the same defect the line fixes, one limit over. Named, not fixed (a window of 256 MiB takes 65,536 single-page maps; unreachable by the quota). **(3)** `Duplicate` (the same `(owner, va)` twice) used to answer `NoMemory`; it now answers `AlreadyMapped`, which is what it means. Unreachable today (the window's bump allocator never repeats an address).
* **Measured at the tip:** the ABI snapshot **600 → 605 items** (6 added: `fjell_abi::mmio::{MAX_MMIO_MAPPINGS, MAX_MMIO_MAPPINGS_PER_OWNER}` and four markers; **1 removed**: the renamed `MMIO_MAP_TABLE_FULL_REFUSED`) and **`SysError`'s signature changed** (27 → 29 variants); **nine prebuilts changed** (`attestd`, `cap-broker`, `diagnosticsd`, `driver-virtio-net`, `init`, `neg-test`, `sample-service`, `service-manager`, `storaged`) — the services that link `SysError`'s decode, not only the two whose source I edited — and the repro baseline is re-recorded in the same commit (numstat **9/9**).
* **Who may call the GitHub API, and for what (stated because the stage-1 ruling asked for it to be, not left a habit).** **This project's code and its implementing agent make no API call that names its own repository** -- not to read a CI run, not to list one, not to dispatch one. **The architect does, at a cut, because exit criterion 9 requires it** (two recorded CI runs, push and dispatch): that is the one place a cut-time reading of the repository's own runs is part of the procedure, and it is theirs. The consequence in this RFC is exactly what stage 1 did: the CI evidence for E-138 is **cited as the architect's** (run `45845212495`), the **mechanism is re-derived locally** (the fill loop with no yield; the peer demonstration above), and **nothing here depends on the run having been seen by me.**

---

## Amendment 1 — 2026-12-23, RFC-0.56-006 stage 1: 2 evidence citations moved to a promoted log

*Appended and dated. Nothing above is rewritten. This amendment changes exactly one line of this
document — the `**Evidence:**` field — and records what that line read before.*

**A1-1. What changed.** 2 citations, from `marker:<profile>:<line>` to
`evidence:RFC-0.51-002/<profile>:<line>`. **The cited text is byte-identical in every case**; only the file a
reader opens has changed, so what this RFC claimed at its release is unaltered.

| Profile | Cited line, unchanged | Promoted from run |
|---|---|---|
| `mmio` | `NEG:MMIO:MAP_REFUSED_AT_OWNER_QUOTA:PASS` | `20261214-002221` |
| `mmio` | `NEG:MMIO:PEER_COMPLETED_WHILE_OWNER_AT_QUOTA:PASS` | `20261214-002221` |

**A1-2. Why.** **RFC-0.56-006 D1**: an `Implemented` RFC's evidence must not be rewritable by the
run it attests. A `marker:` citation resolves by exact full-line match against
`tests/qemu/artifacts/<profile>/expected-markers.txt` — a tracked **derived** artefact that
`test-all` rewrites in place — so any line that legitimately changes what the tier prints falsifies
the citation, and the only repair is to edit a released document. That is **E-170**, and it happened
once already to RFC-0.55-001. The repair is made once, here, so that it need not be made again.

**A1-3. The logs were promoted, not manufactured.** Each came from a run **already on disk**, at
commit `9975166` with `tree_dirty_at_run_time = false` and `instrumented = none`, committed by
`cargo xtask evidence promote` with its `.provenance.txt` naming the run, the commit, the emulator
and the toolchain. No run was produced in order to be cited — `tests/evidence/README.md` calls
re-manufacturing a lost log a forgery, and none of these was lost.
