# External Design — User-Space Services

**Read against the tree at:** 0.57

*Subsystem 5 of 9. Anchored to FR-SVC-001…006, NFR-REL-001/002 and
`crates/services/`.*

## 1. Responsibility

Everything that is not the kernel's ten core duties runs here: drivers, the
device manager, storage/file-system, configuration management, and the base
userland. Each service is an independent `no_std` RISC-V program in its own
address space, communicating only over kernel-mediated IPC. A fault in one
service does not halt the kernel (NFR-REL-001). *Intended:* services are individually
restartable (NFR-REL-002); *as built*, `service-manager` restarts one image, the test fixture `svc-fault`
(`RESTARTABLE` in `fjell-abi`), and no production service.

## 2. External surface

### The service plane (as built: every program under `crates/services/` and `crates/drivers/`)

*This heading used to carry a count (29), and the table beneath it matched that count while the tree held more:
five programs were missing from it, and two other figures in circulation (the kernel's prebuilt images, the
number of crates) disagreed with both. A count a person types is the thing that drifted, so none is stated
here. To count: `ls -d crates/services/*/ crates/drivers/*/ | wc -l` for programs and
`git ls-files 'crates/fjell-kernel/prebuilt/*.bin' | wc -l` for the images the kernel embeds (every program but
`summaryd` and `example-service`, which have none). The `service-table` subcheck compares the **set**: every program
directory is named by a row below and every row names a program (RFC-0.50-002 D5); it does not
read the Responsibility or Requirement columns, and nothing does.*

| Service | Responsibility | Requirement |
|---|---|---|
| `init` | First user-space task; spawns the service plane | FR-BOOT-002 |
| `cap-broker` | Installs capabilities into other tasks' CSpaces (RFC 040/056) | FR-SEC-001 |
| `configd` | *Intended:* configuration daemon: load, validate, apply, record. **As built:** validates a manifest compiled into it (a Rust constant naming a few services) and answers `CONFIG_GET` with its length; it loads, applies and records nothing | FR-SVC-005 |
| `auditd` | Audit event collection and rendering to the console — **not persistence**: it holds no `storaged` capability and has no write path, so no record survives a power cycle (**E-156**) | FR-AUD-* |
| `service-manager` | Reports a required service's health to `bootctl`; destroys a faulted task and restarts it if its image is on `RESTARTABLE` (today `svc-fault` only); relays readiness for four services (RFC 058) | NFR-REL-002 |
| `devmgr` | *Intended:* device discovery, capability assignment, driver startup. **As built:** lists the devices a built-in QEMU board profile declares and exits; it reads no profile, checks nothing, discovers no device, assigns no capability and starts no driver (`init` starts the drivers; the kernel grants the capabilities); it used to print `profiles verified` after a comparison that could not fail (**E-197**) | FR-SVC-002 |
| `driver-virtio-blk` | **A registration stub that says it does nothing yet and exits**: it holds no MMIO capability, and `storaged` drives the block device | FR-SVC-001 |
| `driver-virtio-net` | Discovery only: scans the eight virtio-mmio transports through one `MMIO_MAP` capability, reports whether a `DeviceID=1` device is present — or that it could not scan — and exits. It does **not** drive the device: no DMA, no interrupt, no virtqueue (RFC-0.45-001) | FR-SVC-001 |
| `driver-uart` | UART RX driver: binds UART0's interrupt, reads one byte per interrupt and delivers it by IPC to `init` (no shell, no echo) | RFC-0.25-001 |
| `storaged` | virtio-blk I/O / storage service | FR-SVC-003 |
| `bootctl` | Boot-control (A/B slot management) | FR-BOOT-003 |
| `upgraded` | **Stages nothing**: asks `secure-transportd` for the update index, says whether it got one, and exits; it runs no anti-rollback rule and holds no record (**E-178**) | FR-BOOT-003, not met |
| `verifyd` | **Verifies nothing**: builds a development keyring that nothing reads, says so, and answers every request `REFUSED`; its one request, `VERIFY`, refused every signature and was removed in 0.57 (**E-191**) | FR-BOOT-001, not met |
| `rootfsd` | **An image that says it does nothing yet and calls `sys_exit(0)`**; there is no rootfs namespace | FR-SVC-003 |
| `snapshotd` | State snapshots — **an image that says it does nothing yet and calls `sys_exit(0)`** and takes none (**E-156**) | FR-SVC-004 |
| `measuredd` | Measurement chain | FR-BOOT-001 |
| `attestd` | Local attestation | NFR-SEC-004 |
| `recoveryd` | Answers every request with an error naming what is not available; it recovers nothing | FR-SEC-004 |
| `powerd` | **Prints one line (that it does nothing yet) and exits**; no telemetry | FR-KRN-006, NFR-GRN-* |
| `netd` | **Prints that it does nothing yet and exits**: it makes no session table, signals no readiness and routes nothing (it used to print `session table initialised` and `netd ready`, **E-197**) | FR-SVC-001 |
| `secure-transportd` | Authenticated control-plane channel — **present but non-functional**: in a release build its handshake is an **unimplemented stub that returns `HandshakeFailed` unconditionally** (`perform_tls_handshake`, commented *"for now fails closed"*), so it fails on every boot **whatever capabilities it holds**. Two further gaps sit behind it, each independent: its `CAP_SESSION` is never delivered (**E-123**), and the implementation plan's first step reads a `sys_net_recv` that **does not exist** in the ABI, the dispatch table or the wrapper (**E-122**) | FR-SEM-004 |
| `syncd` | **Prints that it does nothing yet and exits**; it syncs nothing, and has no import endpoint, replay cache, merge rule or signature check (it used to print that each was ready or verified, **E-197**); the format library's own checks are host tests | (fleet, Could-tier) |
| `diagnosticsd` | Diagnostic bundle builder | FR-AUD-002 |
| `semantic-stream` | Semantic/Intent stream service | FR-SEM-001 |
| `proxy-text` | Text Presentation Proxy (sample) | FR-SEM-002 |
| `proxy-braille` | Braille Presentation Proxy: the second presentation of the same stream, as uncontracted braille patterns on the console (no braille display is driven, E-004) | RFC-0.34-001 |
| `fleetd` | On a console byte asks `diagnosticsd` for a bundle and reports it; the roster, policy, rollout and action rules are `fjell-fleet-format`'s, run by that crate's host tests and by no service | (fleet, Could-tier) |
| `summaryd` | **Prints that it does nothing yet and exits**; it builds no summary and exports nothing (it used to build two summaries of invented values and print that it had *emitted* and *would persist* them, **E-197**). No prebuilt image: the kernel does not embed it, and `init` never starts it | RFC v0.7-003 |
| `sample-service` | SDK reference service | FR-DEV-001 |
| `example-service` | The service the SDK's guide shows: the guide includes its files, and `cargo xtask sdk-examples` builds it for RISC-V (no prebuilt image: the kernel does not embed it) | FR-DEV-001 |
| `svc-fault`, `svc-timeout`, `svc-presentation-fault`, `svc-presentation-liar`, `neg-test` | Negative-test helpers (the two `svc-presentation-*` are test-only presentations: one that faults mid-run, one that claims rights it does not hold) | (testing) |

## 3. Requirements coverage

| Requirement | Design response | As-built evidence |
|---|---|---|
| FR-SVC-001 User-space drivers | Drivers are sandboxed user programs; restartable in isolation | `driver-uart` and `driver-virtio-net` run as user programs in their own address spaces; `driver-virtio-blk` is a stub. No driver is restartable: `RESTARTABLE` holds `svc-fault` only |
| FR-SVC-002 Device manager | Discovery + cap assignment + driver startup + fault detect | **Not met.** `devmgr` prints a board profile and does none of the four |
| FR-SVC-003 File-system service | Read-only system, append-only state, config, audit regions | **Partly met.** `storaged` writes the boot-control sectors and the store superblocks and first record only (`WRITE_POLICY`); `rootfsd` is a stub; no config or audit region is written |
| FR-SVC-004 Append-only state store | Tamper-evident, ordered, exportable | **The state store's superblocks and first record only** — `storaged` plus `fjell-store-format`'s recovery policy, which the boot now reads before it writes (RFC-0.54-001), with a CRC32 per record: that detects damage and is not tamper evidence. Nothing is appended to a store that exists and nothing exports it. `snapshotd` is a stub and the append-only **audit** store is defined and unwritten (**E-156**) |
| FR-SVC-005 Config management | TOML load, schema validate, diff, pre-apply validate, history, rollback | **Not built.** `configd` is described above; `fjell-config-format` holds no types and no program links it |
| FR-SVC-006 Single-binary base userland | Statically-linked minimal-dependency service binaries | each service is one flat binary |
| NFR-REL-001 Fault isolation | Driver/service fault is contained to that address space | per-service address space |
| NFR-REL-002 Restartability | `service-manager` restarts `svc-fault`, the one image on the restart manifest; **no other service is restarted** | RFC 058 lifecycle, `RESTARTABLE` |

## 4. Service bootstrap contract (external)

A service is named in an image id, the endpoint's allocation, the image, the spawn, the build list and `init`'s spawn, and says that it is
ready by sending `SERVICE_READY` to `service-manager`, which passes it on to `init` for four services only: [Writing a service](../sdk/writing-a-service.md) §3 lists each place.
`static mut` is forbidden in services: an image is mapped read-and-execute only, so a write to a static faults — services use loop-local stack
variables.

## 5. As-built scope limits & gaps

- **The v0.4 network plane still moves no packet** (**E-122**), though its first
  step landed in **0.45.0**. A test environment now presents a network device: the
  `net` profile attaches `-netdev user,restrict=on -device virtio-net-device` and
  `net-absent` attaches none, each profile's committed `qemu-command.txt` being the
  evidence, and `driver-virtio-net` **reads the virtio-mmio range and reports what it
  found** — never claiming an absence it did not verify. **What is still missing is
  everything above discovery:** nothing sends or receives a packet, `sys_net_recv`
  exists nowhere, `netd` exits before its event loop, `secure-transportd`'s release
  handshake fails by construction, and the virtqueue logic in
  `fjell-driver-virtio-net`'s library is **not linked into the image**. The owner has
  ruled the plane in view; it is a milestone, and 0.45.0 did the first step — the
  environment and honest discovery — not the driver.
  *(Corrected 2026-11-18 at the 0.45.0 cut, by exit criterion 8: this bullet said no
  test environment had ever presented a network device and that the harness attaches
  only `virtio-blk-device`. RFC-0.45-001 made both false.)*
- **Some services are smoke-test stubs** at v1.0 (`netd` and others signal ready
  and exit by design). This is documented in
  `docs/src/releasing/v1-limitations.md`. **`driver-virtio-net` is no longer among
  them** since 0.45.0: it exits immediately, but it does so having mapped and read
  eight transports and reported a measured result.
- **Base userland commands (FR-SVC-006) do not exist.** The requirement lists list/read/
  write/etc. as a single-binary userland. There is no shell and no command: `driver-uart`
  delivers bytes to `init`, which uses them as test triggers. The SDK's example service shows a service
  pattern, not a command.
- **The `svc` profile gates nine markers**, including the READY that is accepted and the unauthorized READY
  that is rejected (RFC-0.28-001).

## 6. Related subsystems

Services depend on [Capability & Lease](./capability-lease.md) for their
authority, [IPC](./ipc.md) for communication, and emit into
[Audit & Observability](./audit-observability.md) and
[ABDD / Semantic Streams](./abdd-semantic.md).
