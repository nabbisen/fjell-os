//! What `init` decides that can be decided without a boot: a host test runs it (RFC-0.54-001).
#![no_std]
#![forbid(unsafe_code)]
#[cfg(test)]
extern crate std;

pub mod attestation;
pub mod boot_control;
pub mod boot_status;
pub mod broker;
#[cfg(test)]
mod rig;
pub mod store_boot;
