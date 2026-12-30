# `unsafe` Policy

**Read against the tree at:** 0.57

Every `unsafe` site in Fjell OS carries its own `// SAFETY:` comment, and a tool checks that it does. What the rule is and what the tool can and cannot say is in the [unsafe charter](../assurance/unsafe-charter.md) and the [unsafe gate](../assurance/unsafe-gate.md); this page is the short form a contributor needs.

## The comment

```rust
// SAFETY: category=mmio-access UART_BASE is a valid MMIO address on QEMU virt.
unsafe { ... }
```

- It starts `// SAFETY: category=<tag>` and sits within 12 lines above the site (`WINDOW` in `tools/fjell-unsafe-audit/src/audit.rs`).
- It then says, in prose, why the operation is sound: which invariant must hold, and who guarantees it.
- A site that is `unsafe` for two reasons carries two tags, `category=a,b`.

The tags are the nine in `Category` (`tools/fjell-unsafe-audit/src/audit.rs`): `raw-pointer-deref`, `page-table-mutation`, `csr-asm`, `mmio-access`, `phys-id-map-assumption`, `kernel-global-mutable`, `user-copy`, `linker-symbol`, `symbol-export`.

## What the check does

`cargo run -p fjell-unsafe-audit -- --root . --check` finds every site in code (a block, an `unsafe fn`, an `unsafe impl` or `trait`, an `unsafe extern`, and a `#[unsafe(no_mangle)]` or `#[unsafe(naked)]` attribute), pairs it with its own comment, and **refuses a tag the site's body does not support** (`asm!` for `csr-asm`, a volatile access for `mmio-access`, and so on, or a call to an `unsafe fn` that carries the same tag). It runs as a `test-all` tier and as CI's `unsafe-audit` job.

It **does not check that the prose is true**: a pass means a tag is not contradicted, not that a justification is correct. A site whose justification cannot be determined is exempted by name, with a reason, in `tools/fjell-unsafe-audit/src/exempt.rs`, and an exempted site is unjudged.

## Explicitly forbidden

- Dereferencing user-supplied pointers without bounds and capability checking. The kernel reads and writes user memory through `copy_from_user_bytes` and `copy_to_user_bytes` (`crates/fjell-kernel/src/mm/user_copy.rs`).
- Using `unsafe` to bypass the capability model "for convenience".
- `static mut`. The tree has none: a global that must be mutable is an `UnsafeCell` in a `Sync` wrapper (`KS<T>` in `main.rs`, `SyncUnsafeCell` in `console.rs`), whose `unsafe impl Sync` carries the single-hart claim. No tool refuses a `static mut` today.
- Transmuting values across privilege or ABI boundaries without explicit layout guarantees (`#[repr(C)]`).

## Review checklist

Before merging a PR that introduces or modifies `unsafe`:

- [ ] Every `unsafe` site has its own `// SAFETY: category=<tag>` comment, and `fjell-unsafe-audit --check` passes.
- [ ] The minimal surface is used (e.g. prefer `read_volatile` over a raw pointer cast when only a read is needed).
- [ ] The owning module exports no `unsafe` API to callers outside its permission boundary.
- [ ] Host-testable logic with `unsafe` is run under Miri where it can be: CI's `miri` job runs `fjell-semantic-format`, `fjell-store-format` and `fjell-upgrade-format`.
