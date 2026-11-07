//! SPEC-068 dispatch coverage for SPEC-058 opaque Warden outer bodies.

use proptest::prelude::{any, proptest};
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::DispatchError;
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, OpcodeError, ServerOpcode};

#[expect(
    clippy::expect_used,
    reason = "fixture hex is checked in as valid UTF-8 byte pairs"
)]
fn bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn admitted_client_warden_route_preserves_fixture_remainders() {
    for fixture in [
        include_str!("fixtures/spec_058/cmsg-empty.hex"),
        include_str!("fixtures/spec_058/cmsg-zero.hex"),
        include_str!("fixtures/spec_058/cmsg-mixed.hex"),
    ] {
        let body = bytes(fixture);
        let decoded = decode_client_body(
            ClientOpcode::new(0x02E7),
            &body,
            &WorldDecodeLimits::new(1_048_576),
        )
        .expect("SPEC-058 client Warden remainder routes through owner codec");
        assert_eq!(decoded.opcode().value(), 0x02E7);
        let ClientWorldMessage::WardenData(payload) = decoded else {
            panic!("client Warden opcode did not route to typed owner payload");
        };
        assert_eq!(payload.encrypted_data(), body);
        assert_eq!(
            payload.encode_body().expect("opaque Warden bytes encode"),
            body
        );
    }
}

#[test]
fn admitted_server_warden_route_preserves_fixture_remainders() {
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for fixture in [
        include_str!("fixtures/spec_058/smsg-empty.hex"),
        include_str!("fixtures/spec_058/smsg-zero.hex"),
        include_str!("fixtures/spec_058/smsg-mixed.hex"),
    ] {
        let body = bytes(fixture);
        let decoded = decode_server_body(
            ServerOpcode::new(0x02E6),
            &body,
            &WorldDecodeLimits::new(1_048_576),
            &context,
        )
        .expect("SPEC-058 server Warden remainder routes through owner codec");
        assert_eq!(decoded.opcode().value(), 0x02E6);
        let ServerWorldMessage::Payload(ServerWorldPayload::SmsgWardenData(payload)) = &decoded
        else {
            panic!("server Warden opcode did not route to typed owner payload");
        };
        assert_eq!(payload.encrypted_data(), body);
        assert_eq!(
            decoded
                .prepare_body(ZlibCompressionLevel::None)
                .expect("opaque Warden body prepares")
                .body(),
            body
        );
    }
}

#[test]
fn warden_routes_reject_opposite_directions() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    assert!(matches!(
        decode_client_body(ClientOpcode::new(0x02E6), &[], &limits),
        Err(DispatchError::Opcode(OpcodeError::WrongDirection { .. }))
    ));
    assert!(matches!(
        decode_server_body(ServerOpcode::new(0x02E7), &[], &limits, &context),
        Err(DispatchError::Opcode(OpcodeError::WrongDirection { .. }))
    ));
}

#[test]
fn warden_dispatchers_preserve_arbitrary_remainder_bytes() {
    proptest!(|(body in proptest::collection::vec(any::<u8>(), 0..=640))| {
        let limits = WorldDecodeLimits::new(1_048_576);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        let client = decode_client_body(ClientOpcode::new(0x02E7), &body, &limits)
            .expect("every supplied client remainder is valid at this layer");
        let ClientWorldMessage::WardenData(client_payload) = client else {
            panic!("client Warden dispatcher lost typed ownership");
        };
        assert_eq!(client_payload.encrypted_data(), body);

        let server = decode_server_body(ServerOpcode::new(0x02E6), &body, &limits, &context)
            .expect("every supplied server remainder is valid at this layer");
        let ServerWorldMessage::Payload(ServerWorldPayload::SmsgWardenData(server_payload)) = server
        else {
            panic!("server Warden dispatcher lost typed ownership");
        };
        assert_eq!(server_payload.encrypted_data(), body);
    });
}
