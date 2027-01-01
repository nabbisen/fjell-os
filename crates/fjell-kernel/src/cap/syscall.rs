//! Capability and IPC syscall handlers for M3.

#![allow(dead_code)]

use super::table::{CapTable, EndpointTable};
use crate::{
    audit::ring::{AUDIT, AuditKind},
    task::{
        TaskId,
        scheduler::{PRIORITY_USER, Scheduler},
        tcb::{BlockReason, REG_A0, REG_A1, REG_A2, REG_A3, TaskState, TaskTable, TrapFrame},
    },
};
use fjell_abi::error::SysError;
use fjell_abi::syscall::SyscallNumber;
use fjell_cap::{CapHandle, CapKind, CapRights};
use fjell_ipc::endpoint::{PendingMessage, RecvResult, SendResult};
use fjell_ipc::message::{IPC_WORDS, MessageTag};

// ── ABI helpers ───────────────────────────────────────────────────────────────

fn ok(tf: &mut TrapFrame) {
    tf.gpr[REG_A0] = SysError::Ok as isize as usize;
}
fn err(tf: &mut TrapFrame, e: SysError) {
    tf.gpr[REG_A0] = e as isize as usize;
}

// ── Capability syscalls ───────────────────────────────────────────────────────

/// **One place answers the program and writes the record** (RFC-0.57-012 D5, E-206). The work of `cap_copy`, `cap_mint` and `cap_delete`
/// ends in a result; this turns it into the answer in the registers and into the record, so that the two cannot differ. A call that
/// failed leaves its record **with its error**, also when it failed for want of a right (it used to return before it wrote one, and
/// wrote a result of `0` when it did write). A refusal goes through [`AuditRing::refused`], so one that repeats is counted.
fn conclude_cap(
    tf: &mut TrapFrame,
    kind: AuditKind,
    arg0: usize,
    arg1: usize,
    result: Result<Option<CapHandle>, SysError>,
) {
    match result {
        Ok(handle) => {
            ok(tf);
            if let Some(h) = handle {
                tf.gpr[REG_A1] = h.0 as usize;
            }
            AUDIT.lock_free_append(kind, arg0, arg1, 0);
        }
        Err(e) => {
            err(tf, e);
            AUDIT.refused(kind, arg0, arg1, e as isize);
        }
    }
}

pub fn sys_cap_copy(tf: &mut TrapFrame, tidx: usize, ct: &mut CapTable) {
    let src = CapHandle(tf.gpr[10] as u32);
    let dst = tf.gpr[11];
    let result = (|| {
        // RFC 049 / RFC-0.47-001: COPY, through the one funnel (kind-agnostic: a copy is of a slot-object).
        crate::trap::syscall::require_cap_any_kind_on_ct(&*ct, tidx, src, CapRights::COPY)?;
        let cs = ct.cspace_mut(tidx).ok_or(SysError::InternalError)?;
        cs.copy(src, dst).map(Some)
    })();
    conclude_cap(tf, AuditKind::CapCopy, src.0 as usize, dst, result);
}

pub fn sys_cap_mint(tf: &mut TrapFrame, tidx: usize, ct: &mut CapTable) {
    let src = CapHandle(tf.gpr[10] as u32);
    let dst = tf.gpr[11];
    let rights = CapRights(tf.gpr[12] as u64); // v0.2: CapRights is u64
    let badge = tf.gpr[13] as u64;
    let result = (|| {
        // RFC 049 / RFC-0.47-001: MINT, through the one funnel.
        crate::trap::syscall::require_cap_any_kind_on_ct(&*ct, tidx, src, CapRights::MINT)?;
        let cs = ct.cspace_mut(tidx).ok_or(SysError::InternalError)?;
        cs.mint(src, dst, rights, badge).map(Some)
    })();
    conclude_cap(tf, AuditKind::CapMint, src.0 as usize, dst, result);
}

/// `sys_cap_delete(a0=cap_handle) -> a0=status` -- releases the capability, **by the same implementation as
/// `sys_cap_drop`** (`fjell_cap::enforcement::cap_drop`; RFC-0.47-001 D5).
///
/// No authority is checked, and a revoked lease does not stop it: releasing what you hold can only reduce
/// authority. It differs from `cap_drop` in exactly two ways, both true: an **empty slot** answers
/// `SlotEmpty` (`cap_drop`: `InvalidCap`), and it **audits every attempt** including failures, with the error
/// (`cap_drop` audits successes).
pub fn sys_cap_delete(tf: &mut TrapFrame, tidx: usize, ct: &mut CapTable) {
    let h = CapHandle(tf.gpr[10] as u32);
    let result = (|| {
        let cs = ct.cspace_mut(tidx).ok_or(SysError::InternalError)?;
        match fjell_cap::enforcement::cap_drop(cs, h) {
            Ok(()) => Ok(None),
            Err(fjell_cap::rights::CapError::Dropped) => Err(SysError::SlotEmpty),
            Err(e) => Err(e.into()),
        }
    })();
    conclude_cap(tf, AuditKind::CapDelete, h.0 as usize, 0, result);
}

pub fn sys_cap_inspect(tf: &mut TrapFrame, tidx: usize, ct: &CapTable) {
    let h = CapHandle(tf.gpr[10] as u32);
    // RFC 049 / RFC-0.47-001: INSPECT, through the one funnel, *before* any metadata is exposed -- so a caller
    // without the right is told nothing about the capability, not even that its lease was revoked.
    if let Err(e) =
        crate::trap::syscall::require_cap_any_kind_on_ct(ct, tidx, h, CapRights::INSPECT)
    {
        err(tf, e);
        return;
    }
    let cs = match ct.cspace(tidx) {
        Some(c) => c,
        None => {
            err(tf, SysError::InternalError);
            return;
        }
    };
    match cs.inspect(h) {
        Ok((kind, rights, badge)) => {
            ok(tf);
            tf.gpr[REG_A1] = kind as usize;
            tf.gpr[12] = rights.0 as usize;
            tf.gpr[13] = badge as usize;
        }
        Err(e) => err(tf, e),
    }
}

/// Refuse a `sys_cap_install` with `e` and put the refusal in the audit trail
/// (RFC-0.45-002 R4, ruling 4): kind `CapInstallRejected` (`0x0602`), `arg0` = the
/// target task index if one had been determined, else `0xFFFF`; `arg1` = the object the
/// **source capability** names if it resolved, else `0xFFFF`; `result` = the error.
fn refuse_cap_install(
    tf: &mut TrapFrame,
    e: SysError,
    target: Option<usize>,
    object_id: Option<u32>,
) {
    err(tf, e);
    AUDIT.refused(
        AuditKind::CapInstallRejected,
        target.unwrap_or(0xFFFF),
        object_id.map_or(0xFFFF, |o| o as usize),
        e as isize,
    );
}

/// `sys_cap_install(a0=install_cap, a1=src_cap, a2=rights, a3=lease_id)
/// -> a0=status, a1=handle in the target's CSpace` -- RFC 056, as made true by RFC-0.45-002 and
/// made *derivation* by RFC-0.46-002.
///
/// **There is no target argument and no object argument.** The capability is installed into **the
/// caller of the installer's pending IPC reply edge** (the task the installer is serving right now),
/// and its object, kind and rights-ceiling come from **`src_cap`, a capability the installer holds in
/// its own CSpace**. A stale or forged target is unrepresentable; so is an object named by an integer.
/// Authority is derived and attenuated, never minted from nothing: the installer cannot confer what it
/// does not hold.
///
/// * The edge is **read, not consumed** (`CapTable::peek_reply`): the install leaves the
///   edge's lifecycle untouched, so the reply is still sent afterwards by `sys_ipc_reply`.
/// * **The call's own lease binding (`ReplyEdge.lease`) is irrelevant here.** It is `None`
///   for a bootstrap or unbound call, and an unbound call can still be served an install.
///   The installed capability's lease is `lease_id` (a3): created by, and owned by, the
///   installer.
///
/// Checks, in order -- the first needs the CSpace and the lease table, and the rest are
/// `fjell_cap::install::check_install`, a pure function with its own host tests:
///
/// a. the installer holds a `CapKind::CapInstall` capability carrying `CAP_INSTALL`;
/// b. it has a pending reply edge whose caller is `Blocked`;
/// c. `src_cap` resolves to a live capability of an installable kind (`Endpoint` only), naming an
///    allocated object that is not endpoint object 0;
/// d. `rights` is non-empty and inside **both** the source's rights and the installer's envelope;
/// e. `lease_id` is non-zero, `Active`, and **owned by the installer**;
/// f. the target has a free slot -- else `NoMemory`, with no existing slot touched.
///
/// The installed capability has **exactly** the requested rights, the source's scope, `lease_id` bound
/// at its current epoch, and no parent. Success and every refusal are audited
/// (`CapInstalled` `0x0601` / `CapInstallRejected` `0x0602`).
pub fn sys_cap_install(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    tasks: &TaskTable,
    et: &EndpointTable,
) {
    use fjell_abi::lease::LeaseId;
    use fjell_cap::install::{InstallFacts, LeaseFact, ReplyEdgeFact, SourceFact, check_install};
    use fjell_cap::{CapState, slot::Capability, slot::LeaseBinding};

    let install_cap = CapHandle(tf.gpr[REG_A0] as u32);
    let src_cap = CapHandle(tf.gpr[REG_A1] as u32);
    let rights = CapRights(tf.gpr[REG_A2] as u64);
    let lease_id = LeaseId(tf.gpr[REG_A3] as u32);

    // a. The installer's authority.
    if let Err(e) = crate::trap::syscall::require_cap_on_ct(
        ct,
        tidx,
        install_cap,
        CapKind::CapInstall,
        CapRights::CAP_INSTALL,
        None,
    ) {
        refuse_cap_install(tf, e, None, None);
        return;
    }
    let installer_rights = match ct.cspace(tidx).and_then(|cs| cs.get(install_cap).ok()) {
        Some(c) => c.rights,
        None => {
            refuse_cap_install(tf, SysError::InternalError, None, None);
            return;
        }
    };

    // SAFETY: category=kernel-global-mutable  lease table single-threaded.
    let lt = unsafe { crate::get_lease_table() };

    // The source: a capability the installer HOLDS. Resolved **through the funnel** like any other use of a
    // capability -- generation, slot state and its lease if it is bound to one -- with no rights demanded
    // here: *which rights the source holds* is exactly what `check_install` judges against what is asked
    // (RFC-0.46-002), so the funnel's rights step is asked for nothing. (This was a hand-rolled copy of the
    // funnel's steps 1-3 and 7, found by `authority-funnel` the first time it ran on the tree, RFC-0.47-001.)
    let source = match ct.cspace(tidx) {
        None => SourceFact::Unusable(SysError::InternalError),
        Some(cs) => match fjell_cap::enforcement::require_cap_any_kind(
            cs,
            src_cap,
            CapRights::NONE,
            None,
            &*lt,
        ) {
            Err(e) => SourceFact::Unusable(e.to_sys_error()),
            Ok(c) => SourceFact::Held {
                kind: c.kind,
                object_id: c.object_id,
                rights: c.rights,
                scope: c.scope,
                object_allocated: et.is_allocated(c.object_id),
            },
        },
    };
    let src_object = match source {
        SourceFact::Held { object_id, .. } => Some(object_id),
        SourceFact::Unusable(_) => None,
    };

    // The task being served: read the pending edge without consuming it.
    let (target, edge) = match ct.peek_reply(tidx) {
        None => (None, ReplyEdgeFact::Absent),
        Some(e) => {
            let blocked = matches!(
                tasks.get_by_index(e.caller_tid).map(|t| &t.state),
                Some(TaskState::Blocked(_))
            );
            (
                Some(e.caller_tid as usize),
                if blocked {
                    ReplyEdgeFact::CallerBlocked
                } else {
                    ReplyEdgeFact::CallerNotBlocked
                },
            )
        }
    };

    // The lease: owner first, state second (RFC-0.42-001 R2's order).
    let mut epoch = None;
    let lease = if lease_id.0 == 0 {
        LeaseFact::Zero
    } else {
        match lt.owner(lease_id) {
            Err(e) => LeaseFact::Unreadable(e),
            Ok(owner) if Some(owner) != tasks.id_at(tidx as u16) => LeaseFact::NotOwned,
            Ok(_) => match lt.active_epoch(lease_id) {
                Ok(ep) => {
                    epoch = Some(ep);
                    LeaseFact::Owned(Ok(()))
                }
                Err(e) => LeaseFact::Owned(Err(e)),
            },
        }
    };

    let target_has_free_slot = target
        .and_then(|t| ct.cspace(t))
        .map(|cs| cs.has_free_slot())
        .unwrap_or(false);

    let v = match check_install(&InstallFacts {
        edge,
        source,
        rights,
        installer_rights,
        lease,
        target_has_free_slot,
    }) {
        Ok(v) => v,
        Err(e) => {
            refuse_cap_install(tf, e, target, src_object);
            return;
        }
    };

    // `check_install` returned Ok: `target` is Some, `epoch` is Some, a slot is free.
    let (Some(target_idx), Some(epoch)) = (target, epoch) else {
        refuse_cap_install(tf, SysError::InternalError, target, src_object);
        return;
    };
    let cap = Capability {
        kind: v.kind,
        object_id: v.object_id,
        rights,
        badge: 0,
        scope: v.scope,
        state: CapState::Active,
        lease: Some(LeaseBinding {
            lease_id,
            epoch_at_issue: epoch,
        }),
    };
    let installed = match ct.cspace_mut(target_idx) {
        Some(cs) => cs.install_any(cap),
        None => Err(SysError::InvalidCap),
    };
    match installed {
        Ok(h) => {
            ok(tf);
            tf.gpr[REG_A1] = h.0 as usize;
            AUDIT.lock_free_append(AuditKind::CapInstalled, target_idx, v.object_id as usize, 0);
        }
        Err(e) => refuse_cap_install(tf, e, Some(target_idx), Some(v.object_id)),
    }
}

// ── IPC syscalls ──────────────────────────────────────────────────────────────

/// Read a message tag from the register a send, a call or a reply puts it in. A tag that names more words than a message carries
/// (`IPC_WORDS`, four: the registers there are) or any capability (`IPC_CAPS`, none: no transfer exists) is **refused** with `MsgTooLong`
/// (RFC-0.57-008 D4, A5). The reading is `MessageTag::from_register`, where the host tests are: one for the three syscalls, so they cannot
/// disagree about what a tag may say.
fn parse_tag(raw: u64) -> Result<MessageTag, SysError> {
    MessageTag::from_register(raw).ok_or(SysError::MsgTooLong)
}

/// Write a message's tag and **every** word register a receiver reads: the words the tag names, zero in the rest (RFC-0.57-008 D3, A1).
/// `a1` = the packed tag, `a2`..`a5` = words 0..3. Which words arrive is `MessageTag::delivered`, where the host test is.
fn write_message(tf: &mut TrapFrame, tag: MessageTag, words: &[u64; IPC_WORDS]) {
    tf.gpr[REG_A1] = tag.to_register();
    for (i, w) in tag.delivered(words).iter().enumerate() {
        tf.gpr[12 + i] = *w as usize;
    }
}

/// Build a PendingMessage from the trap frame.
/// a0 = ep_handle, a1 = packed tag, a2..a5 = words 0..3
fn build_msg(
    tf: &TrapFrame,
    tidx: usize,
    ct: &CapTable,
    tasks: &TaskTable,
    is_call: bool,
) -> Result<(u32, PendingMessage), SysError> {
    let ep_h = CapHandle(tf.gpr[10] as u32);
    let tag = parse_tag(tf.gpr[11] as u64)?;

    let cs = ct.cspace(tidx).ok_or(SysError::InternalError)?;
    // The caller (`sys_ipc_send` / `sys_ipc_call`) has already put `ep_h` through the funnel as an `Endpoint`
    // with the right; this reads the object it names and the badge.
    let cap = cs.get(ep_h)?;

    // The words the tag names, and zero for every other (RFC-0.57-008 D3): a word that was not sent is not whatever the register held.
    let mut words = [0u64; IPC_WORDS];
    for (i, w) in words.iter_mut().enumerate().take(tag.words as usize) {
        *w = tf.gpr[12 + i] as u64;
    }

    // RFC 055: look up sender's image_id for kernel-attested identity. From the task table the caller
    // already holds -- this used to reach for `get_kernel_state()` a second time, taking a second `&mut` to
    // the table its caller was holding, under a comment that claimed `require_cap` had validated something
    // (RFC-0.47-001 R8).
    let sender_image_id = {
        tasks
            .get_by_index(tidx as u16)
            .map(|t| t.image_id.0)
            .unwrap_or(0xFFFF)
    };

    Ok((
        cap.object_id,
        PendingMessage {
            tag,
            sender_tid: tidx as u16,
            sender_image_id,
            sender_badge: cap.badge,
            words,
            cap_present: false,
            cap_kind: 0,
            cap_obj_id: 0,
            cap_rights: 0,
            is_call,
            lease: cap.lease,
        },
    ))
}

/// The IPC syscalls' authority (RFC-0.47-001 R3): the capability named in `a0` must be an **`Endpoint`**
/// carrying `right`, with a live lease -- all seven funnel checks, through the one funnel.
///
/// This replaced `check_right`, a second local funnel that tested one right and the lease and **never the
/// kind**, so `sys_ipc_recv` and `sys_ipc_try_recv` took `object_id` from any capability holding the `RECV`
/// bit and used it as an endpoint id (E-129).
fn require_endpoint(
    tf: &TrapFrame,
    tidx: usize,
    ct: &CapTable,
    right: CapRights,
) -> Result<(), SysError> {
    crate::trap::syscall::require_cap_on_ct(
        ct,
        tidx,
        CapHandle(tf.gpr[10] as u32),
        CapKind::Endpoint,
        right,
        None,
    )
}

/// `sys_cap_drop(a0=cap_handle) -> a0=status`
///
/// RFC 032 (v0.2.0): Explicitly drop a capability slot so it can be reused. No authority is checked and a
/// revoked lease does not stop it -- **and the same is true of `cap_delete`**: the two share one implementation
/// (`fjell_cap::enforcement::cap_drop`) and differ only in the error for an empty slot and in auditing
/// failures (RFC-0.47-001 D5). An earlier comment here said `cap_delete` could not release a revoked-lease
/// capability; it could.
pub fn sys_cap_drop(tf: &mut TrapFrame, tidx: usize, ct: &mut CapTable) {
    let h = CapHandle(tf.gpr[10] as u32);
    let cs = match ct.cspace_mut(tidx) {
        Some(c) => c,
        None => {
            err(tf, SysError::InternalError);
            return;
        }
    };
    match fjell_cap::enforcement::cap_drop(cs, h) {
        Ok(()) => {
            ok(tf);
            AUDIT.lock_free_append(AuditKind::CapDrop, h.0 as usize, 0, 0);
        }
        Err(e) => err(tf, e.into()),
    }
}

/// Refuse a `sys_cap_bind_lease` with `e` and put the refusal in the audit trail
/// (RFC-0.42-001 R6): kind `LeaseBindRejected` (`0x0604`), `arg0` = the lease id
/// asked for, `arg1` = the capability slot, `result` = the error.
fn refuse_bind_lease(tf: &mut TrapFrame, e: SysError, lease_id: u32, slot: usize) {
    err(tf, e);
    AUDIT.refused(
        AuditKind::LeaseBindRejected,
        lease_id as usize,
        slot,
        e as isize,
    );
}

/// `sys_cap_bind_lease(a0=cap_handle, a1=lease_id) -> a0=status`
///
/// Bind a lease to a capability in the caller's CSpace so that `require_cap`
/// step 7 verifies the lease is still active on every use (RFC 006, which added
/// `LeaseBinding`; RFC 015 put the check into the use paths).
///
/// **A binding is set once** (RFC-0.38-004): a capability that already carries
/// one is never rebound, to a different lease *or the same one*. Cascading
/// revocation — "revoke lease L and every capability bound to L dies" — is the
/// only revocation of what was derived (the link from a capability to its
/// source was removed at 0.57, RFC-0.57-012 D10), and it is
/// only as strong as the binding's immutability. There is deliberately no unbind;
/// to move a capability off its lease, drop it and copy again from an unbound
/// source.
///
/// Checked in this order, and refused closed at each step:
///
/// 1. **Authority** — the caller holds an `Active` `CapKind::LeaseAdmin`
///    capability that carries **both** `CapRights::LEASE_CREATE` and
///    `CapRights::LEASE_BIND` (RFC-0.42-001 R1) and whose own lease binding, if it
///    has one, is still live. Otherwise `PermissionDenied`. It is first so a caller
///    without authority learns nothing about the target or the lease. The syscall's
///    ABI carries no handle for the authority, so the caller's CSpace is scanned
///    for one. Today `sample-service` and `neg-test` hold it (`task/spawn.rs`).
/// 2. **The target** — `cap_handle` names an occupied slot of the caller's CSpace
///    (generation-checked), else `InvalidCap`; and it is **not already bound**,
///    else `BadState`. No existing `SysError` says "this capability already has a
///    lease" more exactly, and a new one would be an ABI addition.
/// 3. **The lease is the caller's own** (RFC-0.42-001 R2) — *a task binds only
///    leases it created.* A lease that does not exist is `InvalidCap`; one that
///    exists but was created by another task is `PermissionDenied`, whatever its
///    state, so a non-owner learns nothing about it. This closes the hole in the
///    done RFC's own clause (`lease.owner != caller && !caller_has_lease_admin_over`):
///    every `LeaseAdmin` in this tree has scope `Any`, so that second clause would
///    have permitted everything.
/// 4. **The lease is `Active`** — a binding to a `Revoked` lease is dead on
///    arrival, so it is refused with `LeaseRevoked`.
///
/// Only then is the capability stamped with the lease's current epoch.
///
/// **Every refusal is audited** as `AuditKind::LeaseBindRejected` (`0x0604`):
/// `arg0` = the lease id asked for, `arg1` = the capability slot, `result` = the
/// error returned.
pub fn sys_cap_bind_lease(tf: &mut TrapFrame, tidx: usize, ct: &mut CapTable) {
    use fjell_abi::lease::LeaseId;

    let cap_h = CapHandle(tf.gpr[REG_A0] as u32);
    let lease_id = LeaseId(tf.gpr[REG_A1] as u32);
    let slot = cap_h.slot() as usize;

    // SAFETY: category=kernel-global-mutable  lease table single-threaded.
    let lt = unsafe { crate::get_lease_table() };

    // 1. Authority -- **by possession**, through the one funnel (RFC-0.47-001 R4): the caller holds an
    // `Active` `LeaseAdmin` with `LEASE_CREATE` and `LEASE_BIND` whose own lease is live. The syscall names
    // no authorising handle, which is why this is `require_held` and not a handle check. It used to be a
    // hand-rolled scan of the CSpace repeating steps 3, 4, 5 and 7 of the funnel by hand.
    match crate::trap::syscall::require_held_on_ct(
        &*ct,
        tidx,
        CapKind::LeaseAdmin,
        CapRights::LEASE_CREATE | CapRights::LEASE_BIND,
    ) {
        Ok(()) => {}
        Err(SysError::InternalError) => {
            err(tf, SysError::InternalError);
            return;
        }
        Err(_) => {
            // Whatever fell short, the refusal is `PermissionDenied`: which capability was not enough is not
            // the caller's to learn.
            refuse_bind_lease(tf, SysError::PermissionDenied, lease_id.0, slot);
            return;
        }
    }

    // 2. The target: an occupied slot (generation-validated lookup), not yet
    // bound. Refused before the lease is looked at, so the answer to "is this
    // capability already bound" does not depend on the lease's state.
    let cs = match ct.cspace_mut(tidx) {
        Some(c) => c,
        None => {
            err(tf, SysError::InternalError);
            return;
        }
    };
    let cap = match cs.slot_by_handle_mut(cap_h) {
        Ok(s) => match &mut s.cap {
            Some(cap) => cap,
            None => {
                refuse_bind_lease(tf, SysError::InvalidCap, lease_id.0, slot);
                return;
            }
        },
        Err(_) => {
            refuse_bind_lease(tf, SysError::InvalidCap, lease_id.0, slot);
            return;
        }
    };
    if cap.lease.is_some() {
        refuse_bind_lease(tf, SysError::BadState, lease_id.0, slot);
        return;
    }

    // 3. The lease is the caller's own (RFC-0.42-001 R2). Checked before the
    // lease's state, so a non-owner learns nothing about a lease that is not
    // theirs -- not even whether it is still `Active`.
    match lt.owner(lease_id) {
        Ok(owner) if owner == crate::trap::dispatch::current_task_id() => {}
        Ok(_) => {
            refuse_bind_lease(tf, SysError::PermissionDenied, lease_id.0, slot);
            return;
        }
        Err(e) => {
            refuse_bind_lease(tf, e, lease_id.0, slot);
            return;
        }
    }

    // 4. The lease must be Active (fail closed on Revoked).
    let epoch = match lt.active_epoch(lease_id) {
        Ok(e) => e,
        Err(e) => {
            refuse_bind_lease(tf, e, lease_id.0, slot);
            return;
        }
    };

    cap.lease = Some(fjell_cap::slot::LeaseBinding {
        lease_id,
        epoch_at_issue: epoch,
    });
    ok(tf);
    // RFC-0.57-012 D5: a binding is `lease.bound` (`0x0603`), the lease first and then the slot, as in `lease.bind_rejected`. It was written as
    // `cap.mint` with the two the other way round.
    AUDIT.lock_free_append(AuditKind::LeaseBound, lease_id.0 as usize, slot, 0);
}

/// Deliver a PendingMessage into the current task's TrapFrame (for recv/call).
///
/// Register layout (must match `fjell_syscall::sys_ipc_recv_msg`, ABI fix
/// v0.20): a1 = packed tag, a2..a5 = words[0..4], a6 = sender identity.
/// Earlier revisions wrote the sender badge to a2 and shifted the words to
/// a3..a6 — userspace read w0 from a2 (always the badge = 0) and word 3
/// collided with the identity write, so every payload word was lost in
/// transit. The badge is no longer delivered; no userspace consumer existed.
fn deliver(tf: &mut TrapFrame, msg: &PendingMessage) {
    ok(tf);
    write_message(tf, msg.tag, &msg.words);
    // RFC 055: a6 = (sender_tid | sender_image_id << 16) — kernel-attested identity.
    tf.gpr[16] = (msg.sender_tid as usize) | ((msg.sender_image_id as usize) << 16);
}

/// Turn the result of an IPC system call into the answer and the record (RFC-0.57-012 D5, E-206). **The one place** for a send, a
/// receive, a try-receive and a call: the work ends in a result, and the program's answer and the record of a refusal come from it
/// together, so that a branch cannot write one and forget the other (they stood beside each other, and many branches had only one).
///
/// An error other than `WouldBlock` is `ipc.denied`: `arg0` = the slot of the handle, `arg1` = the number of the system call,
/// `result` = the error -- a malformed tag and a full queue among them. **That nothing is waiting is an answer, and not a refusal.**
/// The record goes through [`AuditRing::refused`], so a refusal that repeats is counted.
fn conclude_ipc(tf: &mut TrapFrame, call: SyscallNumber, slot: u32, result: Result<(), SysError>) {
    if let Err(e) = result {
        err(tf, e);
        if e != SysError::WouldBlock {
            AUDIT.refused(
                AuditKind::IpcDenied,
                slot as usize,
                call as usize,
                e as isize,
            );
        }
    }
}

/// The slot of the handle a system call was made with (`a0`), read **before** anything overwrites the register.
fn handle_slot(tf: &TrapFrame) -> u32 {
    CapHandle(tf.gpr[REG_A0] as u32).slot() as u32
}

pub fn sys_ipc_send(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    et: &mut EndpointTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
    cur_id: TaskId,
) {
    let slot = handle_slot(tf);
    let result = ipc_send(tf, tidx, ct, et, tasks, sched, cur_id, slot);
    conclude_ipc(tf, SyscallNumber::IpcSend, slot, result);
}

#[allow(clippy::too_many_arguments)]
fn ipc_send(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    et: &mut EndpointTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
    cur_id: TaskId,
    slot: u32,
) -> Result<(), SysError> {
    // RFC-v0.7.4-003 / C-M-07: debug UART writes removed from production IPC path.
    // IPC events are recorded in the audit ring via AuditKind::IpcSend.
    require_endpoint(tf, tidx, ct, CapRights::SEND)?;
    let (ep_id, msg) = build_msg(tf, tidx, ct, tasks, false)?;
    let ep = et.get_mut(ep_id).ok_or(SysError::InvalidCap)?;

    match ep.send(msg.clone()) {
        Ok(SendResult::Delivered { receiver_tid }) => {
            if let Some(recv_task) = tasks.get_by_index_mut(receiver_tid) {
                deliver(&mut recv_task.trap_frame, &msg);
            }
            wake(tasks, sched, receiver_tid);
            ok(tf);
            AUDIT.lock_free_append(AuditKind::IpcSend, tidx, receiver_tid as usize, 0);
        }
        Ok(SendResult::Queued) => {
            block(tasks, sched, cur_id, SyscallNumber::IpcSend, slot);
            ok(tf);
            AUDIT.lock_free_append(AuditKind::IpcSend, tidx, 0, 0);
        }
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

/// What a receiver does with a message it has just taken off an endpoint's
/// send queue — shared by `sys_ipc_recv` and `sys_ipc_try_recv`, so the two
/// cannot disagree about it (RFC-0.38-003, E-089).
///
/// * a **call**: record the reply edge (with the call's lease binding, RFC 034).
///   The caller is *not* woken — it waits for an explicit `ipc_reply`, and waking
///   it here would let it continue on stale data;
/// * a **one-way send**: wake the sender. `sys_ipc_send` blocks its caller when it
///   queues with no receiver waiting, so a receiver that does not wake it strands
///   it for good.
///
/// Then deliver the message into the receiver's registers and record the audit
/// event.
fn complete_receive(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
    msg: &PendingMessage,
) {
    if msg.is_call {
        if let Some(lb) = msg.lease {
            ct.set_reply_with_lease(tidx, msg.sender_tid, lb);
        } else {
            ct.set_reply(tidx, msg.sender_tid);
        }
    } else {
        wake(tasks, sched, msg.sender_tid);
    }
    deliver(tf, msg);
    AUDIT.lock_free_append(AuditKind::IpcRecv, tidx, msg.sender_tid as usize, 0);
}

pub fn sys_ipc_recv(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    et: &mut EndpointTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
    cur_id: TaskId,
) {
    let slot = handle_slot(tf);
    let result = ipc_recv(tf, tidx, ct, et, tasks, sched, cur_id, slot);
    conclude_ipc(tf, SyscallNumber::IpcRecv, slot, result);
}

#[allow(clippy::too_many_arguments)]
fn ipc_recv(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    et: &mut EndpointTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
    cur_id: TaskId,
    slot: u32,
) -> Result<(), SysError> {
    require_endpoint(tf, tidx, ct, CapRights::RECV)?;
    let ep_h = CapHandle(tf.gpr[10] as u32);
    let (ep_id, recv_lease) = {
        let cs = ct.cspace(tidx).ok_or(SysError::InternalError)?;
        let c = cs.get(ep_h)?;
        (c.object_id, c.lease)
    };
    let ep = et.get_mut(ep_id).ok_or(SysError::InvalidCap)?;
    let waiter = match recv_lease {
        Some(lb) => fjell_ipc::endpoint::RecvWaiter::with_lease(tidx as u16, lb),
        None => fjell_ipc::endpoint::RecvWaiter::no_lease(tidx as u16),
    };
    match ep.recv(waiter) {
        Ok(RecvResult::Delivered(msg)) => {
            complete_receive(tf, tidx, ct, tasks, sched, &msg);
        }
        Ok(RecvResult::Queued) => {
            block(tasks, sched, cur_id, SyscallNumber::IpcRecv, slot);
            AUDIT.lock_free_append(AuditKind::IpcRecv, tidx, 0, 0);
        }
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

pub fn sys_ipc_call(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    et: &mut EndpointTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
    cur_id: TaskId,
) {
    let slot = handle_slot(tf);
    let result = ipc_call(tf, tidx, ct, et, tasks, sched, cur_id, slot);
    conclude_ipc(tf, SyscallNumber::IpcCall, slot, result);
}

#[allow(clippy::too_many_arguments)]
fn ipc_call(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    et: &mut EndpointTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
    cur_id: TaskId,
    slot: u32,
) -> Result<(), SysError> {
    require_endpoint(tf, tidx, ct, CapRights::CALL)?;
    let (ep_id, msg) = build_msg(tf, tidx, ct, tasks, true)?;
    let ep = et.get_mut(ep_id).ok_or(SysError::InvalidCap)?;

    match ep.send(msg.clone()) {
        Ok(SendResult::Delivered { receiver_tid }) => {
            if let Some(recv_task) = tasks.get_by_index_mut(receiver_tid) {
                deliver(&mut recv_task.trap_frame, &msg);
            } else {
            }
            // RFC 034: pass the call's lease binding into the reply edge.
            if let Some(lb) = msg.lease {
                ct.set_reply_with_lease(receiver_tid as usize, tidx as u16, lb);
            } else {
                ct.set_reply(receiver_tid as usize, tidx as u16);
            }
            wake(tasks, sched, receiver_tid);
            block(tasks, sched, cur_id, SyscallNumber::IpcCall, slot);
            ok(tf);
            AUDIT.lock_free_append(AuditKind::IpcCall, tidx, receiver_tid as usize, 0);
        }
        Ok(SendResult::Queued) => {
            // No receiver yet — message queued; block caller until server recvs
            // and then replies.
            block(tasks, sched, cur_id, SyscallNumber::IpcCall, slot);
            ok(tf);
            AUDIT.lock_free_append(AuditKind::IpcCall, tidx, 0, 0);
        }
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

/// A reply has **no handle to name**: its authority is the pending reply edge (below), and `a0` is ignored. A refused one is recorded with
/// `arg0` = `0xFFFF`, *no slot*, as `cap.install_rejected` says *no object determined* (RFC-0.57-012 D5).
const NO_SLOT: u32 = 0xFFFF;

pub fn sys_ipc_reply(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
) {
    let result = ipc_reply(tf, tidx, ct, tasks, sched);
    conclude_ipc(tf, SyscallNumber::IpcReply, NO_SLOT, result);
}

fn ipc_reply(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
) -> Result<(), SysError> {
    // RFC-0.57-008 A1, A2: a reply's tag says how many words it carries, as a send's does, and the kernel holds that boundary -- it
    // copies that many words and writes zero in the rest, whatever the replier's library did. A tag that cannot be valid is refused
    // **before the reply edge is taken**, so the server is still the one who can answer: refusing after would leave the caller waiting
    // for ever.
    let tag = parse_tag(tf.gpr[REG_A1] as u64)?;
    let edge = ct.take_reply(tidx)?;

    // RFC 034: if the call's lease was revoked while the caller was blocked,
    // the reply edge was already cancelled by wake_or_cancel_blocked_ipc_for_lease
    // and the caller was woken with LeaseRevoked.  In that case ct.take_reply()
    // would have returned None (BadState).  This check is defense-in-depth for
    // the case where revoke arrived after take_reply but before delivery.
    if let Some(lb) = edge.lease {
        // SAFETY: category=kernel-global-mutable single hart, and this handler is handed no reference to the
        // lease table; the table is only read here (`check_active(&self, ..)`), and the reference is not kept.
        // (This is *not* a capability check: `sys_ipc_reply`'s authority is the pending reply edge, not a
        // capability, which is why it is outside the funnel -- see `fjell_cap::enforcement`'s module doc.)
        let lt = unsafe { crate::get_lease_table() };
        if lt.check_active(lb.lease_id, lb.epoch_at_issue).is_err() {
            // Lease revoked: drop the reply silently.  The caller is already
            // either woken (by wake_or_cancel) or will fail on next use.
            return Err(SysError::LeaseRevoked);
        }
    }

    if let Some(caller) = tasks.get_by_index_mut(edge.caller_tid) {
        let caller_id = caller.id;
        // Guard: only deliver reply to a task that is still blocked waiting for it.
        // If the caller already exited or faulted, silently drop the reply.
        if matches!(caller.state, crate::task::tcb::TaskState::Blocked(_)) {
            // The tag is in a1 and the words in a2..a5; a0 is the ep handle arg (ignored).
            let mut words = [0u64; IPC_WORDS];
            for (i, w) in words.iter_mut().enumerate() {
                *w = tf.gpr[12 + i] as u64;
            }
            caller.trap_frame.gpr[REG_A0] = SysError::Ok as isize as usize;
            write_message(&mut caller.trap_frame, tag, &words);
            caller.state = crate::task::tcb::TaskState::Runnable;
            sched.enqueue_runnable(caller_id, PRIORITY_USER);
        }
    }
    ok(tf);
    AUDIT.lock_free_append(AuditKind::IpcReply, tidx, edge.caller_tid as usize, 0);
    Ok(())
}

/// `sys_ipc_try_recv(a0=ep_handle) -> a0=status [, a1..=message]`
///
/// RFC 019: Non-blocking receive.  Returns `WouldBlock` immediately if no
/// message is pending on the endpoint, without sleeping the calling task.
/// Used by cooperative service loops to avoid deadlock without preemption.
///
/// RFC-0.38-003 (E-089): on delivery it does exactly what `sys_ipc_recv` does —
/// [`complete_receive`] — so a one-way sender blocked in `sys_ipc_send` is woken
/// and a call gets its reply edge. It used to deliver and stop, which stranded
/// the sender (`driver-uart` never reached `sys_irq_ack`) and would have
/// stranded any caller. That needs the task table and scheduler mutably, so the
/// signature takes them and `dispatch_ipc_try_recv` passes the ones it already
/// holds from its single `get_kernel_state()`.
pub fn sys_ipc_try_recv(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    et: &mut EndpointTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
) {
    let slot = handle_slot(tf);
    let result = ipc_try_recv(tf, tidx, ct, et, tasks, sched);
    conclude_ipc(tf, SyscallNumber::IpcTryRecv, slot, result);
}

fn ipc_try_recv(
    tf: &mut TrapFrame,
    tidx: usize,
    ct: &mut CapTable,
    et: &mut EndpointTable,
    tasks: &mut TaskTable,
    sched: &mut Scheduler,
) -> Result<(), SysError> {
    // Validate endpoint cap (including lease).
    require_endpoint(tf, tidx, ct, CapRights::RECV)?;
    let ep_h = CapHandle(tf.gpr[10] as u32);
    // Resolve the endpoint id in a scope of its own: the shared borrow of `ct`
    // ends here, before `complete_receive` takes it mutably.
    let ep_id = {
        let cs = ct.cspace(tidx).ok_or(SysError::InternalError)?;
        cs.get(ep_h)?.object_id
    };
    let ep = et.get_mut(ep_id).ok_or(SysError::InvalidCap)?;

    use fjell_ipc::endpoint::EndpointError;
    match ep.try_recv() {
        Ok(msg) => {
            complete_receive(tf, tidx, ct, tasks, sched, &msg);
            Ok(())
        }
        // Nothing waiting is an answer and not a refusal: `conclude_ipc` does not record it.
        Err(EndpointError::WouldBlock) => Err(SysError::WouldBlock),
        Err(_) => Err(SysError::InternalError),
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn wake(tasks: &mut TaskTable, sched: &mut Scheduler, tid: u16) {
    if let Some(t) = tasks.get_by_index_mut(tid) {
        if matches!(t.state, TaskState::Blocked(_)) {
            t.state = TaskState::Runnable;
            sched.enqueue_runnable(t.id, PRIORITY_USER);
        }
    }
}

/// Wake a task with a specific error code in `a0` (RFC 034: LeaseRevoked wake).
pub(crate) fn wake_with_error(tasks: &mut TaskTable, sched: &mut Scheduler, tid: u16, e: SysError) {
    if let Some(t) = tasks.get_by_index_mut(tid) {
        if matches!(t.state, TaskState::Blocked(_)) {
            t.trap_frame.gpr[crate::task::tcb::REG_A0] = e as isize as usize;
            t.state = TaskState::Runnable;
            sched.enqueue_runnable(t.id, PRIORITY_USER);
        }
    }
}

/// Block the running task in an IPC call, and **say which call and which slot** (`BlockReason::Ipc`): when a lease revocation wakes it,
/// its record names what it waited in (RFC-0.57-012 D5).
fn block(tasks: &mut TaskTable, sched: &mut Scheduler, id: TaskId, call: SyscallNumber, slot: u32) {
    if let Some(t) = tasks.get_mut(id) {
        t.state = TaskState::Blocked(BlockReason::Ipc {
            call: call as u16,
            slot,
        });
    }
    // Suspend the current slot without dequeuing the next task.
    // schedule_next in the trap dispatcher calls choose_next() after this
    // returns.  Calling on_exit() (which internally calls choose_next()) here
    // would pop a task from the ready queue and discard the result, causing
    // that task to be silently skipped.
    sched.suspend_current();
}
