//! Bounds of the kernel's device-mapping table, shared with every service that derives its own bound from them
//! (the convention `fjell_abi::lease` set in RFC-0.48-001 D1: *"a service derives its bound from the capacity, not from a second literal that
//! would silently stop exercising the bound the day it changed"*).

/// Capacity of the kernel's table of device pages mapped into tasks (`MmioMappingTable`): **64**. *Re-measured after the first boot with 16
/// failed* (RFC-0.49-002): the RFC counted call sites, not calls. `driver-virtio-net` and `storaged` each scanned every virtio transport and
/// mapped every one, and `driver-uart` maps one -- up to 17 live mappings in an ordinary boot, before `neg-test`'s scenario adds its own. Since
/// 0.50 `storaged` holds one, and the steady state of a boot is 2 live mappings. 64 leaves room for a few more drivers; the table is ~40 bytes
/// an entry, 2.5 KiB.
pub const MAX_MMIO_MAPPINGS: usize = 64;

/// **The most mappings one owner may hold: 16** (RFC-0.51-002 D1, E-138). The table has a global bound; without a per-owner share, one task
/// that maps in a loop takes it from everyone else -- the shape `fjell_abi::lease::MAX_LEASES_PER_OWNER` closed for the lease table ("no one
/// task can take the table from everyone else"), which this is the sibling of. *Against measured demand:* a scanning driver needs **8** (every
/// transport), the peak concurrent production demand is **10**, so 16 gives the scanner 2x headroom while a holder at its share leaves
/// `64 - 16 = 48` entries for everyone else -- more than four times the peak production demand. *Why not 8:* exactly the scanner's need, no
/// headroom. *Why not 32:* two such holders would take the whole table. **Equal to `MAX_LEASES_PER_OWNER` by choice, not by coupling**: the two
/// bounds are independent and neither is derived from the other.
pub const MAX_MMIO_MAPPINGS_PER_OWNER: usize = 16;

// A share larger than half the table is not a share: the property (one holder at its share cannot starve the rest) needs room left.
const _: () = assert!(
    MAX_MMIO_MAPPINGS_PER_OWNER * 2 <= MAX_MMIO_MAPPINGS,
    "one owner at its share must leave at least half the table"
);
