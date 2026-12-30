# SDK Overview

**Read against the tree at:** 0.57

`fjell-sdk` is the curated surface for service authors. It re-exports capability, IPC, syscall, and semantic intent APIs, and marks each re-export with a stability tier (`fjell_sdk::tier`; the markers are documentation, and nothing reads them). `cargo xtask abi-snapshot --verify` holds the items this crate *defines*, and the public items of `fjell-syscall`, `fjell-cap`, `fjell-abi`, `fjell-service-api`, `fjell-semantic-v1` and `fjell-audit-format` each in its own crate (not those of `fjell-ipc` or `fjell-semantic-format`, which the SDK also re-exports); **it does not see which of them `fjell-sdk` re-exports**, so a re-export removed from the SDK is not refused by it).

A service depends on it as its one Fjell crate; this is the dependency table of the example service's `Cargo.toml`, with the path for a crate in `crates/services/<name>`:

```toml
{{#include ../../../crates/services/fjell-example-service/Cargo.toml}}
```

`use fjell_sdk::prelude::*;` brings in the capability types (`CapHandle`, `CapKind`, `CapRights`, `CapState`), `SysError`, `SyscallNumber`, the `v0_7` tags, the v1 catalog lookups (`catalog_len`, `lookup_tag`) and `AuditKind`.

What a service's own loop uses is not in the prelude: `fjell_sdk::service` (**Provisional**) holds the receive (`Listener`, `Message`, and `answer` for a client that waits for one answer), `sys_ipc_reply4`, `sys_debug_write` and `sys_debug_writeln`, `sys_exit`, and `SERVICE_READY_SEND_SLOT`, the slot every image has for telling `service-manager` that it is ready. [Writing a service](../sdk/writing-a-service.md) is written against `fjell-sdk` alone, and the [cookbook](../sdk/cookbook.md) has what compiles.

*References RFC v0.9-001.*
