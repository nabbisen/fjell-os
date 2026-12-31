# Developer Handoff — RFC-0.57-007

**Governing RFC:** [RFC-0.57-007](../../accepted/RFC-0.57-007-the-node-says-only-what-it-checked.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-29. What follows is the order as it was given, and no task any more.

Accepted by the owner on 2026-12-28. Independent of RFC-0.57-002 round 2b: do either first, and keep their commits apart. Start from the current `main`.
Read the RFC with its Amendment 1. **Both A1 and A2 are part of this work.** The owner approved A2 on 2026-12-28, after the first version of this handoff.

| | |
|---|---|
| **Yours** | `init`, `recoveryd`, `upgraded`, `measuredd`, `bootctl` where a query needs it, `fjell-tools`, the profiles, the prebuilts with their repro baseline, and pages that quote a removed line |
| **Not yours** | `rfcs/ERRATA.md`, `v1-limitations.md`, `v1-readiness.md`, `rfcs/done/`, `releases/`. Send me the wording |

## §1 What this line is for

A person who reads a node by braille or speech has only the display. Today it tells them the same good news on every boot, and says nothing when the boot
refuses the store. **For every line you keep or write, name the service or the read that produced its value.** If you cannot, the line goes.

## §2 Order of work

**Stage 1 — the made-up statements go (D1, D2, D4, D5).** `init`'s M6 to M8 sections, `recoveryd`'s literal answers, and `upgraded: boot confirmation
simulated`. Work from every `emit_` call and every console line in `init`, not from the list in E-180, and put the whole list in your
request with what happened to each. Before you delete a self-test on a made-up record, name the host test that covers the same case, or write it.
- *Measurement status* and *Attestation status* are fed by answers, so they stay. Check each fact in them: `profile` and
  `signature` are written in `init`, not reported by `attestd`.
- `M8: verification results appended` goes in stage 4, with the events it reports.

**Stage 2 — the *Boot status* state (D3, A1).** `init` already holds the store's outcome (`store_boot::Outcome`). The slot in use and whether it
is confirmed belong to `bootctl`, so ask it. Do not infer them from the handover: `bootctl` changes the block afterwards.
- `BOOT_PENDING_QUERY` and `BOOT_STATE_REPLY` exist in the service API. See whether they mean this before adding a tag.
- The health decision may come before or after `init` asks. Publish *not decided yet* when that is the answer, ask again before `init` exits, and publish an event
  if it has changed. If it is still undecided then, what the display said remains true, and that is enough.
- Every stop after the presentations have started is published first: the refusal, `M6: block I/O error`, and the later `sys_exit(1)` calls. Publishing must
  not be able to prevent the halt. A presentation that is absent or dead must leave a refused node just as halted as it is now.
- The words are for a person who hears them. Lead with what matters: a refused store, then the slot, then the sentence that this node does not verify the
  software it runs. Send me the exact text of each case, in both presentations, in the request.

**Stage 3 — the tiers (D6).** Both presentations, a healthy store, a degraded one and a refused one. The braille lines follow the rule
`semantic-braille.toml` states: derived by hand from the dot patterns, not copied from the renderer.

**Stage 4 — the chain records only what was measured (A2).** In its own commit. `append_placeholder_event` and its three calls go, and `measuredd` refuses those kinds
from `init`.
- `chain_head.rs` is the host's independent calculation. Change it from the RFC, not from what the node prints, and change it **first**: the
  `measurement` and `remote-diag` tiers must go RED against the old image, and that run is evidence for the request.
- `measurement.toml`, `remote-diag.toml` (*4 events*), the comments in `diagnosticsd`, and `architecture/measurement-and-attestation.md` all describe four events.
  So does the wire sample in `fjell-schema`, if it is one: a format sample may keep a kind that nothing sends.
- **Do not renumber or delete the kinds**, and do not change the format version. The layout is the same; there are fewer events.
- `attestd` treats a chain of no events as unavailable. Confirm that one event is treated as a chain.

**Stage 5 — the trust report and the two commands (D7, D8).** The committed `releases/trust-report.txt` is regenerated at the cut, not here.

## §3 Three traps

1. **A tier that waits for a removed line passes or fails for the wrong reason.** Search the profiles, `boot_loop.rs`, `smoke.rs` and the pages for each line before removing
   it. `M6: persistent store and upgrade foundation ready` stays (D9).
2. **A timing change.** Removing the calls to `recoveryd` changes the order in which services run, and several tiers depend on that order. If one goes
   red, find the reason. Do not raise a timeout.
3. **"Forbidden" must be able to fail.** Show each forbidden line caught in a log from before the change.

## §4 What to run

Host tests, `consistency-check --all`, clippy as CI runs it, and fmt at every commit. The affected QEMU tiers while you work: `semantic`, `semantic-braille`, `semantic-absent`,
`store`, `store-refused`, `measurement`, `remote-diag`, `health-fail`, `smoke-m8`. **One full `test-all` at the tip**, because every boot changes. Rebuild the prebuilts and record the
repro baseline in the same commit. Mutations: put each removed statement back, one at a time (criterion 4); make `init` publish *Ok* on a
refused store; make the slot a literal; put one placeholder event back; let `measuredd` accept one from `init`.

## §5 Review request

One file, `.git-exclude/review-requests/review-request-0.57-007.md`, with the list from stage 1, the texts from stage 2, the mutation table, what you did not run, and wording for
E-095, E-180 to E-182 and limitation rows 14, 15 and 44.
