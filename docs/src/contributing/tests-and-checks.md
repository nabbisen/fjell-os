# Rules for Tests and Checks

**Status:** Normative — a rule changes only by a decision, never to match the code. The [design rules](../design-rules/) explain the *Today* words.

**Read against the tree at:** 0.57

Fjell OS claims that its evidence can be trusted. So the tests and checks that make the evidence have rules, too. **Most of these rules exist because a check said PASS and had looked
at nothing.** RFC-0.24-001 went through all of them and found five ways in which a check can mislead:

| The check | For example |
|---|---|
| does not look at everything that its name promises | It read a list of folders, and the code had moved |
| looks at something else that usually goes together with it | It reported that a service had succeeded, when a task with a certain number had ended |
| takes a missing input for a good one | It found no recorded digest, recorded one, and passed |
| can be satisfied without the thing being true | It searched for a word, and a comment contained the word |
| reports something that was true once | A report named a version that had been released since |

## What must have a test

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CHECK-021 | **Every boundary of security has a test that tries to cross it,** and is refused. Without one, nobody sees it when the refusal breaks (RFC 042) | **Partly held** | [The tests in the emulator](../internals/qemu-tests.md#negative-tests) try it for capabilities, leases, messages, devices, DMA memory, the policy and presentations. A test on the host tries it for writes to the disk. Since 0.57 a program also tries the memory of the kernel, its own code and the page below its stack ([T26](../security/threat-model-v1.md#t26--a-program-reaches-memory-that-is-not-its-own)), the audit trail without the right (AUD-019) and DMA memory of a size that is not allowed (DMA-005); the broker's refusal before its start is over is tried on the host (BROKER-013). **None tries to reach the memory of another program.** Of the wrong addresses that a program can give to the kernel, six are tried, for `audit_drain` only (MM-VM-010). Nothing compares the boundaries with the tests |
| CHECK-022 | **Every decoder of bytes that come from a disk or from another program is fuzzed.** The target looks for a crash and, where there is an encoder, for bytes that are accepted and do not come out the same (RFC v0.6-003, RFC-0.32-001) | **Partly held** | Every decoder in a library has a target or a written reason, and **a test notices the next one** (`tools/fjell-consistency-check/src/fuzz_decoders.rs`, worked out from the code). Eleven targets; every one with an encoder asks for the same bytes back. **Not held:** a decoder inside a program (the messages with words, the registers of devices), which is not in a library; and a new crash is found by the weekly run, not before a merge ([Fuzzing](../assurance/property-tests.md#fuzzing)) |
| CHECK-023 | **A guide that a person follows is tried by somebody who did not write it,** alone and with nothing but the guide, before it counts as finished. Where they get stuck, the guide is repaired (RFC-v0.12-005, RFC-v0.15-004) | **Not held** | No record says that anybody ever did. The drill of 0.16 called functions on the host, and followed no guide (**E-179**). The quick start and the recovery guide were written again in 0.57 |

## A test must be able to fail

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CHECK-001 | **A new or changed check is seen failing before it is trusted,** on an input that was broken on purpose. That the tool's own unit tests pass does not show it (RFC-v0.22-001; [close-out of the audit](../assurance/instrument-audit-closeout.md)) | **Unchecked** | A reviewer asks for the output |
| CHECK-002 | The failure is the one that was meant. **A compile error is not a failing test** (RFC-0.47-001) | **Unchecked** | A reviewer reads the message |
| CHECK-003 | A test follows from the design rule or the requirement, and not from what the code happens to do | **Unchecked** | One test of a model contradicted STORE-004 for a long time, and nobody noticed (**E-209**). That model is gone (0.57) and the tests of recovery follow STORE-004; **nothing checks the others against their rules** |
| CHECK-004 | A test of a refusal expects one exact error, and looks whether anything changed (RFC 050) | **Partly held** | A wrong error prints `NEG:HARNESS:WRONG_ERROR`, which fails every run. That nothing changed is for the reviewer |
| CHECK-005 | **A line that says PASS is printed by the program that decided it,** is missing when that program fails, and has one author (RFC-v0.23-002, RFC-0.34-002) | **Partly held** | The kernel prints none since 0.57. `SVC_UNAUTHORIZED_READY` is printed by `service-manager` only when it refused a `SERVICE_READY` that claimed to be another image's. **`NEG:SVC:START_TIMEOUT_DETECTED` is no longer printed by anyone**: `neg-test` printed it for its own silent service, and `service-manager`'s own look at a silent service never ran in any tier (nothing registers `svc-timeout` with it, and its deadline counts the messages it has received) |
| CHECK-006 | What only a model shows is not claimed for the code. Something compares the model with the code, or the document says that nothing does | **Held** | [Property Tests](../assurance/property-tests.md) and the [Proof Policy](../assurance/proofs/proof-gate-policy.md) say which is which |

## A check looks at what it claims

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CHECK-007 | **What a check covers is worked out from the repository,** and not from a list that somebody keeps: `git ls-files`, `cargo metadata`, the directory of the test profiles (RFC-0.28-005, RFC-0.29-001) | **Partly held** | The `repo-scope` check fails on a tool that walks the tree in its own way. A list of names inside a tool is for the reviewer |
| CHECK-008 | A check reads the structure and decides by it. It does not search for a piece of text, and a better piece of text is no repair (RFC-0.29-002) | **Partly held** | `readiness-check` still searches a line for `**DONE**` and `**OPEN**`. A row with both counts as done |
| CHECK-009 | **A missing input is a failure,** never an empty success (RFC-v0.21.3-001) | **Partly held** | `readiness-check` passes on an empty page. `abi-snapshot --generate` writes a list of 0 items where it finds no code, and ends with success |
| CHECK-010 | A command refuses an argument that it does not know (RFC-0.35-003, RFC-0.57-009) | **Held** | Every `cargo xtask` command ends with status 2 (`every_command_refuses_an_argument_it_does_not_know_with_nothing_run`) |
| CHECK-011 | A check that cannot run has not passed. It says so (RFC-v0.21.3-002) | **Partly held** | Gate 10 fails without the prover, and Gate 14 without mdBook. `test-all` without QEMU says `SKIP` for each tier that did not run, and ends with **status 3 and a last line, `NOT COMPLETE`**, that names how many did not (`--no-qemu`, asked for, still ends with 0). A release needs a run without a `SKIP`, and a person looks for that |
| CHECK-012 | Every check ends with a line that has its name in it, whether it passed or failed (RFC-0.30-002) | **Held** | `consistency-check` prints the name of each part before it runs |
| CHECK-013 | **A PASS says what it does not cover,** where a reader could expect more (RFC-0.45-003) | **Unchecked** | `rfc-evidence` and `errata-limitations` do. For a new check, a reviewer asks. `NEG:MMIO:RIGHTS_CHECK` and `NEG:DMA:RIGHTS_CHECK` promised too much and no longer do: each now asks a capability of the right kind that holds no right (`PermissionDenied`), and the refusal of the wrong **kind** has its own line (`WRONG_KIND_REFUSED`) |
| CHECK-014 | An exception has a name and a reason in the code. It is reported, and it fails the check when it is no longer needed (RFC-0.45-003) | **Partly held** | Every list of exceptions has a reason for each entry. Two of them, in `threat-model` and `capability-topology`, only print a note when an entry can go |
| CHECK-015 | What is found wrong with a check while it is being accepted is repaired first (close-out of the audit) | **Unchecked** | |

## Evidence is kept, and stays what it was

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CHECK-016 | An RFC that says *Implemented* names evidence that the next test run cannot change (RFC-0.45-003, RFC-0.56-006) | **Partly held** | The `rfc-evidence` check, for RFCs from 0.45 on |
| CHECK-017 | A log that a document cites is committed, and says which commit, command and tools it comes from (RFC-0.27-004) | **Held** | The `evidence` check reads the form. Nothing can tell whether it is true |
| CHECK-018 | If the build was changed to get a log, the log's description says how (RFC-0.27-004) | **Held** | `evidence promote` asks, and has no default (`the_command_the_report_prints_has_the_tools_shape_and_cannot_assert_an_answer_nobody_chose`) |
| CHECK-019 | **Lost evidence is marked as lost.** It is never replaced by a similar run (RFC-0.27-004) | **Unchecked** | |
| CHECK-020 | A log shows that a run took place. Whoever cites it has to read it correctly (RFC-0.27-004) | **Unchecked** | |

*To run the tests, see [Local Development](../internals/local-development.md). To add one in the emulator, see [Tests in the Emulator](../internals/qemu-tests.md).*
