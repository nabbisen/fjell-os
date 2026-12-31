# ADR-0006 — User-Space Driver Model


**Status:** Accepted  
**Date:** 2026-05-12  
**Milestone:** M6

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** `sys_platform_info_get` (which no service calls), `sys_mmio_map` and `sys_dma_alloc` exist, the MMIO window is pre-mapped kernel-only, DMA frames are mapped at user VA `0x6000_0000` upward, and a request over RAM is refused.
> - **Never built:** a device tree handed to services, an IOMMU, and multi-page DMA.
> - **Changed since:** the kernel does not scan the virtio slots for a magic value: `sys_platform_info_get` returns the base of the virtio region from the static MMIO table. Mapping needs an `MmioRegion` capability with `MMIO_MAP` and DMA a `DmaRegion` capability (not `TaskCreate`; the M8 deferral is done). DMA addresses come from one kernel-wide bump counter, not a per-task allocator, and none is reused. The block device is driven by `storaged`; the `driver-virtio-blk` binary is still a stub that exits.
> - **Replaced:** the scan and the `TaskCreate` gate, by [ADR-0.57-001](./ADR-0.57-001-how-authority-is-given-named-and-ended.md).
> - **Current:** [kernel](../external-design/kernel.md), [services](../external-design/services.md).

---

## Context

M6 introduced the first real device driver in Fjell OS: a virtio-mmio block device
driver.  The design document specifies that device drivers must run in user space and
receive only the capabilities they need (DEV-001 through DEV-006).

Three kernel primitives were required:

1. `sys_platform_info_get` — discover the physical address of the virtio-mmio block device
2. `sys_mmio_map` — map a physical MMIO range into the calling task's address space
3. `sys_dma_alloc` — allocate physically-contiguous memory for DMA virtqueue buffers

Implementation encountered several challenges:

- **QEMU legacy virtio (version 1):** QEMU virt's virtio-mmio uses the legacy interface
  (`version=1`), not the modern `version=2` interface.  Register layout, feature
  negotiation, and queue setup differ between versions.
- **DMA physical address alignment:** The DMA buffer must be 4 KiB-aligned for
  `QueuePFN` to be correct (device PA = base + ring offsets).
- **DMA user-space mapping:** DMA frames allocated from kernel RAM (0x80000000+)
  cannot be mapped at their physical address in user tasks because the kernel shares
  L2 entry 2 (VPN[2]=2) with all tasks via `clone_kernel_half`.  Adding the U bit to
  pages in that range would modify shared page table pages.
- **MMIO kernel RAM overlap:** `sys_mmio_map` with no bounds check could map kernel
  text/data into user space (RFC 005 fixed this).

---

## Decision

### sys_platform_info_get

The kernel scans all 8 virtio-mmio slots (0x10001000–0x10008000) at syscall time to
find the device with `magic=0x74726976`, `device_id=2` (block).  The scan runs with
the calling task's satp, so all 8 slots are pre-mapped kernel-accessible (R|W, no U)
in every task's page table from `spawn.rs`.

**Known limitation:** Scanning in the kernel and pre-mapping MMIO in all tasks is a
violation of the kernel mechanism-only principle.  A proper implementation would have
the kernel expose a raw DTB pointer and let `devmgr` perform device discovery.  This
is tracked as future work.

### sys_mmio_map

Maps the requested physical range (page-aligned) into the calling task's page table
with R|W|U permissions.  Uses `remap_page` to allow upgrading pre-existing
kernel-accessible (R|W) mappings to user-accessible (R|W|U).

**RFC 005 security fix:** Requests overlapping `RAM_BASE..RAM_END` are rejected
unconditionally to prevent user-space from mapping kernel memory.

**RFC 004 capability gate:** Caller must hold `CapKind::TaskCreate` or similar device
capability.  Currently gated by bootstrap TaskCreate; a proper `MmioRegion` capability
is deferred to M8.

### sys_dma_alloc (RFC 007)

DMA frames are allocated from the kernel frame allocator and mapped at user VA
`0x60000000+` (VPN[2]=1).  VPN[2]=1 is NOT shared via `clone_kernel_half` (which only
copies VPN[2]=2), so `map_page` succeeds without `AlreadyMapped` collision.

The physical address (kernel RAM PA) is returned as `device_pa`; the device uses it
directly since QEMU has no IOMMU.

**Earlier rejected approach:** A static 16 KiB `DMA_BUF` with `#[repr(align(4096))]`
was used in M6 as a workaround for the shared L2 conflict.  This was replaced by the
per-task VA allocator in RFC 007.

### virtio-blk driver

All virtio-blk initialization and I/O is driven inline from `fjell-init` in M6/M7
(not from the `fjell-driver-virtio-blk` binary, which is a stub).  This is a
deliberate smoke-test simplification; the stub exists to reserve the ImageId and will
be implemented as a real IPC service in M8.

---

## Consequences

- Device drivers can access MMIO after receiving a mapped VA from `sys_mmio_map`.
- DMA memory is usable by user-space drivers and the device simultaneously (VA for CPU,
  PA for device).
- The singleton static `DMA_BUF` (M6) is replaced by a per-task VA bump allocator
  (RFC 007, M7.1), allowing multiple concurrent DMA users.
- `sys_platform_info_get` will be replaced by DTB handoff in M8.
- Full capability-based MMIO gating is deferred to M8 (`MmioRegion` capability).

---

## Security Boundary Impact

MMIO and DMA boundaries are the highest-risk kernel boundaries.
At v0.1.x both are unenforced (see RFC 030 audit). v0.2 closes them
via RFC 035 (MmioRegion) and RFC 036 (DmaRegion).

## Deferred Work

- MmioRegion capability ABI (v0.2: RFC 035).
- DmaRegion capability + zeroize/quarantine (v0.2: RFC 036).
- IOMMU integration (v0.3).
- DTB-driven device discovery (v0.3).
- Multi-page scatter-gather DMA (when a device needs it).

## Related RFCs

- RFC 005 (MMIO RAM Exclusion), RFC 007 (Per-Task DMA Allocator)
- RFC 016 (MMIO Region Capability stub), RFC 017 (DMA Region Capability stub)
- RFC 035, RFC 036 (v0.2 closure)
- RFC 030 (MMIO/DMA Boundary Audit, v0.1.3)
