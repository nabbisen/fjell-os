# Designs That Were Not Built

**Read against the tree at:** 0.57

Between 0.2 and 0.15 the project designed much more than it built. Many RFCs of that time describe a whole function, and what was made of it is a data format with tests on the host. **These RFCs were marked *Implemented*
all the same** (Errata **E-205**).

This page names the parts that are missing. So nobody has to take such an RFC for a description of the system, and no design is forgotten.

- **Nothing here is cancelled, and nothing here is promised.**
- *Where it stands* says who asks for it today. *Step 3* is a step of the [forward plan](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md). *No step* means that a requirement or a design rule asks for it, and
  the plan does not say when. **Open** means that no requirement asks for it: the project owner decides whether it is wanted.
- *Design* names the [RFC](https://github.com/nabbisen/fjell-os/tree/main/rfcs/done). *T-30 to T-33* are the threats that this RFC found for its own function. See [the last section](#if-you-build-one-of-these).

## Trusting what runs

| What was designed | What exists today | Where it stands | Design |
|---|---|---|---|
| **A node checks a release, its policy and its system image** before it uses them. What holds the keys can be exchanged: software, or a security chip | An interface and a development provider (`fjell-trust-provider`). Only `attestd` signs with it. `verifyd` answers every request *refused* | Step 3 | 012, v0.3-001 (T-30 to T-33) |
| **A key is installed only with the signature of a superior key.** The list of keys is stored | `fjell-keyring`, a library. It looks at the algorithm and the epoch, and asks for no signature. Nothing stores the list | Step 3; [rules](../design-rules/trust-and-recovery.md#keys) KEY-003 to KEY-005 | v0.3-002 (T-34 to T-38) |
| **A node gets its first trusted key** from a station in the factory, or has it in hardware, and can prove which one it is | A command for development, whose key reaches no node (E-212) | No step; rules KEY-011 to KEY-014 | v0.17-001 |
| **The broker reads its rules from a signed policy.** When a grant is revoked, what was given on from it ends too | The rules are part of the broker's code, and it revokes one grant at a time | Step 3 for the policy. No step for the rest: rule LEASE-004 | 040 |
| **An older release is refused**, when it arrives and again at each start | The record and the comparison, tested on the host. No service uses them | Step 4. [When one may run again](../design-rules/trust-and-recovery.md#not-decided-when-a-node-may-run-an-older-release-again) is not decided | v0.3-003 (T-40 to T-44) |
| **Somebody outside asks for an attestation, and sends a number that must come back.** A repeated answer is noticed | The record has a place for the number, and marks it as absent. No program uses the library `fjell-replay-cache` | Step 5 | v0.3-004, v0.11-005 (T-50 to T-53) |
| **A lost or stolen key is revoked** on every node. The first key can be replaced, and this is practised | A table of revoked keys that nothing asks. No command, no instructions, no drill | No step; rules KEY-006 to KEY-010 | v0.11-004, v0.13-003, v0.15-003 |
| **A reviewed library replaces the cryptography that was written here** | `fjell-sxt-crypto`, for development only. One defect that the RFC calls repaired is still there: a very long input to the key derivation is cut off without a word | With step 5; rule CRYPTO-001 | v0.7.3-002, v0.4-003 |

## Reaching a node

| What was designed | What exists today | Where it stands | Design |
|---|---|---|---|
| **Packets move, sessions open, and TLS 1.3 protects them** | `driver-virtio-net` finds the device and moves nothing. `netd` does nothing. `secure-transportd` has no handshake | Step 5 | v0.4-001 (T-60 to T-64), v0.4-002 (T-70 to T-74), v0.4-003 (T-80 to T-85), v0.7.3-001 |
| **An operator has the description of a new release fetched.** The node stages the release, and the operator confirms it | `upgraded` asks for the description, and nothing comes | Steps 4 and 5 | v0.4-004 (T-90 to T-95) |
| **Diagnostics leave the node**, without what must stay private | `diagnosticsd` builds a bundle in memory, from a list of allowed fields | Step 5 | v0.4-005 (T-100 to T-104) |

## Boards and processors

| What was designed | What exists today | Where it stands | Design |
|---|---|---|---|
| **A signed description of the board is read at the start**, and decides about the drivers | `devmgr` prints a table that is built into it | No step; FR-SVC-002 | v0.5-001 (T-110 to T-113) |
| **The profile of a board is made from its device tree** on the host, by fixed rules | One profile, written by hand, which nothing reads | With the first real board | v0.5-002 (T-120 to T-122) |
| **A node that is started on the wrong board notices it** | A library that checks a small part of a device tree, and that nothing calls. The kernel looks at the header only | With the first real board | v0.12-003 |
| **One kernel for RISC-V and ARM64** | Three small crates that the kernel does not use | After the first real board: P1 of the [direction](../identity/v1-direction.md), and N18 | v0.5-003 (T-130) |
| **A real board starts a hundred times**, set up by somebody who did not build the system | A [page](../deployment/starfive-visionfive2.md) about the board that was chosen. None was ever started | Later in the plan, without an order | v0.12-001, v0.12-004, v0.12-005 |
| **A node is taken out of service.** Its state is removed for good, and what has to stay as evidence is exported first | Nothing. No command erases a node, and nothing leaves one | No step | v0.12-005 |
| **The call for platform data names the device regions.** Only a task with a capability for a region learns its address | The call gives an address to every task. A number is kept free for the second call | No step. **This design would remove [row 54](../releasing/v1-limitations.md#row-54)** | v0.7.5-001 |

## Showing something to a person

| What was designed | What exists today | Where it stands | Design |
|---|---|---|---|
| **A flood of messages cannot hide a critical one**, and one sender cannot use up what a person can take in | The code, in `proxy-text`. Nothing calls it | No step; rule [PROXY-006](../design-rules/semantic.md#presentations), [row 67](../releasing/v1-limitations.md#row-67) | v0.5-005 (T-150 to T-152) |
| **A presentation and the stream agree on the version of the catalogue** before the first message | Version 1, frozen, and held by a check | **Open**. It is needed when there is a version 2 | v0.5-004 (T-140 to T-142) |
| **Services publish through functions that are generated** from one file | Twenty functions, written by hand. A service cannot use them, because they need the standard library | **Open** | v0.9-003, v0.14-003 |

## Many nodes

The [direction](../identity/v1-direction.md) calls Fjell a system for *edge and fleet nodes*, and [ADR-0.55-001](../adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md) counts on a fleet that
is managed from outside. **No requirement describes one, and no step of the plan reaches one.**

| What was designed | What exists today | Where it stands | Design |
|---|---|---|---|
| **A node can prove who it is** | A format, and the rules for it. Asked whether a node belongs to a fleet, they always answer *not validated* | **Open** | v0.7-001, v0.7.2-003 (T-160 to T-164) |
| **Snapshots of a node are made, signed, sent and compared** | The format and its digest. `snapshotd` does nothing | Making them: no step, rules [SNAP-001 to SNAP-010](../design-rules/trust-and-recovery.md#snapshots). Exchanging them: **Open** | v0.7-002, v0.7.2-002 (T-170 to T-176) |
| **A node sums up its measurements and its release** for another node | The format. `summaryd` is in no image | **Open** | v0.7-003 (T-180 to T-184) |
| **Nodes go on working without a connection, and rules merge what they changed** | The rules, as a library. `syncd` does nothing | **Open** | v0.7-004, v0.7.1-003, v0.7.2-001 (T-190 to T-194) |
| **A fleet**: who belongs to it, what it may do, a release brought out in stages, recovery, and what a part that is cut off may decide | The formats and rules, tested on the host ([Fleet](../architecture/fleet.md)) | **Open** | v0.8-001 to v0.8-005 (T-200 to T-246), v0.10-005, v0.13-001 to v0.13-005, v0.16-002 |

## Writing and installing a service

| What was designed | What exists today | Where it stands | Design |
|---|---|---|---|
| **Every service says in a manifest which authority it needs**, and this is compared with what it gets | The format, `cargo xtask dev lint`, and one example. The format cannot say [why, or for which capability](../sdk/cap-manifest.md#what-is-missing), a right is needed | No step; FR-SEC-001 | v0.9-002 |
| **Every part of the SDK has a promise of stability**, and a check holds the stable ones | Comments in `fjell-sdk`. The check notices each change, whatever was promised | [Interface Stability](../abi/policy.md) | v0.9-001 |
| **One service is installed by itself** from a signed bundle, an older one is refused, and a folder keeps the bundles | Signing and checking a file on the host. The commands for the rest were removed in 0.57, because they only pretended | **Open** | v0.9-004, v0.14-004 (T-250 to T-255) |
| **A service that was written outside the project runs on a node** | `fjell-config-sync`, a library that is tested on the host | N21 of the [non-goals](../releasing/v1-non-goals.md), [row 4](../releasing/v1-limitations.md#row-4) | v0.14-002, v0.16-007 |
| **Speed is measured on a running node** and compared with the last release | Library code is measured on the host | No step; NFR-PERF-001 | v0.9-005, v0.10-004 |

## Authority, memory and evidence

| What was designed | What exists today | Where it stands | Design |
|---|---|---|---|
| **A service is told that a capability of its own is dead**, so that it can free the place | It finds out when the next use fails | No step | 032 |
| **A lease ends by itself at a set time** | A lease ends when it is revoked, or with its task | No step; FR-SEC-002 | v0.7.4-003 |
| **A service that is not ready in time, or that faults, is found and recorded** | `service-manager` does it for services that are registered with it, and prints a line. Only test services ever are | No step; [row 56](../releasing/v1-limitations.md#row-56) | 058 |
| **DMA memory waits until its device has stopped.** Each region belongs to a device and to a lease | It is zeroed and freed at once | No step; rule [DMA-002](../design-rules/kernel.md#dma), [row 53](../releasing/v1-limitations.md#row-53) | 036, v0.7.4-001 |
| **Each important event can be seen in every place that needs it:** the audit trail, the store, a snapshot, the semantic stream | [The table](../design-rules/audit.md#what-must-be-visible-and-where) says for each event where it can be seen today. Hardly any can | Step 1, in part | 041 |

## Promises that no later RFC took up

Each stands in an RFC as *later*, *deferred* or *a follow-up*, and nobody came back to it.

| Promise | Made in |
|---|---|
| **A message that can be left without waiting for the receiver.** In 0.27 the need was found to be real, and was left to an RFC of its own | RFC-0.27-002 |
| A clock that can be trusted, for everything that expires | v0.3-002, v0.8-003 |
| Replacing the first trusted key; handing a fleet over from one root key to the next | v0.3-002, v0.8-001 |
| A signed record when a node changes to another release channel | v0.3-003 |
| What the policy says, as a part of the attestation | v0.3-004 |
| A log of freshness checks that is signed and survives a restart | v0.11-005 |
| A key that may sign services and nothing else | v0.9-004 |
| Interrupt priorities that can change; a download that goes on where it stopped | v0.4-001, v0.4-004 |
| Making the log of the store shorter; damage that the disk itself reports | v0.6-002 |
| A map of each task's memory, to check the addresses that it gives to the kernel | v0.7.4-002 |
| An IOMMU | 035, 036 |
| How long audit records are kept, their encryption, and sending them away | 041 |

## Replaced, and not lost

Six RFCs set the goals of a whole release: v0.10-001, v0.11-001, v0.12-001, v0.13-001, v0.14-001 and v0.15-001. What was not reached of them is in the tables above. **The last one also says what 1.0 means**, and that is in
[Readiness for 1.0](../releasing/v1-readiness.md#what-10-means).

Some RFCs describe tools and CI jobs under names that do not exist: v0.6-001, v0.6-004, v0.7.1-001, v0.7.1-002, v0.7.5-001, v0.10-003 and v0.10-006. Other tools do this work today. [Local Development](../internals/local-development.md) and
[Releasing a Version](../releasing/v0-release-cycle.md) name them.

**The same holds for tests.** RFCs v0.3 to v0.15 name about 240 marker lines (`NEG:…`, `SMOKE:…`) and 280 tests, and some 50 of them were ever written under that name. The first sixty RFCs name 108, and 41 exist. Most of the others have a successor with another name, or belong to a part that was never built. **These got lost:** the tests for evidence (RFC 041, RFC 042), for a wrong address (RFC 039),
for reading the audit trail without the right (RFC 039, RFC 054), for the broker before its start is over (RFC 040), and for DMA memory: its size, the right to take it back, and a full table (RFC 036, RFC 052). [CHECK-021](../contributing/tests-and-checks.md) says what is missing today. And the written decision on the release 0.2.12, which RFC 059 asks for, is nowhere to be found.

## The libraries that wait

Some of these designs have a library already. **No service uses it, or uses the part named here, so nobody noticed what follows.** The libraries were read on 2026-12-31, and the first eight rows were seen by running their code.

| Library | What happens when it is used as it is |
|---|---|
| `fjell-fleet-format`, the roster | **A node that is removed, added again and removed once more stays a member.** The call says that it removed it |
| `fjell-fleet-format`, the policy | `permits` does not look at the condition of a statement. What is allowed *in a maintenance window* is allowed always. And the first statement about an action decides, so a denial that follows a permission does nothing |
| `fjell-fleet-format`, the rollout plan | Once somebody calls a stage confirmed, the next one begins. Nobody asks whether the plan is *frozen*, whether a person approved, how long to wait, or how many nodes answered |
| `fjell-replay-cache`, the questions | After 256 questions no other can be asked, although each was answered, until the caller clears the table. When 256 are open, a new one throws an open one away, and the node that answers it in time is refused |
| `fjell-replay-cache`, the records | A record from before the window is *outside the window* each time that it comes. RFC-v0.11-005 accepts such a record, so it would be accepted without end |
| `fjell-bundle-format` | **`verify_bundle` never looks at the program.** It compares the digest with the header only, so a bundle whose program was exchanged passes. The test for this case changes the header instead |
| `fjell-keyring`, the revoked keys | A revocation is accepted whatever its signature is. A key that the table does not know cannot be revoked, and after 64 keys a new one is left out without a word |
| `fjell-sxt-crypto`, the handshake | A handshake that has failed after the check of the certificate can still be finished, and then counts as *established* |
| `fjell-fleet-sync` | The manifests and the naming of a coordinator have a place for a signature. Nothing encodes, signs or verifies them |
| `fjell-verify-format`, `fjell-snapshot-format` | A signature is one fixed text, and whoever writes it is *verified*. Three digests of a snapshot are fixed texts, too |
| `fjell-dtb-validate` | It reads where the memory is, and compares it with nothing. One device of the kind `virtio,mmio` counts for all that the board must have. It looks for overlaps in the table of the board, and not in the device tree |

**All of them have tests, and all of the tests pass.** A library that nobody uses is a draft. Who builds the function repairs its library first, or writes another one.

## If you build one of these

1. **Start from a requirement, or from a decision of the project owner, and write a new RFC.** The old one is an input. What it says about calls and messages is out of date: today a message has four words and carries no capability, and
   authority reaches a task in [two ways only](../design-rules/authority.md#capabilities).
2. **Answer its threats.** RFCs v0.3 to v0.9 name 117 threats to their own functions, `T-30` to `T-255`. The [threat model](../security/threat-model-v1.md) has only those that concern what exists today. The new RFC says for each one how it is
   met, or why it does not apply, and moves what is real into the threat model.
3. Keep to the [design rules](../design-rules/). Many of them wait for exactly these functions, and say *Not built*. For everything that arrives from another computer, or leaves for one, begin with
   [what comes from outside, and what leaves](../design-rules/trust-and-recovery.md#what-comes-from-outside-and-what-leaves). For a fleet, go on with [several nodes](../design-rules/trust-and-recovery.md#several-nodes).
4. When it works on a node, remove its row here in the same commit.
