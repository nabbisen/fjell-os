//! Device Manager (RFC v0.5-001). **What it does on a boot: it lists the devices of the board profile that is built into its own image, and exits.**
//!
//! It reads no profile from storage, checks no signature, appends no measurement and publishes nothing to the semantic stream (E-197: it used to print
//! `profiles verified` after comparing a digest with one computed from the same constant a line earlier -- a comparison that cannot fail -- and
//! `PLATFORM.PROFILES_READY` for an event that was never sent). The board profile is a static table in `fjell-platform-format`
//! (`BoardProfile::qemu_virt_default`); the rules for a profile's digests and its reference to the platform profile are that crate's, and are held by
//! its host tests, not by a boot.
#![no_std]
#![no_main]
mod rt;

use fjell_platform_format::{
    BoardProfile, DeviceClass, PlatformProfile, board_digest, platform_digest,
};
use fjell_syscall::{sys_debug_writeln, sys_exit};

// ── The board profile ────────────────────────────────────────────────────────

/// The board profile built into this image. It is constructed, not loaded: nothing here can fail, so nothing here says that anything was checked.
fn built_in_board_profile() -> BoardProfile {
    let mut pp = PlatformProfile::qemu_virt_default();
    pp.profile_digest = platform_digest(&pp);
    let mut bp = BoardProfile::qemu_virt_default(pp.profile_digest);
    bp.profile_digest = board_digest(&bp);
    bp
}

// ── Device registration ───────────────────────────────────────────────────────

/// List what the **board profile declares** -- a static table (`BoardProfile::qemu_virt_default`).
///
/// `devmgr` reads no device here. These lines used to say `registered virtio-net` and so on,
/// which read as a device having been found and registered: on every boot, with no NIC attached,
/// from a table. (RFC-0.45-001 D5: the same shape as the four lines RFC-0.43-003 deleted, one
/// layer out, and it would have sat directly above the absence tier's own `no virtio-net device
/// found`.) What a driver actually *read* is the driver's line, not this one.
fn register_devices(bp: &BoardProfile) {
    for i in 0..bp.device_count as usize {
        let dev = &bp.devices[i];
        match dev.class {
            DeviceClass::Uart8250 => {
                sys_debug_writeln("devmgr: board profile declares UART");
            }
            DeviceClass::VirtioNetMmio => {
                sys_debug_writeln("devmgr: board profile declares virtio-net");
            }
            DeviceClass::VirtioBlkMmio => {
                sys_debug_writeln("devmgr: board profile declares virtio-blk");
            }
            DeviceClass::Plic => {
                sys_debug_writeln("devmgr: board profile declares PLIC");
            }
            DeviceClass::Clint => {
                sys_debug_writeln("devmgr: board profile declares CLINT");
            }
            _ => {}
        }
    }
}

// ── Entry point ───────────────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln(
        "devmgr: started; the board profile is built into this image (nothing is read from storage, nothing is checked)",
    );
    let bp = built_in_board_profile();
    register_devices(&bp);
    sys_debug_writeln("devmgr: board profile listed");
    sys_exit(0)
}
