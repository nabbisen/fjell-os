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
use fjell_upgrade_format::{BootControlBlock, BootError, BootHandover, HANDOVER_BYTES};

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

/// The owner's block, or why it has none.
pub struct Owner {
    held: Result<BootControlBlock, NoBlock>,
    incoming: Reassembler<HANDOVER_BYTES>,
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
        }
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
            BootHandover::Selected { mirror, block } => (block, Some(mirror)),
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
mod tests_write_back;
