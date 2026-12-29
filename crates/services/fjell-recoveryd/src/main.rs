//! recoveryd — Recovery plane service for Fjell OS M8.
//!
//! Provides snapshot listing, slot inspection, and capability-controlled
//! rollback.  Manual rollback always requires confirmed_by_operator = true.
#![no_std]
#![no_main]
mod rt;
use fjell_syscall::{sys_debug_writeln, sys_exit};
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_debug_writeln("recoveryd: panic");
    sys_exit(1);
}
const EP_SLOT: u32 = 0;
fn send_ready() {
    // RFC-0.28-001: previously sent `proto::READY` to this service's own
    // endpoint (`EP_SLOT`), which only `init`'s direct `wait_service_ready`
    // ever received. `init` no longer holds a receive capability there
    // (narrowed to `CALL`); readiness now goes through the generic
    // `tags::SERVICE_READY` protocol to service-manager's dedicated
    // endpoint, which relays it on to `init`.
    // RFC-0.28-002: was a hand-rolled asm block; now the audited wrapper.
    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
}
fn recv_call() -> (u16, usize, usize, usize, usize) {
    // RFC-0.28-002: was a hand-rolled `IpcRecv` asm block; `sys_ipc_recv_msg`
    // is a correct superset (also returns the sender identity, unused here).
    match fjell_syscall::sys_ipc_recv_msg(EP_SLOT) {
        Ok((t, w0, w1, w2, w3, _sender)) => (t, w0, w1, w2, w3),
        Err(_) => (0, 0, 0, 0, 0),
    }
}
/// Reply with `tag` and one word; the other three are zero. RFC-0.57-008 A7: this was a hand-written `IpcReply` block that set three of the four
/// registers the kernel copies to the caller and left the fourth as whatever the compiler last put there (E-183); the wrapper sets all four.
fn reply(tag: u16, w0: usize) {
    let _ = fjell_syscall::sys_ipc_reply4(tag, [w0, 0, 0, 0]);
}
// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    send_ready();
    sys_debug_writeln("M8: recoveryd started");
    loop {
        let (tag, _w0, _w1, w2, _w3) = recv_call();
        // RFC-0.57-007 D4 (E-180): this service measures nothing, so it answers nothing as fact. It used to reply with a snapshot count of one and a slot
        // inspection of `Confirmed, 2 tries, Passed`, written in this file; `init` published them. Every request now gets an error that says which thing is
        // not available -- decided in `fjell_recoveryd::answer`, where the host tests are.
        let (reply_tag, code) = fjell_recoveryd::answer(tag, w2);
        reply(reply_tag, code);
    }
}
