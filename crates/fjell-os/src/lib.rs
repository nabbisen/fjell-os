#![no_std]
// docs.rs and `cargo doc` resolve neither relative paths nor the repository
// root, so the sidebar logo has to be an absolute URL.
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/nabbisen/fjell-os/0.56.0/assets/logo-256.png",
    html_favicon_url = "https://raw.githubusercontent.com/nabbisen/fjell-os/0.56.0/assets/favicon.svg"
)]
#![doc = include_str!("../README.md")]

/// The interface between the kernel and the programs, re-exported from [`fjell_abi`]: system call numbers, error codes, task and lease
/// identifiers, and the identifiers of the service images and their endpoints.
///
/// It is the only Fjell crate that is published beside this one. The kinds and rights of capabilities are not in it.
pub use fjell_abi as abi;
