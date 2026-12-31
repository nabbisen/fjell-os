//! Fjell OS Kernel — v0.0.2 / M2: Memory and Task Isolation
//!
//! Boot flow:
//!   _start  (boot.rs, M-mode assembly)
//!   └─ m_mode_setup  (M-mode Rust)
//!      └─ mret → s_mode_entry  (S-mode Rust)
//!         └─ kmain  → scheduler bootstrap → first_entry (sret, noreturn)
//!                                        → trap_dispatch (all future scheduling)

#![no_std]
#![no_main]

mod arch;
mod audit;
mod boot;
mod boot_info;
mod cap;
mod console;
mod irq;
mod lease;
mod mm;
mod platform;
mod plic;
mod task;
mod trap;
mod uart;

use core::{cell::UnsafeCell, mem::MaybeUninit, panic::PanicInfo};

#[cfg(target_arch = "riscv64")]
use arch::riscv64::{csr, satp};
use audit::ring::{AUDIT, AuditKindInternal};
use mm::{
    address::{PhysFrame, VirtAddr},
    boot_alloc::BootAllocator,
    frame_alloc::{FRAME_SIZE, FrameAllocator, FrameOwner},
    region::VmRegionKind,
    vspace::{AddressSpace, VmPerms},
};
use platform::qemu_virt::{MMIO_REGION_COUNT, MMIO_REGIONS, RAM_BASE, RAM_END, mmio_region_table};
use task::{
    // user_image constants are still defined for reference; not used in M4 main.
    TaskId,
    scheduler::{PRIORITY_IDLE, PRIORITY_USER, Scheduler},
    tcb::{Task, TaskState, TaskTable},
};
use trap::entry::init_trap;

// ── Linker symbols ────────────────────────────────────────────────────────────

// SAFETY: category=linker-symbol the linker script defines these symbols; declaring them as `static u8` is sound because only their addresses are ever taken (`&__x as *const u8 as usize`), never their values.
unsafe extern "C" {
    static __bss_end: u8;
    /// Lowest address of the kernel stack (RFC-0.39-003).
    static __stack_bottom: u8;
    static __stack_top: u8;
    /// RFC 009 (W^X): end of .text section.  Pages below this address get R|X.
    static __text_end: u8;
    /// RFC 009 (W^X): end of .rodata section.  Pages in [text_end, rodata_end) get R only.
    static __rodata_end: u8;
}

/// The kernel's stack, `[__stack_bottom, __stack_top)` -- 4 MiB by `link.ld`.
///
/// Trap entry resets `sp` to `__stack_top` every time, so the kernel's frames
/// always live just below it. RFC-0.39-003 (E-097): this range was **not** wholly
/// reserved in the frame allocator -- only the first 2 MiB of it, by the
/// coincidence that the unused boot-allocator window began where the stack does --
/// so the other 2 MiB was handed to tasks, and the kernel then wrote its stack
/// through whichever task's text, stack or page-table frame sat under
/// `__stack_top`.
fn kernel_stack_pa() -> (usize, usize) {
    // SAFETY: category=linker-symbol a linker-provided symbol; only its address is taken, it is never read or written.
    unsafe {
        (
            &__stack_bottom as *const u8 as usize,
            &__stack_top as *const u8 as usize,
        )
    }
}

/// Zeroize and return a DMA frame to the allocator -- **after checking it is ours
/// to release** (RFC-0.39-003 R3, E-098).
///
/// The four places that released a DMA frame each zeroed it first and then called
/// `free_frame` with the result discarded (`let _ =`). Two things followed. A
/// refused free was invisible, so nobody could test the claim "it cannot happen".
/// And the zero came *before* anything established that the frame was still the
/// caller's: if it had already been freed and handed to someone else, the zeroing
/// destroyed that someone's memory and the free then failed silently.
///
/// Now, in order: the frame must be a real frame the allocator manages; the
/// allocator must record it as held by `owner` (a DMA frame is allocated as
/// `FrameOwner::Dma { task: owner }`); only then is it zeroed and freed, and
/// a refused free is reported. **On any failure the frame is neither zeroed nor
/// freed** -- it stays allocated, which leaks one 4 KiB frame and says so on the
/// console, rather than risk zeroing or double-freeing memory that is someone
/// else's. Returns whether the frame was released.
pub(crate) fn free_dma_frame(frame_pa: usize, owner: crate::task::TaskId) -> bool {
    // SAFETY: category=kernel-global-mutable fa_static_ptr() is the frame allocator's static; single-hart; no concurrent access.
    let fa = unsafe { &mut *crate::fa_static_ptr() };
    let frame = match crate::mm::frame_alloc::PhysFrame::from_pa(frame_pa) {
        Ok(f) => f,
        Err(e) => {
            kprintln!(
                "kernel: DMA frame {:#x} (task {}) is not a frame ({:?}); not zeroing or freeing it",
                frame_pa,
                owner.index,
                e
            );
            return false;
        }
    };
    match fa.owner_of(frame) {
        Some(FrameOwner::Dma { task }) if task.index == owner.index => {}
        other => {
            kprintln!(
                "kernel: DMA frame {:#x} released by task {} is recorded as {:?}; not zeroing or freeing it",
                frame_pa,
                owner.index,
                other
            );
            return false;
        }
    }
    // SAFETY: category=phys-id-map-assumption the allocator records this frame as held by `owner`, which is releasing it; PA == kernel VA.
    unsafe {
        core::ptr::write_bytes(frame_pa as *mut u8, 0, 4096);
    }
    // RFC-0.39-004: zeroed is *checked*, not assumed. Once the owner's mapping is
    // unmapped (it is, before this runs) the zeroing can no longer be observed from
    // user space -- the old test read it back through the surviving mapping, which
    // was the hole -- so the kernel verifies it where it can.
    for i in 0..4096usize {
        // SAFETY: category=phys-id-map-assumption identity-mapped RAM; the frame was just zeroed by this function.
        // MMIO-ORDER: poll -- not a device: a volatile read-back of RAM that must
        // observe the zeroing stores above and may not be elided as redundant.
        let b = unsafe { core::ptr::read_volatile((frame_pa + i) as *const u8) };
        if b != 0 {
            kprintln!(
                "kernel: DMA frame {:#x} (task {}) read back non-zero at +{} after zeroing; not freeing it",
                frame_pa,
                owner.index,
                i
            );
            return false;
        }
    }
    match fa.free_frame(frame) {
        Ok(()) => true,
        Err(e) => {
            kprintln!(
                "kernel: free of DMA frame {:#x} (task {}) was refused ({:?}); the frame stays allocated",
                frame_pa,
                owner.index,
                e
            );
            false
        }
    }
}

/// Why a DMA revoke did not complete (RFC-0.39-004).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DmaRevokeError {
    /// No Active region matches.
    NotFound,
    /// The user mapping could not be unmapped **and proved to be the right one**.
    /// Nothing changed: the region is still Active, the task still holds its frame
    /// and its mapping, and nothing was zeroed or freed. Safe, and loud.
    Unverified,
    /// Unmapped -- the task can no longer reach the frame -- but the frame could
    /// not be zeroed-and-freed. It stays allocated (one frame leaks) and the
    /// region is gone. Safe for everyone else, and loud.
    NotReleased,
}

/// Revoke one Active region, in the only order that is safe (RFC-0.39-004 R2):
///
/// 1. **unmap** the owner's user page, **verified** ([`unmap_dma_region_verified`]);
/// 2. only then **zero** the frame and read it back;
/// 3. only then **free** it.
///
/// Zeroing or freeing first would put a frame in the general pool while the owner
/// still maps it -- the defect this exists to remove -- and if the unmap cannot be
/// verified nothing is zeroed or freed at all: the region stays Active and the
/// task keeps what is its own, rather than the kernel guessing.
fn revoke_entry(e: &mut DmaRegionEntry) -> Result<(), DmaRevokeError> {
    let owner = e.owner;
    if e.frame_pa == 0 {
        *e = DmaRegionEntry::free();
        return Ok(());
    }
    if !unmap_dma_region_verified(owner, e.user_va, e.frame_pa, e.page_count) {
        return Err(DmaRevokeError::Unverified);
    }
    e.state = DmaRegionState::Revoked;
    let released = free_dma_frame(e.frame_pa, owner);
    if released {
        e.state = DmaRegionState::Zeroized;
    }
    *e = DmaRegionEntry::free();
    if released {
        Ok(())
    } else {
        Err(DmaRevokeError::NotReleased)
    }
}

/// Remove `owner`'s user mapping of a DMA region and **prove it was the mapping
/// the region entry says it is** (RFC-0.39-004 R2). Returns whether it did; on
/// `false` the page table is as it was found. Reports why on the console.
///
/// The unmap was skipped from v0.8.x over "page-table corruption ... clobbering
/// the task's text/rodata PTEs", cause never isolated. Either that was E-097
/// (the kernel stack, now fixed) or this was called with a wrong VA. **This does
/// not need to know which:**
///
/// * the PTE is first *read* (`translate`) and must point at the frame the entry
///   records -- `unmap_page` clears the PTE *before* it returns the frame, so
///   checking only its result would already have cleared a wrong PTE;
/// * the frame `unmap_page` then returns must equal it again;
/// * only then the TLB is flushed, so the task cannot keep reaching the frame
///   through a cached translation.
///
/// Under the first history neither check ever fires. Under the second the first
/// fires *instead of* clobbering. A region of more than one page is refused:
/// the entry records only the first frame, so the rest could not be verified, and
/// `DMA-003` allows one page anyway.
pub(crate) fn unmap_dma_region_verified(
    owner: crate::task::TaskId,
    user_va: usize,
    frame_pa: usize,
    page_count: u8,
) -> bool {
    use crate::mm::address::VirtAddr;
    // SAFETY: category=kernel-global-mutable single-hart; the task table is read to find the owner's page-table root.
    let (table, _, _, _) = unsafe { crate::get_kernel_state() };
    let root_pfn = match table.get(owner) {
        Some(t) => t.satp_root_pfn,
        None => 0,
    };
    if root_pfn == 0 || user_va == 0 || frame_pa == 0 {
        kprintln!(
            "kernel: DMA region of task {} cannot be unmapped: root {:#x}, va {:#x}, frame {:#x}",
            owner.index,
            root_pfn,
            user_va,
            frame_pa
        );
        return false;
    }
    if page_count != 1 {
        kprintln!(
            "kernel: DMA region of task {} spans {} pages; only the first frame is recorded, so it cannot be verified",
            owner.index,
            page_count
        );
        return false;
    }
    let root = root_pfn << 12;
    let va = VirtAddr(user_va);
    // 1. Read the PTE first and require it to be the one we installed.
    // SAFETY: category=page-table-mutation read-only walk of the owner's live page table.
    match unsafe { crate::mm::page_table::translate(root, va) } {
        Ok((f, _)) if f.pa() == frame_pa => {}
        Ok((f, _)) => {
            kprintln!(
                "kernel: DMA region of task {}: va {:#x} maps frame {:#x}, but the region records {:#x}; refusing to unmap",
                owner.index,
                user_va,
                f.pa(),
                frame_pa
            );
            return false;
        }
        Err(e) => {
            kprintln!(
                "kernel: DMA region of task {}: va {:#x} is not mapped ({:?}); refusing to revoke what cannot be verified",
                owner.index,
                user_va,
                e
            );
            return false;
        }
    }
    // 2. Unmap, and require the frame it removed to be the same again.
    // SAFETY: category=page-table-mutation the PTE was just read and is the DMA mapping installed at alloc time.
    let removed = unsafe { crate::mm::page_table::unmap_page(root, va) };
    // 3. Flush before anything else can run with the old translation cached.
    // SAFETY: category=csr-asm global fence after a PTE clear.
    unsafe {
        crate::arch::riscv64::csr::sfence_vma();
    }
    match removed {
        Ok(f) if f.pa() == frame_pa => true,
        other => {
            kprintln!(
                "kernel: DMA region of task {}: unmapping va {:#x} removed {:?}, expected frame {:#x}",
                owner.index,
                user_va,
                other,
                frame_pa
            );
            false
        }
    }
}

fn kernel_end_pa() -> usize {
    // SAFETY: category=linker-symbol a linker-provided symbol; only its address is taken, it is never read or written.
    let bss_end = unsafe { &__bss_end as *const u8 as usize };
    (bss_end + 0xFFF) & !0xFFF
}

// ── Static kernel state ───────────────────────────────────────────────────────

pub(crate) struct KS<T>(UnsafeCell<T>);
// SAFETY: category=kernel-global-mutable single-hart M2; no concurrent access.
unsafe impl<T> Sync for KS<T> {}

static FRAME_BITMAP: KS<[u64; 512]> = KS(UnsafeCell::new([0u64; 512]));
/// Frames the allocator manages: all of RAM.
const FRAME_COUNT: usize = (RAM_END - RAM_BASE) / FRAME_SIZE;
const _: () = assert!(
    FRAME_COUNT <= 512 * 64,
    "FRAME_BITMAP covers fewer frames than RAM has"
);
/// Who holds each frame (RFC-0.39-003 R2). The allocator used to be built with no
/// owner array, so `owner_of` always answered `None` and nobody could say who held
/// a frame -- which is what stalled the first investigation of E-097. One
/// `FrameOwner` per frame, zero-initialised BSS; the allocator records into it on
/// every allocation, reservation and free.
static FRAME_OWNERS: KS<[FrameOwner; FRAME_COUNT]> =
    KS(UnsafeCell::new([FrameOwner::Free; FRAME_COUNT]));
static TASK_TABLE: KS<MaybeUninit<TaskTable>> = KS(UnsafeCell::new(MaybeUninit::uninit()));
/// Static frame allocator storage — must NOT be a kmain local.
///
/// If `FrameAllocator` were on the kmain stack, the trap handler (which resets
/// sp to `__stack_top` on every entry) would overwrite it after `first_entry`.
/// Keeping it in BSS means it lives at a fixed address for the kernel lifetime.
static FRAME_ALLOC: KS<MaybeUninit<mm::frame_alloc::FrameAllocator<'static>>> =
    KS(UnsafeCell::new(MaybeUninit::uninit()));

/// Raw pointer to the kernel frame allocator stored after kmain initialises it.
/// Accessed by `sys_task_spawn` during trap handling.
static FA_RAW_PTR: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// Return a `'static`-lifetime pointer to the frame allocator.
///
/// # Safety
/// Must be called after `FA_RAW_PTR` is stored in kmain.  Single-hart;
/// caller is responsible for exclusive access (no concurrent spawn calls).
// SAFETY: category=kernel-global-mutable called at boot and while a trap is handled, after kmain has stored the pointer; one hart, and the kernel is not interrupted.
pub unsafe fn fa_static_ptr() -> *mut mm::frame_alloc::FrameAllocator<'static> {
    FA_RAW_PTR.load(core::sync::atomic::Ordering::Relaxed) as *mut _
}
static SCHEDULER: KS<MaybeUninit<Scheduler>> = KS(UnsafeCell::new(MaybeUninit::uninit()));
static CAP_TABLE: KS<MaybeUninit<cap::table::CapTable>> =
    KS(UnsafeCell::new(MaybeUninit::uninit()));
static EP_TABLE: KS<MaybeUninit<cap::table::EndpointTable>> =
    KS(UnsafeCell::new(MaybeUninit::uninit()));
static LEASE_TABLE: KS<MaybeUninit<lease::LeaseTable>> = KS(UnsafeCell::new(MaybeUninit::uninit()));
/// Kernel root page table frame — needed by sys_task_spawn to clone kernel half.
static KERNEL_ROOT_PFN: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
/// Per-hart trap scratch record. Layout: [0] = kernel sp, [1] = TrapFrame ptr.
/// Must be static — sscratch holds a pointer to it across sret/trap boundaries.
/// RFC 007: DMA virtual address base for per-task allocations.
///
/// DMA frames are mapped at user VA 0x6000_0000+ (VPN[2]=1), well below the
/// kernel half (VPN[2]=2, 0x8000_0000+) and above user code (VPN[2]=0,
/// 0x0000_0000+).  This avoids the AlreadyMapped conflict that arose when
/// DMA frames were placed at their kernel identity-map VA.
pub(crate) const DMA_USER_VA_BASE: usize = 0x6000_0000;

// ── RFC 036 (v0.2.0): DmaRegion state machine ────────────────────────────────

/// Maximum concurrent DMA allocations across all tasks.
const MAX_DMA_REGIONS: usize = 16;

/// RFC 036 §2 — DmaRegion cleanup state machine.
///
/// Transitions:
/// ```text
/// Active → Revoked → Zeroized → Freed
///        ↘ Quarantined → Zeroized → Freed   (uncertain device quiesce)
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DmaRegionState {
    /// Region is in use by the owning task.
    Active,
    /// Revoked: device access prevented; zeroize pending.
    Revoked,
    /// Quarantined: device quiesce uncertain; await timeout.
    ///
    /// RFC 036: in v0.2.0 the quarantine timeout is a DEFERRED stub —
    /// the timer-callback path needed for real quarantine is planned for
    /// the first device driver that requires it.  At v0.2 scale (virtio-blk
    /// cooperative model), synchronous zeroize on revoke is sufficient.
    #[allow(dead_code)] // RFC 036 deferred path — constructed when timer-callback lands
    Quarantined,
    /// Physical page zeroed; safe to return to allocator.
    Zeroized,
    /// Frame returned to allocator; slot is free.
    Freed,
}

/// One entry in the per-kernel DMA region tracking table.
/// Extended in RFC-v0.7.4-001: adds region_id, page_count, quarantine support.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DmaRegionEntry {
    /// Task that owns this DMA region (`index == 0xFFFF` = Freed/empty).
    pub owner: crate::task::TaskId,
    /// User VA where the frame is mapped in `owner`'s page table.
    /// Stored at alloc time; read by `unmap_user_va_for` when the deferred
    /// PTE-unmap path (RFC-v0.7.4-001 clause 1) is re-enabled in revoke_by_pa.
    /// Currently bypassed due to page-table corruption under v0.8.x — see the
    /// comment in `revoke_by_pa`.
    #[allow(dead_code)]
    pub user_va: usize,
    /// Physical frame base address.
    pub frame_pa: usize,
    /// Number of consecutive 4 KiB pages (1 in current allocator).
    /// Read by `unmap_user_va_for` when the deferred PTE-unmap path is re-enabled.
    #[allow(dead_code)]
    pub page_count: u8,
    /// Cleanup state.
    pub state: DmaRegionState,
}

impl DmaRegionEntry {
    const fn free() -> Self {
        DmaRegionEntry {
            owner: crate::task::TaskId::new(0xFFFF, 0),
            user_va: 0,
            frame_pa: 0,
            page_count: 0,
            state: DmaRegionState::Freed,
        }
    }
    pub fn is_free(self) -> bool {
        self.owner.index == 0xFFFF
    }
}

pub(crate) struct DmaRegionTable {
    entries: [DmaRegionEntry; MAX_DMA_REGIONS],
}

impl DmaRegionTable {
    const fn new() -> Self {
        DmaRegionTable {
            entries: [const { DmaRegionEntry::free() }; MAX_DMA_REGIONS],
        }
    }

    /// Allocate a new Active region.  Returns false if the table is full.
    pub fn alloc(
        &mut self,
        owner: crate::task::TaskId,
        user_va: usize,
        frame_pa: usize,
        page_count: u8,
    ) -> bool {
        for e in self.entries.iter_mut() {
            if e.is_free() {
                *e = DmaRegionEntry {
                    owner,
                    user_va,
                    frame_pa,
                    page_count,
                    state: DmaRegionState::Active,
                };
                return true;
            }
        }
        false
    }

    /// RFC 052: Revoke a DMA region by its `region_id` (table slot index).
    ///
    /// Unused today. Kept on the same path as [`Self::revoke_by_pa`] -- one
    /// implementation, [`revoke_entry`] -- so the two cannot disagree about what a
    /// revoke is (RFC-0.39-004: this one used to zero and free with no unmap at
    /// all).
    #[allow(dead_code)]
    pub fn revoke_by_id(
        &mut self,
        owner: crate::task::TaskId,
        region_id: usize,
    ) -> Result<(), DmaRevokeError> {
        if region_id >= MAX_DMA_REGIONS {
            return Err(DmaRevokeError::NotFound);
        }
        let e = &mut self.entries[region_id];
        if e.owner == owner && e.state == DmaRegionState::Active {
            return revoke_entry(e);
        }
        Err(DmaRevokeError::NotFound)
    }

    /// Explicitly revoke a DMA region by physical address (RFC-0.39-004, E-099).
    ///
    /// After this returns `Ok`, the owner **cannot reach the frame**: its mapping
    /// is gone, the frame was verified zero, and only then was it returned to the
    /// allocator. The order is in [`revoke_entry`], and the reason for it is
    /// there too. This comment used to say the opposite for a long time -- first
    /// that it unmapped (it did not), then that the stale mapping was "harmless
    /// because the frame is zeroed" (zeroing protects the next owner's view of the
    /// old contents, not the next owner's contents from this task). Both were
    /// wrong, and the second let a task read and write whichever other task was
    /// handed the frame. History: the unmap had been skipped since v0.8.x over a
    /// page-table corruption "never isolated"; RFC-0.39-003 found the kernel stack
    /// overlapping task frames (E-097), which fits it, and this line re-enabled
    /// the unmap *verified*, so it is correct whether or not that was the cause.
    pub fn revoke_by_pa(
        &mut self,
        owner: crate::task::TaskId,
        frame_pa: usize,
    ) -> Result<(), DmaRevokeError> {
        for e in self.entries.iter_mut() {
            if e.owner == owner && e.frame_pa == frame_pa && e.state == DmaRegionState::Active {
                return revoke_entry(e);
            }
        }
        Err(DmaRevokeError::NotFound)
    }

    /// Lifecycle revoke: zeroize and release all Active DMA regions owned by `task`.
    ///
    /// Called on task exit, fault, or restart.  Invariant DMA-004.
    ///
    /// # Why this does not call `unmap_user_va_for`
    ///
    /// The exiting or faulting task is never scheduled again, so its mapping of
    /// the frame can no longer be used; there is nothing to unmap *for* it. (The
    /// older text here described a page-table teardown that "may already have
    /// freed" the root. No such teardown exists -- nothing removes a task's
    /// address space today -- so that account of the `sepc=0x40150` fault in `init`
    /// is unverified. RFC-0.39-003 found a different cause of frames being
    /// overwritten, E-097, that fits it equally well.)
    ///
    /// Compare `revoke_by_pa`: there the owner keeps running, so its mapping is
    /// removed and verified before the frame is freed (RFC-0.39-004, E-099). Here
    /// there is nothing to remove it from.
    ///
    /// The release is checked ([`free_dma_frame`]): a frame the allocator does not
    /// record as this task's is neither zeroed nor freed, and says so.
    pub fn release_task(&mut self, owner: crate::task::TaskId) {
        for e in self.entries.iter_mut() {
            if e.owner == owner && e.state == DmaRegionState::Active {
                let pa = e.frame_pa;
                // SAFETY: category=csr-asm  fence before the frame is zeroed and freed.
                unsafe {
                    crate::arch::riscv64::csr::sfence_vma();
                }
                if pa != 0 {
                    // Zeroize before free -- invariant DMA-001 -- but only a frame
                    // that is this task's to release.
                    let _released = free_dma_frame(pa, owner);
                }
                *e = DmaRegionEntry::free();
            }
        }
    }
}

struct DmaRegionTableStatic(core::cell::UnsafeCell<DmaRegionTable>);
// SAFETY: category=kernel-global-mutable single-hart; accessed only from trap-handling context, never concurrently.
unsafe impl Sync for DmaRegionTableStatic {}
static DMA_REGION_TABLE: DmaRegionTableStatic =
    DmaRegionTableStatic(core::cell::UnsafeCell::new(DmaRegionTable::new()));
pub(crate) fn dma_table() -> &'static mut DmaRegionTable {
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    unsafe { &mut *DMA_REGION_TABLE.0.get() }
}

/// RFC-0.49-002 R1: what `sys_mmio_map` has mapped into each task. Reserve-then-map, release on failure, released on death.
struct MmioMappingTableStatic(
    core::cell::UnsafeCell<fjell_frame_alloc::mmio_mappings::MmioMappingTable>,
);
// SAFETY: category=kernel-global-mutable single-hart; accessed only from trap-handling context, never concurrently.
unsafe impl Sync for MmioMappingTableStatic {}
static MMIO_MAPPING_TABLE: MmioMappingTableStatic = MmioMappingTableStatic(
    core::cell::UnsafeCell::new(fjell_frame_alloc::mmio_mappings::MmioMappingTable::new()),
);
pub(crate) fn mmio_mappings() -> &'static mut fjell_frame_alloc::mmio_mappings::MmioMappingTable {
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    unsafe { &mut *MMIO_MAPPING_TABLE.0.get() }
}

/// RFC-0.25-001: IRQ bind table (task ↔ PLIC source, plus a pending flag).
struct IrqTableStatic(core::cell::UnsafeCell<irq::IrqTable>);
// SAFETY: category=kernel-global-mutable single-hart; accessed only from
// trap-handling context, never concurrently.
unsafe impl Sync for IrqTableStatic {}
static IRQ_TABLE: IrqTableStatic =
    IrqTableStatic(core::cell::UnsafeCell::new(irq::IrqTable::new()));
pub(crate) fn irq_table() -> &'static mut irq::IrqTable {
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    unsafe { &mut *IRQ_TABLE.0.get() }
}

/// Per-request DMA VA bump allocator (RFC 007).
/// Monotonically increases; no free list needed for v0.2.
pub(crate) static DMA_VA_NEXT: core::sync::atomic::AtomicUsize =
    core::sync::atomic::AtomicUsize::new(DMA_USER_VA_BASE);

/// Kernel trap scratch: [0]=kernel_sp, [1]=TrapFrame_ptr, [2]=temp_user_sp_save,
/// [3]=temp_user_t6_save  (RFC 001: slot added to fix t6 register save correctness)
pub(crate) static TRAP_SCRATCH: KS<[usize; 5]> = KS(UnsafeCell::new([0usize; 5]));

macro_rules! ks_init {
    ($ks:expr, $val:expr) => {
        // SAFETY: category=kernel-global-mutable single-hart; the one initialisation of this slot, made in kmain before the first trap.
        unsafe { (*$ks.0.get()).write($val) }
    };
}
macro_rules! ks_get {
    ($ks:expr) => {
        // SAFETY: category=kernel-global-mutable single-hart; initialised in kmain before the first trap.
        unsafe { (*$ks.0.get()).assume_init_mut() }
    };
}

/// Called by `trap/dispatch.rs` to access all mutable kernel state.
///
/// # Safety
/// All tables must have been initialised before any trap fires.
/// Single-hart M3/M4; no concurrent access.
// SAFETY: category=kernel-global-mutable called at every trap, after kmain has set up the tables; one hart, and the kernel is not interrupted.
pub unsafe fn get_kernel_state() -> (
    &'static mut task::tcb::TaskTable,
    &'static mut task::scheduler::Scheduler,
    &'static mut cap::table::CapTable,
    &'static mut cap::table::EndpointTable,
) {
    (
        ks_get!(TASK_TABLE),
        ks_get!(SCHEDULER),
        ks_get!(CAP_TABLE),
        ks_get!(EP_TABLE),
    )
}

/// Return the lease table reference (used by M4 syscall handlers).
///
/// # Safety
/// Must be called after `LEASE_TABLE` is initialised.
// SAFETY: category=kernel-global-mutable called at boot and while a trap is handled, after kmain has set up the table; one hart, and the kernel is not interrupted.
pub unsafe fn get_lease_table() -> &'static mut lease::LeaseTable {
    ks_get!(LEASE_TABLE)
}

// ── kprintln! — usable from trap/dispatch.rs ─────────────────────────────────

#[macro_export]
macro_rules! kprintln {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::println!($($arg)*));
}

// ── M-mode shim ───────────────────────────────────────────────────────────────

#[cfg(target_arch = "riscv64")]
// SAFETY: category=symbol-export `m_mode_setup` is the M-mode entry the boot assembly jumps to by name; on riscv64 this is its only definition (the host stub below is cfg'd out).
#[unsafe(no_mangle)]
// SAFETY: category=csr-asm called exactly once, in M-mode, from the boot assembly with the hart id and DTB address; the CSR writes below carry their own comment.
pub unsafe extern "C" fn m_mode_setup(hart_id: usize, dtb_pa: usize) -> ! {
    // SAFETY: category=csr-asm M-mode CSR writes; called exactly once from boot assembly.
    unsafe {
        csr::write_medeleg(0xFFFF);
        csr::write_mideleg(0x0222);
        csr::write_mstatus(1usize << 11); // MPP = S
        // RFC-0.42-002: let S-mode read the `time` counter (TM, bit 1) -- reading only.
        // This enables no interrupt: `sie`/`STIE` stay as they were (masked), and RFC 037's
        // timer-preemption path stays dormant.
        csr::write_mcounteren(1 << 1);

        // Configure PMP entry 0: grant S-mode RWX access to all physical memory.
        //
        // RISC-V PMP is deny-by-default for S/U-mode: if no PMP entry matches,
        // the access is denied.  Without at least one permissive entry the CPU
        // will fault on the very first S-mode instruction fetch after mret.
        //
        // pmpaddr0 = all-ones: in NAPOT mode this encodes the entire 2^64-byte
        //   address space starting at PA 0.
        // pmpcfg0  = 0x1F: A=NAPOT(11), X=1, W=1, R=1, L=0 (unlocked).
        csr::write_pmpaddr0(usize::MAX);
        csr::write_pmpcfg0(0x1F);

        csr::write_mepc(s_mode_entry as *const () as usize);
        core::arch::asm!(
            "mv a0, {hart}", "mv a1, {dtb}", "mret",
            hart = in(reg) hart_id, dtb = in(reg) dtb_pa,
            options(noreturn),
        );
    }
}

#[cfg(not(target_arch = "riscv64"))]
// SAFETY: category=symbol-export the host-build stub of `m_mode_setup`; cfg'd out on riscv64, so exactly one definition of the symbol exists in any build.
#[unsafe(no_mangle)]
pub extern "C" fn m_mode_setup(_: usize, _: usize) -> ! {
    loop {}
}

// ── S-mode entry ──────────────────────────────────────────────────────────────

#[cfg(target_arch = "riscv64")]
// SAFETY: category=symbol-export `s_mode_entry` is the S-mode entry reached by `mret` from `m_mode_setup`, by name; on riscv64 this is its only definition.
#[unsafe(no_mangle)]
// SAFETY: category=mmio-access entered once via `mret` in S-mode; `console::init()` below programs the UART and carries its own comment.
pub unsafe extern "C" fn s_mode_entry(hart_id: usize, dtb_pa: usize) -> ! {
    // SAFETY: category=mmio-access called once via mret; first use of console.
    unsafe { console::init() };
    kprintln!("Fjell OS kernel started.");
    kprintln!("mode: S");
    kmain(hart_id, dtb_pa)
}

#[cfg(not(target_arch = "riscv64"))]
// SAFETY: category=symbol-export the host-build stub of `s_mode_entry`; cfg'd out on riscv64, so exactly one definition of the symbol exists in any build.
#[unsafe(no_mangle)]
pub extern "C" fn s_mode_entry(_: usize, _: usize) -> ! {
    loop {}
}

/// Host-build stub: binary needs a no-arg kmain for `#[no_main]`.
#[cfg(not(target_arch = "riscv64"))]
// SAFETY: category=symbol-export the host-build stub of `kmain` (a no-argument entry for `#[no_main]` on the host); cfg'd out on riscv64.
#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    loop {}
}

/// The device tree firmware passed, if what it points at *is* one: its address
/// and its size in bytes. The pointer must lie in RAM and the bytes there must
/// be a flattened-device-tree header (`fjell_fdt_header::fdt_extent`).
#[cfg(target_arch = "riscv64")]
fn firmware_dtb(dtb_pa: usize) -> Result<(usize, usize), DtbRefusal> {
    if dtb_pa == 0 {
        return Err(DtbRefusal::NoPointer);
    }
    let probe = fjell_fdt_header::FDT_HEADER_PROBE_BYTES;
    if dtb_pa < RAM_BASE || dtb_pa.saturating_add(probe) > RAM_END {
        return Err(DtbRefusal::OutsideRam);
    }
    // SAFETY: category=raw-pointer-deref dtb_pa..dtb_pa+8 was just checked
    // to lie inside RAM, which is identity-mapped by the boot environment
    // (satp = 0); only 8 bytes are read, as plain bytes.
    let head = unsafe { core::slice::from_raw_parts(dtb_pa as *const u8, probe) };
    let len = fjell_fdt_header::fdt_extent(head).map_err(DtbRefusal::Header)?;
    if dtb_pa.saturating_add(len) > RAM_END {
        return Err(DtbRefusal::OutsideRam);
    }
    Ok((dtb_pa, len))
}

/// Why the pointer firmware passed was not used as a device tree.
#[cfg(target_arch = "riscv64")]
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)] // read through `Debug` in the boot log
enum DtbRefusal {
    NoPointer,
    OutsideRam,
    Header(fjell_fdt_header::FdtHeaderError),
}

// ── Kernel main ───────────────────────────────────────────────────────────────

#[cfg(target_arch = "riscv64")]
#[allow(unused_unsafe)] // fa!() macro contains unsafe that may nest under caller's unsafe blocks
fn kmain(_hart_id: usize, dtb_pa: usize) -> ! {
    kprintln!("platform: qemu-virt");

    // RFC-0.33-001 D22 / E-064: what firmware passed as the device-tree pointer
    // is checked BEFORE anything is stored or reserved from it. (Until that was
    // found it was `__bss_end`, a kernel address, and nothing looked.)
    let dtb = firmware_dtb(dtb_pa);
    match dtb {
        Ok((pa, len)) => kprintln!("mm: device tree at {:#x} ({} bytes)", pa, len),
        Err(why) => kprintln!("mm: no usable device tree at {:#x}: {:?}", dtb_pa, why),
    }
    let platform = platform::detect(dtb.map_or(0, |(pa, _)| pa));
    kprintln!(
        "memory: detected ({} MiB)",
        platform.ram_size / (1024 * 1024)
    );

    // BootAllocator (watermark used to calculate kernel_end_pa only).
    // RFC-0.39-003: its window starts after the kernel STACK, not after BSS. It
    // used to start at `__bss_end`, which is where the stack begins, so it
    // silently covered the stack's lower half and made the upper half look free.
    let boot_start = kernel_stack_pa().1;
    let boot_end = boot_start + 2 * 1024 * 1024;
    let _boot = BootAllocator::new(boot_start, boot_end);
    kprintln!("mm: boot allocator ready");

    // FrameAllocator — stored in a STATIC so the trap handler (which resets
    // sp to __stack_top on every entry) cannot overwrite it.
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    let bitmap = unsafe { &mut *FRAME_BITMAP.0.get() };
    // SAFETY: category=kernel-global-mutable single-hart boot; the owner array is borrowed once, here.
    let owners = unsafe { &mut *FRAME_OWNERS.0.get() };
    // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
    unsafe {
        FRAME_ALLOC
            .0
            .get()
            .write(MaybeUninit::new(FrameAllocator::new(
                (RAM_BASE >> 12) as u64,
                ((RAM_END - RAM_BASE) / FRAME_SIZE) as u64,
                bitmap,
                Some(&mut owners[..]),
            )));
    }
    macro_rules! fa { () => {
        // SAFETY: category=kernel-global-mutable single-hart; FRAME_ALLOC initialised above; no aliasing.
        unsafe { (*FRAME_ALLOC.0.get()).assume_init_mut() }
    } }
    // Expose raw pointer to trap-time task-spawn handler.
    FA_RAW_PTR.store(
        // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
        unsafe { (*FRAME_ALLOC.0.get()).as_mut_ptr() } as usize,
        core::sync::atomic::Ordering::Relaxed,
    );

    fa!()
        .reserve_range(RAM_BASE, kernel_end_pa(), FrameOwner::KernelText)
        .expect("rsv kern");
    // RFC-0.39-003 (E-097): the kernel stack, all of it, as what it is.
    let (stack_bottom, stack_top) = kernel_stack_pa();
    fa!()
        .reserve_range(stack_bottom, stack_top, FrameOwner::KernelStack)
        .expect("rsv kernel stack");
    fa!()
        .reserve_range(boot_start, boot_end, FrameOwner::ReservedBoot)
        .expect("rsv boot");
    // The invariant that was false: nothing from RAM_BASE to the top of the stack
    // may be free. A free frame here goes to a task, and the kernel stack writes
    // through it. Checked, not assumed -- a changed link.ld or a new reservation
    // that reintroduces the gap stops the boot instead of corrupting a service.
    if let Some(pa) = fa!().first_free_in(RAM_BASE, stack_top) {
        panic!(
            "mm: frame {:#x} is free but lies inside the kernel image or stack [{:#x}, {:#x}); \
             the allocator would give it to a task and the kernel stack would overwrite it \
             (RFC-0.39-003, E-097)",
            pa, RAM_BASE, stack_top
        );
    }
    kprintln!(
        "mm: kernel image and stack reserved [{:#x}, {:#x})",
        RAM_BASE,
        stack_top
    );
    if let Ok((pa, len)) = dtb {
        // Keep firmware's device tree out of the free pool: its real extent,
        // not a fixed page. A failure here is HEARD — this call used to have its
        // error discarded, and with a wrong pointer it failed on its very first
        // frame, so the real tree's page stayed allocatable and nobody knew.
        match fa!().reserve_range(pa, pa + len, FrameOwner::Dtb) {
            Ok(()) => kprintln!("mm: device tree reserved"),
            Err(e) => kprintln!("mm: device tree NOT reserved: {:?}", e),
        }
    }
    for &(start, end, _) in MMIO_REGIONS {
        if start < RAM_BASE {
            let _ = fa!().reserve_range(start, end, FrameOwner::Mmio);
        }
    }
    kprintln!(
        "mm: frame allocator ready  ({} free frames)",
        fa!().free_count()
    );

    // Kernel page table.
    let kernel_root = fa!()
        .alloc_frame(FrameOwner::KernelPageTable)
        .expect("kernel root PT");
    // SAFETY: category=phys-id-map-assumption freshly allocated 4-KiB frame.
    unsafe { core::ptr::write_bytes(kernel_root.pa() as *mut u8, 0, 4096) };

    // Identity-map kernel + boot scratch + kernel stack.
    //
    // The identity map must reach __stack_top (linker symbol) because:
    //  - the kernel stack lives between __stack_bottom and __stack_top,
    //    which is 4 MiB above BSS end — well above boot_end (BSS+2MiB).
    //  - Sv39 is enabled before kmain returns, so any stack access after
    //    enable_sv39 must be covered by the page table.
    //
    // boot_end (BSS + 2 MiB) is kept as the bump-allocator ceiling; the
    // stack pages are additionally mapped here.
    // SAFETY: category=linker-symbol a linker-provided symbol; only its address is taken, it is never read or written.
    // stack_top computed for reference; map_end uses RAM_END instead
    // (mapping only up to stack_top caused StorePageFault in spawn when
    // the frame allocator advanced past __stack_top with many services).
    let _stack_top = unsafe { &__stack_top as *const u8 as usize };
    // SAFETY: category=linker-symbol a linker-provided symbol; only its address is taken, it is never read or written.
    let text_end = unsafe { &__text_end as *const u8 as usize };
    // SAFETY: category=linker-symbol a linker-provided symbol; only its address is taken, it is never read or written.
    let rodata_end = unsafe { &__rodata_end as *const u8 as usize };
    // Extend the kernel identity map to cover all of physical RAM.
    // The kernel must write-initialise every physical frame it allocates
    // (zeroing text pages for spawned tasks). With many services the frame
    // allocator advances well past __stack_top, so limiting map_end to
    // stack_top causes StorePageFault inside spawn's dst.fill(0). Mapping
    // all RAM is safe: W^X is preserved for the kernel's own text/rodata,
    // and the rest is correctly R|W (data, stacks, user frames).
    let map_end = crate::platform::qemu_virt::RAM_END;

    // RFC 009/018: W^X — three-region split (sections are 4 KiB page-aligned).
    //   .text   [RAM_BASE  .. text_end)   → R | X   (execute, not writable)
    //   .rodata [text_end  .. rodata_end) → R        (read-only, not executable)
    //   rest    [rodata_end.. map_end)    → R | W   (read-write, not executable)
    // link.ld ALIGN(4096) ensures no page straddles two regions (RFC 018).
    let mut va = RAM_BASE;
    while va < map_end {
        let f = PhysFrame::from_pa(va).unwrap();
        let perms = if va < text_end {
            VmPerms::R | VmPerms::X // .text: execute only, not writable
        } else if va < rodata_end {
            VmPerms::R // .rodata: read-only, not executable
        } else {
            VmPerms::R | VmPerms::W // .data / .bss / stack: read-write, not executable
        };
        // SAFETY: category=page-table-mutation kernel_root valid; sfence inside enable_sv39.
        unsafe {
            mm::page_table::map_page(
                kernel_root.pa(),
                VirtAddr(va),
                f,
                perms,
                fa!(),
                FrameOwner::KernelPageTable,
            )
            .expect("kernel map");
        }
        va += 4096;
    }
    // UART identity-map.
    let uart_f = PhysFrame::from_pa(0x1000_0000).unwrap();
    // SAFETY: category=page-table-mutation same.
    unsafe {
        mm::page_table::map_page(
            kernel_root.pa(),
            VirtAddr(0x1000_0000),
            uart_f,
            VmPerms::R | VmPerms::W,
            fa!(),
            FrameOwner::KernelPageTable,
        )
        .expect("uart map");
    }

    // Map all 8 virtio-mmio slots (0x10001000..0x10009000) in the kernel
    // page table so sys_platform_info_get can scan them from kernel mode.
    for i in 0..8usize {
        let va_pa = 0x1000_1000 + i * 0x1000;
        if let Ok(f) = PhysFrame::from_pa(va_pa) {
            // SAFETY: category=page-table-mutation address and size validated against the physical memory map before this call.
            unsafe {
                let _ = mm::page_table::map_page(
                    kernel_root.pa(),
                    VirtAddr(va_pa),
                    f,
                    VmPerms::R | VmPerms::W,
                    fa!(),
                    FrameOwner::KernelPageTable,
                );
            }
        }
    }

    // Enable Sv39.
    // SAFETY: category=csr-asm all required kernel mappings present; sfence inside.
    unsafe { satp::enable_sv39(kernel_root.pfn as usize) };
    // Store kernel root PFN for use by sys_task_spawn.
    KERNEL_ROOT_PFN.store(
        kernel_root.pfn as usize,
        core::sync::atomic::Ordering::Relaxed,
    );
    kprintln!("vm: sv39 enabled");
    AUDIT.lock_free_append(AuditKindInternal::Boot, 0, 0, 0);

    // Install trap vector.
    // SAFETY: category=csr-asm called once before any user-mode entry or interrupt enable.
    unsafe { init_trap() };
    kprintln!("trap: stvec installed");

    // Initialise task table and scheduler.
    ks_init!(TASK_TABLE, TaskTable::new());
    ks_init!(SCHEDULER, Scheduler::new());
    ks_init!(CAP_TABLE, cap::table::CapTable::new());
    ks_init!(EP_TABLE, cap::table::EndpointTable::new());
    ks_init!(LEASE_TABLE, lease::LeaseTable::new());
    kprintln!("M3: capability table initialized");
    kprintln!("M3: endpoint table initialized");
    let table = ks_get!(TASK_TABLE);
    let sched = ks_get!(SCHEDULER);
    let cap_table = ks_get!(CAP_TABLE); // RFC 004: used for bootstrap cap install
    let et = ks_get!(EP_TABLE);

    // Endpoint object 0. It was "the shared IPC endpoint" every service's slot 0 pointed
    // at; RFC-0.41-002 removed every grant that could receive on it. It is still
    // allocated so that the object ids below keep their numbers, and it has no
    // receiver: `capability-topology` fails if any install gives a capability to
    // receive on it.
    let ep_obj_id = et.alloc().expect("alloc endpoint");
    kprintln!("M3: endpoint created (id={})", ep_obj_id);
    // Endpoint 1: storaged private endpoint (storaged listens; init calls).
    let storaged_ep_id = et.alloc().expect("alloc storaged endpoint");
    let _ = storaged_ep_id; // id=1
    // Endpoints 2-4: M8 service private endpoints.
    let measuredd_ep_id = et.alloc().expect("alloc measuredd endpoint");
    let _ = measuredd_ep_id; // id=2
    let attestd_ep_id = et.alloc().expect("alloc attestd endpoint");
    assert_eq!(
        attestd_ep_id,
        fjell_abi::service::ATTESTD_EP_OBJECT,
        "ATTESTD_EP_OBJECT does not name the object just allocated"
    );
    let recoveryd_ep_id = et.alloc().expect("alloc recoveryd endpoint");
    let _ = recoveryd_ep_id; // id=4
    // RFC 040: cap-broker's dedicated endpoint. The spawn layout (broker
    // slot 0, neg-test slot 3) and init's CSpace cap already referenced
    // object 5, but the allocation itself was missing, so every IPC to the
    // broker's dedicated endpoint failed with InvalidCap and the policy
    // negative tests silently never ran (architect review v0.18 follow-up).
    let capbroker_ep_id = et.alloc().expect("alloc cap-broker endpoint");
    let _ = capbroker_ep_id; // id=5
    // RFC 042: sample-service's dedicated endpoint for the IPC blocked-call /
    // late-reply protocol. On the shared endpoint the handshake was stolen by
    // whichever service was first in the recv queue (typically auditd), so
    // the BLOCKED_CALL and LATE_REPLY scenarios never ran deterministically
    // (architect review v0.18 follow-up).
    let sample_ep_id = et.alloc().expect("alloc sample-service endpoint");
    let _ = sample_ep_id; // id=6
    // RFC-v0.23-001: dedicated endpoints for the ABDD live path. Allocated
    // here alongside their object IDs, not just referenced by spawn.rs's
    // ep_obj table and init's CSpace slots — see the cap-broker/sample-service
    // comments just above for what happens when this step is skipped.
    let semantic_stream_ep_id = et.alloc().expect("alloc semantic-stream endpoint");
    let _ = semantic_stream_ep_id; // id=7
    let proxy_text_ep_id = et.alloc().expect("alloc proxy-text endpoint");
    let _ = proxy_text_ep_id; // id=8
    // RFC-0.25-001: driver-uart's dedicated endpoint for delivering received
    // bytes to init. See the cap-broker/sample-service comments above for
    // what happens when this allocation step is skipped.
    let uart_rx_ep_id = et.alloc().expect("alloc uart-rx endpoint");
    let _ = uart_rx_ep_id; // id=9
    // RFC-0.28-001: service-manager's dedicated readiness endpoint, and the
    // object it relays storaged/measuredd/attestd/recoveryd's readiness to
    // `init` over. Referenced by `spawn.rs`'s `ep_obj` table and by every
    // service's unconditional `SERVICE_READY_SEND_SLOT` install
    // (`fjell_abi::service::SERVICE_MANAGER_EP_OBJECT`/`INIT_RELAY_EP_OBJECT`)
    // — allocated here alongside their object IDs, not just referenced, for
    // the same reason the cap-broker/sample-service/ABDD/uart-rx comments
    // above already give: skip this step and every IPC to the object fails
    // with `InvalidCap`. Confirmed live: this step was missing on first
    // implementation and reproduced exactly that failure.
    let service_manager_ep_id = et
        .alloc()
        .expect("alloc service-manager readiness endpoint");
    let _ = service_manager_ep_id; // id=10
    let init_relay_ep_id = et.alloc().expect("alloc init-relay endpoint");
    let _ = init_relay_ep_id; // id=11
    // RFC-0.33-001 D8: bootctl's own dedicated endpoint. Same allocation
    // step, same reason as every comment above it — and the same mistake:
    // `fjell_abi::service::BOOTCTL_EP_OBJECT` was defined and referenced by
    // `spawn.rs`'s `ep_obj` table and the `BOOTCTL_HEALTH_CALL_SLOT`
    // capability without this call, so the capability was valid (correct
    // generation, correct rights) and the send still failed with InvalidCap
    // — from `EndpointTable::get_mut` finding the object unallocated, not
    // from anything wrong with the capability itself. Confirmed live: the
    // BOOT_HEALTH_OK/BOOT_HEALTH_FAILED sends both failed with exactly this
    // error until this line was added.
    let bootctl_health_ep_id = et.alloc().expect("alloc bootctl endpoint");
    let _ = bootctl_health_ep_id; // id=12
    // RFC-0.34-001 D8: each presentation's own endpoint, where the stream's
    // wake arrives. Same allocation step, same reason as every comment above —
    // and unlike them, **the id is asserted**: `alloc()` hands out the next
    // free object, so a constant that names an object nobody allocated (or an
    // allocation added above this line without moving the constant) stops the
    // boot here, in every tier, instead of failing one IPC later with
    // `InvalidCap` from a perfectly valid capability.
    let proxy_braille_ep_id = et.alloc().expect("alloc proxy-braille endpoint");
    assert_eq!(
        proxy_braille_ep_id,
        fjell_abi::service::PROXY_BRAILLE_EP_OBJECT,
        "PROXY_BRAILLE_EP_OBJECT does not name the object just allocated"
    );
    // RFC-0.33-001 D17: `neg-test`'s own endpoint, where `init` sends the
    // console-byte trigger for the reset scenario. Asserted, like the above.
    let neg_test_ep_id = et.alloc().expect("alloc neg-test endpoint");
    assert_eq!(
        neg_test_ep_id,
        fjell_abi::service::NEG_TEST_EP_OBJECT,
        "NEG_TEST_EP_OBJECT does not name the object just allocated"
    );
    // RFC-0.34-001 D11: the test-only presentation's endpoint (the stream's wake).
    let svc_presentation_fault_ep_id = et.alloc().expect("alloc svc-presentation-fault endpoint");
    assert_eq!(
        svc_presentation_fault_ep_id,
        fjell_abi::service::SVC_PRESENTATION_FAULT_EP_OBJECT,
        "SVC_PRESENTATION_FAULT_EP_OBJECT does not name the object just allocated"
    );
    // RFC-0.34-004 D5/R6: the test-only liar presentation's endpoint — never
    // woken (it never asks), allocated and asserted the same as every other
    // service's.
    let svc_presentation_liar_ep_id = et.alloc().expect("alloc svc-presentation-liar endpoint");
    assert_eq!(
        svc_presentation_liar_ep_id,
        fjell_abi::service::SVC_PRESENTATION_LIAR_EP_OBJECT,
        "SVC_PRESENTATION_LIAR_EP_OBJECT does not name the object just allocated"
    );
    // RFC-0.35-001 R5/R6 (closes E-072, E-070): the update path's metadata
    // channel — the one shared object `secure-transportd` and `upgraded`
    // both hold a SEND|RECV capability to.
    let update_channel_ep_id = et.alloc().expect("alloc update-channel endpoint");
    assert_eq!(
        update_channel_ep_id,
        fjell_abi::service::UPDATE_CHANNEL_EP_OBJECT,
        "UPDATE_CHANNEL_EP_OBJECT does not name the object just allocated"
    );
    // RFC-0.35-001 R7: `verifyd`'s own dedicated endpoint. It receives on it and
    // nothing calls it (RFC-0.57-002 Amendment 4); a shared object is not allowed
    // as a service's own (RFC-0.41-002).
    let verifyd_ep_id = et.alloc().expect("alloc verifyd endpoint");
    assert_eq!(
        verifyd_ep_id,
        fjell_abi::service::VERIFYD_EP_OBJECT,
        "VERIFYD_EP_OBJECT does not name the object just allocated"
    );
    // RFC-0.37-001 R2/R4: the one shared object `fleetd` and `diagnosticsd`
    // both hold a SEND|RECV capability to — the same shape as
    // `update_channel_ep_id` above, not a one-way wake.
    let diagnosticsd_tools_ep_id = et.alloc().expect("alloc diagnosticsd-tools endpoint");
    assert_eq!(
        diagnosticsd_tools_ep_id,
        fjell_abi::service::DIAGNOSTICSD_TOOLS_EP_OBJECT,
        "DIAGNOSTICSD_TOOLS_EP_OBJECT does not name the object just allocated"
    );
    // RFC-0.37-001 R3: `fleetd`'s own endpoint, where `init` sends the
    // console-byte trigger. Asserted, like every other dedicated endpoint
    // above.
    let fleetd_trigger_ep_id = et.alloc().expect("alloc fleetd-trigger endpoint");
    assert_eq!(
        fleetd_trigger_ep_id,
        fjell_abi::service::FLEETD_TRIGGER_EP_OBJECT,
        "FLEETD_TRIGGER_EP_OBJECT does not name the object just allocated"
    );
    // RFC-0.41-002 R2/R3: the three images that actually receive on their slot 0
    // get an endpoint of their own, because the shared default is gone. Asserted,
    // like every other dedicated endpoint above.
    let netd_ep_id = et.alloc().expect("alloc netd endpoint");
    assert_eq!(
        netd_ep_id,
        fjell_abi::service::NETD_EP_OBJECT,
        "NETD_EP_OBJECT does not name the object just allocated"
    );
    let configd_ep_id = et.alloc().expect("alloc configd endpoint");
    assert_eq!(
        configd_ep_id,
        fjell_abi::service::CONFIGD_EP_OBJECT,
        "CONFIGD_EP_OBJECT does not name the object just allocated"
    );
    let neg_test_own_ep_id = et.alloc().expect("alloc neg-test scratch endpoint");
    assert_eq!(
        neg_test_own_ep_id,
        fjell_abi::service::NEG_TEST_OWN_EP_OBJECT,
        "NEG_TEST_OWN_EP_OBJECT does not name the object just allocated"
    );
    // ...and the whole table, so the total cannot drift from the constant the
    // host test counts allocations against (`ENDPOINT_OBJECT_COUNT`).
    assert_eq!(
        neg_test_own_ep_id + 1,
        fjell_abi::service::ENDPOINT_OBJECT_COUNT,
        "ENDPOINT_OBJECT_COUNT is not one past the last endpoint allocated"
    );

    // Idle task — no capabilities needed.
    // SAFETY: category=linker-symbol a linker-provided symbol; only its address is taken, it is never read or written.
    let idle_ksp = unsafe { &__stack_top as *const u8 as usize };
    let mut idle = Task::new(TaskId::new(0, 0), PRIORITY_IDLE, idle_ksp, 0);
    idle.state = TaskState::Runnable;
    let idle_id = table.insert(idle).expect("idle insert");
    sched.set_idle(idle_id);

    // ── M4: spawn fjell-init as the first user task ───────────────────────────
    //
    // fjell-init orchestrates the entire user-space service plane.
    // All other services (configd, cap-broker, auditd, service-manager,
    // sample-service) are spawned by init via sys_task_spawn / sys_task_start.
    {
        use fjell_abi::service::ImageId;
        use task::image::image_bytes;
        use task::image::{SERVICE_BASE_VA, SERVICE_STACK_TOP};

        let init_bytes = image_bytes(ImageId::INIT).expect("init image missing");
        let tid = TaskId::new(1, 0);

        // RFC-0.51-001 D4: init's root is a **per-task** table (the id is known here: slot 1, generation 0), tagged to it. `init`
        // exits in every boot and is never destroyed, so these tables are retained for the life of the boot -- which is why the
        // word "retained" survives in `destroy`'s line.
        let root_f = fa!()
            .alloc_frame(FrameOwner::UserPageTable { task: tid })
            .expect("init root");
        let mut aspace = AddressSpace::new(tid, root_f);
        aspace.clone_kernel_half(kernel_root);

        let uart_f = PhysFrame::from_pa(0x1000_0000).unwrap();
        aspace
            .map_page(
                VirtAddr(0x1000_0000),
                uart_f,
                VmPerms::R | VmPerms::W,
                VmRegionKind::Mmio,
                fa!(),
            )
            .expect("init uart map");

        // RFC-0.25-001: init is bootstrapped here directly rather than via
        // task::spawn::spawn() (which every OTHER service goes through), so
        // it needs its own copy of the PLIC page mapping that spawn.rs
        // applies to every task it creates. Missing this made kmain's own
        // plic::init() call (after satp switches to init's table, below)
        // fault with StorePageFault the first time it touched the PLIC —
        // caught live rather than assumed.
        for &pa in plic::MAPPED_PAGES.iter() {
            if let Ok(f) = PhysFrame::from_pa(pa) {
                let _ = aspace.map_page(
                    VirtAddr(pa),
                    f,
                    VmPerms::R | VmPerms::W,
                    VmRegionKind::Mmio,
                    fa!(),
                );
            }
        }

        // Map all 8 virtio-mmio slots (R|W, no U) for kernel-mode scanning.
        for i in 0..8usize {
            let mmio_pa = 0x1000_1000 + i * 0x1000;
            if let Ok(f) = PhysFrame::from_pa(mmio_pa) {
                let _ = aspace.map_page(
                    VirtAddr(mmio_pa),
                    f,
                    VmPerms::R | VmPerms::W,
                    VmRegionKind::Mmio,
                    fa!(),
                );
            }
        }

        // RFC-0.33-001 D8: same reasoning as the PLIC copy above — init is
        // bootstrapped directly rather than via `task::spawn::spawn()`, so it
        // needs its own copy of the reset device's page mapping too.
        if let Ok(f) = PhysFrame::from_pa(platform::qemu_virt::RESET_DEVICE_PA) {
            let _ = aspace.map_page(
                VirtAddr(platform::qemu_virt::RESET_DEVICE_PA),
                f,
                VmPerms::R | VmPerms::W,
                VmRegionKind::Mmio,
                fa!(),
            );
        }

        // Map text pages (flat binary may span multiple pages)
        let pages = (init_bytes.len() + 4095) / 4096;
        for pg in 0..pages {
            let f = fa!()
                .alloc_frame(FrameOwner::UserText { task: tid })
                .expect("init text");
            let start = pg * 4096;
            let end = (start + 4096).min(init_bytes.len());
            // SAFETY: category=phys-id-map-assumption address and size validated against the physical memory map before this call.
            unsafe {
                let dst = core::slice::from_raw_parts_mut(f.pa() as *mut u8, 4096);
                dst.fill(0);
                dst[..(end - start)].copy_from_slice(&init_bytes[start..end]);
            }
            aspace
                .map_page(
                    VirtAddr(SERVICE_BASE_VA + pg * 4096),
                    f,
                    VmPerms::R | VmPerms::X | VmPerms::U,
                    VmRegionKind::UserText,
                    fa!(),
                )
                .expect("init text map");
            if pg == 0 {
                kprintln!("[diag] spawn slot=1 page0 PA=0x{:x}", f.pa());
            }
        }

        // RFC 007: DMA is now allocated per-task via sys_dma_alloc at VA 0x6000_0000+.
        // No pre-mapping needed here.

        // Map all 16 stack pages (64 KiB, from 0x80000 to 0x90000).
        const INIT_STACK_PAGES: usize = 16;
        let stack_base = SERVICE_STACK_TOP - INIT_STACK_PAGES * 4096;
        for pg in 0..INIT_STACK_PAGES {
            let sf = fa!()
                .alloc_frame(FrameOwner::UserStack { task: tid })
                .expect("init stack");
            aspace
                .map_page(
                    VirtAddr(stack_base + pg * 4096),
                    sf,
                    VmPerms::R | VmPerms::W | VmPerms::U,
                    VmRegionKind::UserStack,
                    fa!(),
                )
                .expect("init stack map");
        }

        // RFC-0.38-001 R2: the BootInfo record. Hash the embedded service
        // images (this is the boot-time cost R3 measures), put the result in a
        // read-only user page, and tell init where it is through `a1`.
        let (image_count, image_digest) = boot_info::image_set().expect("image set digest");
        {
            let bi_f = fa!()
                .alloc_frame(FrameOwner::UserData { task: tid })
                .expect("init boot info");
            let record = fjell_abi::boot::BootInfo::new(
                (RAM_END - RAM_BASE) as u64,
                image_count,
                image_digest.0,
            )
            .to_bytes();
            // SAFETY: category=phys-id-map-assumption the frame was allocated one statement ago and is identity-mapped in the kernel; nothing else holds it yet.
            unsafe {
                let dst = core::slice::from_raw_parts_mut(bi_f.pa() as *mut u8, 4096);
                dst.fill(0);
                dst[..record.len()].copy_from_slice(&record);
            }
            aspace
                .map_page(
                    VirtAddr(boot_info::BOOT_INFO_VA),
                    bi_f,
                    VmPerms::R | VmPerms::U,
                    VmRegionKind::UserRodata,
                    fa!(),
                )
                .expect("init boot info map");
        }
        {
            let mut hex = [0u8; 64];
            kprintln!(
                "boot: service image set: {} images, digest sha256:{}",
                image_count,
                image_digest.to_hex(&mut hex)
            );
        }

        let kstack_f = fa!()
            .alloc_frame(FrameOwner::KernelStack)
            .expect("init kstack");

        let mut t = Task::new(tid, PRIORITY_USER, kstack_f.pa() + 4096, SERVICE_STACK_TOP);
        t.satp_root_pfn = root_f.pfn as usize;
        t.trap_frame.sepc = SERVICE_BASE_VA;
        t.trap_frame.gpr[2] = SERVICE_STACK_TOP; // sp
        t.trap_frame.gpr[11] = boot_info::BOOT_INFO_VA; // a1 = BootInfo (RFC-0.38-001 R2)
        t.trap_frame.sstatus = 1 << 5; // SPIE, SPP=0
        t.state = TaskState::Runnable;
        // RFC-v0.23-002: init is spawned directly here rather than through
        // task::spawn::spawn() (which sets image_id for every other
        // service), so it never got a real image_id — it stayed at
        // Task::new's ImageId(0xFFFF) sentinel. The kernel's milestone
        // markers now key on image_id rather than table index, and need
        // this to identify init's own exit.
        t.image_id = ImageId::INIT;

        let ins_id = table.insert(t).expect("init insert");
        sched.enqueue_runnable(ins_id, PRIORITY_USER);
        AUDIT.lock_free_append(AuditKindInternal::TaskCreate, 1, 0, 0);

        // RFC 004: Grant init task bootstrap capabilities so it can spawn
        // services and manage leases.  Service-manager receives TaskCreate
        // and TaskControl via cap_derive after init spawns it.
        {
            use fjell_cap::slot::Capability;
            use fjell_cap::{CapKind, CapRights, CapState, ObjectScope};
            let cs = cap_table
                .cspace_mut(1 /* init task index */)
                .expect("init CSpace");
            // Slot 27 is deliberately empty (RFC-0.45-002 R2). It held a `CapInstall`
            // capability described as "revoked after BOOTSTRAP_COMPLETE (v0.3 cleanup)";
            // the revocation never happened, nothing in `fjell-init` used the slot, and
            // RFC 056 says only the broker holds the install authority after bootstrap.
            // A capability whose comment promises a revocation that does not occur is
            // removed, not kept.
            // Slot 28: TaskCreate — init can spawn service tasks.
            cs.grant(
                28,
                Capability {
                    kind: CapKind::TaskCreate,
                    object_id: 0,
                    rights: CapRights::TASK_CREATE,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot 29: TaskControl — init can start spawned tasks.
            // **Not `TASK_KILL`** (RFC-0.49-001 D2): `ALL_NON_META` contains bit 15, so this grant used to carry a right
            // for an operation nobody could perform -- and would have armed `init` to destroy any task the day `TaskKill`
            // was dispatched. `init` exits in every boot; the kill right is granted by name, to `service-manager` and
            // `neg-test`, and `capability-topology` counts every holder, through the blanket as well.
            cs.grant(
                29,
                Capability {
                    kind: CapKind::TaskControl,
                    object_id: 0,
                    rights: CapRights::TASK_START | CapRights::TASK_STATUS,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot 30: LeaseAdmin — init can create/revoke leases.
            cs.grant(
                30,
                Capability {
                    kind: CapKind::LeaseAdmin,
                    object_id: 0,
                    rights: CapRights::LEASE_CREATE
                        | CapRights::LEASE_REVOKE
                        | CapRights::LEASE_INSPECT
                        | CapRights::LEASE_BIND,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );

            // Slot 0: nothing (RFC-0.41-002 R3). It used to be "shared IPC endpoint
            // (for service broadcasts)" -- ALL_NON_META on object 0, the object twenty
            // images shared. `init` never used it (it speaks through slots 1.. and the
            // named ones below) and nothing ever broadcast; object 0 is still allocated
            // so the object ids below keep their numbers, but no task holds a
            // capability to receive on it.
            // Slot 1: cap-broker private endpoint (endpoint id=5, RFC 040).
            // Init uses this to send BOOTSTRAP_COMPLETE.
            cs.grant(
                1,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: 5,
                    rights: CapRights::CALL,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot 2: storaged private endpoint (endpoint id=1).
            //
            // RFC-0.28-001 (closes E-024 for this object): rights narrowed
            // from `ALL_NON_META` to `CALL` only, the same narrowing
            // RFC-0.26-004 already applied to slot 6 (semantic-stream)
            // below. `init`'s only remaining use of this capability is
            // a blocking `ipc_call` (block I/O) — it no longer
            // receives readiness here (see `INIT_RELAY_RECV_SLOT` below
            // and `fjell-init/src/main.rs`'s M6 section). `storaged`'s own
            // endpoint now has exactly one receiver — `storaged` itself —
            // as a structural fact: even a future `sys_ipc_recv` added
            // here would fail the rights check.
            cs.grant(
                2,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: 1,
                    rights: CapRights::CALL,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slots 3-5: M8 service private endpoints — narrowed to `CALL`
            // for the same reason and by the same RFC as slot 2 above.
            cs.grant(
                3,
                Capability {
                    // measuredd (ep id=2)
                    kind: CapKind::Endpoint,
                    object_id: 2,
                    rights: CapRights::CALL,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            cs.grant(
                4,
                Capability {
                    // attestd (RFC-0.44-001 R1: named, not the literal 3)
                    kind: CapKind::Endpoint,
                    object_id: fjell_abi::service::ATTESTD_EP_OBJECT,
                    rights: CapRights::CALL,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            cs.grant(
                5,
                Capability {
                    // recoveryd (ep id=4)
                    kind: CapKind::Endpoint,
                    object_id: 4,
                    rights: CapRights::CALL,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot 6: RFC-v0.23-001 ABDD live path — semantic-stream (ep id=7).
            //
            // RFC-0.26-004 (closes E-020/E-021): rights narrowed from
            // `ALL_NON_META` to `CALL` only. `init`'s only remaining use of
            // this capability is `emit_envelope`'s blocking `ipc_call`
            // (checked against `CapRights::CALL`, not `SEND`/`RECV`) — it
            // no longer receives on this endpoint at all (the
            // `wait_ready_exact` call that used to is removed; see
            // `fjell-init/src/main.rs`'s M5 section). This is what makes
            // "a service's endpoint has exactly one receiver" a structural
            // fact rather than a currently-true accident of what the
            // source happens to call: even a future `sys_ipc_recv` added
            // here would fail the rights check, not silently reintroduce
            // the hazard.
            //
            // Slot 7 (proxy-text, ep id=8) was removed entirely rather than
            // narrowed: `init` never sent to proxy-text directly (only
            // `wait_ready_exact` used it), so no residual capability was
            // needed once that call was gone.
            cs.grant(
                6,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: 7,
                    rights: CapRights::CALL,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot 7 (RFC-0.28-001): reuses the slot vacated above.
            // RECEIVE-only capability to `INIT_RELAY_EP_OBJECT` —
            // service-manager relays storaged/measuredd/attestd/recoveryd's
            // readiness here, one message per service, once each has sent
            // `SERVICE_READY` to service-manager's own dedicated endpoint.
            // Nothing else ever sends on this object, so `init`'s wait here
            // can never collide with unrelated traffic (contrast object 0,
            // which auditd and bootctl also default to and race
            // service-manager for — see
            // rfcs/answers/RFC-0.28-001-readiness-topology-answer.md §3).
            cs.grant(
                fjell_abi::service::INIT_RELAY_RECV_SLOT as usize,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: fjell_abi::service::INIT_RELAY_EP_OBJECT,
                    rights: CapRights::RECV,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot 8: uart-rx endpoint (ep id=9, RFC-0.25-001). driver-uart
            // sends received bytes here; init receives them.
            cs.grant(
                8,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: 9,
                    rights: CapRights::RECV,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot `INIT_NEG_TEST_SEND_SLOT` (RFC-0.33-001 D17, the sixth kernel
            // touch): SEND only, to `neg-test`'s own endpoint. `init` reads a
            // console byte and sends one message; that byte's only power is to ask
            // `neg-test` to run its reboot scenario, and `neg-test` still holds
            // the capability check.
            cs.grant(
                fjell_abi::service::INIT_NEG_TEST_SEND_SLOT as usize,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: fjell_abi::service::NEG_TEST_EP_OBJECT,
                    rights: CapRights::SEND,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot `INIT_FLEETD_SEND_SLOT` (RFC-0.37-001 R3): SEND only, to
            // `fleetd`'s own endpoint — mirrors `INIT_NEG_TEST_SEND_SLOT`
            // immediately above. `init` reads a console byte and sends one
            // message; that byte's only power is to ask `fleetd` to run its
            // one scenario (ask `diagnosticsd` for a bundle), and `fleetd`
            // still does the asking itself.
            cs.grant(
                fjell_abi::service::INIT_FLEETD_SEND_SLOT as usize,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: fjell_abi::service::FLEETD_TRIGGER_EP_OBJECT,
                    rights: CapRights::SEND,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot `INIT_BOOTCTL_CALL_SLOT` (RFC-0.55-001 R7, A1-1): CALL only, to
            // `bootctl`'s endpoint. `init` reads the boot-control region and this is
            // how it tells `bootctl` what it found. It adds no disk authority --
            // `init` already holds slot 2 -- and `bootctl` checks the sender.
            cs.grant(
                fjell_abi::service::INIT_BOOTCTL_CALL_SLOT as usize,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: fjell_abi::service::BOOTCTL_EP_OBJECT,
                    rights: CapRights::CALL,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slot `SERVICE_READY_SEND_SLOT` (RFC-0.33-001 D9): init is not
            // spawned through `spawn.rs`'s per-image loop, so it never got
            // the SEND-only capability to service-manager's dedicated
            // endpoint every OTHER service is installed unconditionally
            // (`spawn.rs`). Init does not send `SERVICE_READY` — it uses this
            // slot to send `tags::SM_REGISTER_REQUIRED` instead, the same
            // destination object, a different tag, same as `bootctl`'s own
            // endpoint carries three different tags on one capability.
            cs.grant(
                fjell_abi::service::SERVICE_READY_SEND_SLOT as usize,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: fjell_abi::service::SERVICE_MANAGER_EP_OBJECT,
                    rights: CapRights::SEND,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    parent: None,
                    lease: None,
                },
            );
            // Slots 31-34: MmioRegion — one per QEMU virt MMIO region (RFC 016).
            let mmio_table = mmio_region_table();
            for (i, _region) in mmio_table.iter().enumerate().take(MMIO_REGION_COUNT) {
                let slot = 31 + i;
                cs.grant(
                    slot,
                    Capability {
                        kind: CapKind::MmioRegion,
                        object_id: i as u32,
                        rights: CapRights::MMIO_MAP,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        parent: None,
                        lease: None,
                    },
                );
            }
            // RFC-0.49-001 R2: a refused boot grant is a boot failure, not a silent omission.
            if let Err(e) = cs.finish_grants() {
                panic!("init bootstrap: boot grants not clean: {:?}", e);
            }
        }
        kprintln!("M4: init task ready");
    }

    kprintln!("sched: started");

    // Choose the first task and enter user mode.
    // From this point on, all scheduling is handled in trap_dispatch.
    let first_id = sched.choose_next();
    task::scheduler::dispatch_to(sched, first_id);
    let first_satp = if let Some(t) = table.get_mut(first_id) {
        t.state = TaskState::Running;
        t.accounting.run_count += 1;
        t.satp_root_pfn
    } else {
        0
    };

    let first_tf = &table.get(first_id).unwrap().trap_frame;

    // Switch to the first task's address space.
    // SAFETY: category=csr-asm first_satp comes from the task's root PhysFrame.pfn.
    if first_satp != 0 {
        // SAFETY: category=csr-asm address and size validated against the physical memory map before this call.
        unsafe { satp::enable_sv39(first_satp) };
    }

    // Set up sscratch pointing to the STATIC trap scratch record.
    // scratch[0] = boot stack top (kernel sp restored on trap entry).
    // scratch[1] = &TrapFrame of the first task.
    // Must be static — sscratch is read on every future trap, long after
    // this stack frame is gone.
    // SAFETY: category=kernel-global-mutable TRAP_SCRATCH is static; valid for the entire kernel lifetime.
    unsafe {
        let s = &mut *TRAP_SCRATCH.0.get();
        s[0] = idle_ksp;
        s[1] = first_tf as *const _ as usize;
        csr::write_sscratch(s.as_ptr() as usize);
    }

    // RFC-0.25-001: bring up the external interrupt plane. Must run after
    // sscratch is initialised (a trap taken before this point would follow
    // a dangling scratch pointer) and is the last step before entering user
    // mode, so nothing downstream depends on interrupts being masked.
    //
    // SAFETY: category=mmio-access sscratch is initialised above; the PLIC's
    // three pages and UART0 are mapped in the first task's page table by
    // spawn.rs, and satp already points at it (enable_sv39 above).
    unsafe {
        plic::init();
        // UART0 = IRQ 10 on QEMU virt (handoff §2, R6). Enabled here, once,
        // independent of whether any driver has bound it yet — required so
        // an interrupt with no bound task can actually be observed
        // (RFC-0.25-001 Demonstration 3), not just theorised about.
        plic::enable(10);
        console::enable_rx_interrupt();
        csr::enable_external_interrupt();
    }
    kprintln!("irq: external interrupt plane enabled (PLIC ctx 1, UART0=irq10)");

    // SAFETY: category=csr-asm first_tf is valid; sepc in user VA; sstatus.SPP=0.
    unsafe { trap::dispatch::first_entry(first_tf) }
}

// ── Panic handler ─────────────────────────────────────────────────────────────

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    kprintln!("\n[KERNEL PANIC] {}", info);
    loop {}
}
