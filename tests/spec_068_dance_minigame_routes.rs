//! SPEC-068 typed dispatch coverage for admitted SPEC-061 dance/minigame messages.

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
        opcode: 0x02F8,
        name: "minigame-move-raw",
        bytes: include_str!("fixtures/spec_061/minigame-move-raw.hex"),
    },
    ClientFixture {
        opcode: 0x044B,
        name: "play-dance-request",
        bytes: include_str!("fixtures/spec_061/play-dance-request.hex"),
    },
    ClientFixture {
        opcode: 0x044E,
        name: "stop-dance-zero",
        bytes: include_str!("fixtures/spec_061/stop-dance-zero.hex"),
    },
    ClientFixture {
        opcode: 0x044E,
        name: "stop-dance-raw-e7",
        bytes: include_str!("fixtures/spec_061/stop-dance-raw-e7.hex"),
    },
    ClientFixture {
        opcode: 0x0450,
        name: "dance-sync-empty",
        bytes: include_str!("fixtures/spec_061/dance-sync-empty.hex"),
    },
    ClientFixture {
        opcode: 0x0451,
        name: "dance-query-request",
        bytes: include_str!("fixtures/spec_061/dance-query-request.hex"),
    },
];

struct ServerFixture {
    opcode: u16,
    name: &'static str,
    bytes: &'static str,
    canonical_bytes: Option<&'static str>,
}

const SERVER_FIXTURES: &[ServerFixture] = &[
    ServerFixture {
        opcode: 0x02F6,
        name: "minigame-setup-state-01",
        bytes: include_str!("fixtures/spec_061/minigame-setup-state-01.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x02F6,
        name: "minigame-setup-state-02",
        bytes: include_str!("fixtures/spec_061/minigame-setup-state-02.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x02F7,
        name: "minigame-state-update",
        bytes: include_str!("fixtures/spec_061/minigame-state-update.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x044A,
        name: "notify-dance-error",
        bytes: include_str!("fixtures/spec_061/notify-dance-error.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x044A,
        name: "notify-dance-nonutf8",
        bytes: include_str!("fixtures/spec_061/notify-dance-nonutf8.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x044C,
        name: "play-dance-update",
        bytes: include_str!("fixtures/spec_061/play-dance-update.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x044F,
        name: "stop-dance-update",
        bytes: include_str!("fixtures/spec_061/stop-dance-update.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0452,
        name: "dance-query-denied",
        bytes: include_str!("fixtures/spec_061/dance-query-denied.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0452,
        name: "dance-query-record-zero-moves",
        bytes: include_str!("fixtures/spec_061/dance-query-record-zero-moves.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0452,
        name: "dance-query-response-name-127",
        bytes: include_str!("fixtures/spec_061/dance-query-response-name-127.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0452,
        name: "dance-query-record-one-move",
        bytes: include_str!("fixtures/spec_061/dance-query-record-one-move.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0452,
        name: "dance-query-selected-zero-guid",
        bytes: include_str!("fixtures/spec_061/dance-query-selected-zero-guid.hex"),
        canonical_bytes: Some(include_str!(
            "fixtures/spec_061/dance-query-selected-zero-guid-canonical.hex"
        )),
    },
    ServerFixture {
        opcode: 0x0452,
        name: "dance-query-selected-zero-guid-canonical",
        bytes: include_str!("fixtures/spec_061/dance-query-selected-zero-guid-canonical.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0452,
        name: "dance-query-response-name-128",
        bytes: include_str!("fixtures/spec_061/dance-query-response-name-128.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0453,
        name: "dance-invalidate",
        bytes: include_str!("fixtures/spec_061/dance-invalidate.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0455,
        name: "learned-dance-moves-zero",
        bytes: include_str!("fixtures/spec_061/learned-dance-moves-zero.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0455,
        name: "learned-dance-moves-raw",
        bytes: include_str!("fixtures/spec_061/learned-dance-moves-raw.hex"),
        canonical_bytes: None,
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
        0x02F8 => matches!(message, ClientWorldMessage::MinigameMove(_)),
        0x044B => matches!(message, ClientWorldMessage::PlayDance(_)),
        0x044E => matches!(message, ClientWorldMessage::StopDance(_)),
        0x0450 => matches!(message, ClientWorldMessage::SyncDance(_)),
        0x0451 => matches!(message, ClientWorldMessage::DanceQuery(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x02F6 => matches!(payload, ServerWorldPayload::SmsgMinigameSetup(_)),
        0x02F7 => matches!(payload, ServerWorldPayload::SmsgMinigameState(_)),
        0x044A => matches!(payload, ServerWorldPayload::SmsgNotifyDance(_)),
        0x044C => matches!(payload, ServerWorldPayload::SmsgPlayDance(_)),
        0x044F => matches!(payload, ServerWorldPayload::SmsgStopDance(_)),
        0x0452 => matches!(payload, ServerWorldPayload::SmsgDanceQueryResponse(_)),
        0x0453 => matches!(payload, ServerWorldPayload::SmsgInvalidateDance(_)),
        0x0455 => matches!(payload, ServerWorldPayload::SmsgLearnedDanceMoves(_)),
        _ => false,
    }
}

#[test]
fn admitted_dance_minigame_client_directions_route_owner_fixtures() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for case in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(case.opcode);
        let body = fixture_bytes(case.bytes);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-061 client fixture decodes through canonical owner");
        assert!(
            client_variant_matches(case.opcode, &decoded),
            "{}",
            case.name
        );
        assert_eq!(decoded.opcode(), opcode, "{}", case.name);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-061 client body encodes"),
            body,
            "{}",
            case.name
        );
    }
}

#[test]
fn admitted_dance_minigame_server_directions_route_fixtures_and_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(case.opcode);
        let body = fixture_bytes(case.bytes);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-061 server fixture decodes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{}", case.name);
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-061 leaf fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(case.opcode, payload),
            "{}",
            case.name
        );
        let expected_encoding = case
            .canonical_bytes
            .map_or_else(|| body.clone(), fixture_bytes);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-061 server body encodes"),
            expected_encoding,
            "{}",
            case.name
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&case.opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("SPEC-061 owner parser stops before following compound sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{}", case.name);
        assert!(
            server_variant_matches(case.opcode, sequence.first().expect("dance child exists")),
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
    fn arbitrary_dance_minigame_client_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x02F8, 0x044B, 0x044E, 0x0450, 0x0451] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
    }

    #[test]
    fn arbitrary_dance_minigame_server_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x02F6, 0x02F7, 0x044A, 0x044C, 0x044F, 0x0452, 0x0453, 0x0455] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
