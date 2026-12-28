//! **What `init` tells a person about how the boot went** -- the one state *Boot status* and the event that follows it (RFC-0.57-007 D3, A1).
//!
//! Every word here is decided from something that was **checked**: the store's verdict is the recovery policy's own
//! ([`store_boot::Outcome`]); the slot and **this boot's health verdict** are `bootctl`'s answer to a question (`BOOT_PENDING_QUERY`), asked of it and not
//! read back from the block `init` handed over, which `bootctl` changes afterwards. The verdict is *not decided*, *passed* or *failed*; it is **not** the
//! slot's `confirmed` bit, which is true from a new block's birth (RFC-0.57-007 Amendment 2 A3). Where nothing was asked or nothing answered, the words say so.
//!
//! **Lower case, on purpose:** `unreadable`, `degraded`, `failed`. In braille each capital takes its own sign, so `UNREADABLE` is twenty cells for ten
//! letters; the status word, which comes first, carries the urgency.
//!
//! The text is built here, not in `main.rs`, so a host test can read **every** case a person could be shown, and can hold that a degraded store and
//! a healthy one are not said in the same words (D6).
//!
//! **What this does not say, on purpose:** that the software was verified. It was not. Every text carries [`DOES_NOT_VERIFY`].

use crate::store_boot::Outcome;
use core::fmt::Write;
use fjell_semantic_format::{
    EventKind, EventNode, EventResult, FactValue, FixedVec, Importance, Severity, StateFact,
    StateKind, StateNode, Status, TextToken,
};
use fjell_service_api::boot_state::{Health, Reported, Slot};
use fjell_store_format::recovery::Verdict;

/// The sentence every *Boot status* carries. It is the whole of what the node says about verification.
pub const DOES_NOT_VERIFY: &str = "This node does not verify the software it runs.";

/// What the boot did to the store, as a person is told it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Store {
    /// Nothing recoverable was there; a store was formatted.
    Formatted,
    /// A store was there and healthy.
    Healthy,
    /// A store was there; an unfinished write at its end was ignored.
    Recovered,
    /// A store was there, damaged in a way recovery worked around. Nothing of it was written.
    Degraded,
    /// Unreadable; nothing was written and the boot halted.
    Refused,
    /// Formatting started and a write failed.
    WriteFailed,
}

impl Store {
    /// What the store boot decided, as this module words it. Every outcome has words, and a new one must get them before it can be shown, which the
    /// exhaustive `match` forces.
    pub fn from_outcome(o: &Outcome) -> Store {
        match o {
            Outcome::Formatted => Store::Formatted,
            Outcome::Kept(Verdict::Healthy) => Store::Healthy,
            Outcome::Kept(Verdict::Recovered) => Store::Recovered,
            Outcome::Kept(Verdict::Degraded) => Store::Degraded,
            // `Kept` holds the verdict of a store that was kept; these two cannot be kept, and if one ever is, the honest word is the cautious one.
            Outcome::Kept(Verdict::NothingToKeep) | Outcome::Kept(Verdict::Unrecoverable) => {
                Store::Degraded
            }
            Outcome::Refused => Store::Refused,
            Outcome::WriteFailed => Store::WriteFailed,
        }
    }

    fn phrase(self) -> &'static str {
        match self {
            Store::Formatted => "Store: new, just formatted.",
            Store::Healthy => "Store: healthy.",
            Store::Recovered => "Store: recovered, partial write ignored.",
            Store::Degraded => "Store: degraded, kept as found.",
            Store::Refused => "Store: unreadable, not formatted, boot halted.",
            Store::WriteFailed => "Store: write failed, boot stopped.",
        }
    }

    fn fact(self) -> &'static str {
        match self {
            Store::Formatted => "formatted",
            Store::Healthy => "healthy",
            Store::Recovered => "recovered",
            Store::Degraded => "degraded",
            Store::Refused => "unreadable",
            Store::WriteFailed => "write failed",
        }
    }

    /// A one-byte form, for a place that must remember it (`init` keeps it across the boot).
    pub const fn code(self) -> u8 {
        match self {
            Store::Formatted => 1,
            Store::Healthy => 2,
            Store::Recovered => 3,
            Store::Degraded => 4,
            Store::Refused => 5,
            Store::WriteFailed => 6,
        }
    }

    pub const fn from_code(c: u8) -> Option<Store> {
        Some(match c {
            1 => Store::Formatted,
            2 => Store::Healthy,
            3 => Store::Recovered,
            4 => Store::Degraded,
            5 => Store::Refused,
            6 => Store::WriteFailed,
            _ => return None,
        })
    }
}

/// Why `init` stopped, when it stopped after the presentations were running. One reason per way out; each is a sentence fragment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// A write to the store failed while it was being formatted.
    StoreWrite,
    /// The boot-control region could not be written or read.
    BootControlIo,
    /// A service the boot needs could not be started.
    ServiceNotStarted,
    /// The kernel handed over no usable boot information.
    BootInfoMissing,
    /// A measurement of the boot could not be recorded or read back.
    MeasurementNotRecorded,
}

impl Reason {
    pub const ALL: [Reason; 5] = [
        Reason::StoreWrite,
        Reason::BootControlIo,
        Reason::ServiceNotStarted,
        Reason::BootInfoMissing,
        Reason::MeasurementNotRecorded,
    ];

    fn phrase(self) -> &'static str {
        match self {
            Reason::StoreWrite => "Boot stopped: store write failed.",
            Reason::BootControlIo => "Boot stopped: boot-control failed.",
            Reason::ServiceNotStarted => "Boot stopped: service did not start.",
            Reason::BootInfoMissing => "Boot stopped: no boot information.",
            Reason::MeasurementNotRecorded => "Boot stopped: measurement failed.",
        }
    }

    fn fact(self) -> &'static str {
        match self {
            Reason::StoreWrite => "store write failed",
            Reason::BootControlIo => "boot-control failed",
            Reason::ServiceNotStarted => "service not started",
            Reason::BootInfoMissing => "no boot information",
            Reason::MeasurementNotRecorded => "measurement not recorded",
        }
    }
}

/// What is known of the slot, and how it came to be known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boot {
    /// `bootctl` was not asked: the boot halted or stopped first.
    NotAsked,
    /// `bootctl` was asked and gave no state: it has no block, refused, or the call failed.
    NoAnswer,
    /// `bootctl` answered.
    Answered(Reported),
    /// `init` stopped, for this reason.
    Stopped(Reason),
}

fn slot_name(s: Option<Slot>) -> &'static str {
    match s {
        Some(Slot::A) => "A",
        Some(Slot::B) => "B",
        None => "none",
    }
}

fn health_fact(h: Health) -> &'static str {
    match h {
        Health::NotDecided => "not decided yet",
        Health::Passed => "passed",
        Health::Failed => "failed",
    }
}

/// How much the summary may hold: [`TextToken`] keeps 128 bytes and cuts the rest, so every case is held under it by a test.
pub const SUMMARY_MAX: usize = 128;

struct Buf {
    bytes: [u8; SUMMARY_MAX],
    len: usize,
}

impl Write for Buf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        if end > SUMMARY_MAX {
            return Err(core::fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// The summary a person is told, in the order that matters: a refused store, then the slot (or why the boot stopped), then the sentence that nothing was
/// verified. `None` only if a case would not fit in [`SUMMARY_MAX`], which a test rules out for every case.
pub fn summary(store: Option<Store>, boot: Boot, out: &mut [u8; SUMMARY_MAX]) -> Option<usize> {
    let mut b = Buf {
        bytes: [0; SUMMARY_MAX],
        len: 0,
    };
    let mut ok = true;
    let mut put = |s: &str| {
        if b.len != 0 {
            ok &= b.write_char(' ').is_ok();
        }
        ok &= b.write_str(s).is_ok();
    };
    if let Some(s) = store {
        put(s.phrase());
    }
    // A store that was refused, or that failed to write, already says the boot stopped there: nothing was asked after it, and a slot is not named.
    let ended_at_the_store = matches!(store, Some(Store::Refused | Store::WriteFailed));
    match boot {
        _ if ended_at_the_store => {}
        Boot::NotAsked => put("Slot unknown: not asked."),
        Boot::NoAnswer => put("Slot unknown: bootctl gave no answer."),
        Boot::Stopped(r) => put(r.phrase()),
        Boot::Answered(r) => match (r.slot, r.health) {
            (Some(Slot::A), Health::NotDecided) => put("Slot A in use, health not decided yet."),
            (Some(Slot::A), Health::Passed) => put("Slot A in use, health passed."),
            (Some(Slot::A), Health::Failed) => put("Slot A in use, health failed."),
            (Some(Slot::B), Health::NotDecided) => put("Slot B in use, health not decided yet."),
            (Some(Slot::B), Health::Passed) => put("Slot B in use, health passed."),
            (Some(Slot::B), Health::Failed) => put("Slot B in use, health failed."),
            (None, _) => put("No slot in use, health failed."),
        },
    }
    put(DOES_NOT_VERIFY);
    if !ok {
        return None;
    }
    out[..b.len].copy_from_slice(&b.bytes[..b.len]);
    Some(b.len)
}

/// **The status.** *Ok* only when everything checked is good: a store that is sound, and a health check of this boot that `bootctl` decided passed. What is undecided is *Unknown*,
/// what could not be asked is a *Warning*, and nothing here is *Ok* on account of something that was not checked.
pub fn status(store: Option<Store>, boot: Boot) -> Status {
    match (store, boot) {
        (Some(Store::Refused | Store::WriteFailed), _) | (_, Boot::Stopped(_)) => Status::Failed,
        (_, Boot::Answered(r)) if r.health == Health::Failed || r.slot.is_none() => Status::Failed,
        (Some(Store::Degraded), _) => Status::Degraded,
        // A store that was not read, or a slot that was not asked after, is not a boot that was checked.
        (None, _) | (_, Boot::NoAnswer | Boot::NotAsked) => Status::Warning,
        (_, Boot::Answered(r)) if r.health == Health::NotDecided => Status::Unknown,
        (_, Boot::Answered(_)) => Status::Ok,
    }
}

fn fact(key: &str, v: &str) -> StateFact {
    StateFact {
        key: TextToken::new(key),
        value: FactValue::Text(TextToken::new(v)),
        importance: Importance::Normal,
    }
}

/// The *Boot status* state. `store` is `None` only for a stop before the store was read.
pub fn node(store: Option<Store>, boot: Boot) -> StateNode {
    let mut text = [0u8; SUMMARY_MAX];
    let len = summary(store, boot, &mut text).unwrap_or(0);
    // A summary that did not fit is never cut mid-sentence and shown: it is replaced by the one sentence that is always true.
    let said = core::str::from_utf8(&text[..len]).unwrap_or("");
    let mut n = StateNode {
        kind: StateKind::SystemOverview,
        title: TextToken::new("Boot status"),
        summary: TextToken::new(if said.is_empty() {
            DOES_NOT_VERIFY
        } else {
            said
        }),
        status: status(store, boot),
        facts: FixedVec::new(),
    };
    if let Some(s) = store {
        let _ = n.facts.push(fact("boot.store", s.fact()));
    }
    match boot {
        Boot::NotAsked => {
            let _ = n.facts.push(fact("boot.slot", "not asked"));
        }
        Boot::NoAnswer => {
            let _ = n.facts.push(fact("boot.slot", "unknown"));
        }
        Boot::Stopped(r) => {
            let _ = n.facts.push(fact("boot.stopped", r.fact()));
        }
        Boot::Answered(r) => {
            let _ = n.facts.push(fact("boot.slot", slot_name(r.slot)));
            let _ = n
                .facts
                .push(fact("boot.slot_health", health_fact(r.health)));
            let _ = n.facts.push(StateFact {
                key: TextToken::new("boot.slot_on_trial"),
                value: FactValue::Bool(r.on_trial),
                importance: Importance::Normal,
            });
        }
    }
    let _ = n.facts.push(StateFact {
        key: TextToken::new("boot.software_verified"),
        value: FactValue::Bool(false),
        importance: Importance::High,
    });
    n
}

/// The event that follows, if **the verdict** `bootctl` gives now differs from what was published: the health decision came after the display said
/// *not decided yet* (D3, A4). `None` when the verdict is the one already shown, or when `bootctl` has no answer to give. The caller publishes *Boot status*
/// again after it, so the last state shown is the current one.
pub fn decided(before: Boot, now: Boot) -> Option<EventNode> {
    let Boot::Answered(r) = now else { return None };
    if let Boot::Answered(b) = before {
        if b.health == r.health {
            return None;
        }
    }
    let slot = slot_name(r.slot);
    let mut buf = [0u8; SUMMARY_MAX];
    let mut b = Buf {
        bytes: [0; SUMMARY_MAX],
        len: 0,
    };
    let (severity, result) = match r.health {
        Health::Passed => {
            let _ = write!(b, "bootctl decided slot {slot} passed its health check.");
            (Severity::Important, EventResult::Ok)
        }
        Health::Failed => {
            let _ = write!(b, "bootctl decided slot {slot} failed its health check.");
            (Severity::Critical, EventResult::Failed)
        }
        Health::NotDecided => {
            let _ = write!(b, "bootctl has not decided slot {slot} yet.");
            (Severity::Normal, EventResult::Ok)
        }
    };
    buf[..b.len].copy_from_slice(&b.bytes[..b.len]);
    let said = core::str::from_utf8(&buf[..b.len]).unwrap_or("");
    Some(EventNode {
        // The boot's health check is an action that completed or failed. The wire format is frozen (`wire-v1.frozen`): no kind was added for it.
        kind: if r.health == Health::Failed {
            EventKind::ActionFailed
        } else {
            EventKind::ActionCompleted
        },
        title: TextToken::new("Boot health decided"),
        description: TextToken::new(said),
        severity,
        result,
        subject: None,
        related_audit_seq: None,
    })
}

/// The title of the last event of a completed boot.
pub const REPORT_COMPLETE_TITLE: &str = "Boot report complete";
/// What it says: the display's account ends with the boot, and a later failure is the console's to show (RFC-0.57-007 Amendment 2 A4; a service that stays to
/// show one is a separate RFC).
pub const REPORT_COMPLETE_SAYS: &str =
    "A failure after this point is not shown here. The serial console has it.";

/// **The last event of every completed boot** (A4). `init` exits after it, and nothing tells the display about a failure after that; the event says so, so a
/// reader of the display is not left to assume otherwise.
pub fn report_complete() -> EventNode {
    EventNode {
        kind: EventKind::ActionCompleted,
        title: TextToken::new(REPORT_COMPLETE_TITLE),
        description: TextToken::new(REPORT_COMPLETE_SAYS),
        severity: Severity::Normal,
        result: EventResult::Ok,
        subject: None,
        related_audit_seq: None,
    }
}

#[cfg(test)]
mod tests;
