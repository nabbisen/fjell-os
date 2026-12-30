# External Design — Developer Surface

*Subsystem 9 of 9. Anchored to FR-DEV-001…003, NFR-MNT-* and `fjell-sdk`,
`fjell-semantic-v1`, `fjell-service-api` and the ABI snapshot.*

## 1. Responsibility

This subsystem is the contract Fjell offers to people building on it: an SDK for
writing user-space services, published semantic-stream schemas, and interface
definitions clear enough for formal or static verification. It is the surface
that keeps the system maintainable and extensible (NFR-MNT-*).

## 2. External surface

### Service-development SDK (FR-DEV-001, as-built `fjell-sdk`)

*Intended:* the SDK provides what a service author needs: an IPC library, a capability-receipt API, a
configuration-read API, an audit-event-emit API, an Intent-Stream-emit API, error types, and test-support
tooling.

*As built:* `fjell-sdk` (`publish = false`) re-exports the capability types, the IPC and syscall wrappers
(`fjell_sdk::syscall`), the receive-and-reply loop (`fjell_sdk::service`), the service-IPC tags, `SysError`, the
v1 catalog lookups, and the audit record format (`AuditKind`, `AuditRecordBin`). **It has no capability-receipt
API, no configuration-read API, no audit emitter, no test-support tooling**, and its Intent-Stream side
(`sdk_emit`) is a tag lookup: the typed encoder is `fjell-semantic-toolkit`, which is host-only. The example
service is `crates/services/fjell-example-service`, the one service that depends on `fjell-sdk` alone; it is
built by `cargo xtask sdk-examples` and is not embedded in any image. The authoring guide is
[Writing a Service](../sdk/writing-a-service.md).

### Semantic-stream schema (FR-DEV-002, as-built `fjell-semantic-v1`)

The Intent/State/Event schemas are published, human-readable, machine-verifiable,
and versioned. The v1 catalog is frozen (ADR-v0.5-004): `crates/fjell-semantic-v1/schema/intent-v1.frozen` is compared with
the encoder by `cargo xtask schema check` and the `fjell-schema` tests. [Intent Catalog v1](../api/semantic-catalog.md)
is a page kept by hand: nothing generates it or compares it with the catalog.

### Verifiable interface definitions (FR-DEV-003, as-built)

The audit-event, bundle and semantic interfaces are typed Rust in `fjell-audit-format`, `fjell-bundle-format`
and `fjell-semantic-format`; the IPC and capability interfaces are `fjell-ipc`, `fjell-service-api` and `fjell-cap`;
the syscall ABI is `fjell-abi`. **There is no configuration interface**: `fjell-config-format` holds no types
([Configuration format](../reference/configuration-format.md)). Whether the definitions are "usable for static
verification" is not something a check here shows. The ABI is snapshot-gated: `cargo xtask abi-snapshot --verify`
compares the `pub` items of eight crates with `tests/abi/snapshot.json`, and a removed item, a changed signature
or an added item each fail it (CI job `gates`, and the release rehearsal).

## 3. Requirements coverage

| Requirement | Design response | As-built evidence |
|---|---|---|
| FR-DEV-001 SDK | IPC + cap-receipt + config-read + audit-emit + intent-emit + errors + test tools | **Partly met.** Built: IPC and syscall wrappers, capability types, receive/reply loop, errors, catalog lookup (`fjell-sdk`, example `fjell-example-service`). Not built: the other four |
| FR-DEV-002 Semantic schema | Published, versioned, machine-verifiable | `fjell-semantic-v1`, semantic-catalog |
| FR-DEV-003 Verifiable interfaces | Typed format crates + ABI snapshot | Built for audit, bundle, semantic, IPC, capability and syscall; **no configuration interface** (`fjell-config-format` is empty). The ABI snapshot gate |
| NFR-MNT-001 Small boundaries | Each service/crate has a small, clear API | crate-per-responsibility layout |
| NFR-MNT-002 Declarative config | TOML manifests, reproducible | **Not built.** The only TOML grammar is the capability request manifest (`fjell-cap-manifest`); `fjell-configd` validates a manifest compiled into it as a Rust constant |
| NFR-MNT-003 Constrained dependencies | Kernel/init/audit/config/userland deps strictly limited | True as a fact for the kernel, `init`, `auditd`, `configd` and the two published crates (`cargo tree -p <crate> --edges normal` lists no third-party crate); no gate holds it |
| NFR-MNT-004 Documentation-first | Design/boundaries/constraints/non-goals documented | this docs tree; RFC register |

## 4. Stability contract

The ABI surface is **to be frozen at v1.0**, which is not in view ([ABI Stability Policy](../abi/policy.md)).
Before then `cargo xtask abi-snapshot --verify` refuses a removed, changed or added item. A breaking change is
meant to carry a CHANGELOG `### Breaking` entry and a snapshot update; the policy page says that no check reads the
CHANGELOG. The IPC register layout ([IPC Register Layout](../abi/ipc-register-layout.md)) is normative.

## 5. Development discipline (from the project's own rules)

- Rust 2024 (the workspace edition). Kernel and service crates are `no_std`; the host tools and some
  library crates use `std`.
- Most modules are `foo.rs` with a `foo/` directory; the kernel's `arch/`, `audit/`, `cap/`, `lease/`, `mm/`,
  `platform/`, `task/`, `trap/` and the toolkit's `generated/` use `mod.rs`.
- Some crates keep their tests in `src/x/tests.rs`, others in an inline `mod tests`. No gate holds either.
- Every significant change is governed by an RFC (`rfcs/`, lifecycle policy in
  `rfcs/done/000-rfc-lifecycle-policy.md`); `rfcs/ERRATA.md` is the drift register.

## 6. As-built scope limits & gaps

- **The SDK is a surface, not a runtime path** (non-goal N21, `releasing/v1-non-goals.md`): `fjell-config-sync`, the
  SDK trial service, is exercised on its handler logic and state machine, not over kernel-mediated IPC.
  `fjell-example-service` is built and not booted.
- **The base userland command set (FR-SVC-006) is not built**: no list, read or write command exists, and the SDK
  could not build one (it has no store and no audit reader).

## 7. Related subsystems

The developer surface exposes contracts from every other subsystem:
[IPC](./ipc.md), [Capability & Lease](./capability-lease.md),
[Audit & Observability](./audit-observability.md), and
[ABDD / Semantic Streams](./abdd-semantic.md).
