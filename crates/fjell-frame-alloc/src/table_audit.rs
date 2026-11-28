//! A **measured** count of the page-table frames a task's address space reaches and `destroy` will *not* free (RFC-0.51-001 D6).
//!
//! # Why this exists
//!
//! `destroy` used to print `{freed} of {taken} frames freed, {taken - freed} page-table frame(s) retained`, where `taken` is a figure
//! `spawn` writes **once**, at spawn time. A table frame allocated *later* -- by `sys_mmio_map` or `sys_dma_alloc`, the two paths that
//! grow a task's tables at runtime -- is in neither number, so the "retained" figure was arithmetic against a stale total and **could not
//! go positive for a missed runtime path** (it printed `26 of 24 frames freed, 0 retained` for a driver that had mapped device memory).
//! That is a detector whose evidence is supplied by the thing it is checking.
//!
//! This walks the task's own tree, **read-only, before anything is freed**, and counts what it finds: a table frame tagged
//! `UserPageTable { task }` is one `destroy` frees; **any other table frame the tree reaches is one it would leave behind** -- a table
//! allocated by a path that was not given the owner, tagged `KernelPageTable`, or tagged to another incarnation of the slot.
//!
//! # What the walk will and will not do
//!
//! * It **never writes**, and it reads a child table **only if the allocator manages that frame** (`owner_of` answers `Some`): a
//!   branch entry whose address is outside managed RAM (a device, a misread) is counted `unmanaged` and not dereferenced.
//! * It skips the root's **shared kernel entry** ([`SHARED_KERNEL_ROOT_ENTRY`]): `clone_kernel_half` copies it from the kernel root, so
//!   the table it names is the kernel's, not the task's. Walking it would count (and a *free* by walk would destroy) the kernel's own
//!   tables. Nothing here frees by walking; this is the reason the tag, not the walk, does the freeing (D1).
//! * It is exactly three levels (Sv39) and does not follow a **leaf** at levels 2 or 1 (a superpage): a leaf's address is a page, not a
//!   table.
//! * It is a **check on the tags, not a proof they are complete**: a table the walk cannot reach (an orphan no PTE names) is not seen.
//!   The allocator's free count across a spawn/destroy cycle is the other, independent instrument.

use crate::frame_alloc::FrameOwner;
use fjell_abi::task::TaskId;

/// Root-table entry copied from the kernel root into every task (`clone_kernel_half`): VA `0x8000_0000..0xC000_0000`.
pub const SHARED_KERNEL_ROOT_ENTRY: usize = 2;
const ENTRIES: usize = 512;
const PTE_V: u64 = 1;
const PTE_RWX: u64 = 0b1110;

/// What the walk found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TableAudit {
    /// Table frames (root included) tagged `UserPageTable { task }` -- the ones `destroy` frees.
    pub tagged: usize,
    /// Table frames the tree reaches that are **not** tagged to this task: they would be **retained**.
    pub untagged: usize,
    /// Branch entries whose target is outside the allocator's managed range: counted, never read.
    pub unmanaged: usize,
}

/// Walk the tree under `root_pa`. `read_pte(table_pa, index)` returns the raw 64-bit entry; `owner_of(frame_pa)` the allocator's tag
/// (`None` = not a managed frame). Both are closures so the walk is host-testable over synthetic tables.
pub fn audit_task_tables(
    root_pa: usize,
    task: TaskId,
    owner_of: impl Fn(usize) -> Option<FrameOwner>,
    read_pte: impl Fn(usize, usize) -> u64,
) -> TableAudit {
    let mut a = TableAudit::default();
    let count = |a: &mut TableAudit, pa: usize| match owner_of(pa) {
        Some(FrameOwner::UserPageTable { task: t }) if t == task => a.tagged += 1,
        Some(_) => a.untagged += 1,
        None => a.unmanaged += 1,
    };
    // The root itself.
    count(&mut a, root_pa);
    if owner_of(root_pa).is_none() {
        return a; // not a frame we manage: do not read it
    }
    for i2 in 0..ENTRIES {
        if i2 == SHARED_KERNEL_ROOT_ENTRY {
            continue;
        }
        let Some(l1) = branch_target(read_pte(root_pa, i2)) else {
            continue;
        };
        count(&mut a, l1);
        if owner_of(l1).is_none() {
            continue;
        }
        for i1 in 0..ENTRIES {
            let Some(l0) = branch_target(read_pte(l1, i1)) else {
                continue;
            };
            count(&mut a, l0);
            // Level 0 holds only leaves: nothing below it to follow.
        }
    }
    a
}

/// The physical address a **branch** entry names, or `None` for an invalid entry or a leaf (any of R/W/X set).
fn branch_target(pte: u64) -> Option<usize> {
    if pte & PTE_V == 0 || pte & PTE_RWX != 0 {
        return None;
    }
    Some((((pte >> 10) & 0x0FFF_FFFF_FFFF) as usize) << 12)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeMap, vec::Vec};

    /// Synthetic memory: table pa -> 512 entries; owner map: frame pa -> tag.
    #[derive(Default)]
    struct Mem {
        tables: BTreeMap<usize, Vec<u64>>,
        owners: BTreeMap<usize, FrameOwner>,
    }
    impl Mem {
        fn table(&mut self, pa: usize, owner: FrameOwner) {
            self.tables.insert(pa, std::vec![0; ENTRIES]);
            self.owners.insert(pa, owner);
        }
        fn branch(&mut self, from: usize, idx: usize, to: usize) {
            self.tables.get_mut(&from).unwrap()[idx] = ((to as u64 >> 12) << 10) | PTE_V;
        }
        fn leaf(&mut self, from: usize, idx: usize, to: usize) {
            self.tables.get_mut(&from).unwrap()[idx] = ((to as u64 >> 12) << 10) | PTE_V | 0b0110;
        }
        fn audit(&self, root: usize, task: TaskId) -> TableAudit {
            audit_task_tables(
                root,
                task,
                |pa| self.owners.get(&pa).copied(),
                |t, i| {
                    self.tables
                        .get(&t)
                        .map(|v| v[i])
                        .expect("the walk read a table it must not have read")
                },
            )
        }
    }
    const A: TaskId = TaskId {
        index: 5,
        generation: 1,
    };
    fn mine(t: TaskId) -> FrameOwner {
        FrameOwner::UserPageTable { task: t }
    }

    /// root -> L1 -> L0, every frame tagged to `A`.
    fn healthy() -> Mem {
        let mut m = Mem::default();
        m.table(0x1000, mine(A));
        m.table(0x2000, mine(A));
        m.table(0x3000, mine(A));
        m.branch(0x1000, 0, 0x2000);
        m.branch(0x2000, 7, 0x3000);
        m.leaf(0x3000, 1, 0x9000);
        m
    }

    #[test]
    fn a_fully_tagged_tree_has_nothing_retained() {
        assert_eq!(
            healthy().audit(0x1000, A),
            TableAudit {
                tagged: 3,
                untagged: 0,
                unmanaged: 0
            }
        );
    }

    #[test]
    fn a_table_made_by_a_path_that_was_not_given_the_owner_is_counted_as_retained() {
        // the missed-site shape: an intermediate allocated through `ensure_next_level` with the kernel's tag
        let mut m = healthy();
        m.table(0x4000, FrameOwner::KernelPageTable);
        m.branch(0x2000, 8, 0x4000);
        assert_eq!(
            m.audit(0x1000, A),
            TableAudit {
                tagged: 3,
                untagged: 1,
                unmanaged: 0
            }
        );
    }

    #[test]
    fn a_table_tagged_to_the_slots_previous_occupant_is_not_this_tasks() {
        let mut m = healthy();
        m.table(
            0x4000,
            mine(TaskId {
                index: 5,
                generation: 0,
            }),
        );
        m.branch(0x2000, 9, 0x4000);
        assert_eq!(
            m.audit(0x1000, A),
            TableAudit {
                tagged: 3,
                untagged: 1,
                unmanaged: 0
            }
        );
    }

    #[test]
    fn the_shared_kernel_entry_is_neither_counted_nor_followed() {
        let mut m = healthy();
        m.table(0x5000, FrameOwner::KernelPageTable); // the kernel's own L1
        m.branch(0x1000, SHARED_KERNEL_ROOT_ENTRY, 0x5000);
        // `0x5000`'s entries are not in `tables` for reading beyond the root: the walk would panic if it followed it
        let r = m.audit(0x1000, A);
        assert_eq!(
            r,
            TableAudit {
                tagged: 3,
                untagged: 0,
                unmanaged: 0
            }
        );
    }

    #[test]
    fn a_superpage_leaf_is_not_followed_as_a_table() {
        let mut m = healthy();
        m.leaf(0x1000, 4, 0x4000_0000); // a 1 GiB leaf at level 2: a page, not a table
        m.leaf(0x2000, 3, 0x20_0000); // a 2 MiB leaf at level 1
        assert_eq!(
            m.audit(0x1000, A),
            TableAudit {
                tagged: 3,
                untagged: 0,
                unmanaged: 0
            }
        );
    }

    #[test]
    fn an_entry_outside_managed_memory_is_counted_and_never_read() {
        let mut m = healthy();
        // a branch to a device-looking address: not in `owners`, not in `tables` -- a read would panic
        m.tables.get_mut(&0x2000).unwrap()[10] = ((0x1000_1000u64 >> 12) << 10) | PTE_V;
        let r = m.audit(0x1000, A);
        assert_eq!(
            r,
            TableAudit {
                tagged: 3,
                untagged: 0,
                unmanaged: 1
            }
        );
    }

    #[test]
    fn an_unmanaged_root_is_not_read() {
        let m = Mem::default();
        assert_eq!(
            m.audit(0xdead_0000, A),
            TableAudit {
                tagged: 0,
                untagged: 0,
                unmanaged: 1
            }
        );
    }
}
