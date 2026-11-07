//! SPEC-068 dispatch coverage for SPEC-054 achievement bodies.

use proptest::prelude::{any, proptest};
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::types::Guid;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::achievement::CmsgQueryInspectAchievements;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[derive(Clone, Copy)]
struct ServerCase {
    opcode: u16,
    fixture: &'static str,
}

#[expect(
    clippy::panic,
    reason = "missing checked-in fixture is a test-definition failure"
)]
#[expect(
    clippy::expect_used,
    reason = "fixture hex is checked in as valid UTF-8 byte pairs"
)]
fn fixture(id: &str) -> Vec<u8> {
    let file = match id {
        "S054-0468-SC-EARNED-RAW" => {
            include_str!("fixtures/spec_054/S054-0468-SC-EARNED-RAW.hex")
        }
        "S054-046A-SC-CRITERIA-RAW" => {
            include_str!("fixtures/spec_054/S054-046A-SC-CRITERIA-RAW.hex")
        }
        "S054-046B-CS-QUERY-INSPECT" => {
            include_str!("fixtures/spec_054/S054-046B-CS-QUERY-INSPECT.hex")
        }
        "S054-046C-SC-INSPECT-ONE-RAW" => {
            include_str!("fixtures/spec_054/S054-046C-SC-INSPECT-ONE-RAW.hex")
        }
        "S054-047D-SC-ALL-EMPTY" => {
            include_str!("fixtures/spec_054/S054-047D-SC-ALL-EMPTY.hex")
        }
        "S054-047D-SC-ALL-ONE-ZERO-COUNTER" => {
            include_str!("fixtures/spec_054/S054-047D-SC-ALL-ONE-ZERO-COUNTER.hex")
        }
        "S054-047D-SC-ALL-MULTIPLE-RAW" => {
            include_str!("fixtures/spec_054/S054-047D-SC-ALL-MULTIPLE-RAW.hex")
        }
        "S054-0498-SC-SERVER-FIRST-LINK-ZERO" => {
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-LINK-ZERO.hex")
        }
        "S054-0498-SC-SERVER-FIRST-LINK-ONE" => {
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-LINK-ONE.hex")
        }
        "S054-0498-SC-SERVER-FIRST-U32-LINK" => {
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-U32-LINK.hex")
        }
        "S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME" => {
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME.hex")
        }
        "S054-049E-SC-CRITERIA-DELETED-RAW" => {
            include_str!("fixtures/spec_054/S054-049E-SC-CRITERIA-DELETED-RAW.hex")
        }
        "S054-049F-SC-ACHIEVEMENT-DELETED-RAW" => {
            include_str!("fixtures/spec_054/S054-049F-SC-ACHIEVEMENT-DELETED-RAW.hex")
        }
        _ => panic!("fixture {id} does not identify an accepted SPEC-054 body"),
    };
    file.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn server_cases() -> [ServerCase; 12] {
    [
        ServerCase {
            opcode: 0x0468,
            fixture: "S054-0468-SC-EARNED-RAW",
        },
        ServerCase {
            opcode: 0x046A,
            fixture: "S054-046A-SC-CRITERIA-RAW",
        },
        ServerCase {
            opcode: 0x046C,
            fixture: "S054-046C-SC-INSPECT-ONE-RAW",
        },
        ServerCase {
            opcode: 0x047D,
            fixture: "S054-047D-SC-ALL-EMPTY",
        },
        ServerCase {
            opcode: 0x047D,
            fixture: "S054-047D-SC-ALL-ONE-ZERO-COUNTER",
        },
        ServerCase {
            opcode: 0x047D,
            fixture: "S054-047D-SC-ALL-MULTIPLE-RAW",
        },
        ServerCase {
            opcode: 0x0498,
            fixture: "S054-0498-SC-SERVER-FIRST-LINK-ZERO",
        },
        ServerCase {
            opcode: 0x0498,
            fixture: "S054-0498-SC-SERVER-FIRST-LINK-ONE",
        },
        ServerCase {
            opcode: 0x0498,
            fixture: "S054-0498-SC-SERVER-FIRST-U32-LINK",
        },
        ServerCase {
            opcode: 0x0498,
            fixture: "S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME",
        },
        ServerCase {
            opcode: 0x049E,
            fixture: "S054-049E-SC-CRITERIA-DELETED-RAW",
        },
        ServerCase {
            opcode: 0x049F,
            fixture: "S054-049F-SC-ACHIEVEMENT-DELETED-RAW",
        },
    ]
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x0468 => matches!(payload, ServerWorldPayload::SmsgAchievementEarned(_)),
        0x046A => matches!(payload, ServerWorldPayload::SmsgCriteriaUpdate(_)),
        0x046C => matches!(
            payload,
            ServerWorldPayload::SmsgRespondInspectAchievements(_)
        ),
        0x047D => matches!(payload, ServerWorldPayload::SmsgAllAchievementData(_)),
        0x0498 => matches!(payload, ServerWorldPayload::SmsgServerFirstAchievement(_)),
        0x049E => matches!(payload, ServerWorldPayload::SmsgCriteriaDeleted(_)),
        0x049F => matches!(payload, ServerWorldPayload::SmsgAchievementDeleted(_)),
        _ => false,
    }
}

#[test]
fn admitted_achievement_client_route_uses_owner_codec_and_fixture() {
    let body = fixture("S054-046B-CS-QUERY-INSPECT");
    let limits = WorldDecodeLimits::new(1_048_576);
    let decoded = decode_client_body(ClientOpcode::new(0x046B), &body, &limits)
        .expect("SPEC-054 client fixture routes through owner codec");
    assert_eq!(decoded.opcode().value(), 0x046B);
    assert!(matches!(
        decoded,
        ClientWorldMessage::QueryInspectAchievements(_)
    ));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed client payload re-encodes"),
        body
    );

    let constructed = ClientWorldMessage::QueryInspectAchievements(CmsgQueryInspectAchievements {
        player: Guid::new(0x0102),
    });
    assert_eq!(
        constructed
            .encode_body(ZlibCompressionLevel::None)
            .expect("independently constructed client route encodes"),
        body
    );
    for end in 0..body.len() {
        let prefix = body.get(..end).expect("prefix is within fixture");
        assert!(decode_client_body(ClientOpcode::new(0x046B), prefix, &limits).is_err());
    }
    let mut trailing = body;
    trailing.push(0xEE);
    assert!(decode_client_body(ClientOpcode::new(0x046B), &trailing, &limits).is_err());
}

#[test]
fn admitted_achievement_server_routes_match_owner_fixtures() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in server_cases() {
        let body = fixture(case.fixture);
        let decoded = decode_server_body(ServerOpcode::new(case.opcode), &body, &limits, &context)
            .expect("SPEC-054 server fixture routes through owner codec");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("ordinary achievement opcode became compound payload");
        };
        assert_eq!(decoded.opcode().value(), case.opcode);
        assert!(server_variant_matches(payload, case.opcode));
        let prepared = decoded
            .prepare_body(ZlibCompressionLevel::None)
            .expect("typed server payload prepares through owner codec");
        assert_eq!(prepared.opcode().value(), case.opcode);
        assert_eq!(prepared.body_len(), body.len());
        assert_eq!(
            prepared.body(),
            body,
            "server route preserves {} bytes",
            case.fixture
        );

        for end in 0..body.len() {
            let prefix = body.get(..end).expect("prefix is within fixture");
            assert!(
                decode_server_body(ServerOpcode::new(case.opcode), prefix, &limits, &context)
                    .is_err(),
                "truncated {} prefix of {end} bytes decoded",
                case.fixture
            );
        }
        let mut trailing = body.clone();
        trailing.push(0xEE);
        assert!(
            decode_server_body(ServerOpcode::new(case.opcode), &trailing, &limits, &context)
                .is_err(),
            "{} accepted trailing data",
            case.fixture
        );
    }
}

#[test]
fn achievement_routes_stop_at_owner_boundaries_inside_compound_streams() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in server_cases() {
        let body = fixture(case.fixture);
        let mut compound = case.opcode.to_le_bytes().to_vec();
        compound.extend_from_slice(&body);
        compound.extend_from_slice(&[0x4D, 0x00]);
        let decoded = decode_server_body(ServerOpcode::new(0x04CD), &compound, &limits, &context)
            .expect("owner parser stops before following logout-complete sibling");
        let ServerWorldMessage::MultiplePackets(messages) = &decoded else {
            panic!("0x04CD did not decode as typed compound sequence");
        };
        let root = messages.sequence(0).expect("compound has root sequence");
        assert_eq!(root.len(), 2);
        let Some(ServerWorldPayload::SmsgLogoutComplete(_)) = root.get(1) else {
            panic!("achievement parser consumed following logout-complete opcode");
        };
        let prepared = decoded
            .prepare_body(ZlibCompressionLevel::None)
            .expect("typed compound prepares");
        assert_eq!(prepared.body(), compound);
    }
}

#[test]
fn achievement_dispatchers_accept_arbitrary_inputs_without_panicking() {
    proptest!(|(body in proptest::collection::vec(any::<u8>(), 0..=128))| {
        let limits = WorldDecodeLimits::new(1_048_576);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        let _decoded = decode_client_body(ClientOpcode::new(0x046B), &body, &limits);
        for opcode in [0x0468_u16, 0x046A, 0x046C, 0x047D, 0x0498, 0x049E, 0x049F] {
            let _decoded = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    });
}
