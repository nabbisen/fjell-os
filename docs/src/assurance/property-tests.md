# Property Tests and Fuzzing

**Read against the tree at:** 0.57

What is tried with random input, and **whether that is the code that ships or a model of it**. A test of a model shows that the idea is sound. It does not show that the code follows the idea.

## Property tests

Each test makes random input many times and checks that something always holds.

| Test | What runs | What must hold | Cases |
|---|---|---|---|
| `crates/fjell-proptest/tests/verus_lemma_properties.rs` | **The code that ships**: rights, leases, the boot-control decision and its encoding | What the [proofs](./proofs/proof-gate-policy.md) say of the same functions. A block that is written reads back the same, and one changed bit is refused | 256 |
| `crates/fjell-bootctl-model/tests/refines.rs` | **The code that ships, beside a model** | After each step both say the same about both slots | 4,000 |
| `crates/fjell-bootctl-model/src/lib.rs` | That model | Six properties of a system with two slots | 1,000 |
| `crates/fjell-proptest/tests/harness.rs` | **A model only** | Ten properties of capabilities, leases and messages: a right never grows, a revoked lease ends its capabilities, a message without the right to send is refused, and so on | 1,000 |
| `crates/fjell-store-model/src/lib.rs` | **A model only, and it is wrong.** It uses the records after a damaged one, and the store must not ([STORE-004](../design-rules/storage.md); Errata E-209) | Six properties of a log | 1,000 |

```bash
cargo test --release -p fjell-proptest -p fjell-bootctl-model -p fjell-store-model
```

`cargo xtask test-all` and CI run all of them. When one fails, `proptest` keeps the input in `proptest-regressions/` and tries it first the next time. An input that must never fail again is written as an ordinary test, as in `crates/fjell-proptest/tests/regressions.rs`.

**Where the shipped kernel and store are tested:** the kernel, by its own unit tests and [in the emulator](../internals/qemu-tests.md). The recovery of the store, by the tests in `crates/formats/fjell-store-format/src/recovery.rs`, which damage a disk in ways
that somebody chose.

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

| When | What |
|---|---|
| Every push | Builds all targets, and tries every input in `fuzz/corpora/` once. **It looks for nothing new** |
| Every Monday, and when somebody starts CI by hand | Each target runs for 300 seconds with new input. **So a new crash is found weekly, and not before a merge** |

**What is not fuzzed:**

- The decoders of the state store, of the boot-control block and of the record that the kernel gives to `init`. They can be, because they are ordinary libraries.
- What is inside a program and not in a library: the messages with words, and the registers of devices, in the services; the key files and the signed manifest, in `fjell-tools`.

The fuzzer needs a nightly compiler, and its version is not pinned. A new one can turn the job red although nothing changed here. It then fails when it builds, and not with a crash.
