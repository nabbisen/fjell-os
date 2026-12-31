# RFC-0.57-007: The node says only what it checked

**Status:** Accepted — accepted 2026-12-28
**Milestone:** 0.57
**Ships in:** 0.57
**Order:** independent of RFC-0.57-001 and -002; before the `0.57.0` candidate
**Written:** 2026-12-28, at `5b36370`
**Author:** architect
**Errata:** closes **E-180**, **E-181**, **E-182** and, since Amendment 1, **E-095**, which Gate 7 refuses a tag over while they are open.

## Why

0.57 makes the project's documents say only what is true. The node's own display does not. On every boot it tells the
operator that all manifests are verified, that slot B was confirmed after its health check, that a stale bundle was rejected, and that a
recovery action is available. None of that happened. The operator who depends on this most is the one who
reads the node by braille or by speech, because the display is all that person has. E-180 gives the lines and where each one comes from.

The trust report has the same fault. It is published as evidence with each release, and says that the semantic catalog has
no entries (E-181). Two developer commands print results written in their own source and report success (E-182).

## The decisions

**D1 — the display carries a statement only if this boot established it.** Every `emit_state`, `emit_event` and `emit_intent` in `init` is either
fed by the answer of a service that did the work, or removed. A value written in the source is not an answer.

**D2 — what goes:** *Verified boot status* as it stands, *Immutable rootfs*, *System snapshot*, *Slot confirmed after health*,
*Rollback preserved last confirmed slot*, *Bundle freshness* and its rejection, *Recovery status*, and *Recovery action available*. So do the console
lines that claim the same things: `inactive slot staged`, `candidate slot set`, `slot marked verified`, the *manifest verified* lines, the
snapshot lines, `immutable rootfs ready`, and `upgraded: boot confirmation simulated`.

**D3 — what the operator is told instead.** One state, *Boot status*, with what is known: the store's verdict, the slot in use, and whether the
slot is confirmed, each taken from the service or the read that decided it. It also carries one plain sentence: **this node does not verify the software it
runs.** Its status is not *Ok* on account of anything that was not checked. If the health decision comes after `init` publishes, the
display says *not decided yet*, and a later event reports the decision.

**D4 — `recoveryd` stops answering with literals.** A slot inspection and a snapshot count that nobody measured become a reply that
says *not available*. `init` stops asking. Whether the service stays in the image is not decided here.

**D5 — self-tests of a rule move to host tests.** The freshness and signature checks that `init` runs on records it made up itself test
library code. Host tests are where that belongs. Where a host test already covers a case, the boot copy is deleted.

**D6 — the tests hold the true statements.** `semantic.toml` stops requiring `Verified boot status`. The `semantic` and
`semantic-braille` tiers require the *Boot status* lines, and forbid the removed ones. One tier in which the store is degraded, and one in which it is healthy, must
show different words. A display that says the same thing whatever happens is the defect.

**D7 — the trust report reads the catalog, or fails.** Version and count come from the catalog's own constants, not from the text of its source. A figure that cannot
be read makes the command fail; it is never printed as `0` or `unknown`. `Frozen` is derived from the check that holds it, or is
removed. The sentences about v0.11 go.

**D8 — no command prints a made-up result.** `dev run --measure` and the demo stream of `dev run --trace` are removed. Asking for either, where it cannot be
done, fails and says why. `fleet-demo build-bundle` says what it did, which is to check a manifest.

**D9 — `TEST:M7:PASS`, `TEST:M8:PASS` and `M6: persistent store and upgrade foundation ready` stay.** They mark how far a boot got, and many tiers wait for them. A comment where they are printed says that this is all they mean.
*Changed 2026-12-31 by RFC-0.57-002 Amendment 8 (E-197, E-198): a comment in the source does not reach the person who reads the console. The `M6` line now says what the boot did, and that `bootctl` did not accept when it did not. `TEST:M8:PASS` is printed only after the attestation record was made and checked.*

## What this does not do

It does not verify anything. Verifying what the node runs is step 3 of the forward plan. It does not add a way for a person to
answer the node. It does not look at what services other than `init`, `recoveryd` and `upgraded` print. The dev team reports any it meets.

## Acceptance criteria

1. No statement listed in E-180 appears in the serial log of any tier. This is shown on a full run, with a control that finds them in a log from before.
2. The slot on the display equals the slot `bootctl` reports, in a tier that asserts both.
3. A degraded store and a healthy one produce different *Boot status* lines, in both presentations.
4. Putting back any one removed statement makes a named tier RED.
5. The report's catalog count equals the catalog's length in the code, and an unreadable catalog makes the command exit non-zero.
6. `dev run --measure` exits non-zero and prints no digest. `fleet-demo build-bundle` prints no claim to have built a bundle.
7. The rebuilt images are committed with their reproducibility baseline, in the same commit.
8. Limitation row 44, and the warning in §4 of the recovery guide, are rewritten to say from which version the display can be relied on.

## Amendment 1 — 2026-12-28, by the architect, while writing the handoff

**A1 — a refused store is shown.** When the boot refuses a store, `init` halts before it publishes anything about the boot. The refusal is
on the serial console only, so a person who reads the node by braille or speech is told nothing about the one failure the recovery guide covers. Every way `init` can stop after the
presentations have started is published first, with status *Failed* and the reason. This belongs to D3.

**Acceptance criterion added:**

9. In the `store-refused` tier both presentations show the refusal, and nothing in that log says the boot is *Ok*.

**A2 — approved by the owner, 2026-12-28: the measurement chain stops recording verifications that did not happen.** On every boot `init` appends
three events to the chain named *release manifest verified*, *rootfs manifest verified* and *policy bundle verified*, each with the
literal `0xAB`. Nothing was verified. The attestation is signed over that chain. E-095 records this as an accepted limitation, on
the ground that closing it needs the verification itself. That is true of *verifying*; it is not needed in order to stop *recording*. Under A2
the chain holds one event, the measurement of the service images, until something verifies the others. The host's independent calculation and the
`measurement` tier change with it. It changes what the node
signs and reopens an accepted limitation, which is why the owner was asked.

`measuredd` also stops accepting those three event kinds from `init`. A kind that says *verified* may be appended only by a service that verifies, and none does
today. The kinds keep their numbers in the format, unused, for the verifier that forward-plan step 3 brings.

**Acceptance criteria added:**

10. The chain holds one event at the end of a boot, its head equals the one the host calculates, and the attestation record and the diagnostic bundle say one.
11. An append of any of the three kinds by `init` is refused. Allowing it again makes a named test RED.

## Amendment 2 — 2026-12-28, by the architect, on reviewing the implementation

**A3 — the display reports this boot's health check, not the slot's record.** D3 asked for "whether the slot is confirmed". That was the wrong
question. A new boot-control block starts with slot A confirmed, and a slot confirmed in an earlier boot stays confirmed, so the answer is *yes* before
any check has run. In the `semantic` tier the display says *Ok* and *confirmed* at line 228 of the log, and the health check passes at line 353. In the `health-fail` tier
`bootctl` prints that health **failed**, is asked again, and still answers *slot A, confirmed*. The display's last word on a node that failed its health
check is *Ok*.

`bootctl` therefore keeps the health verdict **of this boot**: *not decided*, *passed* or *failed*. A failure is final for the boot: neither a later pass nor a restarted service
clears it. That verdict is what the display shows and what *Ok* depends on. The word *confirmed* leaves the display. Whether the slot
is still on trial, meaning that a failure would roll it back, is a fact beside it.

**A4 — the state follows the verdict, and the display says where its report ends.** When `init` asks again and the verdict has changed, it publishes the event
and then *Boot status* again, so the last state shown is the current one. `init` then exits, and nothing tells the display about a failure after that. `init` says so
in its last event. Showing a later failure needs a service that stays, and a way for `bootctl` to reach it without being able to block. That is a separate RFC, planned for
0.58 (agreed by the owner, 2026-12-28).

**A5 — `upgraded` and `fleetd` stop reporting self-tests as events.** On every boot `upgraded` prints *release 1 confirmed* and `fleetd` prints *policy bundle verified*, about records
each has just made up. This is D5's fault in two more services. `fleetd` was outside this RFC's scope and is brought in, because its line is word for word one that
D2 removed from `init`.

**Acceptance criteria added:**

12. On an ordinary boot the first *Boot status* is not *Ok*, and its last is *Ok* only after `bootctl: health passed`. A tier holds the order.
13. In the `health-fail` tier the last *Boot status* is *Failed*, in both presentations.
14. A failed verdict followed by a passed one is still reported as failed. A named host test holds it.
15. The last event of a completed boot says that a later failure is not shown.
16. No `upgraded` or `fleetd` self-test line appears in any log, and each rule they tested has a named host test.

## Implementation reviewed and accepted — 2026-12-29

`5ae03d8..abe747c`, in two rounds. One full `test-all` at `abe747c` passed all 51 tiers. It closes E-095, E-180, E-181 and E-182. This RFC moves to `done/` at the cut.
