# Capability Manifests

**Read against the tree at:** 0.57

A `cap-manifest.toml` declares what your service asks for. It is a declaration, read by tools: nothing reads it on a node, and the cap-broker's own policy decides what a service is granted.

```toml
service     = "my-service"
sdk_api_rev = 1
caps        = ["Endpoint", "AuditDrain"]
rights      = ["SEND", "RECV", "AUDIT_DRAIN"]
ipc_tags    = ["tags::SERVICE_READY"]
intents     = [0x0101]
```

Validate with (the lint refuses an unknown capability kind, right or intent tag, a missing field and an `sdk_api_rev` above this tree's; it does not check that an `ipc_tags` entry names a tag that exists):

```bash
cargo xtask dev lint cap-manifest.toml
```

*References RFC v0.9-002.*
