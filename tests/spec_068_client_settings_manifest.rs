//! SPEC-068 manifest witnesses for admitted SPEC-056 client-settings routes.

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
const FIXTURE_INDEX: &str = include_str!("fixtures/spec_056/README.md");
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
            (owner == "SPEC-056").then(|| {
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
        (0x00FE, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgTutorialFlag",
            "wrath_protocol::world::framing::ClientWorldMessage::TutorialFlag",
        ),
        (0x00FF, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgTutorialClear",
            "wrath_protocol::world::framing::ClientWorldMessage::TutorialClear",
        ),
        (0x0100, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgTutorialReset",
            "wrath_protocol::world::framing::ClientWorldMessage::TutorialReset",
        ),
        (0x0128, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgSetActionButton",
            "wrath_protocol::world::framing::ClientWorldMessage::SetActionButton",
        ),
        (0x013D, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgSetSelection",
            "wrath_protocol::world::framing::ClientWorldMessage::SetSelection",
        ),
        (0x013E, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgDeleteEquipmentSet",
            "wrath_protocol::world::framing::ClientWorldMessage::DeleteEquipmentSet",
        ),
        (0x015A, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgRepopRequest",
            "wrath_protocol::world::framing::ClientWorldMessage::RepopRequest",
        ),
        (0x01E0, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgSetSheathed",
            "wrath_protocol::world::framing::ClientWorldMessage::SetSheathed",
        ),
        (0x01F4, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgZoneUpdate",
            "wrath_protocol::world::framing::ClientWorldMessage::ZoneUpdate",
        ),
        (0x020A, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgRequestAccountData",
            "wrath_protocol::world::framing::ClientWorldMessage::RequestAccountData",
        ),
        (0x020B, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgUpdateAccountData",
            "wrath_protocol::world::framing::ClientWorldMessage::UpdateAccountData",
        ),
        (0x02BF, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgSetActionbarToggles",
            "wrath_protocol::world::framing::ClientWorldMessage::SetActionbarToggles",
        ),
        (0x04FF, "C2S") => (
            "wrath_protocol::world::messages::client_settings::CmsgReadyForAccountDataTimes",
            "wrath_protocol::world::framing::ClientWorldMessage::ReadyForAccountDataTimes",
        ),
        (0x00FD, "S2C") => (
            "wrath_protocol::world::messages::client_settings::SmsgTutorialFlags",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgTutorialFlags",
        ),
        (0x0129, "S2C") => (
            "wrath_protocol::world::messages::client_settings::SmsgActionButtons",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgActionButtons",
        ),
        (0x0209, "S2C") => (
            "wrath_protocol::world::messages::client_settings::SmsgAccountDataTimes",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgAccountDataTimes",
        ),
        (0x020C, "S2C") => (
            "wrath_protocol::world::messages::client_settings::SmsgUpdateAccountData",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgUpdateAccountData",
        ),
        (0x0463, "S2C") => (
            "wrath_protocol::world::messages::client_settings::SmsgUpdateAccountDataComplete",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgUpdateAccountDataComplete",
        ),
        (0x04AB, "S2C") => (
            "wrath_protocol::world::messages::client_settings::SmsgClientcacheVersion",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgClientcacheVersion",
        ),
        _ => panic!("unknown SPEC-056 opcode/direction {opcode:#06x}/{direction}"),
    }
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u16) -> bool {
    match opcode {
        0x00FE => matches!(message, ClientWorldMessage::TutorialFlag(_)),
        0x00FF => matches!(message, ClientWorldMessage::TutorialClear(_)),
        0x0100 => matches!(message, ClientWorldMessage::TutorialReset(_)),
        0x0128 => matches!(message, ClientWorldMessage::SetActionButton(_)),
        0x013D => matches!(message, ClientWorldMessage::SetSelection(_)),
        0x013E => matches!(message, ClientWorldMessage::DeleteEquipmentSet(_)),
        0x015A => matches!(message, ClientWorldMessage::RepopRequest(_)),
        0x01E0 => matches!(message, ClientWorldMessage::SetSheathed(_)),
        0x01F4 => matches!(message, ClientWorldMessage::ZoneUpdate(_)),
        0x020A => matches!(message, ClientWorldMessage::RequestAccountData(_)),
        0x020B => matches!(message, ClientWorldMessage::UpdateAccountData(_)),
        0x02BF => matches!(message, ClientWorldMessage::SetActionbarToggles(_)),
        0x04FF => matches!(message, ClientWorldMessage::ReadyForAccountDataTimes(_)),
        _ => false,
    }
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x00FD => matches!(payload, ServerWorldPayload::SmsgTutorialFlags(_)),
        0x0129 => matches!(payload, ServerWorldPayload::SmsgActionButtons(_)),
        0x0209 => matches!(payload, ServerWorldPayload::SmsgAccountDataTimes(_)),
        0x020C => matches!(payload, ServerWorldPayload::SmsgUpdateAccountData(_)),
        0x0463 => matches!(
            payload,
            ServerWorldPayload::SmsgUpdateAccountDataComplete(_)
        ),
        0x04AB => matches!(payload, ServerWorldPayload::SmsgClientcacheVersion(_)),
        _ => false,
    }
}

fn fixture_bytes(id: &str, relative_path: &str) -> Vec<u8> {
    let file_name = Path::new(relative_path)
        .file_name()
        .and_then(|name| name.to_str())
        .expect("fixture path has a UTF-8 file name");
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
        .expect("manifest ID matches fixture dossier path");
    assert_eq!(stable_id, id);

    let absolute_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    fs::read_to_string(&absolute_path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", absolute_path.display()))
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_056_manifest_direction_routes_listed_owner_fixtures() {
    let rows = rows();
    assert_eq!(rows.len(), 19);
    assert_eq!(rows.iter().filter(|row| row.direction == "C2S").count(), 13);
    assert_eq!(rows.iter().filter(|row| row.direction == "S2C").count(), 6);

    let limits = WorldDecodeLimits::new(1_048_576);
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
        let descriptor = descriptor(opcode, row.direction);
        assert_eq!(row.payload_type, descriptor.0);
        assert_eq!(row.variant, descriptor.1);

        for reference in row.fixture_refs.split(';') {
            let (fixture_id, path) = reference
                .split_once('@')
                .expect("fixture reference contains ID and path");
            assert!(fixture_ids.insert(fixture_id), "fixture ID is unique");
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
                        panic!("ordinary settings message became compound payload");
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
                direction => panic!("invalid SPEC-056 direction {direction}"),
            }
            fixture_count += 1;
        }
    }

    assert_eq!(keys.len(), 19);
    assert_eq!(fixture_count, 27);
}
