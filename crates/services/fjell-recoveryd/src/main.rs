//! recoveryd — Recovery plane service for Fjell OS M8.
//!
//! Provides snapshot listing, slot inspection, and capability-controlled
//! rollback.  Manual rollback always requires confirmed_by_operator = true.
#![no_std]
#![no_main]
mod rt;
use fjell_recovery_format::{Operation, RecoveryError, answer_without_a_measurement};
use fjell_service_api::recoveryd as proto;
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
fn recv_call() -> (usize, usize, usize, usize, usize) {
    // RFC-0.28-002: was a hand-rolled `IpcRecv` asm block; `sys_ipc_recv_msg`
    // is a correct superset (also returns the sender identity, unused here).
    match fjell_syscall::sys_ipc_recv_msg(EP_SLOT) {
        Ok((t, w0, w1, w2, w3, _sender)) => (t, w0, w1, w2, w3),
        Err(_) => (0, 0, 0, 0, 0),
    }
}
/// RFC-0.28-002 (E-032 audit, kept — escalated, not deleted): see
/// `fjell-measuredd::reply`'s identical note — 3-word `IpcReply` has no
/// `fjell-syscall` wrapper.
fn reply(tag: usize, w0: usize, w1: usize, w2: usize) {
    // SAFETY: category=csr-asm IPC call slot is valid; response buffer length is bounded by MAX_IPC_MSG.
    unsafe {
        core::arch::asm!("li a7, 23","ecall", inlateout("a0") 0usize => _, in("a1") tag, in("a2") w0, in("a3") w1, in("a4") w2, lateout("a7") _, options(nostack));
    }
}
// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    send_ready();
    sys_debug_writeln("M8: recoveryd started");
    loop {
        let (tag_packed, _w0, _w1, w2, _w3) = recv_call();
        let tag = tag_packed & 0xFFFF;
        // RFC-0.57-007 D4 (E-180): this service measures nothing, so it answers nothing as fact. It used to reply with a snapshot count of one and a slot
        // inspection of `Confirmed, 2 tries, Passed`, written in this file; `init` published them. Every operation now gets an error that says
        // which thing is not available (`fjell_recovery_format::answer_without_a_measurement`, where the host tests are), and the unknown-tag arm
        // is unchanged.
        let op = match tag {
            proto::LIST_SNAPSHOTS => Operation::ListSnapshots,
            proto::INSPECT_SLOT => Operation::InspectSlot,
            proto::INSPECT_FAILURE => Operation::InspectFailure,
            proto::ENTER_RECOVERY => Operation::EnterRecovery,
            proto::SELECT_ROLLBACK => Operation::SelectRollback,
            proto::EXPORT_DIAGNOSTICS => Operation::ExportDiagnostics,
            _ => {
                reply(proto::ERR, RecoveryError::Internal as usize, 0, 0);
                continue;
            }
        };
        let e = answer_without_a_measurement(op, w2 != 0);
        reply(proto::ERR, e as usize, 0, 0);
    }
}
