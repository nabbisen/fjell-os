# RFC-0.57-002: Every page that says how a mechanism behaves is read against the mechanism

**Status:** Accepted — accepted 2026-12-22
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-22, in the 0.56 line, before the 0.56.0 cut
**Author:** architect

**Errata:** this RFC resolves no register entry and is expected to **file** several. Its structural
ancestor is **E-050** (pages in no book), which RFC-0.32-003 tracks and answered with the four
`book_structure` subchecks; what this RFC reaches is the half those remedies could not.

**Occasion.** The owner asked, on 2026-12-16: *"Audit the whole documentation. Are they modular and
organized? Does it reflect the latest situation? Are they kept without any stale, old, or wrong
statements?"* — and, on method, ruled for reading the claim-bearing pages first rather than one flat pass
or a widening of the cut's by-hand list.

## What is true now, measured

Measured at `12cc7a0` on 2026-12-22.

1. **The structural half of the question is already answered, by instruments, and it is green.**
   `book_structure` holds four subchecks — `summary-completeness`, `prose-in-the-book`, `no-stub-pages`,
   `unique-doc-directory-names`. At the tip: `docs/src` holds **177** `.md` files (176 pages plus
   `SUMMARY.md`), `SUMMARY.md` lists **176**, and **0** `.md` files live under `docs/` outside `src/`.
   *"Modular and organized"* is not an open question; it is a gated one.
2. **The content half has no instrument, and the project has written down why it cannot have a general
   one.** `doc_counts`' scope note: *"A general 'verify every asserted number' check is not buildable —
   most numbers in this project's documentation are measurements, illustrative examples, or historical
   figures with no single mechanically-derivable source of truth"*, and a tree-wide sweep is *"'verify
   every number in every document' wearing a different name"*. `version-currency` records the sibling
   finding for version strings.
3. **At the cut, this is discharged by hand over exactly two documents.** Exit criterion 8 (*"Docs match
   reality"*) names `docs/src/releasing/v1-limitations.md` and
   `docs/src/compliance/standards-mapping.md`, *"plus any newly-promoted evidence log"*, and says why:
   `standards-mapping`'s subcheck *"does not confirm the cited artifact still supports the row's claim …
   A path that resolves is not the same thing as a row that is still true."* Two documents of 177.
4. **The corpus is 23,365 lines over 177 pages**, with 434 further `.md` files under `rfcs/` that are
   historical by design and are not this RFC's subject.
5. **The project's own documentation audit is itself stale, and is the proof of the gap.**
   `docs/src/assurance/documentation-structure-audit.md` is dated **2026-09-16** and last touched at
   `02a0177`. Its corpus table reads **135** files under `docs/src`, **59** listed in `SUMMARY.md`, and
   **75 pages published nowhere**. The tree reads **177 / 176 / 0**. A page asserting the shape of the
   documentation has been wrong about it for three months and twenty-three releases, inside the directory
   it audits, and four green subchecks sit beside it saying nothing — because none of them reads what a
   page *says*.

6. **Nothing in the corpus records when a page was last read against the tree.** Of the 177 pages,
   **exactly one** carries an as-of, reviewed or verified marker of any kind
   (`docs/src/security/advisory-process.md`). The two documents exit criterion 8 re-reads by hand are the
   sharpest case: `standards-mapping.md` carries `**Re-verified at:** every release cut, per the v0 release
   cycle (R5)` — a claim about a *practice*, with no instance recorded against it anywhere, so a cut that
   skipped the reading would leave the tree saying exactly what a cut that did it says; and
   `v1-limitations.md` carries no marker at all. **This is RFC-0.56-004's subject** — *a procedure document
   does not get to assert what happened* — sitting in the two documents the cut's doc-truth criterion is
   built on.

## Why this fails the project's design bar

Item 5 is the whole argument. The project built four instruments to answer *"is the documentation
organised"*, and they work; the document that answers *"is the documentation true"* is the one that went
wrong, undetected, in the very directory it describes. A reader who opens the audit to learn the corpus's
shape is told 135/59/75 by a page that is itself a counter-example to its own method.

This is the defect family the 0.56 line closed three times over in checkers and procedure documents — a
statement that reads as a record and is not — reaching the one surface where the project talks to people
who cannot check it: its own documentation. *"APIs and UI/UX for users not to be confused or
misunderstand are also very important."* A page is UI.

## The decisions

**D1 — the population is derived; the classification is a recorded judgement.** The pages to consider are
every `.md` under `docs/src` — read from the tree, never a typed list, and the same population
`summary-completeness` already walks. Each page gets a **written verdict**: *claim-bearing* (it asserts how
a mechanism behaves, or states a figure about the tree) or *not* (narrative, history, or an index), **with
its reason**. No page is passed over silently. Completeness is therefore checkable — 177 pages, 177
verdicts — even though no instrument can make the per-page judgement. **This is the bound, and the pass
states it**: the judgement of *which* pages bear claims is a reader's, and a wrong verdict leaves a page
unread. **The error is one-sided, so the review is too**: a page wrongly called claim-bearing costs reading
time and nothing else, while a page wrongly excluded is dropped silently and looks identical to one that
was read. The architect therefore reviews the **exclusions**, not the inclusions.

**D2 — a finding is corrected where the tree determines the correction, and filed where it does not.** The
owner's standing instruction is to fix defects found in passing rather than flag them, and it holds here:
where the true statement is determinable from the tree — a stale figure, a renamed path, a removed flag —
the page is corrected in the pass. Where the correction needs a decision, touches code, or would change
what a released record says, an erratum is filed **and says why it was not fixed**. Register statuses stay
the owner's, as with the Pages defect.

**D3 — reading order follows citation, not the filesystem.** A page cited by others is read before its
citers, so a correction is made once rather than chased through its copies — the shape of the retraction
sweep this project has needed twice (a correction *"in four documents"* that had missed a fifth, published
two days).

**D4 — the audit document is re-measured or superseded as the pass's first act**, not its last. It is
currently the most-wrong page in the corpus about the corpus, and every later verdict is easier to trust
once the page describing the shape agrees with the shape.

**D5 — a page that bears a claim records the milestone it was last read against, and a subcheck holds the
field's presence.** Every page verdicted claim-bearing carries `**Read against the tree at:** <milestone>`,
and a new subcheck fails when such a page carries none. The population is the sweep's own verdict list, so
the check derives it and types nothing; it **fails closed** on a page it cannot parse.

**It judges no truth, and cannot.** A stamp can be present and the page beneath it wrong — item 2 says why
no instrument will ever close that. What the stamp closes is the *unknown*: the difference between
*"nobody can tell when this was last true"* and *"this was read at 0.57.0."* Item 5's audit page would
have carried `2026-09-16` against a 0.55 tree, in public, on the page itself, for the three months it was
wrong — and item 6 is the same absence measured across the whole corpus.

**A dated pass with no stamp was considered and rejected**, because it is precisely the shape that produced
item 5: RFC-0.32-003 turned E-050's *structural* findings into four subchecks that still hold today, and
left the audit page describing them with no marker of its own, and that page is what rotted. Repeating the
half that worked without the half that failed is not a remedy, and it is the kind of first-cost-driven
choice this project does not make.

**D6 — the sweep is not a standing guarantee of truth, and criterion 8 is not widened.** The pass itself is
dated work by a reader. Its record states its date, population, verdicts and bound, and says plainly that a
page can go stale the day after — now with a stamp that makes *how far* after visible. Exit criterion 8 is
**not** widened: the owner ruled for the claim-bearing pass over widening the by-hand list, and a criterion
naming 177 pages would be one no cutter could honestly discharge — the exact shape this project withdrew
when it stopped reciting *"three of twelve"*. The stamps give the cut a **derived list** of pages older
than the current milestone instead of a hand-kept list of two.

## What this does not do, so a green is not over-read

- It builds one instrument, and that instrument reads a date, never a claim. A completed sweep is still a
  measurement of one day; what D5 adds is that the day is written down where a reader sees it.
- It does not read `rfcs/` (434 files), which are historical by design, nor `CHANGELOG.md` or
  `releases/`, which are records of their moment.
- It does not re-litigate narrative or history pages; those are read for their **pointers** only, per the
  owner's ruling.
- It cannot be re-run cheaply, and nothing in it promises a second pass.
- It does not answer whether the documentation is *well written*, only whether it is *true*.

## Acceptance criteria

1. Every `.md` under `docs/src` carries a written verdict with its reason, the population read from the
   tree; the verdict count equals the file count, and that equality is shown by command, not asserted.
2. Every page verdicted claim-bearing has been read against the mechanism it names, with either a finding
   or an explicit *no finding* recorded against it.
3. Corrections made in the pass where the tree determines them (D2), each shown as a diff against the
   statement it replaces; errata filed where it does not, each naming why it was not fixed.
4. `docs/src/assurance/documentation-structure-audit.md` agrees with the tree, or is superseded by a page
   that does, with its stale figures removed rather than annotated.
5. The pass's record states its date, population, per-page verdicts, and the D1 bound — that a wrong
   verdict leaves a page unread — in the record itself, not only in this RFC; and the exclusions carry the
   architect's review, per D1.
6. Every claim-bearing page carries `**Read against the tree at:** <milestone>`, and **removing the field
   from one page makes the subcheck RED by name**; a page it cannot parse is RED, not a skip. The
   subcheck's population is the verdict list, derived, with no page named in its source.
7. `standards-mapping.md`'s `**Re-verified at:** every release cut` either becomes a record of the cut it
   was last read at or is removed as a claim the tree cannot support (item 6, RFC-0.56-004's class).
8. `consistency-check --all` passes; `cargo fmt --all --check` clean. This RFC adds one subcheck; with
   RFC-0.57-001's it is 37 → 39 if both ship in 0.57, and whichever lands second moves the documents
   asserting the count.

## Amendment 1 — 2026-12-28, by the architect

While checking the forward plan of RFC-0.57-001 against the code, I found two published claims that nothing in the tree supports: that a
node can be updated (**E-178**), and that an operator can recover a fleet with commands that do not exist (**E-179**). Both are
this RFC's subject, so **it resolves both**, and the header's *"resolves no register entry"* no longer holds.

**A1 — they are read first**, before D3's order. A wrong page about a mechanism misleads a reader; a wrong recovery guide misleads an
operator during an incident.

**A2 — a second subcheck: a command a page shows is a command that exists.** Every `cargo xtask <command>` in `docs/src` and in the two
READMEs is compared with the commands the tool dispatches, and the subcommand too where the tool lists them. `docs/src/history/` is not
read. D6 says that no instrument can read whether a page is true, and that stands. This is the one part of E-179 that needs no judgement,
and it would have caught it. It does not check that the command does what the page says, and its PASS line says so.

**Acceptance criteria added:**

9. E-178 and E-179 are closed: no page outside `docs/src/history/` says that a node can be updated, or shows a command that does not exist.
10. One command renamed in a page makes the second subcheck RED, naming the page, the line and the command. A list of commands it cannot
    read from the source is RED, not a pass.

## Amendment 2 — 2026-12-28, by the architect, at the round 1 review

**The workaround D1 kept.** D1 lets a page be set aside as *not claim-bearing* with a reason, and the reason is written in a list. A reader of the
page never sees that list. Round 1 set aside twenty pages outside `history/` and `adr/superseded/` because they record a past moment, and nineteen of
them do not say so. `releasing/v1.0-release-notes.md` was among the pages set aside, as *"a record of that release"*. It says that
Fjell OS v1.0.0 **is** the first supported release. There has been no such release.

**A1 — three verdicts, not two:** `claim-bearing`, `record`, and `index or template`.

**A2 — a record says on its own page that it is one**, in a `**Status:**` line near the top, under the rule `historical-status-lines` already applies to
two directories. The verdict list decides which other pages it applies to, and `page-stamps` holds it. A page is therefore either read against the tree, or tells
its reader that it was not, or states nothing.

**A3 — a stamp cannot name a milestone that is not due.** One form, `MAJOR.MINOR`, and not later than the milestone that follows the newest release. A mistyped
later one would never be counted as old.

**Acceptance criteria added:**

11. Every page verdicted `record` carries the status line. Removing it from one makes `page-stamps` RED, naming the page.
12. A stamp with a patch number, or one later than the milestone after the newest release, is RED, each with its own message.

## Amendment 3 — 2026-12-30, by the architect, at the review of round 2b, second part

**What reading left open.** Four of the cookbook's seven recipes could not compile, and one manifest was refused by the tool that the page names. All had been published as *verified*.
They are corrected, and nothing stops the next one: an example typed into a page is checked by nobody. The same review found that `cargo check` and `cargo build`, the first
commands of a development page, failed in a clean clone (**E-189**, corrected here).

**A1 — an example in `sdk/` is a file that the build compiles.** The page includes the file and holds no copy. The service of the guide is compiled for RISC-V, the recipes for the
host, and the manifests are linted.

**A2 — the SDK offers what its own guide uses.** `fjell-sdk` calls itself the surface for service authors and lacks the receive, the reply and the console line that every service needs.
It re-exports them as *Provisional*, and the examples are written against `fjell-sdk` alone.

**Acceptance criteria added:**

13. A Rust or manifest block in `docs/src/sdk/` that is not an include is RED, naming the page and the line. An included file that does not compile, or a manifest that the lint
    refuses, turns a tier RED.
14. The guide's service compiles for RISC-V with `fjell-sdk` as its only Fjell dependency.

**Added at the review, 2026-12-30:** the snapshot gate does not see a re-export, so nothing held the SDK's surface (**E-190**).

15. Removing or renaming a re-export of `fjell-sdk` makes `abi-snapshot --verify` RED, naming the module and the item.

**Added at the review of `architecture/`, 2026-12-30:** two defects found by reading. A keyring snapshot could not be applied after an eviction (**E-192**, corrected).
`verifyd` refuses every signature, so two of the `upgrade` tier's markers prove less than they say (**E-191**, closed by Amendment 4).

## Amendment 4 — 2026-12-30, by the architect, on the project owner's decision

**`verifyd` stops offering a verification it cannot perform.** The `VERIFY` request and the two markers that rest on it are removed. Repairing the request now would mean building a protocol for a
caller that does not exist, on a development stand-in that step 3 of the forward plan replaces. The next one is built with its caller, with real cryptography, and with a genuine signature that is accepted.

**Acceptance criterion added:**

16. No service offers `VERIFY`, and no tier or page claims that a signature is refused on a node. What only that request used is gone with it: its tags, its two markers, and `neg-test`'s capability to
    `verifyd`. What `verifyd` prints and what the pages say agree that it verifies nothing.

**Added at the review of `security/` and `releasing/`, 2026-12-30:** the signed attestation record asserts a boot slot and a boot id that nobody read (**E-193**, closed by Amendment 5).

## Amendment 5 — 2026-12-30, by the architect, on the project owner's decision

**The signed attestation record stops asserting what nobody read.** The owner decided that 0.57 corrects the record: the boot slot and the boot id are marked *not available*.

Before ordering it I asked the same question of **every** field, because two earlier corrections (E-094, E-101) each worked from a list and each missed some. Five more groups are signed as facts and read by nobody:
the creation tick, the keyring snapshot digest, the rollback floor with its channel, the freshness status (written `0`, which means *valid*), and the nonce (called locally generated, and all zeros). The health target
names a check that nobody made. They are corrected in the same version step, so the format changes once.

**A claim that is not known is held as absent, not as a literal beside a flag.** The bytes keep the pattern the format already has: an availability byte, and a zero.

**Acceptance criteria added:**

17. Every field of the signed record is either read, fixed by construction, or written as zero behind an availability byte that is `0`. `SCHEMA_VERSION` is 5, and removing the new bytes recovers the version 4 golden digest.
18. A test holds a classification of every field the encoder writes. A field that is not in it is RED, by name.
19. No path of `attestd` signs a record of literals. The version 1 path and what only it used are gone.

*Criterion 17, clarified at the review:* `provenance.result` is written as `3`, the format's own code for *absent*, behind `provenance.present = 0`. That predates this amendment and stays.

## Amendment 6 — 2026-12-30, by the architect, at the review of the remaining pages

**A1 — an ADR says at its top what of it is built.** The dev team read the 31 accepted ADRs. Most describe, in the present tense, things that were never built. Two ways to finish were offered: a dated note on each, or
the verdict *record* with a *Historical* status line. **The note.** These decisions are in force, and *Historical* would say that they are not. The note stands under the header and above the Context, because a correction at the end
of a page is read after the mistake it corrects.

**A2 — three defects found by the reading are corrected in this line** (**E-194**, **E-195**, **E-196**). In each, a thing that people rely on to tell them the truth does not: a policy whose tests read a copy, a check that
compares nothing, and commands that run when asked for help.

**Acceptance criteria added:**

20. The broker's policy table and its evaluator exist once, in a library that the service and the host tests both use. Services are named by `ImageId` and rights by `CapRights`, with no copied number. `policy_eval.rs` is gone. A
    test fails, naming the rule, for an `Allow` that a `Deny` always defeats, except the one that `neg-test` exists to show.
21. `bench --check` fails if it compared nothing, if a measured metric has no baseline, or if a baseline metric was not measured. It refuses a baseline recorded on another machine. One piece of code defines the form of the file, and a
    test writes a baseline, reads it back, and sees a planted regression fail.
22. Every `cargo xtask` command refuses an argument it does not know with exit 2, before it does any work, and answers `--help` with its usage and exit 0. The test takes the list of commands from the dispatch, so that a new command is included.
23. Every accepted ADR carries the *As built* note and the stamp. The text of the decision is not edited.

## Amendment 7 — 2026-12-30, by the architect, at the review of Amendment 6

**What a service prints is a statement about the node.** Writing the ADR notes showed that `syncd` reports, on every boot, four results that it does not compute (**E-197**). RFC-0.57-007 corrected this fault in `init`, `upgraded` and the
display, and worked from a list. This asks the question of every service.

**Acceptance criterion added:**

24. Every line that a service can print has been read against the code that prints it. A line that states a result follows from a check, made on that boot, that could have failed. A line for something that does not exist is gone. The record names every service.

**Added 2026-12-31, with ADR-0.57-002 (the owner's decision on development crypto).**

25. Every console and display line about signing, verifying or attesting that rests on the development key says that it is a development key, and none can be read as proof that the node is authentic.

## Amendment 8 — 2026-12-31, by the architect, at the review of Amendment 7

**A test marker is also a statement, and the project believes it more than any other.** The kernel prints `TEST:M8:PASS` before M8 begins, so the main smoke test passes without the services it is about (**E-198**). Three more tiers pass when a
service that does nothing exits. `init` prints four results that nothing checks.

**Acceptance criteria added:**

26. The kernel prints no `TEST:…:PASS`. `TEST:M7:PASS` and `TEST:M8:PASS` each have one source, `init`, at the point they name. The `m8` tier also requires what M8 is about: the measurement chain read back, and the attestation record checked. It fails when `init` is
    stopped before the evidence services, and when `attestd` makes no record.
27. The milestones `v0.4-net`, `v0.5-platform` and `v0.7-sync` are gone from the kernel, the tool, `test-all`, CI and the recorded artefacts. What each boot still shows is held by a tier that says it.
28. No line of `init` states a result that nothing checked. No line says that an upgrade foundation exists.
29. `qemu-negative` cannot judge a kernel that is older than the tree without saying so.

## Amendment 9 — 2026-12-31, by the architect, at the audit of the documentation

**A page that says what must be true is not compared with the code. The code is compared with it.** The owner asked for an audit of the documentation, and to consider that the implementation may be the wrong side. It was, in one
way that this RFC made possible. D1 and Amendment 2 have three verdicts. A page of requirements could only be *claim-bearing*, and D2 corrects such a page to match the tree. So a requirement and a design principle were rewritten to say
what the code does (**E-199**). Nothing was wrong with the reading. The instruction was wrong.

**A1 — a fourth verdict, `normative`.** Such a page says at its top `**Status:** Normative` and who can change it. It carries the stamp only if it also has a column that says what holds today. D2 does not apply to it: where it and the code
differ, the code is wrong or the statement is, and a decision says which.

**A2 — what was lost comes back.** The founding requirements are restored word for word. All 372 rules of the internal designs of 0.1.0 have a home in the book again. Until now it held 44 of them.

**A3 — one page for one subject.** System calls were described on two pages, interface stability on two, unsafe code on three, proofs on seventeen. Two pages about one thing disagree sooner or later, and the reader cannot know which one is right.

**A4 — a link is checked where the reader follows it.** `doc-links` asked whether a file exists, and the published site turns a link to a `README.md` into an address that does not (**E-208**).

**Acceptance criteria added:**

30. `page-stamps` knows the verdict `normative`. It fails for such a page without its status line, and for a page of another kind that carries one.
31. Every requirement of the founding definition is in `requirements-definition.md` in its own words, and has one row in `requirements-status.md` that says whether it is met. Every rule of the internal designs has one row in
    `docs/src/design-rules/` that says whether it holds, and by what.
32. System calls, interface stability, unsafe code, proofs and tests in the emulator each have one page. Every address that this removes from the book is redirected.
33. `doc-links` refuses a link from a page of the book to a `README.md` or to `SUMMARY.md`, and a test shows it.

*What this does not hold:* that a rule keeps its home, that its test still exists, and that nobody rewords a requirement again. RFC-0.57-011 proposes a check for that.

## Amendment 10 — 2026-12-31, by the architect, at the second part of the audit of the documentation

**The first part asked whether each page is true. This one asked what is missing:** what the project once required, designed or decided, and no page says any more. The measure was the concept and the goals of the project (the requirements, sections 1 to 4, and
RFC 061), and not the code.

**A1 — a design that was not built has a place.** RFCs v0.3 to v0.15 describe whole functions of which only a format was made, and they were marked *Implemented* (**E-205**). They are marked anew, and one page names each missing part, what exists of it, who asks for it today, and which RFC holds
it with its threats. Nothing on that page is cancelled, and nothing is promised.

**A2 — a rule that a later decision set has a place too.** Amendment 9 brought back the rules of 0.1.0. The RFCs 0.24 to 0.57 decided lasting rules as well, and these stood only in the RFCs. They are in the design rules now, with a page for formats and interfaces, a section for cryptography, and the
table of RFC 041 that says where each important event must be visible. What was decided about tests, checks and evidence has a page of its own. A few older decisions came back in the same way: how a node gets its first trusted key (RFC-v0.17-001), and how a test value for cryptography is checked
(RFC-v0.16-004).

**A3 — there is one procedure for a release.** The checklist for 1.0.0 was a second procedure, and asked for less than the normal one. Now 1.0.0 goes through the normal procedure, and its page holds only what is added: the rehearsal, the key, the signed report and the signed archive. Two of these
had been decided in RFC-v0.15-003 and were in no text. What must be true for 1.0 (RFC-v0.15-001) and what 1.0 must not claim (RFC-v0.16-005) stand on the readiness page. Neither was on any page.

**A4 — what stops a whole node is not a small problem.** RFC-v0.15-003 gives the lowest severity to a report about denial of service. T24, one service that stops all others, is a threat that 1.0 has to defend against, and a gateway that must work for ten years is the first use that the project names. So
such a report is *High*, and *Medium* if it stops one service only.

**A5 — a page is short, and its past is a record.** The three release pages, the limitations and the readiness table had grown by their own history. Each is now a short page that says what holds, and the old text is a record, word for word. The index of the RFCs has one line for each, under the release that
shipped it. What an RFC did stands in the RFC. The changelog of the first 66 versions, which release 0.15.1 had deleted without a decision, is back as a record.

**A6 — a page tells nobody to do what cannot work.** The guide for the first real board had five steps, and three of them could not be done. The contributing guide gave commands that fail. Such a step goes, and the page says what has to exist first. The same holds for what a node says on its console: at
every start it advises a command that has no effect (**E-212**).

**A7 — a policy cannot narrow a requirement by itself.** The proof policy excluded page tables and the scheduler from version 1, and the requirement names memory permissions and the scheduler's rules among the *first* things to prove. The policy says now that it is where the work began, and the status of
the requirements lists the missing proofs. Whether they are wanted for 1.0 is the owner's decision.

**A8 — a rule that nothing keeps says so.** Seventeen design rules said *Held* only because nobody has written the opposite. They say *Unchecked* now. Under one of them lies the first promise of an operating system: no program reaches the kernel's memory. It is built, and **no test has ever tried it from a program**,
while two pages said that isolation has tests. It is threat **T26** now, and the test is in the work order of RFC-0.57-012. The kernel's look at an address that a program gives it was tested only where it works. Where it was not tested, it answers *Ok* to a wrong one (**E-213**).

**A9 — what is protected is listed again.** The first threat model (RFC 027) began with the things that it protects. The present one names only threats, and so nobody saw that the kernel's memory and the memory of a program had none. Its table now starts from what is protected. The first model also said
openly that hostile firmware, a hostile boot loader and a hostile device are not defended against. The present one said nothing about them. They are out of scope for 1.0, as **OS9**: nothing on a node can notice them without hardware that vouches for the kernel.

**A10 — two rules say what must have a test.** RFC 042 asks for a test that tries to cross each boundary, and RFC v0.6-003 for a fuzz target for each decoder. No page said so. The first sixty RFCs name 108 such tests, and each was looked up: four groups had been lost without a successor. The test for the kernel's memory was asked for even earlier, in the development instructions for 0.1.0: *verify that user tasks cannot directly access kernel memory*. The decoders of the store and of the boot-control block came in 0.53 and 0.55 without one, while the readiness page called the fuzzing
of *every* decoder done. They are **CHECK-021** and **CHECK-022**, and that row says *IN PROGRESS*.

**A11 — the last founding documents and the six release overviews were compared, too.** Of the development instructions for 0.1.0, the overview design of 0.2 and the roadmap from 0.1 to 0.9, every principle stands in the book. The overviews of 0.10 to 0.15 held four things that no page had: the measure for 1.0 (*somebody from outside finds out, without reading the source, what it promises, what it refuses to promise, how to check that, and how to recover*), and three rules for recovery (nothing is silent, an operation has a limit, a person decides). RFC-v0.15-004 also asks that somebody who did not write a guide follows it before it counts. **No record says that this ever happened,** although E-008 was closed for it. They are the first lines of *What 1.0 means*, **REC-009 to REC-011**, and **CHECK-023**.

**A12 — so were the first designs of 0.3 to 0.9, and the reviews and reports up to 0.7.** The RFCs of that time were written out from shorter designs, and some sentences did not come along. Three things stood nowhere. **What another computer may do to a node:** eight rules, each in the RFC of one function only, or in the direction (**REMOTE-001 to REMOTE-008**). One of them is broken
already: `upgraded` asks for updates by itself at every start. **What a release may say:** that the system does something only when a node does it. This was ruled for 0.7.0 and then forgotten, and E-205 is what came of it. It is a sentence of the step where the changelog is written. **And what `cap_revoke` does:** it leaves a part of what it takes back
(**E-214**, RFC-0.57-012 D10).

**A13 — the pages that state what must be true were compared with the RFCs that they come from,** sentence by sentence: RFC 061, and those of 0.10 to 0.23 (A2 did it for 0.24 to 0.57). **Two of the eight permanent invariants had lost a word:** every grant has a *reason*, and an update is confirmed
*before it is committed*. Two decided non-goals had never been on their page. What a fleet may do while it is cut in two, what a node does with old or revoked keys, and what a real board must check at its start stood in single RFCs only (**FLEET-001 to FLEET-007**, **KEY-016 to KEY-018**, **ATTEST-010**,
**DEV-009**, **KBOOT-007**). **Then the architect's own rewrites of Amendments 9 and 10 were compared with the versions before them** (`826a53fe`), about 1,160 sentences. Three things had been lost, and are back: the list of machines that Fjell OS is not aimed at, the examples of research, and two facts about
`AuditWait`.

**A14 — what the dev team had seen in the sources was used, too.** Its lists name 516 places in the code. Every title was read, and in full the entries that say that the code or a test may be wrong, about 80. One is a defect of a release: `package-release` packs whatever lies in the folder, also files that git ignores
(**E-215**, RFC-0.57-012 D11, **REL-008**). Others are in libraries that no service uses. Those were then read, and eight things were tried with a small program: **their tests pass, and the libraries do something else than their RFCs say.** A bundle is *verified* without a look at the program in it, and a node that was removed from a fleet stays a member. Eleven such differences stand on the page of the designs that were not built. One sentence of the architect was wrong, too: the fleet page said that a denial wins, after the name of a test. The finished work orders of 0.57 now say that they are finished, and the changelog says at its head and at its foot where the older sections are.

**A15 — the RFCs that the architect had not read for lasting rules were read.** The index of the design rules said *the decisions of 0.10 to 0.57 were read*, which was true, and hid that the others were not. In the RFCs of 0.3 to 0.9 and in the first sixty stood nineteen rules that no page had. Some of them hold and are old: a capability is checked
in one fixed order (**CAP-013**), a program names the capability that it uses (**CAP-014**), no page can be both written and executed (**MM-VM-012**). Others wait for their function: what the identity of a node is (**REMOTE-009**), and that a valid signature gives no authority (**REL-009**). **Three old decisions contradict each other**
about when a node may run an older release again. That is written down where step 4 of the plan will need it, and is not decided here. While the rules were checked, two defects came to light: the kernel and the library number the kinds of capabilities differently (**E-216**, RFC-0.57-012 D12), and the audit trail records a capability call that failed as one that was done, and a lease binding under another name (**E-206** says so now). And
the page on the stable interfaces now lists what should not be frozen as it is.

**Acceptance criteria added:**

34. Every RFC that asks for a function, a document or a command that does not exist is marked `Implemented-with-Errata`, and `docs/src/requirements/designs-not-built.md` names what is missing.
35. Every lasting rule that an RFC from 0.24 to 0.57 set for the system stands in `docs/src/design-rules/`, and every one about tests, checks and evidence in `docs/src/contributing/tests-and-checks.md`. Each says whether it holds.
36. `docs/src/releasing/release-checklist.md` holds only what 1.0.0 adds to `v0-release-cycle.md`. The three old texts are in `docs/src/history/`.
37. `docs/src/releasing/v1-readiness.md` says what must be true for 1.0, with whether it is, and what 1.0 must not claim.
38. `docs/src/security/advisory-process.md` calls a defect *High* that lets one service, or somebody outside, stop a node.
39. `rfcs/README.md` has one line for each RFC. `cargo xtask rfc promote` writes it whole and gives a new release a table of its own, and tests show both.
40. `docs/src/deployment/starfive-visionfive2.md` gives no instruction for a board that Fjell cannot start on, and names what has to change first.
41. `docs/src/assurance/proofs/proof-gate-policy.md` names the targets that the requirement asks for and that nobody has proved.
42. Every design rule that says *Held* names what keeps it: a test, a check, the one place in the code through which everything goes, or another rule.
43. The threat model names what is protected, and each of these has a threat. It says of hostile firmware, boot loaders and devices whether 1.0 defends against them.
44. `contributing/tests-and-checks.md` says what must have a test, and which boundary and which decoder has none.
45. `docs/src/releasing/v1-readiness.md` begins *What 1.0 means* with the measure of RFC-v0.15-001, and says for each part of it which page answers. The rule about guides stands in `docs/src/contributing/tests-and-checks.md`, and says that it is not held.
46. `docs/src/design-rules/trust-and-recovery.md` says what may come from another computer and what may leave a node. `docs/src/releasing/release-handoff.md` says what a changelog may claim.
47. The eight permanent invariants stand on `docs/src/identity/v1-direction.md` in the words of RFC 061, and every non-goal that RFC 061 and RFC-v0.15-005 decided is on `docs/src/releasing/v1-non-goals.md`, with what makes it tempting, why it is refused, and what to use instead.
48. `docs/src/requirements/designs-not-built.md` says of the libraries that no service uses what they do otherwise than their RFCs say.
49. `docs/src/design-rules/README.md` says which RFCs were read for lasting rules, and which of them in part. `docs/src/abi/policy.md` lists what has to be settled before the interface is frozen.

*What this does not hold:* no program compares these pages with the RFCs. The search went by the names that an RFC introduces, and by reading. A design that never had a name of its own, and that I did not notice, is still missing.
