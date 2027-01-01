//! RFC 042: svc-timeout test service.
//!
//! Intentionally never sends a READY signal.  Used by neg-test to verify that
//! the start-timeout path is detectable: after N yields, neg-test checks this
//! task's status — it will still be Runnable/Blocked (alive), indicating that
//! READY was never received within the expected window.
//!
//! **RFC-0.48-001 (the boot-lease demonstration).** It also probes its one boot capability -- the `SEND`-only endpoint
//! to `service-manager` every service is granted at `SERVICE_READY_SEND_SLOT` -- through the kernel's funnel, **without
//! delivering anything**: a send whose tag claims 255 words is refused `MsgTooLong` *after* the funnel has accepted the
//! capability, and refused `LeaseRevoked` *by* the funnel once the capability's lease is revoked. So a live probe never
//! signals READY (this service must never), and the first `LeaseRevoked` is the moment `neg-test` -- which spawned this
//! task and so owns its boot lease -- took the authority back. It prints one line when it sees that, and then ends (RFC-0.57-012 correction 1).
#![no_std]
#![no_main]
mod rt;

use fjell_abi::error::SysError;
use fjell_abi::service::SERVICE_READY_SEND_SLOT;
use fjell_syscall::{sys_debug_write, sys_debug_writeln, sys_exit, sys_yield};

/// `-NN` for a `SysError` code, without `core::fmt` (this image has none).
fn put_code(code: isize) {
    let mut buf = [0u8; 8];
    let mut n = code.unsigned_abs();
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    if code < 0 {
        sys_debug_write("-");
    }
    // ASCII digits written above, so this never takes the fallback; checked, not `unsafe`, so the unsafe-site audit has nothing to say.
    sys_debug_write(core::str::from_utf8(&buf[i..]).unwrap_or("?"));
}

/// A tag whose word count (bits 16..23) is 255: the kernel refuses it as `MsgTooLong` once the capability is accepted.
const INVALID_TAG: usize = 0xFF << 16;

/// `IpcSend` with a tag no wrapper can build: every wrapper in `fjell-syscall` adds the word count itself, so none can say 255
/// (RFC-0.57-008 A3). This probe's whole purpose is to send the tag the kernel must refuse, so it is the one raw `ecall` here, allowed
/// **by name** in the callsite audit (`svc-timeout` `probe_send`) and for this reason only. Returns the kernel's status.
fn probe_send(slot: u32, tag: usize) -> Result<(), SysError> {
    let status: usize;
    #[cfg(target_arch = "riscv64")]
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI (`IpcSend`: a0 the slot in and the status out, a1 the tag; no word is read, as the tag names none that is valid).
    unsafe {
        core::arch::asm!(
            "li a7, 20", "ecall",
            inlateout("a0") slot as usize => status,
            in("a1") tag,
            lateout("a7") _,
            options(nostack),
        );
    }
    // The host only type-checks this crate (`cargo xtask host-check`); it never runs it. As the wrappers in `fjell-syscall` do.
    #[cfg(not(target_arch = "riscv64"))]
    {
        let _ = (slot, tag);
        status = 0;
    }
    match status as isize {
        s if s >= 0 => Ok(()),
        s => Err(SysError::from_isize(s)),
    }
}

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    let mut reported = false;
    loop {
        if !reported {
            match probe_send(SERVICE_READY_SEND_SLOT, INVALID_TAG) {
                Err(SysError::LeaseRevoked) => {
                    sys_debug_writeln("NEG:BOOTLEASE:CHILD_SEND_REFUSED_LEASE_REVOKED:PASS");
                    reported = true;
                }
                // The funnel accepted the capability and the (deliberately invalid) message was refused: alive.
                Err(SysError::MsgTooLong) => {}
                // Anything else means the probe is not testing what it says it tests. **Say which error it was** (RFC-0.51-001, found
                // while chasing an intermittent `WRONG_ERROR` here): the bare marker named a failure and no cause.
                other => {
                    sys_debug_write("svc-timeout: probe got ");
                    match other {
                        Ok(()) => sys_debug_write("Ok"),
                        Err(e) => put_code(e as isize),
                    }
                    sys_debug_writeln("");
                    sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
                    reported = true;
                }
            }
        }
        // RFC-0.57-012 correction 1 (E-204): **the probe has its answer, so the service ends.** It used to yield for ever, and it was the one task that was
        // always ready: the kernel never had nothing to run, so no tier reached its wait for an interrupt, and `wfi` could have been a `nop` without anyone
        // seeing it. (Until there is an answer it goes on as before: the `task-lifecycle` scenario needs one that runs.)
        if reported {
            sys_exit(0);
        }
        sys_yield();
    }
}
