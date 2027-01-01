//! The ten properties (RFC v0.6-001 §7.1), **asked of the code that ships** (RFC-0.57-012 D6, E-209).
//!
//! Each takes a [`World`] after a generated run, does what it is about, and returns `Err(why)` if the shipped code answered otherwise. None of them
//! computes what the answer should be from a second implementation: what is compared is the code's answer to one question with its answer to another
//! (*is the handle that I dropped accepted?*), or with the plain fact that the test itself caused.
//!
//! | | What it says | Tried on |
//! |---|---|---|
//! | P1 | A handle that was taken back is never accepted again, even when its slot is in use | `CSpace`, `require_cap_any_kind` |
//! | P2 | A capability that is taken back is refused, twice, and nothing else is touched | `cap_drop`, `CSpace::delete`, `require_cap_any_kind` |
//! | P3 | A narrower copy holds what was asked and no more; a wider one is refused and changes nothing | `CSpace::mint`, `copy` |
//! | P4 | When a lease ends, every capability under it is refused, and no other | `LeaseTable::revoke`, `require_cap_any_kind` |
//! | P5 | When a task ends, the leases that it owned end | `LeaseTable::revoke_owned_by` |
//! | P6 | A message needs the right to send (and the kind), and a refusal puts nothing in the queue | `require_cap`, `Endpoint::send` |
//! | P7 | A receive gets what was sent, in order, or *would block*; nothing is lost or made up | `Endpoint` |
//! | P8 | A message that waits when its lease ends is taken out, and no other | `Endpoint::cancel_by_lease` |
//! | P9 | A slot's generation never goes down, and goes up by one each time its capability is taken out | `CSpace` |
//! | P10 | The table holds `CSPACE_SLOTS` and no more, and a freed slot is used again with a newer generation | `CSpace::install_any` |

use crate::world::{Refused, SLOTS, World};
use fjell_abi::error::SysError;
use fjell_cap::{CapError, CapKind, CapRights, cap_drop};
use fjell_ipc::endpoint::{EndpointError, PendingMessage, RecvResult, RecvWaiter, SendResult};
use fjell_ipc::message::MessageTag;

pub type PropResult = Result<(), String>;

fn fail<T>(s: impl Into<String>) -> Result<T, String> {
    Err(s.into())
}

/// The rights that ask for nothing: what `require_cap_any_kind` must say `Ok` to exactly when the handle is good.
const NOTHING: CapRights = CapRights::NONE;

// ── P1 ───────────────────────────────────────────────────────────────────────

/// A handle that was taken back is **never accepted again**, whatever has been put into its slot since.
pub fn p1_no_generation_alias(w: &World) -> PropResult {
    for (n, it) in w.issued.iter().enumerate().filter(|(_, it)| it.gone) {
        match w.answer(it.handle, NOTHING) {
            Ok(()) => {
                return fail(format!(
                    "P1: the handle #{n} ({:?}) was taken back and the table accepts it",
                    it.handle
                ));
            }
            Err(CapError::GenerationMismatch | CapError::EmptySlot | CapError::Dropped) => {}
            Err(e) => {
                return fail(format!(
                    "P1: the handle #{n} was refused, but with {e:?}, which is not about the handle being old"
                ));
            }
        }
        // The slot is in use again or empty; either way the old generation is not the slot's.
        let slot = &w.cs.slots()[it.handle.slot() as usize];
        if slot.generation == it.handle.generation() && slot.is_occupied() {
            return fail(format!(
                "P1: the slot of #{n} is occupied at the generation of the old handle"
            ));
        }
    }
    Ok(())
}

// ── P2 ───────────────────────────────────────────────────────────────────────

/// Take one live capability back. It is then refused (by `require_cap`, by a second drop, by `delete`), and **every other handle is answered
/// as before**.
pub fn p2_taken_back_is_refused(w: &mut World, which: usize) -> PropResult {
    let live = w.live();
    if live.is_empty() {
        return Ok(());
    }
    let i = live[which % live.len()];
    let h = w.issued[i].handle;
    let before: Vec<_> = w
        .issued
        .iter()
        .map(|it| w.answer(it.handle, NOTHING))
        .collect();
    if cap_drop(&mut w.cs, h).is_err() {
        return fail("P2: cap_drop of a live handle was refused");
    }
    w.issued[i].gone = true;
    if w.answer(h, NOTHING).is_ok() {
        return fail("P2: the capability that was dropped is still accepted");
    }
    if cap_drop(&mut w.cs, h).is_ok() {
        return fail("P2: the same handle was dropped twice");
    }
    if w.cs.delete(h).is_ok() {
        return fail("P2: the handle that was dropped was deleted");
    }
    for (n, (it, b)) in w.issued.iter().zip(before).enumerate() {
        if n != i && w.answer(it.handle, NOTHING) != b {
            return fail(format!("P2: taking #{i} back changed the answer for #{n}"));
        }
    }
    Ok(())
}

// ── P3 ───────────────────────────────────────────────────────────────────────

/// `mint` asked for `ask` from a live handle: **if `ask` is within the source's rights the new capability holds exactly `ask`, of the same kind and lease;
/// if it is not, the call is refused (`RightsExceed`), and neither the table nor the source has changed.** `copy` holds the source's rights exactly.
pub fn p3_narrower_only(w: &mut World, which: usize, ask: u64) -> PropResult {
    let live = w.live();
    let Some(&i) = live.get(which % live.len().max(1)) else {
        return Ok(());
    };
    let Some(dst) = w.free_slot() else {
        return Ok(());
    };
    let src = w.issued[i];
    let src_cap = *w
        .cs
        .get(src.handle)
        .map_err(|e| format!("P3: a live handle has no capability: {e:?}"))?;
    let ask = CapRights(ask);
    let occupied = w.occupied();
    let r = w.cs.mint(src.handle, dst, ask, 0);
    if ask.is_subset_of(src_cap.rights) {
        let h = r.map_err(|e| {
            format!(
                "P3: a narrower mint ({ask:?} of {:?}) was refused: {e:?}",
                src_cap.rights
            )
        })?;
        let got = *w
            .cs
            .get(h)
            .map_err(|e| format!("P3: the minted handle does not read back: {e:?}"))?;
        if got.rights != ask || got.kind != src_cap.kind || got.lease != src_cap.lease {
            return fail(format!(
                "P3: minted {got:?} from {src_cap:?} asking {ask:?}"
            ));
        }
        if w.occupied() != occupied + 1 {
            return fail("P3: a mint did not take exactly one slot");
        }
    } else {
        if r != Err(SysError::RightsExceed) {
            return fail(format!(
                "P3: a wider mint ({ask:?} of {:?}) answered {r:?}, not RightsExceed",
                src_cap.rights
            ));
        }
        if w.occupied() != occupied || w.cs.get(src.handle).map(|c| c.rights) != Ok(src_cap.rights)
        {
            return fail("P3: a refused mint changed the table or its source");
        }
    }
    // `copy` is the source, whole.
    if let Some(dst) = w.free_slot() {
        let c =
            w.cs.copy(src.handle, dst)
                .map_err(|e| format!("P3: copy was refused: {e:?}"))?;
        let got = *w
            .cs
            .get(c)
            .map_err(|e| format!("P3: the copy does not read back: {e:?}"))?;
        if got.rights != src_cap.rights || got.kind != src_cap.kind || got.lease != src_cap.lease {
            return fail(format!("P3: copied {got:?} from {src_cap:?}"));
        }
    }
    Ok(())
}

// ── P4 ───────────────────────────────────────────────────────────────────────

/// When lease `which` ends, **every capability bound to it is refused `LeaseRevoked`, and the answer for every other capability is what it was.**
pub fn p4_lease_end_refuses_its_caps(w: &mut World, which: usize) -> PropResult {
    if w.made.is_empty() {
        return Ok(());
    }
    let (id, _) = w.made[which % w.made.len()];
    let before: Vec<_> = w
        .issued
        .iter()
        .map(|it| w.answer(it.handle, NOTHING))
        .collect();
    if w.leases.revoke(id).is_err() {
        // Already gone in a way that cannot be revoked again: nothing to say.
        return Ok(());
    }
    for (n, (it, b)) in w.issued.iter().zip(before).enumerate() {
        if it.gone {
            continue;
        }
        let now = w.answer(it.handle, NOTHING);
        if it.lease == Some(id) {
            if now != Err(CapError::LeaseRevoked) {
                return fail(format!(
                    "P4: #{n} is under the lease that ended and the answer is {now:?}"
                ));
            }
            // LEASE-005: what a revoked lease left can always be dropped.
            continue;
        }
        if now != b {
            return fail(format!(
                "P4: the end of a lease changed the answer for #{n}, which is not under it: {b:?} -> {now:?}"
            ));
        }
    }
    // LEASE-005: a capability of an ended lease can still be dropped.
    if let Some(n) =
        (0..w.issued.len()).find(|&n| !w.issued[n].gone && w.issued[n].lease == Some(id))
    {
        if cap_drop(&mut w.cs, w.issued[n].handle).is_err() {
            return fail(format!(
                "P4: #{n} is under an ended lease and could not be dropped"
            ));
        }
        w.issued[n].gone = true;
    }
    Ok(())
}

// ── P5 ───────────────────────────────────────────────────────────────────────

/// When task `owner` ends, **every lease that it owned is over, every capability under one is refused, and the leases and capabilities of the others
/// are as they were.** (A boot lease belongs to its subject's lifetime and is not made in a run.)
pub fn p5_task_end_ends_its_leases(w: &mut World, owner: u16) -> PropResult {
    let who = World::task(owner);
    let active_before: Vec<bool> = w
        .made
        .iter()
        .map(|(id, _)| w.leases.active_epoch(*id).is_ok())
        .collect();
    let answers_before: Vec<_> = w
        .issued
        .iter()
        .map(|it| w.answer(it.handle, NOTHING))
        .collect();
    w.task_ends(who);
    for (n, ((id, o), was_active)) in w.made.iter().zip(active_before).enumerate() {
        let active = w.leases.active_epoch(*id).is_ok();
        if *o == who {
            if active {
                return fail(format!(
                    "P5: lease #{n} is owned by the task that ended and is still active"
                ));
            }
        } else if active != was_active {
            return fail(format!(
                "P5: lease #{n} is owned by another task and its state changed"
            ));
        }
    }
    for (n, (it, b)) in w.issued.iter().zip(answers_before).enumerate() {
        if it.gone {
            continue;
        }
        let now = w.answer(it.handle, NOTHING);
        let owned_by_ended = it
            .lease
            .is_some_and(|l| w.made.iter().any(|(id, o)| *id == l && *o == who));
        if owned_by_ended {
            if now != Err(CapError::LeaseRevoked) {
                return fail(format!(
                    "P5: #{n} is under a lease of the task that ended and the answer is {now:?}"
                ));
            }
        } else if now != b {
            return fail(format!(
                "P5: the end of a task changed the answer for #{n}, which is not under its leases"
            ));
        }
    }
    Ok(())
}

// ── P6 ───────────────────────────────────────────────────────────────────────

/// A send through handle `which`: **with the right to send and the kind `Endpoint` it goes, and is queued or delivered; without the right it is
/// refused `MissingRight`; with another kind, `WrongKind`; and a refusal leaves both queues as they were.**
pub fn p6_send_needs_the_right(w: &mut World, rights: u64, as_endpoint: bool) -> PropResult {
    let kind = if as_endpoint {
        CapKind::Endpoint
    } else {
        CapKind::AuditDrain
    };
    let rights = CapRights(rights);
    let n = match w.install(rights, kind, None) {
        Ok(n) => n,
        Err(_) => return Ok(()), // the table is full
    };
    let (sq, rq) = (w.eps[0].send_queue_len(), w.eps[0].recv_queue_len());
    let r = w.send_through(n, 0, 7, 1);
    let allowed = as_endpoint && rights.contains(CapRights::SEND);
    match (&r, allowed) {
        (Ok(_), true) => {}
        (Err(Refused::Capability(CapError::MissingRight)), false) if as_endpoint => {}
        (Err(Refused::Capability(CapError::WrongKind)), false) if !as_endpoint => {}
        (other, _) => {
            return fail(format!(
                "P6: kind {kind:?}, rights {rights:?}: the send answered {other:?}"
            ));
        }
    }
    let moved = w.eps[0].send_queue_len() != sq || w.eps[0].recv_queue_len() != rq;
    if allowed && !moved {
        return fail("P6: an allowed send put nothing in the queue and delivered to nobody");
    }
    if !allowed && moved {
        return fail("P6: a refused send changed a queue");
    }
    Ok(())
}

// ── P7 ───────────────────────────────────────────────────────────────────────

/// One step on an endpoint by itself.
#[derive(Clone, Copy, Debug)]
pub enum EpOp {
    Send { label: u16, sender: u16 },
    TryRecv,
    Recv { tid: u16 },
}

/// A run of sends and receives on one `Endpoint`: **what `try_recv` hands over is what was queued, in the order it was queued, each once; it says
/// `WouldBlock` exactly when nothing is queued; and a `recv` with nothing to take waits, and the next `send` is delivered to it.**
pub fn p7_receive_gets_what_was_sent(ops: &[EpOp]) -> PropResult {
    use fjell_ipc::endpoint::Endpoint;
    let mut ep = Endpoint::new();
    // What the test saw the endpoint accept: the labels that were `Queued`, in the order of acceptance, and the tids that waited.
    let mut queued: std::collections::VecDeque<u16> = Default::default();
    let mut waiting: std::collections::VecDeque<u16> = Default::default();
    for op in ops {
        match *op {
            EpOp::Send { label, sender } => {
                let m = message(label, sender);
                match ep.send(m) {
                    Ok(SendResult::Queued) => queued.push_back(label),
                    Ok(SendResult::Delivered { receiver_tid }) => {
                        if waiting.pop_front() != Some(receiver_tid) {
                            return fail(
                                "P7: a send was delivered to a receiver that was not the first to wait",
                            );
                        }
                    }
                    Err(_) => {} // a full queue, or the sender is already queued: nothing was accepted
                }
            }
            EpOp::TryRecv => match ep.try_recv() {
                Ok(m) => {
                    if queued.pop_front() != Some(m.tag.label) {
                        return fail(
                            "P7: try_recv handed over a message that is not the oldest one that was queued",
                        );
                    }
                }
                Err(EndpointError::WouldBlock) => {
                    if !queued.is_empty() {
                        return fail("P7: try_recv said WouldBlock with a message queued");
                    }
                }
                Err(e) => return fail(format!("P7: try_recv answered {e:?}")),
            },
            EpOp::Recv { tid } => match ep.recv(RecvWaiter::no_lease(tid)) {
                Ok(RecvResult::Delivered(m)) => {
                    if queued.pop_front() != Some(m.tag.label) {
                        return fail(
                            "P7: recv delivered a message that is not the oldest one that was queued",
                        );
                    }
                }
                Ok(RecvResult::Queued) => {
                    if !queued.is_empty() {
                        return fail("P7: a receive waited although a message was queued");
                    }
                    waiting.push_back(tid);
                }
                Err(_) => {}
            },
        }
        if ep.send_queue_len() != queued.len() || ep.recv_queue_len() != waiting.len() {
            return fail(format!(
                "P7: the endpoint holds {} messages and {} waiting receivers; the run made {} and {}",
                ep.send_queue_len(),
                ep.recv_queue_len(),
                queued.len(),
                waiting.len()
            ));
        }
    }
    Ok(())
}

fn message(label: u16, sender: u16) -> PendingMessage {
    PendingMessage {
        tag: MessageTag::new(label, 0, 0),
        sender_tid: sender,
        sender_image_id: 0,
        sender_badge: 0,
        words: [0; fjell_ipc::message::IPC_WORDS],
        cap_present: false,
        cap_kind: 0,
        cap_obj_id: 0,
        cap_rights: 0,
        is_call: false,
        lease: None,
    }
}

// ── P8 ───────────────────────────────────────────────────────────────────────

/// Messages wait on an endpoint, each bound to one of two leases (or to none). One lease ends. **`cancel_by_lease` takes out exactly the messages bound to it,
/// names their senders, and the others stay, in order; a later `try_recv` never hands over one that was taken out.**
pub fn p8_a_waiting_message_goes_with_its_lease(
    w: &mut World,
    bindings: &[Option<bool>],
    end_first: bool,
) -> PropResult {
    use fjell_cap::LeaseBinding;
    let a = w.create_lease(0).ok_or("P8: no lease")?;
    let b = w.create_lease(1).ok_or("P8: no lease")?;
    let (ea, eb) = (
        w.leases.current_epoch(a).map_err(|e| format!("{e:?}"))?,
        w.leases.current_epoch(b).map_err(|e| format!("{e:?}"))?,
    );
    let mut kept: Vec<u16> = Vec::new();
    let mut gone: Vec<u16> = Vec::new();
    let ending = if end_first { a } else { b };
    for (n, bind) in bindings.iter().enumerate() {
        let label = n as u16 + 1;
        let lease = match bind {
            Some(false) => Some(LeaseBinding {
                lease_id: a,
                epoch_at_issue: ea,
            }),
            Some(true) => Some(LeaseBinding {
                lease_id: b,
                epoch_at_issue: eb,
            }),
            None => None,
        };
        let mut m = message(label, label);
        m.lease = lease;
        match w.eps[0].send(m) {
            Ok(SendResult::Queued) => {
                if lease.is_some_and(|l| l.lease_id == ending) {
                    gone.push(label);
                } else {
                    kept.push(label);
                }
            }
            _ => {}
        }
    }
    let r = w
        .leases
        .revoke(ending)
        .map_err(|e| format!("P8: revoke: {e:?}"))?;
    let c = w.eps[0].cancel_by_lease(ending, r.ended.0);
    let mut named: Vec<u16> = c.senders().to_vec();
    named.sort_unstable();
    let mut want = gone.clone();
    want.sort_unstable();
    if named != want {
        return fail(format!(
            "P8: cancel_by_lease named the senders {named:?}; the messages bound to that lease were from {want:?}"
        ));
    }
    for label in kept {
        match w.eps[0].try_recv() {
            Ok(m) if m.tag.label == label => {}
            other => {
                return fail(format!(
                    "P8: the message {label} should have stayed and try_recv gave {:?}",
                    other.map(|m| m.tag.label)
                ));
            }
        }
    }
    if w.eps[0].try_recv().is_ok() {
        return fail("P8: a message that was taken out is still in the queue");
    }
    Ok(())
}

// ── P9 ───────────────────────────────────────────────────────────────────────

/// Across one step: **no slot's generation goes down, and it goes up by exactly one for a slot whose capability was taken out, and for no other.**
pub fn p9_generation_only_goes_up(before: &[(u16, bool)], after: &[(u16, bool)]) -> PropResult {
    for (i, (b, a)) in before.iter().zip(after).enumerate() {
        let emptied = b.1 && !a.1;
        let want = if emptied { b.0.wrapping_add(1) } else { b.0 };
        if a.0 != want {
            return fail(format!(
                "P9: slot {i}: generation {} -> {} (emptied: {emptied}), expected {want}",
                b.0, a.0
            ));
        }
    }
    Ok(())
}

// ── P10 ──────────────────────────────────────────────────────────────────────

/// After the run, **fill the table**: exactly `SLOTS` installs in all succeed, the next is refused `NoMemory` and changes nothing, no slot count
/// exceeds `SLOTS`, a copy into a full table is refused, and after one capability is taken out the next install is put in **that slot, with a newer generation**.
pub fn p10_the_table_is_bounded(w: &mut World) -> PropResult {
    if w.occupied() > SLOTS {
        return fail("P10: more slots occupied than the table has");
    }
    while w.occupied() < SLOTS {
        if w.install(CapRights::SEND, CapKind::Endpoint, None).is_err() {
            return fail(
                "P10: an install was refused while a slot was free (or the table counts one wrong)",
            );
        }
    }
    if w.occupied() != SLOTS {
        return fail("P10: the table is not full after filling it");
    }
    let before = w.generations();
    match w.install(CapRights::SEND, CapKind::Endpoint, None) {
        Err(SysError::NoMemory) => {}
        other => {
            return fail(format!(
                "P10: an install into a full table answered {other:?}"
            ));
        }
    }
    if w.generations() != before || w.occupied() != SLOTS {
        return fail("P10: a refused install changed the table");
    }
    let live = w.live();
    let Some(&i) = live.first() else {
        return fail("P10: a full table has no live handle");
    };
    let h = w.issued[i].handle;
    // A copy has nowhere to go: with no free slot, into an occupied one.
    let occupied_slot = (h.slot() as usize + 1) % SLOTS;
    if w.cs.copy(h, occupied_slot).is_ok() {
        return fail("P10: a copy into an occupied slot of a full table succeeded");
    }
    if cap_drop(&mut w.cs, h).is_err() {
        return fail("P10: a live handle of a full table could not be dropped");
    }
    w.issued[i].gone = true;
    let n = w
        .install(CapRights::SEND, CapKind::Endpoint, None)
        .map_err(|e| format!("P10: install after a drop: {e:?}"))?;
    let new = w.issued[n].handle;
    if new.slot() != h.slot() || new.generation() == h.generation() {
        return fail(format!(
            "P10: the freed slot {} was not used again with a newer generation ({:?} then {:?})",
            h.slot(),
            h,
            new
        ));
    }
    Ok(())
}
