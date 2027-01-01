//! **The capability broker's policy, apart from its endpoint** (RFC-0.57-002 Amendment 6, criterion 20; closes E-194).
//!
//! The service binary owns the endpoint, the delegation table and the kernel calls; this library owns **what a request means**: the table,
//! the evaluator that reads it, and the decision the service acts on. The boot runs this code and the host tests run this code, so a test of
//! the policy is a test of the policy and not of a copy of it. (Until 0.57 the table lived in `main.rs` and `fjell-tools`' `policy_eval.rs`
//! held a hand-written copy of about half of it, which five of the table's service ids did not match.)
//!
//! **No number is written twice.** A requester is an [`ImageId`] or [`Requester::Any`]; rights are [`CapRights`]; a resource class is
//! [`ResourceClass`]. `0xFFFF` is the id of a task that has no image, and is a requester like another: nothing here is a wildcard by
//! its value.
//!
//! ```text
//! Phase 1: explicit Deny  → reject immediately
//! Phase 2: explicit Allow → grant with rights intersection (the first rule whose intersection is not empty)
//! Phase 3: default Deny   → reject (BROKER-001)
//! ```
#![no_std]
#![forbid(unsafe_code)]
#[cfg(test)]
extern crate std;

use fjell_abi::service::{BROKERED_ENDPOINTS, BrokeredEndpoint, ImageId, NEG_TEST_OWN_EP_OBJECT};
use fjell_cap::CapRights;

// ── Rights bundles ───────────────────────────────────────────────────────────

/// Endpoint send + call + recv set (for most IPC services).
const EP_RW: CapRights = CapRights(
    CapRights::SEND.0
        | CapRights::RECV.0
        | CapRights::CALL.0
        | CapRights::REPLY.0
        | CapRights::COPY.0,
);

/// The `Endpoint`-class rights `init` and the networking services are granted: `EP_RW` and the right to mint.
const EP_RW_MINT: CapRights = CapRights(EP_RW.0 | CapRights::MINT.0);

/// Task management rights bundle.
const TASK_MGMT: CapRights = CapRights(
    CapRights::TASK_CREATE.0
        | CapRights::TASK_START.0
        | CapRights::TASK_STATUS.0
        | CapRights::TASK_KILL.0,
);

/// Hardware access a driver or `devmgr` may map: the region and a look at it.
const MMIO_MAP_INSPECT: CapRights = CapRights(CapRights::MMIO_MAP.0 | CapRights::INSPECT.0);

/// What a driver may do with a DMA region.
const DMA_ALL: CapRights =
    CapRights(CapRights::DMA_ALLOC.0 | CapRights::DMA_USE.0 | CapRights::DMA_REVOKE.0);

/// Send and receive, and nothing else.
const SEND_RECV: CapRights = CapRights(CapRights::SEND.0 | CapRights::RECV.0);

// ── Resource classes ─────────────────────────────────────────────────────────

/// The kind of kernel object / authority being requested. The discriminant is the wire value in word 0 of a `CAP_REQUEST`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum ResourceClass {
    Any = 0,
    Endpoint = 1,
    TaskControl = 2,
    AuditDrain = 3,
    MmioRegion = 4,
    DmaRegion = 5,
    Config = 6,
    Semantic = 7,
    // ── v0.4 additions ──────────────────────────────────────────────────────
    /// virtio-net device capability (RFC v0.4-001).
    NetDevice = 8,
    /// `secure-transportd` session slot (RFC v0.4-003).
    SxtSession = 9,
    /// `diagnosticsd` bundle construction authority (RFC v0.4-005).
    DiagBundle = 10,
}

impl ResourceClass {
    /// The class a request's word 0 names. **A value that names no class is [`Self::Any`]**, which the policy denies to everyone.
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Endpoint,
            2 => Self::TaskControl,
            3 => Self::AuditDrain,
            4 => Self::MmioRegion,
            5 => Self::DmaRegion,
            6 => Self::Config,
            7 => Self::Semantic,
            8 => Self::NetDevice,
            9 => Self::SxtSession,
            10 => Self::DiagBundle,
            _ => Self::Any,
        }
    }
}

// ── Policy types ─────────────────────────────────────────────────────────────

/// Whom a rule is about: one image, or every requester.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requester {
    /// Every requester.
    Any,
    /// The image the kernel attests as the sender (RFC 055). `ImageId(0xFFFF)` is a task that has no image, and matches only itself.
    Image(ImageId),
}

impl Requester {
    fn matches(self, sender: ImageId) -> bool {
        match self {
            Requester::Any => true,
            Requester::Image(id) => id == sender,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyKind {
    Allow,
    Deny,
}

#[derive(Clone, Copy, Debug)]
pub struct PolicyRule {
    pub requester: Requester,
    pub resource: ResourceClass,
    pub kind: PolicyKind,
    /// Rights mask. Meaningful only for `Allow`.
    pub rights: CapRights,
    /// The kernel object an `Allow` rule confers (RFC-0.45-002 R6): the `Endpoint` object id
    /// the broker installs a capability to. **`None` means the rule confers nothing the broker
    /// can install** -- the request is refused (`CAP_DENIED`) and says so. Only `Endpoint` is
    /// installable today (`fjell_cap::install::INSTALLABLE_KINDS`), and a rule gets an object
    /// only together with a consumer that needs it; every rule below but one is `None`.
    pub object: Option<u32>,
}

// ── Policy table ─────────────────────────────────────────────────────────────
//
// Evaluation order: first Deny wins → then first Allow wins → default Deny.
// BROKER-001: default deny.  BROKER-002: deny > allow.  An `Allow` is what policy permits, not a grant that is delivered: only an `Endpoint` rule with an `object` can be installed (one rule), so the other rows below are permissions that nothing can deliver.

pub const POLICY: &[PolicyRule] = &[
    // ── Explicit denies ───────────────────────────────────────────────────────
    // No service may request "Any" resource class (bootstrap authority).
    PolicyRule {
        requester: Requester::Any,
        resource: ResourceClass::Any,
        kind: PolicyKind::Deny,
        rights: CapRights(0),
        object: None,
    },
    // ── Explicit allows ───────────────────────────────────────────────────────
    // init: task management + endpoint routing during boot.
    PolicyRule {
        requester: Requester::Image(ImageId::INIT),
        resource: ResourceClass::TaskControl,
        kind: PolicyKind::Allow,
        rights: CapRights(TASK_MGMT.0 | CapRights::LEASE_CREATE.0 | CapRights::LEASE_REVOKE.0),
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::INIT),
        resource: ResourceClass::Endpoint,
        kind: PolicyKind::Allow,
        rights: EP_RW_MINT,
        object: None,
    },
    // ── RFC 042: neg-test policy rules (demonstrate DENY_PRIORITY) ────────────
    // NEG_TEST is denied from Config — explicit deny takes precedence even when
    // an allow rule for the same requester+resource exists (BROKER-002).
    PolicyRule {
        requester: Requester::Image(ImageId::NEG_TEST),
        resource: ResourceClass::Config,
        kind: PolicyKind::Deny,
        rights: CapRights(0),
        object: None,
    },
    // This allow would grant Config access to NEG_TEST, but the deny above
    // is evaluated first (phase 1 > phase 2), so it never fires. **It is the one `Allow` in the
    // table that a `Deny` always defeats, and it is there to show that** -- the host test
    // `no_allow_is_defeated_by_a_deny_except_the_one_that_shows_it` names it, and nothing else.
    PolicyRule {
        requester: Requester::Image(ImageId::NEG_TEST),
        resource: ResourceClass::Config,
        kind: PolicyKind::Allow,
        rights: EP_RW,
        object: None,
    },
    // ── RFC-0.45-002: the grant path's demonstration (the only installable rule) ─
    // NEG_TEST may be handed a `SEND`-only capability to **its own scratch endpoint**
    // (`NEG_TEST_OWN_EP_OBJECT`). This is not a convenience kept for a test: the capability
    // is a strict subset of the one `neg-test` already holds on that object (slot 0, with
    // more rights), so the grant confers **no authority it does not have** -- it exists so the
    // first runtime install is exercised on a requester and an object that really exist.
    // Nothing else in the tree can serve as a requester (`SECURE_TRANSPORTD`'s `SxtSession`
    // names no object yet). The `policy` tier asserts this grant, its use and its revocation.
    PolicyRule {
        requester: Requester::Image(ImageId::NEG_TEST),
        resource: ResourceClass::Endpoint,
        kind: PolicyKind::Allow,
        rights: CapRights::SEND,
        object: Some(NEG_TEST_OWN_EP_OBJECT),
    },
    // An *allowed* class with no installable mapping, to show the broker refuses it rather
    // than falling through to an `Endpoint` install (the `_ =>` arm RFC-0.45-002 R6 removed).
    // It exists only so that refusal is reachable from a requester the harness controls.
    //
    // **Which refusal fires: the class->kind `match`, not the object.** `Semantic` (7) has no arm,
    // so the grant path replies `CAP_DENIED` with "resource class has no installable mapping"
    // *before* `object` is read. `object: None` on this rule is therefore unreachable
    // belt-and-braces, not the cause -- and this rule can never confer anything, so the `Allow`
    // and the `rights` below are inert. *Corrected 2026-11-17 at the architect's review: this
    // comment said the rule "confers nothing -- `object: None` -- and is refused by design",
    // naming the wrong mechanism for a correct outcome. The marker it makes reachable
    // (`UNMAPPED_CLASS_REFUSED`) tests the class arm, which is what it should test.*
    PolicyRule {
        requester: Requester::Image(ImageId::NEG_TEST),
        resource: ResourceClass::Semantic,
        kind: PolicyKind::Allow,
        rights: CapRights::SEND,
        object: None,
    },
    // service-manager: task lifecycle + endpoint management.
    PolicyRule {
        requester: Requester::Image(ImageId::SERVICE_MANAGER),
        resource: ResourceClass::TaskControl,
        kind: PolicyKind::Allow,
        rights: TASK_MGMT,
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::SERVICE_MANAGER),
        resource: ResourceClass::Endpoint,
        kind: PolicyKind::Allow,
        rights: EP_RW,
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::SERVICE_MANAGER),
        resource: ResourceClass::Config,
        kind: PolicyKind::Allow,
        rights: EP_RW,
        object: None,
    },
    // auditd: kernel audit ring drain.
    PolicyRule {
        requester: Requester::Image(ImageId::AUDITD),
        resource: ResourceClass::AuditDrain,
        kind: PolicyKind::Allow,
        rights: CapRights(CapRights::AUDIT_DRAIN.0 | CapRights::INSPECT.0),
        object: None,
    },
    // storaged + virtio-blk driver: hardware access.
    PolicyRule {
        requester: Requester::Image(ImageId::STORAGED),
        resource: ResourceClass::MmioRegion,
        kind: PolicyKind::Allow,
        rights: MMIO_MAP_INSPECT,
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::STORAGED),
        resource: ResourceClass::DmaRegion,
        kind: PolicyKind::Allow,
        rights: DMA_ALL,
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::DRIVER_VIRTIO_BLK),
        resource: ResourceClass::MmioRegion,
        kind: PolicyKind::Allow,
        rights: MMIO_MAP_INSPECT,
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::DRIVER_VIRTIO_BLK),
        resource: ResourceClass::DmaRegion,
        kind: PolicyKind::Allow,
        rights: DMA_ALL,
        object: None,
    },
    // configd: config read.
    PolicyRule {
        requester: Requester::Image(ImageId::CONFIGD),
        resource: ResourceClass::Config,
        kind: PolicyKind::Allow,
        rights: EP_RW,
        object: None,
    },
    // devmgr: MMIO enumeration.
    PolicyRule {
        requester: Requester::Image(ImageId::DEVMGR),
        resource: ResourceClass::MmioRegion,
        kind: PolicyKind::Allow,
        rights: MMIO_MAP_INSPECT,
        object: None,
    },
    // semantic-stream / proxy-text.
    PolicyRule {
        requester: Requester::Image(ImageId::SEMANTIC_STREAM),
        resource: ResourceClass::Semantic,
        kind: PolicyKind::Allow,
        rights: EP_RW,
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::PROXY_TEXT),
        resource: ResourceClass::Semantic,
        kind: PolicyKind::Allow,
        rights: CapRights(CapRights::SEND.0 | CapRights::RECV.0 | CapRights::COPY.0),
        object: None,
    },
    // ── RFC v0.4-001: virtio-net driver ──────────────────────────────────────
    // The virtio-net driver may map MMIO and DMA regions, and bind/ack IRQs.
    PolicyRule {
        requester: Requester::Image(ImageId::DRIVER_VIRTIO_NET),
        resource: ResourceClass::MmioRegion,
        kind: PolicyKind::Allow,
        rights: MMIO_MAP_INSPECT,
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::DRIVER_VIRTIO_NET),
        resource: ResourceClass::DmaRegion,
        kind: PolicyKind::Allow,
        rights: DMA_ALL,
        object: None,
    },
    // The driver may send/recv packets on its NetDevice capability.
    PolicyRule {
        requester: Requester::Image(ImageId::DRIVER_VIRTIO_NET),
        resource: ResourceClass::NetDevice,
        kind: PolicyKind::Allow,
        rights: CapRights(CapRights::SEND.0 | CapRights::RECV.0 | CapRights::INSPECT.0),
        object: None,
    },
    // ── RFC v0.4-002: netd ────────────────────────────────────────────────────
    // netd receives the NetDevice capability and allocates Session caps.
    PolicyRule {
        requester: Requester::Image(ImageId::NETD),
        resource: ResourceClass::NetDevice,
        kind: PolicyKind::Allow,
        rights: CapRights(CapRights::RECV.0 | CapRights::INSPECT.0 | CapRights::MINT.0),
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::NETD),
        resource: ResourceClass::Endpoint,
        kind: PolicyKind::Allow,
        rights: EP_RW_MINT,
        object: None,
    },
    // ── RFC v0.4-003: secure-transportd ──────────────────────────────────────
    // secure-transportd may acquire SxtSession caps and open Endpoint channels.
    PolicyRule {
        requester: Requester::Image(ImageId::SECURE_TRANSPORTD),
        resource: ResourceClass::SxtSession,
        kind: PolicyKind::Allow,
        rights: CapRights(CapRights::SEND.0 | CapRights::RECV.0 | CapRights::MINT.0),
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::SECURE_TRANSPORTD),
        resource: ResourceClass::Endpoint,
        kind: PolicyKind::Allow,
        rights: EP_RW,
        object: None,
    },
    // upgraded may open an SxtSession to request update metadata.
    PolicyRule {
        requester: Requester::Image(ImageId::UPGRADED),
        resource: ResourceClass::SxtSession,
        kind: PolicyKind::Allow,
        rights: SEND_RECV,
        object: None,
    },
    // ── RFC v0.4-005: diagnosticsd ────────────────────────────────────────────
    // diagnosticsd is the only service named for DiagBundle. Every other requester has no rule and
    // is refused by default (BROKER-001). (A rule that denied the class to everyone stood here until 0.57
    // and defeated this one -- a deny always wins -- so nobody held the authority the comment named.)
    PolicyRule {
        requester: Requester::Image(ImageId::DIAGNOSTICSD),
        resource: ResourceClass::DiagBundle,
        kind: PolicyKind::Allow,
        rights: CapRights(CapRights::MINT.0 | CapRights::INSPECT.0),
        object: None,
    },
    PolicyRule {
        requester: Requester::Image(ImageId::DIAGNOSTICSD),
        resource: ResourceClass::SxtSession,
        kind: PolicyKind::Allow,
        rights: SEND_RECV,
        object: None,
    },
    // attestd: a rule left from the attestation push (v0.4-005 §5.3) that RFC-0.35-002 retracted; an SxtSession is not installable.
    PolicyRule {
        requester: Requester::Image(ImageId::ATTESTD),
        resource: ResourceClass::SxtSession,
        kind: PolicyKind::Allow,
        rights: SEND_RECV,
        object: None,
    },
];

// ── Policy evaluator ─────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyResult {
    /// `rights`: the intersected rights mask; `object`: what the matching rule confers
    /// (`None` = nothing installable, RFC-0.45-002 R6).
    Granted {
        rights: CapRights,
        object: Option<u32>,
    },
    Denied,
}

/// Three-phase policy evaluation (BROKER-001 / BROKER-002) over **the table**.
pub fn evaluate(requester: ImageId, resource: ResourceClass, requested: CapRights) -> PolicyResult {
    evaluate_in(POLICY, requester, resource, requested)
}

/// The evaluator, over any table -- so a host test can ask what the same request gets when a rule is taken out of the real one.
///
/// 1. Scan for explicit `Deny` matching (requester, resource) — reject immediately.
/// 2. Scan for explicit `Allow` — return intersection of requested and granted rights.
/// 3. Default deny — BROKER-001.
pub fn evaluate_in(
    rules: &[PolicyRule],
    requester: ImageId,
    resource: ResourceClass,
    requested: CapRights,
) -> PolicyResult {
    // The broker is a requester like any other image (E-197): it is granted what a rule gives it, and no rule names it. Until a shortcut here was removed,
    // the evaluator granted it whatever it asked for **before it read any rule** -- a grant the table did not contain.
    // Phase 1: explicit deny.
    for rule in rules {
        if rule.kind == PolicyKind::Deny
            && rule.requester.matches(requester)
            && rule.resource == resource
        {
            return PolicyResult::Denied;
        }
    }

    // Phase 2: explicit allow.
    for rule in rules {
        if rule.kind == PolicyKind::Allow
            && rule.requester.matches(requester)
            && rule.resource == resource
        {
            let granted = CapRights(rule.rights.0 & requested.0);
            if granted.0 != 0 {
                return PolicyResult::Granted {
                    rights: granted,
                    object: rule.object,
                };
            }
        }
    }

    // Phase 3: default deny (BROKER-001).
    PolicyResult::Denied
}

// ── The decision the service acts on ─────────────────────────────────────────

/// Why a request was refused. Each reply is `CAP_DENIED`; the line the service prints says which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No rule allows it (a deny, or default deny). The service says nothing.
    Policy,
    /// A rule allows it, and the class is not one the broker can install. **Only `Endpoint` is installable**; `TaskControl` stays refused
    /// because it would be `ObjectScope::Any` control over every task, and there is no scoped design for it.
    NoInstallableMapping,
    /// A rule allows an installable class and names no object.
    NoObject,
    /// A rule names an object the broker holds no capability to (`BROKERED_ENDPOINTS` has no entry).
    NoSource,
}

impl Refusal {
    /// The console line for the refusal, or `None` for a policy refusal, which has always been silent.
    pub fn line(self) -> Option<&'static str> {
        match self {
            Refusal::Policy => None,
            Refusal::NoInstallableMapping => {
                Some("cap-broker: refused: resource class has no installable mapping")
            }
            Refusal::NoObject => {
                Some("cap-broker: refused: the matching rule confers no installable object")
            }
            Refusal::NoSource => Some(
                "cap-broker: refused: the broker holds no capability to the object the rule names",
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Install a capability derived from the one the broker holds at `broker_slot` (on endpoint `object`) with `rights` -- before the
    /// service's own checks: table room, the requester's limit.
    Grant {
        rights: CapRights,
        object: u32,
        broker_slot: u32,
    },
    Refuse(Refusal),
}

/// What the broker does with a request: the policy, then the three things an install needs -- a class the broker installs, an object the
/// rule names, and a capability the broker holds to derive it from (RFC-0.46-002: it installs only what it HOLDS). Over the real table and
/// the real list of what the broker holds.
pub fn decide(requester: ImageId, resource: ResourceClass, requested: CapRights) -> Decision {
    decide_in(POLICY, BROKERED_ENDPOINTS, requester, resource, requested)
}

/// [`decide`] over any table and any list of what the broker holds, so a host test can ask what a rule that names an object nothing
/// brokers is refused for.
pub fn decide_in(
    rules: &[PolicyRule],
    brokered: &[BrokeredEndpoint],
    requester: ImageId,
    resource: ResourceClass,
    requested: CapRights,
) -> Decision {
    let PolicyResult::Granted { rights, object } =
        evaluate_in(rules, requester, resource, requested)
    else {
        return Decision::Refuse(Refusal::Policy);
    };
    // R6: class -> kind is an explicit table with **no wildcard arm**. It used to end `_ => Endpoint`, so a class with no mapping
    // silently became an Endpoint install.
    match resource {
        ResourceClass::Endpoint => {}
        _ => return Decision::Refuse(Refusal::NoInstallableMapping),
    }
    let Some(object_id) = object else {
        return Decision::Refuse(Refusal::NoObject);
    };
    let Some(source) = brokered.iter().find(|e| e.object == object_id) else {
        return Decision::Refuse(Refusal::NoSource);
    };
    Decision::Grant {
        rights,
        object: source.object,
        broker_slot: source.broker_slot,
    }
}

// ── The start (BROKER-013) ────────────────────────────────────────────────────

/// Where the broker is: `Bootstrap` until `init` says the boot's grants are in place, and `Enforcing` after (RFC 040 §2.1). One way only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrokerState {
    Bootstrap,
    Enforcing,
}

/// What the broker does with a message, **before it looks at what the message asks** (BROKER-013).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission {
    /// `BOOTSTRAP_COMPLETE` from `init` while the broker is in `Bootstrap`: the broker starts enforcing.
    Start,
    /// `BOOTSTRAP_COMPLETE` from anybody else, or once the broker is already enforcing: refused, and nothing changes.
    Refuse,
    /// A `CAP_REQUEST` before the start is over: **nothing is given**, whoever asks (`init` included: its requests are the bootstrap's own, and
    /// are not made through the broker).
    Deny,
    /// Not for this function to decide: the policy, or the revoke, or the shutdown, each of which has its own checks.
    Proceed,
}

/// The decision of BROKER-013, on the message's label and the sender the kernel names (RFC 055), and not on anything in the payload. **The service
/// calls this for every message**, so a host test of it is a test of what the boot runs.
///
/// * Only `init` ([`ImageId::INIT`]) can end the start, and only once.
/// * Before it is ended, no `CAP_REQUEST` is granted.
pub fn admit(state: BrokerState, label: u16, sender_image: u16) -> Admission {
    use fjell_service_api::tags;
    if label == tags::BOOTSTRAP_COMPLETE {
        return if state == BrokerState::Bootstrap && sender_image == ImageId::INIT.0 {
            Admission::Start
        } else {
            Admission::Refuse
        };
    }
    if label == tags::CAP_REQUEST && state == BrokerState::Bootstrap {
        return Admission::Deny;
    }
    Admission::Proceed
}

#[cfg(test)]
mod tests;
