# Trust Report

**Read against the tree at:** 0.57

```bash
cargo xtask trust-report [--dry-run] [--out <file>]
```

Produces a six-section report covering:
§1 Capability inventory · §2 Lease inventory · §3 Measurement chain
§4 Catalog binding · §5 Unsafe inventory · §6 CI evidence

`--dry-run` prints the report and writes nothing. Without it the command writes `releases/trust-report.txt`, a tracked file that is regenerated at a release cut and not otherwise. An argument the command does not know is refused with exit 2 before anything is written, and `--help` prints its usage and exits 0 (every `cargo xtask` command does the same). `--verify` checks the committed report against the run summary it cites.

*References RFC 061 §6.*
