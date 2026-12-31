# QEMU Tests

**Read against the tree at:** 0.57

Fjell OS uses two test harnesses under QEMU: milestone smoke tests
and category-based negative tests.

## Running interactively

```sh
cargo xtask qemu
# Press Ctrl-A X to exit QEMU
```

## Milestone smoke tests

Each milestone gate has a unique `TEST:<name>:PASS` token, printed by `init` to the console at the point the name says (the kernel prints none). The milestones are the one list `MILESTONES` in `crates/fjell-tools/src/smoke.rs`: `m7`, `m8`. `m7` is how far the boot got. `m8` requires, in order, the measurement chain read back from `measuredd`, the attestation record checked by `attestd`, and `TEST:M8:PASS`.

```sh
cargo xtask qemu-test        # the default milestone, m8
cargo xtask qemu-test m8     # explicit — checks for TEST:M8:PASS
cargo xtask qemu-test m7     # how far the boot got: TEST:M7:PASS
```

A name that is not on the list is refused with the list (`[xtask] known: …`); `m4` is not on it.

The tool rebuilds the services and the kernel (`cargo xtask build`), runs the kernel under
`qemu-system-riscv64 -machine virt -bios none -nographic` with a time limit, and scans UART output for the expected token.

## Negative tests

Negative tests verify that the kernel rejects bad operations with the correct
error codes.  Each test category has a TOML profile in `tests/qemu/profiles/`
listing the expected `NEG:*:PASS` markers — **the directory is the list of categories**, and the same list feeds `test-all` and CI (`cargo xtask list-negative-categories`).

```sh
cargo xtask qemu-negative capability   # cap enforcement
cargo xtask qemu-negative ipc          # IPC, lease revocation
cargo xtask qemu-negative dma          # DMA boundary
cargo xtask qemu-negative user-copy    # UserPtr rejection
cargo xtask qemu-negative bogus        # refused, with every category it does know
```

A run for a single category fails if any expected marker is absent. `qemu-negative` builds the services and the kernel first, as `qemu-test` does, so the boot is of what the tree says now; `--no-build` boots what is already built, which is what `test-all` says to every tier after it has built once. Which markers a profile expects is in its file, and this page does not count them.

### A machine that is meant to stop

Most profiles end because the harness's timeout killed QEMU after the markers
had appeared. A profile that tests a **reset** cannot work that way: a reset in
a test looks, to a harness matching markers in a serial log, like a machine that
stopped. Measured against a scratch probe that prints `BOOT` and then stores to
QEMU `virt`'s `sifive_test` device:

| probe | flags | exit | `BOOT` lines | QEMU's `SHUTDOWN` event |
|---|---|---:|---:|---|
| hang | `-no-reboot` | 124 | 1 | `guest: false`, `host-signal` |
| reset (`0x7777`) | *(none)* | 124 | **32,086** | *(killed first)* |
| reset (`0x7777`) | `-no-reboot` | 0 | 1 | `guest: true`, `guest-reset` |
| power-off (`0x5555`) | `-no-reboot` | 0 | 1 | `guest: true`, `guest-shutdown` |

Without `-no-reboot`, a reset is a **boot loop** that ends as a timeout kill —
exit 124, exactly like a hang. With it, a reset and a power-off both exit 0, so
a kernel that wrote the wrong value would read as success. QEMU itself says
which, through the `SHUTDOWN` event on its QMP socket.

A profile opts in with one key:

```toml
expect_shutdown = "guest-reset"     # or "guest-shutdown"
```

The runner then adds `-no-reboot` and a QMP socket, and the run **fails unless
QEMU reports `SHUTDOWN` with `guest: true` and that reason, and exited by itself
rather than being killed by the timeout**. The machine's own account is the
evidence; no guest marker asserts a reset. The outcome is recorded in
`runs/<run-id>/qemu-shutdown.txt`. A misspelt value is refused when the profile
loads, and `host-signal` — what a hang looks like — is never an outcome to
expect. Every other profile is unchanged.

The same probe run through the runner *without* the key passes for both the
reset and the hang, because `BOOT` appeared. That is the gap this closes.

## CI integration

The jobs run in `.github/workflows/ci.yml` on every push to `main` and on pull requests; the job names are the `ci-*` keys there, and [the release cycle page](../releasing/v0-release-cycle.md) says which `test-all` tier each one is. The ones that run QEMU:

- `ci-qemu-smoke` — the milestone smoke tests `m7` and `m8`, one job each
- `ci-negative-matrix` — derives the category list from `tests/qemu/profiles/` and hands it to
- `ci-qemu-negative` — one job per category (a profile can say `release_gated = false`, and its job then reports without failing the workflow; none does today)

The others that bear on this page: `ci-check` (every crate the host can type-check, `cargo xtask host-check`; `test-all`'s tier `01c-host-check` runs the same), `ci-cross-check` and `ci-cross-check-services` (the RISC-V builds), `ci-test-lib` (`cargo xtask host-lib-tests`) and `ci-docs` (`mdbook build`).
