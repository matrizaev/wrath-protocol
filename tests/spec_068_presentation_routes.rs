//! SPEC-068 dispatch coverage for SPEC-057 presentation bodies.

use proptest::prelude::{any, proptest};
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

struct ClientCase {
    opcode: u32,
    name: &'static str,
    body: &'static str,
}

struct ServerCase {
    opcode: u16,
    name: &'static str,
    body: &'static str,
}

#[expect(
    clippy::expect_used,
    reason = "fixture hex is checked in as valid UTF-8 byte pairs"
)]
fn bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_cases() -> [ClientCase; 5] {
    [
        ClientCase {
            opcode: 0x00F9,
            name: "opening cinematic empty",
            body: include_str!("fixtures/spec_057/cinematic-empty.hex"),
        },
        ClientCase {
            opcode: 0x00FB,
            name: "next camera empty",
            body: include_str!("fixtures/spec_057/cinematic-empty.hex"),
        },
        ClientCase {
            opcode: 0x00FC,
            name: "complete cinematic empty",
            body: include_str!("fixtures/spec_057/cinematic-empty.hex"),
        },
        ClientCase {
            opcode: 0x01FD,
            name: "raw difficulty request",
            body: include_str!("fixtures/spec_057/change-player-difficulty.hex"),
        },
        ClientCase {
            opcode: 0x0329,
            name: "dungeon difficulty request direction",
            body: include_str!("fixtures/spec_057/set-dungeon-difficulty-client.hex"),
        },
    ]
}

fn server_cases() -> Vec<ServerCase> {
    let mut cases = Vec::new();
    cases.extend(server_time_cinematic_cases());
    cases.extend(server_difficulty_cases());
    cases.extend(server_audio_cases());
    cases.extend(server_world_state_cases());
    cases.extend(server_remaining_presentation_cases());
    cases
}

fn server_time_cinematic_cases() -> [ServerCase; 7] {
    [
        ServerCase {
            opcode: 0x0043,
            name: "game-time update",
            body: include_str!("fixtures/spec_057/game-time-update.hex"),
        },
        ServerCase {
            opcode: 0x0045,
            name: "game-time set",
            body: include_str!("fixtures/spec_057/game-time-set.hex"),
        },
        ServerCase {
            opcode: 0x0047,
            name: "game-speed raw bits",
            body: include_str!("fixtures/spec_057/game-speed-set.hex"),
        },
        ServerCase {
            opcode: 0x0049,
            name: "server time",
            body: include_str!("fixtures/spec_057/server-time.hex"),
        },
        ServerCase {
            opcode: 0x00FA,
            name: "cinematic sequence raw",
            body: include_str!("fixtures/spec_057/cinematic-sequence.hex"),
        },
        ServerCase {
            opcode: 0x00FA,
            name: "cinematic sequence zero",
            body: include_str!("fixtures/spec_057/cinematic-sequence-zero.hex"),
        },
        ServerCase {
            opcode: 0x00FA,
            name: "cinematic sequence maximum",
            body: include_str!("fixtures/spec_057/cinematic-sequence-max.hex"),
        },
    ]
}

fn server_difficulty_cases() -> [ServerCase; 11] {
    [
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result zero",
            body: include_str!("fixtures/spec_057/difficulty-result-0.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result one",
            body: include_str!("fixtures/spec_057/difficulty-result-1.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result two",
            body: include_str!("fixtures/spec_057/difficulty-result-2.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result three",
            body: include_str!("fixtures/spec_057/difficulty-result-3.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result four",
            body: include_str!("fixtures/spec_057/difficulty-result-4.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result five",
            body: include_str!("fixtures/spec_057/difficulty-result-5.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result six",
            body: include_str!("fixtures/spec_057/difficulty-result-6.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result seven",
            body: include_str!("fixtures/spec_057/difficulty-result-7.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result eight",
            body: include_str!("fixtures/spec_057/difficulty-result-8.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "difficulty result nine",
            body: include_str!("fixtures/spec_057/difficulty-result-9.hex"),
        },
        ServerCase {
            opcode: 0x020E,
            name: "unknown difficulty result selector",
            body: include_str!("fixtures/spec_057/difficulty-result-unknown.hex"),
        },
    ]
}

fn server_audio_cases() -> [ServerCase; 6] {
    [
        ServerCase {
            opcode: 0x0277,
            name: "music sound-kit zero",
            body: include_str!("fixtures/spec_057/play-music-zero.hex"),
        },
        ServerCase {
            opcode: 0x0277,
            name: "music sound-kit raw",
            body: include_str!("fixtures/spec_057/play-music-raw.hex"),
        },
        ServerCase {
            opcode: 0x0277,
            name: "music sound-kit maximum",
            body: include_str!("fixtures/spec_057/play-music-max.hex"),
        },
        ServerCase {
            opcode: 0x02D2,
            name: "sound sound-kit zero",
            body: include_str!("fixtures/spec_057/play-sound-zero.hex"),
        },
        ServerCase {
            opcode: 0x02D2,
            name: "sound sound-kit raw",
            body: include_str!("fixtures/spec_057/play-sound-raw.hex"),
        },
        ServerCase {
            opcode: 0x02D2,
            name: "sound sound-kit maximum",
            body: include_str!("fixtures/spec_057/play-sound-max.hex"),
        },
    ]
}

fn server_world_state_cases() -> [ServerCase; 4] {
    [
        ServerCase {
            opcode: 0x02C2,
            name: "empty world-state initialization",
            body: include_str!("fixtures/spec_057/world-states-init-empty.hex"),
        },
        ServerCase {
            opcode: 0x02C2,
            name: "multiple world-state records",
            body: include_str!("fixtures/spec_057/world-states-init.hex"),
        },
        ServerCase {
            opcode: 0x02C2,
            name: "world-state max identifiers",
            body: include_str!("fixtures/spec_057/world-states-init-one-max-ids.hex"),
        },
        ServerCase {
            opcode: 0x02C3,
            name: "world-state update",
            body: include_str!("fixtures/spec_057/world-state-update.hex"),
        },
    ]
}

fn server_remaining_presentation_cases() -> [ServerCase; 8] {
    [
        ServerCase {
            opcode: 0x02F4,
            name: "raw weather values",
            body: include_str!("fixtures/spec_057/weather.hex"),
        },
        ServerCase {
            opcode: 0x02F5,
            name: "play-time warning",
            body: include_str!("fixtures/spec_057/play-time-warning.hex"),
        },
        ServerCase {
            opcode: 0x0329,
            name: "dungeon difficulty response direction",
            body: include_str!("fixtures/spec_057/set-dungeon-difficulty-server.hex"),
        },
        ServerCase {
            opcode: 0x0403,
            name: "packed force-display GUID",
            body: include_str!("fixtures/spec_057/force-display-update-packed-guid.hex"),
        },
        ServerCase {
            opcode: 0x0403,
            name: "selected-zero force-display GUID",
            body: include_str!("fixtures/spec_057/force-display-update-selected-zero.hex"),
        },
        ServerCase {
            opcode: 0x0412,
            name: "override light",
            body: include_str!("fixtures/spec_057/override-light.hex"),
        },
        ServerCase {
            opcode: 0x0424,
            name: "active summon-cancel empty action",
            body: include_str!("fixtures/spec_057/summon-cancel-empty.hex"),
        },
        ServerCase {
            opcode: 0x050A,
            name: "camera shake",
            body: include_str!("fixtures/spec_057/camera-shake.hex"),
        },
    ]
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u32) -> bool {
    match opcode {
        0x00F9 => matches!(message, ClientWorldMessage::OpeningCinematic(_)),
        0x00FB => matches!(message, ClientWorldMessage::NextCinematicCamera(_)),
        0x00FC => matches!(message, ClientWorldMessage::CompleteCinematic(_)),
        0x01FD => matches!(message, ClientWorldMessage::ChangePlayerDifficulty(_)),
        0x0329 => matches!(message, ClientWorldMessage::SetDungeonDifficulty(_)),
        _ => false,
    }
}

fn expected_server_body(case: &ServerCase, fixture_body: &[u8]) -> Vec<u8> {
    if case.name == "selected-zero force-display GUID" {
        bytes(include_str!(
            "fixtures/spec_057/force-display-update-zero-canonical.hex"
        ))
    } else {
        fixture_body.to_vec()
    }
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x0043 => matches!(payload, ServerWorldPayload::SmsgGameTimeUpdate(_)),
        0x0045 => matches!(payload, ServerWorldPayload::SmsgGameTimeSet(_)),
        0x0047 => matches!(payload, ServerWorldPayload::SmsgGameSpeedSet(_)),
        0x0049 => matches!(payload, ServerWorldPayload::SmsgServerTime(_)),
        0x00FA => matches!(payload, ServerWorldPayload::SmsgTriggerCinematic(_)),
        0x020E => matches!(
            payload,
            ServerWorldPayload::SmsgChangePlayerDifficultyResult(_)
        ),
        0x0277 => matches!(payload, ServerWorldPayload::SmsgPlayMusic(_)),
        0x02C2 => matches!(payload, ServerWorldPayload::SmsgInitWorldStates(_)),
        0x02C3 => matches!(payload, ServerWorldPayload::SmsgUpdateWorldState(_)),
        0x02D2 => matches!(payload, ServerWorldPayload::SmsgPlaySound(_)),
        0x02F4 => matches!(payload, ServerWorldPayload::SmsgWeather(_)),
        0x02F5 => matches!(payload, ServerWorldPayload::SmsgPlayTimeWarning(_)),
        0x0329 => matches!(payload, ServerWorldPayload::SmsgSetDungeonDifficulty(_)),
        0x0403 => matches!(payload, ServerWorldPayload::SmsgForceDisplayUpdate(_)),
        0x0412 => matches!(payload, ServerWorldPayload::SmsgOverrideLight(_)),
        0x0424 => matches!(payload, ServerWorldPayload::SmsgSummonCancel(_)),
        0x050A => matches!(payload, ServerWorldPayload::SmsgCameraShake(_)),
        _ => false,
    }
}

#[test]
fn admitted_client_presentation_routes_match_owner_fixtures() {
    for case in client_cases() {
        let body = bytes(case.body);
        let decoded = decode_client_body(
            ClientOpcode::new(case.opcode),
            &body,
            &WorldDecodeLimits::new(1_048_576),
        )
        .expect("SPEC-057 client fixture routes through owner codec");
        assert_eq!(decoded.opcode().value(), case.opcode);
        assert!(
            client_variant_matches(&decoded, case.opcode),
            "{}",
            case.name
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed client payload encodes through owner codec"),
            body,
            "client route preserves {} fixture bytes",
            case.name
        );
    }
}

#[test]
fn admitted_server_presentation_routes_match_owner_fixtures() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in server_cases() {
        let body = bytes(case.body);
        let decoded = decode_server_body(ServerOpcode::new(case.opcode), &body, &limits, &context)
            .expect("SPEC-057 server fixture routes through owner codec");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("ordinary presentation opcode became compound payload");
        };
        assert_eq!(decoded.opcode().value(), case.opcode);
        assert!(
            server_variant_matches(payload, case.opcode),
            "{}",
            case.name
        );
        let prepared = decoded
            .prepare_body(ZlibCompressionLevel::None)
            .expect("typed server payload prepares through owner codec");
        assert_eq!(prepared.opcode().value(), case.opcode);
        let expected_body = expected_server_body(&case, &body);
        assert_eq!(prepared.body_len(), expected_body.len());
        assert_eq!(
            prepared.body(),
            expected_body,
            "server route encodes expected bytes for {}",
            case.name
        );
    }
}

#[test]
fn presentation_server_reader_boundaries_stop_before_logout_siblings() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in server_cases() {
        let body = bytes(case.body);
        let mut compound = case.opcode.to_le_bytes().to_vec();
        compound.extend_from_slice(&body);
        compound.extend_from_slice(&[0x4D, 0x00]);
        let decoded = decode_server_body(
            ServerOpcode::new(SmsgMultiplePackets::OPCODE),
            &compound,
            &limits,
            &context,
        )
        .expect("presentation owner parser leaves logout-complete sibling");
        let ServerWorldMessage::MultiplePackets(messages) = &decoded else {
            panic!("0x04CD did not decode as a typed compound body");
        };
        let root = messages.sequence(0).expect("compound has root sequence");
        assert_eq!(root.len(), 2, "{}", case.name);
        assert!(
            server_variant_matches(&root[0], case.opcode),
            "{}",
            case.name
        );
        assert!(matches!(
            root.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
        let expected_body = expected_server_body(&case, &body);
        let mut expected_compound = case.opcode.to_le_bytes().to_vec();
        expected_compound.extend_from_slice(&expected_body);
        expected_compound.extend_from_slice(&[0x4D, 0x00]);
        assert_eq!(
            decoded
                .prepare_body(ZlibCompressionLevel::None)
                .expect("typed compound re-encodes")
                .body(),
            expected_compound
        );
    }
}

#[test]
fn presentation_dispatchers_accept_arbitrary_inputs_without_panicking() {
    proptest!(|(body in proptest::collection::vec(any::<u8>(), 0..=640))| {
        let limits = WorldDecodeLimits::new(1_048_576);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x00F9_u32, 0x00FB, 0x00FC, 0x01FD, 0x0329] {
            let _decoded = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
        for opcode in [
            0x0043_u16, 0x0045, 0x0047, 0x0049, 0x00FA, 0x020E, 0x0277, 0x02C2,
            0x02C3, 0x02D2, 0x02F4, 0x02F5, 0x0329, 0x0403, 0x0412, 0x0424, 0x050A,
        ] {
            let _decoded = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    });
}
