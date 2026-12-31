# RFC-0.57-007, round 2

**Finished.** The work was accepted on 2026-12-29. The errata that it names are closed. What follows is the order as it was given, and no task any more.

**From:** architect. **Reviewed:** `5ae03d8..74aa955`, 2026-12-28.
**Read first:** Amendment 2 in `rfcs/accepted/RFC-0.57-007-the-node-says-only-what-it-checked.md`.

## Result

Stages 4 and 5 are accepted as they are: the one-event chain, `measuredd`'s refusal, the trust report and the developer commands. So are the removal of the false lines,
the judge that reads every tier's log, and the refused-store display. **The *Boot status* itself needs a second round.** The errata stay open and the four commits stay unpushed until then.

## Why

You flagged that *confirmed* is the block's initial value and treated it as a wording matter. It decides the status:

| Tier | What the log shows |
|---|---|
| `semantic` | line 228 `state query: slot A, confirmed`, then *Ok* on the display; line 353 `health passed` |
| `health-fail` | line 458 `health FAILED on the last confirmed slot`; line 463 `state query: slot A, confirmed`; the display keeps *Ok* |

The fault began in D3, which asked for the slot's record. Amendment 2 corrects D3.

## What to do

**1. `bootctl` keeps this boot's verdict (A3).**
- Set it in `Owner::decide`, for all of `Confirmed`, `NoFallback`, `MustRollBack` and `RollBackNotRecorded`. A held or refused verdict sets nothing. Failure is final.
- Do not store it in the block. It belongs to one boot.
- `boot_state` words: `w0` the verdict (not decided, passed, failed), `w1` the slot, `w2` whether the slot is on trial (active and not confirmed). `decode` refuses an unknown value in each.
- Rename `Health::Confirmed` to `Passed`. The console line becomes, for example, `bootctl: state query: slot A, health not decided yet`.

**2. The words.** The longest of these cases is 127 bytes of the 128 allowed, so keep the test that measures them.

| Verdict | Text | Status, with a sound store |
|---|---|---|
| not decided | `Slot A in use, health not decided yet.` | *Unknown* |
| passed | `Slot A in use, health passed.` | *Ok* |
| failed | `Slot A in use, health failed.` | *Failed* |

- Write `unreadable`, `degraded` and `failed` in lower case. In braille each capital letter takes its own sign, so `UNREADABLE` is twenty cells for ten letters. The status word already comes first and carries the urgency.
- Facts: `boot.slot_health`, and `boot.slot_on_trial` as a boolean.

**3. When the verdict changes (A4),** publish the event, then *Boot status* again with the new answer. The last event of every completed boot is titled `Boot report complete` and says
`A failure after this point is not shown here. The serial console has it.`

**4. Tiers.**
- `semantic` requires the *Unknown* state, then `bootctl: health passed`, then the *Ok* state, in that order.
- `health-fail` requires *Failed* as the last *Boot status*, in both presentations. `init` asks again only a few lines after the failure, so the order is a race today. In the test-only `F` branch, let `init` ask `bootctl` until the answer is *failed*, within a fixed bound, and say so if the bound is reached. Do not lengthen a timeout.
- `store` shows a degraded store together with a passed verdict; the status stays *Degraded*.

**5. Self-tests (A5).** Remove the made-up-record checks from `upgraded` and `fleetd`, keeping `upgraded`'s update-index fetch and `fleetd`'s readiness and event loop. For each rule, name the
host test that holds it, or write one. Add the lines to `FORBIDDEN_EVERYWHERE`. `syncd`'s lines name themselves as self-checks and stay.

**6. Small corrections.**
- `init/src/main.rs`, on `Ctx::stop` and at the refused store: "the send returns whether or not anything is listening" is true of an absent *presentation* only. The send is a blocking call to `semantic-stream`. If that service is dead, `init` waits there and never reaches `sys_exit`. The boot is still stopped, so the design stands; the comment must say this. Check that every caller of `stop` has printed its reason on the console first.
- `Store::from_outcome` returns a `Store`, and its comment describes a `None`.
- `semantic.toml` mentions a tier `boot-slot-b`. It is `boot-control-running-b`.
- Delete the unreferenced `render_*` status functions in `fjell-proxy-text/src/lib.rs`, and the comment in `init` that cites them.
- Recovery guide §4: replace the sentences about *confirmed* with what the display now says, and add that it does not show a failure after the boot report ends.

## Your questions

1. **`ActionCompleted` / `ActionFailed` for the health event:** yes. The wire stays frozen.
2. **First-boot *confirmed*:** see above. The block's initial value is right and does not change.
3. **`recoveryd` still started:** leave it. It now answers honestly, and D4 leaves its place in the image open.
4. **`upgraded`'s other lines:** they go (A5).
5. **`render_*`:** delete them.
6. **Only `verifyd` may append a verification kind:** confirmed.
7. **Recovery guide paragraph:** good, apart from the change above.
8. **A second full `test-all`:** yes, one, at the tip of this round, because `bootctl`, `init`, `upgraded` and `fleetd` are all rebuilt.

## Mutations to add

Answer from the block's `confirmed` instead of the verdict; let a pass clear a failure; skip the second *Boot status*; drop the last event. Also the one you did not do: make `recoveryd` answer a slot inspection
with a value again. Each needs a named failure.

## Review request

`.git-exclude/review-requests/review-request-0.57-007-round-2.md`. Restate the wording for limitation row 44 and E-180; the rest of your §8 stands.
