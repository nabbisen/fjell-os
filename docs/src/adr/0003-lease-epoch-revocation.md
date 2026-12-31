# ADR-0003 — Lease Epoch Revocation

**Status:** Accepted  
**Date:** 2026-05-17 (v0.1.4, RFC 045) — captures decision made in M3/M4

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** a lease carries an epoch, a capability the epoch it was issued at, revocation is one step on the lease and the dead capability fails its next use-time check, `sys_cap_drop` removes it, and blocked IPC is woken with `LeaseRevoked` when its lease is revoked.
> - **Never built:** the broker's recursive revocation over a delegation tree (`cap-broker` clears the records of one lease per request) and the notification of services that a lease was revoked (`CapDropRequested` exists nowhere).
> - **Changed since:** the epoch never wraps: at `u32::MAX` the lease is retired and its epoch stays (`fjell_abi::lease::lease_revoke`, retire-before-wrap), so no revoked capability becomes valid again by wrap-around. "Advisory at v0.1.0" is long past: revocation is enforced at the funnel. The kernel wrapper that wakes blocked IPC walks the endpoints, a bounded walk, not constant time.
> - **Replaced:** the wrapping epoch, by [ADR-0.57-001](./ADR-0.57-001-how-authority-is-given-named-and-ended.md).
> - **Current:** [capabilities and leases](../external-design/capability-lease.md).

---

## Context

Capabilities must be revocable. Without revocation, a delegated capability
persists even if the delegating service is compromised, exits, or changes
policy. The design question is: how is revocation implemented efficiently
without walking every capability table?

---

## Decision

Revocation is implemented via **lease epoch stamps**.

A `LeaseObject` carries a monotonic `epoch: u32`.
Every lease-bound capability carries a `LeaseBinding { lease_id, epoch_at_issue }`.

Revocation is O(1):

```
lease.epoch = lease.epoch.wrapping_add(1)
lease.state = LeaseState::Revoked
```

Existing capabilities are not deleted; they fail their next use-time check
when `binding.epoch_at_issue != lease.epoch`.

Recursive policy-level revocation belongs to `cap-broker`, not the kernel.
The kernel provides only the mechanism; policy walks the delegation tree.

---

## Consequences

- Revocation is non-blocking and O(1) regardless of how many capabilities
  are bound to the lease.
- Dead capabilities linger in CSpace slots until explicitly dropped
  (`sys_cap_drop`, RFC 032). This is a resource-reuse concern, not a
  safety concern.
- Services must be notified of revocation to clean up their CSpace (best-
  effort; safety does not depend on notification delivery).
- Blocked IPC must be woken/cancelled when a lease is revoked (v0.2: RFC 034).

---

## Security Boundary Impact

At v0.1.0, lease revocation is advisory: the epoch exists in the ABI type
but is not yet connected to all use sites. RFC 033 (v0.2) makes it
enforceable everywhere.

Until RFC 033 lands, a revoked capability continues to work. This is the
most important known weakness at v0.1.x (see threat model §12).

---

## Deferred Work

- Lease epoch check at every use site: v0.2, RFC 033.
- Blocked-IPC wake/cancel on revoke: v0.2, RFC 034.
- Lifecycle revoke on task exit/fault/restart: v0.2, RFC 033 §2.10.
- Per-service notification path (LeaseRevoked / CapDropRequested): v0.2,
  RFC 032 §2.7.

---

## Related RFCs

- RFC 006 (LeaseBinding in Capability, M3/M4)
- RFC 015 (Lease Validation in IPC/Cap Paths, M4)
- RFC 033, RFC 034 (v0.2 enforcement closure)
- RFC 029 (Capability/Lease Enforcement Audit, v0.1.3)
