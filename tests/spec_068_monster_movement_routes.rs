//! SPEC-068 dispatch coverage for all admitted SPEC-021 directions.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::types::{F32Bits, Guid, Vector4};
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::monster_movement::CmsgMoveSplineDone;
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, MovementFlags, MovementInfo, MovementInfoFields,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[expect(
    clippy::expect_used,
    reason = "checked-in independent hexadecimal fixture literals are valid"
)]
fn hex_bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-021 dispatch fixture IDs and hex are reviewed"
)]
fn dispatch_fixture(id: &str) -> Vec<u8> {
    let hex = include_str!("fixtures/spec_021/dispatch-bodies.tsv")
        .lines()
        .filter_map(|line| line.split_once('|'))
        .find(|(fixture_id, _)| *fixture_id == id)
        .expect("SPEC-021 dispatch fixture ID exists")
        .1;
    hex_bytes(hex)
}

fn server_context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

fn admitted_server_bodies() -> Vec<(u16, Vec<u8>)> {
    let mut bodies = vec![
        (
            0x00DD,
            hex_bytes(include_str!("fixtures/spec_021/stop.hex")),
        ),
        (
            0x02AE,
            hex_bytes(include_str!("fixtures/spec_021/transport-stop.hex")),
        ),
        (0x0388, dispatch_fixture("S021-0388-SC")),
    ];
    for opcode in [
        0x02FE, 0x02FF, 0x0300, 0x0301, 0x0302, 0x0303, 0x0385, 0x0386, 0x045E,
    ] {
        bodies.push((opcode, dispatch_fixture("S021-SPLINE-RATE-SC")));
    }
    for opcode in [
        0x0304, 0x0305, 0x0306, 0x0307, 0x0308, 0x0309, 0x030A, 0x030B, 0x030C, 0x030D, 0x030E,
        0x031A, 0x0422, 0x0423, 0x04D3, 0x04D4,
    ] {
        bodies.push((opcode, dispatch_fixture("S021-SPLINE-STATE-SC")));
    }
    bodies
}

#[test]
fn all_28_server_opcodes_route_and_compound_children_stop_at_owner_boundaries() {
    let cases = admitted_server_bodies();
    assert_eq!(cases.len(), 28, "SPEC-021 admits 28 server directions");
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = server_context();

    for (raw_opcode, body) in &cases {
        let opcode = ServerOpcode::new(*raw_opcode);
        let decoded = decode_server_body(opcode, body, &limits, &context)
            .expect("SPEC-021 server body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode);
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-021 body decodes as typed payload");
        };
        match *raw_opcode {
            0x00DD => assert!(matches!(payload, ServerWorldPayload::SmsgMonsterMove(_))),
            0x02AE => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgMonsterMoveTransport(_)
            )),
            0x0388 => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgFlightSplineSync(_)
            )),
            0x02FE | 0x02FF | 0x0300 | 0x0301 | 0x0302 | 0x0303 | 0x0385 | 0x0386 | 0x045E => {
                assert!(matches!(payload, ServerWorldPayload::SplineRate(_)));
            }
            _ => assert!(matches!(payload, ServerWorldPayload::SplineState(_))),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-021 payload encodes"),
            *body,
            "opcode {raw_opcode:04X}"
        );
    }

    let mut compound_body = Vec::new();
    for (opcode, body) in &cases {
        compound_body.extend_from_slice(&opcode.to_le_bytes());
        compound_body.extend_from_slice(body);
    }
    compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
    let compound = SmsgMultiplePackets::decode_body(&compound_body)
        .expect("each SPEC-021 owner parser stops before next packed child");
    let sequence = compound.sequence(0).expect("compound root sequence exists");
    assert_eq!(sequence.len(), 29);
    for (index, (opcode, _)) in cases.iter().enumerate() {
        let child = sequence.get(index).expect("one child exists per fixture");
        assert_eq!(child.opcode().value(), *opcode);
    }
    assert!(matches!(
        sequence.get(28),
        Some(ServerWorldPayload::SmsgLogoutComplete(_))
    ));
}

#[test]
fn spline_done_client_direction_routes_with_independent_body_bytes() {
    let body = dispatch_fixture("S021-02C9-CS");
    let limits = WorldDecodeLimits::new(usize::MAX);
    let opcode = ClientOpcode::new(CmsgMoveSplineDone::OPCODE);
    let decoded = decode_client_body(opcode, &body, &limits)
        .expect("SPEC-021 spline-done request routes through owner codec");
    assert_eq!(decoded.opcode(), opcode);
    assert!(matches!(decoded, ClientWorldMessage::MoveSplineDone(_)));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed spline-done request encodes"),
        body
    );

    let info = MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(0),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0x1122_3344,
        position: Vector4::new([
            F32Bits::from_bits(0x3f80_0000),
            F32Bits::from_bits(0x4000_0000),
            F32Bits::from_bits(0x4040_0000),
            F32Bits::from_bits(0x4080_0000),
        ]),
        transport: None,
        pitch: None,
        fall_time: 0x0102_0304,
        jump: None,
        spline_elevation: None,
    })
    .expect("literal MovementInfo fields satisfy wire representation");
    let message = CmsgMoveSplineDone::new(Guid::new(0), info, 0x9122_3344);
    assert_eq!(
        message.encode_body().expect("owner encodes literal fields"),
        body
    );
}

proptest! {
    #[test]
    fn arbitrary_spec021_dispatch_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..600)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = server_context();
        for (opcode, _) in admitted_server_bodies() {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
        let _client_result = decode_client_body(
            ClientOpcode::new(CmsgMoveSplineDone::OPCODE),
            &body,
            &limits,
        );
    }
}
