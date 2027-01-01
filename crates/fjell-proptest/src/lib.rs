//! Property tests of the code that ships (RFC v0.6-001; RFC-0.57-012 D6, E-209).
//!
//! **There is no model here.** This crate used to hold a model of capabilities, leases and messages (`ModelState`), and a second crate a model
//! of the store's log; the properties were tried on them, and both went on holding while the code they were written for did otherwise (a
//! property that wanted the records after a damaged one used, and ten that held while `cap_revoke` was broken). What is in this crate
//! now is a **driver**: [`world::World`] owns a real [`fjell_cap::CSpace`], a real [`fjell_lease::LeaseTable`] and real
//! [`fjell_ipc::Endpoint`]s, applies a generated sequence of operations to them by calling the functions that the kernel calls, and
//! keeps only a list of the handles it was given. [`properties`] says what must be true afterwards, and each property is asked of what the shipped
//! code answered.
//!
//! The recovery of the store is tried in `tests/store_recovery.rs`, on `fjell_store_format::recovery::recover`: the function that `init` calls.
//!
//! **A property that cannot fail is not kept.** Each of the ten has been shown failing against a fault put into the code that it is about
//! (`docs/src/assurance/property-tests.md` says how, and what each fault was).

pub mod properties;
pub mod strategies;
pub mod world;
