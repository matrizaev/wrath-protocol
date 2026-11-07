//! SPEC-068 dispatch coverage for SPEC-053 LFG and meetingstone bodies.

use proptest::prelude::{any, proptest};
use proptest::prop_assert_eq;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::lfg::KickReasonContext;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const FIXTURES: &str = include_str!("fixtures/spec_053/bodies.hex");

#[derive(Clone, Copy)]
struct ClientCase {
    opcode: u16,
    fixture: &'static str,
}

#[derive(Clone, Copy)]
struct ServerCase {
    opcode: u16,
    fixture: &'static str,
    kick_context: Option<KickReasonContext>,
    check_sibling: bool,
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
    let (_, hex) = FIXTURES
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.split_once('|').map_or(*key, |(canonical, _)| canonical) == id)
        .unwrap_or_else(|| panic!("missing SPEC-053 fixture {id}"));
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_cases() -> [ClientCase; 11] {
    [
        ClientCase {
            opcode: 0x0296,
            fixture: "S053-0296-CS-GET-STATUS-EMPTY",
        },
        ClientCase {
            opcode: 0x035C,
            fixture: "S053-035C-CS-JOIN-MIXED",
        },
        ClientCase {
            opcode: 0x035C,
            fixture: "S053-035C-CS-JOIN-ZERO-SLOTS",
        },
        ClientCase {
            opcode: 0x035D,
            fixture: "S053-035D-CS-LEAVE-EMPTY",
        },
        ClientCase {
            opcode: 0x035E,
            fixture: "S053-035E-CS-SEARCH-JOIN",
        },
        ClientCase {
            opcode: 0x035F,
            fixture: "S053-035F-CS-SEARCH-LEAVE",
        },
        ClientCase {
            opcode: 0x0362,
            fixture: "S053-0362-CS-PROPOSAL-RESULT-RAW",
        },
        ClientCase {
            opcode: 0x0366,
            fixture: "S053-0366-CS-SET-COMMENT",
        },
        ClientCase {
            opcode: 0x036A,
            fixture: "S053-036A-CS-SET-ROLES-UNKNOWN-BITS",
        },
        ClientCase {
            opcode: 0x036C,
            fixture: "S053-036C-CS-BOOT-VOTE-NO",
        },
        ClientCase {
            opcode: 0x036E,
            fixture: "S053-036E-CS-PLAYER-LOCK-REQUEST-EMPTY",
        },
    ]
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u16) -> bool {
    match opcode {
        0x0296 => matches!(message, ClientWorldMessage::LfgGetStatus(_)),
        0x035C => matches!(message, ClientWorldMessage::LfgJoin(_)),
        0x035D => matches!(message, ClientWorldMessage::LfgLeave(_)),
        0x035E => matches!(message, ClientWorldMessage::SearchLfgJoin(_)),
        0x035F => matches!(message, ClientWorldMessage::SearchLfgLeave(_)),
        0x0362 => matches!(message, ClientWorldMessage::LfgProposalResult(_)),
        0x0366 => matches!(message, ClientWorldMessage::SetLfgComment(_)),
        0x036A => matches!(message, ClientWorldMessage::LfgSetRoles(_)),
        0x036C => matches!(message, ClientWorldMessage::LfgSetBootVote(_)),
        0x036E => matches!(message, ClientWorldMessage::LfdPlayerLockInfoRequest(_)),
        _ => false,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one static fixture table maps every admitted SPEC-053 server direction and branch"
)]
fn server_cases() -> [ServerCase; 36] {
    [
        ServerCase {
            opcode: 0x01FF,
            fixture: "S053-01FF-SC-PLAYER-REWARD-ONE-ITEM",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x01FF,
            fixture: "S053-01FF-SC-PLAYER-REWARD-ZERO-ITEMS",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0293,
            fixture: "S053-0293-SC-OFFER-CONTINUE",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x02BB,
            fixture: "S053-02BB-SC-ROLE-CHOSEN-RAW",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0360,
            fixture: "S053-0360-SC-UPDATE-LIST-FULL-EMPTY",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0360,
            fixture: "S053-0360-SC-UPDATE-LIST-FULL-GROUP-PLAYER-ALL-FLAGS",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0360,
            fixture: "S053-0360-SC-UPDATE-LIST-INCREMENTAL-DELETE",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0361,
            fixture: "S053-0361-SC-PROPOSAL-ONE-MEMBER",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0361,
            fixture: "S053-0361-SC-PROPOSAL-ZERO-MEMBERS",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0361,
            fixture: "S053-0361-SC-PROPOSAL-FIVE-MEMBERS",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0363,
            fixture: "S053-0363-SC-ROLE-CHECK-ONE-MEMBER",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0363,
            fixture: "S053-0363-SC-ROLE-CHECK-ZERO-COUNTS",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0364,
            fixture: "S053-0364-SC-JOIN-RESULT-PLAIN",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0364,
            fixture: "S053-0364-SC-JOIN-RESULT-LOCK-TAIL",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0364,
            fixture: "S053-0364-SC-JOIN-RESULT-LOCK-TAIL-ZERO-MEMBERS",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0365,
            fixture: "S053-0365-SC-QUEUE-STATUS-NATIVE-ORDER",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0367,
            fixture: "S053-0367-SC-UPDATE-PLAYER-NOT-JOINED",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0367,
            fixture: "S053-0367-SC-UPDATE-PLAYER-JOINED",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0367,
            fixture: "S053-0367-SC-UPDATE-PLAYER-JOINED-ZERO-STATE",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0368,
            fixture: "S053-0368-SC-UPDATE-PARTY-NOT-JOINED",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0368,
            fixture: "S053-0368-SC-UPDATE-PARTY-JOINED-THREE-ROLES",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0368,
            fixture: "S053-0368-SC-UPDATE-PARTY-JOINED-ZERO-STATE",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0369,
            fixture: "S053-0369-SC-UPDATE-SEARCH-RAW",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x036D,
            fixture: "S053-036D-SC-BOOT-PROPOSAL",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x036F,
            fixture: "S053-036F-SC-PLAYER-INFO-ZERO-COUNTS",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x036F,
            fixture: "S053-036F-SC-PLAYER-INFO-NESTED-REWARD-LOCK",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x036F,
            fixture: "S053-036F-SC-PLAYER-INFO-MULTI-REWARDS-LOCKS",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0372,
            fixture: "S053-0372-SC-PARTY-INFO-NESTED-LOCK",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0372,
            fixture: "S053-0372-SC-PARTY-INFO-MULTI-MEMBER-LOCKS",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0398,
            fixture: "S053-0398-SC-LFG-DISABLED-EMPTY",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x03C5,
            fixture: "S053-03C5-SC-KICK-REASON-EMPTY",
            kick_context: Some(KickReasonContext::InactiveOrSuspended),
            check_sibling: false,
        },
        ServerCase {
            opcode: 0x03C5,
            fixture: "S053-03C5-SC-KICK-REASON-BYTE",
            kick_context: Some(KickReasonContext::InactiveOrSuspended),
            check_sibling: false,
        },
        ServerCase {
            opcode: 0x03C5,
            fixture: "S053-03C5-SC-KICK-REASON-SEED",
            kick_context: Some(KickReasonContext::Active),
            check_sibling: false,
        },
        ServerCase {
            opcode: 0x0515,
            fixture: "S053-0515-SC-OPEN-FROM-GOSSIP-SLOT-0x01020304-READ",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0515,
            fixture: "S053-0515-SC-OPEN-FROM-GOSSIP-SLOT-ZERO-READ",
            kick_context: None,
            check_sibling: true,
        },
        ServerCase {
            opcode: 0x0515,
            fixture: "S053-0515-SC-OPEN-FROM-GOSSIP-SLOT-U32-MAX-READ",
            kick_context: None,
            check_sibling: true,
        },
    ]
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x01FF => matches!(payload, ServerWorldPayload::SmsgLfgPlayerReward(_)),
        0x0293 => matches!(payload, ServerWorldPayload::SmsgLfgOfferContinue(_)),
        0x02BB => matches!(payload, ServerWorldPayload::SmsgLfgRoleChosen(_)),
        0x0360 => matches!(payload, ServerWorldPayload::SmsgUpdateLfgList(_)),
        0x0361 => matches!(payload, ServerWorldPayload::SmsgLfgProposalUpdate(_)),
        0x0363 => matches!(payload, ServerWorldPayload::SmsgLfgRoleCheckUpdate(_)),
        0x0364 => matches!(payload, ServerWorldPayload::SmsgLfgJoinResult(_)),
        0x0365 => matches!(payload, ServerWorldPayload::SmsgLfgQueueStatus(_)),
        0x0367 => matches!(payload, ServerWorldPayload::SmsgLfgUpdatePlayer(_)),
        0x0368 => matches!(payload, ServerWorldPayload::SmsgLfgUpdateParty(_)),
        0x0369 => matches!(payload, ServerWorldPayload::SmsgLfgUpdateSearch(_)),
        0x036D => matches!(payload, ServerWorldPayload::SmsgLfgBootProposalUpdate(_)),
        0x036F => matches!(payload, ServerWorldPayload::SmsgLfgPlayerInfo(_)),
        0x0372 => matches!(payload, ServerWorldPayload::SmsgLfgPartyInfo(_)),
        0x0398 => matches!(payload, ServerWorldPayload::SmsgLfgDisabled(_)),
        0x03C5 => matches!(payload, ServerWorldPayload::SmsgKickReason(_)),
        0x0515 => matches!(payload, ServerWorldPayload::SmsgOpenLfgDungeonFinder(_)),
        _ => false,
    }
}

fn context_for(case: ServerCase) -> ServerDecodeContext<'static> {
    match case.kick_context {
        Some(KickReasonContext::InactiveOrSuspended) => ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[KickReasonContext::InactiveOrSuspended],
        },
        Some(KickReasonContext::Active) => ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[KickReasonContext::Active],
        },
        None => ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        },
    }
}

#[test]
fn admitted_lfg_client_routes_match_independent_owner_fixtures() {
    let limits = WorldDecodeLimits::new(1_048_576);
    for case in client_cases() {
        let body = fixture(case.fixture);
        let decoded = decode_client_body(ClientOpcode::new(u32::from(case.opcode)), &body, &limits)
            .expect("SPEC-053 client fixture routes through owner codec");
        assert_eq!(decoded.opcode().value(), u32::from(case.opcode));
        assert!(client_variant_matches(&decoded, case.opcode));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed client payload re-encodes"),
            body,
            "client route preserves {} bytes",
            case.fixture
        );
    }
}

#[test]
fn admitted_lfg_server_routes_and_compound_siblings_match_owner_boundaries() {
    let limits = WorldDecodeLimits::new(1_048_576);
    for case in server_cases() {
        let body = fixture(case.fixture);
        let context = context_for(case);
        let decoded = decode_server_body(ServerOpcode::new(case.opcode), &body, &limits, &context)
            .expect("SPEC-053 server fixture routes through owner codec");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("ordinary LFG opcode became compound payload");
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
            "server route preserves {}",
            case.fixture
        );

        if case.check_sibling {
            let mut compound = case.opcode.to_le_bytes().to_vec();
            compound.extend_from_slice(&body);
            compound.extend_from_slice(&0x004Du16.to_le_bytes());
            let decoded_compound =
                decode_server_body(ServerOpcode::new(0x04CD), &compound, &limits, &context)
                    .expect("LFG owner parser leaves following compound sibling");
            let ServerWorldMessage::MultiplePackets(packets) = decoded_compound else {
                panic!("0x04CD did not decode as compound payload");
            };
            let children = packets.sequence(0).expect("root sequence is present");
            assert_eq!(
                children.len(),
                2,
                "compound child count for {}",
                case.fixture
            );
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
}

proptest! {
    #[test]
    fn arbitrary_lfg_dispatch_bodies_never_panic(
        opcode in proptest::sample::select(vec![0x0296_u16, 0x035C, 0x035D, 0x035E, 0x035F, 0x0362, 0x0366, 0x036A, 0x036C, 0x036E]),
        body in proptest::collection::vec(any::<u8>(), 0..256)
    ) {
        let limits = WorldDecodeLimits::new(1_048_576);
        let result = decode_client_body(ClientOpcode::new(u32::from(opcode)), &body, &limits);
        if let Ok(message) = result {
            prop_assert_eq!(message.opcode().value(), u32::from(opcode));
            prop_assert_eq!(
                message.encode_body(ZlibCompressionLevel::None)
                    .expect("successful typed decode remains encodable"),
                body
            );
        }
    }
}
