# Property Tests and Fuzzing

**Read against the tree at:** 0.57

What is tried with random input, and **whether that is the code that ships or a model of it**. A test of a model shows that the idea is sound. It does not show that the code follows the idea.

## Property tests

Each test makes random input many times and checks that something always holds.

| Test | What runs | What must hold | Cases |
|---|---|---|---|
| `crates/fjell-proptest/tests/verus_lemma_properties.rs` | **The code that ships**: rights, leases, the boot-control decision and its encoding | What the [proofs](./proofs/proof-gate-policy.md) say of the same functions. A block that is written reads back the same, and one changed bit is refused | 256 |
| `crates/fjell-bootctl-model/tests/refines.rs` | **The code that ships, beside a model** | After each step both say the same about both slots | 4,000 |
| `crates/fjell-proptest/tests/harness.rs` | **The code that ships**: `fjell-cap`, `fjell-lease`, `fjell-ipc`. The test drives the real `CSpace`, `LeaseTable` and `Endpoint` and asks the answers of `require_cap`, `cap_drop`, `mint`, `copy` and `cancel_by_lease` | Ten properties: a taken-back handle is never accepted again; a narrower copy holds no more than its source; an ended lease refuses every capability under it, and no other; a task that ends ends its leases; a send needs the right; a receive gets what was sent, in order; a message that waits goes with its lease; a generation only goes up; the table holds 64 and no more | 1,000 |
| `crates/fjell-proptest/tests/store_recovery.rs` | **The code that ships**: `fjell_store_format::recovery::recover`, the function that `init` calls | Of any damage anywhere in the log (flipped bytes, **and a whole, valid record with another sequence number written over the record of its place**), the records that are used are exactly those before the first damaged one ([STORE-004](../design-rules/storage.md)); no sector is changed; a disk that holds something is never formatted | 1,000 and 2,000 |
| `crates/fjell-bootctl-model/src/lib.rs` | That model | Six properties of a system with two slots | 1,000 |

```bash
cargo test --release -p fjell-proptest -p fjell-bootctl-model
```

`cargo xtask test-all` and CI run all of them. When one fails, `proptest` keeps the input in a `*.proptest-regressions` file beside the test and tries it first the next time. Commit that file with the repair. An input that must never fail again is written as an ordinary test, as in `crates/fjell-proptest/tests/regressions.rs`.

**One thing in the ten is not the kernel's own composition.** `sys_ipc_send` checks the capability and then calls `Endpoint::send`; it lives in `fjell-kernel` and does not run on the host. Property 6 makes the same two calls in the same order (`World::send_through` in `crates/fjell-proptest/src/world.rs`). The test shows that each call does what it is for. It does not show that the kernel calls them in that order, which [the emulator tests](../internals/qemu-tests.md) do.

**There is no model in `fjell-proptest`, and none may be added** (RFC-0.57-012 D6). The two models that it held or stood beside until 0.56 said what the code *should* do, and nothing compared them with the code: one of them used the records after a damaged one, which [STORE-004](../design-rules/storage.md) forbids (Errata E-209). Each property now has been seen to fail on a fault put into the code that it is about.

**Where the shipped kernel and store are tested:** the kernel, by its own unit tests and [in the emulator](../internals/qemu-tests.md). The recovery of the store, by the tests in `crates/formats/fjell-store-format/src/recovery.rs`, which damage a disk in ways
that somebody chose, and by `tests/store_recovery.rs` above, which damages it in ways that nobody chose.

## Fuzzing

A fuzzer changes bytes until a decoder crashes. The targets are in `fuzz/fuzz_targets/`:

| Target | What decodes the bytes | Does it run on a node? |
|---|---|---|
| `semantic_envelope_wire_decode` | The messages of the semantic stream | **Yes**, in each presentation and in `semantic-stream` |
| `audit_record_parse` | One audit record | **Yes**, in `auditd` |
| `dtb_validate` | The device tree: the check of its header, and a validator of the whole | **The header check does**, in the kernel at every boot. Nothing calls the validator |
| `semantic_record_parse` | One entry of the semantic catalog | No |
| `revocation_record_parse` | The revocation of a key | No |
| `cap_manifest_parse` | A capability manifest | No, only in the tool on the host |
| `store_recover` | The state store: both superblocks and the log (`recover`, which calls the superblock and record-header decoders) | **Yes**, in `init` at every boot |
| `bootctl_block_decode` | The boot-control block, and the choice between two sectors (`select_bcb_sectors`) | **Yes**, in `init` at every boot |
| `boot_handover_decode` | The message from `init` to `bootctl` at the start | **Yes**, in `bootctl` |
| `boot_info_from_bytes` | The record from the kernel to `init` at the start | **Yes**, in `init` |
| `chunked_reassembler` | What puts the parts of a long message together (`chunked::Reassembler`) | **Yes**, in each service that receives one |

| When | What |
|---|---|
| Every push | Builds all targets, and tries every input in `fuzz/corpora/` once. **It looks for nothing new** |
| Every Monday, and when somebody starts CI by hand | Each target runs for 300 seconds with new input. **So a new crash is found weekly, and not before a merge** |

**Where there is an encoder, the target asks more than that nothing crashes** (RFC-0.57-012, [CHECK-022](../contributing/tests-and-checks.md)): what a decoder accepts, the encoder must write back as the same bytes. `semantic_record_parse` used to end in `let _ = decode(..)` and asked nothing; asked now, it found that `decode` took a required field that was absent, which no encoder writes. The seeds for it are the catalogue at its smallest and largest, written by a test (`FJELL_WRITE_SEEDS=1 cargo test -p fjell-semantic-v1 the_fuzz_seeds`); they had been the same bytes twice.

**What notices the next decoder.** The list of decoders is worked out from the code by a test in `tools/fjell-consistency-check/src/fuzz_decoders.rs`: a `pub fn` of a library under `crates/` that takes bytes and returns a value or a refusal, that reads a `SectorSource`, or that hands bytes back to a decoder. Each must be called by a target, **or named with a reason** under `[package.metadata.not-fuzzed]` in `fuzz/Cargo.toml`. A decoder in neither place fails `cargo test -p fjell-consistency-check`, and so does a reason that is stale. It does not see a decoder that takes its bytes some other way (a `&str`, a `Read`), and it does not see what is inside a program.

**What cannot be,** because it is inside a program and not in a library: the messages with words, and the registers of devices, in the services; the key files and the signed manifest, in `fjell-tools`.

The fuzzer needs a nightly compiler, and its version is not pinned. A new one can turn the job red although nothing changed here. It then fails when it builds, and not with a crash.
