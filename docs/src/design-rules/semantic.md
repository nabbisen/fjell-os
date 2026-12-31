# Design Rules: Semantic Streams

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

How it works is explained in [Semantic Streams & ABDD](../external-design/abdd-semantic.md). **No action that a person chooses is carried out
today** (row 8), so a rule about actions that is not held harms nobody yet. **Each of them must hold before a node accepts an answer from a person.**

## Nodes

A node says what is true, what happened, or what can be done. It never says how to show it.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| INTENT-001 | A confirmation or a request for action has at least one action | **Held** | `invalid_empty_action_list` |
| INTENT-002 | A critical action says at least one consequence | **Not held** | `validate_intent` does not look |
| INTENT-003 | An action that cannot be undone requires a confirmation | **Not held** | As above |
| INTENT-004 | An action that needs a capability names the resource and the rights | **Not held** | As above |
| INTENT-005 (SEM-INV-001) | A node holds no pixel, position, size, colour, font, style, layout or picture | **Held** | No node type has a field for one. A new field changes the frozen schema (`crates/fjell-schema/tests/frozen.rs`) |
| STATE-001 | A state has a status | **Held** | `status` is a field of the type, and not optional |
| STATE-002 | No two facts of a state have the same name | **Not held** | `validate_state` does not look |
| STATE-003 | A state that says *failed* says why | **Held** | `state_failed_requires_summary` |
| STATE-004 | A power state that was not measured says *unknown* | **Not built** | No power state is published (row 48) |
| EVENT-001 | An event that says an action was refused gives the reason | **Not built** | No such event is published: a refusal goes back to the caller |
| EVENT-002 (AUD-SEM-INV-001) | An event that says a capability was refused names its audit record, if there is one | **Not built** | No such event is published, and most refusals have no record (row 11) |
| EVENT-003 | An event for a failure or a timeout has at least normal severity | **Not held** | Nothing looks. The events that `init` publishes obey it |

## The stream

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| SEM-001 | Publishing needs a capability to publish | **Partly held** | The stream looks up the sender that the kernel names in its own table of publishers (`init`, and `sample-service` as a demonstration that goes with the test programs, row 62), and refuses everybody else with `PUBLISH_ERR`, saying so once for each program. `semantic-liar` has a presentation try: `NEG:SEMANTIC:PUBLISH_BY_UNLISTED_REFUSED:PASS`, printed by the stream, and the tier fails without the table (**E-202**). **It is the stream's table and not a capability:** every presentation still holds the one capability that asks the stream anything, and the kernel does not know who may publish |
| SEM-002 | Receiving needs a capability to receive | **Held** | Asking needs the right to call the stream (CAP-004). The stream then answers only the images in its table |
| SEM-003 | Asking for an action needs a capability for it | **Held** | As SEM-002; `NEG` tier `semantic-liar` |
| SEM-004 (SEM-INV-002) | A node that is not valid is not delivered | **Held** | `an_arbitrary_byte_pattern_is_refused`, `trailing_bytes_are_refused` |
| SEM-005 (EXPORT-INV-002) | When nodes were dropped, a node says how many | **Not held** | A line on the console says it. A person who reads only a presentation is not told |
| SEM-006 (PROXY-INV-003) | Showing a node gives no authority over what it is about | **Held** | The rights of a presentation stand in the table `PRESENTATIONS`, and nothing it receives adds one. The `semantic-liar` test tier |
| SEM-007 | An action is passed on only after its needed capability is checked | **Held** | `dispatch_action_checked` |
| SEM-008 | The stream carries out no work of the services it serves | **Unchecked** | It has no code for any |
| SEM-009 | A receiver can ask for a part of the stream: by the kind of node, or by severity (design of M5) | **Not built** | `StreamFilter` is defined, and nothing uses it. Every presentation gets everything |
| CHUNK-001 (M5-CHUNK-001) | The parts of a long message are numbered from zero without a gap | **Replaced** | A part has no number. The message declares its length, and a call delivers each part in order (RFC-0.32-002) |
| CHUNK-002 (M5-CHUNK-002) | The receiver notices a missing part | **Held** | `fewer_bytes_than_declared_is_refused`, `begin_then_commit_with_no_chunks_is_refused` |
| CHUNK-003 (M5-CHUNK-003) | A long message is bound to a lease | **Held** | Each part travels under a capability that has a lease (`bootstrap-leases`: every boot grant is bound). Each publisher has a buffer of its own, so that two senders at once do not break each other's messages: `two_publishers_that_send_their_parts_in_turn_both_arrive_whole`, and the control that one buffer for both does break them |

## What a node must publish

The designs of M5 to M8 say which service reports what. **Today only `init` publishes, and only during the boot** (row 44), so whatever happens later is on the
console and not in the stream.

| Rule | What must be published | By | Today | What is there |
|---|---|---|---|---|
| SEM-010 | The services: the graph, the state of each one, and each start, ready, failure and restart | `service-manager` | **Not built** | |
| SEM-011 | The configuration: which one is active, and each one accepted or refused | `configd` | **Not built** | `configd` reads none (row 48) |
| SEM-012 | The audit trail: its last number, and how many records were lost | `auditd` | **Not built** | On the console only |
| SEM-013 | Capabilities and leases: a summary, and each permission given, refused or revoked | `cap-broker` | **Not built** | |
| SEM-014 | The devices, the state store, the boot slots, an upgrade, the power readings | The service of each | **Partly held** | *Boot status* names the slot in use, its health and the state of the store. Nothing about the rest |
| SEM-015 | What was verified: the release, the system image, the policy. The last snapshot. A rollback | `verifyd`, `rootfsd`, `snapshotd`, `bootctl` | **Partly held** | *Boot status* says that nothing was verified |
| SEM-016 | Measurement, attestation, freshness, provenance, recovery | `measuredd`, `attestd`, `verifyd`, `recoveryd` | **Partly held** | *Measurement status* and *Attestation status*, once in a boot. Not the other three |
| SEM-017 | After a failure, what a person can do about it: look at the snapshots, export the diagnostics, choose a rollback | `recoveryd` | **Not built** | |

## Actions

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| ACTION-001 (SEM-INV-005) | A chosen action exists in the node it was chosen from | **Partly held** | It must exist in the *last* intent that was published. The request does not say which node it answers |
| ACTION-002 | An action of an expired node is refused | **Not held** | The expiry is carried and never read |
| ACTION-003 | An action that needs a capability is not passed on without a check of it | **Held** | As SEM-007 |
| ACTION-004 (SEM-INV-003) | A critical action, or one that cannot be undone, is not passed on without a confirmation | **Not held** | The need for a confirmation is carried and never checked |
| ACTION-005 (SEM-INV-004, POLICY-M5-002) | Being allowed to receive is not being allowed to act | **Held** | `dispatch_rights` of the braille presentation is zero |
| ACTION-006 (AUD-SEM-INV-002) | The result of an action can be tied to an event and to an audit record | **Not built** | No action is carried out, and no event is published for one |

## Presentations

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| PROXY-001 (PROXY-INV-001) | A presentation does not change a node | **Unchecked** | It receives its own copy, and the stream encodes the copy of each presentation itself. It *can* publish a node of its own (SEM-001) |
| PROXY-002 | A presentation cannot act because it can show | **Held** | As SEM-006 |
| PROXY-003 | A presentation does not send a critical action without a confirmation | **Not built** | No person can choose an action (row 8) |
| PROXY-004 (PROXY-INV-002) | A presentation that fails stops neither the stream nor any service | **Partly held** | It holds for one that is missing, crashes, or is slow to ask: `one_absent_presentation_costs_another_nothing`; the `semantic-crash` and `semantic-absent` tiers. One that asks, and then does not wait for its wake-up, stops the stream (row 68, **E-217**) |
| PROXY-005 | Showing a node as text needs no layout information | **Held** | As INTENT-005 |
| PROXY-006 | A flood of messages cannot hide a critical one, and one sender cannot use up what a person can take in (ADR-v0.5-005) | **Not held** | Each presentation has a queue of 8 KiB, and a message that does not fit is dropped, whatever its severity. The limit and the pinning of critical messages are written, in `proxy-text`, and nothing calls them (row 67, **E-210**) |
| PROXY-007 | Every presentation gets the same message and reads it with the same code. A new presentation changes nothing in the stream (RFC-0.34-001) | **Held** | The `semantic-braille` test tier shows one message in two presentations |

## Who may do what

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| POLICY-M5-001 | Publishing and receiving are two different rights | **Partly held** | They are two different acts for the stream: a publish is taken only from its table of publishers, and a presentation asks and is answered (`NEXT`). They are **not two rights**: one `CALL` capability to the stream does both, and the stream is what tells them apart |
| POLICY-M5-003 | A presentation has no broad control over services | **Unchecked** | It holds its own endpoint and a call to the stream. The text presentation also holds one demonstration right |
| POLICY-M5-004 | The service that carries out an action, or the broker, checks it again | **Not built** | No action is carried out |
| POLICY-M5-005 (EXPORT-INV-003) | Exporting state is a capability to read, and to do nothing else | **Not built** | There is no export (row 51) |
| POL-M6-005 | A presentation has no capability to commit an upgrade | **Unchecked** | Nobody has one |
| POL-M7-001 | A presentation cannot stage a release, confirm a system or choose a rollback | **Held** | It holds no capability to `bootctl` or `upgraded` |

## Export

There is no export of state (row 51).

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| EXPORT-INV-001 | The plain-text export and the JSON Lines export are made from the same state | **Not built** | |
