# Fjell OS — Performance Baseline

**Read against the tree at:** 0.57

*Governed by RFC-v0.10-004. Numbers are criterion medians on one host machine, not RISC-V silicon numbers; see §Caveats.*

## The baseline

This is `benches/baseline.json`, included from the file and not copied from it. It says which machine it was recorded on (processor model and
`rustc` version, and nothing else about the machine or the person) and at which workspace version:

```json
{{#include ../../../benches/baseline.json}}
```

Re-record it with `cargo xtask bench --baseline`, on the machine and compiler you mean to check against. It records the short criterion profile
(`--sample-size 10`), the same one `--check` runs, so a check is compared like with like.

## Caveats

- All numbers are host benchmarks of one machine, not RISC-V targets, and not another machine's: a baseline from another machine is refused (below).
- There is no QEMU cycle-count instrumentation and no `fjell-bench` service; the figures are host nanoseconds only.
- No hardware baseline exists: no board has booted.
- The tolerance is one figure for every metric (`tol_pct`), and the short profile is noisy; treat a failure near the band as a prompt to run it again.

## Regression policy

`cargo xtask bench --check` is **a command, not a gate**: no `test-all` tier, workflow or release gate runs it, because times from a shared
machine would fail for reasons that are not the project's. When you run it:

- A metric above its `tol_pct` band **fails**, naming the metric. A metric below the band is noticed and does not fail.
- It **fails if it compared nothing**, if a metric it measured has no baseline, and if a baseline metric was not measured. (Until 0.57 it did
  none of these: the reader looked for a key the file did not use and for names the run did not produce, so every metric printed "NEW metric"
  and the run ended `0 regression(s)`, exit 0. E-195.)
- It **refuses a baseline recorded on another machine** or a baseline of another form, before it runs anything.
- Updating the baseline is a deliberate commit of the file `--baseline` writes.

See `benches/` for the criterion harness and
[RFC-v0.10-004](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/RFC-v0.10-004-benchmark-baseline-and-regression-tracking.md)
for the full specification.
