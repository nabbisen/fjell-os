# Developer Handoff — RFC-0.57-012

**Governing RFC:** [RFC-0.57-012](../../accepted/RFC-0.57-012-where-the-code-breaks-one-of-its-own-rules-the-code-is-repaired.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The last review is [Review of 2027-01-02](#review-of-2027-01-02). The corrections it speaks of are in [Review of 2027-01-01](#review-of-2027-01-01). The rest of this page is the order as it was given.

**You can start.** The project owner accepted the RFC on 2026-12-31 and asked for a check against the project's philosophy. The check changed seven of its decisions, so read the RFC first, also if you know the proposal. [Its last section](../../accepted/RFC-0.57-012-where-the-code-breaks-one-of-its-own-rules-the-code-is-repaired.md#what-the-check-changed) says what is different and why.

Your audit of 2026-12-31 helped mine. I read both overviews, most of your lists about the documents, and every entry about a page that is still in use, and compared what they say with the code. Of your 516 entries about the sources I know the titles, and read those where the code or a test may be wrong, and not only a comment. [At the end](#what-became-of-your-audit) is what became of it.

| | |
|---|---|
| **Yours** | The code, its tests, the comments in it, `Cargo.toml`, the sentence about the model in `ci.yml`, the prebuilt images with their recorded digests. The pages named under each repair |
| **Not yours** | `rfcs/ERRATA.md`, `v1-limitations.md`, `v1-readiness.md`, `requirements-definition.md`, and the *What must be true* column of a design rule. Send me the wording. The *Today* and *Held by* columns are yours |

**One commit for each repair of Part 1, one for each of the other three parts, and one review request at the end.** A commit that changes an image also holds the rebuilt prebuilts and the recorded digests. The whole of `test-all` runs once, at the end. Before that, run the tiers that a repair touches.

## Part 1 — the eleven repairs

**A good order:** 12 first, because it leaves one list where there are two. Then 10, 4 and 5, which change the same grants, then 6 and 7. The others wait for nothing.

### 1. What ships is tested, and not a model of it (D6, E-209)

- Remove `crates/fjell-store-model`: two lists in `Cargo.toml`, the comment in `ci.yml` about where the cases of the property tests are, and the pages below.
- The property test belongs to `fjell_store_format::recovery::recover`, the function that `init` calls. Generate a log, damage it anywhere, and compare with a plain search for the first damaged record. Criterion 8 says what the test must catch.
- **The model in `crates/fjell-proptest/src/` goes too**, with `tests/harness.rs`. Its ten properties are tried on the code that the kernel uses:

| Property | What it says | Try it on |
|---|---|---|
| P1, P2, P3, P9, P10 | An old handle, a capability that was taken back, a narrower copy, the generation, a full table | `CSpace` and `require_cap` in `fjell-cap` |
| P4, P5 | What hangs on a lease that ended, and what a task owned that ended | `LeaseTable` in `fjell-lease`, with `require_cap` |
| P6, P7, P8 | The right to send, a receive with nothing there, a message that waits when its lease ends | `Endpoint` in `fjell-ipc`, with `require_cap` |

- Break the code once for each property, and show that its test fails. If one of the ten cannot be asked of this code, tell me which one and why.
- `tests/regressions.rs` keeps four sequences for the model. Try them on the shipped code as well. `tests/verus_lemma_properties.rs` already runs on it and stays. So does the crate, because CI, `test-all` and a check name it.
- *Pages:* `assurance/property-tests.md`, `architecture/overview.md`, the *As built* notes of ADR-v0.6-001 and ADR-v0.6-002, STORE-004, CHECK-003.

### 2. The manifest takes its names from `fjell-cap` (D7, E-211)

- `known_cap_kind` and `known_right` in `crates/fjell-cap-manifest/src/lib.rs` are lists that somebody typed. Let `fjell-cap` say its own names, in a `match` without a catch-all arm, so that a new kind does not compile without one.
- **Rights are bits, and no compiler counts them.** A test has to go through all bits that `fjell-cap` defines and find a name for each.
- *Pages:* two notes in `sdk/cap-manifest.md` go. The example there names the clock then.

### 3. No key before something checks with it (D8, E-212)

- `crates/fjell-tools/src/provision.rs`, its two entries in `main.rs` and the one in `cli.rs` go. So does `crates/services/fjell-verifyd/build.rs`, as far as it is about the key, and the keyring and the provider registry in `verifyd`.
- The regression test in `tools/fjell-consistency-check/src/xtask_help.rs` (line 160) uses the last line of the real help, which is this command. Give it a text of its own.
- `verifyd` prints one line: *holds no trusted key; verifies nothing; every request is refused*. Look which profiles expect the old one.
- *Pages:* KEY-011 to KEY-013, `external-design/security-trust.md`, and what `git grep provision-dev` finds outside records.

### 4. A program holds only what it uses (D3, E-203)

| Where | What goes |
|---|---|
| `task/spawn.rs`, the arm `DEVMGR` (line 487) | The arm. The comment above it (from line 460) says that `devmgr` reads every region, and gives the two virtio drivers regions that they do not have |
| `task/spawn.rs`, slot 0 from the table `ep_obj` (line 380) | Everything but `RECV`. `driver-uart` gets `SEND` and nothing else. `neg-test` and `sample-service` keep what a test of theirs needs: the one copies, narrows and inspects this capability, and the other copies it |
| `task/spawn.rs`, slot 2 of `storaged` (line 670) | `DMA_REVOKE`. Only `neg-test` takes DMA memory back |
| `task/spawn.rs`, slots 1 and 3 of `sample-service` (lines 800 and 1109) | On leases `LEASE_INSPECT`, `COPY` and `MINT`. On the stream everything but `CALL` |
| Kernel `main.rs`, slots 31 to 35 of `init` (line 1680) | Four of the five regions. Region 3, the virtio devices, stays in slot 34 |
| Kernel `main.rs`, slot 30 of `init` (line 1427) | All of it, with `INIT_SLOT_LEASE_ADMIN` in `fjell-init/src/main.rs` |
| Kernel `main.rs`, slot 29 of `init` (line 1419) | `TASK_STATUS` |

- **`init` does use one region.** I first wrote that it uses none, and that was wrong: the call is in a library (`has_virtio_device`, called in `fjell-init/src/main.rs`, line 543). The comment on that library (`fjell-service-api/src/lib.rs`, line 1729) says that the look *adds no authority*. After this repair it does: `init` holds the
  region for this look and for nothing else. Say so there.
- **Then the check**, in `tools/fjell-consistency-check/src/capability_topology.rs`. `grant_sites` reads every grant already, and `named_rights` its rights. The other half is new: for each right, a call that needs it, **through that slot**, in the code of the program or in a library that it uses. What it cannot work out is a failure,
  as everywhere in this check.
- These rights stay although no call shows them, each with its reason: `SEND` in slot 20, which every service is given alike (RFC-0.28-001); what the broker hands out (slot 40); the slots of `neg-test` that exist to be refused (9, 15, 26, 44 to 47); the demonstration capability of `proxy-text` (slot 2). **One that is no longer needed fails** (CHECK-014). If you
  find another one that has to stay, tell me before you add it.
- **How I found the table above:** two scripts in `.git-exclude/documentation-audit-2026-12-31/prototypes/`. `closure.py` lists the system calls that each program reaches, also through libraries, and `slot0.py` the slot through which it sends, calls and receives. They look for text. Take them as cases to compare with, and not as a design.
- *Pages:* BOOT-INV-006, DEV-002, DEV-003, and every page that says that `devmgr` or `init` can reach a device.

### 5. One receiver for each endpoint (D2, E-202)

**Without an exception.** Two conversations become calls, and in the tests each side receives on its own endpoint.

| Endpoint | Who may receive there today, and should not | What it gets |
|---|---|---|
| 5, `cap-broker` | `neg-test`, slot 3 (`spawn.rs`, line 823) | `CALL` |
| 6, `sample-service` | `neg-test`, slot 7 (line 749). Its tests do receive there | `CALL` and `SEND` |
| 7, `semantic-stream` | `sample-service`, slot 3 (line 1109) | `CALL` |
| 9, `init`, the serial input | `driver-uart`, by its arm in `ep_obj` (line 346) | A grant of its own in slot 0, with `SEND` |
| 17, `secure-transportd` | `upgraded`, slot 6 (line 1523) | `CALL`. `secure-transportd` keeps `RECV` |
| 19, `diagnosticsd` | `fleetd`, slot 1 (line 1348) | `CALL`. `diagnosticsd` keeps `RECV` |

- **The two conversations.** `upgraded` (`send_sxt` and `recv_sxt`), `fleetd` (line 110) and `push_bundle` in `diagnosticsd` (line 240) make a call wherever they send and then receive today, also for `CLOSE`. The other side answers with a reply wherever it uses `send_tag`. **What it does not know it answers with `REFUSED`:** a caller whom nobody
  answers never comes back.
- **`fleetd` prints a number that nobody sends it.** *bundle ready (audit_event_count=0)* reads a word that `diagnosticsd` leaves empty, and a bundle holds no audit records at all. The number goes: from the line, from `remote-diag.toml`, and from the comment in `fjell-service-api/src/lib.rs` (line 1590). The comments of `PUSH_ACK` and `PUSH_FAULT` promise a word as well.
- **The conversation of the tests.** `sample-service` gets `SEND`, `CALL` and `COPY` on endpoint 23, which is `neg-test`'s own, in slot 2, which is free. It uses that slot for the probes (lines 57, 99, 107, 118, 125), the announcement (360), the call back (402, so `lease_and_bound_copy` has to be told what it copies) and the call for the
  try-receive test (432). `neg-test` then receives on its slot 0 and no longer on slot 7 (`main.rs`, lines 481, 942 and 1081; `ipc_probe.rs`, lines 146 and 165). `sample-service` sends only what `neg-test` has just asked for. Keep it so: other tests of `neg-test` expect that nothing waits on its own endpoint.
- `receive::answer` (`fjell-service-api/src/receive.rs`, line 89) has no user then. It goes, also from the SDK (`fjell-sdk/src/lib.rs`, line 111), from `sdk/overview.md` and from the snapshot.
- Two constants go, `UPDATE_CHANNEL_RIGHTS` and `DIAGNOSTICSD_TOOLS_RIGHTS`, and three comments that call the channels bidirectional: `fjell-abi/src/service.rs` (lines 276 and 334) and `object_zero.rs` (line 40).
- `capability-topology` counts who holds `RECV`, for each endpoint. Today it reads the rights of the grants, and not **which endpoint** each is for. Most say it with a number or a constant. Two take it from a table (`ep_obj`, and `e.object` of `BROKERED_ENDPOINTS`), and one from the variable of a loop. The check works out each of them, or fails and names the one that
  it cannot. Its rule that slot 0 is filled only by an `ep_obj` arm has to learn about the driver.
- *Pages:* IPC-INV-006, IPC-INV-007.

### 6. The stream asks who publishes (D1, E-202)

- `semantic-stream` has one `Reassembler` for everybody (line 330), and the three `PUBLISH_*` arms do not look at the sender. Put a table next to `PRESENTATIONS`, and what decides into `crates/fjell-semantic-fanout`, where the host can test it.
- **A refusal is printed once for each program.** Otherwise a program that is refused can fill the console through the stream.
- The row of `sample-service` in the table says that it is a demonstration and goes with the test programs (row 62 of Known Limitations).
- `svc-presentation-liar` tries to publish. **The stream prints the marker**, and not the liar: a line that says PASS comes from the program that decided (CHECK-005). `semantic-liar.toml` asks for it.
- *Pages:* SEM-001, CHUNK-003, POLICY-M5-001, `external-design/abdd-semantic.md`.

### 7. A record says what happened (D5, E-206)

**One place answers the program and writes the record.** In `cap/syscall.rs` the two stand beside each other today, and in many branches one of them is missing. Let the work of each call end in a result, and let one function turn that result into both. `refuse_cap_install` in the same file shows how the error becomes the result of a record.

| What happens | The record |
|---|---|
| A send, a receive, a try-receive or a call ends in an error other than `WouldBlock` | `ipc.denied` (24). arg0 = the slot of the handle, arg1 = the number of the system call, result = the error. A tag that is malformed and a queue that is full are among them. Today arg0 is the task, which the record names anyway, and the result is 0 |
| A task is woken because a lease was revoked | The same record. `task` = the one that is woken, arg0 and arg1 = the slot and the call that it waited in, result = `LeaseRevoked` |
| `cap_copy`, `cap_mint` or `cap_delete` fails | Its own record, with the error. **Also when the right was missing:** today they return before they write it |
| A capability is bound to a lease | `lease.bound` (`0x0603`). arg0 = the lease, arg1 = the slot, as in `lease.bind_rejected`. Today's `cap.mint` has them the other way round |
| A refusal repeats | `refused.again` (**25**, which is free). arg0 = the kind of the refusal, arg1 = how many times so far, result = the error |

- **A revoked lease is looked up twice, and that is where the false records come from.** `LeaseTable::revoke` in `lease/mod.rs` wakes everybody who waits. Then `dispatch_lease_revoke` calls `cancel_blocked_ipc_for_lease`, which finds nobody and writes its record all the same. **The second one goes.** *One trap:* the first one works out the old epoch as *new minus 1*. For a
  lease at its last epoch that is wrong, because the epoch does not move any more, and there only the second one finds the waiting tasks. So `Revoked` has to say which epoch ended, and a host test asks at `u32::MAX`. The record of the revocation comes first, and then those of the tasks.
- **What a waiting task waits in.** Its state says only `Blocked(ReservedForIpc)`. Let it say the call and the slot (`BlockReason` in `fjell-task`). You cannot take them from its registers: for a sender and a caller the handle is overwritten when it begins to wait.
- **Counting.** For each place in the task table the kernel keeps the last refusal (kind, arguments, error) and how often it came. An equal one is written at the 2nd, 4th, 8th time and so on. A different one is written in full, and starts again. A success changes nothing. `forget` clears it for the next task in that place. What decides is a function that knows
  nothing of the ring, so that the host can test it. It stands before every refusal that is recorded: unknown calls, bindings, installations and revocations of leases too.
- **To compare with:** a boot of today has 284 `ipc.denied`. 283 stand beside the revocation of a lease, whether anybody waited or not. **One is real,** a call of `neg-test` without the right, and it says that it worked. `neg-test` also makes about 560 unknown calls, each with another number, so each of them stays.
- A reply that answers nobody leaves no record today, and none after this.
- *Pages:* AUD-005, AUD-021, row 45 of Known Limitations, `external-design/audit-observability.md`.

### 8. The kernel waits in the kernel (D4, E-204)

- `schedule_next` in `trap/dispatch.rs`. A loop around `choose_next`: when only the idle task is left, wait until `sip & sie` is not 0, take that interrupt here, count it (`note_trap`), wake `auditd` if it is owed (`deliver_audit_wake`), and choose again. The other two `return current_tf` choose again as well.
- **`handle_external_interrupt` and `handle_timer` borrow the kernel state themselves.** Do not hold `table` or `sched` across them. Borrow again in every round.
- **The console is not a reason to wake.** `sie` holds only what the kernel has asked for. Wait for what is pending *and* enabled, or the loop will turn without end on an interrupt that nobody wants.
- **A tick of the timer that is taken in the loop leaves two notes behind**, `TIMER_PREEMPTED` and `request_yield()` (`handle_timer`, line 136). The next task that begins to wait would then be marked as ready by `take_yield()` (line 352). Take both back before you choose again. The timer is off today (E-200), so **no test will show you
  this one**.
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
- What goes: `SyscallNumber::CapRevoke`, the wrapper in `fjell-syscall`, `sys_cap_revoke` in `cap/syscall.rs`, both arms in `trap/syscall.rs` (lines 26 and 424), `CSpace::revoke` with `is_descendant_of`, the field `parent` and the argument of `derive` that fills it, `CapRights::REVOKE`, the audit kind, and the right in the four grants
  of `spawn.rs` (lines 388, 762, 836, 1123).
- **The numbers stay free:** call 13, bit 9, audit kind 13. One line where each of them was says so.
- `neg-test`: `test_cap_revoke_without_right` and the `REVOKE` case of the table at line 2437 go. One call with the number 13 comes instead, and is told `UnknownSyscall`.
- The head of `cspace.rs` (CAP-B) and the comment above `copy` describe the tree.
- The snapshot of the interfaces changes. Send me the line for `### Breaking` in the changelog.
- *Pages:* CAP-012, `api/syscalls.md`, `external-design/capability-lease.md`, `external-design/kernel.md`, and the row of `cap_revoke` in `abi/policy.md` under *To settle before the freeze*.

### 11. The archive is the commit (D11, E-215)

- `crates/fjell-tools/src/package_release.rs`: `git archive --format=tar.gz --prefix=fjell-os-v{version}/`, from `HEAD`, takes the place of `tar` with its eight exclusions. The version is read from the `Cargo.toml` of that commit. The archive then also holds `tests/qemu/artifacts`, 139 small files that belong to the tag.
- A changed tracked file is refused. A file that git does not know is not: it cannot get in.
- **Only a release is named like one.** The person who finds the file sees nothing but its name:

| The commit that is checked out | The name | The last line |
|---|---|---|
| has the tag of its version | `fjell-os-v{version}.tar.gz` | commit, tag |
| has no tag | the short hash instead of the version | commit, and *this is not a release* |
| has only the tag of another version | none: refused, and the tag is named | |

- The folder in the archive has the same name as the archive.
- The test makes a repository of its own in a folder of its own. It must not depend on what lies in yours.
- *Pages:* REL-008, KEY-015, step 5 of `releasing/release-checklist.md` and *The release archive* in `releasing/v0-release-cycle.md`, both also for the name.

### 12. A kind has one number (D12, E-216)

- **First, see it fail.** A test in `fjell-cap` that goes through every kind and reads its number back with `from_u8`: 22 of 26 come back as something else.
- `CapKind` in `crates/fjell-cap/src/rights.rs`: write the number beside each name, 0 to 21 in the order of today. **What the kernel answers does not change.** The four names under *Backward-compatible aliases* go. A test holds 22 to 25 free, like `the_retired_number_stays_retired` in `fjell-abi`.
- `from_u8` (line 344) is the second table. Make it from the same list, so that a new kind cannot be missing in it.
- `every_source_kind_but_endpoint_is_permission_denied` (`install.rs`, line 268) finds the kinds with `from_u8`. **It has never seen five of them.** After the repair it sees all.
- `fjell_syscall::sys_cap_inspect` returns names: a structure with `kind`, `rights` and `badge`, and not three numbers in a row. What it does with a number that it does not know is written at the call.
- Its callers are `neg-test` and `proxy-text`. Both use the rights only.
- The snapshot of the interfaces changes. Send me the line for `### Breaking`, together with that of repair 10.
- **The kinds of an audit record have the same fault.** `AuditKindInternal` in `audit/ring.rs` goes, and the kernel uses `fjell_audit_format::AuditKind`. The number, the name and the way back from the number come from one list there. A test takes every kind through `from_u16` and `label`. Repair 7 then adds two kinds to it.
- *Pages:* INTERFACE-003, INTERFACE-008, AUD-015, the row of `CapInspect` in `api/syscalls.md`, and the row on the number of a kind in `abi/policy.md`.

### 13. One way to give a capability up (D13)

*The owner allowed it on 2027-01-01. Until then this place said that you should wait.*

**What goes:**

- system call 12 and audit kind 12. Both numbers stay free, each with a line that says so, and `the_retired_number_stays_retired` in `fjell-abi` holds the first one
- the wrapper in `fjell-syscall`, `sys_cap_delete` in the kernel, both arms in `trap/syscall.rs`, and `CSpace::delete`. The host tests and the property test that call it use `enforcement::cap_drop`
- the comments that compare the two calls

**What `cap_drop` does then that it does not do today:**

- For an empty slot it answers `SlotEmpty`, as every other call does. `CapError::Dropped` has no other source, so it goes, and `CapError::EmptySlot` takes its place.
- It ends in `conclude_cap`, like `cap_copy` and `cap_mint`. So a refusal leaves a *cap.drop* record with its error.

**Tests:** in `neg-test`, a program that makes call 12 is told `UnknownSyscall`. The scenarios that used `sys_cap_delete` use `sys_cap_drop`: the capability whose lease is revoked, the empty slot, and the refusal in the audit trail. The marker that holds the name `CAP_DELETE` gets the right one. See each of them fail first.

- *Pages:* `abi/policy.md` (the row goes), `api/syscalls.md`, `external-design/capability-lease.md`, `external-design/kernel.md`, `external-design/audit-observability.md`
- The snapshot of the interfaces changes. Send me the line for `### Breaking`.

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
| `fjell-service-api/src/lib.rs`, the module `presentation`, and `fjell-semantic-stream/src/main.rs:383` | *The stream never sends to a presentation.* It does so once, to wake it, and then it waits until the presentation takes the message (E-217) |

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

**Next:** RFC-0.57-011.

## Review of 2027-01-01

**Your sixteen commits are accepted and on `main`.** Ten of the eleven errata are closed. I read the code of every repair, gave eight rights back one at a time and saw the check name each, broke the shipped libraries in five places, and compared 191 files of Part 3
without their comments: the code is the same, but for three files that the commit names. Your request said what was *not* shown, and that made the review possible.

### Correction 1: the tests reach the wait (criterion 5, E-204)

**`service-manager` is not what keeps the machine busy.** Its loop calls `sys_yield` once, and then `recv`, which blocks. The program that yields for ever is `svc-timeout`, which `neg-test` starts in every boot. I changed one line of it in a scratch copy, so that it exits after
it has printed its result. Then `uart-rx`, `ipc` and `task-lifecycle` pass, and each of them reaches the wait, without any change to the kernel.

With that line, and `nop` in place of `wfi` in `arch/riscv64/asm.rs`, tier `uart-rx`:

| Kernel | Result of the tier | `auditd: audit wait error` in the log |
|---|---|---|
| Yours | PASS | 0 |
| The old `dispatch.rs` (`81e735a2`) | **PASS** | **962,024** |

So the old fault is easy to see, and no test looks. Please do this:

1. **`svc-timeout` exits** when its probe has an answer that ends the test, the expected one or a wrong one. Until then it goes on as today: the `task-lifecycle` scenario needs one that runs, and its lease is not revoked there.
2. **`auditd: audit wait error` and `auditd: drain error` go into `FORBIDDEN_EVERYWHERE`.** None of the 44 logs under `tests/qemu/artifacts` holds either.
3. **The kernel says once, at its first wait, that nothing is ready and that it waits for an interrupt.** Without this line, the next program that never rests would take the coverage away again, and nobody would see it. That is how it was lost this time.
4. **A tier `uart-rx-idle`,** as you had it for a moment: the byte is typed after that line, and the driver gets it. It shows that the kernel takes an interrupt while it waits. `crates/fjell-os/README.md` says how many tiers there are.
5. **Run criterion 5 again,** with the old and the new `dispatch.rs`, and no change that parks a task. The old one has to fail, and by the line of step 2.
6. `internals/task-model.md` and the *Today* cell of TASK-005 blame `service-manager`. Say what is so. TASK-005 is *Held* then, if you can name what would notice.

### Correction 2: a record from another place (D6)

The property test of `recover` stays green when the check of the sequence number is removed from `next_record`. A test in the library fails (`records_out_of_sequence_are_refused`), so nothing is open on a node. But the property says *any damage*, and its generator never
puts a whole, valid record where another one belongs. Add that kind of damage, and show that the property then fails without the check.

### Correction 3: the test of the wrong buffers fails now and then (D9)

*Added on the same day, after the full CI run.* On your last commit the tiers `audit` and `boot-control` failed with `NEG:HARNESS:WRONG_ERROR`, and one run later, with the same program code, they passed. **The kernel is right; the test is not.** `test_user_copy_wrong_buffers` makes
a hundred records and expects the newest to be in the ring. When `auditd` is behind, the ring is already full, and a full ring drops the **newest** record. So the record was never in it, and the test says *NOT kept*. Both logs show a loss just before (143 and 153 records).

I made it happen each time, in a scratch copy, with 300 refused calls before the first case. Tier `audit`:

| The test | Result |
|---|---|
| As it is | FAIL, with the same lines as in CI |
| With `drain_until_empty` before the hundred probes | PASS |

1. **Empty the ring before the probes, in each of the four cases.** Correct the comment above the test too: it says why the newest record is there, and that reason does not hold in a ring that is full.
2. **The line for a failure must not hold the marker for a pass.** Today it prints `NEG:USER_COPY:UNMAPPED_PAGE_REJECTED:PASS: what the kernel answered …`. Name the case in another way.

`miri` was red as well, and I have repaired that: two tests that compare the fuzz seeds read files, and Miri opens none. They are left out under Miri only. A push does not run `miri` and `fuzz-run`: only the full run does (`gh workflow run ci.yml --ref <branch>`).
*Corrected on 2027-01-02: for work that is not reviewed yet I start it, because you push only what is approved.*

### What you asked me

| | |
|---|---|
| **AUD-022** | Taken, as *Partly held*: a program that takes turns between two refusals is written in full each time. That is a limit of my D5, and belongs to the protection against floods in 0.58 |
| **SEM-001, POLICY-M5-001** | They stay as they are, and *Partly held* is right. The rule is the better one. What we have is a table in a service |
| **A start timeout** | You were right not to build it. It is row 69 of the limitations |
| **`SERVICE_READY` with a claim** | Right: the rule stood in RFC 058, and the code printed a PASS for nothing. No answer is sent |
| **`SEND` in slot 20 for everybody** | My order said so, and it stays for 0.57. Row 58 says it. 0.58 asks whether only those who report should hold it |
| `arg0` is the slot in `ipc.denied`, and the handle in the capability records | Stays. A record that exists keeps its shape |
| `0xFFFF` for a refused reply; `PermissionDenied` for the serial port; `InvalidArg` for null; `NotSupported` for an unknown kind; bit 9 outside `ALL_DEFINED`; the two entries more in `KEPT`; slot 2 of `sample-service` unbound; a refused publisher said once | All stay |
| `test-all` ends with 3 after a skip that nobody asked for | Right |

**Not now.** These go to the plan of 0.58, so leave them: a program is woken at another priority than it runs at; nothing compares the slots 20 to 22 with the grants; `consistency-check --help` ends with 1; `trust_report.rs` holds numbers that somebody typed; the decoders inside programs.

### New: `cap_delete` goes

The owner has allowed it. [Repair 13](#13-one-way-to-give-a-capability-up-d13) says what to do, and it is not only a removal: `cap_drop` takes over what `cap_delete` did better.

### The order

**Correction 3 comes first, in a commit of its own, and is pushed when it is green.** Until then any tier that starts `neg-test` can fail by chance, and `main` is red: three of the last four CI runs were. Then corrections 1 and 2, then repair 13.

### The folder `.git-exclude/tmp/`

The owner allows you and me to delete files there. Delete what you made and no longer need. **Never empty the folder as a whole:** `logo-260828` holds the only originals of the logo, and the folders `cut-*`, `e*`, `m1` to `m3` and `verus` are evidence that records name.

**What I need back:** the two runs of step 5, the run without the check of correction 2, tier `audit` with a ring that is full (correction 3), for repair 13 the tests failing first and the line for `### Breaking`, one run of `test-all`, and the number of the full CI run. You do not have to wait for the review of these before you begin with the next order.

**Next:** [RFC-0.57-011](../RFC-0.57-011-a-requirement-cannot-be-lost-or-reworded-unseen/implementation-handoff.md).

## Review of 2027-01-02

**The three corrections and repair 13 are accepted.** E-204 is closed, and with it all eleven errata. I read the four commits, and the log of `uart-rx-idle`: the kernel waits at the end of the boot, and the byte is the next thing that happens. Your control with the old `dispatch.rs` and the real `wfi` was the most useful line of the request.

### One thing to do first: a call that is gone may still be cited

**The gate is wrong, and not the citation.** RFC-0.47-001 was released with `syscall:CapDelete`, and that was true. A released document is not edited because something changed later. But the gate must not simply let a missing name pass, because then a misspelled one passes too. So it has to know which calls are gone:

1. `tests/syscall/expected.toml` gets a list: `retired = ["12 CapDelete", "13 CapRevoke", "111 DmaShare", "120 Reboot"]`. Its parser refuses an entry that is not a number and a name, and a number or a name that is there twice.
2. **`syscall-surface` fails when a declared call has a number or a name from that list**, and says which. Until now this was a comment in the file, and one test for each number.
3. **`rfc-evidence` accepts a retired name only in an RFC that says `Implemented`.** An RFC that is not finished cannot rest on a call that is gone. The PASS line names each such citation, so that a reader sees that this evidence speaks of the past.
4. Show each of these failing: a retired number that is declared again, a retired name under another number, a citation of a name that is in neither list, and a citation of `CapDelete` in an `Accepted` RFC.

`syscall:CapDelete` stays in RFC-0.47-001.

### Then push

When `consistency-check --all` is green, **push `main`, with this commit in it.** Everything on it is accepted. Then start the full run (`gh workflow run ci.yml --ref main`), read it to the end, and begin with [RFC-0.57-011](../RFC-0.57-011-a-requirement-cannot-be-lost-or-reworded-unseen/implementation-handoff.md). You do not have to wait for me in between. I review the gate together with that RFC.

### What I changed

| Where | What |
|---|---|
| **TASK-005** | *Partly held* again. You asked whether *Held* claims too much, and it does. I put your new line into the old `dispatch.rs` and left `wfi` as it is: **it passes all four tiers, `uart-rx-idle` too.** So nothing permanent would notice if the old way out came back. A tier with a kernel whose `wfi` returns at once would, and that goes to the plan of 0.58 |
| `FORBIDDEN_EVERYWHERE` | The two new entries stood between the comment of `svc-fault` and its entry |
| `cap_drop_empty_slot_returns_dropped_error` | Has a name that says what it tests. The error in the old one is gone |

### What you asked me

| | |
|---|---|
| `uart-rx-idle` ends at the driver, and not at `init` | Right, and the header of the profile says why |
| The line for `### Breaking` | Taken. It goes into the changelog at the cut |
| A branch for the full run | You were right not to push one: you push what is approved. For work that is not reviewed yet I push the branch myself, as I did for this one, so the full run is part of my review |

### The gate is accepted (`42557a22`)

*Added later on 2027-01-02.* All four refusals are there, and each has a test that fails for its own reason. I closed one gap myself: `rfc promote` asked with the status that the RFC *will* have, so an RFC could still become `Implemented` today with a call that is already gone. Now it refuses, and only an RFC that was released while the call existed keeps
such a citation. **Nothing is left to do here. RFC-0.57-011 is next.**
