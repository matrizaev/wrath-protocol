//! SPEC-068 typed dispatch coverage for admitted SPEC-066 redirect/control messages.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

struct ClientFixture {
    opcode: u32,
    name: &'static str,
    bytes: &'static str,
}

const CLIENT_FIXTURES: &[ClientFixture] = &[
    ClientFixture {
        opcode: 0x050E,
        name: "redirection-failed",
        bytes: include_str!("fixtures/spec_066/redirection-failed.hex"),
    },
    ClientFixture {
        opcode: 0x0510,
        name: "suspend-comms-ack-max",
        bytes: include_str!("fixtures/spec_066/suspend-comms-ack-max.hex"),
    },
    ClientFixture {
        opcode: 0x0512,
        name: "auth-continued-session",
        bytes: include_str!("fixtures/spec_066/auth-continued-session.hex"),
    },
    ClientFixture {
        opcode: 0x0512,
        name: "auth-empty-account",
        bytes: include_str!("fixtures/spec_066/auth-empty-account.hex"),
    },
];

struct ServerFixture {
    opcode: u16,
    name: &'static str,
    bytes: &'static str,
}

const SERVER_FIXTURES: &[ServerFixture] = &[
    ServerFixture {
        opcode: 0x050D,
        name: "redirect-client",
        bytes: include_str!("fixtures/spec_066/redirect-client.hex"),
    },
    ServerFixture {
        opcode: 0x050D,
        name: "redirect-client-all-max",
        bytes: include_str!("fixtures/spec_066/redirect-client-all-max.hex"),
    },
    ServerFixture {
        opcode: 0x050F,
        name: "suspend-comms-zero",
        bytes: include_str!("fixtures/spec_066/suspend-comms-zero.hex"),
    },
    ServerFixture {
        opcode: 0x0511,
        name: "force-send-queued-empty",
        bytes: include_str!("fixtures/spec_066/force-send-queued-empty.hex"),
    },
];

#[expect(
    clippy::expect_used,
    reason = "checked-in independent hexadecimal fixture literals are valid"
)]
fn fixture_bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x050E => matches!(message, ClientWorldMessage::RedirectionFailed(_)),
        0x0510 => matches!(message, ClientWorldMessage::SuspendCommsAck(_)),
        0x0512 => matches!(message, ClientWorldMessage::RedirectionAuthProof(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x050D => matches!(payload, ServerWorldPayload::SmsgRedirectClient(_)),
        0x050F => matches!(payload, ServerWorldPayload::SmsgSuspendComms(_)),
        0x0511 => matches!(payload, ServerWorldPayload::SmsgForceSendQueuedPackets(_)),
        _ => false,
    }
}

#[test]
fn admitted_redirection_client_directions_route_all_owner_fixtures() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for case in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(case.opcode);
        let body = fixture_bytes(case.bytes);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-066 client fixture routes through canonical owner");
        assert!(
            client_variant_matches(case.opcode, &decoded),
            "{}",
            case.name
        );
        assert_eq!(decoded.opcode(), opcode, "{}", case.name);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-066 client body encodes"),
            body,
            "{}",
            case.name
        );
    }
}

#[test]
fn admitted_redirection_server_directions_route_fixtures_and_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(case.opcode);
        let body = fixture_bytes(case.bytes);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-066 server fixture routes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{}", case.name);
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-066 leaf fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(case.opcode, payload),
            "{}",
            case.name
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-066 server body encodes"),
            body,
            "{}",
            case.name
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&case.opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("SPEC-066 owner parser stops before following compound sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{}", case.name);
        assert!(
            server_variant_matches(
                case.opcode,
                sequence.first().expect("redirect child exists")
            ),
            "{}",
            case.name
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_redirection_client_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x050E, 0x0510, 0x0512] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
    }

    #[test]
    fn arbitrary_redirection_server_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..128)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x050D, 0x050F, 0x0511] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
