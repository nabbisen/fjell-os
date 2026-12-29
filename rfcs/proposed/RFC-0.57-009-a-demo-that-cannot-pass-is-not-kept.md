# RFC-0.57-009: A demo that cannot pass is not kept

**Status:** Proposed — written 2026-12-29
**Milestone:** 0.57
**Ships in:** 0.57
**Order:** before the `0.57.0` candidate; after round 2b of RFC-0.57-002 has finished with `tutorials/`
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
