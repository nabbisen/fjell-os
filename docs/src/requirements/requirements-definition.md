# Requirements Definition

**Status:** Normative — what Fjell OS must be and do. It changes only by the project owner's decision, and the change is recorded in [the last section](#changes-to-this-page).

- **The tree is read against this page, not this page against the tree.** Where the two differ, the tree does not meet the requirement
  yet, or a decision is missing. This page is never edited to match the code.
- **How far each requirement is met today** is in [Requirements Status](./requirements-status.md).
- **Identifiers are permanent.** RFCs, code and other pages cite `FR-*`, `NFR-*` and the section numbers.

The wording is that of the founding specification of 2026-05-04.

## 1. Project Overview

### 1.1 Project Name

**Fjell OS**

Fjell aims to be a **small, verifiable, memory-safe, and sustainable OS** for modern industrial, edge, and long-term operational environments.

### 1.2 Project Objectives

The objective of Fjell OS is to provide a new foundation with a deliberately narrowed OS responsibility in response to the following fundamental problems faced by existing general-purpose operating systems.

1. Reduce vulnerabilities caused by memory unsafety and implicit trust boundaries.
2. Keep formal verification within a realistic scope, which is difficult for bloated monolithic operating systems.
3. Separate drivers, filesystems, and auditing functions to limit the blast radius of failures.
4. Provide low-power operation and safe updates for industrial and edge devices that are expected to operate for long periods.
5. Establish ABDD as an architectural property rather than an add-on feature by separating GUI rendering responsibilities from the OS core and safely carrying semantics, state, and intent.

### 1.3 Core Value Proposition

The core value of Fjell OS can be summarized in the following sentence.

> **Fjell OS is a memory-safe OS for industrial and edge environments that safely separates and connects processes, capabilities, state, and semantic streams through a verifiable minimal core.**

## 2. Design Principles

### 2.1 Memory-Safe by Design

The kernel, userland, and basic services shall, in principle, be implemented in Rust or technology providing equivalent memory-safety properties.

The objective is to suppress typical memory-safety problems such as buffer overflows, Use-After-Free, and data races at the design and compilation stages rather than relying on runtime countermeasures.

### 2.2 Verifiable Core

The scope of formal verification shall not be expanded excessively; it shall first be limited to the smallest areas directly related to OS security.

The initial verification targets shall be:

* Process isolation
* Memory permissions
* IPC safety
* Capability creation, delegation, and revocation
* Fundamental scheduler invariants
* Trust boundaries during boot

### 2.3 Microkernel & User-Space Services

The kernel shall be limited to the following responsibilities.

* Address-space isolation
* Thread or task management
* IPC
* Capability management
* Interrupt management
* Minimal hardware abstraction

Device drivers, filesystems, network stacks, audit services, and configuration-management services shall, in principle, be implemented as user-space services.

### 2.4 Capability-Based Security

Fjell OS shall not place a permission model centered on the traditional `root` user at its core.

Each process shall be able to access memory, devices, ports, files, and state APIs only within the scope of Capabilities explicitly passed to it at startup or through IPC.

### 2.5 Minimalist Unix Reinterpretation

The Unix philosophy of “do one thing well” shall be reinterpreted as a modern OS design principle.

However, in Fjell OS, “everything” is not treated simply as a file, but as the following three types of streams.

* **State Stream**: System state
* **Event Stream**: Audit, failure, and operation events
* **Intent Stream**: The meaning and intent that applications and services present externally

### 2.6 ABDD as Architecture

ABDD is not a collection of add-on functions such as screen readers or color-vision correction.

In Fjell OS, applications do not render pixels; instead, they output meaning, state, choices, and operation intent as structured data. Rendering, speech output, braille output, simplified presentation, and individual optimization are handled not by the OS core but by an external or user-space **Personal Proxy / Presentation Proxy**.

This design avoids attempting to enumerate every accessibility pattern in the OS and allows unknown needs to be addressed on the semantic-stream transformation side.

## 3. Intended Areas of Use

### 3.1 Primary Targets

Fjell OS primarily targets environments such as the following.

* Industrial edge devices
* Auxiliary nodes for factory and facility control
* Embedded devices requiring long-term operation
* Gateways where security and auditability are important
* Systems without displays, or where the UI is secondary
* High-reliability local processing platforms
* Devices requiring integration with accessible external UIs

### 3.2 Secondary Targets

The following are secondary targets.

* Research operating systems
* Secure OS architecture education platforms
* Experimental platforms for capability-based OS designs
* Experimental platforms for validating Rust-based operating systems
* Foundational research into ABDD-style UI/UX

## 4. Explicit Non-Goals

To keep the purpose of Fjell OS clear, it shall **explicitly not** pursue the following.

### 4.1 Do Not Aim to Become a General-Purpose Desktop OS

Fjell OS shall not initially aim to replace Windows, macOS, or conventional Linux desktop environments.

Specifically, the following are not included in the initial goals.

* A full-featured desktop environment
* A consumer-oriented application store
* Gaming use cases
* High-function GUI workstation use cases such as video editing and 3D production
* Drop-in execution compatibility for existing desktop applications

### 4.2 Do Not Aim for Full Linux / POSIX Compatibility

Fjell OS does not aim for full compatibility with the Linux ABI or POSIX APIs.

A compatibility layer may be considered in the future, but it is not a core project value. The kernel or permission model must not be complicated for the sake of compatibility.

### 4.3 Do Not Adopt a Monolithic Kernel

Drivers, filesystems, and network stacks shall not be incorporated into the kernel solely for performance reasons.

Even when some optimization is required, the principles of separation, verifiability, and fault isolation shall take priority.

### 4.4 Do Not Make the Traditional `root`-Based Permission Model Core

Fjell OS shall not depend on a universal administrator account.

Administrative operations must also be based on Capabilities and satisfy least privilege, delegation, revocation, and auditability requirements.

### 4.5 Do Not Include a GUI Rendering Stack in the OS Core

Large GUI stacks equivalent to X11 or Wayland, font rendering, window managers, and theme engines shall not be included in the OS core.

Fjell OS shall provide standard streams of meaning, state, and operation intent, rather than rendering commands.

### 4.6 Do Not Attempt to Enumerate Every Accessibility Pattern

The OS shall not attempt to cover fixed categories such as “for people with visual impairments,” “for older users,” or “for people with color-vision diversity” on the OS side and process them through conditional branching.

Fjell OS provides not individual optimization itself, but the semantic streams and secure boundaries that make individual optimization possible.

### 4.7 Do Not Make an AI-Native OS an Initial Goal

AI inference, LLM agents, and NPU scheduling are important future areas, but they are not part of the initial core of Fjell OS.

The initial core is limited to the following.

* Memory safety
* A minimal core that can be formally verified
* Capability security
* Sustainable long-term operation
* Separation of presentation and processing through semantic streams

AI may be connected in the future as Personal Proxy, audit-support, or operations-support functionality, but it must not become a source of kernel complexity.

### 4.8 Do Not Become a Cloud-Dependent OS

Fjell OS shall not require cloud connectivity for boot, authentication, auditing, configuration application, or basic operation.

Cloud integration shall be treated as an optional external service.

### 4.9 Do Not Make Support for All Hardware an Initial Goal

The hardware architectures supported initially shall be limited.

Verifiability, isolation, power control, and reproducible boot shall take priority over broad device support.

### 4.10 Do Not Become a Huge Integrated Product for Authentication, Auditing, and Configuration Management

Fjell OS shall not aim to contain an entire SIEM, MDM, IAM, EDR, and configuration-management SaaS product within itself.

The OS shall output trustworthy state and events and provide a boundary through which external tools can use them safely.

## 5. Functional Requirements

### 5.1 Kernel Functional Requirements

#### FR-KRN-001: Minimal Microkernel

Fjell OS shall adopt a microkernel architecture.

The kernel responsibilities shall be limited to the following.

* CPU initialization
* Minimal memory-management functionality
* Address-space isolation
* Task management
* Scheduling
* IPC
* Capability management
* Interrupt management
* Minimal device abstraction
* Startup of initial services during boot

#### FR-KRN-002: Address-Space Isolation

Each process or service shall execute in an independent address space.

Access to another process's memory shall require an explicit Capability and a sharing procedure through IPC.

#### FR-KRN-003: Capability Management

The kernel shall manage non-forgeable Capabilities.

Capabilities shall be able to represent the following.

* Access rights to memory regions
* Send/receive rights for IPC endpoints
* Device operation rights
* Access rights to files or state stores
* Read rights for audit APIs
* Rights to start, stop, or restart services

Capabilities shall support delegation, restricted delegation, revocation, and audit recording.

#### FR-KRN-004: IPC

The kernel shall provide secure IPC.

IPC shall satisfy the following.

* Verification of send/receive permissions through Capabilities
* Clearly defined message boundaries
* A design capable of handling typed messages
* Room for zero-copy or low-copy communication
* A structure that makes deadlocks and permission confusion amenable to verification

#### FR-KRN-005: Scheduling

The kernel shall provide a lightweight and predictable scheduler.

The scheduler shall take the following into account.

* Base priority
* Service type
* Power state
* Interrupt response
* Long-term idle state
* Auditable execution history

Advanced semantic scheduling for AI inference shall be out of scope in the initial phase.

#### FR-KRN-006: Power-State Integration

The kernel shall support suspending and resuming tasks while taking hardware power-saving states into account.

The scope shall include the following.

* CPU idle states
* Device suspension
* Suspension of inactive services
* Wake-up events
* Audit events related to power consumption

#### FR-KRN-007: Use of Hardware Protection Mechanisms

Memory protection, secure boot, PMP, IOMMU, and enclave-equivalent mechanisms provided by the target hardware shall be integrated into the Fjell OS security model.

However, excessive dependence on vendor-specific features shall be avoided.

### 5.2 Boot and Image Management Requirements

#### FR-BOOT-001: Verifiable Boot

Fjell OS shall be able to verify the integrity of the kernel, initial services, and configuration files loaded during boot.

#### FR-BOOT-002: Minimal Initial Services

Services started during initial boot shall be limited to a minimal, explicitly defined set.

The initial service candidates are as follows.

* init service
* capability broker
* configuration service
* audit service
* state store service
* device manager
* basic console or semantic output service

#### FR-BOOT-003: Atomic Upgrade

OS updates shall not directly overwrite the existing system.

A new OS image shall be placed in a separate area, and the boot target shall be switched only after verification.

On failure, the system shall be able to roll back to the previous version.

### 5.3 User-Space Service Requirements

#### FR-SVC-001: User-Space Drivers

Device drivers shall, in principle, operate as user-space services.

When a driver fails, only the affected driver service shall be stoppable/restartable; the entire OS shall not need to stop.

#### FR-SVC-002: Device Manager

The device manager shall perform device discovery, Capability assignment, driver startup, and fault detection.

#### FR-SVC-003: Filesystem Service

The filesystem shall be provided as a user-space service.

It shall support at least the following areas.

* Read-only system area
* Append-only state area
* Temporary area
* Configuration-file area
* Audit-log area

#### FR-SVC-004: Append-Only State Store

Audit logs, critical state, and configuration-change history shall be stored in an append-only store.

The append-only store shall satisfy the following.

* Tamper detection shall be possible
* Temporal ordering shall be preserved
* It shall be usable for rollback or reconstruction
* It shall be exportable in a human-readable format

#### FR-SVC-005: Configuration Management Service

OS configuration shall be managed in a declarative text format.

The initial candidate is TOML.

The configuration-management service shall perform the following.

* Load configuration files
* Validate schemas
* Detect differences
* Validate before application
* Record application history
* Support rollback

#### FR-SVC-006: Single-Binary Basic Userland

The basic command set shall be provided as a single statically linked binary or a small number of statically linked binaries with minimized dependencies.

The initial candidate commands are as follows.

* list
* read
* write
* copy
* move
* remove
* inspect
* grep equivalent
* state export
* service status
* capability inspect
* audit read
* config validate

A decision on whether to use the Unix-compatible names as-is shall be made at the next stage.

### 5.4 Audit and Observability Requirements

#### FR-AUD-001: Continuous Audit API

Fjell OS shall provide an audit API for safely reading the current system state.

The audit API shall be read-only in principle.

The following shall be available for retrieval.

* Running services
* Process list
* Capability list
* Memory usage
* IPC connections
* Device state
* Configuration state
* Power state
* Boot image information
* Audit logs

#### FR-AUD-002: Plain-Text State Export

Fjell OS shall be able to export system state in a human-readable format for fault investigation and periodic audits.

The following are candidates for the initial formats.

* TOML
* JSON Lines
* CSV
* Markdown summary

#### FR-AUD-003: Audit of Permission Delegation

Creation, delegation, restriction, and revocation of Capabilities shall be recorded in the audit log.

#### FR-AUD-004: Audit of Configuration Changes

Changes, validation, application, failure, and rollback of configuration files shall be traceable.

#### FR-AUD-005: Audit of Fault Events

Service crashes, restarts, IPC errors, permission denials, and device anomalies shall be recorded as standardized events.

### 5.5 ABDD / Semantic Stream Requirements

#### FR-SEM-001: Intent Stream

Fjell OS shall provide a mechanism by which applications and services can output meaning, state, and operation intent toward external interfaces rather than rendering commands.

The Intent Stream shall be able to represent the following.

* State display
* Choices
* Confirmation requests
* Warnings
* Input requests
* Progress
* Errors
* Recommended actions
* Reasons an operation cannot be performed
* Required permissions

#### FR-SEM-002: Presentation Proxy Boundary

Fjell OS shall provide a boundary that can securely connect to a Presentation Proxy that receives the Intent Stream and converts it into visual UI, audio UI, braille UI, simplified UI, or machine-processing UI.

The OS shall not prescribe the specific presentation method used by the Presentation Proxy.

#### FR-SEM-003: Personal Proxy Support

Optimization based on each user's physical characteristics, cognitive characteristics, operating environment, fatigue state, and similar factors shall be handled by the Personal Proxy rather than the OS core.

Fjell OS shall provide the structured semantics, state, and operability information required by the Personal Proxy.

#### FR-SEM-004: Authentication and Integrity of Semantic Streams

Intent Stream / State Stream / Event Stream traffic flowing between the OS and Proxy shall support tamper detection.

At minimum, the following shall be considered.

* Session-scoped Capabilities
* Message signatures
* Monotonically increasing sequence numbers
* Replay prevention
* Read-only channels
* Permission scopes for each Proxy

#### FR-SEM-005: UI-Independent Operations

Basic OS operations shall not depend on a specific GUI.

The design shall allow the same operation to be performed through at least the following paths.

* Text console
* Structured API
* Audit/configuration tools
* Presentation Proxy
* Automated operations tools

### 5.6 Security Requirements

#### FR-SEC-001: Least-Privilege Execution

Every service shall receive only the minimum Capabilities required at startup.

#### FR-SEC-002: Explicit Delegation of Privileges

Privilege delegation between services shall not occur implicitly.

The delegating party, receiving party, target Capability, restrictions, expiration, and revocation conditions shall be recorded.

#### FR-SEC-003: Sandboxing

The access scope of user-space services shall be restricted by Capabilities.

Drivers, filesystems, and network services shall each operate in independent sandboxes.

#### FR-SEC-004: Fail Securely

If permission validation, configuration validation, boot validation, or update validation fails, Fjell OS shall fail securely.

Failing securely means, in principle, the following.

* Do not grant the permission
* Do not start the service
* Do not apply the change
* Return to the previous version
* Leave an audit log

### 5.7 Developer Requirements

#### FR-DEV-001: Service Development SDK

Fjell OS shall provide an SDK for developing user-space services.

The SDK shall include the following.

* IPC library
* Capability receiving API
* Configuration reading API
* Audit event output API
* Intent Stream output API
* Error types
* Testing support tools

#### FR-DEV-002: Semantic Stream Schemas

Schemas for Intent Stream / State Stream / Event Stream shall be published.

The schemas shall be human-readable, machine-verifiable, and version-controllable.

#### FR-DEV-003: Verifiable Interface Definitions

Interfaces for IPC, Capabilities, configuration, and audit events shall be defined by clear IDLs or schemas so that they can be used for formal or static verification.

## 6. Non-Functional Requirements

### 6.1 Security

#### NFR-SEC-001: Default Deny

All undefined access, undelegated Capabilities, and unverified configuration shall be denied.

#### NFR-SEC-002: Minimize Attack Surface

The code size and dependency footprint of the kernel, initial services, and basic userland shall be minimized.

In particular, the kernel shall not contain the following.

* Complex filesystems
* Network protocol stacks
* GUI stacks
* Font rendering
* Dynamic plugin systems
* Advanced application compatibility layers

#### NFR-SEC-003: Tamper Detection

Boot images, configuration, audit logs, and state stores shall support tamper detection.

#### NFR-SEC-004: Auditability

Important security events shall be traceable after the fact.

### 6.2 Reliability and Availability

#### NFR-REL-001: Fault Isolation

Failures of drivers, filesystems, network services, Proxies, and similar components shall not directly result in a complete kernel shutdown.

#### NFR-REL-002: Restartability

User-space services shall be individually restartable whenever possible.

#### NFR-REL-003: Update Resilience

A power loss or validation failure during an update shall not leave the system unable to boot.

#### NFR-REL-004: Long-Term Operation

Fjell OS shall assume long periods of unattended operation.

Configuration, state, audit logs, and the update mechanism shall be designed to suppress degradation, bloat, and dependence on individual operators during long-term operation.

### 6.3 Formal Verifiability

#### NFR-VER-001: Limited Verification Scope

Formal verification shall not be applied without bounds to the entire project.

In the initial phase, the scope shall be limited to invariants related to kernel safety.

#### NFR-VER-002: Traceability Between Specification and Implementation

For modules under verification, the correspondence between specification, implementation, tests, and verification conditions shall be made explicit.

#### NFR-VER-003: Simple State Transitions

State transitions for Capabilities, IPC, scheduling, and boot shall be simple and explicit so that they are easy to verify.

### 6.4 Maintainability

#### NFR-MNT-001: Small Boundaries

Each component shall have clearly defined responsibilities and a small API boundary.

#### NFR-MNT-002: Declarative Configuration

Configuration shall be reproducible as declarative text rather than hidden state or GUI operation history.

#### NFR-MNT-003: Control of Dependencies

Dependencies shall be strictly constrained, particularly for the kernel, init, auditing, configuration management, and basic userland.

#### NFR-MNT-004: Documentation First

Design decisions, boundaries, constraints, and non-goals shall be documented so that developers, operators, auditors, and researchers can understand them.

### 6.5 Performance

#### NFR-PERF-001: Low-Overhead IPC

IPC overhead introduced by the microkernel structure shall be minimized.

However, separation and verifiability shall not be sacrificed for performance.

#### NFR-PERF-002: Predictability

Greater emphasis shall be placed on suppressing abnormal latency and unpredictable behavior than on maximizing average performance.

#### NFR-PERF-003: Lightweight Boot

The components loaded during OS startup shall be minimized to reduce startup time and memory usage.

### 6.6 Power Efficiency and Sustainability

#### NFR-GRN-001: Treat Power Efficiency as a First-Class Requirement

Fjell OS shall treat power efficiency not as a post-hoc optimization but as a fundamental requirement of scheduling, service management, and auditing.

#### NFR-GRN-002: Power-State Visibility

The power state of each process, service, and device shall be observable.

#### NFR-GRN-003: Suspension of Unnecessary Services

Unused services and idle services shall be safely stoppable or suspendable.

### 6.7 ABDD / Accessibility

#### NFR-ACC-001: Do Not Permit Loss of Meaning

When an application or service presents state or choices externally, it shall include not only display strings but also meaning, operability, importance, danger level, and input constraints.

#### NFR-ACC-002: Presentation-Method Independence

Basic operations of Fjell OS shall not depend on a visual GUI.

#### NFR-ACC-003: Extensibility for Unknown Needs

The OS shall not fix user categories on the OS side; the design shall allow transformation rules to be extended on the Proxy side.

#### NFR-ACC-004: Human Readability

Audit, configuration, and state outputs shall prioritize formats that can be understood without specialized tools.

### 6.8 Compatibility

#### NFR-COMP-001: Prioritize Design Integrity over Compatibility

Compatibility with existing operating systems is important, but it shall not be achieved by compromising the core design of Fjell OS.

#### NFR-COMP-002: Absorb External Integration at the Boundary

Integration with existing Linux systems, cloud services, audit tools, AI tools, and UI tools shall be handled by user-space services or Proxies rather than inside the kernel.

## 7. Initial MVP Scope

### 7.1 MVP Objective

The MVP is not intended to implement the entire Fjell OS vision.

The purpose of the MVP is to validate the following hypothesis.

> Can a verifiable, small, and operable OS foundation be constructed by combining a minimal microkernel, Capabilities, user-space services, append-only auditing, and semantic streams?

### 7.2 Included in the MVP

The MVP shall include the following.

* Minimal boot
* Address-space isolation
* Basic scheduler
* Capability management
* IPC
* init service
* audit service
* configuration service
* state export
* Sample user-space services
* Sample Intent Stream
* Simple Presentation Proxy
* Basic static analysis or specification checks
* Minimal documentation

### 7.3 Excluded from the MVP

The MVP shall not include the following.

* Full GUI
* Numerous device drivers
* Linux compatibility layer
* Advanced network stack
* AI inference infrastructure
* Distributed synchronization
* Commercial-grade secure-boot certificate-authority design
* Complete formal verification
* General-purpose application environment

## 8. Requirement Priorities

### Must

* Memory-safe implementation policy
* Minimal microkernel
* Capability-based permissions
* IPC
* User-space service isolation
* Append-only auditing
* Declarative configuration
* Plain-text state export
* Atomic upgrade policy
* GUI-independent semantic stream design
* Preservation of the non-goals

### Should

* Specification separation suitable for formal verification
* Low-overhead IPC
* Power-state-aware scheduling
* Sample Presentation Proxy implementation
* Configuration schema validation
* Standard audit-event schema
* Driver restart mechanism

### Could

* Support for multiple architectures
* Advanced power visibility
* Integration with external audit tools
* AI-assisted operations support
* Linux compatibility sandbox
* Advanced Personal Proxy

### Won’t for Initial Phase

* General-purpose desktop OS conversion
* Full POSIX compatibility
* Large-scale GUI environment
* AI-native kernel
* Cloud-required operation
* Universal accessibility settings collection

## 9. Acceptance Criteria

### 9.1 Architecture Acceptance Criteria

* Kernel responsibilities are clearly limited.
* Drivers, filesystems, auditing, and configuration management are separated outside the kernel.
* Permissions can be explained in terms of Capabilities rather than `root`.
* The OS boundary can be explained in terms of semantic streams rather than GUI rendering.

### 9.2 Security Acceptance Criteria

* Resources cannot be accessed with undelegated Capabilities.
* Creation, delegation, and revocation of Capabilities are auditable.
* A service failure does not directly result in kernel shutdown.
* Configuration changes and updates are verifiable.

### 9.3 Operational Acceptance Criteria

* Current state can be output in a human-readable format.
* Major fault events can be traced from the audit log.
* System state can be reproduced from configuration files.
* The system can safely return to a previous state when an update fails.

### 9.4 ABDD Acceptance Criteria

* Basic operations do not depend on a specific GUI.
* Services can output state, choices, and operation intent in structured form.
* A Presentation Proxy can receive an Intent Stream and convert it to another form.
* Accessibility is not implemented as conditional branching over fixed categories.

## 10. Items to Detail in the Next Development Instruction Document

The next development instruction document shall provide greater detail on the following.

1. **Target CPU architectures**  
   Example: RISC-V first, experimental x86_64 support, etc.

2. **Rust implementation policy**  
   `no_std`, policy for use of `unsafe`, crate decomposition, and testing policy.

3. **Internal kernel structure**  
   scheduler, memory, ipc, capability, interrupt, boot.

4. **Capability model**  
   Data structures, lifecycle, delegation, revocation, and auditing.

5. **IPC IDL**  
   Typed messages, errors, and permission validation.

6. **Audit log format**  
   Event types, timestamps, signatures, and append-only storage.

7. **Configuration file format**  
   TOML schema, validation, and application procedure.

8. **Intent Stream schema**  
   State, choices, input, danger level, and operability.

9. **Presentation Proxy sample**  
   Text UI, audio UI, Web UI-style rendering, and similar implementations.

10. **Verification strategy**  
    Formal verification, model checking, property testing, and fuzz testing.

11. **MVP development roadmap**  
    Divide the work into approximately Milestone 0 through Milestone 3.

## Supplement

Fjell OS should be defined not simply as an “OS written in Rust,” but as a project that **shrinks the responsibilities of the OS itself and leaves only verifiable boundaries at the core**.

Of particular importance is treating ABDD not as an “additional accessibility feature,” but as a **design principle for separating presentation from processing and allowing the OS to transport semantic streams safely**. This aligns formal verification, minimalist Unix, sustainability, and inclusion in the same direction.

## Changes to this page

No requirement has been added, removed or changed since the founding specification.

| Date | What happened to this page | Decision |
|---|---|---|
| 2026-07-30 | First edition in the book: a shorter translation in the present tense ("the kernel manages…"). It left out *initially* in §4.1, and *in principle* in §2.1, FR-SVC-001 and FR-AUD-001 | none |
| 2026-09-24 | *Initially* restored in §4.1 | RFC-0.33-002 D3 |
| 2026-12-30 | The last sentence of §2.4 was rewritten to describe what the tree does | none: an error, taken back by the next row |
| 2026-12-31 | The founding wording restored, whole, with its *shall*, and one heading per requirement | documentation audit of 2026-12-31 |

Three notes on reading it:

- **§4.1 excludes no person.** It is about GUI stacks, application ecosystems and what comes first. It says nothing against personal or
  assistive use: §3.1 lists devices with accessible external UIs as a *primary* target. (RFC-0.33-002 D3)
- **§7 describes the MVP**, which was the 0.1 release. It is kept because it says what that release had to show.
- **§10 is a to-do list of its time.** Its items have since been decided in the [decision records](../adr/) and the RFCs.
