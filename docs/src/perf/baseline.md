# Fjell OS — Performance Baseline

**Read against the tree at:** 0.57

*Governed by RFC-v0.10-004. Numbers are criterion medians on the host
build machine (x86-64). Not RISC-V silicon numbers; see §Caveats.*

## v0.9.4 baseline

| Benchmark | Median | Tolerance |
|-----------|--------|-----------|
| `audit/from_bytes` | 7.7 ns | ±20% |
| `bundle/build_bundle/4kib` | 20.3 µs | ±15% |
| `bundle/build_bundle/1mib` | 5.0 ms | ±15% |
| `cap/require_cap/ok` | 9.0 ns | ±20% |
| `cap/require_cap/wrong_handle` | 6.8 ns | ±20% |
| `manifest/parse` | 1.2 µs | ±20% |
| `manifest/lint` | 184 ns | ±20% |
| `manifest/parse_and_lint` | 1.5 µs | ±20% |
| `semantic/encode` | 34 ns | ±20% |
| `semantic/decode` | 235 ns | ±20% |

## Caveats

- All numbers are x86-64 host benchmarks, not RISC-V targets.
- There is no QEMU cycle-count instrumentation and no `fjell-bench` service; the figures are host nanoseconds only.
- No hardware baseline exists: no board has booted.
- The tolerance bands are wide, and are those of the v0.9.4 baseline.

## Regression policy

**Nothing compares against `benches/baseline.json` today.** `cargo xtask bench --check` is meant to: a metric exceeding its
`tol_pct` band is to fail, an improvement to log a notice. Its baseline reader looks for lines containing `median_ns`, and the
committed file names its figures `median`, so every metric prints "NEW metric" and the run ends "0 regression(s)" with exit 0. No
`test-all` tier, workflow or gate runs it. The table above is the file's content at v0.9.4 on one x86-64 host, not a measurement of
this tree.

See `benches/` for the criterion harness and
[RFC-v0.10-004](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/RFC-v0.10-004-benchmark-baseline-and-regression-tracking.md)
for the full specification.
