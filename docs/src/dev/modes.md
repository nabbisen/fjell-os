# Developer Modes

**Read against the tree at:** 0.57

`cargo xtask dev run` has two modes. It needs the kernel built (`cargo xtask build`) and `qemu-system-riscv64` on `PATH`. Both modes start QEMU **without a disk**, and
accept a `--svc <name>` argument that neither uses.

- `--trace` — boots the kernel under QEMU and prints, with the seconds since launch, every serial line that contains `TEST:` or `FLEET:`. It prints **serial lines**, not a decoded semantic-intent stream. If QEMU cannot be launched it prints why and exits non-zero; it prints nothing in place of a trace. It is written to stop when it sees `TEST:M8:PASS` or `TEST:V0.10-FLEET-DEMO:PASS`, **and neither appears in a boot without a disk**: such a boot prints `TEST:V0.5-PLATFORM:PASS` (three times) and then nothing, and `--trace` keeps waiting until you press Ctrl-C. Nothing prints the second marker at all.
- `--gdb` — starts QEMU paused with a gdb stub on port 1234 and prints the `gdb` command that attaches to it. It waits for Enter, and then stops QEMU.

`--measure` does not exist. It was announced for v0.14 as a "live measurement chain display"; no such feed exists. It exits non-zero and says so. To read what a boot measured, run `cargo xtask qemu-negative measurement` and read the `measuredd:` lines in its serial log.
