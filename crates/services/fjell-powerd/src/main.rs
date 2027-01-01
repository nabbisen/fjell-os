//! Power / sustainability telemetry skeleton: it does nothing yet.
#![no_std]
#![no_main]
mod rt;
use fjell_syscall::{sys_debug_writeln, sys_exit};

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    // A skeleton: it observes nothing and optimises nothing; it says so and exits.
    sys_debug_writeln(
        "powerd: started; it does nothing yet (no power or sustainability telemetry is collected)",
    );
    sys_exit(0)
}
