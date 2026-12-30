# SDK Overview

**Read against the tree at:** 0.57

`fjell-sdk` is the curated surface for service authors. It re-exports capability, IPC, syscall, and semantic intent APIs, and marks each re-export with a stability tier (`fjell_sdk::tier`). The markers are documentation, and nothing reads them.

**A re-export that is removed from the SDK is refused:** `cargo xtask abi-snapshot --verify` holds each name that a `pub use` of `fjell-sdk` makes visible, with the module it is in and the path it comes from, and a name removed, renamed with `as` or pointed at another path is named in its output (`fjell-sdk::service use sys_exit`). The order and layout of a list are not part of it. What it holds of the *item* a name points at is its signature where that item is defined in one of the eight crates it covers; `fjell-ipc` and `fjell-semantic-format`, which the SDK also re-exports from, are not among them, so for those the name and the path are held and the signature is not (E-190).

A service depends on it as its one Fjell crate. This is the example service's `Cargo.toml`; the path is the one for a crate in `crates/services/<name>`:

```toml
{{#include ../../../crates/services/fjell-example-service/Cargo.toml}}
```

`use fjell_sdk::prelude::*;` brings in the capability types (`CapHandle`, `CapKind`, `CapRights`, `CapState`), `SysError`, `SyscallNumber`, the `v0_7` tags, the v1 catalog lookups (`catalog_len`, `lookup_tag`) and `AuditKind`.

What a service's own loop uses is not in the prelude: `fjell_sdk::service` (**Provisional**) holds the receive (`Listener`, `Message`, and `answer` for a client that waits for one answer), `sys_ipc_reply4`, `sys_debug_write` and `sys_debug_writeln`, `sys_exit`, and `SERVICE_READY_SEND_SLOT`, the slot every image has for telling `service-manager` that it is ready. [Writing a service](../sdk/writing-a-service.md) is written against `fjell-sdk` alone, and the [cookbook](../sdk/cookbook.md) has what compiles.

*References RFC v0.9-001.*
