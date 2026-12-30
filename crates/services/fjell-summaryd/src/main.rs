//! summaryd -- the summary exporter (RFC v0.7-003). **It does nothing yet, and no image of it is built or started.**
//!
//! What exists of it is the summary format, in `fjell-summary-format`. This service reads no measurement chain and no release channel, builds no summary of
//! anything on the node and persists nothing (E-197: it used to build two summaries out of invented values -- a node id of sixteen `0x01` bytes, two
//! kinds counted once each, a channel called `default` -- and print that it had *emitted* them and *would persist* them). It says that it started and
//! that it does nothing, and exits.
//!
//! The rules it used to exercise on those invented values are the format library's, and are held by host tests there (`fjell-summary-format`):
//! `measurement_digest_is_nonzero`, `release_digest_is_nonzero`, `measurement_summary_rejects_duplicate_kind`, `release_summary_rejects_duplicate_channel`.
#![no_std]
#![no_main]
mod rt;
use fjell_syscall::{sys_debug_writeln, sys_exit};

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("summaryd: started; it does nothing yet (summaries are not exported)");
    sys_exit(0)
}
