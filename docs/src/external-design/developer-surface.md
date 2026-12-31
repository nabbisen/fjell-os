# External Design — Developer Surface

**Read against the tree at:** 0.57

What Fjell OS offers to somebody who builds on it: an SDK, published data types, and interfaces that do not change unnoticed.

| | |
|---|---|
| Requirements | FR-DEV-001 to 003, NFR-MNT-001 to 004 ([how far each is met](../requirements/requirements-status.md)) |
| To write a service | [Writing a Service](../sdk/writing-a-service.md), [Service Cookbook](../sdk/cookbook.md) |
| Code | `crates/fjell-sdk`, `crates/fjell-service-api`, `crates/fjell-syscall`, `crates/fjell-abi`, `crates/fjell-semantic-v1`, `crates/fjell-cap-manifest` |

## 1. The SDK

`fjell-sdk` is the one crate that a service needs.

| FR-DEV-001 asks for | In the SDK today |
|---|---|
| Messages and system calls | Yes: `fjell_sdk::syscall`, and the loop that receives and answers, `fjell_sdk::service` (provisional) |
| Error types | Yes: `SysError` |
| Capability types | Yes. **Asking the broker for a capability: no** |
| Publishing a node | The names of the catalogue. The typed encoder, `fjell-semantic-toolkit`, runs on the host only |
| Reading configuration | No |
| Writing an audit event | No. No service can write one ([Audit](./audit-observability.md)) |
| Help for tests | No |

Row 47 of [Known Limitations](../releasing/v1-limitations.md#row-47) covers what is missing. `crates/services/fjell-example-service` is the service that the guide shows. It depends
on `fjell-sdk` alone, and `cargo xtask sdk-examples` builds it.

## 2. Published data types

| Type | Defined in | Kept stable by |
|---|---|---|
| Semantic nodes and their names | `fjell-semantic-format`, `fjell-semantic-v1` | A frozen schema, which `cargo xtask schema check` compares with the encoder ([ADR-v0.5-004](../adr/ADR-v0.5-004-semantic-catalog-v1-frozen.md)). A test compares the [Semantic Catalog](../api/semantic-catalog.md) with it |
| Audit records | `fjell-audit-format` | The size and the layout are checked when it is compiled |
| Bundles of a service | `fjell-bundle-format`. No program uses it yet | Its tests |
| What a service asks for | `fjell-cap-manifest`: TOML, checked on the host | Its tests. It says what a service intends to use, and grants nothing |

**There is no configuration format.** The crate that was to define one, `fjell-config-format`, is empty, and no program uses it (row 48).

## 3. Interfaces

- System calls, error codes and message formats are typed Rust, in `fjell-abi`, `fjell-ipc`, `fjell-service-api` and `fjell-cap`.
- `cargo xtask abi-snapshot --verify` compares every public item of eight crates with a stored snapshot. A removed, changed or added item fails it.
- They are to be frozen at 1.0, which is not in view. Until then a breaking change is allowed, and is named in the changelog
  ([Interface Stability](../abi/policy.md)).

## 4. How the project is developed

- A significant change starts with an [RFC](../contributing/rfc-process.md). A lasting decision becomes an [ADR](../adr/). A defect in either becomes an entry in
  [ERRATA](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md).
- The language is Rust, edition 2024. The kernel and every service are `no_std`.
- The kernel, `init`, `auditd` and `configd` use no third-party code (NFR-MNT-003). No check holds this.

## 5. Limits today

| Limit | Row |
|---|---|
| The SDK covers a part of what FR-DEV-001 asks for | 47 |
| No configuration interface | 48 |
| No basic commands, and no way to type one at a node | 57 |
