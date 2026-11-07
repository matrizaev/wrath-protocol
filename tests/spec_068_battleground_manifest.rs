//! SPEC-068 manifest-driven dispatch checks for SPEC-051 battleground/PvP.

use std::collections::HashSet;
use std::path::PathBuf;

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{ServerWorldMessage, decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");

#[expect(
    clippy::expect_used,
    reason = "manifest paths and literals are checked-in test inputs"
)]
fn fixture_body(path: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(path)
        .expect("manifest fixture exists")
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_051_manifest_direction_routes_its_owner_fixtures() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let server_context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let rows = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            (fields.get(6) == Some(&"SPEC-051")).then_some(fields)
        });

    let mut row_count = 0;
    let mut fixture_count = 0;
    let mut directions = HashSet::new();
    let mut fixture_ids = HashSet::new();
    for fields in rows {
        assert_eq!(fields.len(), 10);
        assert_eq!(fields[0], "world");
        let (expected_width, dispatch_prefix) = match fields[3] {
            "C2S" => ("32", "wrath_protocol::world::framing::ClientWorldMessage"),
            "S2C" => (
                "16",
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload",
            ),
            direction => panic!("unexpected SPEC-051 direction {direction}"),
        };
        assert_eq!(fields[1], expected_width);
        if fields[2] == "0x046F" {
            assert_eq!(
                fields[4],
                "wrath_protocol::world::messages::quest::SmsgQuestUpdateAddPvpKill"
            );
        } else {
            assert!(fields[4].starts_with("wrath_protocol::world::messages::battleground::"));
        }
        assert_eq!(fields[7], "none");
        assert_eq!(fields[8], "ZlibCompressionLevel::None");
        let variant = fields[5]
            .rsplit("::")
            .next()
            .expect("variant path is nonempty");
        assert_eq!(fields[5], format!("{dispatch_prefix}::{variant}"));
        let opcode_value = u32::from_str_radix(fields[2].trim_start_matches("0x"), 16)
            .expect("manifest opcode is hexadecimal");
        assert!(directions.insert((fields[2], fields[3])));
        row_count += 1;

        for fixture in fields[9].split(';') {
            let (fixture_id, path) = fixture
                .split_once('@')
                .expect("fixture reference has id and path");
            assert_ne!(fixture_id, "");
            assert!(fixture_ids.insert(fixture_id));
            let body = fixture_body(path);
            let debug = match fields[3] {
                "C2S" => {
                    let opcode = ClientOpcode::new(opcode_value);
                    let message = decode_client_body(opcode, &body, &limits)
                        .expect("manifest client fixture dispatches");
                    assert_eq!(message.opcode(), opcode);
                    let debug = format!("{message:?}");
                    assert_eq!(
                        message
                            .encode_body(ZlibCompressionLevel::None)
                            .expect("manifest client message encodes"),
                        body
                    );
                    debug
                }
                "S2C" => {
                    let opcode = ServerOpcode::new(
                        u16::try_from(opcode_value).expect("manifest server opcode fits u16"),
                    );
                    let message = decode_server_body(opcode, &body, &limits, &server_context)
                        .expect("manifest server fixture dispatches");
                    assert_eq!(message.opcode(), opcode);
                    assert!(matches!(&message, ServerWorldMessage::Payload(_)));
                    let debug = format!("{message:?}");
                    assert_eq!(
                        message
                            .encode_body(ZlibCompressionLevel::None)
                            .expect("manifest server message encodes"),
                        body
                    );
                    debug
                }
                direction => panic!("unexpected SPEC-051 direction {direction}"),
            };
            assert!(debug.contains(&format!("{variant}(")), "{debug}");
            fixture_count += 1;
        }
    }

    assert_eq!(row_count, 38);
    assert_eq!(fixture_count, 48);
}
