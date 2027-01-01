// Fuzz target: what puts the parts of a long message together, `fjell_service_api::chunked::Reassembler` (RFC-0.57-012 Part 2, CHECK-022).
//
// The input is a list of steps, read three bytes at a time: a step (`0` BEGIN, `1` CHUNK, anything else COMMIT) and two bytes of argument. BEGIN declares
// `arg` bytes; a CHUNK carries 32 bytes that are the step's argument repeated. The target keeps its own count of what was declared and sent, and asks:
//   * a COMMIT that is accepted returns exactly the bytes that were sent for the declared length, and only after a BEGIN and enough CHUNKs;
//   * a COMMIT that is refused names a reason that is true (no BEGIN, or not enough bytes);
//   * nothing panics, and a message is not handed over twice.
#![no_main]
use fjell_service_api::chunked::{CHUNK_BYTES, FrameError, Reassembler};
use libfuzzer_sys::fuzz_target;

const N: usize = 100; // not a multiple of 8: a word can straddle the end of the buffer

fuzz_target!(|data: &[u8]| {
    let mut r = Reassembler::<N>::new();
    let mut declared: Option<usize> = None;
    let mut sent: Vec<u8> = Vec::new();
    for step in data.chunks(3) {
        let arg = u16::from_le_bytes([step.get(1).copied().unwrap_or(0), step.get(2).copied().unwrap_or(0)]) as usize;
        match step[0] {
            0 => {
                let want = arg % (N + 40);
                sent.clear();
                match r.begin(want) {
                    Ok(()) => {
                        assert!(want <= N);
                        declared = Some(want);
                    }
                    Err(e) => {
                        assert_eq!((e, want > N), (FrameError::DeclaredTooLarge, true));
                        declared = None;
                    }
                }
            }
            1 => {
                let byte = step.get(1).copied().unwrap_or(0);
                let word = usize::from_le_bytes([byte; 8]);
                let before = sent.len();
                match r.chunk(word, word, word, word) {
                    Ok(()) => {
                        assert!(declared.is_some());
                        sent.extend(core::iter::repeat_n(byte, CHUNK_BYTES));
                        assert!(before < declared.unwrap().div_ceil(CHUNK_BYTES) * CHUNK_BYTES);
                    }
                    Err(e) => assert!(
                        (e == FrameError::NoBegin && declared.is_none())
                            || (e == FrameError::TooManyChunks && declared.is_some())
                    ),
                }
            }
            _ => {
                let was = declared;
                let have = sent.len();
                match r.commit() {
                    Ok(bytes) => {
                        let d = was.expect("a message was handed over with no BEGIN");
                        assert!(have >= d, "a message was handed over before its bytes arrived");
                        assert_eq!(bytes.len(), d);
                        assert_eq!(bytes, &sent[..d]);
                        declared = None;
                        sent.clear();
                    }
                    Err(FrameError::NoBegin) => assert!(was.is_none()),
                    Err(FrameError::ShortMessage) => assert!(have < was.unwrap()),
                    Err(e) => panic!("COMMIT cannot say {e:?}"),
                }
            }
        }
    }
});
