# ADR-0011 — Development-Grade Crypto Before Hardware Trust

**Status:** Accepted  
**Date:** 2026-05-17 (v0.1.4, RFC 045) — captures decision made in M7

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** development-grade crypto is SHA-256 under a fixed constant, is not meaningful against anyone who can read the source, and a forger who reads the tree can forge any bundle.
> - **Never built:** verification (no service verifies a signature), the exercise of the upgrade and recovery paths with real data shapes, and the CI tests that an unsigned or tampered bundle is rejected (removed, E-191; `verify_dev` does not read the digest, so a tampered digest is not detected).
> - **Changed since:** there is no `dev-attest-m8-01` and no key in the kernel source. The constants are `[0xA5; 32]` in `fjell-trust-provider` and the signature `FJELL_OS_SIGNED_DEV_KEY_M7_001` in `fjell-verify-format`. `DevSignature` is 32 bytes and `SignedObject` is not generic; `fjell-attestation-format` has its own `SignedAttestationRecordV2`. **The time limit is not kept:** development crypto is the only crypto on a node at 0.57, and no hardware trust provider exists.
> - **Replaced:** the time limit, by [ADR-0.57-002](./ADR-0.57-002-development-crypto-ends-by-a-condition.md).
> - **Current:** [security and trust](../external-design/security-trust.md), [Known Limitations](../releasing/v1-limitations.md) (rows 6, 14).

---

## Context

Fjell OS needs signature verification for release bundles, policy, and
rootfs integrity. The design question is: should the first iteration wait
for hardware-rooted trust (TPM, DICE, fused key) before implementing
verification, or ship a development-grade stand-in now?

---

## Decision

Ship a **development-grade crypto stand-in** in v0.1.0:

- Verification uses SHA-256 keyed under a fixed constant
  (`dev-attest-m8-01` in the kernel source).
- The signature format (`DevSignature`) is structurally identical to
  what a production hardware-backed signature would use: `key_id`,
  `digest`, `sig` fields.
- The key and signature are not cryptographically meaningful against an
  adversary who can read the source tree.

This decision is time-boxed: development-grade crypto is **only** for
v0.1.x. v0.3 (Hardware Trust Abstraction) replaces it.

---

## Consequences

- Verification logic and data shapes are real and can be tested.
- The `fjell-verify-format`, `fjell-attestation-format`, and
  `fjell-config-format` crates use the same `SignedObject<T>` wrapper
  they will use with a hardware-backed key.
- Upgrade and recovery paths are exercised with real data shapes.
- An attacker who can read the source can forge any bundle. This is
  explicitly documented in the threat model (§12, Known Weaknesses #9).
- CI negative tests verify that *unsigned* or *tampered* bundles are
  rejected even with the development key.

---

## Security Boundary Impact

This decision introduces a known weakness: the verification boundary is
not cryptographically sound against an attacker with source access.

The boundary remains useful for:
- Testing the data pipeline (sign → verify → use) end-to-end.
- Verifying that unsigned bundles are rejected.
- Verifying that tampered digests are rejected.

It does **not** verify that the signer is trusted; only that the bundle
was not tampered with *after* the development-key signature was applied.

---

## Deferred Work

- Hardware-rooted key (TPM / DICE / PUF): v0.3.
- Production secure boot: v0.3+.
- Key rotation: no current milestone.
- Multi-key policy: no current milestone.

---

## Related RFCs

- RFC 012 (Real Digest Verification, M7)
- RFC 028 (ABI Inventory, v0.1.2)
- RFC 027 (Threat Model, v0.1.2) — §12 Known Weaknesses #9
