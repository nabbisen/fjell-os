# Architecture Overview

**Read against the tree at:** 0.57

Fjell OS is a small kernel and a set of services. The kernel keeps programs apart and checks what each one may do. Everything else is a service.

```text
┌───────────────────────────────────────────────────────────┐
│ Presentations     proxy-text · proxy-braille              │  user mode:
├───────────────────────────────────────────────────────────┤  one address space
│ Services          semantic-stream · init · cap-broker ·   │  for each program,
│                   service-manager · auditd · storaged ·   │  and only the
│                   bootctl · measuredd · attestd · …       │  authority it was
├───────────────────────────────────────────────────────────┤  given
│ Drivers           driver-uart · driver-virtio-net         │
├═══════════════ system calls and messages ═════════════════┤
│ Kernel            memory · tasks · messages ·             │  supervisor mode
│                   capabilities and leases · interrupts    │
├───────────────────────────────────────────────────────────┤
│ RISC-V 64, one processor, QEMU `virt`                     │
└───────────────────────────────────────────────────────────┘
```

*Row 42*, on this page, means row 42 of [Known Limitations](../releasing/v1-limitations.md#row-42).

## Who does what

The kernel offers mechanisms. A service decides how they are used.

| Subject | The kernel | A service |
|---|---|---|
| Tasks | Creates a task, starts it, ends it | Decides what runs, in which order, and what is started again: `init`, `service-manager` |
| Messages | Delivers them, blocks and wakes | Decides what they mean |
| Authority | Holds every capability, checks each use, ends a lease | Decides who may have what: `cap-broker` |
| Audit | Writes the records | Reads them and prints them: `auditd` |
| Devices | Gives access to a device's memory, its interrupt and DMA memory | Does everything else: the driver |
| Storage | — | `storaged` |
| Boot slots and upgrade | Restarts the machine when it is told to | `bootctl`, `upgraded` |
| Evidence | Computes one digest of the service images | Collects, signs, verifies: `measuredd`, `attestd`, `verifyd` |
| Meaning and presentation | — | `semantic-stream`, the presentations |
| Configuration, power, snapshots, recovery | — | `configd`, `powerd`, `snapshotd`, `recoveryd` |

**The kernel never contains** a file system, a network stack, a device driver, a graphical interface, a login, a shell, a package manager or an AI
runtime.

**The kernel holds one decision that is not a mechanism:** which capabilities a service starts with. It is a table in `task/spawn.rs`
([ADR-0.57-001](../adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md)).

Several of the services named here do little or nothing yet. The [service table](../external-design/services.md) says what each one does today.

## What has to be trusted

If one of these is wrong or hostile, nothing else can protect the node:

| Trusted | Why |
|---|---|
| Whatever loads the kernel | Nothing checks the kernel before it starts |
| The kernel | It enforces every boundary |
| `init` | It starts every other service |
| `cap-broker` | It is the only service that can give another one a capability |
| The writing of the audit trail | A trail that can be bent is no evidence. Today the kernel writes it, and no service can |

**Everything else is meant to be outside:** drivers, the network, presentations, applications, developer tools, anything with AI in it. A fault or
a break-in there is held inside one address space and one set of capabilities. The [threat model](../security/threat-model-v1.md) starts from
such a service.

**Today four programs are not outside.** `storaged` and `driver-virtio-net` control devices that can read and write any memory, because nothing
limits what a device reaches (row 53). `init` can reach the same devices, and looks at them once at each start to find a device that switches a test (row 62). So can `neg-test`, the test program in every image. All four must be trusted like the kernel. (`devmgr` no longer holds a region: it uses none.)

## How the parts work together

| Flow | The steps | Today |
|---|---|---|
| **The node starts** | the kernel is loaded and checked → memory, interrupts, clock → `init` → the services, in order → *ready* | Works, except that nothing checks the kernel. [Boot & Upgrade](../external-design/boot-upgrade.md) has each step |
| **A service starts** | its description is read and checked → the broker derives its capabilities → the kernel creates the task → it reports that it is ready → the start is recorded | `init` starts each one from a list in its code, and the kernel gives the capabilities from its table. The start is not recorded (row 48) |
| **A service gets more authority** | it asks → the broker looks at the policy → the kernel makes a narrower capability and installs it → that is recorded | Works. [Capability & Lease](../external-design/capability-lease.md) |
| **The configuration changes** | somebody proposes a change → its form and its dependencies are checked → a plan is made, and nothing is changed yet → a person is asked to confirm → it is applied → it is recorded → a snapshot is made | Not built (row 48) |
| **A person is asked something** | a service publishes what can be done → the stream checks the form → each presentation that may see it shows it → the person chooses → the choice goes back **with the capability that this person was given** → the service checks it again → it is recorded | Works up to *shows it*. Nobody can answer a node (row 8). [Semantic Streams & ABDD](../external-design/abdd-semantic.md) |
| **The system is replaced** | a signed bundle arrives → it is checked → it is written to the slot that is not running → it is started on trial → it is confirmed when healthy, and abandoned when not | Not built (row 42), except for the block that keeps the state of the two slots |

## Where the code is

| Directory | What is there |
|---|---|
| `crates/fjell-kernel` | The kernel. Everything that is specific to RISC-V is in `src/arch/riscv64/` |
| `crates/services/` | One program for each service, with the test services and `fjell-sample-service` |
| `crates/drivers/` | The serial and virtio drivers |
| `crates/formats/` | What is stored or sent, one crate for each format. All have tests on the host. About half of them wait for their function (below) |
| `crates/arch/` | Stubs for a boundary between architectures. The kernel does not use them |
| `crates/fjell-*` | The libraries, below |
| `tools/` | The checks that run on the host |
| `verification/verus/` | The formal proofs |

| Libraries | Crates |
|---|---|
| What a service links | `fjell-sdk` (the stable face), `fjell-syscall`, `fjell-service-api`, `fjell-abi` |
| Kernel logic that the host can test | `fjell-cap`, `fjell-ipc`, `fjell-lease`, `fjell-task`, `fjell-user-ptr`, `fjell-frame-alloc`, `fjell-fdt-header` |
| Used by services | `fjell-keyring`, `fjell-trust-provider`, `fjell-semantic-v1`, `fjell-semantic-fanout`, `fjell-braille`, `fjell-canon` |
| Used on the host only | `fjell-cap-manifest`, `fjell-sig-ed25519`, `fjell-semantic-toolkit` |
| Models, test harnesses and an example for the SDK | `fjell-proptest`, `fjell-bootctl-model`, `fjell-store-model`, `fjell-schema`, `fjell-config-sync` |
| **Waiting for their function.** No node runs them, and [some of them are wrong](../requirements/designs-not-built.md#the-libraries-that-wait) | `fjell-dtb-validate`, `fjell-replay-cache`, `fjell-fleet-sync`, `fjell-sxt-crypto`. In `crates/formats/`: block, bundle, config, device, fleet, identity, policy, remote-diag, rootfs, snapshot, summary, verify |
| The project's own commands | `fjell-tools` (`cargo xtask`), `fjell-os` (the crate that names the project) |

The exact list is `members` in the root `Cargo.toml`.

## How it is checked

| What | How |
|---|---|
| The logic of the kernel, the formats and the services | Tests on the host, and random input ([Property Tests and Fuzzing](../assurance/property-tests.md)) |
| A boot, and what must be refused | Boots in QEMU, one for each profile ([Tests in the Emulator](../internals/qemu-tests.md)) |
| Deriving a capability, revoking a lease, choosing a boot-control copy | Formal proofs with Verus. A release needs all three ([Proof Policy](../assurance/proofs/proof-gate-policy.md)) |
| `unsafe` code, device access, the published interface, these pages | Tools in `tools/`, on every push |
| Six decoders of bytes from outside | Fuzzing, weekly |
| That two builds give the same bytes | [Reproducible builds](../releasing/reproducibility.md) |

`cargo xtask test-all` runs the tests on your own machine ([Local development](../internals/local-development.md)).
