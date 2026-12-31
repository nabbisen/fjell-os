# StarFive VisionFive 2

**Read against the tree at:** 0.57

**Fjell does not run on this board yet, and there is nothing to put on an SD card.** It is the board that was chosen to be the first real one (RFC-v0.12-002).
This page says what stands in the way, for somebody who wants to change that. To try Fjell, use the emulator: [Quick Start](../tutorials/quick-start.md).

## Why this board

Its documents and its firmware are open, it can be bought from more than one place, its main processor cores have the instructions that Fjell needs (RV64GC), and its serial port works
from the first moment. The Milk-V Mars has the same chip and is the second choice.

## What has to change

The kernel knows one machine, QEMU's `virt`. Its addresses are constants in `crates/fjell-kernel/src/platform/qemu_virt.rs`.

| | What the kernel expects | What the board has |
|---|---|---|
| **Being started** | To start in machine mode. Its first instruction reads the number of the processor, which only machine mode may do | Firmware that stays in machine mode and starts a system in supervisor mode. It hands over the number of the processor in `a0`, and the address of the device tree in `a1` |
| **Processor** | To run on processor 0. All others wait for ever | Processor 0 is a small helper core without memory management. The four main ones come after it |
| **Memory** | 128 MiB from `0x8000_0000` | 2 to 8 GB from `0x4000_0000`, of which the firmware keeps a part |
| **Serial port** | Registers one byte apart, and a transmitter that is always ready | Registers four bytes apart, to be written as 32-bit words. A transmitter that is busy loses the character |
| **Storage** | A virtio block device | An SD card or eMMC. **There is no driver for either** |
| **Restart** | QEMU's own reset device | Another way, through the firmware |
| **The board's description** | Looks at the header of the device tree, and reads nothing from it | A device tree that says all of the above |

`platform/starfive-visionfive2/board-profile.toml` is a first description of the board, written by hand. Nothing reads it.

## What was decided for the first real board

| Decision | Where |
|---|---|
| **The kernel compares the device tree with the profile of the board before it does anything else.** If something required is missing or in another place, it prints `FJELL-BOOT-FAIL: DTB <code> <detail>` and stops. A profile can ask for the recovery path instead | RFC-v0.12-003 |
| Every access to a device says why it is made, and which order it needs. The processor may reorder more than QEMU does. This was checked by reading, and never tried on a real chip | RFC-v0.12-004 |
| **The board starts a hundred times**, set up by somebody who did not build the system | RFC-v0.12-001 |
| **This page then says how to build, write the card, start, find faults, and erase a board.** Every command on it has been run on the board, and somebody who did not write it has followed it to the end | RFC-v0.12-005 |

What exists of each is in [Designs That Were Not Built](../requirements/designs-not-built.md#boards-and-processors). Real hardware is in the [plan](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md) as a later
subject, without a date.

## If you have one

You can help most with the first three rows of the table above: a second way into the kernel, and an answer on the serial port. Please open an issue before you start, because a new platform needs an
[RFC](../contributing/rfc-process.md).

---

*About the board: [serial port](https://doc-en.rvspace.org/VisionFive2/DG_UART/JH7110_SDK/general_uart_controller.html) (StarFive),
[processor 0](https://lkml.iu.edu/hypermail/linux/kernel/2303.3/00105.html) (Linux),
[what firmware hands over](https://docs.kernel.org/next/arch/riscv/boot.html) (Linux).*
