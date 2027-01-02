# Design Rules: Trust and Recovery

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

How it works is explained in [Security & Trust](../external-design/security-trust.md). **A node verifies nothing today** (rows 14, 42). The checks of
signatures, keys, freshness and rollback exist as code that is tested on the host and that no service runs. A rule that waits for a service to run
them is **Not built**.

## Verification

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| VERIFY-001 (VERIFY-INV-001, decision SEC-03 of 0.21.2) | Something unsigned never becomes the candidate, and never runs | **Not built** | |
| VERIFY-002 (VERIFY-INV-003) | Something signed by an unknown key never becomes the candidate | **Not built** | |
| VERIFY-003 | Something signed by a revoked key never becomes the candidate | **Not built** | |
| VERIFY-004 (VERIFY-INV-002) | Something with an invalid signature never becomes the candidate | **Not built** | |
| VERIFY-005 | The result is reported even when the key is a development key | **Not built** | |
| VERIFY-006 | A failed verification leads to the fallback or to a rollback | **Not built** | |
| VERIFYD-001 | `verifyd` records each decision in the audit trail | **Not built** | |
| VERIFYD-002 | `verifyd` does not interpret a policy | **Unchecked** | It reads none |
| VERIFYD-003 | `verifyd` does not decide the order in which services start | **Held** | `init` does |
| VERIFYD-004 | When `verifyd` fails, no candidate is confirmed | **Not built** | |
| VERIFYD-005 | Nothing that `verifyd` did not verify becomes the candidate | **Not built** | |
| POL-M7-002 | `upgraded` cannot go round the verification | **Not built** | |
| POL-M7-003 (POL-M8-004) | `verifyd` cannot write a slot | **Held** | `WRITE_POLICY` does not name it |

## Keys

These come from RFC v0.3-002 and RFC-v0.11-004, and KEY-011 to KEY-014, about the first key of a node, from RFC-v0.17-001. The keyring is a library with host tests. `attestd` puts a
development key into one when it starts, `verifyd` holds none (RFC-0.57-012 D8), and nothing changes a key on a running node.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| KEY-001 | A key is used only for the purpose that it was installed for | **Held** | `keyring_purpose_isolation` |
| KEY-002 | The epoch of the keys for one purpose only rises. An equal epoch is refused, too | **Held** | `keyring_rejects_epoch_regression` |
| KEY-003 | A new key is installed only with the signature of a superior key for the same purpose | **Not held** | `Keyring::install` asks for no signature |
| KEY-004 | Each purpose has one first key, and it cannot be installed a second time | **Not held** | `Keyring::install` treats a first key like any other |
| KEY-005 | In release mode no development key is accepted | **Partly held** | `keyring_release_mode_rejects_dev_digest32`. No service enters release mode |
| KEY-006 | A revoked key is refused, and never comes back. A new key with a new epoch takes its place | **Not built** | There is a table of revoked keys, and nothing asks it |
| KEY-007 | A retired key is accepted for a limited time only | **Not built** | |
| KEY-008 | Only an active key with the right to revoke can revoke another | **Not built** | The table of revoked keys takes a record without looking at its signature |
| KEY-009 | An older list of revoked keys never replaces a newer one | **Not built** | |
| KEY-010 | Installing, retiring and revoking a key is recorded | **Not built** | |
| KEY-011 | **How a node gets its first trusted key depends on where it will stand.** In development: it accepts the first one that it is given. In the field: a station in the factory gives it one, and keeps a list of which node has which. Where much depends on it: hardware holds it | **Not built** | Nothing gives a node a first key. The command for a development key (`provision-dev`) and the step of the build that embedded it were removed (RFC-0.57-012 D8, **E-212**): the build looked in a folder that had not existed since 0.21.0, and a corrected path would have put the key into `crates/fjell-kernel/prebuilt/fjell-verifyd.bin`, a tracked file. They come back with the check that uses a key, and a test that the one reaches the other |
| KEY-012 | **No node accepts a first key silently.** Somebody has to ask for it by name | **Partly held** | No node is given a first key at all today, so none accepts one silently. A line of a boot that offers one (`provision-dev`, `unprovisioned dev trust anchor`) fails every tier (`FORBIDDEN_EVERYWHERE`). **Nothing would notice a new command that puts a key into a node:** the rule has nothing to hold until the check that uses a key is built |
| KEY-013 | A node without a first key says so, and trusts nobody | **Partly held** | `verifyd` says *holds no trusted key; verifies nothing; every request is refused* at every start (the `svc` tier requires the line), and holds no keyring, no provider and no key. Every request is answered `REFUSED`, and no test asks it one |
| KEY-014 | A node has one first key, and can prove which. Giving it, and failing to, leaves a record | **Not built** | |
| KEY-015 | No secret key stands in the repository, or in an archive of a release, in plain text (decision SEC-06 of 0.21.2) | **Partly held** | The archive is what git names in the commit (REL-008), so a key that only lies in the folder, ignored or not, cannot get into it (**E-215**). **Nothing looks at what is committed** for a key in plain text. The keys that do stand in the source are for development, and public on purpose (CRYPTO-003) |
| KEY-016 | A key that signs is encrypted where it is stored. One that is not is made only when somebody asks for it by name, for a test (RFC-v0.11-003, RFC-v0.16-006) | **Partly held** | `cargo xtask key gen` encrypts unless it gets `--insecure-plaintext`: `encrypt_decrypt_round_trip`, `wrong_passphrase_fails`. It does not write over a key that is there (one `open` with `O_EXCL`, so no link or file can be slipped in), and makes the file mode `0600`; an unencrypted key signs **with a warning on every signature** (`crates/fjell-tools/tests/key_cli.rs`, which ran the old code and failed). **Still open:** `sign-bundle` signs with an unencrypted key when it is given one: it says so, and does not refuse |
| KEY-017 | A node that has not heard for too long which keys were revoked says so. Its policy then decides whether it still installs anything (RFC-v0.11-004) | **Not built** | |
| KEY-018 | The root key stays offline. It signs two things and nothing else: another first key, and the name of a new coordinator. A node gets its public half when it is set up, and no message can replace it (RFC-v0.13-003, RFC-v0.13-005) | **Not built** | |

## Cryptography

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CRYPTO-001 | Cryptography comes from reviewed libraries. What is written here instead is for development, says so, and does not build by accident (decision SEC-04 of 0.21.2, RFC-v0.7.3-002) | **Partly held** | Signatures and key files use reviewed libraries. `fjell-sxt-crypto` builds only when a feature is named, and no program uses it. **But the SHA-256 of the measurement chain and of the attestation record is written here** |
| CRYPTO-002 | A test value for cryptography is checked against an independent implementation when it is written, and the test says which one (RFC-v0.16-004) | **Partly held** | Those for Ed25519 and for the measurement of the service images say it. Those for AES-GCM, X25519 and HKDF name the standard only |
| CRYPTO-003 | Where a page, a record or a line rests on development cryptography, it says so. This ends when hardware signs on a node that runs on it, and at no version (ADR-0.57-002) | **Held** | `attestd` says on every boot that its key is public. No test boot may print one of the claims in `FORBIDDEN_EVERYWHERE` |
| CRYPTO-004 | A signature says what kind of thing it was made for, and with which algorithm. So it never counts for something else (RFC-v0.7-002, RFC-v0.7.2-002) | **Partly held** | The digest of each format begins with the name of its kind, such as `FJELL-ATTEST-V2`. The signature of a file covers the algorithm too: `the_domain_string_says_v2`, `a_wrong_length_magic_or_algorithm_is_refused`. **In the attestation record the algorithm stands beside the signature, and is not covered by it** |

## Releases, the system image and policies

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| REL-001 | The manifest of a release is verified by its signature | **Not built** | |
| REL-002 | The digest of each part is the one in the manifest | **Not built** | |
| REL-003 | A release for another board is not written | **Not built** | |
| REL-004 (FRESH-003, FRESH-INV-003) | An older generation is refused, unless a policy allows it by name | **Not built** | `generation_rollback_rejected`, on the host |
| REL-005 | The system image and the policy are named by the manifest | **Not built** | |
| REL-006 | A candidate slot holds a complete release | **Not built** | |
| REL-007 | A signature covers the file itself, by its SHA-256, and names the key that made it (RFC-0.57-010) | **Held** | On the host: `the_digest_is_sha256`, `a_digest_changed_to_match_a_changed_file_is_refused_by_the_signature` |
| REL-008 | The archive of a release holds what its tag names, and nothing else (RFC-v0.15-003) | **Held** | `package-release` lets git write the archive from the commit that is checked out (RFC-0.57-012 D11, **E-215**). Seven host tests in `crates/fjell-tools/src/package_release.rs`, on a repository of their own with a file that git ignores and one that it does not know: the archive has exactly the files of `git ls-tree -r --name-only HEAD`, with their content; a changed tracked file is refused and named; only the tag of its version makes the name a release's. Each rule fails a test when it is broken. **Not tried on this repository's own tag:** no archive was ever published |
| REL-009 | **A valid signature gives no authority.** A signed program gets what the policy of the node allows, whatever its manifest asks for (RFC-v0.9-004) | **Not built** | No node takes in a program |
| ROOTFS-001 (ROOTFS-INV-001, POL-M7-004) | `rootfsd` has no way to write | **Not built** | |
| ROOTFS-002 (ROOTFS-INV-003, VERIFY-INV-005) | Every object of the system image can be checked by its digest, and is refused when it differs | **Not built** | |
| ROOTFS-003 (ROOTFS-INV-002) | A service image is started only from a verified system image | **Not built** | The kernel measures the images it contains, and compares the result with nothing (row 14) |
| ROOTFS-004 | Changing state is never stored in the system image | **Unchecked** | It is on the disk, in the state store |
| ROOTFS-005 | A failed check of the system image reaches `service-manager` | **Not built** | |
| POLICY-M7-001, POLICY-M7-002 (POL-M7-006) | A policy without a valid signature is not loaded. A new one, while the node runs, comes in this way only, and never by the way of the start (RFC 040) | **Not built** | The policy is part of the broker's code |
| POLICY-M7-003 | A policy that does not fit its schema is not loaded | **Not built** | As above |
| POLICY-M7-004 | A policy denies what it does not name | **Held** | As BROKER-001 |
| POLICY-M7-005 (VERIFY-INV-004) | A snapshot names the policy that was loaded | **Not built** | |

### Not decided: when a node may run an older release again

The decisions do not agree. **They have to before step 4** of the [plan](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md), which says that a node can be updated and can go back.

| What was decided | Where |
|---|---|
| An older release is refused, unless a policy allows it by name | REL-004, founding design |
| There is no exception. Each confirmed release raises the lowest number that the node starts, *even if it was previously confirmed* | RFC-v0.3-003 |
| An older version of a single service is allowed when somebody asks for it by name. It leaves a record | RFC-v0.9-004 |
| A person, or a fleet, goes back to exactly such a release | REC-007, FLEET-005 |

Taken together, **a fault that shows itself only after the confirmation has no way back.** RFC-v0.3-003 also has a second number, in which the author of a release names the oldest one that may still be installed. If only that number closed the door, a node could go back until somebody says that an older release is dangerous.

## Snapshots

`snapshotd` does nothing yet (row 48). The format of a snapshot exists as a library.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| SNAP-001 (SNAP-INV-001) | The digest is computed from one defined form of the snapshot, so it is the same every time | **Not built** | The digest exists, and nothing on a node makes a snapshot. On the host: `snapshot_digest_deterministic` |
| SNAP-002 | A snapshot holds nothing that changes in the system image | **Not built** | |
| SNAP-003, SNAP-004 (SNAP-INV-002) | A snapshot names the policy, the release, the system image, the running slot and the last confirmed slot | **Not built** | |
| SNAP-005 (SNAP-INV-003) | A snapshot holds the last audit number and how many records were lost | **Not built** | |
| SNAP-007 (SNAP-INV-004, POL-M7-005) | Exporting a snapshot changes nothing | **Not built** | |
| SNAP-008 | A snapshot is a record of the node at one moment, and not a backup. It covers the boot, the release, the system image, the policy, the services, their capabilities, the devices, the store, the audit trail and the semantic stream (design of M7) | **Not built** | |
| SNAP-009 | One is made at each boot; before and after a new system is written; before and after it is confirmed; at a failed health check; at a rollback; and when somebody asks (design of M7) | **Not built** | |
| SNAP-010 | A snapshot holds no secret. A sealed key never leaves what holds it (RFC-v0.7-002) | **Not built** | |
| SYNC-EXT-001 | A snapshot for one node and one for several nodes have the same core fields | **Not built** | |
| SYNC-EXT-002 | Anything added for several nodes is stated to be part of the digest | **Not built** | |
| SYNC-EXT-003 | Milestone 7 resolves no conflicts | **Replaced** | By RFC-v0.7-004, which says how conflicts are resolved |
| SYNC-EXT-004 | What this node has confirmed about itself is never overwritten by what another one says. The record is marked as contested, and a person decides. A record with that mark is taken from nobody (RFC-v0.7-004, RFC-v0.7.2-002) | **Not built** | |

## Freshness and provenance

No node receives a bundle. The rules on freshness exist as a library, `crates/formats/fjell-recovery-format`.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| FRESH-001 (FRESH-INV-001) | A bundle that has expired never becomes the candidate | **Not built** | On the host: `expired_rejected` |
| FRESH-002 | A bundle that is not valid yet never becomes the candidate | **Not built** | On the host: `not_yet_valid_rejected` |
| FRESH-004 (FRESH-INV-002) | A bundle signed under an older key epoch is refused | **Not built** | On the host: `key_epoch_rollback_rejected` |
| FRESH-005 | A failed check is recorded: audit trail, measurement chain and semantic stream | **Not built** | |
| FRESH-006 | A freshness check does not stand in for a signature | **Not built** | |
| POL-M8-006 | No policy can let a stale bundle become the candidate | **Not built** | |
| PROV-001 | Provenance does not stand in for the signature of the release | **Not built** | |
| PROV-002 | When provenance is optional and fails, the candidate is not refused | **Not built** | |
| PROV-003 | When provenance is required and fails, the candidate is refused | **Not built** | |
| PROV-004 | The result is recorded: audit trail, measurement chain and semantic stream | **Not built** | |

## Measurement

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| MEASURE-001 (MEASURE-INV-001) | The numbers of the measurements rise | **Held** | `event_chain_links_correctly` |
| MEASURE-002 (MEASURE-INV-002) | Each digest depends on the one before it, and so on the order of all of them | **Held** | `chain_digest_depends_on_previous` |
| MEASURE-003 (MEASURE-INV-003) | A measurement is added, and never changed or removed | **Held** | `measuredd` has no request that does either. The chain is in memory, and ends with the boot |
| MEASURE-004 (MEASURE-INV-004) | The results of verification, policy, health and snapshot are in the chain | **Not built** | The chain holds one event: the digest of the service images (row 14) |
| MEASURE-005 | When measurements were lost, the status says so | **Not held** | `measuredd` keeps the last 64, and the count of lost ones that it gives is always zero. The chain holds one event today, so nothing is lost yet |
| MEASURE-007 | The chain is an input of the attestation | **Held** | `attestd` asks `measuredd` for its head |
| MEASURE-008 | Who made a measurement is what the kernel says, and never what the message says (RFC-0.39-001) | **Held** | `every_non_zero_source_byte_is_refused_not_ignored`, `no_service_can_record_as_the_kernel` |
| MEASURE-009 | The chain says how many of its entries hold a digest that the kernel computed (RFC-0.39-002) | **Held** | The `remote-diag` test tier |
| POL-M8-002 | Nobody but the services named for it can add a measurement | **Held** | `the_services_that_must_be_refused_are`, `only_init_may_append_the_image_set` |

## Attestation

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| ATTEST-001 (ATTEST-INV-001) | A record holds the head of the measurement chain | **Held** | `an_unavailable_measurement_zeroes_the_whole_section` |
| ATTEST-002 (ATTEST-INV-002) | A record holds the digest of the snapshot | **Not built** | The record says that it is absent: `a_record_given_nothing_discloses_every_disclosed_field_as_absent` |
| ATTEST-003 (ATTEST-INV-003) | A record holds the digests of the release, the system image and the policy | **Not built** | As above |
| ATTEST-004 (ATTEST-INV-004) | A local record claims no trust from outside, and none rooted in hardware | **Held** | `the_local_record_asserts_nothing_it_did_not_read`. `attestd` says on every boot that its key is public |
| ATTEST-005 | A JSON, TOML or text form does not stand in for what was signed | **Held** | `SignedAttestationRecordV2` signs and compares the digest of the binary form. Nothing reads a signature from another form |
| ATTEST-006 | When the asker sends a nonce, the record holds it | **Not built** | No asker can send one |
| ATTEST-007 | Making a record leaves an audit record and an event | **Partly held** | `init` publishes a node for it. There is no audit record (AUD-M8-003) |
| ATTEST-008 | A value that was not read is zero, and a flag beside it says so. The record states nothing that nobody checked (RFC-0.36-001, RFC-0.41-003) | **Held** | `a_record_given_nothing_discloses_every_disclosed_field_as_absent`, `the_local_record_asserts_nothing_it_did_not_read` |
| ATTEST-009 | `attestd` cannot add to the chain that it reports on (RFC-0.40-001) | **Held** | `the_services_that_must_be_refused_are` |
| ATTEST-010 | Whoever asks a node for its record accepts one answer, and only to a question that is still open. A record that comes without a question counts once (RFC-v0.11-005) | **Not built** | On the host: `nonce_consumed_twice_rejected`, `nonce_unknown_rejected`, `duplicate_in_window_rejected` |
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
| REC-009 | **No recovery is silent.** What a node repairs, passes over or gives up by itself, it says (RFC-v0.13-001) | **Partly held** | The store, boot control and `service-manager` each print a line, which the `store-tail`, `boot-control-damaged` and `health-fail` test tiers look for. It stands on the console only, and nothing keeps it (row 37) |
| REC-010 | An operation that can reach several nodes says how many, and stops there until a person confirms (RFC-v0.13-001) | **Not built** | The library for a rollout does [not ask for a person](../requirements/designs-not-built.md#the-libraries-that-wait) |
| REC-011 | **A person decides.** Where a repair could also be automatic, it is prepared and signed, and waits for a confirmation. The exceptions are limited, and written down (RFC-v0.13-001) | **Not built** | Two exceptions exist. The node goes back to the last confirmed slot by itself (BOOTCTL-M7-004), and starts a failed service again, a fixed number of times (SVC-004). [N20](../releasing/v1-non-goals.md#n20--self-healing-without-operator-approval) says what must never be automatic |

## What comes from outside, and what leaves

No node has a network yet, so most of these wait for step 5 of the [plan](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md). They were decided between 0.4 and 0.8, each in the RFC of one function, and hold for all of them.

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| REMOTE-001 | **A node works without a network.** It starts, runs, goes back to the last good system and recovers with nobody to talk to (RFC 061, node A2) | **Partly held** | Every test boot but two has no network card. Going back and recovering do not exist (rows 42, 48) |
| REMOTE-002 | No program has the network for itself. A session goes to one named peer, for one purpose, and needs a capability (RFC 061, RFC-v0.4-002) | **Not built** | |
| REMOTE-003 | **What another computer sends is a proposal.** The node checks its signature **with its own keys**, its purpose and its age, and the node's own policy decides. Whom the sender trusts does not count (RFC-v0.8-004, RFC-v0.14-004) | **Not built** | |
| REMOTE-004 | What another node says changes neither how this one starts nor who it is, and never lowers a counter. So one that was taken over does not endanger the others (RFC 061, node A2; RFC-v0.7-002, RFC-v0.7-003) | **Not built** | |
| REMOTE-005 | A policy, a snapshot or a release is taken as a whole, or not at all (RFC-v0.7-002, RFC-v0.8-005) | **Not built** | |
| REMOTE-006 | From outside, a node can be asked for a few named things, and each request is signed. **It cannot be given a command** (RFC-v0.8-004, [N5](../releasing/v1-non-goals.md)) | **Not built** | |
| REMOTE-007 | What leaves a node is put together in one place, from a list of allowed fields of a fixed size. No text, no path and no memory leaves (ADR-v0.4-005) | **Partly held** | The list and its tests: `audit_allow_list_rejects_unknown_tags`, `builder_rejects_disallowed_audit_event`. Nothing leaves a node yet |
| REMOTE-008 | **No program fetches or sends by itself.** A person, or a signed request, starts it (ADR-v0.4-004, ADR-v0.4-005) | **Not held** | `upgraded` asks for the list of updates at every start. Nothing comes, because there is no network (row 25) |
| REMOTE-009 | **A node has one identity.** It is made at the first start, and is the same after every restart. Another board, or a newly written system, is a new node. A name that a person gives it is shown, and decides nothing. When the identity is damaged, the node says so, and does not take a new one by itself (RFC-v0.7-001, RFC-v0.7.2-001) | **Not built** | The format and its digest, tested on the host |
| REMOTE-010 | A node has no list of certificate authorities. It talks only to a peer whose signer it was given, under the name that it was given (RFC-v0.4-003) | **Not built** | `secure-transportd` refuses every connection (row 25) |

## Several nodes

No step of the plan asks for a [fleet](../architecture/fleet.md) yet. They were decided between 0.7 and 0.13, and hold if there is one. There are libraries for the records and for some of the rules. No service uses them, and they [do not keep all of what they should](../requirements/designs-not-built.md#the-libraries-that-wait).

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| FLEET-001 | **A node that cannot reach its coordinator gets no new authority.** It keeps what it was allowed before, takes no new key, member, policy or release, and goes on recording (RFC-v0.13-002) | **Not built** | |
| FLEET-002 | **When the parts meet again, no evidence is lost.** What the part that was cut off decided about authority is refused, and kept with the reason (RFC-v0.13-002) | **Not built** | |
| FLEET-003 | A fleet without its coordinator says so, and does not elect another one. A person names it, with the root key (RFC-v0.13-002, RFC-v0.13-005, [N9](../releasing/v1-non-goals.md)) | **Not built** | |
| FLEET-004 | Bringing out a release stops by itself when more nodes fail than its plan allows. A person then decides: go on, go back, or leave it so (RFC-v0.13-004) | **Not built** | |
| FLEET-005 | Going back is bringing out the earlier release, with the same steps, the same checks and the same records (RFC-v0.13-004) | **Not built** | |
| FLEET-006 | A node that does not answer in time is not asked again by itself. The result names it, and a person decides (RFC-v0.13-004) | **Not built** | |
| FLEET-007 | What a node reports is kept as evidence and not believed when it contradicts what the node said before: a number that goes back, an older key epoch, a step that cannot follow the last one (RFC-v0.13-005) | **Not built** | |
| FLEET-008 | Who belongs to the fleet, and in which role, is what its signed list says, and not what a node says of itself. A node that cannot check the list refuses. An older list never replaces a newer one (RFC-v0.7.2-003, RFC-v0.8-001) | **Not built** | |
| FLEET-009 | Somebody who stands at a node can do there what the fleet may ask of it, without asking the fleet. Both leave the same record (RFC-v0.8-004) | **Not built** | |
| FLEET-010 | A node of a fleet takes a new release only when the signed plan says that it is its turn (RFC-v0.8-003) | **Not built** | |
