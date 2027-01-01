//! Platform-specific constants and memory-range discovery.
//!
//! Physical memory ranges are obtained from hardcoded QEMU `virt` constants.
//! `kmain` checks the DTB pointer from the M-mode shim (header and extent) and
//! reserves its range; the tree itself is not parsed (deferred).

pub mod dtb;
pub mod qemu_virt;

pub use qemu_virt::PlatformInfo;

/// Discover the platform memory layout.
///
/// This always returns the hardcoded QEMU `virt` layout.
/// The `dtb_pa` argument is only stored in `PlatformInfo::dtb_pa`; nothing reads it.
pub fn detect(dtb_pa: usize) -> PlatformInfo {
    let mut info = qemu_virt::qemu_virt_platform();
    info.dtb_pa = dtb_pa;
    info
}
