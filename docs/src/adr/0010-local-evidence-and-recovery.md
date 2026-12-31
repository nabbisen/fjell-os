# ADR-0010 — Local Evidence and Recovery

**Status:** Accepted  
**Date:** 2026-05-17 (v0.1.4, RFC 045) — captures decisions made in M7/M8  
**Supersedes:** ADR-0010 Inline Init Workaround (superseded by RFC 038)

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** this is not a production attestation scheme; a compromised kernel can forge any record; the evidence formats exist.
> - **Never built:** a snapshot (`snapshotd` exits at once), recovery decisions (`recoveryd` answers every request with an error), hardware-rooted trust, remote attestation, and persisted evidence.
> - **Changed since:** the record is not signed by a key held in the kernel: `attestd` produces a development digest (SHA-256 keyed by a constant in `fjell-trust-provider`), and the kernel holds no key and signs nothing. The attestation type is `AttestationRecordV2`. *Re-verify*, which the 0.57 note says was not examined, does not work: `verifyd` refuses every request.
> - **Current:** [measurement and attestation](../architecture/measurement-and-attestation.md), [recovery guide](../operations/recovery-guide.md), [Known Limitations](../releasing/v1-limitations.md) (rows 14, 43, 48).

---

## Context

Fjell OS is a security-oriented embedded system. When something goes wrong
— a store corruption, a signature failure, a missed health confirmation —
the system must be able to:

1. Record what happened (evidence).
2. Decide whether to continue or roll back (recovery).
3. Prevent the evidence from being silently dropped.

The related design question is: how much of this is "local" (no network,
no remote attestation) in v0.1.x vs. deferred?

---

## Decision

At v0.1.0, evidence collection and recovery are **entirely local**:

- The **measurement chain** is kernel-recorded and self-reported.
- The **local attestation record** is signed by a development-grade key
  held in the kernel binary.
- The **snapshot** captures system state at a point in time.
- Recovery decisions are made by `fjell-recoveryd` based on the snapshot
  and measurement chain — without any remote verifier.

This is not a production attestation scheme. It is the data shape that a
production scheme would use, verified locally.

---

## Consequences

- A compromised kernel can forge any measurement or attestation record.
  This is an explicit known limitation at v0.1.x.
- Local recovery (rollback, re-verify) works correctly within the trust
  model of a single, uncompromised boot.
- The evidence data shapes (`AuditRecord`, `SnapshotRecord`,
  `MeasurementEvent`, `AttestationRecordV2`) are ABI-stable enough to be
  repurposed when hardware-rooted trust arrives (v0.3).

---

## Security Boundary Impact

Evidence must surface security failures. At v0.1.2, many failure events
are missing from the evidence channels (see RFC 044 matrix). v0.2 (RFC 041)
closes the gap.

The measurement chain cannot be trusted if the kernel is compromised.
This limits the security claim to: "this system has not been compromised
above the kernel layer." Hardware-rooted trust (v0.3) extends the claim
to: "this firmware and kernel have not been tampered with."

---

## Deferred Work

- Hardware-rooted trust for measurement (v0.3).
- Remote attestation protocol (v0.4).
- Encrypted evidence export (no current milestone).
- Evidence visibility gaps: v0.2, RFC 041.

---

## Related RFCs

- RFC 020 (Audit Drain, M4), RFC 021 (Cap-Broker Policy Evaluation, M4)
- RFC 023 (BCB Mirror Selection Tests)
- RFC 039 (Safe User Copy + Real Audit Drain, v0.2)
- RFC 041 (Persistent Evidence Hardening, v0.2)
- RFC 044 (Evidence Export Audit, v0.1.3)

> **Note, 0.57 (RFC-0.57-002, E-178).** *"Local recovery (rollback, re-verify) works correctly"* is, for rollback, a statement about the
> boot-control block's rule, which host tests hold. On a node nothing stages a second slot, so a rollback that changes what runs cannot
> happen ([Known Limitations](../releasing/v1-limitations.md), row 42). *Re-verify* was not examined in this pass.
