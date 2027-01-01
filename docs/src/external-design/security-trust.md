# External Design — Security & Trust

**Read against the tree at:** 0.57

What gives a node, or somebody who looks at it, a reason to trust something: signatures, keys, measurements, and what happens when a check fails.

| | |
|---|---|
| Requirements | FR-SEC-004, FR-SEM-004, NFR-SEC-001 to 004, FR-BOOT-001 ([how far each is met](../requirements/requirements-status.md)) |
| Decided in | [ADR-0010](../adr/0010-local-evidence-and-recovery.md), [ADR-0.57-002](../adr/ADR-0.57-002-development-crypto-ends-by-a-condition.md) |
| Design rules | [Trust and recovery](../design-rules/trust-and-recovery.md) |
| What it must stand up to | [Threat model](../security/threat-model-v1.md) |
| More | [Measurement and Attestation](../architecture/measurement-and-attestation.md), [Trust Provider](../architecture/v0.3-001-trust-provider.md), [Keyring](../architecture/v0.3-002-keyring.md) |

**Today a node verifies nothing that it runs, and it cannot prove that it is genuine.** The checks exist and are tested on the host. No service runs them.

## 1. What exists

| Subject | On the host | On a node |
|---|---|---|
| **Signed bundles** | Host tools sign and check a release with Ed25519 | Nothing checks a signature. `verifyd` answers every request with `REFUSED` (row 42 of [Known Limitations](../releasing/v1-limitations.md#row-42)) |
| **Keys** | — | A node is given no key. `verifyd` holds none, and says *holds no trusted key; verifies nothing; every request is refused* at every start. The command that wrote a development key, and the step of the build that should have embedded it, were removed (E-212): nothing read the key, and the build looked in a folder that no longer existed. They come back with the check that uses a key (row 6) |
| **Measurement** | — | The kernel takes the digest of the service images, and `measuredd` records it. Nothing compares it with an expected value (row 14) |
| **Attestation** | — | `attestd` signs a record of the boot with a development key that everybody can know. It says so on every boot |
| **Protected channels** | — | None. The handshake of `secure-transportd` always fails (row 25) |
| **Who asks** | — | The kernel says it with every message ([IPC](./ipc.md)). **This is the one identity on a node that can be relied on** |

## 2. The cryptography

Fjell OS uses audited implementations where a result is meant to be trusted, and does not write its own.

| Crate | What it is | Used by |
|---|---|---|
| `fjell-sig-ed25519` | Ed25519 signatures, over the audited `ed25519-dalek` | The host tools |
| `fjell-trust-provider` | The interface to whatever holds the node's key. The only provider on a node is a **development** one: a SHA-256 digest with a fixed, public key. **It is not a signature** | `attestd` signs with it. `measuredd` tells it the head of its chain, and nobody asks for it. `verifyd` makes one and does not use it |
| `fjell-keyring` | Keys by purpose, their epochs, and revoked keys | `attestd`, for the number of its key |
| `fjell-sxt-crypto` | Primitives for TLS 1.3, written in this repository. **For development only**: it does not build without a feature that says so, and its AES can leak a key by timing | Nothing |

The development provider ends when a node's key is held by hardware that it can prove itself with (ADR-0.57-002). It does not end with a version number.

## 3. When a check fails

**Failing safely** means, for every check: no authority is given, no service is started, no change is made, the previous state stays, and a record is written
(FR-SEC-004).

| Check | What happens when it fails |
|---|---|
| A capability | The call is refused. Most refusals leave no record (row 11) |
| A request to the broker | Refused, unless a rule allows it. A rule that denies wins |
| The store or the boot-control block | What is not understood is never overwritten ([Storage](./storage.md)) |
| The health of a boot | The slot is not confirmed ([Boot & Upgrade](./boot-upgrade.md)) |
| A signature, a configuration, an update | **There is no such check on a node** |

## 4. What is proved

Three things are proved with Verus, and a release needs all three proofs:

1. Deriving a capability never adds a right.
2. A revoked lease never works again.
3. The boot always has a usable boot-control block, whatever write was interrupted.

> The rules for deriving a capability, revoking a lease and choosing a boot-control block are machine-checked. The code that uses them is tested on the host, by random
> histories and in an emulated machine. It is not verified from end to end.

This is the claim that the project makes, in these words. Nothing else is proved: not the kernel, not message delivery, not the cryptography. See
[Proof Policy](../assurance/proofs/proof-gate-policy.md).

## 5. Limits today

| Limit | Row |
|---|---|
| Nothing is verified at boot, and a node cannot be updated | 14, 42 |
| A node cannot prove that it is genuine | 14 |
| Keys are for development. Provisioning in a factory or in hardware does not exist | 6 |
| Tampering with the disk is not detected | 50 |
| No independent check shows that keys are erased from memory | 5 |
| Nothing checks that a release was signed with the key that a node was given | 6 |
