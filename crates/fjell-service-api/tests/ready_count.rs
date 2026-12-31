//! `service-manager` waits for as many `SERVICE_READY` messages as there are images that send one (RFC-0.57-002 Amendment 8; E-197).
//!
//! `READY_ACCEPTED_THRESHOLD` was written down once, as ten, when ten images sent the message. `fleetd` came, and netd's send went, and the number was
//! right by luck: *ten of eleven*, then *ten of ten*. This test counts the senders in the tree and compares, so a service that starts or stops
//! announcing itself changes the count in the same commit, or fails here.
//!
//! A sender is an image (a name in `fjell_abi::service`'s `ImageId` table) whose `main.rs` sends `tags::SERVICE_READY` **in code** (comments are not
//! read: `attestd`'s header names the tag and sends it too, and a comment cannot send anything).

use std::fs;
use std::path::{Path, PathBuf};

use fjell_service_api::ready::READY_ACCEPTED_THRESHOLD;

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .to_path_buf()
}

/// The source with `//` comments blanked (a `//` inside a string literal is not in any file this reads).
fn code_only(src: &str) -> String {
    src.lines()
        .map(|l| match l.find("//") {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `fjell-secure-transportd` -> `SECURE_TRANSPORTD`.
fn image_const(dir: &str) -> String {
    dir.trim_start_matches("fjell-")
        .replace('-', "_")
        .to_ascii_uppercase()
}

/// Does this code **send** `SERVICE_READY` -- to the slot every image is given for it? (`service-manager` receives the tag and names it; it does not send it,
/// and `init` sends another tag over the same slot.) Whitespace is collapsed, so a call that rustfmt wrapped is the same call.
fn sends_service_ready(code: &str) -> bool {
    let flat = code.split_whitespace().collect::<Vec<_>>().join(" ");
    [
        "fjell_service_api::tags::SERVICE_READY",
        "tags::SERVICE_READY",
    ]
    .iter()
    .any(|tag| flat.contains(&format!("SERVICE_READY_SEND_SLOT, {tag}")))
}

fn senders() -> Vec<String> {
    let abi = fs::read_to_string(crates_dir().join("fjell-abi/src/service.rs"))
        .expect("fjell-abi/src/service.rs");
    let mut found = Vec::new();
    for group in ["services", "drivers"] {
        for entry in fs::read_dir(crates_dir().join(group)).expect("a services directory") {
            let path = entry.expect("entry").path();
            let main = path.join("src/main.rs");
            if !main.is_file() {
                continue;
            }
            let dir = path.file_name().unwrap().to_string_lossy().to_string();
            let is_image = abi.contains(&format!("pub const {}: ImageId", image_const(&dir)));
            let src = code_only(&fs::read_to_string(&main).expect("main.rs"));
            if is_image && sends_service_ready(&src) {
                found.push(dir);
            }
        }
    }
    found.sort();
    found
}

#[test]
fn the_threshold_is_the_number_of_images_that_send_service_ready() {
    let s = senders();
    assert_eq!(
        s.len() as u32,
        READY_ACCEPTED_THRESHOLD,
        "READY_ACCEPTED_THRESHOLD is {READY_ACCEPTED_THRESHOLD}; the images that send SERVICE_READY are {}: {s:?}",
        s.len()
    );
}

#[test]
fn the_count_finds_what_it_is_about() {
    let s = senders();
    // Named, so that a walk that finds the wrong files cannot agree with the constant by accident.
    for must in [
        "fjell-fleetd",
        "fjell-attestd",
        "fjell-storaged",
        "fjell-neg-test",
    ] {
        assert!(
            s.iter().any(|d| d == must),
            "{must} sends SERVICE_READY and is not counted: {s:?}"
        );
    }
    // `netd` exits next and says so; `example-service` sends it and is not an image; `init` names the tag only in a comment.
    for not in [
        "fjell-netd",
        "fjell-example-service",
        "fjell-init",
        "fjell-service-manager",
    ] {
        assert!(!s.iter().any(|d| d == not), "{not} is not a sender: {s:?}");
    }
    assert_eq!(code_only("a // tags::SERVICE_READY"), "a ");
    assert!(sends_service_ready(
        "sys_ipc_send(\n    ready::SERVICE_READY_SEND_SLOT,\n    tags::SERVICE_READY,\n)"
    ));
    assert!(!sends_service_ready("if tag == tags::SERVICE_READY {"));
    assert!(!sends_service_ready(
        "send(SERVICE_READY_SEND_SLOT, tags::SM_REGISTER_REQUIRED)"
    ));
}
