# RFC-0.57-012: Where the code breaks one of its own rules, the code is repaired

**Status:** Accepted — accepted 2026-12-31
**Milestone:** 0.57
**Ships in:** 0.57
**Written:** 2026-12-31, at the audit of the documentation
**Author:** architect
**Tracks:** E-202, E-203, E-204, E-206, E-209, E-211, E-212, E-213, E-214, E-215, E-216

The project owner accepted this RFC and asked that it be checked against the project's philosophy. The check changed seven decisions. The text below is the result, and [the last section](#what-the-check-changed) says what was different.

## The problem

The audit compared the code with what the project once decided, and not only the pages with the code. In eleven places the decision is right and the code does not keep it. Each has an entry in the [errata register](../ERRATA.md):

| Erratum | The rule | What the code does |
|---|---|---|
| **E-202** | Only a publisher may write into the stream that tells a person how the node is | Every program that may read the stream may also write into it |
| **E-203** | A program holds only what it uses | `devmgr` holds all five device regions, and uses none. Nearly every other program holds rights that it never uses, too |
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

**Why now.** No release is made while an erratum is open. An erratum is accepted as a limitation when its repair needs a decision or a function that does not exist yet (E-200, E-201, E-207, E-210, E-217). These eleven need neither. To carry them along would be to write down that the project knows of a rule that it breaks, and leaves it so.

## The decisions

**D1 — the stream asks who publishes (E-202).** `semantic-stream` has a table of the programs that may publish. `init` is in it. So is `sample-service`, for the demonstration only: its row goes when an image without test programs exists. The stream looks up the sender that the kernel names, as it already does for the presentations. Anybody else gets
`PUBLISH_ERR`, and the stream says on the console whom it refused, once for each program. Each publisher has a buffer of its own, so that one that begins a message does not break off the message of another.

**D2 — an endpoint has one receiver, without an exception (E-202).** Only the program that an endpoint belongs to may receive from it. Whoever wants an answer makes a **call**, and the kernel brings the answer to the caller and to nobody else.

- `sample-service` gets `CALL` on the stream's endpoint, `driver-uart` gets `SEND` on `init`'s, and `neg-test` gets `CALL` on the broker's. That is what each of them uses.
- `upgraded` calls `secure-transportd`, and `fleetd` calls `diagnosticsd`. Today they send, and then both ends receive on the same endpoint. An answer that is sent and not fetched stops the one who sent it for ever. The code has one of these: `secure-transportd` answers `CLOSE`, and `upgraded` does not listen for it. Nothing reaches it today, because no connection opens.
- `neg-test` and `sample-service` try things on each other's endpoint. Each of them receives on its own.
- The helper `answer`, which receives an answer on a shared endpoint, has no user then. It goes from the service library and from the SDK, because it invites the next service to share one again.

`capability-topology` counts the holders of the right for every endpoint, and fails for a second one.

**D3 — a program holds only what it uses (E-203).** Each right that a program is given was compared with the calls that the program makes, in its own code and in the libraries that it uses. What no call needs goes:

| Program | What goes | What stays |
|---|---|---|
| `devmgr` | All five device regions. It does no work yet | Nothing of this kind |
| `init` | Four of its five device regions, the authority over leases, and the right to ask for the state of a task | The region of the virtio devices. `init` looks there at each start for the device with which two tests ask it to leave out the text presentation ([row 62](../../docs/src/releasing/v1-limitations.md#row-62)). That goes with the test programs |
| `storaged` | The right to take DMA memory back | The right to get it |
| Every service with an endpoint of its own | Six of its seven rights there | The right to receive |
| `driver-uart` | Six of its seven rights on the endpoint of `init` | The right to send |
| `sample-service` | The rights on leases and on the stream that no test of it needs | Those that a test needs |

When one of them has more work, it gets what that work needs. **And from now on something notices:** for each right of each grant, `capability-topology` looks for a call that needs it, and fails when there is none. It names the program, the slot and the right. A right that has to stay although no call shows it is named there with its reason,
and the check also fails when that reason is gone.

**D4 — the kernel waits in the kernel (E-204).** While no task is ready, the kernel stays where it is: it waits for an interrupt, takes it there, and looks again. It returns to user mode only with a task that it has just marked as running. The two other places that fall back to *the last task* choose again
too.

**D5 — a record says what happened (E-206).** The answer to the program and the record of it come from the same place in the code, so that they cannot differ.

- A send, a receive or a call that ends in an error leaves the record `ipc.denied`, with the task, the slot, the number of the call and the error. That nothing is waiting is an answer, and not a refusal.
- When a lease is revoked, each task that is woken by it gets one such record: the slot and the call that it waited in, and the error *lease revoked*. If nobody waited, there is none.
- The calls that copy, narrow and delete a capability write their error when they fail, also when the right was missing.
- Binding a capability to a lease gets the kind that RFC-v0.7.4-003 specified for it: `0x0603`, *lease.bound*.
- **A refusal that repeats is counted, and not written each time.** A service whose capability is gone tries again for ever, and would push everything else out of the trail. The first refusal is written in full. When the same task is then refused the same thing with the same error, only the 2nd, 4th, 8th time and so on leaves a record, *refused.again*, with
  the number so far. A thousand equal refusals leave ten records. **A refusal that differs from the last one is always written.** This holds for every kind of refusal that the kernel records.

That adds two kinds to a published list and changes no other.

**D6 — what ships is tested, and not a model of it (E-209).** `crates/fjell-store-model` is removed. The recovery that ships gets a property test: for any log with any damage, the records that are used are exactly those before the first damaged one, no sector is changed, and a disk that holds something
may never be formatted. ADR-v0.6-002 gets a note that says so.

The second model that nothing compares with the code goes in the same way. `fjell-proptest` tries ten properties of capabilities, leases and messages on it, and all ten held while `cap_revoke` was broken (E-214). They are tried on `fjell-cap`, `fjell-lease` and `fjell-ipc` themselves, which are what the kernel uses.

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

**D11 — the archive of a release is its commit, and its name says so (E-215).** `package-release` lets git write the archive, from the commit that is checked out, and no longer packs the folder. The list of what to leave out goes. The command refuses when a tracked file was changed, because the person would expect the change in the archive.

**Only a release is named like one.** The archive is called `fjell-os-v{version}.tar.gz` when the tag of that version names the commit. Otherwise its name holds the short hash of the commit, and the last line says that this is not a release. A tag that names the commit and is another version is refused.

*Why not add one more name to the list?* A list of what must stay out has to know about every private file that a folder can ever hold, and it says nothing when it does not. What a commit holds, everybody can look at, and whoever has the tag can compare it with the archive.

**D12 — a number that the kernel hands out is written once (E-216).** The number that the kernel answers today for the kind of a capability is written beside the name of that kind, in `fjell-cap`. The second table goes, or is made from the same list. `sys_cap_inspect` gives a program the kind and the rights by name, and no longer three bare numbers. A number that
the library does not know is said to be unknown, and is never taken for a kind. Four names from 0.1 that were kept *for a transition* go: `DmaAlloc`, `AddressSpace`, `Frame` and `Task`. No capability has one of them, and their numbers stay free.

The kinds of an audit record have the same fault: the kernel has its own list, and `fjell-audit-format` has another one, with the names and the way back. They agree today, and once they did not (E-092). The kernel uses the published list, and its own one goes.

*Why the numbers of the kernel, and not those of the table?* What a program is told today stays what it is. Only the table was wrong, and nothing reads it. **The wrapper returns something else than before, so it is a change of a stable interface,** like D10.

**D13 — there is one way to give a capability up.** *Decided on 2027-01-01, when the project owner allowed it. Until then it was a question that this RFC left open.* `cap_delete` and `cap_drop` both give up a capability that the program holds, with the same code in the kernel, and only a test used `cap_delete`. What D10 says
about two calls named *revoke* is true of these two as well. `cap_delete` is removed: the system call 12 and the audit kind 12, whose numbers stay free.

**`cap_drop` takes over the two things that `cap_delete` did better.** For an empty slot it answers `SlotEmpty`, as every other call does, and no longer `InvalidCap`. When it is refused, it leaves a record with the error, like `cap_copy` and `cap_mint` (D5). To remove `cap_delete` and nothing else would have kept the worse one of the two:
a program would be told less, and the trail would lose a refusal that it has today. **It is a change of a stable interface,** like D10 and D12.

## What this does not do

- It does not limit how much a publisher may send (**E-210**), and does not bring the timer back (**E-200**).
- It does not make a call end when its receiver fails. That needs a decision of its own.
- **It does not keep a presentation from stopping the stream (E-217).** The check found this. A presentation that does not wait for its wake-up holds the stream, and with it whoever publishes. The answer is a message that does not wait for its receiver, which the kernel does not have. It belongs to the step of the plan in which a stuck display must not delay a decision.
- An action is still looked up in the *last* intent (ACTION-001). No action is carried out today.
- It does not record every refusal. Which other calls leave a record when they are refused, and which when they succeed, is step 1 of the plan (rows 11 and 45).
- **It does not stop a program that wants to fill the audit trail.** Counting helps against one that tries the same thing for ever. One that sends many messages, or is refused something else each time, still pushes other records out (AUD-013, row 66).

## Alternatives that were rejected

- **E-202: a second endpoint for publishing.** A program can wait on one endpoint only. With two it would have to ask each of them again and again.
- **E-202: a right to publish, held by the kernel.** The kernel would have to know what a service means by *publish*.
- **E-203: a list of the grants that a person has looked at.** That is what this RFC had first, and the list was too short.
- **E-204: to call `wfi` again until an interrupt is pending, and then return as before.** It is one line. But the kernel would still leave to a task that must not run, and rely on the interrupt arriving before its first instruction.
- **E-206: to write each refusal, and to measure how many there are.** A measurement shows the boots that went well. The program that is refused for ever is the one that matters, and none of these boots has it.
- **E-209: to correct the model.** It would be a second description of the store, and still nothing would compare the two.

## Acceptance criteria

1. In the `semantic-liar` tier a presentation tries to publish. The stream refuses it and says so, and nothing of it reaches the other presentation. Without the table of D1 the tier fails, and names the missing marker.
2. A host test lets two publishers send their parts in turn. Both messages arrive whole.
3. `capability-topology` prints how many endpoints it counted, and has no list of exceptions for receivers. It fails, and names the program, when any program gets the right to receive on the endpoint of another: tried with `driver-uart`, `sample-service`, `neg-test`, `upgraded` and `fleetd`. In the tiers that use the two channels, `upgraded` and `fleetd` get their answer as
   the result of a call.
4. The same check prints how many rights it compared with calls. It fails, and names program, slot and right, when `devmgr` or `init` gets an unused region back, `storaged` gets `DMA_REVOKE`, or `measuredd` gets `SEND` on its own endpoint although it does send through another one. It does **not** fail for the region of the virtio devices of `init`, whose call is in a
   library. A named reason that is no longer needed fails.
5. `schedule_next` has one way out, with a task whose state is `Running`. With `wfi` replaced by an instruction that does nothing, which the RISC-V specification allows, a boot and the tiers `ipc`, `uart-rx` and `task-lifecycle` still pass. The same replacement in the old code is run too, and what it shows is recorded.
6. A test reads the audit records back: one for a refused send, one for a refused receive, one for a refused try-receive and one for a refused call, each with the task, the slot, the call and the error; none for a lease that is revoked while nobody waits; one for each task that did wait. A `cap_copy` into a slot that is taken, a `cap_copy` without the right, a `cap_mint` that asks for more rights and a `cap_drop` of an empty slot leave a
   record with their error. A binding is *lease.bound*, and `auditd` prints that name.
7. **A thousand equal refusals leave ten records**, the last of which says 512. One that differs, in between, is written in full, and so is the first one of the next task that gets the same place in the task table. A host test shows it for the deciding function, and a tier for a program whose lease was revoked and that goes on receiving.
8. The property test of D6 fails when `recover` is changed to go on after a damaged record. The ten properties run on the code that ships, and each fails for a fault of its own: tried by breaking the code that it is about. No page, comment or manifest names either model as something that exists.
9. A test goes through every kind and every right in `fjell-cap`, and the manifest accepts each. `NET_SEND`, `NET_RECV` and a key that is written twice are refused, each with its own message.
10. No command, page or line of a boot offers a development key to a node. `verifyd` holds no keyring.
11. The `user-copy` tier gives the kernel four more addresses: a page that is not there, a page of the program's own code, the registers of the serial port, and a buffer that begins in a good page and ends in one that is not there. Each is refused with its own error, once while a record waits and once while none does. The next drain into a good buffer returns every record. Take out
    the look at the right for user mode, or the one at the right to write, and the tier fails.
12. A program that makes system call 13 is told `UnknownSyscall`, in a tier. No capability knows what it was derived from. The manifest refuses the right `REVOKE`. Where each number was, a line says that it is not to be used again.
13. In a folder that also holds a file that git ignores, and one that it does not know, the archive has exactly the files that `git ls-tree -r --name-only HEAD` names, with the same content. With a tracked file changed, the command refuses and names it. The same fixture with the old command shows the two files in the archive. **Only with the tag of its version on the commit is the archive named
    like a release.** Without a tag its name holds the hash, and with a tag of another version the command refuses.
14. A test goes through every kind of a capability: its number, read back, is the same kind. It fails when two numbers are exchanged in one place only. In a tier, `neg-test` asks for the kind of every sort of capability that it holds, and is told what it was given. What the kernel answers for a kind is the same number before and after. The same test exists for the kinds of an audit record, and the kernel has no list of its own.
15. The rows of the design rules that name one of the eleven say *Held*, or say what is still missing. The eleven errata are closed, each with its evidence.
16. A program that makes system call 12 is told `UnknownSyscall`, in a tier. `cap_drop` of an empty slot answers `SlotEmpty` and leaves a *cap.drop* record with that error. `cap_drop` still gives up a capability whose lease is revoked. Where the two numbers were, a line says that they are not to be used again.

## What the check changed

For each decision I asked what it keeps that should not be kept, and what a person could misunderstand (2026-12-31).

| Where | What it said first | Why that was not good enough |
|---|---|---|
| Why now | *To carry them as accepted limitations would be to leave a broken rule* | The same audit had accepted four others in that way. The difference had to be said |
| D1 | A refusal is printed once, *and then only counted* | Nobody can see that count |
| D2 | Three exceptions from *one receiver*, each with a reason | One was a test, and two were conversations that should have been calls. An exception with a reason is still an exception, and the next service would have copied it |
| D3 | `devmgr` and `init` hold too much | Nearly every program did. **My own list was too short,** and nothing would have noticed the next one. The first long list was wrong too: it said that `init` uses no region, because the call is in a library |
| D5 | Repeated refusals: *measure how many a boot writes, and tell me* | A decision that was put off. A wrong grant would have emptied the trail of everything else |
| D6 | One of the two models goes that nothing compares with the code | The other one had passed while the code was broken |
| D11 | Every archive is named like a release | A person who finds the file sees only its name |
| D12 | One of two double lists goes | The list of audit kinds has the same fault, and D5 adds two kinds to it |
| *What this does not do* | *Every program still holds seven rights on its endpoint and needs one* | The rule of D3, broken on purpose |
