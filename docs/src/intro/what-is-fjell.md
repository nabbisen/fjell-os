# What is Fjell?

**Read against the tree at:** 0.57

> **Fjell OS is a verifiable, capability-based operating system for
> high-assurance edge and fleet nodes where every authority, update,
> recovery action, and runtime state must be explainable.**

The design rests on the four things below. **Not all of them are delivered**, so each says what is
true today.

**Authority is a handle, never an identity.** A service can only do what a
[capability](../reference/capability-model.md) in its capability space allows —
and if that word is new, that link is the place to start: it is the one idea the
rest of this project is built on. There is no ambient authority beyond two calls
(writing a console byte, and reading the virtio region address): no
root user, no implicit file access, no default network. Every grant is
explicit and typed.

*Today:* the kernel checks a capability on every call that needs one. The grants a node starts with are
fixed in its image, and nothing on the node verifies a signature over them.

**Every action leaves evidence.** The goal is that an auditor can reconstruct what a
node did, and why, from its records alone: that is what "explainable" means here.

*Today:* the kernel records typed audit events and the node prints them on its
console. **They are not signed, they are not kept through a power cycle, and most
refusals leave no record.** The
[Trust Report](https://github.com/nabbisen/fjell-os/blob/main/releases/trust-report.txt)
describes a release, not what a node did.

**The security core is small and checked three ways.** The kernel runs on
RISC-V (Sv39, single-hart at v1.0) with services isolated in user mode.
Beyond the conventional test tiers (host tests, property tests, QEMU smoke
and negative tests, and CI fuzzing of six byte decoders — the store, boot-control and handover decoders are not among them), the release-critical invariants — capability
rights can never be amplified, and a revoked lease can never be reused — are
formally proved in Verus and machine-checked as a release gate.

**Updates and recovery are first-class.** A node is meant to take an update only
when it verifies, and to return to the last good system when the new one fails.

*Today:* **a running node cannot be updated.** The rules exist (bundles signed on the host, a
counter that refuses an older release, two boot-control copies whose handling is
formally proved), but nothing writes a new system to the node's disk or starts one from it.
[The limitations page](../releasing/v1-limitations.md) lists what is missing, in
row 42.

Fjell is written in Rust (`no_std` kernel and services) and targets QEMU
`virt` as the validated v1.0 profile, with real-hardware deployment tracked
as a post-v1.0 milestone.

## Inclusion is a primary goal — and this is how far it goes

Alongside assurance, **inclusion is one of Fjell's primary goals.** The
mechanism is architectural: a service does not draw pixels, it emits *meaning* —
state, choices, warnings, the actions it offers — as a structured stream, and a
separate **presentation proxy** renders that stream. Because rendering is not the
OS core's job, a screen, speech, braille or a simplified summary are meant to be
different proxies on the same core, not different products. That is also what
keeps a GUI stack out of the core, and it is why the design does not try to
enumerate categories of user: it makes presentation something anyone can supply.

That is a **goal and a mechanism, not a delivery.** Today two presentations
exist, both text on a serial console — `proxy-text`, and `proxy-braille`, which
writes braille cells to the console (no braille display has been driven); there
is no speech presentation, no way for a person to answer the node through any
presentation, and nothing has been tested against an accessibility standard or
with people.
The full list is on one page, beside the claim it qualifies:
[what does not exist yet](../releasing/v1-limitations.md#accessibility-and-inclusion--what-does-not-exist-yet).
The [roadmap](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md) records
what follows, and nothing here says more is done than is listed.

For who this is for, read [Why Fjell?](why-fjell.md). For the architecture,
start at the [Overview](../architecture/overview.md). For what Fjell
deliberately does not do, see [v1.0 Non-Goals](../releasing/v1-non-goals.md).
