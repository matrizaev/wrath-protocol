//! SPEC-068 manifest witnesses for all admitted SPEC-039 mail directions.

#![expect(
    clippy::expect_used,
    reason = "manifest, fixture index, and body files are checked-in test data"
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
const FIXTURE_INDEX: &str = include_str!("fixtures/spec_039/README.md");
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

fn rows() -> Vec<Row<'static>> {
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
            (owner == "SPEC-039").then(|| {
                assert_eq!(family, "world");
                Row {
                    width,
                    opcode,
                    direction,
                    payload_type,
                    variant,
                    context,
                    encode_options,
                    fixture_refs,
                }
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

fn descriptor(opcode: u16, direction: &str) -> (&'static str, &'static str) {
    match (opcode, direction) {
        (0x0238, "C2S") => ("CmsgSendMail", "SendMail"),
        (0x023A, "C2S") => ("CmsgGetMailList", "GetMailList"),
        (0x0245, "C2S") => ("CmsgMailTakeMoney", "MailTakeMoney"),
        (0x0246, "C2S") => ("CmsgMailTakeItem", "MailTakeItem"),
        (0x0247, "C2S") => ("CmsgMailMarkAsRead", "MailMarkAsRead"),
        (0x0248, "C2S") => ("CmsgMailReturnToSender", "MailReturnToSender"),
        (0x0249, "C2S") => ("CmsgMailDelete", "MailDelete"),
        (0x024A, "C2S") => ("CmsgMailCreateTextItem", "MailCreateTextItem"),
        (0x0284, "C2S") => ("CmsgQueryNextMailTime", "QueryNextMailTime"),
        (0x0239, "S2C") => ("SmsgSendMailResult", "SmsgSendMailResult"),
        (0x023B, "S2C") => ("SmsgMailListResult", "SmsgMailListResult"),
        (0x0284, "S2C") => ("SmsgQueryNextMailTime", "SmsgQueryNextMailTime"),
        (0x0285, "S2C") => ("SmsgReceivedMail", "SmsgReceivedMail"),
        (0x0297, "S2C") => ("SmsgShowMailbox", "SmsgShowMailbox"),
        _ => panic!("unknown SPEC-039 opcode/direction {opcode:#06x}/{direction}"),
    }
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u16) -> bool {
    match opcode {
        0x0238 => matches!(message, ClientWorldMessage::SendMail(_)),
        0x023A => matches!(message, ClientWorldMessage::GetMailList(_)),
        0x0245 => matches!(message, ClientWorldMessage::MailTakeMoney(_)),
        0x0246 => matches!(message, ClientWorldMessage::MailTakeItem(_)),
        0x0247 => matches!(message, ClientWorldMessage::MailMarkAsRead(_)),
        0x0248 => matches!(message, ClientWorldMessage::MailReturnToSender(_)),
        0x0249 => matches!(message, ClientWorldMessage::MailDelete(_)),
        0x024A => matches!(message, ClientWorldMessage::MailCreateTextItem(_)),
        0x0284 => matches!(message, ClientWorldMessage::QueryNextMailTime(_)),
        _ => false,
    }
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x0239 => matches!(payload, ServerWorldPayload::SmsgSendMailResult(_)),
        0x023B => matches!(payload, ServerWorldPayload::SmsgMailListResult(_)),
        0x0284 => matches!(payload, ServerWorldPayload::SmsgQueryNextMailTime(_)),
        0x0285 => matches!(payload, ServerWorldPayload::SmsgReceivedMail(_)),
        0x0297 => matches!(payload, ServerWorldPayload::SmsgShowMailbox(_)),
        _ => false,
    }
}

fn fixture_bytes(id: &str, relative_path: &str) -> Vec<u8> {
    let file_name = Path::new(relative_path)
        .file_name()
        .and_then(|name| name.to_str())
        .expect("fixture path has UTF-8 file name");
    let stable_id = FIXTURE_INDEX
        .lines()
        .filter_map(|line| {
            let mut columns = line.split('|').map(str::trim);
            let _ = columns.next()?;
            let stable_id = columns.next()?.trim_matches('`');
            let indexed_file = columns.next()?.trim_matches('`');
            (indexed_file == file_name).then_some(stable_id)
        })
        .find(|stable_id| *stable_id == id)
        .expect("manifest fixture ID agrees with SPEC-039 index");
    assert_eq!(stable_id, id);

    let absolute_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    fs::read_to_string(&absolute_path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", absolute_path.display()))
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_039_manifest_direction_routes_listed_owner_fixtures() {
    let rows = rows();
    assert_eq!(rows.len(), 14);
    assert_eq!(rows.iter().filter(|row| row.direction == "C2S").count(), 9);
    assert_eq!(rows.iter().filter(|row| row.direction == "S2C").count(), 5);

    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut keys = BTreeSet::new();
    let mut fixture_ids = BTreeSet::new();
    let mut fixture_count = 0;

    for row in rows {
        let opcode = opcode(row);
        assert!(keys.insert((opcode, row.direction)));
        assert_eq!(row.encode_options, "ZlibCompressionLevel::None");
        let (type_name, variant_name) = descriptor(opcode, row.direction);
        assert_eq!(
            row.payload_type,
            format!("wrath_protocol::world::messages::mail::{type_name}")
        );
        let expected_variant = if row.direction == "C2S" {
            format!("wrath_protocol::world::framing::ClientWorldMessage::{variant_name}")
        } else {
            format!(
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{variant_name}"
            )
        };
        assert_eq!(row.variant, expected_variant);

        for reference in row.fixture_refs.split(';') {
            let (fixture_id, path) = reference
                .split_once('@')
                .expect("fixture reference contains ID and path");
            assert!(fixture_ids.insert(fixture_id), "fixture IDs are unique");
            let body = fixture_bytes(fixture_id, path);
            match row.direction {
                "C2S" => {
                    assert_eq!(row.width, "32");
                    assert_eq!(row.context, "none");
                    let decoded =
                        decode_client_body(ClientOpcode::new(u32::from(opcode)), &body, &limits)
                            .expect("manifest client fixture decodes through public dispatch");
                    assert_eq!(decoded.opcode().value(), u32::from(opcode));
                    assert!(client_variant_matches(&decoded, opcode));
                    assert_eq!(
                        decoded
                            .encode_body(ZlibCompressionLevel::None)
                            .expect("manifest client fixture encodes"),
                        body
                    );
                }
                "S2C" => {
                    assert_eq!(row.width, "16");
                    assert_eq!(row.context, "empty");
                    let decoded =
                        decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context)
                            .expect("manifest server fixture decodes through public dispatch");
                    let ServerWorldMessage::Payload(payload) = &decoded else {
                        panic!("ordinary mail route became compound payload");
                    };
                    assert_eq!(decoded.opcode().value(), opcode);
                    assert!(server_variant_matches(payload, opcode));
                    assert_eq!(
                        decoded
                            .prepare_body(ZlibCompressionLevel::None)
                            .expect("manifest server fixture prepares")
                            .body(),
                        body
                    );
                }
                direction => panic!("invalid SPEC-039 direction {direction}"),
            }
            fixture_count += 1;
        }
    }

    assert_eq!(keys.len(), 14);
    assert_eq!(fixture_count, 15);
}
