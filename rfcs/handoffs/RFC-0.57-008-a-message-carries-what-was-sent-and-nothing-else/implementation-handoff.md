# Developer Handoff — RFC-0.57-008

**Governing RFC:** [RFC-0.57-008](../../accepted/RFC-0.57-008-a-message-carries-what-was-sent-and-nothing-else.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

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
