//! **Something notices the next decoder** (RFC-0.57-012 Part 2, CHECK-022 and CHECK-007).
//!
//! CHECK-022 says every decoder of bytes that come from a disk or from another program is fuzzed. Nothing compared the decoders with the targets, so the
//! ones that read the disk at every boot went unfuzzed for 0.53 to 0.57. This is that comparison, and **the list of decoders is worked out from the code,
//! not kept**:
//!
//! * **A decoder** is a `pub fn` of a library crate (a crate with a `src/lib.rs`; not a test, not a program's own code) that is one of
//!   1. *bytes in, a value or a refusal out*: a parameter of type `&[u8]`, a return of `Result` or `Option`, and no `self`;
//!   2. *a disk in*: a generic over `SectorSource` (`recover`);
//!   3. *bytes out, to be decoded*: a return of `Result<&[u8]` or `Option<&[u8]>` (what puts the parts of a long message together).
//! * **It is fuzzed** when the text of a target in `fuzz/fuzz_targets/` (a `[[bin]]` of `fuzz/Cargo.toml`, comments and strings blanked) calls it:
//!   `Owner::name(` for a method, `name(` for a function.
//! * **Or it has a reason**, in `fuzz/Cargo.toml`, under `[package.metadata.not-fuzzed]`, as `"crate: Owner::name" = "why"`. A reason is a sentence. A reason
//!   for a decoder that is fuzzed, or for a function that is not a decoder, is stale and fails too.
//!
//! What this does not see: a decoder that takes its bytes some other way (a `&str`, a `Read`), and a decoder inside a program. `property-tests.md` says so.

use fjell_rust_scan::{code_only, test_module_ranges};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// One decoder: `crate: Owner::name`, or `crate: name` for a free function.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Decoder {
    pub krate: String,
    pub owner: Option<String>,
    pub name: String,
    /// Takes `self`: a target calls it on a value (`r.commit()`), not as `Owner::name(..)`.
    pub method: bool,
}

impl Decoder {
    pub fn key(&self) -> String {
        match &self.owner {
            Some(o) => format!("{}: {o}::{}", self.krate, self.name),
            None => format!("{}: {}", self.krate, self.name),
        }
    }
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The index just past the group that opens at `open` (`(`, `<` or `{`), or `None` if it does not close.
fn past_group(b: &[u8], open: usize) -> Option<usize> {
    let (o, c) = match b[open] {
        b'(' => (b'(', b')'),
        b'<' => (b'<', b'>'),
        _ => (b'{', b'}'),
    };
    let mut depth = 0i32;
    let mut i = open;
    while i < b.len() {
        // `->` is not a closing `>`
        if b[i] == o {
            depth += 1;
        } else if b[i] == c && !(c == b'>' && i > 0 && b[i - 1] == b'-') {
            depth -= 1;
            if depth == 0 {
                return Some(i + 1);
            }
        }
        i += 1;
    }
    None
}

/// `impl` blocks as `(body open, body close, owner)`: the owner is the type after `for`, or the type the block is for.
fn impl_blocks(code: &str) -> Vec<(usize, usize, String)> {
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = code[from..].find("impl") {
        let at = from + i;
        from = at + 4;
        let before_ok = at == 0 || !is_ident(b[at - 1]);
        let after_ok = b.get(at + 4).is_some_and(|c| !is_ident(*c));
        if !(before_ok && after_ok) {
            continue;
        }
        let mut j = at + 4;
        while j < b.len() && b[j] == b' ' {
            j += 1;
        }
        if b.get(j) == Some(&b'<') {
            let Some(k) = past_group(b, j) else { continue };
            j = k;
        }
        // the header runs to the body's `{`, or to `where`
        let Some(open_rel) = code[j..].find('{') else {
            continue;
        };
        let open = j + open_rel;
        let mut header = &code[j..open];
        if let Some(w) = header.find(" where ") {
            header = &header[..w];
        }
        let target = match header.rfind(" for ") {
            Some(f) => &header[f + 5..],
            None => header,
        };
        let owner: String = target
            .trim()
            .chars()
            .skip_while(|c| !c.is_ascii_alphabetic() && *c != '_')
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let Some(close) = past_group(b, open) else {
            continue;
        };
        if !owner.is_empty() {
            out.push((open, close, owner));
        }
    }
    out
}

/// The decoders in one source file. `code` is the file with comments and strings blanked.
pub fn decoders_in(krate: &str, source: &str) -> Vec<Decoder> {
    let code = code_only(source);
    let b = code.as_bytes();
    let tests = test_module_ranges(&code);
    let line_of = |pos: usize| code[..pos].matches('\n').count() + 1;
    let impls = impl_blocks(&code);
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = code[from..].find("pub ") {
        let at = from + i;
        from = at + 4;
        if at > 0 && is_ident(b[at - 1]) {
            continue;
        }
        let mut rest = code[at + 4..].trim_start();
        if let Some(r) = rest.strip_prefix("const ") {
            rest = r.trim_start();
        }
        let Some(rest) = rest.strip_prefix("fn ") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if name.is_empty() {
            continue;
        }
        let ln = line_of(at);
        if tests.iter().any(|&(a, z)| ln >= a && ln <= z) {
            continue;
        }
        // signature: to the first `{` or `;` outside the parameter list
        let name_at = code[at..]
            .find(&format!("fn {name}"))
            .map(|o| at + o + 3 + name.len())
            .unwrap();
        let mut k = name_at;
        let mut params = None;
        let mut sig_end = None;
        while k < b.len() {
            match b[k] {
                b'(' if params.is_none() => {
                    let Some(e) = past_group(b, k) else { break };
                    params = Some((k, e));
                    k = e;
                    continue;
                }
                b'{' | b';' => {
                    sig_end = Some(k);
                    break;
                }
                _ => {}
            }
            k += 1;
        }
        let (Some((p0, p1)), Some(end)) = (params, sig_end) else {
            continue;
        };
        let param_text = &code[p0 + 1..p1 - 1];
        let generics = &code[name_at..p0];
        let ret = code[p1..end].split(" where ").next().unwrap_or("");
        let ret = ret.trim().strip_prefix("->").map(str::trim).unwrap_or("");
        let has_self = param_text.split(',').next().is_some_and(|f| {
            let f = f.trim();
            f == "self"
                || f == "mut self"
                || f.starts_with("&self")
                || f.starts_with("&mut self")
                || f.starts_with("self:")
        });
        let compact = |s: &str| s.split_whitespace().collect::<String>();
        let (pt, rt) = (compact(param_text), compact(ret));
        let bytes_in = pt.contains("&[u8]")
            && (rt.starts_with("Result<") || rt.starts_with("Option<"))
            && !has_self;
        let disk_in = (compact(generics).contains("SectorSource") || pt.contains("SectorSource"))
            && !has_self;
        let bytes_out = rt.starts_with("Result<&[u8]") || rt.starts_with("Option<&[u8]");
        if !(bytes_in || disk_in || bytes_out) {
            continue;
        }
        let owner = impls
            .iter()
            .filter(|(o, c, _)| at > *o && at < *c)
            .min_by_key(|(o, c, _)| c - o)
            .map(|(_, _, t)| t.clone());
        out.push(Decoder {
            krate: krate.to_string(),
            owner,
            name,
            method: has_self,
        });
    }
    out.sort();
    out.dedup();
    out
}

/// What a target calls: its code (comments and strings blanked).
pub fn calls(target_code: &str, d: &Decoder) -> bool {
    let b = target_code.as_bytes();
    let needle = match &d.owner {
        Some(o) => format!("{o}::{}(", d.name),
        None => format!("{}(", d.name),
    };
    let mut from = 0;
    while let Some(i) = target_code[from..].find(&needle) {
        let at = from + i;
        from = at + 1;
        if at > 0 && (is_ident(b[at - 1]) || b[at - 1] == b'.') {
            continue;
        }
        return true;
    }
    // a method is called on a value: `r.commit()`
    d.method && target_code.contains(&format!(".{}(", d.name))
}

/// The reasons under `[package.metadata.not-fuzzed]` in `fuzz/Cargo.toml`, and the paths of its `[[bin]]` targets.
pub fn read_manifest(text: &str) -> (BTreeMap<String, String>, Vec<String>) {
    let mut reasons = BTreeMap::new();
    let mut bins = Vec::new();
    let mut table = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            table = t.to_string();
            continue;
        }
        if table == "[package.metadata.not-fuzzed]" {
            if let Some((k, v)) = t.split_once('=') {
                let (k, v) = (k.trim().trim_matches('"'), v.trim().trim_matches('"'));
                if !k.is_empty() && !k.starts_with('#') {
                    reasons.insert(k.to_string(), v.to_string());
                }
            }
        } else if table == "[[bin]]" && t.starts_with("path") {
            if let Some((_, v)) = t.split_once('=') {
                bins.push(v.trim().trim_matches('"').to_string());
            }
        }
    }
    (reasons, bins)
}

/// A reason is a sentence: long enough to say something, and not a placeholder.
fn is_reason(r: &str) -> bool {
    r.trim().chars().count() >= 30 && !r.to_ascii_lowercase().contains("todo")
}

/// What is wrong, given the decoders, the code of each target, and the reasons. Empty is green.
pub fn problems(
    decoders: &[Decoder],
    targets: &[(String, String)],
    reasons: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut out = Vec::new();
    if decoders.is_empty() {
        return vec!["no decoder was found in any library: this cannot read the code, and a list of nothing is not a list".into()];
    }
    if targets.is_empty() {
        return vec!["no fuzz target was found: this cannot read fuzz/Cargo.toml".into()];
    }
    let keys: BTreeSet<String> = decoders.iter().map(Decoder::key).collect();
    for d in decoders {
        let fuzzed = targets.iter().any(|(_, code)| calls(code, d));
        let reason = reasons.get(&d.key());
        match (fuzzed, reason) {
            (true, None) => {}
            (true, Some(_)) => out.push(format!("`{}` has a reason for not being fuzzed and a target that calls it: remove the reason from `[package.metadata.not-fuzzed]`", d.key())),
            (false, Some(r)) if is_reason(r) => {}
            (false, Some(r)) => out.push(format!("`{}`: `{r}` is not a reason (a sentence of at least 30 characters that says why no target can or should call it)", d.key())),
            (false, None) => out.push(format!("`{}` decodes bytes and no fuzz target calls it: add a target in fuzz/fuzz_targets/ (and seeds in fuzz/corpora/), or a reason under `[package.metadata.not-fuzzed]` in fuzz/Cargo.toml", d.key())),
        }
    }
    for k in reasons.keys() {
        if !keys.contains(k) {
            out.push(format!("`[package.metadata.not-fuzzed]` has a reason for `{k}`, which is not a decoder this finds (renamed, removed, or not a decoder): remove it"));
        }
    }
    out
}

/// The name in the `[package]` table of the `Cargo.toml` above `file`, and whether that crate has a `src/lib.rs`.
fn crate_of(file: &Path, root: &Path) -> Option<String> {
    let mut dir = file.parent()?;
    while dir.starts_with(root) {
        let manifest = dir.join("Cargo.toml");
        if manifest.is_file() {
            let text = std::fs::read_to_string(&manifest).ok()?;
            if !text.contains("[package]") {
                return None;
            }
            if !dir.join("src/lib.rs").is_file() {
                return None;
            }
            let name = text
                .lines()
                .skip_while(|l| l.trim() != "[package]")
                .skip(1)
                .take_while(|l| !l.trim().starts_with('['))
                .find_map(|l| {
                    let (k, v) = l.split_once('=')?;
                    (k.trim() == "name").then(|| v.trim().trim_matches('"').to_string())
                })?;
            return Some(name);
        }
        dir = dir.parent()?;
    }
    None
}

/// Every decoder in every library under `crates/`, found from `git ls-files` (so a scratch checkout is not read).
pub fn decoders_of_tree(root: &Path) -> Result<Vec<Decoder>, String> {
    let files =
        fjell_repo_scope::files_with_extension(root, fjell_repo_scope::Scope::Working, "rs")
            .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(root)
            .unwrap_or(&f)
            .to_string_lossy()
            .into_owned();
        let parts: Vec<&str> = rel.split('/').collect();
        let name = parts.last().copied().unwrap_or("");
        if parts.first() != Some(&"crates")
            || !parts.contains(&"src")
            || parts
                .iter()
                .any(|p| matches!(*p, "tests" | "examples" | "benches" | "bin"))
            || name == "main.rs"
            || name.starts_with("tests")
            || name.ends_with("_tests.rs")
        {
            continue;
        }
        let Some(krate) = crate_of(&f, root) else {
            continue;
        };
        let text = std::fs::read_to_string(&f).map_err(|e| format!("{rel}: {e}"))?;
        out.extend(decoders_in(&krate, &text));
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// `(target path, its code)` for every `[[bin]]` of `fuzz/Cargo.toml`, and the reasons.
pub fn targets_and_reasons(
    root: &Path,
) -> Result<(Vec<(String, String)>, BTreeMap<String, String>), String> {
    let manifest = std::fs::read_to_string(root.join("fuzz/Cargo.toml"))
        .map_err(|e| format!("fuzz/Cargo.toml: {e}"))?;
    let (reasons, bins) = read_manifest(&manifest);
    let mut targets = Vec::new();
    for b in bins {
        let text = std::fs::read_to_string(root.join("fuzz").join(&b))
            .map_err(|e| format!("fuzz/{b}: {e}"))?;
        targets.push((b, code_only(&text)));
    }
    Ok((targets, reasons))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIB: &str = r#"
pub struct Rec;
impl Rec {
    /// bytes in, a value or a refusal out
    pub fn from_bytes(b: &[u8]) -> Option<Self> { None }
    pub fn to_bytes(&self) -> [u8; 4] { [0; 4] }
    /// a method on self that takes bytes is not a decoder
    pub fn verify(&self, m: &[u8]) -> Result<(), ()> { Ok(()) }
}
pub fn decode(bytes: &[u8]) -> Result<Rec, ()> { Err(()) }
pub fn recover<S: SectorSource>(src: &mut S) -> u32 { 0 }
pub struct Re;
impl Re {
    pub fn commit(&mut self) -> Result<&[u8], ()> { Err(()) }
    pub fn begin(&mut self, n: usize) -> Result<(), ()> { Ok(()) }
}
pub fn sum(b: &[u8]) -> u32 { 0 }
#[cfg(test)]
mod tests {
    pub fn helper(b: &[u8]) -> Option<u8> { None }
}
"#;

    fn keys(ds: &[Decoder]) -> Vec<String> {
        ds.iter().map(Decoder::key).collect()
    }

    #[test]
    fn the_decoders_are_the_public_functions_that_take_bytes_a_disk_or_hand_bytes_back() {
        let ds = decoders_in("lib-x", LIB);
        assert_eq!(
            keys(&ds),
            [
                "lib-x: decode",
                "lib-x: recover",
                "lib-x: Re::commit",
                "lib-x: Rec::from_bytes"
            ],
            "a method on self, a function that returns no refusal, a test module and a plain `begin` are not decoders"
        );
    }

    fn target(code: &str) -> Vec<(String, String)> {
        vec![("t.rs".to_string(), code_only(code))]
    }

    #[test]
    fn a_decoder_with_no_target_and_no_reason_fails_and_names_itself() {
        let ds = decoders_in("lib-x", LIB);
        let all = target(
            "fn f(d:&[u8]) { let _ = Rec::from_bytes(d); let _ = decode(d); recover(&mut x); r.commit(); Re::commit(&mut r); }",
        );
        assert!(
            problems(&ds, &all, &BTreeMap::new()).is_empty(),
            "control: every decoder is called"
        );
        // the next decoder: one that nothing calls
        let none =
            target("fn f(d:&[u8]) { let _ = decode(d); recover(&mut x); Re::commit(&mut r); }");
        let found = problems(&ds, &none, &BTreeMap::new());
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("lib-x: Rec::from_bytes")
                && found[0].contains("no fuzz target calls it"),
            "{found:?}"
        );
    }

    #[test]
    fn a_call_in_a_comment_or_a_string_or_on_a_value_is_not_a_call() {
        let ds = decoders_in("lib-x", LIB);
        let t = target(
            "// Rec::from_bytes(d)\nfn f() { let s = \"Rec::from_bytes(d)\"; x.from_bytes(d); let y = xRec::from_bytes(d); decode(d); recover(&mut z); r.commit(); }",
        );
        let found = problems(&ds, &t, &BTreeMap::new());
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("Rec::from_bytes"));
    }

    #[test]
    fn a_reason_excuses_a_decoder_and_a_stale_or_empty_reason_fails() {
        let ds = decoders_in("lib-x", LIB);
        let t = target("fn f() { decode(d); recover(&mut z); r.commit(); }");
        let mut reasons = BTreeMap::new();
        reasons.insert(
            "lib-x: Rec::from_bytes".to_string(),
            "only the host tool calls it, with a file the operator wrote".to_string(),
        );
        assert!(
            problems(&ds, &t, &reasons).is_empty(),
            "{:?}",
            problems(&ds, &t, &reasons)
        );
        // a placeholder is no reason
        reasons.insert("lib-x: Rec::from_bytes".to_string(), "TODO".to_string());
        assert!(problems(&ds, &t, &reasons)[0].contains("is not a reason"));
        // a reason for something that is no longer a decoder
        let mut stale = BTreeMap::new();
        stale.insert(
            "lib-x: Rec::from_bytes".to_string(),
            "only the host tool calls it, with a file the operator wrote".to_string(),
        );
        stale.insert(
            "lib-x: gone".to_string(),
            "was a decoder once, and nothing called it".to_string(),
        );
        let found = problems(&ds, &t, &stale);
        assert_eq!(found.len(), 1);
        assert!(
            found[0].contains("lib-x: gone") && found[0].contains("remove it"),
            "{found:?}"
        );
        // a reason for a decoder that IS fuzzed
        let all = target(
            "fn f(d:&[u8]) { let _ = Rec::from_bytes(d); decode(d); recover(&mut x); Re::commit(&mut r); }",
        );
        assert!(
            problems(&ds, &all, &stale)[0]
                .contains("has a reason for not being fuzzed and a target that calls it")
                || problems(&ds, &all, &stale).len() == 2
        );
    }

    #[test]
    fn nothing_found_is_a_failure_and_not_a_pass() {
        assert!(
            problems(&[], &target("fn f(){}"), &BTreeMap::new())[0]
                .contains("no decoder was found")
        );
        let ds = decoders_in("lib-x", LIB);
        assert!(problems(&ds, &[], &BTreeMap::new())[0].contains("no fuzz target was found"));
    }

    /// **The real tree**: every decoder in a library under `crates/` is called by a target or has a reason.
    #[test]
    fn every_decoder_in_a_library_has_a_fuzz_target_or_a_reason() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let ds = decoders_of_tree(&root).expect("reads the tree");
        let (targets, reasons) = targets_and_reasons(&root).expect("reads fuzz/Cargo.toml");
        assert!(
            ds.len() >= 10,
            "found only {} decoders: {:?}",
            ds.len(),
            keys(&ds)
        );
        let found = problems(&ds, &targets, &reasons);
        assert!(found.is_empty(), "{}", found.join("\n"));
        // The five the architect named, found from the code and called by a target:
        for must in [
            "fjell-store-format: recover",
            "fjell-upgrade-format: BootControlBlock::decode",
            "fjell-upgrade-format: BootHandover::decode",
            "fjell-abi: BootInfo::from_bytes",
            "fjell-service-api: Reassembler::commit",
        ] {
            assert!(
                keys(&ds).iter().any(|k| k == must),
                "{must} is not found as a decoder: {:?}",
                keys(&ds)
            );
        }
    }
}
