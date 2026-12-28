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
    Boot::Answered(Reported {
        slot,
        health,
        on_trial: false,
    })
}

/// Every `Boot` a store can be paired with.
fn boots() -> Vec<Boot> {
    let mut v = std::vec![Boot::NotAsked, Boot::NoAnswer];
    v.extend(Reason::ALL.map(Boot::Stopped));
    for slot in [Some(Slot::A), Some(Slot::B), None] {
        for health in [Health::NotDecided, Health::Passed, Health::Failed] {
            for on_trial in [false, true] {
                v.push(Boot::Answered(Reported {
                    slot,
                    health,
                    on_trial,
                }));
            }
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

/// D3, A3: *Ok* is earned by a sound store **and** a health check of this boot that `bootctl` decided passed. Nothing else is *Ok*, whatever else is true.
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
                    health: Health::Passed,
                    ..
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
    let b = answered(Some(Slot::A), Health::Passed);
    assert_ne!(
        said(Some(Store::Healthy), b),
        said(Some(Store::Degraded), b)
    );
    assert_ne!(
        status(Some(Store::Healthy), b),
        status(Some(Store::Degraded), b)
    );
    assert!(said(Some(Store::Degraded), b).contains("degraded"));
}

/// Words lead with what matters (the handoff): a refused store is the first thing said, and nothing in it says *Ok* or names a slot.
#[test]
fn a_refused_store_is_said_first_and_names_no_slot() {
    for boot in boots() {
        let t = said(Some(Store::Refused), boot);
        assert!(t.starts_with("Store: unreadable"), "{t}");
        assert!(!t.contains("Slot"), "{t}");
        assert_eq!(status(Some(Store::Refused), boot), Status::Failed);
    }
}

/// The slot said is the slot `bootctl` answered: the two slots are not said alike, and neither is a constant.
#[test]
fn the_slot_is_the_one_bootctl_answered() {
    let a = said(
        Some(Store::Healthy),
        answered(Some(Slot::A), Health::Passed),
    );
    let b = said(
        Some(Store::Healthy),
        answered(Some(Slot::B), Health::Passed),
    );
    assert!(a.contains("Slot A in use") && !a.contains("Slot B"), "{a}");
    assert!(b.contains("Slot B in use") && !b.contains("Slot A"), "{b}");
    let undecided = said(
        Some(Store::Healthy),
        answered(Some(Slot::A), Health::NotDecided),
    );
    assert!(undecided.contains("health not decided yet"), "{undecided}");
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
    assert_eq!(get("boot.slot_on_trial"), "false");
    assert_eq!(get("boot.software_verified"), "false");
    assert_eq!(n.title.as_str(), "Boot status");
}

#[test]
fn a_decision_after_the_display_is_an_event_and_no_change_is_not() {
    // (the cases below compare verdicts; the trial flag alone is no event)
    let undecided = answered(Some(Slot::A), Health::NotDecided);
    let confirmed = answered(Some(Slot::A), Health::Passed);
    let failed = answered(Some(Slot::A), Health::Failed);
    assert!(decided(undecided, undecided).is_none());
    let trial = Boot::Answered(Reported {
        slot: Some(Slot::A),
        health: Health::NotDecided,
        on_trial: true,
    });
    assert!(
        decided(trial, undecided).is_none(),
        "the trial flag is not a verdict"
    );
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

/// The words are these three, in lower case where the handoff says (Amendment 2): the status follows the verdict and a sound store.
#[test]
fn the_three_verdicts_are_said_and_ranked() {
    let store = Some(Store::Healthy);
    let table = [
        (
            Health::NotDecided,
            "Slot A in use, health not decided yet.",
            Status::Unknown,
        ),
        (Health::Passed, "Slot A in use, health passed.", Status::Ok),
        (
            Health::Failed,
            "Slot A in use, health failed.",
            Status::Failed,
        ),
    ];
    for (h, words, st) in table {
        let b = answered(Some(Slot::A), h);
        assert!(said(store, b).contains(words), "{}", said(store, b));
        assert_eq!(status(store, b), st);
    }
    // A degraded store with a passed verdict is still *Degraded* (it is the store's fact, beside the verdict's).
    assert_eq!(
        status(
            Some(Store::Degraded),
            answered(Some(Slot::A), Health::Passed)
        ),
        Status::Degraded
    );
    // Nothing in any case is in capitals but the first letter of a sentence and the slot's letter.
    for store in STORES.map(Some).into_iter().chain([None]) {
        for boot in boots() {
            for w in said(store, boot).split_whitespace() {
                let word = w.trim_end_matches(['.', ',']);
                if word.len() > 1 && word.chars().all(|c| c.is_ascii_uppercase()) {
                    panic!("{word} is shouted in {}", said(store, boot));
                }
            }
        }
    }
}

/// The longest case is held under the summary's cap with room measured: the cap is not a number somebody hoped for.
#[test]
fn the_longest_case_is_measured_against_the_cap() {
    let mut longest = 0;
    for store in STORES.map(Some).into_iter().chain([None]) {
        for boot in boots() {
            longest = longest.max(said(store, boot).len());
        }
    }
    std::println!("longest case: {longest} of {SUMMARY_MAX} bytes");
    assert!(longest <= SUMMARY_MAX);
    assert!(
        longest >= 120,
        "the longest case is now {longest}; if the words got shorter, say so and move this floor"
    );
}

/// A4: the last event of a completed boot says what the display does not do.
#[test]
fn the_last_event_says_a_later_failure_is_not_shown() {
    let e = report_complete();
    assert_eq!(e.title.as_str(), "Boot report complete");
    assert_eq!(
        e.description.as_str(),
        "A failure after this point is not shown here. The serial console has it."
    );
}
