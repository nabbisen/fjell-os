//! RFC-0.57-012 D3 (E-203): **a program holds only what it uses.**
//!
//! `grant_sites` (in `capability_topology`) reads what the kernel gives each program. This module is the other half: for each right of each
//! grant, **a call that needs that right, through that slot**, in the code of the program or in a library it uses. A right with no such call
//! is a failure that names the program, the slot and the right -- unless it is in [`KEPT`], with its reason, and a reason that is no longer
//! needed (the call is there, or the grant is gone) fails as well.
//!
//! # How a call is tied to a slot
//!
//! A system call names the capability by a handle (`sys_ipc_send(ep, ..)`). The handle is worked out the way a reader would:
//! a number, a constant (`const EP_SLOT: u32 = 0;`, in the program or in `fjell-abi`), `CapHandle(X)` / `CapHandle::new(X, ..)`, a `let` of
//! one of those, or a **parameter**, in which case the function is summarised ("its parameter 0 needs `SEND`") and the summary is applied at each
//! call, in the program or through a library. A handle that comes from `sys_cap_copy(A, ..)` or `sys_cap_mint(A, ..)` is the slot `A`: a copy
//! cannot hold what `A` does not. **What it cannot work out is reported by name and is a failure for every grant that only it could justify**
//! -- the same rule as everywhere in `capability-topology`: a check that cannot read a call does not say the call is not there.
//!
//! Calls are read from **non-test, non-comment code** (`fjell_rust_scan::code_only`, test modules blanked). The two calls whose authority is
//! found by kind and not by handle (`sys_cap_bind_lease`: `LeaseAdmin` with `LEASE_CREATE` and `LEASE_BIND`) justify those rights on every
//! slot of that kind the program holds.

use std::collections::{BTreeMap, BTreeSet};

/// A system call: which argument is the handle, and which rights the kernel asks of the capability it names.
/// **One table.** Each row is the kernel's own `require_cap(.., CapRights::X)`; `capability_use_tests` keeps every entry honest by the
/// published table of calls (`docs/src/api/syscalls.md`), which names the same right.
pub const NEEDS: &[(&str, usize, &[&str])] = &[
    ("sys_ipc_send", 0, &["SEND"]),
    ("sys_ipc_send_words", 0, &["SEND"]),
    ("sys_ipc_recv", 0, &["RECV"]),
    ("sys_ipc_recv_msg", 0, &["RECV"]),
    ("sys_ipc_try_recv", 0, &["RECV"]),
    ("sys_ipc_call", 0, &["CALL"]),
    ("sys_ipc_call_words", 0, &["CALL"]),
    ("sys_ipc_call4", 0, &["CALL"]),
    ("sys_cap_copy", 0, &["COPY"]),
    ("sys_cap_mint", 0, &["MINT"]),
    ("sys_cap_inspect", 0, &["INSPECT"]),
    ("sys_cap_install", 0, &["CAP_INSTALL"]),
    ("sys_reboot", 0, &["REBOOT"]),
    ("sys_task_spawn", 0, &["TASK_CREATE"]),
    ("sys_task_spawn_leased", 0, &["TASK_CREATE"]),
    ("sys_task_start", 0, &["TASK_START"]),
    ("sys_task_status", 0, &["TASK_STATUS"]),
    ("sys_task_kill", 0, &["TASK_KILL"]),
    ("sys_lease_create", 0, &["LEASE_CREATE"]),
    ("sys_lease_revoke", 0, &["LEASE_REVOKE", "LEASE_REVOKE_ANY"]),
    ("sys_lease_inspect", 0, &["LEASE_INSPECT"]),
    ("sys_audit_drain", 0, &["AUDIT_DRAIN"]),
    ("sys_audit_drain_ptr", 2, &["AUDIT_DRAIN"]),
    ("sys_audit_drain_raw", 1, &["AUDIT_DRAIN"]),
    ("sys_audit_wait", 0, &["AUDIT_DRAIN"]),
    ("sys_mmio_map", 0, &["MMIO_MAP"]),
    ("sys_mmio_unmap", 0, &["MMIO_MAP"]),
    ("sys_irq_bind", 0, &["IRQ_BIND"]),
    ("sys_irq_wait", 0, &["IRQ_BIND"]),
    ("sys_irq_ack", 0, &["IRQ_ACK"]),
    ("sys_dma_alloc", 0, &["DMA_ALLOC"]),
    ("sys_dma_revoke", 0, &["DMA_REVOKE"]),
    ("sys_clock_now_ns", 0, &["CLOCK_READ"]),
];

/// A system call made **by hand** (`asm!("li a7, N", "ecall", inlateout("a0") slot ..)`), by the name of its `SyscallNumber` variant:
/// the rights the kernel asks. Read for the tests that need a register no wrapper lets them set (`neg-test`'s `ipc_probe.rs`).
pub const ASM_NEEDS: &[(&str, &[&str])] = &[
    ("IpcSend", &["SEND"]),
    ("IpcRecv", &["RECV"]),
    ("IpcCall", &["CALL"]),
    ("IpcTryRecv", &["RECV"]),
];

/// The calls whose authority is **held by kind**, not named by a handle: the kind, and the rights asked together.
pub const HELD_BY_KIND: &[(&str, &str, &[&str])] = &[(
    "sys_cap_bind_lease",
    "LeaseAdmin",
    &["LEASE_CREATE", "LEASE_BIND"],
)];

/// A right that stays although no call shows it, and why. `image == "*"` is every program, `slot == None` is every slot the image
/// holds that grant on. **A reason that is no longer needed fails** (`judge`): the call is there, or the grant is gone.
pub struct Kept {
    pub image: &'static str,
    pub slot: Option<u32>,
    pub right: &'static str,
    pub reason: &'static str,
}

pub const KEPT: &[Kept] = &[
    Kept {
        image: "*",
        slot: Some(20),
        right: "SEND",
        reason: "RFC-0.28-001: every service is given the send end of service-manager's readiness endpoint alike, whether or not its own code announces readiness",
    },
    Kept {
        image: "CAP_BROKER",
        slot: None,
        right: "?",
        reason: "what the broker hands out: one capability per entry of `BROKERED_ENDPOINTS` (RFC-0.46-002), the one table that both this grant and the broker's policy read. `sys_cap_install` derives from a capability the installer holds, so holding it is the authority and the call that uses it names it as the source of an install",
    },
    Kept {
        image: "NEG_TEST",
        slot: Some(9),
        right: "IRQ_ACK",
        reason: "RFC-0.25-001 Demonstration 4: an `Interrupt` capability WITHOUT `IRQ_BIND`, so that the refusal of `sys_irq_bind` is a `MissingRight` and not a wrong kind or an empty slot. It holds the one right that the test does not use",
    },
    Kept {
        image: "NEG_TEST",
        slot: Some(44),
        right: "RECV",
        reason: "E-129: the scenario that `RECV` on a non-endpoint capability is refused for its kind (`WrongType`) can only show that if the right check passes first (`RECV_FIXTURES`)",
    },
    Kept {
        image: "NEG_TEST",
        slot: Some(45),
        right: "RECV",
        reason: "E-129, as for slot 44",
    },
    Kept {
        image: "NEG_TEST",
        slot: Some(46),
        right: "RECV",
        reason: "E-129, as for slot 44",
    },
    Kept {
        image: "NEG_TEST",
        slot: Some(47),
        right: "RECV",
        reason: "E-129, as for slot 44",
    },
    Kept {
        image: "PROXY_TEXT",
        slot: Some(2),
        right: "SEND",
        reason: "the demonstration capability (RFC-0.34-004 §A): `PROXY_TEXT_DEMO` is the bit pattern that the stream's `DISPATCH_ACTION` policy compares a claim with, and `proxy-text` holds exactly that and inspects it",
    },
    Kept {
        image: "PROXY_TEXT",
        slot: Some(2),
        right: "REPLY",
        reason: "as for `SEND` on this slot: the demonstration capability is `PROXY_TEXT_DEMO` as a whole",
    },
    Kept {
        image: "SERVICE_MANAGER",
        slot: Some(30),
        right: "TASK_CREATE",
        reason: "one `TaskCreate` for each entry of `RESTARTABLE` at `SERVICE_MANAGER_TASK_CREATE_SLOT_BASE + idx`, and the program spawns through `slot = BASE + idx` with an index it finds at run time: the check reads no index (RFC-0.51-001 D8)",
    },
];

/// One grant of the kernel, expanded to a program and a slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub image: String,
    pub slot: Slot,
    pub kind: String,
    /// Names of the rights as written (`SEND`, ...); `?` is a rights expression the check cannot read.
    pub rights: Vec<String>,
    pub site: String,
    /// For an `Endpoint`: the object it is a capability to (RFC-0.57-012 D2 counts who may receive on each).
    pub object: Object,
}

/// The object an endpoint grant names, as far as the check can work it out.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Object {
    /// Not an endpoint: the object is not what this is about.
    NotAnEndpoint,
    N(u32),
    /// The grant of the broker's table (`BROKERED_ENDPOINTS`, one grant for each entry): read by [`endpoint_receivers`] from the table itself.
    Brokered,
    /// An object the check cannot work out: the text as written.
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Slot {
    N(u32),
    /// A slot the check cannot work out: the text as written.
    Unknown(String),
}

impl std::fmt::Display for Slot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Slot::N(n) => write!(f, "{n}"),
            Slot::Unknown(t) => write!(f, "`{t}`"),
        }
    }
}

/// What the check read from the working tree.
pub struct Tree {
    pub spawn: String,
    pub main: String,
    /// Sources that only declare constants and tables: `fjell-abi`, `fjell-service-api`, the platform's region table.
    pub declarations: Vec<(String, String)>,
    pub programs: Vec<Program>,
    pub libraries: Vec<(String, String)>,
}

pub struct Program {
    pub image: String,
    pub files: Vec<(String, String)>,
}

pub const SPAWN_PATH: &str = "crates/fjell-kernel/src/task/spawn.rs";
pub const MAIN_PATH: &str = "crates/fjell-kernel/src/main.rs";

/// `crates/services/fjell-neg-test` → `NEG_TEST`: the way `ImageId` names are derived everywhere in this tree.
pub fn image_name_for(dir: &str) -> String {
    dir.strip_prefix("fjell-")
        .unwrap_or(dir)
        .to_uppercase()
        .replace('-', "_")
}

/// Read the tree the way the other derivations do (`fjell_repo_scope`'s `Working`: tracked and untracked, not ignored).
pub fn read_tree(root: &std::path::Path) -> std::io::Result<Tree> {
    let files =
        fjell_repo_scope::files_with_extension(root, fjell_repo_scope::Scope::Working, "rs")?;
    let rel = |p: &std::path::Path| -> String {
        p.strip_prefix(root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    };
    let (mut spawn, mut main) = (String::new(), String::new());
    let mut declarations = Vec::new();
    let mut programs: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut libraries = Vec::new();
    for f in &files {
        let path = rel(f);
        let src = std::fs::read_to_string(f)?;
        if path == SPAWN_PATH {
            spawn = src;
            continue;
        }
        if path == MAIN_PATH {
            main = src;
            continue;
        }
        if path == "crates/fjell-abi/src/service.rs"
            || path == "crates/fjell-abi/src/spawn.rs"
            || path == "crates/fjell-kernel/src/platform/qemu_virt.rs"
            || path == "crates/fjell-cap/src/rights.rs"
            || path == "crates/fjell-abi/src/syscall.rs"
        {
            declarations.push((path.clone(), src.clone()));
        }
        if is_test_file(&path, &src) {
            continue;
        }
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() > 4
            && parts[0] == "crates"
            && (parts[1] == "services" || parts[1] == "drivers")
            && parts[3] == "src"
        {
            programs
                .entry(image_name_for(parts[2]))
                .or_default()
                .push((path, src));
        } else if parts.len() > 3
            && parts[0] == "crates"
            && parts[1] != "fjell-kernel"
            && parts[1] != "fjell-syscall"
            && parts[1] != "services"
            && parts[1] != "drivers"
            && path.contains("/src/")
        {
            libraries.push((path, src));
        }
    }
    // `fjell-service-api` also declares the slots' names and the `ready`/`chunked` wrappers; its path is a library path as well.
    for (p, s) in libraries.iter() {
        if p.starts_with("crates/fjell-service-api/") || p.starts_with("crates/fjell-abi/") {
            declarations.push((p.clone(), s.clone()));
        }
    }
    Ok(Tree {
        spawn,
        main,
        declarations,
        programs: programs
            .into_iter()
            .map(|(image, files)| Program { image, files })
            .collect(),
        libraries,
    })
}

/// A file that is only a host test: `tests.rs`, `*_tests.rs`, anything under `tests/` or `benches/`.
fn is_test_file(path: &str, _src: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or("");
    name == "tests.rs"
        || name.ends_with("_tests.rs")
        || path.contains("/tests/")
        || path.contains("/benches/")
        || path.contains("/fixtures/")
}

// ───────────────────────────── text helpers ─────────────────────────────

fn prepare(src: &str) -> String {
    let code = fjell_rust_scan::code_only(src);
    let ranges = fjell_rust_scan::test_module_ranges(&code);
    if ranges.is_empty() {
        return code;
    }
    let mut out = String::with_capacity(code.len());
    for (i, line) in code.split('\n').enumerate() {
        let n = i + 1;
        if ranges.iter().any(|(a, b)| n >= *a && n <= *b) {
            out.push_str(&" ".repeat(line.len()));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out.pop();
    out
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The index of the bracket that closes the one at `open`.
fn matching(s: &str, open: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    for (i, c) in b.iter().enumerate().skip(open) {
        match c {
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
    None
}

/// Split at `sep` where no bracket is open.
fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn line_of(src: &str, pos: usize) -> usize {
    src[..pos.min(src.len())]
        .bytes()
        .filter(|c| *c == b'\n')
        .count()
        + 1
}

/// Every call `name(` (also `name::<T>(`) in `s`: (start, qualifier, is_method, arguments).
struct Call {
    name: String,
    qualifier: String,
    method: bool,
    /// For a method call, the text of the receiver (`ep` in `ep.call(..)`).
    receiver: String,
    args: Vec<String>,
}

fn calls_in(s: &str) -> Vec<Call> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'(' {
            // the identifier directly before, allowing `::<..>`
            let mut j = i;
            while j > 0 && b[j - 1] == b' ' {
                j -= 1;
            }
            if j > 0 && b[j - 1] == b'>' {
                // turbofish: walk back to the matching `<`
                let mut d = 0i32;
                let mut k = j;
                while k > 0 {
                    k -= 1;
                    if b[k] == b'>' {
                        d += 1;
                    } else if b[k] == b'<' {
                        d -= 1;
                        if d == 0 {
                            break;
                        }
                    }
                }
                if k >= 2 && &b[k - 2..k] == b"::" {
                    j = k - 2;
                } else {
                    i += 1;
                    continue;
                }
            }
            let end = j;
            while j > 0 && is_ident(b[j - 1]) {
                j -= 1;
            }
            if j < end && !(b[j].is_ascii_digit()) {
                let name = &s[j..end];
                // `fn name(` is a definition, not a call; keywords are not calls
                let before = s[..j].trim_end();
                let is_def = before.ends_with("fn")
                    && (before.len() == 2 || !is_ident(before.as_bytes()[before.len() - 3]));
                if !is_def
                    && !matches!(
                        name,
                        "if" | "while"
                            | "match"
                            | "for"
                            | "return"
                            | "loop"
                            | "in"
                            | "as"
                            | "Some"
                            | "Ok"
                            | "Err"
                            | "None"
                    )
                {
                    let mut method = false;
                    let mut receiver = String::new();
                    if before.ends_with('.') {
                        method = true;
                        let rb = before[..before.len() - 1].as_bytes();
                        let mut k = rb.len();
                        while k > 0 && (is_ident(rb[k - 1]) || rb[k - 1] == b'.') {
                            k -= 1;
                        }
                        receiver = before[k..before.len() - 1].to_string();
                    }
                    let mut qualifier = String::new();
                    if !method && before.ends_with("::") {
                        let mut k = before.len() - 2;
                        while k > 0
                            && (is_ident(before.as_bytes()[k - 1])
                                || before.as_bytes()[k - 1] == b':')
                        {
                            k -= 1;
                        }
                        qualifier = before[k..before.len() - 2].to_string();
                    }
                    if let Some(close) = matching(s, i) {
                        out.push(Call {
                            name: name.to_string(),
                            qualifier,
                            method,
                            receiver,
                            args: split_top(&s[i + 1..close], ','),
                        });
                    }
                }
            }
        }
        i += 1;
    }
    out
}

// ───────────────────────────── declarations ─────────────────────────────

/// `const NAME: T = <expr>;` over every declaration source: name → expression (the first one; a name declared twice with different
/// values is dropped, so that it is `unresolved` and not guessed).
fn constants(sources: &[&str]) -> BTreeMap<String, Option<String>> {
    let mut out: BTreeMap<String, Option<String>> = BTreeMap::new();
    for src in sources {
        let mut rest = *src;
        while let Some(p) = rest.find("const ") {
            let boundary = p == 0 || !is_ident(rest.as_bytes()[p - 1]);
            let after = &rest[p + 6..];
            rest = after;
            if !boundary {
                continue;
            }
            let Some(colon) = after.find(':') else {
                continue;
            };
            let name = after[..colon].trim();
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
            {
                continue;
            }
            let Some(eq) = after.find('=') else { continue };
            if eq < colon {
                continue;
            }
            let Some(semi) = after[eq..].find(';') else {
                continue;
            };
            let expr = squash(&after[eq + 1..eq + semi]);
            match out.get(name) {
                Some(Some(old)) if *old != expr => {
                    out.insert(name.to_string(), None);
                }
                Some(_) => {}
                None => {
                    out.insert(name.to_string(), Some(expr));
                }
            }
        }
    }
    out
}

fn parse_number(t: &str) -> Option<u32> {
    let t: String = t.chars().filter(|c| *c != '_').collect();
    let t = t.trim_end_matches(|c: char| c == 'u' || c == 'i' || c.is_ascii_digit() && false);
    let (num, _suffix) = {
        let mut end = t.len();
        for sfx in ["u64", "u32", "u16", "u8", "usize", "i32", "i64"] {
            if let Some(stripped) = t.strip_suffix(sfx) {
                end = stripped.len();
                break;
            }
        }
        (&t[..end], &t[end..])
    };
    if let Some(h) = num.strip_prefix("0x") {
        u32::from_str_radix(h, 16).ok()
    } else {
        num.parse().ok()
    }
}

/// Evaluate a slot/handle expression to a number where it is one: a literal, a constant, `X as T`, `CapHandle(X)`, `CapHandle::new(X, ..)`,
/// `a + b`. `locals` are the `let`s of the function (name → initialiser).
fn eval(expr: &str, consts: &BTreeMap<String, Option<String>>, depth: usize) -> Option<u32> {
    if depth > 8 {
        return None;
    }
    let mut e = squash(expr);
    loop {
        let t = e.trim().to_string();
        let t = t.strip_prefix('&').map(str::trim).unwrap_or(&t).to_string();
        let t = t.strip_suffix(".0").unwrap_or(&t).to_string();
        let t = if t.starts_with('(') && t.ends_with(')') && matching(&t, 0) == Some(t.len() - 1) {
            t[1..t.len() - 1].to_string()
        } else {
            t
        };
        if t == e {
            break;
        }
        e = t;
    }
    for wrapper in [
        "fjell_cap::CapHandle::new(",
        "CapHandle::new(",
        "fjell_cap::CapHandle(",
        "CapHandle(",
    ] {
        if let Some(inner) = e.strip_prefix(wrapper) {
            if let Some(close) = matching(&format!("({inner}"), 0) {
                let args = split_top(&inner[..close - 1], ',');
                return args.first().and_then(|a| eval(a, consts, depth + 1));
            }
        }
    }
    let parts = split_top_plus(&e);
    if parts.len() > 1 {
        let mut sum = 0u32;
        for p in parts {
            sum = sum.checked_add(eval(&p, consts, depth + 1)?)?;
        }
        return Some(sum);
    }
    if let Some((l, _ty)) = e.rsplit_once(" as ") {
        return eval(l, consts, depth + 1);
    }
    if let Some(n) = parse_number(&e) {
        return Some(n);
    }
    let last = e.rsplit("::").next().unwrap_or(&e).to_string();
    match consts.get(&last) {
        Some(Some(v)) if *v != e => eval(v, consts, depth + 1),
        _ => None,
    }
}

fn split_top_plus(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if c == '+' && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    out.push(cur.trim().to_string());
    out
}

// ───────────────────────────── grants ─────────────────────────────

/// A `let NAME: T = match image_id { arm => value, .. };` table of `spawn.rs`: image → the arm's text.
fn image_table(spawn: &str, name: &str) -> Option<(Vec<(Vec<String>, String)>, bool)> {
    let head = format!("let {name}");
    let at = spawn.find(&head)?;
    let m = spawn[at..].find("match image_id {")? + at;
    let open = m + "match image_id ".len();
    let close = matching(spawn, open)?;
    let body = &spawn[open + 1..close];
    // arms: `PATTERN => value,` where the value is an expression or a braced block
    let mut arms = Vec::new();
    let mut i = 0;
    let b = body.as_bytes();
    while i < b.len() {
        let Some(arrow) = body[i..].find("=>") else {
            break;
        };
        let pat = &body[i..i + arrow];
        let mut j = i + arrow + 2;
        while j < b.len() && b[j] == b' ' || j < b.len() && b[j] == b'\n' {
            j += 1;
        }
        let vend;
        if j < b.len() && b[j] == b'{' {
            vend = matching(body, j).map(|e| e + 1).unwrap_or(b.len());
        } else {
            // up to the `,` at depth 0
            let mut d = 0i32;
            let mut k = j;
            while k < b.len() {
                match b[k] {
                    b'(' | b'[' | b'{' => d += 1,
                    b')' | b']' | b'}' => d -= 1,
                    b',' if d == 0 => break,
                    _ => {}
                }
                k += 1;
            }
            vend = k;
        }
        let imgs: Vec<String> = pat
            .split('|')
            .filter_map(|p| {
                p.trim()
                    .rsplit("ImageId::")
                    .next()
                    .map(|x| x.trim().to_string())
            })
            .filter(|x| !x.is_empty())
            .collect();
        let default = pat.trim() == "_";
        arms.push((
            if default { vec!["_".to_string()] } else { imgs },
            squash(&body[j..vend.min(b.len())]),
        ));
        i = vend + 1;
    }
    Some((arms, true))
}

/// The images (names) an arm list gives a value other than `None` to; `_` arms are the default.
fn table_images(
    arms: &[(Vec<String>, String)],
    all: &[String],
    none_pat: &str,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let named: BTreeSet<&String> = arms.iter().flat_map(|(i, _)| i.iter()).collect();
    for (imgs, val) in arms {
        if imgs.len() == 1 && imgs[0] == "_" {
            if val.trim() != none_pat {
                for a in all {
                    if !named.contains(a) {
                        out.push((a.clone(), val.clone()));
                    }
                }
            }
            continue;
        }
        if val.trim() != none_pat {
            for i in imgs {
                out.push((i.clone(), val.clone()));
            }
        }
    }
    out
}

fn rights_named(
    expr: &str,
    consts: &BTreeMap<String, Option<String>>,
    depth: usize,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = expr;
    while let Some(i) = rest.find("CapRights::") {
        let after = &rest[i + "CapRights::".len()..];
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !name.is_empty() && name != "NONE" {
            match consts.get(&name) {
                // a named set of rights: `CapRights(Self::SEND.0 | Self::REPLY.0 | ..)`
                Some(Some(v)) if v.contains("Self::") && depth < 4 => {
                    let mut inner = Vec::new();
                    let mut r2 = v.as_str();
                    while let Some(k) = r2.find("Self::") {
                        let a = &r2[k + 6..];
                        let n: String = a
                            .chars()
                            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                            .collect();
                        inner.push(format!("CapRights::{n}"));
                        r2 = &a[n.len()..];
                    }
                    out.extend(rights_named(&inner.join(" | "), consts, depth + 1));
                }
                _ => out.push(name.clone()),
            }
        }
        rest = &after[name.len()..];
    }
    if out.is_empty() && !expr.contains("CapRights::NONE") {
        // an identifier that names a constant of rights
        let t = squash(expr);
        let last = t.rsplit("::").next().unwrap_or(&t).to_string();
        if depth < 4
            && last
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
        {
            if let Some(Some(v)) = consts.get(&last) {
                let inner = rights_named(v, consts, depth + 1);
                if !inner.is_empty() {
                    return inner;
                }
            }
        }
        out.push("?".to_string());
    }
    out
}

struct Ctx<'a> {
    all_images: &'a [String],
    consts: &'a BTreeMap<String, Option<String>>,
    ep_obj: Vec<(String, String)>,
    ep_rights: Vec<(String, String)>,
    regions: Vec<(String, Vec<u32>)>,
    restartable: u32,
}

/// The enclosing `{` blocks of `pos`, innermost last: (header text before the `{`).
fn enclosing_headers(src: &str, pos: usize) -> Vec<String> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut i = pos;
    while i > 0 {
        i -= 1;
        match b[i] {
            b'}' => depth += 1,
            b'{' => {
                if depth == 0 {
                    // header: back to the previous `;`, `{` or `}` at this level
                    let mut j = i;
                    let mut d = 0i32;
                    while j > 0 {
                        let c = b[j - 1];
                        if c == b')' || c == b']' {
                            d += 1;
                        } else if c == b'(' || c == b'[' {
                            d -= 1;
                        }
                        if d == 0 && (c == b';' || c == b'{' || c == b'}') {
                            break;
                        }
                        j -= 1;
                    }
                    out.push(squash(&src[j..i]));
                } else {
                    depth -= 1;
                }
            }
            _ => {}
        }
    }
    out.reverse();
    out
}

fn images_in_condition(cond: &str, all: &[String]) -> Option<Vec<String>> {
    if !cond.contains("image_id") {
        return None;
    }
    let mut imgs = Vec::new();
    let mut rest = cond;
    while let Some(i) = rest.find("ImageId::") {
        let after = &rest[i + "ImageId::".len()..];
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if all.contains(&name) {
            imgs.push(name.clone());
        }
        rest = &after[name.len()..];
    }
    if imgs.is_empty() { None } else { Some(imgs) }
}

/// Every grant of `src` (spawn.rs or main.rs), expanded to programs and slots.
fn grants_in(
    file: &str,
    src: &str,
    ctx: &Ctx,
    default_image: Option<&str>,
    out: &mut Vec<Grant>,
    why: &mut Vec<String>,
) {
    let mut from = 0;
    while let Some(p) = src[from..].find("cs.grant(") {
        let at = from + p;
        from = at + 1;
        let open = at + "cs.grant".len();
        let Some(close) = matching(src, open) else {
            continue;
        };
        let args = split_top(&src[open + 1..close], ',');
        if args.len() < 2 {
            continue;
        }
        let slot_expr = args[0].clone();
        let cap = args[1..].join(",");
        let site = format!("{file}:{}", line_of(src, at));
        let kind =
            field(&cap, "kind").and_then(|k| k.strip_prefix("CapKind::").map(str::to_string));
        let Some(kind) = kind else {
            why.push(format!("{site}: a grant whose kind it cannot read"));
            continue;
        };
        let rights_expr = field(&cap, "rights").unwrap_or_default();
        // who: from the enclosing conditions
        let mut images: Option<Vec<String>> = default_image.map(|d| vec![d.to_string()]);
        let mut loop_slots: Option<Vec<u32>> = None;
        let mut loop_objects: Vec<Option<u32>> = Vec::new();
        let mut rights_from_table = false;
        let mut regions_for: Option<&Vec<(String, Vec<u32>)>> = None;
        for h in enclosing_headers(src, at) {
            if h.starts_with("if let Some(ep_obj) =") {
                images = Some(ctx.ep_obj.iter().map(|(i, _)| i.clone()).collect());
                rights_from_table = rights_expr.trim() == "ep_rights";
            } else if h.starts_with("if let Some(regions) =") {
                regions_for = Some(&ctx.regions);
                images = Some(ctx.regions.iter().map(|(i, _)| i.clone()).collect());
            } else if let Some(i) = images_in_condition(&h, ctx.all_images) {
                if h.starts_with("if ") {
                    images = Some(i);
                }
            } else if h.starts_with("for ") && h.contains("RESTARTABLE") {
                loop_slots = Some((0..ctx.restartable).collect());
            } else if h.starts_with("for (slot, object_id) in [") {
                loop_slots = Some(Vec::new());
                // the slots are the first element of each tuple of the array literal in the header
                if let Some(a) = h.find('[') {
                    if let Some(e) = matching(&h, a) {
                        let mut v = Vec::new();
                        for t in split_top(&h[a + 1..e], ',') {
                            let t = t.trim().trim_start_matches('(').trim_end_matches(')');
                            let mut parts = t.splitn(2, ',');
                            let first = parts.next().unwrap_or("");
                            let second = parts.next().unwrap_or("");
                            if let Some(n) = eval(first, ctx.consts, 0) {
                                v.push(n);
                                loop_objects.push(eval(second.trim(), ctx.consts, 0));
                            }
                        }
                        loop_slots = Some(v);
                    }
                }
            }
        }
        let images = images.unwrap_or_else(|| ctx.all_images.to_vec());
        let table_rights: BTreeMap<&str, &str> = ctx
            .ep_rights
            .iter()
            .map(|(i, v)| (i.as_str(), v.as_str()))
            .collect();
        for image in &images {
            let rights_text = if rights_from_table {
                table_rights
                    .get(image.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_default()
            } else {
                rights_expr.clone()
            };
            let rights = rights_named(&rights_text, ctx.consts, 0);
            // slots
            let mut slots: Vec<Slot> = Vec::new();
            let expr = squash(&slot_expr);
            let region_slots = regions_for
                .and_then(|r| r.iter().find(|(i, _)| i == image).map(|(_, v)| v.clone()));
            if expr == "31 + region_idx" {
                match region_slots {
                    Some(v) => slots.extend(v.iter().map(|r| Slot::N(31 + r))),
                    None => slots.push(Slot::Unknown(expr.clone())),
                }
            } else if expr.ends_with("+ i") && loop_slots.is_some() {
                let base = expr
                    .trim_end_matches("+ i")
                    .trim()
                    .trim_end_matches("as usize")
                    .trim()
                    .to_string();
                match eval(&base, ctx.consts, 0) {
                    Some(b) => {
                        slots.extend(loop_slots.clone().unwrap().iter().map(|i| Slot::N(b + i)))
                    }
                    None => slots.push(Slot::Unknown(expr.clone())),
                }
            } else if expr == "slot" && loop_slots.is_some() {
                slots.extend(loop_slots.clone().unwrap().iter().map(|i| Slot::N(*i)));
            } else if let Some(n) = eval(&expr, ctx.consts, 0) {
                slots.push(Slot::N(n));
            } else {
                slots.push(Slot::Unknown(expr.clone()));
            }
            for s in slots {
                let object = if kind != "Endpoint" {
                    Object::NotAnEndpoint
                } else {
                    // `object_id: X`, or the shorthand `object_id,` of a loop's variable
                    let o = field(&cap, "object_id")
                        .map(|f| squash(&f))
                        .unwrap_or_else(|| {
                            if squash(&cap).contains("object_id,") {
                                "object_id".to_string()
                            } else {
                                String::new()
                            }
                        });
                    if o == "ep_obj" {
                        // the table's own value for this image: `Some(6)`, `Some(NAME)`
                        let v = ctx
                            .ep_obj
                            .iter()
                            .find(|(i, _)| i == image)
                            .map(|(_, v)| v.clone())
                            .unwrap_or_default();
                        let v = v
                            .trim()
                            .trim_start_matches('{')
                            .trim_end_matches('}')
                            .trim()
                            .to_string();
                        let inner = v
                            .strip_prefix("Some(")
                            .and_then(|x| x.strip_suffix(')'))
                            .unwrap_or("");
                        match eval(inner, ctx.consts, 0) {
                            Some(n) => Object::N(n),
                            None => Object::Unknown(format!("ep_obj arm `{v}`")),
                        }
                    } else if o == "e.object" {
                        Object::Brokered
                    } else if o == "object_id" && loop_slots.is_some() {
                        let idx = match &s {
                            Slot::N(n) => loop_slots
                                .as_ref()
                                .and_then(|v| v.iter().position(|x| x == n)),
                            Slot::Unknown(_) => None,
                        };
                        match idx.and_then(|i| loop_objects.get(i).copied().flatten()) {
                            Some(n) => Object::N(n),
                            None => Object::Unknown(o),
                        }
                    } else {
                        match eval(&o, ctx.consts, 0) {
                            Some(n) => Object::N(n),
                            None => Object::Unknown(o),
                        }
                    }
                };
                out.push(Grant {
                    image: image.clone(),
                    slot: s,
                    kind: kind.clone(),
                    rights: rights.clone(),
                    site: site.clone(),
                    object,
                });
            }
        }
    }
}

/// The value of `name: <value>,` inside a `Capability { .. }` literal.
fn field(cap: &str, name: &str) -> Option<String> {
    let key = format!("{name}:");
    let mut from = 0;
    while let Some(p) = cap[from..].find(&key) {
        let at = from + p;
        from = at + 1;
        if at > 0 && is_ident(cap.as_bytes()[at - 1]) {
            continue;
        }
        let rest = &cap[at + key.len()..];
        let mut d = 0i32;
        let mut end = rest.len();
        for (i, c) in rest.char_indices() {
            match c {
                '(' | '[' | '{' => d += 1,
                ')' | ']' | '}' => {
                    if d == 0 {
                        end = i;
                        break;
                    }
                    d -= 1;
                }
                ',' if d == 0 => {
                    end = i;
                    break;
                }
                _ => {}
            }
        }
        return Some(squash(&rest[..end]));
    }
    None
}

/// Every grant, expanded to a program and a slot. `Err` names what it cannot read.
pub fn all_grants(tree: &Tree, images: &[String]) -> Result<Vec<Grant>, Vec<String>> {
    let spawn = prepare(&tree.spawn);
    let main = prepare(&tree.main);
    let decl: Vec<String> = tree.declarations.iter().map(|(_, s)| prepare(s)).collect();
    let mut srcs: Vec<&str> = decl.iter().map(String::as_str).collect();
    srcs.push(&spawn);
    srcs.push(&main);
    let consts = constants(&srcs);
    let mut why = Vec::new();
    let table = |name: &str, none: &str| -> Vec<(String, String)> {
        match image_table(&spawn, name) {
            Some((arms, _)) => table_images(&arms, images, none),
            None => Vec::new(),
        }
    };
    let ep_obj = table("ep_obj", "None");
    let ep_rights = match image_table(&spawn, "ep_rights") {
        Some((arms, _)) => table_images(&arms, images, "-"),
        None => Vec::new(),
    };
    let regions: Vec<(String, Vec<u32>)> = table("mmio_regions_for_service", "None")
        .into_iter()
        .map(|(i, v)| {
            // the arm is a block with `static X: &[usize] = &[0, 1, ..]; Some(X)`
            let mut nums = Vec::new();
            if let Some(a) = v.find("= &[") {
                if let Some(e) = matching(&v, a + 3) {
                    for n in split_top(&v[a + 4..e], ',') {
                        if let Ok(n) = n.trim().parse::<u32>() {
                            nums.push(n);
                        }
                    }
                }
            }
            (i, nums)
        })
        .collect();
    let restartable = restartable_count(&tree.declarations);
    if ep_obj.is_empty() {
        why.push("spawn.rs: the `ep_obj` table is not where the check reads it".to_string());
    }
    let ctx = Ctx {
        all_images: images,
        consts: &consts,
        ep_obj,
        ep_rights,
        regions,
        restartable,
    };
    let mut out = Vec::new();
    grants_in("task/spawn.rs", &spawn, &ctx, None, &mut out, &mut why);
    grants_in("main.rs", &main, &ctx, Some("INIT"), &mut out, &mut why);
    if why.is_empty() { Ok(out) } else { Err(why) }
}

fn restartable_count(decls: &[(String, String)]) -> u32 {
    for (p, s) in decls {
        if p.ends_with("fjell-abi/src/spawn.rs") {
            let code = prepare(s);
            if let Some(at) = code.find("RESTARTABLE") {
                if let Some(eq) = code[at..].find('=') {
                    let start = at + eq;
                    if let Some(open) = code[start..].find('[') {
                        if let Some(close) = matching(&code, start + open) {
                            // one entry per top-level `(`
                            let body = &code[start + open + 1..close];
                            return split_top(body, ',')
                                .into_iter()
                                .filter(|e| e.starts_with('('))
                                .count() as u32;
                        }
                    }
                }
            }
        }
    }
    0
}

// ───────────────────────────── what a program calls ─────────────────────────────

/// The pseudo-parameter that stands for `self`.
const SELF: usize = usize::MAX;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Target {
    Slot(u32),
    Param(usize),
    Kind(String),
    /// `x.field`: the values written to a field of that name in the program (`Slots` after expansion).
    Field(String),
    Unresolved(String),
}

struct FnDef {
    name: String,
    stem: String,
    params: Vec<String>,
    has_self: bool,
    body: String,
    /// The same span of the source with strings intact: an `asm!` names its system call in one (`"li a7, 20"`).
    raw_body: String,
    own: bool,
}

fn functions_of(file: &str, src: &str, own: bool) -> Vec<FnDef> {
    let code = prepare(src);
    let b = code.as_bytes();
    let stem = std::path::Path::new(file)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(p) = code[i..].find("fn ") {
        let at = i + p;
        i = at + 3;
        if at > 0 && is_ident(b[at - 1]) {
            continue;
        }
        let rest = &code[at + 3..];
        let name: String = rest.chars().take_while(|c| is_ident(*c as u8)).collect();
        if name.is_empty() {
            continue;
        }
        let mut j = at + 3 + name.len();
        // generics
        if code[j..].starts_with('<') {
            let mut d = 0i32;
            while j < b.len() {
                if b[j] == b'<' {
                    d += 1;
                } else if b[j] == b'>' {
                    d -= 1;
                    if d == 0 {
                        j += 1;
                        break;
                    }
                }
                j += 1;
            }
        }
        if !code[j..].starts_with('(') {
            continue;
        }
        let Some(pe) = matching(&code, j) else {
            continue;
        };
        let params_text = &code[j + 1..pe];
        // the body: the first `{` before a `;` after the parameters
        let mut k = pe + 1;
        let mut body_open = None;
        let mut depth = 0i32;
        while k < b.len() {
            match b[k] {
                b'(' | b'[' => depth += 1,
                b')' | b']' => depth -= 1,
                b'{' if depth == 0 => {
                    body_open = Some(k);
                    break;
                }
                b';' if depth == 0 => break,
                _ => {}
            }
            k += 1;
        }
        let Some(bo) = body_open else { continue };
        let Some(bc) = matching(&code, bo) else {
            continue;
        };
        let mut params = Vec::new();
        let mut has_self = false;
        for (n, p) in split_top(params_text, ',').into_iter().enumerate() {
            let _ = n;
            let t = p.trim();
            if t.ends_with("self") {
                has_self = true;
                continue;
            }
            let nm = t
                .split(':')
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches("mut ")
                .trim()
                .to_string();
            params.push(nm);
        }
        out.push(FnDef {
            name,
            stem: stem.clone(),
            params,
            has_self,
            body: code[bo..=bc].to_string(),
            raw_body: src.get(bo..=bc).unwrap_or("").to_string(),
            own,
        });
        // nested functions are found by the same scan, because `i` continues from the `fn` token
    }
    out
}

/// The `let NAME ... = <init>;` of a function, last one wins on a name: name → initialiser text.
fn locals(body: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut from = 0;
    while let Some(p) = body[from..].find("let ") {
        let at = from + p;
        from = at + 4;
        if at > 0 && is_ident(body.as_bytes()[at - 1]) {
            continue;
        }
        let rest = &body[at + 4..];
        // the pattern runs to the `=` at depth 0 (not `==`, `=>`)
        let rb = rest.as_bytes();
        let mut d = 0i32;
        let mut eq = None;
        for (i, c) in rb.iter().enumerate() {
            match c {
                b'(' | b'[' | b'{' | b'<' => d += 1,
                b')' | b']' | b'}' | b'>' => d -= 1,
                b';' if d <= 0 => break,
                b'=' if d <= 0 => {
                    let next = rb.get(i + 1).copied();
                    if next != Some(b'=') && next != Some(b'>') {
                        eq = Some(i);
                    }
                    break;
                }
                _ => {}
            }
        }
        let Some(eq) = eq else { continue };
        let mut pattern = rest[..eq].to_string();
        // a type annotation is not a name
        if let Some(c) = pattern.find(':') {
            if !pattern[..c].contains('(') {
                pattern.truncate(c);
            }
        }
        let mut names = Vec::new();
        let pb = pattern.as_bytes();
        let mut i = 0;
        while i < pb.len() {
            if is_ident(pb[i]) {
                let st = i;
                while i < pb.len() && is_ident(pb[i]) {
                    i += 1;
                }
                let w = &pattern[st..i];
                let first = w.as_bytes()[0];
                if !(first.is_ascii_uppercase()
                    || first.is_ascii_digit()
                    || matches!(w, "mut" | "ref" | "_"))
                {
                    names.push(w.to_string());
                }
            } else {
                i += 1;
            }
        }
        if names.is_empty() {
            continue;
        }
        // the initialiser runs to the `;` at depth 0
        let init = &rest[eq + 1..];
        let mut d = 0i32;
        let mut end = init.len();
        for (i, c) in init.char_indices() {
            match c {
                '(' | '[' | '{' => d += 1,
                ')' | ']' | '}' => d -= 1,
                ';' if d == 0 => {
                    end = i;
                    break;
                }
                _ => {}
            }
        }
        let init = squash(&init[..end]);
        for n in names {
            out.insert(n, init.clone());
        }
    }
    out
}

/// The rights a mask expression names: every single-bit right that appears as a token in it, following a `let` of a local once, and
/// `@mask:<i>` for a parameter of the function (the rights named in the argument that the caller gives).
fn mask_rights(
    expr: &str,
    f: &FnDef,
    locals: &BTreeMap<String, String>,
    rights: &BTreeSet<String>,
    depth: usize,
) -> Vec<String> {
    let mut out = Vec::new();
    let b = expr.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if is_ident(b[i]) {
            let st = i;
            while i < b.len() && is_ident(b[i]) {
                i += 1;
            }
            let w = &expr[st..i];
            let after_dot = st > 0 && b[st - 1] == b'.';
            if rights.contains(w) {
                out.push(w.to_string());
            } else if !after_dot {
                if let Some(j) = f.params.iter().position(|p| p == w) {
                    out.push(format!("@mask:{j}"));
                } else if depth < 4 {
                    if let Some(init) = locals.get(w) {
                        out.extend(mask_rights(init, f, locals, rights, depth + 1));
                    }
                }
            }
        } else {
            i += 1;
        }
    }
    out
}

fn resolve(
    expr: &str,
    f: &FnDef,
    locals: &BTreeMap<String, String>,
    consts: &BTreeMap<String, Option<String>>,
    depth: usize,
) -> Target {
    let e0 = squash(expr);
    if let Some(n) = eval(&e0, consts, 0) {
        return Target::Slot(n);
    }
    // peel: `&`, `.0`, `CapHandle(..)`, `as T`, parentheses
    let mut e = e0.clone();
    loop {
        let t = e.trim().trim_start_matches('&').trim();
        let t = t.strip_prefix("mut ").unwrap_or(t).trim().to_string();
        let t = t.strip_suffix(".0").map(str::to_string).unwrap_or(t);
        let t = match t.rsplit_once(" as ") {
            Some((l, ty)) if ty.bytes().all(is_ident) => l.to_string(),
            _ => t,
        };
        let mut t2 = t.clone();
        for w in [
            "fjell_cap::CapHandle::new(",
            "CapHandle::new(",
            "fjell_cap::CapHandle(",
            "CapHandle(",
        ] {
            if let Some(inner) = t.strip_prefix(w) {
                if let Some(close) = matching(&format!("({inner}"), 0) {
                    t2 = split_top(&inner[..close - 1], ',')
                        .first()
                        .cloned()
                        .unwrap_or_default();
                }
            }
        }
        let t3 =
            if t2.starts_with('(') && t2.ends_with(')') && matching(&t2, 0) == Some(t2.len() - 1) {
                t2[1..t2.len() - 1].to_string()
            } else {
                t2
            };
        if t3 == e {
            break;
        }
        e = t3;
    }
    if let Some(n) = eval(&e, consts, 0) {
        return Target::Slot(n);
    }
    if f.has_self && (e == "self" || e.starts_with("self.")) {
        return Target::Param(SELF);
    }
    // a newtype around a handle: `Ep(SLOT)`, `Ep::new(SLOT)`
    if let Some(open) = e.find('(') {
        let head = &e[..open];
        let first = head.rsplit("::").next().unwrap_or("");
        if !head.is_empty()
            && first.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            && !first
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c == b'_' || c.is_ascii_digit())
            && matching(&e, open) == Some(e.len() - 1)
        {
            let args = split_top(&e[open + 1..e.len() - 1], ',');
            if args.len() == 1 && depth < 6 {
                return resolve(&args[0], f, locals, consts, depth + 1);
            }
        }
    }
    if let Some((obj, field)) = e.split_once('.') {
        if !obj.is_empty()
            && obj.bytes().all(is_ident)
            && !field.is_empty()
            && field.bytes().all(is_ident)
            && field.bytes().any(|c| c.is_ascii_alphabetic())
            && !f.params.iter().any(|p| p == obj && false)
        {
            return Target::Field(field.to_string());
        }
    }
    if e.bytes().all(is_ident) && !e.is_empty() {
        if let Some(i) = f.params.iter().position(|p| *p == e) {
            return Target::Param(i);
        }
        if depth < 6 {
            if let Some(init) = locals.get(&e) {
                return resolve_init(init, f, locals, consts, depth + 1, &e0);
            }
        }
    }
    Target::Unresolved(e0)
}

/// The initialiser of a `let`: a derived handle is the slot it was copied or minted from.
fn resolve_init(
    init: &str,
    f: &FnDef,
    locals: &BTreeMap<String, String>,
    consts: &BTreeMap<String, Option<String>>,
    depth: usize,
    original: &str,
) -> Target {
    for prim in ["sys_cap_copy", "sys_cap_mint"] {
        if let Some(p) = init.find(prim) {
            let after = &init[p + prim.len()..];
            if after.trim_start().starts_with('(') {
                let open = p + prim.len() + (after.len() - after.trim_start().len());
                if let Some(close) = matching(init, open) {
                    let args = split_top(&init[open + 1..close], ',');
                    if let Some(a0) = args.first() {
                        return resolve(a0, f, locals, consts, depth);
                    }
                }
            }
        }
    }
    match resolve(init, f, locals, consts, depth) {
        Target::Unresolved(_) => Target::Unresolved(squash(original)),
        t => t,
    }
}

/// Every value written to a field called `name` in `sources` (`name: 3,` / `name: SOME_CONST,`); `None` when one is not a number the
/// check can read. A type annotation (`name: u32,`) is not a value.
fn field_values(
    sources: &[String],
    name: &str,
    consts: &BTreeMap<String, Option<String>>,
) -> Option<Vec<u32>> {
    let key = format!("{name}:");
    let mut out = Vec::new();
    for src in sources {
        let mut from = 0;
        while let Some(p) = src[from..].find(&key) {
            let at = from + p;
            from = at + 1;
            if at > 0 && is_ident(src.as_bytes()[at - 1]) {
                continue;
            }
            let rest = &src[at + key.len()..];
            let end = rest.find([',', '}', '\n', ';']).unwrap_or(rest.len());
            let v = rest[..end].trim();
            if matches!(
                v,
                "u8" | "u16"
                    | "u32"
                    | "u64"
                    | "usize"
                    | "i32"
                    | "bool"
                    | "CapHandle"
                    | "fjell_cap::CapHandle"
            ) {
                continue;
            }
            out.push(eval(v, consts, 0)?);
        }
    }
    Some(out)
}

/// The system calls made by hand in `raw` (a function body, strings intact): (number, the expression in `a0`).
fn asm_calls(raw: &str) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = raw[from..].find("li a7,") {
        let at = from + p;
        from = at + 6;
        let num: String = raw[at + 6..]
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let Ok(num) = num.parse::<u32>() else {
            continue;
        };
        // the block's register list: `in("a0") EXPR`, `inlateout("a0") EXPR =>`, `inout("a0") EXPR`
        let block_end = raw[at..]
            .find("options(")
            .map(|e| at + e)
            .unwrap_or(raw.len());
        let block = &raw[at..block_end];
        let Some(k) = block.find("(\"a0\")") else {
            continue;
        };
        let rest = &block[k + 6..];
        let end = rest.find(['=', ',']).unwrap_or(rest.len());
        let e = rest[..end].trim();
        let e = e.strip_suffix("as usize").unwrap_or(e).trim();
        out.push((num, e.to_string()));
    }
    out
}

/// What each program's code asks of each slot: (image) → set of (slot, right), plus what is asked by kind, plus what it cannot work out.
pub struct Uses {
    pub by_slot: BTreeMap<String, BTreeSet<(u32, String)>>,
    pub by_kind: BTreeMap<String, BTreeSet<(String, String)>>,
    /// image → (call, handle as written) the check could not tie to a slot
    pub unresolved: BTreeMap<String, BTreeSet<(String, String)>>,
}

pub fn uses(tree: &Tree) -> Uses {
    let right_names: BTreeSet<String> = tree
        .declarations
        .iter()
        .filter(|(p, _)| p.ends_with("fjell-cap/src/rights.rs"))
        .flat_map(|(_, s)| crate::rights_census::single_bit_rights(s))
        .map(|(n, _)| n)
        .collect();
    let syscall_names: BTreeMap<u32, String> = tree
        .declarations
        .iter()
        .filter(|(p, _)| p.ends_with("fjell-abi/src/syscall.rs"))
        .flat_map(|(_, s)| {
            // `IpcSend = 20,` inside `enum SyscallNumber`
            let mut v = Vec::new();
            for line in s.lines() {
                let t = line.trim();
                if let Some((name, num)) = t.split_once('=') {
                    let name = name.trim();
                    let num = num.trim().trim_end_matches(',').trim();
                    if !name.is_empty()
                        && name.bytes().all(is_ident)
                        && name.as_bytes()[0].is_ascii_uppercase()
                        && !name.contains("const")
                    {
                        if let Ok(n) = num.parse::<u32>() {
                            v.push((n, name.to_string()));
                        }
                    }
                }
            }
            v
        })
        .collect();
    let decl: Vec<String> = tree.declarations.iter().map(|(_, s)| prepare(s)).collect();
    let mut all_prepared: Vec<String> = decl;
    for p in &tree.programs {
        for (_, s) in &p.files {
            all_prepared.push(prepare(s));
        }
    }
    for (_, s) in &tree.libraries {
        all_prepared.push(prepare(s));
    }
    let consts_all = constants(&all_prepared.iter().map(String::as_str).collect::<Vec<_>>());

    let mut lib_fns: Vec<FnDef> = Vec::new();
    for (p, s) in &tree.libraries {
        lib_fns.extend(functions_of(p, s, false));
    }
    let mut result = Uses {
        by_slot: BTreeMap::new(),
        by_kind: BTreeMap::new(),
        unresolved: BTreeMap::new(),
    };
    for prog in &tree.programs {
        let own_prepared: Vec<String> = prog.files.iter().map(|(_, s)| prepare(s)).collect();
        // constants of this program come first
        let mut own_consts =
            constants(&own_prepared.iter().map(String::as_str).collect::<Vec<_>>());
        for (k, v) in &consts_all {
            own_consts.entry(k.clone()).or_insert_with(|| v.clone());
        }
        let mut fns: Vec<FnDef> = Vec::new();
        for (p, s) in &prog.files {
            fns.extend(functions_of(p, s, true));
        }
        // the facts of every function: set of (Target, right)
        let all: Vec<&FnDef> = fns.iter().chain(lib_fns.iter()).collect();
        let locs: Vec<BTreeMap<String, String>> = all.iter().map(|f| locals(&f.body)).collect();
        let calls: Vec<Vec<Call>> = all.iter().map(|f| calls_in(&f.body)).collect();
        let mut facts: Vec<BTreeSet<(Target, String)>> = vec![BTreeSet::new(); all.len()];
        // direct facts
        for (n, f) in all.iter().enumerate() {
            for c in &calls[n] {
                if let Some((_, idx, rights)) = NEEDS.iter().find(|(name, _, _)| *name == c.name) {
                    let Some(arg) = c.args.get(*idx) else {
                        continue;
                    };
                    let t = resolve(arg, f, &locs[n], &own_consts, 0);
                    for r in *rights {
                        facts[n].insert((t.clone(), (*r).to_string()));
                    }
                    // a mint can only narrow: the rights it names are asked of the capability it is made from
                    if c.name == "sys_cap_mint" {
                        if let Some(mask) = c.args.get(2) {
                            for r in mask_rights(mask, f, &locs[n], &right_names, 0) {
                                facts[n].insert((t.clone(), r));
                            }
                        }
                    }
                } else if let Some((_, kind, rights)) =
                    HELD_BY_KIND.iter().find(|(name, _, _)| *name == c.name)
                {
                    for r in *rights {
                        facts[n].insert((Target::Kind((*kind).to_string()), (*r).to_string()));
                    }
                }
            }
        }
        // a system call made by hand
        for (n, f) in all.iter().enumerate() {
            for (num, arg) in asm_calls(&f.raw_body) {
                let name = syscall_names.get(&num).cloned().unwrap_or_default();
                match ASM_NEEDS.iter().find(|(v, _)| *v == name) {
                    Some((_, rights)) => {
                        let t = resolve(&arg, f, &locs[n], &own_consts, 0);
                        for r in *rights {
                            facts[n].insert((t.clone(), (*r).to_string()));
                        }
                    }
                    None => {
                        facts[n].insert((
                            Target::Unresolved(format!("a system call by hand, number {num}")),
                            "?".to_string(),
                        ));
                    }
                }
            }
        }
        // propagate through calls to functions of the program and of the libraries
        let lookup = |c: &Call, caller: &FnDef| -> Vec<usize> {
            let mut v: Vec<usize> = all
                .iter()
                .enumerate()
                .filter(|(_, g)| {
                    g.name == c.name
                        && (!c.method || g.has_self)
                        && (c.method || !g.has_self || !c.qualifier.is_empty())
                })
                .map(|(i, _)| i)
                .collect();
            if v.iter().any(|i| all[*i].own) && caller.own {
                v.retain(|i| all[*i].own);
            } else if !c.qualifier.is_empty() {
                let last = c.qualifier.rsplit("::").next().unwrap_or("");
                let q: Vec<usize> = v.iter().copied().filter(|i| all[*i].stem == last).collect();
                if !q.is_empty() {
                    v = q;
                }
            }
            v
        };
        loop {
            let mut changed = false;
            for n in 0..all.len() {
                let f = all[n];
                for c in &calls[n] {
                    if NEEDS.iter().any(|(name, _, _)| *name == c.name) {
                        continue;
                    }
                    // `let answer = |tag| { .. };` in this function is a closure, not the library's `answer`
                    if !c.method
                        && locs[n]
                            .get(&c.name)
                            .is_some_and(|i| i.trim_start().starts_with('|'))
                    {
                        continue;
                    }
                    for g in lookup(c, f) {
                        if g == n {
                            continue;
                        }
                        let add: Vec<(Target, String)> = facts[g].iter().cloned().collect();
                        for (t, r) in add {
                            // `@mask:j`: the rights that the caller names in argument `j`
                            if let Some(j) = r
                                .strip_prefix("@mask:")
                                .and_then(|j| j.parse::<usize>().ok())
                            {
                                let nt = match &t {
                                    Target::Param(SELF) if c.method => {
                                        resolve(&c.receiver, f, &locs[n], &own_consts, 0)
                                    }
                                    Target::Param(k) if *k != SELF => match c.args.get(*k) {
                                        Some(a) => resolve(a, f, &locs[n], &own_consts, 0),
                                        None => continue,
                                    },
                                    Target::Unresolved(_) => continue,
                                    other => other.clone(),
                                };
                                if let Some(a) = c.args.get(j) {
                                    for r2 in mask_rights(a, f, &locs[n], &right_names, 0) {
                                        if facts[n].insert((nt.clone(), r2)) {
                                            changed = true;
                                        }
                                    }
                                }
                                continue;
                            }
                            let nt = match t {
                                Target::Param(SELF) if c.method => {
                                    resolve(&c.receiver, f, &locs[n], &own_consts, 0)
                                }
                                Target::Param(SELF) => continue,
                                Target::Param(j) => match c.args.get(j) {
                                    Some(a) => resolve(a, f, &locs[n], &own_consts, 0),
                                    None => {
                                        Target::Unresolved(format!("argument {j} of `{}`", c.name))
                                    }
                                },
                                // what a callee cannot work out is reported where it is, once
                                Target::Unresolved(_) => continue,
                                other => other,
                            };
                            if facts[n].insert((nt, r)) {
                                changed = true;
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        // the program's own functions: whatever lands on a slot, a kind, or nothing it can read
        for (n, f) in all.iter().enumerate() {
            if !f.own {
                continue;
            }
            for (t, r) in &facts[n] {
                match t {
                    Target::Slot(s) => {
                        result
                            .by_slot
                            .entry(prog.image.clone())
                            .or_default()
                            .insert((*s, r.clone()));
                    }
                    Target::Kind(k) => {
                        result
                            .by_kind
                            .entry(prog.image.clone())
                            .or_default()
                            .insert((k.clone(), r.clone()));
                    }
                    Target::Field(name) => match field_values(&own_prepared, name, &own_consts) {
                        Some(vs) if !vs.is_empty() => {
                            for v in vs {
                                result
                                    .by_slot
                                    .entry(prog.image.clone())
                                    .or_default()
                                    .insert((v, r.clone()));
                            }
                        }
                        _ => {
                            result
                                .unresolved
                                .entry(prog.image.clone())
                                .or_default()
                                .insert((format!("{} ({})", f.name, r), format!("field `{name}`")));
                        }
                    },
                    Target::Unresolved(text) => {
                        result
                            .unresolved
                            .entry(prog.image.clone())
                            .or_default()
                            .insert((format!("{} ({})", f.name, r), text.clone()));
                    }
                    Target::Param(_) => {
                        // a parameter of a function nothing in the program calls with a slot it can read: counted below
                    }
                }
            }
        }
    }
    result
}

// ───────────────────────────── the judgement ─────────────────────────────

#[derive(Debug)]
pub struct Report {
    pub grants: usize,
    pub compared: usize,
    pub by_call: usize,
    pub kept: usize,
}

/// Every right of every grant has a call that needs it through that slot, or is in [`KEPT`]; and every [`KEPT`] is still needed.
pub fn judge(tree: &Tree, images: &[String]) -> Result<Report, Vec<String>> {
    judge_with(tree, images, KEPT)
}

pub fn judge_with(tree: &Tree, images: &[String], kept: &[Kept]) -> Result<Report, Vec<String>> {
    let grants = all_grants(tree, images)?;
    let u = uses(tree);
    let mut problems = Vec::new();
    let mut compared = 0;
    let mut by_call = 0;
    let mut used_kept = vec![0usize; kept.len()];
    let empty_s = BTreeSet::new();
    let empty_k = BTreeSet::new();
    for g in &grants {
        let slot_uses = u.by_slot.get(&g.image).unwrap_or(&empty_s);
        let kind_uses = u.by_kind.get(&g.image).unwrap_or(&empty_k);
        for r in &g.rights {
            compared += 1;
            let shown = match &g.slot {
                Slot::N(n) => slot_uses.contains(&(*n, r.clone())),
                Slot::Unknown(_) => false,
            } || kind_uses.contains(&(g.kind.clone(), r.clone()));
            if shown {
                by_call += 1;
                continue;
            }
            let k = kept.iter().position(|k| {
                (k.image == "*" || k.image == g.image)
                    && (k.right == "*" || k.right == r)
                    && match (&k.slot, &g.slot) {
                        (None, _) => true,
                        (Some(a), Slot::N(b)) => a == b,
                        _ => false,
                    }
            });
            match k {
                Some(i) => used_kept[i] += 1,
                None => {
                    let why = match &g.slot {
                        Slot::Unknown(t) => format!("the check cannot work out the slot `{t}`"),
                        _ if *r == "?" => "the check cannot read the rights".to_string(),
                        _ => {
                            let hints = u.unresolved.get(&g.image).map(|s| s.len()).unwrap_or(0);
                            if hints > 0 {
                                format!(
                                    "no call that needs it through that slot (the program also makes {hints} call(s) through a handle the check cannot work out)"
                                )
                            } else {
                                "no call that needs it through that slot".to_string()
                            }
                        }
                    };
                    problems.push(format!(
                        "{}: {} holds `{}` in slot {} ({} grant) and {why}",
                        g.site, g.image, r, g.slot, g.kind
                    ));
                }
            }
        }
    }
    for (k, n) in kept.iter().zip(&used_kept) {
        if *n == 0 {
            problems.push(format!(
                "KEPT names `{}` for {} (slot {:?}) -- {} -- and no grant needs the reason any more: the call is there, or the grant is gone",
                k.right, k.image, k.slot, k.reason
            ));
        }
    }
    if problems.is_empty() {
        Ok(Report {
            grants: grants.len(),
            compared,
            by_call,
            kept: used_kept.iter().sum(),
        })
    } else {
        Err(problems)
    }
}

/// RFC-0.57-012 D2 (E-202): what the count of receivers found.
#[derive(Debug)]
pub struct Receivers {
    /// Endpoint objects that at least one grant names.
    pub endpoints: usize,
    /// Of those, the ones with exactly one program that may receive.
    pub one_receiver: usize,
    /// Of those, the ones nobody may receive on: their numbers (a send to what nothing serves, or a capability a program holds to object 0).
    pub none: Vec<u32>,
}

/// **One receiver for each endpoint, with no exceptions.** For every `Endpoint` grant that carries `RECV`, the object it names is worked out
/// (a number, a constant, the value of `ep_obj` for that program, the object of a loop's tuple, the entries of `BROKERED_ENDPOINTS`) and the
/// programs that may receive there are counted. A second program fails the check, and the failure names both and the sites. An object it cannot
/// work out, or rights it cannot read, fails and names the grant: a count that skips what it cannot read is a count of what it can read.
///
/// A program that holds `RECV` through two slots on the same object is one receiver. What it does not see are capabilities that
/// `cap-broker` installs at run time (`sys_cap_install`): `BROKERED_ENDPOINTS` states those, and its entries are counted here as grants of the broker.
pub fn endpoint_receivers(tree: &Tree, images: &[String]) -> Result<Receivers, Vec<String>> {
    let grants = all_grants(tree, images)?;
    let mut why = Vec::new();
    // object -> (program, slot, site) for every grant of RECV
    let mut holders: BTreeMap<u32, Vec<(String, String, String)>> = BTreeMap::new();
    let mut named: BTreeSet<u32> = BTreeSet::new();
    for g in &grants {
        match &g.object {
            Object::NotAnEndpoint => {}
            Object::Unknown(t) => why.push(format!(
                "{}: {} slot {}: an endpoint whose object this check cannot work out (`{t}`)",
                g.site, g.image, g.slot
            )),
            Object::Brokered => {
                for (object, rights) in brokered_entries(tree, &mut why) {
                    named.insert(object);
                    if rights.iter().any(|r| r == "RECV") {
                        holders.entry(object).or_default().push((
                            g.image.clone(),
                            format!("{} (BROKERED_ENDPOINTS)", g.slot),
                            g.site.clone(),
                        ));
                    }
                }
            }
            Object::N(o) => {
                named.insert(*o);
                if g.rights.iter().any(|r| r == "?") {
                    why.push(format!(
                        "{}: {} slot {}: an endpoint grant whose rights this check cannot read: it cannot say whether it may receive on object {o}",
                        g.site, g.image, g.slot
                    ));
                } else if g.rights.iter().any(|r| r == "RECV") {
                    holders.entry(*o).or_default().push((
                        g.image.clone(),
                        g.slot.to_string(),
                        g.site.clone(),
                    ));
                }
            }
        }
    }
    let mut one = 0;
    for (object, hs) in &holders {
        let programs: BTreeSet<&String> = hs.iter().map(|(i, _, _)| i).collect();
        if programs.len() > 1 {
            why.push(format!(
                "endpoint object {object} has {} programs that may receive on it: {}",
                programs.len(),
                hs.iter()
                    .map(|(i, sl, site)| format!("{i} (slot {sl}, {site})"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        } else {
            one += 1;
        }
    }
    if !why.is_empty() {
        return Err(why);
    }
    let none: Vec<u32> = named
        .iter()
        .filter(|o| !holders.contains_key(o))
        .copied()
        .collect();
    Ok(Receivers {
        endpoints: named.len(),
        one_receiver: one,
        none,
    })
}

/// The entries of `BROKERED_ENDPOINTS`: the object and the rights each is delegated with.
fn brokered_entries(tree: &Tree, why: &mut Vec<String>) -> Vec<(u32, Vec<String>)> {
    let decl: Vec<String> = tree.declarations.iter().map(|(_, s)| prepare(s)).collect();
    let srcs: Vec<&str> = decl.iter().map(String::as_str).collect();
    let consts = constants(&srcs);
    let mut out = Vec::new();
    let Some(src) = decl
        .iter()
        .find(|d| d.contains("pub const BROKERED_ENDPOINTS"))
    else {
        why.push(
            "the declarations have no `BROKERED_ENDPOINTS`: the broker's grants cannot be counted"
                .to_string(),
        );
        return out;
    };
    let at = src.find("pub const BROKERED_ENDPOINTS").unwrap();
    let Some(eq) = src[at..].find("= &[").map(|p| p + at + 3) else {
        why.push("`BROKERED_ENDPOINTS` is not a `&[..]` list".to_string());
        return out;
    };
    let Some(close) = matching(src, eq) else {
        why.push("`BROKERED_ENDPOINTS` is not bracket-balanced".to_string());
        return out;
    };
    for entry in split_top(&src[eq + 1..close], ',') {
        if entry.trim().is_empty() {
            continue;
        }
        let object = field(&entry, "object").and_then(|o| eval(&o, &consts, 0));
        let rights = field(&entry, "rights").map(|r| {
            // `RIGHT_SEND_BIT | RIGHT_RECV_BIT`: names between `RIGHT_` and `_BIT`
            r.split('|')
                .filter_map(|t| {
                    t.trim()
                        .strip_prefix("RIGHT_")
                        .and_then(|x| x.strip_suffix("_BIT"))
                        .map(str::to_string)
                })
                .collect::<Vec<_>>()
        });
        match (object, rights) {
            (Some(o), Some(r)) if !r.is_empty() => out.push((o, r)),
            _ => why.push(format!(
                "`BROKERED_ENDPOINTS` has an entry that this check cannot read: `{}`",
                squash(&entry)
            )),
        }
    }
    out
}

/// For a person to read: every grant with the rights no call shows. (`CAPABILITY_USE_TABLE=1`.)
pub fn table(tree: &Tree, images: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    match all_grants(tree, images) {
        Err(w) => out.extend(w),
        Ok(grants) => {
            let u = uses(tree);
            let e1 = BTreeSet::new();
            let e2 = BTreeSet::new();
            for g in grants {
                let su = u.by_slot.get(&g.image).unwrap_or(&e1);
                let ku = u.by_kind.get(&g.image).unwrap_or(&e2);
                let missing: Vec<&String> = g
                    .rights
                    .iter()
                    .filter(|r| {
                        !(match &g.slot {
                            Slot::N(n) => su.contains(&(*n, (*r).clone())),
                            _ => false,
                        } || ku.contains(&(g.kind.clone(), (*r).clone())))
                    })
                    .collect();
                if !missing.is_empty() {
                    out.push(format!(
                        "{:<24} slot {:<6} {:<14} no call for: {}",
                        g.image,
                        g.slot.to_string(),
                        g.kind,
                        missing
                            .iter()
                            .map(|s| s.as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    ));
                }
            }
            if let Ok(only) = std::env::var("CAPABILITY_USE_IMAGE") {
                for (img, set) in &u.by_slot {
                    if *img == only {
                        for (s, r) in set {
                            out.push(format!("{img:<24} USES slot {s} {r}"));
                        }
                    }
                }
            }
            for (img, set) in &u.unresolved {
                for (a, b) in set {
                    out.push(format!("{img:<24} UNRESOLVED {a}: `{b}`"));
                }
            }
        }
    }
    out
}

/// Every `ImageId` declared in `fjell-abi`'s `service.rs`.
pub fn image_ids(tree: &Tree) -> Vec<String> {
    let mut out = Vec::new();
    for (p, s) in &tree.declarations {
        if p.ends_with("fjell-abi/src/service.rs") {
            for line in s.lines() {
                if let Some(rest) = line.trim().strip_prefix("pub const ") {
                    if let Some((name, ty)) = rest.split_once(':') {
                        if ty.trim_start().starts_with("ImageId") {
                            out.push(name.trim().to_string());
                        }
                    }
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real_tree() -> Tree {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        read_tree(&root).expect("the tree can be read")
    }

    fn judge_real(t: &Tree) -> Result<Report, Vec<String>> {
        judge(t, &image_ids(t))
    }

    // ── the real tree, and the tree with one over-grant put back (RFC-0.57-012 acceptance criterion 4) ──

    #[test]
    fn the_real_tree_passes_and_compares_a_hundred_rights_or_more() {
        let t = real_tree();
        let r = judge_real(&t).unwrap_or_else(|why| panic!("the real tree fails: {why:#?}"));
        assert!(
            r.compared >= 100,
            "it compared {} rights; a check that reads nothing also passes",
            r.compared
        );
        assert!(
            r.by_call > 50,
            "only {} rights were shown by a call",
            r.by_call
        );
    }

    fn expect_failure_naming(t: &Tree, image: &str, slot: &str, right: &str) {
        let why = judge_real(t).expect_err("the over-grant must fail");
        assert!(
            why.iter()
                .any(|w| w.contains(&format!("{image} holds `{right}` in slot {slot}"))),
            "it failed, but not naming {image}, slot {slot}, {right}: {why:#?}"
        );
    }

    #[test]
    fn devmgr_given_a_region_back_fails_naming_the_program_the_slot_and_the_right() {
        let mut t = real_tree();
        let old = "                fjell_abi::service::ImageId::STORAGED => {\n                    // storaged maps region 3";
        assert!(
            t.spawn.contains(old),
            "the arm this test puts a program next to has moved"
        );
        t.spawn = t.spawn.replace(
            old,
            "                fjell_abi::service::ImageId::DEVMGR => {\n                    static ALL: &[usize] = &[0, 1, 2, 3, 4];\n                    Some(ALL)\n                }\n                fjell_abi::service::ImageId::STORAGED => {\n                    // storaged maps region 3",
        );
        expect_failure_naming(&t, "DEVMGR", "31", "MMIO_MAP");
    }

    #[test]
    fn init_given_an_unused_region_back_fails_but_its_virtio_region_does_not() {
        let t = real_tree();
        assert!(
            judge_real(&t).is_ok(),
            "the region of the virtio devices, whose call is in a library, must not fail"
        );
        let mut m = real_tree();
        // `init` gets region 0 as well as region 3: one more grant of the same shape, in the slot of region 0
        let at = m
            .main
            .find("cs.grant(\n                    31 + MMIO_REGION_VIRTIO as usize,")
            .expect("init's region grant has moved");
        let extra = "cs.grant(\n                    31,\n                    Capability {\n                        kind: CapKind::MmioRegion,\n                        object_id: 0,\n                        rights: CapRights::MMIO_MAP,\n                        badge: 0,\n                        scope: ObjectScope::Any,\n                        state: CapState::Active,\n                        lease: None,\n                    },\n                );\n                ";
        m.main.insert_str(at, extra);
        expect_failure_naming(&m, "INIT", "31", "MMIO_MAP");
    }

    #[test]
    fn storaged_given_dma_revoke_fails() {
        let mut t = real_tree();
        let old = "                        rights: CapRights::DMA_ALLOC,\n";
        assert_eq!(
            t.spawn.matches(old).count(),
            1,
            "the one DMA_ALLOC-only grant has moved"
        );
        t.spawn = t.spawn.replace(
            old,
            "                        rights: CapRights::DMA_ALLOC | CapRights::DMA_REVOKE,\n",
        );
        expect_failure_naming(&t, "STORAGED", "2", "DMA_REVOKE");
    }

    #[test]
    fn measuredd_given_send_on_its_own_endpoint_fails() {
        let mut t = real_tree();
        let old = "                _ => CapRights::RECV,\n            };";
        assert!(
            t.spawn.contains(old),
            "the default of `ep_rights` has moved"
        );
        t.spawn = t.spawn.replace(
            old,
            "                _ => CapRights::RECV | CapRights::SEND,\n            };",
        );
        expect_failure_naming(&t, "MEASUREDD", "0", "SEND");
    }

    #[test]
    fn a_reason_that_is_no_longer_needed_fails() {
        let t = real_tree();
        // the same tree, with a reason for a right that every call already shows: `init` sends through slot 20
        let kept = [Kept {
            image: "INIT",
            slot: Some(28),
            right: "TASK_CREATE",
            reason: "a reason that the call makes unnecessary",
        }];
        let why = judge_with(&t, &image_ids(&t), &kept).expect_err("a stale reason must fail");
        assert!(
            why.iter()
                .any(|w| w.contains("no grant needs the reason any more")),
            "{why:#?}"
        );
    }

    // ── RFC-0.57-012 D2 (E-202): one receiver for each endpoint ──

    /// Replace the first `old` after `anchor` in `spawn.rs` with `new`: one more right on one grant, in the tree as it is.
    fn grant_changed(t: &mut Tree, anchor: &str, old: &str, new: &str) {
        let a = t
            .spawn
            .find(anchor)
            .unwrap_or_else(|| panic!("the anchor `{anchor}` has moved"));
        let o = t.spawn[a..]
            .find(old)
            .unwrap_or_else(|| panic!("`{old}` is not after `{anchor}`"))
            + a;
        t.spawn.replace_range(o..o + old.len(), new);
    }

    fn receivers_real(t: &Tree) -> Result<Receivers, Vec<String>> {
        endpoint_receivers(t, &image_ids(t))
    }

    fn expect_two_receivers(t: &Tree, object: u32, programs: [&str; 2]) {
        let why = receivers_real(t).expect_err("a second receiver must fail");
        let line = why
            .iter()
            .find(|w| {
                w.contains(&format!(
                    "endpoint object {object} has 2 programs that may receive on it"
                ))
            })
            .unwrap_or_else(|| panic!("it failed, but not on object {object}: {why:#?}"));
        for p in programs {
            assert!(
                line.contains(p),
                "the failure for object {object} does not name {p}: {line}"
            );
        }
    }

    #[test]
    fn the_real_tree_has_one_receiver_for_each_endpoint_it_counts() {
        let r = receivers_real(&real_tree()).unwrap_or_else(|why| panic!("{why:#?}"));
        assert!(
            r.endpoints >= 20,
            "it counted {} endpoints; a count that reads nothing also passes",
            r.endpoints
        );
        assert!(
            r.one_receiver >= 18,
            "only {} have a receiver",
            r.one_receiver
        );
        assert_eq!(r.one_receiver + r.none.len(), r.endpoints);
    }

    #[test]
    fn driver_uart_given_recv_on_the_serial_input_endpoint_fails_naming_it_and_init() {
        let mut t = real_tree();
        grant_changed(
            &mut t,
            "image_id == fjell_abi::service::ImageId::DRIVER_UART {",
            "rights: CapRights::SEND,",
            "rights: CapRights::SEND | CapRights::RECV,",
        );
        expect_two_receivers(&t, 9, ["DRIVER_UART", "INIT"]);
    }

    #[test]
    fn sample_service_given_recv_on_neg_tests_endpoint_fails() {
        let mut t = real_tree();
        grant_changed(
            &mut t,
            "object_id: fjell_abi::service::NEG_TEST_OWN_EP_OBJECT,\n                        rights: CapRights::SEND | CapRights::CALL | CapRights::COPY",
            "CapRights::SEND | CapRights::CALL | CapRights::COPY",
            "CapRights::SEND | CapRights::CALL | CapRights::COPY | CapRights::RECV",
        );
        expect_two_receivers(&t, 23, ["SAMPLE_SERVICE", "NEG_TEST"]);
    }

    #[test]
    fn neg_test_given_recv_on_sample_services_endpoint_fails() {
        let mut t = real_tree();
        grant_changed(
            &mut t,
            "// Slot 7: endpoint cap to sample-service",
            "rights: CapRights::SEND | CapRights::CALL,",
            "rights: CapRights::SEND | CapRights::RECV | CapRights::CALL,",
        );
        expect_two_receivers(&t, 6, ["NEG_TEST", "SAMPLE_SERVICE"]);
    }

    #[test]
    fn upgraded_given_recv_on_the_update_channel_fails() {
        let mut t = real_tree();
        grant_changed(
            &mut t,
            "image_id == fjell_abi::service::ImageId::UPGRADED {",
            "rights: CapRights::CALL,",
            "rights: CapRights::CALL | CapRights::RECV,",
        );
        expect_two_receivers(&t, 17, ["UPGRADED", "SECURE_TRANSPORTD"]);
    }

    #[test]
    fn fleetd_given_recv_on_diagnosticsds_endpoint_fails() {
        let mut t = real_tree();
        grant_changed(
            &mut t,
            "image_id == fjell_abi::service::ImageId::FLEETD {",
            "rights: CapRights::CALL,",
            "rights: CapRights::CALL | CapRights::RECV,",
        );
        expect_two_receivers(&t, 19, ["FLEETD", "DIAGNOSTICSD"]);
    }

    #[test]
    fn a_receive_through_the_brokers_table_counts() {
        let mut t = real_tree();
        let old = "rights: RIGHT_SEND_BIT,";
        let at = t
            .declarations
            .iter()
            .position(|(_, s)| s.contains(old))
            .expect("the brokered entry has moved");
        t.declarations[at].1 = t.declarations[at]
            .1
            .replace(old, "rights: RIGHT_SEND_BIT | RIGHT_RECV_BIT,");
        expect_two_receivers(&t, 23, ["CAP_BROKER", "NEG_TEST"]);
    }

    #[test]
    fn an_endpoint_it_cannot_work_out_fails_and_does_not_count_as_one_receiver() {
        let mut t = real_tree();
        grant_changed(
            &mut t,
            "image_id == fjell_abi::service::ImageId::FLEETD {",
            "object_id: fjell_abi::service::DIAGNOSTICSD_TOOLS_EP_OBJECT,",
            "object_id: some_table[0],",
        );
        let why = receivers_real(&t).expect_err("an object it cannot read must fail");
        assert!(
            why.iter()
                .any(|w| w.contains("FLEETD slot 1") && w.contains("cannot work out")),
            "{why:#?}"
        );
    }

    // ── what it reads, on small fixtures ──

    fn tree_of(program: &str) -> Tree {
        Tree {
            spawn: "let ep_obj: Option<u32> = match image_id {\n fjell_abi::service::ImageId::ALPHA => Some(1),\n _ => None,\n};\nlet ep_rights: CapRights = match image_id {\n _ => CapRights::RECV | CapRights::SEND,\n};\nif let Some(ep_obj) = ep_obj {\n cs.grant(\n 0,\n Capability {\n kind: CapKind::Endpoint,\n object_id: ep_obj,\n rights: ep_rights,\n badge: 0,\n },\n );\n}\n".to_string(),
            main: String::new(),
            declarations: vec![("crates/fjell-abi/src/service.rs".into(), "pub const ALPHA: ImageId = ImageId(1);\npub const EP: u32 = 0;\n".into())],
            programs: vec![Program { image: "ALPHA".into(), files: vec![("crates/services/fjell-alpha/src/main.rs".into(), program.into())] }],
            libraries: vec![],
        }
    }

    fn judge_fixture(t: &Tree) -> Result<Report, Vec<String>> {
        judge_with(t, &["ALPHA".to_string()], &[])
    }

    #[test]
    fn a_right_with_a_call_through_its_slot_is_shown_and_one_without_is_named() {
        let both = tree_of(
            "const EP_SLOT: u32 = 0;\nfn main() { let _ = sys_ipc_recv(EP_SLOT); let _ = sys_ipc_send(EP_SLOT, 1); }\n",
        );
        assert_eq!(judge_fixture(&both).unwrap().by_call, 2);
        let one =
            tree_of("const EP_SLOT: u32 = 0;\nfn main() { let _ = sys_ipc_recv(EP_SLOT); }\n");
        let why = judge_fixture(&one).unwrap_err();
        assert_eq!(why.len(), 1, "{why:?}");
        assert!(why[0].contains("ALPHA holds `SEND` in slot 0"), "{why:?}");
    }

    #[test]
    fn a_call_through_another_slot_does_not_show_the_right() {
        let t = tree_of("fn main() { let _ = sys_ipc_recv(0); let _ = sys_ipc_send(5, 1); }\n");
        let why = judge_fixture(&t).unwrap_err();
        assert!(
            why.iter().any(|w| w.contains("`SEND` in slot 0")),
            "a send through slot 5 shows nothing about slot 0: {why:?}"
        );
    }

    #[test]
    fn a_parameter_is_followed_to_the_call_that_gives_it_a_slot() {
        let t = tree_of(
            "fn go(h: u32) { let _ = sys_ipc_send(h, 1); }\nfn main() { let _ = sys_ipc_recv(0); go(0); }\n",
        );
        assert_eq!(judge_fixture(&t).unwrap().by_call, 2);
        let wrong = tree_of(
            "fn go(h: u32) { let _ = sys_ipc_send(h, 1); }\nfn main() { let _ = sys_ipc_recv(0); go(7); }\n",
        );
        assert!(
            judge_fixture(&wrong).is_err(),
            "`go` is called with slot 7, not slot 0"
        );
    }

    #[test]
    fn a_handle_made_by_a_copy_is_the_slot_it_was_copied_from() {
        let t = tree_of(
            "fn main() { let _ = sys_ipc_recv(0); let c = sys_cap_copy(CapHandle(0), 9).unwrap(); let _ = sys_ipc_send(c.0, 1); }\n",
        );
        let r = judge_fixture(&t);
        // SEND is shown through the copy; COPY is not granted in this fixture, so only the two rights are compared
        assert_eq!(r.unwrap().by_call, 2);
    }

    #[test]
    fn a_call_in_a_test_module_shows_nothing() {
        let t = tree_of(
            "fn main() { let _ = sys_ipc_recv(0); }\n#[cfg(test)]\nmod tests {\n fn t() { let _ = sys_ipc_send(0, 1); }\n}\n",
        );
        assert!(
            judge_fixture(&t).is_err(),
            "a host test is not what the program does"
        );
    }

    #[test]
    fn a_closure_named_like_a_library_function_is_not_that_function() {
        let mut t = tree_of(
            "fn main() { let _ = sys_ipc_recv(0); let answer = |tag: u16| { let _ = tag; }; answer(1); }\n",
        );
        t.libraries.push((
            "crates/lib/src/lib.rs".into(),
            "pub fn answer(who: &str, ep: u32) { let _ = sys_ipc_send(ep, 1); }\n".into(),
        ));
        assert!(
            judge_fixture(&t).is_err(),
            "the closure must not borrow the library's `SEND`"
        );
    }

    #[test]
    fn a_constant_or_a_number_is_a_slot_and_an_unknown_is_not() {
        let c = constants(&[
            "const A: u32 = 3;\nconst B: u32 = A;\nconst C: CapHandle = CapHandle(7);\n",
        ]);
        assert_eq!(eval("B", &c, 0), Some(3));
        assert_eq!(eval("CapHandle(A)", &c, 0), Some(3));
        assert_eq!(eval("fjell_cap::CapHandle::new(9, 0)", &c, 0), Some(9));
        assert_eq!(eval("C", &c, 0), Some(7));
        assert_eq!(eval("0x1F", &c, 0), Some(31));
        assert_eq!(eval("A + 2", &c, 0), Some(5));
        assert_eq!(eval("something.else", &c, 0), None);
    }
}
