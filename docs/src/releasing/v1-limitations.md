# Known Limitations

**Read against the tree at:** 0.57

What a node does not do today, or does in a way that can surprise you. Everything that the project knows is here. If a page promises more than this one allows, that page is wrong.

- **A number belongs to one limitation for ever.** Other pages say *row 42* and mean it. When a limitation is gone, its row leaves this page, and its number is not used again. The longer
  history of rows 1 to 51 is in [the record](../history/limitations-record-to-0.57.md).
- **The last column says where more is written:** an entry of the [errata register](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md) (`E-…`), a decision (`RFC-…`), a requirement (`FR-…`) or a [non-goal](./v1-non-goals.md) (`N…`).
- What Fjell will *never* do is in [Non-Goals](./v1-non-goals.md). What each requirement still lacks is in [Status of the Requirements](../requirements/requirements-status.md).

## What a node cannot do

| # | Limitation | More |
|---|---|---|
| <a id="row-1"></a>1 | **Fjell runs only in the QEMU emulator.** There is a profile for the VisionFive 2 board, and no board was ever started with it. The kernel checks the header of a board's device tree and reads nothing else from it | **E-004**; [VisionFive 2](../deployment/starfive-visionfive2.md) |
| <a id="row-2"></a>2 | **It uses one processor core.** There is no scheduling over several, and no locking between them | — |
| <a id="row-3"></a>3 | **There is no POSIX:** no file descriptors, no `fork`, no signals, no terminals | N1 |
| <a id="row-8"></a>8 | **Two presentations exist, and both only write text to a serial console.** One writes plain text, the other braille cells. No person can answer the node. See [below](#accessibility-and-inclusion--what-does-not-exist-yet) | RFC-0.33-002 |
| <a id="row-25"></a>25 | **There is no network.** `driver-virtio-net` finds a network device and moves no packet. `netd` does nothing. `secure-transportd` prints `handshake failed` on every boot, because no handshake is written | **E-122** |
| <a id="row-28"></a>28 | **There is no transport for large data.** It goes in parts of 32 bytes. The largest message of the semantic stream has 4,624 bytes and needs 147 round trips. A memory region that can be lent and taken back is meant to replace this, and has no date | RFC-0.49-002; [IPC](../external-design/ipc.md) |
| <a id="row-42"></a>42 | **A node cannot be updated.** Nothing on it writes a second system image, the disk has no place for one, and the kernel is not started from a slot. So a node whose health check fails has nothing to go back to. A new version means replacing the image from outside. What exists is the signing and checking of bundles on the host, the rule against going back to an older version, and the boot-control block | E-178; FR-BOOT-003 |
| <a id="row-44"></a>44 | **The display shows how the boot went, and nothing after that.** A later failure is on the serial console only. **Do not rely on the display of a node older than 0.57:** on every boot it reported checks, a confirmed slot and snapshots that were not real | RFC-0.57-007 |
| <a id="row-47"></a>47 | **The SDK has no lasting store, no audit records, and no interface for configuration, for receiving a capability, or for tests.** A service reaches the store only through the messages of `storaged`, and only if the table in `storaged` names it | FR-DEV-001; [Cookbook](../sdk/cookbook.md) |
| <a id="row-48"></a>48 | **Several services start and do no work.** `rootfsd`, `snapshotd`, `driver-virtio-blk`, `powerd`, `netd` and `syncd` say so and exit. `recoveryd` answers every request with an error. `devmgr` prints a table that is built into it, and `configd` checks a manifest that is built into it. So there is no device manager, no configuration, no system file service and no power management, and nothing selects a smaller set to start. [Services](../external-design/services.md) says what each one does | FR-BOOT-002, FR-SVC-002, FR-SVC-003, FR-SVC-005, FR-AUD-004, FR-KRN-006 |
| <a id="row-51"></a>51 | **You cannot get the state of a node out of it, or ask it for a part.** The design asks for TOML, JSON Lines, CSV or Markdown. What exists is the text on the console, for one boot. `diagnosticsd` builds a bundle in memory, and its one way out is the network (row 25) | FR-AUD-001, FR-AUD-002 |
| <a id="row-57"></a>57 | **There is no command on a node, and no way to enter one.** No service takes an instruction from a person. The only input that does anything is the test input of row 62 | FR-SVC-006, FR-SEM-005 |

## What a running service cannot rely on

| # | Limitation | More |
|---|---|---|
| <a id="row-52"></a>52 | **A service that never yields stops the node for ever.** No timer interrupts it, because the kernel never switches the timer on. Every other service stops with it, and nothing says so | **E-200** |
| <a id="row-69"></a>69 | **A service that starts and stays silent is not noticed in time.** `service-manager` waits for news from the services that it knows, and measures the wait by the number of messages it has received, not by a clock. So when everything is quiet, the limit is never reached. And a service that nobody registered is not waited for at all. No test shows that a missing service is ever reported | RFC 058; [CHECK-005](../contributing/tests-and-checks.md) |
| <a id="row-55"></a>55 | **A call may never end.** Its caller waits for ever if the service has faulted or exited, or if it took another call before it answered this one | [CALL-005, CALL-006](../design-rules/authority.md) |
| <a id="row-68"></a>68 | **A presentation that does not wait for its wake-up stops the stream.** The stream wakes a presentation with a message that it has to take. One that was taken over, or hangs in that moment, does not take it. Then the stream waits, and with it whoever publishes next: during the start, that is `init` | **E-217**; [PROXY-004](../design-rules/semantic.md#presentations) |
| <a id="row-56"></a>56 | **Nobody notices when a real service fails.** `service-manager` watches the services that are registered with it, and only a test service ever is. Any other service that faults stays down until the next boot, and the health check does not see it | RFC 058; [Services](../external-design/services.md) |
| <a id="row-18"></a>18 | **A service can read a clock, and cannot wait for a time.** It can only ask again and again. The clock starts at an undefined moment, so only differences mean something | RFC-0.42-002 |
| <a id="row-19"></a>19 | **A healthy disk that is slow can fail a boot.** `storaged` gives up after 500,000 rounds of asking, about seven seconds where it was measured. If a first write fails so, the boot ends with `M6: block I/O error`. If a boot-control write does, the boot goes on and says so. If a read does, the store is refused. Nothing wrong is written, and the next boot usually works. **Not measured:** a write that follows one which timed out and is still with the disk | E-104 |
| <a id="row-12"></a>12 | **Revoking a lease does not take back what is already mapped.** Every later call with the capability fails. But a window onto a device, or a DMA page, stays usable until the task gives it up or ends. **And nobody can take a running service's first capabilities away:** `init` owns their leases and has exited. Only a test program holds the right to revoke another's lease | RFC-0.48-001, RFC-0.49-002 |
| <a id="row-21"></a>21 | **At most 128 leases at a time, and 16 for one owner.** Each limit has its own error | RFC-0.46-001 |
| <a id="row-31"></a>31 | **At most 64 device mappings at a time, and 16 for one task.** Each limit has its own error. Four tasks at their limit fill the table | RFC-0.51-002 |

## Authority and isolation

| # | Limitation | More |
|---|---|---|
| <a id="row-53"></a>53 | **A driver can reach all memory through its device.** There is no IOMMU, so a device reads and writes any address that it is told. Whoever holds the registers of a virtio device must be trusted like the kernel: `storaged`, `driver-virtio-net`, the test program, and `init`, which only looks which devices there are. **And a DMA page is freed without stopping the device:** a request that is still running then writes into memory that may belong to somebody else | **E-201** |
| <a id="row-54"></a>54 | **Two calls need no capability and reach beyond the caller.** Any task can write to the serial console, and any task can read the address of the virtio region. A design for the second call exists, [and was not built](../requirements/designs-not-built.md#boards-and-processors) | [TRAP-007](../design-rules/kernel.md); I1 of the [direction](../identity/v1-direction.md) |
| <a id="row-58"></a>58 | **Some authority is still wider than its use.** Every program can tell `service-manager` that it is ready, and most never do. The two programs that use one virtio device each can reach all eight (row 53). And nothing compares the rules of the broker with what a service needs. Everything else that a program is given at its start has a call that uses it, and `capability-topology` fails for a right that has none. Its few exceptions stand beside it in the source, each with its reason | RFC-0.28-001; FR-SEC-001 |
| <a id="row-67"></a>67 | **A flood of messages can hide a critical one from a person.** Each presentation has a queue of 8 KiB. When it is full, a new message is dropped, whatever its severity, and no sender has a limit. An accepted decision asks for the opposite. The code for it is in `proxy-text`, and nothing calls it | **E-210**; [PROXY-006](../design-rules/semantic.md#presentations) |
| <a id="row-49"></a>49 | **The stream to a presentation is protected by capabilities and by nothing else.** No message is signed, nobody checks its number, and no repeated message is refused. `fjell-sxt-crypto`, the cryptography for a channel to the outside, is development code that no service uses, and its AES may leak a key through timing | FR-SEM-004; [Security & Trust](../external-design/security-trust.md) |
| <a id="row-26"></a>26 | **The broker holds what it hands out.** `cap-broker` can only pass on a right that it has, so it could also use it. The list is short, and is reviewed by hand | RFC-0.46-002 |
| <a id="row-46"></a>46 | **The page mapper does not refuse a page that is both writable and executable.** No page is mapped so today, because every caller asks for the right thing. One wrong call would be carried out | I7 of the [direction](../identity/v1-direction.md) |
| <a id="row-62"></a>62 | **Every image contains test programs and test input.** `neg-test` runs on every boot and holds more authority than any real service: it can revoke any lease, start tasks and restart the machine. For a short time at the end of the start, eight letters on the serial console each begin a test. One restarts the machine, and two start a presentation that crashes or lies. A virtio balloon device keeps the text presentation from starting. **Whoever can write to the console can do this** | RFC-0.33-001, RFC-0.34-001 |

## Keys, signatures and measurement

| # | Limitation | More |
|---|---|---|
| <a id="row-6"></a>6 | **A node has no key that it trusts.** No node is given one, and no service would use it. There is no command that makes one for development either: the old one reached no node, and was removed at 0.57 (E-212). It comes back with the check that uses a key. How a node in the field gets its first key is [decided](../design-rules/trust-and-recovery.md#keys), and not built | RFC-v0.17-001; [Keyring](../architecture/v0.3-002-keyring.md) |
| <a id="row-14"></a>14 | **Only the service images are measured, and the result is compared with nothing.** The kernel's own image, the configuration and the running state are not measured. Nothing on a node verifies a release, a system image or a policy. A chain from a node older than 0.57 holds three more events that say so, and they mean nothing | RFC-0.38-001, RFC-0.57-007; [Measurement](../architecture/measurement-and-attestation.md) |
| <a id="row-13"></a>13 | **The attestation record proves very little.** Most of what it has a place for is marked as absent. It holds no number of the boot, so the records of two boots cannot be told apart. Its key is in the source code, so anybody can sign one. *Available*, in a diagnostic bundle, means that a record was fetched, and nothing more | RFC-0.40-001, RFC-0.57-002 |
| <a id="row-15"></a>15 | **A service could record only half of a digest.** `APPEND_EVENT` carries 16 of the 32 bytes. No service sends one today, and it must be widened before one does | RFC-0.39-001 |
| <a id="row-23"></a>23 | **The measurement log and the attestation record cannot be read from outside.** Only a digest of each can be asked for | RFC-0.44-001 |
| <a id="row-50"></a>50 | **A node notices damage to its disk, and not tampering.** Each record in the store has a CRC32, and whoever can write the disk can compute a new one | NFR-SEC-003, FR-BOOT-001 |
| <a id="row-5"></a>5 | **Nobody has checked that a key is erased from memory after its use.** This is about the signing tools on the host | N23 |

## Starting, storing and recovering

| # | Limitation | More |
|---|---|---|
| <a id="row-34"></a>34 | **A node that cannot read its store does not start, and cannot repair it.** It stops so that nothing is overwritten, and no input can make it clear a store. A store with a damaged end keeps its valid part and starts. No service keeps its state there yet | RFC-0.54-001; [ADR-0.55-001](../adr/ADR-0.55-001-no-in-image-authority-to-destroy-the-state-store.md) |
| <a id="row-40"></a>40 | **A node records nothing about its boots when it cannot read, or does not understand, the other boot-control copy.** That copy may hold what a newer version decided, so nothing is written over it. The node starts and decides in memory, and the console says `boot-control NOT written back`. A disk that reports a half-written sector as unreadable can bring a node here after a power cut. This was not observed, and QEMU's disk does not do it. **Version 0.56.0 writes over such a copy** | RFC-0.57-005 |
| <a id="row-41"></a>41 | **On such a node, a new version that hangs would be started again for ever.** The number of tries cannot be recorded, so it never runs out. No node can reach this today, because nothing stages a second slot. **Whatever does so first must refuse on such a node,** and no code holds that yet | RFC-0.57-005 |
| <a id="row-43"></a>43 | **The recovery guide covers one failure:** a store that is refused or damaged. For anything else it says which evidence to keep. There is no repair, no revocation of a key, and no recovery of a fleet | E-179; [Recovery guide](../operations/recovery-guide.md) |
| <a id="row-60"></a>60 | **A write is safe against a power cut only if the disk makes it so.** `storaged` does not ask whether the disk has a write cache, and never sends a flush. QEMU's disk, as the tests use it, needs none. Another may | [Storage](../external-design/storage.md) |

## Records and evidence

| # | Limitation | More |
|---|---|---|
| <a id="row-37"></a>37 | **No audit record survives a power cycle.** A format for it exists, and nothing writes or reads it. The trail goes to the serial console of the machine, and nowhere else | **E-156** |
| <a id="row-11"></a>11 | **Many refusals leave no record.** These do: a refused message; a refused installation, copy, narrowing or deletion of a capability; a refused binding to a lease or revocation of one; and an unknown call. These do not: a refused device mapping, DMA memory, interrupt, new task or end of one, new lease, restart, or reading of the trail. Nor does anything that a service refuses, because no service can write a record | RFC-0.40-002, RFC-0.57-012 |
| <a id="row-45"></a>45 | **Some uses of authority leave no record when they succeed:** mapping and unmapping a device, DMA memory, binding an interrupt, restarting the machine, and the capabilities that every task is given when it is created | I4 of the [direction](../identity/v1-direction.md) |
| <a id="row-66"></a>66 | **A program that sends many messages can push important records out of the audit trail.** Every message is recorded. The ring holds 256 records, and drops each new one when it is full. The trail then says how many are missing, and not which. So a revocation or a fault can be among them | [AUD-013](../design-rules/audit.md#the-trail) |
| <a id="row-61"></a>61 | **The trust report does not say what authority a service has.** It lists the manifest of one example, counts two words in the source, and gives the size of each service image without its digest | **E-207**; [Trust Report](../dev/trust-report.md) |

## How Fjell is tested and maintained

| # | Limitation | More |
|---|---|---|
| <a id="row-29"></a>29 | **Much of the kernel is tested only by starting it.** It cannot be built for the host. Its scheduler, leases, capability rules, frame allocator and checks of user addresses are in libraries with tests of their own. The rest is held by tests in the emulator, or by nothing | RFC-0.50-001 |
| <a id="row-4"></a>4 | **The reference service of the SDK has not been tested over real messages.** `fjell-config-sync` is tested on the host, by calling its functions | N21 |
| <a id="row-64"></a>64 | **Two checks compare text where they should understand it.** The readiness check counts a line as done when it contains `DONE (`, even in *NOT DONE (…)*. The errata check takes any word with `clos` in it, such as *disclosed*, for *closed*. Neither is wrong about a line that exists today | **E-014** |
| <a id="row-65"></a>65 | **Two binary formats are described only by the code that writes them:** audit records and network descriptors. Every other format that is stored or sent has a generated description, and a check compares it with the code | **E-073** |
| <a id="row-63"></a>63 | **The process for security reports has never been used.** No report has come, and there was no rehearsal. The times that it names are aims, because the project has one maintainer | RFC-0.32-004; [Advisory process](../security/advisory-process.md) |

## Accessibility and inclusion — what does not exist yet

Fjell gives meaning to a presentation, and the presentation decides how a person receives it. **That is a property of the design. Nothing here was ever tried by a person who needs it.**

| | What a person should know |
|---|---|
| **Two presentations** | `proxy-text` writes text. `proxy-braille` writes the same entries as braille cells. Both write to a serial console. There is no speech, and no simplified form |
| **The braille is not a standard one** | It is a small set of rules without contractions (`crates/fjell-braille`). No braille reader has read it, and no braille display has shown it |
| **No device** | QEMU has no audio device and no braille display. A presentation can write what such a device would need, and nobody can hear or feel it |
| **No way to answer** | A person cannot choose, confirm or refuse through any presentation. `proxy-text` never reads input, [by decision](../adr/ADR-v0.5-005-proxy-text-no-input.md). The other way that the decision names is not built, and how a person should answer is an open design question |
| **Little is shown** | Only `init` and one sample service write to the stream. What a person sees is how the boot went, and not how a running node is |
| **The text is English** | Each text has a number, for a translation or a simpler wording, and no list of such texts exists. The presentation shows the English sentence |
| **What is left out** | Neither presentation shows which right an action needs, whether it can be undone, or when a message expires. This must change before a person can answer |
| **Text can be missing** | When a presentation is behind by more than 8 KiB, new entries are dropped, and a critical one is dropped like any other (row 67). **The console says so, and the presentation does not.** A line of more than 160 bytes is split, and marked `[cont]` |
| **A stuck presentation stays stuck** | If it crashes or stops asking, the node goes on without it, except in one moment (row 68). The console says so when entries are waiting. Nothing starts it again |
| **It can show what is not true** | A person cannot compare what a presentation shows with the node's own record. This is threat T23 of the [threat model](../security/threat-model-v1.md), and it has no defence. It cannot change what another presentation shows |
| **No standard is claimed** | Fjell was not tested against EN 301 549, Section 508, WCAG or any other, and not with people. The same is true of its command-line tools |
| **Nothing adapts to a person** | No Personal Proxy exists (FR-SEM-003). There are no applications either |
