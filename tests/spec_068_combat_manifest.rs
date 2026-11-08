//! Exhaustive SPEC-032 manifest witnesses through public server dispatch.

#![expect(
    clippy::expect_used,
    reason = "manifest and fixture rows are checked-in test data"
)]
#![expect(
    clippy::indexing_slicing,
    reason = "fixture-index markdown rows are checked against the fixed two-column table"
)]

use std::collections::{BTreeMap, BTreeSet};

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::ServerDecodeContext;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::framing::{ServerWorldMessage, WorldDecodeLimits, decode_server_body};
use wrath_protocol::world::opcode::ServerOpcode;

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const FIXTURE_INDEX: &str = include_str!("fixtures/spec_032/README.md");

const SERVER: &[(u16, &str)] = &[
    (0x0150, "SmsgSpellHealLog"),
    (0x0151, "SmsgSpellEnergizeLog"),
    (0x01D7, "SmsgEnchantmentLog"),
    (0x01F5, "SmsgPartyKillLog"),
    (0x024B, "SmsgSpellLogMiss"),
    (0x024C, "SmsgSpellLogExecute"),
    (0x024E, "SmsgPeriodicAuraLog"),
    (0x024F, "SmsgSpellDamageShield"),
    (0x0250, "SmsgSpellNonMeleeDamageLog"),
    (0x0261, "SmsgCombatEventFailed"),
    (0x0262, "SmsgDispelFailed"),
    (0x0263, "SmsgSpellOrDamageImmune"),
    (0x027B, "SmsgSpellDispelLog"),
    (0x027C, "SmsgDamageCalcLog"),
    (0x032F, "SmsgSpellInstakillLog"),
    (0x0333, "SmsgSpellStealLog"),
    (0x0482, "SmsgHighestThreatUpdate"),
    (0x0483, "SmsgThreatUpdate"),
    (0x0484, "SmsgThreatRemove"),
    (0x0485, "SmsgThreatClear"),
    (0x0514, "SmsgCombatLogMultiple"),
];

fn fixture_index() -> BTreeMap<u16, Vec<String>> {
    let mut fixtures = BTreeMap::new();
    for line in FIXTURE_INDEX
        .lines()
        .filter(|line| line.starts_with("| `S032-"))
    {
        let fields: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        assert!(
            fields.len() >= 2,
            "fixture index row has ID and path columns"
        );
        let id = fields[0].trim_matches('`');
        if id.contains("CAPACITY-OVERFLOW") || (id.starts_with("S032-0514-") && id.contains("-14F"))
        {
            continue;
        }
        let file = fields[1].trim_matches('`');
        let opcode = u16::from_str_radix(id.split('-').nth(1).expect("fixture ID has opcode"), 16)
            .expect("fixture ID opcode is hexadecimal");
        fixtures
            .entry(opcode)
            .or_insert_with(Vec::new)
            .push(format!("{id}@tests/fixtures/spec_032/{file}"));
    }
    fixtures
}

fn body(path: &str) -> Vec<u8> {
    assert!(path.starts_with("tests/fixtures/spec_032/"));
    std::fs::read_to_string(path)
        .expect("manifest fixture path exists")
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture contains hexadecimal octets"))
        .collect()
}

fn server_variant_matches(opcode: u16, message: &ServerWorldMessage) -> bool {
    let ServerWorldMessage::Payload(payload) = message else {
        return false;
    };
    match opcode {
        0x0150 => matches!(payload, ServerWorldPayload::SmsgSpellHealLog(_)),
        0x0151 => matches!(payload, ServerWorldPayload::SmsgSpellEnergizeLog(_)),
        0x01D7 => matches!(payload, ServerWorldPayload::SmsgEnchantmentLog(_)),
        0x01F5 => matches!(payload, ServerWorldPayload::SmsgPartyKillLog(_)),
        0x024B => matches!(payload, ServerWorldPayload::SmsgSpellLogMiss(_)),
        0x024C => matches!(payload, ServerWorldPayload::SmsgSpellLogExecute(_)),
        0x024E => matches!(payload, ServerWorldPayload::SmsgPeriodicAuraLog(_)),
        0x024F => matches!(payload, ServerWorldPayload::SmsgSpellDamageShield(_)),
        0x0250 => matches!(payload, ServerWorldPayload::SmsgSpellNonMeleeDamageLog(_)),
        0x0261 => matches!(payload, ServerWorldPayload::SmsgCombatEventFailed(_)),
        0x0262 => matches!(payload, ServerWorldPayload::SmsgDispelFailed(_)),
        0x0263 => matches!(payload, ServerWorldPayload::SmsgSpellOrDamageImmune(_)),
        0x027B => matches!(payload, ServerWorldPayload::SmsgSpellDispelLog(_)),
        0x027C => matches!(payload, ServerWorldPayload::SmsgDamageCalcLog(_)),
        0x032F => matches!(payload, ServerWorldPayload::SmsgSpellInstakillLog(_)),
        0x0333 => matches!(payload, ServerWorldPayload::SmsgSpellStealLog(_)),
        0x0482 => matches!(payload, ServerWorldPayload::SmsgHighestThreatUpdate(_)),
        0x0483 => matches!(payload, ServerWorldPayload::SmsgThreatUpdate(_)),
        0x0484 => matches!(payload, ServerWorldPayload::SmsgThreatRemove(_)),
        0x0485 => matches!(payload, ServerWorldPayload::SmsgThreatClear(_)),
        0x0514 => matches!(payload, ServerWorldPayload::SmsgCombatLogMultiple(_)),
        _ => false,
    }
}

#[test]
fn every_spec032_manifest_row_matches_typed_dispatch_and_owner_literals() {
    let rows: Vec<Vec<&'static str>> = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| -> Vec<&'static str> { line.split('\t').collect() })
        .filter(|fields| fields.get(6).copied() == Some("SPEC-032"))
        .collect();
    assert_eq!(rows.len(), SERVER.len());
    let expected_fixtures = fixture_index();
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut seen = BTreeSet::new();

    for row in rows {
        let opcode = u16::from_str_radix(row[2].strip_prefix("0x").expect("hex opcode prefix"), 16)
            .expect("manifest opcode is hexadecimal");
        let variant = SERVER
            .iter()
            .find_map(|(candidate, variant)| (*candidate == opcode).then_some(*variant))
            .expect("opcode belongs to SPEC-032 server inventory");
        assert!(seen.insert(opcode), "duplicate SPEC-032 opcode");
        assert_eq!(row[0], "world");
        assert_eq!(row[1], "16");
        assert_eq!(row[3], "S2C");
        assert_eq!(
            row[4],
            format!("wrath_protocol::world::messages::combat_logs::{variant}")
        );
        assert_eq!(
            row[5],
            format!(
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{variant}"
            )
        );
        assert_eq!(row[7], "empty");
        assert_eq!(row[8], "ZlibCompressionLevel::None");

        let references: Vec<String> = row[9].split(';').map(str::to_owned).collect();
        assert_eq!(
            references,
            *expected_fixtures
                .get(&opcode)
                .expect("SPEC-032 owner fixtures exist")
        );
        for reference in references {
            let (fixture_id, path) = reference
                .split_once('@')
                .expect("fixture reference contains ID and path");
            assert!(fixture_id.starts_with(&format!("S032-{opcode:04X}-")));
            let bytes = body(path);
            let server_opcode = ServerOpcode::new(opcode);
            let decoded = decode_server_body(server_opcode, &bytes, &limits, &context)
                .unwrap_or_else(|error| {
                    panic!("{fixture_id} at {path} failed dispatch: {error:?}")
                });
            assert!(server_variant_matches(opcode, &decoded));
            assert_eq!(decoded.opcode(), server_opcode);
            assert_eq!(
                decoded
                    .prepare_body(ZlibCompressionLevel::None)
                    .expect("typed server message prepares")
                    .body(),
                bytes
            );
        }
    }

    assert_eq!(seen.len(), SERVER.len());
}
