# Capability Manifests

**Read against the tree at:** 0.57

A manifest says which authority your service needs, so that people can judge it before it runs. It is the file `cap-manifest.toml` beside the `Cargo.toml` of the service.

**It grants nothing.** Nothing on a node reads it. A service gets what a table in the kernel and the policy of `cap-broker` give it ([Capability & Lease](../external-design/capability-lease.md#3-how-a-task-gets-a-capability)).

```toml
{{#include ../../../examples/cap-manifest.toml}}
```

```bash
cargo xtask dev lint cap-manifest.toml
# dev lint: OK  service=`fjell-sample-service` sdk_api_rev=1
```

## The keys

| Key | Type | Needed | What it says | What the lint refuses |
|---|---|---|---|---|
| `service` | text | **yes** | The name of the crate | An empty name |
| `sdk_api_rev` | number | **yes** | The revision of the SDK that you build with, `fjell_sdk::SDK_API_REV`. It is 1 today | A higher one than the source has |
| `caps` | list of texts | no | The [kinds](../external-design/capability-lease.md#2-kinds-and-rights) of capability that the service holds | An unknown kind, or one that is there twice |
| `rights` | list of texts | no | The rights, for all its capabilities together | An unknown right, or one that is there twice |
| `ipc_tags` | list of texts | no | The labels of the messages that it sends and receives | **Nothing.** A label that does not exist passes |
| `intents` | list of numbers | no | The entries of the [Semantic Catalog](../api/semantic-catalog.md) that it uses, as `0x0101` or `257` | An unknown entry, or one that is there twice |

Any other key is refused.

**The names are the kernel's own.** The lint asks `fjell-cap` for each kind (`CapKind::name`) and for each right (`CapRights::NAMED`), and keeps no list of its own, so it cannot refuse what a service can hold, or accept what does not exist. A test lints every name that `fjell-cap` gives, and the example above names the clock.

## How to write it

The file is a small part of TOML:

- **One key on one line, with its whole value.** A list cannot go over several lines.
- **A comment has a line of its own.** After a value, it makes the value unreadable.
- **Each key once.** If a key is there twice, the last one counts, and nothing tells you.

## What is missing

- **It does not say what an authority is for.** The first design listed each capability with its own rights and a *reason*, and a missing reason was to be reported. This format has one list of rights for all capabilities together. A reader cannot see which right belongs to which capability, nor why the service asks for it.
- **It cannot name a destination in the network,** which the direction of the project asks for ([RFC 061 §7](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/061-v1-direction-and-identity.md)). No service can reach the network today.
- No real service has a manifest. There are two examples.
- Nothing compares a manifest with what the service gets, or with what its code uses. [The design](../requirements/designs-not-built.md) asks for both.
- Nothing signs it. A manifest has a digest, the first 16 bytes of the SHA-256 of its keys in a fixed order. A service bundle has a place for it, and no command builds such a bundle.
