# Design Rules: Storage and Upgrade

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

How it works is explained in [Storage](../external-design/storage.md) and [Boot & Upgrade](../external-design/boot-upgrade.md).

## The block device

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| BLK-001 | A request stays inside the device | **Partly held** | A write reaches only the sectors that `WRITE_POLICY` gives the caller. A read is passed on, and the device refuses it |
| BLK-002 | A write to a read-only device is refused | **Not held** | The driver does not ask whether the device is read-only. The device refuses |
| BLK-003 | When a device cannot flush, that is stated | **Not held** | The driver asks for no feature and reads none. It has no flush (row 60) |
| BLK-004 | The buffer of a request is DMA memory held by a capability | **Held** | `storaged` gets it by `DmaAlloc`, on its own capability |
| BLK-005 | When a driver crashes, a waiting request fails or times out | **Partly held** | A device that does not answer is given up on. When `storaged` itself crashes, its caller waits for ever (row 55) |
| BLK-006 | A caller that needs durability can ask for a flush | **Not held** | As BLK-003 |
| BLK-007 | *Done* means that the write that was asked for was done. A read hands out only what was just read (RFC-0.42-003, RFC-0.54-001) | **Held** | `a_commit_without_a_begin_is_refused_even_after_a_good_write`, `no_chunk_is_handed_out_that_was_not_just_read` |
| BLK-008 | `storaged` decides which sectors a service may write, by the image that the kernel names. What is not listed is refused (RFC-0.55-003) | **Held** | `an_unlisted_image_writes_nothing`, `bootctl_may_write_lba_1_and_33_and_no_other` |
| BLK-009 | Two senders cannot mix their transfers (RFC-0.55-003) | **Held** | `a_sender_cannot_continue_or_commit_a_transfer_that_is_not_its_own` |

## The state store

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| STORE-001 | The numbers of the records rise | **Held** | `records_out_of_sequence_are_refused` |
| STORE-002 | A committed record is never changed. The store only grows | **Held** | The one record is written when an empty disk is formatted. A disk that holds anything is never formatted: `no_other_verdict_permits_formatting`. Nothing adds a second record (row 37) |
| STORE-003 (STORE-INV-001) | The state after a restart is the last valid checkpoint and the valid records after it | **Held** | `the_valid_prefix_is_the_recovered_state_and_says_where_it_ends`. No checkpoint is ever written |
| STORE-004 (STORE-INV-002) | Nothing after a damaged or partial record is used | **Held** | `a_corrupt_record_is_named_and_its_remainder_is_kept_not_used`; `NEG:STORE:CORRUPT_RECORD_REJECTED` |
| STORE-005 (STORE-INV-003) | A record is reported as stored only after a flush | **Not held** | There is no flush (row 60) |
| STORE-006 | A checkpoint makes recovery faster. It does not replace the records | **Not built** | There are no checkpoints |
| STORE-007 | Lost and damaged records are never hidden | **Held** | `every_rejection_in_the_report_says_what_and_where` |
| STORE-008 | A disk that holds something that the node cannot read is never formatted. The boot says so and stops (RFC-0.54-001) | **Held** | `blank_mirrors_over_a_log_that_holds_anything_may_not_be_formatted`, `a_refused_read_is_never_taken_for_emptiness`; the `store-refused` test tier |
| STORE-009 | Nothing that a running node can be sent makes it format its store, and no tool on the host writes to a node's store: there is no right, flag, argument, message or build option for it. Only a decision that replaces ADR-0.55-001 can change that | **Held** | `the_format_permit_is_made_in_one_place` |
| STORE-M8-001 | A stored measurement is never changed | **Not built** | The chain is in memory (row 14) |
| STORE-M8-002 | A stored attestation record is never changed | **Not built** | None is stored |
| STORE-M8-003 | The record of a failed freshness check is never removed | **Not built** | No node checks freshness |
| STORE-M8-004 | The record of a recovery action names the boot-control change it made | **Not built** | There is no recovery action |

## Boot control

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| BOOTCTL-001 | A candidate that was not confirmed never counts as the last confirmed slot | **Held** | `a_slot_cannot_be_confirmed_before_it_was_booted` |
| BOOTCTL-002 | A candidate with no tries left is not started | **Held** | `running_out_of_tries_rolls_back` |
| BOOTCTL-003 | The last confirmed slot can always be started | **Held** | `the_last_confirmed_slot_is_never_marked_failed`, `staging_over_the_only_fallback_is_refused` |
| BOOTCTL-004 | Which of the two copies counts is decided by checksum and generation | **Held** | Proved: `the_decision_is_total` and the five below |
| BOOTCTL-005 (BOOTCTL-M7-005) | A change leaves a record: in the store, in the audit trail and as an event | **Partly held** | The change is in the block itself, and on the console. There is no audit record (AUD-M6-002) and no event |
| BOOTCTL-M7-001 | A new system is not a candidate until it was verified | **Not built** | Nothing writes a new system (row 42) |
| BOOTCTL-M7-002 (UPG-M7-006, UPG-INV-M7-003) | A candidate is confirmed only by a passed health check | **Held** | As HEALTH-001 |
| BOOTCTL-M7-003 | A slot that failed verification is never confirmed | **Not built** | Nothing verifies a slot |
| BOOTCTL-M7-004 (UPG-INV-M7-004) | When the tries are used up, or the health check fails, the last confirmed slot is chosen | **Held** | `running_out_of_tries_rolls_back`, `a_failed_candidate_rolls_back_and_is_marked_unbootable` |
| BCB-VERUS-001 | A valid copy wins over an invalid one | **Held** | Proved: `a_lone_block_is_used` |
| BCB-VERUS-002 | Of two valid copies, the higher generation wins | **Held** | Proved: `higher_generation_a_wins`, `higher_generation_b_wins` |
| BCB-VERUS-003 | Two valid copies of one generation are decided the same way every time | **Held** | Proved: `a_wins_a_tie` |
| BCB-VERUS-004 | *No valid copy* is the answer only when both are invalid | **Held** | Proved: `create_only_when_both_damaged` |
| BCB-VERUS-005 | The choice depends on nothing but the two copies | **Held** | Proved: `the_decision_is_total` |
| BOOTCTL-006 | Boot control is kept apart from the state store (design of M6) | **Held** | It has sectors of its own, and `WRITE_POLICY` names them apart |
| BOOTCTL-007 | The copy that is being written is never the one that the node would need if the write were interrupted (RFC-0.57-005) | **Held** | `no_sequence_of_six_interrupted_write_backs_loses_the_copy_or_goes_back_a_generation` |
| BOOTCTL-008 | Nothing is written over a copy that could not be read, or that another version wrote (RFC-0.55-001, RFC-0.57-005) | **Held** | `nothing_is_written_over_what_was_not_understood_or_not_read` |
| BOOTCTL-009 | A health verdict is always answered. One that cannot be kept is refused, and not forgotten (RFC-0.55-003) | **Held** | `a_verdict_beyond_what_it_can_hold_is_refused_not_dropped` |
| BOOTCTL-010 | The machine restarts for a rollback only when the rollback is on the disk (RFC-0.57-005) | **Held** | `a_rollback_that_cannot_be_recorded_does_not_reset_the_machine` |
| BOOTCTL-011 | `bootctl` decides with the block that is on the disk, or with none (RFC-0.55-001) | **Held** | `bootctl_decides_with_the_block_on_the_disk_or_with_none` |
| BOOTCTL-012 | Every write raises the generation. When it cannot rise any more, nothing is written (RFC-0.55-003) | **Held** | `every_write_back_raises_the_generation_and_never_leaves_it_equal`, `an_exhausted_generation_writes_nothing` |
| BOOTCTL-013 | A slot into which nothing was ever written is *empty*, and is never started (RFC 002) | **Held** | `boot_control_block_initial_slot_b_is_empty`, `an_empty_slot_cannot_be_booted` |
| BOOTCTL-014 | Of the services, only `bootctl` can restart the machine. `init` cannot, so what starts the services does not also decide to go back (RFC 057) | **Unchecked** | The table in `task/spawn.rs` gives the right to `bootctl` and to the test program. No check counts who holds it |
| POL-M6-002 | `storaged` never changes boot control on its own | **Held** | It writes what a caller sends, where `WRITE_POLICY` lets that caller write |
| POL-M6-003 | `upgraded` changes boot control only through `bootctl` | **Held** | `WRITE_POLICY` does not name it |
| POL-M6-004 | `bootctl` cannot write the whole device | **Held** | `WRITE_POLICY` gives it two sectors |

## Installing a system

Nothing on a node installs a system (row 42), so most of these are **Not built**. The rules that the boot-control code already refuses to break
are marked.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| UPG-001 (UPG-INV-001, UPG-INV-M7-001) | The running slot is never written | **Held** | `staging_into_the_running_slot_is_refused`; `NEG:UPGRADE:ACTIVE_SLOT_WRITE_REJECTED` |
| UPG-002 (UPG-M7-004) | Only the slot that is not running can be written | **Held** | As UPG-001 |
| UPG-003 | A bundle that does not fit this system is refused | **Not built** | |
| UPG-004 (UPG-INV-002, UPG-INV-M7-002) | A slot becomes the candidate only after it was written and verified | **Not built** | |
| UPG-005 | An upgrade holds an exclusive lease | **Not built** | |
| UPG-006 | An upgrade that failed or was stopped sets no candidate | **Not built** | |
| UPG-007 | Every step of an upgrade is stored | **Not built** | |
| UPG-M7-001 | An unsigned release is not written | **Not built** | The rule is tested in a test service: `NEG:UPGRADE:UNSIGNED_RELEASE_REJECTED` |
| UPG-M7-002 | A release with an invalid policy is not written | **Not built** | |
| UPG-M7-003 | A release with an invalid system-image manifest is not written | **Not built** | |
| UPG-M7-005 (SNAP-006) | A snapshot is made before anything is written | **Not built** | |
| UPG-M7-007 | A candidate that failed leaves a rollback event | **Not built** | `bootctl` prints a line on the console |
