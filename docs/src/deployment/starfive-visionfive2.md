# Fjell OS — StarFive VisionFive 2 Deployment Guide

**Read against the tree at:** 0.57

*Implements RFC-v0.12-005. This is the planned first hardware deployment
target beyond QEMU `virt`.*

> **No board has ever booted Fjell (E-004; [v1.0 Known Limitations](../releasing/v1-limitations.md), row 1).** Steps 1 and 2 run on a
> host. Steps 3 to 5 and the failure table describe the bring-up that is intended: the kernel has one platform, `qemu_virt`, and
> nothing reads `board-profile.toml`. Do not follow them as instructions that work.

---

## Prerequisites

| Requirement | Minimum | Confirmed by the project |
|-------------|---------|-----------|
| Board | VisionFive 2 (any RAM variant) | no |
| Firmware | OpenSBI ≥ 1.5, U-Boot ≥ 2023.10 | no (TODO) |
| MicroSD | Class 10 / A1, ≥ 4 GB | no |
| Serial cable | USB-UART 3.3V (e.g. CH340) | no |
| Host OS | Linux (amd64) | yes (steps 1 and 2 run) |
| Rust toolchain | Pinned in `rust-toolchain.toml` | yes |

---

## Step 1 — Build the kernel

```bash
cargo xtask build
# Output: target/riscv64gc-unknown-none-elf/release/fjell-kernel
```

---

## Step 2 — Print the Trust Report

```bash
cargo xtask trust-report --dry-run | head -20
```

`--dry-run` only prints the report. To check a committed report against the run summary it cites, use
`cargo xtask trust-report --verify`.

---

## Step 3 — Flash the SD card

*TODO: v0.12.1 — document the exact partition layout and flashing procedure
after first successful boot is confirmed. References RFC-v0.12-002 §5.*

Placeholder command (update once validated):

```bash
# Partition SD card as expected by VisionFive 2 U-Boot
# Then copy the kernel image
# dd if=target/.../fjell-kernel of=/dev/sdX bs=512 seek=<offset>
```

---

## Step 4 — Serial console setup

Connect the USB-UART adapter to the VisionFive 2 40-pin GPIO header:
- Pin 8 (UART TX from board) → adapter RX
- Pin 10 (UART RX to board) → adapter TX
- Pin 6 (GND) → adapter GND

```bash
screen /dev/ttyUSB0 115200
```

Intended boot output (no board has produced it; the kernel has no VisionFive 2 platform):
```
OpenSBI v1.x ...
U-Boot ...
Fjell kernel boot ...
TEST:M8:PASS        ← success marker
```

---

## Step 5 — Verify DTB handoff

> **Correction, 2026-09-16 (E-048): this does not happen yet.** The kernel
> forwards the firmware DTB pointer and parses nothing, no crate calls
> `fjell-dtb-validate`, and the marker below is emitted nowhere in the tree.
> Nothing reads `board-profile.toml` either. The step is kept because it
> describes the intended bring-up check, which belongs with the hardware work
> this guide is for (E-004); until then, treat its absence as expected rather
> than as a passing DTB check.

The DTB validation (RFC-v0.12-003) is intended to fire at early boot. On mismatch it would print:

```
FJELL-BOOT-FAIL: DTB R4 <mmio_address>
```

If it appeared, the firmware DTB device tree would not match the
`platform/starfive-visionfive2/board-profile.toml`. Update the profile
or the firmware to match.

---

## Failure modes (intended; no board has shown any of them, and the tree prints no `FJELL-BOOT-FAIL`)

| Symptom | Cause | Resolution |
|---------|-------|------------|
| No UART output after firmware | Kernel not loaded | Re-flash SD card |
| `FJELL-BOOT-FAIL: DTB` | DTB mismatch | Update board-profile.toml |
| Console output stops after the boot lines | A service did not start | Capture the serial log; read which `init` spawn line is the last |
| Reboots in a loop | Boot control recovery active | Copy the disk image to a file and run `cargo xtask disk explain <file>` |

---

## Trust spine

**No release archive has been signed yet**, no release public key is published, and no service bundle is built or signed. Today
there is nothing to verify a download with before flashing. The release checklist signs the archive from `1.0.0` on, with
`cargo xtask sign-bundle` (an Ed25519 signature over the archive's SHA-256). A signed release is then checked like this:

```bash
cargo xtask verify-bundle-sig \
  --bundle fjell-os-v<version>.tar.gz \
  --sig fjell-os-v<version>.tar.gz.sig \
  --pubkey <release-pubkey-hex>
```

It prints `PASS`, the SHA-256 of the file and the id of the key it checked with. Compare the last two with what the release
published (the key id is also what `cargo xtask key show` prints for a key).

*TODO: Attestation over hardware trust anchor (TPM/secure-element)
is not built, and has no milestone (RFC-v0.12-001 §4).*

---

## MMIO ordering note

The MMIO ordering audit (RFC-v0.12-004) was conducted on QEMU.
On real VisionFive 2 silicon, the JH7110 implements RVWMO without
the TSO extension. All MMIO-ORDER annotations were conservatively
applied for RVWMO. Any ordering regression discovered on hardware
should be filed against RFC-v0.12-004 directly.

---

*Full RFC specification: RFC-v0.12-005.*
*Board profile: `platform/starfive-visionfive2/board-profile.toml`.*
