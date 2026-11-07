//! SPEC-068 manifest-driven dispatch checks for SPEC-042 group messages.

use std::path::PathBuf;

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::ServerDecodeContext;
use wrath_protocol::world::framing::{
    ServerWorldMessage, WorldDecodeLimits, decode_client_body, decode_server_body,
};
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
fn every_spec_042_manifest_direction_routes_its_owner_fixture() {
    let limits = WorldDecodeLimits::new(4096);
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
            (fields.get(6) == Some(&"SPEC-042")).then_some(fields)
        });

    let mut count = 0;
    for fields in rows {
        assert_eq!(fields.len(), 10);
        assert_eq!(fields[0], "world");
        let expected_width = match fields[3] {
            "C2S" => "32",
            "S2C" => "16",
            direction => panic!("unexpected SPEC-042 direction {direction}"),
        };
        assert_eq!(fields[1], expected_width);
        assert_eq!(fields[7], "none");
        assert_eq!(fields[8], "ZlibCompressionLevel::None");
        let opcode_value = u32::from_str_radix(fields[2].trim_start_matches("0x"), 16)
            .expect("manifest opcode is hexadecimal");
        let variant = fields[5]
            .rsplit("::")
            .next()
            .expect("variant path is nonempty");
        let expected_dispatch_prefix = match fields[3] {
            "C2S" => {
                assert!(fields[4].starts_with("wrath_protocol::world::messages::group::"));
                "wrath_protocol::world::framing::ClientWorldMessage"
            }
            "S2C" => {
                assert!(
                    fields[4].starts_with("wrath_protocol::world::messages::group::")
                        || fields[4].starts_with("wrath_protocol::world::messages::death::")
                );
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload"
            }
            direction => panic!("unexpected SPEC-042 direction {direction}"),
        };
        assert_eq!(fields[5], format!("{expected_dispatch_prefix}::{variant}"));
        let fixtures = fields[9].split(';');
        for fixture in fixtures {
            let (fixture_id, path) = fixture
                .split_once('@')
                .expect("fixture reference has id and path");
            assert_ne!(fixture_id, "");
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
                direction => panic!("unexpected SPEC-042 direction {direction}"),
            };
            assert!(debug.contains(&format!("{variant}(")), "{debug}");
            count += 1;
        }
    }
    assert_eq!(count, 60);
}
