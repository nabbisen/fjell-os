# Fjell OS — Operator Recovery Guide

*Governed by RFC-v0.15-004.*

> **Do not rely on §3.2 to §3.6 in an incident (E-179).** They tell you to run
> `cargo xtask fleet …` and `cargo xtask key revoke`. **Those commands do not exist**, and no node
> prints the `FLEET.*` and `BUNDLE.*` lines they describe. §3.1's `FJELL-BOOT-FAIL` lines are printed by no
> node either. §3.7's quarantine and re-enrolment steps use the same missing commands. The two playbooks named at the
> end of this page are not in the repository.
>
> **§3.8, the state store, describes what a node really does.** The rest is to be
> corrected by RFC-0.57-002, before `0.57.0`.

---

## Quick-start triage

```
A node is not booting           → §3.1  Boot failures
A bundle deployment failed      → §3.2  Rollout failures
A node has been quarantined     → §3.3  Node quarantine
The coordinator is down         → §3.4  Coordinator loss
A key is compromised            → §3.5  Key compromise
The fleet is partitioned        → §3.6  Partition handling
Audit storage is corrupted      → §3.7  Local audit recovery
A node refuses its store        → §3.8  State store refused or degraded
None of the above               → §4    General diagnostic flow
```

---

## §3.1 Boot failures

**Symptoms:** No serial output after firmware banner, or:
```
FJELL-BOOT-FAIL: DTB R4 <mmio_address>
FJELL-BOOT-FAIL: DTB R1_BAD_MAGIC
FJELL-BOOT-FAIL: DTB R6_NO_IRQCTRL
```

**Diagnosis:**
```bash
# Capture serial log
screen /dev/ttyUSB0 115200
```

| Diagnostic | Cause | Resolution |
|------------|-------|------------|
| No output | Image not loaded | Re-flash SD card per RFC-v0.12-005 |
| `FJELL-BOOT-FAIL: DTB R4` | Required device missing from DTB | Update `board-profile.toml` or firmware |
| `FJELL-BOOT-FAIL: DTB R1` | Wrong firmware version | Flash OpenSBI ≥ 1.5 |
| `FJELL-BOOT-FAIL: DTB R6` | No PLIC node in DTB | Update board profile; file issue with board_digest |
| Boots to `init: ready` then hangs | Service spawn failure | Capture audit ring; check `service-manager` |

---

## §3.2 Rollout failures

**Symptoms:**
```
FLEET.ROLLOUT_PAUSED { failures=3, total=10, threshold=10 }
BUNDLE.ROLLBACK_TRIGGERED { reason_code=2 }
```

**Diagnosis:**
```bash
cargo xtask fleet rollout status --plan-id <id>
cargo xtask fleet rollout logs   --plan-id <id> --node <bad-node>
```

**Recovery:**
1. If `reason_code=2` (health-check timeout): examine service logs for `BUNDLE_HEALTH:FAILED`.
2. Fix root cause in the bundle or service, build and publish new version.
3. Resume rollout:
```bash
cargo xtask fleet rollout rollback --plan-id <id>
# or if investigating:
cargo xtask fleet rollout pause --plan-id <id>
```

---

## §3.3 Node quarantine

**Symptoms:**
```
FLEET.NODE_QUARANTINED { node_id=<id> }
SECURITY.ATTEST_REPLAY_REFUSED
```

**Diagnosis:**
```bash
cargo xtask fleet quarantine status --node <id>
```

**Recovery (key rotation, if attestation key compromised):**
```bash
cargo xtask fleet re-enrol --node <id>
# Generates new attestation key, distributes via ReconcileManifest
```

**Recovery (false positive):**
```bash
# If the quarantine was triggered incorrectly:
cargo xtask fleet quarantine lift --node <id>
# Emits FLEET.QUARANTINE_LIFTED audit record
```

---

## §3.4 Coordinator loss (DR1)

**Symptoms:** All members show `Partitioned, no coordinator`.

**Prerequisites:** `TrustAnchorRoot` key available offline.

**Recovery:**
```bash
# Identify surviving members
cargo xtask fleet status

# Promote a surviving member to coordinator
# (requires TrustAnchorRoot passphrase)
cargo xtask fleet promote --node <surviving-node-id>
# Expected: FLEET.COORDINATOR_PROMOTED audit record on all surviving nodes
```

**Verification:**
```bash
cargo xtask fleet status
# Expected: coordinator = <new-node-id>, state = Healthy
```

---

## §3.5 Key compromise (DR2 + DR5)

Follow the playbook in `docs/src/operations/key-compromise.md` (RFC-v0.13-003).

Quick reference:

```bash
# Revoke the compromised key
cargo xtask key revoke --key-id <hex16> --reason compromised

# Generate and distribute replacement
cargo xtask key gen    --epoch <N+1> --out replacement.key
cargo xtask fleet reattest --trigger rotation
```

---

## §3.6 Partition handling

**Symptoms:** Coordinator shows `FLEET.PARTITION_DETECTED`.

**Diagnostic:**
```bash
cargo xtask fleet status
# Shows: state=Partitioned, partitioned_since=<ns>
```

**Recovery (link restored automatically):**
The coordinator initiates reconciliation when link is restored.
Monitor with:
```bash
cargo xtask fleet status --watch
# Expected progression: Suspect → Partitioned → Reconciling → Healthy
```

**Recovery (manual reconcile if link restoration does not trigger):**
```bash
cargo xtask fleet reconcile --force
```

---

## §3.7 Local audit storage corruption (DR5)

**Symptoms:**
```
CONSISTENCY.SUMMARY_REJECTED { check=SyncSeqRegression }
```

**Diagnosis:**
```bash
cargo run -p fjell-summary-check -- \
    --seq <new> --epoch 1 --boot 1 --lifecycle 4 \
    --prev-seq <prev> --known-bundle <hex32>
# Identifies which consistency check is failing
```

**Recovery:**
```bash
# Quarantine the node; collect evidence
cargo xtask fleet quarantine --node <id>

# After investigation, re-enrol with fresh state
cargo xtask fleet re-enrol --node <id>
```

---

## §3.8 State store refused or degraded (since 0.54)

At every boot `init` prints what it found, as `store:` lines ending in
`store: verdict: …`.

**A refused node** has a store it will not write over:
```
store: verdict: UNRECOVERABLE
NEG:STORE:UNRECOVERABLE_REFUSED:PASS
M6: store UNREADABLE: not formatted, boot halted
```
The `store:` line above the verdict says why. Where it reads *one declares a
version or layout this reader does not use*, the disk was written for another
version of the store: this build neither reads nor writes it.

**The last line of the log is not the verdict.** Only `init` stops: services
started before it keep running and keep printing, including lines ending
`:PASS`. The signature is the refusal line above, **with no**
`M6: persistent store and upgrade foundation ready` **and no** `TEST:M7` line.

**Recovery:** capture the serial log and take an image of the disk first. Nothing
in Fjell repairs a store. A node returns to service only on a disk it may
format, which loses the old store: a blank disk is one.

**A degraded node** boots normally and says
`M6: existing store kept: DEGRADED`. Nothing repairs it, and it will say so on
every boot. If its remaining superblock mirror fails, the next boot refuses.

---

## §4 General diagnostic flow

1. **Collect:** `cargo xtask trust-report`
2. **Inspect §6** (CI evidence): is the test gate green?
3. **Inspect §5** (unsafe inventory): is `missing_comment = 0`?
4. **Inspect §1** (capability inventory): are caps as expected?
5. If `cargo xtask fleet status` shows anything other than `Healthy`, jump to §3.

---

## Failure modes catalogue

| Symptom | Section | Severity | Est. MTTR |
|---------|---------|----------|-----------|
| `FJELL-BOOT-FAIL: DTB` | §3.1 | High | 15 min |
| `BUNDLE_HEALTH:FAILED` | §3.2 | Medium | 30 min |
| `FLEET.ROLLOUT_PAUSED` | §3.2 | Medium | 1 hr |
| `FLEET.NODE_QUARANTINED` | §3.3 | High | 1–2 hr |
| `Partitioned, no coordinator` | §3.4 | Critical | 30 min |
| `SECURITY.ATTEST_REPLAY_REFUSED` | §3.3+§3.5 | High | per playbook |
| `CONSISTENCY.SUMMARY_REJECTED` | §3.7 | Low | 1–2 hr |
| `M6: store UNREADABLE` | §3.8 | High | manual |
| `M6: existing store kept: DEGRADED` | §3.8 | Medium | no repair path |
| `FLEET.PARTITION_DETECTED` | §3.6 | Medium | auto |

---

*Full DR scenarios (DR1–DR8): `docs/src/operations/disaster-recovery.md` (RFC-v0.13-005).*
*Key compromise playbook: `docs/src/operations/key-compromise.md` (RFC-v0.13-003).*
