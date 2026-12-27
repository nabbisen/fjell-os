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
//! the one capability `bootctl` holds on `storaged`, which confines it to the two boot-control sectors.
#![no_std]
#![forbid(unsafe_code)]
#[cfg(test)]
extern crate std;

use core::fmt::Write;
use fjell_abi::service::ImageId;
use fjell_service_api::chunked::Reassembler;
use fjell_service_api::tags;
use fjell_upgrade_format::{
    BootControlBlock, BootError, BootHandover, HANDOVER_BYTES, HealthVerdict,
};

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

/// How many verdicts are held before the handover: `service-manager` sends at most one of each kind and latches both, so two.
const HELD_VERDICTS: usize = 2;

/// The owner's block, or why it has none.
pub struct Owner {
    held: Result<BootControlBlock, NoBlock>,
    incoming: Reassembler<HANDOVER_BYTES>,
    /// Verdicts that arrived before there was a block, in order.
    waiting: [Option<bool>; HELD_VERDICTS],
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
        }
    }

    /// A health verdict (`healthy`: the boot met its target). **With a block, the block decides. Without one *yet*, the verdict is held**
    /// rather than refused: it is applied by [`Owner::take_waiting`]'s caller once the handover has been accepted. Without one for good, it is
    /// refused, and the sender is told so.
    pub fn health(&mut self, healthy: bool) -> Health {
        match &mut self.held {
            Ok(block) => match block.apply_health(healthy) {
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
    pub fn restart_report(sender_image: u16, words: [usize; 2], out: &mut dyn Write) -> usize {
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
    /// mirror A then mirror B -- and the verdicts that arrived before it are handed back to be applied. Called by `main` and by the host
    /// test that stands where `main` stands, so that *a try consumed but not persisted* is a thing a test can see.
    pub fn settle(
        &mut self,
        call: &mut dyn FnMut(usize, [usize; 4]) -> Option<(usize, [usize; 4])>,
        out: &mut dyn Write,
    ) -> [Option<bool>; HELD_VERDICTS] {
        if let Ok(block) = &mut self.held {
            write_back::persist(block, call, out);
        }
        self.take_waiting()
    }

    /// A health verdict, **decided and written back**: a confirmation reaches the disk, and a rollback -- the failed candidate marked, the
    /// last confirmed slot made active -- reaches it **before the caller resets the machine**, so the next boot decides with it. It is
    /// written after `reboot`, not after the failure alone: a block that says *the active slot failed* and has not yet rolled back is not
    /// one a boot can start from. `NoFallback` changes nothing and writes nothing.
    pub fn decide(
        &mut self,
        healthy: bool,
        call: &mut dyn FnMut(usize, [usize; 4]) -> Option<(usize, [usize; 4])>,
        out: &mut dyn Write,
    ) -> Health {
        let health = self.health(healthy);
        if let (Health::Decided(verdict), Ok(block)) = (health, &mut self.held) {
            match verdict {
                HealthVerdict::Confirmed => {
                    write_back::persist(block, call, out);
                }
                HealthVerdict::MustRollBack => {
                    let _ = block.reboot();
                    write_back::persist(block, call, out);
                }
                HealthVerdict::NoFallback => {}
            }
        }
        health
    }

    /// The verdicts that arrived before the block did, in the order they arrived; they are removed. **Call it once the handover is
    /// accepted** and apply each through [`Owner::health`], so a held verdict and a live one take the same path.
    pub fn take_waiting(&mut self) -> [Option<bool>; HELD_VERDICTS] {
        core::mem::replace(&mut self.waiting, [None; HELD_VERDICTS])
    }

    /// The block to decide with. Nothing else gives one.
    pub fn block(&mut self) -> Result<&mut BootControlBlock, NoBlock> {
        match &mut self.held {
            Ok(block) => Ok(block),
            Err(why) => Err(*why),
        }
    }

    /// Whether `label` is one of the handover's three tags.
    pub fn is_handover(label: usize) -> bool {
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
        label: usize,
        words: [usize; 4],
        out: &mut dyn Write,
    ) -> usize {
        if sender_image != ImageId::INIT.0 {
            let _ = writeln!(
                out,
                "bootctl: boot-control handover from a sender other than init: refused"
            );
            return tags::BOOT_HANDOVER_REFUSED;
        }
        if self.held != Err(NoBlock::NotTold) {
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
        let (mut block, from) = match told {
            BootHandover::Created(block) => (block, None),
            BootHandover::Selected { mirror, block, .. } => (block, Some(mirror)),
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
        self.held = Ok(block);
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_health;
#[cfg(test)]
mod tests_interruptions;
#[cfg(test)]
mod tests_write_back;
