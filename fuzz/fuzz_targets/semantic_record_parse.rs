// Fuzz target: semantic intent v1 decode and encode (RFC v0.6-003).
// Exercises: magic mismatch, truncation, unknown tags, bad sentinels.
//
// RFC-0.57-012 Part 2 (CHECK-022). It said *must round-trip* and ended in `let _ = decode(..)`, which asks nothing. Now:
//   1. whatever `decode` accepts, `encode` writes back as **the same bytes** (no byte of an accepted envelope is ignored, and nothing is accepted that
//      no encoder makes -- a required field that is absent was, and is now refused);
//   2. whatever `encode` writes, `decode` reads back as the same value.
#![no_main]
use fjell_semantic_v1::codec::{MAX_ENVELOPE_BYTES, MAX_FIELDS};
use fjell_semantic_v1::schema::FieldKind;
use fjell_semantic_v1::{FieldValue, decode, encode, lookup_tag};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // 1. What is accepted comes out the same.
    if let Ok(d) = decode(data) {
        let mut out = [0u8; MAX_ENVELOPE_BYTES];
        let n = encode(d.tag, d.created_tick, &d.fields[..d.field_count as usize], &mut out)
            .expect("a decoded envelope must encode again");
        assert_eq!(&out[..n], data, "decode accepted bytes that encode does not write back");
    }
    // 2. What is written is read back. The values come from the input, so they vary.
    if data.len() >= 2 {
        let tag = u16::from_le_bytes([data[0], data[1]]);
        if let Some(entry) = lookup_tag(tag) {
            let mut at = 2usize;
            let mut take = |n: usize| -> Vec<u8> {
                (0..n)
                    .map(|_| {
                        let b = data.get(at).copied().unwrap_or(0);
                        at += 1;
                        b
                    })
                    .collect()
            };
            let mut fields = [FieldValue::Absent; MAX_FIELDS];
            for (i, fd) in entry.schema.fields.iter().enumerate() {
                fields[i] = match fd.kind {
                    FieldKind::U8 => FieldValue::U8(take(1)[0]),
                    FieldKind::U16 => FieldValue::U16(u16::from_le_bytes(take(2).try_into().unwrap())),
                    FieldKind::U32 => FieldValue::U32(u32::from_le_bytes(take(4).try_into().unwrap())),
                    FieldKind::U64 => FieldValue::U64(u64::from_le_bytes(take(8).try_into().unwrap())),
                    FieldKind::Bytes16 => FieldValue::Bytes16(take(16).try_into().unwrap()),
                    FieldKind::Bytes32 => FieldValue::Bytes32(take(32).try_into().unwrap()),
                };
            }
            let count = entry.schema.fields.len();
            let mut buf = [0u8; MAX_ENVELOPE_BYTES];
            let n = encode(tag, 7, &fields[..count], &mut buf).expect("every field is present");
            let d = decode(&buf[..n]).expect("what encode wrote must decode");
            assert_eq!((d.tag, d.created_tick), (tag, 7));
            assert_eq!(&d.fields[..count], &fields[..count], "decode(encode(x)) is not x");
        }
    }
});
