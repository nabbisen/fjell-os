# Design Rules: Authority and Messages

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

How it works is explained in [Capability & Lease](../external-design/capability-lease.md) and [IPC](../external-design/ipc.md). How authority
is given, named and ended was decided in [ADR-0.57-001](../adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md).

## Capabilities

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CAP-001 (CAP-INV-001, CAP-INV-002) | A capability is an object inside the kernel. Only the kernel makes one, and a task can never reach it directly | **Held** | A task holds a number, a *handle*, and no more |
| CAP-002 | A handle may be guessed, but a stale one is refused by its generation | **Held** | `require_cap_stale_generation_rejected`; `NEG:CAP:STALE_HANDLE_GENERATION_MISMATCH` |
| CAP-003 | A capability that is not active cannot be used | **Held** | `require_cap_empty_slot_rejected` |
| CAP-004 (CAP-INV-003) | A check looks at the kind **and** the rights | **Held** | `the_first_failure_in_the_normative_order_is_the_answer_for_every_combination` |
| CAP-005 (CAP-INV-004) | Deriving a capability never adds a right | **Held** | `cap_mint_rights_amplification_rejected`; proved for the rights calculation |
| CAP-006 (CAP-INV-004) | Giving a capability to another task never adds a right | **Held** | `rights_the_source_does_not_hold_are_refused_even_inside_the_envelope` |
| CAP-007 (CAP-INV-005) | A revoked capability can still be looked up, and fails every check | **Held** | `require_cap_revoked_lease_rejected`; `NEG:CAP:LEASE_REVOKED` |
| CAP-008 (IPC-INV-001) | Every message to or from an endpoint is preceded by a capability check | **Held** | `NEG:CAP:RECV_REFUSES_NON_ENDPOINT`. A reply is authorised by the call it answers (CALL-002) |
| CAP-009 | The kernel never skips a check for convenience | **Held** | The `authority-funnel` check fails on a system call that takes a capability and does not go through `require_cap` |
| CAP-RIGHTS-001, CAP-RIGHTS-003 | A derived capability's rights are a subset of its parent's (RFC-v0.17-002) | **Held** | Proved: `mint_never_amplifies`; `rights_subset_matches_model_exhaustive_low_bits` |
| CAP-RIGHTS-002 | Copying a capability does not change its rights | **Held** | Proved: `copy_preserves_rights` |
| CAP-RIGHTS-004 | Deriving a capability never widens its scope | **Held** | `Capability::derive` keeps the parent's scope or refuses |
| CAP-RIGHTS-005 | A dropped or stale handle cannot be derived from | **Held** | As CS-002 |

### Dropping a capability

From RFC 032.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CS-001 | A dropped capability cannot be used | **Held** | `cap_drop_active_slot_succeeds` |
| CS-002 | Its old handle fails the generation check | **Held** | `within_an_incarnation_a_released_slots_old_handle_is_still_stale` |
| CS-003 | Dropping never gives authority | **Held** | It only empties a slot |
| CS-004 | A revoked capability can be dropped | **Held** | `cap_drop_allows_dropping_revoked_lease_cap`; `NEG:CAP:DROP_ON_REVOKED` |
| CS-005 | Safety never depends on a task dropping something | **Held** | Revocation works through the lease |
| CS-006 | A slot is used again only under a new generation | **Held** | `cap_drop_slot_reusable_after_drop` |

## Leases

RFC 033 gave the numbers LEASE-001 to LEASE-006 a second meaning, and the code and later RFCs use that one. So those numbers have RFC 033's
meaning here. Three rules of the founding design had no place in it. They have the numbers LEASE-007 to LEASE-009.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| LEASE-001 (LEASE-INV-001; founding LEASE-002) | Revoking a lease is one step: its epoch moves on. The work does not grow with the number of capabilities | **Held** | `revoke_increments_epoch`. Waking the blocked tasks then looks through every message queue, which is bounded by the table sizes. RFC 034 asked for a list per lease |
| LEASE-002 (LEASE-INV-002; founding LEASE-001) | Every capability bound to a revoked lease fails | **Held** | `old_binding_rejected_after_revoke`; proved |
| LEASE-003 | The kernel does not follow a grant from task to task to revoke it | **Held** | Revoking a lease ends that lease only. `cap_revoke` follows copies inside the caller's own table |
| LEASE-004 | A tree of grants that ends with its root belongs to the broker | **Not built** | The broker revokes one grant at a time |
| LEASE-005 | A task can drop a capability whose lease is revoked | **Held** | As CS-004 |
| LEASE-006 | A capability with another epoch than its lease is always refused | **Held** | `check_active_rejects_old_epoch`; proved |
| LEASE-007 (LEASE-INV-003; founding LEASE-003) | A lease id with an old generation is invalid | **Held** | `stale_lease_id_rejected`; `NEG:LEASE:STALE_BINDING_STAYS_REVOKED` |
| LEASE-008 (founding LEASE-004) | A capability without a lease exists only where the kernel starts a task, by a named exception | **Held** | The `bootstrap-leases` check. The exceptions are `init`, which starts everything else, and one capability each in `sample-service` and `neg-test` |
| LEASE-009 (founding LEASE-005) | Only the broker can create leases, in principle | **Partly held** | `init` can too, and never does (row 58). So can two test services |
| LEASE-010 (founding LEASE-006) | Every revocation leaves an audit record | **Held** | `NEG:AUDIT:LEASE_REVOCATION_DECODES_AS_REVOKED` |
| LEASE-VERUS-001 to LEASE-VERUS-004 | A binding works only while its lease is active and the epoch matches; revoking moves the epoch on; an older binding never works again; a revoked capability can be dropped (RFC-v0.17-003) | **Held** | Proved: `revoked_binding_not_usable`, `revoke_advances_epoch`, `drop_allowed_after_revoke`; `crates/fjell-cap/tests/lease_conformance.rs` |
| LEASE-VERUS-005 | Safety does not depend on clearing old capabilities away | **Held** | Proved: `recycled_slot_is_not_its_predecessor`. A lease whose epoch cannot rise is retired, not reused |

## The broker

The broker is the one service that can give another service a capability.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| BROKER-001 (BROKER-INV-001) | A request that no rule allows is refused | **Held** | `unknown_service_denied`; `NEG:POLICY:DEFAULT_DENY` |
| BROKER-002 (BROKER-INV-002) | A rule that denies wins over one that allows | **Held** | `deny_priority_wins_over_allow`; `NEG:POLICY:DENY_PRIORITY` |
| BROKER-003 (BROKER-INV-003) | Nothing is given that is not in the policy | **Held** | `no_allow_is_defeated_by_a_deny_except_the_one_that_shows_it` |
| BROKER-004 (BROKER-INV-004) | Every grant is bound to a lease | **Held** | `lease_zero_is_refused`; `NEG:POLICY:GRANT_REVOKE_KILLS_CAP` |
| BROKER-005 (BROKER-INV-005) | A grant has no more rights than were asked for, and no more than its source has | **Held** | `partial_rights_request_is_not_widened`; `a_subset_of_the_source_is_conferrable` |
| BROKER-006 | A capability that must not be passed on has no right to be copied or derived | **Held** | Nobody can pass one on: only the broker holds the right to install (`the_install_right_itself_is_never_conferred`) |
| BROKER-007 (BOOT-INV-003) | Start-up authority is never given to an ordinary service | **Held** | `every_source_kind_but_endpoint_is_permission_denied` |
| BROKER-008 | Every permission given, refused or revoked is recorded | **Partly held** | Grants and revocations are. A refusal by policy is a line on the console, because no service can write an audit record (row 11) |

## Authority at start-up

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| BOOT-INV-001 | Only `init` receives the start-up set of capabilities. Every other service gets its authority through the broker | **Replaced** | The kernel gives each task its own set when it creates it, from a table, bound to a lease that can be revoked (ADR-0.57-001, RFC-0.48-001). The broker gives what is asked for later |
| BOOT-INV-002 | Start-up authority ends when the system is up | **Held** | `init` exits when the boot is complete, and its capabilities end with it |

## Calls and replies

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CALL-001 | A caller that waits for its answer is blocked | **Held** | Every boot depends on it |
| CALL-002 (IPC-INV-002, IPC-INV-003) | Only the task that received a call can answer it | **Held** | The kernel keeps the pending answer with the receiver, not with a number the sender can write |
| CALL-003 (IPC-INV-003) | A call is answered once | **Held** | Answering removes the pending answer; `NEG:IPC:LATE_REPLY_REJECTED` |
| CALL-004 | When the caller ends, its call is cancelled | **Held** | `cancel_removes_a_blocked_senders_message_and_leaves_other_tasks_alone`; `NEG:TASK:BLOCKED_TASK_KILLED` |
| CALL-005 | When the receiver ends, its caller is woken with an error | **Not held** | Only when the receiver is *destroyed*. When it faults or exits, the caller waits for ever (row 55) |
| CALL-006 | A call that was received is never forgotten: taking another call does not lose the one that is still unanswered | **Not held** | The founding design kept a table of open calls. The kernel keeps one pending answer for each task, and the next call replaces it without a word. The first caller then waits for ever (row 55) |

## Delivery

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| SCHED-IPC-001 | A task that waits for a message is not in the ready queue | **Unchecked** | As TASK-004 |
| SCHED-IPC-002 | When a message is delivered, its receiver can run again | **Held** | Every boot depends on it |
| SCHED-IPC-003 | When an answer is delivered, its caller can run again | **Held** | Every boot depends on it |
| SCHED-IPC-004, SCHED-IPC-005 (IPC-INV-004) | A task that has faulted or exited receives no message | **Held** | A task that waits cannot fault or exit, and destroying one clears its place in every queue |
| IPC-INV-005 | A bad address from a task never damages kernel memory | **Held** | `kernel_address_rejected`, `range_crosses_kernel_rejected`; `NEG:USER_COPY:KERNEL_ADDR_REJECTED` |
| IPC-INV-006 | Only the service that an endpoint belongs to can receive from it (RFC-0.26-004) | **Partly held** | True for every endpoint but two. `sample-service` could also receive what is sent to the semantic stream, though it never does (row 58, **E-202**). `neg-test` receives from `sample-service`'s, as a test |
