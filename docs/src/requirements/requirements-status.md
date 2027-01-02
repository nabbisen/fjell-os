# Requirements Status

**Read against the tree at:** 0.57

How far the system meets each [requirement](./requirements-definition.md) today. **This is the one page that says so.**

| Word | Meaning |
|---|---|
| **Met** | The tree does it |
| **Partly met** | Some of it is done, and the row says what is missing |
| **Not met** | A node does not do what the requirement asks. What exists towards it is named |
| **Not shown** | Nobody has tried it, so nobody knows |

- *Row 42* means row 42 of [Known Limitations](../releasing/v1-limitations.md#row-42), which has the details.
- *In the plan* names a step of the [forward plan](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md), or says there is none.
- A requirement that is not met stays a requirement. Only the project owner can withdraw one.

## Every requirement

### Design principles

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [§2.1](./requirements-definition.md#21-memory-safe-by-design) Memory-Safe by Design | **Met** | The kernel and every service are Rust, apart from the few lines of assembly that enter the kernel and a trap. Each `unsafe` site carries a reason and a category, and a tool fails on one that does not | — | — |
| [§2.2](./requirements-definition.md#22-verifiable-core) Verifiable Core | **Partly met** | Three things are proved: capability rights, lease revocation, and the boot decision with its interrupted writes | Memory permissions, IPC and the scheduler have tests and no proof. **Process isolation has neither**: no test tries to reach the kernel's memory from a program (T26) | no step yet |
| [§2.3](./requirements-definition.md#23-microkernel--user-space-services) Microkernel & User-Space Services | **Met** | No driver, file system, network stack, audit or configuration service is in the kernel: each is a program of its own (`crates/drivers`, `crates/services`), and [Kernel](../design-rules/kernel.md) has the rules for what the kernel leaves to them | — | — |
| [§2.4](./requirements-definition.md#24-capability-based-security) Capability-Based Security | **Partly met** | There is no root. Each call that reaches a resource names a capability, except two. A capability reaches a task when the task is created, or from the broker while it answers that task's request ([ADR-0.57-001](../adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md)) | Writing to the console and reading the address of the virtio region need no capability (row 54). A piece of stored state has no capability: `storaged` decides by which image is asking | no step yet |
| [§2.5](./requirements-definition.md#25-minimalist-unix-reinterpretation) Minimalist Unix Reinterpretation | **Partly met** | State, event and intent nodes are typed, checked and delivered to presentations | The event stream does not carry the audit trail or later failures: only the boot writes nodes | step 1, in part |
| [§2.6](./requirements-definition.md#26-abdd-as-architecture) ABDD as Architecture | **Partly met** | No service draws. Two presentations in user space render the same nodes, one as text and one as braille cells | No speech, no simplified presentation, and no way for a person to answer (row 8) | beside the steps; speech later |

### Kernel

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [FR-KRN-001](./requirements-definition.md#fr-krn-001-minimal-microkernel) Minimal Microkernel | **Met** | The kernel does the ten listed duties and nothing else ([Kernel](../external-design/kernel.md)) | — | — |
| [FR-KRN-002](./requirements-definition.md#fr-krn-002-address-space-isolation) Address-Space Isolation | **Partly met** | Each task has its own page table, and no call maps another task's memory. A test program tries the kernel's memory and is stopped (T26) | A device does not go through that table. There is no IOMMU, so a service that controls a device can make it read or write any memory (row 53) | no step yet |
| [FR-KRN-003](./requirements-definition.md#fr-krn-003-capability-management) Capability Management | **Partly met** | Capabilities are kernel objects and cannot be forged. They cover endpoints, device regions, interrupts, DMA, tasks, leases, the audit ring, reboot and the clock. A copy can be narrowed, and keeps the lease of its original. Revoking the lease ends them all | None for a file, a piece of state or ordinary memory. Only endpoint capabilities can be given to another task | step 2, in part |
| [FR-KRN-004](./requirements-definition.md#fr-krn-004-ipc) IPC | **Partly met** | Send, receive and call are checked. A message is a label and up to four words. A revoked lease wakes a blocked caller | Large data moves 32 bytes at a time (row 28). A caller of a service that has died waits for ever (row 55) | step 2, in part |
| [FR-KRN-005](./requirements-definition.md#fr-krn-005-scheduling) Scheduling | **Partly met** | A small scheduler: a queue for each priority level, first in first out, and an idle task | Every service runs at one priority. Service type and power state play no part. No history is recorded. **A service that never yields keeps the processor (row 52)** | no step yet |
| [FR-KRN-006](./requirements-definition.md#fr-krn-006-power-state-integration) Power-State Integration | **Partly met** | The processor sleeps while no task can run | No device suspend, no suspended service, no wake-up events, no power events (row 48) | no step yet |
| [FR-KRN-007](./requirements-definition.md#fr-krn-007-use-of-hardware-protection-mechanisms) Use of Hardware Protection Mechanisms | **Partly met** | Page protection, with no page both writable and executable today | One PMP entry opens all memory; no IOMMU (row 53); the mapper does not itself refuse a writable, executable page (row 46); no secure boot | later: a hardware root of trust. PMP and IOMMU: no step yet |

### Boot and image management

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [FR-BOOT-001](./requirements-definition.md#fr-boot-001-verifiable-boot) Verifiable Boot | **Not met** | The kernel measures the service images it starts | Nothing compares the measurement or refuses an image. The kernel and the configuration are not measured (rows 14, 50) | step 3 |
| [FR-BOOT-002](./requirements-definition.md#fr-boot-002-minimal-initial-services) Minimal Initial Services | **Not met** | The order is fixed and written down | The set is not minimal: every boot starts every service, those that do nothing included (row 48) | no step yet |
| [FR-BOOT-003](./requirements-definition.md#fr-boot-003-atomic-upgrade) Atomic Upgrade | **Not met** | The boot-control block, its proved handling of interrupted writes, and the rollback rule | Nothing writes a second image, and nothing chooses between two (row 42) | step 4 |

### User-space services

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [FR-SVC-001](./requirements-definition.md#fr-svc-001-user-space-drivers) User-Space Drivers | **Partly met** | The serial driver and the block driver (inside `storaged`) are user-space tasks | No driver can be restarted (row 56) | no step yet |
| [FR-SVC-002](./requirements-definition.md#fr-svc-002-device-manager) Device Manager | **Not met** | `devmgr` lists the board profile built into it | It discovers nothing, assigns nothing, starts no driver and detects no fault (row 48) | no step yet |
| [FR-SVC-003](./requirements-definition.md#fr-svc-003-filesystem-service) Filesystem Service | **Partly met** | `storaged` serves the boot-control area and the state area, each writer limited to its own sectors | No read-only system area, no temporary area, no configuration area, no audit-log area (row 48) | step 1 for the audit log; the others, no step yet |
| [FR-SVC-004](./requirements-definition.md#fr-svc-004-append-only-state-store) Append-Only State Store | **Partly met** | The store has a defined layout and two superblock copies. Every boot reads and judges it before writing | Nothing is added after the first record. Audit records and configuration history are not stored (row 37). Damage is detected, tampering is not (row 50). No export (row 51) | step 1, in part |
| [FR-SVC-005](./requirements-definition.md#fr-svc-005-configuration-management-service) Configuration Management Service | **Not met** | `configd` checks a manifest compiled into it | It loads, compares, applies and records nothing (row 48) | no step yet |
| [FR-SVC-006](./requirements-definition.md#fr-svc-006-single-binary-basic-userland) Single-Binary Basic Userland | **Not met** | — | There is no command on a node and no way to enter one (row 57) | no step yet |

### Audit and observability

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [FR-AUD-001](./requirements-definition.md#fr-aud-001-continuous-audit-api) Continuous Audit API | **Partly met** | `auditd` takes the records out of the audit ring, with a capability that allows only that, and prints every one | Nothing answers a question about services, tasks, capabilities, memory, connections, devices, configuration, power or the image (row 51) | no step yet |
| [FR-AUD-002](./requirements-definition.md#fr-aud-002-plain-text-state-export) Plain-Text State Export | **Not met** | The console text is readable, for one boot | No export (row 51) | no step yet |
| [FR-AUD-003](./requirements-definition.md#fr-aud-003-audit-of-permission-delegation) Audit of Permission Delegation | **Partly met** | Copying, narrowing, installing, dropping and revoking are recorded | The capabilities a task is created with are not (row 45) | step 1, in part |
| [FR-AUD-004](./requirements-definition.md#fr-aud-004-audit-of-configuration-changes) Audit of Configuration Changes | **Not met** | — | There is no configuration to change (row 48) | no step yet |
| [FR-AUD-005](./requirements-definition.md#fr-aud-005-audit-of-fault-events) Audit of Fault Events | **Partly met** | Task faults, some refused messages, and unknown calls are recorded | Restarts and device faults have no event. Many denials are not recorded (row 11) | step 1, in part |

### Semantic streams

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [FR-SEM-001](./requirements-definition.md#fr-sem-001-intent-stream) Intent Stream | **Partly met** | Nodes for information, confirmation, warning, error recovery, action, inspection and export, each with its actions, needed rights, consequences and severity | No node asks for a value, shows progress, or says why something cannot be done | no step yet |
| [FR-SEM-002](./requirements-definition.md#fr-sem-002-presentation-proxy-boundary) Presentation Proxy Boundary | **Partly met** | A presentation asks the stream for its next message, and the kernel says who is asking | Nothing outside the node can connect (row 25) | step 5, in part |
| [FR-SEM-003](./requirements-definition.md#fr-sem-003-personal-proxy-support) Personal Proxy Support | **Partly met** | Nodes carry meaning and no layout, so a proxy could adapt them to a person | No presentation adapts to anyone | no step yet |
| [FR-SEM-004](./requirements-definition.md#fr-sem-004-authentication-and-integrity-of-semantic-streams) Authentication and Integrity of Semantic Streams | **Not met** | What a presentation may do is decided from the kernel's word on who it is | No signature, no sequence check, no replay check, no session (row 49) | no step yet |
| [FR-SEM-005](./requirements-definition.md#fr-sem-005-ui-independent-operations) UI-Independent Operations | **Partly met** | Output does not depend on a GUI | No operation can be performed through a console, an interface, a tool or a presentation (rows 8, 57) | beside the steps |

### Security

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [FR-SEC-001](./requirements-definition.md#fr-sec-001-least-privilege-execution) Least-Privilege Execution | **Partly met** | What each image receives is written in one place in the kernel, and a check compares each right with the calls of the program. The broker refuses by default | Every program may report that it is ready, and most never do. Nothing compares the rules of the broker with what a service needs (row 58) | no step yet |
| [FR-SEC-002](./requirements-definition.md#fr-sec-002-explicit-delegation-of-privileges) Explicit Delegation of Privileges | **Partly met** | No capability moves without a kernel call. An installed one is bound to a lease that can be revoked, and is recorded | The record has no expiry and no condition. Grants at creation are not recorded (row 45) | step 1, in part |
| [FR-SEC-003](./requirements-definition.md#fr-sec-003-sandboxing) Sandboxing | **Partly met** | Each service has its own address space and its own capability table | Four programs can reach all eight virtio devices: `storaged`, `driver-virtio-net`, the test program, and `init` during the start. A device can reach any memory (rows 53, 58) | no step yet |
| [FR-SEC-004](./requirements-definition.md#fr-sec-004-fail-securely) Fail Securely | **Partly met** | A refused permission grants nothing. A store or a boot-control copy that is not understood is not overwritten | No configuration or update is validated. Many refusals leave no record (row 11) | steps 1, 3 and 4 |

### Developers

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [FR-DEV-001](./requirements-definition.md#fr-dev-001-service-development-sdk) Service Development SDK | **Partly met** | Calls, messages, the receive-and-answer loop, error types, the node catalogue | No interface for storage, audit events, configuration, receiving a capability, or tests (row 47) | no step yet |
| [FR-DEV-002](./requirements-definition.md#fr-dev-002-semantic-stream-schemas) Semantic Stream Schemas | **Met** | The node schemas are published, versioned and checked by the build ([Semantic catalog](../api/semantic-catalog.md)) | — | — |
| [FR-DEV-003](./requirements-definition.md#fr-dev-003-verifiable-interface-definitions) Verifiable Interface Definitions | **Partly met** | Typed format crates and a snapshot of the public interface, for messages, capabilities, calls and audit records | None for configuration | no step yet |

### Security qualities

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [NFR-SEC-001](./requirements-definition.md#nfr-sec-001-default-deny) Default Deny | **Partly met** | A call without the right capability is refused, and so is a request to the broker that no rule allows | Two calls need no capability (row 54). No configuration is checked | no step yet |
| [NFR-SEC-002](./requirements-definition.md#nfr-sec-002-minimize-attack-surface) Minimize Attack Surface | **Met** | The kernel has none of the six things listed, and no third-party code: `crates/fjell-kernel/Cargo.toml` names only this project's own crates | — | — |
| [NFR-SEC-003](./requirements-definition.md#nfr-sec-003-tamper-detection) Tamper Detection | **Not met** | The state store detects damage | Nothing detects tampering with the image, the configuration, the audit trail or the store (row 50) | steps 1 and 3 |
| [NFR-SEC-004](./requirements-definition.md#nfr-sec-004-auditability) Auditability | **Partly met** | Security events can be followed on the console, during one boot | Nothing survives a power cycle (row 37). Several privileged operations leave no record (row 45) | step 1 |

### Reliability and availability

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [NFR-REL-001](./requirements-definition.md#nfr-rel-001-fault-isolation) Fault Isolation | **Partly met** | A service that faults ends alone | A service that never yields stops the node (row 52). A device can overwrite the kernel (row 53) | no step yet |
| [NFR-REL-002](./requirements-definition.md#nfr-rel-002-restartability) Restartability | **Partly met** | `service-manager` can restart a failed service | It does so for one test service and no other (row 56) | no step yet |
| [NFR-REL-003](./requirements-definition.md#nfr-rel-003-update-resilience) Update Resilience | **Not met** | An interrupted boot-control write leaves a usable copy | There is no update to interrupt (row 42) | step 4 |
| [NFR-REL-004](./requirements-definition.md#nfr-rel-004-long-term-operation) Long-Term Operation | **Not shown** | — | No long run has been made | no step yet |

### Verification

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [NFR-VER-001](./requirements-definition.md#nfr-ver-001-limited-verification-scope) Limited Verification Scope | **Met** | The proofs cover the kernel's authority rules and the boot decision, and stop there (`verification/verus`; [Proof Policy](../assurance/proofs/proof-gate-policy.md)) | — | — |
| [NFR-VER-002](./requirements-definition.md#nfr-ver-002-traceability-between-specification-and-implementation) Traceability Between Specification and Implementation | **Met** | Each proof names the shipped code it stands for, its obligations, and the tests that tie the two. A tool (`verus-check`) refuses a name that no longer exists. The proofs are of a model of the code, not of the code itself | — | — |
| [NFR-VER-003](./requirements-definition.md#nfr-ver-003-simple-state-transitions) Simple State Transitions | **Partly met** | The states are explicit types: a slot for a capability (`CapSlotState`), a lease (`LeaseState`), a task and what it waits for (`TaskState`, `BlockReason`), and the two boot slots (`SlotState`). Which slot boots is decided by one function, and that is proved | The state of a task is set at 19 places in seven files of the kernel. No place says which change is allowed, and nothing would refuse a wrong one | no step yet |

### Maintainability

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [NFR-MNT-001](./requirements-definition.md#nfr-mnt-001-small-boundaries) Small Boundaries | **Met** | One responsibility per crate, with the public interface held by a snapshot (`abi-snapshot`) | — | — |
| [NFR-MNT-002](./requirements-definition.md#nfr-mnt-002-declarative-configuration) Declarative Configuration | **Not met** | — | There is no configuration text on a node (row 48) | no step yet |
| [NFR-MNT-003](./requirements-definition.md#nfr-mnt-003-control-of-dependencies) Control of Dependencies | **Met** | The kernel, `init`, `auditd` and `configd` use no third-party code. No check holds this | — | — |
| [NFR-MNT-004](./requirements-definition.md#nfr-mnt-004-documentation-first) Documentation First | **Met** | This book, [the decision records](../adr/) and the RFCs (`rfcs/done`) | — | — |

### Performance

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [NFR-PERF-001](./requirements-definition.md#nfr-perf-001-low-overhead-ipc) Low-Overhead IPC | **Partly met** | Small messages travel in registers | The cost has never been measured on a node. Large data is slow (row 28) | step 2, in part |
| [NFR-PERF-002](./requirements-definition.md#nfr-perf-002-predictability) Predictability | **Not met** | — | No bound on delay is stated or measured, and one service can delay all others without limit (row 52) | no step yet |
| [NFR-PERF-003](./requirements-definition.md#nfr-perf-003-lightweight-boot) Lightweight Boot | **Not met** | — | Every boot loads every service (row 48). Startup time and memory have no target | no step yet |

### Power

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [NFR-GRN-001](./requirements-definition.md#nfr-grn-001-treat-power-efficiency-as-a-first-class-requirement) Treat Power Efficiency as a First-Class Requirement | **Not met** | — | Power plays no part in scheduling, service management or audit (row 48) | no step yet |
| [NFR-GRN-002](./requirements-definition.md#nfr-grn-002-power-state-visibility) Power-State Visibility | **Not met** | — | No power state can be observed (row 48) | no step yet |
| [NFR-GRN-003](./requirements-definition.md#nfr-grn-003-suspension-of-unnecessary-services) Suspension of Unnecessary Services | **Not met** | — | No service can be suspended, and none is stopped for being idle | no step yet |

### Accessibility

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [NFR-ACC-001](./requirements-definition.md#nfr-acc-001-do-not-permit-loss-of-meaning) Do Not Permit Loss of Meaning | **Partly met** | Severity, importance, consequences, needed rights and whether an action can be undone travel with the text | Input constraints cannot be expressed. When messages are dropped, the console says so and the presentation does not | no step yet |
| [NFR-ACC-002](./requirements-definition.md#nfr-acc-002-presentation-method-independence) Presentation-Method Independence | **Met** | There is no GUI to depend on, and a new presentation changes nothing (PROXY-007) | — | — |
| [NFR-ACC-003](./requirements-definition.md#nfr-acc-003-extensibility-for-unknown-needs) Extensibility for Unknown Needs | **Met** | The system holds no user category, and a new presentation changes nothing (PROXY-007) | — | — |
| [NFR-ACC-004](./requirements-definition.md#nfr-acc-004-human-readability) Human Readability | **Partly met** | The console trail is plain text, one JSON object to a line | There is no configuration and no exported state to read (row 51) | no step yet |

### Compatibility

| Requirement | Today | What holds | What is missing | In the plan |
|---|---|---|---|---|
| [NFR-COMP-001](./requirements-definition.md#nfr-comp-001-prioritize-design-integrity-over-compatibility) Prioritize Design Integrity over Compatibility | **Met** | No compatibility layer has shaped the kernel: the decision is [N1](../releasing/v1-non-goals.md#n1--posix-compatibility-surface) | — | — |
| [NFR-COMP-002](./requirements-definition.md#nfr-comp-002-absorb-external-integration-at-the-boundary) Absorb External Integration at the Boundary | **Met** | The kernel knows no outside system: what touches one is a program of its own (`crates/services`) | — | — |

## What no step of the plan covers

The plan has five steps. No step reaches the subjects below. The project owner decides whether each one is planned or withdrawn. For some of them there is a design already:
[Designs That Were Not Built](./designs-not-built.md).

| Subject | Requirements | What stands in the way |
|---|---|---|
| **A service that never yields is interrupted** | FR-KRN-005, NFR-PERF-002, NFR-REL-001 | The timer interrupt is off (row 52) |
| **A failed service comes back, and its callers are told** | FR-SVC-001, NFR-REL-002, FR-KRN-004 | One test service is restarted, and a caller waits for ever (rows 55, 56) |
| **A device reaches only the memory it was given** | FR-KRN-002, FR-KRN-007, FR-SEC-003 | No PMP isolation; an IOMMU needs hardware that has one (row 53) |
| **Configuration is text that a node loads, checks and can undo** (a *Must*) | FR-SVC-005, FR-AUD-004, NFR-MNT-002 | Nothing exists (row 48) |
| **State can be asked for and exported** (a *Must*) | FR-AUD-001, FR-AUD-002 | Nothing exists but the console (row 51) |
| A boot of only what is needed | FR-BOOT-002, NFR-PERF-003 | Nothing selects a smaller set (row 48) |
| A device manager | FR-SVC-002 | `devmgr` does nothing yet (row 48) |
| File areas: system, temporary, configuration | FR-SVC-003 | `rootfsd` does nothing yet (row 48) |
| Proofs of process isolation, memory permissions, messages and the scheduler | §2.2 | Tests only, and for process isolation not even that (T26) |
| Power states | FR-KRN-006, NFR-GRN-001, NFR-GRN-002, NFR-GRN-003 | `powerd` does nothing yet (row 48) |
| Basic commands | FR-SVC-006 | A node has no input for them (row 57) |
| A protected stream to a presentation | FR-SEM-004 | No signature, sequence or replay check (row 49) |
| Presentations that adapt to a person | FR-SEM-001, FR-SEM-003, NFR-ACC-001 | Some meanings cannot be expressed yet |
| Least privilege that something checks | FR-SEC-001, §2.4 | Grants at the start are compared with the calls of each program. The rules of the broker are compared with nothing (rows 54, 58) |
| The rest of the SDK | FR-DEV-001, FR-DEV-003 | Row 47 |
| Long unattended running | NFR-REL-004 | Never tried |

## The founding priorities

[Section 8](./requirements-definition.md#8-requirement-priorities) of the requirements orders the work.

| *Must* | Today |
|---|---|
| Memory-safe implementation policy | **Met** |
| Minimal microkernel | **Met** |
| Capability-based permissions | **Partly met** — §2.4 |
| IPC | **Partly met** — FR-KRN-004 |
| User-space service isolation | **Partly met** — FR-SEC-003 |
| Append-only auditing | **Not met** — step 1 |
| Declarative configuration | **Not met** — no step yet |
| Plain-text state export | **Not met** — no step yet |
| Atomic upgrade policy | **Not met** — step 4 |
| GUI-independent semantic stream design | **Met** |
| Preservation of the non-goals | **Met** — all ten still hold |

| *Should* | Today |
|---|---|
| Specification separation suitable for formal verification | **Met** — NFR-VER-002 |
| Low-overhead IPC | **Partly met** — never measured on a node |
| Power-state-aware scheduling | **Not met** — no step yet |
| Sample Presentation Proxy | **Met** — two of them |
| Configuration schema validation | **Not met** — no step yet |
| Standard audit-event schema | **Met** — `fjell-audit-format` |
| Driver restart mechanism | **Not met** — no step yet |

## The acceptance criteria

[Section 9](./requirements-definition.md#9-acceptance-criteria) of the requirements says how the result is judged.

| Criterion | Today |
|---|---|
| Kernel responsibilities are clearly limited | **Met** |
| Drivers, filesystems, auditing and configuration management are outside the kernel | **Met** for those that exist |
| Permissions can be explained by capabilities and not by `root` | **Met** |
| The boundary can be explained by semantic streams and not by GUI rendering | **Met** |
| Resources cannot be accessed without a delegated capability | **Partly met** — rows 53, 54 |
| Creation, delegation and revocation of capabilities are auditable | **Partly met** — row 45 |
| A service failure does not directly stop the kernel | **Partly met** — rows 52, 53 |
| Configuration changes and updates are verifiable | **Not met** — rows 42, 48 |
| Current state can be output in a readable form | **Not met** — row 51 |
| Major faults can be traced from the audit log | **Partly met** — for one boot (row 37) |
| System state can be reproduced from configuration files | **Not met** — row 48 |
| A failed update returns safely to the previous state | **Not met** — row 42 |
| Basic operations do not depend on a specific GUI | **Met** |
| Services can output state, choices and intent in structured form | **Met** |
| A presentation can receive an intent stream and convert it | **Met** — text and braille cells |
| Accessibility is not a set of branches over fixed categories | **Met** |
