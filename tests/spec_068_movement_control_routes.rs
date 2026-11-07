//! SPEC-068 typed dispatch coverage for SPEC-020 movement-update routes.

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

const CLIENT_MOVEMENT_OPCODES: [u32; 5] = [0x00B6, 0x02CA, 0x02D1, 0x0346, 0x038D];
const COUNTER_ACK_OPCODES: [u32; 5] = [0x00E9, 0x00EB, 0x00F0, 0x04CF, 0x04D1];
const SCALAR_ACK_OPCODES: [u32; 14] = [
    0x00E3, 0x00E5, 0x00E7, 0x00F6, 0x02CF, 0x02D0, 0x02DB, 0x02DD, 0x02DF, 0x0340, 0x0345, 0x0382,
    0x0384, 0x0517,
];
const SERVER_MOVEMENT_OPCODES: [u16; 11] = [
    0x00B6, 0x00D9, 0x00EC, 0x00ED, 0x00F7, 0x02B0, 0x02B1, 0x0341, 0x0342, 0x03AD, 0x04D2,
];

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
fn client_movement_control_fixed_bodies_route_through_spec020_owner() {
    let cases = [
        (
            0x00E0,
            hex_bytes(include_str!("fixtures/spec_020/charm-port.hex")),
        ),
        (
            0x00E1,
            hex_bytes(include_str!("fixtures/spec_020/raw-position.hex")),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, body) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-020 client fixed body routes through owner codec");
        assert_eq!(decoded.opcode(), opcode);
        match raw_opcode {
            0x00E0 => assert!(matches!(decoded, ClientWorldMessage::CharmPortCheat(_))),
            0x00E1 => assert!(matches!(decoded, ClientWorldMessage::MoveSetRawPosition(_))),
            _ => panic!("fixture opcode is a reviewed SPEC-020 client body"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed client movement-control body encodes"),
            body
        );
    }
}

#[test]
fn client_events_acks_and_time_skip_route_through_spec020_owner() {
    let movement = hex_bytes(include_str!("fixtures/spec_020/movement.hex"));
    let counter = hex_bytes(include_str!("fixtures/spec_020/counter-ack.hex"));
    let scalar = hex_bytes(include_str!("fixtures/spec_020/pitch-rate-ack.hex"));
    let time_skip = hex_bytes(include_str!("fixtures/spec_020/transition-control.hex"));
    let limits = WorldDecodeLimits::new(usize::MAX);
    let cases = CLIENT_MOVEMENT_OPCODES
        .into_iter()
        .map(|opcode| (opcode, movement.as_slice()))
        .chain(
            COUNTER_ACK_OPCODES
                .into_iter()
                .map(|opcode| (opcode, counter.as_slice())),
        )
        .chain(
            SCALAR_ACK_OPCODES
                .into_iter()
                .map(|opcode| (opcode, scalar.as_slice())),
        )
        .chain([(0x045D, scalar.as_slice()), (0x02CE, time_skip.as_slice())]);

    for (raw_opcode, body) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, body, &limits)
            .expect("SPEC-020 client movement-control fixture routes through owner codec");
        assert_eq!(decoded.opcode(), opcode, "{raw_opcode:04X}");
        match raw_opcode {
            0x00B6 | 0x02CA | 0x02D1 | 0x0346 | 0x038D => {
                assert!(matches!(decoded, ClientWorldMessage::MovementEvent(_)));
            }
            0x00E9 | 0x00EB | 0x00F0 | 0x04CF | 0x04D1 => {
                assert!(matches!(decoded, ClientWorldMessage::CounterAck(_)));
            }
            0x045D => assert!(matches!(
                decoded,
                ClientWorldMessage::ForcePitchRateChangeAck(_)
            )),
            0x02CE => assert!(matches!(decoded, ClientWorldMessage::MoveTimeSkipped(_))),
            _ => assert!(matches!(decoded, ClientWorldMessage::ScalarAck(_))),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed movement-control client body encodes"),
            body,
            "{raw_opcode:04X}"
        );
    }
}

#[test]
fn assigned_movement_control_requests_route_through_spec020_owner() {
    let cases = [
        (
            0x0194,
            hex_bytes(include_str!("fixtures/spec_020/quest-remove.hex")),
        ),
        (
            0x0257,
            hex_bytes(include_str!("fixtures/spec_020/auction-remove.hex")),
        ),
        (
            0x026A,
            hex_bytes(include_str!("fixtures/spec_020/active-mover.hex")),
        ),
        (
            0x048A,
            hex_bytes(include_str!("fixtures/spec_020/glyph-remove.hex")),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, body) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-020 assigned request routes through owner codec");
        assert_eq!(decoded.opcode(), opcode);
        match raw_opcode {
            0x0194 => assert!(matches!(
                decoded,
                ClientWorldMessage::QuestlogRemoveQuest(_)
            )),
            0x0257 => assert!(matches!(decoded, ClientWorldMessage::AuctionRemoveItem(_))),
            0x026A => assert!(matches!(decoded, ClientWorldMessage::SetActiveMover(_))),
            0x048A => assert!(matches!(decoded, ClientWorldMessage::RemoveGlyph(_))),
            _ => panic!("fixture opcode is an admitted SPEC-020 client request"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed assigned request encodes"),
            body
        );
    }
}

#[test]
fn start_backward_and_server_movement_updates_route_through_spec020_owner() {
    let body = hex_bytes(include_str!("fixtures/spec_020/movement.hex"));
    let limits = WorldDecodeLimits::new(usize::MAX);
    let client_opcode = ClientOpcode::new(0x00B6);
    let client = decode_client_body(client_opcode, &body, &limits)
        .expect("SPEC-020 client movement event routes through its owner codec");
    assert!(matches!(client, ClientWorldMessage::MovementEvent(_)));
    assert_eq!(client.opcode(), client_opcode);
    assert_eq!(
        client
            .encode_body(ZlibCompressionLevel::None)
            .expect("client movement event encodes"),
        body
    );

    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for raw_opcode in SERVER_MOVEMENT_OPCODES {
        let server_opcode = ServerOpcode::new(raw_opcode);
        let server = decode_server_body(server_opcode, &body, &limits, &context)
            .expect("SPEC-020 server movement update routes through its owner codec");
        assert_eq!(server.opcode(), server_opcode, "{raw_opcode:04X}");
        let ServerWorldMessage::Payload(payload) = &server else {
            panic!("movement-update fixture decodes as typed payload");
        };
        assert!(
            matches!(payload, ServerWorldPayload::SmsgMovementUpdate(_)),
            "{raw_opcode:04X}"
        );
        assert_eq!(
            server
                .encode_body(ZlibCompressionLevel::None)
                .expect("server movement update encodes"),
            body,
            "{raw_opcode:04X}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("movement-info reader stops before sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{raw_opcode:04X}");
        assert!(matches!(
            sequence.first(),
            Some(ServerWorldPayload::SmsgMovementUpdate(_))
        ));
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_movement_update_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..256)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in CLIENT_MOVEMENT_OPCODES
            .into_iter()
            .chain(COUNTER_ACK_OPCODES)
            .chain(SCALAR_ACK_OPCODES)
            .chain([0x045D, 0x02CE, 0x00E0, 0x00E1, 0x0194, 0x0257, 0x026A, 0x048A])
        {
            let _client = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
        for opcode in SERVER_MOVEMENT_OPCODES {
            let _server = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
