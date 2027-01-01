// Fuzz target: the message `init` hands `bootctl` at the start (RFC-0.57-012 Part 2, CHECK-022).
// Anything `BootHandover::decode` accepts, `encode` writes back as exactly those bytes, and nothing else.
#![no_main]
use fjell_upgrade_format::BootHandover;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(handover) = BootHandover::decode(data) {
        let (bytes, used) = handover.encode();
        assert_eq!(
            &bytes[..used],
            data,
            "decode accepted bytes that encode does not write back"
        );
    }
});
