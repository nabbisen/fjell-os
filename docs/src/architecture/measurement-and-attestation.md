# Measurement and Attestation

**Read against the tree at:** 0.57

*References RFC v0.3-001..004; updated by RFC-0.38-001.*

## The measurement chain

At boot the kernel hashes every service image it embeds (`include_bytes!`) and
combines the per-image digests into **one** digest — the *image-set digest*, a
documented, generated-described format
(`crates/formats/fjell-measure-format/schema/image-set-digest-v1.frozen`,
domain `FJELL-IMAGE-SET-V1`). It hands that digest to `init` in a read-only
`BootInfo` page (`fjell_abi::boot::BootInfo`; its address is in `a1` at entry),
and `init` gives it to `measuredd`, which records it as the first event of the
chain. The recorded value is therefore a fact about the bytes that booted.

What that does and does not cover:

- **Only the service images.** Not the kernel's own image, configuration, rootfs
  or runtime state.
- **The chain holds one event: the one that was measured.** Until RFC-0.57-007
  (Amendment 1) it held four. The other three — the release, rootfs and policy
  "verified" events — recorded the literal `0xAB`, because nothing in the tree
  verifies a release, a rootfs or a policy bundle, and a chain that says a
  verification happened when none did is not a smaller measurement but a false
  one. They are gone, and `measuredd` refuses those three kinds from every sender but
  `verifyd` (none sends them). The kinds remain in the format, so a chain that
  records a real verification later needs no new layout.
- **The chain was not a measurement before RFC-0.38-001.** Earlier boots recorded
  placeholders for all four events.
- `measuredd` takes the image-set digest on `init`'s word, which is the kernel's
  (`BootInfo`); nothing attests that relay's *content*. Since RFC-0.39-001 it does
  check *who* is relaying: only `init`, by the kernel-attested sender, may send it.
- A tier compares what `measuredd` recorded with a digest the **host** recomputes
  from `crates/fjell-kernel/prebuilt/*.bin` by an independent route
  (`tests/qemu/profiles/measurement.toml`).

### What an event's `source` says

`MeasurementSource` is *who produced the measured fact*, and the caller does not
declare it: `measuredd` derives it from the operation plus the kernel-attested
identity of the sender (`fjell_measure_format::source_for_sender`), and a request
that tries to supply one is refused. The image-set event is `Kernel` (the kernel
computed the digest; `init` only carried it). (The three placeholder verification
events were `Init`, because `init` produced the literal they record; they are no
longer appended.) An appender with no source — a driver, a test service, a service added tomorrow — is refused
rather than given a default. Chains recorded before RFC-0.39-001 asserted
`Verifyd` for those three events; that was never attested, it was what `init` put
in the request, and `verifyd` had no part in them.

`GET_HEAD` returns the chain digest whole (four words, 32 bytes); the head's
sequence number, drop count and composition are `GET_HEAD_STATS`.

### The head in the diagnostic bundle

Since RFC-0.39-002 `diagnosticsd` holds a `CALL` capability to `measuredd`
(`CAP_MEASUREDD_EP`, slot 4) and a signed diagnostic bundle carries the head:
`measurement_head_available` reads `true` when `measuredd` answers. The bundle
(`DIAG_BUNDLE_VERSION` 4) also carries two numbers beside the head, so that the
head is not read as more than it is:

* `measurement_event_count` — events the chain had appended (1 on a normal boot);
* `measurement_events_kernel_digested` — how many of those arrived by the path
  where **the kernel produced the digest** (1: the image set).

The second is a **structural** count. `measuredd` cannot look at 32 bytes and
know whether they are a hash or a literal, so it does not claim to count "real"
measurements; it reports which path an event came in by. Any other event's
digest would be supplied by the appending service — until RFC-0.57-007 that was `init`'s
literal `0xAB` (E-095), three times a boot — and the number does not describe
such a digest, it only shows that the kernel did not produce it. `diagnosticsd` reads the counts before and after the head
and reports the section unavailable if they changed in between, so a head is never
paired with another moment's counts.

What this is **not**: strong attestation (the kernel's own image is unmeasured and
the signature is the development provider's), and a fully measured chain (it holds the one event the kernel's image-set digest
makes, and nothing about a release, a rootfs or a policy bundle). The bundle's `last_attestation_available` is a
separate question, answered in the next section: `diagnosticsd` asks `attestd` for the
last record's digest, and the flag reads `true` only when it receives one.

## Attestation

`attestd` signs an `AttestationRecordV2` (schema version 5) that **says what `attestd` read, and
leaves every other claim absent** (RFC-0.40-001, closes E-094; RFC-0.57-002 Amendment 5, closes E-193).
It used to be built from literals and asserted, under a signature, that a release, a rootfs and a
policy bundle had been verified, and then that this boot ran slot A and was boot number 1. Now every
claim the record cannot always back is an `Option` in the record, held as `None`: **the encoder
derives the claim's availability byte from it and writes the claim as zero**, so there is no value
left beside a flag that says to ignore it. `attestd` reads three things: the provider's own
answer to a counter read, its own count of records signed this boot, and the chain from `measuredd`.
Nothing else is read. Of the record's fields, each is read, fixed by construction (the version, the
profile, the provider), or absent behind an availability byte; a test holds that classification and
is red, by name, for a field the encoder writes that it does not list.

* the three `*_verified` flags are **`false`** — nothing in the tree verifies any of
  them, and a verified bit is only ever written beside a digest that is available;
* the five digests nothing computes — kernel, release, rootfs, policy, snapshot — are
  **zero, behind an availability flag that is `false`**, written fixed-width and zeroed
  by the encoder (the pattern the diagnostic bundle already uses), so a zero digest
  beside `available = 0` cannot be read as a measurement;
* the **measurement section is the real chain**: `attestd` reads the head and its
  range from `measuredd` through a `CALL` capability, as one consistent reading, and if
  `measuredd` cannot be read the section is **unavailable** — there is no fallback to a
  stale or literal head;
* the **rollback counter pair** says whether `attestd`'s own
  `read_anti_rollback_counter()` call to its trust provider **succeeded** and what it
  **returned** (`false` and `0` when it did not). It is read once per record, never
  cached; it is not the rollback record's minimum, which is a different quantity and
  was once reported in its place.

* the **placeholders** — the three keyring anchor epochs, the snapshot id with its
  reason, the health target with its status, the last-advance source and the freshness key
  epoch — each carry their own availability byte, written immediately before the claim (the
  health byte and the snapshot reason's byte keep their place after the value they share a
  byte with) and **`0`** for every record `attestd` builds (RFC-0.41-003, closes E-101;
  schema version 3 → 4). Nothing computes any of them, so none is claimed; a `0` beside a byte
  of `0` is not a reading, and a valid `0` (a reason, a status) beside a byte of `1` is;
* **seven more claims were signed as facts with no byte at all**, until schema version 5
  (RFC-0.57-002 Amendment 5, closes E-193), and are absent now: the **boot slot** (`0`, which
  means slot A; `bootctl` knows the slot and `attestd` does not ask it), the **boot id** (`1` in
  every record; **no boot id exists on a node**), the **creation tick** (`0`; no clock is read),
  the **keyring snapshot digest** (zeros; nothing computes it), the **rollback channel and
  floor** (a record `attestd` made in memory on each boot; no service runs the anti-rollback rule),
  the **freshness status** (`0`, which means *valid*; nothing checked freshness) and the
  **nonce** (class *generated locally*, bytes zero; nothing generates one). The health target
  (`attestd`) named a check nobody made and is absent with the health status. `attestd` prints
  every availability byte beside the others (`attestd: record availability keyring_epochs=0 …`,
  and a line for these seven).

  **With no boot id, two records from two boots cannot be told apart by the record itself:** its
  only counters are the record's number and its freshness generation, both counted from zero in
  each boot. A real value comes with the work that has a reader for it, not before.

If the trust-provider registry is not in its Enforcing phase, `GENERATE` answers `ERR` and there is
no latest record; there is no path that signs a record of literals (the version 1 record, which was one, is
removed).

**The record can be asked for** (RFC-0.44-001). `attestd` serves `GENERATE`,
`VERIFY_LATEST` and `LATEST_DIGEST`: the last, from a `CALL` capability `diagnosticsd`
holds (slot 5), returns the 32-byte `Digest32` of the last record that was built, signed
and verified — or a distinct `NO_RECORD`, **never a zero digest**. The diagnostic bundle's
`last_attestation_available` is `true` exactly when that reply arrived; `NO_RECORD`, no
reply, or a malformed reply leaves it `false` and the digest zero. The chunked `EXPORT`
that was declared beside it replied "done" having sent nothing (E-120) and is gone, as is
`measuredd`'s `EXPORT_LOG` (E-087): the one consumer wants a digest, not the record.
**"Available" is not "attested":** the flag means a digest was fetched, and the record it
digests is mostly unavailable placeholders, signed by the development provider (below).

`attestd` has no way to write the chain: the capability cannot tell a read from an
append, so `measuredd` refuses an append from `attestd` (it is not a source
`measuredd` maps). The record is **truthful, not complete**: the kernel's own image
is still unmeasured, release/rootfs/policy verification does not exist, and
the signature is the development trust provider's keyed SHA-256 digest, not a
signature scheme; Ed25519 is used by host tooling only.
