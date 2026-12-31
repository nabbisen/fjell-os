# Tests in the Emulator

**Read against the tree at:** 0.57

These tests boot the whole system in QEMU and read what it prints. A **smoke test** shows that a normal boot gets to its end. A **negative test** shows that the
system refuses something that it must refuse. What every test must be able to do is in [Rules for Tests and Checks](../contributing/tests-and-checks.md).

```sh
cargo xtask qemu                       # boot it and watch. Ctrl-A, then X, ends it
cargo xtask qemu-test m8               # the smoke test: the whole boot
cargo xtask qemu-test m7               # how far the boot got: the services are up
cargo xtask qemu-negative capability   # one negative test profile
cargo xtask qemu-negative              # names every profile
```

Each command first builds the services and the kernel, so it tests the code as it is now. `qemu-negative --no-build` boots what was built last. A name that no test has is
refused, with the names that exist.

## How a run is judged

A test has a **profile**, a file in `tests/qemu/profiles/`. **That directory is the list of tests**, for `cargo xtask test-all` and for CI. The comment at the top of
each file says what it stages, what it expects and why. The [README beside them](https://github.com/nabbisen/fjell-os/blob/main/tests/qemu/profiles/README.md)
explains the fields.

A run passes when all of this holds:

1. **Every expected line was printed.** Some profiles also fix the order, or how often a line may appear.
2. **No forbidden line was printed.** Two lists apply to every run: lines that mean that a test or the kernel failed (`FORBIDDEN` in
   `crates/fjell-tools/src/qemu_run.rs`), and claims that nothing on a node establishes, such as *rootfs verified* (`FORBIDDEN_EVERYWHERE`). A profile can add its own.
3. **The machine ended as expected**, if the profile says how (below).

A run writes its serial log, its command line and its result to `tests/qemu/artifacts/<profile>/`. When a test fails, read the serial log first.

## Negative tests

A negative test does five things:

1. It gets to the state where the forbidden act is possible.
2. It tries the act.
3. It checks that the answer is the right error, and not only an error.
4. It checks that nothing changed.
5. It prints `NEG:<CATEGORY>:<CASE>:PASS`.

**The marker is printed only when the act was refused.** If the test stops, or the act succeeds, the marker is missing and the run fails. A test that finds the wrong error prints
`NEG:HARNESS:WRONG_ERROR`, which is forbidden everywhere.

**A new `NEG:HARNESS:…` line has no effect until its name is added to `FORBIDDEN`.**

Most markers come from one service, `neg-test`, and their text is in `fjell_service_api::negative_markers`. Some profiles expect other lines: what `init` found on the
disk, or what `bootctl` decided.

| Profiles | What they stage |
|---|---|
| `store`, `store-tail`, `store-refused`, `store-refused-absent` | A disk with a damaged or unreadable store |
| `boot-control` and the profiles whose names begin with it | One of the two boot-control copies missing, damaged, older, or half written |
| `net`, `net-absent` | A machine with and without a network card |
| `semantic` and the profiles whose names begin with it | A presentation that is absent, that dies, or that claims a right it does not have |
| `health-fail`, `reboot`, `reboot-again` | A failed health check, and a machine that restarts |

**What no test shows:** that a node rejects a release with a bad signature, because no node checks one (row 42 of [Known Limitations](../releasing/v1-limitations.md#row-42)). The two
markers that said so were removed with E-191. The `upgrade` profile shows two refusals by `bootctl`, and no update.

## A machine that is meant to stop

Most runs end when the time limit stops QEMU after the lines have appeared. A test of a restart cannot work like that, because in a log a machine that restarted looks like one that
hangs. So the profile says how the machine must end, and QEMU itself is asked:

| Field | The run passes only if |
|---|---|
| `expect_shutdown = "guest-reset"` or `"guest-shutdown"` | QEMU reports that the *guest* ended the machine, for that reason, and QEMU then exited by itself |
| `expect_boots = 2`, with `boot_banner` | The banner appears exactly that often. Fewer is a machine that did not come back, more is one that keeps restarting |

Without this a restart is a loop that ends by the time limit, exactly like a hang, and a power-off and a restart have the same exit status.

## In CI

| Job | What it runs |
|---|---|
| `ci-qemu-smoke` | `m7` and `m8` |
| `ci-negative-matrix`, `ci-qemu-negative` | One job for each profile. The list is read from the directory |

A profile can say `release_gated = false`, with a reason. Its failure is then reported and blocks nothing. No profile does today. [The release cycle](../releasing/v0-release-cycle.md) says
which job belongs to which gate.
