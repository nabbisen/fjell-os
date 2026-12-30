# Verus Proof Gate Policy

**Read against the tree at:** 0.57

Fjell stays Rust-first. Verus is used only for small, stable,
security-critical logic where proof value exceeds maintenance cost.
This policy governs how proofs enter CI without slowing ordinary work.

## Gate levels

| Level | Meaning |
|-------|---------|
| **Experimental** | `release_required = false`: release rehearsal Gate 10 does not block on it. `ci-verus` still requires a pass for every registered target, whatever its level. No target is Experimental today. |
| **Pilot-required** | Required for PRs that touch the target's module. |
| **Release-required** | Failure blocks the release tag. |

## Staging (RFC-v0.17-005)

| Version | Status |
|---------|--------|
| v0.17.0 | All pilot targets **Experimental** (conformance-only in CI until the Verus toolchain is pinned). |
| v0.17.1 | Pilot-required for touched target modules. |
| v0.18.0 | Tier-3 targets (capability, lease) promoted to **Release-required** (RFC-v0.18-001). boot-control stays pilot-required. |
| 0.57 | boot-control promoted to **Release-required** (RFC-0.57-006 D6), once its proof was of the decision the boot makes; by a stated exception to the two-milestone criterion (record: [`v0.57-boot-control-promotion.md`](./review-records/v0.57-boot-control-promotion.md)). |

## Promotion criteria

A target becomes release-required only when all hold:

- proof passed in CI across at least two releases/milestone tags,
- Rust conformance test exists and passes,
- a proof review record exists,
- maintenance cost is acceptable,
- no hidden unsound assumptions (all assumptions written in the proof file).

**R-V1 (architect rule):** a target whose Verus machine-check FAILS stays
Experimental — or, if already promoted, blocks the release — even if every
Rust test passes. Property and conformance tests are evidence, never proof;
machine-check is the promotion precondition (C5) and a bare `PASS` is never
reported by the conformance fallback (C7: `CONFORMANCE-ONLY` /
`CONFORMANCE-FAIL`, JSON `machine_check = not_run`).

### Promotion artifact checklist (per promoted target)

1. Pinned Verus release (`TOOLCHAIN.lock [verus]`)
2. Pinned solver version (`TOOLCHAIN.lock [z3]`)
3. Exact check command (`TOOLCHAIN.lock [run] command`)
4. Machine-check logs / CI marker record (`ci-verus` artifact)
5. Updated proof review record (review-records/)
6. Failure policy documented (R-V1 above + demotion criteria below)
7. Conformance + property tests passing at the promoting tag
8. Assumptions enumerated in the proof file header
9. *(lease only)* epoch wrap modeled: retire-before-wrap (architect C6;
   `RevokeOutcome::MustRetire` at `u32::MAX`, LEASE-VERUS-005)

## Demotion criteria

A target may be demoted (retaining conformance tests) if the Verus toolchain
breaks repeatedly, the proof blocks important fixes without safety value, the
proof no longer matches the implementation, or the logic is being redesigned.
Demotion of a release-required target requires architect approval.

## Non-negotiables

- Verus is never a kernel build dependency.
- Every proof maps to shipped Rust via a conformance test (no proof-theater).
- Most contributors never need Verus knowledge.

## Current state

Three targets configured (`verification/verus/verus-targets.toml`), **all Release-required**:
capability and lease (tier 3, promoted v0.18.0) and boot-control (tier 3, promoted 0.57, RFC-0.57-006 D6, on the
owner's ruling of 2026-12-27). All are machine-checked (8, 11 and 13 verified, 0 errors; `TOOLCHAIN.lock [result]`) under the pinned
toolchain (`verification/verus/TOOLCHAIN.lock`). The release gate (`release-rehearsal` Gate 10) enforces all three. CI's `ci-verus` job
records them per push under the prover the lock pins, and is red when any is not proved; **it recorded nothing from 0.43.0 to 0.56.0**
(it installed a retired prover, `verus-check` refused it, and the job showed green: **E-174**, closed by RFC-0.57-006).

## Promotion ledger

The first promotion criterion — "proof passed in CI across at least two
releases/milestone tags" — is tracked here. Promotion to
`release_required = true` is a deliberate, recorded decision, not automatic.

| Milestone | Verus markers | Recorded by |
|-----------|---------------|-------------|
| v0.17.0   | CONFORMANCE-ONLY (toolchain absent) | — (does not count toward promotion) |
| v0.17.1   | capability / lease / boot-control = PASS (19 verified, 0 errors) | first CI-recorded PASS (`ci-verus`) |
| v0.18.0   | capability / lease / boot-control = PASS | **second PASS — two-milestone criterion met** |
| v0.18.1   | capability / lease / boot-control = MACHINE-CHECKED-PASS (20 obligations; markers renamed per C7) | architect conditions C4–C8 landed |

**Promotion executed at v0.18.0 (RFC-v0.18-001):** the tier-3 targets
`capability` and `lease` are now `release_required = true`. `boot-control`
remained pilot-required until 0.57 (RFC-0.57-006), when its proof became a proof of the decision the boot makes and it was promoted by a
recorded exception (the table above). For a release-required target the gate is
strict — `CONFORMANCE-ONLY` (prover absent) blocks `--release-required`, so a
release cannot be cut for these targets without a passing Verus run
(`TOOLCHAIN.lock`). Demotion remains available with architect sign-off.

## Callsite audit (Gate 11) — scope statement

`cargo xtask callsite-audit` is a **static heuristic guard**, not a complete
call-site verification. It pattern-scans for the pre-C6 lease epoch wrap,
the presence of `is_subset_of` in the mint path, and raw syscall `asm!` blocks.
(Its check 3, on duplicate BCB selection logic, is retired: the rule moved
into the type system, where `BcbGeneration` has no public ordering and
`decide_bcb` holds the one comparison -- RFC-0.55-002 item C; the function was `select_bcb_mirror` until RFC-0.57-006 D1 replaced it with the decision the boot actually makes.) It complements the Verus proofs and the conformance tests; it does
not replace either. Future strengthening (per architect review v0.19 M-02):
narrow to function bodies, fail on raw rights-bitmask comparisons in the
mint path, and scan all cap-installation call sites.

## Verus scope guardrail

Formal verification targets must remain pure-logic predicates. The following
are explicitly out of scope for Verus adoption in Fjell OS v1.x:

- Device drivers (MMIO/DMA operations)
- Scheduler internals
- MMIO ordering proofs (covered by the MMIO audit gate)
- DMA memory management
- General service code (one function is in scope: `bootctl`'s `write_back`, which decides the order in which the two boot-control copies are written)

Proposals to add Verus to these areas require a separate RFC with architect
approval.
