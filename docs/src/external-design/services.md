# External Design — User-Space Services

**Read against the tree at:** 0.57

Everything that is not one of the kernel's ten duties is a service: a program of its own, in its own address space, that can reach only what its
capabilities name.

| | |
|---|---|
| Requirements | FR-SVC-001 to 006, NFR-REL-001 and 002 ([how far each is met](../requirements/requirements-status.md)) |
| Decided in | [ADR-0004](../adr/0004-user-space-service-plane.md), [ADR-0006](../adr/0006-user-space-driver-model.md) |
| Design rules | [Services](../design-rules/services.md) |
| To write one | [Writing a Service](../sdk/writing-a-service.md) |
| Code | `crates/services/`, `crates/drivers/` |

## 1. How a service lives

**It starts** when `init` asks the kernel for it by the number of its image. The kernel contains the images and starts nothing else. It gives the new task
its first capabilities, all of them bound to one lease that can be revoked ([Capability & Lease](./capability-lease.md)).

**It says that it is ready** by sending `SERVICE_READY` to `service-manager`. Ten images do this. When all ten have, `service-manager` reports a healthy boot to
`bootctl`.

**It answers** each request that it receives, and refuses a request that it does not know. It decides what a caller may do from the kernel's word on who
is asking.

**It ends** by exiting or by a fault. A fault ends that task only. The kernel records it, revokes its lease and takes back its DMA memory, and the rest of
the system goes on. Its ordinary memory, its place in the task table and its interrupt line come back only when somebody destroys what is left of it.

**Nothing acts when a real service faults.** The kernel records it, and that is all. `service-manager` can watch a service, report its fault, remove what is left of it, and start it again within a
limit. `init` asks it to do so for one test service and for no other (row 56 of [Known Limitations](../releasing/v1-limitations.md#row-56)).

A service has no heap, and must not use a `static mut`: its image is mapped without the right to write.

## 2. The services

### The service plane

Every program under `crates/services/` and `crates/drivers/`. The `service-table` check fails when one is missing here, or when a row names none.

| Service | What it does today | Requirement |
|---|---|---|
| `init` | The first task. Starts every other service, reads the store and the boot-control block, publishes how the boot went, and passes on bytes typed at the console as test triggers | FR-BOOT-002 |
| `service-manager` | Counts the services that are ready, reports the health of the boot to `bootctl`, and tells `init` when four of them are up. Restarts one test service | NFR-REL-002 |
| `cap-broker` | Gives a service an endpoint capability while it asks for one, by a policy that is part of its code | FR-SEC-001 |
| `auditd` | Prints the audit trail of the kernel on the console, as JSON Lines. Stores nothing | FR-AUD-001 |
| `storaged` | Reads and writes the disk ([Storage](./storage.md)) | FR-SVC-003 |
| `bootctl` | Holds the boot-control block, and decides on tries, confirmation and rollback ([Boot & Upgrade](./boot-upgrade.md)) | FR-BOOT-003 |
| `semantic-stream` | Takes the nodes that services publish and gives them to the presentations ([Semantic Streams & ABDD](./abdd-semantic.md)) | FR-SEM-001 |
| `proxy-text` | Shows the nodes as text | FR-SEM-002 |
| `proxy-braille` | Shows the same nodes as uncontracted braille cells, on the console. No braille display is driven | FR-SEM-002 |
| `measuredd` | Keeps the measurement chain. It holds one event, the digest of the service images | FR-BOOT-001 |
| `attestd` | Makes a record of the boot, signed with a development key that everybody can know | NFR-SEC-004 |
| `diagnosticsd` | Builds a diagnostic bundle in memory and says which parts are missing | FR-AUD-002 |
| `fleetd` | When a byte is typed, asks `diagnosticsd` for a bundle and reports it | (fleet) |
| `driver-uart` | Receives the bytes typed at the console, one interrupt for each, and passes them to `init` | FR-SVC-001 |
| `driver-virtio-net` | Looks for a network device in the eight virtio places, reports what it found, and exits. It moves no packet | FR-SVC-001 |
| `configd` | **Partly a stub.** Checks a short list that is compiled into it, and answers with its length. It loads, applies and records no configuration | FR-SVC-005 |
| `devmgr` | **Partly a stub.** Prints the devices of the built-in board profile and exits. It discovers nothing and starts no driver | FR-SVC-002 |
| `upgraded` | **Partly a stub.** Asks for an update index, says that it got none, and exits | FR-BOOT-003 |
| `verifyd` | **Verifies nothing.** Answers every request with `REFUSED` | FR-BOOT-001 |
| `recoveryd` | **Recovers nothing.** Answers every request with an error that names what is missing | FR-SEC-004 |
| `secure-transportd` | **Opens no channel.** Its handshake is a stub that always fails, and it has no way to receive from a network | FR-SEM-004 |
| `rootfsd` | **Does nothing yet**, says so, and exits | FR-SVC-003 |
| `snapshotd` | **Does nothing yet**, says so, and exits | FR-SVC-004 |
| `powerd` | **Does nothing yet**, says so, and exits | FR-KRN-006, NFR-GRN-001 |
| `netd` | **Does nothing yet**, says so, and exits | FR-SVC-001 |
| `syncd` | **Does nothing yet**, says so, and exits | (fleet) |
| `driver-virtio-blk` | **Does nothing yet**, says so, and exits. `storaged` drives the block device | FR-SVC-001 |
| `summaryd` | **Does nothing yet.** It has no image in the kernel, and is never started | (fleet) |
| `sample-service` | Publishes and receives as an example, and is used by tests | FR-DEV-001 |
| `example-service` | The service that the SDK's guide shows. It is built, and is not part of any image | FR-DEV-001 |
| `svc-fault`, `svc-timeout`, `svc-presentation-fault`, `svc-presentation-liar`, `neg-test` | Test services: they fault, stay silent, claim rights they do not have, and try what must be refused | (tests) |

## 3. What the unfinished ones are for

Several services above do little or nothing yet. This is the job that the design gives them. Each must hold its [design rules](../design-rules/).

| Service | Its job |
|---|---|
| `service-manager` | Start, stop and restart every service: the order, by what each one needs; its health; a limit on restarts; a report of its state. **No more than that.** It must not grow into a system of its own |
| `configd` | Load a configuration, check it, make a plan, apply it, record it, and go back to the last one. Nothing is applied directly. It can show what a change would do without making it |
| `devmgr` | Find the devices, choose the driver for each, start it, deal with a driver that crashes, and report what is there |
| `driver-virtio-blk` | Drive the block device, so that `storaged` has no authority over a device |
| `verifyd` | Decide whether a release, a system image or a policy is signed by a trusted key, is fresh, and fits this node |
| `rootfsd` | Hand out the parts of the system image, each checked by its digest. It can only read |
| `upgraded` | Write a checked system into the slot that is not running, and make it the candidate |
| `snapshotd` | Record the state of the node at the moments that matter: a boot, an upgrade, a confirmation, a rollback |
| `recoveryd` | Show what failed, list the snapshots, export the diagnostics, and choose a rollback after a person has confirmed it. It is not a shell |
| `powerd` | Report the energy and the time that is used. It observes, and controls nothing |
| `netd`, `secure-transportd` | Carry sessions to a few named servers, each encrypted and authenticated. There is no general socket |
| `syncd`, `summaryd` | Exchange signed snapshots and summaries between the nodes of a fleet |

## 4. Limits today

| Limit | Row |
|---|---|
| No real service is watched or restarted | 56 |
| A task that waits for a service which has ended waits for ever | 55 |
| One service that never yields stops all others | 52 |
| Several services do little or nothing yet, and every boot starts them | 48 |
| Some services hold more authority than they use | 58 |
| No network | 25 |
| No command can be typed at a node | 57 |
