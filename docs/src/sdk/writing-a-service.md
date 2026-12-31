# Writing a Service

**Read against the tree at:** 0.57

A Fjell service is a standalone `no_std` Rust binary for
`riscv64gc-unknown-none-elf`, embedded into the kernel image at build time
and spawned into its own address space with an explicitly granted CSpace.

## 1. Create the crate by copying the example

`crates/services/fjell-example-service` is a complete service: this page holds no copy of it, it includes the files, and the build
compiles them (`cargo xtask sdk-examples` builds it for RISC-V, and is a tier of `cargo xtask test-all`). A service lives under
`crates/services/`: that is where the tools look for the crates that only build for the bare-metal target (`cargo xtask host-bin-tests`
leaves them out by their path). The example is built and **not embedded**: no image of it is in the kernel, which step 3 does for yours. Copy the crate, and name the copy:

```bash
cp -r crates/services/fjell-example-service crates/services/fjell-mysvc
sed -i 's/fjell-example-service/fjell-mysvc/' crates/services/fjell-mysvc/Cargo.toml
```

`link.ld`, `build.rs` and `src/rt.rs` make an image and are copied as they are. Its `Cargo.toml`, with the dependency path relative to
`crates/services/fjell-mysvc`, **names `fjell-sdk` and no other Fjell crate**:

```toml
{{#include ../../../crates/services/fjell-example-service/Cargo.toml}}
```

Add `"crates/services/fjell-mysvc"` to the workspace `members` list in the root
`Cargo.toml`, and not to `default-members`: those are what a plain `cargo build`
builds for the host, and a service cannot be.

## 2. The entry point

A service exports `service_main`, which `rt.rs`'s `_start` jumps to. This is the example's whole `src/main.rs`; a service takes the receive, the reply
and the console line from `fjell_sdk::service`:

```rust
{{#include ../../../crates/services/fjell-example-service/src/main.rs:all}}
```

Rules learned from real page-fault debugging and from the IPC ABI:

- **No `static mut` state.** A service image is mapped read-and-execute only
  (`crates/fjell-kernel/src/task/spawn.rs`), so a write to any static faults. State
  is stack-resident (loop-local variables).
- **A receive that failed is not a message.** `Listener::recv` returns `None`: no
  label, no words, no sender. It has said so on the console, once, with the
  error, and yielded; answer nobody and ask again. A client waiting for one
  answer uses `fjell_sdk::service::answer`, where `None` means there was no answer.
- **Answer every call before you receive again.** The kernel keeps one unanswered
  call for each service. If the next call comes first, the earlier caller waits
  for ever, and nothing reports it. Answer a request that you do not know with
  `REFUSED`.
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
example of the first seven:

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
7. `docs/src/external-design/services.md` — a row in the table that names every
   program. The `service-table` check fails without it.
8. Only if `init` must wait for it: `relay_tag_for` in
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

`cargo xtask qemu-negative <profile>` builds the services and the kernel first, so the
run is about the images in the tree. (`--no-build` boots what is already built.)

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
