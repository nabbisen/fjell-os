//! A disk in memory behind **`storaged`'s own service and its real write policy**, not a fake of either: a change to either end of the protocol that the other does
//! not share fails in the tests that use this.

use crate::store_boot::Storaged;
use fjell_abi::service::ImageId;
use fjell_storaged::{BlockDevice, Storaged as Service, sender_identity};
use fjell_store_format::SECTOR_BYTES;
use std::vec::Vec;

pub(crate) type Sector = [u8; SECTOR_BYTES];

/// What the device was asked to do, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Io {
    Read(u64),
    Write(u64),
}

pub(crate) struct Disk {
    pub sectors: Vec<Sector>,
    pub io: Vec<Io>,
    pub refuse_reads: bool,
    /// Refuse reads of this one sector.
    pub bad_sector: Option<u64>,
    /// Refuse the n-th write (0-based).
    pub refuse_write: Option<usize>,
}

impl BlockDevice for Disk {
    fn write_sector(&mut self, lba: u64, data: &Sector) -> bool {
        let n = self.io.iter().filter(|i| matches!(i, Io::Write(_))).count();
        self.io.push(Io::Write(lba));
        if self.refuse_write == Some(n) {
            return false;
        }
        self.sectors[lba as usize] = *data;
        true
    }
    fn read_sector(&mut self, lba: u64, out: &mut Sector) -> bool {
        self.io.push(Io::Read(lba));
        if self.refuse_reads || self.bad_sector == Some(lba) {
            return false;
        }
        *out = self.sectors[lba as usize];
        true
    }
}

/// `init`'s end calling `storaged`'s end.
pub(crate) struct Rig {
    pub session: Service,
    pub disk: Disk,
}

impl Storaged for Rig {
    fn call(&mut self, label: usize, w: [usize; 4]) -> Option<(usize, [usize; 4])> {
        // This rig is `init`: the kernel attests that sender, and the policy is asked about it.
        let r = self.session.handle(
            sender_identity(ImageId::INIT, 1),
            (label | (4 << 16), w[0], w[1], w[2], w[3]),
            &mut self.disk,
        );
        Some((r.tag, r.words))
    }
}

impl Rig {
    pub fn blank() -> Self {
        Rig {
            session: Service::new(),
            disk: Disk {
                sectors: std::vec![[0u8; SECTOR_BYTES]; 256],
                io: Vec::new(),
                refuse_reads: false,
                bad_sector: None,
                refuse_write: None,
            },
        }
    }

    /// The next power-on: a new session over the same sectors, and an empty record of what was asked of them.
    pub fn power_on(&mut self) {
        self.session = Service::new();
        self.disk.io.clear();
    }

    pub fn writes(&self) -> Vec<u64> {
        self.disk
            .io
            .iter()
            .filter_map(|i| match i {
                Io::Write(l) => Some(*l),
                Io::Read(_) => None,
            })
            .collect()
    }

    pub fn flip(&mut self, lba: u64, byte: usize) {
        self.disk.sectors[lba as usize][byte] ^= 0xFF;
    }
}
