# Developer Handoff — RFC-0.57-009

**Governing RFC:** [RFC-0.57-009](../../accepted/RFC-0.57-009-a-demo-that-cannot-pass-is-not-kept.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-29. What follows is the order as it was given, and no task any more.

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

## Review — 2026-12-29: accepted, with one follow-up

All seven criteria hold. Your readings of "the last line of a good boot" and of comment lines stand, and deleting the unreachable `dev run` in `dev.rs` was right.

**Corrected by the architect, in the review commit:**

- `dev run --gdb` said "listening on port 1234" while another program held that port on IPv6 only. It took that listener for QEMU's. It now asks the listening table before it starts QEMU, and refuses.
- Ctrl-C left the blank disk in the temporary directory, because no destructor runs then. The file's name is now removed as soon as QEMU has it open.
- `process-by-name` did not know `ps -C <name>`, `ps -eo`, `ps -A` or `fuser`. It does now. `ps -p <pid>` stays allowed.
- `v1-limitations.md` row 30, `v1-readiness.md`, E-184. The readiness row is **DEFERRED** and not *REMOVED*: that page allows only DONE and DEFERRED at the tag, and the demo is to return.

**Follow-up, before RFC-0.57-010:** `crates/fjell-dev-harness` lost its last user of the QEMU half with your deletion. `QemuBuilder`, `QemuHandle` and `DevRunConfig` are called by nothing but their own tests, and the crate's
opening text describes a `dev run --svc` that is refused, a bundle build that does not exist, and a frozen disk that nothing enforces. A4's rule applies: remove them. Keep `check_log_for_marker` where `dev log-check` uses it; if that is all
that remains, move it into `fjell-tools` and remove the crate. Search again after the removal, and look at which counts move. Send it with the RFC-0.57-010 review request.

**For your commit script:** both of your wrong commits had one cause, a script that went on after a step failed. Stop at the first non-zero exit status.
