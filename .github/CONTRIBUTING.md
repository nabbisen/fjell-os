# Contributing

Thank you for your interest in Fjell OS. Bug reports, questions, ideas and code are welcome.

This is a small project. Answers can take time, and not every idea can be merged. Sound design, stability and a small security boundary come before new
features.

| You want to | Do this |
|---|---|
| Report a security problem | **Not here, and not in an issue.** Follow the [security policy](./SECURITY.md) |
| Report a bug | Open an issue. See [below](#reporting-a-bug) |
| Ask how something works | Open an issue. A good question often shows a gap in the documentation |
| Correct a typo or a sentence | Open a pull request |
| Change anything else | **Open an issue first**, and say what you want to change and why |

Asking first saves you work. The rules for capabilities, messages and memory depend on each other, and a change that looks small can break one of them.

## Reporting a bug

Please give:

- the version or commit, your operating system, and `qemu-system-riscv64 --version`;
- the command that you ran, and what you expected;
- the whole output on the serial console. A panic or a refusal means little without the lines before it.

## Setting up

[Local Development](../docs/src/internals/local-development.md) says what to install and how to build. A plain `cargo test --workspace` cannot work here,
because the kernel and the services build for RISC-V only. The commands below know what to test where.

## Before you open a pull request

```sh
cargo fmt --all
cargo xtask test-all --no-qemu         # host tests, properties, unsafe code, device access
cargo xtask consistency-check --all    # documents, RFCs, tables and links
cargo xtask abi-snapshot --verify      # has a public interface changed?
cargo xtask qemu-negative              # names the tests in the emulator. Run those of your area
```

CI runs all of this, and every test in the emulator.

**If you changed a service**, `cargo xtask build` also changes its image in `crates/fjell-kernel/prebuilt/`. Commit it, and
[record its digest again](../docs/src/releasing/reproducibility.md).

## What your change needs

- **A test that fails without it.** For a security boundary, that is a test which tries the forbidden act and is refused. How a test is made here is in
  [Rules for Tests and Checks](../docs/src/contributing/tests-and-checks.md).
- **The documents that it makes untrue**, in the same pull request. [How the documentation is kept true](../docs/src/assurance/documentation-audit.md) says
  which page holds what.
- **A sentence for its users**, in the pull request, if something changes for them. The changelog is written from it when a version is released.
- **An RFC, if it changes the design.** So far, every change to how the system behaves had one. A maintainer tells you in the issue whether yours needs one, and
  helps with it. [How an RFC works](../docs/src/contributing/rfc-process.md).

One commit holds one change.

## What a reviewer looks at

No tool checks these.

- **`unsafe`** is there because nothing else works. Its comment has [the form that the audit reads](../docs/src/assurance/unsafe-charter.md), and its reason is
  true.
- **No `unwrap()`.** An `expect()` says why it cannot fail.
- **A public item of a library** has a doc comment.
- **A comment says what the code does now**, and not what it did before.

## What will not be merged

- Code that goes round a capability check because it is convenient.
- Policy in the kernel. It belongs in a service.
- A large new part, such as a network stack or a file system, that was not agreed on in an issue.
- An external crate without a good reason. **Nothing that runs on a node uses one.**
- A change that breaks a [design rule](../docs/src/design-rules/README.md) without a decision that changes the rule first.

## Being kind

The [code of conduct](./CODE_OF_CONDUCT.md) applies everywhere in this project. Argue with the idea, and not with the person.
