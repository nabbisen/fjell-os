# Reproducible Builds

**Read against the tree at:** 0.57

**The same source gives the same files, bit for bit**, when it is built in the same directory on the same machine, with the toolchain of `rust-toolchain.toml` and the release profile of `Cargo.toml`.
Nobody has compared two machines or two directories ([T20](../security/threat-model-v1.md#t20--reproducibility-failure-as-substitution)).

## Two checks

| Command | What it does | Runs in |
|---|---|---|
| `cargo xtask two-build-check` | **The check of reproducibility.** It builds everything twice, each time from nothing, and compares 34 files: the kernel and the 33 service images | CI, on every push |
| `cargo xtask repro-check` | It builds nothing. It compares the 33 service images in the tree with the digests that were recorded for them, in `tests/repro/baseline-digests.txt` | `cargo xtask test-all` |

When two builds differ, both are kept in `.git-exclude/repro-check/`, so that you can compare the files and not only their digests.

## After a change to an image

The 33 images are committed, in `crates/fjell-kernel/prebuilt/`. A change to a service changes its image, and **so does a new version number**, for some of them. In the same commit, record the digests again, **after** the build:

```bash
cargo xtask build
rm tests/repro/baseline-digests.txt
cargo run -p fjell-repro-check -- --skip-build --record-baseline
git diff --stat tests/repro crates/fjell-kernel/prebuilt
```

The tool never overwrites a recorded list. You have to remove it yourself, on purpose. **Then read the difference.** Only images that you meant to change may be in it. Otherwise you have recorded a fault as the new truth, and the check passes from then on.

**After a new version number, few lines change, and that is right.** An image holds only what is loaded, so a name or a version that is not used is not in it: from 0.40 to 0.41, four of 33 images changed. No number of lines tells you whether the difference
is right. **Build the commit before the change in a second directory.** If its images come out as they were recorded, every line that changed is yours. **An empty difference is a warning:** the digests were recorded before the build.

## What the result depends on

- **One code generation unit**, `codegen-units = 1`. With Cargo's default of 16, about 7 % of the builds of the kernel gave a different file: the same program, with other internal numbers. **Whoever removes that line ends the promise of this page** (Errata E-107).
- **No `RUSTFLAGS`.** The build sets none.
- **No path of the checkout in a file.** The kernel names its sources from the root of the repository.

*References RFC-v0.10-003, RFC-0.30-001.*
