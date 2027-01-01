# ADR-v0.6-002 — Store Recovery and Boot-Control State-Machine Model Tests

**Status:** Accepted  
**Date:** 2026-05-19 (v0.6.0, RFC v0.6-002)

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** `fjell-bootctl-model` and its six properties exist and run on every host-lib test; it is tied to the real `BootControlBlock` by `tests/refines.rs`.
> - **Replaced (0.57, RFC-0.57-012 D6):** `fjell-store-model` is gone. It used the records after a damaged one, which the design forbids (STORE-004; Errata E-209), and nothing compared it with `recovery.rs`. The properties of store recovery are now asked of `fjell_store_format::recovery::recover` itself, in `crates/fjell-proptest/tests/store_recovery.rs`.
> - **Current:** [property tests](../assurance/property-tests.md).

## Context

The append-only store (storaged) and boot-control (bootctl) have subtle state
machines that are hard to test through integration alone. In particular, crash
recovery and slot-fallback sequences interact non-trivially.

## Decision

Two model crates (`fjell-store-model`, `fjell-bootctl-model`) implement the state
machines in pure Rust with `proptest`-driven property testing. Six store properties
and six bootctl properties cover the critical invariants.
*(0.57: `fjell-store-model` was removed; see the note above.)*

Proptest found three model bugs during development (b2, b4, b6), which were fixed
before the harness was accepted. The bug-fixing process validates the harness's
effectiveness.

## Consequences

- Store recovery logic changes must be validated against `fjell-store-model` first. *(0.57: against the properties in `crates/fjell-proptest/tests/store_recovery.rs`, which run on `recover`.)*
- The `BOOT_COUNT_MAX` overflow path is exercised on every CI run.
- Model-level tests are order-independent of QEMU availability.
