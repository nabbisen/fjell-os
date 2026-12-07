//! **`disk explain <image>`: what a node's image holds, read without being touched** (RFC-0.55-002 item B).
//!
//! It prints the boot's own two reports, in the boot's order: the store's recovery
//! ([`Recovery::report`](fjell_store_format::recovery::Recovery::report)), then the boot-control selection
//! ([`BcbDiskSelection::report`]). It adds no line, makes no judgement they do not and gives no advice.
//!
//! **The reports are handed the image as a [`SectorSource`]**, which has one method and it reads: [`explain`] has nothing it could
//! write with. The file under it is opened for reading.
//!
//! It confers no authority and is no step of any recovery procedure (ADR-0.55-001): it says what is there.

use fjell_store_format::recovery::{ReadFailed, SectorSource, recover};
use fjell_store_format::{LBA_BOOT_CTL_A_START, LBA_BOOT_CTL_B_START, LBA_LOG_START, SECTOR_BYTES};
use fjell_upgrade_format::{BcbDiskSelection, select_bcb_sectors};
use std::fmt;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::process::ExitCode;

/// The smallest file that holds every sector the layout fixes: both boot-control mirrors, both superblocks, the log's first sector.
const SMALLEST_IMAGE: u64 = (LBA_LOG_START + 1) * SECTOR_BYTES as u64;

/// An image file open **for reading**.
pub(crate) struct Image(File);

/// Why a path is not an image to be read. No verdict is given of one.
#[derive(Debug)]
pub(crate) enum NotAnImage {
    Unopenable(std::io::Error),
    NotAFile,
    PartSector(u64),
    TooShort(u64),
}

impl fmt::Display for NotAnImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NotAnImage::Unopenable(e) => write!(f, "cannot be opened: {e}"),
            NotAnImage::NotAFile => f.write_str("is not a regular file"),
            NotAnImage::PartSector(len) => write!(
                f,
                "is {len} bytes, which is not a whole number of {SECTOR_BYTES}-byte sectors"
            ),
            NotAnImage::TooShort(len) => write!(
                f,
                "is {len} bytes; an image holds at least {SMALLEST_IMAGE}"
            ),
        }
    }
}

impl Image {
    pub(crate) fn open(path: &Path) -> Result<Image, NotAnImage> {
        // Asked before the open: opening a pipe waits for its writer.
        let meta = std::fs::metadata(path).map_err(NotAnImage::Unopenable)?;
        if !meta.is_file() {
            return Err(NotAnImage::NotAFile);
        }
        if meta.len() % SECTOR_BYTES as u64 != 0 {
            return Err(NotAnImage::PartSector(meta.len()));
        }
        if meta.len() < SMALLEST_IMAGE {
            return Err(NotAnImage::TooShort(meta.len()));
        }
        File::open(path).map(Image).map_err(NotAnImage::Unopenable)
    }
}

impl SectorSource for Image {
    fn read_sector(&mut self, lba: u64, out: &mut [u8; SECTOR_BYTES]) -> Result<(), ReadFailed> {
        self.0
            .seek(SeekFrom::Start(lba * SECTOR_BYTES as u64))
            .map_err(|_| ReadFailed)?;
        self.0.read_exact(out).map_err(|_| ReadFailed)
    }
}

/// The two boot-control sectors, as the selection takes them.
pub(crate) fn boot_control_selection<S: SectorSource>(image: &mut S) -> BcbDiskSelection {
    let mut a = [0u8; SECTOR_BYTES];
    let mut b = [0u8; SECTOR_BYTES];
    let a = image
        .read_sector(LBA_BOOT_CTL_A_START, &mut a)
        .is_ok()
        .then_some(&a[..]);
    let b = image
        .read_sector(LBA_BOOT_CTL_B_START, &mut b)
        .is_ok()
        .then_some(&b[..]);
    select_bcb_sectors(a, b)
}

/// Both reports, the store's first as the boot reads it first.
pub(crate) fn explain<S: SectorSource, W: fmt::Write>(image: &mut S, out: &mut W) -> fmt::Result {
    recover(image).report(out)?;
    boot_control_selection(image).report(out)
}

/// `disk explain <image>`. **Exit 0 whatever the reports say** -- reporting a damaged disk is not failing; non-zero only where there is
/// no report.
pub(crate) fn cmd_disk(args: &[String]) -> ExitCode {
    let [what, path] = args else {
        eprintln!("usage: cargo xtask disk explain <image>");
        return ExitCode::FAILURE;
    };
    if what != "explain" {
        eprintln!("usage: cargo xtask disk explain <image>");
        return ExitCode::FAILURE;
    }
    let mut image = match Image::open(Path::new(path)) {
        Ok(image) => image,
        Err(why) => {
            eprintln!("disk explain: {path} {why}");
            return ExitCode::FAILURE;
        }
    };
    let mut report = String::new();
    // A `String` takes everything; a failed write to the terminal or a closed pipe is a failure, not a panic.
    if explain(&mut image, &mut report).is_err()
        || std::io::stdout().write_all(report.as_bytes()).is_err()
    {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests;
