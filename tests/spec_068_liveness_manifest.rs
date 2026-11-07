//! Manifest-driven SPEC-016 liveness public-dispatch witnesses.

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

const fn case(
    opcode: u16,
    direction: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
) -> Case {
    Case {
        opcode,
        direction,
        payload,
        variant,
        fixture_id,
        fixture_path,
        body,
    }
}

const CASES: [Case; 14] = [
    case(
        0x004A,
        "C2S",
        "CmsgPlayerLogout",
        "PlayerLogout",
        "LIVE-PLAYER-LOGOUT",
        "tests/fixtures/spec_016/player-logout.hex",
        include_str!("fixtures/spec_016/player-logout.hex"),
    ),
    case(
        0x004B,
        "C2S",
        "CmsgLogoutRequest",
        "LogoutRequest",
        "LIVE-LOGOUT-REQUEST",
        "tests/fixtures/spec_016/logout-request.hex",
        include_str!("fixtures/spec_016/logout-request.hex"),
    ),
    case(
        0x004E,
        "C2S",
        "CmsgLogoutCancel",
        "LogoutCancel",
        "LIVE-LOGOUT-CANCEL",
        "tests/fixtures/spec_016/logout-cancel.hex",
        include_str!("fixtures/spec_016/logout-cancel.hex"),
    ),
    case(
        0x01DC,
        "C2S",
        "CmsgPing",
        "Ping",
        "LIVE-PING",
        "tests/fixtures/spec_016/ping.hex",
        include_str!("fixtures/spec_016/ping.hex"),
    ),
    case(
        0x0391,
        "C2S",
        "CmsgTimeSyncResponse",
        "TimeSyncResponse",
        "LIVE-SYNC-RESP",
        "tests/fixtures/spec_016/sync-response.hex",
        include_str!("fixtures/spec_016/sync-response.hex"),
    ),
    case(
        0x0407,
        "C2S",
        "CmsgKeepAlive",
        "KeepAlive",
        "LIVE-KEEPALIVE-EMPTY",
        "tests/fixtures/spec_016/keepalive-empty.hex",
        include_str!("fixtures/spec_016/keepalive-empty.hex"),
    ),
    case(
        0x0465,
        "C2S",
        "CmsgCompleteMovie",
        "CompleteMovie",
        "LIVE-MOVIE-COMPLETE",
        "tests/fixtures/spec_016/movie-complete.hex",
        include_str!("fixtures/spec_016/movie-complete.hex"),
    ),
    case(
        0x0042,
        "S2C",
        "SmsgLoginSettimespeed",
        "SmsgLoginSettimespeed",
        "LIVE-TIME",
        "tests/fixtures/spec_016/login-time.hex",
        include_str!("fixtures/spec_016/login-time.hex"),
    ),
    case(
        0x004C,
        "S2C",
        "SmsgLogoutResponse",
        "SmsgLogoutResponse",
        "LIVE-LOGOUT-INSTANT",
        "tests/fixtures/spec_016/logout-instant.hex",
        include_str!("fixtures/spec_016/logout-instant.hex"),
    ),
    case(
        0x004D,
        "S2C",
        "SmsgLogoutComplete",
        "SmsgLogoutComplete",
        "LIVE-LOGOUT-COMPLETE",
        "tests/fixtures/spec_016/logout-complete.hex",
        include_str!("fixtures/spec_016/logout-complete.hex"),
    ),
    case(
        0x004F,
        "S2C",
        "SmsgLogoutCancelAck",
        "SmsgLogoutCancelAck",
        "LIVE-LOGOUT-CANCEL-ACK",
        "tests/fixtures/spec_016/logout-cancel-ack.hex",
        include_str!("fixtures/spec_016/logout-cancel-ack.hex"),
    ),
    case(
        0x01DD,
        "S2C",
        "SmsgPong",
        "SmsgPong",
        "LIVE-PONG",
        "tests/fixtures/spec_016/pong.hex",
        include_str!("fixtures/spec_016/pong.hex"),
    ),
    case(
        0x0390,
        "S2C",
        "SmsgTimeSyncRequest",
        "SmsgTimeSyncRequest",
        "LIVE-SYNC-REQ-MAX",
        "tests/fixtures/spec_016/sync-request.hex",
        include_str!("fixtures/spec_016/sync-request.hex"),
    ),
    case(
        0x0464,
        "S2C",
        "SmsgTriggerMovie",
        "SmsgTriggerMovie",
        "LIVE-MOVIE",
        "tests/fixtures/spec_016/movie.hex",
        include_str!("fixtures/spec_016/movie.hex"),
    ),
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_016_manifest_direction_dispatches_its_owner_fixture() {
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
            "wrath_protocol::world::messages::liveness::{}",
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
                    && row[6] == "SPEC-016"
            })
            .collect();
        assert_eq!(matching.len(), 1, "SPEC-016 {expected_opcode}");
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
            assert!(format!("{message:?}").starts_with(&format!("{}(", case.variant)));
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
    assert_eq!(CASES.len(), 14);
}
