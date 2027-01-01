// Fuzz target: the boot-control block, which `init` reads off the disk at **every boot** (RFC-0.57-012 Part 2, CHECK-022).
//
//   * `BootControlBlock::decode`: anything it accepts, `encode` writes back as the same bytes (so no byte of an accepted block is ignored).
//   * `select_bcb_sectors`: two sectors, either of which may be missing, and never a panic.
#![no_main]
use fjell_upgrade_format::{BCB_BYTES, BootControlBlock, select_bcb_sectors};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(block) = BootControlBlock::decode(data) {
        assert_eq!(
            &block.encode()[..],
            &data[..BCB_BYTES],
            "decode accepted bytes that encode does not write back"
        );
    }
    let (a, b) = data.split_at(data.len() / 2);
    let _ = select_bcb_sectors(Some(a), Some(b));
    let _ = select_bcb_sectors(Some(a), None);
    let _ = select_bcb_sectors(None, Some(b));
    let _ = select_bcb_sectors(None, None);
});
