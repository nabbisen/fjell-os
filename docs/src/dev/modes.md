# Developer Modes

`cargo xtask dev run` has two modes. It needs the kernel built (`cargo xtask build`) and `qemu-system-riscv64` on `PATH`.

- `--trace` — boots the kernel under QEMU and prints, with the seconds since launch, every serial line that contains `TEST:` or `FLEET:`. It stops when it sees `TEST:M8:PASS` or `TEST:V0.10-FLEET-DEMO:PASS`. It prints **serial lines**, not a decoded semantic-intent stream. If QEMU cannot be launched it prints why and exits non-zero; it prints nothing in place of a trace.
- `--gdb` — starts QEMU paused with a gdb stub on port 1234 and prints the `gdb` command that attaches to it.

`--measure` does not exist. It was announced for v0.14 as a "live measurement chain display"; no such feed exists, and until RFC-0.57-007 the flag printed a measurement written in the tool's own source. It now exits non-zero and says so. To read what a boot measured, run `cargo xtask qemu-negative measurement` and read the `measuredd:` lines in its serial log.
