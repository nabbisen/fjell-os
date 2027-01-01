//! `SignatureProvider` trait.
//!
//! Algorithm-agnostic verification (and, for some purposes, signing) over
//! a `TrustAnchor` set.  Concrete providers live alongside the v0.3
//! development trust provider; `fjell-sig-ed25519` provides an Ed25519 one.

use crate::algorithm::SignatureAlgorithm;
use crate::anchor::TrustAnchor;
use crate::error::SigError;

/// Provider that knows how to verify (and optionally produce) signatures
/// for one or more `SignatureAlgorithm`s.
///
/// Both get the *raw payload*: nobody has put a domain separator in front of
/// it. So a provider adds its own, as `DevSignatureProvider` does. Without one,
/// a signature that was made for one use would count for another (CRYPTO-004).
pub trait SignatureProvider {
    /// True if this provider can verify signatures produced under `alg`.
    fn supports(&self, alg: SignatureAlgorithm) -> bool;

    /// Verify `signature` over `payload` using `anchor`.
    ///
    /// Returns `Ok(())` on success and `Err(SignatureVerifyFailed)` on
    /// any failure.  Other `SigError` codes report structural problems
    /// (algorithm mismatch, malformed signature length, etc.).
    fn verify(
        &self,
        anchor: &TrustAnchor,
        payload: &[u8],
        signature: &[u8],
    ) -> Result<(), SigError>;

    /// Optional signing path.  Default returns `SigError::ReleaseModeViolation`
    /// to make "I don't sign here" the safer default.
    fn sign(
        &self,
        _anchor: &TrustAnchor,
        _payload: &[u8],
        _out: &mut [u8; 64],
    ) -> Result<usize, SigError> {
        Err(SigError::ReleaseModeViolation)
    }
}
