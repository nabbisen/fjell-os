# Writing a Service

A Fjell service is a standalone `no_std` Rust binary for
`riscv64gc-unknown-none-elf`, embedded into the kernel image at build time
and spawned into its own address space with an explicitly granted CSpace.

## 1. Create the crate from the canonical template

`fjell-storaged` is the canonical service template. Create your crate under
`crates/` and copy its three build files verbatim:

```bash
cargo new --bin crates/fjell-mysvc
cp crates/services/fjell-storaged/link.ld          crates/fjell-mysvc/
cp crates/services/fjell-storaged/build.rs         crates/fjell-mysvc/
cp -r crates/services/fjell-storaged/.cargo        crates/fjell-mysvc/
```

Add the crate to the workspace `members` list in the root `Cargo.toml`.

## 2. The entry point

A service exports `service_main` (see `crates/services/fjell-sample-service` for the
smallest complete example):

```rust
#![no_std]
#![no_main]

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

- **No `static mut` state.** Service state must be stack-resident
  (loop-local variables); BSS writes fault in the current memory layout.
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

## 3. Register the service with the kernel

A new private-endpoint service touches four places:

1. `crates/fjell-kernel/src/main.rs` — allocate its endpoint (`et.alloc()`).
2. `crates/fjell-kernel/src/task/spawn.rs` — add the spawn `match` arm for
   the new image.
3. init's CSpace setup — `cs.install_raw` the endpoint capability so init
   (or the intended client) can reach it.
4. The client side — call `wait_service_ready` before the first IPC, so the
   service has signalled readiness.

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
rights it needs, grant the minimum, and remember the proved invariant works
for you: nothing the service mints can exceed what it was given.
