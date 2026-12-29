<p align="center">
  <img src="assets/logo.png" alt="Fjell OS" width="180">
</p>

# Fjell OS

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Build](https://github.com/nabbisen/fjell-os/actions/workflows/ci.yml/badge.svg)](https://github.com/nabbisen/fjell-os/actions/workflows/ci.yml)
[![Version](https://img.shields.io/badge/version-0.56.0-blue.svg)](CHANGELOG.md)
[![crates.io](https://img.shields.io/crates/v/fjell-os.svg)](https://crates.io/crates/fjell-os)

> **Every authority is explainable. Every update is verifiable. Every failure is recoverable.**

---

## Overview

Fjell OS is a capability-based microkernel for high-assurance edge and fleet nodes.
Written in Rust 2024 edition — `forbid(unsafe_code)` except at 361 audited,
classified boundaries (`cargo run -p fjell-unsafe-audit`).

Current version: **0.56.0**.

**v1.0 is explicitly not in view** (owner decision, 2026-07-30); v0 development
continues, and functional advancement precedes any v1.0 consideration. The
`docs/src/releasing/v1-*` documents below are the standing scope statement for that
eventual work, not a claim that it is imminent.

---

## Why / When

Fjell is for operators who need to answer three questions about every node in their fleet:

- **What is running?** — The kernel measures the service images it starts. Its own image is not measured, and the node verifies no signature over either.
- **Who authorised it?** — Authority is held as capabilities the kernel checks, and what is granted and revoked is recorded. The record is on the console for one boot, and does not survive a power cycle.
- **How do I recover?** — The boot refuses a damaged store rather than overwrite it, and survives an interrupted boot-control write. A node cannot be updated yet, and the [recovery guide](docs/src/operations/recovery-guide.md) holds only what an operator can do today.

Primary archetypes: industrial gateway (A1), sensor/edge fleet node (A2), regulated field device (A3), and an operator-attended node with an assistive presentation (A4).

Not for: general-purpose servers, desktop environments, POSIX-compatible workloads.
See [v1.0 Non-Goals](docs/src/releasing/v1-non-goals.md).

Inclusion is a primary goal, stated as a goal and a mechanism (presentation is a proxy's job, not the OS core's), **not as a delivery**: one text presentation exists, and [what does not exist yet](docs/src/releasing/v1-limitations.md) is written down.

---

## Quick Start

```bash
# Build
cargo xtask build

# QEMU smoke test
cargo xtask qemu-test m8
# → TEST:M8:PASS

# Three-node QEMU demo: checks a manifest, starts three nodes, and its verify step
# fails (nothing prints the markers it waits for) -- read the tutorial first
# cargo xtask fleet-demo deploy

# Trust Report
cargo xtask trust-report --dry-run
```

---

## Design Notes

| Property | Implementation |
|----------|----------------|
| Authority model | Capability handles — no ambient authority, no `root` |
| Update integrity | Signed bundles, content-addressed, anti-rollback (RFC v0.3) |
| Trust spine | Ed25519 (RFC 8032), key rotation, replay cache (v0.11) |
| Attestation | `AttestationRecordV2` — hash chain, signed, nonce-protected |
| Fleet partition | Reconcile manifests, coordinator-required promotion (v0.13) |
| Unsafe discipline | 361 classified sites, zero missing SAFETY comments, all with a valid category tag |
| MMIO discipline | 43 sites, all classified and annotated |

---

## More Detail

**The book is published at <https://nabbisen.github.io/fjell-os/>** — every
page, including all 42 architecture decision records (32 current and 10
superseded). The links below point
into the repository; the site renders the same pages.

- [Full documentation](docs/src/SUMMARY.md)
- [v1.0 Identity and Direction](docs/src/identity/v1-direction.md)
- [v1.0 Readiness Matrix](docs/src/releasing/v1-readiness.md) — 56 DONE, 2 IN PROGRESS, 3 DEFERRED, 0 OPEN
- [v1.0 Non-Goals](docs/src/releasing/v1-non-goals.md) — 23 explicitly scoped items
- [Threat Model](docs/src/security/threat-model-v1.md) — 23 in-scope threats
- [Trust Report](releases/trust-report.txt)
- [RFC Process](rfcs/README.md) — 265 files in `done/`
- [Deployment: StarFive VisionFive 2](docs/src/deployment/starfive-visionfive2.md)
- [Fleet Demo Tutorial](docs/src/tutorials/three-node-fleet.md)
- [Performance Baseline](docs/src/perf/baseline.md)
- [MMIO Audit Report](docs/src/assurance/mmio-audit-v0.12.md)

---

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).  
