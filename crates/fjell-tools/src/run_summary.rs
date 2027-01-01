//! **One definition of a `test-all` run's `summary.json`** (RFC-0.56-001 D1-D8).
//!
//! `test_all` writes a [`Summary`] by serializing it; `trust_report` reads one by deserializing it ([`parse`]); and [`judge`] says whether
//! what was read is evidence that the run covered **the tier set this tree plans**. There is one type, one serializer (`serde_json`),
//! one parser, and no `contains` on a row anywhere: before this module the format had a private writer built from `format!` and `{:?}`
//! (which is Rust's debug escaping, not JSON's), a reader that matched substrings, and a third copy of the shape in the reader's tests.
//!
//! ## What a summary says
//!
//! ```text
//! { "schema_version": 1,
//!   "run": "20261208-114824",             // the run's identity: the name of the directory it was written into (D1)
//!   "planned": ["01-host-lib", ...],      // the tier ids the tree planned when the run was made (D3)
//!   "rows":    [ {"id":..,"label":..,"passed":..,"duration_ms":..,"log":..,"skip_note"?:..,"not_gated_reason"?:..}, ... ] }
//! ```
//!
//! The `planned` set is the run's **declaration of what it ran against**. A summary cannot be judged complete from its own rows alone: it
//! defines exactly the rows it carries, so "every tier it defines was gated" is true of any run with no skip row -- including one of
//! eighteen tiers. The planned set is therefore compared with the rows (D4), and with the tree being released (D5).
//!
//! ## What this module does not do
//!
//! It does not derive the tier set. `test_all::planned_tier_ids` is the one derivation; the reader is handed its answer.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;

/// The schema this writer writes and this reader reads (D6).
pub const SCHEMA_VERSION: u32 = 1;

/// Every version [`parse`] accepts. An unknown one is refused by name, never best-effort parsed.
pub const KNOWN_VERSIONS: &[u32] = &[SCHEMA_VERSION];

/// One tier's row. `skip_note` is set when the tier did not run at all; `not_gated_reason` when it ran and its outcome is excluded from
/// release gating (RFC-0.29-001 D5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub id: String,
    pub label: String,
    pub passed: bool,
    pub duration_ms: u64,
    pub log: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_gated_reason: Option<String>,
}

/// A run's summary, current schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    pub schema_version: u32,
    /// **Which run this is** (D1): the name of the run directory it was written into. The reader refuses a summary found under another
    /// name, so a summary copied into a later-named directory does not become that directory's evidence.
    pub run: String,
    /// The tier ids this tree planned when the run was made (D3).
    pub planned: Vec<String>,
    pub rows: Vec<Row>,
}

impl Summary {
    pub fn new(run: impl Into<String>, planned: Vec<String>, rows: Vec<Row>) -> Self {
        Summary {
            schema_version: SCHEMA_VERSION,
            run: run.into(),
            planned,
            rows,
        }
    }

    /// The text of `summary.json`. Serializing a `String`-and-integer type cannot fail; an error here is a bug and is not hidden.
    pub fn to_json(&self) -> String {
        let mut s = serde_json::to_string_pretty(self).expect("a Summary serializes");
        s.push('\n');
        s
    }
}

/// What [`parse`] read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    /// A current-schema summary.
    Current(Summary),
    /// The shape before this schema existed: a bare array of rows, with no declared tier set. **It can be described and is never full
    /// evidence** (D8): it cannot say what it ran against.
    PreSchema(Vec<Row>),
}

/// Why a summary was refused, by name (D6). There is no fallback: a parse failure is this, not a guess.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The text is not JSON, or is truncated; the parser's own words.
    NotJson(String),
    /// A JSON object with a `schema_version` this reader does not know. Names the version read and the versions known.
    UnknownVersion { found: String, known: Vec<u32> },
    /// A JSON object with no `schema_version`.
    NoVersion,
    /// JSON, in a known schema, that is not that schema's shape; the parser's own words.
    Malformed(String),
    /// A pre-schema array holding a row of a shape this reader does not know (the oldest summaries spell a skip `note`). It has no schema
    /// to be wrong about, and no key is guessed at: reading `note` as `skip_note` would be the guess the old reader's text search was.
    PreSchemaRow(String),
    /// JSON that is neither the current object nor the old array.
    NotASummary(&'static str),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NotJson(e) => write!(f, "not valid JSON ({e})"),
            Refusal::UnknownVersion { found, known } => write!(
                f,
                "summary schema version {found} is not known to this reader (known: {})",
                known
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Refusal::NoVersion => f.write_str("a summary object with no schema_version"),
            Refusal::Malformed(e) => write!(f, "not the shape its schema defines ({e})"),
            Refusal::PreSchemaRow(e) => write!(
                f,
                "a pre-schema array with a row of a shape this reader does not know ({e})"
            ),
            Refusal::NotASummary(what) => write!(f, "not a summary: {what}"),
        }
    }
}

/// **The one parser** (D1, D6). A truncated file, a version it does not know and a shape that is not the schema's are three named
/// refusals; none falls through to a text search.
pub fn parse(text: &str) -> Result<Parsed, Refusal> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| Refusal::NotJson(e.to_string()))?;
    match value {
        // The shape before the schema: a top-level array of rows. Read as the type it is, so a malformed legacy row is a refusal too.
        serde_json::Value::Array(_) => serde_json::from_value::<Vec<Row>>(value)
            .map(Parsed::PreSchema)
            .map_err(|e| Refusal::PreSchemaRow(e.to_string())),
        serde_json::Value::Object(ref map) => {
            // The version is read **before** anything else is interpreted: a future schema may have fields this one does not.
            let found = map.get("schema_version").ok_or(Refusal::NoVersion)?;
            match found.as_u64() {
                Some(v) if KNOWN_VERSIONS.iter().any(|k| u64::from(*k) == v) => {}
                _ => {
                    return Err(Refusal::UnknownVersion {
                        found: found.to_string(),
                        known: KNOWN_VERSIONS.to_vec(),
                    });
                }
            }
            serde_json::from_value::<Summary>(value)
                .map(Parsed::Current)
                .map_err(|e| Refusal::Malformed(e.to_string()))
        }
        _ => Err(Refusal::NotASummary(
            "the top level is neither an object nor an array",
        )),
    }
}

/// A summary **published** in the tree (RFC-0.56-002 D4), read with the provenance file beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedSummary {
    pub summary: Summary,
    /// The commit the run started at, from the provenance.
    pub commit_sha: String,
    /// Whether the tree differed from `commit_sha` when the run started -- the dirty bit travels with the sha (a sha alone is false precision).
    pub tree_dirty_at_run_time: bool,
}

/// **The published copy's own reader -- not [`crate::trust_report`]'s `read_run`, which is unchanged and still refuses a summary found
/// under another directory's name.** That refusal is what closed the copied-directory case (RFC-0.56-001 D1), and a copy published as
/// `tests/evidence/test-all/<run-id>.summary.json` (`evidence::SUMMARY_DIR`) is, by construction, not under its run's name.
///
/// So the published copy's identity is attested the way the rest of `tests/evidence/` is: by the **provenance file beside it**, whose
/// `run_id` the promotion tool read from the run's own `run-info.txt`. This reader requires that the summary's `run` equal that `run_id`,
/// that the provenance say it is a `test-all` run, and that it carry the commit and the dirty bit. A summary placed beside another run's
/// provenance, or beside none, is refused by name. **Not** covered, and not claimable: that the provenance is honest -- a hand-edited
/// sidecar passes, exactly as `tests/evidence/README.md` says of every sidecar.
pub fn read_published(
    summary_text: &str,
    provenance_text: &str,
) -> Result<PublishedSummary, String> {
    let summary = match parse(summary_text) {
        Ok(Parsed::Current(s)) => s,
        Ok(Parsed::PreSchema(_)) => {
            return Err("the published file is a pre-schema summary (no `run`, no declared tier set); a published copy is a current-schema one".into());
        }
        Err(r) => return Err(format!("the published file is not a readable summary: {r}")),
    };
    let field = |k: &str| -> Option<String> {
        provenance_text.lines().find_map(|l| {
            let (key, v) = l.split_once('=')?;
            (key.trim() == k).then(|| v.trim().to_string())
        })
    };
    let Some(run_id) = field("run_id") else {
        return Err(
            "its provenance file has no `run_id`, so the copy's identity is unattested".into(),
        );
    };
    if run_id != summary.run {
        return Err(format!(
            "the summary says it is run {:?} and the provenance beside it says run {run_id:?}: a summary published beside another run's provenance",
            summary.run
        ));
    }
    match field("profile").as_deref() {
        Some("test-all") => {}
        other => {
            return Err(format!(
                "its provenance names profile {other:?}, not `test-all`: this is not the record of a full-runner run"
            ));
        }
    }
    let Some(commit_sha) = field("commit_sha").filter(|c| !c.is_empty()) else {
        return Err("its provenance carries no `commit_sha`".into());
    };
    let Some(tree_dirty_at_run_time) = field("tree_dirty_at_run_time").and_then(|v| v.parse().ok())
    else {
        return Err("its provenance carries no readable `tree_dirty_at_run_time`: a commit sha without the dirty bit names a tree that may not have been that sha".into());
    };
    Ok(PublishedSummary {
        summary,
        commit_sha,
        tree_dirty_at_run_time,
    })
}

/// What a run covered, counted from its rows. Meaningful only inside [`Judgement::Full`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    /// The schema version the summary was read under.
    pub schema_version: u32,
    /// How many tier ids the run declared and the tree plans -- equal sets, so one number.
    pub planned: usize,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    /// Ran for real, outcome excluded from release gating (RFC-0.29-001 D5).
    pub not_gated: usize,
}

/// **The comparison the reader made, and its result** (D4, D5). Each non-`Full` variant names what differed -- the tiers, not a count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Judgement {
    /// Full evidence: the declared plan equals the ids the rows carry, equals this tree's plan, and no row is a skip.
    Full(Coverage),
    /// The summary is the shape before the schema and cannot say what it ran against (D8).
    PreSchema { rows: usize },
    /// A current summary that declares no tier set at all.
    NoPlanDeclared,
    /// The rows do not match the run's own declaration: a planned tier with no row, a row outside the plan, or a tier twice.
    RowsDifferFromPlan {
        missing: Vec<String>,
        extra: Vec<String>,
        repeated: Vec<String>,
    },
    /// The tiers that did not run (a row carrying `skip_note`: `--no-qemu`, a prior build failure, QEMU missing).
    Skipped { tiers: Vec<String> },
    /// The run's declared plan is not this tree's: evidence from **an older (or different) tier set** (D5).
    Stale {
        declared: usize,
        tree: usize,
        only_in_run: Vec<String>,
        only_in_tree: Vec<String>,
    },
}

fn names<'a>(it: impl Iterator<Item = &'a str>) -> Vec<String> {
    it.map(str::to_string).collect()
}

/// Judge a parsed summary against `tree_planned`, **the tier ids this tree plans** (`test_all::planned_tier_ids`). The caller supplies the
/// tree's set; this function derives none, so there is one definition of the tier set and it is the one the run uses.
///
/// The order is the order of the questions: does the pre-schema shape declare anything (no); do the rows match the declaration; did every
/// row run; is the declaration this tree's.
pub fn judge(parsed: &Parsed, tree_planned: &[String]) -> Judgement {
    let summary = match parsed {
        Parsed::PreSchema(rows) => return Judgement::PreSchema { rows: rows.len() },
        Parsed::Current(s) => s,
    };
    if summary.planned.is_empty() {
        return Judgement::NoPlanDeclared;
    }
    let declared: BTreeSet<&str> = summary.planned.iter().map(String::as_str).collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut repeated: BTreeSet<&str> = BTreeSet::new();
    for r in &summary.rows {
        if !seen.insert(r.id.as_str()) {
            repeated.insert(r.id.as_str());
        }
    }
    let missing = names(declared.difference(&seen).copied());
    let extra = names(seen.difference(&declared).copied());
    if !missing.is_empty() || !extra.is_empty() || !repeated.is_empty() {
        return Judgement::RowsDifferFromPlan {
            missing,
            extra,
            repeated: names(repeated.into_iter()),
        };
    }
    let skipped: Vec<String> = summary
        .rows
        .iter()
        .filter(|r| r.skip_note.is_some())
        .map(|r| r.id.clone())
        .collect();
    if !skipped.is_empty() {
        return Judgement::Skipped { tiers: skipped };
    }
    let tree: BTreeSet<&str> = tree_planned.iter().map(String::as_str).collect();
    if declared != tree {
        return Judgement::Stale {
            declared: declared.len(),
            tree: tree.len(),
            only_in_run: names(declared.difference(&tree).copied()),
            only_in_tree: names(tree.difference(&declared).copied()),
        };
    }
    let count = |keep: fn(&Row) -> bool| summary.rows.iter().filter(|r| keep(r)).count();
    Judgement::Full(Coverage {
        schema_version: summary.schema_version,
        planned: declared.len(),
        total: summary.rows.len(),
        not_gated: count(|r| r.not_gated_reason.is_some()),
        passed: count(|r| r.not_gated_reason.is_none() && r.passed),
        failed: count(|r| r.not_gated_reason.is_none() && !r.passed),
    })
}

/// How many names a one-line description lists before saying how many more there are.
const LISTED: usize = 6;

fn list(v: &[String]) -> String {
    let shown = v
        .iter()
        .take(LISTED)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if v.len() > LISTED {
        format!("{shown}, and {} more", v.len() - LISTED)
    } else {
        shown
    }
}

impl Judgement {
    /// The comparison that was made and what it found, in words for the report (D4: §6 prints the comparison, not a count).
    pub fn said(&self) -> String {
        match self {
            Judgement::Full(c) => format!(
                "the run's declared tier set ({n} ids) equals the ids its rows carry and equals this tree's planned set; no row is a skip",
                n = c.planned
            ),
            Judgement::PreSchema { rows } => format!(
                "pre-schema evidence: {rows} rows and no declared tier set, so it cannot be compared with this tree's; never cited as full coverage"
            ),
            Judgement::NoPlanDeclared => {
                "a current-schema summary that declares no tier set; nothing to compare its rows with".to_string()
            }
            Judgement::RowsDifferFromPlan {
                missing,
                extra,
                repeated,
            } => {
                let mut parts = Vec::new();
                if !missing.is_empty() {
                    parts.push(format!("planned with no row: {}", list(missing)));
                }
                if !extra.is_empty() {
                    parts.push(format!("a row outside the plan: {}", list(extra)));
                }
                if !repeated.is_empty() {
                    parts.push(format!("a tier with more than one row: {}", list(repeated)));
                }
                format!("the rows differ from the run's own declared tier set -- {}", parts.join("; "))
            }
            Judgement::Skipped { tiers } => format!(
                "{} tier(s) did not run: {}",
                tiers.len(),
                list(tiers)
            ),
            Judgement::Stale {
                declared,
                tree,
                only_in_run,
                only_in_tree,
            } => {
                let mut parts = Vec::new();
                if !only_in_run.is_empty() {
                    parts.push(format!("in the run, not in this tree: {}", list(only_in_run)));
                }
                if !only_in_tree.is_empty() {
                    parts.push(format!("in this tree, not in the run: {}", list(only_in_tree)));
                }
                format!(
                    "stale: evidence from an older tier set -- the run declares {declared} tiers, this tree plans {tree}; {}",
                    parts.join("; ")
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str) -> Row {
        Row {
            id: id.into(),
            label: format!("tier {id}"),
            passed: true,
            duration_ms: 7,
            log: format!("{id}.log"),
            skip_note: None,
            not_gated_reason: None,
        }
    }
    fn ids(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("t{i:02}")).collect()
    }
    fn run(n: usize) -> Summary {
        Summary::new("r", ids(n), ids(n).iter().map(|i| row(i)).collect())
    }

    // ── D1, D7: the type round-trips, and the validity test parses ───────────────────────────────

    #[test]
    fn a_summary_round_trips_through_the_one_parser() {
        let mut s = run(3);
        s.rows[1].not_gated_reason = Some("no emitting scenario yet".into());
        s.rows[2].passed = false;
        s.rows[2].skip_note = Some("skipped via --no-qemu".into());
        assert_eq!(parse(&s.to_json()), Ok(Parsed::Current(s)));
    }

    /// **D7, and the case that breaks the writer this replaced.** A label with a control character, a quote, a backslash and a non-ASCII
    /// character is written and read back as itself. `format!("{:?}", ..)` wrote `\u{1f}` for the first, which is not JSON.
    #[test]
    fn a_label_with_control_characters_round_trips() {
        let mut s = run(1);
        s.rows[0].label = "tier\u{1f}label \"q\" \\ \u{7f} é\n".into();
        s.rows[0].log = "dir\u{1f}/x.log".into();
        let json = s.to_json();
        assert!(
            !json.contains("\\u{"),
            "Rust debug escapes are not JSON: {json}"
        );
        assert!(json.contains("\\u001f"), "{json}");
        assert_eq!(parse(&json), Ok(Parsed::Current(s)));
    }

    /// A label that spells the old reader's key cannot make a row look like a skip: the row is a value, not a line of text.
    #[test]
    fn a_label_that_spells_a_key_is_only_a_label() {
        let mut s = run(2);
        s.rows[0].label = "x\",\"skip_note\":\"y".into();
        let Ok(Parsed::Current(back)) = parse(&s.to_json()) else {
            panic!("did not parse");
        };
        assert_eq!(back.rows[0].skip_note, None);
        assert_eq!(
            judge(&Parsed::Current(back), &ids(2)),
            judge(&Parsed::Current(s), &ids(2))
        );
    }

    #[test]
    fn the_json_is_one_object_with_the_schema_first() {
        let json = run(1).to_json();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["schema_version"], SCHEMA_VERSION);
        assert_eq!(v["run"], "r");
        assert!(v["planned"].is_array() && v["rows"].is_array());
        // a summary that does not say which run it is, is not this schema's shape
        let mut anonymous = v.clone();
        anonymous.as_object_mut().unwrap().remove("run");
        assert!(matches!(
            parse(&anonymous.to_string()),
            Err(Refusal::Malformed(ref why)) if why.contains("run")
        ));
        // an absent optional key is absent, not null
        assert!(v["rows"][0].get("skip_note").is_none(), "{json}");
    }

    // ── D6: the parser refuses by name ───────────────────────────────────────────────────────────

    #[test]
    fn a_truncated_summary_is_refused_as_not_json() {
        let json = run(3).to_json();
        for cut in [0, 1, json.len() / 2, json.len() - 3] {
            let Err(Refusal::NotJson(why)) = parse(&json[..cut]) else {
                panic!("cut at {cut} was not refused as not-JSON");
            };
            assert!(!why.is_empty());
        }
    }

    #[test]
    fn an_unknown_schema_version_is_refused_naming_both() {
        let mut v: serde_json::Value = serde_json::from_str(&run(1).to_json()).unwrap();
        for found in [
            serde_json::json!(2),
            serde_json::json!(0),
            serde_json::json!("1"),
            serde_json::json!(null),
        ] {
            v["schema_version"] = found.clone();
            // a future schema may carry fields this one does not: the version is read first
            v["a_field_of_a_later_schema"] = serde_json::json!(true);
            let Err(r @ Refusal::UnknownVersion { .. }) = parse(&v.to_string()) else {
                panic!("{found} was not refused as an unknown version");
            };
            let said = r.to_string();
            assert!(said.contains(&found.to_string()), "{said}");
            assert!(said.contains(&format!("known: {SCHEMA_VERSION}")), "{said}");
        }
    }

    #[test]
    fn an_object_with_no_version_a_wrong_shape_and_a_non_summary_are_each_named() {
        assert_eq!(parse("{}"), Err(Refusal::NoVersion));
        assert!(matches!(
            parse(r#"{"schema_version":1,"run":"r","planned":[],"rows":[{"id":"a"}]}"#),
            Err(Refusal::Malformed(_))
        ));
        assert!(matches!(
            parse(r#"{"schema_version":1,"run":"r","planned":[],"rows":[],"surprise":1}"#),
            Err(Refusal::Malformed(_))
        ));
        assert!(matches!(parse("3"), Err(Refusal::NotASummary(_))));
        assert!(matches!(parse(""), Err(Refusal::NotJson(_))));
        // the pre-schema shape is a shape too: a malformed row in it is refused, not skipped
        assert!(matches!(
            parse(r#"[{"id":"a"}]"#),
            Err(Refusal::PreSchemaRow(_))
        ));
        // the oldest shape, as it is on disk: a skip spelled `note`. Refused by name, not read as a failure and not guessed at.
        let oldest = r#"[{"id":"skip","label":"QEMU smoke: m8","passed":false,"duration_ms":0,"log":"","note":"skipped"}]"#;
        let Err(refusal) = parse(oldest) else {
            panic!("the `note` shape was read");
        };
        let said = refusal.to_string();
        assert!(
            said.contains("pre-schema") && said.contains("`note`"),
            "{said}"
        );
    }

    #[test]
    fn the_pre_schema_shape_is_read_and_is_never_full() {
        let legacy = r#"[
  {"id":"01-host-lib","label":"Host library tests","passed":true,"duration_ms":1,"log":"a.log"},
  {"id":"skip","label":"QEMU smoke: m8","passed":false,"duration_ms":0,"log":"","skip_note":"skipped via --no-qemu"}
]
"#;
        let parsed = parse(legacy).expect("the old shape is readable");
        assert!(matches!(&parsed, Parsed::PreSchema(r) if r.len() == 2));
        // even handed a "tree plan" that matches its two ids, it cannot be full: it declares nothing
        assert_eq!(
            judge(&parsed, &["01-host-lib".into(), "skip".into()]),
            Judgement::PreSchema { rows: 2 }
        );
    }

    // ── D3, D4, D5: the comparison ───────────────────────────────────────────────────────────────

    #[test]
    fn a_run_that_covers_the_trees_plan_is_full() {
        let mut s = run(4);
        s.rows[1].passed = false;
        s.rows[2].not_gated_reason = Some("disclosed".into());
        assert_eq!(
            judge(&Parsed::Current(s), &ids(4)),
            Judgement::Full(Coverage {
                schema_version: SCHEMA_VERSION,
                planned: 4,
                total: 4,
                passed: 2,
                failed: 1,
                not_gated: 1
            })
        );
    }

    /// **The tautology, gone.** Every row gated, no skip row, internally consistent -- and eighteen tiers against a tree that plans
    /// forty-eight. The old rule accepted this by construction; this one names what is missing.
    #[test]
    fn an_internally_consistent_run_of_eighteen_tiers_is_not_the_trees_forty_eight() {
        let j = judge(&Parsed::Current(run(18)), &ids(48));
        let Judgement::Stale {
            declared,
            tree,
            only_in_run,
            only_in_tree,
        } = &j
        else {
            panic!("{j:?}");
        };
        assert_eq!((*declared, *tree), (18, 48));
        assert!(only_in_run.is_empty());
        assert_eq!(only_in_tree.len(), 30);
        assert!(only_in_tree.contains(&"t47".to_string()));
        let said = j.said();
        assert!(
            said.contains("18")
                && said.contains("48")
                && said.contains("t18")
                && said.contains("and 24 more"),
            "{said}"
        );
        // the control: the same shape at forty-eight is accepted
        assert!(matches!(
            judge(&Parsed::Current(run(48)), &ids(48)),
            Judgement::Full(Coverage { total: 48, .. })
        ));
    }

    /// D4: a run missing one planned tier is refused and **the tier is named**, not counted.
    #[test]
    fn a_run_missing_one_planned_tier_names_it() {
        let mut s = run(5);
        s.rows.remove(3);
        let j = judge(&Parsed::Current(s), &ids(5));
        assert_eq!(
            j,
            Judgement::RowsDifferFromPlan {
                missing: vec!["t03".into()],
                extra: vec![],
                repeated: vec![]
            }
        );
        assert!(
            j.said().contains("planned with no row: t03"),
            "{}",
            j.said()
        );
    }

    #[test]
    fn a_row_outside_the_plan_and_a_tier_twice_are_each_named() {
        let mut s = run(3);
        s.rows.push(row("04-qemu-build"));
        s.rows.push(row("t01"));
        let j = judge(&Parsed::Current(s), &ids(3));
        assert_eq!(
            j,
            Judgement::RowsDifferFromPlan {
                missing: vec![],
                extra: vec!["04-qemu-build".into()],
                repeated: vec!["t01".into()]
            }
        );
    }

    /// A tier with two rows, and nothing else different: the sets are equal, so only a count of the rows would see it.
    #[test]
    fn a_tier_with_two_rows_is_named_even_when_the_sets_are_equal() {
        let mut s = run(3);
        s.rows.push(row("t01"));
        assert_eq!(
            judge(&Parsed::Current(s), &ids(3)),
            Judgement::RowsDifferFromPlan {
                missing: vec![],
                extra: vec![],
                repeated: vec!["t01".into()]
            }
        );
    }

    #[test]
    fn a_skipped_tier_is_named_and_the_run_is_not_full() {
        let mut s = run(4);
        s.rows[2].skip_note = Some("skipped via --no-qemu".into());
        s.rows[3].skip_note = Some("skipped via --no-qemu".into());
        assert_eq!(
            judge(&Parsed::Current(s), &ids(4)),
            Judgement::Skipped {
                tiers: vec!["t02".into(), "t03".into()]
            }
        );
    }

    /// D5: a run whose declared plan is not the tree's -- a tier added **or removed** since -- is stale and names the difference.
    #[test]
    fn a_run_of_an_older_tier_set_is_stale_in_both_directions() {
        let mut tree = ids(4);
        tree.remove(1); // a tier removed from the tree since the run
        tree.push("t99".into()); // and one added
        let j = judge(&Parsed::Current(run(4)), &tree);
        assert_eq!(
            j,
            Judgement::Stale {
                declared: 4,
                tree: 4,
                only_in_run: vec!["t01".into()],
                only_in_tree: vec!["t99".into()]
            }
        );
        assert!(j.said().starts_with("stale:"), "{}", j.said());
    }

    #[test]
    fn a_summary_that_declares_nothing_is_not_judged_by_its_rows() {
        let s = Summary::new("r", vec![], vec![row("a")]);
        assert_eq!(
            judge(&Parsed::Current(s), &["a".into()]),
            Judgement::NoPlanDeclared
        );
    }

    #[test]
    fn a_long_difference_is_listed_in_part_and_says_how_many_more() {
        let j = judge(&Parsed::Current(run(1)), &ids(30));
        let said = j.said();
        assert!(said.contains("and 23 more"), "{said}");
    }

    // ── RFC-0.56-002 D4: the published copy has its own reader, and identity comes from the provenance ─────────────────────────────

    fn provenance(run: &str, profile: &str, dirty: &str) -> String {
        format!(
            "run_id = {run}\nprofile = {profile}\ncommit_sha = abc\ntree_dirty_at_run_time = {dirty}\nemulator = e\ncommand = c\ninstrumented = none\ntoolchain = t\n"
        )
    }

    #[test]
    fn a_published_copy_is_read_with_the_commit_and_the_dirty_bit() {
        let r = read_published(&run(3).to_json(), &provenance("r", "test-all", "true")).unwrap();
        assert_eq!(r.summary, run(3));
        assert_eq!(
            (r.commit_sha.as_str(), r.tree_dirty_at_run_time),
            ("abc", true)
        );
    }

    /// The identity is the provenance's: a summary beside another run's provenance is refused **by name**, which is the published-location
    /// form of what `read_run` does for a copied directory -- and `read_run` itself is not loosened to allow this path.
    #[test]
    fn a_summary_beside_another_runs_provenance_is_refused_and_so_is_every_missing_attestation() {
        let json = run(2).to_json();
        let e = read_published(&json, &provenance("other", "test-all", "false")).unwrap_err();
        assert!(
            e.contains("\"r\"")
                && e.contains("\"other\"")
                && e.contains("another run's provenance"),
            "{e}"
        );
        let e = read_published(&json, &provenance("r", "boot-control", "false")).unwrap_err();
        assert!(e.contains("not `test-all`"), "{e}");
        let no_id = "profile = test-all\ncommit_sha = a\ntree_dirty_at_run_time = false\n";
        assert!(
            read_published(&json, no_id)
                .unwrap_err()
                .contains("no `run_id`")
        );
        let no_dirty = "run_id = r\nprofile = test-all\ncommit_sha = a\n";
        assert!(
            read_published(&json, no_dirty)
                .unwrap_err()
                .contains("dirty bit")
        );
        let bad_dirty = provenance("r", "test-all", "maybe");
        assert!(
            read_published(&json, &bad_dirty)
                .unwrap_err()
                .contains("dirty bit")
        );
        let no_sha = "run_id = r\nprofile = test-all\ntree_dirty_at_run_time = false\n";
        assert!(
            read_published(&json, no_sha)
                .unwrap_err()
                .contains("no `commit_sha`")
        );
    }

    #[test]
    fn a_published_pre_schema_or_unparseable_file_is_refused() {
        let pre = r#"[{"id":"a","label":"a","passed":true,"duration_ms":1,"log":"a.log"}]"#;
        assert!(
            read_published(pre, &provenance("r", "test-all", "false"))
                .unwrap_err()
                .contains("pre-schema")
        );
        assert!(
            read_published("{", &provenance("r", "test-all", "false"))
                .unwrap_err()
                .contains("not a readable summary")
        );
    }
}
