# Developer Modes

**Read against the tree at:** 0.57

Two ways to start a node while you work on it. Build it first with `cargo xtask build`.

| Command | What it does | It ends |
|---|---|---|
| `cargo xtask dev run --trace` | Prints every line of the console that contains `TEST:`, with the seconds since the start | By itself, at `TEST:M8:PASS`. It fails when QEMU ends before that, or after 60 seconds |
| `cargo xtask dev run --gdb` | Starts the machine and holds it at its first instruction, on port 1234. Prints the `gdb` command that connects to it | When you press Enter. It fails when something else uses the port |

- Both start the same machine as the smoke test, with an empty disk of their own, which is removed afterwards.
- Both stop only the QEMU that they started.
- A node does not end by itself: after `TEST:M8:PASS` it goes on running. To watch it, use `cargo xtask qemu`.

## Checking without starting a node

| Command | What it does |
|---|---|
| `cargo xtask dev lint <manifest.toml>` | Checks the [capability manifest](../sdk/cap-manifest.md) of a service. `examples/cap-manifest.toml` is one that passes |
| `cargo xtask dev log-check <log> <text>` | Says whether a saved console log contains a text |

## What does not exist

`dev run --measure` and `dev run --svc <name>` end with an error that says what to use instead. There is no live view of the measurements, and a service cannot be started alone.
To read what a start measured, run `cargo xtask qemu-negative measurement`, and look for `measuredd:` in its log.
