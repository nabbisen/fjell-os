//! **What `bootctl` holds, and when it holds nothing** (RFC-0.55-001 R7, Amendment 1 A1-1), where a host test can run it.
//!
//! `bootctl` constructs no boot-control block. It has the one `init` hands over -- the block selected from the disk, or the one
//! written because the region held nothing to keep -- or it has none, and then it **gives no A/B answer**: not a health verdict,
//! not a state, not a rollback. [`Owner::block`] is the only way to a block, so a request cannot be answered without one.
//!
//! | what `bootctl` was told | [`Owner::block`] |
//! |---|---|
//! | nothing yet | `Err(NotTold)` |
//! | a block, selected or created | `Ok`, with this boot's try consumed |
//! | no usable mirror | `Err(NoUsableMirror)` |
//! | a block that will not boot (its active slot is empty or failed) | `Err(BootRefused)` |
//!
//! It is told once, by `init` and nobody else.
//!
//! **What reaches the disk** (RFC-0.55-003): the try consumed, a confirmation and a rollback are written back by [`write_back`], through
//! the one capability `bootctl` holds on `storaged`, which confines it to the two boot-control sectors. **Which mirror first is not a constant**
//! (RFC-0.57-005): [`Owner`] holds, beside the block, which mirror is the newest complete copy and whether the other may be written, and a
//! write-back never goes over the newest one first -- see [`write_back`]'s page for the rule and what it does when the other copy is not to be
//! written.
#![no_std]
#![forbid(unsafe_code)]
#[cfg(test)]
extern crate std;

use core::fmt::Write;
use fjell_abi::service::ImageId;
use fjell_service_api::boot_state::{self, Reported, Slot};
use fjell_service_api::chunked::Reassembler;
use fjell_service_api::tags;
use fjell_upgrade_format::{
    BootControlBlock, BootError, BootHandover, HANDOVER_BYTES, HealthVerdict, SlotId,
};
use write_back::{Copies, NotWritten, Persisted};

pub mod write_back;

/// Why there is no block to decide with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoBlock {
    /// `init` has not yet said what the boot found.
    NotTold,
    /// It said there is no usable mirror.
    NoUsableMirror,
    /// It handed over a block whose active slot cannot be booted.
    BootRefused(BootError),
}

impl NoBlock {
    /// Say that `request` is refused for want of a block.
    pub fn refuse(self, request: &str, out: &mut dyn Write) {
        let _ = writeln!(
            out,
            "bootctl: no boot-control block ({}); {request} refused",
            self.why()
        );
    }

    /// The reason, as a console line gives it.
    fn why(self) -> &'static str {
        match self {
            NoBlock::NotTold => "not yet told what the boot found",
            NoBlock::NoUsableMirror => "init found no usable mirror",
            NoBlock::BootRefused(_) => "the block refused the boot",
        }
    }
}

/// What `bootctl` did with a health verdict (RFC-0.55-003 D5, R5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    /// There is no block **yet**: the verdict is held, and applied -- in the order it arrived -- when `init` tells `bootctl` what the boot
    /// found. It is not lost, which a one-way send that `bootctl` refused was (RFC-0.55-001 A2-3).
    Held,
    /// The block decided on it.
    Decided(HealthVerdict),
    /// Not taken, and nothing will be done with it.
    Refused(HealthRefusal),
}

/// Why a health verdict was refused for good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthRefusal {
    /// There is no block and there will not be one: `init` found no usable mirror, or the block it handed over refuses the boot.
    NoBlock(NoBlock),
    /// The block refused the verdict (confirming a slot that has not booted, or one that failed).
    Block(BootError),
    /// `bootctl` is already holding as many verdicts as `service-manager` sends before the handover.
    HeldFull,
}

/// **What `bootctl` did with a verdict it decided and wrote back, and so what the machine does next** (RFC-0.57-005 D6, E-177). It is what
/// [`Owner::decide`] returns, so the caller *acts on it* and asks nothing beside it: whether to reset is decided here, where a host test sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// There is no block **yet**: the verdict is held (see [`Health::Held`]).
    Held,
    /// Not taken, and nothing will be done with it.
    Refused(HealthRefusal),
    /// Healthy: the slot is confirmed, and the block was written back (or could not be: it says so on the console).
    Confirmed,
    /// The slot that failed is the last confirmed one: nothing to roll back to, nothing written, **no reset**.
    NoFallback,
    /// The running slot failed its health check and **the rollback is on the disk** -- at least one mirror holds it, so the next boot selects
    /// it and runs the last confirmed slot. The machine resets.
    RollBack,
    /// The running slot failed its health check and **the rollback could not be recorded**. The machine does **not** reset: the next boot would
    /// start the same candidate and decide the same rollback, for ever. The block is as it was when the verdict was decided -- the candidate is
    /// still the running slot, marked failed -- with its generation raised, once, if the write-back got as far as raising it.
    RollBackNotRecorded(NotWritten),
}

/// How many verdicts are held before the handover: `service-manager` sends at most one of each kind and latches both, so two.
const HELD_VERDICTS: usize = 2;

/// The block, and what is known of the two copies of it on the disk. **One value**, so the order of a write-back is decided from what the
/// disk holds and cannot disagree with the block it writes (RFC-0.57-005 D2).
struct Held {
    block: BootControlBlock,
    copies: Copies,
}

/// The owner's block, or why it has none.
pub struct Owner {
    held: Result<Held, NoBlock>,
    incoming: Reassembler<HANDOVER_BYTES>,
    /// Verdicts that arrived before there was a block, in order.
    waiting: [Option<bool>; HELD_VERDICTS],
    /// **This boot's health verdict** (RFC-0.57-007 Amendment 2 A3), and nothing else's. It is **not** in the block: the block outlives the boot, and a
    /// slot confirmed in an earlier boot (or confirmed from birth, as a new block's slot A is) says nothing about this one. Set by [`Owner::decide`]
    /// when a verdict is *decided*, never when it is held or refused. **A failure is final** ([`Owner::set_verdict`]).
    verdict: boot_state::Health,
}

impl Default for Owner {
    fn default() -> Self {
        Self::new()
    }
}

impl Owner {
    pub const fn new() -> Self {
        Owner {
            held: Err(NoBlock::NotTold),
            incoming: Reassembler::new(),
            waiting: [None; HELD_VERDICTS],
            verdict: boot_state::Health::NotDecided,
        }
    }

    /// Record this boot's verdict. **A failure is final for the boot**: a later pass does not clear it, and nothing else does. A pass is recorded
    /// over *not decided*, and a pass over a pass is the same.
    fn set_verdict(&mut self, v: boot_state::Health) {
        if self.verdict != boot_state::Health::Failed {
            self.verdict = v;
        }
    }

    /// A health verdict (`healthy`: the boot met its target). **With a block, the block decides. Without one *yet*, the verdict is held**
    /// rather than refused: it is applied by [`Owner::take_waiting`]'s caller once the handover has been accepted. Without one for good, it is
    /// refused, and the sender is told so.
    pub fn health(&mut self, healthy: bool) -> Health {
        match &mut self.held {
            Ok(held) => match held.block.apply_health(healthy) {
                Ok(verdict) => Health::Decided(verdict),
                Err(e) => Health::Refused(HealthRefusal::Block(e)),
            },
            Err(NoBlock::NotTold) => match self.waiting.iter_mut().find(|w| w.is_none()) {
                Some(slot) => {
                    *slot = Some(healthy);
                    Health::Held
                }
                None => Health::Refused(HealthRefusal::HeldFull),
            },
            Err(why) => Health::Refused(HealthRefusal::NoBlock(*why)),
        }
    }

    /// **A restart report from `service-manager`** (RFC-0.51-001 D9/D11c; RFC-0.55-003 round 2, R2-4). It is recorded -- said, nothing more: `bootctl`
    /// decides nothing on it -- or refused, and **the answer says which**: `BOOT_RESTART_RECORDED` or `BOOT_RESTART_REFUSED`, so a restart
    /// that happened and was not recorded is a thing its sender can say. The sender is the kernel's word, never the message's.
    pub fn restart_report(sender_image: u16, words: [usize; 2], out: &mut dyn Write) -> u16 {
        if sender_image != ImageId::SERVICE_MANAGER.0 {
            let _ = writeln!(
                out,
                "bootctl: restart report from a sender other than service-manager: refused"
            );
            return tags::BOOT_RESTART_REFUSED;
        }
        let [image, packed] = words;
        let _ = writeln!(
            out,
            "bootctl: service-manager restarted image {image}: restart {} of budget {} (reported beside the health verdict; it does not change it)",
            packed & 0xFFFF,
            packed >> 16
        );
        tags::BOOT_RESTART_RECORDED
    }

    /// **What happens once the handover is accepted** (RFC-0.55-003 R3, R7): the block, with this boot's try consumed, is written back --
    /// the mirror that is not the newest first, then the newest; **neither**, when the other copy was not understood or not read
    /// (RFC-0.57-005) -- and the verdicts that arrived before it are handed back to be applied. Called by `main` and by the host
    /// test that stands where `main` stands, so that *a try consumed but not persisted* is a thing a test can see.
    pub fn settle(
        &mut self,
        call: &mut dyn FnMut(u16, [usize; 4]) -> Option<(u16, [usize; 4])>,
        out: &mut dyn Write,
    ) -> [Option<bool>; HELD_VERDICTS] {
        self.persist(call, out);
        self.take_waiting()
    }

    /// A health verdict, **decided and written back**: a confirmation reaches the disk, and a rollback -- the failed candidate marked, the
    /// last confirmed slot made active -- reaches it **before the caller resets the machine**, so the next boot decides with it. It is written
    /// after `reboot`, not after the failure alone: a block that says *the active slot failed* and has not yet rolled back is not one a boot can
    /// start from. `NoFallback` changes nothing and writes nothing.
    ///
    /// **Whether to reset is answered here** (D6): [`Decision::RollBack`] only when the rolled-back block is on the disk, which one completed
    /// write is enough to say. When it is not -- the other copy is not to be written, or the disk refused -- the block is **not** rolled back in
    /// memory either: the running slot is still the candidate, and `bootctl` answers about it as such.
    pub fn decide(
        &mut self,
        healthy: bool,
        call: &mut dyn FnMut(u16, [usize; 4]) -> Option<(u16, [usize; 4])>,
        out: &mut dyn Write,
    ) -> Decision {
        let verdict = match self.health(healthy) {
            Health::Held => return Decision::Held,
            Health::Refused(why) => return Decision::Refused(why),
            Health::Decided(verdict) => verdict,
        };
        // The verdict is kept for **every** way a verdict is decided -- confirmed, no fallback, a rollback recorded, a rollback not recorded -- and for no
        // other: a held or a refused one returned above and set nothing.
        match verdict {
            HealthVerdict::Confirmed => {
                self.set_verdict(boot_state::Health::Passed);
                self.persist(call, out);
                Decision::Confirmed
            }
            HealthVerdict::NoFallback => {
                self.set_verdict(boot_state::Health::Failed);
                Decision::NoFallback
            }
            HealthVerdict::MustRollBack => {
                if self.held.is_err() {
                    return Decision::Refused(HealthRefusal::NoBlock(NoBlock::NotTold));
                }
                self.set_verdict(boot_state::Health::Failed);
                let Ok(held) = &mut self.held else {
                    return Decision::Refused(HealthRefusal::NoBlock(NoBlock::NotTold));
                };
                // The block as the verdict left it: the candidate marked failed, still the active slot.
                let running = held.block;
                let _ = held.block.reboot();
                match write_back::persist(&mut held.block, &mut held.copies, call, out) {
                    // At least one mirror holds it: the next boot selects it.
                    Persisted::Both | Persisted::FirstOnly => Decision::RollBack,
                    Persisted::Not(why) => {
                        // Not on the disk: the running slot is still the candidate. A generation once raised stays raised, so a refused
                        // write that lands late is overtaken by the next one, never equalled.
                        let raised = held.block.generation != running.generation;
                        held.block = running;
                        if raised && held.block.raise_generation().is_ok() {
                            held.block.seal();
                        }
                        let _ = writeln!(
                            out,
                            "bootctl: health FAILED; the rollback could not be recorded ({why}), so the machine is not reset and the running slot stays the candidate"
                        );
                        Decision::RollBackNotRecorded(why)
                    }
                }
            }
        }
    }

    /// Write the block back, if there is one: in the order its [`Copies`] give, or not at all when the other copy is not to be written. Says
    /// what reached the disk.
    fn persist(
        &mut self,
        call: &mut dyn FnMut(u16, [usize; 4]) -> Option<(u16, [usize; 4])>,
        out: &mut dyn Write,
    ) -> Option<Persisted> {
        match &mut self.held {
            Ok(held) => Some(write_back::persist(
                &mut held.block,
                &mut held.copies,
                call,
                out,
            )),
            Err(_) => None,
        }
    }

    /// The verdicts that arrived before the block did, in the order they arrived; they are removed. **Call it once the handover is
    /// accepted** and apply each through [`Owner::health`], so a held verdict and a live one take the same path.
    pub fn take_waiting(&mut self) -> [Option<bool>; HELD_VERDICTS] {
        core::mem::replace(&mut self.waiting, [None; HELD_VERDICTS])
    }

    /// The block to decide with. Nothing else gives one.
    pub fn block(&mut self) -> Result<&mut BootControlBlock, NoBlock> {
        match &mut self.held {
            Ok(held) => Ok(&mut held.block),
            Err(why) => Err(*why),
        }
    }

    /// The answer to `BOOT_PROBE_ACTIVE_SLOT_WRITE`: try to set the **active** slot as its own candidate, which the block must refuse (ADR-0009).
    /// The slot probed is the block's own `active()`, never a word a caller sent.
    ///
    /// The reply label says which of four things happened, so a caller can tell *not yet* from *never* from *the thing probed* from *its failure*:
    /// * [`tags::BOOT_ACTIVE_SLOT_WRITE_REJECTED`] -- the block refused with `ActiveSlot`, which is what the probe exists to show;
    /// * [`tags::BOOT_NOT_TOLD_YET`] -- `init` has not yet said what the boot found: ask again;
    /// * [`tags::REFUSED`] -- final: there is no usable block, or the block handed over cannot be booted;
    /// * [`tags::BOOT_ACTIVE_SLOT_WRITE_NOT_REJECTED`] -- there is a block and it did **not** refuse with `ActiveSlot`: the protection failed.
    pub fn probe_active_slot_write(&mut self, out: &mut dyn Write) -> u16 {
        const REQUEST: &str = "candidate-set probe";
        let bcb = match self.block() {
            Ok(bcb) => bcb,
            Err(none) => {
                none.refuse(REQUEST, out);
                return match none {
                    NoBlock::NotTold => tags::BOOT_NOT_TOLD_YET,
                    NoBlock::NoUsableMirror | NoBlock::BootRefused(_) => tags::REFUSED,
                };
            }
        };
        active_slot_probe_answer(
            bcb.active().and_then(|active| bcb.set_candidate(active, 2)),
            out,
        )
    }

    /// **What the boot is running, what `bootctl` decided about this boot's health, and whether the slot is on trial** -- the answer to
    /// `BOOT_PENDING_QUERY` (RFC-0.57-007 D3, Amendment 2 A3). The slot and the trial come from the block as it is *now*; **the verdict comes from
    /// [`Owner`]'s own record of this boot, never from the block's `confirmed` bit**, which is true before any check has run. `Err` when there is no
    /// block to answer from.
    pub fn state(&mut self) -> Result<Reported, NoBlock> {
        let verdict = self.verdict;
        let block = self.block()?;
        let slot = block.active().ok();
        let on_trial = match slot {
            None => false,
            Some(active) => block.slot(active).confirmed != 1,
        };
        Ok(Reported {
            slot: slot.map(|s| match s {
                SlotId::A => Slot::A,
                SlotId::B => Slot::B,
            }),
            // No slot to run is a failure whatever was decided: there is nothing that passed.
            health: if slot.is_none() {
                boot_state::Health::Failed
            } else {
                verdict
            },
            on_trial,
        })
    }

    /// Whether `label` is one of the handover's three tags.
    pub fn is_handover(label: u16) -> bool {
        matches!(
            label,
            tags::BOOT_HANDOVER_BEGIN | tags::BOOT_HANDOVER_CHUNK | tags::BOOT_HANDOVER_COMMIT
        )
    }

    /// One message of the handover, from the task whose kernel-attested image is `sender_image`. Returns the reply tag.
    ///
    /// A message from anyone but `init` is refused **and touches nothing**, so it cannot disturb a handover in progress (the
    /// fault E-160 records of a receiver that keeps one transfer and ignores who sends).
    pub fn handover(
        &mut self,
        sender_image: u16,
        label: u16,
        words: [usize; 4],
        out: &mut dyn Write,
    ) -> u16 {
        if sender_image != ImageId::INIT.0 {
            let _ = writeln!(
                out,
                "bootctl: boot-control handover from a sender other than init: refused"
            );
            return tags::BOOT_HANDOVER_REFUSED;
        }
        if !matches!(self.held, Err(NoBlock::NotTold)) {
            let _ = writeln!(out, "bootctl: a second boot-control handover: refused");
            return tags::BOOT_HANDOVER_REFUSED;
        }
        let [w0, w1, w2, w3] = words;
        let step = match label {
            tags::BOOT_HANDOVER_BEGIN => self.incoming.begin(w0).map(|()| None),
            tags::BOOT_HANDOVER_CHUNK => self.incoming.chunk(w0, w1, w2, w3).map(|()| None),
            tags::BOOT_HANDOVER_COMMIT => self
                .incoming
                .commit()
                .map(|bytes| Some(BootHandover::decode(bytes))),
            _ => return tags::BOOT_HANDOVER_REFUSED,
        };
        match step {
            Ok(None) => tags::BOOT_HANDOVER_ACK,
            Ok(Some(Ok(told))) => {
                self.take(told, out);
                tags::BOOT_HANDOVER_ACCEPTED
            }
            Ok(Some(Err(fault))) => {
                let _ = writeln!(
                    out,
                    "bootctl: boot-control handover not understood ({fault:?}): refused"
                );
                tags::BOOT_HANDOVER_REFUSED
            }
            Err(frame) => {
                self.incoming.reset();
                let _ = writeln!(
                    out,
                    "bootctl: boot-control handover badly framed ({frame:?}): refused"
                );
                tags::BOOT_HANDOVER_REFUSED
            }
        }
    }

    fn take(&mut self, told: BootHandover, out: &mut dyn Write) {
        let (mut block, from, copies) = match told {
            BootHandover::Created(block) => (block, None, Copies::made()),
            BootHandover::Selected {
                mirror,
                block,
                other,
            } => (block, Some(mirror), Copies::read_from(mirror, other)),
            BootHandover::NoUsableMirror => {
                self.held = Err(NoBlock::NoUsableMirror);
                let _ = writeln!(
                    out,
                    "bootctl: init found no usable boot-control block; A/B answers refused"
                );
                return;
            }
        };
        // Every boot is a trial of the active slot: it consumes a try until the health report confirms it.
        let begun = block
            .begin_boot()
            .and_then(|left| block.active().map(|slot| (slot, left)));
        let (slot, left) = match begun {
            Ok(b) => b,
            Err(e) => {
                self.held = Err(NoBlock::BootRefused(e));
                let _ = writeln!(
                    out,
                    "bootctl: the block refused the boot ({e:?}); A/B answers refused"
                );
                return;
            }
        };
        let _ = match from {
            Some(mirror) => write!(
                out,
                "bootctl: deciding with the block init read from mirror {mirror:?}"
            ),
            None => write!(out, "bootctl: deciding with the block init wrote"),
        };
        let _ = writeln!(
            out,
            ": generation {}, slot {slot:?}, tries left {left}",
            block.generation
        );
        self.held = Ok(Held { block, copies });
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_health;
#[cfg(test)]
mod tests_interruptions;
#[cfg(test)]
mod tests_rollback;
#[cfg(test)]
mod tests_write_back;

/// What the active-slot probe answers for what the block said. Apart from [`Owner::probe_active_slot_write`] so that a host test can give it the
/// outcomes a correct block never produces.
fn active_slot_probe_answer(outcome: Result<(), BootError>, out: &mut dyn Write) -> u16 {
    match outcome {
        // The deciding service's own output is this distinct line, not the NEG marker itself -- `neg-test` (the instigator) prints the canonical
        // marker, from its own independent read of the reply (RFC-0.34-004's `semantic-liar` pattern).
        Err(BootError::ActiveSlot) => {
            let _ = writeln!(out, "bootctl: candidate-set into the active slot REFUSED");
            tags::BOOT_ACTIVE_SLOT_WRITE_REJECTED
        }
        _ => {
            let _ = writeln!(
                out,
                "bootctl: active-slot-write probe did not get ActiveSlot"
            );
            tags::BOOT_ACTIVE_SLOT_WRITE_NOT_REJECTED
        }
    }
}
