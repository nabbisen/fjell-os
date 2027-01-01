//! The broker's policy, tested **on the table the boot reads** (RFC-0.57-002 Amendment 6, criterion 20; E-194).
//!
//! These tests replace `fjell-tools`' `policy_eval.rs`, which held a hand-written copy of about half of the table and of the evaluator, and
//! `fjell-consistency-check`'s `endpoint-envelope`, which read this crate's text. Nothing here is a copy: `POLICY`, `evaluate`, `decide` and
//! `BROKERED_ENDPOINTS` are the ones the service links.

use super::*;
use fjell_cap::install::ENDPOINT_ENVELOPE;
use std::vec::Vec;

const ALL: CapRights = CapRights::ALL_NON_META;

fn rule_is_the_one_neg_test_shows(r: &PolicyRule) -> bool {
    r.requester == Requester::Image(ImageId::NEG_TEST) && r.resource == ResourceClass::Config
}

fn describe(r: &PolicyRule) -> std::string::String {
    std::format!(
        "{:?} {:?} for {:?} (rights {:#x})",
        r.kind,
        r.resource,
        r.requester,
        r.rights.0
    )
}

// ── BROKER-001 through BROKER-003, on the real table ─────────────────────────

#[test]
fn unknown_service_denied() {
    assert_eq!(
        evaluate(ImageId(99), ResourceClass::Endpoint, ALL),
        PolicyResult::Denied
    );
}

#[test]
fn a_word_that_names_no_class_is_the_class_that_is_denied_to_everyone() {
    assert_eq!(ResourceClass::from_u32(0xFF), ResourceClass::Any);
    assert_eq!(
        evaluate(ImageId::INIT, ResourceClass::from_u32(0xFF), ALL),
        PolicyResult::Denied
    );
}

#[test]
fn any_resource_denied_for_all_requesters() {
    for id in 0u16..=40 {
        assert_eq!(
            evaluate(ImageId(id), ResourceClass::Any, ALL),
            PolicyResult::Denied,
            "requester {id}"
        );
    }
}

#[test]
fn a_task_with_no_image_is_a_requester_like_another_and_no_wildcard() {
    // `0xFFFF` is the id of a task that has no image (`Tcb::new`'s sentinel). The old table's wildcard was also `0xFFFF`.
    let none = ImageId(0xFFFF);
    for class in 0u32..=10 {
        assert_eq!(
            evaluate(none, ResourceClass::from_u32(class), ALL),
            PolicyResult::Denied,
            "class {class}"
        );
    }
}

#[test]
fn rights_intersection() {
    // init requests everything; only task management and the two lease rights are in its TaskControl rule.
    let want = CapRights(TASK_MGMT.0 | CapRights::LEASE_CREATE.0 | CapRights::LEASE_REVOKE.0);
    assert_eq!(
        evaluate(ImageId::INIT, ResourceClass::TaskControl, ALL),
        PolicyResult::Granted {
            rights: want,
            object: None
        }
    );
}

#[test]
fn init_endpoint_granted() {
    assert!(matches!(
        evaluate(ImageId::INIT, ResourceClass::Endpoint, EP_RW),
        PolicyResult::Granted { .. }
    ));
}

#[test]
fn auditd_drain_granted_and_mmio_denied() {
    assert!(matches!(
        evaluate(ImageId::AUDITD, ResourceClass::AuditDrain, CapRights::AUDIT_DRAIN),
        PolicyResult::Granted { rights, .. } if rights.0 & CapRights::AUDIT_DRAIN.0 != 0
    ));
    assert_eq!(
        evaluate(
            ImageId::AUDITD,
            ResourceClass::MmioRegion,
            CapRights::MMIO_MAP
        ),
        PolicyResult::Denied
    );
}

#[test]
fn hardware_services_get_their_regions() {
    assert!(matches!(
        evaluate(ImageId::STORAGED, ResourceClass::DmaRegion, CapRights::DMA_ALLOC),
        PolicyResult::Granted { rights, .. } if rights == CapRights::DMA_ALLOC
    ));
    assert!(matches!(
        evaluate(ImageId::DRIVER_VIRTIO_BLK, ResourceClass::MmioRegion, CapRights::MMIO_MAP),
        PolicyResult::Granted { rights, .. } if rights == CapRights::MMIO_MAP
    ));
}

#[test]
fn partial_rights_request_is_not_widened() {
    // storaged asks for DMA_ALLOC only: DMA_REVOKE must not come with it.
    match evaluate(
        ImageId::STORAGED,
        ResourceClass::DmaRegion,
        CapRights::DMA_ALLOC,
    ) {
        PolicyResult::Granted { rights, .. } => {
            assert_eq!(rights, CapRights::DMA_ALLOC);
            assert_eq!(rights.0 & CapRights::DMA_REVOKE.0, 0);
        }
        PolicyResult::Denied => panic!("storaged DMA_ALLOC should be granted"),
    }
}

#[test]
fn the_broker_is_refused_like_any_image_with_no_rule() {
    // E-197: the evaluator used to grant the broker whatever it asked for before it read a rule. No rule names it, so on every class there is it gets what
    // an image with no rule gets: nothing.
    assert!(
        POLICY
            .iter()
            .all(|r| !r.requester.matches(ImageId::CAP_BROKER) || r.kind == PolicyKind::Deny),
        "a rule would grant the broker something, and this test would not be about the shortcut"
    );
    for class in 0u32..=10 {
        let class = ResourceClass::from_u32(class);
        assert_eq!(
            evaluate(ImageId::CAP_BROKER, class, ALL),
            PolicyResult::Denied,
            "{class:?}"
        );
        assert_eq!(
            decide(ImageId::CAP_BROKER, class, ALL),
            Decision::Refuse(Refusal::Policy),
            "{class:?}"
        );
    }
}

#[test]
fn semantic_services_granted_and_task_control_denied() {
    assert!(matches!(
        evaluate(ImageId::SEMANTIC_STREAM, ResourceClass::Semantic, SEND_RECV),
        PolicyResult::Granted { rights, .. } if rights.0 & CapRights::SEND.0 != 0
    ));
    assert_eq!(
        evaluate(ImageId::PROXY_TEXT, ResourceClass::TaskControl, TASK_MGMT),
        PolicyResult::Denied
    );
}

// ── BROKER-002: a deny beats an allow -- on the real table ───────────────────

#[test]
fn deny_priority_wins_over_allow() {
    // `neg-test` has both a deny and an allow for Config, in the table the service links.
    assert_eq!(
        evaluate(ImageId::NEG_TEST, ResourceClass::Config, EP_RW),
        PolicyResult::Denied
    );
}

#[test]
fn deny_priority_is_the_deny_and_not_the_default() {
    // The test above passes by default deny too, if the deny rule is gone and the allow with it. So take only the deny out of the real
    // table: the allow beside it is then granted, which is what the deny prevents.
    let without_the_deny: Vec<PolicyRule> = POLICY
        .iter()
        .copied()
        .filter(|r| !(rule_is_the_one_neg_test_shows(r) && r.kind == PolicyKind::Deny))
        .collect();
    assert_eq!(
        without_the_deny.len() + 1,
        POLICY.len(),
        "exactly one rule was taken out"
    );
    assert!(matches!(
        evaluate_in(
            &without_the_deny,
            ImageId::NEG_TEST,
            ResourceClass::Config,
            EP_RW
        ),
        PolicyResult::Granted { .. }
    ));
}

/// An `Allow` that a `Deny` always defeats confers nothing and says it does: it is a rule nobody can read the effect of. **Exactly one is
/// in the table, on purpose**: `neg-test`'s, which exists to show that a deny wins.
#[test]
fn no_allow_is_defeated_by_a_deny_except_the_one_that_shows_it() {
    let mut defeated = Vec::new();
    for a in POLICY.iter().filter(|r| r.kind == PolicyKind::Allow) {
        for d in POLICY.iter().filter(|r| r.kind == PolicyKind::Deny) {
            let covers_requester = d.requester == Requester::Any || d.requester == a.requester;
            if covers_requester && d.resource == a.resource {
                defeated.push(a);
            }
        }
    }
    let unexpected: Vec<_> = defeated
        .iter()
        .filter(|r| !rule_is_the_one_neg_test_shows(r))
        .map(|r| describe(r))
        .collect();
    assert!(
        unexpected.is_empty(),
        "an Allow that a Deny always defeats, and that nothing says is there to show it: {unexpected:#?}"
    );
    assert_eq!(
        defeated.len(),
        1,
        "the one Allow `neg-test` exists to show must still be in the table, and be defeated"
    );
}

// ── RFC v0.4-005: the rule that stood against diagnosticsd's own ─────────────

#[test]
fn diagnosticsd_may_be_granted_diagbundle_and_no_other_image_may() {
    let ask = CapRights(CapRights::MINT.0 | CapRights::INSPECT.0);
    assert!(matches!(
        evaluate(ImageId::DIAGNOSTICSD, ResourceClass::DiagBundle, ask),
        PolicyResult::Granted { object: None, .. }
    ));
    for id in 0u16..=40 {
        if id == ImageId::DIAGNOSTICSD.0 {
            continue;
        }
        assert_eq!(
            evaluate(ImageId(id), ResourceClass::DiagBundle, ask),
            PolicyResult::Denied,
            "image {id}"
        );
    }
}

#[test]
fn a_node_refuses_diagbundle_whoever_asks_because_the_class_has_no_installable_mapping() {
    // What `decide` -- the service's own decision -- does with the one rule that allows the class.
    let ask = CapRights(CapRights::MINT.0 | CapRights::INSPECT.0);
    assert_eq!(
        decide(ImageId::DIAGNOSTICSD, ResourceClass::DiagBundle, ask),
        Decision::Refuse(Refusal::NoInstallableMapping)
    );
    assert_eq!(
        decide(ImageId::NETD, ResourceClass::DiagBundle, ask),
        Decision::Refuse(Refusal::Policy)
    );
}

// ── The five services E-194 found named by the wrong number ──────────────────

#[test]
fn the_rules_for_the_networking_and_diagnostic_services_apply_to_those_services() {
    let one = |id: ImageId, class: ResourceClass, r: CapRights| evaluate(id, class, r);
    // Each of these was keyed on another image's id until 0.57.
    assert!(matches!(
        one(ImageId::NETD, ResourceClass::NetDevice, CapRights::RECV),
        PolicyResult::Granted { .. }
    ));
    assert!(matches!(
        one(
            ImageId::DRIVER_VIRTIO_NET,
            ResourceClass::NetDevice,
            CapRights::SEND
        ),
        PolicyResult::Granted { .. }
    ));
    assert!(matches!(
        one(
            ImageId::SECURE_TRANSPORTD,
            ResourceClass::SxtSession,
            CapRights::SEND
        ),
        PolicyResult::Granted { .. }
    ));
    assert!(matches!(
        one(ImageId::ATTESTD, ResourceClass::SxtSession, CapRights::SEND),
        PolicyResult::Granted { .. }
    ));
    // And not to the images whose ids they were mistaken for.
    for (wrong, class, r) in [
        (
            ImageId::SVC_TIMEOUT,
            ResourceClass::NetDevice,
            CapRights::RECV,
        ),
        (
            ImageId::SVC_FAULT,
            ResourceClass::NetDevice,
            CapRights::SEND,
        ),
        (
            ImageId::DRIVER_VIRTIO_NET,
            ResourceClass::SxtSession,
            CapRights::SEND,
        ),
        (ImageId::POWERD, ResourceClass::SxtSession, CapRights::SEND),
        (ImageId::NETD, ResourceClass::DiagBundle, CapRights::MINT),
    ] {
        assert_eq!(
            evaluate(wrong, class, r),
            PolicyResult::Denied,
            "{wrong:?} {class:?}"
        );
    }
}

// ── The grant path: policy, class, object, source ────────────────────────────

#[test]
fn the_one_installable_grant_is_neg_tests_and_is_a_subset_of_what_it_holds() {
    match decide(ImageId::NEG_TEST, ResourceClass::Endpoint, CapRights::SEND) {
        Decision::Grant {
            rights,
            object,
            broker_slot,
        } => {
            assert_eq!(rights, CapRights::SEND);
            assert_eq!(object, NEG_TEST_OWN_EP_OBJECT);
            let held = BROKERED_ENDPOINTS
                .iter()
                .find(|e| e.object == object)
                .unwrap();
            assert_eq!(held.broker_slot, broker_slot);
            assert!(rights.is_subset_of(CapRights(held.rights)));
        }
        other => panic!("expected the grant, got {other:?}"),
    }
}

#[test]
fn an_allowed_class_with_no_mapping_is_refused_by_the_class_and_not_the_object() {
    assert_eq!(
        decide(ImageId::NEG_TEST, ResourceClass::Semantic, CapRights::SEND),
        Decision::Refuse(Refusal::NoInstallableMapping)
    );
}

#[test]
fn an_endpoint_rule_with_no_object_is_refused_for_that() {
    assert_eq!(
        decide(ImageId::NETD, ResourceClass::Endpoint, EP_RW),
        Decision::Refuse(Refusal::NoObject)
    );
}

#[test]
fn a_rule_naming_an_object_the_broker_holds_nothing_on_is_refused_for_that() {
    // The real table, with the broker holding nothing: `neg-test`'s grant names an object no entry matches.
    assert_eq!(
        decide_in(
            POLICY,
            &[],
            ImageId::NEG_TEST,
            ResourceClass::Endpoint,
            CapRights::SEND
        ),
        Decision::Refuse(Refusal::NoSource)
    );
    // And with the real list but a rule that names another object.
    let mut rules: Vec<PolicyRule> = POLICY.to_vec();
    for r in rules.iter_mut().filter(|r| r.object.is_some()) {
        r.object = Some(NEG_TEST_OWN_EP_OBJECT + 100);
    }
    assert_eq!(
        decide_in(
            &rules,
            BROKERED_ENDPOINTS,
            ImageId::NEG_TEST,
            ResourceClass::Endpoint,
            CapRights::SEND
        ),
        Decision::Refuse(Refusal::NoSource)
    );
}

// ── The envelope and the brokered endpoints (what `endpoint-envelope` held) ──

/// `ENDPOINT_ENVELOPE` is documented as exactly the union of what the policy grants for the `Endpoint` class. A rule outside it would die
/// `PermissionDenied` in the kernel at runtime; an envelope wider than the table is authority nothing grants.
#[test]
fn the_install_envelope_is_the_union_of_the_endpoint_grants() {
    let mut union = 0u64;
    let mut n = 0;
    for r in POLICY
        .iter()
        .filter(|r| r.kind == PolicyKind::Allow && r.resource == ResourceClass::Endpoint)
    {
        union |= r.rights.0;
        n += 1;
    }
    assert!(
        n > 0,
        "no Endpoint-class Allow rule: a union of nothing proves nothing"
    );
    assert_eq!(
        CapRights(union),
        ENDPOINT_ENVELOPE,
        "the union of the {n} Endpoint-class Allow rules is not ENDPOINT_ENVELOPE"
    );
}

/// What is wrong with a list of brokered endpoints, each named. (A function and not a loop of asserts, so the tests below can plant a
/// fault in a copy and see it named.)
fn brokered_problems(entries: &[BrokeredEndpoint]) -> Vec<std::string::String> {
    let mut out = Vec::new();
    if entries.is_empty() {
        out.push("BROKERED_ENDPOINTS holds no entry".into());
    }
    for e in entries {
        if e.object == 0 {
            out.push("an entry for object 0: the broker must never hold endpoint object 0 (object-zero's invariant)".into());
        }
        if e.rights == 0 {
            out.push(std::format!(
                "object {} is brokered with no rights",
                e.object
            ));
        }
        if !CapRights(e.rights).is_subset_of(ENDPOINT_ENVELOPE) {
            out.push(std::format!(
                "object {} holds {:#x}, outside ENDPOINT_ENVELOPE: the kernel would refuse every install from it",
                e.object,
                e.rights
            ));
        }
    }
    out
}

#[test]
fn every_brokered_endpoint_is_within_the_envelope_and_is_not_object_zero() {
    assert_eq!(
        brokered_problems(BROKERED_ENDPOINTS),
        Vec::<std::string::String>::new()
    );
}

#[test]
fn a_planted_entry_for_object_zero_is_refused() {
    let mut e = BROKERED_ENDPOINTS.to_vec();
    e.push(BrokeredEndpoint { object: 0, ..e[0] });
    let p = brokered_problems(&e);
    assert!(p.iter().any(|w| w.contains("object 0")), "{p:?}");
}

#[test]
fn a_planted_entry_wider_than_the_envelope_is_refused() {
    let mut e = BROKERED_ENDPOINTS.to_vec();
    e[0].rights |= CapRights::TASK_KILL.0;
    let p = brokered_problems(&e);
    assert!(
        p.iter().any(|w| w.contains("outside ENDPOINT_ENVELOPE")),
        "{p:?}"
    );
}

#[test]
fn every_rule_that_names_an_object_names_one_the_broker_holds_with_at_least_those_rights() {
    let mut named = 0;
    for r in POLICY.iter().filter(|r| r.kind == PolicyKind::Allow) {
        let Some(object) = r.object else { continue };
        named += 1;
        let entry = BROKERED_ENDPOINTS
            .iter()
            .find(|e| e.object == object)
            .unwrap_or_else(|| {
                panic!(
                    "{} names object {object}, which BROKERED_ENDPOINTS has no entry for",
                    describe(r)
                )
            });
        assert!(
            r.rights.is_subset_of(CapRights(entry.rights)),
            "{} confers more than the broker holds on object {object} ({:#x}): authority is attenuated, never amplified",
            describe(r),
            entry.rights
        );
    }
    assert!(
        named > 0,
        "no rule names an object: the broker's sources would be authority nothing grants"
    );
}

#[test]
fn every_brokered_endpoint_is_named_by_a_rule() {
    for e in BROKERED_ENDPOINTS {
        assert!(
            POLICY.iter().any(|r| r.object == Some(e.object)),
            "BROKERED_ENDPOINTS holds object {} and no rule names it: the broker holds authority nothing grants",
            e.object
        );
    }
}

// ── The two places the kernel hands the broker its authority, held as text ───
//
// The kernel is not a host crate, so these two are the only checks here that read text and not a value. They are what `endpoint-envelope`
// held of `spawn.rs`: that the broker's `CapInstall` grant is the constant and not a copy of its value, and that its sources come from the
// one table and not from a hand-written list.

const SPAWN_RS: &str = include_str!("../../../fjell-kernel/src/task/spawn.rs");

/// The source without its `//` comments: `spawn.rs` names both constants in prose beside the code, and prose hands nobody anything.
fn code_of(src: &str) -> std::string::String {
    src.lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn spawn_hands_the_broker_the_constant(src: &str) -> bool {
    code_of(src).contains("install::ENDPOINT_ENVELOPE")
}

fn spawn_reads_the_one_table(src: &str) -> bool {
    code_of(src).contains("in fjell_abi::service::BROKERED_ENDPOINTS")
}

#[test]
fn spawn_rs_hands_the_broker_the_envelope_constant_and_reads_the_one_table() {
    assert!(spawn_hands_the_broker_the_constant(SPAWN_RS));
    assert!(spawn_reads_the_one_table(SPAWN_RS));
}

#[test]
fn a_literal_copy_in_spawn_rs_is_seen() {
    let mutated = SPAWN_RS.replace("install::ENDPOINT_ENVELOPE", "install::SOMETHING_ELSE");
    assert_ne!(mutated, SPAWN_RS);
    assert!(!spawn_hands_the_broker_the_constant(&mutated));
}

#[test]
fn spawn_rs_spelling_the_sources_by_hand_is_seen() {
    // The loop only. The comment above it still names the table, and must not be enough.
    let mutated = SPAWN_RS.replace(
        "in fjell_abi::service::BROKERED_ENDPOINTS",
        "in SOMETHING_ELSE",
    );
    assert!(mutated.contains("BROKERED_ENDPOINTS"));
    assert_ne!(mutated, SPAWN_RS);
    assert!(!spawn_reads_the_one_table(&mutated));
}

// ── The names the service and its test service use for the wire ──────────────

#[test]
fn the_wire_values_of_the_classes_are_the_discriminants() {
    // `neg-test` names `Endpoint` and `Semantic` by `ResourceClass`, not by a number it copied (it still writes 2, 4 and 6 for three others): this is the number on the wire.
    assert_eq!(ResourceClass::Endpoint as u16, 1);
    assert_eq!(ResourceClass::Semantic as u16, 7);
    for v in 0u32..=10 {
        assert_eq!(ResourceClass::from_u32(v) as u16 as u32, v);
    }
}

// ── BROKER-013: the start (RFC-0.57-012 Part 2) ──────────────────────────────
//
// `admit` is what `main.rs` asks about **every** message before it reads what the message wants. The emulator cannot try the broker before `init` has
// started it (by the time any test program runs, `init` has); so the decision is tried here, on the function the service calls.

use fjell_service_api::tags;

const INIT: u16 = 0; // `ImageId::INIT.0`
const OTHER: u16 = 20; // `ImageId::NEG_TEST.0`

#[test]
fn before_the_start_is_over_a_request_gets_nothing_whoever_asks() {
    for sender in [INIT, OTHER, 0xFFFF] {
        assert_eq!(
            admit(BrokerState::Bootstrap, tags::CAP_REQUEST, sender),
            Admission::Deny,
            "sender {sender}"
        );
    }
    // the control: once enforcing, a request goes on to the policy
    assert_eq!(
        admit(BrokerState::Enforcing, tags::CAP_REQUEST, OTHER),
        Admission::Proceed
    );
}

#[test]
fn only_init_can_end_the_start_and_only_once() {
    assert_eq!(
        admit(BrokerState::Bootstrap, tags::BOOTSTRAP_COMPLETE, INIT),
        Admission::Start
    );
    for sender in [OTHER, 1, 0xFFFF] {
        assert_eq!(
            admit(BrokerState::Bootstrap, tags::BOOTSTRAP_COMPLETE, sender),
            Admission::Refuse,
            "sender {sender} is not init"
        );
    }
    // a second one, from `init` itself (the `NEG:POLICY:BOOTSTRAP_GUARD` case in the emulator, which sends it from neg-test)
    for sender in [INIT, OTHER] {
        assert_eq!(
            admit(BrokerState::Enforcing, tags::BOOTSTRAP_COMPLETE, sender),
            Admission::Refuse
        );
    }
}

/// Everything else is for the handlers, which have their own checks (`CAP_REVOKE` is refused for a lease that the broker did not grant, and
/// a table with no grant in it holds none).
#[test]
fn other_messages_are_not_decided_here() {
    for state in [BrokerState::Bootstrap, BrokerState::Enforcing] {
        for label in [tags::CAP_REVOKE, tags::SERVICE_SHUTDOWN, 0x7777] {
            assert_eq!(admit(state, label, OTHER), Admission::Proceed);
        }
    }
}
