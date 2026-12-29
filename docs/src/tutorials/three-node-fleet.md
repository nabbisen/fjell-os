# Fjell OS — Three-Node QEMU Demo

**Read against the tree at:** 0.57

*Implements RFC-v0.10-005. **What it does today: it checks a service manifest and starts three QEMU nodes. It does not enrol a node, deploy a
bundle, measure anything across nodes, or pass: its `verify` step fails on every run.** The sections below say what each command does, what you will
see, and what is not built.*

---

## What the demo is, and what it is not

`cargo xtask fleet-demo` starts three copies of **the same kernel image**, on three TCP serial ports, with no disk and no network between them. The names
*node-a (coordinator)*, *node-b (member)* and *node-c (member)* are labels in the tool: the role is not passed to the kernel, so the three nodes are
identical and none coordinates the others. There is no enrolment, no bundle is deployed, and the service in `examples/three-node-fleet/fjell-hello` is not
put into any node.

What `verify` waits for are four markers, `FLEET:NODE_A:READY`, `FLEET:NODE_B:READY`, `FLEET:NODE_C:READY` and `TEST:V0.10-FLEET-DEMO:PASS`, which
**nothing in the tree prints**, and it reads them from `tests/fleet-demo/logs/*.log`, which hold only QEMU's monitor prompt (the guest's console goes to the
TCP serial port). `verify` therefore reports `FAIL — markers not seen` after its 120-second timeout, always, and so does `deploy`, which ends with it.
What a node does is what any boot of the kernel does: started with the same arguments and its console written to a file, it printed `TEST:V0.5-PLATFORM:PASS` and no fleet marker.
[v1.0 Known Limitations](../releasing/v1-limitations.md) says what fleet operation is not built.

**Time budget:** a few minutes, most of it `verify` waiting for its timeout.

---

## Prerequisites

- Rust toolchain pinned in `rust-toolchain.toml`
- `qemu-system-riscv64` on `PATH`; there is no known version floor (see the Quick Start's note)

```bash
qemu-system-riscv64 --version | head -1
cargo --version
```

---

## Step 1 — Build the kernel

```bash
cargo xtask build
# Produces: target/riscv64gc-unknown-none-elf/release/fjell-kernel
```

---

## Step 2 — Lint the demo service's manifest

```bash
cargo xtask dev lint examples/three-node-fleet/fjell-hello/cap-manifest.toml
# dev lint: OK  service=`fjell-hello` sdk_api_rev=1
```

`cargo xtask fleet-demo build-bundle` runs this same lint and nothing else:

```bash
cargo xtask fleet-demo build-bundle
# [fleet-demo] manifest lint: PASS (examples/three-node-fleet/fjell-hello/cap-manifest.toml)
# [fleet-demo] manifest check PASS: the manifest was linted; no bundle was built or signed
```

The command is named `build-bundle` and it checks a manifest: it builds and signs no bundle.

---

## Step 3 — Start the three nodes

```bash
cargo xtask fleet-demo up
# [fleet-demo]   node-a PID=…
# [fleet-demo] launched node-a (coordinator) on serial port 4440
# … and the same for node-b (4441) and node-c (4442)
```

`up` starts the QEMU processes and returns; they keep running. **Note their PIDs**, which `up` prints. Each node's QEMU monitor output is written to
`tests/fleet-demo/logs/<node>.log`, and nothing else is: the console of the guest is on the TCP serial port.

---

## Step 4 — `verify`, which fails

```bash
cargo xtask fleet-demo verify
# [fleet-demo] waiting for pass markers (120s timeout, from tests/qemu/profiles/fleet-demo.toml) …
# [fleet-demo] FAIL — markers not seen:
#   missing: FLEET:NODE_A:READY
#   … (all four)
```

---

## Step 5 — Stop the nodes

**`cargo xtask fleet-demo down` runs `pkill -f qemu-system-riscv64`: it stops every QEMU process on the machine, not the three it started** (and prints
`sent SIGKILL to 3 QEMU process(es)` whenever it killed any, whatever the number was). Do not run it where other virtual machines are running; `deploy` runs it too, as its last step.
Stop the three nodes by the PIDs `up` printed:

```bash
kill <pid-a> <pid-b> <pid-c>
```

---

## What `deploy` does

```bash
cargo xtask fleet-demo deploy
# Runs: build-bundle (the manifest lint) → up → (10s wait) → verify → down
```

It ends with `verify`'s failure, and with `down`'s `pkill`.

---

## The Trust Report

```bash
cargo xtask trust-report --dry-run
```

prints the six sections of the Trust Report (capability inventory, lease inventory, measurement and bundle digest chain, semantic catalog binding, unsafe
site inventory, CI evidence) **for the source tree**, without writing a file; it says nothing about a running node. Without `--dry-run` it overwrites
`releases/trust-report.txt`, which is regenerated at a release cut and is not a file to rewrite by trying a tutorial.

---

## What the demo does not do

It does not enrol a node, deploy a bundle, roll one back, or measure a node from outside it. The bundle lifecycle has a `RolledBack` state, and
`fjell-bundle-format` holds the rule that `Running` may move to it, in a host test; no node prints a rollback line, and nothing injects a health failure into
a running node. What a node does on a health failure is in [Boot & Upgrade](../external-design/boot-upgrade.md).

---

## Logs

| Path | Contents |
|------|----------|
| `tests/fleet-demo/logs/node-<a,b,c>.log` | the QEMU monitor prompt of that node (the directory is not committed: `*.log` is ignored) |

---

## Common failures

| Symptom | Cause | Resolution |
|---------|-------|------------|
| `kernel not found` | Build step skipped | Run `cargo xtask build` |
| `verify` reports `markers not seen` | Always: nothing prints them (above) | none; this is a defect of the demo, not of your machine |
| `manifest lint: FAIL` | The manifest changed | Run `cargo xtask dev lint <manifest>` and read what it says |

---

*For the full RFC specification, see
[RFC-v0.10-005](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/RFC-v0.10-005-reference-qemu-fleet-deployment.md).*
