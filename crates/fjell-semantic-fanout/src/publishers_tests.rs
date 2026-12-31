//! Host tests for who may publish (RFC-0.57-012 D1, acceptance criteria 1 and 2).

use super::publishers::{Admission, Publishers};
use fjell_service_api::chunked::Reassembler;
use std::vec::Vec;

const INIT: u16 = 0;
const SAMPLE: u16 = 5;
const LIAR: u16 = 33;

fn table() -> Publishers<2> {
    Publishers::new([INIT, SAMPLE])
}

#[test]
fn a_program_in_the_table_is_a_publisher_with_its_own_place() {
    let mut t = table();
    assert_eq!(t.admit(INIT), Admission::Publisher(0));
    assert_eq!(t.admit(SAMPLE), Admission::Publisher(1));
    // and it stays one: nothing about asking again changes it
    assert_eq!(t.admit(INIT), Admission::Publisher(0));
}

#[test]
fn a_program_that_is_not_in_the_table_is_refused_and_said_once() {
    let mut t = table();
    assert_eq!(t.admit(LIAR), Admission::Refused { first: true });
    for _ in 0..10_000 {
        assert_eq!(
            t.admit(LIAR),
            Admission::Refused { first: false },
            "a program that is refused for ever must not fill the console"
        );
    }
}

#[test]
fn each_refused_program_is_said_once_for_itself() {
    let mut t = table();
    assert_eq!(t.admit(LIAR), Admission::Refused { first: true });
    assert_eq!(
        t.admit(LIAR + 1),
        Admission::Refused { first: true },
        "another program is another line"
    );
    assert_eq!(t.admit(LIAR), Admission::Refused { first: false });
    assert_eq!(t.admit(LIAR + 1), Admission::Refused { first: false });
    // an id above the ones that the kernel gives out is said once, as one
    assert_eq!(t.admit(4000), Admission::Refused { first: true });
    assert_eq!(t.admit(4001), Admission::Refused { first: false });
}

#[test]
fn a_refusal_does_not_say_a_publisher_is_refused_or_the_other_way_round() {
    let mut t = table();
    let _ = t.admit(LIAR);
    assert_eq!(
        t.admit(INIT),
        Admission::Publisher(0),
        "being refused is not remembered against a publisher"
    );
    // the empty table refuses everybody, `init` too: a table that has nobody in it is not a stream that lets everybody in
    let mut none = Publishers::<0>::new([]);
    assert_eq!(none.admit(INIT), Admission::Refused { first: true });
}

/// The framing of a message, as a publisher sends it: BEGIN with the length, a CHUNK for each 32 bytes, COMMIT.
fn parts(message: &[u8]) -> (usize, Vec<[usize; 4]>) {
    let chunks = message
        .chunks(32)
        .map(|c| {
            let mut padded = [0u8; 32];
            padded[..c.len()].copy_from_slice(c);
            let mut w = [0usize; 4];
            for (i, word) in w.iter_mut().enumerate() {
                *word = u64::from_le_bytes(padded[i * 8..i * 8 + 8].try_into().unwrap()) as usize;
            }
            w
        })
        .collect();
    (message.len(), chunks)
}

#[test]
fn two_publishers_that_send_their_parts_in_turn_both_arrive_whole() {
    // acceptance criterion 2: one buffer for everybody broke each message that was interleaved with another; one for each does not
    let mut t = table();
    let mut frames = [Reassembler::<256>::new(), Reassembler::<256>::new()];
    let a: Vec<u8> = (0..100).map(|i| i as u8).collect();
    let b: Vec<u8> = (0..70).map(|i| 200u8.wrapping_add(i as u8)).collect();
    let (la, ca) = parts(&a);
    let (lb, cb) = parts(&b);

    let ia = match t.admit(INIT) {
        Admission::Publisher(i) => i,
        other => panic!("{other:?}"),
    };
    let ib = match t.admit(SAMPLE) {
        Admission::Publisher(i) => i,
        other => panic!("{other:?}"),
    };
    frames[ia].begin(la).unwrap();
    frames[ib].begin(lb).unwrap();
    // their parts, in turn
    let mut ca = ca.into_iter();
    let mut cb = cb.into_iter();
    loop {
        let (x, y) = (ca.next(), cb.next());
        if x.is_none() && y.is_none() {
            break;
        }
        if let Some(w) = x {
            frames[ia].chunk(w[0], w[1], w[2], w[3]).unwrap();
        }
        if let Some(w) = y {
            frames[ib].chunk(w[0], w[1], w[2], w[3]).unwrap();
        }
    }
    assert_eq!(frames[ia].commit().unwrap(), &a[..]);
    assert_eq!(frames[ib].commit().unwrap(), &b[..]);
}

#[test]
fn one_buffer_for_everybody_breaks_the_message_that_was_interleaved() {
    // the control for the test above: what the stream did, with one buffer. A second BEGIN throws the first message away.
    let mut one = Reassembler::<256>::new();
    let a: Vec<u8> = (0..100).map(|i| i as u8).collect();
    let b: Vec<u8> = (0..70).map(|i| 200u8.wrapping_add(i as u8)).collect();
    let (la, ca) = parts(&a);
    let (lb, _) = parts(&b);
    one.begin(la).unwrap();
    let w = ca[0];
    one.chunk(w[0], w[1], w[2], w[3]).unwrap();
    one.begin(lb).unwrap(); // the other publisher begins
    for w in &ca[1..] {
        let _ = one.chunk(w[0], w[1], w[2], w[3]);
    }
    assert_ne!(
        one.commit().ok(),
        Some(&a[..]),
        "the first message must not survive the second BEGIN: that is the defect"
    );
}
