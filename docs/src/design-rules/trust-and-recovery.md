# Design Rules: Trust and Recovery

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

How it works is explained in [Security & Trust](../external-design/security-trust.md). **A node verifies nothing today** (rows 14, 42). The checks of
signatures, keys, freshness and rollback exist as code that is tested on the host and that no service runs. A rule that waits for a service to run
them is **Not built**.

## Verification

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| VERIFY-001 (VERIFY-INV-001) | Something unsigned never becomes the candidate | **Not built** | |
| VERIFY-002 (VERIFY-INV-003) | Something signed by an unknown key never becomes the candidate | **Not built** | |
| VERIFY-003 | Something signed by a revoked key never becomes the candidate | **Not built** | |
| VERIFY-004 (VERIFY-INV-002) | Something with an invalid signature never becomes the candidate | **Not built** | |
| VERIFY-005 | The result is reported even when the key is a development key | **Not built** | |
| VERIFY-006 | A failed verification leads to the fallback or to a rollback | **Not built** | |
| VERIFYD-001 | `verifyd` records each decision in the audit trail | **Not built** | |
| VERIFYD-002 | `verifyd` does not interpret a policy | **Held** | It reads none |
| VERIFYD-003 | `verifyd` does not decide the order in which services start | **Held** | `init` does |
| VERIFYD-004 | When `verifyd` fails, no candidate is confirmed | **Not built** | |
| VERIFYD-005 | Nothing that `verifyd` did not verify becomes the candidate | **Not built** | |
| POL-M7-002 | `upgraded` cannot go round the verification | **Not built** | |
| POL-M7-003 (POL-M8-004) | `verifyd` cannot write a slot | **Held** | `WRITE_POLICY` does not name it |

## Keys

These come from RFC v0.3-002 and RFC-v0.11-004. The keyring is a library with host tests. `verifyd` and `attestd` each put a development key into one when they start,
and nothing changes a key on a running node.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| KEY-001 | A key is used only for the purpose that it was installed for | **Held** | `keyring_purpose_isolation` |
| KEY-002 | The epoch of the keys for one purpose only rises. An equal epoch is refused, too | **Held** | `keyring_rejects_epoch_regression` |
| KEY-003 | A new key is installed only with the signature of a superior key for the same purpose | **Not held** | `Keyring::install` asks for no signature |
| KEY-004 | Each purpose has one first key, and it cannot be installed a second time | **Not held** | `Keyring::install` treats a first key like any other |
| KEY-005 | In release mode no development key is accepted | **Partly held** | `keyring_release_mode_rejects_dev_digest32`. No service enters release mode |
| KEY-006 | A revoked key is refused | **Not built** | There is a table of revoked keys, and nothing asks it |
| KEY-007 | A retired key is accepted for a limited time only | **Not built** | |
| KEY-008 | Only an active key with the right to revoke can revoke another | **Not built** | |
| KEY-009 | An older list of revoked keys never replaces a newer one | **Not built** | |
| KEY-010 | Installing, retiring and revoking a key is recorded | **Not built** | |

## Releases, the system image and policies

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| REL-001 | The manifest of a release is verified by its signature | **Not built** | |
| REL-002 | The digest of each part is the one in the manifest | **Not built** | |
| REL-003 | A release for another board is not written | **Not built** | |
| REL-004 (FRESH-003, FRESH-INV-003) | An older generation is refused, unless a policy allows it by name | **Not built** | `generation_rollback_rejected`, on the host |
| REL-005 | The system image and the policy are named by the manifest | **Not built** | |
| REL-006 | A candidate slot holds a complete release | **Not built** | |
| ROOTFS-001 (ROOTFS-INV-001, POL-M7-004) | `rootfsd` has no way to write | **Not built** | |
| ROOTFS-002 (ROOTFS-INV-003, VERIFY-INV-005) | Every object of the system image can be checked by its digest, and is refused when it differs | **Not built** | |
| ROOTFS-003 (ROOTFS-INV-002) | A service image is started only from a verified system image | **Not built** | The kernel measures the images it contains, and compares the result with nothing (row 14) |
| ROOTFS-004 | Changing state is never stored in the system image | **Held** | It is on the disk, in the state store |
| ROOTFS-005 | A failed check of the system image reaches `service-manager` | **Not built** | |
| POLICY-M7-001, POLICY-M7-002 (POL-M7-006) | A policy without a valid signature is not loaded | **Not built** | The policy is part of the broker's code |
| POLICY-M7-003 | A policy that does not fit its schema is not loaded | **Not built** | As above |
| POLICY-M7-004 | A policy denies what it does not name | **Held** | As BROKER-001 |
| POLICY-M7-005 (VERIFY-INV-004) | A snapshot names the policy that was loaded | **Not built** | |

## Snapshots

`snapshotd` does nothing yet (row 48), so these are **Not built**. The format and its digest exist and are tested on the host.

| Rule | What must be true |
|---|---|
| SNAP-001 (SNAP-INV-001) | The digest is computed from one defined form of the snapshot, so it is the same every time |
| SNAP-002 | A snapshot holds nothing that changes in the system image |
| SNAP-003, SNAP-004 (SNAP-INV-002) | A snapshot names the policy, the release, the system image, the running slot and the last confirmed slot |
| SNAP-005 (SNAP-INV-003) | A snapshot holds the last audit number and how many records were lost |
| SNAP-007 (SNAP-INV-004, POL-M7-005) | Exporting a snapshot changes nothing |
| SNAP-008 | A snapshot is a record of the node at one moment, and not a backup. It covers the boot, the release, the system image, the policy, the services, their capabilities, the devices, the store, the audit trail and the semantic stream (design of M7) |
| SNAP-009 | One is made at each boot; before and after a new system is written; before and after it is confirmed; at a failed health check; at a rollback; and when somebody asks (design of M7) |
| SYNC-EXT-001 | A snapshot for one node and one for several nodes have the same core fields |
| SYNC-EXT-002 | Anything added for several nodes is stated to be part of the digest |
| SYNC-EXT-003 | Milestone 7 resolves no conflicts. **Replaced** by RFC-v0.7-004, which defines how conflicts are resolved |

## Freshness and provenance

No node receives a bundle, so these are **Not built**. The freshness rules are tested on the host, in `crates/formats/fjell-recovery-format`.

| Rule | What must be true |
|---|---|
| FRESH-001 (FRESH-INV-001) | A bundle that has expired never becomes the candidate |
| FRESH-002 | A bundle that is not valid yet never becomes the candidate |
| FRESH-004 (FRESH-INV-002) | A bundle signed under an older key epoch is refused |
| FRESH-005 | A failed check is recorded: audit trail, measurement chain and semantic stream |
| FRESH-006 | A freshness check does not stand in for a signature |
| POL-M8-006 | No policy can let a stale bundle become the candidate |
| PROV-001 | Provenance does not stand in for the signature of the release |
| PROV-002 | When provenance is optional and fails, the candidate is not refused |
| PROV-003 | When provenance is required and fails, the candidate is refused |
| PROV-004 | The result is recorded: audit trail, measurement chain and semantic stream |

## Measurement

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| MEASURE-001 (MEASURE-INV-001) | The numbers of the measurements rise | **Held** | `event_chain_links_correctly` |
| MEASURE-002 (MEASURE-INV-002) | Each digest depends on the one before it, and so on the order of all of them | **Held** | `chain_digest_depends_on_previous` |
| MEASURE-003 (MEASURE-INV-003) | A measurement is added, and never changed or removed | **Held** | `measuredd` has no request that does either. The chain is in memory, and ends with the boot |
| MEASURE-004 (MEASURE-INV-004) | The results of verification, policy, health and snapshot are in the chain | **Not built** | The chain holds one event: the digest of the service images (row 14) |
| MEASURE-005 | When measurements were lost, the status says so | **Held** | `init` publishes the count that `measuredd` gives, as `measurement.dropped` |
| MEASURE-007 | The chain is an input of the attestation | **Held** | `attestd` asks `measuredd` for its head |
| POL-M8-002 | Nobody but the services named for it can add a measurement | **Held** | `the_services_that_must_be_refused_are`, `only_init_may_append_the_image_set` |

## Attestation

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| ATTEST-001 (ATTEST-INV-001) | A record holds the head of the measurement chain | **Held** | `an_unavailable_measurement_zeroes_the_whole_section` |
| ATTEST-002 (ATTEST-INV-002) | A record holds the digest of the snapshot | **Not built** | The record says that it is absent: `a_record_given_nothing_discloses_every_disclosed_field_as_absent` |
| ATTEST-003 (ATTEST-INV-003) | A record holds the digests of the release, the system image and the policy | **Not built** | As above |
| ATTEST-004 (ATTEST-INV-004) | A local record claims no trust from outside, and none rooted in hardware | **Held** | `the_local_record_asserts_nothing_it_did_not_read`. `attestd` says on every boot that its key is public |
| ATTEST-005 | A JSON, TOML or text form does not stand in for what was signed | **Held** | The signature covers the binary form only |
| ATTEST-006 | When the asker sends a nonce, the record holds it | **Not built** | No asker can send one |
| ATTEST-007 | Making a record leaves an audit record and an event | **Partly held** | `init` publishes a node for it. There is no audit record (AUD-M8-003) |
| POL-M8-003 | `attestd` cannot choose a rollback | **Held** | It holds no capability to `bootctl` |

## Recovery

`recoveryd` answers every request with an error (row 48).

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| REC-001 | A rollback is chosen only by someone with a capability for it | **Held** | `recoveryd_answers_every_operation_with_an_error_and_never_a_value` |
| REC-002 (POL-M8-001) | A presentation has no right to choose a rollback | **Held** | It holds no capability to `recoveryd` or `bootctl` |
| REC-003 (REC-INV-001) | A rollback that a person asks for needs a confirmation | **Not built** | `rollback_requires_confirmation`, on the host |
| REC-004 (REC-INV-002) | Recovery does not go round the policy | **Not built** | |
| REC-005 (POL-M8-005) | Exporting recovery diagnostics changes nothing | **Not built** | |
| REC-006 (REC-INV-003) | Choosing a rollback is recorded: audit trail, measurement chain and semantic stream | **Not built** | |
| REC-007 | Recovery is a service, and not a shell. It lists the snapshots, shows a slot and the last failure, chooses a rollback, and exports the diagnostics (design of M8) | **Not built** | The requests are defined in `fjell-service-api`, and each is answered with an error |
| REC-008 | In recovery only what diagnosis and rollback need is started: the store, boot control, verification, snapshots, measurement, the semantic stream and a presentation (design of M8) | **Not built** | There is no recovery mode |
