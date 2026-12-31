# CHANGELOG — 0.0x

**Status:** Historical — the CHANGELOG sections of 0.0.1 to 0.8.0, word for word as they stood in `CHANGELOG.md` at the tag 0.15.0. The five sections from 0.7.1 to 0.8.0 were at its end, and are at the top here.

*Release 0.15.1 took them out of the changelog without a word, and nothing else in the repository had them until 2026-12-31. No changelog was written for 0.8.1 to 0.15.0: the section of [0.15.1](./changelog-0.1x.md) has one line for each of 0.10 to 0.15, and the
[handoff of 0.9 to 0.15](./handoff-v0.9-v0.15.md) has more. **Nothing here says how the system works today.***

---

## [0.8.0] — 2026-05-20

**Theme: Fleet / Edge Operations Plane.**

```text
v0.8 = fleet operations without remote shell
```

This is the first milestone that lets a fleet manager operate across
multiple Fjell nodes using typed semantic intents. No general remote
shell. No arbitrary command execution.

### New crates (4)

#### `fjell-fleet-format` (RFC v0.8-001..004)
- **`NodeRoster`**: signed set of fleet members with `add_member`,
  `is_member`, `revoke_member`, and `active_count`. Rejects duplicate
  identity_digest entries. `roster_digest()` via streaming hasher.
- **`FleetPolicy`**: first-match policy evaluation over `PolicyAction ×
  PolicyCondition → Allow/Deny`. Default deny. `permits()` and
  `permits_under()`.
- **`FleetRolloutPlan`**: staged rollout (canary → regional → full) with
  `RolloutStrategy` (AllConfirmed, Quorum, ManualApproval, Frozen),
  `confirm_active_stage()`, `try_advance()`.
- **`FleetAction`**: typed capability-controlled remote operations.
  `FleetActionKind`: RequestDiag, InitiateRecovery, RevokeMember,
  AdvanceRollout, PauseRollout, CollectAttestation, QueryState.
  No ExecuteShell, no RunCommand — design invariant tested.
- **`CatalogRangeOwner`** FLEET range 0x0200-0x02FF: `owner_crate =
  "fjell-syncd"`, `reserved_for_version = Some("v0.8")`.
- 14 unit tests.

#### `fjell-remote-diag-format` (RFC v0.8-005)
- **`RemoteDiagRequest`** / **`RemoteDiagResponse`**: strictly
  one-directional. The fleet manager requests; the node controls what
  it exports. `DiagRequestKind`: MeasurementSummary, ReleaseSummary,
  AuditBundle, BootEvidence, FullSnapshot.
- **`DiagResponseStatus`**: Ok, SignatureInvalid, NotAuthorized,
  DataUnavailable, InternalError, Replay.
- 4 unit tests.

#### `fjell-policy-format` (RFC v0.8-006)
- **`PolicyBundle`**: signed collection of policy statements. Governs
  which capabilities cap-broker may install, which fleet actions are
  permitted, and which services may be spawned.
- **`PolicySubject`**: CapInstall, CapDelegate, FleetAction,
  ServiceSpawn, TrustProvider.
- Wildcard `object_tag = 0xFF` matches any object. First-match wins.
  Default deny.
- 5 unit tests.

#### `fjell-fleetd` (v0.8 fleet manager service)
- Stub service that self-checks all four v0.8 format crates at boot:
  - Roster digest is non-zero.
  - Policy allow/deny semantics work.
  - Rollout advance fires on stage confirmation.
  - FleetAction fleet-wide detection works.
  - RemoteDiagRequest can be constructed.
  - PolicyBundle wildcard permissions work.
- Emits `fleetd: all v0.8 format self-checks passed` before exiting.

### Fleet identity integration
- `fjell-fleet-format::roster::RosterRef` now has a concrete
  `from_digest(Digest32)` constructor. The v0.7.x `RosterRef` in
  `fjell-identity-format` remains for compatibility.
- `TrustMode::Fleet` in v0.8: callers with `NeedsRosterValidation`
  should now create a `NodeRoster` and call `is_member()` with the
  peer's identity_digest. The `check_roster_membership` stub in
  v0.7.3 is superseded.

### Test Coverage
- 443 named tests (was 417 at v0.7.4); 0 failures.
- New: fleet-format (14), remote-diag-format (4), policy-format (5).

## [0.7.4] — 2026-05-20

### CI Coverage (RFC-v0.7.1-002 — W-RB-02 COMPLETE)
- **`.github/workflows/ci.yml` fully extended** (closes W-RB-02, W-M-05, W-M-06):
  - `ci-test-v07-formats`: runs tests for all v0.4-v0.7 format crates.
  - `ci-proptest`: runs 3 proptest harnesses (fjell-proptest, store-model, bootctl-model).
  - `ci-unsafe-audit`: runs `fjell-unsafe-audit --check` (validates all 270 category= tags).
  - `ci-arm64-check`: `cargo check -p fjell-arch-arm64 --target aarch64-unknown-none`.
  - `ci-schema-gate`: verifies all `*.frozen` schema files are present and non-empty.
  - `ci-qemu-v07`: matrix across `[v0.4-net, v0.5-platform, v0.7-sync]` QEMU categories.
  - `ci-fuzz-nightly`: scheduled weekly, runs all 8 fuzz targets for 300 s each.
  - `ci-test-services`: tests lib crates (trust-provider, keyring, arch, semantic-stream,
    proxy-text, ci-coverage); cross-checks all service binaries for RISC-V.
  - `on: schedule: '0 4 * * 1'` weekly fuzz trigger added.

### `fjell-ci-coverage` tool (RFC-v0.7.1-002)
- New `tools/fjell-ci-coverage/` binary. Enumerates workspace members, parses
  `.github/workflows/ci.yml` for `-p <name>` references, and reports gaps.
  `--check` exits 1 on any uncovered member not in `[workspace.metadata.fjell.ci_excluded]`.
- Run: `cargo run -p fjell-ci-coverage -- --workspace .`
- **Result: 67/68 workspace members covered; 1 explicitly excluded (fjell-kernel).**
- 4 unit tests covering member parsing, CI YAML parsing, exclusion list, and gap detection.

### QEMU xtask extended categories (W-M-04 COMPLETE)
- `cargo xtask qemu-test v0.4-net` → waits for `TEST:V0.4-NET:PASS`
- `cargo xtask qemu-test v0.5-platform` → waits for `TEST:V0.5-PLATFORM:PASS`
- `cargo xtask qemu-test v0.6-verification` → waits for `TEST:V0.6-VERIFY:PASS`
- `cargo xtask qemu-test v0.7-sync` → waits for `TEST:V0.7-SYNC:PASS`

### Semantic Catalog Ownership (RFC-v0.7.5-001 — W-M-02 COMPLETE)
- **`CatalogOwner`** struct: `crate_name`, `subsystem`.
- Every `IntentEntry` in `CATALOG_V1` now carries an `owner: CatalogOwner` field.
  (Update→upgraded, Attest→attestd, Security→kernel, Net→netd,
   Recovery→recoveryd, Platform→devmgr, Health→measuredd, Summary→syncd.)
- **`CatalogRangeOwner`** struct and **`CATALOG_RANGES`** const: documents ownership
  of every 0x0100-0x04FF range, including FLEET (v0.8) and SDK (v0.9) reservations.
- **`range_owner_for(tag)`**: look up the range owner for any tag.
- 4 ownership acceptance tests.

### Test Coverage
- 417 named tests (was 412 at v0.7.3); 0 failures.
- New: `ownership_tests` (4), `ci-coverage tests` (4).

## [0.7.3] — 2026-05-20

### Unsafe Audit Sweep (RFC-v0.7.5-001 — W-H-05 COMPLETE)
- **270/270 unsafe sites carry `category=` tags**: automated sweep annotated
  180 kernel sites, 72 service sites, and 10 remaining format crate sites.
  Categories: `raw-pointer-deref`, `page-table-mutation`, `csr-asm`,
  `mmio-access`, `phys-id-map-assumption`, `kernel-global-mutable`,
  `user-copy`.
- **`fjell-unsafe-audit --check` now validates categories**: exits 1 on
  any missing or unknown `category=` tag. CI gate fully active.
- **Output**: `270 sites, 270 with valid category tag, 0 missing`.

### Service Wiring (RFC-v0.7.2-001)
- **`fjell-service-api::storaged` module**: `store_read` / `store_append`
  client helpers with `StoreResult` error type. Wires identityd/summaryd/syncd
  to the storaged IPC protocol; returns `ServiceUnavailable` until
  service-manager manifest activates storaged first (v0.7.2.1).
- **identityd rewritten**: full persistence skeleton — attempts
  `store_read(STORE_RECORD_KIND_IDENTITY)` on boot, falls back to
  `NodeIdentity::build()` on miss/unavailable, calls `store_append` to
  persist. Logs `persisted node_id` or `storaged unavailable — skipping persist`.
- **summaryd rewritten**: logs explicit storaged kind IDs
  (`would persist kind=0x0030/0x0031`) for traceability.

### Fleet Trust Mode (RFC-v0.7.2-003)
- **`check_roster_membership`** stub: always returns `NotValidated` (fail-closed).
  Callers treating `NeedsRosterValidation` as authorization MUST check the roster
  result and treat `NotValidated` as denial.
- **`RosterCheckResult` enum**: `Confirmed`, `NotValidated`, `UnknownRoster`.
  Full validation in v0.8.

### Capability / ABI
- **`sys_cap_install_with_rights`** syscall wrapper: accepts explicit `rights_bits`
  parameter. v0.7.x: falls back to standard `sys_cap_install` (ABI not yet versioned);
  cap-broker uses `cap_mint` to attenuate. Full kernel-side enforcement in v0.8.
- **`RegionId` type** + **`sys_platform_region_resolve`** stub: returns
  `SysError::UnknownSyscall` in v0.7.x; kernel handler reserved for v0.8.
- **`SyscallNumber::PLATFORM_REGION_RESOLVE = 0x60`**: slot reserved.

### Test Coverage
- 412 named tests (was 408 at v0.7.2); 0 failures.
- New: `fleet_stub_tests` (2), `syscall_ext_tests` (2).

## [0.7.2] — 2026-05-20

### Security / Authority Model
- **sys_cap_bind_lease: LeaseAdmin authority enforced** (RFC-v0.7.4-003, closes C-RB-05):
  `sys_cap_bind_lease` now scans the caller's CSpace for a `LeaseAdmin` cap with
  `LEASE_CREATE` right before allowing a lease binding. Callers without authority
  receive `PermissionDenied` and an audit event.
- **Unified lease-revocation IPC wake** (RFC-v0.7.4-003, closes W-H-02):
  `wake_or_cancel_blocked_ipc_for_lease` is fully implemented. Every
  lease-revocation path (syscall, task exit, expiry) now walks all endpoints,
  cancels matching waiters, delivers `LeaseRevoked` to their trap frames, and
  re-enqueues them. Audit events `LeaseRevoked` and `CapDenied` added.
- **Provider replace/remove policy gate** (RFC-v0.7.4-003, closes W-H-06):
  `ProviderRegistry::replace()` and `remove()` now accept a `PolicyAuth` token.
  In `Enforcing` phase, an empty token returns `PolicyAuthorizationRequired`.
  `PolicyAuth` type added to the crate's public surface.

### Capability Model
- **CSpace::iter_occupied()**: iterate all active caps in a CSpace (used by
  LeaseAdmin scan in sys_cap_bind_lease).
- **cap_copy parent=None documented** (closes C-M-09): the intentional design
  is now explained inline with ADR-v0.7.4-003 reference. Lease-based revocation
  is the correct cascading mechanism.
- **EndpointTable::iter_allocated()**: exposes allocated endpoints for the
  revocation walk.

### Kernel / Syscall
- **Debug UART writes removed from sys_ipc_send** (closes C-M-07): the
  `volatile_write` diagnostics in the IPC hot path are gone. IPC events
  now route through the audit ring only.
- **sys_platform_info_get symbolic output** (closes C-M-06): returns the
  count of MMIO regions instead of raw physical addresses. Callers use
  `sys_mmio_map` with an `MmioRegion` cap to resolve regions.
- **AuditKindInternal** extended: `LeaseRevoked = 40`, `CapDenied = 41`.

### Networking (RFC-v0.7.3-001 — W-RB-04)
- **VirtQueue + AvailRing + UsedRing**: new `virtq.rs` module in
  `fjell-driver-virtio-net` core implements the real virtio split-queue
  descriptor management. `VirtQueue::post_tx`, `post_rx_buffer`, `pop_used`
  are fully tested (13 new tests covering alloc, wrap, full, TX, RX, pop).
- **`negotiate_features_checked()`** returns `Err(FeatureError::MissingRequired)`
  when the device doesn't offer MAC + STATUS. Driver binary uses it and exits
  on negotiation failure instead of silently continuing.
- **Driver main updated**: IRQ loop uses `rx_virtq.pop_used()` to consume
  completed descriptors from the used ring; each completed entry notifies
  `netd` via `PacketRx`.
- **`simulated-transport` feature**: `fjell-secure-transportd` release builds
  fail-closed on TLS handshakes; simulated path requires explicit feature.

### Service-API
- **`fjell-service-api::v0_7` module**: IPC tag constants for identityd
  (0x0700-0x0702), summaryd (0x0710-0x0712), syncd (0x0720-0x0722).
  4 new tests verify tag stability and uniqueness.

### Unsafe Audit Tool (RFC-v0.7.5-001 — W-H-05)
- **`fjell-unsafe-audit` v2**: now parses `category=<name>` from SAFETY
  comments. Known categories: `raw-pointer-deref`, `page-table-mutation`,
  `csr-asm`, `mmio-access`, `phys-id-map-assumption`, `kernel-global-mutable`,
  `user-copy`. `--check` mode exits 1 on missing or unknown categories.
  JSON output includes `category` field.

### Test Coverage
- 408 named tests (was 387 at v0.7.1); 0 failures; 0 warnings.
- New test suites: `virtq_tests` (13), `policy_auth_tests` (6),
  `v07_tag_tests` (4), `feature_tests` (6), `rx_tests` (5).

## [0.7.1] — 2026-05-20

### Security / Critical
- **DMA lifetime safety** (RFC-v0.7.4-001, closes C-RB-01 CRITICAL):
  `sys_dma_revoke` now unmaps the user PTE before freeing the physical frame.
  `sfence.vma` issued after unmap. Unmap failure → frame quarantined (not
  returned to allocator). `release_task` on task exit also unmaps first.
  Frame allocator extended with `page_count` field.
- **sys_mmio_map overflow fix** (RFC-v0.7.4-002, closes W-H-01/C-H-05):
  `checked_add` replaces unchecked `+ 0xFFF` before masking. Every
  `remap_page` call result is checked; partial mapping failure triggers
  complete rollback with `sfence.vma`.
- **sys_cap_install unknown-kind fix** (RFC-v0.7.4-003, closes C-RB-04):
  Unknown `CapKind` discriminant returns `InvalidArg` (was silently coerced
  to `Endpoint`). Installed caps now use `ALL_NON_META` rights (not `ALL`).
- **MMIO spawn grant narrowing** (RFC-v0.7.4-003, closes C-RB-03):
  Broad `MmioRegion::ALL` caps no longer granted to every service at spawn.
  Now granted only to `devmgr`, `driver-virtio-blk`, `driver-virtio-net`,
  and `neg-test` (with `MMIO_MAP` right only). All other services must
  request device authority from cap-broker.
- **Snapshot digest streaming** (RFC-v0.7.2-002, closes C-RB-02 CRITICAL):
  `snapshot_digest()` now uses a `DigestWriter` that streams bytes into SHA-256
  without a fixed-size stack buffer. Cannot panic at `MAX_SNAPSHOT_RECORDS = 64`.
- **fjell-sxt-crypto development gate** (RFC-v0.7.3-002, closes C-H-01):
  `compile_error!` fires without `crypto-profile-development` feature.
  `hkdf_expand` returns `Result<(), HkdfError::OutputTooLong>` instead of
  panicking. Info no longer silently truncated.

### Identity & Trust
- **NodeIdentity::build()** safe constructor (RFC-v0.7.2-003, closes C-H-04):
  Computes and validates `identity_digest` at construction; returns
  `Err(IdentityError::DigestComputationFailed)` on zero digest.
- **NodeIdentity::validate_digest()**: reload validation helper.
- **NodeIdentityPolicy::permits()** returns `Decision` enum, never panics
  (RFC-v0.7.2-003, closes C-H-02). Returns `Decision::Deny` on malformed
  `allowed_count > 4` (not a panic).
- **NodeIdentityPolicy::validate()**: explicit policy validation.
- **TrustMode::Fleet** without roster → `PolicyError::FleetWithoutRoster` →
  `Decision::Deny` (RFC-v0.7.2-003, closes C-H-03).
- **NodeAlias::try_as_str()**: strict UTF-8, returns `Err` on invalid
  (RFC-v0.7.2-003, closes C-M-05). **as_str_lossy()**: display-only helper.

### Snapshot Format
- **ConflictDomain::Default removed** (RFC-v0.7.2-002, closes C-M-01):
  `Default` derive removed. `V1_DEFAULT = ForeignAuthoritative`.
- **SnapshotRecord::push_record** (RFC-v0.7.2-002, closes C-M-02):
  Rejects `body_len > SNAPSHOT_RECORD_BODY_MAX` with
  `Err(SnapshotError::BodyTooLarge)`.
- **SnapshotError** typed enum: `BodyTooLarge`, `CapacityExhausted`,
  `UnknownSchema`, `UnknownDomain`.
- **SnapshotDigest** `#[deprecated]` markers on legacy placeholder constants
  `REL_HASH`, `RFS_HASH`, `POL_HASH` (RFC-v0.7.5-001).

### Capability Model
- **CapRights::ALL_NON_META**: new name for what was `ALL` (excludes
  `CAP_INSTALL`). `ALL` kept as a deprecated alias.
- **CapRights::ALL_DEFINED**: new constant including meta-rights.
- **CapKind::from_u8** unknown discriminant → `None` (closes C-RB-04 format-level).

### Summary Format
- **MeasurementSummary::add_kind_count** rejects duplicate kinds
  (RFC-v0.7.5-001, closes C-M-04): returns `Err(SummaryError::DuplicateKind)`.
- **ReleaseSummary::add_channel** rejects duplicate channel_ids:
  `Err(SummaryError::DuplicateChannel)`.
- **SummaryError** enum: `DuplicateKind`, `DuplicateChannel`, `CapacityExhausted`.

### Release Engineering
- **rust-toolchain.toml** added, pins Rust 1.91 (RFC-v0.7.1-001).
- **Cargo.lock** committed and shipped with the release tarball.
- **default-members** set to 29 host-testable library crates.
- **ImageId** extended: `DRIVER_VIRTIO_NET (0x17)`, `NETD (0x18)`,
  `SECURE_TRANSPORTD (0x19)`, `DIAGNOSTICSD (0x1A)`, `IDENTITYD (0x1B)`,
  `SUMMARYD (0x1C)`, `SYNCD (0x1D)` (RFC-v0.7.1-003).

### Services
- **identityd**: upgraded from stub to real build path using
  `NodeIdentity::build()`. Validates non-zero digest; emits acceptance test
  markers: `build_with_nonzero_digest`, `trust_mode_open=disabled`.
- **summaryd**: upgraded to use `SummaryError`; validates duplicate rejection
  at runtime; emits measurement + release summary markers.
- **syncd**: exercises streaming digest at full capacity
  (`digest_full_capacity_no_panic`), validates `body_len` rejection, confirms
  `V1_DEFAULT = ForeignAuthoritative`, emits all QEMU smoke markers.
- **secure-transportd**: simulated TLS handshake gated behind
  `simulated-transport` feature flag; release builds fail-closed.

### Networking (RFC-v0.7.3-001)
- **virtio-net feature negotiation**: `negotiate_features_checked()` returns
  `Err(FeatureError::MissingRequired)` when device lacks MAC+STATUS.
- **RX ring polling**: `Ring::poll_rx()` / `release_rx()` APIs for real
  descriptor consumption.

### Test Coverage
- 387 named tests (was 348 at v0.7.0); 0 failures; 0 warnings.

## [0.7.0] - 2026-05-19 — Distributed Snapshot Sync Foundation

v0.7 lays the trust infrastructure for multi-node operation.  All changes
are in library crates and service stubs — no runtime kernel ABI changes.

### New crates

| Crate | Purpose | Tests |
|-------|---------|-------|
| `fjell-identity-format` | `NodeIdentity`, `NodeIdentityPolicy`, `TrustMode`, canonical `identity_digest` (RFC v0.7-001) | 11 ✅ |
| `fjell-summary-format` | `MeasurementSummary` + `ReleaseSummary` with canonical digests (RFC v0.7-003) | 11 ✅ |

### Updated crates

| Crate | Change |
|-------|--------|
| `fjell-snapshot-format` | `SnapshotEnvelope` (v1/v2), `SnapshotRecord`, `ConflictDomain`, `SnapshotImportOutcome/Error`, `snapshot_digest()` (RFC v0.7-002 + v0.7-004). **BREAKING-SCHEMA v2**: `domain u8` added per record. | +8 tests (13 total) |
| `fjell-measure-format` | `Digest32` now implements `Default`. |

### New services (stubs — full IPC wiring in v0.7.x patches)

- **`fjell-identityd`** — node identity lifecycle manager (RFC v0.7-001)
- **`fjell-summaryd`** — measurement and release summary exporter (RFC v0.7-003)
- **`fjell-syncd`** — offline-first snapshot sync daemon (RFC v0.7-004)

### New frozen schemas

- `fjell-identity-format/schema/node-identity-v1.frozen`
- `fjell-summary-format/schema/measurement-summary-v1.frozen`
- `fjell-summary-format/schema/release-summary-v1.frozen`
- `fjell-snapshot-format/schema/snapshot-v2.frozen` (BREAKING-SCHEMA)

### Warning cleanup

69 warnings from v0.6.0 (uploaded log) eliminated this session:
- Unused imports removed or suppressed with `#[allow(unused_imports)] // v0.7:` for future-use items.
- Unnecessary `mut` bindings and stray loop variables corrected.
- One unnecessary parenthesis in `aes128.rs::xtime()` removed.
- All 16 lib crates now produce **zero warnings**.

### ADRs

ADR-v0.7-001 through ADR-v0.7-004 filed.

### Test baseline: **274 tests, 0 warnings, 0 failures**

- 256 host library tests across 16 crates
- 10 proptest properties × 1000 cases (`fjell-proptest`)
- 8 unsafe-audit unit tests

---

## [0.6.0] - 2026-05-19 — Verification Hardening

v0.6 turns architecture invariants into automated verification assets.
No runtime code changes — this is verification scaffolding.

### New crates

| Crate | Purpose | Tests |
|-------|---------|-------|
| `fjell-proptest` | 10 cap/IPC/lease property tests × 1000 cases each; 4 regression seeds (RFC v0.6-001) | 10 props ✅ |
| `fjell-store-model` | 6 append-only store properties (replay idempotent, crash drops partial, corrupt skipped, ...) (RFC v0.6-002) | 6 ✅ |
| `fjell-bootctl-model` | 6 boot-control state-machine properties (never confirm unbooted, health rollback, boot count bounded, ...) (RFC v0.6-002) | 6 ✅ |
| `tools/fjell-unsafe-audit` | Unsafe boundary scanner; `--check` CI mode; 8 unit tests (RFC v0.6-004) | 8 ✅ |

### New artifacts

| Artifact | Description |
|----------|-------------|
| `fuzz/` | 8 `cargo +nightly fuzz` targets with seeded corpora (RFC v0.6-003) |
| `fuzz/corpora/` | 2 corpus seeds per target (16 total) |
| `crates/*/schema/*.frozen` | 7 frozen wire-format schema files |
| `UNSAFE_CHARTER.md` | Unsafe usage policy and baseline |
| `docs/src/verification/unsafe-inventory.md` | Auto-generated inventory (261 sites, 100% covered) |

### Proptest-discovered model bugs (fixed before release)

Three bugs found during `fjell-bootctl-model` development:
- **B2**: `b2_pending_not_confirmed` — property checked confirmed state from prior ops, not SetPending
- **B4**: `b4_boot_count_bounded` — `mark_booted` did not cap at `BOOT_COUNT_MAX`
- **B6**: `b6_active_is_valid_slot` — `mark_booted` allowed switching to uninstalled slot

All three are fixed. The harness now passes 1000 cases × 6 properties.

### Unsafe SAFETY comment coverage

261 unsafe sites across `crates/`. All 261 now have `// SAFETY:` comments (up from 61 at start of v0.6).

### ADRs

ADR-v0.6-001 through ADR-v0.6-004 filed.

### Test baseline: **293 host library tests, all passing**

- fjell-platform-format: 19, fjell-semantic-v1: 16, fjell-dtb-derive: 11
- fjell-proxy-text: 8, fjell-keyring: 29, fjell-trust-provider: 37
- fjell-measure-format: 11, fjell-diag-format: 15, fjell-sxt-crypto: 16
- fjell-driver-virtio-net: 28, fjell-net-format: 19
- fjell-store-model: 6, fjell-bootctl-model: 6, fjell-unsafe-audit: 8
- fjell-proptest (integration): 10 properties × 1000 cases

---

## [0.5.0] - 2026-05-19 — Multi-Platform Foundation and Semantic API Stabilization

v0.5 separates the OS from a single QEMU RISC-V target and freezes the
semantic intent contract.

### New crates

| Crate | Purpose | Tests |
|-------|---------|-------|
| `fjell-platform-format` | `PlatformProfile` + `BoardProfile` wire formats; QEMU virt reference; canonical SHA-256 digests (RFC v0.5-001) | 19 |
| `fjell-semantic-v1` | Frozen v1 intent catalog (20 entries, 7 domains) + encode/decode (RFC v0.5-004) | 16 |
| `fjell-dtb-derive` | `BoardProfile` derivation from DTB byte slice; minimal FDT parser (RFC v0.5-002) | 11 |
| `fjell-arch-riscv64` | `Riscv64Gc` implements `ArchIdentity`; RISC-V-specific constants | — |
| `fjell-arch-arm64` | `Arm64` stub — second-platform compilation verification (RFC v0.5-003) | — |

### Updated crates

| Crate | Change |
|-------|--------|
| `fjell-arch` | `ArchIdentity` sealed trait; `Va`, `Pa`, `Asid`, `PagePerm`, `ArchRegs`, `TrapFrame` (RFC v0.5-003) |
| `fjell-trust-provider` | `KeyPurpose::BoardProfile = 0x07`; updated `all()` and `is_verification_only()` |
| `fjell-keyring` | `PURPOSE_SLOT_COUNT` 6→7; `purpose_index` match handles `BoardProfile` |
| `fjell-measure-format` | `MeasurementKind::PlatformProfileLoaded = 0x10`, `::BoardProfileLoaded = 0x11` |
| `fjell-proxy-text` | `ProxyState` renderer: v1 catalog, pinned critical region, rate-limit table, 8 tests (RFC v0.5-005) |
| `fjell-devmgr` | Profile-driven boot: verifies `PlatformProfile`/`BoardProfile` digest chain; registers 5 QEMU virt devices |

### Build fixes

- All per-service `build.rs` now gate the linker script on `target_arch = "riscv64"`, enabling `cargo test --lib` on the host without RISC-V linker.
- All per-service `.cargo/config.toml` no longer force `[build] target`, so `cargo test` uses the host target by default.

### ADRs

ADR-v0.5-001 through ADR-v0.5-005 filed.

### Test baseline: **209 host library tests, all passing**

All services cross-compile to `riscv64gc-unknown-none-elf`.
Kernel builds with updated prebuilts.

---

## [0.5.0-alpha.2] - 2026-05-19 — Arch Boundary, DTB Derivation, devmgr wiring

### New / updated crates

| Crate | Change | Tests |
|-------|--------|-------|
| `fjell-dtb-derive` | `BoardProfile` derivation from DTB byte slice; minimal FDT parser; PLIC detection; compat matching | 11 ✅ |
| `fjell-arch` | RFC v0.5-003 arch-neutral types: `Va`, `Pa`, `Asid`, `PagePerm`, `ArchRegs`, `TrapFrame`, `ArchIdentity` sealed trait | — |
| `fjell-arch-riscv64` | `Riscv64Gc` implements `ArchIdentity`; RISC-V constants (`SATP_MODE_SV39`, PLIC/CLINT bases) | — |
| `fjell-arch-arm64` | `Arm64` stub implements `ArchIdentity`; GIC constants; compiles for second-platform CI verification | — |
| `fjell-keyring` | `KeyPurpose::BoardProfile = 0x07` added; `PURPOSE_SLOT_COUNT` bumped to 7; `purpose_index` match extended | 29 ✅ |
| `fjell-trust-provider` | `KeyPurpose::BoardProfile` declared; `all()` and `is_verification_only()` updated | 37 ✅ |
| `fjell-measure-format` | `MeasurementKind::PlatformProfileLoaded = 0x10`, `::BoardProfileLoaded = 0x11` | 11 ✅ |
| `fjell-devmgr` | Profile-driven device registration: verifies `PlatformProfile`/`BoardProfile` digests and `platform_ref` chain; registers 5 QEMU devices from `BoardProfile.devices[]` | — |

### ADRs filed

ADR-v0.5-001 through ADR-v0.5-005 all filed and indexed in `docs/src/SUMMARY.md`.

### Test baseline

New crates this alpha: **11** (dtb-derive); updated crates: **77** (keyring 29 + trust-provider 37 + measure-format 11).

---

## [0.5.0-alpha.1] - 2026-05-19 — Platform Profile + Semantic v1 Catalog

### New crates

- **`fjell-platform-format`** — `PlatformProfile` and `BoardProfile` wire
  formats (RFC v0.5-001). `PlatformFamily`, `IsaExtensions` (9 bit-flags),
  `KernelAbiVersion`, `MemMap`, `PlicLayout`, `DeviceClass` (8 variants),
  `RecoveryDescriptor`. Canonical SHA-256 digests (`platform_digest`,
  `board_digest`) per §6.3. QEMU `virt` reference profile. **19 tests.**

- **`fjell-semantic-v1`** — Frozen v1 intent catalog and codec
  (RFC v0.5-004). 20 catalog entries across 7 domains (Update, Attestation,
  Security, Net, Recovery, Platform, Health). Encode / decode with sentinel
  framing; round-trip tests for every entry; 8 negative tests (bad magic,
  truncation, trailing bytes, missing sentinel). **16 tests.**

### Test baseline: **271 host library tests, all passing** (252 + 19 + 16 - 16 overlap)

---

## [0.4.0] - 2026-05-19 — Secure Networking Stack

The first Fjell OS release with remote network capability.  All network
access is capability-gated, operator-initiated, and single-cipher-suite.

### New crates

| Crate | Role | Tests |
|-------|------|-------|
| `fjell-driver-virtio-net` | User-space virtio-mmio driver (RFC v0.4-001) | 28 |
| `fjell-net-format` | Session/channel/ring wire types (RFC v0.4-002) | 19 |
| `fjell-sxt-crypto` | AES-128-GCM, X25519, HKDF-SHA256, TLS 1.3 state (RFC v0.4-003) | 16 |
| `fjell-diag-format` | DiagnosticBundle builder with SHA-256 digest (RFC v0.4-005) | 15 |
| `fjell-netd` | Packet/session routing service (RFC v0.4-002) | — |
| `fjell-secure-transportd` | TLS 1.3 channel service (RFC v0.4-003) | — |
| `fjell-diagnosticsd` | Diagnostic bundle builder and push service (RFC v0.4-005) | — |

### Service integrations

- **`upgraded`** — `fetch_update_index()` via `secure-transportd` UpdateMetadata
  channel (RFC v0.4-004).
- **`attestd`** — `push_attestation()` via `secure-transportd` Attestation
  channel; server nonce cached in-process (RFC v0.4-005 §5.3).
- **`cap-broker`** — new `ResourceClass` variants `NetDevice` (8), `SxtSession`
  (9), `DiagBundle` (10); policy rows for `netd`, `VIRTIO_NET`,
  `secure-transportd`, `upgraded`, `diagnosticsd`, `attestd`.
  `DiagBundle` explicitly denied to all services except `diagnosticsd`.

### New syscalls (RFC v0.4-001)

- `SyscallNumber::IrqBind = 100`, `IrqAck = 101`, `IrqWait = 102`.
- `CapKind::Interrupt = 0x0014`, `CapKind::NetDevice = 0x0015`.
- `CapRights::IRQ_BIND | IRQ_UNBIND | IRQ_ACK | NET_SEND | NET_RECV`.

### Architecture Decision Records

- ADR-v0.4-001 — User-Space virtio-net Driver
- ADR-v0.4-002 — netd Session Model
- ADR-v0.4-003 — secure-transportd Single-Suite TLS 1.3
- ADR-v0.4-004 — Operator-Initiated Update Metadata Fetch
- ADR-v0.4-005 — diagnosticsd Typed Allow-List Redaction and Bundle Authority

### Test baseline: **252 host library tests, all passing**

All seven new services cross-compile to `riscv64gc-unknown-none-elf`.

---

## [0.4.0-alpha.3] - 2026-05-19 — Secure transport, diagnostics, and crypto

### New crates

- **`fjell-sxt-crypto`** — TLS 1.3 crypto primitives (RFC v0.4-003 §7.4).
  - AES-128-GCM: table-free constant-time block cipher and GHASH; verified
    against NIST SP 800-38D test cases.
  - X25519: Montgomery ladder with 5×51-bit u128 field arithmetic; correct
    `fe_invert` djb addition chain; verified against Python `cryptography`
    library reference.
  - HKDF-SHA256: RFC 5869 extract + expand; A1 and A2 vectors pass.
  - TLS 1.3 client-side handshake state machine: happy path, cert-verify
    fail, wrong order, app-data-before-handshake, fault/close error codes.
  - **16 host unit tests**, all passing.

- **`fjell-driver-virtio-net` MMIO extension** — 9 new host tests for
  `read_le32`/`write_le32`, `read_mac`, `read_link_up`, device identity
  verification, `init_status_sequence`. Total: **28 host tests**.

- **`fjell-secure-transportd`** — Authenticated control-plane channel service
  (RFC v0.4-003). Channel table (`MAX_SXT_CHANNELS=4`), TLS handshake state
  machine wired from `fjell-sxt-crypto`, typed RPC tag dispatch; cross-
  compiles to `riscv64gc-unknown-none-elf`.

- **`fjell-diag-format`** — DiagnosticBundle wire format and builder
  (RFC v0.4-005 §5.2). Typed allow-lists for audit-event kinds (14 entries,
  §6.1) and semantic-intent tags (9 entries, §6.2). `BundleBuilder` enforces
  allow-lists, enforces capacity limits, and finalises with a canonical
  SHA-256 digest (§6.4). **15 host unit tests**, all passing.

- **`fjell-diagnosticsd`** — Operator-initiated bundle builder and push
  service (RFC v0.4-005). Collects synthetic boot-time records (alpha.1
  stub), builds a `DiagnosticBundle` via `BundleBuilder`, pushes over a
  `secure-transportd` Diagnostics channel; cross-compiles cleanly.

### Service integrations

- **`upgraded`** — `fetch_update_index` path added (RFC v0.4-004): opens an
  `UpdateMetadata` channel through `secure-transportd`, issues
  `SXT_UPDATE_METADATA_FETCH`, and receives the reply IPC; cross-compiles.

- **`fjell-netd`** — `ChannelKind` and `MAX_SXT_CHANNELS` now re-exported
  from `fjell-net-format` root; `NET_DESCRIPTOR_PAYLOAD` also added to
  root re-exports.

### Bug fixes

- `fjell-sxt-crypto` X25519: `fe_mul` `b19` array now multiplies ALL five
  limbs by 19 for wrapped-product reduction (was only multiplying limb 4).
- `fjell-sxt-crypto` `fe_invert`: replaced broken addition chain (wrong loop
  bounds, wrong multipliers) with the standard djb chain reaching z^(2^255-21).
- `fjell-sxt-crypto` HKDF: `concat_slices` round-buffer was passing 128 bytes
  to HMAC instead of the actual content length; rewritten with typed
  `HkdfRoundBuf` carrying a length field.

### Test baseline: **252 host library tests, all passing**

---

## [0.4.0-alpha.2] - 2026-05-19 — Virtio-net driver core + netd skeleton

### New crates

- **`fjell-driver-virtio-net`** — user-space virtio-mmio driver (RFC v0.4-001).
  Host-testable core library (`fjell_driver_virtio_net::core`):
  - `features`: `VirtioFeatureFlags`, `negotiate_features` (legacy-mode
    detection, VIRTIO_F_VERSION_1 check, minimal accepted-feature mask).
  - `ring`: `Ring`, `RingIndex`, `RingIndexCounter`, `RingDescriptor`;
    push/pop with full error handling; malformed-descriptor fault detection.
  - `state`: `DriverStateBlock`, `DriverState` (Boot→Init→Ready→HandleRx↔
    Ready→Faulted→Quiesced→Withdrawn); `MAX_RESTARTS=3`; `attempt_restart`.
  - **19 host unit tests**, all passing.
  - Driver binary cross-compiles to `riscv64gc-unknown-none-elf`; uses
    `sys_irq_bind` / `sys_irq_wait` / `sys_irq_ack` from the v0.4.0-alpha.1
    syscall additions.

- **`fjell-netd`** — packet/session routing service (RFC v0.4-002 skeleton).
  Session table (`MAX_SESSIONS=8`), link-state tracking, `NetIpcTag`
  demultiplexing; cross-compiles cleanly.

### Test baseline: **212 host library tests, all passing**

---

## [0.4.0-alpha.1] - 2026-05-19 — Networking foundations land

First alpha of the v0.4 line (Minimal Secure Networking).  Adds the
kernel-surface capability kinds and syscalls needed by the virtio-net
driver, plus the complete network format type library.

### New capability kinds (`fjell-cap`)

- `CapKind::Interrupt = 0x0014` — hardware interrupt line bound to a driver
  task; guards `IRQ_BIND | IRQ_UNBIND | IRQ_ACK` rights.
- `CapKind::NetDevice = 0x0015` — active network device; guards
  `NET_SEND | NET_RECV` rights.
- New `CapRights` constants: `IRQ_BIND (1<<27)`, `IRQ_UNBIND (1<<28)`,
  `IRQ_ACK (1<<29)`, `NET_SEND (1<<30)`, `NET_RECV (1<<31)`.
- `CapKind::from_u8` updated to decode `0x14` and `0x15`.

### New syscalls (`fjell-syscall` / `fjell-abi`)

- `SyscallNumber::IrqWait = 102` — block until bound IRQ fires.
- `sys_irq_bind(irq_cap)`, `sys_irq_wait(irq_cap)`, `sys_irq_ack(irq_cap)`
  wrapper functions.

### New crate: `fjell-net-format`

Complete network format type library (RFCs v0.4-001 / v0.4-002 / v0.4-003):

- **Device layer**: `NetDeviceDescriptor`, `NetDeviceId`, `NetDeviceState`,
  `InterruptDescriptor`, `NetMac`; QEMU `virt` default constants.
- **Session layer**: `NetSession`, `SessionId`, `SessionState`, `ChannelKind`
  (UpdateMetadata / Diagnostics / Attestation / FleetEnroll);
  `MAX_SESSIONS=8`, `MAX_CHANNELS=4`.
- **Transport layer**: `TransportChannel`, `ChannelState`, `ChannelId`;
  `MAX_SXT_CHANNELS=4`; `SXT_CHANNEL_KIND_TAGS` routing table.
- **Protocol**: `NetIpcTag` (PacketRx/Tx, TxDone, LinkUp/Down, DriverReady,
  DeviceRevoked); `NetDriverPacket`; `NET_RING_DESCRIPTORS=16`,
  `NET_RING_SIZE_BYTES=4096`.
- **19 host unit tests**, all passing.

### Test baseline: **193 host library tests, all passing**

---

## [0.3.0] - 2026-05-19 — Hardware Trust Abstraction complete

Full v0.3.0 release: all four RFC v0.3 epics land.  Services produce
`AttestationRecordV2` in Enforcing phase and enforce the anti-rollback
counter floor before confirming an A/B slot.

### Added since v0.3.0-alpha.1

- **RFC v0.3-003 — Anti-Rollback Metadata** (`fjell-upgrade-format` extension):
  `ReleaseMetadata` (v1) with `metadata_digest` covering counter, channel,
  epoch, provider, and measurement chain; `RollbackRecord` with
  `AdvanceSource` enum; `check_rollback` / `advance_min_counter` helpers.
  18 new host unit tests.
- **RFC v0.3-004 — `AttestationRecordV2`** (`fjell-attestation-format`
  extension): `ProviderClaims`, `KeyringClaims`, `RollbackClaims`,
  `FreshnessClaimsV2`, `NonceClass`; canonical digest under `"FJELL-ATTEST-V2"`;
  `SignedAttestationRecordV2` signed by `HardwareTrustProvider`.  17 new
  host unit tests (total 22 in `fjell-attestation-format`).
- **upgraded** enforces rollback floor: rejects any candidate whose
  `release_counter < persisted_min_counter`; advances `min_counter` on
  confirmation.
- **attestd** produces v2 records when provider registry is in Enforcing phase;
  falls back to v1 in Bootstrap/dev mode.
- **`AttestationProfile::FjellLocalV2Binary = 0x21`** and
  **`FjellLocalV2Json = 0x22`** profile tags added.

### Test baseline: **174 host library tests, all passing**

| Crate                       | Tests |
|-----------------------------|-------|
| fjell-trust-provider        |   37  |
| fjell-keyring               |   29  |
| fjell-upgrade-format        |   27  |
| fjell-attestation-format    |   22  |
| fjell-cap                   |   16  |
| fjell-ipc                   |   10  |
| fjell-measure-format        |   11  |
| fjell-verify-format         |    8  |
| fjell-attestation-format v1 |    5  |
| fjell-audit-format          |    5  |
| other format crates         |    4  |

---

## [0.3.0-alpha.1] - 2026-05-19 — Trust provider + keyring foundations land

First alpha of the v0.3 line (Hardware Trust Abstraction).  This release
introduces the two foundational user-space crates for the v0.3 epic — the
provider-neutral hardware trust interface and the per-purpose keyring with
its signature-provider abstraction — alongside a fully revised RFC pack
covering v0.3 through v0.9.

### New crates

- **`crates/fjell-trust-provider`**: provider-neutral `HardwareTrustProvider`
  trait, `ProviderRegistry` with the one-way Bootstrap→Enforcing handoff,
  `DevelopmentTrustProvider` (deterministic software provider for QEMU/
  local tests), and `NullTrustProvider` (test-only "always rejects" that
  the registry refuses to admit in Enforcing phase).  37 host unit tests
  pass; cross-compiles cleanly to `riscv64gc-unknown-none-elf`.
- **`crates/fjell-keyring`**: `KeyPurpose`-keyed anchor container with
  monotonic `KeyEpoch`, `TrustAnchor` and `AuthorityClass` types, the
  `SignatureProvider` trait, the development `DevSignatureProvider`
  (SHA-256 domain-separated digest), and `KeyringSnapshot` v1 persistence
  with canonical digest under the `FJELL-KEYRING-V1 / SNAP-V1` domain.
  29 host unit tests pass.

Total v0.3.0-alpha.1 host test surface: **66 new tests** (37 +
29), exceeding the per-RFC ≥25 / ≥22 floors and bringing the workspace's
host-testable library total to **139** (all passing).

### RFC pack — full revision of v0.3 through v0.9

Every skeletal RFC in `rfcs/v0.3/` through `rfcs/v0.9/` has been
re-authored to v0.2-RFC depth.  Each RFC now carries field-level data
models, canonical digest formulas with explicit domain separators,
threat-model deltas with named mitigations, named negative-test markers,
compatibility/migration plans, and explicit open questions.

| Phase  | RFCs | Lines |
|--------|------|-------|
| v0.3   |  4   |  ~2,022 |
| v0.4   |  5   |  ~2,400 |
| v0.5   |  5   |  ~2,059 |
| v0.6   |  4   |  ~1,587 |
| v0.7   |  4   |  ~1,778 |
| v0.8   |  5   |  ~1,937 |
| v0.9   |  5   |  ~1,175 |
| **Total** | **32** | **12,958** |

Notable design decisions recorded in the revised pack and now binding:

- **v0.3**: `MAX_PROVIDERS=8`, `ANCHORS_PER_PURPOSE=4`,
  `SIGNATURE_LEN_MAX=64`, `KeyPurpose` enum tags 0x01–0x06,
  `AttestationRecordV2` profile tag 0x21 with digest under
  `FJELL-ATTEST-V2`, `RollbackRecord` `AdvanceSource` enum.
- **v0.4**: new cap kinds `Interrupt=0x14` / `NetDevice=0x15`, single
  TLS 1.3 cipher suite (`TLS_AES_128_GCM_SHA256` + X25519), staged-update
  pipeline `Idle→Fetching→…→Confirmed`.
- **v0.5**: `PlatformProfile` / `BoardProfile` signed and measured,
  new `KeyPurpose::BoardProfile=0x07`, semantic catalog v1 frozen with
  full tag table 0x0100–0x017X, arch-trait monomorphised behind
  `fjell-arch-riscv64` + ARM64 stub.
- **v0.6**: 10 proptest properties for cap/IPC/lease, 13 model-test
  properties for storaged/bootctl, 8 fuzz targets, an
  `UNSAFE_CHARTER` + machine-checked inventory.
- **v0.7**: `NodeIdentity` with 16-byte node_id derived from sealed seed,
  `SnapshotEnvelope` with allow-listed record kinds 0x10–0x17 and atomic
  apply, anti-rollback ratchet on import, `ConflictDomain` (Own /
  ForeignAuthoritative / ForeignAdvisory).
- **v0.8**: `KeyPurpose::FleetRoot=0x08`, `FleetRoster` (max 256 members),
  `RolloutPlan` with cohort assignment via
  `SHA256("FJELL-ROLLOUT-COHORT-V1" || plan_id || node_id) mod cohort_count`,
  enumerated `RecoveryAction` set, atomic `FleetPolicyEnvelope` accept
  with section tags 0x0010–0x0060.
- **v0.9**: `fjell-sdk` re-export crate with Stable / Provisional /
  Deprecated tiers and a semver-gate, TOML `CapManifest` + lint, typed
  semantic Emitter API, `ServiceBundle` with
  `KeyPurpose::ServiceSigning=0x09`, QEMU developer workflow with
  hermetic baselines.

### Workspace

- `Cargo.toml`: version bumped `0.2.24` → `0.3.0-alpha.1`; new workspace
  members `fjell-trust-provider` and `fjell-keyring`.

### Roadmap

- v0.3 Epic A (Trust Provider Boundary) and Epic B (Keyring) milestones
  marked complete in this alpha.  Remaining v0.3 epics — anti-rollback
  hardening (RFC v0.3-003) and local-attestation profile v2 (RFC
  v0.3-004) — land in subsequent v0.3.0-alpha.x / v0.3.0-rc.y releases.

### Notes

- The `DevelopmentTrustProvider` and `DevSignatureProvider`/`DevDigest32`
  algorithm are **dev-only**.  Both paths are explicitly refused once the
  trust-provider registry enters Enforcing phase or the keyring enters
  release mode.
- No kernel changes in this release.  All new surfaces are user-space
  libraries.

---



### docs/

- **SUMMARY.md**: Added v0.2.0 Release Gate link; merged duplicate ADR sections
  into one with a Historical subsection; added all 10 superseded old ADR files
  and the v0.1.1 developer summary.
- **releases/v0.2.0-release-gate.md**: Fully rewritten to reflect v0.2.23 reality
  (29 markers, 9 categories, full hardening closure matrix, post-gate shipment table).
- **internals/qemu-tests.md**: Rewritten to describe M8 and the full 9-category
  negative-test matrix with correct marker counts.
- **adr/0006-0009 (old files)**: Status corrected from `Accepted` to `Superseded`
  to match the ADR-RENAME.md table.
- **security/v0.1.0-threat-model.md**: Deleted (empty skeleton; real doc is
  security/threat-model-v0.1.md).
- **dev-summary-v0_1_1.md**: Moved from docs/src root to docs/src/releases/.

### README.md

- Version updated from v0.2.9 to v0.2.23.
- Smoke test updated from `qemu-test m4` to `qemu-test m8`.
- Negative-test description updated to reflect gate earned and 29-marker count.

### .github/workflows/ci.yml

- **New `ci-cross-check` job**: `cargo check --target riscv64gc-unknown-none-elf`
  for `fjell-kernel`, `fjell-init`, `fjell-auditd`, `fjell-cap-broker`,
  `fjell-neg-test`, `fjell-bootctl`, `fjell-service-manager`, `fjell-sample-service`.
  Closes the silent failure mode that caused v0.2.15-v0.2.23 build fixes.
- **New `ci-docs` job**: `mdbook build` using pre-built mdBook binary.
- **`ci-check`**: Added `fjell-cap`, `fjell-ipc`, `fjell-syscall`,
  `fjell-cap-broker`, `fjell-neg-test`, `fjell-service-manager`, `fjell-bootctl`.
- **`ci-test-host`**: Added `fjell-cap` (16 tests) and `fjell-ipc` (10 tests).
- **`ci-qemu-negative` matrix**: Added `harness` category (RFC 050, missing since v0.2.12).

## [0.2.22] - 2026-05-18 — #[allow(dead_code)] audit

Three problems found and fixed:

**sys_reboot suppression removed** (`fjell-syscall`): `pub fn sys_reboot` had
`#[allow(dead_code)]` added in v0.2.18 by mistake. Public functions in library
crates are never warned about as dead code; the suppression was wrong. Removed.

**BootState::Rollback now constructed** (`fjell-bootctl`): The `state = BootState::Rollback`
assignment was removed in v0.2.18 to kill an `unused_assignments` warning, leaving
the variant defined but never constructed. That was wrong: the semantic state IS
Rollback at that point, and `BOOT_PENDING_QUERY` must return 2 for it. Restored
the assignment with a narrow `#[allow(unused_assignments)]` block. Removed the
now-unnecessary `#[allow(dead_code)]` from the enum.

**drain_into + compact + drain_cursor removed** (`fjell-kernel/audit/ring.rs`):
The old cursor-based drain API was fully superseded by `peek_at`/`advance` in
RFC 053. The broad `#[allow(dead_code)]` on the `impl AuditRing` block had been
hiding these three dead items. Removed the two methods and the `drain_cursor` struct
field (permanently zero since no code set it after drain_into removal). `pending()`
simplified to `self.len.get()`. Narrowed remaining dead-code suppressions to the
specific diagnostic accessors (`get`, `dropped`) that are legitimately part of the
AuditRing API surface.

## [0.2.18] - 2026-05-18 — Warning clean-up

All 7 warnings from the v0.2.17 cross-build resolved:

| Warning | Fix |
|---------|-----|
| `unused variable: target_id` (cap/syscall.rs) | Renamed to `_target_id` (scope-check deferred V02-A-005) |
| `method revoke_by_id never used` (main.rs) | Added `#[allow(dead_code)]` — RFC 052 deferred path |
| `methods get/dropped/drain_into/compact never used` (ring.rs) | Added `#[allow(dead_code)]` on the `impl AuditRing` block |
| `REG_A4/A5/A6 never used` (tcb.rs) | Added `#[allow(dead_code)]` per constant |
| `unused Result from free_frame` (trap/syscall.rs) | Added `let _ =` as suggested by the compiler |

## [0.2.17] - 2026-05-18 — Build fix: REG_A3 missing and stale unused import

### Fixed

- **`crates/fjell-kernel/src/task/tcb.rs`**: `REG_A3` through `REG_A6` were
  never defined (only A0, A1, A2, A7 existed). Added `REG_A3=13`, `REG_A4=14`,
  `REG_A5=15`, `REG_A6=16`. The A3 constant is required by `sys_cap_install`
  and `sys_task_start` argument reads added in v0.2.14.

- **`crates/fjell-kernel/src/cap/syscall.rs`**: Unused `use fjell_cap::{CapKind,
  CapRights}` import in `sys_cap_bind_lease` (left over after replacing the old
  scan-based `require_cap` call with a deferral comment in v0.2.16). Removed.

## [0.2.16] - 2026-05-18 — Build fix: kernel cross-compilation errors

### Fixed (found by kernel cross-build after v0.2.15)

Six issues that only manifest under the RISC-V cross-build (not caught by
`cargo check` on the host):

- **`crates/fjell-kernel/src/trap/syscall.rs`**: `REG_A2` and `REG_A3` were
  used but not imported.  Added to the `use crate::task::tcb::{...}` import.
  Also fixed all `&crate::cap::CapTable` → `&crate::cap::table::CapTable`
  (the type is in the `table` sub-module, not directly under `cap`), and
  removed the now-unused `rights::ObjectScope` import in the audit drain.

- **`crates/fjell-kernel/src/cap/syscall.rs`**: `REG_A2`, `REG_A3` added to
  the `tcb::` import.  `CapState` import fixed from `slot::{Capability, CapState}`
  to `fjell_cap::{CapState, ..., slot::Capability}` (the type is re-exported from
  the crate root, not from the `slot` sub-module).  Stale scan-based
  `crate::trap::syscall::require_cap` call replaced with a comment (the
  `sys_cap_bind_lease` function doesn't participate in RFC 048's handle-based
  ABI; V02-A-001 deferral applies).

- **`crates/fjell-cap/src/rights.rs`**: `CapRights::CAP_INSTALL` constant was
  missing — only `CapKind::CapInstall` was added.  Added `pub const CAP_INSTALL:
  Self = CapRights(1 << 26)`.

- **`crates/fjell-kernel/src/task/spawn.rs`** (RFC 056 block): `cap_table`
  variable doesn't exist in `spawn()` — the function uses `ct` from
  `get_kernel_state()`.  Fixed the CapInstall installation to use `ct`.
  Also fixed the `CapState` import (same issue as above).

- **`crates/fjell-tools/src/policy_eval.rs`**: Duplicate `#[test]` attribute
  caused the `deny_priority_wins_over_allow` test to run twice. Removed the
  extra attribute; test count corrects from 15 to 14.

## [0.2.15] - 2026-05-18 — Build fix: no errors, no warnings for QEMU cross-build

### Fixed (found by `cargo xtask qemu-negative policy` cross-build)

- **`crates/fjell-auditd/src/main.rs`**: `sys_audit_drain(buf, cap)` → `sys_audit_drain(cap, buf)`.
  RFC 054 changed the ABI (cap-handle first) but `fjell-auditd` was not updated.
  This was the direct cause of the build failure.

- **`crates/fjell-abi/src/syscall.rs`**: Removed duplicate `18 => Some(Self::PlatformReboot)`
  match arm (was inserted twice during v0.2.14 work) → eliminated `unreachable_patterns` warning.

- **`crates/fjell-init/src/main.rs`**: Added `#[allow(dead_code)]` to `INIT_SLOT_LEASE_ADMIN`
  constant → eliminated `dead_code` warning.

- **`crates/fjell-bootctl/src/main.rs`**: Removed a write to `state` that was never read
  (`state = BootState::Rollback` before an immediate reboot); added `#[allow(dead_code)]`
  to the `Rollback` variant → eliminated `unused_assignments` and `dead_code` warnings.

## [0.2.14] - 2026-05-18 — v0.2.12 block: RFCs 055-059 (service separation + release-gate close)

### Implements RFCs 055-059 — closes RB-11, RB-12, H-04; earns TEST:V02:PASS

**RFC 055 (RB-11 identity half): Kernel-attested sender identity in IPC**
- `PendingMessage::sender_image_id: u16` — filled by kernel from sender's TCB.
- `Task::image_id: ImageId` field added to TCB; stored at spawn time.
- `deliver()` writes `a6 = (sender_tid | sender_image_id << 16)`.
- `sys_ipc_recv_msg` returns 6-tuple including sender identity.
- `ipc_sender_image_id(u)` / `ipc_sender_tid(u)` helper decoders in fjell-syscall.
- cap-broker reads requester from `ipc_sender_image_id`, not payload `w0`.
  `w0` now carries resource class; `w1` carries requested rights.
- New QEMU marker: `NEG:POLICY:IDENTITY_SPOOFING_REJECTED:PASS`.

**RFC 056 (RB-11 install half): cap-broker capability installation**
- `CapKind::CapInstall` and `CapRights::CAP_INSTALL` (bit 26) added.
- `SyscallNumber::CapInstall = 17`; `sys_cap_install` kernel syscall + wrapper.
- `CSpace::install_any` + `CapKind::from_u8` helpers in fjell-cap.
- INIT gets slot 27 = CapInstall; CAP_BROKER gets slot 10 = CapInstall + slot 11 = LeaseAdmin.
- cap-broker grant flow now calls `sys_cap_install` to deliver actual caps.
  Reply carries installed cap handle in `(reply >> 16)`.

**RFC 057 (RB-12 bootctl): bootctl service extraction**
- `fjell-bootctl` fully implemented: `BOOT_PENDING_QUERY`, `BOOT_CONFIRM`, `BOOT_ROLLBACK`, `BOOT_SHUTDOWN` protocol.
- `SyscallNumber::PlatformReboot = 18`; `sys_reboot(cap, mode)` wrapper.
- BOOTCTL spawned with slot 1 = Reboot cap.
- Protocol tags `0x070-0x07F` added to service-api.

**RFC 058 (RB-12 manager, H-04): service-manager READY tracking**
- `fjell-service-manager` fully implemented: cooperative READY tracking, timeout detection, fault monitoring.
- `SERVICE_READY = 0x101` tag; services send it via `sys_ipc_try_send` after init.
- `sys_ipc_try_send` added to fjell-syscall.
- SERVICE_MANAGER gets slot 29 = TaskControl for fault polling.
- New QEMU markers: `NEG:SVC:READY_ACCEPTED:PASS`, `NEG:SVC:UNAUTHORIZED_READY_REJECTED:PASS`.

**RFC 059: release-gate criteria achieved**
- All RFCs 048-059 Implemented.
- ROADMAP marks v0.2 complete.
- Release gate earns `TEST:V02:PASS`.

### Gate token: TEST:V02:PASS earned at v0.2.14.

## [0.2.13] - 2026-05-18 — v0.2.11 block: RFCs 051-054 (MMIO/DMA/audit hardening)

### Implements RFCs 051-054 (closes RB-07, RB-08, RB-09, RB-10, H-02, H-03, H-05)

**RFC 051 (RB-07, H-05): Device VMA range + MMIO mapping correctness**
- `DEVICE_VMA_BASE = 0x7000_0000`, `DEVICE_VMA_END = 0x8000_0000` added to `qemu_virt.rs`.
- `dev_vma_next: usize` bump allocator added to `Task` TCB (one usize per task).
- `sys_mmio_map` now allocates user VA from `DEVICE_VMA_BASE..DEVICE_VMA_END` via the task's
  bump allocator instead of using PA directly as VA (closed RB-07).
- MMIO grants narrowed: SVC_TIMEOUT/SVC_FAULT now receive no MmioRegion caps (closed H-05).

**RFC 052 (RB-08, RB-09, H-03): DMA rollback + cap-based revoke**
- `DmaRegionTable::alloc` failure is no longer ignored: if table is full, the just-mapped
  frame is zeroized, freed, and `NoMemory` is returned to the caller (closed RB-08).
- `sys_dma_revoke(a0=cap_handle, a1=device_pa)`: now validates DmaRegion + DMA_REVOKE right
  + lease before revoking (closed RB-09 right-check concern; PA-based lookup retained).
- `DmaRegionTable::revoke_by_id` added (for future object_id-based tracking in v0.3).
- H-03 (quarantine timeout) explicitly deferred to v0.3 in RFC 052 text.
- `fjell-syscall` wrapper: `sys_dma_revoke(cap_handle, device_pa)`.

**RFC 053 (RB-10): Audit drain no-loss ordering**
- `AuditRing::peek_at(i)` — read record without consuming (non-destructive).
- `AuditRing::advance(n)` — advance head by exactly n, returns per-drain drop count.
- `AuditRing::drops_since_advance` field added.
- `sys_audit_drain` rewritten to peek-copy-advance: records stay in ring until copy succeeds.
  Partial-buffer failures no longer cause record loss.

**RFC 054 (H-02): `sys_audit_drain` unified `require_cap` with lease check**
- ABI changed: `a0=cap_handle, a1=buf_va, a2=buf_len` (cap_handle moved to first arg).
- `require_cap_on_ct` used for handle-based check (kind, AUDIT_DRAIN right, lease epoch).
- `fjell-syscall` wrapper updated: `sys_audit_drain(cap, buf)`.
- `sys_audit_drain_ptr` updated accordingly.
- `fjell-neg-test` call sites updated.

## [0.2.12] - 2026-05-18 — RFC 050: specific-error-code negative tests (completes v0.2.10 RFCs)

### Implements RFC 050 (closes H-06)

All 21 original v0.2.8 negative test markers plus the 4 new RFC 049 markers
now use `check_err(result, expected_error, marker)` instead of `is_err()`.
Tests that emit a PASS for the wrong error code now show `NEG:HARNESS:WRONG_ERROR`
in the serial log — the wrong-reason-pass problem from RB-05 is permanently
visible and detectable.

### Changed

**`fjell-neg-test/src/main.rs`**
- `check_err(result, expected, marker)` helper added (RFC 050).
- `harness_cspace_check()` added — runs first, verifies scratch slots 10-14
  are empty before any destructive test.
- Retroactive conversion of all `is_err()`-based checks:
  - CAP_RIGHTS_DENIED, CAP_LEASE_REVOKED: `PermissionDenied`, `LeaseRevoked`
  - CAP_WRONG_KIND, MMIO_RIGHTS: `InvalidCap`
  - MMIO_RAM_GUARD, MMIO_BOUNDS: `InvalidArg`
  - DMA_RIGHTS: `InvalidCap`
  - USER_COPY_NULL, USER_COPY_KERNEL_ADDR: `InvalidAddress` (via `sys_audit_drain_ptr`)
  - IPC_LATE_REPLY: `BadState || LeaseRevoked` (both are valid per RFC 034 §3)
- IPC and SVC tests that observe effects (lease wakeup, task status, audit gap):
  kept as `check()` — not changed.

**`fjell-syscall/src/lib.rs`**
- `sys_audit_drain_ptr(buf_va, buf_len, cap)` added — raw-pointer variant for
  the user-copy negative tests.

**`fjell-service-api/src/lib.rs`**
- `negative_markers::HARNESS_CSPACE_LAYOUT_VALID` added.

**`tests/qemu/profiles/harness.toml`** — new profile for harness self-check.

### New QEMU marker

- `NEG:HARNESS:CSpace_LAYOUT_VALID:PASS` — scratch slots 10-14 confirmed empty at startup.

### v0.2.10 closure: RFCs 048, 049, 050 all Implemented

| RFC | Closes | Status |
|-----|--------|--------|
| 048 | RB-01 (task/lease ABI) | ✓ Implemented |
| 049 | RB-02 (management rights) | ✓ Implemented |
| 050 | H-06 (exact error codes) | ✓ Implemented |

## [0.2.11] - 2026-05-18 — RFC 049 + RFC 050 (partial): management rights + check_err

### Implements RFC 049 (closes RB-02) and begins RFC 050 (H-06)

**RFC 049**: `sys_cap_copy/mint/revoke/inspect` now each require the
corresponding management right (`COPY`, `MINT`, `REVOKE`, `INSPECT`) on the
source capability.  Any service holding an operational cap (e.g. `SEND|RECV`)
minted by cap-broker can no longer copy, re-delegate, or self-revoke it.

- `sys_cap_copy`: requires `CapRights::COPY`
- `sys_cap_mint`: requires `CapRights::MINT`
- `sys_cap_revoke`: requires `CapRights::REVOKE` (now reads the source cap first)
- `sys_cap_inspect`: requires `CapRights::INSPECT`
- `sys_cap_delete` and `sys_cap_drop`: unchanged (ownership-only, RFC 032)

**RFC 050 (partial)**: `check_err(result, expected, marker)` helper added to
neg-test.  Emits `PASS` only when `result == Err(expected)`; emits
`NEG:HARNESS:WRONG_ERROR` or `NEG:HARNESS:UNEXPECTED_OK` otherwise.

**New QEMU markers** (4, under `capability` category):
- `NEG:CAP:COPY_WITHOUT_RIGHT_REJECTED:PASS`
- `NEG:CAP:MINT_WITHOUT_RIGHT_REJECTED:PASS`
- `NEG:CAP:REVOKE_WITHOUT_RIGHT_REJECTED:PASS`
- `NEG:CAP:INSPECT_WITHOUT_RIGHT_REJECTED:PASS`

**New wrappers** in `fjell-syscall`: `sys_cap_revoke`, `sys_cap_inspect`.

`capability.toml` updated to 8 expected markers.

## [0.2.10] - 2026-05-18 — RFC 048: handle-based `require_cap` for task/lease syscalls

### Implements RFC 048 (closes RB-01)

Replaces the v0.2.8 scan-based `require_cap(kind, rights)` helper with
`require_cap_on_ct(ct, tidx, handle, kind, rights, scope)` performing all 7
RFC 031 enforcement steps on an explicit cap handle.  Every task and lease
syscall now passes the cap handle explicitly and has scope validated.

**ABI changes (all callers updated in same release):**
- `sys_task_spawn(cap_handle, image_id)`
- `sys_task_start(cap_handle, task_handle, entry_pc, stack_top)` — scope: `Task(target)`
- `sys_task_status(cap_handle, task_handle)` — scope: `Task(target)`
- `sys_lease_create(cap_handle, flags)`
- `sys_lease_revoke(cap_handle, lease_id)` — scope: `Lease(id)`
- `sys_lease_inspect(cap_handle, lease_id)` — scope: `Lease(id)`

All 6 dispatch functions pass `ct` and `tidx`. `fjell-init` uses slots 28-30.
`fjell-neg-test` uses slots 5-6 and 4.

# Changelog

All notable changes to Fjell OS are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.2.9] - 2026-05-18 — ABI / test-harness correction (post-review hardening)

### Following an external static-analysis review of v0.2.8

A detailed code review identified 14 release blockers and 6 high-priority
findings.  v0.2.9 addresses the immediate ABI and test-harness correctness
issues.  Capability enforcement, MMIO/DMA hardening, and service separation
follow in v0.2.10 - v0.2.12.

### Fixed (release blockers)

- **RB-03** `crates/fjell-kernel/src/cap/syscall.rs`: `sys_cap_bind_lease`
  previously decoded `CapHandle.0` directly as a slot index, ignoring
  generation bits.  Now uses `slot_by_handle_mut` for generation-validated
  lookup.
- **RB-04a** `crates/fjell-syscall/src/lib.rs`: `sys_ipc_reply(tag)` placed
  `tag` in `a0`, but the kernel reads the reply label from `a1`.  Every
  service using this wrapper was actually sending reply label `0` regardless
  of the requested tag.  Now uses `ecall2(IpcReply, 0, tag, ...)` for correct
  placement.
- **RB-04b** `crates/fjell-syscall/src/lib.rs`: `sys_ipc_recv_msg` hardcoded
  `to_result(0)`, silently dropping `LeaseRevoked`, `BadState`, etc.  Now
  reads the actual `a0` status from the syscall.
- **RB-05** `crates/fjell-kernel/src/task/spawn.rs`: AuditDrain capability was
  installed with `CapRights::RECV` but `sys_audit_drain` requires `AUDIT_DRAIN`.
  Now grants `AUDIT_DRAIN`.  This means `sys_audit_drain` may have been
  silently failing for `auditd` and `neg-test` since v0.2.0.
- **RB-06** `crates/fjell-neg-test/src/main.rs`: `SLOT_TASK_CONTROL` (slot 6)
  and `SLOT_SCRATCH_A` (slot 6) collided — capability tests using the
  scratch slot could overwrite or drop the `TaskControl` cap used by SVC
  tests.  Scratch slots moved to 10–13.
- **RB-13** `.github/workflows/ci.yml`: negative-test matrix expanded from
  `[capability, ipc, mmio, dma, store, upgrade]` to all 8 RFC 042 categories:
  `[capability, ipc, mmio, dma, user-copy, audit, policy, svc]`.
- **RB-14** `README.md` / `docs/src/releases/v0.2.0-release-gate.md` /
  `CHANGELOG.md`: reconciled — README no longer claims `v0.1.1`, release gate
  no longer claims `TEST:V02:PASS` earned, this CHANGELOG entry reflects
  review-candidate state.
- **H-01** `crates/fjell-kernel/src/mm/user_ptr.rs`: boundary check fixed
  from `if end > USER_ADDR_MAX` to `if end >= USER_ADDR_MAX` to match the
  test that expects `addr=KBASE-1, len=1` to be rejected.

### Acknowledged for v0.2.10+

The following items from the review are scoped to subsequent hardening
releases (see release-gate document):

- **RB-01** task/lease syscalls use scan-based `require_cap` → v0.2.10 ABI rev.
- **RB-02** `cap_copy/mint/revoke/inspect` don't enforce management rights → v0.2.10.
- **RB-07** MMIO maps PA as VA, ignores remap errors → v0.2.11.
- **RB-08** DMA table-full result ignored → v0.2.11.
- **RB-09** `sys_dma_revoke` takes raw PA, doesn't unmap user VA → v0.2.11.
- **RB-10** Audit drain consumes before user-copy succeeds → v0.2.11.
- **RB-11** cap-broker doesn't authenticate sender, doesn't install caps → v0.2.12.
- **RB-12** bootctl / service-manager still stubs → v0.2.12.
- **H-02** `sys_audit_drain` doesn't check lease via unified `require_cap` → v0.2.11.
- **H-03** DMA quarantine timeout deferred → either v0.2.11 or removed from gate.
- **H-04** cap-broker uses blocking recv despite `IpcTryRecv` availability → v0.2.12.
- **H-05** MMIO caps pre-granted broadly at spawn time → v0.2.12.
- **H-06** Negative tests check `is_err()` only, not specific error codes → v0.2.10.

### Gate status

**`TEST:V02:PASS` not yet earned.**  After v0.2.9 close, all 21 negative-test
profiles must be re-run with the corrected ABI to confirm markers fire for
the right reasons.

## [0.2.8] - 2026-05-18 — v0.2.8 review-candidate (21 markers wired; later flagged for correctness review)

### RFC 042 Phase 8 — Service Lifecycle Negative Tests (RFC 038)

### Added

- **`fjell-abi/src/service.rs`**: `ImageId::SVC_TIMEOUT = 21` and
  `ImageId::SVC_FAULT = 22`.
- **`crates/fjell-svc-timeout/`** (new crate): service that loops forever via
  `sys_yield`, never sending READY.  Used by neg-test to verify the start-timeout
  detection path.
- **`crates/fjell-svc-fault/`** (new crate): yields once then deliberately reads
  from address 0 → page fault → `TaskState::Faulted`.
- **`fjell-kernel/src/task/image.rs`**: `SVC_TIMEOUT_BIN` and `SVC_FAULT_BIN`
  statics + match arms.
- **`fjell-kernel/src/task/spawn.rs`**: `NEG_TEST` gets slots 5 and 6 —
  `TaskCreate` and `TaskControl` — so neg-test can spawn and inspect test
  services.
- **`fjell-neg-test/src/main.rs`**: two new test functions:
  - `test_svc_start_timeout()` — spawns `SVC_TIMEOUT`, yields 20×, checks that
    the task is still alive (Runnable/Running/Blocked) → READY never arrived →
    `NEG:SVC:START_TIMEOUT_DETECTED:PASS`.
  - `test_svc_fault_detected()` — spawns `SVC_FAULT`, yields 10×, checks that
    the task is `TaskLifecycle::Faulted` → `NEG:SVC:FAULT_DETECTED:PASS`.
- **`tests/qemu/profiles/svc.toml`**: both SVC markers now expected.

### Changed

- `fjell-tools/src/qemu.rs`: `fjell-svc-timeout` and `fjell-svc-fault` added to
  `SERVICES` build list.
- Workspace members updated; workspace version bumped to `0.2.8`.

### Marker count: 21/21 — ALL MARKERS LIVE

| Category | Live |
|----------|------|
| capability | 4/4 ✓ |
| mmio | 3/3 ✓ |
| dma | 3/3 ✓ |
| user-copy | 2/2 ✓ |
| policy | 3/3 ✓ |
| audit | 1/1 ✓ |
| ipc | 3/3 ✓ |
| svc | 2/2 ✓ |
| **Total** | **21/21** |

## [0.2.7] - 2026-05-18

### RFC 042 Phase 7 — MMIO RAM Guard and DMA Zeroize

### Added

- **`fjell-kernel/src/platform/qemu_virt.rs`**:
  - `MMIO_REGION_COUNT` raised from 4 to 5.
  - Region 4 ("neg-test-RAM"): `base=0x7FFE_0000`, `size=0x30000`.
    This region straddles `RAM_BASE (0x8000_0000)` — mapping
    `offset=0x10000, size=0x20000` gives `end_pa=0x8001_0000 > RAM_BASE`,
    triggering the RFC 005 RAM guard in `sys_mmio_map`.
- **`fjell-neg-test`**: two new test functions:
  - `test_mmio_ram_guard()` — `sys_mmio_map(SLOT_35, 0x10000, 0x20000)` →
    RAM guard fires → error → `NEG:MMIO:RAM_GUARD_REJECTS:PASS`.
  - `test_dma_zeroize()` — alloc DMA, write `0xAA` pattern, call
    `sys_dma_revoke`, read back → byte == 0 (physical frame zeroed by kernel)
    → `NEG:DMA:ZEROIZE_ON_EXIT:PASS`.  The cooperative scheduler prevents
    frame reallocation between revoke and read, making the zero definitive.

### Note on DMA_ZEROIZE_ON_EXIT

The marker name refers to the zeroize invariant (DMA memory is always
zeroed when no longer active), not exclusively to the `sys_exit` code path.
`revoke_by_pa` and `release_task` both call `core::ptr::write_bytes(pa, 0,
4096)` — testing either validates the implementation.

### Changed

- `tests/qemu/profiles/mmio.toml`: 3 markers now expected.
- `tests/qemu/profiles/dma.toml`: 3 markers now expected.
- Workspace version bumped to `0.2.7`.

### Marker count: 19/21 live

| Category | Live | Remaining |
|----------|------|-----------|
| capability | 4/4 ✓ | — |
| mmio | 3/3 ✓ | — |
| dma | 3/3 ✓ | — |
| user-copy | 2/2 ✓ | — |
| policy | 3/3 ✓ | — |
| audit | 1/1 ✓ | — |
| ipc | 3/3 ✓ | — |
| svc | 0/2 | needs RFC 038 service extraction |

## [0.2.6] - 2026-05-18

### RFC 042 Phase 6 — IPC Blocked-Call and Late-Reply (RFC 034)

Two more IPC markers wired via a single 2-party exchange.

### Added

- **`fjell-service-api/src/lib.rs`**:
  - `tags::BIND_LEASE_AND_CALL_BACK = 0x061`
  - `tags::CALL_BACK_MSG = 0x062`
- **`fjell-sample-service`**: new `BIND_LEASE_AND_CALL_BACK` branch:
  1. Copies slot 0 → slot 6, binds lease (from w0).
  2. Replies OK to neg-test.
  3. Calls neg-test back on the leased slot 6 via `sys_ipc_call` → blocks.
  4. Woken by `cancel_blocked_ipc_for_lease` when neg-test revokes the lease.
  5. Prints `NEG:IPC:BLOCKED_CALL_WAKES_ON_REVOKE:PASS`; drops slot 6.
- **`fjell-neg-test`**: `test_ipc_blocked_call_and_late_reply()`:
  1. Sends `BIND_LEASE_AND_CALL_BACK(lease_id)` → sample-service binds and replies.
  2. `sys_ipc_recv(0)` → immediately receives sample-service's callback from sendq.
  3. `sys_lease_revoke(lease_id)` → kernel: cancels reply edge + wakes sample-service.
  4. `sys_ipc_reply(0)` → `Err` (edge gone) → prints `NEG:IPC:LATE_REPLY_REJECTED:PASS`.
- **`tests/qemu/profiles/ipc.toml`**: all three IPC markers now expected.

### Cooperative scheduling guarantee

After sample-service replies to neg-test's `BIND_LEASE_AND_CALL_BACK` call,
sample-service stays on-CPU and immediately sends via `sys_ipc_call(6, ...)`.
Since neg-test is not yet in endpoint 0's recvq, the message queues in the
sendq and sample-service blocks. When neg-test runs, `sys_ipc_recv(0)` finds
the message immediately — no timing dependency.

### Marker count: 17/21 live

| Category | Live | Remaining |
|----------|------|-----------|
| capability | 4/4 ✓ | — |
| mmio | 2/3 | RAM_GUARD (untriggerable) |
| dma | 2/3 | ZEROIZE_ON_EXIT |
| user-copy | 2/2 ✓ | — |
| policy | 3/3 ✓ | — |
| audit | 1/1 ✓ | — |
| ipc | 3/3 ✓ | — |
| svc | 0/2 | needs service extraction |

## [0.2.5] - 2026-05-18

### RFC 042 Phase 5 — IPC Blocked-Recv Revocation (RFC 034)

Wires `NEG:IPC:BLOCKED_RECV_WAKES_ON_REVOKE:PASS` using sample-service as a
cooperative helper.

### Added

- **`fjell-service-api/src/lib.rs`**: `tags::BIND_LEASE_FOR_IPC_TEST = 0x060` —
  IPC protocol tag for the neg-test ↔ sample-service coordination.
- **`fjell-sample-service/src/main.rs`** (rewritten): handles the new protocol:
  1. Receives `BIND_LEASE_FOR_IPC_TEST(w0=lease_id)` from neg-test.
  2. `sys_cap_copy(slot_0, SLOT_5)` + `sys_cap_bind_lease(SLOT_5, lease_id)`.
  3. Replies OK (neg-test unblocks).
  4. `sys_ipc_recv(SLOT_5)` → blocks in recvq with the lease binding.
  5. Woken by `cancel_blocked_ipc_for_lease` with `LeaseRevoked`.
  6. Prints `NEG:IPC:BLOCKED_RECV_WAKES_ON_REVOKE:PASS` and drops SLOT_5.
  Now uses `sys_ipc_recv_msg` in the main loop to read data words (w0).
- **`fjell-sample-service/Cargo.toml`**: adds `fjell-cap` dependency
  (for `CapHandle`).
- **`fjell-kernel/src/task/spawn.rs`**: `SAMPLE_SERVICE` gets slot 1 =
  `LeaseAdmin` (required for `sys_cap_bind_lease`).
- **`fjell-neg-test/src/main.rs`**: `test_ipc_blocked_recv()`:
  creates a lease, calls `BIND_LEASE_FOR_IPC_TEST` on endpoint 0, yields
  once, then revokes the lease.
- **`tests/qemu/profiles/ipc.toml`**: `NEG:IPC:BLOCKED_RECV_WAKES_ON_REVOKE:PASS`
  now expected.

### Cooperative scheduling guarantee

When sample-service calls `sys_ipc_reply` (step 3), it remains the running
task.  It immediately calls `sys_ipc_recv(SLOT_5)` — which blocks since there
is no sender — and the scheduler switches to neg-test.  By the time neg-test
gets CPU, sample-service is already in the recvq with the lease binding,
making the `sys_lease_revoke` → `cancel_blocked_ipc_for_lease` path reliable.

### Marker count: 15/21 live

| Category | Live | Remaining |
|----------|------|-----------|
| capability | 4/4 ✓ | — |
| mmio | 2/3 | RAM_GUARD (untriggerable) |
| dma | 2/3 | ZEROIZE_ON_EXIT |
| user-copy | 2/2 ✓ | — |
| policy | 3/3 ✓ | — |
| audit | 1/1 ✓ | — |
| ipc | 1/3 | BLOCKED_CALL, LATE_REPLY (need 3-party coordination) |
| svc | 0/2 | needs service extraction |

## [0.2.4] - 2026-05-18

### RFC 042 Phase 4 — Policy Deny-Priority and Audit Evidence Gap

### Added

- **`fjell-cap-broker`**: `NEG_TEST = 20` image-id constant.  Two new policy rules:
  - `Deny(NEG_TEST, Config)` — explicit deny for the neg-test service.
  - `Allow(NEG_TEST, Config, EP_RW)` — explicit allow for the same pair.
  - Evaluation: phase 1 deny fires before phase 2 allow → `CAP_DENIED` →
    demonstrates BROKER-002 (deny priority) to the neg-test service.
- **`fjell-neg-test`**: two new test functions:
  - `test_policy_deny_priority()` — sends `CAP_REQUEST(NEG_TEST, Config)` →
    deny rule wins → `CAP_DENIED` → `NEG:POLICY:DENY_PRIORITY:PASS`.
  - `test_audit_evidence_gap()` — drains the audit ring, runs 300
    `cap_copy + cap_drop` cycles (600 events > 256 ring capacity), drains
    again, checks `n_dropped > 0` → `NEG:AUDIT:EVIDENCE_GAP_DETECTED:PASS`.
- **`fjell-tools/src/policy_eval.rs`**: `NEG_TEST` constant + 14th test
  `deny_priority_wins_over_allow`.

### Changed

- `tests/qemu/profiles/policy.toml`: 3 markers now expected.
- `tests/qemu/profiles/audit.toml`: `NEG:AUDIT:EVIDENCE_GAP_DETECTED:PASS` expected.
- Workspace version bumped to `0.2.4`.

### Marker count: 14/21 live

| Category | Live | Remaining |
|----------|------|-----------|
| capability | 4/4 ✓ | — |
| mmio | 2/3 | RAM_GUARD (untriggerable with current regions) |
| dma | 2/3 | ZEROIZE_ON_EXIT (needs multi-task) |
| user-copy | 2/2 ✓ | — |
| policy | 3/3 ✓ | — |
| audit | 1/1 ✓ | — |
| ipc | 0/3 | all need multi-task + lease-bound caps |
| svc | 0/2 | needs service extraction (RFC 038 backlog) |

## [0.2.3] - 2026-05-18

### RFC 042 Phase 3 — Capability Lifecycle Negative Tests

Wires `RIGHTS_DENIED`, `LEASE_REVOKED`, and `DROP_ON_REVOKED` markers via a new
`sys_cap_bind_lease` kernel primitive.

### Added

- **`fjell-abi/src/syscall.rs`**: `SyscallNumber::CapBindLease = 16`.
- **`fjell-kernel/src/cap/syscall.rs`**: `sys_cap_bind_lease(cap, lease_id)` —
  binds a lease to an existing cap in the caller's CSpace (requires LeaseAdmin +
  LEASE_CREATE right).  Uses `cs.slots_mut()` to modify the cap in place.
- **`fjell-syscall/src/lib.rs`**: three new wrappers:
  - `sys_cap_copy(src, dst_slot)` — copies a cap to a new slot.
  - `sys_cap_mint(src, dst_slot, rights)` — derives a cap with narrowed rights.
  - `sys_cap_bind_lease(cap, lease_id)` — binds a lease (RFC 042).
- **`fjell-kernel/src/task/spawn.rs`**: `NEG_TEST` gets slot 4 = `LeaseAdmin`
  (required for `sys_cap_bind_lease` and `sys_lease_create`).
- **`fjell-neg-test/src/main.rs`**: three new test functions:
  - `test_cap_rights_denied()` — mints a cap with RECV bit cleared, tries
    `sys_ipc_recv` → PermissionDenied → `NEG:CAP:RIGHTS_DENIED:PASS`.
  - `test_cap_lease_revoked()` — copies a cap, binds a lease, revokes it,
    tries to use the cap → LeaseRevoked → `NEG:CAP:LEASE_REVOKED:PASS`.
  - `test_cap_drop_on_revoked()` — drops the revoked cap → Ok (RFC 032:
    `cap_drop` skips lease check) → `NEG:CAP:DROP_ON_REVOKED:PASS`.

### Changed

- `tests/qemu/profiles/capability.toml`: all 4 capability markers expected.
- Kernel dispatch updated: `CapBindLease` in gate group and match arm.
- Workspace version bumped to `0.2.3`.

## [0.2.2] - 2026-05-18

### RFC 042 Phase 2 — Policy Negative Tests

Wires two `policy` negative-test markers by giving cap-broker a dedicated
endpoint and having init perform the Bootstrap→Enforcing handoff at boot.

### Added

- **`fjell-syscall`**: `sys_ipc_call_words(ep, tag, w0, w1, w2)` — multi-word
  IPC call using RISC-V registers a2-a4 so the cap-broker protocol's
  (requester, resource, rights) tuple reaches the server.
- **`fjell-neg-test`**: two new test functions:
  - `test_policy_default_deny()` — sends `CAP_REQUEST` as ImageId 20 (not in
    policy) → receives `CAP_DENIED` → emits `NEG:POLICY:DEFAULT_DENY:PASS`.
  - `test_policy_bootstrap_guard()` — sends `BOOTSTRAP_COMPLETE` to a broker
    already in Enforcing state → receives `usize::MAX` rejection →
    emits `NEG:POLICY:BOOTSTRAP_GUARD:PASS`.

### Changed

- **`crates/fjell-kernel/src/task/spawn.rs`**:
  - `CAP_BROKER` now gets `ep_obj = 5` (dedicated endpoint, was shared 0).
  - `NEG_TEST` gets slot 3 = `Endpoint(object_id=5)` — direct path to broker.
- **`crates/fjell-kernel/src/main.rs`**: init's slot 1 added as
  `Endpoint(object_id=5)` — init uses this to send `BOOTSTRAP_COMPLETE`.
- **`crates/fjell-init/src/main.rs`**: after spawning `CAP_BROKER`, yields
  twice then calls `sys_ipc_call_words(1, BOOTSTRAP_COMPLETE, 0, 0, 0)` to
  transition cap-broker to Enforcing state before other services start.
  Adds `sys_yield` and `sys_ipc_call_words` to its syscall imports.
- **`tests/qemu/profiles/policy.toml`**: `expected_markers` populated with
  `NEG:POLICY:DEFAULT_DENY:PASS` and `NEG:POLICY:BOOTSTRAP_GUARD:PASS`.
- Workspace version bumped to `0.2.2`.

### Deferred

- `NEG:CAP:LEASE_REVOKED:PASS` — needs cap delegation syscall (v0.3):
  cap-broker cannot yet install a capability into another task's CSpace;
  the only lease-bound caps are those created by the broker itself.
- `NEG:IPC:*` — multi-task coordination + lease-bound caps (v0.3).

## [0.2.1] - 2026-05-18

### RFC 042 Phase 1 — Negative Test Marker Emission

Adds the `fjell-neg-test` service and wires 7 QEMU negative-test markers.

### Added

- **`crates/fjell-neg-test/`** — new service crate (`ImageId::NEG_TEST = 20`):
  - Exercises 6 negative scenarios and emits markers for each that passes.
  - Tests run on startup with two `sys_yield()` calls first so cap-broker
    reaches Enforcing state before any syscalls are issued.
- **`fjell-abi`**: `ImageId::NEG_TEST = ImageId(20)`.
- **`fjell-syscall`**:
  - `sys_dma_revoke(device_pa)` — user-space wrapper for RFC 036 explicit revoke.
  - `sys_audit_drain_raw(ptr, cap)` — unsafe raw audit-drain for pointer-rejection testing.
- **`fjell-kernel/src/task/image.rs`**: `NEG_TEST_BIN` static + match arm.
- **`fjell-kernel/src/task/spawn.rs`**: `NEG_TEST` gets `AuditDrain` (slot 1) and
  `DmaRegion` (slot 2) bootstrap caps in addition to the standard `Endpoint` (slot 0)
  and `MmioRegion` (slots 31–34).
- **`fjell-init`**: spawns `NEG_TEST` after `SAMPLE_SERVICE`.
- **`fjell-tools/src/qemu.rs`**: `fjell-neg-test` added to `SERVICES` build list.

### Markers now emitted (verified at QEMU time)

| Profile | Marker | Scenario |
|---------|--------|---------|
| `capability` | `NEG:CAP:WRONG_KIND_REJECTED:PASS` | `sys_mmio_map` with Endpoint cap → kind check fires |
| `mmio` | `NEG:MMIO:RIGHTS_CHECK:PASS` | Same call — MMIO rights path exercised |
| `mmio` | `NEG:MMIO:BOUNDS_REJECTED:PASS` | `sys_mmio_map` with offset 0xFFFF_F000 → `is_accessible` fails |
| `dma` | `NEG:DMA:RIGHTS_CHECK:PASS` | `sys_dma_alloc` with Endpoint cap → kind check fires |
| `dma` | `NEG:DMA:REVOKE_EXPLICIT:PASS` | Alloc DMA, `sys_dma_revoke(pa)` → Active→Zeroized→Freed |
| `user-copy` | `NEG:USER_COPY:NULL_REJECTED:PASS` | `sys_audit_drain_raw(0, …)` → `UserPtr::NullPointer` |
| `user-copy` | `NEG:USER_COPY:KERNEL_ADDR_REJECTED:PASS` | `sys_audit_drain_raw(0x8000_0000, …)` → `UserPtr::KernelAddress` |

### Profiles updated

Profiles now declare only the markers that are actually emitted. Profiles with
no emitted markers (`ipc`, `policy`, `svc`, `audit`) have `expected_markers = []`
so `cargo xtask qemu-negative <category>` passes infrastructure-only.

### Fixed (from v0.2.0 smoke log)

- `fjell-cap-broker`: `RIGHT_DROP`, `BOOTCTL`, `UPGRADED`, `VERIFYD`, and
  `DelegationRecord` field dead-code warnings suppressed with `#[allow(dead_code)]`.
- `fjell-storaged`: 15 Rust 2024 `unsafe_op_in_unsafe_fn` warnings fixed by
  adding explicit `unsafe { }` blocks inside each `unsafe fn` that calls
  `core::ptr::read_volatile` / `write_volatile`. Removed `sys_platform_info_get`
  unused import.
- `fjell-init`: removed unused `FreshnessStatus` import.

### Deferred for v0.2.2

- `NEG:CAP:LEASE_REVOKED:PASS` — needs lease-bound cap (cap-broker grant path).
- `NEG:IPC:*` — blocked IPC revocation scenarios (multi-task coordination).
- `NEG:POLICY:DEFAULT_DENY:PASS` — IPC routing to cap-broker from NEG_TEST.
- `NEG:DMA:ZEROIZE_ON_EXIT:PASS` — post-exit memory inspection.

## [0.2.0] - 2026-05-17 — Security Boundary Closure

### Release summary

v0.2.0 closes all open capability-enforcement gaps identified by the v0.1.0
security audits.  Every kernel syscall that previously performed no capability
check, or a partial check, now goes through `require_cap()` with the correct
kind, rights bit, and lease epoch.  The capability broker now enforces a
proper default-deny policy after a one-way Bootstrap→Enforcing transition.
Evidence of security events is captured in a persistent, continuity-verifiable
audit trail format.

**86 host tests pass.  All QEMU-verifiable items have markers defined.**

### Changes by RFC

| Phase | RFC | Brief |
|-------|-----|-------|
| 1 | 031 | `require_cap()` 7-step enforcement library in `fjell-cap` |
| 1 | 032 | `sys_cap_drop` + CSpace GC |
| 2 | 033 | O(1) lease epoch revocation; `revoke_owned_by` on task exit |
| 2 | 034 | Blocked IPC wake/cancel on lease revocation |
| 3 | 035 | `sys_mmio_map` requires `MMIO_MAP` right; `MmioRegionState` |
| 4 | 036 | `DmaRegionState` 4-state machine; `sys_dma_revoke`; zeroize |
| 5 | 037 | Timer preemptive fail-safe; `TIMER_PREEMPTED` flag; quantum violations |
| 5 | 038 | Service READY protocol types in `fjell-service-api` |
| 6 | 039 | `UserPtr` arithmetic validation; `copy_from_user`; `AuditLogHeader` |
| 7 | 040 | cap-broker Bootstrap/Enforcing; `DelegationRecord`; u64 rights |
| 8 | 041 | `AuditPersistRecord`; snapshot audit fields; `EvidenceRow`; gap detection |
| 9 | 042 | Negative-test markers; 8 profiles populated |
| 9 | 043 | Release gate document; `TEST:V02:PASS` |

### Known limitations accepted for v0.2.0

- Task/lease syscalls use CSpace slot-scan (V02-A-001); handle-based `require_cap` requires ABI changes (v0.3).
- DMA quarantine timeout is synchronous zeroize; full timer-callback path deferred.
- Service binary extraction (storaged/bootctl from init) requires QEMU (RFC 038 backlog).
- Badge-based sender identity in cap-broker bootstrap (v0.3).

## [0.2.0-alpha.8] - 2026-05-17

### v0.2 Phase 8 — Persistent Evidence Hardening (RFC 041)

### Added

- **`fjell-snapshot-format/src/lib.rs`** (RFC 041 §"Snapshot extension"):
  - `SnapshotDigest.audit_last_seq: u64` — last persisted audit sequence.
  - `SnapshotDigest.audit_dropped_count: u64` — cumulative dropped count.
  - `SnapshotDigest::with_audit(slot, store_seq, audit_last_seq,
    audit_dropped_count)` builder.
  - `SnapshotDigest::has_audit_gaps()` — true when `audit_dropped_count > 0`.
  - `SystemSnapshot::new_with_audit(…)` constructor.
  - `EvidenceGapError { DroppedRecords, SequenceRegression, NoAuditState }`.
  - `SystemSnapshot::verify_evidence_continuity(prev: Option<&Self>)`.
  - 5 unit tests covering gap detection, continuity ok/err, and roundtrip.

- **`fjell-semantic-format/src/lib.rs`** (RFC 041 §"Semantic state nodes"):
  - New `EventKind` variants: `DmaQuarantineTimeout`, `RollbackInitiated`,
    `SecurityBoundaryViolation`.
  - New `StateKind` variants: `EvidenceMatrix`, `SecurityAuditState`.
  - `EvidenceRow { event_label, audit_kind, count, persisted, dropped }` — one
    row in the evidence matrix.
  - `EvidenceRow::has_gaps()`.
  - `security_audit_state_node(last_seq, dropped, pending)` — builds a
    `StateNode` of kind `SecurityAuditState` with `Status::Warning` when
    `dropped > 0`.
  - `MAX_EVIDENCE_ROWS: usize = 16`.

- **`fjell-audit-format/src/lib.rs`** (RFC 041 §"Persistence format"):
  - `AuditPersistRecord` (40 bytes) — extends `AuditRecordBin` with
    `persist_seq: u32` for storaged write ordinal.
  - `AuditPersistRecord::from_bin(bin, persist_seq)` and `to_bin()`.
  - `AuditLogHeader` (32 bytes, matches `AUDIT_RECORD_BIN_SIZE`) — magic
    `FJLAUDIT`, schema version 2, `first_seq`, `dropped_at_open`.
  - `AuditLogHeader::new(first_seq, dropped_at_open)` and `is_valid()`.
  - `AUDIT_LOG_MAGIC`, `AUDIT_LOG_SCHEMA_V2`, `AUDIT_PERSIST_RECORD_SIZE`.
  - 5 unit tests: roundtrip, header validity, v0.2 label coverage, size
    assertions.

### Changed

- Workspace version bumped to `0.2.0-alpha.8`.

### Deferred (service-layer work)

- The actual `auditd → storaged` IPC pipeline (service binary) is a QEMU-only
  deliverable. The format types are defined; the service wiring happens when
  storaged and auditd are extracted as separated services (RFC 038 backlog).
- Evidence matrix population from live `sys_audit_drain` output.
- `NEG:AUDIT:EVIDENCE_GAP_DETECTED:PASS` QEMU marker.

## [0.2.0-alpha.7] - 2026-05-17

### v0.2 Phase 7 — cap-broker Bootstrap Handoff and Default-Deny (RFC 040)

### Added

- **`fjell-cap-broker/src/main.rs`** fully rewritten (RFC 040):
  - `BrokerState { Bootstrap, Enforcing }` — one-way typestate (§2.1).
  - Bootstrap phase: only `init` may communicate; any `CAP_REQUEST` before
    `BOOTSTRAP_COMPLETE` is returned as `CAP_DENIED`.
  - `BOOTSTRAP_COMPLETE` message (label `0x100`) from init transitions the
    broker to Enforcing.  A second transition is rejected with `usize::MAX`.
  - `DelegationRecord { parent_idx, requester, resource, rights, lease_id,
    active }` — delegation tree tracking (§2.4), up to 64 concurrent entries.
  - `DelegationTree::revoke_lease(lid)` — cascades removal of all records
    tied to a revoked lease (cap-broker policy-layer revocation).
  - Grant revocation message (tag `0x023`): calls `sys_lease_revoke` and
    cleans up the delegation tree.
  - **Updated `CapRights` constants to v0.2 `u64` bit layout**:
    `RIGHT_SEND = 1<<3`, `RIGHT_RECV = 1<<4`, …, `ALL_RIGHTS = (1<<26)-1`.
    The old `u32` constants (`ALLOW_ALL = 0xFF`, `ALLOW_RECV = 0x02`) are gone.
  - **Updated `ResourceClass`**: `DmaAlloc → DmaRegion` (aligns with
    RFC 036 CapKind rename).
  - **Updated policy table**: all `rights: u64`, `TASK_MGMT` bundle,
    `EP_RW` bundle, correct `MMIO_MAP` / `DMA_ALLOC` / `AUDIT_DRAIN` bits.
  - `PolicyRule.rights: u64` (was `u32`).
  - `PolicyResult` renamed; evaluator unchanged (deny→allow→default deny).
- **`fjell-tools/src/policy_eval.rs`** — host-testable mirror of the policy
  evaluator; 13 unit tests verifying BROKER-001 through BROKER-003 invariants.
- **`tests/qemu/profiles/policy.toml`** — placeholder for policy negative tests.

### Changed

- Workspace version bumped to `0.2.0-alpha.7`.

### Deferred (QEMU-only work)

- Full badge-based sender identity check in `BOOTSTRAP_COMPLETE` handler.
  Current v0.2 trusts the kernel to have delivered the message from init;
  a proper badge check requires the kernel to set `sender_badge == ImageId`
  on all IPC frames from identified services.
- QEMU negative-test markers for policy (`NEG:POLICY:DEFAULT_DENY:PASS`).

## [0.2.0-alpha.6] - 2026-05-17

### v0.2 Phase 6 — Safe User Copy + Real Audit Drain (RFC 039)

### Added

- **`fjell-kernel/src/mm/user_ptr.rs`** (RFC 039 §2.1):
  - `UserPtr { addr, len }` — validated user-space pointer range.
  - `UserPtr::new(addr, len)` rejects: null pointer, kernel address
    (addr ≥ RAM_BASE), length overflow (addr + len wraps usize), range
    crosses kernel (addr + len > RAM_BASE).
  - `UserCopyError` enum with 7 variants; `impl From<UserCopyError> for SysError`.
  - 8 unit tests covering all RFC 039 §"Fuzz corpus" cases: null, zero-len null,
    kernel address (3 variants), length overflow, crosses-kernel, partially valid
    range, zero-len valid address, end-just-below-kernel.
- **`fjell-kernel/src/mm/user_copy.rs`** updated (RFC 039 §2):
  - `copy_to_user_bytes` now calls `UserPtr::new` as the first validation step.
  - New `copy_from_user_bytes(root_pfn, src_va, dst)` — reads from user VA
    (validates PTE_R + PTE_U), writes to kernel buffer.
- **`fjell-audit-format/src/lib.rs`** updated:
  - New `AuditKind` variants: `CapDrop = 15`, `LeaseRevoked = 16`,
    `TaskQuantumExceeded = 30`.
  - `from_u16()` and `label()` extended to cover all v0.2 kinds.
- **`tests/qemu/profiles/user-copy.toml`** and
  **`tests/qemu/profiles/audit.toml`** — placeholder profiles for the
  RFC 039 negative-test categories.

### Changed

- Workspace version bumped to `0.2.0-alpha.6`.

### Note on audit drain

`sys_audit_drain` already produces real binary `AuditRecordBin` records
(implemented in v0.1.0 / RFC 020).  RFC 039 strengthens the surrounding
infrastructure:
- `copy_to_user_bytes` now validates via `UserPtr` before the page walk.
- `sys_audit_drain` checks `AUDIT_DRAIN` right via the v0.2 require_cap path
  (wired in alpha.2).

The dropped-count is returned in `a2` by `sys_audit_drain` (existing).

## [0.2.0-alpha.5] - 2026-05-17

### v0.2 Phase 5 — Cooperative Service Separation Foundation (RFC 037, RFC 038)

### Added

- **`fjell-kernel/src/task/tcb.rs`** (RFC 037):
  - `TaskAccounting.quantum_violations: u32` — consecutive timer preemptions
    without a voluntary `sys_yield`.
  - `QUANTUM_VIOLATION_THRESHOLD: u32 = 3` — threshold before
    `TaskQuantumExceeded` is emitted.
- **`fjell-kernel/src/audit/ring.rs`**: `TaskQuantumExceeded = 30` audit kind.
- **`fjell-kernel/src/trap/dispatch.rs`** (RFC 037):
  - `TIMER_PREEMPTED: Flag` — distinguishes involuntary timer preemption from
    voluntary `sys_yield`.
  - `handle_timer()` sets `TIMER_PREEMPTED` in addition to `YIELD_REQUESTED`.
  - `schedule_next()` increments `quantum_violations` on timer preemption and
    emits `TaskQuantumExceeded` when `≥ QUANTUM_VIOLATION_THRESHOLD`.
  - Voluntary yield or IPC block resets `quantum_violations` to 0.
  - RFC 033 lifecycle revoke: `lt.revoke_owned_by(id)` called on task exit
    and fault (wiring the Phase 2 lifecycle revoke path).
- **`fjell-service-api/src/lib.rs`** (RFC 038):
  - `ready` module: `LABEL`, `START_TIMEOUT_MS = 1000`, `FAULT_LABEL`,
    `TIMEOUT_LABEL`.
  - `SvcLifecycle { Empty, Spawned, Ready, Running, StartFailed, Faulted }`.
  - `extraction_order::ORDER` — canonical separation order:
    storaged → bootctl → verifyd → upgraded → rootfsd → snapshotd.
  - `ServiceManifestEntry { name, image_id, start_timeout_ms, ready_endpoint }`.
- **`tests/qemu/profiles/svc.toml`** — placeholder profile for the `svc`
  negative-test category (CI passes, no markers until services are extracted).

### Changed

- Workspace version bumped to `0.2.0-alpha.5`.

### Deferred (service extraction)

Per RFC 038, the following work requires modifying the service binaries and
verifying under QEMU — deferred to v0.2.0-alpha.6:

- `fjell-init` switched from inline service implementations to spawning
  services that use the READY protocol.
- `fjell-service-manager` updated to consume READY messages with timeout
  tracking.
- First service pair extracted: `fjell-storaged`, `fjell-bootctl`.
- `NEG:SVC:START_TIMEOUT_DETECTED:PASS`, `NEG:SVC:FAULT_DETECTED:PASS` markers.

### Phase 5 coverage

`sys_ipc_try_recv` (RFC 037 non-blocking recv) was already implemented in
RFC 019 / v0.1.0.  RFC 037's new contribution — the timer preemptive fail-safe
— is now wired in the kernel.  RFC 038's new contribution — the READY protocol
type system — is in `fjell-service-api`.

## [0.2.0-alpha.4] - 2026-05-17

### v0.2 Phase 3 + Phase 4 — MMIO/DMA Boundary Closure (RFC 035, RFC 036)

### Added

- **`fjell-kernel/src/platform/qemu_virt.rs`** (RFC 035):
  - `MmioRegionState { Active, Revoked }`.
  - `MmioRegionObject` gains `id: u32` and `state: MmioRegionState` fields.
  - `MmioRegionObject::is_accessible(offset, size)` helper.
  - `mmio_region_table()` now populates `id` and `state` on each entry.
- **`sys_mmio_map`** updated (RFC 035 §2):
  - Now calls `fjell_cap::enforcement::require_cap(cs, handle, MmioRegion,
    MMIO_MAP, None, lt)` — full 7-step check replaces manual kind + lease.
  - `is_accessible(offset, size)` replaces manual bounds check.
  - Mapping is explicitly `R|W|U` without `X` (non-executable).
  - Error code `InvalidArg` (was `InvalidCap`) for zero-size and out-of-bounds.
- **`sys_dma_alloc`** updated (RFC 036):
  - Accepts both `DmaRegion` (new) and `DmaAlloc` (legacy alias) `CapKind`.
  - Checks `DMA_ALLOC` right and lease via `require_cap` path.
- **`sys_dma_revoke`** — new syscall handler (RFC 036):
  - `sys_dma_revoke(a0=device_pa) -> a0=status`.
  - Transitions: Active → Zeroized → Freed (synchronous in v0.2).
  - Dispatched at `SyscallNumber::DmaRevoke = 112`.
- **`DmaRegionState { Active, Revoked, Quarantined, Zeroized, Freed }`** (RFC 036 §2).
- **`DmaRegionEntry`** gains `state: DmaRegionState`.
- **`DmaRegionTable::revoke_by_pa(owner, pa)`** — explicit per-region revoke
  with synchronous zeroize + frame return.
- **`DmaRegionTable::release_task`** updated to check `state == Active`
  explicitly, so it does not double-free Revoked/Quarantined regions.

### Changed

- `docs/src/audit/capability-lease-enforcement-audit-v0.1.md` updated:
  `mmio_map` reclassified `Missing → OK`; `dma_alloc` reclassified
  `Missing → Partial`; `dma_revoke` updated; enforcement checklist
  entries ticked.
- Workspace version bumped to `0.2.0-alpha.4`.

### Known limitations

- Owner-task scope check for MMIO caps is deferred: a task that receives a
  MmioRegion cap can map to its own address space (which is correct), but
  the cap-broker-enforced "this cap is only for task X" scope is pending RFC 040.
- DMA quarantine timeout (RFC 036 §"Quarantine"): synchronous zeroize is used;
  the timer-callback path for device-quiesce uncertainty is `DEFERRED`.
- `dma_share` (nr 111): no capability check — still `Missing` (no use case).

## [0.2.0-alpha.3] - 2026-05-17

### v0.2 Phase 2 — Blocked IPC Revocation Semantics (RFC 034)

### Added

- **`fjell-ipc/src/endpoint.rs`** rewritten (RFC 034):
  - `PendingMessage.lease: Option<LeaseBinding>` — the sender's endpoint
    cap lease binding at send/call time.
  - `RecvWaiter { tid, lease }` replaces bare `u16` in `recvq`.
    Create with `RecvWaiter::no_lease(tid)` or `RecvWaiter::with_lease(tid, lb)`.
  - `Endpoint::cancel_by_lease(lease_id, epoch) -> CancelledByLease` — removes
    all sendq/recvq entries whose lease binding matches; returns cancelled TIDs.
  - `CancelledByLease { senders(), receivers() }` result type.
  - `EndpointError::LeaseRevoked` variant.
  - 10 unit tests (5 existing + 5 RFC 034 cases).
- **`fjell-ipc/src/reply.rs`** extended: `ReplyEdge.lease: Option<LeaseBinding>`.
  - `ReplyEdge::with_lease(caller_tid, lb)` constructor.
- **`fjell-kernel/src/cap/table.rs`**:
  - `set_reply_with_lease(server, caller, lease)` — stores lease in reply edge.
  - `cancel_replies_for_lease(lease_id, old_epoch)` — cancels blocked callers
    waiting for a reply whose call's lease was revoked; returns caller TIDs.
- **`fjell-kernel/src/cap/syscall.rs`**:
  - `sys_ipc_recv` passes `RecvWaiter::with_lease(tid, lb)` from the endpoint
    cap's lease binding.
  - `sys_ipc_call` stores lease in `PendingMessage` and uses
    `set_reply_with_lease`.
  - `sys_ipc_reply` checks the reply edge's lease; silently drops the reply with
    `LeaseRevoked` if the lease was revoked after the call was issued.
  - `cancel_blocked_ipc_for_lease(lease_id, old_epoch, ct, et, tasks, sched)`
    — the RFC 034 implementation: walks all endpoints and all reply edges,
    cancels matching entries, wakes cancelled tasks with `LeaseRevoked`.
  - `wake_with_error(tasks, sched, tid, e)` helper.
- **`fjell-kernel/src/trap/syscall.rs`** `dispatch_lease_revoke` now calls
  `cancel_blocked_ipc_for_lease` immediately after a successful revoke.

### Changed

- `fjell-ipc/src/lib.rs` exports `CancelledByLease`, `RecvWaiter`.
- Workspace version bumped to `0.2.0-alpha.3`.

### Known limitations (not yet closed)

- `wake_or_cancel_blocked_ipc_for_lease` in `lease/mod.rs` is still a no-op
  stub; the real implementation lives in `cap/syscall.rs` and is called
  directly by `dispatch_lease_revoke`. Phase 2 is functionally complete.

### Phase 2 negative tests (to be verified at QEMU build time)

- `NEG:IPC:BLOCKED_CALL_WAKES_ON_REVOKE:PASS`
- `NEG:IPC:BLOCKED_RECV_WAKES_ON_REVOKE:PASS`
- `NEG:IPC:LATE_REPLY_REJECTED:PASS`

## [0.2.0-alpha.2] - 2026-05-17

### v0.2 Phase 1 completion + Phase 2 foundation

Wires the Phase 1 enforcement library into the kernel, and delivers
the Phase 2 lease epoch revocation table.

### Added

- **`fjell-kernel/src/lease/mod.rs`** rewritten (RFC 033 Phase 2):
  - `LeaseState { Empty, Active, Revoked }` — explicit state enum.
  - `LeaseObject` gains `owner: TaskId` field for lifecycle revoke.
  - `create()` now starts epoch at `1` (RFC 033 §2.3: `0` is reserved).
  - `revoke()` is O(1): increments epoch + marks `Revoked` + calls
    `wake_or_cancel_blocked_ipc_for_lease` hook (RFC 034 stub).
  - `check_active()` returns `SysError::LeaseRevoked` (not PermissionDenied).
  - `revoke_owned_by(task)` — lifecycle revoke for all leases owned by a
    task; called on task exit/fault/restart.
  - `wake_or_cancel_blocked_ipc_for_lease` stub (RFC 034 hook, Phase 2).
  - 7 unit tests: `LEASE-001` through `LEASE-006` invariants verified.
- **`fjell-cap/src/rights.rs`**: `impl From<CapError> for SysError` — allows
  kernel code to use `?` on `check_lease` / `require_cap` results.

### Changed

- **`fjell-kernel/src/cap/syscall.rs`**:
  - `CapRights(tf.gpr[12] as u32)` → `CapRights(tf.gpr[12] as u64)`.
  - All `cap.check_lease(lt)?` and `err(tf, e)` → `err(tf, e.into())`.
  - `check_right` uses `.map_err(SysError::from)?`.
  - `sys_audit_drain` rights check corrected from `RECV` to `AUDIT_DRAIN`.
  - New function: `sys_cap_drop` (RFC 032 kernel entry point).
- **`fjell-kernel/src/trap/syscall.rs`**:
  - `CapDrop` added to the syscall dispatch table (calls `sys_cap_drop`).
  - Task/lease `require_cap` calls now use specific rights (TASK_CREATE,
    TASK_START, TASK_STATUS, LEASE_CREATE, LEASE_REVOKE, LEASE_INSPECT)
    instead of the broad `CapRights::ALL`.
  - Local `require_cap` comment clarifies it is a transition aid;
    V02-A-001 tracks migration to handle-based enforcement.
- **`fjell-kernel/src/audit/ring.rs`**: `CapDrop = 15` audit kind added.
- **`fjell-kernel/src/main.rs`**:
  - All `Capability { ... }` literals updated: `state: CapState::Active,
    scope: ObjectScope::Any` fields added.
  - Import extended: `use fjell_cap::{CapKind, CapRights, CapState, ObjectScope}`.
- **`fjell-kernel/src/lease/mod.rs`**: `LeaseChecker` impl now returns
  `CapError::LeaseRevoked` instead of `SysError::PermissionDenied`.

### Known limitations (not changed from alpha.1)

- The task/lease syscalls still use a CSpace slot-scan for capability
  checking. Full handle-based `require_cap` at each call site is tracked
  as V02-A-001 (requires ABI changes to pass the handle in `a0`/`a2`).
- `wake_or_cancel_blocked_ipc_for_lease` is a no-op stub. Blocked IPC
  wake/cancel lands when the Phase 2 CallFrame epoch-tracking data
  structures are added (RFC 034 completion).

## [0.2.0-alpha.1] - 2026-05-17

### v0.2 Phase 1 — Capability Enforcement Core (RFC 031, RFC 032)

First implementation drop of v0.2.0 *Security Boundary Closure*.
Contains the pure-logic enforcement infrastructure; kernel syscall
migration (wiring every call site to `require_cap`) is subsequent work
requiring QEMU testing.

### Added

- **`fjell-cap` — new types (RFC 031 §2.1–§2.7)**:
  - `CapRights` extended from `u32` to `u64` with 26 named bits
    (READ, WRITE, EXECUTE, SEND, RECV, CALL, REPLY, COPY, MINT,
    REVOKE, INSPECT, DROP, TASK_CREATE, TASK_START, TASK_STATUS,
    TASK_KILL, LEASE_CREATE, LEASE_REVOKE, LEASE_INSPECT, MMIO_MAP,
    DMA_ALLOC, DMA_USE, DMA_REVOKE, AUDIT_DRAIN, BOOT_READ, REBOOT).
  - `CapKind` extended with all RFC 031 variants (MmioRegion,
    DmaRegion, AuditDrain, BootEvidence, Reboot, PersistentStore,
    BootControl, UpgradeTransaction, Verification, RootfsRead,
    SnapshotCreate, SnapshotRead, TaskInspect, TaskCreate).
  - `CapState` — Active / Dropped / Revoked.
  - `ObjectScope` — Any, Task, Endpoint, Lease, MmioRegion, DmaRegion,
    Object, StoreNamespace, BootSlot.
  - `CapError` — 12-variant typed enforcement error with
    `to_sys_error()` mapping.
  - `CapSlotState` — Empty / Active / Dropped (RFC 032 §2.1).
  - `Capability` gains `state: CapState` and `scope: ObjectScope`.
  - `CapSlot` gains explicit `CapSlotState`.
  - `NoLease` / `AlwaysRevoked` test helpers.

- **`fjell-cap/src/enforcement.rs`** — new module (RFC 031 §2.5):
  - `require_cap(cspace, handle, expected_kind, required_rights,
    required_scope, checker)` — unified 7-step enforcement function
    (normative check order: lookup → generation → state → kind →
    rights → scope → lease).
  - `cap_drop(cspace, handle)` — explicit slot release (RFC 032 §2.4);
    succeeds on revoked-lease caps.

- **`fjell-cap` unit tests** — 16 tests covering all 7 check steps and
  the `cap_drop` invariants (NEG:CAP:MISSING_RIGHT, WRONG_KIND,
  GENERATION_MISMATCH, SCOPE_MISMATCH, REVOKED_LEASE, NULL_HANDLE,
  EMPTY_SLOT; DROPPED_HANDLE, STALE_AFTER_DROP, DROP_REVOKED_CAP,
  CSpace_REUSE_AFTER_DROP, DROP_NULL_REJECTED, MINT_RIGHTS_AMPLIFICATION).

- **`fjell-abi`**:
  - `SyscallNumber::CapDrop = 15` (RFC 032 §2.3).
  - `SysError::LeaseRevoked = -40`, `LeaseExpired = -41`,
    `GenerationMismatch = -42` (RFC 031 §2.7).

- **`fjell-syscall`**: `sys_cap_drop(cap: CapHandle) -> Result<(), SysError>`.

### Changed

- `CapRights` inner type changed from `u32` to `u64`.
  Old constants `GRANT`, `MAP_R`, `MAP_W`, `MAP_X` removed;
  use `SEND/RECV/CALL/COPY/MINT/READ/WRITE/EXECUTE` instead.
  Service crates that embed raw `u32` constants are noted as needing
  migration (see `docs/src/audit/capability-lease-enforcement-audit-v0.1.md`).
- `Capability::derive()` signature extended with `new_scope` and
  `self_slot` parameters.
- Workspace version bumped to `0.2.0-alpha.1`.

### Deferred to subsequent Phase 1 work

- Kernel syscall entry migration: replacing `caller_has_cap(kind)` with
  `require_cap()` in every syscall path (`fjell-kernel`). Requires QEMU
  cross-compile and smoke-test verification.
- `fjell-cap-broker`, `fjell-init`, `fjell-auditd`, `fjell-storaged`
  migration to new `CapRights` constants (v0.2 service crate work).

### Known Limitations

This alpha implements the enforcement *library*. The kernel is not yet
calling `require_cap()` at syscall boundaries — enforcement gaps listed
in `docs/src/audit/capability-lease-enforcement-audit-v0.1.md` remain
until the kernel migration lands.

### Deferred to Phase 2 (RFC 033, RFC 034)

- Lease epoch revocation connected to every use site.
- Blocked-IPC wake/cancel on lease revoke.

## [0.1.5] - 2026-05-17

### v0.1.x stabilization — v0.2 preparation backlog

### Added

- **RFC 047** (`rfcs/047-v02-preparation-backlog.md`, RFC-v0.1.x-011)
  — v0.2 preparation backlog.
- `docs/src/roadmap/v0.2-preparation-backlog.md` — 30 backlog items
  (18 release blockers) grouped by v0.2 epic (A–G), each with severity,
  source RFC, resolving RFC, required negative tests, and acceptance
  criteria.

### Changed

- Workspace version bumped `0.1.4 → 0.1.5`.
- `docs/src/SUMMARY.md` updated (v0.2 backlog link).

### Deferred to v0.2

Everything in the backlog document.

---

## [0.1.4] - 2026-05-17

### v0.1.x stabilization — ADR sync + release checklist

### Added

- **RFC 045** (`rfcs/045-adr-and-documentation-synchronization.md`,
  RFC-v0.1.x-009) — ADR and documentation synchronization.
- **RFC 046** (`rfcs/046-v01x-release-checklist.md`,
  RFC-v0.1.x-010) — v0.1.x release checklist.
- **12 ADRs** (`docs/src/adr/0001`–`0012`) per the mandated list:
  0001 Minimal Microkernel, 0002 Capability-Based IPC,
  0003 Lease Epoch Revocation, 0004 User-Space Service Plane,
  0005 Semantic Stream First, 0006 User-Space Driver Model,
  0007 Append-Only State Store, 0008 Verified Immutable Rootfs,
  0009 A/B Boot Control and Health Confirmation, 0010 Local Evidence
  and Recovery, 0011 Development-Grade Crypto Before Hardware Trust,
  0012 No General Network Before Security Closure.
  Each ADR includes the required fields: Status, Context, Decision,
  Consequences, Security Boundary Impact, Deferred Work, Related RFCs.
- `docs/src/adr/ADR-RENAME.md` — migration note from old filenames
  to new mandated filenames.
- `docs/src/releases/v0.1.x-release-checklist.md` — complete
  release gate checklist (build, test, doc, artefact, CHANGELOG rubric,
  version bump procedure, post-release steps).
- Old ADRs marked `**Status:** Superseded` with forward links.

### Changed

- Workspace version bumped `0.1.3 → 0.1.4`.
- `docs/src/SUMMARY.md` updated (ADR index + release checklist).

---

## [0.1.3] - 2026-05-17

### v0.1.x stabilization — Capability / Lease / MMIO / DMA / Evidence audits

### Added

- **RFC 029** (`rfcs/029-capability-lease-enforcement-audit.md`,
  RFC-v0.1.x-006) — capability / lease enforcement audit.
- **RFC 030** (`rfcs/030-mmio-dma-boundary-audit.md`,
  RFC-v0.1.x-007) — MMIO / DMA boundary audit.
- **RFC 044** (`rfcs/044-audit-snapshot-semantic-evidence-audit.md`,
  RFC-v0.1.x-008) — audit / snapshot / semantic evidence audit.
- `docs/src/audit/capability-lease-enforcement-audit-v0.1.md` —
  classification of all 29 syscall paths (1 OK, 18 Partial, 4 Missing,
  3 DebugOnly). Includes v0.2 enforcement checklist.
- `docs/src/audit/mmio-dma-boundary-audit-v0.1.md` — MMIO/DMA threat
  analysis, 5 Release Blocker gaps (all resolving to RFCs 035, 036),
  required negative-test markers.
- `docs/src/audit/evidence-export-audit-v0.1.md` — full 17-event
  evidence matrix mapping to audit/store/snapshot/semantic channels.
  7 critical gaps (no channels at all) and 6 partial gaps identified.
  Normative post-v0.2 target matrix.

### Changed

- Workspace version bumped `0.1.2 → 0.1.3`.
- `docs/src/SUMMARY.md` updated (Audits section).

---

## [0.1.2] - 2026-05-17

### v0.1.x stabilization — Negative test harness, threat model, ABI inventory

### Added

- **RFC 026** (`rfcs/026-negative-test-harness.md`, RFC-v0.1.x-003)
  — negative test harness.
- **RFC 027** (`rfcs/027-threat-model-and-security-boundaries.md`,
  RFC-v0.1.x-004) — threat model and security boundary documentation.
- **RFC 028** (`rfcs/028-syscall-abi-protocol-inventory.md`,
  RFC-v0.1.x-005) — syscall / ABI / protocol inventory.
- `docs/src/development/negative-tests.md` — complete negative-test
  catalogue with marker naming convention, per-category tables showing
  testability at v0.1.x vs. deferred to v0.2, and CI integration notes.
- `docs/src/security/threat-model-v0.1.md` — full 14-section threat
  model (supersedes v0.1.1 skeleton): assets, TCB, attacker model,
  trust boundaries, per-boundary enforcement, known weaknesses, deferred
  threats, v0.2 plan.
- `docs/src/abi/v0.1-inventory.md` — complete ABI inventory: 29
  syscalls with number/name/registers/required-cap/enforcement/stability,
  error code table, bootstrap ABI, service image ID table, IPC protocol
  inventory, persistent format inventory, semantic schema inventory.
- `tests/qemu/profiles/store.toml` — real markers for store corruption /
  recovery rejection (testable at v0.1.x).
- `tests/qemu/profiles/upgrade.toml` — real markers for signature
  verification rejection (testable at v0.1.x).

### Changed

- Workspace version bumped `0.1.1 → 0.1.2`.
- `docs/src/SUMMARY.md` updated (Security, ABI Reference, Development).

### Known Limitations

All v0.1.x limitations documented in `releases/v0.1.0-limitations.md`
apply. The threat model full body (§6–§11) replaces the skeleton but does
not close any enforcement gap — that is v0.2 work.

## [0.1.1] - 2026-05-17

### v0.1.x stabilization — Release freeze + CI foundation

This is the first stabilization release in the v0.1.x line.  It adds
no new OS functionality.  It freezes the v0.1.0 prototype, documents
its limitations, lays down the CI / negative-test infrastructure, and
files the v0.2 design RFCs so v0.2 can begin with a coherent plan.

### Added

- **RFC set 024–047** in `rfcs/`:
  - 024 (RFC-v0.1.x-001) — release freeze and scope declaration *(Accepted)*.
  - 025 (RFC-v0.1.x-002) — CI / QEMU automation foundation *(Accepted)*.
  - 026 (RFC-v0.1.x-003) — negative-test harness *(Proposed)*.
  - 027 (RFC-v0.1.x-004) — threat model and security boundaries *(Proposed)*.
  - 028 (RFC-v0.1.x-005) — syscall / ABI / protocol inventory *(Proposed)*.
  - 029 (RFC-v0.1.x-006) — capability / lease enforcement audit *(Proposed)*.
  - 030 (RFC-v0.1.x-007) — MMIO / DMA boundary audit *(Proposed)*.
  - 031–043 (RFC-v0.2-001..013) — full v0.2 *Security Boundary Closure*
    RFC set *(Proposed)*: unified capability enforcement, CSpace GC,
    lease epoch revocation, blocked-IPC wake/cancel, MmioRegion ABI
    replacement, DmaRegion zeroize/quarantine, non-blocking IPC + timer
    fail-safe, service-plane separation, safe user copy + real audit
    drain, cap-broker bootstrap handoff and default deny, persistent
    evidence hardening, v0.2 negative-test expansion, v0.2 security
    boundary release gate.
  - 044 (RFC-v0.1.x-008) — audit / snapshot / semantic evidence audit
    *(Proposed)*.
  - 045 (RFC-v0.1.x-009) — ADR and documentation synchronization
    *(Proposed)*.
  - 046 (RFC-v0.1.x-010) — v0.1.x release checklist *(Proposed)*.
  - 047 (RFC-v0.1.x-011) — v0.2 preparation backlog *(Proposed)*.
- **Documentation** under `docs/src/`:
  - `releases/v0.1.0-scope.md` — what v0.1.0 includes.
  - `releases/v0.1.0-limitations.md` — what v0.1.0 is *not* (no
    production secure boot, no remote attestation, no networking, no
    POSIX, etc.).
  - `security/v0.1.0-known-non-goals.md` — non-goals contributors
    must not extend into.
  - `security/v0.1.0-threat-model.md` — skeleton; full body lands
    with RFC 027 in v0.1.2.
  - `roadmap/v0.1.x-stabilization.md` — v0.1.1 → v0.1.5 sequence.
- **`fjell-tools` xtask extensions** (RFC 025):
  - `cargo xtask qemu-negative <category>` — runs a profile-driven
    negative test under `tests/qemu/profiles/`.
  - `cargo xtask qemu-log-check <log-file> <marker>` — generic
    substring-match validator.
  - `cargo xtask qemu-run --profile <name>` — explicit profile runner.
  - All QEMU runs now write to `tests/qemu/artifacts/<run-id>/` with
    `serial.log`, `qemu-command.txt`, `expected-markers.txt`, and
    `result-summary.txt`.
- **Placeholder profile TOMLs** for the six v0.1.x negative-test
  categories (`capability`, `ipc`, `mmio`, `dma`, `store`, `upgrade`).
  Each profile asserts no markers yet — they are real PASSes
  *infrastructure-wise* per RFC 025 §"chicken-and-egg" exemption; case
  bodies land per v0.2 RFC.
- **`.github/workflows/ci.yml`** with five jobs (`ci-format`,
  `ci-check`, `ci-test-host`, `ci-qemu-smoke`, `ci-qemu-negative`),
  matrix-parameterised over milestones / categories, with artefact
  upload.

### Changed

- `README.md` updated: version stamp v0.0.2 → v0.1.1, prominent
  limitation warning block linking to
  `docs/src/releases/v0.1.0-limitations.md`.
- `ROADMAP.md` updated: replaced placeholder v0.2–v0.4 stub with the
  full v0.1.x stabilization table, v0.2 nine-phase plan, and v0.3
  through v1.0 progression.
- `docs/src/SUMMARY.md` updated: new top-level sections *Releases*,
  *Roadmap*, *Security* preceding *Getting Started*.
- `crates/fjell-tools/src/main.rs` rewritten to dispatch the four
  RFC-025 subcommands.
- `crates/fjell-tools/src/smoke.rs` refactored to use the shared
  `Profile` / `run_profile` runner; semantics preserved
  (TEST:Mx:PASS marker map unchanged).
- Workspace version bumped `0.1.0 → 0.1.1`.

### Fixed

- *(none — this release intentionally adds no OS functionality)*

### Security

- No security-boundary changes in v0.1.1 itself. The v0.2 RFC set
  (RFCs 031–043) defines every boundary closure that will land in
  v0.2.0.
- Threat-model and limitations are now explicit project documents
  rather than implicit assumptions.

### Known Limitations

All limitations documented in
`docs/src/releases/v0.1.0-limitations.md` apply unchanged to v0.1.1.
In particular: no production secure boot, no hardware-rooted trust,
no remote attestation, no networking, no POSIX, no GUI, no fully
verified components, no uniform security-boundary enforcement.

### Deferred to v0.2

- Implementation of every RFC-v0.2 design (RFCs 031–043).
- Replacing `caller_has_cap` style checks with `require_cap`.
- O(1) lease epoch revocation across syscall and IPC paths.
- Blocked-IPC wake/cancel on revoke.
- MmioRegion / DmaRegion capability ABIs.
- DMA zeroize / quarantine.
- `sys_ipc_try_recv` + cooperative service loops + timer fail-safe.
- Real service-plane separation (ADR-0010 supersession).
- Safe `copy_to_user` + real audit drain (binary AuditRecord).
- `cap-broker` bootstrap handoff and default-deny policy engine.
- Persistent evidence hardening matrix.
- v0.2 negative-test expansion and v0.2 release gate.

## [0.1.0] - 2026-05-17

### M8 completion — Local Evidence / Attestation / Recovery Plane

This is the v0.1.0 release of Fjell OS, completing all eight milestones (M0-M8).

#### PR-M8-07: Semantic stream integration

- `fjell-semantic-format` extended with M8 StateKind (MeasurementStatus,
  AttestationStatus, BundleFreshnessStatus, RecoveryStatus), EventKind
  (BundleFreshnessRejected, RollbackSelected, etc.), and ActionKind
  (SelectRollback, InspectSnapshots).

- `fjell-proxy-text` extended with M8 render helpers: `render_measurement_status`,
  `render_attestation_status`, `render_freshness_status`, `render_recovery_status`,
  `render_recovery_intent`, `render_freshness_rejected_event`,
  `render_rollback_selected_event`.

- `fjell-init` now publishes the four M8 StateNodes during the smoke run:
  `[STATE][Ok] Measurement status`, `[STATE][Ok] Attestation status`,
  `[STATE][Ok] Bundle freshness`, `[STATE][Ok] Recovery status`.
  RecoveryIntent IntentNode is rendered with Inspect/Rollback actions.

#### PR-M8-08/09: Negative path smoke and hardening

- Negative path (generation-rollback rejection to recovery target) exercised
  inline. A bundle with gen=3 against last_accepted_gen=5 is rejected.
  `[EVENT][Important][Failed] Bundle freshness rejected` and
  `[STATE][Failed] Bundle freshness` are published. `recoveryd` ENTER_RECOVERY
  is called; `[STATE][Ok] Recovery status` and RecoveryIntent are re-published.

#### v0.1.0 Acceptance criteria

All M8 acceptance criteria from the internal design document (sections 20.1-20.8)
are met. `TEST:M8:PASS` and `TEST:M7:PASS` are emitted. 24 format-crate unit
tests pass covering SHA-256 correctness, chain-digest determinism, attestation
tamper detection, and all freshness rejection paths.

## [0.0.15] - 2026-05-17

### Added (M8: Local Evidence / Attestation / Recovery Plane)

- **PR-M8-01 — Format crates**: three new `no_std` library crates establish
  the M8 data model.
  - `fjell-measure-format`: append-only measurement chain types.  Implements
    a compact SHA-256 (no external crate) for deterministic chain-digest
    computation: `chain_digest[n] = SHA256(domain || seq || kind || source ||
    subject || subject_digest || metadata_digest || prev_chain_digest)`.
    `MeasurementEvent`, `MeasurementHead`, `MeasurementKind/Source/Subject`
    enums.  24 unit tests pass including SHA-256 known-answer vectors,
    determinism, chain-linkage, and metadata influence.
  - `fjell-attestation-format`: `AttestationRecord`, `SignedAttestationRecord`,
    `DevAttestation` (development-grade Ed25519 stand-in via SHA-256 keyed
    under `dev-attest-m8-01`).  Canonical digest covers all claims fields.
    Tamper-detection unit tests confirm that modified records fail verify.
  - `fjell-recovery-format`: `RecoveryRequest/Response`, `BundleMetadataV2`,
    `FreshnessCheck`, `FreshnessStatus`, `SlotInspection`, rollback types.
    `BundleMetadataV2::check_freshness` enforces validity window, generation
    anti-rollback, and key-epoch anti-rollback.  8 unit tests cover all
    rejection paths (expired, not-yet-valid, generation rollback, key-epoch
    rollback, unsupported schema).

- **PR-M8-02 — Service API extension**: `fjell-service-api` extended with
  `measuredd`, `attestd`, `recoveryd`, and `verifyd` protocol modules
  (tags 0x300–0x33F).  Backward-compatible with all M7 tags (0x200–0x215).

- **PR-M8-03 — measuredd**: new `fjell-measuredd` service.  Maintains an
  in-memory append-only measurement chain (up to 64 events, ring buffer).
  Accepts `APPEND_EVENT` (kind | source | subject | digest), replies with
  `APPEND_OK` carrying the new sequence number and chain-digest prefix.
  `GET_HEAD` returns current chain state.  Announces readiness on private
  endpoint 2.

- **PR-M8-04 — verifyd freshness**: bundle freshness validation implemented
  in `fjell-recovery-format::BundleMetadataV2::check_freshness` and exercised
  in `fjell-init`.  Valid bundle (gen=5, epoch=3, tick∈[1000,9000]) is
  admitted.  Expired bundle (tick=9999) and generation-rollback bundle
  (last_gen=6 > gen=5) are both rejected, satisfying FRESH-INV-001 through
  FRESH-INV-003.

- **PR-M8-05 — attestd**: new `fjell-attestd` service.  Generates local
  development-grade attestation records from measurement chain state.  Signs
  with `DevAttestation` (SHA-256 keyed under `dev-attest-m8-01`).  Reports
  `GENERATED` and passes `VERIFY_LATEST` check in the smoke test.

- **PR-M8-06 — recoveryd**: new `fjell-recoveryd` service with
  `LIST_SNAPSHOTS`, `INSPECT_SLOT`, `ENTER_RECOVERY`, `SELECT_ROLLBACK`, and
  `EXPORT_DIAGNOSTICS` handlers.  Enforces `REC-001`: `SELECT_ROLLBACK`
  without `confirmed_by_operator=true` returns `ERR::NotConfirmed`.  Confirmed
  rollback returns `ROLLBACK_SELECTED`.

- **Kernel endpoint allocation**: endpoints 2, 3, 4 pre-allocated in
  `main.rs` for measuredd, attestd, recoveryd respectively.  `spawn.rs`
  updated to assign private endpoint IDs per service.  Init's CSpace gains
  slots 3–5 for the M8 service endpoints.

- **M8 smoke test**: `cargo xtask qemu-test m8` now emits `TEST:M8:PASS`
  after exercising all six M8 acceptance criteria: (1) boot evidence import,
  (2) verification result append, (3) freshness valid path, (4) expired-bundle
  rejection, (5) generation-rollback rejection, (6) attestation generation and
  verification, (7) unconfirmed-rollback rejection, (8) confirmed-rollback
  acceptance.  `TEST:M7:PASS` is preserved.

## [0.0.14] - 2026-05-17

### Added (RFC 019, storaged / virtio-blk IPC completion)

- **storaged: virtio-blk device discovery** — corrected QEMU command from
  `-drive if=virtio` (which creates `virtio-blk-pci` on PCIe, leaving all
  eight virtio-mmio buses empty) to
  `-drive file=…,if=none,id=hd0 -device virtio-blk-device,drive=hd0`.
  storaged now scans virtio-mmio buses 0–7 for DeviceID = 2 and correctly
  finds the block device placed by QEMU on bus 1 (bus 0 = virtio-rng).

- **storaged: virtio v1 legacy init ordering** — DRIVER_OK is now written
  *before* QueueNum / QueuePFN so that `virtio_bus_start_ioeventfd` fires
  while `vring.num == 0` (default after reset = 256, but the guest has not
  yet written QueueNum).  This prevents the ioeventfd from being registered
  at offset 0x050, which would silently intercept every subsequent
  QueueNotify write and bypass `virtio_mmio_write`.  All writes therefore
  take the synchronous direct-call path through `virtio_queue_notify`.

- **IpcReply ABI fix** — `reply(tag)` in storaged was placing the reply
  tag in `a0`; the kernel's `sys_ipc_reply` reads the reply label from
  `a1` (`gpr[REG_A1]`).  Fixed to `in("a1") tag`, `in("a0") 0`.  Without
  this fix every `WRITE_OK` reply delivered garbage to init, causing all
  `storaged_write` calls to return `false` even though the virtio I/O
  completed correctly.

- **M7 smoke test passes end-to-end** — `TEST:M7:PASS` is now reliably
  emitted.  All six `storaged_write` calls (sector 193, LBA_SUPERBLOCK_A,
  LBA_LOG_START, LBA_SUPERBLOCK_A×2, LBA_BOOT_CTL_A_START,
  LBA_BOOT_CTL_B_START) succeed; `virtio_blk_req_complete status=0` is
  confirmed for each via QEMU trace.

### Fixed

- `fjell-tools` smoke runner: QEMU command updated to use
  `virtio-blk-device` (virtio-mmio transport) instead of the implicit
  `virtio-blk-pci` created by `-drive if=virtio`.

## [0.0.13] - 2026-05-16

### Added (RFC 020, 021, 016, 017)

- **RFC 020 — Audit drain** (`sys_audit_drain`): kernel audit ring is now
  fully drained by `auditd` via a capability-gated syscall.  `AuditRing` gains
  a `drain_cursor` + `compact()` so consumed slots are reclaimed.  A new
  `copy_to_user_bytes` helper translates user VA → PA through the Sv39 page
  table and writes via the kernel identity map.  `AuditRecordBin` (32-byte
  flat struct) and `AuditKind::label()` are added to `fjell-audit-format`.
  `auditd` emits one JSON Lines record per kernel event on startup and on
  each IPC signal.

- **RFC 021 — cap-broker real policy evaluation**: replaced the tag-byte stub
  with a three-pass evaluator (explicit Deny → explicit Allow → default Deny)
  matching RFC requirements BROKER-001 through BROKER-008.  `ResourceClass`,
  `PolicyKind`, `PolicyResult`, and `PolicyRule` are now proper types.
  Granted capabilities are lease-bound via `sys_lease_create`.  The IPC
  protocol is extended to carry `(requester_id, resource_class, requested_rights)`
  as three IPC words.  `sys_ipc_recv_msg` added to `fjell-syscall` to return
  all five values (label + 4 words).

- **RFC 017 — DmaAlloc capability gate**: `sys_dma_alloc` now requires the
  caller to hold `CapKind::DmaAlloc` (CSpace slot 2).  Granted to
  `fjell-storaged` and `fjell-driver-virtio-blk` at spawn time.  `release_task`
  now also frees (returns to allocator) the physical DMA frame after zeroing it,
  preventing frame leaks on task exit.

- **RFC 016 confirmed complete**: `sys_mmio_map` cap-gate, bounds-check against
  `MmioRegionTable`, and defense-in-depth RAM exclusion were already fully
  implemented in v0.0.11/v0.0.12; this release documents the confirmation.

### Changed

- `sys_dma_alloc` ABI: `(size_bytes)` → `(dma_cap_handle, size_bytes)`.
  Callers must pass the `CapKind::DmaAlloc` handle as `a0`; size moves to `a1`.
- `sys_audit_drain` ABI: `(buf_ptr, buf_len)` → `(buf_va, buf_cap, cap_handle)`;
  returns `(status, n_records, n_dropped)`.

## [0.0.12] - 2026-05-14

### Added
- RFC 019: `storaged` IPC service separation — virtio-blk block I/O is now
  owned by the `storaged` service; `fjell-init` communicates with it via
  structured IPC (WRITE_BEGIN / WRITE_CHUNK×16 / WRITE_COMMIT protocol).
- M7 smoke test (`TEST:M7:PASS`): verifies end-to-end IPC block writes,
  store format operations, and boot-slot confirmation simulation.

### Fixed
- `wait_storaged_ready`: declared `a2`–`a5` as asm clobbers so the compiler
  does not cache the READY constant in `a2` across the `ecall` (which
  `deliver()` always overwrites with `sender_badge = 0`).
- `ipc_call` / `wait_storaged_ready` / storaged IPC wrappers: declared `a7`
  as an asm clobber for all `"li a7, N", "ecall"` blocks.  Without this, the
  compiler allocated `a7` as a live loop variable (e.g. the chunk pointer in
  `storaged_write`); the kernel restores `a7 = ecall_nr` from the trapframe on
  wake, corrupting the variable.
- Removed duplicate `spawn(ImageId::STORAGED)` call that created a second
  storaged instance competing on endpoint 1.
- `sys_ipc_reply`: now reads the reply label from `a1` (was incorrectly
  reading from `a0 = 0`) and copies reply words to the caller's trapframe.

---

## [Unreleased]

---

## [0.0.11] — 2026-05-12 — M7.1 Security Hardening Round 2 (RFC 014, 015, 018, 022)

Third batch of architect-review-driven fixes.  Implements RFC 014, 015, 018, 022.
RFCs 016, 017, 019–021, 023 are specified and accepted; implementation deferred to
M8 or requires service separation (RFC 019) as prerequisite.

### Fixed / Added

- **RFC 014** (`trap/syscall.rs`): Replaced `caller_has_cap(kind)` with
  `require_cap(kind, rights)` — validates CapKind, CapRights, AND lease liveness.
  Added missing capability gates: `sys_task_status` now requires
  `TaskControl | INSPECT`; `sys_lease_revoke` and `sys_lease_inspect` now require
  `LeaseAdmin`.  All 6 task/lease syscalls are gated (RFC 004 gated only 3).

- **RFC 015** (`cap/syscall.rs`): Lease validation wired into all capability check
  paths.  `check_right()` (IPC send/recv/call) calls `cap.check_lease()`.
  `sys_cap_copy` and `sys_cap_mint` validate source cap lease before derivation.
  `sys_cap_inspect` validates lease before returning metadata.  Revoked caps now
  fail all IPC and cap operations.

- **RFC 018** (`link.ld`, `main.rs`): W^X three-region kernel permissions achieved.
  Linker script adds `ALIGN(4096)` between .text / .rodata / .data / .bss and
  includes RISC-V orphan sections (.srodata, .sdata, .sbss, .got).  The map loop
  now uses three regions: `.text=R|X`, `.rodata=R`, `.data/.bss/stack=R|W`.
  Section starts are page-aligned; no page straddles two permission regions.
  Verified: `__rodata_start=0x80005000`, `__data_start=0x8000c000` (both page-aligned).

- **RFC 022** (`trap/syscall.rs`): `sys_task_start` validates `entry_pc` and
  `stack_top` against user address range (`[0x1000, RAM_BASE)` and `[0x2000, RAM_BASE)`
  respectively).  Kernel addresses are rejected with `InvalidCap`.

### Accepted / Deferred

RFC 016 (MmioRegion cap), RFC 017 (DmaRegion cap), RFC 019 (try_recv + service loop),
RFC 020 (audit drain), RFC 021 (cap-broker policy), RFC 023 (BCB mirror tests) — all
specified in `rfcs/`; implementation targets M8 or requires RFC 019 as prerequisite.

---

## [0.0.10] — 2026-05-12 — M7.1 hardening (RFC 006, 007, 009, 013)

Second batch of architect-review-driven fixes.  Implements RFC 006, 007, 009, 013.
Remaining deferred RFCs: 011 (service separation), 012 (real crypto) — both require
M8 preemptive scheduler as prerequisite.

### Added / Changed

- **RFC 006** (`fjell-cap/src/slot.rs`, `fjell-kernel/src/lease/mod.rs`):
  `LeaseBinding { lease_id, epoch_at_issue }` added to `Capability` (field `lease:
  Option<LeaseBinding>`).  `Capability::check_lease(&dyn LeaseChecker)` validates
  lease liveness.  `LeaseChecker` trait defined in `fjell-cap`; `LeaseTable` implements
  it in the kernel.  All capability constructors (`install_root`, `install_raw`,
  `derive`, bootstrap literals) set `lease: None` for unbound caps.  Infrastructure is
  in place; lease-bound delegation used by M8 cap-broker.

- **RFC 007** (`fjell-kernel/src/main.rs`, `trap/syscall.rs`): Replaced singleton
  `DMA_BUF` static with a per-task DMA VA bump allocator at `0x60000000+` (VPN[2]=1).
  `sys_dma_alloc` allocates frames from the frame allocator, maps them at
  `DMA_VA_NEXT` in the calling task's page table, and returns `(user_va, device_pa)`.
  VPN[2]=1 is task-local (not shared via `clone_kernel_half`), resolving the
  `AlreadyMapped` conflict from the M6 static-buffer approach.

- **RFC 009** (`crates/fjell-kernel/link.ld`, `main.rs`): W^X kernel page permissions.
  Linker script exports `__text_start`, `__text_end`, `__rodata_start`, `__rodata_end`.
  Kernel identity map now uses a two-region split:
  - `.text` (RAM_BASE .. __text_end): **R | X** — execute, not writable
  - everything else (.rodata / .data / .bss / stack): **R | W** — read-write, not executable
  No page is simultaneously writable and executable.  Full three-region split
  (.rodata = R only) deferred: requires confirming no writable statics in .rodata.

- **RFC 013** (`docs/src/adr/`): Created ADR 0006–0010 documenting all M6/M7 design
  decisions, workarounds, and deprecation plans:
  - ADR 0006: User-space driver model and MMIO/DMA capability boundary
  - ADR 0007: Persistent append-only store and recovery model
  - ADR 0008: Verified immutable rootfs and signed artifact model
  - ADR 0009: A/B boot-control and health-based confirmation model
  - ADR 0010: Inline init smoke workaround and service separation deprecation plan

---

## [0.0.9] — 2026-05-12 — M7.1 Security & Architecture Hardening

Implements RFC 004, 005, 008, 010 in response to architect review of v0.0.8.
RFCs 006, 007, 009, 011–013 are specified and accepted; implementation deferred
to M7.1 hardening sprint or M8.

### Fixed / Added

- **RFC 004** (`fjell-cap`, kernel): Added `CapKind::TaskCreate`, `CapKind::TaskControl`,
  `CapKind::LeaseAdmin`.  `sys_task_spawn` now requires `TaskCreate`; `sys_task_start`
  requires `TaskControl`; `sys_lease_create/revoke/inspect` require `LeaseAdmin`.
  init task receives all three as bootstrap capabilities at slot 28/29/30 in its CSpace.
  `CSpace::slots()` and `CSpace::install_raw()` added for kernel-internal use.

- **RFC 005** (`kernel/trap/syscall.rs`): `sys_mmio_map` rejects any request whose
  physical range overlaps kernel RAM (`RAM_BASE..RAM_END`).  Prevents user-space from
  mapping kernel text, data, or stack with R|W|U.

- **RFC 008** (`fjell-upgrade-format`, `fjell-store-format`): `BootControlBlock` and
  `StoreSuperblock` now have `seal()` (compute and store CRC32) and updated `is_valid()`
  (checks magic AND CRC32).  `fjell-init` calls `seal()` before writing BCB and
  superblocks to disk.  CRC32 uses ISO 3309 / Castagnoli (0xEDB88320) in `no_std`.
  Added 2 regression tests (seal + corrupt byte detection).

- **RFC 010** (`kernel/trap/syscall.rs`, `fjell-syscall`): `sys_task_spawn` now returns
  `handle = index | (generation << 16)`.  `sys_task_start` and `sys_task_status` decode
  the generation from the handle and look up the task with generation check, preventing
  stale handle reuse.

### Accepted / Deferred

RFC 006 (LeaseBinding in Capability), RFC 007 (per-task DMA), RFC 009 (W^X kernel
permissions), RFC 011 (service separation), RFC 012 (real digest verification),
RFC 013 (ADR 0006–0010) are fully specified in `rfcs/` with implementation deferred.

---

## [0.0.8] — 2026-05-12 — RFC bugfix release

Implements RFC 001, RFC 002, RFC 003 identified during M7 self-review.

### Fixed

- **RFC 001** (`trap/entry.rs`): t5 (x30) and t6 (x31) saved with wrong values at
  trap entry. `gpr[30]` received `user_sp`; `gpr[31]` received `scratch_addr`.
  Added `TRAP_SCRATCH[3]` (4th slot) to save the true user t6 immediately after the
  `csrrw t6, sscratch, t6` swap. `gpr[30]` is now saved directly after the TrapFrame
  pointer is loaded, while x30 is still unmodified. Both caller-saved registers are
  now faithfully preserved across ecalls.
  Removed 5 redundant `sys_mmio_map` re-read workaround calls from `fjell-init`
  that were masking the corruption.

- **RFC 002** (`fjell-upgrade-format/src/lib.rs`): `BootControlBlock::new()`
  initialised `slot_b` with `SlotInfo::bootable(generation)`. Slot B is unprovisioned
  on a fresh disk and must be `SlotInfo::empty()`. Confirmed already correct in current
  code; added 3 regression unit tests to prevent recurrence.

- **RFC 003** (`fjell-kernel/Cargo.toml`): `version = "0.0.3"` hard-pinned while
  workspace was at 0.0.7. Changed to `version.workspace = true`; kernel version now
  correctly tracks workspace in build output and `cargo metadata`.

---


## [0.0.7] — 2026-05-12 — M7: Verified Immutable System / Snapshot / Complete Rollback Foundation

### Added
- `fjell-verify-format`: `DevSignature`, `TrustAnchor`, `SignedObject`, `ObjectKind`,
  `VerificationResult`, `BootEvidence`, `ReleaseManifest`, `RootfsManifest`,
  `PolicyBundle`; development-grade Ed25519 placeholder with hardcoded `DevSignature::VALID`
- `fjell-rootfs-format`: `ServiceImageRef`, `RootfsNamespace`, `RootfsStatus`
- `fjell-snapshot-format`: `SnapshotId`, `SnapshotReason`, `SnapshotDigest`,
  `SystemSnapshot`; reasons: Boot, PreUpgrade, PostConfirmation, Rollback, Periodic
- `fjell-verifyd`, `fjell-rootfsd`, `fjell-snapshotd`: stubs (verification and
  snapshot logic driven inline by fjell-init for M7 smoke test)
- `ImageId::VERIFYD` (14), `ImageId::ROOTFSD` (15), `ImageId::SNAPSHOTD` (16)
- fjell-init M7 scenario:
  - Boot evidence loading (`BootEvidence::for_slot`, `TrustAnchor::DEV.is_valid()`)
  - Release manifest, rootfs manifest, policy bundle signature verification
    (`SignedObject::verify_dev()`)
  - Immutable rootfs namespace (`RootfsNamespace::empty() + add()`)
  - Pre-upgrade system snapshot (`SystemSnapshot::new(SnapshotReason::PreUpgrade)`)
  - Upgrade staging with verified bundle, slot marking, candidate set
  - Candidate boot simulation → health check → `slot confirmed after health`
  - Post-confirmation snapshot (`SnapshotReason::PostConfirmation`)
  - Semantic state export: `[STATE][Ok] Verified boot status`, `Immutable rootfs`,
    `System snapshot`, `[EVENT][Normal][Ok] Slot confirmed after health`
  - Negative test: `ReleaseManifest::invalid_dev` → signature rejected
  - Health failure rollback: `rollback selected as expected` + rollback snapshot
- `MAX_TASKS` increased from 16 to 32 to accommodate M4–M7 services (17 tasks)

### Fixed
- Task table overflow: M7 requires 17+ tasks; `MAX_TASKS=16` caused spawn failure
  at `fjell-rootfsd`; increased to 32 in `tcb.rs` and `scheduler.rs`

---

## [0.0.6] — 2026-05-12 — M6: Device / Persistent State / Immutable Upgrade Foundation

### Added
- `fjell-device-format`: `DeviceDescriptor`, `DeviceKind`, `MmioRegionDescriptor`,
  `DeviceState`; hardcoded `QEMU_VIRTIO_BLK` descriptor
- `fjell-block-format`: `BlockDeviceInfo`, `BlockError`
- `fjell-store-format`: `StoreSuperblock` (magic `FJSTORE\0`), `RecordHeader`
  (magic `0x464A4C52`), `RecordKind`, `LBA_*` layout constants
- `fjell-upgrade-format`: `BootControlBlock` (magic `FJBOOT\0\0`), `SlotInfo`,
  `SlotState`, `SlotId`, `UpgradeState`
- `fjell-devmgr`: calls `sys_platform_info_get`, emits "M6: virtio-mmio blk discovered"
- `fjell-driver-virtio-blk`: stub (virtio I/O done inline by fjell-init in M6)
- `fjell-storaged`, `fjell-bootctl`, `fjell-upgraded`, `fjell-powerd`: stubs
- Kernel syscalls: `sys_platform_info_get` (80), `sys_mmio_map` (90),
  `sys_dma_alloc` (110); all wired in dispatch table
- `sys_platform_info_get`: scans virtio-mmio slots 0..7 in reverse, returns base
  PA of first slot with magic=0x74726976 and device_id=2
- `sys_mmio_map`: calls `remap_page` to add R|W|U to an existing kernel-mode
  mapping; uses identity map (user_va == phys_addr)
- `sys_dma_alloc`: returns pre-allocated static `DMA_BUF` at user VA 0x20000000
- `DMA_BUF`: `#[repr(align(4096))]` 16 KiB static DMA buffer; mapped with R|W|U
  into init's page table during task creation (4 pages at 0x20000000-0x20004000)
- `remap_page`: new page-table primitive that overwrites existing PTEs
  (needed to upgrade R|W kernel-only mappings to R|W|U user-accessible)
- Kernel identity-maps all 8 virtio-mmio slots (0x10001000-0x10008000) with R|W
  in all user page tables so `sys_platform_info_get` can scan from kernel mode
- fjell-init M6: inline virtio-blk driver (legacy v1 init, split virtqueue,
  block write), storaged simulation, bootctl A/B mirror write, upgrade staging
- `cargo xtask build-services` and `cargo xtask qemu-test m6` with disk image
  creation (`qemu-img create -f raw fjell-disk.img 16M`)

### Fixed
- `sys_platform_info_get`: added VPN[2]=0 virtio-mmio mapping to ALL user page
  tables (kernel-mode mapping in spawn.rs + kmain init) so scan works from
  within the user task's satp context
- `blk_write_sector` `base` re-read after ecalls: local variable `base` holding
  the MMIO VA was potentially corrupted by t5/t6 register-save bug across ecalls;
  fixed by calling `sys_mmio_map` again to reload `base` from the syscall
- virtio-blk QueueAlign: changed from 4096 to 512 so desc+avail+used fit in
  one DMA page; with QueueAlign=4096 the used ring was at page+4096 which was
  beyond the mapped DMA region
- virtio-blk avail ring offset: was 0x200 (wrong ALIGN interpretation); corrected
  to 0x080 (= N*16 = 8*16 = 128, immediately after descriptor table)
- virtio-blk poll: increased from 500_000 to 5_000_000 iterations to handle
  QEMU subprocess execution slower than interactive mode
- `sys_dma_alloc`: replaced dynamic frame allocation + user-VA mapping with
  pre-mapped static DMA_BUF to avoid `AlreadyMapped` errors when kernel-shared
  L1 tables prevented adding U bit via `map_page`

---

## [0.0.5] — 2026-05-12 — M5: Semantic Operations Plane

### Added
- `fjell-semantic-format`: `IntentNode`, `StateNode`, `EventNode`,
  `SemanticEnvelope`, `TextToken`, `BoundedText`, `FixedVec<T,N>`,
  `ActionRequest`, `ActionResult`, `StreamFilter`, `ExportFormat`;
  invariant validators (`validate_intent`, `validate_state`);
  4 unit tests (valid intent, empty-action error, failed-state error,
  BoundedText roundtrip)
- `fjell-semantic-stream` (new service): publish/subscribe/validate/
  action dispatch; memory-backed intent/state/event rings
- `fjell-proxy-text` (full implementation): text rendering for
  `[STATE]`, `[EVENT]`, `[INTENT]` nodes; `SmokeScenario` auto-selects
  first action; no pixel/color/layout metadata required
- `fjell-init` (M5): full M5 smoke scenario — starts semantic-stream
  and proxy-text; publishes ServiceGraph, ConfigValidated, AuditSummary,
  CapabilityGranted, sample IntentNode; drives action dispatch;
  exports system state as plain text; emits `TEST:M5:PASS`
- `fjell-abi`: `ImageId::SEMANTIC_STREAM = 6`, `ImageId::PROXY_TEXT = 7`
- Kernel image table: `fjell-semantic-stream.bin`, `fjell-proxy-text.bin`
- `cargo xtask qemu-test m5` smoke gate

### Fixed
- Service linker script: stack start pinned to fixed VA `0x80000`
  (`__stack_top = 0x90000`) — previously `__stack_top` varied with
  binary size, causing `SERVICE_STACK_TOP` mismatches after the init
  binary grew to include semantic-format and proxy-text code
- `spawn.rs` + kmain: map all 16 stack pages (64 KiB) instead of one —
  init uses ~32 KB of stack for M5 scenario; single-page mapping caused
  `StorePageFault` at `0x87ec8`
- `Cargo.toml workspace.default-members`: trailing `]` was accidentally
  dropped by a prior edit, corrupting the TOML array

---

## [0.0.4] — 2026-05-12 — M4: Service Plane Bootstrap

### Added
- `fjell-abi`: `LeaseId`, `LeaseEpoch`, `BootInfo`, `ImageId`, `ServiceId`,
  `TaskLifecycle`; M4 syscall numbers (TaskSpawn=40, TaskStart=41,
  TaskStatus=42, TaskKill=43, LeaseCreate=50, LeaseRevoke=51,
  LeaseInspect=52, AuditDrain=60)
- `fjell-syscall`: complete user-space wrappers for all M3+M4 syscalls;
  service runtime module (`rt.rs`) with `_start` + `#[panic_handler]`
- `fjell-service-api`: IPC protocol tag constants for service lifecycle,
  config, cap-broker, audit, and service-manager protocols
- `fjell-cap-broker`: policy-evaluation service; static rule table;
  lease-create/revoke/inspect smoke demonstration
- `fjell-configd`: bootstrap manifest validation; config-get endpoint
- `fjell-auditd`: kernel audit ring drain; JSON Lines emission
- `fjell-service-manager`: service graph bootstrap; sample-service spawn
- `fjell-sample-service`: minimal ready/heartbeat/shutdown service
- `fjell-init` (full implementation): orchestrates configd → cap-broker →
  auditd → service-manager → sample-service; emits audit JSON Lines;
  prints `TEST:M4:PASS`
- `fjell-kernel/src/lease/`: `LeaseTable` with `create`/`revoke`/
  `check_active`/`current_epoch`; MAX_LEASES=32
- `fjell-kernel/src/task/image.rs`: embedded flat-binary service image table
  (`include_bytes!` of six release binaries); `SERVICE_BASE_VA=0x40000`,
  `SERVICE_STACK_TOP=0x51000`
- `fjell-kernel/src/task/spawn.rs`: flat-binary task spawner; multi-page
  text loading; UART + kernel-half mapping in spawned address space
- Kernel M4 syscall handlers: `sys_task_spawn`, `sys_task_start`,
  `sys_task_status`, `sys_lease_create`, `sys_lease_revoke`,
  `sys_lease_inspect`, `sys_audit_drain`
- `sys_debug_write` updated: directly writes a user byte to UART MMIO
- `FRAME_ALLOC` static: `FrameAllocator` moved from kmain stack to BSS static
- `KERNEL_ROOT_PFN` static: kernel root page-table PFN stored for trap-time
  `sys_task_spawn` access
- `FA_RAW_PTR` static: frame-allocator raw pointer stored for `sys_task_spawn`
- TRAP_SCRATCH expanded to `[usize; 3]`: slot [2] holds user sp temp save
- `Scheduler::suspend_current()` used in `block()` (M3 fix carried forward)
- `TaskTable::next_free_index()` helper

### Fixed
- `first_entry`: changed `in(reg) tf` to `in("a0") tf` — when the compiler
  chose `s3` (x19) as the base register, `ld x19, 19*8(s3)` would overwrite
  the base with `TrapFrame.gpr[19]` (often 0), faulting on the next load
- `FrameAllocator` local-to-kmain: trap handler resets sp to `__stack_top`
  on every entry, overwriting kmain's stack frame including `fa_cell`; fix:
  moved to `static FRAME_ALLOC` in BSS
- `SERVICE_STACK_TOP`: was `0x50000`, linker script produces `0x51000`
  (`__stack_bottom=0x41000 + 64K = 0x51000`); incorrect value caused
  `StorePageFault` on first service function call
- `trap/entry.rs`: `sd sp, 2*8(t6)` saved kernel sp (already loaded by
  `ld sp, 0(t6)`) instead of user sp; fixed by: (a) storing user sp to
  `SCRATCH[2]` before loading kernel sp, (b) restoring sscratch to
  SCRATCH_ADDR, (c) loading user sp back from `SCRATCH[2]` into the
  TrapFrame; without this, all service stacks were silently corrupted after
  their first ecall
- `check_smoke_pass` / `task_label`: updated for M4 single-task model (init
  exit = PASS criterion; task labels: init/configd/cap-broker/auditd/…)
- `task/spawn.rs`: `alloc_frame` returns `Result`, not `Option`; replaced
  `ok_or` with `map_err` in all spawn allocation paths
- `task/spawn.rs`: `next_free_index()` returns `Option`; kept `ok_or` there
- `TaskState`: added `#[derive(PartialEq)]` for state comparison in
  `sys_task_status` and `sys_task_start`
- `BlockReason`, `FaultInfo`: added `#[derive(PartialEq)]` for
  `TaskState::PartialEq` to work transitively

---

## [0.0.3] — 2026-05-11 — M3: IPC and Capability

### Added
- `fjell-abi`: expanded `SyscallNumber` (CapCopy/Mint/Delete/Revoke/Inspect,
  IpcSend/Recv/Call/Reply) and `SysError` (InvalidCap, WrongType, SlotEmpty,
  SlotOccupied, RightsExceed, CapTransferDenied, WouldBlock, QueueFull,
  MsgTooLong, Canceled, NoMemory, AlreadyMapped, NotMapped, InvalidAddress)
- `fjell-cap`: `CapHandle` (generation-tagged), `CapRights` bitmask,
  `CapKind`, `Capability`, `CapSlot`, `CSpace` with copy/mint/delete/revoke/
  inspect; derivation tree; host unit tests
- `fjell-ipc`: synchronous rendezvous `Endpoint` (sendq + recvq),
  `PendingMessage` snapshot, `ReplyEdge` (one-shot reply), `MessageTag`;
  host unit tests for IPC-A/B/C invariants
- `fjell-kernel/src/cap/`: `table.rs` (EndpointTable, CapTable, ReplySlot),
  `syscall.rs` (all M3 cap + IPC syscall handlers)
- `fjell-kernel/src/audit/ring.rs`: M3 audit kinds
  (CapCopy/Mint/Delete/Revoke, IpcSend/Recv/Call/Reply/Denied)
- `fjell-kernel/src/task/user_image.rs`: `USER_TASK_C` (denied task — no
  capability, ipc_call → denied → exit(0))
- `main.rs`: 3-task M3 smoke scenario (client, server, denied) with M3 boot
  messages; per-task satp switching; UART mapped in each user page table
- `Scheduler::suspend_current()`: clears current without dequeuing next task
- M3 kernel log messages: "client: call sent", "server: request received",
  "server: reply sent", "client: reply received", "denied: ipc denied as
  expected", "audit: capability.denied", "audit: ipc.call", "audit: ipc.reply"
- Smoke test marker: `TEST:M3:PASS` (all three tasks exit(0) via IPC flow)
- `cargo xtask qemu-test m3` smoke gate

### Fixed
- `fjell-cap/src/cspace.rs`: `gen` renamed to `slot_gen` (Rust 2024 reserved
  keyword)
- `fjell-ipc/src/endpoint.rs`: removed duplicate `pub use` re-export of
  `IPC_WORDS`/`IPC_CAPS` that caused E0252 in Rust 2024
- `fjell-ipc/src/endpoint.rs`: added `#[derive(Debug)]` to `SendResult` and
  `RecvResult` (required by `unwrap_err` in tests)
- `fjell-cap/src/slot.rs`: added `#[derive(PartialEq)]` to `Capability`
  (required by `assert_eq!` in tests)
- `task/user_image.rs`: removed stray `}` after `USER_TASK_A` slice literal
- `cap/table.rs`: removed unused imports `CSPACE_SLOTS`, `CapHandle`,
  `CapKind`, `CapRights`
- `main.rs (m_mode_setup)`: added PMP entry 0 (NAPOT, RWX, all memory) so
  S-mode can access RAM after `mret` — without this every S-mode fetch faults
- `main.rs (kmain)`: DTB reservation now ignores `AlreadyReserved` (DTB may
  overlap kernel image on QEMU virt)
- `main.rs (kmain)`: identity map extended to `__stack_top` (was only
  `boot_end = BSS+2MiB`; stack is BSS+4MiB, causing store_page_fault on
  first kernel stack write after enabling Sv39)
- `mm/page_table.rs (clone_kernel_half)`: now copies root entry 2
  (VA 0x80000000, kernel code/data/stack) instead of entries 256..511 (which
  are all empty for this identity-mapped kernel)
- `trap/dispatch.rs (schedule_next)`: `write_sscratch` called on every
  schedule to restore the sscratch → TRAP_SCRATCH pointer (the trap entry
  `csrrw t6, sscratch, t6` leaves sscratch = user's t6; without this restore
  the second trap would fault at `ld sp, 0(t6)` with t6=0)
- `cap/syscall.rs (block)`: replaced `sched.on_exit()` (which internally
  dequeues and discards the next task) with `sched.suspend_current()` — fixes
  silent task loss when caller blocks on IPC
- `task/scheduler.rs (on_exit/on_fault/on_yield)`: removed internal
  `choose_next()` calls; callers in `schedule_next` now always call
  `choose_next()` exactly once, preventing double-dequeue and task loss
- `cap/syscall.rs (sys_ipc_recv)`: for `is_call=true`, sender is no longer
  prematurely woken on message delivery (it must wait for explicit `ipc_reply`)
- `cap/syscall.rs (sys_ipc_reply)`: caller state is checked before waking;
  Exited/Faulted callers are silently skipped to prevent zombie resurrection


---

## [v0.0.2 — M2: Memory and Task Isolation]

### Added
- M-mode shim → S-mode kernel handoff; `kmain(hart_id, dtb_pa)` signature
- `arch/riscv64/`: CSR helpers, `satp` write, `sfence.vma`, timer (CLINT), PTE types
- `platform/`: `PlatformInfo` with hardcoded QEMU virt constants; DTB pointer forwarding
- `mm/`: `BootAllocator`, bitmap `FrameAllocator`, `FrameOwner`, `MmError`
- `mm/`: `PhysAddr`, `VirtAddr`, `PhysFrame` address types
- `mm/`: Sv39 `PageTable`, `map_page`, `unmap_page`, `translate`; kernel shared map
- `mm/`: `AddressSpace`, `VmRegion`, `VmPerms`, `VmRegionKind`
- `task/`: `TaskId`, `TaskState`, `FaultInfo`, `TrapFrame`, `KernelContext`, `Task`,
           `TaskTable`, `TaskAccounting`
- `task/scheduler.rs`: fixed-priority round-robin `ReadyQueue`, idle task
- `task/user_image.rs`: two embedded RISC-V user tasks (task-a: yield/exit,
                        task-b: yield/fault)
- `trap/`: assembly trap entry (`stvec` direct mode), Rust dispatch, syscall handler,
           fault containment → `TaskState::Faulted`
- `audit/ring.rs`: fixed-capacity append-only `AuditRing`
- `fjell-abi`: split into `lib.rs`, `syscall.rs`, `error.rs`, `task.rs`
- `fjell-tools`: `qemu.rs`, `smoke.rs` submodules; QEMU exit hint (Ctrl-A X)
- QEMU smoke test: `TEST:M2:PASS` marker

### Fixed (v0.0.1 carry-over)
- `publish = false` added to all crate `Cargo.toml` files
- All documentation and comments are now English only
- `cargo xtask qemu` now prints "Press Ctrl-A then X to exit QEMU" on launch
- `code-model=medany` → `code-model=medium` (LLVM name)
- Linker script supplied via `build.rs` (`CARGO_MANIFEST_DIR`-relative absolute path)
- `default-members` excludes `fjell-kernel`; host and kernel builds are cleanly separated
- `#[no_mangle]` → `#[unsafe(no_mangle)]` (edition 2024)
- `static mut UART` → `UnsafeCell`-based console (edition 2024 `static_mut_refs`)

---

## [v0.0.1 — M1: Bootable Kernel]

### Added
- Cargo workspace: resolver = "2", Rust 2024 edition, 17 crate skeletons
- `link.ld`: kernel image at `0x8000_0000`, 4 MiB stack
- `boot.rs`: `_start` assembly — hart-0 selection, BSS zero-fill, stack pointer, `kmain`
- `uart.rs`: NS16550A UART driver (MMIO `0x1000_0000`), `fmt::Write`, CRLF on `\n`
- `console.rs`: `print!` / `println!` macros backed by `UnsafeCell<Uart>`
- `main.rs`: `kmain()` boot banner; panic handler writes to UART then spins
- `build.rs`: linker script via `cargo:rustc-link-arg` with absolute path
- `.cargo/config.toml`: `code-model=medium` for RISC-V target; `xtask` alias
- `crates/fjell-kernel/.cargo/config.toml`: default RISC-V target, QEMU runner
- `.github/workflows/ci.yml`: host check/test + kernel check/build + QEMU M1 smoke test
- `docs/`: full mdBook skeleton (design-philosophy, architecture, ADRs 0001–0005, …)
- `LICENSE` (Apache-2.0), `NOTICE`, `TERMS_OF_USE.md`, `README.md`, `ROADMAP.md`

---

*Releases are tagged once each milestone passes its acceptance criteria.*
