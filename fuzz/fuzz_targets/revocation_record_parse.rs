#![no_main]
use fjell_keyring::revocation::RevocationRecord;
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    if let Some(rec) = RevocationRecord::from_bytes(data) {
        let wire = rec.to_bytes();
        // RFC-0.57-012 Part 2 (CHECK-022): what was accepted comes out **as the bytes it came from**. (The check was that a record re-encoded twice is
        // stable, which holds of a decoder that drops half of its input.)
        assert_eq!(&wire[..], &data[..RevocationRecord::WIRE_LEN], "decode accepted bytes that to_bytes does not write back");
        let again = RevocationRecord::from_bytes(&wire).expect("a re-encoded record must decode");
        assert_eq!(again.to_bytes(), wire, "decode(encode(x)) must be stable");
    }
});
