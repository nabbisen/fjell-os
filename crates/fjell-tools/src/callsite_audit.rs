//! `cargo xtask callsite-audit` — static call-site conformance checks.
//!
//! Verifies that the security-critical code sites identified in the
//! architect review (v0.18), and the raw syscall sites, use the model-conformant
//! helper, not ad-hoc logic:
//!
//!   Check 1 (LEASE-CALLSITE-001): no `wrapping_add` on lease epoch bytes.
//!     Presence of wrapping_add in lease::revoke signals the pre-C6 pattern
//!     where epoch could silently wrap to 0. After C6, the kernel routes
//!     through `fjell_abi::lease::lease_revoke` which enforces retire-before-wrap.
//!
//!   Check 2 (CAP-CALLSITE-001): the minting path uses `is_subset_of`.
//!     cspace.rs's `mint` function must contain `is_subset_of`; the proved
//!     non-amplification predicate must be the enforced one.
//!
//!   Checks 4 and 5 (SYSCALL-CALLSITE-001 and -002; RFC-0.28-002, RFC-0.28-004) guard raw
//!   syscall `asm!` blocks; their allowlist enumerates deliberate exceptions to a
//!   prohibition, and is the policy.
//!
//! **BCB-CALLSITE-001 is retired (RFC-0.55-002 item C), and the rule it guarded
//! has not been lost.** RFC 023's rule is that `decide_bcb` (which replaced `select_bcb_mirror`, RFC-0.57-006 D1) is *called*
//! and never re-implemented. That rule used to be held by a text pattern over
//! source -- a heuristic that scanned the wrong directories for an unknown number
//! of releases (E-159) and then warned on a file that only printed a generation.
//! It is now held by the type system: `BootControlBlock::generation` is a
//! `BcbGeneration`, whose inner value is private and which has no ordering, so
//! outside `fjell-upgrade-format` a generation can be shown and compared for
//! equality and **cannot be ordered**, nor constructed. `decide_bcb`, in
//! that crate, holds the one comparison. A second selection written over a block's
//! generation does not compile.
//!
//! What that does not cover is named in the RFC and not claimed closed: a reader
//! of the encoded bytes, and the `Canon` stream `write_canonical` hands out, which
//! the frozen schema needs.
//!
//! ## RFC-v0.22-001 (Gate Integrity) rigor upgrade
//!
//! The previous implementation decided a check by `str::contains` over
//! (mostly) whole-file text: a token counted whether it appeared in a
//! comment, a string literal, a doc-string, or an unrelated function —
//! anywhere in the file. This module now:
//!
//!   1. Strips `//` and `/* */` comments and string-literal contents before
//!      any token search (`strip_comments_and_strings`), so a token
//!      mentioned only in prose or a log message can no longer satisfy a
//!      check.
//!   2. For checks 1 and 2, which are about *one specific function's*
//!      behaviour, locates that function by name and brace-matches its
//!      body (`find_function_body`), and searches only within it — not the
//!      whole file. A token present elsewhere in the file no longer counts.
//!
//! (Check 3 was the cross-file one, which could not be scoped to a function; it
//! is retired, above. The numbers of the others are kept, not reassigned.)
//!
//! No parser dependency is used, by design (RFC-v0.22-001 explicitly
//! rules this out) — brace-matching over pre-stripped text is sufficient
//! for these fixed, narrow checks.

use std::fs;
use std::process::ExitCode;

pub fn cmd_callsite_audit() -> ExitCode {
    println!("=== callsite-audit: static proof-callsite conformance ===");
    let mut pass = true;

    // ── Check 1: LEASE-CALLSITE-001 ────────────────────────────────────────
    {
        let path = "crates/fjell-kernel/src/lease/mod.rs";
        let src = fs::read_to_string(path).unwrap_or_default();
        match check_lease_callsite(&src) {
            CheckResult::Pass => {
                println!("  [PASS] LEASE-CALLSITE-001  no wrapping_add on lease epoch in {path}");
            }
            CheckResult::Fail(reason) => {
                eprintln!("  [FAIL] LEASE-CALLSITE-001: {reason} ({path})");
                pass = false;
            }
        }
    }

    // ── Check 2: CAP-CALLSITE-001 ──────────────────────────────────────────
    {
        let path = "crates/fjell-cap/src/cspace.rs";
        let src = fs::read_to_string(path).unwrap_or_default();
        match check_cap_callsite(&src) {
            CheckResult::Pass => {
                println!("  [PASS] CAP-CALLSITE-001  `is_subset_of` present in {path}");
            }
            CheckResult::Fail(reason) => {
                eprintln!("  [FAIL] CAP-CALLSITE-001: {reason} ({path})");
                pass = false;
            }
        }
    }

    // ── Check 4 (RFC-0.28-002, E-032): SYSCALL-CALLSITE-001 ────────────────
    {
        let violations = check_syscall_asm_callsite(std::path::Path::new("."));
        if violations.is_empty() {
            println!(
                "  [PASS] SYSCALL-CALLSITE-001  every asm!/global_asm! containing `ecall` outside \
                fjell-syscall and the kernel is on the allowlist by function name, with a system call number the check can read \
                and correct clobbers, and no IpcReply leaves a1..a5 unset; no .S file issues one"
            );
        } else {
            for v in &violations {
                eprintln!("  [FAIL] SYSCALL-CALLSITE-001: {v}");
            }
            pass = false;
        }
    }

    // ── Check 5 (RFC-0.28-004, E-033 widened): SYSCALL-CALLSITE-002 ────────
    {
        let violations = check_fjell_syscall_internal_registers(std::path::Path::new("."));
        if violations.is_empty() {
            println!(
                "  [PASS] SYSCALL-CALLSITE-002  every IpcRecv/IpcCall/IpcTryRecv/CapInspect \
                block inside fjell-syscall declares the registers that syscall writes; IpcReply sets a1..a5; \
                no IPC syscall that writes past a0 goes through the general wrapper"
            );
        } else {
            for v in &violations {
                eprintln!("  [FAIL] SYSCALL-CALLSITE-002: {v}");
            }
            pass = false;
        }
    }

    if pass {
        println!("callsite-audit: PASS (all checks satisfied)");
        ExitCode::SUCCESS
    } else {
        println!("callsite-audit: FAIL");
        ExitCode::FAILURE
    }
}

enum CheckResult {
    Pass,
    Fail(String),
}

/// LEASE-CALLSITE-001, scoped to the `revoke` function's body.
fn check_lease_callsite(src: &str) -> CheckResult {
    let stripped = strip_comments_and_strings(src);
    let Some(body) = find_function_body(&stripped, "revoke") else {
        return CheckResult::Fail(
            "could not locate `fn revoke` — cannot verify; update this audit if it was renamed"
                .to_string(),
        );
    };
    // The pre-C6 anti-pattern is `slot.epoch = <expr>.wrapping_add(1)` — a
    // direct epoch increment that wraps at u32::MAX. After C6, the kernel
    // routes through `fjell_abi::lease::lease_revoke`, which enforces
    // retire-before-wrap.
    if body.contains("epoch") && body.contains("wrapping_add") {
        CheckResult::Fail(
            "`wrapping_add` found in `revoke`'s body — epoch must go through \
             fjell_abi::lease::lease_revoke (C6); pre-C6 silent-wrap pattern detected"
                .to_string(),
        )
    } else {
        CheckResult::Pass
    }
}

/// CAP-CALLSITE-001, scoped to the `mint` function's body.
fn check_cap_callsite(src: &str) -> CheckResult {
    let stripped = strip_comments_and_strings(src);
    let Some(body) = find_function_body(&stripped, "mint") else {
        return CheckResult::Fail(
            "could not locate `fn mint` — cannot verify; update this audit if it was renamed"
                .to_string(),
        );
    };
    if !body.contains("is_subset_of") {
        return CheckResult::Fail(
            "`is_subset_of` not found in `mint`'s body — the proved \
             non-amplification predicate must be the enforced mint check"
                .to_string(),
        );
    }
    // Heuristic: a raw bitwise rights check inside the same function,
    // alongside `is_subset_of`, is not itself a failure (it may be
    // legitimate supporting logic) but is worth a human look.
    if body.contains("new_rights &") {
        eprintln!(
            "  [WARN] CAP-CALLSITE-001: raw `new_rights &` found alongside \
             `is_subset_of` in `mint` — verify the mint path still delegates \
             to the proved predicate."
        );
    }
    CheckResult::Pass
}

// ── Check 4: SYSCALL-CALLSITE-001 (RFC-0.28-002, E-032) ─────────────────────
//
// Shape 3 with a guard-owned allowlist (see the governing RFC's answer
// document): any raw syscall-issuing `asm!` block outside `fjell-syscall`
// is refused unless its `(file, enclosing function)` is named here, and an
// allowlisted site must still declare every register the kernel writes for
// that syscall as a correct clobber. Adding another hand-rolled block, or
// weakening one of those kept here, means editing this list — a
// reviewed, two-line diff, not a comment convention anyone could add next
// to their own new block.
//
// A syscall number's presence here does NOT mean "no wrapper exists" — it
// means this exact site is a test that must not go through the wrapper
// (`IpcCall`/22 has `sys_ipc_call4`; `call_by_hand` is here so that the
// kernel is what is tested). Per-syscall-number refusal was the wrong axis;
// see the answer document for why.
const ALLOWED_RAW_SYSCALL_SITES: &[(&str, &str)] = &[
    // RFC-0.57-008 A7: the blocks that stood here -- a 4-word `IpcCall` in `fjell-service-api` (`ipc_call4`, `ask`), in `fjell-init`
    // (`ipc_call`), in `proxy-text` and `svc-presentation-liar` (`ipc_call_action`), and the hand-written `IpcReply` blocks of `measuredd`,
    // `recoveryd`, `semantic-stream` and `fjell-service-api` (`reply`, `reply4`) -- are gone: each did what `sys_ipc_call4` or
    // `sys_ipc_reply4` does, and four of the five replies left a register unset that the kernel copied to the caller (E-183). None is
    // allowed here again: **no service issues an `IpcReply` by hand**.
    //
    // What remains is two kinds of test, each allowed by name and for the reason beside it.
    //
    // The IPC probes of RFC-0.57-008: the whole point is a call, a send, a receive and a reply issued with registers the library would
    // have set -- a count of zero with sentinels in all four, a tag naming five words, a tag claiming a capability -- so the kernel is what
    // is tested and the library is out of the way. (`reply_by_hand` still sets `a1`..`a5`: the D5 rule below holds for it too.)
    (
        "crates/services/fjell-neg-test/src/ipc_probe.rs",
        "reply_by_hand",
    ),
    (
        "crates/services/fjell-neg-test/src/ipc_probe.rs",
        "send_by_hand",
    ),
    (
        "crates/services/fjell-neg-test/src/ipc_probe.rs",
        "call_by_hand",
    ),
    (
        "crates/services/fjell-neg-test/src/ipc_probe.rs",
        "recv_dirty",
    ),
    // RFC-0.48-001: `svc-timeout` probes its boot capability with a send whose tag names 255 words, which every wrapper refuses to build
    // (each adds the count itself). The kernel refuses it `MsgTooLong` after the funnel has accepted the capability, which is the point.
    (
        "crates/services/fjell-svc-timeout/src/main.rs",
        "probe_send",
    ),
];

/// Directories this check does not scan: `fjell-syscall` is where raw
/// syscall asm belongs; `fjell-kernel` and `fjell-abi` are the RFC's own
/// non-goals (the kernel is the receiving side of a syscall, never the
/// issuing side, and `crates/fjell-kernel/src/task/user_image.rs` contains
/// literal encoded instruction bytes for synthetic test images, not a real
/// `asm!` block — excluding the directory makes that exclusion structural
/// rather than relying on the byte-encoding happening not to match).
/// `fjell-tools` is excluded too: this check's own test fixtures below are
/// string literals containing `"li a7, N"` as *sample source text*, not
/// real syscall sites, and the module is host-side dev tooling that never
/// runs as a service in the first place — confirmed live: before this
/// exclusion, this check found itself as ten violations.
const SYSCALL_CALLSITE_EXCLUDED_DIRS: &[&str] = &[
    "crates/fjell-syscall/",
    "crates/fjell-kernel/",
    "crates/fjell-abi/",
    "crates/fjell-tools/",
];

// ── Reading an `asm!` block ──────────────────────────────────────────────────
//
// RFC-0.57-008 round 1, R1. This check used to find a system call by how its number was *spelled*: `"li a7, N"`, then also
// `in("a7") N`. A reviewer put four other spellings into a service and the check passed each time (`in("a7") SyscallNumber::IpcCall as usize`,
// `"li a7,22"`, `in("a7") NR`, `"li x17, 23"`). A list of spellings has no end, so the rule is turned round: **an `asm!`, `global_asm!` or
// `naked_asm!` that contains `ecall` is refused outside `fjell-syscall` and the kernel unless its function is allowed by name**, whatever
// number it carries and however it writes it. Only for an allowed block is the number read at all, because the rules about what a block
// must set or declare (D5) can be judged only when it is known; a number that cannot be read is refused too.

/// One register operand of an `asm!` block: `in("a2") …`, `inlateout("x10") … => _`, `lateout("a7") _`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct AsmOperand {
    /// `in`, `out`, `inout`, `lateout`, `inlateout`.
    kind: &'static str,
    /// The register by its ABI name: `x10`..`x17` are read as `a0`..`a7`, so a block cannot hide a register behind its other name.
    reg: String,
    /// Where the operand's expression begins (just past the `)`), and where its construct began.
    expr_start: usize,
    construct_start: usize,
}

impl AsmOperand {
    /// The kernel reads this register, or the block hands it a value.
    fn is_input(&self) -> bool {
        matches!(self.kind, "in" | "inout" | "inlateout")
    }
    /// The block says the register may hold something else afterwards.
    fn is_output(&self) -> bool {
        matches!(self.kind, "out" | "inout" | "lateout" | "inlateout")
    }
}

fn abi_register_name(reg: &str) -> String {
    let reg = reg.trim().to_ascii_lowercase();
    if let Some(n) = reg.strip_prefix('x').and_then(|d| d.parse::<u32>().ok())
        && (10..=17).contains(&n)
    {
        return format!("a{}", n - 10);
    }
    reg
}

/// Every register operand in `block`, in the order written. Whitespace between the parts is free (`in ( "a2" )`).
fn asm_operands(block: &str) -> Vec<AsmOperand> {
    const KINDS: [&str; 5] = ["inlateout", "lateout", "inout", "out", "in"];
    let bytes = block.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if !(bytes[i].is_ascii_alphabetic() && (i == 0 || !is_ident_byte(bytes[i - 1]))) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < bytes.len() && is_ident_byte(bytes[j]) {
            j += 1;
        }
        let word = &block[i..j];
        let Some(kind) = KINDS.iter().find(|k| **k == word) else {
            i = j;
            continue;
        };
        let skip_ws = |mut at: usize| {
            while at < bytes.len() && bytes[at].is_ascii_whitespace() {
                at += 1;
            }
            at
        };
        let mut at = skip_ws(j);
        if bytes.get(at) != Some(&b'(') {
            i = j;
            continue;
        }
        at = skip_ws(at + 1);
        if bytes.get(at) != Some(&b'"') {
            i = j;
            continue;
        }
        let name_start = at + 1;
        let Some(name_len) = block[name_start..].find('"') else {
            i = j;
            continue;
        };
        let name_end = name_start + name_len;
        at = skip_ws(name_end + 1);
        if bytes.get(at) != Some(&b')') {
            i = j;
            continue;
        }
        out.push(AsmOperand {
            kind,
            reg: abi_register_name(&block[name_start..name_end]),
            expr_start: at + 1,
            construct_start: i,
        });
        i = at + 1;
    }
    out
}

/// A decimal or `0x` number at the start of `s` (after whitespace), with an optional integer suffix (`20usize`).
fn leading_number(s: &str) -> Option<u32> {
    let s = s.trim_start();
    let (digits, radix) = match s.strip_prefix("0x") {
        Some(hex) => (hex, 16),
        None => (s, 10),
    };
    let end = digits
        .find(|c: char| !c.is_digit(radix) && c != '_')
        .unwrap_or(digits.len());
    if end == 0 {
        return None;
    }
    u32::from_str_radix(&digits[..end].replace('_', ""), radix).ok()
}

/// `SyscallNumber::<Name>` at the start of `s` (after whitespace), as a number, when the name is one this check knows.
fn leading_variant_number(s: &str) -> Option<u32> {
    let rest = s.trim_start().strip_prefix("SyscallNumber")?.trim_start();
    let rest = rest.strip_prefix("::")?.trim_start();
    let end = rest
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    SYSCALL_VARIANT_NUMBERS
        .iter()
        .find(|(name, _)| *name == &rest[..end])
        .map(|(_, nr)| *nr)
}

/// Every `li a7, N` / `li x17, N` in the block's templates: `(construct start, construct end, number or None when N is not a number)`.
/// Whitespace is free (`"li a7,22"`, `"li   x17 , 23"`).
fn li_a7_templates(block: &str) -> Vec<(usize, usize, Option<u32>)> {
    let bytes = block.as_bytes();
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(rel) = block[from..].find("li") {
        let at = from + rel;
        from = at + 2;
        if at > 0 && is_ident_byte(bytes[at - 1]) {
            continue;
        }
        let mut k = at + 2;
        if !bytes.get(k).is_some_and(|b| b.is_ascii_whitespace()) {
            continue;
        }
        while bytes.get(k).is_some_and(|b| b.is_ascii_whitespace()) {
            k += 1;
        }
        let reg_start = k;
        while bytes.get(k).is_some_and(|b| is_ident_byte(*b)) {
            k += 1;
        }
        if abi_register_name(&block[reg_start..k]) != "a7" {
            continue;
        }
        while bytes.get(k).is_some_and(|b| b.is_ascii_whitespace()) {
            k += 1;
        }
        if bytes.get(k) != Some(&b',') {
            continue;
        }
        k += 1;
        out.push((at, k, leading_number(&block[k..])));
        from = k;
    }
    out
}

/// Is `tok` (`a7` or `x17`) written anywhere in `text` as a whole word?
fn mentions_a7(text: &str) -> bool {
    let bytes = text.as_bytes();
    for tok in ["a7", "x17"] {
        let mut from = 0usize;
        while let Some(rel) = text[from..].find(tok) {
            let at = from + rel;
            from = at + tok.len();
            let before_ok = at == 0 || !is_ident_byte(bytes[at - 1]);
            let after_ok = bytes.get(at + tok.len()).is_none_or(|b| !is_ident_byte(*b));
            if before_ok && after_ok {
                return true;
            }
        }
    }
    false
}

/// **The system call a block issues**, or why that cannot be read. Read from what sets `a7`: `li a7, N` / `li x17, N` in a template, or an
/// `in("a7")`/`in("x17")` operand that is a number or `SyscallNumber::<Name>`. Refused when the block sets `a7` in any other way (a
/// constant `NR`, `mv a7, a0`, a runtime value), when it names two different numbers, or when it sets none -- D5 cannot be judged on it.
fn syscall_number_of_block(block: &str) -> Result<u32, String> {
    let operands = asm_operands(block);
    let templates = li_a7_templates(block);
    let mut numbers: Vec<u32> = Vec::new();
    for op in operands.iter().filter(|o| o.reg == "a7") {
        if !op.is_input() {
            continue;
        }
        let expr = &block[op.expr_start..];
        match leading_number(expr).or_else(|| leading_variant_number(expr)) {
            Some(n) => numbers.push(n),
            None => {
                return Err(
                    "its a7 operand is neither a number nor a SyscallNumber this check knows"
                        .into(),
                );
            }
        }
    }
    for (_, _, nr) in &templates {
        match nr {
            Some(n) => numbers.push(*n),
            None => return Err("its `li a7` names something that is not a number".into()),
        }
    }
    // What is left once the forms read above are blanked must not set a7 any other way.
    let mut rest = block.to_string();
    let mut blank = |from: usize, to: usize| {
        rest.replace_range(from..to, &" ".repeat(to - from));
    };
    for op in operands.iter().filter(|o| o.reg == "a7") {
        let close = block[op.construct_start..]
            .find(')')
            .map_or(op.expr_start, |c| op.construct_start + c + 1);
        blank(op.construct_start, close);
    }
    for (from, to, _) in &templates {
        blank(*from, *to);
    }
    if mentions_a7(&rest) {
        return Err("it writes a7 in a way this check does not read (not `li a7, N` and not an `in(\"a7\")` operand)".into());
    }
    numbers.sort_unstable();
    numbers.dedup();
    match numbers.as_slice() {
        [] => Err("it sets no system call number".into()),
        [one] => Ok(*one),
        _ => Err(format!(
            "it names more than one system call number ({numbers:?})"
        )),
    }
}

/// For an `asm!` block that sets `a7` in a way the reader knows, the syscall; otherwise `None` (the general `ecall0`..`ecall3` helpers,
/// whose number is a runtime value, are such blocks, and are deliberately not judged per syscall).
fn syscall_number_in_block(block: &str) -> Option<u32> {
    syscall_number_of_block(block).ok()
}

/// Is `reg` an input of the block (`in`, `inout`, `inlateout`)?
fn block_sets_register(block: &str, reg: &str) -> bool {
    asm_operands(block)
        .iter()
        .any(|o| o.reg == reg && o.is_input())
}

/// Does the block declare `reg` as something the kernel may overwrite (`out`, `inout`, `lateout`, `inlateout`)?
fn block_declares_register_overwritten(block: &str, reg: &str) -> bool {
    asm_operands(block)
        .iter()
        .any(|o| o.reg == reg && o.is_output())
}

/// Is `reg` an input and **not** an output of the block (a plain `in`)?
fn block_has_register_as_plain_in(block: &str, reg: &str) -> bool {
    let ops = asm_operands(block);
    ops.iter().any(|o| o.reg == reg && o.kind == "in")
        && !ops.iter().any(|o| o.reg == reg && o.is_output())
}

/// **Registers an `IpcReply` must set** (RFC-0.57-008 D5). The kernel copies a reply's words to the caller, so a reply that leaves one
/// unset hands the caller whatever the replier last had in it (E-183). `a1` is the tag, `a2`..`a5` the words.
const IPC_REPLY_REQUIRED_INPUTS: &[&str] = &["a1", "a2", "a3", "a4", "a5"];

/// For every `IpcReply` (23) asm block in `stripped_src`: `(line, registers it does not set)`. A register is *set* if it is an input
/// (`in`, `inout` or `inlateout`, by either of its names). Used for the whole tree outside the exempt directories and for `fjell-syscall`,
/// so there is no place a reply can be written that this does not read.
fn ipc_replies_leaving_registers_unset(stripped_src: &str) -> Vec<(usize, Vec<&'static str>)> {
    let mut out = Vec::new();
    for (start, end) in find_asm_block_spans(stripped_src) {
        let block = &stripped_src[start..end];
        if syscall_number_in_block(block) != Some(23) {
            continue;
        }
        let missing: Vec<&'static str> = IPC_REPLY_REQUIRED_INPUTS
            .iter()
            .copied()
            .filter(|reg| !block_sets_register(block, reg))
            .collect();
        if !missing.is_empty() {
            out.push((1 + stripped_src[..start].matches('\n').count(), missing));
        }
    }
    out
}

/// The IPC syscalls whose kernel handler writes registers beyond `a0`: they may not be issued through the general `ecall0`..`ecall3`
/// helpers, which declare two of the six (RFC-0.57-008 D5). `IpcSend` writes `a0` only and may use them.
const IPC_SYSCALLS_NOT_FOR_THE_GENERAL_WRAPPER: &[&str] =
    &["IpcRecv", "IpcCall", "IpcReply", "IpcTryRecv"];

/// Every use of `SyscallNumber::<one of those>` in already comment-stripped `fjell-syscall` source that is **not** inside a bespoke `asm!`
/// block: that is a syscall number handed to a general wrapper. `(line, variant)`.
fn ipc_syscalls_through_the_general_wrapper(stripped_src: &str) -> Vec<(usize, &'static str)> {
    let spans = find_asm_block_spans(stripped_src);
    let mut out = Vec::new();
    for variant in IPC_SYSCALLS_NOT_FOR_THE_GENERAL_WRAPPER {
        let needle = format!("SyscallNumber::{variant}");
        let mut from = 0usize;
        while let Some(rel) = stripped_src[from..].find(&needle) {
            let at = from + rel;
            from = at + needle.len();
            // `IpcCall` must not match the start of a longer name.
            if stripped_src[from..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
            {
                continue;
            }
            if !spans.iter().any(|(s, e)| at >= *s && at < *e) {
                out.push((1 + stripped_src[..at].matches('\n').count(), *variant));
            }
        }
    }
    out.sort();
    out
}

/// Registers the kernel writes for a given syscall number, beyond `a0`/`a1`
/// (both already conventionally declared `inlateout` everywhere in this
/// tree; a future syscall violating that convention is a new finding, not
/// one this check's narrow scope claims to catch).
fn registers_requiring_inlateout(syscall_nr: u32) -> &'static [&'static str] {
    match syscall_nr {
        23 => &["a0"], // IpcReply: kernel writes the replier's own status into a0.
        22 => &["a2", "a3", "a4", "a5"], // IpcCall: sys_ipc_reply overwrites these on completion.
        _ => &[],
    }
}

/// **Every `asm!`-family block in one file that contains `ecall` and is not allowed by name, and every allowed one whose syscall cannot be
/// read or whose registers are wrong.** `allowed_fns` are the functions this file may issue a system call from (the allowlist's entries for
/// it). `stripped` is the file with comments removed and strings kept. Pure, so the shapes below are tested on text.
fn judge_ecall_blocks(path_s: &str, stripped: &str, allowed_fns: &[&str]) -> Vec<String> {
    let allowed_spans: Vec<(&str, usize, usize)> = allowed_fns
        .iter()
        .filter_map(|f| find_function_body_span(stripped, f).map(|(s, e)| (*f, s, e)))
        .collect();
    let mut violations = Vec::new();
    let spans = find_asm_block_spans(stripped);
    // The other half of the rule: an `ecall` in the code that is in no block found above. A template can come from a macro
    // (`asm!(t!(), …)` with `"ecall"` in `t!`), and a block whose end is misread is not found at all; both passed this check until the
    // review of round 2 tried them. Whatever the reason, an `ecall` this check cannot place is refused, not skipped.
    for (at, _) in stripped.to_ascii_lowercase().match_indices("ecall") {
        if !spans.iter().any(|(s, e)| at >= *s && at < *e) {
            violations.push(format!(
                "{path_s}:{}: `ecall` outside any asm! block this check can read — call the fjell-syscall wrapper; if this is a \
                 template or a block with an unusual string, write it as a plain asm! block in a function on the allowlist",
                1 + stripped[..at].matches('\n').count()
            ));
        }
    }
    for (start, end) in spans {
        let block = &stripped[start..end];
        if !block.to_ascii_lowercase().contains("ecall") {
            continue;
        }
        let line = 1 + stripped[..start].matches('\n').count();
        let Some((fn_name, _, _)) = allowed_spans
            .iter()
            .find(|(_, s, e)| start >= *s && start < *e)
        else {
            violations.push(format!(
                "{path_s}:{line}: an asm! block containing `ecall` is not on the allowlist (whatever system call it issues) — call the \
                 fjell-syscall wrapper, or add an entry here if none covers this shape"
            ));
            continue;
        };
        let nr = match syscall_number_of_block(block) {
            Ok(nr) => nr,
            Err(why) => {
                violations.push(format!(
                    "{path_s}:{line}: allowlisted site {fn_name} issues a system call this check cannot read: {why} — the rules about what a \
                     block sets and declares cannot be judged on it"
                ));
                continue;
            }
        };
        for reg in registers_requiring_inlateout(nr) {
            if block_has_register_as_plain_in(block, reg) {
                violations.push(format!(
                    "{path_s}:{line}: allowlisted site {fn_name} declares `{reg}` as a plain `in` — syscall {nr} requires `inlateout(\"{reg}\")` \
                     (the kernel overwrites it on completion)"
                ));
            }
        }
    }
    violations
}

/// An assembly file (`.S`, `.s`) outside the exempt directories that contains `ecall`: it cannot be read as a block and has no function to
/// name, so it is refused whole. (There are none; this keeps it so.)
fn judge_assembly_file(path_s: &str, src: &str) -> Vec<String> {
    if src.to_ascii_lowercase().contains("ecall") {
        vec![format!(
            "{path_s}: an assembly file containing `ecall` — a system call issued from a .S file is not read by this check; use the \
             fjell-syscall wrapper"
        )]
    } else {
        Vec::new()
    }
}

/// `workspace_root` is `.` for the real invocation (`cargo run`/`cargo
/// xtask` always run from the workspace root); tests pass an absolute path
/// computed from `CARGO_MANIFEST_DIR` instead, since `cargo test` runs test
/// binaries with the *crate's* directory as the working directory, not the
/// workspace's.
fn check_syscall_asm_callsite(workspace_root: &std::path::Path) -> Vec<String> {
    let mut violations = Vec::new();
    let Ok(files) = walk_rs(&workspace_root.join("crates")) else {
        return vec!["could not walk crates/ — cannot verify".to_string()];
    };

    // The allowlist must name functions that exist, or it would silently allow nothing and the check would pass for the wrong reason.
    for (path, fn_name) in ALLOWED_RAW_SYSCALL_SITES {
        let Ok(src) = fs::read_to_string(workspace_root.join(path)) else {
            violations.push(format!(
                "allowlist names {path}::{fn_name}, but the file could not be read"
            ));
            continue;
        };
        if find_function_body_span(&strip_comments_only(&src), fn_name).is_none() {
            violations.push(format!(
                "allowlist names {path}::{fn_name}, but that function could not be found \
                 — update this list if it was renamed or removed"
            ));
        }
    }

    let relative = |path: &std::path::Path| {
        path.strip_prefix(workspace_root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    };
    let excluded = |path_s: &str| {
        SYSCALL_CALLSITE_EXCLUDED_DIRS
            .iter()
            .any(|d| path_s.starts_with(d))
    };

    for path in &files {
        let path_s = relative(path);
        if excluded(&path_s) {
            continue;
        }
        let Ok(src) = fs::read_to_string(path) else {
            continue;
        };
        // Comments only — NOT strings: the `ecall` and the number live inside asm! template string literals by construction, so stripping
        // string contents (as the other checks correctly do for *their* token searches) would erase the very thing this check reads.
        // Comments still must be stripped: fjell-init's and fjell-proxy-text's own explanatory comments quote `"li a7, 22"` verbatim.
        let stripped = strip_comments_only(&src);
        let allowed_fns: Vec<&str> = ALLOWED_RAW_SYSCALL_SITES
            .iter()
            .filter(|(f, _)| *f == path_s)
            .map(|(_, name)| *name)
            .collect();
        violations.extend(judge_ecall_blocks(&path_s, &stripped, &allowed_fns));
        // RFC-0.57-008 D5: an `IpcReply` (23), allowed or not, sets `a1`..`a5`.
        for (line, missing) in ipc_replies_leaving_registers_unset(&stripped) {
            violations.push(format!(
                "{path_s}:{line}: IpcReply leaves {} unset — the kernel copies a reply's words to the caller, so it hands over whatever the \
                 replier last had there (E-183); set all of a1..a5",
                missing.join(", ")
            ));
        }
    }

    // Assembly files: `.S` and `.s`. (`files_with_extension` is exact on the case.)
    for ext in ["S", "s"] {
        let Ok(asm_files) = fjell_repo_scope::files_with_extension(
            &workspace_root.join("crates"),
            fjell_repo_scope::Scope::Working,
            ext,
        ) else {
            violations
                .push("could not list assembly files under crates/ — cannot verify".to_string());
            continue;
        };
        for path in asm_files {
            let path_s = relative(&path);
            if excluded(&path_s) {
                continue;
            }
            if let Ok(src) = fs::read_to_string(&path) {
                violations.extend(judge_assembly_file(&path_s, &src));
            }
        }
    }

    violations
}

// ── Check 5: SYSCALL-CALLSITE-002 (RFC-0.28-004, D3) ────────────────────────
//
// SYSCALL-CALLSITE-001 (above) exempts `fjell-syscall` entirely — the crate
// raw syscall asm legitimately belongs in. That total exemption is why
// RFC-0.28-002's own guard, built specifically to catch this defect class,
// never looked at the two broken helpers RFC-0.28-004 found living inside
// the crate it routes everyone else to. This check does not lift the
// exemption (`fjell-syscall`'s generic `ecall0`-`ecall3` helpers correctly
// stay unaudited per-syscall — see the governing RFC's answer document
// §5(b) for why "every block declares a0-a6" is shape 1's cost paid a
// second time). It adds one narrow, additional rule: a **bespoke**,
// syscall-specific raw block inside `fjell-syscall` — one that names its
// syscall either by the literal `"li a7, N"` template fragment or by
// `SyscallNumber::<Variant>` as its `a7` operand — must declare every
// register that specific syscall's kernel handler writes, for exactly the
// syscalls known to write past `a1`: `IpcRecv`(21), `IpcCall`(22, via
// the reply path — RFC-0.28-002's Finding 1), `IpcTryRecv`(24), `CapInspect`(14).

/// Registers a bespoke, syscall-specific block issuing this syscall must
/// declare as `inlateout`/`lateout` (not a plain `in`, and not omitted)
/// because the kernel writes each of them. Only the syscalls verified (RFC-0.28-004;
/// `IpcTryRecv`: RFC-0.57-008 A8) to write past `a1` are listed; every other syscall
/// number returns an empty slice and is not checked by this rule (the
/// crate's generic helpers issue many others, correctly, with no per-
/// syscall register knowledge — that is `ecall0`-`ecall3`'s whole point).
fn fjell_syscall_internal_required_registers(syscall_nr: u32) -> &'static [&'static str] {
    match syscall_nr {
        21 => &["a1", "a2", "a3", "a4", "a5", "a6"], // IpcRecv: the tag, the words and the RFC-055 sender identity.
        22 => &["a1", "a2", "a3", "a4", "a5"], // IpcCall: the reply's tag and words overwrite these on completion.
        24 => &["a1", "a2", "a3", "a4", "a5", "a6"], // IpcTryRecv: the same six as IpcRecv, when a message is pending (RFC-0.57-008 A8).
        14 => &["a1", "a2", "a3"],                   // CapInspect: kind, rights, badge.
        _ => &[],
    }
}

/// `SyscallNumber` variants this check recognises when a block names its
/// syscall symbolically rather than with a literal `"li a7, N"`.
const SYSCALL_VARIANT_NUMBERS: &[(&str, u32)] = &[
    ("IpcSend", 20),
    ("IpcRecv", 21),
    ("IpcCall", 22),
    ("IpcReply", 23),
    ("IpcTryRecv", 24),
    ("CapInspect", 14),
];

/// `workspace_root` is `.` for the real invocation; tests pass an absolute
/// path computed from `CARGO_MANIFEST_DIR` (see `check_syscall_asm_callsite`
/// for why `cargo test`'s working directory differs from `cargo run`'s).
fn check_fjell_syscall_internal_registers(workspace_root: &std::path::Path) -> Vec<String> {
    let path = "crates/fjell-syscall/src/lib.rs";
    let Ok(src) = fs::read_to_string(workspace_root.join(path)) else {
        return vec![format!("{path}: could not read — cannot verify")];
    };
    let stripped = strip_comments_only(&src);
    let mut violations = Vec::new();
    // RFC-0.57-008 D5: a reply sets `a1`..`a5`, and no IPC syscall whose handler writes past `a0` goes through the general wrapper.
    for (line, missing) in ipc_replies_leaving_registers_unset(&stripped) {
        violations.push(format!(
            "{path}:{line}: IpcReply leaves {} unset — the kernel copies a reply's words to the caller (E-183); set all of a1..a5",
            missing.join(", ")
        ));
    }
    for (line, variant) in ipc_syscalls_through_the_general_wrapper(&stripped) {
        violations.push(format!(
            "{path}:{line}: SyscallNumber::{variant} used outside a bespoke asm! block — the general ecall helpers declare two of the registers \
             this syscall's handler writes; issue it with a block of its own that declares them all (RFC-0.57-008 D5)"
        ));
    }
    for (start, end) in find_asm_block_spans(&stripped) {
        let block = &stripped[start..end];
        let Some(nr) = syscall_number_in_block(block) else {
            continue;
        };
        let required = fjell_syscall_internal_required_registers(nr);
        if required.is_empty() {
            continue;
        }
        let line = 1 + stripped[..start].matches('\n').count();
        for reg in required {
            if block_declares_register_overwritten(block, reg) {
                continue;
            }
            if block_sets_register(block, reg) {
                violations.push(format!(
                    "{path}:{line}: block issuing syscall {nr} declares `{reg}` as a \
                     plain `in` — the kernel overwrites it on completion"
                ));
            } else {
                violations.push(format!(
                    "{path}:{line}: block issuing syscall {nr} does not declare `{reg}` \
                     at all — the kernel overwrites it on completion"
                ));
            }
        }
    }
    violations
}

/// Find every `asm!`-family macro call's `[start, end)` byte span in already comment-stripped source (start at the macro's name, end just
/// past the matching close delimiter): `asm!`, `global_asm!`, `naked_asm!`, however the path before it is written (`core::arch::asm!`,
/// `::core::arch::asm!`, or a bare `asm!` after a `use`), with any spacing (`asm ! (`), and any of `(`, `[`, `{` as the delimiter. A macro
/// whose name merely ends in `asm` is read as one too: a block that hides behind a wrapper's name is read, not trusted.
fn find_asm_block_spans(stripped_src: &str) -> Vec<(usize, usize)> {
    let bytes = stripped_src.as_bytes();
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(rel) = stripped_src[from..].find("asm") {
        let at = from + rel;
        from = at + 3;
        let mut k = at + 3;
        while bytes.get(k).is_some_and(|b| b.is_ascii_whitespace()) {
            k += 1;
        }
        if bytes.get(k) != Some(&b'!') {
            continue;
        }
        k += 1;
        while bytes.get(k).is_some_and(|b| b.is_ascii_whitespace()) {
            k += 1;
        }
        if !matches!(bytes.get(k), Some(b'(' | b'[' | b'{')) {
            continue;
        }
        // The start of the macro's name: back over identifier bytes (`global_`, `naked_`).
        let mut name_start = at;
        while name_start > 0 && is_ident_byte(bytes[name_start - 1]) {
            name_start -= 1;
        }
        if let Some(close) = find_matching_delimiter(stripped_src, k) {
            out.push((name_start, close + 1));
            from = close + 1;
        }
    }
    out
}

/// Given the byte index of an opening `(`, `[` or `{`, return the index of its depth-matched closing delimiter. A delimiter inside a string
/// literal does not count (an asm template may well hold a `)`).
fn find_matching_delimiter(src: &str, open_idx: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    let mut i = open_idx;
    let mut in_string = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_string {
            match b {
                b'\\' => i += 1,
                b'"' => in_string = false,
                _ => {}
            }
        } else {
            match b {
                b'"' => in_string = true,
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i);
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

/// Like `find_function_body`, but returns the body's `[start, end)` byte
/// span in the (already stripped) source rather than a copied substring —
/// needed here to test whether a *different* found offset falls inside it.
fn find_function_body_span(stripped_src: &str, fn_name: &str) -> Option<(usize, usize)> {
    let needle = format!("fn {fn_name}");
    let bytes = stripped_src.as_bytes();
    let mut search_from = 0usize;
    loop {
        let rel = stripped_src.get(search_from..)?.find(&needle)?;
        let abs = search_from + rel;
        let before_ok = abs == 0 || !is_ident_byte(bytes[abs - 1]);
        let after_idx = abs + needle.len();
        let after_ok = bytes.get(after_idx).is_none_or(|b| !is_ident_byte(*b));
        if before_ok && after_ok {
            let open_rel = stripped_src.get(after_idx..)?.find('{')?;
            let open_abs = after_idx + open_rel;
            let body = extract_braced_body(stripped_src, open_abs)?;
            let body_start = open_abs + 1;
            return Some((body_start, body_start + body.len()));
        }
        search_from = abs + needle.len();
        if search_from >= stripped_src.len() {
            return None;
        }
    }
}

/// Strip `//` line comments and `/* */` block comments only — string
/// literal contents are left intact. See `check_syscall_asm_callsite`'s
/// comment for why this check needs that (unlike checks 1 and 2, which
/// use `strip_comments_and_strings` below).
///
/// `pub(crate)` for RFC-0.31-001 D2: `smoke.rs`'s kernel-marker check needs
/// the same "comments out, string contents in" reading of the same kernel
/// source, and a second copy of a comment parser is the duplicate-logic
/// defect this project keeps removing — not something to introduce while
/// closing an erratum about a list that was copied.
pub(crate) fn strip_comments_only(src: &str) -> String {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut out = String::with_capacity(n);
    let mut i = 0;
    let mut in_string = false;
    while i < n {
        let c = bytes[i];
        if in_string {
            out.push(c as char);
            if c == b'\\' && i + 1 < n {
                out.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if c == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if c == b'"' {
            in_string = true;
            out.push(c as char);
            i += 1;
            continue;
        }
        if c == b'/' && i + 1 < n && bytes[i + 1] == b'/' {
            while i < n && bytes[i] != b'\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if c == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
            out.push(' ');
            out.push(' ');
            i += 2;
            while i + 1 < n && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                out.push(if bytes[i] == b'\n' { '\n' } else { ' ' });
                i += 1;
            }
            if i + 1 < n {
                out.push(' ');
                out.push(' ');
                i += 2;
            } else {
                i = n;
            }
            continue;
        }
        out.push(c as char);
        i += 1;
    }
    out
}

/// Strip `//` line comments, `/* */` block comments, and the contents of
/// string literals, replacing stripped characters with spaces (newlines are
/// preserved) so no comment or string-literal text can satisfy a token
/// search or perturb brace-matching.
///
/// Character literals (`'a'`) are deliberately left unstripped: this
/// project's Rust source also uses `'a` for lifetimes, and reliably telling
/// the two apart without a real parser is exactly the complexity a textual
/// scanner is meant to avoid. Leaving them alone is safe for this module's
/// purposes because every token these checks search for (`is_subset_of`,
/// `wrapping_add`) is longer than a single
/// character and so cannot be hidden inside a char literal.
fn strip_comments_and_strings(src: &str) -> String {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut out = String::with_capacity(n);
    let mut i = 0;
    while i < n {
        let c = bytes[i];
        // Line comment: blank out to end of line.
        if c == b'/' && i + 1 < n && bytes[i + 1] == b'/' {
            while i < n && bytes[i] != b'\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        // Block comment: blank out to the matching `*/` (no nesting —
        // rustc itself supports nested block comments, but none of the
        // audited files use them; a real parser would be needed for full
        // correctness, which this module deliberately avoids).
        if c == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
            out.push(' ');
            out.push(' ');
            i += 2;
            while i + 1 < n && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                out.push(if bytes[i] == b'\n' { '\n' } else { ' ' });
                i += 1;
            }
            if i + 1 < n {
                out.push(' ');
                out.push(' ');
                i += 2;
            } else {
                i = n;
            }
            continue;
        }
        // String literal: blank out contents, respecting `\"` escapes.
        if c == b'"' {
            out.push(' ');
            i += 1;
            while i < n {
                let cc = bytes[i];
                if cc == b'\\' && i + 1 < n {
                    out.push(' ');
                    out.push(' ');
                    i += 2;
                    continue;
                }
                if cc == b'"' {
                    out.push(' ');
                    i += 1;
                    break;
                }
                out.push(if cc == b'\n' { '\n' } else { ' ' });
                i += 1;
            }
            continue;
        }
        out.push(c as char);
        i += 1;
    }
    out
}

/// Find `fn <name>` as a whole word in already-stripped source, then
/// brace-match from the next `{` to return its body text. Returns `None`
/// if the function cannot be found or has no `{ ... }` body.
fn find_function_body(stripped_src: &str, fn_name: &str) -> Option<String> {
    let needle = format!("fn {fn_name}");
    let bytes = stripped_src.as_bytes();
    let mut search_from = 0usize;
    loop {
        let rel = stripped_src.get(search_from..)?.find(&needle)?;
        let abs = search_from + rel;
        let before_ok = abs == 0 || !is_ident_byte(bytes[abs - 1]);
        let after_idx = abs + needle.len();
        let after_ok = bytes.get(after_idx).is_none_or(|b| !is_ident_byte(*b));
        if before_ok && after_ok {
            let open_rel = stripped_src.get(after_idx..)?.find('{')?;
            let open_abs = after_idx + open_rel;
            return extract_braced_body(stripped_src, open_abs);
        }
        search_from = abs + needle.len();
        if search_from >= stripped_src.len() {
            return None;
        }
    }
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Given the byte index of an opening `{`, return the text strictly
/// between it and its depth-matched closing `}`. Operates on already
/// comment/string-stripped text, so no stray brace from a comment or
/// string can perturb the depth count.
fn extract_braced_body(src: &str, open_idx: usize) -> Option<String> {
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    let mut body_start = None;
    let mut i = open_idx;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                depth += 1;
                if body_start.is_none() {
                    body_start = Some(i + 1);
                }
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(src[body_start?..i].to_string());
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Every Rust source under `root`: the shared scope's answer (`fjell-repo-scope`, tracked plus
/// untracked-not-ignored), not a directory walk. It used to descend with no exclusion at all and would have
/// counted an untracked, git-ignored directory under `crates/` (0.46 small item B / E-125).
fn walk_rs(root: impl AsRef<std::path::Path>) -> std::io::Result<Vec<std::path::PathBuf>> {
    fjell_repo_scope::files_with_extension(root.as_ref(), fjell_repo_scope::Scope::Working, "rs")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_pass(r: CheckResult) -> bool {
        matches!(r, CheckResult::Pass)
    }

    // ── strip_comments_and_strings ──────────────────────────────────────

    #[test]
    fn strips_line_comments() {
        let src = "let x = 1; // is_subset_of mentioned only here\nlet y = 2;";
        let stripped = strip_comments_and_strings(src);
        assert!(!stripped.contains("is_subset_of"));
        assert!(stripped.contains("let x = 1;"));
        assert!(stripped.contains("let y = 2;"));
    }

    #[test]
    fn strips_block_comments() {
        let src = "fn a() {}\n/* is_subset_of in a block comment\n   spanning lines */\nfn b() {}";
        let stripped = strip_comments_and_strings(src);
        assert!(!stripped.contains("is_subset_of"));
        assert!(stripped.contains("fn a"));
        assert!(stripped.contains("fn b"));
    }

    #[test]
    fn strips_string_literal_contents() {
        let src = r#"let msg = "is_subset_of failed"; do_real_check();"#;
        let stripped = strip_comments_and_strings(src);
        assert!(!stripped.contains("is_subset_of"));
        assert!(stripped.contains("do_real_check();"));
    }

    #[test]
    fn preserves_lifetimes_and_char_literals() {
        // Not stripped, by design — see the function's doc comment. Neither
        // can contain any of this module's multi-character search tokens.
        let src = "fn f<'a>(x: &'a str) -> char { 'x' }";
        let stripped = strip_comments_and_strings(src);
        assert!(stripped.contains("'a"));
        assert!(stripped.contains("'x'"));
    }

    // ── find_function_body ──────────────────────────────────────────────

    #[test]
    fn finds_simple_function_body() {
        let src = "fn other() { let a = 1; }\nfn target() { let b = 2; }\nfn another() {}";
        let body = find_function_body(src, "target").unwrap();
        assert!(body.contains("let b = 2;"));
        assert!(!body.contains("let a = 1;"));
    }

    #[test]
    fn does_not_match_substring_function_names() {
        // `fn target_extra` must not be found when searching for `target`.
        let src = "fn target_extra() { let a = 1; }";
        assert!(find_function_body(src, "target").is_none());
    }

    #[test]
    fn stops_at_matching_brace_not_first_close() {
        let src = "fn target() { if true { nested(); } tail(); }\nfn after() { unrelated(); }";
        let body = find_function_body(src, "target").unwrap();
        assert!(body.contains("nested();"));
        assert!(body.contains("tail();"));
        assert!(!body.contains("unrelated();"));
    }

    #[test]
    fn returns_none_when_function_absent() {
        let src = "fn something_else() {}";
        assert!(find_function_body(src, "target").is_none());
    }

    // ── check_lease_callsite ─────────────────────────────────────────────

    #[test]
    fn lease_check_passes_when_clean() {
        let src = "fn revoke(&mut self) { slot.epoch = new_epoch; }";
        assert!(is_pass(check_lease_callsite(src)));
    }

    #[test]
    fn lease_check_fails_on_real_wrapping_add_in_revoke() {
        let src = "fn revoke(&mut self) { slot.epoch = slot.epoch.wrapping_add(1); }";
        assert!(!is_pass(check_lease_callsite(src)));
    }

    /// Required failure demonstration (RFC §Testing item 3): the forbidden
    /// token in a comment must NOT satisfy — nor break — the check. Since
    /// this check is a negative constraint (must NOT contain the pattern),
    /// a comment-only mention must PASS (there is no real anti-pattern in
    /// the code), which is only true once comments are actually stripped;
    /// under the pre-RFC implementation's shallow full-line-only stripping,
    /// a trailing same-line comment like this would have produced a false
    /// positive.
    #[test]
    fn lease_check_ignores_wrapping_add_mentioned_only_in_a_comment() {
        let src =
            "fn revoke(&mut self) { slot.epoch = new_epoch; } // old code used wrapping_add here";
        assert!(is_pass(check_lease_callsite(src)));
    }

    #[test]
    fn lease_check_fails_closed_when_function_missing() {
        let src = "fn totally_different() {}";
        assert!(!is_pass(check_lease_callsite(src)));
    }

    // ── check_cap_callsite ───────────────────────────────────────────────

    #[test]
    fn cap_check_passes_when_is_subset_of_in_mint_body() {
        let src =
            "fn mint(&mut self) { if !new_rights.is_subset_of(source.rights) { return Err(()); } }";
        assert!(is_pass(check_cap_callsite(src)));
    }

    /// Required failure demonstration: token present only in a comment.
    #[test]
    fn cap_check_fails_when_is_subset_of_only_in_comment() {
        let src = "fn mint(&mut self) { // should call is_subset_of\n    grant_anyway(); }";
        assert!(!is_pass(check_cap_callsite(src)));
    }

    /// Required failure demonstration: token present only in an unrelated
    /// function, not in the one this check is actually about.
    #[test]
    fn cap_check_fails_when_is_subset_of_only_in_unrelated_function() {
        let src = "fn mint(&mut self) { grant_anyway(); }\n\
                    fn copy(&mut self) { if a.is_subset_of(b) {} }";
        assert!(!is_pass(check_cap_callsite(src)));
    }

    #[test]
    fn cap_check_fails_closed_when_function_missing() {
        let src = "fn totally_different() {}";
        assert!(!is_pass(check_cap_callsite(src)));
    }

    // ── strip_comments_only ──────────────────────────────────────────────

    #[test]
    fn strip_comments_only_keeps_string_contents() {
        let src = "let x = \"li a7, 21\"; // \"li a7, 22\" mentioned here too";
        let stripped = strip_comments_only(src);
        assert!(stripped.contains("\"li a7, 21\""));
        assert!(!stripped.contains("mentioned here too"));
    }

    // ── find_function_body_span ────────────────────────────────────────────

    #[test]
    fn body_span_matches_extracted_body_text() {
        let src = "fn target() { let a = 1; let b = 2; }";
        let (start, end) = find_function_body_span(src, "target").unwrap();
        assert_eq!(&src[start..end], " let a = 1; let b = 2; ");
    }

    // ── check_syscall_asm_callsite (Demonstration 1/2/3, RFC-v0.22-001) ────

    #[test]
    fn demonstration_2_flags_a0_as_plain_in_on_an_allowlisted_ipcreply_site() {
        // Reconstructs the exact shape fjell-measuredd::reply had before
        // this RFC fixed it — not a synthetic example.
        let src = "fn reply(tag: usize, w0: usize) { unsafe { core::arch::asm!(\"li a7, 23\", \"ecall\", in(\"a0\") 0usize, in(\"a1\") tag, in(\"a2\") w0); } }";
        let stripped = strip_comments_only(src);
        let (start, end) = find_function_body_span(&stripped, "reply").unwrap();
        let body = &stripped[start..end];
        let regs = registers_requiring_inlateout(23);
        assert!(regs.contains(&"a0"));
        assert!(body.contains("in(\"a0\")"));
    }

    #[test]
    fn demonstration_2_passes_once_a0_is_inlateout() {
        let src = "fn reply(tag: usize) { unsafe { core::arch::asm!(\"li a7, 23\", \"ecall\", inlateout(\"a0\") 0usize => _, in(\"a1\") tag); } }";
        let stripped = strip_comments_only(src);
        let (start, end) = find_function_body_span(&stripped, "reply").unwrap();
        let body = &stripped[start..end];
        assert!(!body.contains("in(\"a0\")"));
        assert!(body.contains("inlateout(\"a0\")"));
    }

    #[test]
    fn registers_requiring_inlateout_covers_ipccall_reply_words_not_ipcsend() {
        assert_eq!(registers_requiring_inlateout(22), &["a2", "a3", "a4", "a5"]);
        assert_eq!(registers_requiring_inlateout(23), &["a0"]);
        assert!(registers_requiring_inlateout(20).is_empty());
        assert!(registers_requiring_inlateout(21).is_empty());
    }

    /// `cargo test` runs test binaries with the crate's own directory as
    /// the working directory, not the workspace root that the real
    /// `cargo run -p fjell-tools -- callsite-audit` invocation always uses
    /// — so the two filesystem-touching tests below need an explicit,
    /// CWD-independent root instead of `check_syscall_asm_callsite`'s own
    /// production default (`.`).
    fn test_workspace_root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn allowlist_entries_are_all_currently_resolvable() {
        // Demonstration 3 (the shipped tree passes): every named function
        // must actually exist where the allowlist says it does, or the
        // check fails closed with a specific reason rather than silently
        // matching nothing (the RFC-0.24-002 ci-proptest defect this
        // project has already been bitten by once).
        let root = test_workspace_root();
        for (path, fn_name) in ALLOWED_RAW_SYSCALL_SITES {
            let src = fs::read_to_string(root.join(path))
                .unwrap_or_else(|e| panic!("allowlist names {path}, unreadable: {e}"));
            let stripped = strip_comments_only(&src);
            assert!(
                find_function_body_span(&stripped, fn_name).is_some(),
                "allowlist names {path}::{fn_name}, not found in the current tree"
            );
        }
    }

    #[test]
    fn shipped_tree_has_no_syscall_callsite_violations() {
        // Demonstration 3: the tree as shipped by this RFC passes.
        let violations = check_syscall_asm_callsite(&test_workspace_root());
        assert!(
            violations.is_empty(),
            "unexpected SYSCALL-CALLSITE-001 violations on the shipped tree: {violations:#?}"
        );
    }

    // ── SYSCALL-CALLSITE-002 (RFC-0.28-004, D3) ────────────────────────────

    #[test]
    fn find_matching_delimiter_handles_nesting_and_a_delimiter_inside_a_string() {
        let src = "asm!(\"ecall\", in(\"a7\") f(x, y), \"a )\", options(nostack))";
        let open = src.find('(').unwrap();
        let close = find_matching_delimiter(src, open).unwrap();
        assert_eq!(close, src.len() - 1);
        assert_eq!(&src[open..=close], &src[open..]);
    }

    #[test]
    fn find_asm_block_spans_finds_one_block() {
        let src = "fn f() { unsafe { core::arch::asm!(\"ecall\", options(nostack)); } }";
        let spans = find_asm_block_spans(src);
        assert_eq!(spans.len(), 1);
        let (s, e) = spans[0];
        assert!(src[s..e].starts_with("asm!("));
        assert!(src[s..e].ends_with(')'));
    }

    #[test]
    fn syscall_number_in_block_reads_literal_form() {
        let block = "core::arch::asm!(\"li a7, 21\", \"ecall\")";
        assert_eq!(syscall_number_in_block(block), Some(21));
    }

    #[test]
    fn syscall_number_in_block_reads_symbolic_form() {
        let block = "core::arch::asm!(\"ecall\", in(\"a7\") SyscallNumber::CapInspect as usize)";
        assert_eq!(syscall_number_in_block(block), Some(14));
    }

    #[test]
    fn syscall_number_in_block_none_for_generic_runtime_number() {
        // ecall2's own shape: the syscall number is a runtime parameter,
        // not a literal or a named SyscallNumber variant — deliberately
        // invisible to this check (the generic helpers stay unaudited
        // per-syscall; see the governing RFC's answer document §5(b)).
        let block = "core::arch::asm!(\"ecall\", in(\"a7\") nr, inlateout(\"a0\") a0 => r0)";
        assert_eq!(syscall_number_in_block(block), None);
    }

    #[test]
    fn demonstration_1_flags_a_new_undeclared_register() {
        // Reconstructs sys_ipc_call_words's real, live bug found by this
        // exact check: a5 entirely undeclared on an IpcCall block.
        let src = "fn f() { unsafe { core::arch::asm!(\"ecall\", in(\"a7\") SyscallNumber::IpcCall as usize, inlateout(\"a2\") w0 => _, inlateout(\"a3\") w1 => _, inlateout(\"a4\") w2 => _); } }";
        let stripped = strip_comments_only(src);
        let spans = find_asm_block_spans(&stripped);
        assert_eq!(spans.len(), 1);
        let (s, e) = spans[0];
        let block = &stripped[s..e];
        let nr = syscall_number_in_block(block).unwrap();
        assert_eq!(nr, 22);
        let required = fjell_syscall_internal_required_registers(nr);
        assert!(
            !block.contains("\"a5\""),
            "a5 must be entirely absent for this fixture"
        );
        assert!(required.contains(&"a5"));
    }

    #[test]
    fn demonstration_2_flags_a_plain_in_register() {
        let src = "fn f() { unsafe { core::arch::asm!(\"li a7, 14\", \"ecall\", inlateout(\"a0\") c => s, lateout(\"a1\") k, in(\"a2\") 0usize, lateout(\"a3\") b); } }";
        let stripped = strip_comments_only(src);
        let (s, e) = find_asm_block_spans(&stripped)[0];
        let block = &stripped[s..e];
        assert_eq!(syscall_number_in_block(block), Some(14));
        assert!(block.contains("in(\"a2\")"));
        assert!(!block.contains("inlateout(\"a2\")"));
    }

    #[test]
    fn shipped_tree_has_no_fjell_syscall_internal_violations() {
        // Demonstration 3: the tree as shipped by this RFC passes.
        let violations = check_fjell_syscall_internal_registers(&test_workspace_root());
        assert!(
            violations.is_empty(),
            "unexpected SYSCALL-CALLSITE-002 violations on the shipped tree: {violations:#?}"
        );
    }

    // ── RFC-0.57-008 D5: a reply sets every register; the general wrapper carries no IPC syscall that writes past a0 ──────────────────────

    /// An `ecall` that is in no block the check found is refused, even in a file with an allowed function: a template from a macro, a block
    /// whose raw string holds a quote (its end is misread), and one that never closes. The control is the same call written plainly.
    #[test]
    fn an_ecall_outside_every_readable_block_is_refused() {
        let plain = "fn f() { unsafe { core::arch::asm!(\"li a7, 20\", \"ecall\", inlateout(\"a0\") s => r); } }";
        assert!(judge_ecall_blocks("x.rs", &strip_comments_only(plain), &["f"]).is_empty());
        for src in [
            "macro_rules! t { () => { \"ecall\" } } fn f() { unsafe { asm!(t!(), in(\"a7\") 20usize); } }",
            "fn f() { unsafe { asm!(r#\"li a7, 20 # \" \"#, \"ecall\"); } }",
            "fn f() { unsafe { asm!(\"li a7, 20\", \"ecall\"",
        ] {
            let found = judge_ecall_blocks("x.rs", &strip_comments_only(src), &["f"]);
            assert!(
                found.iter().any(|v| v.contains("outside any asm! block")),
                "{src}: {found:?}"
            );
        }
    }

    const FULL_REPLY: &str = "fn reply() { unsafe { core::arch::asm!(\"li a7, 23\", \"ecall\", inlateout(\"a0\") 0usize => _, in(\"a1\") t, in(\"a2\") w0, in(\"a3\") w1, in(\"a4\") w2, in(\"a5\") w3, lateout(\"a7\") _); } }";

    /// **The control**: a reply that sets `a1`..`a5` is not flagged. Without it, every refusal below would pass on a check that flags everything.
    #[test]
    fn a_reply_that_sets_all_five_registers_is_not_flagged() {
        assert!(ipc_replies_leaving_registers_unset(&strip_comments_only(FULL_REPLY)).is_empty());
    }

    /// For each of `a1`..`a5`: a reply that leaves *that* one unset is flagged, and the message names it. (`a4` and `a5` were the two the old
    /// `sys_ipc_reply` left to the compiler, and `measuredd`'s block had `a5` and `recoveryd`'s `a5` too.)
    #[test]
    fn a_reply_that_leaves_any_one_register_unset_is_flagged_by_name() {
        for reg in IPC_REPLY_REQUIRED_INPUTS {
            let mutated = FULL_REPLY
                .replace(&format!("in(\"{reg}\") "), "in(\"a6\") ")
                .replace(&format!("in(\"{reg}\")"), "in(\"a6\")");
            let found = ipc_replies_leaving_registers_unset(&strip_comments_only(&mutated));
            assert_eq!(found.len(), 1, "{reg}");
            assert_eq!(found[0].1, vec![*reg], "{reg}");
        }
    }

    /// A block issuing another syscall is not read as a reply, whatever it leaves unset.
    #[test]
    fn only_an_ipc_reply_is_held_to_the_reply_rule() {
        let send = "fn f() { unsafe { core::arch::asm!(\"li a7, 20\", \"ecall\", inlateout(\"a0\") 0usize => _, in(\"a1\") t); } }";
        assert!(ipc_replies_leaving_registers_unset(&strip_comments_only(send)).is_empty());
    }

    /// An `IpcReply` named by variant (the `fjell-syscall` form) is held to the rule too.
    #[test]
    fn a_reply_named_by_variant_is_held_to_the_rule() {
        let src = "fn f() { unsafe { core::arch::asm!(\"ecall\", in(\"a7\") SyscallNumber::IpcReply as usize, inlateout(\"a0\") 0usize => _, in(\"a1\") t, in(\"a2\") w0, in(\"a3\") w1); } }";
        let found = ipc_replies_leaving_registers_unset(&strip_comments_only(src));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1, vec!["a4", "a5"]);
    }

    const BESPOKE_CALL: &str = "fn call() { unsafe { core::arch::asm!(\"ecall\", in(\"a7\") SyscallNumber::IpcCall as usize, inlateout(\"a0\") e => s); } }";

    /// The control: an `IpcCall` in a block of its own is not a use of the general wrapper.
    #[test]
    fn an_ipc_call_in_a_bespoke_block_is_not_the_general_wrapper() {
        assert!(
            ipc_syscalls_through_the_general_wrapper(&strip_comments_only(BESPOKE_CALL)).is_empty()
        );
    }

    /// Each IPC syscall whose handler writes past `a0` is refused through the general helper; `IpcSend`, which writes `a0` only, is not.
    #[test]
    fn an_ipc_syscall_through_the_general_wrapper_is_refused() {
        for variant in ["IpcCall", "IpcReply", "IpcRecv", "IpcTryRecv"] {
            let src =
                format!("fn f() {{ ecall2(SyscallNumber::{variant} as usize, a, b, c, d); }}");
            let found = ipc_syscalls_through_the_general_wrapper(&strip_comments_only(&src));
            assert_eq!(found.len(), 1, "{variant}");
            assert_eq!(found[0].1, variant);
        }
        let send = "fn f() { ecall2(SyscallNumber::IpcSend as usize, a, b, c, d); }";
        assert!(ipc_syscalls_through_the_general_wrapper(&strip_comments_only(send)).is_empty());
    }

    /// A variant that merely begins with a name on the list is not that syscall.
    #[test]
    fn a_longer_variant_name_is_not_mistaken_for_a_listed_one() {
        let src = "fn f() { ecall2(SyscallNumber::IpcCallBack as usize, a, b, c, d); }";
        assert!(ipc_syscalls_through_the_general_wrapper(&strip_comments_only(src)).is_empty());
    }

    /// The required registers of an `IpcCall`, an `IpcRecv` and an `IpcTryRecv` include the tag (`a1`), and the last two the sender (`a6`).
    #[test]
    fn the_receiving_syscalls_are_required_to_declare_the_tag_and_the_words() {
        for nr in [21, 24] {
            assert_eq!(
                fjell_syscall_internal_required_registers(nr),
                &["a1", "a2", "a3", "a4", "a5", "a6"]
            );
        }
        assert_eq!(
            fjell_syscall_internal_required_registers(22),
            &["a1", "a2", "a3", "a4", "a5"]
        );
    }

    // ── RFC-0.57-008 round 1, R1: a block is found by `ecall`, not by how its number is spelled ──────────────────────────────────────────

    /// The shape every refusal below is a spelling of: one block, in a service, inside `fn reply`, that issues a system call.
    fn service_with(block: &str) -> String {
        format!("fn reply(tag: usize) {{ unsafe {{ {block} }} }}")
    }

    fn judged(src: &str, allowed: &[&str]) -> Vec<String> {
        judge_ecall_blocks(
            "crates/services/x/src/main.rs",
            &strip_comments_only(src),
            allowed,
        )
    }

    /// The reviewer's four spellings, the one found earlier, and the plain template: each is refused in a service that is not allowed, **by the
    /// `ecall`, not by the number** -- the same text with a number nobody uses is refused too.
    #[test]
    fn an_ecall_block_is_refused_whatever_way_it_spells_its_number() {
        let spellings = [
            // the reviewer's four
            "core::arch::asm!(\"ecall\", in(\"a7\") SyscallNumber::IpcCall as usize, inlateout(\"a0\") e => s);",
            "core::arch::asm!(\"li a7,22\", \"ecall\", inlateout(\"a0\") e => s);",
            "core::arch::asm!(\"ecall\", in(\"a7\") NR, inlateout(\"a0\") e => s);",
            "core::arch::asm!(\"li x17, 23\", \"ecall\", inlateout(\"a0\") e => s);",
            // the one that was added earlier, and the plain template
            "core::arch::asm!(\"ecall\", in(\"a7\") 20usize, inlateout(\"a0\") e => s);",
            "core::arch::asm!(\"li a7, 20\", \"ecall\", inlateout(\"a0\") e => s);",
            // a number that is no syscall at all
            "core::arch::asm!(\"li a7, 9999\", \"ecall\");",
            // other ways to write the macro
            "::core::arch::asm!(\"ecall\", in(\"a7\") 1usize);",
            "asm!(\"ecall\", in(\"x17\") 1usize);",
            "core::arch::asm ! [ \"ecall\", in(\"a7\") 1usize ];",
            "core::arch::asm!{ \"ecall\", in(\"a7\") 1usize }",
            "core::arch::naked_asm!(\"ecall\", in(\"a7\") 1usize);",
            // the mnemonic in capitals
            "core::arch::asm!(\"ECALL\", in(\"a7\") 1usize);",
            // the number set by something else than `li`
            "core::arch::asm!(\"mv a7, a0\", \"ecall\");",
        ];
        for block in spellings {
            let found = judged(&service_with(block), &[]);
            assert_eq!(found.len(), 1, "{block}: {found:?}");
            assert!(
                found[0].contains("not on the allowlist"),
                "{block}: {found:?}"
            );
        }
    }

    /// `global_asm!` that contains `ecall` is refused as well (it was not looked at before).
    #[test]
    fn a_global_asm_with_an_ecall_is_refused() {
        let src = "core::arch::global_asm!(\".globl f\", \"f: li a7, 93\", \"ecall\");";
        let found = judged(src, &[]);
        assert_eq!(found.len(), 1, "{found:?}");
    }

    /// **The control**: an `asm!` without `ecall` is not a system call, and the entry stubs of every service (a `global_asm!` that sets the
    /// stack and jumps) must not be refused.
    #[test]
    fn an_asm_block_without_an_ecall_is_not_refused() {
        let csr = "fn f() { unsafe { core::arch::asm!(\"csrr {}, misa\", out(reg) v, options(nostack)); } }";
        assert!(judged(csr, &[]).is_empty());
        let entry = "core::arch::global_asm!(\".section .text.entry\", \".globl _start\", \"_start: la sp, stack_top\", \"call main\");";
        assert!(judged(entry, &[]).is_empty());
    }

    /// **The control for the allowlist**: the same block, in a function allowed by name, with a number the check can read, passes. Without it
    /// the refusals above would pass on a check that refuses everything.
    #[test]
    fn an_allowed_function_may_issue_a_system_call_it_has_written_readably() {
        for block in [
            "core::arch::asm!(\"li a7, 20\", \"ecall\", inlateout(\"a0\") e => s, in(\"a1\") t);",
            "core::arch::asm!(\"li  a7 ,  20\", \"ecall\", inlateout(\"a0\") e => s);",
            "core::arch::asm!(\"li x17, 20\", \"ecall\", inlateout(\"a0\") e => s);",
            "core::arch::asm!(\"ecall\", in(\"a7\") 20usize, inlateout(\"a0\") e => s);",
            "core::arch::asm!(\"ecall\", in(\"x17\") SyscallNumber::IpcSend as usize, inlateout(\"a0\") e => s);",
        ] {
            assert!(
                judged(&service_with(block), &["reply"]).is_empty(),
                "{block}"
            );
        }
    }

    /// An allowed block whose number cannot be read is refused: D5 cannot be judged on it.
    #[test]
    fn an_allowed_block_whose_number_cannot_be_read_is_refused() {
        for (block, why) in [
            (
                "core::arch::asm!(\"ecall\", in(\"a7\") NR, inlateout(\"a0\") e => s);",
                "neither a number",
            ),
            (
                "core::arch::asm!(\"ecall\", in(\"a7\") nr, inlateout(\"a0\") e => s);",
                "neither a number",
            ),
            (
                "core::arch::asm!(\"mv a7, a0\", \"ecall\", in(\"a0\") x);",
                "does not read",
            ),
            (
                "core::arch::asm!(\"ecall\", in(\"a7\") SyscallNumber::NotOneWeKnow as usize);",
                "neither a number",
            ),
            (
                "core::arch::asm!(\"ecall\", inlateout(\"a0\") e => s);",
                "sets no system call number",
            ),
            (
                "core::arch::asm!(\"li a7, 20\", \"li a7, 23\", \"ecall\");",
                "more than one",
            ),
        ] {
            let found = judged(&service_with(block), &["reply"]);
            assert_eq!(found.len(), 1, "{block}: {found:?}");
            assert!(
                found[0].contains("cannot read") && found[0].contains(why),
                "{block}: {found:?}"
            );
        }
    }

    /// An allowed `IpcCall` block that declares `a2` as a plain `in` is still flagged (the D5 rule holds inside the allowlist), by either
    /// name of the register.
    #[test]
    fn an_allowed_block_still_has_its_clobbers_judged() {
        for reg in ["a2", "x12"] {
            let block = format!(
                "core::arch::asm!(\"li a7, 22\", \"ecall\", inlateout(\"a0\") e => s, in(\"{reg}\") w0, inlateout(\"a3\") w1 => _, inlateout(\"a4\") w2 => _, inlateout(\"a5\") w3 => _);"
            );
            let found = judged(&service_with(&block), &["reply"]);
            assert_eq!(found.len(), 1, "{reg}: {found:?}");
            assert!(found[0].contains("plain `in`"), "{reg}: {found:?}");
        }
    }

    /// A register named by its other name is the same register: a reply that sets `a1`..`a5` as `x11`..`x15` is complete, and one that
    /// leaves `x15` out is missing `a5`.
    #[test]
    fn a_register_is_the_same_register_under_either_name() {
        let full = "fn f() { unsafe { core::arch::asm!(\"li x17, 23\", \"ecall\", inlateout(\"x10\") 0usize => _, in(\"x11\") t, in(\"x12\") a, in(\"x13\") b, in(\"x14\") c, in(\"x15\") d); } }";
        assert!(ipc_replies_leaving_registers_unset(&strip_comments_only(full)).is_empty());
        let short = full.replace(", in(\"x15\") d", "");
        let found = ipc_replies_leaving_registers_unset(&strip_comments_only(&short));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1, vec!["a5"]);
    }

    /// An assembly file with `ecall` is refused; one without is not.
    #[test]
    fn an_assembly_file_with_an_ecall_is_refused() {
        assert_eq!(
            judge_assembly_file("crates/x/start.S", "start:\n  li a7, 93\n  ECALL\n").len(),
            1
        );
        assert!(
            judge_assembly_file("crates/x/start.S", "start:\n  la sp, stack\n  call main\n")
                .is_empty()
        );
    }

    /// A comment that quotes the old spelling is not a block (the comment is stripped before the block is looked for).
    #[test]
    fn an_ecall_mentioned_only_in_a_comment_is_not_a_block() {
        let src = "// reply with core::arch::asm!(\"li a7, 23\", \"ecall\")\nfn reply() {}";
        assert!(judged(src, &[]).is_empty());
    }

    /// Mutation target for the whole tree: the shipped sources contain no `ecall` block outside the allowlist, and none the check cannot read.
    /// (`shipped_tree_has_no_syscall_callsite_violations` runs the same on the files; this one names the five.)
    #[test]
    fn the_five_allowed_sites_are_the_only_ecall_blocks_in_the_services() {
        let root = test_workspace_root();
        let mut with_ecall = Vec::new();
        for path in walk_rs(root.join("crates")).unwrap() {
            let rel = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if SYSCALL_CALLSITE_EXCLUDED_DIRS
                .iter()
                .any(|d| rel.starts_with(d))
            {
                continue;
            }
            let stripped = strip_comments_only(&fs::read_to_string(&path).unwrap());
            for (s, e) in find_asm_block_spans(&stripped) {
                if stripped[s..e].to_ascii_lowercase().contains("ecall") {
                    with_ecall.push((rel.clone(), 1 + stripped[..s].matches('\n').count()));
                }
            }
        }
        let files: std::collections::BTreeSet<&str> =
            with_ecall.iter().map(|(f, _)| f.as_str()).collect();
        assert_eq!(
            files,
            [
                "crates/services/fjell-neg-test/src/ipc_probe.rs",
                "crates/services/fjell-svc-timeout/src/main.rs"
            ]
            .into_iter()
            .collect(),
            "{with_ecall:?}"
        );
        assert_eq!(with_ecall.len(), 5, "{with_ecall:?}");
    }
}
