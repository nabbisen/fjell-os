# Measurement and Attestation

**Read against the tree at:** 0.57

What a node measures when it starts, what it signs about itself, and how much either is worth today.

| | |
|---|---|
| Decided in | RFC v0.3-004, RFC-0.38-001, RFC-0.39-001 and -002, RFC-0.40-001, RFC-0.44-001, [ADR-0.57-002](../adr/ADR-0.57-002-development-crypto-ends-by-a-condition.md) |
| Design rules | [Trust and recovery](../design-rules/trust-and-recovery.md), the families `MEASURE` and `ATTEST` |
| Overview | [Security & Trust](../external-design/security-trust.md) |
| Code | `crates/formats/fjell-measure-format`, `crates/formats/fjell-attestation-format`, `crates/services/fjell-measuredd`, `crates/services/fjell-attestd` |

**This is evidence that a node writes about itself. It does not prove to anybody else that the node is genuine.**

## 1. The measurement chain

A chain is a list of events. Each holds the digest of what was measured, and depends on the one before it. **Today the chain holds one event: the digest of all service images.**

1. The kernel hashes every service image that it contains, and combines the results into one digest, the *image-set digest*.
2. It gives that digest to `init`, in the read-only [`BootInfo` page](../api/syscalls.md#what-init-is-given).
3. `init` sends it to `measuredd`, which records it. `measuredd` accepts it from `init` only, and knows the sender from the kernel.

The `measurement` test compares what `measuredd` recorded with a digest that the host computes from the same images in another way.

| Not measured | |
|---|---|
| The kernel's own image, the configuration, the state of a running node | |
| A release, a system image, a policy | Nothing on a node verifies them. The format has a kind of event for each, `measuredd` accepts those from `verifyd` only, and `verifyd` sends none |

**No service says where its own fact came from.** `measuredd` works out the source of an event from the request and from who sent it. A request that names a source is refused, and
so is a sender that no rule names.

## 2. The attestation record

`attestd` builds a record of the boot and signs it. **The record says what `attestd` has read, and marks everything else as absent.** For each claim that it cannot always
back, the record holds one byte that says whether the claim is there. When it is not, the claim itself is written as zero, so nobody can take a zero for a value.

| In the record | Where it comes from |
|---|---|
| The head and the length of the measurement chain | One consistent reading of `measuredd`. If that fails, the section is absent |
| The counter of the trust provider, and whether it could be read | The provider, once for each record |
| The number of the record | `attestd` counts, from zero in each boot |
| *Release verified*, *system image verified*, *policy verified* | Always `false`, because nothing verifies them |
| **Absent:** the digests of the kernel, the release, the system image, the policy and the snapshot; the key epochs and the digest of the keyring; the running slot, the number of the boot and the time; the rollback counter and its channel; the health check; the freshness check; the nonce | Nothing on a node computes these for `attestd` |

A test goes through every field that is written. It fails for one that is neither read, nor fixed, nor marked.

**Two boots cannot be told apart by their records.** There is no number of a boot, and each count begins at zero again.

| Request | Answer |
|---|---|
| `GENERATE` | Builds, signs and checks a record |
| `VERIFY_LATEST` | Checks the last one again |
| `LATEST_DIGEST` | The digest of the last one, or `NO_RECORD`. Never a zero |

## 3. What the signature is worth

The signature is a SHA-256 digest with a key that is written in the source code. **Anybody can make one.** It shows that a record was not damaged since it was made. It does not show who
made it, and the node says so on every boot. Real signatures need a key that hardware keeps (row 14 of [Known Limitations](../releasing/v1-limitations.md#row-14)).

`attestd` cannot write to the chain that it reports: `measuredd` refuses an event from it.

## 4. In the diagnostic bundle

`diagnosticsd` puts both into the bundle that it builds:

| Field | Meaning |
|---|---|
| `measurement_head_available`, and the head | `measuredd` answered |
| `measurement_event_count` | How many events the chain holds |
| `measurement_events_kernel_digested` | For how many of them the kernel made the digest |
| `last_attestation_available`, and the digest | `attestd` answered with the digest of a record |

It reads the counts before and after the head. If they differ, it reports the section as absent, so a head never stands beside the counts of another moment.

**Available does not mean attested.** It means that a digest was fetched.
