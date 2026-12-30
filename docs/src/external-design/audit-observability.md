# External Design — Audit & Observability

**Read against the tree at:** 0.57

*Subsystem 6 of 9. Anchored to FR-AUD-001…005, NFR-SEC-003/004 and
`fjell-kernel/src/audit/`, `fjell-audit-format`, `fjell-auditd`.*

## 1. Responsibility

The audit subsystem lets an operator or external tool read current system state
safely (FR-AUD-001) and preserves a tamper-evident, ordered record of security-
relevant events (FR-AUD-003…005, NFR-SEC-003/004). It is also meant to
support human-readable state export (FR-AUD-002). Auditability is a first-class requirement,
not a bolt-on.

**What is built, stated here because §2 claimed more from `0.21.2` (tagged
2026-07-23) until 2026-12-05:** the kernel records, the drain syscall works, and `auditd` renders the
trail to a console on the machine. **Nothing is persisted** — the preservation
in the paragraph above is the subsystem's responsibility, not its present state
(**E-156**).

## 2. External surface

### Continuous audit API (FR-AUD-001)

Read-only by design. The kernel maintains an audit ring buffer; user space
drains it with `sys_audit_drain(cap_handle, buf_va, buf_len)`, which requires an
`AuditDrain` capability. The syscall returns the count of events dropped due to
ring overflow since the last drain, so consumers can detect loss.

A consumer that has drained the ring empty parks in `sys_audit_wait(cap_handle)`,
which takes the same `AuditDrain` capability and returns when the ring is non-empty
(at once, if it already is). It is a syscall of its own rather than `sys_audit_drain`
blocking when empty, following the `IrqBind` / `IrqAck` / `IrqWait` idiom; a wake on the
ring grants authority over nothing, so it needs no right of its own. The ring has one
consumer, so a second task asking to wait while another is parked is refused
(`BadState`). It reports in `a1` whether it parked the caller (`1`) or returned at once
because the ring was already non-empty (`0`) -- a plain word, meaningful when the call
succeeded; `auditd` says `auditd: wait did not park` for the second, and the `audit`
tier requires that line inside its lost-wakeup sweep so the sweep cannot stop testing
unnoticed. (RFC-0.41-001, R11.)

Each record the kernel appends carries the **slot of the task that was running** when the
kernel trapped (`0xFFFF` before the first task is scheduled) and a **logical tick**, the
number of traps taken so far. The timer interrupt is deliberately never enabled in this
kernel, so there is no wall-clock tick; a trap is the unit in which everything happens, and
the count orders a record against its neighbours deterministically. `auditd` prints both
after `result`: `{"seq":N,"kind":"…","arg0":N,"arg1":N,"result":N,"task":T,"tick":K}`, with
`"task":null` when the record concerns no task, so a number is never a slot by accident.
(RFC-0.41-006 R1.)

`auditd`, the consumer that renders the trail, drains **until the kernel reports the
ring empty** and then waits, so a record appended after boot reaches the console. It
prints a **gap notice**, `{"gap":{"dropped":N,"after_seq":S}}`, when a drain reports
that records were dropped: not an audited event (it has no `seq` and no `kind`), but the
statement that `N` records, which would have followed the record numbered `S`, were lost.

### Audit event kinds (as-built, `fjell-audit-format`)

`AuditKind` declares boot, VM map/fault, task create/switch/exit/fault, syscall,
unknown-syscall, capability copy/mint/delete/revoke/drop, lease-revoked, lease bind and revoke refused,
capability installed and install refused, and IPC send/recv/call/reply/denied. **The kernel appends most
of them, not all.** `VmMap`, `VmFault` and `Syscall` are declared and nothing appends them; `TaskSwitch` is
declared and not recorded (`RECORD_TASK_SWITCH` is `false`); `TaskCreate` is appended once, for `init`, not
for each spawn; `TaskQuantumExceeded` is dormant while the timer is off. `IpcDenied` is appended for an IPC
operation that fails, whatever the reason. **No user-space service can append a record**: the syscall table
holds `audit_drain` and `audit_wait` and no append.

### Append-only persistence (FR-SVC-004) — designed, not built

`AuditPersistRecord` and `AuditLogHeader` define an on-store append-only format
(RFC 041): a 40-byte record carrying the kernel's own fields plus a write
ordinal, under a 32-byte segment header whose `dropped_at_open` holds the global
drop count, so a gap would be accounted for rather than hidden.

**Nothing writes or reads either type.** `auditd` renders the trail to the
kernel UART and does nothing else with it: it holds no `storaged` capability,
*receives on no endpoint*, and has no write path of any kind.
No code outside the format crate uses `AUDIT_LOG_MAGIC` (`FJLAUDIT`), `AuditPersistRecord` or
`AuditLogHeader`; comments, docs and the ABI snapshot name them. **No audit record survives a power cycle**, and
the tamper-evidence and ordering above are properties the format would have if
something wrote it — not properties this system has.

*This section said `auditd` "persists them" and called the store tamper-evident,
under the heading **as-built**, until 2026-12-05. It was false at `0.21.2`, the
version this document then anchored to: `AuditPersistRecord` had no user outside its
own crate there either. Erratum **E-156**.*

### Plain-text export (FR-AUD-002)

*Intended:* state export in human-readable forms (TOML / JSON Lines / CSV / Markdown
summary per the requirement). *As built:* no such export exists. The console trail is JSON Lines, printed by
`auditd`. `diagnosticsd` builds a binary diagnostic bundle in memory and prints its availability flags; its
audit section is always unavailable, and its push path goes to `secure-transportd`, which fails.

## 3. Requirements coverage

| Requirement | Design response | As-built evidence |
|---|---|---|
| FR-AUD-001 Continuous audit API | Read-only `sys_audit_drain`; cap-gated | `trap/syscall.rs` `sys_audit_drain` |
| FR-AUD-002 Plain-text export | Human-readable export; diagnostic bundles | **Not met** (above). The console trail is JSON Lines |
| FR-AUD-003 Delegation audit | Cap create/mint/restrict/revoke emit events | **Partly met.** Copy, mint, delete, revoke and drop, lease revocation, and a refused lease bind, lease revoke or install emit events (`AuditKind::Cap*`, `Lease*`); there is no create or restrict kind |
| FR-AUD-004 Config-change audit | Config change/validate/apply/fail/rollback traceable | **Not built.** `configd` changes and applies nothing, and no audit kind concerns configuration |
| FR-AUD-005 Fault-event audit | Crash/restart/IPC-error/denial/device-anomaly standardized | **Partly met.** `TaskFault`, `IpcDenied` and `UnknownSyscall` are emitted; there is no restart kind and no device-anomaly kind |
| NFR-SEC-003 Tamper detection | Append-only store with header integrity | **Not built.** `AuditLogHeader` and `AuditPersistRecord` are defined and nothing writes them (**E-156**) |
| NFR-SEC-004 Auditability | Security events traceable after the fact | **Within one boot only** — the console trail. Nothing survives a power cycle (**E-156**) |
| NFR-ACC-004 Human readability | Export formats readable without special tools | The console trail is text (JSON Lines). There is no export |

## 4. Design contract: drop-visibility

Because the kernel ring is bounded, overflow is possible under load. Rather than
silently lose events, `sys_audit_drain` reports the drop count since the last
drain, and `auditd` turns it into a gap notice at the point in the trail where the loss
happened. This makes loss observable to the consumer **and to the person reading the
console** — an availability/honesty property that matters for audit integrity.

The ring drops the **newest** record when full, and a dropped record takes no sequence
number, so a gap cannot be read off the records' `seq`; the notice's `after_seq` is how
a reader finds it. Because of that direction, a record kind that can arrive without
bound would evict the bounded kinds that matter, so `TaskSwitch` is **not recorded** by
default (`audit::ring::RECORD_TASK_SWITCH`, a single constant): scheduling is telemetry,
and the trail is for events an operator must be able to account for afterwards.

## 5. As-built scope limits & gaps

- **No audit record survives a power cycle.** The persistence format is defined
  and nothing writes it (**E-156**); the trail reaches an operator's console on
  the machine and nowhere else. Most capability denials leave no
  record; a refused lease bind or revocation, a refused capability install, an
  unknown syscall and some refused messages do.
- The kernel ring is a fixed-capacity buffer (no kernel heap); sustained
  high-rate auditing beyond drain speed will report drops rather than block.
- State coverage of FR-AUD-001 is narrow: `init` publishes boot, measurement, attestation and service status
  nodes; **no power state and no device state is published**. The exhaustive live inventory is a
  post-v1.0 completeness item.

## 6. Related subsystems

Audit events originate in the [Kernel](./kernel.md) and
[Capability & Lease](./capability-lease.md) subsystems, are rendered — not
persisted (**E-156**) — by the [Services](./services.md) plane. Nothing protects their integrity: no
signature covers a record, and [Security & Trust](./security-trust.md) describes none that a node checks.
