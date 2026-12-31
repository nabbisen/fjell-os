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
| SVC-005 (SVC-INV-003) | No service is restarted without end or without a pause | **Held** | As SVC-004 |
| SVC-006 | `service-manager` makes no decision about capabilities | **Held** | The broker and the kernel decide. It can create only the images its capability names |
| SVC-007 (SVC-INV-004) | A service that was given up is not restarted on its own | **Held** | `a_fault_restarts_only_a_manifest_entry_that_is_not_abandoned` |
| SVC-008 | `service-manager` does the order of the start, dependencies, health, restarts and a report of the state, and nothing else (founding architecture) | **Held** | It does less than that today |

## Health

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| HEALTH-001 | A new system is confirmed only when its health check has passed | **Held** | `a_health_report_is_decided_by_the_block`; `NEG:UPGRADE:HEALTH_FAILURE_NOT_CONFIRMED` |
| HEALTH-002 | No answer in time is a failure | **Partly held** | A boot that is never judged healthy is not confirmed, and uses up a try. Nothing ends the waiting (row 41) |
| HEALTH-003 | A failed verification is a failure | **Not built** | Nothing is verified (row 42) |
| HEALTH-004 | Failing to store an audit record is a failure | **Not built** | No audit record is stored (row 37) |
| HEALTH-005 | The result is stored and exported | **Partly held** | It is stored in the boot-control block, and shown by the presentations. There is no export (row 51) |

## Configuration

The first ten rules are checks that `configd` makes on a configuration before a node uses it. `configd` reads no configuration today (row 48), so all of
them are **Not built**. It checks that a short list compiled into it has no empty and no repeated name.

| Rule | What must be true |
|---|---|
| CFG-001 | Every service id is unique |
| CFG-002 | Every service name is unique |
| CFG-003 | Every binary that is named is a known service image |
| CFG-004 | Every restart policy is one of the defined ones |
| CFG-005 | Every dependency names a service that exists |
| CFG-006 | The dependencies contain no cycle |
| CFG-007 | Every service that a target requires exists |
| CFG-008 | Every service that a policy names exists |
| CFG-009 | Every right that a policy names is defined |
| CFG-010 | A rule that denies everything at start-up is present |
| CFG-011 | A change is never applied directly. It is loaded, checked, planned, confirmed, applied and recorded, and the last configuration can be brought back (founding architecture) |

## Drivers

| Rule | What must be true | Today | Held by, or what is missing |
|---|---|---|---|
| DEV-001 | No device driver is in the kernel | **Held** | The serial and block drivers are tasks. The kernel itself writes the console and routes interrupts |
| DEV-002 (DEV-INV-001, POL-M6-001) | A driver receives only the device memory, interrupts and DMA memory it needs | **Partly held** | It can map only what it was given (`NEG:MMIO:BOUNDS_REJECTED`). But the block and network drivers are given all eight virtio devices, and `devmgr`, which is no driver, is given every region (row 58, **E-203**) |
| DEV-003 | An unknown device is given to nobody | **Held** | The kernel has a fixed list of regions, and no capability exists for any other |
| DEV-004 | A driver that crashes does not stop the kernel | **Held** | `NEG:SVC:FAULT_DETECTED` |
| DEV-005 | When a driver is restarted, its old capabilities are revoked and it is given new ones | **Not built** | No driver is restarted. The one test service that is restarted gets a new lease (row 56) |
| DEV-006 | The state of a device is published to the semantic stream | **Not built** | Only `init` publishes, and only during the boot (row 44) |
| DEV-INV-002 | An interrupt line belongs to one running driver at a time | **Held** | The kernel's interrupt table has one owner for each line, and only the serial driver holds an interrupt capability. A driver that exits or faults keeps its line until it is destroyed, and nothing destroys a real one (row 56) |
| DEV-INV-003 | DMA memory cannot be used after its lease is revoked | **Partly held** | The task cannot use it. The device still can (row 53, **E-201**) |

## Power

`powerd` does nothing yet (row 48), so these are **Not built**.

| Rule | What must be true |
|---|---|
| PWR-001 (PWR-INV-001) | A value that was not measured is shown as unknown, never as zero |
| PWR-002 | A failure of `powerd` never stops storage or an upgrade |
| PWR-003 | Power readings are part of the exported state |
| PWR-INV-002 | Power readings are observations. They control nothing |
| POL-M6-006 | `powerd` has a read-only capability and no other |
