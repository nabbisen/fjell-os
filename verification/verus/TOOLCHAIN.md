# Installing Verus

[Verus](https://github.com/verus-lang/verus) checks the proofs in this directory. **You need it to release Fjell OS, and for nothing else.** No crate is built with it.

**The pin is `TOOLCHAIN.lock`.** The table repeats it. `cargo xtask verus-check` compares the prover and its solver with the lock, and refuses any other version.

| | Pinned |
|---|---|
| Verus | `release/0.2026.11.02.8bf68ee` |
| Its Rust toolchain | `1.99.1-x86_64-unknown-linux-gnu`, from rustup. It has nothing to do with the toolchain that builds Fjell OS |
| Its solver, Z3 | `4.16.0`. It is part of the download |

## Install it from the release

This works on any x86-64 Linux, and it is what CI does.

```bash
# the values are the lock's: [verus] release, asset, sha256
RELEASE="release/0.2026.11.02.8bf68ee"
ASSET="verus-0.2026.11.02.8bf68ee-x86-linux.zip"
SHA256="f3a0119292df8855e4435da8130bee1873b0e6a60c306accf81a08ea687bba3c"

rustup toolchain install 1.99.1-x86_64-unknown-linux-gnu
curl --fail --location --silent --show-error --output verus.zip \
  "https://github.com/verus-lang/verus/releases/download/${RELEASE//\//%2F}/${ASSET}"
echo "${SHA256}  verus.zip" | sha256sum --check --strict -     # stop here if it differs
mkdir -p ~/tools/verus && unzip -q verus.zip -d ~/tools/verus
export PATH="$HOME/tools/verus/verus-x86-linux:$PATH"
verus --version   # 0.2026.11.02.8bf68ee
```

## Or from a package, on Arch and CachyOS

```bash
paru -S verus-bin
verus --version   # must be the pinned one
```

The package follows the newest release of Verus, so after a while it is newer than the pin. `verus-check` then refuses it, and that is right. Install the pinned
release as above, or upgrade the pin as below. **Do not upgrade the pin during a release.**

## Running it

```bash
cargo xtask verus-check capability          # one target
cargo xtask verus-check --all-pilot         # every target
cargo xtask verus-check --release-required  # what blocks a release (Gate 10)
```

Without `verus` on the `PATH`, the tests that compare the proofs with the Rust code run instead, and each target ends with `CONFORMANCE-ONLY`.
**`--release-required` fails then**, because no proof was checked.

## Upgrading the prover

A new Verus brings a new solver, so every proof has to be checked again, and the result written down, **before** the lock moves.

1. Install the new prover. Do not change the lock.
2. Run `cargo xtask verus-check --candidate`. It checks the proofs although the versions differ, prints both, and **certifies nothing**: each target ends with
   `CANDIDATE-ONLY` or `CANDIDATE-FAIL`.
3. Write the review record, in `docs/src/assurance/proofs/review-records/`. The [last one](../../docs/src/assurance/proofs/review-records/v0.42-prover-upgrade.md)
   shows the form.
4. Change `TOOLCHAIN.lock`: `release`, `asset` and `sha256` together, the solver's `version`, and the toolchain's `channel`. Compute the digest from the file
   that you downloaded, and read the solver's version from the solver. Change this page, too.
5. Run `cargo xtask verus-check --release-required`.
