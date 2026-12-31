# Records

**Status:** Historical — the index of the records in this book. A record says what was true, planned or decided at one moment, and is never brought up to date.

**Do not use a record to learn how the system works today.** Every record says at its top what it is, and which page is current.

## Plans

| Record | From |
|---|---|
| [Requirements analysis](../requirements/requirements-analysis.md): the talks that the requirements came from | 2026-05 |
| [Roadmap, 0.1.1 to 0.1.5](../roadmap/v0.1.x-stabilization.md) | 2026-05 |
| [Preparation backlog, 0.2](../roadmap/v0.2-preparation-backlog.md) | 2026-05 |
| [Direction options, 0.23](../roadmap/v0.23-direction-options.md) | 0.22.0 |
| [Roadmap, to 0.27](./roadmap-to-0.27.md) | Replaced on 2026-12-28 by [`ROADMAP.md`](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md) |

## Audits and reviews

| Record | From |
|---|---|
| [Capability and lease enforcement](../audit/capability-lease-enforcement-audit-v0.1.md), [evidence export](../audit/evidence-export-audit-v0.1.md), [MMIO and DMA boundary](../audit/mmio-dma-boundary-audit-v0.1.md) | 0.1.3 |
| [MMIO ordering](../assurance/mmio-audit-v0.12.md) | 0.12 |
| [The instruments](../assurance/instrument-audit.md): whether each check checks what it says, with its [close-out](../assurance/instrument-audit-closeout.md) and a [brief on what remained](../assurance/instrument-audit-backlog.md) | 0.24 to 0.28 |
| [Documentation structure](./documentation-structure-audit.md) | 2026-09-16 |
| [The non-goals](../releasing/v1-non-goals-review.md) | 0.15 |
| [The threat model and the non-goals](../security/adversarial-review-v0.16.md), and a [recovery drill](../operations/recovery-drills/v0.16-dr-walkthrough.md) | 0.16 |

## Proof reviews

| Record | From |
|---|---|
| [The three pilot targets](../assurance/proofs/review-records/v0.17-pilot-targets.md) | 0.17.1 |
| [The architect's decisions](../assurance/proofs/review-records/v0.18-architect-review-decisions.md) | 0.18.3 |
| Upgrades of the prover: [0.21.3](../assurance/proofs/review-records/v0.21.3-prover-upgrade.md), [0.42](../assurance/proofs/review-records/v0.42-prover-upgrade.md) | |
| [Boot control becomes a proof that a release needs](../assurance/proofs/review-records/v0.57-boot-control-promotion.md) | 0.57 |

## Releases

| Record | |
|---|---|
| The changelog of [0.4x](./changelog-0.4x.md), [0.3x](./changelog-0.3x.md), [0.2x](./changelog-0.2x.md), [0.1x](./changelog-0.1x.md), [0.0x](./changelog-0.0x.md) | The newest releases are in [`CHANGELOG.md`](https://github.com/nabbisen/fjell-os/blob/main/CHANGELOG.md) |
| Release notes of [0.7.1](./v0.7-release-notes.md) and [0.16.0](../releasing/v0.16-release-notes.md) | |
| [Release notes for 1.0.0](./v1.0-release-notes.md) | A draft. There was no such release |

## Limitations and readiness

| Record | |
|---|---|
| [Limitations, to 0.57](./limitations-record-to-0.57.md) | The long form of rows 1 to 51, and every defect that was closed. The current page is [Known Limitations](../releasing/v1-limitations.md) |
| [Readiness, to 0.57](./readiness-record-to-0.57.md) | How each cut counted, and what it answered. The current page is [Readiness for 1.0](../releasing/v1-readiness.md) |

## How versions were released

| Record | |
|---|---|
| [Release cycle, to 0.57](./release-cycle-record-to-0.57.md) | Each rule with the mistake that led to it. The current page is [Releasing a Version](../releasing/v0-release-cycle.md) |
| [Release handoff, to 0.57](./release-handoff-record-to-0.57.md) | The eight traps, each with the release that found it. The current page is [Preparing a Release Candidate](../releasing/release-handoff.md) |
| [Release checklist for 1.0, to 0.57](./release-checklist-record-to-0.57.md) | The second procedure, which 1.0.0 would have followed instead of the normal one. The current page is [Releasing Version 1.0.0](../releasing/release-checklist.md) |

## Handoffs

| Record | |
|---|---|
| [0.9 to 0.15](./handoff-v0.9-v0.15.md), [0.17 to 0.18](./handoff-v0.17-v0.18.md), [0.19 to 0.20](./handoff-v0.19-v0.20.md) | From one working session to the next |
| [The bundle of 0.21.2](./handoff-0.21.2/) | The project as a whole, as it stood in 2026-07 |
| [Lessons from the SDK trial](./lessons-from-v0.14.md) | 0.14 |

## The first versions

| Record | |
|---|---|
| 0.1.0: [scope](./v0.1.0-scope.md), [limitations](./v0.1.0-limitations.md), [known non-goals](../security/v0.1.0-known-non-goals.md) | |
| 0.1: [threat model](../security/threat-model-v0.1.md), [developer summary](./v0.1.1-dev-summary.md), [release checklist](./v0.1.x-release-checklist.md) | |
| 0.2: [release gate](./v0.2.0-release-gate.md), [developer summary](./v0.2.x-dev-summary.md) | |

## Records outside this book

| Where | What |
|---|---|
| [`rfcs/`](https://github.com/nabbisen/fjell-os/tree/main/rfcs) | Every change of the design, with its reasons |
| [`rfcs/ERRATA.md`](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md) | Every defect found in what an RFC had said or built, and how it was closed |
| [`releases/`](https://github.com/nabbisen/fjell-os/tree/main/releases) | The evidence for each release |
