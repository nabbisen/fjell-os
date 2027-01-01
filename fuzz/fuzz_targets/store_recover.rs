// Fuzz target: `fjell_store_format::recovery::recover`, what `init` calls on **every boot** to read the state store (RFC-0.57-012 Part 2, CHECK-022).
//
// The input is the disk, in a compact layout so that a few kilobytes reach everything `recover` reads:
//   bytes   0..512   the sector at LBA_SUPERBLOCK_A
//   bytes 512..1024  the sector at LBA_SUPERBLOCK_B
//   bytes 1024..     the log, sector by sector, from LBA_LOG_START
// Any other sector is unreadable (`ReadFailed`), and a sector past the end of the input is too. `recover` must answer for every such disk: no panic,
// and **the same answer twice** (it only reads, and a read that changed the answer would be a state it keeps).
#![no_main]
use fjell_store_format::recovery::{ReadFailed, SectorSource, recover};
use fjell_store_format::{LBA_LOG_START, LBA_SUPERBLOCK_A, LBA_SUPERBLOCK_B, SECTOR_BYTES};
use libfuzzer_sys::fuzz_target;

struct Disk<'a>(&'a [u8]);

impl SectorSource for Disk<'_> {
    fn read_sector(&mut self, lba: u64, out: &mut [u8; SECTOR_BYTES]) -> Result<(), ReadFailed> {
        let index = match lba {
            LBA_SUPERBLOCK_A => 0,
            LBA_SUPERBLOCK_B => 1,
            l if l >= LBA_LOG_START => usize::try_from(l - LBA_LOG_START)
                .ok()
                .and_then(|i| i.checked_add(2))
                .ok_or(ReadFailed)?,
            _ => return Err(ReadFailed),
        };
        let at = index.checked_mul(SECTOR_BYTES).ok_or(ReadFailed)?;
        let sector = self.0.get(at..at + SECTOR_BYTES).ok_or(ReadFailed)?;
        out.copy_from_slice(sector);
        Ok(())
    }
}

fuzz_target!(|data: &[u8]| {
    let first = recover(&mut Disk(data));
    let second = recover(&mut Disk(data));
    assert_eq!(first, second, "recover gave two answers for one disk");
});
