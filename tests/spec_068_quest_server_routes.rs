//! SPEC-068 dispatch coverage for fixed-layout SPEC-040 and SPEC-051 replies.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets,
};
use wrath_protocol::world::framing::{ServerWorldMessage, WorldDecodeLimits, decode_server_body};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::quest::{
    SmsgQueryQuestsCompletedResponse, SmsgQuestConfirmAccept, SmsgQuestForceRemove,
    SmsgQuestLogFull, SmsgQuestPoiQueryResponse, SmsgQuestPushResult, SmsgQuestQueryResponse,
    SmsgQuestUpdateAddKill, SmsgQuestUpdateAddPvpKill, SmsgQuestUpdateComplete,
    SmsgQuestUpdateFailed, SmsgQuestUpdateFailedTimer, SmsgQuestgiverOfferReward,
    SmsgQuestgiverQuestComplete, SmsgQuestgiverQuestDetails, SmsgQuestgiverQuestFailed,
    SmsgQuestgiverQuestInvalid, SmsgQuestgiverQuestList, SmsgQuestgiverRequestItems,
    SmsgQuestgiverStatus, SmsgQuestgiverStatusMultiple,
};
use wrath_protocol::world::opcode::ServerOpcode;

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

fn quest_variant_matches(opcode: ServerOpcode, message: &ServerWorldMessage) -> bool {
    let ServerWorldMessage::Payload(payload) = message else {
        return false;
    };
    match opcode.value() {
        SmsgQuestgiverStatus::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestgiverStatus(_))
        }
        SmsgQuestgiverQuestInvalid::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestgiverQuestInvalid(_))
        }
        SmsgQuestgiverQuestComplete::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestgiverQuestComplete(_))
        }
        SmsgQuestgiverQuestFailed::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestgiverQuestFailed(_))
        }
        SmsgQuestLogFull::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestLogFull(_))
        }
        SmsgQuestUpdateFailed::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestUpdateFailed(_))
        }
        SmsgQuestUpdateFailedTimer::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestUpdateFailedTimer(_))
        }
        SmsgQuestUpdateComplete::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestUpdateComplete(_))
        }
        SmsgQuestUpdateAddKill::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestUpdateAddKill(_))
        }
        SmsgQuestUpdateAddPvpKill::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestUpdateAddPvpKill(_))
        }
        SmsgQuestPushResult::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestPushResult(_))
        }
        SmsgQuestForceRemove::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestForceRemove(_))
        }
        SmsgQuestgiverStatusMultiple::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestgiverStatusMultiple(_))
        }
        SmsgQuestConfirmAccept::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestConfirmAccept(_))
        }
        SmsgQueryQuestsCompletedResponse::OPCODE => {
            matches!(
                payload,
                ServerWorldPayload::SmsgQueryQuestsCompletedResponse(_)
            )
        }
        SmsgQuestPoiQueryResponse::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestPoiQueryResponse(_))
        }
        SmsgQuestQueryResponse::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestQueryResponse(_))
        }
        SmsgQuestgiverQuestList::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestgiverQuestList(_))
        }
        SmsgQuestgiverQuestDetails::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestgiverQuestDetails(_))
        }
        SmsgQuestgiverRequestItems::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestgiverRequestItems(_))
        }
        SmsgQuestgiverOfferReward::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgQuestgiverOfferReward(_))
        }
        _ => false,
    }
}

fn with_logout_sibling(opcode: ServerOpcode, body: &[u8]) -> Vec<u8> {
    let mut compound = Vec::new();
    compound.extend_from_slice(&opcode.value().to_le_bytes());
    compound.extend_from_slice(body);
    compound.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
    compound
}

#[test]
fn pvp_quest_progress_routes_and_leaves_compound_sibling() {
    let opcode = ServerOpcode::new(SmsgQuestUpdateAddPvpKill::OPCODE);
    let body = fixture(include_str!(
        "fixtures/spec_051/smsg-quest-pvp-kill-three-u32.hex"
    ));
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    let decoded = decode_server_body(opcode, &body, &limits, &decode_context)
        .expect("three-word PvP quest progress body routes");
    assert_eq!(decoded.opcode(), opcode);
    assert!(quest_variant_matches(opcode, &decoded));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("PvP quest progress body encodes"),
        body
    );

    let compound = with_logout_sibling(opcode, &body);
    let decoded =
        SmsgMultiplePackets::decode_body_with_context(&compound, &limits, &decode_context)
            .expect("three-word PvP quest body ends before logout sibling");
    let children = decoded.sequence(0).expect("root child sequence exists");
    assert_eq!(children.len(), 2);
    assert_eq!(
        children.first().expect("PvP quest child exists"),
        &ServerWorldPayload::SmsgQuestUpdateAddPvpKill(SmsgQuestUpdateAddPvpKill {
            quest_id: 0x0102_0304,
            kill_count: 0xA1B2_C3D4,
            required_count: 0x5566_7788,
        })
    );
    assert_eq!(
        children.get(1).expect("logout sibling exists"),
        &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
    );
}

#[test]
fn admitted_fixed_server_quest_replies_route_through_owner_codecs() {
    let cases = [
        (
            SmsgQuestgiverStatus::OPCODE,
            include_str!("fixtures/spec_040/questgiver-status-raw-byte.hex"),
        ),
        (
            SmsgQuestgiverQuestInvalid::OPCODE,
            include_str!("fixtures/spec_040/questgiver-invalid-raw.hex"),
        ),
        (
            SmsgQuestgiverQuestComplete::OPCODE,
            include_str!("fixtures/spec_040/questgiver-quest-complete-azerothcore-six-u32.hex"),
        ),
        (
            SmsgQuestgiverQuestFailed::OPCODE,
            include_str!("fixtures/spec_040/questgiver-quest-failed-raw-reason.hex"),
        ),
        (
            SmsgQuestLogFull::OPCODE,
            include_str!("fixtures/spec_040/questlog-full-empty.hex"),
        ),
        (
            SmsgQuestUpdateFailed::OPCODE,
            include_str!("fixtures/spec_040/quest-update-failed-raw.hex"),
        ),
        (
            SmsgQuestUpdateFailedTimer::OPCODE,
            include_str!("fixtures/spec_040/quest-update-failedtimer-raw.hex"),
        ),
        (
            SmsgQuestUpdateComplete::OPCODE,
            include_str!("fixtures/spec_040/quest-update-complete.hex"),
        ),
        (
            SmsgQuestUpdateAddKill::OPCODE,
            include_str!("fixtures/spec_040/quest-update-add-kill.hex"),
        ),
        (
            SmsgQuestPushResult::OPCODE,
            include_str!("fixtures/spec_040/quest-push-result-server-to-client.hex"),
        ),
        (
            SmsgQuestForceRemove::OPCODE,
            include_str!("fixtures/spec_040/quest-force-remove-raw.hex"),
        ),
    ];
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    for (raw_opcode, text) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(text);
        let decoded = decode_server_body(opcode, &body, &limits, &decode_context)
            .expect("admitted server quest body decodes");
        assert_eq!(decoded.opcode(), opcode);
        assert!(quest_variant_matches(opcode, &decoded));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed server quest body encodes"),
            body
        );
    }
}

#[test]
fn fixed_quest_children_leave_compound_logout_siblings_at_exact_boundaries() {
    let cases = [
        (
            SmsgQuestgiverStatus::OPCODE,
            include_str!("fixtures/spec_040/questgiver-status-raw-byte.hex"),
        ),
        (
            SmsgQuestgiverQuestInvalid::OPCODE,
            include_str!("fixtures/spec_040/questgiver-invalid-raw.hex"),
        ),
        (
            SmsgQuestgiverQuestComplete::OPCODE,
            include_str!("fixtures/spec_040/questgiver-quest-complete-azerothcore-six-u32.hex"),
        ),
        (
            SmsgQuestgiverQuestFailed::OPCODE,
            include_str!("fixtures/spec_040/questgiver-quest-failed-raw-reason.hex"),
        ),
        (
            SmsgQuestLogFull::OPCODE,
            include_str!("fixtures/spec_040/questlog-full-empty.hex"),
        ),
        (
            SmsgQuestUpdateFailed::OPCODE,
            include_str!("fixtures/spec_040/quest-update-failed-raw.hex"),
        ),
        (
            SmsgQuestUpdateFailedTimer::OPCODE,
            include_str!("fixtures/spec_040/quest-update-failedtimer-raw.hex"),
        ),
        (
            SmsgQuestUpdateComplete::OPCODE,
            include_str!("fixtures/spec_040/quest-update-complete.hex"),
        ),
        (
            SmsgQuestUpdateAddKill::OPCODE,
            include_str!("fixtures/spec_040/quest-update-add-kill.hex"),
        ),
        (
            SmsgQuestPushResult::OPCODE,
            include_str!("fixtures/spec_040/quest-push-result-server-to-client.hex"),
        ),
        (
            SmsgQuestForceRemove::OPCODE,
            include_str!("fixtures/spec_040/quest-force-remove-raw.hex"),
        ),
    ];
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    for (raw_opcode, text) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let child_body = fixture(text);
        let compound_body = with_logout_sibling(opcode, &child_body);
        let decoded =
            SmsgMultiplePackets::decode_body_with_context(&compound_body, &limits, &decode_context)
                .expect("quest child consumes only its own body before logout sibling");
        let children = decoded.sequence(0).expect("root child sequence exists");
        assert_eq!(children.len(), 2);
        assert_eq!(
            children.first().expect("quest child exists").opcode(),
            opcode
        );
        assert_eq!(
            children.get(1).expect("logout sibling exists"),
            &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
        );
    }
}

#[test]
fn counted_status_multiple_reply_routes_and_preserves_logout_sibling() {
    let opcode = ServerOpcode::new(SmsgQuestgiverStatusMultiple::OPCODE);
    let body = fixture(include_str!(
        "fixtures/spec_040/questgiver-status-multiple-records.hex"
    ));
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    let decoded = decode_server_body(opcode, &body, &limits, &decode_context)
        .expect("counted questgiver status reply routes");
    assert!(quest_variant_matches(opcode, &decoded));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("counted questgiver status reply encodes"),
        body
    );

    let compound_body = with_logout_sibling(opcode, &body);
    let compound =
        SmsgMultiplePackets::decode_body_with_context(&compound_body, &limits, &decode_context)
            .expect("counted questgiver status leaves logout sibling");
    let children = compound.sequence(0).expect("root sequence exists");
    assert_eq!(children.len(), 2);
    assert_eq!(children[0].opcode(), opcode);
    assert_eq!(
        children.get(1).expect("logout sibling exists"),
        &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
    );
}

#[test]
fn quest_confirm_accept_reply_routes_and_preserves_logout_sibling() {
    let opcode = ServerOpcode::new(SmsgQuestConfirmAccept::OPCODE);
    let body = fixture(include_str!(
        "fixtures/spec_040/quest-confirm-accept-response.hex"
    ));
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    let decoded = decode_server_body(opcode, &body, &limits, &decode_context)
        .expect("quest confirm-accept reply routes");
    assert!(quest_variant_matches(opcode, &decoded));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("quest confirm-accept reply encodes"),
        body
    );

    let compound_body = with_logout_sibling(opcode, &body);
    let compound =
        SmsgMultiplePackets::decode_body_with_context(&compound_body, &limits, &decode_context)
            .expect("quest confirm-accept reply leaves logout sibling");
    let children = compound.sequence(0).expect("root sequence exists");
    assert_eq!(children.len(), 2);
    assert_eq!(
        children.first().expect("quest reply exists").opcode(),
        opcode
    );
    assert_eq!(
        children.get(1).expect("logout sibling exists"),
        &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
    );
}

#[test]
fn quest_query_and_questgiver_responses_route_across_compound_siblings() {
    let cases = [
        (
            SmsgQuestQueryResponse::OPCODE,
            include_str!("fixtures/spec_040/quest-query-response-full-fields.hex"),
        ),
        (
            SmsgQuestgiverQuestList::OPCODE,
            include_str!("fixtures/spec_040/questgiver-list-two-entries.hex"),
        ),
        (
            SmsgQuestgiverQuestDetails::OPCODE,
            include_str!("fixtures/spec_040/questgiver-details-all-fields.hex"),
        ),
        (
            SmsgQuestgiverRequestItems::OPCODE,
            include_str!("fixtures/spec_040/questgiver-request-items-one-record.hex"),
        ),
        (
            SmsgQuestgiverOfferReward::OPCODE,
            include_str!("fixtures/spec_040/questgiver-offer-all-fields.hex"),
        ),
    ];
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    for (raw_opcode, text) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(text);
        let decoded = decode_server_body(opcode, &body, &limits, &decode_context)
            .expect("admitted quest server body routes");
        assert!(quest_variant_matches(opcode, &decoded));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed quest server body encodes"),
            body
        );

        let compound_body = with_logout_sibling(opcode, &body);
        let compound =
            SmsgMultiplePackets::decode_body_with_context(&compound_body, &limits, &decode_context)
                .expect("quest server body leaves logout sibling at its owner boundary");
        let children = compound.sequence(0).expect("root sequence exists");
        assert_eq!(children.len(), 2);
        assert_eq!(
            children.first().expect("quest child exists").opcode(),
            opcode
        );
        assert_eq!(
            children.get(1).expect("logout sibling exists"),
            &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
        );
    }
}

#[test]
fn quest_poi_response_routes_nested_lists_and_preserves_logout_sibling() {
    let opcode = ServerOpcode::new(SmsgQuestPoiQueryResponse::OPCODE);
    let body = fixture(include_str!(
        "fixtures/spec_040/quest-poi-response-mixed-nesting.hex"
    ));
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    let decoded = decode_server_body(opcode, &body, &limits, &decode_context)
        .expect("nested quest POI response routes");
    assert!(quest_variant_matches(opcode, &decoded));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("nested quest POI response encodes"),
        body
    );

    let compound_body = with_logout_sibling(opcode, &body);
    let compound =
        SmsgMultiplePackets::decode_body_with_context(&compound_body, &limits, &decode_context)
            .expect("nested quest POI response leaves logout sibling");
    let children = compound.sequence(0).expect("root sequence exists");
    assert_eq!(children.len(), 2);
    assert_eq!(
        children
            .first()
            .expect("quest POI response exists")
            .opcode(),
        opcode
    );
    assert_eq!(
        children.get(1).expect("logout sibling exists"),
        &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
    );
}

#[test]
fn completed_quests_response_routes_and_preserves_logout_sibling() {
    let opcode = ServerOpcode::new(SmsgQueryQuestsCompletedResponse::OPCODE);
    let body = fixture(include_str!(
        "fixtures/spec_040/query-quests-completed-response-ids.hex"
    ));
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    let decoded = decode_server_body(opcode, &body, &limits, &decode_context)
        .expect("completed quests response routes");
    assert!(quest_variant_matches(opcode, &decoded));
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("completed quests response encodes"),
        body
    );

    let compound_body = with_logout_sibling(opcode, &body);
    let compound =
        SmsgMultiplePackets::decode_body_with_context(&compound_body, &limits, &decode_context)
            .expect("completed quests response leaves logout sibling");
    let children = compound.sequence(0).expect("root sequence exists");
    assert_eq!(children.len(), 2);
    assert_eq!(
        children
            .first()
            .expect("completed quests response exists")
            .opcode(),
        opcode
    );
    assert_eq!(
        children.get(1).expect("logout sibling exists"),
        &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
    );
}
