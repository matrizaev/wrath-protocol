//! SPEC-068 dispatch coverage for all admitted SPEC-028 directions.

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

#[expect(
    clippy::expect_used,
    reason = "checked-in independent SPEC-028 fixture octets are valid"
)]
fn hex_bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn server_context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

#[test]
fn all_four_client_combat_and_duel_directions_route_owner_fixtures() {
    let cases = [
        (
            0x0141,
            hex_bytes(include_str!("fixtures/spec_028/attack_swing.hex")),
        ),
        (
            0x0142,
            hex_bytes(include_str!("fixtures/spec_028/attack_stop_request.hex")),
        ),
        (
            0x016C,
            hex_bytes(include_str!("fixtures/spec_028/duel_accepted.hex")),
        ),
        (
            0x016D,
            hex_bytes(include_str!("fixtures/spec_028/duel_cancelled.hex")),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);

    for (raw_opcode, body) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-028 client body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode);
        match raw_opcode {
            0x0141 => assert!(matches!(decoded, ClientWorldMessage::AttackSwing(_))),
            0x0142 => assert!(matches!(decoded, ClientWorldMessage::AttackStop(_))),
            0x016C => assert!(matches!(decoded, ClientWorldMessage::DuelAccepted(_))),
            0x016D => assert!(matches!(decoded, ClientWorldMessage::DuelCancelled(_))),
            _ => panic!("fixture opcode is an admitted SPEC-028 client direction"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed combat/duel request encodes"),
            body
        );
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "single ordered table exercises every SPEC-028 server route and compound boundary"
)]
fn all_20_server_combat_and_duel_directions_route_with_shared_sibling_boundaries() {
    let cases = [
        (
            0x013C,
            hex_bytes(include_str!("fixtures/spec_028/ai_reaction.hex")),
        ),
        (
            0x0143,
            hex_bytes(include_str!("fixtures/spec_028/attack_start.hex")),
        ),
        (
            0x0144,
            hex_bytes(include_str!("fixtures/spec_028/attack_stop.hex")),
        ),
        (
            0x0145,
            hex_bytes(include_str!("fixtures/spec_028/attack_notinrange.hex")),
        ),
        (
            0x0146,
            hex_bytes(include_str!("fixtures/spec_028/attack_badfacing.hex")),
        ),
        (
            0x0148,
            hex_bytes(include_str!("fixtures/spec_028/attack_deadtarget.hex")),
        ),
        (
            0x0149,
            hex_bytes(include_str!("fixtures/spec_028/attack_cantattack.hex")),
        ),
        (
            0x014A,
            hex_bytes(include_str!("fixtures/spec_028/attacker_state_base.hex")),
        ),
        (
            0x014E,
            hex_bytes(include_str!("fixtures/spec_028/cancel_combat.hex")),
        ),
        (
            0x0167,
            hex_bytes(include_str!("fixtures/spec_028/duel_requested.hex")),
        ),
        (
            0x0168,
            hex_bytes(include_str!("fixtures/spec_028/duel_outofbounds.hex")),
        ),
        (
            0x0169,
            hex_bytes(include_str!("fixtures/spec_028/duel_inbounds.hex")),
        ),
        (
            0x016A,
            hex_bytes(include_str!("fixtures/spec_028/duel_complete.hex")),
        ),
        (
            0x016B,
            hex_bytes(include_str!("fixtures/spec_028/duel_winner.hex")),
        ),
        (
            0x01FC,
            hex_bytes(include_str!("fixtures/spec_028/environmental_damage.hex")),
        ),
        (
            0x0254,
            hex_bytes(include_str!("fixtures/spec_028/zone_under_attack.hex")),
        ),
        (
            0x0260,
            hex_bytes(include_str!("fixtures/spec_028/proc_resist.hex")),
        ),
        (
            0x0298,
            hex_bytes(include_str!("fixtures/spec_028/reset_ranged_timer.hex")),
        ),
        (
            0x02B7,
            hex_bytes(include_str!("fixtures/spec_028/duel_countdown.hex")),
        ),
        (
            0x02BD,
            hex_bytes(include_str!(
                "fixtures/spec_028/durability_damage_death.hex"
            )),
        ),
    ];
    assert_eq!(cases.len(), 20, "SPEC-028 has 20 server directions");
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = server_context();

    for (raw_opcode, body) in &cases {
        let opcode = ServerOpcode::new(*raw_opcode);
        let decoded = decode_server_body(opcode, body, &limits, &context)
            .expect("SPEC-028 server body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode);
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-028 body decodes as typed server payload");
        };
        assert_eq!(
            payload.opcode(),
            opcode,
            "typed payload opcode matches route"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed combat/duel notification encodes"),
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
        .expect("variable owner parsers stop before sibling opcodes");
    let sequence = compound.sequence(0).expect("compound root sequence exists");
    assert_eq!(sequence.len(), 21);
    for (index, (opcode, _)) in cases.iter().enumerate() {
        let child = sequence
            .get(index)
            .expect("each fixture yields one typed child");
        assert_eq!(child.opcode().value(), *opcode);
    }
    assert!(matches!(
        sequence.get(20),
        Some(ServerWorldPayload::SmsgLogoutComplete(_))
    ));
}

proptest! {
    #[test]
    fn arbitrary_spec028_dispatch_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x0141, 0x0142, 0x016C, 0x016D] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
        let context = server_context();
        for opcode in [
            0x013C, 0x0143, 0x0144, 0x0145, 0x0146, 0x0148, 0x0149, 0x014A,
            0x014E, 0x0167, 0x0168, 0x0169, 0x016A, 0x016B, 0x01FC, 0x0254,
            0x0260, 0x0298, 0x02B7, 0x02BD,
        ] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
