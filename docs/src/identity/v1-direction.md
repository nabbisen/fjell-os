# Fjell OS — v1.0 Direction and Identity

**Read against the tree at:** 0.57

*Source of truth: [RFC 061](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/061-v1-direction-and-identity.md).
This page is the operator-readable distillation of that decision.*

---

## What Fjell is

> **Fjell OS is a verifiable, capability-based operating system for
> high-assurance edge and fleet nodes where every authority, update,
> recovery action, and runtime state must be explainable.**

"Explainable" means more than readable. It means every authority
grant, update action, and recovery step leaves a signed, typed, and
machine-readable evidence record that can be independently verified.
That is the direction, and not yet what a node does: the table under
[Permanent invariants](#permanent-invariants) says what holds today.
See [Trust Report](https://github.com/nabbisen/fjell-os/blob/main/releases/trust-report.txt) for the artefact this
produces.

Its interface is **meaning, not pixels**: services emit state, choices and
intent as a structured stream, and a separate presentation proxy renders it
(requirements §2.6, §4.5). That is the mechanism behind **inclusion**, a primary
goal alongside assurance — a goal and a mechanism, not a delivery. What a person
needing a non-visual or simplified presentation cannot do today is written down
in [what does not exist yet](../releasing/v1-limitations.md#accessibility-and-inclusion--what-does-not-exist-yet).

---

## Who Fjell is for — four archetypes

### A1: Industrial gateway

A long-lived control-network gateway in a regulated industrial setting.
Substation telemetry, factory-floor cell controller, water-treatment
bridge. Long operational lifetime; strict change control; every action
traceable to a signed authority.

### A2: Sensor / edge fleet node

A node in a fleet of 10²–10⁵ devices, often power-constrained and
intermittently connected. Environmental monitoring, asset-tracking,
distributed metering. Offline-first; fleet operator needs per-node
attested state without per-node access.

### A3: Regulated field device

A device subject to certification regimes (IEC 62304, IEC 61508, ISO
27001, IEC 62443 adjacent). Medical-adjacent controllers, safety-critical
edge instruments. The compliance auditor must be able to reconstruct any
state from recorded evidence.

### A4: Operator-attended node with an assistive presentation

The same kind of node as A1 — a control-network gateway, a cell controller —
attended by a person who reads its state, warnings and offered actions through
speech, braille or a simplified summary instead of a screen. The core, the
capabilities and the audit trail are A1's; only the presentation proxy that
consumes the node's intent stream differs. It is the archetype the founding
requirements name (§3.1, devices requiring integration with accessible external
UIs). A4 joins A1–A3 and displaces none of them. Today two presentations exist
(text, and braille cells, both on a serial console, on no display), there is no
way for the operator to answer the node through either, and a missing presentation
no longer stalls the publisher — with survivors named; see
[what does not exist yet](../releasing/v1-limitations.md#accessibility-and-inclusion--what-does-not-exist-yet).

---

## What Fjell is not

The following are explicitly **not** targeted before v1.0. See
[v1.0 Non-Goals](../releasing/v1-non-goals.md) for the full table with
rationale.

- General-purpose servers or web hosting
- A desktop or laptop *environment* — a full desktop, an application store,
  drop-in desktop-application compatibility. This does not exclude a person
  operating a node through an assistive presentation (A4): presentation is a
  proxy's job, not the OS core's
- POSIX-compatible OS
- Container orchestration substrate
- Package manager with dependency resolution
- General-purpose remote shell
- Hard real-time scheduling guarantees
- Vehicular / hard-real-time control

---

## Permanent invariants

Eight properties that cannot be weakened. Anything requiring their
removal is, by construction, not a Fjell feature.

**An invariant here is a promise about the design. It is not a statement that the code keeps it today.** The last column says
whether it does, as read against the code on 2026-12-28.

| # | Invariant | Held today? |
|---|-----------|-------------|
| I1 | Authority is by capability handle, not ambient identity | **Mostly.** Two calls need no capability and reach beyond the caller: writing to the console, and reading the address of the virtio device region |
| I2 | Every grant is traceable to a signed authority | **No.** Grants come from tables compiled into the system image. The kernel records most changes of authority, and nothing about a grant is signed |
| I3 | Every grant is bounded by a lease with explicit revocation | **Yes**, with named exceptions: `init`, which creates the leases, and one capability in each of two test programs. The `bootstrap-leases` check holds this |
| I4 | Every privileged action emits a typed semantic record | **No.** Capability, lease, message and task events are recorded. Mapping a device, DMA, binding an interrupt and rebooting are not, and neither are most refusals ([limitations](../releasing/v1-limitations.md), rows 11 and 45). No record survives a power cycle (row 37) |
| I5 | Updates are content-addressed, signed, anti-rollback-bound, and locally confirmed | **No.** A node cannot be updated (row 42) |
| I6 | Kernel code is `forbid(unsafe_code)` except behind classified, audited boundaries | **Partly.** Every unsafe site has a category and a written reason, and a release gate checks that. The kernel crate itself does not carry `forbid(unsafe_code)` |
| I7 | No code path bypasses W^X for kernel memory | **Yes, by its callers.** No mapping is both writable and executable. The mapper would not refuse one (row 46) |
| I8 | Recovery from a corrupted root of trust is bounded and auditable | **No.** No command or node can revoke or replace a trust anchor (row 43) |

---

## Networking — what is allowed

Fjell is **not** networkless. What is rejected before v1.0 is
unconstrained default-on networking for arbitrary services. What is
intended: networking via explicit capability grant with declared flows,
service manifests naming expected destinations, and authenticated
control-plane traffic. Today no node has a working network: no packet
moves ([v1.0 Known Limitations](../releasing/v1-limitations.md), row 25).

The invariant intended for v1.0: *no service routes packets without holding a
capability that names a specific network device and a specific lease.*

---

## Roadmap to v1.0 (the plan as written at v0.10; historical)

The table is the plan made at v0.10 (RFC 061 §10), which the releases did not follow. The forward plan is
[`ROADMAP.md`](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md).

| Version | Focus |
|---------|-------|
| v0.10 | Identity, ABI policy, docs, reproducibility — no new runtime features |
| v0.11 | Trust spine hardening — real Ed25519, signing, rotation, replay |
| v0.12 | First real-world deployment profile — one RISC-V target |
| v0.13 | Fleet reliability — partition, key compromise, disaster recovery |
| v0.14 | Developer ecosystem trial — first external service |
| v0.15 | v1.0 freeze candidate — threat model, non-goals, release checklist |
| v1.0  | Discipline release — no new surface |

---

## The Trust Report

Every Fjell release ships a Trust Report: a machine-generated artefact
with six sections that operationalise the "explainable" claim:

1. Capability inventory per service
2. Lease inventory
3. Measurement and bundle digest chain
4. Semantic catalog binding
5. Unsafe site inventory
6. CI evidence (test counts, gates)

See [`cargo xtask trust-report`](../dev/trust-report.md) for usage.

---

## Research track

Speculative work (formal methods, AI-agent authority, energy scheduling,
post-quantum hybrid mode) would live under `research/` (no such directory exists today) and is not mainline.
Promotion to `crates/` requires:

- An RFC in `rfcs/proposed/`.
- Demonstration against at least one of A1, A2, A3, A4.
- Passing the unsafe-audit, reproducible-build, and test-all gates.
- No relaxation of I1–I8.
