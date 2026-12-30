# Fjell Service Cookbook

**Read against the tree at:** 0.57

*RFC-v0.14-003 R1–R7.* **Every block of Rust and every manifest on this page is a file, which the page includes, and the build compiles or lints:**
R1 is the loop of `crates/services/fjell-example-service` (built for `riscv64gc-unknown-none-elf` by `cargo xtask sdk-examples`), R2 and R3 are in
`examples/sdk/` (compiled by `crates/fjell-sdk/tests/cookbook.rs`), and the manifest is linted. What the SDK cannot do for a service today is listed at the
end, as a list of missing things and not as recipes.

---

## R1 — Receive an IPC message and reply

```rust
{{#include ../../../crates/services/fjell-example-service/src/main.rs:serve}}
```

`Listener`, `sys_ipc_reply4` and the labels are `fjell_sdk::service` and `fjell_sdk::service_api::tags`; `EP_SLOT` is the endpoint the kernel installed for this image.

---

## R2 — Encode a semantic intent (typed emitter, host side)

`fjell-semantic-toolkit` is host-only: it uses `std`, and a service cannot link it. This is for tools and tests that need the bytes of a catalog
entry.

```rust
{{#include ../../../examples/sdk/encode-intent.rs}}
```

---

## R3 — Mint a capability with fewer rights

```rust
{{#include ../../../examples/sdk/mint-narrower.rs}}
```

The kernel refuses the call with `RightsExceed` if the new rights are not a subset of the parent's (`CSpace::mint`, invariant CAP-A), with
`SlotOccupied` if the slot is taken, and requires the `MINT` right on the parent. A **manifest does not grant anything**: see R6.

---

## R6 — Declare a CapManifest

Create `cap-manifest.toml` at the crate root:

```toml
{{#include ../../../examples/sdk/cap-manifest-annotated.toml}}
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

*See also: [SDK Overview](../sdk/overview.md), [Intent Catalog](../api/semantic-catalog.md)*
