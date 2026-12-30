# Property Tests

**Read against the tree at:** 0.57

Run: `cargo test -p fjell-proptest --release`

`fjell-proptest` holds two test files. `tests/harness.rs` is ten properties, 1000 cases each, over a model of the capability
table and leases (RFC v0.6-001): no generation alias, revocation invalidates, delegation only narrows rights, a task fault
revokes its leases, send needs its right, receive does not panic, an in-flight message is dropped after a revoke, generations only
rise, and capacity does not underrun. `tests/verus_lemma_properties.rs` runs the Rust mirrors of the Verus proof obligations over
random inputs, at the default case count; it is conformance evidence and not a proof. `cargo test -p fjell-proptest --list` gives
the tests and their number.

The model tests of the state machines are in their own crates, each with its own `proptest`: the boot-control state machine in
`crates/fjell-bootctl-model` (RFC v0.6-002) and the store's recovery in `crates/fjell-store-model`. The semantic schema's
compatibility is held by `fjell-schema`'s tests, not by this harness.

*References RFC v0.6-001, RFC v0.6-002.*
