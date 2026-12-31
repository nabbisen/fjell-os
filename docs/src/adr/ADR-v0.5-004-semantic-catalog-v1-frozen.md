# ADR-v0.5-004 — Semantic Catalog v1 Is Frozen

**Status:** Accepted  
**Date:** 2026-05-19 (v0.5.0, RFC v0.5-004)

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** `CATALOG_V1` is frozen and checked (`cargo xtask schema check`), tags are unique, the codec rejects trailing bytes and reports `UnknownTag`.
> - **Never built:** version negotiation at a handshake (`CatalogVersion` is used by no stream).
> - **Changed since:** `diagnosticsd` has no `fjell-semantic-v1` dependency, and `proxy-text` reads the `fjell-semantic-format` wire envelopes, not v1; the v1 renderer in its library is used by no service.
> - **Current:** [abdd semantic](../external-design/abdd-semantic.md).

## Context

The semantic intent stream had grown organically across v0.2–v0.4 with no
versioning contract.  Consumers (proxy-text, diagnosticsd) could not rely on
stable tag values or field counts.

## Decision

`fjell-semantic-v1` ships a frozen `CATALOG_V1` const table.  Tags cannot be
reused; new entries may only be appended in `0.5.x` patch releases to unallocated
sub-ranges.  A `v2` catalog will be a separate file when needed.

The encoder/decoder use a `"FJSI-V1"` magic prefix and a `0xFF` sentinel; unknown
trailing bytes are rejected.  Round-trip tests are generated for every catalog entry.

Version negotiation uses `CatalogVersion { major, minor }` at stream handshake.

## Consequences

- `proxy-text` and `diagnosticsd` can parse any v1 envelope without branching on
  version at every receive site.
- Adding an intent requires a documented RFC, not an ad-hoc code change.
- Readers must handle `UnknownTag` gracefully for forward compatibility.
