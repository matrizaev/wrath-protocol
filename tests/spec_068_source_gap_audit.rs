//! Row-by-row reconciliation of the pinned gtker opcode-map gap.

#![expect(
    clippy::expect_used,
    reason = "checked-in opcode and coverage inventories are test evidence"
)]

use std::collections::{BTreeMap, BTreeSet};

const CATALOG: &str = include_str!("fixtures/spec_010/catalog.tsv");
const GTKER_MAP: &str = include_str!("fixtures/spec_068/gtker-opcode-map.tsv");
const COVERAGE: &str = include_str!("../specs/COVERAGE.md");

fn hex_opcode(value: &str) -> u16 {
    u16::from_str_radix(value, 16).expect("checked-in opcode is hexadecimal")
}

#[expect(
    clippy::too_many_lines,
    reason = "one row-by-row audit keeps all gtker-gap evidence checks visible"
)]
#[test]
fn every_gtker_gap_slot_has_individual_catalog_and_coverage_evidence() {
    let mut gtker_names = BTreeMap::new();
    for line in GTKER_MAP.lines().skip(1).filter(|line| !line.is_empty()) {
        let (opcode, name) = line
            .split_once('|')
            .expect("gtker map fixture has value/name columns");
        assert!(
            gtker_names.insert(hex_opcode(opcode), name).is_none(),
            "gtker opcode map has a duplicate value: {opcode}"
        );
    }
    assert_eq!(gtker_names.len(), 907);

    let mut coverage_rows = BTreeMap::<u16, Vec<Vec<&str>>>::new();
    let mut in_world_inventory = false;
    for line in COVERAGE.lines().map(str::trim) {
        if line == "## World opcode inventory" {
            in_world_inventory = true;
            continue;
        }
        if in_world_inventory && line.starts_with("## ") {
            break;
        }
        if !in_world_inventory || !line.starts_with("| `0x") {
            continue;
        }
        let fields: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
        let opcode_text = fields
            .first()
            .and_then(|value| value.strip_prefix('`'))
            .and_then(|value| value.strip_prefix("0x"))
            .and_then(|value| value.strip_suffix('`'))
            .expect("coverage row starts with a hexadecimal opcode");
        let opcode = hex_opcode(opcode_text);
        coverage_rows.entry(opcode).or_default().push(fields);
    }

    let catalog_lines: Vec<_> = CATALOG.lines().collect();
    let header = catalog_lines
        .first()
        .and_then(|line| line.strip_prefix("# "))
        .expect("catalog fixture has its declared column header");
    let headers: Vec<_> = header.split('|').collect();
    let mut catalog_opcodes = BTreeSet::new();
    let mut gap_opcodes = BTreeSet::new();
    let mut evidence_statuses = BTreeMap::<&str, usize>::new();
    let mut codec_statuses = BTreeMap::<&str, usize>::new();

    for line in catalog_lines.iter().skip(1).filter(|line| !line.is_empty()) {
        let values: Vec<_> = line.split('|').collect();
        let value = |column: &str| {
            let index = headers
                .iter()
                .position(|header| *header == column)
                .expect("catalog header names expected evidence field");
            values
                .get(index)
                .copied()
                .expect("catalog row has all fields")
        };
        let opcode_text = value("value");
        let opcode = hex_opcode(opcode_text);
        assert!(
            catalog_opcodes.insert(opcode),
            "duplicate catalog row {opcode_text}"
        );

        let evidence_status = value("evidence status");
        let codec_status = value("codec status");
        *evidence_statuses.entry(evidence_status).or_default() += 1;
        *codec_statuses.entry(codec_status).or_default() += 1;

        if gtker_names.contains_key(&opcode) {
            continue;
        }
        assert!(gap_opcodes.insert(opcode));

        let coverage = coverage_rows
            .get(&opcode)
            .expect("each gtker-gap opcode has its own COVERAGE.md row");
        let requires_client_to_server = value("C-to-S claim") == "Catalogued";
        let requires_server_to_client = value("S-to-C claim") == "Catalogued";
        for row in coverage {
            assert_eq!(
                row.get(1).map(|name| name.trim_matches('`')),
                Some(value("canonical name")),
                "coverage canonical name for {opcode_text}"
            );
            assert!(
                row.get(3).is_some_and(|owner| owner.starts_with("[SPEC-")),
                "gap row {opcode_text} has canonical owner"
            );
            assert!(
                row.get(4).is_some_and(|status| !status.is_empty())
                    && row.get(5).is_some_and(|evidence| !evidence.is_empty())
                    && row.last().is_some_and(|sources| !sources.is_empty()),
                "gap row {opcode_text} has per-row codec, layout, and source evidence"
            );
        }
        if requires_client_to_server {
            assert!(
                coverage.iter().any(|row| {
                    row.get(2)
                        .is_some_and(|direction| direction.contains("C→S"))
                }),
                "gap row {opcode_text} has catalogued C→S direction"
            );
        }
        if requires_server_to_client {
            assert!(
                coverage.iter().any(|row| {
                    row.get(2)
                        .is_some_and(|direction| direction.contains("S→C"))
                }),
                "gap row {opcode_text} has catalogued S→C direction"
            );
        }
    }

    assert_eq!(catalog_opcodes.len(), 1_310);
    assert!(
        gtker_names
            .keys()
            .all(|opcode| catalog_opcodes.contains(opcode))
    );
    assert_eq!(gap_opcodes.len(), 403);
    assert_eq!(evidence_statuses.get("CatalogOnly"), Some(&83));
    assert_eq!(evidence_statuses.get("ReviewedCatalogOnly"), Some(&290));
    assert_eq!(evidence_statuses.get("LayoutCandidate"), Some(&858));
    assert_eq!(evidence_statuses.get("CorrectionRequired"), Some(&79));
    assert_eq!(evidence_statuses.get("DirectionReviewRequired"), None);
    assert_eq!(codec_statuses.get("Implemented"), Some(&1_023));
    assert_eq!(codec_statuses.get("Unimplemented"), Some(&287));
}
