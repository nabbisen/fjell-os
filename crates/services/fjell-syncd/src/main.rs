//! syncd -- the snapshot-sync service (RFC v0.7-004). **It does nothing yet.**
//!
//! What exists of it is the envelope format, in `fjell-snapshot-format`: the digest of an envelope, the limit on a record's body, the conflict domain a
//! record without one is given. This service uses none of it. There is no import endpoint, no replay cache, no merge rule and no signature check in it
//! (E-197: it used to print that each of those was ready or verified; none of them exists). It says that it started and that it does nothing, and exits;
//! `docs/src/releasing/v1-limitations.md` row 48 describes the same.
//!
//! The four checks it used to make at every boot on an envelope it had built itself are tests of the format library, and are held by host tests there
//! (`fjell-snapshot-format`): `snapshot_digest_nonzero`, `digest_full_capacity_no_panic`, `body_len_over_max_rejected`, `v1_default_is_foreign_authoritative`.
#![no_std]
#![no_main]
mod rt;
use fjell_syscall::{sys_debug_writeln, sys_exit};

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("syncd: started; it does nothing yet (snapshot sync is not implemented)");
    sys_exit(0)
}
