//! attestd — Local attestation service for Fjell OS.
//!
//! Produces `AttestationRecordV2` when the trust-provider registry is in Enforcing phase (RFC v0.3-004). **When it is not, `GENERATE`
//! answers `ERR` and there is no latest record**: there is no fallback that signs a record of literals (RFC-0.57-002 Amendment 5, E-193;
//! the version 1 path that did is removed).
//!
//! **The record says what this service read, and nothing else:** the provider's own answer, how many records it has built this boot, and
//! the chain as `measuredd` reports it. Every other claim is absent, and the summary printed for each record says so (`print_record_summary`).
//!
//! RFC-0.44-001: serves three requests and nothing else -- `GENERATE`, `VERIFY_LATEST`
//! and `LATEST_DIGEST` (the 32-byte digest of the last verified record, or `NO_RECORD`).
//! Its `EXPORT` is gone: it replied `EXPORT_DONE` having sent nothing (E-120), and the
//! one consumer there is -- `diagnosticsd`'s bundle -- wants the digest, not the record.
#![no_std]
#![no_main]
mod rt;

use fjell_attestation_format::v2::{
    AttestationRecordV2, SignedAttestationRecordV2, SignedByDescriptor,
};
use fjell_attestation_format::{AttestationRecordId, MeasurementClaims};
use fjell_cap::CapHandle;
use fjell_measure_format::Digest32;
use fjell_service_api::attestd as proto;
use fjell_syscall::{sys_debug_writeln, sys_exit};

use fjell_trust_provider::descriptor::TrustProviderDescriptor;
use fjell_trust_provider::development::DevelopmentTrustProvider;
use fjell_trust_provider::ids::TrustProviderId;
#[allow(unused_imports)] // v0.7: hardware attestation material
use fjell_trust_provider::material::AttestationDigest;
use fjell_trust_provider::profile::{
    TrustProfile, TrustProviderCapabilities, TrustProviderKind, TrustProviderState,
};
use fjell_trust_provider::provider::HardwareTrustProvider;
use fjell_trust_provider::registry::{ProviderRegistry, RegistryPhase};

use fjell_keyring::KeyPurpose;
use fjell_keyring::algorithm::SignatureAlgorithm;
use fjell_keyring::anchor::{AuthorityClass, TrustAnchor};
use fjell_keyring::epoch::KeyEpoch;
use fjell_keyring::keyring::Keyring;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_debug_writeln("attestd: panic");
    sys_exit(1);
}

// ── IPC helpers ─────────────────────────────────────────────────────────────

const EP_SLOT: u32 = 0;

/// RFC-0.40-001 R4: a `CALL` capability to `measuredd`'s endpoint, so the record's
/// measurement section can be the chain's real head. `CALL` and nothing else.
/// Reading the head needs only the endpoint, but this service must not be able to
/// WRITE the chain: that is refused by `measuredd` (`ATTESTD` is not a source it
/// maps, RFC-0.40-001 R5), not by this capability, which cannot tell a read from
/// an append -- so the two changes land together.
const CAP_MEASUREDD_EP: CapHandle = CapHandle(4);

fn send_ready() {
    // RFC-0.28-001: previously sent `proto::READY` to this service's own
    // endpoint (`EP_SLOT`), which only `init`'s direct `wait_service_ready`
    // ever received. `init` no longer holds a receive capability there
    // (narrowed to `CALL`); readiness now goes through the generic
    // `tags::SERVICE_READY` protocol to service-manager's dedicated
    // endpoint, which relays it on to `init`.
    // RFC-0.28-002: was a hand-rolled asm block; now the audited wrapper.
    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
}

fn reply(tag: u16) {
    // RFC-0.28-002: was a hand-rolled asm block; now the audited wrapper.
    let _ = fjell_syscall::sys_ipc_reply(tag);
}

/// Reply carrying a whole digest: four words, little-endian, in the order
/// `measuredd::{digest_to_words, words_to_digest}` define for every reader and writer.
fn reply_digest(tag: u16, d: &Digest32) {
    let _ = fjell_syscall::sys_ipc_reply4(tag, fjell_service_api::measuredd::digest_to_words(&d.0));
}

// ── Trust-provider / keyring init ────────────────────────────────────────────

const ATTESTD_PROVIDER_ID: TrustProviderId = TrustProviderId::new(0x01);
const DEV_ANCHOR_KEY: [u8; 32] = [0u8; 32];

fn dev_descriptor() -> TrustProviderDescriptor {
    TrustProviderDescriptor::new(
        ATTESTD_PROVIDER_ID,
        TrustProviderKind::Development,
        TrustProfile::FjellLocalV1,
        TrustProviderCapabilities::DEVELOPMENT_BASELINE,
        TrustProviderState::Active,
        1,
        *b"attestd\0",
    )
}

fn init_keyring() -> Keyring {
    let mut keyring = Keyring::new();
    if let Some(anchor) = TrustAnchor::new(
        KeyPurpose::AttestationSigning,
        SignatureAlgorithm::DevDigest32,
        AuthorityClass::Genesis,
        KeyEpoch::ONE,
        &DEV_ANCHOR_KEY,
    ) {
        let _ = keyring.install(anchor);
    }
    keyring
}

// ── Record generation ─────────────────────────────────────────────────────────

/// The record id: `AT` and the record's number in this boot.
fn make_record_id(seq: u32) -> AttestationRecordId {
    let mut id = [b'0'; 8];
    id[0] = b'A';
    id[1] = b'T';
    let mut n = seq;
    let mut i = 7usize;
    while n > 0 && i >= 2 {
        id[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if i > 2 {
            i -= 1;
        } else {
            break;
        }
    }
    AttestationRecordId(id)
}

/// Print `n` in decimal (no allocation).
fn print_dec(mut n: u64) {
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
        fjell_syscall::sys_debug_write(s);
    }
}

/// RFC-0.40-001 R6: say what the record being signed CLAIMS, read out of the record
/// itself with the same accessors the encoder uses, so a tier can compare it with
/// what is true. (Nothing outside this service could read the record before:
/// `GENERATE` returns only a digest and there is no `EXPORT`.)
///
/// **Every availability byte the record carries is printed**, derived from the same `Option` the encoder derives it from (RFC-0.57-002
/// Amendment 5): a `0` is a value the record does not claim, and a line that left one out would be a claim nobody could read.
fn print_record_summary(record: &AttestationRecordV2) {
    let kv = |name: &str, present: bool| {
        fjell_syscall::sys_debug_write(" ");
        fjell_syscall::sys_debug_write(name);
        fjell_syscall::sys_debug_write("=");
        print_dec(present as u64);
    };
    fjell_syscall::sys_debug_write("attestd: record verified_flags=");
    print_dec(record.verified_flags() as u64);
    sys_debug_writeln("");
    fjell_syscall::sys_debug_write("attestd: record availability");
    kv("kernel_digest", record.boot.kernel_digest.is_some());
    kv("release_digest", record.verification.release.is_some());
    kv("rootfs_digest", record.verification.rootfs.is_some());
    kv("policy_digest", record.verification.policy.is_some());
    kv("snapshot_digest", record.snapshot.digest.is_some());
    kv("measurement", record.measurement.is_some());
    sys_debug_writeln("");
    // RFC-0.41-003 R1 (E-101): the placeholders, each behind its own disclosure. A `0` here means the value in the record is NOT a reading --
    // it is written as zero.
    fjell_syscall::sys_debug_write("attestd: record availability");
    kv("keyring_epochs", record.keyring.epochs.is_some());
    kv("snapshot_id_and_reason", record.snapshot.identity.is_some());
    kv("health", record.health.is_some());
    kv(
        "last_advance_source",
        record.rollback.last_advance_source.is_some(),
    );
    kv("freshness_key_epoch", record.freshness.key_epoch.is_some());
    sys_debug_writeln("");
    // RFC-0.57-002 Amendment 5 (E-193): the seven that were signed as facts with no byte beside them.
    fjell_syscall::sys_debug_write("attestd: record availability");
    kv("created_tick", record.created_tick.is_some());
    kv(
        "keyring_snapshot_digest",
        record.keyring.snapshot_digest.is_some(),
    );
    kv("boot_slot", record.boot.selected_slot.is_some());
    kv("boot_id", record.boot.boot_id.is_some());
    kv("rollback_floor", record.rollback.floor.is_some());
    kv("freshness_status", record.freshness.status.is_some());
    kv("freshness_nonce", record.freshness.nonce.is_some());
    sys_debug_writeln("");
    let m = record.measurement_written();
    fjell_syscall::sys_debug_write("attestd: record measurement head_seq=");
    print_dec(m.head_seq);
    fjell_syscall::sys_debug_write(" included=");
    print_dec(m.included_from_seq);
    fjell_syscall::sys_debug_write("..");
    print_dec(m.included_to_seq);
    sys_debug_writeln("");
    let mut hex = [0u8; 64];
    fjell_syscall::sys_debug_write("attestd: record measurement chain_digest sha256:");
    sys_debug_writeln(m.chain_digest.to_hex(&mut hex));
    fjell_syscall::sys_debug_write("attestd: record rollback counter_supported=");
    print_dec(record.rollback.trust_provider_counter.is_some() as u64);
    fjell_syscall::sys_debug_write(" counter_value=");
    print_dec(record.rollback.trust_provider_counter.unwrap_or(0));
    sys_debug_writeln("");
}

/// The chain as `measuredd` reports it, as the record's measurement section --
/// or `None` if it cannot be read. **`None` makes the section unavailable**; there
/// is no fallback to a stale or literal head (that would be E-094 with extra steps).
fn read_measurement() -> Option<MeasurementClaims> {
    let r = fjell_service_api::measuredd::read_chain(CAP_MEASUREDD_EP.0)?;
    // An empty chain has no head to attest, and `1..0` is not a range.
    if r.events == 0 {
        return None;
    }
    Some(MeasurementClaims {
        head_seq: r.events,
        chain_digest: Digest32(r.head),
        included_from_seq: 1,
        included_to_seq: r.events,
    })
}

/// Sign a v2 record when the registry is in Enforcing phase.
///
/// RFC-0.40-001: this used to take `_meas_seq: u64`, commented "forwarded to
/// measurement chain header" and never read. It takes the chain reading instead --
/// the real head, or `None` for "could not be read" -- because a sequence number a
/// caller passes in is a claim, and this service now reads the chain itself.
///
/// The digest of a record that was signed and verified, **or nothing**: with no attestation key in the keyring there is no epoch to name, and no
/// record is signed.
fn sign_v2(
    provider: &DevelopmentTrustProvider,
    keyring: &Keyring,
    seq: u32,
    generation: u32,
    measurement: Option<MeasurementClaims>,
) -> Option<Digest32> {
    let epoch = keyring
        .anchors_for(KeyPurpose::AttestationSigning)
        .next()?
        .epoch
        .raw();
    // F1 (fix-forward 0.40): the record's `trust_provider_counter_*` pair says whether
    // THIS call succeeded and what it returned, so it is made here, once per record
    // -- never cached, because the counter advances. `Err` is not `0` with the flag
    // still true: it is "unsupported", and `local()` writes flag 0 and value 0.
    let provider_counter = provider.read_anti_rollback_counter().ok();
    let record = AttestationRecordV2::local(
        make_record_id(seq),
        ATTESTD_PROVIDER_ID,
        provider_counter,
        generation,
        measurement,
    );
    print_record_summary(&record);

    let signed_by = SignedByDescriptor {
        provider_id: ATTESTD_PROVIDER_ID,
        provider_generation: 1,
        keyring_anchor_epoch: epoch,
        algorithm: SignatureAlgorithm::DevDigest32 as u8,
    };

    let signed = SignedAttestationRecordV2::sign(record, provider, signed_by).ok()?;
    signed.verify(provider).then_some(signed.record_digest)
}

// ── Entry point ──────────────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    let provider = DevelopmentTrustProvider::with_default_key(ATTESTD_PROVIDER_ID, 1);
    let mut registry = ProviderRegistry::new();
    let _ = registry.register(dev_descriptor());
    registry.enter_enforcing();
    let keyring = init_keyring();

    // ADR-0.57-002: the key is published in this project's source, so a record signed with it shows that it was not damaged, not who made it.
    sys_debug_writeln(
        "attestd: signs with a development key that is public (a record's signature shows it was not damaged, not who made it)",
    );
    send_ready();
    sys_debug_writeln("attestd ready");

    let mut record_seq: u32 = 0;
    let mut generation: u32 = 0;
    // RFC-0.44-001 R3: the last record's digest, **or nothing**. This replaces a
    // `last_ok: bool` beside a `last_digest: Digest32` that was `ZERO` whenever signing
    // failed -- two variables that together could present a zero digest as a record
    // (E-076's shape). `Some` exists only for a record that was built, signed and
    // verified; a failed `GENERATE` sets it back to `None`, so `LATEST_DIGEST` and
    // `VERIFY_LATEST` can never disagree about whether there is a latest record.
    let mut latest: Option<Digest32> = None;

    // RFC-0.57-008 F1: a receive that failed is `None` -- not label 0, words 0, sender 0.
    let mut rx = fjell_service_api::receive::Listener::new("attestd");
    loop {
        let Some(msg) = rx.recv(EP_SLOT) else {
            continue;
        };
        let (tag, w0) = (msg.label, msg.words[0]);
        match tag {
            proto::GENERATE => {
                // RFC-0.40-001: GENERATE takes no words. It used to take the
                // measurement sequence from `init`, which `sign_v2` never read; this
                // service now reads the chain itself, so a word here would be one the
                // caller believes it set and nothing uses. Refused, not ignored.
                if w0 != 0 {
                    reply(proto::ERR);
                    continue;
                }
                // Not Enforcing: no record, and no latest one. Nothing signs a record of literals instead (E-193).
                if registry.phase() != RegistryPhase::Enforcing {
                    latest = None;
                    reply(proto::ERR);
                    continue;
                }
                record_seq = record_seq.wrapping_add(1);
                generation = generation.wrapping_add(1);

                latest = sign_v2(
                    &provider,
                    &keyring,
                    record_seq,
                    generation,
                    read_measurement(),
                );
                // E-197: `GENERATED` and the line below were said whether or not a record was made; they follow from `latest`, which is `Some` only for a
                // record that was built, signed and checked.
                if latest.is_none() {
                    reply(proto::ERR);
                    sys_debug_writeln(
                        "attestd: no record generated (it could not be built, signed or checked)",
                    );
                    continue;
                }
                reply(proto::GENERATED);
                sys_debug_writeln(
                    "attestd: record generated (v2) and checked with the public development key",
                );
                // The digest itself, so a tier can compare it with what a consumer
                // (`diagnosticsd`) reports it received -- two services' lines that must
                // be equal. Only for a record that verified.
                if let Some(d) = latest {
                    let mut hex = [0u8; 64];
                    fjell_syscall::sys_debug_write("attestd: record digest sha256:");
                    sys_debug_writeln(d.to_hex(&mut hex));
                }
            }
            proto::VERIFY_LATEST => {
                reply(if latest.is_some() {
                    proto::VERIFY_OK
                } else {
                    proto::VERIFY_FAIL
                });
            }
            // RFC-0.44-001 R3: the digest, or `NO_RECORD`. Never a zero digest.
            proto::LATEST_DIGEST => match latest {
                Some(d) => reply_digest(proto::LATEST_DIGEST_REPLY, &d),
                None => reply(proto::NO_RECORD),
            },
            _ => reply(proto::ERR),
        }
    }
}

// RFC-0.35-002 (closes E-074): "Remote attestation push" (RFC v0.4-005
// §5.3) used to live here — `push_attestation`, its `CAP_SXT_EP` (slot 5),
// and the SXT send/recv helpers it alone used. It had no caller anywhere
// in the tree (re-derived, RFC-0.35-001 R8) and addressed a peer through a
// capability nobody installs: built, never wired to a caller, the mirror
// image of E-068/E-069's declared-but-not-serving shape. Deleted, not
// stubbed — serving it is RFC-0.35-002's ruling's reason 1 (bolting a path
// onto an existing comment retrofits a design to a sentence, not the other
// way around). Its own write to `CACHED_NONCE`, a `static mut`, would have
// page-faulted the moment it ran: a service's image is mapped `R | X | U`,
// never `W` (the constraint the comment on the removed rings in
// `fjell-semantic-stream`'s `main.rs` documents) — a second, previously-latent defect in the code this
// deletion removes rather than fixes.
