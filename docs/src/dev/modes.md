# Developer Modes

**Read against the tree at:** 0.57

`cargo xtask dev run` has two modes. It needs the kernel built (`cargo xtask build`) and `qemu-system-riscv64` on `PATH`. Both modes start the machine **the smoke test starts**: the same QEMU command line (`cargo xtask qemu-test m8` records it in `tests/qemu/artifacts/smoke-m8/qemu-command.txt`) with a **blank 16 MiB disk**, which `dev run` creates in the temporary directory and removes when it ends. The pass marker and the time limit below are the smoke profile's own.

- `--trace` — boots the kernel and prints, with the seconds since launch, every serial line that contains `TEST:`. It prints **serial lines**, not a decoded semantic-intent stream. It **ends by itself**: at the first `TEST:M8:PASS` it stops the QEMU it started and exits 0. A boot does not end on its own (it goes on printing audit records), so that line is where a good boot is judged to be complete. It exits non-zero, and says why, if QEMU ends before that line (and names QEMU's status), if 60 seconds pass first, or if QEMU cannot be started; it prints nothing in place of a trace. It stops **only the QEMU it started** — a second QEMU you are running is not touched.
- `--gdb` — starts QEMU paused (`-s -S`) with a gdb stub on port 1234 and prints the `gdb` command that attaches to it. It says the kernel is waiting only after QEMU is running and the port is listening. It exits non-zero, and says why, if port 1234 is already in use on IPv4 or IPv6 (it looks before it starts QEMU), if QEMU cannot be started, or if QEMU ends at once. Otherwise it waits for Enter, then stops the QEMU it started.

`--measure` does not exist. It was announced for v0.14 as a "live measurement chain display"; no such feed exists. It exits non-zero and says so. To read what a boot measured, run `cargo xtask qemu-negative measurement` and read the `measuredd:` lines in its serial log.

`--svc <name>` is refused. It was accepted and used by neither mode: `dev run` boots the whole node, not one service. To check a service's capability manifest, run `cargo xtask dev lint <manifest.toml>`; `examples/cap-manifest.toml` is an example that passes, and a host test lints it on every run.
