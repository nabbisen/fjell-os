//! Who may spawn how many, and what `service-manager` may restart (RFC-0.51-001 D7/D8).
//!
//! # The spawn quota
//!
//! `sys_task_spawn` checks the caller's `TaskCreate` capability for its **kind, right and scope** (the scope is the image: D8), and then
//! this: the spawner already has at most [`SpawnBound`] live children, counted as the **`Active` boot leases it owns** -- which the
//! death path revokes, so the count falls on its own. The table is keyed by the **spawner's image**, not by whether its capability
//! happens to be scoped: a bound that depended on that would be a hidden coupling a reader cannot see, and `capability-topology`
//! fails a `TaskCreate` holder with **no entry here**.
//!
//! *Why not a rate:* a rate needs a clock inside the kernel's spawn path. **Rate is policy**, and lives in `service-manager`.
//!
//! # The restart manifest
//!
//! [`RESTARTABLE`] is the **capability set** -- `service-manager` is granted one image-scoped `TaskCreate` per entry and nothing else, so
//! the kernel, not `service-manager`'s own `const`, decides what it may spawn; its own list can only **narrow** this. **Its one entry
//! is a test fixture**, and that is the honest state of 0.51: whether any *production* service is safe to run twice (`storaged` writes
//! a device; `auditd` holds a log) is an audit of thirty images nobody has done, and this list does not pretend otherwise.

use crate::service::ImageId;

/// How many live children a spawner's image may have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnBound {
    /// Bounded only by the task table (`TaskTableFull`): `init` starts the whole system.
    TableOnly,
    /// At most this many live children at once.
    Max(usize),
}

/// What `service-manager` may restart, and why each entry is on the list. **The capability set is built from this**
/// (`spawn.rs`'s grants, one per entry); the quota below is derived from its length.
pub const RESTARTABLE: &[(ImageId, &str)] = &[(
    ImageId::SVC_FAULT,
    "a test fixture, not a production service: the only consumer of the restart path in 0.51 is the health-fail trigger (RFC-0.51-001 D7)",
)];

/// One live child per restartable image, **plus one** (a restart is spawned before the corpse's lease is revoked).
pub const SERVICE_MANAGER_LIVE_CHILDREN: usize = RESTARTABLE.len() + 1;

/// The bound for each spawner image that may hold `TaskCreate`. **A holder with no entry is refused** (fail-closed), and
/// `capability-topology` fails the build of the tree that grants `TaskCreate` to an image not listed here.
pub const SPAWN_BOUNDS: &[(ImageId, SpawnBound)] = &[
    (ImageId::INIT, SpawnBound::TableOnly),
    (ImageId::NEG_TEST, SpawnBound::TableOnly),
    (
        ImageId::SERVICE_MANAGER,
        SpawnBound::Max(SERVICE_MANAGER_LIVE_CHILDREN),
    ),
];

/// The bound for `spawner`, or `None` if its image holds no entry.
pub fn spawn_bound(spawner: ImageId) -> Option<SpawnBound> {
    SPAWN_BOUNDS
        .iter()
        .find(|(i, _)| i.0 == spawner.0)
        .map(|&(_, b)| b)
}

/// Whether a spawner that already has `live_children` may spawn one more.
pub fn spawn_allowed(live_children: usize, bound: SpawnBound) -> bool {
    match bound {
        SpawnBound::TableOnly => true,
        SpawnBound::Max(n) => live_children < n,
    }
}

/// What a person reads when a spawn is refused: **which limit**, in words (RFC-0.34-002 D1, RFC-0.51-001 D12). One function so the
/// sentence is tested and every caller says the same thing; a refusal without its own arm falls into the last one and says nothing
/// -- the failure this exists to prevent, and what a new `SysError` would silently do to a hand-written `match` in a binary no test
/// reaches.
pub fn spawn_refusal_reason(e: crate::error::SysError) -> &'static str {
    use crate::error::SysError;
    match e {
        SysError::TaskTableFull => "the task table is full (raise MAX_TASKS and its dependents)",
        SysError::TaskQuotaExceeded => {
            "this spawner is at its share of live children (retry after one exits)"
        }
        SysError::NoMemory => {
            "out of memory (no frame for a page table, a text, stack or kernel-stack page)"
        }
        // RFC-0.34-002 D11: spawn's own kernel-only mappings (UART, PLIC, the reset device) report this distinctly from NoMemory.
        SysError::AlreadyMapped => "a kernel mapping spawn needs was already present",
        SysError::InvalidCap => "no such image, or no capability to spawn",
        SysError::PermissionDenied => "the capability does not allow spawning this image",
        _ => "the kernel refused it",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::SysError;

    /// RFC-0.51-001 N4/D12: each limit a spawn can hit says **which**, and no two say the same. `TaskQuotaExceeded` in particular must
    /// not fall into the `_` arm ("the kernel refused it"), which names nothing.
    #[test]
    fn every_limit_a_spawn_can_hit_has_its_own_sentence() {
        let limits = [
            SysError::TaskTableFull,
            SysError::TaskQuotaExceeded,
            SysError::NoMemory,
            SysError::AlreadyMapped,
            SysError::InvalidCap,
            SysError::PermissionDenied,
        ];
        let fallback = spawn_refusal_reason(SysError::InternalError);
        for (i, a) in limits.iter().enumerate() {
            let ra = spawn_refusal_reason(*a);
            assert_ne!(ra, fallback, "{a:?} fell into the catch-all");
            for b in &limits[i + 1..] {
                assert_ne!(
                    ra,
                    spawn_refusal_reason(*b),
                    "{a:?} and {b:?} say the same thing"
                );
            }
        }
    }

    #[test]
    fn the_bound_is_exclusive_of_the_one_being_asked_for() {
        assert!(spawn_allowed(0, SpawnBound::Max(2)));
        assert!(spawn_allowed(1, SpawnBound::Max(2)));
        assert!(
            !spawn_allowed(2, SpawnBound::Max(2)),
            "two live children against a bound of two: the third is refused"
        );
        assert!(spawn_allowed(1_000, SpawnBound::TableOnly));
    }

    #[test]
    fn a_spawner_with_no_entry_has_no_bound_and_is_refused_by_the_caller() {
        assert_eq!(
            spawn_bound(ImageId::SERVICE_MANAGER),
            Some(SpawnBound::Max(2))
        );
        assert_eq!(spawn_bound(ImageId::INIT), Some(SpawnBound::TableOnly));
        assert_eq!(spawn_bound(ImageId::SVC_FAULT), None);
    }

    #[test]
    fn service_managers_bound_follows_the_manifest_length() {
        assert_eq!(SERVICE_MANAGER_LIVE_CHILDREN, RESTARTABLE.len() + 1);
        let mut seen = [0u16; 8];
        for (i, (img, why)) in RESTARTABLE.iter().enumerate() {
            assert!(!why.is_empty(), "every entry carries its reason");
            assert!(!seen[..i].contains(&img.0), "an image is listed once");
            seen[i] = img.0;
        }
    }
}
