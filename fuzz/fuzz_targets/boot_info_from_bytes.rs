// Fuzz target: the record the kernel hands `init` at the start (RFC-0.57-012 Part 2, CHECK-022).
// `BootInfo::from_bytes` ignores bytes past the record (a later version appends fields), so what it accepts is the record's first `WIRE_BYTES` bytes,
// and `to_bytes` must write those back.
#![no_main]
use fjell_abi::boot::BootInfo;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(info) = BootInfo::from_bytes(data) {
        assert_eq!(
            &info.to_bytes()[..],
            &data[..BootInfo::WIRE_BYTES],
            "from_bytes accepted bytes that to_bytes does not write back"
        );
    }
});
