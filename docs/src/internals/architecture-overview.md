# Architecture Overview

**Read against the tree at:** 0.57

```
┌──────────────────────────────────────────────────┐
│  Presentation proxies  (crates/services)         │
│  fjell-proxy-text · fjell-proxy-braille          │
├──────────────────────────────────────────────────┤
│  Semantic interface                              │
│  fjell-semantic-stream  (service)                │
│  fjell-semantic-format · fjell-semantic-v1       │
├──────────────────────────────────────────────────┤
│  User-space services  (crates/services)          │
│  init · service-manager · cap-broker · auditd    │
│  configd · storaged · devmgr · the rest          │
├──────────────────────────────────────────────────┤
│  The ABI                                         │
│  fjell-abi · fjell-syscall · fjell-service-api   │
├──────────────────────────────────────────────────┤
│  Core microkernel  (fjell-kernel)                │
│  boot · mm · task · scheduler · trap · syscall   │
│  ipc · capability · lease · audit ring · irq     │
│  arch/riscv64 inside the kernel crate:           │
│  CSR · Sv39 page tables · timer · satp           │
├──────────────────────────────────────────────────┤
│  QEMU virt  /  RISC-V 64                         │
└──────────────────────────────────────────────────┘
```

The kernel's architecture-specific code is `crates/fjell-kernel/src/arch/riscv64/`. The crates under `crates/arch/` (`fjell-arch`, `fjell-arch-riscv64`, `fjell-arch-arm64`) are stubs: no other crate depends on `fjell-arch`.

## Crate map

The exact set is the `members` list in the root `Cargo.toml`. By where a crate lives:

| Directory | What is there |
|---|---|
| `crates/fjell-kernel` | The kernel binary (`no_std`) |
| `crates/services/` | One binary per user-space service, plus the test services (`fjell-neg-test`, `fjell-svc-*`) and `fjell-sample-service`. Built for riscv64 only |
| `crates/drivers/` | The UART and virtio drivers |
| `crates/formats/` | The wire and storage formats, libraries the host can test (`fjell-audit-format`, `fjell-config-format`, `fjell-semantic-format`, `fjell-store-format`, …) |
| `crates/arch/` | The stubs named above |
| `tools/` | The host-side checks (`fjell-unsafe-audit`, `fjell-abi-snapshot`, `fjell-consistency-check`, `fjell-repro-check`, …) |
| `crates/fjell-*` | The rest, in three kinds, below |

The `crates/fjell-*` libraries:

| Kind | Crates |
|---|---|
| The ABI and what a service links | `fjell-abi` (numbers, kinds, rights, image ids), `fjell-syscall` (the user-space wrappers), `fjell-service-api` (tags, the receive loop's `Listener`), `fjell-sdk` (the stable facade), `fjell-cap-manifest`, `fjell-semantic-toolkit` (host-only) |
| Kernel logic, kept free of the kernel so the host can test it | `fjell-cap`, `fjell-ipc`, `fjell-lease`, `fjell-task`, `fjell-user-ptr`, `fjell-frame-alloc`, `fjell-fdt-header`, `fjell-dtb-validate` |
| Libraries the services and tools share | `fjell-keyring`, `fjell-trust-provider`, `fjell-sig-ed25519`, `fjell-sxt-crypto`, `fjell-replay-cache`, `fjell-fleet-sync`, `fjell-config-sync`, `fjell-semantic-v1`, `fjell-semantic-fanout`, `fjell-braille`, `fjell-canon` |
| Harnesses and checks | `fjell-proptest`, `fjell-bootctl-model`, `fjell-store-model`, `fjell-schema` |
| The project's own commands | `fjell-tools` (`cargo xtask`), `fjell-os` (the entry-point crate) |

## Trust boundary

The kernel is the only code that runs in supervisor mode. Drivers, filesystems and presentation run in user space with the capabilities they are granted, and a fault in one is contained to its address space: a user fault marks that task `Faulted` and the kernel carries on ([Trap and syscall](trap-syscall.md)). That is containment, not a smaller set of things to trust: the service images are embedded in the kernel image and are what a boot starts, and a compromised service is the adversary the [v1 threat model](../security/threat-model-v1.md) is written about.
