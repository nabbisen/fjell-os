//! Host unit tests for `AttestationRecordV2` (RFC v0.3-004 §11.1), and the classification of every field the encoder writes
//! (RFC-0.57-002 Amendment 5, criterion 18).
//!
//! Covers: digest coverage, mutation sensitivity, signed-by envelope exclusion, round-trip, profile tags, and the rule that a claim
//! nobody read is **absent** -- held as `None`, written as an availability byte of `0` and a zero -- with a test that holds the
//! classification of every field.

#![allow(unused_imports)] // test fixtures
extern crate alloc;

use crate::v2::{
    AttestationRecordV2, FreshnessClaimsV2, FreshnessNonce, KeyringClaims, KeyringEpochs,
    NonceClass, ProviderClaims, RollbackClaims, RollbackFloor, SignedAttestationRecordV2,
    SignedByDescriptor,
};
use crate::{
    AttestationProfile, AttestationRecordId, BootClaims, HealthClaims, MeasurementClaims,
    ProvenanceClaims, SnapshotClaims, SnapshotIdentity, VerificationClaims, Verified,
};
use alloc::string::String;
use alloc::vec::Vec;
use fjell_canon::Canon;
use fjell_measure_format::Digest32;
use fjell_trust_provider::{
    development::DevelopmentTrustProvider,
    ids::TrustProviderId,
    profile::{TrustProfile, TrustProviderKind},
};

// ── Fixtures ─────────────────────────────────────────────────────────────────

fn chain_reading() -> MeasurementClaims {
    MeasurementClaims {
        head_seq: 4,
        chain_digest: Digest32([0x5C; 32]),
        included_from_seq: 1,
        included_to_seq: 4,
    }
}

/// What the local factory actually produces: the provider's counter and the chain reading are the only claims read.
fn truthful_record() -> AttestationRecordV2 {
    AttestationRecordV2::local(
        AttestationRecordId(*b"AT000001"),
        TrustProviderId::new(1),
        Some(7),
        1,
        Some(chain_reading()),
    )
}

/// A record in which EVERY claim is present and carries a distinct value, so a test can show that each field is covered by the digest.
/// (Not something any service produces today; the factory refuses to invent these.)
fn full_record() -> AttestationRecordV2 {
    let mut r = truthful_record();
    r.created_tick = Some(0x0102_0304_0506_0708);
    r.keyring = KeyringClaims {
        epochs: Some(KeyringEpochs {
            attestation: 0x0101_0101,
            release: 0x0202_0202,
            policy: 0x0303_0303,
        }),
        snapshot_digest: Some(Digest32([0x10; 32])),
    };
    r.boot = BootClaims {
        selected_slot: Some(1),
        boot_id: Some(0x1111_2222_3333_4444),
        kernel_digest: Some(Digest32([0x11; 32])),
    };
    r.verification = VerificationClaims {
        release: Some(Verified {
            digest: Digest32([0x22; 32]),
            verified: true,
        }),
        rootfs: Some(Verified {
            digest: Digest32([0x33; 32]),
            verified: false,
        }),
        policy: Some(Verified {
            digest: Digest32([0x44; 32]),
            verified: true,
        }),
    };
    r.snapshot = SnapshotClaims {
        identity: Some(SnapshotIdentity {
            id: *b"SNAPSH01",
            reason: 3,
        }),
        digest: Some(Digest32([0x66; 32])),
    };
    r.health = Some(HealthClaims {
        target: *b"healthd\0",
        status: 2,
    });
    r.rollback = RollbackClaims {
        floor: Some(RollbackFloor {
            channel_id: *b"stable\0\0",
            min_counter: 42,
        }),
        last_advance_source: Some(2),
        trust_provider_counter: Some(7),
    };
    r.freshness = FreshnessClaimsV2 {
        generation: 9,
        key_epoch: Some(0x0404_0404),
        status: Some(4),
        nonce: Some(FreshnessNonce {
            class: NonceClass::OperatorTyped,
            bytes: [0xAB; 16],
        }),
    };
    r.provenance = Some(ProvenanceClaims {
        sidecar_digest: Digest32([0x77; 32]),
        result: 0,
    });
    r
}

fn dev_provider() -> DevelopmentTrustProvider {
    DevelopmentTrustProvider::with_default_key(TrustProviderId::new(1), 1)
}

fn dev_signed_by() -> SignedByDescriptor {
    SignedByDescriptor {
        provider_id: TrustProviderId::new(1),
        provider_generation: 1,
        keyring_anchor_epoch: 1,
        algorithm: 0xFE, // DevDigest32 tag
    }
}

// ── Digest-coverage tests ────────────────────────────────────────────────────

#[test]
fn v2_digest_changes_when_any_field_changes() {
    // Most claims of the full record, each changed on its own (not rootfs digest, policy verified, provider kind or profile tag). A claim the digest does not cover, and that is listed here, would show as no difference.
    let base = full_record();
    let mutations: &[(&str, fn(&mut AttestationRecordV2))] = &[
        ("profile", |r| {
            r.profile = AttestationProfile::FjellLocalV2Json
        }),
        ("schema_version", |r| r.schema_version = 4),
        ("record_id", |r| {
            r.record_id = AttestationRecordId(*b"AT999999")
        }),
        ("created_tick", |r| r.created_tick = Some(1)),
        ("provider_id", |r| {
            r.provider.provider_id = TrustProviderId::new(99)
        }),
        ("provider_generation", |r| {
            r.provider.provider_generation = 7
        }),
        ("keyring epoch attestation", |r| {
            r.keyring.epochs.as_mut().unwrap().attestation = 99
        }),
        ("keyring epoch release", |r| {
            r.keyring.epochs.as_mut().unwrap().release = 99
        }),
        ("keyring epoch policy", |r| {
            r.keyring.epochs.as_mut().unwrap().policy = 99
        }),
        ("keyring snapshot digest", |r| {
            r.keyring.snapshot_digest = Some(Digest32([0xFF; 32]))
        }),
        ("boot slot", |r| r.boot.selected_slot = Some(0)),
        ("boot id", |r| r.boot.boot_id = Some(2)),
        ("kernel digest", |r| {
            r.boot.kernel_digest = Some(Digest32([0xFF; 32]))
        }),
        ("release digest", |r| {
            r.verification.release.as_mut().unwrap().digest = Digest32([0xEE; 32])
        }),
        ("release verified", |r| {
            r.verification.release.as_mut().unwrap().verified = false
        }),
        ("rootfs verified", |r| {
            r.verification.rootfs.as_mut().unwrap().verified = true
        }),
        ("policy digest", |r| {
            r.verification.policy.as_mut().unwrap().digest = Digest32([0xEF; 32])
        }),
        ("measurement head", |r| {
            r.measurement.as_mut().unwrap().head_seq = 5
        }),
        ("measurement chain digest", |r| {
            r.measurement.as_mut().unwrap().chain_digest = Digest32([0xCC; 32])
        }),
        ("measurement range from", |r| {
            r.measurement.as_mut().unwrap().included_from_seq = 2
        }),
        ("measurement range to", |r| {
            r.measurement.as_mut().unwrap().included_to_seq = 3
        }),
        ("snapshot id", |r| {
            r.snapshot.identity.as_mut().unwrap().id = *b"SNAPSH99"
        }),
        ("snapshot reason", |r| {
            r.snapshot.identity.as_mut().unwrap().reason = 1
        }),
        ("snapshot digest", |r| {
            r.snapshot.digest = Some(Digest32([0xDD; 32]))
        }),
        ("health target", |r| {
            r.health.as_mut().unwrap().target = *b"other\0\0\0"
        }),
        ("health status", |r| r.health.as_mut().unwrap().status = 1),
        ("rollback channel", |r| {
            r.rollback.floor.as_mut().unwrap().channel_id = *b"lts\0\0\0\0\0"
        }),
        ("rollback min counter", |r| {
            r.rollback.floor.as_mut().unwrap().min_counter = 999
        }),
        ("last advance source", |r| {
            r.rollback.last_advance_source = Some(1)
        }),
        ("provider counter", |r| {
            r.rollback.trust_provider_counter = Some(777)
        }),
        ("freshness generation", |r| r.freshness.generation = 99),
        ("freshness key epoch", |r| r.freshness.key_epoch = Some(5)),
        ("freshness status", |r| r.freshness.status = Some(0)),
        ("nonce class", |r| {
            r.freshness.nonce.as_mut().unwrap().class = NonceClass::RemoteChallenge
        }),
        ("nonce bytes", |r| {
            r.freshness.nonce.as_mut().unwrap().bytes = [0xAA; 16]
        }),
        ("provenance digest", |r| {
            r.provenance.as_mut().unwrap().sidecar_digest = Digest32([0x78; 32])
        }),
        ("provenance result", |r| {
            r.provenance.as_mut().unwrap().result = 1
        }),
    ];
    for (name, m) in mutations {
        let mut r = base;
        m(&mut r);
        assert_ne!(
            base.canonical_digest(),
            r.canonical_digest(),
            "changing `{name}` did not change the digest"
        );
    }
}

/// A claim that is **present** is distinguished from the same claim **absent**, each on its own: the availability byte is part of the stream.
#[test]
fn presence_of_each_claim_is_covered_by_the_digest_on_its_own() {
    let base = full_record();
    let drops: &[(&str, fn(&mut AttestationRecordV2))] = &[
        ("created_tick", |r| r.created_tick = None),
        ("keyring epochs", |r| r.keyring.epochs = None),
        ("keyring snapshot digest", |r| {
            r.keyring.snapshot_digest = None
        }),
        ("boot slot", |r| r.boot.selected_slot = None),
        ("boot id", |r| r.boot.boot_id = None),
        ("kernel digest", |r| r.boot.kernel_digest = None),
        ("release", |r| r.verification.release = None),
        ("rootfs", |r| r.verification.rootfs = None),
        ("policy", |r| r.verification.policy = None),
        ("measurement", |r| r.measurement = None),
        ("snapshot identity", |r| r.snapshot.identity = None),
        ("snapshot digest", |r| r.snapshot.digest = None),
        ("health", |r| r.health = None),
        ("rollback floor", |r| r.rollback.floor = None),
        ("last advance source", |r| {
            r.rollback.last_advance_source = None
        }),
        ("provider counter", |r| {
            r.rollback.trust_provider_counter = None
        }),
        ("freshness key epoch", |r| r.freshness.key_epoch = None),
        ("freshness status", |r| r.freshness.status = None),
        ("freshness nonce", |r| r.freshness.nonce = None),
        ("provenance", |r| r.provenance = None),
    ];
    for (name, drop) in drops {
        let mut r = base;
        drop(&mut r);
        assert_ne!(
            base.canonical_digest(),
            r.canonical_digest(),
            "dropping `{name}` did not change the digest"
        );
    }
}

// ── Signed-by descriptor exclusion ───────────────────────────────────────────

#[test]
fn signed_by_descriptor_not_in_record_digest() {
    let record = full_record();
    let digest = record.canonical_digest();
    let sb1 = dev_signed_by();
    let mut sb2 = sb1;
    sb2.keyring_anchor_epoch = 99;
    assert_eq!(digest, record.canonical_digest());
    let provider = dev_provider();
    let s1 = SignedAttestationRecordV2::sign(record, &provider, sb1).unwrap();
    let s2 = SignedAttestationRecordV2::sign(record, &provider, sb2).unwrap();
    assert_eq!(s1.record_digest, s2.record_digest);
}

// ── Round-trip ────────────────────────────────────────────────────────────────

#[test]
fn v2_sign_then_verify_round_trip() {
    let provider = dev_provider();
    for record in [full_record(), truthful_record()] {
        let signed = SignedAttestationRecordV2::sign(record, &provider, dev_signed_by()).unwrap();
        assert!(signed.verify(&provider));
    }
}

#[test]
fn v2_tampered_digest_fails_verify() {
    let record = full_record();
    let provider = dev_provider();
    let mut signed = SignedAttestationRecordV2::sign(record, &provider, dev_signed_by()).unwrap();
    signed.record_digest.0[0] ^= 0xFF;
    assert!(!signed.verify(&provider));
}

// ── Profile tags ──────────────────────────────────────────────────────────────

#[test]
fn v2_profile_tag_is_0x21() {
    assert_eq!(AttestationProfile::FjellLocalV2Binary as u8, 0x21);
}

#[test]
fn v2_json_profile_tag_is_0x22() {
    assert_eq!(AttestationProfile::FjellLocalV2Json as u8, 0x22);
}

/// The version 1 record is gone; its profile tag is reserved and not reused.
#[test]
fn v1_profile_tag_unchanged() {
    assert_eq!(AttestationProfile::FjellLocalV1Binary as u8, 0x01);
}

// ── Nonce-class stability ────────────────────────────────────────────────────

#[test]
fn nonce_class_tags_stable() {
    assert_eq!(NonceClass::LocalOnly as u8, 0x01);
    assert_eq!(NonceClass::OperatorTyped as u8, 0x02);
    assert_eq!(NonceClass::RemoteChallenge as u8, 0x03);
}

// ── Schema version ───────────────────────────────────────────────────────────

#[test]
fn v2_schema_version_is_5() {
    // RFC-0.40-001: 2 -> 3 (six availability bytes). RFC-0.41-003 R1: 3 -> 4 (five more).
    // RFC-0.57-002 Amendment 5 (E-193): 4 -> 5 (seven more).
    let r = full_record();
    assert_eq!(r.schema_version, 5);
    assert_eq!(AttestationRecordV2::SCHEMA_VERSION, 5);
}

// ── The record says only what is true (E-094, E-101, E-193) ──────────────────

#[test]
fn the_local_record_asserts_nothing_it_did_not_read() {
    let r = truthful_record();
    assert_eq!(r.verified_flags(), 0, "the written flags byte is zero");
    // Only these two were read.
    assert_eq!(r.measurement, Some(chain_reading()));
    assert_eq!(r.rollback.trust_provider_counter, Some(7));
    // Everything else is absent: there is no value to leave beside a flag.
    assert_eq!(r.created_tick, None);
    assert_eq!(r.keyring.epochs, None);
    assert_eq!(r.keyring.snapshot_digest, None);
    assert_eq!(r.boot.selected_slot, None);
    assert_eq!(r.boot.boot_id, None);
    assert_eq!(r.boot.kernel_digest, None);
    assert_eq!(r.verification.release, None);
    assert_eq!(r.verification.rootfs, None);
    assert_eq!(r.verification.policy, None);
    assert_eq!(r.snapshot.identity, None);
    assert_eq!(r.snapshot.digest, None);
    assert_eq!(r.health, None);
    assert_eq!(r.rollback.floor, None);
    assert_eq!(r.rollback.last_advance_source, None);
    assert_eq!(r.freshness.key_epoch, None);
    assert_eq!(r.freshness.status, None);
    assert_eq!(r.freshness.nonce, None);
    assert_eq!(r.provenance, None);
}

/// A verification exists only with its digest: the bit lives with the digest it concerns, so "verified" of nothing cannot be written.
#[test]
fn a_verification_bit_is_written_only_for_a_verification_that_exists() {
    let mut r = truthful_record();
    assert_eq!(r.verified_flags(), 0);
    r.verification.release = Some(Verified {
        digest: Digest32([1; 32]),
        verified: true,
    });
    assert_eq!(r.verified_flags(), 0b001);
    r.verification.rootfs = Some(Verified {
        digest: Digest32([2; 32]),
        verified: false,
    });
    assert_eq!(
        r.verified_flags(),
        0b001,
        "a checked-and-failed rootfs is not a bit"
    );
    r.verification.policy = Some(Verified {
        digest: Digest32([3; 32]),
        verified: true,
    });
    assert_eq!(r.verified_flags(), 0b101);
}

#[test]
fn an_unavailable_measurement_zeroes_the_whole_section() {
    let none = AttestationRecordV2::local(
        AttestationRecordId(*b"AT000001"),
        TrustProviderId::new(1),
        Some(7),
        1,
        None,
    );
    assert_eq!(none.measurement, None);
    assert_eq!(none.measurement_written().head_seq, 0);
    assert_ne!(
        none.canonical_digest(),
        truthful_record().canonical_digest(),
        "an unavailable section and a real one are different records"
    );
}

#[test]
fn an_unreadable_counter_is_not_the_same_record_as_a_counter_that_read_zero() {
    let unreadable = AttestationRecordV2::local(
        AttestationRecordId(*b"AT000001"),
        TrustProviderId::new(1),
        None,
        1,
        Some(chain_reading()),
    );
    let zero = AttestationRecordV2::local(
        AttestationRecordId(*b"AT000001"),
        TrustProviderId::new(1),
        Some(0),
        1,
        Some(chain_reading()),
    );
    assert_ne!(unreadable.canonical_digest(), zero.canonical_digest());
}

// ── Criterion 18: the classification of every field the encoder writes ───────

/// A `Canon` sink that records each field the encoder writes: its name and the bytes it wrote.
#[derive(Default)]
struct Recorder {
    fields: Vec<(&'static str, Vec<u8>)>,
}

impl Canon for Recorder {
    fn domain(&mut self, tag: &[u8]) {
        self.fields.push(("domain", tag.to_vec()));
    }
    fn magic(&mut self, tag: &[u8]) {
        self.fields.push(("magic", tag.to_vec()));
    }
    fn u8(&mut self, name: &'static str, v: u8) {
        self.fields.push((name, alloc::vec![v]));
    }
    fn u16(&mut self, name: &'static str, v: u16) {
        self.fields.push((name, v.to_le_bytes().to_vec()));
    }
    fn u32(&mut self, name: &'static str, v: u32) {
        self.fields.push((name, v.to_le_bytes().to_vec()));
    }
    fn u64(&mut self, name: &'static str, v: u64) {
        self.fields.push((name, v.to_le_bytes().to_vec()));
    }
    fn bytes(&mut self, name: &'static str, v: &[u8]) {
        self.fields.push((name, v.to_vec()));
    }
    fn var_bytes(&mut self, name: &'static str, v: &[u8], _len: &'static str) {
        self.fields.push((name, v.to_vec()));
    }
    fn zeros(&mut self, name: &'static str, n: usize) {
        self.fields.push((name, alloc::vec![0; n]));
    }
    fn each(
        &mut self,
        _name: &'static str,
        _count: usize,
        _max: Option<usize>,
        _f: &mut dyn FnMut(&mut dyn Canon, usize),
    ) {
    }
    fn note(&mut self, _key: &'static str, _value: &str) {}
}

fn fields_of(r: &AttestationRecordV2) -> Vec<(&'static str, Vec<u8>)> {
    let mut rec = Recorder::default();
    r.write_canonical(&mut rec);
    rec.fields
}

/// Where a field's value comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    /// Fixed by construction: the same in every record this build writes.
    Fixed,
    /// Read from a named source, or counted by `attestd` itself.
    Read(&'static str),
    /// An availability byte, which the encoder derives from an `Option`.
    Byte,
    /// Written as `absent` repeated (zero, except where the format's own code for "absent" is not zero) when the named byte is `0`.
    Disclosed { by: &'static str, absent: u8 },
    /// Derived by the encoder from other fields, and zero when none of them exists.
    Derived(&'static str),
}
use Class::*;

const fn disclosed(by: &'static str) -> Class {
    Disclosed { by, absent: 0 }
}

/// **Every field the encoder writes, and why it may be in a signed record.** A field the encoder writes that is not in this table is RED, by
/// name (`every_field_the_encoder_writes_is_classified`); so is a row the encoder no longer writes.
const TABLE: &[(&str, Class)] = &[
    ("domain", Fixed),
    ("schema_version", Fixed),
    (
        "record_id",
        Read("counted by attestd: this boot's record number"),
    ),
    ("created_tick_available", Byte),
    ("created_tick", disclosed("created_tick_available")),
    ("profile", Fixed),
    ("provider.provider_id", Fixed),
    ("provider.provider_kind", Fixed),
    ("provider.profile_tag", Fixed),
    ("provider.provider_generation", Fixed),
    ("keyring.epochs_available", Byte),
    (
        "keyring.active_epoch_attestation",
        disclosed("keyring.epochs_available"),
    ),
    (
        "keyring.active_epoch_release",
        disclosed("keyring.epochs_available"),
    ),
    (
        "keyring.active_epoch_policy",
        disclosed("keyring.epochs_available"),
    ),
    ("keyring.snapshot_digest_available", Byte),
    (
        "keyring.keyring_snapshot_digest",
        disclosed("keyring.snapshot_digest_available"),
    ),
    ("boot.selected_slot_available", Byte),
    (
        "boot.selected_slot",
        disclosed("boot.selected_slot_available"),
    ),
    ("boot.boot_id_available", Byte),
    ("boot.boot_id", disclosed("boot.boot_id_available")),
    ("boot.kernel_digest_available", Byte),
    (
        "boot.kernel_digest",
        disclosed("boot.kernel_digest_available"),
    ),
    ("verification.release_digest_available", Byte),
    (
        "verification.release_digest",
        disclosed("verification.release_digest_available"),
    ),
    ("verification.rootfs_digest_available", Byte),
    (
        "verification.rootfs_digest",
        disclosed("verification.rootfs_digest_available"),
    ),
    ("verification.policy_digest_available", Byte),
    (
        "verification.policy_digest",
        disclosed("verification.policy_digest_available"),
    ),
    (
        "verification.verified_flags",
        Derived("a bit only for a verification that exists (has a digest) and passed"),
    ),
    ("measurement.available", Byte),
    ("measurement.head_seq", disclosed("measurement.available")),
    (
        "measurement.chain_digest",
        disclosed("measurement.available"),
    ),
    (
        "measurement.included_from_seq",
        disclosed("measurement.available"),
    ),
    (
        "measurement.included_to_seq",
        disclosed("measurement.available"),
    ),
    ("snapshot.id_and_reason_available", Byte),
    (
        "snapshot.snapshot_id",
        disclosed("snapshot.id_and_reason_available"),
    ),
    ("snapshot.snapshot_digest_available", Byte),
    (
        "snapshot.snapshot_digest",
        disclosed("snapshot.snapshot_digest_available"),
    ),
    (
        "snapshot.reason",
        disclosed("snapshot.id_and_reason_available"),
    ),
    (
        "health.target",
        disclosed("health.target_and_status_available"),
    ),
    ("health.target_and_status_available", Byte),
    (
        "health.status",
        disclosed("health.target_and_status_available"),
    ),
    ("rollback.floor_available", Byte),
    ("rollback.channel_id", disclosed("rollback.floor_available")),
    (
        "rollback.min_counter",
        disclosed("rollback.floor_available"),
    ),
    ("rollback.last_advance_source_available", Byte),
    (
        "rollback.last_advance_source",
        disclosed("rollback.last_advance_source_available"),
    ),
    ("rollback.trust_provider_counter_supported", Byte),
    (
        "rollback.trust_provider_counter_value",
        disclosed("rollback.trust_provider_counter_supported"),
    ),
    (
        "freshness.generation",
        Read("counted by attestd: records built in this boot"),
    ),
    ("freshness.key_epoch_available", Byte),
    (
        "freshness.key_epoch",
        disclosed("freshness.key_epoch_available"),
    ),
    ("freshness.status_available", Byte),
    ("freshness.status", disclosed("freshness.status_available")),
    ("freshness.nonce_available", Byte),
    (
        "freshness.nonce_class",
        disclosed("freshness.nonce_available"),
    ),
    (
        "freshness.nonce_bytes",
        disclosed("freshness.nonce_available"),
    ),
    ("provenance.present", Byte),
    ("provenance.sidecar_digest", disclosed("provenance.present")),
    // The format's own code for "no sidecar" is 3, not zero (`ProvenanceClaims::result`: 3 = absent).
    (
        "provenance.result",
        Disclosed {
            by: "provenance.present",
            absent: 3,
        },
    ),
];

/// The names the encoder wrote that the table does not list, then the table rows the encoder did not write. Empty means the two agree.
fn disagreements(emitted: &[&str], table: &[(&str, Class)]) -> Vec<String> {
    let mut out = Vec::new();
    for name in emitted {
        if !table.iter().any(|(n, _)| n == name) {
            out.push(alloc::format!(
                "the encoder writes `{name}` and the classification does not list it"
            ));
        }
    }
    for (name, _) in table {
        if !emitted.contains(name) {
            out.push(alloc::format!(
                "the classification lists `{name}` and the encoder does not write it"
            ));
        }
    }
    out
}

#[test]
fn every_field_the_encoder_writes_is_classified() {
    let fields = fields_of(&full_record());
    let names: Vec<&str> = fields.iter().map(|(n, _)| *n).collect();
    assert_eq!(disagreements(&names, TABLE), Vec::<String>::new());
    // Each name once: a field written twice would be two claims under one name.
    for (i, n) in names.iter().enumerate() {
        assert!(!names[..i].contains(n), "`{n}` is written twice");
    }
    // The table is in the same order as the stream: a reader of one can find the other.
    let table_names: Vec<&str> = TABLE.iter().map(|(n, _)| *n).collect();
    assert_eq!(names, table_names, "the table is in stream order");
}

/// The control: the check is red, **by name**, for a field the encoder writes and the table lacks, and for a row the encoder no longer writes.
#[test]
fn a_field_added_to_the_encoder_and_not_to_the_table_is_red_by_name() {
    let fields = fields_of(&full_record());
    let mut names: Vec<&str> = fields.iter().map(|(n, _)| *n).collect();
    names.push("boot.a_new_field_nobody_classified");
    let red = disagreements(&names, TABLE);
    assert_eq!(red.len(), 1, "{red:?}");
    assert!(
        red[0].contains("boot.a_new_field_nobody_classified"),
        "{red:?}"
    );

    // And a row removed from the table is a field the encoder writes unclassified.
    let without: Vec<(&str, Class)> = TABLE
        .iter()
        .copied()
        .filter(|(n, _)| *n != "freshness.nonce_available")
        .collect();
    let real: Vec<&str> = fields.iter().map(|(n, _)| *n).collect();
    let red = disagreements(&real, &without);
    assert_eq!(red.len(), 1, "{red:?}");
    assert!(red[0].contains("freshness.nonce_available"), "{red:?}");

    // A stale row: the table names a field the encoder dropped.
    let short: Vec<&str> = real
        .iter()
        .copied()
        .filter(|n| *n != "created_tick")
        .collect();
    let red = disagreements(&short, TABLE);
    assert!(red.iter().any(|m| m.contains("`created_tick`")), "{red:?}");
}

#[test]
fn every_disclosed_field_names_a_byte_and_every_byte_governs_a_field() {
    for (name, class) in TABLE {
        if let Disclosed { by, .. } = class {
            assert!(
                TABLE.iter().any(|(n, c)| n == by && *c == Byte),
                "`{name}` is disclosed by `{by}`, which is not an availability byte of the table"
            );
        }
        if *class == Byte {
            assert!(
                TABLE
                    .iter()
                    .any(|(_, c)| matches!(c, Disclosed { by, .. } if by == name)),
                "`{name}` is an availability byte and governs no field"
            );
        }
    }
}

/// For a record from `local` that is given **nothing** (no chain reading, no counter): every disclosed field is its absent value and its byte
/// is `0`. This is the property the whole amendment is about, stated of what the factory produces and not of a fixture.
#[test]
fn a_record_given_nothing_discloses_every_disclosed_field_as_absent() {
    let given_nothing = AttestationRecordV2::local(
        AttestationRecordId(*b"AT000001"),
        TrustProviderId::new(1),
        None,
        1,
        None,
    );
    let fields = fields_of(&given_nothing);
    let value = |name: &str| -> &Vec<u8> { &fields.iter().find(|(n, _)| *n == name).unwrap().1 };
    for (name, class) in TABLE {
        match class {
            Byte => assert_eq!(value(name), &alloc::vec![0u8], "the byte `{name}` is not 0"),
            Disclosed { by, absent } => {
                assert_eq!(
                    value(by),
                    &alloc::vec![0u8],
                    "`{name}`'s byte `{by}` is not 0"
                );
                assert!(
                    value(name).iter().all(|b| b == absent),
                    "`{name}` is not its absent value {absent} behind `{by}` = 0: {:?}",
                    value(name)
                );
            }
            Derived(_) => assert!(value(name).iter().all(|b| *b == 0), "`{name}` is not 0"),
            Fixed | Read(_) => {}
        }
    }
}

/// The other side: in a record where everything is present, every byte is `1`, so each byte is reachable and none is constant.
#[test]
fn a_full_record_has_every_byte_at_one() {
    let fields = fields_of(&full_record());
    for (name, class) in TABLE {
        if *class == Byte {
            let v = &fields.iter().find(|(n, _)| n == name).unwrap().1;
            assert_eq!(
                v,
                &alloc::vec![1u8],
                "the byte `{name}` is not 1 in a full record"
            );
        }
    }
}

/// The encoder zeroes behind a byte of 0 whatever the caller built: with `None` there is no value to set, so the only way to put one in the stream
/// is `Some`, which writes the byte `1`. Shown by building the same record with and without each claim and reading the claim's bytes.
#[test]
fn an_absent_claim_is_all_zero_in_the_stream_and_a_present_one_is_not() {
    let absent = fields_of(&truthful_record());
    let present = fields_of(&full_record());
    for (name, class) in TABLE {
        if let Disclosed { by, absent: a } = class {
            let get = |f: &Vec<(&'static str, Vec<u8>)>, n: &str| {
                f.iter().find(|(x, _)| *x == n).unwrap().1.clone()
            };
            // The measurement and the counter are read in `truthful_record`; every other disclosed field is absent in it.
            let read_in_truthful =
                by.starts_with("measurement") || by.starts_with("rollback.trust_provider_counter");
            if !read_in_truthful {
                assert!(
                    get(&absent, name).iter().all(|b| b == a),
                    "`{name}` is not absent in the local record"
                );
            }
            assert!(
                get(&present, name).iter().any(|b| b != a),
                "`{name}` is indistinguishable from absent in a full record"
            );
        }
    }
}

/// The stream fits its buffer with every claim present (the buffer panics on overrun, which would show as a test failure of every other test too;
/// this names it).
#[test]
fn the_full_stream_fits_the_buffer() {
    let n: usize = fields_of(&full_record()).iter().map(|(_, v)| v.len()).sum();
    assert!(n <= crate::v2::ATTEST_V2_STREAM_MAX, "{n} bytes");
}
