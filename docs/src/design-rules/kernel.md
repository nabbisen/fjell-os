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
| MM-PHY-004 | A device address is never handed out as a frame | **Held** | The allocator covers RAM only |
| MM-PHY-005 | Only a frame that is in use can be freed | **Held** | `double_free_is_detected` |
| MM-PHY-006 | No frame from the start of RAM to the top of the kernel stack is ever free (RFC-0.39-003) | **Held** | The boot checks it and stops; `e097_the_whole_stack_reserved_leaves_nothing_free_inside_it` |
| MM-PHY-007 | A DMA frame is freed only if the allocator records it as DMA memory of the task that releases it (RFC-0.39-003) | **Held** | `a_dma_frame_is_not_labelled_a_stack` |
| MM-PHY-008 | After a DMA region is revoked, its task has no mapping of it. The order is: check the mapping, unmap, flush, zero, read back, free. If a step cannot be verified, nothing is freed (RFC-0.39-004) | **Held** | `unmap_dma_region_verified`; `NEG:DMA:REVOKED_VA_READ_ATTEMPTED` |

## Virtual memory

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| MM-VM-001 | No kernel page can be reached from user mode | **Unchecked** | A `debug_assert!`, which the shipped kernel does not contain |
| MM-VM-002 | The kernel's shared mapping is the same in every address space | **Held** | `clone_kernel_half` copies one root entry |
| MM-VM-003 | User code is not writable | **Unchecked** | A `debug_assert!`, as above. The mapper would accept a page that is writable and executable (row 46) |
| MM-VM-004 | A guard page stays unmapped | **Unchecked** | It is a gap that no code maps |
| MM-VM-005 | Mapping a page never replaces another mapping silently | **Held** | `map_page` returns `AlreadyMapped` |
| MM-VM-006 | Unmapping a page that is not mapped is an error | **Held** | `unmap_page` returns `NotMapped` |
| MM-VM-007 | A change of address space is followed by `sfence.vma` | **Held** | `enable_sv39` is the only code that changes it, and does both |

## DMA

From RFC 036. A device writes to memory without asking the page table.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| DMA-001 | DMA memory is zeroed before it is used again | **Held** | `free_dma_frame` zeroes it and reads it back; `NEG:DMA:ZEROIZE_ON_EXIT` |
| DMA-002 | A region whose device may still be running is kept out of use until the device has stopped or been reset, for a limited time | **Not held** | The region is freed at once. A request still in flight writes into memory that may belong to another task (row 53, **E-201**) |
| DMA-003 | Revoking never waits for a device | **Held** | Nothing in the path asks one |
| DMA-004 | When a task ends, all its DMA memory is released | **Held** | `release_task`, on exit, fault and kill |

## Tasks

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| TASK-001 | A task id's index is inside the task table | **Held** | `insert_assigns_the_slots_real_id_and_the_task_carries_it` |
| TASK-002 | An id whose generation is old names no task | **Held** | `a_stale_id_names_nothing_after_the_slot_is_reused`; `NEG:TASK:STALE_KILL_REFUSED_AFTER_REUSE` |
| TASK-003 | At most one task is running | **Unchecked** | One processor, and one current id |
| TASK-004 | Only a runnable task is in the ready queue | **Unchecked** | Each caller sets the state before it queues the task |
| TASK-005 | A task that has faulted or exited never runs again | **Partly held** | It is never queued, and the scheduler refuses it. But the idle path returns to the last task's registers and trusts `wfi` to wait. The RISC-V specification lets `wfi` return early; QEMU's does not (**E-204**) |
| TASK-006 | A task has exactly one address space | **Held** | One field holds it |
| TASK-007 | A task's program counter is inside the user range | **Unchecked** | See TRAP-005 |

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
| TRAP-004 | A page fault in the kernel may stop the kernel | **Held** | It panics |
| TRAP-005 | The user program counter is checked before every return to user mode | **Not held** | No code checks it. An address outside the range faults in user mode, so the effect is contained |
| TRAP-006 | The saved status says *user mode* before every return to user mode | **Unchecked** | It is set when a task is created, and by the hardware at each trap. No code checks it |
| TRAP-007 | The call that writes a byte to the console is for bringing the system up. It is removed, or it needs a capability (design of M2, to be done from M3 on) | **Not held** | `sys_debug_write` is open to every task (row 54) |

## What the kernel leaves to others

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| KBOOT-001 | The boot evidence comes from the kernel, and no service can change it | **Partly held** | `init` gets it in a read-only page. `measuredd` gets it from `init`, on its word (row 14) |
| KBOOT-002 | The boot evidence is not a verification result | **Held** | It carries a digest and no verdict |
| KBOOT-003 | The decision that something is verified belongs to `verifyd` | **Not built** | `verifyd` verifies nothing (row 42) |
| KBOOT-004 | The kernel does not interpret a policy bundle | **Held** | It has no code that reads one |
| K-M8-001 | The kernel holds no attestation policy | **Held** | None in it |
| K-M8-002 | The kernel does not judge freshness | **Held** | None in it |
| K-M8-003 | The kernel holds no recovery policy | **Held** | None in it |
| K-M8-004 | A system call added for evidence only reads | **Held** | None was added; the evidence is in `BootInfo` |
| K-M8-005 | A failing evidence service never stops the kernel | **Held** | They are ordinary tasks (TRAP-003) |
