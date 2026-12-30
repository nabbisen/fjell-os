# Verus Setup

**Read against the tree at:** 0.57

The complete Verus installation recipe, pinned version, and background
are documented in
[`verification/verus/TOOLCHAIN.md`](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.md)
at the repository root.

## Quick reference

The kernel and all crates build without Verus; it is **not optional for a release.** Gate 10 (`release-rehearsal`) runs
`cargo xtask verus-check --release-required`, and a missing prover, or a target that is only `CONFORMANCE-ONLY`, blocks the release.
CI's `ci-verus` job runs it on every push and pull request.

### Pinned version

**This page does not carry the pinned versions.** They live in
[`verification/verus/TOOLCHAIN.lock`](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.lock),
with the install route and the upgrade procedure in
[`TOOLCHAIN.md`](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.md)
beside it — and `cargo xtask verus-check` refuses to run against anything else (`--candidate`, below, is the one exception: an upgrade re-run that certifies nothing).

CI's `verus` job reads them from the lock too: release, asset, sha256 and toolchain, with the archive's digest checked before it is unpacked
(RFC-0.57-006 D4). Nothing here or in `ci.yml` types a version.

A copy here is a second place for the same three figures to go stale, which is
what **E-109** was filed for on another page and what **E-119** was filed for on
this one: the block this paragraph replaces named a prover two pins old, a z3 two
upgrades old, and "Fjell's 1.91" long after the channel was 1.98.1.

### Install

Follow [`TOOLCHAIN.md`](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.md). The recipe that stood here
installed the same retired prover as the block above, so `verus-check` refused what it produced. It was removed on 2026-12-27.

### Run

```sh
cargo xtask verus-check --all-pilot         # all three pilot targets
cargo xtask verus-check --release-required  # all three targets since 0.57 (Gate 10)
cargo xtask verus-check capability          # one target
cargo xtask verus-check --candidate         # prover/solver upgrade re-run only: certifies nothing
```

For full details including the rationale, two-toolchain design, and
conformance-only fallback, see
[`verification/verus/TOOLCHAIN.md`](https://github.com/nabbisen/fjell-os/blob/main/verification/verus/TOOLCHAIN.md).
