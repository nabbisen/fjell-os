# RFC-0.57-012: Where the code breaks one of its own rules, the code is repaired

**Status:** Proposed
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-31, at the audit of the documentation
**Author:** architect
**Tracks:** E-202, E-203, E-204, E-206, E-209, E-211, E-212, E-213, E-214, E-215, E-216

## The problem

The audit compared the code with what the project once decided, and not only the pages with the code. In eleven places the decision is right and the code does not keep it. Each has an entry in the [errata register](../ERRATA.md):

| Erratum | The rule | What the code does |
|---|---|---|
| **E-202** | Only a publisher may write into the stream that tells a person how the node is | Every program that may read the stream may also write into it |
| **E-203** | A program holds only what it uses | `devmgr` holds all five device regions, and uses none |
| **E-204** | A task that has ended never runs again | When nothing is ready, the kernel goes back to the task that ran last, whatever has become of it |
| **E-206** | The audit trail shows who tried what they may not do | It reports refusals that did not happen, and records the real ones as a success. A capability call that failed stands there as done, and a lease binding as `cap.mint` |
| **E-209** | Nothing after a damaged record is used | A model of the store, tested on every push, demands the opposite |
| **E-211** | A manifest shows what authority a service has | It cannot name the clock, and accepts two rights that do not exist |
| **E-212** | A node without a trusted key says so, and trusts nobody | It says so, holds a key of zeros, and advises a command that changes nothing |
| **E-213** | A call that failed gives nothing that could be taken for an answer | A program that asks for audit records with an address that it may not use is told *Ok, no records* |
| **E-214** | Authority ends when its holder drops it, and when its lease is revoked | A third call says that it takes back what was derived, and leaves a part of it usable |
| **E-215** | The archive of a release is made from the tag, and holds no secret | It holds what lies in the folder, also files that git ignores. Nothing says so |
| **E-216** | What the kernel and a program must agree on is written once | The kernel answers with one number for the kind of a capability, and the library reads another kind in it |

None of them has harmed a node that anybody uses. Each of them is the kind of thing that harms one later: the next person builds on the rule, and the rule is not true.

**Why now.** No release is made while an erratum is open. All eleven repairs are small, and none needs a new idea. To carry them as accepted limitations would be to write down that the project knows of a rule that it breaks, and leaves it so.

## The decisions

**D1 — the stream asks who publishes (E-202).** `semantic-stream` has a table of the programs that may publish: `init` and `sample-service`. It looks up the sender that the kernel names, as it already does for the presentations. Anybody else gets `PUBLISH_ERR`, and the stream says on the console whom it
refused. Each publisher has a buffer of its own, so that one that begins a message does not break off the message of another.

**D2 — an endpoint has one receiver (E-202).** The right to receive goes to the program that the endpoint belongs to. `sample-service` gets `CALL` on the stream's endpoint, `driver-uart` gets `SEND` on `init`'s, and `neg-test` gets `CALL` on the broker's: that is what each of them uses. `capability-topology` counts the
holders of the right for every endpoint, and fails for a second one. Three are named there with a reason: `neg-test` on the endpoint of `sample-service`, where it receives as a test, and the two channels that have two ends (`upgraded` with `secure-transportd`, `fleetd` with `diagnosticsd`).

**D3 — who does nothing holds nothing (E-203).** `devmgr` gets no device region. `init` gets no authority over leases, because it never uses it. The comment that says that `devmgr` reads every region goes. When one of them has work, it gets what the work needs.

**D4 — the kernel waits in the kernel (E-204).** While no task is ready, the kernel stays where it is: it waits for an interrupt, takes it there, and looks again. It returns to user mode only with a task that it has just marked as running. The two other places that fall back to *the last task* choose again
too.

**D5 — a record says what happened (E-206).** A refused send, receive or call is recorded with the task, the slot that it used, and the error in `result`. When a lease is revoked, each task that is woken by it gets one record with *lease revoked*. If nobody waited, there is no record of a refusal. The calls that copy, narrow
and delete a capability write their error, too, when they fail. Binding a capability to a lease gets the kind that RFC-v0.7.4-003 specified for it, `0x0603`, *lease.bound*. That adds a kind to a published list and changes no other.

**D6 — the store itself is tested, and not a model of it (E-209).** `crates/fjell-store-model` is removed. The recovery that ships gets a property test: for any log with any damage, the records that are used are exactly those before the first damaged one, no sector is changed, and a disk that holds something
may never be formatted. ADR-v0.6-002 gets a note that says so.

**D7 — the manifest takes its names from the kernel's own list (E-211).** The names of kinds and rights come from `fjell-cap`. A kind or a right that is added there and has no name does not build, or fails a test. A key that is written twice is refused.

**D8 — a node gets a key when something checks with it, and not before (E-212).** `provision-dev`, the step that would build its key into `verifyd`, the key of zeros and the warning are removed. `verifyd` says: *holds no trusted key; verifies nothing; every request is refused*. The four rules for a first key
(KEY-011 to KEY-014) and the design of RFC-v0.17-001 stay as they are, for step 3 of the [plan](../../ROADMAP.md), which builds a real check. The command comes back with that check, and a test then shows that the key which the one makes is the key which the other uses.

*Why not simply correct the path?* I looked at what would happen then. The key would be built into `crates/fjell-kernel/prebuilt/fjell-verifyd.bin`, which is a file in the repository, and git does not ignore the key itself either. A person who follows the advice would have a changed tree, and could commit
the key, or build a release with it. And the warning would disappear although nothing on the node had become safer, because no program reads the key. That is worse than what we have. The project owner decided the same about the verification itself: it is not repaired, it is built with its caller
(RFC-0.57-002, Amendment 4).

**D9 — a wrong address is refused before anything is taken (E-213).** `audit_drain` looks at the part of the buffer that it may write, at most 2 KiB, before it reads a record. A page that is not there is `InvalidAddress`. A page that the program may not write is `PermissionDenied`. **The answer is the same whether a record is waiting or not.** So
a wrong buffer is found the first time, and not on the day when something happens. No record leaves the ring for a call that was refused.

**D10 — what is called *revoke* ends authority, and there is one of it (E-214).** The system call `cap_revoke`, the right `REVOKE` that it asks for, and the link from a capability to the one that it was derived from are removed. The numbers that they had stay free, so that an old program is told `UnknownSyscall`, and
never gets another function. A holder gives up what it derived with `cap_drop`: it chose the slots itself, and knows them. The owner of a lease ends everything that hangs on it at once. This carries out what RFC-v0.7.4-003 decided in 0.7.2, for the reason that the design of M4 gave.

*Why not simply repair it?* That would take about ten lines: when a capability is removed, what was derived from it goes to its parent. But the kernel would still keep a tree that nobody needs, and somebody who writes a service would still find two calls named *revoke*, one of which takes nothing back from anybody else. What the
broker gives to another program never had a link: it hangs on a lease. *Where a capability came from* stays readable where it always was, in the audit trail: each copy and each narrowing is recorded with its source and its target. No call and no record ever showed the link. **It is a change of a stable interface.** Before 1.0 that is [allowed](../../docs/src/abi/policy.md), and it is easier today than it will ever be again.

**D11 — the archive of a release is its commit (E-215).** `package-release` lets git write the archive, from the commit that is checked out, and no longer packs the folder. The list of what to leave out goes. The command refuses when a tracked file was changed, because the person would expect the change in the archive. Its last line
names the commit, and the tag that names it, or says that none does.

*Why not add one more name to the list?* A list of what must stay out has to know about every private file that a folder can ever hold, and it says nothing when it does not. What a commit holds, everybody can look at, and whoever has the tag can compare it with the archive.

**D12 — the kind of a capability has one number (E-216).** The number that the kernel answers today is written beside the name of each kind, in `fjell-cap`. The second table goes, or is made from the same list. `sys_cap_inspect` gives a program the kind and the rights by name, and no longer three bare numbers. A number that
the library does not know is said to be unknown, and is never taken for a kind. Four names from 0.1 that were kept *for a transition* go: `DmaAlloc`, `AddressSpace`, `Frame` and `Task`. No capability has one of them, and their numbers stay free.

*Why the numbers of the kernel, and not those of the table?* What a program is told today stays what it is. Only the table was wrong, and nothing reads it. **The wrapper returns something else than before, so it is a change of a stable interface,** like D10.

## What this does not do

- It does not limit how much a publisher may send (**E-210**), and does not bring the timer back (**E-200**).
- It does not make a call end when its receiver fails. That needs a decision of its own.
- An action is still looked up in the *last* intent (ACTION-001). No action is carried out today.
- Every program with an endpoint of its own still holds seven rights on it and needs one (row 58).
- `cap_delete` and `cap_drop` still do the same, and give two different errors for an empty slot. One of them should go before the interfaces are fixed for 1.0. [Interface Stability](../../docs/src/abi/policy.md#to-settle-before-the-freeze) lists what else has to be settled by then.

## Alternatives that were rejected

- **E-202: a second endpoint for publishing.** A program can wait on one endpoint only. With two it would have to ask each of them again and again.
- **E-202: a right to publish, held by the kernel.** The kernel would have to know what a service means by *publish*.
- **E-204: to call `wfi` again until an interrupt is pending, and then return as before.** It is one line. But the kernel would still leave to a task that must not run, and rely on the interrupt arriving before its first instruction.
- **E-209: to correct the model.** It would be a second description of the store, and still nothing would compare the two.

## Acceptance criteria

1. In the `semantic-liar` tier a presentation tries to publish. The stream refuses it and says so, and nothing of it reaches the other presentation. Without the table of D1 the tier fails, and names the missing marker.
2. A host test lets two publishers send their parts in turn. Both messages arrive whole.
3. `capability-topology` prints how many endpoints it counted. It fails, and names the program, when `driver-uart`, `sample-service` or `neg-test` gets the right to receive back, and when a named exception no longer exists.
4. No device region is granted to `devmgr`, and no authority over leases to `init`.
5. `schedule_next` has one way out, with a task whose state is `Running`. With `wfi` replaced by an instruction that does nothing, which the RISC-V specification allows, a boot and the tiers `ipc`, `uart-rx` and `task-lifecycle` still pass. The same replacement in the old code is run too, and what it shows is recorded.
6. A test reads the audit records back: one for a refused send, one for a refused receive and one for a refused call, each with the task and the error; none for a lease that is revoked while nobody waits; one for each task that did wait. A `cap_copy` into a slot that is taken, a `cap_mint` that asks for more rights and a `cap_delete` of an empty slot leave a record with their error. A binding is *lease.bound*, and `auditd` prints that name.
7. The property test of D6 fails when `recover` is changed to go on after a damaged record. No page, comment or manifest names the model as something that exists.
8. A test goes through every kind and every right in `fjell-cap`, and the manifest accepts each. `NET_SEND`, `NET_RECV` and a key that is written twice are refused, each with its own message.
9. No command, page or line of a boot offers a development key to a node. `verifyd` holds no keyring.
10. The `user-copy` tier gives the kernel four more addresses: a page that is not there, a page of the program's own code, the registers of the serial port, and a buffer that begins in a good page and ends in one that is not there. Each is refused with its own error, once while a record waits and once while none does. The next drain into a good buffer returns every record. Take out
the look at the right for user mode, or the one at the right to write, and the tier fails.
11. A program that makes system call 13 is told `UnknownSyscall`, in a tier. No capability knows what it was derived from. The manifest refuses the right `REVOKE`. Where each number was, a line says that it is not to be used again.
12. In a folder that also holds a file that git ignores, and one that it does not know, the archive has exactly the files that `git ls-tree -r --name-only HEAD` names, with the same content. With a tracked file changed, the command refuses and names it. The same fixture with the old command shows the two files in the archive.
13. A test goes through every kind: its number, read back, is the same kind. It fails when two numbers are exchanged in one place only. In a tier, `neg-test` asks for the kind of every sort of capability that it holds, and is told what it was given. What the kernel answers for a kind is the same number before and after.
14. The rows of the design rules that name one of the eleven say *Held*, or say what is still missing. The eleven errata are closed, each with its evidence.
