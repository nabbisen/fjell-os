# External Design — Security & Trust

**Read against the tree at:** 0.57

*Subsystem 8 of 9. Anchored to FR-SEC-004, FR-SEM-004, NFR-SEC-001…004 and
`fjell-sig-ed25519`, `fjell-keyring`, `fjell-trust-provider`, `fjell-sxt-crypto`,
`fjell-bundle-format`, `fjell-verifyd`.*

## 1. Responsibility

This subsystem is meant to provide the cryptographic trust that the boot, upgrade, and
semantic-stream subsystems depend on: signed-bundle verification, the trust
anchor, the keyring, authenticated channels, and the secure-failure discipline
(FR-SEC-004). It is also meant to define the crypto boundary: Fjell relies on audited
primitives, not custom crypto.

**As built, a node verifies no signed bundle and opens no authenticated channel** (§2), and the
crypto boundary holds on the host only: the host tools use audited crates (`ed25519-dalek`,
`argon2`, `aes-gcm`); the node's own signing is a development digest, and its transport crypto is a
development-profile implementation that no service links (§2). **So a node does not prove that it is authentic**, and this stays so until
hardware-backed trust is delivered ([ADR-0.57-002](../adr/ADR-0.57-002-development-crypto-ends-by-a-condition.md)).

## 2. External surface

### Signed bundles (as-built, `fjell-bundle-format` + `fjell-verifyd`)

The formats and the host tools exist: `fjell-bundle-format` defines the bundle, and `cargo xtask`'s signing and
key commands use `fjell-sig-ed25519` (Ed25519, RFC 8032). Key formats are `FJK2` / `FJKY`. **No service verifies a
signature, and nothing is refused on a node for lack of one.** `verifyd` holds a development keyring that nothing reads
and answers every request `REFUSED`; it does not do Ed25519, and nothing asks it anything before a service starts
(RFC-0.57-002 Amendment 4, E-191). No service links `fjell-sig-ed25519` or `fjell-bundle-format`.

### Trust anchor & provisioning (as-built)

The trust anchor is provisioned explicitly. `cargo xtask provision-dev
--allow-tofu-provision` writes a dev trust-anchor key and provenance file; there
is **no silent default TOFU** (RFC-v0.17-001). `verifyd` embeds the provisioned
key in a keyring that nothing reads, and warns loudly when unprovisioned; the key changes no check on a node today.

### Crypto stack (as-built)

| Crate | Purpose |
|---|---|
| `fjell-sig-ed25519` | Ed25519 / RFC 8032 signatures, over `ed25519-dalek`. Linked by the host tools only |
| `fjell-keyring` | Key storage and epoch management |
| `fjell-trust-provider` | Trust-anchor provider model. The one a node uses is `DevelopmentTrustProvider`: its "signature" is a SHA-256 keyed digest over a fixed development key, **not a signature** and not secure |
| `fjell-sxt-crypto` | TLS 1.3 primitives written in this repository: AES-128-GCM, X25519, HKDF-SHA256. **Development profile only** (it will not compile without `crypto-profile-development`; its AES has a data-dependent table lookup and may leak a key through cache timing). **No service links it** |

### Authenticated channels (FR-SEM-004, as-built `secure-transportd`)

*Intended:* the semantic streams between OS and proxy are protected by a session capability,
message signing, monotonic sequence numbers, replay prevention, read-only
channels, and per-proxy authority scope.

*As built:* none of the signing, sequence numbers or replay prevention exists. `secure-transportd`
serves one peer, `upgraded`; its release handshake always answers `HandshakeFailed` ("fails closed"), so
no channel opens. There is no simulated handshake either: one used to sit behind a feature (`simulated-transport`) that could not be built, and it was removed (E-197); the service does not list `fjell-sxt-crypto` as a dependency. The
semantic stream between `semantic-stream` and a presentation is an IPC endpoint gated by capabilities,
and the one authority check it makes is on a dispatched action: the rights come from a table keyed by
the kernel-attested sender, and a sender not in the table gets none.

## 3. Requirements coverage

| Requirement | Design response | As-built evidence |
|---|---|---|
| FR-SEC-004 Secure failure | Verify/config/boot/update failure → no grant, no start, no apply, revert, audit | bootctl, default-deny (`verifyd` verifies nothing, E-191) |
| FR-SEM-004 Stream auth & integrity | Session cap + signing + sequence + replay-prevent + per-proxy scope | **Not met.** Built: capability-gated endpoints, and dispatch rights per presentation keyed by the kernel-attested sender (`semantic-stream`). No signing, sequence number or replay check; `secure-transportd`'s release handshake fails closed |
| NFR-SEC-001 Default deny | Undelegated/unvalidated → rejected | every syscall that reaches a resource is capability-gated ([Kernel](./kernel.md) §2) |
| NFR-SEC-002 Minimal attack surface | No complex FS/net/GUI/plugins in kernel; small dependency set | kernel module list |
| NFR-SEC-003 Tamper detection | Boot image, config, audit, state store tamper-evident | **Not met.** Built: the state store checks a CRC32 per record, which detects damage and not tampering; the service images are measured (not checked); no signature is checked on a node |
| NFR-SEC-004 Auditability | Security events traceable | audit subsystem |

## 4. The secure-failure contract

"Fail safe" has a precise meaning in Fjell (FR-SEC-004): on any validation
failure the system grants no authority, starts no service, applies no change,
reverts to the previous version, and leaves an audit record.

*As built*, the contract has two real pieces and no case for the rest. Capability checks are
default-deny (`PermissionDenied` on missing rights), and an IPC operation that fails is audited
as `IpcDenied`. `bootctl` refuses a write into the active slot and does not confirm a health check
that failed (the two `NEG:UPGRADE:*` markers), but with one kernel image those rules select nothing
(E-178). `CapRevoke` and `LeaseRevoked` record revocations, not denials. Nothing validates a bundle,
a configuration or an image on a node, so there is no validation failure for the first half of the
contract to act on.

## 5. Verification-scope statement (important)

Fjell's formal verification is **selective and honest**. Verus machine-checks
three narrow pieces of pure logic (capability non-amplification, lease epoch
revocation, and which boot-control copy a boot uses and in what order a write replaces them). It does **not** cover the full
kernel, the IPC implementation, the service-manager, or crypto. The correct
claim:

> The *predicates* governing capability minting and lease revocation are
> machine-checked. The *implementation paths* that invoke them are unit-tested,
> property-tested, and QEMU-negative-tested — not formally verified end-to-end.

On the host, crypto correctness rests on audited upstream primitives, not on Fjell proofs. On a node
there is no audited primitive: the signing a node does is the development digest above.

## 6. As-built scope limits & gaps

- **Dev/QEMU TOFU only.** Factory-station provisioning (v1.1) and
  hardware-anchored provisioning (v2+) are not implemented (requirements
  limitation item 6, RFC-v0.17-001).
- **Signing-side coupling is operational, not enforced.** The operator must sign
  bundles with the provisioned authority's key; no gate verifies the
  correspondence end-to-end. Required for v1.1.
- **No independently verified byte-level ZeroizeOnDrop guarantee** (non-goal
  N23).
