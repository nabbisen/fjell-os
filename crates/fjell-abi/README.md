# fjell-abi

The interface between the kernel and the programs of
[Fjell OS](https://github.com/nabbisen/fjell-os), a capability-based microkernel
for high-assurance edge and fleet nodes. `no_std`, no dependencies.

| Module | What it has |
|---|---|
| `syscall`, `error` | The numbers of the system calls, and the error codes |
| `task`, `lease` | Identifiers of tasks and leases, and the rules for leases |
| `service` | Identifiers of the system images and of their endpoints |
| `boot` | The record that the kernel gives to the first program |
| `spawn`, `mmio` | Limits that the kernel and the services share |

The kinds and rights of capabilities are not here. They are in `fjell-cap`, in the
repository.

## Status

**Fjell OS is v0 software under active development. v1.0 is explicitly not in
view.** This crate is published so its API surface is inspectable and its name
is reserved alongside the project; it is not yet intended as a stable
dependency for outside consumers.

The project guards this surface with a snapshot gate — see
`tools/fjell-abi-snapshot` and `tests/abi/snapshot.json` in the repository —
which fails a release if any item is removed or re-signed without the baseline
being updated deliberately.

## Licence

Apache-2.0.
