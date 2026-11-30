//! 0.52 small item C: **the set of rights nothing checks is derived from the tree, over grants and over requests.**
//!
//! Until 0.52 `capability-topology` carried `DEAD_RIGHTS`, a hand-written list: the six RFC-0.51-003 found by reading, plus `REPLY`
//! (stage-2 review ruling 2). It said so itself -- *a maintained list; deriving it is 0.52's* -- because a new right nobody checks was
//! not caught until someone added it. This module is the derivation.
//!
//! # What "checked" means
//!
//! A right is **checked** if it appears, in the kernel's or the capability crate's **non-test, non-comment code**, inside the argument
//! list of a **funnel call** (`require_cap`, `require_cap_any_kind`, `require_cap_on_ct`, `require_endpoint`, `require_held`, ... --
//! every function whose name starts `require_`) or of a `.contains(` (a direct test of a held right). A right that appears only as a
//! **grant** (`rights: ...`), as a **ceiling** (`ENDPOINT_ENVELOPE`, `install.rs`'s bound on what an install may confer -- an upper
//! bound is not a check of anything) or in a doc comment is **not** checked. The definition is structural, not a list of files: the
//! ceiling is excluded because it is not a call argument, not because its file is named.
//!
//! The first derivation found **eight** such rights where the hand list had seven: **`IRQ_UNBIND`**, whose own doc comment says it is
//! "authority to call `sys_irq_unbind`" -- **a syscall that does not exist** (`IrqBind`, `IrqWait`, `IrqAck` are all there are) -- and which
//! the UART driver's interrupt capability was granted nonetheless. A list maintained by reading had missed it for the length of the project.
//!
//! # Grants and requests
//!
//! The derived set is judged against **two** places a right can be conferred or asked for:
//! * **grants** -- the kernel's `Capability { rights: .. }` literals (`capability_topology::grant_sites`);
//! * **requests** -- every mention of a `CapRights::NAME` in the non-test code of the **principals** (`crates/services/**`,
//!   `crates/drivers/**`): the images that run as tasks and ask the broker for, or mint with, a right.
//!
//! **The trap, and why this module reports counts.** A correct derivation that reads the requests will say *no unchecked right is
//! requested* -- which is also exactly what a derivation that reads **nothing** says. So the result states **how many request sites it
//! read**, and the tree keeps one deliberate instance on purpose -- `fjell-sample-service`'s request for `SEND | REPLY` -- named in
//! [`REQUEST_EXEMPTIONS`] with its reason. That instance is the parser's own test: delete it and the entry is **stale and the check
//! fails**; delete the entry and the check fails **naming the file and the right**. Neither can happen with a parser that reads no
//! requests.

use std::collections::BTreeMap;

/// The path prefixes whose code **enforces** rights (the funnel and the capability crate). A right is checked only by these.
pub const ENFORCER_PREFIXES: [&str; 2] = ["crates/fjell-kernel/src/", "crates/fjell-cap/src/"];
/// The path prefixes of the **principals**: the images that run as tasks and ask the broker for, or mint with, a right.
pub const PRINCIPAL_PREFIXES: [&str; 2] = ["crates/services/", "crates/drivers/"];
/// Where the rights are defined (excluded from the enforcers: a definition is not a check).
pub const RIGHTS_PATH: &str = "crates/fjell-cap/src/rights.rs";

/// What the derivation reads from a working tree.
pub struct Tree {
    pub rights: Vec<(String, u32)>,
    pub enforcers: Vec<(String, String)>,
    pub principals: Vec<(String, String)>,
}

/// Read the three inputs from `root`'s working tree (tracked files plus untracked, not ignored: `fjell-repo-scope`'s `Working`).
/// **One reader, two callers** -- the gate and the tests -- so a test of the real tree cannot read a different set than the gate does.
pub fn read_tree(root: &std::path::Path) -> std::io::Result<Tree> {
    let files =
        fjell_repo_scope::files_with_extension(root, fjell_repo_scope::Scope::Working, "rs")?;
    let rel = |p: &std::path::Path| -> String {
        p.strip_prefix(root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    };
    let rights_src = std::fs::read_to_string(root.join(RIGHTS_PATH))?;
    let (mut enforcers, mut principals) = (Vec::new(), Vec::new());
    for f in &files {
        let path = rel(f);
        let bucket = if path != RIGHTS_PATH && ENFORCER_PREFIXES.iter().any(|p| path.starts_with(p))
        {
            &mut enforcers
        } else if PRINCIPAL_PREFIXES.iter().any(|p| path.starts_with(p)) {
            &mut principals
        } else {
            continue;
        };
        bucket.push((path, std::fs::read_to_string(f)?));
    }
    Ok(Tree {
        rights: single_bit_rights(&rights_src),
        enforcers,
        principals,
    })
}

/// A right defined as a single bit in `rights.rs`: `(name, bit)`.
pub fn single_bit_rights(rights_src: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for line in rights_src.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("pub const ") else {
            continue;
        };
        let Some((name, tail)) = rest.split_once(':') else {
            continue;
        };
        let Some(i) = tail.find("CapRights(1 <<") else {
            continue;
        };
        let bit: String = tail[i + "CapRights(1 <<".len()..]
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(b) = bit.parse() {
            out.push((name.trim().to_string(), b));
        }
    }
    out
}

/// The line with a `//` comment removed, **not** counting a `//` inside a string literal (a URL in a message must not hide the rest).
fn strip_line_comment(line: &str) -> &str {
    let b = line.as_bytes();
    let mut in_str = false;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if in_str => i += 1,
            b'"' => in_str = !in_str,
            b'/' if !in_str && i + 1 < b.len() && b[i + 1] == b'/' => return &line[..i],
            _ => {}
        }
        i += 1;
    }
    line
}

/// `text`'s **code**: everything before the first `#[cfg(test)]` (the project's convention puts the test module last, and a test's own
/// text must not be able to supply the evidence for what it tests), with comments blanked line for line.
pub fn code_of(text: &str) -> String {
    let end = text.find("#[cfg(test)]").unwrap_or(text.len());
    text[..end]
        .lines()
        .map(strip_line_comment)
        .collect::<Vec<_>>()
        .join("\n")
}

/// 1-based line number of byte offset `at` in `s`.
fn line_of(s: &str, at: usize) -> usize {
    s[..at].bytes().filter(|&b| b == b'\n').count() + 1
}

/// Does `args` name `CapRights::<name>` as a whole identifier?
fn names_right(args: &str, name: &str) -> bool {
    let pat = format!("CapRights::{name}");
    let mut from = 0;
    while let Some(i) = args[from..].find(&pat) {
        let end = from + i + pat.len();
        let next = args[end..].chars().next();
        if !next.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            return true;
        }
        from = end;
    }
    false
}

/// The balanced `(...)` argument text following the opening paren at byte offset `open` of `s`.
fn balanced_args(s: &str, open: usize) -> &str {
    let mut depth = 0i32;
    for (i, c) in s[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return &s[open + 1..open + i];
                }
            }
            _ => {}
        }
    }
    &s[open + 1..]
}

/// For each right, how many **check references** the enforcer sources hold: an occurrence inside the arguments of a `require_*(` call or
/// a `.contains(`. Sources are `(path, text)`; tests and comments are excluded ([`code_of`]).
pub fn check_references(
    enforcers: &[(String, String)],
    rights: &[(String, u32)],
) -> BTreeMap<String, usize> {
    let mut counts: BTreeMap<String, usize> = rights.iter().map(|(n, _)| (n.clone(), 0)).collect();
    for (_, text) in enforcers {
        let code = code_of(text);
        let mut from = 0;
        while from < code.len() {
            let rest = &code[from..];
            // the next `require_...(` or `.contains(`
            let req = find_call(rest, "require_");
            let con = rest.find(".contains(").map(|i| (i, i + ".contains".len()));
            let next = match (req, con) {
                (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
                (a, b) => a.or(b),
            };
            let Some((start, paren_at)) = next else { break };
            let args = balanced_args(&code, from + paren_at);
            for (name, _) in rights {
                if names_right(args, name) {
                    *counts.entry(name.clone()).or_insert(0) += 1;
                }
            }
            from += start + 1;
        }
    }
    counts
}

/// The first `<prefix>...(` call in `s`, as `(start of the identifier, offset of its opening paren)`; the identifier must start at a word
/// boundary (so `fn_require_x(` and `prerequire_(` are not calls of ours).
fn find_call(s: &str, prefix: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(i) = s[from..].find(prefix) {
        let start = from + i;
        let boundary = s[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let after = &s[start..];
        let ident: String = after
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if boundary && after[ident.len()..].starts_with('(') {
            return Some((start, start + ident.len()));
        }
        from = start + prefix.len();
    }
    None
}

/// The rights **no check references**, in definition order.
pub fn unchecked(rights: &[(String, u32)], counts: &BTreeMap<String, usize>) -> Vec<String> {
    rights
        .iter()
        .filter(|(n, _)| counts.get(n).copied().unwrap_or(0) == 0)
        .map(|(n, _)| n.clone())
        .collect()
}

/// One mention of a right by a principal: where, and which right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub path: String,
    pub line: usize,
    pub right: String,
}

/// Every `CapRights::NAME` mention (any right in `rights`) in the principals' non-test, non-comment code.
pub fn mentions(principals: &[(String, String)], rights: &[(String, u32)]) -> Vec<Mention> {
    let mut out = Vec::new();
    for (path, text) in principals {
        let code = code_of(text);
        for (name, _) in rights {
            let pat = format!("CapRights::{name}");
            let mut from = 0;
            while let Some(i) = code[from..].find(&pat) {
                let at = from + i;
                let end = at + pat.len();
                let next = code[end..].chars().next();
                if !next.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    out.push(Mention {
                        path: path.clone(),
                        line: line_of(&code, at),
                        right: name.clone(),
                    });
                }
                from = end;
            }
        }
    }
    out.sort_by(|a, b| (&a.path, a.line, &a.right).cmp(&(&b.path, b.line, &b.right)));
    out
}

/// A request that names an unchecked right and is **allowed to**, with its reason. The shape of `WAIVERS` and `RECV_FIXTURES`: named, a
/// reason each, and **a stale entry fails** -- an entry with no mention behind it is a waiver that has been satisfied, not one with new text.
pub struct RequestExemption {
    pub path: &'static str,
    pub right: &'static str,
    pub reason: &'static str,
}

/// The one deliberate instance. **It is the parser's test, not a finding** (0.52 handoff, small item C): a derivation that reads requests
/// must find this, and one that reads none cannot.
pub const REQUEST_EXEMPTIONS: [RequestExemption; 1] = [RequestExemption {
    path: "crates/services/fjell-sample-service/src/main.rs",
    right: "REPLY",
    reason: "the broker intersects a request with what the matching rule confers, so this asks for a right no check reads and receives nothing by it; \
             it was measured at 0.51 stage 3 and left in place on purpose, because correcting one request by hand would make a census look complete \
             when it is not (E-125's lesson) -- it is the test that the derivation sees requests",
}];

/// What a clean judgement read.
#[derive(Debug, PartialEq, Eq)]
pub struct CensusReport {
    pub rights: usize,
    pub unchecked: Vec<String>,
    pub check_references: usize,
    pub grant_sites: usize,
    pub request_mentions: usize,
    pub request_files: usize,
    pub exempt_requests: usize,
}

/// Judge: no grant confers an unchecked right, and no principal's request names one except a classified exemption (both directions: an
/// exemption with no mention behind it is stale). `grants` is `(file, line, kind, holder, rights-expression)` for every grant site.
pub fn judge(
    rights: &[(String, u32)],
    counts: &BTreeMap<String, usize>,
    grants: &[(String, usize, String, String, String)],
    principals: &[(String, String)],
    exemptions: &[RequestExemption],
) -> Result<CensusReport, Vec<String>> {
    let mut problems = Vec::new();
    if rights.is_empty() {
        return Err(vec![
            "rights.rs yielded no single-bit rights: a derivation over nothing has derived nothing"
                .into(),
        ]);
    }
    if counts.values().sum::<usize>() == 0 {
        return Err(vec!["no check reference was found in any enforcer source: a reader that finds none is broken, and would call every right unchecked".into()]);
    }
    let dead = unchecked(rights, counts);
    for (file, line, kind, who, expr) in grants {
        for r in &dead {
            if names_right(expr, r) {
                problems.push(format!(
                    "{file} line {line}: a `{kind}` grant to {who} confers `{r}`, which no kernel check reads (derived from the tree)"
                ));
            }
        }
    }
    let mentions = mentions(principals, rights);
    let mut used = vec![0usize; exemptions.len()];
    for m in mentions.iter().filter(|m| dead.contains(&m.right)) {
        match exemptions
            .iter()
            .position(|e| e.path == m.path && e.right == m.right)
        {
            Some(i) => used[i] += 1,
            None => problems.push(format!(
                "{} line {}: a principal names `{}`, which no kernel check reads (derived from the tree) -- a request or a mint for a right nothing honours",
                m.path, m.line, m.right
            )),
        }
    }
    for (e, n) in exemptions.iter().zip(&used) {
        if *n == 0 {
            problems.push(format!(
                "REQUEST_EXEMPTIONS names `{}` in {} ({}) but no such mention exists: a classification with no request behind it is stale",
                e.right, e.path, e.reason
            ));
        }
    }
    if problems.is_empty() {
        Ok(CensusReport {
            rights: rights.len(),
            unchecked: dead,
            check_references: counts.values().sum(),
            grant_sites: grants.len(),
            request_mentions: mentions.len(),
            request_files: principals.len(),
            exempt_requests: used.iter().sum(),
        })
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rights() -> Vec<(String, u32)> {
        ["SEND", "RECV", "READ", "REPLY"]
            .iter()
            .enumerate()
            .map(|(i, n)| (n.to_string(), i as u32))
            .collect()
    }
    fn src(t: &str) -> Vec<(String, String)> {
        vec![("k.rs".to_string(), t.to_string())]
    }

    #[test]
    fn single_bit_rights_are_read_from_the_definitions_and_aggregates_are_not() {
        let r = single_bit_rights(
            "    pub const SEND: Self = CapRights(1 << 3);\n    /// doc\n    pub const ALL: Self = CapRights((1 << 26) - 1);\n    pub const NONE: Self = CapRights(0);\n    pub const REVOKE: Self = CapRights(1 << 9);\n",
        );
        assert_eq!(r, [("SEND".to_string(), 3), ("REVOKE".to_string(), 9)]);
    }

    #[test]
    fn a_right_in_a_funnel_calls_arguments_is_checked_across_lines_and_a_grant_or_a_ceiling_is_not()
    {
        let k = "fn a() { require_cap_on_ct(ct, tidx, h, CapKind::Endpoint,\n        CapRights::SEND,\n        None); }\n\
                 fn b() { if cap.rights.contains(CapRights::RECV) {} }\n\
                 const ENVELOPE: CapRights = CapRights(CapRights::REPLY.0 | CapRights::SEND.0);\n\
                 fn g() { let _ = Capability { rights: CapRights::READ, }; }\n";
        let c = check_references(&src(k), &rights());
        assert_eq!(
            c["SEND"], 1,
            "inside a require_ call; the ceiling's SEND is not a check"
        );
        assert_eq!(c["RECV"], 1, "inside .contains(");
        assert_eq!(c["REPLY"], 0, "a ceiling is not a check");
        assert_eq!(c["READ"], 0, "a grant is not a check");
        assert_eq!(unchecked(&rights(), &c), ["READ", "REPLY"]);
    }

    /// The text of a test, a comment or a doc line must not be able to supply the evidence for what it is about.
    #[test]
    fn a_comment_a_doc_line_and_a_test_module_cannot_make_a_right_checked() {
        let k = "// require_cap(CapRights::READ)\n/// requires `require_x(CapRights::REPLY)`\nfn f() {}\n#[cfg(test)]\nmod t { fn x() { require_cap(CapRights::READ); } }\n";
        let c = check_references(&src(k), &rights());
        assert_eq!((c["READ"], c["REPLY"]), (0, 0));
        // and a `//` inside a string does not hide the call after it
        let k2 = "fn f() { log(\"see https://x.y\"); require_cap(CapRights::READ); }\n";
        assert_eq!(check_references(&src(k2), &rights())["READ"], 1);
    }

    #[test]
    fn a_name_that_merely_starts_with_a_right_is_not_that_right_and_a_prefixed_fn_is_not_a_funnel_call()
     {
        let k = "fn a() { require_cap(CapRights::SEND_ALL); }\nfn b() { prerequire_cap(CapRights::RECV); }\nfn c() { fn_require_x(CapRights::READ); }\n";
        let c = check_references(&src(k), &rights());
        assert_eq!((c["SEND"], c["RECV"], c["READ"]), (0, 0, 0));
    }

    fn grant(expr: &str) -> Vec<(String, usize, String, String, String)> {
        vec![(
            "spawn.rs".into(),
            10,
            "Endpoint".into(),
            "X".into(),
            expr.into(),
        )]
    }
    fn counts_with(checked: &[&str]) -> BTreeMap<String, usize> {
        rights()
            .iter()
            .map(|(n, _)| (n.clone(), usize::from(checked.contains(&n.as_str()))))
            .collect()
    }

    #[test]
    fn a_grant_of_a_derived_unchecked_right_is_red_naming_the_right() {
        let e = judge(
            &rights(),
            &counts_with(&["SEND", "RECV"]),
            &grant("CapRights::SEND | CapRights::READ"),
            &[],
            &[],
        )
        .unwrap_err();
        assert!(
            e.iter()
                .any(|p| p.contains("confers `READ`") && p.contains("derived from the tree")),
            "{e:?}"
        );
        assert!(
            judge(
                &rights(),
                &counts_with(&["SEND", "RECV"]),
                &grant("CapRights::SEND"),
                &[],
                &[]
            )
            .is_ok()
        );
    }

    /// **The derivation is live, not a constant**: remove the one check that made a right checked and the grants that confer it go red.
    #[test]
    fn removing_a_rights_only_check_turns_its_grants_red_so_the_set_is_derived_and_not_remembered()
    {
        let g = grant("CapRights::RECV");
        assert!(judge(&rights(), &counts_with(&["SEND", "RECV"]), &g, &[], &[]).is_ok());
        let e = judge(&rights(), &counts_with(&["SEND"]), &g, &[], &[]).unwrap_err();
        assert!(e.iter().any(|p| p.contains("confers `RECV`")), "{e:?}");
    }

    const EX: [RequestExemption; 1] = [RequestExemption {
        path: "svc.rs",
        right: "REPLY",
        reason: "the deliberate instance",
    }];
    fn principal(t: &str) -> Vec<(String, String)> {
        vec![("svc.rs".to_string(), t.to_string())]
    }

    /// **The trap, closed:** the request parser must be shown to read requests. The deliberate instance is found and classified; remove it
    /// and the exemption is stale; classify nothing and it is a finding naming the file, the line and the right.
    #[test]
    fn the_deliberate_request_is_found_classified_and_proves_the_parser_reads_requests() {
        let c = counts_with(&["SEND", "RECV"]);
        let p = principal(
            "fn ask() -> u32 {\n    (CapRights::SEND.0 | CapRights::REPLY.0) as u32\n}\n",
        );
        let r = judge(&rights(), &c, &[], &p, &EX).unwrap();
        assert_eq!(
            (r.request_mentions, r.exempt_requests, r.request_files),
            (2, 1, 1),
            "it read the request sites"
        );
        // delete the instance: the exemption goes stale
        let e = judge(
            &rights(),
            &c,
            &[],
            &principal("fn ask() -> u32 { CapRights::SEND.0 as u32 }\n"),
            &EX,
        )
        .unwrap_err();
        assert!(e.iter().any(|x| x.contains("stale")), "{e:?}");
        // delete the exemption: a finding naming file, line and right
        let e = judge(&rights(), &c, &[], &p, &[]).unwrap_err();
        assert!(
            e.iter()
                .any(|x| x.contains("svc.rs line 2") && x.contains("`REPLY`")),
            "{e:?}"
        );
        // a NEW request for a right nothing checks is red
        let e = judge(
            &rights(),
            &c,
            &[],
            &principal("fn a() { let _ = CapRights::READ.0; }\n"),
            &EX,
        )
        .unwrap_err();
        assert!(e.iter().any(|x| x.contains("`READ`")), "{e:?}");
    }

    #[test]
    fn a_derivation_over_nothing_is_an_error_not_a_pass() {
        assert!(
            judge(&[], &BTreeMap::new(), &[], &[], &[]).unwrap_err()[0].contains("derived nothing")
        );
        let zero: BTreeMap<String, usize> = rights().iter().map(|(n, _)| (n.clone(), 0)).collect();
        assert!(
            judge(&rights(), &zero, &[], &[], &[]).unwrap_err()[0]
                .contains("reader that finds none")
        );
    }
}
