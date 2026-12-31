# ADR-v0.4-001 — User-space virtio-net Driver with Capability-gated Net Access

**Status:** Accepted  
**Date:** 2026-05-19 (v0.4.0, RFC v0.4-001)

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** the driver is a user-space service image, with a host-testable `Ring` core.
> - **Never built:** the capability path: `NetDevice` is installed nowhere, so the broker's rows for it confer nothing; no packet flows (the driver finds the device and exits, `netd` exits), no interrupt is bound, and no DMA grant is made to the driver.
> - **Changed since:** the driver holds an `MmioRegion` that covers all eight virtio transports, as does `storaged` and the test image, so *no other service may access the device registers* is not true. The capability values and image ids are corrected in place below.
> - **Current:** [Known Limitations](../releasing/v1-limitations.md#row-25) (row 25), [services](../external-design/services.md).

---

## Context

Fjell OS needs network connectivity for update metadata fetch, diagnostics
push, and attestation.  ADR-0012 established that general network access must
not precede security closure.  v0.4.0 is the first release where the security
posture is considered sufficient for minimal, operator-gated network use.

The question is: where does the virtio-net driver live, and how is access to
it constrained?

## Decision

The virtio-net driver runs entirely in user-space as a service process,
not in the kernel.  Access to the network device is mediated by two new
capability kinds: `CapKind::Interrupt` (0x0018) for IRQ binding and
`CapKind::NetDevice` (0x0019) for packet send/receive authority.

cap-broker enforces the policy: only `VIRTIO_NET` (ImageId 23) may
receive `CapKind::NetDevice`, and only `netd` (ImageId 24) may acquire a
`NetDevice` capability via cap-broker brokerage.  No other service may
access the device registers or DMA buffers directly.

The virtio ring abstraction (`Ring`, `RING_SIZE=16`, `NET_RING_DESCRIPTORS=16`)
is implemented in a host-testable core library (`fjell_driver_virtio_net`),
separate from the driver binary, so that the ring logic can be unit-tested
without MMIO.

## Consequences

- Network packet flow: `virtio-net driver → netd → secure-transportd → services`.
- No service can bypass this path; the kernel mediates all capability grants.
- The host-testable core library approach (features, ring, state, MMIO
  register map) allows CI to verify correctness without QEMU.
- DMA region grants are scoped to the driver and revoked on driver fault.
- IRQ handling uses the new `sys_irq_bind` / `sys_irq_wait` / `sys_irq_ack`
  syscalls; kernel handles IRQ demultiplexing.
