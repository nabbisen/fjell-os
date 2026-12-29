//! verifyd — Signature verification service for Fjell OS.
//!
//! v0.3.0-alpha.1: registers a `DevelopmentTrustProvider`, initialises a dev
//! `Keyring` with a `DevDigest32` anchor, and verifies signatures via
//! `DevSignatureProvider` (RFC v0.3-002 §5.3).
#![no_std]
#![no_main]
mod rt;

use fjell_syscall::{sys_debug_writeln, sys_exit};

use fjell_keyring::KeyPurpose;
use fjell_keyring::algorithm::SignatureAlgorithm;
use fjell_keyring::anchor::{AuthorityClass, TrustAnchor};
use fjell_keyring::dev_provider::DevSignatureProvider;
use fjell_keyring::epoch::KeyEpoch;
use fjell_keyring::keyring::Keyring;
use fjell_keyring::provider::SignatureProvider;

use fjell_trust_provider::descriptor::TrustProviderDescriptor;
use fjell_trust_provider::development::DevelopmentTrustProvider;
use fjell_trust_provider::ids::TrustProviderId;
use fjell_trust_provider::profile::{
    TrustProfile, TrustProviderCapabilities, TrustProviderKind, TrustProviderState,
};
use fjell_trust_provider::registry::ProviderRegistry;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_debug_writeln("verifyd: panic");
    sys_exit(1);
}

// ── IPC tags ─────────────────────────────────────────────────────────────────

mod proto {
    // RFC-0.28-001: the old READY tag (0x0001, which happened to already
    // equal `tags::SERVICE_READY`) is gone — `send_ready` below now sends
    // the shared `tags::SERVICE_READY` constant directly.
    //
    // RFC-0.35-001 R7: VERIFY/VERIFY_OK/VERIFY_FAIL moved to
    // `fjell_service_api::tags` — `neg-test` is the first real caller, and
    // it reads the same declaration this dispatch matches on, not a second
    // hand-kept copy of the same three numbers.
    pub use fjell_service_api::tags::{VERIFY, VERIFY_FAIL, VERIFY_OK};
    pub const ERR: u16 = fjell_service_api::tags::REFUSED;
}

// ── IPC helpers ─────────────────────────────────────────────────────────────

const EP_SLOT: u32 = 0;

fn send_ready() {
    // RFC-0.28-001: sends to the dedicated, unconditionally-installed
    // readiness slot (service-manager's own object), not `EP_SLOT` — slot
    // 0 is this service's own identity endpoint (`recv_call` below), which
    // happens to default to the same "shared" object 0 that auditd and
    // bootctl also default to for their own, unrelated protocols. That
    // collision is unrelated to readiness and is not addressed here (out
    // of this RFC's scope); readiness itself no longer goes anywhere near
    // it.
    // RFC-0.28-002: was a hand-rolled asm block; now the audited wrapper.
    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
}

fn recv_call() -> (u16, usize, usize) {
    // RFC-0.28-002: was a hand-rolled `IpcRecv` asm block missing the `a6`
    // clobber (the exact bug RFC-0.28-001 hit); `sys_ipc_recv_msg` is a
    // correct superset — `w2`/`w3`/sender discarded, not needed here.
    match fjell_syscall::sys_ipc_recv_msg(EP_SLOT) {
        Ok((t, w0, w1, _w2, _w3, _sender)) => (t, w0, w1),
        Err(_) => (0, 0, 0),
    }
}

fn reply(tag: u16) {
    // RFC-0.28-002: was a hand-rolled asm block; now the audited wrapper.
    let _ = fjell_syscall::sys_ipc_reply(tag);
}

// ── Trust-provider / keyring init ────────────────────────────────────────────

const VERIFYD_PROVIDER_ID: TrustProviderId = TrustProviderId::new(0x03);
// RFC-v0.17-001 (Accepted): the dev anchor is embedded at build time from
// `provision/dev-trust-anchor.key` (written only by
// `cargo xtask provision-dev --allow-tofu-provision`). An unprovisioned
// build embeds the legacy all-zero dev key and logs a loud warning at
// startup — silent default TOFU is prohibited.
include!(concat!(env!("OUT_DIR"), "/dev_anchor.rs"));

fn dev_descriptor() -> TrustProviderDescriptor {
    TrustProviderDescriptor::new(
        VERIFYD_PROVIDER_ID,
        TrustProviderKind::Development,
        TrustProfile::FjellLocalV1,
        TrustProviderCapabilities::DEVELOPMENT_BASELINE,
        TrustProviderState::Active,
        1,
        *b"verifyd\0",
    )
}

fn init_keyring() -> Keyring {
    let mut keyring = Keyring::new();
    if let Some(anchor_rv) = TrustAnchor::new(
        KeyPurpose::ReleaseVerification,
        SignatureAlgorithm::DevDigest32,
        AuthorityClass::Genesis,
        KeyEpoch::ONE,
        &DEV_ANCHOR_KEY,
    ) {
        let _ = keyring.install(anchor_rv);
    }
    if let Some(anchor_as) = TrustAnchor::new(
        KeyPurpose::AttestationSigning,
        SignatureAlgorithm::DevDigest32,
        AuthorityClass::Genesis,
        KeyEpoch::ONE,
        &DEV_ANCHOR_KEY,
    ) {
        let _ = keyring.install(anchor_as);
    }
    keyring
}

// ── Verification ─────────────────────────────────────────────────────────────

/// Verify a dev `DevDigest32` signature.
///
/// `digest_lo` and `sig_lo` are the low-8-byte encodings of the full 32-byte
/// values; the upper bytes are zero-padded.  Full shared-memory transfer of
/// 32-byte digests lands in v0.3.0.
fn verify_dev(keyring: &Keyring, digest_lo: u64, sig_lo: u64) -> bool {
    let mut digest_b = [0u8; 32];
    let mut sig_b = [0u8; 32];
    digest_b[0..8].copy_from_slice(&digest_lo.to_le_bytes());
    sig_b[0..8].copy_from_slice(&sig_lo.to_le_bytes());

    let anchor = match keyring.anchors_for(KeyPurpose::ReleaseVerification).next() {
        Some(a) => a,
        None => return false,
    };

    DevSignatureProvider
        .verify(&anchor, &digest_b, &sig_b)
        .is_ok()
}

// ── Entry point ──────────────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    let _provider = DevelopmentTrustProvider::with_default_key(VERIFYD_PROVIDER_ID, 1);
    let mut registry = ProviderRegistry::new();
    let _ = registry.register(dev_descriptor());
    registry.enter_enforcing();
    let keyring = init_keyring();
    sys_debug_writeln("verifyd: keyring wired (dev, ReleaseVerification + AttestationSigning)");

    send_ready();
    if !DEV_ANCHOR_PROVISIONED {
        // RFC-v0.17-001: the unprovisioned state must be loud, never silent.
        sys_debug_writeln(
            "verifyd: WARNING unprovisioned dev trust anchor (legacy all-zero dev key); run `cargo xtask provision-dev --allow-tofu-provision` (dev/QEMU profile only)",
        );
    }
    sys_debug_writeln("verifyd ready");

    loop {
        let (tag_packed, w0, w1) = recv_call();
        let tag = tag_packed;
        match tag {
            proto::VERIFY => {
                if verify_dev(&keyring, w0 as u64, w1 as u64) {
                    reply(proto::VERIFY_OK);
                } else {
                    // RFC-0.35-001 R7: the deciding service's own output —
                    // `neg-test`'s read of the reply tag is the other half.
                    sys_debug_writeln("verifyd: signature verification failed, rejecting");
                    reply(proto::VERIFY_FAIL);
                }
            }
            _ => reply(proto::ERR),
        }
    }
}
