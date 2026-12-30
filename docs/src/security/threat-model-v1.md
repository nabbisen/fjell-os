# Fjell OS — Threat Model v1.0

**Read against the tree at:** 0.57

*Governed by RFC-v0.15-002. Authoritative for v1.0.0.*

---

## Adversary model

Every threat is keyed to an adversary capability, not a named actor.

| Code | Capability | Description |
|------|-----------|-------------|
| C-NET-PASSIVE | Read fleet network traffic | Passive on-path attacker |
| C-NET-ACTIVE | Read + modify + inject fleet traffic | Active on-path attacker |
| C-NODE-EXEC | Execute arbitrary code on one node | Full node compromise (post-exploit) |
| C-NODE-PHYS | Physical access to one node, once | Single-visit hardware adversary |
| C-NODE-PHYS-PERS | Physical access on demand | Persistent hardware adversary |
| C-OPER-MISTAKE | Operator error within authorised scope | Accidental misconfiguration |
| C-OPER-MAL | Malicious operator within authorised scope | Insider threat |
| C-SIGN-COMPR | Possession of a current signing key | Compromised release signing key |
| C-ANCHOR-COMPR | Possession of TrustAnchorRoot key | Highest-privilege compromise |
| C-SUPPLY | Modify the build supply chain | Software supply chain attack |

---

## In-scope threats (v1.0 commits to mitigating)

> **What this heading commits to, stated because one entry does not meet it.** The commitment is to
> **mitigating** these threats, not a claim to have **already mitigated** every one. **T23 has
> `Defence: None.`** — a compromised presentation showing false state to the attending operator,
> the one entry in this model whose victim is a person, and the one with no defence today. Its
> Residual paragraph says why rather than asserting the gap away. It is kept **in scope** because
> moving it to *Out-of-scope* would assert that v1.0 **declines** to defend the operator archetype
> (**A4**) this project exists to serve, which is not the position; and because the gate waives it
> **by name, only while that `Defence` line still reads `None.`**, so the exception is printed on
> every run rather than absorbed. *(Added 2026-11-15, architect, at E-027's closure.)*

### T1 — Unauthorised capability acquisition

**Adversary:** C-NODE-EXEC  
**Defence:** Capability system (I1–I3); `require_cap` enforces handle + rights + kind matching. RFC 031, 040, RFC v0.9-002.  
**Residual:** A bug in `require_cap` itself. Mitigated by the unsafe-audit gate and the property test suite (RFC v0.6-001).

---

### T2 — Cap-broker policy bypass

**Adversary:** C-NODE-EXEC, C-OPER-MAL  
**Defence:** RFC 031 (cap-broker), RFC 040 (intent ledger). **As built:** the broker evaluates a policy compiled into its image (explicit deny, then explicit allow, then default deny) and binds every capability it installs to a lease it owns (`BROKER-004`). **No operator approves a grant, and the code has no intent ledger**: both are what the RFCs design.  
**Residual:** Typo in a manifest. Mitigated by `cargo xtask dev lint` (RFC v0.9-002) and the ABI snapshot gate (RFC-v0.10-002).

---

### T3 — Lease-expired authority replay

**Adversary:** C-NET-ACTIVE, C-NODE-EXEC  
**Defence:** I3 (lease epoch bound) + RFC-v0.11-005 (replay cache + nonce challenge). **As built:** a lease does not expire with time. Revoking it advances its epoch, no capability is changed, and each later use of a capability bound to it fails (see [Leases](../architecture/leases.md)). The replay cache (`fjell-replay-cache`) is a library that no service links, and `attestd` signs a record whose nonce is absent (written as zeros behind an availability byte of `0`), so nothing on a node issues or consumes a nonce.  
**Residual:** Nothing on a node reads a clock tolerance: the "24h" window is the RFC's design, and no code configures it.

---

### T4 — MMIO ownership confusion

**Adversary:** C-NODE-EXEC  
**Defence:** RFC 016 (MmioRegion), RFC 035, RFC 051. All MMIO access goes through the `MmioRegion` handle. RFC-v0.12-004 annotated every MMIO site, and `fjell-mmio-audit` (a `release-rehearsal` gate) fails on one that is not annotated.  
**Residual:** Unknown MMIO regions not yet imported into `devmgr`.

---

### T5 — DMA-based memory aliasing

**Adversary:** C-NODE-EXEC  
**Defence:** RFC 017 (DMA capability), RFC 036, RFC 052. DMA grants are per-region and epoch-bound.  
**Residual:** Hardware IOMMU not present on v0.12 target; purely software enforcement.

---

### T6 — Unsafe-code regression

**Adversary:** C-SUPPLY  
**Defence:** I6 (`forbid(unsafe_code)` except at audited boundaries); unsafe-audit gate; RFC v0.6-004 + RFC 060.  
**Residual:** Unsoundness in the Rust standard library or LLVM — **and in this
project's own `unsafe`.** The unsafe-audit gate verifies that every site carries
a classified justification, not that the justification is true. E-046 was such a
site: a safe function reinterpreting another service's bytes as a struct, with a
SAFETY comment, passing the gate. RFC-0.32-002 removed it and added Miri over
the format crates on schedule and dispatch — a check of behaviour rather than of
comments, over three crates, not the tree. *(Corrected at the 0.32.0 cut review:
this residual named only the toolchain.)*

---

### T7 — Trap-frame corruption

**Adversary:** C-NODE-EXEC  
**Defence:** RFC 001 (trap handling), RFC 022 (trap-frame layout). Trap frames are kernel-only memory.  
**Residual:** Microarchitectural fault-injection requiring C-NODE-PHYS-PERS.

---

### T8 — Update rollback

**Adversary:** C-NODE-EXEC, C-NODE-PHYS  
**Defence:** RFC v0.3-003 (anti-rollback counter), RFC 002 (boot control). **As built:** the anti-rollback rule exists (`check_rollback`, run by host tests and by no service on a node); no node can be updated (nothing writes a second image: row 42 of [v1.0 Known Limitations](../releasing/v1-limitations.md)), so the defence is the rule alone, with no path that applies it.  
**Residual:** Anti-rollback counter is software; hardware OTP rollback counter not present on v0.12 target.

---

### T9 — Bundle tampering

**Adversary:** C-NET-ACTIVE, C-SUPPLY  
**Defence:** RFC v0.9-004 (content-addressed bundle), RFC-v0.11-003 (Ed25519 signature). **As built:** the bundle format and the signing and checking exist on the host (`cargo xtask sign-bundle`, `verify-bundle-sig`). **No service on a node verifies a signature** (E-191): `verifyd` holds a keyring that nothing reads and answers every request `REFUSED`, no service links `fjell-sig-ed25519` or `fjell-bundle-format`, and no bundle is installed on a node (row 42 of [v1.0 Known Limitations](../releasing/v1-limitations.md)).  
**Residual:** A tampered bundle that also has a valid signature requires C-SIGN-COMPR.

---

### T10 — Signature forgery (algorithmic)

**Adversary:** C-NET-ACTIVE  
**Defence:** Ed25519 (RFC 8032) via `fjell-sig-ed25519` (RFC-v0.11-002). Ed25519 provides 128-bit security level. **As built:** the crate is linked by the host tools only; no service on a node checks an Ed25519 signature (see T9).  
**Residual:** Out-of-scope OS3 (CRQC); see below.

---

### T11 — Signing key compromise

**Adversary:** C-SIGN-COMPR  
**Defence:** RFC-v0.11-004 (key rotation + revocation records), RFC-v0.13-003 (compromise playbook). **As built:** `fjell-keyring` defines a revocation table and record; no service uses either, and no command or node can revoke or replace a trust anchor (row 43 of [v1.0 Known Limitations](../releasing/v1-limitations.md)).  
**Residual:** Time window between compromise and revocation distribution. The RFC bounds it by a 24-hour replay cache; on a node nothing bounds it, since no revocation reaches one.

---

### T12 — Attestation replay

**Adversary:** C-NET-ACTIVE  
**Defence:** RFC-v0.11-005 (replay cache, nonce challenge). One nonce, one response; sliding window cache for async reports. **As built:** the cache and the nonce table exist as a library (`fjell-replay-cache`) that no service links; `attestd` signs a record whose nonce is absent (written as zeros behind an availability byte of `0`). Nothing on a node answers a challenge, and `verifier_boot_count` appears in no code.  
**Residual:** Post-reboot cache emptiness, as the RFC designs it. There is no cache on a node to be empty.

---

### T13 — Fleet partition exploitation

**Adversary:** C-NET-ACTIVE  
**Defence:** RFC-v0.13-002 (partition FSM). Partitioned nodes refuse authority-class operations; reconcile manifest required. **As built:** the rules are in `fjell-fleet-sync`'s host tests; no service runs them, and no node is partitioned or reconciled by anything in the tree (see [Fleet](../architecture/fleet.md)).  
**Residual:** Coordinator itself being the partitioned node. Operator promotion required (RFC-v0.13-005).

---

### T14 — Stale trust anchors

**Adversary:** C-NET-ACTIVE  
**Defence:** RFC-v0.11-004 §6 (stale-anchor degraded posture). Nodes refuse bundle installs if trust anchor update window exceeded. **As built:** no code implements an update window or a degraded posture, and no node installs a bundle at all (row 42).  
**Residual:** Operator must configure update window appropriate to connectivity profile.

---

### T15 — Persistent-store corruption

**Adversary:** C-NODE-EXEC, C-NODE-PHYS  
**Defence:** RFC 053 (storaged integrity). **As built:** `storaged` carries block I/O and checks nothing of the store. The store's integrity is `fjell-store-format`'s, run by `init`: it reads both superblock mirrors and the log before it writes anything, prints a verdict, and a node that cannot read its store does not boot (row 34 of [v1.0 Known Limitations](../releasing/v1-limitations.md)). The store is not content-addressed.  
**Residual:** Store corruption before first epoch write detected only on subsequent read.

---

### T16 — Audit-ring evidence gap

**Adversary:** C-NODE-EXEC  
**Defence:** RFC 053, 054 (audit drain). Audit ring is kernel-managed: the kernel appends, and `auditd` reads the ring through the `AuditDrain` capability and prints it to the console. **No service can append a record** (there is no such syscall), and no record survives a power cycle (row 37 of [v1.0 Known Limitations](../releasing/v1-limitations.md)).  
**Residual:** A compromised kernel could suppress records, and nothing detects it: the measurement chain holds one event, the digest of the service images, and does not cover the audit ring (row 14).

---

### T17 — IPC sender forgery

**Adversary:** C-NODE-EXEC  
**Defence:** RFC 055 (kernel-attested sender identity). The kernel stamps sender `TaskId` on every IPC; services cannot forge it.  
**Residual:** None within the current architecture, for forgery. **Adjacent,
and not forgery:** a correctly identified sender whose *payload* is malformed —
by a bug or by compromise. The kernel attests who sent the bytes, never that
they are well-formed, so every receiver must decode rather than reinterpret.
E-046 was exactly this, on the semantic path; RFC-0.32-002 made that path
decode through a checked wire format and fuzzes the decoder. **No mechanism
requires every service to do the same.** *(Named at the 0.32.0 cut review: this
entry covered forgery and was silent on the neighbouring class.)* **T21 is a
second instance, on the presentation boundary** (RFC-0.34-005): a
presentation's return leg claimed an authority value as an ordinary payload
word; RFC-0.34-004 closed it the same way — the receiver decides from what
the kernel attests, never from what a correctly identified sender sent.

---

### T18 — Service init authority escalation

**Adversary:** C-NODE-EXEC  
**Defence:** RFC 057, 058 (service lifecycle). Services are spawned from the init image with pre-bound caps; no escalation path.  
**Residual:** A vulnerability in `cap-broker`'s grant logic (covered by T2).

---

### T19 — Operator mistake within authorised scope

**Adversary:** C-OPER-MISTAKE  
**Defence:** Bounded blast-radius operations (RFC-v0.13-001 §3); confirmations for fleet-wide actions. **As built:** there is no fleet-wide action on a node to confirm (see T13).  
**Residual:** Mistake in the TrustAnchorRoot ceremony (see OS7).

---

### T20 — Reproducibility-failure-as-substitution

**Adversary:** C-SUPPLY  
**Defence:** RFC-v0.10-003 (reproducible build gate), corrected by RFC-0.30-001. Two *genuinely independent* builds — a scoped `cargo clean` precedes each one, so the second cannot reuse the first's incremental output — compared by SHA-256 digest (hardened from FNV-1a in RFC-v0.16-005, H-04). Covers the kernel ELF and all 33 service prebuilts (34 artefacts), each regenerated by `cargo xtask build` so every one of the 34 comparisons is a real one. **The comparison is only meaningful because the release profile is pinned:** at Cargo's default of 16 codegen units, fat LTO left LLVM's internal symbol numbering to a parallel race and about 7% of kernel builds differed for reasons having nothing to do with substitution, so this defence would have raised a false alarm at that rate and a passing comparison established correspondingly less; `codegen-units = 1` is pinned with its reason recorded at the knob (E-107, 0.41). Runs in CI on every push (`ci-repro-check`), and every release record carries the run id for its own release commit (exit criterion 9), so whether it ran is answerable per release rather than asserted here. The toolchain that produced each artefact is recorded alongside it — `rustc -vV`'s release, commit hash, host and LLVM version, on the repro baseline, every evidence provenance file and the trust report (RFC-0.30-003) — and the channel is pinned to an exact patch version (RFC-0.31-003). This is **same-machine** reproducibility only: nothing compares two machines' digests against each other. The separate, unrelated `--skip-build` tier (test-all, CI-cheap) checks only that the *committed* prebuilts have not gone stale against their recorded baseline; it does not build anything and is not this defence.  
**Residual:** Malicious toolchain that produces identical output for different inputs; cross-machine reproducibility, unproven — no two machines' digests are ever compared. That gap is maintained in [`docs/src/releasing/v1-limitations.md`](../releasing/v1-limitations.md) and is deliberately not restated here.

*Rewritten 2026-09-13, at the 0.31.0 cut's review. **This row had been corrected under exit criterion 8 at two consecutive cuts** — at 0.30.0 for saying the toolchain was "not yet recorded" two days after RFC-0.30-003 recorded it, and at 0.31.0 for saying `ci-repro-check` "has never succeeded" after RFC-0.31-002 made it green, and for naming E-037's "two surviving instances" after E-037 closed. Both times the stale part was **live state restated here instead of cited**: which job is green, what is pinned, which errata are open. Checked across the document: of twenty rows, T20 was the only one carrying erratum numbers (E-037 ×2, E-041) or CI state, and the only one holding a criterion-8 correction. It now states the defence durably and points at the limitation set for anything that moves, so a third correction of the same kind should not be possible.*

*Corrected again at the 0.41.0 cut — **a third time, and of exactly the kind the sentence above said should not be possible.** The artefact count was live state restated here rather than cited: it read "29 service prebuilts (30 artefacts)" while the tree held 33 and 34. Pointing at the limitation set covered which errata are open and which job is green; it did not cover a **number**. The count is now stated with what makes it true — that `cargo xtask build` regenerates all 34 — and the defence's dependence on the pinned release profile is stated here rather than left implicit, because E-107 showed the comparison's value rests on it.*

---

### The presentation boundary (T21–T23, RFC-0.34-005)

*Added 2026-10-13. E-060: the component that receives every operator-facing
byte, and that RFC-0.33-002's archetype **A4** names as something a person
depends on, had never been analysed as a boundary. T17's own residual
already named the class it falls into; these three entries put it in the
model rather than leaving it implied.*

**What configuration this covers, and what it does not (§B).** Today, shipped,
a presentation (`proxy-text`, `proxy-braille`) is a task on the **same node**,
spawned from the same init image, holding a kernel-issued capability like any
other service. It is "in the TCB" in exactly the sense every other same-node
service already is: the kernel attests its identity, and nothing beyond that
identity is trusted — T17's own residual already establishes that a
correctly identified sender's payload is not. A compromised presentation is
not a new adversary capability; it is **C-NODE-EXEC**, the same class that
already covers compromising any other task, applied to this one. **What this
amendment does not cover: a presentation running on a separate or personal
device.** RFC-0.33-002 names that as a future direction and does not decide
it; if it is ever built, the channel between the node and that device —
authentication, replay, confidentiality, device identity — is a materially
different boundary from a same-node task, and is its own amendment, not a
thin extension of these three entries. **No assistive presentation on a
separate or personal device may be described as meeting this model until
that amendment exists** (E-060's own closing condition, carried forward
rather than met).

---

### T21 — Presentation payload forgery (the authority-claim instance)

**Adversary:** C-NODE-EXEC  
**Defence:** RFC-0.34-004 (closes E-059). A presentation's `DISPATCH_ACTION`
return leg used to carry the rights it claimed to hold as an ordinary IPC
payload word, and `semantic-stream` authorised against that word under a
comment asserting it was kernel-verified — it was, on the presentation's own
side, and not on the receiving one. The payload word is now never read: the
receiver's decision comes from the kernel-attested sender's own compiled-in
policy row (`CapRights::PROXY_TEXT_DEMO` for `proxy-text`, `0` for every
presentation that has never held a dispatch capability), the same value
`spawn.rs` installs, read from one declaration rather than two hand-kept
ones. Demonstrated: a forged claim (`0xFFFFFFFF`, every right there is) is
refused every run, in a committed tier (`semantic-liar`) a presentation
installed with no dispatch capability at all exercises against a dedicated
test action. **Instance of T17's adjacent class:** yes — a correctly
identified sender (the presentation) whose payload (the claimed rights) was
not what it was trusted to be.  
**Residual:** A dispatched action executes nothing yet (RFC-0.34-004 D6;
RFC-0.33-002 §C's input path is unbuilt). This defence has therefore not yet
been tested against a real stake — a capability-gated effect a forged claim
could actually obtain. It must be re-examined, not assumed to still hold
unchanged, the day an input path is built.

---

### T22 — An absent or crashed presentation stalls the node's narration

**Adversary:** C-NODE-EXEC  
**Defence:** RFC-0.34-001 (closes E-058). `semantic-stream` used to forward
each published envelope to a presentation with a blocking call before
replying to the publisher, so an absent or crashed presentation stalled
every publisher behind it — measured at 314 → 124 output lines with
`proxy-text` never started. The stream now never initiates a blocking IPC to
a presentation at all: each presentation **asks** for its next message and
is answered by **reply** — the one IPC that never blocks its issuer — and is
woken through an endpoint of its own when something new arrives. Demonstrated
in two committed tiers: `semantic-absent` (a presentation that never starts;
the node reaches its last phase, with the surviving presentation
still rendering) and `semantic-crash` (a test-only presentation that
registers, is woken, and faults on its first message; twelve subsequent
publishes are all answered). **Not an instance of T17's adjacent class** —
this is an availability property of the fan-out mechanism, not a decision
about a sender's payload.  
**Residual, named rather than left in `v1-limitations.md` alone:**
(a) a presentation that is alive but never asks again is not detected as
dead — there is no wall-clock timer, only the stream's own call activity to
count, and one with nothing queued is idle by design and never reported;
(b) a presentation that faults in the two instructions between being told
"parked" and reaching its next receive still blocks the stream on the
following wake — the one place the stream can wait on one, and it is code
this project wrote;
(c) envelopes queued past an 8 KiB bound are dropped, newest first, and the
gap is reported on the node's own console line, **not through the
presentation itself** — a person reading only one presentation's output is
not told something was skipped;
(d) nothing restarts a stuck presentation;
(e) a rendered line over the kernel's 160-byte console-line bound is split
— visibly, since E-062's close (`[cont]` marks each half) rather than
silently — but the bound itself is unchanged, and nothing stops a longer
title or description from being the first committed line to cross it.

---

### T23 — A compromised presentation shows false state to the attending operator

**Adversary:** C-NODE-EXEC — reused, not a new class (§D). A presentation is
a task like any other; running malicious code as it is already inside the
capability "execute arbitrary code on one node", the same one that already
covers every other service. What is new is not the adversary — it is the
**victim**: every other entry in this model defends the node against a
sender, or the fleet against a node; this is the first entry whose receiver
is a person, with the archetype that makes this matter named explicitly
(**A4**, `v1-direction.md`: an operator who reads the node's state, warnings
and offered actions through a presentation instead of a screen).  
**Defence:** None.  
**Residual, named rather than asserted away:** nothing lets the attending
operator cross-check what a presentation shows against the node's own
authoritative record. The audit ring (T16) records security-relevant events,
but nothing surfaces it to an operator through a channel independent of the
presentation they are already reading — if that presentation is compromised,
it can render anything regardless of what it decoded, and the operator has
no second source. This is also why the excluded configuration above (a
presentation on a separate or personal device) cannot be called safe without
its own amendment: the same question — can what a person is shown be trusted
— only gets harder once the presentation is no longer even on the node whose
state it claims to report.

---

## Out-of-scope threats (v1.0 explicitly does NOT defend against)

| Code | Threat | Rationale |
|------|--------|-----------|
| OS1 | TrustAnchorRoot compromise + node filesystem write | Irrecoverable; re-provision physically |
| OS2 | Compromise of build environment before signing | Supply-chain hygiene is operator responsibility |
| OS3 | Cryptographic break of Ed25519 (CRQC) | Post-quantum hybrid is research track |
| OS4 | Byzantine fault from > 0 cooperating malicious nodes | BFT deferred post-v1.0 |
| OS5 | Persistent physical adversary with anti-tamper bypass | Anti-tamper is hardware-side |
| OS6 | Side-channel attacks (timing, power, EM) | Primitives have mitigations; no defence claimed |
| OS7 | Malicious insider with TrustAnchorRoot access | Organisational control, not technical |
| OS8 | Covert channel via audit-ring timing | Possible; unmitigated at v1.0 |

---

## Operator obligations

1. **Key custody:** TrustAnchorRoot on offline cold-storage; rotation procedure per RFC-v0.13-003.
2. **Physical security:** Nodes meeting A3 archetype require physical tamper evidence.
3. **Build environment hygiene:** Clean CI environments; reproducible builds verified.
4. **Audit monitoring:** Review Trust Report at each release cycle.
5. **Re-attestation cadence:** Schedule per RFC-v0.13-004 §2.4.
6. **Incident response:** Follow RFC-v0.13-003/005 playbooks.

---

*Gate: `cargo xtask consistency-check threat-model` verifies that every `T<n>` cites at least one RFC resolving to a file in `rfcs/done/`, that every well-formed citation resolves, that the `T<n>` and `OS<n>` numberings are complete, and that `standards-mapping.md`'s in-scope count agrees with this document. **Built in 0.44 (E-027).** Until then this line named `ci-threat-model-check`, **a gate that did not exist** — the same claim the v0.9–v0.15 handoff made, in a second document, which E-027 did not record because it was scoped to the first.*
