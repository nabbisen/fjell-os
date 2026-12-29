# Developer Handoff — RFC-0.57-009

**Governing RFC:** [RFC-0.57-009](../../accepted/RFC-0.57-009-a-demo-that-cannot-pass-is-not-kept.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

Accepted by the owner on 2026-12-29. Read Amendment 1. **This is small, and it comes first**: until it lands, a command in this tree stops other people's virtual machines. **Do not run `fleet-demo down` or `fleet-demo deploy`**, not even to
show the old behaviour. The owner has virtual machines on this computer.

| | |
|---|---|
| **Yours** | `fjell-tools`, `fjell-consistency-check` where it names the demo, `examples/`, the profile, the tutorial with its sidebar entry and verdict row, `README.md`, `quick-start.md`, `sdk/cookbook.md` where it names the demo |
| **Not yours** | `rfcs/ERRATA.md`, `v1-limitations.md`, `v1-readiness.md`, `rfcs/done/`, `releases/`, history pages. Send me the wording. `v1-readiness.md` calls the demo **DONE**, and I will correct that row |

## Order of work

1. **Remove the demo**: `fleet_demo.rs`, its command and help text, its profile, `examples/three-node-fleet/`, the tutorial, and everything A4 names. Search for `fleet-demo`, `fleet_demo`, `three-node`, `fjell-hello`, `multi_node` and `FLEET:`. Records keep their text.
2. **The manifest example** and its test (A1). The fuzz corpus keeps its own copy.
3. **`install` goes** (A2). Leave `publish`: RFC-0.57-010 proposes to remove it and waits for the owner.
4. **`dev run`** (D4, A3).
5. **The check for stopping by name** (D5, A5), with its mutation.

## Take care

- For criterion 2, the second QEMU must be one you started. Stop it by its process id.
- `dev run --trace` needs a time limit. Take it from the smoke profile, and do not write a second number.
- An empty `examples/` or an emptied list can make a check pass over nothing. Look at what each check counted after the removal.

No boot path changes, so a full `test-all` is not needed: run the host tests, `consistency-check --all`, one smoke tier, and the two `dev run` modes.
