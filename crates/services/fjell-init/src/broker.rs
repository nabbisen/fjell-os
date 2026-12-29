//! What `init` makes of `cap-broker`'s answer to `BOOTSTRAP_COMPLETE` (RFC-0.57-008 R3).
//!
//! `init` prints "M4: cap-broker Enforcing" -- one of the lines a person reads to know that the boundary is up. It used to print it after a
//! call whose answer it threw away, so the line was true whatever the broker said, or whether it said anything. The decision is here so a host
//! test can run it on every answer there is.

use fjell_service_api::tags;

/// Is this the broker saying it now enforces? Only [`tags::BOOTSTRAP_ENFORCING`] is. A refusal, a label that is something else, label `0`, and a
/// call that failed (`Err`: nobody answered) are not.
pub fn broker_confirms_enforcing<E>(reply: Result<u16, E>) -> bool {
    matches!(reply, Ok(label) if label == tags::BOOTSTRAP_ENFORCING)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_brokers_own_confirmation_is_one() {
        assert!(broker_confirms_enforcing::<()>(Ok(
            tags::BOOTSTRAP_ENFORCING
        )));
    }

    #[test]
    fn nothing_else_is() {
        for reply in [
            Ok(tags::REFUSED),
            Ok(0),
            Ok(tags::BOOTSTRAP_COMPLETE),
            Ok(tags::SERVICE_STOPPING),
            Err(()),
        ] {
            assert!(!broker_confirms_enforcing(reply), "{reply:?}");
        }
    }
}
