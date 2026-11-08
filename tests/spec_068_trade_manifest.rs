//! SPEC-068 manifest witnesses for all admitted SPEC-037 trade directions.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and fixture files are checked-in test data"
)]
#![expect(
    clippy::panic,
    reason = "invalid manifest rows are test-definition failures"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

#[derive(Clone, Copy)]
struct Row<'a> {
    width: &'a str,
    opcode: &'a str,
    direction: &'a str,
    payload_type: &'a str,
    variant: &'a str,
    context: &'a str,
    encode_options: &'a str,
    fixture_refs: &'a str,
}

fn trade_rows() -> Vec<Row<'static>> {
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    lines
        .filter_map(|line| {
            let fields: [&str; 10] = line
                .split('\t')
                .collect::<Vec<_>>()
                .try_into()
                .expect("manifest row has ten columns");
            let [
                family,
                width,
                opcode,
                direction,
                payload_type,
                variant,
                owner,
                context,
                encode_options,
                fixture_refs,
            ] = fields;
            if owner != "SPEC-037" {
                return None;
            }
            assert_eq!(family, "world");
            Some(Row {
                width,
                opcode,
                direction,
                payload_type,
                variant,
                context,
                encode_options,
                fixture_refs,
            })
        })
        .collect()
}

fn opcode(row: Row<'_>) -> u16 {
    u16::from_str_radix(
        row.opcode
            .strip_prefix("0x")
            .expect("opcode has hex prefix"),
        16,
    )
    .expect("opcode fits u16")
}

fn client_descriptor(opcode: u16) -> (&'static str, &'static str) {
    match opcode {
        0x0116 => (
            "wrath_protocol::world::messages::trade::CmsgInitiateTrade",
            "wrath_protocol::world::framing::ClientWorldMessage::InitiateTrade",
        ),
        0x0117 => (
            "wrath_protocol::world::messages::trade::CmsgBeginTrade",
            "wrath_protocol::world::framing::ClientWorldMessage::BeginTrade",
        ),
        0x0118 => (
            "wrath_protocol::world::messages::trade::CmsgBusyTrade",
            "wrath_protocol::world::framing::ClientWorldMessage::BusyTrade",
        ),
        0x0119 => (
            "wrath_protocol::world::messages::trade::CmsgIgnoreTrade",
            "wrath_protocol::world::framing::ClientWorldMessage::IgnoreTrade",
        ),
        0x011A => (
            "wrath_protocol::world::messages::trade::CmsgAcceptTrade",
            "wrath_protocol::world::framing::ClientWorldMessage::AcceptTrade",
        ),
        0x011B => (
            "wrath_protocol::world::messages::trade::CmsgUnacceptTrade",
            "wrath_protocol::world::framing::ClientWorldMessage::UnacceptTrade",
        ),
        0x011C => (
            "wrath_protocol::world::messages::trade::CmsgCancelTrade",
            "wrath_protocol::world::framing::ClientWorldMessage::CancelTrade",
        ),
        0x011D => (
            "wrath_protocol::world::messages::trade::CmsgSetTradeItem",
            "wrath_protocol::world::framing::ClientWorldMessage::SetTradeItem",
        ),
        0x011E => (
            "wrath_protocol::world::messages::trade::CmsgClearTradeItem",
            "wrath_protocol::world::framing::ClientWorldMessage::ClearTradeItem",
        ),
        0x011F => (
            "wrath_protocol::world::messages::trade::CmsgSetTradeGold",
            "wrath_protocol::world::framing::ClientWorldMessage::SetTradeGold",
        ),
        _ => panic!("unknown SPEC-037 client opcode {opcode:#06x}"),
    }
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u16) -> bool {
    match opcode {
        0x0116 => matches!(message, ClientWorldMessage::InitiateTrade(_)),
        0x0117 => matches!(message, ClientWorldMessage::BeginTrade(_)),
        0x0118 => matches!(message, ClientWorldMessage::BusyTrade(_)),
        0x0119 => matches!(message, ClientWorldMessage::IgnoreTrade(_)),
        0x011A => matches!(message, ClientWorldMessage::AcceptTrade(_)),
        0x011B => matches!(message, ClientWorldMessage::UnacceptTrade(_)),
        0x011C => matches!(message, ClientWorldMessage::CancelTrade(_)),
        0x011D => matches!(message, ClientWorldMessage::SetTradeItem(_)),
        0x011E => matches!(message, ClientWorldMessage::ClearTradeItem(_)),
        0x011F => matches!(message, ClientWorldMessage::SetTradeGold(_)),
        _ => false,
    }
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x0120 => matches!(payload, ServerWorldPayload::SmsgTradeStatus(_)),
        0x0121 => matches!(payload, ServerWorldPayload::SmsgTradeStatusExtended(_)),
        _ => false,
    }
}

fn expected_fixtures(opcode: u16) -> &'static [(&'static str, &'static str)] {
    match opcode {
        0x0116 => &[(
            "S037-0116-CS-INITIATE-FULL-GUID",
            "tests/fixtures/spec_037/cmsg-initiate-trade-full-guid.hex",
        )],
        0x0117 => &[(
            "S037-0117-CS-BEGIN-EMPTY",
            "tests/fixtures/spec_037/cmsg-begin-trade-empty.hex",
        )],
        0x0118 => &[(
            "S037-0118-CS-BUSY-EMPTY",
            "tests/fixtures/spec_037/cmsg-busy-trade-empty.hex",
        )],
        0x0119 => &[(
            "S037-0119-CS-IGNORE-EMPTY",
            "tests/fixtures/spec_037/cmsg-ignore-trade-empty.hex",
        )],
        0x011A => &[(
            "S037-011A-CS-ACCEPT-STATE-INDEX",
            "tests/fixtures/spec_037/cmsg-accept-trade-state-index.hex",
        )],
        0x011B => &[(
            "S037-011B-CS-UNACCEPT-EMPTY",
            "tests/fixtures/spec_037/cmsg-unaccept-trade-empty.hex",
        )],
        0x011C => &[(
            "S037-011C-CS-CANCEL-EMPTY",
            "tests/fixtures/spec_037/cmsg-cancel-trade-empty.hex",
        )],
        0x011D => &[(
            "S037-011D-CS-SET-ITEM-RAW",
            "tests/fixtures/spec_037/cmsg-set-trade-item-raw-fields.hex",
        )],
        0x011E => &[(
            "S037-011E-CS-CLEAR-ITEM-RAW",
            "tests/fixtures/spec_037/cmsg-clear-trade-item-raw-slot.hex",
        )],
        0x011F => &[(
            "S037-011F-CS-SET-GOLD-RAW",
            "tests/fixtures/spec_037/cmsg-set-trade-gold-raw-u32.hex",
        )],
        0x0120 => &[
            ("TRADE-STATUS-00", "tests/fixtures/spec_037/status-00.hex"),
            ("TRADE-STATUS-01", "tests/fixtures/spec_037/status-01.hex"),
            ("TRADE-STATUS-02", "tests/fixtures/spec_037/status-02.hex"),
            ("TRADE-STATUS-0B", "tests/fixtures/spec_037/status-0b.hex"),
            ("TRADE-CLOSE-RAW", "tests/fixtures/spec_037/close-raw.hex"),
            ("TRADE-STATUS-16", "tests/fixtures/spec_037/status-16.hex"),
            ("TRADE-STATUS-17", "tests/fixtures/spec_037/status-17.hex"),
        ],
        0x0121 => &[(
            "S037-0121-SC-UPDATE-EMPTY-ITEMS",
            "tests/fixtures/spec_037/trade-update-empty-items.hex",
        )],
        _ => panic!("unknown SPEC-037 opcode {opcode:#06x}"),
    }
}

fn fixture_body(path: &str) -> Vec<u8> {
    let absolute = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&absolute)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", absolute.display()))
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_037_manifest_direction_routes_its_independent_fixtures() {
    let rows = trade_rows();
    assert_eq!(rows.len(), 12);
    assert_eq!(rows.iter().filter(|row| row.direction == "C2S").count(), 10);
    assert_eq!(rows.iter().filter(|row| row.direction == "S2C").count(), 2);

    let limits = WorldDecodeLimits::new(1024);
    let server_context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut direction_keys = BTreeSet::new();
    let mut fixture_count = 0;

    for row in rows {
        let opcode = opcode(row);
        assert_eq!(row.encode_options, "ZlibCompressionLevel::None");
        assert!(direction_keys.insert((opcode, row.direction)));
        let listed: Vec<(&str, &str)> = row
            .fixture_refs
            .split(';')
            .map(|reference| reference.split_once('@').expect("fixture ref has path"))
            .collect();
        assert_eq!(listed, expected_fixtures(opcode));

        match row.direction {
            "C2S" => {
                assert_eq!(row.width, "32");
                assert_eq!(row.context, "none");
                let descriptor = client_descriptor(opcode);
                assert_eq!(row.payload_type, descriptor.0);
                assert_eq!(row.variant, descriptor.1);
                for (_, path) in listed {
                    let body = fixture_body(path);
                    let decoded =
                        decode_client_body(ClientOpcode::new(u32::from(opcode)), &body, &limits)
                            .expect("manifest C2S fixture decodes through public dispatch");
                    assert_eq!(decoded.opcode().value(), u32::from(opcode));
                    assert!(client_variant_matches(&decoded, opcode));
                    assert_eq!(
                        decoded
                            .encode_body(ZlibCompressionLevel::None)
                            .expect("manifest C2S fixture encodes"),
                        body
                    );
                    fixture_count += 1;
                }
            }
            "S2C" => {
                assert_eq!(row.width, "16");
                assert_eq!(row.context, "empty");
                let (payload_type, variant) = match opcode {
                    0x0120 => (
                        "wrath_protocol::world::messages::trade::SmsgTradeStatus",
                        "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgTradeStatus",
                    ),
                    0x0121 => (
                        "wrath_protocol::world::messages::trade::SmsgTradeStatusExtended",
                        "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgTradeStatusExtended",
                    ),
                    _ => panic!("unknown SPEC-037 server opcode {opcode:#06x}"),
                };
                assert_eq!(row.payload_type, payload_type);
                assert_eq!(row.variant, variant);
                for (_, path) in listed {
                    let body = fixture_body(path);
                    let decoded = decode_server_body(
                        ServerOpcode::new(opcode),
                        &body,
                        &limits,
                        &server_context,
                    )
                    .expect("manifest S2C fixture decodes through public dispatch");
                    let ServerWorldMessage::Payload(payload) = &decoded else {
                        panic!("ordinary trade route became compound envelope");
                    };
                    assert!(server_variant_matches(payload, opcode));
                    assert_eq!(decoded.opcode().value(), opcode);
                    assert_eq!(
                        decoded
                            .prepare_body(ZlibCompressionLevel::None)
                            .expect("manifest S2C fixture prepares")
                            .body(),
                        body
                    );
                    fixture_count += 1;
                }
            }
            direction => panic!("invalid SPEC-037 direction {direction}"),
        }
    }

    assert_eq!(direction_keys.len(), 12);
    assert_eq!(fixture_count, 18);
}
