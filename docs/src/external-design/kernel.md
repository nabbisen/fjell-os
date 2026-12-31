# External Design — Kernel

**Read against the tree at:** 0.57

The kernel is the only program that runs in supervisor mode. Everything else is a user-space service.

| | |
|---|---|
| Requirements | FR-KRN-001 to 007, NFR-SEC-002, NFR-PERF-001 to 003 ([how far each is met](../requirements/requirements-status.md)) |
| Design rules | [Kernel](../design-rules/kernel.md) |
| Inside | [Memory Model](../internals/memory-model.md), [Task Model](../internals/task-model.md), [Trap and Syscall](../internals/trap-syscall.md) |
| Code | `crates/fjell-kernel`, and the parts that are tested on the host: `fjell-cap`, `fjell-lease`, `fjell-ipc`, `fjell-task`, `fjell-frame-alloc`, `fjell-user-ptr` |

## 1. Responsibility

The kernel does ten things and nothing else: CPU initialisation, minimal memory management, address-space separation, task management, scheduling,
IPC, capability management, interrupt management, minimal device abstraction, and starting the first service at boot. (The
[design philosophy](../internals/design-philosophy.md) groups them as five.)

It has no file system, network stack, GUI stack, font rendering, dynamic plugins or compatibility layer (NFR-SEC-002), and no heap.

## 2. What it offers

The boundary is the system call. `fjell-abi` gives each call its number, and `trap/syscall.rs` answers it. [System Calls](../api/syscalls.md) says what each one
does and what it needs, and [IPC Register Layout](../abi/ipc-register-layout.md) how a message travels in registers.

| Group | Syscalls |
|---|---|
| Scheduler / lifecycle | `yield`, `exit` |
| IPC | `ipc_call` (also reached via `ipc_call_words`), `ipc_recv` (also reached via `ipc_recv_msg`), `ipc_reply`, `ipc_send`, `ipc_try_recv` |
| Capability | `cap_copy`, `cap_mint`, `cap_delete`, `cap_revoke`, `cap_drop`, `cap_inspect`, `cap_bind_lease`, `cap_install` |
| Lease | `lease_create`, `lease_revoke`, `lease_inspect` |
| Task | `task_spawn`, `task_start`, `task_status`, `task_kill` |
| Hardware | `mmio_map`, `mmio_unmap`, `dma_alloc`, `dma_revoke`, `irq_bind`, `irq_ack`, `irq_wait` |
| Platform | `platform_info_get`, `platform_reboot`, `clock_now` |
| Audit | `audit_drain`, `audit_wait` |
| Debug (no capability; in every build, and the console path of every service) | `debug_write` |

**A call that reaches a resource needs a capability.** A reply needs none, because the call it answers is its authority. These also need none:
`yield`, `exit`, `cap_delete` and `cap_drop`, which reach nothing beyond the caller, and `platform_info_get` and `debug_write`, which do (row 54 of
[Known Limitations](../releasing/v1-limitations.md)).

**Every call that is declared is answered, or it is retired** (RFC-0.49-002). The `syscall-surface` check fails on one that is neither. The numbers of
the two retired calls, `DmaShare` (111) and `Reboot` (120), are not used again.

## 3. Device access

| What a driver needs | How it gets it | What the kernel checks |
|---|---|---|
| Device registers | `mmio_map` on an `MmioRegion` capability | The range is inside the region the capability names, and is not RAM. The pages are never executable. A task has at most 16 mappings, and all tasks together 64 |
| Memory that a device can use | `dma_alloc` on a `DmaRegion` capability: one zeroed page, with its address in the task and its address on the bus | The page belongs to the task until it is revoked or the task ends |
| An interrupt | `irq_bind`, `irq_wait` and `irq_ack` on an `Interrupt` capability | The capability names the line |

**The kernel controls what a driver can reach. It does not control what the device can reach.** A device reads and writes physical memory by itself,
without any page table. There is no IOMMU, so a driver can tell its device to read or write any address, the kernel's memory included. **A service
that holds the registers of such a device must therefore be trusted like the kernel** (row 53).

## 4. Errors

Every call returns a `SysError` in `a0`, or `Ok`. A refusal says what was wrong: `SlotEmpty`, `WrongType`, `InvalidCap` or `GenerationMismatch`,
`PermissionDenied`, `LeaseRevoked`. So a refusal gives nothing, and it does not hide that the slot or the object exists. `cap_bind_lease` is the
exception: it answers `PermissionDenied` whatever was missing.

## 5. Modules

`crates/fjell-kernel/src/`:

| Module | Responsibility |
|---|---|
| `boot.rs`, `boot_info.rs` | The start in machine mode: one processor chosen, memory zeroed, traps handed to supervisor mode. The `BootInfo` page for `init` |
| `main.rs` | The rest of the start, and the capabilities of `init` |
| `mm/` | Frame allocator, Sv39 page tables, copying from and to a task |
| `trap/` | Trap entry, system calls, faults |
| `task/` | Task table, creating and destroying a task. `task/spawn.rs` is the one place that gives a service its first capabilities |
| `cap/` | The capability table of each task, the endpoints, and the capability and message calls |
| `lease/` | Waking the tasks that a revoked lease was blocking |
| `audit/` | The audit ring |
| `plic.rs`, `irq.rs` | The interrupt controller, and which task owns each line |
| `platform/` | The board: addresses and device regions of QEMU `virt` |
| `arch/riscv64/` | Control registers, page-table entries, `satp` |
| `console.rs`, `uart.rs` | The kernel's console |

## 6. Limits today

| Limit | Row |
|---|---|
| One processor. The console and the kernel's tables have no locks | 2 |
| Nothing interrupts a task that does not give the processor back | 52 |
| All of physical memory is open to supervisor mode: PMP has one entry, and there is no IOMMU | 53 |
| No suspended devices or services, and no power states. The processor sleeps in `wfi` when no task can run | 48 |
| The mapper does not refuse a page that is writable and executable | 46 |
