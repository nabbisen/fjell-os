# fjell-repro-check

The host tool behind two commands. What they promise, and what to do after an image changed, is in
[Reproducible Builds](../../docs/src/releasing/reproducibility.md).

| Command | What it does |
|---|---|
| `cargo xtask two-build-check` | **The check of reproducibility.** Builds everything twice, each time from nothing, and compares the results |
| `cargo xtask repro-check` | Builds nothing. Compares the committed service images with the digests recorded in `tests/repro/baseline-digests.txt` |

- **A missing list of digests is a failure.** A new one is written only with `--record-baseline`, and never over one that exists.
- The digests are SHA-256. The head of the list says so, and names the toolchain that built the images.
