# Audit Event Format

**Read against the tree at:** 0.57

Defined in `crates/formats/fjell-audit-format/src/lib.rs`.

Each `AuditEvent` carries: `seq` (monotonic), `tick`, optional `task` index, `kind`, `arg0`, `arg1`, `result` (zero on success, a negative `SysError` value
on failure). The drain (`sys_audit_drain`) hands user space the fixed-size binary form, `AuditRecordBin`, whose layout is asserted at compile time;
`auditd` prints each drained record as a JSON line on the console and persists nothing. `AuditPersistRecord` and `AuditLogHeader` define an on-store log format that nothing yet writes or reads (E-156).

The kernel ring (`crates/fjell-kernel/src/audit/ring.rs`) is append-only with a fixed capacity. When it is full, **the newest record is dropped** and
`dropped_count` is incremented; existing records are not overwritten.
