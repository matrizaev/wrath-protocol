//! SPEC-068 typed dispatch coverage for admitted SPEC-026 update bodies.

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
fn object_update_and_destroy_bodies_route_and_stop_before_siblings() {
    let cases = [
        (
            0x00A9,
            "values-health",
            hex_bytes(include_str!("fixtures/spec_026/values-health.hex")),
        ),
        (
            0x00A9,
            "mixed-records",
            hex_bytes(include_str!("fixtures/spec_026/mixed-records.hex")),
        ),
        (
            0x00AA,
            "destroy-alive",
            hex_bytes(include_str!("fixtures/spec_026/destroy-alive.hex")),
        ),
        (
            0x00AA,
            "destroy-death",
            hex_bytes(include_str!("fixtures/spec_026/destroy-death.hex")),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (raw_opcode, fixture_id, body) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-026 fixture routes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{fixture_id}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-026 leaf fixture decodes as one typed payload");
        };
        match raw_opcode {
            0x00A9 => assert!(matches!(payload, ServerWorldPayload::SmsgUpdateObject(_))),
            0x00AA => assert!(matches!(payload, ServerWorldPayload::SmsgDestroyObject(_))),
            _ => panic!("fixture opcode is one of the admitted SPEC-026 rows"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-026 server body encodes"),
            body,
            "{fixture_id}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("SPEC-026 owner reader stops before logout sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_id}");
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_object_update_server_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x00A9, 0x00AA] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
