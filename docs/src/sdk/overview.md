# SDK Overview

**Read against the tree at:** 0.57

`fjell-sdk` is the curated surface for service authors. It re-exports capability, IPC, syscall, and semantic intent APIs, and marks each re-export with a stability tier (`fjell_sdk::tier`; the markers are documentation, and nothing reads them: what holds the surface is the ABI snapshot, `cargo xtask abi-snapshot --verify`).

```toml
[dependencies]
# for a crate in crates/services/<name>
fjell-sdk = { path = "../../fjell-sdk" }
```

`use fjell_sdk::prelude::*;` brings in the capability types (`CapHandle`, `CapKind`, `CapRights`, `CapState`), `SysError`, `SyscallNumber`, the `v0_7` tags, the v1 catalog lookups (`catalog_len`, `lookup_tag`) and `AuditKind`.

It does not bring in what a service loop uses: the receive (`fjell_service_api::receive::Listener`), `sys_ipc_reply4` and `sys_debug_writeln` are not re-exported, and a service takes them from `fjell-service-api` and `fjell-syscall`. [Writing a service](../sdk/writing-a-service.md) says how a service is made, and the [cookbook](../sdk/cookbook.md) has what compiles.

*References RFC v0.9-001.*
