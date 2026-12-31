# Fleet

**Read against the tree at:** 0.57

How many nodes are to be run as one fleet: who belongs to it, what they run, and what happens when a part of it cannot be reached. Decided in RFC-v0.8-001 to -005 and RFC-v0.13.

**The formats exist, with some of their rules, as libraries with tests on the host. No node can reach another**, because there is no network (row 25 of [Known Limitations](../releasing/v1-limitations.md#row-25)).
**Do not use these libraries as they are:** a node that was removed can stay a member, and a rule that holds *in a maintenance window* holds always ([what was found](../requirements/designs-not-built.md#the-libraries-that-wait)).
No step of the plan asks for a fleet yet. What was designed and is missing is in [Designs That Were Not Built](../requirements/designs-not-built.md#many-nodes).

| Part | On the host | On a node |
|---|---|---|
| Who belongs to the fleet | The roster, and the digest that a policy commits to (`fjell-fleet-format`) | No service enrolls a node |
| What it may do | The fleet policy. What no statement allows is refused | No service reads one |
| Bringing out a release | The rollout plan, stage by stage | No service applies one |
| Asking a node for something | The fleet actions: diagnostics, recovery, removing a member, a rollout, an attestation, the state | `fleetd` asks `diagnosticsd` for a bundle when a test key is typed at the console, and prints that one arrived. Nothing else |
| A part that is cut off | The states of a partition, the manifests that reconcile it, and the record that names a new coordinator, signed with the root key (`fjell-fleet-sync`) | No service links that crate |

[Seven rules](../design-rules/trust-and-recovery.md#several-nodes) say what a node may do while it is cut off, what happens when the parts meet again, and how a person names a new coordinator (RFC-v0.13-002 to -005). **There is no automatic election of one**, by decision
([Non-Goals](../releasing/v1-non-goals.md), N9).
