# ADR-v0.6-001 — Capability/IPC/Lease Property-Test Harness

**Status:** Accepted  
**Date:** 2026-05-19 (v0.6.0, RFC v0.6-001)

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Changed since (0.57, RFC-0.57-012 D6):** `ModelState` is gone. The ten properties are asked of the shipped `CSpace`, `LeaseTable`, `require_cap` and `Endpoint`, 1000 cases each, and each has been seen to fail on a fault put into that code. The decision below, *the model validates the design, not the code*, **no longer describes the crate**.
> - **Changed since:** the committed seeds were read by nothing and are gone (0.57): the four sequences are ordinary tests in `crates/fjell-proptest/tests/regressions.rs`, and a failing run is saved by proptest's default to a `*.proptest-regressions` file beside the test. The master seed `0x46656C6C` was never wired and its comment is removed.
> - **Current:** [property tests](../assurance/property-tests.md).

## Context

v0.2 defined the capability/IPC/lease invariants but did not prove them automatically.
Manual code review is insufficient for the combinatorial space of revocation sequences.

## Decision

`fjell-proptest` implements 10 invariant properties against a pure in-process model
(`ModelState`), driven by `proptest` with 1000 random operation sequences per property.
The model is separate from the kernel runtime; it validates the *design*, not the code.
*(Replaced in 0.57: the properties run on the shipped libraries and there is no model. See the note above.)*

Discovered failures shrink to minimal sequences via proptest's built-in shrinker.
Regression seeds are committed so the harness never regresses silently.

The master seed `0x46656C6C` ("Fell") ensures reproducibility across environments.

## Consequences

- Any future change to cap/IPC/lease semantics must first update `ModelState` and pass
  all 10 properties before touching kernel code. *(0.57: there is no `ModelState`; the change is made in the library and the ten properties run on it.)*
- The harness runs in under 10 minutes, making it CI-friendly.
- Property failures are human-readable sequences, not opaque binary diffs.
