# Fjell OS — v1.0 Release Checklist

*Governed by RFC-v0.15-003. Scope: **`v1.0.0` specifically** — bundle
signing, an offline release key, and attestation, which are deliberately
heavier than any v0 release needs. Run this exactly to produce the v1.0.0
release.*
*Every command must produce the documented output or the step is FAIL.*

*For every release before `v1.0.0`, use the
[v0 Development Release Cycle](./v0-release-cycle.md)
(RFC-v0.21.3-002) instead — this checklist does not apply there.*

---

## Pre-flight (all steps must be PASS before continuing)

```bash run-verified
# 1 — Verify clean working copy
git status --short
# Expected: empty output (no modified or untracked files)
```

```bash run-verified
# 2 — Verify toolchain
rustc --version | grep "1.100.0"
# Expected: line containing "1.100.0"
```

---

## Step 1 — Host test suite

```bash run-verified
cargo xtask host-lib-tests
# Expected: test result: ok. N passed; 0 failed  (the workspace's lib tests: the
# one definition test-all and CI also run — cargo_metadata::host_lib_test_argv)
```

---

## Step 2 — Property tests

```bash run-verified
cargo test -p fjell-proptest --release
# Expected: test result: ok.  (≥ 10 properties, 0 failed)
```

---

## Step 3a — Unsafe-audit gate

```bash run-verified
cargo run -p fjell-unsafe-audit -- --root . --check
# Expected: missing comment : 0
```

## Step 3b — Reproducible build gate

```bash run-verified
cargo xtask repro-check
# Expected: fjell-repro-check: PASS
```

## Step 3c — MMIO ordering audit gate

```bash run-verified
cargo run -p fjell-mmio-audit -- --workspace . --check
# Expected: missing annotation : 0
```

---

## Step 4 — ABI snapshot verification

```bash run-verified
cargo xtask abi-snapshot --verify
# Expected: Result : PASS
```

---

## Step 5 — Trust Report

```bash run-verified
cargo xtask trust-report
# Expected: [trust-report] written to releases/trust-report.txt
# Verify all 6 sections are non-empty:
grep "^§[1-6]\." releases/trust-report.txt
```

---

## Step 6 — Documentation build

There is no `cargo xtask docs` subcommand. Documentation is built directly
with mdBook (see `.github/workflows/ci.yml` `ci-docs` job):

```bash run-verified
cd docs && mdbook build && cd ..
# Expected: "HTML book written to .../docs/book" and exit 0
```

---

## Step 7 — v1.0 Readiness Matrix: zero OPEN cells

```bash run-verified
cargo xtask readiness-check
# Expected: the last line reads `Result   : PASS — zero OPEN cells`
```

*Corrected 2026-12-23. This step read `grep "OPEN" docs/src/releasing/v1-readiness.md`
with "Expected: empty output", which **can never be satisfied**: the matrix states its
own summary (`DONE 56 / IN PROGRESS 2 / DEFERRED 3 / OPEN 0`) and the words "Zero OPEN
cells", so the grep matches **28** of the document's own lines while the instrument that
owns the question reports **0 OPEN**. A step that cannot produce its documented output,
under a header that says a step which does not is FAIL, is the defect RFC-0.56-004 is
named for.*

---

## Step 7b — RFC Errata gate: zero OPEN errata (RFC-v0.16-004)

The register's live status is its `## Summary` table, read through the one shared
parser (`fjell_consistency_check::errata::parse_summary_rows`). The gate that owns this
question is **Gate 7** of the rehearsal:

```bash
cargo xtask release-rehearsal
# Expected: `[PASS] Gate 7  ERRATA register (0 OPEN)` reporting `0 OPEN errata`.
# ACCEPTED items are permitted but must each appear in the release notes
# limitations section — `consistency-check errata-limitations` holds that.
```

*Corrected 2026-12-23. This step read `grep -E "\| (OPEN) \|" rfcs/ERRATA.md`. Measured:
that pattern returns **0** for a row whose status reads `OPEN (blocked on the owner)`,
where reading the status column returns **1** — the exact **E-014** defect RFC-0.29-002
fixed inside Gate 7 itself, left live here. **Deliberately not tagged `run-verified`:** at
the time of this correction the register carries 3 OPEN errata, so the documented output
cannot be produced, and tagging it anyway would be precisely the assertion this checklist
is being corrected for.*

---

## Step 7c — Validation drill gate (RFC-v0.16-008)

All validation-closure drills must pass and emit their markers:

```bash run-verified
cargo test -p fjell-sig-ed25519 from_seed_matches_tv1_public sign_tv1_produces_tv1_sig
cargo test -p fjell-fleet-sync --test partition_drill -- --nocapture | grep DRILL:
cargo test -p fjell-config-sync --test runtime_trial -- --nocapture | grep DRILL:
# Expected markers:
#   DRILL:FLEET-PARTITION-RECONCILE:PASS
#   DRILL:FLEET-PARTITION-ROLLBACK-REJECTED:PASS
#   DRILL:SDK-CONFIG-SYNC-RUNTIME:PASS
#   DRILL:SDK-CONFIG-SYNC-CONVERGENCE:PASS
```

---

## Step 8 — Release bundle

```bash run-verified
cargo xtask build
# Expected: Finished release [optimized]
```

---

## Step 9 — Sign the release archive (done at the end of Step 12)

**There are no bundles to sign here.** This step used to iterate
`target/release-bundles/*.bundle`; nothing in the toolchain writes that
directory or produces a `.bundle`, so the glob matched nothing and the loop
signed nothing (E-012). The one artefact that leaves the machine is the archive
`cargo xtask package-release` writes, `fjell-os-v{version}.tar.gz` at the
repository root -- and it does not exist until Step 12, which runs after the tag
because the archive must be built from the tagged commit. **So the signature is
made at the end of Step 12** (below), and this step is only the pointer that
keeps the numbering.

---

## Step 10 — Attest the release manifest

```bash
cargo xtask trust-report --out docs/src/releasing/v1.0.0/trust-report.txt
cargo xtask sign-bundle \
    --bundle docs/src/releasing/v1.0.0/trust-report.txt \
    --key    /path/to/v1.0-release.key \
    --out    docs/src/releasing/v1.0.0/trust-report.txt.sig
```

---

## Step 11 — Tag

Tags carry no `v` prefix (Rust crate convention; owner-confirmed). The
archive filename does use a `v` prefix (`fjell-os-v1.0.0.tar.gz`) — that is
a separate, intentional convention in a different namespace and must not be
"harmonised" with the tag.

```bash
git tag -s 1.0.0 -m "Fjell OS 1.0.0"
git tag -v 1.0.0          # must say "Good signature" and exit 0 — record it in the release record, then push
git push origin 1.0.0
```

**The signature is verified here, before the push; the workflow below does not verify it.** `git tag -v` exits non-zero
on an unsigned or absent tag, and the release record's `Signature` row says what it printed.

**Pushing the tag creates the GitHub Release** (`release.yml`, RFC-0.48-003): a Release whose body is `CHANGELOG.md`'s section
for exactly this version plus a link to `releases/<version>.md`. It **refuses** unless the tag equals the workspace version at
that commit, the tagged commit is an ancestor of `main`, the section and the record exist, no Release exists yet, and CI on the
commit succeeded. It does **not** verify the signature (that is the `git tag -v` above). **Run
`cargo xtask release-preflight <version> --dry-run` before pushing**; the whole mechanism is in
[the cycle document](./v0-release-cycle.md#after-the-tag--the-github-release-is-created-by-releaseyml). A red run is *not* a failed
release.

---

## Step 12 — Package

The subcommand is `package-release`, not `release`, and it takes no
`--version` flag — the version comes from `Cargo.toml` directly. Unpacks to
a single top-level `fjell-os-v{version}/` directory (this project's
convention; see the
[v0 Development Release Cycle](./v0-release-cycle.md)
§Release archive convention — the same convention applies to `v1.0.0`).

```bash run-verified
cargo xtask package-release
# Expected: "package-release: wrote fjell-os-v1.0.0.tar.gz (<size>)"
```

### Step 12b — Sign the archive (this is Step 9's work)

```bash
# Sign the archive Step 12 just wrote, with the release key (stored offline).
# The key is encrypted: its passphrase comes from FJELL_KEY_PASSPHRASE or --passphrase.
cargo xtask sign-bundle \
    --bundle fjell-os-v1.0.0.tar.gz \
    --key    /path/to/v1.0-release.key \
    --out    fjell-os-v1.0.0.tar.gz.sig
# Expected: sign-bundle: wrote 128 bytes to fjell-os-v1.0.0.tar.gz.sig

# Verify it against the public key (`cargo xtask key show --in <key>` prints it):
cargo xtask verify-bundle-sig \
    --bundle fjell-os-v1.0.0.tar.gz \
    --sig    fjell-os-v1.0.0.tar.gz.sig \
    --pubkey <64-hex public key>
# Expected: verify-bundle-sig: PASS
```

**Then attach the archive and its signature to the Release the tag created** — the one thing the workflow cannot do, because
the signature did not exist when the tag was pushed: `gh release upload <version> fjell-os-v<version>.tar.gz
fjell-os-v<version>.tar.gz.sig`. *(**Still not run, and the earlier note here predicted otherwise.** It said this line was
*"exercised for the first time at the 0.48.0 cut"*; measured at the 0.55.0 cut, the Releases `0.48.0`-`0.54.0` each carry
**0 assets**, so the attach has never been performed at any cut — a prediction left standing for seven releases as though it
were a record. It is not run because the release key is **offline by design**, which is the property `v0-release-cycle.md`
gives as the reason the workflow must not attach a signed archive with a CI-held key: signing is therefore the owner's step
and not the cutter's. Do not read a Release with no assets as a cut that skipped something. The verification above **is**
run.)*

*Run verbatim at 0.47 against the real archive (`fjell-os-v0.46.0.tar.gz`, 5.9 MB) with a
throwaway key, because the release key is offline: `sign-bundle` printed exactly the line above and
`verify-bundle-sig` printed `PASS`. Two controls: the same signature against a wrong public key gave
`FAIL — SigVerifyFailed`, and against the archive with one byte appended gave
`FAIL — Tampered: bundle digest mismatch`.*

---

## Security advisories

The process — the one intake channel, acknowledgement, severity, disclosure and
the record format — is [the Security Advisory Process](../security/advisory-process.md).
It is not restated here: this checklist used to carry its own copy, and that
copy had drifted from the RFC it summarised, naming an intake address that
could not receive mail and a record template missing two of its fields
(E-051).

What a cut reads is in [the release cycle](./v0-release-cycle.md): the
advisory register, and a green dependency-check run.
