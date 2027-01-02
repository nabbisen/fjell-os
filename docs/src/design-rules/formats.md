# Design Rules: Formats and Interfaces

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

What two programs, or two versions of one program, must agree on. Which interfaces will stay the same between versions is in
[Interface Stability](../abi/policy.md).

## What is stored or sent

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| FORMAT-001 | Every format that is stored or sent has a description that is generated from the code that writes it. Nobody writes one by hand (RFC-0.33-003) | **Partly held** | `every_committed_file_is_what_its_encoder_generates`, `every_format_crate_has_a_file_or_a_stated_reason`. Audit records and network descriptors have none (row 65) |
| FORMAT-002 | When the bytes of a format change, its version changes with them (RFC-0.33-003) | **Unchecked** | The test above fails when the bytes change, and asks for a new version. Whether there is one is left to the reviewer |
| FORMAT-003 | Bytes that come from another program or from a disk are decoded from the defined format. They are never read as a structure in memory (RFC-0.32-002) | **Held** | `an_arbitrary_byte_pattern_is_refused`. In a new service the review of its `unsafe` code holds it |
| FORMAT-004 | A reader refuses what it does not understand: another version, fewer or more bytes than announced (RFC-0.32-002, RFC-0.55-001) | **Held** | `fewer_bytes_than_declared_is_refused`, `trailing_bytes_are_refused`, `another_version_is_foreign` |
| FORMAT-005 | A checksum covers the encoded fields, and never the memory of a structure (RFC-0.32-002) | **Held** | `no_byte_of_the_superblock_is_indeterminate` |

## What a program calls

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| INTERFACE-001 | The interface names only system calls that the kernel answers (RFC-0.49-002) | **Held** | The `syscall-surface` check |
| INTERFACE-002 | A service makes system calls through `fjell-syscall`, and writes none by hand (RFC-0.28-002) | **Held** | `cargo xtask callsite-audit`. Tests that need the raw call are allowed by name |
| INTERFACE-003 | What the kernel and the services must agree on is written once, in a library that both use: slots, endpoints, image ids, limits (RFC-0.35-001) | **Held** | `fjell-abi` and `fjell-service-api`; the `capability-topology` check compares the slots. The kinds of capabilities are one list in `fjell-cap`, and the kinds of audit records one in `fjell-audit-format`: the kernel has none of its own (`every_kind_reads_back_as_itself`, in both) |
| INTERFACE-004 | Both sides of a conversation read its message tags from one declaration, in `fjell-service-api` (RFC-0.36-001, RFC-0.37-001) | **Unchecked** | No service declares a tag of its own today. Whether every tag must differ from every other is open (**E-083**) |
| INTERFACE-005 | Two failures that a caller must tell apart have two errors. *The table is full* is not *your share is used* (RFC-0.34-002, RFC-0.46-001) | **Held** | `every_limit_a_spawn_can_hit_has_its_own_sentence`, `five_limits_have_five_distinct_codes_and_five_distinct_messages` |
| INTERFACE-006 | A call that failed gives nothing that could be taken for an answer (RFC-0.57-008) | **Held** | Messages: `a_reply_that_is_not_a_state_or_not_understood_is_no_answer`, `a_refusal_is_not_taken_and_is_said`. `sys_audit_drain` with an address that the program may not use says why (`InvalidAddress` or `PermissionDenied`), whether a record waits or not, and takes nothing (the `user-copy` tier, four addresses, **E-213**) |
| INTERFACE-007 | The name and the description of a call say what the kernel does (RFC-0.27-002) | **Unchecked** | A reviewer |
| INTERFACE-008 | A number that once had a meaning never gets another one. It stands in the source, beside its name (RFC-v0.7.1-003, RFC-0.49-002) | **Partly held** | System calls: `the_retired_number_stays_retired`, `dma_share_111_stays_retired`. Of the others, the snapshot of the interfaces says only that something changed. Compared over all 114 releases on 2026-12-31: errors, service images, and the published kinds of stored and of audit records never changed, and rights did once, in 0.2.0. The kinds of capabilities had no number in the source and moved three times (**E-216**); each has its number beside its name now, and `the_numbers_are_the_ones_the_kernel_answers` and `the_numbers_are_the_published_ones` hold them, for capabilities and for audit records. Errors, rights and service images have no such test |
