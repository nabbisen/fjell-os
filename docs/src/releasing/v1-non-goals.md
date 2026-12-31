# Non-Goals

**Status:** Normative — governed by RFC-v0.15-005. An RFC that names that one can add an entry. Only an RFC about the [identity](../identity/v1-direction.md) of Fjell OS can take one away.

**Read against the tree at:** 0.57

What Fjell OS will not do in version 1.0, and why. **A thing that is missing and is not on this page is missing by accident or by schedule**, and is found in
[Known Limitations](./v1-limitations.md) instead.

An exception always looks reasonable by itself, and many of them together are the loss of what the system is for. So each entry says what is tempting about it, and what to use instead.

---

## N1 — POSIX compatibility surface

- **Not provided:** `read(2)`, `write(2)`, `open(2)`, `fork(2)`, file descriptors, signals, process groups, ttys, or any library that needs them.
- **Why not:** whoever holds a file descriptor may use it, and nobody can say who gave it. That is ambient authority, and it breaks invariant I1.
- **Tempting, because** a huge amount of software exists.
- **Instead:** run POSIX software on Linux or BSD beside the node. Services for Fjell are written with [`fjell-sdk`](../sdk/overview.md).
- **What could reopen it:** research into a service that turns POSIX requests into messages with capabilities, and keeps I1. Not scheduled.

## N2 — Default-on networking for arbitrary services

- **Not provided:** network access for a service that was not given a capability for it.
- **Why not:** it breaks I1.
- **Tempting, because** every other system does it, and a service that may talk to everybody needs no thought.
- **Instead:** a capability for one session with one named peer ([REMOTE-002](../design-rules/trust-and-recovery.md#what-comes-from-outside-and-what-leaves)). **Today there is not even that:** no node has a working network
  ([row 25](./v1-limitations.md#row-25)).

## N3 — Desktop GUI or web browser hosting

- **Not provided:** a windowing system, a GPU driver or a browser runtime.
- **Why not:** the interface of a node is *meaning*, not pixels: for headless nodes (A1 to A3) **and** for nodes that a person operates through an assistive presentation (A4). A GUI in the core would be larger than the kernel, and would make
  presentation the system's job and not a proxy's.
- **Tempting, because** a screen is what most people expect.
- **Instead:** a presentation of the [semantic stream](../external-design/abdd-semantic.md). Text and braille exist, on a serial console.
- **It does not exclude a person.** Operating a node by speech, by braille or in simplified form is what keeping the rendering out of the core is *for* (RFC-0.33-002).

## N4 — Package manager with dependency resolution

- **Not provided:** dependencies that are found and installed by themselves, version constraints, a dependency graph.
- **Why not:** whatever is pulled in by a dependency gets authority that nobody decided on. Each bundle is complete in itself.
- **Tempting, because** sharing code between bundles saves space and work.
- **Instead:** build what a service needs into it. There is no registry of any kind today: the one of RFC-v0.14-004 copied a file into a folder and checked nothing, and was removed (RFC-0.57-010). One comes back with the update path of the
  [forward plan](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md).

## N5 — General-purpose remote shell

- **Not provided:** SSH, rsh, or any other shell from afar.
- **Why not:** a shell goes round the capability system. For a regulated device (A3) the absence of one is a requirement.
- **Tempting, because** it is the fastest way to find out what is wrong with one node.
- **Instead:** the serial console, and later a few named requests, each of them signed ([REMOTE-006](../design-rules/trust-and-recovery.md#what-comes-from-outside-and-what-leaves)). **Neither lets an operator act on a node today:** nobody can answer
  the console, a node has no network ([row 25](./v1-limitations.md#row-25)), and it cannot be updated ([row 42](./v1-limitations.md#row-42)).

## N6 — Container orchestration substrate

- **Not provided:** the interfaces of Kubernetes, the scheduling of pods, a container runtime.
- **Why not:** containers assume POSIX and ambient authority (N1).
- **Tempting, because** the tools for large numbers of machines are made for them.
- **Instead:** services under `service-manager`. Containers run on Linux beside the node.

## N7 — Hard real-time scheduling guarantees

- **Not provided:** a limit on response times that is guaranteed or certified.
- **Why not:** it needs another scheduler. Today's is cooperative.
- **Tempting, because** the machines beside an industrial gateway need it.
- **Instead:** a controller made for real time, with the Fjell node beside it.
- **It does not exclude** a limit on how long one service can hold the processor. RFC 037 requires one, and today nothing enforces it: a service that never gives the processor back stops the node ([row 52](./v1-limitations.md#row-52)). That is a
  defect, and not a non-goal.

## N8 — Multi-fleet federation

- **Not provided:** trust anchors that move between organisations, authority of one fleet over another, updates across fleets.
- **Why not:** the threat model ends at one fleet. Trust between organisations is a policy of its own, and nobody has asked for it yet.
- **Tempting, because** some operators run machines for many customers.
- **Instead:** separate fleets, which exchange evidence outside the system when they need to.
- **What could reopen it:** an RFC about the identity of Fjell, like RFC 061, and a threat model for it.

## N9 — Automatic leader election / coordinator failover

- **Not provided:** a member of a fleet that becomes its coordinator by itself.
- **Why not:** it needs distributed consensus (N17). Without that, two halves of a fleet could each have a coordinator, and both would give out authority. **A fleet that cannot reach its coordinator says so, and invents no authority.**
- **Tempting, because** the person who could decide may not be there.
- **Instead:** a person names another member, in a record that is signed with the root key ([FLEET-003](../design-rules/trust-and-recovery.md#several-nodes)). The form of the record is a type in a host library, `fjell-fleet-sync`. No command makes,
  signs or checks one, and there is no [fleet](../architecture/fleet.md) yet.

## N10 — WASM workload hosting

- **Not provided:** a WebAssembly runtime, or a sandbox that is built on one.
- **Why not:** none of the four kinds of node needs it, and it adds a large piece to what has to be trusted.
- **Tempting, because** it would allow other languages, and programs that already exist.
- **Instead:** a service in Rust. It is isolated by its address space and its capabilities already.

## N11 — Heterogeneous accelerator support (GPU/NPU/DSP)

- **Not provided:** drivers or interfaces for GPUs, for machine-learning accelerators or for signal processors.
- **Why not:** they bring their own memory management and closed driver models, which do not fit the rule that each region of a device has one owner.
- **Tempting, because** more and more evaluation happens at the edge.
- **Instead:** a separate computer for it, which hands its results to the node as data.

## N12 — Multi-language SDK bindings

- **Not provided:** an SDK for C, C++, Python or any language but Rust.
- **Why not:** a foreign interface gives up what the types of `fjell-sdk` guarantee about a capability.
- **Tempting, because** most firmware is written in C.
- **Instead:** Rust, or another computer beside the node.

## N13 — Public service marketplace

- **Not provided:** a hosted registry, a directory or a shop for services of third parties.
- **Why not:** it changes whom a node has to trust.
- **Tempting, because** it is how a platform finds its users.
- **Instead:** exchange source code, read it, and build it into your own system image.

## N14 — AI agent autonomous authority

- **Not provided:** any way for an AI agent to get, pass on or use a capability outside the normal path.
- **Why not:** it breaks I1 and I2.
- **Tempting, because** an agent that may do everything needs nobody to decide.
- **Instead:** an agent is a service like any other. It holds few capabilities, each for a reason, and a person confirms what changes the authority of others.

## N15 — Live service code patching

- **Not provided:** changing the code of a service while it runs.
- **Why not:** what runs would no longer be what was measured, and what the rule against older versions (T8 of the [threat model](../security/threat-model-v1.md)) had let in.
- **Tempting, because** a repair would need no restart.
- **Instead:** a new system image. No node can be updated yet ([row 42](./v1-limitations.md#row-42)).

## N16 — Cryptographic algorithm hot-swap

- **Not provided:** algorithms that are negotiated or exchanged while the system runs.
- **Why not:** whoever can choose the algorithm can choose the weakest. The one for signing a release, Ed25519, is fixed at version 1.0. (No service on a node checks such a signature today, and a node signs its own record with a development key.)
- **Tempting, because** an algorithm can be broken overnight, and quantum computers may break this one.
- **Instead:** a new release, with a new algorithm and new keys.
- **What could reopen it:** an RFC on signing with an old and a post-quantum algorithm together.

## N17 — Distributed consensus across nodes

- **Not provided:** Raft, Paxos, or any other state that several nodes keep together.
- **Why not:** it assumes other failures than a fleet with one coordinator does. Research, after 1.0.
- **Tempting, because** no single machine would be needed any more.
- **Instead:** one coordinator, and nodes that work without it ([FLEET-001](../design-rules/trust-and-recovery.md#several-nodes)).

## N18 — ARM64 as a supported platform

- **Not provided:** a build for ARM64, a board profile or a guide, in version 1.0.
- **Why not:** one architecture first, on a real board (P1 of the [direction](../identity/v1-direction.md#chosen-for-now)).
- **Tempting, because** most boards for the edge are ARM64.
- **Instead:** RISC-V.
- **It is planned for after 1.0.** The trait `fjell-arch` is written with ARM64 in mind, and `fjell-arch-arm64` is compiled on every push. The kernel uses neither yet, and there is no board profile for ARM64.

## N19 — LTS branch and long-term support policy

- **Not provided:** a branch with long-term support, repairs for older versions, or an end-of-life date.
- **Why not:** there is no user outside the project yet, and no experience with what such a promise costs (RFC 061 §12).
- **Tempting, because** a gateway stands for ten years.
- **Instead:** the next release. [Security repairs](../security/advisory-process.md) go into it.
- **What reopens it:** the first user outside the project. A node that runs for years needs an answer here.

## N20 — Self-healing without operator approval

- **Not provided:** a recovery that changes authority by itself: a new key, a new coordinator, another policy.
- **Why not:** every change of authority has to have a reason, and somebody who decided it.
- **Tempting, because** the person has to be woken up.
- **Instead:** the repair is prepared, and waits for a confirmation ([REC-011](../design-rules/trust-and-recovery.md#recovery)).
- **It does not exclude** trying the same thing again, when that changes no authority: `service-manager` can restart a required service, a fixed number of times. Today it watches one service, which exists only for the test
  ([row 56](./v1-limitations.md#row-56)).

---

## N21, N22, N23 — what nobody has shown

These three are no decisions about what Fjell should be. They are things that nobody has shown, and that version 1.0 must not claim (RFC-v0.16-005).

| # | Not shown | Where it stands |
|---|---|---|
| <a id="n21"></a>**N21** | That the reference service of the SDK works over real messages | It is tested on the host, by calling its functions (row 4 of [Known Limitations](./v1-limitations.md#row-4)) |
| <a id="n22"></a>**N22** | That nodes which lost contact with each other agree again afterwards, over a real network | The rules for it are a library that is tested on the host. There is no network (row 25) and no fleet ([Fleet](../architecture/fleet.md)) |
| <a id="n23"></a>**N23** | That a signing key is erased from memory after its use | The tools on the host are written to do it, and nobody has looked (row 5) |

---

## N24 — Self-service end-user provisioning workflows

- **Not provided:** a way for the end user of a device to set up its first keys and its identity alone.
- **Why not:** whoever sets up a node decides whom it trusts from then on. How a node gets its first key is decided ([KEY-011 to KEY-014](../design-rules/trust-and-recovery.md#keys)), and not even its operator can do it yet.
- **Tempting, because** a device that sets itself up is easier to sell.
- **Instead:** the operator sets the node up before it is handed over.

## N25 — Hardware abstraction across multiple boards

- **Not provided:** support for more than one kind of machine in version 1.0. That machine is QEMU `virt` ([What 1.0 means](./v1-readiness.md#what-10-means)).
- **Why not:** every board brings its own firmware, its own devices and its own way to fail. One that somebody has really worked with says more than five that compile.
- **Tempting, because** each new board brings new users.
- **Instead:** the supported machine. The first board, the [VisionFive 2](../deployment/starfive-visionfive2.md), is chosen, and nobody has started one yet.

*N24 and N25 were decided in 2026-05 with the others (N13 and N20 of RFC-v0.15-005), and had never been on this page. They came here on 2026-12-31.*

---

*This list was reviewed by people who looked for what it leaves out: [at 0.15](./v1-non-goals-review.md) and [at 0.16](../security/adversarial-review-v0.16.md).*
