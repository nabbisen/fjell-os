# `tests/evidence/`

Serial logs and test summaries that a document cites. A run overwrites the log of the run before it, so a log that somebody must be able to read later is
committed here (RFC-0.27-004).

```
<rfc-id>/<name>.log                 a serial log, byte for byte
<rfc-id>/<name>.provenance.txt      where it comes from: run, profile, commit, command, emulator, toolchain, and whether the build was changed for it
test-all/<run-id>.summary.json      the summary of a whole test run, cited by a release
test-all/<run-id>.provenance.txt
```

## Adding a log

```sh
cargo xtask evidence promote --help                    # a serial log
cargo xtask evidence promote --summary --run-dir tests/runs/<run-id> --instrumented <answer>
```

No other command writes here. `<answer>` is `none`, or a description of what was added to the build for this log. You have to give it yourself.

**Cite the log in the same commit.** The `evidence` check fails on a citation that leads nowhere, on a log without its origin, on a commit that is not in the
history, **and on a log that no document cites**.

## What a log here shows

- **It shows that a run printed this.** It does not show that the document which cites it read it correctly.
- **It may be impossible to produce it again.** If `instrumented` is not `none`, the build contained something that was never committed.
- The check compares the form of the origin, and not its truth. Nobody would notice a wrong answer to `--instrumented`.
- **A lost log is never replaced by a similar one.** The document that cited it says that it is lost.
