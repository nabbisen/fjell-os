# ADR-v0.7-002 — Signed Snapshot Export and Import Verification

**Status:** Accepted  
**Date:** 2026-05-19 (v0.7.0, RFC v0.7-002)

**Read against the tree at:** 0.57

> **As built, 0.57.** Holds: `SnapshotEnvelope`, its canonical digest and the six import error codes exist in `fjell-snapshot-format`. Never built: signing (`FJELL-SNAPSHOT-SIGN-V1` appears nowhere and the envelope has no signature field), import verification (nothing returns a `SnapshotImportOutcome`), replay protection (`fjell-replay-cache` has no dependent), and `snapshotd` and `syncd` as export and import: one exits at once, the other checks a fixed envelope and exits, printing lines for mechanisms it does not run. Current: [fleet](../architecture/fleet.md), [v1 limitations](../releasing/v1-limitations.md).

## Context

Snapshots were previously local-only. Exporting them across nodes requires
a signed, content-addressed envelope that resists replay and substitution.

## Decision

`SnapshotEnvelope` (schema v1/v2) wraps an ordered list of `SnapshotRecord`
values. The `snapshot_digest` is computed over the magic prefix, schema
version, source identity digest, issued tick, nonce, and all record payloads.
The signature domain-separates the digest with `"FJELL-SNAPSHOT-SIGN-V1"` to
prevent cross-protocol replay against attestation records.

`SnapshotImportOutcome` captures the result of import (Accepted / Refused)
with six typed error codes.

## Consequences

- Import verification is deterministic and testable purely in host code.
- The nonce prevents replay of old envelopes.
- `snapshotd` handles export; `syncd` handles import.
