//! SPEC-068 typed dispatch coverage for SPEC-020 server movement commands.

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

const COUNTER_OPCODES: [u16; 12] = [
    0x00DE, 0x00DF, 0x00E8, 0x00EA, 0x00F2, 0x00F3, 0x00F4, 0x00F5, 0x0343, 0x0344, 0x04CE, 0x04D0,
];
const RATE_COMMAND_OPCODES: [u16; 9] = [
    0x00E4, 0x00E6, 0x02DA, 0x02DC, 0x02DE, 0x0381, 0x0383, 0x045C, 0x0516,
];

fn variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x00E2 => matches!(payload, ServerWorldPayload::SmsgForceRunSpeedChange(_)),
        0x00E4 | 0x00E6 | 0x02DA | 0x02DC | 0x02DE | 0x0381 | 0x0383 | 0x045C | 0x0516 => {
            matches!(payload, ServerWorldPayload::SmsgRateCommand(_))
        }
        0x00DE | 0x00DF | 0x00E8 | 0x00EA | 0x00F2 | 0x00F3 | 0x00F4 | 0x00F5 | 0x0343 | 0x0344
        | 0x04CE | 0x04D0 => {
            matches!(payload, ServerWorldPayload::SmsgCounterCommand(_))
        }
        _ => false,
    }
}

#[test]
fn server_command_fixtures_route_exact_bytes_and_leave_siblings() {
    let counter_body = hex_bytes(include_str!("fixtures/spec_020/transition-control.hex"));
    let rate_body = hex_bytes(include_str!("fixtures/spec_020/rate-command.hex"));
    let run_body = hex_bytes(include_str!("fixtures/spec_020/run-command.hex"));
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut cases: Vec<(u16, &[u8])> = COUNTER_OPCODES
        .into_iter()
        .map(|opcode| (opcode, counter_body.as_slice()))
        .collect();
    cases.extend(
        RATE_COMMAND_OPCODES
            .into_iter()
            .map(|opcode| (opcode, rate_body.as_slice())),
    );
    cases.push((0x00E2, &run_body));

    for (raw_opcode, body) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, body, &limits, &context)
            .expect("SPEC-020 command fixture routes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{raw_opcode:04X}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("movement command fixture decodes as typed payload");
        };
        assert!(variant_matches(raw_opcode, payload), "{raw_opcode:04X}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed movement command encodes"),
            body,
            "{raw_opcode:04X}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("movement command parser stops before logout sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{raw_opcode:04X}");
        assert!(
            variant_matches(
                raw_opcode,
                sequence.first().expect("movement command child exists")
            ),
            "{raw_opcode:04X}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_server_movement_commands_never_panic(body in proptest::collection::vec(any::<u8>(), 0..256)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in COUNTER_OPCODES.into_iter().chain(RATE_COMMAND_OPCODES).chain([0x00E2]) {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
