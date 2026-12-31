# Developer Handoff — RFC-0.57-012

**Governing RFC:** [RFC-0.57-012](../../proposed/RFC-0.57-012-where-the-code-breaks-one-of-its-own-rules-the-code-is-repaired.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Proposed, 0.57)
**Audience:** implementation model

**Do not start before the status says *Accepted*.** The project owner decides.

Your audit of 2026-12-31 helped mine. I read both overviews, most of your lists about the documents, and every entry about a page that is still in use, and compared what they say with the code. Of your 516 entries about the sources I know the titles, and read those where the code or a test may be wrong, and not only a comment. [At the end](#what-became-of-your-audit) is what became of it.

| | |
|---|---|
| **Yours** | The code, its tests, the comments in it, `Cargo.toml`, the sentence about the model in `ci.yml`, the prebuilt images with their recorded digests. The pages named under each part |
| **Not yours** | `rfcs/ERRATA.md`, `v1-limitations.md`, `v1-readiness.md`, `requirements-definition.md`, and the *What must be true* column of a design rule. Send me the wording. The *Today* and *Held by* columns are yours |

**One commit for each part, and one review request at the end.** A part that changes an image has the rebuilt prebuilts and the recorded digests in the same commit. The whole of `test-all` runs once, after the last part. Before that, run the tiers that a part touches.

## Part 1 — the eleven repairs

### 1. The model of the store goes (D6, E-209)

- Remove `crates/fjell-store-model`: two lists in `Cargo.toml`, the comment in `ci.yml` about where the cases of the property tests are, and the pages below.
- The property test belongs to `fjell_store_format::recovery::recover`, the function that `init` calls. Generate a log, damage it anywhere, and compare with a plain search for the first damaged record. Criterion 7 says what the test must catch.
- *Pages:* `assurance/property-tests.md`, `architecture/overview.md`, the *As built* note of ADR-v0.6-002, STORE-004, CHECK-003.

### 2. The manifest takes its names from `fjell-cap` (D7, E-211)

- `known_cap_kind` and `known_right` in `crates/fjell-cap-manifest/src/lib.rs` are lists that somebody typed. Let `fjell-cap` say its own names, in a `match` without a catch-all arm, so that a new kind does not compile without one.
- **Rights are bits, and no compiler counts them.** A test has to go through all bits that `fjell-cap` defines and find a name for each.
- *Pages:* two notes in `sdk/cap-manifest.md` go. The example there names the clock then.

### 3. No key before something checks with it (D8, E-212)

- `crates/fjell-tools/src/provision.rs`, its two entries in `main.rs` and the one in `cli.rs` go. So does `crates/services/fjell-verifyd/build.rs`, as far as it is about the key, and the keyring and the provider registry in `verifyd`.
- The regression test in `tools/fjell-consistency-check/src/xtask_help.rs` (line 160) uses the last line of the real help, which is this command. Give it a text of its own.
- `verifyd` prints one line: *holds no trusted key; verifies nothing; every request is refused*. Look which profiles expect the old one.
- *Pages:* KEY-011 to KEY-013, `external-design/security-trust.md`, and what `git grep provision-dev` finds outside records.

### 4. Who does nothing holds nothing (D3, E-203)

- The `DEVMGR` arm in `task/spawn.rs` (line 487) goes, and the lines above it that say that `devmgr` reads every region. That comment also numbers the regions wrongly for two drivers.
- Slot 30 of `init` (`main.rs`, *Slot 30: LeaseAdmin*) goes, with what `init` declares for it.
- *Pages:* BOOT-INV-006, DEV-002, and every page that says that `devmgr` can reach a device.

### 5. One receiver for each endpoint (D2, E-202)

- `spawn.rs`: the arm `DRIVER_UART => Some(9)` (line 346) gives all seven rights. The driver gets a grant of its own in slot 0, with `SEND`. `SAMPLE_SERVICE` slot 3 (line 1112) and `NEG_TEST` slot 3 (line 825) get `CALL`.
- `capability-topology` counts who holds `RECV`, for each endpoint. Today it reads the rights of all 63 grants, and not **which endpoint** each is for. Most say it with a number or a constant. Two take it from a table (`ep_obj`, and `e.object` of `BROKERED_ENDPOINTS`), and one from the variable of a
  loop. The check works out each of them, or fails and names the one that it cannot. Its rule that slot 0 is filled only by an `ep_obj` arm has to learn about the driver.
- **These are the holders today**, so that you can compare: every service on its own endpoint; on 5 the broker and `neg-test`; on 6 `sample-service` and `neg-test`; on 7 the stream and `sample-service`; on 9 `init` and `driver-uart`; on 17 `secure-transportd` and `upgraded`; on 19 `fleetd` and
  `diagnosticsd`.
- *Pages:* IPC-INV-006, IPC-INV-007.

### 6. The stream asks who publishes (D1, E-202)

- `semantic-stream` has one `Reassembler` for everybody (line 330), and the three `PUBLISH_*` arms do not look at the sender. Put a table next to `PRESENTATIONS`, and what decides into `crates/fjell-semantic-fanout`, where the host can test it.
- **A refusal is printed once for each program, and then only counted.** Otherwise a program that is refused can fill the console through the stream.
- `svc-presentation-liar` tries to publish. **The stream prints the marker**, and not the liar: a line that says PASS comes from the program that decided (CHECK-005). `semantic-liar.toml` asks for it.
- *Pages:* SEM-001, CHUNK-003, POLICY-M5-001, `external-design/abdd-semantic.md`.

### 7. A record says what happened (D5, E-206)

- `cap/syscall.rs`: three places write `IpcDenied` with a result of 0 (lines 702, 805, 849), and `cancel_blocked_ipc_for_lease` writes one for every lease that is revoked (line 958). `refuse_cap_install` in the same file shows how the error is given as the result.
- A refused receive leaves no record today, and neither does a refused try-receive.
- In the same file `sys_cap_copy`, `sys_cap_mint` and `sys_cap_delete` end with a record whose result is a fixed 0, after both outcomes (lines 54, 83 and 107). Give it the error. The comment above `sys_cap_delete` says that it *audits every attempt including failures*: it did not say that it calls them a success.
- `sys_cap_bind_lease` writes `CapMint` (line 637). The new kind `LeaseBound = 0x0603` goes into the kernel's list **and** into `fjell-audit-format` (number, name, decoder), or `auditd` prints it as *internal* (E-092). The ABI snapshot changes with it.
- **The records take room.** A task that is refused again and again could push out others (AUD-013). Measure how many a boot writes before and after, and tell me.
- *Pages:* AUD-005, AUD-021, row 45 of Known Limitations, `external-design/audit-observability.md`.

### 8. The kernel waits in the kernel (D4, E-204)

- `schedule_next` in `trap/dispatch.rs`. A loop around `choose_next`: when only the idle task is left, wait until `sip & sie` is not 0, take that interrupt here, count it (`note_trap`), wake `auditd` if it is owed (`deliver_audit_wake`), and choose again. The other two `return current_tf` choose again as well.
- **`handle_external_interrupt` and `handle_timer` borrow the kernel state themselves.** Do not hold `table` or `sched` across them. Borrow again in every round.
- **The console is not a reason to wake.** `sie` holds only what the kernel has asked for. Wait for what is pending *and* enabled, or the loop will turn without end on an interrupt that nobody wants.
- The comment above the write to `sscratch` (lines 444 to 451) describes an entry stub that was changed long ago. Step 6 of `trap/entry.rs` restores the register.
- Criterion 5 asks for two runs with `wfi` made to do nothing: in the new code, and in the old. **If the old code passes too, say so.** Then the demonstration does not show what I think it shows.
- *Pages:* TASK-005, `internals/task-model.md`.

### 9. A wrong address is refused (D9, E-213)

- `sys_audit_drain` in `trap/syscall.rs`: `Err(_) => break 'drain` (line 945) is the place. Look at the pages of `buf_va` up to `max_records` records first, and answer with the reason. The check of the bare numbers in front of it stays.
- **The look belongs beside the copy,** in `mm/user_copy.rs`, and the copy keeps its own: whoever adds a second caller must not have to remember.
- The four addresses go into `neg-test`, next to `test_user_copy_kernel_addr`. For *once while no record waits*, drain first. The comments of the two tests that exist name `InvalidAddress`, and they expect `InvalidArg`.
- **The registers of the serial port are in every program's table**, without the right for user mode (`internals/memory-model.md`). The address is below that of the kernel, so only this look refuses it.
- *Pages:* MM-VM-010, AUD-020, INTERFACE-006, the row of `InvalidAddress` in `api/syscalls.md`, T26, CHECK-021, `internals/memory-model.md`.

### 10. One thing is called *revoke* (D10, E-214)

- **First, see it fail.** A test in `fjell-cap`: mint 6 from 5 and 7 from 6, revoke 5, and look at 7. It is alive today. Then remove the function that it tests.
- What goes: `SyscallNumber::CapRevoke`, the wrapper in `fjell-syscall`, `sys_cap_revoke` in `cap/syscall.rs`, both arms in `trap/syscall.rs` (lines 26 and 424), `CSpace::revoke` with `is_descendant_of`, the field `parent` and the argument of `derive` that fills it, `CapRights::REVOKE`, the audit kind in both lists
  (`audit/ring.rs` and `fjell-audit-format`), and the right in the four grants of `spawn.rs` (lines 388, 762, 836, 1123).
- **The numbers stay free:** call 13, bit 9, audit kind 13. One line where each of them was says so.
- `neg-test`: `test_cap_revoke_without_right` and the `REVOKE` case of the table at line 2437 go. One call with the number 13 comes instead, and is told `UnknownSyscall`.
- The head of `cspace.rs` (CAP-B) and the comment above `copy` describe the tree.
- `Op::CapRevoke` in `fjell-proptest` does what revoking a **lease** does. Name it so.
- The snapshot of the interfaces changes. Send me the line for `### Breaking` in the changelog.
- *Pages:* CAP-012, `api/syscalls.md`, `external-design/capability-lease.md`, `external-design/kernel.md`, and the row of `cap_revoke` in `abi/policy.md` under *To settle before the freeze*.

### 11. The archive is the commit (D11, E-215)

- `crates/fjell-tools/src/package_release.rs`: `git archive --format=tar.gz --prefix=fjell-os-v{version}/`, from `HEAD`, takes the place of `tar` with its eight exclusions. The version is read from the `Cargo.toml` of that commit. The archive then also holds `tests/qemu/artifacts`, 139 small files that belong to the tag.
- A changed tracked file is refused. A file that git does not know is not: it cannot get in.
- The last line: *commit <hash>, tag 1.0.0*, or *commit <hash>, no tag names it*.
- The test makes a repository of its own in a folder of its own. It must not depend on what lies in yours.
- *Pages:* REL-008, KEY-015, step 5 of `releasing/release-checklist.md`, *The release archive* in `releasing/v0-release-cycle.md`.

### 12. A kind has one number (D12, E-216)

- **First, see it fail.** A test in `fjell-cap` that goes through every kind and reads its number back with `from_u8`: 22 of 26 come back as something else.
- `CapKind` in `crates/fjell-cap/src/rights.rs`: write the number beside each name, 0 to 21 in the order of today. **What the kernel answers does not change.** The four names under *Backward-compatible aliases* go. A test holds 22 to 25 free, like `the_retired_number_stays_retired` in `fjell-abi`.
- `from_u8` (line 344) is the second table. Make it from the same list, so that a new kind cannot be missing in it.
- `every_source_kind_but_endpoint_is_permission_denied` (`install.rs`, line 268) finds the kinds with `from_u8`. **It has never seen five of them.** After the repair it sees all.
- `fjell_syscall::sys_cap_inspect` returns names: a structure with `kind`, `rights` and `badge`, and not three numbers in a row. What it does with a number that it does not know is written at the call.
- Its callers are `neg-test` and `proxy-text`. Both use the rights only.
- The snapshot of the interfaces changes. Send me the line for `### Breaking`, together with that of part 10.
- *Pages:* INTERFACE-003, INTERFACE-008, the row of `CapInspect` in `api/syscalls.md`, and the row on the number of a kind in `abi/policy.md`.

## Part 2 — checks that can pass without looking

No decision is needed for these: they break rules that exist, nearly all of them [Rules for Tests and Checks](../../../docs/src/contributing/tests-and-checks.md). Each repair is shown failing first (CHECK-001).

| Where | What is wrong | Rule |
|---|---|---|
| **The kernel's memory** | **Nobody has ever tried to reach it from a program.** The pages are mapped without the right for user mode, and only a `debug_assert!` looks at it. A program reads, writes and jumps to a page of the kernel, and each attempt ends in a fault of that task and of nothing else. Do the same with its own code, which cannot be written, and with the page below its stack, where nothing is. **This is the first of this part to do** | MM-VM-001, MM-VM-003, MM-VM-004, T26, CHECK-021 |
| **What reads the disk** | **The decoders that read the disk at every boot are not fuzzed**, and three that no node uses are. Missing: `fjell_store_format::recovery::recover`, `BootControlBlock::decode` with `select_bcb_sectors`, `BootHandover::decode`, `BootInfo::from_bytes`, `chunked::Reassembler`. Each gets a target, or a reason in `fuzz/Cargo.toml`. **And something has to notice the next one:** a decoder in a library without a target fails a test, and the list of decoders is worked out from the code (CHECK-007) | CHECK-022 |
| `fjell-readiness-check` | Passes on a page without a single row. Counts a row that says both DONE and OPEN as done. Gives a wrong hint for a missing summary. Its own test returns early when the file is not there | CHECK-008, -009 |
| `fjell-abi-snapshot` | `--generate` in a folder without code writes 0 items and ends with success. `scan_produces_items_for_stable_crates` takes the empty branch, and no test calls `verify` | CHECK-009 |
| `cap-broker`, before `init` has started it | That it gives nothing then, and that nobody but `init` can start it, has no test. RFC 040 asks for the first one, and the comment of the marker `NEG:POLICY:BOOTSTRAP_GUARD` (`fjell-service-api/src/lib.rs:1385`) describes it. The test under that name shows something else: a second start is refused | BROKER-013, CHECK-021 |
| `audit_drain`, `audit_wait` | That a program without the right can neither read the trail nor wait for it has no test. RFC 039 asks for one without the capability, and RFC 054 for one whose lease is revoked | AUD-019, CHECK-021 |
| `sys_dma_alloc` | That two pages are refused has no test (RFC 036). And the rounding of the size wraps near the largest number (line 1789): a release kernel refuses it by luck, and a debug kernel stops. Use `checked_add`. **Nobody has tried a full table either** (RFC 052): the call says `NoMemory`, and the memory is unmapped and free again. That path was wrong until 0.39 (E-099), and no test found it | DMA-005, MM-PHY-008, CHECK-021 |
| `sys_mmio_map` | That a mapping of several pages which fails at a later one takes the earlier ones back has no test (RFC-v0.7.4-002) | MM-VM-011, CHECK-021 |
| `capability-topology` | Nobody counts who may restart the machine. `effective_right_holders` does it for `TASK_KILL`, and does it for `REBOOT` with one more call: `bootctl` and `neg-test`, and no other | BOOTCTL-014 |
| `fjell-service-manager`, `main.rs:571` | Prints `NEG:SVC:UNAUTHORIZED_READY_REJECTED:PASS` whenever `neg-test` reports, whatever happened | CHECK-005 |
| `neg-test`, `SVC_START_TIMEOUT` | The line says that somebody noticed a service that stays silent. `neg-test` prints it because its own silent service is still alive. The look that counts is in `service-manager` (line 591). It prints the same line, and in the last run of every profile it never did. Two lines, and a tier in which a service that is waited for stays silent | CHECK-005, CHECK-021 |
| `fjell-sig-ed25519`, `wrong_algorithm_anchor_rejected` | It makes a key with the **right** algorithm, throws the answer away and asserts nothing. `supports_ed25519_only` asks only for the one that is supported. So nothing holds the look at the algorithm in `verify` | CHECK-001 |
| `cargo xtask qemu-run`, `qemu_run.rs:1019` | A profile that expects nothing passes: *PASS (placeholder)*. The head of `negative.rs` says that this path was removed. No profile is empty today | CHECK-009 |
| `fjell-driver-virtio-net`, `virtq.rs` | `virtqueue_pop_used_frees_descriptor` asks for *more than 0 of 16 free*. That is true when nothing was freed. `avail_ring_post_wraps` looks for a 0 where a 0 stood before | CHECK-001 |
| `required_evidence.rs:932`, `rfc_evidence.rs:1781` | The first asks for *an* error in five cases, and in four of them another one is there already. The second looks for a log that is nowhere, so it says nothing about what its comment promises | CHECK-002, CHECK-004 |
| `neg-test`, `MMIO_RIGHTS` and `DMA_RIGHTS` | Show that the wrong **kind** is refused. Name them so, and show the missing right too, also for `dma_revoke` (RFC 052) | CHECK-013 |
| `fjell-lease`, `check_active` | Every use of a capability passes here. The proof and its conformance test are about `lease_usable_in_incarnation` in `fjell-abi`, and `check_active` makes the same comparison in its own words. Let it call that function. Its two errors stay as they are | CHECK-006 |
| `fjell-bootctl-model`, `b2_pending_not_confirmed` | Ignores the state that it is given (lines 196 and 311) | CHECK-003 |
| `threat-model`, `capability-topology` | An exception that is no longer needed prints a note and does not fail | CHECK-014 |
| `procedure-exercised` | Passes when it cannot read what it needs | CHECK-011 |
| `test-all` without QEMU | Says SKIP and ends with success. Give it a last line that says *not complete*, and a status that a script can see. Tell me what you would break | CHECK-011 |
| CRC-32, wherever it is | No test has a value from outside. `crc32("123456789")` is `0xcbf43926`. Two comments call the polynomial *Castagnoli*, and it is the one of IEEE 802.3 | CHECK-003 |
| Fuzz target `semantic_record_parse` | Its comment says *must round-trip*, and it ends in `let _ = decode(..)`. Its 20 pairs of seeds are the same bytes twice. Look at the other targets too: where there is an encoder, what was accepted has to come out the same | CHECK-022 |
| `fjell-summary-check` | Its status 2 can never occur. An unknown argument is ignored | CHECK-010 |
| `cargo xtask key gen`, and what signs with the key | `key gen` writes over a key that is already there, and does not ask: refuse it. Every user of the machine can read the new file: give it mode `0600`. A key that is not encrypted signs without a word: say so each time | KEY-016 |
| `fjell-config-sync`, `should_emit_report`, `should_emit_updated` | Can never be true, and `runtime_trial.rs:95` throws the answer away | CHECK-003 |
| `fjell-dtb-validate` | Reads the memory range of a board and compares it with nothing. `R3MemoryRangeMismatch` is never returned. One `virtio,mmio` device counts for three (R4), overlaps are looked for in the table of the board and only in the first 4 KiB of each device (R5), and no test makes R6 answer. Nothing on a node calls it: say so in its first lines, and leave the rest to whoever needs it | (it does less than its first lines say) |

## Part 3 — comments that say what is not so

A comment changes no code, but one that moves a line changes the line numbers in an image. **Keep the number of lines where you can.** I have already corrected 45 justifications of `unsafe` code in that way.

| File | What is wrong |
|---|---|
| `trap/syscall.rs:1100` | Says that `init` uses this call. Nobody does |
| `trap/syscall.rs:1782, 1814`, kernel `main.rs:229` | Call the limit of one page *invariant DMA-003*. DMA-003 says that revoking never waits for a device |
| kernel `main.rs:394, 531, 957` | A quarantine that does not exist, a function `unmap_user_va_for` that does not exist, and a use of the platform call that ended |
| `lease/mod.rs:112` | `QUEUE_DEPTH` is 32 |
| `fjell-arch-riscv64/src/lib.rs:3` | *All RISC-V code lives here.* The kernel has its own, and does not use this crate |
| `fjell-cap/src/rights.rs:268` | Names two rights that do not exist |
| `fjell-fleetd/src/main.rs:22`, `fjell-remote-diag-format/src/lib.rs:1` | RFC v0.8-005 should be v0.8-004 |
| `fjell-fleet-format`: `policy.rs`, `roster.rs`, `rollout.rs:116`, `tests.rs:1` | *Signed*, *verified by every node*: nobody signs or verifies. `rollout_digest` does not exist. RFC v0.8-002 should be v0.8-005 |
| `fjell-sdk/src/lib.rs:8, 138, 145` | Promises of versions that are long past |
| `fjell-semantic-toolkit/src/lib.rs:6, 15, 127, 136, 177` | `docs/src/semantic/catalog.md` does not exist, the catalogue page is written by hand, and *lands in v0.9.1* never came |
| `fjell-cap-manifest/src/lib.rs:64, 278`, `fjell-bundle-format/src/lib.rs:11, 27, 59, 279`, `fjell-fleet-sync/src/lib.rs:320`, `fjell-summary-check/src/main.rs:3, 24` | Each says that something is checked, signed or produced that is not |
| `fjell-config-sync/src/lib.rs:140` | A path that does not exist |
| `fjell-tools`: `dev.rs:11`, `key_crypto.rs` head | `HOST_SDK_API_REV` is a second copy of `fjell_sdk::SDK_API_REV`. The size is 114, not 113 |
| `fjell-consistency-check`: `rfc_evidence.rs:61`, `closed_erratum_prose.rs:56` | *Five states* (six). `ROADMAP.md` is called a chronological narrative, and is a plan |
| `fjell-service-api/src/lib.rs:1559` | `V02_RELEASE_GATE` is printed by nobody |

**And your own lists about the sources**, `r2-S*.md` and `r3-S*.md`: 516 entries. I have not checked them one by one. You wrote them with the code in front of you: repair what is wrong today, and leave out what is only a matter of taste.

**Leave out the libraries that no service uses** (`fjell-replay-cache`, `fjell-fleet-format`, `fjell-fleet-sync`, `fjell-verify-format` and the like), except where their first lines promise what they do not do. What is wrong in them [is written down](../../../docs/src/requirements/designs-not-built.md#the-libraries-that-wait). Whether they are repaired or removed is not decided.

## Part 4 — follow two guides as their reader

CHECK-023 asks for it, and no record says that anybody ever did. I wrote both of these again, so I cannot be the one. **Use nothing but the page:** no source, no earlier knowledge, and no question to me.

- **[Quick Start](../../../docs/src/tutorials/quick-start.md)**, from an empty folder to a node that you have watched and left.
- **[Recovery Guide](../../../docs/src/operations/recovery-guide.md)**, twice and from its first line: once with a store that the node refuses, and once with one that is damaged while the node runs. The prepared disks `both-mirrors-rejected` and `rejected-mirror-corrupt-record` in
  `crates/fjell-tools/src/staged_disk.rs` are these two. Answer two questions with the guide alone: what is lost, and what do you do now?

**Write down each place where you stopped, guessed, or did something that the page does not say.** Send that list with the wording that would have helped you. An empty list is an answer too, if you say who went through it and on what machine.

## Take care

- **When a rule and the code differ, ask first which one is wrong.** If you think that the rule is, stop and write to me. Do not change the rule to fit.
- A failing test has to fail for its own reason. Read the message, and put it in the request.
- `provision-dev` writes a key. Do not run it to see what it does.

## What I need back

For each criterion of the RFC, what shows it. For Part 2, the output of each check before and after. For Part 3, the list of the files only. For Part 4, the two lists. And what you found that is not in here.

## What became of your audit

| | |
|---|---|
| **Repaired in the book** | What a page said wrongly, in all three of your rounds. Many pages were written again, and are shorter |
| **In the errata register** | E-200 to E-216 |
| **In this work order** | What is wrong in the code, its tests and its comments |
| **Found with yours as the starting point** | Requirements that had been reworded to match the code. 328 design rules, 117 threats and the changelog of 66 versions that no page held any more. They are back: see [How This Documentation Is Kept](../../../docs/src/assurance/documentation-audit.md) |
| **Not taken over** | Records are not corrected: they say what was believed then. Where one could mislead, its first lines say what is current |

**Next:** RFC-0.57-011, if it is accepted.
