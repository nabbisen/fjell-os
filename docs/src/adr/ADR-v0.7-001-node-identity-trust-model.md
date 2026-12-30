# ADR-v0.7-001 — Node Identity and Snapshot Exchange Trust Model

**Status:** Accepted  
**Date:** 2026-05-19 (v0.7.0, RFC v0.7-001)

**Read against the tree at:** 0.57

> **As built, 0.57.** Holds: `NodeIdentity`, its digest, `NodeIdentityPolicy` and its three modes exist in `fjell-identity-format` with host tests; Fleet mode needs a roster, and the roster check is a stub. Never built: a lifecycle service (no `identityd`; `attestd` signs attestation records, not identities), the storing of an identity record, import checks (no snapshot import exists), and the identity in the measurement chain. The policy is a library: `NodeIdentityPolicy::permits` is called by nothing but its tests, so the Note's *live* means *exists and is tested*. Changed since: the Note's list of dependents is wrong, and corrected in place below. Current: [fleet](../architecture/fleet.md).

## Context

v0.6 proved the kernel invariants but all nodes were assumed to be identical.
v0.7 introduces multi-node snapshot sync; nodes must authenticate each other.

## Decision

Each node has a `NodeIdentity` (16-byte ID, 32-byte alias, Ed25519 pubkey,
platform/board digests) whose canonical SHA-256 `identity_digest` is stored
in the append-only log (`STORE_RECORD_KIND_IDENTITY = 0x0020`).

A `NodeIdentityPolicy` governs which remote nodes are accepted as snapshot
sources: `SameFamily` (same trust_profile_tag), `Fleet` (roster-pinned), or
`Open`. The default is `SameFamily`.

`identityd` manages the identity lifecycle; `attestd` signs it.

> **Note, 2026-09-12 (E-042).** The `identityd` *daemon* was removed: it was
> written against `fjell-service-api::storaged`, an orphan module no `mod`
> declaration ever included, and so had never compiled for its own target
> since the day it was written. The trust model this ADR records is
> unaffected and is live — it is implemented by `fjell-identity-format`
> (`NodeIdentity`, `NodeIdentityPolicy`, `Decision`, `identity_digest`),
> which `fjell-fleet-format`, `fjell-summaryd` and `fjell-schema` depend on
> (`fjell-fleet-sync`, `fjell-summary-format` and `fjell-fleetd` do not). What was deleted is the unbuilt daemon, not
> the design.

## Consequences

- Snapshot imports are rejected unless the source passes the local policy.
- The identity digest chains into the measurement record, making node
  substitution detectable.
- Fleet mode (roster-pinned) is reserved for v0.8 — the enum variant is
  defined but pinned_roster is not yet validated.
