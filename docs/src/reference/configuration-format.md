# Configuration Format

**Read against the tree at:** 0.57

**There is no configuration format yet.** The crate that was to define one, `crates/formats/fjell-config-format`, holds a documentation comment and no
types, and no crate depends on it. `fjell-configd` validates a manifest that is a Rust constant compiled into it, and serves requests from that; its
source says TOML parsing was deferred to a milestone that has not come.

The one TOML grammar that exists is the capability request manifest a service ships with itself, defined and linted by `crates/fjell-cap-manifest`
(RFC v0.9-002). It declares what a service intends to use; it does not enforce policy, which stays with `cap-broker`.
