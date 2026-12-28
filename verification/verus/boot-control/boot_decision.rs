// Verus proof: the decision the boot makes over the two boot-control copies, and the write-back that follows.
// RFC-v0.17-004 (the first model), rewritten by RFC-0.57-006 D2. Pilot target "boot-control".
//
// MAPS TO real Fjell code:
//   crates/formats/fjell-upgrade-format/src/lib.rs :: decide_bcb        (what two copies mean; `select_bcb_sectors` decodes and calls it)
//   crates/formats/fjell-upgrade-format/src/lib.rs :: BcbSectorFault::other_copy      (whether the copy that is not newest may be written)
//   crates/formats/fjell-upgrade-format/src/boot_state.rs :: raise_generation        (the generation raised, refused at the top)
//   crates/services/fjell-bootctl/src/write_back.rs :: write_back        (the other mirror first, then the newest)
//
// WHAT IS PROVED (RFC-0.57-006 D2), over the code's own `u64`:
//   1. A new block is created only when both copies were read and both are damaged -- never over a foreign or an unreadable copy.
//   2. A lone block is used, whatever the other copy is; between two blocks the higher generation wins, and A wins a tie.
//   3. A write-back is permitted only when the other copy is a block or damaged -- never over a foreign or unreadable one (RFC-0.57-005 D4).
//   4. At the top of the range the generation is refused, not wrapped.
//   5. **From any state the disk can be in** that the decision calls usable and whose other copy may be written, a write-back stopped or torn
//      at any point leaves a usable copy no older than the last completed one -- and the very same state is again one the next write-back
//      starts from. The proof does not start from a healthy pair: that assumption is how E-175 passed.
//
// WHAT TIES THE PROOF TO THE CODE:
//   1-3: `crates/formats/fjell-upgrade-format/tests/mirror_conformance.rs`, which drives `decide_bcb` over every combination (four kinds of
//        copy on each side, three orders, both ends of the `u64` range) against a table written from this specification, and
//        `select_bcb_sectors` over the same table; the write permission of every fault (`BcbSectorFault::other_copy`). That the permission is
//        then obeyed -- neither mirror written, both reasons, both mirrors -- is `nothing_is_written_when_the_other_copy_must_not_be` in
//        `crates/services/fjell-bootctl/src/tests_write_back.rs`.
//   4:   the same file, `raise_generation` at `u64::MAX`.
//   5:   `no_sequence_of_six_interrupted_write_backs_loses_the_copy_or_goes_back_a_generation` and its three siblings in
//        `crates/services/fjell-bootctl/src/tests_interruptions.rs`: 15,625 sequences of six write-backs, each ended by one of five fates
//        (completes, stops before either write, tears either write), over a real `storaged`. The order in `write_back` that this proof
//        assumes is "the mirror that is not the newest, then the newest" -- `first_written` below.
//
// ASSUMPTIONS:
//   A1. Validity (magic + CRC) is already established by `decode`; the CRC and byte layout are out of scope (property tests cover them).
//   A2. A write that is stopped leaves the mirror as it was; a write that is torn leaves it **damaged** (a torn sector fails its checksum).
//       A write that completes leaves a block at the new generation.
//       A device that reports a half-written sector as **unreadable** is outside this: the good copy is still not touched, but the next
//       boot then finds an unread copy, may not write over it (3), and records nothing until someone deals with it.
//   A3. **A write that lands late is outside this model.** A write the device refused, and that reaches the disk afterwards, is a fourth fate
//       the model does not have; the code tolerates it (`write_back.rs`, "late-write tolerance") and a host test holds that
//       (`a_refused_write_that_lands_late_is_overtaken_by_the_next_write_back`), and this proof does not.
//   A4. One write-back is modelled; "any state an interruption can leave" is every state, so a sequence is the lemma applied again.

use vstd::prelude::*;

verus! {

/// What one mirror gave: a block with its generation, or why it gave none.
pub enum Copy {
    Block(u64),
    Damaged,
    Foreign,
    Unread,
}

pub enum Answer {
    UseA,
    UseB,
    /// A new block may be created.
    Create,
    /// No block to use, and none may be written.
    WriteNothing,
}

pub enum Mirror {
    A,
    B,
}

/// Mirrors `decide_bcb`.
pub open spec fn decide(a: Copy, b: Copy) -> Answer {
    match (a, b) {
        (Copy::Block(ga), Copy::Block(gb)) => if gb > ga { Answer::UseB } else { Answer::UseA },
        (Copy::Block(_), _) => Answer::UseA,
        (_, Copy::Block(_)) => Answer::UseB,
        (Copy::Damaged, Copy::Damaged) => Answer::Create,
        _ => Answer::WriteNothing,
    }
}

// ── 1. creation ──────────────────────────────────────────────────────────────

// BCB-VERUS-001: a new block is created only when both copies are damaged.
proof fn create_only_when_both_damaged(a: Copy, b: Copy)
    requires decide(a, b) == Answer::Create,
    ensures a == Copy::Damaged, b == Copy::Damaged,
{
}

// BCB-VERUS-002: and always then -- so the answer is exactly "both damaged".
proof fn both_damaged_creates(a: Copy, b: Copy)
    requires a == Copy::Damaged, b == Copy::Damaged,
    ensures decide(a, b) == Answer::Create,
{
}

// BCB-VERUS-003: never over a foreign copy, nor an unreadable one.
proof fn never_create_over_foreign_or_unread(a: Copy, b: Copy)
    requires a == Copy::Foreign || a == Copy::Unread || b == Copy::Foreign || b == Copy::Unread,
    ensures decide(a, b) != Answer::Create,
{
}

// ── 2. use ───────────────────────────────────────────────────────────────────

// BCB-VERUS-004: a lone block is used, whatever the other copy is.
proof fn a_lone_block_is_used(a: Copy, b: Copy, g: u64)
    requires a == Copy::Block(g), !(b is Block),
    ensures decide(a, b) == Answer::UseA,
{
}

proof fn a_lone_block_is_used_b(a: Copy, b: Copy, g: u64)
    requires b == Copy::Block(g), !(a is Block),
    ensures decide(a, b) == Answer::UseB,
{
}

// BCB-VERUS-005: between two blocks the higher generation wins.
proof fn higher_generation_b_wins(ga: u64, gb: u64)
    requires gb > ga,
    ensures decide(Copy::Block(ga), Copy::Block(gb)) == Answer::UseB,
{
}

proof fn higher_generation_a_wins(ga: u64, gb: u64)
    requires ga > gb,
    ensures decide(Copy::Block(ga), Copy::Block(gb)) == Answer::UseA,
{
}

// BCB-VERUS-006: and A wins a tie.
proof fn a_wins_a_tie(g: u64)
    ensures decide(Copy::Block(g), Copy::Block(g)) == Answer::UseA,
{
}

// BCB-VERUS-007: every pair of copies gets one of the four answers (the match is exhaustive; stated so that it is read).
proof fn the_decision_is_total(a: Copy, b: Copy)
    ensures
        decide(a, b) == Answer::UseA || decide(a, b) == Answer::UseB
        || decide(a, b) == Answer::Create || decide(a, b) == Answer::WriteNothing,
{
}

// ── 3. the write permission ──────────────────────────────────────────────────

/// Mirrors `BcbSectorFault::other_copy` and `Unwritable::of` in `bootctl`, and `init`'s handover (a block beside the selected one is
/// `MayBeWritten`): a copy that is a block or damaged may be written; one of another version, or one that could not be read, may not.
pub open spec fn may_be_written(c: Copy) -> bool {
    c is Block || c is Damaged
}

// BCB-VERUS-008: never over a foreign or unreadable copy.
proof fn never_write_over_foreign_or_unread(c: Copy)
    requires c == Copy::Foreign || c == Copy::Unread,
    ensures !may_be_written(c),
{
}

// ── 4. the top of the range ──────────────────────────────────────────────────

/// Mirrors `BootControlBlock::raise_generation` (`checked_add(1)`): refused at the top, never wrapped.
pub open spec fn raise(g: u64) -> Option<u64> {
    if g == u64::MAX { None } else { Some((g + 1) as u64) }
}

// BCB-VERUS-009: refused exactly at the top; below it, strictly greater, by one, without wrapping.
proof fn raise_refuses_at_the_top_and_never_wraps(g: u64)
    ensures
        (raise(g) is None) == (g == u64::MAX),
        raise(g) is Some ==> raise(g).unwrap() == g + 1 && raise(g).unwrap() > g,
{
}

// ── 5. the write-back ────────────────────────────────────────────────────────

pub struct Disk {
    pub a: Copy,
    pub b: Copy,
}

pub enum Fate {
    Completes,
    Stopped,
    Torn,
}

pub open spec fn at(d: Disk, m: Mirror) -> Copy {
    match m { Mirror::A => d.a, Mirror::B => d.b }
}

pub open spec fn other(m: Mirror) -> Mirror {
    match m { Mirror::A => Mirror::B, Mirror::B => Mirror::A }
}

pub open spec fn put(d: Disk, m: Mirror, c: Copy) -> Disk {
    match m {
        Mirror::A => Disk { a: c, b: d.b },
        Mirror::B => Disk { a: d.a, b: c },
    }
}

/// **The order**: the mirror that is not the newest first, then the newest. (Mutating this to `Mirror::A` -- A then B whatever is newest,
/// which is what 0.56.0 shipped -- is what makes `a_write_back_never_loses_the_copy` fail: acceptance criterion 3.)
pub open spec fn first_written(newest: Mirror) -> Mirror {
    other(newest)
}

/// The other one: the newest, under that order. (Written as "the one that is not the first" so that changing the first changes the pair.)
pub open spec fn second_written(newest: Mirror) -> Mirror {
    other(first_written(newest))
}

/// What a write does to the mirror it is made to (assumption A2).
pub open spec fn written(c: Copy, fate: Fate, generation: u64) -> Copy {
    match fate {
        Fate::Completes => Copy::Block(generation),
        Fate::Stopped => c,
        Fate::Torn => Copy::Damaged,
    }
}

/// One write-back at `generation`, with the fates of its two writes. The second is made only when the first completed (the code stops at
/// the first failure). Returns the disk after, and which mirror the owner then holds as the newest (it changes only on a completed write).
pub open spec fn write_back(d: Disk, newest: Mirror, generation: u64, f1: Fate, f2: Fate) -> (Disk, Mirror) {
    let first = first_written(newest);
    let d1 = put(d, first, written(at(d, first), f1, generation));
    if f1 != Fate::Completes {
        (d1, newest)
    } else {
        let second = second_written(newest);
        let d2 = put(d1, second, written(at(d1, second), f2, generation));
        (d2, if f2 == Fate::Completes { second } else { first })
    }
}

/// The generation of a mirror that holds a block, or 0.
pub open spec fn generation_of(c: Copy) -> u64 {
    match c { Copy::Block(g) => g, _ => 0 }
}

/// **The state a write-back starts from, held by the owner**: the newest mirror holds a block at `g`, and the other holds a block no higher,
/// or is damaged (the other copy may be written, 3). It is not "a healthy pair": the other may be damaged, and may hold an older block.
pub open spec fn starts_from(d: Disk, newest: Mirror, g: u64) -> bool {
    at(d, newest) == Copy::Block(g)
    && (at(d, other(newest)) is Damaged
        || (at(d, other(newest)) is Block && generation_of(at(d, other(newest))) <= g))
}

// BCB-VERUS-010: **from any state the disk can be in**, the decision's answer is a state a write-back starts from. Given a disk the decision
// calls usable, whose other copy may be written, the owner (`init` handed it the selected mirror) holds a mirror that satisfies `starts_from`.
proof fn what_the_decision_selects_is_a_state_a_write_back_starts_from(d: Disk)
    requires
        decide(d.a, d.b) == Answer::UseA || decide(d.a, d.b) == Answer::UseB,
        may_be_written(at(d, other(selected(d)))),
    ensures
        starts_from(d, selected(d), generation_of(at(d, selected(d)))),
{
    match (d.a, d.b) {
        (Copy::Block(ga), Copy::Block(gb)) => {
            if gb > ga {
                assert(starts_from(d, Mirror::B, gb));
            } else {
                assert(starts_from(d, Mirror::A, ga));
            }
        },
        (Copy::Block(ga), _) => {
            assert(starts_from(d, Mirror::A, ga));
        },
        (_, Copy::Block(gb)) => {
            assert(starts_from(d, Mirror::B, gb));
        },
        _ => {},
    }
}

// BCB-VERUS-011: **a write-back, stopped or torn at any point, leaves a usable copy no older than the last completed one**; and the state it
// leaves is again one a write-back starts from. For any such state, any generation above it, and any fates of the two writes.
proof fn a_write_back_never_loses_the_copy(d: Disk, newest: Mirror, g: u64, generation: u64, f1: Fate, f2: Fate)
    requires
        starts_from(d, newest, g),
        generation > g,
    ensures
        ({
            let (d2, n2) = write_back(d, newest, generation, f1, f2);
            // a block remains at the newest mirror the owner holds, and the decision uses a block:
            &&& (decide(d2.a, d2.b) == Answer::UseA || decide(d2.a, d2.b) == Answer::UseB)
            // no older than what was there, and exactly the new one once the first write completed:
            &&& (decide(d2.a, d2.b) == Answer::UseA ==> generation_of(d2.a) >= g)
            &&& (decide(d2.a, d2.b) == Answer::UseB ==> generation_of(d2.b) >= g)
            &&& (f1 == Fate::Completes ==> best(d2) == generation)
            &&& (f1 != Fate::Completes ==> best(d2) == g)
            // and the owner's newest mirror holds the best, and the state is one a write-back starts from again:
            &&& starts_from(d2, n2, best(d2))
        }),
{
}

/// The mirror the decision uses (`init` hands it to `bootctl` as the newest).
pub open spec fn selected(d: Disk) -> Mirror {
    if decide(d.a, d.b) == Answer::UseA { Mirror::A } else { Mirror::B }
}

/// The generation the decision would use, or 0.
pub open spec fn best(d: Disk) -> u64 {
    match decide(d.a, d.b) {
        Answer::UseA => generation_of(d.a),
        Answer::UseB => generation_of(d.b),
        _ => 0,
    }
}

} // verus!
