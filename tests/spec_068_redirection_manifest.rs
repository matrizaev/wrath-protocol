//! Manifest-driven SPEC-066 redirection dispatch witnesses.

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
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
}

const CASES: [Case; 6] = [
    Case {
        opcode: 0x050D,
        direction: "S2C",
        payload: "SmsgRedirectClient",
        variant: "SmsgRedirectClient",
        fixture_id: "S066-050D-SC-REDIRECT",
        fixture_path: "tests/fixtures/spec_066/redirect-client.hex",
        body: include_str!("fixtures/spec_066/redirect-client.hex"),
    },
    Case {
        opcode: 0x050E,
        direction: "C2S",
        payload: "CmsgRedirectionFailed",
        variant: "RedirectionFailed",
        fixture_id: "S066-050E-CS-REDIRECT-FAILED",
        fixture_path: "tests/fixtures/spec_066/redirection-failed.hex",
        body: include_str!("fixtures/spec_066/redirection-failed.hex"),
    },
    Case {
        opcode: 0x050F,
        direction: "S2C",
        payload: "SmsgSuspendComms",
        variant: "SmsgSuspendComms",
        fixture_id: "S066-050F-SC-SUSPEND-ZERO",
        fixture_path: "tests/fixtures/spec_066/suspend-comms-zero.hex",
        body: include_str!("fixtures/spec_066/suspend-comms-zero.hex"),
    },
    Case {
        opcode: 0x0510,
        direction: "C2S",
        payload: "CmsgSuspendCommsAck",
        variant: "SuspendCommsAck",
        fixture_id: "S066-0510-CS-SUSPEND-ACK-MAX",
        fixture_path: "tests/fixtures/spec_066/suspend-comms-ack-max.hex",
        body: include_str!("fixtures/spec_066/suspend-comms-ack-max.hex"),
    },
    Case {
        opcode: 0x0511,
        direction: "S2C",
        payload: "SmsgForceSendQueuedPackets",
        variant: "SmsgForceSendQueuedPackets",
        fixture_id: "S066-0511-SC-RESUME-EMPTY",
        fixture_path: "tests/fixtures/spec_066/force-send-queued-empty.hex",
        body: include_str!("fixtures/spec_066/force-send-queued-empty.hex"),
    },
    Case {
        opcode: 0x0512,
        direction: "C2S",
        payload: "CmsgRedirectionAuthProof",
        variant: "RedirectionAuthProof",
        fixture_id: "S066-0512-CS-AUTH-CONTINUED",
        fixture_path: "tests/fixtures/spec_066/auth-continued-session.hex",
        body: include_str!("fixtures/spec_066/auth-continued-session.hex"),
    },
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_066_manifest_direction_dispatches_its_owner_fixture() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    let rows: Vec<Vec<&str>> = lines.map(|line| line.split('\t').collect()).collect();

    for case in &CASES {
        let expected_opcode = format!("0x{:04X}", case.opcode);
        let expected_payload = format!(
            "wrath_protocol::world::messages::redirection::{}",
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
                    && row[6] == "SPEC-066"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-066 {expected_opcode}");
        let row = matching[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], expected_payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{}@{}", case.fixture_id, case.fixture_path));

        let bytes = body(case.body);
        if case.direction == "C2S" {
            let opcode = ClientOpcode::new(u32::from(case.opcode));
            let message = decode_client_body(opcode, &bytes, &limits)
                .expect("manifest client fixture dispatches");
            assert_eq!(message.opcode(), opcode);
            assert!(format!("{message:?}").contains(&format!("{}(", case.variant)));
            assert_eq!(
                message
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("manifest client message encodes"),
                bytes
            );
        } else {
            let opcode = ServerOpcode::new(case.opcode);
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
    assert_eq!(CASES.len(), 6);
}
