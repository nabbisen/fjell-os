//! verifyd — the service a signature check will live in. **It verifies nothing today.**
//!
//! On a boot it registers a `DevelopmentTrustProvider`, builds a development
//! `Keyring` with `DevDigest32` anchors, says so, says that it is ready, and **answers every
//! request `REFUSED`**. Nothing asks it to verify anything, and it has no request that does:
//! its one, `VERIFY`, compared the low 8 bytes of a digest and of a signature, zero-padded,
//! against a provider that signs 32, so it refused a genuine signature as well and two tests
//! passed on it (E-191; RFC-0.57-002 Amendment 4 removed it, on the owner's decision of
//! 2026-12-30). The next one is built with its caller, with real cryptography, and with a
//! genuine signature that is accepted as its control.
#![no_std]
#![no_main]
mod rt;

use fjell_syscall::{sys_debug_writeln, sys_exit};

use fjell_keyring::KeyPurpose;
use fjell_keyring::algorithm::SignatureAlgorithm;
use fjell_keyring::anchor::{AuthorityClass, TrustAnchor};
use fjell_keyring::epoch::KeyEpoch;
use fjell_keyring::keyring::Keyring;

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
    // RFC-0.57-002 Amendment 4: there is no request left to dispatch on, so
    // there is nothing here but the answer to all of them.
    pub const ERR: u16 = fjell_service_api::tags::REFUSED;
}

// ── IPC helpers ─────────────────────────────────────────────────────────────

const EP_SLOT: u32 = 0;

fn send_ready() {
    // RFC-0.28-001: sends to the dedicated, unconditionally-installed
    // readiness slot (service-manager's own object), not `EP_SLOT` — slot
    // 0 is this service's own identity endpoint (the receive loop below), which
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

// ── Entry point ──────────────────────────────────────────────────────────────

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    let _provider = DevelopmentTrustProvider::with_default_key(VERIFYD_PROVIDER_ID, 1);
    let mut registry = ProviderRegistry::new();
    let _ = registry.register(dev_descriptor());
    registry.enter_enforcing();
    // Held, and read by nothing: the anchors a later verification will check against.
    let _keyring = init_keyring();
    // ADR-0.57-002: the anchor is a development key, published in this project's source. Nothing reads the keyring, so nothing is checked with it.
    sys_debug_writeln(
        "verifyd: holds development trust anchors (public keys, in this project's source); nothing reads them",
    );

    send_ready();
    if !DEV_ANCHOR_PROVISIONED {
        // RFC-v0.17-001: the unprovisioned state must be loud, never silent.
        sys_debug_writeln(
            "verifyd: WARNING unprovisioned dev trust anchor (legacy all-zero dev key); run `cargo xtask provision-dev --allow-tofu-provision` (dev/QEMU profile only)",
        );
    }
    sys_debug_writeln("verifyd ready");
    sys_debug_writeln("verifyd: verifies nothing; every request is answered REFUSED");

    // RFC-0.57-008 F1: a receive that failed is `None` -- not label 0, words 0, sender 0.
    let mut rx = fjell_service_api::receive::Listener::new("verifyd");
    loop {
        if rx.recv(EP_SLOT).is_none() {
            continue;
        }
        // No request is served (RFC-0.57-002 Amendment 4): not a malformed one, not an unknown one, not the one that used to be.
        reply(proto::ERR);
    }
}
