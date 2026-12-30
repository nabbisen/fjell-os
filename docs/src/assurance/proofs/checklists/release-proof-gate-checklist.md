# Release Proof Gate Checklist

**Read against the tree at:** 0.57

Before a release that includes proof-gated targets:

```text
- [ ] cargo xtask verus-check --release-required passes.
- [ ] Rust conformance tests pass (each target's `conformance_cmd` in verification/verus/verus-targets.toml; Gate 10 runs `verus-check` only, so these run with the host tests).
- [ ] Every target is in verification/verus/verus-targets.toml and `verus-check` read it without refusing.
- [ ] No proof-gated target has undocumented drift.
- [ ] Toolchain version is pinned.
- [ ] The `ci-verus` run for the release commit is green; its run id and its `verus-markers` artifact are recorded (no release asset carries proof output).
- [ ] Demoted proof targets are documented with rationale.
```

Proof gates supplement, but do not replace:

```text
- QEMU negative tests
- host unit tests
- fuzz/property tests
- unsafe audit
- release validation drills
```
