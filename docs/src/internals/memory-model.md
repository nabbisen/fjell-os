# Memory Model

**Read against the tree at:** 0.57

How the kernel holds physical memory and what an address space maps, as built (`crates/fjell-kernel/src/mm/`, `crates/fjell-frame-alloc/`, `task/spawn.rs`, `main.rs`).

## Physical memory management

Fjell OS has no general kernel heap. Everything the kernel needs before the frame allocator is up is a **static**: the allocator's bitmap and owner array (`FRAME_BITMAP`, `FRAME_OWNERS`) and the task table (`TASK_TABLE`) in `main.rs`, and the audit ring (`AUDIT`) in `audit/ring.rs`.

### The boot window — `BootAllocator` (bump allocator)

`kmain` reserves a 2 MiB window that starts after the kernel stack, marks it `FrameOwner::ReservedBoot`, and builds a `BootAllocator` over it. **Nothing allocates from it:** `BootAllocator::alloc_aligned` and `watermark` have no caller, so the window is reserved and unused. The type never frees (it has no `free`).

### `FrameAllocator` (bitmap, order-0 only)

Tracks every 4 KiB physical frame of RAM as one bit (free/used) plus a `FrameOwner` tag for debugging and audit. The kernel builds it **with** the owner array (RFC-0.39-003): `owner_of` names who holds any frame, which is what a memory defect needs and what an unowned allocator cannot give.  Allocation uses next-fit scan with a `next_hint` pointer. At boot the kernel image, the kernel stack, the boot window and the device tree are reserved from it.

**Why not buddy?** The kernel allocates only 4 KiB frames and page-table pages. High-order contiguous allocations are not needed; buddy would add complexity with no benefit.

### The kernel stack is never handed out

The 4 MiB kernel stack is part of the kernel's zeroed data, and every trap starts at its top. A free frame there would be given to a task, and the
stack would then write over it. So `kmain` reserves the whole stack, starts the boot window after it, and **stops the boot** if any frame below the
top of the stack is still free.

### Releasing DMA memory

The order is fixed. The kernel reads the task's mapping, and it must name the frame that the region records. It unmaps the page, flushes the TLB,
fills the frame with zeros, reads them back, and only then frees it. If the unmapping cannot be verified, nothing is zeroed or freed, and the kernel
says so. A task that is ending needs no unmapping, because it never runs again.

**The device is not part of this.** It is neither stopped nor asked, so a request that is still running writes into the frame after it was freed
(rule [DMA-002](../design-rules/kernel.md#dma); row 53 of [Known Limitations](../releasing/v1-limitations.md#row-53)).

## Virtual memory — Sv39

There is no upper-half kernel mapping. The kernel is identity-mapped, and a task's address space shares the kernel's root entry 2 (`clone_kernel_half`: the 1 GiB from `0x8000_0000`, all of RAM, supervisor-only).

| Region | Virtual address | Permissions |
|---|---|---|
| Null page and everything below the image | unmapped | — |
| Service image (flat binary) | from `SERVICE_BASE_VA` = `0x0004_0000`, one page at a time | R·X·U — **the whole image**, so a service has no writable static |
| Service stack | the 16 pages ending at `SERVICE_STACK_TOP` = `0x0009_0000` (32 pages for `semantic-stream`) | R·W·U |
| Stack guard | the page below the stack's lowest page | unmapped (no code maps it; it is a gap) |
| Kernel (shared root entry 2) | `0x8000_0000` to the end of RAM, identity | `.text` R·X, `.rodata` R, the rest R·W (supervisor, no U) |
| Device pages | in every task's table (and the kernel's, bar the PLIC and the reset device): the UART at `0x1000_0000`, the eight virtio-mmio slots, the PLIC pages, and the reset device's page | R·W (supervisor, no X, no U): the trap handlers touch them while the task's table is active |
| A task's device windows (`sys_mmio_map`) | a range the kernel hands out from `DEVICE_VMA_BASE` = `0x7000_0000` up to `DEVICE_VMA_END` = `0x8000_0000` | R·W·U |

Two parts of this are checked only in a debug build, because they are a `debug_assert!`: that no kernel page can be reached from user mode, and that
user code is not writable. **No test tries either from a program.** The device pages in the table above are kept from a program by the missing right for user mode alone. The kernel looks at that right as well before it writes to an address that a
program gave it (`copy_to_user_bytes`), and the `user-copy` tier tries it with the registers of the serial port (rule [MM-VM-010](../design-rules/kernel.md#virtual-memory)). `audit_drain` makes the same look (`look_to_user`) **before it takes a record**, so a wrong buffer is refused with its reason and nothing leaves the ring.

## The rules

What must always be true of memory, and what keeps it true: [Design Rules: Kernel](../design-rules/kernel.md), `MM-PHY`, `MM-VM` and `DMA`.
