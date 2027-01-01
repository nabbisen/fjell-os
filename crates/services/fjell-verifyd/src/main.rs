//! verifyd — the service a signature check will live in. **It verifies nothing today.**
//!
//! On a boot it says that it **holds no trusted key**, says that it is ready, and **answers every
//! request `REFUSED`**. It holds no keyring, no provider and no key at all (RFC-0.57-012 D8, E-212: the development key that a
//! command wrote and the build looked for in the wrong folder is gone, and with it the warning that asked for it). Nothing asks it to
//! verify anything, and it has no request that does:
//! its one, `VERIFY`, compared the low 8 bytes of a digest and of a signature, zero-padded,
//! against a provider that signs 32, so it refused a genuine signature as well and two tests
//! passed on it (E-191; RFC-0.57-002 Amendment 4 removed it, on the owner's decision of
//! 2026-12-30). The next one is built with its caller, with real cryptography, and with a
//! genuine signature that is accepted as its control.
#![no_std]
#![no_main]
mod rt;

use fjell_syscall::{sys_debug_writeln, sys_exit};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_debug_writeln("verifyd: panic");
    sys_exit(1);
}

// ── IPC tags ─────────────────────────────────────────────────────────────────

mod proto {
    // RFC-0.28-001: the old READY tag (0x0001, which happened to already
    // equal `tags::SERVICE_READY`) is gone — `send_ready` below now sends
    // the shared `tags::SERVICE_READY` constant directly.
    //
    // RFC-0.57-002 Amendment 4: there is no request left to dispatch on, so
    // there is nothing here but the answer to all of them.
    pub const ERR: u16 = fjell_service_api::tags::REFUSED;
}

// ── IPC helpers ─────────────────────────────────────────────────────────────

const EP_SLOT: u32 = 0;

fn send_ready() {
    // RFC-0.28-001: sends to the dedicated, unconditionally-installed
    // readiness slot (service-manager's own object), not `EP_SLOT` — slot
    // 0 is this service's own identity endpoint (the receive loop below), a
    // dedicated object (`VERIFYD_EP_OBJECT`). Before RFC-0.41-002 it defaulted
    // to the same "shared" object 0 that auditd and bootctl also defaulted to
    // for their own, unrelated protocols; that collision is gone, and
    // readiness never went anywhere near it (it was out of the scope of
    // RFC-0.28-001 either way).
    // RFC-0.28-002: was a hand-rolled asm block; now the audited wrapper.
    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
}

fn reply(tag: u16) {
    // RFC-0.28-002: was a hand-rolled asm block; now the audited wrapper.
    let _ = fjell_syscall::sys_ipc_reply(tag);
}

// ── Entry point ──────────────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    // RFC-0.57-012 D8 (E-212): this image holds no key -- no keyring, no provider registry, no build-time anchor. Nothing reads a key, so
    // one here would change no check; and the warning that told a person to run a command for one went with it.
    sys_debug_writeln("verifyd: holds no trusted key; verifies nothing; every request is refused");

    send_ready();
    sys_debug_writeln("verifyd ready");

    // RFC-0.57-008 F1: a receive that failed is `None` -- not label 0, words 0, sender 0.
    let mut rx = fjell_service_api::receive::Listener::new("verifyd");
    loop {
        if rx.recv(EP_SLOT).is_none() {
            continue;
        }
        // No request is served (RFC-0.57-002 Amendment 4): not a malformed one, not an unknown one, not the one that used to be.
        reply(proto::ERR);
    }
}
