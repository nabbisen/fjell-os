# ADR-0.55-001 — No In-Image Authority to Destroy the State Store

**Status:** Accepted
**Date:** 2026-12-05 (0.55, RFC-0.55-001 D8)
**Records a deliberate absence.** Most ADRs record something built. This one records something
**not** built, and why, so that the next person to meet the gap declines it once instead of closing it
with a flag in good faith.

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** the decision: the one path to `format` needs a `FormatPermit` whose only constructor is `from_recovery`, which exists only for a verdict that permits it; on `Unrecoverable` the node refuses and halts. **The reachability claim is held by a test for both permits now**: `the_format_permit_is_made_in_one_place` (`store_boot/tests.rs`) beside `the_create_permit_is_made_in_one_place` (`boot_control/tests.rs`).
> - **Never built:** prerequisites 2 to 4.
> - **Changed since:** *"nothing withholds the capability"* is true of the endpoint and no longer of the sectors: since 0.56 `storaged`'s `WRITE_POLICY` lets `init` write five sectors and `bootctl` two, and refuses every other (the first Amendment's *"reaches any LBA"* is the 0.55 state). The mutation that the page names is RFC-0.55-001's, about `CreatePermit`; for `FormatPermit` the single-constructor test above is the standing guard.
> - **Current:** [Storage](../external-design/storage.md), [recovery guide](../operations/recovery-guide.md).

## Context

A format of the state store destroys its superblock mirrors and the head of its append-only log. Since
0.54 the boot reads before it writes and formats **only** on a verdict whose `may_format()` is true
(RFC-0.54-001 D1-D3, Amendments 1 and 2): `NothingToKeep`, which requires that no mirror is valid, no
read failed, the log's first sector is entirely zero, and no mirror declares a version or layout this
reader does not use. On `Unrecoverable` the node **refuses**: nothing is written and the boot halts.
That refusal is the owner's ruling, made 2026-12-03, and its operational cost was accepted and named.

**The authority to write those sectors already exists inside the image.** `fjell-init` holds a
`storaged` endpoint (slot 2 in `main.rs`) and a `storaged_write(ep, lba, data)` helper
(in `main.rs`) that reaches any LBA. Nothing withholds the *capability*; what withholds the *outcome*
is that there is exactly one path to `format`, and it cannot be entered without a `FormatPermit`,
whose only constructor is `FormatPermit::from_recovery` and which exists only when the verdict permits
(`store_boot.rs`). **So the absence this ADR records is a property of control flow, not of
capability** — which is precisely why it must be written down and tested rather than assumed.

Three facts set the stakes:

* **The deployment model is a remotely managed fleet.** The tree carries a coordinator,
  attestation with key epochs, a trust-anchor root, signed bundles, A/B upgrade slots and
  a disaster-recovery playbook set. No validated hardware deployment exists yet (**E-004**, tracked
  for v1.1), so designing around that absence would be designing for the scaffolding.
* **A refused store is the one failure whose *return to service* requires an act at the hardware.**
  `operations/recovery-guide.md` §3.8 says it plainly: *"Nothing in Fjell repairs a store. A node
  returns to service only on a disk it may format, which loses the old store: a blank disk is one."*
  The pre-service-plane cases are physical too — no serial output, a bad DTB, the
  wrong firmware. §3.8 is the case where a node **boots, runs its service plane and can be reached**,
  and still cannot be returned to service remotely.
* **The system cannot currently account for such an act.** `auditd` renders to the console and
  persists nothing (**E-156**); RFC 041's `AuditPersistRecord` and `AuditLogHeader` have zero
  producers; and the sink that format was designed for is **the store's own log** — so a record of a
  store's destruction would be written into the thing being destroyed. The region that *does* survive
  a format is the boot-control block at LBAs 1-64, outside the store's span — and it is itself
  overwritten with a constant on every boot and has no `decode` (**E-157**, the subject of
  RFC-0.55-001).

## Decision

**No component of the running image may be caused, by any input it can receive, to format a state
store that the recovery policy did not judge formattable. No host-side tool writes to a node's store
either.**

1. `FormatPermit`'s only constructor remains `from_recovery`, and `may_format()` remains the only
   authority. The permit type exists so that there is exactly **one** way to obtain it.
2. No new right, boot flag, kernel command-line argument, console prompt, configuration key, IPC
   opcode, environment value or build feature grants formatting.
3. The refusal on `Unrecoverable` remains a refusal, with its cost named: **a node in the field with
   an unreadable store does not come up by itself and needs attention.**
4. A **read-only** forensic instrument is permitted and encouraged (RFC-0.55-002 item B). It grants no
   authority, writes nothing, and prints no recommendation.
5. This absence is lifted only by the four prerequisites below, in order, and by a later ADR that
   replaces this one.

### The shortcuts, refused once, with reasons

| Shortcut | Why it is refused |
|---|---|
| A boot flag or kernel command-line argument | an input the node receives is an input whoever reaches its console or its device tree supplies; and the blast radius of a flag is the whole store |
| `--force` on a host-side tool | **fitting a blank disk already serves the legitimate case**, so a destructive host command buys convenience and nothing else — and a convenience in a recovery path becomes the permanent answer |
| A second `FormatPermit` constructor | the type's entire value is that one path exists. Two paths make it documentation |
| Auto-format on `Unrecoverable` | destroys the only copy of the evidence at the moment someone needs it. Refused by the owner, 2026-12-03 |
| An interactive console prompt | authority derived from physical presence: unauthenticated, unattested, unaudited — and unavailable on the fleet this system is for |
| A broad new right (`STORE_ADMIN` or similar) | a right that permits destruction, granted at boot and held for the life of the node. The narrow-rights work of 0.42-0.48 exists to prevent exactly this shape |
| Retry, then format on the second attempt | a format on the second attempt is a format on the first attempt with extra steps |
| "Format if the disk looks blank", decided at the call site | two computations of one decision (**E-146**'s family), and Amendment 2 settled that *looks blank* is not *is nothing*: a sector that declares another version declares something |

## Consequences

* **A refused node needs attention, and no remote path exists yet.** This is the accepted cost, not an
  oversight. `recovery-guide.md` §3.8 is the operator-facing statement of it.
* **The claim is a reachability claim, so it needs a test to stay true.** Because the LBA-write
  authority is present in the image, "no in-image authority" means *no reachable path reaches
  `format` without a permit*. That is the kind of property that decays silently under refactoring,
  which is why RFC-0.55-001's gated negative tier and its mutation *"make the creation token
  constructible outside the verdict"* are part of this decision rather than decoration.
* **It does not constrain a compromised kernel.** ADR-0010's standing limit applies: a compromised
  kernel can forge any measurement and reach any sector. This decision is about the service plane and
  `init`'s control flow.
* **§3.8 already asks the operator to take a disk image, and nothing could read one.** The read
  existed only inside a test fixture (`staged_disk::prove`, private, and only over images the harness
  had just written). RFC-0.55-002 item B makes that a read-only instrument over both on-disk
  structures — which is the half of recovery that is permanently correct, as against the half this ADR
  refuses.

## What would lift this, and in what order

The end state: **a refused node is recovered remotely, by an authority that does not live in the image
that failed, and the act is provable afterwards.** Four prerequisites, in order, each needing the one
before it:

1. **A durable structure that survives the event.** The boot-control region survives a format; ~~it does
   not yet survive a boot~~ — **met 2026-12-05 by RFC-0.55-001** (see the amendment below). It now survives
   a boot: the boot reads both mirrors and writes a fresh block only when both are damaged.
2. **A record of a consequential event in it**, outside the store's span, so the account of a
   destruction is not destroyed with its subject. **Blocked on write-back**, which RFC-0.55-001
   deliberately did not build (its A1-2): the region can now be read and preserved, and nothing yet
   *writes* a record into it, so there is a structure to hold an account and no way to put one there.
   Write-back is owed its own RFC and is unscheduled. *(Write-back exists since 0.56, RFC-0.55-003; the
   record does not. See the 0.56 amendment below.)*
3. **A single-use, node-bound, epoch-bound authorisation** verified against the existing trust anchor.
   The key epochs, the anchor and the signing machinery exist; a grant that cannot be replayed to
   another node or reused later does not. *An authorisation whose use cannot be proved is not yet
   worth having — which is why 3 follows 1 and 2 rather than leading.*
4. **The authority held by a measured, attested recovery slot**, not by the running image. This
   **relocates** the destructive power rather than removing it, and that is the correct decomposition:
   the power must exist somewhere for a fleet to be recoverable at all, and a separate measured image
   is how its use is made visible.

Then the format operation itself, which is the smallest part.

## Security Boundary Impact

The security claim this supports is narrow and worth stating exactly: **a running Fjell node cannot be
made to destroy its own persisted state by anything it is told.** Not by a message, not by a
configuration, not by an operator at its console. It will destroy that state only when the policy that
read it says there is nothing there to keep.

What it does not claim: resistance to a compromised kernel (ADR-0010); resistance to someone who can
write the disk directly, which no software property can provide; or that the state is *recoverable* —
a `Degraded` store stays degraded and nothing repairs it.

**Until prerequisite 2 exists, an authorised format could not be accounted for afterwards** — and that
is the reason the authority is absent rather than merely narrow. The ordering is the security
argument, not a schedule.

## Deferred Work

* Prerequisites **2-4** above; 1 was met at 0.55 by RFC-0.55-001. 2-4 are unscheduled and need their own
  ADR, which replaces this one rather than amending it. ~~2 is additionally blocked on write-back.~~ *(Lifted
  at 0.56.)*
* RFC 041's audit persistence — **E-156**, ACCEPTED, unscheduled.
* ~~Write-back for the boot-control block: nothing carries a try, a confirmation or a rollback into the next
  boot's block (RFC-0.55-001 A1-2). This is what prerequisite 2 waits on, and it is unscheduled.~~ *(Done at 0.56
  by RFC-0.55-003.)*
* The boot-control block's read-before-write was **E-157**, closed 2026-12-05 by RFC-0.55-001.
* Hardware-rooted trust and remote attestation, which prerequisite 4 depends on — **E-004**, v1.1.

## Related ADRs and RFCs

* **ADR-0007** — Append-Only State Store, and its amendments at 0.53 and 0.54, which define what a
  format destroys and when it is permitted.
* **ADR-0009** — A/B Boot Control and Health Confirmation, whose region is prerequisite 1's subject.
* **ADR-0010** — Local Evidence and Recovery, whose *"prevent the evidence from being silently
  dropped"* is prerequisite 2 stated as a responsibility.
* **ADR-0011** — Development-Grade Crypto Before Hardware Trust, which prerequisite 3 inherits.
* **RFC-0.54-001** — the boot reads the store before it formats it; D1-D3 and Amendments 1-2.
* **RFC-0.55-001** — prerequisite 1; its D8 is this ADR's decision in requirement form.
* **RFC-0.55-002** — item B, the read-only instrument this decision permits.
* `docs/src/operations/recovery-guide.md` §3.8 — the operator-facing consequence.

## Replacement

**This ADR is replaced, not edited, if the decision changes.** A consequence that becomes true — a
prerequisite landing, a refusal narrowing — is recorded as a dated `## Amended at …` section, as
ADR-0007 does. A decision to grant the authority is a **new ADR** that supersedes this one and says
which of the four prerequisites it rests on.

---

## Amended at 0.55 (RFC-0.55-001 implementation) — where the write authority sits

*Appended and dated. The decision is unchanged.*

The `storaged_write` helper that *Context* cites in `main.rs` had one caller left, the boot-control writes, and went with them. The
authority it stood for is as it was: `fjell-init` holds the `storaged` endpoint, and `fjell_init::store_boot::write_sector` over it
reaches any LBA. The boot-control writes are now `fjell_init::boot_control`'s, behind a `CreatePermit`.

## Amended at 0.55, 2026-12-05 (RFC-0.55-001 round-2 review) — prerequisite 1 is met

*Appended and dated. The decision is unchanged, and no prerequisite is lifted: this records one of the four
becoming true, which is what this ADR said would have to happen in order.*

**Prerequisite 1 is met.** The boot-control region now survives a boot. RFC-0.55-001 gave it a `decode`,
made the boot read both mirrors before writing either, and confined a fresh block to the case where both
are damaged — behind a permit constructible only from that selection. Six QEMU tiers hold it, including a
two-boot run in which the block written by the first boot is the block the second boot selects.

**What this does not change.** The absence this ADR records stands exactly as written: there is still no
in-image authority to destroy the state store, `FormatPermit::from_recovery` is still the only constructor,
and all eight refused shortcuts are still refused. Prerequisite 1 was the *first* of four, and the one most
likely to be mistaken for the whole: a structure that survives is not a record, and **prerequisite 2 cannot
begin until something can write to that structure**, which RFC-0.55-001 deliberately left out (A1-2). The
gap between *the region is durable* and *a destruction can be accounted for* is three prerequisites wide.

## Amended at 0.56 (RFC-0.55-003) — the region can be written, and prerequisite 2 is still not met

*Appended and dated. The decision is unchanged, and no prerequisite is lifted.*

`bootctl` now writes the boot-control block back, so what blocked prerequisite 2 is gone. **Prerequisite 2 itself
is not met:** the block has no field for the account of a consequential event, and nothing writes one. RFC-0.55-003
left that out by name. The write authority it added is confined to LBA 1 and LBA 33 by `storaged`, on the image id
the kernel attests, so it cannot reach the state store, and the absence this ADR records stands as written.
