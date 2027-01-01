//! `BundleBuilder` — collects records, enforces the allow-list, computes the
//! canonical SHA-256 bundle digest (RFC v0.4-005 §6.4).

use fjell_canon::BufSink;
use fjell_measure_format::Digest32;
use fjell_trust_provider::ids::TrustProviderId;

use crate::bundle::{
    DiagAuditEvent, DiagIntent, DiagnosticBundle, MAX_AUDIT_EVENTS, MAX_SEMANTIC_INTENTS,
    MeasurementReport,
};
use crate::events::is_audit_event_allowed;
use crate::intents::is_intent_allowed;

/// Errors from `BundleBuilder` operations.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum BuilderError {
    /// The event kind_tag is not on the allow-list (silently dropped).
    NotAllowed = 0x01,
    /// The audit events buffer is full (MAX_AUDIT_EVENTS reached).
    AuditFull = 0x02,
    /// The semantic intents buffer is full (MAX_SEMANTIC_INTENTS reached).
    IntentFull = 0x03,
}

/// Incrementally builds a `DiagnosticBundle`.
///
/// Call `add_audit_event` / `add_intent` to accumulate records, then
/// `finalise` to compute the digest and obtain the sealed bundle.
pub struct BundleBuilder {
    bundle: DiagnosticBundle,
}

impl BundleBuilder {
    /// Construct a new builder seeded with metadata.
    ///
    /// RFC-0.36-001 (closes E-079's third instance, E-079): `keyring_anchor_epoch`
    /// is **not** a parameter here, on purpose. Nothing in this crate or
    /// `fjell-diagnosticsd` has ever obtained it -- `diagnosticsd` has no
    /// `fjell-keyring` dependency at all -- so a constructor that accepted it would
    /// only ever be handed a literal standing in for state that should vary, which is
    /// the exact defect this line closes. It stays at `DiagnosticBundle::zeroed()`'s
    /// defaults (`0`, flagged unavailable) until a future line gives this service a
    /// real path to it, at which point that line adds the parameter back alongside
    /// the capability to fill it honestly. The measurement section keeps a parameter
    /// because `query_measurement_head` has a real, sometimes-succeeding path (closes
    /// E-076). RFC-0.39-002: it is `Option<MeasurementReport>` -- the head, its
    /// availability and the chain's composition as one value -- not a head and a
    /// separate boolean the caller could contradict.
    ///
    /// RFC-0.44-001 R4: `last_attestation` **is** a parameter now, because it now has
    /// a path: `diagnosticsd` asks `attestd` (`LATEST_DIGEST`). It is
    /// `Option<Digest32>` on the same reasoning as the measurement section -- the
    /// digest and its availability arrive as ONE value, so there is no way to pass a
    /// digest with "unavailable", or "available" with no digest. `None` -- `attestd`
    /// said `NO_RECORD`, or did not answer, or answered something that is not a
    /// digest -- leaves the flag `false`. **`Some` of an all-zero digest is treated as
    /// `None`** (E-076's failure *was* a zero digest that looked like data; a real
    /// SHA-256 is never that, so a zero here is a failure someone forgot to turn into
    /// `None`, and failing closed costs nothing).
    ///
    /// **Available is not attested.** See [`DiagnosticBundle::last_attestation_available`].
    pub fn new(
        bundle_id: [u8; 8],
        created_tick: u64,
        provider_id: TrustProviderId,
        measurement: Option<MeasurementReport>,
        last_attestation: Option<Digest32>,
    ) -> Self {
        let mut b = DiagnosticBundle::zeroed();
        b.bundle_id = bundle_id;
        b.created_tick = created_tick;
        b.provider_id = provider_id;
        // RFC-0.39-002: the head, its availability and the chain's composition
        // arrive as ONE value. `None` leaves all of them at `zeroed()`'s
        // unavailable defaults; there is no way to pass a head with "unavailable",
        // or a count with no head.
        if let Some(m) = measurement {
            b.measurement_head_available = true;
            b.measurement_head = m.head();
            b.measurement_event_count = m.event_count();
            b.measurement_events_kernel_digested = m.kernel_digested();
        }
        // RFC-0.44-001 R4: the same discipline, and a zero digest is not a digest.
        if let Some(d) = last_attestation {
            if d.0 != [0u8; 32] {
                b.last_attestation_available = true;
                b.last_attestation = d;
            }
        }
        Self { bundle: b }
    }

    /// Add a raw audit event, enforcing the allow-list.
    ///
    /// Returns `Err(NotAllowed)` if the `kind_tag` is not on the allow-list;
    /// returns `Err(AuditFull)` if the buffer is full.
    /// The event is silently dropped on `NotAllowed` — callers should ignore
    /// this variant in production.
    pub fn add_audit_event(
        &mut self,
        seq: u32,
        kind_tag: u16,
        code: u16,
        at_tick: u64,
    ) -> Result<(), BuilderError> {
        if !is_audit_event_allowed(kind_tag) {
            return Err(BuilderError::NotAllowed);
        }
        let idx = self.bundle.audit_event_count as usize;
        if idx >= MAX_AUDIT_EVENTS {
            return Err(BuilderError::AuditFull);
        }
        self.bundle.audit_events[idx] = DiagAuditEvent {
            seq,
            kind_tag,
            code,
            at_tick,
        };
        self.bundle.audit_event_count += 1;
        Ok(())
    }

    /// Add a raw semantic intent, enforcing the allow-list.
    pub fn add_intent(
        &mut self,
        seq: u32,
        intent_tag: u16,
        code: u16,
        at_tick: u64,
    ) -> Result<(), BuilderError> {
        if !is_intent_allowed(intent_tag) {
            return Err(BuilderError::NotAllowed);
        }
        let idx = self.bundle.semantic_intent_count as usize;
        if idx >= MAX_SEMANTIC_INTENTS {
            return Err(BuilderError::IntentFull);
        }
        self.bundle.semantic_intents[idx] = DiagIntent {
            seq,
            intent_tag,
            code,
            at_tick,
        };
        self.bundle.semantic_intent_count += 1;
        Ok(())
    }

    /// Finalise the bundle: compute the canonical SHA-256 digest and return
    /// the sealed `DiagnosticBundle`.
    ///
    /// The digest covers (§6.4; RFC-0.36-001 closes E-080, which found
    /// `provider_id` and `keyring_anchor_epoch` missing from this list despite
    /// being part of the specification's own formula):
    /// ```text
    /// SHA256("FJELL-DIAG-V1" || schema u16 LE || bundle_id 8 B ||
    ///        created_tick u64 LE ||
    ///        provider_id u32 LE ||
    ///        keyring_anchor_epoch_available u8 || keyring_anchor_epoch u32 LE ||
    ///        measurement_head_available u8 || measurement_head 32 B || measurement_event_count u32 LE || measurement_events_kernel_digested u32 LE ||
    ///        last_attestation_available u8 || last_attestation 32 B ||
    ///        audit_available u8 ||
    ///        audit_event_count u8 ||
    ///        [per-event: seq u32 LE || kind_tag u16 LE || code u16 LE || tick u64 LE] ||
    ///        semantic_intent_count u8 ||
    ///        [per-intent: seq u32 LE || intent_tag u16 LE || code u16 LE || tick u64 LE])
    /// ```
    /// Each `_available` flag's own field is zeroed in this stream whenever
    /// that flag is `0` — `write_canonical` enforces this on write, not left to
    /// whatever the struct happens to hold (RFC-0.36-001 R3).
    pub fn finalise(mut self) -> DiagnosticBundle {
        self.bundle.bundle_digest = self.compute_digest();
        self.bundle
    }

    fn compute_digest(&self) -> Digest32 {
        // Maximum size: 13 (prefix) + 2 + 8 + 8 + 4 + 1 + 4 + 1 + 32 + 4 + 4 + 1 +
        // 32 + 1 + 1 + 64*16 + 1 + 32*16 = 1653 bytes (RFC-0.39-002 added the two
        // u32 counts after the measurement head; it was 1645).
        let mut sink = BufSink::<1700>::new();
        self.bundle.write_canonical(&mut sink);
        Digest32::of(sink.bytes())
    }

    /// Number of audit events accumulated so far.
    pub fn audit_count(&self) -> u8 {
        self.bundle.audit_event_count
    }
    /// Number of semantic intents accumulated so far.
    pub fn intent_count(&self) -> u8 {
        self.bundle.semantic_intent_count
    }
}
