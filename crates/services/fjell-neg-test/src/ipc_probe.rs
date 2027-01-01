//! **What a message carries, shown on the running kernel** (RFC-0.57-008, criteria 3, 4, 7, 8, 9).
//!
//! Every IPC syscall that carries a probe in this file is issued **by hand** (`unknown_requests_are_refused` and `run` call the library's wrappers, with nothing malformed): the library's wrappers add the word count and set every register, which is what the
//! kernel must not depend on. A test that went through them would be testing the pair, and a defect in one would be covered by the other. The
//! four blocks here are allowed **by name** in the callsite audit (`ALLOWED_RAW_SYSCALL_SITES`, `fjell-neg-test`), and for this reason only.
//!
//! The helper on the other end is `sample-service`, which calls this task back on **this task's own endpoint** (object 23) once for each probe and prints
//! what it received; this side serves the call and prints what *it* received. Each marker is printed by the task that read the value.

use fjell_abi::error::SysError;
use fjell_service_api::ipc_probe::{
    AFTER_BAD_COUNT, AFTER_CAP_CLAIM, AFTER_RESERVED_BITS, HELPER_WORDS, SENTINELS,
};
use fjell_service_api::{negative_markers as M, tags};
use fjell_syscall::{sys_debug_writeln, sys_yield};

/// `neg-test`'s endpoint capability to `sample-service` (object 6): `CALL` and `SEND`. It does not receive there (RFC-0.57-012 D2).
const SLOT_SAMPLE_EP: u32 = 7;
/// `neg-test`'s own endpoint (object 23): where it receives what `sample-service` sends and calls (RFC-0.57-012 D2).
const SLOT_OWN_EP: u32 = 0;
/// Yields a side spends so that the other has certainly reached the syscall it is about to make.
const SETTLE: u32 = 400;

fn status(raw: usize) -> Result<(), SysError> {
    match raw as isize {
        s if s >= 0 => Ok(()),
        s => Err(SysError::from_isize(s)),
    }
}

/// `IpcReply` with this exact tag and these exact four registers.
fn reply_by_hand(tag: usize, w: [usize; 4]) -> Result<(), SysError> {
    let st: usize;
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI (`IpcReply`: a0 the status out, a1 the tag, a2..a5 the words, all set by the caller of this function).
    unsafe {
        core::arch::asm!(
            "li a7, 23", "ecall",
            inlateout("a0") 0usize => st,
            in("a1") tag, in("a2") w[0], in("a3") w[1], in("a4") w[2], in("a5") w[3],
            lateout("a7") _,
            options(nostack),
        );
    }
    status(st)
}

/// `IpcSend` with this exact tag and these exact four registers.
fn send_by_hand(slot: u32, tag: usize, w: [usize; 4]) -> Result<(), SysError> {
    let st: usize;
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI (`IpcSend`: a0 the slot in and the status out, a1 the tag, a2..a5 the words).
    unsafe {
        core::arch::asm!(
            "li a7, 20", "ecall",
            inlateout("a0") slot as usize => st,
            in("a1") tag, in("a2") w[0], in("a3") w[1], in("a4") w[2], in("a5") w[3],
            lateout("a7") _,
            options(nostack),
        );
    }
    status(st)
}

/// `IpcCall` with this exact tag and these exact four registers. `a1`..`a5` are written by the kernel when the reply arrives.
fn call_by_hand(slot: u32, tag: usize, w: [usize; 4]) -> Result<usize, SysError> {
    let st: usize;
    let reply: usize;
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI (`IpcCall`: a0 the slot in and the status out, a1 the tag in and the reply's out, a2..a5 the words in and the reply's out).
    unsafe {
        core::arch::asm!(
            "li a7, 22", "ecall",
            inlateout("a0") slot as usize => st,
            inlateout("a1") tag => reply,
            inlateout("a2") w[0] => _, inlateout("a3") w[1] => _,
            inlateout("a4") w[2] => _, inlateout("a5") w[3] => _,
            lateout("a7") _,
            options(nostack),
        );
    }
    status(st).map(|_| reply)
}

/// `IpcRecv` with **sentinels in `a2`..`a5` going in**: a register the kernel does not write comes back as its sentinel, so a word the
/// kernel left alone is seen as one. With the registers going in zero, a receive that never wrote them would read as correct.
fn recv_dirty(slot: u32) -> Result<(u16, [usize; 4]), SysError> {
    let st: usize;
    let tag: usize;
    let (w0, w1, w2, w3): (usize, usize, usize, usize);
    // SAFETY: category=csr-asm called only on riscv64gc target; register constraints match the Fjell syscall ABI (`IpcRecv`: a0 the slot in and the status out; a1 the tag, a2..a5 the words and a6 the sender's identity are written by the kernel, and declared so).
    unsafe {
        core::arch::asm!(
            "li a7, 21", "ecall",
            inlateout("a0") slot as usize => st,
            lateout("a1") tag,
            inlateout("a2") SENTINELS[0] => w0, inlateout("a3") SENTINELS[1] => w1,
            inlateout("a4") SENTINELS[2] => w2, inlateout("a5") SENTINELS[3] => w3,
            lateout("a6") _,
            lateout("a7") _,
            options(nostack),
        );
    }
    // The one place a label is cut out of a register by hand: this block *is* the receive, and what it gets is the raw tag word (label in the low 16
    // bits, the sender's word count above). Nothing else reads a label this way (RFC-0.57-008 R6).
    status(st).map(|_| ((tag & 0xFFFF) as u16, [w0, w1, w2, w3]))
}

/// A bit of the tag that is reserved: bits 32-63 must be zero (RFC-0.57-008 R5).
const RESERVED_BIT: usize = 1 << 32;

fn tag(label: u16, words: usize, caps: usize) -> usize {
    (label as usize) | (words << 16) | (caps << 24)
}

/// Criteria 4 and 9, from the sending side: no refused message here reaches the helper, because the kernel refuses the tag before it queues anything; the last call, a valid four-word one, does.
fn refusals_and_the_four_word_message() {
    let five = [0xF1, 0xF2, 0xF3, 0xF4];
    // A tag naming five words, on a send and on a call.
    if send_by_hand(SLOT_SAMPLE_EP, tag(tags::SERVICE_HEARTBEAT, 5, 0), five)
        == Err(SysError::MsgTooLong)
    {
        sys_debug_writeln(M::IPC_FIVE_WORDS_REFUSED_SEND);
    }
    if call_by_hand(SLOT_SAMPLE_EP, tag(tags::SERVICE_HEARTBEAT, 5, 0), five)
        == Err(SysError::MsgTooLong)
    {
        sys_debug_writeln(M::IPC_FIVE_WORDS_REFUSED_CALL);
    }
    // A tag claiming one capability, on a send and on a call.
    if send_by_hand(SLOT_SAMPLE_EP, tag(tags::SERVICE_HEARTBEAT, 0, 1), [0; 4])
        == Err(SysError::MsgTooLong)
    {
        sys_debug_writeln(M::IPC_CAP_CLAIM_REFUSED_SEND);
    }
    if call_by_hand(SLOT_SAMPLE_EP, tag(tags::SERVICE_HEARTBEAT, 0, 1), [0; 4])
        == Err(SysError::MsgTooLong)
    {
        sys_debug_writeln(M::IPC_CAP_CLAIM_REFUSED_CALL);
    }
    // R5: a reserved bit (32) set in an otherwise valid tag, on a send and on a call. The kernel used to read the low half and ignore the rest.
    let reserved = tag(tags::SERVICE_HEARTBEAT, 0, 0) | RESERVED_BIT;
    if send_by_hand(SLOT_SAMPLE_EP, reserved, [0; 4]) == Err(SysError::MsgTooLong) {
        sys_debug_writeln(M::IPC_RESERVED_BITS_REFUSED_SEND);
    }
    if call_by_hand(SLOT_SAMPLE_EP, reserved, [0; 4]) == Err(SysError::MsgTooLong) {
        sys_debug_writeln(M::IPC_RESERVED_BITS_REFUSED_CALL);
    }
    // Four words are accepted, and the reply comes: the limit is five, not four.
    match call_by_hand(
        SLOT_SAMPLE_EP,
        tag(tags::SERVICE_HEARTBEAT, 4, 0),
        [1, 2, 3, 4],
    ) {
        // `call_by_hand` returns the raw tag register (a hand-written block, like `recv_dirty`): its label is the low sixteen bits.
        Ok(reply) if (reply & 0xFFFF) as u16 == tags::SERVICE_HEARTBEAT => {
            sys_debug_writeln(M::IPC_FOUR_WORDS_ACCEPTED)
        }
        _ => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
    }
}

fn setup_failed(what: &str) {
    sys_debug_writeln("NEG:HARNESS:SETUP_FAILED");
    sys_debug_writeln(what);
}

/// Receive one probe and say which it was; `None` (with the setup failure said) if it was not the one expected.
fn expect(label: u16, what: &str) -> Option<[usize; 4]> {
    match recv_dirty(SLOT_OWN_EP) {
        Ok((l, w)) if l == label => Some(w),
        _ => {
            setup_failed(what);
            None
        }
    }
}

/// A word that was not sent arrived as zero: the first `n` are the helper's words and the rest are zero, though the registers went in as sentinels.
fn unsent_are_zero(w: [usize; 4], n: usize) -> bool {
    (0..4).all(|i| w[i] == if i < n { HELPER_WORDS[i] } else { 0 })
}

/// Serve the helper's calls and sends, in the order it makes them.
fn serve() {
    use tags::*;
    // 1. Count zero, sentinels in all four registers: the caller receives four zeros (criterion 7).
    if expect(IPC_PROBE_REPLY_COUNT_ZERO, "ipc_probe: count-zero call").is_none() {
        return;
    }
    let _ = reply_by_hand(tag(IPC_PROBE_REPLIED, 0, 0), SENTINELS);
    // 2. Count two, four sentinel words: the caller receives two and two zeros.
    if expect(IPC_PROBE_REPLY_COUNT_TWO, "ipc_probe: count-two call").is_none() {
        return;
    }
    let _ = reply_by_hand(tag(IPC_PROBE_REPLIED, 2, 0), SENTINELS);
    // 3. A tag naming five words is refused -- before the reply edge is taken, so the call is still ours to answer (criterion 8).
    if expect(IPC_PROBE_REPLY_BAD_COUNT, "ipc_probe: bad-count call").is_none() {
        return;
    }
    if reply_by_hand(tag(IPC_PROBE_REPLIED, 5, 0), SENTINELS) == Err(SysError::MsgTooLong) {
        sys_debug_writeln(M::IPC_REPLY_BAD_COUNT_REFUSED);
    }
    let _ = reply_by_hand(tag(IPC_PROBE_REPLIED, 1, 0), [AFTER_BAD_COUNT, 0, 0, 0]);
    // 4. A tag claiming a capability is refused, and the same call is still ours to answer (criteria 8, 9).
    if expect(IPC_PROBE_REPLY_CLAIMS_CAP, "ipc_probe: cap-claim call").is_none() {
        return;
    }
    if reply_by_hand(tag(IPC_PROBE_REPLIED, 0, 1), SENTINELS) == Err(SysError::MsgTooLong) {
        sys_debug_writeln(M::IPC_REPLY_CLAIMING_CAP_REFUSED);
    }
    let _ = reply_by_hand(tag(IPC_PROBE_REPLIED, 1, 0), [AFTER_CAP_CLAIM, 0, 0, 0]);
    // 4b. R5: a reserved bit in an otherwise valid reply tag is refused, and the same call is still ours to answer.
    if expect(
        IPC_PROBE_REPLY_RESERVED_BITS,
        "ipc_probe: reserved-bits call",
    )
    .is_none()
    {
        return;
    }
    if reply_by_hand(tag(IPC_PROBE_REPLIED, 0, 0) | RESERVED_BIT, SENTINELS)
        == Err(SysError::MsgTooLong)
    {
        sys_debug_writeln(M::IPC_REPLY_RESERVED_BITS_REFUSED);
    }
    let _ = reply_by_hand(tag(IPC_PROBE_REPLIED, 1, 0), [AFTER_RESERVED_BITS, 0, 0, 0]);
    // 5. A call of three words to a receiver that is already waiting: this task is in `IpcRecv` before the helper calls (it settles first).
    if let Some(w) = expect(IPC_PROBE_CALL_WAITING, "ipc_probe: call-waiting") {
        if unsent_are_zero(w, 3) {
            sys_debug_writeln(M::IPC_UNSENT_ZERO_CALL_WAITING);
        }
        let _ = reply_by_hand(tag(IPC_PROBE_REPLIED, 0, 0), [0; 4]);
    } else {
        return;
    }
    // 6. ... and to a receiver that comes later: the helper calls at once, so this task settles first and the call is queued when it arrives.
    for _ in 0..SETTLE {
        sys_yield();
    }
    if let Some(w) = expect(IPC_PROBE_CALL_LATER, "ipc_probe: call-later") {
        if unsent_are_zero(w, 3) {
            sys_debug_writeln(M::IPC_UNSENT_ZERO_CALL_LATER);
        }
        let _ = reply_by_hand(tag(IPC_PROBE_REPLIED, 0, 0), [0; 4]);
    } else {
        return;
    }
    // 7. A send of two words, receiver already waiting.
    if let Some(w) = expect(IPC_PROBE_SEND_WAITING, "ipc_probe: send-waiting") {
        if unsent_are_zero(w, 2) {
            sys_debug_writeln(M::IPC_UNSENT_ZERO_SEND_WAITING);
        }
    } else {
        return;
    }
    // 8. ... and receiver later.
    for _ in 0..SETTLE {
        sys_yield();
    }
    if let Some(w) = expect(IPC_PROBE_SEND_LATER, "ipc_probe: send-later") {
        if unsent_are_zero(w, 2) {
            sys_debug_writeln(M::IPC_UNSENT_ZERO_SEND_LATER);
        }
    }
}

/// A label no protocol uses.
const UNKNOWN_LABEL: u16 = 0x0777;
/// `neg-test`'s endpoint capability to `cap-broker` (object 5).
const SLOT_CAP_BROKER: u32 = 3;

/// RFC-0.57-008 R2: a request a service does not know is answered `REFUSED`. It used to be answered with label `0`, which `cap-broker` also sent
/// for *yes, I now enforce* and which a failed call also read as: three different things under one number.
fn unknown_requests_are_refused() {
    if fjell_syscall::sys_ipc_call(SLOT_CAP_BROKER, UNKNOWN_LABEL) == Ok(tags::REFUSED) {
        sys_debug_writeln(M::IPC_UNKNOWN_REQUEST_REFUSED_CAP_BROKER);
    }
    if fjell_syscall::sys_ipc_call(SLOT_SAMPLE_EP, UNKNOWN_LABEL) == Ok(tags::REFUSED) {
        sys_debug_writeln(M::IPC_UNKNOWN_REQUEST_REFUSED_SAMPLE_SERVICE);
    }
}

/// The whole scenario: the refusals, then the handshake and the probes.
pub fn run() {
    unknown_requests_are_refused();
    refusals_and_the_four_word_message();
    match fjell_syscall::sys_ipc_call(SLOT_SAMPLE_EP, tags::IPC_PROBE_TEST) {
        Ok(tags::IPC_PROBE_STARTED) => serve(),
        _ => setup_failed("ipc_probe: handshake with sample-service"),
    }
}
