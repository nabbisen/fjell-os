# SDK Overview

**Read against the tree at:** 0.57

`fjell-sdk` is the one Fjell crate that a service depends on. It collects what a service needs from the crates below it, and says how stable each part is. This is the `Cargo.toml` of the example service:

```toml
{{#include ../../../crates/services/fjell-example-service/Cargo.toml}}
```

## What is in it

| Module | What it gives you | Stability |
|---|---|---|
| `service` | The loop of a service: `Listener`, `Message`, `answer` and `sys_ipc_reply4`. A line on the console, the end of the task, and the slot for telling that it is ready | Provisional |
| `syscall` | The other calls: `sys_ipc_call`, `sys_ipc_send`, and copying, narrowing and dropping your own capabilities | Stable |
| `cap` | `CapHandle`, `CapKind`, `CapRights`, `CapState`, `ObjectScope` | Stable |
| `abi` | `SysError`, `SyscallNumber`, `ImageId`, `ServiceId`, `TaskLifecycle`, `LeaseId`, `LeaseEpoch` | Stable |
| `ipc` | `MessageTag`, `IPC_WORDS` | Stable |
| `service_api` | The labels of the messages between services: `tags` and `v0_7` | Stable |
| `semantic::v1` | The frozen [Semantic Catalog](../api/semantic-catalog.md), and how to look something up in it | Stable |
| `semantic` | The types of a state and an intent | Provisional |
| `sdk_emit` | Whether a number is in the catalog | Provisional |
| `audit` | The form of an audit record. **It cannot write one** | Provisional |

`use fjell_sdk::prelude::*;` brings the types that nearly every service uses. The loop is not in it: take that from `service`.

- **Stable:** a change needs a new major version, and a time in which the old name still works.
- **Provisional:** you may use it. A new minor version can change it.

`cargo xtask abi-snapshot --verify` runs on every push, and refuses when a name disappears, gets another name, or points to something else. For names from `fjell-ipc` and `fjell-semantic-format` it does not notice a changed signature.

## What it does not have

A lasting store, audit records from a service, configuration, receiving a capability, and support for tests ([row 47](../releasing/v1-limitations.md#row-47)).

## Where to go next

1. [Writing a Service](./writing-a-service.md): from a copy of the example to a service that starts with the node.
2. [Cookbook](./cookbook.md): short pieces of code that compile.
3. [Capability Manifests](./cap-manifest.md): saying what authority your service needs.
