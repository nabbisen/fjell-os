# External Design — Boot & Upgrade

*Subsystem 4 of 9. Anchored to FR-BOOT-001…003, NFR-REL-003 and
`fjell-bootctl` / `fjell-bootctl-model` / `fjell-upgraded` at v0.21.2.*

## 1. Responsibility

This subsystem covers three requirements: the boot chain verifies what it loads
(FR-BOOT-001), only a defined minimal set of services starts at boot
(FR-BOOT-002), and OS updates are atomic with rollback (FR-BOOT-003,
NFR-REL-003).

## 2. External surface

### Boot slot model (as-built, `fjell-bootctl-model`)

**This is a model and a boot-control block, not two bootable images.** The slots
are values in the block: there is one kernel image, and no code starts another (E-178).

```text
BootModel {
  slot_a, slot_b : SlotState,
  active         : Slot,        // currently booted
  pending        : Option<Slot>,// staged for next boot
  last_known_good: Slot,        // rollback target
}
```

`Slot::A.other() == Slot::B`. *Intended:* an upgrade stages a new image into the
inactive slot, verifies it and marks it pending; the next boot switches `active`, and
a failed boot rolls back to `last_known_good`.

### Minimal initial service set (FR-BOOT-002, as-built)

The boot brings up, in order: `init`, `configd`, `cap-broker`, `auditd`,
`service-manager`, then the device and storage plane. This matches the
requirement's candidate set (init, capability broker, configuration, audit,
state store, device manager, semantic output).

### Upgrade transaction (**not built**)

*Intended:* the new image is written to the inactive slot, its signature and health
are verified before the slot is confirmed, and the switch is atomic on reboot.

*As built:* `fjell-upgraded` asks `secure-transportd` for an update index, says
whether it got one (in the recorded boots it did not), and exits. It runs no
anti-rollback rule and holds no record: the rule, `check_rollback`, is run by host
tests and by no service. It writes nothing. This section called the intended behaviour as-built until
2026-12-28 (**E-178**).

## 3. Requirements coverage

| Requirement | Design response | As-built evidence |
|---|---|---|
| FR-BOOT-001 Verifiable boot | Kernel + initial services + config integrity checked | **Not met.** Built: the kernel measures the service images it starts (the measurement chain). Nothing on a node checks a signature or refuses an image (E-191), and the kernel and the configuration are not measured |
| FR-BOOT-002 Minimal initial services | Explicit ordered bring-up of the minimal set | boot spawn order, `fjell-init` |
| FR-BOOT-003 Atomic upgrade | A/B slots; stage → verify → switch; rollback | **Not met** (E-178). Built: the boot-control block and its rules (`fjell-bootctl`), and the anti-rollback rule |
| NFR-REL-003 Update resilience | Power loss / verify failure cannot brick: unconfirmed slot is not booted | **Not met**, there being no update. Built: a boot-control write survives a power cut |
| FR-SEC-004 Secure failure | Verify failure → do not switch, keep previous slot, audit | **Not met for updates** |

## 4. Verifiable boot chain (external contract)

The decision the boot makes over the two boot-control copies (`decide_bcb`, which
`select_bcb_sectors` calls) and the write-back that follows are machine-checked in
Verus (boot-control target, 13 obligations): a new block only when both copies are
damaged, the higher generation wins and A the tie, no write over a copy this version
does not understand or could not read, the generation refused at the top of its
range, and a write-back stopped or torn at any point leaves a usable copy from any
state it can leave. **It is release-gated**: a failing proof blocks a release
(RFC-0.57-006, on the owner's ruling of 2026-12-27). It does not cover the
checksum or byte layout (property tests do), nor a write that lands after it was
refused. The measurement chain (`fjell-measuredd`) and attestation
(`fjell-attestd`) provide the integrity evidence that verification consumes.

## 5. As-built scope limits & gaps

- **A node cannot be updated.** Limitations row 42, Errata **E-178**.
- **No real-hardware boot.** The validated profile is QEMU `virt`; the
  VisionFive 2 profile is provisional (requirements limitation item 1, errata
  E-004).
- **Secure-boot CA design is out of MVP scope** (requirements §7.3). The host tools
  sign and check a release archive, a node checks no signature, and there is no
  certificate authority.
- **The upgrade path's negative tests are two, and none is about a signature.**
  `NEG:UPGRADE:ACTIVE_SLOT_WRITE_REJECTED` and `NEG:UPGRADE:HEALTH_FAILURE_NOT_CONFIRMED`
  are emitted at run time and release-gated (`bootctl` refuses; it does not verify
  anything). The two that rested on `verifyd`'s `VERIFY` were removed in 0.57
  (E-191): no service verifies a signature, so no tier can show one refused.

## 6. Related subsystems

Boot verification depends on [Security & Trust](./security-trust.md) (signature
verification, trust anchor) and [Audit & Observability](./audit-observability.md)
(the append-only store that records upgrade transactions).
