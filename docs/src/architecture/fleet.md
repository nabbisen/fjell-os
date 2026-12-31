# Fleet

**Read against the tree at:** 0.57

How many nodes are to be run as one fleet: who belongs to it, what they run, and what happens when a part of it cannot be reached. Decided in RFC-v0.8-001 to -005 and RFC-v0.13.

**The formats and their rules exist, and are tested on the host. No node can reach another**, because there is no network (row 25 of [Known Limitations](../releasing/v1-limitations.md#row-25)).

| Part | On the host | On a node |
|---|---|---|
| Who belongs to the fleet | The roster, and the digest that a policy commits to (`fjell-fleet-format`) | No service enrolls a node |
| What it may do | The fleet policy: an allow permits, a deny wins | No service reads one |
| Bringing out a release | The rollout plan. It goes on only after a confirmation | No service applies one |
| Asking a node for something | The fleet actions: diagnostics, recovery, removing a member, a rollout, an attestation, the state | `fleetd` asks `diagnosticsd` for a bundle when a test key is typed at the console, and prints that one arrived. Nothing else |
| A part that is cut off | The states of a partition and the manifests that reconcile it (`fjell-fleet-sync`). Only a coordinator can promote a new one | No service links that crate |

The rules for what each side may decide while a fleet is cut in two are in RFC-v0.13-005. **There is no automatic election of a coordinator**, by decision
([Non-Goals](../releasing/v1-non-goals.md), N9).
