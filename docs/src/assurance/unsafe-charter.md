# Unsafe Boundary Charter

**Read against the tree at:** 0.57

**ADR:** ADR-v0.6-004, RFC 060
**Gate:** the `unsafe-audit` tier of `cargo xtask test-all --no-qemu`, and Gate 2 of the release rehearsal

---

## Policy

Every use of `unsafe` in Fjell OS must be justified with a `// SAFETY:`
comment immediately above the unsafe site. The comment must state:

1. What invariant the surrounding code upholds that makes the unsafe valid.
2. Who is responsible for maintaining that invariant (caller, kernel,
   capability system, or hardware contract).

A `// SAFETY: category=<tag>` prefix categorises the site for the audit
tool. See the permitted categories below.

## Enforcement

The CI job `ci-unsafe-audit` (and the `unsafe-audit` tier of `cargo xtask test-all`) runs:

```sh
cargo run -p fjell-unsafe-audit -- --root . --check
```

A PR that introduces an unsafe site without a `SAFETY:` comment fails the job.
The gate passes only when the missing-annotation count is zero, and it also fails on a tag it does not know, a tag the
site's body does not support, a comment shared by two sites, and an exemption that is stale; the rules in full are
[`internals/unsafe-policy.md`](../internals/unsafe-policy.md).

## Permitted categories

The tag after `category=` is one of nine; any other is refused. What each is for:

| Category | What the site does |
|----------|--------------------|
| `raw-pointer-deref` | dereferences a raw pointer whose validity the surrounding code establishes |
| `page-table-mutation` | writes a page-table entry; the physical address was validated by the frame allocator |
| `csr-asm` | executes a RISC-V CSR or other privileged instruction; gated on `target_arch = "riscv64"` |
| `mmio-access` | reads or writes device registers; annotated with `MMIO-ORDER:`; single hart |
| `phys-id-map-assumption` | relies on the kernel's identity map of physical memory |
| `kernel-global-mutable` | touches a kernel global; single hart, no concurrent mutation |
| `user-copy` | copies to or from a user address checked against the task's mappings |
| `linker-symbol` | takes the address of a linker-provided symbol |
| `symbol-export` | exports a symbol name (`#[unsafe(no_mangle)]`, `#[unsafe(naked)]`) that nothing else may use |

Where each category occurs is not restricted by the gate: the same tag appears in the kernel, the drivers, the
service API and the services.

## Prohibited patterns

These are review rules; no instrument checks them.

- Raw pointer arithmetic on user-supplied addresses without bounds checking.
- `unsafe impl Send/Sync` on types that are genuinely not thread-safe.
- Unchecked index operations on ring buffers.
- Transmutes between types with different invariants without explicit comment.
- Silent discarding of `SAFETY:` obligation by delegating to an inner `unsafe`
  block without re-stating the invariant at the outer site.

## Current state

Run the audit to get the live count:

```sh
cargo run -p fjell-unsafe-audit -- --root . --check
```

The gate passes with 0 missing annotations. The site count grows with
the codebase; the zero-missing invariant is the enforced constraint,
not the total count.

*Audit baseline at v0.20.2: 0 missing SAFETY comments.*
