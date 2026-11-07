//! SPEC-068 client-to-server route coverage for admitted SPEC-040 codecs.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::framing::{ClientWorldMessage, WorldDecodeLimits, decode_client_body};
use wrath_protocol::world::messages::quest::{
    CmsgPushQuestToParty, CmsgQueryQuestsCompleted, CmsgQuestConfirmAccept, CmsgQuestPoiQuery,
    CmsgQuestPushResult, CmsgQuestQuery, CmsgQuestgiverAcceptQuest, CmsgQuestgiverChooseReward,
    CmsgQuestgiverCompleteQuest, CmsgQuestgiverHello, CmsgQuestgiverQueryQuest,
    CmsgQuestgiverRequestReward, CmsgQuestgiverStatusMultipleQuery, CmsgQuestgiverStatusQuery,
};
use wrath_protocol::world::opcode::ClientOpcode;

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn quest_variant_matches(opcode: ClientOpcode, message: &ClientWorldMessage) -> bool {
    match opcode.value() {
        CmsgQuestQuery::OPCODE => matches!(message, ClientWorldMessage::QuestQuery(_)),
        CmsgQuestgiverStatusQuery::OPCODE => {
            matches!(message, ClientWorldMessage::QuestgiverStatusQuery(_))
        }
        CmsgQuestgiverHello::OPCODE => {
            matches!(message, ClientWorldMessage::QuestgiverHello(_))
        }
        CmsgQuestgiverQueryQuest::OPCODE => {
            matches!(message, ClientWorldMessage::QuestgiverQueryQuest(_))
        }
        CmsgQuestgiverAcceptQuest::OPCODE => {
            matches!(message, ClientWorldMessage::QuestgiverAcceptQuest(_))
        }
        CmsgQuestgiverCompleteQuest::OPCODE => {
            matches!(message, ClientWorldMessage::QuestgiverCompleteQuest(_))
        }
        CmsgQuestgiverRequestReward::OPCODE => {
            matches!(message, ClientWorldMessage::QuestgiverRequestReward(_))
        }
        CmsgQuestgiverChooseReward::OPCODE => {
            matches!(message, ClientWorldMessage::QuestgiverChooseReward(_))
        }
        CmsgQuestConfirmAccept::OPCODE => {
            matches!(message, ClientWorldMessage::QuestConfirmAccept(_))
        }
        CmsgPushQuestToParty::OPCODE => {
            matches!(message, ClientWorldMessage::PushQuestToParty(_))
        }
        CmsgQuestPoiQuery::OPCODE => matches!(message, ClientWorldMessage::QuestPoiQuery(_)),
        CmsgQuestPushResult::OPCODE => {
            matches!(message, ClientWorldMessage::QuestPushResultClient(_))
        }
        CmsgQuestgiverStatusMultipleQuery::OPCODE => {
            matches!(
                message,
                ClientWorldMessage::QuestgiverStatusMultipleQuery(_)
            )
        }
        CmsgQueryQuestsCompleted::OPCODE => {
            matches!(message, ClientWorldMessage::QueryQuestsCompleted(_))
        }
        _ => false,
    }
}

#[test]
fn admitted_client_quest_requests_route_through_owner_codecs() {
    let cases = [
        (
            CmsgQuestQuery::OPCODE,
            include_str!("fixtures/spec_040/quest-query-request.hex"),
        ),
        (
            CmsgQuestgiverStatusQuery::OPCODE,
            include_str!("fixtures/spec_040/questgiver-status-query.hex"),
        ),
        (
            CmsgQuestgiverHello::OPCODE,
            include_str!("fixtures/spec_040/questgiver-hello.hex"),
        ),
        (
            CmsgQuestgiverQueryQuest::OPCODE,
            include_str!("fixtures/spec_040/questgiver-query-quest-raw-byte.hex"),
        ),
        (
            CmsgQuestgiverAcceptQuest::OPCODE,
            include_str!("fixtures/spec_040/questgiver-accept-raw-word.hex"),
        ),
        (
            CmsgQuestgiverCompleteQuest::OPCODE,
            include_str!("fixtures/spec_040/questgiver-complete-request.hex"),
        ),
        (
            CmsgQuestgiverRequestReward::OPCODE,
            include_str!("fixtures/spec_040/questgiver-request-reward.hex"),
        ),
        (
            CmsgQuestgiverChooseReward::OPCODE,
            include_str!("fixtures/spec_040/questgiver-choose-reward-raw-index.hex"),
        ),
        (
            CmsgQuestConfirmAccept::OPCODE,
            include_str!("fixtures/spec_040/quest-confirm-accept-request.hex"),
        ),
        (
            CmsgPushQuestToParty::OPCODE,
            include_str!("fixtures/spec_040/quest-push-to-party-request.hex"),
        ),
        (
            CmsgQuestPoiQuery::OPCODE,
            include_str!("fixtures/spec_040/quest-poi-query-duplicates.hex"),
        ),
        (
            CmsgQuestPushResult::OPCODE,
            include_str!("fixtures/spec_040/quest-push-result-client-to-server.hex"),
        ),
        (
            CmsgQuestgiverStatusMultipleQuery::OPCODE,
            include_str!("fixtures/spec_040/questgiver-status-multiple-query-empty.hex"),
        ),
        (
            CmsgQueryQuestsCompleted::OPCODE,
            include_str!("fixtures/spec_040/query-quests-completed-empty.hex"),
        ),
    ];
    for (raw_opcode, text) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(text);
        let decoded = decode_client_body(opcode, &body, &WorldDecodeLimits::new(4096))
            .expect("admitted client quest body decodes");
        assert_eq!(decoded.opcode(), opcode);
        assert!(
            quest_variant_matches(opcode, &decoded),
            "dispatch variant matches quest opcode {opcode:?}"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed client quest body encodes"),
            body
        );
    }
}
