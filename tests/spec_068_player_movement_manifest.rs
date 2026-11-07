//! Manifest-driven SPEC-019 movement dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and movement-shape fixtures are checked-in test data"
)]
#![expect(
    clippy::indexing_slicing,
    reason = "fixed-schema manifest rows are checked against their ten-column header"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const SHAPES: &str = include_str!("fixtures/spec_018/shapes.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";
const SHAPE_ID: &str = "S018-MI-T0I0P0J0S0";
const SHAPE_PATH: &str = "tests/fixtures/spec_018/shapes.tsv";
const MOVER_PREFIX: [u8; 3] = [0x81, 0x23, 0xA1];
const MESSAGE_TYPE: &str = "wrath_protocol::world::messages::player_movement::";

const CLIENT_CASES: [(u32, &str, &str); 23] = [
    (0x00B5, "MsgMoveStartForward", "MoveStartForward"),
    (0x00B7, "MsgMoveStop", "MoveStop"),
    (0x00B8, "MsgMoveStartStrafeLeft", "MoveStartStrafeLeft"),
    (0x00B9, "MsgMoveStartStrafeRight", "MoveStartStrafeRight"),
    (0x00BA, "MsgMoveStopStrafe", "MoveStopStrafe"),
    (0x00BB, "MsgMoveJump", "MoveJump"),
    (0x00BC, "MsgMoveStartTurnLeft", "MoveStartTurnLeft"),
    (0x00BD, "MsgMoveStartTurnRight", "MoveStartTurnRight"),
    (0x00BE, "MsgMoveStopTurn", "MoveStopTurn"),
    (0x00BF, "MsgMoveStartPitchUp", "MoveStartPitchUp"),
    (0x00C0, "MsgMoveStartPitchDown", "MoveStartPitchDown"),
    (0x00C1, "MsgMoveStopPitch", "MoveStopPitch"),
    (0x00C2, "MsgMoveSetRunMode", "MoveSetRunMode"),
    (0x00C3, "MsgMoveSetWalkMode", "MoveSetWalkMode"),
    (0x00C9, "MsgMoveFallLand", "MoveFallLand"),
    (0x00CA, "MsgMoveStartSwim", "MoveStartSwim"),
    (0x00CB, "MsgMoveStopSwim", "MoveStopSwim"),
    (0x00DA, "MsgMoveSetFacing", "MoveSetFacing"),
    (0x00DB, "MsgMoveSetPitch", "MoveSetPitch"),
    (0x00EE, "MsgMoveHeartbeat", "MoveHeartbeat"),
    (0x0359, "MsgMoveStartAscend", "MoveStartAscend"),
    (0x035A, "MsgMoveStopAscend", "MoveStopAscend"),
    (0x03A7, "MsgMoveStartDescend", "MoveStartDescend"),
];

const SERVER_CASES: [(u16, &str, &str); 24] = [
    (0x00B5, "MsgMoveStartForward", "SmsgMoveStartForward"),
    (0x00B7, "MsgMoveStop", "SmsgMoveStop"),
    (0x00B8, "MsgMoveStartStrafeLeft", "SmsgMoveStartStrafeLeft"),
    (
        0x00B9,
        "MsgMoveStartStrafeRight",
        "SmsgMoveStartStrafeRight",
    ),
    (0x00BA, "MsgMoveStopStrafe", "SmsgMoveStopStrafe"),
    (0x00BB, "MsgMoveJump", "SmsgMoveJump"),
    (0x00BC, "MsgMoveStartTurnLeft", "SmsgMoveStartTurnLeft"),
    (0x00BD, "MsgMoveStartTurnRight", "SmsgMoveStartTurnRight"),
    (0x00BE, "MsgMoveStopTurn", "SmsgMoveStopTurn"),
    (0x00BF, "MsgMoveStartPitchUp", "SmsgMoveStartPitchUp"),
    (0x00C0, "MsgMoveStartPitchDown", "SmsgMoveStartPitchDown"),
    (0x00C1, "MsgMoveStopPitch", "SmsgMoveStopPitch"),
    (0x00C2, "MsgMoveSetRunMode", "SmsgMoveSetRunMode"),
    (0x00C3, "MsgMoveSetWalkMode", "SmsgMoveSetWalkMode"),
    (0x00C9, "MsgMoveFallLand", "SmsgMoveFallLand"),
    (0x00CA, "MsgMoveStartSwim", "SmsgMoveStartSwim"),
    (0x00CB, "MsgMoveStopSwim", "SmsgMoveStopSwim"),
    (0x00DA, "MsgMoveSetFacing", "SmsgMoveSetFacing"),
    (0x00DB, "MsgMoveSetPitch", "SmsgMoveSetPitch"),
    (0x00EE, "MsgMoveHeartbeat", "SmsgMoveHeartbeat"),
    (
        0x034A,
        "SmsgMoveUpdateCanTransitionBetweenSwimAndFly",
        "SmsgMoveUpdateCanTransitionBetweenSwimAndFly",
    ),
    (0x0359, "MsgMoveStartAscend", "SmsgMoveStartAscend"),
    (0x035A, "MsgMoveStopAscend", "SmsgMoveStopAscend"),
    (0x03A7, "MsgMoveStartDescend", "SmsgMoveStartDescend"),
];

fn body() -> Vec<u8> {
    let row = SHAPES
        .lines()
        .find(|line| line.starts_with(&format!("{SHAPE_ID}\t")))
        .expect("SPEC-018 shape ID exists");
    let hex = row.split('\t').nth(10).expect("shape row has body column");
    let mut body = MOVER_PREFIX.to_vec();
    let (pairs, remainder) = hex.as_bytes().as_chunks::<2>();
    assert!(remainder.is_empty(), "fixture hex has even length");
    body.extend(pairs.iter().map(|pair| {
        let octet = std::str::from_utf8(pair).expect("fixture hex is ASCII");
        u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal")
    }));
    body
}

fn rows() -> Vec<Vec<&'static str>> {
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    lines.map(|line| line.split('\t').collect()).collect()
}

fn manifest_row<'a>(
    rows: &'a [Vec<&'static str>],
    opcode: u32,
    direction: &str,
) -> &'a [&'static str] {
    let opcode_text = format!("0x{opcode:04X}");
    let matching: Vec<_> = rows
        .iter()
        .filter(|row| {
            row.len() == 10 && row[2] == opcode_text && row[3] == direction && row[6] == "SPEC-019"
        })
        .collect();
    assert_eq!(matching.len(), 1, "SPEC-019 {direction} {opcode_text}");
    matching[0]
}

#[test]
fn every_spec_019_manifest_direction_dispatches_the_nested_shape_fixture() {
    let rows = rows();
    let body = body();
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (opcode_value, payload, variant) in CLIENT_CASES {
        let row = manifest_row(&rows, opcode_value, "C2S");
        let opcode_text = format!("0x{opcode_value:04X}");
        assert_eq!(row[0], "world");
        assert_eq!(row[1], "32");
        assert_eq!(row[4], format!("{MESSAGE_TYPE}{payload}"));
        assert_eq!(
            row[5],
            format!("wrath_protocol::world::framing::ClientWorldMessage::{variant}")
        );
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{SHAPE_ID}@{SHAPE_PATH}"));

        let opcode = ClientOpcode::new(opcode_value);
        let message = decode_client_body(opcode, &body, &limits)
            .expect("manifest client movement fixture dispatches");
        assert_eq!(message.opcode(), opcode, "{opcode_text}");
        assert!(format!("{message:?}").contains(&format!("{variant}(")));
        assert_eq!(
            message
                .encode_body(ZlibCompressionLevel::None)
                .expect("client movement message encodes"),
            body
        );
    }

    for (opcode_value, payload, variant) in SERVER_CASES {
        let opcode_value = u32::from(opcode_value);
        let row = manifest_row(&rows, opcode_value, "S2C");
        let opcode_text = format!("0x{opcode_value:04X}");
        assert_eq!(row[0], "world");
        assert_eq!(row[1], "16");
        assert_eq!(row[4], format!("{MESSAGE_TYPE}{payload}"));
        assert_eq!(
            row[5],
            format!(
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{variant}"
            )
        );
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{SHAPE_ID}@{SHAPE_PATH}"));

        let opcode = ServerOpcode::new(
            u16::try_from(opcode_value).expect("manifest server opcode fits u16"),
        );
        let message = decode_server_body(opcode, &body, &limits, &context)
            .expect("manifest server movement fixture dispatches");
        assert_eq!(message.opcode(), opcode, "{opcode_text}");
        assert!(format!("{message:?}").contains(&format!("{variant}(")));
        assert_eq!(
            message
                .encode_body(ZlibCompressionLevel::None)
                .expect("server movement message encodes"),
            body
        );
    }
    assert_eq!(CLIENT_CASES.len() + SERVER_CASES.len(), 47);
}
