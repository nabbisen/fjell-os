//! # `fjell-bundle-format` — Service bundle wire format and digest
//!
//! Implements the data of RFC v0.9-004. A `ServiceBundle` is a self-describing
//! artefact (this crate holds no signature; none is made here) that packages a service binary with:
//!
//! - the 16-byte digest of a `CapManifest` (RFC v0.9-002; the manifest itself is not carried);
//! - SDK and catalog version assertions;
//! - a canonical `bundle_digest` over all of the above.
//!
//! **Nothing builds or installs a bundle yet:** `fjell-tools` has no `bundle`
//! command (E-205), the service-manager has no installer, and `build_bundle`
//! and `verify_bundle` are called by tests and `fjell-schema` samples only.
//! The kernel and the service-manager never load a bundle directly.
//!
//! ## Digest domain
//!
//! ```text
//! bundle_digest = SHA-256("FJELL-BUNDLE-V1"
//!     || service_name_bytes
//!     || bundle_version_be32
//!     || sdk_api_rev_be32
//!     || catalog_version_be32
//!     || manifest_digest_16
//!     || binary_hash_32)
//! ```
//!
//! ## Installer lifecycle (modelled on RFC v0.9-004 §7.1; its `ServiceSlotState` has other states)
//!
//! ```text
//! Fetched → Verified → Committed → Running → Confirmed | Rolled-back
//! ```
//!
//! Nothing governs these transitions yet (the service-manager has no
//! installer); this crate only defines the types.

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

use fjell_measure_format::Digest32;

// ── Bundle metadata ───────────────────────────────────────────────────────────

/// Domain separator for `bundle_digest` (RFC v0.9-004 §6.2).
pub const BUNDLE_DOMAIN: &[u8] = b"FJELL-BUNDLE-V1";

/// Schema version embedded in the bundle header.
pub const BUNDLE_SCHEMA_VERSION: u16 = 1;

/// Maximum length of a service name (bytes, UTF-8).
pub const SERVICE_NAME_MAX: usize = 64;

/// The lifecycle state of an installed service bundle.
///
/// Modelled on the RFC v0.9-004 §7.1 installer pipeline (its `ServiceSlotState`
/// has other states). Nothing persists this state; no installer exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BundleLifecycle {
    /// Bundle has been downloaded but not yet verified. 0x01.
    Fetched = 0x01,
    /// Bundle digest and signature checks passed. 0x02.
    Verified = 0x02,
    /// Binary has been written to a staged slot. 0x03.
    Committed = 0x03,
    /// Service is running from this bundle. 0x04.
    Running = 0x04,
    /// Health check passed; bundle is the permanent version. 0x05.
    Confirmed = 0x05,
    /// Health check failed; previous version restored. 0x06.
    RolledBack = 0x06,
}

impl BundleLifecycle {
    /// Parse from wire byte. Returns `None` on unknown tag.
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x01 => Some(Self::Fetched),
            0x02 => Some(Self::Verified),
            0x03 => Some(Self::Committed),
            0x04 => Some(Self::Running),
            0x05 => Some(Self::Confirmed),
            0x06 => Some(Self::RolledBack),
            _ => None,
        }
    }
}

// ── ServiceBundle ─────────────────────────────────────────────────────────────

/// The header portion of a `ServiceBundle` — all fields except the binary.
///
/// `build_bundle` fills this; no installer exists to validate it.
#[derive(Debug, Clone)]
pub struct ServiceBundleHeader {
    /// Schema version; `build_bundle` sets [`BUNDLE_SCHEMA_VERSION`], nothing checks it (it is not in the digest).
    pub schema_version: u16,
    /// Service crate name (max [`SERVICE_NAME_MAX`] bytes, UTF-8).
    pub service_name: String,
    /// Monotonic bundle version (an installer would refuse to downgrade; none exists).
    pub bundle_version: u32,
    /// `fjell_sdk::SDK_API_REV` the service was compiled against.
    pub sdk_api_rev: u32,
    /// Catalog version the service targets (from `fjell_semantic_v1`).
    pub catalog_version: u32,
    /// 16-byte canonical digest of the `CapManifest` (RFC v0.9-002).
    pub manifest_digest: [u8; 16],
    /// SHA-256 of the service binary (raw ELF or stripped `.bin`).
    pub binary_hash: Digest32,
    /// Canonical bundle digest (computed by [`build_bundle`]).
    pub bundle_digest: Digest32,
}

/// A validated service bundle: header metadata + binary payload.
#[derive(Debug, Clone)]
pub struct ServiceBundle {
    /// Bundle header (all fields except the binary bytes).
    pub header: ServiceBundleHeader,
    /// The service binary bytes. `build_bundle` refuses an empty binary;
    /// `verify_bundle` never reads these bytes (it uses `header.binary_hash`).
    pub binary: Vec<u8>,
}

// ── Builder ───────────────────────────────────────────────────────────────────

/// Error returned by [`build_bundle`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleError {
    /// `service_name` exceeds [`SERVICE_NAME_MAX`] bytes.
    ServiceNameTooLong(usize),
    /// `service_name` is empty.
    ServiceNameEmpty,
    /// `binary` is empty.
    BinaryEmpty,
}

impl core::fmt::Display for BundleError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BundleError::ServiceNameTooLong(n) => {
                write!(f, "service name too long ({} > {})", n, SERVICE_NAME_MAX)
            }
            BundleError::ServiceNameEmpty => write!(f, "service name must be non-empty"),
            BundleError::BinaryEmpty => write!(f, "service binary is empty"),
        }
    }
}

/// Assemble and digest a `ServiceBundle` from its inputs.
///
/// The `manifest_digest` comes from `fjell_cap_manifest::manifest_digest`.
/// `catalog_version` is a plain `u32` the caller chooses; `fjell_semantic_v1`'s
/// `CatalogVersion` is a `{ major, minor }` pair, and nothing converts it.
pub fn build_bundle(
    service_name: &str,
    bundle_version: u32,
    sdk_api_rev: u32,
    catalog_version: u32,
    manifest_digest: [u8; 16],
    binary: &[u8],
) -> Result<ServiceBundle, BundleError> {
    if service_name.is_empty() {
        return Err(BundleError::ServiceNameEmpty);
    }
    if service_name.len() > SERVICE_NAME_MAX {
        return Err(BundleError::ServiceNameTooLong(service_name.len()));
    }
    if binary.is_empty() {
        return Err(BundleError::BinaryEmpty);
    }

    let binary_hash = Digest32::of(binary);

    let bundle_digest = compute_bundle_digest(
        service_name.as_bytes(),
        bundle_version,
        sdk_api_rev,
        catalog_version,
        &manifest_digest,
        &binary_hash,
    );

    Ok(ServiceBundle {
        header: ServiceBundleHeader {
            schema_version: BUNDLE_SCHEMA_VERSION,
            service_name: service_name.into(),
            bundle_version,
            sdk_api_rev,
            catalog_version,
            manifest_digest,
            binary_hash,
            bundle_digest,
        },
        binary: binary.to_vec(),
    })
}

// ── Canonical digest computation ──────────────────────────────────────────────

/// `compute_bundle_digest`'s byte stream, written through `Canon`
/// (RFC-0.35-004 R3/R4) so a second implementation can agree with this one
/// from a generated description, not just a hash.
///
/// `name` carries **no length prefix** (RFC-0.35-004 R4's own argument,
/// written down rather than assumed): every field after it is fixed-width
/// (three `u32`, a 16-byte manifest digest, a 32-byte binary hash), so the
/// total stream length determines where `name` ends. That is safe *because*
/// of this fixed trailer, not in general — adding a variable-width field
/// after `name` would reintroduce the ambiguity a length prefix exists to
/// remove, which is why the note below is pinned to this shape specifically.
pub fn write_bundle_canonical(
    c: &mut dyn fjell_canon::Canon,
    name: &[u8],
    bundle_version: u32,
    sdk_api_rev: u32,
    catalog_version: u32,
    manifest_digest: &[u8; 16],
    binary_hash: &Digest32,
) {
    c.domain(BUNDLE_DOMAIN);
    c.var_bytes("name", name, "unlengthed");
    c.note(
        "name_length",
        "no length prefix: every field after `name` is fixed-width, so the \
         total stream length determines `name`'s own length without one",
    );
    c.u32_be("bundle_version", bundle_version);
    c.u32_be("sdk_api_rev", sdk_api_rev);
    c.u32_be("catalog_version", catalog_version);
    c.bytes("manifest_digest", manifest_digest);
    c.bytes("binary_hash", &binary_hash.0);
}

fn compute_bundle_digest(
    name: &[u8],
    bundle_version: u32,
    sdk_api_rev: u32,
    catalog_version: u32,
    manifest_digest: &[u8; 16],
    binary_hash: &Digest32,
) -> Digest32 {
    // BUNDLE_DOMAIN + name (<= SERVICE_NAME_MAX) + 3 u32 (12) + 16 + 32.
    const MAX_LEN: usize = BUNDLE_DOMAIN.len() + SERVICE_NAME_MAX + 12 + 16 + 32;
    let mut sink = fjell_canon::BufSink::<MAX_LEN>::new();
    write_bundle_canonical(
        &mut sink,
        name,
        bundle_version,
        sdk_api_rev,
        catalog_version,
        manifest_digest,
        binary_hash,
    );
    Digest32::of(sink.bytes())
}

/// Re-compute and verify the bundle digest. Returns `true` if the header's
/// `bundle_digest` matches what is computed from its other header fields,
/// `binary_hash` included. The binary itself is **not** hashed or read here.
pub fn verify_bundle(bundle: &ServiceBundle) -> bool {
    let expected = compute_bundle_digest(
        bundle.header.service_name.as_bytes(),
        bundle.header.bundle_version,
        bundle.header.sdk_api_rev,
        bundle.header.catalog_version,
        &bundle.header.manifest_digest,
        &bundle.header.binary_hash,
    );
    expected.0 == bundle.header.bundle_digest.0
}

// ── Installer lifecycle check ─────────────────────────────────────────────────

/// Returns `true` if transitioning from `current` to `next` is a valid
/// lifecycle step of this crate's `BundleLifecycle` (not RFC v0.9-004 §7.1's states).
pub fn is_valid_lifecycle_transition(current: BundleLifecycle, next: BundleLifecycle) -> bool {
    use BundleLifecycle::*;
    matches!(
        (current, next),
        (Fetched, Verified)
            | (Verified, Committed)
            | (Committed, Running)
            | (Running, Confirmed)
            | (Running, RolledBack)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAKE_BINARY: &[u8] = b"ELF\x00hello-service-binary-payload";
    const FAKE_MANIFEST: [u8; 16] = [0xAB; 16];

    fn basic_bundle() -> ServiceBundle {
        build_bundle("fjell-example", 1, 1, 1, FAKE_MANIFEST, FAKE_BINARY).unwrap()
    }

    #[test]
    fn build_succeeds_with_valid_inputs() {
        let b = basic_bundle();
        assert_eq!(b.header.schema_version, BUNDLE_SCHEMA_VERSION);
        assert_eq!(b.header.service_name, "fjell-example");
        assert_eq!(b.header.bundle_version, 1);
    }

    #[test]
    fn verify_succeeds_on_fresh_bundle() {
        assert!(verify_bundle(&basic_bundle()));
    }

    #[test]
    fn verify_fails_after_binary_tamper() {
        let mut b = basic_bundle();
        b.binary[0] ^= 0xFF;
        // binary_hash in header still reflects original; recompute shows mismatch
        // (the installer would re-hash the binary before verify_bundle)
        // Here we manually corrupt the hash to test the path:
        b.header.binary_hash.0[0] ^= 0xFF;
        assert!(!verify_bundle(&b));
    }

    #[test]
    fn verify_fails_after_name_tamper() {
        let mut b = basic_bundle();
        b.header.service_name = "attacker-service".into();
        assert!(!verify_bundle(&b));
    }

    #[test]
    fn build_rejects_empty_name() {
        let e = build_bundle("", 1, 1, 1, FAKE_MANIFEST, FAKE_BINARY).unwrap_err();
        assert_eq!(e, BundleError::ServiceNameEmpty);
    }

    #[test]
    fn build_rejects_name_too_long() {
        let long = "x".repeat(SERVICE_NAME_MAX + 1);
        assert!(matches!(
            build_bundle(&long, 1, 1, 1, FAKE_MANIFEST, FAKE_BINARY),
            Err(BundleError::ServiceNameTooLong(_))
        ));
    }

    #[test]
    fn build_rejects_empty_binary() {
        let e = build_bundle("svc", 1, 1, 1, FAKE_MANIFEST, &[]).unwrap_err();
        assert_eq!(e, BundleError::BinaryEmpty);
    }

    #[test]
    fn digest_is_deterministic() {
        let a = basic_bundle();
        let b = basic_bundle();
        assert_eq!(a.header.bundle_digest.0, b.header.bundle_digest.0);
    }

    #[test]
    fn digest_changes_with_version() {
        let a = build_bundle("svc", 1, 1, 1, FAKE_MANIFEST, FAKE_BINARY).unwrap();
        let b = build_bundle("svc", 2, 1, 1, FAKE_MANIFEST, FAKE_BINARY).unwrap();
        assert_ne!(a.header.bundle_digest.0, b.header.bundle_digest.0);
    }

    /// RFC-0.35-004 R2: digests captured from the unmodified encoder, before
    /// the first edit, for a short and a long `name` (the long one at
    /// exactly `SERVICE_NAME_MAX` -- the unlengthed-name safety argument's
    /// own stress case). If any digest here ever changes, that is a format
    /// change in the attestation path, and no line should make one.
    #[test]
    fn golden_digests_from_the_unmodified_encoder_rfc_0_35_004_r2() {
        let short = build_bundle("fjell-example", 3, 7, 11, FAKE_MANIFEST, FAKE_BINARY).unwrap();
        assert_eq!(
            hex(&short.header.bundle_digest.0),
            "6dbb99f01748931219ac04e0c044a139e1d6be94858c21b629006cdeb4f9a2df"
        );

        let long_name = "x".repeat(SERVICE_NAME_MAX);
        let long = build_bundle(&long_name, 3, 7, 11, FAKE_MANIFEST, FAKE_BINARY).unwrap();
        assert_eq!(
            hex(&long.header.bundle_digest.0),
            "4695103a1af29dd0ce0ada5fe6d744f819ad3f18a3025e7e80bba35b62fcbc10"
        );

        // The stronger golden for the short case: not just "hashes the
        // same" but "wrote the same bytes", reconstructed here exactly as
        // compute_bundle_digest's own body does, captured once before the
        // encoder moves.
        let mut raw = Vec::new();
        raw.extend_from_slice(BUNDLE_DOMAIN);
        raw.extend_from_slice(b"fjell-example");
        raw.extend_from_slice(&3u32.to_be_bytes());
        raw.extend_from_slice(&7u32.to_be_bytes());
        raw.extend_from_slice(&11u32.to_be_bytes());
        raw.extend_from_slice(&FAKE_MANIFEST);
        raw.extend_from_slice(&short.header.binary_hash.0);
        assert_eq!(raw.len(), 88, "GOLDEN raw byte length");
        assert_eq!(
            Digest32::of(&raw),
            short.header.bundle_digest,
            "GOLDEN raw bytes hash to the same digest"
        );
    }

    fn hex(d: &[u8]) -> String {
        d.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn lifecycle_valid_transitions() {
        use BundleLifecycle::*;
        assert!(is_valid_lifecycle_transition(Fetched, Verified));
        assert!(is_valid_lifecycle_transition(Verified, Committed));
        assert!(is_valid_lifecycle_transition(Committed, Running));
        assert!(is_valid_lifecycle_transition(Running, Confirmed));
        assert!(is_valid_lifecycle_transition(Running, RolledBack));
    }

    #[test]
    fn lifecycle_invalid_transitions() {
        use BundleLifecycle::*;
        assert!(!is_valid_lifecycle_transition(Fetched, Committed));
        assert!(!is_valid_lifecycle_transition(Confirmed, Running));
        assert!(!is_valid_lifecycle_transition(RolledBack, Confirmed));
    }

    #[test]
    fn lifecycle_roundtrip() {
        for n in 0x01..=0x06u8 {
            assert!(BundleLifecycle::from_u8(n).is_some());
        }
        assert!(BundleLifecycle::from_u8(0x00).is_none());
        assert!(BundleLifecycle::from_u8(0x07).is_none());
    }
}
