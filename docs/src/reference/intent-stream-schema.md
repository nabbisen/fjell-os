# Intent Stream Schema

**Read against the tree at:** 0.57

Defined in `crates/formats/fjell-semantic-format/src/lib.rs`.

An `IntentNode` carries `kind`, `title`, `description`, `severity`, `actions`, `consequences` and `expires_at_tick`. The same crate defines the other two node
types the stream carries, `StateNode` and `EventNode`; the [semantic catalogue](../api/semantic-catalog.md) lists the nodes services emit.

See [ADR-0005 — Semantic Stream First](../adr/0005-semantic-stream-first.md) (renumbered from ADR-0004 by RFC 045).
