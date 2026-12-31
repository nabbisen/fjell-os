# Unsafe Code

**Read against the tree at:** 0.57

The rules for `unsafe`, and what a tool can and cannot check about them. Decided in RFC v0.6-004 and
[ADR-v0.6-004](../adr/ADR-v0.6-004-unsafe-audit-automation.md).

## The rule

Every `unsafe` site has its own comment, directly above it:

```rust
// SAFETY: category=mmio-access UART_BASE is a valid MMIO address on QEMU virt.
unsafe { ... }
```

1. It begins `// SAFETY: category=<tag>`, at most 12 lines above the site. A site that is unsafe for two reasons has two tags: `category=a,b`.
2. It says in words why the operation is sound: what must hold, and who makes sure that it does (the caller, the kernel, the capability system or the hardware).

| Category | What the site does |
|---|---|
| `raw-pointer-deref` | Reads or writes through a raw pointer that the code around it has shown to be valid |
| `page-table-mutation` | Writes a page-table entry. The frame allocator has checked the physical address |
| `csr-asm` | Runs a privileged RISC-V instruction, behind `target_arch = "riscv64"` |
| `mmio-access` | Reads or writes a device register. It needs a second comment, `MMIO-ORDER:`, which `fjell-mmio-audit` reads |
| `phys-id-map-assumption` | Relies on the kernel's one-to-one map of physical memory |
| `kernel-global-mutable` | Touches a global of the kernel. Sound because there is one processor |
| `user-copy` | Copies to or from an address that a task gave, after checking it against the mappings of that task |
| `linker-symbol` | Takes the address of a symbol that the linker provides |
| `symbol-export` | Exports a symbol name that nothing else may use (`#[unsafe(no_mangle)]`, `#[unsafe(naked)]`) |

A category may occur anywhere: in the kernel, a driver or a service.

## What is not allowed

A reviewer looks for these. **No tool does.**

- Using an address that a task supplied without checking its bounds and its capability. The kernel copies through `copy_from_user_bytes` and
  `copy_to_user_bytes` only (`crates/fjell-kernel/src/mm/user_copy.rs`).
- Using `unsafe` to go round the capability model because it is convenient.
- `static mut`. The tree has none. A global that changes is an `UnsafeCell` in a wrapper whose `unsafe impl Sync` says that there is one processor.
- `unsafe impl Send` or `Sync` for a type that is not safe to share.
- Turning a value into another type across a privilege or ABI boundary without a fixed layout (`#[repr(C)]`), or between types with different invariants
  without saying why.
- An index into a ring buffer that nobody has checked.
- An outer `unsafe` that hands its obligation to an inner one without stating it again.

## What the check does

```bash
cargo run -p fjell-unsafe-audit -- --root . --check   # 0: pass, 1: a site fails, 2: it could not run
cargo run -p fjell-unsafe-audit -- --root . --json    # every site, with its file and category
```

It runs in CI, in `cargo xtask test-all` and before a release (Gate 2). It finds every block, `unsafe fn`, `unsafe impl`, `unsafe trait` and `unsafe extern`, and
every `#[unsafe(…)]` attribute.

| It refuses | It cannot see |
|---|---|
| A site without a comment of its own, or two sites that share one | Whether the words are true |
| A missing tag, or one that is not in the list | |
| A tag that the code does not support: `csr-asm` without `asm!`, `mmio-access` without a volatile access | |
| An exemption that is no longer needed | |

**A pass means that no tag is contradicted. It does not mean that a justification is right.** A few sites cannot be judged from their text. They are
exempted by name, with the reason, in `tools/fjell-unsafe-audit/src/exempt.rs`.

The tool prints how many sites there are. This page does not repeat the number.

## Before you merge

- [ ] Every `unsafe` site has its own comment, and the check passes.
- [ ] It does no more than it must: `read_volatile`, for example, and not a pointer cast.
- [ ] The module offers no `unsafe` function to code outside its own boundary.
- [ ] Logic that a host can test runs under Miri where possible. CI does this for `fjell-semantic-format`, `fjell-store-format` and `fjell-upgrade-format`.
