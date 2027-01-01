//! Task spawn primitive — M4.
//!
//! Loads a flat service binary from the embedded image table into a fresh
//! address space and returns the new `TaskId`.

use crate::mm::address::{PhysFrame, VirtAddr};
use crate::mm::error::MmError;
use crate::mm::frame_alloc::{FrameAllocator, FrameOwner};
use crate::mm::region::VmRegionKind;
use crate::mm::vspace::{AddressSpace, VmPerms};
use crate::task::image::{SERVICE_BASE_VA, SERVICE_STACK_TOP, image_bytes};
use crate::task::scheduler::PRIORITY_USER;
use crate::task::tcb::{Task, TaskState};
use fjell_abi::error::SysError;
use fjell_abi::service::ImageId;
use fjell_abi::task::TaskId;

// RFC-0.26-001 (closes Errata E-018): this used to be a local `const
// PRIORITY_USER: u8 = 2`, shadowing `task::scheduler::PRIORITY_USER` (32)
// with a different value. See rfcs/answers/RFC-0.26-001-scheduler-priority-
// unification-investigation.md for why unifying just this constant alone
// (without also fixing `sys_task_start`'s own separate hardcoded literal)
// hung the M6 boot sequence, and why the two sites had to be fixed together.

// What `spawn_with_lease` (below) does for `image_id`; `spawn` adds the boot lease.
//
// Allocates frames for text + stack, maps them in a new address space,
// creates a TCB and inserts it into the task table.
//
// Returns the new `TaskId`.  The task is in `Created` state
// and must be started with `sys_task_start`.

/// RFC-0.34-002 D11: `map_page`'s only two failure paths are "no frame for an
/// intermediate page-table level" and "the page is already mapped" (see
/// `mm::page_table::map_page` and `ensure_next_level`) -- both of which `SysError`
/// already has a value for. Propagating the real kind instead of collapsing every
/// mapping failure to `NoMemory` costs nothing and needs no new ABI value.
fn map_page_err(e: MmError) -> SysError {
    match e {
        MmError::AlreadyMapped => SysError::AlreadyMapped,
        // `OutOfMemory` is the only other path `map_page` can take; anything else
        // reaching here would be a new failure mode this function was not written
        // for, so it still reads as `NoMemory` rather than silently mapping to the
        // wrong named error.
        _ => SysError::NoMemory,
    }
}

/// `measuredd`'s own endpoint object (RFC-0.39-002). The per-image table below
/// has always said `MEASUREDD => 2` as a bare literal; `DIAGNOSTICSD` now holds a
/// `CALL` capability to the same object, so the two must name one thing. Kernel-
/// private on purpose: a `fjell-abi` constant would be an ABI addition.
const MEASUREDD_EP_OBJECT: u32 = 2;

/// **The one classified exception to "every boot capability is lease-bound"** (RFC-0.48-001; `bootstrap-leases` names
/// this function and fails if the list grows without a reason or an entry outlives its need).
///
/// Slot 0 of the two services whose **job is to bind capabilities to leases they create** -- `neg-test` (the
/// negative-test fixture) and `sample-service` (the blocked-IPC fixture) -- **and `sample-service`'s slot 2**. A capability binds **once**
/// (RFC-0.38-004, E-090: a second bind is refused even to the same lease), so a source that boot had already bound could
/// never be bound again, and the dozen lease scenarios (copy a capability, bind the copy, revoke, observe `LeaseRevoked`)
/// would have nothing to copy. Slot 0 names only the fixture's own endpoint; it carries no authority the fixture does not
/// hold in its bound slots. **Slot 2 of `sample-service` is `neg-test`'s endpoint** (RFC-0.57-012 D2): the blocked-call scenario
/// copies *that* one, because the call back has to reach the one program that receives there, and a copy of a bound capability
/// is bound (it is refused, `BadState`, when `sample-service` binds it to the lease it has just made). It is the same kind of
/// capability as slot 0 -- a fixture's source for a copy -- and carries `SEND`, `CALL` and `COPY` on an endpoint that
/// `neg-test` already holds `RECV` on. Three capabilities a boot installs, all in fixtures that production does not
/// depend on; every other grant, including every capability of every service that does real work, is bound.
fn unbound_fixture_slots(image_id: ImageId) -> &'static [usize] {
    match image_id {
        ImageId::NEG_TEST => &[0],
        ImageId::SAMPLE_SERVICE => &[0, 2],
        _ => &[],
    }
}

/// Spawn a task **and give it a boot lease** (RFC-0.48-001).
///
/// The lease is created **first**, before any frame is taken, so a full lease table fails the spawn with
/// `LeaseTableFull` and nothing to undo; if any later step fails the lease is revoked again, so a failed spawn does not
/// leak a slot. It is owned by `spawner` -- the task that asked for this one -- which is what lets the spawner revoke it
/// under 0.46-003's ownership rule with no `LEASE_REVOKE_ANY`. Returns the new task and the lease the caller may revoke.
pub fn spawn(
    image_id: ImageId,
    table: &mut crate::task::tcb::TaskTable,
    sched: &mut crate::task::scheduler::Scheduler,
    kernel_root: crate::mm::frame_alloc::PhysFrame,
    fa: &mut FrameAllocator<'_>,
    spawner: TaskId,
) -> Result<(TaskId, fjell_abi::lease::LeaseId), SysError> {
    // SAFETY: category=kernel-global-mutable single hart; the syscall handler that called us holds no reference to the
    // lease table, and this reference is dropped before `spawn_with_lease` takes its own.
    let boot_lease = unsafe { crate::get_lease_table() }.create_boot(spawner)?;
    match spawn_with_lease(image_id, table, sched, kernel_root, fa, boot_lease) {
        Ok(tid) => Ok((tid, boot_lease)),
        Err(e) => {
            // SAFETY: category=kernel-global-mutable as above; the failed spawn took no reference.
            let _ = unsafe { crate::get_lease_table() }.revoke(boot_lease);
            Err(e)
        }
    }
}

fn spawn_with_lease(
    image_id: ImageId,
    table: &mut crate::task::tcb::TaskTable,
    _sched: &mut crate::task::scheduler::Scheduler, // reserved for M5 enqueue-on-spawn
    kernel_root: crate::mm::frame_alloc::PhysFrame,
    fa: &mut FrameAllocator<'_>,
    boot_lease: fjell_abi::lease::LeaseId,
) -> Result<TaskId, SysError> {
    let bytes = image_bytes(image_id).ok_or(SysError::InvalidCap)?;

    // Find a fresh task slot index.
    let (tid_index, tid_generation) = table.next_free().ok_or(SysError::TaskTableFull)?;
    // RFC-0.49-001 R3: the slot's REAL generation, so the TCB, the frame-owner tags and the inserted id agree even when the
    // slot has been used before.
    let tid = TaskId::new(tid_index, tid_generation);

    // Allocate root page table. `alloc_frame`'s only error is `OutOfMemory`
    // (RFC-0.34-002 D11: unlike `map_page`, it has no second failure kind to
    // discard), so `NoMemory` already says the whole truth here and at every
    // other `alloc_frame` call in this function.
    // RFC-0.51-001 D4: the root is the task's, tagged with its whole id, so `destroy` -- and `rollback_spawn` for a spawn that
    // fails midway -- can free it with the intermediates `AddressSpace::map_page` tags the same way.
    let root_f = fa
        .alloc_frame(FrameOwner::UserPageTable { task: tid })
        .map_err(|_| SysError::NoMemory)?;
    let mut aspace = AddressSpace::new(tid, root_f);
    aspace.clone_kernel_half(kernel_root);

    // Map UART for kernel debug output from trap handler.
    let uart_f = PhysFrame::from_pa(0x1000_0000).unwrap();
    aspace
        .map_page(
            VirtAddr(0x1000_0000),
            uart_f,
            VmPerms::R | VmPerms::W,
            VmRegionKind::Mmio,
            fa,
        )
        .map_err(map_page_err)?;

    // RFC-0.25-001: map the PLIC pages the trap handler touches on every
    // external interrupt (`crate::plic::claim`/`complete`, and `enable` from
    // `sys_irq_bind`). Trap-handling code runs under whichever task's page
    // table happens to be active, same reasoning as the UART mapping above —
    // R|W, no U: only S-mode trap-handling code touches the PLIC directly.
    for &pa in crate::plic::MAPPED_PAGES.iter() {
        if let Ok(f) = PhysFrame::from_pa(pa) {
            aspace
                .map_page(
                    VirtAddr(pa),
                    f,
                    VmPerms::R | VmPerms::W,
                    VmRegionKind::Mmio,
                    fa,
                )
                .map_err(map_page_err)?;
        }
    }

    // RFC-0.33-001 D8: map the reset device's page kernel-only (R|W, no U)
    // into every task's address space. `PlatformReboot`'s handler runs on the
    // *calling* task's page table (same reasoning as the UART and PLIC
    // mappings above), and a store to an unmapped physical address from a
    // syscall handler faults inside the kernel — a hang, exactly the outcome
    // R6's harness exists to tell apart from a real reset.
    {
        use crate::platform::qemu_virt::RESET_DEVICE_PA;
        if let Ok(f) = PhysFrame::from_pa(RESET_DEVICE_PA) {
            aspace
                .map_page(
                    VirtAddr(RESET_DEVICE_PA),
                    f,
                    VmPerms::R | VmPerms::W,
                    VmRegionKind::Mmio,
                    fa,
                )
                .map_err(map_page_err)?;
        }
    }

    // Map all 8 virtio-mmio slots (0x10001000..0x10008000) with R|W (no U).
    // Supervisor-mode trap handlers (sys_mmio_map) can then access them.
    // User-mode drivers call sys_mmio_map to get U+R+W.
    for i in 0..8usize {
        let mmio_pa = 0x1000_1000 + i * 0x1000;
        if let Ok(f) = PhysFrame::from_pa(mmio_pa) {
            let _ = aspace.map_page(
                VirtAddr(mmio_pa),
                f,
                VmPerms::R | VmPerms::W,
                VmRegionKind::Mmio,
                fa,
            );
        }
    }

    // Allocate text frame, copy flat binary.
    if bytes.len() > 4096 {
        let pages = (bytes.len() + 4095) / 4096;
        for i in 0..pages {
            let f = fa
                .alloc_frame(FrameOwner::UserText { task: tid })
                .map_err(|_| SysError::NoMemory)?;
            let start = i * 4096;
            let end = (start + 4096).min(bytes.len());
            // SAFETY: category=raw-pointer-deref frame is exclusively owned; within physical RAM.
            unsafe {
                let dst = core::slice::from_raw_parts_mut(f.pa() as *mut u8, 4096);
                dst.fill(0);
                dst[..(end - start)].copy_from_slice(&bytes[start..end]);
            }
            aspace
                .map_page(
                    VirtAddr(SERVICE_BASE_VA + i * 4096),
                    f,
                    VmPerms::R | VmPerms::X | VmPerms::U,
                    VmRegionKind::UserText,
                    fa,
                )
                .map_err(map_page_err)?;
        }
    } else {
        let f = fa
            .alloc_frame(FrameOwner::UserText { task: tid })
            .map_err(|_| SysError::NoMemory)?;
        // SAFETY: category=raw-pointer-deref frame is exclusively owned; within physical RAM.
        unsafe {
            let dst = core::slice::from_raw_parts_mut(f.pa() as *mut u8, 4096);
            dst.fill(0);
            dst[..bytes.len()].copy_from_slice(bytes);
        }
        aspace
            .map_page(
                VirtAddr(SERVICE_BASE_VA),
                f,
                VmPerms::R | VmPerms::X | VmPerms::U,
                VmRegionKind::UserText,
                fa,
            )
            .map_err(map_page_err)?;
    }

    // Allocate and map all stack pages (64 KiB = 16 pages).
    // The linker script places __stack_bottom = 0x80000, __stack_top = 0x90000.
    // Mapping only the top page caused StorePageFault when stack usage exceeded 4K.
    //
    // RFC-0.34-001 D8: `semantic-stream` gets twice that. A service image
    // cannot write to a static (its whole image is mapped R|X|U), so the
    // stream's per-presentation queues live on its stack — two rings of
    // `fjell_semantic_fanout::RING_BYTES` — beside the envelope-sized
    // buffers and copies it already held (a `SemanticEnvelope` is 4,936
    // bytes). With 16 pages it faulted on its first message, `StorePageFault`
    // below `__stack_bottom`; with 32 the deepest use measured over a full
    // `semantic` run was 74,008 bytes, so 128 KiB leaves about 57 KB spare.
    const STACK_PAGES_DEFAULT: usize = 16;
    const STACK_PAGES_SEMANTIC_STREAM: usize = 32;
    let stack_pages = if image_id == fjell_abi::service::ImageId::SEMANTIC_STREAM {
        STACK_PAGES_SEMANTIC_STREAM
    } else {
        STACK_PAGES_DEFAULT
    };
    let stack_base = SERVICE_STACK_TOP - stack_pages * 4096;
    for pg in 0..stack_pages {
        let sf = fa
            .alloc_frame(FrameOwner::UserStack { task: tid })
            .map_err(|_| SysError::NoMemory)?;
        aspace
            .map_page(
                VirtAddr(stack_base + pg * 4096),
                sf,
                VmPerms::R | VmPerms::W | VmPerms::U,
                VmRegionKind::UserStack,
                fa,
            )
            .map_err(map_page_err)?;
    }

    // Allocate kernel stack.
    let kstack_f = fa
        .alloc_frame(FrameOwner::KernelStack)
        .map_err(|_| SysError::NoMemory)?;

    // Build TCB.
    let mut t = Task::new(tid, PRIORITY_USER, kstack_f.pa() + 4096, SERVICE_STACK_TOP);
    t.satp_root_pfn = root_f.pfn as usize;
    t.trap_frame.sepc = SERVICE_BASE_VA;
    t.trap_frame.gpr[2] = SERVICE_STACK_TOP;
    t.trap_frame.sstatus = 1 << 5; // SPIE, SPP=0 (user mode)
    t.state = TaskState::Created;

    let ins_id = table.insert(t).map_err(|_| SysError::TaskTableFull)?;

    // Install bootstrap capabilities in the new task's CSpace (RFC 016, M7.1).
    // Uses ins_id.index (the actual slot) so the index is always correct.
    {
        use crate::platform::qemu_virt::{MMIO_REGION_COUNT, mmio_region_table};
        use fjell_cap::slot::Capability;
        use fjell_cap::{CapKind, CapRights, CapState, ObjectScope};

        // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
        let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
        if let Some(cs) = ct.cspace_mut(ins_id.index as usize) {
            // RFC-0.51-001: a spawn into a REUSED task slot starts its CSpace at generation 0, so the images' raw slot numbers reach the
            // capabilities granted below. (`destroy` resets the old occupant's CSpace, bumping every slot's generation; without this,
            // every handle the new occupant used was refused `GenerationMismatch` -- see `begin_incarnation`.)
            cs.begin_incarnation();
            // Slot 0: IPC endpoint.
            // Private endpoint assignments (init holds caps to these):
            //   (no shared object: RFC-0.41-002 removed the `_ => 0` default.
            //   An image with no arm below gets no slot-0 endpoint at all.)
            //   1  = storaged (RFC 019)
            //   2  = measuredd (M8)
            //   3  = attestd   (M8)
            //   4  = recoveryd (M8)
            //   9  = uart-rx (RFC-0.25-001 — driver-uart posts received bytes here)
            //   10 = service-manager's readiness endpoint (RFC-0.28-001) —
            //        previously fell to the shared default (0), which
            //        was also auditd's and bootctl's own default and raced
            //        against both; see rfcs/answers/
            //        RFC-0.28-001-readiness-topology-answer.md §3.
            let ep_obj: Option<u32> = match image_id {
                fjell_abi::service::ImageId::STORAGED => Some(1),
                fjell_abi::service::ImageId::MEASUREDD => Some(MEASUREDD_EP_OBJECT),
                fjell_abi::service::ImageId::ATTESTD => Some(fjell_abi::service::ATTESTD_EP_OBJECT),
                fjell_abi::service::ImageId::RECOVERYD => Some(4),
                // RFC 040: cap-broker gets its own dedicated endpoint (5)
                // so policy tests can route to it without ambiguity.
                fjell_abi::service::ImageId::CAP_BROKER => Some(5),
                // RFC 042: dedicated endpoint so the neg-test IPC protocol
                // cannot be stolen by other shared-endpoint receivers.
                fjell_abi::service::ImageId::SAMPLE_SERVICE => Some(6),
                // RFC-v0.23-001: dedicated endpoints for the ABDD live path.
                fjell_abi::service::ImageId::SEMANTIC_STREAM => Some(7),
                fjell_abi::service::ImageId::PROXY_TEXT => Some(8),
                // RFC-0.34-001 D8: each presentation's own endpoint, where the
                // stream's wake arrives (proxy-text's is object 8 above). Never
                // shared (RFC-0.28-001).
                fjell_abi::service::ImageId::PROXY_BRAILLE => {
                    Some(fjell_abi::service::PROXY_BRAILLE_EP_OBJECT)
                }
                fjell_abi::service::ImageId::SVC_PRESENTATION_FAULT => {
                    Some(fjell_abi::service::SVC_PRESENTATION_FAULT_EP_OBJECT)
                }
                fjell_abi::service::ImageId::SVC_PRESENTATION_LIAR => {
                    Some(fjell_abi::service::SVC_PRESENTATION_LIAR_EP_OBJECT)
                }
                // (`DRIVER_UART` is not here: it does not receive. Its send end of the
                // uart-rx endpoint, object 9, is its own grant in slot 0 below -- RFC-0.25-001
                // gave it, RFC-0.57-012 D2/D3 keeps it to `SEND`.)
                // RFC-0.28-001: service-manager's own dedicated, named
                // readiness-receiving endpoint — see
                // `fjell_abi::service::SERVICE_MANAGER_EP_OBJECT`.
                fjell_abi::service::ImageId::SERVICE_MANAGER => {
                    Some(fjell_abi::service::SERVICE_MANAGER_EP_OBJECT)
                }
                // RFC-0.33-001 D8: bootctl's own dedicated endpoint —
                // previously fell to the shared default (0), one of the two
                // extra receivers RFC-0.28-001's own comment already named.
                fjell_abi::service::ImageId::BOOTCTL => Some(fjell_abi::service::BOOTCTL_EP_OBJECT),
                // RFC-0.35-001 R7: verifyd's own dedicated endpoint —
                // previously fell to the same shared default (0), the exact
                // ambiguity RFC-0.28-001 removed for service-manager, auditd
                // and bootctl. Nothing calls it now (RFC-0.57-002 Amendment 4).
                fjell_abi::service::ImageId::VERIFYD => Some(fjell_abi::service::VERIFYD_EP_OBJECT),
                // RFC-0.41-002 R2/R3: the three images that actually receive on their
                // slot 0 -- `netd`'s (dead) event loop, `configd`'s serving loop and
                // `neg-test`'s scratch endpoint -- earn a dedicated object each.
                fjell_abi::service::ImageId::NETD => Some(fjell_abi::service::NETD_EP_OBJECT),
                fjell_abi::service::ImageId::CONFIGD => Some(fjell_abi::service::CONFIGD_EP_OBJECT),
                fjell_abi::service::ImageId::NEG_TEST => {
                    Some(fjell_abi::service::NEG_TEST_OWN_EP_OBJECT)
                }
                // RFC-0.41-002 R3: **no default endpoint.** An image without a
                // dedicated arm gets no capability in slot 0. The default used to be
                // `_ => 0`: twenty images pointed at one object, each with SEND, so
                // any service that ever received on it would have taken a message meant
                // for another. A service that needs an endpoint earns an arm above.
                _ => None,
            };
            // RFC-0.57-012 D3: **a service receives on its own endpoint, and that is the one right
            // it holds there.** (Each used to hold seven, and used one.) The two test programs keep
            // what a test of theirs does with the capability: `neg-test` copies, narrows and
            // inspects it, `sample-service` copies it. `capability-topology` looks for a call that
            // needs each right of each grant and fails for one that has none.
            let ep_rights: CapRights = match image_id {
                // `neg-test` copies, narrows and inspects it, and narrows it to the rights its tests then use (a
                // narrowed capability holds nothing that this one does not: `SEND` and `RECV`). It never calls through it.
                fjell_abi::service::ImageId::NEG_TEST => {
                    CapRights::SEND
                        | CapRights::RECV
                        | CapRights::COPY
                        | CapRights::MINT
                        | CapRights::INSPECT
                }
                // `sample-service` receives on its own endpoint, and copies it for the lease that its blocked-receive test
                // binds (RFC-0.57-012 D3); what it sends and calls goes through slot 2, `neg-test`'s endpoint (D2).
                fjell_abi::service::ImageId::SAMPLE_SERVICE => CapRights::RECV | CapRights::COPY,
                _ => CapRights::RECV,
            };
            if let Some(ep_obj) = ep_obj {
                cs.grant(
                    0,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: ep_obj,
                        rights: ep_rights,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // `driver-uart` sends the bytes it receives to `init`, on the uart-rx endpoint
            // (object 9, which `init` receives on), and does nothing else with it.
            if image_id == fjell_abi::service::ImageId::DRIVER_UART {
                cs.grant(
                    0,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: 9,
                        rights: CapRights::SEND,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot `SERVICE_READY_SEND_SLOT` (RFC-0.28-001): every service,
            // unconditionally, gets a SEND-only capability to
            // service-manager's dedicated readiness endpoint — never slot
            // 0, whose meaning is each service's own identity endpoint and
            // has nothing to do with readiness. This is a fixed slot
            // installed the same way for every image, not a per-image
            // table entry, so a future dedicated endpoint for an unrelated
            // reason cannot silently redirect it again (D2).
            cs.grant(
                fjell_abi::service::SERVICE_READY_SEND_SLOT as usize,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: fjell_abi::service::SERVICE_MANAGER_EP_OBJECT,
                    rights: CapRights::SEND,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    lease: None,
                },
            );
            // Slot `INIT_RELAY_SEND_SLOT` (RFC-0.28-001): service-manager
            // alone gets a SEND-only capability to the dedicated object it
            // relays storaged/measuredd/attestd/recoveryd's readiness to
            // `init` over. Nothing else ever sends or receives on this
            // object.
            if image_id == fjell_abi::service::ImageId::SERVICE_MANAGER {
                cs.grant(
                    fjell_abi::service::INIT_RELAY_SEND_SLOT as usize,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::INIT_RELAY_EP_OBJECT,
                        rights: CapRights::SEND,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot `BOOTCTL_HEALTH_CALL_SLOT` (RFC-0.33-001 D8/D9):
            // service-manager alone gets a capability to `bootctl`'s dedicated endpoint, to deliver
            // `tags::BOOT_HEALTH_OK` / `tags::BOOT_HEALTH_FAILED` -- and since RFC-0.55-003 D5 a **CALL** one, not SEND: the verdict
            // is answered (`BOOT_HEALTH_DECIDED` / `_HELD` / `_REFUSED`) and the answer is read, where the one-way send it replaces had
            // its result thrown away. The one other message this slot carries, `BOOT_SERVICE_RESTARTED`, is a call too, so the
            // capability is `CALL` and nothing more.
            if image_id == fjell_abi::service::ImageId::SERVICE_MANAGER {
                cs.grant(
                    fjell_abi::service::BOOTCTL_HEALTH_CALL_SLOT as usize,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::BOOTCTL_EP_OBJECT,
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slots 31-35: MmioRegion caps.
            // RFC-v0.7.4-003 (closes C-RB-03): MMIO caps now granted ONLY to the driver
            // that owns the specific device, not to all services.
            // Non-driver services must request device authority from cap-broker.
            //
            // Who holds a region (RFC-0.57-012 D3: a program holds what it uses):
            //   - storaged: region 3, to drive virtio-blk.
            //   - driver-virtio-net: region 3, to find its device.
            //   - driver-uart: region 1, UART0's own registers.
            //   - neg-test: regions 0, 2, 3 and 4, for the tests that map, and are refused.
            //   - `devmgr` holds none: it reads the board profile, which is a table in
            //     its own image, and maps nothing. (It used to hold all five.)
            let mmio_table = mmio_region_table();
            // Region index → CSpace slot: slot = 31 + region_idx
            //   region 0 (id=0): CLINT/boot-ROM   → slot 31
            //   region 1 (id=1): UART0             → slot 32
            //   region 2 (id=2): PLIC              → slot 33
            //   region 3 (id=3): virtio-mmio range → slot 34  ← MMIO_REGION_VIRTIO
            //   region 4 (id=4): neg-test-RAM       → slot 35
            //
            // RFC-v0.7.4-003: MMIO caps granted only to services that have
            // documented device access at this architectural phase.
            //
            // STORAGED is here as a transitional exception: it still maps
            // virtio-mmio (region 3) directly to drive virtio-blk.  Full
            // decoupling (storaged → driver-virtio-blk via IPC) is the
            // RFC-v0.7.4-003 follow-on, not done (it was targeted for v0.8.x):
            // driver-virtio-blk is still a stub that maps nothing, so storaged keeps the mapping.
            let mmio_regions_for_service: Option<&[usize]> = match image_id {
                fjell_abi::service::ImageId::STORAGED => {
                    // storaged maps region 3 (virtio-mmio) for virtio-blk I/O.
                    // CSpace slot 34 = 31 + 3 = the slot storaged looks up (MMIO_SLOT).
                    static VQ: &[usize] = &[3];
                    Some(VQ)
                }
                // RFC-0.43-003 R4: `DRIVER_VIRTIO_BLK` is not here. It is a registration stub
                // that exits at once and maps nothing; an image that does nothing holds nothing.
                // `storaged`, above, is the one that maps region 3 for the block device --
                // services drive their devices in this tree.
                //
                // RFC-0.45-001 R3: `DRIVER_VIRTIO_NET` IS here again, the exact inverse of that
                // line for this one image -- because it now maps region 3 and reads two ID
                // registers per transport to find its device (slot 34 = 31 + 3, `MMIO_MAP` only,
                // as the install below grants every MMIO region: no `INSPECT`, no IRQ, no DMA, no
                // endpoint). **The over-grant is named, not hidden:** region 3 is all eight
                // transports, including the block device, the mapping is read-write, and the kernel
                // cannot enforce "reads only"; what bounds it is the driver's source (two
                // `read_volatile`s, each `MMIO-ORDER`-annotated) and that `storaged` and
                // `neg-test` hold the same reach. The per-transport region is its own line.
                fjell_abi::service::ImageId::DRIVER_VIRTIO_NET => {
                    static NET: &[usize] = &[3];
                    Some(NET)
                }
                fjell_abi::service::ImageId::NEG_TEST => {
                    // Integration test harness. Regions 0, 2, 3 and 4: the ones its tests map or
                    // are refused for (region 1, UART0, is the one it does not use -- RFC-0.57-012
                    // D3, found by `capability-topology`). Audited exception.
                    static TESTED: &[usize] = &[0, 2, 3, 4];
                    Some(TESTED)
                }
                fjell_abi::service::ImageId::DRIVER_UART => {
                    // RFC-0.25-001: UART0's own registers (region 1) — slot
                    // 31+1=32, matching `fjell-driver-uart`'s CAP_MMIO constant.
                    static UART0: &[usize] = &[1];
                    Some(UART0)
                }
                _ => None,
            };
            if let Some(regions) = mmio_regions_for_service {
                for &region_idx in regions {
                    if region_idx < MMIO_REGION_COUNT {
                        if let Some(_r) = mmio_table.get(region_idx) {
                            cs.grant(
                                31 + region_idx,
                                Capability {
                                    kind: CapKind::MmioRegion,
                                    object_id: region_idx as u32,
                                    rights: CapRights::MMIO_MAP,
                                    badge: 0,
                                    scope: ObjectScope::Any,
                                    state: CapState::Active,
                                    lease: None,
                                },
                            );
                        }
                    }
                }
            }
            // Slot 1: Interrupt cap — granted to driver-uart only (RFC-0.25-001).
            // object_id = 10 = UART0's IRQ line on QEMU virt (handoff §2, R6).
            // **`IRQ_BIND` and `IRQ_ACK` only** (0.52 small item C): this used to confer `IRQ_UNBIND` too, "authority to call `sys_irq_unbind`" --
            // a syscall that does not exist (`IrqBind`, `IrqWait`, `IrqAck` are all there are), so no check reads the right and the grant
            // conferred nothing. Found when the set of unchecked rights stopped being a hand-kept list and was derived from the tree.
            if image_id == fjell_abi::service::ImageId::DRIVER_UART {
                cs.grant(
                    1,
                    Capability {
                        kind: CapKind::Interrupt,
                        object_id: 10,
                        rights: CapRights(CapRights::IRQ_BIND.0 | CapRights::IRQ_ACK.0),
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 1: AuditDrain cap — granted to auditd and neg-test (RFC 020).
            // Fixed in v0.2.9: was RECV (wrong right), now AUDIT_DRAIN per sys_audit_drain check.
            if image_id == fjell_abi::service::ImageId::AUDITD
                || image_id == fjell_abi::service::ImageId::NEG_TEST
            {
                cs.grant(
                    1,
                    Capability {
                        kind: CapKind::AuditDrain,
                        object_id: 0,
                        rights: CapRights::AUDIT_DRAIN,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot `BOOTCTL_STORAGED_CALL_SLOT`: `storaged`'s endpoint, `CALL` only -- `bootctl` persists the boot-control block through it
            // (RFC-0.55-003 D3, R3). It is **not** the authority to write any sector: `storaged` decides which sectors a sender's image may
            // write, by the kernel-attested image id, and admits `bootctl` to LBA 1 and LBA 33 alone (D1). `CALL` and no more, so `bootctl` can
            // neither receive on `storaged`'s endpoint nor send to it one-way.
            if image_id == fjell_abi::service::ImageId::BOOTCTL {
                cs.grant(
                    fjell_abi::service::BOOTCTL_STORAGED_CALL_SLOT as usize,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: 1,
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 1: Reboot cap — granted to bootctl (and slot 16 of neg-test, below) (RFC-0.33-001 D8).
            // Before this, no `CapKind::Reboot` capability was granted
            // anywhere: `bootctl`'s rollback arm called `sys_reboot` and was
            // refused every time by an empty slot, not by a real decision.
            if image_id == fjell_abi::service::ImageId::BOOTCTL {
                cs.grant(
                    1,
                    Capability {
                        kind: CapKind::Reboot,
                        object_id: 0,
                        rights: CapRights::REBOOT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 3: Clock cap -- granted to storaged only (RFC-0.42-002 R4).
            // storaged is the line's one real consumer: it reads the clock across a
            // poll and reports the elapsed time in its `io incomplete` line (R5). The
            // right is named, not drawn from `ALL_NON_META`/`ALL_DEFINED`: a monotone
            // counter is a timing side channel, and a blanket grant must not confer it.
            if image_id == fjell_abi::service::ImageId::STORAGED {
                cs.grant(
                    3,
                    Capability {
                        kind: CapKind::Clock,
                        object_id: 0,
                        rights: CapRights::CLOCK_READ,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 2: DmaRegion cap — granted to services that perform DMA
            // (storaged, neg-test).  RFC 017 / RFC 052.
            //
            // `DRIVER_VIRTIO_BLK` is deliberately not here (0.43 small item 2, the
            // companion of RFC-0.43-003 R4): it is a registration stub whose body is
            // `sys_exit(0)` -- it allocates and revokes nothing, so a `DmaRegion` it holds
            // is authority it never exercises, and an image that exits at once holds nothing.
            // `storaged` uses its DMA and `neg-test` is the audited exception; both stay.
            // Modernised from the legacy DmaAlloc alias (architect review
            // v0.18 follow-up): sys_dma_alloc accepts both kinds, but
            // sys_dma_revoke requires DmaRegion, so the legacy grant made
            // explicit revocation silently impossible for these services.
            // RFC-0.57-012 D3: `storaged` gets a page and keeps it for as long as it
            // runs, so it holds `DMA_ALLOC`; only `neg-test` takes memory back.
            if image_id == fjell_abi::service::ImageId::STORAGED {
                cs.grant(
                    2,
                    Capability {
                        kind: CapKind::DmaRegion,
                        object_id: 0,
                        rights: CapRights::DMA_ALLOC,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    2,
                    Capability {
                        kind: CapKind::DmaRegion,
                        object_id: 0,
                        rights: CapRights::DMA_ALLOC | CapRights::DMA_REVOKE,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 15: a Clock cap for NEG_TEST with NO RIGHTS AT ALL (0.44 small item C).
            // Same shape as slot 9's deliberately rights-less Interrupt cap: it confers
            // nothing -- `CapRights::NONE` is not `CLOCK_READ`, so it cannot read the clock --
            // and exists so that `sys_clock_now_ns` can be refused for the *right* specifically.
            // Without it the denial test proved refusal for "no capability" and "wrong kind"
            // but not for "the right is what is checked": weakening the required right to
            // `NONE` left it green, and `v1-limitations.md` row 18 publishes a claim about the
            // right (RFC-0.24-001: an instrument claimed sound carries a demonstration of it
            // failing). The kind is correct, so the only thing that can refuse is the right.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    15,
                    Capability {
                        kind: CapKind::Clock,
                        object_id: 0,
                        rights: CapRights::NONE,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 26: a CapInstall cap for NEG_TEST with NO RIGHTS AT ALL (RFC-0.45-002 R8).
            // (Not 20: that is `SERVICE_READY_SEND_SLOT`, installed for every image -- the first
            // version of this grant collided with it and the case read `WrongType`.)
            // The 0.44-item-C shape again (slot 15's rights-less Clock): `CapRights::NONE` is
            // not `CAP_INSTALL`, so this confers **nothing** -- the kernel refuses an install
            // through it -- and exists so the refusal is demonstrably the *right's*. The kind is
            // correct, so the only thing that can refuse `sys_cap_install` here is the missing
            // `CAP_INSTALL`; without it no caller exists that has the kind and lacks the right
            // (the broker alone holds the real one), and weakening the kernel's right check
            // would leave every tier green. It is **not** an install capability and does not
            // reopen who may install: only the broker's slot 10 carries `CAP_INSTALL`.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    26,
                    Capability {
                        kind: CapKind::CapInstall,
                        object_id: 0,
                        rights: CapRights::NONE,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 9: Interrupt cap for NEG_TEST, deliberately WITHOUT
            // IRQ_BIND (RFC-0.25-001 Demonstration 4: a task without the
            // right must be refused, not merely lack the capability kind —
            // IRQ_ACK is granted so the rejection is specifically a
            // MissingRight, not a WrongKind or EmptySlot).
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    9,
                    Capability {
                        kind: CapKind::Interrupt,
                        object_id: 10,
                        rights: CapRights::IRQ_ACK,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 7: endpoint cap to sample-service (object 6) for NEG_TEST — what
            // `neg-test` asks it and sends it (RFC 042's IPC protocol). The answers and the
            // calls back come to `neg-test`'s own endpoint (object 23), through
            // `sample-service`'s slot 2.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    7,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: 6,
                        // RFC-0.57-012 D2/D3: `neg-test` sends to `sample-service` and calls it, and **does not receive on
                        // its endpoint** (it receives on its own, slot 0). Nothing copies, narrows or inspects it.
                        rights: CapRights::SEND | CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 18 (RFC-0.35-001 R7): a CALL-only capability for NEG_TEST to
            // drive bootctl's `BOOT_PROBE_ACTIVE_SLOT_WRITE`. (Slot 19, to
            // `verifyd`, is gone with its `VERIFY`: RFC-0.57-002 Amendment 4.)
            // CALL and nothing else: `sys_ipc_call`/`sys_ipc_call_words`
            // check `CapRights::CALL` alone, and this task has no other
            // business with the endpoint.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    18,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::BOOTCTL_EP_OBJECT,
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // RFC-0.28-001: SAMPLE_SERVICE's old slot-2 patch ("shared-endpoint
            // cap so its SERVICE_READY signal still reaches service-manager")
            // is removed — every service now gets the unconditional
            // `SERVICE_READY_SEND_SLOT` install above, which subsumes it, and
            // which routes to service-manager's own dedicated object instead
            // of the contested shared object 0.
            //
            // Slot 1: LeaseAdmin for SAMPLE_SERVICE (RFC 042 IPC blocked-recv test).
            // sample-service binds a lease to a copied endpoint cap and blocks
            // in ipc_recv to allow the lease-revoked wakeup scenario to be tested.
            if image_id == fjell_abi::service::ImageId::SAMPLE_SERVICE {
                cs.grant(
                    1,
                    Capability {
                        kind: CapKind::LeaseAdmin,
                        object_id: 0,
                        rights: CapRights::LEASE_CREATE
                            | CapRights::LEASE_REVOKE
                            | CapRights::LEASE_BIND,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 2 for SAMPLE_SERVICE (RFC-0.57-012 D2): a capability to **`neg-test`'s own endpoint**
            // (object 23, where `neg-test` receives), with `SEND` and `CALL` for what `sample-service` sends and
            // asks it in the tests, and `COPY` for the copy that it binds to a lease (the blocked-receive and
            // call-back scenarios). Before this, `sample-service` sent to its *own* endpoint (object 6) and
            // `neg-test` received there too: two receivers for one endpoint. Now each side receives on its own.
            if image_id == fjell_abi::service::ImageId::SAMPLE_SERVICE {
                cs.grant(
                    2,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::NEG_TEST_OWN_EP_OBJECT,
                        rights: CapRights::SEND | CapRights::CALL | CapRights::COPY,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 3: cap-broker endpoint cap for NEG_TEST (RFC 042 policy tests).
            // object_id=5 is cap-broker's dedicated endpoint.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    3,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: 5,
                        // RFC-0.57-012 D2/D3: it asks the broker, and does not receive on the broker's endpoint.
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 4: LeaseAdmin cap for NEG_TEST — required by sys_cap_bind_lease
            // so the neg-test service can create and revoke lease-bound caps (RFC 042).
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    4,
                    Capability {
                        kind: CapKind::LeaseAdmin,
                        object_id: 0,
                        rights: CapRights::LEASE_CREATE
                            | CapRights::LEASE_REVOKE
                            | CapRights::LEASE_INSPECT
                            | CapRights::LEASE_BIND
                            // the generic capability operations `neg-test`'s scenarios apply to this slot: it mints narrowed copies of it
                            // (`MINT`) and reads back what it holds (`INSPECT`, which `held_rights` uses).
                            | CapRights::MINT
                            | CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 27: a SECOND LeaseAdmin for NEG_TEST, carrying `LEASE_REVOKE_ANY` (RFC-0.46-003).
            //
            // `sys_lease_revoke` requires the caller to own the lease it revokes; this capability is the
            // one named exception. It exists because the `ipc` tier's two blocked-task scenarios must
            // wake a task that is blocked on its own leased capability -- the owner cannot revoke while
            // blocked, so only a non-owner can. That takes FOUR unbounded `LeaseAdmin` holders
            // (sample-service, neg-test, cap-broker, init: every one `ObjectScope::Any`, so each could
            // revoke any lease) to ONE named test image, and bounds the other three. Slot 4 above stays
            // WITHOUT the right, so the refusal is demonstrable from the same task. A consistency
            // subcheck (`capability-topology`) counts the holders of `LEASE_REVOKE_ANY` and fails on any
            // image but NEG_TEST.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    27,
                    Capability {
                        kind: CapKind::LeaseAdmin,
                        object_id: 0,
                        // Only what revoking needs: NOT `LEASE_CREATE`/`LEASE_BIND`. A fuller grant
                        // here would pool authority with slot 4 and silently defeat
                        // `test_cap_bind_lease_without_authority`, which proves binding is refused
                        // once this task gives up its (single) full `LeaseAdmin` -- the first version
                        // of this grant did exactly that.
                        rights: CapRights(
                            CapRights::LEASE_REVOKE.0 | CapRights::LEASE_REVOKE_ANY.0,
                        ),
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // RFC-0.51-001 D8/D10: `service-manager`'s restart authority -- **the capability set is the manifest.** One `TaskCreate` per
            // entry of `fjell_abi::spawn::RESTARTABLE`, each `scope: Object(image)` with `TASK_CREATE` and nothing else, written out here
            // and not drawn from `ALL_NON_META`; so a compromised `service-manager` can spawn the images it was given a capability for
            // and no other (the funnel refuses the rest: `PermissionDenied`). Plus a `Clock` capability (`CLOCK_READ`, by name) for the
            // cooldown, which is a duration and not a count of scheduler turns.
            if image_id == fjell_abi::service::ImageId::SERVICE_MANAGER {
                for (i, (restartable, _reason)) in fjell_abi::spawn::RESTARTABLE.iter().enumerate()
                {
                    cs.grant(
                        fjell_abi::service::SERVICE_MANAGER_TASK_CREATE_SLOT_BASE as usize + i,
                        Capability {
                            kind: CapKind::TaskCreate,
                            object_id: 0,
                            rights: CapRights::TASK_CREATE,
                            badge: 0,
                            scope: ObjectScope::Object(restartable.0 as u32),
                            state: CapState::Active,
                            lease: None,
                        },
                    );
                }
                cs.grant(
                    fjell_abi::service::SERVICE_MANAGER_CLOCK_SLOT as usize,
                    Capability {
                        kind: CapKind::Clock,
                        object_id: 0,
                        rights: CapRights::CLOCK_READ,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 29: TaskControl for SERVICE_MANAGER (RFC-0.33-001 D9).
            //
            // Never granted before this line — service-manager's own
            // `sys_task_status(SLOT_TASK_CONTROL, ...)` fault check
            // (RFC 058) has called this slot since it shipped, and always
            // got InvalidCap back from an empty slot, on top of
            // `task_handle` always being 0 (this RFC's other finding). Two
            // independent reasons the same branch was unreachable, found
            // only once D9 gave it a real caller: `sys_task_status`
            // returned an error for a task confirmed faulted in the same
            // log, which is what surfaced this. Same shape as NEG_TEST's
            // grant below — unscoped, because service-manager watches
            // tasks it did not spawn itself.
            // **`TASK_KILL` is held here on purpose, and named** (RFC-0.49-001 D1/D2; RFC-0.51-003 wrote the list out): `service-manager`
            // is the destroyer -- it reads a task's verdict with `sys_task_status`, reports it, then destroys the task.
            // `capability-topology` counts this site as a holder; the allowed set is {SERVICE_MANAGER, NEG_TEST}.
            if image_id == fjell_abi::service::ImageId::SERVICE_MANAGER {
                cs.grant(
                    29,
                    Capability {
                        kind: CapKind::TaskControl,
                        object_id: 0,
                        rights: CapRights::TASK_START
                            | CapRights::TASK_STATUS
                            | CapRights::TASK_KILL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot `NEG_TEST_TRIGGER_RECV_SLOT`: RECV on `neg-test`'s own endpoint
            // (RFC-0.33-001 D17, the sixth kernel touch). `init` sends the
            // console-byte trigger for the reset scenario here. RECV only.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    fjell_abi::service::NEG_TEST_TRIGGER_RECV_SLOT as usize,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::NEG_TEST_EP_OBJECT,
                        rights: CapRights::RECV,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slots 19, 23-25 and 52-56 (RFC-0.57-012 criterion 14, E-216): **one witness of each kind that `neg-test` holds and cannot inspect**, each holding
            // `INSPECT` and nothing else. `neg-test` asks `sys_cap_inspect` for the kind of each and compares the number the kernel answers with the number the kind
            // has always had (the list is written out in the test). They confer nothing any other call asks for, so they take nothing from the tests that use the
            // real capabilities of these kinds, and no other image has one.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    19,
                    Capability {
                        kind: CapKind::AuditDrain,
                        object_id: 0,
                        rights: CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    23,
                    Capability {
                        kind: CapKind::DmaRegion,
                        object_id: 0,
                        rights: CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    24,
                    Capability {
                        kind: CapKind::MmioRegion,
                        object_id: 0,
                        rights: CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    25,
                    Capability {
                        kind: CapKind::Clock,
                        object_id: 0,
                        rights: CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    52,
                    Capability {
                        kind: CapKind::CapInstall,
                        object_id: 0,
                        rights: CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    53,
                    Capability {
                        kind: CapKind::TaskCreate,
                        object_id: 0,
                        rights: CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    54,
                    Capability {
                        kind: CapKind::TaskControl,
                        object_id: 0,
                        rights: CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    55,
                    Capability {
                        kind: CapKind::Reboot,
                        object_id: 0,
                        rights: CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    56,
                    Capability {
                        kind: CapKind::Interrupt,
                        object_id: 0,
                        rights: CapRights::INSPECT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slots 48, 49 and 51 (RFC-0.57-012 Part 2, CHECK-013, CHECK-021): **three capabilities for NEG_TEST that confer nothing** -- an `MmioRegion`, a
            // `DmaRegion` and an `AuditDrain`, each with `CapRights::NONE`. The 0.44-item-C shape again (slot 15's rights-less `Clock`, slot 26's rights-less
            // `CapInstall`): the kind is right and the right is absent, so the only thing that can refuse `sys_mmio_map`, `sys_dma_alloc`, `sys_dma_revoke`,
            // `sys_audit_drain` or `sys_audit_wait` through one is the kernel's **rights** check. Without them the tests that said *RIGHTS_CHECK* used an
            // `Endpoint`, and showed the **kind** check; weakening a right to `NONE` left every tier green. Slot 50 stays empty (`SLOT_NEVER_GRANTED`).
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    48,
                    Capability {
                        kind: CapKind::MmioRegion,
                        object_id: 0,
                        rights: CapRights::NONE,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    49,
                    Capability {
                        kind: CapKind::DmaRegion,
                        object_id: 0,
                        rights: CapRights::NONE,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    51,
                    Capability {
                        kind: CapKind::AuditDrain,
                        object_id: 0,
                        rights: CapRights::NONE,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slots 44-47: four fixture capabilities for NEG_TEST's E-129 scenario (`test_recv_refuses_a_non_endpoint_capability`): one each of
            // `LeaseAdmin`, `TaskCreate`, `TaskControl` and `Reboot`, granted **`RECV` and nothing else**. The scenario asserts that a receive on
            // a non-`Endpoint` capability is refused `WrongType` -- the *kind* check -- and it can only show that if the right check passes first.
            // It used the real management capabilities for that, which carried `RECV` only because their grants were `ALL_NON_META`; now that a
            // grant names what it confers they carry none, and the right check would refuse before the kind check was ever reached. Fixtures,
            // for `neg-test` only (the audited exception), conferring nothing any syscall but the receive under test asks for.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    44,
                    Capability {
                        kind: CapKind::LeaseAdmin,
                        object_id: 0,
                        rights: CapRights::RECV,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    45,
                    Capability {
                        kind: CapKind::TaskCreate,
                        object_id: 0,
                        rights: CapRights::RECV,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    46,
                    Capability {
                        kind: CapKind::TaskControl,
                        object_id: 0,
                        rights: CapRights::RECV,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    47,
                    Capability {
                        kind: CapKind::Reboot,
                        object_id: 0,
                        rights: CapRights::RECV,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 16: Reboot for NEG_TEST (RFC-0.33-001 D15, the fifth kernel
            // touch the second mid-line ruling approved and nothing else).
            // The reset mechanism -- dispatch arm, capability check, MMIO
            // write -- has exactly one other holder, `bootctl`, and no
            // decision in this deployment can reach it (one image, no slot
            // switching), so without this it would ship unexercised. neg-test
            // is already an intentional test target in the shipped image; the
            // precedent is the disclosure in v1-limitations.md, not the
            // capability. Granted the same way its TaskControl grant below is.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    16,
                    Capability {
                        kind: CapKind::Reboot,
                        object_id: 0,
                        rights: CapRights::REBOOT | CapRights::MINT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slots 5-6: TaskCreate + TaskControl for NEG_TEST (RFC 042 SVC tests).
            // Allows neg-test to spawn and monitor the svc-timeout/svc-fault services.
            if image_id == fjell_abi::service::ImageId::NEG_TEST {
                cs.grant(
                    5,
                    Capability {
                        kind: CapKind::TaskCreate,
                        object_id: 0,
                        rights: CapRights::TASK_CREATE,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                // `TASK_KILL` is held here by name, so the suite can show the kill right at work
                // (RFC-0.49-001 D2): the second of the two allowed holders, a fixture, counted by `capability-topology`.
                cs.grant(
                    6,
                    Capability {
                        kind: CapKind::TaskControl,
                        object_id: 0,
                        rights: CapRights::TASK_START
                            | CapRights::TASK_STATUS
                            | CapRights::TASK_KILL
                            | CapRights::MINT,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slot 3: semantic-stream endpoint cap (object 7) for SAMPLE_SERVICE
            // (RFC-v0.23-001) — lets the SDK reference service emit an intent
            // node over IPC, demonstrating the authoring pattern.
            if image_id == fjell_abi::service::ImageId::SAMPLE_SERVICE {
                cs.grant(
                    3,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: 7,
                        // RFC-0.57-012 D3: it asks the stream and nothing more.
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slots 1-3 for SEMANTIC_STREAM (RFC-0.34-001 D8): the SEND
            // capabilities it wakes presentations through — and nothing else
            // toward them. The stream never calls a presentation and never
            // sends one data; it answers their `NEXT` by reply, which needs no
            // capability of its own. Before this line, slot 1 was a full
            // capability to proxy-text's endpoint (object 8), used for a
            // blocking forward that could stall every publisher (E-058).
            //   1 = proxy-text's endpoint (object 8)
            //   2 = proxy-braille's endpoint (object 13)
            //   3 = svc-presentation-fault's endpoint (object 15; RFC-0.34-001
            //       D11 — nothing is queued for it unless it starts)
            if image_id == fjell_abi::service::ImageId::SEMANTIC_STREAM {
                for (slot, object_id) in [
                    (1, 8),
                    (2, fjell_abi::service::PROXY_BRAILLE_EP_OBJECT),
                    (3, fjell_abi::service::SVC_PRESENTATION_FAULT_EP_OBJECT),
                ] {
                    cs.grant(
                        slot,
                        Capability {
                            kind: CapKind::Endpoint,
                            object_id,
                            rights: CapRights::SEND,
                            badge: 0,
                            scope: ObjectScope::Any,
                            state: CapState::Active,
                            lease: None,
                        },
                    );
                }
            }
            // Slot 1 for PROXY_BRAILLE (RFC-0.34-001 D8): a CALL capability to
            // the stream (object 7), which it asks. `proxy-text` holds the same
            // one at slot 1 below, for its return leg and now also its asks.
            // RFC-0.34-004 D5/R6: `SVC_PRESENTATION_LIAR` holds the same, and
            // **nothing else** — the one capability a real presentation needs
            // to call DISPATCH_ACTION at all, deliberately with no dispatch
            // rights behind it, so its claim has nothing honest to match.
            if image_id == fjell_abi::service::ImageId::PROXY_BRAILLE
                || image_id == fjell_abi::service::ImageId::SVC_PRESENTATION_FAULT
                || image_id == fjell_abi::service::ImageId::SVC_PRESENTATION_LIAR
            {
                cs.grant(
                    1,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: 7,
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
            // Slots 1-2 for PROXY_TEXT (RFC-v0.23-001):
            //   1 = semantic-stream endpoint cap (object 7), for the
            //       capability-checked ActionRequest return leg.
            //   2 = `CapRights::PROXY_TEXT_DEMO` (SEND | REPLY | INSPECT only
            //       — no MMIO_MAP, no DMA_*, no TASK_*) that proxy-text
            //       introspects via sys_cap_inspect to obtain its OWN
            //       kernel-verified rights, rather than self-asserting a
            //       bitmask. INSPECT must be included on *this* capability
            //       itself, not just held generally — RFC 049's
            //       sys_cap_inspect checks `cap.rights.contains(INSPECT)` on
            //       the exact capability being inspected
            //       (crates/fjell-kernel/src/cap/syscall.rs), confirmed live:
            //       omitting it here made every sys_cap_inspect call fail
            //       with PermissionDenied, silently defaulting
            //       `granted_rights` to 0 and denying every action
            //       regardless of its required right. This is what makes
            //       the accept/refuse demonstration real: an action whose
            //       required right is a subset of slot 2's rights is
            //       accepted; one that is not, is refused. The object_id is
            //       unused (this capability is never sent through) and is
            //       set to 0.
            //       RFC-0.34-004 §A: `semantic-stream`'s `DISPATCH_ACTION`
            //       policy reads this same constant for this presentation's
            //       row, rather than trusting a word the presentation sends
            //       — this install is what it must agree with, by
            //       construction, not by two people remembering to keep two
            //       numbers in sync.
            if image_id == fjell_abi::service::ImageId::PROXY_TEXT {
                cs.grant(
                    1,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: 7,
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    2,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: 0,
                        rights: CapRights::PROXY_TEXT_DEMO,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
        }
    }

    // RFC 056 / RFC-0.45-002 R2 (closes the right half of E-123): the install authority and
    // the lease authority for CAP_BROKER, and for nobody else.
    //
    // Slot 10 -- `CapInstall`, carrying `CAP_INSTALL` **by name** plus the *envelope* of
    // rights an install may confer. `CAP_INSTALL` is in neither `ALL_NON_META` nor an
    // aggregate (the `LEASE_BIND` / `CLOCK_READ` precedent), so the earlier grant of
    // `ALL_NON_META` conferred a capability that `sys_cap_install` could only ever refuse:
    // no capability in the tree carried the right the arm requires. `init` no longer holds
    // a `CapInstall` at all (`main.rs`): nothing used it and its "revoked after bootstrap"
    // comment described a revocation that never happened.
    //
    // Slot 11 -- `LeaseAdmin` with `LEASE_CREATE | LEASE_REVOKE`. NOT `LEASE_BIND`: the
    // kernel does the binding inside the install, so the broker never needs to bind a
    // lease to a capability itself. This is what `BROKER-004` rests on -- every capability
    // the broker installs is bound to a lease the broker created and owns, so revoking the
    // lease kills the capability. (The broker's `sys_lease_revoke(11, ..)` has always
    // named this slot; until now it was empty.)
    {
        use fjell_cap::slot::Capability;
        use fjell_cap::{CapKind, CapRights, CapState, ObjectScope};
        if image_id == fjell_abi::service::ImageId::CAP_BROKER {
            // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
            let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
            if let Some(cs) = ct.cspace_mut(ins_id.index as usize) {
                cs.grant(
                    10,
                    Capability {
                        kind: CapKind::CapInstall,
                        object_id: 0,
                        rights: CapRights(
                            CapRights::CAP_INSTALL.0 | fjell_cap::install::ENDPOINT_ENVELOPE.0,
                        ),
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                cs.grant(
                    11,
                    Capability {
                        kind: CapKind::LeaseAdmin,
                        object_id: 0,
                        rights: CapRights(CapRights::LEASE_CREATE.0 | CapRights::LEASE_REVOKE.0),
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                // RFC-0.46-002: the broker HOLDS what it delegates. `sys_cap_install` derives the object,
                // kind and rights-ceiling from a capability the installer names in its own CSpace, so
                // one `Endpoint` capability per brokered endpoint is installed here, at the slot and
                // with the rights `BROKERED_ENDPOINTS` states -- the one table both this grant and the
                // broker's policy read, so neither can spell the pair by hand. HOLDING IS AUTHORITY:
                // the broker can send to object 23 (it could not before). The table says so.
                for e in fjell_abi::service::BROKERED_ENDPOINTS {
                    cs.grant(
                        e.broker_slot as usize,
                        Capability {
                            kind: CapKind::Endpoint,
                            object_id: e.object,
                            rights: CapRights(e.rights),
                            badge: 0,
                            scope: ObjectScope::Any,
                            state: CapState::Active,
                            lease: None,
                        },
                    );
                }
            }
        }
    }

    // RFC-0.37-001 R4 (closes E-078, R2 closes E-083): the conversation
    // RFC-v0.8-005 specifies, made real within one node. `fleetd` (slot 1,
    // its own declared name for this peer, `CAP_DIAGNOSTICSD_EP`) **calls**
    // `diagnosticsd` and gets its answer as the result of the call: `CALL`
    // and nothing else. `diagnosticsd` (slot 1, `CAP_TOOLS_EP`) **receives**
    // there and answers with a reply: `RECV` and nothing else. One receiver
    // for the endpoint (RFC-0.57-012 D2: before, both held `SEND | RECV` and
    // each received what the other sent).
    {
        use fjell_cap::slot::Capability;
        use fjell_cap::{CapKind, CapRights, CapState, ObjectScope};
        if image_id == fjell_abi::service::ImageId::FLEETD {
            // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
            let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
            if let Some(cs) = ct.cspace_mut(ins_id.index as usize) {
                cs.grant(
                    1,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::DIAGNOSTICSD_TOOLS_EP_OBJECT,
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                // RFC-0.37-001 R3: `fleetd`'s own trigger-receive slot,
                // where `init` sends the console-byte trigger. RECV only —
                // mirrors `NEG_TEST_TRIGGER_RECV_SLOT`. Not declared as a
                // named `CapHandle` constant in `fleetd`'s own source (see
                // `fjell_abi::service::FLEETD_TRIGGER_RECV_SLOT`'s own doc).
                cs.grant(
                    fjell_abi::service::FLEETD_TRIGGER_RECV_SLOT as usize,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::FLEETD_TRIGGER_EP_OBJECT,
                        rights: CapRights::RECV,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
        }
        if image_id == fjell_abi::service::ImageId::DIAGNOSTICSD {
            // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
            let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
            if let Some(cs) = ct.cspace_mut(ins_id.index as usize) {
                cs.grant(
                    1,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::DIAGNOSTICSD_TOOLS_EP_OBJECT,
                        rights: CapRights::RECV,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                // RFC-0.39-002 R2: slot 4, `CAP_MEASUREDD_EP`. `CALL` and nothing
                // else: the head query is a call (a `SEND` capability would not
                // serve it).
                //
                // **What this capability does NOT do is stop `diagnosticsd` sending
                // an append.** `CALL` is a right to send a request to the endpoint,
                // not to a particular operation. What keeps this service from
                // writing the chain is `measuredd`'s own refusal of any appender it
                // cannot attest (RFC-0.39-001: `DIAGNOSTICSD` has no
                // `MeasurementSource`, and `APPEND_IMAGE_SET` is `init`-only). That
                // is why 0.39-001 had to land before this line.
                cs.grant(
                    4,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: MEASUREDD_EP_OBJECT,
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
                // RFC-0.44-001 R2: slot 5, `CAP_ATTESTD_EP`. `CALL` and nothing else: the
                // digest query is a call (`attestd` answers with `sys_ipc_reply`, which
                // needs the reply edge only an `IpcCall` creates). One caller, named --
                // `diagnosticsd`, the bundle's builder -- and no other image is given
                // this: `init` already holds its own (kernel `main.rs`, slot 4).
                //
                // **What this capability does NOT do is stop `diagnosticsd` sending
                // `GENERATE`.** `CALL` is a right to send a request to the endpoint, not
                // to one operation, exactly as with slot 4 above. The worst a caller
                // can do is ask `attestd` to produce another record (it takes no words
                // and appends to nothing); `attestd` never writes the chain and never
                // signs anything it did not build itself. Slot 5 was chosen because
                // nothing installs it for this image (0 and 3 are retired, 1/2/4 are
                // in use; `capability-topology` reads the install against the
                // declaration).
                cs.grant(
                    5,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::ATTESTD_EP_OBJECT,
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
        }
    }

    // RFC-0.40-001 R4: `attestd` reads the measurement chain, to put the real head
    // in the record it signs, through a `CALL`-only capability to `measuredd`'s
    // endpoint (slot 4, its `CAP_MEASUREDD_EP`). `CALL` and nothing else.
    //
    // **This capability cannot tell a read from an append** -- it is a right to send
    // a request to the endpoint, not to one operation. What keeps `attestd` from
    // writing the chain is `measuredd`'s refusal of senders it has no source for
    // (RFC-0.39-001), and `ATTESTD` was one it mapped to `Attestd`. R5 of this line
    // removes that mapping in the same change as this install: grant the read,
    // refuse the append.
    if image_id == fjell_abi::service::ImageId::ATTESTD {
        use fjell_cap::slot::Capability;
        use fjell_cap::{CapKind, CapRights, CapState, ObjectScope};
        // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
        let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
        if let Some(cs) = ct.cspace_mut(ins_id.index as usize) {
            cs.grant(
                4,
                Capability {
                    kind: CapKind::Endpoint,
                    object_id: MEASUREDD_EP_OBJECT,
                    rights: CapRights::CALL,
                    badge: 0,
                    scope: ObjectScope::Any,
                    state: CapState::Active,
                    lease: None,
                },
            );
        }
    }

    // RFC-0.35-001 R5 (closes E-072, E-070): the update path's metadata
    // channel. `secure-transportd` (slot 2, its own declared name for this
    // peer) **receives** there and answers with a reply: `RECV`. `upgraded`
    // (slot 6) **calls** it and gets its answer as the result of the call:
    // `CALL`. One receiver for the endpoint (RFC-0.57-012 D2: both used to
    // hold `SEND | RECV`). Nothing else is installed for either service: the other nine slots E-072
    // named are RFC-0.35-002's decision, not this line's (least privilege —
    // installing authority a component does not exercise yet is the
    // violation this project exists to refuse).
    {
        use fjell_cap::slot::Capability;
        use fjell_cap::{CapKind, CapRights, CapState, ObjectScope};
        if image_id == fjell_abi::service::ImageId::SECURE_TRANSPORTD {
            // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
            let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
            if let Some(cs) = ct.cspace_mut(ins_id.index as usize) {
                cs.grant(
                    2,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::UPDATE_CHANNEL_EP_OBJECT,
                        rights: CapRights::RECV,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
        }
        if image_id == fjell_abi::service::ImageId::UPGRADED {
            // SAFETY: category=kernel-global-mutable single-hart; no concurrent access.
            let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
            if let Some(cs) = ct.cspace_mut(ins_id.index as usize) {
                cs.grant(
                    6,
                    Capability {
                        kind: CapKind::Endpoint,
                        object_id: fjell_abi::service::UPDATE_CHANNEL_EP_OBJECT,
                        rights: CapRights::CALL,
                        badge: 0,
                        scope: ObjectScope::Any,
                        state: CapState::Active,
                        lease: None,
                    },
                );
            }
        }
    }

    // RFC-0.48-001 R1: **every capability this task was granted is bound to its boot lease**, in one pass over the CSpace
    // after the grants above. No `lease: None` literal is edited and a grant added tomorrow cannot forget the bind -- the
    // `bootstrap-leases` subcheck fails on a bootstrap literal that is not in this path or classified. The binding is
    // stamped with the lease's current epoch, so revoking the lease kills them all at once, for every use that goes through
    // the funnel (revoking the lease does not take back an MMIO mapping already obtained: that is the holder's own `MmioUnmap`, or its death).
    {
        // SAFETY: category=kernel-global-mutable single hart; the capability table and the lease table are distinct
        // statics, each borrowed once in this block and neither retained past it.
        let (_, _, ct, _) = unsafe { crate::get_kernel_state() };
        // SAFETY: category=kernel-global-mutable as above.
        let lt = unsafe { crate::get_lease_table() };
        // RFC-0.49-001 R2: **a grant that was refused fails the spawn.** The grant sites used to discard `install_raw`'s
        // `Err`; on a reused CSpace that refusal is the whole story (the slot still holds the previous occupant's
        // capability), so it is checked here, once, after the last grant, and the half-built task is rolled back.
        if let Some(cs) = ct.cspace_mut(ins_id.index as usize) {
            if let Err(e) = cs.finish_grants() {
                crate::kprintln!(
                    "spawn: image {} -- boot grants not clean: {:?}; the spawn is rolled back",
                    image_id.0,
                    e
                );
                crate::task::destroy::rollback_spawn(ins_id);
                return Err(SysError::InternalError);
            }
        }
        let epoch = match lt.active_epoch(boot_lease) {
            Ok(e) => e,
            Err(e) => {
                crate::task::destroy::rollback_spawn(ins_id);
                return Err(e);
            }
        };
        if let Some(cs) = ct.cspace_mut(ins_id.index as usize) {
            let unbound = unbound_fixture_slots(image_id);
            for (i, slot) in cs.slots_mut().iter_mut().enumerate() {
                if unbound.contains(&i) {
                    continue;
                }
                if slot.state == fjell_cap::slot::CapSlotState::Active {
                    if let Some(cap) = slot.cap.as_mut() {
                        if cap.lease.is_none() {
                            cap.lease = Some(fjell_cap::slot::LeaseBinding {
                                lease_id: boot_lease,
                                epoch_at_issue: epoch,
                            });
                        }
                    }
                }
            }
        }
    }

    // RFC 055: store the image_id in the TCB for kernel-attested IPC identity.
    if let Some(task) = table.get_mut(ins_id) {
        task.image_id = image_id;
        task.boot_lease = Some(boot_lease);
    }

    Ok(ins_id)
}
