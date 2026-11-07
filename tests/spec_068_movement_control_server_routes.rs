//! SPEC-068 typed dispatch coverage for remaining SPEC-020 server controls.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{ServerWorldMessage, decode_server_body};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::ServerOpcode;

#[expect(
    clippy::expect_used,
    reason = "checked-in independent hexadecimal fixture literals are valid"
)]
fn hex_bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn movement_control_server_metadata_transitions_and_collision_route_exactly() {
    let cases = [
        (
            0x0159,
            hex_bytes(include_str!("fixtures/spec_020/client-control.hex")),
        ),
        (
            0x0319,
            hex_bytes(include_str!("fixtures/spec_020/transition-control.hex")),
        ),
        (
            0x033E,
            hex_bytes(include_str!("fixtures/spec_020/transition-control.hex")),
        ),
        (
            0x033F,
            hex_bytes(include_str!("fixtures/spec_020/transition-control.hex")),
        ),
        (
            0x0518,
            hex_bytes(include_str!(
                "fixtures/spec_020/collision-height-update.hex"
            )),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (raw_opcode, body) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-020 server fixture routes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{raw_opcode:04X}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("movement-control fixture decodes as typed payload");
        };
        match raw_opcode {
            0x0159 => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgClientControlUpdate(_)
            )),
            0x0319 => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgMoveTimeSkipped(_)
            )),
            0x033E => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgMoveSetCanTransitionBetweenSwimAndFly(_)
            )),
            0x033F => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgMoveUnsetCanTransitionBetweenSwimAndFly(_)
            )),
            0x0518 => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgMoveSetCollisionHgt(_)
            )),
            _ => panic!("fixture opcode is an admitted SPEC-020 server row"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed movement-control body encodes"),
            body,
            "{raw_opcode:04X}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("movement-control parser stops before logout sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{raw_opcode:04X}");
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_movement_control_server_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..256)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x0159, 0x0319, 0x033E, 0x033F, 0x0518] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
