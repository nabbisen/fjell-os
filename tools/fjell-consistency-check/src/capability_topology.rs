//! `capability-topology` — a service's own CSpace declaration and the
//! kernel's install must agree (RFC-0.35-001 R3/R4, E-072).
//!
//! **The universe is discovered, not enumerated -- anywhere under `crates/`.**
//! Every `.rs` file beneath `crates/`, at any depth, is scanned for
//! `const NAME: CapHandle = CapHandle(<slot>)` declarations -- the shape
//! every one of E-072's eleven instances takes. Each hit is attributed to the
//! crate that contains it (the nearest ancestor directory holding a
//! `Cargo.toml`) and from there to the `ImageId` it spawns as, read from
//! `fjell-abi`'s own list of images. A hand-maintained list of "the eleven" --
//! or of directories to search, which `SERVICES_DIR = "crates/services"` was --
//! would be a **third** independent declaration of the topology, alongside the
//! service's own source and `spawn.rs`'s installs, and a declaration written
//! anywhere it does not name would simply not appear in it. Two caught in
//! review: a planted `CAP_ARCH_PROBE_12TH` passed silently against the
//! enumerated list this module used first, and nine of the nineteen
//! declarations in the tree (`crates/drivers/`) were never scanned because the
//! search was one hard-coded directory (RFC-0.43-002, E-117).
//! A declaration in a crate that is **not** a spawnable image (no `ImageId` to
//! attribute it to) is a failure, not a skip: a slot this check cannot judge is
//! one it cannot vouch for.
//! `WAIVERS` below is what its name says -- slots this line does not
//! install, each with a reason -- not the set this check looks for.
//!
//! **One service is excluded from discovery, not waived**, because this module
//! cannot evaluate it at all, not because its outcome is deferred:
//! - **`fjell-init`**, entirely -- `init` is spawned directly in
//!   `crates/fjell-kernel/src/main.rs`, never through `spawn.rs`'s
//!   per-image blocks this module reads (confirmed, RFC-0.35-001 R1's own
//!   control: `init`'s CSpace install is a different site). Its declared
//!   `UART_RX_EP` (slot 8) **is** installed -- that file's own
//!   `cs.grant(8, …)` inside `init`'s special-cased spawn path -- this
//!   module simply has no way to check it, and says so here rather than
//!   mis-reporting it as waived-but-uninstalled or silently passing it.
//!
//! **Slot 0 is judged, not excluded** (RFC-0.43-002 R2). It used to be skipped
//! for every service on the grounds that `spawn.rs`'s `_ => 0` fallback
//! installed it unconditionally for every image -- true until RFC-0.41-002 R3
//! deleted that fallback. Now `spawn.rs`'s `ep_obj` table maps an image to an
//! endpoint object or to `None`, and **an image has slot 0 installed if and only
//! if its arm grants `Some(..)`**; an image with no arm gets nothing there, so a
//! declared slot 0 can be wrong. This module reads those arms
//! (`object_zero::ep_obj_installs`) and fails closed on a shape it cannot
//! attribute.
//!
//! **MMIO capabilities install at `<base> + region_idx`**, from a second table
//! (`mmio_regions_for_service`), in a loop -- not in any `if image_id == …` block.
//! They are read the same way (`object_zero::mmio_slots_by_image`, base read from
//! the install itself), so `fjell-driver-uart`'s correct `CapHandle(32)` (region 1)
//! is shown installed rather than waived.
//!
//! **What this checks, for each discovered slot:**
//! 1. *Installed* — one of: `spawn.rs` contains an `install_raw(<slot>, …)`
//!    (or `grant(<slot>, …)`) call inside the brace-matched body of an `if image_id == … ImageId::<X>`
//!    condition naming this slot's image (handling a `||`-joined condition, as
//!    `PROXY_BRAILLE`/`SVC_PRESENTATION_FAULT` already share one); or the slot is
//!    0 and the image's `ep_obj` arm grants an object; or the slot is
//!    `<base> + r` for a region `r` in the image's `mmio_regions_for_service` arm.
//! 2. *Or waived* — `WAIVERS` names this exact (image, slot) with a reason.
//!    Whether to serve a waived slot is **RFC-0.35-002's decision** —
//!    installing authority a component does not yet exercise is the
//!    least-privilege violation this project exists to refuse.
//!
//! The gate PASSes when every discovered slot is either installed or
//! explicitly waived; it FAILs on a slot that is neither — a new,
//! unclassified declared-and-uninstalled slot included, the moment it is
//! declared, with no list to update first.
//!
//! **What discovery does not see, stated so a reader does not assume
//! otherwise** (architect probes, 2026-10-14, each run against this module
//! and each passing silently before the first was fixed):
//! - ~~a slot declared outside `main.rs`~~ — **fixed**: every `.rs` anywhere
//!   under `crates/` (service or driver), recursively, is now scanned. The probe that found
//!   this planted `CapHandle(9)` in `secure-transportd`'s `channel.rs`.
//! - **a slot whose number is a named constant** rather than a decimal
//!   literal — `CapHandle(SOME_SLOT)` is not matched, because resolving it
//!   would mean evaluating constants, and a text-scanning checker that
//!   pretended to do that would be the worse defect. Every one of E-072's
//!   eleven instances is a literal, and so is every slot in the tree today;
//!   if that changes, this check must grow a way to say so rather than
//!   quietly missing it.
//! - **a binding that is not a `const` with a SCREAMING_CASE name** — a
//!   `let` or a lowercase constant is not matched, for the same reason and
//!   with the same obligation.
//!
//! These are limits of a text scanner, not deferred decisions. They are
//! here because the sentence *"the universe is discovered"* is true of the
//! shape every declaration in this tree takes and **not** of every shape
//! Rust permits, and the difference is exactly the kind of gap this line
//! exists to close.

use crate::read_file;
use std::process::ExitCode;

const NAME: &str = "capability-topology";
const SPAWN_PATH: &str = "crates/fjell-kernel/src/task/spawn.rs";
/// The root of the scan: every crate in the workspace (RFC-0.43-002 R1). Not a services
/// directory and not a list of directories.
const CRATES_DIR: &str = "crates";
const ABI_SERVICE_PATH: &str = "crates/fjell-abi/src/service.rs";

/// Spawned outside `spawn.rs`'s per-image blocks entirely (see the module
/// doc) — excluded from discovery, not waived: this module cannot evaluate
/// its installs at all, true or false.
const EXCLUDED_SERVICE_DIRS: &[&str] = &["fjell-init"];

struct Waiver {
    image: &'static str,
    slot: u32,
    purpose: &'static str,
    reason: &'static str,
}

/// E-072's remaining survivors, named with the reason this line does not
/// install them. Updated in the same commit as whichever line changes a
/// service's disposition. RFC-0.35-002 retired five by deleting the
/// declaration outright: `SECURE_TRANSPORTD` slots 3 and 4, and
/// `DIAGNOSTICSD` slot 3, closed E-068/E-069 (the protocols they addressed
/// were retracted, not merely left unserved); `ATTESTD` slot 5 and `NETD`
/// slot 1 closed E-074 the same way (built, never wired to a caller —
/// deleted rather than waived further). None of those five is discovered
/// any more, so none would be matched here even if left in — removed
/// anyway, so this list does not claim a slot exists that does not.
/// RFC-0.37-001 retired a sixth **differently**: `DIAGNOSTICSD` slot 1
/// (`tools`) still exists and is still discovered — `fleetd` is now its
/// first real caller, so the slot is **installed**, not waived, and simply
/// no longer needs an entry here. **A waiver names where the slot's
/// disposition lives, and that name has to keep meaning something.**
/// RFC-0.39-002 satisfied a seventh: `DIAGNOSTICSD` slot 4 (`measuredd`) is now an
/// installed `CALL` capability, so its waiver is **gone** -- not reworded. A
/// waiver that has been satisfied is not a waiver with new text.
/// Re-check these whenever a line named here closes.
const WAIVERS: &[Waiver] = &[
    Waiver {
        image: "DIAGNOSTICSD",
        slot: 2,
        purpose: "secure-transportd",
        reason: "E-069 closed: transportd serves one endpoint and never this \
                 one; `push_bundle` fails closed on the absence and the caller \
                 replies PUSH_FAULT, so nothing reads a false value",
    },
    // RFC-0.43-002 R4. Slot 0 is where a capability delivered **at runtime by
    // cap-broker** arrives; there is no spawn-time install to find, so "declared and
    // not installed by spawn.rs" is the expected state, not a mismatch. `SECURE_TRANSPORTD`
    // has no `ep_obj` arm, which is correct: it receives nothing at spawn.
    // **cap-broker's `SxtSession = 9` is a `ResourceClass` discriminant, not a slot** -- a
    // reader who sees `9` beside this waiver must not take it for a slot mismatch.
    Waiver {
        image: "SECURE_TRANSPORTD",
        slot: 0,
        purpose: "cap-broker",
        reason: "slot 0 is where a capability delivered at runtime by cap-broker \
                 is meant to arrive (`CAP_SESSION`); there is no spawn-time install \
                 to find. The mechanism is live since RFC-0.45-002 (`sys_cap_install` \
                 is dispatched), but this delivery still cannot happen: it is `Endpoint`-only, \
                 and no object exists for the `SxtSession` class to name (sessions are \
                 `netd`'s, which exits before its loop) -- so its policy rule confers \
                 `object: None` and is refused. The constant is `#[allow(dead_code)]` and \
                 read nowhere. cap-broker's `SxtSession = 9` is a ResourceClass \
                 discriminant, not a slot",
    },
];

#[derive(Debug)]
struct DiscoveredSlot {
    /// The declaring crate's directory name (`fjell-driver-virtio-net`).
    service_dir: String,
    const_name: String,
    image: String,
    slot: u32,
    /// Where it was declared, for the report.
    file: String,
}

/// What discovery found: the slots it could attribute to an image, and the declarations
/// it could not (a crate that is not a spawnable image). The second list is a failure.
#[derive(Debug, Default)]
struct Discovery {
    slots: Vec<DiscoveredSlot>,
    unattributed: Vec<String>,
}

/// `crates/services/<dir>` → the `ImageId::<X>` this service spawns as —
/// the same derivation `spawn.rs`'s own per-image conditions and every
/// `ImageId` variant already use (`fjell-svc-presentation-fault` →
/// `SVC_PRESENTATION_FAULT`, `fjell-secure-transportd` →
/// `SECURE_TRANSPORTD`): strip the crate's `fjell-` prefix, uppercase,
/// hyphens to underscores.
fn image_name_for(service_dir: &str) -> String {
    service_dir
        .strip_prefix("fjell-")
        .unwrap_or(service_dir)
        .to_uppercase()
        .replace('-', "_")
}

/// Scan `src` for every `const NAME: CapHandle = CapHandle(<slot>)`
/// declaration (optionally `fjell_cap`-qualified on either or both sides) —
/// the shape a service uses to name a peer's endpoint slot in its own
/// CSpace. A call-site conversion like `CapHandle(SLOT_OWN_EP)` or
/// `CapHandle::new(n, 0)` does not match: this is a **declaration** of a
/// slot number as this service's own name for it, not a syscall argument.
fn find_cap_handle_consts(src: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut rest = src;
    while let Some(const_rel) = rest.find("const ") {
        let after_const = &rest[const_rel + "const ".len()..];
        let Some(colon_rel) = after_const.find(':') else {
            break;
        };
        let name = after_const[..colon_rel].trim();
        let after_name = &after_const[colon_rel + 1..];
        let Some(eq_rel) = after_name.find('=') else {
            rest = after_name;
            continue;
        };
        let ty = after_name[..eq_rel].trim();
        let ty = ty.strip_prefix("fjell_cap::").unwrap_or(ty);
        let after_eq = after_name[eq_rel + 1..].trim_start();
        let after_eq = after_eq.strip_prefix("fjell_cap::").unwrap_or(after_eq);
        if ty == "CapHandle"
            && !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit())
        {
            if let Some(num_src) = after_eq.strip_prefix("CapHandle(") {
                if let Some(close_rel) = num_src.find(')') {
                    let digits = num_src[..close_rel].trim();
                    if let Ok(slot) = digits.parse::<u32>() {
                        out.push((name.to_string(), slot));
                    }
                }
            }
        }
        rest = after_name;
    }
    out
}

/// Every `ImageId` name declared in `fjell-abi`'s `service.rs`
/// (`pub const NAME: ImageId = ImageId(..)`) -- the authoritative list of what can be spawned.
fn image_ids(abi_service: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in abi_service.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("pub const ") {
            if let Some((name, ty)) = rest.split_once(':') {
                if ty.trim_start().starts_with("ImageId") {
                    out.push(name.trim().to_string());
                }
            }
        }
    }
    out
}

/// Walk `dir` recursively and collect every `.rs` file, each with the directory name of the
/// crate that contains it (the nearest ancestor holding a `Cargo.toml`), in sorted order.
/// `crate_name` is the enclosing crate on entry. Read failures report through
/// `read_dir_named`, the module's one traversal helper, and abort discovery.
fn rs_files_with_crate(
    dir: &str,
    crate_name: Option<&str>,
    out: &mut Vec<(String, Option<String>)>,
) -> bool {
    let Some(entries) = crate::read_dir_named(NAME, dir) else {
        return false;
    };
    let mut files: Vec<String> = Vec::new();
    let mut subdirs: Vec<String> = Vec::new();
    let mut has_manifest = false;
    for entry in entries {
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            subdirs.push(name);
        } else if name == "Cargo.toml" {
            has_manifest = true;
        } else if name.ends_with(".rs") {
            files.push(name);
        }
    }
    let here_crate: Option<String> = if has_manifest {
        std::path::Path::new(dir)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
    } else {
        crate_name.map(str::to_string)
    };
    files.sort();
    subdirs.sort();
    for f in files {
        out.push((format!("{dir}/{f}"), here_crate.clone()));
    }
    for d in subdirs {
        if !rs_files_with_crate(&format!("{dir}/{d}"), here_crate.as_deref(), out) {
            return false;
        }
    }
    true
}

/// Discover every `CapHandle` slot declaration under `crates_dir`. `images` is the list of
/// spawnable `ImageId` names. `crates_dir` is a parameter (not the `CRATES_DIR` constant)
/// solely so this crate's own tests can point it at an absolute path.
fn discover_slots(crates_dir: &str, images: &[String]) -> Option<Discovery> {
    let mut files = Vec::new();
    if !rs_files_with_crate(crates_dir, None, &mut files) {
        return None;
    }
    let mut out = Discovery::default();
    for (path, krate) in files {
        let src = read_file(NAME, &path)?;
        for (const_name, slot) in find_cap_handle_consts(&src) {
            let Some(krate) = krate.as_deref() else {
                out.unattributed.push(format!(
                    "`{const_name}` = CapHandle({slot}) in {path}, which is under no crate"
                ));
                continue;
            };
            if EXCLUDED_SERVICE_DIRS.contains(&krate) {
                continue;
            }
            let image = image_name_for(krate);
            if !images.contains(&image) {
                out.unattributed.push(format!(
                    "`{const_name}` = CapHandle({slot}) in {path}: crate `{krate}` is not a \
                     spawnable image (no `ImageId::{image}`), so no install can be matched to it"
                ));
                continue;
            }
            out.slots.push(DiscoveredSlot {
                service_dir: krate.to_string(),
                const_name,
                image,
                slot,
                file: path.clone(),
            });
        }
    }
    Some(out)
}

/// Extract the brace-matched body starting at the first `{` at or after
/// `from`. Mirrors `fjell-tools`' `callsite_audit::extract_braced_body` —
/// duplicated rather than shared, because the two tools do not depend on
/// each other and this is fifteen lines.
fn extract_braced_body(src: &str, from: usize) -> Option<&str> {
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    let mut body_start = None;
    let mut i = from;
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
                    return Some(&src[body_start?..i]);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Does `spawn_src` install a capability at `slot` inside a block whose `if`
/// condition names `ImageId::<image>` (alone or `||`-joined with others)?
///
/// Requires the full `image_id == fjell_abi::service::ImageId::<X>`
/// comparison, not a bare `ImageId::<X>` — `ATTESTD` et al. also appear as
/// `ep_obj`/`stack_pages` **match arms**, which are not conditions and have
/// no enclosing `if`-block brace to find; matching the bare name walked
/// into an unrelated block and false-positived on an unrelated
/// `install_raw` (caught by this check's own test before being trusted).
fn image_block_installs_slot(spawn_src: &str, image: &str, slot: u32) -> bool {
    let needle = format!("image_id == fjell_abi::service::ImageId::{image}");
    let mut search_from = 0;
    while let Some(rel) = spawn_src[search_from..].find(&needle) {
        let match_end = search_from + rel + needle.len();
        // Nothing but more `|| image_id == …` conditions can sit between a
        // real match here and the block's own opening brace — no condition
        // in this file contains a `{` — so the next `{` after the match is
        // the body to open, regardless of which `||`-joined arm matched.
        if let Some(open_rel) = spawn_src[match_end..].find('{') {
            let open_idx = match_end + open_rel;
            if let Some(body) = extract_braced_body(spawn_src, open_idx) {
                // A boot grant is `cs.grant(` since RFC-0.49-001 (`let _ = cs.install_raw(` before it); both are the call.
                for pattern in ["install_raw(\n", "grant(\n"] {
                    let mut p = 0;
                    while let Some(call_rel) = body[p..].find(pattern) {
                        let after = p + call_rel + pattern.len();
                        let rest = body[after..].trim_start();
                        if let Some(num_end) = rest.find(|c: char| !c.is_ascii_digit()) {
                            if let Ok(n) = rest[..num_end].parse::<u32>() {
                                if n == slot && rest[num_end..].trim_start().starts_with(',') {
                                    return true;
                                }
                            }
                        }
                        p = after;
                    }
                }
            }
        }
        search_from = match_end;
    }
    false
}

/// How one discovered slot is accounted for.
#[derive(Debug, PartialEq, Eq)]
enum Disposition {
    Installed(&'static str),
    Waived,
    WaivedButInstalled,
    Defect,
}

/// The judgement of every discovered slot, with the lines to print. Pure over its inputs.
#[derive(Debug, Default)]
struct Verdict {
    installed: usize,
    waived: usize,
    /// One line per slot: what was found, so the population is visible and not just counted.
    population: Vec<String>,
    /// Lines for `eprintln!` -- the declarations that are neither installed nor waived.
    failures: Vec<String>,
    notes: Vec<String>,
}

/// Judge `slots` against `spawn.rs` (and `fjell-abi`'s object constants). `Err` if a table
/// this needs cannot be read -- never a silent pass.
fn judge_slots(
    slots: &[DiscoveredSlot],
    spawn_src: &str,
    abi_service: &str,
) -> Result<Verdict, String> {
    let ep_images = crate::object_zero::ep_obj_installs(spawn_src, abi_service)?;
    let mmio = crate::object_zero::mmio_slots_by_image(spawn_src)?;
    let mut v = Verdict::default();
    for decl in slots {
        let waiver = WAIVERS
            .iter()
            .find(|w| w.image == decl.image && w.slot == decl.slot);
        let how: Option<&'static str> =
            if image_block_installs_slot(spawn_src, &decl.image, decl.slot) {
                Some("`if image_id ==` block")
            } else if decl.slot == 0 && ep_images.iter().any(|i| *i == decl.image) {
                Some("`ep_obj` arm")
            } else if mmio
                .iter()
                .any(|(i, slots)| *i == decl.image && slots.contains(&decl.slot))
            {
                Some("MMIO `<base> + region_idx`")
            } else {
                None
            };
        let disp = match (waiver, how) {
            (None, Some(h)) => Disposition::Installed(h),
            (None, None) => Disposition::Defect,
            (Some(_), Some(_)) => Disposition::WaivedButInstalled,
            (Some(_), None) => Disposition::Waived,
        };
        let line = format!(
            "{} slot {} `{}` ({}): {}",
            decl.image,
            decl.slot,
            decl.const_name,
            decl.file,
            match &disp {
                Disposition::Installed(h) => format!("installed ({h})"),
                Disposition::Waived => "waived".to_string(),
                Disposition::WaivedButInstalled => "waived AND installed".to_string(),
                Disposition::Defect =>
                    "DEFECT -- declared, installed nowhere, not waived".to_string(),
            }
        );
        v.population.push(line);
        match (waiver, disp) {
            (_, Disposition::Installed(_)) => v.installed += 1,
            (_, Disposition::Defect) => v.failures.push(format!(
                "{} slot {} (`{}`, {}) is declared but spawn.rs installs nothing there, \
                 and no waiver names it",
                decl.image, decl.slot, decl.const_name, decl.service_dir
            )),
            // RFC-0.57-012 Part 2 (CHECK-014): a waived slot that turns out to be installed **fails**. The waiver is not true of it any more, and a
            // waiver that stays after its cause is gone is a name that the next declared-and-empty slot can be given. (It was a note.)
            (Some(w), Disposition::WaivedButInstalled) => {
                v.failures.push(format!(
                    "{} slot {} ({}) is installed, so its waiver is stale and must be removed (it said: {})",
                    decl.image, decl.slot, w.purpose, w.reason
                ));
            }
            (Some(w), Disposition::Waived) => {
                v.waived += 1;
                v.notes.push(format!(
                    "note — {} slot {} ({}) is declared, spawn.rs installs nothing there, \
                     and that is accounted for: {}",
                    decl.image, decl.slot, w.purpose, w.reason
                ));
            }
            (None, _) => {}
        }
    }
    Ok(v)
}

/// Who is granted `right` **by name**, per kernel source file: every non-comment use of `right` in
/// `spawn.rs` / `main.rs` is attributed to the nearest preceding `ImageId::<X>` in that file (the
/// `if image_id == … ImageId::X` condition that encloses a `spawn.rs` install; `main.rs`'s `init`
/// installs carry none and are attributed to `INIT`). `Err` lists every holder other than `allowed`, and
/// an absent right (a gate that counts zero holders has not counted anything).
///
/// Added with RFC-0.46-003: `LEASE_REVOKE_ANY` is a named exception that takes four unbounded holders to
/// one, and an exception granted by name and then never counted would be the defect inside the line that
/// fixes it. Textual and nearest-preceding -- the same limits `judge_slots` states for its own reading.
pub fn by_name_right_holders(
    spawn_src: &str,
    main_src: &str,
    right: &str,
    allowed: &str,
) -> Result<Vec<String>, Vec<String>> {
    let mut holders: Vec<String> = Vec::new();
    for (file, src, default_image) in [
        ("task/spawn.rs", spawn_src, None),
        ("main.rs (init's spawn path)", main_src, Some("INIT")),
    ] {
        let mut last_image: Option<String> = default_image.map(str::to_string);
        for line in src.lines() {
            let t = line.trim_start();
            if t.starts_with("//") {
                continue;
            }
            if let Some(i) = t.find("ImageId::") {
                let name: String = t[i + "ImageId::".len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    last_image = Some(name);
                }
            }
            if t.contains(right) {
                holders.push(format!(
                    "{} ({file})",
                    last_image.clone().unwrap_or_else(|| "?".to_string())
                ));
            }
        }
    }
    if holders.is_empty() {
        return Err(vec![format!(
            "`{right}` is granted to nobody in spawn.rs or main.rs: a gate that counts zero holders counted nothing \
             (if the right was removed, remove this assertion with it)"
        )]);
    }
    let bad: Vec<String> = holders
        .iter()
        .filter(|h| !h.starts_with(&format!("{allowed} (")))
        .map(|h| format!("`{right}` is granted to {h}: only {allowed} may hold it"))
        .collect();
    if bad.is_empty() {
        Ok(holders)
    } else {
        Err(bad)
    }
}

// ── RFC-0.51-003: every grant names the rights it confers ────────────────────────────────────────────────────────────────
//
// Until 0.51 nineteen grants conferred `ALL_NON_META` -- a mask the lattice computes with (`install.rs`'s ceiling) used as a *grant*, which
// handed every holder 26 rights of which most were meaningless on its kind and six were checked by nothing at all. This gate used to
// carry code to see through it (`blanket_expansion`: what the aggregate expands to, and so who effectively held `TASK_KILL`). **That code
// is deleted: with no blanket there is nothing to expand**, and a re-introduced one is red twice -- by `grant_findings` below, and
// fail-closed by `rights_expr_confers` (it will not guess what an aggregate confers).

// The rights **no kernel code checks** are no longer a list here (RFC-0.51-003 D4 kept one, and said so: *a maintained list; deriving
// it is 0.52's*). They are **derived from the tree** by `rights_census` -- a right that appears in no funnel call and no `.contains(` of the
// kernel's or the capability crate's code -- and this gate fails any grant, and any principal's request, that names one. The first
// derivation found one the hand list had missed for the project's life: `IRQ_UNBIND`, "authority to call `sys_irq_unbind`", a syscall
// that does not exist.

/// A **fixture** capability: a non-`Endpoint` grant that carries `RECV` on purpose (RFC-0.51-003 / E-129). `RECV` is meaningless on every
/// such kind -- only an `Endpoint` is received on -- so a grant of one is either a mistake or a fixture, and a fixture says why.
pub struct RecvFixture {
    pub image: &'static str,
    pub kind: &'static str,
    pub reason: &'static str,
}

/// The classified exceptions, in the pattern `WAIVERS` and `effective_right_holders`' allowed sets already use: named, with a reason, and
/// held in **both directions** (`recv_fixture_findings`: an unclassified grant fails, and so does an entry with no grant behind it).
pub const RECV_FIXTURES: [RecvFixture; 4] = [
    RecvFixture {
        image: "NEG_TEST",
        kind: "LeaseAdmin",
        reason: "E-129: the receive-on-a-non-endpoint scenario asserts the KIND check refuses (WrongType); it can only show that if the right check passes first, so the capability carries RECV and nothing else",
    },
    RecvFixture {
        image: "NEG_TEST",
        kind: "TaskCreate",
        reason: "E-129: as above, for the TaskCreate kind",
    },
    RecvFixture {
        image: "NEG_TEST",
        kind: "TaskControl",
        reason: "E-129: as above, for the TaskControl kind",
    },
    RecvFixture {
        image: "NEG_TEST",
        kind: "Reboot",
        reason: "E-129: as above, for the Reboot kind",
    },
];

/// One capability grant in `spawn.rs` / `main.rs`: where, of what kind, to whom, and the `rights:` expression as written.
#[derive(Debug, Clone)]
pub struct GrantSite {
    pub file: &'static str,
    pub line: usize,
    pub kind: String,
    pub who: String,
    pub expr: String,
}

/// Every `Capability { kind: CapKind::<K>, ... rights: <expr>, ... }` literal, attributed to the nearest preceding `ImageId::<X>` (`main.rs`'s
/// `init` grants carry none and are `INIT`). Comments are skipped.
pub fn grant_sites(spawn_src: &str, main_src: &str) -> Vec<GrantSite> {
    let mut out = Vec::new();
    for (file, src, default_image) in [
        ("task/spawn.rs", spawn_src, None),
        ("main.rs (init's spawn path)", main_src, Some("INIT")),
    ] {
        let mut last_image: Option<String> = default_image.map(str::to_string);
        let lines: Vec<&str> = src.lines().collect();
        for (idx, raw) in lines.iter().enumerate() {
            let t = raw.trim_start();
            if t.starts_with("//") {
                continue;
            }
            if let Some(i) = t.find("ImageId::") {
                let name: String = t[i + "ImageId::".len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    last_image = Some(name);
                }
            }
            let Some(rest) = t.strip_prefix("kind: CapKind::") else {
                continue;
            };
            let kind: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if kind.is_empty() || !rest[kind.len()..].starts_with(',') {
                continue;
            }
            // the `rights:` expression is the text after `rights:` up to the `,` that ends it at nesting depth 0
            let mut expr = String::new();
            let mut depth = 0i32;
            let mut found = false;
            'scan: for l in lines.iter().skip(idx + 1).take(12) {
                let lt = l.trim_start();
                if lt.starts_with("//") {
                    continue;
                }
                let text = if found {
                    Some(lt)
                } else {
                    lt.strip_prefix("rights:").inspect(|_| found = true)
                };
                if let Some(text) = text {
                    for ch in text.chars() {
                        match ch {
                            '(' | '[' | '{' => depth += 1,
                            ')' | ']' | '}' => depth -= 1,
                            ',' if depth == 0 => break 'scan,
                            _ => {}
                        }
                        expr.push(ch);
                    }
                    expr.push(' ');
                }
            }
            out.push(GrantSite {
                file,
                line: idx + 1,
                kind,
                who: last_image.clone().unwrap_or_else(|| "?".to_string()),
                expr: expr.trim().to_string(),
            });
        }
    }
    out
}

/// RFC-0.51-003 / stage-2 review ruling 5: **`RECV` on a non-`Endpoint` capability is a classified fixture or a failure.** Every such
/// grant must match a [`RECV_FIXTURES`] entry (image and kind) **and confer `RECV` and nothing else**; every entry must be backed by
/// exactly one grant (a stale entry is a failure -- a waiver that has been satisfied is not a waiver with new text). `Ok(n)` is the
/// number of fixture grants found.
pub fn recv_fixture_findings(sites: &[GrantSite]) -> Result<usize, Vec<String>> {
    let mut problems = Vec::new();
    let mut seen = [0usize; RECV_FIXTURES.len()];
    for g in sites.iter().filter(|g| g.kind != "Endpoint") {
        let names = named_rights(&g.expr);
        if !names.iter().any(|n| n == "RECV") {
            continue;
        }
        match RECV_FIXTURES
            .iter()
            .position(|f| f.image == g.who && f.kind == g.kind)
        {
            None => problems.push(format!(
                "{} line {}: a `{}` grant to {} confers `RECV`, which only an `Endpoint` is ever received on, and it is not a classified fixture (RECV_FIXTURES)",
                g.file, g.line, g.kind, g.who
            )),
            Some(i) => {
                seen[i] += 1;
                if names != ["RECV"] {
                    problems.push(format!(
                        "{} line {}: the `{}` fixture for {} must confer `RECV` and nothing else, found `{}`",
                        g.file, g.line, g.kind, g.who, g.expr
                    ));
                }
            }
        }
    }
    for (f, n) in RECV_FIXTURES.iter().zip(seen) {
        if n != 1 {
            problems.push(format!(
                "RECV_FIXTURES names a `{}` fixture for {} ({}) but {n} such grants exist: a classification with no grant behind it, or two, is stale",
                f.kind, f.image, f.reason
            ));
        }
    }
    if problems.is_empty() {
        Ok(RECV_FIXTURES.len())
    } else {
        Err(problems)
    }
}

/// The identifiers `CapRights::<NAME>` an expression names, in order.
fn named_rights(expr: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut rest = expr;
    while let Some(i) = rest.find("CapRights::") {
        let after = &rest[i + "CapRights::".len()..];
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        rest = &after[name.len()..];
        if !name.is_empty() {
            v.push(name);
        }
    }
    v
}

/// RFC-0.51-003 D2/D4: judge every grant. **No grant names an aggregate** (`ALL_NON_META`, `ALL_DEFINED`); **none confers a right no
/// kernel code checks** (the derived `unchecked` set); and **`REBOOT` is conferred on a `Reboot` capability and on no other kind** (the one check,
/// `sys_platform_reboot`, asks a `Reboot` capability -- conferring it on an `Endpoint` was conferring nothing, 18 times). `Ok(n)` is the
/// number of sites judged; zero sites is an error (a gate that finds no grants checked nothing).
pub fn grant_findings(sites: &[GrantSite], unchecked: &[String]) -> Result<usize, Vec<String>> {
    if sites.is_empty() {
        return Err(vec![
            "no `Capability { kind: CapKind::.. }` grants found in spawn.rs / main.rs: a gate that counts zero grants has counted nothing"
                .to_string(),
        ]);
    }
    let mut problems = Vec::new();
    for g in sites {
        let names = named_rights(&g.expr);
        for agg in ["ALL_NON_META", "ALL_DEFINED"] {
            if names.iter().any(|n| n == agg) {
                problems.push(format!(
                    "{} line {}: a `{}` grant to {} confers the aggregate `{agg}` -- a mask, never a grant: name the rights this holder exercises",
                    g.file, g.line, g.kind, g.who
                ));
            }
        }
        for dead in unchecked {
            if names.iter().any(|n| n == dead) {
                problems.push(format!(
                    "{} line {}: a `{}` grant to {} confers `{dead}`, which no kernel code checks",
                    g.file, g.line, g.kind, g.who
                ));
            }
        }
        if g.kind != "Reboot" && names.iter().any(|n| n == "REBOOT") {
            problems.push(format!(
                "{} line {}: a `{}` grant to {} confers `REBOOT`; only a `Reboot` capability is ever asked for it",
                g.file, g.line, g.kind, g.who
            ));
        }
    }
    if problems.is_empty() {
        Ok(sites.len())
    } else {
        Err(problems)
    }
}

/// Does the `rights:` expression `expr` of a capability grant confer `right`? `Some(true/false)`, or `None` if the expression
/// contains something this does not understand (the caller treats that as a failure for a kind it is judging).
fn rights_expr_confers(expr: &str, right: &str) -> Option<bool> {
    let e: String = expr.split_whitespace().collect();
    // every identifier-like token must be one this understands
    let mut conferred = false;
    let mut subtracted = false;
    let mut i = 0;
    let b = e.as_bytes();
    while i < b.len() {
        if e[i..].starts_with("CapRights::") {
            let start = i + "CapRights::".len();
            let name: String = e[start..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let negated = e[..i].ends_with('!');
            if name == "ALL_NON_META" || name == "ALL_DEFINED" {
                // RFC-0.51-003: no grant is an aggregate any more, and this will not guess what one confers (`grant_findings` names it).
                return None;
            } else if name == right {
                if negated {
                    subtracted = true;
                } else {
                    conferred = true;
                }
            } else if name.is_empty() || name.chars().any(|c| c.is_ascii_lowercase()) {
                return None;
            }
            i = start + name.len();
        } else if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            // a bare identifier (a named constant such as `UPDATE_CHANNEL_RIGHTS`, or `e.rights`): not understood
            let name: String = e[i..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
                .collect();
            if name == "CapRights" || name == "0" || name.starts_with("0") {
                i += name.len().max(1);
                continue;
            }
            return None;
        } else {
            i += 1;
        }
    }
    Some(conferred && !subtracted)
}

/// RFC-0.51-001 D8: `service-manager`'s restart authority is **image-scoped**. The grant (the one that uses
/// `SERVICE_MANAGER_TASK_CREATE_SLOT_BASE`) must carry `scope: ObjectScope::Object(..)`; with `ObjectScope::Any` it would be a blanket
/// `TaskCreate` and the capability set would no longer be the manifest -- which nothing at a boot shows (a supervisor with `Any` restarts its
/// one fixture just the same). `Err` says what was found; an absent grant is an error (a gate that finds nothing checked nothing).
pub fn service_manager_task_create_is_scoped(spawn_src: &str) -> Result<usize, String> {
    let lines: Vec<&str> = spawn_src.lines().collect();
    let mut found = 0usize;
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        if t.starts_with("//") || !t.contains("SERVICE_MANAGER_TASK_CREATE_SLOT_BASE") {
            continue;
        }
        let scope = lines
            .iter()
            .skip(i + 1)
            .take(14)
            .map(|l| l.trim_start())
            .find(|l| l.starts_with("scope:"));
        match scope {
            Some(sc) if sc.starts_with("scope: ObjectScope::Object(") => found += 1,
            Some(sc) => {
                return Err(format!(
                    "service-manager's TaskCreate grant (line {}) is `{}` -- it must be `ObjectScope::Object(<image>)`, or the capability set is a blanket and not the restart manifest",
                    i + 1,
                    sc.trim_end_matches(',')
                ));
            }
            None => {
                return Err(format!(
                    "service-manager's TaskCreate grant (line {}) has no `scope:` within 14 lines",
                    i + 1
                ));
            }
        }
    }
    if found == 0 {
        return Err("no `SERVICE_MANAGER_TASK_CREATE_SLOT_BASE` grant found in task/spawn.rs: a gate that counts zero grants has counted nothing".to_string());
    }
    Ok(found)
}

/// The `ImageId::<X>` names listed in `SPAWN_BOUNDS` (the spawn-quota table, RFC-0.51-001 D8), read from `fjell-abi/src/spawn.rs`'s own
/// text -- the table the kernel consults. Only the text **between** `SPAWN_BOUNDS` and its closing `];` is read, so the manifest above it
/// (whose entries are restartable, not spawners) and the tests below it are not counted.
pub fn spawn_quota_images(spawn_rs: &str) -> Vec<String> {
    let Some(start) = spawn_rs.find("pub const SPAWN_BOUNDS") else {
        return Vec::new();
    };
    let body = &spawn_rs[start..];
    let end = body.find("];").unwrap_or(body.len());
    let mut out: Vec<String> = Vec::new();
    for line in body[..end].lines() {
        let t = line.trim_start();
        if t.starts_with("//") {
            continue;
        }
        if let Some(i) = t.find("ImageId::") {
            let name: String = t[i + "ImageId::".len()..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() && !out.contains(&name) {
                out.push(name);
            }
        }
    }
    out
}

/// The images that may hold `REBOOT` (BOOTCTL-014): `bootctl`, which decides to go back, and the test program. Not `init`.
const REBOOT_HOLDERS: [&str; 2] = ["BOOTCTL", "NEG_TEST"];

/// Every site, in `spawn.rs` and `main.rs`, that grants a `kind` capability **conferring `right`**, attributed to the nearest preceding
/// `ImageId::<X>` (`main.rs`'s `init` installs carry none and are `INIT`). `Err` lists every holder outside `allowed`, a `kind` grant whose
/// rights this cannot evaluate (fail-closed -- an aggregate is one), and an absent right (a gate that counts zero holders counted nothing).
pub fn effective_right_holders(
    spawn_src: &str,
    main_src: &str,
    right: &str,
    kind: &str,
    allowed: &[&str],
) -> Result<Vec<String>, Vec<String>> {
    let mut holders: Vec<String> = Vec::new();
    let mut problems: Vec<String> = Vec::new();
    for g in grant_sites(spawn_src, main_src)
        .into_iter()
        .filter(|g| g.kind == kind)
    {
        match rights_expr_confers(&g.expr, right) {
            Some(true) => holders.push(format!("{} ({})", g.who, g.file)),
            Some(false) => {}
            None => problems.push(format!(
                "a `{kind}` grant to {} in {} has rights `{}` that this check cannot evaluate: it will not guess \
                 whether it confers `{right}`",
                g.who, g.file, g.expr
            )),
        }
    }
    if holders.is_empty() && problems.is_empty() {
        problems.push(format!(
            "`{right}` is conferred on a `{kind}` capability by nobody in spawn.rs or main.rs: a gate that counts zero holders \
             counted nothing (if the right or the kind was removed, remove this assertion with it)"
        ));
    }
    for h in &holders {
        let image = h.split(" (").next().unwrap_or("");
        if !allowed.contains(&image) {
            problems.push(format!(
                "`{right}` is conferred on a `{kind}` capability to {h}: only {} may hold it",
                allowed.join(" and ")
            ));
        }
    }
    if problems.is_empty() {
        Ok(holders)
    } else {
        Err(problems)
    }
}

pub fn check() -> ExitCode {
    let Some(spawn_src) = read_file(NAME, SPAWN_PATH) else {
        return ExitCode::FAILURE;
    };
    let Some(abi_service) = read_file(NAME, ABI_SERVICE_PATH) else {
        return ExitCode::FAILURE;
    };
    let images = image_ids(&abi_service);
    if images.is_empty() {
        eprintln!(
            "{NAME}: FAIL — {ABI_SERVICE_PATH} declares no `ImageId`; nothing can be attributed"
        );
        return ExitCode::FAILURE;
    }
    let Some(discovery) = discover_slots(CRATES_DIR, &images) else {
        return ExitCode::FAILURE;
    };
    let discovered = &discovery.slots;

    let mut ok = true;
    for u in &discovery.unattributed {
        ok = false;
        eprintln!("{NAME}: FAIL — {u}");
    }
    let (installed, waived) = match judge_slots(discovered, &spawn_src, &abi_service) {
        Err(why) => {
            eprintln!("{NAME}: FAIL — {why}");
            return ExitCode::FAILURE;
        }
        Ok(v) => {
            if std::env::var_os("CAPABILITY_TOPOLOGY_POPULATION").is_some() {
                for l in &v.population {
                    println!("{NAME}: population — {l}");
                }
            }
            for n in &v.notes {
                println!("{NAME}: {n}");
            }
            for f in &v.failures {
                ok = false;
                eprintln!("{NAME}: FAIL — {f}");
            }
            (v.installed, v.waived)
        }
    };

    // RFC-0.41-002 R5: slot 0 is now judged per image above (RFC-0.43-002); this is the
    // separate, tree-wide invariant that made it dangerous --
    // an endpoint object more than one task could receive on, object 0 -- is judged
    // here, from the installs (`object_zero`).
    let abi_src = read_file(NAME, "crates/fjell-abi/src/service.rs");
    let main_src = read_file(NAME, "crates/fjell-kernel/src/main.rs");
    let rights_src = read_file(NAME, "crates/fjell-cap/src/rights.rs");
    let main_for_holders = main_src.clone();
    let object_zero = match (abi_src, main_src, rights_src) {
        (Some(abi), Some(main), Some(rights)) => {
            Some(crate::object_zero::judge(&spawn_src, &main, &abi, &rights))
        }
        _ => None,
    };
    let zero_note = match object_zero {
        None => {
            ok = false;
            String::new()
        }
        Some(Ok(r)) => format!(
            "; object 0: no capability to receive on it among {} dedicated arms and {} other \
             endpoint installs, and the default arm grants none",
            r.arms, r.installs
        ),
        Some(Err(why)) => {
            ok = false;
            for w in why {
                eprintln!("{NAME}: FAIL — object 0 — {w}");
            }
            String::new()
        }
    };

    // RFC-0.46-003: the one named exception to ownership-bound revocation has exactly one holder.
    let holders_note = match main_for_holders
        .as_deref()
        .map(|m| by_name_right_holders(&spawn_src, m, "LEASE_REVOKE_ANY", "NEG_TEST"))
    {
        Some(Ok(h)) => format!(
            "; `LEASE_REVOKE_ANY` (the one exception to owner-only revocation) is granted at {} site(s), all to NEG_TEST",
            h.len()
        ),
        Some(Err(why)) => {
            ok = false;
            for w in why {
                eprintln!("{NAME}: FAIL — {w}");
            }
            String::new()
        }
        None => {
            ok = false;
            String::new()
        }
    };

    // RFC-0.51-003: no grant is an aggregate, none confers a right nothing checks, `REBOOT` only on a `Reboot` capability. And the
    // effective holders of the kill right are counted by name (there is nothing to see through any more).
    let blanket_note = match &main_for_holders {
        Some(m) => {
            let sites = grant_sites(&spawn_src, m);
            // 0.52 small item C: the set of rights nothing checks is DERIVED from the tree (rights_census), over grants and requests.
            let tree = match fjell_consistency_check::rights_census::read_tree(
                std::path::Path::new("."),
            ) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("{NAME}: FAIL — cannot read the tree for the rights census: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let counts = fjell_consistency_check::rights_census::check_references(
                &tree.enforcers,
                &tree.rights,
            );
            let unchecked =
                fjell_consistency_check::rights_census::unchecked(&tree.rights, &counts);
            let grant_rows: Vec<(String, usize, String, String, String)> = sites
                .iter()
                .map(|g| {
                    (
                        g.file.to_string(),
                        g.line,
                        g.kind.clone(),
                        g.who.clone(),
                        g.expr.clone(),
                    )
                })
                .collect();
            let census = match fjell_consistency_check::rights_census::judge(
                &tree.rights,
                &counts,
                &grant_rows,
                &tree.principals,
                &fjell_consistency_check::rights_census::REQUEST_EXEMPTIONS,
            ) {
                Ok(r) => format!(
                    "; the unchecked-right set is DERIVED: of {} single-bit rights, {} are checked by no funnel call (`{}`), found by reading {} check references across {} enforcer files; no grant confers one ({} grant sites read) and the {} request/mention sites read in {} principal files name one only at the {} classified instance(s)",
                    r.rights,
                    r.unchecked.len(),
                    r.unchecked.join("`, `"),
                    r.check_references,
                    tree.enforcers.len(),
                    r.grant_sites,
                    r.request_mentions,
                    r.request_files,
                    r.exempt_requests
                ),
                Err(why) => {
                    ok = false;
                    for w in why {
                        eprintln!("{NAME}: FAIL — unchecked rights — {w}");
                    }
                    String::new()
                }
            };
            let findings = match grant_findings(&sites, &unchecked) {
                Ok(n) => format!(
                    "; {n} grant sites each name their rights (no aggregate; none of the {} unchecked rights; `REBOOT` only on `Reboot`){census}",
                    unchecked.len()
                ),
                Err(why) => {
                    ok = false;
                    for w in why {
                        eprintln!("{NAME}: FAIL — {w}");
                    }
                    String::new()
                }
            };
            // Stage-2 review ruling 5: `RECV` on a non-`Endpoint` capability is a classified fixture, with its reason, or a failure.
            let fixtures = match recv_fixture_findings(&sites) {
                Ok(n) => format!(
                    "; {n} `RECV`-only fixture capabilities on non-endpoint kinds, each classified with its reason (E-129)"
                ),
                Err(why) => {
                    ok = false;
                    for w in why {
                        eprintln!("{NAME}: FAIL — {w}");
                    }
                    String::new()
                }
            };
            let kill = match effective_right_holders(
                &spawn_src,
                m,
                "TASK_KILL",
                "TaskControl",
                &["SERVICE_MANAGER", "NEG_TEST"],
            ) {
                Ok(h) => format!(
                    "; `TASK_KILL` is conferred on a `TaskControl` capability at {} site(s) -- {} -- allowed {{SERVICE_MANAGER, NEG_TEST}}",
                    h.len(),
                    h.join(", ")
                ),
                Err(why) => {
                    ok = false;
                    for w in why {
                        eprintln!("{NAME}: FAIL — {w}");
                    }
                    String::new()
                }
            };
            // RFC-0.57-012 Part 2 (BOOTCTL-014): who may restart the machine. Nobody counted it: `REBOOT` is conferred on a `Reboot` capability, and
            // only `bootctl` (which decides to go back) and the test program hold one -- not `init`, which starts the services.
            let reboot = match effective_right_holders(
                &spawn_src,
                m,
                "REBOOT",
                "Reboot",
                &REBOOT_HOLDERS,
            ) {
                Ok(h) => format!(
                    "; `REBOOT` is conferred on a `Reboot` capability at {} site(s) -- {} -- allowed {{BOOTCTL, NEG_TEST}}",
                    h.len(),
                    h.join(", ")
                ),
                Err(why) => {
                    ok = false;
                    for w in why {
                        eprintln!("{NAME}: FAIL -- {w}");
                    }
                    String::new()
                }
            };
            format!("{findings}{fixtures}{kill}{reboot}")
        }
        None => {
            ok = false;
            eprintln!("{NAME}: FAIL — main.rs could not be read");
            String::new()
        }
    };

    // RFC-0.51-001 D8: every holder of `TaskCreate` has an entry in the spawn-quota table, and the allowed set is exactly the table's
    // own. A `TaskCreate` holder with no entry is refused at runtime (fail-closed) -- this fails the tree that grants it one, before any
    // boot does.
    let spawn_quota_note = match (
        &main_for_holders,
        read_file(NAME, "crates/fjell-abi/src/spawn.rs"),
    ) {
        (Some(m), Some(table)) => {
            let listed = spawn_quota_images(&table);
            let allowed: Vec<&str> = listed.iter().map(String::as_str).collect();
            match effective_right_holders(&spawn_src, m, "TASK_CREATE", "TaskCreate", &allowed) {
                Ok(h) => format!(
                    "; `TASK_CREATE` is conferred on a `TaskCreate` capability at {} site(s) -- {} -- each with a spawn-quota entry ({})",
                    h.len(),
                    h.join(", "),
                    listed.join(", ")
                ),
                Err(why) => {
                    ok = false;
                    for w in why {
                        eprintln!("{NAME}: FAIL — spawn quota — {w}");
                    }
                    String::new()
                }
            }
        }
        _ => {
            ok = false;
            eprintln!("{NAME}: FAIL — crates/fjell-abi/src/spawn.rs or main.rs could not be read");
            String::new()
        }
    };

    let scoped_note = match service_manager_task_create_is_scoped(&spawn_src) {
        Ok(n) => format!("; service-manager's {n} `TaskCreate` grant site(s) are image-scoped"),
        Err(why) => {
            ok = false;
            eprintln!("{NAME}: FAIL — restart authority — {why}");
            String::new()
        }
    };

    // RFC-0.57-012 D3 (E-203): a program holds only what it uses -- each right of each grant has a call that needs it, through that slot.
    let use_note = match fjell_consistency_check::capability_use::read_tree(std::path::Path::new(
        ".",
    )) {
        Err(e) => {
            ok = false;
            eprintln!("{NAME}: FAIL — cannot read the tree for the rights each program uses: {e}");
            String::new()
        }
        Ok(tree) => {
            if std::env::var_os("CAPABILITY_USE_TABLE").is_some() {
                for l in fjell_consistency_check::capability_use::table(&tree, &images) {
                    println!("{NAME}: use — {l}");
                }
            }
            // RFC-0.57-012 D2 (E-202): one receiver for each endpoint, no exceptions.
            let receivers_note = match fjell_consistency_check::capability_use::endpoint_receivers(
                &tree, &images,
            ) {
                Ok(r) => format!(
                    "; {} endpoints counted, {} with one program that may receive and none with a second (no exceptions); nobody may receive on object(s) {:?}",
                    r.endpoints, r.one_receiver, r.none
                ),
                Err(why) => {
                    ok = false;
                    for w in why {
                        eprintln!("{NAME}: FAIL — {w}");
                    }
                    String::new()
                }
            };
            match fjell_consistency_check::capability_use::judge(&tree, &images) {
                Ok(r) => {
                    format!(
                        "; {} rights of {} grants compared with calls: {} shown by a call through that slot, {} kept with a named reason",
                        r.compared, r.grants, r.by_call, r.kept
                    ) + &receivers_note
                }
                Err(why) => {
                    ok = false;
                    for w in why {
                        eprintln!("{NAME}: FAIL — {w}");
                    }
                    String::new()
                }
            }
        }
    };

    if ok {
        println!(
            "{NAME}: PASS ({installed} installed, {waived} waived to a named line, \
             {} checked{zero_note}{holders_note}{blanket_note}{spawn_quota_note}{scoped_note}{use_note})",
            discovered.len()
        );
        ExitCode::SUCCESS
    } else {
        eprintln!("{NAME}: FAIL");
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed fixture set standing in for the derived one (the real derivation is asserted against the real tree below).
    fn unchecked() -> Vec<String> {
        [
            "READ",
            "WRITE",
            "EXECUTE",
            "DROP",
            "DMA_USE",
            "BOOT_READ",
            "REPLY",
            "IRQ_UNBIND",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    #[test]
    fn a_scoped_service_manager_grant_passes_and_an_unscoped_or_absent_one_does_not() {
        let scoped = "cs.grant(\n  fjell_abi::service::SERVICE_MANAGER_TASK_CREATE_SLOT_BASE as usize + i,\n  Capability {\n    kind: CapKind::TaskCreate,\n    rights: CapRights::TASK_CREATE,\n    scope: ObjectScope::Object(restartable.0 as u32),\n  },\n);\n";
        assert_eq!(service_manager_task_create_is_scoped(scoped), Ok(1));
        let any = scoped.replace(
            "ObjectScope::Object(restartable.0 as u32)",
            "ObjectScope::Any",
        );
        assert!(
            service_manager_task_create_is_scoped(&any)
                .unwrap_err()
                .contains("blanket")
        );
        assert!(
            service_manager_task_create_is_scoped("fn nothing() {}")
                .unwrap_err()
                .contains("counted nothing")
        );
        let commented = scoped
            .lines()
            .map(|l| format!("// {l}\n"))
            .collect::<String>();
        assert!(
            service_manager_task_create_is_scoped(&commented).is_err(),
            "a grant in a comment is not a grant"
        );
    }

    #[test]
    fn the_spawn_quota_table_is_read_between_its_own_brackets() {
        let src = "pub const RESTARTABLE: &[(ImageId, &str)] = &[(ImageId::SVC_FAULT, \"x\")];\n\
                   pub const SPAWN_BOUNDS: &[(ImageId, SpawnBound)] = &[\n    (ImageId::INIT, A),\n    // (ImageId::GHOST, B),\n    (ImageId::SERVICE_MANAGER, C),\n];\n\
                   fn t() { let _ = ImageId::NEG_TEST; }\n";
        assert_eq!(spawn_quota_images(src), vec!["INIT", "SERVICE_MANAGER"]);
        assert!(spawn_quota_images("nothing").is_empty());
    }

    #[test]
    fn a_task_create_holder_with_no_quota_entry_is_refused_by_the_holder_count() {
        let spawn = "if image_id == fjell_abi::service::ImageId::SERVICE_MANAGER {\n  cs.grant(Capability {\n    kind: CapKind::TaskCreate,\n    rights: CapRights::TASK_CREATE,\n  })\n}\nif image_id == fjell_abi::service::ImageId::STORAGED {\n  cs.grant(Capability {\n    kind: CapKind::TaskCreate,\n    rights: CapRights::TASK_CREATE,\n  })\n}\n";
        let main = "// init\n";
        let listed = ["SERVICE_MANAGER"];
        let err =
            effective_right_holders(spawn, main, "TASK_CREATE", "TaskCreate", &listed).unwrap_err();
        assert!(err.iter().any(|e| e.contains("STORAGED")), "{err:?}");
        let ok = effective_right_holders(
            spawn,
            main,
            "TASK_CREATE",
            "TaskCreate",
            &["SERVICE_MANAGER", "STORAGED"],
        );
        assert!(ok.is_ok());
    }

    /// BOOTCTL-014: of the services only `bootctl` (and the test program) may restart the machine. A third holder -- `init`, say -- is named and refused,
    /// and a tree in which nobody holds it is refused too (a count of zero counted nothing).
    #[test]
    fn a_third_holder_of_reboot_is_refused_and_named() {
        let holder = |image: &str| {
            format!(
                "if image_id == fjell_abi::service::ImageId::{image} {{\n  cs.grant(Capability {{\n    kind: CapKind::Reboot,\n    rights: CapRights::REBOOT | CapRights::MINT,\n  }})\n}}\n"
            )
        };
        let main = "// init\n";
        let two = format!("{}{}", holder("BOOTCTL"), holder("NEG_TEST"));
        let ok = effective_right_holders(&two, main, "REBOOT", "Reboot", &REBOOT_HOLDERS).unwrap();
        assert_eq!(ok.len(), 2, "{ok:?}");
        let three = format!("{two}{}", holder("STORAGED"));
        let err =
            effective_right_holders(&three, main, "REBOOT", "Reboot", &REBOOT_HOLDERS).unwrap_err();
        assert!(
            err.iter()
                .any(|e| e.contains("STORAGED") && e.contains("REBOOT")),
            "{err:?}"
        );
        let none =
            effective_right_holders("fn nothing() {}", main, "REBOOT", "Reboot", &REBOOT_HOLDERS)
                .unwrap_err();
        assert!(
            none.iter().any(|e| e.contains("counted nothing")),
            "{none:?}"
        );
    }

    /// The real tree: exactly the holders that BOOTCTL-014 names, counted from the code.
    #[test]
    fn on_the_real_tree_reboot_is_held_by_bootctl_and_the_test_program_only() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spawn =
            std::fs::read_to_string(root.join("crates/fjell-kernel/src/task/spawn.rs")).unwrap();
        let main = std::fs::read_to_string(root.join("crates/fjell-kernel/src/main.rs")).unwrap();
        let held =
            effective_right_holders(&spawn, &main, "REBOOT", "Reboot", &REBOOT_HOLDERS).unwrap();
        let mut who: Vec<&str> = held.iter().map(|h| h.split(" (").next().unwrap()).collect();
        who.sort_unstable();
        who.dedup();
        assert_eq!(who, ["BOOTCTL", "NEG_TEST"], "{held:?}");
    }

    #[test]
    fn by_name_right_holders_counts_the_holders_and_refuses_a_second() {
        let spawn = "if image_id == fjell_abi::service::ImageId::NEG_TEST {\n  install_raw(27, rights: CapRights::LEASE_REVOKE_ANY)\n}\n// LEASE_REVOKE_ANY in a comment does not count\n";
        let main = "let _ = cs.install_raw(30, rights: ALL_NON_META);\n";
        assert_eq!(
            by_name_right_holders(spawn, main, "LEASE_REVOKE_ANY", "NEG_TEST")
                .unwrap()
                .len(),
            1
        );
        // A second image holding it is refused, and named.
        let two = format!(
            "{spawn}if image_id == fjell_abi::service::ImageId::CAP_BROKER {{\n  rights: CapRights::LEASE_REVOKE_ANY\n}}\n"
        );
        let e = by_name_right_holders(&two, main, "LEASE_REVOKE_ANY", "NEG_TEST").unwrap_err();
        assert!(
            e.len() == 1 && e[0].contains("CAP_BROKER") && e[0].contains("only NEG_TEST"),
            "{e:#?}"
        );
        // init's main.rs grant is attributed to INIT, not to whatever image came last in spawn.rs.
        let init = "let _ = cs.install_raw(30, rights: CapRights::LEASE_REVOKE_ANY);\n";
        let e = by_name_right_holders(spawn, init, "LEASE_REVOKE_ANY", "NEG_TEST").unwrap_err();
        assert!(e[0].contains("INIT"), "{e:#?}");
        // Zero holders counts nothing.
        let e = by_name_right_holders("", "", "LEASE_REVOKE_ANY", "NEG_TEST").unwrap_err();
        assert!(e[0].contains("counted nothing"), "{e:#?}");
    }

    #[test]
    fn image_name_for_matches_existing_image_id_variants() {
        assert_eq!(
            image_name_for("fjell-secure-transportd"),
            "SECURE_TRANSPORTD"
        );
        assert_eq!(
            image_name_for("fjell-svc-presentation-fault"),
            "SVC_PRESENTATION_FAULT"
        );
        assert_eq!(image_name_for("fjell-netd"), "NETD");
    }

    #[test]
    fn find_cap_handle_consts_matches_plain_and_qualified_forms() {
        let src = "const CAP_SXT_EP: fjell_cap::CapHandle = fjell_cap::CapHandle(5);\n\
                   const CAP_DRV_EP: CapHandle = CapHandle(1);\n\
                   const CAP_NETDEV: CapHandle = CapHandle(0);\n";
        let found = find_cap_handle_consts(src);
        assert_eq!(
            found,
            vec![
                ("CAP_SXT_EP".to_string(), 5),
                ("CAP_DRV_EP".to_string(), 1),
                ("CAP_NETDEV".to_string(), 0),
            ]
        );
    }

    #[test]
    fn find_cap_handle_consts_ignores_call_sites_not_declarations() {
        let src = "let _ = sys_reboot(CapHandle(SLOT_REBOOT), 0);\n\
                   let h = CapHandle::new(34, 0);\n\
                   const SLOT_OWN_EP: u32 = 0;\n";
        assert!(find_cap_handle_consts(src).is_empty());
    }

    #[test]
    fn find_cap_handle_consts_catches_a_new_undeclared_instance() {
        // The shape of the review's own demonstration (D2): a slot this
        // module had never heard of, added to a service that already has
        // others. Discovery must see it without any list being touched.
        let src = "const CAP_ARCH_PROBE_12TH: CapHandle = CapHandle(7);\n";
        assert_eq!(
            find_cap_handle_consts(src),
            vec![("CAP_ARCH_PROBE_12TH".to_string(), 7)]
        );
    }

    /// A fixture workspace: `crates/<group>/<crate>/{Cargo.toml,src/...}`.
    fn fixture(tag: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fjell-cap-topology-{tag}-{}-{}",
            std::process::id(),
            line!()
        ));
        let _ = std::fs::remove_dir_all(&root);
        for (rel, body) in files {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).expect("fixture dir");
            std::fs::write(&p, body).expect("fixture file");
        }
        root
    }

    fn imgs(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn discovery_reads_every_rs_file_under_a_crate_not_only_main() {
        // An architect probe on 2026-10-14 planted `CapHandle(9)` in
        // `fjell-secure-transportd`'s `channel.rs` and this check passed with it there,
        // because discovery read `main.rs` alone. Fixtured so the walk cannot narrow again.
        let root = fixture(
            "walk",
            &[
                ("crates/services/fjell-probe-svc/Cargo.toml", ""),
                (
                    "crates/services/fjell-probe-svc/src/main.rs",
                    "const CAP_A: CapHandle = CapHandle(1);\n",
                ),
                (
                    "crates/services/fjell-probe-svc/src/channel.rs",
                    "pub const CAP_B: fjell_cap::CapHandle = fjell_cap::CapHandle(9);\n",
                ),
                (
                    "crates/services/fjell-probe-svc/src/inner/deep.rs",
                    "pub const CAP_C: CapHandle = CapHandle(12);\n",
                ),
            ],
        );
        let d = discover_slots(
            &root.join("crates").to_string_lossy(),
            &imgs(&["PROBE_SVC"]),
        )
        .expect("discovery");
        std::fs::remove_dir_all(&root).ok();
        let mut slots: Vec<u32> = d.slots.iter().map(|x| x.slot).collect();
        slots.sort();
        assert_eq!(slots, vec![1, 9, 12], "{d:#?}");
        assert!(d.unattributed.is_empty());
    }

    /// RFC-0.43-002 R1: the universe is every crate under `crates/`, not a directory name.
    /// A crate laid out somewhere nobody listed -- a new group, a nested one -- is seen.
    #[test]
    fn discovery_reaches_a_declaration_wherever_it_is_under_crates() {
        let root = fixture(
            "anywhere",
            &[
                ("crates/services/fjell-a/Cargo.toml", ""),
                (
                    "crates/services/fjell-a/src/main.rs",
                    "const X_A: CapHandle = CapHandle(1);\n",
                ),
                ("crates/drivers/fjell-b/Cargo.toml", ""),
                (
                    "crates/drivers/fjell-b/src/main.rs",
                    "const X_B: CapHandle = CapHandle(2);\n",
                ),
                // a group that did not exist when this check was written
                ("crates/brand-new-group/nested/fjell-c/Cargo.toml", ""),
                (
                    "crates/brand-new-group/nested/fjell-c/src/lib.rs",
                    "const X_C: CapHandle = CapHandle(3);\n",
                ),
            ],
        );
        let d = discover_slots(
            &root.join("crates").to_string_lossy(),
            &imgs(&["A", "B", "C"]),
        )
        .expect("discovery");
        std::fs::remove_dir_all(&root).ok();
        let mut got: Vec<(String, u32, String)> = d
            .slots
            .iter()
            .map(|x| (x.image.clone(), x.slot, x.service_dir.clone()))
            .collect();
        got.sort();
        assert_eq!(
            got,
            vec![
                ("A".to_string(), 1, "fjell-a".to_string()),
                ("B".to_string(), 2, "fjell-b".to_string()),
                ("C".to_string(), 3, "fjell-c".to_string()),
            ]
        );
    }

    /// A declaration in a crate that is not a spawnable image is reported, not skipped.
    #[test]
    fn a_declaration_in_a_non_image_crate_is_unattributed_not_ignored() {
        let root = fixture(
            "unattributed",
            &[
                ("crates/libs/fjell-not-an-image/Cargo.toml", ""),
                (
                    "crates/libs/fjell-not-an-image/src/lib.rs",
                    "const Y: CapHandle = CapHandle(4);\n",
                ),
            ],
        );
        let d = discover_slots(
            &root.join("crates").to_string_lossy(),
            &imgs(&["SOMETHING_ELSE"]),
        )
        .expect("discovery");
        std::fs::remove_dir_all(&root).ok();
        assert!(d.slots.is_empty());
        assert_eq!(d.unattributed.len(), 1, "{d:#?}");
        assert!(d.unattributed[0].contains("not a spawnable image"));
    }

    #[test]
    fn fjell_init_stays_excluded() {
        let root = fixture(
            "init",
            &[
                ("crates/services/fjell-init/Cargo.toml", ""),
                (
                    "crates/services/fjell-init/src/main.rs",
                    "        const UART_RX_EP: CapHandle = CapHandle(8);\n",
                ),
            ],
        );
        let d = discover_slots(&root.join("crates").to_string_lossy(), &imgs(&["INIT"]))
            .expect("discovery");
        std::fs::remove_dir_all(&root).ok();
        assert!(d.slots.is_empty() && d.unattributed.is_empty(), "{d:#?}");
    }

    #[test]
    fn image_ids_reads_the_abi_list() {
        let abi = "    pub const STORAGED: ImageId = ImageId(0x01);\n\
                   pub const DRIVER_UART: ImageId = ImageId(0x1b); // c\n\
                   pub const NETD_EP_OBJECT: u32 = 3;\n\
                   pub const SERVICE_READY_SEND_SLOT: u32 = 20;\n";
        assert_eq!(image_ids(abi), vec!["STORAGED", "DRIVER_UART"]);
    }

    const SPAWN: &str = "\
let ep_obj: Option<u32> = match image_id {\n\
    fjell_abi::service::ImageId::STORAGED => Some(1),\n\
    fjell_abi::service::ImageId::A | fjell_abi::service::ImageId::B => Some(2),\n\
    fjell_abi::service::ImageId::EXPLICIT_NONE => None,\n\
    fjell_abi::service::ImageId::BLOCKY => {\n        Some(3)\n    }\n\
    _ => None,\n};\n\
let mmio_regions_for_service: Option<&[usize]> = match image_id {\n\
    fjell_abi::service::ImageId::DRIVER_UART => {\n        static UART0: &[usize] = &[1];\n        Some(UART0)\n    }\n\
    fjell_abi::service::ImageId::MANY => {\n        static ALL: &[usize] = &[0, 3, 4];\n        Some(ALL)\n    }\n\
    _ => None,\n};\n\
if let Some(regions) = mmio_regions_for_service {\n    for &region_idx in regions {\n        let _ = cs.install_raw(\n            31 + region_idx,\n            Capability {},\n        );\n    }\n}\n";

    /// R2: an image with a `Some` arm has slot 0; one with none, or an explicit `None`, does not.
    #[test]
    fn ep_obj_arms_are_attributed_to_images() {
        let got = crate::object_zero::ep_obj_installs(SPAWN, "").expect("attributable");
        assert_eq!(got, vec!["STORAGED", "A", "B", "BLOCKY"]);
        assert!(!got.contains(&"EXPLICIT_NONE".to_string()));
        assert!(!got.contains(&"NEVER_MENTIONED".to_string()));
    }

    /// Fail closed on a shape it cannot attribute -- and name it.
    #[test]
    fn ep_obj_shapes_it_cannot_attribute_fail_closed() {
        let guard =
            "let ep_obj: Option<u32> = match image_id {\n X if cond => Some(1),\n _ => None,\n};";
        assert!(
            crate::object_zero::ep_obj_installs(guard, "")
                .unwrap_err()
                .contains("guard or binding")
        );
        let notimg =
            "let ep_obj: Option<u32> = match image_id {\n some_var => Some(1),\n _ => None,\n};";
        assert!(
            crate::object_zero::ep_obj_installs(notimg, "")
                .unwrap_err()
                .contains("not `ImageId::<NAME>`")
        );
        let dflt = "let ep_obj: Option<u32> = match image_id {\n _ => Some(0),\n};";
        assert!(
            crate::object_zero::ep_obj_installs(dflt, "")
                .unwrap_err()
                .contains("default arm")
        );
        assert!(
            crate::object_zero::ep_obj_installs("fn nothing() {}", "")
                .unwrap_err()
                .contains("no `let ep_obj")
        );
    }

    /// MMIO slots are `<base> + region`, the base read from the install, not restated.
    #[test]
    fn mmio_slots_are_attributed_with_the_base_read_from_the_install() {
        let got = crate::object_zero::mmio_slots_by_image(SPAWN).expect("attributable");
        assert_eq!(
            got,
            vec![
                ("DRIVER_UART".to_string(), vec![32]),
                ("MANY".to_string(), vec![31, 34, 35]),
            ]
        );
        // A different base is followed, not assumed.
        let rebased = SPAWN.replace("31 + region_idx", "40 + region_idx");
        let got = crate::object_zero::mmio_slots_by_image(&rebased).unwrap();
        assert_eq!(got[0].1, vec![41]);
        // Formula not recognised -> fail closed.
        let odd = SPAWN.replace("31 + region_idx", "region_idx * 2");
        assert!(
            crate::object_zero::mmio_slots_by_image(&odd)
                .unwrap_err()
                .contains("formula not recognised")
        );
    }

    fn slot(image: &str, slot: u32) -> DiscoveredSlot {
        DiscoveredSlot {
            service_dir: format!("fjell-{}", image.to_lowercase()),
            const_name: "C".into(),
            image: image.into(),
            slot,
            file: "f.rs".into(),
        }
    }

    /// CHECK-014: a slot that is **waived** (DIAGNOSTICSD slot 2: "spawn.rs installs nothing there") and that spawn.rs now **installs** is a failure naming the
    /// stale waiver. It was a note, and a green run. The control is the same slot with nothing installed: accounted for, passing, and a note.
    #[test]
    fn a_waived_slot_that_is_installed_now_fails_as_a_stale_waiver() {
        let v = judge_slots(&[slot("DIAGNOSTICSD", 2)], SPAWN, "").unwrap();
        assert!(v.failures.is_empty(), "control: {:?}", v.failures);
        assert_eq!(v.waived, 1);
        assert!(
            v.notes.iter().any(|n| n.contains("accounted for")),
            "{:?}",
            v.notes
        );
        let installed = format!(
            "{SPAWN}if image_id == fjell_abi::service::ImageId::DIAGNOSTICSD {{\n    \
            let _ = cs.install_raw(\n        2,\n        Capability {{}},\n    );\n}}\n"
        );
        let v = judge_slots(&[slot("DIAGNOSTICSD", 2)], &installed, "").unwrap();
        assert!(
            v.failures
                .iter()
                .any(|f| f.contains("its waiver is stale") && f.contains("DIAGNOSTICSD")),
            "{:?}",
            v.failures
        );
    }

    /// The control on the new axis: declared slot 0, image with no arm -> a defect, not a skip.
    #[test]
    fn slot_zero_is_judged_not_excluded() {
        let slots = [
            slot("STORAGED", 0),
            slot("NO_ARM_IMAGE", 0),
            slot("EXPLICIT_NONE", 0),
        ];
        let v = judge_slots(&slots, SPAWN, "").expect("judges");
        assert_eq!(v.installed, 1);
        assert_eq!(v.failures.len(), 2, "{v:#?}");
        assert!(v.failures.iter().any(|f| f.contains("NO_ARM_IMAGE slot 0")));
        assert!(
            v.failures
                .iter()
                .any(|f| f.contains("EXPLICIT_NONE slot 0"))
        );
    }

    #[test]
    fn mmio_declarations_are_installed_not_defects() {
        let slots = [slot("DRIVER_UART", 32), slot("MANY", 34), slot("MANY", 33)];
        let v = judge_slots(&slots, SPAWN, "").expect("judges");
        assert_eq!(v.installed, 2, "{v:#?}");
        assert_eq!(v.failures.len(), 1);
        assert!(v.failures[0].contains("MANY slot 33"));
    }

    /// A table it cannot read is an `Err`, never a pass.
    #[test]
    fn unreadable_tables_are_an_error_not_a_pass() {
        assert!(judge_slots(&[slot("X", 0)], "fn nothing() {}", "").is_err());
    }

    #[test]
    fn extract_braced_body_finds_matching_close() {
        let src = "if x { a(); { b(); } c(); } else {}";
        let open = src.find('{').unwrap();
        let body = extract_braced_body(src, open).unwrap();
        assert_eq!(body, " a(); { b(); } c(); ");
    }

    #[test]
    fn image_block_installs_slot_finds_a_real_block() {
        let src = "if image_id == fjell_abi::service::ImageId::PROXY_TEXT {\n    \
            let _ = cs.install_raw(\n        1,\n        Capability {},\n    );\n}\n";
        assert!(image_block_installs_slot(src, "PROXY_TEXT", 1));
        assert!(!image_block_installs_slot(src, "PROXY_TEXT", 2));
        assert!(!image_block_installs_slot(src, "OTHER_IMAGE", 1));
    }

    #[test]
    fn image_block_installs_slot_ignores_a_match_arm_mention() {
        // Caught live: a bare `ImageId::ATTESTD` match-arm occurrence (no
        // `if`/condition at all) walked into an unrelated `if` block's
        // brace span and found an unrelated `install_raw(5, …)`, reporting
        // ATTESTD's slot 5 installed when nothing installs it.
        let src = "let ep_obj: u32 = match image_id {\n    \
            fjell_abi::service::ImageId::ATTESTD => 3,\n    \
            _ => 0,\n};\n\
            if image_id == fjell_abi::service::ImageId::PROXY_TEXT {\n    \
            let _ = cs.install_raw(\n        5,\n        Capability {},\n    );\n}\n";
        assert!(!image_block_installs_slot(src, "ATTESTD", 5));
    }

    #[test]
    fn image_block_installs_slot_handles_or_joined_condition() {
        let src = "if image_id == fjell_abi::service::ImageId::PROXY_BRAILLE\n    \
            || image_id == fjell_abi::service::ImageId::SVC_PRESENTATION_FAULT\n{\n    \
            let _ = cs.install_raw(\n        1,\n        Capability {},\n    );\n}\n";
        assert!(image_block_installs_slot(src, "SVC_PRESENTATION_FAULT", 1));
    }

    /// RFC-0.44-001 R1 replaced `ATTESTD => Some(3)` with `Some(fjell_abi::service::
    /// ATTESTD_EP_OBJECT)` inside the `ep_obj` match. The subcheck must still attribute the
    /// arm -- through a path-qualified constant it resolves from `fjell-abi` -- or slot 0 for
    /// `attestd` would silently stop being judged. Read from the REAL `spawn.rs`.
    #[test]
    fn the_named_constant_ep_obj_arm_is_still_attributed_on_the_real_tree() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .unwrap();
        let spawn = std::fs::read_to_string(root.join(SPAWN_PATH)).unwrap();
        let abi = std::fs::read_to_string(root.join(ABI_SERVICE_PATH)).unwrap();
        assert!(
            spawn.contains("ImageId::ATTESTD => Some(fjell_abi::service::ATTESTD_EP_OBJECT)"),
            "the arm no longer reads as this test expects; update the test, do not skip it"
        );
        let images = crate::object_zero::ep_obj_installs(&spawn, &abi).expect("attributable");
        assert!(images.iter().any(|i| i == "ATTESTD"), "{images:?}");
        // and an `attestd` slot-0 declaration WOULD now be judged installed (not a defect)
        let v = judge_slots(&[slot("ATTESTD", 0)], &spawn, &abi).expect("judges");
        assert_eq!((v.installed, v.failures.len()), (1, 0), "{v:#?}");
    }

    #[test]
    fn discovery_on_the_current_tree_finds_the_whole_population() {
        // `cargo test` runs with this crate's own directory as the working directory, not
        // the workspace root `check()` assumes in production -- pass the computed root's
        // crates dir in, rather than `set_current_dir` (which races every other test).
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("tools/fjell-consistency-check is two levels under the workspace root");
        let abi = std::fs::read_to_string(root.join(ABI_SERVICE_PATH)).expect("service.rs");
        let d = discover_slots(&root.join(CRATES_DIR).to_string_lossy(), &image_ids(&abi))
            .expect("discovery must succeed on the real tree");
        assert!(d.unattributed.is_empty(), "{:#?}", d.unattributed);
        // Nineteen `const .. CapHandle(<slot>)` declarations existed under `crates/` when
        // RFC-0.43-002 widened the scan: ten in services, nine in drivers -- nine the old
        // scan never saw. Six of the nine (`fjell-driver-virtio-net`'s) were then deleted
        // with the paths that used them (RFC-0.43-003, E-118: the image never had those
        // capabilities and exited at the first one it used). `fjell-init`'s one is excluded
        // by design. That left twelve judged: nine in services, three in
        // `fjell-driver-uart`. RFC-0.44-001 R2 added a thirteenth: `diagnosticsd`'s
        // `CAP_ATTESTD_EP` (slot 5), a declaration this line installs rather than leaves
        // dangling. RFC-0.45-002 R5 added two more, `cap-broker`'s `CAP_INSTALL_CAP` (slot 10)
        // and `LEASE_ADMIN_CAP` (slot 11): the broker used to write both slots as bare
        // literals (`CapHandle(10u32)`), which this discovery -- by design -- does not see, so
        // its authority was undeclared; now it is declared and read against `spawn.rs`.
        // RFC-0.45-001 R2 added a sixteenth: `driver-virtio-net`'s `CAP_MMIO_VIRTIO` (slot 34),
        // which `spawn.rs` installs again for that image (region 3, `MMIO_MAP` only) and this
        // instrument judges against that install -- so a driver that names a slot nothing
        // installs is red (the 0.43-002 control, on this crate). That is also the fourth driver
        // declaration (the three `fjell-driver-uart`'s, and this).
        // If a crate adds or loses a declaration this number moves, and
        // the change is made on purpose. What must stay true is that the driver crates are
        // *in the universe*: planting a constant there is caught (the RFC-0.43-002 control).
        assert_eq!(d.slots.len(), 16, "{:#?}", d.slots);
        let drivers = d
            .slots
            .iter()
            .filter(|s| s.file.contains("/drivers/"))
            .count();
        assert_eq!(
            drivers, 4,
            "the driver crates' declarations must be in the universe"
        );
        assert!(
            d.slots.iter().any(|s| s.slot == 0),
            "slot 0 must be discovered, not skipped"
        );
    }

    // ── RFC-0.49-001 D2: effective holders through the blanket ───────────────────────────────────────────────────────────

    fn grant(image: &str, kind: &str, rights: &str) -> String {
        format!(
            "if image_id == fjell_abi::service::ImageId::{image} {{\n  cs.grant(\n    29,\n    Capability {{\n      kind: CapKind::{kind},\n      object_id: 0,\n      rights: {rights},\n      badge: 0,\n    }},\n  );\n}}\n"
        )
    }

    // ── RFC-0.51-003: every grant names its rights ───────────────────────────────────────────────────────────────────────

    fn sites(rows: &[(&str, &str, &str)]) -> Vec<GrantSite> {
        let spawn: String = rows.iter().map(|(i, k, r)| grant(i, k, r)).collect();
        grant_sites(&spawn, "")
    }

    #[test]
    fn grants_that_name_what_they_confer_pass() {
        let s = sites(&[
            (
                "NEG_TEST",
                "Endpoint",
                "CapRights::SEND | CapRights::RECV | CapRights::CALL",
            ),
            ("NEG_TEST", "Reboot", "CapRights::REBOOT | CapRights::MINT"),
            (
                "SERVICE_MANAGER",
                "TaskControl",
                "CapRights::TASK_START | CapRights::TASK_STATUS | CapRights::TASK_KILL",
            ),
        ]);
        assert_eq!(s.len(), 3);
        assert_eq!(grant_findings(&s, &unchecked()), Ok(3));
    }

    /// The defect this line removes: a mask used as a grant. Red by name, with the site.
    #[test]
    fn a_reintroduced_aggregate_grant_is_red_and_the_holder_count_will_not_guess_through_it() {
        let s = sites(&[("NEG_TEST", "Endpoint", "CapRights::ALL_NON_META")]);
        let e = grant_findings(&s, &unchecked()).unwrap_err();
        assert!(
            e.iter().any(|w| w.contains("ALL_NON_META")
                && w.contains("a mask, never a grant")
                && w.contains("NEG_TEST")),
            "{e:?}"
        );
        // partial aggregates are the same defect (`ALL_NON_META | LEASE_BIND`, `ALL_NON_META & !TASK_KILL`)
        for expr in [
            "CapRights::ALL_NON_META | CapRights::LEASE_BIND",
            "CapRights(CapRights::ALL_NON_META.0 & !CapRights::TASK_KILL.0)",
            "CapRights::ALL_DEFINED",
        ] {
            assert!(
                grant_findings(&sites(&[("INIT", "TaskControl", expr)]), &unchecked()).is_err(),
                "{expr}"
            );
        }
        // and the by-right counter fails closed rather than counting (or not counting) through an aggregate
        let spawn = grant("SERVICE_MANAGER", "TaskControl", "CapRights::ALL_NON_META");
        let e =
            effective_right_holders(&spawn, "", "TASK_KILL", "TaskControl", &["SERVICE_MANAGER"])
                .unwrap_err();
        assert!(e.iter().any(|w| w.contains("will not guess")), "{e:?}");
    }

    #[test]
    fn each_unchecked_right_is_red_wherever_it_is_conferred() {
        for dead in unchecked() {
            let s = sites(&[(
                "PROXY_TEXT",
                "Endpoint",
                &format!("CapRights::SEND | CapRights::{dead}"),
            )]);
            let e = grant_findings(&s, &unchecked()).unwrap_err();
            assert!(
                e.iter()
                    .any(|w| w.contains(&dead) && w.contains("no kernel code checks")),
                "{dead}: {e:?}"
            );
        }
        // a name that merely STARTS WITH one (`READ`) is not one: `READ_ONLY_THING` is not `READ`
        assert_eq!(
            grant_findings(
                &sites(&[("X", "Endpoint", "CapRights::READ_ONLY_THING")]),
                &unchecked()
            ),
            Ok(1)
        );
    }

    #[test]
    fn reboot_is_conferred_on_a_reboot_capability_and_on_nothing_else() {
        assert!(
            grant_findings(
                &sites(&[("BOOTCTL", "Reboot", "CapRights::REBOOT")]),
                &unchecked()
            )
            .is_ok()
        );
        let e = grant_findings(
            &sites(&[(
                "CAP_BROKER",
                "Endpoint",
                "CapRights::SEND | CapRights::REBOOT",
            )]),
            &unchecked(),
        )
        .unwrap_err();
        assert!(
            e.iter()
                .any(|w| w.contains("CAP_BROKER") && w.contains("only a `Reboot` capability")),
            "{e:?}"
        );
    }

    // ── stage-2 review ruling 5: RECV on a non-endpoint capability is a classified fixture ─────────────────────────────────

    fn fixture_rows() -> Vec<(&'static str, &'static str, &'static str)> {
        RECV_FIXTURES
            .iter()
            .map(|f| (f.image, f.kind, "CapRights::RECV"))
            .collect()
    }

    #[test]
    fn the_four_classified_fixtures_pass_and_each_has_a_reason() {
        let s = sites(&fixture_rows());
        assert_eq!(recv_fixture_findings(&s), Ok(4));
        assert!(RECV_FIXTURES.iter().all(|f| !f.reason.is_empty()));
    }

    #[test]
    fn an_unclassified_recv_on_a_non_endpoint_capability_is_red_and_an_endpoint_is_not_judged() {
        let mut rows = fixture_rows();
        rows.push((
            "SERVICE_MANAGER",
            "TaskControl",
            "CapRights::TASK_START | CapRights::RECV",
        ));
        let e = recv_fixture_findings(&sites(&rows)).unwrap_err();
        assert!(
            e.iter()
                .any(|w| w.contains("SERVICE_MANAGER") && w.contains("not a classified fixture")),
            "{e:?}"
        );
        // RECV on an Endpoint is the ordinary case and is no business of this check
        let mut ok = fixture_rows();
        ok.push((
            "CAP_BROKER",
            "Endpoint",
            "CapRights::SEND | CapRights::RECV",
        ));
        assert_eq!(recv_fixture_findings(&sites(&ok)), Ok(4));
    }

    #[test]
    fn a_fixture_that_confers_more_than_recv_or_has_no_grant_behind_it_is_red() {
        let mut rows = fixture_rows();
        rows[0].2 = "CapRights::RECV | CapRights::LEASE_CREATE";
        let e = recv_fixture_findings(&sites(&rows)).unwrap_err();
        assert!(
            e.iter().any(|w| w.contains("RECV` and nothing else")),
            "{e:?}"
        );
        // a classification whose grant was deleted is stale
        let three = &fixture_rows()[1..];
        let e = recv_fixture_findings(&sites(three)).unwrap_err();
        assert!(e.iter().any(|w| w.contains("stale")), "{e:?}");
        // and a duplicate is stale too
        let mut dup = fixture_rows();
        dup.push(dup[0]);
        assert!(
            recv_fixture_findings(&sites(&dup))
                .unwrap_err()
                .iter()
                .any(|w| w.contains("2 such grants"))
        );
    }

    #[test]
    fn no_grants_at_all_is_an_error_not_a_pass() {
        assert!(grant_findings(&[], &unchecked()).unwrap_err()[0].contains("counted nothing"));
        assert!(grant_sites("fn nothing() {}", "fn nothing() {}").is_empty());
    }

    #[test]
    fn a_comment_is_not_a_grant_and_the_real_tree_passes() {
        let s = sites(&[("A", "Endpoint", "CapRights::SEND")]);
        let commented: String = grant("A", "Endpoint", "CapRights::ALL_NON_META")
            .lines()
            .map(|l| format!("// {l}\n"))
            .collect();
        assert_eq!(grant_sites(&commented, "").len(), 0);
        assert_eq!(s.len(), 1);
        // the real files
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spawn =
            std::fs::read_to_string(root.join("crates/fjell-kernel/src/task/spawn.rs")).unwrap();
        let main = std::fs::read_to_string(root.join("crates/fjell-kernel/src/main.rs")).unwrap();
        let real = grant_sites(&spawn, &main);
        assert!(
            real.len() > 40,
            "the tree has dozens of grants: found {}",
            real.len()
        );
        assert_eq!(
            grant_findings(&real, &real_unchecked()),
            Ok(real.len()),
            "{:#?}",
            grant_findings(&real, &real_unchecked())
        );
        assert_eq!(
            recv_fixture_findings(&real),
            Ok(4),
            "{:#?}",
            recv_fixture_findings(&real)
        );
    }

    #[test]
    fn a_by_name_grant_counts_and_another_kind_does_not() {
        let spawn = format!(
            "{}{}",
            grant(
                "NEG_TEST",
                "TaskControl",
                "CapRights::TASK_STATUS | CapRights::TASK_KILL"
            ),
            // a right on another kind is not a holder of this right on this kind
            grant(
                "CAP_BROKER",
                "Endpoint",
                "CapRights::SEND | CapRights::RECV"
            )
        );
        let h =
            effective_right_holders(&spawn, "", "TASK_KILL", "TaskControl", &["NEG_TEST"]).unwrap();
        assert_eq!(h, vec!["NEG_TEST (task/spawn.rs)".to_string()]);
    }

    #[test]
    fn rights_it_cannot_evaluate_fail_closed_and_an_absent_right_counts_nothing() {
        let spawn = grant("NEG_TEST", "TaskControl", "SOME_NAMED_RIGHTS_CONSTANT");
        let e = effective_right_holders(&spawn, "", "TASK_KILL", "TaskControl", &["NEG_TEST"])
            .unwrap_err();
        assert!(
            e.iter()
                .any(|w| w.contains("cannot evaluate") && w.contains("will not guess")),
            "{e:?}"
        );
        let none = grant("NEG_TEST", "TaskControl", "CapRights::TASK_STATUS");
        let e = effective_right_holders(&none, "", "TASK_KILL", "TaskControl", &["NEG_TEST"])
            .unwrap_err();
        assert!(e.iter().any(|w| w.contains("counted nothing")), "{e:?}");
    }

    #[test]
    fn the_grant_spelling_is_read_like_install_raw() {
        let spawn = "if image_id == fjell_abi::service::ImageId::NEG_TEST {\n    cs.grant(\n        5,\n        Capability {},\n    );\n}\n";
        assert!(image_block_installs_slot(spawn, "NEG_TEST", 5));
        let old = spawn.replace("cs.grant(", "let _ = cs.install_raw(");
        assert!(
            image_block_installs_slot(&old, "NEG_TEST", 5),
            "the old spelling still reads"
        );
        assert!(!image_block_installs_slot(spawn, "NEG_TEST", 6));
    }

    /// The derived set on the real tree: the same read the gate does.
    fn real_unchecked() -> Vec<String> {
        let tree = fjell_consistency_check::rights_census::read_tree(std::path::Path::new("../.."))
            .unwrap();
        let counts =
            fjell_consistency_check::rights_census::check_references(&tree.enforcers, &tree.rights);
        fjell_consistency_check::rights_census::unchecked(&tree.rights, &counts)
    }

    /// The derivation, run on the real tree, finds the seven the hand list held **and the eighth it had missed**.
    #[test]
    fn the_derived_set_on_the_real_tree_holds_the_seven_and_the_one_the_hand_list_missed() {
        let d = real_unchecked();
        for r in [
            "READ",
            "WRITE",
            "EXECUTE",
            "DROP",
            "DMA_USE",
            "BOOT_READ",
            "REPLY",
            "IRQ_UNBIND",
        ] {
            assert!(
                d.iter().any(|x| x == r),
                "`{r}` must be derived unchecked: {d:?}"
            );
        }
    }
}
