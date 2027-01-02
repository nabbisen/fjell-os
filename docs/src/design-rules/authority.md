# Design Rules: Authority and Messages

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

How it works is explained in [Capability & Lease](../external-design/capability-lease.md) and [IPC](../external-design/ipc.md). How authority
is given, named and ended was decided in [ADR-0.57-001](../adr/ADR-0.57-001-how-authority-is-given-named-and-ended.md).

## Capabilities

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CAP-001 (CAP-INV-001, CAP-INV-002) | A capability is an object inside the kernel. Only the kernel makes one, and a task can never reach it directly | **Unchecked** | A task holds a number, a `CapHandle`, and no more. That it cannot reach the kernel's memory is MM-VM-001 |
| CAP-002 | A handle may be guessed, but a stale one is refused by its generation | **Held** | `require_cap_stale_generation_rejected`; `NEG:CAP:STALE_HANDLE_GENERATION_MISMATCH`. The number has 16 bits, and starts again after a slot was used 65,536 times (accepted by RFC 032). A program can only confuse itself with that: the table is its own |
| CAP-003 | A capability that is not active cannot be used | **Held** | `require_cap_empty_slot_rejected` |
| CAP-004 (CAP-INV-003) | A check looks at the kind **and** the rights | **Held** | `the_first_failure_in_the_normative_order_is_the_answer_for_every_combination` |
| CAP-005 (CAP-INV-004) | Deriving a capability never adds a right | **Held** | `cap_mint_rights_amplification_rejected`; proved for the rights calculation |
| CAP-006 (CAP-INV-004) | Giving a capability to another task never adds a right | **Held** | `rights_the_source_does_not_hold_are_refused_even_inside_the_envelope` |
| CAP-007 (CAP-INV-005) | A revoked capability can still be looked up, and fails every check | **Held** | `require_cap_revoked_lease_rejected`; `NEG:CAP:LEASE_REVOKED` |
| CAP-008 (IPC-INV-001) | Every message to or from an endpoint is preceded by a capability check | **Held** | `NEG:CAP:RECV_REFUSES_NON_ENDPOINT`. A reply is authorised by the call it answers (CALL-002) |
| CAP-009 | The kernel never skips a check for convenience | **Held** | The `authority-funnel` check fails on a system call that takes a capability and does not go through `require_cap` |
| CAP-010 | Authority reaches another task in two ways only: what the task is created with, and what the broker installs while that task waits for its answer. A message carries none (ADR-0.57-001) | **Held** | `every_source_kind_but_endpoint_is_permission_denied`, `no_pending_reply_edge_is_bad_state`; `NEG:IPC:TAG_CLAIMING_A_CAP_REFUSED:SEND` |
| CAP-011 | The clock is read only with a capability, because a clock can show what other tasks are doing. Its unit is part of the interface (RFC-0.42-002) | **Held** | `NEG:CLOCK:READ_WITHOUT_RIGHT_REJECTED` |
| CAP-012 | **Authority ends when its holder drops it or ends, and when its lease is revoked.** There is no third way: the kernel does not follow what was derived from a capability (design of M4; RFC-v0.7.4-003) | **Held** | There is no call that follows a derivation, and no link from a capability to its source: the call cap_revoke, the right REVOKE and the field parent are removed (**E-214**). `dropping_the_source_ends_the_source_and_nothing_derived_from_it`, `a_derived_capability_and_a_copy_hang_on_the_lease_of_their_source`; the number 13 stays free (`cap_revoke_13_stays_retired`, `NEG:CAP:REVOKE_NUMBER_RETIRED`), and the manifest refuses the right (`lint_rejects_the_right_revoke`) |
| CAP-013 | Every call checks the same things in the same order: the slot, its generation, that it still holds something, the kind, the rights, the scope, the lease. The answer names the first that failed. So whoever has no right to an object is not told that its lease was revoked (RFC 031) | **Held** | `the_first_failure_in_the_normative_order_is_the_answer_for_every_combination`, `no_right_and_a_revoked_lease_is_missing_right_through_both_entries` |
| CAP-014 | A program names the capability that it uses. The kernel never looks for one that would do, because it could find a broader one than the program meant (RFC 048, RFC 054) | **Held** | `require_cap` takes the handle, and the `authority-funnel` check fails on a call that goes past it |
| CAP-015 | The kernel decides by the capability, and never by which program asks (RFC 004, RFC 057) | **Unchecked** | No system call looks at who made it. What a program is given at its creation does depend on its image, and that table can be read |
| CAP-016 | To copy a capability, to narrow it, and to look at it each need a right of their own. To drop it needs none (RFC 032, RFC 049) | **Held** | `NEG:CAP:COPY_WITHOUT_RIGHT_REJECTED`, `NEG:CAP:MINT_WITHOUT_RIGHT_REJECTED`, `NEG:CAP:INSPECT_WITHOUT_RIGHT_REJECTED` |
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
| CS-003 | Dropping never gives authority | **Held** | It only empties a slot: `cap_drop_slot_reusable_after_drop` |
| CS-004 | A revoked capability can be dropped | **Held** | `cap_drop_allows_dropping_revoked_lease_cap`; `NEG:CAP:DROP_ON_REVOKED` |
| CS-005 | Safety never depends on a task dropping something | **Held** | Revocation works through the lease (LEASE-002) |
| CS-006 | A slot is used again only under a new generation | **Held** | `cap_drop_slot_reusable_after_drop` |

## Leases

RFC 033 gave the numbers LEASE-001 to LEASE-006 a second meaning, and the code and later RFCs use that one. So those numbers have RFC 033's
meaning here. Three rules of the founding design had no place in it. They have the numbers LEASE-007 to LEASE-009.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| LEASE-001 (LEASE-INV-001; founding LEASE-002) | Revoking a lease is one step: its epoch moves on. The work does not grow with the number of capabilities | **Held** | `revoke_increments_epoch`. Waking the blocked tasks then looks through every message queue, which is bounded by the table sizes. RFC 034 asked for a list per lease |
| LEASE-002 (LEASE-INV-002; founding LEASE-001) | Every capability bound to a revoked lease fails | **Held** | `old_binding_rejected_after_revoke`; proved |
| LEASE-003 | The kernel does not follow a grant from task to task to revoke it | **Held** | Revoking a lease ends that lease only: `lease_revoke` is a function of the epoch of one lease, and `revoke_advances_epoch_monotonic` tests it |
| LEASE-004 | A tree of grants that ends with its root belongs to the broker | **Not built** | The broker revokes one grant at a time |
| LEASE-005 | A task can drop a capability whose lease is revoked | **Held** | As CS-004 |
| LEASE-006 | A capability with another epoch than its lease is always refused | **Held** | `check_active_rejects_old_epoch`; proved |
| LEASE-007 (LEASE-INV-003; founding LEASE-003) | A lease id with an old generation is invalid | **Held** | `stale_lease_id_rejected`; `NEG:LEASE:STALE_BINDING_STAYS_REVOKED` |
| LEASE-008 (founding LEASE-004) | A capability without a lease exists only where the kernel starts a task, by a named exception | **Held** | The `bootstrap-leases` check. The exceptions are `init`, which starts everything else, and one capability each in `sample-service` and `neg-test` |
| LEASE-009 (founding LEASE-005) | Only the broker can create leases, in principle | **Partly held** | Of the programs that are not tests, only the broker holds the right. Two test programs hold it too (row 62) |
| LEASE-010 (founding LEASE-006) | Every revocation leaves an audit record | **Held** | `NEG:AUDIT:LEASE_REVOCATION_DECODES_AS_REVOKED` |
| LEASE-011 | Binding a capability to a lease needs the right to bind, and an active lease of the caller's own. It is done once, and never changed (RFC-0.38-002, RFC-0.42-001) | **Held** | `NEG:CAP:BIND_LEASE_WITHOUT_RIGHT_REJECTED`, `NEG:CAP:SECOND_BIND_REFUSED` |
| LEASE-012 | A lease is revoked by its owner and by nobody else. One right goes round that, `LEASE_REVOKE_ANY`, and only the test program may hold it (RFC-0.46-003) | **Held** | `NEG:LEASE:REVOKE_NOT_OWNER_REFUSED`; the `capability-topology` check counts who holds the right |
| LEASE-013 | No task can use up the lease table for the others (RFC-0.46-001) | **Held** | `the_quota_is_a_strict_bound`; `NEG:LEASE:QUOTA_DOES_NOT_STARVE_OTHERS` |
| LEASE-014 | Everything that a task is created with is bound to one lease. The task that started it owns the lease, and the lease ends when the new task does (RFC-0.48-001) | **Held** | `NEG:BOOTLEASE:OWNER_REVOKE_OK`, `NEG:BOOTLEASE:ENDS_WITH_SUBJECT_FAULT`. The exceptions are those of LEASE-008 |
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
| BROKER-009 | Each reason for refusing to install a capability has its own answer, and the refusal is recorded (RFC-0.45-002) | **Held** | The tests in `crates/fjell-cap/src/install.rs`; the kernel records `CapInstallRejected` |
| BROKER-010 | One requester has at most four grants at a time (RFC-0.46-001) | **Held** | `NEG:POLICY:ABANDON_LOOP_BOUNDED` |
| BROKER-011 | The broker revokes only what it granted itself, and only for the task that holds the grant or for `init` (RFC-0.45-002) | **Held** | `a_lease_the_broker_did_not_grant_is_never_revocable_by_anyone`; `NEG:POLICY:REVOKE_FOREIGN_LEASE_REFUSED` |
| BROKER-012 | The broker goes from its start to enforcing its rules once, and there is no way back (RFC 040) | **Held** | `NEG:POLICY:BOOTSTRAP_GUARD`: a second start is refused |
| BROKER-013 | Before that it gives nothing, and only `init` can end the start (RFC 040) | **Partly held** | One function, `admit`, decides from the state, the label and the sender the kernel names; three host tests try it (a request before the start is denied; only `init` ends the start; a second end is refused). **`main.rs` calling `admit` for every message is not tried**: a broker that skipped it would pass every test |

## Authority at start-up

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| BOOT-INV-001 | Only `init` receives the start-up set of capabilities. Every other service gets its authority through the broker | **Replaced** | The kernel gives each task its own set when it creates it, from a table, bound to a lease that can be revoked (ADR-0.57-001, RFC-0.48-001). The broker gives what is asked for later |
| BOOT-INV-002 | Start-up authority ends when the system is up | **Held** | `init` exits when the boot is complete, and its capabilities end with it |
| BOOT-INV-004 | A grant names each right that it gives. *All rights* is never granted (RFC-0.51-003) | **Held** | The `capability-topology` check, which also refuses a right that no kernel code looks at |
| BOOT-INV-005 | Every slot that a service names is one that the kernel fills when it creates the service (RFC-0.35-001) | **Held** | The `capability-topology` check, with two exceptions that are written down in it |
| BOOT-INV-006 | A service is given only what it uses (RFC-0.35-002) | **Held** | For each right of each grant, `capability-topology` looks for a call that needs it, through that slot, in the program or in a library it uses, and fails for one with none: it names the program, the slot and the right (`capability_use::judge`, with its host tests that put an over-grant back). The rights that stay without a call are named with their reason in `capability_use::KEPT` (the readiness slot that every service is given alike; what the broker hands out; the test programs' refused-by-design slots; the demonstration capability of `proxy-text`; the restart slot of `service-manager`), and a reason that is no longer needed fails. A call through a handle the check cannot work out justifies nothing |

## Calls and replies

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CALL-001 | A caller that waits for its answer is blocked | **Held** | Every test boot (`cargo xtask qemu-test`): no service would start without it |
| CALL-002 (IPC-INV-002, IPC-INV-003) | Only the task that received a call can answer it | **Held** | `CapTable::take_reply` looks in the entry of the task that answers, and in no other. A sender cannot write it |
| CALL-003 (IPC-INV-003) | A call is answered once | **Held** | Answering removes the pending answer; `NEG:IPC:LATE_REPLY_REJECTED` |
| CALL-004 | When the caller ends, its call is cancelled | **Held** | `cancel_removes_a_blocked_senders_message_and_leaves_other_tasks_alone`; `NEG:TASK:BLOCKED_TASK_KILLED` |
| CALL-005 | When the receiver ends, its caller is woken with an error | **Not held** | Only when the receiver is *destroyed*. When it faults or exits, the caller waits for ever (row 55) |
| CALL-006 | A call that was received is never forgotten: taking another call does not lose the one that is still unanswered | **Not held** | The founding design kept a table of open calls. The kernel keeps one pending answer for each task, and the next call replaces it without a word. The first caller then waits for ever (row 55) |
| CALL-007 | To the sender, receiving without waiting is the same as receiving with waiting (RFC-0.38-003) | **Held** | `NEG:IPC:TRY_RECV_CALL_REPLIED` |

## Delivery

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| SCHED-IPC-001 | A task that waits for a message is not in the ready queue | **Unchecked** | As TASK-004 |
| SCHED-IPC-002 | When a message is delivered, its receiver can run again | **Held** | `send_to_waiting_receiver`; every test boot |
| SCHED-IPC-003 | When an answer is delivered, its caller can run again | **Held** | Every test boot (`cargo xtask qemu-test`): no service would start without it |
| SCHED-IPC-004, SCHED-IPC-005 (IPC-INV-004) | A task that has faulted or exited receives no message | **Held** | A task that waits cannot fault or exit. Destroying one clears its place in every queue: `cancel_removes_a_blocked_receiver_and_mentions_says_so`, `NEG:TASK:BLOCKED_TASK_KILLED` |
| IPC-INV-005 | A bad address from a task never damages kernel memory | **Held** | `kernel_address_rejected`, `range_crosses_kernel_rejected`; `NEG:USER_COPY:KERNEL_ADDR_REJECTED` |
| IPC-INV-006 | Only the service that an endpoint belongs to can receive from it (RFC-0.26-004) | **Held** | `capability-topology` counts, for each endpoint, the programs that may receive on it (`capability_use::endpoint_receivers`: 24 endpoints; every grant of `RECV` on an endpoint, with the object worked out from a number, a constant, the table of each service's own endpoint in `crates/fjell-kernel/src/task/spawn.rs`, a loop's tuple or the `BROKERED_ENDPOINTS` table), and **fails on a second one, with no exceptions**; an object or rights it cannot work out fail too. Host tests put a second receiver back on five endpoints (`driver-uart`, `sample-service`, `neg-test`, `upgraded`, `fleetd`) and on the broker's table, and each fails naming both programs. A message cannot carry a capability (IPC-INV-009), so a program that is granted none cannot be given one. The two channels between two services are now a call and its answer: the caller holds `CALL`, the server holds `RECV` |
| IPC-INV-007 | A receiver decides by the sender that the kernel names, and never by something that the message says (RFC 055, RFC-0.34-004) | **Held** | `NEG:POLICY:IDENTITY_SPOOFING_REJECTED`, `only_init_is_believed`. The semantic stream looks at who publishes, as it does at who is a presentation and who asks for an action: the sender that the kernel names, against a table (`NEG:SEMANTIC:PUBLISH_BY_UNLISTED_REFUSED:PASS`, **E-202**) |
| IPC-INV-008 | A message arrives as it was sent, and a word that was not sent arrives as zero (RFC-0.57-008) | **Held** | `a_word_that_was_not_sent_arrives_as_zero`; `NEG:IPC:REPLY_COUNT_ZERO_CALLER_GETS_ZEROS` |
| IPC-INV-009 | A tag that claims what a message cannot carry is refused: a fifth word, a capability, a reserved bit (RFC-0.57-008) | **Held** | `a_tag_naming_more_than_four_words_is_refused`, `a_tag_claiming_a_capability_is_refused`, `a_tag_with_a_bit_above_31_is_refused` |
| IPC-INV-010 | An endpoint holds waiting tasks and never a message, so a sender waits until its message is taken (RFC-0.27-002) | **Held** | `send_to_waiting_receiver`, `recv_from_waiting_sender`. The need for a send that does not wait is recorded, and **E-217** has the clearest case. Nobody has decided it |
| IPC-INV-011 | No task receives on endpoint 0, which every service once shared (RFC-0.41-002) | **Held** | The `capability-topology` check |
