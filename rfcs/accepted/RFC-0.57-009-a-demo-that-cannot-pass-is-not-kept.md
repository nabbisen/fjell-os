# RFC-0.57-009: A demo that cannot pass is not kept

**Status:** Accepted — accepted 2026-12-29
**Milestone:** 0.57
**Ships in:** 0.57
**Order:** before the `0.57.0` candidate; can start now
**Author:** architect
**Errata:** closes **E-184**, which Gate 7 refuses a tag over while it is open.

## Why

`cargo xtask fleet-demo` promises three nodes working together. It starts three identical nodes that cannot reach each other, waits two minutes for lines that nothing prints, fails, and then stops
every QEMU virtual machine on the computer. The last part can cost a person their work.

Repairing it would mean writing the fleet first. Nodes cannot reach each other until step 5 of the forward plan.

## The decisions

**D1 — `fleet-demo` is removed**, with its profile, its topology file and its tutorial. A demo comes back with step 5, when there is something to show. The page's entry in the sidebar and every link to it go too, and
the Quick Start stops pointing at it.

**D2 — the small service it carried stays as an example of a manifest**, at `examples/fjell-hello/`. The pages that need a manifest to check use `cargo xtask dev lint` on it, which is all that `build-bundle` did.

**D3 — `cargo xtask install` says what it did.** It finds a published bundle and prints its checksum. It installs nothing, so it does not print `PASS` or the word *installed*, and it does not send the reader to a removed
command. It keeps its name only if the dev team finds a use of it in the tree; otherwise it becomes `cargo xtask bundle-info`.

**D4 — `dev run --trace` can finish.** It starts the node with a blank disk, as the smoke test does, and stops at the last line such a boot prints. It ends its own QEMU and no other.

**D5 — no tool stops a process it did not start.** Nothing in `crates/`, `tools/` or `scripts` may call `pkill` or `killall`, or find a process by its name. A check holds it.

## What this does not do

It does not remove fleet types, `fleetd` or their tests. It does not decide what a future demo looks like.

## Acceptance criteria

1. No page, help text or message names `fleet-demo`, apart from records and the history pages. The check that commands on a page exist stays green.
2. `dev run --trace` ends by itself with exit 0, and a second QEMU started beside it is still running afterwards. Both are shown by a run.
3. `install`, or its new name, prints no claim that something was installed.
4. A `pkill` put back into a tool makes the check of D5 RED, naming the file.
5. The waiver that E-135 gave the demo's profile is gone with the profile.

## Amendment 1 — 2026-12-29

The owner accepted this RFC and asked that it be checked against the project's philosophy. Where this amendment and the text above differ, this amendment holds.

**A1 — the example service is removed, not moved.** D2 kept it. It does not compile: its `Cargo.toml` finds no source file, and its code calls a function with an argument that function does not take. No check
builds it. Its comments describe a start-up that it does not perform. One manifest file stays, as `examples/cap-manifest.toml`, and a host test lints it so that it cannot go stale. `fjell-sample-service`, which is built and booted by
the tiers, is the example of a service.

**A2 — `cargo xtask install` is removed.** D3 left its name open. Nothing in the tree uses it, nothing in the tree produces a bundle, and no node can install one. A command returns with the thing it would do.

**A3 — `dev run` fails when it fails.** `--trace` returns success today whatever happened. It returns success only at the last line of a good boot, and fails if QEMU ends early or a time limit passes. `--gdb` says the
kernel is waiting without looking, although QEMU stops at once if the port is taken, and it returns success when QEMU is missing. Both are corrected. The `--svc` option, which does nothing, is refused.

**A4 — the parts that served only the demo go**: the `multi_node` handling in `qemu_run.rs` and its tests, the exception in `test_all.rs`, and the entries for it in `fjell-consistency-check`.

**A5 — D5's check states its bound.** It reads the source for the known ways of stopping a process by name. It cannot prove that there is no other.

**Criteria added**

6. `dev run --trace` exits non-zero when its QEMU is stopped half-way, and `--gdb` when port 1234 is in use.
7. The manifest example is linted by a test, which is RED when the file is made invalid.
