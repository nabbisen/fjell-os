# Design Rules: Services

**Status:** Normative — a rule changes only by a decision, never to match the code. The [index](./) explains the *Today* words.

**Read against the tree at:** 0.57

What each service does today is in the [service table](../external-design/services.md).

## Starting and restarting

`service-manager` was designed to read a graph of services from the configuration. There is no configuration yet: `init` starts every service in
a fixed order that is written in its code (row 48).

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| SVC-001 (SVC-INV-001) | A service graph with a cycle in its dependencies is not started | **Not built** | There is no graph |
| SVC-002 (SVC-INV-002) | A service does not start before the services it requires are ready | **Not built** | The fixed order puts them first. For most of them nothing waits until they are ready |
| SVC-003 | A service does not start while one it conflicts with is running | **Not built** | No service declares a conflict |
| SVC-004 (SVC-INV-003) | A failed service is restarted by its policy, and within its budget | **Partly held** | The policy is real and tested (`the_first_restart_is_allowed_then_the_cooldown_holds_then_the_budget_is_spent`), and applies to one test service only (row 56) |
| SVC-005 (SVC-INV-003) | No service is restarted without end or without a pause | **Held** | `the_first_restart_is_allowed_then_the_cooldown_holds_then_the_budget_is_spent`. No other service is restarted at all (row 56) |
| SVC-006 | `service-manager` makes no decision about capabilities | **Unchecked** | The broker and the kernel decide. What it may start is in its capability, and `capability-topology` checks that |
| SVC-007 (SVC-INV-004) | A service that was given up is not restarted on its own | **Held** | `a_fault_restarts_only_a_manifest_entry_that_is_not_abandoned` |
| SVC-008 | `service-manager` does the order of the start, dependencies, health, restarts and a report of the state, and nothing else (founding architecture) | **Unchecked** | It does less than that today |
| SVC-009 | When a service is not restarted, the answer says which limit refused it (RFC-0.51-001) | **Held** | `five_limits_have_five_distinct_codes_and_five_distinct_messages` |
| SVC-010 | A restarted service gets what its image is always given, under a new lease. What it had in memory, and what the broker gave it, is gone (RFC-0.51-001) | **Held** | The kernel creates it with the same code as the first time. The `health-fail` test tier counts its lease |
| SVC-011 | A service whose receive fails says so once, answers nobody, and gives the processor back before it tries again (RFC-0.35-002, RFC-0.57-008) | **Held** | `a_run_of_failures_says_one_line`, for a loop that uses `Listener` |

## Health

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| HEALTH-001 | A new system is confirmed only when its health check has passed | **Held** | `a_health_report_is_decided_by_the_block`; `NEG:UPGRADE:HEALTH_FAILURE_NOT_CONFIRMED` |
| HEALTH-002 | No answer in time is a failure | **Partly held** | A boot that is never judged healthy is not confirmed, and uses up a try. Nothing ends the waiting (row 41) |
| HEALTH-003 | A failed verification is a failure | **Not built** | Nothing is verified (row 42) |
| HEALTH-004 | Failing to store an audit record is a failure | **Not built** | No audit record is stored (row 37) |
| HEALTH-005 | The result is stored and exported | **Partly held** | It is stored in the boot-control block, and shown by the presentations. There is no export (row 51) |
| HEALTH-006 | The first fault of a required service makes the boot a failed one. A restart never takes that back, and is reported beside it (RFC-0.51-001, decided by the owner) | **Held** | The `health-fail` test tier. Only a test service is required so far (row 56) |

## What a node says on its console

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CONSOLE-001 | The node says only what it has checked. No command prints a result that nothing produced (RFC-0.57-007) | **Held** | `no_case_says_what_the_node_did_not_check`. No test boot may print one of the claims in `FORBIDDEN_EVERYWHERE` |
| CONSOLE-002 | An error that a person reads names what failed (RFC-0.34-002) | **Partly held** | `every_limit_a_spawn_can_hit_has_its_own_sentence`, for starting a task. Nothing looks at the other errors |
| CONSOLE-003 | A line belongs to one task, and says when it is not whole. A line of more than 160 bytes is split, and `[cont]` stands at the end and at the next beginning. A line that a task did not finish ends with `[cut]` (RFC-0.34-002) | **Held** | The `health-fail` test tier |

## Configuration

The first ten rules are checks that `configd` is to make on a configuration before a node uses it. It reads no configuration today (row 48).

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| CFG-001 | Every service id is unique | **Not built** | |
| CFG-002 | Every service name is unique | **Not built** | `configd` looks for a name that is empty or occurs twice, in a list of four that is compiled into it |
| CFG-003 | Every binary that is named is a known service image | **Not built** | |
| CFG-004 | Every restart policy is one of the defined ones | **Not built** | |
| CFG-005 | Every dependency names a service that exists | **Not built** | |
| CFG-006 | The dependencies contain no cycle | **Not built** | |
| CFG-007 | Every service that a target requires exists | **Not built** | |
| CFG-008 | Every service that a policy names exists | **Not built** | |
| CFG-009 | Every right that a policy names is defined | **Not built** | |
| CFG-010 | A rule that denies everything at start-up is present | **Not built** | |
| CFG-011 | A change is never applied directly. It is loaded, checked, planned, confirmed, applied and recorded, and the last configuration can be brought back (founding architecture) | **Not built** | There is no configuration to change |

## Drivers

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| DEV-001 | No device driver is in the kernel | **Unchecked** | The serial and block drivers are tasks. The kernel itself writes the console and routes interrupts |
| DEV-002 (DEV-INV-001, POL-M6-001) | A driver receives only the device memory, interrupts and DMA memory it needs | **Partly held** | It can map only what it was given (`NEG:MMIO:BOUNDS_REJECTED`). But the block and network drivers are given all eight virtio devices (row 53). No program holds a region it has no call for: `devmgr` holds none, `init` holds region 3 for the one look that its library makes, and `capability-topology` fails for a region that no call uses (RFC-0.57-012 D3) |
| DEV-003 | An unknown device is given to nobody | **Partly held** | The kernel has a fixed list of regions (`mmio_region_table`), and no capability exists for anything else. But one region holds all eight virtio places: whatever device stands in one of them, everybody who is given that region can reach it: `storaged`, `driver-virtio-net`, `init` (for its one look) and `neg-test` (row 53) |
| DEV-004 | A driver that crashes does not stop the kernel | **Held** | `NEG:SVC:FAULT_DETECTED` |
| DEV-005 | When a driver is restarted, its old capabilities are revoked and it is given new ones | **Not built** | No driver is restarted. The one test service that is restarted gets a new lease (row 56) |
| DEV-006 | The state of a device is published to the semantic stream | **Not built** | Only `init` publishes, and only during the boot (row 44) |
| DEV-007 | A driver that keeps running gives back the device memory that it does not use (RFC-0.50-003) | **Held** | The `transport-order` test tier |
| DEV-008 | A driver reports only what it has read or done (RFC-0.45-001) | **Held** | The `net` and `net-absent` test tiers |
| DEV-009 | At each access to a register of a device, the code says which order it relies on, and why (RFC-v0.12-004) | **Held** | `fjell-mmio-audit` fails when the comment `MMIO-ORDER:` is missing. A reviewer reads whether it is right |
| DEV-INV-002 | An interrupt line belongs to one running driver at a time | **Held** | The kernel's interrupt table (`IrqTable`) has one owner for each line, and only the serial driver holds an interrupt capability. A driver that exits or faults keeps its line until it is destroyed, and nothing destroys a real one (row 56) |
| DEV-INV-003 | DMA memory cannot be used after its lease is revoked | **Partly held** | The task cannot use it. The device still can (row 53, **E-201**) |

## Power

`powerd` does nothing yet (row 48).

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| PWR-001 (PWR-INV-001) | A value that was not measured is shown as unknown, never as zero | **Not built** | |
| PWR-002 | A failure of `powerd` never stops storage or an upgrade | **Not built** | |
| PWR-003 | Power readings are part of the exported state | **Not built** | |
| PWR-INV-002 | Power readings are observations. They control nothing | **Not built** | |
| POL-M6-006 | `powerd` has a read-only capability and no other | **Not built** | |
