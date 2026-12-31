# QEMU test profiles

One TOML file for each test that `cargo xtask qemu-negative <name>` can run. This directory is the list: `cargo xtask test-all` and CI both read it.
How a run is judged is explained in [Tests in the Emulator](https://nabbisen.github.io/fjell-os/internals/qemu-tests.html).

Begin a new profile with a comment that says what it stages, what it expects, why each expected line is there, and what the test does *not* show.

## Fields

`Profile` in `crates/fjell-tools/src/qemu_run.rs` defines them, with the reason for each. The loader refuses a profile that contradicts itself.

| Field | Meaning | Default |
|---|---|---|
| `name` | The name of the test. Required | |
| `timeout_secs` | When QEMU is stopped | 60 |
| `expected_markers` | Lines that must appear, anywhere and in any order | none |
| `staged_disk` | The state of the disk at power-on: the name of a case in `crates/fjell-tools/src/staged_disk.rs`. The disk is always new, and blank without this | blank |
| `extra_args`, `pre_blk_args` | More arguments for QEMU, after or before the disk is attached | none |
| `inject_after_marker`, `inject_bytes` | What is typed at the console, and after which line | none |
| `once_markers` | Lines that must appear exactly once | none |
| `expect_order` | Lines that must appear in this order | none |
| `expect_last` | What the last line of a kind must contain | none |
| `expect_absent` | Text that must not appear | none |
| `expect_shutdown` | How the machine must end: `guest-reset` or `guest-shutdown` | by the time limit |
| `expect_boots`, `boot_banner`, `per_boot_markers` | How often the machine must boot, and the lines that each boot must print once | one boot |
| `release_gated`, `not_gated_reason` | `false`, with a reason, if a failure must not block a release | `true` |
| `kernel`, `disk` | Another kernel or disk image | the built ones |

The structure has more, for one or two tests each. They compare values: a digest with the one that the host computes, two lines with each other, or a
count with the count before.

A profile without expected lines passes as soon as QEMU starts. It exists for a test that is not written yet, and there is none today.
