//! SPEC-068 typed dispatch coverage for SPEC-050 progression and faction messages.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const CLIENT_FIXTURES: [(u32, &str, &str); 3] = [
    (
        0x0125,
        "set faction at-war request",
        include_str!("fixtures/spec_050/atwar-raw.hex"),
    ),
    (
        0x0317,
        "set faction inactive request",
        include_str!("fixtures/spec_050/inactive-raw.hex"),
    ),
    (
        0x0318,
        "watched faction none sentinel",
        include_str!("fixtures/spec_050/watch-none.hex"),
    ),
];

const SERVER_FIXTURES: [(u16, &str, &str); 13] = [
    (
        0x0122,
        "initialize factions empty",
        include_str!("fixtures/spec_050/initialize-count-zero.hex"),
    ),
    (
        0x0122,
        "initialize factions 128 records",
        include_str!("fixtures/spec_050/initialize-count-128-zero-records.hex"),
    ),
    (
        0x0123,
        "set faction visible u32",
        include_str!("fixtures/spec_050/visible-32.hex"),
    ),
    (
        0x0124,
        "set faction standing counted records",
        include_str!("fixtures/spec_050/standing-two-records.hex"),
    ),
    (
        0x0124,
        "set faction standing raw rank octet",
        include_str!("fixtures/spec_050/standing-rank-byte-ff.hex"),
    ),
    (
        0x01D0,
        "XP gain kill branch",
        include_str!("fixtures/spec_050/xp-gain-kill-raw-float.hex"),
    ),
    (
        0x01D0,
        "XP gain unknown nonzero selector",
        include_str!("fixtures/spec_050/xp-gain-unknown-nonzero.hex"),
    ),
    (
        0x01D4,
        "level-up fourteen words",
        include_str!("fixtures/spec_050/level-up-all-words.hex"),
    ),
    (
        0x01F8,
        "exploration experience",
        include_str!("fixtures/spec_050/exploration-experience-raw.hex"),
    ),
    (
        0x02A5,
        "forced reactions empty",
        include_str!("fixtures/spec_050/forced-empty.hex"),
    ),
    (
        0x02A5,
        "forced reactions counted records",
        include_str!("fixtures/spec_050/forced-two-records.hex"),
    ),
    (
        0x0313,
        "server at-war state bits",
        include_str!("fixtures/spec_050/atwar-server-raw.hex"),
    ),
    (
        0x04ED,
        "XP toggle raw byte",
        include_str!("fixtures/spec_050/xp-toggle-raw-ff.hex"),
    ),
];

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-050 fixture octets are valid hexadecimal"
)]
fn fixture(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x0125 => matches!(message, ClientWorldMessage::SetFactionAtwar(_)),
        0x0317 => matches!(message, ClientWorldMessage::SetFactionInactive(_)),
        0x0318 => matches!(message, ClientWorldMessage::SetWatchedFaction(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x0122 => matches!(payload, ServerWorldPayload::SmsgInitializeFactions(_)),
        0x0123 => matches!(payload, ServerWorldPayload::SmsgSetFactionVisible(_)),
        0x0124 => matches!(payload, ServerWorldPayload::SmsgSetFactionStanding(_)),
        0x01D0 => matches!(payload, ServerWorldPayload::SmsgLogXpGain(_)),
        0x01D4 => matches!(payload, ServerWorldPayload::SmsgLevelUpInfo(_)),
        0x01F8 => matches!(payload, ServerWorldPayload::SmsgExplorationExperience(_)),
        0x02A5 => matches!(payload, ServerWorldPayload::SmsgSetForcedReactions(_)),
        0x0313 => matches!(payload, ServerWorldPayload::SmsgSetFactionAtwar(_)),
        0x04ED => matches!(payload, ServerWorldPayload::SmsgToggleXpGain(_)),
        _ => false,
    }
}

#[test]
fn admitted_progression_client_directions_route_exact_fixture_bodies() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, label, literal) in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-050 client fixture routes through its owner codec");
        assert!(client_variant_matches(raw_opcode, &decoded), "{label}");
        assert_eq!(decoded.opcode(), opcode, "{label}");
        let encoded = decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed faction client body re-encodes");
        assert_eq!(encoded.len(), body.len(), "{label} exact body length");
        assert_eq!(encoded, body, "{label} exact body bytes");
    }
}

#[test]
fn admitted_progression_server_directions_route_and_preserve_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for (raw_opcode, label, literal) in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-050 server fixture routes through its owner codec");
        assert_eq!(decoded.opcode(), opcode, "{label}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("progression fixture decodes as one typed payload");
        };
        assert!(server_variant_matches(raw_opcode, payload), "{label}");
        let encoded = decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed progression server body re-encodes");
        assert_eq!(encoded.len(), body.len(), "{label} exact body length");
        assert_eq!(encoded, body, "{label} exact body bytes");

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("progression codec ends at owner-defined compound boundary");
        let sequence = compound.sequence(0).expect("root compound sequence exists");
        assert_eq!(sequence.len(), 2, "{label}");
        assert!(
            server_variant_matches(
                raw_opcode,
                sequence.first().expect("progression child exists")
            ),
            "{label}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}
