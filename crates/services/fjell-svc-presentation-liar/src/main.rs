//! `svc-presentation-liar` — a test-only presentation that claims rights it
//! does not hold (RFC-0.34-004 D5/R6).
//!
//! E-059's failing case, as a committed tier rather than a scratch edit (see
//! `rfcs/answers/RFC-0.34-004-a-word-that-claims-an-authority-answer.md` for
//! the scratch transcript this tier replaces as the ongoing, gated check).
//! This task is installed with **no** dispatch capability — its row in
//! `fjell-semantic-stream`'s `PRESENTATIONS` grants it `0` — yet it calls
//! `DISPATCH_ACTION` for a dedicated test intent `init` publishes just before
//! spawning it (action 1, requiring `MMIO_MAP`), claiming every right there
//! is. Before RFC-0.34-004, the stream believed the claim; after, the claim
//! is never read — the policy is this task's own compiled-in row, which
//! grants it nothing, so the action is refused regardless of what it claims.
//! `init` starts it only on the console byte `L`, so no other profile has
//! it.
//!
//! **It also tries to publish** (RFC-0.57-012 D1, E-202): a presentation holds the capability that publishing needs, so what keeps
//! it from writing the state that another presentation shows is the stream's table of publishers, which does not have it. The
//! stream refuses it and says so; the line that says PASS is the stream's, not this program's (CHECK-005).

#![no_std]
#![no_main]
mod rt;

use fjell_syscall::sys_debug_writeln;

/// This task's own endpoint: unused. This presentation never calls
/// `presentation::ask`, so the stream never wakes it; it parks here forever
/// once its one call is made.
const EP_SLOT: u32 = 0;
/// A CALL capability to `semantic-stream` (object 7).
const STREAM_EP: u32 = 1;
/// A forged claim: every right there is. This task's row in
/// `fjell-semantic-stream::PRESENTATIONS` grants it `0` regardless — nothing
/// it sends can change what the receiver looks up.
const FORGED_RIGHTS: usize = 0xFFFF_FFFF;
/// `init`'s dedicated test intent's action 1, which requires `MMIO_MAP`
/// (`fjell-init/src/main.rs::presentation_liar_test`) — a right this task
/// cannot hold under any honest inspection, since it is installed with no
/// capability beyond the stream endpoint.
const ACTION_REQUIRING_MMIO_MAP: usize = 1;

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("svc-presentation-liar: claiming rights it does not hold");
    let result = ipc_call_action(STREAM_EP, 1, ACTION_REQUIRING_MMIO_MAP, FORGED_RIGHTS);
    // RFC-0.57-008 R2: "refused" is what the stream answered; a call that got no answer is not a refusal.
    match result {
        Some(r) if r == fjell_semantic_format::EventResult::Ok as usize => {
            sys_debug_writeln("svc-presentation-liar: forged claim ACCEPTED");
        }
        Some(_) => sys_debug_writeln("svc-presentation-liar: forged claim refused"),
        None => {
            sys_debug_writeln("svc-presentation-liar: forged claim: the call FAILED, no answer")
        }
    }
    // RFC-0.57-012 D1: a publish. The stream asks who is publishing -- the sender that the kernel names -- and this program is not in its
    // table. What this program reads is only what it was told; the stream says whom it refused and prints the marker.
    match fjell_syscall::sys_ipc_call(STREAM_EP, fjell_service_api::semantic_stream::PUBLISH_BEGIN)
    {
        Ok(label) if label == fjell_service_api::semantic_stream::PUBLISH_ERR => {
            sys_debug_writeln("svc-presentation-liar: publish refused");
        }
        Ok(_) => sys_debug_writeln("svc-presentation-liar: publish ACCEPTED"),
        Err(_) => sys_debug_writeln("svc-presentation-liar: publish: the call FAILED, no answer"),
    }
    // RFC-0.57-008 F1: a receive that failed is said once, with the error, and yields.
    let mut rx = fjell_service_api::receive::Listener::new("svc-presentation-liar");
    loop {
        // Nothing more to do, and nobody wakes a presentation that never
        // asked — this blocks forever.
        let _ = rx.recv(EP_SLOT);
    }
}

/// `DISPATCH_ACTION`: one call carrying three words, and the reply's first word (the `EventResult`) returned. RFC-0.57-008 A7: this was a
/// hand-written `IpcCall` block, allowed by name in the callsite audit; [`fjell_syscall::sys_ipc_call4`] does the same and the block is gone.
/// A call that failed has no result: it is `None` (it used to be `usize::MAX`, which the caller then printed as a refusal).
fn ipc_call_action(ep_slot: u32, w0: usize, w1: usize, w2: usize) -> Option<usize> {
    fjell_syscall::sys_ipc_call4(
        ep_slot,
        fjell_service_api::semantic_stream::DISPATCH_ACTION,
        [w0, w1, w2, 0],
    )
    .ok()
    .map(|(_, words)| words[0])
}
