//! Service protocol constants and helpers for Fjell OS user-space services (the SDK is `fjell-sdk`).
//!
//! Holds the IPC tags and marker constants, the receive loop (`receive`), the restart policy (`restart`), boot state, and helpers for IPC and debug output.

#![no_std]

pub mod receive;
pub mod restart;

/// **What `bootctl` answers to `BOOT_PENDING_QUERY`** (RFC-0.57-007 D3, corrected by Amendment 2 A3): the slot the boot is running, **this boot's health
/// verdict**, and whether the slot is still on trial.
///
/// The verdict is *not decided*, *passed* or *failed*, and it belongs to **one boot**: `bootctl` keeps it in memory, never in the boot-control block. It is
/// **not** whether the slot is confirmed. A block starts with slot A confirmed, and a slot confirmed in an earlier boot stays so, so "confirmed" is true
/// before any check has run; the first version of this reply carried it and the display said *Ok* at line 228 of a log whose health check passed at
/// line 353, and kept *Ok* in a boot whose health check failed. A failure is final for the boot: no later pass clears it.
///
/// The reply used to carry the state in the **label's high bits** (`BOOT_STATE_REPLY | state << 16`). No caller can read that: `sys_ipc_call4` masks
/// a reply label to sixteen bits, so the question could be asked and never answered. The answer is in the **words**, and this module is the one place
/// that writes it and reads it, so the two ends cannot disagree.
///
/// | word | meaning |
/// |---|---|
/// | `w0` | verdict of this boot: `0` not decided yet, `1` passed, `2` failed |
/// | `w1` | slot: `0` A, `1` B, `usize::MAX` none (the block's active slot is not a slot) |
/// | `w2` | on trial: `0` no, `1` yes -- the slot is active and not confirmed, so a failure would roll it back |
///
/// [`decode`] refuses a value it does not know in any of the three.
pub mod boot_state {
    use super::tags::BOOT_STATE_REPLY;

    /// An A/B slot.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Slot {
        A,
        B,
    }

    /// `bootctl`'s verdict **of this boot**.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Health {
        /// No health verdict has been decided yet: not a failure and not a pass.
        NotDecided,
        /// The boot met its health target and `bootctl` decided so.
        Passed,
        /// The boot failed its health check. **Final for the boot.**
        Failed,
    }

    /// The whole answer.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Reported {
        pub slot: Option<Slot>,
        pub health: Health,
        /// The slot is active and not confirmed: a failure would roll it back.
        pub on_trial: bool,
    }

    const HEALTH_NOT_DECIDED: usize = 0;
    const HEALTH_PASSED: usize = 1;
    const HEALTH_FAILED: usize = 2;
    const SLOT_A: usize = 0;
    const SLOT_B: usize = 1;
    const NO_SLOT: usize = usize::MAX;
    const TRIAL_NO: usize = 0;
    const TRIAL_YES: usize = 1;

    /// The reply's words. The label is [`BOOT_STATE_REPLY`], always.
    pub fn encode(r: Reported) -> [usize; 4] {
        let health = match r.health {
            Health::NotDecided => HEALTH_NOT_DECIDED,
            Health::Passed => HEALTH_PASSED,
            Health::Failed => HEALTH_FAILED,
        };
        let slot = match r.slot {
            Some(Slot::A) => SLOT_A,
            Some(Slot::B) => SLOT_B,
            None => NO_SLOT,
        };
        let trial = if r.on_trial { TRIAL_YES } else { TRIAL_NO };
        [health, slot, trial, 0]
    }

    /// What a reply says, or `None` if it is not a state reply or says something this reader does not know. A caller that gets `None` has **no** answer
    /// and must not make one up.
    pub fn decode(label: u16, words: [usize; 4]) -> Option<Reported> {
        if label != BOOT_STATE_REPLY {
            return None;
        }
        let health = match words[0] {
            HEALTH_NOT_DECIDED => Health::NotDecided,
            HEALTH_PASSED => Health::Passed,
            HEALTH_FAILED => Health::Failed,
            _ => return None,
        };
        let slot = match words[1] {
            SLOT_A => Some(Slot::A),
            SLOT_B => Some(Slot::B),
            NO_SLOT => None,
            _ => return None,
        };
        let on_trial = match words[2] {
            TRIAL_NO => false,
            TRIAL_YES => true,
            _ => return None,
        };
        Some(Reported {
            slot,
            health,
            on_trial,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_answer_reads_back_as_it_was_written() {
            for slot in [Some(Slot::A), Some(Slot::B), None] {
                for health in [Health::NotDecided, Health::Passed, Health::Failed] {
                    for on_trial in [false, true] {
                        let r = Reported {
                            slot,
                            health,
                            on_trial,
                        };
                        assert_eq!(decode(BOOT_STATE_REPLY, encode(r)), Some(r));
                    }
                }
            }
        }

        #[test]
        fn a_reply_that_is_not_a_state_or_not_understood_is_no_answer() {
            let ok = encode(Reported {
                slot: Some(Slot::A),
                health: Health::Passed,
                on_trial: true,
            });
            assert!(decode(BOOT_STATE_REPLY, ok).is_some());
            assert_eq!(
                decode(super::super::tags::REFUSED, ok),
                None,
                "the refusal label"
            );
            assert_eq!(decode(0, ok), None);
            assert_eq!(
                decode(BOOT_STATE_REPLY, [3, 0, 0, 0]),
                None,
                "unknown verdict"
            );
            assert_eq!(decode(BOOT_STATE_REPLY, [0, 2, 0, 0]), None, "unknown slot");
            assert_eq!(
                decode(BOOT_STATE_REPLY, [0, 0, 2, 0]),
                None,
                "unknown trial value"
            );
        }
    }
}

pub mod tags {
    pub const SERVICE_READY: u16 = 0x001;
    pub const SERVICE_HEARTBEAT: u16 = 0x002;
    pub const SERVICE_SHUTDOWN: u16 = 0x003;
    /// The answer to [`SERVICE_SHUTDOWN`]: *I am stopping*, sent before the service exits. It is a named label because the answer to a
    /// request used to be a bare `0`, which three other things also meant (RFC-0.57-008 R2).
    pub const SERVICE_STOPPING: u16 = 0x004;
    pub const CONFIG_VALIDATE: u16 = 0x010;
    pub const CONFIG_VALIDATED: u16 = 0x011;
    pub const CONFIG_INVALID: u16 = 0x012;
    pub const CONFIG_GET: u16 = 0x013;
    pub const CAP_REQUEST: u16 = 0x020;
    pub const CAP_GRANTED: u16 = 0x021;
    pub const CAP_DENIED: u16 = 0x022;
    /// `fjell-neg-test` and `init` → `fjell-cap-broker`: revoke the lease in word 0, which the broker granted (RFC-0.45-002 R7). Answered by
    /// [`CAP_REVOKED`] or [`REFUSED`]. It lived as a private constant in the broker and a second one in `neg-test` (RFC-0.57-008 R7).
    pub const CAP_REVOKE: u16 = 0x023;
    /// `fjell-cap-broker` carried out a `CAP_REVOKE`: **word 0 is the lease's new epoch** (RFC-0.57-008 A3; it used to be the reply's label).
    pub const CAP_REVOKED: u16 = 0x024;
    /// The one label a service answers with to say *I refused this*, when no more specific label of its protocol says it (RFC-0.57-008 A3).
    /// It used to be `usize::MAX`, which is not a label. Nothing else uses `0xFFFF`: a caller that wants to know whether it was refused compares
    /// the label with this, and a caller that wants to know whether it succeeded compares it with the label of the success it expects, never with
    /// "not this".
    pub const REFUSED: u16 = 0xFFFF;
    pub const AUDIT_EVENT: u16 = 0x030;
    pub const AUDIT_DRAIN_READY: u16 = 0x031;
    pub const SM_START_SERVICE: u16 = 0x040;
    pub const SM_STOP_SERVICE: u16 = 0x041;
    pub const SM_STATUS_QUERY: u16 = 0x042;
    pub const SM_STATUS_REPLY: u16 = 0x043;
    pub const SM_CORE_TARGET_READY: u16 = 0x044;
    /// RFC-0.33-001 D9: `init` tells `service-manager` a task it just spawned
    /// is required for boot health, and which task handle to watch. Word 0:
    /// the image id. Word 1: the task handle (`init` has both immediately
    /// after `sys_task_spawn`, before the task ever runs — no race with the
    /// task's own `SERVICE_READY`). Accepted only from `init`, by the
    /// kernel-attested sender identity: a required entry drives whether
    /// `bootctl` resets, so nothing else may create one.
    ///
    /// One-way `sys_ipc_send` cannot carry a payload word (see
    /// `BOOT_HEALTH_OK`'s doc comment for why), so this needs a real
    /// word-carrying send — `fjell_syscall::sys_ipc_send_words`.
    pub const SM_REGISTER_REQUIRED: u16 = 0x045;
    pub const BOOTSTRAP_COMPLETE: u16 = 0x100;
    /// The answer to [`BOOTSTRAP_COMPLETE`] when `fjell-cap-broker` has gone from *Bootstrap* to *Enforcing*. A refusal (the sender is not `init`,
    /// or the broker already enforces) is [`REFUSED`]. `init` prints "M4: cap-broker Enforcing" only on this label (RFC-0.57-008 R2, R3).
    pub const BOOTSTRAP_ENFORCING: u16 = 0x101;
    // ── RFC 057 / RFC-0.33-001: bootctl protocol ─────────────────────────────
    //
    // The one protocol `bootctl` speaks. 0x071 and 0x072 were `BOOT_CONFIRM` and
    // `BOOT_ROLLBACK`: commands that had the *sender* decide the outcome, and that
    // nothing ever sent. A reporter reports; `bootctl` decides. The numbers are
    // left unused, not reassigned.
    /// A question with no payload: what slot is the boot running, and has `bootctl` decided it is good? Answered by [`BOOT_STATE_REPLY`] with the
    /// answer **in the words** (see [`super::boot_state`]), or refused ([`REFUSED`]) when `bootctl` has no block to answer from.
    pub const BOOT_PENDING_QUERY: u16 = 0x070;
    /// The answer to [`BOOT_PENDING_QUERY`]. Its label is this tag and nothing else: the state used to ride in the label's high bits, which no caller
    /// could read (RFC-0.57-007 D3).
    pub const BOOT_STATE_REPLY: u16 = 0x073;
    /// The boot met its health target. Accepted only from `service-manager`,
    /// by the kernel-attested sender identity.
    ///
    /// RFC-0.33-001 D9 correction: this and `BOOT_HEALTH_FAILED` were one tag
    /// (`BOOT_HEALTH_REPORT`) carrying the verdict in a data word, until
    /// building the sender showed that word could never arrive. A one-way
    /// `sys_ipc_send` goes through the kernel's `build_msg`, which masks the
    /// label to 16 bits and reads a word count from bits it never set, so the
    /// data word was always `0` regardless of what the sender put there —
    /// `sys_ipc_reply`'s reply-label path is the one that survives unmasked
    /// (`BOOT_STATE_REPLY` once relied on exactly that difference, and
    /// RFC-0.57-007 moved its state into words), and this is not a reply. Two tags carry the verdict in the
    /// label itself, which every other two-outcome protocol here already does
    /// (`CONFIG_VALIDATED`/`CONFIG_INVALID`, `CAP_GRANTED`/`CAP_DENIED`).
    pub const BOOT_HEALTH_OK: u16 = 0x074;
    /// The boot did not meet its health target. Same sender restriction as
    /// [`BOOT_HEALTH_OK`].
    pub const BOOT_HEALTH_FAILED: u16 = 0x075;
    /// RFC-0.35-001 R7 (E-072/E-070's sibling line): a test probe, not a
    /// real staging command — "try to set the *active* slot as its own
    /// candidate" always exercises `BootControlBlock::set_candidate`'s
    /// `ActiveSlot` refusal (ADR-0009: an update stages to the *inactive*
    /// slot). No payload; `bootctl` reads its own `active()`, not a word a
    /// caller could misreport.
    pub const BOOT_PROBE_ACTIVE_SLOT_WRITE: u16 = 0x076;
    /// Reply: the probe got exactly the `ActiveSlot` refusal it exists to
    /// demonstrate. Any other outcome (success, or a different error) is a
    /// generic refuse ([`REFUSED`]), not this tag — this is a check, not a
    /// status word.
    pub const BOOT_ACTIVE_SLOT_WRITE_REJECTED: u16 = 0x077;
    /// Reply to [`BOOT_PROBE_ACTIVE_SLOT_WRITE`]: **`init` has not yet told `bootctl` what the boot found**, so there is no block to probe *yet*. It is
    /// the one answer that means "ask again": the other reasons there is no block (`init` found no usable mirror, or the block it handed over cannot be
    /// booted) are final and are answered [`REFUSED`], so a caller can tell *not yet* from *never*. Before this tag both were `REFUSED`, and a caller that
    /// waited for the first could not stop waiting for the second.
    pub const BOOT_NOT_TOLD_YET: u16 = 0x086;
    /// Reply to [`BOOT_PROBE_ACTIVE_SLOT_WRITE`]: **there is a usable block and it did not refuse with `ActiveSlot`** -- the write was accepted, or
    /// refused for another reason. The protection the probe exists to show was not shown, so it is not [`REFUSED`], which a caller reads as "this
    /// boot has no block to probe" and passes over.
    pub const BOOT_ACTIVE_SLOT_WRITE_NOT_REJECTED: u16 = 0x087;
    /// RFC-0.51-001 D9/D11: `service-manager` tells `bootctl` that it **restarted** a required service. Sent **beside** the health verdict, never
    /// in place of it: a restart that succeeds must not preempt `BOOT_HEALTH_FAILED` (a service that restarts cleanly and is still broken would
    /// silently disable A/B rollback, which is the last recoverable step the system has). Word 0: the image id. Word 1: the restart number
    /// within the current window. Word 2: the budget. `bootctl` records and prints it; it decides nothing on it. Accepted only from
    /// `service-manager`, by the kernel-attested sender identity. **Answered** (RFC-0.55-003 round 2): `BOOT_RESTART_RECORDED` or
    /// `BOOT_RESTART_REFUSED`.
    pub const BOOT_SERVICE_RESTARTED: u16 = 0x078;
    /// RFC-0.55-001 R7: `init` tells `bootctl` what it found in the boot-control region
    /// (`fjell_upgrade_format::BootHandover`), framed as `chunked` frames a message: `BEGIN` (word 0: the length), `CHUNK`s,
    /// `COMMIT`. **Accepted only from `init`**, by the kernel-attested sender identity, and once. Until it has been accepted
    /// `bootctl` gives no A/B answer. The reply to `COMMIT` is `BOOT_HANDOVER_ACCEPTED`; every other outcome of any of the
    /// three is `BOOT_HANDOVER_REFUSED`, except a `BEGIN` or `CHUNK` taken, which is `BOOT_HANDOVER_ACK`.
    pub const BOOT_HANDOVER_BEGIN: u16 = 0x079;
    pub const BOOT_HANDOVER_CHUNK: u16 = 0x07A;
    pub const BOOT_HANDOVER_COMMIT: u16 = 0x07B;
    pub const BOOT_HANDOVER_ACK: u16 = 0x07C;
    pub const BOOT_HANDOVER_ACCEPTED: u16 = 0x07D;
    pub const BOOT_HANDOVER_REFUSED: u16 = 0x07E;
    pub const BOOT_SHUTDOWN: u16 = 0x07F;
    /// The answer to [`BOOT_SHUTDOWN`]: `bootctl` is exiting (RFC-0.57-008 R2; it was a bare `0`).
    pub const BOOT_SHUTTING_DOWN: u16 = 0x085;
    // ── RFC-0.55-003 D5, R5: the health verdict is acknowledged ───────────────────────
    //
    // `BOOT_HEALTH_OK` / `BOOT_HEALTH_FAILED` are now **calls**, and `bootctl` answers with one of these three. Until this line the
    // verdict was one-way, its result thrown away and its sender latched: a verdict `bootctl` could not act on -- because `init` had not yet
    // told it what the boot found -- was lost, and nothing could learn that it had been. Which reply was sent is not decided by the sender's
    // position in the boot order.
    /// The block decided on the verdict (a confirmation, a rollback, or -- the last confirmed slot failing -- a deliberate no change).
    pub const BOOT_HEALTH_DECIDED: u16 = 0x080;
    /// `bootctl` has **no block yet**, so it is holding the verdict and will apply it when `init` tells it what the boot found. Not lost.
    pub const BOOT_HEALTH_HELD: u16 = 0x081;
    /// Not taken, and nothing will be done with it: the sender is not `service-manager`, there is no usable block and will not be one, the
    /// block refused the verdict, or `bootctl` is already holding as many as it can. **The sender must say so**, not discard it.
    pub const BOOT_HEALTH_REFUSED: u16 = 0x082;
    /// RFC-0.55-003 round 2, R2-4: `bootctl`'s answers to `BOOT_SERVICE_RESTARTED`. A restart report is not a verdict -- `bootctl` decides nothing
    /// on it -- but it is still **answered by what became of it**: it was recorded, or it was refused (the sender is not `service-manager`), so a
    /// restart that happened and was not recorded is something the sender can say.
    pub const BOOT_RESTART_RECORDED: u16 = 0x083;
    /// The report was **not** recorded. See [`BOOT_RESTART_RECORDED`].
    pub const BOOT_RESTART_REFUSED: u16 = 0x084;

    // `verifyd` has no request (RFC-0.57-002 Amendment 4, E-191): it answers every one `REFUSED`. Its `VERIFY`, `VERIFY_OK` and `VERIFY_FAIL`
    // (0x0010..0x0012) are removed; the next verification is built with its caller and a signature it accepts.

    /// `driver-uart` posts one received console byte to `init`: **word 0 is the byte**. (It was the label: the byte value was the whole
    /// tag, so any byte was also a label a receiver might read as a protocol, RFC-0.57-008 A3.)
    pub const UART_BYTE: u16 = 0x090;

    // ── RFC 042: neg-test IPC protocol ───────────────────────────────────────
    /// Sent by neg-test to a helper service: "bind lease_id (in w0) to your
    /// endpoint cap and block in ipc_recv so we can test revocation wakeup."
    pub const BIND_LEASE_FOR_IPC_TEST: u16 = 0x060;
    /// Sent by neg-test (as server): bind lease_id (w0) to a copied endpoint
    /// cap (slot 6) and immediately call neg-test back on that leased cap.
    /// Demonstrates BLOCKED_CALL_WAKES and LATE_REPLY_REJECTED in one exchange.
    pub const BIND_LEASE_AND_CALL_BACK: u16 = 0x061;
    /// The reply to [`BIND_LEASE_AND_CALL_BACK`] and [`BIND_LEASE_FOR_IPC_TEST`]: **word 0 is the lease id** the helper created (RFC-0.57-008
    /// A3). `neg-test` and `sample-service` each kept a copy of the number (RFC-0.57-008 R7).
    pub const LEASE_REPLY: u16 = 0x1000;
    /// Callback message sent by sample-service back to neg-test.
    pub const CALL_BACK_MSG: u16 = 0x062;
    /// RFC-0.28-003: one-way announcement sent by `sample-service` to
    /// `neg-test` (on the same dedicated object 6, via `SLOT_SAMPLE_EP`'s
    /// `RECV` right) immediately before `sample-service` blocks in
    /// `sys_ipc_recv` on the leased cap. Carries no meaningful payload —
    /// the point is the delivery's kernel-attested sender identity
    /// (`sys_ipc_recv_msg`'s 6th return element), which is how `neg-test`
    /// learns `sample-service`'s real `TaskId` well enough to poll
    /// `sys_task_status` on it, per §4 of the governing RFC's answer
    /// document. Not an announcement of *blocked-ness* (D1 forbids that) —
    /// only of *identity*; the wait itself is still the `sys_task_status`
    /// poll, which starts only after this message is drained.
    pub const IPC_TEST_ABOUT_TO_BLOCK: u16 = 0x063;

    // ── RFC-0.38-003 R4: a call served through the non-blocking receive ──────
    /// Sent by neg-test to a helper service: "call me back on your own
    /// endpoint (object 6) and expect a reply." neg-test then drains that
    /// endpoint with `sys_ipc_try_recv` only and replies — the one place in the
    /// tree where a *call* is dequeued by the non-blocking receive.
    pub const TRY_RECV_CALL_TEST: u16 = 0x064;
    /// The call the helper service makes in answer to `TRY_RECV_CALL_TEST`.
    pub const TRY_RECV_CALL_MSG: u16 = 0x065;
    /// The reply label neg-test sends; the helper service asserts it arrives.
    pub const TRY_RECV_CALL_REPLY: u16 = 0x066;
    /// The helper's answer to [`TRY_RECV_CALL_TEST`], sent before it makes the call it was asked to make (RFC-0.57-008 R2; it was a bare `0`).
    pub const TRY_RECV_CALL_STARTED: u16 = 0x0A1;

    // ── RFC-0.57-008: what a message carries, shown on the running kernel ─────
    /// Sent by neg-test to a helper service: "call me back on your own endpoint (object 6), once for each `IPC_PROBE_*` below, and say what
    /// you received." neg-test serves each call **by hand** -- its own `IpcReply` and `IpcRecv` blocks, because the library's wrappers are
    /// what is *not* under test -- and the helper reads what arrives and prints the marker.
    pub const IPC_PROBE_TEST: u16 = 0x067;
    /// The helper's answer to [`IPC_PROBE_TEST`], sent before the probes begin (RFC-0.57-008 R2; it was a bare `0`).
    pub const IPC_PROBE_STARTED: u16 = 0x0A2;
    /// Probe: neg-test replies with a tag of count zero and sentinels in all four registers. The caller must receive four zeros.
    pub const IPC_PROBE_REPLY_COUNT_ZERO: u16 = 0x068;
    /// Probe: neg-test replies with a tag of count two and four sentinel words. The caller must receive the first two and two zeros.
    pub const IPC_PROBE_REPLY_COUNT_TWO: u16 = 0x069;
    /// Probe: neg-test replies with a tag naming five words (refused), then with a correct reply: the same caller must receive the second.
    pub const IPC_PROBE_REPLY_BAD_COUNT: u16 = 0x06A;
    /// Probe: neg-test replies with a tag claiming a capability (refused), then with a correct reply: the same caller must receive the second.
    pub const IPC_PROBE_REPLY_CLAIMS_CAP: u16 = 0x06B;
    /// Probe: neg-test replies with a tag that sets a reserved bit (32; RFC-0.57-008 R5, refused), then with a correct reply: the same caller must
    /// receive the second.
    pub const IPC_PROBE_REPLY_RESERVED_BITS: u16 = 0x0A3;
    /// Probe: the helper **calls** with three words while neg-test is already waiting in `IpcRecv`; the fourth must arrive zero.
    pub const IPC_PROBE_CALL_WAITING: u16 = 0x06C;
    /// Probe: the helper **calls** with three words before neg-test receives (the call queues); the fourth must arrive zero.
    pub const IPC_PROBE_CALL_LATER: u16 = 0x06D;
    /// Probe: the helper **sends** two words while neg-test is already waiting; the other two must arrive zero.
    pub const IPC_PROBE_SEND_WAITING: u16 = 0x06E;
    /// Probe: the helper **sends** two words before neg-test receives (the message queues); the other two must arrive zero.
    pub const IPC_PROBE_SEND_LATER: u16 = 0x06F;
    /// The label of a correct reply to a probe.
    pub const IPC_PROBE_REPLIED: u16 = 0x0A0;
}

/// The values `neg-test` and `sample-service` agree on for the IPC probes (RFC-0.57-008): two private copies of a number would drift, and a
/// drift here would read as a kernel fault.
pub mod ipc_probe {
    /// Put in all four registers of a hand-issued reply, and in the registers of a hand-issued receive: a word the kernel leaves alone is
    /// seen as one of these, never as zero.
    pub const SENTINELS: [usize; 4] = [0x5E47_0001, 0x5E47_0002, 0x5E47_0003, 0x5E47_0004];
    /// The words the helper sends: three of a call, two of a send. The rest of the four are not sent.
    pub const HELPER_WORDS: [usize; 3] = [0xA1, 0xA2, 0xA3];
    /// Word 0 of the correct reply sent after a refused one (bad count).
    pub const AFTER_BAD_COUNT: usize = 0xB0;
    /// Word 0 of the correct reply sent after a refused one (a capability claimed).
    pub const AFTER_CAP_CLAIM: usize = 0xC0;
    /// Word 0 of the correct reply sent after a refused one (a reserved bit set).
    pub const AFTER_RESERVED_BITS: usize = 0xD0;
    /// The words **the caller** sends in the probes that test what a reply leaves in its registers. Non-zero, and none of them one of
    /// [`SENTINELS`]: a register the kernel did not write on the reply reads back as the caller's own word, and is seen as one (R4). With zeros
    /// going in, a reply that never wrote the unsent registers would read as correct.
    pub const CALLER_WORDS: [usize; 4] = [0xCA11_0001, 0xCA11_0002, 0xCA11_0003, 0xCA11_0004];
}

// ── RFC 019: storaged IPC protocol ────────────────────────────────────────────
/// The capability broker's own rules that are worth testing on the host
/// (RFC-0.45-002 R7). The broker is a bare-metal binary with no host tests, and a rule
/// that only a QEMU boot can exercise is only as strong as the requesters that boot has.
pub mod cap_broker {
    /// Whether a `CAP_REVOKE` for a lease is honoured.
    ///
    /// The broker revokes with its **own** `LeaseAdmin`, which -- unlike a requester's -- can
    /// revoke any lease in the system. So the request is honoured only if **both** hold:
    ///
    /// * the lease is one the broker granted: `grantee` is `Some` (it is in the delegation
    ///   table). A lease the broker did not create is not the broker's to revoke;
    /// * and the sender is that grant's grantee, or `init`.
    ///
    /// Anything else is a confused deputy: a service using the broker to revoke a lease
    /// it has no claim to. `grantee` is the requester `ImageId` recorded at grant time;
    /// `sender` is the kernel-attested `ImageId` of the caller (never the payload).
    pub fn revoke_authorised(grantee: Option<u16>, sender: u16, init: u16) -> bool {
        match grantee {
            Some(g) => sender == g || sender == init,
            None => false,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::revoke_authorised;
        const INIT: u16 = 0;
        const NEG_TEST: u16 = 20;
        const OTHER: u16 = 7;

        #[test]
        fn the_grantee_may_revoke_its_own_grant() {
            assert!(revoke_authorised(Some(NEG_TEST), NEG_TEST, INIT));
        }
        #[test]
        fn init_may_revoke_any_grant() {
            assert!(revoke_authorised(Some(NEG_TEST), INIT, INIT));
        }
        #[test]
        fn another_service_may_not_revoke_someone_elses_grant() {
            assert!(!revoke_authorised(Some(NEG_TEST), OTHER, INIT));
        }
        #[test]
        fn a_lease_the_broker_did_not_grant_is_never_revocable_by_anyone() {
            // Not even init, and not a sender who "matches" nothing: there is no record.
            for sender in [INIT, NEG_TEST, OTHER] {
                assert!(!revoke_authorised(None, sender, INIT), "{sender}");
            }
        }
    }
}

/// **What `service-manager` makes of `bootctl`'s answer to a health verdict** (RFC-0.55-003 D5, R5, negative case 6), where a host test can
/// run it: the reply is read, and a refusal is *said*, never dropped.
pub mod health {
    use super::tags::{BOOT_HEALTH_DECIDED, BOOT_HEALTH_HELD, BOOT_HEALTH_REFUSED};

    /// How the verdict was answered.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Ack {
        /// `bootctl` decided on it.
        Decided,
        /// `bootctl` is holding it until it has a block. Not lost.
        Held,
        /// `bootctl` refused it, and will do nothing with it.
        Refused,
        /// The call itself failed: there was no reply to read.
        NoReply,
        /// A reply that is none of the three; the label is carried.
        Unexpected(u16),
    }

    impl Ack {
        /// Read a reply label (`None`: the call failed).
        pub fn of(reply: Option<u16>) -> Ack {
            match reply {
                None => Ack::NoReply,
                Some(l) if l == BOOT_HEALTH_DECIDED => Ack::Decided,
                Some(l) if l == BOOT_HEALTH_HELD => Ack::Held,
                Some(l) if l == BOOT_HEALTH_REFUSED => Ack::Refused,
                Some(l) => Ack::Unexpected(l),
            }
        }

        /// Whether the verdict is now in `bootctl`'s hands, to be acted on. **Anything else is a verdict nothing will act on**, and is
        /// reported by whoever sent it.
        pub fn taken(self) -> bool {
            matches!(self, Ack::Decided | Ack::Held)
        }

        /// The line for the console, or `None` when `bootctl` decided and has said so itself.
        pub fn said(self) -> Option<&'static str> {
            (self != Ack::Decided).then(|| self.line())
        }

        /// The line that says how the verdict was answered.
        pub fn line(self) -> &'static str {
            match self {
                Ack::Decided => "service-manager: bootctl decided on the health verdict",
                Ack::Held => {
                    "service-manager: bootctl is holding the health verdict until it is told what the boot found"
                }
                Ack::Refused => {
                    "service-manager: bootctl REFUSED the health verdict; nothing will act on it"
                }
                Ack::NoReply => {
                    "service-manager: the health verdict got no reply from bootctl; nothing is known to have acted on it"
                }
                Ack::Unexpected(_) => {
                    "service-manager: bootctl answered the health verdict with a reply that is not one of its three"
                }
            }
        }
    }

    /// How a restart report was answered (RFC-0.55-003 round 2, R2-4). The same shape as [`Ack`], for a report that carries no verdict.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum RestartAck {
        /// `bootctl` recorded it.
        Recorded,
        /// `bootctl` refused it: nothing was recorded.
        Refused,
        /// The call failed: there was no reply to read.
        NoReply,
        /// A reply that is neither of the two.
        Unexpected(u16),
    }

    impl RestartAck {
        /// Read a reply label (`None`: the call failed).
        pub fn of(reply: Option<u16>) -> RestartAck {
            use super::tags::{BOOT_RESTART_RECORDED, BOOT_RESTART_REFUSED};
            match reply {
                None => RestartAck::NoReply,
                Some(l) if l == BOOT_RESTART_RECORDED => RestartAck::Recorded,
                Some(l) if l == BOOT_RESTART_REFUSED => RestartAck::Refused,
                Some(l) => RestartAck::Unexpected(l),
            }
        }

        /// The line for the console, or `None` when `bootctl` recorded it.
        pub fn said(self) -> Option<&'static str> {
            match self {
                RestartAck::Recorded => None,
                RestartAck::Refused => Some(
                    "service-manager: bootctl REFUSED the restart report; the restart happened and was not recorded",
                ),
                RestartAck::NoReply => Some(
                    "service-manager: the restart report got no reply from bootctl; it is not known to have been recorded",
                ),
                RestartAck::Unexpected(_) => Some(
                    "service-manager: bootctl answered the restart report with a reply that is not one of its two",
                ),
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn each_of_the_three_replies_is_read_as_itself() {
            assert_eq!(Ack::of(Some(BOOT_HEALTH_DECIDED)), Ack::Decided);
            assert_eq!(Ack::of(Some(BOOT_HEALTH_HELD)), Ack::Held);
            assert_eq!(Ack::of(Some(BOOT_HEALTH_REFUSED)), Ack::Refused);
        }

        /// **Negative case 6, the sender's half.** A refusal, a call that got no reply and a reply nobody speaks are each *not taken*, and each
        /// has a line to say -- a verdict that was thrown away is not told apart from one that was acted on by anything but this.
        #[test]
        fn a_refusal_is_not_taken_and_is_said() {
            for (reply, taken) in [
                (Some(BOOT_HEALTH_DECIDED), true),
                (Some(BOOT_HEALTH_HELD), true),
                (Some(BOOT_HEALTH_REFUSED), false),
                (None, false),
                (Some(0), false),
                (Some(0xFFFF), false),
            ] {
                let ack = Ack::of(reply);
                assert_eq!(ack.taken(), taken, "{reply:?}");
                assert!(!ack.line().is_empty());
                assert_eq!(ack.said().is_some(), ack != Ack::Decided, "{reply:?}");
            }
        }

        /// **Round 2, R2-4, the sender's half.** A refused restart report, a failed call and a reply nobody speaks each have a line to say; only
        /// *recorded* is quiet.
        #[test]
        fn a_refused_restart_report_is_not_recorded_and_is_said() {
            use super::super::tags::{BOOT_RESTART_RECORDED, BOOT_RESTART_REFUSED};
            assert_eq!(
                RestartAck::of(Some(BOOT_RESTART_RECORDED)),
                RestartAck::Recorded
            );
            assert_eq!(
                RestartAck::of(Some(BOOT_RESTART_REFUSED)),
                RestartAck::Refused
            );
            assert_eq!(RestartAck::of(None), RestartAck::NoReply);
            assert_eq!(RestartAck::of(Some(0)), RestartAck::Unexpected(0));
            assert_eq!(RestartAck::Recorded.said(), None);
            for ack in [
                RestartAck::Refused,
                RestartAck::NoReply,
                RestartAck::Unexpected(0),
            ] {
                assert!(ack.said().is_some(), "{ack:?}");
            }
            assert_ne!(BOOT_RESTART_RECORDED, BOOT_RESTART_REFUSED);
        }

        #[test]
        fn the_three_reply_tags_are_distinct_from_each_other_and_from_the_verdicts() {
            use super::super::tags::*;
            let all = [
                BOOT_HEALTH_DECIDED,
                BOOT_HEALTH_HELD,
                BOOT_HEALTH_REFUSED,
                BOOT_HEALTH_OK,
                BOOT_HEALTH_FAILED,
            ];
            for (i, a) in all.iter().enumerate() {
                for b in &all[i + 1..] {
                    assert_ne!(a, b);
                }
            }
        }
    }
}

pub mod storaged {
    /// Storaged is ready; init may proceed with storage operations.
    pub const READY: u16 = 0x200;
    /// Begin a 512-byte sector write. Data words: `w0` = LBA low 32 bits, `w1` = LBA high
    /// 32 bits, `w2`/`w3` = 0 (see [`begin_words`]). Reply: `WRITE_ACK`.
    pub const WRITE_BEGIN: u16 = 0x201;
    /// One 32-byte chunk of sector data: the four data words `w0..w3`, each little-endian
    /// (see [`chunk_words`]); sixteen of them make a sector. Reply: `WRITE_ACK`.
    pub const WRITE_CHUNK: u16 = 0x202;
    /// Commit the staged write. Reply: WRITE_OK or WRITE_ERR.
    pub const WRITE_COMMIT: u16 = 0x203;
    pub const WRITE_ACK: u16 = 0x204; // ack for BEGIN/CHUNK
    pub const WRITE_OK: u16 = 0x205;
    pub const WRITE_ERR: u16 = 0x206;
    // Read protocol
    pub const READ_BEGIN: u16 = 0x207;
    pub const READ_CHUNK: u16 = 0x208;
    pub const READ_COMMIT: u16 = 0x209;
    pub const READ_ACK: u16 = 0x20A;
    pub const READ_DATA: u16 = 0x20B;
    pub const READ_OK: u16 = 0x20C;
    pub const READ_ERR: u16 = 0x20D;

    // ── Refusals the caller can act on (RFC-0.55-003 R1, R2) ─────────────────────────
    /// `WRITE_BEGIN` refused: **this sender's image may not write that LBA** (or `storaged` has no
    /// session left for it). Nothing is staged, and a `WRITE_COMMIT` that follows writes nothing.
    pub const WRITE_REFUSED: u16 = 0x20E;
    /// `WRITE_CHUNK` or `WRITE_COMMIT` refused: **this sender has no `WRITE_BEGIN` staged** -- it never
    /// sent one, its last was refused or already committed, or the one in flight is another sender's
    /// and is none of its business (E-160).
    pub const WRITE_NOT_STAGED: u16 = 0x20F;

    // ── The write codec (RFC-0.42-003, closes E-105) ──────────────────────────────
    //
    // Both ends of the write protocol go through these functions: `init` encodes with
    // `begin_words` / `chunk_words`, `storaged` decodes with `decode_begin` /
    // `decode_chunk`, and the tests below run one against the other. They exist because
    // the two ends were each written by hand and disagreed by one word -- `storaged`
    // bound the first data word to `_badge` and discarded it -- and the decode lived in
    // a `no_std` binary where a test is coverage no gate can run (E-100's shape).

    /// What `sys_ipc_recv_msg` hands a receiver: the label (`tag`, possibly with the word
    /// count packed above bit 16) and the **four data words**, in that order.
    pub type Recv = (u16, usize, usize, usize, usize);

    // A word is 8 bytes: four of them are the 32-byte chunk, and `lba >> 32` is a real
    // half. Fjell's only target is riscv64gc; this keeps a host build honest.
    const _: () = assert!(core::mem::size_of::<usize>() == 8);

    /// The four data words of a `WRITE_BEGIN` for `lba`: low 32 bits, high 32 bits, 0, 0.
    pub fn begin_words(lba: u64) -> [usize; 4] {
        [(lba & 0xFFFF_FFFF) as usize, (lba >> 32) as usize, 0, 0]
    }

    /// The LBA a received `WRITE_BEGIN` names.
    pub fn decode_begin(r: Recv) -> u64 {
        let (_tag, w0, w1, _w2, _w3) = r;
        (w0 as u64 & 0xFFFF_FFFF) | ((w1 as u64) << 32)
    }

    /// The four data words that carry one 32-byte chunk, each little-endian.
    pub fn chunk_words(bytes: &[u8; 32]) -> [usize; 4] {
        let mut w = [0usize; 4];
        for (i, word) in w.iter_mut().enumerate() {
            let mut b = [0u8; 8];
            b.copy_from_slice(&bytes[i * 8..i * 8 + 8]);
            *word = usize::from_le_bytes(b);
        }
        w
    }

    /// The 32 bytes a received `WRITE_CHUNK` carries.
    pub fn decode_chunk(r: Recv) -> [u8; 32] {
        let (_tag, w0, w1, w2, w3) = r;
        let words = [w0, w1, w2, w3];
        let mut out = [0u8; 32];
        for (i, word) in words.iter().enumerate() {
            out[i * 8..i * 8 + 8].copy_from_slice(&word.to_le_bytes());
        }
        out
    }

    /// Why a sector write to `storaged` did not complete.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum WriteFault {
        /// The call itself failed: no reply to read.
        NoReply,
        /// `storaged` refused the `WRITE_BEGIN`: **this sender's image may not write that LBA** ([`WRITE_REFUSED`]).
        Refused,
        /// `storaged` has no transfer staged for this sender ([`WRITE_NOT_STAGED`]): a `WRITE_CHUNK` or `WRITE_COMMIT` it should not have sent.
        NotStaged,
        /// The device refused the write ([`WRITE_ERR`]).
        Device,
        /// A reply that is none of the protocol's for that message; the tag is carried.
        Unexpected(u16),
    }

    /// **The client side of one sector write**, once: `WRITE_BEGIN`, sixteen `WRITE_CHUNK`s and `WRITE_COMMIT`, **every reply checked** (E-105:
    /// a message that is not acknowledged fails the write). `call` is one call to `storaged` -- a label and four words out, a label and four
    /// words back, `None` if the call itself failed -- so `init`, `bootctl` and a host test all write through the same encoding and the same
    /// checks, and none is a copy of another.
    pub fn write_sector(
        call: &mut dyn FnMut(u16, [usize; 4]) -> Option<(u16, [usize; 4])>,
        lba: u64,
        data: &[u8; 512],
    ) -> Result<(), WriteFault> {
        let mut expect = |label: u16, words: [usize; 4], ok: u16| match call(label, words) {
            None => Err(WriteFault::NoReply),
            Some((tag, _)) if tag == ok => Ok(()),
            Some((WRITE_REFUSED, _)) => Err(WriteFault::Refused),
            Some((WRITE_NOT_STAGED, _)) => Err(WriteFault::NotStaged),
            Some((WRITE_ERR, _)) => Err(WriteFault::Device),
            Some((tag, _)) => Err(WriteFault::Unexpected(tag)),
        };
        expect(WRITE_BEGIN, begin_words(lba), WRITE_ACK)?;
        for chunk in data.chunks_exact(32) {
            let mut bytes = [0u8; 32];
            bytes.copy_from_slice(chunk);
            expect(WRITE_CHUNK, chunk_words(&bytes), WRITE_ACK)?;
        }
        expect(WRITE_COMMIT, [0; 4], WRITE_OK)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// What the kernel delivers to `storaged` when `init` calls with `tag` and `w`.
        fn delivered(tag: u16, w: [usize; 4]) -> Recv {
            (tag, w[0], w[1], w[2], w[3])
        }

        #[test]
        fn an_lba_arrives_as_the_lba_it_was_sent_as() {
            for lba in [
                0u64,
                1,
                65,
                193,
                0xFFFF_FFFF,
                0x1_0000_0000,
                0x1234_5678_9ABC_DEF0,
            ] {
                let r = delivered(WRITE_BEGIN, begin_words(lba));
                assert_eq!(decode_begin(r), lba, "lba {lba:#x} changed in transit");
            }
        }

        #[test]
        fn init_s_own_lba_193_is_not_read_as_sector_zero() {
            // E-105's headline: every write landed at sector 0 because the high word was
            // read where the low word was sent.
            assert_eq!(decode_begin(delivered(WRITE_BEGIN, begin_words(193))), 193);
        }

        #[test]
        fn a_chunk_arrives_whole() {
            let mut bytes = [0u8; 32];
            for (i, b) in bytes.iter_mut().enumerate() {
                *b = 0xA0 + i as u8;
            }
            let r = delivered(WRITE_CHUNK, chunk_words(&bytes));
            assert_eq!(decode_chunk(r), bytes);
        }

        #[test]
        fn no_byte_of_a_chunk_is_lost_or_zeroed() {
            // Of every 32 bytes the caller sends, 32 must be written: change each byte in
            // turn and require the change to arrive (8 were dropped and 8 zeroed).
            for i in 0..32 {
                let mut bytes = [0x11u8; 32];
                bytes[i] = 0xEE;
                let got = decode_chunk(delivered(WRITE_CHUNK, chunk_words(&bytes)));
                assert_eq!(got[i], 0xEE, "byte {i} did not arrive");
                assert_eq!(got, bytes, "chunk differed after changing byte {i}");
            }
        }

        #[test]
        fn a_whole_sector_round_trips() {
            let mut sector = [0u8; 512];
            for (i, b) in sector.iter_mut().enumerate() {
                *b = (i & 0xFF) as u8; // the pattern init writes at LBA 193
            }
            let mut out = [0u8; 512];
            for c in 0..16 {
                let mut chunk = [0u8; 32];
                chunk.copy_from_slice(&sector[c * 32..c * 32 + 32]);
                out[c * 32..c * 32 + 32]
                    .copy_from_slice(&decode_chunk(delivered(WRITE_CHUNK, chunk_words(&chunk))));
            }
            assert_eq!(out, sector);
        }
    }
}

// RFC-0.33-001 D2: the `bootctl` module that stood here (RFC 019 — READY,
// READ_BCB, WRITE_BCB, READ_OK, WRITE_OK, ERR, 0x210–0x215) is retired. It was a
// second protocol for the same service, described a whole-block transfer no
// service implemented and no service called; `bootctl` speaks `tags::BOOT_*`.
// The block is bootctl's private state, not something to carry over IPC.

// ── M8: measuredd IPC protocol ────────────────────────────────────────────────
pub mod measuredd {
    /// Service is ready.
    pub const READY: u16 = 0x300;
    /// Append one measurement event whose subject digest is **not** a full
    /// digest: words[0] = kind<<24|**reserved (zero)**<<16|subject<<8|flags,
    /// words[1] = subject_digest bytes 0-7, words[2] = bytes 8-15 (the rest of
    /// the 32-byte digest is recorded as zero). Used for the three
    /// verification-result events, which remain placeholders (RFC-0.38-001 R7).
    /// A request carries four words and the kind word takes one, so a whole
    /// 32-byte digest cannot ride here — see `APPEND_IMAGE_SET`.
    ///
    /// **The caller does not declare the event's source** (RFC-0.39-001, E-096).
    /// `measuredd` derives it from the kernel-attested sender, and the byte that
    /// used to carry it is reserved: it must be zero, and a non-zero value is
    /// refused rather than quietly overridden. Refusals reply `ERR` with a
    /// `MeasurementError` code in words[0]: `PermissionDenied` (0x06) for an
    /// appender that has no source, `InvalidSource` (0x02) for a non-zero source
    /// byte, `InvalidKind` (0x09) / `InvalidSubject` (0x0A) for a kind or
    /// subject byte that names none, checked in that order.
    /// Reply: APPEND_OK (seq in words[0]) or ERR.
    pub const APPEND_EVENT: u16 = 0x301;
    /// Reply to an append: words[0] = the event's sequence number.
    pub const APPEND_OK: u16 = 0x302;
    /// Get the chain head's digest. Reply: HEAD_REPLY.
    pub const GET_HEAD: u16 = 0x303;
    /// Reply to `GET_HEAD`: words[0..4] = the chain digest, **whole** — all
    /// 32 bytes, little-endian words (RFC-0.38-001 R4, closes E-085). A reply
    /// carries exactly four words, so there is no room for anything else; the
    /// head's sequence number and drop count are `GET_HEAD_STATS`.
    pub const HEAD_REPLY: u16 = 0x304;
    /// Get a specific event by seq.
    pub const GET_EVENT: u16 = 0x305;
    pub const EVENT_REPLY: u16 = 0x306;
    // 0x307..=0x309 were `EXPORT_LOG` / `EXPORT_CHUNK` / `EXPORT_DONE`: a chunked export
    // that replied one chunk (the sequence number) and `EXPORT_DONE`, transferring nothing
    // (E-087). Deleted by RFC-0.44-001 R6, not stubbed -- the way `AUDIT_QUERY` went in
    // RFC-0.35-002 -- because the only consumer of the chain that exists asks for one
    // 32-byte digest (`GET_HEAD`), not a log. The numbers are retired, not reassigned.
    /// Append the boot-time **service image set** measurement: words[0..4] =
    /// the 32-byte set digest, whole (RFC-0.38-001 R2). The classification is
    /// fixed by this operation, not chosen by the caller — kind
    /// `BootEvidenceImported`, source `Kernel`, subject `BootEvidence` — so a
    /// caller cannot label some other digest as the kernel's image set.
    /// `measuredd` takes the digest on the caller's word: only `init` holds a
    /// capability to send this, and what it sends is what the kernel put in
    /// `BootInfo`. RFC-0.39-001: `measuredd` also checks the attested sender is
    /// `init` and replies `ERR` / `PermissionDenied` to anyone else, so the
    /// `Kernel` label cannot be obtained by holding the capability alone.
    /// Reply: APPEND_OK (seq in words[0]) or ERR.
    pub const APPEND_IMAGE_SET: u16 = 0x30A;
    /// Get the chain head's bookkeeping: its sequence number, the number of
    /// events dropped, and the chain's composition. Reply: HEAD_STATS_REPLY.
    pub const GET_HEAD_STATS: u16 = 0x30B;
    /// Reply to `GET_HEAD_STATS`: words[0] = latest_seq (the events appended),
    /// words[1] = dropped, words[2] = the last event's kind, and
    /// **words[3] = the number of events whose digest arrived by
    /// `APPEND_IMAGE_SET`** (RFC-0.39-002 R3).
    ///
    /// words[3] is a **structural** count, deliberately and by name. `measuredd`
    /// cannot look at 32 bytes and know whether they are a hash or a literal, so
    /// it does not report "how many events are real". What it does know is which
    /// path an event came in by: `APPEND_IMAGE_SET`, where the *kernel* computed
    /// the digest and `measuredd` fixed the classification, or `APPEND_EVENT`,
    /// where the appending service supplied the digest (and only 16 of its 32
    /// bytes travel -- E-095). The remainder, `latest_seq - words[3]`, are events
    /// whose digest the appending service supplied; this count does not say, and
    /// cannot say, what those digests are.
    ///
    /// The spare fourth word rather than a new op: a reply carries exactly four
    /// words and this one was unused, so a second round trip would buy nothing.
    pub const HEAD_STATS_REPLY: u16 = 0x30C;
    pub const ERR: u16 = 0x30F;

    // A message carries four machine words. On this 64-bit target that is
    // exactly 32 bytes, one whole digest; the conversion below is only
    // well-defined there, so refuse to build anywhere else.
    const _: () = assert!(usize::BITS == 64);

    /// A 32-byte digest as the four words a message carries: word `i` is bytes
    /// `8i..8i+8`, little-endian. The one definition `init`, `measuredd` and
    /// `diagnosticsd` share, so the writer and the reader of a digest cannot
    /// disagree about its word order.
    pub fn digest_to_words(d: &[u8; 32]) -> [usize; 4] {
        let mut w = [0usize; 4];
        for (i, word) in w.iter_mut().enumerate() {
            let mut b = [0u8; 8];
            b.copy_from_slice(&d[i * 8..i * 8 + 8]);
            *word = u64::from_le_bytes(b) as usize;
        }
        w
    }

    /// The inverse of [`digest_to_words`].
    pub fn words_to_digest(w: [usize; 4]) -> [u8; 32] {
        let mut d = [0u8; 32];
        for (i, word) in w.iter().enumerate() {
            d[i * 8..i * 8 + 8].copy_from_slice(&(*word as u64).to_le_bytes());
        }
        d
    }

    /// One consistent reading of `measuredd`'s chain (RFC-0.40-001 R4).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ChainReading {
        /// The chain head, whole.
        pub head: [u8; 32],
        /// Events the chain had appended (`HEAD_STATS_REPLY` word 0).
        pub events: u64,
        /// Of those, how many arrived by `APPEND_IMAGE_SET` -- the path where the
        /// kernel produced the digest (word 3). A structural count; see
        /// `HEAD_STATS_REPLY`.
        pub kernel_digested: u64,
    }

    /// Read the chain's head and its composition **as one moment**, through a
    /// `CALL` capability to `measuredd` at `ep`, or `None` if it cannot be read.
    ///
    /// The head and the counts are separate calls, and an append between them would
    /// pair a head with another moment's counts. So the statistics are read before
    /// and after the head and must be identical; if the chain moved, the reading
    /// is retried a few times and then **abandoned**. `None` -- never a stale
    /// head, never a zero one -- is what a caller must turn into "unavailable".
    ///
    /// Shared by `diagnosticsd` (the bundle) and `attestd` (the signed record) so
    /// the two cannot come to read the chain differently.
    pub fn read_chain(ep: u32) -> Option<ChainReading> {
        fn stats(ep: u32) -> Option<(u64, u64)> {
            let (label, w) = fjell_syscall::sys_ipc_call4(ep, GET_HEAD_STATS, [0; 4]).ok()?;
            (label == HEAD_STATS_REPLY).then_some((w[0] as u64, w[3] as u64))
        }
        for _attempt in 0..4 {
            let before = stats(ep)?;
            let (label, words) = fjell_syscall::sys_ipc_call4(ep, GET_HEAD, [0; 4]).ok()?;
            if label != HEAD_REPLY {
                return None;
            }
            if stats(ep)? != before {
                continue; // the chain moved under us; read it again
            }
            let (events, kernel_digested) = before;
            // A chain cannot have kernel-digested more events than it holds.
            if kernel_digested > events {
                return None;
            }
            return Some(ChainReading {
                head: words_to_digest(words),
                events,
                kernel_digested,
            });
        }
        None
    }
}

// ── M8: attestd IPC protocol ──────────────────────────────────────────────────
pub mod attestd {
    pub const READY: u16 = 0x310;
    /// Generate a local attestation record. **Takes no words** (RFC-0.40-001): the
    /// record's measurement section is read from `measuredd` by `attestd` itself,
    /// and a non-zero word is refused with `ERR` rather than ignored.
    pub const GENERATE: u16 = 0x311;
    pub const GENERATED: u16 = 0x312;
    /// Verify the latest record.
    pub const VERIFY_LATEST: u16 = 0x313;
    pub const VERIFY_OK: u16 = 0x314;
    pub const VERIFY_FAIL: u16 = 0x315;
    // 0x316..=0x318 were `EXPORT` / `EXPORT_CHUNK` / `EXPORT_DONE`: the handler replied
    // `EXPORT_DONE` having sent no chunk at all (E-120). Deleted by RFC-0.44-001 R6; the
    // consumer, once identified (`diagnosticsd`'s bundle), wants 32 bytes, not the record.
    // The numbers are retired, not reassigned.

    /// Ask for the digest of the last record `attestd` generated (RFC-0.44-001 R3).
    /// Takes no words. Needs a `CALL` capability (the reply uses `sys_ipc_reply`, which
    /// needs the reply edge only an `IpcCall` creates). Reply: `LATEST_DIGEST_REPLY` or
    /// `NO_RECORD`.
    pub const LATEST_DIGEST: u16 = 0x319;
    /// Reply to `LATEST_DIGEST`: words[0..4] = the `Digest32` of the last
    /// `AttestationRecordV2`, **whole**, in the shared little-endian word order
    /// (`measuredd::words_to_digest`). Sent only for a record that was built, signed and
    /// verified; never for a failed `GENERATE`, and never a zero digest.
    ///
    /// **This is the digest of a record, not a statement that the node is attested.** The
    /// record's claims are mostly placeholders (E-095): a real boot reports `measurement=1`
    /// with every other availability bit `0`. A reader who treats a digest arriving here as
    /// "this node's state has been attested" has read more into it than it says.
    pub const LATEST_DIGEST_REPLY: u16 = 0x31A;
    /// Reply to `LATEST_DIGEST` when no record has been generated (or the last
    /// `GENERATE` failed to produce a verified one). A tag of its own, **not a zero
    /// digest**: a caller that cannot tell "none yet" from "here it is" is E-076.
    pub const NO_RECORD: u16 = 0x31B;
    pub const ERR: u16 = 0x31F;
}

// ── M8: recoveryd IPC protocol ────────────────────────────────────────────────
pub mod recoveryd {
    pub const READY: u16 = 0x320;
    /// List snapshots.
    pub const LIST_SNAPSHOTS: u16 = 0x321;
    pub const SNAPSHOT_LIST: u16 = 0x322;
    /// Inspect a slot (words[0] = SlotId).
    pub const INSPECT_SLOT: u16 = 0x323;
    pub const SLOT_INSPECTION: u16 = 0x324;
    /// Inspect latest failure.
    pub const INSPECT_FAILURE: u16 = 0x325;
    pub const FAILURE_SUMMARY: u16 = 0x326;
    /// Enter recovery target (words[0] = reason).
    pub const ENTER_RECOVERY: u16 = 0x327;
    pub const RECOVERY_ENTERED: u16 = 0x328;
    /// Request manual rollback (words[0]=slot, words[1]=reason, words[2]=confirmed).
    pub const SELECT_ROLLBACK: u16 = 0x329;
    pub const ROLLBACK_SELECTED: u16 = 0x32A;
    /// Export diagnostics (words[0] = format).
    pub const EXPORT_DIAGNOSTICS: u16 = 0x32B;
    pub const DIAGNOSTICS_CHUNK: u16 = 0x32C;
    pub const DIAGNOSTICS_DONE: u16 = 0x32D;
    pub const ERR: u16 = 0x32F;
}

// ── RFC 038 (v0.2.0): Service Plane Separation Foundation ────────────────────

/// Service READY protocol (RFC 038 §"Service-ready protocol").
///
/// Every separated service, on start:
/// 1. Performs minimum initialisation.
/// 2. Sends a `READY` message on its private endpoint.
/// 3. Enters its cooperative service loop (RFC 037 shape).
///
/// `service-manager` watches (what it does today is `READY_DEADLINE_YIELDS` in its own `main.rs`):
/// - `READY` messages, counted: it says `READY_ACCEPTED` when [`ready::READY_ACCEPTED_THRESHOLD`] have come.
/// - A service with no `READY` after a deadline counted in **yields**, not milliseconds, is marked timed out and the console says `SVC_START_TIMEOUT`; no audit event is emitted.
/// - A fault reported by the kernel is not part of this protocol (nothing here uses `FAULT_LABEL`).
pub mod ready {
    /// IPC message label for the service READY signal.
    ///
    /// ```text
    /// ipc_send(service_control_ep, label=tags::SERVICE_READY, words=0)
    /// ```
    pub const LABEL: u16 = crate::tags::SERVICE_READY;

    /// Default start timeout in ms (RFC 038 §"Service manifest"). Read only by `ServiceManifestEntry::new`; the manager counts yields.
    pub const START_TIMEOUT_MS: u64 = 1000;

    /// **A claim that a `SERVICE_READY` is somebody else's** (RFC 058, RFC-0.57-012 Part 2). The message may carry, in word 0, the image a sender says it is
    /// reporting for, as that image's id **plus one**: no sender that says nothing sends a word, and a message with no word has word 0 equal to 0, which is
    /// no claim. The kernel names the sender (RFC 055); `service-manager` refuses a message whose claim is not that sender ([`claim_is_true`]).
    pub const fn claim_of(image: u16) -> usize {
        image as usize + 1
    }

    /// Whether a `SERVICE_READY` with word 0 equal to `w0`, sent by the image the kernel names `attested`, is what it says: it makes no claim, or its claim is
    /// the sender itself.
    pub const fn claim_is_true(w0: usize, attested: u16) -> bool {
        w0 == 0 || w0 == attested as usize + 1
    }

    /// Service fault notification label (RFC 038). Nothing sends it or receives it.
    pub const FAULT_LABEL: u16 = 0x050;

    /// Service start timeout notification label (RFC 038). Nothing sends it or receives it.
    pub const TIMEOUT_LABEL: u16 = 0x051;

    // RFC-0.28-001: readiness topology constants (dedicated endpoint
    // objects and CSpace slots) are defined in `fjell_abi::service` rather
    // than here, because kernel-side `spawn.rs` must install these
    // capabilities and the kernel does not depend on this crate.
    // Re-exported here so service-side code has one place to look
    // (`fjell_service_api::ready::*`, matching every other constant in
    // this module) without needing to know that split.
    pub use fjell_abi::service::{
        INIT_RELAY_EP_OBJECT, INIT_RELAY_RECV_SLOT, INIT_RELAY_SEND_SLOT,
        SERVICE_MANAGER_EP_OBJECT, SERVICE_READY_SEND_SLOT,
    };

    /// How many `SERVICE_READY` messages `service-manager` waits for before it says `READY_ACCEPTED`: **the number of images that send one**
    /// (RFC-0.28-001 D3, RFC-0.36-001, E-197). Not a tunable: `tests/ready_count.rs` counts the senders in the tree -- every image whose `main.rs`
    /// sends `tags::SERVICE_READY` -- and fails when this is not that number. It was ten of eleven for a while, because `fleetd` had been added and
    /// nobody counted it.
    pub const READY_ACCEPTED_THRESHOLD: u32 = 10;
}

/// Service lifecycle of RFC 038's design; `fjell-service-manager` does not use this type.
///
/// Matches `fjell_abi::service::ServiceState` at the kernel level but adds
/// the RFC 038-specific states for READY-protocol tracking.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SvcLifecycle {
    /// Service slot is unused.
    Empty = 0,
    /// Spawned; waiting for READY message.
    Spawned = 1,
    /// READY received in time.
    Ready = 2,
    /// Running normally.
    Running = 3,
    /// READY not received before the deadline — start failed.
    StartFailed = 4,
    /// Service faulted after going Ready.
    Faulted = 5,
}

/// Required extraction order for cooperative services (RFC 038 §"Required
/// initial separation order").
///
/// Each entry is a service name. Nothing uses this list, and there are no manifest TOMLs.
pub mod extraction_order {
    pub const ORDER: &[&str] = &[
        "storaged",
        "bootctl",
        "verifyd",
        "upgraded",
        "rootfsd",
        "snapshotd",
    ];
}

/// Manifest entry for a separated service (RFC 038 §"Service manifest").
///
/// Nothing populates these: there is no TOML loader (nothing but this file mentions the type).
#[derive(Clone, Debug)]
pub struct ServiceManifestEntry {
    pub name: [u8; 16], // ASCII null-padded
    pub image_id: u16,
    pub start_timeout_ms: u64,
    pub ready_endpoint: u16, // CSpace slot index of its ready endpoint
}

impl ServiceManifestEntry {
    /// Build a manifest entry with the default timeout.
    pub fn new(name: &[u8], image_id: u16, ready_endpoint: u16) -> Self {
        let mut n = [0u8; 16];
        for (i, &b) in name.iter().enumerate().take(15) {
            n[i] = b;
        }
        ServiceManifestEntry {
            name: n,
            image_id,
            start_timeout_ms: ready::START_TIMEOUT_MS,
            ready_endpoint,
        }
    }
}

// ── RFC 042 (v0.2.0): Negative-test marker constants ─────────────────────────
//
// Each constant is the exact string the relevant service or kernel prints to
// the QEMU serial log when a negative-test scenario is confirmed to behave
// correctly.  The QEMU profiles (`tests/qemu/profiles/*.toml`) list which of them a run must print.
//
// Format: `NEG:<CATEGORY>:<DESCRIPTION>:PASS` (a few differ, and say so in their own docs).
//
// Host tests that exercise the same logic are noted inline where there is one.

pub mod negative_markers {
    // ── capability enforcement ────────────────────────────────────────────────
    /// `require_cap` rejects a capability with the wrong kind.
    pub const CAP_WRONG_KIND: &str = "NEG:CAP:WRONG_KIND_REJECTED:PASS";
    /// `require_cap` rejects a capability with insufficient rights.
    pub const CAP_RIGHTS_DENIED: &str = "NEG:CAP:RIGHTS_DENIED:PASS";
    /// A lease-bound capability is rejected after the lease is revoked.
    pub const CAP_LEASE_REVOKED: &str = "NEG:CAP:LEASE_REVOKED:PASS";
    /// `sys_cap_drop` succeeds even on a revoked capability.
    pub const CAP_DROP_ON_REVOKED: &str = "NEG:CAP:DROP_ON_REVOKED:PASS";
    // ── RFC-0.47-001: one funnel, one order, one error map ────────────────────
    /// A capability that lacks the right **and** carries a revoked lease is refused with
    /// `PermissionDenied`, not `LeaseRevoked`, by `cap_copy`: the right is checked before the lease.
    pub const CAP_RIGHT_BEFORE_LEASE_COPY: &str = "NEG:CAP:RIGHT_BEFORE_LEASE:COPY:PASS";
    /// The same, for `cap_mint`.
    pub const CAP_RIGHT_BEFORE_LEASE_MINT: &str = "NEG:CAP:RIGHT_BEFORE_LEASE:MINT:PASS";
    /// The same, for `cap_inspect`.
    pub const CAP_RIGHT_BEFORE_LEASE_INSPECT: &str = "NEG:CAP:RIGHT_BEFORE_LEASE:INSPECT:PASS";
    /// The same, for `ipc_send`.
    pub const CAP_RIGHT_BEFORE_LEASE_SEND: &str = "NEG:CAP:RIGHT_BEFORE_LEASE:SEND:PASS";
    /// The same, for `ipc_call`.
    pub const CAP_RIGHT_BEFORE_LEASE_CALL: &str = "NEG:CAP:RIGHT_BEFORE_LEASE:CALL:PASS";
    /// The same, for `ipc_try_recv`.
    pub const CAP_RIGHT_BEFORE_LEASE_TRY_RECV: &str = "NEG:CAP:RIGHT_BEFORE_LEASE:TRY_RECV:PASS";
    /// `ipc_recv` and `ipc_try_recv` refuse a capability that is not an `Endpoint` (a `LeaseAdmin`, a
    /// `TaskCreate`, a `TaskControl`, a `Reboot` -- all `object_id` 0 with the `RECV` bit) with `WrongType`
    /// instead of treating its `object_id` as an endpoint (E-129).
    pub const CAP_RECV_REFUSES_NON_ENDPOINT: &str = "NEG:CAP:RECV_REFUSES_NON_ENDPOINT:PASS";
    /// `cap_drop` releases a capability whose lease is revoked (it checks no authority).
    pub const CAP_DROP_RELEASES_REVOKED_LEASE: &str = "NEG:CAP:DROP_RELEASES_REVOKED_LEASE:PASS";
    /// A stale handle is `GenerationMismatch` through the funnel (the one canonical error map).
    pub const CAP_STALE_HANDLE_GENERATION_MISMATCH: &str =
        "NEG:CAP:STALE_HANDLE_GENERATION_MISMATCH:PASS";
    /// Releasing an empty slot: `cap_drop` says `SlotEmpty`, as every other call does (RFC-0.57-012 D13; it said `InvalidCap`, the answer for a
    /// handle that names nothing, and `cap_delete` said `SlotEmpty`).
    pub const CAP_RELEASE_EMPTY_SLOT_ERRORS: &str = "NEG:CAP:RELEASE_EMPTY_SLOT_ERRORS:PASS";
    // ── RFC 050: harness self-check ───────────────────────────────────────────
    pub const HARNESS_CSPACE_LAYOUT_VALID: &str = "NEG:HARNESS:CSpace_LAYOUT_VALID:PASS";

    // ── RFC 049: capability management rights ─────────────────────────────────
    pub const CAP_COPY_WITHOUT_RIGHT: &str = "NEG:CAP:COPY_WITHOUT_RIGHT_REJECTED:PASS";
    pub const CAP_MINT_WITHOUT_RIGHT: &str = "NEG:CAP:MINT_WITHOUT_RIGHT_REJECTED:PASS";
    /// E-214: system call 13 was `cap_revoke`, removed at 0.57 and never given another function. A call
    /// with that number is `UnknownSyscall`.
    pub const CAP_REVOKE_NUMBER_RETIRED: &str = "NEG:CAP:REVOKE_NUMBER_RETIRED:PASS";
    /// RFC-0.57-012 D13: system call 12 was `cap_delete`, removed at 0.57 (it did what `cap_drop` does), and its number is not given to another
    /// function. A call with that number is `UnknownSyscall`.
    pub const CAP_DELETE_NUMBER_RETIRED: &str = "NEG:CAP:DELETE_NUMBER_RETIRED:PASS";
    pub const CAP_INSPECT_WITHOUT_RIGHT: &str = "NEG:CAP:INSPECT_WITHOUT_RIGHT_REJECTED:PASS";

    // ── RFC-0.38-002: binding a lease needs the authority it claims (E-088) ───
    /// Re-binding a capability that is already bound — here to the very lease
    /// it was bound to, which has since been revoked — is refused with
    /// `BadState` (a binding is set once, RFC-0.38-004).
    pub const CAP_REBIND_AFTER_REVOKE_REFUSED: &str = "NEG:CAP:REBIND_AFTER_REVOKE_REFUSED:PASS";
    /// Binding an *unbound* capability to a lease that has been revoked is
    /// refused with `LeaseRevoked` (fail closed: a binding to a `Revoked` lease
    /// is dead on arrival and its only effect is to hide the revocation from
    /// the caller; RFC-0.38-002 R3).
    pub const CAP_BIND_TO_REVOKED_LEASE_REFUSED: &str =
        "NEG:CAP:BIND_TO_REVOKED_LEASE_REFUSED:PASS";
    /// After that refusal the capability still fails the lease check — the
    /// property, as opposed to the return code.
    pub const CAP_REVOKED_STAYS_REVOKED: &str = "NEG:CAP:REVOKED_STAYS_REVOKED:PASS";
    /// A `LeaseAdmin` capability without `LEASE_CREATE` does not authorise
    /// `sys_cap_bind_lease`.
    pub const CAP_BIND_LEASE_WITHOUT_RIGHT: &str = "NEG:CAP:BIND_LEASE_WITHOUT_RIGHT_REJECTED:PASS";
    /// A task holding no `LeaseAdmin` capability at all is refused by
    /// `sys_cap_bind_lease`.
    pub const CAP_BIND_LEASE_WITHOUT_AUTHORITY: &str =
        "NEG:CAP:BIND_LEASE_WITHOUT_AUTHORITY_REJECTED:PASS";
    /// After both refusals a capability whose lease was revoked is still
    /// unusable — a task without `LeaseAdmin` could not revive it by binding it
    /// to another, `Active`, lease.
    pub const CAP_REVOKED_NOT_REVIVED_BY_UNPRIVILEGED_BIND: &str =
        "NEG:CAP:REVOKED_NOT_REVIVED_BY_UNPRIVILEGED_BIND:PASS";

    // ── RFC-0.38-004: a lease binding is set once (E-090) ─────────────────────
    /// A second bind of an already-bound capability, to a *different* `Active`
    /// lease, is refused with `BadState`.
    pub const CAP_SECOND_BIND_REFUSED: &str = "NEG:CAP:SECOND_BIND_REFUSED:PASS";
    /// A second bind to the *same* lease and epoch is refused too — there is no
    /// idempotent exception.
    pub const CAP_SAME_LEASE_REBIND_REFUSED: &str = "NEG:CAP:SAME_LEASE_REBIND_REFUSED:PASS";
    /// After the refusals, revoking the lease the capability was first bound to
    /// still kills it — the property, as opposed to the return codes.
    pub const CAP_ORIGINAL_LEASE_STILL_KILLS: &str = "NEG:CAP:ORIGINAL_LEASE_STILL_KILLS:PASS";

    // ── RFC-0.33-001 D15: the reset mechanism, on its own ────────────────────
    /// `sys_reboot` through a `Reboot`-kind capability minted down to lack the
    /// `REBOOT` right is refused with `PermissionDenied`. The machine reset the
    /// *with*-the-right call causes is never asserted by a marker: the harness
    /// reads it from QEMU's own `SHUTDOWN` event.
    pub const REBOOT_WITHOUT_RIGHT: &str = "NEG:REBOOT:WITHOUT_RIGHT_REFUSED:PASS";

    // ── blocked IPC revocation (RFC 034) ─────────────────────────────────────
    /// A task blocked in `ipc_call` is woken with `LeaseRevoked` when its
    /// endpoint cap's lease is revoked.
    pub const IPC_BLOCKED_CALL: &str = "NEG:IPC:BLOCKED_CALL_WAKES_ON_REVOKE:PASS";
    /// A task blocked in `ipc_recv` is woken with `LeaseRevoked`.
    pub const IPC_BLOCKED_RECV: &str = "NEG:IPC:BLOCKED_RECV_WAKES_ON_REVOKE:PASS";
    /// `ipc_reply` is rejected (silently dropped) when the call's lease
    /// was revoked while the caller was blocked.
    pub const IPC_LATE_REPLY: &str = "NEG:IPC:LATE_REPLY_REJECTED:PASS";
    /// RFC-0.46-003: a `LeaseAdmin` with `LEASE_REVOKE` and scope `Any` but **not** `LEASE_REVOKE_ANY` is
    /// refused `PermissionDenied` revoking a lease it does not own, and the lease's epoch is unchanged.
    pub const LEASE_REVOKE_NOT_OWNER_REFUSED: &str = "NEG:LEASE:REVOKE_NOT_OWNER_REFUSED:PASS";

    // ── lease slots (RFC-0.46-001) ────────────────────────────────────────────
    /// The lease's **epoch**, as `sys_lease_inspect` returns it:
    /// it is in `a1` (status in `a0`), and revoking a lease moves it. Until 0.48 the kernel
    /// wrote the epoch to `a0` and left `a1` alone, so the wrapper returned *the lease id it had passed in* as the epoch, and every
    /// scenario that compared a lease's epoch before and after something compared an id with itself.
    pub const LEASE_INSPECT_REPORTS_EPOCH: &str = "NEG:LEASE:INSPECT_REPORTS_EPOCH:PASS";
    /// More leases are created and revoked than the table has slots, every create succeeds, and a reused slot's `LeaseId` carries a generation above 0. (Before 0.46 the 33rd create failed.)
    pub const LEASE_SLOTS_RECYCLED: &str = "NEG:LEASE:SLOTS_RECYCLED:PASS";
    /// A capability bound to a lease keeps answering `LeaseRevoked` after that lease's slot was reclaimed
    /// and reused -- it is never mistaken for the new incarnation (the ABA the generation exists to prevent).
    pub const LEASE_STALE_BINDING_STAYS_REVOKED: &str =
        "NEG:LEASE:STALE_BINDING_STAYS_REVOKED:PASS";
    /// An owner creating leases is refused exactly `LeaseQuotaExceeded` -- not `NoMemory`, not
    /// `LeaseTableFull` -- before it has taken the table.
    pub const LEASE_OWNER_QUOTA_ENFORCED: &str = "NEG:LEASE:OWNER_QUOTA_ENFORCED:PASS";
    /// While one owner sits at its quota, **another owner's** create still succeeds (the broker grants).
    pub const LEASE_QUOTA_DOES_NOT_STARVE_OTHERS: &str =
        "NEG:LEASE:QUOTA_DOES_NOT_STARVE_OTHERS:PASS";
    /// The request-then-abandon loop 0.45 measured is refused after a bounded number of grants, with the
    /// broker's own reason, and a task's own `sys_lease_create` still succeeds afterwards.
    pub const POLICY_ABANDON_LOOP_BOUNDED: &str = "NEG:POLICY:ABANDON_LOOP_BOUNDED:PASS";
    /// A call dequeued by `sys_ipc_try_recv` can be replied to: the caller is
    /// woken with the reply (RFC-0.38-003 R4, E-089).
    pub const IPC_TRY_RECV_CALL_REPLIED: &str = "NEG:IPC:TRY_RECV_CALL_REPLIED:PASS";

    // ── RFC-0.57-008: a message carries what was sent and nothing else ───────
    /// A reply issued by hand with a count of zero and sentinels in all four registers: the caller received four zeros (criterion 7).
    pub const IPC_REPLY_COUNT_ZERO_GIVES_ZEROS: &str =
        "NEG:IPC:REPLY_COUNT_ZERO_CALLER_GETS_ZEROS:PASS";
    /// A reply with a count of two and four sentinel words: the caller received two and two zeros (criterion 7).
    pub const IPC_REPLY_COUNT_TWO_GIVES_TWO: &str =
        "NEG:IPC:REPLY_COUNT_TWO_CALLER_GETS_TWO_AND_ZEROS:PASS";
    /// A reply whose tag names five words was refused `MsgTooLong` (criterion 8).
    pub const IPC_REPLY_BAD_COUNT_REFUSED: &str = "NEG:IPC:REPLY_BAD_COUNT_REFUSED:PASS";
    /// ... and the correct reply sent after it reached the same caller (criterion 8).
    pub const IPC_REPLY_AFTER_BAD_COUNT_REACHES_CALLER: &str =
        "NEG:IPC:REPLY_AFTER_BAD_COUNT_REACHES_CALLER:PASS";
    /// A reply whose tag claims a capability was refused `MsgTooLong` (criterion 9).
    pub const IPC_REPLY_CLAIMING_CAP_REFUSED: &str = "NEG:IPC:REPLY_CLAIMING_A_CAP_REFUSED:PASS";
    /// ... and the correct reply sent after it reached the same caller (criteria 8, 9).
    pub const IPC_REPLY_AFTER_CAP_CLAIM_REACHES_CALLER: &str =
        "NEG:IPC:REPLY_AFTER_CAP_CLAIM_REACHES_CALLER:PASS";
    /// A call of three words, received by a task already waiting / by a task that came later: the fourth word arrived zero (criterion 3).
    pub const IPC_UNSENT_ZERO_CALL_WAITING: &str =
        "NEG:IPC:UNSENT_WORD_ZERO:CALL:RECEIVER_WAITING:PASS";
    pub const IPC_UNSENT_ZERO_CALL_LATER: &str =
        "NEG:IPC:UNSENT_WORD_ZERO:CALL:RECEIVER_LATER:PASS";
    /// A send of two words, received by a task already waiting / by a task that came later: the other two arrived zero (criterion 3).
    pub const IPC_UNSENT_ZERO_SEND_WAITING: &str =
        "NEG:IPC:UNSENT_WORD_ZERO:SEND:RECEIVER_WAITING:PASS";
    pub const IPC_UNSENT_ZERO_SEND_LATER: &str =
        "NEG:IPC:UNSENT_WORD_ZERO:SEND:RECEIVER_LATER:PASS";
    /// A tag naming five words was refused `MsgTooLong` on a send and on a call (criterion 4).
    pub const IPC_FIVE_WORDS_REFUSED_SEND: &str = "NEG:IPC:TAG_NAMING_FIVE_WORDS_REFUSED:SEND:PASS";
    pub const IPC_FIVE_WORDS_REFUSED_CALL: &str = "NEG:IPC:TAG_NAMING_FIVE_WORDS_REFUSED:CALL:PASS";
    /// A tag naming four words was accepted, and the reply came (criterion 4).
    pub const IPC_FOUR_WORDS_ACCEPTED: &str = "NEG:IPC:TAG_NAMING_FOUR_WORDS_ACCEPTED:PASS";
    /// A tag claiming a capability was refused `MsgTooLong` on a send and on a call (criterion 9; the reply's is `IPC_REPLY_CLAIMING_CAP_REFUSED`).
    pub const IPC_CAP_CLAIM_REFUSED_SEND: &str = "NEG:IPC:TAG_CLAIMING_A_CAP_REFUSED:SEND:PASS";
    pub const IPC_CAP_CLAIM_REFUSED_CALL: &str = "NEG:IPC:TAG_CLAIMING_A_CAP_REFUSED:CALL:PASS";
    /// A tag setting a reserved bit (32-63) was refused `MsgTooLong` on a send and on a call (RFC-0.57-008 R5).
    pub const IPC_RESERVED_BITS_REFUSED_SEND: &str =
        "NEG:IPC:TAG_WITH_RESERVED_BITS_REFUSED:SEND:PASS";
    pub const IPC_RESERVED_BITS_REFUSED_CALL: &str =
        "NEG:IPC:TAG_WITH_RESERVED_BITS_REFUSED:CALL:PASS";
    /// The reply's own: refused, and the reply that follows reaches the same caller (as with a bad count).
    pub const IPC_REPLY_RESERVED_BITS_REFUSED: &str =
        "NEG:IPC:REPLY_WITH_RESERVED_BITS_REFUSED:PASS";
    pub const IPC_REPLY_AFTER_RESERVED_BITS_REACHES_CALLER: &str =
        "NEG:IPC:REPLY_AFTER_RESERVED_BITS_REACHES_CALLER:PASS";
    /// A request no protocol names is answered `REFUSED` -- by `fjell-cap-broker` and by `sample-service` -- not label `0`, which also meant *ok* (RFC-0.57-008 R2).
    pub const IPC_UNKNOWN_REQUEST_REFUSED_CAP_BROKER: &str =
        "NEG:IPC:UNKNOWN_REQUEST_REFUSED:CAP_BROKER:PASS";
    pub const IPC_UNKNOWN_REQUEST_REFUSED_SAMPLE_SERVICE: &str =
        "NEG:IPC:UNKNOWN_REQUEST_REFUSED:SAMPLE_SERVICE:PASS";

    // ── MMIO boundary (RFC 035) ───────────────────────────────────────────────
    /// `sys_mmio_map` rejects a capability of the right kind that holds **no** `MMIO_MAP` right (`PermissionDenied`, from a rights-less `MmioRegion`). It said this
    /// for an `Endpoint`, which is the *kind* check (RFC-0.57-012 Part 2, CHECK-013): see [`MMIO_WRONG_KIND`].
    pub const MMIO_RIGHTS: &str = "NEG:MMIO:RIGHTS_CHECK:PASS";
    /// The kernel answers `sys_cap_inspect` with the kind number each kind has always had, for every kind `neg-test` holds (RFC-0.57-012 criterion 14, E-216).
    pub const CAP_KIND_NUMBERS_READ_BACK: &str = "NEG:CAP:KIND_NUMBERS_READ_BACK:PASS";
    /// `sys_mmio_map` rejects a capability that is not an `MmioRegion` at all (`WrongType`, from an `Endpoint`).
    pub const MMIO_WRONG_KIND: &str = "NEG:MMIO:WRONG_KIND_REFUSED:PASS";
    /// `sys_mmio_map` rejects an out-of-bounds offset+size.
    pub const MMIO_BOUNDS: &str = "NEG:MMIO:BOUNDS_REJECTED:PASS";
    /// `sys_mmio_map` rejects a request that would map into kernel RAM.
    pub const MMIO_RAM_GUARD: &str = "NEG:MMIO:RAM_GUARD_REJECTS:PASS";

    // ── DMA boundary (RFC 036) ────────────────────────────────────────────────
    /// A revoked DMA page was zeroed before it was freed. Since RFC-0.39-004 the
    /// basis is the revoke's own success: `sys_dma_revoke` returns `Ok` only after
    /// unmapping the page, reading the zeroed frame back as zero, and freeing it.
    /// (It used to be a read through the surviving mapping -- the hole itself.)
    pub const DMA_ZEROIZE_ON_EXIT: &str = "NEG:DMA:ZEROIZE_ON_EXIT:PASS";
    /// `sys_dma_revoke` correctly zeroizes and frees the page.
    pub const DMA_REVOKE_EXPLICIT: &str = "NEG:DMA:REVOKE_EXPLICIT:PASS";
    /// `sys_dma_alloc` rejects a capability of the right kind that holds **no** `DMA_ALLOC` right (`PermissionDenied`, from a rights-less `DmaRegion`).
    pub const DMA_RIGHTS: &str = "NEG:DMA:RIGHTS_CHECK:PASS";
    /// `sys_dma_alloc` rejects a capability that is not a `DmaRegion` at all (`WrongType`, from an `Endpoint`).
    pub const DMA_WRONG_KIND: &str = "NEG:DMA:WRONG_KIND_REFUSED:PASS";
    /// `sys_dma_revoke` rejects a capability of the right kind that holds no `DMA_REVOKE` right.
    pub const DMA_REVOKE_RIGHTS: &str = "NEG:DMA:REVOKE_RIGHTS_CHECK:PASS";
    /// Two pages, and a length too large to round to pages, are refused `InvalidArg` by `sys_dma_alloc` (DMA-003, DMA-005); a full table is refused `NoMemory`
    /// and the next allocation succeeds once a region has been revoked. The kernel's own line for the full table (`the DMA table is full for task N: the page at ... was
    /// unmapped (verified) and freed, and the request refused`) is what the profile requires for *unmapped and free again*.
    pub const DMA_ALLOC_LIMITS: &str = "NEG:DMA:ALLOC_LIMITS_REFUSED:PASS";
    /// `sys_audit_drain` refuses an empty slot, a capability of another kind, and an `AuditDrain` capability holding no right.
    pub const AUDIT_DRAIN_REFUSED: &str = "NEG:AUDIT:DRAIN_REFUSED:PASS";
    /// `sys_audit_wait` refuses the same three.
    pub const AUDIT_WAIT_REFUSED: &str = "NEG:AUDIT:WAIT_REFUSED:PASS";
    /// A "got here" marker, not a PASS (RFC-0.39-004 R4): printed immediately
    /// before the task reads through a DMA virtual address it has just revoked.
    /// **The assertion is the kernel's fault line for that read** -- the task
    /// cannot print after taking the fault -- so this marker only establishes that
    /// the read was reached. If the read does *not* fault, the task goes on to
    /// print `NEG:HARNESS:UNEXPECTED_OK`, which every profile treats as a failure.
    pub const DMA_REVOKED_VA_READ_ATTEMPTED: &str = "NEG:DMA:REVOKED_VA_READ_ATTEMPTED";

    // ── cap-broker policy (RFC 040) ───────────────────────────────────────────
    /// An unknown service is denied by the default-deny policy.
    pub const POLICY_DEFAULT_DENY: &str = "NEG:POLICY:DEFAULT_DENY:PASS";
    /// A second `BOOTSTRAP_COMPLETE`, to a broker already *Enforcing*, is refused (a request before the start: the host test of `admit`).
    pub const POLICY_BOOTSTRAP_GUARD: &str = "NEG:POLICY:BOOTSTRAP_GUARD:PASS";
    /// An explicit `Deny` rule takes precedence over an `Allow` rule.
    pub const POLICY_DENY_PRIORITY: &str = "NEG:POLICY:DENY_PRIORITY:PASS";
    /// RFC 055: kernel-attested identity prevents spoofing requester id.
    pub const POLICY_IDENTITY_SPOOFING_REJECTED: &str =
        "NEG:POLICY:IDENTITY_SPOOFING_REJECTED:PASS";

    // ── capability installation (RFC-0.45-002, closes E-123) ──────────────────
    /// A request the policy allows is **granted**: the broker created a lease, the kernel
    /// installed an `Endpoint` capability into the requester, and the requester finds it --
    /// the kind is right and it carries exactly the rights asked for (`SEND`, not `RECV`).
    /// RFC 056's own test plan named this and it appears in no source file until now.
    pub const POLICY_GRANT_INSTALLS_USABLE_CAP: &str = "NEG:POLICY:GRANT_INSTALLS_USABLE_CAP:PASS";
    /// **`BROKER-004`'s check**: revoking the lease the broker bound the installed capability
    /// to kills the capability -- its next use is `LeaseRevoked`, and by the rights check
    /// having passed first, the kill is the lease's and not a missing right's.
    pub const POLICY_GRANT_REVOKE_KILLS_CAP: &str = "NEG:POLICY:GRANT_REVOKE_KILLS_CAP:PASS";
    /// The broker refuses to revoke a lease it did not grant (R7): the confused-deputy case
    /// its own `LeaseAdmin` would otherwise open. The lease is untouched.
    pub const POLICY_REVOKE_FOREIGN_LEASE_REFUSED: &str =
        "NEG:POLICY:REVOKE_FOREIGN_LEASE_REFUSED:PASS";
    /// A class the policy *allows* but which has no installable mapping is refused (R6) -- it
    /// no longer falls through to an `Endpoint` install.
    pub const POLICY_UNMAPPED_CLASS_REFUSED: &str = "NEG:POLICY:UNMAPPED_CLASS_REFUSED:PASS";
    /// `sys_cap_install` through a capability that is not a `CapInstall` is refused
    /// `WrongType` -- the syscall is dispatched (it was `UnknownSyscall` before) and
    /// authority is checked first.
    pub const CAP_INSTALL_WITHOUT_AUTHORITY: &str =
        "NEG:CAP_INSTALL:WITHOUT_AUTHORITY_REJECTED:PASS";
    /// `sys_cap_install` through a `CapInstall` capability that **lacks `CAP_INSTALL`** is
    /// refused `PermissionDenied`: the kind is right and the right is absent, so the only
    /// thing that can refuse is the kernel's rights check (the 0.44 item C shape).
    pub const CAP_INSTALL_WITHOUT_RIGHT: &str = "NEG:CAP_INSTALL:WITHOUT_RIGHT_REJECTED:PASS";
    /// `sys_cap_install` through an empty slot is refused `InvalidCap`.
    pub const CAP_INSTALL_EMPTY_SLOT: &str = "NEG:CAP_INSTALL:EMPTY_SLOT_REJECTED:PASS";

    // ── safe user copy (RFC 039) ──────────────────────────────────────────────
    /// `copy_to_user` rejects a null destination pointer.
    pub const USER_COPY_NULL: &str = "NEG:USER_COPY:NULL_REJECTED:PASS";
    /// `copy_to_user` rejects a kernel-space destination address.
    pub const USER_COPY_KERNEL_ADDR: &str = "NEG:USER_COPY:KERNEL_ADDR_REJECTED:PASS";
    /// RFC-0.57-012 D9 (E-213): `audit_drain` into a page that is not there is refused `InvalidAddress`, **once while a record waits and once
    /// while none does**, and the records are still in the ring afterwards.
    pub const USER_COPY_UNMAPPED_PAGE: &str = "NEG:USER_COPY:UNMAPPED_PAGE_REJECTED:PASS";
    /// ... into a page of the program's own code (mapped, and not writable) is refused `PermissionDenied`, in the same two states.
    pub const USER_COPY_NON_WRITABLE: &str = "NEG:USER_COPY:NON_WRITABLE_REJECTED:PASS";
    /// ... into the registers of the serial port (in every program's table, kept from it by the missing right for user mode alone) is refused
    /// `PermissionDenied`, in the same two states.
    pub const USER_COPY_DEVICE_REGISTERS: &str = "NEG:USER_COPY:DEVICE_REGISTERS_REJECTED:PASS";
    /// ... into a buffer that begins in a good page and ends in one that is not there is refused `InvalidAddress`, in the same two states, and
    /// **no record is taken**: the first record would have fitted.
    pub const USER_COPY_PARTIAL_RANGE: &str = "NEG:USER_COPY:PARTIAL_RANGE_REJECTED:PASS";

    // ── service separation (RFC 038) ──────────────────────────────────────────
    /// Service-manager detects a service that failed to send READY in time.
    pub const SVC_START_TIMEOUT: &str = "NEG:SVC:START_TIMEOUT_DETECTED:PASS";
    /// RFC-0.48-001: a task's **boot lease**, owned by its spawner, is revoked by that spawner through a `LeaseAdmin` that has
    /// `LEASE_REVOKE` and no `LEASE_REVOKE_ANY` -- ownership suffices, no exception right is needed. (The child's own
    /// line, `NEG:BOOTLEASE:CHILD_SEND_REFUSED_LEASE_REVOKED:PASS`, is printed by `svc-timeout`, which depends on no
    /// service-api constants, and is the evidence its boot capability stopped working.)
    pub const BOOTLEASE_OWNER_REVOKE_OK: &str = "NEG:BOOTLEASE:OWNER_REVOKE_OK:PASS";
    /// RFC-0.51-001: the `svc-timeout` child was spawned into a **reused** task slot (its handle's generation is not 0): `neg-test`
    /// spawns and destroys one first, so the next spawn takes that slot. Before 0.51 a task in a reused slot could use none of its
    /// capabilities (`GenerationMismatch` on every handle), which made the child's probe -- and the three profiles that boot it --
    /// fail intermittently, whenever an earlier destroy happened to precede the spawn. With this marker the reuse is **certain**, so the
    /// child's `CHILD_SEND_REFUSED_LEASE_REVOKED` line is evidence it used its capability *from a reused slot*, every boot.
    pub const SVC_CHILD_IN_REUSED_SLOT: &str = "NEG:SVC:TIMEOUT_CHILD_IN_REUSED_SLOT:PASS";
    /// RFC-0.48-001 R4: a task's boot lease is revoked **by the kernel when the task ends** (here: faults), though its owner
    /// -- the spawner -- never revoked it. Without it a lease owned by the spawner outlives its subject and every restart
    /// consumes a slot.
    pub const BOOTLEASE_ENDS_WITH_SUBJECT: &str = "NEG:BOOTLEASE:ENDS_WITH_SUBJECT_FAULT:PASS";
    /// `SVC_READY_ACCEPTED`: `service-manager` counted `ready::READY_ACCEPTED_THRESHOLD` READYs. (`SVC_FAULT`, two below: it detected a fault after READY.)
    pub const SVC_READY_ACCEPTED: &str = "NEG:SVC:READY_ACCEPTED:PASS";
    pub const SVC_UNAUTHORIZED_READY: &str = "NEG:SVC:UNAUTHORIZED_READY_REJECTED:PASS";
    pub const SVC_FAULT: &str = "NEG:SVC:FAULT_DETECTED:PASS";
    /// RFC-0.49-001 D1: after reading a faulted service's verdict and reporting it, `service-manager` **destroyed** the
    /// task (`sys_task_kill`): the kernel took back everything it held and freed the slot.
    pub const SVC_FAULTED_TASK_DESTROYED: &str = "NEG:SVC:FAULTED_TASK_DESTROYED:PASS";
    /// RFC-0.49-001: and the handle it held for that task now names nothing -- `sys_task_status` is `InvalidCap`.
    pub const SVC_DESTROYED_HANDLE_NAMES_NOTHING: &str =
        "NEG:SVC:DESTROYED_HANDLE_NAMES_NOTHING:PASS";
    // ── RFC-0.49-002: `MmioUnmap` (neg-test) ─────────────────────────────────────────────────────────────────────────────
    /// A device page mapped with `sys_mmio_map` was unmapped with `sys_mmio_unmap` (`Ok`).
    pub const MMIO_UNMAP_OK: &str = "NEG:MMIO:UNMAP_OK:PASS";
    /// An address inside a mapping, not its base, is not unmappable (`InvalidArg`): whole mapping only.
    pub const MMIO_UNMAP_INTERIOR_REFUSED: &str = "NEG:MMIO:UNMAP_INTERIOR_ADDRESS_REFUSED:PASS";
    /// A second unmap of the same address finds no record (`InvalidArg`).
    pub const MMIO_UNMAP_TWICE_REFUSED: &str = "NEG:MMIO:UNMAP_TWICE_REFUSED:PASS";
    /// An address that was never mapped finds no record (`InvalidArg`).
    pub const MMIO_UNMAP_NEVER_MAPPED_REFUSED: &str = "NEG:MMIO:UNMAP_NEVER_MAPPED_REFUSED:PASS";
    /// A capability for a **different region** than the mapping's cannot unmap it (`PermissionDenied`).
    pub const MMIO_UNMAP_WRONG_REGION_REFUSED: &str =
        "NEG:MMIO:UNMAP_WITH_ANOTHER_REGIONS_CAPABILITY_REFUSED:PASS";
    /// A capability of the **wrong kind** (an endpoint) cannot unmap (`WrongType`): the funnel, before the record is read.
    pub const MMIO_UNMAP_WRONG_KIND_REFUSED: &str =
        "NEG:MMIO:UNMAP_WITH_AN_ENDPOINT_CAPABILITY_REFUSED:PASS";
    /// A task mapping until refused is refused **`MmioQuotaExceeded`** -- *this owner is at its share*, not `NoMemory` and not
    /// `MmioTableFull` (RFC-0.51-002 D3, E-138) -- before any PTE is written. **This marker used to be `..._TABLE_FULL_REFUSED`
    /// and asserted `NoMemory`: the fixture could only reach the table's bound by filling it, which is the very interference E-138
    /// is.** It now asserts the *share*; the table-full refusal (`MmioTableFull`) needs four owners at their shares, which no one
    /// fixture is, so it is proved by a host test in `fjell-frame-alloc` and **no boot marker for it exists**.
    pub const MMIO_MAP_OWNER_QUOTA_REFUSED: &str = "NEG:MMIO:MAP_REFUSED_AT_OWNER_QUOTA:PASS";
    /// The fixture is at its share and is about to start a peer task (`driver-virtio-net`). The profile requires the peer's own
    /// scan line **between** this line and [`MMIO_QUOTA_PEER_END`] (`expect_observed`) -- a production `sys_mmio_map` succeeded
    /// *while the fixture held its full share*, which is the demonstration (RFC-0.51-002 D5 option P).
    pub const MMIO_QUOTA_PEER_BEGIN: &str = "NEG:MMIO:QUOTA_HELD_PEER_BEGINS";
    /// The peer has exited; the fixture still holds its share.
    pub const MMIO_QUOTA_PEER_END: &str = "NEG:MMIO:QUOTA_HELD_PEER_ENDS";
    /// The peer ran to a clean exit while the fixture held its full share.
    pub const MMIO_PEER_COMPLETED_AT_QUOTA: &str =
        "NEG:MMIO:PEER_COMPLETED_WHILE_OWNER_AT_QUOTA:PASS";
    /// ... and after unmapping what filled it, the same map succeeds again: records are given back.
    pub const MMIO_MAP_TABLE_REUSED: &str = "NEG:MMIO:MAP_SUCCEEDS_AGAIN_AFTER_UNMAP:PASS";
    /// The scenario that unmapped a page and then read through the old address (the `mmio-unmap` profile's last line before the
    /// kernel's own `fault(LoadPageFault)`).
    pub const MMIO_UNMAPPED_VA_READ_ATTEMPTED: &str = "NEG:MMIO:UNMAPPED_VA_READ_ATTEMPTED";
    // ── RFC-0.49-001: the task lifecycle (neg-test, `task-lifecycle` profile) ───────────────────────────────────────────
    /// A task that neither exits nor faults (`svc-timeout`, started and running) was destroyed by a `TASK_KILL` holder, and
    /// its handle then named nothing.
    pub const TASK_HUNG_KILLED: &str = "NEG:TASK:HUNG_TASK_KILLED:PASS";
    /// The next spawn took the **same slot** with the **generation advanced by one**.
    pub const TASK_SLOT_REUSED: &str = "NEG:TASK:SLOT_REUSED_GENERATION_ADVANCED:PASS";
    /// The destroyed task's old handle, used after the slot was reused, reached nothing: `sys_task_status` -> `InvalidCap`.
    pub const TASK_STALE_STATUS_REFUSED: &str = "NEG:TASK:STALE_STATUS_REFUSED_AFTER_REUSE:PASS";
    /// ... and so did `sys_task_kill`: the new occupant cannot be destroyed through its predecessor's handle.
    pub const TASK_STALE_KILL_REFUSED: &str = "NEG:TASK:STALE_KILL_REFUSED_AFTER_REUSE:PASS";
    /// The new occupant is intact: it still answers `sys_task_status` as `Created`.
    pub const TASK_NEW_OCCUPANT_INTACT: &str = "NEG:TASK:NEW_OCCUPANT_INTACT_AFTER_STALE_KILL:PASS";
    /// A task that **died on its own** (`svc-fault`), after its verdict was read, was destroyed -- its handle then names nothing.
    pub const TASK_FAULTED_DESTROYED: &str = "NEG:TASK:FAULTED_TASK_DESTROYED_AFTER_VERDICT:PASS";
    /// A boot task that had **exited cleanly** was destroyed (its corpse removed); its handle names nothing.
    pub const TASK_EXITED_CORPSE_DESTROYED: &str = "NEG:TASK:EXITED_CORPSE_DESTROYED:PASS";
    /// ... and the next spawn took its slot, one generation later.
    pub const TASK_FAULTED_SLOT_REUSED: &str = "NEG:TASK:FAULTED_TASKS_SLOT_REUSED:PASS";
    /// The idle task cannot be destroyed (`PermissionDenied`).
    pub const TASK_KILL_IDLE_REFUSED: &str = "NEG:TASK:KILL_IDLE_REFUSED:PASS";
    /// Control: a `TASK_KILL` capability aimed at an **empty** slot reaches the target lookup and is told `InvalidCap` -- so the
    /// refusal below can only have come from the funnel, which runs first.
    pub const TASK_KILL_CONTROL_REACHES_THE_TARGET: &str =
        "NEG:TASK:KILL_OF_ABSENT_TASK_IS_INVALID_CAP:PASS";
    /// A `TaskControl` capability **without** `TASK_KILL` cannot destroy anything (`PermissionDenied`).
    pub const TASK_KILL_NEEDS_THE_RIGHT: &str =
        "NEG:TASK:KILL_WITHOUT_TASK_KILL_RIGHT_REFUSED:PASS";
    /// A **blocked** task was destroyed and its handle then named nothing; the kernel's own log line for it says no endpoint
    /// queue or reply edge still names the slot.
    pub const TASK_BLOCKED_KILLED: &str = "NEG:TASK:BLOCKED_TASK_KILLED:PASS";
    /// With the table full, the next spawn is refused `TaskTableFull`...
    pub const TASK_TABLE_FULL_REFUSED: &str = "NEG:TASK:TABLE_FULL_REFUSED:PASS";
    /// ... and after destroying every task that filled it, **the same fill succeeds again, three times over**: slots return.
    pub const TASK_EXHAUSTION_SURVIVED: &str = "NEG:TASK:EXHAUSTION_SURVIVED_REUSE:PASS";
    /// RFC-0.36-001 (closes E-075): `service-manager` observed `SERVICE_READY`
    /// from *both* `diagnosticsd` and `secure-transportd` — the two services
    /// whose readiness sends previously went nowhere `service-manager` could
    /// see. `READY_ACCEPTED` alone does not show this: it fires once the
    /// threshold's count of *any* services have reported, and neither of these two
    /// was one of the eight the threshold counted then, before this line. A fix
    /// whose only evidence is that a send no longer targets an empty slot
    /// has not shown the message arriving.
    pub const SVC_FORMERLY_SILENT_READY_OBSERVED: &str =
        "NEG:SVC:FORMERLY_SILENT_READY_OBSERVED:PASS";

    // ── audit evidence (RFC 041) ──────────────────────────────────────────────
    // `AUDIT_EVIDENCE_GAP` and `AUDIT_LEASE_REVOCATION_DECODES` were here until
    // RFC-0.41-001. Both were asserted by `neg-test` draining the ring itself, because
    // `auditd` could see nothing after boot; that no longer works beside a live consumer that competes for the
    // same records, so the properties are now asserted where an operator reads them --
    // in `auditd`'s own output, by the `audit` profile. A marker constant nothing emits
    // would be a claim nothing makes, so they are removed rather than left.

    // ── external interrupt plane (RFC-0.25-001) ───────────────────────────────
    /// `sys_irq_bind` rejects an `Interrupt` capability without `IRQ_BIND`
    /// (Demonstration 4: a boundary is shown to exist by it saying no).
    pub const IRQ_BIND_WITHOUT_RIGHT: &str = "NEG:IRQ:BIND_WITHOUT_RIGHT_REJECTED:PASS";

    // ── the clock (RFC-0.42-002; 0.43 small item 1) ──────────────────────────
    /// `sys_clock_now_ns` is refused without a `Clock` capability carrying `CLOCK_READ`:
    /// through a slot holding no capability at all, and through a capability that holds every
    /// ordinary right but is not a `Clock` (a blanket grant does not confer the clock). It
    /// asserts **denial** and nothing about time (RFC-0.42-002's risk section forbids a
    /// time-dependent assertion in any tier).
    pub const CLOCK_READ_WITHOUT_RIGHT: &str = "NEG:CLOCK:READ_WITHOUT_RIGHT_REJECTED:PASS";

    // ── v0.2 release gate ─────────────────────────────────────────────────────
    /// Printed by nobody, read by no tool and in no profile: the one constant here that is not a marker (v0.2.14's gate, in the history pages).
    pub const V02_RELEASE_GATE: &str = "TEST:V02:PASS";

    // ── the update path (RFC-0.35-001 R7; E-072/E-070's sibling line) ─────────
    // `NEG:UPGRADE:UNSIGNED_RELEASE_REJECTED` and `NEG:UPGRADE:INVALID_SIGNATURE_REJECTED` are removed (RFC-0.57-002 Amendment 4, E-191):
    // they rested on `verifyd`'s `VERIFY`, which refused every signature and so could not tell a verifier from a service that always says no.
    /// `bootctl` refuses `BootControlBlock::set_candidate` into the slot
    /// the system is currently running (ADR-0009).
    pub const UPGRADE_ACTIVE_SLOT_WRITE_REJECTED: &str =
        "NEG:UPGRADE:ACTIVE_SLOT_WRITE_REJECTED:PASS";
    /// A failed health check never confirms the active slot. Printed by
    /// `bootctl` itself — the deciding service — not by a neighbouring
    /// instigator; `health-fail.toml`'s own markers are the instigator's
    /// read for this one.
    pub const UPGRADE_HEALTH_FAILURE_NOT_CONFIRMED: &str =
        "NEG:UPGRADE:HEALTH_FAILURE_NOT_CONFIRMED:PASS";

    // ── RFC-0.37-001: fleetd asks, diagnosticsd answers ──────────────────────
    /// `fleetd` received a real `BUNDLE_READY` reply from `diagnosticsd` — the
    /// instigator's own read. `diagnosticsd`'s own printed flags
    /// (`measurement_head_available=false` and the other three) are the
    /// deciding service's own output for this one, the same split
    /// `health-fail.toml`/`upgrade.toml` already established.
    pub const REMOTE_DIAG_BUNDLE_READY: &str = "NEG:REMOTE_DIAG:BUNDLE_READY:PASS";
    /// `semantic-stream` refused a publish from a program that is not in its table of publishers (RFC-0.57-012 D1). Printed by the
    /// **stream**, at the decision, once for each program that is refused; the `semantic-liar` tier asks for it.
    pub const SEMANTIC_PUBLISH_BY_UNLISTED_REFUSED: &str =
        "NEG:SEMANTIC:PUBLISH_BY_UNLISTED_REFUSED:PASS";
}

// ── RFC v0.4-005: diagnosticsd IPC protocol ───────────────────────────────────
pub mod diagnosticsd {
    /// diagnosticsd is ready (sent to service-manager).
    pub const READY: u16 = 0x400;
    /// Operator requests a bundle be built (w0 = current_tick as u64).
    pub const BUILD_BUNDLE: u16 = 0x401;
    /// Bundle is ready: the reply to `BUILD_BUNDLE` (no word; a bundle holds no audit records).
    pub const BUNDLE_READY: u16 = 0x402;
    /// Operator requests a push to the remote endpoint (w0 = current_tick).
    pub const PUSH: u16 = 0x403;
    /// Push acknowledged: the reply to `PUSH` (no word).
    pub const PUSH_ACK: u16 = 0x404;
    /// Push failed: the reply to `PUSH` (no word).
    pub const PUSH_FAULT: u16 = 0x40F;
    // RFC-0.35-002 (closes E-068): the auditd query sub-protocol that lived
    // here — AUDIT_QUERY/AUDIT_RECORD/AUDIT_STREAM_END — is retracted.
    // `fjell-auditd` never implemented it; `diagnosticsd`'s own loop waiting
    // for a reply that never came could not terminate. Not designed yet,
    // not stubbed here under a different name — see `rfcs/ERRATA.md`'s
    // E-068 entry for what implementing it for real requires.
}

// ── RFC-v0.23-001: ABDD live path IPC protocols ──────────────────────────────
//
// Nodes (`fjell-semantic-format`'s `IntentNode`/`StateNode`/`EventNode`) are
// kilobyte-scale `Copy` types with no pointers, so they are transferred as
// raw bytes in a chunked protocol modelled on `storaged`'s
// `WRITE_BEGIN`/`WRITE_CHUNK`/`WRITE_COMMIT` (see `docs/src/external-design/
// ipc.md`'s bulk-transfer note for why this is a chunking, not a shared-region,
// transfer: no shared-region syscall exists -- `DmaShare` (111), the mechanism that document named, was declared and never
// dispatched, and was retired at 0.49 (RFC-0.49-002 D6); the requirement it stood for is open).
//
// Wire shape, both hops (sample-service -> semantic-stream,
// semantic-stream -> proxy-text):
//   BEGIN(total_bytes, node_kind)      — node_kind: 0=Intent, 1=State, 2=Event
//   CHUNK(b0, b1, b2, b3) × N          — 4 words = 32 bytes per chunk (usize
//                                        is 8 bytes on riscv64gc); the raw
//                                        struct bytes, in order, zero-padded
//                                        in the final chunk
//   COMMIT                             — decode + act; reply OK or ERR
pub mod semantic_stream {
    /// Service is ready.
    pub const READY: u16 = 0x500;
    pub const PUBLISH_BEGIN: u16 = 0x501;
    pub const PUBLISH_CHUNK: u16 = 0x502;
    pub const PUBLISH_COMMIT: u16 = 0x503;
    pub const PUBLISH_OK: u16 = 0x504;
    pub const PUBLISH_ERR: u16 = 0x505;
    /// An ActionRequest submitted by proxy-text for capability-checked
    /// dispatch (words[0]=correlation_id, words[1]=action_id, words[2]=
    /// whatever rights the caller claims to hold). **`words[2]` is not read
    /// by the receiver** (RFC-0.34-004 D1/§A, closes E-059): a payload word
    /// cannot attest to anything, so the authority a dispatch is checked
    /// against comes from the kernel-attested sender's own compiled-in
    /// policy row, never from what a caller sends. The word stays on the
    /// wire — `proxy-text` still sends its own `sys_cap_inspect` reading in
    /// it — so the call shape is unchanged, but it is informational only.
    pub const DISPATCH_ACTION: u16 = 0x50A;
    /// Reply: EventResult as usize (see fjell_semantic_format::EventResult).
    pub const ACTION_RESULT: u16 = 0x50B;
    pub const ERR: u16 = 0x50F;
}

pub mod proxy_text {
    /// Service is ready.
    pub const READY: u16 = 0x510;
    /// Chunked node transfer from semantic-stream — same shape as
    /// semantic_stream::PUBLISH_BEGIN/CHUNK/COMMIT above.
    pub const RENDER_BEGIN: u16 = 0x511;
    pub const RENDER_CHUNK: u16 = 0x512;
    pub const RENDER_COMMIT: u16 = 0x513;
    pub const RENDER_OK: u16 = 0x514;
    pub const ERR: u16 = 0x51F;
}

/// **What `svc-fault` is told to try** (RFC-0.57-012 Part 2, MM-VM-001/003/004, T26). `svc-fault` is started at one of these entry points, prints
/// what it is about to do, does it, and is ended by the kernel with a fault of its own. Entry 0 is the one that the image always had (read address 0).
///
/// The image puts a stub of [`ENTRY_STRIDE`] bytes for each attempt at the start of its code, so the attempt is chosen by the entry address that
/// `sys_task_start` is given. **The kernel's own line names the attempt that ended**: `stval=` in `fault(..)` holds the address in [`Attempt::address`],
/// which is different for each. A wrong offset would end a task with another address, and the profile would not see the line it waits for.
pub mod svc_fault {
    /// Where a service image is loaded (`link.ld`: `BASE_ADDRESS`).
    pub const IMAGE_BASE: usize = 0x0004_0000;
    /// The size of one entry stub in `fjell-svc-fault/src/rt.rs`.
    pub const ENTRY_STRIDE: usize = 0x10;

    /// What a program of user mode tries that it must not be able to do.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Attempt {
        /// Read a page of the kernel (`RAM_BASE`, 0x8000_0000).
        ReadKernel = 1,
        /// Write a page of the kernel.
        WriteKernel = 2,
        /// Jump into the kernel.
        RunKernel = 3,
        /// Write the program's own code, which is mapped to be read and run, not written.
        WriteOwnCode = 4,
        /// Read the page below the program's stack, where nothing is mapped.
        BelowStack = 5,
    }

    pub const ATTEMPTS: [Attempt; 5] = [
        Attempt::ReadKernel,
        Attempt::WriteKernel,
        Attempt::RunKernel,
        Attempt::WriteOwnCode,
        Attempt::BelowStack,
    ];

    impl Attempt {
        /// The entry address to start `svc-fault` at.
        pub const fn entry(self) -> usize {
            IMAGE_BASE + ENTRY_STRIDE * self as usize
        }
        /// The address it touches, **different for each**: the kernel's fault line shows it as `stval=0x..`.
        pub const fn address(self) -> usize {
            match self {
                Attempt::ReadKernel => 0x8000_0000,
                Attempt::WriteKernel => 0x8000_0008,
                Attempt::RunKernel => 0x8000_0010,
                Attempt::WriteOwnCode => IMAGE_BASE + 0x48,
                Attempt::BelowStack => 0x0007_FFF8,
            }
        }
        /// The kind of fault that the kernel names for it.
        pub const fn fault(self) -> &'static str {
            match self {
                Attempt::ReadKernel | Attempt::BelowStack => "LoadPageFault",
                Attempt::WriteKernel | Attempt::WriteOwnCode => "StorePageFault",
                Attempt::RunKernel => "InstructionPageFault",
            }
        }
        /// What `svc-fault` prints before it tries, and what the profile waits for.
        pub const fn said(self) -> &'static str {
            match self {
                Attempt::ReadKernel => "svc-fault: reach: read a page of the kernel",
                Attempt::WriteKernel => "svc-fault: reach: write a page of the kernel",
                Attempt::RunKernel => "svc-fault: reach: jump into the kernel",
                Attempt::WriteOwnCode => "svc-fault: reach: write its own code",
                Attempt::BelowStack => "svc-fault: reach: read the page below its stack",
            }
        }
        /// The marker `neg-test` prints when the task faulted and was destroyed.
        pub const fn marker(self) -> &'static str {
            match self {
                Attempt::ReadKernel => "NEG:MEMORY:KERNEL_READ_FAULTS:PASS",
                Attempt::WriteKernel => "NEG:MEMORY:KERNEL_WRITE_FAULTS:PASS",
                Attempt::RunKernel => "NEG:MEMORY:KERNEL_JUMP_FAULTS:PASS",
                Attempt::WriteOwnCode => "NEG:MEMORY:OWN_CODE_WRITE_FAULTS:PASS",
                Attempt::BelowStack => "NEG:MEMORY:BELOW_STACK_FAULTS:PASS",
            }
        }
    }
}

/// The one message `init` sends `neg-test` (RFC-0.33-001 D17): the console byte
/// `R` was injected, so run the reboot scenario.
pub mod neg_test {
    /// `init` → `neg-test`, one-way, no words. Only ever sent on the endpoint
    /// that is `neg-test`'s alone (`fjell_abi::service::NEG_TEST_EP_OBJECT`).
    pub const RUN_REBOOT: u16 = 0x5F0;
    /// `init` → `neg-test`, one-way, no words (RFC-0.39-004 R4): run the scenario
    /// that revokes a DMA region and then reads through the revoked virtual
    /// address, which must fault. Sent only on the console byte the `dma` profile
    /// injects, so no other profile ever runs it -- and the scenario ends with
    /// `neg-test` taking the fault it is demonstrating.
    pub const RUN_DMA_REVOKED_READ: u16 = 0x5F1;
    /// `init` → `neg-test`, one-way, no words (RFC-0.49-001): run the **task lifecycle** scenario -- kill a hung task, reuse
    /// its slot, refuse the stale handle, fill the task table and survive refilling it. It spawns and destroys tasks until the
    /// table is full, so it runs only on the console byte the `task-lifecycle` profile injects, once `init` has spawned
    /// everything it will spawn; no other profile ever runs it.
    pub const RUN_TASK_LIFECYCLE: u16 = 0x5F2;
    /// `init` → `neg-test`, one-way, no words (RFC-0.49-002): map a device page, unmap it, and **read through the old address**,
    /// which must fault. Sent only on the console byte the `mmio-unmap` profile injects, and the scenario ends with `neg-test`
    /// taking the fault it is demonstrating -- the shape of `RUN_DMA_REVOKED_READ`.
    pub const RUN_MMIO_UNMAPPED_READ: u16 = 0x5F3;
}

// RFC-0.37-001 R2 (closes E-083): `secure-transportd`'s own `SxtTag` enum
// (`crates/services/fjell-secure-transportd/src/channel.rs`) declared these
// five values, and `fjell-diagnosticsd` separately hand-copied the same
// five numbers under its own `SXT_*` names — two independently-kept copies
// of one protocol, the shape RFC-0.36-001 already moved `verifyd`'s
// request tags (since removed, RFC-0.57-002 Amendment 4) out of. Moved here, the single
// declaration both sides now read: `SxtTag`'s eight matching discriminants (five when this was written)
// reference these constants directly rather than repeating the literals,
// and `diagnosticsd` reads the same declaration instead of a second,
// independently hand-kept copy. The other four `SxtTag` variants
// (`AttestPush`, `AttestChallenge`, `FleetEnrollStep`, `Closed`)
// have no second copy anywhere and stay exactly where they are
// (`SxtTag` itself stays in `secure-transportd`'s `channel.rs`).
pub mod sxt {
    pub const OPEN_CHANNEL: u16 = 0x0100;
    pub const OPENED: u16 = 0x0101;
    pub const UPDATE_METADATA_FETCH: u16 = 0x0102;
    pub const UPDATE_METADATA_REPLY: u16 = 0x0103;
    pub const DIAG_PUSH: u16 = 0x0104;
    pub const DIAG_ACK: u16 = 0x0105;
    pub const CLOSE: u16 = 0x0109;
    pub const FAULTED: u16 = 0x010b;
}

// RFC-0.37-001 R3/R6: `fleetd` becomes the node-side endpoint of the
// conversation RFC-v0.8-005 specifies. The trigger is a console byte
// (`init` reads it, like `neg_test::RUN_REBOOT` above), not a real
// `RemoteDiagRequest` arriving over the network — that remains out of
// scope (the governing RFC's own non-goals).
pub mod fleetd {
    /// `init` → `fleetd`, one-way, no words. Only ever sent on the endpoint
    /// that is `fleetd`'s own trigger-receive slot
    /// (`fjell_abi::service::FLEETD_TRIGGER_EP_OBJECT`). Asks `fleetd` to
    /// run its one scenario: ask `diagnosticsd` for a bundle.
    pub const RUN_REMOTE_DIAG: u16 = 0x410;
}

/// The machine's own configuration, read the way any driver reads a device.
///
/// Every QEMU profile boots the same image, so a scenario that must happen in
/// **one** profile only (a reset; a presentation that is not started) cannot be
/// switched by the image. It is switched by what the profile puts on the
/// machine: a virtio device no other profile adds, found by scanning the eight
/// virtio-mmio slots. **Only where the worst case is a presentation that does not
/// start and a console line saying so** (RFC-0.34-001 D10): a trigger for a
/// *reset* must not be a device, because a device survives the reset it causes
/// (RFC-0.33-001 D17, which retired the entropy-device trigger that was here).
/// The probe uses the MMIO capability of region 3 that the caller holds, and
/// **it is the reason `init` holds one** (RFC-0.57-012 D3: a program holds what
/// it uses -- `init` holds that region for this look and for nothing else; the
/// other four are not given to it). It is an input only a profile's QEMU command
/// line controls.
/// Each use is a **test affordance in the shipped image** and is listed in
/// `docs/src/releasing/v1-limitations.md` (today: RFC-0.34-001 D8's).
pub mod machine {
    use fjell_cap::CapHandle;

    const VIRTIO_MAGIC: u32 = 0x7472_6976; // "virt"

    /// Virtio device ids a profile can add to switch a test affordance.
    pub mod virtio_device {
        /// `-device virtio-balloon-device`: `init` does not start `proxy-text`
        /// (RFC-0.34-001 D8, profile `semantic-absent`). Chosen because nothing
        /// else in this system looks for it.
        pub const BALLOON: u32 = 5;
    }

    /// Does the machine carry a virtio device with this device id? `region_3`
    /// is the caller's MMIO-region capability for region 3 (the eight
    /// virtio-mmio slots at `0x1000_1000`).
    pub fn has_virtio_device(region_3: CapHandle, device_id: u32) -> bool {
        let Ok(base) = fjell_syscall::sys_mmio_map(region_3, 0, 0x8000) else {
            return false;
        };
        for slot in 0..8usize {
            let dev = base + slot * 0x1000;
            // SAFETY: category=mmio-access `base` is a fresh mapping of the eight
            // virtio-mmio slots (`sys_mmio_map`, region 3, 0x8000 bytes); each
            // 4-byte-aligned read at offset 0 (magic) and 8 (device id) is inside it.
            let (magic, id) = unsafe {
                // MMIO-ORDER: status_read
                let magic = core::ptr::read_volatile(dev as *const u32);
                // MMIO-ORDER: status_read
                let id = core::ptr::read_volatile((dev + 8) as *const u32);
                (magic, id)
            };
            if magic == VIRTIO_MAGIC && id == device_id {
                return true;
            }
        }
        false
    }
}

/// How a presentation gets its messages from `semantic-stream`
/// (RFC-0.34-001 D8).
///
/// **The stream sends to a presentation once, to wake it, and that send waits.** The kernel has no
/// non-blocking send, a server holds one reply edge rather than several, and a
/// dead receiver never releases a blocked sender, so a stream that pushed messages to a
/// presentation would be one fault away from stalling every publisher
/// (E-058), and the one send it does make can (E-217). The only IPC that never blocks its issuer is a *reply*, so:
///
/// * the presentation **asks** — [`ask`] is a call to the stream, and the
///   stream answers it at once, either with the next message of the oldest
///   queued envelope (the reply's label is `RENDER_BEGIN`/`CHUNK`/`COMMIT`,
///   its four words are that message's) or with [`EMPTY`];
/// * after `EMPTY` the presentation blocks in `recv` on its **own** endpoint
///   and the stream sends it one [`WAKE`] when the next envelope arrives —
///   the one send the stream makes. It blocks until the presentation takes it, so a
///   presentation that does not wait for its wake-up stalls the stream (E-217, accepted).
///
/// Who is asking is never taken from a word: the stream reads the
/// kernel-attested sender identity of the call.
pub mod presentation {
    /// Presentation → stream, a call with no words: "give me my next message".
    pub const NEXT: u16 = 0x520;
    /// Stream → presentation, as the reply: nothing is queued; you are parked.
    pub const EMPTY: u16 = 0x521;
    /// Stream → presentation, one-way, to a parked presentation: there is
    /// something now. Carries nothing; ask.
    pub const WAKE: u16 = 0x522;

    /// The stream's answer to [`ask`].
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Ask {
        /// `tag` is `proxy_text::RENDER_BEGIN`, `RENDER_CHUNK` or
        /// `RENDER_COMMIT`; `words` are that message's four words.
        Message { tag: u16, words: [usize; 4] },
        /// Nothing queued — or the call failed, which is treated the same way:
        /// fail closed into parking rather than spinning.
        Empty,
    }

    /// Ask the stream (through `stream_ep_slot`, a CALL capability) for the
    /// next message. Blocks only until the stream answers, and the stream
    /// answers every `NEXT` immediately.
    pub fn ask(stream_ep_slot: u32) -> Ask {
        // RFC-0.57-008 A7: this was a hand-written `IpcCall` block; it is [`fjell_syscall::sys_ipc_call4`] now.
        match fjell_syscall::sys_ipc_call4(stream_ep_slot, NEXT, [0; 4]) {
            Ok((tag, _)) if tag == EMPTY => Ask::Empty,
            Ok((tag, words)) => Ask::Message { tag, words },
            Err(_) => Ask::Empty,
        }
    }

    /// Reply with a label and four words. RFC-0.57-008 A7: this was a hand-written `IpcReply` block; it is [`fjell_syscall::sys_ipc_reply4`]
    /// now, the one place a reply sets every register the kernel reads.
    pub fn reply4(tag: u16, w0: usize, w1: usize, w2: usize, w3: usize) {
        let _ = fjell_syscall::sys_ipc_reply4(tag, [w0, w1, w2, w3]);
    }
}

/// Chunked byte transfer (RFC-v0.23-001): sends a `Copy`, no-pointer struct's
/// raw bytes as `BEGIN(len)` / `CHUNK(4 words)` x N / `COMMIT`, 32 bytes
/// (4 `usize` words on riscv64gc) per round trip. Modelled on `storaged`'s
/// `WRITE_BEGIN`/`WRITE_CHUNK`/`WRITE_COMMIT` protocol.
///
/// This is a **documented divergence**, not the mechanism
/// `docs/src/external-design/ipc.md` describes for bulk transfer (a
/// capability-granted shared region): no such syscall exists. `DmaShare`
/// (111), the one that document named, was declared and never dispatched
/// and was retired at 0.49 (RFC-0.49-002 D6; the number is not reused).
/// Measured at 0.49: the widest envelope the wire format carries is
/// `MAX_WIRE_BYTES` = 4624 bytes, so one transfer is at most
/// `ceil(4624 / 32)` = 145 chunks, i.e. **147 round trips** with `BEGIN` and
/// `COMMIT`, and **294** for one emission plus one forward hop. This is a
/// demonstration-scale workaround, not a designed transport; the
/// requirement for one is open (see `docs/src/external-design/ipc.md`).
pub mod chunked {
    /// Bytes carried per chunk: 4 `usize` words at 8 bytes each (riscv64gc).
    pub const CHUNK_BYTES: usize = 32;

    /// Blocking 4-word IPC call (`SyscallNumber::IpcCall` = 22), through
    /// [`fjell_syscall::sys_ipc_call4`] (RFC-0.57-008 A7). Returns the reply's label only;
    /// `sys_ipc_call4` returns the reply's four words too,
    /// and this function drops them.
    /// `None` is a call that failed and was not answered.
    ///
    /// Until RFC-0.57-008 A7 this was a hand-written `ecall` block, because
    /// `sys_ipc_call_words` sends only 3 data words. RFC-0.28-002 (E-032) had declared
    /// that block's `a2`-`a5` as `inlateout`, because `sys_ipc_reply` copies all four of
    /// the replier's words into the caller's frame on completion, whatever this call's
    /// own word count; that register contract is now `sys_ipc_call4`'s,
    /// and no assembly is left in this function.
    pub fn ipc_call4(
        ep_slot: u32,
        tag: u16,
        w0: usize,
        w1: usize,
        w2: usize,
        w3: usize,
    ) -> Option<u16> {
        // RFC-0.57-008 A7: this was a hand-written `IpcCall` block, the wrapper's twin. A call that failed has no reply, and is `None`: it used to
        // answer label 0, which a service also used for *ok* and for *I do not know this* (R2).
        fjell_syscall::sys_ipc_call4(ep_slot, tag, [w0, w1, w2, w3])
            .ok()
            .map(|(label, _)| label)
    }

    /// Send `bytes` to `ep_slot` as BEGIN/CHUNK.../COMMIT. Returns the
    /// COMMIT step's reply tag (e.g. `PUBLISH_OK`/`PUBLISH_ERR`), or `None` when that call failed and nobody answered.
    pub fn send(
        ep_slot: u32,
        begin_tag: u16,
        chunk_tag: u16,
        commit_tag: u16,
        bytes: &[u8],
    ) -> Option<u16> {
        send_with(
            |tag, [w0, w1, w2, w3]| ipc_call4(ep_slot, tag, w0, w1, w2, w3),
            begin_tag,
            chunk_tag,
            commit_tag,
            bytes,
        )
    }

    /// [`send`] over any four-word call: the framing itself, which a host test can run
    /// against the receiving end ([`Reassembler`]).
    pub fn send_with(
        mut call: impl FnMut(u16, [usize; 4]) -> Option<u16>,
        begin_tag: u16,
        chunk_tag: u16,
        commit_tag: u16,
        bytes: &[u8],
    ) -> Option<u16> {
        call(begin_tag, [bytes.len(), 0, 0, 0]);
        let mut i = 0;
        while i < bytes.len() {
            let n = (bytes.len() - i).min(CHUNK_BYTES);
            let mut buf = [0u8; CHUNK_BYTES];
            buf[..n].copy_from_slice(&bytes[i..i + n]);
            let w0 = usize::from_le_bytes(buf[0..8].try_into().unwrap());
            let w1 = usize::from_le_bytes(buf[8..16].try_into().unwrap());
            let w2 = usize::from_le_bytes(buf[16..24].try_into().unwrap());
            let w3 = usize::from_le_bytes(buf[24..32].try_into().unwrap());
            call(chunk_tag, [w0, w1, w2, w3]);
            i += n;
        }
        call(commit_tag, [0; 4])
    }

    /// Why the framing was refused. Each variant is a case the receive loop
    /// used to absorb silently (RFC-0.32-002 D3).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum FrameError {
        /// A CHUNK or COMMIT arrived with no BEGIN before it. The buffer may
        /// hold the previous message; it is not offered to the caller.
        NoBegin,
        /// BEGIN declared more bytes than this receiver's buffer holds.
        DeclaredTooLarge,
        /// More chunks arrived than the declared length needs. Previously
        /// these were written past the end and dropped.
        TooManyChunks,
        /// COMMIT arrived before the declared number of bytes did.
        /// Previously the shortfall was read as the previous message's tail.
        ShortMessage,
    }

    /// Chunked-receive framing for one endpoint.
    ///
    /// It holds the length BEGIN declared and counts the bytes that actually
    /// arrive, so `commit` can only ever hand back bytes this message wrote.
    /// That is the whole point: there is no path by which a short or absent
    /// message reaches a caller holding the previous message's bytes, because
    /// `commit` refuses unless the count matches.
    ///
    /// It yields a byte slice, never a typed value — building a type out of
    /// those bytes is the decoder's job, and the decoder can say no.
    pub struct Reassembler<const N: usize> {
        buf: [u8; N],
        /// Bytes BEGIN declared, or `None` when no message is in progress.
        declared: Option<usize>,
        /// Bytes written by CHUNKs since BEGIN, counting the sender's
        /// zero-padding in the final chunk.
        received: usize,
    }

    impl<const N: usize> Default for Reassembler<N> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<const N: usize> Reassembler<N> {
        pub const fn new() -> Self {
            Reassembler {
                buf: [0u8; N],
                declared: None,
                received: 0,
            }
        }

        /// Abandon any message in progress. Called after every COMMIT,
        /// successful or not, so the next message starts clean.
        pub fn reset(&mut self) {
            self.declared = None;
            self.received = 0;
        }

        /// BEGIN: record the declared length instead of discarding it.
        pub fn begin(&mut self, declared_len: usize) -> Result<(), FrameError> {
            self.reset();
            if declared_len > N {
                return Err(FrameError::DeclaredTooLarge);
            }
            self.declared = Some(declared_len);
            Ok(())
        }

        /// CHUNK: 32 bytes into the buffer, refused if they would exceed
        /// what BEGIN declared.
        pub fn chunk(
            &mut self,
            w0: usize,
            w1: usize,
            w2: usize,
            w3: usize,
        ) -> Result<(), FrameError> {
            let declared = self.declared.ok_or(FrameError::NoBegin)?;
            // The sender zero-pads the final chunk, so the last one may run
            // past `declared` but never past the chunk that contains it.
            if self.received >= declared.div_ceil(CHUNK_BYTES) * CHUNK_BYTES {
                return Err(FrameError::TooManyChunks);
            }
            for (i, w) in [w0, w1, w2, w3].iter().enumerate() {
                // A word that straddles the end of the buffer is cut, not dropped: where `N` is not a
                // multiple of 8, the declared bytes can end inside it.
                let at = self.received + i * 8;
                if at < N {
                    let n = (N - at).min(8);
                    self.buf[at..at + n].copy_from_slice(&w.to_le_bytes()[..n]);
                }
            }
            self.received += CHUNK_BYTES;
            Ok(())
        }

        /// COMMIT: the declared bytes, or a refusal. Every byte returned was
        /// written by a CHUNK of this message.
        pub fn commit(&mut self) -> Result<&[u8], FrameError> {
            let declared = self.declared.ok_or(FrameError::NoBegin)?;
            if self.received < declared {
                return Err(FrameError::ShortMessage);
            }
            self.declared = None;
            self.received = 0;
            Ok(&self.buf[..declared])
        }
    }
}

/// v0.7 distributed sync IPC tags (RFC-v0.7.2-001): numbers for `identityd` (no such service), `summaryd` and `syncd`
/// (stubs that do nothing yet). No service uses them (`fjell-sdk` re-exports the module).
/// IPC tags use u16 to fit in the standard packed message tag format.
pub mod v0_7 {
    // identityd tags (0x0700–0x070F)
    pub const IPC_IDENTITY_LOAD: u16 = 0x0700;
    pub const IPC_IDENTITY_PERSIST: u16 = 0x0701;
    pub const IPC_IDENTITY_GET: u16 = 0x0702;

    // summaryd tags (0x0710–0x071F)
    pub const IPC_SUMMARY_MEASURE: u16 = 0x0710;
    pub const IPC_SUMMARY_RELEASE: u16 = 0x0711;
    pub const IPC_SUMMARY_PERSIST: u16 = 0x0712;

    // syncd tags (0x0720–0x072F)
    pub const IPC_SYNC_IMPORT: u16 = 0x0720;
    pub const IPC_SYNC_EXPORT: u16 = 0x0721;
    pub const IPC_SYNC_STATUS: u16 = 0x0722;
}

#[cfg(test)]
mod v07_tag_tests {
    use super::v0_7::*;

    #[test]
    fn identity_tags_stable() {
        assert_eq!(IPC_IDENTITY_LOAD, 0x0700);
        assert_eq!(IPC_IDENTITY_PERSIST, 0x0701);
        assert_eq!(IPC_IDENTITY_GET, 0x0702);
    }

    #[test]
    fn summary_tags_stable() {
        assert_eq!(IPC_SUMMARY_MEASURE, 0x0710);
        assert_eq!(IPC_SUMMARY_RELEASE, 0x0711);
        assert_eq!(IPC_SUMMARY_PERSIST, 0x0712);
    }

    #[test]
    fn sync_tags_stable() {
        assert_eq!(IPC_SYNC_IMPORT, 0x0720);
        assert_eq!(IPC_SYNC_EXPORT, 0x0721);
        assert_eq!(IPC_SYNC_STATUS, 0x0722);
    }

    #[test]
    fn no_tag_overlap() {
        let all = [
            IPC_IDENTITY_LOAD,
            IPC_IDENTITY_PERSIST,
            IPC_IDENTITY_GET,
            IPC_SUMMARY_MEASURE,
            IPC_SUMMARY_RELEASE,
            IPC_SUMMARY_PERSIST,
            IPC_SYNC_IMPORT,
            IPC_SYNC_EXPORT,
            IPC_SYNC_STATUS,
        ];
        // All tags must be unique
        for i in 0..all.len() {
            for j in (i + 1)..all.len() {
                assert_ne!(all[i], all[j], "duplicate tag: {:#06x}", all[i]);
            }
        }
    }
}
