# Developer Handoff — RFC-0.57-002

**Governing RFC:** [RFC-0.57-002](../../accepted/RFC-0.57-002-every-page-that-says-how-a-mechanism-behaves-is-read-against-the-mechanism.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-31, up to Amendment 8. Amendments 9 and 10 are the architect's. What follows is the order as it was given, and no task any more.

RFC-0.57-004 is accepted and pushed. **Start from the current `main`.** This handoff directs execution and does not redefine
the RFC. If you find a design conflict, stop and report it.

| | |
|---|---|
| **Yours** | every page under `docs/src` except the two below, the new subcheck, the pass's record |
| **Report to me, do not edit** | `docs/src/releasing/v1-limitations.md`, `rfcs/ERRATA.md` (one link excepted, §3), `releases/`, `rfcs/done/`. For a new erratum, write the entry's text in the review request; I file it |

## §1 What this line is for

A reader of our documentation cannot tell when a page was last true. When you finish, every page that says how something
behaves has been read against that thing, corrected where it was wrong, and says on the page itself when it was read.

**This is reading, and no gate can tell whether it was done.** So the evidence is what makes it reviewable: for each page, what
you compared it with. *No finding* with nothing named beside it is not a result, and I will send it back.

**Rounds 1 and 2a are accepted. For round 2b read §12 first.** §10 and §11 are done.

Measured on the commit before this handoff (trust your own count): 182 Markdown files under `docs/src`, `SUMMARY.md` included.

## §2 The rounds: three reviews, not one

**Round 1 — the shape, the verdicts and the check. Stop there for review.** The RFC has me review the pages you *exclude*, and
that is only useful before the reading starts.

**Round 2 — §10's two errata first, then the pages other pages depend on**, by D3's order: `abi/`, `reference/`, `internals/`, `security/`, `architecture/`
and `releasing/`, as far as your verdicts call them claim-bearing.

**Round 3 — everything else that is claim-bearing**, and the final record.

If a round is too large to do carefully, split it and say so. A smaller round read properly is better than a full one skimmed.

## §3 Round 1

1. **The old audit first (D4).** `docs/src/assurance/documentation-structure-audit.md` is a dated record of 2026-09-16, so it moves to
   `docs/src/history/` whole, with the *Historical* status line that directory requires. A new page under `assurance/` takes its
   place and states the shape as it is today. Prefer naming the subcheck that holds a figure to writing the figure. `ERRATA.md`
   links the old path once: change that link's target and nothing else there. `rfcs/done/` names an older path and stays as it is.
2. **The verdict list (D1).** One table, on that new page or beside it, one row per page: path, *claim-bearing* or *not*, and the
   reason. When in doubt, claim-bearing: that mistake costs reading time, and the other one hides a page.
   - `history/`, superseded ADRs and `proofs/review-records/` record their moment: *not*, and read for their pointers only.
   - An **accepted ADR** is claim-bearing where it says how the system behaves now. Its decision is not rewritten; if the system
     has moved away from it, that is a finding for me.
   - An index or a template is *not*, unless it also states how something works.
3. **The subcheck (D5).** It reads the verdict list, and names no page in its source. It is red, each with its own message, when:
   a page has no row; a row has no page; a page has two rows; a verdict is neither word; a claim-bearing page has no
   `**Read against the tree at:** <version>` line, has two, or has one that is not a version; an excluded page carries one; the list
   cannot be found or yields nothing.
   **It prints how many claim-bearing pages were last read before the newest release**, and names the oldest. That is
   information and not a failure (D6). Its PASS line says that it reads a date and does not judge whether a page is true.
4. **The stamps come with the reading, never before.** At the end of round 1 no page has been read, so the check cannot be green
   honestly. Commit it with its tests and **do not register it in `--all`** until round 3. Say in the module's doc why it is not
   registered. Do not stamp a page to make a gate pass.

## §4 Rounds 2 and 3: how a page is read

For each claim-bearing page, list the statements that could be false: a name, a number, a path, a command, an order of events,
*always*, *never*, *only*, *refuses*. Check each against the code, a test, or a command you ran. In the evidence, one row per
page: the statements checked, what each was checked against as `path:line` or the command, and the finding.

- **Run every command a page tells the reader to run**, if it is safe to run here. If you did not run one, say which and why.
- **The tree decides, not another page.** Two pages that agree may both be wrong.
- **Correct where the tree settles it; report where it does not** (D2). A page that describes intended behaviour the code lacks is
  the important case: do not quietly rewrite the promise down to the code. Report it, because the code may be what is wrong.
- **After a correction, search the whole of `docs/src` for the same wrong statement.** A search result is a lead; read each one.
- Prefer removing a figure to updating it, when a command or a subcheck already gives it.
- Write corrections as the present truth. No *"previously this page said"*, except where the page is itself a record.
- `standards-mapping.md` says it is re-verified *"every release cut"*. Read it, then replace that line with the stamp (criterion 7).
- Findings in `v1-limitations.md` come to me with the row number and your evidence. It gets its stamp when I have dealt with them.

## §5 Traps

1. Several checks read exact sentences from these pages: the window in `v0-release-cycle.md`, the counts `doc-counts` holds, the
   criteria list. If one goes red, read what it wants before you change either side.
2. Comments in the code can be stale too. Where a page and a comment agree, look at what the code does.
3. A wrong page often means a wrong comment nearby. Correct the comment if the tree settles it, and list it separately. If a
   prebuilt moves because of that, stop and tell me.

## §6 Mutations for the subcheck, each with the failing test or the gate's line named

One for every red condition in §3.3. In round 3, also on the real tree: remove one page's stamp, delete one row, add one page.

## §7 What to run, every round

`cargo xtask consistency-check --all`; `cargo xtask host-lib-tests`; `cargo test` for the crates you touch;
`cargo xtask test-all --no-qemu`; `mdbook build` to a scratch directory; `cargo fmt --all --check`. **Run them on the commit you
hand over, and before each commit too**: the last line had two commits with a failing test in between. No QEMU tier, unless a
page's claim can only be checked by one; then run that one tier.

## §8 Review request

One file per round, `.git-exclude/review-requests/review-request-0.57-002-round-<n>.md`: what was done, the evidence table, the
corrections as before and after, proposed errata, and what you did not read or are unsure of. **Check each sentence of the request
against the tree before you send it.** Do not push; I review first. Stop only processes you started, by id.

## §9 RFC-0.57-004: accepted, and the rulings you asked for

1. **`retire` meeting the identical text finishes the move**: accepted. That is what I meant.
2. **History links to `blob/main`**: keep. It is the same file the changelog's relative link opens.
3. **The general sentence for a version with no record**: keep. It cannot go stale.
4. **The preflight reads `CHANGELOG.md` at the tag only**, and `release_notes` takes the pages: both right.

What I corrected myself, so that you know the tree you start from:

- **Your request said the command prints that a new page must go into `SUMMARY.md`. It did not**: `created` was computed and never read.
  It prints it now, and a test holds it.
- The cycle document said the `0.57.0` cut retires `0.46.0`, which this line had already retired. It is `0.47.0`, and the sentence now
  names no version. It also cited E-176, which belongs to RFC-0.57-005.
- `retire` planned twice and chose its path by the first words of an error message. It now plans once.
- A section with no release record could sit on the wrong page, or on two, and every check stayed green. The `changelog` subcheck now looks
  up every section.
- The closing pointer listed the pages by name, so the first `0.5x` page would have made it wrong. It now gives the naming rule.

## §10 Added 2026-12-28: two errata this line closes

While checking the forward plan I found that published pages describe an update path and recovery commands that do not exist. Read
**E-178** and **E-179** in `rfcs/ERRATA.md`. Both are open and block the `0.57.0` tag. I corrected the pages a newcomer meets first,
and you will find those edits in the tree. **If you had already started, take the current `main` first.**

1. **`docs/src/operations/recovery-guide.md`.** Keep what an operator can do today, checked by doing it. Remove the rest: a guide
   is no place for a plan. Remove a section, its triage line and its catalogue rows together. My warning at the top goes when it is no
   longer needed.
2. **`docs/src/operations/recovery-drills/v0.16-dr-walkthrough.md`** is a dated record. Do not rewrite it. Add one dated note at the top
   that says what was exercised and what was not.
3. **A check, so that this cannot come back:** every `cargo xtask <command>` a page under `docs/src`, or either README, shows must be a command that
   exists, and its subcommand too where the tool has a list of them. Read the list from the source, as `xtask-help` does.
   `docs/src/history/` is a record and is not read. This is a second subcheck in this RFC, and it is my addition.
4. **E-178's remaining pages**, listed in the entry. Say what is built and what is intended, in separate sentences. Search for the
   claim itself too: *update*, *upgrade*, *slot*, *fall back*, *staged*.
5. `identity/v1-direction.md` lists eight *permanent invariants* in the present tense. Do not edit that list. Tell me, for each one,
   what the tree holds today. What to do about it is a question for the owner.

## §11 Round 1: accepted, with changes that come first in round 2

The verdict list agrees with the tree, the check is red for the 120 unread pages and for nothing else, and the old audit moved whole. Take the current
`main`. **Make these changes in their own commits, before any page is read.** They are reviewed with round 2.

**1. The RFC's Amendment 2** (read it there): three verdicts, a status line on every record, and one form of stamp with an upper bound. Use one
function for the status-line rule, shared with `historical-status-lines`. A status line you add says what the page records, when, and where the
current statement is, if there is one. **Add the line and change nothing else on the page.** On `instrument-audit.md` it also says that findings the page calls open are
tracked in `rfcs/ERRATA.md`.

**2. Four verdicts change to `claim-bearing`:**

| Page | Why |
|---|---|
| `README.md` | The first page of the book. It says what Fjell is, and sends the reader to a section, *Getting Started*, that does not exist |
| `assurance/proofs/appendices/A-risk-register.md` | It states rules in the present tense: *"do not gate ordinary PRs"*, *"start with optional CI"*. CI now proves every push |
| `assurance/proofs/appendices/B-anti-patterns.md` | Rules again. You were in doubt, and doubt means claim-bearing |
| `assurance/proofs/appendices/C-glossary-additions.md` | It defines what a tier and a proof gate are, which the proof policy also does |

**3. `releasing/v1.0-release-notes.md` moves to `docs/src/history/`** and becomes a `record`. Its status line says that it is a draft for a release that was
never made, that v1.0 is not in view, and that `v1-limitations.md` is the current statement. Its title in `SUMMARY.md` says *draft, never released*.

**4. The other exclusions stand**, `instrument-audit.md` included. With a status line it is what you took it for.

**Rulings on your §5:** (1) one form, `MAJOR.MINOR`. (2) Column 0, outside a fence: right. (3) The list's own path as a constant: right, that is what I meant.
(4) The two new pages get stamps in round 3: right. (5) Understood, and it is why records now say so themselves. (6) Your plan for round 2 is right; the command check goes into
`--all` when it lands. The visible text of the `ERRATA.md` link stays as it is.

**Mutations to add:** a record without its status line; a stamp with a patch number; a stamp one milestone too late; and as a control that must stay green, a stamp naming the
milestone being made now.

**`git commit` takes everything that is staged.** Before each commit, look at `git diff --cached --stat`, and run the checks on what will be committed.

## §12 Round 2a: accepted. What round 2b does

Your claims were checked against the code and hold. Splitting the round was right: a small one read properly is worth more than a full one skimmed.
Take the current `main`. The PASS line of `xtask-commands` prints 179 commands at your tip, where the request says 181.

**What I changed, and the lesson for the pages you read next.** Section 4 of the recovery guide sent an operator with a broken node to
`cargo xtask trust-report`. Every line there existed and ran, and the answer was still wrong: that report describes the source tree and says nothing about the node.
I rewrote the section. **So for each page ask two things: is each statement true, and does the page answer the question its reader came with.** The second is
what a command that runs cannot show you.

**Rulings on what you left for me**

- **CRA-I-2c and CRA-II-7 are `not-met`.** The requirement is that a product can be updated. Parts of a mechanism are not a partial update. Changed.
- **`threat-model-v0.1.md` is a `record`**, superseded by the v1 model. Status line and row added.
- **`fjell-summary-check` stays out of the recovery guide**, for the reason you give.
- **Row 43 and three readiness cells** are rewritten. New rows 44 to 46 record what your report on the invariants and this review found.
- **`identity/v1-direction.md`: the owner has ruled, and the table now has a *Held today?* column.** The wording of the invariants stays. Your report was right, with one addition: `PlatformInfoGet` needs no capability either. The rest of the page is yours in round 2b, including its *Roadmap to v1.0* table, which `ROADMAP.md` replaces.
- The two *records* that cite the old guide sections stay as they are.

**Fixed since, by RFC-0.57-007 (accepted 2026-12-29):** the node's status display (E-180), the trust report's §4 (E-181) and two developer commands (E-182). When a page
still repeats one of the old statements, correct the page. The display now shows this boot's health check, never whether the slot is *confirmed*.

**Round 2b, in this order:** `reference/` and `abi/`, then `internals/` and `architecture/`, then `security/` and `releasing/`. Stamp a page when you have read all of it. An
evidence row for each page says what it was compared with. Hand over after any of the three groups if that is a reviewable size. Also in this round:

- `README.md` of the book still sends readers to *Getting Started*, a section that does not exist.
- `tutorials/three-node-fleet.md` promises *"the complete Fjell fleet flow: build, enrol, deploy bundle, measure"*. Compare each step with what `fleet_demo.rs` does.
- `dev/modes.md` was rewritten under RFC-0.57-007. Read and stamp it like any other page.
- The column *v0.1.x testable* in `internals/negative-tests.md` answers a question that nobody asks now.

## §13 Round 2b, first part: accepted

`5637691..98b8de2`. This is the reading the RFC asked for: you ran the commands a page shows and searched for the lines it promises. Two of your findings are faults in code and
have their own errata, E-183 (your F3) and E-184 (your F1). **Do not fix them in this RFC**; each has a proposed RFC that waits for the owner.

**What I changed, so that you know your tree**

- **CI now runs `consistency-check --all` and `abi-snapshot --verify` on every push** (job `gates`). It ran neither. Your finding about the snapshot led there.
- `abi/ipc-register-layout.md`: `sys_ipc_recv` and `sys_ipc_try_recv` return the packed tag, not the label. Only `sys_ipc_recv_msg` masks it. **The lesson:** for a wrapper, compare the page with what the wrapper
  *returns*, as well as with what the kernel writes.
- `fjell-sdk`'s comment about a semver gate that does not exist is corrected, and the page's sentence about it is gone.

**Rulings**

- **F2** (`sys_debug_write` needs no capability): already recorded for the owner under invariant I1. The page is right as it is.
- **F4:** leave the pages as you wrote them. The snapshot is the check. The changelog rule belongs to a frozen interface, which we do not have.
- **F5, F7, F8:** agreed.
- **F6:** `claim-bearing` is right, because a check reads its error table.
- **The snapshot command in `test-all`:** no. CI and the release rehearsal are enough.

**Next: `internals/` and `architecture/`**, then `security/` and `releasing/`. `internals/trap-syscall.md` is still unread, as you say. `tutorials/three-node-fleet.md` may be removed by RFC-0.57-009; spend no more time on it.

**Added 2026-12-29: do RFC-0.57-009 and RFC-0.57-008 before you go on here.** Both are accepted and have their own handoffs, and -008 changes what `internals/trap-syscall.md` and the SDK pages must say.

**`sdk/` is part of round 2b, and I had not said so.** `sdk/cookbook.md` says that each recipe is *"verified"*. Recipe 1 passes `sys_ipc_recv` a buffer that it does not take, and I do not find `sys_cap_derive` or `fjell_sdk::store`.
Reading prose will not find such faults, so **compile every Rust block on the five pages**. A recipe that cannot be made to compile is removed. Then tell me what it would take for a check to compile them on every run.

## §14 Round 2b, second part: accepted, with corrections made

Twelve pages, and the memory and trap pages now describe the kernel that exists. Compiling the examples with a control for each was the right way to read `sdk/`.

**What I changed, and the lesson.** I ran the commands your evidence did not list, and followed one instruction to its end.

- **`cargo check` and `cargo build` both failed** on `local-development.md`, which you had stamped. Your row says *every command* and names the ones you ran; these two were not among them. The cause was `default-members`,
  which I corrected with a test: **E-189**, closed. The cookbook's `cargo build --release -p my-service` failed too. **The lesson: a command that was not run is listed as not run, or the page is not stamped.**
- **The guide would have hung a boot.** It said that `service-manager` relays the readiness of a service to `init`. It relays four services, by name (`relay_tag_for`). A wait in `init` for any other never ends. `external-design/services.md` said the same.
- `sys_debug_write` is not the only call without a capability: `PlatformInfoGet` is the other (§12).
- `tags::READY` and `v0_7::SYNC_ENVELOPE` do not exist. Both pages and `examples/cap-manifest.toml` name real tags now. A manifest is not *signed* either.
- Your F7 and F9, and the comment behind your F8, which was in the tree: `trap/syscall.rs` and one limitation said that no task slot is reused.

**Rulings**

- **F1:** the SDK gets them (Amendment 3, A2), as *Provisional*: `Listener`, `Message`, `answer`, `sys_ipc_reply4`, `sys_debug_write`, `sys_debug_writeln`, and the `ready` slot. Snapshot in the same commit. No semver promise is made, because there is no gate for one.
- **F2:** recorded as row 47 of the known limitations. Not built in 0.57.
- **F3:** the pages are right to say *not checked*. Keep the ids. Read the pages in `assurance/` that cite them the same way when you reach them. Building the checks is a candidate for 0.58, which the owner decides.
- **F4:** removing the dead code is also a candidate for 0.58; do not remove it here. The ADR now says that it was not carried out.
- **F5:** the page states the tree, and that is enough here.
- **F6:** that the lint accepts a tag that does not exist is a real fault, and the project's own example had one. Candidate for 0.58; the page says what the lint does not check.
- **Your three searches:** I repeated them and they hold. Keep the sentences.

**Next, in this order**

1. **Amendment 3**, by your own plan, points 1, 2, 3 and 5. The example service is built and not embedded in the kernel, so it costs no image and no baseline line. Mutations: an inline block, a broken recipe, a broken service, a manifest with an unknown right; each RED by name.
2. **`architecture/` alone**, as you suggest.
3. `security/` and `releasing/`, then what is left. **Then round 3**, which stamps, puts `page-stamps` into `--all` and closes E-178 and E-179.

1 and 2 can be two requests.

## §15 Amendment 3: accepted, with the check made stricter

The examples are files now, and the guide's service needs the SDK alone. Deriving the crates to build from the pages' own includes was a good decision, and so was reporting the mutation that stayed GREEN.

**What I changed**

- **The subcheck let six things through on the tree:** a `~~~rust` fence, a fence with no language, a quoted fence, an anchor that is only the beginning of a real one, a recipe that a test names in a *comment*, and a source file in the example crate that `main.rs` does not use. **The cause of the first two is worth keeping:** it listed the
  languages to watch. It now lists the three that a page may type out (`bash`, `sh`, `text`) and watches every other fence. Each case has a test.
- **A copy of the example spoke as the original.** The guide's `sed` renames the crate, and the console lines still said `example`. They use `CARGO_PKG_NAME`.
- The recipe for an intent named an `n` that the reader could not see. The guide named `receive::answer`, which is `fjell_sdk::service::answer` for its reader.
- The two stale comments in `release_rehearsal.rs` say *every host tier* and hold no number.

**Rulings**

- **F1:** `sys_exit` stays. A service cannot be written without it.
- **F2:** this needs a gate, and not a limitation row. It is **E-190**, open, and it blocks `0.57.0`. See below.
- **F3:** the three rows are right.
- **F4:** the CI step stays.
- The prelude stays as it is. The example is not embedded.

**Next**

1. **E-190 (criterion 15).** `fjell-abi-snapshot` records each `pub use` of the crates it covers: one item for each name, with its module, the path it comes from, and the new name where there is an `as`. A glob is recorded as a glob. A form it cannot read is RED, not skipped. Mutations: remove one name from a braced list in `fjell_sdk::service`; rename one with `as`; as the control, change
   the order of a list, which stays GREEN. Regenerate the snapshot in the same commit, and correct the two texts that say the gate does not see re-exports.
2. **`architecture/` alone.** The two can be one request.
3. `security/`, `releasing/` and the rest, then round 3.

## §16 E-190 and `architecture/`: accepted with corrections

E-190 is closed. Refusing a form that the tool cannot read, instead of skipping it, was the right design. Both findings of F2 are real, and stopping before a prebuilt moved was correct.

**What I changed**

- **The snapshot passed over four legal spellings in silence.** On the tree, `--verify` stayed at PASS with a second `pub use` on a line, an attribute on the same line, `pub` with `use` on the next
  line, and a one-line module. `rustfmt` undoes them, but `#[rustfmt::skip]` keeps them, and the tool said that it skips nothing. Each is refused now, with tests, and so is `pub extern crate`.
- **`capability-system.md`: five syscalls take no handle, not four.** `IpcReply` takes none. It uses the reply edge that the kernel recorded when it delivered the call.
- **CI was red at `570e577`, and that was my miss.** `cross-check-services` runs `sdk-examples`, which links, and the job never installed `ld.lld`. It does now. A step that is new to a CI job needs that
  job's packages checked, because every developer machine has them.

**Rulings**

- **F1:** row 42, E-178 and ADR-v0.4-004 are corrected.
- **F2, snapshot:** corrected as you suggested (**E-192**, closed). No prebuilt moved.
- **F2, `verifyd`:** this is **E-191**, open, and it blocks `0.57.0`. The two markers would pass against a service that always says no. **The owner decided on 2026-12-30 that the request and
  the markers are removed: §17 is the order.** Look for the same fault as you read on: a refusal with no control that is accepted.
- Raw identifiers stay refused.

**Next**

1. `security/` and `releasing/`, one request.
2. What is left. **`external-design/security-trust.md` needs care:** it says, as built, that `verifyd` verifies Ed25519 signatures before anything is executed. `verifyd` does not do Ed25519, and nothing asks it before
   starting a service.
3. Round 3: stamps, `page-stamps` into `--all`, E-178 and E-179.

## §17 The order for E-191 (Amendment 4, criterion 16)

Its own request and its own commit, because it moves prebuilts. Do it before or after `security/` and `releasing/`, not mixed with them.

**Remove**

1. `verifyd`: the `VERIFY` arm, `verify_dev`, and the imports only they use. Any request is answered `REFUSED`, as an unknown one is today.
2. `fjell-service-api`: `VERIFY`, `VERIFY_OK` and `VERIFY_FAIL` in `tags`, and the two `UPGRADE_*` marker constants. Also the `verifyd` module (`CHECK_FRESHNESS` and the rest), **if your search confirms that nothing
   uses it**: it promises a second check that was never built. `attestd` has its own `VERIFY_OK` and `VERIFY_FAIL` (`0x314`, `0x315`). Those stay.
3. `neg-test`: `test_upgrade_verify_rejections` and `SLOT_VERIFYD_EP`.
4. Kernel, `spawn.rs`: `neg-test`'s grant in slot 19. A capability that nothing uses is not kept. `verifyd`'s own endpoint object stays, since it still receives on it.
5. `tests/qemu/profiles/upgrade.toml`: the `verifyd` line, the two markers, and the comments about them. The `bootctl` half stays as it is.

**Keep:** the service itself, its keyring, and its development anchor. Removing those was not asked of the owner.

**Make what is left tell the truth**

- `verifyd` prints that its keyring is wired and that it is ready. Its output must also say that it verifies nothing. The module comment too.
- `provision-dev` prints what the key is for. Read it against what then uses the key, and correct it.
- `internals/negative-tests.md`, `architecture/v0.3-002-keyring.md`, `external-design/services.md`, and limitations row 14 if it needs it. `external-design/boot-upgrade.md` line 85 says that the `NEG:UPGRADE:*` markers are not
  emitted at run time. The two that remain are.
- Comments that cite `VERIFY` as their example: `spawn.rs`, `crates/fjell-kernel/src/main.rs`, and the `sxt` module of `fjell-service-api`.
- Records stay as they are: `tests/evidence/`, `rfcs/done/`, `docs/src/history/`.

**Prove**

- `abi-snapshot --verify` before you regenerate it, so that the removed items it names are exactly these. Then regenerate.
- The two endpoint counts, `callsite-audit` and `capability-topology` with one grant fewer.
- Prebuilts rebuilt, and the reproducibility baseline re-recorded in the same commit.
- Run `cargo xtask build` first, then these tiers one after another: `upgrade`, `capability`, `policy`, `svc`, and `m8`. **As the control:** in `upgrade`, plant the removed marker in the profile and see the tier fail by name.

If something else turns out to depend on the request, stop and report it.

## §18 Amendment 4: accepted, and E-191 is closed

The removal is complete, only the two expected prebuilts moved, and running the snapshot before regenerating it proved exactly what went. Correcting `security-trust.md` in this commit was right: criterion 16 covers it.
No probe of `REFUSED` is needed. It would need the capability that was removed.

**What I changed**

- **`external-design/boot-upgrade.md` gained a new false sentence:** *"The `store` profile's markers are specified and not emitted."* They have been emitted and release-gated since 0.54 (RFC-0.54-001). The sentence was carried over from the old
  text, whose other half you had just found to be stale. **When half of a sentence is false, check the other half too.**
- The same page still gave `fjell-verifyd` as the evidence that FR-BOOT-001 is met. It now says not met, and what is built.
- `negative-tests.md` said that both markers answer a message from `neg-test`. The second follows a failed health check.
- The limitations note that you suggested is added.

**Rulings**

- The v0.1 threat model and the v0.1 evidence audit are records, and each says so at the top. They stay as they are.
- The one count that moved is the right one. I had no second in mind.

**Next**

1. `security/` and `releasing/`, one request.
2. The rest, with all of `external-design/`.
3. Round 3: stamps, `page-stamps` into `--all`, E-178 and E-179.

## §19 The red CI run, `security/` and `releasing/`: accepted with corrections

You found and fixed a red CI run that I had pushed and not read. Showing the failure with a late `init`, and showing the retry run out, was the right proof. Saying which findings were relayed and which verified saved a second reading.

**The retry stays.** The test waits for the system, and a boot must not wait for a test program, so starting `neg-test` later is not better. One part is not finished: item 1 below.

**What I changed**

- Two entries in the runner's list of forbidden lines named calls that Amendment 4 removed. They are gone. We both missed them.
- `release-rehearsal` now refuses an argument, and answers `--help` without running (your D1).
- The rehearsal table in a release record: *every row it prints* (your D2). No count to go stale.
- `v1-non-goals.md` N16 said that a node signs with the `DevDigest32` provider. By your own keyring page it does not: that is the label in the record, and the trust provider signs. N20 names the restart plainly.
- `threat-model-v1.md` T11 kept a residual bounded by a cache that your *as built* note says no node has. **When a defence is found missing, read its residual again too.**
- The comment in `development.rs` is corrected. It moved no prebuilt, because no line moved.

**`v1-limitations.md` and `v1-readiness.md`:** I checked your findings and corrected them. Bulk re-attestation is DEFERRED now, since only a record type exists. I will read both pages whole and stamp them in round 3. **Row 13 is E-193**, a real defect: the signed record says slot 0 and
boot id 1 on every boot, and nobody read either. The owner decides what 0.57 does. **Decided: §20.**

**Cross-directory reproducibility** is not a promise of this project. Your sentence is right.

**Next**

1. **`bootctl` says *not yet* and *no* with different answers.** Today it answers `REFUSED` both before `init` has told it what the boot found and when there is no usable block. So the probe retries 64 times in `boot-control-unusable` and prints a harness failure in a tier that passes. Give
   *not told yet* its own reply. `neg-test` retries on that alone. With no usable block it says that the scenario does not apply. `init`'s own query keeps its behaviour, unless you find that it needs the difference. Then `…STAYED_REFUSING` joins the forbidden list. Its own request and commit, because prebuilts move.
2. The remaining pages, with all of `external-design/`.
3. Round 3.

1 and 2 in either order. If the owner decides to correct E-193, it can go with 1.

## §20 E-193: the owner decided to correct the record (Amendment 5)

It is one request of its own, after or together with §19 item 1. Both move prebuilts.

**The finding is wider than the erratum said.** I read every field of `AttestationRecordV2::local` against what supplies it:

| Field | Written today | Who read it | Now |
|---|---|---|---|
| `boot.selected_slot` | `0` | nobody (`bootctl` is not asked) | own availability byte |
| `boot.boot_id` | `1` | nobody; none exists | own availability byte |
| `created_tick` | `0` | nobody | own availability byte |
| `keyring.keyring_snapshot_digest` | zeros | nobody computes it | own availability byte |
| `rollback.channel_id`, `rollback.min_counter` | `dev`, `0` | a `genesis` record that `attestd` makes in memory on each boot | one byte for both |
| `freshness.status` | `0`, which means **valid** | nobody checked | own availability byte |
| `freshness.nonce_class`, `freshness.nonce_bytes` | *generated locally*, zeros | nobody generated one | one byte for both |
| `health.target` | `attestd` | no check was made | the existing health byte governs it too, and is renamed for both |

Seven new bytes. The rest are read (the measurement section, the provider's counter), counted (`record_id`, `freshness.generation`: records in this boot), fixed by construction (version, profile, provider), or already disclosed. **Check this table
against the code before you build on it.** If you disagree with a line, stop and report it.

**Build**

1. **Hold an unknown claim as `Option`, and remove `ClaimAvailability`.** Today a literal sits in the struct and a separate flag says to ignore it. That is how constants stayed in this file through two corrections. With `None` there is no literal to
   forget. Claims that share one byte are one `Option` of a small struct. A `verified` bit lives with the digest it concerns. The encoder derives each byte from the `Option`.
2. **Each new byte goes immediately before the first claim it governs.** `health` keeps its byte where it is, as `snapshot.reason` does, and the `note` line says so. `SCHEMA_VERSION` 4 → 5. Regenerate `v2.frozen` with its dated note.
3. `attestd` passes what it read and nothing else. The `genesis` rollback record goes if nothing else uses it.
4. `attestd` prints every availability byte. `measurement.toml` requires the new line.
5. **Remove `sign_v1`.** It would sign `0x11`, `0x22` and the rest, and it cannot be reached. If the registry is not `Enforcing`, `GENERATE` answers `ERR` and there is no latest record. Then remove the version 1 record, its wrapper and
   `DevAttestation` from the format crate, if nothing but their own tests uses them. Keep the profile tag values reserved.
6. **The test of criterion 18.** It takes the field names from the encoder, as the schema dump does, and compares them with a table: *read*, *fixed*, or *disclosed by* a named byte. For a record from `local` given nothing, every disclosed field is zero and its byte is `0`.

**Do not** ask `bootctl` for the slot, generate a nonce, or read the clock here. A real value comes with the work that has a reader for it.

**Prove**

- `attestation_v5_is_v4_plus_seven_flags`: remove the seven bytes, rewind the version word, recover `adefb58c…ab69`. The two older proofs still reach their goldens. Take the new golden only after that.
- Controls: a field added to the encoder and not to the table is RED by name; one new byte moved by one field breaks the version 4 proof.
- `measurement`, `svc`, `remote-diag` and `m8`, one after another, after `cargo xtask build-services` and `cargo xtask build`. As the control, plant a `1` in the new expected line and see the tier fail by name.
- Which prebuilts moved, and the baseline re-recorded in the same commit.

**Pages:** `architecture/measurement-and-attestation.md` in the same commit. It says *"says only what is true"*, which was not so. Add one sentence: with no boot id, records from two boots cannot be told apart by the record itself. Search for other pages that describe the
version 1 record or fallback. `v1-limitations.md`, `v1-readiness.md` and the erratum are mine: I update them at the review.

**Order now:** §19 item 1 and this section, then the remaining pages, then round 3.

## §21 §19 item 1 and Amendment 5: accepted with corrections, and E-193 is closed

Both are right. Holding an unknown claim as `Option` removed the fault and not only its instances, finding the new bytes by their names in the encoder is better than my offsets, and the late-`init` runs show all three outcomes of the probe.
`77d1ba5` left a gate red, you found it, said so, and fixed it forward. That is how it should go.

**Rulings**

- **`…BOOTCTL_NEVER_TOLD` stays.** Your name says what happened, and mine did not.
- **`provenance.result` stays `3`.** The format defines it as *absent*. Criterion 17 now says so.
- The two classes you added to the table stay.

**What I changed**

- **The probe reported its own failure as *not applicable*.** With a usable block that did *not* refuse the write, `bootctl` answered `REFUSED`, and `neg-test` then printed that the boot has no usable block. In every tier but `upgrade` that passes. It has its own reply
  now, `BOOT_ACTIVE_SLOT_WRITE_NOT_REJECTED` (0x087), and its own forbidden line. **When one answer is split into two, ask what else was using the old one.**
- **The list of forbidden lines is compared with what `neg-test` prints**, both ways, by a test in `qemu_run.rs`. `NEG:HARNESS:UNMAPPED_READ_DID_NOT_FAULT` was printed and had never been on the list.
- `attestd` named key epoch `1` in the envelope if its keyring held no attestation key, and returned a zero digest beside `false` when signing failed. It returns a digest or nothing now, and signs nothing without a key.
- `AttestationRecordId::new` and `AttestationError` are removed. Nothing used them, and the first gave records 1 and 10 the same id. So is the format crate's unused dependency on `fjell-keyring`.
- `generation` counts records *built* in this boot, not signed. Comments and the page say so.
- Three images moved: `fjell-attestd.bin`, `fjell-bootctl.bin`, `fjell-neg-test.bin`. The ABI snapshot has one more item.

**Next**

1. The remaining pages, with all of `external-design/`. `boot-upgrade.md` lines 72 and 73 first, as you say.
2. Round 3: stamps, `page-stamps` into `--all`, E-178 and E-179. I read and stamp `v1-limitations.md` and `v1-readiness.md`.

## §22 `external-design/`: accepted with corrections

This was the largest set of false statements in the documentation, and it is gone. Naming the pages your readers read, re-checking each finding you used, and rejecting one that was wrong is the right way to use them. I read all ten pages whole and checked the
kinds, the ungated syscalls, the boot order, the refusal of `cap_bind_lease` and the ABI crates against the code. They hold.

**What I changed**

- **`cargo xtask toolkit regenerate` is removed.** It printed *"regenerating typed emitters … OK"* and only compiled a crate. You wrote that down correctly in three places. **A command that says it did something it did not do is removed or repaired, not documented.**
- **`fjell-semantic-toolkit/tests/catalog_page.rs`** compares the catalog, the emitters and the page. It would have found that the page gave UPDATE the range `0x0100–0x01FF`, which contains every other domain. The catalog says `0x011F`.
- The module `generated` is now `emitters`, since it is written by hand.
- FR-SEM-004 was *partly met* on one page and *not met* on another. It is *not met* on both.
- The README still listed a plain-text export, and `audit-observability.md` gave that export as the evidence for NFR-ACC-004 while saying above that none exists. **After you change a statement, search the same page and the index for the rest of it.**
- Security & Trust still said *universal cap-gating*, and described the boot-control proof as mirror selection alone.
- `rights.rs`: you were right about `CapInstall`. `BootEvidence` named a syscall that does not exist. Both comments are corrected.

**`v1-limitations.md`:** your list became rows 48 to 51, and row 47 is wider: services that do no work and a boot set that is not minimal, the unprotected stream with `fjell-sxt-crypto`, no tamper detection, and no export.

**Your open points:** the audit ring, static verification and NFR-MNT-003 stay as you wrote them. The dated sentence about correctness gaps in `capability-lease.md` stays too: it says when it was taken.

**Next**

1. The claim-bearing pages that nobody has read yet. List them in the request, so that round 3 can compare the list with the stamps.
2. Round 3: stamps, `page-stamps` into `--all`, E-178 and E-179. I read and stamp `v1-limitations.md` and `v1-readiness.md`.

## §23 The remaining pages: accepted with corrections; then the ADRs and three defects (Amendment 6)

The 45 pages, the two records and the corrections are accepted. You were right not to stamp an ADR to make the check pass, and right to stop at the broker. Saying which findings you did not re-check, and that the quick-start commands were
read and not run, is what let me choose what to sample.

**What I changed**

- `CRA-I-2f` and `CRA-I-2k` are `partial`. The evidence you corrected no longer supports `met`. **When the evidence under a verdict changes, the verdict is part of the same correction**: propose the new one.
- `CRA-II-7` still said that `upgraded` runs the rollback rule on made-up records, the sentence you removed from ADR-0009 in the same round.
- The VisionFive 2 failure table said that none of its commands exists, and one of them is `disk explain`, which does. The board profile no longer claims an eMMC/SD driver.
- `cargo xtask --help` described `repro-check` as two builds compared. It builds nothing.
- The `lease` target's `maps_to` names `crates/fjell-lease`. `proof-gate-policy.md` names `write_back` as the exception it is.
- `adr/README.md` has the rule for the note below, and no longer allows only one of the two forms that the ADRs use.
- The path in `threat-model-v0.1.md`, and the label in `README.md`. In my own pages, *eighteen descriptions* and the `bench` row.

**Your open points:** both record verdicts are right. *No undrifted target* stays without an instrument, as the page says. `adr/README.md` keeps its stamp.

**Order: four commits, then one review**

**1. E-194, the broker's policy (criterion 20).** Do this first: it is the only one that touches authority.

- Give `fjell-cap-broker` a library, as `fjell-storaged` and `fjell-bootctl` have. Move `ResourceClass`, the rule types, `POLICY` and `evaluate` into it.
- **Do not correct the five numbers. Remove the numbers.** A requester is an `ImageId` or *any*; make that an `enum`, because `0xFFFF` is also the id of a task that has no image. Rights are `CapRights`. The literal `0` that stands for `init` goes too.
- Delete `policy_eval.rs`. Its tests move to the library and run on the real table. `deny_priority_wins_over_allow` must fail when `neg-test`'s deny rule is removed; today it cannot.
- Remove the rule that denies `DiagBundle` to everyone. The default already denies it, and the rule defeats the `diagnosticsd` rule above it. A node refuses the class before and after, since it has no installable mapping. Say in the request what you saw.
- `endpoint-envelope` reads the file you are moving. Prefer a test that evaluates the real table over a check that reads its text. List everything that the check holds today and where each part is held afterwards. If the subcheck goes, the documents that state the count go with it.
- Run `policy`, `capability`, `svc`, `audit` and `m8`, one after another. Re-record the baseline in the same commit, and say which images moved.
- Look for the same comment elsewhere: another *must match* that a type could hold.

**2. E-195, `bench --check` (criterion 21).** The names differ as well as the key: `audit_from_bytes_ns` in the file, `audit_from_bytes` in the run. Record a new baseline with `--baseline`, and let `perf/baseline.md` show that file. The machine is identified by processor
model and `rustc` version: **no host name, user name or path.** It stays a command and not a gate, because times from a shared machine would fail for reasons that are not ours. The module's header says that a tier in `test-all` runs it; none does.

**3. E-196, arguments (criterion 22).** One place decides, before the dispatch does any work, so that a command cannot forget. Then remove the sentence in `dev/trust-report.md` which says that an unknown flag writes the file. **A trap in a command is repaired, not documented.** Do not run
`trust-report` without `--dry-run` to test it.

**4. The ADRs (criterion 23).** A note and a stamp on each of the 31, directly under the header:

```
**Read against the tree at:** 0.57

> **As built, 0.57.** Holds: … Never built: … Changed since: … Current: [page](…).
```

- Short: what a reader would otherwise believe wrongly, each with the page that is current. Leave out a heading that has nothing under it. The full tables stay in your record.
- Do not edit the text of a decision. If a page already has notes, the new one summarises them, and the old ones stay where they are.
- A sentence that is wrong and is **not** part of the decision, such as a broken reference, a line number or a count, is corrected in place.
- **Tell me where a decision itself was left**, rather than not yet built. It needs a new ADR, which is mine to write. From your record I expect ADR-0002 (how a capability reaches another task) and the time limit in ADR-0011. Confirm those and name any other.
- Re-check each finding that you put in a note. You took most of them from the readers.

With the ADRs:

- **ADR-0.55-001:** give `FormatPermit` the test that `CreatePermit` has. It is the permit that destroys a store.
- **ADR-v0.6-001:** the four files in `crates/fjell-proptest/regressions/` are read by nothing, and their `cc` lines are not real seeds. Each describes a sequence and the result to expect. Write the four as ordinary tests, delete the files, and remove the setting and the comment about a
  master seed that is not used.

**Then round 3:** `page-stamps` into `--all`, E-178 and E-179. I read and stamp `v1-limitations.md` and `v1-readiness.md`.

## §24 Amendment 6: accepted with corrections; then what the services print (Amendment 7)

E-194, E-195 and E-196 are closed, and the 31 ADRs are finished. `deny_priority_is_the_deny_and_not_the_default` is the test I should have asked for. Running the real binary in an empty directory, so that the test is safe when the gate is broken, is
the right way to test something that can overwrite a record. Refusing to apply a reader's finding that was already out of date is why the notes can be trusted.

**What I changed**

- **`trust-report --out` with no value wrote `releases/trust-report.txt`.** The gate skipped the missing value, and the command fell back to its default path. A flag without its value is now refused, for every command. So is a value that is one of the command's own flags.
- **`trust-report --require-published` without `--verify` wrote the record** that the person meant to check. It is refused, and so is `--report`.
- **`bench --check --baseline` replaced the baseline and compared nothing.** It is refused. A `cargo bench` that fails is no longer a result. Picoseconds were read as nanoseconds, and an unknown unit was too.
- The two text checks on `spawn.rs` were satisfied by the comment beside the code. They read the code now.
- **ADR-0.57-001** records what replaced parts of ADR-0002, 0003, 0004 and 0006 (your items 1, 3, 4 and 5), and those notes point to it. Your items 6, 7 and 8 need no ADR: the decision stands, and what was wrong is what the page says follows from it. Item 2, the time
  limit on development crypto, is a question for the owner.
- ADR-0006's note named a record as the current page, and ADR-v0.5-003's began with *Holds: nothing*.
- Row 26 and the `bench` row, as you proposed.

**When a gate admits a command line, ask what the command does with the incomplete one.** The dangerous case was not the unknown word. It was the known word used by halves.

**Order: one commit for each item, then one review**

**1. E-197, what the services print (criterion 24).** Read every `sys_debug_write*` in every service except `neg-test`, and the lines in the libraries they use. For each service, record the lines that state a result and the check that each follows from. *No finding* with nothing named beside
it is not a result.

- Remove a line about something that does not exist. Do not reword it into a softer claim.
- `syncd`'s self-checks on a fixed envelope test a library, and host tests hold that library. If they do, remove the checks from the boot. The same goes for `summaryd`'s two invented summaries. Say which test holds each before you remove it, and write the test if none does.
- A service that then does nothing says that it started and that it does nothing yet, in one line, and exits. Row 48 already describes it.
- *Ready* means that the service will answer a request. A service that exits next is not ready. Look at what `init` prints for these services too. If a tier requires such a line, tell me what the tier then proves.
- `devmgr`: `profiles verified` follows from a comparison that cannot fail. Say what is so: the profile is built into the image.

**2. In the same rebuild**

- **`evaluate_in` grants the broker whatever it asks for**, before it reads any rule. Nothing can make that request, and it is a rule outside the table. Remove it, with the test that holds it. The broker is then refused like any other image that has no rule.
- **`secure-transportd`'s `simulated-transport` feature cannot compile**, because its crate is not a dependency. Remove the feature and the code behind it: a simulated handshake does not belong in a security service. Its header still says that the handshake is wired.
- **`SERVICE_BASE_VA` and the `BASE_ADDRESS` of every service's `link.ld`:** a host test that finds the linker scripts in the tree and compares them. `neg-test` takes `RAM_BASE` from the crate that owns it.

Run `policy`, `capability`, `svc`, `measurement`, `remote-diag`, `uart-rx` and `m8`, one after another, and any other tier whose profile names a line you changed. Re-record the baseline in the same commit, and say which images moved.

**3. Round 3:** `page-stamps` into `--all`, E-178 and E-179. I stamp my two pages at that review, so the subcheck will name those two and nothing else when you hand over. Say so in the request.

## §25 One addition to §24, in the same rebuild: the development key is named (criterion 25)

The owner decided the question that §24 left open. **ADR-0.57-002**: development crypto ends when hardware-backed trust is delivered, not at a version. Until then nothing may say that a node proves it is authentic.

Two lines on every boot do not keep that rule. Do them as part of §24 item 1:

- `M8: attestation verified` (console, `init`). `attestd` signed a digest with a key that is in the public source, and checked it with the same key. The check is real: it shows that the record was not damaged between the two. It shows nothing about who made it.
- `attestd generated a local record and verified it` (display, `init`'s `emit_attestation_status`), shown with status `Ok`. This is the one that a person at the node reads.

`attestd: ... v2 signing active` and `verifyd: keyring wired (dev, ...)` are two more to hold against the rule. Look for others: the four are the ones I know, not a list to work from.

Say what was checked and with what key, in words that a person who does not know the project can read. Move the tiers, tests and pages that quote a changed line in the same commit. If a line must stay as it is because something outside the tree reads it, stop and tell me.

## §26 Amendment 7 accepted; the markers themselves (Amendment 8)

Accepted: `c55d608a`, `baf7b7c1`, `e5480bb6`, `d49535c1`. Criterion 25 is met. E-178 and E-179 are closed on your evidence. You removed lines instead of softening them, and you named the test that holds each removed check. You found that `attestd` reported a record it had not made. You discarded
a batch of passing tiers because the kernel was old, and said so.

**What you left to me is where the real defect was.** You wrote that three milestones prove only a clean exit. The same function prints `TEST:M8:PASS` when `upgraded` exits, before M8 starts. **E-198** has the demonstration. Criterion 24 stays open for `init`'s lines, which you reported correctly.

**What I changed**

- **The ABI snapshot.** `SERVICE_BASE_VA` and `SERVICE_STACK_TOP` were added to `fjell-abi`, and `cargo xtask abi-snapshot --verify` failed at your tip. Your request does not list that gate. **Run it whenever `fjell-abi` changes.** The two constants are now in the snapshot.
- Rows 25 and 48, as you proposed. I read both pages whole and stamped them, so `--all` passes. The long list under the table now says that it is a record, and about fifteen of its sentences were out of date.
- `perform_tls_handshake`'s comment still described a *release path*. It is one path, and it refuses. The image does not change.
- `PLATFORM.PROFILES_READY` in the catalog stays: that page already says that no service emits any tag.

**Order: one commit for each item, then one review**

**1. E-198, the markers (criteria 26 and 27)**

- Remove `check_smoke_pass`'s `PASS` lines, and with them the exit latch and what only they use in `fjell-task`. Keep the line that says `init` did not exit cleanly: `boot-loop` reads it, and it is a fact the kernel knows. Give it words that are not a test's if nothing prevents it.
- `init` prints `TEST:M7:PASS` twice, the second time *"for backward compatibility"*. Once is right.
- RFC-0.31-001 moved the markers into the kernel because lines from two programs were mixed on the console. The kernel now buffers each task's line (RFC-0.34-002). Check that this holds for a marker before you rely on it, and say how you checked.
- `m8` requires, in order: the measurement chain read back, the attestation record checked, `TEST:M8:PASS`. When `VERIFY_LATEST` does not answer `VERIFY_OK`, `init` prints nothing at all today. It must say so.
- Remove the three milestones. Before you do, write down what each boot showed that `m8` does not. I expect nothing. Their CI job goes too, and their recorded artefacts, and the readiness row's count.
- The test that compares the tool's list with the kernel's source now asks a different question: that each marker the tool accepts is printed in one place only, and that the kernel prints none.
- **Two mutations, both red by name:** `init` stopped just before it starts `measuredd`; `attestd` answering that it made no record. The second also gives your `attestd` correction the boot test it lacks.
- **`uart-rx-unbound`** waits for the marker that moves. Run it ten times before and ten times after, one run at a time, and report both counts. If the early marker was the cause of its failures, that ends an old question. If it was not, say so.

**2. `init`'s lines (criterion 28)**

- `M4: core.target ready`, `M5: semantic policy loaded` (from `init`) and `M5: semantic operations ready`: remove. `semantic.toml` then waits for something that `semantic-stream` or a presentation did.
- `M6: virtio-mmio blk discovered`: remove, with the default address that made it always true. `storaged` says what it found.
- `M6: persistent store and upgrade foundation ready`: thirteen profiles, `boot-loop` and the recovery guide name it, and it is false in its second half. It marks how far the boot got, so let it say that: `M6: reached; the store was read and boot control was handed over`. If `bootctl` did not accept, it must not say that it did.
- `M8: boot evidence imported` follows one measurement. Say that the image-set measurement was recorded.
- Spawn labels stay: *started* is what `init` knows.

**3. A test that judges an old kernel (criterion 29).** `qemu-negative` boots whatever was built last. You met it this time, and four tiers passed while proving nothing. Build before the boot, as `qemu-test` does. `test-all` builds once and then runs many tiers, so keep that as it is, by an argument
and not by a guess about file times.

**4. The ready count.** `READY_ACCEPTED_THRESHOLD` was wrong once because nobody counted `fleetd`. A host test counts the images that send `SERVICE_READY` and compares.

Run every tier whose profile names a line you changed. For item 2 that is most of the store and boot-control tiers. Re-record the baseline in the same commit as the images. **Run `cargo xtask abi-snapshot --verify` and `cargo xtask consistency-check --all` at your tip**: both pass now, and both must pass when you hand over.

This is the last work in this RFC. After it comes RFC-0.57-001.

## §27 Amendment 8 accepted: this RFC's work is done

Accepted: `a1bf3c08`, `0b18a3e3`, `efed2fa7`, `511333ba`. Criteria 24 and 26 to 29 are met. **E-197 and E-198 are closed, and no erratum is open.** Both mutations are the right ones: the second also shows that the boot says *not reached* when `attestd` makes no record. You wrote that the ten runs of `uart-rx-unbound` settle nothing about CI, and that is what they show.

**What I changed**

- **`M5: semantic policy loaded` is removed from `semantic-stream`.** You reported it as a lead. Criterion 24 covers every service, and this one loads no policy: it is compiled in. Image and baseline are in the same commit.
- The readiness row, both places in the limitations page, a note on D9 in RFC-0.57-007, and a comment in `ci.yml` that still said the kernel prints the markers.
- The readiness row asked for *four profiles or more*. I did not keep the number and explain it away: the row now asks for a whole boot to the end of M8.

**Leave as it is:** the fixture named `04-qemu-smoke-m9` in `trust_report.rs`.

**Next: RFC-0.57-001.** Its handoff is [here](../RFC-0.57-001-the-roadmap-says-where-the-project-is-going-and-a-check-knows-when-it-stopped/implementation-handoff.md). I read it again today and it is current. It is the last work before the 0.57.0 candidate.
