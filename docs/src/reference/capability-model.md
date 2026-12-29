# Capability Model

**Read against the tree at:** 0.57

A capability is an unforgeable kernel-managed token that grants specific rights over a kernel object.  User space holds opaque `CapHandle`
values; the kernel resolves them to internal `Capability` structs. A `CapHandle` is 32 bits: the **slot index** in the low 16 and a **generation
counter** in the high 16. When a slot is reused its generation is bumped, so a handle to the old occupant stops resolving
(`crates/fjell-cap/src/handle.rs`). `u32::MAX` is the null handle.

## Kinds and rights

What a capability is *of* is its `CapKind`, and what it allows is a `CapRights` bit set. Both are defined once, in
`crates/fjell-cap/src/rights.rs`, and this page does not list them, so that it cannot fall behind them. A
capability of the wrong kind is refused before its rights are looked at (`WrongType`).

## Attenuation

A child capability may only have rights that are a subset of its parent's: `cap_mint` refuses anything else with `RightsExceed`
(`CSpace::mint`, invariant CAP-A).

## Operations

| Syscall | Effect |
|---|---|
| `cap_copy` | Duplicate a slot |
| `cap_mint` | Copy with attenuated rights or added badge |
| `cap_delete` | Remove this slot only; the generation is bumped and the object is not destroyed |
| `cap_revoke` | Remove all descendants; keep target |

These four are not all of them: `cap_inspect`, `cap_drop`, `cap_bind_lease` and `cap_install` are in the [Syscall Reference](../api/syscalls.md),
which also gives each one's required capability.

See [ADR-0003 — Capability-Based Security](../adr/superseded/0003-capability-security.md) for the original design rationale (superseded by RFC 045; its content now lives in [ADR-0002](../adr/0002-capability-based-ipc.md) and [ADR-0003](../adr/0003-lease-epoch-revocation.md)).
