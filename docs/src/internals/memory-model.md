# Memory Model

**Read against the tree at:** 0.57

How the kernel holds physical memory and what an address space maps, as built (`crates/fjell-kernel/src/mm/`, `crates/fjell-frame-alloc/`, `task/spawn.rs`, `main.rs`).

## Physical memory management

Fjell OS has no general kernel heap. Everything the kernel needs before the frame allocator is up is a **static** in `main.rs`: the allocator's bitmap and owner array (`FRAME_BITMAP`, `FRAME_OWNERS`), the task table (`TASK_TABLE`), and the audit ring (`AUDIT`).

### The boot window — `BootAllocator` (bump allocator)

`kmain` reserves a 2 MiB window that starts after the kernel stack, marks it `FrameOwner::ReservedBoot`, and builds a `BootAllocator` over it. **Nothing allocates from it:** `BootAllocator::alloc_aligned` and `watermark` have no caller, so the window is reserved and unused. The type never frees (it has no `free`).

### `FrameAllocator` (bitmap, order-0 only)

Tracks every 4 KiB physical frame of RAM as one bit (free/used) plus a `FrameOwner` tag for debugging and audit. The kernel builds it **with** the owner array (RFC-0.39-003): `owner_of` names who holds any frame, which is what a memory defect needs and what an unowned allocator cannot give.  Allocation uses next-fit scan with a `next_hint` pointer. At boot the kernel image, the kernel stack, the boot window and the device tree are reserved from it.

**Why not buddy?** The kernel allocates only 4 KiB frames and page-table pages. High-order contiguous allocations are not needed; buddy would add complexity with no benefit.

## Invariants

| ID | Invariant |
|---|---|
| MM-PHY-001 | Every frame is `Free` or has exactly one `FrameOwner`. |
| MM-PHY-002 | Kernel image frames are never freed. Held by the boot reservation and by no caller freeing them: `free_frame` itself frees any frame that is in use. |
| MM-PHY-003 | DTB region is not overwritten after page-table construction. |
| MM-PHY-004 | MMIO frames are never returned by `alloc_frame`. |
| MM-PHY-005 | `free_frame` succeeds only for currently-allocated frames. |
| MM-PHY-006 | **No frame from `RAM_BASE` to the top of the kernel stack (`__stack_top`) is ever free.** The 4 MiB kernel stack is BSS, and trap entry resets `sp` to its top; a free frame there is handed to a task and the kernel stack then overwrites it. This was false until RFC-0.39-003 (only the first 2 MiB of the stack was reserved, by the coincidence that the unused boot-allocator window began where the stack does — E-097). `kmain` now reserves the stack as `KernelStack`, starts the boot window after it, and **stops the boot** with the offending frame if the invariant does not hold. |
| MM-PHY-007 | A DMA frame is zeroed and freed only if the allocator records it as a **DMA** frame (`FrameOwner::Dma`) held by the releasing task — a task's own stack frame carries a different label and cannot be released this way; otherwise it is left allocated and the console says so (RFC-0.39-003, E-098). |
| MM-PHY-008 | **After a DMA revoke succeeds, the revoking task has no mapping of the frame.** The order is fixed: the user page is read and must be the frame the region records; it is unmapped and the frame removed must equal that again; the TLB is flushed; only then is the frame zeroed and read back as zero; only then is it freed. If the unmap cannot be verified, **nothing is zeroed or freed** and the region stays Active — the task keeps what is its own, and the kernel says so. Until RFC-0.39-004 the unmap was skipped (since v0.8.x), so a task kept `R\|W\|U` access to a frame the allocator then handed to another task (E-099). A *task exiting* needs no unmap: it is never scheduled again. |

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

### Invariants

| ID | Invariant |
|---|---|
| MM-VM-001 | No kernel page is mapped U=1 in any address space. A `debug_assert!` in `AddressSpace::map_page` for `KernelShared` regions (debug builds only); the kernel's identity map is built without U. |
| MM-VM-002 | The kernel shared map is identical across all address spaces. `clone_kernel_half` copies root entry 2 into each. |
| MM-VM-003 | User text has no W bit. A `debug_assert!` in `AddressSpace::map_page` (debug builds only); `spawn` maps the image R·X·U. |
| MM-VM-004 | Guard pages remain unmapped. A guard is a gap nothing maps; no code checks it. |
| MM-VM-005 | `map_page` does not silently overwrite an existing mapping. It returns `AlreadyMapped`; `remap_page` is the call that overwrites, and `sys_mmio_map` uses it on an address the task's own bump allocator never gave out before. |
| MM-VM-006 | `unmap_page` returns `NotMapped` for absent mappings. |
| MM-VM-007 | `satp` writes are always followed by `sfence.vma`. `enable_sv39` is the one function that writes `satp` after boot, and its asm block ends in `sfence.vma`. |
