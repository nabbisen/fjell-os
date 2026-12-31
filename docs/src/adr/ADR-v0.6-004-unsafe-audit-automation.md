# ADR-v0.6-004 — Unsafe Boundary Inventory and Audit Automation

**Status:** Accepted  
**Date:** 2026-05-19 (v0.6.0, RFC v0.6-004)

**Read against the tree at:** 0.57

> **As built, 0.57**
>
> - **Holds:** `fjell-unsafe-audit --check` runs in CI on every pull request and fails a site without a `// SAFETY:` comment; the charter is [assurance/unsafe-charter.md](../assurance/unsafe-charter.md).
> - **Never built:** a committed inventory (`--json` prints it on demand).
> - **Changed since:** the comment may be up to **12** lines above the site, must be the site's own, and must carry a `category=` the body supports (the page said 4 lines; corrected in place). At 0.57 the audit counts 359 sites (the 261 is the v0.6.0 figure).
> - **Current:** [Unsafe Code](../assurance/unsafe-charter.md).

## Context

Fjell OS contains unsafe Rust in kernel and driver code. Without systematic
tracking, unsafe sites accumulate without review and invariants go undocumented.

## Decision

`tools/fjell-unsafe-audit` scans the workspace for unsafe blocks, functions, impls,
and traits. For each site it checks for a `// SAFETY:` comment within 12 preceding
lines, which must be the site's own and carry a `category=` the body supports. CI runs `fjell-unsafe-audit --check` on every PR; the build fails if any
unsafe site lacks a comment.

At v0.6.0: 261 unsafe sites, 261 covered (100%). The charter, `docs/src/assurance/unsafe-charter.md`,
documents the policy, permitted patterns, and prohibited patterns.

## Consequences

- New unsafe sites require a SAFETY comment before the PR is merged.
- The inventory is automatically regenerated and checked rather than manually
  maintained — eliminating drift.
- Reviewers know exactly where to focus security attention.
