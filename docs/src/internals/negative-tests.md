# Fjell OS — Negative Tests

**Produced by:** RFC 026 (also known as RFC-v0.1.x-003), landed in v0.1.2.  
**Status:** v0.1.2 baseline. Each v0.2 RFC extends this document.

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

CI checks for the marker using `cargo xtask qemu-negative <category>` (part of `test-all` tier 10–18).

A test that does **not** print the marker (timeout, panic, or
missing the line) causes CI to fail.

A test that prints `NEG:<CATEGORY>:<CASE>:FAIL` explicitly fails CI.

A test that prints `NEG:<CATEGORY>:<CASE>:DEFERRED` is counted as
a placeholder pass. The DEFERRED annotation is removed when the
test is fully implemented.

---

## Marker naming convention

```
NEG : <CATEGORY> : <CASE> : PASS | FAIL | DEFERRED
```

- `CATEGORY` is upper-case: `CAP`, `IPC`, `MMIO`, `DMA`,
  `STORE`, `UPGRADE`, `LEASE` (added by RFC 033), `USER_COPY`
  (RFC 039), `AUDIT` (RFC 039), `POLICY` (RFC 040), `EVIDENCE`
  (RFC 041), `SVC` (RFC 038).
- `CASE` is upper-case with underscores.
- `:PASS` means the test ran and the invalid operation was rejected.
- `:FAIL` means the test ran and the invalid operation was **not**
  rejected (this is a regression — it always fails CI).
- `:DEFERRED` means the enforcement is not yet implemented;
  this counts as placeholder-PASS per RFC 025.

As of v0.20.0 the fail-closed harness (`qemu_run.rs`) treats the
following as **forbidden markers** — the run fails even if every
expected marker matched:

```
NEG:HARNESS:WRONG_ERROR
NEG:HARNESS:UNEXPECTED_OK
TEST:FAIL
kernel panic
panicked at
```

Setup failures emit `NEG:HARNESS:SETUP_FAILED` (informational;
the missing expected marker already fails the run).

---

## Category: CAP (Capability)

**Enforcement status:** Fully enforced via `require_cap()` (RFC 031, v0.2). All markers in this category are real QEMU tests as of v0.19.0.

| Marker | Description | v0.1.x testable |
|---|---|---|
| `NEG:CAP:INVALID_HANDLE:PASS` | syscall with an out-of-range handle rejects | Partial |
| `NEG:CAP:GENERATION_MISMATCH:PASS` | stale generation in handle rejects | Partial |
| `NEG:CAP:MISSING_RIGHT:PASS` | call without required right rejects | Deferred to v0.2 |
| `NEG:CAP:REVOKED_LEASE:PASS` | use of a lease-revoked capability rejects | Deferred to v0.2 |
| `NEG:CAP:DROPPED_HANDLE:PASS` | use after `sys_cap_drop` rejects | Deferred to v0.2 |
| `NEG:CAP:WRONG_KIND:PASS` | wrong CapKind rejects | Deferred to v0.2 |
| `NEG:CAP:SCOPE_MISMATCH:PASS` | wrong ObjectScope rejects | Deferred to v0.2 |
| `NEG:CAP:STALE_AFTER_DROP:PASS` | stale handle after drop fails generation check | Deferred to v0.2 |
| `NEG:CAP:DROP_REVOKED_CAP:PASS` | drop of a revoked cap succeeds | Deferred to v0.2 |
| `NEG:CAP:CSpace_REUSE_AFTER_DROP:PASS` | grant/revoke/drop cycle does not exhaust CSpace | Deferred to v0.2 |
| `NEG:CAP:DROP_INVALID_HANDLE_REJECTED:PASS` | drop with invalid handle rejects | Deferred to v0.2 |

---

## Category: IPC

**Enforcement status:** Fully enforced via `require_cap()` (RFC 031, v0.2). All markers in this category are real QEMU tests as of v0.19.0.
Blocked-IPC wake/cancel lands in v0.2 (RFC 034).

| Marker | Description | v0.1.x testable |
|---|---|---|
| `NEG:IPC:SEND_WITHOUT_RIGHT:PASS` | `ipc_send` without SEND right rejects | Deferred to v0.2 |
| `NEG:IPC:CALL_WITHOUT_RIGHT:PASS` | `ipc_call` without CALL right rejects | Deferred to v0.2 |
| `NEG:IPC:REPLY_INVALID_CALL_ID:PASS` | reply with stale CallId rejects | Partial |
| `NEG:IPC:REPLY_AFTER_REVOKE:PASS` | reply after lease revoke rejects | Deferred to v0.2 |
| `NEG:IPC:BLOCKED_CALL_WAKES_ON_REVOKE:PASS` | blocked caller returns `LeaseRevoked` | Deferred to v0.2 |
| `NEG:IPC:BLOCKED_RECV_WAKES_ON_REVOKE:PASS` | blocked receiver wakes on revoke | Deferred to v0.2 |
| `NEG:IPC:LATE_REPLY_REJECTED:PASS` | reply after CallFrame cancellation rejects | Deferred to v0.2 |
| `NEG:IPC:TRY_RECV_EMPTY_RETURNS_WOULDBLOCK:PASS` | `ipc_try_recv` returns WouldBlock when empty | Partial |
| `NEG:IPC:TRY_RECV_WITHOUT_RIGHT:PASS` | `ipc_try_recv` without RECV right rejects | Deferred to v0.2 |

---

## Category: MMIO

**Enforcement status:** Not enforced at v0.1.2.  
MmioRegion capability ABI lands in v0.2 (RFC 035).

| Marker | Description | v0.1.x testable |
|---|---|---|
| `NEG:MMIO:MAP_WITHOUT_CAP:PASS` | `sys_mmio_map` without cap rejects | Deferred to v0.2 |
| `NEG:MMIO:MAP_RAM_REJECTED:PASS` | mapping RAM range via mmio_map rejects | Partial (RAM guard, RFC 005) |
| `NEG:MMIO:OFFSET_OUT_OF_RANGE:PASS` | offset + size beyond region rejects | Deferred to v0.2 |
| `NEG:MMIO:REVOKED_REGION_REJECTED:PASS` | revoked MmioRegion cap rejects | Deferred to v0.2 |

---

## Category: DMA

**Enforcement status:** Not enforced at v0.1.2.  
DmaRegion capability ABI lands in v0.2 (RFC 036).

| Marker | Description | v0.1.x testable |
|---|---|---|
| `NEG:DMA:ALLOC_WITHOUT_CAP:PASS` | `dma_alloc` without cap rejects | Deferred to v0.2 |
| `NEG:DMA:SIZE_TOO_LARGE:PASS` | DMA alloc > 1 page rejects | Deferred to v0.2 |
| `NEG:DMA:REVOKED_REGION_REJECTED:PASS` | revoked DmaRegion cap rejects | Deferred to v0.2 |
| `NEG:DMA:ZEROIZED_ON_EXIT:PASS` | DMA page is zeroized on task exit | Deferred to v0.2 |
| `NEG:DMA:QUARANTINE_TIMEOUT:PASS` | quarantine timeout fires audit event | Deferred to v0.2 |
| `NEG:DMA:QUARANTINED_PAGE_NOT_REUSED:PASS` | quarantined page not reused before zeroize | Deferred to v0.2 |

---

## Category: STORE

**Enforcement status (0.54, RFC-0.54-001):** `init` reads the store before
writing any of it and prints a marker below when it **finds** such a store.
Three release-gated tiers boot a disk the runner damaged before power-on:
`store` (a rejected mirror and a corrupt second record), `store-tail` (an append
cut short) and `store-refused` (both mirrors rejected over a log). No single disk
earns all five.

> **Corrected 2026-12-02, at the 0.53.0 cut (E-148).** This block read
> *"Testable at v0.1.2. Store corruption rejection **is part of** the M5 + M6
> recovery path."* No recovery path existed to be part of: until 0.53 nothing in
> the tree read a superblock, a record or the log. The row below each said `Yes`
> in a column headed *v0.1.x testable*, which was and is accurate — the false
> sentence was this header, which an eye skims as the section's status.

| Marker | Description | v0.1.x testable |
|---|---|---|
| `NEG:STORE:CORRUPT_RECORD_REJECTED:PASS` | a corrupt committed record is rejected; it and what follows are kept, not used | Yes |
| `NEG:STORE:PARTIAL_TAIL_IGNORED:PASS` | partial tail record is not replayed | Yes |
| `NEG:STORE:BAD_SUPERBLOCK_MIRROR_REJECTED:PASS` | corrupt superblock mirror is not selected | Yes |
| `NEG:STORE:VALID_PREFIX_RECOVERED:PASS` | valid prefix up to corruption is recovered | Yes |
| `NEG:STORE:UNRECOVERABLE_REFUSED:PASS` | a store with no valid superblock that may not be formatted (a mirror declaring another version or layout, a non-zero log head, or a refused read) is left as it is; `init` stops | From 0.54 |

---

## Boot control (no `NEG:` markers)

Since 0.55 (RFC-0.55-001) `init` reads both boot-control mirrors before it writes
either. Nine release-gated tiers assert the line the boot prints, with the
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
that it refuses the health report and the candidate-set probe.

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

**Enforcement status:** the four markers below are emitted and asserted by the `upgrade` profile
(`tests/qemu/profiles/upgrade.toml`). **They do not exercise an update.** No node can be updated: nothing writes a second system image and
no slot has an image (row 42 of [v1.0 Known Limitations](../releasing/v1-limitations.md)). Each marker is a refusal by one service of one
message that `neg-test` sends it, and the description says which.

| Marker | What is refused | v0.1.x testable |
|---|---|---|
| `NEG:UPGRADE:UNSIGNED_RELEASE_REJECTED:PASS` | `verifyd` answers `VERIFY_FAIL` to a verify request whose signature word is `0` | Yes |
| `NEG:UPGRADE:INVALID_SIGNATURE_REJECTED:PASS` | `verifyd` answers `VERIFY_FAIL` to a verify request with a non-zero signature word that does not verify | Yes |
| `NEG:UPGRADE:ACTIVE_SLOT_WRITE_REJECTED:PASS` | `bootctl` refuses to set the *active* slot as the candidate; no image is written, the block's candidate-set is what is refused | Yes |
| `NEG:UPGRADE:HEALTH_FAILURE_NOT_CONFIRMED:PASS` | on a health failure of the last confirmed slot `bootctl` does not confirm and does not reset, because there is no other slot to fall back to | Yes |

---

## v0.2 additions

The following categories are registered for v0.2 but contain no
markers in v0.1.2. Each category's profile exists with
`expected_markers = []` (placeholder per RFC 025).

| Category | Introducing RFC | Target |
|---|---|---|
| `NEG:LEASE:*` | RFC 033 | v0.2.0 |
| `NEG:USER_COPY:*` | RFC 039 | v0.2.0 |
| `NEG:AUDIT:*` | RFC 039 | v0.2.0 |
| `NEG:POLICY:*` | RFC 040 | v0.2.0 |
| `NEG:EVIDENCE:*` | RFC 041 | v0.2.0 |
| `NEG:SVC:*` | RFCs 037, 038 | v0.2.0 |

---

## CI integration

Each category maps to:

- `tests/qemu/profiles/<category>.toml` — machine-readable marker list
- `cargo xtask qemu-negative <category>` — CI runner
- Upload artefact: `tests/qemu/artifacts/negative-<category>/`

See `.github/workflows/ci.yml` §`ci-qemu-negative` for the
matrix definition and artefact paths.
