# Readiness for 1.0

**Read against the tree at:** 0.57

What version 1.0 was planned to need, and what of it exists. The list was made for version 0.10 (RFC-v0.10-007), and a few rows were added later.

**It does not say how near 1.0 is.** 1.0 is not in view, and new functions come before it ([forward plan](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md)). What a node must be able to do is in the
[requirements](../requirements/requirements-definition.md). [Their status](../requirements/requirements-status.md) shows how much of that is missing, **and no row here asks for it.**

- **DONE** means that it exists, and that a node, the project's tools or a person can use it.
- **IN PROGRESS** means that it is owed, and is not finished.
- **DEFERRED** means that it does not exist, or only as code that nothing uses. The row says what brings it back. *Step 3* is a step of the forward plan.
- **OPEN** means that nobody has a plan for it. One such row stops every release (Gate 5).

At 1.0, every row must be `DONE` or `DEFERRED`.

## What 1.0 means

**The measure** (RFC-v0.15-001 §1): somebody from outside who examines this repository finds out, without reading the source,

- **what 1.0 promises:** the [Direction](../identity/v1-direction.md), the [status of the requirements](../requirements/requirements-status.md) and the [stable interfaces](../abi/policy.md);
- **what it refuses to promise:** the [Non-Goals](./v1-non-goals.md) and [the list below](#what-10-must-not-claim);
- **how to check each promise with a tool:** the last column of the [design rules](../design-rules/), and the [Trust Report](../dev/trust-report.md);
- **how to recover from each failure that is listed:** the [Recovery Guide](../operations/recovery-guide.md).

The same RFC names eight statements. **If one of them is false, 1.0.0 is not released.** No check reads this table. A person answers it, and every row needs a *yes*.

| | Statement | True today? |
|---|---|---|
| 1 | The identity of RFC 061 is in force | Yes. [Direction](../identity/v1-direction.md) |
| 2 | The eight [invariants](../identity/v1-direction.md#permanent-invariants) I1 to I8 hold | **No.** I2, I4, I5 and I8 do not. I1 and I6 do in part |
| 3 | The stable interfaces are fixed | Not before 1.0.0 itself. [Interface Stability](../abi/policy.md) lists them |
| 4 | Every row below has a plan | Yes |
| 5 | The machine that 1.0 is for is supported. Since 0.16 this is the QEMU `virt` machine, and no board (RFC-v0.16-005) | Yes |
| 6 | Each of the eight disasters that RFC-v0.13-005 names has instructions that work | **No.** One failure of a single node is covered ([row 43](./v1-limitations.md#row-43)) |
| 7 | The trust report has six sections, and each holds what it should | **No.** Three do not ([row 61](./v1-limitations.md#row-61)) |
| 8 | It is written down where the key that signs 1.0.0 comes from | **No.** There is no such key yet |

### What 1.0 must not claim

Until somebody has shown it, no page and no release note says of 1.0 that it is or has (RFC-v0.16-005):

- tested on real hardware, or ready to be an industrial gateway in production;
- trust that begins in hardware;
- a recovery from disaster that was practised in full, or a fleet that was tested across real connections;
- safe with more than one processor core;
- compatible with POSIX;
- a service of the SDK that was tested over real messages;
- keys that are erased from memory byte by byte;
- a complete check of the semantic interface.

## Identity

| What | Asked for in | Status | Today |
|---|---|---|---|
| A statement of what Fjell is | RFC 061 §2 | **DONE** | [Direction](../identity/v1-direction.md) |
| Who it is for: A1, A2, A3, and A4 since 0.33 | RFC 061 §3; RFC-0.33-002 | **DONE** | The same page |
| What it will not do | RFC 061 §3.4, §7 | **DONE** | [Non-Goals](./v1-non-goals.md) |
| A guide to all this | RFC-v0.10-006 | **DONE** | [Why Fjell](../intro/why-fjell.md) |
| A second presentation, in another form than text | RFC-0.33-002 D9; RFC-0.34-001 | **DONE** | A node runs `proxy-braille`. No braille display and no braille reader has tried it |
| **A decision on how a person can answer a node** | RFC-0.33-002 D9; [ADR-v0.5-005](../adr/ADR-v0.5-005-proxy-text-no-input.md) | **IN PROGRESS** | Owed since 0.33. The forward plan says that it waits for none of the steps |
| What a person who needs speech, braille or a simpler form cannot do today, in writing | RFC-0.33-002 D6, D9 | **DONE** | [Accessibility and inclusion](./v1-limitations.md#accessibility-and-inclusion--what-does-not-exist-yet). It is read again at every release |

## Interfaces

| What | Asked for in | Status | Today |
|---|---|---|---|
| A list of the stable interfaces, S1 to S9 | RFC-v0.10-002 §2 | **DONE** | [Stability](../abi/policy.md) |
| A level of stability for each of them | RFC-v0.10-002 §3 | **DONE** | The same page |
| A snapshot of them, and a check that compares it with the code | RFC-v0.10-002 §6 | **DONE** | `cargo xtask abi-snapshot --verify`: on every push, and as Gate 4 |
| A number for the version of the SDK, bound to its interfaces | RFC v0.9-001 | **DONE** | `SDK_API_REV`. `cargo xtask dev lint` refuses a manifest that needs a newer one |

## Keys, signatures and measurement

| What | Asked for in | Status | Today |
|---|---|---|---|
| An interface for a hardware root of trust | RFC v0.3-001 | **DONE** | A node uses it, with a stand-in for development whose key is in the source |
| Keyrings, with epochs | RFC v0.3-002 | **DONE** | `attestd` signs with one. Nobody trusts what is in it ([row 6](./v1-limitations.md#row-6)) |
| An attestation record | RFC v0.3-004 | **DONE** | A node makes and signs one. Most of it is marked as absent ([row 13](./v1-limitations.md#row-13)) |
| Ed25519 signatures | RFC-v0.11-002 | **DONE** | The tools on the host use them. No node does |
| Signing of bundles | RFC-v0.11-003 | **DONE** | `cargo xtask sign-bundle`. No release was ever signed with it, and no node checks a signature |
| A rule against older versions | RFC v0.3-003 | **DEFERRED** | The rule and its tests exist. No node can be updated ([row 42](./v1-limitations.md#row-42)). Step 4 |
| Replacing and revoking a key | RFC-v0.11-004 | **DEFERRED** | The record and the table exist as a library that nothing uses ([row 43](./v1-limitations.md#row-43)). Step 3 |
| Protection against repeated messages, and proof that an attestation is fresh | RFC-v0.11-005 | **DEFERRED** | The cache exists as a library that nothing uses, and the record names no nonce. Step 5 |

## Tests and proofs

| What | Asked for in | Status | Today |
|---|---|---|---|
| Tests on the host, 487 or more | — | **DONE** | `cargo xtask host-lib-tests` and `host-bin-tests`, on every push |
| Property tests, 10 or more | RFC v0.6-001 | **DONE** | [Property Tests](../assurance/property-tests.md), on every push. The ten are of a model. Others are of the code that ships |
| Proofs of the rules for capabilities, leases and boot control | RFC-v0.17-002 to -006; RFC-0.57-006 | **DONE** | 32 items, in the targets that a release requires. [Proof policy](../assurance/proofs/proof-gate-policy.md); Gate 10 |
| Builds that can be repeated bit for bit | RFC-v0.10-003; RFC-v0.16-005 | **DONE** | [Reproducible builds](./reproducibility.md), on every push |
| Fuzzing of every decoder that a program on the host can reach | RFC v0.6-003; RFC-0.32-001 | **IN PROGRESS** | Six decoders, each week and before each release. **Those that read the disk at every boot are not among them** ([what is missing](../assurance/property-tests.md#fuzzing)) |
| An audit of `unsafe` that finds no gap | RFC v0.6-004; RFC 060 | **DONE** | [Unsafe code](../assurance/unsafe-charter.md), on every push; Gate 2 |
| An audit of every access to a device | RFC-v0.12-004 | **DONE** | On every push; Gate 3 |
| A whole start in the emulator | — | **DONE** | `smoke-m8`, which needs the chain read back, the attestation checked and `TEST:M8:PASS`, in this order |
| Refusals tested in the emulator, 9 kinds or more | RFC-v0.7.1-002 | **DONE** | A test that cannot run fails. [Tests in the emulator](../internals/qemu-tests.md) |
| Benchmarks, compared with a baseline | RFC-v0.10-004 | **DONE** | `cargo xtask bench --check`, when somebody runs it. The RFC made it a part of `test-all`, and it is not |

## Running it

**Nothing in this group exists.** An operator can do nothing on a node yet.

| What | Asked for in | Status | Today |
|---|---|---|---|
| A demonstration fleet in the emulator | RFC-v0.10-005 | **DEFERRED** | It was removed in 0.57, because it could never pass: its nodes could not reach each other. Step 5 |
| A trust report with six sections | RFC 061 §6 | **DEFERRED** | The command prints six sections. The first three do not say what authority a service has ([row 61](./v1-limitations.md#row-61)) |
| Joining a fleet again that was cut in two | RFC-v0.13-002 | **DEFERRED** | The states and the record exist as a library. Step 5 |
| A playbook for a stolen key | RFC-v0.13-003 | **DEFERRED** | It was never written, and none of its five commands exists. Step 3, because a node trusts no key before that |
| Attesting many nodes again at once | RFC-v0.13-004 | **DEFERRED** | Only the type of the record exists. Step 5 |
| What to do when a rollout fails | RFC-v0.13-004 | **DEFERRED** | A plan can hold a failed stage. Nothing measures the health of a new version, or takes it back. Steps 4 and 5 |
| What to do after a disaster | RFC-v0.13-005 | **DEFERRED** | No procedure was written, and its command does not exist. Step 5 |

## Machines

| What | Asked for in | Status | Today |
|---|---|---|---|
| The QEMU `virt` machine | — | **DONE** | The only one |
| A check of the device tree at the start, against the profile of the board | RFC-v0.12-003 | **DEFERRED** | The kernel checks the header only. The full check is a library that runs in a test, on the tree that QEMU gives. With the first real board |
| A first real board | RFC-v0.12-002 | **DEFERRED** | There is a profile for the VisionFive 2. The kernel does not read it, and no board was ever started ([row 1](./v1-limitations.md#row-1)). Version 2 or later |
| A guide for installing on that board | RFC-v0.12-005 | **DEFERRED** | The page exists and says that its steps do not work. With the board |
| A second kind of processor, ARM64 | RFC 061 §5 P1 | **DEFERRED** | After 1.0 |

## Writing services

| What | Asked for in | Status | Today |
|---|---|---|---|
| An SDK | RFC v0.9-001 | **DONE** | It is used from this repository. It is not on crates.io |
| A format for what a service may do | RFC v0.9-002 | **DONE** | `cargo xtask dev lint` reads it. No node does |
| Typed messages, and a cookbook | RFC-v0.14-003 | **DONE** | [Cookbook](../sdk/cookbook.md) |
| Two modes for finding faults | RFC-v0.14-005 | **DONE** | `cargo xtask dev run --trace` and `--gdb`. The third one, for measurements, was never built |
| A bundle that holds a service | RFC v0.9-004 | **DEFERRED** | The format exists, and nothing builds one. Step 4 |
| A first service written with nothing but the SDK | RFC-v0.14-002 | **DEFERRED** | `fjell-config-sync` exists, and its functions are tested on the host. It never ran on a node ([row 4](./v1-limitations.md#row-4)) |
| A tool that runs one service alone | RFC v0.9-005 | **DEFERRED** | It was removed in 0.57, because it never put the service into the image |
| A place to publish bundles | RFC-v0.14-004 | **DEFERRED** | It was removed in 0.57, because it checked and installed nothing. Step 4 |

## How the project works

| What | Asked for in | Status | Today |
|---|---|---|---|
| A policy for decisions | RFC 000 | **DONE** | [RFC 000](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/000-rfc-lifecycle-policy.md) |
| A charter for unsafe code | RFC v0.6-004 | **DONE** | [Unsafe code](../assurance/unsafe-charter.md) |
| A threat model | RFC-v0.15-002 | **DONE** | [Threat model](../security/threat-model-v1.md). It says for each threat what holds today. Several defences do not exist yet |
| A procedure for releases | RFC-v0.15-003; RFC-v0.21.3-002 | **DONE** | [Releasing a version](./v0-release-cycle.md). Every version since 0.21.3 took it |
| **What 1.0.0 needs in addition:** a rehearsal, and a key of its own with rules for replacing it | RFC-v0.15-003 §2.3, §2.4 | **IN PROGRESS** | [The steps](./release-checklist.md) are written down. Nobody has rehearsed them, and the page about the key does not exist |
| A process for security reports | RFC-v0.15-003 | **DONE** | It was never used ([row 63](./v1-limitations.md#row-63)) |
| A recovery guide | RFC-v0.15-004 | **DONE** | It covers one failure ([row 43](./v1-limitations.md#row-43)). No record says that anybody but its authors has ever followed it ([CHECK-023](../contributing/tests-and-checks.md#what-must-have-a-test)) |
| Non-goals that only an RFC can change | RFC-v0.15-005 | **DONE** | [Non-Goals](./v1-non-goals.md) |
| Branches with long support | — | **DEFERRED** | After 1.0 |
| Rules for a project with several maintainers | — | **DEFERRED** | After 1.0 |

## Summary at 0.56.0

| Status | Count |
|---|---|
| DONE | 36 |
| IN PROGRESS | 3 |
| DEFERRED | 20 |
| OPEN | 0 |

`cargo xtask readiness-check` counts the rows. `consistency-check readiness-summary` holds that this table, and the version in its heading, are right. How the rows changed before 0.57 is in [the record](../history/readiness-record-to-0.57.md).
