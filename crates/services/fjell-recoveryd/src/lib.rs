//! **What `recoveryd` answers**, where a host test can run it (RFC-0.57-007 D4, Amendment 2: the mutation "answer a slot inspection with a value again" needs
//! a test that asks).
//!
//! `recoveryd` measures nothing, so it answers nothing as fact. Every request gets an **error reply** (`proto::ERR`) whose word says which thing is not
//! available; an unknown tag gets `Internal`. No request is answered with one of the *value* tags (`SNAPSHOT_LIST`, `SLOT_INSPECTION`, ...): those carried a
//! snapshot count of one and a slot `Confirmed, 2 tries, Passed`, written in the service's own source, and `init` published them on every boot.
#![no_std]
#[cfg(test)]
extern crate std;

use fjell_recovery_format::{Operation, RecoveryError, answer_without_a_measurement};
use fjell_service_api::recoveryd as proto;

/// The reply to a request with tag `tag` (the low sixteen bits of the label) and `w2` (the operator-confirmed word of a rollback): the reply tag and its first
/// word. **Always [`proto::ERR`].**
pub fn answer(tag: usize, w2: usize) -> (usize, usize) {
    let op = match tag {
        proto::LIST_SNAPSHOTS => Operation::ListSnapshots,
        proto::INSPECT_SLOT => Operation::InspectSlot,
        proto::INSPECT_FAILURE => Operation::InspectFailure,
        proto::ENTER_RECOVERY => Operation::EnterRecovery,
        proto::SELECT_ROLLBACK => Operation::SelectRollback,
        proto::EXPORT_DIAGNOSTICS => Operation::ExportDiagnostics,
        _ => return (proto::ERR, RecoveryError::Internal as usize),
    };
    (
        proto::ERR,
        answer_without_a_measurement(op, w2 != 0) as usize,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUESTS: [usize; 6] = [
        proto::LIST_SNAPSHOTS,
        proto::INSPECT_SLOT,
        proto::INSPECT_FAILURE,
        proto::ENTER_RECOVERY,
        proto::SELECT_ROLLBACK,
        proto::EXPORT_DIAGNOSTICS,
    ];
    const VALUE_REPLIES: [usize; 7] = [
        proto::SNAPSHOT_LIST,
        proto::SLOT_INSPECTION,
        proto::FAILURE_SUMMARY,
        proto::RECOVERY_ENTERED,
        proto::ROLLBACK_SELECTED,
        proto::DIAGNOSTICS_CHUNK,
        proto::DIAGNOSTICS_DONE,
    ];

    /// **No request is answered with a value**: not a slot inspection, not a snapshot list, whatever the words say. The failure this exists for is
    /// `INSPECT_SLOT` answering `SLOT_INSPECTION` again.
    #[test]
    fn no_request_is_answered_with_a_value() {
        for tag in REQUESTS {
            for w2 in [0, 1, usize::MAX] {
                let (reply, code) = answer(tag, w2);
                assert_eq!(
                    reply,
                    proto::ERR,
                    "request {tag:#x} was answered {reply:#x}"
                );
                assert!(!VALUE_REPLIES.contains(&reply));
                assert_ne!(code, 0, "an error reply with code 0 reads as success");
            }
        }
    }

    /// A slot inspection says the thing asked about is not available -- it is `bootctl`'s to say, and `bootctl` is not what answered.
    #[test]
    fn a_slot_inspection_says_bootctl_is_not_available() {
        assert_eq!(
            answer(proto::INSPECT_SLOT, 0),
            (proto::ERR, RecoveryError::BootctlUnavailable as usize)
        );
    }

    #[test]
    fn an_unknown_tag_is_internal_and_the_confirmed_word_changes_only_a_rollback() {
        assert_eq!(
            answer(0x1234, 1),
            (proto::ERR, RecoveryError::Internal as usize)
        );
        for tag in REQUESTS {
            let differs = answer(tag, 0) != answer(tag, 1);
            assert_eq!(differs, tag == proto::SELECT_ROLLBACK, "{tag:#x}");
        }
    }
}
