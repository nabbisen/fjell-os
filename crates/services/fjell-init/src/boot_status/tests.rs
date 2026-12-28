//! Every case a person can be shown, read by a test (RFC-0.57-007 D3, D6).

use super::*;
use std::string::String;
use std::vec::Vec;

const STORES: [Store; 6] = [
    Store::Formatted,
    Store::Healthy,
    Store::Recovered,
    Store::Degraded,
    Store::Refused,
    Store::WriteFailed,
];

fn answered(slot: Option<Slot>, health: Health) -> Boot {
    Boot::Answered(Reported { slot, health })
}

/// Every `Boot` a store can be paired with.
fn boots() -> Vec<Boot> {
    let mut v = std::vec![Boot::NotAsked, Boot::NoAnswer];
    v.extend(Reason::ALL.map(Boot::Stopped));
    for slot in [Some(Slot::A), Some(Slot::B), None] {
        for health in [Health::NotDecided, Health::Confirmed, Health::Failed] {
            v.push(answered(slot, health));
        }
    }
    v
}

fn said(store: Option<Store>, boot: Boot) -> String {
    let mut buf = [0u8; SUMMARY_MAX];
    let n = summary(store, boot, &mut buf).expect("fits");
    String::from_utf8(buf[..n].to_vec()).expect("ascii")
}

/// The cases are printed so a review can read them (`cargo test -p fjell-init every_case -- --nocapture`).
#[test]
fn every_case_fits_is_plain_text_and_ends_with_the_sentence() {
    let mut count = 0;
    for store in STORES.map(Some).into_iter().chain([None]) {
        for boot in boots() {
            let text = said(store, boot);
            assert!(text.is_ascii(), "{text}");
            assert!(text.len() <= SUMMARY_MAX);
            assert!(text.ends_with(DOES_NOT_VERIFY), "{text}");
            let n = node(store, boot);
            assert_eq!(n.summary.as_str(), text, "the token is not cut");
            std::println!(
                "{:?} / {:?} => {:?}: {text}",
                store,
                boot,
                status(store, boot)
            );
            count += 1;
        }
    }
    assert_eq!(count, 7 * boots().len());
}

/// D3: *Ok* is earned by a sound store **and** a slot `bootctl` confirmed. Nothing else is *Ok*, whatever else is true.
#[test]
fn ok_only_when_everything_checked_is_good() {
    for store in STORES.map(Some).into_iter().chain([None]) {
        for boot in boots() {
            let sound = matches!(
                store,
                Some(Store::Formatted | Store::Healthy | Store::Recovered)
            );
            let confirmed = matches!(
                boot,
                Boot::Answered(Reported {
                    slot: Some(_),
                    health: Health::Confirmed
                })
            );
            assert_eq!(
                status(store, boot) == Status::Ok,
                sound && confirmed,
                "{store:?} {boot:?}"
            );
        }
    }
}

/// D6: a degraded store and a healthy one are not said in the same words, nor with the same status.
#[test]
fn a_degraded_store_and_a_healthy_one_say_different_things() {
    let b = answered(Some(Slot::A), Health::Confirmed);
    assert_ne!(
        said(Some(Store::Healthy), b),
        said(Some(Store::Degraded), b)
    );
    assert_ne!(
        status(Some(Store::Healthy), b),
        status(Some(Store::Degraded), b)
    );
    assert!(said(Some(Store::Degraded), b).contains("DEGRADED"));
}

/// Words lead with what matters (the handoff): a refused store is the first thing said, and nothing in it says *Ok* or names a slot.
#[test]
fn a_refused_store_is_said_first_and_names_no_slot() {
    for boot in boots() {
        let t = said(Some(Store::Refused), boot);
        assert!(t.starts_with("Store: UNREADABLE"), "{t}");
        assert!(!t.contains("Slot"), "{t}");
        assert_eq!(status(Some(Store::Refused), boot), Status::Failed);
    }
}

/// The slot said is the slot `bootctl` answered: the two slots are not said alike, and neither is a constant.
#[test]
fn the_slot_is_the_one_bootctl_answered() {
    let a = said(
        Some(Store::Healthy),
        answered(Some(Slot::A), Health::Confirmed),
    );
    let b = said(
        Some(Store::Healthy),
        answered(Some(Slot::B), Health::Confirmed),
    );
    assert!(a.contains("Slot A in use") && !a.contains("Slot B"), "{a}");
    assert!(b.contains("Slot B in use") && !b.contains("Slot A"), "{b}");
    let undecided = said(
        Some(Store::Healthy),
        answered(Some(Slot::A), Health::NotDecided),
    );
    assert!(undecided.contains("not decided yet"), "{undecided}");
    assert_ne!(a, undecided);
}

/// None of what E-180 found written as a literal is said by any case (the boot-wide list in `fjell-tools` holds the same words against the serial log).
#[test]
fn no_case_says_what_the_node_did_not_check() {
    const GONE: [&str; 12] = [
        "Verified boot status",
        "all manifests verified",
        "Immutable rootfs",
        "rootfs verified",
        "System snapshot",
        "snapshots created",
        "Slot confirmed after health",
        "Rollback preserved",
        "Bundle freshness",
        "Recovery status",
        "Recovery action",
        "verified boot",
    ];
    for store in STORES.map(Some).into_iter().chain([None]) {
        for boot in boots() {
            let all = said(store, boot);
            for g in GONE {
                assert!(!all.contains(g), "{g} in {all}");
            }
            // "verified" appears only in the one sentence that says it is not.
            assert_eq!(all.matches("verif").count(), 1, "{all}");
        }
    }
}

#[test]
fn the_state_carries_the_facts_it_was_told_and_that_nothing_is_verified() {
    let n = node(
        Some(Store::Degraded),
        answered(Some(Slot::B), Health::NotDecided),
    );
    let get = |k: &str| -> String {
        let f = n
            .facts
            .iter()
            .find(|f| f.key.as_str() == k)
            .unwrap_or_else(|| panic!("no fact {k}"));
        match f.value {
            FactValue::Text(t) => String::from(t.as_str()),
            FactValue::Bool(b) => std::format!("{b}"),
            _ => String::from("?"),
        }
    };
    assert_eq!(get("boot.store"), "degraded");
    assert_eq!(get("boot.slot"), "B");
    assert_eq!(get("boot.slot_health"), "not decided yet");
    assert_eq!(get("boot.software_verified"), "false");
    assert_eq!(n.title.as_str(), "Boot status");
}

#[test]
fn a_decision_after_the_display_is_an_event_and_no_change_is_not() {
    let undecided = answered(Some(Slot::A), Health::NotDecided);
    let confirmed = answered(Some(Slot::A), Health::Confirmed);
    let failed = answered(Some(Slot::A), Health::Failed);
    assert!(decided(undecided, undecided).is_none());
    assert!(decided(confirmed, confirmed).is_none());
    assert!(
        decided(undecided, Boot::NoAnswer).is_none(),
        "nothing to report"
    );
    let e = decided(undecided, confirmed).expect("an event");
    assert_eq!(e.result, EventResult::Ok);
    assert!(
        e.description.as_str().contains("slot A"),
        "{}",
        e.description.as_str()
    );
    assert!(!e.description.as_str().contains("verified"));
    let f = decided(undecided, failed).expect("an event");
    assert_eq!(f.result, EventResult::Failed);
    assert_eq!(f.severity, Severity::Critical);
    assert_ne!(e.description.as_str(), f.description.as_str());
}

#[test]
fn a_store_outcome_has_words_and_a_code_that_reads_back() {
    for s in STORES {
        assert_eq!(Store::from_code(s.code()), Some(s));
    }
    assert_eq!(Store::from_code(0), None);
    assert_eq!(Store::from_outcome(&Outcome::Refused), Store::Refused);
    assert_eq!(Store::from_outcome(&Outcome::Formatted), Store::Formatted);
    assert_eq!(
        Store::from_outcome(&Outcome::Kept(Verdict::Degraded)),
        Store::Degraded
    );
}
