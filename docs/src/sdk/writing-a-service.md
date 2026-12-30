# Writing a Service

**Read against the tree at:** 0.57

A Fjell service is a standalone `no_std` Rust binary for
`riscv64gc-unknown-none-elf`, embedded into the kernel image at build time
and spawned into its own address space with an explicitly granted CSpace.

## 1. Create the crate from the canonical template

`fjell-storaged` is the canonical service template. A service lives under
`crates/services/`: that is where the tools look for the crates that only build for
the bare-metal target (`cargo xtask host-bin-tests` leaves them out by their path).
Copy the three files that make an image verbatim:

```bash
mkdir -p crates/services/fjell-mysvc/src
cp crates/services/fjell-storaged/link.ld          crates/services/fjell-mysvc/
cp crates/services/fjell-storaged/build.rs         crates/services/fjell-mysvc/
cp crates/services/fjell-storaged/src/rt.rs        crates/services/fjell-mysvc/src/
```

and write its `Cargo.toml`, with the dependency paths relative to
`crates/services/fjell-mysvc`:

```toml
[package]
name = "fjell-mysvc"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
publish = false

[[bin]]
name = "fjell-mysvc"
path = "src/main.rs"

[dependencies]
fjell-syscall     = { path = "../../fjell-syscall" }
fjell-service-api = { path = "../../fjell-service-api" }
```

Add `"crates/services/fjell-mysvc"` to the workspace `members` list in the root
`Cargo.toml`, and not to `default-members`: those are what a plain `cargo build`
builds for the host, and a service cannot be.

## 2. The entry point

A service exports `service_main`, which `rt.rs`'s `_start` jumps to (see
`crates/services/fjell-recoveryd` for a small complete one). `rt.rs` has
no panic handler in `fjell-storaged`; its `main.rs` does:

```rust
#![no_std]
#![no_main]

mod rt;

use fjell_service_api::receive::Listener;
use fjell_service_api::{ready, tags};
use fjell_syscall::{sys_debug_writeln, sys_exit, sys_ipc_reply, sys_ipc_send};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys_exit(1)
}

/// Slot 0 is the endpoint the kernel installs for an image that has one (step 3).
const EP_SLOT: u32 = 0;

// SAFETY: category=symbol-export `service_main` is this service's entry symbol, tail-called by `_start` in rt.rs; no other item in the image exports the name.
#[unsafe(no_mangle)]
pub extern "C" fn service_main() -> ! {
    sys_debug_writeln("mysvc: starting");
    // ... initialise ...
    // Signal readiness to service-manager.
    let _ = sys_ipc_send(ready::SERVICE_READY_SEND_SLOT, tags::SERVICE_READY);
    let mut rx = Listener::new("mysvc"); // fjell_service_api::receive
    loop {
        let Some(msg) = rx.recv(EP_SLOT) else {
            continue; // the receive failed: there is no message, and nobody to answer
        };
        match msg.label {
            // your labels; `msg.words` are the four words, `msg.sender` the kernel-attested sender
            _ => {
                let _ = sys_ipc_reply(tags::REFUSED); // a request this service does not know
            }
        }
    }
}
```

Rules learned from real page-fault debugging and from the IPC ABI:

- **No `static mut` state.** A service image is mapped read-and-execute only
  (`crates/fjell-kernel/src/task/spawn.rs`), so a write to any static faults. State
  is stack-resident (loop-local variables).
- **A receive that failed is not a message.** `Listener::recv` returns `None`: no
  label, no words, no sender. It has said so on the console, once, with the
  error, and yielded; answer nobody and ask again. A client waiting for one
  answer uses `receive::answer`, where `None` means there was no answer.
- **A message carries what was sent and nothing else.** A label is a `u16` and
  a *name*: `sys_ipc_reply(label)`, `sys_ipc_send(ep, label)`, `sys_ipc_call(ep, label)`
  and the rest take and return one, and add the word count themselves. A value
  (a length, an id, an epoch) goes in a word: `sys_ipc_reply4(label, [value, 0, 0, 0])`.
  A message carries up to four words and no capability; a word that was not sent
  arrives as zero, and a reply's words are zero beyond what it carries. Reply
  only through the wrappers: a hand-written `IpcReply` is refused by the callsite
  audit, because the one that left a register unset handed its caller the
  service's own state (E-183). Read the full contract in
  [IPC register layout](../abi/ipc-register-layout.md).

## 3. Register the service with the kernel and with `init`

A new service with a private endpoint is named in these places. `fleetd` is an
example of the first six:

1. `crates/fjell-abi/src/service.rs` — an `ImageId` constant
   (`FLEETD: ImageId = ImageId(0x22)`) and, for an endpoint, an `*_EP_OBJECT`
   constant. `ENDPOINT_OBJECT_COUNT` there is held by a host test.
2. `crates/fjell-kernel/src/main.rs` — allocate the endpoint with `et.alloc()`
   and `assert_eq!` it against the constant.
3. `crates/fjell-kernel/src/task/image.rs` — a
   `static MYSVC_BIN: &[u8] = include_bytes!("../../prebuilt/fjell-mysvc.bin")` and
   the image's arm in the match beside it.
4. `crates/fjell-kernel/src/task/spawn.rs` — the image's arm in the `ep_obj`
   match (its slot-0 endpoint) and any other capability it is installed with.
   Every image gets the readiness-send slot without an entry
   (`SERVICE_READY_SEND_SLOT`), which is what step 2's `sys_ipc_send` uses.
5. `crates/fjell-tools/src/qemu.rs` — the `SERVICES` list that
   `cargo xtask build-services` builds.
6. `crates/services/fjell-init/src/main.rs` — `ctx.spawn(ImageId::MYSVC, "...")`.
7. Only if `init` must wait for it: `relay_tag_for` in
   `crates/services/fjell-service-manager/src/main.rs`. `service-manager` hears
   every service's readiness and passes on to `init` only those named there
   (`storaged`, `measuredd`, `attestd` and `recoveryd` today). A wait in `init` for
   a service that is not named there **never ends**, and the boot stops at it.

Limits that a new service can hit, each with the line that says so: the task
table holds `MAX_TASKS` (40, `crates/fjell-task/src/tcb.rs`) live tasks, and
`init` says which image it could not spawn and why
(`init: cannot spawn image N: <reason> (error E)`, the reason from
`fjell_abi::spawn::spawn_refusal_reason`); a service's stack is 16 pages
(`STACK_PAGES_DEFAULT` in `spawn.rs`; `semantic-stream` has 32).

## 4. Build and test

```bash
cargo xtask build-services      # cross-build + objcopy into prebuilt/
cargo xtask build               # the kernel, which embeds those images
cargo xtask qemu-test m8        # boot and check markers
```

`cargo xtask qemu-negative <profile>` boots the kernel that is already built, so
build it first, or the run is about the previous images.

If you rebuilt the prebuilt service binaries, re-record the reproducibility
baseline and commit both together:

```bash
rm tests/repro/baseline-digests.txt
cargo run -p fjell-repro-check -- --skip-build --record-baseline
```

## 5. Authority comes last, and explicitly

A service has no authority it was not granted. Decide which endpoints and
rights it needs, grant the minimum, and remember the kernel holds one rule
for you: nothing the service mints can exceed what it was given (`cap_mint`
refuses it with `RightsExceed`).
