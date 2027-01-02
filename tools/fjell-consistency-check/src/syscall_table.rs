//! The syscall surface's two committed facts, parsed once (RFC-0.45-003).
//!
//! `parse_declared` reads the `SyscallNumber` enum's variants; `parse_expected` reads
//! `tests/syscall/expected.toml`. They were private to the `syscall-surface` subcheck. The
//! `rfc-evidence` subcheck needs the same two facts (a `syscall:<Name>` citation resolves when
//! the variant is declared and not undispatched), and **a second parser here would be the defect
//! 0.44 item D removed** -- one rule implemented twice, free to drift. So they live in the
//! library half, moved verbatim, and `syscall-surface` calls them from here exactly as before.

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Expected {
    pub declared_count: usize,
    pub dispatched_count: usize,
    /// The declared-and-undispatched syscalls that are **held**, by name (the `held` key). Since RFC-0.49-002 this is not a
    /// record of the surface but a **dated exception to a rule**: `syscall-surface` fails on any declared variant with no
    /// dispatch arm unless it is named here *with a reason and an expiry*. Empty is the goal and the state the rule exists to
    /// reach. (`rfc-evidence` reads it to resolve a `syscall:<Name>` citation: held means undispatched.)
    pub undispatched: Vec<String>,
    /// `held_until = "0.49.0"`: the last workspace version at which the hold may stand. A hold past it is a failure.
    pub held_until: Option<String>,
    /// `held_reason = "..."`: why the syscall is held, in one sentence. A hold without one is a failure.
    pub held_reason: Option<String>,
    /// The calls that are **gone**, each as its number and the name it had (`retired = ["12 CapDelete", ..]`), so that a number and a name are
    /// known to be taken for good (RFC-0.57-012, the review of 2027-01-02). `syscall-surface` fails when a declared call has a number or a name
    /// from here; `rfc-evidence` lets an `Implemented` RFC cite one of these names, because when it was released the call existed, and it lets nothing
    /// else pass: a misspelled name is in neither list.
    pub retired: Vec<(u32, String)>,
}

/// One entry of `retired`: a number, one space, and a name that looks like a variant (`12 CapDelete`).
fn parse_retired_entry(item: &str) -> Result<(u32, String), String> {
    let bad = || {
        format!(
            "`retired` entry {item:?}: an entry is a number and a name, as `12 CapDelete` (the number the call had, and its name)"
        )
    };
    let (num, name) = item.split_once(' ').ok_or_else(bad)?;
    let num: u32 = num.parse().map_err(|_| bad())?;
    let name = name.trim();
    let looks_like_variant = name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && name.chars().all(|c| c.is_ascii_alphanumeric());
    if !looks_like_variant {
        return Err(bad());
    }
    Ok((num, name.to_string()))
}

/// Parse `Name = number,` variant lines inside `pub enum SyscallNumber { ... }`.
pub fn parse_declared(src: &str) -> Vec<(String, u32)> {
    let mut in_enum = false;
    let mut variants = Vec::new();
    for line in src.lines() {
        let trimmed = line.trim();
        if !in_enum {
            if trimmed.starts_with("pub enum SyscallNumber") {
                in_enum = true;
            }
            continue;
        }
        if trimmed == "}" {
            break;
        }
        if let Some(eq_pos) = trimmed.find('=') {
            let name_part = trimmed[..eq_pos].trim();
            let looks_like_variant = !name_part.is_empty()
                && name_part
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_uppercase())
                && name_part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_');
            if looks_like_variant {
                let rest = trimmed[eq_pos + 1..].trim().trim_end_matches(',');
                if let Ok(num) = rest.parse::<u32>() {
                    variants.push((name_part.to_string(), num));
                }
            }
        }
    }
    variants
}

/// Minimal parser for the small TOML subset `expected.toml` actually uses
/// (two integer scalars, one string array — inline or multi-line). No
/// general TOML/serde dependency: this project's tools avoid parser
/// dependencies by convention (RFC-v0.22-001 states this explicitly for
/// Gate 11; the same reasoning applies to a format this small).
pub fn parse_expected(src: &str) -> Result<Expected, String> {
    let mut declared_count = None;
    let mut dispatched_count = None;
    let mut undispatched = Vec::new();
    let mut held_until = None;
    let mut held_reason = None;
    let mut retired_items: Vec<String> = Vec::new();
    // Which array a multi-line list is being read into: `held` or `retired`.
    let mut in_array: Option<&'static str> = None;

    for raw_line in src.lines() {
        let line = match raw_line.find('#') {
            Some(i) => raw_line[..i].trim(),
            None => raw_line.trim(),
        };
        if line.is_empty() {
            continue;
        }
        if let Some(which) = in_array {
            if line.starts_with(']') {
                in_array = None;
                continue;
            }
            let item = line.trim_end_matches(',').trim().trim_matches('"');
            if !item.is_empty() {
                if which == "retired" {
                    retired_items.push(item.to_string());
                } else {
                    undispatched.push(item.to_string());
                }
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "declared_count" => {
                declared_count = Some(
                    value
                        .parse::<usize>()
                        .map_err(|e| format!("declared_count: {e}"))?,
                );
            }
            "dispatched_count" => {
                dispatched_count = Some(
                    value
                        .parse::<usize>()
                        .map_err(|e| format!("dispatched_count: {e}"))?,
                );
            }
            "undispatched" => {
                return Err(
                    "the `undispatched` list is retired (RFC-0.49-002): it recorded the undispatched syscalls, which let a new one \
                     pass by being added to it. Use `held = [..]` with `held_until` and `held_reason` -- a dated exception to the rule \
                     that every declared syscall is dispatched or retired"
                        .to_string(),
                );
            }
            "held_until" => held_until = Some(value.trim_matches('"').to_string()),
            "held_reason" => held_reason = Some(value.trim_matches('"').to_string()),
            "held" => {
                if let Some(after) = value.strip_prefix('[') {
                    if let Some(end) = after.find(']') {
                        for item in after[..end].split(',') {
                            let item = item.trim().trim_matches('"');
                            if !item.is_empty() {
                                undispatched.push(item.to_string());
                            }
                        }
                    } else {
                        in_array = Some("held");
                    }
                }
            }
            "retired" => {
                let Some(after) = value.strip_prefix('[') else {
                    return Err(
                        "`retired` is a list: `retired = [\"12 CapDelete\", ..]`".to_string()
                    );
                };
                if let Some(end) = after.find(']') {
                    for item in after[..end].split(',') {
                        let item = item.trim().trim_matches('"');
                        if !item.is_empty() {
                            retired_items.push(item.to_string());
                        }
                    }
                } else {
                    in_array = Some("retired");
                    // Anything written after the bracket on the same line is an item too.
                    for item in after.split(',') {
                        let item = item.trim().trim_matches('"');
                        if !item.is_empty() {
                            retired_items.push(item.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    if in_array.is_some() {
        return Err("a list is opened with `[` and never closed with `]`".to_string());
    }
    let mut retired: Vec<(u32, String)> = Vec::new();
    for item in &retired_items {
        let (n, name) = parse_retired_entry(item)?;
        if let Some((_, other)) = retired.iter().find(|(m, _)| *m == n) {
            return Err(format!(
                "`retired` names the number {n} twice (`{other}` and `{name}`): a number is retired once"
            ));
        }
        if let Some((m, _)) = retired.iter().find(|(_, o)| *o == name) {
            return Err(format!(
                "`retired` names `{name}` twice (numbers {m} and {n}): a name is retired once"
            ));
        }
        retired.push((n, name));
    }

    Ok(Expected {
        declared_count: declared_count.ok_or("missing declared_count")?,
        dispatched_count: dispatched_count.ok_or("missing dispatched_count")?,
        undispatched,
        held_until,
        held_reason,
        retired,
    })
}
