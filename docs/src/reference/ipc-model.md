# IPC Model

**Read against the tree at:** 0.57

Synchronous rendezvous endpoints (L4/seL4 style). An endpoint holds *waiters*, not messages: a send with no receiver waiting waits itself, and a
receive with no sender waiting waits too. Registers, tags and error cases are in the [IPC register layout](../abi/ipc-register-layout.md).

## Operations

| Syscall | Blocks caller? |
|---|---|
| `ipc_send` | Yes, until a receiver takes the message (at once, if one is already waiting) |
| `ipc_recv` | Yes, until a sender arrives (at once, if one is already waiting) |
| `ipc_call` | Yes, until the server replies |
| `ipc_reply` | No |
| `ipc_try_recv` | No: `WouldBlock` if nothing is waiting |

See [ADR-0002 — Capability-Based IPC](../adr/0002-capability-based-ipc.md) for design rationale.
