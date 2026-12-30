// ANCHOR: all
#![no_std]
#![no_main]

mod rt;

use fjell_sdk::service::{
    Listener, SERVICE_READY_SEND_SLOT, sys_debug_writeln, sys_exit, sys_ipc_reply4,
};
use fjell_sdk::service_api::tags;
use fjell_sdk::syscall::sys_ipc_send;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_exit(1)
}

/// Slot 0 is the endpoint the kernel installs for an image that has one.
const EP_SLOT: u32 = 0;

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln(concat!(env!("CARGO_PKG_NAME"), ": starting"));
    // Tell service-manager that this service is ready.
    let _ = sys_ipc_send(SERVICE_READY_SEND_SLOT, tags::SERVICE_READY);
    // ANCHOR: serve
    // The name its console lines carry: the crate's own, so a copy never speaks as the original.
    let mut rx = Listener::new(env!("CARGO_PKG_NAME"));
    loop {
        // `None`: the receive failed. There is no message and nobody to answer;
        // the listener has said so on the console, once, and yielded.
        let Some(msg) = rx.recv(EP_SLOT) else {
            continue;
        };
        match msg.label {
            // Reply with a label (a name, a `u16`) and the words it carries.
            tags::SERVICE_HEARTBEAT => {
                let _ = sys_ipc_reply4(tags::SERVICE_HEARTBEAT, [msg.words[0], 0, 0, 0]);
            }
            // A request this service does not know is refused, not answered with `0`.
            _ => {
                let _ = sys_ipc_reply4(tags::REFUSED, [0; 4]);
            }
        }
    }
    // ANCHOR_END: serve
}
// ANCHOR_END: all
