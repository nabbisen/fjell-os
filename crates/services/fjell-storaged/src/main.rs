//! storaged — virtio-blk I/O service (M7).
//! QEMU virt RISC-V: virtio-mmio version 1 (legacy), QueueAlign=64, QueuePFN=pa>>12.
#![no_std]
#![no_main]
// RFC-0.37-002 (closes E-082): re-derived, not inherited -- confirmed real
// by deleting this allow and building (re-run at 0.50 when `BUS_OFFSETS` stopped being dead: 12, not 13). Covers: the nine v2-only virtio-mmio
// register offsets (`R_DEV_FEAT_SEL`..`R_QUEUE_DEV_HI`, already commented
// "unused in v1 mode" -- this driver runs the v1 legacy register set only),
// plus `OFF_DESC`, `READ_DATA` and `REGION_BASE`, each
// declared for documentation/future use alongside constants this file does
// read. Kept crate-level: 12 single-purpose constants scattered through a
// hardware register map, not a handful of loop-local bindings -- item-level
// annotation on each would not narrow what it covers, only how it is spelled.
#![allow(dead_code)]
mod rt;

use core::sync::atomic::{Ordering, fence};
use fjell_abi::error::SysError;
use fjell_syscall::{
    sys_clock_now_ns, sys_debug_write, sys_debug_writeln, sys_dma_alloc, sys_exit, sys_mmio_map,
    sys_mmio_unmap, sys_yield,
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_debug_writeln("storaged: panic");
    sys_exit(1);
}

// ── virtio-mmio register offsets (v1 legacy) ─────────────────────────────────
// v1 legacy virtio-mmio register offsets (from virtio-mmio.h spec)
const R_DRV_FEATURES: usize = 0x020; // DriverFeatures (write) — 32-bit
const R_GUEST_PAGE: usize = 0x028; // GuestPageSize (write) — page size (v1 only)
const R_QUEUE_SEL: usize = 0x030; // QueueSel
const R_QUEUE_NUM: usize = 0x038; // QueueNum
const R_QUEUE_ALIGN: usize = 0x03C; // QueueAlign (v1 only)
const R_QUEUE_PFN: usize = 0x040; // QueuePFN (write, v1 only) — page frame number
const R_QUEUE_NOTIFY: usize = 0x050; // QueueNotify
const R_STATUS: usize = 0x070; // Status
const R_INT_STATUS: usize = 0x060; // InterruptStatus (read)
// v2-only constants (unused in v1 mode)
const R_DEV_FEAT_SEL: usize = 0x014;
const R_DRV_FEAT_SEL: usize = 0x024;
const R_QUEUE_READY: usize = 0x044;
const R_QUEUE_DESC_LO: usize = 0x080;
const R_QUEUE_DESC_HI: usize = 0x084;
const R_QUEUE_DRV_LO: usize = 0x090;
const R_QUEUE_DRV_HI: usize = 0x094;
const R_QUEUE_DEV_LO: usize = 0x0A0;
const R_QUEUE_DEV_HI: usize = 0x0A4;

// ── virtio device status bits ─────────────────────────────────────────────────
const S_ACK: u32 = 1;
const S_DRIVER: u32 = 2;
const S_DRIVER_OK: u32 = 4;
const S_FAILED: u32 = 128;

// ── virtio-blk constants ──────────────────────────────────────────────────────
const BLK_T_IN: u32 = 0;
const BLK_T_OUT: u32 = 1;
const BLK_S_OK: u8 = 0;
const DESC_NEXT: u16 = 1;
const DESC_WRITE: u16 = 2;

// ── Queue layout in the DMA page ─────────────────────────────────────────────
// With QueueAlign=64, QueueNum=4:
//   Descriptors:  4 × 16 = 64 bytes  at pa + 0
//   Avail ring:   6 + 4×2 = 14 bytes at pa + 64  (ALIGN(64,64))
//   Used ring:    6 + 4×8 = 38 bytes at pa + 128 (ALIGN(64+14,64))
const QUEUE_SIZE: u32 = 4;
const OFF_DESC: usize = 0;
const OFF_AVAIL: usize = 64;
const OFF_USED: usize = 128;
const OFF_HEADER: usize = 256; // virtio_blk_req (16 bytes)
const OFF_DATA: usize = 272; // sector data (512 bytes)
const OFF_STATUS: usize = 784; // status byte (1 byte)

// ── IPC message tags (from fjell-service-api) ─────────────────────────────────
// Protocol constants from fjell-service-api::storaged (RFC 019)
// (RFC-0.28-001: the old private READY tag, 0x200, is gone — readiness now
// goes through the generic `tags::SERVICE_READY` protocol; see `send_ready`.)
const WRITE_BEGIN: usize = 0x201;
const WRITE_CHUNK: usize = 0x202;
const WRITE_COMMIT: usize = 0x203;
const WRITE_ACK: usize = 0x204;
const WRITE_OK: usize = 0x205;
const WRITE_ERR: usize = 0x206;
const READ_BEGIN: usize = 0x207;
const READ_CHUNK: usize = 0x208;
const READ_COMMIT: usize = 0x209;
const READ_ACK: usize = 0x20A;
const READ_DATA: usize = 0x20B;
const READ_OK: usize = 0x20C;
const READ_ERR: usize = 0x20D;

// ── Cap slots in storaged's CSpace ───────────────────────────────────────────
// Slot 0: IPC endpoint (object ID 1, private to init+storaged)
// Slot 2: DmaRegion cap
// Slot 34: MmioRegion cap for virtio-mmio region (base 0x1000_1000)
const EP_SLOT: u32 = 0;
const DMA_SLOT: u32 = 2;
/// Slot 3: the `Clock` cap, `CLOCK_READ` only (RFC-0.42-002). Read in `do_io` to report
/// how long a poll took; **never to decide anything** -- see [`POLL_ROUNDS`].
const CLOCK_SLOT: u32 = 3;
const MMIO_SLOT: u16 = 34;
const REGION_BASE: usize = 0x1000_1000;

use fjell_cap::CapHandle;
use fjell_service_api::storaged as storaged_codec;

// ── MMIO helpers ──────────────────────────────────────────────────────────────
#[inline(always)]
// SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
unsafe fn rd32(base: usize, off: usize) -> u32 {
    // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
    // MMIO-ORDER: status_read
    unsafe { core::ptr::read_volatile((base + off) as *const u32) }
}
#[inline(always)]
// SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
unsafe fn wr32(base: usize, off: usize, val: u32) {
    // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
    // MMIO-ORDER: device_kick
    unsafe { core::ptr::write_volatile((base + off) as *mut u32, val) }
}

// ── Descriptor write ──────────────────────────────────────────────────────────
// SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
unsafe fn write_desc(va: usize, idx: usize, addr: u64, len: u32, flags: u16, next: u16) {
    // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
    unsafe {
        let p = (va + idx * 16) as *mut u8;
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile(p.add(0) as *mut u64, addr);
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile(p.add(8) as *mut u32, len);
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile(p.add(12) as *mut u16, flags);
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile(p.add(14) as *mut u16, next);
    }
}

// ── Avail ring push ───────────────────────────────────────────────────────────
// SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
unsafe fn avail_push(va: usize, head: u16) {
    // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
    unsafe {
        let idx_ptr = (va + OFF_AVAIL + 2) as *mut u16;
        // MMIO-ORDER: descriptor_publish
        let idx = core::ptr::read_volatile(idx_ptr);
        let slot = (idx as usize) % (QUEUE_SIZE as usize);
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile((va + OFF_AVAIL + 4 + slot * 2) as *mut u16, head);
        fence(Ordering::SeqCst);
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile(idx_ptr, idx.wrapping_add(1));
    }
}

// ── Used ring index ───────────────────────────────────────────────────────────
// SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
unsafe fn used_idx(va: usize) -> u16 {
    // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
    // MMIO-ORDER: status_read
    unsafe { core::ptr::read_volatile((va + OFF_USED + 2) as *const u16) }
}

// ── What an I/O that did not complete looks like (RFC-0.41-006, E-104) ───────

/// How many times `do_io` polls the used ring before giving up. **A count of poll rounds,
/// not a duration**: each round is a `sys_yield`, so the wall time it allows depends on how
/// often this service is rescheduled, and Fjell gives user space no clock to say otherwise
/// (E-106). The single copy of the bound; the failure line prints the count actually reached.
///
/// RFC-0.42-002: the clock now exists, and **the bound is still this count.** The failure
/// line reports the time the polling took, as an added field, so a reader can tell what 500,000
/// rounds came to on that host; it does not shorten, extend or replace the budget. `do_io`
/// gives up at the same round it always did.
const POLL_ROUNDS: u32 = 500_000;

/// Print `v` as `0x` and eight hex digits.
fn put_hex(v: u32) {
    sys_debug_write("0x");
    for shift in (0..8).rev() {
        let d = ((v >> (shift * 4)) & 0xF) as u8;
        let c = if d < 10 { b'0' + d } else { b'a' + (d - 10) };
        fjell_syscall::sys_debug_write_byte(c);
    }
}

/// Print `v` in decimal. For counts; a register value is printed with [`put_hex`].
fn put_dec(mut v: u32) {
    let mut buf = [0u8; 10];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    for b in &buf[i..] {
        fjell_syscall::sys_debug_write_byte(*b);
    }
}

/// Print `v` in decimal (a 64-bit count: nanoseconds).
fn put_dec64(mut v: u64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    for b in &buf[i..] {
        fjell_syscall::sys_debug_write_byte(*b);
    }
}

/// How many times the scan retries a map the kernel refused for *this task's* share (RFC-0.51-002 D6). Each retry is a `sys_yield`, so
/// the wait is in scheduler turns, not time; the bound exists so that a leak of our own mappings is a stated failure and not a spin.
const MAP_QUOTA_RETRIES: u32 = 8;

/// Say **which limit** stopped the scan and exit: the operator reads the reason and the error code, not a bare `no blk`.
fn no_blk_because(reason: &str, e: SysError) -> ! {
    sys_debug_write("storaged: no blk (");
    sys_debug_write(reason);
    sys_debug_write("; error ");
    put_dec((-(e as isize)) as u32);
    sys_debug_writeln(")");
    sys_exit(1);
}

/// The one line the scan says (RFC-0.50-003 D3/D4), and, only if a release was refused, a second that says so. The numbers vary, the
/// form does not: **`0 released, 8 unmappable` cannot read as a clean scan** because every count is printed, and a refused release
/// changes the second number and adds the second line -- which the profiles require absent.
fn report_scan(
    bus: Option<usize>,
    released: u32,
    refused: u32,
    unmappable: u32,
    last_refusal: isize,
) {
    match bus {
        Some(b) => {
            sys_debug_write("storaged: virtio-blk found on transport ");
            put_dec(b as u32);
        }
        None => sys_debug_write("storaged: no virtio-blk on any transport"),
    }
    sys_debug_write("; released ");
    put_dec(released);
    sys_debug_write(" unused mapping(s), ");
    put_dec(refused);
    sys_debug_write(" refused, ");
    put_dec(unmappable);
    sys_debug_writeln(" unmappable");
    if refused > 0 {
        sys_debug_write("storaged: ");
        put_dec(refused);
        sys_debug_write(" transport mapping(s) not released (last error code ");
        put_dec64(last_refusal.unsigned_abs() as u64);
        sys_debug_writeln(")");
    }
}

/// Read the clock, in nanoseconds, or `None` if the kernel refuses (no `Clock` cap, or no
/// `CLOCK_READ`). A failed read costs the report its duration and nothing else: it is
/// observation only and no decision in this service depends on it.
fn clock_ns() -> Option<u64> {
    sys_clock_now_ns(CapHandle::new(CLOCK_SLOT as u16, 0)).ok()
}

/// An I/O did not complete within the poll budget. Say what the device and the queue
/// look like, **once, on the failure path only** -- nothing here runs when an I/O
/// succeeds, and it allocates nothing.
///
/// This exists so that the next failure classifies itself. `status` has bit `0x40`
/// (`NEEDS_RESET`) or `0x80` (`FAILED`) set when the device itself decided the queue
/// was bad, which is a memory-corruption signature; `0x07` with `used == prev`,
/// `avail == prev + 1` and `req_status` still `0xff` is a request the device was given
/// and never completed, which is a slow or stalled host. Which of the two it is decided
/// where E-104's cause was: three natural captures on 2026-11-03 all printed the second
/// shape, and E-104 is closed on it (a host write that does not complete inside the budget,
/// with the device healthy). The line stays, because it is what classifies the next one.
///
/// `isr` is dumped but **is not a discriminator**: its bit 0 (`VRING`) latches on the
/// first completion of the boot and this driver never writes InterruptACK, so it stays
/// set and says nothing about the request that stalled.
///
/// `rounds` is the number of poll rounds actually spent, printed as a count with its
/// unit. `started` is the clock reading taken just before the first poll round
/// (RFC-0.42-002); the line also says how long the polling took, as `elapsed_ns=` -- a
/// measured duration, in the unit its name states, or `unavailable` if the clock could not
/// be read. It is reported and never acted on: the give-up condition is the round count.
///
/// # Safety
/// `mmio` and `va` are this driver's mapped device window and DMA page.
// SAFETY: category=raw-pointer-deref reads of this driver's own mapped MMIO window and DMA page.
unsafe fn report_io_incomplete(
    mmio: usize,
    va: usize,
    lba: u64,
    prev: u16,
    rounds: u32,
    started: Option<u64>,
) {
    // Read the clock first, before anything below: the duration is the polling, not the
    // time this report spends reading registers.
    let ended = clock_ns();
    // Each read below is a status read -- it only observes; nothing is written to the device.
    // SAFETY: category=raw-pointer-deref reads of this driver's own mapped MMIO window and DMA page.
    let (status, isr, avail, used, hdr_ty, hdr_st) = unsafe {
        // MMIO-ORDER: status_read
        let status = rd32(mmio, R_STATUS);
        // MMIO-ORDER: status_read
        let isr = rd32(mmio, R_INT_STATUS);
        // MMIO-ORDER: status_read
        let avail = core::ptr::read_volatile((va + OFF_AVAIL + 2) as *const u16);
        let used = used_idx(va);
        // MMIO-ORDER: status_read
        let hdr_ty = core::ptr::read_volatile((va + OFF_HEADER) as *const u32);
        // MMIO-ORDER: status_read
        let hdr_st = core::ptr::read_volatile((va + OFF_STATUS) as *const u8);
        (status, isr, avail, used, hdr_ty, hdr_st)
    };
    // Two lines, written back to back with nothing between them. The console splits a line
    // longer than the kernel's `DBG_LINE` (160) with a `[cont]` marker, possibly in the middle
    // of a field; all eight fields on one line with a prefix that names a count come to 187,
    // so they are two deliberate lines, each far under the bound, each carrying the stable
    // prefix `storaged: io incomplete` so either can be found alone. `lba` is not repeated on
    // the second: `init` exits on the first M6 error and nothing else makes progress meanwhile.
    sys_debug_write("storaged: io incomplete after ");
    put_dec(rounds);
    sys_debug_write(" poll rounds lba=");
    put_hex(lba as u32);
    sys_debug_write(" hdr_type=");
    put_hex(hdr_ty);
    sys_debug_write(" elapsed_ns=");
    match (started, ended) {
        // Monotone, so `ended >= started`; saturate rather than trust it blindly.
        (Some(a), Some(b)) => put_dec64(b.saturating_sub(a)),
        _ => sys_debug_write("unavailable"),
    }
    sys_debug_writeln("");
    sys_debug_write("storaged: io incomplete state status=");
    put_hex(status);
    sys_debug_write(" isr=");
    put_hex(isr);
    sys_debug_write(" avail=");
    put_hex(avail as u32);
    sys_debug_write(" used=");
    put_hex(used as u32);
    sys_debug_write(" prev=");
    put_hex(prev as u32);
    sys_debug_write(" req_status=");
    put_hex(hdr_st as u32);
    sys_debug_writeln("");
}

// ── Single virtio-blk I/O (returns true on success) ──────────────────────────
fn do_io(mmio: usize, va: usize, pa: usize, lba: u64, write: bool) -> bool {
    // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
    unsafe {
        // Build virtio_blk_req header.
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile(
            (va + OFF_HEADER) as *mut u32,
            if write { BLK_T_OUT } else { BLK_T_IN },
        );
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile((va + OFF_HEADER + 4) as *mut u32, 0);
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile((va + OFF_HEADER + 8) as *mut u64, lba);
        // MMIO-ORDER: descriptor_publish
        core::ptr::write_volatile((va + OFF_STATUS) as *mut u8, 0xFF);
        fence(Ordering::SeqCst);

        // Descriptor chain: header (r) → data (r/w) → status (w).
        let data_flags = if write {
            DESC_NEXT
        } else {
            DESC_NEXT | DESC_WRITE
        };
        write_desc(va, 0, (pa + OFF_HEADER) as u64, 16, DESC_NEXT, 1);
        write_desc(va, 1, (pa + OFF_DATA) as u64, 512, data_flags, 2);
        write_desc(va, 2, (pa + OFF_STATUS) as u64, 1, DESC_WRITE, 0);
        fence(Ordering::SeqCst);

        let prev = used_idx(va);
        avail_push(va, 0);
        fence(Ordering::SeqCst);

        // Ring doorbell. Write QueueNotify twice to ensure both the direct
        // path (virtio_queue_notify) and the ioeventfd path are triggered.
        wr32(mmio, R_QUEUE_NOTIFY, 0);
        fence(Ordering::SeqCst);

        // Poll for completion. The clock is read once here, to say afterwards how long the
        // polling took; nothing below branches on it (RFC-0.42-002 R5).
        let started = clock_ns();
        let mut t = 0u32;
        loop {
            fence(Ordering::SeqCst);
            if used_idx(va) != prev {
                break;
            }
            t += 1;
            if t >= POLL_ROUNDS {
                // Already inside this function's `unsafe` block, which is what
                // `report_io_incomplete` requires: this driver's own mapped window and DMA page.
                report_io_incomplete(mmio, va, lba, prev, t, started);
                return false;
            }
            // Ring doorbell again every 1000 iterations to retrigger if missed
            if t % 1000 == 0 {
                wr32(mmio, R_QUEUE_NOTIFY, 0);
                fence(Ordering::SeqCst);
            }
            sys_yield();
        }

        // MMIO-ORDER: status_read
        let st = core::ptr::read_volatile((va + OFF_STATUS) as *const u8);
        st == BLK_S_OK
    }
}

fn send_ready() {
    // RFC-0.28-001: previously sent the storaged READY tag (0x200) to this
    // service's own endpoint (`EP_SLOT`), where `init`'s `wait_storaged_ready`
    // used to receive it directly. `init` no longer holds a receive
    // capability there (narrowed to `CALL` — see
    // `crates/fjell-kernel/src/main.rs`'s init-CSpace bootstrap section),
    // so that send would now block forever with no receiver — reproduced
    // live as a total boot hang before this fix (see
    // rfcs/answers/RFC-0.28-001-readiness-topology-answer.md §0.1). Sends the
    // generic `SERVICE_READY` to service-manager's dedicated endpoint
    // instead; service-manager relays it to `init` on `init`'s new relay
    // slot.
    // RFC-0.28-002: was a hand-rolled asm block; now the audited wrapper.
    let _ = fjell_syscall::sys_ipc_send(
        fjell_service_api::ready::SERVICE_READY_SEND_SLOT,
        fjell_service_api::tags::SERVICE_READY,
    );
}

/// Block until a call arrives on our endpoint.
/// Returns (tag, w0, w1, w2, w3).
fn recv_call() -> (usize, usize, usize, usize, usize) {
    // RFC-0.28-002: was a hand-rolled `IpcRecv` asm block; `sys_ipc_recv_msg`
    // is a correct superset (also returns the sender identity, unused here).
    match fjell_syscall::sys_ipc_recv_msg(EP_SLOT) {
        Ok((tag, w0, w1, w2, w3, _sender)) => (tag, w0, w1, w2, w3),
        Err(_) => (0, 0, 0, 0, 0),
    }
}

fn reply(tag: usize) {
    // RFC-0.28-002: was a hand-rolled asm block; now the audited wrapper.
    let _ = fjell_syscall::sys_ipc_reply(tag);
}

// ── service_main ──────────────────────────────────────────────────────────────
// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    // 1. Find virtio-blk MMIO.
    //    QEMU virt assigns drives to virtio-mmio buses in reverse order: the first device created takes the HIGHEST slot. So scan
    //    from 7 down to 0 (`BUS_OFFSETS` is that table) for DeviceID=2 (blk) -- on every profile that attaches blk first, blk is
    //    found on the first read. (Until 0.50 the comment said this and the loop counted UP from 0, mapping all eight transports
    //    and finding blk on the last; `BUS_OFFSETS`, the constant that would have shown the contradiction, was dead and silenced
    //    by this crate's `allow(dead_code)`.)
    //
    //    **A transport that is not blk is released the moment it fails the test** (RFC-0.50-003): a long-lived service must not
    //    hold seven mappings of transports it will never touch. Which transport blk occupies is a function of the QEMU command
    //    line, not of the machine -- a NIC created before blk puts blk on slot 6 -- so the scan *probes and releases* and does
    //    not assume "highest".
    //
    //    A refusal to release is bookkeeping, not a verdict on the device: the scan carries on and the count is printed, so a
    //    release that stops working fails a gate instead of being absorbed (and instead of failing the boot).
    const MAGIC_VALUE: u32 = 0x7472_6976;
    const DEVICE_ID_BLK: u32 = 2;
    const BUS_OFFSETS: [usize; 8] = [
        0x7000, 0x6000, 0x5000, 0x4000, 0x3000, 0x2000, 0x1000, 0x0000,
    ];
    let mmio_cap = CapHandle::new(MMIO_SLOT, 0);
    let mut released = 0u32;
    let mut refused = 0u32;
    let mut unmappable = 0u32;
    let mut last_refusal = 0isize;
    let mmio: usize = {
        let mut found = 0usize;
        let mut found_bus = 0usize;
        for &off in BUS_OFFSETS.iter() {
            // RFC-0.51-002 D6 (E-138): **which limit refused decides what to do.** *"You are over your share"* (`MmioQuotaExceeded`) is retryable
            // -- another map of ours may not have been released yet, and the condition is ours to fix -- so retry a bounded number of times
            // with a yield between, then exit **naming the reason**. *"The system is out"* (`MmioTableFull`, or `NoMemory` from the allocator)
            // is not retryable by this task: nothing it can do will help, so it exits at once and says which. Any other refusal means this
            // one transport is not mappable, and the scan carries on as before.
            let mut tries = 0u32;
            let va = loop {
                match sys_mmio_map(mmio_cap, off, 0x1000) {
                    Ok(v) if v != 0 => break Some(v),
                    Err(SysError::MmioQuotaExceeded) if tries < MAP_QUOTA_RETRIES => {
                        tries += 1;
                        sys_yield();
                    }
                    Err(e @ SysError::MmioQuotaExceeded) => no_blk_because(
                        "this task is at its device-mapping quota and a retry did not help",
                        e,
                    ),
                    Err(e @ SysError::MmioTableFull) => {
                        no_blk_because("the device-mapping table is full", e)
                    }
                    Err(e @ SysError::NoMemory) => {
                        no_blk_because("the frame allocator is out of memory", e)
                    }
                    // Not mapped, so there is nothing to release: neither a release nor a refusal.
                    _ => break None,
                }
            };
            let Some(va) = va else {
                unmappable += 1;
                continue;
            };
            // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
            let magic = unsafe { rd32(va, 0x000) };
            // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
            let devid = unsafe { rd32(va, 0x008) };
            // RFC-0.34-002 D9: this used to write a non-printable probe byte
            // (`0x90 + devid`) to the console on every scan iteration -- debug
            // residue with no reader, and the source of E-062's eight-byte prefix.
            // Removed; the scan's result is what matters, not its progress.
            if magic == MAGIC_VALUE && devid == DEVICE_ID_BLK {
                found = va;
                found_bus = off / 0x1000;
                break;
            }
            // A miss that was mapped: give it back now.
            match sys_mmio_unmap(mmio_cap, va) {
                Ok(()) => released += 1,
                Err(e) => {
                    refused += 1;
                    last_refusal = e as isize;
                }
            }
        }
        if found == 0 {
            sys_debug_writeln("storaged: no blk");
            report_scan(None, released, refused, unmappable, last_refusal);
            sys_exit(1);
        }
        report_scan(Some(found_bus), released, refused, unmappable, last_refusal);
        found
    };

    // 2. Allocate and zero DMA page.
    let (va, pa) = match sys_dma_alloc(DMA_SLOT, 4096) {
        Ok(p) => p,
        Err(_) => {
            sys_debug_writeln("storaged: dma fail");
            sys_exit(1);
        }
    };
    // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
    unsafe {
        core::ptr::write_bytes(va as *mut u8, 0, 4096);
    }

    // 3. virtio-blk v1 legacy init.
    //    DMA layout with QueueAlign=64, QueueSize=4:
    //      pa+0   = desc table (64 B), pa+64 = avail ring (14 B),
    //      pa+128 = used ring  (38 B), pa+256 = req header (16 B),
    //      pa+272 = data buf  (512 B), pa+784 = status byte (1 B)
    // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
    unsafe {
        wr32(mmio, R_STATUS, 0);
        fence(Ordering::SeqCst);
        wr32(mmio, R_STATUS, S_ACK);
        wr32(mmio, R_STATUS, S_ACK | S_DRIVER);
        wr32(mmio, R_DRV_FEATURES, 0);
        // Write DRIVER_OK BEFORE queue setup so ioeventfd is started when
        // vring.num=0 — no queue is registered → no ioeventfd at 0x050.
        // This forces all QueueNotify writes through the direct synchronous path.
        wr32(mmio, R_STATUS, S_ACK | S_DRIVER | S_DRIVER_OK);
        fence(Ordering::SeqCst);
        // Now set up queue (after DRIVER_OK, no ioeventfd retrigger for queues)
        wr32(mmio, R_GUEST_PAGE, 4096);
        wr32(mmio, R_QUEUE_SEL, 0);
        wr32(mmio, R_QUEUE_NUM, QUEUE_SIZE);
        wr32(mmio, R_QUEUE_ALIGN, 64);
        wr32(mmio, R_QUEUE_PFN, (pa >> 12) as u32);
        fence(Ordering::SeqCst);
        if rd32(mmio, R_STATUS) & S_FAILED != 0 {
            sys_debug_writeln("storaged: device failed");
            sys_exit(1);
        }
    }

    // 4. Signal readiness and enter service loop.
    send_ready();
    sys_debug_writeln("M6: storaged ready");

    let mut buf = [0u8; 512];
    let mut chunk_off = 0usize;
    let mut lba = 0u64;

    loop {
        // `recv_call` returns (tag, w0, w1, w2, w3): four DATA words. This used to bind the
        // second to `_badge` and throw it away, so every field was read one word late (E-105,
        // RFC-0.42-003). The words are not unpacked here at all now: the shared decode in
        // `fjell_service_api::storaged` takes the whole receive, and is tested on the host.
        let recv = recv_call();
        let tag = recv.0 & 0xFFFF;
        match tag {
            WRITE_BEGIN => {
                lba = storaged_codec::decode_begin(recv);
                chunk_off = 0;
                // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
                unsafe {
                    core::ptr::write_bytes(buf.as_mut_ptr(), 0, 512);
                }
                // RFC-0.34-002 D9: a non-printable probe byte removed (see above).
                reply(WRITE_ACK);
            }
            WRITE_CHUNK => {
                if chunk_off + 32 <= 512 {
                    let bytes = storaged_codec::decode_chunk(recv);
                    buf[chunk_off..chunk_off + 32].copy_from_slice(&bytes);
                    chunk_off += 32;
                }
                reply(WRITE_ACK);
            }
            WRITE_COMMIT => {
                // Copy buffered chunk data into DMA area before I/O
                // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
                unsafe {
                    core::ptr::copy_nonoverlapping(buf.as_ptr(), (va + OFF_DATA) as *mut u8, 512);
                }
                // RFC-0.34-002 D9: a non-printable probe byte removed (see above).
                let ok = do_io(mmio, va, pa, lba, true);
                reply(if ok { WRITE_OK } else { WRITE_ERR });
            }
            READ_BEGIN => {
                // Same shape as WRITE_BEGIN, and it had the same one-word-late binding.
                lba = storaged_codec::decode_begin(recv);
                chunk_off = 0;
                reply(READ_ACK);
            }
            READ_COMMIT => {
                let ok = do_io(mmio, va, pa, lba, false);
                if ok {
                    // SAFETY: category=raw-pointer-deref IPC buffer pointer is valid for the duration of the syscall; no aliasing with kernel state.
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            (va + OFF_DATA) as *const u8,
                            buf.as_mut_ptr(),
                            512,
                        );
                    }
                    reply(READ_OK);
                } else {
                    reply(READ_ERR);
                }
            }
            READ_CHUNK => {
                chunk_off += 32;
                reply(READ_CHUNK); // placeholder; READ not used in M7
            }
            _ => {
                reply(0);
            }
        }
    }
}
