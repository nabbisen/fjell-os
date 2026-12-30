# Fjell OS — Negative Tests

**Read against the tree at:** 0.57

Negative tests are the evidence that Fjell OS rejects **invalid
operations**, not just that it performs valid ones. Positive smoke
markers (`TEST:Mx:PASS`) prove the happy path; negative markers
(`NEG:<CATEGORY>:<CASE>:PASS`) prove the rejection path.

---

## How negative tests work

Every negative test follows the same pattern:

```
1. setup: reach the state where the invalid operation can be attempted
2. attempt: call the syscall or IPC with invalid input
3. verify: confirm the kernel returns a rejection error
4. assert: the system state is unchanged (no partial effect)
5. emit:   print NEG:<CATEGORY>:<CASE>:PASS to serial
```

CI runs one tier per category with `cargo xtask qemu-negative <category>`; `cargo xtask qemu-negative` with no argument names every category. A tier
passes when every marker its profile lists was printed, and none of the forbidden ones.

A test that does **not** print its marker (timeout, panic, or the line missing) fails the tier: the profile's expected marker is missing.

---

## Marker naming convention

```
NEG : <CATEGORY> : <CASE> : PASS
```

- `CATEGORY` and `CASE` are upper-case with underscores (a few cases keep a mixed-case word, for instance `NEG:HARNESS:CSpace_LAYOUT_VALID`).
- `:PASS` means the test ran and the invalid operation was rejected.
- A test that finds the invalid operation was **not** rejected does not print `:PASS`, and the tier fails for want of it.

**Forbidden markers.** The harness (`qemu_run.rs`, the list named `FORBIDDEN`) fails a run whose serial log contains any of these, even when every
expected marker matched: `NEG:HARNESS:WRONG_ERROR`, `NEG:HARNESS:UNEXPECTED_OK`, and each `NEG:HARNESS:*` marker `fjell-neg-test` prints for a setup or
call that failed (`SETUP_FAILED`, `REBOOT_RETURNED`, and the others the list names); the kernel's refusals to zero, free or unmap a DMA frame; the line that
says a page-table page is not tagged to its owner; `kernel panic` and `panicked at`. **A new `NEG:HARNESS:*` marker has no effect until it is added to
that list by name.** On top of that list, every profile is judged against `FORBIDDEN_EVERYWHERE`: the statements a node must never print because nothing
established them (RFC-0.57-007).

---

## Where the markers are

**This page does not list them.** The list it had named markers by category (capability, IPC, MMIO, DMA); most of those names were not printed by any
code, and the ones that are printed had other names, so a reader looking for a marker from the page found none. The authority is:

- `tests/qemu/profiles/<category>.toml` — the markers the tier asserts (`expected_markers`), and what else it judges;
- `tests/qemu/artifacts/<category>/expected-markers.txt` — the same, as recorded by the last green run;
- `fjell_service_api::negative_markers` (`crates/fjell-service-api/src/lib.rs`) — the marker strings, one constant each; `fjell-neg-test` prints most of them, `fjell-init`'s `store_boot.rs` prints the `STORE` ones.

Some categories are asserted by a profile through lines other than `NEG:` markers: the sections below say which.

---

## Category: STORE

**Enforcement status (0.54, RFC-0.54-001):** `init` reads the store before
writing any of it and prints a marker below when it **finds** such a store.
Three release-gated tiers boot a disk the runner damaged before power-on:
`store` (a rejected mirror and a corrupt second record), `store-tail` (an append
cut short) and `store-refused` (both mirrors rejected over a log). No single disk
earns all five.

| Marker | Description |
|---|---|
| `NEG:STORE:CORRUPT_RECORD_REJECTED:PASS` | a corrupt committed record is rejected; it and what follows are kept, not used |
| `NEG:STORE:PARTIAL_TAIL_IGNORED:PASS` | partial tail record is not replayed |
| `NEG:STORE:BAD_SUPERBLOCK_MIRROR_REJECTED:PASS` | corrupt superblock mirror is not selected |
| `NEG:STORE:VALID_PREFIX_RECOVERED:PASS` | valid prefix up to corruption is recovered |
| `NEG:STORE:UNRECOVERABLE_REFUSED:PASS` | a store with no valid superblock that may not be formatted (a mirror declaring another version or layout, a non-zero log head, or a refused read) is left as it is; `init` stops |

---

## Boot control (no `NEG:` markers)

Since 0.55 (RFC-0.55-001) `init` reads both boot-control mirrors before it writes
either. Release-gated tiers assert the line the boot prints, with the
block's generation: `boot-control` (a blank disk booted twice: written, then
selected), `boot-control-only-a`, `boot-control-only-b`, `boot-control-stale`,
`boot-control-damaged` (the control: a new block and no selection),
`boot-control-unusable` (another version in both: nothing written), and, since
0.56 (RFC-0.55-003), `boot-control-interrupted-between` and
`boot-control-interrupted-during` (a write-back that stopped between the two
mirrors, and one that stopped part-way through the first write: each recovered
with no operator action), and, since 0.57 (RFC-0.57-005),
`boot-control-interrupted-second` (mirror A whole and mirror B torn, which is what
a write-back interrupted during its second write leaves: the only good copy is the
one the next write-back must not write over first, and the tier shows mirror B
written first). All but the first boot disks the runner stages and proves
before power-on. Each asserts what `bootctl` says it is deciding with — the
generation, and the tries left after this boot's — and `boot-control-unusable`
that it refuses the health report and the candidate-set probe. The probe's answer says *not yet*
(`BOOT_NOT_TOLD_YET`: `init` has not yet told `bootctl` what the boot found, so ask again) apart from *never*
(`REFUSED`: no usable block): `neg-test` asks again, a bounded number of times, on *not yet* alone, and on *never* prints
`NEG:UPGRADE:ACTIVE_SLOT_WRITE:NOT_APPLICABLE`, which `boot-control-unusable` expects. If there is a
block and it does not refuse the write, `bootctl` answers `BOOT_ACTIVE_SLOT_WRITE_NOT_REJECTED`, and every tier that runs the probe fails.

Since 0.56 `bootctl` writes what it decides back (a try consumed at the
handover, a confirmation, a rollback), both mirrors at the generation raised by
one, through a call on `storaged`, which writes only sectors 1 and 33 for
`bootctl`. **Since 0.57 (RFC-0.57-005) the mirror that is not the newest is
written first, then the newest**, so the console line names the order actually
used: `boot-control` and `boot-control-damaged` (a block `init` made names A the
newest) show `mirror B then mirror A`; `boot-control-only-b` and
`boot-control-interrupted-during` (B the newest), and `boot-control-stale`,
show `mirror A then mirror B`; `boot-control-interrupted-between` and
`boot-control-interrupted-second` show B first again. **`boot-control-only-a`
shows nothing written back**: its mirror B is of another version, and a copy
that was not understood is written over by nothing (E-176) — the tier asserts
the line that says so, with the reason (*was not understood*; the other reason,
*could not be read*, is held by a host test, since no profile stages a copy the
device refuses to read), and that no write-back line appears. The tiers that assert a generation therefore
assert the generation **after** those write-backs (`boot-control`'s second boot
selects generation 3: the first boot's try, then its confirmation). What they do
not cover: a handover from a sender other than `init`, which only host tests
send; and the rollback's reset, which **no tier can reach, and none imitates one**
(a node with a second confirmed slot is not staged by any profile) — host tests
hold that the rolled-back block, not the failure alone, is what reaches the disk,
and, since 0.57 (RFC-0.57-005 D6, E-177), that the machine resets for a rollback
only when at least one mirror holds it: over several boots, with a copy not
understood, one not read, and a disk that refuses every write, no reset is asked
for and the slot answered about is the running candidate.

---

## Category: UPGRADE

**Enforcement status:** the two markers below are emitted and asserted by the `upgrade` profile
(`tests/qemu/profiles/upgrade.toml`). **They do not exercise an update.** No node can be updated: nothing writes a second system image and
no slot has an image (row 42 of [v1.0 Known Limitations](../releasing/v1-limitations.md)). Each marker is a refusal by `bootctl`:
the first of a request that `neg-test` sends it, the second to confirm a slot whose health check the profile makes fail.

**There is no marker for a signature, and none for a release with none.** `NEG:UPGRADE:UNSIGNED_RELEASE_REJECTED` and
`NEG:UPGRADE:INVALID_SIGNATURE_REJECTED` rested on `verifyd`'s `VERIFY`, which compared 8 bytes of a 32-byte signature with zeros in
place of the rest, so it refused a genuine signature as well and the markers could not tell a verifier from a service that always says
no (E-191). The request and the markers were removed in 0.57 (RFC-0.57-002 Amendment 4). `verifyd` verifies nothing and answers every
request `REFUSED`; **no tier shows that a bad signature is recognised on a node**. They come back when the node verifies what it runs,
with a genuine signature that is accepted as their control.

| Marker | What is refused |
|---|---|
| `NEG:UPGRADE:ACTIVE_SLOT_WRITE_REJECTED:PASS` | `bootctl` refuses to set the *active* slot as the candidate; no image is written, the block's candidate-set is what is refused |
| `NEG:UPGRADE:HEALTH_FAILURE_NOT_CONFIRMED:PASS` | on a health failure of the last confirmed slot `bootctl` does not confirm and does not reset, because there is no other slot to fall back to |

---

## CI integration

Each category maps to:

- `tests/qemu/profiles/<category>.toml` — machine-readable marker list
- `cargo xtask qemu-negative <category>` — the runner
- the run's artefacts, `tests/qemu/artifacts/<category>/`, uploaded by CI as `qemu-negative-<category>`

The category list in `.github/workflows/ci.yml` is derived from the profiles (job `ci-negative-matrix`), not written there.
