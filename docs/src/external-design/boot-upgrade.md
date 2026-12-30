# External Design — Boot & Upgrade

**Read against the tree at:** 0.57

*Subsystem 4 of 9. Anchored to FR-BOOT-001…003, NFR-REL-003 and
`fjell-bootctl` / `fjell-bootctl-model` / `fjell-upgraded`.*

## 1. Responsibility

This subsystem covers three requirements: the boot chain verifies what it loads
(FR-BOOT-001), only a defined minimal set of services starts at boot
(FR-BOOT-002), and OS updates are atomic with rollback (FR-BOOT-003,
NFR-REL-003).

## 2. External surface

### Boot slot model (as-built, `fjell-bootctl-model`)

**This is a model and a boot-control block, not two bootable images.** The slots
are values in the block: there is one kernel image, and no code starts another (E-178).
`fjell-bootctl-model` is a state machine that its own tests run; no service links it. The service,
`fjell-bootctl`, holds the block that `fjell-upgrade-format` defines.

```text
BootModel {
  slot_a, slot_b           : SlotState,
  active                   : Slot,        // currently booted
  pending                  : Option<Slot>,// staged for next boot
  last_known_good          : Slot,        // rollback target
  boot_count_since_confirm : u8,          // boots since the last health confirmation; limit BOOT_COUNT_MAX = 3
}
```

`Slot::A.other() == Slot::B`. *Intended:* an upgrade stages a new image into the
inactive slot, verifies it and marks it pending; the next boot switches `active`, and
a failed boot rolls back to `last_known_good`.

### Initial service set (FR-BOOT-002, as-built; the requirement is **not met**)

The kernel starts `init`. `init` then starts the boot's services one after another, in an order written in
its source (`crates/services/fjell-init/src/main.rs`): `configd`, `cap-broker`, `auditd`, `service-manager`,
a sample service, `neg-test`, `semantic-stream`, the presentations (`proxy-braille`, and `proxy-text` unless
the test machine says it is absent), then the device and storage plane (`devmgr`, the block driver,
`storaged`), `bootctl`, `upgraded`, `powerd`, `verifyd`, `rootfsd`, `snapshotd`, `syncd`, the network
services (`driver-virtio-net`, `netd`, `secure-transportd`), `diagnosticsd`, `fleetd`, `measuredd`,
`attestd`, `recoveryd`, and the console driver. The `svc-*` images that tests use are started by the test
that uses them. The order is fixed and explicit. **The set is not minimal**: no profile or configuration
selects a smaller one, and FR-BOOT-002 asks for a boot limited to a defined minimal set.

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
| FR-BOOT-002 Minimal initial services | Explicit ordered bring-up of the minimal set | **Not met.** Built: an explicit, fixed order in `fjell-init` (§2). The set it brings up is the whole boot, not a minimal one |
| FR-BOOT-003 Atomic upgrade | A/B slots; stage → verify → switch; rollback | **Not met** (E-178). Built: the boot-control block and its rules (`fjell-bootctl`), and the anti-rollback rule |
| NFR-REL-003 Update resilience | Power loss / verify failure cannot brick: unconfirmed slot is not booted | **Not met**, there being no update. Built: a boot-control write survives a power cut |
| FR-SEC-004 Secure failure | Verify failure → do not switch, keep previous slot, audit | **Not met for updates** |

## 4. Verifiable boot chain (external contract)

The decision the boot makes over the two boot-control copies (`decide_bcb`, which
`select_bcb_sectors` calls) and the write-back that follows are machine-checked in
Verus (the boot-control target; `cargo xtask verus-count` states its figures and what each counts): a new block only when both copies are
damaged, the higher generation wins and A the tie, no write over a copy this version
does not understand or could not read, the generation refused at the top of its
range, and a write-back stopped or torn at any point leaves a usable copy from any
state it can leave. **It is release-gated**: a failing proof blocks a release
(RFC-0.57-006, on the owner's ruling of 2026-12-27). It does not cover the
checksum or byte layout (property tests do), nor a write that lands after it was
refused. Nothing on a node verifies the image that boots: the measurement chain
(`fjell-measuredd`) records the digest of the service images the kernel embeds, and attestation
(`fjell-attestd`) signs what it read about the boot with a fixed development key. No service reads
either to decide anything, so neither is evidence that a verification consumes.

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
  anything). On a boot where `bootctl` holds no usable block the first is not run: the
  scenario prints `NEG:UPGRADE:ACTIVE_SLOT_WRITE:NOT_APPLICABLE` and the `boot-control-unusable`
  profile requires that line. The two that rested on `verifyd`'s `VERIFY` were removed in 0.57
  (E-191): no service verifies a signature, so no tier can show one refused.

## 6. Related subsystems

Nothing in this subsystem depends on [Security & Trust](./security-trust.md): no service verifies a
signature or reads the trust anchor (E-191). The boot-control decision and its refusals are `fjell-bootctl`'s
and `fjell-upgrade-format`'s. [Audit & Observability](./audit-observability.md) describes the audit ring;
no upgrade transaction exists for it to record.
