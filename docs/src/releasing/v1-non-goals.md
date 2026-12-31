# Non-Goals

**Status:** Normative — governed by RFC-v0.15-005, and changed only by an identity-level RFC.

**Read against the tree at:** 0.57

What Fjell will not do in version 1.0, and why. **A thing that is missing and is not on this page is missing by accident or by schedule**, and is found in
[Known Limitations](./v1-limitations.md) instead.

---

## N1 — POSIX compatibility surface

**Fjell does not provide:** `read(2)`, `write(2)`, `open(2)`, `fork(2)`, file descriptors, signals, process groups, ttys, or any POSIX-compatible runtime.

**Why rejected:** POSIX descriptors are ambient authority. Shipping a POSIX shim defeats invariant I1 (authority by capability handle, not ambient identity).

**Why tempting:** Enormous existing software ecosystem; would broaden applicability immediately.

**Operator alternative:** Run POSIX software on Linux or BSD on adjacent hardware. Fjell is for new services, not ported ones.

**Reconsideration:** A research-track RFC could explore a "POSIX-shaped service" that translates descriptor operations into capability-bearing IPC while preserving I1. Not scheduled.

---

## N2 — Default-on networking for arbitrary services

**Fjell does not provide:** Any service can read/write the network without explicit capability grant.

**What Fjell does provide:** nothing yet: no node has a working network (row 25 of [Known Limitations](./v1-limitations.md#row-25)). When one does, access will be by explicit capability grant.

**Why rejected:** Unconstrained network access violates I1.

---

## N3 — Desktop GUI or web browser hosting

**Fjell does not provide:** Any windowing system, GPU driver, or browser runtime.

**Why rejected:** Fjell targets nodes whose interface is *meaning* rather than pixels — headless industrial and fleet nodes (A1/A2/A3) **and** nodes operated through an assistive presentation (A4). A GUI stack in the core would dwarf the kernel surface, and would make presentation the OS's job instead of a proxy's.

**What N3 does not exclude:** a person. It rejects hosting a windowing system, a GPU driver or a browser runtime; it says nothing against operating a node through speech, braille or a simplified presentation, which is what keeping rendering out of the core is *for*. *(RFC-0.33-002 D4. This rationale used to read "Fjell targets headless edge/fleet nodes (A1/A2/A3)", which narrowed the target set below the founding requirements' §3.1 without saying so. What N3 rejects is unchanged.)*

---

## N4 — Package manager with dependency resolution

**Fjell does not provide:** Recursive dependency resolution, version constraint solving, or a dependency graph.

**What Fjell does provide:** No registry of any kind. The file-based one (RFC-v0.14-004) copied a file into a folder and checked nothing, and was removed (RFC-0.57-010 D5); a registry comes back with the update path in the forward plan.

**Why rejected:** Dependency resolution introduces ambient transitive authority. Each Fjell bundle is self-contained by design.

---

## N5 — General-purpose remote shell

**Fjell does not provide:** SSH, rsh, or any shell-level remote access.

**Why rejected:** A shell bypasses the capability system. No operator interaction channel to a node exists yet: a node cannot be updated (row 42 of [Known Limitations](./v1-limitations.md#row-42)) and has no network (row 25). The design intent is signed bundles and fleet management commands.

---

## N6 — Container orchestration substrate

**Fjell does not provide:** Kubernetes-compatible APIs, pod scheduling, or container runtime.

**Why rejected:** Container orchestration assumes ambient POSIX. Incompatible with I1.

---

## N7 — Hard real-time scheduling guarantees

**Fjell does not provide:** Deterministic response-time bounds, RTOS-class scheduling, or certified preemption latency.

**Why rejected:** Requires a fundamentally different scheduler design. Fjell's scheduler is cooperative and is unsuitable for hard-RT without significant rearchitecture.

**What N7 does not exclude:** a limit on how long one service can hold the processor. RFC 037 requires one, and today nothing enforces it: a service that never gives the processor back stops the node (row 52 of [Known Limitations](./v1-limitations.md#row-52)). That is a defect and not a non-goal.

---

## N8 — Multi-fleet federation

**Fjell does not provide:** Cross-organisation trust anchor exchange, inter-fleet authority delegation, or federated update distribution.

**Why rejected:** The v1.0 threat model is bounded to a single fleet. Federation introduces cross-org trust policy with no current operational consumer.

**Reconsideration:** Requires an identity-level RFC analogous to RFC 061 but for federation, plus a new threat model.

---

## N9 — Automatic leader election / coordinator failover

**Fjell does not provide:** Automatic promotion of a surviving member to coordinator when the current coordinator is unavailable.

**What Fjell has:** a `CoordinatorPromotion` record type in the host library `fjell-fleet-sync` (RFC-v0.13-005 §4). No command creates, signs or verifies one, and no node service links that crate (see [Fleet](../architecture/fleet.md)).

**Why rejected:** Automatic leader election requires distributed consensus (Raft/Paxos). Deferred to v1.x research. The v1.0 invariant: a fleet without a reachable coordinator is visibly so and refuses to fabricate authority.

---

## N10 — WASM workload hosting

**Fjell does not provide:** A WebAssembly runtime or WASM-based sandbox.

**Why rejected:** WASM hosting is a speculative feature without a current A1/A2/A3 use case. Adds substantial surface.

---

## N11 — Heterogeneous accelerator support (GPU/NPU/DSP)

**Fjell does not provide:** GPU compute, ML accelerator, or DSP driver frameworks.

**Why rejected:** Accelerators have complex, vendor-specific MMUs and driver models incompatible with the current MMIO ownership model.

---

## N12 — Multi-language SDK bindings

**Fjell does not provide:** C, C++, Python, or other language SDKs.

**Why rejected:** Rust only for v1.0. Multi-language FFI complicates the capability safety guarantees.

---

## N13 — Public service marketplace

**Fjell does not provide:** A hosted registry, discovery service, or monetisation platform for third-party bundles.

**Why rejected:** A public marketplace changes trust boundaries. (There is no registry, hosted or local, in v1.)

---

## N14 — AI agent autonomous authority

**Fjell does not provide:** Any mechanism for an AI agent to acquire, delegate, or exercise capabilities autonomously outside the normal capability-grant path.

**Why rejected:** Autonomous authority acquisition directly violates I1 and I2. AI agents may exist as Fjell services within the capability model; autonomous authority does not follow.

---

## N15 — Live service code patching

**Fjell does not provide:** Hot-patching, dynamic reloading, or any mechanism to modify a running service's code without a full bundle lifecycle.

**Why rejected:** Live patching would bypass the measurement of the service images (row 14 of [Known Limitations](./v1-limitations.md#row-14)) and the update-rollback defence (T8). No update path exists on a node today (row 42).

---

## N16 — Cryptographic algorithm hot-swap

**Fjell does not provide:** Runtime algorithm negotiation or in-flight cipher suite migration.

**Why rejected:** The release-signing algorithm (Ed25519) is fixed at v1.0; a node signs its attestation with a development stand-in (a keyed digest whose key is in the source, not a public-key signature), and no service on a node checks an Ed25519 signature. A post-quantum hybrid mode requires a new RFC and a coordinated fleet migration.

---

## N17 — Distributed consensus across nodes

**Fjell does not provide:** Raft, Paxos, or any replicated state machine.

**Why rejected:** Distributed consensus requires a different failure model than Fjell's current single-coordinator topology. Deferred to post-v1.0 research.

---

## N18 — ARM64 as a supported platform

**Fjell does not provide:** An ARM64 build target, board profile, or deployment guide at v1.0.

**Note:** A second platform is an explicit v1.x milestone. The architecture trait (`fjell-arch`) is written with ARM64 in mind, `fjell-arch-arm64` is compile-checked in CI, and the kernel uses neither yet. The `platform/` tree holds one board profile, for RISC-V (`starfive-visionfive2`), and none for ARM64.

---

## N19 — LTS branch and long-term support policy

**Fjell does not provide:** An LTS branch, guaranteed backport policy, or EOL schedule.

**Why rejected:** v1.0 is the first stable release. LTS policy requires operational experience with the release cadence. Deferred post-v1.0.

---

## N20 — Self-healing without operator approval

**Fjell does not provide:** Automatic recovery that changes authority (key rotation, coordinator promotion, policy changes) without operator confirmation.

**Why rejected:** Every authority change must be explainable and attributed. Automatic authority changes, however bounded, undermine that claim.

**What Fjell does provide:** Automatic retry of bounded, non-authority-changing operations: `service-manager` can restart a required service, within a fixed budget. Today it watches one service, and that one exists only for the test (row 56 of [Known Limitations](./v1-limitations.md#row-56)).

---

## N21 — Kernel-mediated IPC for the SDK reference service

**Fjell does not provide (validated):** Proof that `fjell-config-sync`
operates over live kernel-mediated IPC. The v0.16 runtime trial
(RFC-v0.16-007) exercises the service's handler logic and state machine
directly, not transport over the kernel switchboard.

**Why:** transport-level validation in QEMU is v1.x work. The SDK
*surface* is proven runtime-sufficient; the *delivery path* is not yet
exercised.

---

## N22 — Multi-VM / wire-level fleet validation

**Fjell does not provide (validated):** Multi-VM fleet partition testing.
The v0.16 partition drill (RFC-v0.16-002) is host-simulated and exercises
the real reconcile runtime path end-to-end, but not wire-level heartbeat
transport across separate VMs.

**Why:** the reconcile *logic* is validated; the *network substrate* is
deferred to v1.x.

---

## N23 — Byte-level key-erasure guarantee

**Fjell does not provide (verified):** A byte-level `ZeroizeOnDrop`
guarantee on in-memory signing-key material. Keys are now encrypted at
rest (RFC-v0.16-006), but the in-memory erase-on-drop path is not
independently verified.

**Why:** verifying memory state after drop requires tooling beyond v1.0
scope. Listed so no reader assumes it is done.

---

*Adversarial review attested at `docs/src/security/adversarial-review-v0.16.md`
(closes errata E-007, E-009).*
