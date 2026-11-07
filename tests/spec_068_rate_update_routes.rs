//! SPEC-068 typed dispatch coverage for admitted SPEC-020 movement rate updates.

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

const OPCODES: [u16; 9] = [
    0x00CD, 0x00CF, 0x00D1, 0x00D3, 0x00D5, 0x00D8, 0x037E, 0x0380, 0x045B,
];

#[test]
fn all_admitted_rate_updates_route_exact_bytes_and_leave_sibling() {
    let body = hex_bytes(include_str!(
        "fixtures/spec_020/collision-height-update.hex"
    ));
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for raw_opcode in OPCODES {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-020 rate-update body routes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{raw_opcode:04X}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("rate-update fixture decodes as one typed payload");
        };
        assert!(matches!(payload, ServerWorldPayload::SmsgRateUpdate(_)));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed rate-update body encodes"),
            body,
            "{raw_opcode:04X}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("rate-update parser stops before logout sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{raw_opcode:04X}");
        assert!(matches!(
            sequence.first(),
            Some(ServerWorldPayload::SmsgRateUpdate(_))
        ));
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_rate_update_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..256)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in OPCODES {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
