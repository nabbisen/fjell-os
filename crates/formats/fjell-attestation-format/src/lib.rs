//! The local attestation record format for Fjell OS: `AttestationRecordV2` (`v2`) and the claims it carries.
//!
//! This is **not** hardware-rooted attestation. The record is local and development-grade; a node signs it with the development
//! trust provider (`DevDigest32`, a keyed SHA-256), and remote verifiers and hardware roots of trust are v1+ scope.
//!
//! # What a record may say (RFC-0.57-002 Amendment 5, E-193)
//!
//! **Every claim a record holds is either read, fixed by construction, or absent.** A claim nothing read is held as `None`, never as a literal
//! beside a flag that says to ignore it: with `None` there is no value to forget. The encoder writes an *availability byte* for each, then the
//! claim as fixed-width zero when the byte is `0`. A version 1 record (a record of literals, signed with a development key) existed here until
//! 0.57; it is removed, and only the profile tags it used stay reserved.
//!
//! # Canonical digest
//!
//! The digest covers the canonical stream `AttestationRecordV2::write_canonical` writes. The signed form commits to this digest; export
//! projections (JSON/TOML/PlainText) are unsigned and advisory.
#![no_std]

pub mod v2;
pub use v2::{
    ATTEST_V2_DOMAIN, AttestationRecordV2, FreshnessClaimsV2, FreshnessNonce, KeyringClaims,
    KeyringEpochs, NonceClass, ProviderClaims, RollbackClaims, RollbackFloor,
    SignedAttestationRecordV2, SignedByDescriptor,
};

use fjell_measure_format::Digest32;

// ── ID types ─────────────────────────────────────────────────────────────────

/// Unique identifier for an attestation record (8-byte ASCII).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AttestationRecordId(pub [u8; 8]);

impl AttestationRecordId {
    pub fn new(seq: u32) -> Self {
        let mut id = *b"AT000000";
        let s = seq.to_string_radix(10);
        let bytes = s.as_bytes();
        let n = bytes.len().min(6);
        id[2..2 + n].copy_from_slice(&bytes[..n]);
        Self(id)
    }
}

// Minimal no_std u32→decimal helper.
trait ToStringRadix {
    fn to_string_radix(&self, _: u32) -> U32Str;
}
struct U32Str {
    buf: [u8; 10],
    len: usize,
}
impl U32Str {
    fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}
impl ToStringRadix for u32 {
    fn to_string_radix(&self, _: u32) -> U32Str {
        let mut buf = [0u8; 10];
        let mut n = *self;
        let mut len = 0;
        if n == 0 {
            buf[0] = b'0';
            return U32Str { buf, len: 1 };
        }
        while n > 0 {
            buf[9 - len] = b'0' + (n % 10) as u8;
            n /= 10;
            len += 1;
        }
        let mut out = [0u8; 10];
        out[..len].copy_from_slice(&buf[10 - len..]);
        U32Str { buf: out, len }
    }
}

// ── Profile ───────────────────────────────────────────────────────────────────

/// Attestation profile — normative binary or export projection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum AttestationProfile {
    /// Reserved: the version 1 binary record, removed in 0.57 (its tag is not reused).
    FjellLocalV1Binary = 0x01,
    /// JSON projection (unsigned, advisory).
    FjellLocalV1Json = 0x02,
    /// TOML projection (unsigned, advisory).
    FjellLocalV1Toml = 0x03,
    /// Plain-text projection (unsigned, advisory).
    FjellLocalV1PlainText = 0x04,
    /// NEW v0.3.0: normative signed binary form with trust-provider,
    /// keyring epoch, and rollback binding (RFC v0.3-004).
    FjellLocalV2Binary = 0x21,
    /// NEW v0.3.0: JSON projection of v2 (unsigned, advisory).
    FjellLocalV2Json = 0x22,
}

// ── Claims structs ────────────────────────────────────────────────────────────

// ── Claims ───────────────────────────────────────────────────────────────────
//
// Each claim a record cannot always back is an `Option`. `None` is written as an availability byte of `0` and a fixed-width zero; the
// encoder derives the byte from the `Option`, so there is no field to set beside a flag.

/// Boot-related claims.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BootClaims {
    /// Which slot was booted (0 = A, 1 = B). **Absent** unless something that knows was asked: `bootctl` knows, and `attestd` does not ask it.
    pub selected_slot: Option<u8>,
    /// This boot's number. **Absent**: no boot id exists on a node.
    pub boot_id: Option<u64>,
    /// Digest of the kernel image. **Absent**: nothing measures the kernel image.
    pub kernel_digest: Option<Digest32>,
}

/// A digest of something that was checked, and **whether the check passed**. The bit lives with the digest it concerns: a verification of
/// nothing cannot be said, because there is no value to hang it on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Verified {
    pub digest: Digest32,
    pub verified: bool,
}

/// Verification results. Each is **absent** unless a service verified that thing and read its digest (none does; E-095).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VerificationClaims {
    /// The loaded release manifest.
    pub release: Option<Verified>,
    /// The loaded rootfs manifest.
    pub rootfs: Option<Verified>,
    /// The loaded policy bundle.
    pub policy: Option<Verified>,
}

/// Measurement chain summary at attestation time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MeasurementClaims {
    /// Sequence number of the latest measurement event.
    pub head_seq: u64,
    /// Chain digest at `head_seq`.
    pub chain_digest: Digest32,
    /// Sequence range included in this attestation.
    pub included_from_seq: u64,
    pub included_to_seq: u64,
}

/// The identity of a snapshot that was taken, and why. One claim: a reason for a snapshot nothing identifies is not a reason.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SnapshotIdentity {
    /// 8-byte ASCII snapshot identifier.
    pub id: [u8; 8],
    /// Reason code (0=boot, 1=pre-upgrade, 2=pre-confirmation, 3=manual). `0` is a valid reason, which is why it needs the `Option`.
    pub reason: u8,
}

/// Snapshot claims. Each is **absent** unless a snapshot was taken and read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SnapshotClaims {
    pub identity: Option<SnapshotIdentity>,
    /// Digest of the snapshot.
    pub digest: Option<Digest32>,
}

/// Health target result claims: **a check somebody made**, and what it said. One claim, because a target nobody checked names nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HealthClaims {
    /// 8-byte ASCII health target name.
    pub target: [u8; 8],
    /// 0=passed, 1=failed, 2=timeout, 3=not-run. `0` is a valid status, which is why it needs the `Option` around this struct.
    pub status: u8,
}

/// Optional advisory provenance claims (sidecar if present).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProvenanceClaims {
    pub sidecar_digest: Digest32,
    /// 0=verified, 1=advisory, 2=rejected, 3=absent.
    pub result: u8,
}

// ── IPC request / response ────────────────────────────────────────────────────

/// Errors from attestd.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum AttestationError {
    MeasurementUnavailable = 0x01,
    SnapshotUnavailable = 0x02,
    VerificationUnavailable = 0x03,
    SigningFailed = 0x04,
    UnsupportedProfile = 0x05,
    InvalidRecord = 0x06,
    InvalidSignature = 0x07,
    PermissionDenied = 0x08,
    Internal = 0x09,
}

#[cfg(test)]
mod tests_v2;
