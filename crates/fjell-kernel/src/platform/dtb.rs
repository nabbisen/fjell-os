//! Device Tree Blob (DTB) parser stub.
//!
//! Full DTB parsing (reading `/memory` reg, MMIO ranges, interrupt routing)
//! is deferred to a future milestone.  The DTB pointer is checked and its range
//! reserved in `main.rs` (`firmware_dtb`), and stored in `PlatformInfo`; not interpreted.
