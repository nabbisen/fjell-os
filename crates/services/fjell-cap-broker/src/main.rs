//! Capability broker (RFC 040 — v0.2.0 Security Boundary Closure).
//!
//! # State machine
//!
//! ```text
//! ┌───────────┐   BOOTSTRAP_COMPLETE   ┌────────────┐
//! │ Bootstrap │ ─────────────────────► │ Enforcing  │
//! └───────────┘  (from init only)      └────────────┘
//! ```
//!
//! **Bootstrap state**: cap-broker is up but the policy engine is not
//! enforcing.  Only `init` (ImageId 0) may communicate.  The bootstrap
//! message carries no payload in v0.2 (policy is compiled in).
//!
//! **Enforcing state**: all requests go through the three-phase evaluator
//! (deny → allow → default deny).  Grants are lease-bound (BROKER-004); the lease is
//! recorded in the `DelegationRecord` tree.
//!
//! # Policy evaluation (BROKER-001 through BROKER-008)
//!
//! ```text
//! Phase 1: explicit Deny  → reject immediately
//! Phase 2: explicit Allow → grant with rights intersection
//! Phase 3: default Deny   → reject (BROKER-001)
//! ```
//!
//! # BROKER-004 (RFC-0.45-002 R5)
//!
//! **Every capability the broker installs is bound to a lease the broker owns, so that
//! revoking the lease kills the capability.** The broker creates one lease per granted
//! request (`LEASE_CREATE`, slot 11), the kernel binds the installed capability to it
//! inside `sys_cap_install`, and the real lease id is recorded in the `DelegationRecord`.
//! The comment that used to cite this rule defined it nowhere and discarded the lease.
//!
//! # IPC protocol
//!
//! ```text
//! CAP_REQUEST (label=0x020, nwords=3):
//!   w0 = resource_class   (ResourceClass discriminant, u32)
//!   w1 = unused
//!   w2 = requested_rights (CapRights bits, u64 low 32)
//!   The requester is the kernel-attested sender ImageId (RFC 055), never the payload.
//! Reply: CAP_DENIED, or label CAP_GRANTED with four words
//!   w0 = the installed capability's handle in the *requester's* CSpace,
//!   w1 = the full 32-bit `LeaseId` it is bound to (generation in the high half),
//!   w2 = the requester's task index, w3 = 0.
//!   (RFC-0.46-001: this was packed into the label, with the lease in 8 bits; a lease id carries a live
//!   generation now and does not fit.)
//!
//! CAP_REVOKE (label=0x023): w0 = lease id. Honoured only for a lease in the broker's own
//!   delegation table, and only at the request of that record's grantee or of `init`
//!   (RFC-0.45-002 R7). Reply: `CAP_REVOKED` with the lease's new epoch in word 0, or `REFUSED`.
//!
//! BOOTSTRAP_COMPLETE (label=0x100):
//!   no payload
//! Reply: 0 (ok) or -1 (already enforcing).
//! ```

#![no_std]
#![no_main]
mod rt;

use fjell_abi::lease::LeaseId;
use fjell_abi::service::ImageId;
use fjell_cap::{CapHandle, CapRights};
use fjell_cap_broker::{Decision, ResourceClass, decide};
use fjell_service_api::receive::{Listener, Message};
use fjell_service_api::tags;
use fjell_syscall::{
    sys_cap_install, sys_debug_writeln, sys_exit, sys_ipc_reply, sys_ipc_reply4, sys_lease_create,
    sys_lease_revoke,
};

// ── The broker's own capabilities (installed by the kernel at spawn) ─────────
//
// Declared as constants so `capability-topology` reads them against `spawn.rs`'s installs.
// (A runtime install is not seen by that instrument -- see `fjell-consistency-check`'s
// `object_zero` note; the audit trail is what gates those.)

/// `CapInstall` capability: `CAP_INSTALL` plus the envelope of rights an install may confer.
const CAP_INSTALL_CAP: CapHandle = CapHandle(10);
/// `LeaseAdmin` capability: `LEASE_CREATE | LEASE_REVOKE` (not `LEASE_BIND`).
const LEASE_ADMIN_CAP: CapHandle = CapHandle(11);

// ── Delegation record ─────────────────────────────────────────────────────────

const MAX_DELEGATIONS: usize = 64;

/// The most grants one requester may hold at once (RFC-0.46-001 R-G). **The property:** one requester
/// cannot spend the broker's share of the kernel's lease table on its own. The request-then-drop loop 0.45
/// measured never revoked its leases (dropping a capability does not touch its lease), so recycling revoked
/// slots could not have bounded it; this does, and the kernel's per-owner quota bounds the broker's total
/// as defence in depth. A grantee frees a slot with `CAP_REVOKE`.
const MAX_GRANTS_PER_REQUESTER: usize = 4;

/// One entry in the cap-broker delegation tree (RFC 040 §2.4).
///
/// Tracks every lease-bound grant so that:
/// - Revoke cascades to all children of a lease (cap-broker policy layer).
/// - Audit records contain the full delegation path.
#[derive(Clone, Copy)]
#[allow(dead_code)] // fields written at grant time; read path lands with audit export
struct DelegationRecord {
    /// 0 = root delegation (from cap-broker to a service).
    parent_idx: u8,
    /// Requester ImageId (grantee).
    requester: u16,
    /// Resource class granted.
    resource: u16,
    /// Actual rights granted (intersection of requested and allowed).
    rights: u64,
    /// The kernel `LeaseId` assigned to this grant, **in full** (generation in the high half). It was a
    /// `u16` of the low bits while lease slots were never reused; with reuse (RFC-0.46-001) the index alone
    /// no longer names one lease, and a record for a reclaimed slot must not match a stale revoke.
    lease_id: u32,
    /// Whether this slot is occupied.
    active: bool,
}

impl DelegationRecord {
    const fn empty() -> Self {
        DelegationRecord {
            parent_idx: 0,
            requester: 0,
            resource: 0,
            rights: 0,
            lease_id: 0,
            active: false,
        }
    }
}

struct DelegationTree {
    records: [DelegationRecord; MAX_DELEGATIONS],
    len: usize,
}

impl DelegationTree {
    const fn new() -> Self {
        DelegationTree {
            records: [const { DelegationRecord::empty() }; MAX_DELEGATIONS],
            len: 0,
        }
    }

    fn insert(&mut self, rec: DelegationRecord) -> bool {
        if self.len >= MAX_DELEGATIONS {
            return false;
        }
        // Find a free slot.
        for slot in self.records.iter_mut() {
            if !slot.active {
                *slot = DelegationRecord {
                    active: true,
                    ..rec
                };
                self.len += 1;
                return true;
            }
        }
        false
    }

    /// Grants `requester` currently holds (active records). RFC-0.46-001 R-G.
    fn outstanding_for(&self, requester: u16) -> usize {
        self.records
            .iter()
            .filter(|r| r.active && r.requester == requester)
            .count()
    }

    /// Room for one more record. Checked **before** a lease is created or a capability
    /// installed, so a full table refuses the request instead of leaving an installed
    /// capability the broker has no record of.
    fn has_room(&self) -> bool {
        self.records.iter().any(|r| !r.active)
    }

    /// The grantee of the active record for `lease_id`, if the broker granted one
    /// (RFC-0.45-002 R7: a lease the broker did not create is not the broker's to revoke).
    fn grantee_of(&self, lease_id: u32) -> Option<u16> {
        self.records
            .iter()
            .find(|r| r.active && r.lease_id == lease_id)
            .map(|r| r.requester)
    }

    fn revoke_lease(&mut self, lease_id: u32) {
        for slot in self.records.iter_mut() {
            if slot.active && slot.lease_id == lease_id {
                *slot = DelegationRecord::empty();
                if self.len > 0 {
                    self.len -= 1;
                }
            }
        }
    }
}

// ── Broker state machine ──────────────────────────────────────────────────────

/// One-way typestate for the capability broker (RFC 040 §2.1).
///
/// ```text
/// Bootstrap ──(BOOTSTRAP_COMPLETE from init)──► Enforcing
/// ```
///
/// In `Bootstrap` state only `init` may send requests and the only accepted
/// message label is `BOOTSTRAP_COMPLETE`.
///
/// In `Enforcing` state the full three-phase policy engine is active.
#[derive(Clone, Copy, PartialEq, Eq)]
enum BrokerState {
    Bootstrap,
    Enforcing,
}

// ── Service entry point ───────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("RFC040: cap-broker Bootstrap");

    let mut state = BrokerState::Bootstrap;
    let mut tree = DelegationTree::new();

    // RFC-0.57-008 F1: a receive that failed is `None`; the listener has said so once and yielded.
    let mut rx = Listener::new("cap-broker");
    loop {
        // RFC 037 cooperative shape: blocking recv (try_recv not available
        // in current fjell-syscall; replace when IpcTryRecv is exposed).
        match rx.recv(0u32) {
            Some(Message {
                label: tag,
                words: [w0, w1, w2, _w3],
                sender: sender_identity,
            }) => {
                // ── Bootstrap handoff ────────────────────────────────────────
                if tag == tags::BOOTSTRAP_COMPLETE {
                    if state == BrokerState::Bootstrap {
                        // RFC 055: verify sender is init (ImageId 0) via attested identity.
                        let sender_image_id = fjell_syscall::ipc_sender_image_id(sender_identity);
                        if sender_image_id != ImageId::INIT.0 {
                            let _ = sys_ipc_reply(tags::REFUSED);
                            continue;
                        }
                        state = BrokerState::Enforcing;
                        sys_debug_writeln("RFC040: cap-broker Enforcing");
                        // RFC-0.57-008 R2: the broker says *I now enforce* in a label of its own; `init` prints its line on this and nothing else.
                        let _ = sys_ipc_reply(tags::BOOTSTRAP_ENFORCING);
                    } else {
                        // Already enforcing — reject.
                        let _ = sys_ipc_reply(tags::REFUSED);
                    }
                    continue;
                }

                // ── Capability request ───────────────────────────────────────
                if tag == tags::CAP_REQUEST {
                    // Reject in Bootstrap state: policy engine not yet active.
                    if state == BrokerState::Bootstrap {
                        let _ = sys_ipc_reply(tags::CAP_DENIED);
                        continue;
                    }

                    // RFC 055: use kernel-attested sender image_id (not payload w0).
                    let requester = ImageId(fjell_syscall::ipc_sender_image_id(sender_identity));
                    let resource_class = ResourceClass::from_u32(w0 as u32); // w0 is now resource (was requester)
                    let requested_rights = CapRights(w2 as u64); // v0.2: u64 rights

                    // RFC-0.57-002 Amendment 6: the policy, the installable class, the rule's object and the capability the broker holds to
                    // derive it from are decided by the library's `decide` -- the code the host tests run. This service acts on the answer.
                    match decide(requester, resource_class, requested_rights) {
                        Decision::Refuse(why) => {
                            if let Some(line) = why.line() {
                                sys_debug_writeln(line);
                            }
                            let _ = sys_ipc_reply(tags::CAP_DENIED);
                        }
                        Decision::Grant {
                            rights: granted_rights,
                            broker_slot,
                            ..
                        } => {
                            // RFC-0.46-002: the broker installs only what it HOLDS (`BROKERED_ENDPOINTS` says which slot holds a
                            // capability to the rule's object, and with what rights).
                            let src_cap = CapHandle::new(broker_slot as u16, 0);
                            if !tree.has_room() {
                                sys_debug_writeln("cap-broker: refused: delegation table full");
                                let _ = sys_ipc_reply(tags::CAP_DENIED);
                                continue;
                            }
                            if tree.outstanding_for(requester.0) >= MAX_GRANTS_PER_REQUESTER {
                                sys_debug_writeln(
                                    "cap-broker: refused: requester is at its outstanding-grant limit",
                                );
                                let _ = sys_ipc_reply(tags::CAP_DENIED);
                                continue;
                            }

                            // BROKER-004: the grant is lease-bound. The lease is created by,
                            // and owned by, the broker; the kernel binds the installed
                            // capability to it inside `sys_cap_install`.
                            //
                            // NB the call's own lease binding (the reply edge's) is
                            // irrelevant to this: an unbound call can be served an install.
                            let lease = match sys_lease_create(LEASE_ADMIN_CAP.0, 0) {
                                Ok(l) => l,
                                Err(e) => {
                                    // Two distinct reasons, two distinct lines (RFC-0.46-001): this
                                    // owner is at its kernel quota, or the whole table is full.
                                    sys_debug_writeln(match e {
                                        fjell_abi::error::SysError::LeaseQuotaExceeded => {
                                            "cap-broker: refused: broker is at its lease quota"
                                        }
                                        fjell_abi::error::SysError::LeaseTableFull => {
                                            "cap-broker: refused: lease table full"
                                        }
                                        _ => "cap-broker: refused: no lease available",
                                    });
                                    let _ = sys_ipc_reply(tags::CAP_DENIED);
                                    continue;
                                }
                            };

                            // RFC-0.45-002: the capability is installed into the task being
                            // served -- the caller of this very call. There is no target to
                            // name, so none can be wrong.
                            match sys_cap_install(CAP_INSTALL_CAP, src_cap, granted_rights.0, lease)
                            {
                                Ok(new_handle) => {
                                    tree.insert(DelegationRecord {
                                        parent_idx: 0,
                                        requester: requester.0,
                                        resource: resource_class as u16,
                                        rights: granted_rights.0,
                                        lease_id: lease.0,
                                        active: true,
                                    });
                                    let requester_tid =
                                        fjell_syscall::ipc_sender_tid(sender_identity) as usize;
                                    // Words, not a packed label (RFC-0.46-001): the lease id is a full
                                    // 32 bits now that its generation is live, and does not fit beside
                                    // the handle.
                                    let _ = sys_ipc_reply4(
                                        tags::CAP_GRANTED,
                                        [new_handle.0 as usize, lease.0 as usize, requester_tid, 0],
                                    );
                                }
                                Err(_) => {
                                    // Nothing was installed: do not leave the lease Active.
                                    let _ = sys_lease_revoke(LEASE_ADMIN_CAP.0, lease);
                                    let _ = sys_ipc_reply(tags::CAP_DENIED);
                                }
                            }
                        }
                    }
                    continue;
                }

                // ── Grant revocation (RFC-0.45-002 R7) ───────────────────────
                if tag == tags::CAP_REVOKE {
                    // w0 = lease id. **Authorised**: this arm revokes with the broker's own
                    // `LeaseAdmin`, which -- unlike the requester's -- can revoke any lease in
                    // the system. Without these two checks, any service that can call the
                    // broker could revoke any lease: a confused deputy, created the moment the
                    // broker was given the authority (`R5`). So:
                    //  * the lease must be one **this broker granted** (it is in the table);
                    //  * and the sender must be that grant's grantee, or `init`.
                    let lid = w0 as u32;
                    let sender_image_id = fjell_syscall::ipc_sender_image_id(sender_identity);
                    let authorised = fjell_service_api::cap_broker::revoke_authorised(
                        tree.grantee_of(lid),
                        sender_image_id,
                        ImageId::INIT.0,
                    );
                    if !authorised {
                        sys_debug_writeln(
                            "cap-broker: CAP_REVOKE refused (not the grantee, or not a granted lease)",
                        );
                        let _ = sys_ipc_reply(tags::REFUSED);
                        continue;
                    }
                    match sys_lease_revoke(LEASE_ADMIN_CAP.0, LeaseId(lid)) {
                        Ok(new_epoch) => {
                            // Cascade: remove delegation records for this lease.
                            tree.revoke_lease(lid);
                            let _ =
                                sys_ipc_reply4(tags::CAP_REVOKED, [new_epoch.0 as usize, 0, 0, 0]);
                        }
                        Err(_) => {
                            let _ = sys_ipc_reply(tags::REFUSED);
                        }
                    }
                    continue;
                }

                // ── Shutdown ─────────────────────────────────────────────────
                if tag == tags::SERVICE_SHUTDOWN {
                    let _ = sys_ipc_reply(tags::SERVICE_STOPPING);
                    break;
                }

                // ── Unknown ──────────────────────────────────────────────────
                let _ = (w0, w1, w2); // suppress unused-var lint
                // RFC-0.57-008 R2: a request this service does not know is refused, and not answered with a label that also means *ok*.
                let _ = sys_ipc_reply(tags::REFUSED);
            }
            // A receive that failed: nothing to answer. The listener yielded.
            None => {}
        }
    }

    sys_exit(0)
}
