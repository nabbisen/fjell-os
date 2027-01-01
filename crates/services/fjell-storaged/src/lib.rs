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

use fjell_abi::service::ImageId;
use fjell_service_api::storaged::{
    READ_ACK, READ_BEGIN, READ_CHUNK, READ_COMMIT, READ_DATA, READ_ERR, READ_OK, Recv, WRITE_ACK,
    WRITE_BEGIN, WRITE_CHUNK, WRITE_COMMIT, WRITE_ERR, WRITE_NOT_STAGED, WRITE_OK, WRITE_REFUSED,
    chunk_words, decode_begin, decode_chunk,
};
use fjell_store_format::{
    LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START, LBA_LOG_START, LBA_SUPERBLOCK_A, LBA_SUPERBLOCK_B,
};

/// Bytes in a sector.
pub const SECTOR_BYTES: usize = 512;
/// Bytes one `WRITE_CHUNK` or `READ_DATA` carries.
const CHUNK_BYTES: usize = 32;

/// **The sectors each image may write -- the one table** (RFC-0.55-003 D1, R2). Keyed on the kernel-attested image id, which the caller
/// cannot forge, never on a badge (none reaches userspace) or a task id. **An image that is not here writes nothing**: the table is the
/// only way to a sector, and [`may_write`] -- its single reader -- is consulted at one place, `WRITE_BEGIN`.
///
/// `bootctl` is the long-lived writer (D3) and is confined to the two boot-control mirrors. `init` writes, at the boot, the sectors it
/// writes today and no others: the boot-control mirrors it creates when neither is usable (RFC-0.55-001), and the store's two
/// superblocks and first record when it formats one. **`init`'s row is not in the RFC, which names only `bootctl`'s** -- it is the
/// measured minimum without which default-refuse would stop the boot.
pub const WRITE_POLICY: &[(ImageId, &[u64])] = &[
    (
        ImageId::INIT,
        &[
            LBA_BOOT_CTL_A_START,
            LBA_BOOT_CTL_B_START,
            LBA_SUPERBLOCK_A,
            LBA_SUPERBLOCK_B,
            LBA_LOG_START,
        ],
    ),
    (
        ImageId::BOOTCTL,
        &[LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START],
    ),
];

/// **The permit** (RFC-0.55-003 round 2, R2-2). A sector a `WRITE_BEGIN` was allowed to stage, and the only thing a session stages: its
/// field is private to this module and the only function here that builds one is [`may_write`](permit::may_write), so `self.staged =
/// Some(lba)` is not a line anyone can write in the rest of the crate, the tests included. The idiom is `CreatePermit`'s
/// (`fjell-init/src/boot_control.rs`): the property "nothing is staged without the table's say-so" is a type, not a count of lines.
mod permit {
    use fjell_abi::service::ImageId;

    /// A sector `image` was permitted to write.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct WritePermit(u64);

    impl WritePermit {
        /// The sector it permits.
        pub const fn lba(self) -> u64 {
            self.0
        }
    }

    /// May `image` write `lba`, by `policy`? **The only reader of a policy table, and the only constructor of a permit.** An image with
    /// no row is refused, and so is an LBA not in its row: there is no default that permits.
    pub(super) fn may_write(
        policy: &[(ImageId, &[u64])],
        image: ImageId,
        lba: u64,
    ) -> Option<WritePermit> {
        policy
            .iter()
            .any(|(i, lbas)| *i == image && lbas.contains(&lba))
            .then_some(WritePermit(lba))
    }
}
use permit::{WritePermit, may_write};

/// The image a received call came from, decoded from `sys_ipc_recv_msg`'s sixth value, **which packs two fields**: the sender's task id
/// below bit 16 and its image id above it. Reading the whole word, or its low half, as an image id gives a plausible number and the wrong
/// image.
pub fn sender_image(identity: usize) -> ImageId {
    ImageId(fjell_syscall::ipc_sender_image_id(identity))
}

/// The identity word `sys_ipc_recv_msg` returns for a sender: the inverse of [`sender_image`], **for a rig that stands where the kernel
/// stands** (a host test that is the caller). The kernel's own packing is `sender_tid | sender_image_id << 16`; a rig that spelt it
/// itself would be a second definition of it.
pub fn sender_identity(image: ImageId, tid: u16) -> usize {
    (tid as usize) | ((image.0 as usize) << 16)
}

/// The device: whole sectors, `false` if the device refused.
pub trait BlockDevice {
    fn write_sector(&mut self, lba: u64, data: &[u8; SECTOR_BYTES]) -> bool;
    fn read_sector(&mut self, lba: u64, out: &mut [u8; SECTOR_BYTES]) -> bool;
}

/// What to reply: a tag and four words. **The words are always set** (zero unless they carry data), so no register the kernel copies to
/// the caller is left to whatever the compiler had in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reply {
    pub tag: u16,
    pub words: [usize; 4],
}

impl Reply {
    const fn tag(tag: u16) -> Self {
        Reply { tag, words: [0; 4] }
    }
}

/// One client's staged transfer.
pub struct Session {
    buf: [u8; SECTOR_BYTES],
    off: usize,
    /// The sector a **read** was begun at. Never a write's: the two are different fields so that a `READ_BEGIN` cannot choose where a
    /// `WRITE_COMMIT` lands (the write's LBA is checked once, at its `WRITE_BEGIN`, and only that check can set [`Self::staged`]).
    read_lba: u64,
    /// The sector this client's `WRITE_BEGIN` was **permitted** to stage, until it commits. `None` is "nothing staged".
    staged: Option<WritePermit>,
    /// `buf` holds a sector the device just returned, and it has not been handed out past its end.
    readable: bool,
}

impl Session {
    pub const fn new() -> Self {
        Session {
            buf: [0; SECTOR_BYTES],
            off: 0,
            read_lba: 0,
            staged: None,
            readable: false,
        }
    }

    /// Serve one received call from `image`, under `policy`.
    fn handle<D: BlockDevice>(
        &mut self,
        policy: &[(ImageId, &[u64])],
        image: ImageId,
        recv: Recv,
        dev: &mut D,
    ) -> Reply {
        match recv.0 {
            WRITE_BEGIN => {
                let lba = decode_begin(recv);
                self.off = 0;
                self.readable = false;
                self.buf = [0; SECTOR_BYTES];
                // The one consultation. A refusal leaves nothing staged: a `WRITE_COMMIT` after it must not land at an earlier,
                // permitted `WRITE_BEGIN`'s sector with this one's bytes.
                self.staged = may_write(policy, image, lba);
                Reply::tag(if self.staged.is_some() {
                    WRITE_ACK
                } else {
                    WRITE_REFUSED
                })
            }
            WRITE_CHUNK => {
                if self.staged.is_none() {
                    return Reply::tag(WRITE_NOT_STAGED);
                }
                if self.off + CHUNK_BYTES <= SECTOR_BYTES {
                    let bytes = decode_chunk(recv);
                    self.buf[self.off..self.off + CHUNK_BYTES].copy_from_slice(&bytes);
                    self.off += CHUNK_BYTES;
                }
                Reply::tag(WRITE_ACK)
            }
            WRITE_COMMIT => {
                self.readable = false;
                let Some(permit) = self.staged.take() else {
                    return Reply::tag(WRITE_NOT_STAGED);
                };
                let ok = dev.write_sector(permit.lba(), &self.buf);
                Reply::tag(if ok { WRITE_OK } else { WRITE_ERR })
            }
            READ_BEGIN => {
                self.read_lba = decode_begin(recv);
                self.off = 0;
                self.readable = false;
                Reply::tag(READ_ACK)
            }
            READ_COMMIT => {
                self.off = 0;
                self.readable = dev.read_sector(self.read_lba, &mut self.buf);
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
            // RFC-0.57-008 R2: a request this service does not know is refused, not answered with label 0.
            _ => Reply::tag(fjell_service_api::tags::REFUSED),
        }
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

/// How many images the policy table may name -- and so how many sessions `storaged` holds.
pub const MAX_CLIENTS: usize = 4;

// **A build failure, not a boot panic** (RFC-0.55-003 round 2, R2-3): a `WRITE_POLICY` with more rows than there are sessions would be a table
// whose last image is never served. `Storaged::new` is a runtime call, so the check in `with_policy` cannot be the one that stops the
// build; this one is evaluated by the compiler (`bcb_generation.rs`'s tripwire's shape).
const _: () = assert!(WRITE_POLICY.len() <= MAX_CLIENTS);

/// **Everything `storaged` serves: one [`Session`] per image the policy names, and the policy** (RFC-0.55-003 R1, R2; E-160). It used to
/// hold one session for every caller and discard who called, so a second client's `WRITE_BEGIN` between another's `BEGIN` and `COMMIT`
/// redirected the first's bytes.
///
/// Keyed on the image id the kernel attests ([`sender_image`]), so a caller cannot choose its session. Two tasks of one image share one:
/// the policy is about images, and so is the session.
///
/// **A session exists for each image the table names, and for no other.** An image that is not named is refused every call (its writes by
/// the policy, its reads because it has nowhere to read from), and it cannot take a session from one that is: a table that handed slots out
/// first come first served would let any holder of the endpoint starve `bootctl` of its own.
pub struct Storaged {
    policy: &'static [(ImageId, &'static [u64])],
    sessions: [Session; MAX_CLIENTS],
}

impl Storaged {
    /// `storaged` under the real policy, [`WRITE_POLICY`].
    pub const fn new() -> Self {
        Self::with_policy(WRITE_POLICY)
    }

    /// Under another table. **For tests**, which need an image the real table does not name; the boot uses [`Storaged::new`].
    ///
    /// A table longer than [`MAX_CLIENTS`] has an image with no session: refused at the first call, not served, which is the right failure
    /// for a test's table and a wrong one for the real table's, so the real one is held at build time (below); this `assert!` only
    /// guards the tests' tables.
    pub const fn with_policy(policy: &'static [(ImageId, &'static [u64])]) -> Self {
        assert!(
            policy.len() <= MAX_CLIENTS,
            "a session for every image the table names"
        );
        Storaged {
            policy,
            sessions: [const { Session::new() }; MAX_CLIENTS],
        }
    }

    /// Serve one received call. `identity` is `sys_ipc_recv_msg`'s sixth value, as it came.
    pub fn handle<D: BlockDevice>(&mut self, identity: usize, recv: Recv, dev: &mut D) -> Reply {
        let image = sender_image(identity);
        let policy = self.policy;
        match policy.iter().position(|(i, _)| *i == image) {
            Some(row) => self.sessions[row].handle(policy, image, recv, dev),
            // The table does not name this sender: refuse in the dialect it spoke.
            None => match recv.0 {
                WRITE_BEGIN | WRITE_CHUNK | WRITE_COMMIT => Reply::tag(WRITE_REFUSED),
                READ_BEGIN | READ_COMMIT | READ_CHUNK => Reply::tag(READ_ERR),
                _ => Reply::tag(fjell_service_api::tags::REFUSED),
            },
        }
    }
}

impl Default for Storaged {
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

    /// A task id that is **not** any image id used below, so a decode that read the wrong half of the identity word is not equal by luck.
    const TID: usize = 3;

    /// `sys_ipc_recv_msg`'s sixth value as the kernel builds it (`cap/syscall.rs`): `sender_tid | sender_image_id << 16`.
    fn who(image: ImageId) -> usize {
        sender_identity(image, TID as u16)
    }

    /// A table that lets `init` write the whole test disk: for the tests of the protocol, which are not about the real policy.
    static OPEN: &[(ImageId, &[u64])] = &[(ImageId::INIT, &[0, 1, 2, 3, 4, 5, 6, 7])];

    fn call(s: &mut Storaged, d: &mut Disk, tag: u16, w: [usize; 4]) -> Reply {
        call_as(s, d, ImageId::INIT, tag, w)
    }

    fn call_as(s: &mut Storaged, d: &mut Disk, image: ImageId, tag: u16, w: [usize; 4]) -> Reply {
        s.handle(who(image), (tag, w[0], w[1], w[2], w[3]), d)
    }

    fn read_all(s: &mut Storaged, d: &mut Disk, lba: u64) -> Option<[u8; SECTOR_BYTES]> {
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
        let mut s = Storaged::with_policy(OPEN);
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
        let mut s = Storaged::with_policy(OPEN);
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
        let mut s = Storaged::with_policy(OPEN);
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
        let mut s = Storaged::with_policy(OPEN);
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
        assert_eq!(
            call(&mut s, &mut d, 0x7FF, [0; 4]).tag,
            fjell_service_api::tags::REFUSED
        );
    }

    // ── RFC-0.55-003: a session per sender, and the sectors an image may write ─────────────────────────────

    /// A table that names two images, over the same test disk, so a second sender exists that the policy lets write.
    static TWO: &[(ImageId, &[u64])] =
        &[(ImageId::INIT, &[0, 1, 2, 3]), (ImageId::BOOTCTL, &[5, 6])];

    fn write_all(
        s: &mut Storaged,
        d: &mut Disk,
        who: ImageId,
        lba: u64,
        fill: u8,
    ) -> (Reply, Reply) {
        let b = call_as(s, d, who, WRITE_BEGIN, begin_words(lba));
        if b.tag != WRITE_ACK {
            return (b, b);
        }
        for _ in 0..16 {
            call_as(s, d, who, WRITE_CHUNK, chunk_words(&[fill; 32]));
        }
        (b, call_as(s, d, who, WRITE_COMMIT, [0; 4]))
    }

    /// **Negative case 2 -- E-160's own.** A second client's `WRITE_BEGIN` between another's `BEGIN` and `COMMIT`: the first client's bytes
    /// land at the first client's LBA, and the second's at its own. Before this line they went to the second's.
    #[test]
    fn a_second_clients_begin_does_not_redirect_the_first_clients_write() {
        let mut d = Disk::new();
        let before = d.sectors.clone();
        let mut s = Storaged::with_policy(TWO);
        // the first client (init) begins at 2 and stages one chunk ...
        assert_eq!(
            call_as(&mut s, &mut d, ImageId::INIT, WRITE_BEGIN, begin_words(2)).tag,
            WRITE_ACK
        );
        call_as(
            &mut s,
            &mut d,
            ImageId::INIT,
            WRITE_CHUNK,
            chunk_words(&[0xAA; 32]),
        );
        // ... the second (bootctl) writes a whole sector at 5 in between ...
        let (_, second) = write_all(&mut s, &mut d, ImageId::BOOTCTL, 5, 0xBB);
        assert_eq!(second.tag, WRITE_OK);
        // ... and the first finishes. Its bytes are its own, at its own LBA.
        for _ in 0..15 {
            call_as(
                &mut s,
                &mut d,
                ImageId::INIT,
                WRITE_CHUNK,
                chunk_words(&[0xAA; 32]),
            );
        }
        assert_eq!(
            call_as(&mut s, &mut d, ImageId::INIT, WRITE_COMMIT, [0; 4]).tag,
            WRITE_OK
        );
        assert_eq!(
            d.sectors[2], [0xAA; SECTOR_BYTES],
            "the first client's bytes, at its LBA"
        );
        assert_eq!(
            d.sectors[5], [0xBB; SECTOR_BYTES],
            "the second client's bytes, at its own"
        );
        for lba in [0usize, 1, 3, 4, 6, 7] {
            assert_eq!(d.sectors[lba], before[lba], "sector {lba} was not written");
        }
    }

    /// A sender cannot finish a transfer it did not begin: its `CHUNK` and `COMMIT` are refused by name, and write nothing.
    #[test]
    fn a_sender_cannot_continue_or_commit_a_transfer_that_is_not_its_own() {
        let mut d = Disk::new();
        let before = d.sectors.clone();
        let mut s = Storaged::with_policy(TWO);
        call_as(&mut s, &mut d, ImageId::INIT, WRITE_BEGIN, begin_words(2));
        call_as(
            &mut s,
            &mut d,
            ImageId::INIT,
            WRITE_CHUNK,
            chunk_words(&[0xAA; 32]),
        );
        // bootctl never began: it has no transfer to add to or to commit
        for tag in [WRITE_CHUNK, WRITE_COMMIT] {
            assert_eq!(
                call_as(
                    &mut s,
                    &mut d,
                    ImageId::BOOTCTL,
                    tag,
                    chunk_words(&[0xCC; 32])
                )
                .tag,
                WRITE_NOT_STAGED,
                "{tag:#x}"
            );
        }
        assert_eq!(d.sectors, before, "the refused commit wrote nothing");
        // and init's own transfer is still there to commit
        for _ in 0..15 {
            call_as(
                &mut s,
                &mut d,
                ImageId::INIT,
                WRITE_CHUNK,
                chunk_words(&[0xAA; 32]),
            );
        }
        assert_eq!(
            call_as(&mut s, &mut d, ImageId::INIT, WRITE_COMMIT, [0; 4]).tag,
            WRITE_OK
        );
        assert_eq!(d.sectors[2], [0xAA; SECTOR_BYTES]);
    }

    /// A commit commits once: a second `COMMIT` with no `BEGIN` between is refused, not a rewrite of the same sector.
    #[test]
    fn a_commit_without_a_begin_is_refused_even_after_a_good_write() {
        let mut d = Disk::new();
        let mut s = Storaged::with_policy(OPEN);
        assert_eq!(
            write_all(&mut s, &mut d, ImageId::INIT, 3, 0x11).1.tag,
            WRITE_OK
        );
        d.sectors[3] = [0; SECTOR_BYTES];
        assert_eq!(
            call(&mut s, &mut d, WRITE_COMMIT, [0; 4]).tag,
            WRITE_NOT_STAGED
        );
        assert_eq!(d.sectors[3], [0; SECTOR_BYTES]);
    }

    /// **Negative case 1, and the control for it.** `bootctl` writes LBA 1 and LBA 33 and is refused every other, by name; the policy under
    /// test is the real one.
    #[test]
    fn bootctl_may_write_lba_1_and_33_and_no_other() {
        let mut d = Disk::new();
        d.sectors.resize(200, [0; SECTOR_BYTES]);
        let mut s = Storaged::new();
        for lba in [1u64, 33] {
            assert_eq!(
                write_all(&mut s, &mut d, ImageId::BOOTCTL, lba, 0x5A).1.tag,
                WRITE_OK,
                "lba {lba}"
            );
            assert_eq!(d.sectors[lba as usize], [0x5A; SECTOR_BYTES]);
        }
        let before = d.sectors.clone();
        for lba in [
            0u64,
            2,
            32,
            34,
            65,
            129,
            193,
            199,
            u64::from(u32::MAX) + 1,
            1 << 32 | 1,
        ] {
            let (begin, commit) = write_all(&mut s, &mut d, ImageId::BOOTCTL, lba, 0xEE);
            assert_eq!(begin.tag, WRITE_REFUSED, "lba {lba}");
            assert_eq!(commit.tag, WRITE_REFUSED, "lba {lba}");
            // and the commit that follows a refused begin writes nothing
            assert_eq!(
                call_as(&mut s, &mut d, ImageId::BOOTCTL, WRITE_COMMIT, [0; 4]).tag,
                WRITE_NOT_STAGED
            );
        }
        assert_eq!(d.sectors, before, "no refused write reached the device");
    }

    /// **Negative case 3, the default-refuse half.** An image the table does not name writes nothing -- not at an LBA another image may write,
    /// not at any. The image is added to the test and **not** to the table.
    #[test]
    fn an_unlisted_image_writes_nothing() {
        let mut d = Disk::new();
        d.sectors.resize(200, [0; SECTOR_BYTES]);
        let before = d.sectors.clone();
        let mut s = Storaged::new();
        for unlisted in [
            ImageId::NEG_TEST,
            ImageId::MEASUREDD,
            ImageId(0xFFFF),
            ImageId(0x7777),
        ] {
            for lba in [0u64, 1, 33, 65, 129, 193] {
                let (begin, _) = write_all(&mut s, &mut d, unlisted, lba, 0xEE);
                assert_eq!(begin.tag, WRITE_REFUSED, "{unlisted:?} lba {lba}");
            }
        }
        assert_eq!(d.sectors, before);
        // The control: the same writes by a listed image at the same LBAs are served, so the refusal above is the table's and not a broken
        // harness's.
        assert_eq!(
            write_all(&mut s, &mut d, ImageId::BOOTCTL, 1, 0x77).1.tag,
            WRITE_OK
        );
        assert_eq!(
            write_all(&mut s, &mut d, ImageId::INIT, 193, 0x77).1.tag,
            WRITE_OK
        );
    }

    /// `init` writes the five sectors it writes today, and is refused the other sectors the test tries.
    #[test]
    fn init_writes_what_it_writes_today_and_no_more() {
        let mut d = Disk::new();
        d.sectors.resize(300, [0; SECTOR_BYTES]);
        let mut s = Storaged::new();
        for lba in [1u64, 33, 65, 129, 193] {
            assert_eq!(
                write_all(&mut s, &mut d, ImageId::INIT, lba, 1).1.tag,
                WRITE_OK,
                "{lba}"
            );
        }
        for lba in [0u64, 2, 64, 66, 130, 194, 250] {
            assert_eq!(
                write_all(&mut s, &mut d, ImageId::INIT, lba, 1).0.tag,
                WRITE_REFUSED,
                "{lba}"
            );
        }
    }

    /// A refused `BEGIN` unstages the one before it: a permitted transfer, then a refused begin, then a commit writes nothing.
    #[test]
    fn a_refused_begin_does_not_leave_the_earlier_one_to_be_committed() {
        let mut d = Disk::new();
        let before = d.sectors.clone();
        let mut s = Storaged::with_policy(TWO);
        call_as(
            &mut s,
            &mut d,
            ImageId::BOOTCTL,
            WRITE_BEGIN,
            begin_words(5),
        );
        assert_eq!(
            call_as(
                &mut s,
                &mut d,
                ImageId::BOOTCTL,
                WRITE_BEGIN,
                begin_words(0)
            )
            .tag,
            WRITE_REFUSED
        );
        assert_eq!(
            call_as(&mut s, &mut d, ImageId::BOOTCTL, WRITE_COMMIT, [0; 4]).tag,
            WRITE_NOT_STAGED
        );
        assert_eq!(d.sectors, before);
    }

    /// A `READ_BEGIN` chooses where a **read** happens and nothing else: it cannot name the LBA a `WRITE_COMMIT` lands at. (Before this line
    /// the two shared one field, and a `READ_BEGIN` at any sector, then a `COMMIT`, wrote there.)
    #[test]
    fn a_read_begin_cannot_choose_where_a_write_lands() {
        let mut d = Disk::new();
        d.sectors.resize(200, [0; SECTOR_BYTES]);
        let before = d.sectors.clone();
        let mut s = Storaged::new();
        call_as(
            &mut s,
            &mut d,
            ImageId::BOOTCTL,
            READ_BEGIN,
            begin_words(100),
        );
        assert_eq!(
            call_as(&mut s, &mut d, ImageId::BOOTCTL, WRITE_COMMIT, [0; 4]).tag,
            WRITE_NOT_STAGED
        );
        // and after a permitted begin, a read begin elsewhere does not move the write
        call_as(
            &mut s,
            &mut d,
            ImageId::BOOTCTL,
            WRITE_BEGIN,
            begin_words(1),
        );
        for _ in 0..16 {
            call_as(
                &mut s,
                &mut d,
                ImageId::BOOTCTL,
                WRITE_CHUNK,
                chunk_words(&[0x42; 32]),
            );
        }
        call_as(
            &mut s,
            &mut d,
            ImageId::BOOTCTL,
            READ_BEGIN,
            begin_words(100),
        );
        assert_eq!(
            call_as(&mut s, &mut d, ImageId::BOOTCTL, WRITE_COMMIT, [0; 4]).tag,
            WRITE_OK
        );
        assert_eq!(d.sectors[1], [0x42; SECTOR_BYTES]);
        assert_eq!(d.sectors[100], before[100], "sector 100 was only read");
    }

    /// **Trap 1.** The image id is the **high** half of the identity word. A sender whose task id and image id differ in value reaches the
    /// policy as its image: `bootctl` (image 11) with task id 3 is served at LBA 1; image 3 with task id 11 -- the same two numbers
    /// swapped -- is not. A decode that read the low half, or the whole word, fails one of these.
    #[test]
    fn the_policy_is_asked_about_the_image_not_the_task() {
        assert_ne!(
            TID,
            ImageId::BOOTCTL.0 as usize,
            "the control: tid and image differ"
        );
        let id = who(ImageId::BOOTCTL);
        assert_eq!(sender_image(id), ImageId::BOOTCTL);
        let swapped = (ImageId::BOOTCTL.0 as usize) | (TID << 16);
        assert_eq!(sender_image(swapped), ImageId(TID as u16));
        let mut d = Disk::new();
        d.sectors.resize(40, [0; SECTOR_BYTES]);
        let mut s = Storaged::new();
        let begin = |s: &mut Storaged, d: &mut Disk, ident: usize| {
            s.handle(ident, (WRITE_BEGIN, 1, 0, 0, 0), d).tag
        };
        assert_eq!(begin(&mut s, &mut d, id), WRITE_ACK);
        assert_eq!(begin(&mut s, &mut d, swapped), WRITE_REFUSED);
    }

    /// An image the table does not name has **no session**, so it is refused in the dialect it spoke, writes **and reads** -- and however
    /// many of them call, a named image is still served. (A first-come table would let them take its slot.)
    #[test]
    fn an_unnamed_sender_has_no_session_and_cannot_starve_a_named_one() {
        let mut d = Disk::new();
        let mut s = Storaged::with_policy(OPEN);
        for img in 100..140u16 {
            let who = ImageId(img);
            assert_eq!(
                call_as(&mut s, &mut d, who, READ_BEGIN, begin_words(1)).tag,
                READ_ERR
            );
            assert_eq!(
                call_as(&mut s, &mut d, who, READ_COMMIT, [0; 4]).tag,
                READ_ERR
            );
            assert_eq!(
                call_as(&mut s, &mut d, who, WRITE_BEGIN, begin_words(1)).tag,
                WRITE_REFUSED
            );
            assert_eq!(
                call_as(&mut s, &mut d, who, WRITE_CHUNK, [0; 4]).tag,
                WRITE_REFUSED
            );
        }
        // the control: the named image is served, so those refusals were the table's
        assert!(read_all(&mut s, &mut d, 1).is_some());
    }

    /// **Negative case 3, the other half: one consultation point.** The table is read by `may_write` alone, and `may_write` is called from one
    /// place. A second reader of `WRITE_POLICY`, or a second call of `may_write`, is a second place the answer can differ.
    #[test]
    fn the_policy_table_is_read_at_one_place() {
        // `crate_sources` cuts each file at its test module, so a test that calls `may_write` is **not counted** here and neither turns this
        // red nor invites raising the numbers below.
        let src = crate_sources()
            .into_iter()
            .find(|(n, _)| n == "lib.rs")
            .expect("lib.rs")
            .1;
        let lines = |needle: &str| {
            src.lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .filter(|l| l.contains(needle))
                .count()
        };
        // The type already holds that nothing is staged without a consultation (`WritePermit`); this holds that there is one place that
        // consults. `fn may_write(` is its definition and exactly one other line calls it (the `use` that imports it has no `(`).
        assert_eq!(
            lines("may_write("),
            2,
            "may_write: its definition and one call (the test module is not scanned: a test calling it is not counted)"
        );
        // `WRITE_POLICY` is its definition, the build-time size check, and `Storaged::new`'s one use of it.
        assert_eq!(
            lines("WRITE_POLICY"),
            3,
            "WRITE_POLICY: its definition, the size check, and one use (the test module is not scanned)"
        );
        // The control: the scan read the file it is about, and stopped before the tests.
        assert!(src.contains("fn may_write("), "the scan read lib.rs");
        assert!(
            !src.contains("fn the_policy_table_is_read_at_one_place"),
            "the scan stopped before the tests"
        );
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

    /// The opcodes the shared module declares -- **read from it**, so an opcode added later is covered the day it is added.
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
            15,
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
