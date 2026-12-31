# Interface Stability

**Status:** Normative — decided in RFC-v0.10-002, and changed only by an RFC.

**Read against the tree at:** 0.57

Which interfaces stay the same between versions, and what happens when one changes.

**No version so far promises compatibility.** The stable surface is to be frozen at v1.0, which is not in view
([Known Limitations](../releasing/v1-limitations.md)).

## The stable surface

| | What is to be frozen at v1.0 | What notices a change today |
|---|---|---|
| S1 | System calls and error codes: `fjell-syscall`, `SysError` | The snapshot |
| S2 | Capability kinds and rights: `CapKind`, `CapRights` | The snapshot |
| S3 | What a lease is: `LeaseId`, `LeaseEpoch` | The snapshot |
| S4 | The semantic catalogue, version 1: tags, fields, who may use them | The frozen schema |
| S5 | The stored form of an audit record: `AuditPersistRecord` | Its size and layout, when it is compiled. Nothing writes it yet |
| S6 | The bundle format: `ServiceBundleHeader` and the digest | The snapshot, and the frozen schema of the digest |
| S7 | The message labels in `fjell_service_api::v0_7` | The snapshot |
| S8 | The boot-control block on the disk | The frozen schema |
| S9 | The capability manifest: its keys, their types, the rules | Its tests only |

*The snapshot* is `cargo xtask abi-snapshot --verify`. *The frozen schema* is a file that a test compares with the encoder (by hand: `cargo xtask schema check`).
Both run on every push.

**Everything else can change at any time** (RFC 061 §9): what is inside the kernel, how a service is made, the policy of the broker, and what the nodes of a fleet send each other. The last two are to become stable some time after 1.0.

## The three tiers

| Tier | What it promises |
|---|---|
| **STABLE** | Not removed, renamed or changed before the next major version, and deprecated for at least one minor version first |
| **PROVISIONAL** | Can be used. Its shape may change with a minor version before v1.0 |
| **DEPRECATED** | Will be removed at the next major version. The documentation says what to use instead |

No list gives each of the nine parts its tier yet, though the RFC asks for one. Only `fjell-sdk` marks its items, in comments.

## What counts as a breaking change

- A public item is removed from a stable part, or its signature, layout, variants or methods change.
- The bytes of S5, S6 or S8 change.
- A tag of S4 or a label of S7 gets another number or another meaning.
- A kind or a right of S2 is removed.

After v1.0 none of these happens without a deprecation first. **Before v1.0 they are allowed.** The change must then update the snapshot, which is checked, and must
be named under a `### Breaking` heading in `CHANGELOG.md`, which nothing checks.

A new version of the semantic catalogue never uses an old tag for another meaning, and never changes an old schema in silence. **A bundle that was signed for version 1 stays valid.**

## To settle before the freeze

What is frozen stays, also when it was a mistake. These parts of the interface do nothing today, or exist twice, or say what is not so. Somebody who writes a service can be misled by each of them. **What becomes of them is not decided**, except where a row names an erratum.

| What | Why it should not be frozen as it is |
|---|---|
| `cap_delete` and `cap_drop` | Two calls for one act. For an empty slot they answer with different errors |
| `cap_revoke` and the right `REVOKE` | They leave a part of what they should end (**E-214**) |
| The number of a capability's kind | The kernel and the library do not agree about it (**E-216**) |
| The address and the stack that `task_start` takes | Every caller leaves them at 0. An address would start a program somewhere in its middle |
| The badge of a capability | `cap_mint` writes it and `cap_inspect` shows it, and no receiver is ever told. Who sent a message, the kernel says |
| Five errors and eight rights | No call returns these [errors](../api/syscalls.md#the-errors), and no call asks for these [rights](../external-design/capability-lease.md#2-kinds-and-rights) |
| Five fields of `BootInfo` | Nobody has ever filled them |
| The labels of messages outside S7 | S7 has the labels that were written for 0.7. Most services use others, and no decision says whether those will be stable |

## What the snapshot sees

It covers the `pub` items of eight crates: `fjell-sdk`, `fjell-syscall`, `fjell-cap`, `fjell-abi`, `fjell-service-api`, `fjell-semantic-v1`, `fjell-audit-format`
and `fjell-bundle-format`.

| It notices | It does not notice |
|---|---|
| An item that is removed or renamed | Another behaviour behind the same signature |
| A changed signature, field, variant or trait item | A bound that changed through a blanket implementation |
| A changed `#[repr]` or `#[non_exhaustive]` | A type alias that was redefined in another module |
| A name that a `pub use` makes visible, removed or pointed elsewhere | |

It refuses to run on a `pub use` that it cannot read, so nothing is left out in silence. It reads text and not types, so that it needs no unstable
compiler. **It is a guard against drift, and no proof of compatibility.** A release note must not call it one.
