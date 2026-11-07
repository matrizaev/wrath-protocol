//! SPEC-068 typed dispatch coverage for admitted SPEC-019 movement directions.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MOVER_PREFIX: [u8; 3] = [0x81, 0x23, 0xA1];
const CLIENT_OPCODES: &[u32] = &[
    0x00B5, 0x00B7, 0x00B8, 0x00B9, 0x00BA, 0x00BB, 0x00BC, 0x00BD, 0x00BE, 0x00BF, 0x00C0, 0x00C1,
    0x00C2, 0x00C3, 0x00C9, 0x00CA, 0x00CB, 0x00DA, 0x00DB, 0x00EE, 0x0359, 0x035A, 0x03A7,
];
const SERVER_OPCODES: &[u16] = &[
    0x00B5, 0x00B7, 0x00B8, 0x00B9, 0x00BA, 0x00BB, 0x00BC, 0x00BD, 0x00BE, 0x00BF, 0x00C0, 0x00C1,
    0x00C2, 0x00C3, 0x00C9, 0x00CA, 0x00CB, 0x00DA, 0x00DB, 0x00EE, 0x034A, 0x0359, 0x035A, 0x03A7,
];

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-018 shape fixture octets are valid hexadecimal"
)]
fn movement_body_fixtures() -> Vec<(String, Vec<u8>)> {
    let mut fixtures = Vec::new();
    for row in include_str!("fixtures/spec_018/shapes.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let columns: Vec<&str> = row.split('\t').collect();
        let shape_id = columns.first().expect("shape row starts with fixture ID");
        let shape_hex = columns.get(10).expect("shape row has body hex column");
        let mut body = Vec::new();
        body.extend_from_slice(&MOVER_PREFIX);
        let (octets, remainder) = shape_hex.as_bytes().as_chunks::<2>();
        assert!(remainder.is_empty(), "shape fixture hex has even length");
        body.extend(octets.iter().map(|pair| {
            let octet = std::str::from_utf8(pair).expect("shape fixture hex is ASCII");
            u8::from_str_radix(octet, 16).expect("shape fixture octet is hexadecimal")
        }));
        fixtures.push(((*shape_id).to_owned(), body));
    }
    fixtures
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x00B5 => matches!(message, ClientWorldMessage::MoveStartForward(_)),
        0x00B7 => matches!(message, ClientWorldMessage::MoveStop(_)),
        0x00B8 => matches!(message, ClientWorldMessage::MoveStartStrafeLeft(_)),
        0x00B9 => matches!(message, ClientWorldMessage::MoveStartStrafeRight(_)),
        0x00BA => matches!(message, ClientWorldMessage::MoveStopStrafe(_)),
        0x00BB => matches!(message, ClientWorldMessage::MoveJump(_)),
        0x00BC => matches!(message, ClientWorldMessage::MoveStartTurnLeft(_)),
        0x00BD => matches!(message, ClientWorldMessage::MoveStartTurnRight(_)),
        0x00BE => matches!(message, ClientWorldMessage::MoveStopTurn(_)),
        0x00BF => matches!(message, ClientWorldMessage::MoveStartPitchUp(_)),
        0x00C0 => matches!(message, ClientWorldMessage::MoveStartPitchDown(_)),
        0x00C1 => matches!(message, ClientWorldMessage::MoveStopPitch(_)),
        0x00C2 => matches!(message, ClientWorldMessage::MoveSetRunMode(_)),
        0x00C3 => matches!(message, ClientWorldMessage::MoveSetWalkMode(_)),
        0x00C9 => matches!(message, ClientWorldMessage::MoveFallLand(_)),
        0x00CA => matches!(message, ClientWorldMessage::MoveStartSwim(_)),
        0x00CB => matches!(message, ClientWorldMessage::MoveStopSwim(_)),
        0x00DA => matches!(message, ClientWorldMessage::MoveSetFacing(_)),
        0x00DB => matches!(message, ClientWorldMessage::MoveSetPitch(_)),
        0x00EE => matches!(message, ClientWorldMessage::MoveHeartbeat(_)),
        0x0359 => matches!(message, ClientWorldMessage::MoveStartAscend(_)),
        0x035A => matches!(message, ClientWorldMessage::MoveStopAscend(_)),
        0x03A7 => matches!(message, ClientWorldMessage::MoveStartDescend(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x00B5 => matches!(payload, ServerWorldPayload::SmsgMoveStartForward(_)),
        0x00B7 => matches!(payload, ServerWorldPayload::SmsgMoveStop(_)),
        0x00B8 => matches!(payload, ServerWorldPayload::SmsgMoveStartStrafeLeft(_)),
        0x00B9 => matches!(payload, ServerWorldPayload::SmsgMoveStartStrafeRight(_)),
        0x00BA => matches!(payload, ServerWorldPayload::SmsgMoveStopStrafe(_)),
        0x00BB => matches!(payload, ServerWorldPayload::SmsgMoveJump(_)),
        0x00BC => matches!(payload, ServerWorldPayload::SmsgMoveStartTurnLeft(_)),
        0x00BD => matches!(payload, ServerWorldPayload::SmsgMoveStartTurnRight(_)),
        0x00BE => matches!(payload, ServerWorldPayload::SmsgMoveStopTurn(_)),
        0x00BF => matches!(payload, ServerWorldPayload::SmsgMoveStartPitchUp(_)),
        0x00C0 => matches!(payload, ServerWorldPayload::SmsgMoveStartPitchDown(_)),
        0x00C1 => matches!(payload, ServerWorldPayload::SmsgMoveStopPitch(_)),
        0x00C2 => matches!(payload, ServerWorldPayload::SmsgMoveSetRunMode(_)),
        0x00C3 => matches!(payload, ServerWorldPayload::SmsgMoveSetWalkMode(_)),
        0x00C9 => matches!(payload, ServerWorldPayload::SmsgMoveFallLand(_)),
        0x00CA => matches!(payload, ServerWorldPayload::SmsgMoveStartSwim(_)),
        0x00CB => matches!(payload, ServerWorldPayload::SmsgMoveStopSwim(_)),
        0x00DA => matches!(payload, ServerWorldPayload::SmsgMoveSetFacing(_)),
        0x00DB => matches!(payload, ServerWorldPayload::SmsgMoveSetPitch(_)),
        0x00EE => matches!(payload, ServerWorldPayload::SmsgMoveHeartbeat(_)),
        0x034A => matches!(
            payload,
            ServerWorldPayload::SmsgMoveUpdateCanTransitionBetweenSwimAndFly(_)
        ),
        0x0359 => matches!(payload, ServerWorldPayload::SmsgMoveStartAscend(_)),
        0x035A => matches!(payload, ServerWorldPayload::SmsgMoveStopAscend(_)),
        0x03A7 => matches!(payload, ServerWorldPayload::SmsgMoveStartDescend(_)),
        _ => false,
    }
}

#[test]
fn all_admitted_player_movement_routes_preserve_130_independent_nested_shapes() {
    let fixtures = movement_body_fixtures();
    assert_eq!(fixtures.len(), 130, "SPEC-018 fixture table has 130 shapes");
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for raw_opcode in CLIENT_OPCODES {
        let opcode = ClientOpcode::new(*raw_opcode);
        for (shape_id, body) in &fixtures {
            let decoded = decode_client_body(opcode, body, &limits)
                .expect("SPEC-019 client shape routes through canonical owner");
            assert!(
                client_variant_matches(*raw_opcode, &decoded),
                "{raw_opcode:04X}/{shape_id}"
            );
            assert_eq!(decoded.opcode(), opcode, "{raw_opcode:04X}/{shape_id}");
            assert_eq!(
                decoded
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("typed SPEC-019 client body encodes"),
                *body,
                "{raw_opcode:04X}/{shape_id}"
            );
        }
    }

    for raw_opcode in SERVER_OPCODES {
        let opcode = ServerOpcode::new(*raw_opcode);
        for (shape_id, body) in &fixtures {
            let decoded = decode_server_body(opcode, body, &limits, &context)
                .expect("SPEC-019 server shape routes through canonical owner");
            assert_eq!(decoded.opcode(), opcode, "{raw_opcode:04X}/{shape_id}");
            let ServerWorldMessage::Payload(payload) = &decoded else {
                panic!("SPEC-019 leaf fixture decodes as one typed payload");
            };
            assert!(
                server_variant_matches(*raw_opcode, payload),
                "{raw_opcode:04X}/{shape_id}"
            );
            assert_eq!(
                decoded
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("typed SPEC-019 server body encodes"),
                *body,
                "{raw_opcode:04X}/{shape_id}"
            );
        }

        let (_, body) = fixtures.first().expect("movement fixture list is nonempty");
        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("fixed movement body stops at next server compound sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{raw_opcode:04X}");
        assert!(server_variant_matches(
            *raw_opcode,
            sequence.first().expect("movement child exists")
        ));
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_player_movement_client_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..128)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in CLIENT_OPCODES {
            let _result = decode_client_body(ClientOpcode::new(*opcode), &body, &limits);
        }
    }

    #[test]
    fn arbitrary_player_movement_server_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..128)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in SERVER_OPCODES {
            let _result = decode_server_body(ServerOpcode::new(*opcode), &body, &limits, &context);
        }
    }
}
