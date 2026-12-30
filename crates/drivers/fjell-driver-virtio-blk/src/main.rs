//! virtio-blk driver -- **it does nothing yet.** It says that it started and exits.
//!
//! The device is driven by `storaged`, which maps it, sets up its queue and serves every block request (RFC 019). This image exists so that `init` has
//! a driver to spawn and name; nothing here touches the device.
#![no_std]
#![no_main]
mod rt;
use fjell_syscall::{sys_debug_writeln, sys_exit};
// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("driver-virtio-blk: started; it does nothing yet");
    sys_exit(0)
}
