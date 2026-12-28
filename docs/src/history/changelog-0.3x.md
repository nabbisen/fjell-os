# CHANGELOG — 0.3x

**Status:** Historical — the CHANGELOG sections of the 0.3x releases, retired from `CHANGELOG.md` when they left its window (`docs/src/releasing/v0-release-cycle.md`). Kept for the record, newest first, word for word as they were. A version that has a release record links to it; a version with no release record has no link here.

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

[0.39.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.39.0.md
[0.38.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.38.0.md
[0.37.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.37.0.md
[0.36.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.36.0.md
[0.35.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.35.0.md
[0.34.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.34.0.md
[0.33.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.33.0.md
[0.32.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.32.0.md
[0.31.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.31.0.md
[0.30.0]: https://github.com/nabbisen/fjell-os/blob/main/releases/0.30.0.md
