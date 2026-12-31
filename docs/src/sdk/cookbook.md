# Cookbook

**Read against the tree at:** 0.57

Short pieces for a service. **Each block of code is a file of the repository, and the build compiles or checks it.** The numbers R1 to R7 come from RFC-v0.14-003.

## Receive a message and answer it (R1)

```rust
{{#include ../../../crates/services/fjell-example-service/src/main.rs:serve}}
```

`EP_SLOT` is the endpoint that the kernel gave to this image. `Listener` and `sys_ipc_reply4` come from `fjell_sdk::service`, and the labels from `fjell_sdk::service_api::tags`.

## Pass on less than you have (R3)

```rust
{{#include ../../../examples/sdk/mint-narrower.rs}}
```

You need the right `MINT` on the capability. The kernel refuses with `RightsExceed` when the new one would have a right that the old one lacks, and with `SlotOccupied` when the slot is in use.

## Encode an entry of the catalog, on the host (R2)

For tools and tests. A service cannot use it, because `fjell-semantic-toolkit` needs the standard library.

```rust
{{#include ../../../examples/sdk/encode-intent.rs}}
```

## Say what your service needs (R6, R7)

```toml
{{#include ../../../examples/sdk/cap-manifest-annotated.toml}}
```

```bash
cargo xtask dev lint cap-manifest.toml
# dev lint: OK  service=`my-service` sdk_api_rev=1
```

[Capability Manifests](./cap-manifest.md) explains each key. A manifest grants nothing.

## What has no recipe

The SDK does not offer it ([row 47](../releasing/v1-limitations.md#row-47)):

- **Storing something (R4).** A service would have to speak with `storaged`, which answers only the images in its own table.
- **Writing an audit record (R5).** `fjell_sdk::audit` has the form of a record, and no way to write one.
