//! SPEC-068 typed dispatch coverage for SPEC-020 knockback command/update.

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
fn knockback_bodies_route_distinct_layouts_and_stop_before_sibling() {
    let cases = [
        (
            0x00EF,
            hex_bytes(include_str!("fixtures/spec_020/knockback-command.hex")),
        ),
        (
            0x00F1,
            hex_bytes(include_str!("fixtures/spec_020/knockback-update.hex")),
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
            .expect("SPEC-020 knockback fixture routes through canonical owner");
        assert_eq!(decoded.opcode(), opcode);
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("knockback fixture decodes as one typed payload");
        };
        match raw_opcode {
            0x00EF => assert!(matches!(payload, ServerWorldPayload::SmsgMoveKnockBack(_))),
            0x00F1 => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgMoveKnockBackBroadcast(_)
            )),
            _ => panic!("fixture opcode is an admitted SPEC-020 knockback direction"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed knockback body encodes"),
            body
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("knockback body parser stops before sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2);
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_knockback_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..256)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x00EF, 0x00F1] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
