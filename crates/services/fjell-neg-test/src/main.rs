//! v0.2 negative-test service (RFC 042).
//!
//! Exercises each negative-test scenario and prints the corresponding
//! `NEG:*:PASS` marker when the kernel correctly rejects the invalid request.
//!
//! # CSpace layout (set up by `spawn.rs`; the slot constants below are the whole list)
//!
//! | Slot | Cap kind      | Rights           | Purpose                  |
//! |------|---------------|-----------------|--------------------------|
//! | 0    | Endpoint      | ALL              | Own scratch endpoint (triggers: slot 8) |
//! | 1    | AuditDrain    | AUDIT_DRAIN      | User-copy tests (RFC 039)|
//! | 2    | DmaRegion     | DMA_ALLOC+USE+..| DMA revoke test (RFC 036)|
//! | 9    | Interrupt     | IRQ_ACK only     | IRQ rights test (RFC-0.25-001)|
//! | 31   | MmioRegion 0  | ALL              | Bounds test (RFC 035)    |
//!
//! # Test categories covered
//!
//! See `fjell_service_api::negative_markers` for the full marker list.
//! This service emits markers for all scenarios that can be verified
//! from a single user-space service without multi-task coordination.

#![no_std]
#![no_main]
#[cfg(target_arch = "riscv64")]
// its system calls are hand-written RISC-V; CI also type-checks this crate for the host
mod ipc_probe;
mod rt;

use fjell_abi::service::{ImageId, TaskLifecycle};
use fjell_cap::CapHandle;
use fjell_service_api::{negative_markers as M, tags};
use fjell_syscall::{
    ipc_sender_tid, sys_cap_bind_lease, sys_cap_copy, sys_cap_drop as _sys_cap_drop,
    sys_cap_inspect, sys_cap_install, sys_cap_mint, sys_debug_write, sys_debug_writeln,
    sys_dma_alloc, sys_dma_revoke, sys_exit, sys_ipc_call, sys_ipc_call_words, sys_ipc_recv,
    sys_ipc_recv_msg, sys_ipc_send, sys_ipc_try_recv, sys_lease_create, sys_lease_inspect,
    sys_lease_revoke, sys_mmio_map, sys_mmio_unmap, sys_reboot, sys_task_kill,
    sys_task_spawn_leased, sys_task_start, sys_task_status, sys_yield,
};

// ── CSpace slot constants for this service ────────────────────────────────────

const SLOT_OWN_EP: u32 = 0; // Endpoint cap: neg-test's scratch endpoint (NEG_TEST_OWN_EP_OBJECT, RFC-0.41-002)
const SLOT_AUDIT: u32 = 1; // AuditDrain cap
const SLOT_DMA: u32 = 2; // DmaRegion cap
const SLOT_CAP_BROKER: u32 = 3; // Endpoint cap to cap-broker (object 5)
#[allow(dead_code)]
const SLOT_LEASE_ADMIN: u32 = 4;
#[allow(dead_code)]
const SLOT_TASK_CREATE: u32 = 5; // TaskCreate cap (used by sys_task_spawn)
#[allow(dead_code)]
const SLOT_TASK_CONTROL: u32 = 6; // TaskControl cap (used by sys_task_start/status)
const SLOT_SAMPLE_EP: u32 = 7; // Endpoint cap to sample-service (object 6, RFC 042): CALL and SEND, no receive (RFC-0.57-012 D2)
const SLOT_REBOOT: u32 = 16; // Reboot cap, full rights (RFC-0.33-001 D15)
// RFC-0.51-003 / E-129: four **non-endpoint** capabilities that carry `RECV` on purpose, so that the *kind* check is the only thing that can
// refuse a receive on them. (The test used to use the four real management capabilities, which carried `RECV` only because their grants
// were `ALL_NON_META`; a grant now names what it confers, so the real ones carry none and the right check would refuse first.)
const SLOT_RECV_FIXTURE_LEASE_ADMIN: u32 = 44;
const SLOT_RECV_FIXTURE_TASK_CREATE: u32 = 45;
const SLOT_RECV_FIXTURE_TASK_CONTROL: u32 = 46;
const SLOT_RECV_FIXTURE_REBOOT: u32 = 47;
const SLOT_REBOOT_NARROW: u32 = 17; // scratch: the Reboot cap minted down to no REBOOT right
const SLOT_IRQ: u32 = 9; // Interrupt cap, IRQ_ACK only, no IRQ_BIND (RFC-0.25-001)
/// A slot nothing grants and no test uses (0.43 small item 1): `neg-test` holds **no** `Clock`
/// capability, so a clock read through here must be refused. `test_clock_read_without_right`
/// checks that it really is empty before relying on that.
const SLOT_NEVER_GRANTED: u32 = 50;
/// A `Clock`-kind capability holding **no rights** (0.44 small item C; `spawn.rs` slot 15). The
/// kind is right and the right is absent, so the only thing that can refuse a clock read through
/// it is the rights check -- which is what the denial test could not otherwise reach.
const SLOT_CLOCK_NO_RIGHT: u32 = 15;
// One witness of each kind, holding `INSPECT` only (RFC-0.57-012 criterion 14): the kernel is asked the number of the kind.
const SLOT_KIND_AUDIT_DRAIN: u32 = 19;
const SLOT_KIND_DMA_REGION: u32 = 23;
const SLOT_KIND_MMIO_REGION: u32 = 24;
const SLOT_KIND_CLOCK: u32 = 25;
const SLOT_KIND_CAP_INSTALL: u32 = 52;
const SLOT_KIND_TASK_CREATE: u32 = 53;
const SLOT_KIND_TASK_CONTROL: u32 = 54;
const SLOT_KIND_REBOOT: u32 = 55;
const SLOT_KIND_INTERRUPT: u32 = 56;
const SLOT_MMIO_NO_RIGHT: u32 = 48; // MmioRegion, no rights (RFC-0.57-012 Part 2)
const SLOT_DMA_NO_RIGHT: u32 = 49; // DmaRegion, no rights
const SLOT_AUDIT_NO_RIGHT: u32 = 51; // AuditDrain, no rights
/// A `CapInstall`-kind capability holding **no rights** (RFC-0.45-002 R8; `spawn.rs` slot 26).
/// The kind is right and `CAP_INSTALL` is absent, so the only thing that can refuse an install
/// through it is the kernel's rights check. It confers nothing: only the broker holds the right.
const SLOT_INSTALL_NO_RIGHT: u32 = 26;
/// A **second** `LeaseAdmin`, carrying `LEASE_REVOKE_ANY` (RFC-0.46-003; `spawn.rs` slot 27): the one
/// capability in the tree that may revoke a lease its holder does not own. The `ipc` scenarios use it
/// to wake `sample-service`, which is blocked on a lease it owns; slot 4 (`SLOT_LEASE_ADMIN`) has no
/// such right, so the kernel's refusal is demonstrable from this same task.
const SLOT_LEASE_ADMIN_ANY: u32 = 27;
/// Two slots nothing grants (RFC-0.47-001 R11): the subject capability and a destination for copy/mint.
/// `test_right_is_checked_before_the_lease` confirms both are empty before it relies on them.
const SLOT_RIGHTS_SUBJECT: u32 = 60;
const SLOT_RIGHTS_DST: u32 = 61;
// The `audit` scenarios of RFC-0.57-012 D5 use their own two slots: the two above must still be *never used* when `test_right_is_checked_before_the_lease` runs.
const SLOT_TRAIL_SUBJECT: u32 = 62;
const SLOT_TRAIL_DST: u32 = 63;
// Fixed in v0.2.9 (RB-06): scratch slots moved from 6-9 to 10-13 to avoid
// collision with TaskControl (slot 6) and audit-overflow scratch (slot 8).
#[allow(dead_code)]
const SLOT_SCRATCH_D: u32 = 13; // reserved scratch slot; nothing uses it
const SLOT_NARROW_CAP: u32 = 14; // minted cap with no management rights (RFC 049 tests)
//                       v0.2.8 layout (kept for clarity of fix):
//                       SLOT_SCRATCH_A=6, SLOT_SCRATCH_B=7, _C=8, _D=9 ← collided with TaskControl(6).
const SLOT_SCRATCH_A: u32 = 10; // copy of OWN_EP with lease bound
const SLOT_SCRATCH_B: u32 = 11; // minted cap with narrowed rights
const SLOT_SCRATCH_C: u32 = 12; // minted LeaseAdmin without LEASE_BIND (RFC-0.42-001 R1)
const SLOT_MMIO_BASE: u32 = 31; // First MmioRegion cap (object 0)
const SLOT_MMIO_RAM: u32 = 35; // MmioRegion cap for region 4 (neg-test-RAM, straddles RAM)
const SLOT_BOOTCTL_EP: u32 = 18; // CALL-only cap to bootctl (RFC-0.35-001 R7)

/// The lease named by a handshake reply, if it is one.
///
/// RFC-0.42-001 R2: a task binds only leases it created, so `sample-service` makes
/// the lease it binds and tells us which, instead of us making one for it.
fn lease_from_reply(label: u16, words: [usize; 4]) -> Option<fjell_abi::lease::LeaseId> {
    if label == tags::LEASE_REPLY {
        Some(fjell_abi::lease::LeaseId(words[0] as u32))
    } else {
        None
    }
}

// ── RAM_BASE ───────────────────────────────────────────────────────────────────
// The first address that is not a user's: taken from the crate that owns it, not written again here. The kernel asserts at compile time that
// `fjell_user_ptr::USER_ADDR_MAX` equals its `RAM_BASE` (E-197: this was a second copy, "must match" in a comment).
const RAM_BASE: usize = fjell_user_ptr::USER_ADDR_MAX;

// ── Helper: test that a condition is true and emit a marker ───────────────────

#[inline(never)]
fn check(condition: bool, marker: &str) {
    if condition {
        sys_debug_writeln(marker);
    }
}

/// RFC 050: exact-error-code check.
///
/// Emits the PASS marker only when `result == Err(expected)`.
/// Wrong-error or unexpected Ok both emit a `NEG:HARNESS:*` diagnostic so
/// the failure mode is visible in the QEMU serial log.
fn check_err<T>(
    result: Result<T, fjell_abi::error::SysError>,
    expected: fjell_abi::error::SysError,
    marker: &str,
) {
    // Fail-closed (architect review v0.19 RB-01): the PASS marker is emitted
    // ONLY when the syscall failed with exactly the expected error. A wrong
    // error or an unexpected success emits a harness-failure marker instead;
    // the profile then fails both because the expected marker is absent AND
    // because qemu_run treats the harness markers as forbidden.
    match result {
        Err(e) if e == expected => sys_debug_writeln(marker),
        Err(_) => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
        Ok(_) => sys_debug_writeln("NEG:HARNESS:UNEXPECTED_OK"),
    }
}

/// RFC 050: CSpace layout self-check.
///
/// Verifies scratch slots 10-14 are empty before any destructive test runs.
/// If any scratch slot is occupied, spawn.rs disagrees with neg-test's slot
/// map and all subsequent results are unreliable.
fn harness_cspace_check() {
    let scratch_slots = [10u32, 11, 12, 13, 14];
    let mut all_empty = true;
    for &slot in &scratch_slots {
        // sys_cap_inspect returns Err(SlotEmpty) for empty slots.
        // An Ok result means spawn.rs installed something there — collision.
        if fjell_syscall::sys_cap_inspect(fjell_cap::CapHandle(slot)).is_ok() {
            all_empty = false;
            break;
        }
    }
    check(all_empty, M::HARNESS_CSPACE_LAYOUT_VALID);
}

// ── Negative test scenarios ───────────────────────────────────────────────────

/// CAP: mint a cap with RECV right removed, then try ipc_recv → PermissionDenied.
///
/// RFC 031 step 4 (rights check): cap.rights.contains(RECV) is false → denied.
fn test_cap_rights_denied() {
    // Mint slot OWN_EP into SLOT_SCRATCH_B with the RECV bit cleared: **what the slot holds, minus RECV** (RFC-0.51-003: this used to be
    // `((1 << 26) - 1) ^ RECV`, which only worked because the grant was every ordinary right).
    let Some(held_ep) = held_rights(SLOT_OWN_EP) else {
        setup_failed("rights_denied: inspect the scratch endpoint");
        return;
    };
    let no_recv_rights: u64 = held_ep & !fjell_cap::CapRights::RECV.0;
    match sys_cap_mint(CapHandle(SLOT_OWN_EP), SLOT_SCRATCH_B, no_recv_rights) {
        Ok(_) => {
            // Try to recv on a cap without RECV right → PermissionDenied.
            let result = sys_ipc_recv(SLOT_SCRATCH_B);
            check_err(
                result,
                fjell_abi::error::SysError::PermissionDenied,
                M::CAP_RIGHTS_DENIED,
            );
        }
        Err(_) => setup_failed("rights_denied: scratch mint"),
    }
}

/// IRQ: `sys_irq_bind` on an `Interrupt` cap that holds `IRQ_ACK` but not
/// `IRQ_BIND` → PermissionDenied (RFC-0.25-001 Demonstration 4).
fn test_irq_bind_without_right() {
    let result = fjell_syscall::sys_irq_bind(CapHandle(SLOT_IRQ));
    check_err(
        result,
        fjell_abi::error::SysError::PermissionDenied,
        M::IRQ_BIND_WITHOUT_RIGHT,
    );
}

/// CLOCK: `sys_clock_now_ns` is refused without a `Clock` capability carrying `CLOCK_READ`
/// (RFC-0.42-002 R4; 0.43 small item 1 -- the permanent demonstration that the gate
/// `v1-limitations.md` row 18 calls sound can fail).
///
/// `neg-test` holds **no Clock capability that can read** (its one `Clock` cap has no rights);
/// the absence of authority is the point. Three refusals:
///   * a slot holding nothing -> `SlotEmpty` (RFC-0.47-001: **one** error map; this used to be
///     `InvalidCap` here while `sys_cap_inspect` said `SlotEmpty` for the same slot);
///   * `SLOT_OWN_EP`, an `Endpoint` granted every endpoint right (RFC-0.51-003: written out, no longer `ALL_NON_META`) and still
///     not the clock -> `WrongType`. No grant confers it.
///   * `SLOT_CLOCK_NO_RIGHT`, a `Clock` capability holding **no rights** -> `PermissionDenied`:
///     the right kind without `CLOCK_READ`, so it is the rights check that refuses (0.44 small
///     item C; before it, weakening the required right to `NONE` left this case green).
///
/// **Asserts the error, never a value, and nothing about time**: the counter's content and
/// advance are deliberately not touched (a wall-time assertion is flaky on a loaded host,
/// RFC-0.42-002 risk / E-104). One marker, emitted only if ALL THREE refusals are exactly right;
/// any other outcome (including a successful read) emits a forbidden `NEG:HARNESS:*` marker.
fn test_clock_read_without_right() {
    // The "never granted" slot must really be empty, or the first assertion proves nothing.
    // "Empty" is exactly `SlotEmpty` (what `sys_cap_inspect` reports for a slot holding
    // nothing): ANY other result -- success, or `PermissionDenied` from an occupied slot whose
    // capability lacks `INSPECT` (a Clock capability would) -- means something is granted
    // there. (A first version treated every error as empty, and a mutation that granted the
    // clock at this slot walked straight through it; the second compared to `InvalidCap`,
    // which the clock path then said for an empty slot but inspect did not, and refused the
    // clean tree. Both caught by running the clean tree and the mutation. Since
    // RFC-0.47-001 the two paths share one error map and agree: `SlotEmpty`.)
    if fjell_syscall::sys_cap_inspect(CapHandle(SLOT_NEVER_GRANTED))
        != Err(fjell_abi::error::SysError::SlotEmpty)
    {
        setup_failed("clock_read: SLOT_NEVER_GRANTED is not empty");
        return;
    }
    let none_at_all = fjell_syscall::sys_clock_now_ns(CapHandle(SLOT_NEVER_GRANTED));
    let blanket_grant = fjell_syscall::sys_clock_now_ns(CapHandle(SLOT_OWN_EP));
    // The right, specifically: right KIND, no `CLOCK_READ`. Empty slot would be `SlotEmpty`,
    // another kind `WrongType`, and the right present would succeed -- so `PermissionDenied`
    // can only mean the rights check refused it.
    let kind_without_right = fjell_syscall::sys_clock_now_ns(CapHandle(SLOT_CLOCK_NO_RIGHT));
    use fjell_abi::error::SysError;
    match (none_at_all, blanket_grant, kind_without_right) {
        (Err(SysError::SlotEmpty), Err(SysError::WrongType), Err(SysError::PermissionDenied)) => {
            sys_debug_writeln(M::CLOCK_READ_WITHOUT_RIGHT)
        }
        (Ok(_), _, _) | (_, Ok(_), _) | (_, _, Ok(_)) => {
            sys_debug_writeln("NEG:HARNESS:UNEXPECTED_OK")
        }
        _ => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
    }
}

/// CAP: copy a cap, bind a lease, revoke the lease, use the cap → LeaseRevoked.
///
/// RFC 031 step 7 (lease check) + RFC 033 (epoch revocation).
fn test_cap_lease_revoked() {
    // 1. Copy slot 0 to SLOT_SCRATCH_A.
    let copied = match sys_cap_copy(CapHandle(SLOT_OWN_EP), SLOT_SCRATCH_A) {
        Ok(h) => h,
        Err(_) => {
            setup_failed("lease_revoked: copy");
            return;
        }
    };
    // 2. Create a lease.
    let lease_id = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
        Ok(id) => id,
        Err(_) => {
            setup_failed("lease_revoked: lease_create");
            return;
        }
    };
    // 3. Bind the lease to the copied cap.
    if sys_cap_bind_lease(copied, lease_id).is_err() {
        setup_failed("lease_revoked: bind");
        return;
    }
    // 4. Revoke the lease — epoch increments, cap binding now stale.
    if sys_lease_revoke(SLOT_LEASE_ADMIN, lease_id).is_err() {
        setup_failed("lease_revoked: revoke");
        return;
    }
    // 5. Try to recv on the now-lease-revoked cap → LeaseRevoked.
    let result = sys_ipc_recv(SLOT_SCRATCH_A);
    check_err(
        result,
        fjell_abi::error::SysError::LeaseRevoked,
        M::CAP_LEASE_REVOKED,
    );
}

/// CAP: drop a lease-revoked cap — sys_cap_drop skips the lease check (RFC 032).
///
/// This test depends on test_cap_lease_revoked having run first (SLOT_SCRATCH_A
/// holds a revoked cap).  If lease-revoked test was skipped, this is a no-op.
fn test_cap_drop_on_revoked() {
    // SLOT_SCRATCH_A should contain a cap with a revoked lease (from previous test).
    // cap_drop must succeed regardless of lease state.
    use fjell_cap::CapHandle as CH;
    let result = fjell_syscall::sys_cap_drop(CH(SLOT_SCRATCH_A));
    check(result.is_ok(), M::CAP_DROP_ON_REVOKED);
}

/// CAP: revocation survives a rebind attempt (RFC-0.38-002 R3/R4, E-088).
///
/// A task whose lease has been revoked must not be able to bind its capability
/// back to that lease and recover the authority revocation took away. The
/// scenario creates a lease, binds a copied capability, uses it, revokes the
/// lease, and then tries to bind the same capability to the same (now
/// `Revoked`) lease. Two things are asserted, and the second is the property:
///
/// 1. the bind is refused with exactly `LeaseRevoked`;
/// 2. the capability **still fails** the lease check afterwards. A refusal that
///    left a usable binding in place would satisfy (1) and not (2).
///
/// The capability is exercised with `sys_cap_inspect`, which runs the lease
/// check (RFC 015) without blocking or touching an endpoint queue.
fn test_cap_rebind_after_revoke() {
    use fjell_abi::error::SysError;
    let copied = match sys_cap_copy(CapHandle(SLOT_OWN_EP), SLOT_SCRATCH_A) {
        Ok(h) => h,
        Err(_) => {
            setup_failed("rebind_after_revoke: copy");
            return;
        }
    };
    let lease_id = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
        Ok(id) => id,
        Err(_) => {
            setup_failed("rebind_after_revoke: lease_create");
            let _ = _sys_cap_drop(copied);
            return;
        }
    };
    if sys_cap_bind_lease(copied, lease_id).is_err() {
        setup_failed("rebind_after_revoke: bind");
        let _ = _sys_cap_drop(copied);
        return;
    }
    // Control: while the lease is live the capability is usable. Without this a
    // later failure could just be a capability that never worked.
    if sys_cap_inspect(copied).is_err() {
        setup_failed("rebind_after_revoke: control inspect while the lease is live");
        let _ = _sys_cap_drop(copied);
        return;
    }
    if sys_lease_revoke(SLOT_LEASE_ADMIN, lease_id).is_err() {
        setup_failed("rebind_after_revoke: revoke");
        let _ = _sys_cap_drop(copied);
        return;
    }
    if !matches!(sys_cap_inspect(copied), Err(SysError::LeaseRevoked)) {
        setup_failed("rebind_after_revoke: capability not revoked by the revoke");
        let _ = _sys_cap_drop(copied);
        return;
    }
    // The attempt: bind the same capability to the same, revoked, lease. The
    // capability is already bound, so since RFC-0.38-004 this is refused as a
    // second bind (`BadState`) — that check comes before the lease's state.
    check_err(
        sys_cap_bind_lease(copied, lease_id),
        SysError::BadState,
        M::CAP_REBIND_AFTER_REVOKE_REFUSED,
    );
    // The property: the capability is still unusable.
    check_err(
        sys_cap_inspect(copied),
        SysError::LeaseRevoked,
        M::CAP_REVOKED_STAYS_REVOKED,
    );
    let _ = _sys_cap_drop(copied);

    // RFC-0.38-002 R3, which the set-once check now shadows for a bound
    // capability: an UNBOUND capability bound to the revoked lease is refused
    // with `LeaseRevoked`.
    let fresh = match sys_cap_copy(CapHandle(SLOT_OWN_EP), SLOT_SCRATCH_A) {
        Ok(h) => h,
        Err(_) => {
            setup_failed("bind_to_revoked_lease: copy");
            return;
        }
    };
    check_err(
        sys_cap_bind_lease(fresh, lease_id),
        SysError::LeaseRevoked,
        M::CAP_BIND_TO_REVOKED_LEASE_REFUSED,
    );
    let _ = _sys_cap_drop(fresh);
}

/// CAP: a lease binding is set once (RFC-0.38-004 R2-R4, E-090).
///
/// A `LeaseAdmin` holder must not be able to move a capability off the lease
/// that governs it, or revoking that lease stops being reliable. The scenario
/// binds a copied capability to lease L1, then tries to bind it again — to a
/// different `Active` lease L2, and to L1 itself — and asserts both are refused
/// with `BadState`. Then the requirement: **revoke L1 and assert the capability
/// dies.** A refusal that left the binding corrupted would satisfy the first two
/// and fail the third. L2 is still `Active` throughout, so a bind that had
/// succeeded would have moved the capability somewhere L1's revocation cannot
/// reach.
fn test_cap_binding_is_set_once() {
    use fjell_abi::error::SysError;
    let copied = match sys_cap_copy(CapHandle(SLOT_OWN_EP), SLOT_SCRATCH_A) {
        Ok(h) => h,
        Err(_) => {
            setup_failed("set_once: copy");
            return;
        }
    };
    let (l1, l2) = match (
        sys_lease_create(SLOT_LEASE_ADMIN, 0),
        sys_lease_create(SLOT_LEASE_ADMIN, 0),
    ) {
        (Ok(a), Ok(b)) => (a, b),
        _ => {
            setup_failed("set_once: lease_create");
            let _ = _sys_cap_drop(copied);
            return;
        }
    };
    if sys_cap_bind_lease(copied, l1).is_err() || sys_cap_inspect(copied).is_err() {
        setup_failed("set_once: first bind, or the capability does not work while L1 is live");
        let _ = _sys_cap_drop(copied);
        return;
    }
    // Same lease first, the move to L2 LAST: against a kernel that lets a bind
    // replace a binding, the capability must end up on L2 — if the order were
    // reversed the same-lease bind would move it back to L1 and the property
    // step below would pass against the very defect it is there to catch.
    check_err(
        sys_cap_bind_lease(copied, l1),
        SysError::BadState,
        M::CAP_SAME_LEASE_REBIND_REFUSED,
    );
    check_err(
        sys_cap_bind_lease(copied, l2),
        SysError::BadState,
        M::CAP_SECOND_BIND_REFUSED,
    );
    // The property: L1 still governs the capability.
    if sys_lease_revoke(SLOT_LEASE_ADMIN, l1).is_err() {
        setup_failed("set_once: revoke L1");
        let _ = _sys_cap_drop(copied);
        return;
    }
    check_err(
        sys_cap_inspect(copied),
        SysError::LeaseRevoked,
        M::CAP_ORIGINAL_LEASE_STILL_KILLS,
    );
    let _ = _sys_cap_drop(copied);
}

/// IPC: a call dequeued by `sys_ipc_try_recv` can be replied to
/// (RFC-0.38-003 R4, E-089).
///
/// No service in the tree serves a *call* through the non-blocking receive, so
/// this builds the smallest one. `sample-service` is asked to call us back on
/// **our own endpoint** (object 23, slot `SLOT_OWN_EP`, where we are the one
/// receiver); we drain that endpoint with `sys_ipc_try_recv` **only**
/// and reply. The reply is asserted by the caller, which prints
/// `NEG:IPC:TRY_RECV_CALL_REPLIED:PASS` only if it receives the label sent here.
/// Where `sys_ipc_try_recv` installs no reply edge, our `sys_ipc_reply` is refused
/// (`NEG:HARNESS:TRY_RECV_REPLY_REFUSED`, with the error) and the caller is never
/// woken, so the marker is absent.
fn test_try_recv_serves_a_call() {
    const POLL_BUDGET: u32 = 20_000;
    match sys_ipc_call_words(SLOT_SAMPLE_EP, tags::TRY_RECV_CALL_TEST, 0, 0, 0) {
        Ok(tags::TRY_RECV_CALL_STARTED) => {}
        _ => {
            setup_failed("try_recv_call: handshake with sample-service");
            return;
        }
    }
    let mut arrived = false;
    for _ in 0..POLL_BUDGET {
        match fjell_syscall::sys_ipc_try_recv(CapHandle(SLOT_OWN_EP)) {
            Ok((label, _)) => {
                arrived = label == tags::TRY_RECV_CALL_MSG;
                break;
            }
            Err(fjell_abi::error::SysError::WouldBlock) => sys_yield(),
            Err(_) => break,
        }
    }
    if !arrived {
        setup_failed("try_recv_call: the call never arrived through try_recv");
        return;
    }
    if let Err(e) = fjell_syscall::sys_ipc_reply(tags::TRY_RECV_CALL_REPLY) {
        sys_debug_writeln("NEG:HARNESS:TRY_RECV_REPLY_REFUSED");
        debug_err(e);
    }
}

/// CAP: `sys_cap_bind_lease` needs `LeaseAdmin` with `LEASE_CREATE`
/// (RFC-0.38-002 R2/R5, E-088) — and a revoked capability cannot be revived by
/// a task without it.
///
/// The authority-recovery path is a bind to a *different*, still-`Active`
/// lease: re-stamping a capability against its own revoked lease revives
/// nothing (`check_active` requires the slot to be `Active`, and a revoked slot
/// never is again — see `test_cap_rebind_after_revoke`). So this scenario:
///
/// 1. binds a copied capability to lease L1 and revokes L1 — the capability is
///    now dead (asserted, not assumed);
/// 2. creates L2, which stays `Active`;
/// 3. gives up this task's `LeaseAdmin` in two steps — first down to a
///    `LeaseAdmin` capability **without** `LEASE_CREATE`, then to none — and at
///    each step tries to bind the dead capability to L2 and is refused with
///    `PermissionDenied`, so the right is checked and not only the kind;
/// 4. asserts the capability is **still** dead (the property), not merely that
///    the calls returned errors.
///
/// Before the fix both binds succeed and the capability is usable again. Because
/// this task drops its own `LeaseAdmin`, the scenario must run after every
/// scenario that creates or revokes leases.
fn test_cap_bind_lease_without_authority() {
    use fjell_abi::error::SysError;
    let copied = match sys_cap_copy(CapHandle(SLOT_OWN_EP), SLOT_SCRATCH_A) {
        Ok(h) => h,
        Err(_) => {
            setup_failed("bind_lease_authority: copy");
            return;
        }
    };
    let (l1, l2) = match (
        sys_lease_create(SLOT_LEASE_ADMIN, 0),
        sys_lease_create(SLOT_LEASE_ADMIN, 0),
    ) {
        (Ok(a), Ok(b)) => (a, b),
        _ => {
            setup_failed("bind_lease_authority: lease_create");
            let _ = _sys_cap_drop(copied);
            return;
        }
    };
    if sys_cap_bind_lease(copied, l1).is_err() || sys_lease_revoke(SLOT_LEASE_ADMIN, l1).is_err() {
        setup_failed("bind_lease_authority: bind and revoke L1");
        let _ = _sys_cap_drop(copied);
        return;
    }
    if !matches!(sys_cap_inspect(copied), Err(SysError::LeaseRevoked)) {
        setup_failed("bind_lease_authority: capability not dead after L1 was revoked");
        let _ = _sys_cap_drop(copied);
        return;
    }
    // A LeaseAdmin capability that lacks LEASE_CREATE. SLOT_NARROW_CAP is empty
    // here: every earlier user of it drops it again.
    // It keeps LEASE_BIND (RFC-0.42-001 R1), so the refusal below is specifically for
    // the missing LEASE_CREATE and not for the right the aggregate does not carry.
    let Some(held_lease_admin) = held_rights(SLOT_LEASE_ADMIN) else {
        setup_failed("bind_lease_authority: inspect LeaseAdmin");
        let _ = _sys_cap_drop(copied);
        return;
    };
    let without_create = held_lease_admin & !fjell_cap::CapRights::LEASE_CREATE.0;
    let narrow = match sys_cap_mint(CapHandle(SLOT_LEASE_ADMIN), SLOT_NARROW_CAP, without_create) {
        Ok(h) => h,
        Err(e) => {
            setup_failed("bind_lease_authority: mint LeaseAdmin without LEASE_CREATE");
            debug_err(e);
            let _ = _sys_cap_drop(copied);
            return;
        }
    };
    // RFC-0.42-001 R1: and one that has LEASE_CREATE but lacks LEASE_BIND (the
    // aggregates carry the first and not the second). Between them the two narrow
    // capabilities hold both rights -- one each.
    let create_only = held_lease_admin & !fjell_cap::CapRights::LEASE_BIND.0;
    let narrow_bind_less =
        match sys_cap_mint(CapHandle(SLOT_LEASE_ADMIN), SLOT_SCRATCH_C, create_only) {
            Ok(h) => h,
            Err(_) => {
                setup_failed("bind_lease_authority: mint LeaseAdmin without LEASE_BIND");
                let _ = _sys_cap_drop(narrow);
                let _ = _sys_cap_drop(copied);
                return;
            }
        };
    // Give up the full authority. Slot 4 was never dropped, so generation 0.
    if _sys_cap_drop(CapHandle(SLOT_LEASE_ADMIN)).is_err() {
        setup_failed("bind_lease_authority: drop LeaseAdmin");
        let _ = _sys_cap_drop(narrow_bind_less);
        let _ = _sys_cap_drop(narrow);
        let _ = _sys_cap_drop(copied);
        return;
    }
    // Rights do not pool across capabilities: `narrow` has LEASE_BIND and not
    // LEASE_CREATE, `narrow_bind_less` the reverse, and neither alone is enough. If
    // LEASE_BIND were not required, `narrow_bind_less` would authorise this bind.
    check_err(
        sys_cap_bind_lease(copied, l2),
        SysError::PermissionDenied,
        M::CAP_BIND_LEASE_WITHOUT_RIGHT,
    );
    let _ = _sys_cap_drop(narrow_bind_less);
    check_err(
        sys_cap_bind_lease(copied, l2),
        SysError::PermissionDenied,
        M::CAP_BIND_LEASE_WITHOUT_RIGHT,
    );
    let _ = _sys_cap_drop(narrow);
    check_err(
        sys_cap_bind_lease(copied, l2),
        SysError::PermissionDenied,
        M::CAP_BIND_LEASE_WITHOUT_AUTHORITY,
    );
    // The property: neither attempt revived the capability.
    check_err(
        sys_cap_inspect(copied),
        SysError::LeaseRevoked,
        M::CAP_REVOKED_NOT_REVIVED_BY_UNPRIVILEGED_BIND,
    );
    let _ = _sys_cap_drop(copied);
}

/// MMIO: map a region that straddles RAM_BASE → RAM-guard rejects it (RFC 005).
///
/// Region 4 (neg-test-RAM): base=0x7FFE_0000, size=0x30000.
/// Request offset=0x10000, size=0x20000:
///   phys_addr = 0x7FFF_0000, end_pa = 0x8001_0000 > 0x8000_0000 (RAM_BASE).
///   RFC 005 guard fires → SysError::InvalidArg.
fn test_mmio_ram_guard() {
    let result = sys_mmio_map(CapHandle(SLOT_MMIO_RAM), 0x10000, 0x20000);
    check_err(
        result,
        fjell_abi::error::SysError::InvalidArg,
        M::MMIO_RAM_GUARD,
    );
}

/// DMA: alloc → write pattern → explicit revoke → the revoke succeeded.
///
/// RFC-0.39-004: this used to read the frame back through the same virtual
/// address and expect zeros. That read worked only because `sys_dma_revoke` left
/// the mapping in place (E-099): the task was reading a frame it had given back.
/// With the mapping removed the read faults -- which is exactly what
/// `test_dma_revoked_va_faults` now asserts -- so the zeroing can no longer be
/// observed from here, and this scenario stops pretending it can.
///
/// What `Ok` from `sys_dma_revoke` now **means**, and the kernel checks before
/// returning it: the user mapping was removed and proved to be the one the region
/// records, the frame was zeroed **and read back as zero** (`free_dma_frame`), and
/// only then returned to the allocator. A revoke that could not do all of that
/// returns an error, so `Ok` is the evidence. The marker keeps its name; its basis
/// moved from a read through a stale mapping to a verified kernel invariant.
fn test_dma_zeroize() {
    match sys_dma_alloc(SLOT_DMA, 4096) {
        Ok((user_va, device_pa)) => {
            // Write a non-zero pattern, so there is something to zero.
            // SAFETY: category=raw-pointer-deref the VA is this task's own live DMA mapping at this point.
            unsafe {
                core::ptr::write_bytes(user_va as *mut u8, 0xAA, 4096);
            }
            match sys_dma_revoke(CapHandle(SLOT_DMA), device_pa) {
                Ok(()) => sys_debug_writeln(M::DMA_ZEROIZE_ON_EXIT),
                Err(_) => setup_failed("dma_zeroize: revoke"),
            }
        }
        Err(_) => setup_failed("dma_zeroize: alloc"),
    }
}

/// DMA (RFC-0.39-004 R4, E-099): after `sys_dma_revoke`, the revoking task must
/// no longer be able to reach the frame. The assertion is **the mapping's
/// absence**: a read of the revoked VA must *fault*.
///
/// What this deliberately does not check is that the read returns zeros. The
/// revoke zeroes the frame before freeing it, so a read that still works returns
/// innocent-looking zeros -- exactly the shape that let the hole stand from
/// v0.8.x: the read succeeds and the data looks harmless. Nor does it try to
/// observe another task's data in the frame: arranging a particular later owner
/// is allocation-order dependent, and a tier built on that would be flaky.
///
/// The fault ends this task, which is why this is a triggered scenario that runs
/// after all the others and only in the profile that injects the trigger. The
/// evidence is the kernel's `[task#N neg-test]: fault(LoadPageFault)` line.
fn test_dma_revoked_va_faults() {
    match sys_dma_alloc(SLOT_DMA, 4096) {
        Ok((user_va, device_pa)) => {
            // SAFETY: category=raw-pointer-deref the VA is this task's own live DMA mapping at this point.
            unsafe {
                core::ptr::write_bytes(user_va as *mut u8, 0x5A, 4096);
            }
            if sys_dma_revoke(CapHandle(SLOT_DMA), device_pa).is_err() {
                setup_failed("dma_revoked_va: revoke");
                return;
            }
            // The address, in decimal, so the kernel's fault line (`stval=`, hex) can
            // be compared with the address this task is about to read.
            sys_debug_write("neg-test: reading revoked dma va=");
            debug_dec(user_va as u64);
            sys_debug_writeln("");
            sys_debug_writeln(M::DMA_REVOKED_VA_READ_ATTEMPTED);
            // SAFETY: category=raw-pointer-deref intentional negative test: this VA was just revoked, so
            // the read is expected to take a LoadPageFault and end this task.
            // MMIO-ORDER: poll
            let byte = unsafe { core::ptr::read_volatile(user_va as *const u8) };
            // Reached only if the read did not fault: the mapping survived the revoke.
            let _ = byte;
            sys_debug_writeln("NEG:HARNESS:UNEXPECTED_OK");
        }
        Err(_) => setup_failed("dma_revoked_va: alloc"),
    }
}

/// E-216, criterion 14 (RFC-0.57-012): **the kernel answers the kind of every sort of capability `neg-test` holds with the number that kind has always had.**
///
/// One slot of each kind, each holding `INSPECT`; the numbers are written out here, from before the kinds were numbered in one place, so a kernel that answered
/// a different number for a kind -- two exchanged in one place -- is a failure of this test and not of a table it agrees with. `sys_cap_inspect` reads the
/// number back into a `CapKind`; the comparison is on the number.
fn test_kernel_answers_the_kind_numbers() {
    // Each kind is asked through its own named slot (`capability-topology` reads the slot from the call, and a table of numbers it could not read).
    // Endpoint 0, TaskControl 2, TaskCreate 3, LeaseAdmin 5, MmioRegion 6, DmaRegion 7, AuditDrain 8, Reboot 10, CapInstall 11, Interrupt 19, Clock 21.
    let asked = [
        (sys_cap_inspect(CapHandle(SLOT_OWN_EP)), 0u8),
        (sys_cap_inspect(CapHandle(SLOT_KIND_TASK_CONTROL)), 2),
        (sys_cap_inspect(CapHandle(SLOT_KIND_TASK_CREATE)), 3),
        (sys_cap_inspect(CapHandle(SLOT_LEASE_ADMIN)), 5),
        (sys_cap_inspect(CapHandle(SLOT_KIND_MMIO_REGION)), 6),
        (sys_cap_inspect(CapHandle(SLOT_KIND_DMA_REGION)), 7),
        (sys_cap_inspect(CapHandle(SLOT_KIND_AUDIT_DRAIN)), 8),
        (sys_cap_inspect(CapHandle(SLOT_KIND_REBOOT)), 10),
        (sys_cap_inspect(CapHandle(SLOT_KIND_CAP_INSTALL)), 11),
        (sys_cap_inspect(CapHandle(SLOT_KIND_INTERRUPT)), 19),
        (sys_cap_inspect(CapHandle(SLOT_KIND_CLOCK)), 21),
    ];
    let all = asked
        .iter()
        .all(|(got, number)| matches!(got, Ok(info) if info.kind as u8 == *number));
    if all {
        sys_debug_writeln(M::CAP_KIND_NUMBERS_READ_BACK);
    } else {
        sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
    }
}

/// CAP / MMIO: `sys_mmio_map` refuses a capability of another kind, and one of the right kind that holds no right.
///
/// RFC-0.57-012 Part 2 (CHECK-013): this used to print `MMIO_RIGHTS` for an `Endpoint` -- the **kind** check -- so weakening `MMIO_MAP` to no right left it
/// green. Now: an `Endpoint` is `WrongType` (`CAP_WRONG_KIND`, `MMIO_WRONG_KIND`), and `SLOT_MMIO_NO_RIGHT`, an `MmioRegion` with `CapRights::NONE`, is
/// `PermissionDenied` (`MMIO_RIGHTS`): only the rights check can say that.
fn test_cap_wrong_kind() {
    let result = sys_mmio_map(CapHandle(SLOT_OWN_EP), 0, 0x1000);
    // Canonical mapping (fjell-cap rights.rs::to_sys_error): WrongKind → WrongType.
    check_err(
        result,
        fjell_abi::error::SysError::WrongType,
        M::CAP_WRONG_KIND,
    );
    check_err(
        result,
        fjell_abi::error::SysError::WrongType,
        M::MMIO_WRONG_KIND,
    );
    check_err(
        sys_mmio_map(CapHandle(SLOT_MMIO_NO_RIGHT), 0, 0x1000),
        fjell_abi::error::SysError::PermissionDenied,
        M::MMIO_RIGHTS,
    );
}

/// MMIO: use a real MmioRegion cap but request an out-of-bounds offset.
///
/// `MmioRegionObject::is_accessible(offset, size)` returns false.
fn test_mmio_bounds() {
    // Region 0: base=0x0, size=0x1000_0000. Use offset=0xFFFF_F000 > size.
    let result = sys_mmio_map(CapHandle(SLOT_MMIO_BASE), 0xFFFF_F000, 0x1000);
    check_err(
        result,
        fjell_abi::error::SysError::InvalidArg,
        M::MMIO_BOUNDS,
    );
}

/// DMA: `sys_dma_alloc` and `sys_dma_revoke` refuse a capability of another kind, and one of the right kind that holds no right.
///
/// RFC-0.57-012 Part 2 (CHECK-013): an `Endpoint` is the **kind** check (`DMA_WRONG_KIND`); `SLOT_DMA_NO_RIGHT`, a `DmaRegion` with `CapRights::NONE`, is the
/// rights check (`DMA_RIGHTS` for alloc, `DMA_REVOKE_RIGHTS` for revoke) -- `PermissionDenied`, which no other check gives.
fn test_dma_rights() {
    use fjell_abi::error::SysError;
    let result = sys_dma_alloc(SLOT_OWN_EP, 4096);
    check_err(result, SysError::WrongType, M::DMA_WRONG_KIND);
    check_err(
        sys_dma_alloc(SLOT_DMA_NO_RIGHT, 4096),
        SysError::PermissionDenied,
        M::DMA_RIGHTS,
    );
    check_err(
        sys_dma_revoke(CapHandle(SLOT_DMA_NO_RIGHT), 0x8800_0000),
        SysError::PermissionDenied,
        M::DMA_REVOKE_RIGHTS,
    );
}

/// DMA-003, DMA-005 (RFC-0.57-012 Part 2): what `sys_dma_alloc` refuses for its **size**, and what a full table does.
///
///   * two pages (`8192`) and more -> `InvalidArg` (one page a region);
///   * a size so large that rounding it to pages wraps (`usize::MAX`) -> `InvalidArg`, not a panic and not a wrapped size;
///   * a size of 0 -> `InvalidArg`;
///   * regions taken until the table says `NoMemory` (it holds 16, `storaged` has one); that refusal comes with the kernel's own line saying the page was
///     **unmapped (verified) and freed**, which the profile requires; then every region is revoked and one more allocation **succeeds**, so the table and the
///     frames are free again. Bounded: 20 tries; a table that never fills is a finding.
fn test_dma_alloc_limits() {
    use fjell_abi::error::SysError;
    if sys_dma_alloc(SLOT_DMA, 8192) != Err(SysError::InvalidArg)
        || sys_dma_alloc(SLOT_DMA, usize::MAX) != Err(SysError::InvalidArg)
        || sys_dma_alloc(SLOT_DMA, 0) != Err(SysError::InvalidArg)
    {
        sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
        return;
    }
    let mut held = [0usize; 20];
    let mut n = 0usize;
    let mut refused = None;
    while n < held.len() {
        match sys_dma_alloc(SLOT_DMA, 4096) {
            Ok((_va, pa)) => {
                held[n] = pa;
                n += 1;
            }
            Err(e) => {
                refused = Some(e);
                break;
            }
        }
    }
    let table_said_full = refused == Some(SysError::NoMemory) && n > 0;
    // Give every region back first: whatever happened, the scenarios after this one need their table.
    let mut all_revoked = true;
    for pa in held.iter().take(n) {
        if sys_dma_revoke(CapHandle(SLOT_DMA), *pa).is_err() {
            all_revoked = false;
        }
    }
    let again = match sys_dma_alloc(SLOT_DMA, 4096) {
        Ok((_va, pa)) => sys_dma_revoke(CapHandle(SLOT_DMA), pa).is_ok(),
        Err(_) => false,
    };
    if table_said_full && all_revoked && again {
        sys_debug_writeln(M::DMA_ALLOC_LIMITS);
    } else {
        sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
    }
}

/// AUD-019 (RFC-0.57-012 Part 2): `sys_audit_drain` and `sys_audit_wait` ask the funnel for an `AuditDrain` capability with `AUDIT_DRAIN`.
///
/// Three refusals each, and the **three differ**: an empty slot (`SlotEmpty`), a capability of another kind -- an `Endpoint` (`WrongType`) -- and
/// `SLOT_AUDIT_NO_RIGHT`, an `AuditDrain` holding no right, which only the rights check refuses (`PermissionDenied`). One marker each, printed only when all
/// three are exactly that; any success is `NEG:HARNESS:UNEXPECTED_OK`. (A refusal through a **revoked lease** is not here: `neg-test`'s one drain capability
/// has no `MINT` and a copy of it could not be made. The lease check is the same funnel call every other capability goes through -- `test_cap_lease_revoked`.)
fn test_audit_drain_and_wait_refusals() {
    use fjell_abi::error::SysError;
    let mut buf = [0u8; 64];
    let drain = (
        fjell_syscall::sys_audit_drain(SLOT_NEVER_GRANTED, &mut buf),
        fjell_syscall::sys_audit_drain(SLOT_OWN_EP, &mut buf),
        fjell_syscall::sys_audit_drain(SLOT_AUDIT_NO_RIGHT, &mut buf),
    );
    match drain {
        (Err(SysError::SlotEmpty), Err(SysError::WrongType), Err(SysError::PermissionDenied)) => {
            sys_debug_writeln(M::AUDIT_DRAIN_REFUSED)
        }
        (Ok(_), _, _) | (_, Ok(_), _) | (_, _, Ok(_)) => {
            sys_debug_writeln("NEG:HARNESS:UNEXPECTED_OK")
        }
        _ => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
    }
    let wait = (
        fjell_syscall::sys_audit_wait(SLOT_NEVER_GRANTED),
        fjell_syscall::sys_audit_wait(SLOT_OWN_EP),
        fjell_syscall::sys_audit_wait(SLOT_AUDIT_NO_RIGHT),
    );
    match wait {
        (Err(SysError::SlotEmpty), Err(SysError::WrongType), Err(SysError::PermissionDenied)) => {
            sys_debug_writeln(M::AUDIT_WAIT_REFUSED)
        }
        (Ok(_), _, _) | (_, Ok(_), _) | (_, _, Ok(_)) => {
            sys_debug_writeln("NEG:HARNESS:UNEXPECTED_OK")
        }
        _ => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
    }
}

/// DMA: allocate a region and explicitly revoke it.
///
/// Verifies the Active→Zeroized→Freed transition succeeds (RFC 036 §2).
fn test_dma_revoke_explicit() {
    match sys_dma_alloc(SLOT_DMA, 4096) {
        Ok((_user_va, device_pa)) => match sys_dma_revoke(CapHandle(SLOT_DMA), device_pa) {
            Ok(()) => sys_debug_writeln(M::DMA_REVOKE_EXPLICIT),
            Err(e) => {
                sys_debug_writeln("neg-test: dma revoke failed:");
                debug_err(e);
            }
        },
        Err(e) => {
            // No silent skips: a missing precondition is a harness finding,
            // not a pass (architect review v0.18 follow-up).
            sys_debug_writeln("neg-test: dma alloc failed in revoke_explicit:");
            debug_err(e);
        }
    }
}

/// Diagnostic for an unexpected cap-broker reply (no silent skips).
fn debug_policy(label: &str, r: Result<u16, fjell_abi::error::SysError>) {
    sys_debug_writeln(label);
    match r {
        Ok(v) => {
            sys_debug_writeln("neg-test: unexpected reply:");
            debug_u(v as usize);
        }
        Err(e) => {
            sys_debug_writeln("neg-test: ipc err:");
            debug_err(e);
        }
    }
}

/// Print a usize as decimal (no alloc, no fmt).
fn debug_u(mut n: usize) {
    let mut buf = [0u8; 24];
    let mut i = buf.len();
    if n == 0 {
        i -= 1;
        buf[i] = b'0';
    }
    while n > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    sys_debug_writeln(core::str::from_utf8(&buf[i..]).unwrap_or("?"));
}

/// M-03 (architect review v0.19): setup failures are never silent. The
/// expected marker stays absent (failing the profile), and this diagnostic
/// identifies which scenario could not establish its preconditions.
fn setup_failed(scenario: &str) {
    // One line, marker **and** scenario: they were two writes, and another task's output could land between them, leaving a forbidden
    // marker with no name (found while narrowing grants, RFC-0.51-003 -- three failures could not be attributed). The kernel buffers a
    // task's bytes until the newline, so this reaches the console whole. The harness still matches on the marker substring.
    sys_debug_write("NEG:HARNESS:SETUP_FAILED: ");
    sys_debug_writeln(scenario);
}

/// The rights `slot`'s capability **actually holds**, as the kernel reports them (`sys_cap_inspect`). RFC-0.51-003: the scenarios that
/// mint a narrowed copy used to subtract from `ALL_NON_META`, which only worked because the grant *was* `ALL_NON_META`. A grant now names
/// its rights, so a scenario derives its narrowing from what the slot holds -- and a grant that loses a right the scenario needs fails
/// here, by name, instead of passing on an assumption.
fn held_rights(slot: u32) -> Option<u64> {
    sys_cap_inspect(CapHandle(slot))
        .ok()
        .map(|info| info.rights.0)
}

/// Print `n` in decimal (no allocation, no fmt).
/// (`debug_err`, below, prints a SysError discriminant as a decimal line.)
fn debug_dec(mut n: u64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    if let Ok(s) = core::str::from_utf8(&buf[i..]) {
        sys_debug_write(s);
    }
}

fn debug_err(e: fjell_abi::error::SysError) {
    let mut buf = [0u8; 24];
    let mut n = e as usize;
    let mut i = buf.len();
    if n == 0 {
        i -= 1;
        buf[i] = b'0';
    }
    while n > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    sys_debug_writeln(core::str::from_utf8(&buf[i..]).unwrap_or("?"));
}

/// USER COPY: pass a null pointer to sys_audit_drain_raw.
///
/// `UserPtr::new(0, 4096)` → NullPointer → SysError::InvalidArg.
fn test_user_copy_null() {
    // SAFETY: category=raw-pointer-deref we intentionally pass 0 (null) to test the kernel's rejection.
    // RFC 050: pass null pointer — the kernel's check of the bare numbers (`UserPtr`) rejects with `InvalidArg`.
    let result = unsafe { fjell_syscall::sys_audit_drain_ptr(0, 4096, SLOT_AUDIT) };
    // Canonical mapping (mm/user_ptr.rs): NullPointer → InvalidArg.
    check_err(
        result,
        fjell_abi::error::SysError::InvalidArg,
        M::USER_COPY_NULL,
    );
}

/// USER COPY: pass a kernel-space address to sys_audit_drain_raw.
///
/// `UserPtr::new(RAM_BASE, 4096)` → KernelAddress → SysError::InvalidArg.
fn test_user_copy_kernel_addr() {
    // SAFETY: category=raw-pointer-deref we intentionally pass a kernel address to test rejection.
    // RFC 050: pass a kernel-space address — the kernel's check of the bare numbers (`UserPtr`) rejects with `InvalidArg`.
    let result = unsafe { fjell_syscall::sys_audit_drain_ptr(RAM_BASE, 4096, SLOT_AUDIT) };
    // Canonical mapping (mm/user_ptr.rs): KernelAddress → InvalidArg.
    check_err(
        result,
        fjell_abi::error::SysError::InvalidArg,
        M::USER_COPY_KERNEL_ADDR,
    );
}

/// The probes of `test_user_copy_wrong_buffers`: unknown system calls, each of which leaves one record in the ring. Not `PROBE_BASE`'s range:
/// the `audit` profile accounts for those.
const USER_COPY_PROBE_BASE: usize = 0x4157_0000;

/// Drain the ring into a good buffer until it says *no records*, and say whether a record whose `arg0` is `look_for` went by. Competes with
/// `auditd` for the records: what this takes, `auditd` does not print. (`arg0` of a record is bytes 20..24 of `fjell_audit_format::AuditRecordBin`.)
fn drain_until_empty(look_for: u32) -> bool {
    let mut buf = [0u8; 2048];
    let mut seen = false;
    for _ in 0..64 {
        match fjell_syscall::sys_audit_drain(SLOT_AUDIT, &mut buf) {
            Ok((0, _)) => return seen,
            Ok((n, _)) => {
                seen |= (0..n).any(|i| {
                    u32::from_le_bytes([
                        buf[i * 32 + 20],
                        buf[i * 32 + 21],
                        buf[i * 32 + 22],
                        buf[i * 32 + 23],
                    ]) == look_for
                });
            }
            Err(_) => {
                setup_failed("user_copy_wrong_buffers: a drain into a good buffer was refused");
                return false;
            }
        }
    }
    seen
}

/// RFC-0.57-012 D9 (E-213): **a wrong address is refused, with the reason, whether or not a record is waiting -- and a refused call takes
/// nothing out of the ring.**
///
/// `audit_drain` threw the answer of its copy away and returned *Ok, 0 records* for a page that is not there, for a page that the program may
/// not write, and for the registers of the serial port -- so a reader with a wrong buffer could not tell that from *nothing waits*, and was
/// woken again at once, for ever. Four addresses, each in two states:
///
/// * **while records wait** (**the ring is emptied first**, then a hundred probes: `auditd` prints a record in about a dozen traps, so it cannot take
///   them as fast as they are made, and a ring that has room keeps the newest; the newest is in the ring when the refused call is made): the
///   refusal, and then -- **drained into a good buffer, the ring still holds the newest record**, so that nothing went out of the ring for a call
///   that was refused. *(The ring was not emptied before, and when `auditd` was behind it was already full: a full ring drops the newest record, so
///   the test said* NOT kept *for a kernel that was right, and failed now and then in CI -- 2027-01-01.)*;
/// * **while none waits** (drained first): the same refusal. (It used to be the same answer as for a buffer that is fine.)
///
/// `marker` is printed only if both hold. The registers of the serial port are below the address of the kernel, so the check of the bare
/// numbers does not refuse them; only the look at each page does (`InvalidArg` for those is the other two tests above).
fn test_user_copy_wrong_buffers() {
    use fjell_abi::error::SysError as E;
    let_the_system_settle();
    let cases: [(usize, usize, E, &str); 4] = [
        // A page that is not there: nothing is mapped between the image and the stack, or above the stack.
        (
            0x0200_0000,
            4096,
            E::InvalidAddress,
            M::USER_COPY_UNMAPPED_PAGE,
        ),
        // A page of this program's own code: mapped, readable, executable, for the program -- and not writable.
        (
            test_user_copy_wrong_buffers as *const () as usize,
            4096,
            E::PermissionDenied,
            M::USER_COPY_NON_WRITABLE,
        ),
        // The registers of the serial port: in every program's table, without the right for user mode.
        (
            0x1000_0000,
            4096,
            E::PermissionDenied,
            M::USER_COPY_DEVICE_REGISTERS,
        ),
        // Begins in the last page of the stack and ends in the page above it, which is a gap. **The first record would have fitted.**
        (
            fjell_abi::service::SERVICE_STACK_TOP - 32,
            64,
            E::InvalidAddress,
            M::USER_COPY_PARTIAL_RANGE,
        ),
    ];
    for (case, (va, len, expected, marker)) in cases.into_iter().enumerate() {
        // Room first: a full ring drops the newest record, and then "the newest is kept" cannot hold whatever the kernel does.
        let _ = drain_until_empty(0);
        // While records wait.
        let mut newest = 0usize;
        for k in 0..100 {
            newest = USER_COPY_PROBE_BASE + k;
            if fjell_syscall::sys_probe_unknown(newest) != E::UnknownSyscall {
                setup_failed("user_copy_wrong_buffers: a probe was not answered UnknownSyscall");
                return;
            }
        }
        // SAFETY: category=raw-pointer-deref we intentionally pass an address that the kernel must refuse; nothing is written through it.
        let while_waiting = unsafe { fjell_syscall::sys_audit_drain_ptr(va, len, SLOT_AUDIT) };
        // Everything that is still in the ring, taken now and looked through: **the newest probe is there**, so nothing went out for a call that was refused.
        let newest_kept = drain_until_empty(newest as u32);
        // While none waits: the ring was emptied just above.
        // SAFETY: category=raw-pointer-deref as above.
        let while_empty = unsafe { fjell_syscall::sys_audit_drain_ptr(va, len, SLOT_AUDIT) };
        if while_waiting == Err(expected) && newest_kept && while_empty == Err(expected) {
            sys_debug_writeln(marker);
        } else {
            sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
            // The case is named by its number, not by its marker: a line that holds the marker of a pass is not a failure's line (and a reader that looks for
            // the marker would find it).
            sys_debug_write("neg-test: user_copy_wrong_buffers: case ");
            debug_dec(case as u64);
            sys_debug_writeln(
                ": what the kernel answered (while records wait, then while none does), and whether the newest record was kept:",
            );
            for r in [while_waiting.map(|_| ()), while_empty.map(|_| ())] {
                match r {
                    Err(e) => debug_err(e),
                    Ok(()) => sys_debug_writeln("Ok"),
                }
            }
            sys_debug_writeln(if newest_kept { "kept" } else { "NOT kept" });
        }
    }
}

/// Bound on the `sys_task_status` poll in `test_ipc_blocked_recv` (D3: the
/// poll must be bounded, and must fail with a marker on exhaustion rather
/// than falling through to the revoke).
const BLOCKED_RECV_POLL_BOUND: u32 = 500;

/// IPC: send BIND_LEASE_FOR_IPC_TEST to sample-service; it blocks in ipc_recv
/// with a lease-bound cap; neg-test revokes the lease → sample-service woken.
///
/// RFC 034 §2: `wake_or_cancel_blocked_ipc_for_lease` removes RecvWaiter entries
/// whose `LeaseBinding` matches the revoked (lease_id, epoch).
///
/// RFC-0.28-003: the revoke used to be issued after one defensive
/// `sys_yield()`, on the assumption that sample-service would already be
/// blocked in `sys_ipc_recv` by then — a "cooperative-scheduling contract"
/// RFC-0.26-001 removed the priority asymmetry that made true (see the
/// governing RFC's summary). The wait is now a bounded poll of
/// `sys_task_status`, addressed via a kernel-attested identity exchange
/// (§4 of the answer document) rather than assumed timing.
///
/// The marker `NEG:IPC:BLOCKED_RECV_WAKES_ON_REVOKE:PASS` is emitted by
/// sample-service when it observes `LeaseRevoked` from `sys_ipc_recv`.
/// qemu-log-check finds it in the serial log regardless of which service
/// printed it.
fn test_ipc_blocked_recv() {
    // 1+2. Send BIND_LEASE_FOR_IPC_TEST to sample-service's dedicated endpoint.
    //    This is an ipc_call -- we block until it replies. RFC-0.42-001 R2: a task
    //    binds only leases it created, so sample-service creates the lease, binds
    //    its copy to it, and names it in the reply.
    let lease_id = match fjell_syscall::sys_ipc_call4(
        SLOT_SAMPLE_EP, // endpoint 6 → sample-service
        tags::BIND_LEASE_FOR_IPC_TEST,
        [0; 4],
    ) {
        Ok((label, words)) => match lease_from_reply(label, words) {
            Some(id) => id,
            None => return,
        },
        _ => return,
    };

    // 3. sample-service has replied and is about to send us a one-way
    //    IPC_TEST_ABOUT_TO_BLOCK announcement on this same dedicated object
    //    (6) before it blocks on the leased cap. Receive it — this is the
    //    only way we learn sample-service's real TaskId (the attested
    //    sender identity, not anything self-reported — §4 of the answer
    //    document). A sender-mismatch or wrong-tag reply here is a harness
    //    failure, not the thing under test: fail closed rather than
    //    guessing a TaskId and polling garbage.
    let sample_tid = match sys_ipc_recv_msg(SLOT_OWN_EP) {
        Ok((label, _w0, _w1, _w2, _w3, sender)) if label == tags::IPC_TEST_ABOUT_TO_BLOCK => {
            ipc_sender_tid(sender)
        }
        _ => {
            sys_debug_writeln("NEG:HARNESS:BLOCKED_RECV_IDENTITY_EXCHANGE_FAILED");
            let _ = sys_lease_revoke(SLOT_LEASE_ADMIN_ANY, lease_id);
            return;
        }
    };

    // 4. Poll sys_task_status until sample-service reads Blocked, bounded
    //    (D3): an unbounded poll turns a failing test into a hang, the
    //    failure mode this project diagnoses worst. sample-service's own
    //    generation is 0 for the run's duration (checked, not assumed —
    //    §4 of the answer document): it is spawned once at boot and never
    //    removed, faulted, or respawned by anything this profile runs.
    let sample_task_handle = sample_tid as usize;
    let mut blocked = false;
    for _ in 0..BLOCKED_RECV_POLL_BOUND {
        if let Ok(lc) = sys_task_status(SLOT_TASK_CONTROL, sample_task_handle) {
            if lc == TaskLifecycle::Blocked as u8 {
                blocked = true;
                break;
            }
        }
        sys_yield();
    }
    if !blocked {
        sys_debug_writeln("NEG:HARNESS:BLOCKED_RECV_POLL_EXHAUSTED");
        let _ = sys_lease_revoke(SLOT_LEASE_ADMIN_ANY, lease_id);
        return;
    }

    // 4b. RFC-0.42-001 R6: sample-service created this lease and it is `Active`, so
    //    it is not ours to bind to. Refused, and the refusal reaches the trail.
    test_audit_refused_bind_reaches_the_trail(lease_id);

    // 5. Revoke the lease — the kernel wakes sample-service with LeaseRevoked, and writes **one `ipc.denied` about it**: the slot it
    //    waited in and the call it waited in (RFC-0.57-012 D5). The window lines let the `audit` profile ask for exactly that record
    //    (`expect_observed`), after the system has settled so that `auditd` has printed it.
    sys_debug_writeln("neg-test: audit: wake of a blocked receive begins");
    let _ = sys_lease_revoke(SLOT_LEASE_ADMIN_ANY, lease_id);
    let_the_system_settle();
    sys_debug_writeln("neg-test: audit: wake of a blocked receive ends");
    // (marker emitted by sample-service asynchronously)
}

/// R6 / E-091: a bind refused because the lease is another task's must appear in
/// `auditd`'s own output, as a refused bind. This only causes it: try to bind a copy
/// of our own endpoint to `foreign` -- a lease `sample-service` created and which is
/// still `Active` -- expect `PermissionDenied`, and say which lease.
///
/// It first lets the system settle, as `test_audit_settle` does: while the rest of
/// the system is still starting, a record is queued behind hundreds of boot records
/// and the ring drops the newest when it is full. `sample-service` stays blocked on
/// the lease throughout, so the lease stays `Active`.
fn test_audit_refused_bind_reaches_the_trail(foreign: fjell_abi::lease::LeaseId) {
    let_the_system_settle();
    let copied = match sys_cap_copy(CapHandle(SLOT_OWN_EP), SLOT_SCRATCH_A) {
        Ok(h) => h,
        Err(_) => {
            setup_failed("audit_refused_bind: copy");
            return;
        }
    };
    match sys_cap_bind_lease(copied, foreign) {
        Err(fjell_abi::error::SysError::PermissionDenied) => {
            sys_debug_write("neg-test: audit: refused bind lease arg0=");
            debug_dec(foreign.0 as u64);
            sys_debug_writeln("");
        }
        Err(_) => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
        Ok(_) => sys_debug_writeln("NEG:HARNESS:UNEXPECTED_OK"),
    }
    let _ = _sys_cap_drop(copied);
    test_lease_revoke_not_owner_refused(foreign);
}

/// RFC-0.46-003: the **kernel** refuses to let a `LeaseAdmin` revoke a lease it does not own.
///
/// `foreign` is a lease `sample-service` created and still holds `Active`. Slot 4 is `neg-test`'s
/// ordinary `LeaseAdmin` (`ObjectScope::Any`, `LEASE_REVOKE`, **no** `LEASE_REVOKE_ANY`): before this line
/// it would have revoked the lease; now it is `PermissionDenied`, and the lease's epoch is unchanged. The
/// marker is emitted only if both hold. The refusal is audited as `lease.revoke_rejected` (`0x0606`) and
/// this line prints the lease id for the `audit` profile to find echoed.
fn test_lease_revoke_not_owner_refused(foreign: fjell_abi::lease::LeaseId) {
    let before = sys_lease_inspect(SLOT_LEASE_ADMIN, foreign);
    let refused = sys_lease_revoke(SLOT_LEASE_ADMIN, foreign);
    let after = sys_lease_inspect(SLOT_LEASE_ADMIN, foreign);
    match (refused, before, after) {
        (Err(fjell_abi::error::SysError::PermissionDenied), Ok(b), Ok(a)) if b == a => {
            sys_debug_write("neg-test: audit: refused revoke lease arg0=");
            debug_dec(foreign.0 as u64);
            sys_debug_writeln("");
            check(true, M::LEASE_REVOKE_NOT_OWNER_REFUSED);
        }
        (Err(_), _, _) => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
        (Ok(_), _, _) => sys_debug_writeln("NEG:HARNESS:UNEXPECTED_OK"),
    }
}

/// IPC: trigger BLOCKED_CALL_WAKES and LATE_REPLY_REJECTED in one exchange.
///
/// Protocol:
/// 1. neg-test sends BIND_LEASE_AND_CALL_BACK to sample-service (ipc_call).
/// 2. sample-service: creates a lease (RFC-0.42-001 R2: a task binds only leases it
///    created), copies slot 0 → slot 6, binds the lease, replies with the lease id,
///    then calls neg-test back on the leased copy → blocks waiting for reply.
/// 3. neg-test: receives sample-service's callback (immediately from sendq).
/// 4. neg-test: revokes lease → kernel wakes sample-service with LeaseRevoked
///    (sample-service prints NEG:IPC:BLOCKED_CALL_WAKES_ON_REVOKE:PASS).
/// 5. neg-test: sys_ipc_reply → Err (reply edge cancelled by revoke)
///    → prints NEG:IPC:LATE_REPLY_REJECTED:PASS.
fn test_ipc_blocked_call_and_late_reply() {
    // 1+2. Tell sample-service to create a lease, bind it and call us back.
    //    RFC-0.42-001 R2: a task binds only leases it created, so sample-service
    //    makes the lease and names it in the reply.
    let lease_id = match fjell_syscall::sys_ipc_call4(
        SLOT_SAMPLE_EP,
        tags::BIND_LEASE_AND_CALL_BACK,
        [0; 4],
    ) {
        Ok((label, words)) => match lease_from_reply(label, words) {
            Some(id) => id, // sample-service replied and is now calling us back
            None => {
                sys_debug_writeln("neg-test: blocked_call handshake unexpected:");
                debug_u(label as usize);
                return;
            }
        },
        Err(e) => {
            sys_debug_writeln("neg-test: blocked_call handshake unexpected:");
            debug_err(e);
            return;
        }
    };

    // 3. Receive sample-service's callback call.
    //    sample-service is blocked in ipc_call (waiting for our reply).
    //    Its message is already in our endpoint's sendq when we call recv.
    // Receive the callback on our own endpoint — the leased copy that sample-service
    // calls on is a copy of its slot 2, which references object 23 (RFC-0.57-012 D2).
    match sys_ipc_recv(SLOT_OWN_EP) {
        Ok(_) => {
            // Got the CALL_BACK_MSG from sample-service.
            // 4. Revoke the lease — this wakes sample-service (BLOCKED_CALL marker)
            //    and cancels our reply edge. **The record says which call it was woken from** (RFC-0.57-012 D5).
            sys_debug_writeln("neg-test: audit: wake of a blocked call begins");
            let _ = sys_lease_revoke(SLOT_LEASE_ADMIN_ANY, lease_id);
            let_the_system_settle();
            sys_debug_writeln("neg-test: audit: wake of a blocked call ends");

            // 5. Try to reply — the edge is gone (cancelled by revoke above).
            // Fail-closed (RB-01): the marker is emitted ONLY on the two
            // contract-specified errors; anything else is a harness failure.
            // (The label does not matter: the kernel refuses this reply, which is what is tested. It is not a bare `0`, RFC-0.57-008 R2.)
            match fjell_syscall::sys_ipc_reply(tags::REFUSED) {
                // RFC 050: accept BadState (edge cancelled by revoke) or
                // LeaseRevoked (defense-in-depth check in sys_ipc_reply).
                Err(e)
                    if e == fjell_abi::error::SysError::BadState
                        || e == fjell_abi::error::SysError::LeaseRevoked =>
                {
                    check(true, M::IPC_LATE_REPLY);
                    // RFC-0.57-012 D5: the refused reply is recorded, and **with no handle to name** (`arg0` = 0xFFFF): a reply's authority is
                    // the reply edge, and the edge was cancelled, which is `BadState`. Said only for that answer.
                    if e == fjell_abi::error::SysError::BadState {
                        sys_debug_write("neg-test: audit: refused late reply arg0=");
                        debug_dec(0xFFFF);
                        sys_debug_writeln("");
                    }
                }
                Err(e) => {
                    sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
                    debug_err(e);
                }
                Ok(()) => {
                    sys_debug_writeln("NEG:HARNESS:UNEXPECTED_OK");
                }
            }
        }
        Err(e) => {
            sys_debug_writeln("neg-test: ipc late-reply: step3 recv failed:");
            debug_err(e);
            let _ = sys_lease_revoke(SLOT_LEASE_ADMIN_ANY, lease_id);
        }
    }
}

/// POLICY: send CAP_REQUEST as unknown ImageId — default deny expected.
///
/// RFC 040: cap-broker is in Enforcing state (init sent BOOTSTRAP_COMPLETE).
/// ImageId 20 (NEG_TEST) is in the policy table, but no rule names resource class 2 (TaskControl) for it → default deny.
fn test_policy_default_deny() {
    // Resource class 2 = TaskControl, ALL_RIGHTS requested.
    match sys_ipc_call_words(
        SLOT_CAP_BROKER,
        tags::CAP_REQUEST,
        2, // w0 = resource class: TaskControl (requester from attested identity = NEG_TEST, RFC 055)
        0xFF, // w1 = requested rights
        0, // w2 unused
    ) {
        Ok(reply) if reply == tags::CAP_DENIED => {
            check(true, M::POLICY_DEFAULT_DENY);
        }
        other => debug_policy("neg-test: default_deny unexpected:", other),
    }
}

/// POLICY: send BOOTSTRAP_COMPLETE to a broker that is already Enforcing.
///
/// RFC 040: cap-broker transitions Bootstrap→Enforcing exactly once.
/// A second BOOTSTRAP_COMPLETE is answered `REFUSED`.
fn test_policy_bootstrap_guard() {
    match sys_ipc_call_words(SLOT_CAP_BROKER, tags::BOOTSTRAP_COMPLETE, 0, 0, 0) {
        Ok(reply) if reply == tags::REFUSED => {
            check(true, M::POLICY_BOOTSTRAP_GUARD);
        }
        other => debug_policy("neg-test: bootstrap_guard unexpected:", other),
    }
}

/// POLICY: deny takes precedence over allow for same requester + resource.
///
/// NEG_TEST (ImageId 20) has both a Deny and an Allow rule for Config.
/// Phase 1 (deny scan) fires first → returns CAP_DENIED → BROKER-002.
fn test_policy_deny_priority() {
    // Resource class 6 = Config.
    match sys_ipc_call_words(
        SLOT_CAP_BROKER,
        tags::CAP_REQUEST,
        6,    // w0 = resource: Config (requester = attested NEG_TEST, RFC 055)
        0xFF, // w1 = requested rights
        0,    // w2 unused
    ) {
        Ok(reply) if reply == tags::CAP_DENIED => {
            check(true, M::POLICY_DENY_PRIORITY);
        }
        other => debug_policy("neg-test: deny_priority unexpected:", other),
    }
}

/// POLICY: sender identity cannot be spoofed — broker uses attested ImageId.
///
/// RFC 055: neg-test requests MmioRegion (resource class 4), which STORAGED
/// is allowed but NEG_TEST is not.  Before RFC 055, a malicious caller could
/// pass w0=STORAGED(10) and potentially get a grant.  After RFC 055, the
/// broker ignores the payload for identity and uses the kernel-attested
/// sender_image_id = NEG_TEST(20) → default deny fires.
fn test_policy_identity_spoofing() {
    match sys_ipc_call_words(
        SLOT_CAP_BROKER,
        tags::CAP_REQUEST,
        4,    // w0 = resource: MmioRegion (STORAGED can get this; NEG_TEST cannot)
        0xFF, // w1 = requested rights
        0,
    ) {
        Ok(reply) if reply == tags::CAP_DENIED => {
            check(true, M::POLICY_IDENTITY_SPOOFING_REJECTED);
        }
        other => debug_policy("neg-test: identity_spoofing unexpected:", other),
    }
}

// ── Capability installation (RFC-0.45-002, closes E-123) ──────────────────────
//
// `neg-test` holds no install **authority**, and must not: its one `CapInstall`-kind capability
// (slot 26) has no rights, so it can only be refused. The kernel's refusals of a real
// *holder* (rights outside the envelope, a lease it does not own, a full CSpace, ...) are
// shown on the host against `fjell_cap::install::check_install`, and the broker -- the one
// holder -- is shown here, end to end, through its real policy.

/// `CapRights::SEND`: the one right `NEG_TEST`'s policy rule confers. **Not a copy of its bit**: the constant is the kernel's.
const RIGHT_SEND_BIT: usize = fjell_cap::CapRights::SEND.0 as usize;
/// Broker resource classes, as the broker's own `ResourceClass` numbers them on the wire (RFC-0.57-002 Amendment 6: they were written here
/// as `1` and `7`, under a comment that said what they were meant to equal).
const CLASS_ENDPOINT: usize = fjell_cap_broker::ResourceClass::Endpoint as usize;
const CLASS_SEMANTIC: usize = fjell_cap_broker::ResourceClass::Semantic as usize;

/// What the broker's reply to an `Endpoint` request carries (RFC-0.46-001: four words, not a packed label).
struct Grant {
    handle: CapHandle,
    lease: fjell_abi::lease::LeaseId,
    requester_tid: usize,
}

enum GrantOutcome {
    Granted(Grant),
    Denied,
    /// The call itself failed, or the broker said something that is neither.
    Failed,
}

/// Ask the broker for the `SEND`-only `Endpoint` grant `NEG_TEST`'s policy rule allows.
fn request_endpoint_grant() -> GrantOutcome {
    match fjell_syscall::sys_ipc_call4(
        SLOT_CAP_BROKER,
        tags::CAP_REQUEST,
        [CLASS_ENDPOINT, 0, RIGHT_SEND_BIT, 0],
    ) {
        Ok((label, w)) if label == tags::CAP_GRANTED => GrantOutcome::Granted(Grant {
            handle: CapHandle(w[0] as u32),
            lease: fjell_abi::lease::LeaseId(w[1] as u32),
            requester_tid: w[2],
        }),
        Ok((label, _)) if label == tags::CAP_DENIED => GrantOutcome::Denied,
        _ => GrantOutcome::Failed,
    }
}

/// CAP_INSTALL: the syscall is dispatched, and authority is checked first.
///
/// Before RFC-0.45-002 every call was `UnknownSyscall`. `neg-test` is not allowed to
/// install anything, so the refusal it can reach is the first one: through a capability
/// that is not a `CapInstall` (`WrongType`) and through a slot with nothing in it
/// (`SlotEmpty` since RFC-0.47-001 -- one error map; it was `InvalidCap` while the funnel's wrapper had its own). Each refusal is audited as `cap.install_rejected`; the trail is what
/// gates a runtime install (`capability-topology` sees only spawn-time ones).
fn test_cap_install_without_authority() {
    use fjell_abi::error::SysError;
    check_err(
        sys_cap_install(
            CapHandle(SLOT_OWN_EP),
            CapHandle(SLOT_OWN_EP), // the source: a capability this task really holds
            RIGHT_SEND_BIT as u64,
            fjell_abi::lease::LeaseId(1),
        ),
        SysError::WrongType,
        M::CAP_INSTALL_WITHOUT_AUTHORITY,
    );
    // The right, specifically: right kind, no `CAP_INSTALL`. Only the rights check can refuse.
    check_err(
        sys_cap_install(
            CapHandle(SLOT_INSTALL_NO_RIGHT),
            CapHandle(SLOT_OWN_EP),
            RIGHT_SEND_BIT as u64,
            fjell_abi::lease::LeaseId(1),
        ),
        SysError::PermissionDenied,
        M::CAP_INSTALL_WITHOUT_RIGHT,
    );
    check_err(
        sys_cap_install(
            CapHandle(SLOT_NEVER_GRANTED),
            CapHandle(SLOT_OWN_EP),
            RIGHT_SEND_BIT as u64,
            fjell_abi::lease::LeaseId(1),
        ),
        SysError::SlotEmpty,
        M::CAP_INSTALL_EMPTY_SLOT,
    );
}

/// POLICY (RFC-0.45-002 R5/R8): a grant installs a usable capability, and revoking its
/// lease kills it -- `BROKER-004`, which until now was a comment.
fn test_policy_grant_installs_and_revoke_kills() {
    use fjell_abi::error::SysError;
    let Grant { handle, lease, .. } = match request_endpoint_grant() {
        GrantOutcome::Granted(g) => g,
        GrantOutcome::Denied => {
            sys_debug_writeln("neg-test: grant was denied");
            return;
        }
        GrantOutcome::Failed => {
            setup_failed("grant: broker call");
            return;
        }
    };

    // Usable: the handle resolves to an `Endpoint` capability and carries exactly what was
    // asked. `RECV` was *not* asked for, so a receive reaches the rights check and is refused
    // there -- not `InvalidCap` (nothing installed), not `WrongType`.
    check_err(
        sys_ipc_recv(handle.0),
        SysError::PermissionDenied,
        M::POLICY_GRANT_INSTALLS_USABLE_CAP,
    );

    // R7: the grantee asks the broker to revoke the lease it was granted under.
    match sys_ipc_call_words(SLOT_CAP_BROKER, tags::CAP_REVOKE, lease.0 as usize, 0, 0) {
        // The success it expects, by name -- not "anything but the refusal" (RFC-0.57-008 A3).
        Ok(v) if v == tags::CAP_REVOKED => {}
        _ => {
            setup_failed("grant: CAP_REVOKE of own grant was refused");
            let _ = _sys_cap_drop(handle);
            return;
        }
    }
    // `SEND` is held, so the rights check passes; the only thing left to refuse is the lease.
    check_err(
        sys_ipc_send(handle.0, 0),
        SysError::LeaseRevoked,
        M::POLICY_GRANT_REVOKE_KILLS_CAP,
    );
    let _ = _sys_cap_drop(handle);
}

/// POLICY (R7): the broker will not revoke a lease it did not grant.
///
/// `neg-test` creates a lease of its own and asks the broker -- which holds a `LeaseAdmin`
/// able to revoke *any* lease -- to revoke it. The broker must refuse, and the lease's epoch
/// must be exactly as it was: a refusal that revoked anyway would be the confused deputy.
fn test_policy_revoke_foreign_lease_refused() {
    let lease = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
        Ok(l) => l,
        Err(_) => {
            setup_failed("foreign revoke: lease_create");
            return;
        }
    };
    let before = sys_lease_inspect(SLOT_LEASE_ADMIN, lease);
    let reply = sys_ipc_call_words(SLOT_CAP_BROKER, tags::CAP_REVOKE, lease.0 as usize, 0, 0);
    let after = sys_lease_inspect(SLOT_LEASE_ADMIN, lease);
    match (reply, before, after) {
        (Ok(v), Ok(b), Ok(a)) if v == tags::REFUSED && b == a => {
            check(true, M::POLICY_REVOKE_FOREIGN_LEASE_REFUSED);
        }
        (r, _, _) => debug_policy("neg-test: foreign revoke unexpected:", r),
    }
    let _ = sys_lease_revoke(SLOT_LEASE_ADMIN, lease);
}

/// POLICY (R6): an *allowed* class with no installable mapping is refused.
///
/// `NEG_TEST` has an `Allow` rule for `Semantic` that confers nothing. It used to fall
/// into `_ => Endpoint`; now the broker refuses it, and says why on the console -- which the
/// profile requires, so a refusal by *default deny* (a different, earlier path) cannot pass.
fn test_policy_unmapped_class_refused() {
    match sys_ipc_call_words(
        SLOT_CAP_BROKER,
        tags::CAP_REQUEST,
        CLASS_SEMANTIC,
        0,
        RIGHT_SEND_BIT,
    ) {
        Ok(reply) if reply == tags::CAP_DENIED => {
            check(true, M::POLICY_UNMAPPED_CLASS_REFUSED);
        }
        other => debug_policy("neg-test: unmapped class unexpected:", other),
    }
}

// ── Lease slots (RFC-0.46-001, closes E-110) ──────────────────────────────────
//
// Run after the audit section: each revocation is an audit record, and the audit scenarios assume a ring
// that has not been flooded.

/// A bound on how many create/revoke cycles any scenario below will attempt: **the table's capacity plus a margin**,
/// derived from `fjell_abi::lease::MAX_LEASES` and not a second literal (RFC-0.48-001 D1 condition i). Allocation
/// takes a never-used slot while any exists and reclaims a revoked one only when none is left, so a scenario that
/// cycles *fewer* times than the table has slots never reaches reclamation at all and **passes having tested
/// nothing**: the literals this replaced (100 and 40) were chosen against a 32-slot table, and the day the table grew to
/// 128 they would have kept every marker green while exercising none of it. A table that never recycles fails inside
/// this bound; one that does is observed doing so.
const LEASE_CYCLE_BOUND: usize = fjell_abi::lease::MAX_LEASES + 8;

/// Cycles the recycling scenario runs: past the capacity, so reclamation must have happened for every create to succeed.
const RECYCLE_CYCLES: usize = fjell_abi::lease::MAX_LEASES + 8;

/// Yield long enough for `auditd` to print what the last revocation queued. Every revoke is an audit
/// record and the ring holds 256: a scenario that revokes in a tight loop overflows it, `auditd` then
/// prints a second `{"gap":...}` notice, and the `audit` profile's accounting check (which expects one,
/// for the burst) reads it as misplaced -- the first version of this block did exactly that.
///
/// **Sized by what a cycle costs, not by a round number (RFC-0.48-001).** A revocation queues *two* records
/// (`lease.revoked` and the `ipc.denied` the cancellation of blocked callers appends), and `auditd` prints them a byte at
/// a time through the debug syscall, so draining one cycle takes on the order of a hundred yields. 60 was enough for the
/// 72 cycles a 32-slot table needed to reach reclamation (144 records -- *less than the ring*, so it never overflowed
/// whatever the pace); the 128-slot table needs ~270 cycles (540 records), and at 60 the ring overflowed *inside* the
/// scenario and the audit profile's accounting check correctly refused the extra gap notices.
const AUDITD_KEEP_UP_YIELDS: u32 = 160;

fn let_auditd_keep_up() {
    for _ in 0..AUDITD_KEEP_UP_YIELDS {
        sys_yield();
    }
}

/// R-R: create and revoke far more leases than there are slots. Before 0.46 the 33rd create failed
/// `NoMemory` and so did every later one.
fn test_lease_slots_are_recycled() {
    let mut reused = false;
    for _ in 0..RECYCLE_CYCLES {
        let l = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
            Ok(l) => l,
            Err(e) => {
                sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
                debug_err(e);
                return;
            }
        };
        reused |= l.generation() > 0;
        if sys_lease_revoke(SLOT_LEASE_ADMIN, l).is_err() {
            setup_failed("slots_recycled: revoke");
            return;
        }
        let_auditd_keep_up();
    }
    // Every create succeeded, and a reused slot's id says so.
    check(reused, M::LEASE_SLOTS_RECYCLED);
}

/// R5 / the ABA: a capability bound to a lease whose slot is later reclaimed and reused still answers
/// `LeaseRevoked` -- through every create/revoke cycle, including the one that reuses its slot.
fn test_lease_stale_binding_stays_revoked() {
    use fjell_abi::error::SysError;
    let copied = match sys_cap_copy(CapHandle(SLOT_OWN_EP), SLOT_SCRATCH_A) {
        Ok(h) => h,
        Err(_) => {
            setup_failed("stale_binding: copy");
            return;
        }
    };
    let l = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
        Ok(l) => l,
        Err(_) => {
            setup_failed("stale_binding: lease_create");
            let _ = _sys_cap_drop(copied);
            return;
        }
    };
    if sys_cap_bind_lease(copied, l).is_err() || sys_lease_revoke(SLOT_LEASE_ADMIN, l).is_err() {
        setup_failed("stale_binding: bind and revoke");
        let _ = _sys_cap_drop(copied);
        return;
    }
    let mut still_revoked = matches!(sys_cap_inspect(copied), Err(SysError::LeaseRevoked));
    let mut slot_reused = false;
    for _ in 0..LEASE_CYCLE_BOUND {
        let n = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
            Ok(n) => n,
            Err(_) => {
                setup_failed("stale_binding: lease_create in cycle");
                break;
            }
        };
        // The slot is reused when the index repeats -- *not* when the generation advanced: that is the
        // thing under test (and the recycling scenario above checks the bump), and keying this on it
        // would let a table that forgot to bump the generation skip the ABA check it exists to make.
        if n.index() == l.index() {
            slot_reused = true;
        }
        // The window the generation exists for is HERE: the new incarnation is `Active`, and the old
        // binding must not be usable against it. (The first version of this scenario looked only after
        // revoking `n`, when the slot is inactive again and any binding is dead for that reason alone --
        // so the mutations that break the ABA defence stayed green.)
        still_revoked &= matches!(sys_cap_inspect(copied), Err(SysError::LeaseRevoked));
        let _ = sys_lease_revoke(SLOT_LEASE_ADMIN, n);
        let_auditd_keep_up();
        still_revoked &= matches!(sys_cap_inspect(copied), Err(SysError::LeaseRevoked));
        if slot_reused {
            break;
        }
    }
    let _ = _sys_cap_drop(copied);
    // The slot must really have been reused (else the test showed nothing), and the binding stayed dead.
    check(
        slot_reused && still_revoked,
        M::LEASE_STALE_BINDING_STAYS_REVOKED,
    );
}

/// `sys_lease_inspect` returns the epoch -- and an id is not an epoch. A fresh lease reads some epoch `e` (not its own id
/// unless that is a coincidence the second half rules out), and after `sys_lease_revoke` it reads exactly `e + 1`. This
/// is what makes the other scenarios' *"the epoch is exactly as it was"* able to fail (0.48: they compared the lease id
/// with itself, because the kernel never wrote the register the wrapper reads).
fn test_lease_inspect_reports_the_epoch() {
    let l = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
        Ok(l) => l,
        Err(_) => {
            setup_failed("inspect_epoch: lease_create");
            return;
        }
    };
    let before = sys_lease_inspect(SLOT_LEASE_ADMIN, l);
    let revoked = sys_lease_revoke(SLOT_LEASE_ADMIN, l);
    let after = sys_lease_inspect(SLOT_LEASE_ADMIN, l);
    match (before, revoked, after) {
        (Ok(b), Ok(_), Ok(a)) if a.0 == b.0 + 1 => {
            sys_debug_writeln(M::LEASE_INSPECT_REPORTS_EPOCH)
        }
        (Ok(_), Ok(_), Ok(_)) => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
        _ => setup_failed("inspect_epoch: inspect or revoke"),
    }
    let_auditd_keep_up();
}

/// R-Q: an owner is refused by its quota before it takes the table, with the quota's own error, and
/// another owner (`cap-broker`) can still create a lease while it is at that quota.
fn test_lease_owner_quota() {
    use fjell_abi::error::SysError;
    let mut held: [Option<fjell_abi::lease::LeaseId>; LEASE_CYCLE_BOUND] =
        [None; LEASE_CYCLE_BOUND];
    let mut n = 0usize;
    let mut refusal = None;
    while n < LEASE_CYCLE_BOUND {
        match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
            Ok(l) => {
                held[n] = Some(l);
                n += 1;
            }
            Err(e) => {
                refusal = Some(e);
                break;
            }
        }
    }
    // Exactly the quota's error -- not `NoMemory`, not `LeaseTableFull` -- and well short of the bound.
    check(
        refusal == Some(SysError::LeaseQuotaExceeded) && n >= 1 && n < LEASE_CYCLE_BOUND,
        M::LEASE_OWNER_QUOTA_ENFORCED,
    );
    // While this task sits at its quota another owner still gets a lease: the broker creates one per grant.
    match request_endpoint_grant() {
        GrantOutcome::Granted(g) => {
            check(true, M::LEASE_QUOTA_DOES_NOT_STARVE_OTHERS);
            let _ = sys_ipc_call_words(SLOT_CAP_BROKER, tags::CAP_REVOKE, g.lease.0 as usize, 0, 0);
            let _ = _sys_cap_drop(g.handle);
        }
        _ => sys_debug_writeln("neg-test: quota: another owner could not get a lease"),
    }
    for l in held.iter().flatten() {
        let _ = sys_lease_revoke(SLOT_LEASE_ADMIN, *l);
        let_auditd_keep_up();
    }
}

/// R-G: the 0.45 request-then-abandon loop (ask, never revoke) is refused after a bounded number of
/// grants -- with the broker's own reason, which the profile requires -- and this task can still create a
/// lease afterwards.
fn test_policy_abandon_loop_bounded() {
    const ASK_BOUND: usize = 8;
    let mut held: [Option<Grant>; ASK_BOUND] = [const { None }; ASK_BOUND];
    let mut granted = 0usize;
    let mut denied = false;
    while granted < ASK_BOUND {
        match request_endpoint_grant() {
            GrantOutcome::Granted(g) => {
                held[granted] = Some(g);
                granted += 1;
            }
            GrantOutcome::Denied => {
                denied = true;
                break;
            }
            GrantOutcome::Failed => break,
        }
    }
    // Still able to create a lease of our own after the loop (the broker's share is bounded, so the
    // table is not ours or its to lose).
    let still_creates = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
        Ok(l) => {
            let _ = sys_lease_revoke(SLOT_LEASE_ADMIN, l);
            true
        }
        Err(_) => false,
    };
    check(
        denied && granted >= 1 && granted < ASK_BOUND && still_creates,
        M::POLICY_ABANDON_LOOP_BOUNDED,
    );
    for g in held.iter().flatten() {
        let _ = sys_ipc_call_words(SLOT_CAP_BROKER, tags::CAP_REVOKE, g.lease.0 as usize, 0, 0);
        let _ = _sys_cap_drop(g.handle);
        let_auditd_keep_up();
    }
}

// ── Audit trail (RFC-0.41-001) ────────────────────────────────────────────────
//
// These tests do not read the trail. They **cause** things, print what they
// caused, and the `audit` profile checks that `auditd` -- the one consumer that
// renders the trail, and now a live one -- printed them. RFC-0.40-002 and RFC 041
// asserted inside this service (draining the ring itself) because `auditd` could see
// nothing after boot; that was a workaround for a blind consumer, and it also competes
// with a live one for the same ring, so it is gone. See `tests/qemu/profiles/audit.toml`.

/// First unknown-syscall number used as a probe record. The kernel appends one audit
/// record per unknown syscall whose `arg0` is the number issued -- a record a test can
/// cause at will, with a value it chooses, that no other task produces.
const PROBE_BASE: usize = 0x4155_0000;

/// Issue the probe `nr` (the caller prints which one it was); say so if the kernel did not answer `UnknownSyscall`.
fn audit_probe(nr: usize) {
    // A probe that the kernel did not answer `UnknownSyscall` caused no record: the trail the tests read would be short by one.
    if fjell_syscall::sys_probe_unknown(nr) != fjell_abi::error::SysError::UnknownSyscall {
        setup_failed("audit_probe: the kernel dispatched a number that was meant to be unknown");
    }
}

/// Let the rest of the system finish starting, and `auditd` print everything it queued.
fn test_audit_settle() {
    let_the_system_settle();
    sys_debug_writeln("neg-test: audit tests begin (the system has settled)");
}

/// Yield until the rest of the system has finished starting and `auditd` has printed
/// everything it queued.
fn let_the_system_settle() {
    for _ in 0..30_000 {
        sys_yield();
    }
}

/// R10 / E-102: a revocation raised **after boot** must appear in `auditd`'s own
/// output, as a revocation. This only causes it: create a lease, revoke it, and say
/// which one.
fn test_audit_revocation_reaches_the_trail() {
    let lease_id = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
        Ok(id) => id,
        Err(_) => {
            setup_failed("audit_revocation: lease_create");
            return;
        }
    };
    if sys_lease_revoke(SLOT_LEASE_ADMIN, lease_id).is_err() {
        setup_failed("audit_revocation: revoke");
        return;
    }
    sys_debug_write("neg-test: audit: revoked lease arg0=");
    debug_dec(lease_id.0 as u64);
    sys_debug_writeln("");
}

/// RFC-0.45-002 R4: a runtime install, and a refused one, must reach the trail **under
/// their own names** -- `cap.installed` (`0x0601`) and `cap.install_rejected` (`0x0602`),
/// not `internal` (the E-092 shape). This is what gates a runtime install:
/// `capability-topology` and `object-zero` compare spawn-time installs and cannot see one.
///
/// It runs here, after the settle, and not with the policy scenarios: the install records
/// are appended while the rest of the system is still starting, and the ring drops what
/// `auditd` has not yet drained (a `{"gap":...}` notice, not a record) -- which the first
/// version of this scenario, placed early, showed.
///
/// This only causes the two records and says which; the profile requires `auditd`'s own
/// output to show them. The grant is revoked and dropped again, so the CSpace is as found.
fn test_audit_install_reaches_the_trail() {
    use fjell_abi::lease::LeaseId;
    // A refused install: through a capability that is not a `CapInstall`. It reached no
    // target, so its record names 0xFFFF.
    let refused = sys_cap_install(
        CapHandle(SLOT_OWN_EP),
        CapHandle(SLOT_OWN_EP),
        RIGHT_SEND_BIT as u64,
        LeaseId(1),
    );
    if refused.is_err() {
        sys_debug_write("neg-test: audit: refused install arg0=");
        debug_dec(0xFFFF);
        sys_debug_writeln("");
    } else {
        sys_debug_writeln("NEG:HARNESS:UNEXPECTED_OK");
    }
    // A granted one: `arg0` of its record is the task it was installed into -- this one.
    let Grant {
        handle,
        lease,
        requester_tid,
    } = match request_endpoint_grant() {
        GrantOutcome::Granted(g) => g,
        _ => {
            setup_failed("audit_install: grant");
            return;
        }
    };
    sys_debug_write("neg-test: audit: installed cap arg0=");
    debug_dec(requester_tid as u64);
    sys_debug_writeln("");
    let _ = sys_ipc_call_words(SLOT_CAP_BROKER, tags::CAP_REVOKE, lease.0 as usize, 0, 0);
    let _ = _sys_cap_drop(handle);
    // Let `auditd` print what this queued before the next scenario starts. The lost-wakeup
    // sweep that follows measures *when* a record is printed relative to its round, and its
    // window depends on `auditd` having no backlog: without this, this scenario's records
    // were still being printed when the sweep began, and its first probe was "echoed too
    // late" (the first run of this scenario showed exactly that).
    let_the_system_settle();
}

// ── RFC-0.57-012 D5 (E-206): a record says what happened ────────────────────────────────────────────

/// A capability minted from `SLOT_OWN_EP` into `SLOT_TRAIL_SUBJECT` with exactly `rights`, not bound to any lease.
fn minted_for_the_trail(rights: fjell_cap::CapRights, what: &str) -> Option<CapHandle> {
    match sys_cap_mint(CapHandle(SLOT_OWN_EP), SLOT_TRAIL_SUBJECT, rights.0) {
        Ok(h) => Some(h),
        Err(_) => {
            setup_failed(what);
            None
        }
    }
}

/// Say that `got` is what the scenario expected and the first number of its record (`arg0`), for the `audit` profile to find echoed
/// (`neg-test: audit: <what> arg0=<slot>`). A different answer is a harness failure, not a result: the record is about what the
/// kernel did, and it is only looked for if the kernel did the thing.
fn said_refused(
    what: &str,
    arg0: u64,
    got: Result<(), fjell_abi::error::SysError>,
    expected: fjell_abi::error::SysError,
) {
    if got == Err(expected) {
        sys_debug_write("neg-test: audit: ");
        sys_debug_write(what);
        sys_debug_write(" arg0=");
        debug_dec(arg0);
        sys_debug_writeln("");
    } else {
        sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
        sys_debug_writeln(what);
    }
}

/// RFC-0.57-012 D5: **a refusal is recorded with what was refused and why**, and a success is not recorded as a refusal.
///
/// Each case causes one refusal the kernel used to leave no record of (the right was missing, the slot was empty) or to record with a
/// result of `0` (the error was not written), and prints its slot; the `audit` profile requires `auditd`'s own output to show it with the
/// number of the system call and the error. `ipc.denied`: `arg0` = the slot of the handle, `arg1` = the number of the system call,
/// `result` = the error. `cap.copy`/`cap.mint`: `arg0` = the source slot, `arg1` = the destination slot. `cap.drop`: `arg0` = the slot.
fn test_audit_refusals_say_what_happened() {
    use fjell_abi::error::SysError as E;
    use fjell_cap::CapRights as R;
    // IPC with a right missing: one handle each, with every ordinary right except the one the call needs.
    if let Some(h) = minted_for_the_trail(R::RECV | R::COPY, "audit_refusals: send") {
        let got = fjell_syscall::sys_ipc_send(h.0, tags::REFUSED);
        said_refused(
            "refused send without right",
            SLOT_TRAIL_SUBJECT as u64,
            got,
            E::PermissionDenied,
        );
        let _ = _sys_cap_drop(h);
    }
    if let Some(h) = minted_for_the_trail(R::SEND | R::COPY, "audit_refusals: receive") {
        let got = fjell_syscall::sys_ipc_recv(h.0).map(|_| ());
        said_refused(
            "refused receive without right",
            SLOT_TRAIL_SUBJECT as u64,
            got,
            E::PermissionDenied,
        );
        let got = fjell_syscall::sys_ipc_try_recv(h).map(|_| ());
        said_refused(
            "refused try_receive without right",
            SLOT_TRAIL_SUBJECT as u64,
            got,
            E::PermissionDenied,
        );
        let _ = _sys_cap_drop(h);
    }
    if let Some(h) = minted_for_the_trail(R::SEND | R::RECV | R::COPY, "audit_refusals: call") {
        let got = fjell_syscall::sys_ipc_call(h.0, tags::REFUSED).map(|_| ());
        said_refused(
            "refused call without right",
            SLOT_TRAIL_SUBJECT as u64,
            got,
            E::PermissionDenied,
        );
        let _ = _sys_cap_drop(h);
    }
    // A slot that holds nothing.
    let got = fjell_syscall::sys_ipc_send(SLOT_NEVER_GRANTED, tags::REFUSED);
    said_refused(
        "refused send on an empty slot",
        SLOT_NEVER_GRANTED as u64,
        got,
        E::SlotEmpty,
    );

    // A copy into a slot that is taken, and one without the COPY right.
    if let Some(h) = minted_for_the_trail(R::SEND | R::COPY | R::MINT, "audit_refusals: copy") {
        match sys_cap_copy(h, SLOT_TRAIL_DST) {
            Ok(d) => {
                let got = sys_cap_copy(h, SLOT_TRAIL_DST).map(|_| ());
                said_refused(
                    "refused copy into a taken slot",
                    h.0 as u64,
                    got,
                    E::SlotOccupied,
                );
                // A mint that asks for a right the source does not have.
                let got = sys_cap_mint(h, SLOT_NEVER_GRANTED, R::RECV.0).map(|_| ());
                said_refused(
                    "refused mint of more rights",
                    h.0 as u64,
                    got,
                    E::RightsExceed,
                );
                let _ = _sys_cap_drop(d);
            }
            Err(_) => setup_failed("audit_refusals: copy setup"),
        }
        let _ = _sys_cap_drop(h);
    }
    if let Some(h) = minted_for_the_trail(R::SEND | R::MINT, "audit_refusals: copy without right") {
        let got = sys_cap_copy(h, SLOT_TRAIL_DST).map(|_| ());
        said_refused(
            "refused copy without right",
            h.0 as u64,
            got,
            E::PermissionDenied,
        );
        let _ = _sys_cap_drop(h);
    }
    // A drop of a slot that holds nothing (D13: `cap_drop` records a refusal, and answers `SlotEmpty` for an empty slot).
    let got = _sys_cap_drop(CapHandle(SLOT_NEVER_GRANTED));
    said_refused(
        "refused drop of an empty slot",
        SLOT_NEVER_GRANTED as u64,
        got,
        E::SlotEmpty,
    );
    let_the_system_settle();
}

/// RFC-0.57-012 D5: **a revocation that nobody waited on leaves `lease.revoked` and no `ipc.denied`.** It used to leave one beside every
/// revocation -- 283 of the 284 in a boot -- with the lease and the epoch where a slot and a call belong, and a result of `0`.
fn test_audit_revocation_alone_is_not_a_denial() {
    sys_debug_writeln("neg-test: audit: quiet revocation begins");
    let lease_id = match sys_lease_create(SLOT_LEASE_ADMIN, 0) {
        Ok(id) => id,
        Err(_) => {
            setup_failed("audit_quiet_revocation: lease_create");
            return;
        }
    };
    if sys_lease_revoke(SLOT_LEASE_ADMIN, lease_id).is_err() {
        setup_failed("audit_quiet_revocation: revoke");
        return;
    }
    sys_debug_write("neg-test: audit: quiet revoked lease arg0=");
    debug_dec(lease_id.0 as u64);
    sys_debug_writeln("");
    let_the_system_settle();
    sys_debug_writeln("neg-test: audit: quiet revocation ends");
}

/// RFC-0.57-012 D5: **a program that goes on asking after its lease is gone cannot fill the trail.** A copy of the endpoint is bound to a
/// lease, the lease is revoked, and the program asks to receive on it a thousand times: every one is refused with `LeaseRevoked`. The
/// first is recorded in full, and then the 2nd, 4th, 8th and so on as `refused.again` with how many there have been -- ten records, the
/// last saying 512 -- and **no gap notice**: a thousand records would have overflowed the 256-slot ring (nothing runs `auditd` while this
/// loops). The profile requires the last of them and forbids `{"gap"` between the two window lines.
fn test_audit_refusing_again_is_counted() {
    use fjell_cap::CapRights as R;
    let Some(h) = minted_for_the_trail(R::RECV | R::COPY, "audit_refusing_again: mint") else {
        return;
    };
    let revoked = sys_lease_create(SLOT_LEASE_ADMIN, 0).ok().filter(|lease| {
        sys_cap_bind_lease(h, *lease).is_ok() && sys_lease_revoke(SLOT_LEASE_ADMIN, *lease).is_ok()
    });
    if revoked.is_none() {
        setup_failed("audit_refusing_again: lease");
        let _ = _sys_cap_drop(h);
        return;
    }
    sys_debug_writeln("neg-test: audit: a thousand refusals begin");
    let mut refused = 0u32;
    for _ in 0..1000 {
        if fjell_syscall::sys_ipc_try_recv(h) == Err(fjell_abi::error::SysError::LeaseRevoked) {
            refused += 1;
        }
    }
    if refused == 1000 {
        sys_debug_write("neg-test: audit: refused again count=");
        debug_dec(refused as u64);
        sys_debug_writeln("");
    } else {
        sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
    }
    let _ = _sys_cap_drop(h);
    let_the_system_settle();
    sys_debug_writeln("neg-test: audit: a thousand refusals end");
}

/// R4: the lost wakeup, really run.
///
/// `auditd` drains until the kernel says empty and then calls `sys_audit_wait`. The
/// hazard is a record appended in the window between the two: after the drain that
/// found the ring empty, before the wait. That window is one scheduling turn wide --
/// every trap ends in a scheduling decision, so when `auditd`'s empty drain returns
/// the other runnable task gets exactly one turn before `auditd` reaches its wait.
///
/// So this test sweeps for it. Each round issues a probe `A`, which wakes `auditd`
/// and starts its cycle (drain, print the record in about a dozen traps, drain again,
/// find the ring empty, wait); then waits `k` non-appending traps (a yield appends
/// nothing: `TaskSwitch` is not recorded); then issues a probe `B`. As `k` grows from 0,
/// `B` lands first before `auditd` has printed `A` (an ordinary non-empty drain), then,
/// for some `k`, in the one-turn window between the empty drain and the wait, then
/// after `auditd` has parked (an ordinary wake). The profile requires every probe's
/// record to have been printed **before the round's `settled` line**: a `B` that fell
/// in the window and was slept through would not be missing for good (the next append
/// flushes it) -- it would be *late*, and late is what is asserted against.
///
/// Whether a round really entered the window is not taken on trust. `sys_audit_wait`
/// reports whether it parked, `auditd` says so when it did not (`auditd: wait did not
/// park`), and the profile requires at least one such line between the `sweep begins`
/// and `sweep ends` lines printed here -- so a sweep that stops reaching the window
/// (its position depends on how many traps `auditd` spends per record) fails instead of
/// passing without touching the guard (R11).
fn test_audit_wake_is_not_lost() {
    const ROUNDS: usize = 120;
    sys_debug_writeln("neg-test: audit sweep begins");
    for k in 0..ROUNDS {
        let a = PROBE_BASE + 2 * k;
        let b = a + 1;
        audit_probe(a);
        for _ in 0..k {
            sys_yield();
        }
        audit_probe(b);
        for nr in [a, b] {
            sys_debug_write("neg-test: audit probe nr=");
            debug_dec(nr as u64);
            sys_debug_writeln("");
        }
        // Let `auditd` run: it prints a record in about a dozen traps.
        for _ in 0..400 {
            sys_yield();
        }
        sys_debug_writeln("neg-test: audit settled");
    }
    sys_debug_writeln("neg-test: audit sweep ends");
}

/// R6: a loss is reported, with the right count.
///
/// Issue a burst of probe records far larger than the ring and say how many and from
/// where. The ring drops the newest when full and `auditd`'s printing is slower than
/// this loop appends, so most of the burst overflows. The profile requires the trail
/// to **account** for it: probes printed + records the gap notices declare lost ==
/// the burst, and at least one lost.
fn test_audit_overflow_is_reported() {
    const BURST: usize = 600;
    const BURST_BASE: usize = 0x4156_0000;
    sys_debug_writeln("neg-test: audit burst begins");
    for i in 0..BURST {
        audit_probe(BURST_BASE + i);
    }
    sys_debug_write("neg-test: audit burst: count=");
    debug_dec(BURST as u64);
    sys_debug_write(" base=");
    debug_dec(BURST_BASE as u64);
    sys_debug_writeln("");
    // Let the trail catch up before the next tests add records of their own.
    for _ in 0..6000 {
        sys_yield();
    }
}

/// SVC: spawn svc-timeout; yield N times; it never sent READY → timeout detected.
///
/// The "timeout" is cooperative: after READY_WAIT_YIELDS yields without the
/// service exiting or self-completing, we declare a start timeout.
/// The service is still alive (Runnable/Blocked) — not faulted, not exited.
fn test_svc_start_timeout() {
    const READY_WAIT_YIELDS: u32 = 20;

    // RFC-0.51-001: make the child land in a **reused** task slot, on purpose. Spawn one and destroy it; the next spawn takes the slot it
    // frees. (Whether an earlier destroy had already happened used to be luck, and a task in a reused slot could use none of its
    // capabilities -- an intermittent `WRONG_ERROR` in three profiles.) The marker below says the reuse happened.
    if let Ok((dummy, _)) = sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::SVC_TIMEOUT) {
        let _ = sys_task_kill(SLOT_TASK_CONTROL, dummy);
    }
    // Spawn the timeout-test service. RFC-0.48-001: the kernel also hands back the new task's **boot lease**, which this
    // task now owns (it asked for the spawn), and which every capability the child was granted is bound to.
    let (handle, boot_lease) = match sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::SVC_TIMEOUT) {
        Ok(r) => r,
        Err(_) => {
            setup_failed("svc_timeout: spawn");
            return;
        }
    };
    // handle = index | generation << 16: a generation other than 0 means the slot has been used before.
    check((handle >> 16) != 0, M::SVC_CHILD_IN_REUSED_SLOT);
    if sys_task_start(SLOT_TASK_CONTROL, handle, 0, 0).is_err() {
        setup_failed("svc_timeout: start");
        return;
    }

    // Wait READY_WAIT_YIELDS cooperative cycles.
    for _ in 0..READY_WAIT_YIELDS {
        sys_yield();
    }

    // Check: task is still alive (running) — READY was never sent.
    // TaskLifecycle: Running=2, Runnable=1, Blocked=3 all mean "alive but no READY".
    match sys_task_status(SLOT_TASK_CONTROL, handle) {
        Ok(lc)
            if lc == TaskLifecycle::Running as u8
                || lc == TaskLifecycle::Runnable as u8
                || lc == TaskLifecycle::Blocked as u8 =>
        {
            // The service is alive and has said nothing. **That is the scenario's setup, and it is all this says**: nothing here detects a start
            // timeout. This task used to print `NEG:SVC:START_TIMEOUT_DETECTED:PASS` on this, which is a service that was silent, seen by the
            // task that started it. The line that means a start timeout was *noticed* is `service-manager`'s, and it did not print it in any run
            // of any profile (RFC-0.57-012 Part 2, CHECK-005; see `docs/src/design-rules/services.md`).
            sys_debug_writeln(
                "neg-test: svc-timeout is alive and has sent no READY after the wait window (setup; nothing detected a timeout)",
            );
        }
        _ => {} // already exited/faulted before timeout window — skip
    }

    // RFC-0.48-001 -- **the boot lease, taken back by its owner with no exception right.** `SLOT_LEASE_ADMIN` (slot 4)
    // holds `LEASE_REVOKE` and *not* `LEASE_REVOKE_ANY` (that is slot 27, which this call does not use), so this succeeds
    // only because `neg-test` owns the lease it was handed -- 0.46-003's ownership rule, applied to a boot lease. The
    // child, which has been probing its one boot capability through the funnel all along, then sees `LeaseRevoked` and
    // says so; that line is the evidence the capability stopped working, and this one that the revoke was permitted.
    match sys_lease_revoke(SLOT_LEASE_ADMIN, boot_lease) {
        Ok(_) => sys_debug_writeln(M::BOOTLEASE_OWNER_REVOKE_OK),
        Err(_) => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
    }
    for _ in 0..BOOT_REVOKE_WAIT_YIELDS {
        sys_yield();
    }
}

/// RFC-0.49-001 R1: **`TaskKill` goes through the funnel** -- the right is checked *before* the kernel looks at the target.
/// It destroys nothing: the target is a slot that is empty.
///
/// The control is the point: a `TASK_KILL` capability aimed at an empty slot reaches the target lookup and gets `InvalidCap`.
/// So the `PermissionDenied` (no right) below can only have come from the funnel, which ran first -- a kill that looked at
/// the target before the capability would answer `InvalidCap` to both.
fn test_task_kill_is_funnelled() {
    use fjell_abi::error::SysError;
    const ABSENT: usize = 39; // MAX_TASKS - 1: empty this early in the boot (generation 0)
    check_err(
        sys_task_kill(SLOT_TASK_CONTROL, ABSENT),
        SysError::InvalidCap,
        M::TASK_KILL_CONTROL_REACHES_THE_TARGET,
    );
    let status_only = fjell_cap::CapRights::TASK_STATUS.0;
    match sys_cap_mint(CapHandle(SLOT_TASK_CONTROL), SLOT_NARROW_CAP, status_only) {
        Ok(narrow) => {
            check_err(
                sys_task_kill(narrow.0, ABSENT),
                SysError::PermissionDenied,
                M::TASK_KILL_NEEDS_THE_RIGHT,
            );
            let _ = _sys_cap_drop(narrow);
        }
        Err(_) => setup_failed("task_kill_funnel: mint a TaskControl without TASK_KILL"),
    }
    // NOT shown here: a revoked-lease `TaskControl`. Every capability this task holds is bound to its boot lease (a copy
    // inherits the binding, and a capability binds once), so a revoked `TaskControl` would need one of its own that is NOT
    // bound -- a third fixture exemption in `bootstrap-leases`, which 0.48 refused to grant for a test. The funnel is one
    // function for every kind; `fjell_cap::task_kill`'s host tests run it on exactly the capability and rights `TaskKill`
    // requires, with a revoked lease, and see `LeaseRevoked`.
}

/// MMIO: `sys_mmio_unmap` (RFC-0.49-002) -- the unmap itself, every refusal, and the mapping table's bound.
///
/// `neg-test` holds an `MmioRegion` capability for each of the five regions (slots 31-35, `MMIO_MAP` only). Region 3 is the
/// virtio-mmio window: mapping and unmapping its first pages touches no register. Nothing here reads through a mapping.
fn test_mmio_unmap() {
    use fjell_abi::error::SysError;
    const SLOT_MMIO_VIRTIO: u32 = 34; // region 3
    const SLOT_MMIO_PLIC: u32 = 33; // region 2: a capability for a DIFFERENT region
    let virtio = CapHandle(SLOT_MMIO_VIRTIO);
    let plic = CapHandle(SLOT_MMIO_PLIC);

    // a two-page mapping, so an interior address exists
    let va = match sys_mmio_map(virtio, 0, 0x2000) {
        Ok(v) => v,
        Err(_) => return setup_failed("mmio_unmap: map two pages of region 3"),
    };
    check_err(
        sys_mmio_unmap(virtio, va + 0x1000),
        SysError::InvalidArg,
        M::MMIO_UNMAP_INTERIOR_REFUSED,
    );
    check_err(
        sys_mmio_unmap(plic, va),
        SysError::PermissionDenied,
        M::MMIO_UNMAP_WRONG_REGION_REFUSED,
    );
    // a capability of the WRONG KIND: the funnel refuses before any record is read. (Not shown: an `MmioRegion` capability
    // WITHOUT `MMIO_MAP` -- every one this task holds carries it and none can be minted narrower, `MINT` not being granted.)
    check_err(
        sys_mmio_unmap(CapHandle(SLOT_OWN_EP), va),
        SysError::WrongType,
        M::MMIO_UNMAP_WRONG_KIND_REFUSED,
    );
    // the unmap itself, then the same address again, then one never mapped
    check(sys_mmio_unmap(virtio, va).is_ok(), M::MMIO_UNMAP_OK);
    check_err(
        sys_mmio_unmap(virtio, va),
        SysError::InvalidArg,
        M::MMIO_UNMAP_TWICE_REFUSED,
    );
    check_err(
        sys_mmio_unmap(virtio, 0x7FF0_0000),
        SysError::InvalidArg,
        M::MMIO_UNMAP_NEVER_MAPPED_REFUSED,
    );

    // **The owner's share** (RFC-0.51-002 D3, E-138): map until the kernel says no. The bound this reaches is *this task's share* of the
    // table, `MAX_MMIO_MAPPINGS_PER_OWNER`, not the table's capacity -- so the fixture can no longer take the table from everyone else,
    // which is the interference E-138 recorded (a production driver's scan refused `-30` while this loop filled all 64). The refusal is
    // asserted by **exact value**: `MmioQuotaExceeded`, not `NoMemory` (the allocator) and not `MmioTableFull` (the system), and the loop
    // does not "break on any error": an unexpected value is reported as what it is.
    let mut vas = [0usize; fjell_abi::mmio::MAX_MMIO_MAPPINGS_PER_OWNER + 4];
    let mut n = 0;
    let mut refusal: Option<SysError> = None;
    while n < vas.len() {
        match sys_mmio_map(virtio, 0, 0x1000) {
            Ok(v) => {
                vas[n] = v;
                n += 1;
            }
            Err(e) => {
                refusal = Some(e);
                break;
            }
        }
    }
    check(
        refusal == Some(SysError::MmioQuotaExceeded)
            && n >= 1
            && n <= fjell_abi::mmio::MAX_MMIO_MAPPINGS_PER_OWNER,
        M::MMIO_MAP_OWNER_QUOTA_REFUSED,
    );

    // **The demonstration** (RFC-0.51-002 D5, option P): *while this task holds its full share*, a different task's `sys_mmio_map` still
    // succeeds. The peer is a second `driver-virtio-net`, which maps every virtio transport (eight) and prints one line saying whether it
    // could. The profile requires that line **between** the two markers below (`expect_observed`) and forbids `cannot scan`, so a peer
    // starved by this fixture -- the E-138 failure -- is red, and a peer that never ran is red too. (The kernel's own refusal line, which
    // says how many entries other tasks hold, is corroboration of the same thing; it is not the demonstration.)
    sys_debug_writeln(M::MMIO_QUOTA_PEER_BEGIN);
    let peer_clean = run_mapping_peer();
    sys_debug_writeln(M::MMIO_QUOTA_PEER_END);
    check(peer_clean, M::MMIO_PEER_COMPLETED_AT_QUOTA);

    let mut all_unmapped = true;
    for &v in vas.iter().take(n) {
        if sys_mmio_unmap(virtio, v).is_err() {
            all_unmapped = false;
        }
    }
    match sys_mmio_map(virtio, 0, 0x1000) {
        Ok(v) if all_unmapped => {
            check(true, M::MMIO_MAP_TABLE_REUSED);
            let _ = sys_mmio_unmap(virtio, v);
        }
        _ => setup_failed("mmio_unmap: the table was not given back"),
    }
}

/// Spawn a second `driver-virtio-net`, start it, wait (bounded) for it to **exit**, destroy it, and say whether it exited. What it *printed*
/// is the profile's to judge; this reports only that it ran to the end while its caller held a full share of the mapping table.
fn run_mapping_peer() -> bool {
    /// Bound on the poll: the peer's whole job is eight maps and a print, and a yield is one scheduler turn.
    const PEER_WAIT_YIELDS: u32 = 200_000;
    let Ok((handle, _boot_lease)) =
        sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::DRIVER_VIRTIO_NET)
    else {
        setup_failed("mmio quota peer: spawn");
        return false;
    };
    if sys_task_start(SLOT_TASK_CONTROL, handle, 0, 0).is_err() {
        setup_failed("mmio quota peer: start");
        return false;
    }
    let mut exited = false;
    for _ in 0..PEER_WAIT_YIELDS {
        match sys_task_status(SLOT_TASK_CONTROL, handle) {
            Ok(lc) if lc == TaskLifecycle::Exited as u8 => {
                exited = true;
                break;
            }
            Ok(lc) if lc == TaskLifecycle::Faulted as u8 => break,
            _ => sys_yield(),
        }
    }
    // Housekeeping: free the slot (the spawner holds `TASK_KILL`). A peer that did not finish is destroyed too, so the fixture leaves nothing.
    let _ = sys_task_kill(SLOT_TASK_CONTROL, handle);
    exited
}

/// MMIO: map a device page, read it, **unmap it, and read through the old address** -- which must fault (RFC-0.49-002). Run only
/// when `init` sends `RUN_MMIO_UNMAPPED_READ`; the scenario ends with `neg-test` taking the fault, like `RUN_DMA_REVOKED_READ`.
fn test_mmio_unmapped_va_faults() {
    const SLOT_MMIO_VIRTIO: u32 = 34;
    let virtio = CapHandle(SLOT_MMIO_VIRTIO);
    let va = match sys_mmio_map(virtio, 0, 0x1000) {
        Ok(v) => v,
        Err(_) => return setup_failed("mmio_unmapped_read: map"),
    };
    // control: while mapped, the read works (the virtio magic, `virt`, a harmless register read)
    // SAFETY: category=raw-pointer-deref `va` is the address `sys_mmio_map` returned for a mapped, readable virtio-mmio page.
    // MMIO-ORDER: status_read
    let magic = unsafe { core::ptr::read_volatile(va as *const u32) };
    if magic != 0x7472_6976 {
        return setup_failed("mmio_unmapped_read: control read of the virtio magic failed");
    }
    if sys_mmio_unmap(virtio, va).is_err() {
        return setup_failed("mmio_unmapped_read: unmap");
    }
    sys_debug_writeln(M::MMIO_UNMAPPED_VA_READ_ATTEMPTED);
    // SAFETY: category=raw-pointer-deref DELIBERATE: `va` was just unmapped, so this load must fault; that fault is the scenario.
    // MMIO-ORDER: poll
    let _ = unsafe { core::ptr::read_volatile(va as *const u32) };
    sys_debug_writeln("NEG:HARNESS:UNMAPPED_READ_DID_NOT_FAULT");
}

/// RFC-0.49-001: **the task lifecycle** -- destroy a hung task, reuse its slot, refuse every stale handle, refuse the kill
/// that must be refused, destroy a *blocked* task, and fill the task table three times over.
///
/// Run only when `init` sends `RUN_TASK_LIFECYCLE` (the `task-lifecycle` profile's console byte): it spawns until
/// `TaskTableFull`, so it may not run while `init` still has services to spawn, and it destroys a boot service.
fn test_task_lifecycle() {
    use fjell_abi::error::SysError;
    const WAIT: u32 = 20;
    let alive = |h: usize| {
        matches!(
            sys_task_status(SLOT_TASK_CONTROL, h),
            Ok(lc) if lc == TaskLifecycle::Running as u8
                || lc == TaskLifecycle::Runnable as u8
                || lc == TaskLifecycle::Blocked as u8
        )
    };

    // 1. A task that neither exits nor faults: `svc-timeout`, started, never READY, never finishing. Nothing could stop it.
    let (h1, _) = match sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::SVC_TIMEOUT) {
        Ok(r) => r,
        Err(_) => return setup_failed("task_lifecycle: spawn the hung task"),
    };
    if sys_task_start(SLOT_TASK_CONTROL, h1, 0, 0).is_err() {
        return setup_failed("task_lifecycle: start the hung task");
    }
    for _ in 0..WAIT {
        sys_yield();
    }
    if !alive(h1) {
        return setup_failed(
            "task_lifecycle: the hung task is not alive, so killing it shows nothing",
        );
    }
    if sys_task_kill(SLOT_TASK_CONTROL, h1).is_err() {
        return setup_failed("task_lifecycle: kill the hung task");
    }
    check_err(
        sys_task_status(SLOT_TASK_CONTROL, h1),
        SysError::InvalidCap,
        M::TASK_HUNG_KILLED,
    );

    // 2. The next spawn takes the SAME slot, one generation later; every handle to the old occupant now reaches nothing.
    let (h2, _) = match sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::SVC_TIMEOUT) {
        Ok(r) => r,
        Err(_) => return setup_failed("task_lifecycle: spawn into the freed slot"),
    };
    let (idx1, gen1, idx2, gen2) = (h1 & 0xFFFF, h1 >> 16, h2 & 0xFFFF, h2 >> 16);
    check(idx1 == idx2 && gen2 == gen1 + 1, M::TASK_SLOT_REUSED);
    check_err(
        sys_task_status(SLOT_TASK_CONTROL, h1),
        SysError::InvalidCap,
        M::TASK_STALE_STATUS_REFUSED,
    );
    check_err(
        sys_task_kill(SLOT_TASK_CONTROL, h1),
        SysError::InvalidCap,
        M::TASK_STALE_KILL_REFUSED,
    );
    check(
        matches!(sys_task_status(SLOT_TASK_CONTROL, h2), Ok(lc) if lc == TaskLifecycle::Created as u8),
        M::TASK_NEW_OCCUPANT_INTACT,
    );

    // 2b. A task that DIED on its own: `svc-fault` faults; its verdict is read; then it is destroyed (the dead branch of
    //     RFC-0.49-001 D1 -- the slot is released, the death path already ran), and the slot is reused.
    match sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::SVC_FAULT) {
        Err(_) => setup_failed("task_lifecycle: spawn svc-fault"),
        Ok((hf, _)) => {
            if sys_task_start(SLOT_TASK_CONTROL, hf, 0, 0).is_err() {
                setup_failed("task_lifecycle: start svc-fault");
            } else {
                let mut faulted = false;
                for _ in 0..2000 {
                    sys_yield();
                    if matches!(sys_task_status(SLOT_TASK_CONTROL, hf), Ok(lc) if lc == TaskLifecycle::Faulted as u8)
                    {
                        faulted = true;
                        break;
                    }
                }
                if !faulted {
                    setup_failed("task_lifecycle: svc-fault did not fault");
                } else if sys_task_kill(SLOT_TASK_CONTROL, hf).is_err() {
                    setup_failed("task_lifecycle: destroy the faulted task");
                } else {
                    check_err(
                        sys_task_status(SLOT_TASK_CONTROL, hf),
                        SysError::InvalidCap,
                        M::TASK_FAULTED_DESTROYED,
                    );
                    if let Ok((hn, _)) =
                        sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::SVC_TIMEOUT)
                    {
                        check(
                            hn & 0xFFFF == hf & 0xFFFF && (hn >> 16) == (hf >> 16) + 1,
                            M::TASK_FAULTED_SLOT_REUSED,
                        );
                        let _ = sys_task_kill(SLOT_TASK_CONTROL, hn);
                    } else {
                        setup_failed("task_lifecycle: spawn into the faulted task's slot");
                    }
                }
            }
        }
    }

    // 2c. A boot task that EXITED CLEANLY (a milestone image: `devmgr`, `syncd`, `netd`, `upgraded` ...) and is still in the
    //     table as a corpse. Destroying it must not take the kernel's milestone evidence with it: `TEST:*:PASS` is printed by the
    //     kernel from "has this image exited cleanly", which used to be a scan for the corpse itself. The kernel's own log line
    //     for the destroy says the latch is still true (and says so loudly if it is not).
    let mut destroyed_corpse = false;
    for idx in 2usize..32 {
        if matches!(sys_task_status(SLOT_TASK_CONTROL, idx), Ok(lc) if lc == TaskLifecycle::Exited as u8)
            && sys_task_kill(SLOT_TASK_CONTROL, idx).is_ok()
        {
            check_err(
                sys_task_status(SLOT_TASK_CONTROL, idx),
                SysError::InvalidCap,
                M::TASK_EXITED_CORPSE_DESTROYED,
            );
            destroyed_corpse = true;
            break;
        }
    }
    if !destroyed_corpse {
        setup_failed("task_lifecycle: no cleanly exited boot task was found to destroy");
    }

    // 3. Refusal of the idle task (slot 0). (The capability refusal -- no `TASK_KILL` -- is
    //    `test_task_kill_is_funnelled`; a revoked lease is shown there by nobody: `fjell_cap::task_kill`'s host tests run it.)
    check_err(
        sys_task_kill(SLOT_TASK_CONTROL, 0),
        SysError::PermissionDenied,
        M::TASK_KILL_IDLE_REFUSED,
    );

    // 4. A BLOCKED task. `configd` validates its manifest and then blocks in `recv` on its own endpoint, so a second instance
    //    sits in that endpoint's receive queue beside the first. Destroying it must take *its* queue entry out and leave the
    //    first alone -- the kernel's own log line for the destroy says how many queues named the slot ("blocked in 1
    //    endpoint queue(s)") and that none does afterwards.
    match sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::CONFIGD) {
        Err(_) => setup_failed("task_lifecycle: spawn the blocked-task fixture (configd)"),
        Ok((hb, _)) => {
            if sys_task_start(SLOT_TASK_CONTROL, hb, 0, 0).is_err() {
                setup_failed("task_lifecycle: start the blocked-task fixture");
            } else {
                for _ in 0..WAIT * 5 {
                    sys_yield();
                }
                let blocked = matches!(
                    sys_task_status(SLOT_TASK_CONTROL, hb),
                    Ok(lc) if lc == TaskLifecycle::Blocked as u8
                );
                if !blocked {
                    setup_failed(
                        "task_lifecycle: the fixture is not blocked, so killing it purges nothing",
                    );
                } else if sys_task_kill(SLOT_TASK_CONTROL, hb).is_err() {
                    setup_failed("task_lifecycle: kill the blocked task");
                } else {
                    check_err(
                        sys_task_status(SLOT_TASK_CONTROL, hb),
                        SysError::InvalidCap,
                        M::TASK_BLOCKED_KILLED,
                    );
                }
            }
        }
    }

    // 5. Exhaustion, three times over. Fill the table until the kernel says full; destroy everything that filled it; fill it
    //    again. Every round must reach the same count -- and the first fill ends with `TaskTableFull`, which is the failure
    //    this line exists to remove (before it, the slots never came back).
    let _ = sys_task_kill(SLOT_TASK_CONTROL, h2); // h2 is the one spawn above; the fill starts from the table as it now is
    let mut handles = [0usize; 48];
    let mut first_fill = 0usize;
    let mut survived = true;
    for round in 0..3 {
        let mut n = 0usize;
        loop {
            match sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::SVC_TIMEOUT) {
                Ok((h, _)) if n < handles.len() => {
                    handles[n] = h;
                    n += 1;
                }
                Err(SysError::TaskTableFull) => {
                    if round == 0 {
                        check(true, M::TASK_TABLE_FULL_REFUSED);
                    }
                    break;
                }
                _ => {
                    survived = false;
                    break;
                }
            }
        }
        if round == 0 {
            first_fill = n;
        } else if n != first_fill {
            survived = false;
        }
        for &h in handles.iter().take(n) {
            if sys_task_kill(SLOT_TASK_CONTROL, h).is_err() {
                survived = false;
            }
        }
    }
    sys_debug_write("NEG:TASK:FILL_COUNT=");
    debug_dec(first_fill as u64);
    sys_debug_writeln("");
    check(survived && first_fill > 0, M::TASK_EXHAUSTION_SURVIVED);
}

/// How long the spawner waits for the child to notice its revoked boot capability (cooperative yields).
const BOOT_REVOKE_WAIT_YIELDS: u32 = 200;

/// SVC: spawn svc-fault; wait for it to fault; detect via task status.
///
/// svc-fault yields once, writes its console lines (RFC-0.34-002), then dereferences NULL → page fault →
/// `TaskState::Faulted`.  neg-test detects this and emits the marker.
fn test_svc_fault_detected() {
    let (handle, boot_lease) = match sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::SVC_FAULT) {
        Ok(r) => r,
        Err(_) => {
            setup_failed("svc_fault: spawn");
            return;
        }
    };
    // The lease's epoch **now**, before the child runs: a slot reclaimed from an earlier lease continues that lease's
    // epoch, so its value is not 1 and "has moved past 1" would prove nothing (the first version of the check below said
    // exactly that and stayed green with the kernel's revoke removed). What is proved is that it *moved*.
    let Ok(epoch_before) = sys_lease_inspect(SLOT_LEASE_ADMIN, boot_lease) else {
        setup_failed("svc_fault: inspect the boot lease before the child runs");
        return;
    };
    if sys_task_start(SLOT_TASK_CONTROL, handle, 0, 0).is_err() {
        setup_failed("svc_fault: start");
        return;
    }

    // Yield until svc-fault has run, yielded, written its console lines and faulted.
    // This was a fixed ten yields, which held only while svc-fault did nothing between
    // its own yield and its fault: RFC-0.34-002's console scenario (a 160+-byte line and
    // a partial one, written a byte per ecall) made it miss. Poll for the state
    // instead, bounded, so a task that never faults still fails closed.
    let mut faulted = false;
    for _ in 0..200u32 {
        sys_yield();
        if matches!(
            sys_task_status(SLOT_TASK_CONTROL, handle),
            Ok(lc) if lc == TaskLifecycle::Faulted as u8
        ) {
            faulted = true;
            break;
        }
    }

    // Check: task is Faulted.
    if faulted {
        check(true, M::SVC_FAULT);

        // RFC-0.48-001 R4 -- **a boot lease ends with its subject.** The lease is owned by *this* task (the spawner), so
        // `revoke_owned_by` would never find it when the child dies; the kernel records it in the child's TCB and revokes it
        // on fault. This task did **not** revoke it, so a lease epoch that has moved past its value at spawn is the
        // kernel's doing -- and without it every service restart would leak a slot for ever (the exhaustion 0.46-001 closed).
        match sys_lease_inspect(SLOT_LEASE_ADMIN, boot_lease) {
            Ok(epoch) if epoch.0 > epoch_before.0 => {
                sys_debug_writeln(M::BOOTLEASE_ENDS_WITH_SUBJECT)
            }
            Ok(_) => sys_debug_writeln("NEG:HARNESS:WRONG_ERROR"),
            Err(_) => setup_failed("svc_fault: inspect the boot lease"),
        }
    }
}

/// **MM-VM-001, MM-VM-003, MM-VM-004, T26 (RFC-0.57-012 Part 2): a program cannot reach the memory of the kernel, write its own code, or step below its stack.**
///
/// `svc-fault` is started five times, each at the entry address of one attempt (`fjell_service_api::svc_fault`): read a page of the kernel, write
/// one, jump into one, write its own code (mapped to be read and run), and read the page below its stack (where nothing is mapped). Each
/// prints what it is about to do and does it. What this test sees is that **the task ended `Faulted`**; what the kernel says of *why* is in its own
/// line, `fault(<cause>) ... stval=<the address>`, and the profile requires that line for each address, in order, between what the program said and the
/// marker below. A program that went through prints `WENT THROUGH`, which no boot may contain (`FORBIDDEN_EVERYWHERE`), and stays alive, so it is not
/// `Faulted` either. Each task is destroyed after its verdict, so five attempts hold one task slot at a time.
fn test_kernel_memory_unreachable() {
    for attempt in fjell_service_api::svc_fault::ATTEMPTS {
        let (handle, _) = match sys_task_spawn_leased(SLOT_TASK_CREATE, ImageId::SVC_FAULT) {
            Ok(r) => r,
            Err(_) => {
                setup_failed("memory: spawn svc-fault");
                return;
            }
        };
        if sys_task_start(SLOT_TASK_CONTROL, handle, attempt.entry(), 0).is_err() {
            setup_failed("memory: start svc-fault at an attempt's entry");
            let _ = sys_task_kill(SLOT_TASK_CONTROL, handle);
            continue;
        }
        let mut faulted = false;
        for _ in 0..2000u32 {
            sys_yield();
            if matches!(
                sys_task_status(SLOT_TASK_CONTROL, handle),
                Ok(lc) if lc == TaskLifecycle::Faulted as u8
            ) {
                faulted = true;
                break;
            }
        }
        if faulted {
            sys_debug_writeln(attempt.marker());
        } else {
            setup_failed("memory: an attempt on the kernel's memory did not end in a fault");
        }
        if sys_task_kill(SLOT_TASK_CONTROL, handle).is_err() {
            setup_failed("memory: destroy the task that faulted");
        }
    }
}

// ── RFC 049: capability management rights tests ───────────────────────────────

/// Setup helper: mint a cap with operational rights only (no COPY/MINT/INSPECT).
/// Returns the handle if the narrow cap was installed into SLOT_NARROW_CAP, `None` if it could not be.
fn install_narrow_cap() -> Option<fjell_cap::CapHandle> {
    // This cap's rights are SEND | RECV (the local `ep_rw` below) -- no management bits. NOT the
    // broker's `EP_RW` constant, which is five bits (SEND | RECV | CALL | REPLY | COPY).
    //
    // Returns the handle produced by the mint (which encodes the slot's
    // current generation). Earlier revisions used the raw slot constant as a
    // handle for the follow-up operation and cleanup; after the first
    // mint/drop cycle bumped the slot generation, those raw handles failed
    // the generation check, silently skipping the REVOKE/INSPECT scenarios
    // and surfacing GenerationMismatch instead of the permission error under
    // test (architect review v0.18 follow-up).
    let ep_rw = fjell_cap::CapRights::SEND | fjell_cap::CapRights::RECV;
    sys_cap_mint(fjell_cap::CapHandle(SLOT_OWN_EP), SLOT_NARROW_CAP, ep_rw.0).ok()
}

/// RFC 049: COPY right is required for sys_cap_copy.
fn test_cap_copy_without_right() {
    let Some(h) = install_narrow_cap() else {
        return;
    };
    // Attempt to copy the narrow cap — source has no COPY right.
    let result = sys_cap_copy(h, 15u32);
    check_err(
        result,
        fjell_abi::error::SysError::PermissionDenied,
        M::CAP_COPY_WITHOUT_RIGHT,
    );
    // Clean up for subsequent tests (generation-correct handle).
    let _ = _sys_cap_drop(h);
}

/// RFC 049: MINT right is required for sys_cap_mint.
fn test_cap_mint_without_right() {
    let Some(h) = install_narrow_cap() else {
        return;
    };
    let ep_rw = fjell_cap::CapRights::SEND | fjell_cap::CapRights::RECV;
    // Attempt to mint from the narrow cap — source has no MINT right.
    let result = sys_cap_mint(h, 15u32, ep_rw.0);
    check_err(
        result,
        fjell_abi::error::SysError::PermissionDenied,
        M::CAP_MINT_WITHOUT_RIGHT,
    );
    let _ = _sys_cap_drop(h);
}

/// E-214 (RFC-0.57-012 D10): system call **13** was `cap_revoke`. It is removed, and its number
/// is not given to another function, so a program built for the old interface is told
/// `UnknownSyscall`. This makes that call and reads the kernel's answer.
fn test_cap_revoke_number_is_retired() {
    /// The number `cap_revoke` had.
    const RETIRED_CAP_REVOKE: usize = 13;
    check_err(
        match fjell_syscall::sys_probe_unknown(RETIRED_CAP_REVOKE) {
            fjell_abi::error::SysError::Ok => Ok(()),
            e => Err(e),
        },
        fjell_abi::error::SysError::UnknownSyscall,
        M::CAP_REVOKE_NUMBER_RETIRED,
    );
}

/// RFC-0.57-012 D13: system call **12** was `cap_delete`: the same work as `cap_drop`, removed. Its number is not given to another function, so a
/// program built for the old interface is told `UnknownSyscall`. This makes that call and reads the kernel's answer.
fn test_cap_delete_number_is_retired() {
    /// The number `cap_delete` had.
    const RETIRED_CAP_DELETE: usize = 12;
    check_err(
        match fjell_syscall::sys_probe_unknown(RETIRED_CAP_DELETE) {
            fjell_abi::error::SysError::Ok => Ok(()),
            e => Err(e),
        },
        fjell_abi::error::SysError::UnknownSyscall,
        M::CAP_DELETE_NUMBER_RETIRED,
    );
}

/// RFC 049: INSPECT right is required for sys_cap_inspect.
fn test_cap_inspect_without_right() {
    let Some(h) = install_narrow_cap() else {
        return;
    };
    // Attempt to inspect the narrow cap — it has no INSPECT right.
    let result = sys_cap_inspect(h);
    check_err(
        result,
        fjell_abi::error::SysError::PermissionDenied,
        M::CAP_INSPECT_WITHOUT_RIGHT,
    );
    let _ = _sys_cap_drop(h);
}

// ── RFC-0.47-001 R11: one input, one answer -- whichever syscall serves it ────────────────────

/// A capability minted from `SLOT_OWN_EP` into `SLOT_RIGHTS_SUBJECT` carrying exactly `rights`, bound to a
/// fresh lease that is then **revoked**. `None` (after a `setup_failed`) if any step cannot be done.
fn revoked_cap_with(rights: fjell_cap::CapRights, what: &str) -> Option<CapHandle> {
    let Ok(h) = sys_cap_mint(CapHandle(SLOT_OWN_EP), SLOT_RIGHTS_SUBJECT, rights.0) else {
        setup_failed(what);
        return None;
    };
    let Ok(lease) = sys_lease_create(SLOT_LEASE_ADMIN, 0) else {
        setup_failed(what);
        return None;
    };
    if sys_cap_bind_lease(h, lease).is_err() || sys_lease_revoke(SLOT_LEASE_ADMIN, lease).is_err() {
        setup_failed(what);
        return None;
    }
    Some(h)
}

/// CAP: **the right is checked before the lease, through every syscall that takes a capability handle.**
///
/// A capability that lacks the right the syscall needs *and* carries a revoked lease must be refused with
/// `PermissionDenied` -- never `LeaseRevoked`, which would tell a caller with no authority the state of an
/// object it has no authority over. Before RFC-0.47-001 four syscalls (`cap_copy`, `_mint`, `cap_revoke`,
/// `_inspect`; `cap_revoke` was removed at 0.57, RFC-0.57-012 D10) checked the lease first and answered `LeaseRevoked`: one input, two answers, by path.
///
/// Each case mints a capability with **every ordinary right except the one under test**, so the missing
/// right is the only defect besides the lease. `ipc_recv` (which blocks if wrongly accepted) is covered by
/// its funnel call being the same as `try_recv`'s and by `test_recv_refuses_a_non_endpoint_capability`.
fn test_right_is_checked_before_the_lease() {
    use fjell_abi::error::SysError;
    use fjell_cap::CapRights as R;
    for slot in [SLOT_RIGHTS_SUBJECT, SLOT_RIGHTS_DST] {
        if sys_cap_inspect(CapHandle(slot)) != Err(SysError::SlotEmpty) {
            setup_failed("right_before_lease: a slot this scenario needs is not empty");
            return;
        }
    }
    type Op = fn(CapHandle) -> Result<(), SysError>;
    let cases: [(R, Op, &str); 6] = [
        (
            R::COPY,
            |h| sys_cap_copy(h, SLOT_RIGHTS_DST).map(|_| ()),
            M::CAP_RIGHT_BEFORE_LEASE_COPY,
        ),
        (
            R::MINT,
            |h| sys_cap_mint(h, SLOT_RIGHTS_DST, R::SEND.0).map(|_| ()),
            M::CAP_RIGHT_BEFORE_LEASE_MINT,
        ),
        (
            R::INSPECT,
            |h| sys_cap_inspect(h).map(|_| ()),
            M::CAP_RIGHT_BEFORE_LEASE_INSPECT,
        ),
        (
            R::SEND,
            |h| sys_ipc_send(h.0, 0),
            M::CAP_RIGHT_BEFORE_LEASE_SEND,
        ),
        (
            R::CALL,
            |h| sys_ipc_call(h.0, 0).map(|_| ()),
            M::CAP_RIGHT_BEFORE_LEASE_CALL,
        ),
        (
            R::RECV,
            |h| sys_ipc_try_recv(h).map(|_| ()),
            M::CAP_RIGHT_BEFORE_LEASE_TRY_RECV,
        ),
    ];
    for (missing, op, marker) in cases {
        let Some(held_ep) = held_rights(SLOT_OWN_EP) else {
            setup_failed("right_before_lease: inspect the scratch endpoint");
            return;
        };
        let rights = R(held_ep & !missing.0);
        let Some(h) = revoked_cap_with(rights, marker) else {
            return;
        };
        check_err(op(h), SysError::PermissionDenied, marker);
        let _ = _sys_cap_drop(h);
    }
}

/// CAP: **`ipc_recv` and `ipc_try_recv` refuse a capability that is not an `Endpoint`** (E-129).
///
/// `neg-test` holds four fixture capabilities -- a `LeaseAdmin` (slot 44), a `TaskCreate` (45), a `TaskControl` (46) and a `Reboot` (47) --
/// each granted **`RECV` and nothing else**, with `object_id` 0 (RFC-0.51-003: they stand in for the real management capabilities, which
/// were granted `ALL_NON_META` -- which includes `RECV` -- until their grants named what they confer, and so carry no `RECV` now). Before RFC-0.47-001 the receive
/// paths read the capability's `object_id` without looking at its kind, so each of these polled **endpoint 0**
/// (`WouldBlock` on a real boot, four of four). The marker is emitted only if every one of the eight calls
/// (`try_recv` and `recv`, four capabilities) is exactly `WrongType`; `recv` is only attempted once `try_recv`
/// has refused, because with the kind check absent it would *block* on endpoint 0.
fn test_recv_refuses_a_non_endpoint_capability() {
    use fjell_abi::error::SysError;
    let mut all = true;
    for slot in [
        SLOT_RECV_FIXTURE_LEASE_ADMIN,
        SLOT_RECV_FIXTURE_TASK_CREATE,
        SLOT_RECV_FIXTURE_TASK_CONTROL,
        SLOT_RECV_FIXTURE_REBOOT,
    ] {
        // `try_recv` first, and the blocking `recv` only once `try_recv` has refused: a kernel that accepts a
        // non-endpoint capability makes `recv` block on endpoint 0, and that must fail as a missing marker
        // with this diagnostic, not as a hang.
        if sys_ipc_try_recv(CapHandle(slot)) != Err(SysError::WrongType) {
            all = false;
            continue;
        }
        all &= sys_ipc_recv(slot) == Err(SysError::WrongType);
    }
    if all {
        sys_debug_writeln(M::CAP_RECV_REFUSES_NON_ENDPOINT);
    } else {
        sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
    }
}

/// CAP: releasing a capability checks no authority, and one error map answers a stale handle.
///
/// * `cap_drop` releases a capability **whose lease is revoked** (it checks no authority; `cap_delete`, which did the same, is gone);
/// * the handle is then stale, and a funnel syscall says `GenerationMismatch` -- not `InvalidCap`, which an
///   earlier local error table collapsed it into;
/// * on an empty slot `cap_drop` says `SlotEmpty` (D13: it said `InvalidCap`, and `cap_delete` said `SlotEmpty`).
fn test_release_checks_no_authority_and_the_map_is_one() {
    use fjell_abi::error::SysError;
    // Free, *not* necessarily never-used: the scenario before this one used and dropped these slots, so a raw
    // generation-0 handle to one is now stale (`GenerationMismatch`) rather than empty-at-generation-0
    // (`SlotEmpty`). Either way nothing is held there; an occupied slot would answer `Ok` or `PermissionDenied`.
    for slot in [SLOT_RIGHTS_SUBJECT, SLOT_RIGHTS_DST] {
        if !matches!(
            sys_cap_inspect(CapHandle(slot)),
            Err(SysError::SlotEmpty | SysError::GenerationMismatch)
        ) {
            setup_failed("release: a slot this scenario needs is not free");
            return;
        }
    }
    let Some(h) = revoked_cap_with(
        fjell_cap::CapRights::SEND | fjell_cap::CapRights::INSPECT,
        "release: setup",
    ) else {
        return;
    };
    check(_sys_cap_drop(h).is_ok(), M::CAP_DROP_RELEASES_REVOKED_LEASE);
    let stale = (
        sys_cap_inspect(h).map(|_| ()),
        sys_ipc_try_recv(h).map(|_| ()),
    );
    if stale
        == (
            Err(SysError::GenerationMismatch),
            Err(SysError::GenerationMismatch),
        )
    {
        sys_debug_writeln(M::CAP_STALE_HANDLE_GENERATION_MISMATCH);
    } else {
        sys_debug_writeln("NEG:HARNESS:WRONG_ERROR");
    }
    let empty = CapHandle(SLOT_NEVER_GRANTED);
    check(
        _sys_cap_drop(empty) == Err(SysError::SlotEmpty),
        M::CAP_RELEASE_EMPTY_SLOT_ERRORS,
    );
}

// ── The reset and update-path scenarios (the service entry point, `service_main`, follows them) ──

// ── RFC-0.33-001 D15: the reset mechanism, exercised on its own ──────────────
//
// `bootctl` resets only on a rollback, and no committed tier reaches one (one
// image, no slot switching — D14), so the mechanism it would use — the
// `PlatformReboot` dispatch arm, its capability check, the MMIO write — is
// exercised here instead, and the two are not joined. Two halves:
//
// * **without the right** — a `Reboot` capability minted down to lack `REBOOT`
//   is refused, exactly, with `PermissionDenied`. Marker: refused, observed.
// * **with the right** — the machine resets. **No marker says so.** The harness
//   passes the run only if QEMU itself reports `SHUTDOWN` with
//   `reason: "guest-reset"` and exited by itself (`expect_shutdown`).
//
// Neither runs unless asked. Every profile boots this same image, and a reset in
// all of them would end them all, so the scenario waits for a message on
// `neg-test`'s own endpoint that `init` sends when a console byte (`R`) is
// injected (RFC-0.33-001 D17). **A trigger for a reset must not survive the
// reset**: the byte is injected once, by an external agent, and is absent on the
// next boot. The previous trigger, a virtio entropy device on the bus, survived
// it — a machine with one would reset, boot and reset again, and the tier hid
// that only because the harness passes `-no-reboot`.

fn test_reboot() {
    // Without the right: mint the full capability down to one with no REBOOT. The grant is `REBOOT | MINT` (RFC-0.51-003: it used to be
    // every ordinary right, so this asked for `SEND`, a right a `Reboot` capability never needed); what is left when `REBOOT` is taken away
    // is `MINT`, which is exactly "a `Reboot` capability that cannot reboot".
    match sys_cap_mint(
        CapHandle(SLOT_REBOOT),
        SLOT_REBOOT_NARROW,
        fjell_cap::CapRights::MINT.0,
    ) {
        Ok(narrow) => check_err(
            sys_reboot(narrow, 0),
            fjell_abi::error::SysError::PermissionDenied,
            M::REBOOT_WITHOUT_RIGHT,
        ),
        Err(_) => sys_debug_writeln("NEG:HARNESS:REBOOT_NARROW_MINT_FAILED"),
    }
    // With the right. This line states an intention, not an outcome.
    sys_debug_writeln("neg-test: calling sys_reboot with the Reboot right");
    let _ = sys_reboot(CapHandle(SLOT_REBOOT), 0);
    // Reaching here means the reset did not happen: fail closed.
    sys_debug_writeln("NEG:HARNESS:REBOOT_RETURNED");
}

// ── RFC-0.35-001 R7: the update path's rejection scenarios ───────────────────
//
// `bootctl`'s `BOOT_PROBE_ACTIVE_SLOT_WRITE` was unreachable before this line (E-072's class — a capability topology nothing compared).
// `neg-test` is its first real caller, over the CALL-only capability `spawn.rs` installs at `SLOT_BOOTCTL_EP`. (`verifyd`'s `VERIFY` was
// the other, and is removed: RFC-0.57-002 Amendment 4, E-191.)

/// How many times the probe below is put to `bootctl` before the scenario gives up, and how many yields separate two tries.
const PROBE_ATTEMPTS: u32 = 64;
const PROBE_YIELDS_BETWEEN: u32 = 1000;

/// `bootctl`'s `BOOT_PROBE_ACTIVE_SLOT_WRITE`: a candidate-set into the
/// active slot must be refused (ADR-0009) — the receiver decides this from
/// its own `active()`, never from anything this call sends.
///
/// **The probe means something only once `init` has told `bootctl` what the boot found, and it says so.** Until then `bootctl` answers
/// `BOOT_NOT_TOLD_YET`, which is the one answer that means *ask again* -- and this scenario asks again, a bounded number of times. It used to be
/// answered `REFUSED`, the same as *no usable block, ever*, and the scenario could not tell a task that had not run yet from a boot that would never
/// have a block: with the two `verifyd` scenarios in front of it (removed by RFC-0.57-002 Amendment 4) the probe was late enough on every host that
/// had been tried, and without them a slower host (the CI runner) sent it first and the tier failed. The answers:
/// * `BOOT_ACTIVE_SLOT_WRITE_REJECTED` -- the refusal this scenario exists to show: the marker is printed;
/// * `BOOT_NOT_TOLD_YET` -- ask again; if it is still not told after the bound, `NEG:HARNESS:UPGRADE_ACTIVE_SLOT_BOOTCTL_NEVER_TOLD` (forbidden);
/// * `REFUSED` -- final: `bootctl` holds no usable block on this boot (`boot-control-unusable` builds exactly that), so there is no active slot to
///   probe and **the scenario does not apply**. It says so, and prints no marker: a tier that expects the marker fails by name;
/// * `BOOT_ACTIVE_SLOT_WRITE_NOT_REJECTED` -- there is a block and it did not refuse: `NEG:HARNESS:UPGRADE_ACTIVE_SLOT_WRITE_NOT_REJECTED` (forbidden).
fn test_upgrade_active_slot_write_rejected() {
    for _ in 0..PROBE_ATTEMPTS {
        match sys_ipc_call_words(SLOT_BOOTCTL_EP, tags::BOOT_PROBE_ACTIVE_SLOT_WRITE, 0, 0, 0) {
            Ok(reply_tag) if reply_tag == tags::BOOT_NOT_TOLD_YET => {
                for _ in 0..PROBE_YIELDS_BETWEEN {
                    sys_yield();
                }
            }
            Ok(reply_tag) if reply_tag == tags::BOOT_ACTIVE_SLOT_WRITE_REJECTED => {
                check(true, M::UPGRADE_ACTIVE_SLOT_WRITE_REJECTED);
                return;
            }
            Ok(reply_tag) if reply_tag == tags::REFUSED => {
                sys_debug_writeln(
                    "NEG:UPGRADE:ACTIVE_SLOT_WRITE:NOT_APPLICABLE (bootctl holds no usable block)",
                );
                return;
            }
            // There is a block and it did not refuse the write: the protection failed.
            Ok(reply_tag) if reply_tag == tags::BOOT_ACTIVE_SLOT_WRITE_NOT_REJECTED => {
                sys_debug_writeln("NEG:HARNESS:UPGRADE_ACTIVE_SLOT_WRITE_NOT_REJECTED");
                return;
            }
            // Any other label is not an answer to this probe.
            Ok(_) => {
                sys_debug_writeln("NEG:HARNESS:UPGRADE_ACTIVE_SLOT_UNEXPECTED_REPLY");
                return;
            }
            Err(_) => {
                sys_debug_writeln("NEG:HARNESS:UPGRADE_ACTIVE_SLOT_CALL_FAILED");
                return;
            }
        }
    }
    sys_debug_writeln("NEG:HARNESS:UPGRADE_ACTIVE_SLOT_BOOTCTL_NEVER_TOLD");
}

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    // Yield briefly so the rest of the system (cap-broker Enforcing handoff,
    // storaged init) settles before we start hammering syscalls.
    sys_yield();
    sys_yield();

    sys_debug_writeln("neg-test: starting v0.2 negative test scenarios");

    // RFC 058: signal service-manager we are ready. An ordinary READY,
    // recorded with the kernel-attested sender identity (NEG_TEST=20);
    // the trigger of NEG:SVC:UNAUTHORIZED_READY_REJECTED is the
    // second send below.
    //
    // RFC-0.28-001: was slot 0 (this task's own identity endpoint,
    // defaulting to the then-shared object 0 (ended by RFC-0.41-002) — also defaulted-to by
    // auditd and bootctl, see rfcs/answers/
    // RFC-0.28-001-readiness-topology-answer.md §3). Every service now
    // gets an unconditional slot dedicated to reaching service-manager
    // instead.
    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
    // RFC 058 (RFC-0.57-012 Part 2, CHECK-005): **and a second one that claims to be `storaged`'s.** `service-manager` reads the sender from the kernel
    // (RFC 055), finds it is `neg-test`, and refuses the claim; it prints `NEG:SVC:UNAUTHORIZED_READY_REJECTED:PASS` for that and for nothing else. This
    // task prints no marker for it: the program that decides is the one that prints.
    let _ = fjell_syscall::sys_ipc_send_words(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
        fjell_service_api::ready::claim_of(ImageId::STORAGED.0),
        0,
    );

    // ── RFC 050: CSpace layout self-check (must run first) ────────────────────
    harness_cspace_check();

    // ── RFC-0.49-001: TaskKill is funnelled (the capability's right is checked before its target) ──
    test_task_kill_is_funnelled();

    // ── Capability enforcement (RFC 031) ──────────────────────────────────────
    test_cap_rights_denied();
    test_cap_lease_revoked();
    test_cap_drop_on_revoked();
    test_cap_rebind_after_revoke();
    test_cap_binding_is_set_once();
    test_cap_wrong_kind();
    test_kernel_answers_the_kind_numbers();
    test_irq_bind_without_right();
    test_clock_read_without_right();
    // ── RFC 049: capability management rights ─────────────────────────────────
    test_cap_copy_without_right();
    test_cap_mint_without_right();
    test_cap_revoke_number_is_retired();
    test_cap_delete_number_is_retired();
    test_cap_inspect_without_right();

    // ── MMIO boundary (RFC 035) ───────────────────────────────────────────────
    test_mmio_ram_guard();
    test_mmio_bounds();
    test_mmio_unmap();

    // ── DMA boundary (RFC 036) ────────────────────────────────────────────────
    test_dma_rights();
    test_dma_alloc_limits();
    test_audit_drain_and_wait_refusals();
    test_dma_revoke_explicit();
    test_dma_zeroize();

    // ── Safe user copy (RFC 039) ──────────────────────────────────────────────
    test_user_copy_null();
    test_user_copy_kernel_addr();
    test_user_copy_wrong_buffers();

    // ── Cap-broker policy (RFC 040) ───────────────────────────────────────────
    // Additional yields so the system is fully settled before IPC.
    sys_yield();
    sys_yield();
    sys_yield();
    test_policy_default_deny();
    test_policy_bootstrap_guard();
    test_policy_deny_priority();
    test_policy_identity_spoofing();
    // ── Capability installation (RFC-0.45-002) ────────────────────────────────
    test_cap_install_without_authority();
    test_policy_grant_installs_and_revoke_kills();
    test_policy_revoke_foreign_lease_refused();
    test_policy_unmapped_class_refused();

    // ── Service lifecycle (RFC 038) ───────────────────────────────────────────
    test_svc_start_timeout();
    test_svc_fault_detected();
    test_kernel_memory_unreachable();

    // ── The update path's rejection scenarios (RFC-0.35-001 R7) ──────────────
    test_upgrade_active_slot_write_rejected();

    // ── IPC blocked-recv revocation (RFC 034) ────────────────────────────────
    // Run after the policy/svc scenarios (architect review v0.19 follow-up): these scenarios
    // coordinate with sample-service across endpoint 6 and are the only ones
    // with cross-service blocking steps. The audit, lease-slot and later scenarios
    // below run after them, so a coordination stall here would shadow those.
    test_ipc_blocked_recv();
    test_ipc_blocked_call_and_late_reply();
    // RFC-0.38-003 R4: the one call in the tree served through try_recv.
    test_try_recv_serves_a_call();
    // RFC-0.57-008: what a message carries, shown on the running kernel with every IPC call issued by hand.
    #[cfg(target_arch = "riscv64")]
    ipc_probe::run();

    // ── Audit trail (RFC 041, RFC-0.41-001) ──────────────────────────────────
    // Late, and after a settle: these assert what `auditd` printed, and `auditd` prints
    // a record in about a dozen traps while every runnable task takes its turn between
    // them -- so while the rest of the system is still starting, a probe is queued
    // behind hundreds of boot records and "printed before the next line" and "every
    // lost record is counted" measure the boot, not the wake. The settle runs boot out.
    // Before `test_cap_bind_lease_without_authority`, which drops LeaseAdmin.
    test_audit_settle();
    test_audit_revocation_reaches_the_trail();
    test_audit_install_reaches_the_trail();
    test_audit_refusals_say_what_happened();
    test_audit_revocation_alone_is_not_a_denial();
    test_audit_refusing_again_is_counted();
    test_audit_wake_is_not_lost();
    test_audit_overflow_is_reported();

    // ── Lease slots (RFC-0.46-001): after the audit section (each revoke is a record), and
    // before the scenario below that drops this task's LeaseAdmin.
    // Let `auditd` finish printing the overflow burst (and its `{"gap":...}` notice) before this block
    // adds a few hundred records of its own: the accounting check reads the notice against what was
    // printed before it, and the first version of this block, run straight after the burst, made the
    // notice look misplaced.
    let_the_system_settle();
    test_lease_slots_are_recycled();
    test_lease_stale_binding_stays_revoked();
    test_lease_owner_quota();
    test_lease_inspect_reports_the_epoch();
    test_policy_abandon_loop_bounded();
    test_right_is_checked_before_the_lease();
    test_release_checks_no_authority_and_the_map_is_one();
    test_recv_refuses_a_non_endpoint_capability();

    // RFC-0.38-002 R5: deliberately after every scenario that needs LeaseAdmin;
    // this one drops this task's own LeaseAdmin capability.
    test_cap_bind_lease_without_authority();

    sys_debug_writeln("neg-test: all scenarios complete");

    // RFC-0.33-001 D17: wait for `init`'s message on this task's own endpoint,
    // sent when a console byte is injected (`R`, `V`, `K` or `M`, one for each scenario below). In every profile that injects
    // nothing this task simply stays parked, as several
    // services do; nothing waits on its exit. Only `init` holds a capability
    // that can send here, and the capability check on `sys_reboot` is still
    // this task's own.
    if let Ok((tag, ..)) = sys_ipc_recv_msg(fjell_abi::service::NEG_TEST_TRIGGER_RECV_SLOT) {
        if tag == fjell_service_api::neg_test::RUN_REBOOT {
            test_reboot();
        }
        if tag == fjell_service_api::neg_test::RUN_DMA_REVOKED_READ {
            test_dma_revoked_va_faults();
        }
        if tag == fjell_service_api::neg_test::RUN_TASK_LIFECYCLE {
            test_task_lifecycle();
        }
        if tag == fjell_service_api::neg_test::RUN_MMIO_UNMAPPED_READ {
            test_mmio_unmapped_va_faults();
        }
    }
    sys_exit(0)
}
