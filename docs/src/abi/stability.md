# Stability Tiers

**Read against the tree at:** 0.57

Each item in the stable surface carries one of:

- **STABLE** — covered by semver; removal requires major-version bump.
- **PROVISIONAL** — usable; signature may shift on v0.(x+1).0 boundaries.
- **DEPRECATED** — scheduled for removal; migration path documented.

*References RFC-v0.10-002 §3.*

**What the tree holds of these tiers.** `tests/abi/snapshot.json` lists items and their hashes, with no tier. The only place a tier is attached to anything is
`fjell-sdk`: its re-exports carry one in a comment, and it defines three empty marker types (`tier::Stable`, `Provisional`, `Deprecated`) that nothing reads.
Its documentation speaks of a CI semver gate that would read them; no workflow or command does. RFC-v0.10-002 §3 says the mapping from S1–S9 to tiers
is published on this page; it is not here.
