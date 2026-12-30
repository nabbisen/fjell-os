# Leases

**Read against the tree at:** 0.57

*References RFC 033 (epoch revocation), RFC 034 (blocked IPC).*

A capability can carry a **lease binding**: a lease and the epoch it was issued at. Every use of the capability checks that the lease is still active at that epoch (`require_cap`), and a capability with no binding passes that check for ever. A binding is set once and is never moved. A copy or a mint of a bound capability carries the binding with it.

At boot `spawn()` gives each task a **boot lease** and binds every capability the task holds to it, with two exceptions, both slot 0 of a test fixture (`neg-test`, `sample-service`); a grant added to the kernel tomorrow is bound by the same pass (`bootstrap-leases`, RFC-0.48-001).

Revoking a lease advances its epoch. **Nothing walks the CSpaces:** a capability bound to the lease is not changed, and fails at its next use with `LeaseRevoked`. A task that is **blocked in IPC** on a capability bound to the lease is woken, with `LeaseRevoked`, by the revocation itself (`cancel_blocked_ipc_for_lease`, RFC 034): senders and receivers queued on an endpoint, and callers waiting for a reply.

**Who can revoke a boot lease** is a limit, and [row 12](../releasing/v1-limitations.md) records it: a boot lease is ended when its subject exits or faults and not when its owner exits (`init` exiting must not strip every service it started), the owner's ownership is what lets it revoke, and the row's reading is that in every boot that reaches M7 the owner has exited, which leaves the one holder of `LEASE_REVOKE_ANY` (`capability-topology` counts it: one site, `neg-test`).

What a revocation does not do: it withdraws authority exercised per call, and it reclaims **neither a DMA frame nor an MMIO mapping**; those are unmapped by the holder, by its death, or by the rollback of a failed map ([limitations](../releasing/v1-limitations.md), row 12).
