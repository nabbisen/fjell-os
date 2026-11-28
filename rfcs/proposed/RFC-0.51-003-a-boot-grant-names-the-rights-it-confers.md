# RFC-0.51-003: A boot grant names the rights it confers — nineteen sites, no default set

**Status:** Proposed — drafted by the implementer for the architect's review; **nothing in this line is implemented**
**Milestone:** 0.51
**Tracks.** Handoff line 3 (`.git-exclude/handoff/handoff-0.51.md`); deferred at 0.47, 0.48, 0.49 and 0.50. **`DELEGATE_ONLY` is decided here (D6), not deferred a fifth time** — and the decision is *not* the one the handoff guessed, for a reason I tested.
**Errata:** none filed by this RFC.
**Touches (proposed):** `crates/fjell-kernel/src/task/spawn.rs` (13 sites) and `crates/fjell-kernel/src/main.rs` (6); `tools/fjell-consistency-check/src/{capability_topology.rs, bootstrap_leases.rs}`; documentation of `ALL_NON_META` in `crates/fjell-cap/src/rights.rs`. **No ABI item changes**: `CapRights`' constants are untouched (`abi-snapshot` must not move — it is the control).
**Not in this RFC:** retiring any bit from the `CapRights` lattice (that is an ABI change in a `STABLE_CRATE`); the broker's grants (already enumerated — D6); any new right.
**If the milestone must be smaller, this is the line to cut** (the handoff says so, and I agree: it is the widest in touch-points and fixes nothing that is broken today). Said plainly here rather than dropped quietly.

---

## What is true now

Re-measured at `a434ab0`.

| Fact | Measured |
|---|---|
| Grant sites naming the blanket | **19**: `spawn.rs` **13**, `main.rs` **6** (`grep -c 'rights: CapRights.*ALL_NON_META'`) |
| Capability literals in the kernel | **56** (`bootstrap-leases`' own count), of which **19 name the blanket and 37 do not** — and the 37 are **already explicit**: **26 name exactly one right** (`SEND`, `CALL`, `RECV`, `REBOOT`, `MMIO_MAP`, `IRQ_ACK`, `CLOCK_READ`, `AUDIT_DRAIN`, `NONE` …), the rest a short `A \| B` or a **per-purpose constant** (`UPDATE_CHANNEL_RIGHTS`, `DIAGNOSTICSD_TOOLS_RIGHTS`, `PROXY_TEXT_DEMO`, each used at one or two sites and naming *one channel's* rights). So enumeration is the *majority* pattern already and the blanket is the exception being removed |
| Of those 19, arguing with it at the call site | **4**: `ALL_NON_META \| LEASE_BIND` (`spawn.rs:788`, `:822`, `main.rs:1434`) and `ALL_NON_META & !TASK_KILL` (`main.rs:1420`, 0.49's). **15 are bare** |
| What the sites are, by capability kind | `Endpoint` **8** (`spawn.rs` 391, 737, 805, 978, 1035, 1077; `main.rs` 1456, 1595), `TaskControl` **3**, `LeaseAdmin` **3**, `TaskCreate` **2**, `MmioRegion` **1**, `DmaRegion` **1**, `Reboot` **1** |
| The blanket's width | `ALL_NON_META = (1 << 26) − 1` — **26 rights**; `capability-topology` prints the expansion (*"bits 0..26 = 26 rights: READ, … REBOOT"*) |
| **Rights the kernel never references by name** (non-test kernel and capability code, comments stripped) | **six of the 26: `READ`, `WRITE`, `EXECUTE`, `DROP`, `DMA_USE`, `BOOT_READ`** — conferred by every one of the 19 sites, checked by nothing |
| `ALL_NON_META` is *also* a mask the kernel computes with | `fjell-cap/src/install.rs:172`: `envelope = installer_rights & ALL_NON_META` — the install ceiling strips the meta bits (≥ 26). **That is a legitimate use as a lattice mask, not a grant** |

### Findings the handoff did not list

**1. Six rights are dead, not three.** The handoff names `DROP` (reserved), `REBOOT` (syscall retired) and `TASK_KILL`. Measured by reference count: **`READ`, `WRITE`, `EXECUTE`, `DROP`, `DMA_USE`, `BOOT_READ` have zero non-test references by name** in `crates/fjell-kernel/src` and the capability crate. **And the handoff's `REBOOT` is not dead**: `Reboot = 120` (the *syscall*) is retired, but `PlatformReboot = 18` checks `REBOOT` on a `Reboot`-kind capability (`REBOOT` is referenced in `spawn.rs` and `syscall.rs`). What is wrong is conferring `REBOOT` on every site that is *not* a `Reboot` capability — i.e. 18 of 19. The distinction matters because the fix is different: `REBOOT` is enumerated *per kind*; `DROP` is conferred on no one.

**2. The blanket is wider than any kind can use, by construction.** A right is only checked against a capability of the kind its syscall requires (`TASK_KILL` on a `TaskControl`, `MMIO_MAP` on an `MmioRegion`). So an `Endpoint` conferred 26 rights has, at most, the endpoint rights (`SEND`, `RECV`, `CALL`, `REPLY`, `COPY`, `MINT`, `REVOKE`, `INSPECT`) *meaningful*, and **≥ 16 of the 26 are meaningless on it** — present in `rights`, visible to `is_subset_of`, and a free supply for any future `require_cap` that forgets to check the kind. (The kind check is the funnel's step 5; the right is step 4. The blanket means a missing kind check has nothing left to stop it.)

**3. My own first measurement of the "per-kind universe" was a lower bound, and I am recording that rather than quoting it.** A regex scan of `require_cap*` call sites gave `Endpoint → {INSPECT, RECV, SEND}`, which is plainly short (`CALL`, `REPLY`, `COPY`, `MINT` are referenced elsewhere in the kernel). The scan misses rights checked through wrappers and the `cap_*` operations. **The right instrument is the `authority-funnel` gate's own parser**, which already finds every funnel-reaching function; D3 extends *that*, and no per-kind figure in this RFC is a number I derived by regex.

---

## The decisions this RFC asks for

**D1 — Enumerate per site. No default sets.** *Recommended, as the handoff reversed it:* each of the 19 sites writes the rights it confers as an explicit `CapRights::A | CapRights::B` list, **and no *default* set (`SERVICE_DEFAULT`, `ENDPOINT_RW`, …) is introduced.** *The line the rule draws, since the tree already has three constants:* `UPDATE_CHANNEL_RIGHTS`, `DIAGNOSTICSD_TOOLS_RIGHTS` and `PROXY_TEXT_DEMO` each name **one channel's** rights at one or two sites, with the channel in the name — they state a need. A **default** set is one a grant takes *without* stating a need. The rule is about the second; the first are not touched, and the gate does not forbid a constant — it forbids a right outside its kind's universe. *The bar's argument, which I could not improve on:* a named set **is** the permanent structural cost — *"a concept every future grant can lean on without stating what it needs, which is `ALL_NON_META` again under a better name."* Nineteen explicit lists are 19 diff lines; the alternative is one new concept for ever. **If I wanted sets I would have to say what stops the next grant reaching for one instead of listing its rights — and I cannot, except by the gate in D3, which is the same gate that makes sets unnecessary.** *What the drift argument for sets was, answered without one:* a new grant is written next to the kind it grants, `capability-topology` prints it, and D3 fails it if it confers a right its kind never checks.

**D2 — What `ALL_NON_META` becomes.** *Recommended (the handoff's):* it **stays**, as the lattice's non-meta mask (`install.rs:172`'s ceiling, `is_subset_of`, tests), and becomes **forbidden as a grant, mechanically** — `capability-topology` fails on a `Capability { rights: … ALL_NON_META … }` literal outside a `#[cfg(test)]` module. Its doc comment in `rights.rs` is rewritten to say *"a mask, never a grant"*. **Not recommended: renaming it** — the name describes the mask (non-meta bits) and is what `install.rs` reads; the defect was using a mask as a grant, not its name.

**D3 — The gate, and its per-kind universe.** *Recommended:* `capability-topology` (a) **fails on a bare or partial `ALL_NON_META` grant** (D2); (b) **prints each site's rights by name** — what is read today as 26 names in one sentence becomes one line per site; (c) **fails on a conferred right outside its kind's *universe***, the universe being **derived from the funnel's own call parse** (finding 3) and not a hand-written table — *a hand-written universe is a second copy that drifts*; where the funnel cannot see a check (a direct `cap.rights.contains(…)`, which RFC-0.46-002 counted as "at least six" before 0.47 consolidated), the universe entry is a **named exemption with a reason**, the `unsafe-audit` shape; (d) keeps counting effective holders of `TASK_KILL`, `LEASE_REVOKE_ANY` and `TASK_CREATE` — **now by reading the rights list directly**, so the blanket-expansion code 0.49 added to see through `ALL_NON_META` **becomes dead and is deleted** (*"no mechanism kept because removing it is awkward"*), with a test that a re-introduced blanket is red rather than silently re-counted.

**D4 — The six dead rights, and the three the handoff named, per right.**
* **`READ`, `WRITE`, `EXECUTE`, `DROP`, `DMA_USE`, `BOOT_READ`:** *no kernel check references them, so no grant needs them: **confer none.*** They stay in the lattice (retiring a bit is an ABI change in a `STABLE_CRATE` and is not this line). If a grant later *needs* one, it names it and the same change adds the check — the dependency is visible in one diff.
* **`REBOOT`:** conferred on `Reboot`-kind capabilities **and on no other site**. (Today 18 of the 19 blanket sites are not `Reboot` capabilities and carry it for nothing.) **The tree already holds both patterns for this one kind:** `bootctl`'s `Reboot` capability is `rights: CapRights::REBOOT` — **one named right** (`spawn.rs:599`) — while `neg-test`'s fixture `Reboot` capability (`spawn.rs:928`, RFC-0.33-001 D15) is the blanket. D1 makes the second look like the first. *(That `bootctl`'s grant is already enumerated is also the best evidence the pattern works: it has run in every boot since 0.33.)*
* **`TASK_KILL`:** conferred on `TaskControl` where destroying is the holder's job — `service-manager` (`spawn.rs:886`; **and it is the restarter, so RFC-0.51-001 relies on this being written out**) and `neg-test` (`:960`) — and **subtracted from `init`'s** (`main.rs:1420`, 0.49's decision, now simply *not listed*).
* **`TASK_CREATE`:** `init` and `neg-test` keep it; `service-manager`'s image-scoped grants are RFC-0.51-001 D8 — *written as enumerated lists from the start, never drawn from a blanket.*

**D5 — How each site's list is derived, and the residual risk — the real work of this line.** For each of the 19 literals, the rights = *what its holder's code exercises on that slot*. The audit has two halves: **(1)** the kernel side — the per-kind universe (D3) bounds what *can* matter, so an `Endpoint` list is a subset of the endpoint rights the universe derivation finds (at least `SEND`, `RECV`, `CALL`, `REPLY`, `COPY`, `MINT`, `INSPECT`; whether `REVOKE` is endpoint-specific or generic the derivation will say, and I do not assert it here); **(2)** the holder side — which of those the service actually uses on that slot: a receive-only server endpoint needs `RECV` (+`REPLY` if it replies), a client slot `SEND`/`CALL`, and `COPY`/`MINT` only where the holder copies or mints (measured: `sample-service` and `neg-test` are the only production-or-fixture callers of `sys_cap_copy`/`sys_cap_mint`). **The residual risk is stated, not hidden:** a right removed that a rarely-run path uses (a fault handler, a recovery branch) fails *only when that path runs*, and **the 38 tiers are the only evidence a list is sufficient** — coverage is what they exercise. I will not claim minimality beyond that. *Mitigation that costs nothing:* the funnel already answers `PermissionDenied` with an audit record for a missing right (to be confirmed at stage 2), so a too-narrow list is a visible, named refusal and not a hang.

**D6 — `DELEGATE_ONLY`: decided, and the handoff's hypothesis fails its test.** The handoff recommended deciding it now *"because with enumerated grants the clean form may simply be *do not confer `COPY`/`MINT`* — in which case the right is not wanted at all. Test that rather than assume."* **Tested, and it does not hold, for two reasons:**
1. **The broker's grants are already enumerated.** `BROKERED_ENDPOINTS` (`fjell-abi/src/service.rs:389`) is the one reviewed table `spawn.rs` also reads to give `cap-broker` its sources — **today one entry**: `neg-test`'s own scratch endpoint, `SEND` only, at broker slot 40 — each entry naming the object, the slot and **the rights, written by hand**. None of the 19 blanket sites is the broker's. **Enumerating the 19 does not change what the broker holds.**
2. **The problem `DELEGATE_ONLY` was proposed for is not "too many rights"; it is that install *derives* from a held capability** (`install.rs`: the ceiling is `installer_rights ∩ ALL_NON_META ∩ src_rights`), **so the broker must hold the right it confers** — `v1-limitations.md` row 26 says it in its own words: *"holding is authority … to confer `SEND` on `neg-test`'s endpoint the broker must hold `SEND` there, so it can now send to it."* That is true of the **minimum** rights too, and no enumeration removes it. Separating *may delegate X* from *may exercise X* is a different mechanism — a **negative right**, which RFC-0.46-002 and 0.47-001 each said needs a single funnel (**which exists since 0.47**) and is *"a design smell"* three RFCs have said in writing.
**Decision recommended: do not build `DELEGATE_ONLY`; row 26's price stands as the accepted, written bound, and the reason for not building it is now *tested and independent of this line* rather than "the wrong milestone".** If the owner wants the right, it is its own RFC with its own prerequisite: a delegating-installer model. (This is the first time the deferral has a stated reason that is not a scheduling one — **a fifth deferral, but a decided one.**)

---

## Requirements

**R1** the 19 sites enumerated; **no `Capability { rights: … ALL_NON_META … }` outside tests** (a grep with a control). **R2** `capability-topology` per-site printing, the universe check (derived from the funnel's parse), the forbidden-blanket rule, and the 0.49 blanket-expansion code **deleted** with its tests replaced by *"a re-introduced blanket is red"*. **R3** `bootstrap-leases` still passes with the same classified sites (it reads `lease: None` literals, which do not change). **R4** **`abi-snapshot` unchanged** (the control: no `CapRights` constant moved). **R5** `test-all` green: all 38 tiers boot with the narrower grants. **R6** the printed per-site rights are the documentation: `docs/src/external-design/capability-lease.md`'s list of capability kinds names the rights each is granted at boot, and a test or check holds it to the sites (or says it is uncovered).

## Negative cases — what I will show

* **N1 — the gate is red on a blanket:** a `Capability { rights: ALL_NON_META }` literal planted in `spawn.rs` fails `capability-topology`, naming the site (and on the 0.50 tree, the 19).
* **N2 — the universe check is red on a meaningless right:** an `Endpoint` grant conferring `TASK_KILL` fails, naming the right and the kind.
* **N3 — a right removed that the holder uses is a named refusal at a boot:** shown once, deliberately (a mutation that drops `RECV` from one server endpoint → that service's tier goes red by a named marker or refusal, not a hang), to prove D5's mitigation rather than assume it.
* **N4 — the dead rights are conferred on no one:** after the change, a scan of the 19 lists contains none of the six.
* **N5 — `TASK_KILL`, `LEASE_REVOKE_ANY`, `TASK_CREATE` holders are the same set as before**, printed by name (0.49's `{SERVICE_MANAGER, NEG_TEST}` for `TASK_KILL`; **plus** the restarter's scoped `TaskCreate`s if RFC-0.51-001 lands, listed as *new*, not silently absorbed).
* **N6 — mutations, each RED by a named test:** the forbidden-blanket rule removed; the universe check removed; the per-site printer dropping a site.

## What this RFC does not do, and why

**Does not** retire a lattice bit (ABI); build `DELEGATE_ONLY` (D6, decided *not*); change what any service can do beyond removing rights nothing checks and rights its kind never uses; touch the broker's grants; or claim minimality beyond what the 38 tiers exercise (D5).

## Reproduce

```
/usr/bin/grep -c 'rights: CapRights.*ALL_NON_META' crates/fjell-kernel/src/task/spawn.rs crates/fjell-kernel/src/main.rs     # 13, 6
cargo run -q -p fjell-consistency-check -- capability-topology 2>&1 | /usr/bin/grep 'is a default grant'
# the dead-by-name count (finding 1): references to each CapRights::X in non-test kernel and capability code, comments stripped
python3 -I -c "…the scan in this RFC's stage-1 review request, which prints READ WRITE EXECUTE DROP DMA_USE BOOT_READ as 0…"
sed -n '160,180p' crates/fjell-cap/src/install.rs                                                                            # ALL_NON_META as a ceiling mask
/usr/bin/grep -n 'BROKERED_ENDPOINTS' crates/fjell-abi/src/service.rs crates/fjell-kernel/src/task/spawn.rs
```
