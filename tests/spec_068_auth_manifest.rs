//! Manifest-driven SPEC-014 authentication and addon dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and fixture literals are checked-in test data"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

struct Case {
    opcode: u16,
    direction: &'static str,
    payload: &'static str,
    variant: &'static str,
    context: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
}

const CASES: [Case; 4] = [
    Case {
        opcode: 0x01EC,
        direction: "S2C",
        payload: "SmsgAuthChallenge",
        variant: "SmsgAuthChallenge",
        context: "none",
        fixture_id: "A14-CHALLENGE-40",
        fixture_path: "tests/fixtures/spec_014/auth-challenge-40.hex",
        body: include_str!("fixtures/spec_014/auth-challenge-40.hex"),
    },
    Case {
        opcode: 0x01ED,
        direction: "C2S",
        payload: "CmsgAuthSession",
        variant: "AuthSession",
        context: "none",
        fixture_id: "A14-AUTHSESSION-ZERO",
        fixture_path: "tests/fixtures/spec_014/auth-session-zero-addons.hex",
        body: include_str!("fixtures/spec_014/auth-session-zero-addons.hex"),
    },
    Case {
        opcode: 0x01EE,
        direction: "S2C",
        payload: "SmsgAuthResponse",
        variant: "SmsgAuthResponse",
        context: "none",
        fixture_id: "A14-AUTH-OK-RESULT",
        fixture_path: "tests/fixtures/spec_014/auth-response-ok-result-only.hex",
        body: include_str!("fixtures/spec_014/auth-response-ok-result-only.hex"),
    },
    Case {
        opcode: 0x02EF,
        direction: "S2C",
        payload: "SmsgAddonInfo",
        variant: "SmsgAddonInfo",
        context: "expected_addon_counts=0",
        fixture_id: "A14-ADDON-EMPTY",
        fixture_path: "tests/fixtures/spec_014/addon-info-no-addons.hex",
        body: include_str!("fixtures/spec_014/addon-info-no-addons.hex"),
    },
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_014_manifest_direction_dispatches_its_owner_fixture() {
    let limits = WorldDecodeLimits::new(32);
    let no_addons: [usize; 0] = [];
    let one_addon_count = [0usize];
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    let rows: Vec<Vec<&str>> = lines.map(|line| line.split('\t').collect()).collect();

    for case in &CASES {
        let expected_opcode = format!("0x{:04X}", case.opcode);
        let expected_payload = format!(
            "wrath_protocol::world::messages::authentication::{}",
            case.payload
        );
        let expected_variant = match case.direction {
            "C2S" => format!(
                "wrath_protocol::world::framing::ClientWorldMessage::{}",
                case.variant
            ),
            "S2C" => format!(
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{}",
                case.variant
            ),
            direction => panic!("unexpected direction {direction}"),
        };
        let matching: Vec<_> = rows
            .iter()
            .filter(|row| {
                row.len() == 10
                    && row[2] == expected_opcode
                    && row[3] == case.direction
                    && row[6] == "SPEC-014"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-014 {expected_opcode}");
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], expected_payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], case.context);
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{}@{}", case.fixture_id, case.fixture_path));

        let bytes = body(case.body);
        if case.direction == "C2S" {
            let opcode = ClientOpcode::new(u32::from(case.opcode));
            let message = decode_client_body(opcode, &bytes, &limits)
                .expect("manifest client fixture dispatches");
            assert_eq!(message.opcode(), opcode);
            assert!(format!("{message:?}").contains("AuthSession("));
            let encoded = message
                .encode_body(ZlibCompressionLevel::None)
                .expect("manifest auth-session encodes");
            assert_eq!(encoded.len(), bytes.len());
            assert_eq!(encoded.get(..69), bytes.get(..69));
        } else {
            let opcode = ServerOpcode::new(case.opcode);
            let expected_addon_counts = if case.context == "expected_addon_counts=0" {
                &one_addon_count[..]
            } else {
                &no_addons[..]
            };
            let context = ServerDecodeContext {
                expected_addon_counts,
                kick_reason_contexts: &[],
            };
            let message = decode_server_body(opcode, &bytes, &limits, &context)
                .expect("manifest server fixture dispatches");
            assert_eq!(message.opcode(), opcode);
            assert!(format!("{message:?}").contains(&format!("{}(", case.variant)));
            assert_eq!(
                message
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("manifest server message encodes"),
                bytes
            );
        }
    }
    assert_eq!(CASES.len(), 4);
}
