# Performance Baseline

**Read against the tree at:** 0.57

How fast some parts of Fjell run **on one developer's computer**. The numbers show whether a change made something slower. They say nothing about a node: none was ever measured, in the emulator or on a board.

## The numbers

This is `benches/baseline.json`. It names the processor and the compiler, and the times are medians in nanoseconds:

```json
{{#include ../../../benches/baseline.json}}
```

## Comparing with it

| Command | What it does |
|---|---|
| `cargo xtask bench` | Measures, and prints |
| `cargo xtask bench --check` | Measures, and compares with the file |
| `cargo xtask bench --baseline` | Measures, and writes the file again. Do this on the computer that you will compare on, and commit it on purpose |

`--check` fails when

- something is slower than its number by more than `tol_pct` percent (what is faster is mentioned, and passes);
- something was measured that is not in the file, or is in the file and was not measured;
- there was nothing to compare;
- the file comes from another processor or another compiler. It says so before it measures.

**No test and no release depends on it.** Times differ on a shared machine, for reasons that are not ours. The measurement is short and noisy, so run it again when it fails narrowly.

Decided in RFC-v0.10-004, which also asked for [measurements on a node](../requirements/designs-not-built.md#writing-and-installing-a-service). They were not built.
