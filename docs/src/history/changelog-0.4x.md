# CHANGELOG — 0.4x

**Status:** Historical — the CHANGELOG sections of the 0.4x releases, retired from `CHANGELOG.md` when they left its window (`docs/src/releasing/v0-release-cycle.md`). Kept for the record, newest first, word for word as they were. A version that has a release record links to it; a version with no release record has no link here.

---

## [0.46.0] — 2026-11-21 — The kernel stops taking its most privileged client's word for it

Three lines, four small items, **three errata closed** (**E-011**, **E-110**, **E-125**) and one
filed (**E-125**, filed and closed inside the milestone). `consistency-check` is **25 subchecks**
(23 at 0.45.0). The ABI moved **+21 items**, 524 → 545. The register stands at **124 entries, 7
accepted, 0 open** — the fewest accepted limitations this project has carried.

**0.45 made `sys_cap_install` run, and in doing so put `cap-broker` inside the kernel's trust
boundary in three places at once** — it installed a capability to an object the broker merely named,
revoked a lease the broker merely named, and handed out a lease per grant *request* from a 32-slot
table that never recycled. **0.46 takes those three bounds back.** Each line is the kernel asking a
question it already had the means to ask.

**There is no security advisory.** The kernel has never been distributed as a runnable artefact and
the product has not been placed on the market.

Four statements follow, each a case where what shipped is narrower or different from the obvious
reading:

1. **A lease is revoked by its owner — and the exception is *less* authority than before.**
   `sys_lease_revoke` already validated a capability's *scope* against the lease, but **all four
   `LeaseAdmin` grants carry `ObjectScope::Any`**, necessarily, because the leases they revoke are
   created at runtime and cannot be named in a spawn-time grant. So the bound existed and was
   unusable for the only case that mattered, and the broker's own predicate was all that stood
   between a caller and any lease in the system. The kernel now asks **ownership**. One named
   exception exists because an owner blocked on its own leased capability **cannot** revoke it — only
   a non-owner can wake it — so `LEASE_REVOKE_ANY` (bit 32, in neither rights aggregate) is held by
   `neg-test` alone, on a capability carrying nothing else, `init` getting none. **Four images could
   already revoke any lease; now one can**, and `capability-topology` counts the holders.
2. **Lease slots are recycled, and the measured denial of service needed a second bound to close.**
   A boot could create 32 leases ever. **Recycling alone would not have fixed the reachable case:**
   the demonstration looped *request → **drop** the capability*, and dropping a capability does not
   touch its lease, so all 26 leases stayed `Active` and a recycler of revoked slots would have
   reclaimed none of them. **A per-owner quota is what closes it** — 16 of 32, refused with
   `LeaseQuotaExceeded`, **distinct from `LeaseTableFull`** because *the system is out* and *this
   owner is out* are different answers. Reclamation is deliberately **lazy**: a capability bound to a
   just-revoked lease must still answer `LeaseRevoked`, and an eager reclaim would race the next
   allocation.
3. **An installer derives what it confers, and the signature got shorter.** The installer used to
   name an **integer** and the kernel built a capability to it — shown at 0.45's follow-ups by asking
   for `configd`'s endpoint, which installed successfully. Now the call names a **source capability
   the installer holds**, and `kind` and `object` are read from it: `sys_cap_install` went from
   **five arguments to four**, the five-argument syscall wrapper was deleted, and a forged object is
   **unrepresentable** rather than rejected. **The price is stated, not hidden:** *holding is
   authority.* The broker can now send to the one endpoint it brokers, and a rule that ever conferred
   `RECV` on a service endpoint would require it to hold `RECV` there — so the reviewed
   `BROKERED_ENDPOINTS` table is **the only way a rule acquires a source**.
4. **The scope of a scan is one function now, not a name list — and that closed an erratum the
   project had already closed once.** `fjell-mmio-audit` reported `total MMIO sites` as a repository
   figure while walking scratch checkouts: **41 real sites against a recorded 449**. **E-025 had
   diagnosed exactly this family in two sibling tools, named it in its own words, fixed the two it
   enumerated and closed** — and a fourth tool carried it for seventeen milestones. The population
   turned out wider than the architect's own handoff claimed: two more tools held identical
   three-name lists, and one header read *"verified equivalent to `git ls-files` against the current
   tree"*, a one-time check stated as a property. Scope is now `tools/fjell-repo-scope`, and the
   **`repo-scope`** subcheck derives its own population, fails on an unclassified walker **or a stale
   classification**, and retired its own entry when a tool was migrated.

**What still does not hold, in the same breath.**

- **The broker now holds the authority it delegates** (limitations row 26). That is the point and the
  price: it is no longer a policy oracle fabricating capabilities from integers, and the set it holds
  is a hand-reviewed table. The kernel cannot express *hold for delegation only* — a `DELEGATE_ONLY`
  right would be the clean form and is **not** taken, because enforcing a negative right needs a
  single funnel for capability checks and there is none.
- **The MMIO figures in release records before 0.45.0 are wrong and cannot be corrected** (row 27).
  This project does not rewrite released records, by the rule that forbids moving a tag.
- **There is still no working network.** A test environment presents a device and the driver reports
  what it read, and nothing above discovery works: no packet is sent or received, `sys_net_recv`
  exists nowhere, and the virtqueue logic is not linked into the image.
- **Two RFCs still say `Implemented` where the work has not shipped**, named by `rfc-evidence` on
  every run. Their disposition is blocked on a lifecycle question **RFC 000 cannot answer**: it
  defines neither `Implemented-with-Errata`, carried by 12 RFCs, nor `Closed`.

**Also in 0.46.0.** `endpoint-envelope`, the 24th subcheck, compares the install envelope against the
broker's own policy table and the host mirror — the union was spelled out in five places across three
crates with nothing comparing them, and **the mirror had already drifted to 16 of 31 rules**. A dead
duplicate `EndpointTable` is deleted. **E-011 closed late and the entry says so**: 0.45-002 had
resolved both halves of its claim and 0.45 only narrowed it, which was found by re-reading the claim
rather than the summary of it. The Verus lease model gained a `recycle` transition and *the
obligation the epoch cannot carry* — **11 verified against 5** — and was shown non-vacuous.

## [0.45.0] — 2026-11-19 — A status that says `Implemented` now has to show it

Three lines, one small item, **one erratum closed** (**E-123**) and none filed.
`consistency-check` is **23 subchecks**. The ABI net movement is **+14 items**, 510 → 524. The test
suite is **35 tiers**, up from 33: `net` and `net-absent` are new. The errata register stands at
**123 entries, 9 accepted, 0 open**.

**0.44 took the surfaces that had no comparer. 0.45 turned that question on the project's own
record** — three RFCs in `rfcs/done/` said `Implemented` where the work had not shipped, and
nothing in the tree could tell. One of the three is now true because the work was done; the other
two are reported by name on every run, by an instrument that did not exist.

**There is no security advisory.** The kernel has never been distributed as a runnable artefact and
the product has not been placed on the market.

Four statements follow, each a case where what shipped is narrower or different from the obvious
reading:

1. **`sys_cap_install` runs, and it has no target argument.** RFC 056 specified a `target_task_id`
   and marked itself `Implemented`; the syscall had **no dispatch arm**, so every call failed with
   `UnknownSyscall` (**E-123**). It is dispatched now — and the parameter was **deleted rather than
   validated**. The capability goes to the caller of the installer's pending reply edge, read
   without consuming it, so a forged or stale target is *unrepresentable* rather than rejected. The
   kernel bounds the kind (`Endpoint` only), the rights (inside the installer's envelope, and never
   the install right itself), the target, the lease (the installer's own, so revoking it kills the
   capability — `BROKER-004`, until now a requirement **defined nowhere**), and the object (never
   endpoint 0, always an allocated endpoint). **What it still does not bound is *which* allocated
   endpoint**: the installer fabricates from an integer rather than deriving a capability it holds.
   That is limitations row 26 and a 0.46 property, and the `audit` tier now asserts which object was
   installed so the gap is at least visible.
2. **An `Implemented` RFC must now cite evidence that resolves — and the gate says what it does not
   cover.** `rfc-evidence` requires an `**Evidence:**` line on any RFC from 0.45 on, with citations
   that resolve against committed artefacts: a syscall that is declared **and dispatched**, a marker
   that is a line of a profile's committed rendering, a non-empty file inside the repository, a
   named `#[test]`. `cargo xtask rfc promote` refuses the move to `done/` by calling the gate's own
   predicate, not a second parser. **Its PASS line states its own limits in words** — the 227
   pre-0.45 RFCs it does not cover, that it enforces nothing yet, its count broken down by kind with
   the weakest kind named, and the two remaining known-false statuses **by name**. An instrument
   that reports coverage it does not have is the defect this gate exists for, so it says so about
   itself.
3. **A test environment presents a network device for the first time, and the driver reports only
   what it read.** No profile had ever attached one (**E-122**), so `driver-virtio-net` was a stub
   that could not be wrong. `net` attaches a `virtio-net-device` and `net-absent` attaches none —
   each profile's committed `qemu-command.txt` is the evidence — and the driver prints **one of
   three** lines: found, absence **only after all eight transports were read**, or *cannot scan*.
   "No device" and "could not look" are different answers (**E-118** from the other side), and the
   rule is a pure host-tested predicate rather than a shape a boot has to catch. **There is still no
   working network:** nothing sends or receives a packet, and `sys_net_recv` does not exist.
4. **Measured against the RFC's own assumption, and the assumption was wrong.** RFC-0.45-001 said
   the kernel never touches the device so no logical counter should move, to be *measured and
   reported, not assumed*. Measured, it moves: **944 → 971 audit records**. Not the device — the
   **driver's own path**, which exits early when a NIC is present and reads all eight transports
   when it is not, and a different path is a different interleaving. So `audit` stays NIC-less, and
   no tier combines a network device with a tick-dependent assertion.

**What still does not hold, in the same breath.**

- **The lease table is still never recycled** (**E-110**). A revoked lease keeps its slot for the
  life of the boot, there are 32, and 0.45 makes the limit reachable from a production path for the
  first time: the broker creates one lease per grant *request*. Measured, a requester that loops
  request-then-drop is granted **26 times**, after which **every other task's** `sys_lease_create`
  fails. Deferred to 0.46 deliberately rather than rushed: making a slot reusable means bumping the
  generation, and the epoch model's safety argument currently rests on epochs alone, which is a
  formal-verification surface and not cut-week work.
- **`sys_lease_revoke` checks no ownership**, and every `LeaseAdmin` has scope `Any`. The broker now
  holds one, so the only thing bounding it from revoking any lease in the system is the broker's own
  `CAP_REVOKE` authorisation check. Before 0.45 it held none.
- **RFC 056's status became true on 2026-11-18 and was false for every day before it.** It carries a
  dated annotation naming the three ways the shipped design differs from its text — no target
  argument, an installer-owned lease, `Endpoint` only — rather than being edited to match.
- **Two RFCs still say `Implemented` where the work has not shipped** (`RFC-v0.7.3-001`,
  `RFC-v0.7.3-002`). `rfc-evidence` names them on every run; their disposition is a lifecycle
  question RFC 000 cannot answer, because it defines neither `Implemented-with-Errata` — carried by
  12 RFCs and accepted by the checker — nor `Closed`.

**Also in 0.45.0.** The build toolchain catches up, **1.98.1 → 1.100.0**, closing a gap that had
widened to two minor versions; the pin is now **level with stable, gap 0**, the first cut since
0.42.0 where it is. Six follow-up items landed after the three lines were reviewed, each from the
review rather than the plan: the install's two object bounds, the driver's decision made a pure
predicate, a citation whose marker carries whitespace now says it *cannot be cited* rather than that
it is absent, the `audit` tier's object assertion, and a vacuous scan that can no longer report an
absence it never verified. Seven pre-existing host-test warnings are gone.

## [0.44.0] — 2026-11-15 — What a declaration claims, something now compares

One line, five small items, **five errata closed** (**E-027**, **E-028**, **E-087**, **E-120**,
**E-121**), one filed (**E-122**), and a line **withdrawn before it was written**.
`consistency-check` is **22 subchecks**. The ABI net movement is −1 item: six constants left and
five arrived.

**0.43 repaired the instruments that compare a description against the thing described. 0.44 took
the surfaces that had no comparer at all** — a declared export, a claimed gate, two pointers, a
published capability — and in three of the four cases the thing that had been missing turned out to
be a *caller*, not a *reason to delete*.

**There is no security advisory.** The kernel has never been distributed as a runnable artefact and
the product has not been placed on the market.

Five statements follow, each a case where what shipped is narrower or different from the obvious
reading:

1. **The attestation can now be asked for — and "available" is not "attested".** `attestd`'s
   record was built on every boot and no *diagnostic bundle* could ask for it:
   `last_attestation_available` was documented *"permanently `false` today"* while
   `fjell-diag-format` carried a field waiting for it. `diagnosticsd` now holds a `CALL`-only
   capability and queries the digest. **But the record says very little** — a real boot reports
   `measurement=1` with every other availability bit `0` (**E-095**), and it is signed by the
   development trust provider with a zero dev key, **which authenticates nothing**. So a bundle can
   report an available attestation whose claims are nearly all placeholders. That is the truth and
   the field's own documentation says so.
2. **Two declared exports were deleted rather than implemented**, and not because nothing called
   them. `measuredd`'s and `attestd`'s chunked exports replied success having transferred nothing
   (**E-087**, **E-120**). Once the consumer was identified it wants **32 bytes** — one `Digest32`,
   which a single reply carries in four words. `0x307`–`0x309` and `0x316`–`0x318` are **retired,
   not reassigned**.
3. **A gate the project claimed for over a year now exists — and its first run found an
   unmitigated threat.** Two documents asserted a "threat-model gate"; neither a gate nor the name
   one of them used existed (**E-027**). The new subcheck derives the threat population, requires
   each to cite a *resolving* RFC in `rfcs/done/`, and cross-checks `standards-mapping.md`'s count.
   **`T23` cites none: its `Defence` reads `None.`** It is waived **by name**, only while that line
   says so, and the in-scope heading now states that it commits to *mitigating* rather than to
   *having mitigated*.
4. **The Clock gate's rights check is demonstrated for the first time.** 0.43's case proved refusal
   for *no authority* and *wrong kind* but not that the **right** is checked. `neg-test` now holds a
   `Clock` capability with **zero rights**, and the three outcomes are distinct by construction, so
   `PermissionDenied` can only be the rights check refusing. Shown red seven ways.
5. **A line was withdrawn before it was written, on an erratum's own reasoning.** 0.44-002 would
   have given `fjell-net-format`'s two layouts a schema. Neither type has **any consumer** —
   `netd` imports neither, the unlinked driver library imports neither, and one is not even
   re-exported. A schema would have been *"a file asserting coverage of bytes nobody writes"*,
   which is the class **E-073** itself refuses. Its net half stays ACCEPTED.

**What still does not hold, in the same breath.**

- **There is no working network, and no test environment has ever had one** (**E-122**, row 25).
  All three v0.4 images are non-functional, and the QEMU harness attaches only `virtio-blk-device`
  — no `-netdev`, no `virtio-net-device`, every profile's `extra_args` empty. **The owner has ruled
  the plane in view**, so that row records a present condition, not a non-goal; the milestone's
  first step is a NIC in the test environment rather than the driver.
- **Three of the measurement chain's four events are placeholders** (**E-095**), which is what
  statement 1 publishes a digest of.
- **A boot can create at most 32 leases, ever** (**E-110**), and **authority cannot be withdrawn
  from a task without ending it** (**E-093**).
- **Two documents RFC-v0.7.3-002 specified still do not exist.** E-028 closed by correcting the
  **pointers** — including one inside a `compile_error!` a developer sees on a misconfigured build
  — not by writing them. Commissioning them is the owner's.

**Process, recorded because it bears on the evidence.** Three claims the architect wrote were
refuted by measurement during this milestone, each by someone else reading the tree: that `attestd`
*"cannot be asked for anything"* (the kernel installs a `CALL` capability to it for `init`, outside
the file that had been searched); that all 23 threats cite an RFC (a script whose last section ran
to end-of-file and swallowed the citations after it); and that the net-format layouts wanted a
description. All three are recorded in the errata they belong to rather than quietly corrected.

## [0.43.0] — 2026-11-12 — The instruments check what they claim, and a driver stops claiming

Four lines, **four errata closed** (**E-112**, **E-117**, **E-118**, **E-119**), two small items,
and one new release criterion. No ABI additions by design, after 0.42 moved the snapshot twice —
one item added a single marker constant and regenerated it in its own commit.

**0.42 found that four of its seven closed errata were defects in the measuring apparatus. 0.43
took that as its subject**, and the apparatus turned out to be hiding something in the product:
a driver that has never worked.

**There is no security advisory.** The kernel has never been distributed as a runnable artefact and
the product has not been placed on the market.

Five statements follow, each a case where what shipped is narrower or different from the obvious
reading:

1. **`driver-virtio-net` never worked, and the evidence was in 5,075 retained files.** It was
   spawned on every boot, called `sys_irq_bind` on a slot nothing installed, and exited — and
   `IRQ bind failed` sits in 5,075 retained QEMU artefacts and 8 run logs, the earliest from
   **2026-07-31**. **Worse, it printed four lines of device work it had not done:** `sys_mmio_map`
   is never called in the crate, so *"device descriptor loaded"*, *"features negotiated"* and
   *"rx queue initialised"* were written with the device's registers never mapped. It is now a
   **44-line stub** that says `registration stub, not wired to the device` and exits 0. No tier was
   ever red, because `TEST:V0.4-NET:PASS` is emitted by `netd`, which never needed the driver.
   **This is not a decision against a real NIC driver** — that needs an authority design and is
   neither taken nor foreclosed here. What was refused is shipping an image that claims to do it.
2. **A proof can no longer be certified under an unrecorded solver — and enforcing that made the
   next prover upgrade impossible until a mode was added for it.** `verus-check` now compares the
   bundled z3 as well as the Verus release, and **both block in every mode**, including a version
   it cannot establish. That broke the procedure the pin exists to govern: a new prover bundles a
   new z3, so nothing could run the proofs until the pin moved, while the lock says the pin moves
   only behind a recorded re-run. **`verus-check --candidate`** is the named way through — it runs
   the proofs under a mismatched pin, emits `CANDIDATE-ONLY` and **never** the machine-checked
   marker, and is refused under `--release-required`.
3. **The instrument that checks declarations against installs could not see nine of nineteen.**
   `capability-topology` discovered declarations in one hard-coded directory, so every crate under
   `crates/drivers/` was outside it — and a constant planted there **passed silently**, which is
   the same defect that forced the module's rewrite once before, on a different axis. Its slot-0
   exclusion was also justified by a `_ => 0` fallback that RFC-0.41-002 had deleted. Both fixed;
   slot 0 is now judged, and two waivers print their reasons.
4. **The Clock gate's rights check is demonstrated by nothing, and `v1-limitations.md` row 18 says
   so.** A permanent negative case now requires `sys_clock_now_ns` to refuse a caller with no clock
   authority and one holding an endpoint with every ordinary right. It is shown failing four ways —
   but weakening the *required right* to nothing leaves it passing, because that needs a
   `Clock`-kind capability lacking `CLOCK_READ` and `neg-test` holds none. Scheduled, and disclosed
   rather than implied away.
5. **The five-task `accepted/ → done/` move is one command now, but nothing gates that it was
   run.** `cargo xtask rfc promote <version>` performs all five all-or-nothing, never touches the
   git index, and puts everything back if a write fails mid-apply. It was validated by promoting a
   worktree of the **real 0.42.0 cut** and comparing byte-for-byte with the hand result. E-116's
   residue is **narrowed, not closed**.

**What still does not hold, in the same breath.**

- **The Clock gate's rights enforcement is untested** (row 18, statement 4 above).
- **A boot can create at most 32 leases, ever** (**E-110**, row 21) — slots are never recycled.
- **Authority cannot be withdrawn from a task without ending it** (**E-093**, row 12).
- **Three of the measurement chain's four events are placeholders** (**E-095**), which this release
  records a *reason* for rather than a blocker: an anchor and a verification path both exist, so it
  is unscheduled on size and on development-grade crypto, not blocked.
- **`doc-counts`' five-count rule is now implemented twice** — once in the subcheck, once in
  `rfc promote`'s pre-flight — because the check lives in a binary rather than its library.
  Disclosed by the implementer, pinned by a test, and scheduled for removal.

**New in the release procedure.** **Criterion 12 — action currency read**: every `uses:` pin
compared against its action's current major. Being behind is recorded; being behind on a runtime
upstream has *removed* blocks the tag, because the evidence criterion 9 reads arrives through those
actions. Its first exercise, this cut: all five pins at their current major, gap 0.

## [0.42.0] — 2026-11-11 — A clock, a sector, and a right — and four instruments that were not watching

Four lines, **seven errata closed** (**E-091**, **E-105**, **E-106**, **E-111**, **E-113**,
**E-114**, **E-115**), two filed and carried forward as accepted limitations (**E-110**,
**E-112**), and one restated after three wrong framings (**E-093**). User space can read a
clock for the first time. `storaged` writes to the sector `init` asked for instead of to
sector 0. Binding a capability to a lease now needs a right that no blanket grant carries.
The Verus prover is pinned to a current release.

**The milestone's own finding is where its errata came from.** Four of the seven closed were
defects in the **measuring apparatus**, not in the product: a release gate blind to seven of
eleven harness failure markers (**E-111**), a reproducibility pin that never checked the
solver (**E-112**, filed and deliberately left open), CI pinning one action at two majors
while four actions targeted a removed runtime (**E-113**), and the errata register itself
asserting as live four defects it had recorded as closed (**E-114**). None of those changed a
line of the kernel. All four were instruments the project believed it had.

**There is no security advisory.** The kernel has never been distributed as a runnable
artefact and the product has not been placed on the market. One advisory *was* handled this
cycle and it is not Fjell's: **E-115** closed `RUSTSEC-2026-0486` against `rustix`, reached
only through `tempfile` ← `proptest` in three leaf crates that nothing depends on. It touches
neither published crate, the kernel, nor any prebuilt. A green dependency-advisory run was
never a statement about what Fjell ships, and a red one is not either.

Five statements follow, each a case where what shipped is narrower or different from the
obvious reading:

1. **A service can read a clock and still cannot wait on one.** `sys_clock_now_ns`
   (syscall **113**) returns a monotone nanosecond counter. It does **not** bring
   scheduling on time: `STIE` stays masked and RFC 037's timer-preemption path stays
   dormant on purpose, because delivering timer interrupts would change scheduling on
   every profile. `fjell-storaged` still waits by counting 500,000 `sys_yield` rounds — it
   now **reports** how long that took (`elapsed_ns=`, measured at 6.93 s and 7.58 s), which
   is the thing that was impossible before. A `sleep` syscall is unscheduled.
2. **The clock is granted to one service by name, and the origin is undefined.**
   `CapRights::CLOCK_READ` is bit 31 and `LEASE_BIND` is bit 30; **neither is in any rights
   aggregate**, so a blanket grant confers neither, and only `storaged` holds the clock. The
   counter's origin is arbitrary — **only differences are meaningful** — and the resolution
   is the platform tick, 100 ns on QEMU `virt`. A monotone counter is a timing side channel,
   which is why it is rationed rather than ambient.
3. **`ALL_DEFINED` no longer means all defined rights.** It excludes bits 30 and 31
   deliberately, so that adding a right never widens an existing grant. Two tests enforce
   the exclusion rather than leaving it to the comment. A reader going by the constant's
   *name* would be wrong; its own doc comment says so at the definition.
4. **The store is written where it was told, and still nothing reads it back.** **E-105** was
   a wire-format disagreement — `storaged` bound `init`'s first data word to `_badge`, so
   every write landed at sector 0 with 8 bytes of every 32 lost — and the fix removes the
   chance to misname it rather than renaming it: both ends now share one encode/decode. But
   the `store` tier is **still NOT-GATED**, and row 17's second closing condition was met by
   host tests, not by the tier. That substitution is recorded, not slid past.
5. **The prover moved and so did the solver, and only one of them is checked.** The pin
   advanced to `0.2026.11.02.8bf68ee` with all 20 obligations re-verified unchanged (8 + 5 +
   7, no proof source modified, recorded **before** the pin moved). z3 went **4.12.5 →
   4.16.0** — and `verus-check` compares only the Verus release despite a comment claiming
   otherwise, so the solver changed and no gate noticed (**E-112**). It hid no regression,
   which was luck rather than process.

**What still does not hold, in the same breath.**

- **A boot can create at most 32 leases, ever** (**E-110**, row 21). Slots are never
  recycled, so the figure is a whole-boot budget and not a concurrency limit; about nine are
  already spent in a normal boot. `create()` fails closed and nothing can recover.
- **The proof toolchain's pin is enforced for the prover and not for the solver**
  (**E-112**, row 22), as item 5 states.
- **Authority still cannot be withdrawn from a task without ending the task** (**E-093**,
  row 12). Restated this cycle after three incorrect framings by the architect, and removed
  from RFC-0.42-001's scope by its second amendment rather than carried wrongly.
- **A healthy disk that is merely slow fails the boot** (**E-104**, row 19) — unchanged,
  closed on a cause in 0.41.
- Three of the measurement chain's four events are still placeholders and the kernel's own
  image is unmeasured (**E-095**).

**Process, recorded because it bears on the evidence.** CI was red on the two commits before
this cycle's work began — `cargo fmt --check`, from a six-element destructuring that the
0.41-era row-20 change pushed past rustfmt's width. It reached `origin` twice because
`consistency-check --all` was treated as clearance for a mid-line push, and its 21 subchecks
do not include formatting. Formatting is exit criterion 3 and CI's own job; a cut would have
stopped on it, and did not need to.

## [0.41.0] — 2026-11-09 — The audit trail reaches someone, and says when it did not

Six RFCs, **six errata closed** (**E-101**, **E-102**, **E-103**, **E-104**,
**E-107**, **E-109**), two filed and carried to 0.42 (**E-105**, **E-106**, both ACCEPTED), and
one filed and withdrawn (**E-108**). `auditd` drained the kernel's audit ring once at
start-up and then waited on a message nothing sent, so the trail stopped at boot: a
revocation after boot was recorded and never printed. It now parks on the ring itself,
wakes on the append, drains until empty, and prints a notice where records were lost.
The attestation record's remaining placeholders are disclosed instead of read as state.
`FrameAllocator::reserve_range` is all-or-nothing. A new gate fails prose that still
asserts a closed erratum. And an intermittent boot failure and an intermittent build
difference, each blocking the cut, were found to have causes — one of which is a
property of the host and is disclosed, not fixed.

**There is no security advisory.** The kernel has never been distributed as a runnable
artefact and the product has not been placed on the market. Five statements follow, each
a case where what shipped is narrower or different from the obvious reading:

1. **The trail now records less by default.** `task.switch` records are **no longer
   appended at all** (`RECORD_TASK_SWITCH = false`). A reader told that "the audit trail
   reaches someone" would expect it to have grown; one kind of it disappeared. The ring
   drops the **newest** record when it is full, and `task.switch` arrives without bound
   (about 32 per drain while services start), so it was evicting the bounded kinds that
   matter — a flood of scheduling telemetry would have destroyed the revocation that
   follows it. It is applied at the **append** site, not at rendering, because a record
   dropped at the console has already taken a ring slot. It is a design position the
   owner may reverse; the correctness half does not depend on it, because if it is turned
   back on `auditd` reports the loss.
2. **The trail is lossy, and it now says so.** A record count is not an event count. In a
   normal boot of the `audit` profile the trail printed **905** records and reported
   **1,447** dropped (retained run `tests/qemu/artifacts/audit/runs/20261104-004647`).
   The loss is normal, disclosed and large.
3. **The attestation record is schema 4, and a version-3 verifier cannot read it.**
   `schema_version` is written into the **signed canonical stream**, so a v3 verifier
   handed a v4 record gets a digest that does not match and a signature that does not
   verify; it does not silently misparse the extra bytes.
4. **No service can express a duration.** Fjell exposes no notion of time to user space
   (**E-106**). `fjell-storaged` waits for the disk by counting 500,000 `sys_yield`
   rounds, and its failure report no longer calls that a timeout.
5. **The release profile is now part of the reproducibility claim** (**E-107**): the
   kernel was not bit-for-bit reproducible until `codegen-units` was pinned.

**What still does not hold, in the same breath.**

- **A healthy disk that is merely slow fails the boot** (**E-104**, closed on a **cause**,
  not on a fix — `v1-limitations.md` row 19). `init`'s M6 step gives up after the poll
  budget and exits unclean. The behaviour is unchanged; its cause is now known.
- **The store is written to the wrong sector** (**E-105**, row 17): `storaged` discards
  the first data word of every message, so every write lands at sector 0 and each chunk
  loses part of itself, while `init` prints `block write ok`. Latent — nothing reads the
  store back, and the `store` tier that could notice is not gated.
- Three of the measurement chain's four events are placeholders and the kernel's own
  image is unmeasured (**E-095**); and the record is signed by the keyed-SHA-256
  **development** provider, not a hardware root.

### Fixed — the audit trail stops at boot (RFC-0.41-001 and RFC-0.41-002, closes E-102)

- **`sys_audit_wait` (syscall 61)** blocks the caller until the kernel ring is non-empty,
  under the same `AuditDrain` capability as `sys_audit_drain`. `auditd` drains **until
  the kernel reports the ring empty**, then waits, and receives on no endpoint. The lost
  wakeup is closed by a **level, not a latch**: a wait on a non-empty ring returns at
  once. `a1` reports whether the call **parked**, and the `audit` tier requires the
  guard's own path to have run during its sweep, so a sweep that stops reaching the race
  fails instead of passing.
- **A loss is reported where it happened**: `{"gap":{"dropped":N,"after_seq":S}}`, which
  is not an event (no `seq`, no `kind`). The kernel's per-drain drop count had been
  returned and discarded by the only renderer.
- **The record line's final shape**, described once:

  ```
  {"seq":11,"kind":"ipc.send","arg0":7,"arg1":5,"result":0,"task":7,"tick":493}
  {"gap":{"dropped":689,"after_seq":810}}
  ```

  `"task"` is the slot of the task that was running when the kernel trapped and renders
  **`null`** when the record is not task-scoped — never a slot number. **`tick` is a count
  of traps taken, not wall time**: the timer interrupt is deliberately never armed, so a
  timer-tick count would read 0 forever; it orders a record against its neighbours and
  is not a clock. Both were declared in the binary record and never populated (the
  kernel wrote `tick` 0 and `task` `0xFFFF`), so the kernel now stamps them at the append.
- **No task can receive on endpoint object 0.** Three images did (`configd`,
  `neg-test` through copies of slot 0, and `netd`'s dead receive); each has a dedicated
  object, `init` is no longer granted slot 0, the default arm grants none, and
  `capability-topology` now fails any install that would give a receive right on it.
- The `audit` tier asserts what an operator sees through four new profile directives
  (`expect_echoed`, `expect_accounted`, `expect_observed`, `expect_scoped`); the two
  in-service assertions that existed because `auditd` was blind are removed.

### Fixed — the attestation record's placeholders no longer read as state (RFC-0.41-003, closes E-101)

`AttestationRecordV2` `SCHEMA_VERSION` 3 → 4. Five availability bytes, each written
immediately before the claim it qualifies — the three keyring anchor epochs (one flag),
the snapshot id **with** its reason (one), the health status, the last-advance source
and the freshness key epoch — and the claim is written as zero by the **encoder** when
its flag is 0. The record `attestd` builds sets all five `false`, and prints them. The
flag over the snapshot is named `snapshot.id_and_reason_available` for the two fields it
governs; `claims_available` would have over-reached across `snapshot_digest`, which has
its own flag. The trust-provider counter value is now zeroed by the encoder as well when
its flag is false, so the property holds for a record built by field assignment.

### Fixed — a failed frame reservation changes nothing (RFC-0.41-004, closes E-103)

`FrameAllocator::reserve_range` validates the whole range before it applies any of it,
so a failed call leaves used bits, the owner map, `free_count` and the allocation hint
bit-for-bit untouched. The same-owner tolerance its doc comment promised was never
built and is not; the comment now describes the code.

### Added — a gate catches prose that still asserts a closed erratum (RFC-0.41-005)

`consistency-check` has a **21st subcheck**, `closed-erratum-prose`: it fails a live
status word (`ACCEPTED`, `OPEN`, …) attached to a closed erratum, and a present-tense
claim resting on one — the two shapes 0.40.0 shipped, each shown failing on the real file.
It matches forms, not meaning, and its module says so.

### Fixed — a boot failure that had no cause (RFC-0.41-006, closes E-104 on a cause)

An intermittent `M6: block I/O error` — about one boot in 270 — was found to be a host
write that does not complete inside `storaged`'s 500,000-round poll budget while the
device stays healthy. In two natural captures the poll spanned **1,004,789** and
**1,004,892 traps** — about three times an entire normal boot — where 65 of 73
round-trips in the same boot cost 3 or 6. **Quote traps, not seconds: nothing in the
guest can convert one to the other.** The failure report now reads
`storaged: io incomplete after 500000 poll rounds …` over **two** console lines (83 and
133 characters; one line of all eight fields came to 187 and the console splits at 160,
which had cut a field in half), each beginning `storaged: io incomplete`. The fault at
`sepc 0x400aa` that the investigation started from is `fjell-svc-fault`'s deliberate
NULL load and happens in every boot. `cargo xtask boot-loop` boots to `init`'s M6
decision many times; it reproduced the signature on a deliberately slow disk and has
**not** reproduced the natural rate, so a clean count from it is not evidence of a fix.

### Fixed — two clean builds of the kernel could disagree (closes E-107)

At Cargo's default of 16 codegen units, fat LTO left LLVM's internal symbol numbering to
a parallel race: in an interleaved soak **11 of 150** unpinned builds produced a second,
different kernel — the same program, with different internal numbering — and 150 of 150
with **`codegen-units = 1`** produced one digest, independent of `CARGO_BUILD_JOBS`. The
knob is pinned in `[profile.release]` with a comment saying why. It moved **20 of the 34
artefacts** — the kernel (336,288 bytes, **3,912 smaller**) and 19 of the 33 prebuilts —
and `reproducibility.md` now names the committed profile as an input to the claim. **The
cost is not a measured number:** the interleaved soak's like-for-like figure is 2.9 s →
3.4 s per build (about +17%); runs at different host loads varied more than that.
`repro-check` now keeps both builds' artefacts when they differ (E-107's diagnosis
depended on it). **E-108** claimed the two-build gate compared only one artefact; it
compares all 34, and the entry was withdrawn the day it was filed.

### Fixed — the setup document called the release-blocking prover optional (closes E-109)

`docs/src/internals/local-development.md` described Verus as *"optional — only needed to run the
formal proof checks (Gate 10)"* and left it out of the Prerequisites table, while Gate 10 is
**release-required** and `release-rehearsal` exits non-zero without a real prover. Its Verus
quick-reference was a verbatim copy of the recipe retired on 2026-07-30
(`release/0.2026.05.24.ecee80a`, rustup 1.95.0), so following it installed a prover Gate 10 rejects
on a version mismatch; two files restated Fjell's Rust channel as 1.91 against
`rust-toolchain.toml`'s 1.98.1. **It cost this release a pause:** the cut's machine was provisioned
from that table, Verus was skipped as optional, and the cut stopped at Gate 10 — the second
mid-cut stop for a missing tool, after QEMU. The recipe is now cited from one place
(`verification/verus/TOOLCHAIN.md`) and not copied, the table lists `verus` as required to cut a
release, and the AUR package, which has moved past the pin, is recorded as no longer yielding the
pinned prover. The gate failed closed, as it should; the defect was the document's.

### Changed — documents and the register

`v1-limitations.md` rows 11, 13 and 16 rewritten as closed, rows 17, 18, 19 and 20 added
(E-105, E-106, E-104, and a limitation without an erratum: nothing records which emulator
produced the boot evidence — 27 of the 33 tiers boot QEMU, and no file in the tree names its
version); `CRA-I-2l` and `IEC-4-2-FR6` evidence cells updated. Three claims the release's own
changes made false were corrected at the cut: the limitations document's *"the build is, as
measured, reproducible"* (its evidence was two runs that could not have found E-107's defect),
`threat-model-v1.md` T20's *"29 service prebuilts (30 artefacts)"* against a tree of 33 and 34,
and E-106's register row. `release-handoff.md`'s trap 2 now says a small baseline diff is
expected and names the control that can tell a correct one from a stale re-record. Figures:
33 tiers, 24 profiles, 21 consistency subchecks, ABI snapshot 502, unsafe sites 288,
host-lib tests 768 (0 ignored), 109 errata entries with 0 OPEN (13 ACCEPTED).

---

## [0.40.0] — 2026-10-29 — The record stops asserting what never happened

Three RFCs, two review fix-forward rounds, **three errata closed** (**E-092**,
**E-094**, **E-100**) and **three filed** (**E-101**, **E-102**, **E-103**, all
ACCEPTED, tracking 0.41). `attestd` signed a record claiming three verifications
nothing performs, over five literal digests and a chain head it had never read. The
three flags now read `false`, the digests nothing computes are zero behind an
availability flag the encoder zeroes, and the measurement section is the chain's
real head — read from `measuredd` through a `CALL` capability, or disclosed as
unavailable, never a stale or literal one. A lease revocation is audited under the
code the decoder knows, so a revocation can be read as one. And the frame allocator's
unit tests moved into a crate the host can build, so the code that held a
thirty-five-milestone defect is finally covered by a gate that runs — which
immediately produced a finding (E-103).

**Two statements for anyone deciding whether to try 0.39.0 or earlier.** There is no
security advisory — the kernel has never been distributed as a runnable artefact and
the product has not been placed on the market — but both should be met without going
to the register:

1. **Every signed attestation record this project produced, from RFC-v0.3-004 through
   0.39.0, asserted under a signature that a release, a rootfs and a policy bundle had
   each been verified — while nothing in the tree verifies any of them** (**E-094**).
   The digests it signed over were literals; its measurement "chain head" was the
   literal `head_seq: 1` / `0x55…`, read from no chain. A record that lies under a
   signature is worse than no record, and this one did, for thirty-seven milestones.
   One field of the same class survived into review —
   `trust_provider_counter_supported`, `true` beside the genesis rollback minimum
   although nothing ever called the provider — and was fixed before this release.
2. **Every lease revocation was recorded under a code the published decoder did not
   know** (**E-092**): the kernel wrote `LeaseRevoked = 40`, the ABI's decoder knew
   `16` and mapped everything else to `Internal`, so an audit trail could not show that
   a revocation had happened at all.

**What still does not hold, in the same breath.**

- **The audit trail stops at boot** (**E-102**, the lead 0.41 candidate): `auditd`
  drains once at start-up and then only on a message nothing sends, so a revocation
  after boot — now correctly coded and correctly decodable — is still never printed.
  *0.40 made the record truthful; it did not make it reach anyone.*
- Three of the chain's four events are placeholders and the kernel's own image is
  unmeasured (**E-095**).
- The attestation record still carries unqualified placeholders that read as state —
  keyring epochs, snapshot id, health status, last-advance source, freshness key epoch
  (**E-101**).
- `FrameAllocator::reserve_range` is not all-or-nothing in either direction
  (**E-103**); latent, no caller overlaps.
- The record is signed by the keyed-SHA-256 **development** provider (the E-028 row),
  not a hardware root.

### Fixed — the signed attestation record asserted what never happened (RFC-0.40-001, closes E-094)

`AttestationRecordV2::dev` is replaced by `local`, and the record's `SCHEMA_VERSION`
goes 2 → 3:

- **The three `*_verified` flags are `false`**, and a verified bit is written only
  beside an available digest.
- **The five digests nothing computes** (kernel, release, rootfs, policy, snapshot)
  **are zero behind an adjacent availability flag** (`ClaimAvailability`), zeroed by
  the *encoder* whatever the field holds — the pattern `fjell-diag-format` already
  implements, not a second one. The service-image digest is deliberately **not** put
  in `kernel_digest`.
- **The measurement section is the chain's real head**: `attestd` holds a `CALL`
  capability to `measuredd` (slot 4) and reads the head and counts as one consistent
  reading (`fjell_service_api::measuredd::read_chain`, shared with `diagnosticsd`); if
  the chain cannot be read the section is unavailable. `sign_v2` no longer takes the
  sequence number it never read, and `GENERATE` takes no words (a non-zero one is
  refused).
- **`ATTESTD` is out of `measuredd`'s append mapping**, in the same change as the
  capability: `GET_HEAD` is ungated by sender, so the capability grants a read; shown
  with a scratch probe that with the mapping present `attestd` could append (recorded
  `source=11`) and with it removed both appends are `PermissionDenied`.
- The `measurement` tier asserts what the record claims, read out of the record
  `attestd` signs: `verified_flags=0`, every unproduced digest unavailable,
  `head_seq=4 included=1..4`, and a chain digest **equal to the head the host derives
  independently** — not merely non-zero.

*Review fix-forward.* The rollback counter pair
(`trust_provider_counter_supported` / `_value`) asserted a call nothing made and
carried the genesis rollback minimum (0) as the provider's counter (1). `attestd` now
reads the provider's counter once per record and the pair says whether that read
succeeded and what it returned (`false` and `0` when it did not); the tier asserts it,
and goes red with the read forced to fail. E-094's closure covers its **enumerated**
fields; the remaining placeholders are **E-101**.

### Fixed — a revocation was audited under a code nothing decoded (RFC-0.40-002, closes E-092)

The kernel now emits `LeaseRevoked = 16`, the published value, and the dead
`CapDenied = 41` is deleted (no emitter was added; capability denials remain
unaudited). A tier revokes a lease, drains the kernel ring and asserts the **decoded
name** (`lease.revoked`), not the raw word; it fails (`internal`) against the old
code. The assertion runs inside `neg-test`, not through `auditd`, because `auditd`
renders nothing after boot — filed as **E-102**. The tier's helper was made not to
need an empty ring after it proved flaky while services start (`TaskSwitch` records
refill the ring).

### Added — the frame allocator's tests have a home a gate runs (RFC-0.40-003, closes E-100)

`mm/frame_alloc.rs`, `mm/address.rs` and `mm/error.rs` moved to a new `no_std` crate,
`fjell-frame-alloc` (`forbid(unsafe_code)`, `publish = false`); the kernel re-exports
them, so no other kernel file changed and **every prebuilt was byte-identical**. The
host-lib tier picked the crate up without wiring. The deliverable was the test E-097
would have failed — a reserved range contains no free frame — shown failing against a
half-reserved stack. The new tests found that `reserve_range` is not all-or-nothing
(**E-103**); the property is an `#[ignore]`d test that names the entry.

### Changed — documents and the register

E-101, E-102 and E-103 filed (ACCEPTED); E-094's closure scoped to its enumerated
fields; `v1-limitations.md` rows 11, 13 and 16; `CRA-I-2l` and `IEC-4-2-FR6` evidence
cells qualified by E-102 (statuses unchanged). Figures: 33 tiers, ABI snapshot 498,
unsafe sites 285, host-lib tests 761 (1 ignored), 103 errata entries with 0 OPEN.

---

[0.46.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.46.0.md
[0.45.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.45.0.md
[0.44.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.44.0.md
[0.43.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.43.0.md
[0.42.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.42.0.md
[0.41.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.41.0.md
[0.40.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.40.0.md
