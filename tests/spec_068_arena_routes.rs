//! SPEC-068 public dispatch coverage for SPEC-052 arena and commentator payloads.

use proptest::prelude::{any, proptest};
use proptest::prop_assert_eq;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const FIXTURES: &str = include_str!("fixtures/spec_052/bodies.hex");

#[derive(Clone, Copy)]
struct Case {
    opcode: u16,
    fixture: &'static str,
}

#[expect(
    clippy::panic,
    reason = "a missing checked-in fixture alias is a test-definition failure"
)]
#[expect(
    clippy::expect_used,
    reason = "checked-in fixture hex is valid UTF-8 and contains complete byte pairs"
)]
fn fixture(alias: &str) -> Vec<u8> {
    let (_, hex) = FIXTURES
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.split_once('|').is_some_and(|(_, name)| name == alias))
        .unwrap_or_else(|| panic!("missing SPEC-052 fixture alias {alias}"));
    let (octets, remainder) = hex.trim().as_bytes().as_chunks::<2>();
    assert!(remainder.is_empty(), "fixture hex contains complete octets");
    octets
        .iter()
        .map(|octet| {
            let text = std::str::from_utf8(octet).expect("fixture hex is valid UTF-8");
            u8::from_str_radix(text, 16).expect("fixture contains hex bytes")
        })
        .collect()
}

fn client_cases() -> [Case; 17] {
    [
        Case {
            opcode: 0x034B,
            fixture: "team-query",
        },
        Case {
            opcode: 0x034D,
            fixture: "team-roster-request",
        },
        Case {
            opcode: 0x034F,
            fixture: "team-invite-request",
        },
        Case {
            opcode: 0x0351,
            fixture: "team-accept",
        },
        Case {
            opcode: 0x0352,
            fixture: "team-decline",
        },
        Case {
            opcode: 0x0353,
            fixture: "team-leave",
        },
        Case {
            opcode: 0x0354,
            fixture: "team-remove",
        },
        Case {
            opcode: 0x0355,
            fixture: "team-disband",
        },
        Case {
            opcode: 0x0356,
            fixture: "team-leader",
        },
        Case {
            opcode: 0x0377,
            fixture: "inspect-request",
        },
        Case {
            opcode: 0x03B5,
            fixture: "commentator-enable",
        },
        Case {
            opcode: 0x03B7,
            fixture: "commentator-map-request",
        },
        Case {
            opcode: 0x03B9,
            fixture: "commentator-player-request",
        },
        Case {
            opcode: 0x03BC,
            fixture: "commentator-enter",
        },
        Case {
            opcode: 0x03BD,
            fixture: "commentator-exit",
        },
        Case {
            opcode: 0x03BE,
            fixture: "commentator-instance-command-1",
        },
        Case {
            opcode: 0x051B,
            fixture: "commentator-skirmish-command-2",
        },
    ]
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u16) -> bool {
    match opcode {
        0x034B => matches!(message, ClientWorldMessage::ArenaTeamQuery(_)),
        0x034D => matches!(message, ClientWorldMessage::ArenaTeamRoster(_)),
        0x034F => matches!(message, ClientWorldMessage::ArenaTeamInvite(_)),
        0x0351 => matches!(message, ClientWorldMessage::ArenaTeamAccept(_)),
        0x0352 => matches!(message, ClientWorldMessage::ArenaTeamDecline(_)),
        0x0353 => matches!(message, ClientWorldMessage::ArenaTeamLeave(_)),
        0x0354 => matches!(message, ClientWorldMessage::ArenaTeamRemove(_)),
        0x0355 => matches!(message, ClientWorldMessage::ArenaTeamDisband(_)),
        0x0356 => matches!(message, ClientWorldMessage::ArenaTeamLeader(_)),
        0x0377 => matches!(message, ClientWorldMessage::InspectArenaTeamsClient(_)),
        0x03B5 => matches!(message, ClientWorldMessage::CommentatorEnable(_)),
        0x03B7 => matches!(message, ClientWorldMessage::CommentatorGetMapInfo(_)),
        0x03B9 => matches!(message, ClientWorldMessage::CommentatorGetPlayerInfo(_)),
        0x03BC => matches!(message, ClientWorldMessage::CommentatorEnterInstance(_)),
        0x03BD => matches!(message, ClientWorldMessage::CommentatorExitInstance(_)),
        0x03BE => matches!(message, ClientWorldMessage::CommentatorInstanceCommand(_)),
        0x051B => matches!(
            message,
            ClientWorldMessage::CommentatorSkirmishQueueCommand(_)
        ),
        _ => false,
    }
}

fn server_cases() -> [Case; 15] {
    [
        Case {
            opcode: 0x0349,
            fixture: "team-command-result",
        },
        Case {
            opcode: 0x034C,
            fixture: "team-query-response",
        },
        Case {
            opcode: 0x034E,
            fixture: "team-roster-two-members",
        },
        Case {
            opcode: 0x0350,
            fixture: "team-invite-notice",
        },
        Case {
            opcode: 0x0357,
            fixture: "team-event-3",
        },
        Case {
            opcode: 0x035B,
            fixture: "team-stats",
        },
        Case {
            opcode: 0x0376,
            fixture: "arena-error-zero",
        },
        Case {
            opcode: 0x0377,
            fixture: "inspect-response",
        },
        Case {
            opcode: 0x03B6,
            fixture: "commentator-state",
        },
        Case {
            opcode: 0x03B8,
            fixture: "commentator-map-info-two-maps-two-instances",
        },
        Case {
            opcode: 0x03BB,
            fixture: "commentator-player-info-two",
        },
        Case {
            opcode: 0x04C7,
            fixture: "arena-unit-destroyed",
        },
        Case {
            opcode: 0x04C8,
            fixture: "arena-team-change-failed-queued",
        },
        Case {
            opcode: 0x051C,
            fixture: "commentator-queue-result1",
        },
        Case {
            opcode: 0x051D,
            fixture: "commentator-queue-result2",
        },
    ]
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x0349 => matches!(payload, ServerWorldPayload::SmsgArenaTeamCommandResult(_)),
        0x034C => matches!(payload, ServerWorldPayload::SmsgArenaTeamQueryResponse(_)),
        0x034E => matches!(payload, ServerWorldPayload::SmsgArenaTeamRoster(_)),
        0x0350 => matches!(payload, ServerWorldPayload::SmsgArenaTeamInvite(_)),
        0x0357 => matches!(payload, ServerWorldPayload::SmsgArenaTeamEvent(_)),
        0x035B => matches!(payload, ServerWorldPayload::SmsgArenaTeamStats(_)),
        0x0376 => matches!(payload, ServerWorldPayload::SmsgArenaError(_)),
        0x0377 => matches!(payload, ServerWorldPayload::SmsgInspectArenaTeamsServer(_)),
        0x03B6 => matches!(payload, ServerWorldPayload::SmsgCommentatorStateChanged(_)),
        0x03B8 => matches!(payload, ServerWorldPayload::SmsgCommentatorMapInfo(_)),
        0x03BB => matches!(payload, ServerWorldPayload::SmsgCommentatorPlayerInfo(_)),
        0x04C7 => matches!(payload, ServerWorldPayload::SmsgArenaUnitDestroyed(_)),
        0x04C8 => matches!(
            payload,
            ServerWorldPayload::SmsgArenaTeamChangeFailedQueued(_)
        ),
        0x051C => matches!(
            payload,
            ServerWorldPayload::SmsgCommentatorSkirmishQueueResult1(_)
        ),
        0x051D => matches!(
            payload,
            ServerWorldPayload::SmsgCommentatorSkirmishQueueResult2(_)
        ),
        _ => false,
    }
}

const EMPTY_CONTEXT: ServerDecodeContext<'static> = ServerDecodeContext {
    expected_addon_counts: &[],
    kick_reason_contexts: &[],
};

#[test]
fn admitted_arena_client_routes_match_independent_owner_fixtures() {
    let limits = WorldDecodeLimits::new(1_048_576);
    for case in client_cases() {
        let body = fixture(case.fixture);
        let decoded = decode_client_body(ClientOpcode::new(u32::from(case.opcode)), &body, &limits)
            .expect("SPEC-052 client fixture routes through typed dispatch");
        assert_eq!(decoded.opcode().value(), u32::from(case.opcode));
        assert!(client_variant_matches(&decoded, case.opcode));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("routed client payload re-encodes through owner codec"),
            body
        );
    }
}

#[test]
fn admitted_arena_server_routes_and_compound_siblings_match_owner_boundaries() {
    let limits = WorldDecodeLimits::new(1_048_576);
    for case in server_cases() {
        let body = fixture(case.fixture);
        let decoded = decode_server_body(
            ServerOpcode::new(case.opcode),
            &body,
            &limits,
            &EMPTY_CONTEXT,
        )
        .expect("SPEC-052 server fixture routes through typed dispatch");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("ordinary arena opcode became compound message");
        };
        assert_eq!(decoded.opcode().value(), case.opcode);
        assert!(server_variant_matches(payload, case.opcode));
        let prepared = decoded
            .prepare_body(ZlibCompressionLevel::None)
            .expect("routed server payload prepares through owner codec");
        assert_eq!(prepared.opcode().value(), case.opcode);
        assert_eq!(prepared.body_len(), body.len());
        assert_eq!(prepared.body(), body);

        let mut compound = vec![
            u8::try_from(case.opcode & 0x00FF).expect("low opcode byte fits"),
            u8::try_from(case.opcode >> 8).expect("high opcode byte fits"),
        ];
        compound.extend_from_slice(&body);
        compound.extend_from_slice(&[0x4D, 0x00]);
        let decoded_compound = decode_server_body(
            ServerOpcode::new(0x04CD),
            &compound,
            &limits,
            &EMPTY_CONTEXT,
        )
        .expect("counted or fixed arena child leaves logout sibling");
        let ServerWorldMessage::MultiplePackets(packets) = decoded_compound else {
            panic!("0x04CD did not decode as compound payload");
        };
        let children = packets.sequence(0).expect("root compound sequence exists");
        assert_eq!(children.len(), 2);
        assert_eq!(
            children.first().map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(case.opcode))
        );
        assert_eq!(
            children.get(1).map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(0x004D))
        );
    }
}

proptest! {
    #[test]
    fn arbitrary_arena_dispatch_bodies_remain_bounded(
        body in proptest::collection::vec(any::<u8>(), 0..256)
    ) {
        let limits = WorldDecodeLimits::new(1_048_576);
        for case in client_cases() {
            if let Ok(message) = decode_client_body(
                ClientOpcode::new(u32::from(case.opcode)),
                &body,
                &limits,
            ) {
                let encoded = message
                    .clone()
                    .encode_body(ZlibCompressionLevel::None)
                    .expect("successful client dispatch remains encodable");
                let decoded = decode_client_body(
                    ClientOpcode::new(u32::from(case.opcode)),
                    &encoded,
                    &limits,
                )
                    .expect("encoded client dispatch decodes again");
                prop_assert_eq!(decoded, message);
            }
        }

        for case in server_cases() {
            if let Ok(message) = decode_server_body(
                ServerOpcode::new(case.opcode),
                &body,
                &limits,
                &EMPTY_CONTEXT,
            ) {
                let encoded = message
                    .clone()
                    .prepare_body(ZlibCompressionLevel::None)
                    .expect("successful server dispatch remains preparable");
                let decoded = decode_server_body(
                    ServerOpcode::new(case.opcode),
                    encoded.body(),
                    &limits,
                    &EMPTY_CONTEXT,
                )
                .expect("prepared server dispatch decodes again");
                prop_assert_eq!(decoded, message);
            }
        }
    }
}
