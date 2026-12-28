# Fjell OS — Changelog

All notable changes to this project are documented in this file.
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

## [0.39.0] — 2026-10-28 — The chain says who, the head can be read, and two memory defects close

Four RFCs, **four errata closed** (**E-096**, **E-097**, **E-098**, **E-099**).
The measurement chain's `source` is now derived from the kernel-attested sender
instead of the caller's word, so three events per boot stopped claiming a service
that had no part in them. The chain head is readable by `diagnosticsd` and
published in the signed bundle beside two counts that say how much of the chain
the kernel actually digested — one of four — so making it readable does not let
a mostly-placeholder chain read as measured. And two memory defects close.

**0.39.0 closed a cross-task memory hole that was live from v0.8.x through 0.38.0**
(**E-099**): a revoked DMA frame returned to the general pool with the revoking
task's `R`/`W`/`U` mapping intact, so a DMA-capable service (`STORAGED`,
`DRIVER_VIRTIO_BLK`, `NEG_TEST`) could read and write another task's memory. It is
stated here because someone deciding whether to try 0.38.0 or earlier should meet
it without going to the register. There is no security advisory: the kernel has
never been distributed as a runnable artefact and the product has not been placed
on the market, so there is no one to notify; that ruling changes if anyone ever
deploys 0.38.0 or earlier. **The same applies to E-097**, over the same window: the
kernel's 4 MiB stack was only half reserved in the frame allocator, so the allocator
handed tasks frames the kernel stack then overwrote on every trap. It showed as a
live service's text page reading back as zeros. Whether a task's own stack page could
also have read kernel stack residue was **not demonstrated**.

### Fixed — `source` was the caller's word, and three events per boot claimed a service that had no part in them (RFC-0.39-001, closes E-096)

`measuredd`'s `APPEND_EVENT` decoded `source` from the request and recorded it,
while the kernel-attested sender it had received went unused. `init` appended its
three placeholder events declaring `Verifyd`. Now:

- **`source` is `measuredd`'s decision.** It comes from the operation plus the
  attested sender: `init` records as the new `Init`, eleven services record
  themselves, every other appender is refused (`PermissionDenied`), and there is no
  default arm. The old source byte is reserved and a non-zero value is refused
  (`InvalidSource`), not ignored. `MeasurementSource` now means *who produced the
  measured fact*, which is why the boot image-set event stays `Kernel`.
- **`APPEND_IMAGE_SET` is `init`-only**, so `source: Kernel` cannot be obtained by
  holding the capability. An unknown kind or subject byte is refused instead of
  being recorded as `BootEvidenceImported` / `BootEvidence`.
- Chains recorded before this release asserted `Verifyd` for those three events;
  that was never attested, it was what `init` put in the request.

### Changed — the chain head is readable, and the bundle says how much of it is not computed by the kernel (RFC-0.39-002)

`DIAGNOSTICSD` slot 4 is installed as a `CALL`-only capability to `measuredd`, and
`measurement_head_available` reads `true` when `measuredd` answers. The signed
diagnostic bundle (`DIAG_BUNDLE_VERSION` 3 → 4) carries, beside the head,
`measurement_event_count` and `measurement_events_kernel_digested` (4 and 1 on a
normal boot), zeroed by the encoder while the head is unavailable. The second is a
**structural** count — events whose digest arrived by the path where the kernel
produced it — not a count of "real" measurements, which `measuredd` cannot know.
`diagnosticsd` reads the counts before and after the head and reports the section
unavailable if they changed. `remote-diag` asserts the head against an independent
host derivation, not merely that it is present. The measurement section of
`BundleBuilder::new` is now one `Option<MeasurementReport>`.

### Fixed — a live service's text page read back as zeros (RFC-0.39-003, closes E-097 and E-098)

`link.ld` places a 4 MiB kernel stack in BSS. The frame allocator reserved only its
first 2 MiB, by the coincidence that an unused boot-allocator window began where the
stack does; the upper 2 MiB was free and was handed to tasks. Trap entry resets `sp`
to the top of the stack on every trap, so the kernel wrote its stack through whichever
task's text, stack or page-table frame sat under it. Which task depended on allocation
order, which depended on host disk timing — hence the failure on btrfs and not on
tmpfs. The whole stack is now reserved, and **`kmain` refuses to boot** if any frame
under `__stack_top` is free. The allocator now has a real owner map (`owner_of` always
answered `None`). The four DMA release sites share one helper that checks the allocator
records the frame as a DMA frame held by the releasing task **before** zeroing it, reads
the zeroing back, and reports a refused free instead of discarding it (E-098).

### Fixed — a revoked DMA frame stayed reachable (RFC-0.39-004, closes E-099)

`sys_dma_revoke` now unmaps before it frees, in this order: read the owner's page-table
entry and require it to be the frame the region records; unmap it; require the frame
removed to match; flush the TLB; zero the frame and read it back; free it. If the unmap
cannot be verified nothing is zeroed or freed. (`unmap_page` clears the entry before it
returns the frame, so checking only its result would have cleared a wrong entry — the
failure the unmap had been blamed for since v0.8.x.) `sys_dma_alloc` checks `map_page`'s
result. The new `dma` scenario asserts that a read through the revoked address *faults*,
not that it returns zeros. The old zeroize scenario read the frame back through the
surviving mapping, so it had depended on the hole.

### Known, disclosed, not fixed here

**The signed attestation record is still independent constants and does not capture the
chain (E-094); `last_attestation_available` stays `false`. Three of the chain's four
events are still placeholders (E-095).** Publishing the head does not make attestation
real and does not make the chain fully measured; the bundle's counts say so by number.
**The frame allocator's own unit tests are run by no gate (E-100)** — they live in a
`no_std` binary that cannot be host-built. Also unscheduled: which lease a bind may target
(E-091), lease revocation audited under a code nothing decodes (E-092), cascading
revocation covering only bound capabilities (E-093), and `measuredd`'s `EXPORT_LOG`
(E-087). No published crate (`fjell-abi`, `fjell-os`) changed in this release beyond its
version.

---

## [0.38.0] — 2026-10-24 — The measurement chain measures something, and three authority gaps close

Four RFCs, **five errata closed** (**E-085**, **E-086**, **E-088**, **E-089**,
**E-090**). The kernel hashes the 33 service images it embeds and hands `init`
the digest, so one of the measurement chain's four recorded events is now a fact
about the bytes that booted, checked against an independent host recomputation
for equality. `sys_cap_bind_lease` performs the authority check its
documentation always claimed and a binding can no longer be replaced;
`sys_ipc_try_recv` stops stranding the sender that fed it, and the console
delivers more than one byte per boot.

### Fixed — the measurement chain recorded literals, and its head could not be read whole (RFC-0.38-001)

Every digest `fjell-init` appended to the chain was a literal, so a recorded
"measurement" was not a fact about anything (**E-086**); and `fjell-measuredd`
replied with eight of a digest's thirty-two bytes and rebuilt it from sixteen
(**E-085**). Now:

- **The kernel computes the digest.** At boot it hashes each embedded service
  image and folds the results into one image-set digest —
  `SHA-256("FJELL-IMAGE-SET-V1" ‖ u16 count ‖ Σ(u16 image_id ‖ SHA-256(image)))`,
  ascending ids, the count bound in. The encoding lives in `fjell-measure-format`
  with a frozen description; `compute_chain_digest`'s stream is untouched. Hashing
  33 images (158,660 bytes) costs about 3 ms of boot.
- **It reaches the chain through `BootInfo`.** The kernel maps a read-only page in
  `init` and passes its address in `a1`; `init` sends the digest with the new
  `APPEND_IMAGE_SET` op and `fjell-measuredd` — not `init` — fixes that event's
  kind, source and subject. `init` exits non-zero if it cannot measure.
- **The whole digest travels.** `measuredd`'s reply carries four words;
  `GET_HEAD` returns the full 32 bytes, and `GET_HEAD_STATS` carries the sequence
  and drop count. `init` no longer prints a literal `seq=4`.
- **`diagnosticsd`'s head query is a real call.** It used to send one way and
  then wait on `measuredd`'s own endpoint, which could never have worked.
  `fjell-syscall` gains `sys_ipc_call4`, a wrapper over the existing `IpcCall`.
- **An instrument compares recorded to measured.** The new `measurement` QEMU
  tier demands that both serial digest lines equal a digest the host recomputes
  from `prebuilt/*.bin` with an external SHA-256 — equality, not "non-zero".
  Shown failing on the pre-change tree, on an image altered after the kernel was
  built, and on a digest corrupted in transit.

### Fixed — `sys_cap_bind_lease` checked no authority, and a binding could be replaced (RFC-0.38-002, RFC-0.38-004)

The authority check the syscall's documentation described had been reverted over
an aliasing concern and never reinstated (**E-088**): any task could bind a
capability to any lease, and could rebind to its own revoked lease. It now
requires an active `LeaseAdmin` capability carrying `LEASE_CREATE`
(`PermissionDenied` otherwise) and refuses a revoked lease (`LeaseRevoked`).
A binding is also set once (**E-090**): rebinding an already-bound capability —
to another lease or the same one — is refused with `BadState`, so the cascading
revocation a lease promises cannot be opted out of by the party being revoked.
No current caller depended on the old behaviour.

### Fixed — a non-blocking receive stranded its sender (RFC-0.38-003)

`sys_ipc_try_recv` neither woke a one-way sender blocked in `sys_ipc_send` nor
installed a call's reply edge (**E-089**), so the UART driver blocked in its
send, never acknowledged the interrupt, and the console delivered one byte per
boot — behind nine profiles that each inject a single character. Both receives
now share one completion path.

### Breaking — `fjell_abi::boot::BootInfo` (RFC-0.38-001)

`BootInfo`, in the published `fjell-abi` crate, changed shape. Nothing in the tree
constructed or read one before this line, so no consumer in the workspace is
affected; an out-of-tree consumer would be.

- **Fields added (version 2):** `image_set_count: u16` and
  `image_set_digest: [u8; 32]`, appended after `ram_bytes`.
- **`#[repr(C)]` removed.** The record crosses an address-space boundary as an
  explicit, padding-free, little-endian encoding of
  `BootInfo::WIRE_BYTES` (56) bytes — `BootInfo::to_bytes` / `from_bytes` — and a
  reader that cast the page to the struct would have read a different record from
  the one written. The wire layout is documented field by field on the type.
- **`BootInfo::VERSION` is now 2.** `from_bytes` accepts `version >= 2` (ignoring
  fields a later version appends) and refuses a shorter buffer or an older version.
- **New items:** `BootInfo::{VERSION, WIRE_BYTES, ABSENT, new, to_bytes,
  from_bytes}` and `BootInfoError`.
- **The five version-1 capability-slot fields are kept and hold `BootInfo::ABSENT`
  (`0xFFFF`).** They were specified and never filled by any kernel; they are no
  longer left looking as if they carried a slot number. The `SLOT_*` constants
  beside them are unchanged and were never accurate (init's `TaskCreate` slot is
  28, not 0); that is recorded here, not changed in this line.
- **The kernel now does what the module doc always said:** it writes the record
  into a read-only page of `init`'s address space and passes its address in `a1`.
  Until now it set `a1 = 0`.

Migration: read the page with `BootInfo::from_bytes` over `WIRE_BYTES` bytes and
handle `BootInfoError`; do not cast it to the struct.

### Known, disclosed, not fixed here

**Only one of the chain's four recorded events is real.** The other three —
release, rootfs and policy "verified" — still record the literal `0xAB`, because
nothing in the tree verifies a release, a rootfs or a policy bundle (**E-095**,
unscheduled; `init` labels them as placeholders). The chain measures the service
images only: not the kernel image, configuration, or runtime state. The signed
attestation record is still built from constants and does not capture the chain
(**E-094**, unscheduled). `measurement_head_available` still reads `false` and
`DIAGNOSTICSD` slot 4 stays uninstalled; that half is 0.39's.

Also filed, unscheduled: which lease a bind may target (**E-091**), lease
revocation audited under a code nothing decodes (**E-092**), cascading
revocation covering only bound capabilities (**E-093**), and `measuredd`'s
`EXPORT_LOG` replying with no content (**E-087**, untouched).

---

## [0.37.0] — 2026-10-19 — A bundle gets asked for and produced

Two RFCs, **five errata closed** (**E-078**, **E-081**, **E-082**, **E-083**,
**E-084**). A service that had never been built into the image now runs and
is asked a question; the answer it gives is honest and almost entirely
negative; and the gate that reports "0 warning lines" can no longer be
bought with a crate-level `allow`.

### Fixed — `fjell-fleetd` had never run at all, and `fjell-diagnosticsd` could not be asked anything (RFC-0.37-001)

`fjell-fleetd` was not merely a stub with a dead event loop, which is what
**E-081** described: it had no `ImageId`, was absent from the build list and
the kernel's embedded image table, and its own runtime file had no `_start`
symbol — the one thing every other service's does and the linker script
requires. It had never been cross-compiled and linked as a bootable image,
confirmed by a control: with its panic handler removed, the cross-compile
failed outright. It now is one: a real event loop, never exiting, that asks
`fjell-diagnosticsd` for a diagnostic bundle on a console-byte trigger — not
a real `RemoteDiagRequest` arriving over the network, which stays out of
scope.

`fjell-diagnosticsd`'s receive capability is installed for the first time
(**E-078**), with `fjell-fleetd` as its first real caller. Reaching it
exposed a second defect nothing had ever triggered: it addressed
`fjell-measuredd`'s measurement-head query by tag numbers the server has
never answered — numbers the shared protocol table had, separately, already
assigned to a different service's protocol (**E-083**). Demonstrated failing
against the real `measuredd` before being fixed, and closed on both sides:
`fjell-diagnosticsd` now reads the shared tag declaration, and
`fjell-secure-transportd`'s own tag enum (the source of a second, unrelated
duplication E-083 also named) now reads the same shared declaration rather
than repeating its own copy.

**Fixing the tag mismatch alone would have made the bundle lie.** Sweeping
the defect before writing a line of code against it found that
`fjell-measuredd`'s reply can carry only eight of the chain digest's
thirty-two bytes through its three-word reply — the protocol cannot return
the digest it names, for any consumer, tags or no tags. Installing the
capability and fixing only the tags would have landed a sequence number
inside a 32-byte digest field and reported it as a real, available
measurement. Escalated and ruled before any of that shipped: the
capability stays uninstalled, filed as **E-085** (below), and the
measurement-head field in every bundle this release can produce reads
honestly unavailable instead.

Closes **E-078**, **E-081**, **E-083**.

### Fixed — exit criterion 2's "0 warning lines" could be bought by a crate-level `allow` (RFC-0.37-002)

Thirteen crates carried a crate-level lint suppression; re-derived rather
than trusted, nine suppressed nothing at all and were deleted outright, three
were narrowed to item-level allows each stating its own reason, and one
(`fjell-storaged`, thirteen single-purpose hardware register constants) was
kept crate-level with its reason stated in the file. The thirteenth was
`fjell-netd`'s, and it was hiding something real: a complete, finished IPC
event loop, statically unreachable after an early exit, that the suppressed
`unreachable_code` lint would otherwise have named (**E-084**). The loop was
not deleted — a working implementation is a real loss to lose — and not
wired live, which is a networking feature and out of scope here; it moved
into a function the service never calls, so a reader now meets it as
`dead_code` the compiler names explicitly rather than as a code path sitting
silently after a diverging call.

`cargo xtask build` now also reports a count of surviving crate-level
allows — a figure in the release record, never a gate that can fail the
build on a legitimate, reasoned suppression. Today: one.

Closes **E-082**, **E-084**.

### Known, disclosed, not fixed here

**Every availability flag in the bundle this release can produce reads
`false`, and that is this release's honest answer, not a shortfall.** A
bundle still cannot leave the node: the push capability stays uninstalled
and the push path fails closed every time. The measurement head still
cannot be obtained: `fjell-measuredd`'s reply protocol cannot carry a whole
chain digest in either direction, for any caller (**E-085**, unscheduled —
filed and ruled this milestone, found while wiring the first real caller the
protocol has ever had). The other three fields have never had a source,
unchanged since 0.36.0. A release that closes five errata and makes a dead
service plane live must not read as having made diagnostics work: what it
produces is a bundle that says, correctly, that it could not obtain anything
it was asked for.

Also filed, unscheduled: two format crates' `#[repr(C)]` layouts are still
described by nothing a gate compares, one of them needing a kernel-side
change to close honestly (**E-073**, untouched by this milestone).

---

## [0.36.0] — 2026-10-17 — A field must say what it is

Two RFCs, **five errata closed** (**E-075**, **E-076**, **E-077**,
**E-079**, **E-080**). Four of the five are inside one component,
`fjell-diagnosticsd` — a signed diagnostic bundle stopped claiming
measurements it never took, stopped carrying a record it invented, and
started covering the two fields its own specification always said it
signed.

### Fixed — a signed diagnostic bundle claimed measurements, an attestation and a key epoch it never had, and carried a fabricated record (RFC-0.36-001)

`fjell-diagnosticsd`'s bundle builder reported a 32-byte zero digest as a
measurement head whenever the query to `measuredd` failed, with nothing
distinguishing "absent" from "a real digest that happens to be zero"
(**E-076**). The same function passed a literal zero as the bundle's
attestation digest and a literal `1` as its keyring anchor epoch — neither
ever queried from anywhere — and called `add_intent` with hardcoded
arguments asserting an update staging was confirmed two seconds ago,
whether or not anything of the kind happened: a fabricated record inside
an artefact the builder signs (**E-079**, found by a sweep the E-076 entry
itself called for, including a fifth instance — the key epoch — found
mid-implementation and escalated to the architect before any code was
written against it). Separately, the signed digest never covered the
trust provider or the key epoch at all, though the governing specification
has always listed both: two fields of a signed attestation that could be
altered without invalidating the signature (**E-080**).

`DiagnosticBundle` gains three availability flags, each placed directly
beside the field it qualifies rather than appended to the end of the
struct, settable `true` only by the code that actually obtained a value;
`write_canonical` zeroes a field in the digest whenever its flag says
unavailable, regardless of what the struct happens to hold, so a stale
value cannot leak through. The fabricated intent is deleted outright — no
flag, no placeholder, since nothing was ever unobtainable, it was
invented — and the bundle builder's constructor no longer has a
parameter that could accept a fabricated epoch or attestation digest at
all. The digest now covers the trust provider and key epoch, in the order
the specification states, with a new test demonstrated failing against
the unmodified encoder before passing against the fix.

Also closed: two services (`fjell-secure-transportd`,
`fjell-diagnosticsd`) announced readiness to a slot nobody installed or
their own identity endpoint, never reaching `service-manager`, each under
a comment claiming otherwise (**E-075**). Both now send through the same
slot every other service uses, and a new observable confirms
`service-manager` genuinely saw both arrive — not only that an aggregate
threshold was met.

Closes **E-075**, **E-076**, **E-079**, **E-080**.

### Fixed — `cargo xtask bench`'s unrecognised flags ran the benches and reported success (RFC-0.36-002)

A typo'd or misremembered `--baseline`/`--check` matched neither flag and
silently fell through to the cheapest default: run the benches, print the
results, exit success. A caller who meant to write a baseline or check
tolerance believed one had happened when neither did. An unrecognised
argument now exits 2 with its usage printed; `--help`/`-h` print the same
usage and exit 0 without running a benchmark. `1` is unchanged: a metric
exceeding tolerance or a failed baseline write. The exit code was shown
surviving `fjell-tools`' own dispatcher at the shell, not only returned
from the function — the one thing genuinely new versus this family's
three prior applications.

Closes **E-077**.

### Known, disclosed, not fixed here

**`fjell-diagnosticsd` still cannot be asked for anything, and closing
four errata inside it does not change that.** `CAP_TOOLS_EP` is installed
for no image, so nothing in the tree can send it `BUILD_BUNDLE` or `PUSH`
— each has exactly two sites tree-wide, the declaration and the service's
own comparison. It cannot reach `measuredd`, and it cannot push. Six
protocol constants are declared in `fjell-service-api` for a conversation
nobody has. This release makes the service **honest about what it would
report if it could run** — it does not make it run. Filed as **E-078**,
unscheduled, ruled a service and recommended as the next milestone's
first candidate, with a threat-model entry needed for the export boundary
before it ships.

Also filed, unscheduled: two format crates' `#[repr(C)]` layouts are
still described by nothing a gate compares, one of them needing a
kernel-side change to close honestly (**E-073**, untouched by this
milestone).

---

## [0.35.0] — 2026-10-15 — The capabilities the update path never had

Four RFCs, **seven errata closed** (**E-065**, **E-068**, **E-069**, **E-070**,
**E-071**, **E-072**, **E-074**). The milestone's spine is that a service
plane which had never exchanged a message now does, and that a gate exists to
notice when the next one cannot.

### Fixed — eleven capability slots services address and the kernel never installs, and the update-index fetch that never completed (RFC-0.35-001)

Five services addressed their peers through CSpace slots `spawn.rs` never
installs; two of them busy-spun on the absence for the lifetime of every
boot. `fjell-upgraded`'s update-index fetch had never completed against a
real `secure-transportd`, and the vanishing message underneath it is what
the same gap looks like from inside the service that needed the channel.
A new capability-topology check discovers the universe of declared slots
from the services' own sources — recursively, not just `main.rs` — rather
than enumerating a list someone maintains by hand, and fails on any slot
that is neither installed nor waived to a named line; the busy-spins now
yield and disclose the receive error once instead of spinning silently.
Verified by probe against three shapes the mechanism did not originally
catch: a slot declared in a non-`main.rs` source file, a service naming
another tool's flag by accident, and `cargo fmt --all --check` itself,
which neither of this line's two review rounds had in its own evidence
table until the gate found it missing a third time.

Closes **E-070**, **E-072** (the two remaining installs, `attestd` and
`netd`, carried out as **E-074** rather than left inside a closed entry).

### Fixed — a documented protocol nobody answers, and a round-robin that polls one of three (RFC-0.35-002)

`fjell-diagnosticsd` sent an `AUDIT_QUERY` protocol `fjell-auditd` had
never implemented, and `fjell-secure-transportd` declared four client
endpoints while receiving on one, under a comment claiming a round-robin
over three. Both were a component claiming a conversation that does not
happen — once in a shared API's protocol constants, once in a service's
endpoint set. The audit query protocol is retracted rather than
implemented against nothing: `recv_msg` now returns a `Result` a caller
can tell "no records" from "not implemented" with, and
`DiagnosticBundle::audit_available` says honestly when the audit section
is empty rather than leaving it silently so. The false round-robin claim
is withdrawn from its own comment.

Closes **E-068**, **E-069**, **E-074**.

### Fixed — three instruments that reported on less than they claimed (RFC-0.35-003)

`fjell-repro-check` silently accepted any unrecognised flag — including
`--help`, which it did not have — and fell through to its full two-build
mode, so asking for usage could start a build racing a live `test-all`.
The same defect was found and fixed in `fjell-mmio-audit` and
`fjell-unsafe-audit` by the same sweep, which also surfaced a live caller
bug: four call sites and three documentation pages passed
`fjell-unsafe-audit` the other tool's flag name, silently discarded and
harmless only by coincidence. All three tools now reject an unrecognised
argument, answer `--help` without building anything, and exit 2 for a
usage error and 1 for a real finding — one consistent contract instead of
three.

`docs/src/releasing/v1-readiness.md`'s own summary — a table and a
paragraph that could silently disagree with the matrix they summarise,
and twice had — is now Gate 12's 20th subcheck, `readiness-summary`,
compared against what counting every row in the matrix actually
produces, with a dated instruction for the next cut (it is designed to
go red the moment a release bumps the version, and that is correct).

Closes **E-071**.

### Fixed — two digest streams hashed and described by nothing a gate compares (RFC-0.35-004)

`fjell-measure-format`'s measurement-chain digest and
`fjell-bundle-format`'s service-bundle digest were each a byte stream
with no generated description — the last two of the format census RFC-
0.33-003 began. Both moved onto the project's own `Canon` trait, which
gained exactly one new primitive (a big-endian `u32`) and left the
eighteen existing descriptions unchanged, checked against digests and
raw byte streams captured from the unmodified encoders before either
moved. The bundle digest's `name` field carries no length prefix; the
argument for why that is safe is written into the generated file itself,
not only into this document. Review found one more gap in the same
spirit before it closed: the chain digest's fixed, always-32-byte
metadata slot was not stated as such, so a second implementation reading
only the field's type could have padded or omitted it and produced a
different digest — fixed with a note on the field, the same mechanism
already used for the bundle's unlengthed name.

Closes **E-065** — the census is complete: twenty generated files, down
to two remaining survivors (**E-073**, below).

### Known, disclosed, not fixed here

**A diagnostic bundle can report a measurement head of zeros when it
could not ask for one, indistinguishable from a real digest.**
`fjell-diagnosticsd`'s `query_measurement_head` addresses `CAP_MEASUREDD_EP`
(slot 4), which nothing installs, and on failure returns a 32-byte zero
digest in the field that attests what the system measured — with no flag
saying the value was never obtained. This milestone added
`DiagnosticBundle::audit_available` precisely so the audit section could
not be silently empty, in the same struct, and left the measurement head
failing open: the bundle now states honestly that it has no audit events
and claims falsely that it measured nothing. Filed as **E-076**,
unscheduled; closing it means the field carries its own availability, or
the bundle refuses to be built without one.

Also filed, both unscheduled: two services (`fjell-secure-transportd`,
`fjell-diagnosticsd`) announce readiness to nobody under a comment saying
otherwise — the send targets a slot nothing installs or reaches no
listener, and each comment now withdraws the claim rather than stating it
(**E-075**); `fjell-tools`' `bench.rs` silently drops a caller's intent to
write or to check on a typo rather than rejecting it, a cheaper variant of
this milestone's own repeated defect (**E-077**). **E-073** — two format
crates' `#[repr(C)]` layouts still undescribed, one of them
(`fjell-audit-format`) needing a kernel-side change to where
`sys_audit_drain` writes before it can close honestly, the other
(`fjell-net-format`) with no such dependency — is untouched by this
milestone and remains the census's only two survivors.

---

## [0.34.0] — 2026-10-13 — A word that claims an authority it does not carry

Two RFCs, **three errata closed** (**E-034**, **E-059**, **E-060**) — and
nothing else. **This cut carries only this milestone's work**, unlike
0.33.0, which also shipped three RFCs tracked to 0.34 because that work had
piled up unreleased inside it.

### Fixed — a presentation's claimed rights were trusted on its own word, not on what the kernel attested (RFC-0.34-004)

`fjell-semantic-stream`'s `DISPATCH_ACTION` authority check compared a
required capability against an ordinary IPC payload word the presentation
sent, under a comment asserting the value was kernel-verified — true on the
presentation's own side, and nowhere the receiver could confirm it. The
payload word is now never read: the decision is a lookup against the
kernel-attested sender's own compiled-in policy row (`CapRights::
PROXY_TEXT_DEMO`, the one constant both the kernel's capability install and
the stream's policy read, so the two cannot drift apart independently). A
forged claim of every right there is — demonstrated in a committed tier,
`semantic-liar`, a presentation installed with no dispatch capability at
all — is refused every run; the identical forgery was accepted before the
fix. The four `send` helpers E-034 named (`sxt_send`, two `send_tag`s,
`send_sxt`) no longer take a payload word that was never carried to a
receiver in the first place. **Dispatching an action still does nothing**
— this closes a false claim about authority, not a way to exercise one.

Closes **E-059**, **E-034**.

### Fixed — the presentation had never been analysed as a boundary in the authoritative threat model (RFC-0.34-005)

`docs/src/security/threat-model-v1.md` enumerated twenty threats and named
none of them a proxy or a presentation, despite the component receiving
every operator-facing byte and an archetype (**A4**) now depending on it.
Three entries close the gap: **T21**, the authority-claim instance this
release also fixed (RFC-0.34-004); **T22**, an absent or crashed
presentation stalling the node's narration (RFC-0.34-001's fix, five
named survivors); and **T23**, the first entry in this model whose
adversary's target is a person rather than a task — a compromised
presentation showing false state to the attending operator — for which
**no defence exists**, named as a residual rather than asserted away. The
model covers only a presentation on the same node; one on a separate or
personal device remains named and excluded, still needing its own
amendment before it can be called safe.

Closes **E-060**.

### Known, disclosed, not fixed here

**`fjell-upgraded`'s update-index fetch has never completed against a real
`secure-transportd`.** Filed as **E-070** while closing E-034: the
channel-kind word its open request should carry is never carried (the one
case of E-034's four where a dropped word is read by a real receiver,
which always finds `0`), so `fetch_update_index` always returns `None`.
This sits in the one area of the tree — the `store` and `upgrade` QEMU
tiers — that is **not release-gated and has no emitting scenario**, so
nothing caught it and nothing would catch the next one either. **The
upgrade path does not work; this tag ships with that known, not with it
implied to work.** Tracked **0.35**, recommended as that milestone's first
candidate, with emitting scenarios for both tiers in the same line.

Also filed, both unscheduled: `fjell-diagnosticsd` sends an audit query
`fjell-auditd` has never answered, returning nothing and unable to say why
(**E-068**); `fjell-secure-transportd` declares four client endpoints,
serves one, and its own comment claims a round-robin over three that does
not exist (**E-069**). And a tooling defect found a second time:
`fjell-repro-check` treats any unrecognised flag — including `--help`,
which it does not have — as "run the full two-build check," which can race
a concurrent `test-all` (**E-071**, tracked 0.35).

---

## [0.33.0] — 2026-10-13 — A boot control that controls boot

Eight RFCs, **fourteen errata closed** (**E-044**, **E-045**, **E-048**,
**E-049**, **E-052**, **E-054**, **E-055**, **E-056**, **E-057**, **E-058**,
**E-061**, **E-062**, **E-063**, **E-067**), and **E-065**'s first survivor
resolved. **This tag also carries the entire 0.34 line as it stood at the
cut** — three RFCs numbered 0.34 (`RFC-0.34-001`, `RFC-0.34-002`,
`RFC-0.34-003`) were reviewed and implemented inside this release and ship
here, under the 0.33.0 version, even though milestone 0.34 is not itself
complete: **E-059**, **E-060** and **E-065** remain **ACCEPTED** and tracked
to it. A reader should not infer from the version number alone which RFCs a
tag carries — the three 0.34 RFCs above are exactly the ones it does.

### Fixed — the A/B boot-control model had no runtime, and the reboot it depends on was never dispatched (RFC-0.33-001)

`fjell-bootctl` was 74 lines holding a bare three-state enum; nothing
constructed, read or wrote the `BootControlBlock` the A/B model is built on,
and the service spoke a protocol (`BOOT_PENDING_QUERY`/`BOOT_CONFIRM`/
`BOOT_ROLLBACK`) that was never the one `fjell_service_api::bootctl` declared.
`service-manager` now tracks task readiness and faults and reports them to
`bootctl`, which makes a real health decision and reaches a real reset: a
`PlatformReboot` syscall, dispatched to a kernel-mapped reset device, reachable
from a console-byte trigger that does not survive the reset it causes. A
second QEMU tier, `reboot-again`, boots the kernel twice and gates on it.

Closes **E-044**.

### Fixed — the documentation contradicted itself about who Fjell is for (RFC-0.33-002)

Inclusion is a founding pillar in `fjell-os-requirements-v1-20260504.md` and
in ADR-0005, and absent from every page a first-time reader meets. The intro
and identity pages now say what the requirements already said, the v1.0
readiness matrix gained three inclusion rows (marked in progress, never
blocking a release on their own), and the second, adaptive proxy the
requirements gesture at is explicitly scoped to v1.x, not v1.0.

Closes **E-054**.

### Fixed — the inclusion claim had never been tested, and it is load-bearing (RFC-0.34-001)

Every statement this project makes about inclusion rested on one renderer —
`fjell-proxy-text` — of one intent stream; one implementation of an interface
is a design intention, not a demonstrated boundary. A second presentation
service now renders the same semantic-stream intents as braille, built as a
pure function against hand-derived vectors, fed by a new fan-out engine in
`fjell-semantic-stream` with a per-presentation queue and credit so one slow
or stalled presentation cannot block a publisher or another presentation.
Delivers the first of RFC-0.33-002 **D9**'s three v1.0 release criteria.

Closes **E-058**.

### Fixed — the frozen wire-format schemas asserted their own provenance, and disk writes went through four raw byte-slice views (RFC-0.33-003)

Eleven `.frozen` files were headed "generated by `fjell-tools schema dump`" —
a subcommand that does not exist — and `ci-schema-gate` checked only that the
files existed and were non-empty, which it said of itself in a comment. The
schemas are now generated from the encoders they describe and compared
against the committed `.frozen` files in CI, through a shared encoder,
`fjell-canon`, so there is one definition of a format's bytes rather than a
hand-written description beside the code that writes them. The on-disk
sector in `fjell-init` is now written from named struct fields instead of
four raw views over the same bytes.

Closes **E-045**, **E-055**.

### Fixed — a hand-written package list on every CI test job, a citation style the published site could not follow, two enum blind spots, and a profile reader that split one marker into two (RFC-0.33-004)

`ci.yml` named crates to test by hand in three places, and had drifted:
fourteen workspace crates with a library target — including two this same
release line had just added — were untested in CI. The three jobs are
replaced by one, `cargo xtask host-lib-tests`, which derives its package set
from the workspace rather than from a list; a new subcheck,
`ci-test-jobs`, refuses any CI test job that names a package with `-p`. The
ABI snapshot's hash, which registered neither an added nor a removed enum
variant, now covers an enum's variants, not just its declaration line.
Thirty-four relative-looking citations in `standards-mapping.md` and the
release-cycle pages pointed outside the published book and so could never be
followed from the site; both subchecks that resolve citations now also
accept an absolute repository URL. The QEMU profile reader split one
bracketed marker into two across a comma, each half left with a stray quote;
it now respects quoting.

Closes **E-049**, **E-052**, **E-056**, **E-057**.

### Fixed — a derive crate that had never parsed a real device tree, and the header reader it duplicated (RFC-0.33-005)

`fjell-dtb-derive` existed to generate a `BoardProfile` from a device tree,
and had never once succeeded against the committed QEMU tree —
`derive_board_profile` returned `Err(MissingPlic)` on it. Nothing outside the
fuzz target and the root manifest depended on the crate; `fjell-dtb-validate`
already does the same job and passes against that tree. The derive crate is
deleted, with its fuzz target, seeds and the figures that named it corrected
in the same commit; the header reader every boot actually depends on,
`fdt_extent`, moves to its own dependency-free leaf crate,
`fjell-fdt-header`, and the fuzz target that already exercised
`fjell-dtb-validate` now also calls it.

Closes **E-048**.

### Fixed — a failed spawn could not name the limit it hit, three debug probes were leaking bytes into the console, and one marker had two writers (RFC-0.34-002)

Thirteen call sites shared one error value for every reason a spawn could
fail, so a full task table was indistinguishable from a missing image; it now
has its own value, and `init` names the image and the limit it hit.

The console's serial log is now a checked claim, not an assumption:
`semantic.toml` asserts `clean_console = true` — the whole log must be valid
UTF-8 with no control character other than `\n`, `\r`, `\t` (a plain `byte <
0x20` test misses the C1 controls at 0x80–0x9F; valid UTF-8 plus
`char::is_control()` less those three catches both ranges and still lets a
braille-printing tier opt in later). Verified over both populations rather
than one log: of the archived pre-fix logs, 668 of 673 are not clean; of the
current tree's logs, 24 of 25 are. The actual source was three leftover debug
probe writes in `fjell-storaged`, now deleted — not the dead-task-line
ordering this line first suspected, which was a real defect but not this
one's cause; the register's own summary is corrected rather than left stating
a disproven mechanism. The console's per-task line buffer separately no
longer silently truncates a line that outgrows it: a long line now carries an
explicit split marker. A milestone-6 marker that two services could each emit
is now written by one of them.

`map_page`'s real failure — `OutOfMemory` or `AlreadyMapped` — is no longer
collapsed to a generic out-of-memory error at the six call sites that map a
kernel-only page; `init`'s message now names the mapping case distinctly.

Closes **E-061**, **E-062**, **E-063**.

### Fixed — the ABI baseline could not see a struct field or a trait method, and the live wire codec had no generated description (RFC-0.34-003)

The ABI snapshot hashed a `struct`'s or a `trait`'s declaration line, so
adding a field to a struct or a method to a trait registered as nothing —
the same blindness RFC-0.33-004 found and fixed for enum variants, now fixed
for bodies: the hash covers a struct's fields, a trait's items, and the ABI
attributes that govern them, re-recorded against the tip with nothing found
removed. The hash also now covers a type's derived traits, but only for
`fjell-abi` — the one scanned crate without `publish = false`, read from its
own manifest rather than a hard-coded list — because removing a derive there
is a breaking change for an external consumer no instrument here would
otherwise see; verified before regenerating (11 lines changed, all
`fjell-abi`) and by the tag walk (the derive sets first appear at the commit
`fjell-abi` became publishable, not at a commit that added a derive).
`fjell-semantic-format::wire`, the IPC codec every publisher and
presentation on this system exchanges through, gets the same treatment
RFC-0.33-003 gave the on-disk formats: a schema generated from the encoder
itself, through `fjell-canon`, checked against goldens captured from the
encoder before it was touched.

Closes **E-067**, resolves **E-065**'s first survivor.

---

## [0.32.0] — 2026-09-16 — Things that claimed to exist

Four RFCs, **six errata closed** (**E-043**, **E-046**, **E-047**, **E-050**,
**E-051**, **E-053**). 0.31 found instruments that had never executed. 0.32 found
artefacts that had been **specified, marked Implemented, and described as
working, without existing in the form described**: a fuzz harness that had never
once run; a decoder that trusted another service's bytes as a struct; a book no
reader could reach, most of which was in no book at all; and an advisory process
that was a description of itself.

Every one is now built, and every instrument that holds it was shown failing
before it was trusted.

**The book is published** at <https://nabbisen.github.io/fjell-os/>.

### Fixed — a fuzz harness that had never run (RFC-0.32-001)

Five of the harness's eight targets called functions that did not exist, so it
had never compiled, and the scheduled CI job that "fuzzed weekly" had failed on
every run for three months. It now has one target per real byte decoder a host
crate can reach — seven, including the service wire decoder below — seeds
replayed on every push, a 300-second run per target on schedule and on demand,
and a crashing input uploaded rather than discarded.

Its first real run found a defect in 30 seconds: `fjell-dtb-derive` added two
offsets read from the device tree without checking the sum, so a crafted tree
panicked it (**E-047**, fixed). Closes **E-043** and **E-047**.

### Fixed — bytes from another service were read as a struct (RFC-0.32-002)

`semantic-stream` and `proxy-text` rebuilt a message from bytes another service
sent by reinterpreting them directly as a Rust type containing enums. Miri named
the undefined behaviour at `.correlation_id.<enum-tag>`. **Worse, a zero-filled
buffer — what a receiver holds before its first message — was not undefined
behaviour at all**: it decoded silently into a fabricated envelope.

The envelope now crosses the boundary as a versioned wire format decoded by safe
code that returns `Result`; both receive loops check the length `BEGIN` declared
instead of discarding it; `semantic-stream` re-encodes what it forwards rather
than passing received bytes through; and the boot-control and store-superblock
checksums are computed over named fields instead of struct memory. An envelope
is 143 bytes in 7 IPC calls, where it was 4,936 in 157. The six raw
reinterpretation sites the erratum found outside the kernel are gone; the
kernel's four were out of scope and remain. Closes **E-046**.

> **Correction, 2026-09-22.** "The six … outside the kernel are gone" was
> measured with a `grep` that silently skips any file containing a NUL byte, and
> `fjell-init/src/main.rs` contained two. It was the only tracked source file
> that did, and it holds **five** more such sites. One went with this line's own
> fix; **four remain**, on the write side — struct padding read through a byte
> slice and written to disk. E-046 stays closed on what it set out to fix (the
> cross-service receive path); the four are **E-055**. The 0.32.0 release record
> is a dated record and is not edited.

### Fixed — documentation that could not be found (RFC-0.32-003)

75 of the book's 134 pages, including all 41 architecture decision records,
were in no navigation; several pages were stubs pointing at the real document
outside the book; four directory names existed twice; and nothing published the
book at all. Every page — 173 now — is reachable from `SUMMARY.md`, prose lives
under one root, dated release records moved to `releases/`, the RFC corpus to
`rfcs/`, the mdBook version is pinned and checked against CI, and the book
deploys to GitHub Pages from `main`. Five subchecks hold the structure.

Checking the **published site**, not only the filesystem, found three defects no
link check can see — including one this line caused, a front-page logo held in
an HTML tag no repointing pass read. Closes **E-050**.

### Added — a security advisory process that exists (RFC-0.32-004)

RFC-v0.15-003 specified an advisory process and a register, was marked
Implemented, and built neither; the release checklist published an address that
could not receive mail. There is now one process document, one intake channel —
GitHub's private security advisory — and a register that is **empty, because no
vulnerability has been reported, and checked while empty**.

**Owner decisions made this release:**

- **Acknowledgement within 7 days** of a report, and **a severity decision,
  with the reason, within 14 days**. Every time in the process is a target, not
  a guarantee: Fjell OS has one maintainer, and the process says so.
- **A defect found internally gets an advisory only when it reaches a published
  crate** (`fjell-os`, `fjell-abi`). Otherwise it is an erratum. The first case
  ruled under this, E-046, receives no advisory.

Published advisories against every `Cargo.lock` are now checked in CI on every
push and weekly. **The first run was red** — RUSTSEC-2026-0204 in
`crossbeam-epoch` and RUSTSEC-2026-0190 in `anyhow` — for a benchmark harness
and a lockfile entry compiled for no target, neither reaching a published crate,
the kernel or a service. Both fixed by patch-level updates (**E-053**). The
check states in its own output that the published crates carry no third-party
dependencies, so a clean run is never read as a claim about what ships.

A release cut now reads that check (exit criterion 11), and waits rather than
proceeding with a note if the advisory database cannot be fetched. Closes
**E-051** and **E-053**.

### Changed — paths

Anyone holding a link into the old tree: `docs/rfcs/ERRATA.md` is
`rfcs/ERRATA.md`; the answer documents are `rfcs/answers/`; release records and
the trust report are `releases/`; the benchmark baseline is
`benches/baseline.json`; and `docs/{release,verification,security,compliance,
operations,deployment,perf}/` are under `docs/src/`, with `release` →
`releasing`, `verification` → `assurance`. There are no redirects.

---

## [0.31.0] — 2026-09-13 — The checks that had never run

Three RFCs, **four errata closed** (**E-037**, **E-040**, **E-041**, **E-042**),
and a crate deleted. 0.30 found instruments reporting success without having
checked something. 0.31 found instruments that had **never executed at all**,
and the reporting that covered for them.

**CI built this product for the first time in this release.** Before it, the
workflow had one green run in 152 — 2026-05-05, before any job compiled for
RISC-V — and every sentence in this project that said a check "runs in CI on
every push" had been written from `ci.yml`'s text rather than from a run.

### Fixed — six smoke milestones nothing could pass (RFC-0.31-001)

`cargo xtask qemu-test` accepted `m1`–`m6` and waited out a 60-second QEMU
timeout on each, because the kernel emits no `TEST:M1..M6:PASS` marker and
never has — `TEST:M7:PASS` is the cumulative pass for everything those
milestones once covered. The runner's accepted list and the kernel's emitted
markers had drifted with nothing comparing them.

One list now, and a test reads the kernel's own `trap/dispatch.rs` and fails
if an accepted milestone is not emitted there, if anything emitted is not
accepted, **or if a marker is constructed in a way the parser cannot read** —
so "invisible" can no longer pass for "absent". `qemu-test m5` now answers in
0.36s naming the five milestones that can actually pass.

Closes **E-040**.

### Fixed — no CI job had ever built the kernel or a service (RFC-0.31-002)

Every job that compiled for `riscv64gc-unknown-none-elf` died before building
anything:

```
error: "/usr/lib/rust-1.91/lib/rustlib/src/rust/library/Cargo.lock" does not
exist, unable to build with the standard library
```

Ubuntu's apt `rust-src` ships the standard library's source without its
`Cargo.lock`, and every kernel build passes `-Z build-std`. **There is no apt
package that fixes this**, so the seventeen hand-copied `apt-get install
rustc-1.91` blocks had been installing a toolchain that structurally could not
compile this product since the first QEMU job existed.

CI now installs through rustup from `rust-toolchain.toml` via one composite
action, which **fails closed** if that file is absent — rustup would otherwise
resolve to the runner's ambient `stable` and go green against a toolchain
nobody declared. `ci.yml` carries zero versioned toolchain mentions, and
`toolchain-declarations` inverted to enforce that, deriving the set of jobs
that need a toolchain from their own `run:` lines rather than from a list of
job names.

Also fixed, each invisible until the one in front of it stopped failing:
`ld.lld` had never been installed by any job (`.cargo/config.toml` names it;
Ubuntu ships it in `lld`, not `llvm`); `ci-test-v07-formats` passed no
`crypto-profile-development` feature, which RFC-0.29-001 had named and left;
and the six dead `qemu-smoke` matrix entries went. `ci-proptest` needed no fix
— it had been compiling and running **24 passing property tests** all along,
then dying in its doc-test phase because the apt shim covered `rustc` and
`cargo` but not `rustdoc`, putting two different compilers in one job.

**Eleven documents claiming a check "runs in CI" were corrected.** The release
cycle gained exit criterion 9: the cut reads the release commit's run with
`gh run view` and records the id and per-job conclusions. A red job blocks the
tag or takes an accepted-risk statement.

Closes **E-041**, and **E-037**'s consolidation survivor — twenty-two
declaration sites became five.

### Fixed — the toolchain was ten months stale behind a floating channel (RFC-0.31-003)

`channel = "1.91"` floated within `1.91.x` and resolved to a compiler from
2025-11-07: **ten months and seven minor versions** behind current stable, a
gap nobody had decided on. Now pinned exactly at **1.98.1**, so the compiler
that produced every committed artefact cannot move underneath it.

Verified by behaviour rather than by compilation: all 24 `test-all` tiers
green against the rebuilt tree and a fully green CI run. The bump moved **24
of the 29 prebuilts** — the five that did not are 32–54 byte stubs.

`docs/src/tutorials/quick-start.md` was still telling every first-time reader
to `apt install rustc-1.91` — simultaneously E-041's cause, live in the one
document written for someone who has never built this project, and the last
thing in the tree that would have collided with an exact pin. It installs Rust
through rustup now, and an apt Rust-toolchain instruction in any live
documentation site is a gate failure.

An exact pin converts silent drift into silent staleness, so the cut gained
exit criterion 10: it records the pin, current stable and the gap, and **more
than three minor versions behind blocks the tag**.

`rust-version = "1.91"` stays where it is — a floor is a promise to a
consumer, not a mirror of the build channel — but is now verified at exactly
`1.91.0` rather than assumed.

Closes **E-037**, the arc that opened at E-035.

### Removed — `fjell-identityd` and an orphan API module

`fjell-identityd` had never compiled for its own target since the day it was
written: it imports `fjell_service_api::storaged`, which lived in
`crates/fjell-service-api/src/storaged.rs` — **a file no `mod` declaration
ever included**, because an inline `pub mod storaged` of tag constants already
existed. Its functions were skeletons returning `ServiceUnavailable`, waiting
on deliverables that never landed. The only job that compiles the crate had
never got past installing its toolchain, so nothing could see it.

Deleted as scaffolding rather than wired to a stub that cannot work. The
node-identity **design** is untouched and live in `fjell-identity-format`,
which four crates depend on.

Closes **E-042**.

---

## [0.30.0] — 2026-09-10 — The instruments that decide whether a release may happen were themselves unchecked

Three RFCs, **three errata closed and one narrowed to two named survivors**,
and the first release cut this project has run from a written handoff instead
of from memory (**E-039**).

Every line in this milestone found a checking mechanism reporting success
without having checked something.

### Fixed — the reproducibility check compared a file to itself (RFC-0.30-001)

`fjell-repro-check`'s two-build mode ran `cargo xtask build` twice with no
clean and no separate target directory between them, so the second build was
an incremental no-op and the "comparison" was between a file and itself —
measured at **0.41s and 0.40s per "build"**. Every call site passed
`--skip-build` anyway; CI had no repro job at all.

A genuine two-build run — a scoped `cargo clean` before each build — costs
**4-7 seconds total**, not the "doubles CI build time" the RFC assumed before
anyone had timed it. It now runs in CI on every push *(corrected 2026-09-12,
**E-041**: that job has never succeeded — apt's `rust-src` cannot `build-std`,
and the workflow has one green run in 152; the check and its evidence are
local)*. Two independent runs
produced bit-for-bit identical output across all 30 artefacts (the kernel ELF
plus all 29 service prebuilts, both counts re-derived): this project's
same-machine build is, as measured, reproducible. The check's sensitivity was
demonstrated separately, on a real prior incident (`-C metadata` moving
digests on a version bump) — the fixed comparison correctly reports `FAIL`.

Closes **E-036**.

### Fixed — four subchecks that failed without saying which (RFC-0.30-002)

With an RFC lifecycle folder absent, four of Gate 12's subchecks failed with a
bare `consistency-check: cannot read …` line — no subject, so the run ended
`consistency-check: FAIL` with no way to tell which of ten checks broke.
`handoff-status`'s own filed defect ("silent") turned out to be wrong on
inspection: depending on which RFCs currently had open handoffs, it either
produced the same unnamed message or, worse, **passed incorrectly**, blind to
the missing folder because it only ever touched lifecycle folders
incidentally.

Every subcheck's I/O failure now names itself — applied to all ten subchecks
that existed at the time, not only the four originally reported, since the
same mechanism already reached the rest once built. `handoff-status` now
checks all three lifecycle folders directly, closing the blind-pass gap
structurally rather than by luck of which handoffs currently exist.

Separately: the ABI snapshot's `Added` count used to be free — a release
could ship with `Added: N` and a green gate, so the enumerate-and-regenerate
step the release cycle documents had nothing enforcing it. `fjell-abi-snapshot
--verify` now fails on any non-zero `Added`, moving the enumeration to the
line that makes the addition, where the knowledge is, rather than deferring
it to whoever runs the next cut.

Closes **E-035** and **E-038**.

### Narrowed — the toolchain was declared in twenty-two places and recorded in none (RFC-0.30-003)

E-037 said five places; measured, it was **twenty-two** — seventeen of them
copies of one CI install block. On 2026-09-09, `rust-toolchain.toml` was
removed and local builds silently moved from **1.91.1 to 1.98.1**, changing
24 of the 29 committed prebuilts *(this entry said 24; it was changed to 29
on 2026-09-12 and changed back the same day — 29 is the total, 24 is the
number that move on this transition, measured by RFC-0.31-003)*. The detector
(`repro-check`) fired; nothing
recorded *why*.

All three artefact-producing paths (the repro baseline, evidence provenance,
the trust report) now record the toolchain **observed** at production time
(`rustc -vV`'s release/commit-hash/host/LLVM version) — never the declared
channel, which would have kept saying `1.91` throughout the incident while
being wrong the entire time. A new `toolchain-declarations` consistency
subcheck compares every live declaration site against `rust-toolchain.toml`
and fails naming exactly which one was left behind at a bump; a scope-blind
first version of it (anchored to one exact install-line spelling) was found
and fixed at review before it shipped.

CI reading `rust-toolchain.toml` directly (the more thorough-looking fix) was
considered and rejected: CI's independence from that file is what contained
the 1.98.1 drift to local builds, and making CI depend on the same file the
incident already broke once would trade a contained failure for a shared one.

**E-037 narrowed, not closed** — two named, coupled survivors: still 22
places to edit at a bump, and the channel remains unpinned (an exact pin
would itself break the new drift check against Ubuntu's unversioned `apt`
package names, so the two survivors cannot be resolved independently).

### The cut itself

**The first release cut run by the implementer**, against a written handoff
(`docs/src/releasing/release-handoff.md`) rather than from the architect's memory —
five prior releases had no such document and were prepared by the architect
regardless of what the cycle's own Roles table said (**E-039**). One cycle-
document defect was found and fixed by checking the entry criteria as
written rather than from memory: criterion 4 required `Cargo.toml` to already
hold the version being released *before* the cycle began, which no cut could
ever satisfy, since the bump is the cycle's own first step.

**`errata-tracking` refused this cut**, on `E-039` itself: the moment this
release's own record was committed, milestone `0.30` counted as shipped, and
`E-039` — tracked to `0.30`, still `ACCEPTED` — named a milestone that had
already shipped without being `CLOSED`. The mechanism worked exactly as
designed; it is reported in the release record rather than resolved by the
cut, since `E-039`'s own proposed resolution is this cut's review, which is
not this record's to grant itself. **Closed on that review** (2026-09-12): the
cut was executed from the handoff and reviewed like any other line, and the
review's own criterion-8 pass found the threat model's T20 row still saying
the toolchain was "not yet recorded" two days after RFC-0.30-003 recorded it
— the first cut-time correction in this project that anyone checked. The
ordering gap the cut surfaced (exit criterion 6 run before the record exists)
is fixed in the handoff.

### Errata

**40 entries: 0 OPEN, 31 CLOSED, 9 ACCEPTED.** Closed this release: **E-035**,
**E-036**, **E-038**, **E-039**. Narrowed: **E-037** (two coupled survivors
named).

**E-040, filed today: `qemu-test` accepts eleven milestones; the kernel emits
markers for five.** Found revisiting **E-015**'s 0.29.0 closure, in the same
scope-blindness family this milestone's own instruments were built to
remove: RFC-0.29-002 searched for the one named marker
(`v0.6-verification`) and correctly found nothing emitting it, but never
asked the general question — which of the milestones `smoke.rs` offers can
any of them pass? — which is one `grep` away and finds six more (`m1`-`m6`).
An artefact-leak half of this erratum is already fixed; the six-milestone
half is **ACCEPTED, unscheduled**, disclosed in `v1-limitations.md`, and does
not block this or any release on its own.

**E-039** closed on this cut's review — see "The cut itself" above.

Still open and unscheduled: **E-014** (two named instances), **E-034**,
**E-037** (two coupled survivors), **E-040** (six milestones).

---

## [0.29.0] — 2026-09-09 — The checks start checking

Two RFCs, **five errata closed**, and the end of a backlog that had been open
for six milestones.

The 0.24 instrument audit produced four findings it deferred: E-013, E-014,
E-015, E-017. They sat `unscheduled` from 0.24 through 0.28 while **seven
further errata were filed naming two of them as the cited root** — one in 0.26,
two in 0.27, three in 0.28. Each was closed as a case; none closed the class.
0.29 closed the class.

### Fixed — 305 tests that nothing ran (RFC-0.29-001)

`test-all` tier 1 was `cargo test --workspace --lib`. **`fjell-tools` and
`fjell-consistency-check` have no lib target**, so none of their tests ran —
including the 36 behind `SYSCALL-CALLSITE-001`/`-002`, added the week before to
guard the syscall surface, and the tests behind all ten of Gate 12's subchecks.
**A regression in a guard would have been caught by nothing**, because the only
thing checking the guard was a suite no gate invoked.

A new tier now runs **800 tests**. The exclude set is derived from
`cargo metadata`, not guessed — 31 `#![no_std]` binaries cannot build for the
host.

**And excluding them surfaced the finding of the line:** the dependency edge
that had been silently enabling `fjell-sxt-crypto`'s
`crypto-profile-development` feature through Cargo's feature unification.
A crate that refuses to compile without an explicit acknowledgement was
compiling anyway, because something else in the graph happened to turn its
feature on. Restored deliberately; the same masking in `ci-test-v07-formats`
was named rather than quietly fixed.

The negative-test categories now derive from the profiles on disk, with an
opt-out recorded in the profile itself. **Five lists that disagreed became
one**: a doc-comment saying nine, a constant holding twelve, a CI matrix listing
nine, fifteen profiles on disk, and two `KNOWN_*` arrays. `semantic`, `uart-rx`
and `uart-rx-unbound` had run in `test-all` and never in CI.

Closes **E-013**; reduced **E-015** to one instance.

### Fixed — the gate that blocks releases could not see what it blocks on (RFC-0.29-002)

Gate 7 exists to stop a release shipping with an open erratum. It ran
`grep -c "| OPEN |"`, and an erratum written `| OPEN (blocked on X) |` counted
**zero** — while the register already writes one status cell exactly that way.
Gate 7 has never had to work: nothing has been `OPEN` since the register was
created.

Six more instruments decided by a literal and were repaired, each demonstrated
on the input it missed. **Gate 6 discarded the trust report's regeneration exit
status** and counted section markers in whatever file was on disk, so a failed
regeneration passed on the previous report — demonstrated with a real
`Permission denied`.

The errata register now has **one parser** rather than four.

Closes **E-015** and **E-017**. **E-014 stays open with two named survivors** —
a shared TOML array parser, and `errata-tracking`'s blindness to the
`**Tracks.**` convention, where a fix was built, found to break a legitimate
case in testing, and reverted.

### The audit backlog, six milestones on

| | Filed | Closed |
|---|---|---|
| E-013 | 0.24 | **0.29** |
| E-015 | 0.24 | **0.29** |
| E-017 | 0.24 | **0.29** |
| E-014 | 0.24 | **still open**, two instances named |

### Errata

**38 entries: 0 OPEN, 27 CLOSED, 11 ACCEPTED.** Closed this release: E-013,
E-015, E-017, and E-025/E-029/E-030 were closed in 0.28. Still open and
unscheduled: **E-014** (two instances), **E-034**, **E-035**, **E-036**,
**E-037**, **E-038**.

**E-036 is the one to read.** The threat model's T20 names a two-build
reproducibility check as its defence, and that check is invoked nowhere — every
call in the tree and in every release record passes `--skip-build`.

**E-035 and E-038 slipped from 0.29 to 0.30**, and `errata-tracking` blocked the
cut until they were honestly rescheduled rather than re-dated — the second time
that subcheck has caught a milestone commitment that was made and not kept.

---

## [0.28.0] — 2026-09-08 — Five lines, and every one found something bigger than its own subject

Five RFCs, **eight errata closed**, and no kernel behaviour change that was not
a repair. The pattern of the milestone is that each line's scoping was wrong in
the same direction: the defect was always larger, and always one level below
where it was being looked for.

### Fixed — readiness was split in two by a table nobody associated with it (RFC-0.28-001)

Every service announced readiness to capability **slot 0**. `spawn.rs`'s
`ep_obj` table decided what slot 0 *meant*: nine of fourteen images had a
dedicated endpoint object, five fell through to object 0 — and `service-manager`
listens on object 0. **The slot number never changed; its meaning changed
underneath the services** when each was given a dedicated object, for reasons
that table records as being about test routing, with no mention of readiness.

So nine services announced into their own endpoint and reached nobody, surviving
only because `init` was a second receiver — the arrangement RFC-0.26-004 removed
for two objects without knowing it existed on the rest. And
`READY_ACCEPTED` required 10 services to report when **at most 5 could**: the
threshold was unreachable by arithmetic and the marker had never once been
emitted. The svc profile had been narrowed to expect 2 of its 4 markers, and
`v1-limitations.md` recorded the cause as *"a startup-timing fix"*, which was
wrong — it was topology.

**All four SVC markers now fire.** Closes **E-024**, **E-031**.

### Fixed — 35 hand-rolled syscall blocks, and the wrapper they should have called (RFC-0.28-002)

Thirty-five `asm!` blocks across fourteen crates each independently responsible
for knowing which registers the kernel writes. Twelve omitted `a6` — the
attested sender identity, written on **every** delivery — which had already
produced a permanent, non-deterministic hang that *adding debug prints made
disappear*. Eighteen declared `a0` as a plain input where the kernel writes
status.

**Twenty-eight deleted** in favour of the existing audited wrapper; seven kept,
escalated, and their contracts fixed. `SYSCALL-CALLSITE-001` stops a
thirty-sixth appearing. Unsafe sites: **311 → 283**. Closes **E-032**.

### Fixed — a test that could not fail (RFC-0.28-003)

`test_ipc_blocked_recv` needed `sample-service` blocked in `recv` before revoking
a lease, and relied on a *"cooperative-scheduling contract"* that RFC-0.26-001
had removed. It passed anyway, by a mechanism nobody designed, for the second
time in its history.

The claim that no signal existed was false: `sys_task_status` reports
`TaskLifecycle::Blocked`, and `neg-test` already imported and called it. What
was missing was **addressing** — it had no way to name a task it did not spawn.

Measured: `sample-service` reaches `Blocked` after **exactly 2 iterations**, so
the old single `sys_yield()` was sufficient with zero margin. And one fewer
yield and the old test would still have passed, because the lease check rejects
before the syscall queues — **it could pass without ever exercising the wake
path it exists to verify.** Closes **E-019**; supersedes RFC-0.26-003.

### Fixed — the wrapper crate had worked around its own helpers (RFC-0.28-004)

`ecall2` declared `a2`/`a3` as plain inputs and omitted `a4`–`a6`, so
`sys_ipc_recv` — a *public wrapper* — carried both of the bugs the previous line
had just removed from every service.

And `sys_cap_inspect` issued its syscall twice, the second time to read registers
the helper could not return. **That second call was `CapRevoke`**: `CapInspect`
is 14, the literal read `li a7, 13`, and the comment beside it went on asserting
the old meaning. A capability holding `REVOKE` would have been revoked as a side
effect of being inspected; it survives today only because the one live caller's
slot lacks that right. Closes **E-033**.

### Fixed — three tools, three answers to "what is this repository?" (RFC-0.28-005)

`trust-report`, `fjell-unsafe-audit` and `consistency-check` each hand-maintained
a different set of skipped directories, pairwise disagreeing, and only the newest
was right. A scratch checkout under `.git-exclude/` — which this project's own
conventions put there — **doubled the reported unsafe inventory**, both readings
internally consistent.

Both scans now derive scope from `git`, with **different queries answering
different questions**: `unsafe-audit` includes untracked work, because that is
when an audit should speak up; `trust-report` does not, because it reports on
the repository as shipped. `version-currency` also gained the second version
string. Closes **E-025**, **E-029**, **E-030**.

### Errata

**37 entries: 0 OPEN, 24 CLOSED, 13 ACCEPTED.** Closed this release: E-019,
E-024, E-025, E-029, E-030, E-031, E-032, E-033. Filed: E-031 through **E-037**,
of which E-034 (four `send` helpers carrying a word the kernel has never
transmitted), E-035 (the ABI baseline was never re-recorded), E-036 (the
threat model's two-build reproducibility check is invoked nowhere) and E-037
(the toolchain is declared twice and recorded with no artefact) remain open.

**Nothing slipped.** E-025, E-029 and E-030 were all dated 0.28 and all closed
in it.

**Caught at the cut, before the tag.** All five RFCs moving to `done/` emptied
`rfcs/accepted/`, and git does not track empty directories — so the folder
vanished from a fresh clone and `consistency-check` failed there while the
working tree stayed green. A keeper file was added, as `proposed/` and
`archive/` already have. The three subchecks that failed produced **no output
at all**, which is **E-038**.

---

## [0.27.0] — 2026-09-05 — The documents start being checked

No kernel behaviour change, one ABI-surface rename, and a milestone spent on a
single question: **which of this project's documents assert something nothing
verifies?**

The answer was: most of them. Gate 12 entered this release running **4**
consistency subchecks and leaves running **10**. The errata register entered at
23 entries and leaves at 30 — not because the project got worse, but because
seven divergences that already existed became visible.

### Added — five subchecks, and an errata backlog that is now derivable (RFC-0.27-001)

`errata-tracking`, `version-currency`, `doc-links`, `doc-counts` and the
`rfcs/README.md` coverage that had none. Before this line the repository's own
RFC index had **zero instrument coverage**, and the only trace of it anywhere in
the instrument set was a doc comment in `rfc_status_folder.rs` that mentioned
the file without opening it — a search for coverage that found a sentence
claiming coverage.

Closes **E-016** and **E-023**.

`errata-tracking` earned itself within the hour: it failed on the architect's
next RFC, which claimed to close E-022 while E-022's tracking field still read
`0.27`. Direction B, first live use, against the person who commissioned it.

### Fixed — `try_send` did not try (RFC-0.27-002)

`sys_ipc_try_send` was named as though it tried, documented *"the message is
queued"* when it is the **sender** that is queued and suspended, and documented
`WouldBlock` as a full send buffer when it means too many blocked senders.
Renamed to `sys_ipc_send`, doc-comment rewritten to describe rendezvous
blocking, `WouldBlock`'s real meaning, and the kernel site.

**The kernel was correct and was not changed.** `SendResult::Queued` says *"No
receiver; sender enqueued — must block"*, symmetric with `RecvResult::Queued`.
Nobody hit the deadlock for nineteen releases only because an unrelated bug kept
`init` accidentally waiting as a co-receiver.

Closes **E-022**. The caller audit searched the **raw syscall** (`li a7, 20`)
rather than the wrapper name and found five self-announcing services a
name-search misses — filed as **E-024**, because `init` still co-receives on
four service endpoints and RFC-0.26-004's one-receiver invariant is narrower in
the tree than in its own text.

**A correction to how this project reads QEMU logs.** `trap_dispatch` calls
`schedule_next` after *every* trap, not only blocking ones, so "task B ran in
between, therefore task A blocked" proves nothing. Blocking is now demonstrated
from the kernel's own audit ring — `arg1 == 0` on the `Queued` arm — which is
independent of scheduling entirely.

### Added — a standards mapping, and the instrument that keeps it honest (RFC-0.27-003)

`docs/src/compliance/standards-mapping.md`: 37 rows against CRA Annex I
(clause-level, transcribed from Regulation (EU) 2024/2847 with retrieval date)
and IEC 62443-4-1/4-2 (**structural only** — both are paywalled and neither is
transcribed or paraphrased).

**It claims no conformity**, and the words *compliant*, *certified* and
*conformant* appear nowhere applied to Fjell. Only a conformity assessment can
establish conformity; this is evidence of preparation.

Gate 12's 9th subcheck enforces a closed status vocabulary, an evidence path on
every asserting row, and that every cited path exists.

Review added a sixth status, **`unassessed`**, after the first draft marked ten
of fifteen IEC rows `met` — verdicts against clause text the project is not
permitted to read. All fifteen are now `unassessed`, enforced by rule: a row
whose ID begins `IEC-` may carry no other status. **The cost of not holding
IEC 62443-4-1 and 4-2 is now exactly fifteen unassessable rows.**

Filed **E-028**: `RFC-v0.7.3-002` specifies two crypto documents that do not
exist, while `fjell-sxt-crypto`'s live doc-comment still points readers at them.

### Added — evidence that survives the run that produced it (RFC-0.27-004)

**No QEMU serial log this project cited had ever been committed alongside the
document citing it.** `.gitignore` excludes `*.log`; `tests/qemu/artifacts/` is
destroyed by the next run of the same profile; `test-all`'s per-tier logs
contain build stdout, not a serial transcript. Since **E-013** leaves nothing
kernel-side host-testable, every kernel claim this project has ever made rested
on a file that no longer existed.

`tests/evidence/` now holds deliberately promoted logs with committed
provenance: run id, commit sha, command, and — the field that matters —
**whether the build was instrumented and therefore cannot be reproduced from
that sha alone**. Gate 12's 10th subcheck verifies citations resolve, provenance
is well-formed, its commit is a real ancestor of `HEAD`, and no evidence file is
orphaned.

Closes **E-026**. Two historical citations could not be resolved and were
annotated rather than re-manufactured — **E-029**, tracked to 0.28. A
regenerated log presented as an original is undetectable afterwards, which makes
it worse than the gap it would hide.

### Fixed — documents that were simply wrong

- **`.github/SECURITY.md`** opened by claiming Fjell OS *"handles
  authentication"* (it is a microkernel), carried two sentences truncated
  mid-clause, and scoped itself in generic web-application terms while
  `threat-model-v1.md` already enumerated T1–T20 and OS1–OS8. Rewritten against
  the threat model; supported-versions section added, because saying nothing
  read as an implied commitment.
- **The v0.9–v0.15 handoff** asserted a *"threat-model gate"* that has never
  existed in any commit on any branch. The property it claimed to enforce does
  hold — checked by hand — but nothing enforces it. **E-027**.
- **`crates/fjell-tools`'s trust-report scan** walks untracked scratch
  directories: a checkout under `.git-exclude/tmp/` doubles the reported unsafe
  inventory from 311/311 to 622/622, both internally consistent. **E-025**.

### Added — the project has a front door

Published to crates.io at 0.26.0 (`fjell-abi`, then `fjell-os`) and now a logo:
`README.md`, the mdBook landing page, the crates.io page and the rustdoc
sidebar, plus a separate simplified SVG mark and favicons — the illustration
holds at 64px and becomes an unreadable blur at 32, which is what a browser tab
uses.

### Procedure

Two steps written into the release cycle **because this cut found them by
breaking**: bump `crates/fjell-os`'s `fjell-abi` version pin alongside the
workspace version (they must agree or the workspace does not resolve —
**E-030**), and rebuild before re-recording the repro baseline (recording first
produces an empty diff, which looks clean and is actually the baseline absorbing
the previous version's digests).

### Errata

**30 entries: 0 OPEN, 16 CLOSED, 14 ACCEPTED.** Closed this release: E-016,
E-022, E-023, E-026. Filed: E-024, E-025, E-027, E-028, E-029, E-030.

**E-025 slipped.** It was scheduled for 0.27 and 0.27 shipped without it;
`errata-tracking` blocked the cut until it was honestly rescheduled to 0.28
rather than re-dated.

---

## [0.26.0] — 2026-08-27 — One scheduler bug, and the three assumptions it was holding up

No new capability. This release fixes a scheduler defect and then deals with
what that defect had been silently propping up — which turned out to be more
than anyone expected, including two shipped features and one kernel contract.

### Fixed — the scheduler priority defect (RFC-0.26-001)

`PRIORITY_USER` existed **three times with two values**: `scheduler.rs`'s real
`32`, a *local* `const` shadowing it at `2` in `spawn.rs`, and a third
hardcoded `2` in `sys_task_start`. Bucket 0 and bucket 1, and `dequeue_next`
always drains the higher first — so `init` preempted every other spawned task.

Invisible until now because every prior `init` wait used a **blocking** recv,
which removed it from ready-queue contention entirely. RFC-0.25-001 needed a
non-blocking poll and it starved `driver-uart` completely.

**The investigation is the deliverable, not the two-line fix.** Correcting the
constant alone hung the M6 boot sequence, and the cause is `svc-timeout` —
RFC 042's negative-test service, an infinite `sys_yield()` loop *by design*,
spawned in the M4 era. Its first enqueue went through `sys_task_start`'s
literal, every enqueue after its first yield through `spawn.rs`'s constant. Fix
one and not the other and it occupies bucket 1 permanently, and bucket 0 is
never reached again. Recorded at
`rfcs/answers/RFC-0.26-001-scheduler-priority-unification-investigation.md`.

Both enqueue paths now read the one surviving constant. No `PRIORITY_INIT` —
the investigation found no reason `init` needs privilege; its former advantage
*was* the bug.

### Fixed — the ABDD path, which the scheduler bug had been holding up (RFC-0.26-004)

Removing the priority asymmetry stopped the ABDD live path running at all —
zero occurrences of `sample-service demo intent`. `sample-service` emitted its
intent under a comment asserting its peers were *"already spawned and ready by
this point"*: an assertion about scheduling order, not a synchronisation.

The first attempt at a fix could not be built, and **that escalation is what
found the real defect.** `semantic-stream` and `proxy-text` each announced
readiness *into their own endpoint*, and `init` held **receive-capable**
capabilities to those same objects — so two tasks received on one queue with
nothing arbitrating, and readiness shared that queue with real protocol
traffic.

- **The invariant, now established:** *a service's endpoint has exactly one
  receiver.* `init` no longer receives on either; its remaining capability to
  object 7 is narrowed to `CALL`, so a future `sys_ipc_recv` fails at the
  kernel boundary rather than silently reintroducing the hazard.
- `init::wait_ready_exact` is **deleted**, not patched — it looped on a
  blocking recv and discarded non-matching messages **without replying**,
  leaving callers blocked forever. Observed live swallowing
  `semantic_stream::PUBLISH_BEGIN`.
- `sample-service` now waits because its transport is a blocking call into a
  single-receiver endpoint. Evidence is causal ordering, not markers:
  `semantic-stream` forwards the intent *before* `sample-service`'s own
  completion print.

### Changed

- `syscall-surface` unchanged at **35 / 29 / 6**.
- `test-all` is **21/21**. The `ipc` profile passes again as a side effect of
  the above — `sample-service` now reaches its main loop — which is recorded
  rather than treated as a fix. See E-019.

### Known limitations carried into this release

- **E-022** *(new)* — `sys_ipc_send` **blocks the sender** when a one-way
  message queues, contradicting `sys_ipc_try_send`'s own doc-comment and its
  name. Self-deadlocks any task announcing into an endpoint only it receives
  on. Previously masked by the very co-receiver arrangement E-021 removed.
  Worked around by deleting the two call sites; the kernel defect remains.
  ACCEPTED.
- **E-019** — `fjell-neg-test`'s blocked-recv scenario still *asserts* that a
  peer has blocked rather than establishing it. The profile is green again,
  **and nothing guarantees it stays that way** — which makes this more
  dangerous than when it was red, not less. RFC-0.26-003 re-framed
  accordingly. ACCEPTED.
- **E-013 / E-014 / E-015 / E-016 / E-017** — carried unchanged. The 0.24
  instrument audit's findings remain open and its `sound` verdicts remain
  provisional.

**0 OPEN, 11 CLOSED, 11 ACCEPTED.** E-018, E-020 and E-021 closed in this line.

### The pattern this release is really about

E-019, E-020 and E-021 are one defect at three depths: a test assuming a peer
has blocked, a service assuming its peers are ready, and the mechanism those
were to be fixed *with* assuming exclusive use of a shared channel. Each was
invisible while a scheduler bug happened to make it true.

---

## [0.25.0] — 2026-08-16 — The external interrupt plane; the project accepts input

The first release in which a person can put something into this system and a
service receives it.

Before this line the kernel decoded **no external interrupt at all**. `scause`
cause 9, `SupervisorExternal`, was not a `TrapKind` — it fell through to
`Other(scause)`, which its own doc comment describes as logged-and-ignored in
user mode and **panicking in kernel mode**. Above that absence sat a complete,
documented design: three syscalls with doc-comments describing PLIC
claim/complete semantics, an `Interrupt` capability kind, and a shipped driver
whose entire receive loop was written against them.

### Added — the interrupt plane (RFC-0.25-001)

- **A PLIC driver** (`crates/fjell-kernel/src/plic.rs`) — init, per-source
  enable and priority, threshold, claim, complete. QEMU `virt` S-mode context 1.
- **`TrapKind::SupervisorExternal`** decoded and dispatched. The kernel claims
  the interrupt, finds the bound task, and **unblocks it — it never reads
  device data.** The driver reads its own registers afterwards.
- **`IRQ_BIND` / `IRQ_UNBIND` / `IRQ_ACK` rights**, which previously existed
  only as words inside a doc comment on the `Interrupt` capability variant. No
  constants were defined; nothing could enforce them.
- **`sys_irq_bind` / `sys_irq_wait` / `sys_irq_ack` dispatch arms**, each
  capability-checked. `sys_irq_wait` blocks through the *existing* IPC
  `Blocked`/wake path — no second blocking mechanism — with a per-source
  pending flag guarding the check-then-block window against lost wakeups.
- **UART `RBR` / `IER` / `LSR`**, and the RX interrupt enabled at boot. The
  kernel keeps `THR` and `LSR` bit 5 for panic output; the driver owns `RBR`,
  `IER`, and `LSR` bits 0–4. `LSR` clears its error bits on read, so the
  ownership split is stated in a comment at both sites.
- **`crates/drivers/fjell-driver-uart`** — binds UART0's IRQ, waits, reads the
  byte, delivers it over IPC. Bytes to a service; no shell, no echo policy, no
  line editing.
- **Two fail-closed QEMU profiles** — `uart-rx` (a real keystroke injected into
  QEMU's stdin once a marker appears) and `uart-rx-unbound`. `test-all` is now
  21 tiers.
- `syscall-surface` moves **35/26/9 → 35/29/6**.

### Fixed

- **`SyscallNumber::from_usize` had no arm for `IrqWait`.** Its number never
  round-tripped, so the ecall could not have reached any dispatch arm
  regardless of what was implemented. Found because debug prints inside the
  function did not fire — the absence of expected output, not a failure.
- **Two interrupt storms**, both found by running rather than reasoning.
  Completing a PLIC claim before the driver has cleared a *level-triggered*
  condition re-arms a line that is still asserting. Completion moved to
  `sys_irq_ack`; the unbound path leaves the source claimed and
  `sys_irq_bind` completes any outstanding claim on the source it binds.

### Known limitations carried into this release

- **E-018** *(new)* — `PRIORITY_USER` has **three disconnected copies with two
  values**: `spawn.rs`'s local `2`, `scheduler::PRIORITY_USER = 32`, and a
  third hardcoded `2` in `sys_task_start`. `init` therefore preempts every
  other spawned task whenever both are ready. Invisible until now because every
  prior `init` path used a *blocking* recv, which removed it from ready-queue
  contention entirely. Correcting the constant hung the M6 boot sequence and
  was reverted; a narrow `image_id`-keyed stopgap covers `driver-uart` alone.
  **ACCEPTED; its own RFC next.**
- **E-013** — the gate tools' own tests run under no mechanism. This is the
  first release where that constrains the work: `fjell-kernel` has no `[lib]`,
  so every claim in the interrupt plane rests on a QEMU log rather than a test.
- **E-014 / E-015 / E-016 / E-017** — carried unchanged from 0.24.0. The
  instrument audit's 33 findings remain open and its 22 `sound` verdicts remain
  provisional.

### Also in this release (RFC-0.25-002)

- The **5-folder RFC lifecycle** (`proposed/`, `accepted/`, `done/`,
  `archive/`, `handoffs/`), and an RFC 000 that finally **states
  folder-as-source-of-truth** — a rule two files had been citing it for while
  it mentioned folders zero times.
- `rfc-status-folder` reads three folders and narrows `proposed/` to `Proposed`
  only, demonstrated failing in both directions before being trusted.
- The RFC filename prefix is documented as a **batch label, not a release
  claim** — nine of the sixty-four prefixed RFCs that record a shipped release
  shipped under a different milestone than their prefix names.

---

## [0.24.0] — 2026-08-03 — The instruments audited, and the ones that lied repaired

No new OS functionality; no kernel, ABI, capability, lease, IPC, or crypto
behaviour change. This line's subject is the **verification apparatus itself** —
the ~55 gates, tiers, CI jobs, and committed artifacts that certify every other
release claim this project makes.

Eleven instances of an instrument reporting success without having checked had
been found before this line. Every one was found **incidentally**, while doing
something else. Eleven for eleven, by accident.

### Added — the instrument audit (RFC-0.24-001)

- `docs/src/assurance/instrument-audit.md` — one register, one row per
  instrument, four passes: the 12 release-rehearsal gates, the 19 `test-all`
  tiers, the 8 committed state-asserting artifacts, the 16 CI jobs.
- `docs/src/assurance/instrument-audit-closeout.md` — the disposition: what was
  repaired, what was deferred and to which erratum, and what the audit found
  about the review process itself.
- A five-mode taxonomy — scope blindness, proxy attestation, fail-open on
  absence, weak predicate, stale assertion — derived from the eleven known
  instances, so "be careful" becomes something checkable.
- The rule every row rests on: **an instrument with no demonstration is recorded
  `UNAUDITED`, never `sound`.**

**Result: 58 instruments — 22 sound, 33 findings, 3 `UNAUDITED`.** Before this
line, all of them were reporting green.

### Fixed — the seven that could not wait (RFC-0.24-002)

- **Gate 1** passed on a workspace that did not compile. Its verdict was a
  substring search over combined output; a compile error prints neither
  `FAILED` nor `test result: FAILED`, so the first mechanical gate reported
  `PASS` at exit 101. Gates 1 and 2 now read exit status.
- **`smoke.rs`** ran `m8` for any unrecognised milestone and reported
  `TEST:M8:PASS`.
- **`fjell-unsafe-audit --check`** computed, printed, and then ignored its own
  category verdict. One site in the committed tree was failing it silently —
  the only live, present-tense false green in the whole audit.
- **`ci-unsafe-audit`** scoped `--root crates`, missing a real `unsafe` site
  that both local instruments catch.
- **`qemu-negative lease` and `evidence`** passed against an empty expectation
  set — the RFC 025 placeholder behaviour v0.19 was meant to have retired.
- **`ci-proptest` ran zero tests.** All 24 `proptest!` cases live in `tests/`,
  which `--lib` excludes, so a job named "Property tests" was green having run
  nothing — including the 14 cases that cross-check the Verus proofs behind
  capability 8/8 and lease 5/5.
- **`ci-schema-gate`** was named "Verify frozen schemas have not drifted" and
  checked only that files were non-empty; with the files deleted it passed
  outright. Renamed to what it does, and its two comments describing
  unimplemented behaviour removed.

### Fixed — the ABI gate could not identify its own items (RFC-0.24-003)

The gate most responsible for detecting breaking changes, found by re-deriving
a `sound` verdict rather than by any failure:

- **45 of 423 baseline items were never compared.** The diff key omitted
  `module` and collected into a `BTreeMap`, so duplicate keys silently
  overwrote — last one wins. A corrupted signature on a shadowed item reported
  `PASS`.
- **`pub const fn` was parsed as a `const` named `fn`** — 15 items.
- **`pub unsafe fn` matched no pattern at all** — `sys_audit_drain_ptr` and
  `sys_audit_drain_raw`, in the crate carrying the syscall ABI, had **never**
  appeared in any snapshot. Not misnamed: absent.
- **Inline `mod` blocks were untracked** — 162 items took their file's path.
  `fjell-service-api` declares six inline modules each with its own
  `pub const READY`; all six collapsed to one entry.
- **A file outside the module tree was scanned as public ABI** — `storaged.rs`
  has no `mod` declaration anywhere, so 17 items asserted stability over code
  not compiled into the crate.
- **Methods had no impl scope** — found by the new duplicate-key check on its
  first run, the first defect in this milestone caught by an instrument rather
  than a person. Identity is now `(crate, module, impl_type, kind, name)`.

The baseline was regenerated under a corrected scanner, which is the most
dangerous action in the line: a real breaking change would have been absorbed
and lost. Guarded by a reconciliation registered **in advance** and reproduced
independently — every difference assigned a cause, zero unexplained.

### Changed

- RFC identifiers drop the `v` prefix from 0.24 onward, matching the release
  tags, which never carried one. Historical RFCs keep their names.
- The ABI snapshot carries a declared item count; a file that does not parse
  completely now fails rather than reading as empty or partial.

### Known limitations carried into this release

- **E-014** — six instruments decide a semantic property by matching a fixed
  string. ACCEPTED; the family needs one design answer, not six patches.
- **E-015** — hand-enumerated instrument scopes have drifted: 19 of 89 crates
  are never named in CI, and the `semantic` negative category has never run
  there. ACCEPTED.
- **E-016** — nothing verifies any document link, index, or count. The RFC index
  has zero instrument coverage; 13 doc links are broken; the audit's **own**
  totals table drifted unnoticed. ACCEPTED.
- **E-017** — RFC-0.24-001 requires every `sound` row to carry a committed
  demonstration. Two rows were found violating it and were corrected; the
  re-derivation of the remaining rows is **incomplete**, so the sound count is
  provisional. ACCEPTED, and the reason RFC-0.24-001 ships
  `Implemented-with-Errata`.
- **E-013** — the gate tools' own tests run under no mechanism: skipped by
  `test-all` tier 1's `--lib`, and never named in any CI job. ACCEPTED.
- **E-012** — the v1.0 checklist signs a build output that does not exist.
  ACCEPTED, deferred to v1.0 preparation.

**This milestone made the instruments more honest, not honest.** 33 findings
remain open, their instruments are still green, and each is recorded, grouped,
disclosed, and scheduled.

---

## [0.23.0] — 2026-08-01 — Semantic plane live; milestone markers by identity

The first release line to add runtime behaviour rather than documentation or
tooling, and the line in which the project's distinguishing architectural bet
runs for the first time.

### Added — the ABDD live path (RFC-v0.23-001)

- `sample-service` emits an intent node, `semantic-stream` routes it, and the
  **`proxy-text` task** renders it. Emitter and renderer are now separate
  processes, which is what ABDD requires and what the tree did not do.
- The return leg: `proxy-text` issues an `ActionRequest`, capability-checked,
  with the **refusal** case demonstrated alongside the accept. A boundary is
  shown to exist by it saying no.
- `tests/qemu/profiles/semantic.toml` — a fail-closed profile gating the whole
  path, so it cannot rot.
- Chunked byte transfer (`fjell-service-api::chunked`) for kilobyte-scale
  semantic nodes. A **documented divergence**: `ipc.md` specifies a
  capability-granted shared region for bulk transfer, which is `DmaShare` — one
  of the nine declared-but-undispatched syscalls, so unavailable.

### Fixed — the violation the live path exists to remove

- `fjell-init` no longer links `fjell-proxy-text`. It had been constructing
  `StateNode`/`EventNode` values and rendering them **in its own address
  space**, across 13 call sites — emitter and renderer in one process, exactly
  what the architecture forbids. Its serial output resembled an ABDD
  demonstration and was an ABDD violation.

### Fixed — milestone markers (RFC-v0.23-002)

- Markers are keyed on the kernel-attested `image_id`, not on hardcoded
  task-table indices. `TEST:V0.7-SYNC:PASS` previously meant *"whatever task
  occupies index 19 exited cleanly"*; all four smoke profiles rested on markers
  of that kind, and none verified the service it named.
- `init`'s M8 waits passed **endpoint IDs where CSpace slots were expected**, so
  the M8 section never ran — concealed because `TEST:M8:PASS` attested a
  different task's exit. The `m8` profile had been green while the path it is
  named after never executed. It now runs; 18 `M8:` narration lines appear.
- `init` never had a real `image_id`: spawned directly in `kmain` rather than
  through `spawn()`, it sat at the `ImageId(0xFFFF)` sentinel, so the identity
  scheme could never have matched its own exit.

### Known limitations carried into this release

- **E-013** — `fjell-kernel` declares only `[[bin]]`, so `test-all` tier 1's
  `cargo test --workspace --lib` skips it silently. Five `#[cfg(test)]` modules
  have never executed under the tier that claims to run them, including
  `lease/mod.rs`, the kernel-side half of a Verus release-required target.
  ACCEPTED, deferred; the fix is architectural.
- **E-012** — the v1.0 release checklist's Step 9 signs a build output that does
  not exist. ACCEPTED, deferred to v1.0 preparation.
- The nine declared-but-undispatched syscalls remain undecided, and now have a
  concrete cost: `DmaShare` blocked the documented bulk-transfer path.

---

## [0.22.0] — 2026-07-31 — Gate integrity

RFC-v0.22-001. No new OS functionality; no kernel, ABI, capability, lease,
IPC, or crypto behaviour change. Strengthens the mechanical gates
themselves — the instruments that certify this project's release claims —
after RFC-v0.21.3-001 found four separate instances of a gate reporting
green while a documented rule went unmet.

### Added

- New Gate 12 (`tools/fjell-consistency-check/`, `cargo xtask
  consistency-check`): declared-vs-actual-state checks.
  - `syscall-surface` — compares declared `SyscallNumber` variants,
    dispatched match arms, and a committed `tests/syscall/expected.toml`
    (35 declared, 26 dispatched, the explicit 9-name undispatched set).
  - `errata-limitations` — every `ACCEPTED` erratum in `rfcs/ERRATA.md`
    must be referenced in `docs/src/releasing/v1-limitations.md`.
  - `rfc-status-folder` — each RFC's `Status:` field must agree with its
    `rfcs/proposed/` vs. `rfcs/done/` folder.
  - `handoff-status` — each handoff's inherited Status must match its
    governing RFC's actual Status.
- Erratum **E-012** recorded: the v1.0 release checklist's Step 9
  references a `target/release-bundles/*.bundle` path that
  `package_release.rs` never produces. Classified ACCEPTED (a deliberate,
  disclosed v1.0-checklist-specific gap — v1.0 is not in view for this
  line); must be resolved before v1.0 preparation begins.

### Fixed

- **Gate 11 (callsite-audit) no longer decides capability/lease/BCB
  conformance by substring match.** The prior `src.contains(...)` check
  passed if the required token appeared anywhere in the file, including a
  comment, a doc-string, or an unrelated function. Now strips comments and
  string-literal contents before searching, and scopes the LEASE- and
  CAP-CALLSITE checks to the relevant function's body via brace-matching.
  Re-running the strengthened check against the real codebase found no
  violation of any of the three checks.
- **Gate 4 (ABI snapshot) is no longer formatting-sensitive.** Signatures
  are now whitespace-normalised before hashing, and a wrapped
  (multi-line) declaration is joined before normalising. A whole-tree
  `cargo fmt --all` now produces zero signature changes (previously 163 at
  v0.21.3, entirely cosmetic). One-time baseline regeneration: 404/404
  items, 0 added, 0 removed, 28 signatures changed — all attributable to
  normalisation alone, confirmed by name-for-name comparison.
- **`rfcs/done/RFC-v0.17-001-trust-anchor-provisioning.md`'s Status field
  was stale for two release lines.** It read "Accepted (design options —
  requires architect decision)" while the decision it named was recorded
  2026-06-04 and that ruling's v1.0-tier deliverable (TOFU provisioning
  behind `--allow-tofu-provision`) shipped in v0.20.0. Corrected to
  `Implemented (v0.20.0)`, with an explicit deferred note for the
  remaining tiers (factory-station v1.1, hardware-anchored v2+). Caught
  mechanically by the new `rfc-status-folder` subcheck — the first time
  this project's "status fields that lie" anti-pattern (RFC 000) was
  found by a gate rather than by review.
- Two stale "gates 1-8" references in `crates/fjell-tools/src/main.rs`'s
  own usage text and doc comment, and the repo-wide "eleven gates" sweep:
  one live forward-looking claim updated (`docs/src/roadmap/roadmap.md`),
  three frozen historical bundles given correction notes in place
  (`handoff-0.21.2/implementation-notes.md` ×2, `handoff-v0.19-v0.20.md`).

### Notes

- `cargo xtask release-rehearsal` reports **ALL MECHANICAL GATES PASS**
  across all twelve gates. Gate 9 remains the manual, human-only gate and
  is correctly unsigned.
- Review record: `rfcs/handoffs/RFC-v0.22-001-gate-integrity/review-record-slices-1-4.md`
  identifies a v0.23 candidate: `ACCEPTED` in the errata register has no
  gate, review-by date, or owner-acknowledgement requirement of its own,
  so it is structurally the path of least resistance for reclassifying an
  inconvenient `OPEN` erratum. Not decided or acted on in this release.

---

## [0.21.3] — 2026-07-30 — Build restoration and as-built reconciliation

RFC-v0.21.3-001. No new OS functionality; no security-boundary change.
Corrects regressions introduced by `5091e54` and reconciles documentation
with the shipped implementation. No v1.0 tag activity.

### Fixed — build restoration (blocker)

- **`Cargo.toml` did not parse.** `members` was an unterminated, non-recursive
  glob (`5091e54`), so `cargo metadata` — and therefore every `cargo`
  entry point, including `cargo xtask release-rehearsal` — failed before
  doing any work. Restored the explicit 88-entry member list. `cargo
  metadata --no-deps` now exits 0 with 88 members; no globs.
- Removed 56 empty, untracked leftover directories under `crates/` from the
  v0.21.0 reorganization that made a glob-based member list unrecoverable
  in the first place.
- `cargo fmt --all` applied workspace-wide (254 files) — the manifest fix
  is what made this possible for the first time since the outage.
- Two Gate 2 (unsafe-audit) regressions from the formatting pass fixed:
  `cargo fmt` separated 4 `// SAFETY:` comments from their `unsafe` token
  by one line (macro-arm and function-body expansion); moved each comment
  to sit immediately above `unsafe` (comment-only, no compiled tokens
  changed). `fjell-unsafe-audit`: 274/274, fmt-stable.
- Fixed two stale pre-v0.21.0 paths in `tools/fjell-abi-snapshot`'s
  `STABLE_CRATES` table (`fjell-audit-format`, `fjell-bundle-format` had
  moved under `crates/formats/`), which made the tool see zero items in
  both crates and report 28 real items as "removed." Regenerated
  `tests/abi/snapshot.json` (401 → 404 items); verified the pre-fmt
  baseline was never stale in content — only the tool's paths were, and
  every post-fmt signature change is attributable to formatting alone.
- Made `tools/fjell-repro-check`'s `--skip-build` mode fail closed: a
  missing baseline previously auto-recorded itself and reported PASS,
  so this tier detected nothing. Recording now requires the explicit
  `--record-baseline` flag and is never a side effect of a check run.
  Committed `tests/repro/baseline-digests.txt`.
- Ran the two-build reproducibility check for the first time since the
  outage: PASS, 29 artefacts identical, in one environment — the
  reproducible-build NFR holds within an environment.

### Fixed — as-built documentation reconciliation

- Corrected the documented syscall surface: `fjell-abi` declares 35
  syscall numbers, but `trap/syscall.rs` dispatches 26 (verified against
  source, not assumed); the other 9 are declared and have user-space
  wrappers but return `UnknownSyscall`. Updated
  `docs/src/external-design/kernel.md`, `capability-lease.md`,
  `docs/src/abi/ipc-register-layout.md` (removed the nonexistent
  `SyscallNumber::IpcTrySend`), and replaced the 7-line
  `docs/src/api/syscalls.md` stub with the authoritative 26-entry
  catalog. Recorded as ERRATA E-011: `sys_cap_install_with_rights`'s
  doc-comment claims a kernel rights check that cannot execute, because
  `CapInstall` is not dispatched at all — not a live security hole (it
  fails closed), but not shipped behaviour either. Disposition of the 9
  deferred to v0.22.
- Fixed `docs/src/SUMMARY.md`: a duplicate-file mdBook build error
  (`./intro/what-is-fjell.md` listed twice), 7 dead links to a renamed
  handoff-bundle directory, and wired in `docs/src/requirements/`,
  `docs/src/external-design/` (9 subsystem pages), and
  `docs/src/roadmap/roadmap.md`, none of which mdBook had ever built.
- Rebuilt `rfcs/README.md` against `rfcs/done/` (154 files):
  bidirectionally verified every file is linked exactly once and every
  link resolves. Moved the v0.11–v0.15 RFCs out of "Proposed" (they were
  listed there at paths that never existed; all are actually
  implemented) and added the previously entirely-unlisted v0.9.0,
  v0.9.4, v0.10.0, and v0.16.0 sections.
- Corrected stale figures in the root `README.md` (version, RFC count,
  unsafe-site count re-derived from `fjell-unsafe-audit`) and in
  `docs/src/history/handoff-0.21.2/*.md` (version stamps v0.21.1 →
  v0.21.2).
- Corrected the claim that Gate 9 was the sole remaining blocker to
  v1.0.0 in `ROADMAP.md` and `docs/src/roadmap/roadmap.md`: the
  mechanical gates could not run at all at v0.21.2, so that claim was
  never actually verified.

### Known limitations introduced or clarified by this release

- 9 of 28 prebuilt service binaries can rebuild to different bytes with
  no source change (same file size); confirmed cross-environment rather
  than within-environment via the two-build check above. Root cause
  (build/link determinism) deferred to its own v0.22 RFC.
- The ABI snapshot gate is formatting-sensitive by design (line-based
  signature hashing) — a whole-tree `cargo fmt` invalidates it wholesale.
  Deferred to the v0.22 candidate list.
- The durable disposition of the 9 declared-but-undispatched syscalls
  (implement / remove from the ABI / keep reserved) is not decided by
  this release.

---

## [0.21.2] — v1.0 handoff bundle + stale-reference cleanup — `KNOWN-BAD`

**`KNOWN-BAD`** (RFC-v0.21.3-002, Decision request 2, owner-accepted
2026-07-30): this tag's workspace manifest does not parse (`Cargo.toml`'s
`members` array is an unterminated, non-recursive glob — introduced by
`5091e54`, tagged as part of this release regardless). `cargo metadata`
fails, so every `cargo` entry point is unreachable and no gate in this
release can be re-run. Nothing in the tree below builds. Superseded by
`0.21.3` (RFC-v0.21.3-001), which restores the build and re-verifies every
mechanical gate. The tag is kept, not deleted or moved — see
`rfcs/ERRATA.md` and `rfcs/done/RFC-v0.21.3-001-build-restoration-and-as-built-reconciliation.md`
for the full account.

### Added

- **Compact handoff bundle** at `docs/src/history/handoff/`: role-based,
  evidence-focused handoff documents (project summary, external design,
  implementation notes, testing and gates, ops/security, decision log) plus
  a bundle README and an evidence-generation note. Wired into SUMMARY.md
  under Development History.

### Fixed

- **README stale version in prose**: the Overview said "Current version:
  v0.15.1"; now v0.21.1. (The badge was already corrected in v0.21.1; this
  was a second occurrence in body text.)

---

## [0.21.1] — Audit: RFC compliance, dead code, test/doc alignment

Five-dimension audit (RFC compliance · dead code · test coverage · code/test
alignment · docs/codebase alignment).

### Fixed — RFC compliance (Dimension 1)

- **`PolicyAction::QueryState` missing** (`fjell-fleet-format`): `fjell-fleetd`
  used `PolicyAction::QueryState` which did not exist in the enum, causing a
  compile error and silently excluding fleetd from the build. `FleetActionKind`
  already had `QueryState = 0x07`; `PolicyAction` now has `QueryState = 0x08`.
  The variant represents "query fleet node state (read-only, policy-gated)".

### Fixed — dead code (Dimension 2)

- **`fjell-syncd` unused imports removed**: `SNAPSHOT_ENVELOPE_V2`,
  `SnapshotImportError`, `SnapshotImportOutcome` were imported but unused
  (v0.7.2 import pipeline not yet wired). Replaced with a comment marking
  them for the storaged import path.
- **`fjell-diagnosticsd` unused-assignment suppressed**: `t`, `w0`, `w1`
  initialized to `0` before `lateout` asm binding; the initial value is
  required by Rust but never read — the asm overwrites via `lateout`. Annotated
  with `#[allow(unused_assignments)]` and explanation.
- **`DmaRegionEntry::user_va` and `page_count` annotated**: fields are stored at
  DMA alloc time and read by `unmap_user_va_for`; the unmap step is currently
  bypassed in `revoke_by_pa` due to page-table corruption under v0.8.x
  (full analysis in the existing `revoke_by_pa` comment). Annotated with
  `#[allow(dead_code)]` and RFC-v0.7.4-001 reference.
- **`unmap_user_va_for` annotated**: implements RFC-v0.7.4-001 clause 1
  (PTE unmap before DMA frame free); bypassed in `revoke_by_pa` until the
  root cause of the v0.8.x corruption is isolated. Annotated with
  `#[allow(dead_code)]` and the deferred-path explanation.
- **`_stack_top` renamed**: kernel `stack_top` was computed but then
  superseded by `RAM_END` as `map_end` (mapping only to `stack_top` caused
  `StorePageFault` in spawn with many services). Renamed to `_stack_top`.

### Fixed — documentation / codebase alignment (Dimension 5)

- **README version badge**: was `0.15.1`, now `0.21.0`.
- **`docs/src/assurance/mmio-audit-v0.12.md`**: updated three crate paths to
  `crates/services/` after the v0.21.0 reorganization.
- **`docs/src/sdk/writing-a-service.md`**: `crates/fjell-sample-service` →
  `crates/services/fjell-sample-service`.
- **`docs/src/internals/local-development.md`**: workspace layout updated to
  show the new `arch/`, `drivers/`, `formats/`, `services/` subdirectories.

### No action required

- **Audit ring `get()`, `len()`, `dropped()`, `pending()` dead methods**:
  all carry `#[allow(dead_code)]` with existing justification. `sys_audit_drain`
  uses `peek_at()` and `drain_n()`. These utility methods are API completeness
  stubs retained for future diagnostic tooling.
- **All other `#[allow(dead_code)]` annotations**: reviewed and confirmed
  legitimate — each has a RFC reference, future-wire justification, or ABI
  completeness note. No suppression without explanation exists.

---

## [0.21.0] — Crate subdirectory reorganization + horizontal doc cleanup

### Changed — crate structure

Introduced four subdirectories under `crates/` to group the 80 crates by
role. Crate names and the public API are unchanged; only path references in
`Cargo.toml` files were updated.

- `crates/arch/` — architecture trait and platform implementations
  (fjell-arch, fjell-arch-riscv64, fjell-arch-arm64)
- `crates/drivers/` — hardware device drivers
  (fjell-driver-virtio-blk, fjell-driver-virtio-net)
- `crates/formats/` — all 22 data-schema crates (`*-format`)
- `crates/services/` — all 29 runtime RISC-V program crates (`*d` daemons
  plus fjell-init, fjell-bootctl, fjell-cap-broker, fjell-devmgr,
  fjell-neg-test, fjell-sample-service, fjell-proxy-text,
  fjell-semantic-stream, fjell-service-manager, fjell-svc-fault,
  fjell-svc-timeout)

The 24 remaining library and infrastructure crates stay flat under
`crates/` (fjell-kernel, fjell-abi, fjell-cap, fjell-ipc, fjell-syscall,
fjell-semantic-*, fjell-dtb-*, fjell-tools, fjell-sdk, etc.).

### Cleaned — horizontal file audit

Systematic scan of all directories for stale, misplaced, or redundant files,
following the same discipline applied to the root directory in v0.20.2.

- **ADR duplicates resolved**: old superseded ADRs 0001–0010 (v0.1.0–v0.1.3
  naming scheme) moved to `docs/src/adr/superseded/`. The migration is
  recorded in `docs/src/adr/ADR-RENAME.md` (RFC 045).
- **`docs/src/development/` removed**: v0.1.x draft directory superseded by
  `docs/src/internals/`. Unique content (`negative-tests.md`) moved to
  `docs/src/internals/negative-tests.md` and added to SUMMARY.md.
- **`docs/src/getting-started/` removed**: not referenced by SUMMARY.md;
  unique FAQ content merged into `docs/src/faq.md`.
- **`docs/src/perf/baseline.md`** synced with the full content from
  `docs/src/perf/baseline.md` (was a 7-line stub).
- **Empty template directories removed**: two brace-expansion artifact dirs
  in `docs/src/` (`{identity,release,...}` and `{intro,tutorials,...}`).
- **`rfcs/archive/`** (empty) removed.
- **`tests/runs/`** added to `.gitignore` (ephemeral test-run logs).
  *Correction (2026-09-09): it was not. `git log -S "tests/runs" -- .gitignore`
  returns nothing — the rule was never added, and its absence is why `git add -A`
  later committed 22 run directories at `78d8ea3`. Added for real on 2026-09-09,
  with those 44 files untracked in the same commit. Recorded rather than deleted,
  because a claim that was believed for several releases is part of the record.*

---

## [0.20.2] — QEMU disk-image + dead-code cleanup

### Fixed

- **QEMU disk image creation no longer requires `qemu-img`** — `qemu_run`
  previously called `qemu-img create` and silently discarded the result when
  the tool was not found, causing every QEMU profile to fail with
  "Could not open 'fjell-disk.img': No such file or directory".
  A 16 MiB raw QEMU image is now created directly from Rust (`File::create` +
  `set_len`), which works identically on all platforms without any external
  tool. On Arch Linux `qemu-img` is a separate package not installed by
  default with `qemu-system-riscv`; on Debian/Ubuntu it is in `qemu-utils`.
  Neither is required from v0.20.2 onward.

### Removed

- **`debug_u` dead-code warning in `fjell-sample-service`** — helper function
  added during the v0.20.0 IPC investigation was never removed after the
  diagnostic prints were cleaned up.

---

## [0.20.1] — v1.0 candidate: H-01 IPC ABI doc + H-02 WrongKind fix + release notes

First supported release of Fjell OS for the `riscv64gc-unknown-none-elf` /
QEMU `virt` profile. See `docs/src/releasing/v1.0-release-notes.md` for the
full claim statement, the explicit limitation list, and the publication
control requirement.

### Scope

v1.0.0 is a **narrowly scoped QEMU prototype profile**, not a broad
production operating system claim. Hardware readiness, multi-hart,
POSIX surface, and full store/upgrade negative coverage are post-v1.0
targets. The approved claim is:

> Fjell OS v1.0.0 is the first supported QEMU profile of a Rust-first,
> capability-based microkernel OS with lease-bounded authority, semantic
> observability, signed-bundle foundations, selective Verus machine-checked
> invariants, and fail-closed QEMU negative tests for the covered security
> boundaries.

### Fixed — kernel (v1.0.0 pre-release, H-02)

- **`WrongKind → WrongType` in `require_cap_on_ct`** — the local
  cap-error table in `trap/syscall.rs` previously mapped
  `CapError::WrongKind` to `SysError::InvalidCap`, diverging from the
  canonical `to_sys_error()` path in `rights.rs` which maps it to
  `SysError::WrongType`. No deliberate ABI reason existed. Aligned to
  the canonical mapping (architect review v0.20 H-02).

### Added — documentation (v1.0.0 pre-release, H-01)

- **`docs/abi/ipc-register-layout.md`** — normative IPC register layout
  contract: a0 (status/handle), a1 (packed tag), a2..a5 (words), a6
  (kernel-attested sender identity), a7 (syscall number). Documents the
  word-count packing requirement, the badge removal, the E-010 historical
  note, and the lease-bound IPC revocation semantics. Covered by ABI
  stability commitment (RFC-v0.10-002) from v1.0.0 onward.
- **`docs/src/releasing/v1.0-release-notes.md`** — claim statement, prohibited
  claims, Gate 9 limitation table, and publication control requirement.

### Validation

All previous v0.20.0 validation carries forward. The WrongKind fix does not
affect any currently-passing test (no neg-test scenario exercises
`require_cap_on_ct` with a wrong-kind cap on the affected syscalls). The
fix is confirmed by the capability profile still passing 8 markers.



## [0.20.0] — v1-readiness: fail-closed negative-test gate + IPC words ABI fix

Implements every release blocker, high-priority, and medium-priority item from
the v0.19.0 architect review. The fail-closed harness requirement (RB-01)
immediately proved its worth: it exposed that both IPC negative markers had
been false passes since their introduction, concealing a kernel ABI bug that
silently dropped every IPC payload word.

### Fixed — kernel

- **IPC words ABI broken end-to-end** (latent since the words API was
  introduced; exposed by RB-01). Two stacked defects: (a) the
  `sys_ipc_call_words` userspace wrapper sent the raw label without packing
  the word count into tag bits 16–23, so the kernel's `build_msg` copied
  `tag.words = 0` payload words; (b) `deliver()` wrote the sender badge to a2
  and shifted the words to a3..a6 — userspace `sys_ipc_recv_msg` reads w0
  from a2 (always the badge = 0) and word 3 collided with the RFC 055
  identity write. Every payload word was lost in transit; label-only
  protocols (policy, svc READY) worked, which masked the breakage. Both
  sides now match the published recv ABI: a1 = packed tag, a2..a5 = words,
  a6 = identity. The undelivered badge had no userspace consumer and is no
  longer written.
- **Lease revoke now cancels server-side reply edges** (RFC 050; the
  finding recorded in v0.19.0). `wake_or_cancel_blocked_ipc_for_lease`
  previously walked endpoint sendq/recvq waiters only — a caller blocked
  awaiting a reply was never woken, and the server's later `sys_ipc_reply`
  met a live-but-stale edge instead of the contract-specified `BadState`.
  The function now binds the CapTable, calls `cancel_replies_for_lease`,
  and wakes each cancelled caller with `LeaseRevoked` under the same
  terminal-state guard as the queue wakes.

### The false-pass chain these fixes dismantled

With words dropped, sample-service bound `LeaseId(0)` — a lease revoked by
an earlier scenario — so its "blocked" recv/call failed instantly with
`LeaseRevoked`; the old any-error marker arms printed PASS anyway, and the
late-reply tail left neg-test blocked in a recv that could never complete,
shadowing the policy/audit/svc scenarios in some boots. After the fixes the
full protocol runs genuinely: sample blocks on the real leased cap, revoke
wakes it through the reply-edge cancellation, and `sys_ipc_reply` returns
`BadState`. **`NEG:IPC:LATE_REPLY_REJECTED:PASS` is real for the first time;
the ipc profile is restored to 3/3 markers.**

### Release blockers (architect v0.19.0 §6)

- **RB-01a** — `check_err` emits the PASS marker ONLY on the exact expected
  error; wrong-error and unexpected-success emit harness markers without the
  PASS marker. The same fix applied to the two inline match sites (neg-test
  late-reply, sample-service BLOCKED_CALL — the latter now requires
  `LeaseRevoked` specifically).
- **RB-01b** — `qemu_run::run_profile` fails any run whose serial log
  contains `NEG:HARNESS:WRONG_ERROR`, `NEG:HARNESS:UNEXPECTED_OK`,
  `TEST:FAIL`, `kernel panic`, or `panicked at`, even when every expected
  marker matched.
- **RB-02** — Gate 11 (`callsite-audit`) is genuinely wired into
  `release-rehearsal` and blocking. (The v0.19.0 edit had silently no-opped;
  the gate line now appears in rehearsal output.)
- **RB-03** — `docs/src/releasing/v1-limitations.md` placeholder statement replaced
  with the current per-category status, including the explicit non-gating of
  store/upgrade.
- **RB-04** — `cargo xtask provision-dev` implemented. Refuses without the
  explicit `--allow-tofu-provision` flag (RFC-v0.17-001 ruling); with the
  flag writes `provision/dev-trust-anchor.key` + `provision/PROVENANCE.toml`
  (mechanism = "tofu-dev"). fjell-verifyd embeds the key at build time;
  unprovisioned builds keep the legacy all-zero dev key and log a loud
  startup warning — the silent default is eliminated.

### High-priority (architect v0.19.0 §3)

- **H-01** — CI negative-profile artifact paths fixed to
  `tests/qemu/artifacts/${{ matrix.category }}/` (Option B).
- **H-02** — `qemu-utils` added explicitly to all three CI QEMU jobs.
- **H-03** — store/upgrade decision recorded (Option B): the profiles are
  marker specifications with no emitting scenarios yet; they stay out of the
  v1 gate, documented in v1-limitations, and a manual run fails honestly.
- **H-04** — `verus-check --release-required` fails closed when the detected
  or pinned Verus version cannot be established, not only on explicit
  mismatch.
- **H-05** — `rfcs/README.md` updated: RFC-v0.17-001 listed as Accepted with
  the done/ link and ruling summary.

### Medium-priority (architect v0.19.0 §4)

- **M-01** — boot-control gate status normalized in `proof-gate-policy.md`
  (tier 2 / pilot-required / release_required = false / promotion scheduled).
- **M-02** — callsite-audit documented as a *static heuristic guard* in the
  policy and the Gate 11 label, with the recommended strengthening recorded.
- **M-03** — every remaining silent setup-failure return in neg-test now
  emits `NEG:HARNESS:SETUP_FAILED` plus a scenario-identifying line
  (rights_denied, lease_revoked ×4, dma_zeroize ×2, ipc_blocked_recv,
  svc_timeout ×2, svc_fault ×2).

### Changed

- neg-test scenario order: the two cross-service IPC protocol scenarios run
  last, so a coordination stall can never shadow the policy/audit/svc
  categories (defense in depth; with the kernel fixes the boot completes).

### Validation

All 9 negative categories PASS under fail-closed checking (capability 8,
mmio 3, dma 3, audit 1, user-copy 2, policy 4, harness 1, ipc 3, svc 2 —
27 real markers), all 4 QEMU smokes PASS, 566 host tests PASS, repro check
PASS, `verus-check --all-pilot` 3× MACHINE-CHECKED-PASS with version match,
and `release-rehearsal` reports ALL MECHANICAL GATES PASS including the new
blocking Gate 11.



## [0.19.0] — Architect review implementation: real QEMU negative tests + decision records

Implementation of all required and strongly-recommended actions from the
v0.18.3 architect review. First release with real QEMU negative-test coverage
across all nine categories.

### Highlights

**22 real QEMU kernel-refusal markers** now pass across 9 categories, replacing
the RFC 025 placeholder-PASS infrastructure that had auto-passed since v0.1.1
without booting QEMU. The fixes that unblocked this revealed several latent
issues: a profile loader bug (multi-line TOML arrays silently yielded empty
marker lists), per-task console line-buffering for `sys_debug_write` (timer
preemption was character-interleaving output from concurrent services), and
four distinct raw-slot-handle bugs in neg-test and sample-service (generation
mismatches were silently skipping scenarios).

### Fixed — kernel

- **`sys_audit_drain` null/kernel-space buffer** — returned `Ok` with 0 records
  when the ring was empty, violating the RFC 039 user-pointer contract. Upfront
  `UserPtr::new` validation now precedes the drain loop. Caught by the
  now-working user-copy negative tests.
- **Endpoint 5 (cap-broker dedicated endpoint)** — never allocated (`et.alloc()`
  call missing); every IPC to the cap-broker's private endpoint returned
  `InvalidCap` since introduction (RFC 040), silently preventing all four
  cap-broker policy enforcement tests from running. One-line fix activates
  the full policy enforcement test suite including identity-spoofing rejection.
- **Endpoint 6 (sample-service dedicated endpoint)** — allocated and wired;
  IPC blocked-call scenario routing was nondeterministic on the shared endpoint
  (any idle shared-ep receiver could steal the handshake).
- **DMA cap kind** — `sys_dma_revoke` requires `CapKind::DmaRegion`; the spawn
  grant used the legacy `DmaAlloc` alias, making explicit revocation silently
  impossible for all DMA-capable services. Updated to `DmaRegion` in spawn.
- **`sys_debug_write` per-task line buffering** — the per-byte syscall (one
  ecall per character) allowed timer preemption between bytes, producing
  character-interleaved output from concurrent services and shredding QEMU
  test markers. Kernel now accumulates bytes per-task and flushes atomically
  (SIE-masked) on `\n` or buffer-full, with 32-task × 160-byte static storage.
- **Console `_print` interrupt guard** — SIE masked for the duration of each
  kernel-side `write_fmt` call; kernel log lines are now line-atomic under
  preemption.
- **`MustRetire` kprintln** — adds observability to the retire-before-wrap
  epoch-MAX path (LEASE-VERUS-005, C6).

### Fixed — neg-test / sample-service

- **Raw-slot-constant handles** — four test scenarios in neg-test (RFC 049
  quartet: copy/mint/revoke/inspect without right) and two in sample-service
  (IPC blocked-recv/call setup) were using raw slot index as `CapHandle`,
  which fails generation validation after the first mint/drop cycle, silently
  skipping the scenarios from the second run onward. All fixed to thread the
  generation-correct handle returned by `sys_cap_mint`/`sys_cap_copy`.
- **Wrong error expectations** — kind-mismatch errors via `sys_mmio_map` and
  `sys_dma_alloc` return `WrongType` (canonical `to_sys_error` mapping) not
  `InvalidCap` (a divergent local table in trap/syscall.rs:98). Expectations
  aligned; divergent mapping recorded as a follow-up finding.
- **Silent skips replaced with diagnostics** — `check()` calls that returned
  nothing on failure, and `Err(_) => {}` arms that swallowed errors, are
  replaced with `debug_err` / `debug_policy` diagnostic output so harness
  failures are visible in serial logs.

### Fixed — tooling

- **Profile loader multi-line TOML arrays** — the minimal TOML reader in
  `qemu_run.rs` parsed multi-line `expected_markers = [...]` arrays as empty
  lists (the array-open line `key = [` parsed as empty; continuation lines
  had no `=`). Every real negative profile silently degraded to
  placeholder-PASS since v0.1.1. Multi-line accumulation added.

### Added — architect review implementation

- **Verus toolchain version check** — `verus-check` now prints detected and
  pinned Verus versions; on mismatch issues a warning and blocks
  `--release-required` to ensure proofs are certified under the locked
  toolchain.
- **`cargo xtask callsite-audit`** — Gate 11: three static checks that the
  security-critical call sites use the model-conformant helpers
  (LEASE-CALLSITE-001: no `wrapping_add` on lease epoch;
  CAP-CALLSITE-001: `is_subset_of` present in cspace.rs mint path;
  BCB-CALLSITE-001: no duplicate mirror-selection logic).
- **`docs/src/assurance/proofs/review-records/v0.18-architect-review-decisions.md`**
  — formal record of architect decisions D1–D6, the two-milestone exception
  text (D3), and the trust-anchor provisioning tier→mechanism ratification.
- **RFC-v0.17-001 accepted** — moved to `rfcs/done/`; §4/§6 decision ratified:
  TOFU dev profile requires explicit `--allow-tofu-provision` flag;
  factory station for v1.1; hardware-anchored for v2+.
- **Scope guardrail** in `proof-gate-policy.md`: Verus stays out of
  drivers, scheduler, MMIO/DMA, and services.
- **Boot-control promotion scheduled** in ledger (architect D5).
- **`docs/src/releasing/v1-limitations.md` item 6** — updated from "pending" to the
  ratified provisioning decision.

### Known findings recorded (not blocking)

- Two divergent `CapError→SysError` mappings in the kernel: the canonical
  `to_sys_error` (rights.rs) maps `WrongKind → WrongType` while a local table
  in `trap/syscall.rs:98` maps it to `InvalidCap`. Neg-test expectations
  aligned to the canonical mapping; the divergence is a follow-up cleanup item.
- `NEG:IPC:LATE_REPLY_REJECTED` — pending; the reply-edge cancellation path
  via `wake_or_cancel_blocked_ipc_for_lease` does not clear the server-side
  reply table, so `sys_ipc_reply` behaviour after lease revocation is
  inconsistent with the RFC 050 contract in the dedicated-endpoint path.
- `NEG:SVC:READY_ACCEPTED` and `NEG:SVC:UNAUTHORIZED_READY_REJECTED` — pending;
  timing-dependent on service-manager readiness at neg-test startup.



## [0.18.3] — v1 hardening: triage of owner-review findings

Full triage and implementation of the v1-readiness review (code defects,
documentation gaps, workflow gaps). First release validated end-to-end with
**QEMU 8.2.2 + Verus both present**: all four smoke profiles PASS on a
freshly rebuilt image, all host tiers PASS, 20 proof obligations
machine-checked, full two-build reproducibility PASS.

### Fixed

- **Kernel dispatch debug-name table** (`trap/dispatch.rs`): removed the
  stale duplicate arms for slots 7/8 (the unreachable-patterns warnings);
  slot 7 now correctly labels `neg-test`. Validated by booting m8 in QEMU.
- **Repro baseline workflow**: prebuilt service binaries rebuilt from
  current source and the SHA-256 baseline re-recorded with them (they had
  diverged after the v0.18.1 `fjell-abi` change — the exact tier-5 failure
  an owner verification run would hit after any `qemu-test`).
  `--skip-build` now tracks committed artefacts only: volatile `target/`
  paths are excluded from the baseline, so fresh checkouts and post-clean
  trees compare correctly. Full two-build mode re-verified: 29 artefacts
  identical. Baseline maintenance procedure documented in
  `tools/fjell-repro-check/README.md`.
- **fjell-tools warning baseline → 0**: dead `load_raw_key` removed, unused
  imports fixed, `MEAS_PORT` annotated as reserved.

### Documentation

- **Gate 9 single source**: new `docs/src/releasing/v1-limitations.md`
  consolidating the six manual-check items with their governing records
  (E-004, N1, N21, N23, console single-hart invariant, RFC-v0.17-001);
  the rehearsal Gate 9 message now points at it.
- **Six mdbook stub pages written**: what-is-fjell, why-fjell, quick-start
  (with boot output verified against a live v0.18.2 QEMU run, and two
  corrections — the apt package is `qemu-system-misc`, and toolchain
  prerequisites now include `rust-1.91-src` + `lld`), architecture
  overview, writing-a-service (canonical fjell-storaged template steps,
  no-`static mut` and IpcReply-`a1` invariants), and the v1-non-goals
  pointer page.
- **v1-readiness matrix refreshed** to v0.18.2: Verus formal-proof and
  reproducible-build rows added; test counts updated (566 host, 14
  properties).
- `console.rs` `TODO(M2+)` relabeled as the documented v1.0 single-hart
  design decision; `TOOLCHAIN.md` stale "environment blocker" section
  replaced with the validated Verus install recipe.
- **Known gap documented**: all nine QEMU negative-test categories are
  RFC 025 placeholders that PASS without booting QEMU; recorded in
  v1-limitations so test-all tiers 10–18 are not mistaken for
  fault-injection coverage.

### Changed

- Smoke-test stub services (`fjell-netd`, `fjell-secure-transportd`,
  `fjell-driver-virtio-net`) carry an explicit STUB header and scoped
  `allow`s; the riscv cross-build warning count for them is now zero.



The owner's independent verification run surfaced two real defects, both
pre-dating the v0.17/v0.18 work. (The other reported behaviours were correct:
`verus-check` without Verus on PATH yielding `CONFORMANCE-ONLY` markers plus a
release-required `BLOCKING FAILURE` is the C7/Gate-10 design working;
`release-rehearsal` is its own xtask subcommand, not a `verus-check` flag.)

### Fixed

- **Reproducible-build gate (latent since v0.16.5).** RFC-v0.16-005 (H-04)
  switched `fjell-repro-check` from FNV-1a to SHA-256, but the committed
  `tests/repro/baseline-digests.txt` still held 16-hex-char FNV digests — so
  every `--skip-build` comparison since then was algorithm-mismatched and
  reported meaningless per-file "DIGEST DIFFERS". Fixes:
  - baseline re-recorded in SHA-256 (28 artefacts; prebuilt bins verified
    byte-identical to the v0.17.0 release before re-recording);
  - baseline file now carries an `# algo: sha256` header;
  - `load_digests` validates entries are 64-char hex and fails loudly naming
    the legacy-baseline cause (with re-record instructions) instead of
    emitting cross-algorithm diffs; unit test added.
- **`test-all` summary counters.** The FAIL filter only excluded notes
  starting with "skipped", so QEMU tiers skipped with "qemu-system-riscv64
  not found on PATH" were double-counted as failures (`PASS: 4 | FAIL: 14 |
  SKIP: 13` for one real failure), and a skip-only run would wrongly exit
  FAILURE. A single skip predicate now drives both counts.

No shipped-kernel, proof, or gate-policy change in this release.



Recovers and applies the architect's Stage-A approval conditions (C4–C8),
which were specified in the review session but lost to a sandbox outage
before they could land, and closes the RFC lifecycle for the Verus program.

### Changed (C6 — lease retire-before-wrap; the one shipped-code change)

- **`fjell_abi::lease`**: `lease_revoke_epoch` (wrapping mirror) replaced by
  the bounded `lease_revoke(u32) -> RevokeOutcome { Advanced(u32), MustRetire }`.
  At `u32::MAX` the lease MUST be retired, never wrapped.
- **Kernel** `LeaseTable::revoke` now routes through the shared helper: the
  epoch never wraps; at `MAX` the slot is retired (state stays `Revoked`,
  epoch frozen), closing the u32/nat divergence the original conformance note
  documented. Cross-checked for `riscv64gc-unknown-none-elf`.
- **Verus lease model**: proofs carry the `epoch < u32::MAX` precondition;
  new **LEASE-VERUS-005** bounded-domain lemma (revoke maps exactly onto
  `Advanced(old + 1)`). Lease module now **5 verified** → totals **20
  obligations, 0 errors** (re-checked under the pinned toolchain).
- **Conformance**: 4 C6 boundary tests added (epoch 0, 1, MAX-1, MAX ⇒
  MustRetire) → 23 conformance cases; property tests → 14 (incl. the MAX
  boundary property).

### Changed (C7 — honest xtask status values)

- `verus-check` markers are now `MACHINE-CHECKED-PASS` / `MACHINE-CHECKED-FAIL`
  / `CONFORMANCE-ONLY` / `CONFORMANCE-FAIL`; the conformance fallback never
  reports a bare PASS. JSON gains `machine_check = pass|fail|not_run` and
  `experimental`. Rehearsal counters, Gate 10 wording, and the `ci-verus`
  warning grep updated to the new markers.

### Changed (C4, C5, C8 — wording, rule, lock)

- C4: `verus_lemma_properties.rs` reworded — properties exercise the *Rust
  mirrors of intended proof obligations*; proof status lives only in the
  review record / `TOOLCHAIN.lock` (also corrects the now-stale "machine-check
  blocked" header).
- C5/R-V1: proof-gate-policy gains the R-V1 rule (a Verus FAIL keeps a target
  Experimental / blocks a promoted release even if all Rust tests pass) and
  the 9-item promotion artifact checklist (item 9: lease wrap modeled).
- C8: `TOOLCHAIN.lock` gains `[run]` (command, targets, host_os,
  last_success_date) alongside the pins; results updated to 20 obligations.

### Added / RFC lifecycle

- **RFC-v0.17-001 Trust Anchor Provisioning** drafted (recovered design-options
  text: factory station / first-boot TOFU / hardware-anchored, with the
  tier→mechanism recommendation). Replaces the RESERVED placeholder; stays in
  `proposed/` awaiting the architect's §4/§6 ratification.
- RFC-v0.17-002…006 and RFC-v0.18-001 moved `proposed/` → `done/` with
  Implemented statuses (folder is the source of truth, RFC 000); RFC index
  updated; C6 amendment note appended to RFC-v0.17-003.



Second milestone of recorded Verus PASS. Promotes the two **tier-3** pilot
proofs to release-required, per the RFC-v0.17-005 staging schedule
(RFC-v0.18-001).

### Promoted

- **`capability`** (rights non-amplification) and **`lease`** (epoch
  revocation) → `release_required = true`. Selection follows the existing
  tier field (tier 3 = release-critical); **`boot-control`** (tier 2) stays
  Experimental / pilot-required.
- Both promoted proofs meet every proof-gate criterion: PASS across two
  milestone tags (v0.17.1, v0.18.0), passing conformance + property tests,
  a proof review record, low maintenance cost, and assumptions written in the
  proof files. The two milestones landing close together is noted honestly in
  RFC-v0.18-001; the demotion path remains the safety valve.

### Changed (the release-required teeth)

- `cargo xtask verus-check`: for a release-required target, **anything other
  than a real Verus PASS now blocks `--release-required` — including
  `CONFORMANCE-ONLY`**. A release-required proof cannot be certified without
  actually running the prover (pin: `TOOLCHAIN.lock`).
- `release-rehearsal`: new **Gate 10** runs `verus-check --release-required`
  and fails the rehearsal if any release-required target is not PROVED. The
  informational all-targets line remains.
- `verus-check` TOML reader now strips inline `#` comments (so commented
  `release_required` values parse correctly).

### Unchanged (Stage A guarantees still hold)

- Verus is still not a build dependency; `cargo build`/`test` never need it.
- Push CI (`ci-verus`) stays `continue-on-error` — non-blocking on merges; it
  records markers. Release-required enforcement is a release-time gate only.
- boot-control and all future new targets start Experimental.



Makes the v0.17.1 machine-check reproducible on every push and sets up the
audit trail the staging policy needs before any `release_required` promotion.
No proof or shipped-code change; still Stage A, all targets non-blocking.

### Added

- **`ci-verus` CI job** (`.github/workflows/ci.yml`) — installs the pinned
  Verus toolchain (`TOOLCHAIN.lock`: verus `release/0.2026.05.24.ecee80a`,
  rustup 1.95.0, bundled z3) and runs `cargo xtask verus-check --all-pilot`,
  recording `VERUS:TARGET:*:PASS` to the step summary and uploading
  `verus-markers.txt`. `continue-on-error: true` keeps Verus strictly
  non-blocking — it can never gate a merge or release (Stage A guarantee).
- **Promotion ledger** in `docs/src/assurance/proofs/proof-gate-policy.md` —
  tracks the two-milestone PASS criterion. v0.17.1 is recorded as the first
  CI PASS; the next tag's PASS clears the criterion, after which a target may
  be promoted by RFC amendment with architect sign-off.



**The three v0.17 pilot proofs are now machine-checked.** The Verus toolchain
installed and ran (release-asset hosts reachable): **19 proof obligations
verified, 0 errors** (capability 8, lease 4, boot-control 7). Fjell stays
Rust-first — Verus is still not a build dependency and all targets remain
`release_required = false` (Stage A).

### Verified

- `cargo xtask verus-check --all-pilot` → `VERUS:TARGET:*:PASS` for all three,
  `"verus":true`.
- `release-rehearsal` Verus line now reads **"3 proved, 0 conformance-only,
  0 fail"** (was "3 conformance-only"). All 8 mechanical gates still PASS;
  566 host tests + 19 conformance + 13 property tests still green.

### Fixed (both surfaced by running the real toolchain)

- **`capability` proof:** `zero_is_subset` and `equal_rights_allowed` needed
  `by(bit_vector)`. They assert universally-quantified bitwise facts
  (`0 & !parent == 0`, `parent & !parent == 0`) that the SMT solver does not
  discharge over all `u64` without the bit-vector solver — invisible to the
  point/property tests, which only evaluate concrete values. Both now verify.
- **`verus-check` xtask:** `run_verus` invoked `verus <file>` without
  `--crate-type=lib`, so proof-only library modules (no `main`) failed with
  `E0601` and were reported as FAIL. Now passes `--crate-type=lib`.

### Pinned

- `verification/verus/TOOLCHAIN.md` + new `TOOLCHAIN.lock`: verus
  `release/0.2026.05.24.ecee80a`, rustup toolchain `1.95.0`, z3 `4.12.5`.



**Selective formal verification.** Lands the foundation for Verus proofs on
small, stable, security-critical logic, per the Verus adoption handoff pack.
Fjell remains Rust-first; proofs are additive and never a build dependency.

### Added

- **`verification/verus/`** — proof modules for the three pilot targets,
  each mapped 1:1 to shipped Rust:
  - `capability/rights_lattice.rs` → `CapRights::is_subset_of`
  - `lease/lease_epoch.rs` → kernel lease table + `fjell_abi::lease`
  - `boot-control/mirror_selection.rs` → `select_bcb_mirror`
- **Conformance tests (the proof↔Rust bridge, run in ordinary `cargo test`):**
  19 cases total — `fjell-cap/tests/verus_conformance.rs` (6),
  `fjell-cap/tests/lease_conformance.rs` (6),
  `fjell-upgrade-format/tests/mirror_conformance.rs` (7). All pass.
- **`fjell_abi::lease`** pure helpers (`lease_usable`, `lease_revoke_epoch`)
  — host-testable mirror of the no_std kernel lease logic.
- **`cargo xtask verus-check`** [`<target>`|`--all-pilot`|`--release-required`]
  — runs Verus if installed; otherwise conformance-only mode (Stage A).
  Emits `VERUS:TARGET:<name>:{PASS|FAIL|CONFORMANCE-ONLY}` + JSON.
- **`verification/verus/{verus-targets.toml,TOOLCHAIN.md,README.md}`**.
- **`docs/src/assurance/proofs/proof-gate-policy.md`** + imported pack
  guides, checklists, templates, appendices.
- **RFCs** `rfcs/proposed/v0.17/`: 002 capability, 003 lease, 004 boot-control,
  005 CI proof gate, 006 adoption umbrella; 001 reserved for trust-anchor
  provisioning.
- Release rehearsal now reports Verus target status as a **non-blocking**
  experimental line.

### Policy

All pilot targets are **Experimental** (release_required=false) at v0.17.0.
Verus is not installed in this environment, so proofs are written and mapped
but not yet machine-checked; conformance tests are the validated bridge today.
Promotion to pilot-required (v0.17.1) and release-required (v0.18.0) follows
the staging policy.

### Status

566 host tests + 19 conformance tests + 13 lemma property tests pass. Real Verus machine-checking is blocked by the sandbox network allowlist (GitHub release-asset hosts denied); proofs are mapped, conformance-tested, property-tested, and manually reviewed (review record committed). All 8 v1.0 mechanical gates still PASS. No regressions.

---



**Validation Closure Sprint.** Executes the architect's v0.16 review:
converts paper claims into validated ones before any v1.0 tag. No new
architecture; claim validation and release closure only.

### Blockers resolved (architect RB-01 … RB-05)

- **RB-01 Ed25519 interop (RFC-v0.16-001):** root-caused the RFC 8032 TV1
  "discrepancy" to a corrupted test-vector seed (byte 15 onward), not a
  crypto defect. Cross-verified against dalek, OpenSSL, and libsodium —
  all three agree. Restored both removed TV1 tests (derive + sign); they
  now pass. Sign path proven byte-identical to OpenSSL/libsodium.
- **RB-02 hardware claim (RFC-v0.16-005):** adopted Option B — v1.0 scoped
  to a supported QEMU `virt` profile; VisionFive 2 is provisional and
  unvalidated on silicon (errata E-004, ACCEPTED).
- **RB-03 fleet partition (RFC-v0.16-002):** added a full-lifecycle
  partition→divergence→reconcile→apply integration drill plus a
  rollback-rejection arm. Markers `DRILL:FLEET-PARTITION-RECONCILE:PASS`,
  `DRILL:FLEET-PARTITION-ROLLBACK-REJECTED:PASS`.
- **RB-04 recovery drill (RFC-v0.16-003):** walked DR1/DR2/DR5 + partition
  + boot triage against real crate APIs; attestation committed.
- **RB-05 errata governance (RFC-v0.16-004):** added
  `Implemented-with-Errata`/`Superseded` statuses and `rfcs/ERRATA.md`
  (E-001 … E-009: 8 CLOSED, 1 ACCEPTED).

### High-priority items

- **H-01 key encryption (RFC-v0.16-006):** signing keys now encrypted at
  rest — `FJK2` format, Argon2id + AES-256-GCM. Plaintext retained only
  behind `--insecure-plaintext` for CI fixtures.
- **H-03 ABI wording:** documented the ABI gate as a drift guard, not a
  semantic ABI proof.
- **H-04 repro digest:** switched repro-check from FNV-1a to SHA-256.
- **H-05 runtime SDK trial (RFC-v0.16-007):** drove `fjell-config-sync`
  through a real update lifecycle + convergence check. Markers
  `DRILL:SDK-CONFIG-SYNC-RUNTIME:PASS`, `DRILL:SDK-CONFIG-SYNC-CONVERGENCE:PASS`.

### Release process

- **RFC-v0.16-008:** `cargo xtask release-rehearsal` runs v1.0 tag gates
  1–8 (incl. errata + drill gates) and prints a PASS/FAIL matrix. All
  mechanical gates PASS. v1.0.0 tag remains owner/architect-gated.

### Status

566 host tests pass (0 fail). Unsafe-audit 0 missing, MMIO-audit 0 missing,
ABI verify PASS, readiness 0 OPEN, errata 0 OPEN. Seven prior RFCs
re-marked `Implemented-with-Errata`. Eight v0.16 RFCs in `done/`.

**Freeze candidate patch.** README, CHANGELOG, and readiness-matrix polish.
v1.0.0 tag pending owner approval.

All v1.0 propositions satisfied (RFC 061 §4):
identity locked, ABI frozen, trust spine production-grade,
first real-world deployment profile, fleet recovery depth,
SDK trial complete, threat model finalised.

### Milestones completed in this release line

| Milestone | Summary |
|-----------|---------|
| v0.10 | ABI snapshot gate, reproducible builds, criterion benchmarks, three-node fleet demo, mdbook docs, v1.0 readiness matrix |
| v0.11 | Ed25519 signature backend (RFC 8032), bundle signing pipeline, keyring rotation + revocation records, replay cache + nonce table |
| v0.12 | StarFive VisionFive 2 board profile, DTB validation at boot, MMIO ordering audit (23 sites, all classified), deployment guide |
| v0.13 | Fleet partition FSM, reconcile manifests, coordinator promotion, bulk re-attestation, disaster recovery patterns, summary consistency checker |
| v0.14 | `fjell-config-sync` reference service, typed catalog struct generation, bundle publishing registry, developer modes (`--trace`, `--measure`, `--gdb`) |
| v0.15 | Threat model v1 (20 in-scope threats), release checklist, security advisory process, operator recovery guide, non-goals lock (20 items) |

### Final state at v1.0.0

- **564 host tests**, 0 failures
- **139 RFCs** in `done/`
- **268 unsafe sites**, 0 missing SAFETY comments
- **23 MMIO sites**, 0 missing annotations
- **401-item ABI snapshot**, verify gate passes
- **v1.0 readiness matrix**: 51 DONE, 3 DEFERRED, 0 OPEN
- **Trust Report**: 6 sections populated
- **Deployment target**: StarFive VisionFive 2 (primary), QEMU `virt` (CI)

### Breaking changes

None relative to v0.9.x — the v0.10 ABI snapshot captures the stable
surface; no STABLE items were removed or renamed during v0.10–v1.0.

---

## Previous releases

See `docs/src/history/` for v0.1.x–v0.9.x release notes.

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
[0.46.0]: releases/0.46.0.md
[0.45.0]: releases/0.45.0.md
[0.44.0]: releases/0.44.0.md
[0.43.0]: releases/0.43.0.md
[0.42.0]: releases/0.42.0.md
[0.41.0]: releases/0.41.0.md
[0.40.0]: releases/0.40.0.md
[0.39.0]: releases/0.39.0.md
[0.38.0]: releases/0.38.0.md
[0.37.0]: releases/0.37.0.md
[0.36.0]: releases/0.36.0.md
[0.35.0]: releases/0.35.0.md
[0.34.0]: releases/0.34.0.md
[0.33.0]: releases/0.33.0.md
[0.32.0]: releases/0.32.0.md
[0.31.0]: releases/0.31.0.md
[0.30.0]: releases/0.30.0.md
[0.29.0]: releases/0.29.0.md
[0.28.0]: releases/0.28.0.md
[0.27.0]: releases/0.27.0.md
[0.26.0]: releases/0.26.0.md
[0.25.0]: releases/0.25.0.md
[0.24.0]: releases/0.24.0.md
[0.23.0]: releases/0.23.0.md
[0.22.0]: releases/0.22.0.md
[0.21.3]: releases/0.21.3.md
