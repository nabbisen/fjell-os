# Developer Handoff — RFC-0.57-008

**Governing RFC:** [RFC-0.57-008](../../accepted/RFC-0.57-008-a-message-carries-what-was-sent-and-nothing-else.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-30. What follows is the order as it was given, and no task any more.

Accepted by the owner on 2026-12-29. **Read Amendment 1 first**: it changes D1 and adds most of the work.

| | |
|---|---|
| **Yours** | the kernel's IPC paths, `fjell-ipc`, `fjell-syscall`, `fjell-service-api`, `fjell-sdk`, every service, the callsite audit, the tiers, the prebuilts with their repro baseline, the ABI snapshot, `abi/ipc-register-layout.md`, `sdk/writing-a-service.md` |
| **Not yours** | `rfcs/ERRATA.md`, `v1-limitations.md`, `v1-readiness.md`, `rfcs/done/`, `releases/`. Send me the wording |

## Order of work

1. **Survey, before any edit.** List every place that sends, calls, receives or replies, and mark those whose label is more than a constant of 16 bits. I found `usize::MAX` in `bootctl`, `cap-broker` and `sample-service`; `LEASE_REPLY | lease_id`; an
   epoch in `cap-broker`; and `CONFIG_GET | (len << 12)` in `configd`. Expect more. Look also at the encoded test program in `task/user_image.rs`. For each, find who reads the value on the other side.
2. **Values leave the labels (A3), with the old kernel still in place.** Each value moves to a word and each refusal gets a named label in `fjell-service-api`. Commit this alone, with the tiers it touches green.
   A refusal must not become something its caller takes for success: for each caller, say what it does with the new label.
3. **The wrappers (A3, A4, A7, D1, D2) and the kernel (A1, A2, A5, A6, D3, D4) in one commit.** Half of it is a broken tree: a kernel that counts, and replies that do not say their count.
4. **The audit (D5) and the survey of other calls (A8).**
5. **The pages.** The register layout page gets shorter.

## Take care

- `svc-timeout` uses `sys_ipc_send` to send a tag with a count of 255. A `u16` label cannot say that, so it needs a raw block of its own, allowed by name with the reason.
- Some callers mask the reply to 16 bits and others do not. After step 3 none has to. Remove the masks, so that nobody wonders what they were for.
- Criteria 2, 7 and 8 need a service that replies by hand. Put it in a test image and allow it by name in the audit.
- `CapTransferDenied` stays in the error list. Only the count changes.

## Machine cost

Run the affected profiles between steps, and one full `test-all` at the tip. The request lists each criterion with the command that shows it, and the mutation that makes it RED.

**Stop and ask me** if a protocol needs both a full four words and a value that used to be in the label.

## Review, round 1 — 2026-12-29: the kernel part is accepted; round 2 for what stands around it

I read the kernel, the wrappers, the audit and every service, ran the gates and the `ipc` tier (20 markers), and tried four mutations of my own. A1, A2, A4, A5, A6, A7 and D3 hold as they are.

**Your questions**

- **Criterion 2:** your reading is right. Two layers, each with its own RED, is the design. The kernel must not trust the replier again so that a test can fail.
- **`README.md` counts:** yes, change them when the audit's number moves.
- **Steps 3 and 4 in one commit, and the names you chose:** fine. The audit's blind spot needs no erratum of its own; I will name it when I close E-183.

**To do**

**R1 — the audit still finds a system call by how its number is spelled.** You found one spelling it could not see and added it. I put four others into `recoveryd`, and the audit passed each time:
`in("a7") SyscallNumber::IpcCall as usize`, `"li a7,22"` without the space, `in("a7") NR`, and `"li x17, 23"`. A list of spellings has no end. Turn the rule round: outside `fjell-syscall` and the kernel, **every `asm!` or `global_asm!` that contains
`ecall` is refused unless its function is allowed by name**, whatever number it carries. An allowed block whose number cannot be read is refused too, since D5 cannot be judged on it. Each of my four, and yours, becomes a test. `.S` files, if there are any, are read as well.

**R2 — label `0` means three things.** `init`'s `ipc_call` returns `0` for a call that failed, "which no protocol uses". It is used: `cap-broker` answers `0` for *yes, I now enforce*, and `cap-broker`, `configd`, `sample-service` and `storaged` answer `0` to a request
they do not know. So "it worked", "I do not know this" and "nobody answered" are the same number.

- A request a service does not know is answered `REFUSED` (or the refusal its protocol already has).
- A success has a named label. Nothing replies with a bare `0`.
- A failed call is `None`, not a label. That is `ipc_call` and `boot_control::tell` in `init`, and `ipc_call_action` in `proxy-text` and `svc-presentation-liar`, where a call that failed is printed as *"action result: not applicable"*: an answer nobody gave.
- The success tests compare with the label they expect. List each caller and what it does now.

**R3 — `init` says "M4: cap-broker Enforcing" without looking.** It throws the reply away and prints the line. With R2 the reply says it. `init` prints the line only on the named success, and otherwise says that the broker did not confirm. It is one of the lines a person reads to know that
the boundary is up. Show the other case with a mutation of the broker's answer.

**R4 — the reply probes cannot see a register the kernel did not write.** Your K1 (the kernel writes only the counted words) left `REPLY_COUNT_ZERO…` and `REPLY_COUNT_TWO…` GREEN. `sample-service` calls with four zeros, so a register left alone reads as a zero that was delivered. You avoided
this for receives with `recv_dirty`. Do the same here: the caller sends its own non-zero words, different from the replier's. K1 must turn both RED.

**R5 — a tag with bits above 31 set is refused.** `from_register` ignores the upper half, so a tag can say something that the kernel accepts and drops. If those bits get a meaning later, programs that set them by accident will already exist. They must be zero, else `MsgTooLong`, on send, call and
reply. A host test, one probe by hand, and a line on the register page.

**R6 — the masks go.** The request says that no `& 0xFFFF` on a received label is left. There are about twenty-five: `health::Ack::of` and `RestartAck::of`, `sample-service`, `neg-test`, `netd`, `secure-transportd`, `upgraded`. Also the leftovers `let tag = label;` and `let tag = tag_packed;`, and the casts `as u16`
on constants that are `u16` now. After it, clippy's `unnecessary_cast` over the services is a cheap way to look.

**R7 — labels both sides use have one definition.** `CAP_REVOKED` is public while `CAP_REVOKE`, its request, is a private constant in `cap-broker` and a second one in `neg-test`; `LEASE_REPLY` is kept twice as well. You gave the reason yourself in `ipc_probe`: two copies drift. Move them to `tags`.

**Order:** R1 alone; then R2, R3, R6 and R7 (services); then R4 and R5 (kernel and probes), with images, baseline and snapshot in the commit that changes them. Run the affected tiers between, and one full `test-all` at the tip. Do not push yet: I push when round 2 is accepted.

**Stop and ask me** if a service needs to tell *refused* from *unknown request* and its protocol has no label for it.

## Review, round 2 — 2026-12-29: accepted

R1 to R7 are done. I read every change, and ran the gates, both test suites, `repro-check --skip-build` and the `ipc` (26 markers) and `policy` (21) tiers. K1 now turns both reply probes RED. **E-183 is closed.** `init`'s unread answer is **E-187**, filed and closed.

Reporting `R3c`, a mutation that stayed GREEN, and then moving the decision to where a test can reach it, is how this should go.

**Your questions**

- `upgraded` may depend on `fjell-service-api`. One definition of a label is worth the dependency.
- The names stay.

**What I changed**

- **The audit had one more way past it.** It skipped an `ecall` that was in no block it found. A template that comes from a macro (`asm!(t!(), …)`), and a raw string that holds a quote, both passed on the tree. Now an `ecall` that is outside every block the check can read is refused.
  Test: `an_ecall_outside_every_readable_block_is_refused`, with the plain call as the control. The audit reads source text, so an instruction written as raw bytes is still not found; E-183 says so.
- The comment about unknown requests stood above the reserved-bit markers. `sys_ipc_recv`'s comment still described the old return value, and an `#[inline]` was separated from its function.

**F1 — a receive that failed is not a message. Do this next, before the rest of RFC-0.57-002.**

You found two services that turn a failed receive into label `0`. **There are seven:** `netd`, `upgraded`, `attestd`, `verifyd`, `measuredd`, `recoveryd` and `semantic-stream`. `diagnosticsd` does it for its acknowledgement (`unwrap_or(0)`). In `semantic-stream` the made-up message also carries sender `0`, which is
`init`'s image id, and counts as activity. No request is granted by it today, because no protocol uses label `0`. A failed receive should not be able to look like a message at all.

- The receive helper returns an `Option` or a `Result`. A failure has no label, no words and no sender.
- A serving loop answers nobody, says **once** on the console that its receive failed and with which error, yields, and tries again. Today such a service spins in silence, and nobody can see that it is deaf.
- A client that waits for one answer (`upgraded`, `diagnosticsd`) treats it as *no answer*, which is not the same as a wrong answer.
- Search for the pattern again yourself, in the services and the drivers, and list what you find: my list comes from one `grep`.
- Show it for one service on the running kernel, with a mutation that takes its endpoint away.
- Images, baseline and snapshot in the commit that changes them; the affected tiers, then one `test-all` at the tip.

**F2 — the CI job that failed on this RFC has no local run. Do it with F1.**

After the push, `ci-check` was red: it type-checks 22 crates for the host, `neg-test` among them, and the hand-written RISC-V probes do not compile there. No local gate runs that command, so neither of us saw it. I compile the probes for RISC-V only, and the job's own command passes.
`v0-release-cycle.md` has listed this job as *can be local* and open since 0.51. Close it: one definition of the crate list that both CI and `test-all` run, derived from the workspace and not copied, as `host-lib-tests` is. A bare-metal crate that cannot be checked for the host is left out by a reason in that
definition (`svc-timeout`, for one, fails there today). Update the job's row in the table. Show it RED by taking my `cfg` away.

**Then** RFC-0.57-002: the rest of round 2b, and round 3 (§13 of `rfcs/handoffs/RFC-0.57-002-every-page-that-says-how-a-mechanism-behaves-is-read-against-the-mechanism/implementation-handoff.md`). F1 and F2 can be one short request.

## Review, round 3 — 2026-12-30: F1 and F2 accepted; this RFC is finished

Finding the sites that were silent, and not only the ones my `grep` could see, is what F1 needed. The register entry is **E-188**, filed and closed.

**What I changed**

- **A client no longer says that it "tries again".** `upgraded`, `diagnosticsd` and `fleetd` wait for one answer through a one-shot `Listener`, whose line promises a retry that they do not make. They use `receive::answer` now: `<who>: no answer: the receive failed: <error>; it is not tried again`. Shown on the running kernel with `fleetd` receiving on an empty slot. Three images, their baseline lines and one snapshot item changed.
- **The test of "a success ends the run" tested a copy.** `received()` was compiled for tests only, and `recv` had its own reset. `recv` calls it now, and emptying it turns the test RED.
- **`fjell-svc-timeout` is checked for the host.** Its block has a `cfg`, as the wrappers in `fjell-syscall` do, and its image is unchanged. `HOST_CHECK_EXCLUDED` holds the kernel alone, which is what its own comment says it is for.
- **The row in `v1-limitations.md` was not still true.** It said that `CAP_TOOLS_EP` errors on every boot. RFC-0.37-001 installed it, and your control log has no such line.
- **`sdk/writing-a-service.md`** taught `recv_msg()`, which does not exist, and a baseline command that does not record. Both are corrected. `sdk/cookbook.md` is still yours, in round 2b.

**Take care.** `qemu-negative` boots the kernel that is already built. After `build-services`, run `cargo xtask build`, or the tier is about the previous images. My own first mutation run was.

**Next:** RFC-0.57-002, the rest of round 2b and round 3 (§13 of `rfcs/handoffs/RFC-0.57-002-every-page-that-says-how-a-mechanism-behaves-is-read-against-the-mechanism/implementation-handoff.md`), then RFC-0.57-001.
