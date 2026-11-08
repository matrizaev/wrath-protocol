//! Bounded dispositions for final SPEC-068 catalog and direction review.

#![expect(
    clippy::expect_used,
    reason = "checked-in catalog, review, and coverage rows are test evidence"
)]

use std::collections::{BTreeMap, BTreeSet};

const CATALOG: &str = include_str!("fixtures/spec_010/catalog.tsv");
const ROW_REVIEW: &str = include_str!("fixtures/spec_068/catalog-row-review.tsv");
const COVERAGE: &str = include_str!("../specs/COVERAGE.md");
const NATIVE_INDEX_COUNTS: &[(&str, usize, usize, usize)] = &[
    ("0002", 61, 0, 0),
    ("000C", 91, 0, 0),
    ("001F", 3, 0, 0),
    ("0024", 21, 0, 0),
    ("0025", 2, 0, 0),
    ("0028", 6, 1, 0),
    ("002E", 2, 0, 0),
    ("002F", 1, 0, 0),
    ("0030", 12, 0, 0),
    ("0221", 0, 2, 0),
    ("02B5", 0, 17, 0),
    ("02B6", 0, 2_616, 0),
    ("03A9", 0, 0, 1),
    ("0400", 7, 0, 0),
    ("0406", 0, 0, 1),
    ("04CA", 0, 40, 0),
    ("04FC", 0, 0, 1),
];

fn columns(line: &str) -> Vec<&str> {
    line.split('|').collect()
}

fn row_field<'a>(row: &[&'a str], headers: &[&str], column: &str) -> &'a str {
    let index = headers
        .iter()
        .position(|header| *header == column)
        .expect("row has required column");
    row.get(index).copied().expect("row has required value")
}

fn catalog_field<'a>(row: &[&'a str], column: &str) -> &'a str {
    row.get(index_in_catalog(column))
        .copied()
        .expect("catalog row has required value")
}

fn native_index_counts(opcode: &str) -> (usize, usize, usize) {
    NATIVE_INDEX_COUNTS
        .iter()
        .find(|(candidate_opcode, _, _, _)| *candidate_opcode == opcode)
        .map_or(
            (0, 0, 0),
            |(_, literal_count, name_count, handler_count)| {
                (*literal_count, *name_count, *handler_count)
            },
        )
}

fn catalog_by_opcode() -> BTreeMap<&'static str, Vec<&'static str>> {
    CATALOG
        .lines()
        .skip(1)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let values: Vec<_> = line.split('|').collect();
            let opcode = values.first().copied().expect("catalog opcode column");
            (opcode, values)
        })
        .collect()
}

fn validate_review_row<'a>(
    review: &[&'a str],
    headers: &[&str],
    catalog_row: &[&str],
) -> (&'a str, &'a str) {
    let opcode = row_field(review, headers, "opcode");
    assert_eq!(
        row_field(review, headers, "canonical_name"),
        catalog_field(catalog_row, "canonical name")
    );
    assert_eq!(catalog_field(catalog_row, "codec status"), "Unimplemented");
    assert_eq!(
        catalog_field(catalog_row, "evidence status"),
        "ReviewedCatalogOnly"
    );
    for column in ["C-to-S claim", "S-to-C claim"] {
        assert_eq!(
            row_field(review, headers, column),
            catalog_field(catalog_row, column)
        );
    }
    let starting_status = row_field(review, headers, "starting_evidence_status");
    assert!(matches!(
        starting_status,
        "CatalogOnly" | "ReviewedCatalogOnly" | "LayoutCandidate"
    ));
    for column in [
        "native_review",
        "wowdecomp_review",
        "azerothcore_review",
        "wow_messages_review",
    ] {
        assert_ne!(row_field(review, headers, column), "");
    }
    assert!(row_field(review, headers, "final_disposition").starts_with("ReviewedCatalogOnly;"));

    let native_counts = (
        row_field(review, headers, "native_literal_refs")
            .parse::<usize>()
            .expect("literal-hit count is numeric"),
        row_field(review, headers, "native_name_candidates")
            .parse::<usize>()
            .expect("name-candidate count is numeric"),
        row_field(review, headers, "native_handler_registrations")
            .parse::<usize>()
            .expect("handler-registration count is numeric"),
    );
    assert_eq!(
        native_counts,
        native_index_counts(opcode),
        "counts for {opcode}"
    );
    (opcode, starting_status)
}

fn validate_coverage_row(
    opcode: &str,
    starting_status: &str,
    review: &[&str],
    headers: &[&str],
) -> bool {
    let opcode_number = u16::from_str_radix(opcode, 16).expect("hex opcode");
    let coverage = COVERAGE
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("| `0x"))
        .find(|line| line.starts_with(&format!("| `0x{opcode_number:04X}` |")))
        .expect("reviewed row has individual COVERAGE entry");
    let coverage_fields: Vec<_> = columns(coverage.trim_matches('|'))
        .into_iter()
        .map(str::trim)
        .collect();
    let owner = coverage_fields.get(3).copied().unwrap_or_default();
    if opcode == "0002" {
        assert!(owner.contains("SPEC-062"));
        assert_eq!(starting_status, "LayoutCandidate");
        assert!(row_field(review, headers, "final_disposition").contains("unadmitted"));
    } else {
        assert!(owner.contains("SPEC-064"));
    }
    assert!(
        coverage_fields
            .get(4)
            .is_some_and(|status| status.starts_with("reviewed catalog-only / nonblocking"))
    );
    assert!(coverage.contains("catalog-row-review.tsv"));
    opcode == "0002"
}

#[test]
fn every_reviewed_catalog_row_keeps_direction_and_has_bounded_evidence() {
    let catalog = catalog_by_opcode();
    let headers = ROW_REVIEW
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("# "))
        .expect("review fixture has a header");
    let headers: Vec<_> = headers.split('|').collect();
    let mut reviewed = BTreeSet::new();
    let mut starting_statuses = BTreeMap::<&str, usize>::new();
    let mut owner_rows = 0;
    let mut layout_candidate_rows = 0;

    for line in ROW_REVIEW.lines().skip(1).filter(|line| !line.is_empty()) {
        let review = columns(line);
        let opcode = row_field(&review, &headers, "opcode");
        assert!(reviewed.insert(opcode), "duplicate review row {opcode}");
        let catalog_row = catalog
            .get(opcode)
            .expect("review row exists in opcode catalog");
        let (opcode, starting_status) = validate_review_row(&review, &headers, catalog_row);
        *starting_statuses.entry(starting_status).or_default() += 1;
        if validate_coverage_row(opcode, starting_status, &review, &headers) {
            layout_candidate_rows += 1;
        } else {
            owner_rows += 1;
        }
    }

    assert_eq!(reviewed.len(), 69);
    assert_eq!(owner_rows, 68);
    assert_eq!(layout_candidate_rows, 1);
    assert_eq!(starting_statuses.get("CatalogOnly"), Some(&65));
    assert_eq!(starting_statuses.get("ReviewedCatalogOnly"), Some(&3));
    assert_eq!(starting_statuses.get("LayoutCandidate"), Some(&1));

    for (opcode, row) in &catalog {
        if row.get(index_in_catalog("codec status")) == Some(&"Unimplemented")
            && row.get(index_in_catalog("evidence status")) == Some(&"ReviewedCatalogOnly")
            && COVERAGE.lines().any(|line| {
                line.starts_with(&format!("| `0x{opcode}`")) && line.contains("SPEC-064")
            })
        {
            assert!(
                reviewed.contains(opcode),
                "missing SPEC-064 review for {opcode}"
            );
        }
    }
}

#[test]
fn former_direction_review_markers_now_have_bounded_dispositions() {
    let catalog = catalog_by_opcode();
    let expected_claims = [
        ("038E", "Catalogued", "NotIndicated"),
        ("03AE", "Unresolved", "Catalogued"),
        ("03DF", "Unresolved", "Catalogued"),
    ];

    for (opcode, client_claim, server_claim) in expected_claims {
        let row = catalog.get(opcode).expect("reviewed direction row exists");
        assert_eq!(
            row.get(index_in_catalog("evidence status")),
            Some(&"ReviewedCatalogOnly")
        );
        assert_eq!(
            row.get(index_in_catalog("codec status")),
            Some(&"Implemented")
        );
        assert_eq!(
            row.get(index_in_catalog("C-to-S claim")),
            Some(&client_claim)
        );
        assert_eq!(
            row.get(index_in_catalog("S-to-C claim")),
            Some(&server_claim)
        );

        let coverage_row = COVERAGE
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with(&format!("| `0x{opcode}` |")))
            .expect("direction-reviewed row has COVERAGE evidence");
        assert!(
            coverage_row.contains("ReviewedCatalogOnly")
                || coverage_row.contains("reviewed catalog-only")
        );
        assert!(
            coverage_row.contains("no body")
                || coverage_row.contains("no C→S body")
                || coverage_row.contains("no C→S codec/body claim")
                || coverage_row.contains("not admitted")
        );
    }
}

fn index_in_catalog(column: &str) -> usize {
    CATALOG
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("# "))
        .expect("catalog header")
        .split('|')
        .position(|header| header == column)
        .expect("catalog has required column")
}
