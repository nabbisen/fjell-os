# Fjell OS — Changelog

What changed in each release. This file holds the newest releases, and [the history](#previous-releases) holds the older ones, back to 0.0.1.

A section is not changed after its release. What turned out to be wrong in one stands in the [errata register](rfcs/ERRATA.md), and in the section of the version that repaired it.

Versions follow `MAJOR.MINOR.PATCH` semantics from v1.0.0 onward.

---

## [0.56.0] — 2026-12-27 — The boot-control block carries a change into the next boot, and an Implemented RFC's evidence is no longer something a later run can rewrite

**Eight RFCs.** RFC-0.55-003 (written in the 0.55 line, shipped here — E-163), RFC-0.56-001 to -006 and
RFC-0.57-003 (written for 0.57 and pulled forward, because it closes **E-171**, which Gate 7 refuses a tag
over) are Implemented; RFC-0.57-001 and -002 stay Accepted for 0.57. `cargo xtask test-all` reports **48
tiers: 48 PASS, 0 FAIL, 0 SKIP, 0 NOT-GATED**, run `20261226-033959` on commit `fa66868` — two more tiers than
0.55.0's 46, both the boot-control profiles below — and host tests rise from 1331 / 2065 to **1410 / 2200**. The
errata register stands at **172
entries, 166 closed, 6 accepted, 0 open**: **E-160, E-170, E-171, E-172** and **E-173** closed in this line
(the last four were filed and closed within it), and the accepted count falls **7 → 6**. `v1-limitations.md`
has **38 rows**, as at 0.55.0. `consistency-check` rises to **38 subchecks** (37 at 0.55.0, plus
`procedure-exercised`); the ABI snapshot stands at **661** items with Added, Removed and Changed sig all 0 —
643 at 0.55.0, the eighteen additive items arriving with RFC-0.55-003's stage 5 (the acknowledged health verdict)
and its round 2, regenerated in that line, not at this cut.

### The boot-control block carries a change into the next boot (RFC-0.55-003)

RFC-0.55-001 made the boot read the block it writes. It deliberately did not make it *carry* anything: a try
consumed, a confirmation or a rollback decided during a boot was gone at the next one.

- **`bootctl` writes what it decides** — the whole block, at a raised generation, mirror A and then mirror B —
  through a `CALL` on `storaged`. The order is the safety argument: a write cut short leaves A at *N* and B at
  *N-1*, or A damaged and B intact, and selection recovers both with no operator action.
- **`storaged` decides which sector a caller may write**, keyed on the image id the kernel attests: `bootctl`
  may write LBA 1 and LBA 33 and nothing else, and an unlisted image writes nothing. **E-160 is closed with
  it**: a session per sender, so a second client can no longer redirect a write in flight.
- **The health verdict is acknowledged.** Its grant is a `CALL`, `service-manager` reads the reply, and a
  verdict that arrives before `init`'s handover is held by `bootctl` and applied after it, not lost.
- **Two more boot-control tiers** (`boot-control-interrupted-between`, `-interrupted-during`) boot the two
  interruption points; the two-boot tier now asserts survival by what the first boot last wrote and not by the
  generation being unchanged. Six profiles became eight.
- **Every boot that has a usable block now writes to the disk**, twice when it is healthy: the try it spends,
  then the confirmation that restores it. At 0.55 a boot that kept its store wrote nothing. A write-back that
  fails is said on the console, and the boot goes on.

**What this does not do:** no node reaches a rollback on its own, because nothing stages a second slot; that a
rollback is written back is held by a host test and by no QEMU tier. It does not write a destruction record or give the image authority to destroy a
store (ADR-0.55-001 stands), and it does not repair a block.

### One definition of a run's summary (RFC-0.56-001)

`test-all` wrote its summary with a hand-rolled JSON writer and `trust-report` read it by matching substrings
of a row. There is now one declared type, written and read through `serde_json` — **no package was added to
`Cargo.lock`**. The summary declares the **set** of tiers it planned, the reader compares that set with the
rows the run produced and with the tree being released, and **names the difference** instead of citing a count.
A run from an older tier set is reported as evidence from an older tier set; the schema carries a version and
an unknown one is refused by name; a summary from before the schema is never cited as a full run.

### A citation a released record carries leads somewhere a reader can go (RFC-0.56-002)

- **Cut reviews are published in the tree** at `releases/reviews/<version>-<round>.md`, committed at the cut.
  `cut-review` resolves the path from `0.56.0`, says which case it saw, and fails a record that names a path
  the tree does not contain without stating why. `0.55.0` is not rewritten.
- **`releases/trust-report.txt` §6 cites what it publishes**: the summary of the run it names is promoted into
  the tree, with a provenance file, as a deliberate act — there is no path to it from `test-all`.

### An Implemented RFC's evidence cannot be rewritten by the run that attests it (RFC-0.56-006, E-170)

A `marker:` citation named a line of `tests/qemu/artifacts/<profile>/expected-markers.txt`, which `test-all`
rewrites in place, so a later line's routine re-record falsified a released RFC and the only repair was an edit
to a released document. **Forty `marker:` citations in `Implemented` RFCs became `evidence:` citations of a log
promoted under `tests/evidence/`**, each a line of the log with its provenance; `rfc-evidence` now reports
**marker 0, evidence 49** across the RFCs it reads. The kind is retired *from a status*, not from the language:
an `Accepted` RFC still cites `marker:`, and `rfc promote` and `rfc-evidence` refuse it in an `Implemented` one
by one predicate, naming each citation and printing the `evidence promote` command that fixes it. A citation
whose log ran a profile the tree no longer has is red.

### A release record is held to the evidence its own handoff requires (RFC-0.56-003, Item A)

`release-handoff.md` §4 lists thirteen things a record carries; item 9, the clean-clone check, had no
instrument and nine records omitted it. From **`0.56.0`** a record carries a `## Required evidence` table, one
row per item, whose third cell says where the evidence is or why there is none; the list is read **from the
document**, not typed into the checker; the floor is written; an omission is an exemption with a reason and it
goes stale. (Item B of this RFC is RFC-0.56-005.)

### A procedure document does not get to assert what happened (RFC-0.56-004)

`release-checklist.md` said an archive attach *"is exercised for the first time at the 0.48.0 cut"* for seven
releases while every one of them carried 0 assets. The checklist now carries one table with a row
for each numbered step, saying what it was last exercised at: a row says `never`, or names a release and cites a heading, in that
release's own record, that carries the step's id. The new **`procedure-exercised`** subcheck holds it (17 steps, each with a row; floor `1.0.0`).
It reads no fixed string.

### The published Pages remedy can work (RFC-0.56-005, E-172)

`v1-limitations.md` told a cutter to *"re-run the job"* after a failed Pages deploy. A job re-run is another
attempt of the same run and fails with *Multiple artifacts named `github-pages`*; following it at the 0.55.0
cut produced a second failure. The row now names two signatures, the mechanism that was verified, and the
remedy that works: **delete the run's retained `github-pages` artifacts, then re-run the job**. Dispatching the
workflow again is no remedy, because a dispatched run deploys nothing. `ci-pages` now refuses the condition by name before `deploy-pages` can be
confused with it.

### The list a page shows a reader is the list the parse reads (RFC-0.57-003, E-171)

The parse that holds every record to section 4's items read the list from prose and guarded it with three
spellings, so `(14) …`, `#14 …`, a table row and `Item 14: …` were each read as nothing. After the first
item, every non-blank line of section 4 is now `N. ` at the margin or is indented to the open item's content
column — one comparison, no list of spellings — and the marker takes exactly one space, so the column is the
renderer's. Four false refusals are accepted by design and named in the refusal: `---`, a fenced block, a note
between two items, and a wrapped line indented short of its item. Section 4's trailing notes moved under
`## 4.1`. **The rule is this project's reading of how the page renders, with no Markdown parser behind it.**

### Found on the way

**E-173:** `dependency-advisories` failed on 41 consecutive completed `ci` runs from the first push after the
0.55.0 tag, and nobody read it. Three RustSec advisories against `serde_json 1.0.150`, in host tooling only;
`serde_json` is now **1.0.157**. The local gates do not include that job.

### At the cut

The version bump moved **10** prebuilts (`fjell-bootctl`, `-devmgr`, `-diagnosticsd`, `-driver-virtio-net`,
`-fleetd`, `-init`, `-sample-service`, `-semantic-stream`, `-service-manager`, `-storaged`); the repro baseline
diff is exactly those 10 lines, and the pre-bump commit built in a scratch worktree reproduced its own prebuilts
with 0 differences. `README.md`'s `done/` count and anchored `../../accepted/` links in three handoffs needed the
repair `rfc promote` does not make, as at 0.55.0.

## [0.55.0] — 2026-12-07 — The boot reads the boot-control block before it writes one, and the cut stops being a thing the repository assigns

**Four RFCs, and a line that ends by removing the repository's own statement of who performs the cut.**
RFC-0.55-001, -002, -004 and -005 are Implemented; RFC-0.55-003 (the boot-control block carries a change
into the next boot) is **0.56's first line** and stays Proposed. `cargo xtask test-all` reports **46
tiers: 46 PASS, 0 FAIL, 0 SKIP, 0 NOT-GATED**, run `20261206-152218` — six more tiers than
0.54.0, all of them the boot-control profiles below. The errata register stands at **168 entries,
161 closed, 7 accepted, 0 open**: **E-152, E-157, E-158, E-159, E-161, E-162, E-163,
E-164, E-165, E-166, E-167, E-168** and **E-169** closed in this line, and **E-156** and **E-160** filed and accepted.
Accepted limitations rise **6 → 7**; `v1-limitations.md` grows from **36 to 38 rows** (rows 37 and 38 are
new, row 36 was rewritten). Host tests rise from 1269 / 1986 to **1331 / 2065**; `consistency-check` holds
at **37 subchecks** (36 at 0.54.0, plus `ships-in`); the ABI snapshot
stands at **643** items with Added, Removed and Changed sig all 0 — it was 635 at 0.54.0, and the eight
additive items arrived with RFC-0.55-001's `bootctl` handover, regenerated in that line, not at this cut.

### The boot reads the boot-control block before it writes it (RFC-0.55-001)

`init` used to build `BootControlBlock::new(1)`, seal it and write it to **both** boot-control mirrors on
every boot, **without reading either**, and then print `M6: boot-control mirror valid` — a claim no code
had checked and no profile asserted (E-157). Nothing could read a block back at all: `fjell-upgrade-format`
had no `decode`. `select_bcb_mirror`, the most-verified function in the upgrade plane, had never been given
a byte that came off a disk.

- **`BootControlBlock::decode`** now reads the block back. Its fault says in its own type whether the bytes
  are *Damaged* (nothing to keep, a new block may be written) or *Foreign* (a block this reader does not
  implement, which must **not** be overwritten). A block carrying this version's number that no writer of
  this version could have produced — a `confirmed` byte outside {0, 1}, or `remaining_tries` above
  `tries_allowed` — is refused as Foreign, never as damage.
- **`select_bcb_sectors` is the one definition of what two sectors mean**: it takes them as read, asks
  `select_bcb_mirror` where both decode, and answers *none valid* only when both were read and both are
  damage. It takes sectors and not `Option`s of blocks because a bare `None` cannot say *another version*.
- **`init` reads LBA 1 and LBA 33 first**, and writes a new block only through a `CreatePermit` that exists
  only for *none valid*. On a selection it writes nothing of the region's. `M6: boot-control mirror valid`
  is gone; each outcome has its own line, with the block's generation.
- **`bootctl` decides with the block the boot found, or with none.** It used to construct its own block in
  memory, so `init` and `bootctl` held two blocks that never met and a try was never consumed across boots.
  `init` now hands it the outcome as a `BootHandover` (accepted once, only from `init`, by the kernel-attested
  sender); `bootctl` constructs no block and refuses the health report, the state query and the candidate-set
  probe, saying why, until it is told.
- **Six boot-control tiers** — `boot-control` (blank disk booted twice: the first boot writes, the second
  selects), `-only-a`, `-only-b`, `-stale`, `-damaged` (the control: a new block and no selection) and
  `-unusable` (another version in both: nothing written). They are the first profiles to make this
  function run on a disk. 40 → 46 tiers, about six more minutes of emulation per full suite.
- **Four things found on the way, each closed:** `BCB-CALLSITE-001` scanned three roots that no longer
  existed and passed having read only the kernel (E-159); `chunked::Reassembler` dropped the bytes of a
  word straddling the end of its buffer and `commit` returned a previous message's bytes in their place
  (E-161; no shipped user was affected, all three have an 8192-byte buffer); the RFC itself required a
  path that did not exist and prescribed a type that would have overwritten the block it protects (E-158);
  and `errata-tracking`'s second rule had compared nothing since 0.42.0, because the set of shipped
  milestones came from a `**Version:**` line that thirteen consecutive records did not carry — it now
  comes from the records' file names, and an empty set fails.
- **Two limitations were accepted rather than argued closed.** E-156: the published external design said
  audit records are persisted, and nothing writes them. E-160: `storaged` keeps one staged-transfer session
  for every caller and discards the sender, so a second client could redirect a write in flight; tracked to
  RFC-0.55-003. Both are rows in `v1-limitations.md` (37 and 38).

**What this does not do:** it does not repair a block, does not give the image authority to destroy the
store (ADR-0.55-001 records that this is deliberate), and does not carry a change into the *next* boot —
that is RFC-0.55-003, 0.56.

### The small items, said plainly (RFC-0.55-002)

- **A — an existing GitHub Release is `release-preflight`'s to answer**, and is *nothing to do* on both
  triggers, in the same words. Before this, a release whose CI finished before the tag was pushed reported a
  failed workflow although the release existed (E-152, **closed**; row 36 is kept because it records what
  was true).
- **B — `cargo xtask disk explain`** reads a node's image and says what the boot would do with it: the
  store's verdict and the boot-control selection with each mirror's reason, in the same lines the boot
  prints, from one report in `fjell-upgrade-format`. Read-only; one operations page, *Reading a node image*.
- **C — a boot-control generation cannot be ordered outside its crate.** The type has no accessor,
  constructor or public field, equality with a literal is allowed and ordering is not spelt, so a second
  mirror selection cannot be written. `BCB-CALLSITE-001`, the grep-for-the-pattern heuristic, is
  **retired** (E-162 closed).

### What ships is decided by a field made for the purpose (RFC-0.55-004)

`cargo xtask rfc promote` used to choose the RFCs to mark Implemented by **filename**. An RFC's number names
the line it was written in, not the milestone it ships in, and the two had diverged in both directions
(RFC-0.34-001/-002/-003 shipped in 0.33.0; RFC-0.55-003 was written in 0.55 and ships in 0.56 — E-163). It
now reads `**Ships in:** <milestone>` and nothing else: a bare milestone, one legal form, no prose parsed.
The new `ships-in` subcheck holds the field on every run, so a malformed value is refused when written and
not at a cut. One parser owns an Accepted RFC's status lines (E-164), and `handoff-status` holds line 3 of
every handoff — the governing-RFC link the cut reads (E-165).

### The cut is the architect's, and the repository keeps no copy of who does what (RFC-0.55-005)

- **The in-tree `## Roles` table is deleted, with no replacement table anywhere.** It restated an
  assignment from role documents this repository does not hold, and it assigned the cut to a role those
  documents forbid to publish, tag or release (E-166). E-039's published correction, which made the table,
  had not described a cut since 0.41.0; `v1-limitations.md` no longer says it does.
- **`release-handoff.md` says what it is for: producing a release candidate**, and §5 forbids executing the
  cut and treating the document as authorisation to begin one.
- **A release record from `0.55.0` carries `**Cut review:**`** — a bare path to a review of the cut by a
  party that did not produce the candidate, or `none` with the reason, which in turn requires the owner's
  accepted-risk statement naming the field. Self-review is not a path: the record's own file, an anchor
  into it, prose, a doubled slash and a `..` segment are all refused as shapes. The floor is **written**
  (`0.55.0`), not derived. **The mechanism is unexercised:** no record is at or above the floor until
  `releases/0.55.0.md` exists, and the check says on its own PASS line what it does not establish — that
  the review found anything, that its author is independent, or that the path resolves.
- **A handoff's directory name is derived in one place** (E-167): `rfc promote` and `handoff-status` call
  one function, and `handoff-status` fails a directory under `rfcs/handoffs/` that no RFC file derives.

### At the cut

The version bump moved **10** prebuilts (`fjell-auditd`, `-diagnosticsd`, `-driver-virtio-net`, `-init`,
`-measuredd`, `-neg-test`, `-netd`, `-sample-service`, `-service-manager`, `-storaged`); the repro baseline
diff is exactly those 10 lines, and the pre-bump commit built in a scratch worktree reproduced its own
prebuilts with 0 differences. `README.md`'s `done/` count and two handoffs' anchored `../../accepted/` links
needed the repair `rfc promote` does not make, as at 0.54.0.

## [0.54.0] — 2026-12-04 — The boot reads the store before it formats it, and three of the architect's requirements were wrong

**One RFC, five review rounds, and the first release in this project's history where `cargo xtask
test-all` reports 40 tiers and 0 NOT-GATED** — 40 PASS, 0 FAIL, 0 SKIP, run `20261204-124650`.
RFC-0.54-001 is Implemented. The errata register
stands at **153 entries, 147 closed, 6 accepted, 0 open**: **E-149**, **E-150** and **E-153** closed,
and **E-154** filed and closed at this cut. Accepted limitations fall **8 → 6**; `v1-limitations.md`
keeps all **36** of its rows, with rows 34 and 35 rewritten to the bounds that remain rather than
deleted. Host tests rise from 1239 / 1971 to **1269 / 1986**; `consistency-check` holds at **36 subchecks**; the ABI
snapshot is **unmoved at 635** — Added, Removed and Changed sig all 0.

### The boot reads the store before it writes it, and a store it cannot read is not formatted

`init`'s store path moved into `store_boot.rs`, where it can be tested on the host, and it now reads
**both** superblock mirrors and the log through `fjell_store_format::recovery` **before it writes
anything of the store's**. The recovery report — one line per rejection, one per ignored region, ending
in a verdict — is printed either way, so for the first time it is printed where an operator can see it.
Formatting requires a `FormatPermit`, a token issued only by the verdict's own `may_format()` and
**impossible to call `format()` without**: not a fresh test at the call site that could drift from the
policy it is supposed to obey. Each superblock the boot commits is written to **both** mirrors, A then
B, which makes ADR-0007's *"both mirrors are written identically on each checkpoint"* true for the first
time since it was written.

**D1 is the owner's ruling, and it is the expensive answer:** a store the node cannot read is **not
formatted**. The node reports what it found and stops. `M6: store formatted or recovered` — a marker
naming an outcome that code path could not produce, and that had never once been true — is replaced by
five lines that each say which thing happened: `nothing recoverable; formatted`, `existing store kept:
healthy`, `… recovered`, `… DEGRADED`, and `store UNREADABLE: not formatted, boot halted`.

### Three release-gated tiers, over disks damaged before the machine is powered on

The `store` tier had never been able to fail: `release_gated = false`, with all four of its markers
unemitted since it was written. It is now **three release-gated tiers** — `store`, `store-tail` and
`store-refused` — and the damage is staged by the **runner**, outside the shipped image, before QEMU
starts. `fjell-tools`' new `staged_disk` writes each case's bytes, then **reads the image back through
the recovery policy and refuses to start the run** unless the verdict is the one the case is named for,
recording every staged sector's sha256 in `staged-disk.txt`. A host test discovers the profiles from
the tree and holds each one's `NEG:STORE` markers equal — as a set, in both directions — to what the
boot prints over that same staged image.

**This is what makes the milestone's claim falsifiable.** Breaking `may_format()`'s gate at the call
site makes a *gated* tier lose `UNRECOVERABLE_REFUSED`, its refusal line and both absence checks —
a question this project could not ask before, because nothing it shipped read a store at a boot.

### Formatting is permitted only when there is nothing *this boot* can recover

0.53's permitting verdict was `NeverFormatted`, defined as *both mirror sectors entirely zero* — and
`recover()` reads the log only when a superblock is selected, so on a zero-mirror disk **the log was
never read at all** and the permission was handed out over bytes nothing had looked at (**E-153**,
found at this line's review and measured at a boot: eight bytes at the log head read back as zero).
It is renamed `NothingToKeep` and narrowed twice: no mirror valid, no read failed, **the log's first
sector entirely zero**, and — the hole the implementer found in the architect's own fix — **no mirror
rejected for a version or a geometry this reader does not use**. A `BadVersion` or `BadGeometry`
superblock is a store, not nothing; its log is not where this reader looks, so finding *this* reader's
log head empty says nothing whatever about what it holds.

The report's permitting line says only what was checked: *"no superblock is usable or declares another
layout, and the log's first sector is empty: this boot can recover nothing, formatting is permitted"* —
not *"the disk is empty"*, which is a different and unproven claim.

### Three of the architect's own requirements were wrong, and the implementer refused each

Stated plainly, because the review record is the product here as much as the code is:

- **R8 was unsatisfiable arithmetic.** One powered-on disk yields one `Selection` and one `LogEnd`, so
  no number of boots of one disk can print five markers. The implementer escalated rather than building
  something that appeared to meet it.
- **D7 weighed the wrong cost.** The two-boot shape it specified needed something *inside the shipped
  image* with the authority to destroy the store on command. **D9** overturns it — the runner stages the
  disk — on the architect's own `pre_blk_args` precedent from RFC-0.50-003.
- **R17 was wrong in the direction that matters.** It claimed the compiler held the dangerous half of the
  foreign-layout decision and that only the safe half was left to review. Measured, the opposite: a
  catch-all written in place of the **permitting** group repeats today's answers — **43 + 17 tests pass,
  no warning** — and a fault variant added afterwards is formatted over. The exhaustive match holds the
  *refusing* direction; the destructive one was held by nothing.

**R19** replaces that claim with a check rather than a sentence: a host test reads
`declares_another_layout`'s own source — cut at the test module, comments stripped, the signature
required to be found exactly once — and refuses any arm, or any alternative of an `|`, that does not
name a variant of the type it matches. **Eleven mutations are red by that test and by no other**,
including the two that delete the function with its behaviour unchanged, which fail on its controls.
The implementer also declined to write a comment the architect had worded, because R19 made two of its
sentences false; a false safety claim beside the one decision in this system that destroys data is the
exact defect class this line spent five rounds removing.

### Two records that stated figures they had not measured (E-154, E-155)

The handoff's closing line said *"Twenty-one commits are unpushed, sixteen yours and five mine."* The
range held **22** — 17 and 5 — and the figure was unreachable by construction, because it was written
in the working tree that became the twenty-second commit. **Second occurrence of E-136's class**, in a
document by the author of E-136's own rule. Found by the implementer, who reported it instead of editing
the architect's record. The figure is **removed rather than corrected**: the line now names
`git rev-list --count origin/main..HEAD`, because a number that goes stale the moment it is written is
not made safe by being right once. No gate sees this class and none should — `consistency-check` holds
documents to the tree, and a gate whose answer needs `git fetch` fails when the network does.

**And this entry itself carried the same defect, found while writing the release record (E-155).** The
paragraph above read *"`v1-limitations.md` keeps its 35 rows"*; the table has **36**. The figure was
quoted from `releases/0.53.0.md`'s figure table, which says **35 rows** — correct for the 0.53.0 **tag**
and made stale **eighteen minutes** later by 0.53.0's own tag-and-publish commit `aac36ee` — tag made
10:31:15 JST, that commit 10:49:54 — which added row 36 for E-152 and, by the rule that a released
record is not back-filled, correctly left that table alone.
**So a released record's figure table is a snapshot of one commit, and quoting it at a later cut is
wrong by construction** — the no-back-fill rule guarantees it. Corrected here to the count measured at
the release commit; the structural lesson is in E-155, and the register and limitations counts stated
above are the **release commit's**, which is why they are not restated for the tagged tree.

### What this release does not do, stated plainly

**No service state flows through the store.** The boot path is the only writer of a record in the tree,
and the log holds exactly the one `ServiceState` record a format writes. The store is read, protected
and reported on; no behaviour yet depends on its bytes.

**A node that cannot read its store does not boot, and nothing in the image can clear it.** Refusing is
the property, not a defect — but `init` then halts (the machine stays up; `init` stops), and the shipped
image deliberately carries no authority to format a store on purpose. The only thing that can write a
damaged disk is the test runner, from outside the image. An operator holding one has a correct refusal
and **no supported next step**. That is now said on the crates.io landing page as well as here.

**`Degraded` proceeds.** A store with a rejected record keeps its valid prefix and boots; what follows
the rejection is left as found and ignored, and nothing compacts, re-reads or reports it afterwards.

**The block path is proven only by a write the boot was going to make anyway.** The 512-byte ramp
written to the log's own first sector is deleted rather than relocated, so `M6: block write ok` now
follows the first real write — which means a boot that *keeps* its store prints nothing at all about
block I/O.

---

## [0.53.0] — 2026-12-03 — The store can be read back, and the seven documents that said it always could

**No new RFC, for the second consecutive milestone.** `cargo xtask rfc promote 0.53.0` refuses in the
same words 0.52's did: nothing in `rfcs/accepted/` names 0.53. The work was scoped in handoff documents
the repository does not carry, which is a governance fact worth stating rather than repeating silently.

**Accepted limitations rise 5 → 7** — the first rise since 0.49, and the right direction for what was
found. The register stands at **150 entries, 7 accepted, 0 open**: **E-148**, **E-149**, **E-150** and
**E-151** filed, **E-148** and **E-151** closed. `v1-limitations.md` grows **33 → 35 rows**.
`consistency-check` holds at **36 subchecks**; host tests rise from 1209 / 1936 to **1239 / 1971**; the
ABI snapshot is **purely additive, 632 → 635**.

### The state store can be read back, validated and recovered — by a function that cannot write

`fjell-store-format` gains `recovery` (1,223 lines, 26 new tests). Its input is a `SectorSource` with
exactly one method, `read_sector`, and **no write of any kind**: the constraint *"recovery must never
destroy what it cannot parse"* is **unexpressible** in the module rather than merely forbidden in its
documentation. It verifies the record checksum, selects between the two superblock mirrors by
generation, ignores a partial tail and recovers the valid prefix, and it answers with one of five
verdicts — `Healthy`, `Recovered`, `Degraded`, `NeverFormatted`, `Unrecoverable`. Only
`NeverFormatted` permits a format, and it requires **both mirror sectors to be entirely zero**: one
stray byte anywhere in either, or one sector the device refused, is `Unrecoverable`. That bound is
tested exhaustively over all 1,024 mirror offsets rather than sampled.

**`RECORD_HEADER_VERSION` moves 1 → 2 with the byte layout unchanged**, because what changed is the
*meaning* of four bytes that had always been zero: `RecordHeader::seal` now computes a CRC32 over the
header's covered fields and the payload, and a version-1 record reads as `BadVersion` rather than as a
record whose checksum happens to be zero — the refusing reading rather than the trusting one.

### A format specified in seven documents and implemented in none (E-148)

Writing that code against the specification rather than against the four `store` test markers is what
exposed it. **Seven documents described a store that detected record corruption by CRC32, chose between
mirrors on read, ignored a partial tail and recovered a prefix. None of it existed.** `RecordHeader::new`
wrote `crc32: 0`, `is_valid()` compared only the magic, and **no read path for a superblock, record or
log existed anywhere in the tree.**

The sharpest part is that the tree said so in writing, beside the documents that denied it: the crate's
own doc comment read *"`crc32` is written as it stands and is `0`"*. **Specification and implementation
disagreed in prose, in one repository, for eight milestones.** No gate could catch it — the frozen
schema pins the *layout*, which was correct throughout, and a frozen byte layout says nothing about
whether a field is computed.

Four of the seven were found by **this cut's criterion-8 re-read, after the erratum had been filed on
three**, and the most consequential is `docs/src/security/threat-model-v0.1.md`, which asserted under
the heading *Current enforcement* that the store *"is rejection-checked on recovery"*. A threat model is
what an auditor reads to learn what protects an asset. Also corrected: the negative-test catalogue's
STORE section, `tests/qemu/profiles/store.toml`'s header comment — which contradicted
`not_gated_reason` **five lines below it in the same file** — and two rows of the evidence-export audit
claiming a *"recovery log"* that has never existed. Every correction is a dated note; no text above it
was edited away.

### The trust report said "0 passed, 0 failed  [PASS]" (E-151)

Found at this cut, by reading the regenerated `releases/trust-report.txt` **diff** rather than only
checking that the step exited 0. §6 *CI EVIDENCE* ended with `Host tests   : 0 passed, 0 failed
[PASS]`, in a project with **1,239 host library tests across 62 targets**, all passing.

The cause is two lines. The tool ran `cargo test --workspace --lib --exclude fjell-proptest` — a copy
of Gate 1's command **missing its `--features fjell-sxt-crypto/crypto-profile-development`** — so it
hit that crate's deliberate `compile_error!`, parsed **zero** `test result:` lines, and reported a pass
because the verdict was `if failed == 0`. **The exit status was never read.** A command that never
built produced exactly the evidence the verdict was looking for: *an assertion whose evidence the
assertion itself provides*, in the artefact a reader opens to decide whether to trust the release.
`0.52.0`'s committed trust report carries the identical three lines.

Gate 6 checks the report has six sections, not that a section is true, so it passed on every cut. The
tool now asks `cargo_metadata::host_lib_test_argv()` instead of spelling a copy beside it — **one
computation, two callers**, which is E-146's lesson in a third place — reads `o.status`, and decides
the line in a pure function that answers `UNKNOWN … no verdict is stated for a run that did not
happen` when the command failed **or** printed nothing. Mutation-proved in both directions: restoring
the fail-open guard goes red naming two tests, and re-spelling the argv as a literal goes red naming a
third, which reads only the file's production half so it cannot pass on its own search string. The line
now reads **`1239 passed, 0 failed, 62 target(s)  [PASS]`**, equal to what `cargo xtask
host-lib-tests` reports on its own.

**What remains, and is not filed as an erratum because nothing false is printed:** §6's *"Latest
test-all run"* means whatever ran last, which at a cut is always the rehearsal's `--no-qemu` run, so
the trust report shows `PASS: 6 | SKIP: 32` beside a cut whose criterion 5 ran **37 of 38 tiers**. The
skip count and its reason are both on the page; the weakness is that the artefact shows the weakest
run it can find. A 0.54 candidate.

### The restart decision is a pure function, with a failure that names it

`fjell-service-api::restart` extracts the service manager's restart decision into `respond` and
`restarts_after_fault`, both `const fn` over plain values. The behaviour is unchanged and the binary is
**byte-identical** — proven here by building the pre-bump tree in a scratch worktree and finding every
committed prebuilt reproduced exactly — so the refactor's purity is a measurement rather than a claim.
Breaking it deliberately (answering `GoneUnexpectedly` as `Fault`) goes **red naming three tests**,
including *the operator kill sentence is said once and only for a restartable entry*.

### What this release does not do, stated plainly

**The boot uses none of it.** `init` writes superblock A and the first log sector unconditionally, on
every boot, without reading them, so a damaged store is overwritten before anything examines it, and
**mirror B has never been written at all** — the write that looks like the mirror write targets
mirror A a second time, while the boot-control block eight lines below it correctly writes both. The
recovery property therefore **holds of the module and fails of the system**, and the recovery report has
never been printed where an operator could see it. That is **E-149**, accepted, tracked 0.54, with the
remedy named rather than left open.

Found beside it at this cut: `init` writes a 512-byte ramp pattern to **LBA 193 — the log's own first
sector** — as a block-I/O smoke test, spelled as a literal rather than the constant, three statements
before the log's first record is written there. It is invisible today only because E-149 erases it every
boot, and **fixing E-149 by itself would make it fatal**: an interrupted boot would leave garbage at the
log head, recovery would correctly refuse to format, and the node could not proceed. That is **E-150**,
and it makes the two one change rather than two. The `store` tier remains `release_gated = false` with
all four markers unemitted: in row 17's words, it still could not fail.

---

## [0.52.0] — 2026-12-01 — The guides, the figures, and two bounds removed

**No new RFC.** `cargo xtask rfc promote 0.52.0` refuses, correctly: this milestone produced **dated
appends to a settled RFC** (RFC-0.51-003, items C and D) rather than normative text of its own, and
nothing in `rfcs/accepted/` names 0.52. The work is **two errata closed by removing the thing they
described**, four small items, and the first milestone whose subject was a question the owner asked
about documentation.

**Accepted limitations fall 7 → 5.** The register stands at **146 entries, 5 accepted, 0 open**:
**E-145**, **E-146** and **E-147** filed, and **E-144**, **E-145**, **E-146** and **E-147** all closed.
`consistency-check` grows from 35 to **36 subchecks**, host tests from 1139 / 1884 to **1209 / 1936**.
`v1-limitations.md` holds at **33 rows**, two of them rewritten as what-remains rows.

### The release workflow no longer waits for CI (E-144)

Push CI went **6 → 30 → 77 minutes** across three cuts against a 30-minute wait, so **every cut's first
verify run failed and had to be re-run by hand.** The bound is **removed, not raised**:
`RELEASE_CI_WAIT_MINUTES`, its compiled default and the polling loop are deleted, and a host test scans
only the production half of `release_preflight.rs` — everything before `#[cfg(test)]`, so it cannot be
satisfied by its own search strings.

`release-preflight` now reads CI **once**: `success` → ready, any other conclusion → **refused**, still
running or no run yet → **deferred**, having published nothing. `release.yml` gained a second trigger,
`workflow_run` on `ci` completing with `branches: [main]`, which finishes the deferred case. `publish`
runs only on `needs.verify.outputs.ready == 'true'`, written only by an **online** `Ready`, so an early
death leaves it unset: the shape **fails closed**. `ci.yml` fires on `push: branches: [main]` only, so
CI for a release commit always comes from the main push — which is what the filter requires — while the
weekly schedule and `workflow_dispatch` runs are excluded, so **a dispatch cannot trigger a publish**
and criterion 9's dispatch run stays evidence rather than becoming an action.

**This release is that path's first real execution.** It was built and judged entirely from the tree;
no `workflow_run` event had ever reached it. Recorded as `v1-limitations.md` row 32.

### Every figure on the first-contact page is derived (E-146, E-145)

**The page a stranger meets first had three wrong figures, and the two that were right were the two a
gate already checked.** `README.md` claimed **286** audited `unsafe` boundaries — twice — against
**362**; **32** MMIO sites against **43**; **20** in-scope threats against **23**. Both audit figures
went stale at the moment the project *fixed the instrument producing them*: E-131's fix raised the
`unsafe` count and E-125's re-scoped the MMIO one, and each milestone left this page quoting the
pre-correction number, in a sentence that hands the reader the command disproving it.

`landing-page` now derives **all six**: the threat count from the parser that owns it, the
architecture-decision-record count over one named subtree, and the two site counts from **library
targets added to `fjell-unsafe-audit` and `fjell-mmio-audit`** — whose binaries now *call* that library
rather than keeping a copy, because two paths computing one number is how a figure drifts. Both
binaries' stdout, stderr and exit code were captured across **26 invocations**, six on a scratch
repository with real findings, to prove the move changed nothing.

### `cargo xtask --help` named 19 of its 39 subcommands (E-147)

**`fleet-demo` was among the twenty missing, while `README.md`'s own Quick Start tells the reader to run
it** — so a newcomer who followed the documentation and then asked the tool what it could do was told
the command did not exist. Nothing listed was fake: the help under-reported, it never offered something
that cannot run. The new **`xtask-help`** subcheck holds the list equal to the dispatch in both
directions and fails loudly rather than vacuously if it ever reads no arms at all.

### The new-user and installation guides

Six defects, found by reading them as a stranger. The Quick Start's QEMU version check **failed on a
correct installation** (*"expect 8.2.x"* against 11.1.3 locally and 8.2.x in CI, both passing), and the
sibling tutorial named a *different* wrong version; the FAQ answered *"does Fjell run on real
hardware?"* with *"Not in v0.20"*, thirty-one milestones late. Quick Start also gained the **failure
path it never had** — while the fleet tutorial has carried a *Common failures* table since v0.10, so a
newcomer whose **first** command failed had less help than one whose seventh did — built only from
messages the commands really print, including the keystroke the guide cannot do without.

### Four small items

**A release record's `closes E-nnn` is checked against the register** (E-142's remedy): **96 references
in 24 of 31 records**, each resolving to a CLOSED entry, with five possessive references counted and
reported rather than judged. **`task/destroy.rs` earns tests** — `destroy_inner` cannot be driven on the
host and its header now says so, but the classification it branches on is tested over **every** state,
and a new reuse-sequence test across the task table *and* the CSpace catches **E-141's defect on the
host for the first time**. **The unchecked-right set is derived**, the hand-written list deleted — and
the first derivation found **eight, not seven: `IRQ_UNBIND`**, whose own doc names
`sys_irq_unbind`, *a syscall that does not exist*, removed from the UART grant in passing. **The
`Endpoint` grants are measured**, by a trace built for two boots and then removed byte-exact:
**`init`'s 11 are already minimal**, while twelve images holding the slot-0 grant exercise `RECV` and
nothing else — **no grant was narrowed**, because the instruction was *measure, don't judge*.

### What did not ship, and why

**The operator-kill case.** 0.51 built a task the system can bring back; the other half — a service
someone else killed **stays** dead, and an operator is told so — **does not ship, and the reason is
structural rather than a cost.** The kill right and the handle to a supervised service are held by
**disjoint principals, by design**: `neg-test` holds `TASK_KILL` and no handle; `init` holds the handle
and explicitly **not** the kill right (*"would have armed `init` to destroy any task the day `TaskKill`
was dispatched"*, RFC-0.49-001 D2); and `service-manager` holds both but is the one actor whose
destruction the code deliberately does not count. Every way to bridge that gap either reverses a ruling
made to prevent it or has `init` confer a task handle on a fixture — which the eight existing profile
triggers do **not** precedent, since each couriers only an externally injected byte carrying no
authority. **`service-manager`'s "NOT restarting" decision therefore still has no RED anywhere**: it is
unexercised at a boot and unmutatable on the host, which is recorded rather than papered over with a
hollow test, and extracting it is the first item of 0.53.

---

## [0.51.0] — 2026-11-30 — A task the system can bring back

Three lines, four small items. **Accepted limitations fall 7 → 5** — the first fall since they rose
5 → 7 at 0.49 — and the register stands at **141 entries, 5 accepted, 0 open**: **E-134** and
**E-138** closed, **E-141** and **E-142** filed and closed. `consistency-check` holds at **35
subchecks**, `release-rehearsal` grows from 12 gates to **17**, host tests from 1081 / 1810 to
**1139 / 1884**.

0.49 made a task stoppable and its slot reclaimable, and said plainly that nothing refilled the slot.
**This release closes that cycle** — the frames come back, a service restarts under a policy, and a
quota bounds it — and fixes the two things 0.50 found out about its own gate set.

### A task the system can bring back (RFC-0.51-001, closes E-134's residue and E-141)

**The walker two milestones deferred was never needed.** `FrameOwner` carried `task: TaskId` on every
per-task frame class **except** `KernelPageTable` — the allocator's own doc said so — so the frames are
now **tagged** and freed by tag, with `table_owner` a *parameter* of `map_page`/`remap_page`/
`ensure_next_level` so a missed caller is a compile error rather than a silent leak. A boot-time table
cannot match a task tag, which is why this is the version whose worst case is a faulting task and not a
dead machine. `AddressSpaceId` — **written and never read** — is deleted rather than given the
generation the architect proposed for it.

**And the figure the architect had called "pinned by a committed artefact" could not detect what it was
pinning.** `destroy`'s retained count was `frames_taken − frames_freed`, where `frames_taken` was a
**spawn-time snapshot** — so a page-table frame allocated later by `sys_mmio_map` or `sys_dma_alloc`
was in neither term, and a driver that had mapped device memory printed `26 of 24 frames freed, 0
retained`. It is a read-only walk of the task's own tree now, and **retained is 0 for every destroyed
task**; a driver that mapped MMIO shows 8 table frames against 6, both freed.

**E-141 — and this is the defect that made 0.49's headline feature unusable.** A `CapHandle` packs the
generation above the slot index, and every service image addresses its capabilities by the **raw slot
number**. `destroy` bumped every slot's generation, so a task spawned into a reused slot had its grants
land at a non-zero generation and **every call through one of its own handles was refused
`GenerationMismatch`** — meaning **no restart could ever have worked**. The symptom was an
*intermittent* negative-tier failure that had been in the tree for two cuts. The property that
justified the bump was the architect's, and it is one nothing can exercise: a handle is meaningful only
in its own task's CSpace, the only holder is the dead predecessor, and the per-index structures are
purged by `destroy` in the same pass. Fixed by `begin_incarnation()`, which returns **empty** slots to
generation 0 — so *within* an incarnation the generation still moves on every `cap_delete`/`cap_revoke`
and a task's own stale handle is still refused.

**The restart path:** budget 3, a cooldown read from the Clock capability, a 30 s stable reset, and
**five refusal codes with five messages, host-tested distinct**. The health verdict is **not**
preempted — the owner's ruling — and the restart is reported to `bootctl` beside it. `Scheduler` was
extracted to `fjell-task` and tested. **Its only consumer is the `svc-fault` fixture, and the RFC says
so in those words**: nothing in an ordinary boot is registered as required, and choosing production
services to restart needs an audit of what is safe to run twice that nobody has done.

### No one task can take the mapping table from everyone else (RFC-0.51-002, closes E-138)

The device-mapping table had a global bound of 64 and **no per-owner quota**, where its sibling the
lease table has had both since E-110 — and the asymmetric cost was that `driver-virtio-net` degrades
honestly while **`storaged` exits**, taking `TEST:M8:PASS` with it. **The scope first proposed moving
the test fixture that exposed it; the owner's design bar rejected that** as a workaround kept in the
architecture, because the starvation would stay reachable by any task that maps aggressively.

So: a **per-owner quota of 16 of 64**, counted on the whole `TaskId` and checked **before** the
table-full case, following the lease table's rule **R-Q** — *"so no one task can take the table from
everyone else."* **And the two limits are now two values:** `MmioQuotaExceeded (−45)`, retryable,
beside `MmioTableFull (−46)`, the system is out; `NoMemory` means only the allocator. That split was
already documented twice in `error.rs` and the mapping table was the third table of the shape and the
only one without it.

**Shown by construction, because absence of a flake is not evidence** — the fault had appeared once in
thirteen CI runs. A host test refuses a holder at its share **while entries remain**; and in the `mmio`
profile a peer `driver-virtio-net` completes its scan **between** the hold's begin and end lines.

### A boot grant names the rights it confers (RFC-0.51-003)

All **19** blanket `ALL_NON_META` grants are enumerated; the constant is **a mask, never a grant**, and
`capability-topology` fails a tree that grants it. **Seven rights that nothing checks** are now
conferred by none — the architect's scope said three, and `REPLY` was the seventh, found after the
ruling had named six. `REBOOT` is on `Reboot` capabilities only; it had been on **18 that were not**,
while `bootctl`'s own grant already named the single right.

**Narrowing broke a test's power, not its setup** — the finding worth keeping. E-129's scenario asserts
that the *kind* check refuses a receive on a `LeaseAdmin`/`TaskCreate`/`TaskControl`/`Reboot`, and it
could only show that because the blanket supplied `RECV`: with a named grant the *rights* check refuses
first and **the scenario would have kept printing a green marker while testing something else.** It now
uses four classified `RECV`-only fixtures, and four further scenarios derive their narrowing from what
the slot holds instead of subtracting from the blanket.

**(c) is partial and says so:** four `Endpoint` grants carry their kind's universe rather than a
per-holder minimum — one serves ~25 images — and the exit is **measure, don't judge**: a funnel trace
over a boot that runs every image, with the minimal list read off it. `DELEGATE_ONLY`, deferred four
times, is **decided: not built**, on a tested reason rather than a fifth deferral.

### The small items (RFC-0.51-004) — and the gate set stops over-claiming

**Criterion 3 is Gate 13.** The command whose omission made 0.50's first tag unpublishable is now run
by the runner, and `mdbook` is **Gate 14**. **Gate 15 runs `test-all --no-qemu`**, closing criterion 4
— which E-139's own text had claimed the runner covered *in full* while it ran three of that
criterion's six tiers.

**And the runner stops reading as a claim.** It prints every criterion it did **not** run, by number
and name, derived from the cycle document at run time, and closes with *"ALL MECHANICAL GATES PASS --
NOT THE CUT VERIFIED"*. **`ci-census`** classifies all 21 `ci.yml` jobs against the local set and fails
an unclassified one. **`release-records` now judges the exit-criteria table** against the cycle
document's own criteria list — shown red first on exactly `0.49.0` and `0.50.0`, the two records written
without it. **This record is the first to carry the twelve-row table**, so E-140's remedy applies first
to the record that reports it.

**E-142**, filed and closed here: `releases/0.50.0.md` says its first line *"closes E-134"*, and for
four days the register said `ACCEPTED` while `v1-limitations.md` row 29 — Gate 9's *"single
authoritative list"* — described the defect in the present tense and was **false in every clause**. No
instrument looks: `errata-limitations` only requires an ACCEPTED entry to *have* a row, never that the
row is true. The architect closed four errata at that cut and not the one that milestone's first line
was about.

---

## [0.50.0] — 2026-11-27 — The project's account of itself, checked against itself

Three lines, four small items, **three errata moved** — **E-135 CLOSED**, and **E-137** and **E-138**
filed. The register stands at **137 entries, 7 accepted, 0 open**. `consistency-check` goes from
**30 to 34 subchecks** (`qemu-records`, `syscall-doc`, `dead-tests`, `service-table`), `test-all` from
**37 to 38 tiers**, host tests from **996 / 1719** to **1081 / 1810**.

0.49 made the ABI promise only what it does: a declared syscall is dispatched or it is retired, with a
gate behind it. **That rule was applied to the two source files `syscall-surface` reads.** This
milestone applies it to the three other places the same promise is made — the documents a service
author reads, the kernel logic no test ever compiled, and the syscall 0.49 built that nothing then
used.

**And the one figure in the v1.0 readiness matrix that matched nothing is settled.** The Verus row had
promised *"20 obligations machine-checked"* since v0.18.1, against the four figures
`cargo xtask verus-count` reports — **19 / 26 / 12 / 17**. The owner ruled **19**, the figure for the
set the row describes, after the recommendation had stood unresolved for eight milestones. The word
*"obligations"* went with it: it named no measured quantity, which is how a figure matching nothing
survived inside the release gate while `readiness-summary` passed — that subcheck compares the table's
counts with its rows, never a row's prose with the tool that owns it.

### The kernel's decidable logic runs outside a boot (RFC-0.50-001, closes E-134)

`fjell-kernel` declared a `[[bin]]` and no `[lib]`, so `cargo test -p fjell-kernel` **could not
build** — 19 errors, duplicate lang items — and the **27 `#[test]` functions** in `mm/user_ptr.rs`,
`trap/dispatch.rs`, `lease/mod.rs` and `task/scheduler.rs` had **never been compiled**. Not skipped,
not ignored: never compiled, and counted by nothing. **Nine of them were the kernel's user-pointer
validator** — the predicate deciding whether every pointer the kernel dereferences on a user's behalf
lies inside that user's address space. This project machine-checks capability and lease obligations in
Verus, fuzzes six decoders for 301 s each on CI, and audits 360 `unsafe` sites; that predicate's tests
had not run since the day they were written.

They run now, in **`fjell-user-ptr`, `fjell-lease` and `fjell-task`** — extraction, the pattern this
project already used four times, not a `[lib]` over a kernel that cannot link one. **26 of the 27 test
bodies are byte-identical after the move and the 27th differs only in a `use` path**, which the
architect verified against the previous tag rather than accepting. The **lease seam is the wake**: the
extracted crate owns the table and *returns what must be woken*, and the kernel wakes — because
`revoke` ended in a call reaching the task table, scheduler, capability table and endpoint table on
every successful revocation. A hook trait would have put the kernel's reach back inside the interface
the seam exists to cut.

`cargo test -p fjell-kernel` now **exits 0 with nothing to run** — honest only because **`dead-tests`**
makes zero provably correct, which is why `test = false` and that guard landed in one commit. A green
that says nothing would have been worse than the red it replaced.

**The second deliverable was the test that was never written.** 0.49's `ReadyQueue::remove` left the
`non_empty_mask` bit set on an emptied bucket and **hung the machine**; it was found by booting QEMU,
in a file carrying three dead `#[test]`s — none of which would have caught it. `remove` now has four
tests, shown red against a reconstruction of the defect. **Not tested, and said so:** `Scheduler`'s own
methods, the milestone latch, `task/destroy.rs`.

### The published interface is checked against the interface (RFC-0.50-002)

The Syscall Reference told its reader *"`trap/syscall.rs` dispatches **26** of them. The remaining 9 …
are not dispatched"* and *"This page lists only the 26 that are live."* The truth was **35 declared,
35 dispatched, 0 undispatched**, and **seven live syscalls appeared nowhere on the page** —
`CapInstall`, `IrqAck`, `IrqBind`, `IrqWait`, `MmioUnmap`, `PlatformReboot`, `TaskKill`. Its
*"as-built at v0.21.3"* stamp was not an honest staleness marker either: the page carried `ClockNow`,
added at **0.42**, so its body had been maintained twenty milestones past the date in its own header
while the header kept saying 26.

`kernel.md` was worse because it disagreed with itself. Its §2 heading said *"as-built at v0.21.2, 26
syscalls"* over a table naming 27 and omitting 8; its opening paragraph repeated the same stale 26 four
lines above that table; and its §6 asserted **"Interrupt syscalls are not dispatched"** — **false since
0.25**, naming the wrong driver, over a path `uart-rx` and `uart-rx-unbound` exercise as release-gated
tiers, and citing as its authority the section of its own file that 0.49 had updated to say the
opposite.

**`syscall-doc`** now compares both published tables against `SyscallNumber` — a row naming no variant,
a variant no row names, a row whose number disagrees, the wrapper column, the aliases. **Its red run
was captured before any document was touched**, which is this line's evidence and exists only in that
order. It found two more defects nobody had reported: `CapDelete`'s wrapper was said not to exist (it
has since 0.47) and `ipc_try_send`'s to exist (it does not).

**The instrument that declined this question named one that did not own it.** `doc_counts`'s scope note
excluded *"syscall counts already covered by `syscall-surface`"* — and `syscall-surface` reads three
source files and a TOML, no document. The note now names the checks that do read documents, and says
what is still covered by nothing. **The check 0.22 named for exactly this drift was built, as
`syscall-surface`, and aimed at the enum**; the ground truth in its own handoff — *"35 declared, 26
dispatched, 9 undispatched"* — is, to the number and the name, what the Reference still said 28
milestones later.

### A driver gives back the device memory it does not use (RFC-0.50-003)

0.49 dispatched `MmioUnmap` and **nothing in the system used it**: its only caller was the
negative-test suite. A verb whose sole caller is a test is dispatched but not adopted.

`storaged` now scans from the highest virtio-mmio transport **down** — through `BUS_OFFSETS`, the dead
constant its own comment had described while the loop ascended, silenced by a crate-level
`allow(dead_code)` — and **releases every transport that is not blk**, reporting released, refused and
unmappable separately so that `0 released, 8 unmappable` cannot read as a clean scan. `storaged`'s held
mappings go **8 → 1**; live mappings once the drivers settle, **9 → 2**.

**And the release runs in a gated boot.** Because QEMU assigns virtio-mmio in reverse creation order and
the harness hard-coded blk first, blk was always on the top transport, so a descending scan would have
released nothing in any profile and the production caller would have executed nowhere. An **additive**
`pre_blk_args` lets one profile — `transport-order` — place a NIC ahead of blk; every existing
profile's committed `qemu-command.txt` is **byte-identical**, verified by a test that refuses to pass
on fewer than twenty of them.

**That profile was GREEN under the mutation that mattered, and that is the finding worth keeping.** It
first required only `storaged`'s own line, *"released 1 unused mapping(s)"* — which a scan that
*counted* a release it never made satisfies identically, because a service's report is what the service
believes. It now requires **the kernel's own unmap line, exactly once**, distinguished from the test
suite's unmaps by page count and address. That line is this RFC's Evidence.

### The small items (RFC-0.50-004) — and three errata

**E-135 is CLOSED.** A newly gated QEMU profile could never record its own marker artefacts:
`write_summary` wrote them only when the file was *already* on disk — a deliberate E-040 fix against
ungated milestones leaking files — so a new profile was absent, therefore not written, therefore never
committed, therefore absent. It now keys on the profile being **release-gated**, and **`qemu-records`
compares three sets**: the profile TOMLs, the gated categories and the recorded directories. Three
rather than two for a measured reason — **the two-set comparison E-135 itself proposed as "a one-line
comparison" would still have missed `fleet-demo`**, the profile it was filed for, which belongs to
neither set. `task-lifecycle` and `mmio-unmap` were recorded **by the mechanism**, from real runs;
nothing was hand-seeded.

`fleet-demo` remains recordable by nothing, and is **waived by name with that reason in the gate's own
output**, a waiver that fails the day the profile gains a record. Writing it surfaced something larger:
the demo's four pass markers had been declared in **three** places — the profile, the examples TOML
whose header says it is the one used, and a constant in the runner — **identical in all three and
compared by nothing**, with the runner reading the only copy no document pointed at. `verify` now reads
the profile.

**E-137 filed, CLOSED as a record.** `releases/0.49.0.md` records exit criterion 9 with **one** CI run
where the criterion requires two: `ci-fuzz-run` and `ci-miri` are skipped on push and read only in the
dispatched run, and that record names no dispatched run — so two correctness-gating jobs were not read
for the release commit, or were read and left out, which the tree cannot distinguish. The three cuts
before it each name both. This is the **E-043 family**: the dispatch step exists because 0.31.0 shipped
while every scheduled fuzz run had failed for three months. The cycle document now **classifies** CI
jobs — *correctness-gating* (a red one blocks the tag) and *publishing* (`ci-pages` alone; a red one is
recorded with its run id and what was not published, and does not block the tag) — and
**`release-records` judges criterion 9**, requiring a push-labelled and a dispatch-labelled run id in
the record's own criterion-9 section, above a derived floor. **Section-scoped and label-based because
the architect's first specification, counted over the document, passes the very record it was written
for**: `0.49.0.md` holds three long numbers, two of them a `release`-workflow run id and a Pages
artifact id.

**E-138 filed, ACCEPTED, tracked 0.51** (`v1-limitations.md` row 31). A negative-test fixture fills the
64-entry device-mapping table on every boot — it pins the table's bound the only way it can, by
reaching it — **with no `sys_yield` in the loop**. That is not confined to the fixture: `trap_dispatch`
calls `schedule_next` **unconditionally after every trap**, so the scheduler is consulted between every
pair of maps, and a task picked inside the window meets a full table. The exposures are asymmetric:
`driver-virtio-net` degrades honestly, **`storaged` exits** — `no blk`, taking `TEST:M8:PASS` with it.
**A release-gated tier can fail for a reason that is not the code under test.** Found by measuring a
baseline boot and reported rather than banked; not fixed here, because bounding the fill would destroy
the assertion and the remedy is `init`'s sequencing.

**`service-table`** compares the service table with the tree, which was five programs short. Its
heading no longer states a count at all but the rule — *every program under `crates/services/` and
`crates/drivers/`* — and a rule stated in a document with nothing checking it is the defect this
milestone exists to remove.

### One shape, three times

**An assertion whose evidence the assertion itself provides.** `transport-order` asserting a service's
*report* of an unmap; a pin test grepping the file that contains the assertion; and a criterion-9 check
counting ids it would also have matched as decoys. All three were found by **mutating the thing the
test was about** rather than the code near it, and two of the three were the architect's. It is named
in RFC-0.50-004, which says plainly that no instrument covers it.

---

## [0.49.0] — 2026-11-26 — A task the system can stop, and an ABI that promises only what it does

Two lines, three small items, **three errata filed** — **E-134** and **E-135** ACCEPTED, both about
instruments that report nothing, and **E-136** CLOSED on filing, recording a claim in the previous
release's own record that was false when it was written. The register stands at **135 entries, 7
accepted, 0 open**; accepted limitations rose from 5 to 7 for the first time in four releases, and the reason is
that this milestone looked at its own test evidence. `consistency-check` holds at **30 subchecks**,
`test-all` at **37 tiers** (36 PASS, 1 NOT-GATED), host tests at **996 lib / 1719 bins**.

### A task can be stopped, and its slot comes back (RFC-0.49-001)

Until this release **a task could be terminated only by itself.** There was no kill path in the
kernel, `TaskKill` was a declared `SyscallNumber` variant with no dispatch arm, and a service that
hung — neither exiting nor faulting — held its slot, its address space and all its authority
indefinitely, with no capability anywhere able to stop it. 0.48 had made a privilege *withdrawable*
from such a task; it did not make the task *stoppable*.

And every task that did stop cost a slot permanently: `TaskTable::insert` takes only a slot where
`slot.task.is_none()`, an exited task keeps `Some(task)`, and the only clear lived in a `remove` with
no callers. `MAX_TASKS` is 40 and a measured boot occupies **32**, so a node had **eight spawns for
its entire uptime**, after which every `sys_task_spawn` returned `TaskTableFull` for ever.

**`TaskKill` (43) is now dispatched and means destroy.** A live task gets the death path it never had;
its endpoint, reply-edge, audit-ring, IRQ and ready-queue entries are purged; its CSpace is reset with
every slot's generation bumped; its user frames and kernel stack are freed; and the slot's generation
advances. A task that has already died has only its slot released, **so its exit verdict stays
readable until a `TASK_KILL` holder destroys it** — nothing that reads a dead task had to change.
`service-manager` is the destroyer, and it reads a faulted task's verdict and reports it **before**
releasing the slot.

**Identity is now real, not conventional.** Lease ownership compared a task-table *index* against a
`TaskId` pinned to generation 0, which was sound only while slots were never reused. The 20 production
`TaskId::new(_, 0)` sites are **gone** (five remain, each in a classified function with a reason), so a
new occupant of slot *n* cannot inherit its predecessor's leases, cannot be woken by a stale id, and
cannot receive a reply meant for the dead. `bootstrap-leases` premise 6 — which guarded "`remove` has
no callers" — retired in the same commit that falsified it, with its successor live.

**`TASK_KILL` was already granted, to three tasks, and nobody knew.** `ALL_NON_META` is
`(1 << 26) - 1` and `TASK_KILL` is bit 15, so the blanket conferred it on `init`, `service-manager`
and `neg-test` — dispatching the syscall as the tree stood would have armed a test fixture to destroy
`init`. The right now leaves the blanket and is granted by name to two holders, and
**`capability-topology` prints `ALL_NON_META`'s full 26-right expansion** and counts effective holders
through it, so the next right added inside those bits cannot be conferred on three tasks silently.

**What this release does not deliver is restart.** `service-manager` holds no `TaskCreate`; a slot is
reclaimed and nothing refills it. Giving it that right would make a third `TaskCreate` holder, which is
the condition under which a quota becomes necessary, and that was not sized in this line.

### The ABI declares only syscalls the kernel dispatches (RFC-0.49-002)

`MmioUnmap` was declared in the published ABI and answered `UnknownSyscall`, and `sys_mmio_map` kept
**no runtime record** of what it had mapped — so a live task could not be deprived of a device window
by anyone. It is now dispatched: the map **reserves its record before any page-table entry** (table
full → `NoMemory`, failure → released), and the unmap is capability-checked through the funnel,
owner-only, whole-mapping and two-phase verified. **The device page is never freed**, and that is
observed rather than asserted — the kernel logs the allocator's free count on both sides of every
unmap and the profile requires the absence of any change.

`syscall-surface` reports **35 declared / 35 dispatched / 0 undispatched** and is now **a rule rather
than a record**: the `undispatched` key is retired, the parser refuses it, and a new
declared-but-undispatched variant fails the gate instead of being counted by it.

### What retiring `DmaShare` states, and what it deliberately does not

`DmaShare` (111) is **retired**, not implemented. It was mis-specified: it routed *inter-service*
transfer through *device DMA* memory, and implementing it would have added a cross-task shared mapping
— a third holding the system cannot take back, held by two tasks — to the release that spent two
milestones proving it can take things back. Its number joins `120` in the ABI's retired-numbers note
and is never reused.

**The requirement it named stays open**, as v1.0 limitations **row 28**. What exists instead is a
32-byte-per-round-trip chunked protocol that this project's own documentation calls *"a
demonstration-scale workaround, not a designed transport"*, and that sentence survives rather than
being rewritten into a design. **Its cost is now measured and pinned by a test**: the widest envelope
the semantic model can hold is 4624 wire bytes, so **147 round trips**, and **294** for one emission
plus one forward hop — upper bounds, with `ceil(bytes/32) + 2` for anything smaller. Those figures had
been published wrong in both directions, as 157/314 from the struct size and as "dozens of round
trips" in the API's own doc-comment.

### The unsafe audit rises **344 → 360**, and this time it is new `unsafe`

0.48's 291 → 344 was a scanner learning to see declarations it had been blind to. These sixteen are
**genuinely new**: the mapping-table statics, the unmap's page-table walk, and two deliberately
faulting reads that demonstrate an unmapped address really is unmapped. Each carries its own `SAFETY`
comment and a supported category; 0 missing, 4 permanent exemptions.

### Two errata filed, none closed, and both are instruments reporting nothing

**E-134** — `fjell-kernel` carries **27 `#[test]` functions that cannot compile**. `cargo test -p
fjell-kernel` fails with 19 errors, because a `no_std` kernel binary cannot link a host test harness,
so not one of them has ever run: not skipped, not ignored, counted by nothing. It was found because
this milestone's own `ReadyQueue::remove` left a bucket's bit set in `non_empty_mask`, **hung the
machine**, and had to be found by booting — in a file carrying three of those dead tests. No published
figure was ever inflated by them, so nothing drifted; what misleads is the source tree.

**E-135** — a newly gated QEMU profile **cannot record its own marker artefacts**, so three of the 27
gated profiles have none. `write_summary` writes them only when `expected-markers.txt` is already on
disk, which is a deliberate fix to stop *ungated* profiles leaking untracked files, and which also
means a new profile is absent, therefore not written, therefore never committed. `fleet-demo` has been
in that state since it was added. Every gated tier's markers *are* still checked — the profile's own
TOML is the authority — so no tier is unguarded; what is missing is the recorded rendering, and it was
found while trying to cite one as evidence.

Neither is scheduled to this release, deliberately: both need code, and code added after a milestone's
verification run does not belong in a release commit.

**E-136** is the architect's own, and about the previous release. `releases/0.48.0.md` states
*"`git diff 0.48.0 HEAD` is **empty**"* as its evidence that E-130's reorder worked — **in one of the
sixty-nine lines that made it non-empty.** The sentence was added by the follow-up commit that appended
that record's tag-and-publish section, so the commit asserting an empty diff is the commit that filled
it. What the sentence was reaching for is true and is what the reorder bought: no source, gate input,
instrument output or build artefact differs between the tag and the commit after it — only the record's
own account of the tag, which cannot exist before the tag. Released records are not rewritten, so the
claim stands and this one states the property in the form that holds.

### The small items

The next GitHub Pages failure will produce **data instead of a third theory**: a read-only probe,
incapable of failing the job, lists the run's artifacts as the API sees them either side of the
deploy. E-133 stays closed with **no mechanism claimed** — two explanations were offered before and
each was refuted by the following run. **The clippy gate was dropped on its own measurement**: six of
the nine tool crates are bin-only, so the instructed `--lib` gate would have covered three crates and
said nothing about the code that runs the gates. The readiness matrix's obligation figure remains the
owner's decision, now open for six milestones.

### What still does not hold

No hardware has ever booted this system. There is no working network plane. Three of the four
measurement-chain events are placeholders. **A reclaimed slot is not a restarted service** — nothing
refills one. Page-table frames are still not freed, so a boot has roughly 5,000 destroy-and-respawn
cycles rather than an unbounded number, and that bound is now measured (18 of 24 frames returned per
destroy) rather than derived. Lease revocation still reclaims no resource: not a DMA frame, not an MMIO
mapping — and whether it should is stated as an open question rather than answered by implementation.
There is no designed bulk transport.

---

## [0.48.0] — 2026-11-25 — Authority that can be taken back, and an audit that can see

Three lines, one small item, **five errata closed** — **E-093**, **E-130**, **E-131**, **E-132**, **E-133**,
the last four filed inside the milestone. The register stands at **132 entries, 5 accepted, 0 open**: the
fewest accepted limitations this project has carried. `consistency-check` is **30 subchecks** (27 at
0.47.0). The ABI moved **+6 items**, 559 → 565, with 0 removed and 0 changed. Host tests: lib **970**,
bins **1679** (919 / 1608 at 0.47.0).

**0.47 made the kernel's authority decisions happen in one place. 0.48 asked what that place can
undo** — and the answer was *nothing granted at boot*. Fixing that exposed two instruments that had
been reporting on work they could not see.

### Authority granted at boot can now be withdrawn (RFC-0.48-001, closes **E-093**)

`RFC-v0.7.4-003` removed kernel-local recursive revocation on the premise that **every meaningful
capability has a lease**. Nothing enforced that premise, so for the whole life of the project **no
authority granted at boot could be withdrawn by anyone**: not the holder's own `cap_revoke`, which
deletes descendants and not the capability it names; not another task's, because capability revocation
never crosses a CSpace; not lease revocation, the only cross-task primitive, because those grants had
no lease. The capabilities affected were the most privileged in the system — `LeaseAdmin`,
`TaskControl`, `TaskCreate`, `Reboot`, `MmioRegion`, `DmaRegion`.

`spawn()` now creates a **boot lease owned by the spawner** before any frame is allocated, and **one
pass binds every capability the task holds**, so no `lease: None` literal had to be edited and a new
grant cannot forget. The lease lives in the subject's TCB, is revoked when the subject exits or
faults, and is deliberately **not** ended by its owner's death — `init` exiting must not strip every
service it started.

**Two named exceptions remain**, each with its reason in the `bootstrap-leases` subcheck:
`neg-test`'s and `sample-service`'s slot 0 stay unbound, because those fixtures bind capabilities to
leases *they* create and a capability binds **once** (E-090).

**What this does not buy, so the claim cannot drift.** Revocation withdraws authority exercised **per
call**; it does not reclaim authority that has become a **mapping**. A revoked `MmioRegion` stops a
task mapping *again*, and pages already mapped stay, because **`MmioUnmap` is declared in the ABI and
dispatched nowhere**. DMA is the counter-example and the proof the project can do this when it
chooses: `sys_dma_revoke` is dispatched, capability-checked, and unmaps the owner's page verified.
`bootstrap-leases` **fails the day `MmioUnmap` is dispatched**, so the claim must be restated rather
than left to rot.

### `MAX_LEASES` 32 → 128

Required by the boot leases: a measured boot has **31 lease holders**, and 32 slots could not also
carry the broker's runtime grants (peak live 17), while `MAX_LEASES_PER_OWNER` = 16 rules out any
single-owner design. The constant moved into `fjell-abi` so `neg-test` derives its bounds from it
rather than from a second literal, with a compile-time assert that the table holds **one lease per
task plus one delegator's whole quota**. **0 Verus obligations changed** — the lease model has no
capacity token.

### Two ABI-visible changes that `abi-snapshot` cannot see

The snapshot hashes the **declarations** of public items, not which register a path writes, so it
moved for neither of these. Boot scenarios are the gate.

- **`sys_lease_inspect` returned the lease id as the epoch** (**E-132**). It wrote the epoch into
  `a0`, the *status* register, and never wrote `a1`, which still held the lease id the caller had
  passed in — so `lease_inspect(id)` returned `id`, as the epoch, for every lease, always. Two
  scenarios compare an epoch before and after a refused foreign revocation, and **that half of each
  claim compared `id` with `id` and could not fail.** The refusal half was always real, which is why
  RFC-0.46-003's mutation table showed those pairs red and the defect survived its own review. Now
  status in `a0`, epoch in `a1` — the project's convention — pinned by
  `NEG:LEASE:INSPECT_REPORTS_EPOCH`.
- **`sys_task_spawn` returns the boot lease in `a2`.** Its wrapper had used `ecall2`, which declares
  `a2` as an input that survives the call — false the moment the kernel writes it. `ecall3` now, and
  `sys_task_spawn_leased` returns both.

### The unsafe audit's headline rises **291 → 344**, and the kernel wrote no new `unsafe`

**The scanner's eyes opened** (**E-131**). `unsafe-audit` classified a line by substring — `unsafe {`,
`unsafe fn `, `unsafe impl `, `unsafe trait ` — and **49 declarations matched none of them**: 41
`#[unsafe(no_mangle)]`, 1 `#[unsafe(naked)]`, 6 `unsafe extern "C" fn` where `extern "C"` sits between
`unsafe` and `fn`, and **one `unsafe impl<T>`**. That last one is the finding: the pattern was
`"unsafe impl "` **with a trailing space**, so eight of nine declarations matched and the ninth was
`unsafe impl<T> Sync for KS<T>` — **a `Sync` soundness claim about the kernel-state wrapper that every
`get_kernel_state()` call in the kernel goes through**, invisible because `impl<` has no space. And
`#[unsafe(naked)]` sits one line above the trap entry stub, so two invisible declarations shared the
function every trap enters through.

The audit now finds every declaration and **refuses a `category=` its operation does not support**:
**344 sites, 344 commented, 0 missing, 4 permanent exemptions, 0 seeded.** New categories
`linker-symbol` and `symbol-export` close a taxonomy gap where six sites claimed
`phys-id-map-assumption` for the address of a linker symbol. **A green means a tag is not contradicted
by the operation beneath it — not that any comment's prose is true**, which the PASS line says and a
test pins; **161 distinct comment texts of 311** remain the measure of the prose review still owed.

### A GitHub Release is published from a tag that has been checked (RFC-0.48-003)

On the owner's request, and on the owner's ruling that it publish rather than draft: **the tag is
already the authorization, so publishing from it bypasses nothing**, and the care belongs in the
trigger. Notes are extracted from the CHANGELOG section for that exact version and the release record
is **linked, never copied**. The bare-tag convention is enforced, so a `v`-prefixed tag cannot fire
it; `permissions: {}` at the top with `contents: write` in exactly one job; every action pinned by a
commit SHA resolved from the API.

**The precondition table has seven rows, one withdrawn, six live, and `release-preflight` went from
nine numbered checks to eight.** Withdrawn is **5**, the tag-signature check, and the reason is worth
recording: **the architect invented it** — the owner asked only for Releases — it caught nothing but
an accidentally unsigned tag, it stopped nobody with push access, and it **duplicated a step the cut
already performs**. The signature is verified at the cut with `git tag -v` before the tag is pushed,
which the checklist now states rather than leaving to habit. Neither `gh release create --verify-tag`
nor GitHub's "Verified" badge is a signature gate: the flag aborts if the tag is absent from the
remote, and the badge is visible, not enforced.

**The correspondence the gate enforces does not hold for history:** of 105 bare tags only 35 have a
CHANGELOG section and 27 a release record; it is total **from `0.21.3` on**, so the floor is
**derived** rather than written. And the tag checks **cannot** live in `consistency-check`, which is a
pure function of the committed tree — tags are not in the tree, and when Gate 12 runs the new tag does
not exist yet.

### The small item

**E-130 closed.** The pre-publish landing-page re-read moved **before** the tag, because
`cargo publish` packages the working tree and a correction found after the tag put the publish ahead
of it — twice in three cuts. Only the logo-URL fetch still needs the tag. A publish precondition in
the cycle requires `HEAD` to be the tag's commit with a clean tree, and **was run against the real
0.47.0 failure, which it refuses**. The 28th subcheck `landing-page` derives the crates.io page's
accepted/open figures from the register, gates the root `README.md`'s readiness and `done/` counts the
same way, and **fails if either page states a count of gates**. It caught this very cut: the root
README still said 238 files in `done/` where the folder holds 241.

### The cut's own CI could not deploy its documentation twice, and 0.46.0 called that transient

**E-133.** `ci-pages` ran on every `main` event but `pull_request`, so **criterion 9's dispatch of the
release commit re-deployed a tree the push run had already deployed.** Both runs upload an artifact
named `github-pages`, and in the queued (dispatch) run `deploy-pages` reports **`Found 0 artifact(s)`**
for an artifact its own run finalised seconds earlier.

**At this cut the re-dispatch failed identically, which is what disproved "transient."** The 0.46.0
record had diagnosed the same failure as an artifact-store race and resolved it by re-dispatching; that
re-dispatch happened to pass, and **a single success was generalised into a mechanism.** `ci.yml`'s
concurrency note had said since the 0.32.0 cut that both deploys serve the same commit and the second
is redundant — the redundancy was known, that it *cannot succeed* was not.

`ci-pages` no longer runs on `workflow_dispatch`: the push run deploys the release commit's
documentation, and the dispatch exists to exercise `miri` and `fuzz-run`, which it still does. **A job
removed from an event where it could not pass, rather than an accepted-risk statement written for a
misconfigured trigger.** `releases/0.46.0.md` keeps its false claim — released records are not
rewritten — and E-133 is what makes it findable.

### What still does not hold

- **MMIO mappings cannot be reclaimed** — `MmioUnmap` is declared and dispatched nowhere (row 7).
- **The readiness matrix's "20 obligations" matches none of the four figures `verus-count` states**
  (19 / 26 / 12 / 17), for a fourth cut. It is the owner's ruling, not an edit.
- **`DELEGATE_ONLY` is still not taken** — a negative right deserves its own RFC against a
  `Delegable` kind and an install-source table.
- **E-073, E-095, E-122, E-004** unchanged; **E-014** is the standing class these milestones chip at.

---

## [0.47.0] — 2026-11-23 — The project stops claiming authority it does not enforce

Two lines, four small items, **four errata closed** (**E-126**, **E-127**, **E-128**, **E-129**, all
filed inside the milestone) and **E-012 closed** after four months as an accepted limitation.
`consistency-check` is **27 subchecks** (25 at 0.46.0). The ABI moved **+14 items**, 545 → 559, with
**0 removed and 0 changed**. `unsafe` sites **298 → 291**. The register stands at **129 entries, 7
accepted, 0 open** — E-012's closure took it to 6, the fewest this project has carried, and **E-130**
was then filed during the cut itself: the cycle's step order can put a publish one commit ahead of its
tag, which it did here.

**0.47 is the milestone where the project's own statements become true.** Every item began as a
document, a module doc or a comment asserting a rule that nothing enforced — and the first of them was
the architect's, published in four places at 0.46.

### Two lines

- **`require_cap` becomes the sole authority path, in fact** (RFC-0.47-001, closes **E-126** and
  **E-129**). The 0.46 record said `DELEGATE_ONLY` was blocked because a single capability funnel
  *"and there is none"*. **The funnel had existed since v0.2.0**, and its own module doc called it
  *"the sole production authority-checking path"*. The real defect was the opposite shape: **three
  paths and three check orders**, with `cap_copy`/`mint`/`revoke`/`inspect` testing the lease
  **before** the right — so one input, a capability lacking the right **and** carrying a revoked
  lease, produced two different ABI answers depending on which path served the syscall. One body now
  sits behind `require_cap`, `require_cap_any_kind` and `require_held`; `check_right`, the four inline
  copies, the CSpace scan, `build_msg`'s duplicate kind check and a second `CapError`→`SysError` table
  are deleted.
- **The lifecycle policy's kept rules are written down** (RFC-0.47-002, closes **E-128**).
  RFC-0.25-002 decided to keep five things from the in-repo policy — `Accepted`,
  `Implemented-with-Errata`, `Closed`, the drift/errata rule and the required-sections list — and
  **they landed** (`be8cf6f`, whose message records them *"verified independently by name"*). Then
  `4d8044a`, an untitled **"RFC 000 life cycle policy: revised"** with no commit body, deleted every
  one of them and reinstated the general-purpose shape RFC-0.25-002 had analysed and rejected. For two
  months **the rule that every disposition in the errata register applies was citable from no
  normative document.** RFC 000 now defines six states with the drift rule inside the definition of
  `Implemented`; `status.rs` **parses** that table rather than holding a vocabulary of its own.

### The ABI-visible changes, and the gate that cannot see them

**Three classes of behaviour changed, deliberately** (RFC-0.47-001 D2):

| Class | Before | After | Syscalls |
|---|---|---|---|
| **order** — lacks the right **and** lease revoked | `LeaseRevoked` | `PermissionDenied` | `cap_copy`, `cap_mint`, `cap_revoke`, `cap_inspect` |
| **kind vs right** — non-endpoint capability lacking the IPC right | `PermissionDenied` | `WrongType` | `ipc_send`, `ipc_call` |
| **kind** — non-endpoint capability **holding** the IPC right | *accepted as an endpoint `object_id`* | `WrongType` | `ipc_recv`, `ipc_try_recv` (**E-129**) |

`PermissionDenied` is the right answer for the first class on a **disclosure** argument, not merely a
consistency one: telling a caller that lacks the right at all that a lease was revoked discloses the
state of an object it has no authority over. A stale handle now answers `GenerationMismatch` and an
empty slot `SlotEmpty` through **every** path, because the canonical `to_sys_error` is the only map.

**`abi-snapshot` cannot see any of these three classes**, and a reader should not assume otherwise: it
hashes the *declarations* of public items, not what a path returns. The snapshot moved **+14** for the
new functions and markers and would not have moved for any of the behaviour above. **Boot scenarios
are what gate them** — seven `NEG:CAP:RIGHT_BEFORE_LEASE:*` markers and
`NEG:CAP:RECV_REFUSES_NON_ENDPOINT`.

### E-129 — the receive path never checked a capability's kind

Found by the implementer while answering an open question in the handoff, and **demonstrated on a real
boot** rather than argued: `sys_ipc_recv` and `sys_ipc_try_recv` took `object_id` from whatever
capability carried the `RECV` bit. `RECV` is inside `ALL_NON_META`, and the tree grants `ALL_NON_META`
to `LeaseAdmin`, `TaskCreate`, `TaskControl` and `Reboot` capabilities **whose `object_id` is 0** — so
all four polled endpoint 0 through a capability that is not an endpoint. **It was not a leak**, because
nothing sends to endpoint 0, and that accident is what held the invariant. `object-zero`, the subcheck
that gates *"no task can receive on endpoint object 0"*, reads **`Endpoint` installs only** and was
green throughout; its scope statement is corrected too.

### The two new gates

- **`authority-funnel`** (27th subcheck) fails an authority check outside the funnel, and — the half
  `unsafe-audit` cannot make — a `SAFETY` comment claiming `require_cap` validated a handle in a
  function that reaches no funnel entry. Against the kernel as it stood before the fix it reports
  **26 findings**, including **exactly the seven false SAFETY claims** the architect had derived by
  hand, by a different method. It also caught what nobody had: **`sys_cap_install`, written in 0.46 by
  the author of E-126's false claim, had itself hand-rolled the funnel.**
- **`rfc-policy`** (26th subcheck) checks the state vocabulary three ways, the drift rule's presence
  **by name** at both ends — the half RFC-0.25-002's own checklist asked for and never got — and that
  every `Implemented-with-Errata` RFC is named in the register.

**The restored rule's first harvest: four RFCs re-marked `Implemented-with-Errata`** — `RFC-v0.12-002`
(E-004), `RFC-0.41-002` (E-129), `RFC-0.33-003` (E-073), `RFC-v0.7.4-003` (E-093). **Three predate the
deletion, so the rule was not being applied while it was still written down.** The count rises 12 → 16,
and `rfc-evidence` now binds on **8** RFCs where 0.46.0 had six.

### Four small items

- **E-012 closed after four months.** The v1.0 checklist's Step 9 signed
  `target/release-bundles/*.bundle`; nothing writes that path. Step 9 is now a pointer and the work is
  **Step 12b**, and what closes the entry is that the commands were **run verbatim** on the real 5.9 MB
  archive with two controls — a wrong public key gave `FAIL — SigVerifyFailed`, one appended byte gave
  `FAIL — Tampered`. The loop had never been run once.
- **The README's tier count is derived and gated**, not hand-edited as it was at the 0.46 cut.
- **`cargo xtask verus-count`** states the readiness row's candidate figures *with their definitions*
  and gates nothing: release-required prover-verified items **19**, all targets **26**,
  release-required named ids **12**, all targets **17**. The row promises **20**, which matches none of
  them, and remains the owner's to decide.
- **E-127 filed and closed:** the `CAP_REVOKE` confused deputy that RFC-0.46-003 had already fixed
  without any register entry.

### What still does not hold

- **`DELEGATE_ONLY` is still not taken**, and now for a stated reason rather than a false one: a
  negative right is a design smell that deserves its own RFC against a `Delegable` kind or an
  install-source table.
- **E-093 — an unbound capability's copies have no recursive revocation at all**, deferred to 0.48 on
  sequencing; its subject RFC now says so in its status.
- **The 37 mismatched `SAFETY` justifications** of the architect's proposed third line are unstarted:
  of the 50 `unsafe` sites taking a static-mut reference, 37 carry a justification that does not
  describe that operation. `unsafe-audit` checks that a comment *exists*.

---

## Previous releases

This file holds the most recent sections. How many is stated in `docs/src/releasing/v0-release-cycle.md`. The older ones were moved, word for word, to a page in [`docs/src/history/`](docs/src/history/) that is named after their version: 0.46.0 is on `changelog-0.4x.md`, and 0.8.0 on
`changelog-0.0x.md`.

The bracket around a version links to its release record in `releases/`, where there is one.

---

[0.56.0]: releases/0.56.0.md
[0.55.0]: releases/0.55.0.md
[0.54.0]: releases/0.54.0.md
[0.53.0]: releases/0.53.0.md
[0.52.0]: releases/0.52.0.md
[0.51.0]: releases/0.51.0.md
[0.50.0]: releases/0.50.0.md
[0.49.0]: releases/0.49.0.md
[0.48.0]: releases/0.48.0.md
[0.47.0]: releases/0.47.0.md
