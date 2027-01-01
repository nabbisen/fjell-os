//! Fjell OS — stable kernel / user-space ABI.
//!
//! Always `no_std`; usable from the kernel, user-space services and `std` host tools alike.

#![no_std]

pub mod boot;
pub mod error;
pub mod lease;
pub mod mmio;
pub mod service;
pub mod spawn;
pub mod syscall;
pub mod task;
