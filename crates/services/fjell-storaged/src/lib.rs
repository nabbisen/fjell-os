//! **`storaged`'s protocol, apart from its device** (RFC-0.54-001 stage 2). The binary owns virtio-blk; this owns what a request means and
//! what is replied, so a host test runs the code the boot runs rather than a copy of it.
//!
//! The opcodes and the chunk codec are [`fjell_service_api::storaged`]'s -- **the one definition** both ends use (D5, R6). `storaged`
//! declares none of its own, and a test below fails if it ever does again.
//!
//! This is transport: it moves sectors and knows nothing about what is in them (0.53: a driver does not parse what it carries).
#![no_std]
#![forbid(unsafe_code)]
#[cfg(test)]
extern crate std;

use fjell_service_api::storaged::{
    READ_ACK, READ_BEGIN, READ_CHUNK, READ_COMMIT, READ_DATA, READ_ERR, READ_OK, Recv, WRITE_ACK,
    WRITE_BEGIN, WRITE_CHUNK, WRITE_COMMIT, WRITE_ERR, WRITE_OK, chunk_words, decode_begin,
    decode_chunk,
};

/// Bytes in a sector.
pub const SECTOR_BYTES: usize = 512;
/// Bytes one `WRITE_CHUNK` or `READ_DATA` carries.
const CHUNK_BYTES: usize = 32;

/// The device: whole sectors, `false` if the device refused.
pub trait BlockDevice {
    fn write_sector(&mut self, lba: u64, data: &[u8; SECTOR_BYTES]) -> bool;
    fn read_sector(&mut self, lba: u64, out: &mut [u8; SECTOR_BYTES]) -> bool;
}

/// What to reply: a tag and four words. **The words are always set** (zero unless they carry data), so no register the kernel copies to
/// the caller is left to whatever the compiler had in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reply {
    pub tag: usize,
    pub words: [usize; 4],
}

impl Reply {
    const fn tag(tag: usize) -> Self {
        Reply { tag, words: [0; 4] }
    }
}

/// One client's staged transfer.
pub struct Session {
    buf: [u8; SECTOR_BYTES],
    off: usize,
    lba: u64,
    /// `buf` holds a sector the device just returned, and it has not been handed out past its end.
    readable: bool,
}

impl Session {
    pub const fn new() -> Self {
        Session {
            buf: [0; SECTOR_BYTES],
            off: 0,
            lba: 0,
            readable: false,
        }
    }

    /// Serve one received call.
    pub fn handle<D: BlockDevice>(&mut self, recv: Recv, dev: &mut D) -> Reply {
        match recv.0 & 0xFFFF {
            WRITE_BEGIN => {
                self.lba = decode_begin(recv);
                self.off = 0;
                self.readable = false;
                self.buf = [0; SECTOR_BYTES];
                Reply::tag(WRITE_ACK)
            }
            WRITE_CHUNK => {
                if self.off + CHUNK_BYTES <= SECTOR_BYTES {
                    let bytes = decode_chunk(recv);
                    self.buf[self.off..self.off + CHUNK_BYTES].copy_from_slice(&bytes);
                    self.off += CHUNK_BYTES;
                }
                Reply::tag(WRITE_ACK)
            }
            WRITE_COMMIT => {
                self.readable = false;
                let ok = dev.write_sector(self.lba, &self.buf);
                Reply::tag(if ok { WRITE_OK } else { WRITE_ERR })
            }
            READ_BEGIN => {
                self.lba = decode_begin(recv);
                self.off = 0;
                self.readable = false;
                Reply::tag(READ_ACK)
            }
            READ_COMMIT => {
                self.off = 0;
                self.readable = dev.read_sector(self.lba, &mut self.buf);
                Reply::tag(if self.readable { READ_OK } else { READ_ERR })
            }
            // The next 32 bytes of the sector `READ_COMMIT` fetched. **Never** bytes that were not just read: not after a failed read
            // (the device may have written part of the buffer), not after a write staged into it, and not past the sector's end.
            READ_CHUNK => {
                if !self.readable || self.off + CHUNK_BYTES > SECTOR_BYTES {
                    return Reply::tag(READ_ERR);
                }
                let mut chunk = [0u8; CHUNK_BYTES];
                chunk.copy_from_slice(&self.buf[self.off..self.off + CHUNK_BYTES]);
                self.off += CHUNK_BYTES;
                Reply {
                    tag: READ_DATA,
                    words: chunk_words(&chunk),
                }
            }
            _ => Reply::tag(0),
        }
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fjell_service_api::storaged::begin_words;
    use std::string::String;
    use std::vec::Vec;

    /// A disk of eight sectors whose contents differ from byte to byte and sector to sector.
    struct Disk {
        sectors: Vec<[u8; SECTOR_BYTES]>,
        fail: bool,
    }

    impl Disk {
        fn new() -> Self {
            Disk {
                sectors: (0..8)
                    .map(|s| core::array::from_fn(|i| (i.wrapping_mul(7) + s * 101) as u8))
                    .collect(),
                fail: false,
            }
        }
    }

    impl BlockDevice for Disk {
        fn write_sector(&mut self, lba: u64, data: &[u8; SECTOR_BYTES]) -> bool {
            if self.fail || lba as usize >= self.sectors.len() {
                return false;
            }
            self.sectors[lba as usize] = *data;
            true
        }
        fn read_sector(&mut self, lba: u64, out: &mut [u8; SECTOR_BYTES]) -> bool {
            if lba as usize >= self.sectors.len() {
                return false;
            }
            *out = self.sectors[lba as usize];
            // A device that fails may still have written into the buffer: it must not be handed out.
            !self.fail
        }
    }

    fn call(s: &mut Session, d: &mut Disk, tag: usize, w: [usize; 4]) -> Reply {
        s.handle((tag | (4 << 16), w[0], w[1], w[2], w[3]), d)
    }

    fn read_all(s: &mut Session, d: &mut Disk, lba: u64) -> Option<[u8; SECTOR_BYTES]> {
        assert_eq!(call(s, d, READ_BEGIN, begin_words(lba)).tag, READ_ACK);
        if call(s, d, READ_COMMIT, [0; 4]).tag != READ_OK {
            return None;
        }
        let mut out = [0u8; SECTOR_BYTES];
        for chunk in out.chunks_mut(32) {
            let r = call(s, d, READ_CHUNK, [0; 4]);
            assert_eq!(r.tag, READ_DATA);
            let w = r.words;
            chunk.copy_from_slice(&decode_chunk((r.tag, w[0], w[1], w[2], w[3])));
        }
        Some(out)
    }

    /// **The bytes that cross the boundary are the bytes read** -- every sector, every byte, in order.
    #[test]
    fn the_bytes_that_cross_the_boundary_are_the_bytes_the_device_returned() {
        let mut d = Disk::new();
        let mut s = Session::new();
        for lba in 0..8u64 {
            assert_eq!(
                read_all(&mut s, &mut d, lba),
                Some(d.sectors[lba as usize]),
                "lba {lba}"
            );
        }
    }

    #[test]
    fn a_written_sector_reads_back_whole() {
        let mut d = Disk::new();
        let mut s = Session::new();
        let data: [u8; SECTOR_BYTES] = core::array::from_fn(|i| 255 - (i % 251) as u8);
        assert_eq!(
            call(&mut s, &mut d, WRITE_BEGIN, begin_words(3)).tag,
            WRITE_ACK
        );
        for chunk in data.chunks(32) {
            let mut c = [0u8; 32];
            c.copy_from_slice(chunk);
            assert_eq!(
                call(&mut s, &mut d, WRITE_CHUNK, chunk_words(&c)).tag,
                WRITE_ACK
            );
        }
        assert_eq!(call(&mut s, &mut d, WRITE_COMMIT, [0; 4]).tag, WRITE_OK);
        assert_eq!(d.sectors[3], data);
        assert_eq!(read_all(&mut s, &mut d, 3), Some(data));
    }

    #[test]
    fn no_chunk_is_handed_out_that_was_not_just_read() {
        let mut d = Disk::new();
        let mut s = Session::new();
        let refused = Reply::tag(READ_ERR);
        // before any read
        assert_eq!(call(&mut s, &mut d, READ_CHUNK, [0; 4]), refused);
        // after BEGIN, before COMMIT
        call(&mut s, &mut d, READ_BEGIN, begin_words(1));
        assert_eq!(call(&mut s, &mut d, READ_CHUNK, [0; 4]), refused);
        // after a read the device failed (it had already written into the buffer)
        d.fail = true;
        assert_eq!(call(&mut s, &mut d, READ_COMMIT, [0; 4]).tag, READ_ERR);
        assert_eq!(call(&mut s, &mut d, READ_CHUNK, [0; 4]), refused);
        d.fail = false;
        // past the end of a sector
        assert!(read_all(&mut s, &mut d, 1).is_some());
        assert_eq!(call(&mut s, &mut d, READ_CHUNK, [0; 4]), refused);
        // after a write staged into the same buffer
        call(&mut s, &mut d, READ_BEGIN, begin_words(1));
        assert_eq!(call(&mut s, &mut d, READ_COMMIT, [0; 4]).tag, READ_OK);
        call(&mut s, &mut d, WRITE_BEGIN, begin_words(2));
        assert_eq!(call(&mut s, &mut d, READ_CHUNK, [0; 4]), refused);
    }

    #[test]
    fn only_a_data_reply_carries_words() {
        let mut d = Disk::new();
        let mut s = Session::new();
        for tag in [
            WRITE_BEGIN,
            WRITE_CHUNK,
            WRITE_COMMIT,
            READ_BEGIN,
            READ_COMMIT,
            0x7FF,
        ] {
            assert_eq!(
                call(&mut s, &mut d, tag, [1, 0, 0, 0]).words,
                [0; 4],
                "{tag:#x}"
            );
        }
        assert_eq!(call(&mut s, &mut d, 0x7FF, [0; 4]).tag, 0);
    }

    // ── RFC-0.54-001 D5 / R6: one definition of the protocol ─────────────────

    /// `const NAME: TYPE = VALUE;` lines, with the value parsed when it is a literal.
    fn consts(src: &str) -> Vec<(String, Option<u64>)> {
        src.lines()
            .filter_map(|l| {
                let l = l.trim();
                let l = l.strip_prefix("pub ").unwrap_or(l);
                let rest = l.strip_prefix("const ")?;
                let (name, rest) = rest.split_once(':')?;
                let value = rest.split_once('=')?.1;
                let value = value.split(';').next()?.trim().replace('_', "");
                let n = match value.strip_prefix("0x") {
                    Some(h) => u64::from_str_radix(h, 16).ok(),
                    None => value.parse().ok(),
                };
                Some((String::from(name.trim()), n))
            })
            .collect()
    }

    /// The opcodes the shared module declares -- **read from it**, so a fourteenth is covered the day it is added.
    fn shared_opcodes() -> Vec<(String, u64)> {
        let api = include_str!("../../../fjell-service-api/src/lib.rs");
        let from = api.find("pub mod storaged").expect("the shared module");
        let body = &api[from..];
        let body = &body[..body.find("pub fn ").expect("the codec follows the opcodes")];
        consts(body)
            .into_iter()
            .filter_map(|(n, v)| Some((n, v?)))
            .filter(|(n, _)| n.starts_with("READ_") || n.starts_with("WRITE_"))
            .collect()
    }

    /// `storaged` declared all thirteen opcodes a second time, by hand, until 0.54: equal by luck, held equal by nothing (E-105's shape).
    #[test]
    fn storaged_declares_no_protocol_opcode_of_its_own() {
        let shared = shared_opcodes();
        assert_eq!(
            shared.len(),
            13,
            "the control: the shared module was read: {shared:?}"
        );
        let (lo, hi) = (
            shared.iter().map(|s| s.1).min().unwrap(),
            shared.iter().map(|s| s.1).max().unwrap(),
        );
        let sources = crate_sources();
        let names: std::vec::Vec<&str> = sources.iter().map(|s| s.0.as_str()).collect();
        // The control: the walk found the crate. A walk that found nothing would pass everything.
        for known in ["lib.rs", "main.rs", "rt.rs"] {
            assert!(names.contains(&known), "the walk missed {known}: {names:?}");
        }
        for (file, src) in &sources {
            assert!(!src.is_empty(), "{file} read as empty");
            for (name, value) in consts(src) {
                let by_name = shared.iter().any(|s| s.0 == name);
                let by_value = value.is_some_and(|v| (lo..=hi).contains(&v));
                assert!(
                    !by_name && !by_value,
                    "{file} declares `const {name}` ({value:?}): the protocol's opcodes are fjell_service_api::storaged's alone"
                );
            }
        }
    }

    /// **Every `.rs` file under this crate's `src`, found rather than listed** -- a list is one file short the day a module is added.
    /// Each is cut at its test module, so that this test is not reading itself.
    fn crate_sources() -> std::vec::Vec<(std::string::String, std::string::String)> {
        fn walk(
            root: &std::path::Path,
            dir: &std::path::Path,
            out: &mut std::vec::Vec<(std::string::String, std::string::String)>,
        ) {
            for entry in std::fs::read_dir(dir).expect("src is readable") {
                let path = entry.expect("a directory entry").path();
                if path.is_dir() {
                    walk(root, &path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).expect("a source file is readable");
                    let end = text.find("#[cfg(test)]\nmod tests").unwrap_or(text.len());
                    let name = path.strip_prefix(root).expect("under src");
                    out.push((name.to_string_lossy().into_owned(), text[..end].into()));
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut out = std::vec::Vec::new();
        walk(&root, &root, &mut out);
        out
    }
}
