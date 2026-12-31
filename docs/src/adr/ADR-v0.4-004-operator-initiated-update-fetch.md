# ADR-v0.4-004 — Operator-Initiated Remote Update Metadata Fetch

**Status:** Accepted  
**Date:** 2026-05-19 (v0.4.0, RFC v0.4-004)

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** `upgraded` has `fetch_update_index()` and calls it once, at start; nothing polls.
> - **Never built:** the gate on the anti-rollback policy (no service runs it), a policy engine that decides when to fetch (it is called unconditionally at start), HTTP parsing (the handler is a stub), and any connection, so *server-side push is structurally impossible* is vacuous. The broker's table has a row for `upgraded`; `upgraded` never asks the broker.
> - **Current:** [Known Limitations](../releasing/v1-limitations.md) (rows 25, 42).

---

## Context

`upgraded` must be able to fetch update index metadata from a remote server
to decide whether an update is available, without exposing the device to
unsolicited inbound traffic or autonomous background polling.

## Decision

`upgraded` gains a `fetch_update_index()` function that:
1. Requests an `UpdateMetadata` SXT channel from `secure-transportd`.
2. Issues `SXT_UPDATE_METADATA_FETCH` over the established channel.
3. Receives `SXT_UPDATE_METADATA_REPLY` and reads the payload.
4. Closes the channel.

All steps are initiated by `upgraded`; there is no background polling
or push from the server.  The fetch is gated by the existing anti-rollback
policy checks already wired in `upgraded`.

cap-broker grants `upgraded` only `RIGHT_SEND | RIGHT_RECV` on
`ResourceClass::SxtSession`; it cannot mint new session capabilities.

## Consequences

- The "no autonomous network" rule from ADR-0012 is preserved: fetch
  happens only when the upgrade policy engine decides to check.
- Server-side push attacks are structurally impossible; upgraded initiates
  all TCP connections.
- The SXT channel is short-lived (open → fetch → close); no persistent
  connection is maintained.
- In v0.4.0 the HTTP/1.1 request body and response parsing are stubbed;
  v0.5.0 will add strict HTTP parsing and response validation.

> **Note, 0.57 (RFC-0.57-002, E-178).** *As built, in separate sentences.* `fetch_update_index()` exists in `fjell-upgraded` and `upgraded`
> calls it once, at start, so nothing polls and nothing is pushed. It opens an `UpdateMetadata` channel with `secure-transportd`, sends
> `SXT_UPDATE_METADATA_FETCH`, and returns the channel id when the reply tag is `SXT_UPDATE_METADATA_REPLY`; on that path it does **not**
> close the channel (it sends `SXT_CLOSE` only when the second reply is wrong). `secure-transportd`'s handler for the fetch is a stub that
> replies with the channel id and no payload, so no index is read. In a boot the channel's TLS handshake does not complete (`secure-transportd: handshake failed` in the serial log; the release
> path has no real certificate verification and fails closed), so `upgraded` prints `update index fetch returned no index` and exits. The fetch is not gated by the
> anti-rollback check: no service runs it (RFC-0.57-007 Amendment 2 A5). `cap-broker`'s policy table has a row that grants
> `upgraded` only `RIGHT_SEND | RIGHT_RECV` on `SxtSession`; `upgraded` never asks the broker for it, and the broker installs nothing but an Endpoint. The text above says what was decided; nothing on a node is updated by it.
