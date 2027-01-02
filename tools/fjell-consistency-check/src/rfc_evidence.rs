//! `rfc-evidence` -- an RFC that says `Implemented` shows that its mechanism runs
//! (RFC-0.45-003).
//!
//! RFC 000 gives `Implemented` a truth condition -- *the work has shipped* -- and nothing
//! checked it. `rfc-status-folder` compares a status string with the **folder** it sits in; it has
//! never compared a status with evidence, because there was no evidence to compare against. Three
//! RFCs in `rfcs/done/` asserted `Implemented` where the artefact does not run (056: `sys_cap_install`
//! had no dispatch arm, E-123, since made real; `RFC-v0.7.3-001`: the handshake is an unconditional `Err`;
//! `RFC-v0.7.3-002`: neither specified document exists, E-028), each found by a person reading.
//!
//! **The constraint that outranks the feature.** You cannot derive "the mechanism" from an RFC's
//! prose, and a gate that pretended to would be worse than none: scanning for the syscalls and
//! markers an RFC *mentions* reports coverage it does not have -- E-014's class, the defect this
//! closes. So:
//!
//! 1. **Evidence is cited, not inferred.** An RFC that claims `Implemented` carries one header line,
//!    `**Evidence:** <citation>, <citation>, ...`, and this check verifies each citation
//!    **resolves**.
//! 2. **The output states its own limits**, every run, in words ([`render_pass`]): *resolving* is
//!    not *sufficient*, the pre-0.45 RFCs are not covered, and the count is broken down by kind so a
//!    reader sees how much rests on `test:`, the weakest.
//! 3. **Forward-only.** The field is required of RFCs from 0.45 on. Older RFCs are counted and
//!    reported as declaring none -- never failed. Backfilling them is not this check's job.
//!
//! # The kinds, and what each resolves against (`evidence:`, the fifth, is below)
//!
//! | Citation | Resolves when | Resolved against |
//! |---|---|---|
//! | `syscall:<Name>` | `SyscallNumber::<Name>` is declared **and not in `undispatched`**; or, **in an `Implemented` RFC only**, `<Name>` is in the `retired` list (the call is gone, and the evidence says what was true when the RFC was released: the PASS line names each) | `tests/syscall/expected.toml` (the file `syscall-surface` holds equal to the source) and the ABI enum, **through the same two parsers** (`syscall_table`) -- one rule, not a second parser |
//! | `marker:<profile>:<MARKER>` | the marker is a line of that profile's rendering | `tests/qemu/artifacts/<profile>/expected-markers.txt`, the tracked, derived rendering (a profile with none has no gated markers) |
//! | `file:<path>` | the path is a non-empty file | the working tree |
//! | `test:<path>::<name>` | `<path>` holds `fn <name>(` preceded by `#[test]` | the file's text. **The weakest kind**, named so |
//!
//! Anything else -- an unknown kind, a malformed citation, an empty value, a path that leaves the
//! repository -- is a **failure naming it**, never a skip.
//!
//! # The rule the refusals serve (RFC-0.56-006 D1)
//!
//! **An `Implemented` RFC's evidence must not be rewritable by the run it attests.** A `marker:` citation resolves against
//! `tests/qemu/artifacts/<profile>/expected-markers.txt`, which `test-all` rewrites in place; a citation of it in a released RFC therefore goes false the
//! day a tier legitimately changes what it prints, and the only repair is to edit a released document (E-170, RFC-0.55-001). So:
//!
//! * **`marker:` is legal only for an RFC that is not yet `Implemented`** (D2): an `Accepted` RFC cites output that is about to change by definition and has
//!   no durable log to cite. The status is the whole discriminator, read through [`is_implemented`] -- the project's own vocabulary, so
//!   `Implemented-with-Errata` counts -- and never by matching text.
//! * **The refusal is one predicate, [`examine`], called at both moments** (D3, D5): `rfc promote` (through [`promotion_problems`]) refuses the transition
//!   that would create the citation, and this subcheck refuses one introduced by a hand edit afterwards. Either alone leaves the other open.
//! * **A promoted log is frozen, so a citation of one can never go red when the project's later work changes a tier** (F-1). That is the point of it, and the
//!   price: it is provenance, not an alarm. The alarm is the tier itself, which `test-all` still gates against its own expectations. **What would otherwise
//!   go quiet is a profile that no longer exists** (F-3): so an `evidence:` citation whose promoted log's provenance names a profile the tree does not own
//!   is red too (criterion 12), the set read through `qemu_records::owned_names` and not built a second time.
//!
//! # Where the field lives
//!
//! In the **header block**: the lines before the first `---` line or the first `## ` heading,
//! whichever comes first. An RFC that writes the field as prose in its body has no field; the failure
//! says where it looks. One line, comma-separated; each citation may be wrapped in backticks.
//!
//! # Two lists, and why they are two
//!
//! [`KNOWN_FALSE`] holds the statuses known to be false whose disposition is **the owner's pending
//! lifecycle decision** (RFC 000's six states offer nothing true for "shipped except for the
//! load-bearing part"). [`WAIVERS`] holds an **implementer's** judgement inside the gate. Provenance
//! is the point: the output says who owes the resolution, and the two cannot be quietly
//! reclassified as ordinary waivers. Neither list touches a status line.

use crate::status::extract_status_keyword;
use crate::syscall_table::{Expected, parse_declared, parse_expected};
use std::path::{Component, Path, PathBuf};

pub const NAME: &str = "rfc-evidence";

/// The first milestone whose `Implemented` RFCs must carry evidence.
pub const FIRST_REQUIRED: (u32, u32) = (0, 45);

pub const ABI_SYSCALL_PATH: &str = "crates/fjell-abi/src/syscall.rs";
pub const EXPECTED_PATH: &str = "tests/syscall/expected.toml";
pub const MARKERS_DIR: &str = "tests/qemu/artifacts";
/// Where `evidence promote` commits a serial log, with its provenance beside it (RFC-0.27-004).
pub const PROMOTED_DIR: &str = "tests/evidence";

// ── The two lists ─────────────────────────────────────────────────────────────

/// A status known to be false, whose disposition is **the owner's**. Reported by name on every
/// run; **its RFC's status line is not touched**.
pub struct KnownFalse {
    pub id: &'static str,
    pub reason: &'static str,
}

/// An implementer's waiver: a `done/` RFC exempt from the requirement, with a reason, printed on
/// every run. **Empty today, on purpose** -- the known-false cases are not waivers (see module doc).
pub struct Waiver {
    pub id: &'static str,
    pub reason: &'static str,
}

/// RFC 056 was the third, until RFC-0.45-002 made `sys_cap_install` real; its status is now true
/// and it is on neither list (the order taken: 0.45-002 first).
pub const KNOWN_FALSE: &[KnownFalse] = &[
    KnownFalse {
        id: "RFC-v0.7.3-001",
        reason: "`Implemented (v0.7.2)`, but the handshake is an unconditional `Err` and its \
                 step 1 reads a `sys_net_recv` that exists nowhere",
    },
    KnownFalse {
        id: "RFC-v0.7.3-002",
        reason: "`Implemented (v0.7.1)`, but neither specified document has ever existed (E-028)",
    },
];

pub const WAIVERS: &[Waiver] = &[];

// ── Citations ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Syscall,
    Marker,
    File,
    Test,
    /// RFC-0.56-002 D6: a line of a **promoted** log.
    Evidence,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::Syscall => "syscall",
            Kind::Marker => "marker",
            Kind::File => "file",
            Kind::Test => "test",
            Kind::Evidence => "evidence",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Citation {
    Syscall(String),
    Marker {
        profile: String,
        marker: String,
    },
    File(String),
    Test {
        path: String,
        name: String,
    },
    /// `evidence:<rfc-id>/<name>:<line>` -- a full line of `tests/evidence/<rfc-id>/<name>.log`.
    Evidence {
        rfc: String,
        name: String,
        line: String,
    },
}

impl Citation {
    pub fn kind(&self) -> Kind {
        match self {
            Citation::Syscall(_) => Kind::Syscall,
            Citation::Marker { .. } => Kind::Marker,
            Citation::File(_) => Kind::File,
            Citation::Test { .. } => Kind::Test,
            Citation::Evidence { .. } => Kind::Evidence,
        }
    }

    pub fn render(&self) -> String {
        match self {
            Citation::Syscall(n) => format!("syscall:{n}"),
            Citation::Marker { profile, marker } => format!("marker:{profile}:{marker}"),
            Citation::File(p) => format!("file:{p}"),
            Citation::Test { path, name } => format!("test:{path}::{name}"),
            Citation::Evidence { rfc, name, line } => format!("evidence:{rfc}/{name}:{line}"),
        }
    }
}

/// Parse one citation (already trimmed, backticks removed).
pub fn parse_citation(s: &str) -> Result<Citation, String> {
    let Some((kind, rest)) = s.split_once(':') else {
        return Err(format!(
            "`{s}` is not `kind:value` (kinds: syscall, marker, file, test, evidence)"
        ));
    };
    if rest.trim().is_empty() {
        return Err(format!("`{s}` has an empty value"));
    }
    match kind {
        "syscall" => {
            let ok = rest.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && rest.chars().all(|c| c.is_ascii_alphanumeric());
            if ok {
                Ok(Citation::Syscall(rest.to_string()))
            } else {
                Err(format!(
                    "`{s}`: a syscall name is a `SyscallNumber` variant (`CapInstall`), nothing else"
                ))
            }
        }
        "marker" => match rest.split_once(':') {
            Some((profile, marker)) if !profile.is_empty() && !marker.trim().is_empty() => {
                Ok(Citation::Marker {
                    profile: profile.to_string(),
                    marker: marker.to_string(),
                })
            }
            _ => Err(format!(
                "`{s}`: a marker citation is `marker:<profile>:<MARKER>`"
            )),
        },
        "file" => Ok(Citation::File(rest.to_string())),
        "test" => match rest.split_once("::") {
            Some((path, name)) if !path.is_empty() && is_ident(name) => Ok(Citation::Test {
                path: path.to_string(),
                name: name.to_string(),
            }),
            _ => Err(format!(
                "`{s}`: a test citation is `test:<path>::<fn_name>`"
            )),
        },
        "evidence" => match parse_evidence(rest) {
            Some((rfc, name, line)) => Ok(Citation::Evidence { rfc, name, line }),
            None => Err(format!(
                "`{s}`: an evidence citation is `evidence:<rfc-id>/<name>:<LINE>` -- the promoted log \
                 `{PROMOTED_DIR}/<rfc-id>/<name>.log` and one full line of it (a bare path would only show the log is non-empty)"
            )),
        },
        other => Err(format!(
            "`{s}`: unknown citation kind `{other}` (kinds: syscall, marker, file, test, evidence)"
        )),
    }
}

/// `<rfc-id>/<name>:<LINE>` -> its three parts. The directory and the log are one path segment each from a restricted alphabet (so a
/// citation cannot name a path outside `tests/evidence/<rfc-id>/`); the line is everything after the first `:` of the remainder, as
/// `marker:` takes its marker.
fn parse_evidence(rest: &str) -> Option<(String, String, String)> {
    let (rfc, tail) = rest.split_once('/')?;
    let (name, line) = tail.split_once(':')?;
    (is_segment(rfc) && is_segment(name) && !line.trim().is_empty())
        .then(|| (rfc.to_string(), name.to_string(), line.to_string()))
}

/// One path segment of a promoted log's location: letters, digits and `-` `_` `.`, not starting with a `.`.
fn is_segment(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('.')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !s.chars().next().is_some_and(|c| c.is_ascii_digit())
}

/// Every citation in an `**Evidence:**` value; **every** malformed one is named.
pub fn parse_citations(field: &str) -> Result<Vec<Citation>, Vec<String>> {
    let mut ok = Vec::new();
    let mut bad = Vec::new();
    let items: Vec<&str> = field.split(',').map(str::trim).collect();
    if items.iter().all(|i| i.is_empty()) {
        return Err(vec![
            "the `**Evidence:**` line names no citation (it is empty)".to_string(),
        ]);
    }
    for item in items {
        let item = item
            .strip_prefix('`')
            .and_then(|s| s.strip_suffix('`'))
            .unwrap_or(item);
        if item.is_empty() {
            bad.push("an empty citation (a stray comma)".to_string());
            continue;
        }
        match parse_citation(item) {
            Ok(c) => ok.push(c),
            Err(e) => bad.push(e),
        }
    }
    if bad.is_empty() { Ok(ok) } else { Err(bad) }
}

// ── The header block ──────────────────────────────────────────────────────────

/// The lines before the first `---` line or `## ` heading.
pub fn header_block(src: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for line in src.lines() {
        if line.trim() == "---" || line.starts_with("## ") {
            break;
        }
        out.push(line);
    }
    out
}

/// The value of the `**Evidence:**` field, if there is exactly one such header line.
pub fn evidence_field(src: &str) -> Result<Option<String>, String> {
    let mut found: Vec<String> = header_block(src)
        .into_iter()
        .filter_map(|l| {
            l.trim_start()
                .strip_prefix("**Evidence:**")
                .map(|v| v.trim().to_string())
        })
        .collect();
    match found.len() {
        0 => Ok(None),
        1 => Ok(found.pop()),
        n => Err(format!(
            "the header block carries {n} `**Evidence:**` lines; there must be one"
        )),
    }
}

// ── RFC identity ──────────────────────────────────────────────────────────────

/// `RFC-0.45-003-slug.md` -> `RFC-0.45-003`; `RFC-v0.7.3-001-slug.md` -> `RFC-v0.7.3-001`;
/// `056-slug.md` -> `056`.
pub fn rfc_id(file_name: &str) -> String {
    let stem = file_name.trim_end_matches(".md");
    if stem.starts_with("RFC-") {
        stem.splitn(4, '-').take(3).collect::<Vec<_>>().join("-")
    } else {
        stem.split('-').next().unwrap_or(stem).to_string()
    }
}

/// `RFC-<major>.<minor>-NNN-...` -> `(major, minor)`, compared numerically. The older
/// `RFC-v0.7.3-001` / `RFC-v0.22-001` spellings and the bare `056-` ones carry no such id: they
/// are **pre-0.45** by construction (the `v` form ended before this milestone).
pub fn milestone(file_name: &str) -> Option<(u32, u32)> {
    let rest = file_name.strip_prefix("RFC-")?;
    let ms = rest.split('-').next()?;
    let (a, b) = ms.split_once('.')?;
    if b.contains('.') {
        return None;
    }
    Some((a.parse().ok()?, b.parse().ok()?))
}

pub fn is_implemented(status: Option<&str>) -> bool {
    matches!(
        status,
        Some("Implemented") | Some("Implemented-with-Errata")
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    Proposed,
    Accepted,
    Done,
}

/// Whether the RFC must carry evidence: in `done/`, `Implemented*`, and 0.45 or later.
pub fn is_required(folder: Folder, file_name: &str, status: Option<&str>) -> bool {
    folder == Folder::Done
        && is_implemented(status)
        && milestone(file_name).is_some_and(|m| m >= FIRST_REQUIRED)
}

// ── The world a citation resolves against ─────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyscallState {
    Dispatched,
    Undispatched,
    Undeclared,
    /// Not declared, and **named in `tests/syscall/expected.toml`'s `retired` list**: the call is gone. What a released RFC said about it was true
    /// when it was released; what an RFC that is not finished says about it is not (RFC-0.57-012, the review of 2027-01-02).
    Retired,
    /// The two committed facts could not be read; the reason.
    Unknown(String),
}

pub trait World {
    fn syscall(&self, name: &str) -> SyscallState;
    /// The text of `tests/qemu/artifacts/<profile>/expected-markers.txt`, if it exists.
    fn profile_markers(&self, profile: &str) -> Option<String>;
    /// `None` = no such file; `Some(n)` = a file of `n` bytes.
    fn file_size(&self, rel: &str) -> Option<u64>;
    fn read(&self, rel: &str) -> Option<String>;
    /// The text of the promoted log `tests/evidence/<rfc>/<name>.log` (RFC-0.56-002 D6), if it exists. **Defaults to `None`**: a world that
    /// has no promoted logs says so, and an `evidence:` citation then fails naming the missing log rather than resolving by omission.
    fn promoted_log(&self, _rfc: &str, _name: &str) -> Option<String> {
        None
    }
    /// The profile a promoted log's provenance says it ran, and whether the tree still owns it (RFC-0.56-006 criterion 12). **Defaults to
    /// `Unknown`, which fails**: a world that cannot say must not let an `evidence:` citation resolve by omission.
    fn promoted_profile(&self, _rfc: &str, _name: &str) -> PromotedProfile {
        PromotedProfile::Unknown("this world cannot say which profile a promoted log ran".into())
    }
}

/// What a promoted log's provenance says about the profile it ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromotedProfile {
    /// The provenance names this profile, and the tree owns it.
    Live(String),
    /// The provenance names this profile, and the tree does not own it (deleted, or renamed).
    Gone(String),
    /// It could not be determined, with the reason: no provenance sidecar, no `profile` line, or the live set unreadable.
    Unknown(String),
}

/// The `profile = <name>` value of a provenance sidecar's text. The sidecar's well-formedness (every required key present) is the `evidence` subcheck's;
/// this reads the one key the liveness question needs.
pub fn provenance_profile(provenance: &str) -> Option<String> {
    provenance
        .lines()
        .find_map(|l| l.strip_prefix("profile = "))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// The real tree under `root`.
pub struct FsWorld {
    root: PathBuf,
    surface: Result<(Vec<String>, Expected), String>,
    /// The names the tree owns (`qemu_records::owned_names`), or why they could not be read.
    owned: Result<std::collections::BTreeSet<String>, String>,
}

impl FsWorld {
    pub fn load(root: &Path) -> FsWorld {
        let surface = (|| {
            let abi = std::fs::read_to_string(root.join(ABI_SYSCALL_PATH))
                .map_err(|e| format!("cannot read {ABI_SYSCALL_PATH}: {e}"))?;
            let exp = std::fs::read_to_string(root.join(EXPECTED_PATH))
                .map_err(|e| format!("cannot read {EXPECTED_PATH}: {e}"))?;
            let expected =
                parse_expected(&exp).map_err(|e| format!("cannot parse {EXPECTED_PATH}: {e}"))?;
            let declared = parse_declared(&abi).into_iter().map(|(n, _)| n).collect();
            Ok((declared, expected))
        })();
        FsWorld {
            root: root.to_path_buf(),
            surface,
            owned: load_owned_names(root),
        }
    }
}

/// The names the tree owns, read the way `qemu-records` reads them: the profile TOMLs through [`crate::qemu_records::is_profile_toml`] and
/// [`crate::qemu_records::parse_profile`], the smoke milestones through [`crate::qemu_records::parse_smoke_profiles`], joined by
/// [`crate::qemu_records::owned_names`]. An empty set is an error, not a pass over nothing.
fn load_owned_names(root: &Path) -> Result<std::collections::BTreeSet<String>, String> {
    use crate::qemu_records::{
        PROFILE_DIR, is_profile_toml, owned_names, parse_profile, parse_smoke_profiles,
    };
    let mut profiles = Vec::new();
    let dir = root.join(PROFILE_DIR);
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("cannot read {PROFILE_DIR}: {e}"))?;
    for e in entries {
        let e = e.map_err(|e| format!("cannot read {PROFILE_DIR}: {e}"))?;
        let file = e.file_name().to_string_lossy().to_string();
        if !is_profile_toml(&format!("{PROFILE_DIR}/{file}")) {
            continue;
        }
        let text = std::fs::read_to_string(e.path())
            .map_err(|e| format!("cannot read {PROFILE_DIR}/{file}: {e}"))?;
        profiles.push(parse_profile(&text).map_err(|e| format!("{PROFILE_DIR}/{file}: {e}"))?);
    }
    if profiles.is_empty() {
        return Err(format!(
            "no {PROFILE_DIR}/*.toml: a set of live profiles read from nothing would call every profile gone, or none"
        ));
    }
    let test_all = std::fs::read_to_string(root.join("crates/fjell-tools/src/test_all.rs"))
        .map_err(|e| format!("cannot read crates/fjell-tools/src/test_all.rs: {e}"))?;
    let smoke = parse_smoke_profiles(&test_all)?;
    Ok(owned_names(&profiles, &smoke))
}

/// A repository-relative path that cannot leave the repository.
fn safe_rel(rel: &str) -> bool {
    let p = Path::new(rel);
    !rel.is_empty() && p.is_relative() && p.components().all(|c| matches!(c, Component::Normal(_)))
}

impl World for FsWorld {
    fn syscall(&self, name: &str) -> SyscallState {
        match &self.surface {
            Err(e) => SyscallState::Unknown(e.clone()),
            Ok((declared, expected)) => {
                if !declared.iter().any(|d| d == name) {
                    if expected.retired.iter().any(|(_, r)| r == name) {
                        SyscallState::Retired
                    } else {
                        SyscallState::Undeclared
                    }
                } else if expected.undispatched.iter().any(|u| u == name) {
                    SyscallState::Undispatched
                } else {
                    SyscallState::Dispatched
                }
            }
        }
    }

    fn profile_markers(&self, profile: &str) -> Option<String> {
        if !is_ident_dash(profile) {
            return None;
        }
        std::fs::read_to_string(
            self.root
                .join(MARKERS_DIR)
                .join(profile)
                .join("expected-markers.txt"),
        )
        .ok()
    }

    fn file_size(&self, rel: &str) -> Option<u64> {
        if !safe_rel(rel) {
            return None;
        }
        let m = std::fs::metadata(self.root.join(rel)).ok()?;
        m.is_file().then_some(m.len())
    }

    fn read(&self, rel: &str) -> Option<String> {
        if !safe_rel(rel) {
            return None;
        }
        std::fs::read_to_string(self.root.join(rel)).ok()
    }

    fn promoted_profile(&self, rfc: &str, name: &str) -> PromotedProfile {
        if !is_segment(rfc) || !is_segment(name) {
            return PromotedProfile::Unknown("not a path segment".into());
        }
        let sidecar = format!("{PROMOTED_DIR}/{rfc}/{name}.provenance.txt");
        let Ok(text) = std::fs::read_to_string(self.root.join(&sidecar)) else {
            return PromotedProfile::Unknown(format!("`{sidecar}` cannot be read"));
        };
        let Some(profile) = provenance_profile(&text) else {
            return PromotedProfile::Unknown(format!("`{sidecar}` has no `profile = <name>` line"));
        };
        match &self.owned {
            Err(why) => PromotedProfile::Unknown(format!(
                "the profiles the tree owns could not be read: {why}"
            )),
            Ok(set) if set.contains(&profile) => PromotedProfile::Live(profile),
            Ok(_) => PromotedProfile::Gone(profile),
        }
    }

    fn promoted_log(&self, rfc: &str, name: &str) -> Option<String> {
        if !is_segment(rfc) || !is_segment(name) {
            return None;
        }
        std::fs::read_to_string(
            self.root
                .join(PROMOTED_DIR)
                .join(rfc)
                .join(format!("{name}.log")),
        )
        .ok()
    }
}

fn is_ident_dash(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Does `src` hold `fn <name>(` as a `#[test]`? The `#[test]` must be in the attribute/doc-comment
/// run directly above the `fn` line (no blank line between).
pub fn has_test_fn(src: &str, name: &str) -> bool {
    let needle = format!("fn {name}(");
    let lines: Vec<&str> = src.lines().collect();
    for (i, l) in lines.iter().enumerate() {
        let mut t = l.trim_start();
        for prefix in ["pub ", "async ", "unsafe "] {
            if let Some(rest) = t.strip_prefix(prefix) {
                t = rest;
            }
        }
        let is_fn = t.starts_with(&needle);
        if !is_fn {
            continue;
        }
        let mut j = i;
        while j > 0 {
            j -= 1;
            let above = lines[j].trim();
            if above == "#[test]" {
                return true;
            }
            if above.starts_with("#[") || above.starts_with("///") {
                continue;
            }
            break;
        }
    }
    false
}

/// Does this one citation resolve? `Err` is the reason it does not.
pub fn resolve(c: &Citation, w: &dyn World) -> Result<(), String> {
    match c {
        Citation::Syscall(name) => match w.syscall(name) {
            SyscallState::Dispatched => Ok(()),
            SyscallState::Undispatched => Err(format!(
                "`{}`: `SyscallNumber::{name}` is declared but **undispatched** \
                 (`{EXPECTED_PATH}` lists it): the kernel answers `UnknownSyscall`, so nothing runs",
                c.render()
            )),
            SyscallState::Undeclared => Err(format!(
                "`{}`: no `SyscallNumber::{name}` is declared in {ABI_SYSCALL_PATH}, and `{name}` is not in the `retired` list of {EXPECTED_PATH} either",
                c.render()
            )),
            SyscallState::Retired => Err(format!(
                "`{}`: `{name}` is a retired call (the `retired` list of {EXPECTED_PATH}): it is gone, and only an RFC that says `Implemented` may cite it, as a \
                 statement about the past. An RFC that is not finished cannot rest on a call that does not exist",
                c.render()
            )),
            SyscallState::Unknown(why) => Err(format!(
                "`{}`: the syscall surface could not be read ({why})",
                c.render()
            )),
        },
        Citation::Marker { profile, marker } => match w.profile_markers(profile) {
            None => Err(format!(
                "`{}`: profile `{profile}` has no committed \
                 `{MARKERS_DIR}/{profile}/expected-markers.txt` -- a profile with no rendering has \
                 no gated markers, and an ungated marker is not evidence",
                c.render()
            )),
            Some(text) => {
                if text.lines().any(|l| l == marker) {
                    Ok(())
                } else if let Some(line) = text.lines().find(|l| l.trim() == marker.trim()) {
                    // The gated line has leading or trailing whitespace; a citation is trimmed
                    // before it is read, so it can never name such a line. Say *that* -- "not a
                    // line of the file" sends the reader to a file in which they can see it.
                    Err(format!(
                        "`{}`: the line is there but cannot be cited -- `{profile}`'s \
                         `expected-markers.txt` holds {line:?}, which has leading or trailing \
                         whitespace, and a citation is trimmed before it is read. Cite a different \
                         marker of that profile",
                        c.render()
                    ))
                } else {
                    Err(format!(
                        "`{}`: `{marker}` is not a line of `{MARKERS_DIR}/{profile}/expected-markers.txt`",
                        c.render()
                    ))
                }
            }
        },
        Citation::Evidence { rfc, name, line } => match w.promoted_log(rfc, name) {
            None => Err(format!(
                "`{}`: there is no promoted log `{PROMOTED_DIR}/{rfc}/{name}.log` -- `cargo xtask evidence promote` commits one, with its provenance, \
                 and a citation of a log that was never promoted names nothing a reader can open",
                c.render()
            )),
            Some(text) => {
                // `\r` is the serial line's own terminator on a console that sends `\r\n`; it is not part of what a citation can say.
                let lines = || text.lines().map(|l| l.strip_suffix('\r').unwrap_or(l));
                if lines().any(|l| l == line) {
                    // The line is there. Criterion 12 (F-3): a frozen log can never go red, so the one thing that would otherwise go quiet -- the
                    // profile it ran no longer existing -- is asked here, of the provenance, against the profiles the tree owns.
                    match w.promoted_profile(rfc, name) {
                        PromotedProfile::Live(_) => Ok(()),
                        PromotedProfile::Gone(profile) => Err(format!(
                            "`{}`: the promoted log `{PROMOTED_DIR}/{rfc}/{name}.log` ran profile `{profile}` (its provenance says so), and the tree has no profile of \
                             that name any more -- deleted or renamed. A frozen log would keep resolving forever against a tier that no longer exists; \
                             either the profile is restored, or this citation is retired with the RFC's own words about why",
                            c.render()
                        )),
                        PromotedProfile::Unknown(why) => Err(format!(
                            "`{}`: whether the promoted log's profile still exists could not be established ({why}) -- an unanswerable question is not a pass",
                            c.render()
                        )),
                    }
                } else if let Some(near) = lines().find(|l| l.trim() == line.trim()) {
                    Err(format!(
                        "`{}`: the line is there but cannot be cited -- `{PROMOTED_DIR}/{rfc}/{name}.log` holds {near:?}, which has leading or trailing \
                         whitespace, and a citation is trimmed before it is read. Cite a different line",
                        c.render()
                    ))
                } else {
                    Err(format!(
                        "`{}`: `{line}` is not a line of `{PROMOTED_DIR}/{rfc}/{name}.log` -- the whole line, exactly: no prefix, no substring",
                        c.render()
                    ))
                }
            }
        },
        Citation::File(path) => match w.file_size(path) {
            None => Err(format!(
                "`{}`: `{path}` is not a file in the repository (a missing path, or one that \
                 leaves it)",
                c.render()
            )),
            Some(0) => Err(format!("`{}`: `{path}` is empty", c.render())),
            Some(_) => Ok(()),
        },
        Citation::Test { path, name } => match w.read(path) {
            None => Err(format!(
                "`{}`: `{path}` cannot be read as a file in the repository",
                c.render()
            )),
            Some(src) => {
                if has_test_fn(&src, name) {
                    Ok(())
                } else {
                    Err(format!(
                        "`{}`: `{path}` has no `fn {name}(` directly under a `#[test]`",
                        c.render()
                    ))
                }
            }
        },
    }
}

// ── One RFC ───────────────────────────────────────────────────────────────────

/// What the check found for one RFC. **The one predicate**: the subcheck and `rfc promote` both call
/// [`examine`], so what promotion refuses and what the gate rejects cannot differ.
#[derive(Debug, Default)]
pub struct Examination {
    /// Declared evidence is required of this RFC.
    pub required: bool,
    /// The parsed citations (empty when none were declared or they did not parse).
    pub citations: Vec<Citation>,
    /// Whether any `**Evidence:**` line was declared at all.
    pub declared: bool,
    pub problems: Vec<String>,
    /// The `syscall:` citations, in an `Implemented` RFC, of a call that is retired: accepted, and said so (the evidence speaks of the past).
    pub retired: Vec<String>,
}

impl Examination {
    /// Declared, parsed, and every citation resolves.
    pub fn evidenced(&self) -> bool {
        self.declared && self.problems.is_empty() && !self.citations.is_empty()
    }
}

/// Examine one RFC's text. `status` is what the RFC says (or, for `rfc promote`, **what it will
/// say once moved**); `folder` is where it sits (or will).
pub fn examine(
    folder: Folder,
    file_name: &str,
    text: &str,
    status: Option<&str>,
    w: &dyn World,
) -> Examination {
    let mut ex = Examination {
        required: is_required(folder, file_name, status),
        ..Default::default()
    };
    match evidence_field(text) {
        Err(e) => ex.problems.push(e),
        Ok(None) => {
            if ex.required {
                ex.problems.push(
                    "is (or is about to be) `Implemented` and from 0.45 on, so it must cite how its mechanism is shown \
                     to run, and its header block (the lines before the first `---` or `## ` \
                     heading) has no `**Evidence:**` line -- e.g. \
                     `**Evidence:** syscall:CapInstall, marker:policy:NEG:POLICY:…:PASS`. The check \
                     reads only the header block; a field written in the body is not seen"
                        .to_string(),
                );
            }
        }
        Ok(Some(value)) => {
            ex.declared = true;
            match parse_citations(&value) {
                Err(bad) => ex.problems.extend(bad),
                Ok(cs) => {
                    // D2/D3/D5: **the status is the whole discriminator**, read through the project's vocabulary. Not the folder: `rfc-status-folder` owns the
                    // pairing of the two, and a rule that also asked the folder would be a second reading of the same fact.
                    let shipped = is_implemented(status);
                    for c in &cs {
                        if shipped && let Citation::Marker { profile, marker } = c {
                            ex.problems
                                .push(marker_refusal(&rfc_id(file_name), profile, marker));
                            continue;
                        }
                        // A retired call is accepted **only** in an RFC that says `Implemented`: when that one was released the call existed. Any other RFC
                        // gets the refusal of `resolve`, which says the same.
                        if shipped
                            && let Citation::Syscall(n) = c
                            && w.syscall(n) == SyscallState::Retired
                        {
                            ex.retired.push(c.render());
                            continue;
                        }
                        if let Err(why) = resolve(c, w) {
                            ex.problems.push(why);
                        }
                    }
                    ex.citations = cs;
                }
            }
        }
    }
    ex
}

/// The refusal of one `marker:` citation in an `Implemented` RFC, with the command that fixes it (RFC-0.56-006 D3). The run id and the instrumentation
/// answer are the promoter's to give -- the tool refuses a default for the second -- so they stay placeholders; everything the tree can know is filled in.
fn marker_refusal(rfc: &str, profile: &str, marker: &str) -> String {
    format!(
        "`marker:{profile}:{marker}`: an `Implemented` RFC may not cite a `marker:` -- it resolves against `{MARKERS_DIR}/{profile}/expected-markers.txt`, which the next \
         `test-all` rewrites, so the claim would go false the day a tier legitimately changes what it prints and the only repair would be an edit to a released \
         document (E-170). Promote the run, then cite the log: `cargo xtask evidence promote --rfc {rfc} --name {profile} --run-dir \
         {MARKERS_DIR}/{profile}/runs/<run-id> --instrumented <none|description>` and replace this citation with `evidence:{rfc}/{profile}:<the whole console line \
         the run printed>`. (An `Accepted` RFC keeps `marker:`: it has no durable log to cite yet.)"
    )
}

/// What `rfc promote` asks of an RFC about to become `Implemented` in `done/`: the problems, empty
/// when it may move. Calls [`examine`] -- the gate's own function -- and is **stricter in one thing**: a call that is retired today is
/// evidence for an RFC that was released while the call existed, and not for one that becomes `Implemented` now.
pub fn promotion_problems(file_name: &str, text: &str, w: &dyn World) -> Vec<String> {
    let mut ex = examine(Folder::Done, file_name, text, Some("Implemented"), w);
    for c in &ex.retired {
        ex.problems.push(format!(
            "`{c}`: this call is retired (the `retired` list of {EXPECTED_PATH}), so it is no evidence for an RFC that becomes `Implemented` now. Only \
             an RFC that was released while the call existed keeps such a citation"
        ));
    }
    ex.problems
}

// ── The whole tree ────────────────────────────────────────────────────────────

pub struct RfcFile<'a> {
    pub folder: Folder,
    pub name: &'a str,
    pub text: &'a str,
}

#[derive(Debug, Default)]
pub struct Report {
    /// RFCs required to carry evidence (0.45 onward, `Implemented*`).
    pub required: usize,
    /// RFCs with at least one citation, all of which resolve.
    pub evidenced: usize,
    /// Resolved citations, by kind (over every evidenced RFC).
    pub by_kind: [usize; 5],
    /// `Implemented*` RFCs in `done/`, before 0.45, declaring no evidence, and on neither list.
    pub uncovered_pre: usize,
    pub known_false: Vec<String>,
    pub waived: Vec<String>,
    /// Citations of a retired call, each as `<RFC id> <citation>`: accepted in an `Implemented` RFC, and named in the PASS line.
    pub retired: Vec<String>,
}

fn kind_index(k: Kind) -> usize {
    match k {
        Kind::Syscall => 0,
        Kind::Marker => 1,
        Kind::File => 2,
        Kind::Test => 3,
        Kind::Evidence => 4,
    }
}

/// Judge every RFC. `Err` is every problem, one line each, naming the RFC.
pub fn judge(
    files: &[RfcFile],
    w: &dyn World,
    waivers: &[Waiver],
    known_false: &[KnownFalse],
) -> Result<Report, Vec<String>> {
    let mut problems = Vec::new();
    let mut report = Report::default();

    // Which ids are listed, and in which list (a name in both is a defect).
    let listed =
        |id: &str| waivers.iter().any(|x| x.id == id) || known_false.iter().any(|x| x.id == id);
    for k in known_false {
        if waivers.iter().any(|x| x.id == k.id) {
            problems.push(format!(
                "`{}` is on both KNOWN_FALSE and WAIVERS: one provenance per name",
                k.id
            ));
        }
    }

    for f in files {
        let status = extract_status_keyword(f.text);
        let ex = examine(f.folder, f.name, f.text, status, w);
        let id = rfc_id(f.name);
        let on_list = listed(&id) && f.folder == Folder::Done;

        if ex.required {
            report.required += 1;
        }
        if ex.evidenced() {
            report.evidenced += 1;
            for c in &ex.citations {
                report.by_kind[kind_index(c.kind())] += 1;
            }
            for c in &ex.retired {
                report.retired.push(format!("{id} {c}"));
            }
        }
        // A listed RFC's *missing* evidence is exempt (its false status is what is being kept
        // visible); a citation that does not resolve is a defect wherever it is written.
        let missing_only = ex.required && !ex.declared;
        if !(on_list && missing_only) {
            for p in &ex.problems {
                problems.push(format!("{}: {p}", f.name));
            }
        }
        if f.folder == Folder::Done
            && is_implemented(status)
            && !ex.required
            && !ex.declared
            && !on_list
        {
            report.uncovered_pre += 1;
        }
    }

    // Each listed name must name a `done/` RFC that is still `Implemented*` and still carries no
    // resolving evidence -- "a waiver is not a place to park a name".
    let mut check_listed = |id: &str, kind: &str, out: &mut Vec<String>| {
        let hit = files
            .iter()
            .find(|f| f.folder == Folder::Done && rfc_id(f.name) == id);
        match hit {
            None => problems.push(format!(
                "{kind} `{id}` names no RFC in rfcs/done/: a {kind} is not a place to park a name"
            )),
            Some(f) => {
                let status = extract_status_keyword(f.text);
                let ex = examine(f.folder, f.name, f.text, status, w);
                if !is_implemented(status) {
                    problems.push(format!(
                        "{kind} `{id}`: {} is no longer `Implemented` (it says {}): retire the entry",
                        f.name,
                        status.unwrap_or("nothing")
                    ));
                } else if ex.evidenced() {
                    problems.push(format!(
                        "{kind} `{id}`: {} now carries resolving evidence: retire the entry",
                        f.name
                    ));
                } else {
                    out.push(id.to_string());
                }
            }
        }
    };
    let mut kf = Vec::new();
    for k in known_false {
        check_listed(k.id, "KNOWN_FALSE entry", &mut kf);
    }
    let mut wv = Vec::new();
    for x in waivers {
        check_listed(x.id, "waiver", &mut wv);
    }
    report.known_false = kf;
    report.waived = wv;

    if problems.is_empty() {
        Ok(report)
    } else {
        Err(problems)
    }
}

/// The one PASS line -- **its wording is a requirement, not polish** (R4). It states what the check
/// does not cover, every run, in words.
pub fn render_pass(r: &Report) -> String {
    let kinds = format!(
        "by kind: syscall {}, marker {}, file {}, test {}, evidence {} -- `test:` is the weakest; `evidence:` is a line of a promoted log, \
         `marker:` a line of a file the next test-all rewrites, and so is refused in an `Implemented` RFC; \
         every `evidence:` citation's log ran a profile the tree still owns",
        r.by_kind[0], r.by_kind[1], r.by_kind[2], r.by_kind[3], r.by_kind[4]
    );
    let required = if r.required == 0 {
        "0 RFCs are REQUIRED to carry evidence yet (no RFC from 0.45 on is `Implemented`), so \
         this check enforces nothing yet -- it is the mechanism, not coverage"
            .to_string()
    } else {
        format!(
            "{} RFC(s) are REQUIRED to carry evidence (0.45 onward, `Implemented`)",
            r.required
        )
    };
    let kf = if r.known_false.is_empty() {
        "0 known-false statuses".to_string()
    } else {
        format!(
            "{} known-false status(es) reported by name -- their disposition is the owner's pending \
             lifecycle decision, and their status lines are not touched: {}",
            r.known_false.len(),
            r.known_false.join(", ")
        )
    };
    let retired = if r.retired.is_empty() {
        "0 citations of a retired call".to_string()
    } else {
        format!(
            "{} citation(s) of a call that is retired -- accepted, because an `Implemented` RFC may say what was true when it was released, and this evidence speaks of the past: {}",
            r.retired.len(),
            r.retired.join(", ")
        )
    };
    let wv = if r.waived.is_empty() {
        "0 waivers".to_string()
    } else {
        format!("{} waiver(s): {}", r.waived.len(), r.waived.join(", "))
    };
    format!(
        "{NAME}: PASS ({} RFC(s) evidenced -- their citations RESOLVE ({kinds}), which is not a \
         guarantee the mechanism is sufficient; {required}; {} done RFC(s) from before 0.45 declare \
         no evidence and are NOT covered by this check; {retired}; {kf}; {wv})",
        r.evidenced, r.uncovered_pre
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    #[derive(Default)]
    struct Fake {
        declared: Vec<&'static str>,
        undispatched: Vec<&'static str>,
        /// The names of the calls that are gone (the `retired` list).
        retired: Vec<&'static str>,
        markers: BTreeMap<&'static str, &'static str>,
        files: BTreeMap<&'static str, &'static str>,
        /// `(rfc, name) -> the promoted log's text` (RFC-0.56-002 D6).
        promoted: BTreeMap<(&'static str, &'static str), &'static str>,
        /// `(rfc, name) -> the profile its provenance says it ran`; absent means the provenance names `name` itself, as every real one does.
        profile_of: BTreeMap<(&'static str, &'static str), &'static str>,
        /// The names the tree owns (RFC-0.56-006 criterion 12).
        owned: BTreeSet<&'static str>,
    }

    impl World for Fake {
        fn promoted_profile(&self, rfc: &str, name: &str) -> PromotedProfile {
            let p = self
                .profile_of
                .iter()
                .find(|((r, n), _)| *r == rfc && *n == name)
                .map(|(_, p)| *p)
                .unwrap_or("");
            let profile = if p.is_empty() { name } else { p };
            if self.owned.contains(profile) {
                PromotedProfile::Live(profile.into())
            } else {
                PromotedProfile::Gone(profile.into())
            }
        }
        fn promoted_log(&self, rfc: &str, name: &str) -> Option<String> {
            self.promoted
                .iter()
                .find(|((r, n), _)| *r == rfc && *n == name)
                .map(|(_, t)| t.to_string())
        }
        fn syscall(&self, name: &str) -> SyscallState {
            if !self.declared.contains(&name) {
                if self.retired.contains(&name) {
                    SyscallState::Retired
                } else {
                    SyscallState::Undeclared
                }
            } else if self.undispatched.contains(&name) {
                SyscallState::Undispatched
            } else {
                SyscallState::Dispatched
            }
        }
        fn profile_markers(&self, p: &str) -> Option<String> {
            self.markers.get(p).map(|s| s.to_string())
        }
        fn file_size(&self, rel: &str) -> Option<u64> {
            if !safe_rel(rel) {
                return None;
            }
            self.files.get(rel).map(|s| s.len() as u64)
        }
        fn read(&self, rel: &str) -> Option<String> {
            if !safe_rel(rel) {
                return None;
            }
            self.files.get(rel).map(|s| s.to_string())
        }
    }

    fn world() -> Fake {
        let mut w = Fake {
            declared: vec!["CapInstall", "CapMint", "TaskKill"],
            undispatched: vec!["TaskKill"],
            ..Default::default()
        };
        w.markers
            .insert("policy", "NEG:POLICY:A:PASS\nNEG:POLICY:B:PASS\n");
        w.files.insert("docs/x.md", "text");
        w.files.insert("docs/empty.md", "");
        w.files.insert(
            "crates/a/src/lib.rs",
            "#[test]\nfn is_a_test() {}\n\nfn helper() {}\n\n#[test]\n#[ignore]\nfn also_a_test() {}\n\n#[test]\n\nfn blank_between() {}\n",
        );
        w
    }

    fn rfc(status: &str, extra: &str) -> String {
        format!("# RFC\n\n**Status:** {status}\n**Milestone:** 0.45\n{extra}\n---\n\n## Body\n")
    }

    // ── identity ──────────────────────────────────────────────────────────────

    #[test]
    fn ids_and_milestones_are_read_numerically() {
        assert_eq!(rfc_id("RFC-0.45-003-an-implemented.md"), "RFC-0.45-003");
        assert_eq!(rfc_id("RFC-v0.7.3-001-networking.md"), "RFC-v0.7.3-001");
        assert_eq!(rfc_id("056-cap-broker.md"), "056");
        assert_eq!(milestone("RFC-0.45-003-x.md"), Some((0, 45)));
        assert_eq!(milestone("RFC-0.9-001-x.md"), Some((0, 9)));
        assert_eq!(milestone("RFC-v0.7.3-001-x.md"), None);
        assert_eq!(milestone("056-x.md"), None);
        // Numeric, not lexical: 0.9 is before 0.45, and 0.100 is after it.
        assert!(milestone("RFC-0.9-001-x.md").unwrap() < FIRST_REQUIRED);
        assert!(milestone("RFC-0.100-001-x.md").unwrap() >= FIRST_REQUIRED);
        assert!(milestone("RFC-1.0-001-x.md").unwrap() >= FIRST_REQUIRED);
    }

    #[test]
    fn who_must_carry_evidence() {
        let imp = Some("Implemented");
        assert!(is_required(Folder::Done, "RFC-0.45-001-x.md", imp));
        assert!(is_required(
            Folder::Done,
            "RFC-0.46-001-x.md",
            Some("Implemented-with-Errata")
        ));
        assert!(
            !is_required(Folder::Done, "RFC-0.44-001-x.md", imp),
            "before 0.45"
        );
        assert!(
            !is_required(Folder::Done, "056-x.md", imp),
            "pre-0.45 by construction"
        );
        assert!(!is_required(
            Folder::Accepted,
            "RFC-0.45-001-x.md",
            Some("Accepted")
        ));
        assert!(!is_required(
            Folder::Proposed,
            "RFC-0.45-001-x.md",
            Some("Proposed")
        ));
        assert!(!is_required(
            Folder::Done,
            "RFC-0.45-001-x.md",
            Some("Superseded")
        ));
        assert!(!is_required(
            Folder::Done,
            "RFC-0.45-001-x.md",
            Some("Withdrawn")
        ));
        assert!(!is_required(
            Folder::Done,
            "RFC-0.45-001-x.md",
            Some("Closed")
        ));
    }

    // ── parsing ───────────────────────────────────────────────────────────────

    #[test]
    fn the_four_kinds_parse() {
        let cs = parse_citations(
            "syscall:CapInstall, marker:policy:NEG:POLICY:GRANT_INSTALLS_USABLE_CAP:PASS, \
             file:docs/x.md, test:crates/a/src/lib.rs::is_a_test",
        )
        .unwrap();
        assert_eq!(cs.len(), 4);
        assert_eq!(cs[0], Citation::Syscall("CapInstall".into()));
        assert_eq!(
            cs[1],
            Citation::Marker {
                profile: "policy".into(),
                marker: "NEG:POLICY:GRANT_INSTALLS_USABLE_CAP:PASS".into()
            }
        );
        assert_eq!(cs[2].kind(), Kind::File);
        assert_eq!(cs[3].kind(), Kind::Test);
        // Round-trips.
        assert_eq!(
            cs[1].render(),
            "marker:policy:NEG:POLICY:GRANT_INSTALLS_USABLE_CAP:PASS"
        );
    }

    #[test]
    fn backticks_are_tolerated_and_every_malformed_citation_is_named() {
        assert!(parse_citations("`syscall:CapInstall`, `file:docs/x.md`").is_ok());
        let bad =
            parse_citations("syscall:CapInstall, nonsense, widget:x, file:, marker:policy, test:x")
                .unwrap_err();
        assert_eq!(bad.len(), 5, "{bad:#?}");
        assert!(bad.iter().any(|b| b.contains("nonsense")));
        assert!(
            bad.iter()
                .any(|b| b.contains("unknown citation kind `widget`"))
        );
        assert!(bad.iter().any(|b| b.contains("empty value")));
        assert!(bad.iter().any(|b| b.contains("marker:<profile>:<MARKER>")));
        assert!(bad.iter().any(|b| b.contains("test:<path>::<fn_name>")));
        assert!(parse_citations("").is_err());
        assert!(
            parse_citations("syscall:CapInstall,").is_err(),
            "a stray comma is a defect"
        );
        assert!(
            parse_citations("syscall:capinstall").is_err(),
            "a variant name is capitalised"
        );
    }

    #[test]
    fn only_the_header_block_is_read() {
        let in_header =
            "# R\n\n**Status:** Implemented\n**Evidence:** file:docs/x.md\n\n---\n\nbody\n";
        assert_eq!(
            evidence_field(in_header).unwrap(),
            Some("file:docs/x.md".into())
        );
        let in_body = "# R\n\n**Status:** Implemented\n\n---\n\n**Evidence:** file:docs/x.md\n";
        assert_eq!(
            evidence_field(in_body).unwrap(),
            None,
            "after `---` is the body"
        );
        let after_heading =
            "# R\n\n**Status:** Implemented\n## Evidence\n**Evidence:** file:docs/x.md\n";
        assert_eq!(
            evidence_field(after_heading).unwrap(),
            None,
            "after `## ` is the body"
        );
        let twice = "# R\n**Evidence:** file:a\n**Evidence:** file:b\n---\n";
        assert!(evidence_field(twice).is_err());
    }

    // ── resolution: one test per kind, each in both directions ────────────────

    #[test]
    fn syscall_resolves_only_when_declared_and_dispatched() {
        let w = world();
        assert!(resolve(&Citation::Syscall("CapMint".into()), &w).is_ok());
        // The live control -- RFC 056's own case: declared, undispatched, so red.
        let e = resolve(&Citation::Syscall("TaskKill".into()), &w).unwrap_err();
        assert!(
            e.contains("undispatched") && e.contains("UnknownSyscall"),
            "{e}"
        );
        let e = resolve(&Citation::Syscall("NoSuch".into()), &w).unwrap_err();
        assert!(e.contains("no `SyscallNumber::NoSuch`"), "{e}");
    }

    #[test]
    fn marker_resolves_only_against_a_committed_rendering() {
        let w = world();
        let m = |p: &str, k: &str| Citation::Marker {
            profile: p.into(),
            marker: k.into(),
        };
        assert!(resolve(&m("policy", "NEG:POLICY:A:PASS"), &w).is_ok());
        let e = resolve(&m("policy", "NEG:POLICY:ZZZ:PASS"), &w).unwrap_err();
        assert!(e.contains("is not a line of"), "{e}");
        // A prefix of a line is not the line.
        assert!(resolve(&m("policy", "NEG:POLICY:A"), &w).is_err());
        let e = resolve(&m("no-such-profile", "X"), &w).unwrap_err();
        assert!(
            e.contains("no committed") && e.contains("ungated marker is not evidence"),
            "{e}"
        );
        // A profile name cannot walk out of the artefacts directory.
        assert!(
            resolve(
                &m("../policy", "NEG:POLICY:A:PASS"),
                &FsWorld::load(Path::new("."))
            )
            .is_err()
        );
    }

    #[test]
    fn a_gated_marker_with_trailing_whitespace_says_it_cannot_be_cited_rather_than_that_it_is_absent()
     {
        let mut w = world();
        w.markers.insert("net", "found at slot \nmagic=0x1\n");
        let m = |k: &str| Citation::Marker {
            profile: "net".into(),
            marker: k.into(),
        };
        // The trimmed citation (as `parse_citations` hands it over) matches only after trimming.
        let e = resolve(&m("found at slot"), &w).unwrap_err();
        assert!(
            e.contains("cannot be cited")
                && e.contains("trailing")
                && e.contains("\"found at slot \""),
            "{e}"
        );
        assert!(!e.contains("is not a line of"), "{e}");
        // Controls: a line without whitespace resolves; a marker that is really absent still
        // says so.
        assert!(resolve(&m("magic=0x1"), &w).is_ok());
        assert!(
            resolve(&m("nothing like it"), &w)
                .unwrap_err()
                .contains("is not a line of")
        );
    }

    #[test]
    fn file_resolves_only_when_a_nonempty_file_inside_the_repo() {
        let w = world();
        assert!(resolve(&Citation::File("docs/x.md".into()), &w).is_ok());
        assert!(
            resolve(&Citation::File("docs/none.md".into()), &w)
                .unwrap_err()
                .contains("not a file")
        );
        assert!(
            resolve(&Citation::File("docs/empty.md".into()), &w)
                .unwrap_err()
                .contains("empty")
        );
        assert!(resolve(&Citation::File("../etc/passwd".into()), &w).is_err());
        assert!(resolve(&Citation::File("/etc/passwd".into()), &w).is_err());
    }

    /// The real filesystem world, against a real directory: a citation cannot name a file that
    /// exists but lies **outside** the repository root. (The fake world cannot show this -- its
    /// map simply lacks the path -- so this is the test that holds `safe_rel` to account.)
    #[test]
    fn the_real_world_will_not_resolve_a_file_outside_its_root() {
        let base = std::env::temp_dir().join(format!("fjell-rfc-evidence-{}", std::process::id()));
        let root = base.join("repo");
        std::fs::create_dir_all(root.join("docs")).unwrap();
        std::fs::write(root.join("docs/inside.md"), "inside").unwrap();
        std::fs::write(base.join("outside.md"), "outside").unwrap();
        let w = FsWorld::load(&root);
        // Control: a file inside resolves; the outside file exists on disk.
        assert!(resolve(&Citation::File("docs/inside.md".into()), &w).is_ok());
        assert!(
            base.join("outside.md").is_file(),
            "control: the outside file exists"
        );
        for escape in ["../outside.md", "docs/../../outside.md"] {
            assert!(
                resolve(&Citation::File(escape.into()), &w).is_err(),
                "{escape}"
            );
            assert!(
                resolve(
                    &Citation::Test {
                        path: escape.into(),
                        name: "x".into()
                    },
                    &w
                )
                .is_err(),
                "{escape}"
            );
        }
        let abs = base.join("outside.md").to_string_lossy().into_owned();
        assert!(
            resolve(&Citation::File(abs), &w).is_err(),
            "an absolute path is refused"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn test_resolves_only_a_fn_directly_under_a_test_attribute() {
        let w = world();
        let t = |n: &str| Citation::Test {
            path: "crates/a/src/lib.rs".into(),
            name: n.into(),
        };
        assert!(resolve(&t("is_a_test"), &w).is_ok());
        assert!(
            resolve(&t("also_a_test"), &w).is_ok(),
            "other attributes may sit between"
        );
        assert!(
            resolve(&t("helper"), &w)
                .unwrap_err()
                .contains("directly under a `#[test]`"),
            "a fn that is not a test"
        );
        assert!(
            resolve(&t("blank_between"), &w).is_err(),
            "a blank line breaks the run"
        );
        assert!(resolve(&t("not_there"), &w).is_err());
        assert!(
            resolve(
                &Citation::Test {
                    path: "crates/none.rs".into(),
                    name: "x".into()
                },
                &w
            )
            .is_err()
        );
        // The name must be the whole identifier.
        assert!(resolve(&t("is_a"), &w).is_err());
    }

    // ── one RFC ───────────────────────────────────────────────────────────────

    #[test]
    fn an_implemented_0_45_rfc_with_no_field_is_refused_and_told_where_the_check_looks() {
        let w = world();
        let text = rfc("Implemented", "");
        let ex = examine(
            Folder::Done,
            "RFC-0.45-001-x.md",
            &text,
            Some("Implemented"),
            &w,
        );
        assert!(ex.required && !ex.declared && !ex.evidenced());
        assert_eq!(ex.problems.len(), 1);
        assert!(
            ex.problems[0].contains("header block") && ex.problems[0].contains("**Evidence:**")
        );
    }

    #[test]
    fn the_same_rfc_with_resolving_evidence_passes() {
        let w = world();
        let text = rfc(
            "Implemented",
            "**Evidence:** syscall:CapMint, file:docs/x.md",
        );
        let ex = examine(
            Folder::Done,
            "RFC-0.45-001-x.md",
            &text,
            Some("Implemented"),
            &w,
        );
        assert!(ex.evidenced(), "{:#?}", ex.problems);
    }

    #[test]
    fn rfc_056s_exact_case_is_red_while_the_syscall_is_undispatched() {
        // The live control (R5): an `Implemented` RFC citing a declared-but-undispatched syscall.
        let w = world();
        let text = rfc("Implemented", "**Evidence:** syscall:TaskKill");
        let ex = examine(
            Folder::Done,
            "RFC-0.45-009-x.md",
            &text,
            Some("Implemented"),
            &w,
        );
        assert!(!ex.evidenced());
        assert!(
            ex.problems[0].contains("undispatched"),
            "{:#?}",
            ex.problems
        );
    }

    /// A call that is gone (RFC-0.57-012, the review of 2027-01-02): `CapDelete` is in the `retired` list and not declared.
    fn world_with_a_retired_call() -> Fake {
        let mut w = world();
        w.retired = vec!["CapDelete"];
        w
    }

    /// The released RFC that cites `syscall:CapDelete` (RFC-0.47-001 is one) is accepted -- and said so in the PASS line.
    #[test]
    fn an_implemented_rfc_may_cite_a_retired_call_and_the_line_says_so() {
        let w = world_with_a_retired_call();
        let text = rfc(
            "Implemented",
            "**Evidence:** syscall:CapDelete, syscall:CapMint",
        );
        let ex = examine(
            Folder::Done,
            "RFC-0.47-001-x.md",
            &text,
            Some("Implemented"),
            &w,
        );
        assert!(ex.evidenced(), "{:#?}", ex.problems);
        assert_eq!(ex.retired, vec!["syscall:CapDelete".to_string()]);
        let mut t = BTreeMap::new();
        t.insert("RFC-0.47-001-x.md", text);
        let line = render_pass(&judge(&files_of(&t), &w, &[], &[]).unwrap());
        assert!(
            line.contains("1 citation(s) of a call that is retired")
                && line.contains("RFC-0.47-001 syscall:CapDelete")
                && line.contains("speaks of the past"),
            "{line}"
        );
        // And a tree with none says that, so the clause is never silently absent.
        let mut t = BTreeMap::new();
        t.insert(
            "RFC-0.47-001-x.md",
            rfc("Implemented", "**Evidence:** syscall:CapMint"),
        );
        let line = render_pass(&judge(&files_of(&t), &w, &[], &[]).unwrap());
        assert!(line.contains("0 citations of a retired call"), "{line}");
    }

    /// An RFC that is not finished cannot rest on a call that is gone.
    #[test]
    fn an_accepted_rfc_may_not_cite_a_retired_call() {
        let w = world_with_a_retired_call();
        let text = rfc("Accepted", "**Evidence:** syscall:CapDelete");
        let ex = examine(
            Folder::Accepted,
            "RFC-0.57-001-x.md",
            &text,
            Some("Accepted"),
            &w,
        );
        assert_eq!(ex.problems.len(), 1, "{:#?}", ex.problems);
        assert!(
            ex.problems[0].contains("`CapDelete` is a retired call")
                && ex.problems[0].contains("only an RFC that says `Implemented`"),
            "{:#?}",
            ex.problems
        );
        assert!(ex.retired.is_empty());
        // And it cannot become `Implemented` with it: the call is gone before the RFC is released.
        let p = promotion_problems("RFC-0.57-002-x.md", &text, &w);
        assert_eq!(p.len(), 1, "{p:#?}");
        assert!(
            p[0].contains("`syscall:CapDelete`: this call is retired"),
            "{p:#?}"
        );
    }

    /// A name that is in neither list is refused, for an `Implemented` RFC too: a misspelled name must not pass because retired ones do.
    #[test]
    fn a_name_in_neither_list_is_still_refused() {
        let w = world_with_a_retired_call();
        let text = rfc("Implemented", "**Evidence:** syscall:CapDelet");
        let ex = examine(
            Folder::Done,
            "RFC-0.47-002-x.md",
            &text,
            Some("Implemented"),
            &w,
        );
        assert!(!ex.evidenced());
        assert!(
            ex.problems[0].contains("no `SyscallNumber::CapDelet` is declared")
                && ex.problems[0].contains("not in the `retired` list"),
            "{:#?}",
            ex.problems
        );
    }

    #[test]
    fn a_dangling_citation_is_a_defect_wherever_it_is_written() {
        let w = world();
        // An old RFC, an accepted one: not required, but a citation they do carry must resolve.
        for (folder, name) in [
            (Folder::Done, "056-x.md"),
            (Folder::Accepted, "RFC-0.45-001-x.md"),
            (Folder::Proposed, "RFC-0.46-001-x.md"),
        ] {
            let text = rfc("Accepted", "**Evidence:** file:docs/none.md");
            let ex = examine(folder, name, &text, Some("Accepted"), &w);
            assert!(!ex.required);
            assert_eq!(ex.problems.len(), 1, "{name}: {:#?}", ex.problems);
        }
    }

    #[test]
    fn promotion_asks_the_gates_own_question() {
        let w = world();
        // An accepted RFC about to become Implemented, with no field: refused.
        let none = rfc("Accepted", "");
        assert_eq!(promotion_problems("RFC-0.45-002-x.md", &none, &w).len(), 1);
        // With evidence that resolves: may move.
        let ok = rfc("Accepted", "**Evidence:** syscall:CapMint");
        assert!(promotion_problems("RFC-0.45-002-x.md", &ok, &w).is_empty());
        // With evidence that does not: refused, by the same resolution.
        let bad = rfc("Accepted", "**Evidence:** syscall:TaskKill");
        assert_eq!(promotion_problems("RFC-0.45-002-x.md", &bad, &w).len(), 1);
        // A pre-0.45 milestone is not asked for evidence.
        assert!(promotion_problems("RFC-0.44-002-x.md", &none, &w).is_empty());
    }

    // ── the whole tree: counts, lists, and the line's wording ─────────────────

    fn texts() -> BTreeMap<&'static str, String> {
        let mut t = BTreeMap::new();
        t.insert("RFC-0.46-001-new.md", rfc("Implemented", "**Evidence:** syscall:CapMint, file:docs/x.md, test:crates/a/src/lib.rs::is_a_test"));
        t.insert("RFC-0.44-001-old.md", rfc("Implemented", ""));
        t.insert("RFC-0.44-002-old.md", rfc("Implemented-with-Errata", ""));
        t.insert("RFC-v0.7.3-001-bad.md", rfc("Implemented (v0.7.2)", ""));
        t.insert("RFC-v0.7.3-002-bad.md", rfc("Implemented (v0.7.1)", ""));
        t.insert("RFC-0.46-002-acc.md", rfc("Accepted", ""));
        t
    }

    fn files_of<'a>(t: &'a BTreeMap<&'static str, String>) -> Vec<RfcFile<'a>> {
        t.iter()
            .map(|(n, text)| {
                let folder = if n.contains("-acc") {
                    Folder::Accepted
                } else {
                    Folder::Done
                };
                RfcFile {
                    folder,
                    name: n,
                    text,
                }
            })
            .collect()
    }

    const KF: &[KnownFalse] = &[
        KnownFalse {
            id: "RFC-v0.7.3-001",
            reason: "r1",
        },
        KnownFalse {
            id: "RFC-v0.7.3-002",
            reason: "r2",
        },
    ];

    #[test]
    fn the_tree_is_judged_and_counted_by_kind() {
        let w = world();
        let t = texts();
        let r = judge(&files_of(&t), &w, &[], KF).unwrap();
        assert_eq!(r.required, 1);
        assert_eq!(r.evidenced, 1);
        assert_eq!(
            r.by_kind,
            [1, 0, 1, 1, 0],
            "syscall, marker, file, test, evidence"
        );
        assert_eq!(
            r.uncovered_pre, 2,
            "the two 0.44 RFCs; the two known-false are not double-counted"
        );
        assert_eq!(r.known_false, ["RFC-v0.7.3-001", "RFC-v0.7.3-002"]);
        assert!(r.waived.is_empty());
    }

    #[test]
    fn the_pass_line_states_its_limits_in_words() {
        let w = world();
        let t = texts();
        let line = render_pass(&judge(&files_of(&t), &w, &[], KF).unwrap());
        for needle in [
            "rfc-evidence: PASS",
            "1 RFC(s) evidenced",
            "RESOLVE",
            "not a guarantee the mechanism is sufficient",
            "by kind: syscall 1, marker 0, file 1, test 1",
            "`test:` is the weakest",
            "1 RFC(s) are REQUIRED",
            "2 done RFC(s) from before 0.45 declare no evidence and are NOT covered by this check",
            "2 known-false status(es) reported by name",
            "the owner's pending lifecycle decision",
            "status lines are not touched",
            "RFC-v0.7.3-001, RFC-v0.7.3-002",
            "0 waivers",
        ] {
            assert!(line.contains(needle), "missing `{needle}` in: {line}");
        }
    }

    #[test]
    fn zero_required_is_printed_as_zero_and_says_it_enforces_nothing() {
        let w = world();
        let mut t = texts();
        t.remove("RFC-0.46-001-new.md");
        let line = render_pass(&judge(&files_of(&t), &w, &[], KF).unwrap());
        assert!(line.contains("0 RFC(s) evidenced"), "{line}");
        assert!(
            line.contains("0 RFCs are REQUIRED to carry evidence yet"),
            "{line}"
        );
        assert!(line.contains("enforces nothing yet"), "{line}");
        assert!(line.contains("it is the mechanism, not coverage"), "{line}");
    }

    #[test]
    fn a_required_rfc_with_no_field_fails_the_tree() {
        let w = world();
        let mut t = texts();
        t.insert("RFC-0.46-003-newer.md", rfc("Implemented", ""));
        let e = judge(&files_of(&t), &w, &[], KF).unwrap_err();
        assert_eq!(e.len(), 1, "{e:#?}");
        assert!(e[0].starts_with("RFC-0.46-003-newer.md:"), "{e:#?}");
    }

    #[test]
    fn the_known_false_entries_are_exempt_from_the_field_but_not_from_resolution() {
        let w = world();
        let mut t = texts();
        // A listed RFC that now *cites* something dangling: that is still a defect.
        t.insert(
            "RFC-v0.7.3-001-bad.md",
            rfc("Implemented (v0.7.2)", "**Evidence:** file:docs/none.md"),
        );
        let e = judge(&files_of(&t), &w, &[], KF).unwrap_err();
        assert!(e.iter().any(|p| p.contains("docs/none.md")), "{e:#?}");
    }

    #[test]
    fn a_list_entry_for_an_rfc_that_does_not_exist_is_a_failure() {
        let w = world();
        let t = texts();
        let kf = [KnownFalse {
            id: "RFC-v0.9.9-999",
            reason: "x",
        }];
        let e = judge(&files_of(&t), &w, &[], &kf).unwrap_err();
        assert!(
            e.iter().any(|p| p.contains("names no RFC in rfcs/done/")
                && p.contains("not a place to park a name")),
            "{e:#?}"
        );
        let wv = [Waiver {
            id: "RFC-v0.9.9-999",
            reason: "x",
        }];
        assert!(judge(&files_of(&t), &w, &wv, KF).is_err());
    }

    #[test]
    fn a_list_entry_whose_rfc_now_carries_resolving_evidence_must_be_retired() {
        let w = world();
        let mut t = texts();
        t.insert(
            "RFC-v0.7.3-001-bad.md",
            rfc("Implemented (v0.7.2)", "**Evidence:** file:docs/x.md"),
        );
        let e = judge(&files_of(&t), &w, &[], KF).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("now carries resolving evidence: retire the entry")),
            "{e:#?}"
        );
    }

    #[test]
    fn a_list_entry_whose_rfc_is_no_longer_implemented_must_be_retired() {
        let w = world();
        let mut t = texts();
        // The owner resolved the lifecycle question: the status line changed.
        t.insert("RFC-v0.7.3-001-bad.md", rfc("Withdrawn", ""));
        let e = judge(&files_of(&t), &w, &[], KF).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("no longer `Implemented`") && p.contains("retire the entry")),
            "{e:#?}"
        );
    }

    #[test]
    fn a_name_on_both_lists_is_refused() {
        let w = world();
        let t = texts();
        let wv = [Waiver {
            id: "RFC-v0.7.3-001",
            reason: "x",
        }];
        let e = judge(&files_of(&t), &w, &wv, KF).unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("on both KNOWN_FALSE and WAIVERS")),
            "{e:#?}"
        );
    }

    #[test]
    fn a_waiver_exempts_a_required_rfc_and_is_printed() {
        let w = world();
        let mut t = texts();
        t.insert("RFC-0.46-003-newer.md", rfc("Implemented", ""));
        let wv = [Waiver {
            id: "RFC-0.46-003",
            reason: "x",
        }];
        let r = judge(&files_of(&t), &w, &wv, KF).unwrap();
        assert_eq!(r.waived, ["RFC-0.46-003"]);
        assert!(render_pass(&r).contains("1 waiver(s): RFC-0.46-003"));
    }

    #[test]
    fn the_shipped_lists_name_exactly_the_two_known_cases_and_no_waiver() {
        let ids: BTreeSet<&str> = KNOWN_FALSE.iter().map(|k| k.id).collect();
        assert_eq!(
            ids,
            ["RFC-v0.7.3-001", "RFC-v0.7.3-002"]
                .into_iter()
                .collect::<BTreeSet<_>>()
        );
        assert!(WAIVERS.is_empty());
        for k in KNOWN_FALSE {
            assert!(!k.reason.is_empty());
        }
    }

    // ── RFC-0.56-002 D6: `evidence:<rfc-id>/<name>:<LINE>` ───────────────────────────────────────────────────────────────────────

    const PROMOTED: &str =
        "boot line\nM6: boot-control: selected mirror A (generation 3)\r\ntrailing   \nother\n";

    fn ev(line: &str) -> Citation {
        Citation::Evidence {
            rfc: "RFC-0.99-001".into(),
            name: "the-log".into(),
            line: line.into(),
        }
    }
    fn with_promoted() -> Fake {
        let mut w = Fake::default();
        w.promoted.insert(("RFC-0.99-001", "the-log"), PROMOTED);
        w.owned.insert("the-log");
        w
    }

    #[test]
    fn the_evidence_kind_parses_keeps_the_whole_line_and_round_trips() {
        let c = parse_citation(
            "evidence:RFC-0.55-001/boot-control:M6: boot-control: selected mirror A (generation 3)",
        )
        .unwrap();
        assert_eq!(
            c,
            Citation::Evidence {
                rfc: "RFC-0.55-001".into(),
                name: "boot-control".into(),
                line: "M6: boot-control: selected mirror A (generation 3)".into()
            }
        );
        assert_eq!(c.kind(), Kind::Evidence);
        assert_eq!(parse_citation(&c.render()).unwrap(), c);
        // each malformed shape is named, none is a skip: no directory, no name, no line, a path that leaves the directory
        for bad in [
            "evidence:the-log:line",
            "evidence:RFC-1/the-log",
            "evidence:RFC-1/the-log:",
            "evidence:RFC-1/the-log:   ",
            "evidence:../RFC-1/the-log:x",
            "evidence:RFC-1/../the-log:x",
            "evidence:RFC-1/sub/the-log:x",
            "evidence:/the-log:x",
            "evidence:RFC-1/.hidden:x",
        ] {
            let e = parse_citation(bad).unwrap_err();
            assert!(e.contains("an evidence citation is"), "{bad}: {e}");
        }
    }

    /// **The full-line rule, exactly as `marker:` has it** (trap 6): the whole line resolves; a prefix, a suffix and a substring do not; and a
    /// line a console ended with `\r\n` is still citable without the `\r`.
    #[test]
    fn an_evidence_citation_resolves_by_exact_full_line_and_by_nothing_weaker() {
        let w = with_promoted();
        assert!(
            resolve(
                &ev("M6: boot-control: selected mirror A (generation 3)"),
                &w
            )
            .is_ok()
        );
        assert!(resolve(&ev("boot line"), &w).is_ok());
        for weaker in [
            "M6: boot-control: selected mirror A",
            "boot-control: selected mirror A (generation 3)",
            "selected mirror A (generation 3)",
            "M6: boot-control: selected mirror A (generation 3) ",
            "other lines",
        ] {
            let e = resolve(&ev(weaker), &w);
            assert!(e.is_err(), "{weaker:?} must not resolve");
        }
        let e = resolve(&ev("M6: boot-control: selected mirror A"), &w).unwrap_err();
        assert!(e.contains("no prefix, no substring"), "{e}");
        // a line with trailing whitespace is there and cannot be cited -- said, not "absent"
        let e = resolve(&ev("trailing"), &w).unwrap_err();
        assert!(
            e.contains("cannot be cited") && e.contains("trailing   "),
            "{e}"
        );
    }

    #[test]
    fn a_log_that_was_never_promoted_is_named_not_resolved_by_omission() {
        let w = Fake::default();
        let e = resolve(&ev("anything"), &w).unwrap_err();
        assert!(
            e.contains("no promoted log") && e.contains("evidence promote"),
            "{e}"
        );
    }

    /// **The real tree's world reads a promoted log, and nothing outside `tests/evidence`** (what the line here used to say, and the code beneath it did not
    /// test: it asked a world rooted at `.` -- the crate's own folder under `cargo test` -- for a log named `the-log`, which is nowhere, so it failed for *any*
    /// reason). A folder is made with one promoted log, and a `.log` file beside `tests/evidence` and one above it; a path segment that climbs reaches neither.
    #[test]
    fn the_real_world_reads_a_promoted_log_and_nothing_outside_tests_evidence() {
        let root = std::env::temp_dir().join(format!("fjell-rfc-promoted-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("tests/evidence/RFC-0.99-001")).unwrap();
        std::fs::write(
            root.join("tests/evidence/RFC-0.99-001/the-log.log"),
            "inside\n",
        )
        .unwrap();
        std::fs::write(root.join("tests/secret.log"), "outside, one level up\n").unwrap();
        std::fs::write(root.join("secret.log"), "outside, at the root\n").unwrap();
        let fs = FsWorld {
            root: root.clone(),
            surface: Err("not read".into()),
            owned: Err("not read".into()),
        };
        // the control: what is inside is read
        assert_eq!(
            fs.promoted_log("RFC-0.99-001", "the-log").as_deref(),
            Some("inside\n")
        );
        // a segment that climbs, or holds a separator, reads nothing
        for (rfc, name) in [
            ("..", "secret"),
            ("../..", "secret"),
            ("RFC-0.99-001", "../../secret"),
            ("RFC-0.99-001/..", "the-log"),
            (".", "the-log"),
            ("", "the-log"),
            ("RFC-0.99-001", ""),
        ] {
            assert_eq!(fs.promoted_log(rfc, name), None, "{rfc:?} / {name:?}");
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// **Required demonstration 6, as a unit.** A mutation rewrites the live line `(generation 3)` to `(generation 4)` in the profile's
    /// `expected-markers.txt`. The `marker:` citation of that line goes RED -- **and stays RED for an `Accepted` RFC**, which is the
    /// distinction D6 keeps: an RFC still being worked may cite the live file, and the gate says when the file moved under it. The
    /// `evidence:` citation of the same line, against the promoted log, **does not move**.
    #[test]
    fn rewriting_the_live_marker_keeps_a_promoted_citation_resolving_and_still_reddens_the_live_one()
     {
        const LINE: &str = "M6: boot-control: selected mirror A (generation 3)";
        let mut w = with_promoted();
        w.markers.insert(
            "boot-control",
            "M6: boot-control: selected mirror A (generation 3)\n",
        );
        let live = Citation::Marker {
            profile: "boot-control".into(),
            marker: LINE.into(),
        };
        let promoted = ev(LINE);
        assert!(
            resolve(&live, &w).is_ok() && resolve(&promoted, &w).is_ok(),
            "before the mutation both resolve"
        );

        // the mutation: what the next test-all writes
        w.markers.insert(
            "boot-control",
            "M6: boot-control: selected mirror A (generation 4)\n",
        );
        let e = resolve(&live, &w).unwrap_err();
        assert!(
            e.contains("is not a line of") && e.contains("expected-markers.txt"),
            "the live citation is RED: {e}"
        );
        assert!(
            resolve(&promoted, &w).is_ok(),
            "the promoted citation did not move"
        );

        // the same two citations, written the way an RFC writes them, in the two folders
        let accepted = format!(
            "# a\n\n**Status:** Accepted\n**Evidence:** marker:boot-control:{LINE}\n\n## x\n"
        );
        let ex = examine(
            Folder::Accepted,
            "RFC-0.99-002-a.md",
            &accepted,
            Some("Accepted"),
            &w,
        );
        assert!(
            !ex.problems.is_empty(),
            "an Accepted RFC citing the live file is still RED: {:?}",
            ex.problems
        );
        let done = "# d\n\n**Status:** Implemented\n**Evidence:** evidence:RFC-0.99-001/the-log:M6: boot-control: selected mirror A (generation 3)\n\n## x\n";
        let ex = examine(
            Folder::Done,
            "RFC-0.99-003-b.md",
            done,
            Some("Implemented"),
            &w,
        );
        assert!(
            ex.problems.is_empty() && ex.evidenced(),
            "{:?}",
            ex.problems
        );
    }

    // ── RFC-0.56-006: an Implemented RFC's evidence cannot be rewritten by the run it attests ─────────────────────────────────────────────────────

    /// A world where the marker the citations name exists live, so a refusal is the *rule's* and never a failure to resolve.
    fn world_with_markers() -> Fake {
        let mut w = world();
        w.markers
            .insert("policy", "NEG:POLICY:A:PASS\nNEG:POLICY:B:PASS\n");
        w.markers.insert("mmio", "MMIO:ONE\n");
        w
    }
    const TWO_MARKERS: &str =
        "**Evidence:** syscall:CapMint, marker:policy:NEG:POLICY:A:PASS, marker:mmio:MMIO:ONE";

    /// **Criterion 7, the boundary, written first: the status is the whole discriminator.** The same two citations are RED in a `done/` RFC that is
    /// `Implemented` and GREEN in an `accepted/` one -- same text, same world, nothing else differs.
    #[test]
    fn the_same_marker_citation_is_red_when_implemented_and_green_when_accepted() {
        let w = world_with_markers();
        let implemented = examine(
            Folder::Done,
            "RFC-0.45-001-x.md",
            &rfc("Implemented", TWO_MARKERS),
            Some("Implemented"),
            &w,
        );
        assert_eq!(implemented.problems.len(), 2, "{:#?}", implemented.problems);
        let accepted = examine(
            Folder::Accepted,
            "RFC-0.45-001-x.md",
            &rfc("Accepted — accepted 2026-12-23", TWO_MARKERS),
            Some("Accepted"),
            &w,
        );
        assert!(accepted.problems.is_empty(), "{:#?}", accepted.problems);
        assert!(accepted.evidenced());
        // and the proposed folder, whose RFC has not shipped either
        let proposed = examine(
            Folder::Proposed,
            "RFC-0.45-001-x.md",
            &rfc("Proposed", TWO_MARKERS),
            Some("Proposed"),
            &w,
        );
        assert!(proposed.problems.is_empty(), "{:#?}", proposed.problems);
    }

    /// **Criterion 1, RED by name and per citation, the fix printed for each; and `rfc promote`'s own predicate says the same.** Each offending citation
    /// is named (profile and marker text), each carries its own `evidence promote` command with its own profile, and the citation that is not a marker is
    /// not named. `promotion_problems` is the function `rfc promote` calls, so what it refuses and what the gate rejects cannot differ.
    #[test]
    fn promotion_refuses_each_marker_citation_by_name_with_the_command_that_fixes_it() {
        let w = world_with_markers();
        let text = rfc("Accepted", TWO_MARKERS);
        let found = promotion_problems("RFC-0.45-001-x.md", &text, &w);
        assert_eq!(
            found.len(),
            2,
            "one per offending citation, none for the syscall: {found:#?}"
        );
        for (profile, marker) in [("policy", "NEG:POLICY:A:PASS"), ("mmio", "MMIO:ONE")] {
            let m = found
                .iter()
                .find(|m| m.starts_with(&format!("`marker:{profile}:{marker}`")))
                .unwrap_or_else(|| panic!("no refusal naming {profile}/{marker}: {found:#?}"));
            assert!(
                m.contains(&format!(
                    "cargo xtask evidence promote --rfc RFC-0.45-001 --name {profile} --run-dir tests/qemu/artifacts/{profile}/runs/<run-id> --instrumented <none|description>"
                )),
                "{m}"
            );
            assert!(
                m.contains(&format!("evidence:RFC-0.45-001/{profile}:")),
                "{m}"
            );
            assert!(!m.contains("syscall"), "{m}");
        }
        // a marker that does not even resolve is refused ONCE, by the rule: the stale-line message must not be stacked on top of it
        let stale = rfc("Accepted", "**Evidence:** marker:policy:NOT:A:LINE");
        let one = promotion_problems("RFC-0.45-001-x.md", &stale, &w);
        assert_eq!(one.len(), 1, "{one:#?}");
        assert!(
            one[0].contains("may not cite a `marker:`") && !one[0].contains("is not a line of"),
            "{one:#?}"
        );
        // the same RFC with the markers replaced by the promoted citation may move
        let mut w2 = world_with_markers();
        w2.promoted
            .insert(("RFC-0.45-001", "policy"), "NEG:POLICY:A:PASS\n");
        w2.owned.insert("policy");
        let moved = rfc(
            "Accepted",
            "**Evidence:** syscall:CapMint, evidence:RFC-0.45-001/policy:NEG:POLICY:A:PASS",
        );
        assert!(promotion_problems("RFC-0.45-001-x.md", &moved, &w2).is_empty());
    }

    /// The folder is not the discriminator -- the status is (D2). An RFC whose status line says `Implemented` is refused wherever it sits, so a hand edit
    /// that left a released RFC in `accepted/` cannot be the way round the rule; `rfc-status-folder` is what notices the mismatch.
    #[test]
    fn an_implemented_status_is_refused_whatever_folder_the_file_is_in() {
        let w = world_with_markers();
        for folder in [Folder::Done, Folder::Accepted, Folder::Proposed] {
            let ex = examine(
                folder,
                "RFC-0.45-001-x.md",
                &rfc("Implemented", TWO_MARKERS),
                Some("Implemented"),
                &w,
            );
            assert_eq!(ex.problems.len(), 2, "{folder:?}: {:#?}", ex.problems);
        }
    }

    /// The status is **read**, not guessed: `Implemented-with-Errata` is `Implemented*` and is refused; an `Accepted` RFC whose prose says "Implemented" is not,
    /// because the whole tree is judged through `judge`, which reads the status line through the project's vocabulary (E-014's shape is a substring match).
    #[test]
    fn the_status_is_read_through_the_vocabulary_and_not_matched_as_text() {
        let w = world_with_markers();
        fn file(folder: Folder, text: &str) -> RfcFile<'_> {
            RfcFile {
                folder,
                name: "RFC-0.45-001-x.md",
                text,
            }
        }
        let with_errata = rfc("Implemented-with-Errata", TWO_MARKERS);
        let err = judge(&[file(Folder::Done, &with_errata)], &w, &[], &[]).unwrap_err();
        assert_eq!(err.len(), 2, "{err:#?}");
        assert!(
            err.iter()
                .all(|m| m.starts_with("RFC-0.45-001-x.md: `marker:")),
            "{err:#?}"
        );
        // an Accepted RFC that talks about being Implemented, in its status line and out of it
        let talking = rfc(
            "Accepted — will be Implemented in 0.57, not before",
            TWO_MARKERS,
        );
        assert!(judge(&[file(Folder::Accepted, &talking)], &w, &[], &[]).is_ok());
        let body = format!(
            "{}\nThe mechanism is Implemented once the log is promoted.\n",
            rfc("Accepted", TWO_MARKERS)
        );
        assert!(judge(&[file(Folder::Accepted, &body)], &w, &[], &[]).is_ok());
    }

    /// **D5, both ways, over the whole tree's judgement:** a hand edit that puts a `marker:` back into a released RFC turns the gate red naming that RFC; the
    /// same citation in an `accepted/` RFC beside it is green; and a `done/` RFC with no markers is untouched. The by-kind tally shows the marker kind
    /// still exists in the grammar (D2: retired from a status, not from the language).
    #[test]
    fn a_marker_reintroduced_into_a_released_rfc_turns_the_gate_red_and_an_accepted_one_does_not() {
        let mut w = world_with_markers();
        w.promoted
            .insert(("RFC-0.45-002", "policy"), "NEG:POLICY:A:PASS\n");
        w.owned.insert("policy");
        let clean = rfc(
            "Implemented",
            "**Evidence:** evidence:RFC-0.45-002/policy:NEG:POLICY:A:PASS",
        );
        let edited = rfc(
            "Implemented",
            "**Evidence:** marker:policy:NEG:POLICY:A:PASS",
        );
        let accepted = rfc("Accepted", "**Evidence:** marker:policy:NEG:POLICY:A:PASS");
        let tree = |released: &str| -> Result<Report, Vec<String>> {
            let fs = [
                RfcFile {
                    folder: Folder::Done,
                    name: "RFC-0.45-002-x.md",
                    text: released,
                },
                RfcFile {
                    folder: Folder::Accepted,
                    name: "RFC-0.57-001-y.md",
                    text: &accepted,
                },
            ];
            judge(&fs, &w, &[], &[])
        };
        let ok = tree(&clean).unwrap();
        assert_eq!(
            ok.by_kind[kind_index(Kind::Marker)],
            1,
            "the Accepted RFC's marker still counts, and still resolves"
        );
        let err = tree(&edited).unwrap_err();
        assert_eq!(err.len(), 1, "{err:#?}");
        assert!(
            err[0].starts_with("RFC-0.45-002-x.md: `marker:policy:NEG:POLICY:A:PASS`"),
            "{err:#?}"
        );
    }

    /// **Criterion 12, in a fake world:** a promoted log whose provenance names a profile the tree does not own is RED, naming the profile; a live one passes;
    /// a world that cannot say fails rather than passing; and the line must still be a line of the log first (the old failure is not masked by the new one).
    #[test]
    fn a_citation_of_a_log_whose_profile_is_gone_is_red_naming_it() {
        let mut w = with_promoted();
        w.profile_of
            .insert(("RFC-0.99-001", "the-log"), "boot-control");
        // the tree does not own `boot-control` (only `the-log`): deleted, or renamed to `the-log`
        let e = resolve(&ev("boot line"), &w).unwrap_err();
        assert!(
            e.contains("ran profile `boot-control`")
                && e.contains("no profile of that name any more")
                && e.contains("evidence:RFC-0.99-001/the-log:boot line"),
            "{e}"
        );
        w.owned.insert("boot-control");
        assert!(resolve(&ev("boot line"), &w).is_ok());
        // a line that is not there is still the first failure, not the profile
        let missing = resolve(&ev("not a line"), &with_promoted()).unwrap_err();
        assert!(missing.contains("is not a line of"), "{missing}");
        // a world that cannot say (the default) does not resolve by omission
        struct Mute(Fake);
        impl World for Mute {
            fn syscall(&self, n: &str) -> SyscallState {
                self.0.syscall(n)
            }
            fn profile_markers(&self, p: &str) -> Option<String> {
                self.0.profile_markers(p)
            }
            fn file_size(&self, r: &str) -> Option<u64> {
                self.0.file_size(r)
            }
            fn read(&self, r: &str) -> Option<String> {
                self.0.read(r)
            }
            fn promoted_log(&self, a: &str, b: &str) -> Option<String> {
                self.0.promoted_log(a, b)
            }
        }
        let e = resolve(&ev("boot line"), &Mute(with_promoted())).unwrap_err();
        assert!(
            e.contains("could not be established")
                && e.contains("an unanswerable question is not a pass"),
            "{e}"
        );
    }

    fn scratch_tree(tag: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("fjell-rfc-evidence-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in [
            "tests/qemu/profiles",
            "crates/fjell-tools/src",
            "tests/evidence/RFC-0.99-001",
        ] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(
            root.join("tests/qemu/profiles/alpha.toml"),
            "name = \"alpha\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("tests/qemu/profiles/beta.toml"),
            "name = \"beta\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("tests/qemu/profiles/README.md"),
            "not a profile\n",
        )
        .unwrap();
        std::fs::write(
            root.join("crates/fjell-tools/src/test_all.rs"),
            "const SMOKE_PROFILES: &[&str] = &[\"m8\"];\n",
        )
        .unwrap();
        std::fs::write(
            root.join("tests/evidence/RFC-0.99-001/alpha.log"),
            "alpha line\n",
        )
        .unwrap();
        std::fs::write(
            root.join("tests/evidence/RFC-0.99-001/alpha.provenance.txt"),
            "run_id = 1\nprofile = alpha\n",
        )
        .unwrap();
        std::fs::write(
            root.join("tests/evidence/RFC-0.99-001/smoke.log"),
            "smoke line\n",
        )
        .unwrap();
        std::fs::write(
            root.join("tests/evidence/RFC-0.99-001/smoke.provenance.txt"),
            "run_id = 2\nprofile = smoke-m8\n",
        )
        .unwrap();
        root
    }

    /// **Criterion 12 by deleting a profile in a fixture, through the real `FsWorld`:** `alpha` is live and resolves; remove `alpha.toml` and the same citation
    /// goes RED naming `alpha`; a smoke milestone's `smoke-m8` is live because `test-all` runs it; a provenance with no profile line, and no sidecar at all, are
    /// unanswerable and fail. The set is read through `qemu_records`, so a `README.md` in the profile directory is not a profile.
    #[test]
    fn deleting_a_profile_turns_its_promoted_citation_red_through_the_real_world() {
        let root = scratch_tree("del");
        let cite = |name: &str, line: &str| Citation::Evidence {
            rfc: "RFC-0.99-001".into(),
            name: name.into(),
            line: line.into(),
        };
        let w = FsWorld::load(&root);
        assert!(resolve(&cite("alpha", "alpha line"), &w).is_ok());
        assert!(
            resolve(&cite("smoke", "smoke line"), &w).is_ok(),
            "smoke-m8 is owned by the smoke tier"
        );
        std::fs::remove_file(root.join("tests/qemu/profiles/alpha.toml")).unwrap();
        let e = resolve(&cite("alpha", "alpha line"), &FsWorld::load(&root)).unwrap_err();
        assert!(
            e.contains("ran profile `alpha`") && e.contains("no profile of that name any more"),
            "{e}"
        );
        // renamed is the same as deleted: the provenance still says `alpha`
        std::fs::write(
            root.join("tests/qemu/profiles/alpha2.toml"),
            "name = \"alpha2\"\n",
        )
        .unwrap();
        assert!(resolve(&cite("alpha", "alpha line"), &FsWorld::load(&root)).is_err());
        // the smoke milestone leaving `test-all` strands its logs the same way
        std::fs::write(
            root.join("crates/fjell-tools/src/test_all.rs"),
            "const SMOKE_PROFILES: &[&str] = &[\"m9\"];\n",
        )
        .unwrap();
        assert!(
            resolve(&cite("smoke", "smoke line"), &FsWorld::load(&root))
                .unwrap_err()
                .contains("ran profile `smoke-m8`")
        );
        // unanswerable: no profile line, no sidecar, no profiles at all
        std::fs::write(
            root.join("tests/evidence/RFC-0.99-001/alpha.provenance.txt"),
            "run_id = 1\n",
        )
        .unwrap();
        assert!(
            resolve(&cite("alpha", "alpha line"), &FsWorld::load(&root))
                .unwrap_err()
                .contains("has no `profile = <name>` line")
        );
        std::fs::remove_file(root.join("tests/evidence/RFC-0.99-001/alpha.provenance.txt"))
            .unwrap();
        assert!(
            resolve(&cite("alpha", "alpha line"), &FsWorld::load(&root))
                .unwrap_err()
                .contains("cannot be read")
        );
        for f in ["alpha2", "beta"] {
            std::fs::remove_file(root.join(format!("tests/qemu/profiles/{f}.toml"))).unwrap();
        }
        std::fs::write(
            root.join("tests/evidence/RFC-0.99-001/alpha.provenance.txt"),
            "profile = alpha\n",
        )
        .unwrap();
        assert!(
            resolve(&cite("alpha", "alpha line"), &FsWorld::load(&root))
                .unwrap_err()
                .contains("the profiles the tree owns could not be read")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// **Criterion 12 on the real tree, by citation:** every `evidence:` citation of every RFC the gate reads names a promoted log whose provenance profile
    /// the tree owns. The population is derived here from the RFCs themselves (never a typed figure), must be non-empty, and each is asked individually so a
    /// failure names the citation. An RFC whose field does not parse is skipped here; the `rfc-evidence` subcheck itself fails on it.
    #[test]
    fn every_evidence_citation_in_the_real_tree_names_a_live_profile() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let w = FsWorld::load(&root);
        let mut asked = 0usize;
        for dir in ["rfcs/done", "rfcs/accepted", "rfcs/proposed"] {
            for e in std::fs::read_dir(root.join(dir)).unwrap() {
                let path = e.unwrap().path();
                if path.extension().is_none_or(|x| x != "md") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                let Ok(Some(field)) = evidence_field(&text) else {
                    continue;
                };
                let Ok(cs) = parse_citations(&field) else {
                    continue;
                };
                for c in cs {
                    if let Citation::Evidence { rfc, name, .. } = &c {
                        asked += 1;
                        assert!(
                            matches!(w.promoted_profile(rfc, name), PromotedProfile::Live(_)),
                            "{}: {} -> {:?}",
                            path.display(),
                            c.render(),
                            w.promoted_profile(rfc, name)
                        );
                    }
                }
            }
        }
        assert!(
            asked > 0,
            "a population of nothing would pass for the wrong reason"
        );
    }

    #[test]
    fn a_provenance_profile_is_read_from_its_one_line() {
        assert_eq!(
            provenance_profile("run_id = 1\nprofile = net-absent\ncommit_sha = x\n").as_deref(),
            Some("net-absent")
        );
        for none in [
            "",
            "run_id = 1\n",
            "profile =\n",
            "profile = \n",
            "  profile = x\n",
            "xprofile = x\n",
        ] {
            assert_eq!(provenance_profile(none), None, "{none:?}");
        }
    }
}
