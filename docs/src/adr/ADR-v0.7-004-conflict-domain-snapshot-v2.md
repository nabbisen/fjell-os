# ADR-v0.7-004 — Conflict Domain Metadata and Snapshot v2

**Status:** Accepted  
**Date:** 2026-05-19 (v0.7.0, RFC v0.7-004)  
**BREAKING-SCHEMA:** fjell-snapshot-format::SnapshotEnvelope

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** the `domain` byte, its four values, its place in the digest from schema v2, and the `ForeignAuthoritative` default for a v1 record, in `fjell-snapshot-format` (the frozen file carries the BREAKING-SCHEMA marker).
> - **Never built:** a reader that applies the default (the crate has no decoder of either version), the marking of records by `syncd`, and the enforcement of the BREAKING-SCHEMA rule by anything.
> - **Changed since:** *v1 readers on older nodes safely receive v2 snapshots* is not so: a v1 reader digests without the domain byte and cannot match a v2 digest, so it would refuse. The defaulting rule is for a v2 reader of a v1 envelope.
> - **Current:** [fleet](../architecture/fleet.md).

## Context

When two nodes exchange snapshots, some records may be authoritative on one
side but contested on the other. v1 envelopes had no mechanism to convey
this.

## Decision

Snapshot schema version bumps to **v2**. Each record gains a leading
`domain u8` field (`ConflictDomain`: LocallyConfirmed=0x01,
ForeignAuthoritative=0x02, Pending=0x03, Contested=0x04).

The `snapshot_digest` formula includes the domain byte when `schema_version
>= 2`. v2 readers MUST accept v1 envelopes by defaulting the absent domain
to `ForeignAuthoritative`.

The `BREAKING-SCHEMA` constraint requires a schema version bump in the
frozen schema file, this ADR, and a matching changelog entry.

## Consequences

- `syncd` can mark locally-confirmed records before propagating.
- v1 readers on older nodes safely receive v2 snapshots (defaulting domain).
- The breaking change is isolated to `fjell-snapshot-format`; no service ABI
  changes are required.
