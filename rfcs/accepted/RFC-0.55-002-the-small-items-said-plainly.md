# RFC-0.55-002: The small items said plainly — one function decides what an existing Release means, a node's image can be read without being touched, and a call-never-copy rule becomes a gate

**Status:** Accepted — by the owner, 2026-12-05
**Milestone:** 0.55
**Tracks.** Scope `.git-exclude/handoff/scope-0.55.md`, items 6 and 8. Both were put to the owner with the evidence below and **both were accepted on 2026-12-05**; neither is a recommendation this RFC is still asking for. Item 7 (the ADR) is **not** in this RFC — see *Not in this RFC*.
**Errata:** closes **E-152** if item A's requirements are met. Nothing else.
**Touches (proposed):** A — `crates/fjell-tools/src/release_preflight.rs`; `docs/src/releasing/v1-limitations.md` (row 36). B — a new read-only command in `crates/fjell-tools`; `crates/formats/fjell-upgrade-format/src/lib.rs` (a read-only source shape, if `decode`'s landing did not already give one); one documentation page.
**Not in this RFC:** the ADR recording that in-image authority to destroy a store is deliberately absent — *written 2026-12-05 as [ADR-0.55-001](../../docs/src/adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md), standalone, as this line said it would be. Its id continues the milestone numbering every RFC uses; the previous scheme stopped at `ADR-v0.7-004` and no ADR had been added since 2026-06-06 (`45f4157`), so the form was a choice and is recorded as one.* Also not here: any authority to format a store (RFC-0.55-001 D8), any change to `release.yml`'s triggers, and any back-fill of a released record.

---

# A. One function decides what an existing Release means

## What is true now

Measured in `crates/fjell-tools/src/release_preflight.rs` at `73e3b1f`, and recorded in **E-152**'s body as a dated event on 2026-12-05.

| Fact | Measured |
|---|---|
| `release_exists` is **tag-scoped** | it is `gh release view <tag> --json tagName` (`:338-343`, the argument list at `:341`). `Exists::Yes` can only mean *a Release for **this** tag exists*, and a tag names one commit |
| **So E-152's own filed remedy asks for a state that cannot arise** | that remedy says *"a Release for this tag at a **different** commit keeps today's refusal"*. There is no other commit for this tag to be at. Deciding *by commit* is machinery for a distinction the fact does not carry |
| The safety is **not** in the exit status | the `--resolve` escape at `:489` returns `ExitCode::SUCCESS` **and** `write_output("ready", "false")`. `Outcome::Refused` writes **the same** `ready=false` and differs only in the exit code. `publish` trusts `ready` |
| The outcome class **already exists** | `Outcome::Deferred` is *nothing refuses, publish nothing now, exit 0* — not ready and not a failure |
| **The defect is one decision in two places** | `judge`'s doc comment reads *"The one place readiness is decided"* (`:156`) and **it is false**: the `--resolve` branch at `:489` returns before `judge` is ever called. That is exactly why the two paths disagree |
| One `Exists` value **must keep** refusing | `Exists::Unknown(e)` → *"6: could not tell whether a Release exists ({e}); refusing rather than risking a duplicate"* (`:129`), and `5: withdrawn` sits two lines above it at `:125`. Not knowing is not the same as knowing it is done |
| There is a precedent for retiring a precondition number | `// 5: withdrawn (see the module comment). The numbers on either side are kept.` Numbers are **retired, not reassigned** — the rule that governs syscall 120 and the retired `0x307`–`0x309` opcodes |

## The decisions

**A-D1 — `judge` gains a fourth outcome and the `--resolve` bypass is deleted. DECIDED BY THE OWNER, 2026-12-05.** Both triggers reach the decision *through `judge`*, which is then the one place readiness is decided for the first time since that comment was written. **Adding a second `if` to the tag path is refused**: it would make the decision three places, and one computation with two callers is E-146's family — the register's longest.

**A-D2 — No commit discriminator.** E-152's filed remedy is **superseded** on the measured ground that `release_exists` is tag-scoped. The entry's body records this as a dated event rather than being rewritten.

**A-D3 — Both triggers stay.** 0.54.0 exercised the tag-push order and 0.53.0 the `workflow_run` order; each covers an order the other does not. Removing one to remove the race would remove a path that works. `release.yml` is untouched.

**A-D4 — `ready` stays the gate, and the exit code never becomes the safety property.** The new outcome writes `ready=false`. If a future change makes a publish depend on an exit status, this erratum's lesson is lost.

**A-D5 — `Exists::Unknown` keeps refusing.** Only `Exists::Yes` moves. A tool that cannot tell whether a Release exists must not report *nothing to do*.

**A-D6 — Precondition 6 is retired, not reassigned**, if it ceases to produce a refusal for `Exists::Yes`. Its number is kept dead beside 5's.

## Requirements

**A-R1.** `judge` returns a distinct outcome for *a Release for this tag already exists*. The pre-`judge` branch at `:489` is **deleted**. Both `--resolve <sha>` and `<tag>` reach it through `judge`.

**A-R2.** That outcome writes `ready=false`, exits `0`, and prints a line that **cannot be read as "published now"** — it says the Release already exists and that this run published nothing.

**A-R3.** The existing precondition-mutation test for `6` (`:607`, `|f| f.release_exists = Exists::Yes`) now expects the new outcome, and a test asserts the **two argument shapes agree**: with `release_exists = Yes`, `--resolve`'s facts and a tag's facts yield the same outcome from `judge`.

**A-R4.** `Exists::Unknown` still yields `Refused` with its present text, and a test pins that the two `Exists` values do **not** share an outcome (A-D5).

**A-R5.** `Outcome::Refused` still exits non-zero. A refusal and a nothing-to-do are distinguishable by exit code in the direction that matters.

**A-R6.** `v1-limitations.md` **row 36** is retired of its claim, with the measured facts above, and **E-152 closes**. The row is not deleted — it records what was true.

## Negative cases — each a named RED

1. **Make the new outcome write `ready=true`** → a named RED. This is the mutation that matters most: `ready` is the whole safety property.
2. **Restore the `--resolve` pre-`judge` branch** → a named RED, proving both paths now come through `judge` rather than appearing to.
3. **Give `Exists::Unknown` the new outcome** → a named RED (A-D5). Not knowing must not read as done.
4. **Make `Outcome::Refused` exit `0`** → a named RED.
5. **Re-add a commit comparison** → no test is owed; there is nothing to compare. If one is written anyway, it is a finding to escalate, not a requirement to meet.

---

# B. A node's image can be read without being touched

## What is true now

| Fact | Measured |
|---|---|
| **The read already exists, inside a test fixture** | `staged_disk::prove` (`crates/fjell-tools/src/staged_disk.rs:143`) opens the image file, calls `recover(&mut img)`, calls `found.report(&mut report)` — **the same report the boot prints, from the same crate** — and prints the verdict plus a SHA-256 per staged sector |
| It is not reachable, and it is not general | `prove` is a private `fn`; it takes a `Case` and compares against that case's declared verdict; and it only ever runs on an image the harness **just wrote itself** |
| The boot's report has one producer | `Recovery::report`, in `fjell_store_format::recovery`. There is no second rendering of a store's state anywhere |
| The boot-control half does not exist yet | `BootControlBlock` has no `decode`; **RFC-0.55-001 stage 1 writes it and stage 5 builds the host-side proof over it.** Before that, a host-side inspector can report on **one** of the two structures the boot reads |

## The decisions

**B-D1 — One command over both on-disk structures, sequenced after RFC-0.55-001 stage 5. DECIDED BY THE OWNER, 2026-12-05.** Not a store tool and a boot-control tool. **The reason is not convenience:** a node that will not boot is explained by *which slot was tried and how many tries remain* at least as often as by the store's verdict, and an instrument that reports half of what the boot reads teaches an operator to draw conclusions from half the evidence. A tool that then grows its second half is how a tool stops having one purpose. **The right time to expose an instrument is when its report is complete.**

**B-D2 — Read-only by construction, not by discipline.** The command is written against the read-only source type the policy already requires (`SectorSource`, which has one method and no write of any kind — RFC-0.54-001 D3), and the boot-control side is given the same shape. **A write is then a compile error rather than a rule in a comment**, which is the form this project already chose for `FormatPermit` and for `ReadOnly`. It shares no code path with `staged_disk`'s writer.

**B-D3 — It prints the boot's own report, from the same crate.** No second rendering. When the boot's text changes the tool's changes with it, because there is one producer. A tool with its own words for the same state is two accounts of one fact, which is how `M6: boot confirmation simulated` was removed at 0.33.

**B-D4 — The name says *read*.** `disk explain` is the architect's proposal. **Refused:** any name containing `fix`, `repair`, `recover`, `check`, `format` or `init`. `recover` is the worst available name, precisely because it is the policy's name and the policy recovers nothing — it reports.

**B-D5 — It makes no judgement the boot does not, and prints no advice.** It reports a verdict, a selection and what it read, and stops. It must not say *this store should be reformatted*: an operator acting on a tool's recommendation to destroy a store is the path RFC-0.55-001 D8 refuses to build, and a tool that recommends it has built the human half of it.

**B-D6 — It confers no authority and is not a documented recovery step**, because the project documents no supported recovery procedure that destroys a store, by D8. It is a forensic instrument: it tells you what is there.

## Requirements

**B-R1.** One command, taking a path to a node image, opening it **read-only**.

**B-R2.** It reports, for the **store**: the recovery verdict and the policy's own report text. For the **boot-control block**: each mirror's decode outcome and the selection — **naming which mirror**, not *a mirror* (RFC-0.55-001 R8's rule, on the host side).

**B-R3.** The rendering is the function the boot uses. A test holds the command's output and the boot's report **equal** for one staged image.

**B-R4.** The command's reachable code has **no writer**: it is parameterised over the read-only source type, so a write does not compile (B-D2). Not a check that greps for one.

**B-R5.** It works on an image **it did not create** — including one with garbage in both structures, and one with a `version` this reader does not implement — and **reports** rather than fails.

**B-R6.** It prints no recommendation and no imperative.

**B-R7.** `xtask-help` lists it, and one documentation page says what it is **and what it is not** — read-only, no authority, not a repair step.

## Negative cases — each a named RED

1. **Both superblock mirrors damaged over a log that holds a record** → reports `Unrecoverable` and exits **0**. *Reporting is not failing*, and a tool that exits non-zero on a damaged disk cannot be used on a damaged disk.
2. **A truncated file, a missing file, a file of the wrong size** → a named refusal, not a panic and not a verdict.
3. **One boot-control mirror damaged** → names the mirror it selected. A line reading only *a mirror was selected* fails B-R2.
4. **Make the command render its own text instead of calling the policy's report** → a named RED (B-R3).
5. **A superblock with this project's magic and a version this reader does not implement** → reported as such, never as blank. RFC-0.54-001 Amendment 2's rule, which the host side inherits rather than re-derives.

---

## Reproduce

```sh
# A: release_exists is tag-scoped
sed -n '337,343p' crates/fjell-tools/src/release_preflight.rs

# A: the bypass that returns before judge, with ready=false and SUCCESS
sed -n '486,494p' crates/fjell-tools/src/release_preflight.rs

# A: the same ready=false on a refusal -- the exit code is the only difference
sed -n '522,529p' crates/fjell-tools/src/release_preflight.rs

# A: judge's claim about itself
sed -n '156,158p' crates/fjell-tools/src/release_preflight.rs

# A: the Exists value that must keep refusing, and the retired number beside it
sed -n '125,131p' crates/fjell-tools/src/release_preflight.rs

# B: the read that already exists, private, and only on images the harness wrote
sed -n '143,152p' crates/fjell-tools/src/staged_disk.rs

# B: the one producer of a store's report
/usr/bin/grep -rn 'fn report' crates/formats/fjell-store-format/src/recovery.rs
```

# C. The rule that `select_bcb_mirror` is called and never re-implemented becomes a gate

*Added 2026-12-05, at RFC-0.55-001's round-1 review (its Amendment 1, A1-10). Dated, because this item did
not exist when the owner accepted this RFC's A and B.*

## What is true now

`BCB-CALLSITE-001` is the only instrument behind RFC 023's rule that the proved mirror selection is called
rather than copied, and one of the five checks Gate 11 reports as *callsite conformance*. Until `ec90341`
it scanned three directories that do not exist and silently skipped them (**E-159**), so it read no
service at all. It is now correct and fails closed. **What remains is that a match is a WARN.**

RFC-0.55-001's mutation 2b measured the consequence: a **faithful** duplicate of the selection — separate
code, identical behaviour — leaves every host test green and raises only the WARN. That is not a test gap.
Two implementations that agree today are indistinguishable by behaviour, and diverge only when
`select_bcb_mirror` changes, which is precisely the event the rule exists to survive. So the rule rests on
a person reading output.

## The decisions

**C-D1. A match becomes a `[FAIL]`, not a WARN.** The rule is either enforced or it is advice.

**C-D2. The legitimate references are an allowlist owned by the guard**, in the same file and the same
shape as `ALLOWED_RAW_SYSCALL_SITES` for `SYSCALL-CALLSITE-001`: a `(file, enclosing function)` pair,
checked in, with a reason beside each. The kernel's references to `BootControlBlock`'s fields are what the
WARN was protecting; an allowlist names them once instead of excusing every match forever.

**C-D3. An allowlist entry naming a site that no longer matches is itself a failure.** Otherwise the list
becomes a record of sites that used to exist, and the guard's population drifts the way E-159's roots did.

**C-D4. No new scan roots and no new pattern.** Both were settled by `ec90341`, which is proved by
mutation. This item changes the verdict and nothing else.

## Requirements

**C-R1.** A file under the scan roots matching `bcb_pattern_present`, and not on the allowlist, makes
`callsite-audit` exit non-zero, with the path and the enclosing function named.

**C-R2.** The allowlist's entries each carry a reason, and `cmd_callsite_audit`'s own doc comment says the
verdict is a FAIL and where the exceptions are.

**C-R3.** An allowlist entry whose site does not match is a failure naming that entry (C-D3).

**C-R4.** The existing legitimate references are allowlisted — **as measured, not as assumed**: run the
check with the verdict flipped to FAIL and allowlist what it actually names. **One is already known**, and
is the reason this item's schedule changed: `(crates/services/fjell-bootctl/src/lib.rs, take)`, where the
file's only `.generation` sits inside the `writeln!` that reports what `bootctl` decided with, and the file
holds no generation comparison at all. Its reason goes in the list beside it.

**C-R5.** `callsite-audit` prints no WARN that is expected in a passing run — the condition this item
exists to remove. After C, a match is either allowlisted with a reason or a failure.

## Negative cases — each a named RED

1. A faithful duplicate of the selection in a service: **FAIL**, where today it is a WARN and every test
   is green. This is mutation 2b, re-run against the new verdict.
2. An allowlist entry for a file that no longer matches: **FAIL** by C-R3.
3. A duplicate in a file that *is* allowlisted but in a different function: **FAIL** — the pair is
   `(file, function)`, not the file.
4. The allowlist emptied: the kernel's real references **FAIL**, which is the control proving C-R4
   allowlisted something real rather than a list nobody needed.

## Order

**A may land at any time** — it is host-only, touches no prebuilt and no boot, and depends on nothing in RFC-0.55-001.

**C is recommended to the owner as required before the 0.55 cut** (RFC-0.55-001 A2-5), a change from *any time* when this item was added. `BCB-CALLSITE-001` now WARNs on `fjell-bootctl/src/lib.rs` on every run, correctly by its pattern and wrongly by its rule, while `callsite-audit` exits PASS and Gate 11 reports green: **a gate that prints an expected warning teaches a reader to ignore the real one**, and that is worse than no check. It remains host-only, touches no prebuilt and no boot, depends only on `ec90341`, and is the smallest of the three. The decision is the owner's.

**B lands after RFC-0.55-001 stage 5**, which is what makes its report complete (B-D1). Attempting it earlier yields a store-only instrument, which is the thing B-D1 refuses.

**This RFC discharges RFC-0.55-001's R13.** That requirement said E-152's row is settled *with whichever disposition the owner rules*; the ruling is A-D1 and A-D2, and the work is item A here. **0.55-001's implementer no longer holds R13** and is not choosing anything.
