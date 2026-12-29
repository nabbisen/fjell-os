# ABI Stability Policy

*See also [Stability Tiers](./stability.md).*

**Read against the tree at:** 0.57

The stable surface (S1–S9, listed in RFC-v0.10-002 §2) is **to be frozen at v1.0**, which is not in view ([v1.0 Known Limitations](../releasing/v1-limitations.md)).
RFC-v0.10-002 has the full policy.

Before v1.0 the RFC requires that a breaking change carry a CHANGELOG `### Breaking` entry and an ABI snapshot update. **Only the second has a check.** No check reads the CHANGELOG for it, and `CHANGELOG.md` has no `### Breaking` heading in any release.

Gate: `cargo xtask abi-snapshot --verify`. It is run by `cargo xtask release-rehearsal` and is a line of the
[release checklist](../releasing/release-checklist.md); **neither `test-all` nor CI runs it**, so an addition to a stable crate fails it until someone
runs `--generate`.

## ABI snapshot gate — scope and limits (RFC-v0.16-005, H-03)

The `fjell-abi-snapshot` gate detects **removals and textual signature
changes** in the stable public surface. It is a **drift guard**, not a
complete Rust semantic-compatibility checker:

- It catches removed or renamed public items and changed signature text. An item's hash covers its whole declaration, and an enum's variants, a struct's
  fields and a trait's items; comments and whitespace are out, `#[repr]` and `#[non_exhaustive]` are in.
- It covers the `pub` items of eight crates (`fjell-sdk`, `fjell-syscall`, `fjell-cap`, `fjell-abi`, `fjell-service-api`, `fjell-semantic-v1`,
  `fjell-audit-format`, `fjell-bundle-format`), read from `src/lib.rs` and its immediate child modules.
- It does **not** catch semantic-only breakage with unchanged signature
  text (e.g. a generic-bound change via a blanket impl, or a type-alias
  redefinition in another module).

The scanner is line-based deliberately, to avoid a nightly-toolchain
dependency that would conflict with the reproducible-build gate. A
rustdoc-JSON-based semantic checker is a v1.x idea; it is not recorded in
`ROADMAP.md` or `v1-limitations.md`. Release wording must say "ABI drift guard," not "complete
semantic ABI proof."
