//! **The shipped state, driven.** A [`World`] owns what the kernel owns for one task and its neighbours: a [`CSpace`], a [`LeaseTable`], and two
//! [`Endpoint`]s. [`World::apply`] calls the functions that the kernel calls (`install_any`, `mint`, `copy`, `delete`, `cap_drop`, `LeaseTable::create`
//! / `revoke` / `revoke_owned_by`), and **nothing here decides what the answer should be**: the answer is the shipped code's.
//!
//! The only thing kept beside the shipped state is the list of handles that it gave out ([`Issued`]) and whether the driver took each one back, because a
//! property needs to ask *"the handle that was dropped: does the code still accept it?"*. That list records what the driver did; it does not say what
//! the code would answer.

use fjell_abi::error::SysError;
use fjell_abi::lease::LeaseId;
use fjell_abi::task::TaskId;
use fjell_cap::enforcement::require_cap_any_kind;
use fjell_cap::{
    CSPACE_SLOTS, CSpace, CapError, CapHandle, CapKind, CapRights, CapState, Capability,
    LeaseBinding, ObjectScope, cap_drop, require_cap,
};
use fjell_ipc::endpoint::{Endpoint, EndpointError, PendingMessage, SendResult};
use fjell_ipc::message::MessageTag;
use fjell_lease::LeaseTable;

/// How many tasks own leases in a generated run.
pub const TASKS: u16 = 3;

/// One step of a generated run. Indices are taken modulo the length of the list they index, so that every generated number means something.
#[derive(Clone, Debug)]
pub enum Op {
    /// `LeaseTable::create` for task `owner`.
    CreateLease { owner: u16 },
    /// `CSpace::install_any` of an `Endpoint` capability with `rights`, bound to the `lease`-th created lease (if any).
    Install { rights: u64, lease: Option<usize> },
    /// `CSpace::mint` from the `src`-th handle given out, into the first free slot.
    Mint { src: usize, rights: u64 },
    /// `CSpace::copy` from the `src`-th handle given out, into the first free slot.
    Copy { src: usize },
    /// `fjell_cap::cap_drop` of the `which`-th handle given out.
    Drop { which: usize },
    /// `CSpace::delete` of the `which`-th handle given out.
    Delete { which: usize },
    /// `LeaseTable::revoke` of the `which`-th created lease.
    RevokeLease { which: usize },
    /// `LeaseTable::revoke_owned_by` for task `owner`, until nothing more is left to revoke (the batch bound).
    TaskEnds { owner: u16 },
}

/// A handle that the shipped code gave out, and what the driver has done with it since.
#[derive(Clone, Copy, Debug)]
pub struct Issued {
    pub handle: CapHandle,
    /// The rights it was given (for a capability installed or derived: what `get` answered then).
    pub rights: CapRights,
    /// The lease it is bound to, if any.
    pub lease: Option<LeaseId>,
    /// The driver took it back (`cap_drop` or `delete` answered `Ok`).
    pub gone: bool,
}

pub struct World {
    pub cs: CSpace,
    pub leases: LeaseTable,
    /// Every lease that `LeaseTable::create` gave out, with its owner.
    pub made: Vec<(LeaseId, TaskId)>,
    pub issued: Vec<Issued>,
    pub eps: [Endpoint; 2],
}

/// Why a send through a capability did not happen: the capability check's answer, or the endpoint's.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    Capability(CapError),
    Endpoint(EndpointError),
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl World {
    pub fn new() -> Self {
        World {
            cs: CSpace::new(),
            leases: LeaseTable::new(),
            made: Vec::new(),
            issued: Vec::new(),
            eps: [Endpoint::new(), Endpoint::new()],
        }
    }

    pub fn task(n: u16) -> TaskId {
        TaskId::new(n % TASKS + 1, 0)
    }

    /// How many slots of the table are occupied, by the table's own account.
    pub fn occupied(&self) -> usize {
        self.cs.slots().iter().filter(|s| s.is_occupied()).count()
    }

    /// The first free slot, by the table's own account.
    pub fn free_slot(&self) -> Option<usize> {
        self.cs
            .slots()
            .iter()
            .position(|s| !s.is_occupied() && s.cap.is_none())
    }

    /// The indices of the handles that the driver has not taken back.
    pub fn live(&self) -> Vec<usize> {
        (0..self.issued.len())
            .filter(|&i| !self.issued[i].gone)
            .collect()
    }

    /// Create a lease owned by task `owner` and remember it.
    pub fn create_lease(&mut self, owner: u16) -> Option<LeaseId> {
        let who = Self::task(owner);
        let id = self.leases.create(who, 0).ok()?;
        self.made.push((id, who));
        Some(id)
    }

    /// Install an `Endpoint` capability with `rights`, bound to lease `lease` at the epoch that the table now has.
    pub fn install(
        &mut self,
        rights: CapRights,
        kind: CapKind,
        lease: Option<LeaseId>,
    ) -> Result<usize, SysError> {
        let binding = match lease {
            Some(id) => Some(LeaseBinding {
                lease_id: id,
                epoch_at_issue: self.leases.current_epoch(id)?,
            }),
            None => None,
        };
        let cap = Capability {
            kind,
            state: CapState::Active,
            object_id: 0,
            rights,
            badge: 0,
            scope: ObjectScope::Any,
            lease: binding,
        };
        let handle = self.cs.install_any(cap)?;
        self.issued.push(Issued {
            handle,
            rights,
            lease,
            gone: false,
        });
        Ok(self.issued.len() - 1)
    }

    fn pick<T: Copy>(list: &[T], n: usize) -> Option<T> {
        if list.is_empty() {
            None
        } else {
            Some(list[n % list.len()])
        }
    }

    /// Apply one step. A step that has nothing to act on (no lease made yet, a full table) does nothing; what the shipped code answered to a step that did
    /// act is in `Applied`.
    pub fn apply(&mut self, op: &Op) -> Applied {
        match *op {
            Op::CreateLease { owner } => Applied::Lease(
                self.create_lease(owner)
                    .map(|_| ())
                    .ok_or(SysError::LeaseTableFull),
            ),
            Op::Install { rights, lease } => {
                let lease_id = lease.and_then(|n| {
                    Self::pick(&self.made.iter().map(|m| m.0).collect::<Vec<_>>(), n)
                });
                Applied::Install(
                    self.install(CapRights(rights), CapKind::Endpoint, lease_id)
                        .map(|_| ()),
                )
            }
            Op::Mint { src, rights } => {
                let live = self.live();
                let (Some(i), Some(dst)) = (Self::pick(&live, src), self.free_slot()) else {
                    return Applied::Nothing;
                };
                let src_issued = self.issued[i];
                let r = self.cs.mint(src_issued.handle, dst, CapRights(rights), 0);
                if let Ok(h) = r {
                    self.issued.push(Issued {
                        handle: h,
                        rights: CapRights(rights),
                        lease: src_issued.lease,
                        gone: false,
                    });
                }
                Applied::Mint(r.map(|_| ()))
            }
            Op::Copy { src } => {
                let live = self.live();
                let (Some(i), Some(dst)) = (Self::pick(&live, src), self.free_slot()) else {
                    return Applied::Nothing;
                };
                let src_issued = self.issued[i];
                let r = self.cs.copy(src_issued.handle, dst);
                if let Ok(h) = r {
                    self.issued.push(Issued {
                        handle: h,
                        rights: src_issued.rights,
                        lease: src_issued.lease,
                        gone: false,
                    });
                }
                Applied::Copy(r.map(|_| ()))
            }
            Op::Drop { which } => {
                let live = self.live();
                let Some(i) = Self::pick(&live, which) else {
                    return Applied::Nothing;
                };
                let r = cap_drop(&mut self.cs, self.issued[i].handle);
                if r.is_ok() {
                    self.issued[i].gone = true;
                }
                Applied::Drop(r)
            }
            Op::Delete { which } => {
                let live = self.live();
                let Some(i) = Self::pick(&live, which) else {
                    return Applied::Nothing;
                };
                let r = self.cs.delete(self.issued[i].handle);
                if r.is_ok() {
                    self.issued[i].gone = true;
                }
                Applied::Delete(r)
            }
            Op::RevokeLease { which } => {
                let ids: Vec<LeaseId> = self.made.iter().map(|m| m.0).collect();
                let Some(id) = Self::pick(&ids, which) else {
                    return Applied::Nothing;
                };
                Applied::Revoke(self.leases.revoke(id).map(|_| ()))
            }
            Op::TaskEnds { owner } => {
                self.task_ends(Self::task(owner));
                Applied::Nothing
            }
        }
    }

    /// `revoke_owned_by`, repeated while the table says that more are left (the batch is bounded).
    pub fn task_ends(&mut self, who: TaskId) {
        loop {
            let batch = self.leases.revoke_owned_by(who);
            if !batch.more {
                break;
            }
        }
    }

    /// What `require_cap_any_kind` says of `h`, asking for `rights`, with the lease table as the checker: **the shipped answer, as the kernel asks it**.
    pub fn answer(&self, h: CapHandle, rights: CapRights) -> Result<(), CapError> {
        require_cap_any_kind(&self.cs, h, rights, None, &self.leases).map(|_| ())
    }

    /// A send through a capability, **in the order that `sys_ipc_send` does it**: the capability check first (kind `Endpoint`, right `SEND`, the lease), and
    /// only then the endpoint. The kernel's own composition is in `fjell-kernel` and cannot run on the host; this is the same two calls.
    pub fn send_through(
        &mut self,
        issued: usize,
        ep: usize,
        label: u16,
        sender: u16,
    ) -> Result<SendResult, Refused> {
        let h = self.issued[issued].handle;
        require_cap(
            &self.cs,
            h,
            CapKind::Endpoint,
            CapRights::SEND,
            None,
            &self.leases,
        )
        .map_err(Refused::Capability)?;
        let lease = self.cs.get(h).ok().and_then(|c| c.lease);
        let msg = PendingMessage {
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
            lease,
        };
        self.eps[ep % 2].send(msg).map_err(Refused::Endpoint)
    }

    /// The generation of every slot and whether it is occupied, as the table says.
    pub fn generations(&self) -> Vec<(u16, bool)> {
        self.cs
            .slots()
            .iter()
            .map(|s| (s.generation, s.is_occupied()))
            .collect()
    }
}

/// What the shipped code answered to one step.
#[derive(Debug, PartialEq, Eq)]
pub enum Applied {
    Nothing,
    Lease(Result<(), SysError>),
    Install(Result<(), SysError>),
    Mint(Result<(), SysError>),
    Copy(Result<(), SysError>),
    Drop(Result<(), CapError>),
    Delete(Result<(), SysError>),
    Revoke(Result<(), SysError>),
}

/// The number of slots in a table, for a property that fills one.
pub const SLOTS: usize = CSPACE_SLOTS;
