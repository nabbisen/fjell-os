//! Config daemon.
//!
//! Validates the embedded bootstrap manifest at startup and serves config requests
//! over its IPC endpoint.  The "manifest" is a constant in this file (no
//! filesystem, no TOML is parsed); nothing reads its `restart` policy.

#![no_std]
#![no_main]
mod rt;

use fjell_service_api::receive::{Listener, Message};
use fjell_service_api::tags;
use fjell_syscall::{sys_exit, sys_ipc_reply, sys_ipc_reply4};

/// Embedded bootstrap service manifest (validated at startup by `validate_manifest`).
///
/// No TOML is parsed and there is no filesystem to read one from:
/// this is a Rust constant.
struct ServiceManifest {
    name: &'static str,
    #[allow(dead_code)]
    restart: RestartPolicy,
}
enum RestartPolicy {
    Never,
    OnFailure,
}

const BOOTSTRAP_MANIFEST: &[ServiceManifest] = &[
    ServiceManifest {
        name: "svc.cap-broker",
        restart: RestartPolicy::Never,
    },
    ServiceManifest {
        name: "svc.auditd",
        restart: RestartPolicy::Never,
    },
    ServiceManifest {
        name: "svc.svc-manager",
        restart: RestartPolicy::Never,
    },
    ServiceManifest {
        name: "svc.sample",
        restart: RestartPolicy::OnFailure,
    },
];

fn validate_manifest() -> bool {
    // Validate: no duplicate names, all names non-empty.
    for (i, a) in BOOTSTRAP_MANIFEST.iter().enumerate() {
        if a.name.is_empty() {
            return false;
        }
        for b in &BOOTSTRAP_MANIFEST[i + 1..] {
            if a.name == b.name {
                return false;
            }
        }
    }
    true
}

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    // Slot 0 is configd's own endpoint (`fjell_abi::service::CONFIGD_EP_OBJECT`,
    // RFC-0.41-002). It used to be the shared default every image was handed;
    // nothing sends to either.
    let ep = 0u32;

    // Validate manifest on startup
    let valid = validate_manifest();

    // Report the verdict (CONFIG_VALIDATED or CONFIG_INVALID) as a reply; no caller waits for it, and it is not the readiness signal
    if valid {
        let _ = sys_ipc_reply(tags::CONFIG_VALIDATED);
    } else {
        let _ = sys_ipc_reply(tags::CONFIG_INVALID);
        sys_exit(1);
    }

    // Serve config requests
    // RFC-0.57-008 F1: a receive that failed is `None` -- it has no caller to answer, and the listener says so once and yields.
    let mut rx = Listener::new("configd");
    loop {
        match rx.recv(ep) {
            Some(Message {
                label: tags::CONFIG_GET,
                ..
            }) => {
                // Return number of services in manifest
                let _ = sys_ipc_reply4(tags::CONFIG_GET, [BOOTSTRAP_MANIFEST.len(), 0, 0, 0]);
            }
            Some(Message {
                label: tags::SERVICE_SHUTDOWN,
                ..
            }) => break,
            // RFC-0.57-008 R2: a request this service does not know is refused (it was answered with label 0, which a service also used for *ok*).
            Some(_) => {
                let _ = sys_ipc_reply(tags::REFUSED);
            }
            None => {}
        }
    }

    sys_exit(0)
}
