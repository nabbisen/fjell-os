# Release Checklist for 1.0: The Record to 0.57

**Status:** Historical — the text of the checklist for version 1.0.0 as it stood on 2026-12-31, word for word. Only the addresses of its links were changed. It is not maintained. To release 1.0.0, follow [Releasing Version 1.0.0](../releasing/release-checklist.md).

Released records cite two of its steps. *Step 9* and *Step 12b* are step 6 on the current page.

---

*Governed by RFC-v0.15-003. Scope: **`v1.0.0` specifically** — bundle
signing, an offline release key, and attestation, which are deliberately
heavier than any v0 release needs. Run this exactly to produce the v1.0.0
release.*
*Every command must produce the documented output or the step is FAIL.*
*What each step has been exercised at is [one table](#what-each-step-has-been-exercised-at); no step's prose says it.*

*For every release before `v1.0.0`, use the
[v0 Development Release Cycle](../releasing/v0-release-cycle.md)
(RFC-v0.21.3-002) instead — this checklist does not apply there.*

---

## What each step has been exercised at

A sentence in a procedure about what a cut *did* is a claim nothing reads, and it changes what the next cut does. So this document
makes none: **this table is the one place it is said.** A step's row is `never`, or the release at whose cut a record says the step was
performed as written here; either way it cites where. Running the same command inside the [v0 cycle](../releasing/v0-release-cycle.md)'s own
procedure is not this checklist's step performed. The rows are derived from the step headings below (a step added without a row turns
`cargo xtask consistency-check procedure-exercised` red), each locator is resolved offline, and **a row that names a release must cite a
heading inside that release's own record that is itself about this step** (it carries the step's id, `Step 12b …`). **No release below `1.0.0` may
be named:** this checklist is scoped to `v1.0.0`, so a cut before it did not follow this procedure and its record cannot say a step of it was
performed — the sentence above is enforced, not only written. What the check cannot do is tell that an answer is *true*: it resolves a locator
and reads a step id, not what the heading says.

| Step | Last exercised at | Locator | Note |
|---|---|---|---|
| 1 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 2 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 3a | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 3b | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 3c | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 4 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 5 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 6 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 7 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 7b | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 7c | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 8 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 9 | never | — | a pointer to Step 12b and holds no command of its own; this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 10 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 11 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 12 | never | — | this checklist is scoped to `v1.0.0`, which has not been cut; no record says this step was performed as written here |
| 12b | never | [0.55.0 record: the signature was not performed and the attach never has been](https://github.com/nabbisen/fjell-os/blob/main/releases/0.55.0.md#step-12b-was-not-performed-and-the-procedure-said-it-already-had-been); [0.47.0 record: the sign and verify commands run with a throwaway key](https://github.com/nabbisen/fjell-os/blob/main/releases/0.47.0.md#the-four-small-items) | the archive attach (`gh release upload`) and the real-key signature have never been performed at any cut: the release key is offline by design, so signing and attaching is the owner's step and not the cutter's. A Release with no assets is the expected state, not a cut that skipped something |

---

## Pre-flight (all steps must be PASS before continuing)

```bash
# 1 — Verify clean working copy
git status --short
# Expected: empty output (no modified or untracked files)
```

```bash
# 2 — Verify toolchain
rustc --version | grep "1.100.0"
# Expected: line containing "1.100.0"
```

---

## Step 1 — Host test suite

```bash
cargo xtask host-lib-tests
# Expected: test result: ok. N passed; 0 failed  (the workspace's lib tests: the
# one definition test-all and CI also run — cargo_metadata::host_lib_test_argv)
```

---

## Step 2 — Property tests

```bash
cargo test -p fjell-proptest --release
# Expected: test result: ok.  (≥ 10 properties, 0 failed)
```

---

## Step 3a — Unsafe-audit gate

```bash
cargo run -p fjell-unsafe-audit -- --root . --check
# Expected: missing comment : 0
```

## Step 3b — Reproducible build gate

```bash
cargo xtask repro-check
# Expected: fjell-repro-check: PASS
```

## Step 3c — MMIO ordering audit gate

```bash
cargo run -p fjell-mmio-audit -- --workspace . --check
# Expected: missing annotation : 0
```

---

## Step 4 — ABI snapshot verification

```bash
cargo xtask abi-snapshot --verify
# Expected: Result : PASS
```

---

## Step 5 — Trust Report

```bash
cargo xtask trust-report
# Expected: [trust-report] written to releases/trust-report.txt
# Verify all 6 sections are non-empty:
grep "^§[1-6]\." releases/trust-report.txt
```

---

## Step 6 — Documentation build

`xtask` has no `docs` subcommand. Documentation is built directly
with mdBook (see `.github/workflows/ci.yml` `ci-docs` job):

```bash
cd docs && mdbook build && cd ..
# Expected: "HTML book written to .../docs/book" and exit 0
```

---

## Step 7 — v1.0 Readiness Matrix: zero OPEN cells

```bash
cargo xtask readiness-check
# Expected: the last line reads `Result   : PASS — zero OPEN cells`
```

*Corrected 2026-12-23. This step read `grep "OPEN" docs/src/releasing/v1-readiness.md`
with "Expected: empty output", which **can never be satisfied**: the matrix states its
own summary and the words "Zero OPEN cells", so the grep matches many of the document's own
lines while the instrument that owns the question reports **0 OPEN**. A step that cannot produce its documented output,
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
fixed inside Gate 7 itself, left live here.*

---

## Step 7c — Validation drill gate (RFC-v0.16-008)

All validation-closure drills must pass and emit their markers:

```bash
cargo test -p fjell-sig-ed25519 -- from_seed_matches_tv1_public sign_tv1_produces_tv1_sig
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

```bash
cargo xtask build
# Expected: Finished `release` profile [optimized] target(s)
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
[the cycle document](../releasing/v0-release-cycle.md#after-the-tag--the-github-release-is-created-by-releaseyml). A red run is *not* a failed
release.

---

## Step 12 — Package

The subcommand is `package-release`, not `release`, and it takes no
`--version` flag — the version comes from `Cargo.toml` directly. Unpacks to
a single top-level `fjell-os-v{version}/` directory (this project's
convention; see the
[v0 Development Release Cycle](../releasing/v0-release-cycle.md)
§Release archive convention — the same convention applies to `v1.0.0`).

```bash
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
#           sign-bundle: sha256 = <64 hex: what `sha256sum fjell-os-v1.0.0.tar.gz` prints>
#           sign-bundle: key_id = <32 hex: what `cargo xtask key show --in <key>` prints as key_id>

# Verify it against the public key (`cargo xtask key show --in <key>` prints it):
cargo xtask verify-bundle-sig \
    --bundle fjell-os-v1.0.0.tar.gz \
    --sig    fjell-os-v1.0.0.tar.gz.sig \
    --pubkey <64-hex public key>
# Expected: verify-bundle-sig: PASS
#           verify-bundle-sig: sha256 = <the same 64 hex>
#           verify-bundle-sig: key_id = <the same 32 hex>
```

The signature covers the file's SHA-256 (RFC-0.57-010), and `verify-bundle-sig` refuses a signature whose key id is not the one
made from `--pubkey`. The two lines it prints let a person compare the file with `sha256sum` of the archive they hold, and the
key with the key id of the public key they trust.

**Then attach the archive and its signature to the Release the tag created** — the one thing the workflow cannot do, because
the signature did not exist when the tag was pushed: `gh release upload <version> fjell-os-v<version>.tar.gz
fjell-os-v<version>.tar.gz.sig`. *(Whether this line has ever been performed is row `12b` of [the table above](#what-each-step-has-been-exercised-at), which
cites the record that says so; this paragraph does not restate it. What is design and not history: the release key is **offline by
design** — the property [`v0-release-cycle.md`](../releasing/v0-release-cycle.md) gives as the reason the workflow must not attach a signed archive
with a CI-held key — so signing is the owner's step and not the cutter's, and a Release with no assets is not by itself a cut that skipped
something. The `verify-bundle-sig` above is a command and is run like any other.)*

*Measured with a throwaway key, because the release key is offline (which release, and the record that says so, is row `12b` of the
table, not this note): `sign-bundle` printed the three lines above, its `sha256` was what `sha256sum` printed for the file, and
`verify-bundle-sig` printed `PASS` with the same `sha256` and `key_id`. Controls: the same signature against another key's public key gave
`FAIL — the signature names key id <a>, and the public key given has key id <b>`; against the archive with one byte appended it gave
`FAIL — the file is not the one that was signed: its SHA-256 is <x>, the signature records <y>`; and a file whose schema number
says 1 gave `FAIL — schema 1 is refused: …`.*

---

## Security advisories

The process — the one intake channel, acknowledgement, severity, disclosure and
the record format — is [the Security Advisory Process](../security/advisory-process.md).
It is not restated here: this checklist used to carry its own copy, and that
copy had drifted from the RFC it summarised, naming an intake address that
could not receive mail and a record template missing two of its fields
(E-051).

What a cut reads is in [the release cycle](../releasing/v0-release-cycle.md): the
advisory register, and a green dependency-check run.
