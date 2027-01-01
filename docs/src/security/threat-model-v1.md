# Threat Model

**Read against the tree at:** 0.57

Who might attack a node, what the design has against each attack, and **what of it holds today**. Decided in RFC-v0.15-002, for version 1.0.

**A node today has no network, installs no update and trusts no key.** So for many of these threats the attack is not possible yet, and neither is the defence there. *Row 42* means row 42 of [Known Limitations](../releasing/v1-limitations.md).

## Who attacks

A threat names what an attacker can do, and not who it is.

| Code | The attacker can |
|---|---|
| C-NET-PASSIVE | read the traffic between nodes |
| C-NET-ACTIVE | read, change and add traffic between nodes |
| C-NODE-EXEC | run any code on one node, as one of its services |
| C-NODE-PHYS | touch one node, once |
| C-NODE-PHYS-PERS | touch a node whenever they want |
| C-OPER-MISTAKE | make a mistake, as an operator with the right to act |
| C-OPER-MAL | do harm on purpose, as an operator with the right to act |
| C-SIGN-COMPR | use a signing key that is in use |
| C-ANCHOR-COMPR | use the root key |
| C-SUPPLY | change what the software is built from, or with |

## Threats in scope

**In scope means that version 1.0 has to defend against it.** It does not mean that a node does so today. **T23, T24 and T25 have no working defence today.** They stay in scope, because leaving them out would say that Fjell
does not mean to defend the people and the nodes that they are about.

| What is protected | Threats against it |
|---|---|
| **Memory:** the kernel's, and that of each program | [T26](#t26--a-program-reaches-memory-that-is-not-its-own) [T5](#t5--dma-based-memory-aliasing) [T6](#t6--unsafe-code-regression) [T7](#t7--trap-frame-corruption) |
| **Authority:** capabilities, leases, the rules of the broker | [T1](#t1--unauthorised-capability-acquisition) [T2](#t2--cap-broker-policy-bypass) [T3](#t3--lease-expired-authority-replay) [T18](#t18--service-init-authority-escalation) [T19](#t19--operator-mistake-within-authorised-scope) |
| **Messages:** who sent them, and who can receive them | [T17](#t17--ipc-sender-forgery) [T18](#t18--service-init-authority-escalation) |
| **Devices,** and the memory that they use | [T4](#t4--mmio-ownership-confusion) [T5](#t5--dma-based-memory-aliasing) |
| **What is on the disk:** the state store and the boot-control block | [T8](#t8--update-rollback) [T15](#t15--persistent-store-corruption) |
| **What is installed:** releases, bundles, system images | [T8](#t8--update-rollback) [T9](#t9--bundle-tampering) [T10](#t10--signature-forgery-algorithmic) [T20](#t20--reproducibility-failure-as-substitution) |
| **Keys** | [T11](#t11--signing-key-compromise) [T14](#t14--stale-trust-anchors) |
| **The evidence:** the audit trail, measurements, attestation | [T12](#t12--attestation-replay) [T16](#t16--audit-ring-evidence-gap) [T25](#t25--a-flood-of-messages-hides-what-matters) |
| **What a person is told** | [T21](#t21--presentation-payload-forgery-the-authority-claim-instance) [T22](#t22--an-absent-or-crashed-presentation-stalls-the-nodes-narration) [T23](#t23--a-compromised-presentation-shows-false-state-to-the-attending-operator) [T25](#t25--a-flood-of-messages-hides-what-matters) |
| **That the node goes on running** | [T22](#t22--an-absent-or-crashed-presentation-stalls-the-nodes-narration) [T24](#t24--one-service-stops-all-the-others) |
| **Several nodes together** | [T13](#t13--fleet-partition-exploitation) |

**Whoever adds something that has to be protected adds it here, with a threat.** The parts that have to be trusted, because nothing protects a node against them, are in the
[Architecture Overview](../architecture/overview.md#what-has-to-be-trusted).

### T1 — Unauthorised capability acquisition

**Adversary:** C-NODE-EXEC  
**Defence:** The kernel checks the kind, the rights, the scope and the lease of a capability in one place, for each call that reaches a resource (RFC 031, RFC-0.47-001).  
**Today:** Holds, but for two calls that need no capability: writing to the console, and reading the address of the virtio region (row 54).  
**Residual:** A mistake in that one place. Unit tests, property tests and a proof stand against it, and each covers a part.

### T2 — Cap-broker policy bypass

**Adversary:** C-NODE-EXEC, C-OPER-MAL  
**Defence:** `cap-broker` refuses what no rule allows (RFC 040). It can install only what it holds itself (RFC-0.46-002), and binds it to a lease that it can revoke (RFC 056).  
**Today:** Holds. The rules are compiled into the image, and changing one means building a new image. **No person is asked:** the model of 0.15 said that an operator approves every grant, and no RFC has ever designed that.  
**Residual:** A wrong rule. People review the rules, and nothing compares them with what a service needs (row 58).

### T3 — Lease-expired authority replay

**Adversary:** C-NET-ACTIVE, C-NODE-EXEC  
**Defence:** Revoking a lease raises its number, which never goes down. A capability with the old number fails at its next use (RFC 033). Between nodes, a nonce and a cache of what was seen (RFC-v0.11-005).  
**Today:** The first holds, and is proved. **A lease does not end by itself:** it has no time limit. The cache is a library that no service uses, and no node sends or checks a nonce.  
**Residual:** What a task has already mapped stays usable after the lease is revoked (row 12).

### T4 — MMIO ownership confusion

**Adversary:** C-NODE-EXEC  
**Defence:** A task maps a device only with a capability for that region (RFC 016, RFC 035, RFC 051). Each access to a device in the source carries a reason, which `fjell-mmio-audit` checks (RFC-v0.12-004).  
**Today:** Holds.  
**Residual:** Regions that are given too widely. `init` holds the region of the virtio devices, for one look at each start (row 62), and no other. `storaged` and `driver-virtio-net` each reach the registers of the other's device (row 58). A program that holds a region without a call that uses it fails `capability-topology`.

### T5 — DMA-based memory aliasing

**Adversary:** C-NODE-EXEC  
**Defence:** A task gets DMA memory only with a capability, one page at a time. A page is cleared before it is given and after it is taken back (RFC 017, RFC 036, RFC 052).  
**Today:** Partly. RFC 036 keeps a page out of use until its device has stopped. **That was not built:** the page is freed at once, and a request that is still running writes into it (row 53).  
**Residual:** **There is no IOMMU.** Whoever holds the registers of a virtio device can make it read or write any memory, the kernel's included. So `storaged`, `driver-virtio-net`, `init` and the test program must be trusted like the kernel.

### T6 — Unsafe-code regression

**Adversary:** C-SUPPLY  
**Defence:** Every `unsafe` site carries a category and a reason, and the build fails without them (RFC v0.6-004, RFC 060). Miri runs the tests of three format crates (RFC-0.32-002).  
**Today:** Holds.  
**Residual:** The check sees that there is a reason, and not that the reason is true. One was false: a safe function read another service's bytes as a struct (E-046, repaired in 0.32). And a fault in the Rust library or in LLVM.

### T7 — Trap-frame corruption

**Adversary:** C-NODE-EXEC  
**Defence:** Every register of a task is saved (RFC 001), in memory that no task can map. The start address and the stack of a new task are checked (RFC 022).  
**Today:** Holds against a task. A device can still reach that memory (T5).  
**Residual:** Attacks on the hardware itself, by C-NODE-PHYS-PERS.

### T8 — Update rollback

**Adversary:** C-NODE-EXEC, C-NODE-PHYS  
**Defence:** A rule refuses a version older than the last accepted one (RFC v0.3-003). The boot-control block says which version starts, and a power cut while it is written leaves a good copy (RFC-0.55-003).  
**Today:** Only the rule exists, with its tests on the host. No node can be updated, so nothing applies it (row 42).  
**Residual:** The counter behind the rule is in software. Hardware would have to keep it.

### T9 — Bundle tampering

**Adversary:** C-NET-ACTIVE, C-SUPPLY  
**Defence:** A bundle is named by its digest (RFC v0.9-004) and signed with Ed25519 (RFC-v0.11-003).  
**Today:** Signing and checking exist on the host: `cargo xtask sign-bundle` and `verify-bundle-sig`. **No service on a node checks a signature,** and no bundle is installed on one (row 42). The library that is meant to compare the digest is [not ready to be used](../requirements/designs-not-built.md#the-libraries-that-wait): it does not look at the program.  
**Residual:** A changed bundle with a valid signature needs C-SIGN-COMPR.

### T10 — Signature forgery (algorithmic)

**Adversary:** C-NET-ACTIVE  
**Defence:** Ed25519, by RFC 8032, with a strength of 128 bits (RFC-v0.11-002).  
**Today:** Only the tools on the host use it (T9).  
**Residual:** A quantum computer that is large enough (OS3).

### T11 — Signing key compromise

**Adversary:** C-SIGN-COMPR  
**Defence:** A key can be replaced, and a record says that it was revoked (RFC-v0.11-004). A playbook says what to do (RFC-v0.13-003).  
**Today:** The key file of the host tools is encrypted with a passphrase (RFC-v0.16-006). `fjell-keyring` defines the record and the table. No service uses either, the table is [not ready to be used](../requirements/designs-not-built.md#the-libraries-that-wait), and there is no command to revoke or replace a key (row 43).  
**Residual:**

- The time until every node knows. The design sets no limit: a node that has heard nothing for too long becomes careful (T14). Today no revocation reaches a node at all.
- A key that was replaced, and not revoked, is still accepted for 30 days, unless the profile says otherwise.
- `key gen --insecure-plaintext` writes a key that nothing protects. It is for tests, and a real key must never be made with it.

### T12 — Attestation replay

**Adversary:** C-NET-ACTIVE  
**Defence:** Each question carries a new nonce, which is good for one answer. For reports without a question, a cache of what was seen in the last 24 hours (RFC-v0.11-005).  
**Today:** There is a library for both. No service uses it, and it is [not ready to be used](../requirements/designs-not-built.md#the-libraries-that-wait). `attestd` marks the nonce as absent, and nobody can ask a node a question.  
**Residual:** The cache is empty after a restart. The design has each question say how often the asker has restarted, so that an older one is refused.

### T13 — Fleet partition exploitation

**Adversary:** C-NET-ACTIVE  
**Defence:** A node that is cut off refuses operations that change authority. When it returns, both sides compare what they did (RFC-v0.13-002, rules [FLEET-001 to FLEET-003](../design-rules/trust-and-recovery.md#several-nodes)).  
**Today:** There is a library with the states of a partition. There is no fleet ([Fleet](../architecture/fleet.md)).  
**Residual:** The node that coordinates is the one that is cut off. A person must then name another (RFC-v0.13-005).

### T14 — Stale trust anchors

**Adversary:** C-NET-ACTIVE  
**Defence:** A node that has not heard about its trust anchors for too long says so. Its policy decides whether it still installs anything (RFC-v0.11-004 §6).  
**Today:** Not built. No node installs anything (row 42).  
**Residual:** The operator has to choose how long is too long.

### T15 — Persistent-store corruption

**Adversary:** C-NODE-EXEC, C-NODE-PHYS  
**Defence:** `init` reads the whole store before it writes anything, and does not start on a store that it cannot read (RFC-0.54-001). Every record has a CRC32, and so have the superblock and the boot-control block (RFC 008). `storaged` has a table of who may write which sector (RFC-0.55-003).  
**Today:** Holds against damage.  
**Residual:** **Tampering.** Whoever can write the disk can also compute the CRC32 (row 50).

### T16 — Audit-ring evidence gap

**Adversary:** C-NODE-EXEC  
**Defence:** Only the kernel writes records, and only `auditd` reads them, with a capability (RFC 054). A record that is lost is counted, and the trail says so (RFC 053, RFC-0.41-001).  
**Today:** Holds, for one boot. No record survives a power cycle (row 37), and some uses of authority leave none (rows 11, 45).  
**Residual:** A program can fill the ring, so that other records are missing (T25). A kernel that was taken over can leave records out, and nothing would show it.

### T17 — IPC sender forgery

**Adversary:** C-NODE-EXEC  
**Defence:** The kernel puts the sender's identity on every message. No service can write it (RFC 055).  
**Today:** Holds.  
**Residual:** None for the sender. **What a true sender says can still be wrong or malicious.** Every receiver has to check the content: E-046 was a receiver that did not, and T21 is one that believed a claim about rights. Nothing forces a new service to check.

### T18 — Service init authority escalation

**Adversary:** C-NODE-EXEC  
**Defence:** The kernel decides what each image receives, in one place in its source, and a service cannot ask it for more ([ADR-0.57-001](../adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md)). Every one of these capabilities has a lease (RFC-0.48-001).  
**Today:** Holds.  
**Residual:** Authority that is wider than its use (row 58). **And every image contains a test program with more authority than any real service** (row 62).

### T19 — Operator mistake within authorised scope

**Adversary:** C-OPER-MISTAKE  
**Defence:** An operation says how many nodes it may reach, and then stops until a person confirms (RFC-v0.13-001 §3).  
**Today:** Not built. An operator can do nothing on a node (row 57).  
**Residual:** A mistake at the ceremony that makes the root key.

### T20 — Reproducibility-failure-as-substitution

**Adversary:** C-SUPPLY  
**Defence:** The kernel and all service images are built twice, from nothing, and the results are compared by SHA-256 (RFC-v0.10-003, RFC-0.30-001). The records name the exact compiler (RFC-0.30-003).  
**Today:** Holds, on every push to the repository. [Reproducible Builds](../releasing/reproducibility.md) says what is compared.  
**Residual:** A compiler that puts the same change into both builds. Nobody compares the builds of two machines.

## The presentation boundary

T21, T22 and T23 are about a presentation: the component that writes everything an operator reads, and that a person who cannot use a screen depends on (RFC-0.34-005).

**They cover a presentation that runs on the node, as an ordinary service.** The kernel knows who it is, and nobody trusts what it says. **They do not cover one that runs on another device,** such as a person's own. That needs a channel with
its own authentication, secrecy and protection against replay, and an entry of its own here. Until there is one, no such presentation may be called safe.

### T21 — Presentation payload forgery (the authority-claim instance)

**Adversary:** C-NODE-EXEC  
**Defence:** `semantic-stream` decides from its own table, by the identity that the kernel gives, whether a presentation may start an action. It never reads what the presentation says about its rights (RFC-0.34-004).  
**Today:** Holds. The `semantic-liar` test claims every right there is, and is refused.  
**Residual:** An action does nothing yet. This has to be looked at again when a person can start a real one.

### T22 — An absent or crashed presentation stalls the node's narration

**Adversary:** C-NODE-EXEC  
**Defence:** Whoever publishes has its answer before a presentation is involved. A presentation asks for its next message and gets it as an answer (RFC-0.34-001).  
**Today:** Partly. It holds for a presentation that never starts (`semantic-absent`) and for one that crashes (`semantic-crash`), and not for one that was taken over.  
**Residual:**

- A presentation that lives and does not ask again is noticed only while messages wait for it. Nothing starts it again.
- **One that is told *nothing to show*, and then does not wait for its wake-up, stops the stream** at the next message, and then everybody who publishes (row 68). A crash between these two instructions does the same.
- When more than 8 KiB wait, new messages are dropped. **The console says so. The person who reads the presentation is not told.**
- A line of more than 160 bytes is split in two, and marked.

### T23 — A compromised presentation shows false state to the attending operator

**Adversary:** C-NODE-EXEC. The attacker is not new, and the victim is: a **person**, who reads the node through this presentation.  
**Defence:** None.  
**Today:** A presentation that is taken over can show anything. It cannot write into the stream: the stream takes a message only from the programs in its table of publishers, by the identity that the kernel gives (`NEG:SEMANTIC:PUBLISH_BY_UNLISTED_REFUSED`).  
**Residual:** The person has no second source. The audit trail goes to the console and to no independent place.

## Threats to the running of the node

### T24 — One service stops all the others

**Adversary:** C-NODE-EXEC. A simple mistake in a service does the same.  
**Defence:** A task that does not give the processor back in time is interrupted, and the trail says so (RFC 037, RFC 038).  
**Today:** **Not built.** The kernel never switches the timer on. A loop without an end, in any service, stops the whole node, and nothing says so (row 52). In a smaller way, a service that fails stops whoever is waiting for its answer (row 55).  
**Residual:** Once this is built, a service that always uses its full share still slows down the others.

### T25 — A flood of messages hides what matters

**Adversary:** C-NODE-EXEC. A simple mistake in a service does the same.  
**Defence:** For a person: a limit for each sender, and critical messages that always stay in view (RFC v0.5-005). For the audit trail: a kind of record that can come without limit does not push out the others (RFC-0.41-001).  
**Today:** **The first is not built.** When the queue of a presentation is full, a critical message is dropped like any other (row 67). The second holds for changes of the running task, and not for messages (row 66).  
**Residual:** In both places the loss is counted and said on the console. Nothing says *what* was lost.

## The separation of programs

### T26 — A program reaches memory that is not its own

**Adversary:** C-NODE-EXEC  
**Defence:** Each task has a page table of its own. The kernel's pages are in it without the right for user mode, and none of them is both writable and executable (RFC 009). The kernel copies from or to an address that a program gives only after it has checked each page in the table of that program (RFC 039).  
**Today:** Built, and tested from a program. `svc-fault` reads, writes and jumps into a page of the kernel, writes its own code and reads below its stack, once each, and the `svc` tier requires that each ends in the kernel's fault line for that address (MM-VM-001, MM-VM-003, MM-VM-004). **Not shown:** the read, the write and the jump into the kernel failing for their own reason -- a kernel that allowed them does not boot to the tier. Of the wrong addresses, the tests give the kernel a null one, one of its own, a page that is not there, a page of the program's own code, the registers of the serial port, and a buffer that ends in a page that is not there (MM-VM-010).  
**Residual:** One wrong flag in the mapping of the kernel would open all of it to every program. A device is not held back by these tables at all (T5).

## Threats of functions that do not exist yet

The RFCs v0.3 to v0.9 designed much that was never built, and each names the threats to its own function: 117 in all, `T-30` to `T-255`. The list on this page was written in 0.15 without them. **They are not lost:**
[Designs That Were Not Built](../requirements/designs-not-built.md) says which RFC holds which. Whoever builds such a function answers its threats first, and adds here what is real.

## Threats out of scope

Version 1.0 does **not** defend against these.

| Code | Threat | Why |
|---|---|---|
| OS1 | The root key is stolen, and the attacker can write to the disk of a node | Nothing can repair it. The node has to be set up again by hand |
| OS2 | The build machine is taken over before anything is signed | The operator has to keep it clean |
| OS3 | A quantum computer breaks Ed25519 | Signatures that resist it are a subject of research here |
| OS4 | Several nodes lie together | Defending against this comes after 1.0 |
| OS5 | An attacker with lasting physical access gets round the protection of the case | That protection is in the hardware |
| OS6 | Reading secrets from time, power or radiation | The primitives have some protection, and nothing is claimed |
| OS7 | An insider who may use the root key does so for harm | This needs rules for people, not a technique |
| OS8 | Messages hidden in the timing of the audit ring | Possible, and not prevented |
| OS9 | Something before or below the kernel is hostile: the firmware, the boot loader, a kernel image that somebody replaced, a device that writes where it wants | Nothing on a node can notice it. That needs hardware that vouches for the kernel, and an IOMMU. Both come with real hardware, in version 2 or later |

## What the operator has to do

| Duty | Today |
|---|---|
| **Keep the root key offline,** in cold storage | No node trusts a key yet (row 6). There is no command to replace or revoke one |
| **Guard the hardware.** A node that others can reach needs a case that shows tampering | The serial console is also a way in for the test input of row 62 |
| **Keep the build machine clean,** and check that a build is reproducible | `cargo xtask two-build-check` |
| **Watch the audit trail,** and read the trust report of each release | The trail is on the console only (row 37). The report does not yet say what each service may do (row 61) |
| **Ask nodes for their attestation again, regularly** | Not possible: a node answers nobody |
| **Follow the playbook after an incident** | The [recovery guide](../operations/recovery-guide.md) covers one failure (row 43) |

---

*`cargo xtask consistency-check threat-model` holds that the numbers have no gap, that each threat names at least one RFC that shipped (T23 excepted, while it has no defence), and that other pages count them right. It does not
judge whether a defence works.*
