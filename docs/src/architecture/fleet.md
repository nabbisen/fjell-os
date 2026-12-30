# Fleet Operations

**Read against the tree at:** 0.57

*References RFC v0.8-001..005.*

**What exists is the formats and their rules, and one trigger on the node.** `fjell-fleet-format` defines the node roster, the fleet policy, the rollout plan and the fleet action (`RequestDiag`, `InitiateRecovery`, `RevokeMember`, `AdvanceRollout`, `PauseRollout`, `CollectAttestation`, `QueryState`), and its host tests hold the rules (an allow statement permits, a deny blocks, a rollout advances after a confirmation). `fjell-fleet-sync` defines the partition state machine and the reconcile and re-attest manifests, as types.

**What runs on a node** is `fleetd`, and it does one thing: on a console byte that `init` relays, it asks `diagnosticsd` for a diagnostic bundle and prints that one arrived. **No service enrolls a node, applies a rollout plan, distributes a policy, or acts on a recovery intent**, and nothing carries a request to a node over a network: the formats are not read by any service.
