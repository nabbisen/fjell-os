//! The kernel's record of the **device pages it has mapped into a task** (RFC-0.49-002 R1).
//!
//! Until 0.49 `sys_mmio_map` mapped device pages into a task's address space and **kept no record that it had**:
//! `MmioRegionTable` describes the board's regions, not what a task mapped, so nothing could take a mapping back and
//! `MmioUnmap = 91` was a syscall the ABI declared and the kernel could not perform. This is the shape
//! `DmaRegionTable` already had -- owner, user VA, physical address, page count -- in a crate a gate can run.
//!
//! **No mapping without a record and no record without a mapping.** The kernel *reserves* an entry before it writes a PTE
//! and *releases* it if the mapping fails, so a full table refuses the map before anything is changed, and a failed map
//! leaves nothing behind.
//!
//! **The table is bounded and must be given back.** A task that maps and then exits or faults must release its entries
//! ([`MmioMappingTable::release_task`]), or a restart loop fills the table -- E-110's shape inside the new structure.

use fjell_abi::task::TaskId;

/// The capacity and the per-owner share live in `fjell_abi::mmio` (so services derive their bounds from them, not from a second literal);
/// this table enforces them. See there for how both numbers were measured.
pub use fjell_abi::mmio::{MAX_MMIO_MAPPINGS, MAX_MMIO_MAPPINGS_PER_OWNER};

/// One live mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MmioMapping {
    /// The task whose page table holds it -- the **real** `TaskId`, generation included.
    pub owner: TaskId,
    /// The `MmioRegionTable` entry it was mapped from. An unmap must present a capability for **this** region.
    pub region_id: u32,
    /// First virtual address, in the owner's device window.
    pub user_va: usize,
    /// First physical address (a device page, **never RAM** and never returned to the frame allocator).
    pub pa: usize,
    /// Consecutive 4 KiB pages.
    pub page_count: u16,
}

/// Why a reservation was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioMapError {
    /// This **owner** already holds [`MAX_MMIO_MAPPINGS_PER_OWNER`] entries (RFC-0.51-002): its own share is spent, whatever the table has
    /// left. Checked **before** [`MmioMapError::Full`], so an owner at its share *and* a full table is told the thing it can act on.
    OwnerQuota,
    /// All [`MAX_MMIO_MAPPINGS`] entries are in use, by anyone: **the system** is out.
    Full,
    /// `(owner, user_va)` is already recorded: a second record for one address would let either unmap the other's.
    Duplicate,
}

/// The table. `None` is a free entry.
#[derive(Debug)]
pub struct MmioMappingTable {
    entries: [Option<MmioMapping>; MAX_MMIO_MAPPINGS],
}

impl MmioMappingTable {
    pub const fn new() -> Self {
        MmioMappingTable {
            entries: [None; MAX_MMIO_MAPPINGS],
        }
    }

    /// Reserve an entry for a mapping the caller is about to make. Returns its index, to [`release`](Self::release) if the
    /// map then fails.
    pub fn reserve(&mut self, m: MmioMapping) -> Result<usize, MmioMapError> {
        if self
            .entries
            .iter()
            .flatten()
            .any(|e| e.owner == m.owner && e.user_va == m.user_va)
        {
            return Err(MmioMapError::Duplicate);
        }
        // The owner's share, counted on the **whole** `TaskId` (index and generation): a slot's next occupant starts with none, and is not
        // charged for what its predecessor held (`release_task` clears by the same whole id).
        if self.held_by(m.owner) >= MAX_MMIO_MAPPINGS_PER_OWNER {
            return Err(MmioMapError::OwnerQuota);
        }
        let slot = self
            .entries
            .iter()
            .position(Option::is_none)
            .ok_or(MmioMapError::Full)?;
        self.entries[slot] = Some(m);
        Ok(slot)
    }

    /// The mapping `owner` made at exactly `user_va` -- the **first** page -- and its entry index. An interior address is not
    /// a base and finds nothing: unmapping is whole-mapping only.
    pub fn find(&self, owner: TaskId, user_va: usize) -> Option<(usize, MmioMapping)> {
        self.entries.iter().enumerate().find_map(|(i, e)| {
            e.filter(|m| m.owner == owner && m.user_va == user_va)
                .map(|m| (i, m))
        })
    }

    /// Drop entry `index`. Returns whether there was one.
    pub fn release(&mut self, index: usize) -> bool {
        self.entries.get_mut(index).and_then(Option::take).is_some()
    }

    /// Drop every entry `owner` holds -- the death path's call. Returns how many. Matches the **whole** `TaskId`: a previous
    /// occupant of the slot is a different task.
    pub fn release_task(&mut self, owner: TaskId) -> usize {
        let mut n = 0;
        for e in self.entries.iter_mut() {
            if e.is_some_and(|m| m.owner == owner) {
                *e = None;
                n += 1;
            }
        }
        n
    }

    /// How many entries `owner` holds (the whole `TaskId` is matched).
    pub fn held_by(&self, owner: TaskId) -> usize {
        self.entries
            .iter()
            .flatten()
            .filter(|e| e.owner == owner)
            .count()
    }

    /// Entries in use.
    pub fn used(&self) -> usize {
        self.entries.iter().flatten().count()
    }

    /// Every live entry (for the kernel's own log and for tests).
    pub fn iter(&self) -> impl Iterator<Item = &MmioMapping> {
        self.entries.iter().flatten()
    }
}

impl Default for MmioMappingTable {
    fn default() -> Self {
        Self::new()
    }
}

/// Map `pages` pages **all or none** (RFC-0.57-012 Part 2, MM-PHY-008): `map(i)` is asked for page `0`, `1`, ... in order; when one refuses, every page that was
/// mapped before it is taken back with `unmap(j)` -- the ones that were, and not the one that was not -- and the refusal is the answer.
///
/// `sys_mmio_map` did this in a loop of its own, in the kernel, where nothing could run it with a page that fails. Here a host test does.
pub fn map_all_or_none<E>(
    pages: usize,
    mut map: impl FnMut(usize) -> Result<(), E>,
    mut unmap: impl FnMut(usize),
) -> Result<(), E> {
    for i in 0..pages {
        if let Err(e) = map(i) {
            for j in 0..i {
                unmap(j);
            }
            return Err(e);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(owner: TaskId, va: usize) -> MmioMapping {
        MmioMapping {
            owner,
            region_id: 3,
            user_va: va,
            pa: 0x1000_1000,
            page_count: 1,
        }
    }
    const A: TaskId = TaskId::new(5, 0);
    const B: TaskId = TaskId::new(6, 0);

    #[test]
    fn a_reservation_is_found_by_owner_and_exact_base_only() {
        let mut t = MmioMappingTable::new();
        let i = t
            .reserve(MmioMapping {
                page_count: 4,
                ..m(A, 0x7000_0000)
            })
            .unwrap();
        assert_eq!(t.find(A, 0x7000_0000).map(|(k, _)| k), Some(i));
        assert!(
            t.find(A, 0x7000_1000).is_none(),
            "an interior page is not a base"
        );
        assert!(
            t.find(B, 0x7000_0000).is_none(),
            "another task's address is not mine"
        );
        assert!(
            t.find(TaskId::new(5, 1), 0x7000_0000).is_none(),
            "nor is the next occupant of my slot"
        );
    }

    /// Fill the table with `N` owners at their full share (owner ids start at `first`), returning the owners.
    fn fill_with_owners<const N: usize>(t: &mut MmioMappingTable, first: u16) -> [TaskId; N] {
        core::array::from_fn(|o| {
            let id = TaskId::new(first + o as u16, 0);
            for k in 0..MAX_MMIO_MAPPINGS_PER_OWNER {
                t.reserve(m(id, 0x7000_0000 + k * 0x1000)).unwrap();
            }
            id
        })
    }

    /// **The property E-138 asked for:** a holder at its share is refused `OwnerQuota` **while entries remain**, and a different owner's map
    /// succeeds at the same instant -- one task cannot take the table from everyone else.
    #[test]
    fn a_holder_at_its_share_is_refused_while_entries_remain_and_another_owner_still_maps() {
        let mut t = MmioMappingTable::new();
        for k in 0..MAX_MMIO_MAPPINGS_PER_OWNER {
            t.reserve(m(A, 0x7000_0000 + k * 0x1000)).unwrap();
        }
        assert_eq!(t.held_by(A), MAX_MMIO_MAPPINGS_PER_OWNER);
        assert_eq!(t.reserve(m(A, 0x7100_0000)), Err(MmioMapError::OwnerQuota));
        assert!(
            t.used() <= MAX_MMIO_MAPPINGS - 48,
            "entries remain: {} of {}",
            t.used(),
            MAX_MMIO_MAPPINGS
        );
        // a different owner is unaffected, at that very instant, and can take a scanner's eight
        for k in 0..8 {
            assert!(
                t.reserve(m(B, 0x7000_0000 + k * 0x1000)).is_ok(),
                "owner B's map {k}"
            );
        }
        // giving one back restores exactly one of A's share
        let (i, _) = t.find(A, 0x7000_0000).unwrap();
        assert!(t.release(i));
        assert!(t.reserve(m(A, 0x7100_0000)).is_ok());
        assert_eq!(t.reserve(m(A, 0x7100_1000)), Err(MmioMapError::OwnerQuota));
    }

    /// **The system-out refusal is reachable only by several owners at their shares** (64 / 16 = four), and it is a *different* value from the
    /// quota -- the two bounds are independent. This is the proof of `MmioTableFull`: a boot cannot reach it from one fixture.
    #[test]
    fn four_owners_at_their_shares_fill_the_table_and_a_fifth_is_refused_full_not_quota() {
        let mut t = MmioMappingTable::new();
        let owners: [TaskId; MAX_MMIO_MAPPINGS / MAX_MMIO_MAPPINGS_PER_OWNER] =
            fill_with_owners(&mut t, 10);
        assert_eq!(t.used(), MAX_MMIO_MAPPINGS);
        let fifth = TaskId::new(99, 0);
        assert_eq!(
            t.reserve(m(fifth, 0x7000_0000)),
            Err(MmioMapError::Full),
            "the system is out, and the fifth holds nothing"
        );
        // an owner AT its share on a full table is told its own share first: the thing it can act on
        assert_eq!(
            t.reserve(m(owners[0], 0x7200_0000)),
            Err(MmioMapError::OwnerQuota)
        );
        // a release makes room for the fifth, not for an owner still at its share
        let (i, _) = t.find(owners[1], 0x7000_0000).unwrap();
        assert!(t.release(i));
        assert!(t.reserve(m(fifth, 0x7000_0000)).is_ok());
        assert_eq!(
            t.reserve(m(TaskId::new(98, 0), 0x7000_0000)),
            Err(MmioMapError::Full)
        );
    }

    /// The quota and the table are independent: an owner at 15 on a table with room is not refused at all; an owner at 15 on a table with
    /// exactly one entry left still succeeds once, then is refused its share.
    #[test]
    fn the_quota_and_the_table_are_independent_bounds() {
        let mut t = MmioMappingTable::new();
        let owners: [TaskId; 3] = fill_with_owners(&mut t, 10); // 48 used
        for k in 0..(MAX_MMIO_MAPPINGS_PER_OWNER - 1) {
            t.reserve(m(A, 0x7000_0000 + k * 0x1000)).unwrap();
        } // A holds 15; 63 used
        assert_eq!(t.used(), MAX_MMIO_MAPPINGS - 1);
        assert!(
            t.reserve(m(A, 0x7300_0000)).is_ok(),
            "15 -> 16 with one entry left"
        );
        assert_eq!(
            t.reserve(m(A, 0x7300_1000)),
            Err(MmioMapError::OwnerQuota),
            "16 held, table now full: the share is reported first"
        );
        assert_eq!(t.used(), MAX_MMIO_MAPPINGS);
        assert_eq!(owners.len(), 3);
    }

    /// The generation case: a slot's next occupant starts with a quota of zero -- it is not charged for what its predecessor held, and not
    /// credited either.
    #[test]
    fn a_reused_slot_starts_with_an_empty_share_and_is_not_charged_for_its_predecessor() {
        let mut t = MmioMappingTable::new();
        let old = TaskId::new(5, 0);
        for k in 0..MAX_MMIO_MAPPINGS_PER_OWNER {
            t.reserve(m(old, 0x7000_0000 + k * 0x1000)).unwrap();
        }
        // the predecessor dies and its entries are released: the successor holds none
        assert_eq!(t.release_task(old), MAX_MMIO_MAPPINGS_PER_OWNER);
        let new = TaskId::new(5, 1);
        assert_eq!(t.held_by(new), 0);
        for k in 0..MAX_MMIO_MAPPINGS_PER_OWNER {
            assert!(
                t.reserve(m(new, 0x7000_0000 + k * 0x1000)).is_ok(),
                "the successor's own share, map {k}"
            );
        }
        // and when the predecessor's entries were NOT released (a leak), the successor is still charged only for its own
        let mut t = MmioMappingTable::new();
        for k in 0..MAX_MMIO_MAPPINGS_PER_OWNER {
            t.reserve(m(old, 0x7000_0000 + k * 0x1000)).unwrap();
        }
        assert_eq!(
            t.held_by(new),
            0,
            "the whole TaskId is counted: a stale entry of the old generation is not the new one's"
        );
        assert!(t.reserve(m(new, 0x7000_0000)).is_ok());
    }

    #[test]
    fn a_full_table_refuses_before_anything_is_changed_and_a_release_makes_room() {
        let mut t = MmioMappingTable::new();
        let owners: [TaskId; 4] = fill_with_owners(&mut t, 10);
        assert_eq!(t.reserve(m(B, 0x7000_0000)), Err(MmioMapError::Full));
        assert_eq!(t.used(), MAX_MMIO_MAPPINGS);
        let (i, _) = t.find(owners[0], 0x7000_0000).unwrap();
        assert!(t.release(i));
        assert!(!t.release(i), "releasing twice finds nothing");
        assert!(t.reserve(m(B, 0x7000_0000)).is_ok());
    }

    #[test]
    fn one_address_has_one_record() {
        let mut t = MmioMappingTable::new();
        t.reserve(m(A, 0x7000_0000)).unwrap();
        assert_eq!(t.reserve(m(A, 0x7000_0000)), Err(MmioMapError::Duplicate));
        // the same address in another task's window is another mapping
        assert!(t.reserve(m(B, 0x7000_0000)).is_ok());
    }

    #[test]
    fn a_dead_tasks_entries_are_released_and_only_its_own() {
        let mut t = MmioMappingTable::new();
        t.reserve(m(A, 0x7000_0000)).unwrap();
        t.reserve(m(A, 0x7000_1000)).unwrap();
        t.reserve(m(B, 0x7000_0000)).unwrap();
        t.reserve(m(TaskId::new(5, 1), 0x7000_2000)).unwrap(); // the NEXT occupant of A's slot
        assert_eq!(t.release_task(A), 2);
        assert_eq!(t.used(), 2);
        assert!(t.find(B, 0x7000_0000).is_some());
        assert!(
            t.find(TaskId::new(5, 1), 0x7000_2000).is_some(),
            "the whole TaskId is matched, generation included"
        );
        assert_eq!(t.release_task(A), 0);
    }

    #[test]
    fn a_restart_loop_does_not_fill_the_table() {
        // the E-110 shape: a task maps, dies, a new occupant maps, dies ... forever
        let mut t = MmioMappingTable::new();
        for generation in 0..(MAX_MMIO_MAPPINGS as u16 * 4) {
            let me = TaskId::new(5, generation);
            t.reserve(m(me, 0x7000_0000)).unwrap();
            assert_eq!(t.release_task(me), 1);
        }
        assert_eq!(t.used(), 0);
    }

    #[test]
    fn a_range_that_fails_on_page_k_leaves_none_of_the_pages_before_it() {
        extern crate std;
        use std::vec::Vec;
        for fail_at in 0..5usize {
            let mut mapped: Vec<usize> = Vec::new();
            let mut unmapped: Vec<usize> = Vec::new();
            let r = map_all_or_none(
                5,
                |i| {
                    if i == fail_at {
                        Err(i)
                    } else {
                        mapped.push(i);
                        Ok(())
                    }
                },
                |j| unmapped.push(j),
            );
            assert_eq!(r, Err(fail_at));
            // exactly the pages that were mapped are the pages that were taken back, and the failed one is not among them
            assert_eq!(mapped, unmapped, "fail_at={fail_at}");
            assert_eq!(mapped.len(), fail_at);
            assert!(!unmapped.contains(&fail_at));
        }
    }

    #[test]
    fn a_range_that_maps_is_not_taken_back() {
        extern crate std;
        use std::vec::Vec;
        let mut unmapped: Vec<usize> = Vec::new();
        let r: Result<(), ()> = map_all_or_none(4, |_| Ok(()), |j| unmapped.push(j));
        assert_eq!(r, Ok(()));
        assert!(unmapped.is_empty());
    }
}
