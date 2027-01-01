# Design Rules: Kernel

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

How the kernel works is explained in [Memory Model](../internals/memory-model.md), [Task Model](../internals/task-model.md) and
[Trap and Syscall](../internals/trap-syscall.md).

## Physical memory

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| MM-PHY-001 | Every frame is free, or has exactly one owner | **Held** | `the_owner_map_names_who_holds_a_frame` |
| MM-PHY-002 | The kernel image is never freed | **Unchecked** | It is reserved at boot and no caller frees it. `free_frame` would |
| MM-PHY-003 | The device tree is not overwritten once the page tables exist | **Unchecked** | It is reserved at boot. If the reservation fails, the boot says so and goes on |
| MM-PHY-004 | A device address is never handed out as a frame | **Held** | `FrameAllocator` is made with the range of RAM, and can name no other frame |
| MM-PHY-005 | Only a frame that is in use can be freed | **Held** | `double_free_is_detected` |
| MM-PHY-006 | No frame from the start of RAM to the top of the kernel stack is ever free (RFC-0.39-003) | **Held** | The boot checks it and stops; `e097_the_whole_stack_reserved_leaves_nothing_free_inside_it` |
| MM-PHY-007 | A DMA frame is freed only if the allocator records it as DMA memory of the task that releases it (RFC-0.39-003) | **Held** | `a_dma_frame_is_not_labelled_a_stack` |
| MM-PHY-008 | After a DMA region is revoked, its task has no mapping of it. The order is: check the mapping, unmap, flush, zero, read back, free. If a step cannot be verified, nothing is freed (RFC-0.39-004) | **Held** | `unmap_dma_region_verified`; `NEG:DMA:REVOKED_VA_READ_ATTEMPTED` |
| MM-PHY-009 | When a task is destroyed, the memory of its page tables is freed too. Each of these frames carries the whole id of its task (RFC-0.51-001) | **Held** | `a_fully_tagged_tree_has_nothing_retained`; three test tiers require `0 page-table frame(s) retained` |
| MM-PHY-010 | Reserving a range of memory is all or nothing (RFC-0.41-004) | **Held** | `a_failed_reservation_leaves_the_allocator_bit_for_bit_untouched` |

## Virtual memory

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| MM-VM-001 | No kernel page can be reached from user mode | **Partly held** | The pages are mapped without the right for user mode. `svc-fault` is started at the entry of one attempt each, and `neg-test` sees it end `Faulted` (`NEG:MEMORY:KERNEL_READ_FAULTS`, `KERNEL_WRITE_FAULTS`, `KERNEL_JUMP_FAULTS`); the `svc` tier requires the kernel's own line for each address, in order (T26). **What cannot be shown:** a kernel whose map lets a program read its memory does not boot to the tier, so no run shows the read attempt failing for its own reason, and the write and the jump were not shown failing either |
| MM-VM-002 | The kernel's shared mapping is the same in every address space | **Held** | `clone_kernel_half` copies one root entry |
| MM-VM-003 | User code is not writable | **Held** | `svc-fault` writes its own code (mapped to be read and run): `NEG:MEMORY:OWN_CODE_WRITE_FAULTS` and the kernel's store-fault line for that address, required by the `svc` tier; a mutant that mapped the code writable made the tier fail. The mapper would still accept a page that is writable and executable (row 46) |
| MM-VM-004 | A guard page stays unmapped | **Held** | `svc-fault` reads the page below its stack: `NEG:MEMORY:BELOW_STACK_FAULTS` and the kernel's fault line for that address, required by the `svc` tier; a mutant that mapped it made the tier fail |
| MM-VM-005 | Mapping a page never replaces another mapping silently | **Held** | `map_page` returns `AlreadyMapped` |
| MM-VM-006 | Unmapping a page that is not mapped is an error | **Held** | `unmap_page` returns `NotMapped` |
| MM-VM-007 | A change of address space is followed by `sfence.vma` | **Held** | `enable_sv39` is the only code that changes it, and does both |
| MM-VM-008 | No task can use up the table of device mappings for the others (RFC-0.51-002) | **Held** | `a_holder_at_its_share_is_refused_while_entries_remain_and_another_owner_still_maps`; `NEG:MMIO:PEER_COMPLETED_WHILE_OWNER_AT_QUOTA` |
| MM-VM-009 | A task cannot reach device memory that it gave back. Device memory is never handed out as ordinary memory, and the mappings of a task that ended are taken back (RFC-0.49-002) | **Held** | `a_dead_tasks_entries_are_released_and_only_its_own`; `NEG:MMIO:UNMAPPED_VA_READ_ATTEMPTED` |
| MM-VM-010 | The kernel writes to an address that a program gives only when each page is in that program's own table, with the right for user mode and the right to write (RFC 039) | **Held** | `copy_to_user_bytes` looks at both, through the one function `writable_frame` in `mm/user_copy.rs`, and `look_to_user` makes the same look without writing. **The registers of the devices are in every table without the right for user mode, and only this keeps a program from having the kernel write to them.** The `user-copy` tier gives `audit_drain` four wrong buffers: a page that is not there, a page of the program's own code, the registers of the serial port, and a buffer that ends in a page that is not there. **Without the right for user mode asked for, the tier fails** (`DEVICE_REGISTERS_REJECTED` and `PARTIAL_RANGE_REJECTED` missing, and the kernel traps with `scause=0x7` as it writes into the serial port); with a look at the first page only, `PARTIAL_RANGE_REJECTED` alone fails (RFC-0.57-012 D9, **E-213**) |
| MM-VM-011 | A mapping of several pages is made whole, or not at all. A size that runs over the largest number is refused (RFC-v0.7.4-002) | **Partly held** | `mmio_map` maps through `map_all_or_none`, and a host test (`fjell-frame-alloc`) makes each page of five fail in turn and requires that exactly the pages before it are taken back. **No program can make a page fail** (it takes the frame allocator running out while a table grows), so no tier does; the size that runs over is not tried from a program |
| MM-VM-012 | No page can be both written and executed, whether it belongs to the kernel, to a program or to a device (RFC 009, RFC 018, RFC 035) | **Unchecked** | The kernel's code, its constants and the rest are mapped apart, and the image of a program is not writable. The mapper would accept such a page (row 46), and no test looks for one |
| MM-VM-013 | A program maps a device by a capability for its region and a place inside it, and never by a physical address. Ordinary memory is never given out in this way (RFC 005, RFC 035) | **Held** | `NEG:MMIO:BOUNDS_REJECTED`, `NEG:MMIO:RAM_GUARD_REJECTS` |

## DMA

From RFC 036. A device writes to memory without asking the page table.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| DMA-001 | DMA memory is zeroed before it is used again | **Held** | `free_dma_frame` zeroes it and reads it back; `NEG:DMA:ZEROIZE_ON_EXIT` |
| DMA-002 | A region whose device may still be running is kept out of use until the device has stopped or been reset, for a limited time | **Not held** | The region is freed at once. A request still in flight writes into memory that may belong to another task (row 53, **E-201**) |
| DMA-003 | Revoking never waits for a device | **Unchecked** | Nothing in the path asks one |
| DMA-004 | When a task ends, all its DMA memory is released | **Held** | `release_task`, on exit, fault and kill |
| DMA-005 | A DMA region is one page at most. What a device needs in one piece is never pieced together without a word (RFC 036) | **Held** | `neg-test` asks for two pages, for no byte, and for a size that wraps when rounded, each `InvalidArg`; fills the table until `NoMemory`, then revokes all and allocates again (`NEG:DMA:ALLOC_LIMITS_REFUSED`, in the `dma` tier, with the kernel's line that the refused page was unmapped and freed). The rounding is `round_up_to_page`, which a host test holds at the largest sizes |

## Tasks

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| TASK-001 | A task id's index is inside the task table | **Held** | `insert_assigns_the_slots_real_id_and_the_task_carries_it` |
| TASK-002 | An id whose generation is old names no task | **Held** | `a_stale_id_names_nothing_after_the_slot_is_reused`; `NEG:TASK:STALE_KILL_REFUSED_AFTER_REUSE`. The number starts again after 65,536 tasks in one place, within one boot. A lease's place is retired before that happens, a task's is not |
| TASK-003 | At most one task is running | **Unchecked** | One processor, and one current id |
| TASK-004 | Only a runnable task is in the ready queue | **Unchecked** | Each caller sets the state before it queues the task |
| TASK-005 | A task that has faulted or exited never runs again | **Held** | It is never queued, and the scheduler refuses it. `schedule_next` has one way out, with a task that it has just marked as running, and waits in a loop for an interrupt that is pending and enabled; `wfi` returning early does no harm (E-204; `interrupt_wait::awaited` has host tests). **What would notice the old way back: the tiers reach the wait, and the logs are read.** `svc-timeout` ends when its probe has an answer (it yielded for ever, and was the one task that was always ready, so no tier reached the wait; the review of RFC-0.57-012 found that it was not `service-manager`). The kernel says once, at its first wait, *nothing is ready to run; waiting for an interrupt*; the tier `uart-rx-idle` types its byte after that line and asks that the driver receives it; and `auditd: audit wait error` and `auditd: drain error` are in `FORBIDDEN_EVERYWHERE`. With `wfi` replaced by an instruction that does nothing, the old `dispatch.rs` fails `uart-rx`, `ipc`, `task-lifecycle` and `uart-rx-idle` on that line (35,048 to 1,447,449 `auditd: audit wait error` lines in one tier), and the new one passes all four. **The limit:** with the real `wfi` the old code passes them too, (measured: 4 of 4 tiers pass); the tiers see the fault when the wait returns at once, which is what `nop` does. That case is the one the rule is about, and the host tests of `interrupt_wait::awaited` hold the other half |
| TASK-006 | A task has exactly one address space | **Held** | One field holds it, `satp_root_pfn` |
| TASK-007 | A task's program counter is inside the user range | **Unchecked** | See TRAP-005 |
| TASK-008 | Ending another task needs the right to do so. Nobody ends itself that way, and nobody ends the idle task (RFC-0.49-001) | **Held** | `without_task_kill_the_capability_is_refused_before_any_target_is_looked_at`, `the_idle_task_may_never_be_killed`; `NEG:TASK:KILL_WITHOUT_TASK_KILL_RIGHT_REFUSED` |
| TASK-009 | A task that was destroyed leaves nothing for the next one in its place (RFC-0.49-001) | **Held** | `a_reused_slot_starts_with_an_empty_share_and_is_not_charged_for_its_predecessor`; `NEG:TASK:NEW_OCCUPANT_INTACT_AFTER_STALE_KILL` |
| TASK-010 | A task starts only the images that its capability names, and only so many at a time (RFC-0.51-001) | **Held** | `a_task_create_capability_is_scoped_by_image_and_any_satisfies_every_image`; the `capability-topology` check. `init` and the test program may start any image, up to the size of the task table |

## Scheduler

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| SCHED-001 | A task is never in the ready queue twice | **Held** | `a_task_enqueued_twice_is_queued_once` |
| SCHED-002 | The running task is not in the ready queue | **Held** | `tick_requeues_the_current_task_at_its_priority_and_returns_the_next` |
| SCHED-003 | A task that has faulted or exited is not in the ready queue | **Held** | `yield_exit_fault_and_suspend_clear_current_and_pop_nothing` |
| SCHED-004 | The next task chosen is a runnable one, or idle | **Held** | `choose_next_falls_to_idle_when_nothing_is_ready` |
| SCHED-005 | The idle task never ends | **Held** | `choose_next_with_no_idle_task_panics_with_the_invariants_name`; `NEG:TASK:KILL_IDLE_REFUSED` |
| SCHED-006 | A task that does not give the processor back is stopped at the end of its time slice, and repeated cases are recorded (RFC 037) | **Not held** | The timer interrupt is off. **One task that never yields stops the whole node** (row 52, **E-200**) |

## Traps

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| TRAP-001 | After a system call the task continues at the next instruction | **Held** | `handle_syscall`; every boot depends on it |
| TRAP-002 | An unknown system call never stops the kernel | **Held** | It returns `UnknownSyscall` and is recorded |
| TRAP-003 | A page fault in user mode ends the task and nothing else | **Held** | `NEG:SVC:FAULT_DETECTED` |
| TRAP-004 | A page fault in the kernel may stop the kernel | **Held** | `handle_unhandled` panics |
| TRAP-005 | The user program counter is checked before every return to user mode | **Not held** | No code checks it. An address outside the range faults in user mode, so the effect is contained |
| TRAP-006 | The saved status says *user mode* before every return to user mode | **Unchecked** | It is set when a task is created, and by the hardware at each trap. No code checks it |
| TRAP-007 | The call that writes a byte to the console is for bringing the system up. It is removed, or it needs a capability (design of M2, to be done from M3 on) | **Not held** | `sys_debug_write` is open to every task (row 54) |
| TRAP-008 | An interrupt that no driver has asked for cannot stop the node (RFC-0.25-001) | **Held** | The `uart-rx-unbound` test tier. The line stays masked until a driver asks for it |

## What the kernel leaves to others

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| KBOOT-001 | The boot evidence comes from the kernel, and no service can change it | **Partly held** | `init` gets it in a read-only page. `measuredd` gets it from `init`, on its word (row 14) |
| KBOOT-002 | The boot evidence is not a verification result | **Unchecked** | It carries a digest and no verdict |
| KBOOT-003 | The decision that something is verified belongs to `verifyd` | **Not built** | `verifyd` verifies nothing (row 42) |
| KBOOT-004 | The kernel does not interpret a policy bundle | **Unchecked** | It has no code that reads one |
| KBOOT-005 | The kernel passes an interrupt on to its driver, and never reads what the device has to say (RFC-0.25-001) | **Unchecked** | No code in the kernel reads a device's data |
| KBOOT-006 | The kernel sets the serial port up once and writes characters to it. The rest of the port belongs to its driver (RFC-0.25-001) | **Unchecked** | Comments in the kernel and in the driver say who owns which register |
| KBOOT-007 | On a real board, the kernel compares what the firmware says about the machine with the profile of the board, before it does anything else. When they differ, it says so and stops (RFC-v0.12-003) | **Not built** | The comparison is a library that is tested on the host (`fjell-dtb-validate`). The kernel reads the header only |
| K-M8-001 | The kernel holds no attestation policy | **Unchecked** | None in it |
| K-M8-002 | The kernel does not judge freshness | **Unchecked** | None in it |
| K-M8-003 | The kernel holds no recovery policy | **Unchecked** | None in it |
| K-M8-004 | A system call added for evidence only reads | **Held** | None was added; the evidence is in `BootInfo` |
| K-M8-005 | A failing evidence service never stops the kernel | **Held** | They are ordinary tasks (TRAP-003) |
