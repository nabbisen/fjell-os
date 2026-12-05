//! RFC-0.55-002 item C: the boot-control generation has no ordering outside its crate, and the block's bytes did not move.
//!
//! Three kinds of check, and what each can and cannot see is said where it is made:
//!
//! 1. **Compile-checked**: `BcbGeneration` is not `PartialOrd` or `Ord`, not `PartialOrd<u64>`. Adding any of them makes this file fail to
//!    *build*, which is the intended result and is not a failing test. (That the macro can say no is shown by running it on a type that
//!    has the trait, in the mutation record, not by a test here that would supply its own evidence.)
//! 2. **A source tripwire**, declared as one (RFC-0.55-001 A2-4): an inherent accessor, a `pub` field, a conversion to or from `u64`. A trait
//!    cannot be asked about these; the source is read. A spelling this does not match is not caught.
//! 3. **Behaviour**: the encoded bytes of blocks, recorded **before** the type existed.

use fjell_upgrade_format::{
    BCB_BYTES, BcbDamage, BcbFault, BcbGeneration, BootControlBlock, SlotInfo, SlotState,
};

// ── 1. Compile-checked absence ────────────────────────────────────────────────────────────────────────────────────

/// `T::some_item()` is ambiguous -- an error -- exactly when `T` implements the trait, so a type that gains it fails the build here.
///
/// **If a line below stops compiling, read it as the assertion firing, not as a type-inference problem.**
/// The compiler reports `E0283: type annotations needed`, which is how the trick surfaces and says nothing
/// about ordering; the `assert_not!` line in the error names which bound was added. The failure means
/// someone gave `BcbGeneration` an ordering or a conversion it must not have, and the fix is to remove
/// that -- never to annotate a type here (RFC-0.55-002 Amendment 2, C-17, which required this
/// note because a build failure whose message points at the wrong problem is one a reader will fix wrongly).
macro_rules! assert_not {
    ($ty:ty: $bound:path) => {
        const _: fn() = || {
            trait AmbiguousIfImpl<A> {
                fn some_item() {}
            }
            impl<T: ?Sized> AmbiguousIfImpl<()> for T {}
            impl<T: ?Sized + $bound> AmbiguousIfImpl<u8> for T {}
            let _ = <$ty as AmbiguousIfImpl<_>>::some_item;
        };
    };
}

assert_not!(BcbGeneration: PartialOrd);
assert_not!(BcbGeneration: Ord);
assert_not!(BcbGeneration: PartialOrd<u64>);
assert_not!(BcbGeneration: Into<u64>);
assert_not!(BcbGeneration: Default);
assert_not!(u64: Into<BcbGeneration>);

#[test]
fn equality_with_a_literal_is_allowed_and_ordering_is_not_spelt() {
    let mut b = BootControlBlock::new(7);
    b.seal();
    assert!(b.generation == 7);
    assert_eq!(b.generation.to_string(), "7");
}

// ── 2. The source tripwire ────────────────────────────────────────────────────────────────────────────────────────

/// The crate's own source, up to the first test module.
fn production_source() -> String {
    let all = include_str!("../src/lib.rs");
    all[..all.find("#[cfg(test)]\nmod tests").expect("a test module")].to_string()
}

/// **A tripwire, not a proof.** It refuses the spellings it knows: a `pub` field, an inherent `impl BcbGeneration`, a conversion from or
/// to `u64`, a derive of anything but the five. What it cannot see is a spelling nobody thought of.
#[test]
fn the_type_has_no_accessor_constructor_or_public_field() {
    let src = production_source();
    assert_eq!(
        src.matches("pub struct BcbGeneration(u64);").count(),
        1,
        "the field is private"
    );
    assert!(!src.contains("pub struct BcbGeneration(pub"));
    let at = src.find("pub struct BcbGeneration").unwrap();
    let derives = src[..at]
        .lines()
        .rev()
        .find(|l| l.starts_with("#[derive"))
        .unwrap();
    assert_eq!(derives, "#[derive(Clone, Copy, Debug, PartialEq, Eq)]");
    // Every `impl` that names the type, and no other: Display and equality with a literal.
    let impls: Vec<&str> = src
        .lines()
        .filter(|l| l.trim_start().starts_with("impl") && l.contains("BcbGeneration"))
        .map(str::trim)
        .collect();
    assert_eq!(
        impls,
        [
            "impl core::fmt::Display for BcbGeneration {",
            "impl PartialEq<u64> for BcbGeneration {"
        ],
        "an inherent impl, a From or an Into would give a caller the number or a way to make one"
    );
    // Nothing returns the number outside the crate's own comparison and codec.
    assert_eq!(src.matches("-> BcbGeneration").count(), 0);
}

// ── 3. The bytes ──────────────────────────────────────────────────────────────────────────────────────────────────

/// Encodings taken **before** the field's type changed (at `1660a89`, by the same call), so these are expected values, not outputs of
/// the code under test. Changing one of these arrays is the signal that the format moved.
const FRESH: [u8; BCB_BYTES] = [
    70, 74, 66, 79, 79, 84, 0, 0, 3, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 1, 1, 0, 0, 0, 0, 0, 0,
    0, 1, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 3, 45, 58, 161, 165,
];
const HIGH: [u8; BCB_BYTES] = [
    70, 74, 66, 79, 79, 84, 0, 0, 3, 0, 250, 255, 255, 255, 255, 255, 255, 255, 0, 0, 255, 1, 250,
    255, 255, 255, 255, 255, 255, 255, 1, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 3, 176, 222, 62,
    229,
];
/// Every field distinct, slot B a candidate.
const BUSY: [u8; BCB_BYTES] = [
    0x46, 0x4a, 0x42, 0x4f, 0x4f, 0x54, 0x00, 0x00, 0x03, 0x00, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03,
    0x02, 0x01, 0x00, 0x00, 0x01, 0x01, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0x01, 0x03,
    0x03, 0x02, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe, 0x00, 0x07, 0x02, 0x60, 0xca, 0x07,
    0xe8,
];

fn busy() -> BootControlBlock {
    let mut b = BootControlBlock::new(0x0102_0304_0506_0708);
    b.slot_b = SlotInfo {
        state: SlotState::Candidate,
        image_generation: !0x0102_0304_0506_0708,
        confirmed: 0,
        tries_allowed: 7,
        remaining_tries: 2,
    };
    b.candidate_slot = 1;
    b.seal();
    b
}

#[test]
fn the_bytes_of_a_fresh_a_high_and_a_busy_block_are_those_written_before_the_newtype() {
    let mut fresh = BootControlBlock::new(1);
    fresh.seal();
    let mut high = BootControlBlock::new(u64::MAX - 5);
    high.seal();
    assert_eq!(fresh.encode(), FRESH);
    assert_eq!(high.encode(), HIGH);
    assert_eq!(busy().encode(), BUSY);
    // ...and they read back to the same blocks.
    for (bytes, block) in [(FRESH, fresh), (HIGH, high), (BUSY, busy())] {
        assert_eq!(BootControlBlock::decode(&bytes), Ok(block));
    }
}

#[test]
fn a_corrupt_block_is_still_refused_as_damaged() {
    let mut bytes = FRESH;
    bytes[11] ^= 0x01; // inside `generation`
    assert_eq!(
        BootControlBlock::decode(&bytes),
        Err(BcbFault::Damaged(BcbDamage::BadCrc))
    );
}

#[test]
fn the_size_and_layout_did_not_move() {
    assert_eq!(BCB_BYTES, 49);
    assert_eq!(core::mem::size_of::<BootControlBlock>(), 88);
    assert_eq!(core::mem::align_of::<BootControlBlock>(), 8);
    assert_eq!(core::mem::size_of::<BcbGeneration>(), 8);
    assert_eq!(core::mem::align_of::<BcbGeneration>(), 8);
}
