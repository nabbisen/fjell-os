# Verus Toolchain

Verus is **not** a Fjell build dependency. The kernel and all crates build
and test with the stable toolchain in `rust-toolchain.toml`. Verus is an
*optional* proof checker for the pilot targets in `verus-targets.toml`.

## Pinned version

```
verus:     release/0.2026.11.02.8bf68ee   (AUR package `verus-bin`)
toolchain: 1.99.1-x86_64-unknown-linux-gnu (rustup; required by the Verus binary)
z3:        4.16.0                           (bundled with the Verus package; checked by `verus-check`)
asset:     verus-0.2026.11.02.8bf68ee-x86-linux.zip   (the Linux download of the release; CI installs it)
sha256:    f3a0119292df8855e4435da8130bee1873b0e6a60c306accf81a08ea687bba3c   (of that file, checked before it is unpacked)
```

**This block repeats `TOOLCHAIN.lock`, which is the pin**; CI's `verus` job reads the release, asset, toolchain and sha256 from the lock and
types none of them (RFC-0.57-006 D4). A change to `release` moves `asset` and `sha256` in the same commit, the digest computed from the
downloaded file. The solver inside the download was measured, not assumed: unpacked, its `z3 --version` prints `4.16.0`.

Updated 2026-07-30 (v0.21.3): upgraded from the hand-unpacked release asset
`release/0.2026.05.24.ecee80a` / rustup 1.95.0 to the package-managed AUR
`verus-bin` / rustup 1.97.1. All 20 obligations were re-verified unchanged
under the new prover, on a different rustc and a different host OS — see
`docs/src/assurance/proofs/review-records/v0.21.3-prover-upgrade.md` for the
recorded re-certification. The previous pin's certification is not
retracted; both are recorded in `TOOLCHAIN.lock` (`[history]`).

The exact pin lives in `verification/verus/TOOLCHAIN.lock` for
reproducibility. Note the Verus toolchain (rustup) is independent of the
Fjell build toolchain (`rust-toolchain.toml`, whatever channel that file pins) — Verus
is never a Fjell build dependency.

## Install (developer / CI)

**Recommended: AUR `verus-bin`** (Arch / CachyOS) — package-managed,
self-contained, and the currently-pinned method:

```bash
# provides /usr/bin/verus; also installs the rustc toolchain it needs
paru -S verus-bin   # or: yay -S verus-bin
verus --version     # → 0.2026.11.02.8bf68ee

> **The pin is level with AUR as of 2026-11-11, and will fall behind again.** It was three
> months behind at the 0.41.0 cut, which is why that release was gated with a hand-installed
> prover (E-109). **The mechanism has not changed:** `verus-bin`
> follows Verus releases, so after a while `paru -S verus-bin` installs
> something newer than the pin above and **Gate 10 then blocks on a version
> mismatch** — `verus-check` compares `verus --version` against this
> directory's `TOOLCHAIN.lock` and fails closed (in every mode), which is correct behaviour and
> not a bug to work around. **Measured 2026-11-09: AUR served
> `0.2026.11.02.8bf68ee`, three months past the pin.** So **check
> `verus --version` against the lock before trusting the package route.** When
> it has overshot there are exactly two honest ways forward: install the pinned
> release by hand (below), or **update the pin — which requires a recorded
> proof-review re-run** (its proofs are run with `--candidate`; see "Upgrading the
> prover" below), per this file's own rule, and is therefore never cut
> work.
```

**Alternative: hand-unpacked GitHub release** (any Linux x86_64; not
package-managed, so updates and integrity are the installer's own
responsibility). Get the release matching the pin above
(`[verus] release` in `TOOLCHAIN.lock`) from
https://github.com/verus-lang/verus/releases. The recipe below is **the one CI runs**, with the
lock's own values: download without accepting an error page, **check the digest before
unpacking**, unpack, put the directory on `PATH`.

```bash
# the values are the lock's: [verus] release, asset, sha256
RELEASE="release/0.2026.11.02.8bf68ee"
ASSET="verus-0.2026.11.02.8bf68ee-x86-linux.zip"
SHA256="f3a0119292df8855e4435da8130bee1873b0e6a60c306accf81a08ea687bba3c"

curl --fail --location --silent --show-error --output verus.zip \
  "https://github.com/verus-lang/verus/releases/download/${RELEASE//\//%2F}/${ASSET}"
echo "${SHA256}  verus.zip" | sha256sum --check --strict -     # stop here if it differs
mkdir -p ~/tools/verus && unzip -q verus.zip -d ~/tools/verus
export PATH="$HOME/tools/verus/verus-x86-linux:$PATH"
verus --version   # -> 0.2026.11.02.8bf68ee; the rustup toolchain [toolchain] channel must be installed
```

## Running

```bash
cargo xtask verus-check capability        # one target
cargo xtask verus-check --all-pilot       # all pilot targets
cargo xtask verus-check --release-required # only release-gated targets
cargo xtask verus-check --candidate         # upgrade re-run only: proofs under a mismatched pin; certifies nothing
```

**Both pins block in every mode.** `verus-check` compares the Verus release (`[verus] release`) and
the bundled z3 solver (`[z3] version`, read from the solver's own `--version`) against the lock and
refuses on any difference, naming which component differed. The only way to run the proofs past a
mismatch is `--candidate`, below.

## Upgrading the prover (or the solver)

A new Verus release bundles a new z3, so after an upgrade no ordinary run is possible until the lock
moves — and the lock moves only behind a recorded proof-review re-run, which needs the proofs run.
`--candidate` is the step that breaks that circle:

1. Install the new prover (do not edit the lock yet).
2. `cargo xtask verus-check --candidate` — runs the pilot proofs under the installed toolchain. It
   prints both detected versions against both pins and says the run **certifies nothing**; its
   markers are `VERUS:TARGET:<name>:CANDIDATE-ONLY` (or `CANDIDATE-FAIL`), **never**
   `MACHINE-CHECKED-PASS`, so a retained log cannot be mistaken for a certification.
3. Write the proof-review record (`docs/src/assurance/proofs/review-records/`), as the lock's header
   requires.
4. Only then edit `TOOLCHAIN.lock`: `[verus] release`, `[z3] version`, `[toolchain] channel`.
5. `cargo xtask verus-check --release-required` — on its own. `--candidate` is **refused** together
   with `--release-required`, so a candidate run can never stand in for the certifying one.

## Conformance-only mode

If `verus` is not on PATH, `verus-check` runs each target's Rust
conformance test instead and reports `VERUS:TARGET:<name>:CONFORMANCE-ONLY`.

**This does not mean "no blocker."** `capability` and `lease` were promoted
to `release_required = true` at v0.18.0 (RFC-v0.18-001): for those two
targets, `cargo xtask verus-check --release-required` — and therefore Gate
10 of `release-rehearsal` — **fails** on `CONFORMANCE-ONLY`, exactly as it
would on a proof error. A gate that cannot run is not a passing gate
(RFC-v0.21.3-002). Since 0.57 (RFC-0.57-006) **all three targets** are
release-required, so there is no target left for which conformance-only is a
non-blocking outcome. Ordinary `cargo build` / `cargo test` never need Verus — only
cutting a release does.

## The previous pin's hand-unpack recipe is gone

It installed `release/0.2026.05.24.ecee80a` / rustup 1.95.0 and was retired 2026-07-30. The recipe above, with the lock's values, replaces
it; CI had kept a copy of the old version in `ci.yml` until 0.57 (E-174), which is why no version is typed there now.

History: at v0.17.0 the build sandbox could not reach the GitHub release-asset
hosts, so the proofs were temporarily validated by conformance + property
tests only. The hosts were reachable from v0.17.1, and the prover moved to
the package-managed AUR `verus-bin` at v0.21.3 (see `TOOLCHAIN.lock`
`[history]` and the v0.21.3 proof-review re-run record).
