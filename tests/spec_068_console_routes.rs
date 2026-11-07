//! SPEC-068 typed dispatch coverage for admitted SPEC-062 server messages.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::ServerOpcode;

struct ServerFixture {
    name: &'static str,
    bytes: &'static str,
}

const FORCE_ACTION_SHOW: [ServerFixture; 2] = [
    ServerFixture {
        name: "force-action-show-asymmetric",
        bytes: include_str!("fixtures/spec_062/force-action-show-asymmetric.hex"),
    },
    ServerFixture {
        name: "force-action-show-zero-max",
        bytes: include_str!("fixtures/spec_062/force-action-show-zero-max.hex"),
    },
];

const GODMODE: [ServerFixture; 3] = [
    ServerFixture {
        name: "godmode-disabled",
        bytes: include_str!("fixtures/spec_062/godmode-disabled.hex"),
    },
    ServerFixture {
        name: "godmode-noncanonical",
        bytes: include_str!("fixtures/spec_062/godmode-noncanonical.hex"),
    },
    ServerFixture {
        name: "godmode-max",
        bytes: include_str!("fixtures/spec_062/godmode-max.hex"),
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

fn routed_payload_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x001B => matches!(payload, ServerWorldPayload::SmsgForceActionShow(_)),
        0x0023 => matches!(payload, ServerWorldPayload::SmsgGodmode(_)),
        _ => false,
    }
}

#[test]
fn admitted_console_server_directions_route_independent_fixtures_and_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for (raw_opcode, cases) in [(0x001B, &FORCE_ACTION_SHOW[..]), (0x0023, &GODMODE[..])] {
        let opcode = ServerOpcode::new(raw_opcode);
        for case in cases {
            let body = fixture_bytes(case.bytes);
            let decoded = decode_server_body(opcode, &body, &limits, &context)
                .expect("SPEC-062 fixture routes through its canonical owner");
            assert_eq!(decoded.opcode(), opcode, "{}", case.name);
            let ServerWorldMessage::Payload(payload) = &decoded else {
                panic!("SPEC-062 leaf fixture decodes as a typed payload");
            };
            assert!(routed_payload_matches(raw_opcode, payload), "{}", case.name);
            assert_eq!(
                decoded
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("typed SPEC-062 server body encodes"),
                body,
                "{}",
                case.name
            );

            let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
            compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
            compound_body.extend_from_slice(&body);
            compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
            let compound = SmsgMultiplePackets::decode_body(&compound_body)
                .expect("fixed console body stops at following compound sibling");
            let sequence = compound.sequence(0).expect("compound root sequence exists");
            assert_eq!(sequence.len(), 2, "{}", case.name);
            assert!(routed_payload_matches(
                raw_opcode,
                sequence.first().expect("console child exists")
            ));
            assert!(matches!(
                sequence.get(1),
                Some(ServerWorldPayload::SmsgLogoutComplete(_))
            ));
        }
    }
}

proptest! {
    #[test]
    fn arbitrary_console_server_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..128)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x001B, 0x0023] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
