//! The published catalog page and the typed emitters are written by hand. These tests compare both with `CATALOG_V1`.

use fjell_semantic_v1::catalog::{CATALOG_RANGES, CATALOG_V1};

const PAGE: &str = include_str!("../../../docs/src/api/semantic-catalog.md");
const EMITTERS: &str = include_str!("../src/emitters.rs");

fn emitter_name(symbol: &str) -> String {
    format!("emit_{}", symbol.to_lowercase().replace('.', "_"))
}

/// The page's rows, without the *When* column.
fn rows(page: &str) -> Vec<String> {
    page.lines()
        .filter(|l| l.starts_with("| 0x"))
        .map(|l| l.split('|').take(4).collect::<Vec<_>>().join("|"))
        .collect()
}

fn expected_rows() -> Vec<String> {
    CATALOG_V1
        .iter()
        .map(|e| {
            format!(
                "| 0x{:04X} | {} | `{}` ",
                e.tag,
                e.name,
                emitter_name(e.name)
            )
        })
        .collect()
}

#[test]
fn the_page_lists_the_catalog_and_nothing_else() {
    assert_eq!(rows(PAGE), expected_rows());
}

#[test]
fn each_domain_on_the_page_has_the_catalogs_range() {
    let mut seen = 0;
    for line in PAGE
        .lines()
        .filter(|l| l.starts_with("## ") && l.contains(" domain ("))
    {
        let domain = line[3..].split(' ').next().unwrap();
        let r = CATALOG_RANGES
            .iter()
            .find(|r| r.domain == domain)
            .unwrap_or_else(|| panic!("the catalog has no domain {domain}"));
        assert_eq!(
            line,
            format!(
                "## {domain} domain (tags 0x{:04X}–0x{:04X})",
                r.range_start, r.range_end
            )
        );
        seen += 1;
    }
    let domains: std::collections::BTreeSet<_> = CATALOG_V1
        .iter()
        .map(|e| e.name.split('.').next().unwrap())
        .collect();
    assert_eq!(
        seen,
        domains.len(),
        "every domain with an entry has a heading"
    );
}

#[test]
fn each_entry_has_one_emitter_that_encodes_its_tag() {
    let bodies: Vec<&str> = EMITTERS.split("\npub fn emit_").skip(1).collect();
    assert_eq!(bodies.len(), CATALOG_V1.len());
    for e in CATALOG_V1 {
        let name = emitter_name(e.name);
        let body = bodies
            .iter()
            .find(|b| b.starts_with(&format!("{}(", &name["emit_".len()..])))
            .unwrap_or_else(|| panic!("no `{name}`"));
        let body = &body[..body.find("\n}").unwrap()];
        assert!(
            body.contains(&format!("encode(0x{:04X},", e.tag)),
            "`{name}` does not encode 0x{:04X}",
            e.tag
        );
    }
}

/// The control: a wrong symbol on the page is not the catalog's row.
#[test]
fn a_changed_row_is_seen() {
    let changed = PAGE.replacen("UPDATE.STAGING_STARTED", "UPDATE.STAGING_BEGUN", 1);
    assert_ne!(rows(&changed), expected_rows());
}
