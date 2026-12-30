# Fjell Service Cookbook

**Read against the tree at:** 0.57

*RFC-v0.14-003 R1–R7.* A recipe is here only if its Rust block compiles against this tree. R1 and R3 compile in a service
for `riscv64gc-unknown-none-elf`; R2 is host-side code and says so. What the SDK cannot do for a service today is listed at the
end, as a list of missing things and not as recipes.

---

## R1 — Receive an IPC message and reply

```rust
use fjell_service_api::receive::Listener;
use fjell_service_api::tags;
use fjell_syscall::sys_ipc_reply4;

const EP_SLOT: u32 = 0; // the endpoint the kernel installed for this image

// In your service main loop:
let mut rx = Listener::new("mysvc");
loop {
    // `None`: the receive failed. There is no message and nobody to answer;
    // the listener has said so on the console, once, and yielded.
    let Some(msg) = rx.recv(EP_SLOT) else {
        continue;
    };
    match msg.label {
        // Reply with a label (a name, a `u16`) and the words it carries.
        tags::SERVICE_HEARTBEAT => {
            let _ = sys_ipc_reply4(tags::SERVICE_HEARTBEAT, [msg.words[0], 0, 0, 0]);
        }
        // A request this service does not know is refused, not answered with `0`.
        _ => {
            let _ = sys_ipc_reply4(tags::REFUSED, [0; 4]);
        }
    }
}
```

`Listener` is `fjell_service_api::receive`; `fjell-sdk` does not re-export it (see the end of this page).

---

## R2 — Encode a semantic intent (typed emitter, host side)

`fjell-semantic-toolkit` is host-only: it uses `std`, and a service cannot link it. This is for tools and tests that need the bytes of a catalog
entry.

```rust
use fjell_semantic_toolkit::generated::{
    UpdateStagingAdvancedArgs, emit_update_staging_advanced,
};

let mut out = [0u8; 128];
let args = UpdateStagingAdvancedArgs {
    candidate_id: 1,
    from_state: 1,
    to_state: 2,
};
// `0` is the tick: this is not running on a node, so there is no clock to read.
let n = emit_update_staging_advanced(&args, 0, &mut out).expect("emit ok");
// `out[..n]` are the encoded bytes.
```

---

## R3 — Mint a capability with fewer rights

```rust
use fjell_cap::{CapHandle, CapRights};
use fjell_abi::error::SysError;
use fjell_syscall::sys_cap_mint;

const SLOT_CHILD: u32 = 7; // an empty slot of your own CSpace

fn narrow() -> Result<(), SysError> {
    // Mint into `SLOT_CHILD` a copy of the capability in slot 1 that can only SEND.
    let parent = CapHandle(1);
    let _child = sys_cap_mint(parent, SLOT_CHILD, CapRights::SEND.0)?;
    Ok(())
}
```

The kernel refuses the call with `RightsExceed` if the new rights are not a subset of the parent's (`CSpace::mint`, invariant CAP-A), with
`SlotOccupied` if the slot is taken, and requires the `MINT` right on the parent. A **manifest does not grant anything**: see R6.

---

## R6 — Declare a CapManifest

Create `cap-manifest.toml` at the crate root:

```toml
# Required fields
service     = "my-service"
# Must not exceed SDK_API_REV; the lint refuses a larger one.
sdk_api_rev = 1

# Capability kinds you will hold
caps   = ["Endpoint", "AuditDrain", "PersistentStore"]

# Rights, the union over all the caps
rights = ["SEND", "RECV", "AUDIT_DRAIN", "READ", "WRITE"]

# IPC tags you will send or receive
ipc_tags = ["v0_7::IPC_SYNC_IMPORT", "tags::SERVICE_READY"]

# Semantic catalog tags you will emit (must exist in catalog v1)
intents = [0x0101, 0x0102]
```

A comment goes on a line of its own: the parser reads `sdk_api_rev = 1   # note` as a value that is not an integer. A manifest is a **declaration**:
nothing reads it on a node, and the cap-broker's own policy decides what is granted whatever the manifest says (`fjell-cap-manifest`'s module
documentation). It makes what a service asks for visible, and that is all it does today: nothing signs it either (R7).

Validate before bundling:

```bash
cargo xtask dev lint cap-manifest.toml   # examples/cap-manifest.toml is one that passes
# dev lint: OK  service=`my-service` sdk_api_rev=1
```

---

## R7 — Lint a manifest

```bash
# Build every service for RISC-V. A plain `cargo build -p` builds for the host, and a service cannot be.
cargo xtask build-services

# Lint the service's cap-manifest
cargo xtask dev lint cap-manifest.toml   # examples/cap-manifest.toml is one that passes
```

No command builds a service bundle yet, so there is no bundle to sign. `cargo xtask sign-bundle` signs the SHA-256 of any
file (the release checklist uses it on the release archive); a service's manifest digest is the first 16 bytes of the SHA-256
of its canonical text (`fjell_cap_manifest::manifest_digest`).

---

## What a service cannot do through `fjell-sdk` today

There is no recipe for these, because the SDK does not offer them:

- **A persistent store.** `fjell_sdk::store` does not exist. A service reaches the store through `storaged`'s protocol
  (`fjell_service_api::storaged`).
- **An audit record from a service.** `fjell_sdk::audit` exports the record *format* (`AuditKind`, `AuditRecordBin`), not a drain or an emitter.
- **The receive and the reply a service is told to use.** `fjell_service_api::receive::Listener`, `sys_ipc_reply4` and `sys_debug_writeln` are
  not re-exported; a service takes them from `fjell-service-api` and `fjell-syscall`, as every service in the tree does.

*See also: [SDK Overview](../sdk/overview.md), [Intent Catalog](../api/semantic-catalog.md)*
