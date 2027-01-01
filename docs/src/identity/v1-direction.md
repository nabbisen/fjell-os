# Direction and Identity

**Status:** Normative — decided in [RFC 061](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/061-v1-direction-and-identity.md), and changed only by another RFC of that kind.

**Read against the tree at:** 0.57

> **Fjell OS is a verifiable, capability-based operating system for high-assurance edge and fleet nodes where every authority, update, recovery action, and runtime
> state must be explainable.**

*Explainable* is more than readable. Whoever got authority, whatever was updated, whatever was recovered: each leaves a record that is signed, typed, and can be read by a machine and checked by
somebody else. **That is the direction. [What holds today](#permanent-invariants) is less.**

The interface is **meaning, not pixels**. Services say what their state is and what can be done. A separate program, the presentation, decides how a person perceives it. This is how
**inclusion** becomes possible, and inclusion is a main goal beside assurance.
[What a person cannot do yet](../releasing/v1-limitations.md#accessibility-and-inclusion--what-does-not-exist-yet) is written down.

## Who it is for

Every trade-off is judged against these four, and not against *edge* in general.

| | Node | What it needs |
|---|---|---|
| **A1** | **Industrial gateway**, on the control network of a substation, a factory or a water plant | Works for 5 to 10 years. Changes only in agreed windows. Every action can be traced to a signed authority |
| **A2** | **Sensor or edge node**, one of 10² to 10⁵, with little power and an unreliable connection | Works offline. The operator can verify its state without access to it. One that is taken over does not endanger the others |
| **A3** | **Regulated field device**, under IEC 62304, IEC 61508, ISO 27001, IEC 62443 or similar | An auditor can reconstruct any state from the records. The supply chain can be checked from end to end. No remote shell |
| **A4** | **A1 with a person beside it** who follows its state, its warnings and its choices by speech, by braille or in simplified form, and not on a screen | The same core, the same capabilities and the same audit trail. Only the presentation differs |

A4 was added by RFC-0.33-002, from the founding requirements (§3.1). Today there are two presentations, text and braille, both on a serial console, and nobody can answer a node through either.

**Not aimed at before version 1.0:** general-purpose servers and web hosting, desktops and laptops, phones and other devices for consumers, container platforms, and vehicles or anything else that needs a
reaction within a guaranteed time. Each would be plausible by itself. Together they would make of Fjell OS a second-rate general-purpose system (RFC 061 §1, §3.4). This leaves out no *person*: A4 is on the
list above. What Fjell OS does not have, and why, is in [Non-Goals](../releasing/v1-non-goals.md).

## Permanent invariants

**What needs one of these to be weaker is not a Fjell feature.** Each is a promise about the design. The last column says whether the code keeps it today.

| # | Invariant | Held today? |
|---|-----------|-------------|
| I1 | Authority is by capability handle, not by ambient identity | **Mostly.** Two calls need no capability and reach beyond the caller: writing to the console, and reading the address of the virtio device region (row 54) |
| I2 | Every grant has a reason traceable to a signed authority | **No.** Grants come from tables compiled into the system image. No grant says what it is for, and nothing about one is signed. The kernel records most changes of authority |
| I3 | Every grant is bounded by a lease with explicit revocation | **Yes**, with named exceptions: `init`, which creates the leases, and one capability in each of two test programs. The `bootstrap-leases` check holds this |
| I4 | Every privileged action emits a typed semantic record | **No.** Capability, lease, message and task events are recorded. Mapping a device, DMA, binding an interrupt and restarting are not, and neither are many refusals (rows 11 and 45). No record survives a power cut (row 37) |
| I5 | Updates are content-addressed, signed, anti-rollback-bound, and locally confirmed before commit | **No.** A node cannot be updated (row 42) |
| I6 | Kernel code is `forbid(unsafe_code)` except behind classified, audited boundaries | **Partly.** Every unsafe site has a category and a written reason, and a release gate checks that. The kernel crate itself does not carry `forbid(unsafe_code)` |
| I7 | No code path bypasses W^X for kernel memory | **Yes, by its callers.** No mapping is both writable and executable. The mapper would not refuse one (row 46) |
| I8 | Recovery from a corrupted root of trust is bounded and auditable | **No.** No command or node can revoke or replace a trust anchor (row 43) |

*Row 11* means row 11 of [Known Limitations](../releasing/v1-limitations.md#row-11).

## Chosen for now

These can change from one minor version to the next, with a reason in writing.

| # | Choice | Today |
|---|---|---|
| P1 | RISC-V (`rv64gc`) comes first. ARM64 comes after the first real RISC-V board | No real board has been booted (row 1) |
| P2 | QEMU `virt` is the first supported machine. The first board is the VisionFive 2 | Its profile is provisional (row 1) |
| P3 | `cap-broker` hands out authority, by a policy that is a file | The policy is part of the broker's program. There is no file |
| P4 | The semantic catalog is version 1 | Yes |

**What version 1.0 freezes** — the system calls, the kinds and rights of capabilities, leases, the semantic catalog, the audit record, the bundle, the messages between services, the boot-control block and
the capability manifest — is in [Interface Stability](../abi/policy.md), with what notices a change to each.

## The network

Fjell OS is not an operating system without a network. **What is ruled out is a network that every service can use.** What is wanted: access by capability, manifests that name the destinations, and control traffic that is
measured and protected.

> No service routes packets without holding a capability that names a specific network device and a specific lease.

Today no packet moves (row 25).

## The Trust Report

Every release has to ship a report that shows what the system may do, and on what evidence. RFC 061 fixes its six sections. **The first three do not hold what they must yet** (row 61):
[Trust Report](../dev/trust-report.md) says what each contains.

## Research

Experimental work, for example on formal methods, on the authority of AI agents or on saving energy, lives outside `crates/`, in a workspace of its own (`research/`, which does not exist today). It comes in only

- with an RFC,
- shown to work for at least one of A1 to A4,
- past the checks for unsafe code, for reproducible builds, and the whole test run,
- **and without making I1 to I8 weaker.**
