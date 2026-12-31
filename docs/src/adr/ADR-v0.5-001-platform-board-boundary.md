# ADR-v0.5-001 — PlatformProfile / BoardProfile Boundary

**Status:** Accepted  
**Date:** 2026-05-19 (v0.5.0, RFC v0.5-001)

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** the two profile formats are content-addressed, `KeyPurpose::BoardProfile` exists, and the rule that a board names its platform by digest is held by the host tests of `fjell-platform-format`.
> - **Never built:** signed profiles (the formats carry no signature), the measurement of either profile into the chain (nothing appends the kinds), a board added without a kernel change (`devmgr` builds `qemu_virt_default` in code, and the kernel holds the MMIO table per image), and substitution detection (`devmgr` lists the profile that is built into it, and compares nothing).
> - **Current:** [Known Limitations](../releasing/v1-limitations.md#row-48) (row 48), [services](../external-design/services.md).

## Context

`devmgr` previously contained hard-coded device tables for the QEMU `virt` machine.
Adding a second board or a second architecture required editing kernel code.

## Decision

Introduce two signed, content-addressable profile formats:
- **`PlatformProfile`** — architectural family, ISA extensions, memory map, PLIC layout.
- **`BoardProfile`** — device list (MMIO, IRQ, DMA), recovery descriptor, and a
  `platform_ref` binding it to a specific `PlatformProfile` digest.

Both are measured into the chain (`MeasurementKind::PlatformProfileLoaded`,
`MeasurementKind::BoardProfileLoaded`) and their digests enter the attestation record.
A new `KeyPurpose::BoardProfile` (0x07) covers the signing anchor.

## Consequences

- Adding a board requires only a new signed `BoardProfile` — no kernel recompile.
- The digest chain makes profile substitution detectable.
- `fjell-dtb-derive` derives `BoardProfile` from the kernel-handed-off DTB at boot,
  *(**Correction, 2026-09-16 (E-048):** it does not. No crate uses
  `fjell-dtb-derive`, the kernel hands off no parsed DTB, and `devmgr`
  constructs `BoardProfile::qemu_virt_default` in code.)*
  *(**Update, 2026-09-25 (RFC-0.33-005):** `fjell-dtb-derive` was deleted; see
  ADR-v0.5-002.)*
  avoiding runtime FDT parsing in services.
- `devmgr` verifies `board.platform_ref == platform.profile_digest` before registration.
