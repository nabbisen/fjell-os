# ADR-0.57-002 — Development Crypto Ends by a Condition, Not a Version

**Status:** Accepted
**Date:** 2026-12-31 (0.57; the owner's decision)
**Replaces in part:** ADR-0011, its time limit (*"only for v0.1.x. v0.3 replaces it"*) and nothing else.

**Read against the tree at:** 0.57

## Context

ADR-0011 allowed development crypto for v0.1.x and said that v0.3 would replace it. v0.3 came and went, and nothing noticed. At 0.57
development crypto is the only crypto that a node uses: `attestd` signs its record with a digest keyed by a constant that is in the
public source. Anyone who reads the source can make the same signature.

A new version number could be missed in the same way. What matters to a reader is not when it ends, but what a node may claim until
then.

## Decision

1. **Development crypto stays until hardware-backed trust is delivered.** No version number ends it.
2. **Until then, a node does not prove that it is authentic, and nothing may say that it does.** This holds for a page, a record, a
   line on the console and a line on the display. Where one of them speaks of a signature or a verification that rests on the
   development key, it says that the key is a development key.
3. **Development crypto may be replaced sooner where hardware is not needed.** Checking a signature on a release or a policy needs
   only a public key. Step 3 of the [forward plan](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md) does that with real
   cryptography, and this decision does not hold it back. What waits for hardware is the node vouching for itself, because that needs
   a secret that the source and the disk do not give away.

"Delivered" means that a provider backed by hardware signs on a node that has booted on that hardware. An interface, a document or a
simulated provider is not delivery.

## Consequences

- An attestation record from a node today shows what the node read. It does not show which node made it, or that a node made it at all.
- Real signature checking, when it comes, will let a node refuse a changed release. It will not let the node prove to anyone else that
  it did.
- Anyone who adds a line about signing or verifying has a rule to hold it against.
- The date is open, and that is the cost. Hardware is not ordered in the forward plan.

## Current pages

[Security and trust](../external-design/security-trust.md),
[measurement and attestation](../architecture/measurement-and-attestation.md),
[Known Limitations](../releasing/v1-limitations.md).
